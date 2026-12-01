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
pub struct SkyIsland2MissionDetailSheet {
    sheet: Sheet,
}
impl SkyIsland2MissionDetailSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SkyIsland2MissionDetail")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver
            .read_excel_sheet(&exh, "SkyIsland2MissionDetail", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SkyIsland2MissionDetailRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(
        &self,
        row_id: u32,
        subrow_id: u16,
    ) -> Option<SkyIsland2MissionDetailRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SkyIsland2MissionDetailSheet {
    type Row = SkyIsland2MissionDetailRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Objective: row.columns[7].into_string().cloned()?,
            Unknown0: row.columns[8].into_string().cloned()?,
            Unknown1: row.columns[9].into_string().cloned()?,
            Unknown2: row.columns[10].into_string().cloned()?,
            EObj: row.columns[4].into_u32().copied()?,
            Unknown3: row.columns[5].into_u32().copied()?,
            Unknown4: row.columns[6].into_u32().copied()?,
            Type: row.columns[0].into_u8().copied()?,
            Unknown5: row.columns[1].into_u8().copied()?,
            Range: row.columns[2].into_u8().copied()?,
            Unknown6: row.columns[3].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SkyIsland2MissionDetailSheet {
    type Item = (u32, Vec<(u16, SkyIsland2MissionDetailRow)>);
    type IntoIter = StructuredSheetIterator<'a, SkyIsland2MissionDetailSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SkyIsland2MissionDetailSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SkyIsland2MissionDetailSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Objective.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SkyIsland2MissionDetailRow {
    pub Objective: SeString,
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: SeString,
    pub EObj: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Type: u8,
    pub Unknown5: u8,
    pub Range: u8,
    pub Unknown6: i8,
}
