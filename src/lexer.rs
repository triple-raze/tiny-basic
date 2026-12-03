use std::str::CharIndices;
use std::iter::Peekable;

use crate::error::Error;
use crate::token::{Literal, Span, Token, TokenKind};

const INTERNAL_EOF_ERR_MSG: &'static str = "It should be impossible to get this error. These is bug somewhere in tokenize function(s).";

/// Required for detecting operators
const OPERATOR_CHARS: &[char] = &['+', '-', '*', '/', '=', '<', '>'];

fn prepare_src(src: &str) -> String {
    let mut in_string = false;

    let mut new_source = String::with_capacity(src.len());

    for ch in src.chars() {
        match ch {
            '"' => {
                in_string = !in_string;
                new_source.push('"');
            }
            _ => {
                // Doesnt change character if in users string
                if in_string {
                    new_source.push(ch);
                }
                // Makes character uppercase cuz basic is case insensitive and it removes inconsistency
                else {
                    new_source.push(ch.to_ascii_uppercase())
                }
            }
        }
    }

    new_source
}

// All tokenize_* functions should be used one character before the lexeme.
// For achieving this in tokenize() function, you need to peek at character instead of using next()
// and then, in match statement, you should use helper function on same iterator

type CharIter<'a> = Peekable<CharIndices<'a>>;

fn tokenize_keyword_or_ident(chars: &mut CharIter) -> Token {
    let (start_pos, first_ch) = chars.next().expect(INTERNAL_EOF_ERR_MSG);
    let mut end_pos = start_pos; 

    let mut lexeme = String::from(first_ch);

    while let Some(&(pos, ch)) = chars.peek() {
        if !ch.is_ascii_alphanumeric() {
            break;
        };
        chars.next();
        end_pos = pos; // Position from last iteration (optimized by LLVM)
        lexeme.push(ch);
    }

    let kind = TokenKind::from_lexeme(lexeme.as_str());
    let span = Span { start: start_pos as u32, end: end_pos as u32};

    Token { kind, span }
}

fn tokenize_operator<'a>(chars: &mut CharIter) -> Result<Token, Error> {
    let (start_pos, first_ch) = chars.next().expect(INTERNAL_EOF_ERR_MSG);
    let mut end_pos = start_pos;

    let mut lexeme = String::from(first_ch);


    if let Some(&(_, second_ch)) = chars.peek() {
        if OPERATOR_CHARS.contains(&second_ch){
            chars.next();
            lexeme.push(second_ch);
            end_pos += 1;
        };
}
    let op = lexeme.as_str();

    let kind = TokenKind::from_lexeme(op);
    let span = Span { start: start_pos as u32, end: end_pos as u32};

    if !TokenKind::OPERATORS.contains(&op) {
        return Err(Error::UnexpectedToken(kind));
    };

    Ok(Token {kind, span})
}

fn tokenize_punctuator(chars: &mut CharIter) -> Token {
    let (pos, ch) = chars.next().expect(INTERNAL_EOF_ERR_MSG);

    let kind = TokenKind::from_char_lexeme(ch);
    let span = Span {start: pos as u32, end: pos as u32};

    Token { kind, span }
}

fn tokenize_str(chars: &mut CharIter) -> Result<Token, Error> {
    // Also skipping first quote
    let (start_pos, _) = chars.next().expect(INTERNAL_EOF_ERR_MSG);
    let end_pos;

    let mut string = String::new();

    loop {
        match chars.next() {
            Some((pos, '"')) => {
                end_pos = pos; 
                break;
            }
            Some((_, ch)) => {
                string.push(ch);
            }
            None => {
                return Err(Error::UnclosedString);
            }
        }
    }

    let kind = TokenKind::Literal(Literal::Str);
    let span = Span {start: start_pos as u32, end: end_pos as u32};

    let token = Token { kind, span };
    Ok(token)
}

fn tokenize_num(chars: &mut CharIter) -> Result<Token, Error> {
    let &(start_pos, _) = chars.peek().expect(INTERNAL_EOF_ERR_MSG);
    let mut end_pos = start_pos;

    let mut lexeme = String::with_capacity(5); // Maximum of 5 characters in i16

    while let Some(&(pos, ch)) = chars.peek() {
        if !ch.is_ascii_digit() {
            end_pos = pos;
            break;
        }
        chars.next();
        lexeme.push(ch);
    }

    let kind = TokenKind::Literal(Literal::Num);
    let span = Span {start: start_pos as u32, end: end_pos as u32};

    Ok(Token {kind, span})
}

pub fn tokenize(src: &str) -> Result<Vec<Token>, Error> {
    let src = prepare_src(src);
    let mut chars = src.char_indices().peekable();

    let mut tokens: Vec<Token> = Vec::new();

    while let Some(&(_, ch)) = chars.peek() {
        // Function inside this match statement iterates through char
        let token = match ch {
            // Cases that does return token
            'a'..='z' | 'A'..='Z' => tokenize_keyword_or_ident(&mut chars),
            '"' => tokenize_str(&mut chars)?,
            '0'..='9' => tokenize_num(&mut chars)?,
            ch if TokenKind::PUNCTUATORS.contains(&ch) => tokenize_punctuator(&mut chars),
            ch if OPERATOR_CHARS.contains(&ch) => tokenize_operator(&mut chars)?,

            // Cases that doesnt returns token
            ch if ch.is_whitespace() => {
                // Skipping
                chars.next();
                continue;
            }
            _ => {
                return Err(Error::UnexpectedChar(ch));
            }
        };

        // Removing commentaries from code
        if token.kind == TokenKind::Rem {
            while let Some((_, ch)) = chars.next() {
                if ch == '\n' {
                    break;
                }
            }
        } else {
            tokens.push(token);
        }
    }

    return Ok(tokens);
}
