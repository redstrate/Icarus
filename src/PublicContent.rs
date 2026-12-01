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
pub struct PublicContentSheet {
    sheet: Sheet,
}
impl PublicContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 18usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::String,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PublicContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PublicContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PublicContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PublicContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PublicContentSheet {
    type Row = PublicContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[3].into_string().cloned()?,
            MapIcon: row.columns[2].into_u32().copied()?,
            TextDataStart: row.columns[4].into_u32().copied()?,
            TextDataEnd: row.columns[5].into_u32().copied()?,
            StartCutscene: row.columns[6].into_u32().copied()?,
            LGBEventRange: row.columns[7].into_u32().copied()?,
            LGBPopRange: row.columns[8].into_u32().copied()?,
            EndCutscene: row.columns[16].into_u32().copied()?,
            TimeLimit: row.columns[1].into_u16().copied()?,
            ContentFinderCondition: row.columns[9].into_u16().copied()?,
            AdditionalData: row.columns[10].into_u16().copied()?,
            Unknown0: row.columns[12].into_u16().copied()?,
            Unknown1: row.columns[13].into_u16().copied()?,
            Unknown2: row.columns[14].into_u16().copied()?,
            Unknown3: row.columns[15].into_u16().copied()?,
            Unknown5: row.columns[17].into_u16().copied()?,
            Type: row.columns[0].into_u8().copied()?,
            Unknown4: row.columns[11].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PublicContentSheet {
    type Item = (u32, Vec<(u16, PublicContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, PublicContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PublicContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for PublicContentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PublicContentRow {
    pub Name: SeString,
    pub MapIcon: u32,
    pub TextDataStart: u32,
    pub TextDataEnd: u32,
    pub StartCutscene: u32,
    pub LGBEventRange: u32,
    pub LGBPopRange: u32,
    pub EndCutscene: u32,
    pub TimeLimit: u16,
    pub ContentFinderCondition: u16,
    pub AdditionalData: u16,
    pub Unknown0: u16,
    pub Unknown1: u16,
    pub Unknown2: u16,
    pub Unknown3: u16,
    pub Unknown5: u16,
    pub Type: u8,
    pub Unknown4: u8,
}
