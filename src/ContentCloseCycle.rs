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
pub struct ContentCloseCycleSheet {
    sheet: Sheet,
}
impl ContentCloseCycleSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 13usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ContentCloseCycle")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ContentCloseCycle", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ContentCloseCycleRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ContentCloseCycleRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ContentCloseCycleSheet {
    type Row = ContentCloseCycleRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unixtime: row.columns[0].into_u32().copied()?,
            TimeSeconds: row.columns[1].into_u32().copied()?,
            Unknown0: row.columns[2].into_u32().copied()?,
            Unknown1: row.columns[3].into_bool().copied()?,
            Unknown2: row.columns[4].into_bool().copied()?,
            Unknown3: row.columns[5].into_bool().copied()?,
            Unknown4: row.columns[6].into_bool().copied()?,
            Unknown5: row.columns[7].into_bool().copied()?,
            Unknown6: row.columns[8].into_bool().copied()?,
            Unknown7: row.columns[9].into_bool().copied()?,
            Unknown8: row.columns[10].into_bool().copied()?,
            Unknown9: row.columns[11].into_bool().copied()?,
            Unknown10: row.columns[12].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ContentCloseCycleSheet {
    type Item = (u32, Vec<(u16, ContentCloseCycleRow)>);
    type IntoIter = StructuredSheetIterator<'a, ContentCloseCycleSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ContentCloseCycleSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ContentCloseCycleRow {
    pub Unixtime: u32,
    pub TimeSeconds: u32,
    pub Unknown0: u32,
    pub Unknown1: bool,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Unknown10: bool,
}
