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
pub struct HudTransientSheet {
    sheet: Sheet,
}
impl HudTransientSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 4usize] = [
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
        let exh = resolver.read_excel_sheet_header("HudTransient")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "HudTransient", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<HudTransientRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<HudTransientRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for HudTransientSheet {
    type Row = HudTransientRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            EditCategory: row.columns[0].into_i8().copied()?,
            Unknown1: row.columns[1].into_i8().copied()?,
            Size: row.columns[2].into_i8().copied()?,
            SimpleModeSize: row.columns[3].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a HudTransientSheet {
    type Item = (u32, Vec<(u16, HudTransientRow)>);
    type IntoIter = StructuredSheetIterator<'a, HudTransientSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, HudTransientSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HudTransientRow {
    ///"System = 0, Hotbars = 1, Duty = 2"
    pub EditCategory: i8,
    ///"Job gauge = 1, Non-cross hotbar = 2, Party list = 3"
    pub Unknown1: i8,
    pub Size: i8,
    pub SimpleModeSize: i8,
}
