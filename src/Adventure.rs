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
pub struct AdventureSheet {
    sheet: Sheet,
}
impl AdventureSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 2162688u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::PackedBool0,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Adventure")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Adventure", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AdventureRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AdventureRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AdventureSheet {
    type Row = AdventureRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[13].into_string().cloned()?,
            Impression: row.columns[14].into_string().cloned()?,
            Description: row.columns[15].into_string().cloned()?,
            Level: row.columns[0].into_i32().copied()?,
            MinLevel: row.columns[1].into_i32().copied()?,
            PlaceName: row.columns[8].into_i32().copied()?,
            IconList: row.columns[9].into_i32().copied()?,
            IconDiscovered: row.columns[10].into_i32().copied()?,
            IconUndiscovered: row.columns[11].into_i32().copied()?,
            Emote: row.columns[3].into_u16().copied()?,
            MinTime: row.columns[6].into_u16().copied()?,
            MaxTime: row.columns[7].into_u16().copied()?,
            MaxLevel: row.columns[2].into_u8().copied()?,
            WeatherCategory: row.columns[4].into_u8().copied()?,
            Weather: row.columns[5].into_u8().copied()?,
            IsInitial: row.columns[12].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AdventureSheet {
    type Item = (u32, Vec<(u16, AdventureRow)>);
    type IntoIter = StructuredSheetIterator<'a, AdventureSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AdventureSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AdventureSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AdventureRow {
    pub Name: SeString,
    pub Impression: SeString,
    pub Description: SeString,
    pub Level: i32,
    pub MinLevel: i32,
    pub PlaceName: i32,
    pub IconList: i32,
    pub IconDiscovered: i32,
    pub IconUndiscovered: i32,
    pub Emote: u16,
    pub MinTime: u16,
    pub MaxTime: u16,
    pub MaxLevel: u8,
    pub WeatherCategory: u8,
    pub Weather: u8,
    pub IsInitial: bool,
}
