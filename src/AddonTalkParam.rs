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
pub struct AddonTalkParamSheet {
    sheet: Sheet,
}
impl AddonTalkParamSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AddonTalkParam")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AddonTalkParam", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AddonTalkParamRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AddonTalkParamRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AddonTalkParamSheet {
    type Row = AddonTalkParamRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_i16().copied()?,
            Unknown1: row.columns[1].into_i16().copied()?,
            Unknown2: row.columns[2].into_i16().copied()?,
            Unknown3: row.columns[3].into_i16().copied()?,
            Unknown4: row.columns[4].into_i16().copied()?,
            Unknown5: row.columns[5].into_i16().copied()?,
            Unknown6: row.columns[6].into_i16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AddonTalkParamSheet {
    type Item = (u32, Vec<(u16, AddonTalkParamRow)>);
    type IntoIter = StructuredSheetIterator<'a, AddonTalkParamSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AddonTalkParamSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AddonTalkParamRow {
    pub Unknown0: i16,
    pub Unknown1: i16,
    pub Unknown2: i16,
    pub Unknown3: i16,
    pub Unknown4: i16,
    pub Unknown5: i16,
    pub Unknown6: i16,
}
