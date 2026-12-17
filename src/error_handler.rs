use crate::token::{Token, TokenType};

static mut ERROR: bool = false;

pub fn hadError() -> bool {
	unsafe {
		ERROR
	}
}

pub fn setError(error: bool) {
	unsafe {
		ERROR = error;
	}
}

pub fn errorToken(token: &Token, message: &str) {
	if token.tokenType == TokenType::EOF {
		error(token.line, "eof", message);
	} else {
		error(token.line, token.lexeme.as_str(), message);
	}
}

pub fn error(line: usize, location: &str, message: &str) {
	eprintln!("[line {}] Error ({}): {}", line, location, message);
	unsafe { ERROR = true }
}
