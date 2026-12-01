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
pub struct UDS_EventSheet {
    sheet: Sheet,
}
impl UDS_EventSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 34usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("UDS_Event")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "UDS_Event", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<UDS_EventRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<UDS_EventRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for UDS_EventSheet {
    type Row = UDS_EventRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Text: row.columns[0].into_string().cloned()?,
            Type: row.columns[1].into_string().cloned()?,
            Property: [
                row.columns[2].into_i32().copied()?,
                row.columns[3].into_i32().copied()?,
                row.columns[4].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
                row.columns[6].into_i32().copied()?,
                row.columns[7].into_i32().copied()?,
                row.columns[8].into_i32().copied()?,
                row.columns[9].into_i32().copied()?,
                row.columns[10].into_i32().copied()?,
                row.columns[11].into_i32().copied()?,
                row.columns[12].into_i32().copied()?,
                row.columns[13].into_i32().copied()?,
                row.columns[14].into_i32().copied()?,
                row.columns[15].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[17].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[19].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
                row.columns[21].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
                row.columns[23].into_i32().copied()?,
                row.columns[24].into_i32().copied()?,
                row.columns[25].into_i32().copied()?,
                row.columns[26].into_i32().copied()?,
                row.columns[27].into_i32().copied()?,
                row.columns[28].into_i32().copied()?,
                row.columns[29].into_i32().copied()?,
                row.columns[30].into_i32().copied()?,
                row.columns[31].into_i32().copied()?,
                row.columns[32].into_i32().copied()?,
                row.columns[33].into_i32().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a UDS_EventSheet {
    type Item = (u32, Vec<(u16, UDS_EventRow)>);
    type IntoIter = StructuredSheetIterator<'a, UDS_EventSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, UDS_EventSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for UDS_EventSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Text.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct UDS_EventRow {
    pub Text: SeString,
    pub Type: SeString,
    pub Property: [i32; 32],
}
