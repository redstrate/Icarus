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
pub struct RetainerTaskSheet {
    sheet: Sheet,
}
impl RetainerTaskSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("RetainerTask")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RetainerTask", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RetainerTaskRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RetainerTaskRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RetainerTaskSheet {
    type Row = RetainerTaskRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Experience: row.columns[7].into_i32().copied()?,
            Unknown0: row.columns[3].into_u16().copied()?,
            RetainerTaskParameter: row.columns[4].into_u16().copied()?,
            VentureCost: row.columns[5].into_u16().copied()?,
            MaxTimemin: row.columns[6].into_u16().copied()?,
            RequiredItemLevel: row.columns[8].into_u16().copied()?,
            RequiredGathering: row.columns[11].into_u16().copied()?,
            Unknown1: row.columns[12].into_u16().copied()?,
            Task: row.columns[13].into_u16().copied()?,
            ClassJobCategory: row.columns[1].into_u8().copied()?,
            RetainerLevel: row.columns[2].into_u8().copied()?,
            ConditionParam0: row.columns[9].into_u8().copied()?,
            ConditionParam1: row.columns[10].into_u8().copied()?,
            IsRandom: row.columns[0].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RetainerTaskSheet {
    type Item = (u32, Vec<(u16, RetainerTaskRow)>);
    type IntoIter = StructuredSheetIterator<'a, RetainerTaskSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RetainerTaskSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RetainerTaskRow {
    pub Experience: i32,
    pub Unknown0: u16,
    pub RetainerTaskParameter: u16,
    pub VentureCost: u16,
    pub MaxTimemin: u16,
    pub RequiredItemLevel: u16,
    pub RequiredGathering: u16,
    pub Unknown1: u16,
    pub Task: u16,
    pub ClassJobCategory: u8,
    pub RetainerLevel: u8,
    pub ConditionParam0: u8,
    pub ConditionParam1: u8,
    pub IsRandom: bool,
}
