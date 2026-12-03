/**
 * The rule sheet's own state and clicks: the Steer · Log only choice, the "Edit with coding agent" box, the "What the
 * agent sees" hand-off and the two-step Delete. At most one of the three boxes is open; opening one closes the others.
 */
import { data, ui, panelRuleId, titleOf } from "../state.js";
import { modeLabel, scopeText } from "../derive.js";
import { copyText, invalidate, renderNow, writes } from "../shell.js";
import { removeRule } from "../rule-remove.js";
import { askPrompt, agentSeesPrompt } from "./rule-sheet-model.js";
import { MODE_CHOICES, shownMode } from "./enforcement.js";

/** What the toast says once rule `title` is set to `mode`. */
export const modeSetText = (title, mode) => (mode === "log"
  ? `${title} is Log only: Rerail records its violations and doesn’t tell your coding agent.`
  : `${title} steers: Rerail tells your coding agent from its next edit.`);

/**
 * Set the open rule's mode, at every folder it is added at. Choosing the chip already pressed changes nothing: a rule
 * set to Block shows Steer pressed (`shownMode`), so its Steer keeps Block, which could not be written back while
 * Block is experimental.
 */
function setMode(mode) {
  const stored = openRuleStored();
  const label = MODE_CHOICES.find(([value]) => value === mode)?.[1];
  if (!stored || label === undefined || shownMode(stored) === mode) return;
  const title = titleOf(stored);
  return writes.setMode([stored.rule.id], mode, modeSetText(title, mode), `Couldn’t set ${title} to ${label}`);
}

/** The sheet's open boxes, for rule `ruleId`; a different rule starts closed (`syncSheetState`). */
export const sheetState = { ruleId: null, agentEdit: false, delConfirm: false };

/** Close the hand-off and Delete boxes when the sheet shows another rule than they were opened for. */
export function syncSheetState(id) {
  if (sheetState.ruleId === id) return;
  sheetState.ruleId = id;
  sheetState.agentEdit = false;
  sheetState.delConfirm = false;
}

/** What the prompts say about rule `stored`. */
export const askRule = stored => ({ id: stored.rule.id, title: titleOf(stored), scope: scopeText(stored), mode: modeLabel(stored) });

const openRuleStored = () => {
  const id = panelRuleId();
  return id === null ? undefined : data.rules.get(id);
};

const scrollSheetTo = selector => document.querySelector(`#panel ${selector}`)?.scrollIntoView({ block: "nearest" });

export const ruleSheetActions = {
  setmode: mode => setMode(mode),
  asktoggle: () => {
    ui.askOpen = !ui.askOpen;
    if (ui.askOpen) { sheetState.agentEdit = false; sheetState.delConfirm = false; }
    renderNow();
    if (ui.askOpen) scrollSheetTo(".sask");
  },
  askintent: intent => { ui.askIntent = intent; invalidate(); },
  askcopy: (_, button) => {
    const stored = openRuleStored();
    if (stored) copyText(askPrompt(askRule(stored), ui.askIntent), { field: document.getElementById("askText"), message: "Prompt copied. Paste it into your coding agent.", button });
  },
  promptedit: () => {
    sheetState.agentEdit = true;
    sheetState.delConfirm = false;
    ui.askOpen = false;
    renderNow();
    document.getElementById("agentDraft")?.focus();
  },
  promptcancel: () => { sheetState.agentEdit = false; invalidate(); },
  promptcopy: (_, button) => {
    const draft = document.getElementById("agentDraft");
    const id = panelRuleId();
    if (id === null || !draft) return;
    if (draft.value.trim() === "") { draft.focus(); return; }
    copyText(agentSeesPrompt(id, draft.value), { field: draft, button });
  },
  delask: () => {
    sheetState.delConfirm = !sheetState.delConfirm;
    sheetState.agentEdit = false;
    ui.askOpen = false;
    renderNow();
    scrollSheetTo(".pfoot");
  },
  delcancel: () => { sheetState.delConfirm = false; invalidate(); },
  delgo: id => { sheetState.delConfirm = false; invalidate(); return removeRule(id); },
};
