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
pub struct CSBonusContentSheet {
    sheet: Sheet,
}
impl CSBonusContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 14usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
        ColumnDataType::Int32,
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
        let exh = resolver.read_excel_sheet_header("CSBonusContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "CSBonusContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<CSBonusContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<CSBonusContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for CSBonusContentSheet {
    type Row = CSBonusContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Score1: row.columns[4].into_i32().copied()?,
            Score2: row.columns[5].into_i32().copied()?,
            Score3: row.columns[6].into_i32().copied()?,
            Score4: row.columns[7].into_i32().copied()?,
            Score5: row.columns[8].into_i32().copied()?,
            Content0: row.columns[1].into_u16().copied()?,
            Content1: row.columns[2].into_u16().copied()?,
            Score0: row.columns[3].into_u16().copied()?,
            ContentType: row.columns[0].into_u8().copied()?,
            RewardCount0: row.columns[9].into_u8().copied()?,
            RewardCount1: row.columns[10].into_u8().copied()?,
            RewardCount2: row.columns[11].into_u8().copied()?,
            RewardCount3: row.columns[12].into_u8().copied()?,
            RewardCount4: row.columns[13].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a CSBonusContentSheet {
    type Item = (u32, Vec<(u16, CSBonusContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, CSBonusContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, CSBonusContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for CSBonusContentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Content0.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CSBonusContentRow {
    pub Score1: i32,
    pub Score2: i32,
    pub Score3: i32,
    pub Score4: i32,
    pub Score5: i32,
    pub Content0: u16,
    pub Content1: u16,
    pub Score0: u16,
    pub ContentType: u8,
    pub RewardCount0: u8,
    pub RewardCount1: u8,
    pub RewardCount2: u8,
    pub RewardCount3: u8,
    pub RewardCount4: u8,
}
