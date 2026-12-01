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
pub struct HousingPresetSheet {
    sheet: Sheet,
}
impl HousingPresetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 262144u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 24usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("HousingPreset")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "HousingPreset", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<HousingPresetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<HousingPresetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for HousingPresetSheet {
    type Row = HousingPresetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[0].into_string().cloned()?,
            Plural: row.columns[2].into_string().cloned()?,
            Adjective: row.columns[1].into_i8().copied()?,
            PossessivePronoun: row.columns[3].into_i8().copied()?,
            StartsWithVowel: row.columns[4].into_i8().copied()?,
            Countability: row.columns[5].into_i8().copied()?,
            Pronoun: row.columns[6].into_i8().copied()?,
            Article: row.columns[7].into_i8().copied()?,
            ExteriorRoof: row.columns[10].into_i32().copied()?,
            ExteriorWall: row.columns[11].into_i32().copied()?,
            ExteriorWindow: row.columns[12].into_i32().copied()?,
            ExteriorDoor: row.columns[13].into_i32().copied()?,
            InteriorWall: row.columns[14].into_i32().copied()?,
            InteriorFlooring: row.columns[15].into_i32().copied()?,
            InteriorLighting: row.columns[16].into_i32().copied()?,
            OtherFloorWall: row.columns[17].into_i32().copied()?,
            OtherFloorFlooring: row.columns[18].into_i32().copied()?,
            OtherFloorLighting: row.columns[19].into_i32().copied()?,
            BasementWall: row.columns[20].into_i32().copied()?,
            BasementFlooring: row.columns[21].into_i32().copied()?,
            BasementLighting: row.columns[22].into_i32().copied()?,
            MansionLighting: row.columns[23].into_i32().copied()?,
            PlaceName: row.columns[8].into_u16().copied()?,
            HousingSize: row.columns[9].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a HousingPresetSheet {
    type Item = (u32, Vec<(u16, HousingPresetRow)>);
    type IntoIter = StructuredSheetIterator<'a, HousingPresetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, HousingPresetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct HousingPresetRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub ExteriorRoof: i32,
    pub ExteriorWall: i32,
    pub ExteriorWindow: i32,
    pub ExteriorDoor: i32,
    pub InteriorWall: i32,
    pub InteriorFlooring: i32,
    pub InteriorLighting: i32,
    pub OtherFloorWall: i32,
    pub OtherFloorFlooring: i32,
    pub OtherFloorLighting: i32,
    pub BasementWall: i32,
    pub BasementFlooring: i32,
    pub BasementLighting: i32,
    pub MansionLighting: i32,
    pub PlaceName: u16,
    pub HousingSize: u8,
}
