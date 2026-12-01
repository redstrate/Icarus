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
pub struct AttributiveSheet {
    sheet: Sheet,
}
impl AttributiveSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 1u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 41usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::String,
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
        let exh = resolver.read_excel_sheet_header("Attributive")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Attributive", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AttributiveRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AttributiveRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AttributiveSheet {
    type Row = AttributiveRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            JapaneseDemonstrative: row.columns[0].into_string().cloned()?,
            JapaneseDemonstrativePlural: row.columns[1].into_string().cloned()?,
            EnglishConsonantSingular: row.columns[2].into_string().cloned()?,
            EnglishConsonantGeneric: row.columns[3].into_string().cloned()?,
            EnglishConsonantPlural: row.columns[4].into_string().cloned()?,
            EnglishVowelSingular: row.columns[5].into_string().cloned()?,
            EnglishVowelGeneric: row.columns[6].into_string().cloned()?,
            EnglishVowelPlural: row.columns[7].into_string().cloned()?,
            GermanNominativeMasculine: row.columns[8].into_string().cloned()?,
            GermanNominativeFeminine: row.columns[9].into_string().cloned()?,
            GermanNominativeNeutral: row.columns[10].into_string().cloned()?,
            GermanNominativePlural: row.columns[11].into_string().cloned()?,
            GermanGenitiveMasculine: row.columns[12].into_string().cloned()?,
            GermanGenitiveFeminine: row.columns[13].into_string().cloned()?,
            GermanGenitiveNeutral: row.columns[14].into_string().cloned()?,
            GermanGenitivePlural: row.columns[15].into_string().cloned()?,
            GermanDativeMasculine: row.columns[16].into_string().cloned()?,
            GermanDativeFeminine: row.columns[17].into_string().cloned()?,
            GermanDativeNeutral: row.columns[18].into_string().cloned()?,
            GermanDativePlural: row.columns[19].into_string().cloned()?,
            GermanAccusativeMasculine: row.columns[20].into_string().cloned()?,
            GermanAccusativeFeminine: row.columns[21].into_string().cloned()?,
            GermanAccusativeNeutral: row.columns[22].into_string().cloned()?,
            GermanAccusativePlural: row.columns[23].into_string().cloned()?,
            FrenchMasculineConsonantBase: row.columns[24].into_string().cloned()?,
            FrenchMasculineConsonantSingular: row.columns[25].into_string().cloned()?,
            FrenchMasculineConsonantPlural: row.columns[26].into_string().cloned()?,
            FrenchMasculineConsonantMass: row.columns[27].into_string().cloned()?,
            FrenchMasculineVowelBase: row.columns[28].into_string().cloned()?,
            FrenchMasculineVowelSingular: row.columns[29].into_string().cloned()?,
            FrenchMasculineVowelPlural: row.columns[30].into_string().cloned()?,
            FrenchMasculineVowelMass: row.columns[31].into_string().cloned()?,
            FrenchFeminineConsonantBase: row.columns[32].into_string().cloned()?,
            FrenchFeminineConsonantSingular: row.columns[33].into_string().cloned()?,
            FrenchFeminineConsonantPlural: row.columns[34].into_string().cloned()?,
            FrenchFeminineConsonantMass: row.columns[35].into_string().cloned()?,
            FrenchFeminineVowelBase: row.columns[36].into_string().cloned()?,
            FrenchFeminineVowelSingular: row.columns[37].into_string().cloned()?,
            FrenchFeminineVowelPlural: row.columns[38].into_string().cloned()?,
            FrenchFeminineVowelMass: row.columns[39].into_string().cloned()?,
            Unknown40: row.columns[40].into_string().cloned()?,
        })
    }
}
impl<'a> IntoIterator for &'a AttributiveSheet {
    type Item = (u32, Vec<(u16, AttributiveRow)>);
    type IntoIter = StructuredSheetIterator<'a, AttributiveSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AttributiveSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AttributiveRow {
    pub JapaneseDemonstrative: SeString,
    pub JapaneseDemonstrativePlural: SeString,
    pub EnglishConsonantSingular: SeString,
    pub EnglishConsonantGeneric: SeString,
    pub EnglishConsonantPlural: SeString,
    pub EnglishVowelSingular: SeString,
    pub EnglishVowelGeneric: SeString,
    pub EnglishVowelPlural: SeString,
    pub GermanNominativeMasculine: SeString,
    pub GermanNominativeFeminine: SeString,
    pub GermanNominativeNeutral: SeString,
    pub GermanNominativePlural: SeString,
    pub GermanGenitiveMasculine: SeString,
    pub GermanGenitiveFeminine: SeString,
    pub GermanGenitiveNeutral: SeString,
    pub GermanGenitivePlural: SeString,
    pub GermanDativeMasculine: SeString,
    pub GermanDativeFeminine: SeString,
    pub GermanDativeNeutral: SeString,
    pub GermanDativePlural: SeString,
    pub GermanAccusativeMasculine: SeString,
    pub GermanAccusativeFeminine: SeString,
    pub GermanAccusativeNeutral: SeString,
    pub GermanAccusativePlural: SeString,
    pub FrenchMasculineConsonantBase: SeString,
    pub FrenchMasculineConsonantSingular: SeString,
    pub FrenchMasculineConsonantPlural: SeString,
    pub FrenchMasculineConsonantMass: SeString,
    pub FrenchMasculineVowelBase: SeString,
    pub FrenchMasculineVowelSingular: SeString,
    pub FrenchMasculineVowelPlural: SeString,
    pub FrenchMasculineVowelMass: SeString,
    pub FrenchFeminineConsonantBase: SeString,
    pub FrenchFeminineConsonantSingular: SeString,
    pub FrenchFeminineConsonantPlural: SeString,
    pub FrenchFeminineConsonantMass: SeString,
    pub FrenchFeminineVowelBase: SeString,
    pub FrenchFeminineVowelSingular: SeString,
    pub FrenchFeminineVowelPlural: SeString,
    pub FrenchFeminineVowelMass: SeString,
    pub Unknown40: SeString,
}
