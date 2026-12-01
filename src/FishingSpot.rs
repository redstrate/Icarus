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
pub struct FishingSpotSheet {
    sheet: Sheet,
}
impl FishingSpotSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 25usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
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
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("FishingSpot")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "FishingSpot", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<FishingSpotRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<FishingSpotRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for FishingSpotSheet {
    type Row = FishingSpotRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            BigFishOnReach: row.columns[1].into_string().cloned()?,
            BigFishOnEnd: row.columns[2].into_string().cloned()?,
            BigFishOnRefresh: row.columns[3].into_string().cloned()?,
            Item: [
                row.columns[13].into_u32().copied()?,
                row.columns[14].into_u32().copied()?,
                row.columns[15].into_u32().copied()?,
                row.columns[16].into_u32().copied()?,
                row.columns[17].into_u32().copied()?,
                row.columns[18].into_u32().copied()?,
                row.columns[19].into_u32().copied()?,
                row.columns[20].into_u32().copied()?,
                row.columns[21].into_u32().copied()?,
                row.columns[22].into_u32().copied()?,
            ],
            TerritoryType: row.columns[6].into_u16().copied()?,
            PlaceNameMain: row.columns[7].into_u16().copied()?,
            PlaceNameSub: row.columns[8].into_u16().copied()?,
            Radius: row.columns[11].into_u16().copied()?,
            PlaceName: row.columns[23].into_u16().copied()?,
            Order: row.columns[24].into_u16().copied()?,
            X: row.columns[9].into_i16().copied()?,
            Z: row.columns[10].into_i16().copied()?,
            GatheringLevel: row.columns[0].into_u8().copied()?,
            FishingSpotCategory: row.columns[4].into_u8().copied()?,
            Unknown0: row.columns[12].into_u8().copied()?,
            Rare: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a FishingSpotSheet {
    type Item = (u32, Vec<(u16, FishingSpotRow)>);
    type IntoIter = StructuredSheetIterator<'a, FishingSpotSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, FishingSpotSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for FishingSpotSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.PlaceName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FishingSpotRow {
    pub BigFishOnReach: SeString,
    pub BigFishOnEnd: SeString,
    pub BigFishOnRefresh: SeString,
    pub Item: [u32; 10],
    pub TerritoryType: u16,
    pub PlaceNameMain: u16,
    pub PlaceNameSub: u16,
    pub Radius: u16,
    pub PlaceName: u16,
    pub Order: u16,
    pub X: i16,
    pub Z: i16,
    pub GatheringLevel: u8,
    pub FishingSpotCategory: u8,
    pub Unknown0: u8,
    pub Rare: bool,
}
