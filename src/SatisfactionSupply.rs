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
pub struct SatisfactionSupplySheet {
    sheet: Sheet,
}
impl SatisfactionSupplySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 10usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SatisfactionSupply")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SatisfactionSupply", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SatisfactionSupplyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SatisfactionSupplyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SatisfactionSupplySheet {
    type Row = SatisfactionSupplyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Item: row.columns[2].into_i32().copied()?,
            CollectabilityLow: row.columns[3].into_u16().copied()?,
            CollectabilityMid: row.columns[4].into_u16().copied()?,
            CollectabilityHigh: row.columns[5].into_u16().copied()?,
            Reward: row.columns[6].into_u16().copied()?,
            FishingSpotId: row.columns[8].into_u16().copied()?,
            SpearFishingSpotId: row.columns[9].into_u16().copied()?,
            Slot: row.columns[0].into_u8().copied()?,
            ProbabilityPercent: row.columns[1].into_u8().copied()?,
            IsBonus: row.columns[7].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SatisfactionSupplySheet {
    type Item = (u32, Vec<(u16, SatisfactionSupplyRow)>);
    type IntoIter = StructuredSheetIterator<'a, SatisfactionSupplySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SatisfactionSupplySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SatisfactionSupplySheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SatisfactionSupplyRow {
    pub Item: i32,
    pub CollectabilityLow: u16,
    pub CollectabilityMid: u16,
    pub CollectabilityHigh: u16,
    pub Reward: u16,
    pub FishingSpotId: u16,
    pub SpearFishingSpotId: u16,
    pub Slot: u8,
    pub ProbabilityPercent: u8,
    pub IsBonus: bool,
}
