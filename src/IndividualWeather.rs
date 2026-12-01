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
pub struct IndividualWeatherDataElement {
    pub Quest: u32,
    pub Unknown0: u32,
    pub Weather: u8,
    pub Unknown1: u8,
}
#[derive(Debug, Clone, Default)]
pub struct IndividualWeatherSheet {
    sheet: Sheet,
}
impl IndividualWeatherSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 28usize] = [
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("IndividualWeather")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "IndividualWeather", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<IndividualWeatherRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<IndividualWeatherRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for IndividualWeatherSheet {
    type Row = IndividualWeatherRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            IndividualWeatherData: [
                IndividualWeatherDataElement {
                    Quest: row.columns[14].into_u32().copied()?,
                    Unknown0: row.columns[21].into_u32().copied()?,
                    Weather: row.columns[0].into_u8().copied()?,
                    Unknown1: row.columns[7].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[15].into_u32().copied()?,
                    Unknown0: row.columns[22].into_u32().copied()?,
                    Weather: row.columns[1].into_u8().copied()?,
                    Unknown1: row.columns[8].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[16].into_u32().copied()?,
                    Unknown0: row.columns[23].into_u32().copied()?,
                    Weather: row.columns[2].into_u8().copied()?,
                    Unknown1: row.columns[9].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[17].into_u32().copied()?,
                    Unknown0: row.columns[24].into_u32().copied()?,
                    Weather: row.columns[3].into_u8().copied()?,
                    Unknown1: row.columns[10].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[18].into_u32().copied()?,
                    Unknown0: row.columns[25].into_u32().copied()?,
                    Weather: row.columns[4].into_u8().copied()?,
                    Unknown1: row.columns[11].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[19].into_u32().copied()?,
                    Unknown0: row.columns[26].into_u32().copied()?,
                    Weather: row.columns[5].into_u8().copied()?,
                    Unknown1: row.columns[12].into_u8().copied()?,
                },
                IndividualWeatherDataElement {
                    Quest: row.columns[20].into_u32().copied()?,
                    Unknown0: row.columns[27].into_u32().copied()?,
                    Weather: row.columns[6].into_u8().copied()?,
                    Unknown1: row.columns[13].into_u8().copied()?,
                },
            ],
        })
    }
}
impl<'a> IntoIterator for &'a IndividualWeatherSheet {
    type Item = (u32, Vec<(u16, IndividualWeatherRow)>);
    type IntoIter = StructuredSheetIterator<'a, IndividualWeatherSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, IndividualWeatherSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct IndividualWeatherRow {
    pub IndividualWeatherData: [IndividualWeatherDataElement; 7],
}
