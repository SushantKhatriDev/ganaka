#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalcError {
    Syntax(SyntaxError),
    Math(MathError),
    Stack(StackError),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntaxError {
    UnexpectedToken,
    UnbalancedParen,
    WrongDecimalMark,
    EmptyExpression,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MathError {
    DivisionByZero,
    Overflow,
    Underflow,
    DomainError,
    FactorialTooLarge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StackError {
    TooDeep,
    TooManyTokens,
}
