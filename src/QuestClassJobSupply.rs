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
pub struct QuestClassJobSupplySheet {
    sheet: Sheet,
}
impl QuestClassJobSupplySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QuestClassJobSupply")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QuestClassJobSupply", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QuestClassJobSupplyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QuestClassJobSupplyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QuestClassJobSupplySheet {
    type Row = QuestClassJobSupplyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown_70_1: row.columns[11].into_u8().copied()?,
            ENpcResident: row.columns[2].into_u32().copied()?,
            Item: row.columns[3].into_u32().copied()?,
            Unknown_70_2: row.columns[6].into_u32().copied()?,
            Unknown_70_3: row.columns[7].into_u32().copied()?,
            Unknown1: row.columns[8].into_u32().copied()?,
            Unknown2: row.columns[9].into_u16().copied()?,
            ClassJobCategory: row.columns[0].into_u8().copied()?,
            Unknown0: row.columns[1].into_u8().copied()?,
            AmountRequired: row.columns[4].into_u8().copied()?,
            Unknown3: row.columns[10].into_u8().copied()?,
            ItemHQ: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QuestClassJobSupplySheet {
    type Item = (u32, Vec<(u16, QuestClassJobSupplyRow)>);
    type IntoIter = StructuredSheetIterator<'a, QuestClassJobSupplySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QuestClassJobSupplySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestClassJobSupplyRow {
    pub Unknown_70_1: u8,
    pub ENpcResident: u32,
    pub Item: u32,
    pub Unknown_70_2: u32,
    pub Unknown_70_3: u32,
    pub Unknown1: u32,
    pub Unknown2: u16,
    pub ClassJobCategory: u8,
    pub Unknown0: u8,
    pub AmountRequired: u8,
    pub Unknown3: u8,
    pub ItemHQ: bool,
}
