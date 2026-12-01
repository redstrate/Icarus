use physis::excel::Row;

pub trait StructuredSheet {
    type Row;

    fn read_row(&self, row: &Row) -> Option<Self::Row>;
}

pub trait DisplayableSheet {
    /// Fetches a single row from the sheet and returns a displayable version of it.
    ///
    /// This uses the Display trait in most cases, but for certain fields like [u16; 4] it will use the Debug trait.
    fn display(&self, row_id: u32) -> Option<String>;
}

