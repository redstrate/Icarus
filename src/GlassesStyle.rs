//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Debug, Clone)]
pub struct GlassesStyleSheet {
    sheet: Sheet,
}
impl GlassesStyleSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("GlassesStyle")?;
        let sheet = resolver.read_excel_sheet(&exh, "GlassesStyle", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<GlassesStyleRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<GlassesStyleRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for GlassesStyleSheet {
    type Row = GlassesStyleRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Singular: row
                .columns[15]
                .into_string()
                .cloned()
                .expect("Expected column 15 to be a string!"),
            Plural: row
                .columns[17]
                .into_string()
                .cloned()
                .expect("Expected column 17 to be a string!"),
            Name: row
                .columns[23]
                .into_string()
                .cloned()
                .expect("Expected column 23 to be a string!"),
            Adjective: row
                .columns[16]
                .into_i8()
                .copied()
                .expect("Expected column 16 to be a int8!"),
            PossessivePronoun: row
                .columns[18]
                .into_i8()
                .copied()
                .expect("Expected column 18 to be a int8!"),
            StartsWithVowel: row
                .columns[19]
                .into_i8()
                .copied()
                .expect("Expected column 19 to be a int8!"),
            Countability: row
                .columns[20]
                .into_i8()
                .copied()
                .expect("Expected column 20 to be a int8!"),
            Pronoun: row
                .columns[21]
                .into_i8()
                .copied()
                .expect("Expected column 21 to be a int8!"),
            Article: row
                .columns[22]
                .into_i8()
                .copied()
                .expect("Expected column 22 to be a int8!"),
            Icon: row
                .columns[1]
                .into_i32()
                .copied()
                .expect("Expected column 1 to be a int32!"),
            Order: row
                .columns[2]
                .into_u16()
                .copied()
                .expect("Expected column 2 to be a uint16!"),
            Glasses: [
                row
                    .columns[3]
                    .into_u16()
                    .copied()
                    .expect("Expected column 3 to be a uint16!"),
                row
                    .columns[4]
                    .into_u16()
                    .copied()
                    .expect("Expected column 4 to be a uint16!"),
                row
                    .columns[5]
                    .into_u16()
                    .copied()
                    .expect("Expected column 5 to be a uint16!"),
                row
                    .columns[6]
                    .into_u16()
                    .copied()
                    .expect("Expected column 6 to be a uint16!"),
                row
                    .columns[7]
                    .into_u16()
                    .copied()
                    .expect("Expected column 7 to be a uint16!"),
                row
                    .columns[8]
                    .into_u16()
                    .copied()
                    .expect("Expected column 8 to be a uint16!"),
                row
                    .columns[9]
                    .into_u16()
                    .copied()
                    .expect("Expected column 9 to be a uint16!"),
                row
                    .columns[10]
                    .into_u16()
                    .copied()
                    .expect("Expected column 10 to be a uint16!"),
                row
                    .columns[11]
                    .into_u16()
                    .copied()
                    .expect("Expected column 11 to be a uint16!"),
                row
                    .columns[12]
                    .into_u16()
                    .copied()
                    .expect("Expected column 12 to be a uint16!"),
                row
                    .columns[13]
                    .into_u16()
                    .copied()
                    .expect("Expected column 13 to be a uint16!"),
                row
                    .columns[14]
                    .into_u16()
                    .copied()
                    .expect("Expected column 14 to be a uint16!"),
            ],
            GlassesSlot: row
                .columns[0]
                .into_i16()
                .copied()
                .expect("Expected column 0 to be a int16!"),
        })
    }
}
impl<'a> IntoIterator for &'a GlassesStyleSheet {
    type Item = (u32, Vec<(u16, GlassesStyleRow)>);
    type IntoIter = StructuredSheetIterator<'a, GlassesStyleSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, GlassesStyleSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct GlassesStyleRow {
    ///""
    pub Singular: SeString,
    ///""
    pub Plural: SeString,
    ///""
    pub Name: SeString,
    ///""
    pub Adjective: i8,
    ///""
    pub PossessivePronoun: i8,
    ///""
    pub StartsWithVowel: i8,
    ///""
    pub Countability: i8,
    ///""
    pub Pronoun: i8,
    ///""
    pub Article: i8,
    ///""
    pub Icon: i32,
    ///""
    pub Order: u16,
    ///""
    pub Glasses: [u16; 12],
    ///""
    pub GlassesSlot: i16,
}
