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
pub struct CollectablesShopRewardScripSheet {
    sheet: Sheet,
}
impl CollectablesShopRewardScripSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 7usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CollectablesShopRewardScrip")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "CollectablesShopRewardScrip", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CollectablesShopRewardScripRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<CollectablesShopRewardScripRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CollectablesShopRewardScripSheet {
    type Row = CollectablesShopRewardScripRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Currency: row.columns[0].into_u16().copied()?,
            LowReward: row.columns[1].into_u16().copied()?,
            MidReward: row.columns[2].into_u16().copied()?,
            HighReward: row.columns[3].into_u16().copied()?,
            ExpRatioLow: row.columns[4].into_u16().copied()?,
            ExpRatioMid: row.columns[5].into_u16().copied()?,
            ExpRatioHigh: row.columns[6].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CollectablesShopRewardScripSheet {
    type Item = (u32, Vec<(u16, CollectablesShopRewardScripRow)>);
    type IntoIter = StructuredSheetIterator<'a, CollectablesShopRewardScripSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CollectablesShopRewardScripSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CollectablesShopRewardScripSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Currency.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CollectablesShopRewardScripRow {
    pub Currency: u16,
    pub LowReward: u16,
    pub MidReward: u16,
    pub HighReward: u16,
    pub ExpRatioLow: u16,
    pub ExpRatioMid: u16,
    pub ExpRatioHigh: u16,
}
