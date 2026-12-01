//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone, Default)]
pub struct AirshipExplorationPointSheet {
    sheet: Sheet,
}
impl AirshipExplorationPointSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::PackedBool0,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("AirshipExplorationPoint")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "AirshipExplorationPoint", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AirshipExplorationPointRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<AirshipExplorationPointRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AirshipExplorationPointSheet {
    type Row = AirshipExplorationPointRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            NameShort: row.columns[1].into_string().cloned()?,
            ExpReward: row.columns[13].into_u32().copied()?,
            CeruleumTankReq: row.columns[6].into_u16().copied()?,
            SurveyDurationmin: row.columns[7].into_u16().copied()?,
            SurveyDistance: row.columns[8].into_u16().copied()?,
            X: row.columns[3].into_i16().copied()?,
            Y: row.columns[4].into_i16().copied()?,
            RankReq: row.columns[5].into_u8().copied()?,
            Unknown0: row.columns[9].into_u8().copied()?,
            Unknown1: row.columns[11].into_u8().copied()?,
            SurveillanceReq: row.columns[10].into_u8().copied()?,
            Unknown2: row.columns[12].into_u8().copied()?,
            Passengers: row.columns[2].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AirshipExplorationPointSheet {
    type Item = (u32, Vec<(u16, AirshipExplorationPointRow)>);
    type IntoIter = StructuredSheetIterator<'a, AirshipExplorationPointSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AirshipExplorationPointSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AirshipExplorationPointSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AirshipExplorationPointRow {
    pub Name: SeString,
    pub NameShort: SeString,
    pub ExpReward: u32,
    pub CeruleumTankReq: u16,
    pub SurveyDurationmin: u16,
    pub SurveyDistance: u16,
    pub X: i16,
    pub Y: i16,
    pub RankReq: u8,
    pub Unknown0: u8,
    pub Unknown1: u8,
    pub SurveillanceReq: u8,
    pub Unknown2: u8,
    pub Passengers: bool,
}
