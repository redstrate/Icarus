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
pub struct SkyIsland2MissionSheet {
    sheet: Sheet,
}
impl SkyIsland2MissionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 26usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::String,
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
        let exh = resolver.read_excel_sheet_header("SkyIsland2Mission")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SkyIsland2Mission", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SkyIsland2MissionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SkyIsland2MissionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SkyIsland2MissionSheet {
    type Row = SkyIsland2MissionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[21].into_string().cloned()?,
            Unknown1: row.columns[22].into_string().cloned()?,
            Unknown2: row.columns[23].into_string().cloned()?,
            Unknown3: row.columns[24].into_string().cloned()?,
            Unknown4: row.columns[25].into_string().cloned()?,
            Item1: row.columns[0].into_u32().copied()?,
            Item2: row.columns[1].into_u32().copied()?,
            PopRange0: row.columns[5].into_u32().copied()?,
            PopRange1: row.columns[10].into_u32().copied()?,
            PopRange2: row.columns[15].into_u32().copied()?,
            Unknown5: row.columns[7].into_u32().copied()?,
            Unknown6: row.columns[12].into_u32().copied()?,
            Unknown7: row.columns[17].into_u32().copied()?,
            Unknown8: row.columns[19].into_u32().copied()?,
            Image: row.columns[20].into_u32().copied()?,
            PlaceName: row.columns[2].into_u16().copied()?,
            Unknown9: row.columns[3].into_u16().copied()?,
            Objective1: row.columns[4].into_u16().copied()?,
            Objective2: row.columns[9].into_u16().copied()?,
            Objective3: row.columns[14].into_u16().copied()?,
            RequiredAmount1: row.columns[6].into_u8().copied()?,
            RequiredAmount2: row.columns[11].into_u8().copied()?,
            Unknown10: row.columns[16].into_u8().copied()?,
            Unknown11: row.columns[8].into_u8().copied()?,
            Unknown12: row.columns[13].into_u8().copied()?,
            Unknown13: row.columns[18].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SkyIsland2MissionSheet {
    type Item = (u32, Vec<(u16, SkyIsland2MissionRow)>);
    type IntoIter = StructuredSheetIterator<'a, SkyIsland2MissionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SkyIsland2MissionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for SkyIsland2MissionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Item1.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SkyIsland2MissionRow {
    pub Unknown0: SeString,
    pub Unknown1: SeString,
    pub Unknown2: SeString,
    pub Unknown3: SeString,
    pub Unknown4: SeString,
    pub Item1: u32,
    pub Item2: u32,
    pub PopRange0: u32,
    pub PopRange1: u32,
    pub PopRange2: u32,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u32,
    pub Unknown8: u32,
    pub Image: u32,
    pub PlaceName: u16,
    pub Unknown9: u16,
    pub Objective1: u16,
    pub Objective2: u16,
    pub Objective3: u16,
    pub RequiredAmount1: u8,
    pub RequiredAmount2: u8,
    pub Unknown10: u8,
    pub Unknown11: u8,
    pub Unknown12: u8,
    pub Unknown13: u8,
}
