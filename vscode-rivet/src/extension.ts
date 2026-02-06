import * as path from 'path';
import { workspace, ExtensionContext } from 'vscode';

import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
    TransportKind
} from 'vscode-languageclient/node';

let client: LanguageClient;

export function activate(context: ExtensionContext) {
    // Path to the language server binary
    // In development, this uses the cargo build
    const serverCommand = path.join(
        context.extensionPath,
        '..',
        '..',
        'target',
        'release',
        'rivet-lsp'
    );

    // If the extension is launched in debug mode then the debug server options are used
    // Otherwise the run options are used
    const serverOptions: ServerOptions = {
        run: { command: serverCommand, transport: TransportKind.stdio },
        debug: {
            command: serverCommand,
            transport: TransportKind.stdio,
        }
    };

    // Options to control the language client
    const clientOptions: LanguageClientOptions = {
        // Register the server for Rivet documents
        documentSelector: [{ scheme: 'file', language: 'rivet' }],
        synchronize: {
            // Notify the server about file changes to '.rv files contained in the workspace
            fileEvents: workspace.createFileSystemWatcher('**/.rv')
        }
    };

    // Create the language client and start the client.
    client = new LanguageClient(
        'rivetLanguageServer',
        'Rivet Language Server',
        serverOptions,
        clientOptions
    );

    // Start the client. This will also launch the server
    client.start();
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) {
        return undefined;
    }
    return client.stop();
}
