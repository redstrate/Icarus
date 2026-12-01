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
pub struct SatisfactionNpcParamsElement {
    pub SupplyIndex: i32,
    pub Item: [i32; 3],
    pub SatisfactionRequired: u16,
    pub ItemCount: [u8; 3],
    pub IsHQ: [bool; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct RankParamsElement {
    pub ImageId: i32,
    pub Unknown1: i32,
    pub Quest: i32,
}
#[derive(Debug, Clone, Default)]
pub struct SatisfactionNpcSheet {
    sheet: Sheet,
}
impl SatisfactionNpcSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 93usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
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
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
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
        ColumnDataType::UInt32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SatisfactionNpc")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SatisfactionNpc", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SatisfactionNpcRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SatisfactionNpcRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SatisfactionNpcSheet {
    type Row = SatisfactionNpcRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            SatisfactionNpcParams: [
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[4].into_i32().copied()?,
                    Item: [
                        row.columns[16].into_i32().copied()?,
                        row.columns[34].into_i32().copied()?,
                        row.columns[52].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[10].into_u16().copied()?,
                    ItemCount: [
                        row.columns[22].into_u8().copied()?,
                        row.columns[40].into_u8().copied()?,
                        row.columns[58].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[28].into_bool().copied()?,
                        row.columns[46].into_bool().copied()?,
                        row.columns[64].into_bool().copied()?,
                    ],
                },
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[5].into_i32().copied()?,
                    Item: [
                        row.columns[17].into_i32().copied()?,
                        row.columns[35].into_i32().copied()?,
                        row.columns[53].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[11].into_u16().copied()?,
                    ItemCount: [
                        row.columns[23].into_u8().copied()?,
                        row.columns[41].into_u8().copied()?,
                        row.columns[59].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[29].into_bool().copied()?,
                        row.columns[47].into_bool().copied()?,
                        row.columns[65].into_bool().copied()?,
                    ],
                },
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[6].into_i32().copied()?,
                    Item: [
                        row.columns[18].into_i32().copied()?,
                        row.columns[36].into_i32().copied()?,
                        row.columns[54].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[12].into_u16().copied()?,
                    ItemCount: [
                        row.columns[24].into_u8().copied()?,
                        row.columns[42].into_u8().copied()?,
                        row.columns[60].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[30].into_bool().copied()?,
                        row.columns[48].into_bool().copied()?,
                        row.columns[66].into_bool().copied()?,
                    ],
                },
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[7].into_i32().copied()?,
                    Item: [
                        row.columns[19].into_i32().copied()?,
                        row.columns[37].into_i32().copied()?,
                        row.columns[55].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[13].into_u16().copied()?,
                    ItemCount: [
                        row.columns[25].into_u8().copied()?,
                        row.columns[43].into_u8().copied()?,
                        row.columns[61].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[31].into_bool().copied()?,
                        row.columns[49].into_bool().copied()?,
                        row.columns[67].into_bool().copied()?,
                    ],
                },
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[8].into_i32().copied()?,
                    Item: [
                        row.columns[20].into_i32().copied()?,
                        row.columns[38].into_i32().copied()?,
                        row.columns[56].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[14].into_u16().copied()?,
                    ItemCount: [
                        row.columns[26].into_u8().copied()?,
                        row.columns[44].into_u8().copied()?,
                        row.columns[62].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[32].into_bool().copied()?,
                        row.columns[50].into_bool().copied()?,
                        row.columns[68].into_bool().copied()?,
                    ],
                },
                SatisfactionNpcParamsElement {
                    SupplyIndex: row.columns[9].into_i32().copied()?,
                    Item: [
                        row.columns[21].into_i32().copied()?,
                        row.columns[39].into_i32().copied()?,
                        row.columns[57].into_i32().copied()?,
                    ],
                    SatisfactionRequired: row.columns[15].into_u16().copied()?,
                    ItemCount: [
                        row.columns[27].into_u8().copied()?,
                        row.columns[45].into_u8().copied()?,
                        row.columns[63].into_u8().copied()?,
                    ],
                    IsHQ: [
                        row.columns[33].into_bool().copied()?,
                        row.columns[51].into_bool().copied()?,
                        row.columns[69].into_bool().copied()?,
                    ],
                },
            ],
            RankParams: [
                RankParamsElement {
                    ImageId: row.columns[70].into_i32().copied()?,
                    Unknown1: row.columns[76].into_i32().copied()?,
                    Quest: row.columns[82].into_i32().copied()?,
                },
                RankParamsElement {
                    ImageId: row.columns[71].into_i32().copied()?,
                    Unknown1: row.columns[77].into_i32().copied()?,
                    Quest: row.columns[83].into_i32().copied()?,
                },
                RankParamsElement {
                    ImageId: row.columns[72].into_i32().copied()?,
                    Unknown1: row.columns[78].into_i32().copied()?,
                    Quest: row.columns[84].into_i32().copied()?,
                },
                RankParamsElement {
                    ImageId: row.columns[73].into_i32().copied()?,
                    Unknown1: row.columns[79].into_i32().copied()?,
                    Quest: row.columns[85].into_i32().copied()?,
                },
                RankParamsElement {
                    ImageId: row.columns[74].into_i32().copied()?,
                    Unknown1: row.columns[80].into_i32().copied()?,
                    Quest: row.columns[86].into_i32().copied()?,
                },
                RankParamsElement {
                    ImageId: row.columns[75].into_i32().copied()?,
                    Unknown1: row.columns[81].into_i32().copied()?,
                    Quest: row.columns[87].into_i32().copied()?,
                },
            ],
            Level: row.columns[88].into_u32().copied()?,
            Npc: row.columns[0].into_i32().copied()?,
            QuestRequired: row.columns[1].into_i32().copied()?,
            Icon: row.columns[89].into_i32().copied()?,
            LevelUnlock: row.columns[2].into_u8().copied()?,
            DeliveriesPerWeek: row.columns[3].into_u8().copied()?,
            GlamourIndex: row.columns[90].into_u8().copied()?,
            Unknown19: row.columns[91].into_u8().copied()?,
            Unknown20: row.columns[92].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SatisfactionNpcSheet {
    type Item = (u32, Vec<(u16, SatisfactionNpcRow)>);
    type IntoIter = StructuredSheetIterator<'a, SatisfactionNpcSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SatisfactionNpcSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SatisfactionNpcSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Npc.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SatisfactionNpcRow {
    pub SatisfactionNpcParams: [SatisfactionNpcParamsElement; 6],
    pub RankParams: [RankParamsElement; 6],
    pub Level: u32,
    pub Npc: i32,
    pub QuestRequired: i32,
    pub Icon: i32,
    pub LevelUnlock: u8,
    pub DeliveriesPerWeek: u8,
    pub GlamourIndex: u8,
    pub Unknown19: u8,
    pub Unknown20: u8,
}
