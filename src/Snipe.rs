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
pub struct SnipeDataElement {
    pub DataEventNPC: u32,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Unknown3: u16,
    pub Unknown4: u8,
    pub Unknown5: u8,
}
#[derive(Debug, Clone, Default)]
pub struct SnipeSheet {
    sheet: Sheet,
}
impl SnipeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 107usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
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
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Snipe")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Snipe", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SnipeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SnipeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SnipeSheet {
    type Row = SnipeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            SnipeData: [
                SnipeDataElement {
                    DataEventNPC: row.columns[17].into_u32().copied()?,
                    Unknown0: row.columns[25].into_u16().copied()?,
                    Unknown1: row.columns[33].into_u16().copied()?,
                    Unknown2: row.columns[49].into_u16().copied()?,
                    Unknown3: row.columns[57].into_u16().copied()?,
                    Unknown4: row.columns[41].into_u8().copied()?,
                    Unknown5: row.columns[65].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[18].into_u32().copied()?,
                    Unknown0: row.columns[26].into_u16().copied()?,
                    Unknown1: row.columns[34].into_u16().copied()?,
                    Unknown2: row.columns[50].into_u16().copied()?,
                    Unknown3: row.columns[58].into_u16().copied()?,
                    Unknown4: row.columns[42].into_u8().copied()?,
                    Unknown5: row.columns[66].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[19].into_u32().copied()?,
                    Unknown0: row.columns[27].into_u16().copied()?,
                    Unknown1: row.columns[35].into_u16().copied()?,
                    Unknown2: row.columns[51].into_u16().copied()?,
                    Unknown3: row.columns[59].into_u16().copied()?,
                    Unknown4: row.columns[43].into_u8().copied()?,
                    Unknown5: row.columns[67].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[20].into_u32().copied()?,
                    Unknown0: row.columns[28].into_u16().copied()?,
                    Unknown1: row.columns[36].into_u16().copied()?,
                    Unknown2: row.columns[52].into_u16().copied()?,
                    Unknown3: row.columns[60].into_u16().copied()?,
                    Unknown4: row.columns[44].into_u8().copied()?,
                    Unknown5: row.columns[68].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[21].into_u32().copied()?,
                    Unknown0: row.columns[29].into_u16().copied()?,
                    Unknown1: row.columns[37].into_u16().copied()?,
                    Unknown2: row.columns[53].into_u16().copied()?,
                    Unknown3: row.columns[61].into_u16().copied()?,
                    Unknown4: row.columns[45].into_u8().copied()?,
                    Unknown5: row.columns[69].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[22].into_u32().copied()?,
                    Unknown0: row.columns[30].into_u16().copied()?,
                    Unknown1: row.columns[38].into_u16().copied()?,
                    Unknown2: row.columns[54].into_u16().copied()?,
                    Unknown3: row.columns[62].into_u16().copied()?,
                    Unknown4: row.columns[46].into_u8().copied()?,
                    Unknown5: row.columns[70].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[23].into_u32().copied()?,
                    Unknown0: row.columns[31].into_u16().copied()?,
                    Unknown1: row.columns[39].into_u16().copied()?,
                    Unknown2: row.columns[55].into_u16().copied()?,
                    Unknown3: row.columns[63].into_u16().copied()?,
                    Unknown4: row.columns[47].into_u8().copied()?,
                    Unknown5: row.columns[71].into_u8().copied()?,
                },
                SnipeDataElement {
                    DataEventNPC: row.columns[24].into_u32().copied()?,
                    Unknown0: row.columns[32].into_u16().copied()?,
                    Unknown1: row.columns[40].into_u16().copied()?,
                    Unknown2: row.columns[56].into_u16().copied()?,
                    Unknown3: row.columns[64].into_u16().copied()?,
                    Unknown4: row.columns[48].into_u8().copied()?,
                    Unknown5: row.columns[72].into_u8().copied()?,
                },
            ],
            EventNPC: [
                row.columns[73].into_u32().copied()?,
                row.columns[74].into_u32().copied()?,
                row.columns[75].into_u32().copied()?,
                row.columns[76].into_u32().copied()?,
                row.columns[77].into_u32().copied()?,
                row.columns[78].into_u32().copied()?,
                row.columns[79].into_u32().copied()?,
                row.columns[80].into_u32().copied()?,
            ],
            Unknown0: row.columns[89].into_u32().copied()?,
            Unknown1: row.columns[81].into_u16().copied()?,
            Unknown2: row.columns[85].into_u8().copied()?,
            Unknown3: row.columns[90].into_u32().copied()?,
            Unknown4: row.columns[82].into_u16().copied()?,
            Unknown5: row.columns[86].into_u8().copied()?,
            Unknown6: row.columns[91].into_u32().copied()?,
            Unknown7: row.columns[83].into_u16().copied()?,
            Unknown8: row.columns[87].into_u8().copied()?,
            Unknown9: row.columns[92].into_u32().copied()?,
            Unknown10: row.columns[84].into_u16().copied()?,
            Unknown11: row.columns[88].into_u8().copied()?,
            Objective0: row.columns[93].into_string().cloned()?,
            Hint0: row.columns[94].into_string().cloned()?,
            Objective1: row.columns[95].into_string().cloned()?,
            Hint1: row.columns[96].into_string().cloned()?,
            Unknown12: row.columns[97].into_string().cloned()?,
            Unknown13: row.columns[98].into_string().cloned()?,
            Unknown14: row.columns[99].into_string().cloned()?,
            Unknown15: row.columns[100].into_string().cloned()?,
            Unknown16: row.columns[101].into_string().cloned()?,
            Unknown17: row.columns[102].into_string().cloned()?,
            Unknown18: row.columns[103].into_string().cloned()?,
            ActionText: row.columns[104].into_string().cloned()?,
            Unknown19: row.columns[105].into_u8().copied()?,
            Unknown20: row.columns[106].into_u8().copied()?,
            VFXFire: row.columns[11].into_string().cloned()?,
            VFXHit: row.columns[12].into_string().cloned()?,
            VFXMiss: row.columns[13].into_string().cloned()?,
            VFXAdditional: row.columns[14].into_string().cloned()?,
            LGBTargetMarker: row.columns[0].into_u32().copied()?,
            Unknown21: row.columns[1].into_u16().copied()?,
            Unknown22: row.columns[8].into_u16().copied()?,
            Unknown23: row.columns[15].into_u16().copied()?,
            Unknown24: row.columns[3].into_u8().copied()?,
            Unknown25: row.columns[4].into_u8().copied()?,
            Unknown26: row.columns[5].into_u8().copied()?,
            Unknown27: row.columns[6].into_u8().copied()?,
            Unknown28: row.columns[7].into_u8().copied()?,
            Unknown29: row.columns[9].into_u8().copied()?,
            Unknown30: row.columns[10].into_u8().copied()?,
            Unknown31: row.columns[2].into_bool().copied()?,
            Unknown32: row.columns[16].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SnipeSheet {
    type Item = (u32, Vec<(u16, SnipeRow)>);
    type IntoIter = StructuredSheetIterator<'a, SnipeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SnipeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SnipeRow {
    pub SnipeData: [SnipeDataElement; 8],
    pub EventNPC: [u32; 8],
    pub Unknown0: u32,
    pub Unknown1: u16,
    pub Unknown2: u8,
    pub Unknown3: u32,
    pub Unknown4: u16,
    pub Unknown5: u8,
    pub Unknown6: u32,
    pub Unknown7: u16,
    pub Unknown8: u8,
    pub Unknown9: u32,
    pub Unknown10: u16,
    pub Unknown11: u8,
    pub Objective0: SeString,
    pub Hint0: SeString,
    pub Objective1: SeString,
    pub Hint1: SeString,
    pub Unknown12: SeString,
    pub Unknown13: SeString,
    pub Unknown14: SeString,
    pub Unknown15: SeString,
    pub Unknown16: SeString,
    pub Unknown17: SeString,
    pub Unknown18: SeString,
    pub ActionText: SeString,
    pub Unknown19: u8,
    pub Unknown20: u8,
    pub VFXFire: SeString,
    pub VFXHit: SeString,
    pub VFXMiss: SeString,
    pub VFXAdditional: SeString,
    pub LGBTargetMarker: u32,
    pub Unknown21: u16,
    pub Unknown22: u16,
    pub Unknown23: u16,
    pub Unknown24: u8,
    pub Unknown25: u8,
    pub Unknown26: u8,
    pub Unknown27: u8,
    pub Unknown28: u8,
    pub Unknown29: u8,
    pub Unknown30: u8,
    pub Unknown31: bool,
    pub Unknown32: bool,
}
