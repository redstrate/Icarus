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
pub struct GilShopItemSheet {
    sheet: Sheet,
}
impl GilShopItemSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 262144u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GilShopItem")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GilShopItem", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GilShopItemRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GilShopItemRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GilShopItemSheet {
    type Row = GilShopItemRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Item: row.columns[0].into_i32().copied()?,
            QuestRequired: [
                row.columns[4].into_i32().copied()?,
                row.columns[5].into_i32().copied()?,
            ],
            AchievementRequired: row.columns[6].into_i32().copied()?,
            StateRequired: row.columns[8].into_u16().copied()?,
            Patch: row.columns[9].into_u16().copied()?,
            Unknown_70_1: row.columns[2].into_u8().copied()?,
            Unknown_70_2: row.columns[3].into_u8().copied()?,
            Unknown1: row.columns[7].into_u8().copied()?,
            IsHQ: row.columns[1].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GilShopItemSheet {
    type Item = (u32, Vec<(u16, GilShopItemRow)>);
    type IntoIter = StructuredSheetIterator<'a, GilShopItemSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GilShopItemSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GilShopItemSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GilShopItemRow {
    pub Item: i32,
    pub QuestRequired: [i32; 2],
    pub AchievementRequired: i32,
    pub StateRequired: u16,
    pub Patch: u16,
    pub Unknown_70_1: u8,
    pub Unknown_70_2: u8,
    pub Unknown1: u8,
    pub IsHQ: bool,
}
