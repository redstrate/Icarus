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
pub struct BNpcCustomizeSheet {
    sheet: Sheet,
}
impl BNpcCustomizeSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 26usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("BNpcCustomize")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "BNpcCustomize", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<BNpcCustomizeRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<BNpcCustomizeRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for BNpcCustomizeSheet {
    type Row = BNpcCustomizeRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Race: row.columns[0].into_u8().copied()?,
            Gender: row.columns[1].into_u8().copied()?,
            BodyType: row.columns[2].into_u8().copied()?,
            Height: row.columns[3].into_u8().copied()?,
            Tribe: row.columns[4].into_u8().copied()?,
            Face: row.columns[5].into_u8().copied()?,
            HairStyle: row.columns[6].into_u8().copied()?,
            HairHighlight: row.columns[7].into_u8().copied()?,
            SkinColor: row.columns[8].into_u8().copied()?,
            EyeHeterochromia: row.columns[9].into_u8().copied()?,
            HairColor: row.columns[10].into_u8().copied()?,
            HairHighlightColor: row.columns[11].into_u8().copied()?,
            FacialFeature: row.columns[12].into_u8().copied()?,
            FacialFeatureColor: row.columns[13].into_u8().copied()?,
            Eyebrows: row.columns[14].into_u8().copied()?,
            EyeColor: row.columns[15].into_u8().copied()?,
            EyeShape: row.columns[16].into_u8().copied()?,
            Nose: row.columns[17].into_u8().copied()?,
            Jaw: row.columns[18].into_u8().copied()?,
            Mouth: row.columns[19].into_u8().copied()?,
            LipColor: row.columns[20].into_u8().copied()?,
            BustOrTone1: row.columns[21].into_u8().copied()?,
            ExtraFeature1: row.columns[22].into_u8().copied()?,
            ExtraFeature2OrBust: row.columns[23].into_u8().copied()?,
            FacePaint: row.columns[24].into_u8().copied()?,
            FacePaintColor: row.columns[25].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a BNpcCustomizeSheet {
    type Item = (u32, Vec<(u16, BNpcCustomizeRow)>);
    type IntoIter = StructuredSheetIterator<'a, BNpcCustomizeSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, BNpcCustomizeSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BNpcCustomizeRow {
    pub Race: u8,
    pub Gender: u8,
    pub BodyType: u8,
    pub Height: u8,
    pub Tribe: u8,
    pub Face: u8,
    pub HairStyle: u8,
    pub HairHighlight: u8,
    pub SkinColor: u8,
    pub EyeHeterochromia: u8,
    pub HairColor: u8,
    pub HairHighlightColor: u8,
    pub FacialFeature: u8,
    pub FacialFeatureColor: u8,
    pub Eyebrows: u8,
    pub EyeColor: u8,
    pub EyeShape: u8,
    pub Nose: u8,
    pub Jaw: u8,
    pub Mouth: u8,
    pub LipColor: u8,
    pub BustOrTone1: u8,
    pub ExtraFeature1: u8,
    pub ExtraFeature2OrBust: u8,
    pub FacePaint: u8,
    pub FacePaintColor: u8,
}
