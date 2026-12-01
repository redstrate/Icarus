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
pub struct MapMarkerRegionSheet {
    sheet: Sheet,
}
impl MapMarkerRegionSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 12usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("MapMarkerRegion")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "MapMarkerRegion", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MapMarkerRegionRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MapMarkerRegionRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MapMarkerRegionSheet {
    type Row = MapMarkerRegionRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[3].into_u16().copied()?,
            Unknown1: row.columns[4].into_u16().copied()?,
            Unknown2: row.columns[7].into_u16().copied()?,
            Unknown3: row.columns[8].into_u16().copied()?,
            X: row.columns[1].into_i16().copied()?,
            Unknown4: row.columns[2].into_i16().copied()?,
            Unknown5: row.columns[5].into_i16().copied()?,
            Unknown6: row.columns[6].into_i16().copied()?,
            Unknown7: row.columns[9].into_i16().copied()?,
            Unknown8: row.columns[10].into_i16().copied()?,
            Unknown9: row.columns[0].into_u8().copied()?,
            Unknown10: row.columns[11].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MapMarkerRegionSheet {
    type Item = (u32, Vec<(u16, MapMarkerRegionRow)>);
    type IntoIter = StructuredSheetIterator<'a, MapMarkerRegionSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MapMarkerRegionSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for MapMarkerRegionSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.X.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MapMarkerRegionRow {
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Unknown3: u16,
    pub X: i16,
    pub Unknown4: i16,
    pub Unknown5: i16,
    pub Unknown6: i16,
    pub Unknown7: i16,
    pub Unknown8: i16,
    pub Unknown9: u8,
    pub Unknown10: bool,
}
