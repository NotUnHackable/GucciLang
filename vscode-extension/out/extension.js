"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.activate = activate;
exports.deactivate = deactivate;
const vscode = __importStar(require("vscode"));
const path = __importStar(require("path"));
const cp = __importStar(require("child_process"));
let outputChannel;
let statusBarItem;
function activate(context) {
    console.log("GucciLang extension is now active! 🔥");
    // Create output channel
    outputChannel = vscode.window.createOutputChannel("GucciLang");
    // Create status bar item
    statusBarItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
    statusBarItem.text = "$(flame) GucciLang";
    statusBarItem.tooltip = "GucciLang Active";
    statusBarItem.show();
    context.subscriptions.push(statusBarItem);
    // Register commands
    const runFileCommand = vscode.commands.registerCommand("guccilang.runFile", runCurrentFile);
    const runSelectionCommand = vscode.commands.registerCommand("guccilang.runSelection", runSelectedCode);
    const startReplCommand = vscode.commands.registerCommand("guccilang.startRepl", startRepl);
    const formatDocumentCommand = vscode.commands.registerCommand("guccilang.formatDocument", formatDocument);
    context.subscriptions.push(runFileCommand);
    context.subscriptions.push(runSelectionCommand);
    context.subscriptions.push(startReplCommand);
    context.subscriptions.push(formatDocumentCommand);
    // Register document formatting provider
    context.subscriptions.push(vscode.languages.registerDocumentFormattingEditProvider("gucci", {
        provideDocumentFormattingEdits(document) {
            return formatGucciDocument(document);
        },
    }));
    // Register hover provider for built-in functions
    context.subscriptions.push(vscode.languages.registerHoverProvider("gucci", {
        provideHover(document, position) {
            return provideGucciHover(document, position);
        },
    }));
    // Register completion provider
    context.subscriptions.push(vscode.languages.registerCompletionItemProvider("gucci", {
        provideCompletionItems(document, position) {
            return provideGucciCompletions(document, position);
        },
    }, ".", "("));
    // Watch for configuration changes
    context.subscriptions.push(vscode.workspace.onDidChangeConfiguration((e) => {
        if (e.affectsConfiguration("guccilang")) {
            updateConfiguration();
        }
    }));
    // Auto-run on save if enabled
    context.subscriptions.push(vscode.workspace.onDidSaveTextDocument((document) => {
        if (document.languageId === "gucci") {
            const config = vscode.workspace.getConfiguration("guccilang");
            if (config.get("runOnSave")) {
                runCurrentFile();
            }
        }
    }));
    // Update status bar on active editor change
    context.subscriptions.push(vscode.window.onDidChangeActiveTextEditor((editor) => {
        if (editor && editor.document.languageId === "gucci") {
            statusBarItem.show();
        }
        else {
            statusBarItem.hide();
        }
    }));
    // Show status bar if current file is gucci
    if (vscode.window.activeTextEditor?.document.languageId === "gucci") {
        statusBarItem.show();
    }
}
function runCurrentFile() {
    const editor = vscode.window.activeTextEditor;
    if (!editor) {
        vscode.window.showErrorMessage("No active editor");
        return;
    }
    if (editor.document.languageId !== "gucci") {
        vscode.window.showErrorMessage("Current file is not a GucciLang file");
        return;
    }
    // Save the file first
    editor.document.save().then(() => {
        const filePath = editor.document.fileName;
        const config = vscode.workspace.getConfiguration("guccilang");
        const gucciPath = config.get("path") || "gucci";
        outputChannel.clear();
        outputChannel.show(true);
        outputChannel.appendLine(`🔥 Running: ${path.basename(filePath)}`);
        outputChannel.appendLine("─".repeat(50));
        statusBarItem.text = "$(sync~spin) Running...";
        const startTime = Date.now();
        const process = cp.spawn(gucciPath, ["run", filePath], {
            cwd: path.dirname(filePath),
            shell: true,
        });
        process.stdout.on("data", (data) => {
            outputChannel.append(data.toString());
        });
        process.stderr.on("data", (data) => {
            outputChannel.append(data.toString());
        });
        process.on("close", (code) => {
            const duration = Date.now() - startTime;
            outputChannel.appendLine("");
            outputChannel.appendLine("─".repeat(50));
            if (code === 0) {
                outputChannel.appendLine(`✅ Completed successfully in ${duration}ms`);
                statusBarItem.text = "$(check) GucciLang";
            }
            else {
                outputChannel.appendLine(`❌ Exited with code ${code} in ${duration}ms`);
                statusBarItem.text = "$(error) GucciLang";
            }
            // Reset status bar after 3 seconds
            setTimeout(() => {
                statusBarItem.text = "$(flame) GucciLang";
            }, 3000);
        });
        process.on("error", (err) => {
            outputChannel.appendLine(`Error: ${err.message}`);
            outputChannel.appendLine("");
            outputChannel.appendLine("Make sure GucciLang is installed and in your PATH.");
            outputChannel.appendLine("Run: curl -fsSL https://raw.githubusercontent.com/AaryanParpani/GucciLang/main/install.sh | bash");
            statusBarItem.text = "$(error) GucciLang";
        });
    });
}
function runSelectedCode() {
    const editor = vscode.window.activeTextEditor;
    if (!editor) {
        vscode.window.showErrorMessage("No active editor");
        return;
    }
    const selection = editor.selection;
    if (selection.isEmpty) {
        vscode.window.showErrorMessage("No code selected");
        return;
    }
    const selectedText = editor.document.getText(selection);
    const config = vscode.workspace.getConfiguration("guccilang");
    const gucciPath = config.get("path") || "gucci";
    outputChannel.clear();
    outputChannel.show(true);
    outputChannel.appendLine("🔥 Running selected code...");
    outputChannel.appendLine("─".repeat(50));
    // Create a temporary file with the selected code
    const fs = require("fs");
    const os = require("os");
    const tmpFile = path.join(os.tmpdir(), `gucci_selection_${Date.now()}.gucci`);
    fs.writeFileSync(tmpFile, selectedText);
    const process = cp.spawn(gucciPath, ["run", tmpFile], {
        shell: true,
    });
    process.stdout.on("data", (data) => {
        outputChannel.append(data.toString());
    });
    process.stderr.on("data", (data) => {
        outputChannel.append(data.toString());
    });
    process.on("close", (code) => {
        outputChannel.appendLine("");
        outputChannel.appendLine("─".repeat(50));
        if (code === 0) {
            outputChannel.appendLine("✅ Selection executed successfully");
        }
        else {
            outputChannel.appendLine(`❌ Exited with code ${code}`);
        }
        // Clean up temp file
        try {
            fs.unlinkSync(tmpFile);
        }
        catch { }
    });
}
function startRepl() {
    const config = vscode.workspace.getConfiguration("guccilang");
    const gucciPath = config.get("path") || "gucci";
    const terminal = vscode.window.createTerminal({
        name: "GucciLang REPL",
        shellPath: gucciPath,
        shellArgs: ["repl"],
    });
    terminal.show();
}
function formatDocument() {
    const editor = vscode.window.activeTextEditor;
    if (!editor) {
        return;
    }
    const document = editor.document;
    const edits = formatGucciDocument(document);
    if (edits.length > 0) {
        const edit = new vscode.WorkspaceEdit();
        edit.set(document.uri, edits);
        vscode.workspace.applyEdit(edit);
    }
}
function formatGucciDocument(document) {
    const edits = [];
    const config = vscode.workspace.getConfiguration("guccilang");
    const tabSize = config.get("formatting.tabSize") || 2;
    const insertSpaces = config.get("formatting.insertSpaces") !== false;
    const text = document.getText();
    const lines = text.split("\n");
    let indentLevel = 0;
    const formattedLines = [];
    const indentKeywords = [
        "if",
        "else",
        "for",
        "while",
        "do",
        "loop",
        "try",
        "catch",
        "finally",
        "class",
        "enum",
        "switch",
        "case",
        "default",
        "flex",
        "match",
        "fuse",
        "syntax",
    ];
    const dedentKeywords = ["else", "catch", "finally", "case", "default"];
    for (let i = 0; i < lines.length; i++) {
        let line = lines[i].trim();
        // Skip empty lines
        if (line === "") {
            formattedLines.push("");
            continue;
        }
        // Check for dedent keywords at start of line
        const firstWord = line.split(/\s+/)[0].replace(/[^a-zA-Z]/g, "");
        if (dedentKeywords.includes(firstWord) && indentLevel > 0) {
            indentLevel--;
        }
        // Create indentation
        const indent = insertSpaces
            ? " ".repeat(indentLevel * tabSize)
            : "\t".repeat(indentLevel);
        formattedLines.push(indent + line);
        // Check if line should increase indent for next line
        const endsWithEquals = line.endsWith("=") && !line.includes("==");
        const startsWithIndentKeyword = indentKeywords.some((kw) => line.startsWith(kw + " ") || line.startsWith(kw + "(") || line === kw);
        const hasOpenBrace = line.includes("{") && !line.includes("}");
        if ((startsWithIndentKeyword && !line.includes("=")) ||
            endsWithEquals ||
            hasOpenBrace) {
            indentLevel++;
        }
        // Check for closing brace
        if (line.includes("}") && !line.includes("{")) {
            indentLevel = Math.max(0, indentLevel - 1);
        }
    }
    // Only create edit if content changed
    const formattedText = formattedLines.join("\n");
    if (formattedText !== text) {
        const fullRange = new vscode.Range(document.positionAt(0), document.positionAt(text.length));
        edits.push(vscode.TextEdit.replace(fullRange, formattedText));
    }
    return edits;
}
function provideGucciHover(document, position) {
    const wordRange = document.getWordRangeAtPosition(position);
    if (!wordRange) {
        return null;
    }
    const word = document.getText(wordRange);
    const builtinDocs = {
        // I/O
        print: '**print(...args)**\n\nPrint values to the console.\n\n```gucci\nprint "Hello, World!"\nprint "Value:", x\n```',
        drip: '**drip(...args)**\n\nPrint values to the console (alternative syntax).\n\n```gucci\ndrip("Hello, World!")\n```',
        input: '**input(prompt?)**\n\nRead user input from the console.\n\n```gucci\nname = input("Enter your name: ")\n```',
        // Type operations
        type: '**type(value)**\n\nGet the type name of a value.\n\n```gucci\ntype(42)  # "number"\ntype("hi")  # "string"\n```',
        typeof: '**typeof value**\n\nOperator to get type as string.\n\n```gucci\ntypeof 42  # "number"\ntypeof true  # "boolean"\n```',
        str: '**str(value)**\n\nConvert a value to a string.\n\n```gucci\nstr(42)  # "42"\nstr(true)  # "true"\n```',
        num: '**num(value)**\n\nConvert a value to a number.\n\n```gucci\nnum("42")  # 42\nnum("3.14")  # 3.14\n```',
        // Collections
        len: '**len(collection)**\n\nGet the length of a string or array.\n\n```gucci\nlen("hello")  # 5\nlen([1, 2, 3])  # 3\n```',
        push: "**push(array, item)**\n\nAdd an item to the end of an array.\n\n```gucci\narr = [1, 2]\npush(arr, 3)  # arr is now [1, 2, 3]\n```",
        pop: "**pop(array)**\n\nRemove and return the last item from an array.\n\n```gucci\narr = [1, 2, 3]\nx = pop(arr)  # x = 3, arr = [1, 2]\n```",
        map: "**map(array, fn)**\n\nTransform each element of an array.\n\n```gucci\nnumbers = [1, 2, 3]\ndoubled = map(numbers, (x) x * 2)  # [2, 4, 6]\n```",
        filter: "**filter(array, fn)**\n\nFilter elements that match a predicate.\n\n```gucci\nnumbers = [1, 2, 3, 4, 5]\nevens = filter(numbers, (x) x % 2 == 0)  # [2, 4]\n```",
        reduce: "**reduce(array, fn, initial)**\n\nReduce an array to a single value.\n\n```gucci\nnumbers = [1, 2, 3, 4, 5]\nsum = reduce(numbers, (a, b) a + b, 0)  # 15\n```",
        slice: "**slice(array, start, end?)**\n\nGet a slice of an array.\n\n```gucci\narr = [1, 2, 3, 4, 5]\nslice(arr, 1, 3)  # [2, 3]\n```",
        sort: "**sort(array)**\n\nSort an array.\n\n```gucci\narr = [3, 1, 2]\nsort(arr)  # [1, 2, 3]\n```",
        reverse: '**reverse(array)**\n\nReverse an array or string.\n\n```gucci\nreverse([1, 2, 3])  # [3, 2, 1]\nreverse("hello")  # "olleh"\n```',
        find: "**find(array, fn)**\n\nFind the first element matching a predicate.\n\n```gucci\nnumbers = [1, 2, 3, 4]\nfind(numbers, (x) x > 2)  # 3\n```",
        contains: '**contains(collection, item)**\n\nCheck if an item exists in a collection.\n\n```gucci\ncontains([1, 2, 3], 2)  # true\ncontains("hello", "ll")  # true\n```',
        join: '**join(array, separator)**\n\nJoin array elements into a string.\n\n```gucci\njoin(["a", "b", "c"], "-")  # "a-b-c"\n```',
        split: '**split(string, separator)**\n\nSplit a string into an array.\n\n```gucci\nsplit("a-b-c", "-")  # ["a", "b", "c"]\n```',
        // Math
        abs: "**abs(x)**\n\nGet the absolute value.\n\n```gucci\nabs(-5)  # 5\n```",
        min: "**min(...values)**\n\nGet the minimum value.\n\n```gucci\nmin(1, 2, 3)  # 1\n```",
        max: "**max(...values)**\n\nGet the maximum value.\n\n```gucci\nmax(1, 2, 3)  # 3\n```",
        floor: "**floor(x)**\n\nRound down to nearest integer.\n\n```gucci\nfloor(3.7)  # 3\n```",
        ceil: "**ceil(x)**\n\nRound up to nearest integer.\n\n```gucci\nceil(3.2)  # 4\n```",
        round: "**round(x)**\n\nRound to nearest integer.\n\n```gucci\nround(3.5)  # 4\n```",
        sqrt: "**sqrt(x)**\n\nGet the square root.\n\n```gucci\nsqrt(16)  # 4\n```",
        pow: "**pow(base, exp)**\n\nRaise base to exponent power.\n\n```gucci\npow(2, 3)  # 8\n```",
        random: "**random()**\n\nGet a random number between 0 and 1.\n\n```gucci\nrandom()  # 0.12345...\n```",
        randint: "**randint(min, max)**\n\nGet a random integer in range [min, max].\n\n```gucci\nrandint(1, 10)  # random 1-10\n```",
        // String operations
        upper: '**upper(string)**\n\nConvert string to uppercase.\n\n```gucci\nupper("hello")  # "HELLO"\n```',
        lower: '**lower(string)**\n\nConvert string to lowercase.\n\n```gucci\nlower("HELLO")  # "hello"\n```',
        trim: '**trim(string)**\n\nRemove whitespace from both ends.\n\n```gucci\ntrim("  hello  ")  # "hello"\n```',
        replace: '**replace(string, search, replacement)**\n\nReplace all occurrences.\n\n```gucci\nreplace("hello", "l", "w")  # "hewwo"\n```',
        startsWith: '**startsWith(string, prefix)**\n\nCheck if string starts with prefix.\n\n```gucci\nstartsWith("hello", "he")  # true\n```',
        endsWith: '**endsWith(string, suffix)**\n\nCheck if string ends with suffix.\n\n```gucci\nendsWith("hello", "lo")  # true\n```',
        // File I/O
        read_file: '**read_file(path)**\n\nRead file contents as string.\n\n```gucci\ncontent = read_file("data.txt")\n```',
        write_file: '**write_file(path, content)**\n\nWrite string to file.\n\n```gucci\nwrite_file("output.txt", "Hello!")\n```',
        file_exists: '**file_exists(path)**\n\nCheck if file exists.\n\n```gucci\nif file_exists("config.json")\n  print "Config found!"\n```',
        delete_file: '**delete_file(path)**\n\nDelete a file.\n\n```gucci\ndelete_file("temp.txt")\n```',
        list_dir: '**list_dir(path)**\n\nList directory contents.\n\n```gucci\nfiles = list_dir(".")\nfor f files\n  print f\n```',
        // JSON
        json_parse: '**json_parse(string)**\n\nParse a JSON string.\n\n```gucci\ndata = json_parse(\'{"name": "Gucci"}\')\nprint data.name\n```',
        json_stringify: '**json_stringify(value)**\n\nConvert value to JSON string.\n\n```gucci\njson_stringify({name: "Gucci"})  # \'{"name":"Gucci"}\'\n```',
        // Time
        time: '**time()**\n\nGet current timestamp in milliseconds.\n\n```gucci\nstart = time()\n# ... do work ...\nprint "Took " + str(time() - start) + "ms"\n```',
        now: "**now()**\n\nGet current timestamp.\n\n```gucci\nnow()  # timestamp\n```",
        sleep: "**sleep(ms)**\n\nPause execution for milliseconds.\n\n```gucci\nsleep(1000)  # wait 1 second\n```",
        // Utility
        range: "**range(start, end)**\n\nCreate a range object.\n\n```gucci\nfor i range(1, 10)\n  print i\n```",
        assert: '**assert(condition, message?)**\n\nAssert condition is true.\n\n```gucci\nassert(x > 0, "x must be positive")\n```',
        // Keywords
        flex: '**flex**\n\nDeclare a function with block syntax.\n\n```gucci\nflex greet(name) {\n  drip("Hello, {name}!");\n}\n```',
        lit: '**lit**\n\nDeclare a variable (alternative style).\n\n```gucci\nlit x = 42;\nlit name = "Gucci";\n```',
        yeet: "**yeet**\n\nReturn from a function (slang for return).\n\n```gucci\nflex add(a, b) {\n  yeet a + b;\n}\n```",
        nocap: "**nocap**\n\nBoolean true (slang).\n\n```gucci\nisAwesome = nocap  # true\n```",
        cap: "**cap**\n\nBoolean false (slang).\n\n```gucci\nisBoring = cap  # false\n```",
        self: '**self**\n\nReference to current instance in methods.\n\n```gucci\nclass Person\n  name String\n  greet(self) = "Hi, I\'m {self.name}"\n```',
    };
    const doc = builtinDocs[word];
    if (doc) {
        const markdown = new vscode.MarkdownString(doc);
        markdown.isTrusted = true;
        return new vscode.Hover(markdown);
    }
    return null;
}
function provideGucciCompletions(document, position) {
    const completions = [];
    // Built-in functions
    const builtins = [
        {
            name: "print",
            kind: vscode.CompletionItemKind.Function,
            detail: "Print to console",
        },
        {
            name: "drip",
            kind: vscode.CompletionItemKind.Function,
            detail: "Print to console (alternative)",
        },
        {
            name: "input",
            kind: vscode.CompletionItemKind.Function,
            detail: "Read user input",
        },
        {
            name: "type",
            kind: vscode.CompletionItemKind.Function,
            detail: "Get type name",
        },
        {
            name: "str",
            kind: vscode.CompletionItemKind.Function,
            detail: "Convert to string",
        },
        {
            name: "num",
            kind: vscode.CompletionItemKind.Function,
            detail: "Convert to number",
        },
        {
            name: "len",
            kind: vscode.CompletionItemKind.Function,
            detail: "Get length",
        },
        {
            name: "push",
            kind: vscode.CompletionItemKind.Function,
            detail: "Add to array",
        },
        {
            name: "pop",
            kind: vscode.CompletionItemKind.Function,
            detail: "Remove from array",
        },
        {
            name: "map",
            kind: vscode.CompletionItemKind.Function,
            detail: "Transform array",
        },
        {
            name: "filter",
            kind: vscode.CompletionItemKind.Function,
            detail: "Filter array",
        },
        {
            name: "reduce",
            kind: vscode.CompletionItemKind.Function,
            detail: "Reduce array",
        },
        {
            name: "slice",
            kind: vscode.CompletionItemKind.Function,
            detail: "Get array slice",
        },
        {
            name: "sort",
            kind: vscode.CompletionItemKind.Function,
            detail: "Sort array",
        },
        {
            name: "reverse",
            kind: vscode.CompletionItemKind.Function,
            detail: "Reverse array/string",
        },
        {
            name: "find",
            kind: vscode.CompletionItemKind.Function,
            detail: "Find element",
        },
        {
            name: "contains",
            kind: vscode.CompletionItemKind.Function,
            detail: "Check if contains",
        },
        {
            name: "join",
            kind: vscode.CompletionItemKind.Function,
            detail: "Join array to string",
        },
        {
            name: "split",
            kind: vscode.CompletionItemKind.Function,
            detail: "Split string to array",
        },
        {
            name: "abs",
            kind: vscode.CompletionItemKind.Function,
            detail: "Absolute value",
        },
        {
            name: "min",
            kind: vscode.CompletionItemKind.Function,
            detail: "Minimum value",
        },
        {
            name: "max",
            kind: vscode.CompletionItemKind.Function,
            detail: "Maximum value",
        },
        {
            name: "floor",
            kind: vscode.CompletionItemKind.Function,
            detail: "Round down",
        },
        {
            name: "ceil",
            kind: vscode.CompletionItemKind.Function,
            detail: "Round up",
        },
        {
            name: "round",
            kind: vscode.CompletionItemKind.Function,
            detail: "Round to nearest",
        },
        {
            name: "sqrt",
            kind: vscode.CompletionItemKind.Function,
            detail: "Square root",
        },
        { name: "pow", kind: vscode.CompletionItemKind.Function, detail: "Power" },
        {
            name: "random",
            kind: vscode.CompletionItemKind.Function,
            detail: "Random 0-1",
        },
        {
            name: "randint",
            kind: vscode.CompletionItemKind.Function,
            detail: "Random integer",
        },
        {
            name: "upper",
            kind: vscode.CompletionItemKind.Function,
            detail: "Uppercase string",
        },
        {
            name: "lower",
            kind: vscode.CompletionItemKind.Function,
            detail: "Lowercase string",
        },
        {
            name: "trim",
            kind: vscode.CompletionItemKind.Function,
            detail: "Trim whitespace",
        },
        {
            name: "replace",
            kind: vscode.CompletionItemKind.Function,
            detail: "Replace in string",
        },
        {
            name: "read_file",
            kind: vscode.CompletionItemKind.Function,
            detail: "Read file",
        },
        {
            name: "write_file",
            kind: vscode.CompletionItemKind.Function,
            detail: "Write file",
        },
        {
            name: "file_exists",
            kind: vscode.CompletionItemKind.Function,
            detail: "Check file exists",
        },
        {
            name: "json_parse",
            kind: vscode.CompletionItemKind.Function,
            detail: "Parse JSON",
        },
        {
            name: "json_stringify",
            kind: vscode.CompletionItemKind.Function,
            detail: "To JSON string",
        },
        {
            name: "time",
            kind: vscode.CompletionItemKind.Function,
            detail: "Current timestamp",
        },
        {
            name: "sleep",
            kind: vscode.CompletionItemKind.Function,
            detail: "Pause execution",
        },
        {
            name: "assert",
            kind: vscode.CompletionItemKind.Function,
            detail: "Assert condition",
        },
        {
            name: "range",
            kind: vscode.CompletionItemKind.Function,
            detail: "Create range",
        },
    ];
    // Keywords
    const keywords = [
        { name: "if", kind: vscode.CompletionItemKind.Keyword },
        { name: "else", kind: vscode.CompletionItemKind.Keyword },
        { name: "for", kind: vscode.CompletionItemKind.Keyword },
        { name: "while", kind: vscode.CompletionItemKind.Keyword },
        { name: "do", kind: vscode.CompletionItemKind.Keyword },
        { name: "loop", kind: vscode.CompletionItemKind.Keyword },
        { name: "break", kind: vscode.CompletionItemKind.Keyword },
        { name: "continue", kind: vscode.CompletionItemKind.Keyword },
        { name: "return", kind: vscode.CompletionItemKind.Keyword },
        { name: "match", kind: vscode.CompletionItemKind.Keyword },
        { name: "switch", kind: vscode.CompletionItemKind.Keyword },
        { name: "case", kind: vscode.CompletionItemKind.Keyword },
        { name: "default", kind: vscode.CompletionItemKind.Keyword },
        { name: "try", kind: vscode.CompletionItemKind.Keyword },
        { name: "catch", kind: vscode.CompletionItemKind.Keyword },
        { name: "finally", kind: vscode.CompletionItemKind.Keyword },
        { name: "throw", kind: vscode.CompletionItemKind.Keyword },
        { name: "class", kind: vscode.CompletionItemKind.Keyword },
        { name: "extends", kind: vscode.CompletionItemKind.Keyword },
        { name: "new", kind: vscode.CompletionItemKind.Keyword },
        { name: "this", kind: vscode.CompletionItemKind.Keyword },
        { name: "self", kind: vscode.CompletionItemKind.Keyword },
        { name: "super", kind: vscode.CompletionItemKind.Keyword },
        { name: "import", kind: vscode.CompletionItemKind.Keyword },
        { name: "as", kind: vscode.CompletionItemKind.Keyword },
        { name: "from", kind: vscode.CompletionItemKind.Keyword },
        { name: "enum", kind: vscode.CompletionItemKind.Keyword },
        { name: "typeof", kind: vscode.CompletionItemKind.Keyword },
        { name: "instanceof", kind: vscode.CompletionItemKind.Keyword },
        { name: "flex", kind: vscode.CompletionItemKind.Keyword },
        { name: "lit", kind: vscode.CompletionItemKind.Keyword },
        { name: "yeet", kind: vscode.CompletionItemKind.Keyword },
        { name: "fuse", kind: vscode.CompletionItemKind.Keyword },
        { name: "pkg", kind: vscode.CompletionItemKind.Keyword },
        { name: "syntax", kind: vscode.CompletionItemKind.Keyword },
    ];
    // Constants
    const constants = [
        { name: "true", kind: vscode.CompletionItemKind.Constant },
        { name: "false", kind: vscode.CompletionItemKind.Constant },
        { name: "null", kind: vscode.CompletionItemKind.Constant },
        {
            name: "nocap",
            kind: vscode.CompletionItemKind.Constant,
            detail: "true (slang)",
        },
        {
            name: "cap",
            kind: vscode.CompletionItemKind.Constant,
            detail: "false (slang)",
        },
        {
            name: "PI",
            kind: vscode.CompletionItemKind.Constant,
            detail: "3.14159...",
        },
        {
            name: "E",
            kind: vscode.CompletionItemKind.Constant,
            detail: "2.71828...",
        },
    ];
    // Types
    const types = [
        { name: "String", kind: vscode.CompletionItemKind.Class },
        { name: "Int", kind: vscode.CompletionItemKind.Class },
        { name: "Float", kind: vscode.CompletionItemKind.Class },
        { name: "Boolean", kind: vscode.CompletionItemKind.Class },
        { name: "Array", kind: vscode.CompletionItemKind.Class },
        { name: "Object", kind: vscode.CompletionItemKind.Class },
        { name: "Any", kind: vscode.CompletionItemKind.Class },
    ];
    // Add all completions
    [...builtins, ...keywords, ...constants, ...types].forEach((item) => {
        const completion = new vscode.CompletionItem(item.name, item.kind);
        if ("detail" in item) {
            completion.detail = item.detail;
        }
        completions.push(completion);
    });
    return completions;
}
function updateConfiguration() {
    // Configuration updated - could refresh features here
    console.log("GucciLang configuration updated");
}
function deactivate() {
    if (outputChannel) {
        outputChannel.dispose();
    }
    if (statusBarItem) {
        statusBarItem.dispose();
    }
}
//# sourceMappingURL=extension.js.map