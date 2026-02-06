## Pest Grammar

```
// =========================
//  Rivet Pest Grammar
//  Save as: src/rivet.pest
// =========================
//
// Notes:
// - Whitespace + comments are silent.
// - Normal functions allow patterns in parameters.
// - WASM boundary functions (import/export) allow ABI-safe params only: ident ":" ty.
// - Collections:
//    Vec literal: [a, b, ..xs]
//    Map literal: { k => v, ..m }    (also used for blocks, disambiguated by parsing context)
//    Set literal: set{ a, b, ..xs }
// - Allocation literal: @{ field: expr, ... }
// - opt unwrap trap: x!
// - safe indexing: xs[?i] returns opt
// - concat: xs ++ ys
// - identity comparison: a is b
//

WHITESPACE = _{ " " | "\t" | NEWLINE }
NEWLINE    = _{ "\r\n" | "\n" }
COMMENT    = _{ line_comment | block_comment }
line_comment  = _{ "//" ~ (!NEWLINE ~ ANY)* }
block_comment = _{ "/*" ~ (!"*/" ~ ANY)* ~ "*/" }

SOI = _{ ^ }
EOI = _{ $ }

// ---------- Top-level ----------
program    = { SOI ~ item* ~ EOI }

item       = _{
    attrs? ~ (
        wasm_import_decl
      | wasm_export_fn
      | module_decl
      | use_decl
      | struct_decl
      | enum_decl
      | trait_decl
      | impl_decl
      | fn_decl
      | const_decl
      | type_alias
    )
}

attrs      = { attribute+ }
attribute  = { "#[" ~ ident ~ ( "(" ~ (!")" ~ ANY)* ~ ")" )? ~ "]" }

// ---------- Modules / Use ----------
module_decl = { "mod" ~ ident ~ (";" | block) }
use_decl    = { "use" ~ path ~ ";" }

// ---------- Const / Type alias ----------
const_decl  = { "const" ~ ident ~ ":" ~ ty ~ "=" ~ expr ~ ";" }
type_alias  = { "type" ~ ident ~ "=" ~ ty ~ ";" }

// ---------- WASM boundary ----------
wasm_import_decl = { "wasm" ~ "import" ~ wasm_module_name ~ "{" ~ wasm_import_item* ~ "}" }
wasm_module_name = { string_lit } // e.g. "env" or "wasi_snapshot_preview1"

wasm_import_item = _{ attrs? ~ wasm_import_fn }

// Imports are signatures only, with ABI-safe params, optional rename.
wasm_import_fn     = { "fn" ~ ident ~ "(" ~ abi_params? ~ ")" ~ ret_ty? ~ wasm_import_rename? ~ ";" }
wasm_import_rename = { "as" ~ string_lit }  // fn log(s: Str) as "console_log";

// Exported functions: ABI-safe params, must have body.
wasm_export_fn   = { "wasm" ~ "export" ~ fn_decl_exported }
fn_decl_exported = { "fn" ~ ident ~ fn_generics? ~ "(" ~ abi_params? ~ ")" ~ ret_ty? ~ block }

// ABI-safe params (WASM boundary): ident ":" ty only (optionally "mut")
abi_params   = { abi_param ~ ("," ~ abi_param)* ~ ","? }
abi_param    = { mut_kw? ~ ident ~ ":" ~ ty }

// ---------- Declarations ----------
struct_decl = { "struct" ~ ident ~ struct_body }
struct_body = { "{" ~ field_decl* ~ "}" }
field_decl  = { attrs? ~ mut_kw? ~ ident ~ ":" ~ ty ~ ","? }
mut_kw      = { "mut" }

enum_decl   = { "enum" ~ ident ~ "{" ~ enum_variant* ~ "}" }
enum_variant = { attrs? ~ ident ~ ( "(" ~ ty_list? ~ ")" )? ~ ","? }

trait_decl  = { "trait" ~ ident ~ "{" ~ trait_item* ~ "}" }
trait_item  = _{
    attrs? ~ (
        fn_sig ~ ";"
      | const_decl
      | type_alias
    )
}

impl_decl   = { "impl" ~ impl_head ~ "{" ~ impl_item* ~ "}" }
impl_head   = { (ident ~ "for" ~ ty) | ty }
impl_item   = _{ attrs? ~ (fn_decl | const_decl | type_alias) }

fn_decl     = { "fn" ~ ident ~ fn_generics? ~ "(" ~ params? ~ ")" ~ ret_ty? ~ (block | ";") }
fn_sig      = { "fn" ~ ident ~ fn_generics? ~ "(" ~ params? ~ ")" ~ ret_ty? }

fn_generics   = { "<" ~ generic_param ~ ("," ~ generic_param)* ~ ">" }
generic_param = { ident ~ (":" ~ trait_bounds)? }
trait_bounds  = { path ~ ("+" ~ path)* }

// Normal params allow patterns + self
params     = { param ~ ("," ~ param)* ~ ","? }
param      = { (("self" ~ (":" ~ ty)?) | (pat ~ ":" ~ ty)) }

ret_ty     = { "->" ~ ty }

// ---------- Types ----------
ty         = _{ fn_ty | opt_ty | ref_ty | weak_ty | tuple_ty | named_ty | never_ty }
never_ty   = { "!" }

opt_ty     = { "opt" ~ ty }                  // opt T
ref_ty     = { "ref" ~ ty }                  // ref T
weak_ty    = { "weak" ~ ty }                 // weak T

fn_ty      = { "fn" ~ "(" ~ ty_list? ~ ")" ~ ret_ty? }  // function type

tuple_ty   = { "(" ~ ty ~ ("," ~ ty)+ ~ ","? ~ ")" }    // (T, U, ...)

ty_list    = { ty ~ ("," ~ ty)* ~ ","? }

named_ty   = { path ~ ty_args? ~ qmark? }               // Foo, Vec<i32>, Node?
ty_args    = { "<" ~ ty ~ ("," ~ ty)* ~ ","? ~ ">" }
qmark      = { "?" }                                    // sugar for opt at type level

// ---------- Blocks & statements ----------
block      = { "{" ~ stmt* ~ expr? ~ "}" }

stmt       = _{
    let_stmt
  | for_stmt
  | while_stmt
  | return_stmt
  | break_stmt
  | continue_stmt
  | expr_stmt
}

let_stmt   = { "let" ~ mut_kw? ~ pat ~ (":" ~ ty)? ~ ("=" ~ expr)? ~ ";" }
for_stmt   = { "for" ~ pat ~ "in" ~ expr ~ block }
while_stmt = { "while" ~ expr ~ block }

return_stmt   = { "return" ~ expr? ~ ";" }
break_stmt    = { "break" ~ expr? ~ ";" }
continue_stmt = { "continue" ~ ";" }

expr_stmt  = { expr ~ ";" }

// ---------- Patterns ----------
pat        = _{ pat_or }
pat_or     = { pat_atom ~ ("|" ~ pat_atom)* }

pat_atom   = _{
    "_"                         // wildcard
  | "none"                      // none
  | "some" ~ "(" ~ pat ~ ")"    // some(x)
  | tuple_pat
  | struct_pat
  | literal
  | ident
}

tuple_pat  = { "(" ~ pat ~ ("," ~ pat)+ ~ ","? ~ ")" }
struct_pat = { path ~ "{" ~ struct_pat_field* ~ "}" }
struct_pat_field = { (ident ~ (":" ~ pat)?) ~ ","? }

// ---------- Expressions (precedence climbing) ----------
expr       = { assign }

assign     = { coalesce ~ (assign_op ~ assign)? }
assign_op  = _{ "=" | "+=" | "-=" | "*=" | "/=" | "%=" }

coalesce   = { logic_or ~ ( "??" ~ logic_or )* } // optional nil-coalescing sugar

logic_or   = { logic_and ~ ( "||" ~ logic_and )* }
logic_and  = { equality ~ ( "&&" ~ equality )* }

equality   = { compare ~ ( ( "==" | "!=" | "is" ) ~ compare )* }
compare    = { add ~ ( ( "<=" | ">=" | "<" | ">" ) ~ add )* }

add        = { mul ~ ( ( "+" | "-" | "++" ) ~ mul )* }
mul        = { unary ~ ( ( "*" | "/" | "%" ) ~ unary )* }

unary      = { ( "!" | "-" )* ~ postfix }

postfix    = { primary ~ postfix_op* }
postfix_op = _{
    call_args
  | member_access
  | index_access
  | unwrap_bang
}

unwrap_bang   = { "!" }                        // x!  (opt unwrap trap)
member_access = { "." ~ ident }                // x.y
call_args     = { "(" ~ arg_list? ~ ")" }      // f(...)
index_access  = { "[" ~ safe_index? ~ expr ~ "]" }
safe_index    = { "?" }                        // xs[?i] returns opt

arg_list   = { expr ~ ("," ~ expr)* ~ ","? }

// ---------- Primary forms ----------
primary    = _{
    literal
  | path_expr
  | paren_expr
  | block_expr
  | if_expr
  | match_expr
  | fn_expr
  | alloc_expr
  | vec_lit
  | map_lit
  | set_lit
}

path_expr  = { path }                          // variable or qualified name
paren_expr = { "(" ~ expr ~ ")" }
block_expr = { block }

if_expr    = { "if" ~ expr ~ block ~ ("else" ~ (if_expr | block))? }

match_expr = { "match" ~ expr ~ "{" ~ match_arm* ~ "}" }
match_arm  = { pat ~ "=>" ~ (expr | block) ~ ","? }

fn_expr    = { "fn" ~ "(" ~ params? ~ ")" ~ ret_ty? ~ block }  // anonymous fn

alloc_expr = { "@{" ~ struct_init_fields? ~ "}" }              // @{ x: 1, y: 2 }
struct_init_fields = { struct_init_field ~ ("," ~ struct_init_field)* ~ ","? }
struct_init_field  = { ident ~ ":" ~ expr }

// ---------- Collection literals ----------
vec_lit    = { "[" ~ vec_items? ~ "]" }
vec_items  = { vec_item ~ ("," ~ vec_item)* ~ ","? }
vec_item   = _{ spread | expr }
spread     = { ".." ~ expr }                                   // ..xs

map_lit    = { "{" ~ map_items? ~ "}" }                        // { k => v, ..m }
map_items  = { map_item ~ ("," ~ map_item)* ~ ","? }
map_item   = _{ spread | map_pair }
map_pair   = { expr ~ "=>" ~ expr }

set_lit    = { "set" ~ "{" ~ set_items? ~ "}" }
set_items  = { set_item ~ ("," ~ set_item)* ~ ","? }
set_item   = _{ spread | expr }

// ---------- Literals ----------
literal    = _{ bool_lit | number_lit | string_lit | char_lit }

bool_lit   = { "true" | "false" }

number_lit = @{
    hex_lit
  | float_lit
  | int_lit
}
hex_lit    = { "0x" ~ ASCII_HEX_DIGIT+ }
int_lit    = { ASCII_DIGIT+ }
float_lit  = { ASCII_DIGIT+ ~ "." ~ ASCII_DIGIT+ ~ float_exp? }
float_exp  = { ("e" | "E") ~ ("+" | "-")? ~ ASCII_DIGIT+ }

string_lit = @{ "\"" ~ ( "\\\"" | "\\n" | "\\t" | "\\\\" | (!"\"" ~ ANY) )* ~ "\"" }
char_lit   = @{ "'" ~ ( "\\'" | "\\n" | "\\t" | "\\\\" | (!"'" ~ ANY) ) ~ "'" }

// ---------- Identifiers & paths ----------
ident      = @{ !keyword ~ (ASCII_ALPHA | "_") ~ (ASCII_ALPHANUMERIC | "_")* }
path       = { ident ~ ("::" ~ ident)* }

keyword    = _{
    "fn" | "let" | "mut" | "struct" | "enum" | "trait" | "impl" | "for"
  | "match" | "if" | "else" | "while" | "in"
  | "return" | "break" | "continue"
  | "mod" | "use" | "type" | "const"
  | "ref" | "weak" | "opt"
  | "some" | "none"
  | "true" | "false"
  | "set" | "is"
  | "wasm" | "import" | "export" | "as"
}
```
