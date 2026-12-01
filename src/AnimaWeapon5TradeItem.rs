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
pub struct AnimaWeapon5TradeItemSheet {
    sheet: Sheet,
}
impl AnimaWeapon5TradeItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 28usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AnimaWeapon5TradeItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "AnimaWeapon5TradeItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AnimaWeapon5TradeItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<AnimaWeapon5TradeItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AnimaWeapon5TradeItemSheet {
    type Row = AnimaWeapon5TradeItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            CrystalSand: row.columns[1].into_u32().copied()?,
            Item: [
                row.columns[3].into_u32().copied()?,
                row.columns[6].into_u32().copied()?,
                row.columns[9].into_u32().copied()?,
                row.columns[12].into_u32().copied()?,
                row.columns[15].into_u32().copied()?,
                row.columns[18].into_u32().copied()?,
                row.columns[21].into_u32().copied()?,
                row.columns[24].into_u32().copied()?,
            ],
            Order: row.columns[0].into_u8().copied()?,
            ReceiveQuantity: row.columns[2].into_u8().copied()?,
            Quantity: [
                row.columns[5].into_u8().copied()?,
                row.columns[8].into_u8().copied()?,
                row.columns[11].into_u8().copied()?,
                row.columns[14].into_u8().copied()?,
                row.columns[17].into_u8().copied()?,
                row.columns[20].into_u8().copied()?,
                row.columns[23].into_u8().copied()?,
                row.columns[26].into_u8().copied()?,
            ],
            Category: row.columns[27].into_u8().copied()?,
            IsHQ: [
                row.columns[4].into_bool().copied()?,
                row.columns[7].into_bool().copied()?,
                row.columns[10].into_bool().copied()?,
                row.columns[13].into_bool().copied()?,
                row.columns[16].into_bool().copied()?,
                row.columns[19].into_bool().copied()?,
                row.columns[22].into_bool().copied()?,
                row.columns[25].into_bool().copied()?,
            ],
        })
    }
}
impl<'a> IntoIterator for &'a AnimaWeapon5TradeItemSheet {
    type Item = (u32, Vec<(u16, AnimaWeapon5TradeItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, AnimaWeapon5TradeItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AnimaWeapon5TradeItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AnimaWeapon5TradeItemRow {
    pub CrystalSand: u32,
    pub Item: [u32; 8],
    pub Order: u8,
    pub ReceiveQuantity: u8,
    pub Quantity: [u8; 8],
    pub Category: u8,
    pub IsHQ: [bool; 8],
}
