#[cfg(test)]
mod formulas_parser_tests {
    use tue_2imf35_a1::formulas::Formula;

    const FALSE: &'static str = "false";
    
    #[test]
    fn test_false() {
        if let Err(err) = Formula::parse(FALSE) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const TRUE: &'static str = "true";

    #[test]
    fn test_true() {
        if let Err(err) = Formula::parse(TRUE) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const BOX: &'static str = "[a]true";

    #[test]
    fn test_box() {
        if let Err(err) = Formula::parse(BOX) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const BOXES: &'static str = "[a][b][c]true";

    #[test]
    fn test_boxes() {
        if let Err(err) = Formula::parse(BOXES) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const DIAMOND: &'static str = "<a>false";

    #[test]
    fn test_diamond() {
        if let Err(err) = Formula::parse(DIAMOND) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const DIAMONDS: &'static str = "<a><b><c>false";

    #[test]
    fn test_diamonds() {
        if let Err(err) = Formula::parse(DIAMONDS) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const DIAMONDS_AND_BOXES: &'static str = "[true]<true>true";

    #[test]
    fn test_diamonds_and_boxes() {
        if let Err(err) = Formula::parse(DIAMONDS_AND_BOXES) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const AND: &'static str = "(false && true)";

    #[test]
    fn test_and() {
        if let Err(err) = Formula::parse(AND) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }
    
    const AND_COMPLEX: &'static str = "([x]true && <b>false)";

    #[test]
    fn test_and_complex() {
        if let Err(err) = Formula::parse(AND_COMPLEX) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const OR: &'static str = "(false || true)";

    #[test]
    fn test_or() {
        if let Err(err) = Formula::parse(OR) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const OR_COMPLEX: &'static str = "([x]true || <b>false)";

    #[test]
    fn test_or_complex() {
        if let Err(err) = Formula::parse(OR_COMPLEX) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const NESTED_AND_ORS: &'static str = "([x]true || (<b>false && [c]false))";

    #[test]
    fn test_nested_and_ors() {
        if let Err(err) = Formula::parse(NESTED_AND_ORS) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const VAR_ONLY: &'static str = "X";

    #[test]
    fn test_var_only() {
        if let Err(err) = Formula::parse(VAR_ONLY) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const MU_VAR_ONLY: &'static str = "mu X. X";

    #[test]
    fn test_mu_var_only() {
        if let Err(err) = Formula::parse(MU_VAR_ONLY) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const MU_COMPLEX: &'static str = "mu X.(<a>X&&<b>false)";

    #[test]
    fn test_mu_complex() {
        if let Err(err) = Formula::parse(MU_COMPLEX) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const NU_VAR_ONLY: &'static str = "nu Y.Y";

    #[test]
    fn test_nu_var_only() {
        if let Err(err) = Formula::parse(NU_VAR_ONLY) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }

    const NU_COMPLEX: &'static str = "nu X.(<a>X&&<b>false)";

    #[test]
    fn test_nu_complex() {
        if let Err(err) = Formula::parse(NU_COMPLEX) {
            panic!("The parser rejected the string: {err:?}",);
        }
    }
}
