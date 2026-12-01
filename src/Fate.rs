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
pub struct ObjectiveIconElement {
    pub LayoutId: u32,
    pub Icon: u16,
}
#[derive(Debug, Clone, Default)]
pub struct FateSheet {
    sheet: Sheet,
}
impl FateSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 113usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Fate")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Fate", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<FateRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<FateRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for FateSheet {
    type Row = FateRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            Description: row.columns[1].into_string().cloned()?,
            Objective: row.columns[2].into_string().cloned()?,
            StatusText: [
                row.columns[3].into_string().cloned()?,
                row.columns[4].into_string().cloned()?,
                row.columns[5].into_string().cloned()?,
            ],
            ArrayEventHandler: row.columns[38].into_u32().copied()?,
            Unknown1: row.columns[39].into_u32().copied()?,
            Unknown14: row.columns[40].into_u32().copied()?,
            ReqEventItem: row.columns[41].into_u32().copied()?,
            TurnInEventItem: row.columns[42].into_u32().copied()?,
            Unknown2: [
                row.columns[43].into_u32().copied()?,
                row.columns[44].into_u32().copied()?,
                row.columns[45].into_u32().copied()?,
            ],
            Unknown10: row.columns[46].into_u32().copied()?,
            Unknown11: row.columns[47].into_u32().copied()?,
            Unknown12: row.columns[48].into_u32().copied()?,
            ObjectiveIcon: [
                ObjectiveIconElement {
                    LayoutId: row.columns[49].into_u32().copied()?,
                    Icon: row.columns[81].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[50].into_u32().copied()?,
                    Icon: row.columns[82].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[51].into_u32().copied()?,
                    Icon: row.columns[83].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[52].into_u32().copied()?,
                    Icon: row.columns[84].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[53].into_u32().copied()?,
                    Icon: row.columns[85].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[54].into_u32().copied()?,
                    Icon: row.columns[86].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[55].into_u32().copied()?,
                    Icon: row.columns[87].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[56].into_u32().copied()?,
                    Icon: row.columns[88].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[57].into_u32().copied()?,
                    Icon: row.columns[89].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[58].into_u32().copied()?,
                    Icon: row.columns[90].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[59].into_u32().copied()?,
                    Icon: row.columns[91].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[60].into_u32().copied()?,
                    Icon: row.columns[92].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[61].into_u32().copied()?,
                    Icon: row.columns[93].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[62].into_u32().copied()?,
                    Icon: row.columns[94].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[63].into_u32().copied()?,
                    Icon: row.columns[95].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[64].into_u32().copied()?,
                    Icon: row.columns[96].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[65].into_u32().copied()?,
                    Icon: row.columns[97].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[66].into_u32().copied()?,
                    Icon: row.columns[98].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[67].into_u32().copied()?,
                    Icon: row.columns[99].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[68].into_u32().copied()?,
                    Icon: row.columns[100].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[69].into_u32().copied()?,
                    Icon: row.columns[101].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[70].into_u32().copied()?,
                    Icon: row.columns[102].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[71].into_u32().copied()?,
                    Icon: row.columns[103].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[72].into_u32().copied()?,
                    Icon: row.columns[104].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[73].into_u32().copied()?,
                    Icon: row.columns[105].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[74].into_u32().copied()?,
                    Icon: row.columns[106].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[75].into_u32().copied()?,
                    Icon: row.columns[107].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[76].into_u32().copied()?,
                    Icon: row.columns[108].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[77].into_u32().copied()?,
                    Icon: row.columns[109].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[78].into_u32().copied()?,
                    Icon: row.columns[110].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[79].into_u32().copied()?,
                    Icon: row.columns[111].into_u16().copied()?,
                },
                ObjectiveIconElement {
                    LayoutId: row.columns[80].into_u32().copied()?,
                    Icon: row.columns[112].into_u16().copied()?,
                },
            ],
            Location: row.columns[9].into_u32().copied()?,
            EventItem: row.columns[12].into_u32().copied()?,
            Icon: row.columns[16].into_u32().copied()?,
            MapIcon: row.columns[17].into_u32().copied()?,
            InactiveMapIcon: row.columns[18].into_u32().copied()?,
            LGBGuardNPCLocation: row.columns[20].into_u32().copied()?,
            RequiredQuest: row.columns[25].into_u32().copied()?,
            FATEChain: row.columns[34].into_u32().copied()?,
            RequiredQuest2: row.columns[36].into_u32().copied()?,
            FateRuleEx: row.columns[8].into_u16().copied()?,
            Music: row.columns[19].into_u16().copied()?,
            ScreenImageAccept: row.columns[21].into_u16().copied()?,
            ScreenImageComplete: row.columns[22].into_u16().copied()?,
            ScreenImageFailed: row.columns[23].into_u16().copied()?,
            GivenStatus: row.columns[28].into_u16().copied()?,
            Unknown4: row.columns[30].into_u16().copied()?,
            OccupiedPermission: row.columns[37].into_u16().copied()?,
            FateMode: row.columns[6].into_u8().copied()?,
            Rule: row.columns[7].into_u8().copied()?,
            ClassJobLevel: row.columns[10].into_u8().copied()?,
            ClassJobLevelMax: row.columns[11].into_u8().copied()?,
            StatusValue: [
                row.columns[13].into_u8().copied()?,
                row.columns[14].into_u8().copied()?,
                row.columns[15].into_u8().copied()?,
            ],
            Unknown6: row.columns[24].into_u8().copied()?,
            RequiredClassJobCategory: row.columns[35].into_u8().copied()?,
            SpecialFate: row.columns[26].into_bool().copied()?,
            Unknown8: row.columns[27].into_bool().copied()?,
            Unknown15: row.columns[29].into_bool().copied()?,
            AdventEvent: row.columns[31].into_bool().copied()?,
            MoonFaireEvent: row.columns[32].into_bool().copied()?,
            Unknown9: row.columns[33].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a FateSheet {
    type Item = (u32, Vec<(u16, FateRow)>);
    type IntoIter = StructuredSheetIterator<'a, FateSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, FateSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for FateSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FateRow {
    pub Name: SeString,
    pub Description: SeString,
    pub Objective: SeString,
    pub StatusText: [SeString; 3],
    pub ArrayEventHandler: u32,
    pub Unknown1: u32,
    pub Unknown14: u32,
    pub ReqEventItem: u32,
    pub TurnInEventItem: u32,
    pub Unknown2: [u32; 3],
    pub Unknown10: u32,
    pub Unknown11: u32,
    pub Unknown12: u32,
    pub ObjectiveIcon: [ObjectiveIconElement; 32],
    ///"Instance ID of the EventRange where this spawns."
    pub Location: u32,
    pub EventItem: u32,
    pub Icon: u32,
    pub MapIcon: u32,
    pub InactiveMapIcon: u32,
    pub LGBGuardNPCLocation: u32,
    pub RequiredQuest: u32,
    pub FATEChain: u32,
    ///"Used when Unknown6 is 3"
    pub RequiredQuest2: u32,
    pub FateRuleEx: u16,
    pub Music: u16,
    pub ScreenImageAccept: u16,
    pub ScreenImageComplete: u16,
    pub ScreenImageFailed: u16,
    pub GivenStatus: u16,
    pub Unknown4: u16,
    pub OccupiedPermission: u16,
    pub FateMode: u8,
    pub Rule: u8,
    pub ClassJobLevel: u8,
    pub ClassJobLevelMax: u8,
    pub StatusValue: [u8; 3],
    pub Unknown6: u8,
    pub RequiredClassJobCategory: u8,
    pub SpecialFate: bool,
    pub Unknown8: bool,
    pub Unknown15: bool,
    pub AdventEvent: bool,
    pub MoonFaireEvent: bool,
    pub Unknown9: bool,
}
