#!/usr/bin/env node
/**
 * Example of using the Rivet compiler from Node.js
 *
 * Run: node examples/node-example.js
 */

// This would work after building the NAPI bindings:
// const { RivetCompiler } = require('../index');

// For now, demonstrate the expected API:
console.log('Rivet Compiler Node.js Example\n');

const exampleSource = `
wasm import "env" {
    fn print_i32(x: i32);
}

wasm export fn multiply(a: i32, b: i32) {
    print_i32(a * b);
}
`;

console.log('Example Rivet source:');
console.log(exampleSource);

console.log('\nTo use the compiler:');
console.log('1. Run: npm run build');
console.log('2. Then in your code:');
console.log(`
const { RivetCompiler } = require('@rivet-lang/language-server');

const compiler = new RivetCompiler();

// Compile to WASM
try {
    const wasm = compiler.compile(exampleSource);
    console.log('Compiled successfully! WASM size:', wasm.length, 'bytes');
} catch (error) {
    console.error('Compilation error:', error.message);
}

// Check for errors
const diagnostics = compiler.check(exampleSource);
if (diagnostics.length > 0) {
    console.log('Diagnostics:');
    diagnostics.forEach(diag => {
        console.log(\`  Line \${diag.line}, Col \${diag.column}: \${diag.message}\`);
    });
} else {
    console.log('No errors found!');
}
`);

console.log('\nFor language server integration:');
console.log(`
const { LanguageServer } = require('@rivet-lang/language-server');

async function startServer() {
    const server = new LanguageServer();
    console.log('Starting Rivet language server...');
    await server.start();
}

startServer();
`);
