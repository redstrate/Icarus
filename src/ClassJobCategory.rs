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
pub struct ClassJobCategorySheet {
    sheet: Sheet,
}
impl ClassJobCategorySheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 47usize] = [
        ColumnDataType::String,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
        ColumnDataType::Bool,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("ClassJobCategory")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "ClassJobCategory", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<ClassJobCategoryRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<ClassJobCategoryRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for ClassJobCategorySheet {
    type Row = ClassJobCategoryRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Name: row.columns[0].into_string().cloned()?,
            ADV: row.columns[1].into_bool().copied()?,
            GLA: row.columns[2].into_bool().copied()?,
            PGL: row.columns[3].into_bool().copied()?,
            MRD: row.columns[4].into_bool().copied()?,
            LNC: row.columns[5].into_bool().copied()?,
            ARC: row.columns[6].into_bool().copied()?,
            CNJ: row.columns[7].into_bool().copied()?,
            THM: row.columns[8].into_bool().copied()?,
            CRP: row.columns[9].into_bool().copied()?,
            BSM: row.columns[10].into_bool().copied()?,
            ARM: row.columns[11].into_bool().copied()?,
            GSM: row.columns[12].into_bool().copied()?,
            LTW: row.columns[13].into_bool().copied()?,
            WVR: row.columns[14].into_bool().copied()?,
            ALC: row.columns[15].into_bool().copied()?,
            CUL: row.columns[16].into_bool().copied()?,
            MIN: row.columns[17].into_bool().copied()?,
            BTN: row.columns[18].into_bool().copied()?,
            FSH: row.columns[19].into_bool().copied()?,
            PLD: row.columns[20].into_bool().copied()?,
            MNK: row.columns[21].into_bool().copied()?,
            WAR: row.columns[22].into_bool().copied()?,
            DRG: row.columns[23].into_bool().copied()?,
            BRD: row.columns[24].into_bool().copied()?,
            WHM: row.columns[25].into_bool().copied()?,
            BLM: row.columns[26].into_bool().copied()?,
            ACN: row.columns[27].into_bool().copied()?,
            SMN: row.columns[28].into_bool().copied()?,
            SCH: row.columns[29].into_bool().copied()?,
            ROG: row.columns[30].into_bool().copied()?,
            NIN: row.columns[31].into_bool().copied()?,
            MCH: row.columns[32].into_bool().copied()?,
            DRK: row.columns[33].into_bool().copied()?,
            AST: row.columns[34].into_bool().copied()?,
            SAM: row.columns[35].into_bool().copied()?,
            RDM: row.columns[36].into_bool().copied()?,
            BLU: row.columns[37].into_bool().copied()?,
            GNB: row.columns[38].into_bool().copied()?,
            DNC: row.columns[39].into_bool().copied()?,
            RPR: row.columns[40].into_bool().copied()?,
            SGE: row.columns[41].into_bool().copied()?,
            VPR: row.columns[42].into_bool().copied()?,
            PCT: row.columns[43].into_bool().copied()?,
            Unknown0: row.columns[44].into_bool().copied()?,
            Unknown1: row.columns[45].into_bool().copied()?,
            Unknown2: row.columns[46].into_bool().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a ClassJobCategorySheet {
    type Item = (u32, Vec<(u16, ClassJobCategoryRow)>);
    type IntoIter = StructuredSheetIterator<'a, ClassJobCategorySheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, ClassJobCategorySheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for ClassJobCategorySheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Name.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ClassJobCategoryRow {
    pub Name: SeString,
    pub ADV: bool,
    pub GLA: bool,
    pub PGL: bool,
    pub MRD: bool,
    pub LNC: bool,
    pub ARC: bool,
    pub CNJ: bool,
    pub THM: bool,
    pub CRP: bool,
    pub BSM: bool,
    pub ARM: bool,
    pub GSM: bool,
    pub LTW: bool,
    pub WVR: bool,
    pub ALC: bool,
    pub CUL: bool,
    pub MIN: bool,
    pub BTN: bool,
    pub FSH: bool,
    pub PLD: bool,
    pub MNK: bool,
    pub WAR: bool,
    pub DRG: bool,
    pub BRD: bool,
    pub WHM: bool,
    pub BLM: bool,
    pub ACN: bool,
    pub SMN: bool,
    pub SCH: bool,
    pub ROG: bool,
    pub NIN: bool,
    pub MCH: bool,
    pub DRK: bool,
    pub AST: bool,
    pub SAM: bool,
    pub RDM: bool,
    pub BLU: bool,
    pub GNB: bool,
    pub DNC: bool,
    pub RPR: bool,
    pub SGE: bool,
    pub VPR: bool,
    pub PCT: bool,
    pub Unknown0: bool,
    pub Unknown1: bool,
    pub Unknown2: bool,
}
