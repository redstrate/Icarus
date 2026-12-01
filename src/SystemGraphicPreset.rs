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
pub struct SystemGraphicPresetSheet {
    sheet: Sheet,
}
impl SystemGraphicPresetSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 40usize] = [
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
        ColumnDataType::Int8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("SystemGraphicPreset")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "SystemGraphicPreset", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<SystemGraphicPresetRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<SystemGraphicPresetRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for SystemGraphicPresetSheet {
    type Row = SystemGraphicPresetRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Unknown0: row.columns[0].into_i8().copied()?,
            Unknown1: row.columns[1].into_i8().copied()?,
            Unknown2: row.columns[2].into_i8().copied()?,
            Unknown3: row.columns[3].into_i8().copied()?,
            Unknown4: row.columns[4].into_i8().copied()?,
            Unknown5: row.columns[5].into_i8().copied()?,
            Unknown6: row.columns[6].into_i8().copied()?,
            Unknown7: row.columns[7].into_i8().copied()?,
            Unknown8: row.columns[8].into_i8().copied()?,
            Unknown9: row.columns[9].into_i8().copied()?,
            Unknown10: row.columns[10].into_i8().copied()?,
            Unknown11: row.columns[11].into_i8().copied()?,
            Unknown12: row.columns[12].into_i8().copied()?,
            Unknown13: row.columns[13].into_i8().copied()?,
            Unknown14: row.columns[14].into_i8().copied()?,
            Unknown15: row.columns[15].into_i8().copied()?,
            Unknown16: row.columns[16].into_i8().copied()?,
            Unknown17: row.columns[17].into_i8().copied()?,
            Unknown18: row.columns[18].into_i8().copied()?,
            Unknown19: row.columns[19].into_i8().copied()?,
            Unknown20: row.columns[20].into_i8().copied()?,
            Unknown21: row.columns[21].into_i8().copied()?,
            Unknown22: row.columns[22].into_i8().copied()?,
            Unknown23: row.columns[23].into_i8().copied()?,
            Unknown24: row.columns[24].into_i8().copied()?,
            Unknown25: row.columns[25].into_i8().copied()?,
            Unknown26: row.columns[26].into_i8().copied()?,
            Unknown27: row.columns[27].into_i8().copied()?,
            Unknown28: row.columns[28].into_i8().copied()?,
            Unknown29: row.columns[29].into_i8().copied()?,
            Unknown30: row.columns[30].into_i8().copied()?,
            Unknown31: row.columns[31].into_i8().copied()?,
            Unknown32: row.columns[32].into_i8().copied()?,
            Unknown_70_1: row.columns[33].into_i8().copied()?,
            Unknown_70_2: row.columns[34].into_i8().copied()?,
            Unknown_70_3: row.columns[35].into_i8().copied()?,
            Unknown_70_4: row.columns[36].into_i8().copied()?,
            Unknown_70_5: row.columns[37].into_i8().copied()?,
            Unknown_70_6: row.columns[38].into_i8().copied()?,
            Unknown_70_7: row.columns[39].into_i8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a SystemGraphicPresetSheet {
    type Item = (u32, Vec<(u16, SystemGraphicPresetRow)>);
    type IntoIter = StructuredSheetIterator<'a, SystemGraphicPresetSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, SystemGraphicPresetSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SystemGraphicPresetRow {
    pub Unknown0: i8,
    pub Unknown1: i8,
    pub Unknown2: i8,
    pub Unknown3: i8,
    pub Unknown4: i8,
    pub Unknown5: i8,
    pub Unknown6: i8,
    pub Unknown7: i8,
    pub Unknown8: i8,
    pub Unknown9: i8,
    pub Unknown10: i8,
    pub Unknown11: i8,
    pub Unknown12: i8,
    pub Unknown13: i8,
    pub Unknown14: i8,
    pub Unknown15: i8,
    pub Unknown16: i8,
    pub Unknown17: i8,
    pub Unknown18: i8,
    pub Unknown19: i8,
    pub Unknown20: i8,
    pub Unknown21: i8,
    pub Unknown22: i8,
    pub Unknown23: i8,
    pub Unknown24: i8,
    pub Unknown25: i8,
    pub Unknown26: i8,
    pub Unknown27: i8,
    pub Unknown28: i8,
    pub Unknown29: i8,
    pub Unknown30: i8,
    pub Unknown31: i8,
    pub Unknown32: i8,
    pub Unknown_70_1: i8,
    pub Unknown_70_2: i8,
    pub Unknown_70_3: i8,
    pub Unknown_70_4: i8,
    pub Unknown_70_5: i8,
    pub Unknown_70_6: i8,
    pub Unknown_70_7: i8,
}
