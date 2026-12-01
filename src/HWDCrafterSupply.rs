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
pub struct HWDCrafterSupplyParamsElement {
    pub ItemTradeIn: u32,
    pub BaseCollectableRating: u16,
    pub MidCollectableRating: u16,
    pub HighCollectableRating: u16,
    pub BaseCollectableReward: u16,
    pub MidCollectableReward: u16,
    pub HighCollectableReward: u16,
    pub BaseCollectableRewardPostPhase: u16,
    pub MidCollectableRewardPostPhase: u16,
    pub HighCollectableRewardPostPhase: u16,
    pub Level: u8,
    pub LevelMax: u8,
    pub Unknown0: u8,
    pub TermName: u8,
}
#[derive(Debug, Clone, Default)]
pub struct HWDCrafterSupplySheet {
    sheet: Sheet,
}
impl HWDCrafterSupplySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 322usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("HWDCrafterSupply")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "HWDCrafterSupply", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<HWDCrafterSupplyRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<HWDCrafterSupplyRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for HWDCrafterSupplySheet {
    type Row = HWDCrafterSupplyRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            HWDCrafterSupplyParams: [
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[0].into_u32().copied()?,
                    BaseCollectableRating: row.columns[92].into_u16().copied()?,
                    MidCollectableRating: row.columns[115].into_u16().copied()?,
                    HighCollectableRating: row.columns[138].into_u16().copied()?,
                    BaseCollectableReward: row.columns[161].into_u16().copied()?,
                    MidCollectableReward: row.columns[184].into_u16().copied()?,
                    HighCollectableReward: row.columns[207].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[230]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[253].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[276]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[23].into_u8().copied()?,
                    LevelMax: row.columns[46].into_u8().copied()?,
                    Unknown0: row.columns[69].into_u8().copied()?,
                    TermName: row.columns[299].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[1].into_u32().copied()?,
                    BaseCollectableRating: row.columns[93].into_u16().copied()?,
                    MidCollectableRating: row.columns[116].into_u16().copied()?,
                    HighCollectableRating: row.columns[139].into_u16().copied()?,
                    BaseCollectableReward: row.columns[162].into_u16().copied()?,
                    MidCollectableReward: row.columns[185].into_u16().copied()?,
                    HighCollectableReward: row.columns[208].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[231]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[254].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[277]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[24].into_u8().copied()?,
                    LevelMax: row.columns[47].into_u8().copied()?,
                    Unknown0: row.columns[70].into_u8().copied()?,
                    TermName: row.columns[300].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[2].into_u32().copied()?,
                    BaseCollectableRating: row.columns[94].into_u16().copied()?,
                    MidCollectableRating: row.columns[117].into_u16().copied()?,
                    HighCollectableRating: row.columns[140].into_u16().copied()?,
                    BaseCollectableReward: row.columns[163].into_u16().copied()?,
                    MidCollectableReward: row.columns[186].into_u16().copied()?,
                    HighCollectableReward: row.columns[209].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[232]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[255].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[278]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[25].into_u8().copied()?,
                    LevelMax: row.columns[48].into_u8().copied()?,
                    Unknown0: row.columns[71].into_u8().copied()?,
                    TermName: row.columns[301].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[3].into_u32().copied()?,
                    BaseCollectableRating: row.columns[95].into_u16().copied()?,
                    MidCollectableRating: row.columns[118].into_u16().copied()?,
                    HighCollectableRating: row.columns[141].into_u16().copied()?,
                    BaseCollectableReward: row.columns[164].into_u16().copied()?,
                    MidCollectableReward: row.columns[187].into_u16().copied()?,
                    HighCollectableReward: row.columns[210].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[233]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[256].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[279]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[26].into_u8().copied()?,
                    LevelMax: row.columns[49].into_u8().copied()?,
                    Unknown0: row.columns[72].into_u8().copied()?,
                    TermName: row.columns[302].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[4].into_u32().copied()?,
                    BaseCollectableRating: row.columns[96].into_u16().copied()?,
                    MidCollectableRating: row.columns[119].into_u16().copied()?,
                    HighCollectableRating: row.columns[142].into_u16().copied()?,
                    BaseCollectableReward: row.columns[165].into_u16().copied()?,
                    MidCollectableReward: row.columns[188].into_u16().copied()?,
                    HighCollectableReward: row.columns[211].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[234]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[257].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[280]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[27].into_u8().copied()?,
                    LevelMax: row.columns[50].into_u8().copied()?,
                    Unknown0: row.columns[73].into_u8().copied()?,
                    TermName: row.columns[303].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[5].into_u32().copied()?,
                    BaseCollectableRating: row.columns[97].into_u16().copied()?,
                    MidCollectableRating: row.columns[120].into_u16().copied()?,
                    HighCollectableRating: row.columns[143].into_u16().copied()?,
                    BaseCollectableReward: row.columns[166].into_u16().copied()?,
                    MidCollectableReward: row.columns[189].into_u16().copied()?,
                    HighCollectableReward: row.columns[212].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[235]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[258].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[281]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[28].into_u8().copied()?,
                    LevelMax: row.columns[51].into_u8().copied()?,
                    Unknown0: row.columns[74].into_u8().copied()?,
                    TermName: row.columns[304].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[6].into_u32().copied()?,
                    BaseCollectableRating: row.columns[98].into_u16().copied()?,
                    MidCollectableRating: row.columns[121].into_u16().copied()?,
                    HighCollectableRating: row.columns[144].into_u16().copied()?,
                    BaseCollectableReward: row.columns[167].into_u16().copied()?,
                    MidCollectableReward: row.columns[190].into_u16().copied()?,
                    HighCollectableReward: row.columns[213].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[236]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[259].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[282]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[29].into_u8().copied()?,
                    LevelMax: row.columns[52].into_u8().copied()?,
                    Unknown0: row.columns[75].into_u8().copied()?,
                    TermName: row.columns[305].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[7].into_u32().copied()?,
                    BaseCollectableRating: row.columns[99].into_u16().copied()?,
                    MidCollectableRating: row.columns[122].into_u16().copied()?,
                    HighCollectableRating: row.columns[145].into_u16().copied()?,
                    BaseCollectableReward: row.columns[168].into_u16().copied()?,
                    MidCollectableReward: row.columns[191].into_u16().copied()?,
                    HighCollectableReward: row.columns[214].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[237]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[260].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[283]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[30].into_u8().copied()?,
                    LevelMax: row.columns[53].into_u8().copied()?,
                    Unknown0: row.columns[76].into_u8().copied()?,
                    TermName: row.columns[306].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[8].into_u32().copied()?,
                    BaseCollectableRating: row.columns[100].into_u16().copied()?,
                    MidCollectableRating: row.columns[123].into_u16().copied()?,
                    HighCollectableRating: row.columns[146].into_u16().copied()?,
                    BaseCollectableReward: row.columns[169].into_u16().copied()?,
                    MidCollectableReward: row.columns[192].into_u16().copied()?,
                    HighCollectableReward: row.columns[215].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[238]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[261].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[284]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[31].into_u8().copied()?,
                    LevelMax: row.columns[54].into_u8().copied()?,
                    Unknown0: row.columns[77].into_u8().copied()?,
                    TermName: row.columns[307].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[9].into_u32().copied()?,
                    BaseCollectableRating: row.columns[101].into_u16().copied()?,
                    MidCollectableRating: row.columns[124].into_u16().copied()?,
                    HighCollectableRating: row.columns[147].into_u16().copied()?,
                    BaseCollectableReward: row.columns[170].into_u16().copied()?,
                    MidCollectableReward: row.columns[193].into_u16().copied()?,
                    HighCollectableReward: row.columns[216].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[239]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[262].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[285]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[32].into_u8().copied()?,
                    LevelMax: row.columns[55].into_u8().copied()?,
                    Unknown0: row.columns[78].into_u8().copied()?,
                    TermName: row.columns[308].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[10].into_u32().copied()?,
                    BaseCollectableRating: row.columns[102].into_u16().copied()?,
                    MidCollectableRating: row.columns[125].into_u16().copied()?,
                    HighCollectableRating: row.columns[148].into_u16().copied()?,
                    BaseCollectableReward: row.columns[171].into_u16().copied()?,
                    MidCollectableReward: row.columns[194].into_u16().copied()?,
                    HighCollectableReward: row.columns[217].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[240]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[263].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[286]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[33].into_u8().copied()?,
                    LevelMax: row.columns[56].into_u8().copied()?,
                    Unknown0: row.columns[79].into_u8().copied()?,
                    TermName: row.columns[309].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[11].into_u32().copied()?,
                    BaseCollectableRating: row.columns[103].into_u16().copied()?,
                    MidCollectableRating: row.columns[126].into_u16().copied()?,
                    HighCollectableRating: row.columns[149].into_u16().copied()?,
                    BaseCollectableReward: row.columns[172].into_u16().copied()?,
                    MidCollectableReward: row.columns[195].into_u16().copied()?,
                    HighCollectableReward: row.columns[218].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[241]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[264].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[287]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[34].into_u8().copied()?,
                    LevelMax: row.columns[57].into_u8().copied()?,
                    Unknown0: row.columns[80].into_u8().copied()?,
                    TermName: row.columns[310].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[12].into_u32().copied()?,
                    BaseCollectableRating: row.columns[104].into_u16().copied()?,
                    MidCollectableRating: row.columns[127].into_u16().copied()?,
                    HighCollectableRating: row.columns[150].into_u16().copied()?,
                    BaseCollectableReward: row.columns[173].into_u16().copied()?,
                    MidCollectableReward: row.columns[196].into_u16().copied()?,
                    HighCollectableReward: row.columns[219].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[242]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[265].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[288]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[35].into_u8().copied()?,
                    LevelMax: row.columns[58].into_u8().copied()?,
                    Unknown0: row.columns[81].into_u8().copied()?,
                    TermName: row.columns[311].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[13].into_u32().copied()?,
                    BaseCollectableRating: row.columns[105].into_u16().copied()?,
                    MidCollectableRating: row.columns[128].into_u16().copied()?,
                    HighCollectableRating: row.columns[151].into_u16().copied()?,
                    BaseCollectableReward: row.columns[174].into_u16().copied()?,
                    MidCollectableReward: row.columns[197].into_u16().copied()?,
                    HighCollectableReward: row.columns[220].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[243]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[266].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[289]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[36].into_u8().copied()?,
                    LevelMax: row.columns[59].into_u8().copied()?,
                    Unknown0: row.columns[82].into_u8().copied()?,
                    TermName: row.columns[312].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[14].into_u32().copied()?,
                    BaseCollectableRating: row.columns[106].into_u16().copied()?,
                    MidCollectableRating: row.columns[129].into_u16().copied()?,
                    HighCollectableRating: row.columns[152].into_u16().copied()?,
                    BaseCollectableReward: row.columns[175].into_u16().copied()?,
                    MidCollectableReward: row.columns[198].into_u16().copied()?,
                    HighCollectableReward: row.columns[221].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[244]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[267].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[290]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[37].into_u8().copied()?,
                    LevelMax: row.columns[60].into_u8().copied()?,
                    Unknown0: row.columns[83].into_u8().copied()?,
                    TermName: row.columns[313].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[15].into_u32().copied()?,
                    BaseCollectableRating: row.columns[107].into_u16().copied()?,
                    MidCollectableRating: row.columns[130].into_u16().copied()?,
                    HighCollectableRating: row.columns[153].into_u16().copied()?,
                    BaseCollectableReward: row.columns[176].into_u16().copied()?,
                    MidCollectableReward: row.columns[199].into_u16().copied()?,
                    HighCollectableReward: row.columns[222].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[245]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[268].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[291]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[38].into_u8().copied()?,
                    LevelMax: row.columns[61].into_u8().copied()?,
                    Unknown0: row.columns[84].into_u8().copied()?,
                    TermName: row.columns[314].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[16].into_u32().copied()?,
                    BaseCollectableRating: row.columns[108].into_u16().copied()?,
                    MidCollectableRating: row.columns[131].into_u16().copied()?,
                    HighCollectableRating: row.columns[154].into_u16().copied()?,
                    BaseCollectableReward: row.columns[177].into_u16().copied()?,
                    MidCollectableReward: row.columns[200].into_u16().copied()?,
                    HighCollectableReward: row.columns[223].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[246]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[269].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[292]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[39].into_u8().copied()?,
                    LevelMax: row.columns[62].into_u8().copied()?,
                    Unknown0: row.columns[85].into_u8().copied()?,
                    TermName: row.columns[315].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[17].into_u32().copied()?,
                    BaseCollectableRating: row.columns[109].into_u16().copied()?,
                    MidCollectableRating: row.columns[132].into_u16().copied()?,
                    HighCollectableRating: row.columns[155].into_u16().copied()?,
                    BaseCollectableReward: row.columns[178].into_u16().copied()?,
                    MidCollectableReward: row.columns[201].into_u16().copied()?,
                    HighCollectableReward: row.columns[224].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[247]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[270].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[293]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[40].into_u8().copied()?,
                    LevelMax: row.columns[63].into_u8().copied()?,
                    Unknown0: row.columns[86].into_u8().copied()?,
                    TermName: row.columns[316].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[18].into_u32().copied()?,
                    BaseCollectableRating: row.columns[110].into_u16().copied()?,
                    MidCollectableRating: row.columns[133].into_u16().copied()?,
                    HighCollectableRating: row.columns[156].into_u16().copied()?,
                    BaseCollectableReward: row.columns[179].into_u16().copied()?,
                    MidCollectableReward: row.columns[202].into_u16().copied()?,
                    HighCollectableReward: row.columns[225].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[248]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[271].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[294]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[41].into_u8().copied()?,
                    LevelMax: row.columns[64].into_u8().copied()?,
                    Unknown0: row.columns[87].into_u8().copied()?,
                    TermName: row.columns[317].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[19].into_u32().copied()?,
                    BaseCollectableRating: row.columns[111].into_u16().copied()?,
                    MidCollectableRating: row.columns[134].into_u16().copied()?,
                    HighCollectableRating: row.columns[157].into_u16().copied()?,
                    BaseCollectableReward: row.columns[180].into_u16().copied()?,
                    MidCollectableReward: row.columns[203].into_u16().copied()?,
                    HighCollectableReward: row.columns[226].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[249]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[272].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[295]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[42].into_u8().copied()?,
                    LevelMax: row.columns[65].into_u8().copied()?,
                    Unknown0: row.columns[88].into_u8().copied()?,
                    TermName: row.columns[318].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[20].into_u32().copied()?,
                    BaseCollectableRating: row.columns[112].into_u16().copied()?,
                    MidCollectableRating: row.columns[135].into_u16().copied()?,
                    HighCollectableRating: row.columns[158].into_u16().copied()?,
                    BaseCollectableReward: row.columns[181].into_u16().copied()?,
                    MidCollectableReward: row.columns[204].into_u16().copied()?,
                    HighCollectableReward: row.columns[227].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[250]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[273].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[296]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[43].into_u8().copied()?,
                    LevelMax: row.columns[66].into_u8().copied()?,
                    Unknown0: row.columns[89].into_u8().copied()?,
                    TermName: row.columns[319].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[21].into_u32().copied()?,
                    BaseCollectableRating: row.columns[113].into_u16().copied()?,
                    MidCollectableRating: row.columns[136].into_u16().copied()?,
                    HighCollectableRating: row.columns[159].into_u16().copied()?,
                    BaseCollectableReward: row.columns[182].into_u16().copied()?,
                    MidCollectableReward: row.columns[205].into_u16().copied()?,
                    HighCollectableReward: row.columns[228].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[251]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[274].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[297]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[44].into_u8().copied()?,
                    LevelMax: row.columns[67].into_u8().copied()?,
                    Unknown0: row.columns[90].into_u8().copied()?,
                    TermName: row.columns[320].into_u8().copied()?,
                },
                HWDCrafterSupplyParamsElement {
                    ItemTradeIn: row.columns[22].into_u32().copied()?,
                    BaseCollectableRating: row.columns[114].into_u16().copied()?,
                    MidCollectableRating: row.columns[137].into_u16().copied()?,
                    HighCollectableRating: row.columns[160].into_u16().copied()?,
                    BaseCollectableReward: row.columns[183].into_u16().copied()?,
                    MidCollectableReward: row.columns[206].into_u16().copied()?,
                    HighCollectableReward: row.columns[229].into_u16().copied()?,
                    BaseCollectableRewardPostPhase: row
                        .columns[252]
                        .into_u16()
                        .copied()?,
                    MidCollectableRewardPostPhase: row.columns[275].into_u16().copied()?,
                    HighCollectableRewardPostPhase: row
                        .columns[298]
                        .into_u16()
                        .copied()?,
                    Level: row.columns[45].into_u8().copied()?,
                    LevelMax: row.columns[68].into_u8().copied()?,
                    Unknown0: row.columns[91].into_u8().copied()?,
                    TermName: row.columns[321].into_u8().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a HWDCrafterSupplySheet {
    type Item = (u32, Vec<(u16, HWDCrafterSupplyRow)>);
    type IntoIter = StructuredSheetIterator<'a, HWDCrafterSupplySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, HWDCrafterSupplySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HWDCrafterSupplyRow {
    pub HWDCrafterSupplyParams: [HWDCrafterSupplyParamsElement; 23],
}
