//! This file is auto-generated, do not edit it manually! This is generated based on the schema from https://github.com/xivdev/EXDSchema.
#![allow(warnings)]
use crate::{StructuredSheet, StructuredSheetIterator, DisplayableSheet};
use physis::{
    Error, resource::{Resource, ResourceResolver},
    exd::EXD, exh::{EXH, ExcelColumnDefinition, ColumnDataType},
    excel::{Sheet, Field, Row},
    Language, sestring::SeString,
};
#[derive(Clone, Debug, PartialEq)]
pub struct EffectsElement {
    pub Param1: u32,
    pub Param2: u32,
    pub Type: u8,
}
#[derive(Debug, Clone, Default)]
pub struct QuestEffectSheet {
    sheet: Sheet,
}
impl QuestEffectSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 15usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt8,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("QuestEffect")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "QuestEffect", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<QuestEffectRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<QuestEffectRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for QuestEffectSheet {
    type Row = QuestEffectRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Effects: [
                EffectsElement {
                    Param1: row.columns[4].into_u32().copied()?,
                    Param2: row.columns[8].into_u32().copied()?,
                    Type: row.columns[0].into_u8().copied()?,
                },
                EffectsElement {
                    Param1: row.columns[5].into_u32().copied()?,
                    Param2: row.columns[9].into_u32().copied()?,
                    Type: row.columns[1].into_u8().copied()?,
                },
                EffectsElement {
                    Param1: row.columns[6].into_u32().copied()?,
                    Param2: row.columns[10].into_u32().copied()?,
                    Type: row.columns[2].into_u8().copied()?,
                },
                EffectsElement {
                    Param1: row.columns[7].into_u32().copied()?,
                    Param2: row.columns[11].into_u32().copied()?,
                    Type: row.columns[3].into_u8().copied()?,
                },
            ],
            OutOfRangeWarningMessage: row.columns[12].into_u32().copied()?,
            OutOfRangeMessage: row.columns[13].into_u32().copied()?,
            Unknown_70: row.columns[14].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a QuestEffectSheet {
    type Item = (u32, Vec<(u16, QuestEffectRow)>);
    type IntoIter = StructuredSheetIterator<'a, QuestEffectSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, QuestEffectSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct QuestEffectRow {
    pub Effects: [EffectsElement; 4],
    pub OutOfRangeWarningMessage: u32,
    pub OutOfRangeMessage: u32,
    pub Unknown_70: bool,
}
