#[derive(PartialEq, Clone, Copy, Debug)]
enum Token {
    Number(f64),
    Addition,
    // UnarySubtraction,
    Subtraction,
    Multiplication,
    Division,
    LeftParenthesis,
    RightParenthesis,
    Index,
}

impl Token {
    fn into_float(self) -> Option<f64> {
        match self {
            Self::Number(s) => Some(s),
            _ => None,
        }
    }
}

fn tokenisation(input: &str) -> Result<Vec<Token>, ()> {
    let chars = input.chars();

    let mut tokens = Vec::new();
    let mut token_buffer = Vec::new();

    let mut unary_sub = true;

    for token in chars {
        if token.is_numeric() {
            token_buffer.push(token);
            unary_sub = false;
            continue;
        }

        if token.is_ascii_punctuation() && token_buffer.len() > 0 {
            let stringified_token = token_buffer.iter().collect::<String>();
            let numerical_token = stringified_token.as_str().parse::<f64>().unwrap();
            tokens.push(Token::Number(numerical_token));
            token_buffer.clear();
        }

        if token == '+' {
            tokens.push(Token::Addition);
        } else if token == '-' {
            if unary_sub {
                token_buffer.push(token);
            } else {
                tokens.push(Token::Subtraction);
            }
        } else if token == '*' {
            tokens.push(Token::Multiplication);
        } else if token == '/' {
            tokens.push(Token::Division);
        } else if token == '(' {
            tokens.push(Token::LeftParenthesis);
        } else if token == ')' {
            tokens.push(Token::RightParenthesis);
        } else if token == '^' {
            tokens.push(Token::Index);
        } else if token == ' ' {
            continue;
        } else {
            println!(
                "WARN: cannot use '{}' in expressions. Character has been ignored.",
                token
            );
            continue;
        }

        unary_sub = true;
    }

    if token_buffer.len() > 0 {
        let stringified_token = token_buffer.iter().collect::<String>();
        let numerical_token = stringified_token.as_str().parse::<f64>().unwrap();
        tokens.push(Token::Number(numerical_token));
        token_buffer.clear();
    }

    if tokens.len() < 1 {
        return Err(());
    }

    Ok(tokens)
}

fn shunting_yard(infix: Vec<Token>) -> Result<Vec<Token>, ()> {
    let mut output: Vec<Token> = Vec::new();
    let mut stack: Vec<Token> = Vec::new();

    for token in infix {
        // dbg!(&token);
        match token {
            Token::Number(_) => output.push(token),
            Token::Addition | Token::Subtraction => {
                if stack.len() > 0 {
                    if stack[0] == Token::Index
                        || stack[0] == Token::Multiplication
                        || stack[0] == Token::Division
                    {
                        while stack[0] == Token::Index
                            || stack[0] == Token::Multiplication
                            || stack[0] == Token::Division
                            || stack[0] == Token::Addition
                            || stack[0] == Token::Subtraction
                        {
                            output.push(stack[0]);
                            stack.remove(0);

                            if stack.len() == 0 {
                                break;
                            }
                        }
                    }
                }
                stack.insert(0, token)
            }
            Token::Multiplication | Token::Division => {
                if stack.len() > 0 {
                    if stack[0] == Token::Index {
                        while stack[0] == Token::Index
                            || stack[0] == Token::Multiplication
                            || stack[0] == Token::Division
                        {
                            output.push(stack[0]);
                            stack.remove(0);

                            if stack.len() == 0 {
                                break;
                            }
                        }
                    }
                }
                stack.insert(0, token);
            }
            Token::RightParenthesis => {
                if stack.len() > 0 {
                    while stack[0] != Token::LeftParenthesis {
                        output.push(stack[0]);
                        stack.remove(0);
                    }
                    stack.remove(0);
                }
            }
            _ => stack.insert(0, token),
        }

        // dbg!(&output);
    }

    for token in stack {
        if token == Token::LeftParenthesis {
            return Err(());
        }
        output.push(token);
    }

    Ok(output)
}

fn calculate(mut input: Vec<Token>) -> f64 {
    // let mut input = postfix;
    let mut stack = Vec::new();

    while input.len() > 0 {
        match input[0] {
            Token::Number(_) => {
                stack.insert(0, input[0]);
            }
            Token::Addition => {
                let a = stack[1].into_float().unwrap();
                let b = stack[0].into_float().unwrap();
                stack[0] = Token::Number(a + b);
                stack.remove(1);
            }
            Token::Subtraction => {
                let a = stack[1].into_float().unwrap();
                let b = stack[0].into_float().unwrap();
                stack[0] = Token::Number(a - b);
                stack.remove(1);
            }
            Token::Multiplication => {
                let a = stack[1].into_float().unwrap();
                let b = stack[0].into_float().unwrap();
                stack[0] = Token::Number(a * b);
                stack.remove(1);
            }
            Token::Division => {
                let a = stack[1].into_float().unwrap();
                let b = stack[0].into_float().unwrap();
                stack[0] = Token::Number(a / b);
                stack.remove(1);
            }
            Token::Index => {
                let a = stack[1].into_float().unwrap();
                let b = stack[0].into_float().unwrap();
                stack[0] = Token::Number(a.powf(b));
                stack.remove(1);
            }
            _ => {}
        }

        input.remove(0);
    }

    stack[0].into_float().unwrap()
}

fn main() {
    loop {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let calculation = input.trim();

        if calculation.to_lowercase() == "quit" || calculation.to_lowercase() == "exit" {
            break;
        }

        let infix_vector = tokenisation(calculation);
        if infix_vector.is_err() {
            println!("ERR: Invalid expression.\n");
            continue;
        }

        let postfix_vector = shunting_yard(infix_vector.unwrap());
        if postfix_vector.is_err() {
            println!("ERR: Invalid expression.\n");
            continue;
        }

        let answer = calculate(postfix_vector.unwrap());

        println!("{}\n", answer);
    }
}
