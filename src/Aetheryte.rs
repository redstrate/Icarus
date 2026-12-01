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
pub struct AetheryteSheet {
    sheet: Sheet,
}
impl AetheryteSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 25usize] = [
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::PackedBool1,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::Int16,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Aetheryte")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Aetheryte", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AetheryteRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AetheryteRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AetheryteSheet {
    type Row = AetheryteRow;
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
            Unknown1: row.columns[17].into_string().cloned()?,
            Level: [
                row.columns[11].into_u32().copied()?,
                row.columns[12].into_u32().copied()?,
                row.columns[13].into_u32().copied()?,
                row.columns[14].into_u32().copied()?,
            ],
            RequiredQuest: row.columns[20].into_u32().copied()?,
            PlaceName: row.columns[8].into_u16().copied()?,
            AethernetName: row.columns[9].into_u16().copied()?,
            Territory: row.columns[10].into_u16().copied()?,
            Map: row.columns[21].into_u16().copied()?,
            AetherstreamX: row.columns[22].into_i16().copied()?,
            AetherstreamY: row.columns[23].into_i16().copied()?,
            Unknown2: row.columns[16].into_u8().copied()?,
            AethernetGroup: row.columns[18].into_u8().copied()?,
            Order: row.columns[24].into_u8().copied()?,
            IsAetheryte: row.columns[15].into_bool().copied()?,
            Invisible: row.columns[19].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AetheryteSheet {
    type Item = (u32, Vec<(u16, AetheryteRow)>);
    type IntoIter = StructuredSheetIterator<'a, AetheryteSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AetheryteSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AetheryteSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.PlaceName.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AetheryteRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub Unknown1: SeString,
    pub Level: [u32; 4],
    pub RequiredQuest: u32,
    pub PlaceName: u16,
    pub AethernetName: u16,
    pub Territory: u16,
    pub Map: u16,
    pub AetherstreamX: i16,
    pub AetherstreamY: i16,
    pub Unknown2: u8,
    pub AethernetGroup: u8,
    pub Order: u8,
    pub IsAetheryte: bool,
    pub Invisible: bool,
}
