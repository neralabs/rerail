/** Says once, through `notify`, why Git named no system file. */
export function systemConfigNotice(notify: (line: string) => void): (problem: string | undefined) => void {
  let told = false;
  return problem => {
    if (problem === undefined || told) return;
    told = true;
    notify(`rerail: Git did not say which system config file it reads (${problem}); the engine's Git reads take /etc/gitconfig\n`);
  };
}
