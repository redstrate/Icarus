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
pub struct EquipSlotCategorySheet {
    sheet: Sheet,
}
impl EquipSlotCategorySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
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
        let exh = resolver.read_excel_sheet_header("EquipSlotCategory")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "EquipSlotCategory", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<EquipSlotCategoryRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<EquipSlotCategoryRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for EquipSlotCategorySheet {
    type Row = EquipSlotCategoryRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            MainHand: row.columns[0].into_i8().copied()?,
            OffHand: row.columns[1].into_i8().copied()?,
            Head: row.columns[2].into_i8().copied()?,
            Body: row.columns[3].into_i8().copied()?,
            Gloves: row.columns[4].into_i8().copied()?,
            Waist: row.columns[5].into_i8().copied()?,
            Legs: row.columns[6].into_i8().copied()?,
            Feet: row.columns[7].into_i8().copied()?,
            Ears: row.columns[8].into_i8().copied()?,
            Neck: row.columns[9].into_i8().copied()?,
            Wrists: row.columns[10].into_i8().copied()?,
            FingerL: row.columns[11].into_i8().copied()?,
            FingerR: row.columns[12].into_i8().copied()?,
            SoulCrystal: row.columns[13].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a EquipSlotCategorySheet {
    type Item = (u32, Vec<(u16, EquipSlotCategoryRow)>);
    type IntoIter = StructuredSheetIterator<'a, EquipSlotCategorySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, EquipSlotCategorySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EquipSlotCategoryRow {
    pub MainHand: i8,
    pub OffHand: i8,
    pub Head: i8,
    pub Body: i8,
    pub Gloves: i8,
    pub Waist: i8,
    pub Legs: i8,
    pub Feet: i8,
    pub Ears: i8,
    pub Neck: i8,
    pub Wrists: i8,
    pub FingerL: i8,
    pub FingerR: i8,
    pub SoulCrystal: i8,
}
