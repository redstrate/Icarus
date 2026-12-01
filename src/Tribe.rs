//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone, Default)]
pub struct TribeSheet {
    sheet: Sheet,
}
impl TribeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Tribe")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Tribe", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<TribeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<TribeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for TribeSheet {
    type Row = TribeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Masculine: row.columns[0].into_string().cloned()?,
            Feminine: row.columns[1].into_string().cloned()?,
            Hp: row.columns[2].into_i8().copied()?,
            Mp: row.columns[3].into_i8().copied()?,
            STR: row.columns[4].into_i8().copied()?,
            VIT: row.columns[5].into_i8().copied()?,
            DEX: row.columns[6].into_i8().copied()?,
            INT: row.columns[7].into_i8().copied()?,
            MND: row.columns[8].into_i8().copied()?,
            PIE: row.columns[9].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a TribeSheet {
    type Item = (u32, Vec<(u16, TribeRow)>);
    type IntoIter = StructuredSheetIterator<'a, TribeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, TribeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for TribeSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Feminine.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct TribeRow {
    pub Masculine: SeString,
    pub Feminine: SeString,
    pub Hp: i8,
    pub Mp: i8,
    pub STR: i8,
    pub VIT: i8,
    pub DEX: i8,
    pub INT: i8,
    pub MND: i8,
    pub PIE: i8,
}
