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
pub struct BGMSheet {
    sheet: Sheet,
}
impl BGMSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::Float32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BGM")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BGM", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BGMRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BGMRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BGMSheet {
    type Row = BGMRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            File: row.columns[0].into_string().cloned()?,
            DisableRestartResetTime: row.columns[5].into_f32().copied()?,
            Priority: row.columns[1].into_u8().copied()?,
            SpecialMode: row.columns[6].into_u8().copied()?,
            DisableRestartTimeOut: row.columns[2].into_bool().copied()?,
            DisableRestart: row.columns[3].into_bool().copied()?,
            PassEnd: row.columns[4].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BGMSheet {
    type Item = (u32, Vec<(u16, BGMRow)>);
    type IntoIter = StructuredSheetIterator<'a, BGMSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BGMSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for BGMSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.File.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BGMRow {
    pub File: SeString,
    pub DisableRestartResetTime: f32,
    pub Priority: u8,
    pub SpecialMode: u8,
    pub DisableRestartTimeOut: bool,
    pub DisableRestart: bool,
    pub PassEnd: bool,
}
