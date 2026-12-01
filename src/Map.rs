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
pub struct MapSheet {
    sheet: Sheet,
}
impl MapSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 21usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Map")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Map", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<MapRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<MapRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for MapSheet {
    type Row = MapRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Id: row.columns[6].into_string().cloned()?,
            DiscoveryFlag: row.columns[15].into_u32().copied()?,
            MapMarkerRange: row.columns[5].into_u16().copied()?,
            SizeFactor: row.columns[7].into_u16().copied()?,
            PlaceNameRegion: row.columns[10].into_u16().copied()?,
            PlaceName: row.columns[11].into_u16().copied()?,
            PlaceNameSub: row.columns[12].into_u16().copied()?,
            TerritoryType: row.columns[16].into_u16().copied()?,
            OffsetX: row.columns[8].into_i16().copied()?,
            OffsetY: row.columns[9].into_i16().copied()?,
            DiscoveryIndex: row.columns[14].into_i16().copied()?,
            MapCondition: row.columns[0].into_u8().copied()?,
            PriorityCategoryUI: row.columns[1].into_u8().copied()?,
            PriorityUI: row.columns[2].into_u8().copied()?,
            MapType: row.columns[4].into_u8().copied()?,
            Unknown2: row.columns[13].into_u8().copied()?,
            MapReplace: row.columns[20].into_u8().copied()?,
            MapIndex: row.columns[3].into_i8().copied()?,
            DiscoveryArrayByte: row.columns[17].into_bool().copied()?,
            IsEvent: row.columns[18].into_bool().copied()?,
            Unknown1: row.columns[19].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a MapSheet {
    type Item = (u32, Vec<(u16, MapRow)>);
    type IntoIter = StructuredSheetIterator<'a, MapSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, MapSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for MapSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.PlaceName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MapRow {
    pub Id: SeString,
    pub DiscoveryFlag: u32,
    pub MapMarkerRange: u16,
    pub SizeFactor: u16,
    pub PlaceNameRegion: u16,
    pub PlaceName: u16,
    pub PlaceNameSub: u16,
    pub TerritoryType: u16,
    pub OffsetX: i16,
    pub OffsetY: i16,
    pub DiscoveryIndex: i16,
    pub MapCondition: u8,
    pub PriorityCategoryUI: u8,
    pub PriorityUI: u8,
    pub MapType: u8,
    pub Unknown2: u8,
    pub MapReplace: u8,
    pub MapIndex: i8,
    pub DiscoveryArrayByte: bool,
    pub IsEvent: bool,
    pub Unknown1: bool,
}
