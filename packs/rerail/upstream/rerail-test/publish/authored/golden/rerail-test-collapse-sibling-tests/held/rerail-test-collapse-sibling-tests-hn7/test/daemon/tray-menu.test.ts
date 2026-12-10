import { describe, expect, it, vi } from "vitest";
import { buildMenu, type MenuState } from "../../src/daemon/tray-menu.js";

const base: MenuState = { version: "0.2.3", offered: undefined, updating: false, sessions: 0 };

describe("buildMenu", () => {
  it("shows no update item when nothing is offered", () => {
    const menu = buildMenu(base);
    expect(menu.items.map(item => item.id)).not.toContain("update");
  });

  it("disables the update item while an update runs", () => {
    const menu = buildMenu({ ...base, offered: "0.2.4", updating: true });
    const update = menu.items.find(item => item.id === "update");
    expect(update?.enabled).toBe(false);
    expect(update?.label).toBe("Updating to 0.2.4…");
  });

  it("calls the handler for the clicked item only once per click", () => {
    const onOpen = vi.fn();
    const menu = buildMenu(base, { open: onOpen });
    menu.click("open");
    menu.click("open");
    expect(onOpen).toHaveBeenCalledTimes(2);
  });

  it("lists the running session count in the title", () => {
    const title = buildMenu({ ...base, sessions: 3 }).title;
    expect(title).toBe("rerail · 3 sessions");
  });
});
