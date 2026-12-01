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
pub struct PerformSheet {
    sheet: Sheet,
}
impl PerformSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 13usize] = [
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt64,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::String,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Perform")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Perform", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PerformRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PerformRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PerformSheet {
    type Row = PerformRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            AnimationPlay01: row.columns[6].into_u16().copied()?,
            AnimationPlay02: row.columns[7].into_u16().copied()?,
            Instrument: row.columns[9].into_string().cloned()?,
            ModelKey: row.columns[2].into_u64().copied()?,
            Name: row.columns[0].into_string().cloned()?,
            UnlockLink: row.columns[8].into_i32().copied()?,
            Icon: row.columns[10].into_i32().copied()?,
            AnimationStart: row.columns[3].into_u16().copied()?,
            AnimationEnd: row.columns[4].into_u16().copied()?,
            AnimationIdle: row.columns[5].into_u16().copied()?,
            Transient: row.columns[11].into_u8().copied()?,
            PerformGroup: row.columns[12].into_u8().copied()?,
            Unknown1: row.columns[1].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PerformSheet {
    type Item = (u32, Vec<(u16, PerformRow)>);
    type IntoIter = StructuredSheetIterator<'a, PerformSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PerformSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for PerformSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PerformRow {
    pub AnimationPlay01: u16,
    pub AnimationPlay02: u16,
    pub Instrument: SeString,
    pub ModelKey: u64,
    pub Name: SeString,
    pub UnlockLink: i32,
    pub Icon: i32,
    pub AnimationStart: u16,
    pub AnimationEnd: u16,
    pub AnimationIdle: u16,
    pub Transient: u8,
    pub PerformGroup: u8,
    pub Unknown1: bool,
}
