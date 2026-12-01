import { Dialog } from "../ui/Dialog";
import { api } from "../core/api";
import { formatError } from "../core/execution";
import type { ArcheryTableMetadata } from "../core/archery-connection";
import "./archery-metadata.css";

/** 平台只读目录独立展示，不把不完整目录送进可保存的表设计器。 */
export function openArcheryMetadataDialog(
  connectionId: string, database: string, table: string,
  current: () => boolean = () => true,
  load: typeof api.getArcheryTableMetadata = api.getArcheryTableMetadata,
): Dialog {
  const previous = document.activeElement as HTMLElement | null;
  let closed = false, busy = false, generation = 0;
  const status = document.createElement("p");
  status.setAttribute("role", "status"); status.setAttribute("aria-live", "polite");
  const content = document.createElement("div");
  const render = (snapshot: ArcheryTableMetadata) => {
    content.replaceChildren();
    const context = document.createElement("p"); context.textContent = `${snapshot.database} / ${snapshot.schema} / ${snapshot.table} · 只读`;
    content.append(context);
    for (const warning of snapshot.warnings) { const note = document.createElement("p"); note.className = "archery-metadata-note"; note.textContent = warning; content.append(note); }
    for (const section of snapshot.sections) {
      const wrapper = document.createElement("section"), heading = document.createElement("h3");
      heading.textContent = section.title; wrapper.append(heading);
      if (!section.rows.length) { const empty = document.createElement("p"); empty.textContent = "未返回可见记录"; wrapper.append(empty); }
      else {
        const scroll = document.createElement("div"); scroll.className = "archery-metadata-scroll";
        scroll.tabIndex = 0; scroll.setAttribute("role", "region"); scroll.setAttribute("aria-label", `${section.title}目录，可滚动`);
        const grid = document.createElement("table"), caption = document.createElement("caption"); caption.textContent = `${section.title}（${section.rows.length} 行）`; grid.append(caption);
        const head = document.createElement("thead"), header = document.createElement("tr");
        for (const name of section.columns) { const th = document.createElement("th"); th.scope = "col"; th.textContent = name; header.append(th); }
        head.append(header); grid.append(head);
        const body = document.createElement("tbody");
        for (const row of section.rows) { const tr = document.createElement("tr"); for (const value of row) { const td = document.createElement("td"); td.textContent = value === null ? "NULL" : value; tr.append(td); } body.append(tr); }
        grid.append(body); scroll.append(grid); wrapper.append(scroll);
      }
      const details = document.createElement("details"), summary = document.createElement("summary"), sql = document.createElement("pre");
      summary.textContent = "查看元数据查询 SQL"; sql.textContent = section.sql; details.append(summary, sql); wrapper.append(details); content.append(wrapper);
    }
    const label = document.createElement("label"), ddl = document.createElement("textarea");
    ddl.id = `archery-ddl-${crypto.randomUUID()}`; ddl.readOnly = true; ddl.rows = 12; ddl.value = snapshot.ddl;
    label.htmlFor = ddl.id; label.textContent = "建表参考 SQL（只读）"; content.append(label, ddl);
  };
  const refresh = async () => {
    if (closed || busy) return;
    const request = ++generation; busy = true;
    status.textContent = "正在读取 SQL Server 表结构…"; content.setAttribute("aria-busy", "true");
    const retry = dialog.footer.querySelector<HTMLButtonElement>("button");
    if (retry) { if (document.activeElement === retry) dialog.footer.querySelectorAll<HTMLButtonElement>("button")[1]?.focus(); retry.disabled = true; }
    try {
      if (!current()) throw new Error("连接上下文已变化，请关闭后重新打开");
      const snapshot = await load(connectionId, database, table);
      if (closed || request !== generation) return;
      if (!current() || snapshot.database !== database) throw new Error("连接上下文或返回的数据库身份已变化，未显示结果");
      render(snapshot); status.textContent = "读取完成 · 当前账号可见结构 · 只读";
    } catch (error) {
      if (!closed && request === generation) status.textContent = `读取失败：${formatError(error)}${content.childElementCount ? "；上次结果保留供核对" : ""}`;
    } finally {
      if (!closed && request === generation) { busy = false; content.removeAttribute("aria-busy"); if (retry) retry.disabled = false; }
    }
  };
  const dialog = new Dialog({ title: `查看结构 · ${table}`, width: 960, height: 680,
    render: body => { body.classList.add("archery-metadata"); body.append(status, content); },
    buttons: [{ label: "重新读取", alignLeft: true, onClick: async () => { await refresh(); return false; } }, { label: "关闭", primary: true }],
  });
  dialog.el.setAttribute("role", "dialog"); dialog.el.setAttribute("aria-modal", "true");
  dialog.el.setAttribute("aria-label", `查看结构 · ${table}`);
  const titleClose = dialog.el.querySelector(".dialog-title-close");
  if (titleClose) {
    const close = document.createElement("button"); close.type = "button"; close.className = "dialog-title-close";
    close.setAttribute("aria-label", "关闭结构窗口"); close.innerHTML = titleClose.innerHTML;
    close.addEventListener("click", () => dialog.close()); titleClose.replaceWith(close);
  }
  const keyboard = (event: KeyboardEvent) => {
    const dialogs = document.querySelectorAll(".dialog");
    if (closed || dialogs[dialogs.length - 1] !== dialog.el) return;
    if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); dialog.close(); }
    if (event.key === "Tab") {
      const controls = [...dialog.el.querySelectorAll<HTMLElement>('button:not(:disabled), textarea, summary, [tabindex="0"]')].filter(el => el.getClientRects().length > 0);
      const first = controls[0], last = controls[controls.length - 1];
      if (!dialog.el.contains(document.activeElement) || event.shiftKey && document.activeElement === first) { event.preventDefault(); (event.shiftKey ? last : first)?.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
    }
  };
  document.addEventListener("keydown", keyboard, true);
  dialog.footer.querySelectorAll<HTMLButtonElement>("button")[1]?.focus();
  dialog.onClose(() => { closed = true; generation++; document.removeEventListener("keydown", keyboard, true); if (previous?.isConnected) previous.focus(); });
  void refresh();
  return dialog;
}
