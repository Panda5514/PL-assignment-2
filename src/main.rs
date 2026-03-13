// Assignment 2: Boa Compiler
use im::HashMap;
use sexp::Atom::*;
use sexp::*;
use std::env;
use std::fs::File;
use std::io::prelude::*;

// ============= Abstract Syntax Tree =============

#[derive(Debug)]
enum Op1 {
    Add1,
    Sub1,
}

#[derive(Debug)]
enum Op2 {
    Plus,
    Minus,
    Times,
}

#[derive(Debug)]
enum Expr {
    Number(i32),
    Id(String),
    Let(Vec<(String, Expr)>, Box<Expr>),
    UnOp(Op1, Box<Expr>),
    BinOp(Op2, Box<Expr>, Box<Expr>),
}

// ============= Assembly Representation =============

#[derive(Debug)]
enum Val {
    Reg(Reg),
    Imm(i32),
    RegOffset(Reg, i32),
}

#[derive(Debug)]
enum Reg {
    RAX,
    RSP,
}

#[derive(Debug)]
enum Instr {
    IMov(Val, Val),
    IAdd(Val, Val),
    ISub(Val, Val),
    IMul(Val, Val),
}

// ============= Parsing =============

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => Expr::Number(i32::try_from(*n).unwrap_or_else(|_| panic!("Invalid"))),
        Sexp::Atom(S(id)) => {
            let reserved = ["let", "add1", "sub1"];
            if reserved.contains(&id.as_str()) {
                panic!("Invalid");
            }
            Expr::Id(id.clone())
        }
        Sexp::List(vec) => {
            match &vec[..] {
                [Sexp::Atom(S(op)), e] if op == "add1" => Expr::UnOp(Op1::Add1, Box::new(parse_expr(e))),
                [Sexp::Atom(S(op)), e] if op == "sub1" => Expr::UnOp(Op1::Sub1, Box::new(parse_expr(e))),
                [Sexp::Atom(S(op)), e1, e2] if op == "+" => Expr::BinOp(Op2::Plus, Box::new(parse_expr(e1)), Box::new(parse_expr(e2))),
                [Sexp::Atom(S(op)), e1, e2] if op == "-" => Expr::BinOp(Op2::Minus, Box::new(parse_expr(e1)), Box::new(parse_expr(e2))),
                [Sexp::Atom(S(op)), e1, e2] if op == "*" => Expr::BinOp(Op2::Times, Box::new(parse_expr(e1)), Box::new(parse_expr(e2))),
                [Sexp::Atom(S(op)), Sexp::List(bindings), body] if op == "let" => {
                    if bindings.is_empty() {
                        panic!("Invalid");
                    }
                    let mut parsed_bindings = Vec::new();
                    let mut seen = std::collections::HashSet::new();
                    
                    for b in bindings {
                        let (name, expr) = parse_bind(b);
                        if seen.contains(&name) {
                            panic!("Duplicate binding");
                        }
                        seen.insert(name.clone());
                        parsed_bindings.push((name, expr));
                    }
                    Expr::Let(parsed_bindings, Box::new(parse_expr(body)))
                }
                _ => panic!("Invalid"),
            }
        }
        _ => panic!("Invalid"),
    }
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(name)), e] => {
                let reserved = ["let", "add1", "sub1"];
                if reserved.contains(&name.as_str()) {
                    panic!("Invalid");
                }
                (name.clone(), parse_expr(e))
            }
            _ => panic!("Invalid"),
        },
        _ => panic!("Invalid"),
    }
}

// ============= Compilation =============

fn compile_to_instrs(e: &Expr, si: i32, env: &HashMap<String, i32>) -> Vec<Instr> {
    match e {
        Expr::Number(n) => vec![Instr::IMov(Val::Reg(Reg::RAX), Val::Imm(*n))],
        
        Expr::Id(name) => {
            let offset = env.get(name).unwrap_or_else(|| panic!("Unbound variable identifier {}", name));
            vec![Instr::IMov(Val::Reg(Reg::RAX), Val::RegOffset(Reg::RSP, *offset))]
        }
        
        Expr::UnOp(Op1::Add1, subexpr) => {
            let mut instrs = compile_to_instrs(subexpr, si, env);
            instrs.push(Instr::IAdd(Val::Reg(Reg::RAX), Val::Imm(1)));
            instrs
        }
        
        Expr::UnOp(Op1::Sub1, subexpr) => {
            let mut instrs = compile_to_instrs(subexpr, si, env);
            instrs.push(Instr::ISub(Val::Reg(Reg::RAX), Val::Imm(1)));
            instrs
        }
        
        Expr::BinOp(op, e1, e2) => {
            let mut instrs = compile_to_instrs(e1, si, env);
            instrs.push(Instr::IMov(Val::RegOffset(Reg::RSP, -8 * si), Val::Reg(Reg::RAX)));
            instrs.extend(compile_to_instrs(e2, si + 1, env));
            
            match op {
                Op2::Plus => {
                    instrs.push(Instr::IAdd(Val::Reg(Reg::RAX), Val::RegOffset(Reg::RSP, -8 * si)));
                }
                Op2::Times => {
                    instrs.push(Instr::IMul(Val::Reg(Reg::RAX), Val::RegOffset(Reg::RSP, -8 * si)));
                }
                Op2::Minus => {
                    instrs.push(Instr::IMov(Val::RegOffset(Reg::RSP, -8 * (si + 1)), Val::Reg(Reg::RAX)));
                    instrs.push(Instr::IMov(Val::Reg(Reg::RAX), Val::RegOffset(Reg::RSP, -8 * si)));
                    instrs.push(Instr::ISub(Val::Reg(Reg::RAX), Val::RegOffset(Reg::RSP, -8 * (si + 1))));
                }
            }
            instrs
        }
        
        Expr::Let(bindings, body) => {
            let mut instrs = Vec::new();
            let mut current_si = si;
            let mut current_env = env.clone();
            
            for (name, expr) in bindings {
                instrs.extend(compile_to_instrs(expr, current_si, &current_env));
                instrs.push(Instr::IMov(Val::RegOffset(Reg::RSP, -8 * current_si), Val::Reg(Reg::RAX)));
                current_env = current_env.update(name.clone(), -8 * current_si);
                current_si += 1;
            }
            
            instrs.extend(compile_to_instrs(body, current_si, &current_env));
            instrs
        }
    }
}

// ============= Code Generation =============

fn val_to_str(v: &Val) -> String {
    match v {
        Val::Reg(Reg::RAX) => String::from("rax"),
        Val::Reg(Reg::RSP) => String::from("rsp"),
        Val::Imm(n) => format!("{}", n),
        // Changed to {:+} so negative offsets render as [rsp - 16] rather than [rsp + -16]
        Val::RegOffset(Reg::RSP, offset) => format!("[rsp {:+}]", offset),
        Val::RegOffset(Reg::RAX, offset) => format!("[rax {:+}]", offset),
    }
}

fn instr_to_str(i: &Instr) -> String {
    match i {
        Instr::IMov(dst, src) => format!("mov {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::IAdd(dst, src) => format!("add {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::ISub(dst, src) => format!("sub {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::IMul(dst, src) => format!("imul {}, {}", val_to_str(dst), val_to_str(src)),
    }
}

fn compile(e: &Expr) -> String {
    let env: HashMap<String, i32> = HashMap::new();
    let instrs = compile_to_instrs(e, 2, &env);
    instrs
        .iter()
        .map(|i| instr_to_str(i))
        .collect::<Vec<String>>()
        .join("\n  ")
}

// ============= Main =============

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <input.snek> <output.s>", args[0]);
        std::process::exit(1);
    }

    let in_name = &args[1];
    let out_name = &args[2];

    let mut in_file = File::open(in_name)?;
    let mut in_contents = String::new();
    in_file.read_to_string(&mut in_contents)?;

    let sexp = parse(&in_contents).unwrap_or_else(|_| panic!("Invalid"));
    let expr = parse_expr(&sexp);
    let instrs = compile(&expr);

    let asm_program = format!(
        "section .text
global our_code_starts_here
our_code_starts_here:
  {}
  ret
",
        instrs
    );

    let mut out_file = File::create(out_name)?;
    out_file.write_all(asm_program.as_bytes())?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(s: &str) -> Expr {
        parse_expr(&parse(s).unwrap())
    }

    #[test]
    fn test_parse_number() {
        let expr = parse_str("42");
        match expr {
            Expr::Number(42) => (),
            _ => panic!("Expected Number(42), got {:?}", expr),
        }
    }

    #[test]
    fn test_parse_identifier() {
        let expr = parse_str("x");
        match expr {
            Expr::Id(name) => assert_eq!(name, "x"),
            _ => panic!("Expected Id(\"x\"), got {:?}", expr),
        }
    }

    #[test]
    fn test_parse_add1() {
        let expr = parse_str("(add1 5)");
        match expr {
            Expr::UnOp(Op1::Add1, _) => (),
            _ => panic!("Expected UnOp(Add1, ...), got {:?}", expr),
        }
    }

    #[test]
    fn test_parse_binary_plus() {
        let expr = parse_str("(+ 1 2)");
        match expr {
            Expr::BinOp(Op2::Plus, _, _) => (),
            _ => panic!("Expected BinOp(Plus, ...), got {:?}", expr),
        }
    }

    #[test]
    fn test_parse_let_simple() {
        let expr = parse_str("(let ((x 5)) x)");
        match expr {
            Expr::Let(bindings, _) => {
                assert_eq!(bindings.len(), 1);
                assert_eq!(bindings[0].0, "x");
            }
            _ => panic!("Expected Let, got {:?}", expr),
        }
    }

    #[test]
    fn test_parse_let_multiple_bindings() {
        let expr = parse_str("(let ((x 5) (y 6)) (+ x y))");
        match expr {
            Expr::Let(bindings, _) => {
                assert_eq!(bindings.len(), 2);
            }
            _ => panic!("Expected Let with 2 bindings, got {:?}", expr),
        }
    }

    #[test]
    #[should_panic(expected = "Duplicate binding")]
    fn test_duplicate_binding() {
        let expr = parse_str("(let ((x 1) (x 2)) x)");
        let env: HashMap<String, i32> = HashMap::new();
        compile_to_instrs(&expr, 2, &env);
    }

    #[test]
    #[should_panic(expected = "Unbound variable identifier y")]
    fn test_unbound_variable() {
        let expr = parse_str("y");
        let env: HashMap<String, i32> = HashMap::new();
        compile_to_instrs(&expr, 2, &env);
    }

    #[test]
    fn test_compile_number() {
        let expr = Expr::Number(42);
        let env: HashMap<String, i32> = HashMap::new();
        let instrs = compile_to_instrs(&expr, 2, &env);
        assert_eq!(instrs.len(), 1);
    }
}