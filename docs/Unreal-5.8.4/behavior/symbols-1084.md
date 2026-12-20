# Записи 1083001–1084000

[По модулям](README.md) · [Предыдущий том](symbols-1083.md) · [Следующий том](symbols-1085.md)

<a id="sym-1083001"></a>

## SObjectColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectColumnHeader.h, строка 25 · function

```
SObjectColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 25–38

```
31 Записывает в Style значение InArgs._Style
33 Объявляет — SColumnHeader::FArguments ColumnArgs;
34 Вызывает ColumnArgs.Style( Style )
35 Вызывает ColumnArgs.Customization( InArgs._Customization )
37 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
```

<a id="sym-1083002"></a>

## SObjectColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectColumnHeader.h, строка 40 · function

```
TSharedRef<SWidget> SObjectColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 40–74

```
42 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
44 Объявляет — TSharedPtr< IPropertyTableCellPresenter > CellPresenter( NULL );
46 Если ( Customization.IsValid() )
48   Записывает в CellPresenter значение Customization->CreateCellPresenter( Cell, Utilities.ToSharedRef(), Style )
51 Если ( !CellPresenter.IsValid() && Cell->IsBound() )
53   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( Cell->GetNode().ToSharedRef(), Utilities.ToSharedRef() );
55   Объявляет — TWeakFieldPtr< const FProperty > Property = PropertyTableRow->GetDataSource()->AsPropertyPath()->GetLeafMostProperty().Property.Get();
57   Если ( Property->IsA( FBoolProperty::StaticClass() ) )
59     Записывает в CellPresenter значение MakeShareable( new FBooleanPropertyTableCellPresenter( PropertyEditor ) )
61   Иначе
61     Если ( CastField<const FStructProperty>(Property.Get()) && (CastField<const FStructProperty>(Property.Get())->Struct->GetFName()==NAME_Color || CastField<const FStructProperty>(Property.Get())->Struct->GetFName()==NAME_LinearColor) )
63       Записывает в CellPresenter значение MakeShareable( new FColorPropertyTableCellPresenter( PropertyEditor, Utilities.ToSharedRef() ) )
65     Иначе
67       Записывает в CellPresenter значение MakeShareable( new FTextPropertyTableCellPresenter( PropertyEditor, Utilities.ToSharedRef(), FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle ), Cell ) )
71 Возвращает SNew( SPropertyTableCell, Cell ) .Presenter( CellPresenter ) .Style( Style )
```

<a id="sym-1083003"></a>

## SObjectNameColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectNameColumnHeader.h, строка 16 · function

```
SObjectNameColumnHeader::SLATE_BEGIN_ARGS(SObjectNameColumnHeader)
```

AST · строки 16–19

```
17 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
19 Пустое тело функции.
```

<a id="sym-1083004"></a>

## SObjectNameColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectNameColumnHeader.h, строка 20 · function

```
SObjectNameColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 20–40

```
33 Записывает в Style значение InArgs._Style
35 Объявляет — SColumnHeader::FArguments ColumnArgs;
36 Вызывает ColumnArgs.Style( Style )
37 Вызывает ColumnArgs.Customization( InArgs._Customization )
39 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
```

<a id="sym-1083005"></a>

## SObjectNameColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SObjectNameColumnHeader.h, строка 42 · function

```
TSharedRef<SWidget> SObjectNameColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 42–61

```
44 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
46 Объявляет — TSharedPtr< IPropertyTableCellPresenter > CellPresenter( NULL );
48 Если ( Customization.IsValid() )
50   Записывает в CellPresenter значение Customization->CreateCellPresenter( Cell, Utilities.ToSharedRef(), Style )
53 Если ( !CellPresenter.IsValid() && Cell->IsBound() )
55   Записывает в CellPresenter значение MakeShareable( new FObjectNameTableCellPresenter( Cell ) )
58 Возвращает SNew( SPropertyTableCell, Cell ) .Presenter( CellPresenter ) .Style( Style )
```

<a id="sym-1083006"></a>

## SPropertyNameColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyNameColumnHeader.h, строка 22 · function

```
SPropertyNameColumnHeader::SLATE_BEGIN_ARGS(SPropertyNameColumnHeader)
```

AST · строки 22–25

```
23 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customization()
25 Пустое тело функции.
```

<a id="sym-1083007"></a>

## SPropertyNameColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyNameColumnHeader.h, строка 26 · function

```
SPropertyNameColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 26–49

```
38 Записывает в Style значение InArgs._Style
40 Объявляет — SColumnHeader::FArguments ColumnArgs;
41 Вызывает ColumnArgs.Style( Style )
42 Вызывает ColumnArgs.Customization( InArgs._Customization )
44 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
45 Операция — ChildSlot [ SNew( SSpacer ) ]
```

<a id="sym-1083008"></a>

## SPropertyNameColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyNameColumnHeader.h, строка 51 · function

```
TSharedRef<SWidget> SPropertyNameColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 51–75

```
53 Объявляет — FString PropertyName;
55 Если ( PropertyTableRow->GetDataSource()->AsPropertyPath().IsValid() )
57   Объявляет — const TWeakFieldPtr< const FProperty > Property = PropertyTableRow->GetDataSource()->AsPropertyPath()->GetLeafMostProperty().Property;
58   Записывает в PropertyName значение UEditorEngine::GetFriendlyName( Property.Get() )
61 Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush( "PropertyTable.HeaderRow.Background" ) ) .VAlign( VAlign_Center) .Padding( FMargin( 2, 0, 2, 0 ) ) [ SNew( STextBlock ) .Text( FText::FromString(PropertyName) ) .ColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f)) ] ]
```

<a id="sym-1083009"></a>

## SPropertyNameColumnHeader::OnTitleClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyNameColumnHeader.h, строка 78 · function

```
FReply SPropertyNameColumnHeader::OnTitleClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FReply::Handled()
```

<a id="sym-1083010"></a>

## SPropertyTable::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 36 · function

```
SPropertyTable::SLATE_BEGIN_ARGS(SPropertyTable)
```

AST · строки 36–39

```
37 Инициализирует — : _Style( "PropertyTable" ) , _ColumnCustomizations()
39 Пустое тело функции.
```

<a id="sym-1083011"></a>

## SPropertyTable::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 40 · function

```
SPropertyTable::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 40–48

```
46 Пустое тело функции.
```

<a id="sym-1083012"></a>

## SPropertyTable::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 56 · function

```
void SPropertyTable::Construct(const FArguments & InArgs,const TSharedRef<class IPropertyTable> & InPropertyTable)
```

AST · строки 56–124

```
58 Записывает в Table значение InPropertyTable
59 Записывает в Style значение InArgs._Style
61 Объявляет — STreeView< TSharedRef< IPropertyTableRow > >::FArguments TreeViewArgs;
62 Вызывает TreeViewArgs .SelectionMode( Table.ToSharedRef(), &IPropertyTable::GetSelectionMode ) .OnSelectionChanged( this, &SPropertyTable::OnSelectionChanged ) .TreeItemsSource( &Table->GetRows() ) .OnGenerateRow( this, &SPropertyTable::GenerateRow ) .OnGetChildren( this, &SPropertyTable::OnGetChildren ) .HeaderRow( SAssignNew( HeaderRow, SPropertyTableHeaderRow, InPropertyTable ).Style( Style ).Customizations( InArgs._ColumnCustomizations ) ) .ItemHeight_Raw( Table.Get(), &IPropertyTable::GetItemHeight ) .ClearSelectionOnClick( false )
72 Вызывает STreeView< TSharedRef< IPropertyTableRow > >::Construct( TreeViewArgs )
74 Вызывает Table->OnSelectionChanged()->AddSP( this, &SPropertyTable::UpdateSelection )
75 Вызывает Table->OnRowsChanged()->AddSP( this, &STreeView< TSharedRef< IPropertyTableRow > >::RequestTreeRefresh )
76 Вызывает Table->OnRootPathChanged()->AddSP( this, &SPropertyTable::SyncBreadcrumbTrail )
78 Если ( Table->GetIsUserAllowedToChangeRoot() )
80   Объявляет — TSharedRef< SWidget > TreeContent = ChildSlot.GetWidget();
82   Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 1.0f) .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Brushes.Header" ) ) [ SAssignNew( BreadcrumbTrail, SBreadcrumbTrail< int32 > ) .PersistentBreadcrumbs( true ) .DelimiterImage(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .OnCrumbClicked( this, &SPropertyTable::OnCrumbClicked ) .GetCrumbMenuContent( this, &SPropertyTable::GetCrumbMenuContent ) ] ] +SVerticalBox::Slot() .FillHeight( 1.0f ) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ TreeContent ] ] ]
112 Вызывает SyncBreadcrumbTrail()
114 Объявляет — const TSet< TSharedRef< IPropertyTableRow > > SelectedRows = Table->GetSelectedRows();
115 Если ( SelectedRows.Num() > 0 )
117   Цикл — for( auto RowIter = SelectedRows.CreateConstIterator(); RowIter; ++RowIter )
119     Вызывает Private_SetItemSelection( *RowIter, true )
122   Вызывает Private_SignalSelectionChanged( ESelectInfo::Direct )
```

<a id="sym-1083013"></a>

## SPropertyTable::Tick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 126 · function

```
void SPropertyTable::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 126–130

```
128 Вызывает Table->Tick()
129 Вызывает STreeView< TSharedRef< IPropertyTableRow > >::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1083014"></a>

## SPropertyTable::RequestRefresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 132 · function

```
void SPropertyTable::RequestRefresh()
```

AST · строки 132–136

```
134 Вызывает WidgetGenerator.Clear()
135 Вызывает RequestTreeRefresh()
```

<a id="sym-1083015"></a>

## SPropertyTable::GetWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 138 · function

```
TSharedRef<SWidget> SPropertyTable::GetWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает SharedThis(this)
```

<a id="sym-1083016"></a>

## SPropertyTable::OnKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 143 · function

```
FReply SPropertyTable::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 143–471

```
145 Объявляет — FReply Reply = FReply::Unhandled();
147 Если ( Table->GetSelectionMode() == ESelectionMode::None )
149   Возвращает Reply
152 Объявляет — const FKey Key = InKeyEvent.GetKey();
153 Объявляет — const EPropertyTableSelectionUnit::Type SelectionUnit = Table->GetSelectionUnit();
155 Объявляет — const TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
156 Объявляет — const TSharedPtr< IPropertyTableColumn > CurrentColumn = Table->GetCurrentColumn();
157 Объявляет — const TSharedPtr< IPropertyTableRow > CurrentRow = Table->GetCurrentRow();
159 Объявляет — const TSharedPtr< IPropertyTableCell > FirstCellInSelection = Table->GetFirstCellInSelection();
160 Объявляет — const TSharedPtr< IPropertyTableCell > LastCellInSelection = Table->GetLastCellInSelection();
162 Если ( Key == EKeys::Escape )
164   Если ( CurrentCell.IsValid() && CurrentCell->InEditMode() )
166     Вызывает CurrentCell->ExitEditMode()
167     Записывает в Reply значение FReply::Handled()
170 Иначе
170   Если ( Key == EKeys::C && InKeyEvent.IsControlDown() )
172     Если ( CurrentCell.IsValid() && FirstCellInSelection.IsValid() && LastCellInSelection.IsValid() )
174       Объявляет — const int32 StartingCellRowIndex = Table->GetRows().Find( FirstCellInSelection->GetRow() );
175       Объявляет — const int32 EndingCellRowIndex = Table->GetRows().Find( LastCellInSelection->GetRow() );
177       Объявляет — const int32 TopMostRowIndex = StartingCellRowIndex < EndingCellRowIndex ? StartingCellRowIndex : EndingCellRowIndex;
178       Объявляет — const int32 BottomMostRowIndex = StartingCellRowIndex > EndingCellRowIndex ? StartingCellRowIndex : EndingCellRowIndex;
180       Объявляет — const int32 StartingCellColumnIndex = Table->GetColumns().Find( FirstCellInSelection->GetColumn() );
181       Объявляет — const int32 EndingCellColumnIndex = Table->GetColumns().Find( LastCellInSelection->GetColumn() );
183       Объявляет — const int32 LeftMostColumnIndex = StartingCellColumnIndex < EndingCellColumnIndex ? StartingCellColumnIndex : EndingCellColumnIndex;
184       Объявляет — const int32 RightMostColumnIndex = StartingCellColumnIndex > EndingCellColumnIndex ? StartingCellColumnIndex : EndingCellColumnIndex;
186       Объявляет — const TSharedRef< IPropertyTableCell > ActualStartingCell = Table->GetColumns()[ LeftMostColumnIndex ]->GetCell( Table->GetRows()[ TopMostRowIndex ] );
187       Объявляет — const TSharedRef< IPropertyTableCell > ActualEndingCell = Table->GetColumns()[ RightMostColumnIndex ]->GetCell( Table->GetRows()[ BottomMostRowIndex ] );
189       Объявляет — FString CopiedText;
190       Объявляет — FString Tab( TEXT("\t") );
191       Объявляет — FString NewLine( LINE_TERMINATOR );
193       Объявляет — bool IsFirstRow = true;
194       Объявляет — TSharedPtr< IPropertyTableCell > RowCell = ActualStartingCell;
195       Цикл с условием — while ( RowCell.IsValid() )
197         Если ( !IsFirstRow )
199           Обновляет CopiedText операцией += с NewLine
202         Объявляет — bool IsFirstColumn = true;
203         Объявляет — TSharedPtr< IPropertyTableCell > Cell = RowCell;
204         Цикл с условием — while( Cell.IsValid() )
206           Если ( IsFirstColumn )
208             Обновляет CopiedText операцией += с Cell->GetValueAsString()
210           Иначе
212             Обновляет CopiedText операцией += с Tab + Cell->GetValueAsString()
215           Если ( Cell->GetColumn() == ActualEndingCell->GetColumn() )
217             Выходит из ближайшего цикла или switch — break;
220           Записывает в Cell значение Table->GetNextCellInRow( Cell.ToSharedRef() )
221           Записывает в IsFirstColumn значение false
224         Если ( RowCell->GetRow() == ActualEndingCell->GetRow() )
226           Выходит из ближайшего цикла или switch — break;
229         Записывает в RowCell значение Table->GetNextCellInColumn( RowCell.ToSharedRef() )
230         Записывает в IsFirstRow значение false
233       Вызывает FPlatformApplicationMisc::ClipboardCopy( *CopiedText )
234       Записывает в Reply значение FReply::Handled()
237   Иначе
237     Если ( Key == EKeys::V && InKeyEvent.IsControlDown() )
239       Если ( CurrentCell.IsValid() )
242         Объявляет — FString Result;
243         Вызывает FPlatformApplicationMisc::ClipboardPaste( Result )
245         Вызывает Table->PasteTextAtCell( Result, CurrentCell.ToSharedRef() )
247         Записывает в Reply значение FReply::Handled()
250     Иначе
250       Если ( Key == EKeys::A && InKeyEvent.IsControlDown() )
252         Возвращает SelectRange( Table->GetFirstCellInTable(), Table->GetLastCellInTable(), Table->GetCurrentCell() )
254       Иначе
254         Если ( Key == EKeys::Home )
256           Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() )
258             Возвращает SelectRange( Table->GetFirstCellInTable(), CurrentCell, CurrentCell )
260           Иначе
260             Если ( InKeyEvent.IsControlDown() )
262               Возвращает MoveToCell( Table->GetFirstCellInTable() )
264             Иначе
264               Если ( CurrentRow.IsValid() && CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
266                 Возвращает SelectRange( Table->GetFirstCellInRow( CurrentRow.ToSharedRef() ), CurrentCell, CurrentCell )
268               Иначе
268                 Если ( CurrentRow.IsValid() )
270                   Возвращает MoveToCell( Table->GetFirstCellInRow( CurrentRow.ToSharedRef() ) )
273         Иначе
273           Если ( Key == EKeys::End )
275             Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() )
277               Возвращает SelectRange( CurrentCell, Table->GetLastCellInTable(), CurrentCell )
279             Иначе
279               Если ( InKeyEvent.IsControlDown() )
281                 Возвращает MoveToCell( Table->GetLastCellInTable() )
283               Иначе
283                 Если ( CurrentRow.IsValid() && CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
285                   Возвращает SelectRange( CurrentCell, Table->GetLastCellInRow( CurrentRow.ToSharedRef() ), CurrentCell )
287                 Иначе
287                   Если ( CurrentRow.IsValid() )
289                     Возвращает MoveToCell( Table->GetLastCellInRow( CurrentRow.ToSharedRef() ) )
292           Иначе
292             Если ( Key == EKeys::Left )
294               Если ( CurrentRow.IsValid() && CurrentCell.IsValid() && InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() )
296                 Возвращает SelectRange( Table->GetFirstCellInRow( CurrentRow.ToSharedRef() ), CurrentCell, CurrentCell )
298               Иначе
298                 Если ( InKeyEvent.IsControlDown() && CurrentRow.IsValid() )
300                   Возвращает MoveToCell( Table->GetFirstCellInRow( CurrentRow.ToSharedRef() ) )
302                 Иначе
302                   Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
304                     Если ( FirstCellInSelection.IsValid() && LastCellInSelection.IsValid() )
306                       Если ( FirstCellInSelection == CurrentCell || CurrentCell->GetColumn() == FirstCellInSelection->GetColumn() )
308                         Возвращает SelectRange( FirstCellInSelection, Table->GetPreviousCellInRow( LastCellInSelection.ToSharedRef() ), CurrentCell )
310                       Иначе
310                         Если ( LastCellInSelection == CurrentCell || CurrentCell->GetColumn() == LastCellInSelection->GetColumn() )
312                           Возвращает SelectRange( Table->GetPreviousCellInRow( FirstCellInSelection.ToSharedRef() ), LastCellInSelection, CurrentCell )
314                         Иначе
316                           Возвращает MoveToCell( Table->GetPreviousCellInRow( CurrentCell.ToSharedRef() ) )
319                     Иначе
321                       Возвращает MoveToCell( Table->GetPreviousCellInRow( CurrentCell.ToSharedRef() ) )
324                   Иначе
324                     Если ( CurrentCell.IsValid() )
326                       Возвращает MoveToCell( Table->GetPreviousCellInRow( CurrentCell.ToSharedRef() ) )
329             Иначе
329               Если ( Key == EKeys::Right )
331                 Если ( CurrentRow.IsValid() && CurrentCell.IsValid() && InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() )
333                   Возвращает SelectRange( Table->GetLastCellInRow( CurrentRow.ToSharedRef() ), CurrentCell, CurrentCell )
335                 Иначе
335                   Если ( InKeyEvent.IsControlDown() && CurrentRow.IsValid() )
337                     Возвращает MoveToCell( Table->GetLastCellInRow( CurrentRow.ToSharedRef() ) )
339                   Иначе
339                     Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
341                       Если ( FirstCellInSelection.IsValid() && LastCellInSelection.IsValid() )
343                         Если ( FirstCellInSelection == CurrentCell || CurrentCell->GetColumn() == FirstCellInSelection->GetColumn() )
345                           Возвращает SelectRange( FirstCellInSelection, Table->GetNextCellInRow( LastCellInSelection.ToSharedRef() ), CurrentCell )
347                         Иначе
347                           Если ( LastCellInSelection == CurrentCell || CurrentCell->GetColumn() == LastCellInSelection->GetColumn() )
349                             Возвращает SelectRange( Table->GetNextCellInRow( FirstCellInSelection.ToSharedRef() ), LastCellInSelection, CurrentCell )
351                           Иначе
353                             Возвращает MoveToCell( Table->GetNextCellInRow( CurrentCell.ToSharedRef() ) )
356                       Иначе
358                         Возвращает MoveToCell( Table->GetNextCellInRow( CurrentCell.ToSharedRef() ) )
361                     Иначе
361                       Если ( CurrentCell.IsValid() )
363                         Возвращает MoveToCell( Table->GetNextCellInRow( CurrentCell.ToSharedRef() ) )
366               Иначе
366                 Если ( Key == EKeys::Up )
368                   Если ( InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() && CurrentColumn.IsValid() && CurrentCell.IsValid() )
370                     Возвращает SelectRange( Table->GetFirstCellInColumn( CurrentColumn.ToSharedRef() ), CurrentCell, CurrentCell )
372                   Иначе
372                     Если ( InKeyEvent.IsControlDown() && CurrentColumn.IsValid() )
374                       Возвращает MoveToCell( Table->GetFirstCellInColumn( CurrentColumn.ToSharedRef() ) )
376                     Иначе
376                       Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
378                         Если ( FirstCellInSelection.IsValid() && LastCellInSelection.IsValid() )
380                           Если ( FirstCellInSelection == CurrentCell || CurrentCell->GetRow() == FirstCellInSelection->GetRow() )
382                             Возвращает SelectRange( FirstCellInSelection, Table->GetPreviousCellInColumn( LastCellInSelection.ToSharedRef() ), CurrentCell )
384                           Иначе
384                             Если ( LastCellInSelection == CurrentCell || CurrentCell->GetRow() == LastCellInSelection->GetRow() )
386                               Возвращает SelectRange( Table->GetPreviousCellInColumn( FirstCellInSelection.ToSharedRef() ), LastCellInSelection, CurrentCell )
388                             Иначе
390                               Возвращает MoveToCell( Table->GetPreviousCellInColumn( CurrentCell.ToSharedRef() ) )
393                         Иначе
395                           Возвращает MoveToCell( Table->GetPreviousCellInColumn( CurrentCell.ToSharedRef() ) )
398                       Иначе
398                         Если ( CurrentCell.IsValid() )
400                           Возвращает MoveToCell( Table->GetPreviousCellInColumn( CurrentCell.ToSharedRef() ) )
403                 Иначе
403                   Если ( Key == EKeys::Down )
405                     Если ( InKeyEvent.IsShiftDown() && InKeyEvent.IsControlDown() && CurrentColumn.IsValid() && CurrentCell.IsValid() )
407                       Возвращает SelectRange( CurrentCell, Table->GetLastCellInColumn( CurrentColumn.ToSharedRef() ), CurrentCell )
409                     Иначе
409                       Если ( InKeyEvent.IsControlDown() && CurrentColumn.IsValid() )
411                         Возвращает MoveToCell( Table->GetLastCellInColumn( CurrentColumn.ToSharedRef() ) )
413                       Иначе
413                         Если ( CurrentCell.IsValid() && InKeyEvent.IsShiftDown() )
415                           Если ( FirstCellInSelection.IsValid() && LastCellInSelection.IsValid() )
417                             Если ( FirstCellInSelection == CurrentCell || CurrentCell->GetRow() == FirstCellInSelection->GetRow() )
419                               Возвращает SelectRange( FirstCellInSelection, Table->GetNextCellInColumn( LastCellInSelection.ToSharedRef() ), CurrentCell )
421                             Иначе
421                               Если ( LastCellInSelection == CurrentCell || CurrentCell->GetRow() == LastCellInSelection->GetRow() )
423                                 Возвращает SelectRange( Table->GetNextCellInColumn( FirstCellInSelection.ToSharedRef() ), LastCellInSelection, CurrentCell )
425                               Иначе
427                                 Возвращает MoveToCell( Table->GetNextCellInColumn( CurrentCell.ToSharedRef() ) )
430                           Иначе
432                             Возвращает MoveToCell( Table->GetNextCellInColumn( CurrentCell.ToSharedRef() ) )
435                         Иначе
435                           Если ( CurrentCell.IsValid() )
437                             Возвращает MoveToCell( Table->GetNextCellInColumn( CurrentCell.ToSharedRef() ) )
440                   Иначе
440                     Если ( Key == EKeys::Tab )
442                       Если ( CurrentCell.IsValid() )
444                         Если ( InKeyEvent.IsShiftDown() )
446                           Вызывает MoveToCell( Table->GetPreviousCellInRow( CurrentCell.ToSharedRef() ) )
448                         Иначе
450                           Вызывает MoveToCell( Table->GetNextCellInRow( CurrentCell.ToSharedRef() ) )
454                         Возвращает FReply::Handled()
457                     Иначе
457                       Если ( Key == EKeys::SpaceBar )
460                         Возвращает FReply::Handled()
462                       Иначе
462                         Если ( Key == EKeys::Enter )
464                           Если ( CurrentCell.IsValid() )
466                             Возвращает MoveToCell( Table->GetNextCellInColumn( CurrentCell.ToSharedRef() ) )
470 Возвращает STreeView< TSharedRef< IPropertyTableRow > >::OnKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1083017"></a>

## SPropertyTable::OnPreviewKeyDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 473 · function

```
FReply SPropertyTable::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 473–486

```
475 Объявляет — const FKey Key = InKeyEvent.GetKey();
476 Если ( Key == EKeys::Enter && !InKeyEvent.IsShiftDown() )
478   Объявляет — const TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
479   Если ( CurrentCell.IsValid() )
481     Возвращает MoveToCell( Table->GetNextCellInColumn( CurrentCell.ToSharedRef() ) )
485 Возвращает STreeView< TSharedRef< IPropertyTableRow > >::OnPreviewKeyDown( MyGeometry, InKeyEvent )
```

<a id="sym-1083018"></a>

## SPropertyTable::SelectRange

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 488 · function

```
FReply SPropertyTable::SelectRange(const TSharedPtr<IPropertyTableCell> & StartingCell,const TSharedPtr<IPropertyTableCell> & EndingCell,const TSharedPtr<IPropertyTableCell> & CellToFocus)
```

AST · строки 488–527

```
490 Объявляет — TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
492 Если ( !StartingCell.IsValid() || !EndingCell.IsValid() )
494   Возвращает FReply::Unhandled()
497 Объявляет — const bool InEditMode = CurrentCell.IsValid() ? CurrentCell->InEditMode() : false;
499 Объявляет — const int32 StartingCellRowIndex = Table->GetRows().Find( StartingCell->GetRow() );
500 Объявляет — const int32 EndingCellRowIndex = Table->GetRows().Find( EndingCell->GetRow() );
502 Объявляет — const int32 TopMostRowIndex = StartingCellRowIndex < EndingCellRowIndex ? StartingCellRowIndex : EndingCellRowIndex;
503 Объявляет — const int32 BottomMostRowIndex = StartingCellRowIndex > EndingCellRowIndex ? StartingCellRowIndex : EndingCellRowIndex;
505 Объявляет — const int32 StartingCellColumnIndex = Table->GetColumns().Find( StartingCell->GetColumn() );
506 Объявляет — const int32 EndingCellColumnIndex = Table->GetColumns().Find( EndingCell->GetColumn() );
508 Объявляет — const int32 LeftMostColumnIndex = StartingCellColumnIndex < EndingCellColumnIndex ? StartingCellColumnIndex : EndingCellColumnIndex;
509 Объявляет — const int32 RightMostColumnIndex = StartingCellColumnIndex > EndingCellColumnIndex ? StartingCellColumnIndex : EndingCellColumnIndex;
511 Объявляет — const TSharedRef< IPropertyTableCell > ActualStartingCell = Table->GetColumns()[ LeftMostColumnIndex ]->GetCell( Table->GetRows()[ TopMostRowIndex ] );
512 Объявляет — const TSharedRef< IPropertyTableCell > ActualEndingCell = Table->GetColumns()[ RightMostColumnIndex ]->GetCell( Table->GetRows()[ BottomMostRowIndex ] );
514 Вызывает Table->SelectCellRange( ActualStartingCell, ActualEndingCell )
516 Если ( CellToFocus.IsValid() )
518   Вызывает Table->SetCurrentCell( CellToFocus )
520   Если ( InEditMode )
522     Вызывает CellToFocus->EnterEditMode()
526 Возвращает FReply::Handled()
```

<a id="sym-1083019"></a>

## SPropertyTable::MoveToCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 529 · function

```
FReply SPropertyTable::MoveToCell(const TSharedPtr<IPropertyTableCell> & CellToFocus)
```

AST · строки 529–559

```
531 Объявляет — TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
533 Если ( !CellToFocus.IsValid() || CellToFocus == CurrentCell )
535   Возвращает FReply::Unhandled()
538 Объявляет — bool InEditMode = CurrentCell.IsValid() ? CurrentCell->InEditMode() : false;
539 Объявляет — TSet< TSharedRef< IPropertyTableCell > > CellsToSelect;
540 Вызывает CellsToSelect.Add( CellToFocus.ToSharedRef() )
542 Вызывает Table->SetSelectedCells( CellsToSelect )
543 Вызывает Table->SetCurrentCell( CellToFocus )
547 Объявляет — TSharedPtr<ITableRow> WidgetForItem = WidgetGenerator.GetWidgetForItem( CellToFocus->GetRow() );
548 Если ( !WidgetForItem.IsValid() )
550   Вызывает RequestScrollIntoView( CellToFocus->GetRow() )
553 Если ( InEditMode )
555   Вызывает CellToFocus->EnterEditMode()
558 Возвращает FReply::Handled()
```

<a id="sym-1083020"></a>

## SPropertyTable::OnKeyUp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 561 · function

```
FReply SPropertyTable::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 561–583

```
563 Объявляет — FReply Reply = FReply::Unhandled();
565 Объявляет — TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
567 Если ( CurrentCell.IsValid() )
569   Объявляет — FKey Key = InKeyEvent.GetKey();
571   Если ( Key == EKeys::F2 )
573     Если ( !CurrentCell->InEditMode() )
575       Вызывает CurrentCell->EnterEditMode()
578     Возвращает FReply::Handled()
582 Возвращает Reply
```

<a id="sym-1083021"></a>

## SPropertyTable::GenerateRow

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 588 · function

```
TSharedRef<ITableRow> SPropertyTable::GenerateRow(const TSharedRef<IPropertyTableRow> PropertyTableRow,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 588–592

```
590 Возвращает SNew( SPropertyTableRow, PropertyTableRow, HeaderRow.ToSharedRef(), OwnerTable ) .Style( Style )
```

<a id="sym-1083022"></a>

## SPropertyTable::OnSelectionChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 594 · function

```
void SPropertyTable::OnSelectionChanged(const TSharedPtr<IPropertyTableRow> Row,const ESelectInfo::Type SelectionInfo)
```

AST · строки 594–617

```
596 Если ( bUpdatingSelection )
598   Завершает вызов без значения
601 Записывает в bUpdatingSelection значение true
602 Объявляет — TSet< TSharedRef< IPropertyTableRow > > SelectedRows;
603 Вызывает SelectedRows.Append( GetSelectedItems() )
605 Вызывает Table->SetSelectedRows( SelectedRows )
607 Объявляет — TSharedPtr< IPropertyTableRow > CurrentRow = Table->GetCurrentRow();
608 Если ( CurrentRow.IsValid() )
610   Если ( !IsItemVisible( CurrentRow.ToSharedRef() ) )
612     Вызывает this->RequestScrollIntoView( CurrentRow.ToSharedRef() )
616 Записывает в bUpdatingSelection значение false
```

<a id="sym-1083023"></a>

## SPropertyTable::UpdateSelection

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 622 · function

```
void SPropertyTable::UpdateSelection()
```

AST · строки 622–647

```
624 Если ( bUpdatingSelection )
626   Завершает вызов без значения
629 Записывает в bUpdatingSelection значение true
630 Объявляет — const auto& SelectedRows = Table->GetSelectedRows();
631 Вызывает ClearSelection()
633 Цикл — for( auto RowIter = SelectedRows.CreateConstIterator(); RowIter; ++RowIter )
635   Вызывает SetItemSelection( *RowIter, true )
638 Объявляет — TSharedPtr< IPropertyTableRow > CurrentRow = Table->GetCurrentRow();
639 Если ( CurrentRow.IsValid() )
641   Если ( !IsItemVisible( CurrentRow.ToSharedRef() ) )
643     Вызывает this->RequestScrollIntoView( CurrentRow.ToSharedRef() )
646 Записывает в bUpdatingSelection значение false
```

<a id="sym-1083024"></a>

## SPropertyTable::OnGetChildren

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 649 · function

```
void SPropertyTable::OnGetChildren(const TSharedRef<IPropertyTableRow> ParentPropertyTableRow,TArray<TSharedRef<IPropertyTableRow>> & OutChildren)
```

Передаёт управление ParentPropertyTableRow->GetChildRows с аргументами  OutChildren . Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает ParentPropertyTableRow->GetChildRows( OutChildren )
```

<a id="sym-1083025"></a>

## SPropertyTable::SyncBreadcrumbTrail

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 657 · function

```
void SPropertyTable::SyncBreadcrumbTrail()
```

AST · строки 657–684

```
659 Если ( BreadcrumbTrail.IsValid() )
661   Вызывает BreadcrumbTrail->ClearCrumbs( false )
662   Вызывает BreadcrumbTrail->PushCrumb( LOCTEXT("BreadcrumbRootDisplayName", "Root"), -1 )
664   Объявляет — const TSharedPtr< FPropertyPath > RootPath = Table->GetRootPath();
665   Если ( RootPath.IsValid() )
667     Цикл — for (int Index = 0; Index < RootPath->GetNumProperties(); Index++)
669       Объявляет — const FPropertyInfo& PropInfo = RootPath->GetPropertyInfo( Index );
671       Если ( PropInfo.ArrayIndex != INDEX_NONE )
673         Объявляет — FFormatNamedArguments Args;
674         Вызывает Args.Add(TEXT("ArrayIndex"), PropInfo.ArrayIndex)
675         Вызывает BreadcrumbTrail->PushCrumb(FText::Format(LOCTEXT("ArrayIndexWrapper", "[{ArrayIndex}]"), Args), Index)
677       Иначе
679         Вызывает BreadcrumbTrail->PushCrumb( FText::FromName(PropInfo.Property->GetFName()), Index )
```

<a id="sym-1083026"></a>

## SPropertyTable::OnCrumbClicked

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 686 · function

```
void SPropertyTable::OnCrumbClicked(const int32 & Item)
```

AST · строки 686–701

```
688 Вызывает ClearSelection()
690 Объявляет — const TSharedRef< FPropertyPath > RootPath = Table->GetRootPath();
691 Объявляет — const int32 AmountToTrimRoot = ( RootPath->GetNumProperties() - 1 ) - Item;
693 Если ( Item == INDEX_NONE )
695   Вызывает Table->SetRootPath( RootPath->TrimPath( RootPath->GetNumProperties() ) )
697 Иначе
697   Если ( AmountToTrimRoot > 0 )
699     Вызывает Table->SetRootPath( RootPath->TrimPath( AmountToTrimRoot ) )
```

<a id="sym-1083027"></a>

## SPropertyTable::GetCrumbMenuContent

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 703 · function

```
TSharedRef<SWidget> SPropertyTable::GetCrumbMenuContent(const int32 & Item)
```

AST · строки 703–750

```
705 Объявляет — TSharedRef< FPropertyPath > RootPath = Table->GetRootPath();
706 Если ( Item == INDEX_NONE )
708   Записывает в RootPath значение RootPath->TrimPath( RootPath->GetNumProperties() )
710 Иначе
712   Записывает в RootPath значение RootPath->TrimPath( ( RootPath->GetNumProperties() - 1 ) - Item )
715 Объявляет — TArray< FPropertyInfo > PathExtensions = Table->GetPossibleExtensionsForPath( RootPath );
717 Объявляет — TMultiMap< UStruct*, FPropertyInfo > TypeToProperties;
719 Цикл — for( auto ExtensionIter = PathExtensions.CreateIterator(); ExtensionIter; ++ExtensionIter )
721   Объявляет — const FPropertyInfo& Extension = *ExtensionIter;
722   Если (FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(Extension.Property->GetOwnerStruct(), Extension.Property->GetFName()))
724     Вызывает TypeToProperties.Add( Extension.Property->GetOwnerStruct(), Extension )
728 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
730 Объявляет — TArray< UStruct* > Types;
731 Вызывает TypeToProperties.GetKeys( /*OUT*/ Types )
733 Цикл — for( auto TypeIter = Types.CreateConstIterator(); TypeIter; ++TypeIter )
735   Вызывает MenuBuilder.BeginSection("PropertyTableCrumb", FText::FromName( (*TypeIter)->GetFName() ) )
737   Цикл — for( auto ExtensionIter = TypeToProperties.CreateConstKeyIterator( *TypeIter ); ExtensionIter; ++ExtensionIter )
739     Объявляет — const FPropertyInfo& PropInfo = ExtensionIter.Value();
740     Объявляет — const TWeakFieldPtr< const FProperty > Property = PropInfo.Property;
741     Объявляет — const FText PropName = FText::FromString( UEditorEngine::GetFriendlyName(Property.Get()) );
742     Вызывает MenuBuilder.AddMenuEntry( PropName, PropName, FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SPropertyTable::SetRootPath, RootPath->ExtendPath( PropInfo ) ) ) )
745   Вызывает MenuBuilder.EndSection()
749 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1083028"></a>

## SPropertyTable::SetRootPath

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 752 · function

```
void SPropertyTable::SetRootPath(const TSharedRef<FPropertyPath> Path)
```

Передаёт управление Table->SetRootPath с аргументами  Path . Сам вызов записан как отдельная инструкция.

AST · строки 752–755

```
754 Вызывает Table->SetRootPath( Path )
```

<a id="sym-1083029"></a>

## SPropertyTable::Private_UsesSelectorFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 765 · function

```
bool SPropertyTable::Private_UsesSelectorFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 765–768

```
767 Возвращает false
```

<a id="sym-1083030"></a>

## SPropertyTable::Private_HasSelectorFocus

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTable.h, строка 770 · function

```
bool SPropertyTable::Private_HasSelectorFocus(const TSharedRef<IPropertyTableRow> & TheItem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 770–773

```
772 Возвращает false
```

<a id="sym-1083031"></a>

## SPropertyTableCell::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 46 · function

```
void SPropertyTableCell::Construct(const FArguments & InArgs,const TSharedRef<class IPropertyTableCell> & InCell)
```

AST · строки 46–61

```
48 Записывает в Cell значение InCell
49 Записывает в Presenter значение InArgs._Presenter
50 Записывает в Style значение InArgs._Style
53 Записывает в CellBackground значение FAppStyle::GetBrush( Style, ".CellBorder" )
55 Вызывает SetContent( ConstructCellContents() )
57 Вызывает Cell->OnEnteredEditMode().AddSP( this, &SPropertyTableCell::EnteredEditMode )
58 Вызывает Cell->OnExitedEditMode().AddSP( this, &SPropertyTableCell::ExitedEditMode )
60 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SPropertyTableCell::OnCellValueChanged)
```

<a id="sym-1083032"></a>

## SPropertyTableCell::SetContent

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 63 · function

```
void SPropertyTableCell::SetContent(const TSharedRef<SWidget> & NewContents)
```

AST · строки 63–75

```
65 Объявляет — TSharedRef<SWidget> Contents = NewContents;
66 Если (!Cell->IsValid())
68   Записывает в Contents значение ConstructInvalidPropertyWidget()
71 Операция — ChildSlot [ Contents ]
```

<a id="sym-1083033"></a>

## SPropertyTableCell::OnCellValueChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 77 · function

```
void SPropertyTableCell::OnCellValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 77–86

```
79 Если ( Cell->GetObject().Get() == Object )
81   Если ( !Cell->InEditMode() )
83     Вызывает SetContent( ConstructCellContents() )
```

<a id="sym-1083034"></a>

## SPropertyTableCell::ConstructCellContents

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 88 · function

```
TSharedRef<SWidget> SPropertyTableCell::ConstructCellContents()
```

AST · строки 88–111

```
90 Объявляет — TSharedRef< SWidget > CellContents = SNullWidget::NullWidget;
93 Если (!Cell->PassesPermissionList())
95   Возвращает CellContents
98 Если ( Presenter.IsValid() )
100   Если ( Cell->InEditMode() )
102     Записывает в CellContents значение ConstructEditModeCellWidget()
104   Иначе
106     Записывает в CellContents значение Presenter->ConstructDisplayWidget()
110 Возвращает CellContents
```

<a id="sym-1083035"></a>

## SPropertyTableCell::OnAnchorWindowClosed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 113 · function

```
void SPropertyTableCell::OnAnchorWindowClosed(const TSharedRef<SWindow> & WindowClosing)
```

Передаёт управление Cell->ExitEditMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Cell->ExitEditMode()
```

<a id="sym-1083036"></a>

## SPropertyTableCell::EnteredEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 118 · function

```
void SPropertyTableCell::EnteredEditMode()
```

AST · строки 118–125

```
120 Если (Cell->IsValid())
123   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SPropertyTableCell::TriggerEnterEditingMode))
```

<a id="sym-1083037"></a>

## SPropertyTableCell::ExitedEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 127 · function

```
void SPropertyTableCell::ExitedEditMode()
```

AST · строки 127–139

```
129 Если ( Presenter.IsValid() )
131   Вызывает SetContent( Presenter->ConstructDisplayWidget() )
133   Если ( DropDownAnchor.IsValid() )
135     Вызывает FSlateApplication::Get().DismissAllMenus()
136     Записывает в DropDownAnchor значение NULL
```

<a id="sym-1083038"></a>

## SPropertyTableCell::TriggerEnterEditingMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 141 · function

```
EActiveTimerReturnType SPropertyTableCell::TriggerEnterEditingMode(double InCurrentTime,float InDeltaTime)
```

AST · строки 141–163

```
143 Если (Cell->GetTable()->GetCurrentCell() == Cell && Cell->InEditMode())
145   Если (Presenter.IsValid())
147     Вызывает SetContent(ConstructCellContents())
149     Если (DropDownAnchor.IsValid() && Presenter->RequiresDropDown())
151       Вызывает DropDownAnchor->SetIsOpen(true, false)
154     Вызывает FSlateApplication::Get().SetKeyboardFocus(Presenter->WidgetToFocusOnEdit(), EFocusCause::SetDirectly)
156   Иначе
158     Вызывает FSlateApplication::Get().SetKeyboardFocus(ChildSlot.GetChildAt(0), EFocusCause::SetDirectly)
162 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1083039"></a>

## SPropertyTableCell::OnPaint

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 165 · function

```
int32 SPropertyTableCell::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 165–204

```
167 Если ( CellBackground && CellBackground->DrawAs != ESlateBrushDrawType::NoDrawType )
169   Объявляет — const FSlateBrush* Background = CellBackground;
172   Если (Cell->GetRow()->GetTable()->GetCurrentCell() == Cell )
175     Записывает в Background значение FAppStyle::GetBrush( Style, ".CurrentCellBorder" )
177   Иначе
177     Если ( Cell->GetRow()->GetTable()->GetSelectedCells().Contains( Cell.ToSharedRef() ) )
180       Записывает в Background значение FAppStyle::GetBrush( Style, ".SelectedCellBorder" )
184   Если (Cell->InEditMode() && Presenter)
186     Если (const FSlateBrush* PresenterBackground = Presenter->GetEditModeCellBrush())
188       Записывает в Background значение PresenterBackground
193   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Background, ESlateDrawEffect::None, Background->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() )
203 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
```

<a id="sym-1083040"></a>

## SPropertyTableCell::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 206 · function

```
FReply SPropertyTableCell::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 206–212

```
208 Объявляет — const TSharedRef< IPropertyTable > Table = Cell->GetTable();
209 Вызывает Table->SetLastClickedCell( Cell )
211 Возвращает FReply::Unhandled()
```

<a id="sym-1083041"></a>

## SPropertyTableCell::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 214 · function

```
FReply SPropertyTableCell::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 214–220

```
216 Объявляет — const TSharedRef< IPropertyTable > Table = Cell->GetTable();
217 Вызывает Table->SetLastClickedCell( Cell )
219 Возвращает FReply::Unhandled()
```

<a id="sym-1083042"></a>

## SPropertyTableCell::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 222 · function

```
TSharedRef<class SWidget> SPropertyTableCell::ConstructEditModeCellWidget()
```

AST · строки 222–232

```
224 Возвращает SAssignNew( DropDownAnchor, SMenuAnchor ) .Placement( MenuPlacement_ComboBox ) .OnGetMenuContent( this, &SPropertyTableCell::ConstructEditModeDropDownWidget ) .Content() [ Presenter->ConstructEditModeCellWidget() ]
```

<a id="sym-1083043"></a>

## SPropertyTableCell::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 234 · function

```
TSharedRef<class SWidget> SPropertyTableCell::ConstructEditModeDropDownWidget()
```

Возвращает результат Presenter->ConstructEditModeDropDownWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Presenter->ConstructEditModeDropDownWidget()
```

<a id="sym-1083044"></a>

## SPropertyTableCell::ConstructInvalidPropertyWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.cpp, строка 239 · function

```
TSharedRef<SWidget> SPropertyTableCell::ConstructInvalidPropertyWidget()
```

AST · строки 239–256

```
241 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Error")) ] +SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::Red) .Text(NSLOCTEXT("PropertyEditor", "InvalidTableCellProperty", "Failed to retrieve value")) ]
```

<a id="sym-1083045"></a>

## SPropertyTableCell::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 30 · function

```
SPropertyTableCell::SLATE_BEGIN_ARGS(SPropertyTableCell)
```

AST · строки 30–33

```
31 Инициализирует — : _Presenter( NULL ) , _Style( TEXT("PropertyTable") )
33 Пустое тело функции.
```

<a id="sym-1083046"></a>

## SPropertyTableCell::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 34 · function

```
SPropertyTableCell::SLATE_ARGUMENT(TSharedPtr<IPropertyTableCellPresenter>,Presenter)
```

Границы Ctags · строки 34–44

```
44 Пустое тело функции.
```

<a id="sym-1083047"></a>

## SPropertyTableCell::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 46 · prototype

```
void SPropertyTableCell::Construct(const FArguments & InArgs,const TSharedRef<class IPropertyTableCell> & InCell)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083031)

<a id="sym-1083048"></a>

## SPropertyTableCell::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 48 · prototype

```
FReply SPropertyTableCell::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083040)

<a id="sym-1083049"></a>

## SPropertyTableCell::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 50 · prototype

```
FReply SPropertyTableCell::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083041)

<a id="sym-1083050"></a>

## SPropertyTableCell::OnPaint

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 52 · prototype

```
int32 SPropertyTableCell::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083039)

<a id="sym-1083051"></a>

## SPropertyTableCell::ConstructCellContents

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 57 · prototype

```
TSharedRef<SWidget> SPropertyTableCell::ConstructCellContents()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083034)

<a id="sym-1083052"></a>

## SPropertyTableCell::SetContent

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 59 · prototype

```
void SPropertyTableCell::SetContent(const TSharedRef<SWidget> & NewContents)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083032)

<a id="sym-1083053"></a>

## SPropertyTableCell::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 61 · prototype

```
TSharedRef<class SWidget> SPropertyTableCell::ConstructEditModeCellWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083042)

<a id="sym-1083054"></a>

## SPropertyTableCell::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 63 · prototype

```
TSharedRef<class SWidget> SPropertyTableCell::ConstructEditModeDropDownWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083043)

<a id="sym-1083055"></a>

## SPropertyTableCell::ConstructInvalidPropertyWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 65 · prototype

```
TSharedRef<class SWidget> SPropertyTableCell::ConstructInvalidPropertyWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083044)

<a id="sym-1083056"></a>

## SPropertyTableCell::OnAnchorWindowClosed

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 67 · prototype

```
void SPropertyTableCell::OnAnchorWindowClosed(const TSharedRef<SWindow> & WindowClosing)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083035)

<a id="sym-1083057"></a>

## SPropertyTableCell::EnteredEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 69 · prototype

```
void SPropertyTableCell::EnteredEditMode()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083036)

<a id="sym-1083058"></a>

## SPropertyTableCell::ExitedEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 71 · prototype

```
void SPropertyTableCell::ExitedEditMode()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083037)

<a id="sym-1083059"></a>

## SPropertyTableCell::OnCellValueChanged

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 73 · prototype

```
void SPropertyTableCell::OnCellValueChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083033)

<a id="sym-1083060"></a>

## SPropertyTableCell::TriggerEnterEditingMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableCell.h, строка 76 · prototype

```
EActiveTimerReturnType SPropertyTableCell::TriggerEnterEditingMode(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083038)

Комментарий исходника

```
One-off active timer to trigger entering the editing mode
```

<a id="sym-1083061"></a>

## SPropertyTableHeaderRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 25 · function

```
SPropertyTableHeaderRow::SLATE_BEGIN_ARGS(SPropertyTableHeaderRow)
```

AST · строки 25–28

```
26 Инициализирует — : _Style( TEXT("PropertyTable") ) , _Customizations()
28 Пустое тело функции.
```

<a id="sym-1083062"></a>

## SPropertyTableHeaderRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 29 · function

```
SPropertyTableHeaderRow::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 29–55

```
41 Записывает в Style значение InArgs._Style
43 Объявляет — SHeaderRow::FArguments HeaderRowArgs;
44 Вызывает HeaderRowArgs.Style( FAppStyle::Get(), FAppStyle::Join( Style, ".HeaderRow" ) )
45 Вызывает SHeaderRow::Construct( HeaderRowArgs )
47 Записывает в PropertyTable значение InPropertyTable
49 Записывает в ColumnFactory значение MakeShareable( new ColumnWidgetFactory() )
50 Вызывает Customizations.Append( InArgs._Customizations )
52 Вызывает PropertyTable->OnColumnsChanged()->AddSP( this, &SPropertyTableHeaderRow::UpdateColumns )
54 Вызывает UpdateColumns()
```

<a id="sym-1083063"></a>

## SPropertyTableHeaderRow::UpdateColumns

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 57 · function

```
void SPropertyTableHeaderRow::UpdateColumns()
```

AST · строки 57–133

```
59 Вызывает ClearColumns()
61 Объявляет — const TArray< TSharedRef< IPropertyTableColumn > > PropertyTableColumns = PropertyTable->GetColumns();
63 Вызывает ColumnHeaders.Empty()
64 Объявляет — const TSharedRef< IPropertyTable > TableRef = PropertyTable.ToSharedRef();
66 Цикл — for( auto ColumnIter = PropertyTableColumns.CreateConstIterator(); ColumnIter; ++ColumnIter )
68   Объявляет — const TSharedRef< IPropertyTableColumn > Column = *ColumnIter;
70   Если ( !ColumnFactory->Supports( Column ) )
72     Вызывает Column->SetHidden( true )
73     Переходит к следующей итерации — continue;
76   Вызывает Column->SetHidden( false )
77   Объявляет — TSharedRef< SColumnHeader > ColumnHeader = ConstructColumnHeader( Column, TableRef, Style );
78   Объявляет — const FName ColumnId = Column->GetId();
79   Вызывает ColumnHeaders.Add( ColumnId, ColumnHeader )
81   Если ( Column->GetSizeMode() == EPropertyTableColumnSizeMode::Fixed )
83     Вызывает AddColumn( SHeaderRow::Column( ColumnId ) .SortMode( TableRef, &IPropertyTable::GetColumnSortMode, Column ) .HeaderComboVisibility(EHeaderComboVisibility::Never) .SortPriority( TableRef, &IPropertyTable::GetColumnSortPriority, Column) .OnSort( TableRef, &IPropertyTable::SortByColumnWithId ) .MenuContent() [ GenerateColumnMenu( Column ) ] .FixedWidth( Column->GetWidth() ) [ ColumnHeader ] )
99   Иначе
101     Объявляет — TAttribute< EColumnSortMode::Type > SortMode = EColumnSortMode::None;
102     Объявляет — TAttribute< EColumnSortPriority::Type > SortPriority = EColumnSortPriority::Max;
103     Объявляет — FOnSortModeChanged OnSort;
105     Если ( Column->CanSortBy() )
107       Записывает в SortMode значение TAttribute< EColumnSortMode::Type >::Create( TAttribute< EColumnSortMode::Type >::FGetter::CreateSP( TableRef, &IPropertyTable::GetColumnSortMode, Column ) )
108       Записывает в SortPriority значение TAttribute< EColumnSortPriority::Type >::Create(TAttribute< EColumnSortPriority::Type >::FGetter::CreateSP(TableRef, &IPropertyTable::GetColumnSortPriority, Column ) )
109       Записывает в OnSort значение FOnSortModeChanged::CreateSP( TableRef, &IPropertyTable::SortByColumnWithId )
112     Вызывает AddColumn( SHeaderRow::Column( ColumnId ) .SortMode( SortMode ) .HeaderComboVisibility(EHeaderComboVisibility::Never) .SortPriority( SortPriority ) .OnSort( OnSort ) .MenuContent() [ GenerateColumnMenu( Column ) ] .FillWidth( Column, &IPropertyTableColumn::GetWidth ) .OnWidthChanged( Column, &IPropertyTableColumn::SetWidth ) [ ColumnHeader ] )
130   Вызывает Column->OnFrozenStateChanged()->RemoveAll(this)
131   Вызывает Column->OnFrozenStateChanged()->AddSP(this, &SPropertyTableHeaderRow::RegenerateColumnMenu)
```

<a id="sym-1083064"></a>

## SPropertyTableHeaderRow::Find

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 135 · function

```
TSharedPtr<SColumnHeader> SPropertyTableHeaderRow::Find(const FName & ColumnId)
```

AST · строки 135–145

```
137 Объявляет — const TSharedRef< SColumnHeader >* ColumnHeaderView = ColumnHeaders.Find( ColumnId );
139 Если ( ColumnHeaderView == NULL )
141   Возвращает NULL
144 Возвращает *ColumnHeaderView
```

<a id="sym-1083065"></a>

## SPropertyTableHeaderRow::ConstructColumnHeader

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 150 · function

```
TSharedRef<SColumnHeader> SPropertyTableHeaderRow::ConstructColumnHeader(const TSharedRef<class IPropertyTableColumn> & Column,const TSharedRef<class IPropertyTableUtilities> & Utilities,const FName & InStyle)
```

AST · строки 150–165

```
152 Объявляет — TSharedPtr< IPropertyTableCustomColumn > Customization;
154 Цикл — for( auto CustomizationIter = Customizations.CreateIterator(); CustomizationIter; ++CustomizationIter )
156   Объявляет — auto PotentialCustomization = *CustomizationIter;
157   Если ( PotentialCustomization->Supports( Column, Utilities ) )
159     Записывает в Customization значение PotentialCustomization
160     Выходит из ближайшего цикла или switch — break;
164 Возвращает ColumnFactory->CreateColumnHeaderWidget( Column, Utilities, Customization, InStyle )
```

<a id="sym-1083066"></a>

## SPropertyTableHeaderRow::GenerateColumnMenu

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 167 · function

```
TSharedRef<SWidget> SPropertyTableHeaderRow::GenerateColumnMenu(const TSharedRef<IPropertyTableColumn> & Column)
```

AST · строки 167–198

```
169 Если ( Column->IsFrozen() )
171   Возвращает SNullWidget::NullWidget
175 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
176 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, NULL );
179 Объявляет — FUIAction Action( FExecuteAction::CreateSP(SharedThis(this), &SPropertyTableHeaderRow::RemoveColumn, Column), FCanExecuteAction() );
184 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveColumn_Name", "Remove"), LOCTEXT("RemoveColumn_ToolTip", "Removes the column from the table view"), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Button )
188 Объявляет — FUIAction Action( FExecuteAction::CreateSP(SharedThis(this), &SPropertyTableHeaderRow::RemoveAllButThisColumn, Column), FCanExecuteAction() );
193 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("RemoveAllButThisColumn_Name", "Remove All But This"), LOCTEXT("RemoveAllButThisColumn_ToolTip", "Removes all the columns from the table view except this"), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Button)
197 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1083067"></a>

## SPropertyTableHeaderRow::RegenerateColumnMenu

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 200 · function

```
void SPropertyTableHeaderRow::RegenerateColumnMenu(const TSharedRef<IPropertyTableColumn> & Column)
```

Передаёт управление UpdateColumns без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–205

```
204 Вызывает UpdateColumns()
```

<a id="sym-1083068"></a>

## SPropertyTableHeaderRow::RemoveColumn

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 207 · function

```
void SPropertyTableHeaderRow::RemoveColumn(const TSharedRef<IPropertyTableColumn> Column)
```

Передаёт управление PropertyTable->RemoveColumn с аргументами  Column . Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает PropertyTable->RemoveColumn( Column )
```

<a id="sym-1083069"></a>

## SPropertyTableHeaderRow::RemoveAllButThisColumn

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableHeaderRow.h, строка 212 · function

```
void SPropertyTableHeaderRow::RemoveAllButThisColumn(const TSharedRef<IPropertyTableColumn> ColumnToKeep)
```

AST · строки 212–224

```
214 Объявляет — TArray<TSharedRef<IPropertyTableColumn>> ExistingColumns = PropertyTable->GetColumns();
215 Перебор — for (TSharedRef<IPropertyTableColumn> ExistingColumn : ExistingColumns)
217   Если (ExistingColumn->IsFrozen() || ExistingColumn == ColumnToKeep)
219     Переходит к следующей итерации — continue;
222   Вызывает PropertyTable->RemoveColumn(ExistingColumn)
```

<a id="sym-1083070"></a>

## SPropertyTableRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 25 · function

```
SPropertyTableRow::SLATE_BEGIN_ARGS(SPropertyTableRow)
```

AST · строки 25–27

```
26 Инициализирует — : _Style( "PropertyTable" )
27 Пустое тело функции.
```

<a id="sym-1083071"></a>

## SPropertyTableRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 28 · function

```
SPropertyTableRow::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 28–52

```
42 Записывает в Row значение InPropertyTableRow
43 Записывает в HeaderRowWeakPtr значение InPropertyTableHeaderRow
44 Вызывает Row->OnRefresh()->AddSP( this, &SPropertyTableRow::Refresh )
45 Записывает в Style значение InArgs._Style
47 Вызывает SMultiColumnTableRow< TSharedRef< class IPropertyTableRow > >::Construct( FSuperRowType::FArguments() .Style( FAppStyle::Get(), "TableView.AlternatingRow" ) .ShowSelection(false) // We don't show row selection on the property table - each selected cell is invidually shown , InOwnerTableView )
```

<a id="sym-1083072"></a>

## SPropertyTableRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 54 · function

```
FReply SPropertyTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–60

```
56 Записывает в PreviousCurrentCell значение Row->GetTable()->GetCurrentCell()
57 Вызывает Row->GetTable()->SetCurrentCell( nullptr )
59 Возвращает FReply::Unhandled()
```

<a id="sym-1083073"></a>

## SPropertyTableRow::OnMouseButtonUp

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 62 · function

```
FReply SPropertyTableRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 62–149

```
64 Объявляет — FReply Reply = FReply::Unhandled();
66 Объявляет — const TSharedRef< IPropertyTable > Table = Row->GetTable();
67 Объявляет — const EPropertyTableSelectionUnit::Type SelectionUnit = Table->GetSelectionUnit();
69 Вызывает Table->SetCurrentCell( PreviousCurrentCell )
70 Объявляет — const TSharedPtr< IPropertyTableCell > CurrentCell = Table->GetCurrentCell();
71 Объявляет — const TSharedPtr< IPropertyTableCell > LastClickedCell = Table->GetLastClickedCell();
73 Объявляет — TSet< TSharedRef< IPropertyTableCell > > SelectedCells( Table->GetSelectedCells() );
75 Записывает в Reply значение SPropertyTableRowBase::OnMouseButtonUp( MyGeometry, MouseEvent )
77 Если ( SelectionUnit == EPropertyTableSelectionUnit::Cell )
79   Если ( LastClickedCell.IsValid() )
82     Если ( !Row->HasCells() || LastClickedCell->GetRow() != Row || !LastClickedCell->GetColumn()->CanSelectCells() )
84       Вызывает Table->SetLastClickedCell( nullptr )
85       Вызывает Table->SetCurrentCell( nullptr )
87     Иначе
89       Если ( CurrentCell.IsValid() && LastClickedCell == CurrentCell && !MouseEvent.IsControlDown())
92         Вызывает Table->GetLastClickedCell()->EnterEditMode()
94       Иначе
94         Если ( MouseEvent.IsShiftDown() && CurrentCell.IsValid() && LastClickedCell != CurrentCell )
96           Объявляет — const int32 LastClickedRowIndex = Table->GetRows().Find( LastClickedCell->GetRow() );
97           Объявляет — const int32 CurrentRowIndex = Table->GetRows().Find( CurrentCell->GetRow() );
99           Объявляет — const int32 TopMostRowIndex = LastClickedRowIndex < CurrentRowIndex ? LastClickedRowIndex : CurrentRowIndex;
100           Объявляет — const int32 BottomMostRowIndex = LastClickedRowIndex > CurrentRowIndex ? LastClickedRowIndex : CurrentRowIndex;
102           Объявляет — const int32 LastClickedColumnIndex = Table->GetColumns().Find( LastClickedCell->GetColumn() );
103           Объявляет — const int32 CurrentColumnIndex = Table->GetColumns().Find( CurrentCell->GetColumn() );
105           Объявляет — const int32 LeftMostColumnIndex = LastClickedColumnIndex < CurrentColumnIndex ? LastClickedColumnIndex : CurrentColumnIndex;
106           Объявляет — const int32 RightMostColumnIndex = LastClickedColumnIndex > CurrentColumnIndex ? LastClickedColumnIndex : CurrentColumnIndex;
108           Объявляет — const TSharedRef< IPropertyTableCell > StartingCell = Table->GetColumns()[ LeftMostColumnIndex ]->GetCell( Table->GetRows()[ TopMostRowIndex ] );
109           Объявляет — const TSharedRef< IPropertyTableCell > EndingCell = Table->GetColumns()[ RightMostColumnIndex ]->GetCell( Table->GetRows()[ BottomMostRowIndex ] );
111           Вызывает Table->SelectCellRange( StartingCell, EndingCell )
112           Вызывает Table->SetCurrentCell( CurrentCell )
114         Иначе
114           Если (MouseEvent.IsControlDown())
116             Если (SelectedCells.Contains(LastClickedCell.ToSharedRef()))
118               Вызывает SelectedCells.Remove(LastClickedCell.ToSharedRef())
119               Вызывает Table->SetCurrentCell(nullptr)
121             Иначе
123               Вызывает SelectedCells.Add(LastClickedCell.ToSharedRef())
124               Вызывает Table->SetCurrentCell(LastClickedCell)
127             Вызывает Table->SetSelectedCells(SelectedCells)
129           Иначе
131             Вызывает SelectedCells.Empty()
132             Вызывает SelectedCells.Add( LastClickedCell.ToSharedRef() )
134             Вызывает Table->SetSelectedCells( SelectedCells )
135             Вызывает Table->SetCurrentCell( LastClickedCell )
140 Иначе
140   Если ( SelectionUnit == EPropertyTableSelectionUnit::Row )
142     Если ( !Table->GetSelectedRows().Contains( Row.ToSharedRef() ) )
144       Вызывает Table->SetCurrentCell( nullptr )
148 Возвращает Reply
```

<a id="sym-1083074"></a>

## SPropertyTableRow::Tick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 151 · function

```
void SPropertyTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление Row->Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает Row->Tick()
```

<a id="sym-1083075"></a>

## SPropertyTableRow::Refresh

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 159 · function

```
void SPropertyTableRow::Refresh()
```

AST · строки 159–163

```
161 Вызывает ClearCellCache()
162 Вызывает GenerateColumns( HeaderRowWeakPtr.Pin().ToSharedRef() )
```

<a id="sym-1083076"></a>

## SPropertyTableRow::GenerateWidgetForColumn

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SPropertyTableRow.h, строка 165 · function

```
TSharedRef<SWidget> SPropertyTableRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 165–183

```
167 Объявляет — TSharedPtr< SPropertyTableHeaderRow > PropertyTableHeaderRow = HeaderRowWeakPtr.Pin();
168 Если ( !PropertyTableHeaderRow.IsValid() )
170   Возвращает SNullWidget::NullWidget
173 Объявляет — TSharedPtr< SColumnHeader > ColumnHeader = PropertyTableHeaderRow->Find( ColumnId );
175 Если ( !ColumnHeader.IsValid() )
177   Возвращает SNew( STextBlock ).Text( NSLOCTEXT("PropertyTable", "UnknownColumnId", "ERROR INVALID COLUMN ID") )
180 Объявляет — TSharedRef< SWidget > CellWidget = ColumnHeader->GenerateCell( Row.ToSharedRef() );
182 Возвращает CellWidget
```

<a id="sym-1083077"></a>

## SRowHeaderCell::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 23 · function

```
SRowHeaderCell::SLATE_BEGIN_ARGS(SRowHeaderCell)
```

AST · строки 23–25

```
24 Инициализирует — : _Style( TEXT("PropertyTable") )
25 Пустое тело функции.
```

<a id="sym-1083078"></a>

## SRowHeaderCell::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 26 · function

```
SRowHeaderCell::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 26–82

```
37 Записывает в Style значение InArgs._Style
38 Записывает в Cell значение InCell
41 Записывает в CellBackground значение FAppStyle::GetBrush( Style, ".CellBorder" )
43 Объявляет — TArray< EPropertyButton::Type > RequiredButtons;
44 Если ( PropertyEditor.IsValid() )
46   Вызывает PropertyEditorHelpers::GetRequiredPropertyButtons( PropertyEditor->GetPropertyNode(), RequiredButtons )
49 Объявляет — TSharedRef< SWidget > Content = SNew(SImage) .Image( FAppStyle::GetBrush("Icons.DirtyBadge") ) .DesiredSizeOverride(FVector2D{ 16.0f }) .ColorAndOpacity(FSlateColor::UseForeground()) .Visibility( this, &SRowHeaderCell::GetDirtyImageVisibility );
56 Если ( RequiredButtons.Contains( EPropertyButton::Insert_Delete_Duplicate ) )
58   Записывает в Editor значение PropertyEditor
59   Записывает в Content значение SNew( SOverlay ) +SOverlay::Slot() [ Content ] +SOverlay::Slot() [ PropertyEditorHelpers::MakePropertyButton( EPropertyButton::Insert_Delete_Duplicate, PropertyEditor.ToSharedRef() ) ]
72 Операция — ChildSlot [ SNew( SBox ) .HeightOverride( 20.0f ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Content ] ]
```

<a id="sym-1083079"></a>

## SRowHeaderCell::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 84 · function

```
FReply SRowHeaderCell::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 84–90

```
86 Объявляет — const TSharedRef< IPropertyTable > Table = Cell->GetTable();
87 Вызывает Table->SetLastClickedCell( Cell )
89 Возвращает FReply::Unhandled()
```

<a id="sym-1083080"></a>

## SRowHeaderCell::OnMouseButtonDoubleClick

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 92 · function

```
FReply SRowHeaderCell::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 92–98

```
94 Объявляет — const TSharedRef< IPropertyTable > Table = Cell->GetTable();
95 Вызывает Table->SetLastClickedCell( Cell )
97 Возвращает FReply::Unhandled()
```

<a id="sym-1083081"></a>

## SRowHeaderCell::OnPaint

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 100 · function

```
int32 SRowHeaderCell::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 100–115

```
102 Если ( CellBackground && CellBackground->DrawAs != ESlateBrushDrawType::NoDrawType )
104   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), CellBackground, ESlateDrawEffect::None, CellBackground->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() )
114 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled )
```

<a id="sym-1083082"></a>

## SRowHeaderCell::GetBorder

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 121 · function

```
const FSlateBrush * SRowHeaderCell::GetBorder() const
```

Возвращает результат FAppStyle::GetBrush с аргументами  Style, ".RowHeader.Background" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FAppStyle::GetBrush( Style, ".RowHeader.Background" )
```

<a id="sym-1083083"></a>

## SRowHeaderCell::GetDirtyImageVisibility

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderCell.h, строка 126 · function

```
EVisibility SRowHeaderCell::GetDirtyImageVisibility() const
```

AST · строки 126–137

```
128 Объявляет — const TWeakObjectPtr< UObject > Object = Cell->GetObject();
130 Если ( !Object.IsValid() )
132   Возвращает EVisibility::Hidden
135 Объявляет — UPackage* Package = Object->GetOutermost();
136 Возвращает Package != NULL && Package->IsDirty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1083084"></a>

## SRowHeaderColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderColumnHeader.h, строка 17 · function

```
SRowHeaderColumnHeader::SLATE_BEGIN_ARGS(SRowHeaderColumnHeader)
```

AST · строки 17–19

```
18 Инициализирует — : _Style( TEXT("PropertyTable") )
19 Пустое тело функции.
```

<a id="sym-1083085"></a>

## SRowHeaderColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderColumnHeader.h, строка 20 · prototype

```
SRowHeaderColumnHeader::SLATE_ARGUMENT(FName,Style)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1083086"></a>

## SRowHeaderColumnHeader::Construct

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderColumnHeader.h, строка 31 · function

```
void SRowHeaderColumnHeader::Construct(const FArguments & InArgs,const TSharedRef<class IPropertyTableColumn> & InPropertyTableColumn,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities)
```

AST · строки 31–47

```
33 Записывает в Style значение InArgs._Style
35 Объявляет — SColumnHeader::FArguments ColumnArgs;
36 Вызывает ColumnArgs.Style( Style )
38 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
40 Операция — ChildSlot [ SNew( SImage ) .DesiredSizeOverride(FVector2D{16.0f}) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Save")) ]
```

<a id="sym-1083087"></a>

## SRowHeaderColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/SRowHeaderColumnHeader.h, строка 49 · function

```
TSharedRef<SWidget> SRowHeaderColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 49–62

```
51 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
52 Объявляет — TSharedPtr< FPropertyNode > Node = Cell->GetNode();
54 Объявляет — TSharedPtr< FPropertyEditor > Editor;
55 Если ( Node.IsValid() )
57   Записывает в Editor значение FPropertyEditor::Create( Node.ToSharedRef(), Utilities.ToSharedRef() )
60 Возвращает SNew( SRowHeaderCell, Cell, Editor ) .Style( Style )
```

<a id="sym-1083088"></a>

## STextColumnHeader::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/STextColumnHeader.h, строка 17 · function

```
STextColumnHeader::SLATE_BEGIN_ARGS(STextColumnHeader)
```

AST · строки 17–19

```
18 Инициализирует — : _Style( TEXT("PropertyTable") )
19 Пустое тело функции.
```

<a id="sym-1083089"></a>

## STextColumnHeader::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/STextColumnHeader.h, строка 20 · function

```
STextColumnHeader::SLATE_ARGUMENT(FName,Style)
```

Границы Ctags · строки 20–39

```
32 Записывает в Style значение InArgs._Style
34 Объявляет — SColumnHeader::FArguments ColumnArgs;
35 Вызывает ColumnArgs.Style( Style )
36 Вызывает ColumnArgs.Customization( InArgs._Customization )
38 Вызывает SColumnHeader::Construct( ColumnArgs, InPropertyTableColumn, InPropertyUtilities )
```

<a id="sym-1083090"></a>

## STextColumnHeader::GenerateCell

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/STextColumnHeader.h, строка 41 · function

```
TSharedRef<SWidget> STextColumnHeader::GenerateCell(const TSharedRef<class IPropertyTableRow> & PropertyTableRow)
```

AST · строки 41–61

```
43 Объявляет — TSharedRef< IPropertyTableCell > Cell = Column->GetCell( PropertyTableRow );
45 Объявляет — TSharedPtr< IPropertyTableCellPresenter > CellPresenter( NULL );
47 Если ( Customization.IsValid() )
49   Записывает в CellPresenter значение Customization->CreateCellPresenter( Cell, Utilities.ToSharedRef(), Style )
52 Если ( !CellPresenter.IsValid() && Cell->IsBound() )
54   Объявляет — TSharedRef< FPropertyEditor > PropertyEditor = FPropertyEditor::Create( Cell->GetNode().ToSharedRef(), Utilities.ToSharedRef() );
55   Записывает в CellPresenter значение MakeShareable( new FTextPropertyTableCellPresenter( PropertyEditor, Utilities.ToSharedRef(), FAppStyle::GetFontStyle( PropertyTableConstants::NormalFontStyle ), Cell ) )
58 Возвращает SNew( SPropertyTableCell, Cell ) .Presenter( CellPresenter ) .Style( Style )
```

<a id="sym-1083091"></a>

## FTextPropertyTableCellPresenter::FTextPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 25 · function

```
FTextPropertyTableCellPresenter::FTextPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities,FSlateFontInfo InFont,const TSharedPtr<IPropertyTableCell> & InCell)
```

AST · строки 25–34

```
26 Инициализирует — : PropertyWidget( NULL ) , PropertyEditor( InPropertyEditor ) , PropertyUtilities( InPropertyUtilities ) , Cell(InCell) , HasReadOnlyEditingWidget( false ) , Font(InFont)
33 Записывает в HasReadOnlyEditingWidget значение CalculateIfUsingReadOnlyEditingWidget()
```

<a id="sym-1083092"></a>

## FTextPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 36 · function

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::ConstructDisplayWidget()
```

AST · строки 36–63

```
38 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth( 1.0 ) .VAlign( VAlign_Center ) .Padding( FMargin( 2, 0, 0, 0 ) ) [ SNew( STextBlock ) .Text( PropertyEditor->GetValueAsText() ) .ColorAndOpacity(this, &FTextPropertyTableCellPresenter::GetTextForegroundColor) .ToolTipText( PropertyEditor->GetToolTipText() ) .Font( Font ) ];
51 Если (!PropertyEditor->GetPropertyHandle()->HasMetaData(TEXT("NoResetToDefault")))
53   Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 2, 0)) [ SNew(SResetToDefaultPropertyEditor, PropertyEditor->GetPropertyHandle()) ]
62 Возвращает HorizontalBox
```

<a id="sym-1083093"></a>

## FTextPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 65 · function

```
bool FTextPropertyTableCellPresenter::RequiresDropDown()
```

AST · строки 65–71

```
68 Объявляет — TArray<EPropertyButton::Type> OutRequiredButtons;
69 Вызывает PropertyEditorHelpers::GetRequiredPropertyButtons( PropertyEditor->GetPropertyNode(), OutRequiredButtons )
70 Возвращает OutRequiredButtons.Num() > 0
```

<a id="sym-1083094"></a>

## FTextPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 73 · function

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

AST · строки 73–105

```
75 Объявляет — TSharedRef< SWidget > Result = SNullWidget::NullWidget;
77 Объявляет — TArray< TSharedRef<SWidget> > RequiredButtons;
78 Вызывает PropertyEditorHelpers::MakeRequiredPropertyButtons( PropertyEditor, /*OUT*/RequiredButtons )
80 Если ( RequiredButtons.Num() > 0 )
82   Объявляет — TSharedPtr< SHorizontalBox > ButtonBox;
83   Записывает в Result значение SNew( SBorder ) .BorderImage(FAppStyle::GetBrush("PropertyTable.Cell.DropDown.Background")) .Padding( 0 ) .Content() [ SAssignNew( ButtonBox, SHorizontalBox ) ]
91   Цикл — for( int32 ButtonIndex = 0; ButtonIndex < RequiredButtons.Num(); ++ButtonIndex )
93     Операция — ButtonBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding( 2.0f, 1.0f ) [ RequiredButtons[ButtonIndex] ]
104 Возвращает Result
```

<a id="sym-1083095"></a>

## FTextPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 107 · function

```
TSharedRef<SWidget> FTextPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

AST · строки 107–203

```
109 Записывает в HasReadOnlyEditingWidget значение false
110 Объявляет — const FProperty* const Property = PropertyEditor->GetProperty();
112 Если ( Property )
115   Если ( SPropertyEditorNumeric<float>::Supports(PropertyEditor) )
117     Записывает в PropertyWidget значение SNew( SPropertyEditorNumeric<float>, PropertyEditor ) .Font( Font )
120   Иначе
120     Если (SPropertyEditorNumeric<int8>::Supports(PropertyEditor))
122       Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<int8>, PropertyEditor) .Font(Font)
125     Иначе
125       Если (SPropertyEditorNumeric<int16>::Supports(PropertyEditor))
127         Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<int16>, PropertyEditor) .Font(Font)
130       Иначе
130         Если ( SPropertyEditorNumeric<int32>::Supports(PropertyEditor) )
132           Записывает в PropertyWidget значение SNew( SPropertyEditorNumeric<int32>, PropertyEditor ) .Font( Font )
135         Иначе
135           Если (SPropertyEditorNumeric<int64>::Supports(PropertyEditor))
137             Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<int64>, PropertyEditor) .Font(Font)
140           Иначе
140             Если ( SPropertyEditorNumeric<uint8>::Supports(PropertyEditor) )
142               Записывает в PropertyWidget значение SNew( SPropertyEditorNumeric<uint8>, PropertyEditor ) .Font( Font )
145             Иначе
145               Если (SPropertyEditorNumeric<uint16>::Supports(PropertyEditor))
147                 Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<uint16>, PropertyEditor) .Font(Font)
150               Иначе
150                 Если (SPropertyEditorNumeric<uint32>::Supports(PropertyEditor))
152                   Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<uint32>, PropertyEditor) .Font(Font)
155                 Иначе
155                   Если (SPropertyEditorNumeric<uint64>::Supports(PropertyEditor))
157                     Записывает в PropertyWidget значение SNew(SPropertyEditorNumeric<uint64>, PropertyEditor) .Font(Font)
160                   Иначе
160                     Если ( SPropertyEditorCombo::Supports(PropertyEditor) )
162                       Объявляет — FPropertyComboBoxArgs ComboArgs;
163                       Записывает в ComboArgs.Font значение Font
165                       Записывает в PropertyWidget значение SNew( SPropertyEditorCombo, PropertyEditor ) .ComboArgs( ComboArgs )
168                     Иначе
168                       Если ( SPropertyEditorEditInline::Supports(PropertyEditor) )
170                         Записывает в PropertyWidget значение SNew( SPropertyEditorEditInline, PropertyEditor ) .Font( Font )
173                       Иначе
173                         Если ( SPropertyEditorText::Supports(PropertyEditor) )
175                           Записывает в PropertyWidget значение SNew( SPropertyEditorText, PropertyEditor ) .Font( Font )
178                         Иначе
178                           Если ( SPropertyEditorBool::Supports(PropertyEditor) )
180                             Записывает в PropertyWidget значение SNew( SPropertyEditorBool, PropertyEditor )
182                           Иначе
182                             Если ( SPropertyEditorColor::Supports(PropertyEditor) )
184                               Записывает в PropertyWidget значение SNew( SPropertyEditorColor, PropertyEditor, PropertyUtilities )
186                             Иначе
186                               Если ( SPropertyEditorDateTime::Supports(PropertyEditor) )
188                                 Записывает в PropertyWidget значение SNew( SPropertyEditorDateTime, PropertyEditor ) .Font( Font )
193 Если ( !PropertyWidget.IsValid() )
195   Записывает в PropertyWidget значение SNew( SPropertyEditor, PropertyEditor ) .Font( Font )
197   Записывает в HasReadOnlyEditingWidget значение true
200 Вызывает PropertyWidget->SetToolTipText( PropertyEditor->GetToolTipText() )
202 Возвращает PropertyWidget.ToSharedRef()
```

<a id="sym-1083096"></a>

## FTextPropertyTableCellPresenter::CalculateIfUsingReadOnlyEditingWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 205 · function

```
bool FTextPropertyTableCellPresenter::CalculateIfUsingReadOnlyEditingWidget() const
```

AST · строки 205–227

```
207 Объявляет — const FProperty* const Property = PropertyEditor->GetProperty();
209 Если ( Property )
212   Если (SPropertyEditorNumeric<float>::Supports(PropertyEditor) || SPropertyEditorNumeric<int32>::Supports(PropertyEditor) || SPropertyEditorNumeric<uint8>::Supports(PropertyEditor) || SPropertyEditorCombo::Supports(PropertyEditor) || SPropertyEditorEditInline::Supports(PropertyEditor) || SPropertyEditorText::Supports(PropertyEditor) || SPropertyEditorBool::Supports(PropertyEditor) || SPropertyEditorColor::Supports(PropertyEditor) || SPropertyEditorDateTime::Supports(PropertyEditor))
222     Возвращает false
226 Возвращает true
```

<a id="sym-1083097"></a>

## FTextPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 229 · function

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

Возвращает результат PropertyWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает PropertyWidget.ToSharedRef()
```

<a id="sym-1083098"></a>

## FTextPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 234 · function

```
FString FTextPropertyTableCellPresenter::GetValueAsString()
```

Возвращает результат PropertyEditor->GetValueAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает PropertyEditor->GetValueAsString()
```

<a id="sym-1083099"></a>

## FTextPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 239 · function

```
FText FTextPropertyTableCellPresenter::GetValueAsText()
```

Возвращает результат PropertyEditor->GetValueAsText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает PropertyEditor->GetValueAsText()
```

<a id="sym-1083100"></a>

## FTextPropertyTableCellPresenter::GetTextForegroundColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.cpp, строка 244 · function

```
FSlateColor FTextPropertyTableCellPresenter::GetTextForegroundColor() const
```

AST · строки 244–252

```
246 Если (Cell && Cell->GetTable()->GetSelectedCells().Contains( Cell.ToSharedRef() ))
248   Возвращает FStyleColors::White
251 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1083101"></a>

## FTextPropertyTableCellPresenter::FTextPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 17 · prototype

```
FTextPropertyTableCellPresenter::FTextPropertyTableCellPresenter(const TSharedRef<class FPropertyEditor> & InPropertyEditor,const TSharedRef<class IPropertyTableUtilities> & InPropertyUtilities,FSlateFontInfo InFont=FAppStyle::GetFontStyle (PropertyTableConstants::NormalFontStyle),const TSharedPtr<IPropertyTableCell> & InCell=nullptr)
```

[Разбор связанной реализации](symbols-1084.md#sym-1083091)

<a id="sym-1083102"></a>

## FTextPropertyTableCellPresenter::~FTextPropertyTableCellPresenter

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 19 · prototype

```
FTextPropertyTableCellPresenter::~FTextPropertyTableCellPresenter()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083103"></a>

## FTextPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 21 · prototype

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::ConstructDisplayWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083092)

<a id="sym-1083104"></a>

## FTextPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 23 · prototype

```
bool FTextPropertyTableCellPresenter::RequiresDropDown()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083093)

<a id="sym-1083105"></a>

## FTextPropertyTableCellPresenter::GetEditModeCellBrush

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 25 · function

```
const FSlateBrush * FTextPropertyTableCellPresenter::GetEditModeCellBrush()
```

Возвращает результат FAppStyle::GetBrush с аргументами "NoBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FAppStyle::GetBrush("NoBrush")
```

<a id="sym-1083106"></a>

## FTextPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 27 · prototype

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083095)

<a id="sym-1083107"></a>

## FTextPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 29 · prototype

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083094)

<a id="sym-1083108"></a>

## FTextPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 31 · prototype

```
TSharedRef<class SWidget> FTextPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083097)

<a id="sym-1083109"></a>

## FTextPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 33 · prototype

```
FString FTextPropertyTableCellPresenter::GetValueAsString()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083098)

<a id="sym-1083110"></a>

## FTextPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 35 · prototype

```
FText FTextPropertyTableCellPresenter::GetValueAsText()
```

[Разбор связанной реализации](symbols-1084.md#sym-1083099)

<a id="sym-1083111"></a>

## FTextPropertyTableCellPresenter::HasReadOnlyEditMode

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 37 · function

```
bool FTextPropertyTableCellPresenter::HasReadOnlyEditMode()
```

AST · строки 37–37

```
37 Возвращает HasReadOnlyEditingWidget
```

<a id="sym-1083112"></a>

## FTextPropertyTableCellPresenter::CalculateIfUsingReadOnlyEditingWidget

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 42 · prototype

```
bool FTextPropertyTableCellPresenter::CalculateIfUsingReadOnlyEditingWidget() const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083096)

<a id="sym-1083113"></a>

## FTextPropertyTableCellPresenter::GetTextForegroundColor

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTable/TextPropertyTableCellPresenter.h, строка 44 · prototype

```
FSlateColor FTextPropertyTableCellPresenter::GetTextForegroundColor() const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083100)

<a id="sym-1083114"></a>

## SPropertyTreeCategoryRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 21 · function

```
SPropertyTreeCategoryRow::SLATE_BEGIN_ARGS(SPropertyTreeCategoryRow)
```

AST · строки 21–23

```
22 Инициализирует — : _DisplayName()
23 Пустое тело функции.
```

<a id="sym-1083115"></a>

## SPropertyTreeCategoryRow::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 24 · function

```
SPropertyTreeCategoryRow::SLATE_ARGUMENT(FText,DisplayName)
```

Границы Ctags · строки 24–40

```
31 Вызывает STableRow< TSharedPtr< class FPropertyNode* > >::Construct( STableRow< TSharedPtr< class FPropertyNode* > >::FArguments() .Padding(3.0f) [ SNew( STextBlock ) .Text( InArgs._DisplayName ) .Font( FAppStyle::GetFontStyle( PropertyEditorConstants::CategoryFontStyle ) ) ] , InOwnerTable )
```

<a id="sym-1083116"></a>

## SPropertyTreeCategoryRow::ConstructChildren

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 43 · function

```
void SPropertyTreeCategoryRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 43–94

```
45 Записывает в this->Content значение InContent
46 Записывает в InnerContentSlot значение nullptr
48 Объявляет — SHorizontalBox::FSlot* InnerContentSlotNativePtr = nullptr;
50 Операция — this->ChildSlot [ // This border determines how far the category header will be indented based on its hierarchy SNew(SBorder) .Padding(this, &SPropertyTreeCategoryRow::GetBorderPadding) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ // This border draws a grind line after the header for when two headers are next to each other SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(FMargin(0,0,0,1)) [ // This border is what contains the actual category row color and contents SNew(SBorder) .BorderImage(this, &SPropertyTreeCategoryRow::GetInnerBackgroundImage) .Padding(FMargin(5,1,5,0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) .Padding(FMargin(4, 0, 0, 0)) [ SAssignNew(ExpanderArrowWidget, SExpanderArrow, SharedThis(this) ) .StyleSet(ExpanderStyleSet) // We set the indent amount to 0 as we indent the widget ourselves so that we can also indent the border around it .IndentAmount(0) ] + SHorizontalBox::Slot() .FillWidth(1) .Expose( InnerContentSlotNativePtr ) .Padding( InPadding ) [ InContent ] ] ] ] ]
93 Записывает в InnerContentSlot значение InnerContentSlotNativePtr
```

<a id="sym-1083117"></a>

## SPropertyTreeCategoryRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 97 · function

```
FReply SPropertyTreeCategoryRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 97–105

```
99 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
101   Вызывает ToggleExpansion()
104 Возвращает STableRow< TSharedPtr< class FPropertyNode* > >::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1083118"></a>

## SPropertyTreeCategoryRow::GetInnerBackgroundImage

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 109 · function

```
const FSlateBrush * SPropertyTreeCategoryRow::GetInnerBackgroundImage() const
```

AST · строки 109–117

```
111 Если (IsHovered())
113   Возвращает FAppStyle::GetBrush("Brushes.Dropdown")
116 Возвращает FAppStyle::GetBrush("Brushes.Header")
```

<a id="sym-1083119"></a>

## SPropertyTreeCategoryRow::GetBorderPadding

Source/Editor/PropertyEditor/Private/UserInterface/PropertyTree/SPropertyTreeCategoryRow.h, строка 120 · function

```
FMargin SPropertyTreeCategoryRow::GetBorderPadding() const
```

AST · строки 120–125

```
122 Объявляет — const int32 NestingDepth = GetIndentLevel();
123 Объявляет — const float Indent = 20.0f;
124 Возвращает FMargin( NestingDepth * Indent, 0,0,0 )
```

<a id="sym-1083120"></a>

## SOverrideWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 21 · function

```
SOverrideWidget::SLATE_BEGIN_ARGS(SOverrideWidget)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1083121"></a>

## SOverrideWidget::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 23 · function

```
SOverrideWidget::SLATE_ARGUMENT(const FSlateBrush *,Image)
```

Границы Ctags · строки 23–32

```
31 Возвращает IsHovered() ? HoveredImage : Image
```

<a id="sym-1083122"></a>

## SOverrideWidget::GetColor

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 34 · function

```
FSlateColor SOverrideWidget::GetColor() const
```

AST · строки 34–37

```
36 Возвращает IsHovered() ? FStyleColors::White : FStyleColors::Foreground
```

<a id="sym-1083123"></a>

## SOverrideWidget::HandleClick

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 39 · function

```
FReply SOverrideWidget::HandleClick()
```

AST · строки 39–55

```
42 Если (OnGetMenuContent.IsBound())
44   Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), OnGetMenuContent.Execute(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup))
51   Возвращает FReply::Handled()
54 Возвращает FReply::Unhandled()
```

<a id="sym-1083124"></a>

## SOverrideWidget::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 58 · function

```
FReply SOverrideWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 58–66

```
60 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
62   Возвращает FReply::Unhandled()
65 Возвращает HandleClick()
```

<a id="sym-1083125"></a>

## SOverrideWidget::Construct

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 69 · function

```
void SOverrideWidget::Construct(const FArguments & InArgs)
```

AST · строки 69–80

```
71 Записывает в Image значение InArgs._Image
72 Записывает в HoveredImage значение InArgs._HoveredImage
73 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
75 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &SOverrideWidget::GetColor) .Image(this, &SOverrideWidget::GetBrush) )
```

<a id="sym-1083126"></a>

## FOverridesComboButtonBuilder::FOverridesComboButtonBuilder

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 89 · function

```
FOverridesComboButtonBuilder::FOverridesComboButtonBuilder(TSharedRef<FDetailsDisplayManager> InDetailsDisplayManager,bool bInIsCategoryOverridesComboButton,TWeakObjectPtr<UObject> InObject)
```

AST · строки 89–99

```
92 Инициализирует — : FPropertyUpdatedWidgetBuilder(), DisplayManager(InDetailsDisplayManager), bIsCategoryOverridesComboButton(bInIsCategoryOverridesComboButton), Object(InObject), EditPropertyChain(nullptr)
98 Пустое тело функции.
```

<a id="sym-1083127"></a>

## FOverridesComboButtonBuilder::Set_OnGetContent

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 101 · function

```
FOverridesComboButtonBuilder & FOverridesComboButtonBuilder::Set_OnGetContent(FOnGetContent InOnGetContent)
```

Границы Ctags · строки 101–106

```
103 Вызывает OnGetContent.Unbind()
104 Записывает в OnGetContent значение InOnGetContent
105 Возвращает *this
```

<a id="sym-1083128"></a>

## FOverridesComboButtonBuilder::GenerateWidget

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 108 · function

```
TSharedPtr<SWidget> FOverridesComboButtonBuilder::GenerateWidget()
```

AST · строки 108–145

```
110 Объявляет — const TArray< TSharedRef< const FOverridesWidgetStyleKey >> OverridesWidgetKeys = FOverridesWidgetStyleKeys::GetKeys();
112 Если (!Object.IsValid() || OverridesWidgetKeys.IsEmpty())
114   Возвращает SNullWidget::NullWidget
117 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox).Visibility(IsVisible);
119 Перебор — for (const TSharedRef< const FOverridesWidgetStyleKey >& Key : OverridesWidgetKeys )
121   Если (Key->bCanBeVisible)
123     Операция — Box->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SOverrideWidget) .Image(&Key->GetConstStyleBrush()) .HoveredImage(&Key->GetConstStyleBrushHovered()) .Visibility(Key->GetVisibilityAttribute(EditPropertyChain, Object)) .ToolTipText(Key->GetToolTipText(bIsCategory)) .OnGetMenuContent(OnGetContent) ]
139 Возвращает SNew(SBox) .WidthOverride(20.0f) .HeightOverride(20.0f) [ Box ]
```

<a id="sym-1083129"></a>

## FOverridesComboButtonBuilder::operator *

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 147 · function

```
TSharedRef<SWidget> FOverridesComboButtonBuilder::operator *()
```

AST · строки 147–150

```
149 Возвращает GenerateWidget().ToSharedRef()
```

<a id="sym-1083130"></a>

## FOverridesComboButtonBuilder::~FOverridesComboButtonBuilder

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 152 · function

```
FOverridesComboButtonBuilder::~FOverridesComboButtonBuilder()
```

Передаёт управление OnGetContent.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает OnGetContent.Unbind()
```

<a id="sym-1083131"></a>

## FOverridesComboButtonBuilder::SetEditPropertyChain

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 157 · function

```
void FOverridesComboButtonBuilder::SetEditPropertyChain(TSharedRef<FEditPropertyChain> & InEditPropertyChain)
```

AST · строки 157–161

```
159 Записывает в EditPropertyChain значение InEditPropertyChain
160 Записывает в bIsCategory значение false
```

<a id="sym-1083132"></a>

## FOverridesComboButtonBuilder::GetEditPropertyChain

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/OverridesComboButtonBuilder.cpp, строка 163 · function

```
TSharedPtr<FEditPropertyChain> FOverridesComboButtonBuilder::GetEditPropertyChain() const
```

AST · строки 163–166

```
165 Возвращает EditPropertyChain
```

<a id="sym-1083133"></a>

## FPropertyUpdatedWidgetBuilder::FPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.cpp, строка 5 · function

```
FPropertyUpdatedWidgetBuilder::FPropertyUpdatedWidgetBuilder()
```

AST · строки 5–7

```
5 Инициализирует — : FToolElementRegistrationArgs("FPropertyUpdatedWidget")
6 Пустое тело функции.
```

<a id="sym-1083134"></a>

## FPropertyUpdatedWidgetBuilder::Bind_IsVisible

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.cpp, строка 9 · function

```
FPropertyUpdatedWidgetBuilder & FPropertyUpdatedWidgetBuilder::Bind_IsVisible(TAttribute<EVisibility> InIsVisible)
```

Границы Ctags · строки 9–13

```
11 Записывает в IsVisible значение InIsVisible
12 Возвращает *this
```

<a id="sym-1083135"></a>

## FPropertyUpdatedWidgetBuilder::Set_ResetToDefault

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.cpp, строка 15 · function

```
FPropertyUpdatedWidgetBuilder & FPropertyUpdatedWidgetBuilder::Set_ResetToDefault(FResetToDefault InResetToDefault)
```

Границы Ctags · строки 15–20

```
17 Вызывает ResetToDefault.Unbind()
18 Записывает в ResetToDefault значение InResetToDefault
19 Возвращает *this
```

<a id="sym-1083136"></a>

## FPropertyUpdatedWidgetBuilder::Get_ResetToDefault

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.cpp, строка 22 · function

```
FPropertyUpdatedWidgetBuilder::FResetToDefault FPropertyUpdatedWidgetBuilder::Get_ResetToDefault()
```

AST · строки 22–25

```
24 Возвращает ResetToDefault
```

<a id="sym-1083137"></a>

## FPropertyUpdatedWidgetBuilder::Bind_IsRowHovered

Source/Editor/PropertyEditor/Private/UserInterface/Widgets/PropertyUpdatedWidgetBuilder.cpp, строка 27 · function

```
void FPropertyUpdatedWidgetBuilder::Bind_IsRowHovered(TAttribute<bool> InIsRowHoveredAttr)
```

Выполняет присваивание IsRowHoveredAttr из InIsRowHoveredAttr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в IsRowHoveredAttr значение InIsRowHoveredAttr
```

<a id="sym-1083138"></a>

## TTreeDiffSpecification::~TTreeDiffSpecification

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 13 · prototype

```
TTreeDiffSpecification::~TTreeDiffSpecification()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083139"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 19 · prototype

```
UE_API bool TTreeDiffSpecification::AreValuesEqual(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077590)

Комментарий исходника

```
determine whether the values stored in two nodes are equal.
@param TreeNodeA node from the first user provided tree (guaranteed not to be null)
@param TreeNodeB node from the second user provided tree (guaranteed not to be null)
```

<a id="sym-1083140"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 21 · prototype

```
UE_API bool TTreeDiffSpecification::AreValuesEqual(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB,TArray<FPropertySoftPath> *) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077589)

<a id="sym-1083141"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 30 · prototype

```
UE_API bool TTreeDiffSpecification::AreMatching(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077592)

Комментарий исходника

```
determine whether two nodes occupy the same space in their trees
for example if you have a tree key/value pairs, AreMatching should compare the keys while AreValuesEqual
should compare the values
@param TreeNodeA node from the first user provided tree (guaranteed not to be null)
@param TreeNodeB node from the second user provided tree (guaranteed not to be null)
```

<a id="sym-1083142"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 32 · prototype

```
UE_API bool TTreeDiffSpecification::AreMatching(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB,TArray<FPropertySoftPath> *) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077591)

<a id="sym-1083143"></a>

## TTreeDiffSpecification::GetChildren

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 39 · prototype

```
UE_API void TTreeDiffSpecification::GetChildren(const TWeakPtr<FDetailTreeNode> & InParent,TArray<TWeakPtr<FDetailTreeNode>> & OutChildren) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077593)

Комментарий исходника

```
retrieves an array of children nodes from the parent node
@param InParent node from one of the two user provided trees (guaranteed not to be null)
@param[out] OutChildren to be filled with the children of parent
```

<a id="sym-1083144"></a>

## TTreeDiffSpecification::ShouldMatchByValue

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 46 · prototype

```
UE_API bool TTreeDiffSpecification::ShouldMatchByValue(const TWeakPtr<FDetailTreeNode> & TreeNode) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077594)

Комментарий исходника

```
return true for nodes that match using AreValuesEqual first, and pair up by position second
this is useful for arrays since we often want to keep elements with the same data paired while diffing other elements in order
@param TreeNode node from one of the two user provided trees (guaranteed not to be null)
```

<a id="sym-1083145"></a>

## TTreeDiffSpecification::ShouldInheritEqualFromChildren

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 52 · prototype

```
UE_API bool TTreeDiffSpecification::ShouldInheritEqualFromChildren(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

Комментарий исходника

```
return true if TreeNode is considered equal when all it's children are equal.
This avoids an unnecessary call to AreValuesEqual
```

<a id="sym-1083146"></a>

## FAsyncDetailViewDiff::FAsyncDetailViewDiff

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 60 · prototype

```
UE_API FAsyncDetailViewDiff::FAsyncDetailViewDiff(TSharedRef<IDetailsView> LeftView,TSharedRef<IDetailsView> RightView)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077596)

<a id="sym-1083147"></a>

## FAsyncDetailViewDiff::GetPropertyDifferences

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 64 · prototype

```
UE_API void FAsyncDetailViewDiff::GetPropertyDifferences(TArray<FSingleObjectDiffEntry> & OutDiffEntries) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077597)

Комментарий исходника

```
Note: by default this list is not necessarily accurate or exhaustive.
if you need a perfectly accurate list, call FlushQueue() first
```

<a id="sym-1083148"></a>

## FAsyncDetailViewDiff::ForEachRow

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 69 · prototype

```
UE_API TPair<int32,int32> FAsyncDetailViewDiff::ForEachRow(const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &,int32,int32)> & Method) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077599)

Комментарий исходника

```
execute a method for each node associated with a row in at least one details view
method provides current left and right row number
returns the number of rows in each details view
```

<a id="sym-1083149"></a>

## FAsyncDetailViewDiff::GenerateScrollSyncRate

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 72 · prototype

```
UE_API TArray<FVector2f> FAsyncDetailViewDiff::GenerateScrollSyncRate() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077601)

Комментарий исходника

```
generates scroll data used by LinkableScrollbar
```

<a id="sym-1083150"></a>

## FAsyncDetailViewDiff::RootNodesAttribute

Source/Editor/PropertyEditor/Public/AsyncDetailViewDiff.h, строка 75 · prototype

```
UE_API TAttribute<TArray<TWeakPtr<FDetailTreeNode>>> FAsyncDetailViewDiff::RootNodesAttribute(TWeakPtr<IDetailsView> DetailsView)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077603)

<a id="sym-1083151"></a>

## FAddPropertyParams::FAddPropertyParams

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 14 · function

```
FAddPropertyParams::FAddPropertyParams()
```

AST · строки 14–17

```
15 Инициализирует — : bForceShowProperty(false) , bHideRootObjectNode(false)
17 Пустое тело функции.
```

<a id="sym-1083152"></a>

## FAddPropertyParams::ForceShowProperty

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 23 · function

```
FAddPropertyParams & FAddPropertyParams::ForceShowProperty()
```

Границы Ctags · строки 23–27

```
25 Записывает в bForceShowProperty значение true
26 Возвращает *this
```

<a id="sym-1083153"></a>

## FAddPropertyParams::AllowChildren

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 33 · function

```
FAddPropertyParams & FAddPropertyParams::AllowChildren(bool bAllowChildren)
```

Границы Ctags · строки 33–37

```
35 Записывает в bAllowChildrenOverride значение bAllowChildren
36 Возвращает *this
```

<a id="sym-1083154"></a>

## FAddPropertyParams::CreateCategoryNodes

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 43 · function

```
FAddPropertyParams & FAddPropertyParams::CreateCategoryNodes(bool bCreateCategoryNodes)
```

Границы Ctags · строки 43–47

```
45 Записывает в bCreateCategoryNodesOverride значение bCreateCategoryNodes
46 Возвращает *this
```

<a id="sym-1083155"></a>

## FAddPropertyParams::UniqueId

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 53 · function

```
FAddPropertyParams & FAddPropertyParams::UniqueId(FName InUniqueId)
```

Границы Ctags · строки 53–57

```
55 Записывает в UniqueIdName значение InUniqueId
56 Возвращает *this
```

<a id="sym-1083156"></a>

## FAddPropertyParams::HideRootObjectNode

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 63 · function

```
FAddPropertyParams & FAddPropertyParams::HideRootObjectNode(bool bInHideRootObjectNode)
```

Границы Ctags · строки 63–67

```
65 Записывает в bHideRootObjectNode значение bInHideRootObjectNode
66 Возвращает *this
```

<a id="sym-1083157"></a>

## FAddPropertyParams::ShouldForcePropertyVisible

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 72 · function

```
bool FAddPropertyParams::ShouldForcePropertyVisible() const
```

AST · строки 72–75

```
74 Возвращает bForceShowProperty
```

<a id="sym-1083158"></a>

## FAddPropertyParams::ShouldHideRootObjectNode

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 77 · function

```
bool FAddPropertyParams::ShouldHideRootObjectNode() const
```

AST · строки 77–77

```
77 Возвращает bHideRootObjectNode
```

<a id="sym-1083159"></a>

## FAddPropertyParams::OverrideAllowChildren

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 83 · function

```
void FAddPropertyParams::OverrideAllowChildren(bool & OutAllowChildren) const
```

AST · строки 83–89

```
85 Если (bAllowChildrenOverride.IsSet())
87   Записывает в OutAllowChildren значение bAllowChildrenOverride.GetValue()
```

<a id="sym-1083160"></a>

## FAddPropertyParams::OverrideCreateCategoryNodes

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 96 · function

```
void FAddPropertyParams::OverrideCreateCategoryNodes(bool & OutCreateCategoryNodes) const
```

AST · строки 96–102

```
98 Если (bCreateCategoryNodesOverride.IsSet())
100   Записывает в OutCreateCategoryNodes значение bCreateCategoryNodesOverride.GetValue()
```

<a id="sym-1083161"></a>

## FAddPropertyParams::GetUniqueId

Source/Editor/PropertyEditor/Public/DetailBuilderTypes.h, строка 108 · function

```
FName FAddPropertyParams::GetUniqueId() const
```

AST · строки 108–111

```
110 Возвращает UniqueIdName
```

<a id="sym-1083162"></a>

## IDetailLayoutRow::GetRowName

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 22 · prototype

```
FName IDetailLayoutRow::GetRowName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083163"></a>

## IDetailLayoutRow::GetCustomResetToDefault

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 23 · prototype

```
TOptional<FResetToDefaultOverride> IDetailLayoutRow::GetCustomResetToDefault() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083164"></a>

## IDetailCategoryBuilder::~IDetailCategoryBuilder

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 46 · prototype

```
IDetailCategoryBuilder::~IDetailCategoryBuilder()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083165"></a>

## IDetailCategoryBuilder::InitiallyCollapsed

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 50 · prototype

```
IDetailCategoryBuilder & IDetailCategoryBuilder::InitiallyCollapsed(bool bShouldBeInitiallyCollapsed)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083166"></a>

## IDetailCategoryBuilder::OnExpansionChanged

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 55 · prototype

```
IDetailCategoryBuilder & IDetailCategoryBuilder::OnExpansionChanged(FOnBooleanValueChanged InOnExpansionChanged)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083167"></a>

## IDetailCategoryBuilder::RestoreExpansionState

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 60 · prototype

```
IDetailCategoryBuilder & IDetailCategoryBuilder::RestoreExpansionState(bool bRestore)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083168"></a>

## IDetailCategoryBuilder::HeaderContent

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 68 · prototype

```
IDetailCategoryBuilder & IDetailCategoryBuilder::HeaderContent(TSharedRef<SWidget> InHeaderContent,bool bWholeRowContent=false)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083169"></a>

## IDetailCategoryBuilder::GetSortOrder

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 73 · prototype

```
int32 IDetailCategoryBuilder::GetSortOrder() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083170"></a>

## IDetailCategoryBuilder::SetSortOrder

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 78 · prototype

```
void IDetailCategoryBuilder::SetSortOrder(int32 InSortOrder)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083171"></a>

## IDetailCategoryBuilder::AddProperty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 89 · prototype

```
IDetailPropertyRow & IDetailCategoryBuilder::AddProperty(FName PropertyPath,UClass * ClassOutermost=nullptr,FName InstanceName=NAME_None,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083172"></a>

## IDetailCategoryBuilder::AddProperty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 97 · prototype

```
IDetailPropertyRow & IDetailCategoryBuilder::AddProperty(TSharedPtr<IPropertyHandle> PropertyHandle,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083173"></a>

## IDetailCategoryBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 106 · prototype

```
IDetailPropertyRow * IDetailCategoryBuilder::AddExternalObjects(const TArray<UObject * > & Objects,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083174"></a>

## IDetailCategoryBuilder::AddExternalObjectProperty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 116 · prototype

```
IDetailPropertyRow * IDetailCategoryBuilder::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083175"></a>

## IDetailCategoryBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 125 · prototype

```
IDetailPropertyRow * IDetailCategoryBuilder::AddExternalStructure(TSharedPtr<FStructOnScope> StructData,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083176"></a>

## IDetailCategoryBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 135 · prototype

```
IDetailPropertyRow * IDetailCategoryBuilder::AddExternalStructureProperty(TSharedPtr<FStructOnScope> StructData,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083177"></a>

## IDetailCategoryBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 136 · prototype

```
IDetailPropertyRow * IDetailCategoryBuilder::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructData,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083178"></a>

## IDetailCategoryBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 146 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IDetailCategoryBuilder::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> StructData,EPropertyLocation::Type Location=EPropertyLocation::Default,TArray<IDetailPropertyRow * > * OutPropertiesRow=nullptr)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083179"></a>

## IDetailCategoryBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 147 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IDetailCategoryBuilder::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> StructProvider,EPropertyLocation::Type Location=EPropertyLocation::Default,TArray<IDetailPropertyRow * > * OutPropertiesRow=nullptr)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083180"></a>

## IDetailCategoryBuilder::AddCustomRow

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 155 · prototype

```
FDetailWidgetRow & IDetailCategoryBuilder::AddCustomRow(const FText & FilterString,bool bForAdvanced=false)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083181"></a>

## IDetailCategoryBuilder::AddCustomBuilder

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 163 · prototype

```
void IDetailCategoryBuilder::AddCustomBuilder(TSharedRef<IDetailCustomNodeBuilder> InCustomBuilder,bool bForAdvanced=false)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083182"></a>

## IDetailCategoryBuilder::AddGroup

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 173 · prototype

```
IDetailGroup & IDetailCategoryBuilder::AddGroup(FName GroupName,const FText & LocalizedDisplayName,bool bForAdvanced=false,bool bStartExpanded=false)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083183"></a>

## IDetailCategoryBuilder::GetDefaultProperties

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 182 · prototype

```
void IDetailCategoryBuilder::GetDefaultProperties(TArray<TSharedRef<IPropertyHandle>> & OutAllProperties,bool bSimpleProperties=true,bool bAdvancedProperties=true)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083184"></a>

## IDetailCategoryBuilder::GetParentLayout

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 187 · prototype

```
class:IDetailLayoutBuilder & IDetailCategoryBuilder::GetParentLayout() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083185"></a>

## IDetailCategoryBuilder::IsParentLayoutValid

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 192 · prototype

```
bool IDetailCategoryBuilder::IsParentLayoutValid() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083186"></a>

## IDetailCategoryBuilder::GetDisplayName

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 197 · prototype

```
const FText & IDetailCategoryBuilder::GetDisplayName() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083187"></a>

## IDetailCategoryBuilder::SetDisplayName

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 202 · prototype

```
void IDetailCategoryBuilder::SetDisplayName(const FText & DisplayName)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083188"></a>

## IDetailCategoryBuilder::GetToolTip

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 207 · prototype

```
const TOptional<FText> & IDetailCategoryBuilder::GetToolTip() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083189"></a>

## IDetailCategoryBuilder::SetToolTip

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 212 · prototype

```
void IDetailCategoryBuilder::SetToolTip(const FText & ToolTip)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083190"></a>

## IDetailCategoryBuilder::SetCategoryVisibility

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 218 · prototype

```
void IDetailCategoryBuilder::SetCategoryVisibility(bool bVisible)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083191"></a>

## IDetailCategoryBuilder::SetShowAdvanced

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 224 · prototype

```
void IDetailCategoryBuilder::SetShowAdvanced(bool bShowAdvanced)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083192"></a>

## IDetailCategoryBuilder::AddPropertyDisableInstancedReference

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 227 · prototype

```
void IDetailCategoryBuilder::AddPropertyDisableInstancedReference(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083193"></a>

## IDetailCategoryBuilder::OnPasteFromText

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 230 · function

```
TSharedPtr<FOnPasteFromText> IDetailCategoryBuilder::OnPasteFromText() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–230

```
230 Возвращает nullptr
```

<a id="sym-1083194"></a>

## IDetailCategoryBuilder::OnCopyToText

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 233 · function

```
TSharedPtr<FOnCopyToText> IDetailCategoryBuilder::OnCopyToText() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 233–233

```
233 Возвращает nullptr
```

<a id="sym-1083195"></a>

## IDetailCategoryBuilder::IsEmpty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 239 · function

```
bool IDetailCategoryBuilder::IsEmpty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–239

```
239 Возвращает false
```

<a id="sym-1083196"></a>

## IDetailCategoryBuilder::SetIsEmpty

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 245 · function

```
void IDetailCategoryBuilder::SetIsEmpty(bool bInIsEmpty)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1083197"></a>

## IDetailCategoryBuilder::GetColor

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 250 · prototype

```
TOptional<FLinearColor> IDetailCategoryBuilder::GetColor() const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083198"></a>

## IDetailCategoryBuilder::SetColor

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 255 · prototype

```
void IDetailCategoryBuilder::SetColor(FLinearColor InColor)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083199"></a>

## IDetailCategoryBuilder::ClearColor

Source/Editor/PropertyEditor/Public/DetailCategoryBuilder.h, строка 260 · prototype

```
void IDetailCategoryBuilder::ClearColor()
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083200"></a>

## FDetailColumnSizeData::FDetailColumnSizeData

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 13 · function

```
FDetailColumnSizeData::FDetailColumnSizeData()
```

AST · строки 13–31

```
15 Записывает в ValueColumnWidthValue значение 0.7f
16 Записывает в RightColumnWidthValue значение 0
17 Записывает в HoveredSplitterIndexValue значение INDEX_NONE
19 Вызывает NameColumnWidth.BindRaw(this, &FDetailColumnSizeData::GetNameColumnWidthValue)
20 Вызывает ValueColumnWidth.BindRaw(this, &FDetailColumnSizeData::GetValueColumnWidthValue)
21 Вызывает WholeRowColumnWidth.BindRaw(this, &FDetailColumnSizeData::GetWholeRowColumnWidthValue)
22 Вызывает RightColumnWidth.BindRaw(this, &FDetailColumnSizeData::GetRightColumnWidthValue)
23 Вызывает HoveredSplitterIndex.BindRaw(this, &FDetailColumnSizeData::GetHoveredSplitterIndexValue)
24 Вызывает OnValueColumnResized.BindRaw(this, &FDetailColumnSizeData::SetValueColumnWidth)
25 Вызывает OnRightColumnResized.BindRaw(this, &FDetailColumnSizeData::OnSetRightColumnWidth)
26 Вызывает OnSplitterHandleHovered.BindRaw(this, &FDetailColumnSizeData::OnSetHoveredSplitterIndex)
29 Вызывает OnWholeRowColumnResized.BindLambda([](float) {})
30 Вызывает OnNameColumnResized.BindLambda([](float) {})
```

<a id="sym-1083201"></a>

## FDetailColumnSizeData::FDetailColumnSizeData::__anon28766e700102

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 29 · function

```
FDetailColumnSizeData::FDetailColumnSizeData::__anon28766e700102(float)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Пустое тело функции.
```

<a id="sym-1083202"></a>

## FDetailColumnSizeData::FDetailColumnSizeData::__anon28766e700202

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 30 · function

```
FDetailColumnSizeData::FDetailColumnSizeData::__anon28766e700202(float)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Пустое тело функции.
```

<a id="sym-1083203"></a>

## FDetailColumnSizeData::GetNameColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 33 · function

```
TAttribute<float> FDetailColumnSizeData::GetNameColumnWidth() const
```

AST · строки 33–33

```
33 Возвращает NameColumnWidth
```

<a id="sym-1083204"></a>

## FDetailColumnSizeData::GetValueColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 34 · function

```
TAttribute<float> FDetailColumnSizeData::GetValueColumnWidth() const
```

AST · строки 34–34

```
34 Возвращает ValueColumnWidth
```

<a id="sym-1083205"></a>

## FDetailColumnSizeData::GetWholeRowColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 35 · function

```
TAttribute<float> FDetailColumnSizeData::GetWholeRowColumnWidth() const
```

AST · строки 35–35

```
35 Возвращает WholeRowColumnWidth
```

<a id="sym-1083206"></a>

## FDetailColumnSizeData::GetRightColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 36 · function

```
TAttribute<float> FDetailColumnSizeData::GetRightColumnWidth() const
```

AST · строки 36–36

```
36 Возвращает RightColumnWidth
```

<a id="sym-1083207"></a>

## FDetailColumnSizeData::GetRightColumnMinWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 37 · function

```
TAttribute<float> FDetailColumnSizeData::GetRightColumnMinWidth() const
```

AST · строки 37–37

```
37 Возвращает RightColumnMinWidth
```

<a id="sym-1083208"></a>

## FDetailColumnSizeData::GetHoveredSplitterIndex

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 38 · function

```
TAttribute<int> FDetailColumnSizeData::GetHoveredSplitterIndex() const
```

AST · строки 38–38

```
38 Возвращает HoveredSplitterIndex
```

<a id="sym-1083209"></a>

## FDetailColumnSizeData::GetOnNameColumnResized

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 40 · function

```
const SSplitter::FOnSlotResized & FDetailColumnSizeData::GetOnNameColumnResized() const
```

Границы Ctags · строки 40–40

```
40 Возвращает OnNameColumnResized
```

<a id="sym-1083210"></a>

## FDetailColumnSizeData::GetOnValueColumnResized

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 41 · function

```
const SSplitter::FOnSlotResized & FDetailColumnSizeData::GetOnValueColumnResized() const
```

Границы Ctags · строки 41–41

```
41 Возвращает OnValueColumnResized
```

<a id="sym-1083211"></a>

## FDetailColumnSizeData::GetOnWholeRowColumnResized

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 42 · function

```
const SSplitter::FOnSlotResized & FDetailColumnSizeData::GetOnWholeRowColumnResized() const
```

Границы Ctags · строки 42–42

```
42 Возвращает OnWholeRowColumnResized
```

<a id="sym-1083212"></a>

## FDetailColumnSizeData::GetOnRightColumnResized

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 43 · function

```
const SSplitter::FOnSlotResized & FDetailColumnSizeData::GetOnRightColumnResized() const
```

Границы Ctags · строки 43–43

```
43 Возвращает OnRightColumnResized
```

<a id="sym-1083213"></a>

## FDetailColumnSizeData::GetOnSplitterHandleHovered

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 44 · function

```
const SSplitter::FOnHandleHovered & FDetailColumnSizeData::GetOnSplitterHandleHovered() const
```

Границы Ctags · строки 44–44

```
44 Возвращает OnSplitterHandleHovered
```

<a id="sym-1083214"></a>

## FDetailColumnSizeData::SetValueColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 46 · function

```
void FDetailColumnSizeData::SetValueColumnWidth(float NewWidth)
```

AST · строки 46–50

```
48 Вызывает ensure(NewWidth <= 1.0f)
49 Записывает в ValueColumnWidthValue значение NewWidth
```

<a id="sym-1083215"></a>

## FDetailColumnSizeData::SetRightColumnMinWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 52 · function

```
void FDetailColumnSizeData::SetRightColumnMinWidth(float NewMinWidth)
```

Выполняет присваивание RightColumnMinWidth из NewMinWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в RightColumnMinWidth значение NewMinWidth
```

<a id="sym-1083216"></a>

## FDetailColumnSizeData::GetNameColumnWidthValue

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 74 · function

```
float FDetailColumnSizeData::GetNameColumnWidthValue() const
```

AST · строки 74–74

```
74 Возвращает 1.0f - (ValueColumnWidthValue + RightColumnWidthValue)
```

<a id="sym-1083217"></a>

## FDetailColumnSizeData::GetValueColumnWidthValue

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 75 · function

```
float FDetailColumnSizeData::GetValueColumnWidthValue() const
```

AST · строки 75–75

```
75 Возвращает ValueColumnWidthValue
```

<a id="sym-1083218"></a>

## FDetailColumnSizeData::GetWholeRowColumnWidthValue

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 76 · function

```
float FDetailColumnSizeData::GetWholeRowColumnWidthValue() const
```

AST · строки 76–76

```
76 Возвращает 1.0f - RightColumnWidthValue
```

<a id="sym-1083219"></a>

## FDetailColumnSizeData::GetHoveredSplitterIndexValue

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 77 · function

```
int32 FDetailColumnSizeData::GetHoveredSplitterIndexValue() const
```

AST · строки 77–77

```
77 Возвращает HoveredSplitterIndexValue
```

<a id="sym-1083220"></a>

## FDetailColumnSizeData::GetRightColumnWidthValue

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 78 · function

```
float FDetailColumnSizeData::GetRightColumnWidthValue() const
```

AST · строки 78–78

```
78 Возвращает RightColumnWidthValue
```

<a id="sym-1083221"></a>

## FDetailColumnSizeData::OnSetRightColumnWidth

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 80 · function

```
void FDetailColumnSizeData::OnSetRightColumnWidth(float NewWidth)
```

AST · строки 80–84

```
82 Вызывает ensure(NewWidth <= 1.0f)
83 Записывает в RightColumnWidthValue значение NewWidth
```

<a id="sym-1083222"></a>

## FDetailColumnSizeData::OnSetHoveredSplitterIndex

Source/Editor/PropertyEditor/Public/DetailColumnSizeData.h, строка 86 · function

```
void FDetailColumnSizeData::OnSetHoveredSplitterIndex(int32 HoveredIndex)
```

Выполняет присваивание HoveredSplitterIndexValue из HoveredIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в HoveredSplitterIndexValue значение HoveredIndex
```

<a id="sym-1083223"></a>

## IDetailLayoutBuilder::~IDetailLayoutBuilder

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 41 · prototype

```
IDetailLayoutBuilder::~IDetailLayoutBuilder()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083224"></a>

## IDetailLayoutBuilder::GetDetailFont

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 46 · function

```
FSlateFontInfo IDetailLayoutBuilder::GetDetailFont()
```

AST · строки 46–46

```
46 Возвращает FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") )
```

<a id="sym-1083225"></a>

## IDetailLayoutBuilder::GetDetailFontBold

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 51 · function

```
FSlateFontInfo IDetailLayoutBuilder::GetDetailFontBold()
```

AST · строки 51–51

```
51 Возвращает FAppStyle::GetFontStyle( TEXT("PropertyWindow.BoldFont") )
```

<a id="sym-1083226"></a>

## IDetailLayoutBuilder::GetDetailFontItalic

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 56 · function

```
FSlateFontInfo IDetailLayoutBuilder::GetDetailFontItalic()
```

AST · строки 56–56

```
56 Возвращает FAppStyle::GetFontStyle( TEXT("PropertyWindow.ItalicFont") )
```

<a id="sym-1083227"></a>

## IDetailLayoutBuilder::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 61 · prototype

```
TSharedPtr<const IDetailsView> IDetailLayoutBuilder::GetDetailsViewSharedPtr() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083228"></a>

## IDetailLayoutBuilder::GetDetailsView

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 64 · function

```
const IDetailsView * IDetailLayoutBuilder::GetDetailsView() const
```

AST · строки 64–67

```
66 Возвращает GetDetailsViewSharedPtr().Get()
```

<a id="sym-1083229"></a>

## IDetailLayoutBuilder::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 72 · prototype

```
TSharedPtr<IDetailsView> IDetailLayoutBuilder::GetDetailsViewSharedPtr()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083230"></a>

## IDetailLayoutBuilder::GetDetailsView

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 75 · function

```
IDetailsView * IDetailLayoutBuilder::GetDetailsView()
```

AST · строки 75–78

```
77 Возвращает GetDetailsViewSharedPtr().Get()
```

<a id="sym-1083231"></a>

## IDetailLayoutBuilder::GetBaseClass

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 83 · prototype

```
UClass * IDetailLayoutBuilder::GetBaseClass() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083232"></a>

## IDetailLayoutBuilder::GetSelectedObjects

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 89 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & IDetailLayoutBuilder::GetSelectedObjects() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083233"></a>

## IDetailLayoutBuilder::GetSelectedObjectsOfType

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 96 · prototype

```
TArray<TWeakObjectPtr<ObjectType>> IDetailLayoutBuilder::GetSelectedObjectsOfType() const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083263)

Комментарий исходника

```
Get the root objects (of ObjectType) observed by this layout.  
This is not guaranteed to be the same as the objects customized by this builder.  See GetObjectsBeingCustomized for that.
```

<a id="sym-1083234"></a>

## IDetailLayoutBuilder::GetObjectsBeingCustomized

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 103 · prototype

```
void IDetailLayoutBuilder::GetObjectsBeingCustomized(TArray<TWeakObjectPtr<UObject>> & OutObjects) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083235"></a>

## IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 112 · prototype

```
TArray<TWeakObjectPtr<ObjectType>> IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized() const
```

[Разбор связанной реализации](symbols-1084.md#sym-1083266)

Комментарий исходника

```
Gets the current object(s) being customized by this builder of ObjectType 

If this is a sub-object customization it will return those sub objects.  Otherwise the root objects will be returned.
@return true if one or more objects of ObjectType were found.
```

<a id="sym-1083236"></a>

## IDetailLayoutBuilder::GetStructsBeingCustomized

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 119 · prototype

```
void IDetailLayoutBuilder::GetStructsBeingCustomized(TArray<TSharedPtr<FStructOnScope>> & OutStructs) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083237"></a>

## IDetailLayoutBuilder::GetPropertyUtilities

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 124 · prototype

```
TSharedRef<IPropertyUtilities> IDetailLayoutBuilder::GetPropertyUtilities() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083238"></a>

## IDetailLayoutBuilder::EditCategory

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 134 · prototype

```
IDetailCategoryBuilder & IDetailLayoutBuilder::EditCategory(FName CategoryName,const FText & NewLocalizedDisplayName=FText::GetEmpty (),ECategoryPriority::Type CategoryType=ECategoryPriority::Default)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083239"></a>

## IDetailLayoutBuilder::EditCategoryAllowNone

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 144 · prototype

```
IDetailCategoryBuilder & IDetailLayoutBuilder::EditCategoryAllowNone(FName CategoryName,const FText & NewLocalizedDisplayName=FText::GetEmpty (),ECategoryPriority::Type CategoryType=ECategoryPriority::Default)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083240"></a>

## IDetailLayoutBuilder::GetCategoryNames

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 150 · prototype

```
void IDetailLayoutBuilder::GetCategoryNames(TArray<FName> & OutCategoryNames) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083241"></a>

## IDetailLayoutBuilder::SortCategories

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 158 · prototype

```
void IDetailLayoutBuilder::SortCategories(const FOnCategorySortOrderFunction & SortFunction)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083242"></a>

## IDetailLayoutBuilder::AddPropertyToCategory

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 165 · prototype

```
IDetailPropertyRow & IDetailLayoutBuilder::AddPropertyToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083243"></a>

## IDetailLayoutBuilder::AddCustomRowToCategory

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 173 · prototype

```
FDetailWidgetRow & IDetailLayoutBuilder::AddCustomRowToCategory(TSharedPtr<IPropertyHandle> InPropertyHandle,const FText & InCustomSearchString,bool bForAdvanced=false)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083244"></a>

## IDetailLayoutBuilder::AddObjectPropertyData

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 183 · prototype

```
TSharedPtr<IPropertyHandle> IDetailLayoutBuilder::AddObjectPropertyData(TConstArrayView<UObject * > Objects,FName PropertyName)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083245"></a>

## IDetailLayoutBuilder::AddStructurePropertyData

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 193 · prototype

```
TSharedPtr<IPropertyHandle> IDetailLayoutBuilder::AddStructurePropertyData(const TSharedPtr<FStructOnScope> & StructData,FName PropertyName)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083246"></a>

## IDetailLayoutBuilder::EditDefaultProperty

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 203 · prototype

```
IDetailPropertyRow * IDetailLayoutBuilder::EditDefaultProperty(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083247"></a>

## IDetailLayoutBuilder::EditPropertyFromRoot

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 212 · prototype

```
IDetailPropertyRow * IDetailLayoutBuilder::EditPropertyFromRoot(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083248"></a>

## IDetailLayoutBuilder::DoesCategoryHaveGeneratedChildren

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 217 · prototype

```
bool IDetailLayoutBuilder::DoesCategoryHaveGeneratedChildren(FName CategoryName)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083249"></a>

## IDetailLayoutBuilder::HideCategory

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 224 · prototype

```
void IDetailLayoutBuilder::HideCategory(FName CategoryName)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083250"></a>

## IDetailLayoutBuilder::GetProperty

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 251 · prototype

```
TSharedRef<IPropertyHandle> IDetailLayoutBuilder::GetProperty(const FName PropertyPath,const UStruct * ClassOutermost=NULL,FName InstanceName=NAME_None) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083251"></a>

## IDetailLayoutBuilder::GetTopLevelProperty

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 259 · prototype

```
FName IDetailLayoutBuilder::GetTopLevelProperty()
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083252"></a>

## IDetailLayoutBuilder::HideProperty

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 266 · prototype

```
void IDetailLayoutBuilder::HideProperty(const TSharedPtr<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083253"></a>

## IDetailLayoutBuilder::HideProperty

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 277 · prototype

```
void IDetailLayoutBuilder::HideProperty(FName PropertyPath,const UStruct * ClassOutermost=NULL,FName InstanceName=NAME_None)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083254"></a>

## IDetailLayoutBuilder::ForceRefreshDetails

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 283 · prototype

```
void IDetailLayoutBuilder::ForceRefreshDetails()
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083255"></a>

## IDetailLayoutBuilder::GetThumbnailPool

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 288 · prototype

```
TSharedPtr<class FAssetThumbnailPool> IDetailLayoutBuilder::GetThumbnailPool() const
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083256"></a>

## IDetailLayoutBuilder::IsPropertyVisible

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 293 · prototype

```
bool IDetailLayoutBuilder::IsPropertyVisible(TSharedRef<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083257"></a>

## IDetailLayoutBuilder::IsPropertyVisible

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 298 · prototype

```
bool IDetailLayoutBuilder::IsPropertyVisible(const struct FPropertyAndParent & PropertyAndParent) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083258"></a>

## IDetailLayoutBuilder::HasClassDefaultObject

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 303 · prototype

```
bool IDetailLayoutBuilder::HasClassDefaultObject() const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083259"></a>

## IDetailLayoutBuilder::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 311 · prototype

```
void IDetailLayoutBuilder::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083260"></a>

## IDetailLayoutBuilder::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 318 · prototype

```
void IDetailLayoutBuilder::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyGenerationAllowListPaths)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083261"></a>

## IDetailLayoutBuilder::IsPropertyPathAllowed

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 323 · prototype

```
bool IDetailLayoutBuilder::IsPropertyPathAllowed(const FString & InPath) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083262"></a>

## IDetailLayoutBuilder::DisableInstancedReference

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 328 · prototype

```
void IDetailLayoutBuilder::DisableInstancedReference(TSharedRef<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083263"></a>

## IDetailLayoutBuilder::GetSelectedObjectsOfType

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 332 · function

```
TArray<TWeakObjectPtr<ObjectType>> IDetailLayoutBuilder::GetSelectedObjectsOfType() const
```

AST · строки 332–349

```
334 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = GetSelectedObjects();
335 Объявляет — TArray<TWeakObjectPtr<ObjectType>> SelectedObjectsOfType;
336 Вызывает Algo::TransformIf( SelectedObjects, SelectedObjectsOfType, [](const TWeakObjectPtr<UObject>& InObj) { return InObj.IsValid() && InObj->IsA(ObjectType::StaticClass()); }, [](const TWeakObjectPtr<UObject>& InObj) { return Cast<ObjectType>(InObj); })
348 Возвращает SelectedObjectsOfType
```

<a id="sym-1083264"></a>

## IDetailLayoutBuilder::GetSelectedObjectsOfType::__anon7eee9df20102

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 340 · function

```
IDetailLayoutBuilder::GetSelectedObjectsOfType::__anon7eee9df20102(const TWeakObjectPtr<UObject>& InObj)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает InObj.IsValid() && InObj->IsA(ObjectType::StaticClass())
```

<a id="sym-1083265"></a>

## IDetailLayoutBuilder::GetSelectedObjectsOfType::__anon7eee9df20202

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 344 · function

```
IDetailLayoutBuilder::GetSelectedObjectsOfType::__anon7eee9df20202(const TWeakObjectPtr<UObject>& InObj)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — []
345 Возвращает Cast<ObjectType>(InObj)
```

<a id="sym-1083266"></a>

## IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 352 · function

```
TArray<TWeakObjectPtr<ObjectType>> IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized() const
```

AST · строки 352–372

```
354 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
355 Вызывает GetObjectsBeingCustomized(ObjectsBeingCustomized)
357 Объявляет — TArray<TWeakObjectPtr<ObjectType>> ObjectsOfTypeBeingCustomized;
359 Вызывает Algo::TransformIf( ObjectsBeingCustomized, ObjectsOfTypeBeingCustomized, [](const TWeakObjectPtr<UObject>& InObj) { return InObj.IsValid() && InObj->IsA(ObjectType::StaticClass()); }, [](const TWeakObjectPtr<UObject>& InObj) { return Cast<ObjectType>(InObj); })
371 Возвращает ObjectsOfTypeBeingCustomized
```

<a id="sym-1083267"></a>

## IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized::__anon7eee9df20302

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 363 · function

```
IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized::__anon7eee9df20302(const TWeakObjectPtr<UObject>& InObj)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — []
364 Возвращает InObj.IsValid() && InObj->IsA(ObjectType::StaticClass())
```

<a id="sym-1083268"></a>

## IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized::__anon7eee9df20402

Source/Editor/PropertyEditor/Public/DetailLayoutBuilder.h, строка 367 · function

```
IDetailLayoutBuilder::GetObjectsOfTypeBeingCustomized::__anon7eee9df20402(const TWeakObjectPtr<UObject>& InObj)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — []
368 Возвращает Cast<ObjectType>(InObj)
```

<a id="sym-1083269"></a>

## UDetailRowMenuContext::ForceRefreshWidget

Source/Editor/PropertyEditor/Public/DetailRowMenuContext.h, строка 19 · function

```
TMulticastDelegate<void ()> & UDetailRowMenuContext::ForceRefreshWidget()
```

Границы Ctags · строки 19–19

```
19 Возвращает ForceRefreshWidgetDelegate
```

<a id="sym-1083270"></a>

## FDetailTreeNode::CreateNodeWidgets

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 40 · prototype

```
FNodeWidgets FDetailTreeNode::CreateNodeWidgets() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078415)

Комментарий исходника

```
IDetailTreeNode interface
```

<a id="sym-1083271"></a>

## FDetailTreeNode::GetChildren

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 41 · prototype

```
void FDetailTreeNode::GetChildren(TArray<TSharedRef<IDetailTreeNode>> & OutChildren,const bool & bInIgnoreVisibility=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078416)

<a id="sym-1083272"></a>

## FDetailTreeNode::GetRow

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 42 · function

```
TSharedPtr<IDetailPropertyRow> FDetailTreeNode::GetRow() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–42

```
42 Возвращает nullptr
```

<a id="sym-1083273"></a>

## FDetailTreeNode::GetFilterStrings

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 43 · function

```
void FDetailTreeNode::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

Границы Ctags · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1083274"></a>

## FDetailTreeNode::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 44 · function

```
bool FDetailTreeNode::GetInitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1083275"></a>

## FDetailTreeNode::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 47 · prototype

```
TSharedPtr<IDetailsViewPrivate> FDetailTreeNode::GetDetailsViewSharedPtr() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083276"></a>

## FDetailTreeNode::GetDetailsView

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 50 · function

```
IDetailsViewPrivate * FDetailTreeNode::GetDetailsView() const
```

AST · строки 50–53

```
52 Возвращает GetDetailsViewSharedPtr().Get()
```

<a id="sym-1083277"></a>

## FDetailTreeNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 61 · prototype

```
TSharedRef<ITableRow> FDetailTreeNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083278"></a>

## FDetailTreeNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 63 · prototype

```
bool FDetailTreeNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083279"></a>

## FDetailTreeNode::FilterNode

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 68 · prototype

```
void FDetailTreeNode::FilterNode(const FDetailFilter & InFilter)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083280"></a>

## FDetailTreeNode::GetChildren

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 76 · prototype

```
void FDetailTreeNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility=false)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083281"></a>

## FDetailTreeNode::GetParentNode

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 81 · function

```
TWeakPtr<FDetailTreeNode> FDetailTreeNode::GetParentNode() const
```

AST · строки 81–81

```
81 Возвращает ParentNode
```

<a id="sym-1083282"></a>

## FDetailTreeNode::SetParentNode

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 88 · function

```
void FDetailTreeNode::SetParentNode(TWeakPtr<FDetailTreeNode> InParentNode)
```

Выполняет присваивание ParentNode из InParentNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в ParentNode значение InParentNode
```

<a id="sym-1083283"></a>

## FDetailTreeNode::GetParentBaseStructure

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 99 · prototype

```
const UStruct * FDetailTreeNode::GetParentBaseStructure() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078418)

Комментарий исходника

```
Finds the immediate UScriptStruct or UClass containing this node, which is found through a series of checks:
1. Get the corresponding property node and find the nearest object or struct property containing the property
2. If that fails, each parent node is checked with the same criteria as above
3. If that fails, the base structure of the detail layout containing this node is used
4. If that fails, the class of the first selected object in the details view is used

@return The best matching UStruct that was responsible for creating this node
```

<a id="sym-1083284"></a>

## FDetailTreeNode::GetPropertyNodeBaseStructure

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 104 · prototype

```
const UStruct * FDetailTreeNode::GetPropertyNodeBaseStructure(const FPropertyNode * PropertyNode)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078417)

Комментарий исходника

```
A helper function for GetParentBaseStructure that gets the parent specifically for a property node instead of a detail node
```

<a id="sym-1083285"></a>

## FDetailTreeNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 109 · prototype

```
void FDetailTreeNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083286"></a>

## FDetailTreeNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 114 · prototype

```
bool FDetailTreeNode::ShouldBeExpanded() const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083287"></a>

## FDetailTreeNode::GetVisibility

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 119 · prototype

```
ENodeVisibility FDetailTreeNode::GetVisibility() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083288"></a>

## FDetailTreeNode::RefreshVisibility

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 124 · function

```
void FDetailTreeNode::RefreshVisibility()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1083289"></a>

## FDetailTreeNode::Tick

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 129 · prototype

```
void FDetailTreeNode::Tick(float DeltaTime)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083290"></a>

## FDetailTreeNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 134 · prototype

```
bool FDetailTreeNode::ShouldShowOnlyChildren() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083291"></a>

## FDetailTreeNode::GetNodeName

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 139 · prototype

```
FName FDetailTreeNode::GetNodeName() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083292"></a>

## FDetailTreeNode::GetParentCategory

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 144 · function

```
TSharedPtr<FDetailCategoryImpl> FDetailTreeNode::GetParentCategory() const
```

AST · строки 144–144

```
144 Возвращает TSharedPtr<FDetailCategoryImpl>()
```

<a id="sym-1083293"></a>

## FDetailTreeNode::GetPropertyPath

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 149 · function

```
FPropertyPath FDetailTreeNode::GetPropertyPath() const
```

Возвращает результат FPropertyPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает FPropertyPath()
```

<a id="sym-1083294"></a>

## FDetailTreeNode::SetIsHighlighted

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 154 · function

```
void FDetailTreeNode::SetIsHighlighted(bool bInIsHighlighted)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1083295"></a>

## FDetailTreeNode::IsHighlighted

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 159 · function

```
bool FDetailTreeNode::IsHighlighted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–159

```
159 Возвращает false
```

<a id="sym-1083296"></a>

## FDetailTreeNode::IsLeaf

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 164 · function

```
bool FDetailTreeNode::IsLeaf()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–164

```
164 Возвращает false
```

<a id="sym-1083297"></a>

## FDetailTreeNode::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 169 · function

```
TAttribute<bool> FDetailTreeNode::IsPropertyEditingEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–169

```
169 Возвращает false
```

<a id="sym-1083298"></a>

## FDetailTreeNode::GetPropertyNode

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 174 · function

```
TSharedPtr<FPropertyNode> FDetailTreeNode::GetPropertyNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 174–174

```
174 Возвращает nullptr
```

<a id="sym-1083299"></a>

## FDetailTreeNode::GetAllPropertyNodes

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 179 · function

```
void FDetailTreeNode::GetAllPropertyNodes(TArray<TSharedRef<FPropertyNode>> & OutNodes) const
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-1083300"></a>

## FDetailTreeNode::GetExternalRootPropertyNode

Source/Editor/PropertyEditor/Public/DetailTreeNode.h, строка 184 · function

```
TSharedPtr<FComplexPropertyNode> FDetailTreeNode::GetExternalRootPropertyNode() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 184–184

```
184 Возвращает nullptr
```

<a id="sym-1083301"></a>

## FDetailWidgetDecl::FDetailWidgetDecl

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 26 · function

```
FDetailWidgetDecl::FDetailWidgetDecl(class FDetailWidgetRow & InParentDecl,float InMinWidth,float InMaxWidth,EHorizontalAlignment InHAlign,EVerticalAlignment InVAlign)
```

AST · строки 26–34

```
27 Инициализирует — : Widget( SNew( SInvalidDetailWidget ) ) , HorizontalAlignment( InHAlign ) , VerticalAlignment( InVAlign ) , MinWidth( InMinWidth ) , MaxWidth( InMaxWidth ) , ParentDecl( &InParentDecl )
33 Пустое тело функции.
```

<a id="sym-1083302"></a>

## FDetailWidgetDecl::FDetailWidgetDecl

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 36 · function

```
FDetailWidgetDecl::FDetailWidgetDecl(class FDetailWidgetRow & InParentDecl,const FDetailWidgetDecl & Other)
```

AST · строки 36–44

```
37 Инициализирует — : Widget( Other.Widget ) , HorizontalAlignment( Other.HorizontalAlignment ) , VerticalAlignment( Other.VerticalAlignment ) , MinWidth( Other.MinWidth ) , MaxWidth( Other.MaxWidth ) , ParentDecl( &InParentDecl )
43 Пустое тело функции.
```

<a id="sym-1083303"></a>

## FDetailWidgetDecl::operator []

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 46 · function

```
FDetailWidgetRow & FDetailWidgetDecl::operator [](TSharedRef<SWidget> InWidget)
```

Границы Ctags · строки 46–50

```
48 Записывает в Widget значение InWidget
49 Возвращает *ParentDecl
```

<a id="sym-1083304"></a>

## FDetailWidgetDecl::VAlign

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 52 · function

```
FDetailWidgetDecl & FDetailWidgetDecl::VAlign(EVerticalAlignment InAlignment)
```

Границы Ctags · строки 52–56

```
54 Записывает в VerticalAlignment значение InAlignment
55 Возвращает *this
```

<a id="sym-1083305"></a>

## FDetailWidgetDecl::HAlign

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 58 · function

```
FDetailWidgetDecl & FDetailWidgetDecl::HAlign(EHorizontalAlignment InAlignment)
```

Границы Ctags · строки 58–62

```
60 Записывает в HorizontalAlignment значение InAlignment
61 Возвращает *this
```

<a id="sym-1083306"></a>

## FDetailWidgetDecl::MinDesiredWidth

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 64 · function

```
FDetailWidgetDecl & FDetailWidgetDecl::MinDesiredWidth(TOptional<float> InMinWidth)
```

Границы Ctags · строки 64–68

```
66 Записывает в MinWidth значение InMinWidth
67 Возвращает *this
```

<a id="sym-1083307"></a>

## FDetailWidgetDecl::MaxDesiredWidth

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 70 · function

```
FDetailWidgetDecl & FDetailWidgetDecl::MaxDesiredWidth(TOptional<float> InMaxWidth)
```

Границы Ctags · строки 70–74

```
72 Записывает в MaxWidth значение InMaxWidth
73 Возвращает *this
```

<a id="sym-1083308"></a>

## FDetailWidgetDecl::SInvalidDetailWidget::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 79 · function

```
FDetailWidgetDecl::SInvalidDetailWidget::SLATE_BEGIN_ARGS(SInvalidDetailWidget)
```

AST · строки 79–80

```
80 Пустое тело функции.
```

<a id="sym-1083309"></a>

## FDetailWidgetDecl::SInvalidDetailWidget::SLATE_END_ARGS

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 81 · function

```
FDetailWidgetDecl::SInvalidDetailWidget::SLATE_END_ARGS()
```

Передаёт управление SetVisibility с аргументами EVisibility::Collapsed. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 81–86

```
85 Вызывает SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1083310"></a>

## FDetailWidgetRow::FDetailWidgetRow

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 111 · function

```
FDetailWidgetRow::FDetailWidgetRow()
```

AST · строки 111–123

```
112 Инициализирует — : NameWidget( *this, 0.0f, 0.0f, HAlign_Left, VAlign_Center ) , ValueWidget( *this, DefaultValueMinWidth, DefaultValueMaxWidth, HAlign_Left, VAlign_Center ) , ExtensionWidget( *this, 0.0f, 0.0f, HAlign_Right, VAlign_Center) , ResetToDefaultWidget( *this, 0.0f, 0.0f, HAlign_Center, VAlign_Center) , WholeRowWidget( *this, 0.0f, 0.0f, HAlign_Fill, VAlign_Fill ) , VisibilityAttr( EVisibility::Visible ) , FilterTextString() , CopyMenuAction() , PasteMenuAction() , RowTagName()
122 Пустое тело функции.
```

<a id="sym-1083311"></a>

## FDetailWidgetRow::operator =

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 125 · function

```
FDetailWidgetRow & FDetailWidgetRow::operator =(const FDetailWidgetRow & Other)
```

Границы Ctags · строки 125–146

```
127 Записывает в NameWidget значение FDetailWidgetDecl(*this, Other.NameWidget)
128 Записывает в ValueWidget значение FDetailWidgetDecl(*this, Other.ValueWidget)
129 Записывает в ExtensionWidget значение FDetailWidgetDecl(*this, Other.ExtensionWidget)
130 Записывает в ResetToDefaultWidget значение FDetailWidgetDecl(*this, Other.ResetToDefaultWidget)
131 Записывает в WholeRowWidget значение FDetailWidgetDecl(*this, Other.WholeRowWidget)
132 Записывает в VisibilityAttr значение Other.VisibilityAttr
133 Записывает в IsEnabledAttr значение Other.IsEnabledAttr
134 Записывает в IsValueEnabledAttr значение Other.IsValueEnabledAttr
135 Записывает в FilterTextString значение Other.FilterTextString
136 Записывает в CopyMenuAction значение Other.CopyMenuAction
137 Записывает в PasteMenuAction значение Other.PasteMenuAction
138 Записывает в CustomMenuItems значение Other.CustomMenuItems
139 Записывает в RowTagName значение Other.RowTagName
140 Записывает в CustomResetToDefault значение Other.CustomResetToDefault
141 Записывает в EditConditionValue значение Other.EditConditionValue
142 Записывает в OnEditConditionValueChanged значение Other.OnEditConditionValueChanged
143 Записывает в CustomDragDropHandler значение Other.CustomDragDropHandler
144 Записывает в PropertyHandles значение Other.PropertyHandles
145 Возвращает *this
```

<a id="sym-1083312"></a>

## FDetailWidgetRow::~FDetailWidgetRow

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 148 · prototype

```
FDetailWidgetRow::~FDetailWidgetRow()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083313"></a>

## FDetailWidgetRow::GetRowName

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 151 · function

```
FName FDetailWidgetRow::GetRowName() const
```

AST · строки 151–151

```
151 Возвращает RowTagName
```

<a id="sym-1083314"></a>

## FDetailWidgetRow::GetCustomResetToDefault

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 152 · function

```
TOptional<FResetToDefaultOverride> FDetailWidgetRow::GetCustomResetToDefault() const
```

AST · строки 152–152

```
152 Возвращает CustomResetToDefault
```

<a id="sym-1083315"></a>

## FDetailWidgetRow::operator []

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 157 · function

```
FDetailWidgetRow & FDetailWidgetRow::operator [](TSharedRef<SWidget> InWidget)
```

Границы Ctags · строки 157–161

```
159 Записывает в WholeRowWidget.Widget значение InWidget
160 Возвращает *this
```

<a id="sym-1083316"></a>

## FDetailWidgetRow::WholeRowContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 166 · function

```
FDetailWidgetDecl & FDetailWidgetRow::WholeRowContent()
```

Границы Ctags · строки 166–169

```
168 Возвращает WholeRowWidget
```

<a id="sym-1083317"></a>

## FDetailWidgetRow::NameContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 174 · function

```
FDetailWidgetDecl & FDetailWidgetRow::NameContent()
```

Границы Ctags · строки 174–177

```
176 Возвращает NameWidget
```

<a id="sym-1083318"></a>

## FDetailWidgetRow::ValueContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 182 · function

```
FDetailWidgetDecl & FDetailWidgetRow::ValueContent()
```

Границы Ctags · строки 182–185

```
184 Возвращает ValueWidget
```

<a id="sym-1083319"></a>

## FDetailWidgetRow::ExtensionContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 190 · function

```
FDetailWidgetDecl & FDetailWidgetRow::ExtensionContent()
```

Границы Ctags · строки 190–193

```
192 Возвращает ExtensionWidget
```

<a id="sym-1083320"></a>

## FDetailWidgetRow::ResetToDefaultContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 198 · function

```
FDetailWidgetDecl & FDetailWidgetRow::ResetToDefaultContent()
```

Границы Ctags · строки 198–201

```
200 Возвращает ResetToDefaultWidget
```

<a id="sym-1083321"></a>

## FDetailWidgetRow::FilterString

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 206 · function

```
FDetailWidgetRow & FDetailWidgetRow::FilterString(const FText & InFilterString)
```

Границы Ctags · строки 206–210

```
208 Записывает в FilterTextString значение InFilterString
209 Возвращает *this
```

<a id="sym-1083322"></a>

## FDetailWidgetRow::Visibility

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 215 · function

```
FDetailWidgetRow & FDetailWidgetRow::Visibility(const TAttribute<EVisibility> & InVisibility)
```

Границы Ctags · строки 215–219

```
217 Записывает в VisibilityAttr значение InVisibility
218 Возвращает *this
```

<a id="sym-1083323"></a>

## FDetailWidgetRow::IsEnabled

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 224 · function

```
FDetailWidgetRow & FDetailWidgetRow::IsEnabled(const TAttribute<bool> & InIsEnabled)
```

Границы Ctags · строки 224–228

```
226 Записывает в IsEnabledAttr значение InIsEnabled
227 Возвращает *this
```

<a id="sym-1083324"></a>

## FDetailWidgetRow::IsValueEnabled

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 233 · function

```
FDetailWidgetRow & FDetailWidgetRow::IsValueEnabled(const TAttribute<bool> & InIsEnabled)
```

Границы Ctags · строки 233–237

```
235 Записывает в IsValueEnabledAttr значение InIsEnabled
236 Возвращает *this
```

<a id="sym-1083325"></a>

## FDetailWidgetRow::CopyAction

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 242 · function

```
FDetailWidgetRow & FDetailWidgetRow::CopyAction(const FUIAction & InCopyAction)
```

Границы Ctags · строки 242–246

```
244 Записывает в CopyMenuAction значение InCopyAction
245 Возвращает *this
```

<a id="sym-1083326"></a>

## FDetailWidgetRow::PasteAction

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 251 · function

```
FDetailWidgetRow & FDetailWidgetRow::PasteAction(const FUIAction & InPasteAction)
```

Границы Ctags · строки 251–255

```
253 Записывает в PasteMenuAction значение InPasteAction
254 Возвращает *this
```

<a id="sym-1083327"></a>

## FDetailWidgetRow::AddCustomContextMenuAction

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 260 · function

```
FDetailWidgetRow & FDetailWidgetRow::AddCustomContextMenuAction(const FUIAction & Action,const FText & Name,const FText & Tooltip=FText (),const FSlateIcon & SlateIcon=FSlateIcon ())
```

Границы Ctags · строки 260–264

```
262 Вызывает CustomMenuItems.Add(FCustomMenuData(Action, Name, Tooltip, SlateIcon))
263 Возвращает *this
```

<a id="sym-1083328"></a>

## FDetailWidgetRow::HasNameContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 266 · function

```
bool FDetailWidgetRow::HasNameContent() const
```

AST · строки 266–269

```
268 Возвращает NameWidget.Widget->GetType() != InvalidDetailWidgetName
```

<a id="sym-1083329"></a>

## FDetailWidgetRow::HasValueContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 271 · function

```
bool FDetailWidgetRow::HasValueContent() const
```

AST · строки 271–274

```
273 Возвращает ValueWidget.Widget->GetType() != InvalidDetailWidgetName
```

<a id="sym-1083330"></a>

## FDetailWidgetRow::HasExtensionContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 276 · function

```
bool FDetailWidgetRow::HasExtensionContent() const
```

AST · строки 276–279

```
278 Возвращает ExtensionWidget.Widget->GetType() != InvalidDetailWidgetName
```

<a id="sym-1083331"></a>

## FDetailWidgetRow::HasResetToDefaultContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 281 · function

```
bool FDetailWidgetRow::HasResetToDefaultContent() const
```

AST · строки 281–284

```
283 Возвращает ResetToDefaultWidget.Widget->GetType() != InvalidDetailWidgetName
```

<a id="sym-1083332"></a>

## FDetailWidgetRow::HasColumns

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 289 · function

```
bool FDetailWidgetRow::HasColumns() const
```

AST · строки 289–292

```
291 Возвращает HasNameContent() || HasValueContent()
```

<a id="sym-1083333"></a>

## FDetailWidgetRow::HasAnyContent

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 297 · function

```
bool FDetailWidgetRow::HasAnyContent() const
```

AST · строки 297–300

```
299 Возвращает WholeRowWidget.Widget->GetType() != InvalidDetailWidgetName || HasColumns() || HasResetToDefaultContent()
```

<a id="sym-1083334"></a>

## FDetailWidgetRow::IsCopyPasteBound

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 303 · function

```
bool FDetailWidgetRow::IsCopyPasteBound() const
```

AST · строки 303–306

```
305 Возвращает CopyMenuAction.ExecuteAction.IsBound() && PasteMenuAction.ExecuteAction.IsBound()
```

<a id="sym-1083335"></a>

## FDetailWidgetRow::IsPasteFromTextBound

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 309 · function

```
bool FDetailWidgetRow::IsPasteFromTextBound() const
```

AST · строки 309–312

```
311 Возвращает OnPasteFromTextDelegate.IsValid() && OnPasteFromTextDelegate.Pin()->IsBoundToObject(this)
```

<a id="sym-1083336"></a>

## FDetailWidgetRow::IsCopyToTextBound

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 315 · function

```
bool FDetailWidgetRow::IsCopyToTextBound() const
```

AST · строки 315–318

```
317 Возвращает OnCopyToTextDelegate.IsValid() && OnCopyToTextDelegate.Pin()->IsBoundToObject(this)
```

<a id="sym-1083337"></a>

## FDetailWidgetRow::RowTag

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 323 · function

```
FDetailWidgetRow & FDetailWidgetRow::RowTag(const FName & InRowTagName)
```

Границы Ctags · строки 323–327

```
325 Записывает в RowTagName значение InRowTagName
326 Возвращает *this
```

<a id="sym-1083338"></a>

## FDetailWidgetRow::OverrideResetToDefault

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 332 · function

```
FDetailWidgetRow & FDetailWidgetRow::OverrideResetToDefault(const FResetToDefaultOverride & InResetToDefaultOverride)
```

Границы Ctags · строки 332–336

```
334 Записывает в CustomResetToDefault значение InResetToDefaultOverride
335 Возвращает *this
```

<a id="sym-1083339"></a>

## FDetailWidgetRow::EditCondition

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 341 · function

```
FDetailWidgetRow & FDetailWidgetRow::EditCondition(TAttribute<bool> InEditConditionValue,FOnBooleanValueChanged InOnEditConditionValueChanged)
```

Границы Ctags · строки 341–346

```
343 Записывает в EditConditionValue значение InEditConditionValue
344 Записывает в OnEditConditionValueChanged значение InOnEditConditionValueChanged
345 Возвращает *this
```

<a id="sym-1083340"></a>

## FDetailWidgetRow::DragDropHandler

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 351 · function

```
FDetailWidgetRow & FDetailWidgetRow::DragDropHandler(TSharedPtr<IDetailDragDropHandler> InDragDropHandler)
```

Границы Ctags · строки 351–355

```
353 Записывает в CustomDragDropHandler значение InDragDropHandler
354 Возвращает *this
```

<a id="sym-1083341"></a>

## FDetailWidgetRow::PropertyHandleList

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 360 · function

```
FDetailWidgetRow & FDetailWidgetRow::PropertyHandleList(const TArray<TSharedPtr<IPropertyHandle>> & InPropertyHandles)
```

Границы Ctags · строки 360–364

```
362 Записывает в PropertyHandles значение InPropertyHandles
363 Возвращает *this
```

<a id="sym-1083342"></a>

## FDetailWidgetRow::GetPropertyHandles

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 369 · function

```
const TArray<TSharedPtr<IPropertyHandle>> & FDetailWidgetRow::GetPropertyHandles() const
```

Границы Ctags · строки 369–369

```
369 Возвращает PropertyHandles
```

<a id="sym-1083343"></a>

## FDetailWidgetRow::ShouldAutoExpand

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 376 · function

```
FDetailWidgetRow & FDetailWidgetRow::ShouldAutoExpand(bool bForceExpansion=true)
```

Границы Ctags · строки 376–380

```
378 Записывает в ForceAutoExpansion значение bForceExpansion
379 Возвращает *this
```

<a id="sym-1083344"></a>

## FDetailWidgetRow::FCustomMenuData::FCustomMenuData

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 412 · function

```
FDetailWidgetRow::FCustomMenuData::FCustomMenuData(const FUIAction & InAction,const FText & InName,const FText & InTooltip,const FSlateIcon & InSlateIcon)
```

AST · строки 412–417

```
413 Инициализирует — : Action(InAction) , Name(InName) , Tooltip(InTooltip) , SlateIcon(InSlateIcon)
417 Пустое тело функции.
```

<a id="sym-1083345"></a>

## FDetailWidgetRow::FCustomMenuData::FCustomMenuData

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 419 · function

```
FDetailWidgetRow::FCustomMenuData::FCustomMenuData(const FName InEntryName,const FUIAction & InAction,const FText & InName,const FText & InTooltip,const FSlateIcon & InSlateIcon)
```

AST · строки 419–425

```
420 Инициализирует — : EntryName(InEntryName) , Action(InAction) , Name(InName) , Tooltip(InTooltip) , SlateIcon(InSlateIcon)
425 Пустое тело функции.
```

<a id="sym-1083346"></a>

## FDetailWidgetRow::FCustomMenuData::GetEntryName

Source/Editor/PropertyEditor/Public/DetailWidgetRow.h, строка 434 · prototype

```
const FName FDetailWidgetRow::FCustomMenuData::GetEntryName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078419)

Комментарий исходника

```
Returns the EntryName if specified, otherwise derive from Name.
```

<a id="sym-1083347"></a>

## FDetailsDisplayManager::DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 24 · prototype

```
FDetailsDisplayManager::DECLARE_DELEGATE(FResetToDefault)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FResetToDefault). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1083348"></a>

## FDetailsDisplayManager::FDetailsDisplayManager

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 28 · prototype

```
FDetailsDisplayManager::FDetailsDisplayManager()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078421)

<a id="sym-1083349"></a>

## FDetailsDisplayManager::~FDetailsDisplayManager

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 30 · prototype

```
FDetailsDisplayManager::~FDetailsDisplayManager()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078422)

<a id="sym-1083350"></a>

## FDetailsDisplayManager::OverrideCreateCategoryNodes

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 32 · prototype

```
TOptional<bool> FDetailsDisplayManager::OverrideCreateCategoryNodes() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078423)

<a id="sym-1083351"></a>

## FDetailsDisplayManager::ShouldHideComponentEditor

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 37 · prototype

```
bool FDetailsDisplayManager::ShouldHideComponentEditor()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078424)

Комментарий исходника

```
Returns a boolean indicating if the Component Editor should be hidden
```

<a id="sym-1083352"></a>

## FDetailsDisplayManager::GetForceShowSubObjectEditor

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 43 · prototype

```
bool FDetailsDisplayManager::GetForceShowSubObjectEditor()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078443)

Комментарий исходника

```
Returns a boolean indicating whether the sub-object editor should show regardless of
any object filter preference settings this would override any value retrieved from ShouldHideComponentEditor.
```

<a id="sym-1083353"></a>

## FDetailsDisplayManager::ShouldShowCategoryMenu

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 49 · prototype

```
bool FDetailsDisplayManager::ShouldShowCategoryMenu()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078425)

Комментарий исходника

```
Returns a @code bool @endcode indicating whether this @code DetailsViewObjectFilter @endcode instance
should show a category menu
```

<a id="sym-1083354"></a>

## FDetailsDisplayManager::GetCategoryMenu

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 56 · prototype

```
TSharedPtr<SWidget> FDetailsDisplayManager::GetCategoryMenu(FName InCategoryObjectName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078426)

Комментарий исходника

```
Gets the category menu SWidget and returns a shared pointer to it

 @param InCategoryObjectName the name of the category
```

<a id="sym-1083355"></a>

## FDetailsDisplayManager::UpdateView

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 61 · prototype

```
void FDetailsDisplayManager::UpdateView() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078427)

Комментарий исходника

```
Updates the current details view
```

<a id="sym-1083356"></a>

## FDetailsDisplayManager::GetDetailsViewStyleKey

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 66 · prototype

```
const FDetailsViewStyleKey & FDetailsDisplayManager::GetDetailsViewStyleKey() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078428)

Комментарий исходника

```
Returns the @code FDetailsViewStyleKey @endcode that is the Key to the current FDetailsViewStyle style
```

<a id="sym-1083357"></a>

## FDetailsDisplayManager::SetIsOuterCategory

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 69 · prototype

```
void FDetailsDisplayManager::SetIsOuterCategory(bool bInIsOuterCategory)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078429)

Комментарий исходника

```
sets whether the currently active category is an Outer category
```

<a id="sym-1083358"></a>

## FDetailsDisplayManager::GetDetailsViewStyle

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 74 · prototype

```
const FDetailsViewStyle * FDetailsDisplayManager::GetDetailsViewStyle() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078430)

Комментарий исходника

```
Returns the @code FDetailsViewStyle @endcode that is the current FDetailsViewStyle style
```

<a id="sym-1083359"></a>

## FDetailsDisplayManager::GetIsScrollBarNeeded

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 81 · prototype

```
bool FDetailsDisplayManager::GetIsScrollBarNeeded() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078441)

Комментарий исходника

```
Returns a bool indicating whether or not the scrollbar is needed on the details view. Note that the "needed"
here means that in this value the work has been done to figure out if the scrollbar should show, and
anything can query this to see if it needs to alter the display accordingly
```

<a id="sym-1083360"></a>

## FDetailsDisplayManager::SetIsScrollBarNeeded

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 90 · prototype

```
void FDetailsDisplayManager::SetIsScrollBarNeeded(bool bInIsScrollBarNeeded)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078442)

Комментарий исходника

```
Set a bool indicating whether or not the scrollbar is needed on the details view. Note that the "needed"
here means that in this value the work has been done to figure out if the scrollbar should show, and
anything can query this to see if it needs to alter the display accordingly

@param bInIsScrollBarNeeded a bool indicating whether or not the scrollbar is Needed on the details view
```

<a id="sym-1083361"></a>

## FDetailsDisplayManager::GetTablePadding

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 95 · prototype

```
FMargin FDetailsDisplayManager::GetTablePadding() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078431)

Комментарий исходника

```
Returns the FMargin which provides the padding around the whole details view table
```

<a id="sym-1083362"></a>

## FDetailsDisplayManager::SupportsDetailTreeOverlay

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 100 · function

```
bool FDetailsDisplayManager::SupportsDetailTreeOverlay() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1083363"></a>

## FDetailsDisplayManager::ConstructDetailTreeOverlay

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 106 · prototype

```
TSharedRef<SWidget> FDetailsDisplayManager::ConstructDetailTreeOverlay()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078432)

Комментарий исходника

```
Returns a widget which will be put in an overlay slot which is over the detail tree portion of the widget.
@note Implementations must manage hit test visibility of the supplied widget carefully to prevent blocking UI interactions with the detail tree widgets.
```

<a id="sym-1083364"></a>

## FDetailsDisplayManager::AddEmptyCategoryToDetailLayoutIfNeeded

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 118 · prototype

```
bool FDetailsDisplayManager::AddEmptyCategoryToDetailLayoutIfNeeded(TSharedRef<FComplexPropertyNode> Node,TSharedRef<FDetailLayoutBuilderImpl> DetailLayoutBuilder)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078436)

Комментарий исходника

```
If TSharedRef<FComplexPropertyNode> Node has a valid UObject instance, add an empty properties
Category to the DetailLayoutBuilder

@param Node the FComplexPropertyNode that wil be added as a property to the new Category
@param DetailLayoutBuilder The FDetailLayoutBuilderImpl that will have a stub category added to it

@return true if the Category was successfully added to FDetailLayoutBuilderImpl& DetailLayoutBuilder,
else it returns false
```

<a id="sym-1083365"></a>

## FDetailsDisplayManager::GetPropertyUpdatedWidget

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 128 · prototype

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::GetPropertyUpdatedWidget(FResetToDefault ResetToDefault,bool bIsCategoryUpdateWidget=false,FName InCategoryObjectName=NAME_None)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078437)

Комментарий исходника

```
Returns a widget which will show in place of the reset to default button, or a nullptr if the default reset button should be used

@param ResetToDefault the delegate which should be called to reset the row to default
@param bIsCategoryUpdateWidget if true this widget builder is for a Category instead of a property within
@param InCategoryObjectName  the name of the UObject associated with the Category for the widget builder, if one exists, else it is NAME_NONE
```

<a id="sym-1083366"></a>

## FDetailsDisplayManager::GetPropertyUpdatedWidget

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 138 · prototype

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::GetPropertyUpdatedWidget(FResetToDefault ResetToDefault,TSharedRef<FEditPropertyChain> InEditorPropertyChain,FName InCategoryObjectName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078438)

Комментарий исходника

```
Returns a widget which will show in place of the reset to default button, or a nullptr if the default reset button should be used

@param ResetToDefault the delegate which should be called to reset the row to default
@param InEditorPropertyChain the FEditorPropertyChain for the FPropertyNode whose state is visualized by this  property updated widget 
@param InCategoryObjectName the name of the UObject for which the Category is displayed, if one is associated with the Category
```

<a id="sym-1083367"></a>

## FDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 145 · prototype

```
bool FDetailsDisplayManager::CanConstructPropertyUpdatedWidgetBuilder() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078439)

Комментарий исходника

```
If returning true, the row widgets (ie. SDetailSingleItemRow, SDetailCategoryTableRow) will call ConstructPropertyUpdatedWidgetBuilder.
Enables potentially expensive setup to be elided
```

<a id="sym-1083368"></a>

## FDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 152 · prototype

```
TSharedPtr<FPropertyUpdatedWidgetBuilder> FDetailsDisplayManager::ConstructPropertyUpdatedWidgetBuilder(const FConstructPropertyUpdatedWidgetBuilderArgs & Args)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078440)

Комментарий исходника

```
Returns a builder class which will generate a widget in place of the Extension widgets on an item row.
For non-item rows (ie. category), a widget will be placed in the same location
```

<a id="sym-1083369"></a>

## FDetailsDisplayManager::UpdatePropertyForCategory

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 154 · prototype

```
void FDetailsDisplayManager::UpdatePropertyForCategory(FName InCategoryObjectName,FProperty * Property,bool bAddProperty)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078433)

<a id="sym-1083370"></a>

## FDetailsDisplayManager::GetCategoryHasAnyUpdatedProperties

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 156 · prototype

```
bool FDetailsDisplayManager::GetCategoryHasAnyUpdatedProperties(FName InCategoryObjectName) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078434)

<a id="sym-1083371"></a>

## FDetailsDisplayManager::ShowEmptyCategoryIfRootUObjectHasNoPropertyData

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 164 · prototype

```
bool FDetailsDisplayManager::ShowEmptyCategoryIfRootUObjectHasNoPropertyData(UObject * InNode) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078435)

Комментарий исходника

```
Returns true if the specified UObject is a Root Node Object and should show an empty Category stub even if it
has no UProperty Data, else it returns false

@param InNode the @code UObject* @endcode which will be tested to see if it needs an empty category stub
```

<a id="sym-1083372"></a>

## FConstructPropertyUpdatedWidgetBuilderArgs::~FConstructPropertyUpdatedWidgetBuilderArgs

Source/Editor/PropertyEditor/Public/DetailsDisplayManager.h, строка 191 · prototype

```
FConstructPropertyUpdatedWidgetBuilderArgs::~FConstructPropertyUpdatedWidgetBuilderArgs()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078420)

<a id="sym-1083373"></a>

## FDetailsNameWidgetOverrideCustomization::FDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Public/DetailsNameWidgetOverrideCustomization.h, строка 19 · prototype

```
FDetailsNameWidgetOverrideCustomization::FDetailsNameWidgetOverrideCustomization()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078444)

Комментарий исходника

```
default constructor
```

<a id="sym-1083374"></a>

## FDetailsNameWidgetOverrideCustomization::~FDetailsNameWidgetOverrideCustomization

Source/Editor/PropertyEditor/Public/DetailsNameWidgetOverrideCustomization.h, строка 24 · prototype

```
FDetailsNameWidgetOverrideCustomization::~FDetailsNameWidgetOverrideCustomization()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083375"></a>

## FDetailsNameWidgetOverrideCustomization::CustomizeName

Source/Editor/PropertyEditor/Public/DetailsNameWidgetOverrideCustomization.h, строка 33 · prototype

```
TSharedRef<SWidget> FDetailsNameWidgetOverrideCustomization::CustomizeName(TSharedRef<SWidget> InnerNameContent,FPropertyPath & Path)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078445)

Комментарий исходника

```
@param InnerNameContent the unaltered content of the Name widget. It shows what would
be there normally with no modification by this customization
@param Path the FPropertyPath for the current property
@return the new TSharedRef<SWidget> for the Name widget if one is provided, else it returns
the default Name widget for the current property path
```

<a id="sym-1083376"></a>

## FDetailsViewArgs::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 143 · prototype

```
FDetailsViewArgs::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldForceHideProperty,const TSharedRef<IPropertyHandle> &)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldForceHideProperty,const TSharedRef<IPropertyHandle> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083377"></a>

## FDetailsViewArgs::FDetailsViewArgs

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 157 · function

```
FDetailsViewArgs::FDetailsViewArgs()
```

AST · строки 157–191

```
158 Инициализирует — : DefaultsOnlyVisibility(EEditDefaultsOnlyNodeVisibility::Show) , ScrollbarAlignment(HAlign_Right) , DetailsNameWidgetOverrideCustomization(nullptr) , ViewIdentifier(NAME_None) , ExpansionPersistenceMethod(EExpansionPersistenceMethod::Default) , NotifyHook(nullptr) , NameAreaSettings(ActorsUseNameArea) , ColumnWidth(.6f) , RightColumnMinWidth(22) , bUpdatesFromSelection(false) , bLockable(false) , bAllowSearch(true) , bHideSelectionTip(false) , bSearchInitialKeyFocus(false) , bShowPropertyMatrixButton(true) , bShowOptions(true) , bShowHeaders(true) , bShowObjectLabel(true) , bShowModifiedPropertiesOption(true) , bShowDifferingPropertiesOption(false) , bShowHiddenPropertiesWhilePlayingOption(true) , bCustomNameAreaLocation(false) , bCustomFilterAreaLocation(false) , bAllowFavoriteSystem(false) , bAllowMultipleTopLevelObjects(false) , bShowScrollBar(true) , bForceHiddenPropertyVisibility(false) , bShowKeyablePropertiesOption(true) , bShowAnimatedPropertiesOption(true) , bShowCustomFilterOption(false) , bShowSectionSelector(false) , bShowLooseProperties(false)
190 Пустое тело функции.
```

<a id="sym-1083378"></a>

## FDetailsViewArgs::FDetailsViewArgs

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 195 · function

```
FDetailsViewArgs::FDetailsViewArgs(const bool InUpdateFromSelection,const bool InLockable=false,const bool InAllowSearch=true,const ENameAreaSettings InNameAreaSettings=ActorsUseNameArea,const bool InHideSelectionTip=false,FNotifyHook * InNotifyHook=NULL,const bool InSearchInitialKeyFocus=false,FName InViewIdentifier=NAME_None)
```

AST · строки 195–213

```
203 Инициализирует — : FDetailsViewArgs()
205 Записывает в bUpdatesFromSelection значение InUpdateFromSelection
206 Записывает в bLockable значение InLockable
207 Записывает в bAllowSearch значение InAllowSearch
208 Записывает в NameAreaSettings значение InNameAreaSettings
209 Записывает в bHideSelectionTip значение InHideSelectionTip
210 Записывает в NotifyHook значение InNotifyHook
211 Записывает в bSearchInitialKeyFocus значение InSearchInitialKeyFocus
212 Записывает в ViewIdentifier значение InViewIdentifier
```

<a id="sym-1083379"></a>

## FDetailsViewArgs::FDetailsViewArgs

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 215 · prototype

```
FDetailsViewArgs::FDetailsViewArgs(const FDetailsViewArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1083380"></a>

## FDetailsViewArgs::operator =

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 216 · prototype

```
FDetailsViewArgs & FDetailsViewArgs::operator =(const FDetailsViewArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1083381"></a>

## FDetailsViewArgs::FDetailsViewArgs

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 220 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDetailsViewArgs::FDetailsViewArgs(const FDetailsViewArgs &)
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083382"></a>

## FDetailsViewArgs::operator =

Source/Editor/PropertyEditor/Public/DetailsViewArgs.h, строка 221 · prototype

```
FDetailsViewArgs & FDetailsViewArgs::operator =(const FDetailsViewArgs &)
```

Явное объявление · строки 221–221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1083383"></a>

## FDetailsViewObjectRoot::FDetailsViewObjectRoot

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 21 · function

```
FDetailsViewObjectRoot::FDetailsViewObjectRoot()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1083384"></a>

## FDetailsViewObjectRoot::FDetailsViewObjectRoot

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 24 · function

```
FDetailsViewObjectRoot::FDetailsViewObjectRoot(UObject * InObject)
```

Передаёт управление Objects.Add с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Objects.Add(InObject)
```

<a id="sym-1083385"></a>

## FDetailsViewObjectRoot::FDetailsViewObjectRoot

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 29 · function

```
FDetailsViewObjectRoot::FDetailsViewObjectRoot(TArray<UObject * > InObjects)
```

AST · строки 29–31

```
30 Инициализирует — : Objects(MoveTemp(InObjects))
31 Пустое тело функции.
```

<a id="sym-1083386"></a>

## FDetailsViewObjectFilter::FDetailsViewObjectFilter

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 45 · function

```
FDetailsViewObjectFilter::FDetailsViewObjectFilter()
```

AST · строки 45–48

```
47 Записывает в DisplayManager значение MakeShared<FDetailsDisplayManager>()
```

<a id="sym-1083387"></a>

## FDetailsViewObjectFilter::~FDetailsViewObjectFilter

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 50 · prototype

```
FDetailsViewObjectFilter::~FDetailsViewObjectFilter()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083388"></a>

## FDetailsViewObjectFilter::FilterObjects

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 60 · prototype

```
TArray<FDetailsViewObjectRoot> FDetailsViewObjectFilter::FilterObjects(const TArray<UObject * > & SourceObjects)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083389"></a>

## FDetailsViewObjectFilter::UpdateFilterView

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 63 · function

```
void FDetailsViewObjectFilter::UpdateFilterView() const
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1083390"></a>

## FDetailsViewObjectFilter::GetDisplayManager

Source/Editor/PropertyEditor/Public/DetailsViewObjectFilter.h, строка 70 · function

```
TSharedPtr<FDetailsDisplayManager> FDetailsViewObjectFilter::GetDisplayManager()
```

AST · строки 70–73

```
72 Возвращает DisplayManager
```

<a id="sym-1083391"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 17 · prototype

```
FDetailsViewStyleKey::FDetailsViewStyleKey()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078528)

Комментарий исходника

```
Default constructor for @code FDetailsViewStyleKey @endcode instances
```

<a id="sym-1083392"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 22 · prototype

```
FDetailsViewStyleKey::FDetailsViewStyleKey(FDetailsViewStyleKey & Key)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078529)

Комментарий исходника

```
Copy Constructor for @code FDetailsViewStyleKey @endcode instances
```

<a id="sym-1083393"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 27 · prototype

```
FDetailsViewStyleKey::FDetailsViewStyleKey(const FDetailsViewStyleKey & Key)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078530)

Комментарий исходника

```
const Copy Constructor for @code FDetailsViewStyleKey @endcode instances
```

<a id="sym-1083394"></a>

## FDetailsViewStyleKey::operator =

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 34 · prototype

```
FDetailsViewStyleKey & FDetailsViewStyleKey::operator =(FDetailsViewStyleKey & OtherStyleKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078531)

Комментарий исходника

```
Assignment operator for @code FDetailsViewStyleKey @endcode instances.

@param OtherStyleKey the key for the @code FDetailsViewStyleKey @endcode with which to initialize this @code FDetailsViewStyleKey @endcode
```

<a id="sym-1083395"></a>

## FDetailsViewStyleKey::operator =

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 41 · prototype

```
FDetailsViewStyleKey & FDetailsViewStyleKey::operator =(const FDetailsViewStyleKey & OtherStyleKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078532)

Комментарий исходника

```
const assignment operator @code FDetailsViewStyleKey @endcode instances.

@param OtherStyleKey the key for the @code FDetailsViewStyleKey @endcode with which to initialize this @code FDetailsViewStyleKey @endcode
```

<a id="sym-1083396"></a>

## FDetailsViewStyleKey::operator ==

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 43 · prototype

```
bool FDetailsViewStyleKey::operator ==(const FDetailsViewStyleKey & OtherStyleKey) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078533)

<a id="sym-1083397"></a>

## FDetailsViewStyleKey::GetName

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 48 · prototype

```
FName FDetailsViewStyleKey::GetName() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078534)

Комментарий исходника

```
Returns the FName Name of this @code FDetailsViewStyleKey @endcode
```

<a id="sym-1083398"></a>

## FDetailsViewStyleKey::FDetailsViewStyleKey

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 53 · prototype

```
FDetailsViewStyleKey::FDetailsViewStyleKey(FName InName)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078538)

Комментарий исходника

```
A constructor for @code FDetailsViewStyleKey @endcode instances which takes an FName InName to initialize the leu
```

<a id="sym-1083399"></a>

## FDetailsViewStyleKeys::Classic

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 71 · prototype

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Classic()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078535)

Комментарий исходника

```
Returns The Classic Details View style used in Unreal Engine 5.0 and prior, which has Categories displayed with no
padding between them and no built in horizontal space
```

<a id="sym-1083400"></a>

## FDetailsViewStyleKeys::Card

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 77 · prototype

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Card()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078536)

Комментарий исходника

```
Returns A Details View style which presents with the top level Categories in a card-like fashion, with space between
and around them.
```

<a id="sym-1083401"></a>

## FDetailsViewStyleKeys::Default

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 83 · prototype

```
const FDetailsViewStyleKey & FDetailsViewStyleKeys::Default()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078537)

Комментарий исходника

```
The @code Default @endcode Details View style should be used when an object has no interest in displaying its own custom
Details View and wants to default to whatever is the Primary Details View.
```

<a id="sym-1083402"></a>

## FDetailsViewStyleKeys::IsDefault

Source/Editor/PropertyEditor/Public/DetailsViewStyleKey.h, строка 90 · prototype

```
bool FDetailsViewStyleKeys::IsDefault(const FDetailsViewStyleKey & StyleKey)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078539)

Комментарий исходника

```
Returns true if the @code const FDetailsViewStyleKey& @endcode is the @code Default @endcode Key, else it returns false.

@param StyleKey a FDetailsViewStyleKey& to check whether it is the default
```

<a id="sym-1083403"></a>

## EditConditionEvaluator::IsPropertyEditable

Source/Editor/PropertyEditor/Public/EditConditionEvaluator.h, строка 29 · prototype

```
UE_EXPERIMENTAL (5.8,"The behavior of IsPropertyEditable may be subject to change in the future")bool EditConditionEvaluator::IsPropertyEditable(const FProperty * Property,const UScriptStruct * Struct,const void * Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1083404"></a>

## IDetailChildrenBuilder::~IDetailChildrenBuilder

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 24 · prototype

```
IDetailChildrenBuilder::~IDetailChildrenBuilder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083405"></a>

## IDetailChildrenBuilder::AddCustomBuilder

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 32 · prototype

```
IDetailChildrenBuilder & IDetailChildrenBuilder::AddCustomBuilder(TSharedRef<IDetailCustomNodeBuilder> InCustomBuilder)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083406"></a>

## IDetailChildrenBuilder::AddGroup

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 42 · prototype

```
IDetailGroup & IDetailChildrenBuilder::AddGroup(FName GroupName,const FText & LocalizedDisplayName,const bool bStartExpanded=false)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083407"></a>

## IDetailChildrenBuilder::GetGroup

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 50 · prototype

```
IDetailGroup * IDetailChildrenBuilder::GetGroup(FName GroupName)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083408"></a>

## IDetailChildrenBuilder::AddCustomRow

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 59 · prototype

```
FDetailWidgetRow & IDetailChildrenBuilder::AddCustomRow(const FText & SearchString)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083409"></a>

## IDetailChildrenBuilder::AddProperty

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 67 · prototype

```
IDetailPropertyRow & IDetailChildrenBuilder::AddProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083410"></a>

## IDetailChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 76 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,FName UniqueIdName=NAME_None)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083411"></a>

## IDetailChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 85 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083412"></a>

## IDetailChildrenBuilder::AddExternalObjectProperty

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 95 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083413"></a>

## IDetailChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 105 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalStructureProperty(TSharedRef<FStructOnScope> ChildStructure,FName PropertyName,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083414"></a>

## IDetailChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 106 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params=FAddPropertyParams ())
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083415"></a>

## IDetailChildrenBuilder::AddChildStructureProperty

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 107 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddChildStructureProperty(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params=FAddPropertyParams (),const FText & DisplayNameOverride=FText ())
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083416"></a>

## IDetailChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 115 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalStructure(TSharedRef<FStructOnScope> ChildStructure,FName UniqueIdName=NAME_None)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083417"></a>

## IDetailChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 116 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddExternalStructure(TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName=NAME_None)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083418"></a>

## IDetailChildrenBuilder::AddChildStructure

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 117 · prototype

```
IDetailPropertyRow * IDetailChildrenBuilder::AddChildStructure(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName=NAME_None,const FText & DisplayNameOverride=FText ())
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083419"></a>

## IDetailChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 125 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IDetailChildrenBuilder::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> ChildStructure)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083420"></a>

## IDetailChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 127 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> IDetailChildrenBuilder::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> ChildStructure)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083421"></a>

## IDetailChildrenBuilder::GenerateStructValueWidget

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 135 · prototype

```
TSharedRef<SWidget> IDetailChildrenBuilder::GenerateStructValueWidget(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083422"></a>

## IDetailChildrenBuilder::GetParentCategory

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 140 · prototype

```
IDetailCategoryBuilder & IDetailChildrenBuilder::GetParentCategory() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083423"></a>

## IDetailChildrenBuilder::GetParentGroup

Source/Editor/PropertyEditor/Public/IDetailChildrenBuilder.h, строка 145 · prototype

```
IDetailGroup * IDetailChildrenBuilder::GetParentGroup() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083424"></a>

## IDetailCustomNodeBuilder::~IDetailCustomNodeBuilder

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 18 · prototype

```
IDetailCustomNodeBuilder::~IDetailCustomNodeBuilder()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083425"></a>

## IDetailCustomNodeBuilder::SetOnRebuildChildren

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 25 · function

```
void IDetailCustomNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1083426"></a>

## IDetailCustomNodeBuilder::SetOnToggleExpansion

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 32 · function

```
void IDetailCustomNodeBuilder::SetOnToggleExpansion(FOnToggleNodeExpansion InOnToggleExpansion)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1083427"></a>

## IDetailCustomNodeBuilder::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 40 · prototype

```
void IDetailCustomNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083428"></a>

## IDetailCustomNodeBuilder::GenerateChildContent

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 47 · function

```
void IDetailCustomNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1083429"></a>

## IDetailCustomNodeBuilder::Tick

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 52 · function

```
void IDetailCustomNodeBuilder::Tick(float DeltaTime)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1083430"></a>

## IDetailCustomNodeBuilder::RequiresTick

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 57 · function

```
bool IDetailCustomNodeBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1083431"></a>

## IDetailCustomNodeBuilder::InitiallyCollapsed

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 62 · function

```
bool IDetailCustomNodeBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1083432"></a>

## IDetailCustomNodeBuilder::GetName

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 67 · prototype

```
FName IDetailCustomNodeBuilder::GetName() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083433"></a>

## IDetailCustomNodeBuilder::GetPropertyHandle

Source/Editor/PropertyEditor/Public/IDetailCustomNodeBuilder.h, строка 72 · function

```
TSharedPtr<IPropertyHandle> IDetailCustomNodeBuilder::GetPropertyHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 72–72

```
72 Возвращает nullptr
```

<a id="sym-1083434"></a>

## IDetailCustomization::~IDetailCustomization

Source/Editor/PropertyEditor/Public/IDetailCustomization.h, строка 14 · prototype

```
IDetailCustomization::~IDetailCustomization()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083435"></a>

## IDetailCustomization::PendingDelete

Source/Editor/PropertyEditor/Public/IDetailCustomization.h, строка 17 · function

```
void IDetailCustomization::PendingDelete()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1083436"></a>

## IDetailCustomization::CustomizeDetails

Source/Editor/PropertyEditor/Public/IDetailCustomization.h, строка 20 · prototype

```
void IDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083437"></a>

## IDetailCustomization::CustomizeDetails

Source/Editor/PropertyEditor/Public/IDetailCustomization.h, строка 26 · function

```
void IDetailCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-1083438"></a>

## IDetailDragDropHandler::~IDetailDragDropHandler

Source/Editor/PropertyEditor/Public/IDetailDragDropHandler.h, строка 15 · prototype

```
IDetailDragDropHandler::~IDetailDragDropHandler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083439"></a>

## IDetailDragDropHandler::CreateDragDropOperation

Source/Editor/PropertyEditor/Public/IDetailDragDropHandler.h, строка 18 · prototype

```
TSharedPtr<FDragDropOperation> IDetailDragDropHandler::CreateDragDropOperation() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083440"></a>

## IDetailDragDropHandler::AcceptDrop

Source/Editor/PropertyEditor/Public/IDetailDragDropHandler.h, строка 21 · prototype

```
bool IDetailDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083441"></a>

## IDetailDragDropHandler::CanAcceptDrop

Source/Editor/PropertyEditor/Public/IDetailDragDropHandler.h, строка 27 · prototype

```
TOptional<EItemDropZone> IDetailDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083442"></a>

## IDetailDragDropHandler::UseHandleWidget

Source/Editor/PropertyEditor/Public/IDetailDragDropHandler.h, строка 30 · function

```
bool IDetailDragDropHandler::UseHandleWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-1083443"></a>

## IDetailGroup::~IDetailGroup

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 28 · prototype

```
IDetailGroup::~IDetailGroup()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083444"></a>

## IDetailGroup::HeaderRow

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 35 · prototype

```
FDetailWidgetRow & IDetailGroup::HeaderRow()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083445"></a>

## IDetailGroup::HeaderProperty

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 40 · prototype

```
IDetailPropertyRow & IDetailGroup::HeaderProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083446"></a>

## IDetailGroup::AddWidgetRow

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 47 · prototype

```
FDetailWidgetRow & IDetailGroup::AddWidgetRow()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083447"></a>

## IDetailGroup::AddPropertyRow

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 54 · prototype

```
IDetailPropertyRow & IDetailGroup::AddPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083448"></a>

## IDetailGroup::AddExternalStructureProperty

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 61 · prototype

```
IDetailPropertyRow & IDetailGroup::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083449"></a>

## IDetailGroup::AddExternalObjectProperty

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 68 · prototype

```
IDetailPropertyRow & IDetailGroup::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083450"></a>

## IDetailGroup::AddGroup

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 77 · prototype

```
IDetailGroup & IDetailGroup::AddGroup(FName NewGroupName,const FText & InLocalizedDisplayName,bool bInStartExpanded=false)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083451"></a>

## IDetailGroup::GetToolTip

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 82 · prototype

```
const TOptional<FText> & IDetailGroup::GetToolTip() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083452"></a>

## IDetailGroup::SetToolTip

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 87 · prototype

```
void IDetailGroup::SetToolTip(const FText & ToolTip)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083453"></a>

## IDetailGroup::ToggleExpansion

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 94 · prototype

```
void IDetailGroup::ToggleExpansion(bool bExpand)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083454"></a>

## IDetailGroup::GetExpansionState

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 99 · prototype

```
bool IDetailGroup::GetExpansionState() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083455"></a>

## IDetailGroup::EnableReset

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 104 · prototype

```
void IDetailGroup::EnableReset(bool InValue)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083456"></a>

## IDetailGroup::DECLARE_MULTICAST_DELEGATE

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 109 · prototype

```
IDetailGroup::DECLARE_MULTICAST_DELEGATE(FDetailGroupReset)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FDetailGroupReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1083457"></a>

## IDetailGroup::GetOnDetailGroupReset

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 114 · prototype

```
FDetailGroupReset & IDetailGroup::GetOnDetailGroupReset()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083458"></a>

## IDetailGroup::GetGroupName

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 119 · prototype

```
FName IDetailGroup::GetGroupName() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083459"></a>

## IDetailGroup::GetNumChildren

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 124 · prototype

```
int32 IDetailGroup::GetNumChildren() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083460"></a>

## IDetailGroup::FindPropertyRow

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 129 · prototype

```
TSharedPtr<IDetailPropertyRow> IDetailGroup::FindPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083461"></a>

## IDetailGroup::SetDisplayMode

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 132 · prototype

```
void IDetailGroup::SetDisplayMode(EDetailGroupDisplayMode Mode)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083462"></a>

## IDetailGroup::OnPasteFromText

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 135 · function

```
TSharedPtr<FOnPasteFromText> IDetailGroup::OnPasteFromText() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 135–135

```
135 Возвращает nullptr
```

<a id="sym-1083463"></a>

## IDetailGroup::OnCopyToText

Source/Editor/PropertyEditor/Public/IDetailGroup.h, строка 138 · function

```
TSharedPtr<FOnCopyToText> IDetailGroup::OnCopyToText() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-1083464"></a>

## IDetailKeyframeHandler::~IDetailKeyframeHandler

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 31 · prototype

```
IDetailKeyframeHandler::~IDetailKeyframeHandler()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083465"></a>

## IDetailKeyframeHandler::IsPropertyKeyable

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 33 · prototype

```
bool IDetailKeyframeHandler::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083466"></a>

## IDetailKeyframeHandler::IsPropertyKeyingEnabled

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 35 · prototype

```
bool IDetailKeyframeHandler::IsPropertyKeyingEnabled() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083467"></a>

## IDetailKeyframeHandler::OnKeyPropertyClicked

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 37 · prototype

```
void IDetailKeyframeHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083468"></a>

## IDetailKeyframeHandler::IsPropertyAnimated

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 39 · prototype

```
bool IDetailKeyframeHandler::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083469"></a>

## IDetailKeyframeHandler::GetPropertyKeyedStatus

Source/Editor/PropertyEditor/Public/IDetailKeyframeHandler.h, строка 41 · function

```
EPropertyKeyedStatus IDetailKeyframeHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 41–41

```
41 Возвращает EPropertyKeyedStatus::NotKeyed
```

<a id="sym-1083470"></a>

## IDetailPropertyChildrenCustomizationHandler::~IDetailPropertyChildrenCustomizationHandler

Source/Editor/PropertyEditor/Public/IDetailPropertyChildrenCustomizationHandler.h, строка 14 · prototype

```
IDetailPropertyChildrenCustomizationHandler::~IDetailPropertyChildrenCustomizationHandler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083471"></a>

## IDetailPropertyChildrenCustomizationHandler::ShouldCustomizeChildren

Source/Editor/PropertyEditor/Public/IDetailPropertyChildrenCustomizationHandler.h, строка 17 · prototype

```
bool IDetailPropertyChildrenCustomizationHandler::ShouldCustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083472"></a>

## IDetailPropertyChildrenCustomizationHandler::CustomizeChildren

Source/Editor/PropertyEditor/Public/IDetailPropertyChildrenCustomizationHandler.h, строка 20 · function

```
void IDetailPropertyChildrenCustomizationHandler::CustomizeChildren(IDetailChildrenBuilder & ChildrenBuilder,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1083473"></a>

## IDetailPropertyExtensionHandler::~IDetailPropertyExtensionHandler

Source/Editor/PropertyEditor/Public/IDetailPropertyExtensionHandler.h, строка 15 · prototype

```
IDetailPropertyExtensionHandler::~IDetailPropertyExtensionHandler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083474"></a>

## IDetailPropertyExtensionHandler::IsPropertyExtendable

Source/Editor/PropertyEditor/Public/IDetailPropertyExtensionHandler.h, строка 17 · prototype

```
bool IDetailPropertyExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083475"></a>

## IDetailPropertyExtensionHandler::GenerateExtensionWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyExtensionHandler.h, строка 20 · function

```
TSharedRef<SWidget> IDetailPropertyExtensionHandler::GenerateExtensionWidget(const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 20–23

```
22 Возвращает SNullWidget::NullWidget
```

<a id="sym-1083476"></a>

## IDetailPropertyExtensionHandler::GenerateExtensionWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyExtensionHandler.h, строка 26 · function

```
TSharedRef<SWidget> IDetailPropertyExtensionHandler::GenerateExtensionWidget(const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST с фрагментами · строки 26–32

```
28 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Call old deprecated path for back-compat return GenerateExtensionWidget(InObjectClass, PropertyHandle);
31 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083477"></a>

## IDetailPropertyExtensionHandler::ExtendWidgetRow

Source/Editor/PropertyEditor/Public/IDetailPropertyExtensionHandler.h, строка 39 · function

```
void IDetailPropertyExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST с фрагментами · строки 39–52

```
41 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Call old deprecated path for back-compat TSharedRef<SWidget> ExtensionWidget = GenerateExtensionWidget(InDetailBuilder, InObjectClass, PropertyHandle);
44 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ExtensionWidget != SNullWidget::NullWidget)
48 Операция — InWidgetRow.ExtensionContent()[ ExtensionWidget ]
```

<a id="sym-1083478"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FIsResetToDefaultVisible,TSharedPtr<IPropertyHandle>)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsResetToDefaultVisible,TSharedPtr<IPropertyHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083479"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FResetToDefaultHandler,TSharedPtr<IPropertyHandle>)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FResetToDefaultHandler,TSharedPtr<IPropertyHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083480"></a>

## FResetToDefaultOverride::Create

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 33 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Create(FResetToDefaultHandler InResetToDefaultClicked,const bool InPropagateToChildren=false)
```

AST · строки 33–41

```
35 Объявляет — FResetToDefaultOverride ResetToDefault;
36 Записывает в ResetToDefault.bForceShow значение true
37 Записывает в ResetToDefault.OnClickedPropertyDelegate значение InResetToDefaultClicked
38 Записывает в ResetToDefault.bPropagateToChildren значение InPropagateToChildren
39 Записывает в ResetToDefault.bForceHide значение false
40 Возвращает ResetToDefault
```

<a id="sym-1083481"></a>

## FResetToDefaultOverride::Create

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 44 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Create(FIsResetToDefaultVisible InIsResetToDefaultVisible,FResetToDefaultHandler InResetToDefaultClicked,const bool InPropagateToChildren=false)
```

AST · строки 44–53

```
46 Объявляет — FResetToDefaultOverride ResetToDefault;
47 Записывает в ResetToDefault.bForceShow значение false
48 Записывает в ResetToDefault.IsVisiblePropertyDelegate значение InIsResetToDefaultVisible
49 Записывает в ResetToDefault.OnClickedPropertyDelegate значение InResetToDefaultClicked
50 Записывает в ResetToDefault.bPropagateToChildren значение InPropagateToChildren
51 Записывает в ResetToDefault.bForceHide значение false
52 Возвращает ResetToDefault
```

<a id="sym-1083482"></a>

## FResetToDefaultOverride::Create

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 56 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Create(TAttribute<bool> InIsResetToDefaultVisible,const bool InPropagateToChildren=false)
```

AST · строки 56–64

```
58 Объявляет — FResetToDefaultOverride ResetToDefault;
59 Записывает в ResetToDefault.bForceShow значение false
60 Записывает в ResetToDefault.IsVisibleAttribute значение InIsResetToDefaultVisible
61 Записывает в ResetToDefault.bPropagateToChildren значение InPropagateToChildren
62 Записывает в ResetToDefault.bForceHide значение false
63 Возвращает ResetToDefault
```

<a id="sym-1083483"></a>

## FResetToDefaultOverride::Create

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 67 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Create(TAttribute<bool> InIsResetToDefaultVisible,FSimpleDelegate InResetToDefaultClicked,const bool InPropagateToChildren=false)
```

AST · строки 67–76

```
69 Объявляет — FResetToDefaultOverride ResetToDefault;
70 Записывает в ResetToDefault.bForceShow значение false
71 Записывает в ResetToDefault.IsVisibleAttribute значение InIsResetToDefaultVisible
72 Записывает в ResetToDefault.OnClickedDelegate значение InResetToDefaultClicked
73 Записывает в ResetToDefault.bPropagateToChildren значение InPropagateToChildren
74 Записывает в ResetToDefault.bForceHide значение false
75 Возвращает ResetToDefault
```

<a id="sym-1083484"></a>

## FResetToDefaultOverride::Create

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 79 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Create(FSimpleDelegate InResetToDefaultClicked,const bool InPropagateToChildren=false)
```

AST · строки 79–87

```
81 Объявляет — FResetToDefaultOverride ResetToDefault;
82 Записывает в ResetToDefault.bForceShow значение true
83 Записывает в ResetToDefault.OnClickedDelegate значение InResetToDefaultClicked
84 Записывает в ResetToDefault.bPropagateToChildren значение InPropagateToChildren
85 Записывает в ResetToDefault.bForceHide значение false
86 Возвращает ResetToDefault
```

<a id="sym-1083485"></a>

## FResetToDefaultOverride::Hide

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 90 · function

```
FResetToDefaultOverride FResetToDefaultOverride::Hide(const bool InPropagateToChildren=false)
```

AST · строки 90–97

```
92 Объявляет — FResetToDefaultOverride HideResetToDefault;
93 Записывает в HideResetToDefault.bForceShow значение false
94 Записывает в HideResetToDefault.bForceHide значение true
95 Записывает в HideResetToDefault.bPropagateToChildren значение InPropagateToChildren
96 Возвращает HideResetToDefault
```

<a id="sym-1083486"></a>

## FResetToDefaultOverride::IsResetToDefaultVisible

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 100 · function

```
bool FResetToDefaultOverride::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> Property) const
```

AST · строки 100–123

```
102 Если (bForceShow)
104   Возвращает true
107 Если (bForceHide)
109   Возвращает false
112 Если (IsVisiblePropertyDelegate.IsBound())
114   Возвращает IsVisiblePropertyDelegate.Execute(Property)
117 Если (IsVisibleAttribute.IsSet())
119   Возвращает IsVisibleAttribute.Get()
122 Возвращает false
```

<a id="sym-1083487"></a>

## FResetToDefaultOverride::HasResetToDefaultHandler

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 126 · function

```
bool FResetToDefaultOverride::HasResetToDefaultHandler() const
```

AST · строки 126–129

```
128 Возвращает OnClickedPropertyDelegate.IsBound() || OnClickedDelegate.IsBound()
```

<a id="sym-1083488"></a>

## FResetToDefaultOverride::OnResetToDefaultClicked

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 132 · function

```
void FResetToDefaultOverride::OnResetToDefaultClicked(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 132–142

```
134 Если (PropertyHandle.IsValid() && OnClickedPropertyDelegate.IsBound())
136   Вызывает PropertyHandle->ExecuteCustomResetToDefault(*this)
138 Иначе
140   Вызывает OnClickedDelegate.ExecuteIfBound()
```

<a id="sym-1083489"></a>

## FResetToDefaultOverride::GetPropertyResetToDefaultDelegate

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 145 · function

```
FResetToDefaultHandler FResetToDefaultOverride::GetPropertyResetToDefaultDelegate() const
```

AST · строки 145–145

```
145 Возвращает OnClickedPropertyDelegate
```

<a id="sym-1083490"></a>

## FResetToDefaultOverride::PropagatesToChildren

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 148 · function

```
bool FResetToDefaultOverride::PropagatesToChildren() const
```

AST · строки 148–151

```
150 Возвращает bPropagateToChildren
```

<a id="sym-1083491"></a>

## IDetailPropertyRow::~IDetailPropertyRow

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 182 · prototype

```
IDetailPropertyRow::~IDetailPropertyRow()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083492"></a>

## IDetailPropertyRow::GetPropertyHandle

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 185 · prototype

```
TSharedPtr<IPropertyHandle> IDetailPropertyRow::GetPropertyHandle() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083493"></a>

## IDetailPropertyRow::DisplayName

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 192 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::DisplayName(const FText & InDisplayName)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083494"></a>

## IDetailPropertyRow::ToolTip

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 199 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::ToolTip(const FText & InToolTip)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083495"></a>

## IDetailPropertyRow::ShowPropertyButtons

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 206 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::ShowPropertyButtons(bool bShowPropertyButtons)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083496"></a>

## IDetailPropertyRow::EditCondition

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 217 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::EditCondition(TAttribute<bool> EditConditionValue,FOnBooleanValueChanged OnEditConditionValueChanged,ECustomEditConditionMode EditConditionMode=ECustomEditConditionMode::Override)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083497"></a>

## IDetailPropertyRow::EditConditionHides

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 224 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::EditConditionHides(bool bEditConditionHidesValue)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083498"></a>

## IDetailPropertyRow::IsEnabled

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 231 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::IsEnabled(TAttribute<bool> InIsEnabled)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083499"></a>

## IDetailPropertyRow::ShouldAutoExpand

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 239 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::ShouldAutoExpand(bool bForceExpansion=true)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083500"></a>

## IDetailPropertyRow::Visibility

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 246 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::Visibility(TAttribute<EVisibility> Visibility)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083501"></a>

## IDetailPropertyRow::OverrideResetToDefault

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 253 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::OverrideResetToDefault(const FResetToDefaultOverride & ResetToDefault)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083502"></a>

## IDetailPropertyRow::DragDropHandler

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 260 · prototype

```
IDetailPropertyRow & IDetailPropertyRow::DragDropHandler(TSharedPtr<IDetailDragDropHandler> InDragDropHandler)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083503"></a>

## IDetailPropertyRow::IsExpanded

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 267 · prototype

```
bool IDetailPropertyRow::IsExpanded() const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083504"></a>

## IDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 275 · prototype

```
void IDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,bool bAddWidgetDecoration=false)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083505"></a>

## IDetailPropertyRow::GetDefaultWidgets

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 284 · prototype

```
void IDetailPropertyRow::GetDefaultWidgets(TSharedPtr<SWidget> & OutNameWidget,TSharedPtr<SWidget> & OutValueWidget,FDetailWidgetRow & Row,bool bAddWidgetDecoration=false)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083506"></a>

## IDetailPropertyRow::CustomWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 292 · prototype

```
FDetailWidgetRow & IDetailPropertyRow::CustomWidget(bool bShowChildren=false)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083507"></a>

## IDetailPropertyRow::CustomNameWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 299 · prototype

```
FDetailWidgetDecl * IDetailPropertyRow::CustomNameWidget()
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083508"></a>

## IDetailPropertyRow::CustomValueWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 306 · prototype

```
FDetailWidgetDecl * IDetailPropertyRow::CustomValueWidget()
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083509"></a>

## IDetailPropertyRow::CustomResetToDefaultWidget

Source/Editor/PropertyEditor/Public/IDetailPropertyRow.h, строка 313 · prototype

```
FDetailWidgetDecl * IDetailPropertyRow::CustomResetToDefaultWidget()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083510"></a>

## IDetailRootObjectCustomization::~IDetailRootObjectCustomization

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 32 · prototype

```
IDetailRootObjectCustomization::~IDetailRootObjectCustomization()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083511"></a>

## IDetailRootObjectCustomization::CustomizeObjectHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 39 · function

```
TSharedPtr<SWidget> IDetailRootObjectCustomization::CustomizeObjectHeader(const FDetailsObjectSet & InRootObjectSet)
```

AST с фрагментами · строки 39–44

```
41 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CustomizeObjectHeader(InRootObjectSet.RootObjects[0]);
43 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083512"></a>

## IDetailRootObjectCustomization::CustomizeObjectHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 52 · function

```
TSharedPtr<SWidget> IDetailRootObjectCustomization::CustomizeObjectHeader(const FDetailsObjectSet & InRootObjectSet,const TSharedPtr<ITableRow> & InTableRow)
```

AST с фрагментами · строки 52–57

```
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CustomizeObjectHeader(InRootObjectSet.RootObjects[0], InTableRow);
56 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083513"></a>

## IDetailRootObjectCustomization::AreObjectsVisible

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 62 · function

```
bool IDetailRootObjectCustomization::AreObjectsVisible(const FDetailsObjectSet & InRootObjectSet) const
```

AST с фрагментами · строки 62–67

```
64 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsObjectVisible(InRootObjectSet.RootObjects[0]);
66 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083514"></a>

## IDetailRootObjectCustomization::ShouldDisplayHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 74 · function

```
bool IDetailRootObjectCustomization::ShouldDisplayHeader(const FDetailsObjectSet & InRootObjectSet) const
```

AST с фрагментами · строки 74–79

```
76 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ShouldDisplayHeader(InRootObjectSet.RootObjects[0]);
78 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083515"></a>

## IDetailRootObjectCustomization::CustomizeObjectHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 82 · function

```
TSharedPtr<SWidget> IDetailRootObjectCustomization::CustomizeObjectHeader(const UObject * InRootObject)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–85

```
84 Возвращает nullptr
```

<a id="sym-1083516"></a>

## IDetailRootObjectCustomization::CustomizeObjectHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 88 · function

```
TSharedPtr<SWidget> IDetailRootObjectCustomization::CustomizeObjectHeader(const UObject * InRootObject,const TSharedPtr<ITableRow> & InTableRow)
```

AST с фрагментами · строки 88–93

```
90 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CustomizeObjectHeader(InRootObject);
92 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1083517"></a>

## IDetailRootObjectCustomization::IsObjectVisible

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 96 · function

```
bool IDetailRootObjectCustomization::IsObjectVisible(const UObject * InRootObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-1083518"></a>

## IDetailRootObjectCustomization::ShouldDisplayHeader

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 99 · function

```
bool IDetailRootObjectCustomization::ShouldDisplayHeader(const UObject * InRootObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-1083519"></a>

## IDetailRootObjectCustomization::GetExpansionArrowUsage

Source/Editor/PropertyEditor/Public/IDetailRootObjectCustomization.h, строка 107 · function

```
EExpansionArrowUsage IDetailRootObjectCustomization::GetExpansionArrowUsage() const
```

AST · строки 107–111

```
110 Возвращает EExpansionArrowUsage::None
```

<a id="sym-1083520"></a>

## FNodeWidgetLayoutData::FNodeWidgetLayoutData

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 28 · function

```
FNodeWidgetLayoutData::FNodeWidgetLayoutData()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1083521"></a>

## FNodeWidgetLayoutData::FNodeWidgetLayoutData

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 32 · function

```
FNodeWidgetLayoutData::FNodeWidgetLayoutData(EHorizontalAlignment InHorizontalAlignment,EVerticalAlignment InVerticalAlignment,TOptional<float> InMinWidth,TOptional<float> InMaxWidth)
```

AST · строки 32–38

```
33 Инициализирует — : HorizontalAlignment(InHorizontalAlignment) , VerticalAlignment(InVerticalAlignment) , MinWidth(InMinWidth) , MaxWidth(InMaxWidth)
37 Пустое тело функции.
```

<a id="sym-1083522"></a>

## FNodeWidgetActionsCustomMenuData::FNodeWidgetActionsCustomMenuData

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 56 · function

```
FNodeWidgetActionsCustomMenuData::FNodeWidgetActionsCustomMenuData(const FUIAction & InAction,const FText & InName,const FText & InTooltip,const FSlateIcon & InSlateIcon)
```

AST · строки 56–62

```
57 Инициализирует — : Action(InAction) , Name(InName) , Tooltip(InTooltip) , SlateIcon(InSlateIcon)
61 Пустое тело функции.
```

<a id="sym-1083523"></a>

## IDetailTreeNode::~IDetailTreeNode

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 121 · prototype

```
IDetailTreeNode::~IDetailTreeNode()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083524"></a>

## IDetailTreeNode::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 126 · prototype

```
TSharedPtr<class IDetailsView> IDetailTreeNode::GetNodeDetailsViewSharedPtr() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083525"></a>

## IDetailTreeNode::GetNodeDetailsView

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 129 · function

```
class:IDetailsView * IDetailTreeNode::GetNodeDetailsView() const
```

AST · строки 129–132

```
131 Возвращает GetNodeDetailsViewSharedPtr().Get()
```

<a id="sym-1083526"></a>

## IDetailTreeNode::GetNodeType

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 137 · prototype

```
EDetailNodeType IDetailTreeNode::GetNodeType() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083527"></a>

## IDetailTreeNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 144 · prototype

```
TSharedPtr<IPropertyHandle> IDetailTreeNode::CreatePropertyHandle() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083528"></a>

## IDetailTreeNode::CreateNodeWidgets

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 151 · prototype

```
FNodeWidgets IDetailTreeNode::CreateNodeWidgets() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083529"></a>

## IDetailTreeNode::GetChildren

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 160 · prototype

```
void IDetailTreeNode::GetChildren(TArray<TSharedRef<IDetailTreeNode>> & OutChildren,const bool & bInIgnoreVisibility=false)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083530"></a>

## IDetailTreeNode::GetNodeName

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 166 · prototype

```
FName IDetailTreeNode::GetNodeName() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083531"></a>

## IDetailTreeNode::GetRow

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 171 · prototype

```
TSharedPtr<class IDetailPropertyRow> IDetailTreeNode::GetRow() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083532"></a>

## IDetailTreeNode::GetFilterStrings

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 176 · prototype

```
void IDetailTreeNode::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083533"></a>

## IDetailTreeNode::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Public/IDetailTreeNode.h, строка 181 · prototype

```
bool IDetailTreeNode::GetInitiallyCollapsed() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083534"></a>

## IDetailsView::SetOnObjectArrayChanged

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 39 · prototype

```
void IDetailsView::SetOnObjectArrayChanged(FOnObjectArrayChanged OnObjectArrayChangedDelegate)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083535"></a>

## IDetailsView::GetSelectedObjects

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 42 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & IDetailsView::GetSelectedObjects() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083536"></a>

## IDetailsView::GetSelectedActors

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 45 · prototype

```
const TArray<TWeakObjectPtr<AActor>> & IDetailsView::GetSelectedActors() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083537"></a>

## IDetailsView::GetSelectedActorInfo

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 48 · prototype

```
const struct FSelectedActorInfo & IDetailsView::GetSelectedActorInfo() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083538"></a>

## IDetailsView::HasClassDefaultObject

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 51 · prototype

```
bool IDetailsView::HasClassDefaultObject() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083539"></a>

## IDetailsView::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 59 · prototype

```
void IDetailsView::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083540"></a>

## IDetailsView::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 60 · prototype

```
void IDetailsView::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083541"></a>

## IDetailsView::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 67 · prototype

```
void IDetailsView::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083542"></a>

## IDetailsView::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 68 · prototype

```
void IDetailsView::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083543"></a>

## IDetailsView::SetRootObjectCustomizationInstance

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 76 · prototype

```
void IDetailsView::SetRootObjectCustomizationInstance(TSharedPtr<IDetailRootObjectCustomization> InRootObjectCustomization)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083544"></a>

## IDetailsView::SetObjects

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 85 · prototype

```
void IDetailsView::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083545"></a>

## IDetailsView::SetObjects

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 86 · prototype

```
void IDetailsView::SetObjects(const TArray<TWeakObjectPtr<UObject>> & InObjects,bool bForceRefresh=false,bool bOverrideLock=false)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083546"></a>

## IDetailsView::SetObject

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 94 · prototype

```
void IDetailsView::SetObject(UObject * InObject,bool bForceRefresh=false)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083547"></a>

## IDetailsView::RemoveInvalidObjects

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 97 · prototype

```
void IDetailsView::RemoveInvalidObjects()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083548"></a>

## IDetailsView::SetObjectPackageOverrides

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 100 · prototype

```
void IDetailsView::SetObjectPackageOverrides(const TMap<TWeakObjectPtr<UObject>,TWeakObjectPtr<UPackage>> & InMapping)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083549"></a>

## IDetailsView::IsLocked

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 105 · prototype

```
bool IDetailsView::IsLocked() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083550"></a>

## IDetailsView::IsUpdatable

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 110 · prototype

```
bool IDetailsView::IsUpdatable() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083551"></a>

## IDetailsView::HasActiveSearch

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 115 · prototype

```
bool IDetailsView::HasActiveSearch() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083552"></a>

## IDetailsView::ClearSearch

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 120 · prototype

```
void IDetailsView::ClearSearch()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083553"></a>

## IDetailsView::SetSearchText

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 125 · prototype

```
void IDetailsView::SetSearchText(const FText & InSearch)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083554"></a>

## IDetailsView::GetNumVisibleTopLevelObjects

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 131 · prototype

```
int32 IDetailsView::GetNumVisibleTopLevelObjects() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083555"></a>

## IDetailsView::GetIdentifier

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 134 · prototype

```
FName IDetailsView::GetIdentifier() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083556"></a>

## IDetailsView::SetIsPropertyVisibleDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 139 · prototype

```
void IDetailsView::SetIsPropertyVisibleDelegate(FIsPropertyVisible InIsPropertyVisible)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083557"></a>

## IDetailsView::GetIsPropertyVisibleDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 140 · prototype

```
FIsPropertyVisible & IDetailsView::GetIsPropertyVisibleDelegate()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083558"></a>

## IDetailsView::SetIsPropertyReadOnlyDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 145 · prototype

```
void IDetailsView::SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly InIsPropertyReadOnly)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083559"></a>

## IDetailsView::GetIsPropertyReadOnlyDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 146 · prototype

```
FIsPropertyReadOnly & IDetailsView::GetIsPropertyReadOnlyDelegate()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083560"></a>

## IDetailsView::SetIsCustomRowVisibleDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 151 · prototype

```
void IDetailsView::SetIsCustomRowVisibleDelegate(FIsCustomRowVisible InIsCustomRowVisible)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083561"></a>

## IDetailsView::GetIsCustomRowVisibleDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 152 · prototype

```
FIsCustomRowVisible & IDetailsView::GetIsCustomRowVisibleDelegate()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083562"></a>

## IDetailsView::SetIsCustomRowReadOnlyDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 157 · prototype

```
void IDetailsView::SetIsCustomRowReadOnlyDelegate(FIsCustomRowReadOnly InIsCustomRowVisible)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083563"></a>

## IDetailsView::GetIsCustomRowReadOnlyDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 158 · prototype

```
FIsCustomRowReadOnly & IDetailsView::GetIsCustomRowReadOnlyDelegate()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083564"></a>

## IDetailsView::SetGenericLayoutDetailsDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 163 · prototype

```
void IDetailsView::SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance OnGetGenericDetails)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083565"></a>

## IDetailsView::GetGenericLayoutDetailsDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 164 · prototype

```
FOnGetDetailCustomizationInstance & IDetailsView::GetGenericLayoutDetailsDelegate()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083566"></a>

## IDetailsView::SetIsPropertyEditingEnabledDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 169 · prototype

```
void IDetailsView::SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled IsPropertyEditingEnabled)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083567"></a>

## IDetailsView::GetIsPropertyEditingEnabledDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 170 · prototype

```
FIsPropertyEditingEnabled & IDetailsView::GetIsPropertyEditingEnabledDelegate()
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083568"></a>

## IDetailsView::SetKeyframeHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 172 · prototype

```
void IDetailsView::SetKeyframeHandler(TSharedPtr<IDetailKeyframeHandler> InKeyframeHandler)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083569"></a>

## IDetailsView::GetKeyframeHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 173 · prototype

```
TSharedPtr<IDetailKeyframeHandler> IDetailsView::GetKeyframeHandler() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083570"></a>

## IDetailsView::SetExtensionHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 175 · prototype

```
void IDetailsView::SetExtensionHandler(TSharedPtr<IDetailPropertyExtensionHandler> InExtensionHandler)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083571"></a>

## IDetailsView::GetExtensionHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 176 · prototype

```
TSharedPtr<IDetailPropertyExtensionHandler> IDetailsView::GetExtensionHandler() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083572"></a>

## IDetailsView::SetChildrenCustomizationHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 178 · prototype

```
void IDetailsView::SetChildrenCustomizationHandler(TSharedPtr<IDetailPropertyChildrenCustomizationHandler> InExtensionHandler)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083573"></a>

## IDetailsView::GetChildrenCustomizationHandler

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 179 · prototype

```
TSharedPtr<IDetailPropertyChildrenCustomizationHandler> IDetailsView::GetChildrenCustomizationHandler() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083574"></a>

## IDetailsView::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 184 · prototype

```
bool IDetailsView::IsPropertyEditingEnabled() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083575"></a>

## IDetailsView::OnFinishedChangingProperties

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 191 · prototype

```
FOnFinishedChangingProperties & IDetailsView::OnFinishedChangingProperties() const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083576"></a>

## IDetailsView::HideFilterArea

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 196 · prototype

```
void IDetailsView::HideFilterArea(bool bIsVisible)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083577"></a>

## IDetailsView::GetPropertiesInOrderDisplayed

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 201 · prototype

```
TArray<FPropertyPath> IDetailsView::GetPropertiesInOrderDisplayed() const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083578"></a>

## IDetailsView::GetPropertyRowNumbers

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 208 · prototype

```
TArray<TPair<int32,FPropertyPath>> IDetailsView::GetPropertyRowNumbers() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083579"></a>

## IDetailsView::GetPaintSpacePropertyBounds

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 213 · function

```
FSlateRect IDetailsView::GetPaintSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool IncludeChildren=true) const
```

Возвращает результат FSlateRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает FSlateRect()
```

<a id="sym-1083580"></a>

## IDetailsView::GetTickSpacePropertyBounds

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 218 · function

```
FSlateRect IDetailsView::GetTickSpacePropertyBounds(const TSharedRef<FDetailTreeNode> & InDetailTreeNode,bool IncludeChildren=true) const
```

Возвращает результат FSlateRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает FSlateRect()
```

<a id="sym-1083581"></a>

## IDetailsView::IsAncestorCollapsed

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 223 · function

```
bool IDetailsView::IsAncestorCollapsed(const TSharedRef<IDetailTreeNode> & Node) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–223

```
223 Возвращает false
```

<a id="sym-1083582"></a>

## IDetailsView::CountRows

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 228 · prototype

```
int32 IDetailsView::CountRows() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083583"></a>

## IDetailsView::HighlightProperty

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 233 · prototype

```
void IDetailsView::HighlightProperty(const FPropertyPath & Property)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083584"></a>

## IDetailsView::ScrollPropertyIntoView

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 238 · prototype

```
void IDetailsView::ScrollPropertyIntoView(const FPropertyPath & Property,bool bExpandProperty=false)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083585"></a>

## IDetailsView::ShowAllAdvancedProperties

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 243 · prototype

```
void IDetailsView::ShowAllAdvancedProperties()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083586"></a>

## IDetailsView::SetRootExpansionStates

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 251 · prototype

```
void IDetailsView::SetRootExpansionStates(const bool bExpand,const bool bRecurse)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083587"></a>

## IDetailsView::RefreshRootObjectVisibility

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 257 · prototype

```
void IDetailsView::RefreshRootObjectVisibility()
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083588"></a>

## IDetailsView::SetOnDisplayedPropertiesChanged

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 261 · prototype

```
void IDetailsView::SetOnDisplayedPropertiesChanged(FOnDisplayedPropertiesChanged InOnDisplayedPropertiesChangedDelegate)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083589"></a>

## IDetailsView::GetOnDisplayedPropertiesChanged

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 262 · prototype

```
FOnDisplayedPropertiesChanged & IDetailsView::GetOnDisplayedPropertiesChanged()
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083590"></a>

## IDetailsView::SetDisableCustomDetailLayouts

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 267 · prototype

```
void IDetailsView::SetDisableCustomDetailLayouts(bool bInDisableCustomDetailLayouts)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083591"></a>

## IDetailsView::UpdatePropertyAllowList

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 272 · prototype

```
void IDetailsView::UpdatePropertyAllowList(const TSet<FPropertyPath> & InAllowedProperties)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083592"></a>

## IDetailsView::GetNameAreaWidget

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 275 · prototype

```
TSharedPtr<SWidget> IDetailsView::GetNameAreaWidget()
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083593"></a>

## IDetailsView::SetNameAreaCustomContent

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 278 · prototype

```
void IDetailsView::SetNameAreaCustomContent(TSharedRef<SWidget> & InCustomContent)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083594"></a>

## IDetailsView::GetFilterAreaWidget

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 281 · prototype

```
TSharedPtr<SWidget> IDetailsView::GetFilterAreaWidget()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083595"></a>

## IDetailsView::GetHostCommandList

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 284 · prototype

```
TSharedPtr<FUICommandList> IDetailsView::GetHostCommandList() const
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083596"></a>

## IDetailsView::GetHostTabManager

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 287 · prototype

```
TSharedPtr<FTabManager> IDetailsView::GetHostTabManager() const
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083597"></a>

## IDetailsView::SetHostTabManager

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 290 · prototype

```
void IDetailsView::SetHostTabManager(TSharedPtr<FTabManager> InTabManager)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083598"></a>

## IDetailsView::RequestForceRefresh

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 293 · prototype

```
void IDetailsView::RequestForceRefresh()
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083599"></a>

## IDetailsView::ForceRefresh

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 296 · prototype

```
void IDetailsView::ForceRefresh()
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083600"></a>

## IDetailsView::InvalidateCachedState

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 299 · function

```
void IDetailsView::InvalidateCachedState()
```

Передаёт управление ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает ForceRefresh()
```

<a id="sym-1083601"></a>

## IDetailsView::SetObjectFilter

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 305 · prototype

```
void IDetailsView::SetObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InFilter)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083602"></a>

## IDetailsView::SetClassViewerFilters

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 308 · prototype

```
void IDetailsView::SetClassViewerFilters(const TArray<TSharedRef<IClassViewerFilter>> & InFilters)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083603"></a>

## IDetailsView::SetCustomFilterDelegate

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 311 · prototype

```
void IDetailsView::SetCustomFilterDelegate(FSimpleDelegate InDelegate)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083604"></a>

## IDetailsView::SetCustomFilterLabel

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 313 · prototype

```
void IDetailsView::SetCustomFilterLabel(FText InText)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083605"></a>

## IDetailsView::SetCustomValidatePropertyNodesFunction

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 317 · prototype

```
void IDetailsView::SetCustomValidatePropertyNodesFunction(FOnValidateDetailsViewPropertyNodes InCustomValidatePropertyNodesFunction)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083606"></a>

## IDetailsView::GetRightColumnMinWidth

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 320 · prototype

```
float IDetailsView::GetRightColumnMinWidth() const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083607"></a>

## IDetailsView::SetRightColumnMinWidth

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 322 · prototype

```
void IDetailsView::SetRightColumnMinWidth(float InMinWidth)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083608"></a>

## IDetailsView::UpdateStyleKey

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 327 · prototype

```
void IDetailsView::UpdateStyleKey()
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083609"></a>

## IDetailsView::GetStyleKey

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 332 · prototype

```
const FDetailsViewStyleKey & IDetailsView::GetStyleKey()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083610"></a>

## IDetailsView::IsDefaultStyle

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 337 · prototype

```
bool IDetailsView::IsDefaultStyle() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083611"></a>

## IDetailsView::GetScrollDistance

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 341 · prototype

```
FVector2D IDetailsView::GetScrollDistance()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083612"></a>

## IDetailsView::GetScrollDistanceRemaining

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 342 · prototype

```
FVector2D IDetailsView::GetScrollDistanceRemaining()
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083613"></a>

## IDetailsView::GetScrollWidget

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 343 · prototype

```
TSharedRef<SWidget> IDetailsView::GetScrollWidget()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083614"></a>

## IDetailsView::ResetToDefaultSection

Source/Editor/PropertyEditor/Public/IDetailsView.h, строка 351 · prototype

```
bool IDetailsView::ResetToDefaultSection()
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083615"></a>

## IPropertyChangeListener::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/IPropertyChangeListener.h, строка 29 · prototype

```
IPropertyChangeListener::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPropertyChanged,const TArray<UObject * > &,const class IPropertyHandle &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyChanged,const TArray<UObject * > &,const class IPropertyHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1083616"></a>

## IPropertyChangeListener::SetObject

Source/Editor/PropertyEditor/Public/IPropertyChangeListener.h, строка 37 · prototype

```
void IPropertyChangeListener::SetObject(UObject & Object,const FPropertyListenerSettings & InPropertyListenerSettings)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083617"></a>

## IPropertyChangeListener::ScanForChanges

Source/Editor/PropertyEditor/Public/IPropertyChangeListener.h, строка 45 · prototype

```
bool IPropertyChangeListener::ScanForChanges(bool bRecacheNewValues=true)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083618"></a>

## IPropertyChangeListener::TriggerAllPropertiesChangedDelegate

Source/Editor/PropertyEditor/Public/IPropertyChangeListener.h, строка 50 · prototype

```
void IPropertyChangeListener::TriggerAllPropertiesChangedDelegate()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083619"></a>

## IPropertyChangeListener::GetOnPropertyChangedDelegate

Source/Editor/PropertyEditor/Public/IPropertyChangeListener.h, строка 55 · prototype

```
FOnPropertyChanged & IPropertyChangeListener::GetOnPropertyChangedDelegate()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083620"></a>

## FPropertyRowGeneratorArgs::FPropertyRowGeneratorArgs

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 18 · function

```
FPropertyRowGeneratorArgs::FPropertyRowGeneratorArgs()
```

AST · строки 18–24

```
19 Инициализирует — : NotifyHook(nullptr) , DefaultsOnlyVisibility(EEditDefaultsOnlyNodeVisibility::Show) , bAllowMultipleTopLevelObjects(false) , bShouldShowHiddenProperties(false) , bAllowEditingClassDefaultObjects(true)
24 Пустое тело функции.
```

<a id="sym-1083621"></a>

## IPropertyRowGenerator::~IPropertyRowGenerator

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 45 · prototype

```
IPropertyRowGenerator::~IPropertyRowGenerator()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083622"></a>

## IPropertyRowGenerator::SetObjects

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 52 · prototype

```
void IPropertyRowGenerator::SetObjects(const TArray<UObject * > & InObjects)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083623"></a>

## IPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 59 · prototype

```
void IPropertyRowGenerator::SetStructure(const TSharedPtr<FStructOnScope> & InStruct)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083624"></a>

## IPropertyRowGenerator::SetStructure

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 60 · prototype

```
void IPropertyRowGenerator::SetStructure(const TSharedPtr<IStructureDataProvider> & InStruct)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083625"></a>

## IPropertyRowGenerator::GetSelectedObjects

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 66 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & IPropertyRowGenerator::GetSelectedObjects() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083626"></a>

## IPropertyRowGenerator::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 71 · prototype

```
IPropertyRowGenerator::DECLARE_EVENT(IPropertyRowGenerator,FOnRowsRefreshed)
```

Явное объявление · строки 71–71

```
Объявляет событие. Аргументы объявления — (IPropertyRowGenerator,FOnRowsRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083627"></a>

## IPropertyRowGenerator::OnRowsRefreshed

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 72 · prototype

```
FOnRowsRefreshed & IPropertyRowGenerator::OnRowsRefreshed()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083628"></a>

## IPropertyRowGenerator::GetRootTreeNodes

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 77 · prototype

```
const TArray<TSharedRef<IDetailTreeNode>> & IPropertyRowGenerator::GetRootTreeNodes() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083629"></a>

## IPropertyRowGenerator::FindTreeNode

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 84 · prototype

```
TSharedPtr<IDetailTreeNode> IPropertyRowGenerator::FindTreeNode(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083630"></a>

## IPropertyRowGenerator::FindTreeNodes

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 91 · prototype

```
TArray<TSharedPtr<IDetailTreeNode>> IPropertyRowGenerator::FindTreeNodes(const TArray<TSharedPtr<IPropertyHandle>> & PropertyHandles) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083631"></a>

## IPropertyRowGenerator::RegisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 99 · prototype

```
void IPropertyRowGenerator::RegisterInstancedCustomPropertyLayout(UStruct * Class,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083632"></a>

## IPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 100 · prototype

```
void IPropertyRowGenerator::RegisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083633"></a>

## IPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 107 · prototype

```
void IPropertyRowGenerator::UnregisterInstancedCustomPropertyLayout(UStruct * Class)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083634"></a>

## IPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 108 · prototype

```
void IPropertyRowGenerator::UnregisterInstancedCustomPropertyTypeLayout(FName PropertyTypeName,TSharedPtr<IPropertyTypeIdentifier> Identifier=nullptr)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083635"></a>

## IPropertyRowGenerator::OnFinishedChangingProperties

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 110 · prototype

```
FOnFinishedChangingProperties & IPropertyRowGenerator::OnFinishedChangingProperties()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083636"></a>

## IPropertyRowGenerator::OnNotifyStartedChangingProperties

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 111 · prototype

```
FOnNotifyStartedChangingProperties & IPropertyRowGenerator::OnNotifyStartedChangingProperties()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083637"></a>

## IPropertyRowGenerator::SetCustomValidatePropertyNodesFunction

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 115 · prototype

```
void IPropertyRowGenerator::SetCustomValidatePropertyNodesFunction(FOnValidatePropertyRowGeneratorNodes InCustomValidatePropertyNodesFunction)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083638"></a>

## IPropertyRowGenerator::SetPropertyGenerationAllowListPaths

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 120 · prototype

```
void IPropertyRowGenerator::SetPropertyGenerationAllowListPaths(const TSet<FString> & InPropertyGenerationAllowListPaths)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083639"></a>

## IPropertyRowGenerator::InvalidateCachedState

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 123 · prototype

```
void IPropertyRowGenerator::InvalidateCachedState()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083640"></a>

## IPropertyRowGenerator::FilterNodes

Source/Editor/PropertyEditor/Public/IPropertyRowGenerator.h, строка 126 · prototype

```
void IPropertyRowGenerator::FilterNodes(const TArray<FString> & InFilterStrings)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083641"></a>

## IDataSource::AsUObject

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 41 · prototype

```
TWeakObjectPtr<UObject> IDataSource::AsUObject() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083642"></a>

## IDataSource::AsPropertyPath

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 42 · prototype

```
TSharedPtr<class FPropertyPath> IDataSource::AsPropertyPath() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083643"></a>

## IDataSource::IsValid

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 44 · prototype

```
bool IDataSource::IsValid() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083644"></a>

## IPropertyTable::Tick

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 51 · prototype

```
void IPropertyTable::Tick()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083645"></a>

## IPropertyTable::ForceRefresh

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 53 · prototype

```
void IPropertyTable::ForceRefresh()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083646"></a>

## IPropertyTable::RequestRefresh

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 54 · prototype

```
void IPropertyTable::RequestRefresh()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083647"></a>

## IPropertyTable::AddColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 56 · prototype

```
void IPropertyTable::AddColumn(const TWeakObjectPtr<class UObject> & Object)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083648"></a>

## IPropertyTable::AddColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 57 · prototype

```
void IPropertyTable::AddColumn(const TWeakFieldPtr<class FProperty> & Property)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083649"></a>

## IPropertyTable::AddColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 58 · prototype

```
void IPropertyTable::AddColumn(const TSharedRef<class FPropertyPath> & PropertyPath)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083650"></a>

## IPropertyTable::AddColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 59 · prototype

```
void IPropertyTable::AddColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083651"></a>

## IPropertyTable::RemoveColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 60 · prototype

```
void IPropertyTable::RemoveColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083652"></a>

## IPropertyTable::AddRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 62 · prototype

```
void IPropertyTable::AddRow(const TWeakObjectPtr<UObject> & Object)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083653"></a>

## IPropertyTable::AddRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 63 · prototype

```
void IPropertyTable::AddRow(const TWeakFieldPtr<FProperty> & Property)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083654"></a>

## IPropertyTable::AddRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 64 · prototype

```
void IPropertyTable::AddRow(const TSharedRef<FPropertyPath> & PropertyPath)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083655"></a>

## IPropertyTable::AddRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 65 · prototype

```
void IPropertyTable::AddRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083656"></a>

## IPropertyTable::RemoveRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 66 · prototype

```
void IPropertyTable::RemoveRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083657"></a>

## IPropertyTable::GetOrientation

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 68 · prototype

```
const EPropertyTableOrientation::Type IPropertyTable::GetOrientation() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083658"></a>

## IPropertyTable::SetOrientation

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 69 · prototype

```
void IPropertyTable::SetOrientation(EPropertyTableOrientation::Type InOrientation)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083659"></a>

## IPropertyTable::GetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 71 · prototype

```
bool IPropertyTable::GetIsUserAllowedToChangeRoot()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083660"></a>

## IPropertyTable::SetIsUserAllowedToChangeRoot

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 72 · prototype

```
void IPropertyTable::SetIsUserAllowedToChangeRoot(bool InAllowUserToChangeRoot)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083661"></a>

## IPropertyTable::SetRootPath

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 74 · prototype

```
void IPropertyTable::SetRootPath(const TSharedPtr<FPropertyPath> & Path)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083662"></a>

## IPropertyTable::GetRootPath

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 75 · prototype

```
TSharedRef<FPropertyPath> IPropertyTable::GetRootPath() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083663"></a>

## IPropertyTable::GetPossibleExtensionsForPath

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 76 · prototype

```
TArray<struct FPropertyInfo> IPropertyTable::GetPossibleExtensionsForPath(const TSharedRef<FPropertyPath> & Path) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083664"></a>

## IPropertyTable::GetSelectedTableObjects

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 78 · prototype

```
void IPropertyTable::GetSelectedTableObjects(TArray<TWeakObjectPtr<UObject>> & OutSelectedObjects) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083665"></a>

## IPropertyTable::SetObjects

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 80 · prototype

```
void IPropertyTable::SetObjects(const TArray<TWeakObjectPtr<UObject>> & Objects)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083666"></a>

## IPropertyTable::SetObjects

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 81 · prototype

```
void IPropertyTable::SetObjects(const TArray<UObject * > & Objects)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083667"></a>

## IPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 83 · prototype

```
TSharedRef<class FObjectPropertyNode> IPropertyTable::GetObjectPropertyNode(const TSharedRef<class IPropertyTableColumn> & Column,const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083668"></a>

## IPropertyTable::GetObjectPropertyNode

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 84 · prototype

```
TSharedRef<class FObjectPropertyNode> IPropertyTable::GetObjectPropertyNode(const TWeakObjectPtr<UObject> & Object)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083669"></a>

## IPropertyTable::GetShowRowHeader

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 86 · prototype

```
bool IPropertyTable::GetShowRowHeader() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083670"></a>

## IPropertyTable::SetShowRowHeader

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 87 · prototype

```
void IPropertyTable::SetShowRowHeader(const bool ShowRowHeader)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083671"></a>

## IPropertyTable::GetShowObjectName

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 89 · prototype

```
bool IPropertyTable::GetShowObjectName() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083672"></a>

## IPropertyTable::SetShowObjectName

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 90 · prototype

```
void IPropertyTable::SetShowObjectName(const bool ShowObjectName)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083673"></a>

## IPropertyTable::GetColumns

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 92 · prototype

```
const TArray<TSharedRef<class IPropertyTableColumn>> & IPropertyTable::GetColumns()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083674"></a>

## IPropertyTable::SelectCellRange

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 94 · prototype

```
void IPropertyTable::SelectCellRange(const TSharedRef<class IPropertyTableCell> & StartingCell,const TSharedRef<class IPropertyTableCell> & EndingCell)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083675"></a>

## IPropertyTable::GetRows

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 96 · prototype

```
TArray<TSharedRef<class IPropertyTableRow>> & IPropertyTable::GetRows()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083676"></a>

## IPropertyTable::GetSelectedRows

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 97 · prototype

```
const TSet<TSharedRef<class IPropertyTableRow>> & IPropertyTable::GetSelectedRows()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083677"></a>

## IPropertyTable::SetSelectedRows

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 98 · prototype

```
void IPropertyTable::SetSelectedRows(const TSet<TSharedRef<class IPropertyTableRow>> & InSelectedRows)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083678"></a>

## IPropertyTable::GetSelectedCells

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 100 · prototype

```
const TSet<TSharedRef<class IPropertyTableCell>> & IPropertyTable::GetSelectedCells()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083679"></a>

## IPropertyTable::SetSelectedCells

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 101 · prototype

```
void IPropertyTable::SetSelectedCells(const TSet<TSharedRef<class IPropertyTableCell>> & InSelectedCells)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083680"></a>

## IPropertyTable::GetItemHeight

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 103 · prototype

```
float IPropertyTable::GetItemHeight() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083681"></a>

## IPropertyTable::SetItemHeight

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 104 · prototype

```
void IPropertyTable::SetItemHeight(float NewItemHeight)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083682"></a>

## IPropertyTable::GetLastClickedCell

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 106 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetLastClickedCell() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083683"></a>

## IPropertyTable::SetLastClickedCell

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 107 · prototype

```
void IPropertyTable::SetLastClickedCell(const TSharedPtr<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083684"></a>

## IPropertyTable::GetCurrentCell

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 109 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetCurrentCell() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083685"></a>

## IPropertyTable::SetCurrentCell

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 110 · prototype

```
void IPropertyTable::SetCurrentCell(const TSharedPtr<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083686"></a>

## IPropertyTable::GetCurrentColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 112 · prototype

```
TSharedPtr<class IPropertyTableColumn> IPropertyTable::GetCurrentColumn() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083687"></a>

## IPropertyTable::SetCurrentColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 113 · prototype

```
void IPropertyTable::SetCurrentColumn(const TSharedPtr<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083688"></a>

## IPropertyTable::GetCurrentRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 115 · prototype

```
TSharedPtr<class IPropertyTableRow> IPropertyTable::GetCurrentRow() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083689"></a>

## IPropertyTable::SetCurrentRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 116 · prototype

```
void IPropertyTable::SetCurrentRow(const TSharedPtr<class IPropertyTableRow> & Row)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083690"></a>

## IPropertyTable::GetFirstCellInSelection

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 118 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetFirstCellInSelection()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083691"></a>

## IPropertyTable::GetLastCellInSelection

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 119 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetLastCellInSelection()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083692"></a>

## IPropertyTable::GetNextCellInRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 121 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetNextCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083693"></a>

## IPropertyTable::GetPreviousCellInRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 122 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetPreviousCellInRow(const TSharedRef<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083694"></a>

## IPropertyTable::GetNextCellInColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 124 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetNextCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083695"></a>

## IPropertyTable::GetPreviousCellInColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 125 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetPreviousCellInColumn(const TSharedRef<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083696"></a>

## IPropertyTable::GetFirstCellInRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 127 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetFirstCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083697"></a>

## IPropertyTable::GetLastCellInRow

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 128 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetLastCellInRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083698"></a>

## IPropertyTable::GetFirstCellInColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 130 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetFirstCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083699"></a>

## IPropertyTable::GetLastCellInColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 131 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetLastCellInColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083700"></a>

## IPropertyTable::GetFirstCellInTable

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 133 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetFirstCellInTable()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083701"></a>

## IPropertyTable::GetLastCellInTable

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 134 · prototype

```
TSharedPtr<class IPropertyTableCell> IPropertyTable::GetLastCellInTable()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083702"></a>

## IPropertyTable::GetSelectionUnit

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 136 · prototype

```
EPropertyTableSelectionUnit::Type IPropertyTable::GetSelectionUnit() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083703"></a>

## IPropertyTable::SetSelectionUnit

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 137 · prototype

```
void IPropertyTable::SetSelectionUnit(const EPropertyTableSelectionUnit::Type Unit)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083704"></a>

## IPropertyTable::GetSelectionMode

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 139 · prototype

```
ESelectionMode::Type IPropertyTable::GetSelectionMode() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083705"></a>

## IPropertyTable::SetSelectionMode

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 140 · prototype

```
void IPropertyTable::SetSelectionMode(const ESelectionMode::Type Mode)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083706"></a>

## IPropertyTable::GetColumnSortPriority

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 142 · prototype

```
EColumnSortPriority::Type IPropertyTable::GetColumnSortPriority(const TSharedRef<class IPropertyTableColumn> Column) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083707"></a>

## IPropertyTable::GetColumnSortMode

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 143 · prototype

```
EColumnSortMode::Type IPropertyTable::GetColumnSortMode(const TSharedRef<class IPropertyTableColumn> Column) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083708"></a>

## IPropertyTable::SortByColumnWithId

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 144 · prototype

```
void IPropertyTable::SortByColumnWithId(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083709"></a>

## IPropertyTable::SortByColumn

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 145 · prototype

```
void IPropertyTable::SortByColumn(const TSharedRef<class IPropertyTableColumn> & Column,EColumnSortMode::Type SortMode,const EColumnSortPriority::Type SortPriority)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083710"></a>

## IPropertyTable::PasteTextAtCell

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 147 · prototype

```
void IPropertyTable::PasteTextAtCell(const FString & Text,const TSharedRef<class IPropertyTableCell> & Cell)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083711"></a>

## IPropertyTable::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 149 · prototype

```
IPropertyTable::DECLARE_EVENT(IPropertyTable,FSelectionChanged)
```

Явное объявление · строки 149–149

```
Объявляет событие. Аргументы объявления — (IPropertyTable,FSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083712"></a>

## IPropertyTable::OnSelectionChanged

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 150 · prototype

```
FSelectionChanged * IPropertyTable::OnSelectionChanged()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083713"></a>

## IPropertyTable::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 152 · prototype

```
IPropertyTable::DECLARE_EVENT(IPropertyTable,FColumnsChanged)
```

Явное объявление · строки 152–152

```
Объявляет событие. Аргументы объявления — (IPropertyTable,FColumnsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083714"></a>

## IPropertyTable::OnColumnsChanged

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 153 · prototype

```
FColumnsChanged * IPropertyTable::OnColumnsChanged()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083715"></a>

## IPropertyTable::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 155 · prototype

```
IPropertyTable::DECLARE_EVENT(IPropertyTable,FRowsChanged)
```

Явное объявление · строки 155–155

```
Объявляет событие. Аргументы объявления — (IPropertyTable,FRowsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083716"></a>

## IPropertyTable::OnRowsChanged

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 156 · prototype

```
FRowsChanged * IPropertyTable::OnRowsChanged()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083717"></a>

## IPropertyTable::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 158 · prototype

```
IPropertyTable::DECLARE_EVENT(IPropertyTable,FRootPathChanged)
```

Явное объявление · строки 158–158

```
Объявляет событие. Аргументы объявления — (IPropertyTable,FRootPathChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083718"></a>

## IPropertyTable::OnRootPathChanged

Source/Editor/PropertyEditor/Public/IPropertyTable.h, строка 159 · prototype

```
FRootPathChanged * IPropertyTable::OnRootPathChanged()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083719"></a>

## IPropertyTableCell::~IPropertyTableCell

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 10 · prototype

```
IPropertyTableCell::~IPropertyTableCell()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083720"></a>

## IPropertyTableCell::Refresh

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 12 · prototype

```
void IPropertyTableCell::Refresh()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083721"></a>

## IPropertyTableCell::IsReadOnly

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 14 · prototype

```
bool IPropertyTableCell::IsReadOnly() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083722"></a>

## IPropertyTableCell::IsBound

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 15 · prototype

```
bool IPropertyTableCell::IsBound() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083723"></a>

## IPropertyTableCell::InEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 16 · prototype

```
bool IPropertyTableCell::InEditMode() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083724"></a>

## IPropertyTableCell::IsValid

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 17 · prototype

```
bool IPropertyTableCell::IsValid() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083725"></a>

## IPropertyTableCell::PassesPermissionList

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 18 · function

```
bool IPropertyTableCell::PassesPermissionList() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1083726"></a>

## IPropertyTableCell::GetValueAsString

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 20 · prototype

```
FString IPropertyTableCell::GetValueAsString() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083727"></a>

## IPropertyTableCell::GetValueAsText

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 21 · prototype

```
FText IPropertyTableCell::GetValueAsText() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083728"></a>

## IPropertyTableCell::SetValueFromString

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 22 · prototype

```
void IPropertyTableCell::SetValueFromString(const FString & InString)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083729"></a>

## IPropertyTableCell::GetObject

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 24 · prototype

```
TWeakObjectPtr<UObject> IPropertyTableCell::GetObject() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083730"></a>

## IPropertyTableCell::GetNode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 25 · prototype

```
TSharedPtr<class FPropertyNode> IPropertyTableCell::GetNode() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083731"></a>

## IPropertyTableCell::GetColumn

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 26 · prototype

```
TSharedRef<class IPropertyTableColumn> IPropertyTableCell::GetColumn() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083732"></a>

## IPropertyTableCell::GetRow

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 27 · prototype

```
TSharedRef<class IPropertyTableRow> IPropertyTableCell::GetRow() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083733"></a>

## IPropertyTableCell::GetTable

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 28 · prototype

```
TSharedRef<class IPropertyTable> IPropertyTableCell::GetTable() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083734"></a>

## IPropertyTableCell::GetPropertyHandle

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 29 · prototype

```
TSharedPtr<class IPropertyHandle> IPropertyTableCell::GetPropertyHandle() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083735"></a>

## IPropertyTableCell::EnterEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 31 · prototype

```
void IPropertyTableCell::EnterEditMode()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083736"></a>

## IPropertyTableCell::ExitEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 32 · prototype

```
void IPropertyTableCell::ExitEditMode()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083737"></a>

## IPropertyTableCell::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 34 · prototype

```
IPropertyTableCell::DECLARE_EVENT(IPropertyTableCell,FEnteredEditModeEvent)
```

Явное объявление · строки 34–34

```
Объявляет событие. Аргументы объявления — (IPropertyTableCell,FEnteredEditModeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083738"></a>

## IPropertyTableCell::OnEnteredEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 35 · prototype

```
FEnteredEditModeEvent & IPropertyTableCell::OnEnteredEditMode()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083739"></a>

## IPropertyTableCell::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 37 · prototype

```
IPropertyTableCell::DECLARE_EVENT(IPropertyTableCell,FExitedEditModeEvent)
```

Явное объявление · строки 37–37

```
Объявляет событие. Аргументы объявления — (IPropertyTableCell,FExitedEditModeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083740"></a>

## IPropertyTableCell::OnExitedEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCell.h, строка 38 · prototype

```
FExitedEditModeEvent & IPropertyTableCell::OnExitedEditMode()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083741"></a>

## IPropertyTableCellPresenter::~IPropertyTableCellPresenter

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 10 · prototype

```
IPropertyTableCellPresenter::~IPropertyTableCellPresenter()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083742"></a>

## IPropertyTableCellPresenter::ConstructDisplayWidget

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 12 · prototype

```
TSharedRef<class SWidget> IPropertyTableCellPresenter::ConstructDisplayWidget()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083743"></a>

## IPropertyTableCellPresenter::GetEditModeCellBrush

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 14 · function

```
const FSlateBrush * IPropertyTableCellPresenter::GetEditModeCellBrush()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 14–14

```
14 Возвращает nullptr
```

<a id="sym-1083744"></a>

## IPropertyTableCellPresenter::RequiresDropDown

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 16 · prototype

```
bool IPropertyTableCellPresenter::RequiresDropDown()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083745"></a>

## IPropertyTableCellPresenter::ConstructEditModeCellWidget

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 18 · prototype

```
TSharedRef<class SWidget> IPropertyTableCellPresenter::ConstructEditModeCellWidget()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083746"></a>

## IPropertyTableCellPresenter::ConstructEditModeDropDownWidget

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 20 · prototype

```
TSharedRef<class SWidget> IPropertyTableCellPresenter::ConstructEditModeDropDownWidget()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083747"></a>

## IPropertyTableCellPresenter::WidgetToFocusOnEdit

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 22 · prototype

```
TSharedRef<class SWidget> IPropertyTableCellPresenter::WidgetToFocusOnEdit()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083748"></a>

## IPropertyTableCellPresenter::GetValueAsString

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 24 · prototype

```
FString IPropertyTableCellPresenter::GetValueAsString()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083749"></a>

## IPropertyTableCellPresenter::GetValueAsText

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 26 · prototype

```
FText IPropertyTableCellPresenter::GetValueAsText()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083750"></a>

## IPropertyTableCellPresenter::HasReadOnlyEditMode

Source/Editor/PropertyEditor/Public/IPropertyTableCellPresenter.h, строка 28 · prototype

```
bool IPropertyTableCellPresenter::HasReadOnlyEditMode()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083751"></a>

## IPropertyTableColumn::GetId

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 20 · prototype

```
FName IPropertyTableColumn::GetId() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083752"></a>

## IPropertyTableColumn::GetDisplayName

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 22 · prototype

```
FText IPropertyTableColumn::GetDisplayName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083753"></a>

## IPropertyTableColumn::GetDataSource

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 24 · prototype

```
TSharedRef<class IDataSource> IPropertyTableColumn::GetDataSource() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083754"></a>

## IPropertyTableColumn::GetPartialPath

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 26 · prototype

```
TSharedRef<class FPropertyPath> IPropertyTableColumn::GetPartialPath() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083755"></a>

## IPropertyTableColumn::GetCell

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 28 · prototype

```
TSharedRef<class IPropertyTableCell> IPropertyTableColumn::GetCell(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083756"></a>

## IPropertyTableColumn::RemoveCellsForRow

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 30 · prototype

```
void IPropertyTableColumn::RemoveCellsForRow(const TSharedRef<class IPropertyTableRow> & Row)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083757"></a>

## IPropertyTableColumn::GetTable

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 32 · prototype

```
TSharedRef<class IPropertyTable> IPropertyTableColumn::GetTable() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083758"></a>

## IPropertyTableColumn::CanSelectCells

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 34 · prototype

```
bool IPropertyTableColumn::CanSelectCells() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083759"></a>

## IPropertyTableColumn::GetSizeMode

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 36 · prototype

```
EPropertyTableColumnSizeMode::Type IPropertyTableColumn::GetSizeMode() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083760"></a>

## IPropertyTableColumn::SetSizeMode

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 38 · prototype

```
void IPropertyTableColumn::SetSizeMode(EPropertyTableColumnSizeMode::Type InSizeMode)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083761"></a>

## IPropertyTableColumn::GetWidth

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 40 · prototype

```
float IPropertyTableColumn::GetWidth() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083762"></a>

## IPropertyTableColumn::SetWidth

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 41 · prototype

```
void IPropertyTableColumn::SetWidth(float InWidth)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083763"></a>

## IPropertyTableColumn::IsHidden

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 43 · prototype

```
bool IPropertyTableColumn::IsHidden() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083764"></a>

## IPropertyTableColumn::SetHidden

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 44 · prototype

```
void IPropertyTableColumn::SetHidden(bool IsHidden)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083765"></a>

## IPropertyTableColumn::IsFrozen

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 46 · prototype

```
bool IPropertyTableColumn::IsFrozen() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083766"></a>

## IPropertyTableColumn::SetFrozen

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 47 · prototype

```
void IPropertyTableColumn::SetFrozen(bool IsFrozen)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083767"></a>

## IPropertyTableColumn::CanSortBy

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 49 · prototype

```
bool IPropertyTableColumn::CanSortBy() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083768"></a>

## IPropertyTableColumn::Sort

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 50 · prototype

```
void IPropertyTableColumn::Sort(TArray<TSharedRef<class IPropertyTableRow>> & Rows,const EColumnSortMode::Type PrimarySortMode,const TSharedPtr<IPropertyTableColumn> & SecondarySortColumn,const EColumnSortMode::Type SecondarySortMode)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083769"></a>

## IPropertyTableColumn::GetPropertySorter

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 52 · prototype

```
TSharedPtr<struct FCompareRowByColumnBase> IPropertyTableColumn::GetPropertySorter(const FProperty * Property,EColumnSortMode::Type SortMode)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083770"></a>

## IPropertyTableColumn::Tick

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 57 · prototype

```
void IPropertyTableColumn::Tick()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083771"></a>

## IPropertyTableColumn::DECLARE_EVENT_OneParam

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 59 · prototype

```
IPropertyTableColumn::DECLARE_EVENT_OneParam(IPropertyTableColumn,FFrozenStateChanged,const TSharedRef<IPropertyTableColumn> &)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IPropertyTableColumn,FFrozenStateChanged,const TSharedRef<IPropertyTableColumn> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1083772"></a>

## IPropertyTableColumn::OnFrozenStateChanged

Source/Editor/PropertyEditor/Public/IPropertyTableColumn.h, строка 60 · prototype

```
FFrozenStateChanged * IPropertyTableColumn::OnFrozenStateChanged()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083773"></a>

## IPropertyTableCustomColumn::~IPropertyTableCustomColumn

Source/Editor/PropertyEditor/Public/IPropertyTableCustomColumn.h, строка 14 · prototype

```
IPropertyTableCustomColumn::~IPropertyTableCustomColumn()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083774"></a>

## IPropertyTableCustomColumn::Supports

Source/Editor/PropertyEditor/Public/IPropertyTableCustomColumn.h, строка 16 · prototype

```
bool IPropertyTableCustomColumn::Supports(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083775"></a>

## IPropertyTableCustomColumn::CreateColumnLabel

Source/Editor/PropertyEditor/Public/IPropertyTableCustomColumn.h, строка 18 · prototype

```
TSharedPtr<SWidget> IPropertyTableCustomColumn::CreateColumnLabel(const TSharedRef<IPropertyTableColumn> & Column,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083776"></a>

## IPropertyTableCustomColumn::CreateCellPresenter

Source/Editor/PropertyEditor/Public/IPropertyTableCustomColumn.h, строка 20 · prototype

```
TSharedPtr<IPropertyTableCellPresenter> IPropertyTableCustomColumn::CreateCellPresenter(const TSharedRef<IPropertyTableCell> & Cell,const TSharedRef<IPropertyTableUtilities> & Utilities,const FName & Style) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083777"></a>

## IPropertyTableRow::GetDataSource

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 10 · prototype

```
TSharedRef<class IDataSource> IPropertyTableRow::GetDataSource() const
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083778"></a>

## IPropertyTableRow::HasChildren

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 12 · prototype

```
bool IPropertyTableRow::HasChildren() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083779"></a>

## IPropertyTableRow::GetChildRows

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 14 · prototype

```
void IPropertyTableRow::GetChildRows(TArray<TSharedRef<class IPropertyTableRow>> & OutChildren) const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083780"></a>

## IPropertyTableRow::GetTable

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 16 · prototype

```
TSharedRef<class IPropertyTable> IPropertyTableRow::GetTable() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083781"></a>

## IPropertyTableRow::HasCells

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 18 · prototype

```
bool IPropertyTableRow::HasCells() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083782"></a>

## IPropertyTableRow::GetPartialPath

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 20 · prototype

```
TSharedRef<class FPropertyPath> IPropertyTableRow::GetPartialPath() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083783"></a>

## IPropertyTableRow::Tick

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 22 · prototype

```
void IPropertyTableRow::Tick()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083784"></a>

## IPropertyTableRow::Refresh

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 24 · prototype

```
void IPropertyTableRow::Refresh()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083785"></a>

## IPropertyTableRow::DECLARE_EVENT

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 26 · prototype

```
IPropertyTableRow::DECLARE_EVENT(IPropertyTableRow,FRefreshed)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (IPropertyTableRow,FRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1083786"></a>

## IPropertyTableRow::OnRefresh

Source/Editor/PropertyEditor/Public/IPropertyTableRow.h, строка 27 · prototype

```
FRefreshed * IPropertyTableRow::OnRefresh()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083787"></a>

## IPropertyTableUtilities::RemoveColumn

Source/Editor/PropertyEditor/Public/IPropertyTableUtilities.h, строка 11 · prototype

```
void IPropertyTableUtilities::RemoveColumn(const TSharedRef<class IPropertyTableColumn> & Column)
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083788"></a>

## IPropertyTableWidgetHandle::RequestRefresh

Source/Editor/PropertyEditor/Public/IPropertyTableWidgetHandle.h, строка 10 · prototype

```
void IPropertyTableWidgetHandle::RequestRefresh()
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083789"></a>

## IPropertyTableWidgetHandle::GetWidget

Source/Editor/PropertyEditor/Public/IPropertyTableWidgetHandle.h, строка 11 · prototype

```
TSharedRef<class SWidget> IPropertyTableWidgetHandle::GetWidget()
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083790"></a>

## IPropertyTreeRow::GetPropertyPath

Source/Editor/PropertyEditor/Public/IPropertyTreeRow.h, строка 12 · prototype

```
TSharedPtr<FPropertyPath> IPropertyTreeRow::GetPropertyPath() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083791"></a>

## IPropertyTreeRow::IsCursorHovering

Source/Editor/PropertyEditor/Public/IPropertyTreeRow.h, строка 14 · prototype

```
bool IPropertyTreeRow::IsCursorHovering() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083792"></a>

## IPropertyTypeCustomization::~IPropertyTypeCustomization

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 31 · prototype

```
IPropertyTypeCustomization::~IPropertyTypeCustomization()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083793"></a>

## IPropertyTypeCustomization::CustomizeHeader

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 41 · prototype

```
void IPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083794"></a>

## IPropertyTypeCustomization::CustomizeChildren

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 50 · prototype

```
void IPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083795"></a>

## IPropertyTypeCustomization::ShouldInlineKey

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 56 · function

```
bool IPropertyTypeCustomization::ShouldInlineKey() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-1083796"></a>

## IPropertyTypeCustomizationUtils::~IPropertyTypeCustomizationUtils

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 69 · prototype

```
IPropertyTypeCustomizationUtils::~IPropertyTypeCustomizationUtils()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083797"></a>

## IPropertyTypeCustomizationUtils::GetRegularFont

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 74 · function

```
FSlateFontInfo IPropertyTypeCustomizationUtils::GetRegularFont()
```

AST · строки 74–74

```
74 Возвращает FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") )
```

<a id="sym-1083798"></a>

## IPropertyTypeCustomizationUtils::GetBoldFont

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 79 · function

```
FSlateFontInfo IPropertyTypeCustomizationUtils::GetBoldFont()
```

AST · строки 79–79

```
79 Возвращает FAppStyle::GetFontStyle( TEXT("PropertyWindow.BoldFont") )
```

<a id="sym-1083799"></a>

## IPropertyTypeCustomizationUtils::GetThumbnailPool

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 84 · prototype

```
TSharedPtr<FAssetThumbnailPool> IPropertyTypeCustomizationUtils::GetThumbnailPool() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083800"></a>

## IPropertyTypeCustomizationUtils::GetPropertyUtilities

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 89 · function

```
TSharedPtr<IPropertyUtilities> IPropertyTypeCustomizationUtils::GetPropertyUtilities() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 89–89

```
89 Возвращает nullptr
```

<a id="sym-1083801"></a>

## IStructCustomization::CustomizeHeader

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 100 · function

```
void IStructCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление CustomizeStructHeader с аргументами  PropertyHandle, HeaderRow, CustomizationUtils . Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CustomizeStructHeader( PropertyHandle, HeaderRow, CustomizationUtils )
```

<a id="sym-1083802"></a>

## IStructCustomization::CustomizeChildren

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 105 · function

```
void IStructCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление CustomizeStructChildren с аргументами  PropertyHandle, ChildBuilder, CustomizationUtils . Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает CustomizeStructChildren( PropertyHandle, ChildBuilder, CustomizationUtils )
```

<a id="sym-1083803"></a>

## IStructCustomization::CustomizeStructHeader

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 118 · prototype

```
void IStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083804"></a>

## IStructCustomization::CustomizeStructChildren

Source/Editor/PropertyEditor/Public/IPropertyTypeCustomization.h, строка 127 · prototype

```
void IStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083805"></a>

## IPropertyUtilities::~IPropertyUtilities

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 17 · prototype

```
IPropertyUtilities::~IPropertyUtilities()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083806"></a>

## IPropertyUtilities::GetNotifyHook

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 18 · prototype

```
class:FNotifyHook * IPropertyUtilities::GetNotifyHook() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083807"></a>

## IPropertyUtilities::AreFavoritesEnabled

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 19 · prototype

```
bool IPropertyUtilities::AreFavoritesEnabled() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083808"></a>

## IPropertyUtilities::ToggleFavorite

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 20 · prototype

```
void IPropertyUtilities::ToggleFavorite(const TSharedRef<class FPropertyEditor> & PropertyEditor) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083809"></a>

## IPropertyUtilities::CreateColorPickerWindow

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 21 · prototype

```
void IPropertyUtilities::CreateColorPickerWindow(const TSharedRef<class FPropertyEditor> & PropertyEditor,bool bUseAlpha) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083810"></a>

## IPropertyUtilities::EnqueueDeferredAction

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 22 · prototype

```
void IPropertyUtilities::EnqueueDeferredAction(FSimpleDelegate DeferredAction)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083811"></a>

## IPropertyUtilities::IsPropertyEditingEnabled

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 23 · prototype

```
bool IPropertyUtilities::IsPropertyEditingEnabled() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083812"></a>

## IPropertyUtilities::ForceRefresh

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 29 · prototype

```
void IPropertyUtilities::ForceRefresh()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083813"></a>

## IPropertyUtilities::RequestRefresh

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 35 · prototype

```
void IPropertyUtilities::RequestRefresh()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083814"></a>

## IPropertyUtilities::RequestForceRefresh

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 41 · prototype

```
void IPropertyUtilities::RequestForceRefresh()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083815"></a>

## IPropertyUtilities::GetThumbnailPool

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 43 · prototype

```
TSharedPtr<class FAssetThumbnailPool> IPropertyUtilities::GetThumbnailPool() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083816"></a>

## IPropertyUtilities::NotifyStartedChangingProperties

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 44 · prototype

```
void IPropertyUtilities::NotifyStartedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083817"></a>

## IPropertyUtilities::NotifyFinishedChangingProperties

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 45 · prototype

```
void IPropertyUtilities::NotifyFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083818"></a>

## IPropertyUtilities::HasClassDefaultObject

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 46 · prototype

```
bool IPropertyUtilities::HasClassDefaultObject() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083819"></a>

## IPropertyUtilities::GetSelectedObjects

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 47 · prototype

```
const TArray<TWeakObjectPtr<UObject>> & IPropertyUtilities::GetSelectedObjects() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083820"></a>

## IPropertyUtilities::DontUpdateValueWhileEditing

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 49 · prototype

```
bool IPropertyUtilities::DontUpdateValueWhileEditing() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083821"></a>

## IPropertyUtilities::GetClassViewerFilters

Source/Editor/PropertyEditor/Public/IPropertyUtilities.h, строка 50 · prototype

```
const TArray<TSharedRef<class IClassViewerFilter>> & IPropertyUtilities::GetClassViewerFilters() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083822"></a>

## FSinglePropertyParams::FSinglePropertyParams

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 35 · function

```
FSinglePropertyParams::FSinglePropertyParams()
```

AST · строки 35–43

```
36 Инициализирует — : NameOverride(FText::GetEmpty()) , Font() , NotifyHook( NULL ) , NamePlacement( EPropertyNamePlacement::Left ) , bHideAssetThumbnail( false ) , bHideResetToDefault( false )
42 Пустое тело функции.
```

<a id="sym-1083823"></a>

## ISinglePropertyView::SetObject

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 55 · prototype

```
void ISinglePropertyView::SetObject(UObject * InObject)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083824"></a>

## ISinglePropertyView::SetStruct

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 58 · prototype

```
void ISinglePropertyView::SetStruct(const TSharedPtr<class IStructureDataProvider> & InStruct)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083825"></a>

## ISinglePropertyView::SetOnPropertyValueChanged

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 61 · prototype

```
void ISinglePropertyView::SetOnPropertyValueChanged(const FSimpleDelegate & InOnPropertyValueChanged)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083826"></a>

## ISinglePropertyView::HasValidProperty

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 64 · prototype

```
bool ISinglePropertyView::HasValidProperty() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083827"></a>

## ISinglePropertyView::GetPropertyHandle

Source/Editor/PropertyEditor/Public/ISinglePropertyView.h, строка 66 · prototype

```
TSharedPtr<class IPropertyHandle> ISinglePropertyView::GetPropertyHandle() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083828"></a>

## IStructureDataProvider::~IStructureDataProvider

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 60 · prototype

```
IStructureDataProvider::~IStructureDataProvider()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083829"></a>

## IStructureDataProvider::IsValid

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 63 · prototype

```
bool IStructureDataProvider::IsValid() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083830"></a>

## IStructureDataProvider::GetBaseStructure

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 66 · prototype

```
const UStruct * IStructureDataProvider::GetBaseStructure() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083831"></a>

## IStructureDataProvider::GetInstances

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 74 · prototype

```
void IStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083832"></a>

## IStructureDataProvider::IsPropertyIndirection

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 77 · function

```
bool IStructureDataProvider::IsPropertyIndirection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-1083833"></a>

## IStructureDataProvider::GetValueBaseAddress

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 85 · function

```
uint8 * IStructureDataProvider::GetValueBaseAddress(uint8 * ParentValueAddress,const UStruct * ExpectedBaseStructure) const
```

AST · строки 85–85

```
85 Возвращает ParentValueAddress
```

<a id="sym-1083834"></a>

## IStructureDataProvider::GetInstances

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 88 · function

```
void IStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances) const
```

Возвращает результат GetInstances с аргументами OutInstances, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetInstances(OutInstances, nullptr)
```

<a id="sym-1083835"></a>

## FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 102 · prototype

```
FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083836"></a>

## FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 103 · function

```
FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider(const TSharedPtr<FStructOnScope> & InStructData)
```

AST · строки 103–106

```
104 Инициализирует — : StructDataInstances( {InStructData} )
105 Пустое тело функции.
```

<a id="sym-1083837"></a>

## FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 108 · function

```
FStructOnScopeStructureDataProvider::FStructOnScopeStructureDataProvider(const TArray<TSharedPtr<FStructOnScope>> & InStructDataInstances)
```

AST · строки 108–111

```
109 Инициализирует — : StructDataInstances(InStructDataInstances)
110 Пустое тело функции.
```

<a id="sym-1083838"></a>

## FStructOnScopeStructureDataProvider::SetStructData

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 113 · function

```
void FStructOnScopeStructureDataProvider::SetStructData(const TSharedPtr<FStructOnScope> & InStructData)
```

AST · строки 113–117

```
115 Вызывает StructDataInstances.Reset(1)
116 Вызывает StructDataInstances.Add(InStructData)
```

<a id="sym-1083839"></a>

## FStructOnScopeStructureDataProvider::SetStructData

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 118 · function

```
void FStructOnScopeStructureDataProvider::SetStructData(const TArray<TSharedPtr<FStructOnScope>> & InStructData)
```

AST · строки 118–122

```
120 Вызывает StructDataInstances.Reset(InStructData.Num())
121 Записывает в StructDataInstances значение InStructData
```

<a id="sym-1083840"></a>

## FStructOnScopeStructureDataProvider::IsValid

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 125 · function

```
bool FStructOnScopeStructureDataProvider::IsValid() const
```

AST · строки 125–141

```
127 Объявляет — const UStruct* BaseStructure = GetBaseStructure();
128 Перебор — for (const TSharedPtr<FStructOnScope>& StructInstance : StructDataInstances)
130   Если (StructInstance.IsValid() && StructInstance->IsValid())
132     Объявляет — const UStruct* Struct = StructInstance->GetStruct();
133     Если (Struct->IsChildOf(BaseStructure))
135       Возвращает true
140 Возвращает false
```

<a id="sym-1083841"></a>

## FStructOnScopeStructureDataProvider::GetBaseStructure

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 143 · function

```
const UStruct * FStructOnScopeStructureDataProvider::GetBaseStructure() const
```

Возвращает результат FindBaseStructure с аргументами StructDataInstances. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FindBaseStructure(StructDataInstances)
```

<a id="sym-1083842"></a>

## FStructOnScopeStructureDataProvider::GetInstances

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 148 · function

```
void FStructOnScopeStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 148–164

```
150 Если (ExpectedBaseStructure != nullptr)
152   Перебор — for (const TSharedPtr<FStructOnScope> &StructData : StructDataInstances)
154     Если (StructData.IsValid())
156       Объявляет — const UStruct* Struct = StructData->GetStruct();
157       Если (Struct && Struct->IsChildOf(ExpectedBaseStructure))
159         Вызывает OutInstances.Add(StructData)
```

<a id="sym-1083843"></a>

## FStructOnScopeStructureDataProvider::FindBaseStructure

Source/Editor/PropertyEditor/Public/IStructureDataProvider.h, строка 167 · function

```
const UStruct * FStructOnScopeStructureDataProvider::FindBaseStructure(const TArray<TSharedPtr<ContainerType>> & StructDataInstances)
```

AST · строки 167–207

```
169 Объявляет — const UStruct* BaseStructure = nullptr;
171 Объявляет — const int32 NumInstances = StructDataInstances.Num();
172 Если (NumInstances > 0)
174   Объявляет — int32 InstanceIndex = 0;
177   Цикл с условием — while ( !(StructDataInstances[InstanceIndex].IsValid() && StructDataInstances[InstanceIndex]->IsValid()) )
179     Операция — ++InstanceIndex
180     Если (InstanceIndex == NumInstances)
183       Возвращает nullptr
187   Записывает в BaseStructure значение StructDataInstances[InstanceIndex]->GetStruct()
190   Цикл — for (int32 i = InstanceIndex + 1; i < NumInstances; i++)
192     Объявляет — const TSharedPtr<ContainerType>& StructData = StructDataInstances[i];
193     Если (StructData.IsValid() && StructData->IsValid())
195       Объявляет — const UStruct* ScriptStruct = StructData->GetStruct();
197       Цикл с условием — while (BaseStructure && ScriptStruct && !ScriptStruct->IsChildOf(BaseStructure))
200         Записывает в BaseStructure значение Cast<UStruct>(BaseStructure->GetSuperStruct())
206 Возвращает BaseStructure
```

<a id="sym-1083844"></a>

## IStructureDetailsView::GetDetailsView

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 24 · prototype

```
IDetailsView * IStructureDetailsView::GetDetailsView()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083845"></a>

## IStructureDetailsView::GetWidget

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 31 · prototype

```
TSharedPtr<class SWidget> IStructureDetailsView::GetWidget()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083846"></a>

## IStructureDetailsView::SetStructureData

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 38 · prototype

```
void IStructureDetailsView::SetStructureData(TSharedPtr<class FStructOnScope> StructData)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083847"></a>

## IStructureDetailsView::SetStructureProvider

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 45 · prototype

```
void IStructureDetailsView::SetStructureProvider(TSharedPtr<class IStructureDataProvider> StructProvider)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083848"></a>

## IStructureDetailsView::SetCustomName

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 52 · prototype

```
void IStructureDetailsView::SetCustomName(const FText & Text)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083849"></a>

## IStructureDetailsView::GetStructureProvider

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 58 · function

```
TSharedPtr<const class IStructureDataProvider> IStructureDetailsView::GetStructureProvider() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 58–61

```
60 Возвращает nullptr
```

<a id="sym-1083850"></a>

## IStructureDetailsView::GetOnFinishedChangingPropertiesDelegate

Source/Editor/PropertyEditor/Public/IStructureDetailsView.h, строка 70 · prototype

```
FOnFinishedChangingProperties & IStructureDetailsView::GetOnFinishedChangingPropertiesDelegate()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083851"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetMaterials,IMaterialListBuilder &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetMaterials,IMaterialListBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083852"></a>

## DECLARE_DELEGATE_FourParams

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 27 · prototype

```
DECLARE_DELEGATE_FourParams(FOnMaterialChanged,UMaterialInterface *,UMaterialInterface *,int32,bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMaterialChanged,UMaterialInterface *,UMaterialInterface *,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1083853"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 29 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOnGenerateWidgetsForMaterial,UMaterialInterface *,int32)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateWidgetsForMaterial,UMaterialInterface *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1083854"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 31 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnResetMaterialToDefaultClicked,UMaterialInterface *,int32)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResetMaterialToDefaultClicked,UMaterialInterface *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1083855"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 33 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnMaterialListDirty)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnMaterialListDirty). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1083856"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnCanCopyMaterialList)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanCopyMaterialList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1083857"></a>

## DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 36 · prototype

```
DECLARE_DELEGATE(FOnCopyMaterialList)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCopyMaterialList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1083858"></a>

## DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 37 · prototype

```
DECLARE_DELEGATE(FOnPasteMaterialList)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPasteMaterialList). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1083859"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 39 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCanCopyMaterialItem,int32)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCanCopyMaterialItem,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083860"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 40 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCopyMaterialItem,int32)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCopyMaterialItem,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083861"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 41 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPasteMaterialItem,int32)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPasteMaterialItem,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083862"></a>

## FMaterialListDelegates::FMaterialListDelegates

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 45 · function

```
FMaterialListDelegates::FMaterialListDelegates()
```

AST · строки 45–52

```
46 Инициализирует — : OnGetMaterials() , OnMaterialChanged() , OnGenerateCustomNameWidgets() , OnGenerateCustomMaterialWidgets() , OnResetMaterialToDefaultClicked() , OnGenerateExtraBottomWidget()
52 Пустое тело функции.
```

<a id="sym-1083863"></a>

## IMaterialListBuilder::~IMaterialListBuilder

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 94 · prototype

```
IMaterialListBuilder::~IMaterialListBuilder()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083864"></a>

## IMaterialListBuilder::AddMaterial

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 104 · prototype

```
void IMaterialListBuilder::AddMaterial(uint32 SlotIndex,UMaterialInterface * Material,bool bCanBeReplaced,UActorComponent * InCurrentComponent=nullptr,FName SlotName=FName ())
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1083865"></a>

## FMaterialListItem::FMaterialListItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 127 · function

```
FMaterialListItem::FMaterialListItem(UMaterialInterface * InMaterial=NULL,uint32 InSlotIndex=0,bool bInCanBeReplaced=false,UActorComponent * InCurrentComponent=nullptr,FName InSlotName=FName ())
```

AST · строки 127–133

```
128 Инициализирует — : Material( InMaterial ) , SlotIndex( InSlotIndex ) , bCanBeReplaced( bInCanBeReplaced ) , CurrentComponent(InCurrentComponent) , SlotName(InSlotName)
133 Пустое тело функции.
```

<a id="sym-1083866"></a>

## GetTypeHash

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 135 · function

```
uint32 GetTypeHash(const FMaterialListItem & InItem)
```

AST · строки 135–138

```
137 Возвращает HashCombine(HashCombine(GetTypeHash(InItem.Material), GetTypeHash(InItem.SlotIndex)), GetTypeHash(InItem.SlotName))
```

<a id="sym-1083867"></a>

## FMaterialListItem::operator ==

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 140 · function

```
bool FMaterialListItem::operator ==(const FMaterialListItem & Other) const
```

AST · строки 140–143

```
142 Возвращает Material == Other.Material && SlotIndex == Other.SlotIndex && SlotName == Other.SlotName
```

<a id="sym-1083868"></a>

## FMaterialListItem::operator !=

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 145 · function

```
bool FMaterialListItem::operator !=(const FMaterialListItem & Other) const
```

AST · строки 145–148

```
147 Возвращает !(*this == Other)
```

<a id="sym-1083869"></a>

## FMaterialItemView::~FMaterialItemView

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 158 · prototype

```
FMaterialItemView::~FMaterialItemView()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1083870"></a>

## FMaterialItemView::Create

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 166 · prototype

```
UE_API TSharedRef<FMaterialItemView> FMaterialItemView::Create(const FMaterialListItem & Material,FOnMaterialChanged InOnMaterialChanged,FOnGenerateWidgetsForMaterial InOnGenerateNameWidgetsForMaterial,FOnGenerateWidgetsForMaterial InOnGenerateWidgetsForMaterial,FOnResetMaterialToDefaultClicked InOnResetToDefaultClicked,FOnGenerateWidgetsForMaterial InOnGenerateExtraBottomWidget,int32 InMultipleMaterialCount,bool bShowUsedTextures)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078862)

Комментарий исходника

```
Creates a new instance of this class

@param Material				The material to view
@param InOnMaterialChanged	Delegate for when the material changes
```

<a id="sym-1083871"></a>

## FMaterialItemView::CreateNameContent

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 179 · prototype

```
UE_API TSharedRef<SWidget> FMaterialItemView::CreateNameContent()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078863)

Комментарий исходника

```
Create a Name Content for Material Item Widget
```

<a id="sym-1083872"></a>

## FMaterialItemView::CreateValueContent

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 184 · prototype

```
UE_API TSharedRef<SWidget> FMaterialItemView::CreateValueContent(IDetailLayoutBuilder & InDetailBuilder,const TArray<FAssetData> & OwnerAssetDataArray,UActorComponent * InActorComponent)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078866)

Комментарий исходника

```
Create a Value Content for Material Item Widget
```

<a id="sym-1083873"></a>

## FMaterialItemView::GetMaterialListItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 189 · function

```
const FMaterialListItem & FMaterialItemView::GetMaterialListItem() const
```

Границы Ctags · строки 189–189

```
189 Возвращает MaterialItem
```

<a id="sym-1083874"></a>

## FMaterialItemView::ReplaceMaterial

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 197 · prototype

```
UE_API void FMaterialItemView::ReplaceMaterial(UMaterialInterface * NewMaterial,bool bReplaceAll=false)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078870)

Комментарий исходника

```
Replace material in slot

@param NewMaterial			The new material apply to slot
@param bReplaceAll			Whether it should be applied to all slots
```

<a id="sym-1083875"></a>

## FMaterialItemView::GetResetToBaseVisibility

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 202 · prototype

```
UE_API bool FMaterialItemView::GetResetToBaseVisibility() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078867)

Комментарий исходника

```
Called to get the visibility of the reset to base button
```

<a id="sym-1083876"></a>

## FMaterialItemView::OnResetToBaseClicked

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 207 · prototype

```
UE_API void FMaterialItemView::OnResetToBaseClicked()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078868)

Комментарий исходника

```
Called when reset to base is clicked
```

<a id="sym-1083877"></a>

## FMaterialItemView::FMaterialItemView

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 210 · prototype

```
UE_API FMaterialItemView::FMaterialItemView(const FMaterialListItem & InMaterial,FOnMaterialChanged & InOnMaterialChanged,FOnGenerateWidgetsForMaterial & InOnGenerateNameWidgets,FOnGenerateWidgetsForMaterial & InOnGenerateMaterialWidgets,FOnResetMaterialToDefaultClicked & InOnResetToDefaultClicked,FOnGenerateWidgetsForMaterial & OnGenerateExtraBottomWidget,int32 InMultipleMaterialCount,bool bInShowUsedTextures)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078869)

<a id="sym-1083878"></a>

## FMaterialItemView::OnSetObject

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 222 · prototype

```
UE_API void FMaterialItemView::OnSetObject(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078871)

Комментарий исходника

```
Handler when the material asset has been changed
```

<a id="sym-1083879"></a>

## FMaterialItemView::IsTexturesMenuEnabled

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 227 · prototype

```
UE_API bool FMaterialItemView::IsTexturesMenuEnabled() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078875)

Комментарий исходника

```
@return Whether or not the textures menu is enabled
```

<a id="sym-1083880"></a>

## FMaterialItemView::OnGetTexturesMenuForMaterial

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 232 · prototype

```
UE_API TSharedRef<SWidget> FMaterialItemView::OnGetTexturesMenuForMaterial()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078877)

Комментарий исходника

```
Generate list of the textures for material selection list
```

<a id="sym-1083881"></a>

## FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 237 · prototype

```
UE_API TSharedRef<SWidget> FMaterialItemView::MakeBrowseNaniteOverrideMaterialButton() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078872)

Комментарий исходника

```
Create button for browse to nanite override material
```

<a id="sym-1083882"></a>

## FMaterialItemView::GetTexturesMenuToolTipText

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 242 · prototype

```
UE_API FText FMaterialItemView::GetTexturesMenuToolTipText() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078876)

Комментарий исходника

```
@return The tool tip for the textures menuuuuu
```

<a id="sym-1083883"></a>

## FMaterialItemView::OnGetObjectPath

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 247 · prototype

```
UE_API FString FMaterialItemView::OnGetObjectPath() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078864)

Комментарий исходника

```
On Get object path handler
```

<a id="sym-1083884"></a>

## FMaterialItemView::GoToAssetInContentBrowser

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 252 · prototype

```
UE_API void FMaterialItemView::GoToAssetInContentBrowser(TWeakObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078878)

Комментарий исходника

```
Finds the asset in the content browser
```

<a id="sym-1083885"></a>

## FMaterialItemView::GetGlobalRowExtensionArgs

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 262 · prototype

```
UE_API struct FOnGenerateGlobalRowExtensionArgs FMaterialItemView::GetGlobalRowExtensionArgs(IDetailLayoutBuilder & InDetailBuilder,UActorComponent * InCurrentComponent) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078879)

Комментарий исходника

```
Get Property Row Extenssion Arguments.
The extension arguments is needed to add button or custom widget to property row.

@param InDetailBuilder The builder for laying custom details.
@param InCurrentComponent The current component using the current material.
@return Generate Global Row Extension Args
```

<a id="sym-1083886"></a>

## FMaterialItemView::GetGlobalRowExtensionWidget

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 271 · prototype

```
UE_API TSharedPtr<SWidget> FMaterialItemView::GetGlobalRowExtensionWidget(IDetailLayoutBuilder & InDetailBuilder,UActorComponent * InCurrentComponent) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078880)

Комментарий исходника

```
Get row extension widget

@param InDetailBuilder The builder for laying custom details.
@param InCurrentComponent The current component using the current material.
@return Pointer to widget
```

<a id="sym-1083887"></a>

## FMaterialList::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 308 · prototype

```
FMaterialList::DECLARE_MULTICAST_DELEGATE_FourParams(FOnAddMaterialItemViewExtraBottomWidget,const TSharedRef<FMaterialItemView> &,UActorComponent *,IDetailLayoutBuilder &,TArray<TSharedPtr<SWidget>> &)
```

Явное объявление · строки 308–308

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAddMaterialItemViewExtraBottomWidget,const TSharedRef<FMaterialItemView> &,UActorComponent *,IDetailLayoutBuilder &,TArray<TSharedPtr<SWidget>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1083888"></a>

## FMaterialList::FMaterialList

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 315 · prototype

```
FMaterialList::FMaterialList(IDetailLayoutBuilder & InDetailLayoutBuilder,FMaterialListDelegates & MaterialListDelegates,const TArray<FAssetData> & InOwnerAssetDataArray,bool bInAllowCollapse=false,bool bInShowUsedTextures=true)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078881)

<a id="sym-1083889"></a>

## FMaterialList::OnDisplayMaterialsForElement

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 323 · prototype

```
void FMaterialList::OnDisplayMaterialsForElement(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078882)

Комментарий исходника

```
Called when a user expands all materials in a slot.

@param SlotIndex The index of the slot being expanded.
```

<a id="sym-1083890"></a>

## FMaterialList::OnHideMaterialsForElement

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 330 · prototype

```
void FMaterialList::OnHideMaterialsForElement(int32 SlotIndex)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078883)

Комментарий исходника

```
Called when a user hides all materials in a slot.

@param SlotIndex The index of the slot being hidden.
```

<a id="sym-1083891"></a>

## FMaterialList::SetOnRebuildChildren

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 333 · function

```
void FMaterialList::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–333

```
333 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-1083892"></a>

## FMaterialList::RequiresTick

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 334 · function

```
bool FMaterialList::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 334–334

```
334 Возвращает true
```

<a id="sym-1083893"></a>

## FMaterialList::Tick

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 335 · prototype

```
void FMaterialList::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078884)

<a id="sym-1083894"></a>

## FMaterialList::GenerateHeaderRowContent

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 336 · prototype

```
void FMaterialList::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078885)

<a id="sym-1083895"></a>

## FMaterialList::GenerateChildContent

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 337 · prototype

```
void FMaterialList::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078886)

<a id="sym-1083896"></a>

## FMaterialList::GetName

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 338 · function

```
FName FMaterialList::GetName() const
```

AST · строки 338–338

```
338 Возвращает "MaterialList"
```

<a id="sym-1083897"></a>

## FMaterialList::InitiallyCollapsed

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 339 · function

```
bool FMaterialList::InitiallyCollapsed() const
```

AST · строки 339–339

```
339 Возвращает bAllowCollpase
```

<a id="sym-1083898"></a>

## FMaterialList::AddMaterialItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 350 · prototype

```
void FMaterialList::AddMaterialItem(FDetailWidgetRow & Row,int32 CurrentSlot,const FMaterialListItem & Item,bool bDisplayLink,UActorComponent * InCurrentComponent=nullptr)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078894)

Комментарий исходника

```
Adds a new material item to the list

@param Row					The row to add the item to
@param CurrentSlot			The slot id of the material
@param Item					The material item to add
@param bDisplayLink			If a link to the material should be displayed instead of the actual item (for multiple materials)
@param InCurrentComponent	The current component using the current material
```

<a id="sym-1083899"></a>

## FMaterialList::OnCanCopyMaterialList

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 353 · prototype

```
bool FMaterialList::OnCanCopyMaterialList() const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078887)

<a id="sym-1083900"></a>

## FMaterialList::OnCopyMaterialList

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 354 · prototype

```
void FMaterialList::OnCopyMaterialList()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078888)

<a id="sym-1083901"></a>

## FMaterialList::OnPasteMaterialList

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 355 · prototype

```
void FMaterialList::OnPasteMaterialList()
```

[Разбор связанной реализации](symbols-1079.md#sym-1078889)

<a id="sym-1083902"></a>

## FMaterialList::OnPasteMaterialListFromText

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 358 · prototype

```
void FMaterialList::OnPasteMaterialListFromText(const FString & InTag,const FString & InText,const TOptional<FGuid> & InOperationId)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078890)

Комментарий исходника

```
Handle pasting an optionally tagged text snippet
```

<a id="sym-1083903"></a>

## FMaterialList::OnCanCopyMaterialItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 360 · prototype

```
bool FMaterialList::OnCanCopyMaterialItem(int32 CurrentSlot) const
```

[Разбор связанной реализации](symbols-1079.md#sym-1078891)

<a id="sym-1083904"></a>

## FMaterialList::OnCopyMaterialItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 361 · prototype

```
void FMaterialList::OnCopyMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078892)

<a id="sym-1083905"></a>

## FMaterialList::OnPasteMaterialItem

Source/Editor/PropertyEditor/Public/MaterialList.h, строка 362 · prototype

```
void FMaterialList::OnPasteMaterialItem(int32 CurrentSlot)
```

[Разбор связанной реализации](symbols-1079.md#sym-1078893)

<a id="sym-1083906"></a>

## TNumericPropertyParams::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/NumericPropertyParams.h, строка 13 · prototype

```
TNumericPropertyParams::DECLARE_DELEGATE_RetVal_OneParam(FString,FMetaDataGetter,FName)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FMetaDataGetter,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083907"></a>

## TNumericPropertyParams::TNumericPropertyParams

Source/Editor/PropertyEditor/Public/NumericPropertyParams.h, строка 15 · function

```
TNumericPropertyParams::TNumericPropertyParams(const FProperty * Property,FMetaDataGetter MetaDataGetter)
```

AST · строки 15–115

```
17 Объявляет — FString UIMinString;
18 Объявляет — FString UIMaxString;
19 Объявляет — FString SliderExponentString;
20 Объявляет — FString LinearDeltaSensitivityString;
21 Объявляет — FString DeltaString;
22 Объявляет — FString ClampMinString;
23 Объявляет — FString ClampMaxString;
24 Объявляет — FString ForcedUnits;
25 Объявляет — FString WheelStepString;
27 Если (!MetaDataGetter.IsBound() && Property != nullptr)
29   Записывает в MetaDataGetter значение FMetaDataGetter::CreateLambda([Property](const FName& Key) { return Property->GetMetaData(Key); })
35 Если (MetaDataGetter.IsBound())
37   Записывает в UIMinString значение MetaDataGetter.Execute("UIMin")
38   Записывает в UIMaxString значение MetaDataGetter.Execute("UIMax")
39   Записывает в SliderExponentString значение MetaDataGetter.Execute("SliderExponent")
40   Записывает в LinearDeltaSensitivityString значение MetaDataGetter.Execute("LinearDeltaSensitivity")
41   Записывает в DeltaString значение MetaDataGetter.Execute("Delta")
42   Записывает в ClampMinString значение MetaDataGetter.Execute("ClampMin")
43   Записывает в ClampMaxString значение MetaDataGetter.Execute("ClampMax")
44   Записывает в ForcedUnits значение MetaDataGetter.Execute("ForceUnits")
45   Записывает в WheelStepString значение MetaDataGetter.Execute("WheelStep")
49 Объявляет — const FString& ActualUIMinString = UIMinString.Len() ? UIMinString : ClampMinString;
50 Объявляет — const FString& ActualUIMaxString = UIMaxString.Len() ? UIMaxString : ClampMaxString;
52 Объявляет — NumericType ClampMin = TNumericLimits<NumericType>::Lowest();
53 Объявляет — NumericType ClampMax = TNumericLimits<NumericType>::Max();
55 Если (!ClampMinString.IsEmpty())
57   Вызывает TTypeFromString<NumericType>::FromString(ClampMin, *ClampMinString)
60 Если (!ClampMaxString.IsEmpty())
62   Вызывает TTypeFromString<NumericType>::FromString(ClampMax, *ClampMaxString)
65 Объявляет — NumericType UIMin = TNumericLimits<NumericType>::Lowest();
66 Объявляет — NumericType UIMax = TNumericLimits<NumericType>::Max();
67 Вызывает TTypeFromString<NumericType>::FromString(UIMin, *ActualUIMinString)
68 Вызывает TTypeFromString<NumericType>::FromString(UIMax, *ActualUIMaxString)
70 Если (ClampMin >= ClampMax && (ClampMinString.Len() || ClampMaxString.Len()))
72   Вызывает UE_LOGF(LogTemp, Warning, "Clamp Min (%ls) >= Clamp Max (%ls) for Ranged Numeric property %ls", *ClampMinString, *ClampMaxString, Property ? *Property->GetPathName() : TEXT(""))
75 Объявляет — const NumericType ActualUIMin = FMath::Max(UIMin, ClampMin);
76 Объявляет — const NumericType ActualUIMax = FMath::Min(UIMax, ClampMax);
78 Записывает в MinValue значение ClampMinString.Len() ? ClampMin : TOptional<NumericType>()
79 Записывает в MaxValue значение ClampMaxString.Len() ? ClampMax : TOptional<NumericType>()
80 Записывает в MinSliderValue значение (ActualUIMinString.Len()) ? ActualUIMin : TOptional<NumericType>()
81 Записывает в MaxSliderValue значение (ActualUIMaxString.Len()) ? ActualUIMax : TOptional<NumericType>()
83 Если ((ActualUIMin >= ActualUIMax) && (MinSliderValue.IsSet() && MaxSliderValue.IsSet()))
85   Вызывает UE_LOGF(LogTemp, Warning, "UI Min (%ls) >= UI Max (%ls) for Ranged Numeric property %ls", *ActualUIMinString, *ActualUIMaxString, Property ? *Property->GetPathName() : TEXT(""))
88 Записывает в SliderExponent значение NumericType(1)
89 Если (SliderExponentString.Len())
91   Вызывает TTypeFromString<NumericType>::FromString(SliderExponent, *SliderExponentString)
94 Записывает в Delta значение NumericType(0)
95 Если (DeltaString.Len())
97   Вызывает TTypeFromString<NumericType>::FromString(Delta, *DeltaString)
100 Записывает в LinearDeltaSensitivity значение 0
101 Если (LinearDeltaSensitivityString.Len())
103   Вызывает TTypeFromString<int32>::FromString(LinearDeltaSensitivity, *LinearDeltaSensitivityString)
106 Записывает в Delta значение (LinearDeltaSensitivity != 0 && Delta == NumericType(0)) ? NumericType(1) : Delta
108 Объявляет — NumericType WheelStepValue = NumericType(0);
110 Если (!WheelStepString.IsEmpty())
112   Вызывает TTypeFromString<NumericType>::FromString(WheelStepValue, *WheelStepString)
113   Записывает в WheelStep значение WheelStepString.Len() ? WheelStepValue : TOptional<NumericType>()
```

<a id="sym-1083908"></a>

## TNumericPropertyParams::TNumericPropertyParams::__anon7cd0a0760102

Source/Editor/PropertyEditor/Public/NumericPropertyParams.h, строка 30 · function

```
TNumericPropertyParams::TNumericPropertyParams::__anon7cd0a0760102(const FName& Key)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [Property]
31 Возвращает Property->GetMetaData(Key)
```

<a id="sym-1083909"></a>

## TNumericPropertyParams::GetLinearDeltaSensitivityAttribute

Source/Editor/PropertyEditor/Public/NumericPropertyParams.h, строка 117 · function

```
TAttribute<int32> TNumericPropertyParams::GetLinearDeltaSensitivityAttribute() const
```

AST · строки 117–120

```
119 Возвращает LinearDeltaSensitivity != 0 ? TAttribute<int32>(LinearDeltaSensitivity) : TAttribute<int32>()
```

<a id="sym-1083910"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 45 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAssetSelected,const FAssetData &)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetSelected,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083911"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 46 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldSetAsset,const FAssetData &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldSetAsset,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083912"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 47 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterAsset,const FAssetData &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterAsset,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083913"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 48 · prototype

```
DECLARE_DELEGATE_OneParam(FOnComponentSelected,const UActorComponent *)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnComponentSelected,const UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083914"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 49 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterComponent,const UActorComponent *)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterComponent,const UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1083915"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 50 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetActorFilters,TSharedPtr<FSceneOutlinerFilters> &)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetActorFilters,TSharedPtr<FSceneOutlinerFilters> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083916"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 51 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGetPropertyComboBoxStrings,TArray<TSharedPtr<FString>> &,TArray<TSharedPtr<SToolTip>> &,TArray<bool> &)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetPropertyComboBoxStrings,TArray<TSharedPtr<FString>> &,TArray<TSharedPtr<SToolTip>> &,TArray<bool> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1083917"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 52 · prototype

```
DECLARE_DELEGATE_RetVal(FString,FOnGetPropertyComboBoxValue)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FOnGetPropertyComboBoxValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1083918"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 53 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPropertyComboBoxValueSelected,const FString &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertyComboBoxValueSelected,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083919"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 54 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnInstancedPropertyIteration,IDetailCategoryBuilder &,IDetailGroup *,TSharedRef<IPropertyHandle> &)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnInstancedPropertyIteration,IDetailCategoryBuilder &,IDetailGroup *,TSharedRef<IPropertyHandle> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1083920"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 55 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnIsEnabled)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnIsEnabled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1083921"></a>

## DECLARE_DELEGATE_TwoParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 56 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSetOptional,FProperty *,const UClass *)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetOptional,FProperty *,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1083922"></a>

## FPropertyComboBoxArgs::FPropertyComboBoxArgs

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 80 · function

```
FPropertyComboBoxArgs::FPropertyComboBoxArgs()
```

AST · строки 80–81

```
81 Пустое тело функции.
```

<a id="sym-1083923"></a>

## FPropertyComboBoxArgs::FPropertyComboBoxArgs

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 84 · function

```
FPropertyComboBoxArgs::FPropertyComboBoxArgs(const TSharedPtr<IPropertyHandle> & InPropertyHandle,FOnGetPropertyComboBoxStrings InOnGetStrings=FOnGetPropertyComboBoxStrings (),FOnGetPropertyComboBoxValue InOnGetValue=FOnGetPropertyComboBoxValue (),FOnPropertyComboBoxValueSelected InOnValueSelected=FOnPropertyComboBoxValueSelected ())
```

AST · строки 84–92

```
88 Инициализирует — : PropertyHandle(InPropertyHandle) , OnGetStrings(InOnGetStrings) , OnGetValue(InOnGetValue) , OnValueSelected(InOnValueSelected)
92 Пустое тело функции.
```

<a id="sym-1083924"></a>

## FPropertyFunctionCallArgs::FPropertyFunctionCallArgs

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 111 · function

```
FPropertyFunctionCallArgs::FPropertyFunctionCallArgs(UFunction * InFunction,const FOnExecute & InOnExecute,const FOnCanExecute & InOnCanExecute={},const TOptional<FText> & InLabelOverride={},const TOptional<FText> & InToolTipTextOverride={},FTextBuilder * InSearchText=nullptr)
```

AST · строки 111–125

```
118 Инициализирует — : Function(InFunction) , LabelOverride(InLabelOverride) , ToolTipTextOverride(InToolTipTextOverride) , OnExecute(InOnExecute) , OnCanExecute(InOnCanExecute) , SearchText(InSearchText)
124 Пустое тело функции.
```

<a id="sym-1083925"></a>

## FPropertyFunctionCallDelegates::FPropertyFunctionCallDelegates

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 140 · function

```
FPropertyFunctionCallDelegates::FPropertyFunctionCallDelegates(const FOnExecute & InOnExecute,const FOnCanExecute & InOnCanExecute={})
```

AST · строки 140–146

```
143 Инициализирует — : OnExecute(InOnExecute) , OnCanExecute(InOnCanExecute)
145 Пустое тело функции.
```

<a id="sym-1083926"></a>

## FPropertyFunctionCallDelegates::FPropertyFunctionCallDelegates

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 148 · function

```
FPropertyFunctionCallDelegates::FPropertyFunctionCallDelegates(const FOnGetExecutionContext & InOnGetExecutionContext)
```

AST · строки 148–151

```
149 Инициализирует — : OnGetExecutionContext(InOnGetExecutionContext)
150 Пустое тело функции.
```

<a id="sym-1083927"></a>

## PropertyCustomizationHelpers::MakeCustomButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 156 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeCustomButton(const FSlateBrush * IconBrush,FSimpleDelegate OnClicked,TAttribute<FText> ToolTipText=FText (),TAttribute<bool> IsEnabled=true,TAttribute<EVisibility> IsVisible=EVisibility::Visible)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079575)

<a id="sym-1083928"></a>

## PropertyCustomizationHelpers::MakeResetButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 157 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeResetButton(FSimpleDelegate OnResetClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079576)

<a id="sym-1083929"></a>

## PropertyCustomizationHelpers::MakeAddButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 158 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate OnAddClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079577)

<a id="sym-1083930"></a>

## PropertyCustomizationHelpers::MakeRemoveButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 159 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeRemoveButton(FSimpleDelegate OnRemoveClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079578)

<a id="sym-1083931"></a>

## PropertyCustomizationHelpers::MakeEditButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 160 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditButton(FSimpleDelegate OnEditClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079579)

<a id="sym-1083932"></a>

## PropertyCustomizationHelpers::MakeEmptyButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 161 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEmptyButton(FSimpleDelegate OnEmptyClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079580)

<a id="sym-1083933"></a>

## PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 162 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton(FExecuteAction OnInsertClicked,FExecuteAction OnDeleteClicked,FExecuteAction OnDuplicateClicked)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079603)

<a id="sym-1083934"></a>

## PropertyCustomizationHelpers::MakeDeleteButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 163 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate OnDeleteClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079582)

<a id="sym-1083935"></a>

## PropertyCustomizationHelpers::MakeClearButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 164 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeClearButton(FSimpleDelegate OnClearClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079583)

<a id="sym-1083936"></a>

## PropertyCustomizationHelpers::MakeVisibilityButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 165 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeVisibilityButton(FOnClicked OnVisibilityClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> VisibilityDelegate=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079600)

<a id="sym-1083937"></a>

## PropertyCustomizationHelpers::MakeNewBlueprintButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 166 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeNewBlueprintButton(FSimpleDelegate OnNewBlueprintClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079602)

<a id="sym-1083938"></a>

## PropertyCustomizationHelpers::MakeUseSelectedButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 167 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeUseSelectedButton(FSimpleDelegate OnUseSelectedClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true,const bool IsActor=false)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079581)

<a id="sym-1083939"></a>

## PropertyCustomizationHelpers::MakeBrowseButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 168 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate OnFindClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true,const bool IsActor=false,const TAttribute<const FSlateBrush * > & InIconOverride=TAttribute<const FSlateBrush * > ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079601)

<a id="sym-1083940"></a>

## PropertyCustomizationHelpers::MakeAssetPickerAnchorButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 169 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerAnchorButton(FOnGetAllowedClasses OnGetAllowedClasses,FOnAssetSelected OnAssetSelectedFromPicker,const TSharedPtr<IPropertyHandle> & PropertyHandle=TSharedPtr<IPropertyHandle> ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079604)

<a id="sym-1083941"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 170 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const TArray<const UClass * > & AllowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle=TSharedPtr<IPropertyHandle> (),const TArray<FAssetData> & OwnerAssetArray=TArray<FAssetData> ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079605)

<a id="sym-1083942"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 171 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const TArray<const UClass * > & AllowedClasses,const TArray<const UClass * > & DisallowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle=TSharedPtr<IPropertyHandle> (),const TArray<FAssetData> & OwnerAssetArray=TArray<FAssetData> ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079606)

<a id="sym-1083943"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 172 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const bool AllowCopyPaste,const TArray<const UClass * > & AllowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle=TSharedPtr<IPropertyHandle> (),const TArray<FAssetData> & OwnerAssetArray=TArray<FAssetData> ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079607)

<a id="sym-1083944"></a>

## PropertyCustomizationHelpers::MakeAssetPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 173 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeAssetPickerWithMenu(const FAssetData & InitialObject,const bool AllowClear,const bool AllowCopyPaste,const TArray<const UClass * > & AllowedClasses,const TArray<const UClass * > & DisallowedClasses,const TArray<UFactory * > & NewAssetFactories,FOnShouldFilterAsset OnShouldFilterAsset,FOnAssetSelected OnSet,FSimpleDelegate OnClose,const TSharedPtr<IPropertyHandle> & PropertyHandle=TSharedPtr<IPropertyHandle> (),const TArray<FAssetData> & OwnerAssetArray=TArray<FAssetData> ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079608)

<a id="sym-1083945"></a>

## PropertyCustomizationHelpers::MakeActorPickerAnchorButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 174 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerAnchorButton(FOnGetActorFilters OnGetActorFilters,FOnActorSelected OnActorSelectedFromPicker)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079609)

<a id="sym-1083946"></a>

## PropertyCustomizationHelpers::MakeActorPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 175 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerWithMenu(AActor * const InitialActor,const bool AllowClear,FOnShouldFilterActor ActorFilter,FOnActorSelected OnSet,FSimpleDelegate OnClose,FSimpleDelegate OnUseSelected)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079610)

<a id="sym-1083947"></a>

## PropertyCustomizationHelpers::MakeActorPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 176 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeActorPickerWithMenu(AActor * const InitialActor,const bool AllowClear,const bool AllowPickingLevelInstanceContent,FOnShouldFilterActor ActorFilter,FOnActorSelected OnSet,FSimpleDelegate OnClose,FSimpleDelegate OnUseSelected,bool bDisplayUseSelected=true,bool bShowTransient=false)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079611)

<a id="sym-1083948"></a>

## PropertyCustomizationHelpers::MakeComponentPickerWithMenu

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 177 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeComponentPickerWithMenu(UActorComponent * const InitialComponent,const bool AllowClear,FOnShouldFilterActor ActorFilter,FOnShouldFilterComponent ComponentFilter,FOnComponentSelected OnSet,FSimpleDelegate OnClose,UWorld * PickerWorld=nullptr,bool bShowTransient=false)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079612)

<a id="sym-1083949"></a>

## PropertyCustomizationHelpers::MakeInteractiveActorPicker

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 178 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeInteractiveActorPicker(FOnGetAllowedClasses OnGetAllowedClasses,FOnShouldFilterActor OnShouldFilterActor,FOnActorSelected OnActorSelectedFromPicker)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079613)

<a id="sym-1083950"></a>

## PropertyCustomizationHelpers::MakeSceneDepthPicker

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 179 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSceneDepthPicker(FOnSceneDepthLocationSelected OnSceneDepthLocationSelected)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079614)

<a id="sym-1083951"></a>

## PropertyCustomizationHelpers::MakeEditConfigHierarchyButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 180 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditConfigHierarchyButton(FSimpleDelegate OnEditConfigClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079615)

<a id="sym-1083952"></a>

## PropertyCustomizationHelpers::MakeDocumentationButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 181 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeDocumentationButton(const TSharedRef<FPropertyEditor> & InPropertyEditor)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079616)

<a id="sym-1083953"></a>

## PropertyCustomizationHelpers::MakeSaveButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 182 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSaveButton(FSimpleDelegate OnSaveClicked,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079617)

<a id="sym-1083954"></a>

## PropertyCustomizationHelpers::MakeSetOptionalButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 183 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeSetOptionalButton(FOnSetOptional OnSetOptional,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079584)

<a id="sym-1083955"></a>

## PropertyCustomizationHelpers::MakePickOptionalButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 184 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePickOptionalButton(FOnSetOptional OnSetOptional,FSimpleDelegate OnClearOptional,const TSharedRef<FPropertyNode> & PropertyNode,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079586)

<a id="sym-1083956"></a>

## PropertyCustomizationHelpers::MakeClearOptionalButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 185 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeClearOptionalButton(FSimpleDelegate OnClearOptional,TAttribute<FText> OptionalToolTipText=FText (),TAttribute<bool> IsEnabled=true)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079588)

<a id="sym-1083957"></a>

## PropertyCustomizationHelpers::MakeFunctionCallButton

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 186 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeFunctionCallButton(const FPropertyFunctionCallArgs & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079589)

<a id="sym-1083958"></a>

## PropertyCustomizationHelpers::AddFunctionCallWidgets

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 187 · prototype

```
void PropertyCustomizationHelpers::AddFunctionCallWidgets(IDetailGroup & RootGroup,const TArrayView<UFunction * > & InCallInEditorFunctions,const FPropertyFunctionCallDelegates & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079595)

<a id="sym-1083959"></a>

## PropertyCustomizationHelpers::AddFunctionCallWidgets

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 188 · prototype

```
void PropertyCustomizationHelpers::AddFunctionCallWidgets(IDetailLayoutBuilder & DetailBuilder,const TArrayView<UFunction * > & InCallInEditorFunctions,const FPropertyFunctionCallDelegates & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079596)

<a id="sym-1083960"></a>

## PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 189 · prototype

```
void PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass(IDetailGroup & RootGroup,const UClass * Class,const FPropertyFunctionCallDelegates & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079597)

<a id="sym-1083961"></a>

## PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 190 · prototype

```
void PropertyCustomizationHelpers::AddCallInEditorFunctionCallWidgetsForClass(IDetailLayoutBuilder & DetailBuilder,const UClass * Class,const FPropertyFunctionCallDelegates & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079598)

<a id="sym-1083962"></a>

## PropertyCustomizationHelpers::GetEditConditionProperty

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 193 · prototype

```
FBoolProperty * PropertyCustomizationHelpers::GetEditConditionProperty(const FProperty * InProperty,bool & bNegate)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079618)

Комментарий исходника

```
@return the FBoolProperty edit condition property if one exists.
```

<a id="sym-1083963"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 196 · prototype

```
TArray<UFactory * > PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(const TArray<const UClass * > & Classes)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079619)

Комментарий исходника

```
Returns a list of factories which can be used to create new assets, based on the supplied class
```

<a id="sym-1083964"></a>

## PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 199 · prototype

```
TArray<UFactory * > PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(const TArray<const UClass * > & Classes,const TArray<const UClass * > & DisallowedClasses)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079620)

Комментарий исходника

```
Returns a list of factories which can be used to create new assets, based on the supplied classes and respecting the disallowed set
```

<a id="sym-1083965"></a>

## PropertyCustomizationHelpers::MakePropertyComboBox

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 206 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePropertyComboBox(const FPropertyComboBoxArgs & InArgs)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079636)

Комментарий исходника

```
Build a combo button that you bind to a Name/String/Enum property or display using general delegates, using an arguments structure

@param InArgs Options used to create combo box
```

<a id="sym-1083966"></a>

## PropertyCustomizationHelpers::MakePropertyComboBox

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 216 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakePropertyComboBox(const TSharedPtr<IPropertyHandle> & InPropertyHandle,FOnGetPropertyComboBoxStrings OnGetStrings=FOnGetPropertyComboBoxStrings (),FOnGetPropertyComboBoxValue OnGetValue=FOnGetPropertyComboBoxValue (),FOnPropertyComboBoxValueSelected OnValueSelected=FOnPropertyComboBoxValueSelected ())
```

[Разбор связанной реализации](symbols-1080.md#sym-1079637)

Комментарий исходника

```
Build a combo button that you bind to a Name/String/Enum property or display using general delegates

@param InPropertyHandle	If set, will bind to a specific property. If this is null, all 3 delegates must be set
@param OnGetStrings		Delegate that will generate the list of possible strings. If not set will generate using property handle
@param OnGetValue		Delegate that is called to get the current string value to display. If not set will generate using property handle
@param OnValueSelected	Delegate called when a string is selected. If not set will set the property handle
```

<a id="sym-1083967"></a>

## PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 226 · prototype

```
void PropertyCustomizationHelpers::MakeInstancedPropertyCustomUI(TMap<FName,IDetailGroup * > & ExistingGroup,IDetailCategoryBuilder & BaseCategory,TSharedRef<IPropertyHandle> & BaseProperty,FOnInstancedPropertyIteration AddRowDelegate)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079638)

Комментарий исходника

```
Loops through all of an instanced object property's child properties and call AddRowDelegate on properties that needs to be added to the UI to let us customize it.

@param ExistingGroup  A map used internally to determine the existing group categories. Should be empty.
@param BaseCategory   The category that will be used as the root of the instanced object properties.
@param BaseProperty   The instanced class property.
@param AddRowDelegate The delegate that will be called on each child property.
```

<a id="sym-1083968"></a>

## PropertyCustomizationHelpers::GetClassesFromMetadataString

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 232 · prototype

```
TArray<const UClass * > PropertyCustomizationHelpers::GetClassesFromMetadataString(const FString & MetadataString)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079639)

Комментарий исходника

```
Parse and load the given metadata string into a list of allowed classes.
The metadata string is likely from something like AllowedClasses or DisallowedClasses.
```

<a id="sym-1083969"></a>

## PropertyCustomizationHelpers::GetStructsFromMetadataString

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 238 · prototype

```
TArray<const UScriptStruct * > PropertyCustomizationHelpers::GetStructsFromMetadataString(const FString & MetadataString)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079641)

Комментарий исходника

```
Parse and load the given metadata string into a list of allowed structs.
The metadata string is likely from something like AllowedClasses or DisallowedClasses.
```

<a id="sym-1083970"></a>

## PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 243 · prototype

```
void PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass(const UClass * InClass,TArray<UFunction * > & OutCallInEditorFunctions,EFieldIterationFlags InIterationFlags=EFieldIterationFlags::IncludeSuper)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079650)

<a id="sym-1083971"></a>

## PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 248 · prototype

```
void PropertyCustomizationHelpers::GetCallInEditorFunctionsForClass(const UClass * InClass,const TFunctionRef<bool (const UFunction *)> & InFunctionFilter,TArray<UFunction * > & OutCallInEditorFunctions,EFieldIterationFlags InIterationFlags=EFieldIterationFlags::IncludeSuper)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079651)

Комментарий исходника

```
@param InFunctionFilter	A filter to select candidate UFunctions
```

<a id="sym-1083972"></a>

## PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 253 · prototype

```
TSharedRef<SWidget> PropertyCustomizationHelpers::MakeEditInlineObjectClassPicker(TSharedRef<IPropertyHandle> PropertyHandle,FOnClassPicked OnClassPicked,TSharedPtr<IClassViewerFilter> AdditionalClassFilter=nullptr)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079643)

Комментарий исходника

```
Makes a class picker widget for the given instanced editinline UObject property handle. Shares code with SPropertyEditorInline, but doesn't create a combo button, just the class picker.
```

<a id="sym-1083973"></a>

## PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 258 · prototype

```
void PropertyCustomizationHelpers::CreateNewInstanceOfEditInlineObjectClass(TSharedRef<IPropertyHandle> PropertyHandle,UClass * Class,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079645)

Комментарий исходника

```
Creates a new instance of the given object class inside the given property handle, mimicking what the SPropertyEditorEditInline widget does on class selection
```

<a id="sym-1083974"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 264 · prototype

```
DECLARE_DELEGATE_RetVal(const UObject *,FOnGetObject)
```

Явное объявление · строки 264–264

```
Объявляет одноадресный делегат. Аргументы объявления — (const UObject *,FOnGetObject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1083975"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 267 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetObject,const FAssetData &)
```

Явное объявление · строки 267–267

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetObject,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083976"></a>

## SObjectPropertyEntryBox::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 277 · function

```
SObjectPropertyEntryBox::SLATE_BEGIN_ARGS(SObjectPropertyEntryBox)
```

AST · строки 277–285

```
278 Инициализирует — : _AllowedClass( UObject::StaticClass() ) , _AllowClear( true ) , _DisplayUseSelected( true ) , _DisplayBrowse( true ) , _EnableContentPicker(true) , _DisplayCompactSize(false) , _DisplayThumbnail(true)
285 Пустое тело функции.
```

<a id="sym-1083977"></a>

## SObjectPropertyEntryBox::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 287 · prototype

```
SObjectPropertyEntryBox::SLATE_ATTRIBUTE(FString,ObjectPath)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The path to the object
```

<a id="sym-1083978"></a>

## SObjectPropertyEntryBox::GetDesiredWidth

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 339 · prototype

```
void SObjectPropertyEntryBox::GetDesiredWidth(float & OutMinDesiredWidth,float & OutMaxDesiredWidth)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079624)

<a id="sym-1083979"></a>

## SObjectPropertyEntryBox::OpenEntryBox

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 341 · prototype

```
void SObjectPropertyEntryBox::OpenEntryBox()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079625)

<a id="sym-1083980"></a>

## SObjectPropertyEntryBox::OnSetObject

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 347 · prototype

```
void SObjectPropertyEntryBox::OnSetObject(const FAssetData & InObject)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079627)

Комментарий исходника

```
Delegate function called when an object is changed
```

<a id="sym-1083981"></a>

## SObjectPropertyEntryBox::OnGetObjectPath

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 350 · prototype

```
FString SObjectPropertyEntryBox::OnGetObjectPath() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079626)

Комментарий исходника

```
@return the object path for the object we are viewing
```

<a id="sym-1083982"></a>

## SObjectPropertyEntryBox::IsEnabled

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 352 · prototype

```
bool SObjectPropertyEntryBox::IsEnabled() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079628)

<a id="sym-1083983"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 373 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetClass,const UClass *)
```

Явное объявление · строки 373–373

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetClass,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083984"></a>

## SClassPropertyEntryBox::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 383 · function

```
SClassPropertyEntryBox::SLATE_BEGIN_ARGS(SClassPropertyEntryBox)
```

AST · строки 383–392

```
384 Инициализирует — : _MetaClass(UObject::StaticClass()) , _RequiredInterface(nullptr) , _AllowAbstract(false) , _IsBlueprintBaseOnly(false) , _AllowNone(true) , _HideViewOptions(false) , _ShowDisplayNames(false) , _ShowTreeView(false)
392 Пустое тело функции.
```

<a id="sym-1083985"></a>

## SClassPropertyEntryBox::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 394 · prototype

```
SClassPropertyEntryBox::SLATE_ARGUMENT(const UClass *,MetaClass)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The meta class that the selected class must be a child-of (required)
```

<a id="sym-1083986"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 430 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetStruct,const UScriptStruct *)
```

Явное объявление · строки 430–430

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetStruct,const UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1083987"></a>

## SStructPropertyEntryBox::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 440 · function

```
SStructPropertyEntryBox::SLATE_BEGIN_ARGS(SStructPropertyEntryBox)
```

AST · строки 440–446

```
441 Инициализирует — : _MetaStruct(nullptr) , _AllowNone(true) , _HideViewOptions(false) , _ShowDisplayNames(false) , _ShowTreeView(false)
446 Пустое тело функции.
```

<a id="sym-1083988"></a>

## SStructPropertyEntryBox::SLATE_ARGUMENT

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 448 · prototype

```
SStructPropertyEntryBox::SLATE_ARGUMENT(const UScriptStruct *,MetaStruct)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The meta class that the selected struct must be a child-of (optional)
```

<a id="sym-1083989"></a>

## SProperty::DECLARE_DELEGATE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 479 · prototype

```
SProperty::DECLARE_DELEGATE(FOnPropertyValueChanged)
```

Явное объявление · строки 479–479

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertyValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1083990"></a>

## SProperty::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 481 · function

```
SProperty::SLATE_BEGIN_ARGS(SProperty)
```

AST · строки 481–484

```
482 Инициализирует — : _ShouldDisplayName( true ) , _DisplayResetToDefault( true )
484 Пустое тело функции.
```

<a id="sym-1083991"></a>

## SProperty::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 486 · prototype

```
SProperty::SLATE_ATTRIBUTE(FText,DisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The display name to use in the default property widget
```

<a id="sym-1083992"></a>

## SProperty::Construct

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 496 · prototype

```
void SProperty::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-1080.md#sym-1079631)

<a id="sym-1083993"></a>

## SProperty::ResetToDefault

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 501 · prototype

```
void SProperty::ResetToDefault()
```

[Разбор связанной реализации](symbols-1080.md#sym-1079632)

Комментарий исходника

```
Resets the property to default
```

<a id="sym-1083994"></a>

## SProperty::ShouldShowResetToDefault

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 506 · prototype

```
bool SProperty::ShouldShowResetToDefault() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079634)

Комментарий исходника

```
@return Whether or not the reset to default option should be visible
```

<a id="sym-1083995"></a>

## SProperty::GetResetToDefaultLabel

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 511 · prototype

```
FText SProperty::GetResetToDefaultLabel() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079633)

Комментарий исходника

```
@return a label suitable for displaying in a reset to default menu
```

<a id="sym-1083996"></a>

## SProperty::IsValidProperty

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 518 · prototype

```
bool SProperty::IsValidProperty() const
```

[Разбор связанной реализации](symbols-1080.md#sym-1079635)

Комментарий исходника

```
Returns whether or not this property is valid.  Sometimes property widgets are created even when their FProperty is not exposed to the user.  In that case the property is invalid
Properties can also become invalid if selection changes in the detail view and this value is stored somewhere.
@return Whether or not the property is valid.
```

<a id="sym-1083997"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 526 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGenerateArrayElementWidget,TSharedRef<IPropertyHandle>,int32,IDetailChildrenBuilder &)
```

Явное объявление · строки 526–526

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGenerateArrayElementWidget,TSharedRef<IPropertyHandle>,int32,IDetailChildrenBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1083998"></a>

## FDetailArrayBuilder::FDetailArrayBuilder

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 533 · function

```
FDetailArrayBuilder::FDetailArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,bool InGenerateHeader=true,bool InDisplayResetToDefault=true,bool InDisplayElementNum=true)
```

AST · строки 533–547

```
534 Инициализирует — : ArrayProperty( InBaseProperty->AsArray() ) , BaseProperty( InBaseProperty ) , bGenerateHeader( InGenerateHeader) , bDisplayResetToDefault(InDisplayResetToDefault) , bDisplayElementNum(InDisplayElementNum)
540 Вызывает check( ArrayProperty.IsValid() )
543 Объявляет — FSimpleDelegate OnNumChildrenChanged = FSimpleDelegate::CreateRaw( this, &FDetailArrayBuilder::OnNumChildrenChanged );
544 Записывает в OnNumElementsChangedHandle значение ArrayProperty->SetOnNumElementsChanged( OnNumChildrenChanged )
546 Вызывает BaseProperty->MarkHiddenByCustomization()
```

<a id="sym-1083999"></a>

## FDetailArrayBuilder::~FDetailArrayBuilder

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 549 · function

```
FDetailArrayBuilder::~FDetailArrayBuilder()
```

Передаёт управление ArrayProperty->UnregisterOnNumElementsChanged с аргументами OnNumElementsChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает ArrayProperty->UnregisterOnNumElementsChanged(OnNumElementsChangedHandle)
```

<a id="sym-1084000"></a>

## FDetailArrayBuilder::SetDisplayName

Source/Editor/PropertyEditor/Public/PropertyCustomizationHelpers.h, строка 554 · function

```
void FDetailArrayBuilder::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–557

```
556 Записывает в DisplayName значение InDisplayName
```

