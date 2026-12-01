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
pub struct QTESheet {
    sheet: Sheet,
}
impl QTESheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QTE")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QTE", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QTERow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QTERow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QTESheet {
    type Row = QTERow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[13].into_string().cloned()?,
            Unknown1: row.columns[14].into_string().cloned()?,
            Unknown2: row.columns[6].into_string().cloned()?,
            Unknown3: row.columns[7].into_string().cloned()?,
            Unknown4: row.columns[8].into_string().cloned()?,
            Unknown5: row.columns[0].into_i32().copied()?,
            Unknown6: row.columns[5].into_i32().copied()?,
            Unknown7: row.columns[1].into_u8().copied()?,
            Unknown8: row.columns[2].into_u8().copied()?,
            Unknown9: row.columns[3].into_u8().copied()?,
            Unknown10: row.columns[4].into_u8().copied()?,
            Unknown11: row.columns[9].into_bool().copied()?,
            Unknown12: row.columns[10].into_bool().copied()?,
            Unknown13: row.columns[11].into_bool().copied()?,
            Unknown14: row.columns[12].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QTESheet {
    type Item = (u32, Vec<(u16, QTERow)>);
    type IntoIter = StructuredSheetIterator<'a, QTESheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QTESheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QTERow {
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: SeString,
    pub Unknown3: SeString,
    pub Unknown4: SeString,
    pub Unknown5: i32,
    pub Unknown6: i32,
    pub Unknown7: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
    pub Unknown11: bool,
    pub Unknown12: bool,
    pub Unknown13: bool,
    pub Unknown14: bool,
}
