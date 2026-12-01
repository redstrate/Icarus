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
pub struct OrnamentSheet {
    sheet: Sheet,
}
impl OrnamentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 16usize] = [
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::Int16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::String,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Ornament")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Ornament", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<OrnamentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<OrnamentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for OrnamentSheet {
    type Row = OrnamentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row.columns[8].into_string().cloned()?,
            Plural: row.columns[10].into_string().cloned()?,
            Adjective: row.columns[9].into_i8().copied()?,
            PossessivePronoun: row.columns[11].into_i8().copied()?,
            StartsWithVowel: row.columns[12].into_i8().copied()?,
            Countability: row.columns[13].into_i8().copied()?,
            Pronoun: row.columns[14].into_i8().copied()?,
            Article: row.columns[15].into_i8().copied()?,
            Model: row.columns[0].into_u16().copied()?,
            Action: row.columns[4].into_u16().copied()?,
            Icon: row.columns[6].into_u16().copied()?,
            Transient: row.columns[7].into_u16().copied()?,
            Order: row.columns[5].into_i16().copied()?,
            CustomizeGroup: row.columns[1].into_u8().copied()?,
            Unknown3: row.columns[2].into_u8().copied()?,
            Unknown4: row.columns[3].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a OrnamentSheet {
    type Item = (u32, Vec<(u16, OrnamentRow)>);
    type IntoIter = StructuredSheetIterator<'a, OrnamentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, OrnamentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for OrnamentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Singular.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct OrnamentRow {
    pub Singular: SeString,
    pub Plural: SeString,
    pub Adjective: i8,
    pub PossessivePronoun: i8,
    pub StartsWithVowel: i8,
    pub Countability: i8,
    pub Pronoun: i8,
    pub Article: i8,
    pub Model: u16,
    pub Action: u16,
    pub Icon: u16,
    pub Transient: u16,
    pub Order: i16,
    pub CustomizeGroup: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
}
