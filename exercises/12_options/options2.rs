fn main() {
    let optional_word = Some("rustlings");
    if let Some(word) = optional_word {
        assert_eq!(word, "rustlings");
        println!("if let extracted {word:?} from {optional_word:?}");
    }

    let mut optional_integers: Vec<Option<i8>> = vec![None, Some(1), Some(2), Some(3)];
    println!("Starting vector {optional_integers:?}");

    let mut expected = 3;
    let mut popped = optional_integers.pop();
    while let Some(Some(integer)) = popped {
        assert_eq!(integer, expected);
        println!("while let extracted {integer} from {popped:?}");
        expected -= 1;
        popped = optional_integers.pop();
    }

    assert_eq!(expected, 0);
    assert_eq!(popped, Some(None));
    println!("The loop stopped at {popped:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_option() {
        let target = "rustlings";
        let optional_target = Some(target);

        // TODO: Make this an if-let statement whose value is `Some`.
        if let Some(word) = optional_target {
            assert_eq!(word, target);
        }
    }

    #[test]
    fn layered_option() {
        let range = 10;
        let mut optional_integers: Vec<Option<i8>> = vec![None];

        for i in 1..=range {
            optional_integers.push(Some(i));
        }

        let mut cursor = range;

        // TODO: Make this a while-let statement. Remember that `Vec::pop()`
        // adds another layer of `Option`. You can do nested pattern matching
        // in if-let and while-let statements.
        while let Some(Some(integer)) = optional_integers.pop() {
            assert_eq!(integer, cursor);
            cursor -= 1;
        }

        assert_eq!(cursor, 0);
    }
}
