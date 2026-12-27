fn trim_me(input: &str) -> &str {
    // TODO: Remove whitespace from both ends of a string.
    input.trim()
}

fn compose_me(input: &str) -> String {
    // TODO: Add " world!" to the string! There are multiple ways to do this.
    format!("{input} world!")
}

fn replace_me(input: &str) -> String {
    // TODO: Replace "cars" in the string with "balloons".
    input.replace("cars", "balloons")
}

fn main() {
    let padded = "   Hola!  ";
    let trimmed = trim_me(padded);
    println!("trim_me: {padded:?} -> {trimmed:?}");
    assert_eq!(trimmed, "Hola!");

    let greeting = "Hello";
    let composed = compose_me(greeting);
    println!("compose_me: {greeting:?} -> {composed:?}");
    assert_eq!(composed, "Hello world!");

    let sentence = "I think cars are cool";
    let replaced = replace_me(sentence);
    println!("replace_me: {sentence:?} -> {replaced:?}");
    assert_eq!(replaced, "I think balloons are cool");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_a_string() {
        assert_eq!(trim_me("Hello!     "), "Hello!");
        assert_eq!(trim_me("  What's up!"), "What's up!");
        assert_eq!(trim_me("   Hola!  "), "Hola!");
        assert_eq!(trim_me("Hi!"), "Hi!");
    }

    #[test]
    fn compose_a_string() {
        assert_eq!(compose_me("Hello"), "Hello world!");
        assert_eq!(compose_me("Goodbye"), "Goodbye world!");
    }

    #[test]
    fn replace_a_string() {
        assert_eq!(
            replace_me("I think cars are cool"),
            "I think balloons are cool",
        );
        assert_eq!(
            replace_me("I love to look at cars"),
            "I love to look at balloons",
        );
    }
}
