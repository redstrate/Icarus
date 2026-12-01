//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct SatisfactionSupplyRewardDataElement {
    pub RewardCurrency: u16,
    pub QuantityLow: u16,
    pub QuantityMid: u16,
    pub QuantityHigh: u16,
}
#[derive(Debug, Clone, Default)]
pub struct SatisfactionSupplyRewardSheet {
    sheet: Sheet,
}
impl SatisfactionSupplyRewardSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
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
        let exh = resolver.read_excel_sheet_header("SatisfactionSupplyReward")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "SatisfactionSupplyReward", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SatisfactionSupplyRewardRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<SatisfactionSupplyRewardRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SatisfactionSupplyRewardSheet {
    type Row = SatisfactionSupplyRewardRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            SatisfactionSupplyRewardData: [
                SatisfactionSupplyRewardDataElement {
                    RewardCurrency: row.columns[1].into_u16().copied()?,
                    QuantityLow: row.columns[2].into_u16().copied()?,
                    QuantityMid: row.columns[3].into_u16().copied()?,
                    QuantityHigh: row.columns[4].into_u16().copied()?,
                },
                SatisfactionSupplyRewardDataElement {
                    RewardCurrency: row.columns[5].into_u16().copied()?,
                    QuantityLow: row.columns[6].into_u16().copied()?,
                    QuantityMid: row.columns[7].into_u16().copied()?,
                    QuantityHigh: row.columns[8].into_u16().copied()?,
                },
            ],
            SatisfactionLow: row.columns[10].into_u16().copied()?,
            SatisfactionMid: row.columns[11].into_u16().copied()?,
            SatisfactionHigh: row.columns[12].into_u16().copied()?,
            GilLow: row.columns[13].into_u16().copied()?,
            GilMid: row.columns[14].into_u16().copied()?,
            GilHigh: row.columns[15].into_u16().copied()?,
            BonusMultiplier: row.columns[0].into_u8().copied()?,
            MinLevelForSecondReward: row.columns[9].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SatisfactionSupplyRewardSheet {
    type Item = (u32, Vec<(u16, SatisfactionSupplyRewardRow)>);
    type IntoIter = StructuredSheetIterator<'a, SatisfactionSupplyRewardSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SatisfactionSupplyRewardSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SatisfactionSupplyRewardRow {
    pub SatisfactionSupplyRewardData: [SatisfactionSupplyRewardDataElement; 2],
    pub SatisfactionLow: u16,
    pub SatisfactionMid: u16,
    pub SatisfactionHigh: u16,
    pub GilLow: u16,
    pub GilMid: u16,
    pub GilHigh: u16,
    pub BonusMultiplier: u8,
    ///"0 == current cap"
    pub MinLevelForSecondReward: u8,
}
