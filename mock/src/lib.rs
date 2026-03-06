

// #[cfg(test)]
// mod tests;

mod mock_impl;

pub fn create_mock() -> Box<mock_impl::Mock> {
    let mock = mock_impl::Mock::new();

    Box::new(mock)
}

