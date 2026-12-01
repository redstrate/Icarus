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
pub struct CharaCardDecorationSheet {
    sheet: Sheet,
}
impl CharaCardDecorationSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 11usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::Int32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::String,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("CharaCardDecoration")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CharaCardDecoration", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CharaCardDecorationRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CharaCardDecorationRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CharaCardDecorationSheet {
    type Row = CharaCardDecorationRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[10].into_string().cloned()?,
            Image: row.columns[2].into_i32().copied()?,
            UnlockCondition: row.columns[4].into_u16().copied()?,
            Unknown_70_1: row.columns[5].into_u16().copied()?,
            Unknown_70_2: row.columns[6].into_u16().copied()?,
            Unknown3: row.columns[7].into_u16().copied()?,
            SortKey: row.columns[9].into_u16().copied()?,
            Component: row.columns[0].into_u8().copied()?,
            Subtype: row.columns[1].into_u8().copied()?,
            Unknown1: row.columns[3].into_u8().copied()?,
            Category: row.columns[8].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CharaCardDecorationSheet {
    type Item = (u32, Vec<(u16, CharaCardDecorationRow)>);
    type IntoIter = StructuredSheetIterator<'a, CharaCardDecorationSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CharaCardDecorationSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CharaCardDecorationSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CharaCardDecorationRow {
    pub Name: SeString,
    pub Image: i32,
    pub UnlockCondition: u16,
    pub Unknown_70_1: u16,
    pub Unknown_70_2: u16,
    pub Unknown3: u16,
    pub SortKey: u16,
    ///"1 = Backing, 2 = Pattern Overlay, 3 = Portrait Frame, 4 = Plate Frame, 5 = Accent"
    pub Component: u8,
    pub Subtype: u8,
    pub Unknown1: u8,
    pub Category: u8,
}
