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
pub struct GFATEParamsElement {
    pub LGBPopRange: u32,
    pub Icon: u32,
    pub Unknown0: bool,
    pub Unknown1: bool,
    pub Unknown2: bool,
}
#[derive(Debug, Clone, Default)]
pub struct GFATESheet {
    sheet: Sheet,
}
impl GFATESheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 87usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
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
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool2,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GFATE")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "GFATE", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GFATERow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GFATERow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GFATESheet {
    type Row = GFATERow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            GFATEParams: [
                GFATEParamsElement {
                    LGBPopRange: row.columns[7].into_u32().copied()?,
                    Icon: row.columns[23].into_u32().copied()?,
                    Unknown0: row.columns[39].into_bool().copied()?,
                    Unknown1: row.columns[55].into_bool().copied()?,
                    Unknown2: row.columns[71].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[8].into_u32().copied()?,
                    Icon: row.columns[24].into_u32().copied()?,
                    Unknown0: row.columns[40].into_bool().copied()?,
                    Unknown1: row.columns[56].into_bool().copied()?,
                    Unknown2: row.columns[72].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[9].into_u32().copied()?,
                    Icon: row.columns[25].into_u32().copied()?,
                    Unknown0: row.columns[41].into_bool().copied()?,
                    Unknown1: row.columns[57].into_bool().copied()?,
                    Unknown2: row.columns[73].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[10].into_u32().copied()?,
                    Icon: row.columns[26].into_u32().copied()?,
                    Unknown0: row.columns[42].into_bool().copied()?,
                    Unknown1: row.columns[58].into_bool().copied()?,
                    Unknown2: row.columns[74].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[11].into_u32().copied()?,
                    Icon: row.columns[27].into_u32().copied()?,
                    Unknown0: row.columns[43].into_bool().copied()?,
                    Unknown1: row.columns[59].into_bool().copied()?,
                    Unknown2: row.columns[75].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[12].into_u32().copied()?,
                    Icon: row.columns[28].into_u32().copied()?,
                    Unknown0: row.columns[44].into_bool().copied()?,
                    Unknown1: row.columns[60].into_bool().copied()?,
                    Unknown2: row.columns[76].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[13].into_u32().copied()?,
                    Icon: row.columns[29].into_u32().copied()?,
                    Unknown0: row.columns[45].into_bool().copied()?,
                    Unknown1: row.columns[61].into_bool().copied()?,
                    Unknown2: row.columns[77].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[14].into_u32().copied()?,
                    Icon: row.columns[30].into_u32().copied()?,
                    Unknown0: row.columns[46].into_bool().copied()?,
                    Unknown1: row.columns[62].into_bool().copied()?,
                    Unknown2: row.columns[78].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[15].into_u32().copied()?,
                    Icon: row.columns[31].into_u32().copied()?,
                    Unknown0: row.columns[47].into_bool().copied()?,
                    Unknown1: row.columns[63].into_bool().copied()?,
                    Unknown2: row.columns[79].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[16].into_u32().copied()?,
                    Icon: row.columns[32].into_u32().copied()?,
                    Unknown0: row.columns[48].into_bool().copied()?,
                    Unknown1: row.columns[64].into_bool().copied()?,
                    Unknown2: row.columns[80].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[17].into_u32().copied()?,
                    Icon: row.columns[33].into_u32().copied()?,
                    Unknown0: row.columns[49].into_bool().copied()?,
                    Unknown1: row.columns[65].into_bool().copied()?,
                    Unknown2: row.columns[81].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[18].into_u32().copied()?,
                    Icon: row.columns[34].into_u32().copied()?,
                    Unknown0: row.columns[50].into_bool().copied()?,
                    Unknown1: row.columns[66].into_bool().copied()?,
                    Unknown2: row.columns[82].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[19].into_u32().copied()?,
                    Icon: row.columns[35].into_u32().copied()?,
                    Unknown0: row.columns[51].into_bool().copied()?,
                    Unknown1: row.columns[67].into_bool().copied()?,
                    Unknown2: row.columns[83].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[20].into_u32().copied()?,
                    Icon: row.columns[36].into_u32().copied()?,
                    Unknown0: row.columns[52].into_bool().copied()?,
                    Unknown1: row.columns[68].into_bool().copied()?,
                    Unknown2: row.columns[84].into_bool().copied()?,
                },
                GFATEParamsElement {
                    LGBPopRange: row.columns[21].into_u32().copied()?,
                    Icon: row.columns[37].into_u32().copied()?,
                    Unknown0: row.columns[53].into_bool().copied()?,
                    Unknown1: row.columns[69].into_bool().copied()?,
                    Unknown2: row.columns[85].into_bool().copied()?,
                },
            ],
            Unknown0: row.columns[22].into_u32().copied()?,
            Unknown1: row.columns[38].into_u32().copied()?,
            Unknown2: row.columns[54].into_bool().copied()?,
            Unknown3: row.columns[70].into_bool().copied()?,
            Unknown4: row.columns[86].into_bool().copied()?,
            Unknown5: row.columns[2].into_u32().copied()?,
            Unknown6: row.columns[6].into_u32().copied()?,
            Unknown7: row.columns[3].into_u16().copied()?,
            Unknown8: row.columns[4].into_u16().copied()?,
            Unknown9: row.columns[5].into_u16().copied()?,
            Type: row.columns[0].into_u8().copied()?,
            Unknown11: row.columns[1].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a GFATESheet {
    type Item = (u32, Vec<(u16, GFATERow)>);
    type IntoIter = StructuredSheetIterator<'a, GFATESheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GFATESheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for GFATESheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Type.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GFATERow {
    pub GFATEParams: [GFATEParamsElement; 15],
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: bool,
    pub Unknown3: bool,
    pub Unknown4: bool,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u16,
    pub Unknown8: u16,
    pub Unknown9: u16,
    pub Type: u8,
    pub Unknown11: u8,
}
