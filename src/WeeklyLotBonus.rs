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
pub struct WeeklyLotBonusParamElement {
    pub Unknown0: u16,
    pub WeeklyLotBonusThreshold: u8,
    pub Unknown1: u8,
}
#[derive(Debug, Clone, Default)]
pub struct WeeklyLotBonusSheet {
    sheet: Sheet,
}
impl WeeklyLotBonusSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 96usize] = [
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("WeeklyLotBonus")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "WeeklyLotBonus", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<WeeklyLotBonusRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<WeeklyLotBonusRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for WeeklyLotBonusSheet {
    type Row = WeeklyLotBonusRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            WeeklyLotBonusParam: [
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[32].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[0].into_u8().copied()?,
                    Unknown1: row.columns[64].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[33].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[1].into_u8().copied()?,
                    Unknown1: row.columns[65].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[34].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[2].into_u8().copied()?,
                    Unknown1: row.columns[66].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[35].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[3].into_u8().copied()?,
                    Unknown1: row.columns[67].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[36].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[4].into_u8().copied()?,
                    Unknown1: row.columns[68].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[37].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[5].into_u8().copied()?,
                    Unknown1: row.columns[69].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[38].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[6].into_u8().copied()?,
                    Unknown1: row.columns[70].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[39].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[7].into_u8().copied()?,
                    Unknown1: row.columns[71].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[40].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[8].into_u8().copied()?,
                    Unknown1: row.columns[72].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[41].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[9].into_u8().copied()?,
                    Unknown1: row.columns[73].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[42].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[10].into_u8().copied()?,
                    Unknown1: row.columns[74].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[43].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[11].into_u8().copied()?,
                    Unknown1: row.columns[75].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[44].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[12].into_u8().copied()?,
                    Unknown1: row.columns[76].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[45].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[13].into_u8().copied()?,
                    Unknown1: row.columns[77].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[46].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[14].into_u8().copied()?,
                    Unknown1: row.columns[78].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[47].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[15].into_u8().copied()?,
                    Unknown1: row.columns[79].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[48].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[16].into_u8().copied()?,
                    Unknown1: row.columns[80].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[49].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[17].into_u8().copied()?,
                    Unknown1: row.columns[81].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[50].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[18].into_u8().copied()?,
                    Unknown1: row.columns[82].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[51].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[19].into_u8().copied()?,
                    Unknown1: row.columns[83].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[52].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[20].into_u8().copied()?,
                    Unknown1: row.columns[84].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[53].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[21].into_u8().copied()?,
                    Unknown1: row.columns[85].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[54].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[22].into_u8().copied()?,
                    Unknown1: row.columns[86].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[55].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[23].into_u8().copied()?,
                    Unknown1: row.columns[87].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[56].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[24].into_u8().copied()?,
                    Unknown1: row.columns[88].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[57].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[25].into_u8().copied()?,
                    Unknown1: row.columns[89].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[58].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[26].into_u8().copied()?,
                    Unknown1: row.columns[90].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[59].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[27].into_u8().copied()?,
                    Unknown1: row.columns[91].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[60].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[28].into_u8().copied()?,
                    Unknown1: row.columns[92].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[61].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[29].into_u8().copied()?,
                    Unknown1: row.columns[93].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[62].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[30].into_u8().copied()?,
                    Unknown1: row.columns[94].into_u8().copied()?,
                },
                WeeklyLotBonusParamElement {
                    Unknown0: row.columns[63].into_u16().copied()?,
                    WeeklyLotBonusThreshold: row.columns[31].into_u8().copied()?,
                    Unknown1: row.columns[95].into_u8().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a WeeklyLotBonusSheet {
    type Item = (u32, Vec<(u16, WeeklyLotBonusRow)>);
    type IntoIter = StructuredSheetIterator<'a, WeeklyLotBonusSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, WeeklyLotBonusSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct WeeklyLotBonusRow {
    pub WeeklyLotBonusParam: [WeeklyLotBonusParamElement; 32],
}
