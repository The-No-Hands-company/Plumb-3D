//! # Parametric Design Tables & Global Expression Variables Subsystem
//!
//! Provides a mathematical expression parser, topological dependency resolver,
//! cycle detection, parametric configuration families, and CSV/TSV table interchange.

pub mod lexer;
pub mod parser;
pub mod table;

pub use lexer::{Lexer, LexerError, Token, UnitType};
pub use parser::{BinaryOp, Expr, ExpressionError, Parser, UnaryOp};
pub use table::{DesignConfiguration, DesignTable, VariableDefinition, VariableEnvironment};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_lexer_and_units() {
        let mut lexer = Lexer::new("50mm + 2.5in * (10 - 3)");
        let tokens = lexer.tokenize().expect("Lexer should succeed");
        assert!(tokens.contains(&Token::Number(50.0)));
        assert!(tokens.contains(&Token::Unit(UnitType::Mm)));
        assert!(tokens.contains(&Token::Plus));
        assert!(tokens.contains(&Token::Number(2.5)));
        assert!(tokens.contains(&Token::Unit(UnitType::In)));
    }

    #[test]
    fn test_expression_arithmetic_and_precedence() {
        let ast = Parser::parse_str("10 + 2 * 3 ^ 2").expect("Parse ok");
        let symbols = HashMap::new();
        let val = ast.evaluate(&symbols).expect("Eval ok");
        // 10 + 2 * (3^2) = 10 + 2 * 9 = 28
        assert_eq!(val, 28.0);
    }

    #[test]
    fn test_math_functions_and_units() {
        let ast = Parser::parse_str("sqrt(16) + min(10, 20) + 1in").expect("Parse ok");
        let symbols = HashMap::new();
        let val = ast.evaluate(&symbols).expect("Eval ok");
        // 4 + 10 + 25.4 = 39.4
        assert!((val - 39.4).abs() < 1e-6);
    }

    #[test]
    fn test_variable_environment_and_topological_sort() {
        let mut env = VariableEnvironment::new();
        env.set_variable("Thickness", "2.5", UnitType::Mm, "Base wall thickness")
            .unwrap();
        env.set_variable("Width", "Thickness * 10", UnitType::Mm, "Overall width")
            .unwrap();
        env.set_variable(
            "HoleDia",
            "Width * 0.2 + 1.0",
            UnitType::Mm,
            "Hole diameter",
        )
        .unwrap();

        assert_eq!(env.get_value("Thickness"), Some(2.5));
        assert_eq!(env.get_value("Width"), Some(25.0));
        assert_eq!(env.get_value("HoleDia"), Some(6.0));
    }

    #[test]
    fn test_circular_dependency_cycle_detection() {
        let mut env = VariableEnvironment::new();
        env.set_variable("A", "B + 10", UnitType::Mm, "").unwrap();
        let res = env.set_variable("B", "A * 2", UnitType::Mm, "");
        assert!(res.is_err());
        assert!(!env.variables.get("B").unwrap().is_valid);
    }

    #[test]
    fn test_design_table_csv_roundtrip() {
        let csv_src = "Configuration,Length,Width,Thickness\nSmall,30.0,20.0,1.5\nMedium,60.0,40.0,2.0\nLarge,100.0,80.0,3.0\n";
        let mut dt = DesignTable::from_csv(csv_src).expect("CSV should parse");
        assert_eq!(dt.configurations.len(), 3);
        assert_eq!(dt.active_configuration, "Small");

        let mut env = VariableEnvironment::new();
        dt.set_active_configuration("Medium", &mut env).unwrap();
        assert_eq!(env.get_value("Length"), Some(60.0));
        assert_eq!(env.get_value("Width"), Some(40.0));
        assert_eq!(env.get_value("Thickness"), Some(2.0));

        let exported = dt.to_csv();
        assert_eq!(exported, csv_src);
    }
}
