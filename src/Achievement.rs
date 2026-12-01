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
pub struct AchievementSheet {
    sheet: Sheet,
}
impl AchievementSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 26usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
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
        ColumnDataType::UInt16,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("Achievement")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "Achievement", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<AchievementRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<AchievementRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for AchievementSheet {
    type Row = AchievementRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[1].into_string().cloned()?,
            Description: row.columns[2].into_string().cloned()?,
            Item: row.columns[7].into_u32().copied()?,
            Icon: row.columns[11].into_u32().copied()?,
            Key: row.columns[14].into_i32().copied()?,
            Data: [
                row.columns[15].into_i32().copied()?,
                row.columns[16].into_i32().copied()?,
                row.columns[17].into_i32().copied()?,
                row.columns[18].into_i32().copied()?,
                row.columns[19].into_i32().copied()?,
                row.columns[20].into_i32().copied()?,
                row.columns[21].into_i32().copied()?,
                row.columns[22].into_i32().copied()?,
            ],
            Title: row.columns[6].into_u16().copied()?,
            Order: row.columns[23].into_u16().copied()?,
            AchievementCategory: row.columns[0].into_u8().copied()?,
            AchievementTarget: row.columns[3].into_u8().copied()?,
            Unknown0: row.columns[4].into_u8().copied()?,
            Points: row.columns[5].into_u8().copied()?,
            Unknown1: row.columns[8].into_u8().copied()?,
            Unknown2: row.columns[9].into_u8().copied()?,
            Unknown3: row.columns[10].into_u8().copied()?,
            Unknown4: row.columns[12].into_u8().copied()?,
            Type: row.columns[13].into_u8().copied()?,
            Unknown5: row.columns[24].into_u8().copied()?,
            AchievementHideCondition: row.columns[25].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a AchievementSheet {
    type Item = (u32, Vec<(u16, AchievementRow)>);
    type IntoIter = StructuredSheetIterator<'a, AchievementSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, AchievementSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for AchievementSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct AchievementRow {
    pub Name: SeString,
    pub Description: SeString,
    pub Item: u32,
    pub Icon: u32,
    pub Key: i32,
    pub Data: [i32; 8],
    pub Title: u16,
    pub Order: u16,
    pub AchievementCategory: u8,
    pub AchievementTarget: u8,
    pub Unknown0: u8,
    pub Points: u8,
    pub Unknown1: u8,
    pub Unknown2: u8,
    pub Unknown3: u8,
    pub Unknown4: u8,
    pub Type: u8,
    pub Unknown5: u8,
    pub AchievementHideCondition: u8,
}
