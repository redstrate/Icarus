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
pub struct IKDContentBonusSheet {
    sheet: Sheet,
}
impl IKDContentBonusSheet {
    /// The ID of the first row, on the first page.
    pub const STARTING_ROW: u32 = 0u32;
    /// Used to check if the EXD is compatible with this version of Icarus.
    const EXPECTED_COLUMN_TYPES: [ColumnDataType; 5usize] = [
        ColumnDataType::String,
        ColumnDataType::String,
        ColumnDataType::UInt16,
        ColumnDataType::UInt32,
        ColumnDataType::UInt8,
    ];
    /// Read the sheet from a `ResourceResolver`.
    pub fn read_from(
        resolver: &mut ResourceResolver,
        language: Language,
    ) -> Result<Self, Error> {
        let exh = resolver.read_excel_sheet_header("IKDContentBonus")?;
        if exh.column_definitions.iter().map(|x| x.data_type).collect::<Vec<_>>()
            != Self::EXPECTED_COLUMN_TYPES
        {
            return Err(Error::InvalidFile);
        }
        let sheet = resolver.read_excel_sheet(&exh, "IKDContentBonus", language)?;
        Ok(Self { sheet })
    }
    /// Fetches a single row from the sheet. If the row contains subrows, it returns the first one.
    pub fn row(&self, row_id: u32) -> Option<IKDContentBonusRow> {
        let row = &self.sheet.row(row_id)?;
        self.read_row(row)
    }
    /// Fetches the specified subrow from the sheet.
    pub fn subrow(&self, row_id: u32, subrow_id: u16) -> Option<IKDContentBonusRow> {
        let row = &self.sheet.subrow(row_id, subrow_id)?;
        self.read_row(row)
    }
    /// Returns the number of rows in this sheet.
    pub fn row_count(&self) -> u32 {
        self.sheet.exh.header.row_count
    }
}
impl StructuredSheet for IKDContentBonusSheet {
    type Row = IKDContentBonusRow;
    fn read_row(&self, row: &Row) -> Option<Self::Row> {
        Some(Self::Row {
            Objective: row.columns[0].into_string().cloned()?,
            Requirement: row.columns[1].into_string().cloned()?,
            Image: row.columns[3].into_u32().copied()?,
            BonusMultiplier: row.columns[2].into_u16().copied()?,
            Order: row.columns[4].into_u8().copied()?,
        })
    }
}
impl<'a> IntoIterator for &'a IKDContentBonusSheet {
    type Item = (u32, Vec<(u16, IKDContentBonusRow)>);
    type IntoIter = StructuredSheetIterator<'a, IKDContentBonusSheet>;
    fn into_iter(self) -> StructuredSheetIterator<'a, IKDContentBonusSheet> {
        StructuredSheetIterator {
            sheet: self,
            iterator: (&self.sheet).into_iter(),
        }
    }
}
impl DisplayableSheet for IKDContentBonusSheet {
    fn display(&self, row_id: u32) -> Option<String> {
        let row = self.row(row_id)?;
        Some(row.Objective.to_string())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct IKDContentBonusRow {
    pub Objective: SeString,
    pub Requirement: SeString,
    pub Image: u32,
    pub BonusMultiplier: u16,
    pub Order: u8,
}
