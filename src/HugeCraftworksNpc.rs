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
pub struct HugeCraftworksTurnInParamElement {
    pub RequestedItem: u32,
    pub Unknown0: u16,
    pub RequestedQuantity: u8,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Unknown5: u8,
    pub Unknown6: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct HugeCraftworksRewardParamElement {
    pub RewardItem: [u32; 2],
    pub RewardQuantity: [u8; 2],
    pub RewardHQ: [bool; 2],
}
#[derive(Debug, Clone, Default)]
pub struct HugeCraftworksNpcSheet {
    sheet: Sheet,
}
impl HugeCraftworksNpcSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 93usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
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
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("HugeCraftworksNpc")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "HugeCraftworksNpc", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<HugeCraftworksNpcRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<HugeCraftworksNpcRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for HugeCraftworksNpcSheet {
    type Row = HugeCraftworksNpcRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            HugeCraftworksTurnInParam: [
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[2].into_u32().copied()?,
                    Unknown0: row.columns[38].into_u16().copied()?,
                    RequestedQuantity: row.columns[8].into_u8().copied()?,
                    Unknown1: row.columns[20].into_u8().copied()?,
                    Unknown2: row.columns[26].into_u8().copied()?,
                    Unknown3: row.columns[32].into_u8().copied()?,
                    Unknown4: row.columns[44].into_u8().copied()?,
                    Unknown5: row.columns[50].into_u8().copied()?,
                    Unknown6: row.columns[14].into_bool().copied()?,
                },
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[3].into_u32().copied()?,
                    Unknown0: row.columns[39].into_u16().copied()?,
                    RequestedQuantity: row.columns[9].into_u8().copied()?,
                    Unknown1: row.columns[21].into_u8().copied()?,
                    Unknown2: row.columns[27].into_u8().copied()?,
                    Unknown3: row.columns[33].into_u8().copied()?,
                    Unknown4: row.columns[45].into_u8().copied()?,
                    Unknown5: row.columns[51].into_u8().copied()?,
                    Unknown6: row.columns[15].into_bool().copied()?,
                },
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[4].into_u32().copied()?,
                    Unknown0: row.columns[40].into_u16().copied()?,
                    RequestedQuantity: row.columns[10].into_u8().copied()?,
                    Unknown1: row.columns[22].into_u8().copied()?,
                    Unknown2: row.columns[28].into_u8().copied()?,
                    Unknown3: row.columns[34].into_u8().copied()?,
                    Unknown4: row.columns[46].into_u8().copied()?,
                    Unknown5: row.columns[52].into_u8().copied()?,
                    Unknown6: row.columns[16].into_bool().copied()?,
                },
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[5].into_u32().copied()?,
                    Unknown0: row.columns[41].into_u16().copied()?,
                    RequestedQuantity: row.columns[11].into_u8().copied()?,
                    Unknown1: row.columns[23].into_u8().copied()?,
                    Unknown2: row.columns[29].into_u8().copied()?,
                    Unknown3: row.columns[35].into_u8().copied()?,
                    Unknown4: row.columns[47].into_u8().copied()?,
                    Unknown5: row.columns[53].into_u8().copied()?,
                    Unknown6: row.columns[17].into_bool().copied()?,
                },
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[6].into_u32().copied()?,
                    Unknown0: row.columns[42].into_u16().copied()?,
                    RequestedQuantity: row.columns[12].into_u8().copied()?,
                    Unknown1: row.columns[24].into_u8().copied()?,
                    Unknown2: row.columns[30].into_u8().copied()?,
                    Unknown3: row.columns[36].into_u8().copied()?,
                    Unknown4: row.columns[48].into_u8().copied()?,
                    Unknown5: row.columns[54].into_u8().copied()?,
                    Unknown6: row.columns[18].into_bool().copied()?,
                },
                HugeCraftworksTurnInParamElement {
                    RequestedItem: row.columns[7].into_u32().copied()?,
                    Unknown0: row.columns[43].into_u16().copied()?,
                    RequestedQuantity: row.columns[13].into_u8().copied()?,
                    Unknown1: row.columns[25].into_u8().copied()?,
                    Unknown2: row.columns[31].into_u8().copied()?,
                    Unknown3: row.columns[37].into_u8().copied()?,
                    Unknown4: row.columns[49].into_u8().copied()?,
                    Unknown5: row.columns[55].into_u8().copied()?,
                    Unknown6: row.columns[19].into_bool().copied()?,
                },
            ],
            HugeCraftworksRewardParam: [
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[56].into_u32().copied()?,
                        row.columns[74].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[68].into_u8().copied()?,
                        row.columns[86].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[62].into_bool().copied()?,
                        row.columns[80].into_bool().copied()?,
                    ],
                },
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[57].into_u32().copied()?,
                        row.columns[75].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[69].into_u8().copied()?,
                        row.columns[87].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[63].into_bool().copied()?,
                        row.columns[81].into_bool().copied()?,
                    ],
                },
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[58].into_u32().copied()?,
                        row.columns[76].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[70].into_u8().copied()?,
                        row.columns[88].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[64].into_bool().copied()?,
                        row.columns[82].into_bool().copied()?,
                    ],
                },
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[59].into_u32().copied()?,
                        row.columns[77].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[71].into_u8().copied()?,
                        row.columns[89].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[65].into_bool().copied()?,
                        row.columns[83].into_bool().copied()?,
                    ],
                },
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[60].into_u32().copied()?,
                        row.columns[78].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[72].into_u8().copied()?,
                        row.columns[90].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[66].into_bool().copied()?,
                        row.columns[84].into_bool().copied()?,
                    ],
                },
                HugeCraftworksRewardParamElement {
                    RewardItem: [
                        row.columns[61].into_u32().copied()?,
                        row.columns[79].into_u32().copied()?,
                    ],
                    RewardQuantity: [
                        row.columns[73].into_u8().copied()?,
                        row.columns[91].into_u8().copied()?,
                    ],
                    RewardHQ: [
                        row.columns[67].into_bool().copied()?,
                        row.columns[85].into_bool().copied()?,
                    ],
                },
            ],
            Transient: row.columns[92].into_string().cloned()?,
            EventNpc: row.columns[0].into_u32().copied()?,
            ClassJobCategory: row.columns[1].into_u16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a HugeCraftworksNpcSheet {
    type Item = (u32, Vec<(u16, HugeCraftworksNpcRow)>);
    type IntoIter = StructuredSheetIterator<'a, HugeCraftworksNpcSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, HugeCraftworksNpcSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for HugeCraftworksNpcSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.EventNpc.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HugeCraftworksNpcRow {
    pub HugeCraftworksTurnInParam: [HugeCraftworksTurnInParamElement; 6],
    pub HugeCraftworksRewardParam: [HugeCraftworksRewardParamElement; 6],
    pub Transient: SeString,
    pub EventNpc: u32,
    pub ClassJobCategory: u16,
}
