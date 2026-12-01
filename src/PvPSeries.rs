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
pub struct LevelRewardsElement {
    pub LevelRewardItem: [i32; 2],
    pub Unknown0: i32,
    pub LevelRewardCount: [u16; 2],
}
#[derive(Debug, Clone, Default)]
pub struct PvPSeriesSheet {
    sheet: Sheet,
}
impl PvPSeriesSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 161usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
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
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PvPSeries")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PvPSeries", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PvPSeriesRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PvPSeriesRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PvPSeriesSheet {
    type Row = PvPSeriesRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            LevelRewards: [
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[1].into_i32().copied()?,
                        row.columns[33].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[129].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[65].into_u16().copied()?,
                        row.columns[97].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[2].into_i32().copied()?,
                        row.columns[34].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[130].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[66].into_u16().copied()?,
                        row.columns[98].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[3].into_i32().copied()?,
                        row.columns[35].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[131].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[67].into_u16().copied()?,
                        row.columns[99].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[4].into_i32().copied()?,
                        row.columns[36].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[132].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[68].into_u16().copied()?,
                        row.columns[100].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[5].into_i32().copied()?,
                        row.columns[37].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[133].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[69].into_u16().copied()?,
                        row.columns[101].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[6].into_i32().copied()?,
                        row.columns[38].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[134].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[70].into_u16().copied()?,
                        row.columns[102].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[7].into_i32().copied()?,
                        row.columns[39].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[135].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[71].into_u16().copied()?,
                        row.columns[103].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[8].into_i32().copied()?,
                        row.columns[40].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[136].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[72].into_u16().copied()?,
                        row.columns[104].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[9].into_i32().copied()?,
                        row.columns[41].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[137].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[73].into_u16().copied()?,
                        row.columns[105].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[10].into_i32().copied()?,
                        row.columns[42].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[138].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[74].into_u16().copied()?,
                        row.columns[106].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[11].into_i32().copied()?,
                        row.columns[43].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[139].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[75].into_u16().copied()?,
                        row.columns[107].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[12].into_i32().copied()?,
                        row.columns[44].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[140].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[76].into_u16().copied()?,
                        row.columns[108].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[13].into_i32().copied()?,
                        row.columns[45].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[141].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[77].into_u16().copied()?,
                        row.columns[109].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[14].into_i32().copied()?,
                        row.columns[46].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[142].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[78].into_u16().copied()?,
                        row.columns[110].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[15].into_i32().copied()?,
                        row.columns[47].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[143].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[79].into_u16().copied()?,
                        row.columns[111].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[16].into_i32().copied()?,
                        row.columns[48].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[144].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[80].into_u16().copied()?,
                        row.columns[112].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[17].into_i32().copied()?,
                        row.columns[49].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[145].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[81].into_u16().copied()?,
                        row.columns[113].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[18].into_i32().copied()?,
                        row.columns[50].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[146].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[82].into_u16().copied()?,
                        row.columns[114].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[19].into_i32().copied()?,
                        row.columns[51].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[147].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[83].into_u16().copied()?,
                        row.columns[115].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[20].into_i32().copied()?,
                        row.columns[52].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[148].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[84].into_u16().copied()?,
                        row.columns[116].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[21].into_i32().copied()?,
                        row.columns[53].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[149].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[85].into_u16().copied()?,
                        row.columns[117].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[22].into_i32().copied()?,
                        row.columns[54].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[150].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[86].into_u16().copied()?,
                        row.columns[118].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[23].into_i32().copied()?,
                        row.columns[55].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[151].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[87].into_u16().copied()?,
                        row.columns[119].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[24].into_i32().copied()?,
                        row.columns[56].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[152].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[88].into_u16().copied()?,
                        row.columns[120].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[25].into_i32().copied()?,
                        row.columns[57].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[153].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[89].into_u16().copied()?,
                        row.columns[121].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[26].into_i32().copied()?,
                        row.columns[58].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[154].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[90].into_u16().copied()?,
                        row.columns[122].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[27].into_i32().copied()?,
                        row.columns[59].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[155].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[91].into_u16().copied()?,
                        row.columns[123].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[28].into_i32().copied()?,
                        row.columns[60].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[156].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[92].into_u16().copied()?,
                        row.columns[124].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[29].into_i32().copied()?,
                        row.columns[61].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[157].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[93].into_u16().copied()?,
                        row.columns[125].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[30].into_i32().copied()?,
                        row.columns[62].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[158].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[94].into_u16().copied()?,
                        row.columns[126].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[31].into_i32().copied()?,
                        row.columns[63].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[159].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[95].into_u16().copied()?,
                        row.columns[127].into_u16().copied()?,
                    ],
                },
                LevelRewardsElement {
                    LevelRewardItem: [
                        row.columns[32].into_i32().copied()?,
                        row.columns[64].into_i32().copied()?,
                    ],
                    Unknown0: row.columns[160].into_i32().copied()?,
                    LevelRewardCount: [
                        row.columns[96].into_u16().copied()?,
                        row.columns[128].into_u16().copied()?,
                    ],
                },
            ],
            Unknown0: row.columns[0].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PvPSeriesSheet {
    type Item = (u32, Vec<(u16, PvPSeriesRow)>);
    type IntoIter = StructuredSheetIterator<'a, PvPSeriesSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PvPSeriesSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PvPSeriesRow {
    pub LevelRewards: [LevelRewardsElement; 32],
    pub Unknown0: u8,
}
