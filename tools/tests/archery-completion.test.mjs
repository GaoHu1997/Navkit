// 生产 CodeMirror 编辑器 + 显式目录夹具；不等于真实平台权限验收。
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { buildSync } from 'esbuild';
import { chromium } from 'playwright-core';

const root = new URL('../../', import.meta.url);
const bundle = buildSync({ stdin: {
  contents: `export { SqlEditor } from './src/ui/SqlEditor'; export { startCompletion } from '@codemirror/autocomplete';`,
  resolveDir: fileURLToPath(root), loader: 'ts',
}, bundle: true, write: false, platform: 'browser', format: 'iife', globalName: 'completionUI', logLevel: 'silent' });
const metadata = {
  __tables__: ['[Sales].[Order.Items]', '[dbo].[users]', '[audit].[users]'],
  __schemas__: ['Sales', 'dbo', 'audit'], __views__: [],
  '[Sales].[Order.Items]': ['ID', 'display.name', 'right]name', 'user'],
  '[dbo].[users]': ['user_id'], '[audit].[users]': ['audit_id'],
  __meta__: { version: 3, schema: 'SalesDb', dialect: 'mssql', columns: {}, relations: {
    '[Sales].[Order.Items]': { name_parts: ['Sales', 'Order.Items'], kind: 'table', columns_known: true, comment: '订单' },
    '[dbo].[users]': { name_parts: ['dbo', 'users'], kind: 'table', columns_known: true, comment: null },
    '[audit].[users]': { name_parts: ['audit', 'users'], kind: 'table', columns_known: true, comment: null },
  } },
};

test('Archery SQL Server 在真实编辑器中展示表/字段提示并通过键盘正确插入', { timeout: 60000 }, async () => {
  const browser = await chromium.launch({ executablePath: process.env.BROWSER_EXE || 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1100, height: 720 } });
    page.setDefaultTimeout(10000);
    const errors = []; page.on('pageerror', error => errors.push(error.message));
    await page.route('http://localhost/**', route => route.fulfill({ contentType: 'text/html', body: '<!doctype html><div id="host" style="height:400px"></div>' }));
    await page.goto('http://localhost/');
    await page.addStyleTag({ content: await readFile(new URL('src/styles/base.css', root), 'utf8') });
    await page.addScriptTag({ content: bundle.outputFiles[0].text });
    await page.evaluate(data => {
      window.data = data;
      window.openEditor = marked => {
        window.editor?.destroy(); document.querySelector('#host').replaceChildren();
        const cursor = marked.indexOf('|'), sql = marked.replace('|', '');
        // 与查询页同样使用连接协议的默认引号；元数据必须覆盖真实SQL方言。
        window.editor = new completionUI.SqlEditor({ value: sql, completionMode: 'query', identifierQuote: () => '"' });
        document.querySelector('#host').append(editor.el);
        editor.setCompletionData(data, 'SalesDb');
        editor.view.dispatch({ selection: { anchor: cursor } }); editor.focus();
        completionUI.startCompletion(editor.view);
      };
    }, metadata);
    const scenarios = [
      ['SELECT * FROM Ord|', '[Sales].[Order.Items]', 'SELECT * FROM [Sales].[Order.Items]'],
      ['SELECT * FROM [Sales].[Ord|]', 'Order.Items', 'SELECT * FROM [Sales].[Order.Items]'],
      ['SELECT * FROM dbo.|', 'users', 'SELECT * FROM dbo.[users]'],
      ['SELECT o.disp| FROM [Sales].[Order.Items] o', 'display.name', 'SELECT o.[display.name] FROM [Sales].[Order.Items] o'],
      ['SELECT o.[right|] FROM [Sales].[Order.Items] o', 'right]name', 'SELECT o.[right]]name] FROM [Sales].[Order.Items] o'],
      ['SELECT o.us| FROM [Sales].[Order.Items] o', 'user', 'SELECT o.[user] FROM [Sales].[Order.Items] o'],
      ['SELECT a.au| FROM dbo.users u JOIN audit.users a ON u.user_id=a.audit_id', 'audit_id', 'SELECT a.[audit_id] FROM dbo.users u JOIN audit.users a ON u.user_id=a.audit_id'],
    ];
    for (const [marked, label, expected] of scenarios) {
      console.log('补全场景:', marked);
      await page.evaluate(value => openEditor(value), marked);
      const option = page.getByRole('option');
      await option.first().waitFor();
      assert.ok((await option.first().innerText()).includes(label), marked);
      // CodeMirror 默认75ms键盘防误触窗口，出现候选不代表立刻接受Enter。
      await page.waitForTimeout(100);
      await page.keyboard.press('Enter');
      assert.equal(await page.evaluate(() => editor.getSql()), expected, marked);
    }
    // 真实键入触发也应工作，不依赖测试直接调用 startCompletion。
    console.log('补全场景: 真实键入');
    await page.evaluate(() => openEditor('SELECT o.| FROM [Sales].[Order.Items] o'));
    await page.keyboard.press('Escape'); await page.keyboard.type('disp');
    await page.getByRole('option').first().waitFor();
    assert.match(await page.getByRole('option').first().innerText(), /display.name/);
    await mkdir(new URL('.tmp/archery-completion/', root), { recursive: true });
    await page.screenshot({ path: fileURLToPath(new URL('.tmp/archery-completion/editor.png', root)) });
    await page.waitForTimeout(100);
    await page.keyboard.press('Enter');
    assert.equal(await page.evaluate(() => editor.getSql()), 'SELECT o.[display.name] FROM [Sales].[Order.Items] o');
    assert.deepEqual(errors, []);
  } finally { await browser.close(); }
});
