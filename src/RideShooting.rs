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
pub struct RideShootingParamsElement {
    pub Unknown0: u32,
    pub PopRange: u32,
    pub ENpc: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub ENpcScale: u8,
    pub Unknown6: u8,
    pub Unknown7: u8,
    pub Unknown8: u8,
    pub Unknown9: u8,
    pub Unknown10: u8,
}
#[derive(Debug, Clone, Default)]
pub struct RideShootingSheet {
    sheet: Sheet,
}
impl RideShootingSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 118usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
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
        let exh = resolver.read_excel_sheet_header("RideShooting")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "RideShooting", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<RideShootingRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<RideShootingRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for RideShootingSheet {
    type Row = RideShootingRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            RideShootingParams: [
                RideShootingParamsElement {
                    Unknown0: row.columns[6].into_u32().copied()?,
                    PopRange: row.columns[14].into_u32().copied()?,
                    ENpc: row.columns[22].into_u32().copied()?,
                    Unknown1: row.columns[38].into_u32().copied()?,
                    Unknown2: row.columns[54].into_u32().copied()?,
                    Unknown3: row.columns[70].into_u32().copied()?,
                    Unknown4: row.columns[86].into_u32().copied()?,
                    Unknown5: row.columns[102].into_u32().copied()?,
                    ENpcScale: row.columns[30].into_u8().copied()?,
                    Unknown6: row.columns[46].into_u8().copied()?,
                    Unknown7: row.columns[62].into_u8().copied()?,
                    Unknown8: row.columns[78].into_u8().copied()?,
                    Unknown9: row.columns[94].into_u8().copied()?,
                    Unknown10: row.columns[110].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[7].into_u32().copied()?,
                    PopRange: row.columns[15].into_u32().copied()?,
                    ENpc: row.columns[23].into_u32().copied()?,
                    Unknown1: row.columns[39].into_u32().copied()?,
                    Unknown2: row.columns[55].into_u32().copied()?,
                    Unknown3: row.columns[71].into_u32().copied()?,
                    Unknown4: row.columns[87].into_u32().copied()?,
                    Unknown5: row.columns[103].into_u32().copied()?,
                    ENpcScale: row.columns[31].into_u8().copied()?,
                    Unknown6: row.columns[47].into_u8().copied()?,
                    Unknown7: row.columns[63].into_u8().copied()?,
                    Unknown8: row.columns[79].into_u8().copied()?,
                    Unknown9: row.columns[95].into_u8().copied()?,
                    Unknown10: row.columns[111].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[8].into_u32().copied()?,
                    PopRange: row.columns[16].into_u32().copied()?,
                    ENpc: row.columns[24].into_u32().copied()?,
                    Unknown1: row.columns[40].into_u32().copied()?,
                    Unknown2: row.columns[56].into_u32().copied()?,
                    Unknown3: row.columns[72].into_u32().copied()?,
                    Unknown4: row.columns[88].into_u32().copied()?,
                    Unknown5: row.columns[104].into_u32().copied()?,
                    ENpcScale: row.columns[32].into_u8().copied()?,
                    Unknown6: row.columns[48].into_u8().copied()?,
                    Unknown7: row.columns[64].into_u8().copied()?,
                    Unknown8: row.columns[80].into_u8().copied()?,
                    Unknown9: row.columns[96].into_u8().copied()?,
                    Unknown10: row.columns[112].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[9].into_u32().copied()?,
                    PopRange: row.columns[17].into_u32().copied()?,
                    ENpc: row.columns[25].into_u32().copied()?,
                    Unknown1: row.columns[41].into_u32().copied()?,
                    Unknown2: row.columns[57].into_u32().copied()?,
                    Unknown3: row.columns[73].into_u32().copied()?,
                    Unknown4: row.columns[89].into_u32().copied()?,
                    Unknown5: row.columns[105].into_u32().copied()?,
                    ENpcScale: row.columns[33].into_u8().copied()?,
                    Unknown6: row.columns[49].into_u8().copied()?,
                    Unknown7: row.columns[65].into_u8().copied()?,
                    Unknown8: row.columns[81].into_u8().copied()?,
                    Unknown9: row.columns[97].into_u8().copied()?,
                    Unknown10: row.columns[113].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[10].into_u32().copied()?,
                    PopRange: row.columns[18].into_u32().copied()?,
                    ENpc: row.columns[26].into_u32().copied()?,
                    Unknown1: row.columns[42].into_u32().copied()?,
                    Unknown2: row.columns[58].into_u32().copied()?,
                    Unknown3: row.columns[74].into_u32().copied()?,
                    Unknown4: row.columns[90].into_u32().copied()?,
                    Unknown5: row.columns[106].into_u32().copied()?,
                    ENpcScale: row.columns[34].into_u8().copied()?,
                    Unknown6: row.columns[50].into_u8().copied()?,
                    Unknown7: row.columns[66].into_u8().copied()?,
                    Unknown8: row.columns[82].into_u8().copied()?,
                    Unknown9: row.columns[98].into_u8().copied()?,
                    Unknown10: row.columns[114].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[11].into_u32().copied()?,
                    PopRange: row.columns[19].into_u32().copied()?,
                    ENpc: row.columns[27].into_u32().copied()?,
                    Unknown1: row.columns[43].into_u32().copied()?,
                    Unknown2: row.columns[59].into_u32().copied()?,
                    Unknown3: row.columns[75].into_u32().copied()?,
                    Unknown4: row.columns[91].into_u32().copied()?,
                    Unknown5: row.columns[107].into_u32().copied()?,
                    ENpcScale: row.columns[35].into_u8().copied()?,
                    Unknown6: row.columns[51].into_u8().copied()?,
                    Unknown7: row.columns[67].into_u8().copied()?,
                    Unknown8: row.columns[83].into_u8().copied()?,
                    Unknown9: row.columns[99].into_u8().copied()?,
                    Unknown10: row.columns[115].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[12].into_u32().copied()?,
                    PopRange: row.columns[20].into_u32().copied()?,
                    ENpc: row.columns[28].into_u32().copied()?,
                    Unknown1: row.columns[44].into_u32().copied()?,
                    Unknown2: row.columns[60].into_u32().copied()?,
                    Unknown3: row.columns[76].into_u32().copied()?,
                    Unknown4: row.columns[92].into_u32().copied()?,
                    Unknown5: row.columns[108].into_u32().copied()?,
                    ENpcScale: row.columns[36].into_u8().copied()?,
                    Unknown6: row.columns[52].into_u8().copied()?,
                    Unknown7: row.columns[68].into_u8().copied()?,
                    Unknown8: row.columns[84].into_u8().copied()?,
                    Unknown9: row.columns[100].into_u8().copied()?,
                    Unknown10: row.columns[116].into_u8().copied()?,
                },
                RideShootingParamsElement {
                    Unknown0: row.columns[13].into_u32().copied()?,
                    PopRange: row.columns[21].into_u32().copied()?,
                    ENpc: row.columns[29].into_u32().copied()?,
                    Unknown1: row.columns[45].into_u32().copied()?,
                    Unknown2: row.columns[61].into_u32().copied()?,
                    Unknown3: row.columns[77].into_u32().copied()?,
                    Unknown4: row.columns[93].into_u32().copied()?,
                    Unknown5: row.columns[109].into_u32().copied()?,
                    ENpcScale: row.columns[37].into_u8().copied()?,
                    Unknown6: row.columns[53].into_u8().copied()?,
                    Unknown7: row.columns[69].into_u8().copied()?,
                    Unknown8: row.columns[85].into_u8().copied()?,
                    Unknown9: row.columns[101].into_u8().copied()?,
                    Unknown10: row.columns[117].into_u8().copied()?,
                },
            ],
            GFateRideShooting: row.columns[0].into_u16().copied()?,
            Unknown0: row.columns[3].into_u16().copied()?,
            Unknown1: row.columns[4].into_u16().copied()?,
            StartText: row.columns[5].into_u16().copied()?,
            Unknown2: row.columns[1].into_i16().copied()?,
            Unknown3: row.columns[2].into_i16().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a RideShootingSheet {
    type Item = (u32, Vec<(u16, RideShootingRow)>);
    type IntoIter = StructuredSheetIterator<'a, RideShootingSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, RideShootingSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RideShootingRow {
    pub RideShootingParams: [RideShootingParamsElement; 8],
    pub GFateRideShooting: u16,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub StartText: u16,
    pub Unknown2: i16,
    pub Unknown3: i16,
}
