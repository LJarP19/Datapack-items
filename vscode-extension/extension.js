const path = require('node:path');
const vscode = require('vscode');
const { LanguageClient, TransportKind } = require('vscode-languageclient/node');
const { registerItemColors, textColorValues } = require('./item-colors');

const itemGlob = '**/data/*/items/**/*.json';
const itemPath = /\/data\/([a-z0-9_.-]+)\/items\/([a-z0-9_./-]+)\.json$/;
const sourceExtension = 'spgoding.datapack-language-server';
const itemId = uri => {
    const match = itemPath.exec(uri.path);
    return match && match[1] + ':' + match[2];
};

function activate(context) {
    registerItemColors(context);
    let client;
    let startup;
    const projectItems = new Map();

    function remember(uri) {
        const id = itemId(uri);
        if (!id) return;
        const locations = projectItems.get(id) ?? new Set();
        locations.add(uri.toString());
        projectItems.set(id, locations);
    }

    function forget(uri) {
        const id = itemId(uri);
        const locations = projectItems.get(id);
        if (locations?.delete(uri.toString()) && locations.size === 0) projectItems.delete(id);
    }
    const watcher = vscode.workspace.createFileSystemWatcher(itemGlob);
    context.subscriptions.push(
        watcher,
        watcher.onDidCreate(uri => { remember(uri); void start(); }),
        watcher.onDidDelete(forget),
        vscode.workspace.onDidOpenTextDocument(doc => { if (itemId(doc.uri)) void start(); }),
    );

    async function start() {
        if (startup || !vscode.workspace.isTrusted || !vscode.workspace.workspaceFolders?.length) return startup;
        startup = startClient().catch(error => {
            client?.dispose().catch(() => {});
            client = undefined;
            startup = undefined;
            vscode.window.showErrorMessage('Datapack Items: ' + error.message);
        });
        return startup;
    }

    async function startClient() {
        const dependency = vscode.extensions.getExtension(sourceExtension);
        if (!dependency) throw new Error('Datapack Helper Plus by Spyglass debe estar instalado.');
        const module = path.join(dependency.extensionPath, 'dist', 'server.js');
        const bridgeMcdoc = vscode.Uri.joinPath(context.extensionUri, 'datapack-items-mcdoc.tgz').toString();
        const launch = { module, transport: TransportKind.ipc };
        client = new LanguageClient('datapack-items-spyglass', 'Datapack Items · Spyglass', launch, {
            documentSelector: [
                { language: 'json', pattern: '**/data/*/**/*.json' },
                { language: 'json', pattern: '**/assets/*/**/*.json' },
                { language: 'mcfunction' },
            ],
            initializationOptions: {
                defaultConfig: { env: {
                    dependencies: ['@vanilla-datapack', '@vanilla-resourcepack', '@vanilla-mcdoc', bridgeMcdoc],
                    customResources: { items: { category: 'item', pack: 'data', ext: '.json' } },
                    enableSymbolCache: false,
                    enableMcdocCaching: false,
                } },
            },
            middleware: {
                async provideCompletionItem(document, position, context, token, next) {
                    const result = await next(document, position, context, token);
                    if (!result || itemId(document.uri)) return result;
                    const items = Array.isArray(result) ? result : result.items;
                    const custom = items.filter(item => {
                        const label = (typeof item.label === 'string' ? item.label : item.label.label).replace(/^"|"$/g, '');
                        return projectItems.has(label) || projectItems.has('minecraft:' + label);
                    });
                    return Array.isArray(result) ? custom : new vscode.CompletionList(custom, result.isIncomplete);
                },
                async provideDefinition(document, position, token, next) {
                    const result = await next(document, position, token);
                    if (!result || itemId(document.uri)) return result;
                    const targets = Array.isArray(result) ? result : [result];
                    return targets.filter(target => itemId(target.targetUri ?? target.uri));
                },
                provideHover(document, position, token, next) {
                    if (itemId(document.uri)) return next(document, position, token);
                },
                handleDiagnostics(uri, diagnostics, next) {
                    if (!itemId(uri)) return;
                    const document = vscode.workspace.textDocuments.find(doc => doc.uri.fsPath === uri.fsPath);
                    const colors = document ? textColorValues(document) : [];
                    next(uri, diagnostics.filter(diagnostic => {
                        const isColorWarning = diagnostic.severity === vscode.DiagnosticSeverity.Warning &&
                            colors.some(({ range }) => range.contains(diagnostic.range));
                        return !isColorWarning;
                    }));
                },
                async provideDocumentColors(document, token, next) {
                    if (!itemId(document.uri)) return [];
                    const native = await next(document, token);
                    const colors = textColorValues(document);
                    return native?.filter(info => !colors.some(({ range }) => range.isEqual(info.range)));
                },
                provideDocumentSemanticTokens(document, token, next) {
                    if (itemId(document.uri)) return next(document, token);
                },
                provideDocumentRangeSemanticTokens(document, range, token, next) {
                    if (itemId(document.uri)) return next(document, range, token);
                },
            },
        });
        context.subscriptions.push(client);
        await client.start();
    }

    async function discoverItems() {
        const files = await vscode.workspace.findFiles(itemGlob);
        for (const file of files) remember(file);
        if (projectItems.size || vscode.workspace.textDocuments.some(doc => itemId(doc.uri))) await start();
    }
    context.subscriptions.push(vscode.workspace.onDidGrantWorkspaceTrust(() => { void start(); }));
    return discoverItems();
}

module.exports = { activate };
