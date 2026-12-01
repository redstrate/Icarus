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
pub struct DawnContentSheet {
    sheet: Sheet,
}
impl DawnContentSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 20usize] = [
        ColumnDataType::UInt32,
        ColumnDataType::PackedBool0,
        ColumnDataType::UInt16,
        ColumnDataType::PackedBool1,
        ColumnDataType::PackedBool2,
        ColumnDataType::PackedBool3,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
        ColumnDataType::UInt32,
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
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("DawnContent")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "DawnContent", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<DawnContentRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<DawnContentRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for DawnContentSheet {
    type Row = DawnContentRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Content: row.columns[0].into_u32().copied()?,
            ExpBelowExMaxLvl: row.columns[6].into_u32().copied()?,
            ExpAboveExMaxLvl: row.columns[7].into_u32().copied()?,
            Unknown0: row.columns[8].into_u32().copied()?,
            Unknown1: row.columns[10].into_u32().copied()?,
            Unknown2: row.columns[11].into_u32().copied()?,
            Unknown3: row.columns[12].into_u32().copied()?,
            Unknown4: row.columns[13].into_u32().copied()?,
            Unknown5: row.columns[14].into_u32().copied()?,
            Unknown6: row.columns[15].into_u32().copied()?,
            Unknown7: row.columns[16].into_u32().copied()?,
            Unknown8: row.columns[17].into_u32().copied()?,
            Unknown9: row.columns[18].into_u32().copied()?,
            Unknown10: row.columns[19].into_u32().copied()?,
            Unknown15: row.columns[2].into_u16().copied()?,
            Unknown11: row.columns[9].into_u8().copied()?,
            Unknown12: row.columns[1].into_bool().copied()?,
            Unknown16: row.columns[3].into_bool().copied()?,
            Unknown13: row.columns[4].into_bool().copied()?,
            Unknown14: row.columns[5].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a DawnContentSheet {
    type Item = (u32, Vec<(u16, DawnContentRow)>);
    type IntoIter = StructuredSheetIterator<'a, DawnContentSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, DawnContentSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for DawnContentSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Content.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct DawnContentRow {
    pub Content: u32,
    pub ExpBelowExMaxLvl: u32,
    pub ExpAboveExMaxLvl: u32,
    pub Unknown0: u32,
    pub Unknown1: u32,
    pub Unknown2: u32,
    pub Unknown3: u32,
    pub Unknown4: u32,
    pub Unknown5: u32,
    pub Unknown6: u32,
    pub Unknown7: u32,
    pub Unknown8: u32,
    pub Unknown9: u32,
    pub Unknown10: u32,
    pub Unknown15: u16,
    pub Unknown11: u8,
    pub Unknown12: bool,
    pub Unknown16: bool,
    pub Unknown13: bool,
    pub Unknown14: bool,
}
