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
pub struct ScriptElement {
    pub ScriptInstruction: SeString,
    pub ScriptArg: u32,
}
#[derive(Debug, Clone, Default)]
pub struct CustomTalkSheet {
    sheet: Sheet,
}
impl CustomTalkSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 720896u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 79usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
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
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::PackedBool4,
        ColumnDataType::PackedBool5,
        ColumnDataType::PackedBool6,
        ColumnDataType::PackedBool7,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool2,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CustomTalk")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CustomTalk", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CustomTalkRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CustomTalkRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CustomTalkSheet {
    type Row = CustomTalkRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Script: [
                ScriptElement {
                    ScriptInstruction: row.columns[3].into_string().cloned()?,
                    ScriptArg: row.columns[33].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[4].into_string().cloned()?,
                    ScriptArg: row.columns[34].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[5].into_string().cloned()?,
                    ScriptArg: row.columns[35].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[6].into_string().cloned()?,
                    ScriptArg: row.columns[36].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[7].into_string().cloned()?,
                    ScriptArg: row.columns[37].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[8].into_string().cloned()?,
                    ScriptArg: row.columns[38].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[9].into_string().cloned()?,
                    ScriptArg: row.columns[39].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[10].into_string().cloned()?,
                    ScriptArg: row.columns[40].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[11].into_string().cloned()?,
                    ScriptArg: row.columns[41].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[12].into_string().cloned()?,
                    ScriptArg: row.columns[42].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[13].into_string().cloned()?,
                    ScriptArg: row.columns[43].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[14].into_string().cloned()?,
                    ScriptArg: row.columns[44].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[15].into_string().cloned()?,
                    ScriptArg: row.columns[45].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[16].into_string().cloned()?,
                    ScriptArg: row.columns[46].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[17].into_string().cloned()?,
                    ScriptArg: row.columns[47].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[18].into_string().cloned()?,
                    ScriptArg: row.columns[48].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[19].into_string().cloned()?,
                    ScriptArg: row.columns[49].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[20].into_string().cloned()?,
                    ScriptArg: row.columns[50].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[21].into_string().cloned()?,
                    ScriptArg: row.columns[51].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[22].into_string().cloned()?,
                    ScriptArg: row.columns[52].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[23].into_string().cloned()?,
                    ScriptArg: row.columns[53].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[24].into_string().cloned()?,
                    ScriptArg: row.columns[54].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[25].into_string().cloned()?,
                    ScriptArg: row.columns[55].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[26].into_string().cloned()?,
                    ScriptArg: row.columns[56].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[27].into_string().cloned()?,
                    ScriptArg: row.columns[57].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[28].into_string().cloned()?,
                    ScriptArg: row.columns[58].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[29].into_string().cloned()?,
                    ScriptArg: row.columns[59].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[30].into_string().cloned()?,
                    ScriptArg: row.columns[60].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[31].into_string().cloned()?,
                    ScriptArg: row.columns[61].into_u32().copied()?,
                },
                ScriptElement {
                    ScriptInstruction: row.columns[32].into_string().cloned()?,
                    ScriptArg: row.columns[62].into_u32().copied()?,
                },
            ],
            MainOption: row.columns[64].into_string().cloned()?,
            SubOption: row.columns[65].into_string().cloned()?,
            Name: row.columns[2].into_string().cloned()?,
            IconActor: row.columns[0].into_u32().copied()?,
            IconMap: row.columns[1].into_u32().copied()?,
            SpecialLinks: row.columns[75].into_u32().copied()?,
            Unknown0: row.columns[76].into_u8().copied()?,
            Unknown1: row.columns[77].into_u8().copied()?,
            Unknown2: row.columns[63].into_bool().copied()?,
            Unknown3: row.columns[66].into_bool().copied()?,
            Unknown4: row.columns[67].into_bool().copied()?,
            Unknown5: row.columns[68].into_bool().copied()?,
            Unknown6: row.columns[69].into_bool().copied()?,
            Unknown7: row.columns[70].into_bool().copied()?,
            Unknown8: row.columns[71].into_bool().copied()?,
            Unknown9: row.columns[72].into_bool().copied()?,
            Unknown10: row.columns[73].into_bool().copied()?,
            Unknown11: row.columns[74].into_bool().copied()?,
            Unknown12: row.columns[78].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CustomTalkSheet {
    type Item = (u32, Vec<(u16, CustomTalkRow)>);
    type IntoIter = StructuredSheetIterator<'a, CustomTalkSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CustomTalkSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CustomTalkSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CustomTalkRow {
    pub Script: [ScriptElement; 30],
    pub MainOption: SeString,
    pub SubOption: SeString,
    pub Name: SeString,
    pub IconActor: u32,
    pub IconMap: u32,
    pub SpecialLinks: u32,
    pub Unknown0: u8,
    pub Unknown1: u8,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: bool,
    pub Unknown6: bool,
    pub Unknown7: bool,
    pub Unknown8: bool,
    pub Unknown9: bool,
    pub Unknown10: bool,
    pub Unknown11: bool,
    pub Unknown12: bool,
}
