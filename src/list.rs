pub struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
}

pub struct LinkedListIterator<'a, T> {
    current: Option<&'a mut Box<Node<T>>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList { head: None }
    }

    pub fn push(&mut self, value: T) {
        let new_node = Box::new(Node {
            value,
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            node.value
        })
    }

    pub fn append(&mut self, value: T) {
        fn inner<T>(item: &mut Node<T>, value: T) {
            match item.next {
                Some(ref mut next) => inner(next, value),
                None => item.next = Some(Box::new(Node { value, next: None })),
            }
        }

        match self.head {
            Some(ref mut lst) => inner(lst, value),
            None => self.head = Some(Box::new(Node { value, next: None })),
        }
    }

    pub fn iter(&mut self) -> LinkedListIterator<T>
    where
        T: Clone,
    {
        LinkedListIterator {
            current: self.head.as_mut(),
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T> Iterator for LinkedListIterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.current.take().map(|node| {
            self.current = node.next.as_mut();
            &node.value
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_item_push() {
        let mut lst = LinkedList::new();
        lst.push(1);
        lst.push(11);
        lst.push(111);

        assert_eq!(lst.pop().unwrap(), 111);
        assert_eq!(lst.pop().unwrap(), 11);
        assert_eq!(lst.pop().unwrap(), 1);
        assert_eq!(lst.pop(), None);
    }

    #[test]
    fn test_list_item_append() {
        let mut lst = LinkedList::new();
        lst.append(1);
        lst.append(11);
        lst.append(111);

        assert_eq!(lst.pop().unwrap(), 1);
        assert_eq!(lst.pop().unwrap(), 11);
        assert_eq!(lst.pop().unwrap(), 111);
        assert_eq!(lst.pop(), None);
    }

    #[test]
    fn test_iterator() {
        let mut lst = LinkedList::new();
        lst.append(1);
        lst.append(2);
        lst.append(3);

        let mut iter = lst.iter();
        assert_eq!(iter.next(), Some(&1));
        assert_eq!(iter.next(), Some(&2));
        assert_eq!(iter.next(), Some(&3));
        assert_eq!(iter.next(), None);
    }
}
