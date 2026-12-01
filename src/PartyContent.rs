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
pub struct PartyContentSheet {
    sheet: Sheet,
}
impl PartyContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 36usize] = [
        ColumnDataType::UInt8,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool0,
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
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt16,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("PartyContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "PartyContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<PartyContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<PartyContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for PartyContentSheet {
    type Row = PartyContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            LGBEventObject: [
                row.columns[5].into_u32().copied()?,
                row.columns[6].into_u32().copied()?,
                row.columns[7].into_u32().copied()?,
                row.columns[8].into_u32().copied()?,
                row.columns[9].into_u32().copied()?,
                row.columns[10].into_u32().copied()?,
                row.columns[11].into_u32().copied()?,
                row.columns[12].into_u32().copied()?,
                row.columns[13].into_u32().copied()?,
            ],
            LGBEventRange: [
                row.columns[14].into_u32().copied()?,
                row.columns[15].into_u32().copied()?,
                row.columns[16].into_u32().copied()?,
                row.columns[17].into_u32().copied()?,
                row.columns[18].into_u32().copied()?,
                row.columns[19].into_u32().copied()?,
                row.columns[20].into_u32().copied()?,
                row.columns[21].into_u32().copied()?,
                row.columns[22].into_u32().copied()?,
            ],
            LGBEventObject2: [
                row.columns[23].into_u32().copied()?,
                row.columns[24].into_u32().copied()?,
                row.columns[25].into_u32().copied()?,
                row.columns[26].into_u32().copied()?,
                row.columns[27].into_u32().copied()?,
                row.columns[28].into_u32().copied()?,
                row.columns[29].into_u32().copied()?,
                row.columns[30].into_u32().copied()?,
                row.columns[31].into_u32().copied()?,
            ],
            TextDataStart: row.columns[3].into_u32().copied()?,
            TextDataEnd: row.columns[4].into_u32().copied()?,
            Image: row.columns[34].into_u32().copied()?,
            TimeLimit: row.columns[1].into_u16().copied()?,
            Unknown0: row.columns[32].into_u16().copied()?,
            ContentFinderCondition: row.columns[33].into_u16().copied()?,
            Key: row.columns[0].into_u8().copied()?,
            Unknown1: row.columns[35].into_u8().copied()?,
            Name: row.columns[2].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a PartyContentSheet {
    type Item = (u32, Vec<(u16, PartyContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, PartyContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, PartyContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for PartyContentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.ContentFinderCondition.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct PartyContentRow {
    pub LGBEventObject: [u32; 9],
    pub LGBEventRange: [u32; 9],
    pub LGBEventObject2: [u32; 9],
    pub TextDataStart: u32,
    pub TextDataEnd: u32,
    pub Image: u32,
    pub TimeLimit: u16,
    pub Unknown0: u16,
    pub ContentFinderCondition: u16,
    pub Key: u8,
    pub Unknown1: u8,
    pub Name: bool,
}
