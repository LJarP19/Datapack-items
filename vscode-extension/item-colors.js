const vscode = require('vscode');

const namedColors = new Map(Object.entries({
    black: 0x000000,
    dark_blue: 0x0000aa,
    dark_green: 0x00aa00,
    dark_aqua: 0x00aaaa,
    dark_red: 0xaa0000,
    dark_purple: 0xaa00aa,
    gold: 0xffaa00,
    gray: 0xaaaaaa,
    dark_gray: 0x555555,
    blue: 0x5555ff,
    green: 0x55ff55,
    aqua: 0x55ffff,
    red: 0xff5555,
    light_purple: 0xff55ff,
    yellow: 0xffff55,
    white: 0xffffff,
}));

const namesByColor = new Map([...namedColors].map(([name, rgb]) => [rgb, name]));
const tokens = /[{}\[\],]|"(?:\\[^\r\n]|[^"\\\r\n])*"/g;
const keySuffix = /\s*:/y;
const textComponents = new Set(['lore', 'item_name', 'custom_name']);
const nestedText = new Set(['extra', 'with', 'separator', 'fallback']);

function childKind(parent, opening) {
    if (!parent) return opening === '{' ? 'root' : undefined;
    if (parent.kind === 'root' && parent.key === 'components' && opening === '{') return 'components';
    if (parent.kind === 'components' && textComponents.has(parent.key?.replace(/^minecraft:/, ''))) return 'text';
    if (parent.kind === 'text' && (parent.opening === '[' || nestedText.has(parent.key))) return 'text';
}
const hexColor = /^#[0-9a-fA-F]{6}$/;

function textColorValues(document) {
    const values = [];
    const text = document.getText();
    const containers = [];
    for (const token of text.matchAll(tokens)) {
        const valueToken = token[0];
        const parent = containers.at(-1);
        if (valueToken === '{' || valueToken === '[') {
            containers.push({ opening: valueToken, kind: childKind(parent, valueToken) });
            continue;
        }
        if (valueToken === '}' || valueToken === ']') {
            containers.pop();
            continue;
        }
        if (!parent) continue;
        if (valueToken === ',') {
            parent.key = undefined;
            continue;
        }
        const value = valueToken.slice(1, -1);
        keySuffix.lastIndex = token.index + valueToken.length;
        if (parent.opening === '{' && keySuffix.test(text)) {
            parent.key = value;
            continue;
        }
        if (parent.kind !== 'text' || parent.key !== 'color') continue;

        const end = token.index + valueToken.length - 1;
        const range = new vscode.Range(document.positionAt(token.index + 1), document.positionAt(end));
        values.push({ value, range });
    }
    return values;
}

function registerItemColors(context) {
    const provider = {
        provideDocumentColors(document) {
            return textColorValues(document).flatMap(({ value, range }) => {
                const rgb = hexColor.test(value) ? Number.parseInt(value.slice(1), 16) : namedColors.get(value);
                if (rgb === undefined) return [];
                const color = new vscode.Color((rgb >> 16) / 255, ((rgb >> 8) & 255) / 255, (rgb & 255) / 255, 1);
                return [new vscode.ColorInformation(range, color)];
            });
        },
        provideColorPresentations(color, { document, range }) {
            const [red, green, blue] = [color.red, color.green, color.blue].map(value => Math.round(value * 255));
            const rgb = (red << 16) | (green << 8) | blue;
            const hex = '#' + rgb.toString(16).padStart(6, '0');
            const name = namesByColor.get(rgb);
            const labels = name && namedColors.has(document.getText(range)) ? [name, hex] : [hex, name];

            return labels.filter(Boolean).map(label => {
                const presentation = new vscode.ColorPresentation(label);
                presentation.textEdit = vscode.TextEdit.replace(range, label);
                return presentation;
            });
        },
    };
    context.subscriptions.push(vscode.languages.registerColorProvider({
        language: 'json',
        pattern: '**/data/*/items/**/*.json',
    }, provider));
}

module.exports = { registerItemColors, textColorValues };
