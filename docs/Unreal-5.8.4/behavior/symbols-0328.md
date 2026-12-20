# Записи 327001–328000

[По модулям](README.md) · [Предыдущий том](symbols-0327.md) · [Следующий том](symbols-0329.md)

<a id="sym-327001"></a>

## SlateIM::EndHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 107 · function

```
void SlateIM::EndHorizontalStack()
```

Передаёт управление EndStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает EndStack()
```

<a id="sym-327002"></a>

## SlateIM::BeginVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 112 · function

```
void SlateIM::BeginVerticalStack(bool bMaximizeContent)
```

AST · строки 112–120

```
114 Если (bMaximizeContent)
116   Вызывает SlateIM::Maximize()
119 Вызывает BeginStack(Orient_Vertical)
```

<a id="sym-327003"></a>

## SlateIM::EndVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 122 · function

```
void SlateIM::EndVerticalStack()
```

Передаёт управление EndStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает EndStack()
```

<a id="sym-327004"></a>

## SlateIM::BeginHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 127 · function

```
void SlateIM::BeginHorizontalWrap(bool bMaximizeContent)
```

AST · строки 127–135

```
129 Если (bMaximizeContent)
131   Вызывает SlateIM::Maximize()
134 Вызывает BeginWrap(Orient_Horizontal)
```

<a id="sym-327005"></a>

## SlateIM::EndHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 137 · function

```
void SlateIM::EndHorizontalWrap()
```

Передаёт управление EndWrap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает EndWrap()
```

<a id="sym-327006"></a>

## SlateIM::BeginVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 142 · function

```
void SlateIM::BeginVerticalWrap(bool bMaximizeContent)
```

AST · строки 142–150

```
144 Если (bMaximizeContent)
146   Вызывает SlateIM::Maximize()
149 Вызывает BeginWrap(Orient_Vertical)
```

<a id="sym-327007"></a>

## SlateIM::EndVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 152 · function

```
void SlateIM::EndVerticalWrap()
```

Передаёт управление EndWrap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает EndWrap()
```

<a id="sym-327008"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 157 · function

```
void SlateIM::BeginBorder(const FSlateBrush * BackgroundImage,EOrientation Orientation,bool bAbsorbMouse,FMargin ContentPadding)
```

Передаёт управление BeginBorder с аргументами BackgroundImage, {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding}. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает BeginBorder(BackgroundImage, {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding})
```

<a id="sym-327009"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 162 · function

```
void SlateIM::BeginBorder(const FSlateBrush * BackgroundImage,const FBorderParams & Params)
```

AST · строки 162–186

```
164 Объявляет — TSharedPtr<SImCompoundWidget> ContainerWidget;
168 Объявляет — FWidgetScope<SImCompoundWidget> Scope(Params.ContentPadding, HAlign_Fill, VAlign_Fill, false);
169 Записывает в ContainerWidget значение Scope.GetWidget()
171 Если (!ContainerWidget)
173   Записывает в ContainerWidget значение SNew(SImCompoundWidget)
175   Вызывает Scope.UpdateWidget(ContainerWidget)
179 Вызывает ContainerWidget->SetBackgroundImage(BackgroundImage)
180 Вызывает ContainerWidget->SetContentPadding(Params.ContentPadding)
181 Вызывает ContainerWidget->SetAbsorbMouse(Params.bAbsorbMouse)
182 Вызывает ContainerWidget->SetOrientation(Params.Orientation)
185 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-327010"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 188 · function

```
void SlateIM::BeginBorder(const FName BorderStyleName,EOrientation Orientation,bool bAbsorbMouse,FMargin ContentPadding)
```

AST · строки 188–191

```
190 Вызывает BeginBorder(FAppStyle::GetBrush(BorderStyleName), {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding})
```

<a id="sym-327011"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 193 · function

```
void SlateIM::BeginBorder(const FName BorderStyleName,const FBorderParams & Params)
```

AST · строки 193–196

```
195 Вызывает BeginBorder(FAppStyle::GetBrush(BorderStyleName), Params)
```

<a id="sym-327012"></a>

## SlateIM::EndBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 198 · function

```
void SlateIM::EndBorder()
```

AST · строки 198–201

```
200 Вызывает FSlateIMManager::Get().PopContainer<SImCompoundWidget>()
```

<a id="sym-327013"></a>

## SlateIM::BeginScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 203 · function

```
bool SlateIM::BeginScrollBox(EOrientation Orientation)
```

Возвращает результат BeginScrollBox с аргументами {.Orientation = Orientation}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает BeginScrollBox({.Orientation = Orientation})
```

<a id="sym-327014"></a>

## SlateIM::BeginScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 208 · function

```
bool SlateIM::BeginScrollBox(const FScrollBoxParams & Params)
```

AST · строки 208–238

```
210 Объявляет — TSharedPtr<SImScrollBox> ContainerWidget;
212 Объявляет — bool bUserScrolled = false;
214 Объявляет — FWidgetScope<SImScrollBox> Scope(false);
215 Записывает в ContainerWidget значение Scope.GetWidget()
217 Если (!ContainerWidget)
219   Записывает в ContainerWidget значение SNew(SImScrollBox) .Orientation(Params.Orientation) .OnUserScrolled_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](float Offset) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
227   Вызывает Scope.UpdateWidget(ContainerWidget)
229 Иначе
231   Записывает в bUserScrolled значение Scope.IsActivatedThisFrame()
235 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
237 Возвращает bUserScrolled
```

<a id="sym-327015"></a>

## SlateIM::BeginScrollBox::__anon08e1a8230102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 223 · function

```
SlateIM::BeginScrollBox::__anon08e1a8230102(float Offset)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
224 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327016"></a>

## SlateIM::EndScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 240 · function

```
void SlateIM::EndScrollBox()
```

AST · строки 240–243

```
242 Вызывает FSlateIMManager::Get().PopContainer<SImScrollBox>()
```

<a id="sym-327017"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 245 · function

```
void SlateIM::BeginPopUp(const FName BorderStyleName,const FPopUpParams & Params)
```

AST · строки 245–248

```
247 Вызывает BeginPopUp(FAppStyle::GetBrush(BorderStyleName), Params)
```

<a id="sym-327018"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 250 · function

```
void SlateIM::BeginPopUp(const FName BorderStyleName,EOrientation Orientation,bool bAbsorbMouse,FMargin ContentPadding)
```

AST · строки 250–253

```
252 Вызывает BeginPopUp(FAppStyle::GetBrush(BorderStyleName), {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding})
```

<a id="sym-327019"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 255 · function

```
void SlateIM::BeginPopUp(const FSlateBrush * BorderBrush,EOrientation Orientation,bool bAbsorbMouse,FMargin ContentPadding)
```

Передаёт управление BeginPopUp с аргументами BorderBrush, {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding}. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает BeginPopUp(BorderBrush, {.Orientation = Orientation, .bAbsorbMouse = bAbsorbMouse, .ContentPadding = ContentPadding})
```

<a id="sym-327020"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 260 · function

```
void SlateIM::BeginPopUp(const FSlateBrush * BorderBrush,const FPopUpParams & Params)
```

AST · строки 260–285

```
262 Объявляет — TSharedPtr<SImPopUp> ContainerWidget;
264 Объявляет — FWidgetScope<SImPopUp> Scope(FMargin(0));
265 Записывает в ContainerWidget значение Scope.GetWidget()
267 Если (!ContainerWidget)
269   Записывает в ContainerWidget значение SNew(SImPopUp) .ShowMenuBackground(false)
273   Вызывает Scope.UpdateWidget(ContainerWidget)
278 Объявляет — constexpr bool bIsOpen = true;
279 Объявляет — constexpr bool bSetFocus = false;
280 Вызывает ContainerWidget->SetIsOpen(bIsOpen, bSetFocus)
283 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
284 Вызывает SlateIM::BeginBorder(BorderBrush, Params.Orientation, Params.bAbsorbMouse, Params.ContentPadding)
```

<a id="sym-327021"></a>

## SlateIM::EndPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 287 · function

```
void SlateIM::EndPopUp()
```

AST · строки 287–291

```
289 Вызывает SlateIM::EndBorder()
290 Вызывает FSlateIMManager::Get().PopContainer<SImPopUp>()
```

<a id="sym-327022"></a>

## SlateIM::BeginTableRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 293 · function

```
void SlateIM::BeginTableRow()
```

AST · строки 293–344

```
296 Объявляет — TSharedPtr<FSlateIMTableBody> Body = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableBody>();
297 Объявляет — TSharedPtr<FSlateIMTableRow> ParentRow = !Body.IsValid() ? FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>() : nullptr;
298 Если (ensureMsgf(Body || ParentRow, TEXT("Table Rows/Cells can only exist within Table Bodies")))
300   Объявляет — TSharedPtr<SImTableView> Table;
302   Если (Body)
304     Записывает в Table значение Body->GetOwningTable()
306   Иначе
306     Если (ParentRow)
308       Записывает в Table значение ParentRow->GetOwningTable()
311   Объявляет — TSharedPtr<FSlateIMTableRow> TableRow;
314   Объявляет — FWidgetScope<FSlateIMTableRow> Scope;
315   Записывает в TableRow значение Scope.GetWidget()
317   Если (!TableRow)
319     Записывает в TableRow значение MakeShared<FSlateIMTableRow>()
320     Вызывает Scope.UpdateWidget(TableRow)
322   Иначе
322     Если (Table && !Table->IsSameColumnCount(TableRow.ToSharedRef()))
324       Вызывает Scope.UpdateWidget(TableRow)
327   Если (ParentRow)
329     Вызывает TableRow->SetParent(ParentRow)
331   Иначе
333     Вызывает TableRow->SetParent(Body)
336   Если (Table)
338     Вызывает Table->OnRowAdded()
342   Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(TableRow))
```

<a id="sym-327023"></a>

## SlateIM::EndTableRow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 346 · function

```
void SlateIM::EndTableRow()
```

AST · строки 346–349

```
348 Вызывает FSlateIMManager::Get().PopContainer<FSlateIMTableRow>()
```

<a id="sym-327024"></a>

## SlateIM::BeginTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 351 · function

```
void SlateIM::BeginTableColumn(const FName & ColumnID)
```

AST · строки 351–377

```
353 Если (TSharedPtr<FSlateIMTableHeader> Header = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
355   Если (TSharedPtr<SImTableView> Table = Header->GetOwningTable())
357     Объявляет — constexpr bool bAutoSize = false;
358     Объявляет — const FSlateIMSlotData SlotData = FSlateIMManager::Get().GetCurrentAlignmentData(Defaults::Padding, HAlign_Fill, VAlign_Fill, bAutoSize , Defaults::MinWidth, Defaults::MinHeight, Defaults::MaxWidth, Defaults::MaxHeight);
361     Вызывает Table->AddColumn(ColumnID, FSlateIMManager::Get().GetCurrentRoot().CurrentToolTip, SlotData)
363     Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().CurrentToolTip.Empty()
364     Вызывает FSlateIMManager::Get().ResetAlignmentData()
366     Вызывает SlateIM::BeginHorizontalStack()
368   Иначе
370     Вызывает ensureAlwaysMsgf(Table, TEXT("Internal error: Table header has not been assigned its owning table."))
373 Иначе
375   Вызывает ensureAlwaysMsgf(Header, TEXT("Current container should be a table header - Is there a missing SlateIM::BeginTable() or SlateIM::BeginTableHeader() statement?"))
```

<a id="sym-327025"></a>

## SlateIM::EndTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 379 · function

```
void SlateIM::EndTableColumn()
```

Передаёт управление SlateIM::EndHorizontalStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-327026"></a>

## SlateIM::BeginTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 384 · function

```
void SlateIM::BeginTable(const FTableViewStyle * InStyle,const FTableRowStyle * InRowStyle)
```

Передаёт управление BeginTable с аргументами { .Style = InStyle, .RowStyle = InRowStyle }. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает BeginTable({ .Style = InStyle, .RowStyle = InRowStyle })
```

<a id="sym-327027"></a>

## SlateIM::BeginTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 389 · function

```
void SlateIM::BeginTable(const FTableParams & Params)
```

AST · строки 389–417

```
391 Объявляет — TSharedPtr<SImTableView> ContainerWidget;
395 Объявляет — FWidgetScope<SImTableView> Scope;
396 Записывает в ContainerWidget значение Scope.GetWidget()
398 Вызывает Scope.HashData(Params.Style)
400 Если (!ContainerWidget)
402   Записывает в ContainerWidget значение SNew(SImTableView) .TreeViewStyle(Params.Style) .SelectionMode(Params.SelectionMode)
405   Вызывает Scope.UpdateWidget(ContainerWidget)
407 Иначе
407   Если (Scope.IsDataHashDirty())
409     Вызывает ContainerWidget->SetStyle(Params.Style)
412 Вызывает ContainerWidget->SetTableRowStyle(Params.RowStyle)
413 Вызывает ContainerWidget->BeginTableUpdates()
416 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-327028"></a>

## SlateIM::EndTable

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 419 · function

```
void SlateIM::EndTable()
```

AST · строки 419–490

```
422 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
425   Если (Cell->GetOrientation() == Orient_Horizontal)
427     Вызывает EndTableColumn()
430     Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
432       Вызывает EndTableHeader()
436   Иначе
436     Если (Cell->GetOrientation() == Orient_Vertical)
438       Вызывает SlateIM::EndVerticalStack()
441       Цикл с условием — while (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>())
443         Вызывает EndTableRow()
447       Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableBody>())
449         Вызывает EndTableBody()
454 Иначе
454   Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
456     Вызывает EndTableHeader()
459   Иначе
459     Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>())
461       Цикл с условием — while (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>())
463         Вызывает EndTableRow()
467       Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableBody>())
469         Вызывает EndTableBody()
473     Иначе
473       Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableBody>())
475         Вызывает EndTableBody()
477       Иначе
477         Если (!FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
479           Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a row, body or a table - Is there a missing SlateIM::EndX() statement?"))
480           Завершает вызов без значения
483 Объявляет — TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>();
485 Если (ensureAlwaysMsgf(Table, TEXT("Current container should be a table - Is there a missing SlateIM::EndX() statement?")))
487   Вызывает FSlateIMManager::Get().PopContainer<SImTableView>()
488   Вызывает Table->EndTableUpdates()
```

<a id="sym-327029"></a>

## SlateIM::BeginTableHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 492 · function

```
void SlateIM::BeginTableHeader()
```

AST · строки 492–502

```
494 Если (TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
496   Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(Table->GetHeader()))
498 Иначе
500   Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a table - Is there a missing SlateIM::BeginTable() statement?"))
```

<a id="sym-327030"></a>

## SlateIM::EndTableHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 504 · function

```
void SlateIM::EndTableHeader()
```

AST · строки 504–518

```
507 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
509   Вызывает EndTableColumn()
512 Вызывает FSlateIMManager::Get().PopContainer<FSlateIMTableHeader>()
514 Если (TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
516   Вызывает Table->EndColumnUpdates()
```

<a id="sym-327031"></a>

## SlateIM::NextTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 520 · function

```
void SlateIM::NextTableColumn(const FName & ColumnID)
```

AST · строки 520–539

```
523 Если (TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
525   Вызывает BeginTableHeader()
528 Иначе
528   Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
530     Вызывает EndTableColumn()
532   Иначе
532     Если (!FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
534       Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a table or a table header - Is there a missing SlateIM::BeginTable() or SlateIM::BeginTableHeader() statement?"))
535       Завершает вызов без значения
538 Вызывает BeginTableColumn(ColumnID)
```

<a id="sym-327032"></a>

## SlateIM::AddTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 541 · function

```
void SlateIM::AddTableColumn(const FName & ColumnID,const FStringView & Label)
```

Передаёт управление AddTableColumn с аргументами ColumnID, {.Label = Label}. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает AddTableColumn(ColumnID, {.Label = Label})
```

<a id="sym-327033"></a>

## SlateIM::AddTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 546 · function

```
void SlateIM::AddTableColumn(const FName & ColumnID,const FTableColumnParams & Params)
```

AST · строки 546–565

```
548 Объявляет — FSlateIMAlignmentState AlignmentState = FSlateIMManager::Get().SaveAlignmentState();
551 Вызывает AlignmentState.MinWidth.Reset()
552 Вызывает AlignmentState.MaxWidth.Reset()
553 Вызывает AlignmentState.MinHeight.Reset()
554 Вызывает AlignmentState.MaxHeight.Reset()
556 Вызывает NextTableColumn(ColumnID)
558 Если (!Params.Label.IsEmpty())
560   Вызывает FSlateIMManager::Get().RestoreAlignmentState(AlignmentState)
561   Вызывает SlateIM::Text(Params.Label)
564 Вызывает EndTableColumn()
```

<a id="sym-327034"></a>

## SlateIM::FixedTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 567 · function

```
void SlateIM::FixedTableColumnWidth(float Width)
```

AST · строки 567–572

```
569 Вызывает SlateIM::AutoSize()
570 Вызывает SlateIM::MinWidth(Width)
571 Вызывает SlateIM::MaxWidth(Width)
```

<a id="sym-327035"></a>

## SlateIM::InitialTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 574 · function

```
void SlateIM::InitialTableColumnWidth(float Width)
```

AST · строки 574–578

```
576 Вызывает SlateIM::AutoSize()
577 Вызывает SlateIM::MinWidth(Width)
```

<a id="sym-327036"></a>

## SlateIM::BeginTableBody

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 580 · function

```
void SlateIM::BeginTableBody()
```

AST · строки 580–603

```
583 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
585   Вызывает EndTableColumn()
589 Если (TSharedPtr<FSlateIMTableHeader> Header = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
591   Вызывает EndTableHeader()
594 Если (TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
596   Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(Table->GetBody()))
597   Вызывает Table->BeginTableContent()
599 Иначе
601   Вызывает ensureAlwaysMsgf(false, TEXT("Current container should be a table - Is there a missing SlateIM::BeginTable() statement?"))
```

<a id="sym-327037"></a>

## SlateIM::EndTableBody

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 605 · function

```
void SlateIM::EndTableBody()
```

AST · строки 605–620

```
608 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
610   Вызывает SlateIM::EndVerticalStack()
614 Если (TSharedPtr<FSlateIMTableRow> Row = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>())
616   Вызывает EndTableRow()
619 Вызывает FSlateIMManager::Get().PopContainer<FSlateIMTableBody>()
```

<a id="sym-327038"></a>

## SlateIM::NextTableCell

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 622 · function

```
bool SlateIM::NextTableCell(bool * bOutRowSelected)
```

AST · строки 622–694

```
624 Вызывает SCOPED_NAMED_EVENT_TEXT("SlateIM::NextTableCell", FColorList::Goldenrod)
627 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
629   Если (Cell->GetOrientation() == Orient_Horizontal)
631     Вызывает SlateIM::EndHorizontalStack()
633   Иначе
633     Если (Cell->GetOrientation() == Orient_Vertical)
635       Вызывает SlateIM::EndVerticalStack()
640 Если (TSharedPtr<FSlateIMTableHeader> Header = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableHeader>())
642   Вызывает EndTableHeader()
646 Если (TSharedPtr<SImTableView> Table = FSlateIMManager::Get().GetCurrentContainer<SImTableView>())
648   Вызывает BeginTableBody()
649   Вызывает BeginTableRow()
651 Иначе
651   Если (FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableBody>())
653     Вызывает BeginTableRow()
656 Объявляет — TSharedPtr<FSlateIMTableRow> Row = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>();
657 Если (ensure(Row))
659   Объявляет — const FContainerNode* ContainerNode = FSlateIMManager::Get().GetCurrentContainerNode();
660   Вызывает check(ContainerNode)
663   Если (Row->GetColumnCount() == Row->CountCellWidgetsUpToIndex(ContainerNode->LastUsedChildIndex))
665     Вызывает EndTableRow()
666     Вызывает BeginTableRow()
667     Записывает в Row значение FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>()
668     Вызывает ensure(Row)
671   Если (bOutRowSelected)
673     Если (TSharedPtr<SImTableView> OwningTable = Row->GetOwningTable())
675       Записывает в *bOutRowSelected значение OwningTable->IsItemSelected(Row.ToSharedRef())
680   Если (!FSlateIMManager::Get().NextHAlign.IsSet())
682     Записывает в FSlateIMManager::Get().NextHAlign значение HAlign_Fill
688   Вызывает SlateIM::BeginVerticalStack()
690   Возвращает Row->AreTableRowContentsRequired()
693 Возвращает false
```

<a id="sym-327039"></a>

## SlateIM::BeginTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 696 · function

```
bool SlateIM::BeginTableRowChildren(uint32 ParentRowId,bool bDefaultExpanded)
```

Возвращает результат BeginTableRowChildren с аргументами {.ParentRowId = ParentRowId, .bDefaultExpanded = bDefaultExpanded}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает BeginTableRowChildren({.ParentRowId = ParentRowId, .bDefaultExpanded = bDefaultExpanded})
```

<a id="sym-327040"></a>

## SlateIM::BeginTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 700 · function

```
bool SlateIM::BeginTableRowChildren(const FTableRowChildrenParams & Params)
```

AST · строки 700–757

```
703 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
705   Вызывает SlateIM::EndVerticalStack()
708 Объявляет — TSharedPtr<FSlateIMTableRow> ParentRow = FSlateIMManager::Get().GetCurrentContainer<FSlateIMTableRow>();
709 Если (!ensureMsgf(ParentRow, TEXT("Child Table Rows can only be added to table rows. Did you forget to call NextTableCell()?")))
711   Возвращает false
714 Вызывает ParentRow->SetRowId(Params.ParentRowId)
716 Вызывает SlateIM::BeginTableRow()
718 Если (Params.ParentRowId != 0)
720   Если (TSharedPtr<SImTableView> OwningTable = ParentRow->GetOwningTable())
723     Объявляет — bool bHasExpansionState = Params.bDefaultExpanded;
724     Объявляет — bool bExpanded = Params.bDefaultExpanded;
725     Объявляет — TSharedPtr<ISlateIMContainer> GrandParent = ParentRow->GetParent();
727     Если (GrandParent->IsA<FSlateIMTableBody>())
729       Объявляет — TSharedPtr<FSlateIMTableBody> GrandParentRow = StaticCastSharedPtr<FSlateIMTableBody>(GrandParent);
731       Если (GrandParentRow->HasSavedExpansionState(Params.ParentRowId))
733         Записывает в bHasExpansionState значение true
734         Записывает в bExpanded значение GrandParentRow->GetSavedExpansionState(Params.ParentRowId, Params.bDefaultExpanded)
737     Иначе
739       Объявляет — TSharedPtr<FSlateIMTableRow> GrandParentBody = StaticCastSharedPtr<FSlateIMTableRow>(GrandParent);
741       Если (GrandParentBody->HasSavedExpansionState(Params.ParentRowId))
743         Записывает в bHasExpansionState значение true
744         Записывает в bExpanded значение GrandParentBody->GetSavedExpansionState(Params.ParentRowId, Params.bDefaultExpanded)
748     Если (bHasExpansionState)
750       Вызывает OwningTable->SetItemExpansion(ParentRow.ToSharedRef(), bExpanded)
751       Возвращает bExpanded
756 Возвращает ParentRow->IsExpanded()
```

<a id="sym-327041"></a>

## SlateIM::EndTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Containers.cpp, строка 759 · function

```
void SlateIM::EndTableRowChildren()
```

AST · строки 759–767

```
762 Если (TSharedPtr<SImStackBox> Cell = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>())
764   Вызывает SlateIM::EndVerticalStack()
766 Вызывает EndTableRow()
```

<a id="sym-327042"></a>

## SlateIM::GetCurrentGraphWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 11 · function

```
TSharedPtr<SImGraph> SlateIM::GetCurrentGraphWidget()
```

AST · строки 11–22

```
13 Если (TSharedPtr<SWidget> ChildWidget = FSlateIMManager::Get().GetCurrentChildAsWidget())
15   Если (ChildWidget->GetWidgetClass().GetWidgetType() == SImGraph::StaticWidgetClass().GetWidgetType())
17     Возвращает StaticCastSharedPtr<SImGraph>(ChildWidget)
21 Возвращает nullptr
```

<a id="sym-327043"></a>

## SlateIM::BeginGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 24 · function

```
void SlateIM::BeginGraph()
```

AST · строки 24–36

```
26 Объявляет — FWidgetScope<SImGraph> Scope;
27 Объявляет — TSharedPtr<SImGraph> GraphWidget = Scope.GetWidget();
29 Если (!GraphWidget)
31   Записывает в GraphWidget значение SNew(SImGraph)
32   Вызывает Scope.UpdateWidget(GraphWidget)
35 Вызывает GraphWidget->BeginGraph()
```

<a id="sym-327044"></a>

## SlateIM::EndGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 38 · function

```
void SlateIM::EndGraph()
```

AST · строки 38–45

```
40 Объявляет — TSharedPtr<SImGraph> GraphWidget = GetCurrentGraphWidget();
41 Если (ensureMsgf(GraphWidget, TEXT("Calling SlateIM::EndGraph() but the last widget is not a graph widget")))
43   Вызывает GraphWidget->EndGraph()
```

<a id="sym-327045"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 47 · function

```
void SlateIM::GraphLine(const TArrayView<FVector2D> & Points,const FLinearColor & LineColor,float LineThickness,const FDoubleRange & XViewRange,const FDoubleRange & YViewRange)
```

Передаёт управление GraphLine с аргументами Points, {.XViewRange = XViewRange, .YViewRange = YViewRange, .LineColor = LineColor, .LineThickness = LineThickness}. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает GraphLine(Points, {.XViewRange = XViewRange, .YViewRange = YViewRange, .LineColor = LineColor, .LineThickness = LineThickness})
```

<a id="sym-327046"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 52 · function

```
void SlateIM::GraphLine(const TArrayView<FVector2D> & Points,const FGraphLinePointsParams & Params)
```

AST · строки 52–59

```
54 Объявляет — TSharedPtr<SImGraph> GraphWidget = GetCurrentGraphWidget();
55 Если (ensureMsgf(GraphWidget, TEXT("Calling SlateIM::GraphLine() but the last widget is not a graph widget")))
57   Вызывает GraphWidget->AddLineGraph(Points, Params)
```

<a id="sym-327047"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 61 · function

```
void SlateIM::GraphLine(const TArrayView<double> & Values,const FLinearColor & LineColor,float LineThickness,const FDoubleRange & ViewRange)
```

Передаёт управление GraphLine с аргументами Values, {.ViewRange = ViewRange, .LineColor = LineColor, .LineThickness = LineThickness}. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает GraphLine(Values, {.ViewRange = ViewRange, .LineColor = LineColor, .LineThickness = LineThickness})
```

<a id="sym-327048"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Graphing.cpp, строка 66 · function

```
void SlateIM::GraphLine(const TArrayView<double> & Values,const FGraphLineValuesParams & Params)
```

AST · строки 66–73

```
68 Объявляет — TSharedPtr<SImGraph> GraphWidget = GetCurrentGraphWidget();
69 Если (ensureMsgf(GraphWidget, TEXT("Calling SlateIM::GraphLine() but the last widget is not a graph widget")))
71   Вызывает GraphWidget->AddLineGraph(Values, Params)
```

<a id="sym-327049"></a>

## SlateIM::IsKeyPressed

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Inputs.cpp, строка 9 · function

```
bool SlateIM::IsKeyPressed(const FKey & InKey)
```

AST · строки 9–18

```
11 Если (TSharedPtr<ISlateIMRoot> Root = FSlateIMManager::Get().GetCurrentRoot().RootWidget)
13   Объявляет — const ESlateIMKeyState* KeyStatePtr = Root->GetInputState().KeyStateMap.Find(InKey);
14   Возвращает KeyStatePtr != nullptr && *KeyStatePtr == ESlateIMKeyState::Pressed
17 Возвращает false
```

<a id="sym-327050"></a>

## SlateIM::IsKeyHeld

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Inputs.cpp, строка 20 · function

```
bool SlateIM::IsKeyHeld(const FKey & InKey)
```

AST · строки 20–29

```
22 Если (TSharedPtr<ISlateIMRoot> Root = FSlateIMManager::Get().GetCurrentRoot().RootWidget)
24   Объявляет — const ESlateIMKeyState* KeyStatePtr = Root->GetInputState().KeyStateMap.Find(InKey);
25   Возвращает KeyStatePtr != nullptr && (*KeyStatePtr == ESlateIMKeyState::Pressed || *KeyStatePtr == ESlateIMKeyState::Held)
28 Возвращает false
```

<a id="sym-327051"></a>

## SlateIM::IsKeyReleased

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Inputs.cpp, строка 31 · function

```
bool SlateIM::IsKeyReleased(const FKey & InKey)
```

AST · строки 31–40

```
33 Если (TSharedPtr<ISlateIMRoot> Root = FSlateIMManager::Get().GetCurrentRoot().RootWidget)
35   Объявляет — const ESlateIMKeyState* KeyStatePtr = Root->GetInputState().KeyStateMap.Find(InKey);
36   Возвращает KeyStatePtr != nullptr && *KeyStatePtr == ESlateIMKeyState::Released
39 Возвращает false
```

<a id="sym-327052"></a>

## SlateIM::GetKeyAnalogValue

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Inputs.cpp, строка 42 · function

```
float SlateIM::GetKeyAnalogValue(const FKey & InKey)
```

AST · строки 42–51

```
44 Если (TSharedPtr<ISlateIMRoot> Root = FSlateIMManager::Get().GetCurrentRoot().RootWidget)
46   Объявляет — const float* AnalogValuePtr = Root->GetInputState().AnalogValueMap.Find(InKey);
47   Возвращает (AnalogValuePtr != nullptr) ? *AnalogValuePtr : 0.f
50 Возвращает 0.f
```

<a id="sym-327053"></a>

## SlateIM::BeginContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 18 · function

```
bool SlateIM::BeginContextMenuAnchor()
```

AST · строки 18–44

```
20 Объявляет — TSharedPtr<SImContextMenuAnchor> ContainerWidget;
22 Объявляет — bool bMenuOpened = false;
24 Объявляет — FWidgetScope<SImContextMenuAnchor> Scope;
25 Записывает в ContainerWidget значение Scope.GetWidget()
27 Если (!ContainerWidget)
29   Записывает в ContainerWidget значение SNew(SImContextMenuAnchor)
31   Вызывает Scope.UpdateWidget(ContainerWidget)
33 Иначе
35   Записывает в bMenuOpened значение ContainerWidget->IsMenuOpen()
40 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
41 Вызывает FSlateIMManager::Get().PushMenuRoot(ContainerWidget)
43 Возвращает bMenuOpened
```

<a id="sym-327054"></a>

## SlateIM::EndContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 46 · function

```
void SlateIM::EndContextMenuAnchor()
```

AST · строки 46–50

```
48 Вызывает FSlateIMManager::Get().PopMenuRoot()
49 Вызывает FSlateIMManager::Get().PopContainer<SImContextMenuAnchor>()
```

<a id="sym-327055"></a>

## SlateIM::AddMenuSeparator

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 52 · function

```
void SlateIM::AddMenuSeparator()
```

AST · строки 52–58

```
54 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
55 Вызывает checkf(Anchor, TEXT("Cannot add menu items without a current active menu anchor"))
57 Возвращает Anchor->AddMenuSeparator()
```

<a id="sym-327056"></a>

## SlateIM::BeginMenuBar

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 60 · function

```
void SlateIM::BeginMenuBar()
```

AST · строки 60–68

```
62 Вызывает SlateIM::Padding(0)
63 Вызывает BeginHorizontalStack()
66 Объявляет — TSharedPtr<SImStackBox> MenuBox = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>();
67 Вызывает MenuBox->SetTag(Menu::MenuBoxTag)
```

<a id="sym-327057"></a>

## SlateIM::EndMenuBar

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 70 · function

```
void SlateIM::EndMenuBar()
```

AST · строки 70–86

```
73 Если (TSharedPtr<SImContextMenuAnchor> MenuAnchor = FSlateIMManager::Get().GetCurrentContainer<SImContextMenuAnchor>())
75   Вызывает EndContextMenuAnchor()
78 Объявляет — TSharedPtr<SImStackBox> MenuBox = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>();
80 Если (!ensureAlwaysMsgf(MenuBox && MenuBox->GetTag() == Menu::MenuBoxTag, TEXT("Attempting to close a menu bar when not in a menu.")))
82   Завершает вызов без значения
85 Вызывает EndHorizontalStack()
```

<a id="sym-327058"></a>

## SlateIM::AddMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 88 · function

```
void SlateIM::AddMenuBarEntry(const FStringView & InMenuName)
```

AST · строки 88–118

```
91 Если (TSharedPtr<SImContextMenuAnchor> MenuAnchor = FSlateIMManager::Get().GetCurrentContainer<SImContextMenuAnchor>())
93   Вызывает EndContextMenuAnchor()
96 Объявляет — TSharedPtr<SImStackBox> MenuBox = FSlateIMManager::Get().GetCurrentContainer<SImStackBox>();
98 Если (!ensureAlwaysMsgf(MenuBox && MenuBox->GetTag() == Menu::MenuBoxTag, TEXT("Attempting to add a menu entry when not in a menu.")))
100   Завершает вызов без значения
103 Вызывает SlateIM::Padding(0)
104 Вызывает BeginContextMenuAnchor()
106 Вызывает SlateIM::Padding(0)
108 Если (Button(InMenuName, {.Style = &FSlateIMStyle::Get().GetWidgetStyle<FButtonStyle>("SlateIM.MenuButton")}))
110   Если (TSharedPtr<SImContextMenuAnchor> Menu = FSlateIMManager::Get().GetCurrentMenuRoot())
112     Объявляет — FVector2D Position = Menu->GetTickSpaceGeometry().GetAbsolutePosition();
113     Обновляет Position.Y операцией += с Menu->GetTickSpaceGeometry().GetAbsoluteSize().Y
115     Вызывает Menu->OpenMenu(Position)
```

<a id="sym-327059"></a>

## SlateIM::EndMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 120 · function

```
void SlateIM::EndMenuBarEntry()
```

AST · строки 120–130

```
122 Объявляет — TSharedPtr<SImContextMenuAnchor> MenuAnchor = FSlateIMManager::Get().GetCurrentContainer<SImContextMenuAnchor>();
124 Если (!ensureAlwaysMsgf(MenuAnchor, TEXT("Attempting to close a menu when not in a menu.")))
126   Завершает вызов без значения
129 Вызывает EndContextMenuAnchor()
```

<a id="sym-327060"></a>

## SlateIM::NextMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 132 · function

```
void SlateIM::NextMenuBarEntry(const FStringView & InMenuName)
```

Передаёт управление AddMenuBarEntry с аргументами InMenuName. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает AddMenuBarEntry(InMenuName)
```

<a id="sym-327061"></a>

## SlateIM::AddMenuSection

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 137 · function

```
void SlateIM::AddMenuSection(const FStringView & SectionText)
```

AST · строки 137–143

```
139 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
140 Вызывает checkf(Anchor, TEXT("Cannot add menu items without a current active menu anchor"))
142 Возвращает Anchor->AddMenuSection(SectionText)
```

<a id="sym-327062"></a>

## SlateIM::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 145 · function

```
bool SlateIM::AddMenuButton(const FStringView & RowText,const FStringView & ToolTipText)
```

Возвращает результат AddMenuButton с аргументами RowText, {.ToolTipText = ToolTipText}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает AddMenuButton(RowText, {.ToolTipText = ToolTipText})
```

<a id="sym-327063"></a>

## SlateIM::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 150 · function

```
bool SlateIM::AddMenuButton(const FStringView & RowText,const FMenuButtonParams & Params)
```

AST · строки 150–156

```
152 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
153 Вызывает checkf(Anchor, TEXT("Cannot add menu items without a current active menu anchor"))
155 Возвращает Anchor->AddMenuButton(RowText, Params.ToolTipText)
```

<a id="sym-327064"></a>

## SlateIM::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 158 · function

```
bool SlateIM::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

Возвращает результат AddMenuToggleButton с аргументами RowText, InOutCurrentState, {.ToolTipText = ToolTipText}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает AddMenuToggleButton(RowText, InOutCurrentState, {.ToolTipText = ToolTipText})
```

<a id="sym-327065"></a>

## SlateIM::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 163 · function

```
bool SlateIM::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FMenuButtonParams & Params)
```

AST · строки 163–169

```
165 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
166 Вызывает checkf(Anchor, TEXT("Cannot add menu items without a current active menu anchor"))
168 Возвращает Anchor->AddMenuToggleButton(RowText, InOutCurrentState, Params.ToolTipText)
```

<a id="sym-327066"></a>

## SlateIM::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 171 · function

```
bool SlateIM::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

Возвращает результат AddMenuCheckButton с аргументами RowText, InOutCurrentState, {.ToolTipText = ToolTipText}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает AddMenuCheckButton(RowText, InOutCurrentState, {.ToolTipText = ToolTipText})
```

<a id="sym-327067"></a>

## SlateIM::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 176 · function

```
bool SlateIM::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FMenuButtonParams & Params)
```

AST · строки 176–182

```
178 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
179 Вызывает checkf(Anchor, TEXT("Cannot add menu items without a current active menu anchor"))
181 Возвращает Anchor->AddMenuCheckButton(RowText, InOutCurrentState, Params.ToolTipText)
```

<a id="sym-327068"></a>

## SlateIM::BeginSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 184 · function

```
void SlateIM::BeginSubMenu(const FStringView & SubMenuText)
```

AST · строки 184–190

```
186 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
187 Вызывает checkf(Anchor, TEXT("Cannot begin a submenu without a current active menu anchor"))
189 Вызывает Anchor->BeginSubMenu(SubMenuText)
```

<a id="sym-327069"></a>

## SlateIM::EndSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Menu.cpp, строка 192 · function

```
void SlateIM::EndSubMenu()
```

AST · строки 192–198

```
194 Объявляет — TSharedPtr<SImContextMenuAnchor> Anchor = FSlateIMManager::Get().GetCurrentMenuRoot();
195 Вызывает checkf(Anchor, TEXT("Cannot end a submenu without a current active menu anchor"))
197 Вызывает Anchor->EndSubMenu()
```

<a id="sym-327070"></a>

## SlateIM::IsHovered

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Queries.cpp, строка 8 · function

```
bool SlateIM::IsHovered()
```

AST · строки 8–16

```
10 Если (TSharedPtr<SWidget> ChildWidget = FSlateIMManager::Get().GetCurrentChildAsWidget())
12   Возвращает ChildWidget->IsHovered()
15 Возвращает false
```

<a id="sym-327071"></a>

## SlateIM::IsFocused

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Queries.cpp, строка 18 · function

```
bool SlateIM::IsFocused(EFocusDepth Depth)
```

AST · строки 18–35

```
20 Если (TSharedPtr<SWidget> ChildWidget = FSlateIMManager::Get().GetCurrentChildAsWidget())
22   Выбор ветви — switch (Depth)
24     Ветка EFocusDepth::SelfOnly
25       Возвращает ChildWidget->HasAnyUserFocus().IsSet()
26     Ветка EFocusDepth::IncludingDescendants
27       Возвращает ChildWidget->HasAnyUserFocusOrFocusedDescendants()
28     Ветка default
29       Вызывает checkNoEntry()
30       Выходит из ближайшего цикла или switch — break;
34 Возвращает false
```

<a id="sym-327072"></a>

## SlateIM::BeginWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 19 · function

```
bool SlateIM::BeginWindowRoot(FName UniqueName,const FStringView & WindowTitle,FVector2f WindowSize,bool bShouldReopen)
```

Возвращает результат BeginWindowRoot с аргументами  UniqueName, { .WindowTitle = WindowTitle, .WindowSize = WindowSize, .bShouldReopen = bShouldReopen } . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–29

```
21 Возвращает BeginWindowRoot( UniqueName, { .WindowTitle = WindowTitle, .WindowSize = WindowSize, .bShouldReopen = bShouldReopen } )
```

<a id="sym-327073"></a>

## SlateIM::BeginWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 31 · function

```
bool SlateIM::BeginWindowRoot(FName UniqueName,const FWindowParams & Params)
```

AST · строки 31–83

```
33 Если (!FSlateIMManager::Get().CanUpdateSlateIM())
35   Возвращает false
38 Объявляет — bool bNeedsCreate = true;
40 Объявляет — FRootNode* RootNode = FSlateIMManager::Get().FindRoot<FSlateIMWindowRoot>(UniqueName);
41 Если (RootNode)
44   Записывает в bNeedsCreate значение !RootNode->RootWidget.IsValid() && Params.bShouldReopen
46   Записывает в RootNode->RootState значение RootNode->RootWidget->IsVisible()
49 Объявляет — TSharedPtr<FSlateIMWindowRoot> WindowRoot;
50 Если (bNeedsCreate)
53   Объявляет — TSharedRef<SWindow> NewWindowWidget = SNew(SWindow) .Title(FText::FromStringView(Params.WindowTitle)) .ClientSize(Params.WindowSize) .IsTopmostWindow(Params.bAlwaysOnTop);
59   Вызывает FSlateApplication::Get().AddWindow(NewWindowWidget)
61   Записывает в WindowRoot значение MakeShared<FSlateIMWindowRoot>(NewWindowWidget)
63   Если (RootNode)
65     Записывает в RootNode->RootWidget значение WindowRoot
66     Записывает в RootNode->RootState значение true
68   Иначе
70     Записывает в RootNode значение &FSlateIMManager::Get().AddRoot(UniqueName, WindowRoot)
73 Иначе
75   Записывает в WindowRoot значение StaticCastSharedPtr<FSlateIMWindowRoot>(RootNode->RootWidget)
78 Вызывает WindowRoot->UpdateWindow(Params.WindowTitle)
80 Вызывает FSlateIMManager::Get().BeginRoot(UniqueName)
82 Возвращает RootNode->RootState
```

<a id="sym-327074"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 86 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,UGameViewportClient * ViewportClient,const FViewportRootLayout & Layout)
```

Возвращает результат BeginViewportRoot с аргументами UniqueName, ViewportClient, {.Layout = Layout}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает BeginViewportRoot(UniqueName, ViewportClient, {.Layout = Layout})
```

<a id="sym-327075"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 91 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,UGameViewportClient * ViewportClient,const FViewportParams & Params)
```

AST · строки 91–126

```
93 Если (!FSlateIMManager::Get().CanUpdateSlateIM())
95   Возвращает false
98 Объявляет — bool bNeedsCreate = true;
100 Объявляет — FRootNode* RootNode = FSlateIMManager::Get().FindRoot<FSlateIMViewportRoot>(UniqueName);
101 Если (RootNode)
103   Объявляет — const bool bIsValidRoot = RootNode->RootWidget.IsValid() && StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)->GameViewport == ViewportClient;
104   Записывает в bNeedsCreate значение !bIsValidRoot
106   Записывает в RootNode->RootState значение bIsValidRoot
109 Объявляет — TSharedPtr<FSlateIMViewportRoot> ViewportRoot;
110 Если (bNeedsCreate)
112   Записывает в ViewportRoot значение MakeShared<FSlateIMViewportRoot>(ViewportClient)
114   Записывает в RootNode значение &FSlateIMManager::Get().AddRoot(UniqueName, ViewportRoot)
116 Иначе
118   Записывает в ViewportRoot значение StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)
121 Вызывает ViewportRoot->UpdateViewport(Params.Layout)
123 Вызывает FSlateIMManager::Get().BeginRoot(UniqueName)
125 Возвращает RootNode->RootState
```

<a id="sym-327076"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 128 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,ULocalPlayer * LocalPlayer,const FViewportRootLayout & Layout)
```

Возвращает результат BeginViewportRoot с аргументами UniqueName, LocalPlayer, {.Layout = Layout}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает BeginViewportRoot(UniqueName, LocalPlayer, {.Layout = Layout})
```

<a id="sym-327077"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 133 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,ULocalPlayer * LocalPlayer,const FViewportParams & Params)
```

AST · строки 133–168

```
135 Если (!FSlateIMManager::Get().CanUpdateSlateIM())
137   Возвращает false
140 Объявляет — bool bNeedsCreate = true;
142 Объявляет — FRootNode* RootNode = FSlateIMManager::Get().FindRoot<FSlateIMViewportRoot>(UniqueName);
143 Если (RootNode)
145   Объявляет — const bool bIsValidRoot = RootNode->RootWidget.IsValid() && StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)->LocalPlayer == LocalPlayer;
146   Записывает в bNeedsCreate значение !bIsValidRoot
148   Записывает в RootNode->RootState значение bIsValidRoot
151 Объявляет — TSharedPtr<FSlateIMViewportRoot> ViewportRoot;
152 Если (bNeedsCreate)
154   Записывает в ViewportRoot значение MakeShared<FSlateIMViewportRoot>(LocalPlayer)
156   Записывает в RootNode значение &FSlateIMManager::Get().AddRoot(UniqueName, ViewportRoot)
158 Иначе
160   Записывает в ViewportRoot значение StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)
163 Вызывает ViewportRoot->UpdateViewport(Params.Layout)
165 Вызывает FSlateIMManager::Get().BeginRoot(UniqueName)
167 Возвращает RootNode->RootState
```

<a id="sym-327078"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 171 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,TSharedPtr<IAssetViewport> AssetViewport,const FViewportRootLayout & Layout)
```

Возвращает результат BeginViewportRoot с аргументами UniqueName, AssetViewport, {.Layout = Layout}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает BeginViewportRoot(UniqueName, AssetViewport, {.Layout = Layout})
```

<a id="sym-327079"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 176 · function

```
bool SlateIM::BeginViewportRoot(FName UniqueName,TSharedPtr<IAssetViewport> AssetViewport,const FViewportParams & Params)
```

AST · строки 176–211

```
178 Если (!FSlateIMManager::Get().CanUpdateSlateIM())
180   Возвращает false
183 Объявляет — bool bNeedsCreate = true;
185 Объявляет — FRootNode* RootNode = FSlateIMManager::Get().FindRoot<FSlateIMViewportRoot>(UniqueName);
186 Если (RootNode)
188   Объявляет — const bool bIsValidRoot = RootNode->RootWidget.IsValid() && StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)->AssetViewport == AssetViewport;
189   Записывает в bNeedsCreate значение !bIsValidRoot
191   Записывает в RootNode->RootState значение bIsValidRoot
194 Объявляет — TSharedPtr<FSlateIMViewportRoot> ViewportRoot;
195 Если (bNeedsCreate)
197   Записывает в ViewportRoot значение MakeShared<FSlateIMViewportRoot>(AssetViewport)
199   Записывает в RootNode значение &FSlateIMManager::Get().AddRoot(UniqueName, ViewportRoot)
201 Иначе
203   Записывает в ViewportRoot значение StaticCastSharedPtr<FSlateIMViewportRoot>(RootNode->RootWidget)
206 Вызывает ViewportRoot->UpdateViewport(Params.Layout)
208 Вызывает FSlateIMManager::Get().BeginRoot(UniqueName)
210 Возвращает RootNode->RootState
```

<a id="sym-327080"></a>

## SlateIM::BeginExposedRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 216 · function

```
bool SlateIM::BeginExposedRoot(FName UniqueName,TSharedPtr<SWidget> & OutSlateIMWidget)
```

AST · строки 216–246

```
218 Если (!FSlateIMManager::Get().CanUpdateSlateIM())
220   Возвращает false
223 Объявляет — bool bNeedsCreate = true;
225 Объявляет — FRootNode* ExistingRoot = FSlateIMManager::Get().FindRoot<FSlateIMExposedRoot>(UniqueName);
226 Если (ExistingRoot)
228   Записывает в ExistingRoot->RootState значение ExistingRoot->RootWidget.IsValid()
229   Записывает в bNeedsCreate значение !ExistingRoot->RootWidget.IsValid()
232 Если (bNeedsCreate)
234   Объявляет — TSharedRef<FSlateIMExposedRoot> NewRoot = MakeShared<FSlateIMExposedRoot>();
235   Записывает в ExistingRoot значение &FSlateIMManager::Get().AddRoot(UniqueName, NewRoot)
236   Записывает в OutSlateIMWidget значение NewRoot->GetExposedWidget()
238 Иначе
238   Если (TSharedPtr<FSlateIMExposedRoot> ExposedRoot = StaticCastSharedPtr<FSlateIMExposedRoot>(ExistingRoot->RootWidget))
240     Записывает в OutSlateIMWidget значение ExposedRoot->GetExposedWidget()
243 Вызывает FSlateIMManager::Get().BeginRoot(UniqueName)
245 Возвращает ExistingRoot->RootState
```

<a id="sym-327081"></a>

## SlateIM::EndRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Roots.cpp, строка 248 · function

```
void SlateIM::EndRoot()
```

AST · строки 248–251

```
250 Вызывает FSlateIMManager::Get().EndRoot()
```

<a id="sym-327082"></a>

## SlateIM::Padding

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 9 · function

```
void SlateIM::Padding(const FMargin NextPadding)
```

AST · строки 9–12

```
11 Записывает в FSlateIMManager::Get().NextPadding значение NextPadding
```

<a id="sym-327083"></a>

## SlateIM::HAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 14 · function

```
void SlateIM::HAlign(EHorizontalAlignment NextAlignment)
```

AST · строки 14–17

```
16 Записывает в FSlateIMManager::Get().NextHAlign значение NextAlignment
```

<a id="sym-327084"></a>

## SlateIM::VAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 19 · function

```
void SlateIM::VAlign(EVerticalAlignment NextAlignment)
```

AST · строки 19–22

```
21 Записывает в FSlateIMManager::Get().NextVAlign значение NextAlignment
```

<a id="sym-327085"></a>

## SlateIM::AutoSize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 24 · function

```
void SlateIM::AutoSize()
```

AST · строки 24–27

```
26 Записывает в FSlateIMManager::Get().NextAutoSize значение true
```

<a id="sym-327086"></a>

## SlateIM::Fill

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 29 · function

```
void SlateIM::Fill()
```

AST · строки 29–32

```
31 Записывает в FSlateIMManager::Get().NextAutoSize значение false
```

<a id="sym-327087"></a>

## SlateIM::MinWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 34 · function

```
void SlateIM::MinWidth(float InMinWidth)
```

AST · строки 34–37

```
36 Записывает в FSlateIMManager::Get().NextMinWidth значение InMinWidth
```

<a id="sym-327088"></a>

## SlateIM::MinHeight

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 39 · function

```
void SlateIM::MinHeight(float InMinHeight)
```

AST · строки 39–42

```
41 Записывает в FSlateIMManager::Get().NextMinHeight значение InMinHeight
```

<a id="sym-327089"></a>

## SlateIM::MaxWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 44 · function

```
void SlateIM::MaxWidth(float InMaxWidth)
```

AST · строки 44–47

```
46 Записывает в FSlateIMManager::Get().NextMaxWidth значение InMaxWidth
```

<a id="sym-327090"></a>

## SlateIM::MaxHeight

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 49 · function

```
void SlateIM::MaxHeight(float InMaxHeight)
```

AST · строки 49–52

```
51 Записывает в FSlateIMManager::Get().NextMaxHeight значение InMaxHeight
```

<a id="sym-327091"></a>

## SlateIM::Maximize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Slots.cpp, строка 54 · function

```
void SlateIM::Maximize()
```

AST · строки 54–59

```
56 Вызывает HAlign(HAlign_Fill)
57 Вызывает VAlign(VAlign_Fill)
58 Вызывает Fill()
```

<a id="sym-327092"></a>

## SlateIM::BeginTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 13 · function

```
void SlateIM::BeginTabGroup(const FName & TabGroupId)
```

AST · строки 13–33

```
15 Объявляет — TSharedPtr<SImTabGroup> ContainerWidget;
19 Объявляет — FWidgetScope<SImTabGroup> Scope;
20 Записывает в ContainerWidget значение Scope.GetWidget()
22 Если (!ContainerWidget || ContainerWidget->GetTabGroupId() != TabGroupId)
24   Записывает в ContainerWidget значение SNew(SImTabGroup) .TabGroupId(TabGroupId)
26   Вызывает Scope.UpdateWidget(ContainerWidget)
29 Вызывает ContainerWidget->BeginTabGroupUpdates()
32 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
```

<a id="sym-327093"></a>

## SlateIM::EndTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 35 · function

```
void SlateIM::EndTabGroup()
```

AST · строки 35–42

```
37 Если (TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>())
39   Вызывает TabGroup->FinalizeTabGroup()
41 Вызывает FSlateIMManager::Get().PopContainer<SImTabGroup>()
```

<a id="sym-327094"></a>

## SlateIM::BeginTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 44 · function

```
void SlateIM::BeginTabStack()
```

AST · строки 44–51

```
46 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
47 Если (ensureMsgf(TabGroup, TEXT("Cannot begin a Tab Stack - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
49   Вызывает TabGroup->BeginTabStack()
```

<a id="sym-327095"></a>

## SlateIM::EndTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 53 · function

```
void SlateIM::EndTabStack()
```

AST · строки 53–60

```
55 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
56 Если (ensureMsgf(TabGroup, TEXT("Cannot end a Tab Stack - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
58   Вызывает TabGroup->EndTabLayoutNode()
```

<a id="sym-327096"></a>

## SlateIM::BeginTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 62 · function

```
void SlateIM::BeginTabSplitter(EOrientation Orientation)
```

AST · строки 62–69

```
64 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
65 Если (ensureMsgf(TabGroup, TEXT("Cannot begin a Tab Splitter - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
67   Вызывает TabGroup->BeginTabSplitter(Orientation)
```

<a id="sym-327097"></a>

## SlateIM::EndTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 71 · function

```
void SlateIM::EndTabSplitter()
```

AST · строки 71–78

```
73 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
74 Если (ensureMsgf(TabGroup, TEXT("Cannot end a Tab Splitter - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
76   Вызывает TabGroup->EndTabLayoutNode()
```

<a id="sym-327098"></a>

## SlateIM::TabSplitterSizeCoefficient

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 80 · function

```
void SlateIM::TabSplitterSizeCoefficient(float SizeCoefficient)
```

AST · строки 80–87

```
82 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
83 Если (ensureMsgf(TabGroup, TEXT("Cannot set the Tab Splitter Size Coefficient - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
85   Вызывает TabGroup->SetSizeCoefficient(SizeCoefficient)
```

<a id="sym-327099"></a>

## SlateIM::BeginTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 89 · function

```
bool SlateIM::BeginTab(const FName & TabId,const FSlateIcon & TabIcon,const FText & TabTitle)
```

Возвращает результат BeginTab с аргументами TabId, {.TabIcon = TabIcon, .TabTitle = TabTitle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает BeginTab(TabId, {.TabIcon = TabIcon, .TabTitle = TabTitle})
```

<a id="sym-327100"></a>

## SlateIM::BeginTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 94 · function

```
bool SlateIM::BeginTab(const FName & TabId,const FTabParams & Params)
```

AST · строки 94–132

```
96 Объявляет — TSharedPtr<SImTabGroup> TabGroup = FSlateIMManager::Get().GetCurrentContainer<SImTabGroup>();
97 Если (!ensureMsgf(TabGroup, TEXT("Cannot begin a Tab - the current container is not a Tab Group. Are your Begin and End function calls mismatched?")))
99   Возвращает false
102 Объявляет — TSharedPtr<SImTab> ContainerWidget;
106 Объявляет — FWidgetScope<SImTab> Scope;
107 Записывает в ContainerWidget значение Scope.GetWidget()
109 Если (!ContainerWidget || ContainerWidget->TabId != TabId)
111   Записывает в ContainerWidget значение SNew(SImTab) .CanEverClose(false)
113   Записывает в ContainerWidget->TabId значение TabId
114   Вызывает ContainerWidget->SetOnTabDrawerOpened(FSimpleDelegate::CreateSP(ContainerWidget.Get(), &SImTab::OnDrawerOpened))
115   Вызывает ContainerWidget->SetOnTabDrawerClosed(FSimpleDelegate::CreateSP(ContainerWidget.Get(), &SImTab::OnDrawerClosed))
116   Вызывает Scope.UpdateWidget(ContainerWidget)
119   Записывает в ContainerWidget->TabIcon значение Params.TabIcon
120   Записывает в ContainerWidget->TabTitle значение Params.TabTitle
123 Если (!FSlateIMManager::Get().GetMutableCurrentRoot().Tabs.Contains(TabId))
125   Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().Tabs.Add(TabId, ContainerWidget)
129 Вызывает FSlateIMManager::Get().PushContainer(FContainerNode(ContainerWidget))
131 Возвращает TabGroup->IsTabForegrounded(TabId)
```

<a id="sym-327101"></a>

## SlateIM::EndTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 134 · function

```
void SlateIM::EndTab()
```

AST · строки 134–137

```
136 Вызывает FSlateIMManager::Get().PopContainer<SImTab>()
```

<a id="sym-327102"></a>

## SlateIM::ActivateTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Tabs.cpp, строка 139 · function

```
void SlateIM::ActivateTab(const FName & TabId)
```

AST · строки 139–145

```
141 Если (ensureMsgf(FSlateIMManager::Get().HasCurrentRoot(), TEXT("ActivateTab called without a current root. Have you started a root?!")))
143   Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().TabsToActivate.Add(TabId)
```

<a id="sym-327103"></a>

## SlateIM::CanUpdateSlateIM

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 10 · function

```
bool SlateIM::CanUpdateSlateIM()
```

AST · строки 10–13

```
12 Возвращает FSlateIMManager::Get().CanUpdateSlateIM()
```

<a id="sym-327104"></a>

## SlateIM::BeginDisabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 15 · function

```
void SlateIM::BeginDisabledState()
```

AST · строки 15–18

```
17 Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().SetDisabledState()
```

<a id="sym-327105"></a>

## SlateIM::EndDisabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 20 · function

```
void SlateIM::EndDisabledState()
```

AST · строки 20–23

```
22 Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().SetEnabledState()
```

<a id="sym-327106"></a>

## SlateIM::SetToolTip

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 25 · function

```
void SlateIM::SetToolTip(const FStringView & NextToolTip)
```

AST · строки 25–28

```
27 Вызывает FSlateIMManager::Get().GetMutableCurrentRoot().SetNextToolTip(NextToolTip)
```

<a id="sym-327107"></a>

## SlateIM::ModalDialog

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 30 · function

```
EAppReturnType::Type SlateIM::ModalDialog(EAppMsgType::Type MessageType,const FStringView & DialogText,EAppMsgCategory Category,const FStringView & DialogTitle)
```

Возвращает результат ModalDialog с аргументами MessageType, DialogText, {.Category = Category, .Title = DialogTitle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ModalDialog(MessageType, DialogText, {.Category = Category, .Title = DialogTitle})
```

<a id="sym-327108"></a>

## SlateIM::ModalDialog

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Util.cpp, строка 35 · function

```
EAppReturnType::Type SlateIM::ModalDialog(EAppMsgType::Type MessageType,const FStringView & DialogText,const FModalDialogParams & Params)
```

AST с фрагментами · строки 35–44

```
37 Вызывает FSlateIMManager::Get().OnSlateIMModalOpened()
39 Операция — ON_SCOPE_EXIT { FSlateIMManager::Get().OnSlateIMModalClosed(); }
43 Возвращает FMessageDialog::Open(Params.Category, MessageType, FText::FromStringView(DialogText), FText::FromStringView(Params.Title))
```

<a id="sym-327109"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 32 · function

```
void SlateIM::Text(const FStringView & InText,const FTextBlockStyle * TextStyle)
```

AST · строки 32–35

```
34 Вызывает Text(InText, FSlateColor::UseForeground(), TextStyle)
```

<a id="sym-327110"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 37 · function

```
void SlateIM::Text(const FStringView & InText,FSlateColor Color,const FTextBlockStyle * TextStyle)
```

Передаёт управление Text с аргументами InText, {.Color = Color, .Style = TextStyle}. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Text(InText, {.Color = Color, .Style = TextStyle})
```

<a id="sym-327111"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 42 · function

```
void SlateIM::Text(const FStringView & InText,const FTextParams & Params)
```

AST · строки 42–70

```
44 Объявляет — FWidgetScope<STextBlock> Scope;
45 Объявляет — TSharedPtr<STextBlock> TextBlock = Scope.GetOrCreate([&InText, Params] () { TSharedPtr<STextBlock> TextBlock = SNew(STextBlock) .AutoWrapText(true) .Text(FText::FromStringView(InText)) .ColorAndOpacity(Params.Color); if (Params.Style) { TextBlock->SetTextStyle(Params.Style); } return TextBlock; });
60 Вызывает Scope.HashData(Params.Color)
61 Вызывает Scope.HashData(Params.Style)
62 Вызывает Scope.HashStringView(InText)
64 Если (Scope.IsDataHashDirty())
66   Вызывает TextBlock->SetText(FText::FromStringView(InText))
67   Вызывает TextBlock->SetTextStyle(Params.Style)
68   Вызывает TextBlock->SetColorAndOpacity(Params.Color)
```

<a id="sym-327112"></a>

## SlateIM::Text::__anona1bfb4a40102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 46 · function

```
SlateIM::Text::__anona1bfb4a40102()
```

Лямбда AST · строки 46–58

```
45 Захват лямбды — [&InText, Params]
47 Объявляет — TSharedPtr<STextBlock> TextBlock = SNew(STextBlock) .AutoWrapText(true) .Text(FText::FromStringView(InText)) .ColorAndOpacity(Params.Color);
53 Если (Params.Style)
55   Вызывает TextBlock->SetTextStyle(Params.Style)
57 Возвращает TextBlock
```

<a id="sym-327113"></a>

## SlateIM::EditableText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 72 · function

```
bool SlateIM::EditableText(FString & InOutText,const FStringView & HintText,const FEditableTextBoxStyle * TextStyle)
```

Возвращает результат EditableText с аргументами InOutText, {.HintText = HintText, .Style = TextStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает EditableText(InOutText, {.HintText = HintText, .Style = TextStyle})
```

<a id="sym-327114"></a>

## SlateIM::EditableText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 77 · function

```
bool SlateIM::EditableText(FString & InOutText,const FEditableTextParams & Params)
```

AST · строки 77–139

```
79 Объявляет — FWidgetScope<SEditableTextBox> Scope;
80 Объявляет — TSharedPtr<SEditableTextBox> EditableText = Scope.GetWidget();
81 Объявляет — const float MinWidth = FSlateIMManager::Get().NextMinWidth.Get(Defaults::InputWidgetWidth);
83 Объявляет — bool bWasActivated = false;
85 Вызывает Scope.HashData(Params.Style)
86 Вызывает Scope.HashStringView(InOutText)
87 Вызывает Scope.HashStringView(Params.HintText)
89 Если (!EditableText)
91   Объявляет — TWeakPtr<FSlateIMWidgetActivationMetadata> ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr();
93   Записывает в EditableText значение SNew(SEditableTextBox) .MinDesiredWidth(MinWidth) .Text(FText::FromStringView(InOutText)) .HintText(FText::FromStringView(Params.HintText)) .OnTextChanged_Lambda([ActivationData](const FText& NewText) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); }) .OnTextCommitted_Lambda([ActivationData](const FText& NewText, ETextCommit::Type) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
107   Если (Params.Style)
109     Вызывает EditableText->SetStyle(Params.Style)
112   Вызывает Scope.UpdateWidget(EditableText)
114 Иначе
116   Записывает в bWasActivated значение Scope.IsActivatedThisFrame()
118   Объявляет — const bool bIsHashDirty = Scope.IsDataHashDirty();
120   Если (bIsHashDirty)
122     Вызывает EditableText->SetStyle(Params.Style)
123     Вызывает EditableText->SetHintText(FText::FromStringView(Params.HintText))
126   Если (bWasActivated)
128     Записывает в InOutText значение EditableText->GetText().ToString()
130   Иначе
130     Если (bIsHashDirty)
132       Вызывает EditableText->SetText(FText::FromStringView(InOutText))
135   Вызывает EditableText->SetMinimumDesiredWidth(MinWidth)
138 Возвращает bWasActivated
```

<a id="sym-327115"></a>

## SlateIM::EditableText::__anona1bfb4a40202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 99 · function

```
SlateIM::EditableText::__anona1bfb4a40202(const FText& NewText)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [ActivationData]
100 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327116"></a>

## SlateIM::EditableText::__anona1bfb4a40302

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 103 · function

```
SlateIM::EditableText::__anona1bfb4a40302(const FText& NewText, ETextCommit::Type)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [ActivationData]
104 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327117"></a>

## SlateIM::Image_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 141 · function

```
void SlateIM::Image_Internal(const FImageParams & Params,TFunctionRef<const FSlateBrush * (const TSharedRef<SImage> &)> GetBrush)
```

AST · строки 141–162

```
143 Объявляет — FWidgetScope<SImage> Scope(Defaults::Padding, HAlign_Left, VAlign_Top);
144 Объявляет — TSharedPtr<SImage> ImageWidget = Scope.GetWidget();
146 Если (!ImageWidget)
148   Записывает в ImageWidget значение SNew(SImage) .ColorAndOpacity(Params.ColorAndOpacity) .DesiredSizeOverride(Params.DesiredSize == FVector2D::ZeroVector ? TOptional<FVector2D>() : Params.DesiredSize)
153   Вызывает ImageWidget->SetImage(GetBrush(ImageWidget.ToSharedRef()))
154   Вызывает Scope.UpdateWidget(ImageWidget)
156 Иначе
158   Вызывает ImageWidget->SetImage(GetBrush(ImageWidget.ToSharedRef()))
159   Вызывает ImageWidget->SetColorAndOpacity(Params.ColorAndOpacity)
160   Вызывает ImageWidget->SetDesiredSizeOverride(Params.DesiredSize == FVector2D::ZeroVector ? TOptional<FVector2D>() : Params.DesiredSize)
```

<a id="sym-327118"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 164 · function

```
void SlateIM::Image(const FSlateBrush * ImageBrush,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

AST · строки 164–167

```
166 Вызывает Image_Internal({.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize}, [ImageBrush](const TSharedRef<SImage>&) { return ImageBrush; })
```

<a id="sym-327119"></a>

## SlateIM::Image::__anona1bfb4a40402

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 166 · function

```
SlateIM::Image::__anona1bfb4a40402(const TSharedRef<SImage>&)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [ImageBrush]
166 Возвращает ImageBrush
```

<a id="sym-327120"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 169 · function

```
void SlateIM::Image(const FSlateBrush * ImageBrush,const FImageParams & Params)
```

AST · строки 169–172

```
171 Вызывает Image_Internal(Params, [ImageBrush](const TSharedRef<SImage>&) { return ImageBrush; })
```

<a id="sym-327121"></a>

## SlateIM::Image::__anona1bfb4a40502

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 171 · function

```
SlateIM::Image::__anona1bfb4a40502(const TSharedRef<SImage>&)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [ImageBrush]
171 Возвращает ImageBrush
```

<a id="sym-327122"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 174 · function

```
void SlateIM::Image(const FName ImageStyleName,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

AST · строки 174–177

```
176 Вызывает Image(FAppStyle::Get().GetBrush(ImageStyleName), {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize})
```

<a id="sym-327123"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 179 · function

```
void SlateIM::Image(const FName ImageStyleName,const FImageParams & Params)
```

AST · строки 179–182

```
181 Вызывает Image(FAppStyle::Get().GetBrush(ImageStyleName), Params)
```

<a id="sym-327124"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 184 · function

```
void SlateIM::Image(const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

Передаёт управление Image с аргументами {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize}. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Image({.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize})
```

<a id="sym-327125"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 189 · function

```
void SlateIM::Image(const FImageParams & Params)
```

AST · строки 189–193

```
191 Объявляет — static FSlateBrush DefaultBrush;
192 Вызывает Image(&DefaultBrush, Params)
```

<a id="sym-327126"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 196 · function

```
void SlateIM::Image(UTexture2D * ImageTexture,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

Передаёт управление Image с аргументами ImageTexture, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize}. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Image(ImageTexture, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize})
```

<a id="sym-327127"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 201 · function

```
void SlateIM::Image(UTexture2D * ImageTexture,const FImageParams & Params)
```

AST · строки 201–230

```
203 Объявляет — auto MakeTextureBrush = [ImageTexture]() -> FSlateBrush { if (ImageTexture) { FSlateBrush Brush; Brush.SetResourceObject(ImageTexture); Brush.ImageSize = FVector2D(ImageTexture->GetSizeX(), ImageTexture->GetSizeY()); return Brush; } return FSlateNoResource(); };
215 Вызывает Image_Internal(Params, [&MakeTextureBrush, ImageTexture](const TSharedRef<SImage>& ImageWidget) { TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>(); if (!Resource) { Resource = MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeTextureBrush(), TStrongObjectPtr<UObject>(ImageTexture) }); ImageWidget->AddMetadata(Resource.ToSharedRef()); } else if (Resource->Data.PinnedResource.Get() != ImageTexture) { Resource->Data = FPinnedImageResource{ MakeTextureBrush(), TStrongObjectPtr<UObject>(ImageTexture) }; } return &Resource->Data.Brush; })
```

<a id="sym-327128"></a>

## SlateIM::Image::__anona1bfb4a40602

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 204 · function

```
FSlateBrush SlateIM::Image::__anona1bfb4a40602()
```

Лямбда AST · строки 204–213

```
203 Захват лямбды — [ImageTexture]
205 Если (ImageTexture)
207   Объявляет — FSlateBrush Brush;
208   Вызывает Brush.SetResourceObject(ImageTexture)
209   Записывает в Brush.ImageSize значение FVector2D(ImageTexture->GetSizeX(), ImageTexture->GetSizeY())
210   Возвращает Brush
212 Возвращает FSlateNoResource()
```

<a id="sym-327129"></a>

## SlateIM::Image::__anona1bfb4a40702

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 216 · function

```
SlateIM::Image::__anona1bfb4a40702(const TSharedRef<SImage>& ImageWidget)
```

Лямбда AST · строки 216–229

```
215 Захват лямбды — [&MakeTextureBrush, ImageTexture]
217 Объявляет — TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>();
218 Если (!Resource)
220   Записывает в Resource значение MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeTextureBrush(), TStrongObjectPtr<UObject>(ImageTexture) })
221   Вызывает ImageWidget->AddMetadata(Resource.ToSharedRef())
223 Иначе
223   Если (Resource->Data.PinnedResource.Get() != ImageTexture)
225     Записывает в Resource->Data значение FPinnedImageResource{ MakeTextureBrush(), TStrongObjectPtr<UObject>(ImageTexture) }
228 Возвращает &Resource->Data.Brush
```

<a id="sym-327130"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 232 · function

```
void SlateIM::Image(UTextureRenderTarget2D * ImageRenderTarget,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

Передаёт управление Image с аргументами ImageRenderTarget, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize}. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Image(ImageRenderTarget, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize})
```

<a id="sym-327131"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 237 · function

```
void SlateIM::Image(UTextureRenderTarget2D * ImageRenderTarget,const FImageParams & Params)
```

AST · строки 237–266

```
239 Объявляет — auto MakeRTBrush = [ImageRenderTarget]() -> FSlateBrush { if (ImageRenderTarget) { FSlateBrush Brush; Brush.SetResourceObject(ImageRenderTarget); Brush.ImageSize = FVector2D(ImageRenderTarget->SizeX, ImageRenderTarget->SizeY); return Brush; } return FSlateNoResource(); };
251 Вызывает Image_Internal(Params, [&MakeRTBrush, ImageRenderTarget](const TSharedRef<SImage>& ImageWidget) { TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>(); if (!Resource) { Resource = MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeRTBrush(), TStrongObjectPtr<UObject>(ImageRenderTarget) }); ImageWidget->AddMetadata(Resource.ToSharedRef()); } else if (Resource->Data.PinnedResource.Get() != ImageRenderTarget) { Resource->Data = FPinnedImageResource{ MakeRTBrush(), TStrongObjectPtr<UObject>(ImageRenderTarget) }; } return &Resource->Data.Brush; })
```

<a id="sym-327132"></a>

## SlateIM::Image::__anona1bfb4a40802

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 240 · function

```
FSlateBrush SlateIM::Image::__anona1bfb4a40802()
```

Лямбда AST · строки 240–249

```
239 Захват лямбды — [ImageRenderTarget]
241 Если (ImageRenderTarget)
243   Объявляет — FSlateBrush Brush;
244   Вызывает Brush.SetResourceObject(ImageRenderTarget)
245   Записывает в Brush.ImageSize значение FVector2D(ImageRenderTarget->SizeX, ImageRenderTarget->SizeY)
246   Возвращает Brush
248 Возвращает FSlateNoResource()
```

<a id="sym-327133"></a>

## SlateIM::Image::__anona1bfb4a40902

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 252 · function

```
SlateIM::Image::__anona1bfb4a40902(const TSharedRef<SImage>& ImageWidget)
```

Лямбда AST · строки 252–265

```
251 Захват лямбды — [&MakeRTBrush, ImageRenderTarget]
253 Объявляет — TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>();
254 Если (!Resource)
256   Записывает в Resource значение MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeRTBrush(), TStrongObjectPtr<UObject>(ImageRenderTarget) })
257   Вызывает ImageWidget->AddMetadata(Resource.ToSharedRef())
259 Иначе
259   Если (Resource->Data.PinnedResource.Get() != ImageRenderTarget)
261     Записывает в Resource->Data значение FPinnedImageResource{ MakeRTBrush(), TStrongObjectPtr<UObject>(ImageRenderTarget) }
264 Возвращает &Resource->Data.Brush
```

<a id="sym-327134"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 268 · function

```
void SlateIM::Image(UMaterialInterface * ImageMaterial,FVector2D BrushSize,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize)
```

Передаёт управление Image с аргументами ImageMaterial, BrushSize, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize}. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Image(ImageMaterial, BrushSize, {.ColorAndOpacity = ColorAndOpacity, .DesiredSize = DesiredSize})
```

<a id="sym-327135"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 273 · function

```
void SlateIM::Image(UMaterialInterface * ImageMaterial,FVector2D BrushSize,const FImageParams & Params)
```

AST · строки 273–299

```
275 Объявляет — auto MakeMaterialBrush = [ImageMaterial, BrushSize]() -> FSlateBrush { if (ImageMaterial) { return FSlateMaterialBrush(*ImageMaterial, BrushSize); } return FSlateNoResource(); };
284 Вызывает Image_Internal(Params, [&MakeMaterialBrush, ImageMaterial](const TSharedRef<SImage>& ImageWidget) { TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>(); if (!Resource) { Resource = MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeMaterialBrush(), TStrongObjectPtr<UObject>(ImageMaterial) }); ImageWidget->AddMetadata(Resource.ToSharedRef()); } else if (Resource->Data.PinnedResource.Get() != ImageMaterial) { Resource->Data = FPinnedImageResource{ MakeMaterialBrush(), TStrongObjectPtr<UObject>(ImageMaterial) }; } return &Resource->Data.Brush; })
```

<a id="sym-327136"></a>

## SlateIM::Image::__anona1bfb4a40a02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 276 · function

```
FSlateBrush SlateIM::Image::__anona1bfb4a40a02()
```

Лямбда AST · строки 276–282

```
275 Захват лямбды — [ImageMaterial, BrushSize]
277 Если (ImageMaterial)
279   Возвращает FSlateMaterialBrush(*ImageMaterial, BrushSize)
281 Возвращает FSlateNoResource()
```

<a id="sym-327137"></a>

## SlateIM::Image::__anona1bfb4a40b02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 285 · function

```
SlateIM::Image::__anona1bfb4a40b02(const TSharedRef<SImage>& ImageWidget)
```

Лямбда AST · строки 285–298

```
284 Захват лямбды — [&MakeMaterialBrush, ImageMaterial]
286 Объявляет — TSharedPtr<FUObjectImageResource> Resource = ImageWidget->GetMetaData<FUObjectImageResource>();
287 Если (!Resource)
289   Записывает в Resource значение MakeShared<FUObjectImageResource>(FPinnedImageResource{ MakeMaterialBrush(), TStrongObjectPtr<UObject>(ImageMaterial) })
290   Вызывает ImageWidget->AddMetadata(Resource.ToSharedRef())
292 Иначе
292   Если (Resource->Data.PinnedResource.Get() != ImageMaterial)
294     Записывает в Resource->Data значение FPinnedImageResource{ MakeMaterialBrush(), TStrongObjectPtr<UObject>(ImageMaterial) }
297 Возвращает &Resource->Data.Brush
```

<a id="sym-327138"></a>

## SlateIM::Button

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 302 · function

```
bool SlateIM::Button(const FStringView & InText,const FButtonStyle * InStyle)
```

Возвращает результат Button с аргументами InText, {.Style = InStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает Button(InText, {.Style = InStyle})
```

<a id="sym-327139"></a>

## SlateIM::Button

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 307 · function

```
bool SlateIM::Button(const FStringView & InText,const bool bEnabled,const FButtonStyle * InStyle)
```

Возвращает результат Button с аргументами InText, {.bEnabled = bEnabled, .Style = InStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Button(InText, {.bEnabled = bEnabled, .Style = InStyle})
```

<a id="sym-327140"></a>

## SlateIM::Button

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 312 · function

```
bool SlateIM::Button(const FStringView & InText,const FButtonParams & Params)
```

AST · строки 312–365

```
314 Если (!Params.bEnabled)
316   Вызывает BeginDisabledState()
319 Объявляет — FWidgetScope<SImButton> Scope;
320 Объявляет — TSharedPtr<SImButton> ButtonWidget = Scope.GetWidget();
322 Вызывает Scope.HashStringView(InText)
323 Вызывает Scope.HashData(Params.Style)
325 Объявляет — bool bWasClicked = false;
326 Если (!ButtonWidget)
328   Записывает в ButtonWidget значение SNew(SImButton) .OnClicked_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]() { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); return FReply::Handled(); })
336   Вызывает ButtonWidget->SetText(InText)
338   Если (Params.Style)
340     Вызывает ButtonWidget->SetButtonStyle(Params.Style)
343   Вызывает Scope.UpdateWidget(ButtonWidget)
345 Иначе
347   Записывает в bWasClicked значение Scope.IsActivatedThisFrame()
349   Если (Scope.IsDataHashDirty())
351     Вызывает ButtonWidget->SetText(InText)
352     Если (Params.Style)
354       Вызывает ButtonWidget->SetButtonStyle(Params.Style)
359 Если (!Params.bEnabled)
361   Вызывает EndDisabledState()
364 Возвращает bWasClicked
```

<a id="sym-327141"></a>

## SlateIM::Button::__anona1bfb4a40c02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 331 · function

```
SlateIM::Button::__anona1bfb4a40c02()
```

Лямбда AST · строки 331–334

```
330 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
332 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
333 Возвращает FReply::Handled()
```

<a id="sym-327142"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 368 · function

```
bool SlateIM::CheckBox(const FStringView & InLabel,bool & InOutCurrentState,const FCheckBoxStyle * CheckBoxStyle)
```

Возвращает результат CheckBox с аргументами InOutCurrentState, {.Label = InLabel, .CheckBoxStyle = CheckBoxStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает CheckBox(InOutCurrentState, {.Label = InLabel, .CheckBoxStyle = CheckBoxStyle})
```

<a id="sym-327143"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 373 · function

```
bool SlateIM::CheckBox(bool & InOutCurrentState,const FCheckBoxParams & Params)
```

AST · строки 373–384

```
375 Объявляет — ECheckBoxState CurrentEnumState = InOutCurrentState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
377 Объявляет — const bool bValueChanged = CheckBox(CurrentEnumState, Params);
378 Если (bValueChanged)
380   Записывает в InOutCurrentState значение CurrentEnumState == ECheckBoxState::Checked
383 Возвращает bValueChanged
```

<a id="sym-327144"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 386 · function

```
bool SlateIM::CheckBox(const FStringView & InLabel,ECheckBoxState & InOutCurrentState,const FCheckBoxStyle * CheckBoxStyle)
```

Возвращает результат CheckBox с аргументами InOutCurrentState, {.Label = InLabel, .CheckBoxStyle = CheckBoxStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает CheckBox(InOutCurrentState, {.Label = InLabel, .CheckBoxStyle = CheckBoxStyle})
```

<a id="sym-327145"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 391 · function

```
bool SlateIM::CheckBox(ECheckBoxState & InOutCurrentState,const FCheckBoxParams & Params)
```

AST · строки 391–443

```
393 Объявляет — FWidgetScope<SImCheckBox> Scope;
394 Объявляет — TSharedPtr<SImCheckBox> CheckboxWidget = Scope.GetWidget();
396 Объявляет — bool bValueChanged = false;
398 Вызывает Scope.HashStringView(Params.Label)
399 Вызывает Scope.HashData(Params.CheckBoxStyle)
401 Если (!CheckboxWidget)
403   Записывает в CheckboxWidget значение SNew(SImCheckBox) .IsChecked(InOutCurrentState) .OnCheckStateChanged_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](ECheckBoxState NewState) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
411   Вызывает CheckboxWidget->SetText(FText::FromStringView(Params.Label))
413   Если (Params.CheckBoxStyle)
415     Вызывает CheckboxWidget->SetStyle(Params.CheckBoxStyle)
418   Вызывает Scope.UpdateWidget(CheckboxWidget)
420 Иначе
422   Записывает в bValueChanged значение Scope.IsActivatedThisFrame()
423   Если (bValueChanged)
425     Записывает в InOutCurrentState значение CheckboxWidget->GetCheckedState()
427   Иначе
429     Вызывает CheckboxWidget->SetIsChecked(InOutCurrentState)
432   Если (Scope.IsDataHashDirty())
434     Вызывает CheckboxWidget->SetText(FText::FromStringView(Params.Label))
435     Если (Params.CheckBoxStyle)
437       Вызывает CheckboxWidget->SetStyle(Params.CheckBoxStyle)
442 Возвращает bValueChanged
```

<a id="sym-327146"></a>

## SlateIM::CheckBox::__anona1bfb4a40d02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 407 · function

```
SlateIM::CheckBox::__anona1bfb4a40d02(ECheckBoxState NewState)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
408 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327147"></a>

## SlateIM::SpinBox_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 446 · function

```
bool SlateIM::SpinBox_Internal(NumericType & InOutValue,const FSpinBoxParams<NumericType> & Params)
```

AST с фрагментами · строки 446–520

```
448 Объявляет — FWidgetScope<SSpinBox<NumericType>> Scope(Defaults::Padding, Defaults::HAlign, Defaults::VAlign, Defaults::bAutoSize, Defaults::InputWidgetWidth);
449 Объявляет — TSharedPtr<SSpinBox<NumericType>> SpinBoxWidget = Scope.GetWidget();
451 Вызывает Scope.HashData(Params.Style)
453 Операция — class FSpinBoxState : public ISlateMetaData { public: SLATE_METADATA_TYPE(FSpinBoxState, ISlateMetaData) bool bIsChanging = false; }
460 Объявляет — bool bValueChanged = false;
461 Если (!SpinBoxWidget)
463   Объявляет — TSharedRef<FSpinBoxState> SpinBoxState = MakeShared<FSpinBoxState>();
464   Объявляет — TWeakPtr<FSlateIMWidgetActivationMetadata> ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr();
465   Записывает в SpinBoxWidget значение SNew(SSpinBox<NumericType>) .MinValue(Params.Min) .MaxValue(Params.Max) .Value(InOutValue) .OnBeginSliderMovement_Lambda([SpinBoxState](){ SpinBoxState->bIsChanging = true; }) .OnEndSliderMovement_Lambda([SpinBoxState, ActivationData](NumericType NewVal) { SpinBoxState->bIsChanging = false; FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); }) .OnValueChanged_Lambda([ActivationData](NumericType NewVal) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); }) .OnValueCommitted_Lambda([ActivationData](NumericType NewVal, ETextCommit::Type CommitType) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
485   Вызывает SpinBoxWidget->AddMetadata(SpinBoxState)
486   Вызывает Scope.UpdateWidget(SpinBoxWidget)
488   Если (Params.Style)
490     Вызывает SpinBoxWidget->SetWidgetStyle(Params.Style)
493 Иначе
495   Вызывает SpinBoxWidget->SetMinValue(Params.Min)
496   Вызывает SpinBoxWidget->SetMaxValue(Params.Max)
498   Записывает в bValueChanged значение Scope.IsActivatedThisFrame()
499   Если (bValueChanged)
501     Записывает в InOutValue значение SpinBoxWidget->GetValue()
503   Иначе
503     Если (SpinBoxWidget->GetValue() != InOutValue)
505       Объявляет — TSharedPtr<FSpinBoxState> SpinBoxState = SpinBoxWidget->template GetMetaData<FSpinBoxState>();
506       Если (ensure(SpinBoxState) && !SpinBoxState->bIsChanging)
508         Вызывает SpinBoxWidget->SetValue(InOutValue)
512   Если (Params.Style && Scope.IsDataHashDirty())
514     Вызывает SpinBoxWidget->SetWidgetStyle(Params.Style)
515     Вызывает SpinBoxWidget->InvalidateStyle()
519 Возвращает bValueChanged
```

<a id="sym-327148"></a>

## SlateIM::SpinBox_Internal::FSpinBoxState::SLATE_METADATA_TYPE

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 456 · prototype

```
SlateIM::SpinBox_Internal::FSpinBoxState::SLATE_METADATA_TYPE(FSpinBoxState,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-327149"></a>

## SlateIM::SpinBox_Internal::__anona1bfb4a40e02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 470 · function

```
SlateIM::SpinBox_Internal::__anona1bfb4a40e02()
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [SpinBoxState]
470 Записывает в SpinBoxState->bIsChanging значение true
```

<a id="sym-327150"></a>

## SlateIM::SpinBox_Internal::__anona1bfb4a40f02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 472 · function

```
SlateIM::SpinBox_Internal::__anona1bfb4a40f02(NumericType NewVal)
```

Лямбда AST · строки 472–475

```
471 Захват лямбды — [SpinBoxState, ActivationData]
473 Записывает в SpinBoxState->bIsChanging значение false
474 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327151"></a>

## SlateIM::SpinBox_Internal::__anona1bfb4a41002

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 477 · function

```
SlateIM::SpinBox_Internal::__anona1bfb4a41002(NumericType NewVal)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [ActivationData]
478 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327152"></a>

## SlateIM::SpinBox_Internal::__anona1bfb4a41102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 481 · function

```
SlateIM::SpinBox_Internal::__anona1bfb4a41102(NumericType NewVal, ETextCommit::Type CommitType)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — [ActivationData]
482 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327153"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 523 · function

```
bool SlateIM::SpinBox(float & InOutValue,TOptional<float> Min,TOptional<float> Max,const FSpinBoxStyle * SpinBoxStyle)
```

AST · строки 523–526

```
525 Возвращает SpinBox_Internal<float>(InOutValue, {.Min = Min, .Max = Max, .Style = SpinBoxStyle})
```

<a id="sym-327154"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 528 · function

```
bool SlateIM::SpinBox(double & InOutValue,TOptional<double> Min,TOptional<double> Max,const FSpinBoxStyle * SpinBoxStyle)
```

AST · строки 528–531

```
530 Возвращает SpinBox_Internal<double>(InOutValue, {.Min = Min, .Max = Max, .Style = SpinBoxStyle})
```

<a id="sym-327155"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 533 · function

```
bool SlateIM::SpinBox(int32 & InOutValue,TOptional<int32> Min,TOptional<int32> Max,const FSpinBoxStyle * SpinBoxStyle)
```

AST · строки 533–536

```
535 Возвращает SpinBox_Internal<int32>(InOutValue, {.Min = Min, .Max = Max, .Style = SpinBoxStyle})
```

<a id="sym-327156"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 539 · function

```
bool SlateIM::SpinBox(float & InOutValue,const FSpinBoxParams<float> & Params)
```

AST · строки 539–542

```
541 Возвращает SpinBox_Internal<float>(InOutValue, Params)
```

<a id="sym-327157"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 545 · function

```
bool SlateIM::SpinBox(double & InOutValue,const FSpinBoxParams<double> & Params)
```

AST · строки 545–548

```
547 Возвращает SpinBox_Internal<double>(InOutValue, Params)
```

<a id="sym-327158"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 551 · function

```
bool SlateIM::SpinBox(int32 & InOutValue,const FSpinBoxParams<int32> & Params)
```

AST · строки 551–554

```
553 Возвращает SpinBox_Internal<int32>(InOutValue, Params)
```

<a id="sym-327159"></a>

## SlateIM::Slider

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 556 · function

```
bool SlateIM::Slider(float & InOutValue,float Min,float Max,float Step,const FSliderStyle * SliderStyle)
```

Возвращает результат Slider с аргументами InOutValue, {.Min = Min, .Max = Max, .Step = Step, .Style = SliderStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает Slider(InOutValue, {.Min = Min, .Max = Max, .Step = Step, .Style = SliderStyle})
```

<a id="sym-327160"></a>

## SlateIM::Slider

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 561 · function

```
bool SlateIM::Slider(float & InOutValue,const FSliderParams & Params)
```

AST · строки 561–611

```
563 Объявляет — FWidgetScope<SSlider> Scope(Defaults::Padding, Defaults::HAlign, Defaults::VAlign, Defaults::bAutoSize, Defaults::InputWidgetWidth);
564 Объявляет — TSharedPtr<SSlider> SliderWidget = Scope.GetWidget();
566 Вызывает Scope.HashData(Params.Style)
568 Объявляет — bool bValueChanged = false;
569 Если (!SliderWidget)
571   Записывает в SliderWidget значение SNew(SSlider) .MinValue(Params.Min) .MaxValue(Params.Max) .StepSize(Params.Step) .Value(InOutValue) .OnValueChanged_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](float NewVal) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
582   Если (Params.Style)
584     Вызывает SliderWidget->SetStyle(Params.Style)
587   Вызывает Scope.UpdateWidget(SliderWidget)
589 Иначе
591   Вызывает SliderWidget->SetMinAndMaxValues(Params.Min, Params.Max)
592   Вызывает SliderWidget->SetStepSize(Params.Step)
594   Записывает в bValueChanged значение Scope.IsActivatedThisFrame()
595   Если (bValueChanged)
597     Записывает в InOutValue значение SliderWidget->GetValue()
599   Иначе
601     Вызывает SliderWidget->SetValue(InOutValue)
604   Если (Scope.IsDataHashDirty() && Params.Style)
606     Вызывает SliderWidget->SetStyle(Params.Style)
610 Возвращает bValueChanged
```

<a id="sym-327161"></a>

## SlateIM::Slider::__anona1bfb4a41202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 578 · function

```
SlateIM::Slider::__anona1bfb4a41202(float NewVal)
```

Лямбда AST · строки 578–580

```
577 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
579 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327162"></a>

## SlateIM::ProgressBar

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 613 · function

```
void SlateIM::ProgressBar(TOptional<float> Percent,const FProgressBarStyle * ProgressBarStyle)
```

Передаёт управление ProgressBar с аргументами Percent, {.Style = ProgressBarStyle}. Сам вызов записан как отдельная инструкция.

AST · строки 613–616

```
615 Вызывает ProgressBar(Percent, {.Style = ProgressBarStyle})
```

<a id="sym-327163"></a>

## SlateIM::ProgressBar

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 618 · function

```
void SlateIM::ProgressBar(TOptional<float> Percent,const FProgressBarParams & Params)
```

AST · строки 618–647

```
620 Объявляет — FWidgetScope<SProgressBar> Scope(Defaults::Padding, Defaults::HAlign, Defaults::VAlign, Defaults::bAutoSize, Defaults::InputWidgetWidth);
621 Объявляет — TSharedPtr<SProgressBar> ProgressBarWidget = Scope.GetWidget();
623 Вызывает Scope.HashData(Params.Style)
625 Если (!ProgressBarWidget)
627   Записывает в ProgressBarWidget значение SNew(SProgressBar) .Percent(Percent)
631   Если (Params.Style)
633     Вызывает ProgressBarWidget->SetStyle(Params.Style)
636   Вызывает Scope.UpdateWidget(ProgressBarWidget)
638 Иначе
640   Вызывает ProgressBarWidget->SetPercent(Percent)
642   Если (Scope.IsDataHashDirty() && Params.Style)
644     Вызывает ProgressBarWidget->SetStyle(Params.Style)
```

<a id="sym-327164"></a>

## SlateIM::SearchableComboBox_Impl

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 649 · function

```
bool SlateIM::SearchableComboBox_Impl(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,const FComboBoxParams & Params)
```

AST · строки 649–737

```
651 Объявляет — FWidgetScope<SSearchableComboBox> Scope;
652 Объявляет — TSharedPtr<SSearchableComboBox> ComboWidget = Scope.GetWidget();
654 Операция — using FComboBoxData = FSlateIMDataStore<TArray<TSharedPtr<FString>>>;
656 Объявляет — auto BuildComboOptions = [&]() { TArray<TSharedPtr<FString>> Options; Options.Reserve(ComboItems.Num()); for (const FString& Item : ComboItems) { Options.Add(MakeShared<FString>(Item)); } return Options; };
668 Объявляет — bool bValueChanged = false;
669 Если (!ComboWidget)
672   Объявляет — TSharedRef<STextBlock> ComboText = SNew(STextBlock);
673   Объявляет — TSharedRef<FComboBoxData> WidgetIMData = MakeShared<FComboBoxData>(BuildComboOptions());
675   Вызывает SAssignNew(ComboWidget, SSearchableComboBox) .OptionsSource(&WidgetIMData->Data) .InitiallySelectedItem(WidgetIMData->Data.IsValidIndex(InOutSelectedItemIndex) ? WidgetIMData->Data[InOutSelectedItemIndex] : nullptr) .ComboBoxStyle(Params.Style ? Params.Style : &FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox")) .Content()[ComboText] .OnSelectionChanged_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); }) .OnGenerateWidget_Lambda([] (TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(*InItem)); })
690   Объявляет — const TAttribute<FText> ComboTextAttribute = TAttribute<FText>::CreateLambda( [WeakComboWidget = ComboWidget->AsWeak()]() { if (TSharedPtr<SSearchableComboBox> PinnedComboWidget = StaticCastSharedPtr<SSearchableComboBox>(WeakComboWidget.Pin())) { TSharedPtr<FString> SelectedText = PinnedComboWidget->GetSelectedItem(); if (SelectedText.IsValid()) { return FText::FromString(*SelectedText); } } return FText::FromString(TEXT("Select...")); } );
706   Вызывает ComboText->SetText(ComboTextAttribute)
708   Вызывает ComboWidget->AddMetadata(WidgetIMData)
710   Вызывает Scope.UpdateWidget(ComboWidget)
712 Иначе
714   Объявляет — TSharedPtr<FComboBoxData> ComboBoxData = ComboWidget->GetMetaData<FComboBoxData>();
715   Если (Params.bForceRefresh)
717     Записывает в ComboBoxData->Data значение BuildComboOptions()
718     Если (InOutSelectedItemIndex != INDEX_NONE && !ComboWidget->IsOpen() && ComboBoxData->Data.IsValidIndex(InOutSelectedItemIndex))
720       Вызывает ComboWidget->SetSelectedItem(ComboBoxData->Data[InOutSelectedItemIndex])
723   Иначе
725     Записывает в bValueChanged значение Scope.IsActivatedThisFrame()
726     Если (bValueChanged)
728       Объявляет — TSharedPtr<FString> SelectedItem = ComboWidget->GetSelectedItem();
729       Объявляет — const int32 NewSelectedIndex = SelectedItem.IsValid() ? ComboBoxData->Data.IndexOfByKey(SelectedItem) : INDEX_NONE;
730       Вызывает UE_LOGF(LogSlateIM, Verbose, "Combo Selection Changed %d -> %d", InOutSelectedItemIndex, NewSelectedIndex)
731       Записывает в InOutSelectedItemIndex значение NewSelectedIndex
736 Возвращает bValueChanged
```

<a id="sym-327165"></a>

## SlateIM::SearchableComboBox_Impl::__anona1bfb4a41302

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 657 · function

```
SlateIM::SearchableComboBox_Impl::__anona1bfb4a41302()
```

Лямбда AST · строки 657–666

```
656 Захват лямбды — [&]
658 Объявляет — TArray<TSharedPtr<FString>> Options;
659 Вызывает Options.Reserve(ComboItems.Num())
661 Перебор — for (const FString& Item : ComboItems)
663   Вызывает Options.Add(MakeShared<FString>(Item))
665 Возвращает Options
```

<a id="sym-327166"></a>

## SlateIM::SearchableComboBox_Impl::__anona1bfb4a41402

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 681 · function

```
SlateIM::SearchableComboBox_Impl::__anona1bfb4a41402(TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
682 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327167"></a>

## SlateIM::SearchableComboBox_Impl::__anona1bfb4a41502

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 685 · function

```
SlateIM::SearchableComboBox_Impl::__anona1bfb4a41502(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 685–688

```
684 Захват лямбды — []
686 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-327168"></a>

## SlateIM::SearchableComboBox_Impl::__anona1bfb4a41602

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 692 · function

```
SlateIM::SearchableComboBox_Impl::__anona1bfb4a41602()
```

Лямбда AST · строки 692–703

```
691 Захват лямбды — [WeakComboWidget = ComboWidget->AsWeak()]
693 Если (TSharedPtr<SSearchableComboBox> PinnedComboWidget = StaticCastSharedPtr<SSearchableComboBox>(WeakComboWidget.Pin()))
695   Объявляет — TSharedPtr<FString> SelectedText = PinnedComboWidget->GetSelectedItem();
696   Если (SelectedText.IsValid())
698     Возвращает FText::FromString(*SelectedText)
702 Возвращает FText::FromString(TEXT("Select..."))
```

<a id="sym-327169"></a>

## SlateIM::SearchableComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 739 · function

```
bool SlateIM::SearchableComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,bool bForceRefresh,const FComboBoxStyle * InComboStyle)
```

Возвращает результат SearchableComboBox_Impl с аргументами ComboItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InComboStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает SearchableComboBox_Impl(ComboItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InComboStyle})
```

<a id="sym-327170"></a>

## SlateIM::ComboBox_Impl

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 744 · function

```
bool SlateIM::ComboBox_Impl(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,const FComboBoxParams & Params)
```

AST · строки 744–826

```
746 Объявляет — FWidgetScope<STextComboBox> Scope;
747 Объявляет — TSharedPtr<STextComboBox> ComboWidget = Scope.GetWidget();
749 Вызывает Scope.HashData(Params.Style)
750 Вызывает Scope.HashData(InOutSelectedItemIndex)
752 Операция — using FComboBoxData = FSlateIMDataStore<TArray<TSharedPtr<FString>>>;
754 Объявляет — auto BuildComboOptions = [&]() { TArray<TSharedPtr<FString>> Options; Options.Reserve(ComboItems.Num()); for (const FString& Item : ComboItems) { Options.Add(MakeShared<FString>(Item)); } return Options; };
766 Объявляет — bool bValueChanged = false;
767 Если (!ComboWidget)
769   Объявляет — TSharedRef<FComboBoxData> WidgetIMData = MakeShared<FComboBoxData>(BuildComboOptions());
771   Записывает в ComboWidget значение SNew(STextComboBox) .OptionsSource(&WidgetIMData->Data) .InitiallySelectedItem(WidgetIMData->Data.IsValidIndex(InOutSelectedItemIndex) ? WidgetIMData->Data[InOutSelectedItemIndex] : nullptr) .OnSelectionChanged_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType) { FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); })
780   Если (Params.Style)
782     Вызывает ComboWidget->SetStyle(Params.Style)
785   Вызывает ComboWidget->AddMetadata(WidgetIMData)
787   Вызывает Scope.UpdateWidget(ComboWidget)
789 Иначе
791   Объявляет — TSharedPtr<FComboBoxData> ComboBoxData = ComboWidget->GetMetaData<FComboBoxData>();
792   Если (Params.bForceRefresh)
794     Записывает в ComboBoxData->Data значение BuildComboOptions()
795     Если (InOutSelectedItemIndex != INDEX_NONE && !ComboWidget->IsOpen() && ComboBoxData->Data.IsValidIndex(InOutSelectedItemIndex))
797       Вызывает ComboWidget->SetSelectedItem(ComboBoxData->Data[InOutSelectedItemIndex])
800   Иначе
802     Записывает в bValueChanged значение Scope.IsActivatedThisFrame()
803     Если (bValueChanged)
805       Объявляет — TSharedPtr<FString> SelectedItem = ComboWidget->GetSelectedItem();
806       Объявляет — const int32 NewSelectedIndex = SelectedItem.IsValid() ? ComboBoxData->Data.IndexOfByKey(SelectedItem) : INDEX_NONE;
807       Вызывает UE_LOGF(LogSlateIM, Verbose, "Combo Selection Changed %d -> %d", InOutSelectedItemIndex, NewSelectedIndex)
808       Записывает в InOutSelectedItemIndex значение NewSelectedIndex
812   Если (Scope.IsDataHashDirty())
814     Объявляет — TSharedPtr<FString> SelectedItem = ComboWidget->GetSelectedItem();
815     Объявляет — const int32 SelectedIndex = SelectedItem.IsValid() ? ComboBoxData->Data.IndexOfByKey(SelectedItem) : INDEX_NONE;
816     Если (SelectedIndex != InOutSelectedItemIndex && ComboBoxData->Data.IsValidIndex(InOutSelectedItemIndex))
818       Вызывает ComboWidget->SetSelectedItem(ComboBoxData->Data[InOutSelectedItemIndex])
821     Вызывает ComboWidget->SetStyle(Params.Style)
825 Возвращает bValueChanged
```

<a id="sym-327171"></a>

## SlateIM::ComboBox_Impl::__anona1bfb4a41702

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 755 · function

```
SlateIM::ComboBox_Impl::__anona1bfb4a41702()
```

Лямбда AST · строки 755–764

```
754 Захват лямбды — [&]
756 Объявляет — TArray<TSharedPtr<FString>> Options;
757 Вызывает Options.Reserve(ComboItems.Num())
759 Перебор — for (const FString& Item : ComboItems)
761   Вызывает Options.Add(MakeShared<FString>(Item))
763 Возвращает Options
```

<a id="sym-327172"></a>

## SlateIM::ComboBox_Impl::__anona1bfb4a41802

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 776 · function

```
SlateIM::ComboBox_Impl::__anona1bfb4a41802(TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
777 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327173"></a>

## SlateIM::ComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 828 · function

```
bool SlateIM::ComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,bool bForceRefresh,const FComboBoxStyle * InComboStyle)
```

Возвращает результат ComboBox_Impl с аргументами ComboItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InComboStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает ComboBox_Impl(ComboItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InComboStyle})
```

<a id="sym-327174"></a>

## SlateIM::ComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 833 · function

```
bool SlateIM::ComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,const FComboBoxParams & Params)
```

AST · строки 833–841

```
835 Если (Params.bSearchable)
837   Возвращает SearchableComboBox_Impl(ComboItems, InOutSelectedItemIndex, Params)
840 Возвращает ComboBox_Impl(ComboItems, InOutSelectedItemIndex, Params)
```

<a id="sym-327175"></a>

## SlateIM::SelectionList

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 843 · function

```
bool SlateIM::SelectionList(const TArray<FString> & ListItems,int32 & InOutSelectedItemIndex,bool bForceRefresh,const FTableViewStyle * InStyle)
```

Возвращает результат SelectionList с аргументами ListItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InStyle}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает SelectionList(ListItems, InOutSelectedItemIndex, {.bForceRefresh = bForceRefresh, .Style = InStyle})
```

<a id="sym-327176"></a>

## SlateIM::SelectionList

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 848 · function

```
bool SlateIM::SelectionList(const TArray<FString> & ListItems,int32 & InOutSelectedItemIndex,const FSelectionListParams & Params)
```

AST · строки 848–936

```
850 Вызывает SCOPED_NAMED_EVENT_TEXT("SlateIM::SelectionList", FColorList::Goldenrod)
851 Операция — using ListViewType = SListView<TSharedPtr<FString>>;
852 Операция — using FListViewData = FSlateIMDataStore<TArray<TSharedPtr<FString>>>;
854 Объявляет — FWidgetScope<ListViewType> Scope;
855 Объявляет — TSharedPtr<ListViewType> ListWidget = Scope.GetWidget();
857 Вызывает Scope.HashData(Params.Style)
859 Объявляет — auto BuildListItems = [&]() { TArray<TSharedPtr<FString>> ListItemsSource; ListItemsSource.Reserve(ListItems.Num()); for(const FString& Item : ListItems) { ListItemsSource.Add(MakeShared<FString>(Item)); } return ListItemsSource; };
870 Объявляет — bool bSelectionChanged = false;
871 Если (!ListWidget)
873   Объявляет — TSharedRef<FListViewData> ListViewData = MakeShared<FListViewData>(BuildListItems());
874   Записывает в ListWidget значение SNew(ListViewType) .SelectionMode(ESelectionMode::Single) .ListViewStyle(Params.Style) .ListItemsSource(&(ListViewData->Data)) .OnSelectionChanged_Lambda([ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()](TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType) { UE_LOGF(LogSlateIM, Verbose, "Selected %ls", NewVal.IsValid() ? **NewVal.Get() : TEXT("[NULL]")); FSlateIMManager::Get().ActivateWidget(ActivationData.Pin()); }) .OnGenerateRow_Lambda([](TSharedPtr<FString> ListItem, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(4.f) [ SNew(STextBlock).Text(FText::FromString(*ListItem)) ]; })
892   Вызывает ListWidget->AddMetadata<FListViewData>(ListViewData)
894   Если (ListViewData->Data.IsValidIndex(InOutSelectedItemIndex))
896     Вызывает ListWidget->SetItemSelection(ListViewData->Data[InOutSelectedItemIndex], true)
898   Вызывает Scope.UpdateWidget(ListWidget)
900 Иначе
902   Объявляет — TSharedPtr<FListViewData> ListViewData = ListWidget->GetMetaData<FListViewData>();
903   Если (Params.bForceRefresh)
905     Записывает в ListViewData->Data значение BuildListItems()
906     Вызывает ListWidget->RequestListRefresh()
908     Если (ListViewData->Data.IsValidIndex(InOutSelectedItemIndex))
910       Вызывает ListWidget->SetItemSelection(ListViewData->Data[InOutSelectedItemIndex], true)
912     Иначе
914       Вызывает ListWidget->ClearSelection()
917   Иначе
919     Записывает в bSelectionChanged значение Scope.IsActivatedThisFrame()
920     Если (bSelectionChanged)
922       Объявляет — TArray<TSharedPtr<FString>> SelectedItems = ListWidget->GetSelectedItems();
923       Объявляет — const int32 NewSelectedIndex = SelectedItems.Num() > 0 ? ListViewData->Data.IndexOfByKey(SelectedItems[0]) : INDEX_NONE;
924       Вызывает UE_LOGF(LogSlateIM, Verbose, "List Selection Changed %d -> %d", InOutSelectedItemIndex, NewSelectedIndex)
925       Записывает в InOutSelectedItemIndex значение NewSelectedIndex
929   Если (Scope.IsDataHashDirty())
931     Вызывает ListWidget->SetStyle(Params.Style)
935 Возвращает bSelectionChanged
```

<a id="sym-327177"></a>

## SlateIM::SelectionList::__anona1bfb4a41902

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 860 · function

```
SlateIM::SelectionList::__anona1bfb4a41902()
```

Лямбда AST · строки 860–868

```
859 Захват лямбды — [&]
861 Объявляет — TArray<TSharedPtr<FString>> ListItemsSource;
862 Вызывает ListItemsSource.Reserve(ListItems.Num())
863 Перебор — for(const FString& Item : ListItems)
865   Вызывает ListItemsSource.Add(MakeShared<FString>(Item))
867 Возвращает ListItemsSource
```

<a id="sym-327178"></a>

## SlateIM::SelectionList::__anona1bfb4a41a02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 879 · function

```
SlateIM::SelectionList::__anona1bfb4a41a02(TSharedPtr<FString> NewVal, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 879–882

```
878 Захват лямбды — [ActivationData = Scope.GetOrCreateActivationMetadata().ToWeakPtr()]
880 Вызывает UE_LOGF(LogSlateIM, Verbose, "Selected %ls", NewVal.IsValid() ? **NewVal.Get() : TEXT("[NULL]"))
881 Вызывает FSlateIMManager::Get().ActivateWidget(ActivationData.Pin())
```

<a id="sym-327179"></a>

## SlateIM::SelectionList::__anona1bfb4a41b02

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 884 · function

```
SlateIM::SelectionList::__anona1bfb4a41b02(TSharedPtr<FString> ListItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 884–890

```
883 Захват лямбды — []
885 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) .Padding(4.f) [ SNew(STextBlock).Text(FText::FromString(*ListItem)) ]
```

<a id="sym-327180"></a>

## SlateIM::Spacer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 938 · function

```
void SlateIM::Spacer(const FVector2D & Size)
```

AST · строки 938–953

```
940 Объявляет — FWidgetScope<SSpacer> Scope(Defaults::Padding, HAlign_Left, VAlign_Top);
941 Объявляет — TSharedPtr<SSpacer> SpacerWidget = Scope.GetWidget();
943 Если (!SpacerWidget)
945   Записывает в SpacerWidget значение SNew(SSpacer) .Size(Size)
947   Вызывает Scope.UpdateWidget(SpacerWidget)
949 Иначе
951   Вызывает SpacerWidget->SetSize(Size)
```

<a id="sym-327181"></a>

## SlateIM::Widget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Implementation/SlateIM_Widgets.cpp, строка 955 · function

```
void SlateIM::Widget(TSharedRef<SWidget> InWidget)
```

AST · строки 955–964

```
957 Объявляет — FWidgetScope<SWidget> Scope(InWidget, Defaults::Padding, HAlign_Left, VAlign_Top);
958 Объявляет — TSharedPtr<SWidget> Widget = Scope.GetWidget();
960 Если (!Widget)
962   Вызывает Scope.UpdateWidget(InWidget)
```

<a id="sym-327182"></a>

## ISlateIMChild::GetAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 17 · prototype

```
TSharedPtr<SWidget> ISlateIMChild::GetAsWidget()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327183"></a>

## FSlateIMChild::FSlateIMChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 22 · function

```
FSlateIMChild::FSlateIMChild(TYPE_OF_NULLPTR=nullptr)
```

AST · строки 22–23

```
22 Инициализирует — : TUnion(nullptr)
23 Пустое тело функции.
```

<a id="sym-327184"></a>

## FSlateIMChild::FSlateIMChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 24 · function

```
FSlateIMChild::FSlateIMChild(const TSharedRef<SWidget> & Widget)
```

AST · строки 24–25

```
24 Инициализирует — : TUnion(Widget)
25 Пустое тело функции.
```

<a id="sym-327185"></a>

## FSlateIMChild::FSlateIMChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 26 · function

```
FSlateIMChild::FSlateIMChild(const TSharedRef<ISlateIMChild> & Entry)
```

AST · строки 26–27

```
26 Инициализирует — : TUnion(Entry)
27 Пустое тело функции.
```

<a id="sym-327186"></a>

## FSlateIMChild::GetWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 29 · function

```
TSharedPtr<SWidget> FSlateIMChild::GetWidget() const
```

AST · строки 29–37

```
31 Если (HasSubtype<TSharedRef<SWidget>>())
33   Возвращает GetSubtype<TSharedRef<SWidget>>()
36 Возвращает nullptr
```

<a id="sym-327187"></a>

## FSlateIMChild::GetWidgetRef

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 39 · function

```
TSharedRef<SWidget> FSlateIMChild::GetWidgetRef() const
```

AST · строки 39–43

```
41 Объявляет — TSharedPtr<SWidget> Widget = GetWidget();
42 Возвращает Widget ? Widget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-327188"></a>

## FSlateIMChild::GetWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 46 · function

```
TSharedPtr<WidgetType> FSlateIMChild::GetWidget() const
```

AST · строки 46–55

```
48 Объявляет — TSharedPtr<SWidget> Widget = GetWidget();
50 Если (Widget && Widget->GetWidgetClass().GetWidgetType() == WidgetType::StaticWidgetClass().GetWidgetType())
52   Возвращает StaticCastSharedPtr<WidgetType>(Widget)
54 Возвращает nullptr
```

<a id="sym-327189"></a>

## FSlateIMChild::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 57 · function

```
TSharedPtr<ISlateIMChild> FSlateIMChild::GetChild() const
```

AST · строки 57–65

```
59 Если (HasSubtype<TSharedRef<ISlateIMChild>>())
61   Возвращает GetSubtype<TSharedRef<ISlateIMChild>>()
64 Возвращает nullptr
```

<a id="sym-327190"></a>

## FSlateIMChild::GetChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/ISlateIMChild.h, строка 68 · function

```
TSharedPtr<ChildType> FSlateIMChild::GetChild() const
```

AST · строки 68–77

```
70 Объявляет — TSharedPtr<ISlateIMChild> Child = GetChild();
71 Если (Child && Child->IsA<ChildType>())
73   Возвращает StaticCastSharedPtr<ChildType>(Child)
76 Возвращает nullptr
```

<a id="sym-327191"></a>

## SlateIM::Private::FExposedSlateStyle::FExposedSlateStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 34 · function

```
SlateIM::Private::FExposedSlateStyle::FExposedSlateStyle()
```

AST · строки 34–36

```
35 Инициализирует — : FSlateStyleSet(TEXT("ExposedSlateStyleSet"))
36 Пустое тело функции.
```

<a id="sym-327192"></a>

## SlateIM::Private::FExposedSlateStyle::GetBrushStyleKeys

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 39 · function

```
TArray<FName> SlateIM::Private::FExposedSlateStyle::GetBrushStyleKeys(const FString & SearchString) const
```

AST · строки 39–53

```
41 Объявляет — TArray<FName> Keys;
42 Вызывает BrushResources.GenerateKeyArray(Keys)
44 Если (SearchString.IsEmpty())
46   Возвращает Keys
49 Возвращает Keys.FilterByPredicate([&SearchString](const FName& Key) { return Key.ToString().ToLower().Contains(SearchString); })
```

<a id="sym-327193"></a>

## SlateIM::Private::FExposedSlateStyle::GetBrushStyleKeys::__anon3a2b4db30102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 50 · function

```
SlateIM::Private::FExposedSlateStyle::GetBrushStyleKeys::__anon3a2b4db30102(const FName& Key)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&SearchString]
51 Возвращает Key.ToString().ToLower().Contains(SearchString)
```

<a id="sym-327194"></a>

## SlateIM::Private::FExposedSlateStyle::GetWidgetStyles

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 56 · function

```
TMap<FName,const WidgetStyle * > SlateIM::Private::FExposedSlateStyle::GetWidgetStyles(const FString & SearchString) const
```

AST · строки 56–72

```
58 Объявляет — TMap<FName, const WidgetStyle*> Styles;
60 Перебор — for (const auto& StylePair : WidgetStyleValues)
62   Если (StylePair.Value->GetTypeName() == WidgetStyle::TypeName)
64     Если (SearchString.IsEmpty() || StylePair.Key.ToString().ToLower().Contains(SearchString))
66       Вызывает Styles.Add(StylePair.Key, static_cast<const WidgetStyle*>(&StylePair.Value.Get()))
71 Возвращает Styles
```

<a id="sym-327195"></a>

## SlateIM::Private::GetKeyStateColor

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 75 · function

```
FLinearColor SlateIM::Private::GetKeyStateColor(const FKey & Key)
```

AST · строки 75–91

```
77 Если (SlateIM::IsKeyPressed(Key))
79   Возвращает FLinearColor::Green
81 Иначе
81   Если (SlateIM::IsKeyHeld(Key))
83     Возвращает FLinearColor::Blue
85   Иначе
85     Если (SlateIM::IsKeyReleased(Key))
87       Возвращает FLinearColor::Red
90 Возвращает FLinearColor(0.1f, 0.1f, 0.1f)
```

<a id="sym-327196"></a>

## FSlateIMTestWidget::Draw

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 94 · function

```
void FSlateIMTestWidget::Draw()
```

AST · строки 94–182

```
96 Объявляет — double LastTime = CurrentTime;
97 Записывает в CurrentTime значение 0
98 Объявляет — FScopedDurationTimer Timer(CurrentTime);
100 Обновляет TimeSinceLastUpdate операцией += с FApp::GetDeltaTime()
102 Вызывает SCOPED_NAMED_EVENT_TEXT("FSlateIMTestWidget::Draw", FColorList::Goldenrod)
103 Объявляет — constexpr bool bAbsorbMouse = false;
105 Вызывает SlateIM::HAlign(HAlign_Fill)
106 Вызывает SlateIM::BeginVerticalStack()
108 Вызывает SlateIM::BeginMenuBar()
109 Вызывает SlateIM::AddMenuBarEntry(TEXT("Test"))
110 Вызывает SlateIM::AddMenuButton(TEXT("Option 1"))
111 Вызывает SlateIM::EndMenuBar()
113 Вызывает SlateIM::BeginBorder(FAppStyle::GetBrush("ToolPanel.GroupBorder"), {.bAbsorbMouse = bAbsorbMouse})
115 Если (TimeSinceLastUpdate > 0.5f)
117   Записывает в TimeText значение FString::Printf(TEXT("%.3f ms"), LastTime * 1000)
118   Записывает в TimeSinceLastUpdate значение 0
121 Вызывает SlateIM::BeginHorizontalStack()
123 Ветка препроцессора — #if WITH_ENGINE
124   Если (GEngine && SlateIM::Button(TEXT("Open Style Browser")))
126     Вызывает GEngine->Exec(nullptr, TEXT("SlateIM.ToggleSlateStyleBrowser"))
130 Вызывает SlateIM::Fill()
131 Вызывает SlateIM::HAlign(HAlign_Right)
132 Вызывает SlateIM::Padding({ 5.f, 5.f, 5.f, 0.f })
133 Вызывает SlateIM::Text(TimeText)
135 Вызывает SlateIM::EndHorizontalStack()
137 Вызывает SlateIM::Fill()
138 Вызывает SlateIM::HAlign(HAlign_Fill)
139 Вызывает SlateIM::VAlign(VAlign_Fill)
140 Вызывает SlateIM::BeginTabGroup(TEXT("ExampleContent"))
141 Вызывает SlateIM::BeginTabStack()
142 Если (SlateIM::BeginTab(TEXT("Basics")))
144   Вызывает DrawBasics()
146 Вызывает SlateIM::EndTab()
148 Если (SlateIM::BeginTab(TEXT("Lists and Tables")))
150   Вызывает DrawTables()
152 Вызывает SlateIM::EndTab()
154 Если (SlateIM::BeginTab(TEXT("Graphs")))
156   Вызывает DrawGraphs()
158 Вызывает SlateIM::EndTab()
160 Если (SlateIM::BeginTab(TEXT("Inputs")))
162   Вызывает DrawInputs()
164 Вызывает SlateIM::EndTab()
166 Если (SlateIM::BeginTab(TEXT("Tabs")))
168   Вызывает DrawTabs()
170 Вызывает SlateIM::EndTab()
172 Если (SlateIM::BeginTab(TEXT("Filter")))
174   Вызывает DrawFilter()
176 Вызывает SlateIM::EndTab()
177 Вызывает SlateIM::EndTabStack()
178 Вызывает SlateIM::EndTabGroup()
179 Вызывает SlateIM::EndBorder()
181 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-327197"></a>

## FSlateIMTestWidget::DrawBasics

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 184 · function

```
void FSlateIMTestWidget::DrawBasics()
```

AST · строки 184–558

```
186 Вызывает SCOPED_NAMED_EVENT_TEXT("Basics", FColorList::Goldenrod)
187 Вызывает SlateIM::Fill()
188 Вызывает SlateIM::HAlign(HAlign_Fill)
189 Вызывает SlateIM::VAlign(VAlign_Fill)
190 Вызывает SlateIM::Padding({ 5.f })
191 Вызывает SlateIM::BeginScrollBox()
194 Вызывает SCOPED_NAMED_EVENT_TEXT("Input Widget Examples", FColorList::Goldenrod)
196 Объявляет — constexpr FStringView ClickText = TEXT("Click Me!");
197 Если (SlateIM::Button(ClickText))
199   Вызывает UE_LOGF(LogSlateIM, Log, "Button was clicked")
202 Вызывает SlateIM::HAlign(HAlign_Fill)
203 Если (SlateIM::Button(TEXT("Filled Button")))
205   Вызывает UE_LOGF(LogSlateIM, Log, "Button was clicked")
209 Вызывает SlateIM::BeginHorizontalStack()
210 Вызывает SlateIM::Button(TEXT("Button you can disable"), bIsButtonEnabled)
211 Вызывает SlateIM::CheckBox(TEXT("Enabled"), bIsButtonEnabled)
212 Вызывает SlateIM::EndHorizontalStack()
216 Вызывает SlateIM::BeginVerticalStack()
219 Вызывает SlateIM::BeginHorizontalStack()
220 Вызывает SlateIM::EditableText(ComboItemToAdd, {.HintText = TEXT("Add Combo Item")})
221 Если (SlateIM::IsFocused(SlateIM::EFocusDepth::IncludingDescendants))
223   Вызывает SlateIM::BeginPopUp()
224   Вызывает SlateIM::Text(TEXT("Enter the value of a new item to add to the combo box"))
225   Вызывает SlateIM::EndPopUp()
228 Объявляет — bool bDisableAddButton = ComboItemToAdd.IsEmpty();
229 Если (bDisableAddButton)
231   Вызывает SlateIM::BeginDisabledState()
234 Если (SlateIM::Button(TEXT("Add Combo Item")))
236   Записывает в bRefreshComboItems значение true
237   Вызывает ComboBoxItems.Add(MoveTemp(ComboItemToAdd))
238   Вызывает ComboItemToAdd.Reset()
241 Если (bDisableAddButton)
243   Вызывает SlateIM::EndDisabledState()
245 Вызывает SlateIM::EndHorizontalStack()
247 Вызывает SlateIM::EndVerticalStack()
251 Вызывает SlateIM::CheckBox(CheckState, {.Label = TEXT("Check Box")})
252 Если (CheckState)
254   Вызывает SlateIM::Text(TEXT("Basic Text"))
255   Вызывает SlateIM::Text(TEXT("Text With Color"), {.Color = FLinearColor::Green})
256   Вызывает SlateIM::Text(TEXT("Text With style color"), {.Color = FStyleColors::Primary})
259 Если (SlateIM::CheckBox(CheckStateEnum, {.Label = TEXT("Undetermined Check Box")}))
261   Вызывает UE_LOGF(LogSlateIM, Log, "Check Box State Changed")
265 Вызывает SlateIM::BeginHorizontalStack()
266 Если (SlateIM::ComboBox(ComboBoxItems, SelectedItemIndex, {.bForceRefresh = bRefreshComboItems}))
268   Если (ComboBoxItems.IsValidIndex(SelectedItemIndex))
270     Вызывает UE_LOGF(LogSlateIM, Log, "Combo Box Item %ls chosen", *ComboBoxItems[SelectedItemIndex])
273 Вызывает SlateIM::Text(TEXT("Combo Box"))
274 Вызывает SlateIM::EndHorizontalStack()
276 Вызывает SlateIM::BeginHorizontalStack()
277 Если (SlateIM::ComboBox(ComboBoxItems, SearchableComboBoxSelectedItemIndex, {.bForceRefresh = bRefreshComboItems, .bSearchable = true}))
279   Если (ComboBoxItems.IsValidIndex(SearchableComboBoxSelectedItemIndex))
281     Вызывает UE_LOGF(LogSlateIM, Log, "Searchable Combo Box Item %ls chosen", *ComboBoxItems[SearchableComboBoxSelectedItemIndex])
284 Вызывает SlateIM::Text(TEXT("Searchable Combo Box"))
285 Вызывает SlateIM::EndHorizontalStack()
289 Вызывает SCOPED_NAMED_EVENT_TEXT("Center Texture and Buttons", FColorList::Goldenrod)
291 Вызывает SlateIM::HAlign(HAlign_Center)
292 Вызывает SlateIM::BeginHorizontalStack()
294 Ветка препроцессора — #if WITH_ENGINE
296   Объявляет — const int32 CurrentSeconds = FApp::GetCurrentTime();
297   Вызывает SlateIM::VAlign(VAlign_Center)
298   Объявляет — UTexture2D* Texture = ((CurrentSeconds % 2) == 0) ? GreenIcon.LoadSynchronous() : RedIcon.LoadSynchronous();
301   Вызывает SlateIM::Image(Texture)
304 Вызывает SlateIM::BeginVerticalStack()
305 Вызывает SlateIM::Button(TEXT("Button 1"))
306 Вызывает SlateIM::Button(TEXT("Button 2"))
307 Вызывает SlateIM::Button(TEXT("Button 3"))
308 Вызывает SlateIM::EndVerticalStack()
310 Вызывает SlateIM::BeginVerticalStack()
311 Вызывает SlateIM::Button(TEXT("Button 4"))
312 Вызывает SlateIM::Button(TEXT("Button 5"))
313 Вызывает SlateIM::Button(TEXT("Button 6"))
314 Вызывает SlateIM::EndVerticalStack()
317 Вызывает SlateIM::SelectionList(ComboBoxItems, SelectedItem, {.bForceRefresh = bRefreshComboItems})
319 Вызывает SlateIM::EndHorizontalStack()
322 Вызывает SCOPED_NAMED_EVENT_TEXT("Style image examples", FColorList::Goldenrod)
324 Вызывает SlateIM::BeginHorizontalStack()
325 Вызывает SlateIM::Image("AppIcon")
326 Вызывает SlateIM::Padding(FMargin(20, 10, 0, 0))
327 Вызывает SlateIM::Image("Icons.ErrorWithColor")
328 Вызывает SlateIM::Padding(FMargin(SliderVal, 10, 0, 0))
329 Вызывает SlateIM::Image("Icons.WarningWithColor")
330 Вызывает SlateIM::Padding(FMargin(SliderVal, 10, 0, 0))
331 Вызывает SlateIM::Image("Icons.InfoWithColor")
332 Вызывает SlateIM::Padding(FMargin(SliderVal, 10, 0, 0))
333 Вызывает SlateIM::Image("Icons.SuccessWithColor")
334 Вызывает SlateIM::EndHorizontalStack()
339 Вызывает SlateIM::HAlign(HAlign_Fill)
340 Вызывает SlateIM::BeginHorizontalStack()
342 Вызывает SCOPED_NAMED_EVENT_TEXT("Slider, ProgressBar, SpinBox", FColorList::Goldenrod)
343 Вызывает SlateIM::BeginVerticalStack()
346 Если (SlateIM::Slider(SliderVal, {.Max = SliderMax, .Step = 1.f}))
348   Вызывает UE_LOGF(LogSlateIM, Log, "Slider Value Changed [%f]", SliderVal)
352 Вызывает SlateIM::ProgressBar(IntValue / static_cast<float>(IntMax))
356 Вызывает SlateIM::Padding(FMargin(0, 10, 0, 5))
357 Вызывает SlateIM::SpinBox(SliderVal, {.Min = 0.0f, .Max = SliderMax})
359 Вызывает SlateIM::Padding(FMargin(0, 10, 0, 5))
360 Вызывает SlateIM::SpinBox(IntValue, {.Min = 0, .Max = IntMax})
363 Вызывает SlateIM::EndVerticalStack()
365 Вызывает SlateIM::Fill()
366 Вызывает SlateIM::HAlign(HAlign_Fill)
367 Вызывает SlateIM::VAlign(VAlign_Fill)
368 Если (SlateIM::Button(TEXT("Reset Values")))
370   Записывает в IntValue значение 50
371   Записывает в SliderVal значение 5.f
374 Вызывает SlateIM::EndHorizontalStack()
377 Вызывает SCOPED_NAMED_EVENT_TEXT("ToolTip example", FColorList::Goldenrod)
379 Вызывает SlateIM::SetToolTip(TEXT("This Is a Tool Tip"))
380 Вызывает SlateIM::BeginHorizontalStack()
381 Вызывает SlateIM::Text(TEXT("Tool Tip Testing:"))
382 Вызывает SlateIM::Image("AppIcon")
383 Вызывает SlateIM::EndHorizontalStack()
387 Вызывает SCOPED_NAMED_EVENT_TEXT("PopUp example", FColorList::Goldenrod)
389 Вызывает SlateIM::Padding(0)
390 Вызывает SlateIM::BeginHorizontalStack()
391 Вызывает SlateIM::Text(TEXT("Hover here to Show a floating popup"))
392 Если (SlateIM::IsHovered())
394   Вызывает SlateIM::BeginPopUp()
395   Вызывает SlateIM::Text(TEXT("Pop Up Test:"))
396   Вызывает SlateIM::Image("AppIcon")
397   Вызывает SlateIM::EndPopUp()
399 Вызывает SlateIM::EndHorizontalStack()
403 Вызывает SCOPED_NAMED_EVENT_TEXT("DisabledState example", FColorList::Goldenrod)
405 Вызывает SlateIM::CheckBox(bShouldBeDisabled, {.Label = TEXT("Disable Everything Below Me")})
406 Если (bShouldBeDisabled)
408   Вызывает SlateIM::BeginDisabledState()
414 Вызывает SCOPED_NAMED_EVENT_TEXT("ContextMenu examples", FColorList::Goldenrod)
415 Вызывает SlateIM::HAlign(HAlign_Fill)
416 Вызывает SlateIM::Text(TEXT("Context Menu Test"))
417 Вызывает SlateIM::HAlign(HAlign_Fill)
418 Вызывает SlateIM::BeginContextMenuAnchor()
419 Вызывает SlateIM::HAlign(HAlign_Fill)
420 Вызывает SlateIM::Text(TEXT("Right Click here to show a menu"))
423 Вызывает SlateIM::AddMenuSection(TEXT("Menu Section 1"))
424 Если (SlateIM::AddMenuButton(TEXT("Menu Item 1"), {.ToolTipText = TEXT("Menu Item Tool Tip 1")}))
426   Вызывает UE_LOGF(LogSlateIM, Log, "Menu Item One menu option clicked")
429 Вызывает SlateIM::AddMenuButton(TEXT("Menu Item 2"), {.ToolTipText = TEXT("Menu Item Tool Tip 2")})
430 Вызывает SlateIM::AddMenuButton(TEXT("Menu Item 3"), {.ToolTipText = TEXT("Menu Item Tool Tip 3")})
431 Вызывает SlateIM::AddMenuButton(TEXT("Menu Item 4"), {.ToolTipText = TEXT("Menu Item Tool Tip 4")})
433 Вызывает SlateIM::AddMenuCheckButton(TEXT("Menu Item With Check"), MenuCheckState, {.ToolTipText = TEXT("Click to toggle check")})
435 Если (SlateIM::AddMenuToggleButton(TEXT("Menu Item With Toggle"), MenuToggleState, {.ToolTipText = TEXT("Toggle this box")}))
437   Вызывает UE_LOGF(LogSlateIM, Log, "Menu Item With Toggle clicked")
440 Вызывает SlateIM::AddMenuSeparator()
441 Вызывает SlateIM::BeginSubMenu(TEXT("Sub Menu"))
442 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu Item 1"), {.ToolTipText = TEXT("Menu Item Tool Tip 1")})
443 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu Item 2"), {.ToolTipText = TEXT("Menu Item Tool Tip 2")})
444 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu Item 3"), {.ToolTipText = TEXT("Menu Item Tool Tip 3")})
445 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu Item 4"), {.ToolTipText = TEXT("Menu Item Tool Tip 4")})
446 Вызывает SlateIM::EndSubMenu()
447 Вызывает SlateIM::AddMenuButton(TEXT("Menu Item 5"), {.ToolTipText = TEXT("A Menu Item between 2 SubMenus")})
448 Вызывает SlateIM::AddMenuButton(TEXT("Menu Item 6"), {.ToolTipText = TEXT("A Menu Item between 2 SubMenus")})
449 Вызывает SlateIM::BeginSubMenu(TEXT("Sub Menu 2"))
450 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu2 Item 1"), {.ToolTipText = TEXT("Menu Item Tool Tip 1")})
451 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu2 Item 2"), {.ToolTipText = TEXT("Menu Item Tool Tip 2")})
452 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu2 Item 3"), {.ToolTipText = TEXT("Menu Item Tool Tip 3")})
453 Вызывает SlateIM::AddMenuButton(TEXT("SubMenu2 Item 4"), {.ToolTipText = TEXT("Menu Item Tool Tip 4")})
454 Вызывает SlateIM::EndSubMenu()
455 Вызывает SlateIM::EndContextMenuAnchor()
461 Вызывает SCOPED_NAMED_EVENT_TEXT("Modal Examples", FColorList::Goldenrod)
462 Вызывает SlateIM::HAlign(HAlign_Fill)
463 Вызывает SlateIM::Text(TEXT("Open Modal Dialog of Type:"))
466 Вызывает SlateIM::HAlign(HAlign_Fill)
467 Вызывает SlateIM::BeginHorizontalWrap()
468 Если (SlateIM::Button(TEXT("Ok")))
470   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::Ok, TEXT("Ok?"))
472 Если (SlateIM::Button(TEXT("YesNo")))
474   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::YesNo, TEXT("YesNo?"))
476 Если (SlateIM::Button(TEXT("OkCancel")))
478   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::OkCancel, TEXT("OkCancel?"))
480 Если (SlateIM::Button(TEXT("YesNoCancel")))
482   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::YesNoCancel, TEXT("YesNoCancel?"))
484 Если (SlateIM::Button(TEXT("CancelRetryContinue")))
486   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::CancelRetryContinue, TEXT("CancelRetryContinue?"))
488 Если (SlateIM::Button(TEXT("YesNoYesAllNoAll")))
490   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::YesNoYesAllNoAll, TEXT("YesNoYesAllNoAll?"))
492 Если (SlateIM::Button(TEXT("YesNoYesAllNoAllCancel")))
494   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::YesNoYesAllNoAllCancel, TEXT("YesNoYesAllNoAllCancel?"))
496 Если (SlateIM::Button(TEXT("YesNoYesAll")))
498   Записывает в DialogResult значение SlateIM::ModalDialog(EAppMsgType::YesNoYesAll, TEXT("YesNoYesAll?"))
500 Вызывает SlateIM::EndHorizontalWrap()
502 Если (DialogResult.IsSet())
504   Вызывает SlateIM::HAlign(HAlign_Fill)
505   Вызывает SlateIM::Text(TEXT("Dialog Result:"))
506   Вызывает SlateIM::HAlign(HAlign_Fill)
507   Выбор ветви — switch (DialogResult.GetValue())
509     Ветка EAppReturnType::No
510       Вызывает SlateIM::Text(TEXT("No"))
511       Выходит из ближайшего цикла или switch — break;
512     Ветка EAppReturnType::Yes
513       Вызывает SlateIM::Text(TEXT("Yes"))
514       Выходит из ближайшего цикла или switch — break;
515     Ветка EAppReturnType::YesAll
516       Вызывает SlateIM::Text(TEXT("Yes to All"))
517       Выходит из ближайшего цикла или switch — break;
518     Ветка EAppReturnType::NoAll
519       Вызывает SlateIM::Text(TEXT("No to All"))
520       Выходит из ближайшего цикла или switch — break;
521     Ветка EAppReturnType::Cancel
522       Вызывает SlateIM::Text(TEXT("Cancel"))
523       Выходит из ближайшего цикла или switch — break;
524     Ветка EAppReturnType::Ok
525       Вызывает SlateIM::Text(TEXT("Ok"))
526       Выходит из ближайшего цикла или switch — break;
527     Ветка EAppReturnType::Retry
528       Вызывает SlateIM::Text(TEXT("Retry"))
529       Выходит из ближайшего цикла или switch — break;
530     Ветка EAppReturnType::Continue
531       Вызывает SlateIM::Text(TEXT("Continue"))
532       Выходит из ближайшего цикла или switch — break;
533     Ветка default
534       Вызывает SlateIM::Text(TEXT("UNHANDLED RESULT"))
535       Выходит из ближайшего цикла или switch — break;
538   Если (SlateIM::Button(TEXT("Reset")))
540     Вызывает DialogResult.Reset()
543 Иначе
545   Вызывает SlateIM::HAlign(HAlign_Fill)
546   Вызывает SlateIM::Text(TEXT("No Dialog Result"))
550 Если (bShouldBeDisabled)
552   Вызывает SlateIM::EndDisabledState()
555 Вызывает SlateIM::EndScrollBox()
557 Записывает в bRefreshComboItems значение false
```

<a id="sym-327198"></a>

## FSlateIMTestWidget::DrawTables

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 560 · function

```
void FSlateIMTestWidget::DrawTables()
```

AST · строки 560–961

```
562 Вызывает SCOPED_NAMED_EVENT_TEXT("Lists and Tables", FColorList::Goldenrod)
563 Вызывает SlateIM::HAlign(HAlign_Fill)
564 Вызывает SlateIM::VAlign(VAlign_Fill)
565 Вызывает SlateIM::BeginScrollBox()
567 Объявляет — int32 NumTableItems = 0;
568 Вызывает SlateIM::BeginHorizontalStack()
570 Вызывает SlateIM::Text(TEXT("Num Items "))
571 Вызывает SlateIM::MinWidth(50.f)
572 Если (SlateIM::EditableText(NumItemsText))
574   Записывает в LiveNumItems значение FCString::Atoi(*NumItemsText)
577 Если (SlateIM::Button(TEXT("Regenerate")))
579   Записывает в NumItems значение FCString::Atoi(*NumItemsText)
582 Записывает в NumTableItems значение NumItems
583 Вызывает SlateIM::CheckBox(bShouldLiveUpdateTable, {.Label = TEXT("Live Update Table?")})
584 Если (bShouldLiveUpdateTable)
586   Записывает в NumTableItems значение LiveNumItems
589 Вызывает SlateIM::EndHorizontalStack()
591 Вызывает SlateIM::VAlign(VAlign_Fill)
592 Вызывает SlateIM::HAlign(HAlign_Fill)
593 Вызывает SlateIM::BeginHorizontalStack()
597 Вызывает SCOPED_NAMED_EVENT_TEXT("ScrollBox example", FColorList::Goldenrod)
598 Вызывает SlateIM::AutoSize()
599 Вызывает SlateIM::MaxHeight(200.f)
600 Вызывает SlateIM::BeginScrollBox()
601 Цикл — for (int32 i = 0; i < NumItems; ++i)
604   Вызывает SlateIM::BeginHorizontalStack()
606   Вызывает SlateIM::Padding(FMargin(5, 0))
607   Вызывает SlateIM::VAlign(VAlign_Center)
608   Вызывает SlateIM::Text(FString::Printf(TEXT("Item %d/%d"), i + 1, NumItems), {.Color = FColor::MakeRedToGreenColorFromScalar(static_cast<float>(i) / NumItems)})
609   Вызывает SlateIM::Padding(FMargin(0))
611   Если (SlateIM::Button(TEXT("Click")))
613     Вызывает UE_LOGF(LogSlateIM, Log, "Button %d clicked", i + 1)
616   Вызывает SlateIM::EndHorizontalStack()
618 Вызывает SlateIM::EndScrollBox()
622 Вызывает SlateIM::Spacer({ 20, 1 })
626 Вызывает SCOPED_NAMED_EVENT_TEXT("Table Example", FColorList::Goldenrod)
627 Вызывает SlateIM::Fill()
628 Вызывает SlateIM::HAlign(HAlign_Fill)
629 Вызывает SlateIM::MaxHeight(200.f)
630 Вызывает SlateIM::BeginTable({ .SelectionMode = ESelectionMode::Single })
631 Вызывает SlateIM::BeginTableHeader()
632 Вызывает SlateIM::NextTableColumn(TEXT("Item"))
634 Вызывает SlateIM::Maximize()
635 Вызывает SlateIM::Padding(FMargin(0))
636 Вызывает SlateIM::BeginContextMenuAnchor()
637 Вызывает SlateIM::Text(TEXT("Item"))
638 Вызывает SlateIM::AddMenuSection(TEXT("Menu"))
639 Вызывает SlateIM::AddMenuButton(TEXT("Click me!"))
640 Вызывает SlateIM::EndContextMenuAnchor()
641 Вызывает SlateIM::InitialTableColumnWidth(80.f)
642 Вызывает SlateIM::Maximize()
643 Вызывает SlateIM::HAlign(HAlign_Center)
644 Вызывает SlateIM::AddTableColumn(TEXT("Button"), {.Label = TEXT("Button")})
645 Вызывает SlateIM::EndTableHeader()
646 Вызывает SlateIM::BeginTableBody()
647 Цикл — for (int32 i = 0; i < NumTableItems; ++i)
649   Объявляет — bool bIsSelected = false;
651   Если (SlateIM::NextTableCell(&bIsSelected))
653     Вызывает SlateIM::Padding(FMargin(5, 0))
654     Вызывает SlateIM::Fill()
655     Вызывает SlateIM::VAlign(VAlign_Center)
657     Если (!bIsSelected)
659       Вызывает SlateIM::Text(FString::Printf(TEXT("Item %d/%d"), i + 1, NumTableItems), {.Color = FColor::MakeRedToGreenColorFromScalar(static_cast<float>(i) / NumTableItems)})
661     Иначе
663       Вызывает SlateIM::Text(FString::Printf(TEXT("Item %d/%d [Selected]"), i + 1, NumTableItems), {.Color = FColor::MakeRedToGreenColorFromScalar(static_cast<float>(i) / NumTableItems)})
667   Если (SlateIM::NextTableCell())
669     Вызывает SlateIM::Padding(FMargin(0))
670     Вызывает SlateIM::HAlign(HAlign_Center)
671     Если (SlateIM::Button(TEXT("Click")))
673       Вызывает UE_LOGF(LogSlateIM, Log, "Table Button %d clicked", i + 1)
677 Вызывает SlateIM::EndTableBody()
678 Вызывает SlateIM::EndTable()
680 Вызывает SlateIM::EndHorizontalStack()
684 Вызывает SlateIM::CheckBox(bShouldAddCanada, {.Label = TEXT("Show Canada?")})
686 Вызывает SCOPED_NAMED_EVENT_TEXT("Tree Example", FColorList::Goldenrod)
687 Объявляет — const FTableRowStyle* TableRowStyle = &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow");
688 Вызывает SlateIM::MinWidth(500.f)
689 Вызывает SlateIM::MinHeight(200.f)
690 Вызывает SlateIM::MaxHeight(200.f)
691 Вызывает SlateIM::HAlign(HAlign_Fill)
692 Вызывает SlateIM::VAlign(VAlign_Fill)
693 Вызывает SlateIM::BeginTable({.RowStyle = TableRowStyle})
694 Вызывает SlateIM::AddTableColumn(TEXT("Name"), {.Label = TEXT("Name")})
695 Вызывает SlateIM::AddTableColumn(TEXT("Type"), {.Label = TEXT("Type")})
697 Если (SlateIM::NextTableCell())
699   Вызывает SlateIM::VAlign(VAlign_Center)
700   Вызывает SlateIM::Text(TEXT("Antarctica"))
702 Если (SlateIM::NextTableCell())
704   Вызывает SlateIM::VAlign(VAlign_Center)
705   Вызывает SlateIM::Text(TEXT("Continent"))
708 Если (SlateIM::NextTableCell())
710   Вызывает SlateIM::VAlign(VAlign_Center)
711   Вызывает SlateIM::Text(TEXT("North America"))
713 Если (SlateIM::NextTableCell())
715   Вызывает SlateIM::VAlign(VAlign_Center)
716   Вызывает SlateIM::Text(TEXT("Continent"))
718 Если (SlateIM::BeginTableRowChildren())
720   Если (bShouldAddCanada)
722     Объявляет — int32 ChildRowId = 1;
724     Если (SlateIM::NextTableCell())
726       Вызывает SlateIM::VAlign(VAlign_Center)
727       Вызывает SlateIM::Text(TEXT("Canada"))
729     Если (SlateIM::NextTableCell())
731       Вызывает SlateIM::VAlign(VAlign_Center)
732       Вызывает SlateIM::Text(TEXT("Country"))
734     Объявляет — static constexpr FLazyName CanadaChildren = TEXT("CanadaChildren");
735     Если (SlateIM::BeginTableRowChildren({.ParentRowId = GetTypeHash(CanadaChildren)}))
737       Если (SlateIM::NextTableCell())
739         Вызывает SlateIM::VAlign(VAlign_Center)
740         Вызывает SlateIM::Text(TEXT("British Columbia"))
742       Если (SlateIM::NextTableCell())
744         Вызывает SlateIM::VAlign(VAlign_Center)
745         Вызывает SlateIM::Text(TEXT("Province"))
747       Если (SlateIM::BeginTableRowChildren({.ParentRowId = static_cast<uint32>(ChildRowId++)}))
749         Если (SlateIM::NextTableCell())
751           Вызывает SlateIM::VAlign(VAlign_Center)
752           Вызывает SlateIM::Text(TEXT("Vancouver"))
754         Если (SlateIM::NextTableCell())
756           Вызывает SlateIM::VAlign(VAlign_Center)
757           Вызывает SlateIM::Text(TEXT("City"))
760       Вызывает SlateIM::EndTableRowChildren()
762       Если (SlateIM::NextTableCell())
764         Вызывает SlateIM::VAlign(VAlign_Center)
765         Вызывает SlateIM::Text(TEXT("Quebec"))
767       Если (SlateIM::NextTableCell())
769         Вызывает SlateIM::VAlign(VAlign_Center)
770         Вызывает SlateIM::Text(TEXT("Province"))
772       Если (SlateIM::BeginTableRowChildren({.ParentRowId = static_cast<uint32>(ChildRowId++)}))
774         Если (SlateIM::NextTableCell())
776           Вызывает SlateIM::VAlign(VAlign_Center)
777           Вызывает SlateIM::Text(TEXT("Montreal"))
779         Если (SlateIM::NextTableCell())
781           Вызывает SlateIM::VAlign(VAlign_Center)
782           Вызывает SlateIM::Text(TEXT("City"))
785       Вызывает SlateIM::EndTableRowChildren()
787     Вызывает SlateIM::EndTableRowChildren()
790   Если (SlateIM::NextTableCell())
792     Вызывает SlateIM::VAlign(VAlign_Center)
793     Вызывает SlateIM::Text(TEXT("United States"))
795   Если (SlateIM::NextTableCell())
797     Вызывает SlateIM::VAlign(VAlign_Center)
798     Вызывает SlateIM::Text(TEXT("Country"))
800   Ветка препроцессора — #if WITH_ENGINE
801     Объявляет — constexpr uint32 RowID = UE::HashStringFNV1a32("UnitedStatesChildren");
802     Ветка препроцессора — #else
803       Объявляет — constexpr uint32 RowID = 0;
806   Если (SlateIM::BeginTableRowChildren({.ParentRowId = RowID}))
808     Если (SlateIM::NextTableCell())
810       Вызывает SlateIM::VAlign(VAlign_Center)
811       Вызывает SlateIM::Text(TEXT("North Carolina"))
813     Если (SlateIM::NextTableCell())
815       Вызывает SlateIM::VAlign(VAlign_Center)
816       Вызывает SlateIM::Text(TEXT("State"))
818     Если (SlateIM::BeginTableRowChildren())
820       Если (SlateIM::NextTableCell())
822         Вызывает SlateIM::VAlign(VAlign_Center)
823         Вызывает SlateIM::Text(TEXT("Cary"))
825       Если (SlateIM::NextTableCell())
827         Вызывает SlateIM::VAlign(VAlign_Center)
828         Вызывает SlateIM::Text(TEXT("City"))
831     Вызывает SlateIM::EndTableRowChildren()
833     Если (SlateIM::NextTableCell())
835       Вызывает SlateIM::VAlign(VAlign_Center)
836       Вызывает SlateIM::Text(TEXT("Washington"))
838     Если (SlateIM::NextTableCell())
840       Вызывает SlateIM::VAlign(VAlign_Center)
841       Вызывает SlateIM::Text(TEXT("State"))
843     Если (SlateIM::BeginTableRowChildren())
845       Если (SlateIM::NextTableCell())
847         Вызывает SlateIM::VAlign(VAlign_Center)
848         Вызывает SlateIM::Text(TEXT("Bellevue"))
850       Если (SlateIM::NextTableCell())
852         Вызывает SlateIM::VAlign(VAlign_Center)
853         Вызывает SlateIM::Text(TEXT("City"))
856     Вызывает SlateIM::EndTableRowChildren()
858   Вызывает SlateIM::EndTableRowChildren()
860 Вызывает SlateIM::EndTableRowChildren()
863 Вызывает SlateIM::EndTable()
868 Вызывает SlateIM::CheckBox(bShouldAddChildRow, {.Label = TEXT("Show Child?")})
870 Вызывает SlateIM::Fill()
871 Вызывает SlateIM::HAlign(HAlign_Fill)
872 Вызывает SlateIM::BeginTable()
873 Вызывает SlateIM::AddTableColumn(TEXT("Column"), {.Label = TEXT("Column")})
875 Если (SlateIM::NextTableCell())
877   Вызывает SlateIM::HAlign(HAlign_Fill)
878   Вызывает SlateIM::Text(TEXT("First Row"))
881 Если (SlateIM::NextTableCell())
883   Вызывает SlateIM::HAlign(HAlign_Fill)
884   Вызывает SlateIM::Text(TEXT("Second Row"))
887 Если (bShouldAddChildRow)
889   Если (SlateIM::BeginTableRowChildren())
891     Если (SlateIM::NextTableCell())
893       Вызывает SlateIM::HAlign(HAlign_Fill)
894       Вызывает SlateIM::Text(TEXT("Child Row"))
897   Вызывает SlateIM::EndTableRowChildren()
899 Вызывает SlateIM::EndTable()
904 Объявляет — constexpr int32 MaxColumnCount = 10;
905 Объявляет — static TStaticArray<bool, MaxColumnCount> Columns = {true};
906 Объявляет — constexpr int32 MaxRowCount = 10;
907 Объявляет — static TStaticArray<bool, MaxRowCount> Rows = {true};
909 Объявляет — auto GetColumnName = [] (const int32 Idx) { return FString().AppendChar('A' + Idx); };
910 Объявляет — auto GetRowName = [] (const int32 Idx) { return FString::FromInt(Idx); };
912 Вызывает SlateIM::BeginHorizontalStack()
913 Вызывает SlateIM::Text(TEXT("Columns:"))
914 Цикл — for (int32 i = 0; i < Columns.Num(); ++i)
916   Вызывает SlateIM::CheckBox(Columns[i], {.Label = GetColumnName(i)})
918 Вызывает SlateIM::EndHorizontalStack()
920 Вызывает SlateIM::BeginHorizontalStack()
921 Вызывает SlateIM::Text(TEXT("Rows:"))
922 Цикл — for (int32 i = 0; i < Rows.Num(); ++i)
924   Вызывает SlateIM::CheckBox(Rows[i], {.Label = GetRowName(i)})
926 Вызывает SlateIM::EndHorizontalStack()
928 Вызывает SlateIM::MinHeight(200.f)
929 Вызывает SlateIM::MaxHeight(200.f)
930 Вызывает SlateIM::Fill()
931 Вызывает SlateIM::HAlign(HAlign_Fill)
932 Вызывает SlateIM::VAlign(VAlign_Fill)
933 Вызывает SlateIM::BeginTable()
934 Цикл — for (int32 i = 0; i < Columns.Num(); ++i)
936   Если (Columns[i])
938     Вызывает SlateIM::AddTableColumn(FName(GetColumnName(i)), {.Label = GetColumnName(i)})
941 Цикл — for (int32 i = 0; i < Rows.Num(); ++i)
943   Если (Rows[i])
945     Цикл — for (int32 j = 0; j < Columns.Num(); ++j)
947       Если (Columns[j])
949         Если (SlateIM::NextTableCell())
951           Вызывает SlateIM::Text(FString::Printf(TEXT("%s%s"), *GetColumnName(j), *GetRowName(i)))
957 Вызывает SlateIM::EndTable()
960 Вызывает SlateIM::EndScrollBox()
```

<a id="sym-327199"></a>

## FSlateIMTestWidget::DrawTables::__anon3a2b4db30202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 909 · function

```
FSlateIMTestWidget::DrawTables::__anon3a2b4db30202(const int32 Idx)
```

Лямбда AST · строки 909–909

```
909 Захват лямбды — []
909 Возвращает FString().AppendChar('A' + Idx)
```

<a id="sym-327200"></a>

## FSlateIMTestWidget::DrawTables::__anon3a2b4db30302

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 910 · function

```
FSlateIMTestWidget::DrawTables::__anon3a2b4db30302(const int32 Idx)
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — []
910 Возвращает FString::FromInt(Idx)
```

<a id="sym-327201"></a>

## FSlateIMTestWidget::DrawGraphs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 963 · function

```
void FSlateIMTestWidget::DrawGraphs()
```

AST · строки 963–1142

```
965 Вызывает SlateIM::VAlign(VAlign_Fill)
966 Вызывает SlateIM::Padding(0)
967 Вызывает SlateIM::BeginVerticalStack()
969 Вызывает SCOPED_NAMED_EVENT_TEXT("Graphs", FColorList::Goldenrod)
970 Вызывает SlateIM::BeginHorizontalStack()
972 Если (SquareGraphValues.Num() >= 100)
974   Вызывает SquareGraphValues.PopFront()
976 Объявляет — const double SquareValue = (GFrameCounter / 10) % 2;
977 Вызывает SquareGraphValues.Emplace(SquareValue)
978 Вызывает SlateIM::Fill()
979 Вызывает SlateIM::MinHeight(200.f)
980 Вызывает SlateIM::BeginGraph()
981 Вызывает SlateIM::GraphLine(SquareGraphValues.Compact(), {.ViewRange = FDoubleRange(0, 1.0), .LineColor = FLinearColor::White, .LineThickness = 3.f})
982 Вызывает SlateIM::EndGraph()
984 Вызывает SlateIM::VAlign(VAlign_Center)
985 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), SquareValue))
987 Объявляет — const double NextSinX = SinGraphValues.Last().X + 1.0;
988 Объявляет — const double NextCosX = CosGraphValues.Last().X + 1.0;
989 Объявляет — const double NextTanX = TanGraphValues.Last().X + 1.0;
990 Если (GFrameCounter % 4 == 0)
992   Если (SinGraphValues.Num() >= 100)
994     Вызывает SinGraphValues.PopFront()
996   Вызывает SinGraphValues.Emplace(NextSinX, FMath::Sin(NextSinX/4.0))
998   Если (CosGraphValues.Num() >= 100)
1000     Вызывает CosGraphValues.PopFront()
1002   Вызывает CosGraphValues.Emplace(NextCosX, FMath::Cos(NextCosX/4.0))
1004   Если (TanGraphValues.Num() >= 100)
1006     Вызывает TanGraphValues.PopFront()
1008   Вызывает TanGraphValues.Emplace(NextTanX, FMath::Tan(NextTanX/4.0))
1010 Вызывает SlateIM::Fill()
1011 Вызывает SlateIM::MinHeight(200.f)
1012 Вызывает SlateIM::BeginGraph()
1013 Вызывает SlateIM::GraphLine(SinGraphValues.Compact(), {.XViewRange = FDoubleRange(NextSinX - 100.0, NextSinX), .YViewRange = FDoubleRange(-1.5, 1.5), .LineColor = FColor::Orange})
1014 Вызывает SlateIM::GraphLine(CosGraphValues.Compact(), {.XViewRange = FDoubleRange(NextCosX - 100.0, NextCosX), .YViewRange = FDoubleRange(-1.5, 1.5), .LineColor = FLinearColor::Green})
1015 Вызывает SlateIM::GraphLine(TanGraphValues.Compact(), {.XViewRange = FDoubleRange(NextTanX - 100.0, NextTanX), .YViewRange = FDoubleRange(-1.5, 1.5), .LineColor = FColor::Magenta})
1016 Вызывает SlateIM::EndGraph()
1018 Вызывает SlateIM::MinWidth(50.f)
1019 Вызывает SlateIM::MaxWidth(50.f)
1020 Вызывает SlateIM::BeginVerticalStack()
1021 Вызывает SlateIM::Fill()
1022 Вызывает SlateIM::VAlign(VAlign_Center)
1023 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), SinGraphValues.Last().Y), {.Color = FColor::Orange})
1024 Вызывает SlateIM::Fill()
1025 Вызывает SlateIM::VAlign(VAlign_Center)
1026 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), CosGraphValues.Last().Y), {.Color = FLinearColor::Green})
1027 Вызывает SlateIM::Fill()
1028 Вызывает SlateIM::VAlign(VAlign_Center)
1029 Вызывает SlateIM::Text(FString::Printf(TEXT("%0.3lf"), TanGraphValues.Last().Y), {.Color = FColor::Magenta})
1030 Вызывает SlateIM::EndVerticalStack()
1032 Вызывает SlateIM::EndHorizontalStack()
1034 Ветка препроцессора — #if WITH_ENGINE
1035   Вызывает SCOPED_NAMED_EVENT_TEXT("CanvasRenderTarget", FColorList::Goldenrod)
1037   Объявляет — FCanvasIcon Icon;
1038   Записывает в Icon.Texture значение GreenIcon.LoadSynchronous()
1040   Вызывает SlateIM::Canvas::BeginCanvas(100, 100, { .UpdateType = SlateIM::Canvas::ECanvasUpdateType::Invalidation })
1043   Если (CanvasRenderCount < 2)
1045     Вызывает SlateIM::Canvas::Invalidate()
1046     Операция — ++CanvasRenderCount
1049   Вызывает SlateIM::Canvas::DrawPolygon( nullptr, { 50, 100 }, { 35, 35 }, 36 )
1056   Вызывает SlateIM::Canvas::DrawIcon(Icon, { 18, 65 })
1057   Вызывает SlateIM::Canvas::DrawLine({ 0, 60 }, { 100, 60 }, 1.f, FLinearColor::Red)
1059   Вызывает SlateIM::Canvas::DrawTexture( RedIcon.LoadSynchronous(), { 75, 10 }, { 30, 40 }, { .UVSize = {0.75, 1} } )
1066   Объявляет — UMaterial* MaterialLeft = TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Script/Engine.Material'/Engine/EngineMaterials/ColorGradingWheel.ColorGradingWheel'"))).LoadSynchronous();
1068   Вызывает SlateIM::Canvas::DrawMaterial( MaterialLeft, { 0, 10 }, { 30, 40 }, { .UVPosition = {0.25, 0}, .UVSize = {0.75, 1} } )
1075   Объявляет — UFont* EngineFont = TSoftObjectPtr<UFont>(FSoftObjectPath(TEXT("/Script/Engine.Font'/Engine/EngineFonts/RobotoTiny.RobotoTiny'"))).LoadSynchronous();
1077   Вызывает SlateIM::Canvas::DrawText( EngineFont, TEXT("Canvas"), { 50, 15 }, { .Scale = {1.0, 1.0}, .ShadowColor = FLinearColor(0.5, 0.5, 0.5, 1.f), .bCentreX = true } )
1088   Вызывает SlateIM::Canvas::DrawText( EngineFont, TEXT("Hi!"), { 40, 30 }, { 1.5, 1.5 } )
1095   Вызывает SlateIM::Canvas::DrawBox( { 0, 0 }, { 100, 100 }, 2, FLinearColor::Blue )
1102   Объявляет — UTexture2D* TriangleTexture = TSoftObjectPtr<UTexture2D>(FSoftObjectPath(TEXT("/Script/Engine.Texture2D'/Engine/EngineMaterials/ColorGradingWheelGradient.ColorGradingWheelGradient'"))).LoadSynchronous();
1104   Объявляет — TSharedRef<TArray<FCanvasUVTri>> TextureTriangles = MakeShared<TArray<FCanvasUVTri>>();
1106   Объявляет — FCanvasUVTri& Triangle = TextureTriangles->AddDefaulted_GetRef();
1107   Записывает в Triangle.V0_Color значение FLinearColor::White
1108   Записывает в Triangle.V0_UV значение { 0, 0 }
1109   Записывает в Triangle.V0_Pos значение { 5, 70 }
1110   Записывает в Triangle.V1_Color значение FLinearColor::White
1111   Записывает в Triangle.V1_UV значение { 0, 1 }
1112   Записывает в Triangle.V1_Pos значение { 25, 70 }
1113   Записывает в Triangle.V2_Color значение FLinearColor::White
1114   Записывает в Triangle.V2_UV значение { 1, 0 }
1115   Записывает в Triangle.V2_Pos значение { 5, 90 }
1118   Вызывает SlateIM::Canvas::DrawTriangles(TriangleTexture, TextureTriangles)
1120   Объявляет — UMaterial* TriangleMaterial = TSoftObjectPtr<UMaterial>(FSoftObjectPath(TEXT("/Script/Engine.Material'/Engine/EngineMaterials/ColorGradingWheel.ColorGradingWheel'"))).LoadSynchronous();
1122   Объявляет — TSharedRef<TArray<FCanvasUVTri>> MaterialTriangles = MakeShared<TArray<FCanvasUVTri>>();
1124   Объявляет — FCanvasUVTri& Triangle = MaterialTriangles->AddDefaulted_GetRef();
1125   Записывает в Triangle.V0_Color значение FLinearColor::White
1126   Записывает в Triangle.V0_UV значение { 0, 0 }
1127   Записывает в Triangle.V0_Pos значение { 75, 70 }
1128   Записывает в Triangle.V1_Color значение FLinearColor::White
1129   Записывает в Triangle.V1_UV значение { 1, 0 }
1130   Записывает в Triangle.V1_Pos значение { 95, 70 }
1131   Записывает в Triangle.V2_Color значение FLinearColor::White
1132   Записывает в Triangle.V2_UV значение { 1, 1 }
1133   Записывает в Triangle.V2_Pos значение { 95, 90 }
1136   Вызывает SlateIM::Canvas::DrawMaterialTriangles(TriangleMaterial, MaterialTriangles)
1138   Вызывает SlateIM::Canvas::EndCanvas()
1141 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-327202"></a>

## FSlateIMTestWidget::DrawInputs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1144 · function

```
void FSlateIMTestWidget::DrawInputs()
```

AST · строки 1144–1269

```
1146 Вызывает SCOPED_NAMED_EVENT_TEXT("Inputs", FColorList::Goldenrod)
1147 Вызывает SlateIM::HAlign(HAlign_Center)
1148 Вызывает SlateIM::BeginHorizontalStack()
1150 Вызывает SlateIM::BeginVerticalStack()
1151 Вызывает SlateIM::BeginHorizontalStack()
1152 Вызывает SlateIM::Spacer(FVector2D(50, 50))
1154 Записывает в WBrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::W))
1155 Вызывает SlateIM::MinWidth(50.f)
1156 Вызывает SlateIM::MinHeight(50.f)
1157 Вызывает SlateIM::MaxWidth(50.f)
1158 Вызывает SlateIM::MaxHeight(50.f)
1159 Вызывает SlateIM::BeginBorder(&WBrush)
1160 Вызывает SlateIM::HAlign(HAlign_Center)
1161 Вызывает SlateIM::VAlign(VAlign_Center)
1162 Вызывает SlateIM::Text(TEXT("W"), {.Color = FLinearColor::White})
1163 Вызывает SlateIM::EndBorder()
1165 Вызывает SlateIM::Spacer(FVector2D(50, 50))
1166 Вызывает SlateIM::EndHorizontalStack()
1167 Вызывает SlateIM::BeginHorizontalStack()
1169 Записывает в ABrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::A))
1170 Вызывает SlateIM::MinWidth(50.f)
1171 Вызывает SlateIM::MinHeight(50.f)
1172 Вызывает SlateIM::MaxWidth(50.f)
1173 Вызывает SlateIM::MaxHeight(50.f)
1174 Вызывает SlateIM::BeginBorder(&ABrush)
1175 Вызывает SlateIM::HAlign(HAlign_Center)
1176 Вызывает SlateIM::VAlign(VAlign_Center)
1177 Вызывает SlateIM::Text(TEXT("A"), {.Color = FLinearColor::White})
1178 Вызывает SlateIM::EndBorder()
1181 Записывает в SBrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::S))
1182 Вызывает SlateIM::MinWidth(50.f)
1183 Вызывает SlateIM::MinHeight(50.f)
1184 Вызывает SlateIM::MaxWidth(50.f)
1185 Вызывает SlateIM::MaxHeight(50.f)
1186 Вызывает SlateIM::BeginBorder(&SBrush)
1187 Вызывает SlateIM::HAlign(HAlign_Center)
1188 Вызывает SlateIM::VAlign(VAlign_Center)
1189 Вызывает SlateIM::Text(TEXT("S"), {.Color = FLinearColor::White})
1190 Вызывает SlateIM::EndBorder()
1193 Записывает в DBrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::D))
1194 Вызывает SlateIM::MinWidth(50.f)
1195 Вызывает SlateIM::MinHeight(50.f)
1196 Вызывает SlateIM::MaxWidth(50.f)
1197 Вызывает SlateIM::MaxHeight(50.f)
1198 Вызывает SlateIM::BeginBorder(&DBrush)
1199 Вызывает SlateIM::HAlign(HAlign_Center)
1200 Вызывает SlateIM::VAlign(VAlign_Center)
1201 Вызывает SlateIM::Text(TEXT("D"), {.Color = FLinearColor::White})
1202 Вызывает SlateIM::EndBorder()
1204 Вызывает SlateIM::EndHorizontalStack()
1205 Вызывает SlateIM::EndVerticalStack()
1209 Вызывает SlateIM::BeginVerticalStack()
1210 Вызывает SlateIM::Text(TEXT("Mouse X-value"))
1211 Объявляет — const float NormalizedAnalogXValue = (1.f + (SlateIM::GetKeyAnalogValue(EKeys::MouseX) / 100.f)) * 0.5f;
1212 Вызывает SlateIM::VAlign(VAlign_Center)
1213 Вызывает SlateIM::ProgressBar(NormalizedAnalogXValue)
1215 Вызывает SlateIM::Fill()
1216 Вызывает SlateIM::Spacer(FVector2D(1.f, 1.f))
1218 Вызывает SlateIM::Text(TEXT("Mouse Y-value"))
1219 Объявляет — const float NormalizedAnalogYValue = (1.f + (SlateIM::GetKeyAnalogValue(EKeys::MouseY) / 100.f)) * 0.5f;
1220 Вызывает SlateIM::VAlign(VAlign_Center)
1221 Вызывает SlateIM::ProgressBar(NormalizedAnalogYValue)
1223 Вызывает SlateIM::BeginHorizontalStack()
1225 Записывает в LMBBrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::LeftMouseButton))
1226 Вызывает SlateIM::MinWidth(50.f)
1227 Вызывает SlateIM::MinHeight(50.f)
1228 Вызывает SlateIM::MaxWidth(50.f)
1229 Вызывает SlateIM::MaxHeight(50.f)
1230 Вызывает SlateIM::BeginBorder(&LMBBrush)
1231 Вызывает SlateIM::HAlign(HAlign_Center)
1232 Вызывает SlateIM::VAlign(VAlign_Center)
1233 Вызывает SlateIM::Text(TEXT("LMB"), {.Color = FLinearColor::White})
1234 Вызывает SlateIM::EndBorder()
1237 Записывает в RMBBrush значение FSlateColorBrush(SlateIM::Private::GetKeyStateColor(EKeys::RightMouseButton))
1238 Вызывает SlateIM::MinWidth(50.f)
1239 Вызывает SlateIM::MinHeight(50.f)
1240 Вызывает SlateIM::MaxWidth(50.f)
1241 Вызывает SlateIM::MaxHeight(50.f)
1242 Вызывает SlateIM::BeginBorder(&RMBBrush)
1243 Вызывает SlateIM::HAlign(HAlign_Center)
1244 Вызывает SlateIM::VAlign(VAlign_Center)
1245 Вызывает SlateIM::Text(TEXT("RMB"), {.Color = FLinearColor::White})
1246 Вызывает SlateIM::EndBorder()
1248 Вызывает SlateIM::EndHorizontalStack()
1249 Вызывает SlateIM::EndVerticalStack()
1253 Вызывает SlateIM::BeginVerticalStack()
1254 Вызывает SlateIM::Text(TEXT("Right Stick X-value"))
1255 Объявляет — const float NormalizedAnalogXValue = (1.f + SlateIM::GetKeyAnalogValue(EKeys::Gamepad_RightX)) * 0.5f;
1256 Вызывает SlateIM::VAlign(VAlign_Center)
1257 Вызывает SlateIM::ProgressBar(NormalizedAnalogXValue)
1259 Вызывает SlateIM::Fill()
1260 Вызывает SlateIM::Spacer(FVector2D(1.f, 1.f))
1262 Вызывает SlateIM::Text(TEXT("Right Stick Y-value"))
1263 Объявляет — const float NormalizedAnalogYValue = (1.f + SlateIM::GetKeyAnalogValue(EKeys::Gamepad_RightY)) * 0.5f;
1264 Вызывает SlateIM::VAlign(VAlign_Center)
1265 Вызывает SlateIM::ProgressBar(NormalizedAnalogYValue)
1266 Вызывает SlateIM::EndVerticalStack()
1268 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-327203"></a>

## FSlateIMTestWidget::DrawTabs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1271 · function

```
void FSlateIMTestWidget::DrawTabs()
```

AST · строки 1271–1421

```
1273 Вызывает SCOPED_NAMED_EVENT_TEXT("Tabs", FColorList::Goldenrod)
1275 Вызывает SlateIM::Text(TEXT("Splitters"))
1276 Вызывает SlateIM::HAlign(HAlign_Fill)
1277 Вызывает SlateIM::VAlign(VAlign_Fill)
1278 Вызывает SlateIM::Fill()
1279 Вызывает SlateIM::BeginTabGroup(TEXT("SlateIMTabTesting1"))
1281 Вызывает SlateIM::BeginTabSplitter(Orient_Horizontal)
1283 Вызывает SlateIM::TabSplitterSizeCoefficient(0.3f)
1284 Вызывает SlateIM::BeginTabStack()
1286 Если (SlateIM::BeginTab(TEXT("Left Tab"), {.TabIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Symbols.LeftArrow"))}))
1289   Вызывает SlateIM::HAlign(HAlign_Fill)
1290   Вызывает SlateIM::Text(TEXT("Left Tab taking up 30% of the horizontal space"))
1292 Вызывает SlateIM::EndTab()
1293 Если (SlateIM::BeginTab(TEXT("Right Tab"), {.TabIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Symbols.RightArrow"))}))
1296   Вызывает SlateIM::HAlign(HAlign_Fill)
1297   Вызывает SlateIM::Text(TEXT("Right Tab taking up 30% of the horizontal space"))
1299 Вызывает SlateIM::EndTab()
1301 Вызывает SlateIM::EndTabStack()
1303 Вызывает SlateIM::TabSplitterSizeCoefficient(0.7f)
1304 Вызывает SlateIM::BeginTabSplitter(Orient_Vertical)
1306 Вызывает SlateIM::TabSplitterSizeCoefficient(0.3f)
1307 Вызывает SlateIM::BeginTabStack()
1309 Если (SlateIM::BeginTab(TEXT("Tab 1")))
1312   Вызывает SlateIM::HAlign(HAlign_Fill)
1313   Вызывает SlateIM::Text(TEXT("Tab that takes up 30% of the vertical space"))
1315 Вызывает SlateIM::EndTab()
1317 Вызывает SlateIM::EndTabStack()
1319 Вызывает SlateIM::TabSplitterSizeCoefficient(0.7f)
1320 Вызывает SlateIM::BeginTabStack()
1322 Если (SlateIM::BeginTab(TEXT("Tab 2")))
1325   Вызывает SlateIM::HAlign(HAlign_Fill)
1326   Вызывает SlateIM::Text(TEXT("Tab that takes up 70% of the vertical space"))
1328 Вызывает SlateIM::EndTab()
1330 Вызывает SlateIM::EndTabStack()
1332 Вызывает SlateIM::EndTabSplitter()
1334 Вызывает SlateIM::EndTabSplitter()
1336 Вызывает SlateIM::EndTabGroup()
1338 Вызывает SlateIM::Spacer(FVector2D(1.f, 20.f))
1340 Вызывает SlateIM::Text(TEXT("Dynamic Tabs"))
1341 Вызывает SlateIM::BeginHorizontalStack()
1342 Если (SlateIM::Button(TEXT("Add Tab")))
1344   Вызывает SlateIM::ActivateTab(*FString::Printf(TEXT("DynamicTab%d"), DynamicTabCount))
1345   Операция — ++DynamicTabCount
1347 Если (SlateIM::Button(TEXT("Remove Tab")))
1349   Записывает в DynamicTabCount значение FMath::Max(0, DynamicTabCount - 1)
1351 Вызывает SlateIM::EndHorizontalStack()
1353 Вызывает SlateIM::HAlign(HAlign_Fill)
1354 Вызывает SlateIM::VAlign(VAlign_Fill)
1355 Вызывает SlateIM::Fill()
1356 Вызывает SlateIM::BeginTabGroup(TEXT("SlateIMTabTesting2"))
1358 Вызывает SlateIM::BeginTabStack()
1360 Цикл — for (int32 i = 0; i < DynamicTabCount; i++)
1362   Если (SlateIM::BeginTab(*FString::Printf(TEXT("DynamicTab%d"), i), {.TabTitle = FText::Format(INVTEXT("Tab {0}"), FText::AsNumber(i + 1))}))
1364     Вызывает SlateIM::Text(FString::Printf(TEXT("Tab %d Content"), i + 1))
1366   Вызывает SlateIM::EndTab()
1369 Вызывает SlateIM::EndTabStack()
1371 Вызывает SlateIM::EndTabGroup()
1373 Вызывает SlateIM::Spacer(FVector2D(1.f, 20.f))
1375 Вызывает SlateIM::Text(TEXT("Nested Tab Groups"))
1376 Вызывает SlateIM::HAlign(HAlign_Fill)
1377 Вызывает SlateIM::VAlign(VAlign_Fill)
1378 Вызывает SlateIM::Fill()
1379 Вызывает SlateIM::BeginTabGroup(TEXT("SlateIMTabTesting3"))
1380 Вызывает SlateIM::BeginTabStack()
1382 Если (SlateIM::BeginTab(TEXT("Tab 1")))
1384   Вызывает SlateIM::Text(TEXT("See Tab 2 for Nested Tabs"))
1386 Вызывает SlateIM::EndTab()
1388 Если (SlateIM::BeginTab(TEXT("Tab 2")))
1390   Вызывает SlateIM::Fill()
1391   Вызывает SlateIM::HAlign(HAlign_Fill)
1392   Вызывает SlateIM::BeginTabGroup(TEXT("SlateIMTabTestingNestedTabs"))
1393   Вызывает SlateIM::BeginTabStack()
1395   Если (SlateIM::BeginTab(TEXT("Nested Tab 1")))
1397     Вызывает SlateIM::Text(TEXT("Nested Tab 1 Content"))
1399   Вызывает SlateIM::EndTab()
1401   Если (SlateIM::BeginTab(TEXT("Nested Tab 2")))
1403     Вызывает SlateIM::Text(TEXT("Nested Tab 2 Content"))
1405   Вызывает SlateIM::EndTab()
1407   Если (SlateIM::BeginTab(TEXT("Nested Tab 3")))
1409     Вызывает SlateIM::Text(TEXT("Nested Tab 3 Content"))
1411   Вызывает SlateIM::EndTab()
1413   Вызывает SlateIM::EndTabStack()
1414   Вызывает SlateIM::EndTabGroup()
1416 Вызывает SlateIM::EndTab()
1418 Вызывает SlateIM::EndTabStack()
1419 Вызывает SlateIM::EndTabGroup()
```

<a id="sym-327204"></a>

## FSlateIMTestWidget::DrawFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1423 · function

```
void FSlateIMTestWidget::DrawFilter()
```

AST · строки 1423–1465

```
1425 Вызывает SCOPED_NAMED_EVENT_TEXT("Filter", FColorList::Goldenrod)
1426 Вызывает SlateIM::Fill()
1427 Вызывает SlateIM::HAlign(HAlign_Fill)
1428 Вызывает SlateIM::VAlign(VAlign_Fill)
1429 Вызывает SlateIM::Padding({ 5.f })
1430 Вызывает SlateIM::BeginVerticalStack()
1432 Объявляет — static TArray<FString> FruitList = { TEXT("Apple"), TEXT("Banana"), TEXT("Cherry"), TEXT("Dragonfruit"), TEXT("Elderberry"), TEXT("Fig"), TEXT("Grape"), TEXT("Honeydew"), TEXT("Kiwi"), TEXT("Lemon") };
1445 Если (!FilteredFruitList.IsSet())
1447   Записывает в FilteredFruitList значение FruitList
1451 Объявляет — bool bFruitListChanged = false;
1452 Если (SlateIM::TextFilter(FruitFilter, {.HintText = TEXT("Search fruits...")}))
1454   Записывает в FilteredFruitList значение FruitFilter.Filter(FruitList)
1455   Записывает в bFruitListChanged значение true
1459 Вызывает SlateIM::Fill()
1460 Вызывает SlateIM::HAlign(HAlign_Fill)
1461 Объявляет — int32 SelectedFruitIndex = INDEX_NONE;
1462 Вызывает SlateIM::SelectionList(FilteredFruitList.GetValue(), SelectedFruitIndex, {.bForceRefresh = bFruitListChanged})
1464 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-327205"></a>

## FSlateStyleBrowser::DrawWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1467 · function

```
void FSlateStyleBrowser::DrawWindow(float DeltaTime)
```

AST · строки 1467–1802

```
1469 Объявляет — static const TArray<FString> Options = { TEXT("Option 1"), TEXT("Option 2"), TEXT("Option 3") };
1470 Вызывает SlateIM::HAlign(HAlign_Fill)
1471 Вызывает SlateIM::VAlign(VAlign_Fill)
1472 Вызывает SlateIM::Fill()
1473 Вызывает SlateIM::BeginVerticalStack()
1474 Вызывает SlateIM::EditableText(SearchString, {.HintText = TEXT("Search Styles...")})
1476 Вызывает SlateIM::HAlign(HAlign_Fill)
1477 Вызывает SlateIM::VAlign(VAlign_Fill)
1478 Вызывает SlateIM::Fill()
1479 Вызывает SlateIM::BeginTable()
1480 Вызывает SlateIM::AddTableColumn(TEXT("Name"), {.Label = TEXT("Name")})
1481 Вызывает SlateIM::AddTableColumn(TEXT("Preview"), {.Label = TEXT("Preview")})
1482 Вызывает SlateIM::InitialTableColumnWidth(80.f)
1483 Вызывает SlateIM::AddTableColumn(TEXT("Button"), {.Label = TEXT("Button")})
1485 Объявляет — const auto& Style = static_cast<const SlateIM::Private::FExposedSlateStyle&>(FAppStyle::Get());
1486 Объявляет — const FString LowerCaseSearchString = SearchString.ToLower();
1488 Объявляет — auto DrawNameCell = [](const FName& Key) { if (SlateIM::NextTableCell()) { SlateIM::VAlign(VAlign_Center); SlateIM::Fill(); SlateIM::Text(Key.ToString()); } };
1498 Объявляет — auto DrawCopyCell = [](const FName& Key) { if (SlateIM::NextTableCell()) { SlateIM::SetToolTip(TEXT("Click to copy the style name to your clipboard")); SlateIM::HAlign(HAlign_Center); SlateIM::VAlign(VAlign_Center); SlateIM::Fill(); if (SlateIM::Button(TEXT("Copy"))) { FPlatformApplicationMisc::ClipboardCopy(*Key.ToString()); } } };
1515 Если (SlateIM::NextTableCell())
1517   Вызывает SlateIM::Text(TEXT("Brushes"))
1519 Вызывает SlateIM::NextTableCell()
1520 Вызывает SlateIM::NextTableCell()
1522 Если (SlateIM::BeginTableRowChildren())
1524   Перебор — for (const FName& BrushStyleKey : Style.GetBrushStyleKeys(LowerCaseSearchString))
1526     Если (const FSlateBrush* Brush = Style.GetBrush(BrushStyleKey))
1528       Вызывает DrawNameCell(BrushStyleKey)
1530       Если (SlateIM::NextTableCell())
1532         Вызывает SlateIM::HAlign(HAlign_Center)
1533         Вызывает SlateIM::VAlign(VAlign_Center)
1534         Вызывает SlateIM::Fill()
1535         Вызывает SlateIM::Image(Brush)
1538       Вызывает DrawCopyCell(BrushStyleKey)
1542 Вызывает SlateIM::EndTableRowChildren()
1547 Если (SlateIM::NextTableCell())
1549   Вызывает SlateIM::Text(TEXT("Text Block Styles"))
1551 Вызывает SlateIM::NextTableCell()
1552 Вызывает SlateIM::NextTableCell()
1553 Если (SlateIM::BeginTableRowChildren())
1555   Перебор — for (const TPair<FName, const FTextBlockStyle*>& WidgetStyle : Style.GetWidgetStyles<FTextBlockStyle>(LowerCaseSearchString))
1557     Вызывает DrawNameCell(WidgetStyle.Key)
1559     Если (SlateIM::NextTableCell())
1561       Вызывает SlateIM::HAlign(HAlign_Center)
1562       Вызывает SlateIM::VAlign(VAlign_Center)
1563       Вызывает SlateIM::Fill()
1564       Вызывает SlateIM::Text(TEXT("The quick brown fox jumps over the lazy dog."), {.Style = WidgetStyle.Value})
1567     Вызывает DrawCopyCell(WidgetStyle.Key)
1570 Вызывает SlateIM::EndTableRowChildren()
1575 Если (SlateIM::NextTableCell())
1577   Вызывает SlateIM::Text(TEXT("Editable Text Box Styles"))
1579 Вызывает SlateIM::NextTableCell()
1580 Вызывает SlateIM::NextTableCell()
1581 Если (SlateIM::BeginTableRowChildren())
1583   Перебор — for (const TPair<FName, const FEditableTextBoxStyle*>& WidgetStyle : Style.GetWidgetStyles<FEditableTextBoxStyle>(LowerCaseSearchString))
1585     Вызывает DrawNameCell(WidgetStyle.Key)
1587     Если (SlateIM::NextTableCell())
1589       Вызывает SlateIM::HAlign(HAlign_Center)
1590       Вызывает SlateIM::VAlign(VAlign_Center)
1591       Вызывает SlateIM::Fill()
1592       Вызывает SlateIM::EditableText(PreviewText, {.HintText = TEXT("Hint text..."), .Style = WidgetStyle.Value})
1595     Вызывает DrawCopyCell(WidgetStyle.Key)
1598 Вызывает SlateIM::EndTableRowChildren()
1603 Если (SlateIM::NextTableCell())
1605   Вызывает SlateIM::Text(TEXT("Button Styles"))
1607 Вызывает SlateIM::NextTableCell()
1608 Вызывает SlateIM::NextTableCell()
1609 Если (SlateIM::BeginTableRowChildren())
1611   Перебор — for (const TPair<FName, const FButtonStyle*>& WidgetStyle : Style.GetWidgetStyles<FButtonStyle>(LowerCaseSearchString))
1613     Вызывает DrawNameCell(WidgetStyle.Key)
1615     Если (SlateIM::NextTableCell())
1617       Вызывает SlateIM::HAlign(HAlign_Center)
1618       Вызывает SlateIM::VAlign(VAlign_Center)
1619       Вызывает SlateIM::Fill()
1620       Вызывает SlateIM::Button(TEXT("Click Me"), {.Style = WidgetStyle.Value})
1623     Вызывает DrawCopyCell(WidgetStyle.Key)
1626 Вызывает SlateIM::EndTableRowChildren()
1631 Если (SlateIM::NextTableCell())
1633   Вызывает SlateIM::Text(TEXT("SpinBox Styles"))
1635 Вызывает SlateIM::NextTableCell()
1636 Вызывает SlateIM::NextTableCell()
1637 Если (SlateIM::BeginTableRowChildren())
1639   Перебор — for (const TPair<FName, const FSpinBoxStyle*>& WidgetStyle : Style.GetWidgetStyles<FSpinBoxStyle>(LowerCaseSearchString))
1641     Вызывает DrawNameCell(WidgetStyle.Key)
1643     Если (SlateIM::NextTableCell())
1645       Вызывает SlateIM::HAlign(HAlign_Center)
1646       Вызывает SlateIM::VAlign(VAlign_Center)
1647       Вызывает SlateIM::Fill()
1648       Вызывает SlateIM::SpinBox(SpinBoxValue, {.Min = -100.f, .Max = 100.f, .Style = WidgetStyle.Value})
1651     Вызывает DrawCopyCell(WidgetStyle.Key)
1654 Вызывает SlateIM::EndTableRowChildren()
1659 Если (SlateIM::NextTableCell())
1661   Вызывает SlateIM::Text(TEXT("Slider Styles"))
1663 Вызывает SlateIM::NextTableCell()
1664 Вызывает SlateIM::NextTableCell()
1665 Если (SlateIM::BeginTableRowChildren())
1667   Перебор — for (const TPair<FName, const FSliderStyle*>& WidgetStyle : Style.GetWidgetStyles<FSliderStyle>(LowerCaseSearchString))
1669     Вызывает DrawNameCell(WidgetStyle.Key)
1671     Если (SlateIM::NextTableCell())
1673       Вызывает SlateIM::HAlign(HAlign_Center)
1674       Вызывает SlateIM::VAlign(VAlign_Center)
1675       Вызывает SlateIM::Fill()
1676       Вызывает SlateIM::Slider(SliderValue, {.Max = 100.f, .Step = 0.1f, .Style = WidgetStyle.Value})
1679     Вызывает DrawCopyCell(WidgetStyle.Key)
1682 Вызывает SlateIM::EndTableRowChildren()
1687 Если (SlateIM::NextTableCell())
1689   Вызывает SlateIM::Text(TEXT("Progress Bar Styles"))
1691 Вызывает SlateIM::NextTableCell()
1692 Вызывает SlateIM::NextTableCell()
1693 Если (SlateIM::BeginTableRowChildren())
1695   Перебор — for (const TPair<FName, const FProgressBarStyle*>& WidgetStyle : Style.GetWidgetStyles<FProgressBarStyle>(LowerCaseSearchString))
1697     Вызывает DrawNameCell(WidgetStyle.Key)
1699     Если (SlateIM::NextTableCell())
1701       Вызывает SlateIM::HAlign(HAlign_Center)
1702       Вызывает SlateIM::VAlign(VAlign_Center)
1703       Вызывает SlateIM::Fill()
1704       Вызывает SlateIM::ProgressBar(SliderValue / 100.f, {.Style = WidgetStyle.Value})
1707     Вызывает DrawCopyCell(WidgetStyle.Key)
1710 Вызывает SlateIM::EndTableRowChildren()
1715 Если (SlateIM::NextTableCell())
1717   Вызывает SlateIM::Text(TEXT("Combo Box Styles"))
1719 Вызывает SlateIM::NextTableCell()
1720 Вызывает SlateIM::NextTableCell()
1721 Если (SlateIM::BeginTableRowChildren())
1723   Перебор — for (const TPair<FName, const FComboBoxStyle*>& WidgetStyle : Style.GetWidgetStyles<FComboBoxStyle>(LowerCaseSearchString))
1725     Вызывает DrawNameCell(WidgetStyle.Key)
1727     Если (SlateIM::NextTableCell())
1729       Вызывает SlateIM::HAlign(HAlign_Center)
1730       Вызывает SlateIM::VAlign(VAlign_Center)
1731       Вызывает SlateIM::Fill()
1732       Вызывает SlateIM::ComboBox(Options, SelectedComboIndex, {.Style = WidgetStyle.Value})
1735     Вызывает DrawCopyCell(WidgetStyle.Key)
1738 Вызывает SlateIM::EndTableRowChildren()
1743 Если (SlateIM::NextTableCell())
1745   Вызывает SlateIM::Text(TEXT("Table View Styles"))
1747 Вызывает SlateIM::NextTableCell()
1748 Вызывает SlateIM::NextTableCell()
1749 Если (SlateIM::BeginTableRowChildren())
1751   Перебор — for (const TPair<FName, const FTableViewStyle*>& WidgetStyle : Style.GetWidgetStyles<FTableViewStyle>(LowerCaseSearchString))
1753     Вызывает DrawNameCell(WidgetStyle.Key)
1755     Если (SlateIM::NextTableCell())
1757       Вызывает SlateIM::HAlign(HAlign_Center)
1758       Вызывает SlateIM::VAlign(VAlign_Center)
1759       Вызывает SlateIM::Fill()
1760       Вызывает SlateIM::BeginHorizontalStack()
1762       Вызывает SlateIM::HAlign(HAlign_Center)
1763       Вызывает SlateIM::VAlign(VAlign_Top)
1764       Вызывает SlateIM::Fill()
1765       Вызывает SlateIM::SelectionList(Options, SelectedListIndex, {.Style = WidgetStyle.Value})
1767       Вызывает SlateIM::HAlign(HAlign_Center)
1768       Вызывает SlateIM::VAlign(VAlign_Top)
1769       Вызывает SlateIM::Fill()
1770       Вызывает SlateIM::BeginTable({.Style = WidgetStyle.Value})
1771       Вызывает SlateIM::AddTableColumn(TEXT("Column 1"), {.Label = TEXT("Column 1")})
1772       Вызывает SlateIM::AddTableColumn(TEXT("Column 2"), {.Label = TEXT("Column 2")})
1773       Вызывает SlateIM::NextTableCell()
1774       Вызывает SlateIM::Text(TEXT("Cell 1"))
1775       Вызывает SlateIM::NextTableCell()
1776       Вызывает SlateIM::Text(TEXT("Cell 2"))
1777       Вызывает SlateIM::NextTableCell()
1778       Вызывает SlateIM::Text(TEXT("Cell 3"))
1779       Вызывает SlateIM::NextTableCell()
1780       Вызывает SlateIM::Text(TEXT("Cell 4"))
1781       Если (SlateIM::BeginTableRowChildren())
1783         Вызывает SlateIM::NextTableCell()
1784         Вызывает SlateIM::Text(TEXT("Cell 5"))
1785         Вызывает SlateIM::NextTableCell()
1786         Вызывает SlateIM::Text(TEXT("Cell 6"))
1788       Вызывает SlateIM::EndTableRowChildren()
1789       Вызывает SlateIM::EndTable()
1791       Вызывает SlateIM::EndHorizontalStack()
1794     Вызывает DrawCopyCell(WidgetStyle.Key)
1797 Вызывает SlateIM::EndTableRowChildren()
1800 Вызывает SlateIM::EndTable()
1801 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-327206"></a>

## FSlateStyleBrowser::DrawWindow::__anon3a2b4db30402

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1489 · function

```
FSlateStyleBrowser::DrawWindow::__anon3a2b4db30402(const FName& Key)
```

Лямбда AST · строки 1489–1496

```
1488 Захват лямбды — []
1490 Если (SlateIM::NextTableCell())
1492   Вызывает SlateIM::VAlign(VAlign_Center)
1493   Вызывает SlateIM::Fill()
1494   Вызывает SlateIM::Text(Key.ToString())
```

<a id="sym-327207"></a>

## FSlateStyleBrowser::DrawWindow::__anon3a2b4db30502

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1499 · function

```
FSlateStyleBrowser::DrawWindow::__anon3a2b4db30502(const FName& Key)
```

Лямбда AST · строки 1499–1511

```
1498 Захват лямбды — []
1500 Если (SlateIM::NextTableCell())
1502   Вызывает SlateIM::SetToolTip(TEXT("Click to copy the style name to your clipboard"))
1503   Вызывает SlateIM::HAlign(HAlign_Center)
1504   Вызывает SlateIM::VAlign(VAlign_Center)
1505   Вызывает SlateIM::Fill()
1506   Если (SlateIM::Button(TEXT("Copy")))
1508     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Key.ToString())
```

<a id="sym-327208"></a>

## FSlateIMTestWindowWidget::DrawWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1804 · function

```
void FSlateIMTestWindowWidget::DrawWindow(float DeltaTime)
```

Передаёт управление TestWidget.Draw без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1804–1807

```
1806 Вызывает TestWidget.Draw()
```

<a id="sym-327209"></a>

## FSlateIMTestNomadTabWidget::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1809 · function

```
void FSlateIMTestNomadTabWidget::DrawContent(float DeltaTime)
```

Передаёт управление TestWidget.Draw без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1809–1812

```
1811 Вызывает TestWidget.Draw()
```

<a id="sym-327210"></a>

## FSlateIMTestViewportWidget::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.cpp, строка 1815 · function

```
void FSlateIMTestViewportWidget::DrawWidget(float DeltaTime)
```

AST · строки 1815–1839

```
1817 Если (GEngine && GEngine->GameViewport)
1819   Если (SlateIM::BeginViewportRoot("SlateIMTestSuiteViewport", GEngine->GameViewport, {.Layout = Layout}))
1821     Вызывает TestWidget.Draw()
1823   Вызывает SlateIM::EndRoot()
1825 Ветка препроцессора — #if WITH_EDITOR
1826   Вложенное определение — else if (GCurrentLevelEditingViewportClient)
```

<a id="sym-327211"></a>

## FSlateIMTestWidget::Draw

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 17 · prototype

```
void FSlateIMTestWidget::Draw()
```

[Разбор связанной реализации](symbols-0328.md#sym-327196)

<a id="sym-327212"></a>

## FSlateIMTestWidget::DrawBasics

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 18 · prototype

```
void FSlateIMTestWidget::DrawBasics()
```

[Разбор связанной реализации](symbols-0328.md#sym-327197)

<a id="sym-327213"></a>

## FSlateIMTestWidget::DrawTables

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 19 · prototype

```
void FSlateIMTestWidget::DrawTables()
```

[Разбор связанной реализации](symbols-0328.md#sym-327198)

<a id="sym-327214"></a>

## FSlateIMTestWidget::DrawGraphs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 20 · prototype

```
void FSlateIMTestWidget::DrawGraphs()
```

[Разбор связанной реализации](symbols-0328.md#sym-327201)

<a id="sym-327215"></a>

## FSlateIMTestWidget::DrawInputs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 21 · prototype

```
void FSlateIMTestWidget::DrawInputs()
```

[Разбор связанной реализации](symbols-0328.md#sym-327202)

<a id="sym-327216"></a>

## FSlateIMTestWidget::DrawTabs

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 22 · prototype

```
void FSlateIMTestWidget::DrawTabs()
```

[Разбор связанной реализации](symbols-0328.md#sym-327203)

<a id="sym-327217"></a>

## FSlateIMTestWidget::DrawFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 23 · prototype

```
void FSlateIMTestWidget::DrawFilter()
```

[Разбор связанной реализации](symbols-0328.md#sym-327204)

<a id="sym-327218"></a>

## FSlateStyleBrowser::FSlateStyleBrowser

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 79 · function

```
FSlateStyleBrowser::FSlateStyleBrowser()
```

AST · строки 79–81

```
80 Инициализирует — : FSlateIMWindowBase(TEXT("SlateIM Style Browser"), FVector2f(1000, 500), /* Always On Top */ false, TEXT("SlateIM.ToggleSlateStyleBrowser"), TEXT("Opens a window that previews available slate styles"))
81 Пустое тело функции.
```

<a id="sym-327219"></a>

## FSlateStyleBrowser::DrawWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 83 · prototype

```
void FSlateStyleBrowser::DrawWindow(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327205)

<a id="sym-327220"></a>

## FSlateIMTestWindowWidget::FSlateIMTestWindowWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 97 · function

```
FSlateIMTestWindowWidget::FSlateIMTestWindowWidget(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 97–99

```
98 Инициализирует — : FSlateIMWindowBase(TEXT("SlateIM Test Suite"), FVector2f(700, 900), /* Always On Top */ false, Command, CommandHelp)
99 Пустое тело функции.
```

<a id="sym-327221"></a>

## FSlateIMTestWindowWidget::DrawWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 101 · prototype

```
void FSlateIMTestWindowWidget::DrawWindow(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327208)

<a id="sym-327222"></a>

## FSlateIMTestNomadTabWidget::FSlateIMTestNomadTabWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 110 · function

```
FSlateIMTestNomadTabWidget::FSlateIMTestNomadTabWidget(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 110–112

```
111 Инициализирует — : FSlateIMNomadTabBase(TEXT("SlateIM Test Suite"), Command, CommandHelp)
112 Пустое тело функции.
```

<a id="sym-327223"></a>

## FSlateIMTestNomadTabWidget::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 114 · prototype

```
void FSlateIMTestNomadTabWidget::DrawContent(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327209)

<a id="sym-327224"></a>

## FSlateIMTestViewportWidget::FSlateIMTestViewportWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 124 · function

```
FSlateIMTestViewportWidget::FSlateIMTestViewportWidget(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 124–130

```
125 Инициализирует — : FSlateIMWidgetWithCommandBase(Command, CommandHelp)
127 Записывает в Layout.Anchors значение FAnchors(0.5f, 0)
128 Записывает в Layout.Alignment значение FVector2f(0.5f, 0)
129 Записывает в Layout.Size значение FVector2f(700, 900)
```

<a id="sym-327225"></a>

## FSlateIMTestViewportWidget::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMExamples.h, строка 132 · prototype

```
void FSlateIMTestViewportWidget::DrawWidget(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327210)

<a id="sym-327226"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSlateIM,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-327227"></a>

## SlateIM::FRootNode::FRootNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 17 · function

```
SlateIM::FRootNode::FRootNode(FName InRootName,TSharedPtr<ISlateIMRoot> InRootWidget,bool InRootState)
```

AST · строки 17–22

```
18 Инициализирует — : RootContainer(nullptr) , RootWidget(InRootWidget) , RootName(InRootName) , RootState(InRootState)
22 Пустое тело функции.
```

<a id="sym-327228"></a>

## SlateIM::FRootNode::GetWidgetHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 24 · function

```
FWidgetHash SlateIM::FRootNode::GetWidgetHash() const
```

AST · строки 24–27

```
26 Возвращает WidgetTreeDataHash.Num() > CurrentWidgetIndex ? WidgetTreeDataHash[CurrentWidgetIndex] : FWidgetHash()
```

<a id="sym-327229"></a>

## SlateIM::FRootNode::SetDataHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 29 · function

```
void SlateIM::FRootNode::SetDataHash(FXxHash64 InDataHash)
```

AST · строки 29–41

```
31 Вызывает UE_LOGF(LogSlateIM, Verbose, "SetDataHash - CurrentWidgetIndex [%d] | WidgetTreeDataHash.Num() [%d]", CurrentWidgetIndex, WidgetTreeDataHash.Num())
32 Если (WidgetTreeDataHash.Num() <= CurrentWidgetIndex)
34   Вызывает WidgetTreeDataHash.Emplace(FXxHash64(), InDataHash)
35   Вызывает check(WidgetTreeDataHash.Num() - 1 == CurrentWidgetIndex)
37 Иначе
39   Записывает в WidgetTreeDataHash[CurrentWidgetIndex].DataHash значение InDataHash
```

<a id="sym-327230"></a>

## SlateIM::FRootNode::SetAlignmentHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 43 · function

```
void SlateIM::FRootNode::SetAlignmentHash(FXxHash64 AlignmentHash)
```

AST · строки 43–55

```
45 Вызывает UE_LOGF(LogSlateIM, Verbose, "SetAlignmentHash - CurrentWidgetIndex [%d] | WidgetTreeDataHash.Num() [%d]", CurrentWidgetIndex, WidgetTreeDataHash.Num())
46 Если (WidgetTreeDataHash.Num() <= CurrentWidgetIndex)
48   Вызывает WidgetTreeDataHash.Emplace(AlignmentHash, FXxHash64())
49   Вызывает ensure(WidgetTreeDataHash.Num() - 1 == CurrentWidgetIndex)
51 Иначе
53   Записывает в WidgetTreeDataHash[CurrentWidgetIndex].AlignmentHash значение AlignmentHash
```

<a id="sym-327231"></a>

## SlateIM::FRootNode::SetNextToolTip

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 57 · function

```
void SlateIM::FRootNode::SetNextToolTip(const FStringView & InNextToolTip)
```

AST · строки 57–67

```
59 Если (!InNextToolTip.IsEmpty())
61   Записывает в CurrentToolTip значение InNextToolTip
63 Иначе
65   Вызывает CurrentToolTip.Empty()
```

<a id="sym-327232"></a>

## SlateIM::FRootNode::ActivateTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 69 · function

```
void SlateIM::FRootNode::ActivateTab()
```

AST · строки 69–88

```
71 Если (!TabsToActivate.IsEmpty())
73   Перебор — for (const FName& TabId : TabsToActivate)
75     Если (const TWeakPtr<SImTab>* WeakTabPtr = Tabs.Find(TabId))
77       Если (TSharedPtr<SImTab> Tab = WeakTabPtr->Pin())
79         Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
84   Вызывает TabsToActivate.Empty()
87 Вызывает Tabs.Empty()
```

<a id="sym-327233"></a>

## SlateIM::FSlateIMManager::Initialize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 92 · function

```
void SlateIM::FSlateIMManager::Initialize()
```

AST · строки 92–98

```
94 Если (FSlateApplication::IsInitialized() && !Instance)
96   Записывает в Instance значение MakeUnique<FSlateIMManager>()
```

<a id="sym-327234"></a>

## SlateIM::FSlateIMManager::Get

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 100 · function

```
FSlateIMManager & SlateIM::FSlateIMManager::Get()
```

Границы Ctags · строки 100–105

```
102 Вызывает check(Instance.IsValid())
104 Возвращает *Instance
```

<a id="sym-327235"></a>

## SlateIM::FSlateIMManager::FSlateIMManager

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 107 · function

```
SlateIM::FSlateIMManager::FSlateIMManager()
```

Границы Ctags · строки 107–121

```
116 Если (FSlateApplication::IsInitialized())
118   Вызывает FSlateApplication::Get().OnPostTick().AddRaw(this, &FSlateIMManager::Tick)
119   Вызывает FSlateApplication::Get().OnPreShutdown().AddRaw(this, &FSlateIMManager::OnSlateShutdown)
```

<a id="sym-327236"></a>

## SlateIM::FSlateIMManager::~FSlateIMManager

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 123 · function

```
SlateIM::FSlateIMManager::~FSlateIMManager()
```

AST · строки 123–130

```
125 Если (FSlateApplication::IsInitialized())
127   Вызывает FSlateApplication::Get().OnPreShutdown().RemoveAll(this)
128   Вызывает FSlateApplication::Get().OnPostTick().RemoveAll(this)
```

<a id="sym-327237"></a>

## SlateIM::FSlateIMManager::AddRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 132 · function

```
FRootNode & SlateIM::FSlateIMManager::AddRoot(const FName WindowId,TSharedPtr<ISlateIMRoot> NewRoot)
```

Границы Ctags · строки 132–135

```
134 Возвращает RootMap.Emplace(WindowId, FRootNode(WindowId, NewRoot, true))
```

<a id="sym-327238"></a>

## SlateIM::FSlateIMManager::BeginRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 137 · function

```
void SlateIM::FSlateIMManager::BeginRoot(FName RootName)
```

AST · строки 137–167

```
139 Если (!CanUpdateSlateIM())
141   Завершает вызов без значения
144 Вызывает FPlatformMisc::BeginNamedEvent(FColorList::Goldenrod, *RootName.ToString())
145 Вызывает TRACE_CPUPROFILER_EVENT_MANUAL_START(RootName)
147 Вызывает checkf(CurrentRoot == nullptr, TEXT("Cannot begin an new SlateIM root while one is already being built. Call SlateIM::EndRoot() to end current root and begin a new one"))
149 Вызывает check(MemMark == nullptr)
151 Записывает в MemMark значение MakeUnique<FMemMark>(FMemStack::Get())
153 Записывает в CurrentRoot значение &RootMap.FindChecked(RootName)
154 Записывает в CurrentRoot->LastAccessTime значение FApp::GetCurrentTime()
156 Записывает в CurrentRoot->bCurrentEnabledState значение true
157 Записывает в CurrentRoot->bActivatedThisFrame значение true
158 Вызывает CurrentRoot->CurrentContainerStack.Reset()
159 Вызывает CurrentRoot->CurrentMenuAnchorStack.Reset()
161 Записывает в CurrentRoot->CurrentWidgetIndex значение 0
163 Если (CurrentRoot->RootContainer.IsValid())
165   Вызывает CurrentRoot->CurrentContainerStack.Push(CurrentRoot->RootContainer)
```

<a id="sym-327239"></a>

## SlateIM::FSlateIMManager::EndRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 169 · function

```
void SlateIM::FSlateIMManager::EndRoot()
```

AST · строки 169–202

```
171 Если (!CanUpdateSlateIM())
173   Завершает вызов без значения
176 Вызывает checkf(CurrentRoot != nullptr, TEXT("Called SlateIM::EndRoot() without an active root"))
178 Если (CurrentRoot->CurrentContainerStack.Num() > 0)
181   Вызывает RemoveUnusedChildren(CurrentRoot->CurrentContainerStack.Top())
184 Вызывает CurrentRoot->CurrentContainerStack.Reset()
185 Вызывает CurrentRoot->CurrentMenuAnchorStack.Reset()
187 Объявляет — const int32 FirstUnusedIndex = CurrentRoot->CurrentWidgetIndex + 1;
188 Если (FirstUnusedIndex < CurrentRoot->WidgetTreeDataHash.Num())
190   Вызывает CurrentRoot->WidgetTreeDataHash.RemoveAt(FirstUnusedIndex, CurrentRoot->WidgetTreeDataHash.Num() - FirstUnusedIndex, EAllowShrinking::No)
193 Вызывает CurrentRoot->ActivateTab()
195 Записывает в CurrentRoot->CurrentWidgetIndex значение 0
196 Записывает в CurrentRoot значение nullptr
198 Вызывает MemMark.Reset()
200 Вызывает TRACE_CPUPROFILER_EVENT_MANUAL_END()
201 Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-327240"></a>

## SlateIM::FSlateIMManager::PushContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 204 · function

```
void SlateIM::FSlateIMManager::PushContainer(FContainerNode && Node)
```

Передаёт управление CurrentRoot->CurrentContainerStack.Push с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 204–208

```
207 Вызывает CurrentRoot->CurrentContainerStack.Push(Node)
```

<a id="sym-327241"></a>

## SlateIM::FSlateIMManager::GetCurrentContainerNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 210 · function

```
const FContainerNode * SlateIM::FSlateIMManager::GetCurrentContainerNode() const
```

AST · строки 210–213

```
212 Возвращает CurrentRoot->CurrentContainerStack.IsEmpty() ? nullptr : &CurrentRoot->CurrentContainerStack.Top()
```

<a id="sym-327242"></a>

## SlateIM::FSlateIMManager::PushMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 215 · function

```
void SlateIM::FSlateIMManager::PushMenuRoot(TSharedPtr<SImContextMenuAnchor> & MenuRoot)
```

AST · строки 215–219

```
217 Вызывает MenuRoot->Begin()
218 Вызывает CurrentRoot->CurrentMenuAnchorStack.Push(MenuRoot)
```

<a id="sym-327243"></a>

## SlateIM::FSlateIMManager::PopMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 221 · function

```
void SlateIM::FSlateIMManager::PopMenuRoot()
```

AST · строки 221–225

```
223 Объявляет — TSharedPtr<SImContextMenuAnchor> MenuRoot = CurrentRoot->CurrentMenuAnchorStack.Pop(EAllowShrinking::No);
224 Вызывает MenuRoot->End()
```

<a id="sym-327244"></a>

## SlateIM::FSlateIMManager::GetCurrentMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 227 · function

```
TSharedPtr<SImContextMenuAnchor> SlateIM::FSlateIMManager::GetCurrentMenuRoot() const
```

AST · строки 227–230

```
229 Возвращает CurrentRoot->CurrentMenuAnchorStack.Num() ? CurrentRoot->CurrentMenuAnchorStack.Top() : nullptr
```

<a id="sym-327245"></a>

## SlateIM::FSlateIMManager::BeginCustomWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 232 · function

```
TSharedPtr<SWidget> SlateIM::FSlateIMManager::BeginCustomWidget(TSharedPtr<SWidget> ExpectedWidget)
```

AST · строки 232–245

```
234 Записывает в bBuildingImmediateModeWidgets значение true
236 Вызывает EnsureCurrentContainerNode()
237 Вызывает AdvanceToNextWidget()
239 Если (GetCurrentChild().GetWidget() == ExpectedWidget)
241   Возвращает ExpectedWidget
244 Возвращает nullptr
```

<a id="sym-327246"></a>

## SlateIM::FSlateIMManager::EndWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 247 · function

```
void SlateIM::FSlateIMManager::EndWidget(bool bResetAlignmentData)
```

AST · строки 247–255

```
249 Записывает в bBuildingImmediateModeWidgets значение false
251 Если (bResetAlignmentData)
253   Вызывает ResetAlignmentData()
```

<a id="sym-327247"></a>

## SlateIM::FSlateIMManager::EnsureCurrentContainerNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 257 · function

```
void SlateIM::FSlateIMManager::EnsureCurrentContainerNode()
```

AST · строки 257–277

```
259 Вызывает check(CurrentRoot != nullptr)
262 Если (CurrentRoot->CurrentContainerStack.Num() == 0 && !CurrentRoot->RootContainer.IsValid())
264   Вызывает UE_LOGF(LogSlateIM, Log, "Adding default root container")
265   Объявляет — TSharedRef<SImStackBox> VerticalBox = SNew(SImStackBox).Orientation(Orient_Vertical);
267   Объявляет — const FSlateIMSlotData AlignmentData(FMargin(0), HAlign_Fill, VAlign_Fill, false, 0, 0, 0, 0);
269   Вызывает CurrentRoot->RootWidget->UpdateChild(VerticalBox, AlignmentData)
271   Вызывает CurrentRoot->SetAlignmentHash(AlignmentData.Hash)
273   Записывает в CurrentRoot->RootContainer значение FContainerNode(VerticalBox)
275   Вызывает CurrentRoot->CurrentContainerStack.Push(CurrentRoot->RootContainer)
```

<a id="sym-327248"></a>

## SlateIM::FSlateIMManager::GetCurrentChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 279 · function

```
FSlateIMChild SlateIM::FSlateIMManager::GetCurrentChild() const
```

AST · строки 279–286

```
281 Вызывает check(CurrentRoot->CurrentContainerStack.Num())
283 Объявляет — const FContainerNode& CurrentContainer = CurrentRoot->CurrentContainerStack.Top();
285 Возвращает ensure(CurrentContainer.Widget) ? CurrentContainer.Widget->GetChild(CurrentContainer.LastUsedChildIndex) : nullptr
```

<a id="sym-327249"></a>

## SlateIM::FSlateIMManager::GetCurrentChildAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 288 · function

```
TSharedPtr<SWidget> SlateIM::FSlateIMManager::GetCurrentChildAsWidget() const
```

AST · строки 288–302

```
290 Объявляет — FSlateIMChild CurrentChild = GetCurrentChild();
291 Объявляет — TSharedPtr<SWidget> ChildWidget = CurrentChild.GetWidget();
293 Если (!ChildWidget)
295   Если (TSharedPtr<ISlateIMChild> Child = CurrentChild.GetChild())
297     Записывает в ChildWidget значение Child->GetAsWidget()
301 Возвращает ChildWidget
```

<a id="sym-327250"></a>

## SlateIM::FSlateIMManager::GetCurrentRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 304 · function

```
const FRootNode & SlateIM::FSlateIMManager::GetCurrentRoot() const
```

Границы Ctags · строки 304–308

```
306 Вызывает check(CurrentRoot != nullptr)
307 Возвращает *CurrentRoot
```

<a id="sym-327251"></a>

## SlateIM::FSlateIMManager::GetMutableCurrentRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 310 · function

```
FRootNode & SlateIM::FSlateIMManager::GetMutableCurrentRoot()
```

Границы Ctags · строки 310–314

```
312 Вызывает check(CurrentRoot != nullptr)
313 Возвращает *CurrentRoot
```

<a id="sym-327252"></a>

## SlateIM::FSlateIMManager::UpdateCurrentChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 316 · function

```
void SlateIM::FSlateIMManager::UpdateCurrentChild(FSlateIMChild Child,const FSlateIMSlotData & AlignmentData)
```

AST · строки 316–324

```
318 Объявляет — FContainerNode& CurrentContainer = CurrentRoot->CurrentContainerStack.Top();
319 Вызывает CurrentRoot->SetAlignmentHash(AlignmentData.Hash)
321 Вызывает check(CurrentContainer.Widget)
322 Вызывает UE_LOGF(LogSlateIM, Verbose, "Updating Container: [%ls] Child: [%d]", *CurrentContainer.Widget->GetDebugName(), CurrentContainer.LastUsedChildIndex)
323 Вызывает CurrentContainer.Widget->UpdateChild(Child, CurrentContainer.LastUsedChildIndex, AlignmentData)
```

<a id="sym-327253"></a>

## SlateIM::FSlateIMManager::AdvanceToNextWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 326 · function

```
void SlateIM::FSlateIMManager::AdvanceToNextWidget()
```

AST · строки 326–330

```
328 Операция — ++CurrentRoot->CurrentWidgetIndex
329 Операция — ++CurrentRoot->CurrentContainerStack.Top().LastUsedChildIndex
```

<a id="sym-327254"></a>

## SlateIM::FSlateIMManager::ActivateWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 332 · function

```
void SlateIM::FSlateIMManager::ActivateWidget(const TSharedPtr<FSlateIMWidgetActivationMetadata> & ActivationData)
```

AST · строки 332–345

```
334 Если (ActivationData.IsValid())
338   Если (!bBuildingImmediateModeWidgets)
340     Объявляет — FWidgetActivation WidgetActivation = FWidgetActivation{ ActivationData->RootName, ActivationData->ContainerIndex, ActivationData->WidgetIndex };
341     Вызывает UE_LOGF(LogSlateIM, Verbose, "ActivateWidget | Root: [%ls] | Container [%d] | Widget [%d]", *WidgetActivation.RootName.ToString(), WidgetActivation.ContainerIndex, WidgetActivation.WidgetIndex)
342     Вызывает ActivatedWidgets.Add(MoveTemp(WidgetActivation))
```

<a id="sym-327255"></a>

## SlateIM::FSlateIMManager::IsWidgetActivatedThisFrame

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 347 · function

```
bool SlateIM::FSlateIMManager::IsWidgetActivatedThisFrame(const TSharedPtr<FSlateIMWidgetActivationMetadata> & ActivationData) const
```

AST · строки 347–356

```
349 Если (ActivationData.IsValid())
351   Объявляет — const FWidgetActivation WidgetActivation = FWidgetActivation{ ActivationData->RootName, ActivationData->ContainerIndex, ActivationData->WidgetIndex };
352   Возвращает ActivatedWidgets.Contains(WidgetActivation)
355 Возвращает false
```

<a id="sym-327256"></a>

## SlateIM::FSlateIMManager::ResetAlignmentData

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 358 · function

```
void SlateIM::FSlateIMManager::ResetAlignmentData()
```

AST · строки 358–368

```
360 Вызывает NextPadding.Reset()
361 Вызывает NextHAlign.Reset()
362 Вызывает NextVAlign.Reset()
363 Вызывает NextAutoSize.Reset()
364 Вызывает NextMinWidth.Reset()
365 Вызывает NextMinHeight.Reset()
366 Вызывает NextMaxWidth.Reset()
367 Вызывает NextMaxHeight.Reset()
```

<a id="sym-327257"></a>

## SlateIM::FSlateIMManager::OnSlateIMModalOpened

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 370 · function

```
void SlateIM::FSlateIMManager::OnSlateIMModalOpened()
```

AST · строки 370–374

```
372 Вызывает ensure(!bIsSlateIMModalOpen)
373 Записывает в bIsSlateIMModalOpen значение true
```

<a id="sym-327258"></a>

## SlateIM::FSlateIMManager::OnSlateIMModalClosed

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 376 · function

```
void SlateIM::FSlateIMManager::OnSlateIMModalClosed()
```

Выполняет присваивание bIsSlateIMModalOpen из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в bIsSlateIMModalOpen значение false
```

<a id="sym-327259"></a>

## SlateIM::FSlateIMManager::CanUpdateSlateIM

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 381 · function

```
bool SlateIM::FSlateIMManager::CanUpdateSlateIM() const
```

AST · строки 381–388

```
383 Возвращает !bIsSlateIMModalOpen && !UE::IsSavingPackage(nullptr) && FSlateApplication::IsInitialized() && FSlateApplication::Get().GetNumExternalModalWindowsActive() == 0 && !FSlateApplication::Get().GetActiveModalWindow().IsValid()
```

<a id="sym-327260"></a>

## SlateIM::FSlateIMManager::ValidateRootName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 390 · function

```
void SlateIM::FSlateIMManager::ValidateRootName(FName RootName) const
```

AST · строки 390–393

```
392 Вызывает checkf(!RootMap.Contains(RootName), TEXT("SlateIM: Root Name %s is not unique. All roots of Slate IM hierarchies must have a unique name"), *RootName.ToString())
```

<a id="sym-327261"></a>

## SlateIM::FSlateIMManager::Tick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 395 · function

```
void SlateIM::FSlateIMManager::Tick(float DeltaTime)
```

AST · строки 395–419

```
397 Вызывает SCOPED_NAMED_EVENT_TEXT("FSlateIMManager::Tick", FColorList::Goldenrod)
398 Если (!CanUpdateSlateIM())
400   Завершает вызов без значения
403 Вызывает checkf(CurrentRoot == nullptr, TEXT("There's an active SlateIM Root, are you missing a call to SlateIM::EndRoot()?"))
405 Вызывает ActivatedWidgets.Reset()
407 Цикл — for (auto It = RootMap.CreateIterator(); It; ++It)
409   Если (It.Value().bActivatedThisFrame == false)
411     Вызывает It.RemoveCurrent()
413   Иначе
416     Записывает в It.Value().bActivatedThisFrame значение false
```

<a id="sym-327262"></a>

## SlateIM::FSlateIMManager::OnSlateShutdown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 421 · function

```
void SlateIM::FSlateIMManager::OnSlateShutdown()
```

AST · строки 421–425

```
423 Вызывает ActivatedWidgets.Empty()
424 Вызывает RootMap.Empty()
```

<a id="sym-327263"></a>

## SlateIM::FSlateIMManager::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 427 · function

```
void SlateIM::FSlateIMManager::RemoveUnusedChildren(FContainerNode & Container)
```

AST · строки 427–434

```
429 Если (Container.Widget->GetNumChildren() > Container.LastUsedChildIndex + 1)
431   Объявляет — TSharedPtr<ISlateIMContainer> ContainerWidget = Container.Widget;
432   Вызывает ContainerWidget->RemoveUnusedChildren(Container.LastUsedChildIndex)
```

<a id="sym-327264"></a>

## SlateIM::FSlateIMManager::PopContainer_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.cpp, строка 436 · function

```
void SlateIM::FSlateIMManager::PopContainer_Internal()
```

AST · строки 436–440

```
438 Вызывает RemoveUnusedChildren(CurrentRoot->CurrentContainerStack.Top())
439 Вызывает CurrentRoot->CurrentContainerStack.Pop(EAllowShrinking::No)
```

<a id="sym-327265"></a>

## SlateIM::FContainerNode::FContainerNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 35 · function

```
SlateIM::FContainerNode::FContainerNode(TSharedPtr<ISlateIMContainer> InWidget)
```

AST · строки 35–37

```
36 Инициализирует — : Widget(InWidget)
37 Пустое тело функции.
```

<a id="sym-327266"></a>

## SlateIM::FContainerNode::IsValid

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 39 · function

```
bool SlateIM::FContainerNode::IsValid() const
```

Возвращает результат Widget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Widget.IsValid()
```

<a id="sym-327267"></a>

## SlateIM::FWidgetHash::FWidgetHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 51 · function

```
SlateIM::FWidgetHash::FWidgetHash()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-327268"></a>

## SlateIM::FWidgetHash::FWidgetHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 54 · function

```
SlateIM::FWidgetHash::FWidgetHash(FXxHash64 InAlignmentHash,FXxHash64 InDataHash)
```

AST · строки 54–57

```
55 Инициализирует — : AlignmentHash(InAlignmentHash) , DataHash(InDataHash)
57 Пустое тело функции.
```

<a id="sym-327269"></a>

## SlateIM::FWidgetHash::IsValid

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 59 · function

```
bool SlateIM::FWidgetHash::IsValid() const
```

AST · строки 59–62

```
61 Возвращает !AlignmentHash.IsZero() && !DataHash.IsZero()
```

<a id="sym-327270"></a>

## SlateIM::FRootNode::FRootNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 67 · prototype

```
SlateIM::FRootNode::FRootNode(FName InRootName,TSharedPtr<ISlateIMRoot> InRootWidget,bool InRootState)
```

[Разбор связанной реализации](symbols-0328.md#sym-327227)

<a id="sym-327271"></a>

## SlateIM::FRootNode::GetWidgetHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 69 · prototype

```
FWidgetHash SlateIM::FRootNode::GetWidgetHash() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327228)

<a id="sym-327272"></a>

## SlateIM::FRootNode::SetDataHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 71 · prototype

```
void SlateIM::FRootNode::SetDataHash(FXxHash64 InDataHash)
```

[Разбор связанной реализации](symbols-0328.md#sym-327229)

<a id="sym-327273"></a>

## SlateIM::FRootNode::SetAlignmentHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 73 · prototype

```
void SlateIM::FRootNode::SetAlignmentHash(FXxHash64 AlignmentHash)
```

[Разбор связанной реализации](symbols-0328.md#sym-327230)

<a id="sym-327274"></a>

## SlateIM::FRootNode::SetDisabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 75 · function

```
void SlateIM::FRootNode::SetDisabledState()
```

Выполняет присваивание bCurrentEnabledState из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в bCurrentEnabledState значение false
```

<a id="sym-327275"></a>

## SlateIM::FRootNode::SetEnabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 76 · function

```
void SlateIM::FRootNode::SetEnabledState()
```

Выполняет присваивание bCurrentEnabledState из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в bCurrentEnabledState значение true
```

<a id="sym-327276"></a>

## SlateIM::FRootNode::SetNextToolTip

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 78 · prototype

```
void SlateIM::FRootNode::SetNextToolTip(const FStringView & InNextToolTip)
```

[Разбор связанной реализации](symbols-0328.md#sym-327231)

<a id="sym-327277"></a>

## SlateIM::FRootNode::ActivateTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 80 · prototype

```
void SlateIM::FRootNode::ActivateTab()
```

[Разбор связанной реализации](symbols-0328.md#sym-327232)

<a id="sym-327278"></a>

## SlateIM::FWidgetActivation::operator ==

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 111 · function

```
bool SlateIM::FWidgetActivation::operator ==(const FWidgetActivation & Other) const
```

AST · строки 111–114

```
113 Возвращает RootName == Other.RootName && ContainerIndex == Other.ContainerIndex && WidgetIndex == Other.WidgetIndex
```

<a id="sym-327279"></a>

## SlateIM::FSlateIMManager::Initialize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 132 · prototype

```
void SlateIM::FSlateIMManager::Initialize()
```

[Разбор связанной реализации](symbols-0328.md#sym-327233)

<a id="sym-327280"></a>

## SlateIM::FSlateIMManager::Get

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 133 · prototype

```
FSlateIMManager & SlateIM::FSlateIMManager::Get()
```

[Разбор связанной реализации](symbols-0328.md#sym-327234)

<a id="sym-327281"></a>

## SlateIM::FSlateIMManager::FSlateIMManager

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 135 · prototype

```
SlateIM::FSlateIMManager::FSlateIMManager()
```

[Разбор связанной реализации](symbols-0328.md#sym-327235)

<a id="sym-327282"></a>

## SlateIM::FSlateIMManager::~FSlateIMManager

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 136 · prototype

```
SlateIM::FSlateIMManager::~FSlateIMManager()
```

[Разбор связанной реализации](symbols-0328.md#sym-327236)

<a id="sym-327283"></a>

## SlateIM::FSlateIMManager::FindRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 139 · prototype

```
FRootNode * SlateIM::FSlateIMManager::FindRoot(const FName WindowId)
```

[Разбор связанной реализации](symbols-0328.md#sym-327320)

<a id="sym-327284"></a>

## SlateIM::FSlateIMManager::AddRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 140 · prototype

```
FRootNode & SlateIM::FSlateIMManager::AddRoot(const FName WindowId,TSharedPtr<ISlateIMRoot> NewRoot)
```

[Разбор связанной реализации](symbols-0328.md#sym-327237)

<a id="sym-327285"></a>

## SlateIM::FSlateIMManager::BeginRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 142 · prototype

```
void SlateIM::FSlateIMManager::BeginRoot(FName RootName)
```

[Разбор связанной реализации](symbols-0328.md#sym-327238)

<a id="sym-327286"></a>

## SlateIM::FSlateIMManager::EndRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 143 · prototype

```
void SlateIM::FSlateIMManager::EndRoot()
```

[Разбор связанной реализации](symbols-0328.md#sym-327239)

<a id="sym-327287"></a>

## SlateIM::FSlateIMManager::PushContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 145 · prototype

```
void SlateIM::FSlateIMManager::PushContainer(FContainerNode && Node)
```

[Разбор связанной реализации](symbols-0328.md#sym-327240)

<a id="sym-327288"></a>

## SlateIM::FSlateIMManager::PopContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 147 · prototype

```
void SlateIM::FSlateIMManager::PopContainer()
```

[Разбор связанной реализации](symbols-0328.md#sym-327321)

<a id="sym-327289"></a>

## SlateIM::FSlateIMManager::GetCurrentContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 149 · prototype

```
TSharedPtr<ContainerType> SlateIM::FSlateIMManager::GetCurrentContainer() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327322)

<a id="sym-327290"></a>

## SlateIM::FSlateIMManager::FindMostRecentContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 151 · prototype

```
TSharedPtr<ContainerType> SlateIM::FSlateIMManager::FindMostRecentContainer() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327323)

<a id="sym-327291"></a>

## SlateIM::FSlateIMManager::GetCurrentContainerNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 152 · prototype

```
const FContainerNode * SlateIM::FSlateIMManager::GetCurrentContainerNode() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327241)

<a id="sym-327292"></a>

## SlateIM::FSlateIMManager::PushMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 154 · prototype

```
void SlateIM::FSlateIMManager::PushMenuRoot(TSharedPtr<SImContextMenuAnchor> & MenuRoot)
```

[Разбор связанной реализации](symbols-0328.md#sym-327242)

<a id="sym-327293"></a>

## SlateIM::FSlateIMManager::PopMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 155 · prototype

```
void SlateIM::FSlateIMManager::PopMenuRoot()
```

[Разбор связанной реализации](symbols-0328.md#sym-327243)

<a id="sym-327294"></a>

## SlateIM::FSlateIMManager::GetCurrentMenuRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 156 · prototype

```
TSharedPtr<SImContextMenuAnchor> SlateIM::FSlateIMManager::GetCurrentMenuRoot() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327244)

<a id="sym-327295"></a>

## SlateIM::FSlateIMManager::BeginIMWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 159 · prototype

```
TSharedPtr<WidgetType> SlateIM::FSlateIMManager::BeginIMWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327324)

<a id="sym-327296"></a>

## SlateIM::FSlateIMManager::BeginCustomWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 160 · prototype

```
TSharedPtr<SWidget> SlateIM::FSlateIMManager::BeginCustomWidget(TSharedPtr<SWidget> ExpectedWidget)
```

[Разбор связанной реализации](symbols-0328.md#sym-327245)

<a id="sym-327297"></a>

## SlateIM::FSlateIMManager::EndWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 161 · prototype

```
void SlateIM::FSlateIMManager::EndWidget(bool bResetAlignmentData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327246)

<a id="sym-327298"></a>

## SlateIM::FSlateIMManager::EnsureCurrentContainerNode

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 163 · prototype

```
void SlateIM::FSlateIMManager::EnsureCurrentContainerNode()
```

[Разбор связанной реализации](symbols-0328.md#sym-327247)

<a id="sym-327299"></a>

## SlateIM::FSlateIMManager::GetCurrentChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 166 · prototype

```
FSlateIMChild SlateIM::FSlateIMManager::GetCurrentChild() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327248)

Комментарий исходника

```
Gets the widget which should be at the current spot in the hierarchy or null if it doesn't exist
```

<a id="sym-327300"></a>

## SlateIM::FSlateIMManager::GetCurrentChildAsWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 167 · prototype

```
TSharedPtr<SWidget> SlateIM::FSlateIMManager::GetCurrentChildAsWidget() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327249)

<a id="sym-327301"></a>

## SlateIM::FSlateIMManager::GetCurrentRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 168 · prototype

```
const FRootNode & SlateIM::FSlateIMManager::GetCurrentRoot() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327250)

<a id="sym-327302"></a>

## SlateIM::FSlateIMManager::GetMutableCurrentRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 169 · prototype

```
FRootNode & SlateIM::FSlateIMManager::GetMutableCurrentRoot()
```

[Разбор связанной реализации](symbols-0328.md#sym-327251)

<a id="sym-327303"></a>

## SlateIM::FSlateIMManager::HasCurrentRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 170 · function

```
bool SlateIM::FSlateIMManager::HasCurrentRoot() const
```

AST · строки 170–170

```
170 Возвращает !!CurrentRoot
```

<a id="sym-327304"></a>

## SlateIM::FSlateIMManager::UpdateCurrentChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 172 · prototype

```
void SlateIM::FSlateIMManager::UpdateCurrentChild(FSlateIMChild Child,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327252)

<a id="sym-327305"></a>

## SlateIM::FSlateIMManager::AdvanceToNextWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 173 · prototype

```
void SlateIM::FSlateIMManager::AdvanceToNextWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327253)

<a id="sym-327306"></a>

## SlateIM::FSlateIMManager::ActivateWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 175 · prototype

```
void SlateIM::FSlateIMManager::ActivateWidget(const TSharedPtr<FSlateIMWidgetActivationMetadata> & ActivationData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327254)

<a id="sym-327307"></a>

## SlateIM::FSlateIMManager::IsWidgetActivatedThisFrame

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 176 · prototype

```
bool SlateIM::FSlateIMManager::IsWidgetActivatedThisFrame(const TSharedPtr<FSlateIMWidgetActivationMetadata> & ActivationData) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327255)

<a id="sym-327308"></a>

## SlateIM::FSlateIMManager::GetCurrentAlignmentData

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 178 · function

```
FSlateIMSlotData SlateIM::FSlateIMManager::GetCurrentAlignmentData(const FMargin & DefaultPadding,const EHorizontalAlignment DefaultHAlign,const EVerticalAlignment DefaultVAlign,const bool bDefaultAutoSize,const float DefaultMinWidth,const float DefaultMinHeight,const float DefaultMaxWidth,const float DefaultMaxHeight) const
```

AST · строки 178–198

```
188 Возвращает FSlateIMSlotData( NextPadding.Get(DefaultPadding), NextHAlign.Get(DefaultHAlign), NextVAlign.Get(DefaultVAlign), NextAutoSize.Get(bDefaultAutoSize), NextMinWidth.Get(DefaultMinWidth), NextMinHeight.Get(DefaultMinHeight), NextMaxWidth.Get(DefaultMaxWidth), NextMaxHeight.Get(DefaultMaxHeight) )
```

<a id="sym-327309"></a>

## SlateIM::FSlateIMManager::ResetAlignmentData

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 199 · prototype

```
void SlateIM::FSlateIMManager::ResetAlignmentData()
```

[Разбор связанной реализации](symbols-0328.md#sym-327256)

<a id="sym-327310"></a>

## SlateIM::FSlateIMManager::SaveAlignmentState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 201 · function

```
FSlateIMAlignmentState SlateIM::FSlateIMManager::SaveAlignmentState() const
```

AST · строки 201–213

```
203 Возвращает { NextPadding, NextHAlign, NextVAlign, NextAutoSize, NextMinWidth, NextMinHeight, NextMaxWidth, NextMaxHeight }
```

<a id="sym-327311"></a>

## SlateIM::FSlateIMManager::RestoreAlignmentState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 215 · function

```
void SlateIM::FSlateIMManager::RestoreAlignmentState(const FSlateIMAlignmentState & AlignmentState)
```

AST · строки 215–225

```
217 Записывает в NextPadding значение AlignmentState.Padding
218 Записывает в NextHAlign значение AlignmentState.HAlign
219 Записывает в NextVAlign значение AlignmentState.VAlign
220 Записывает в NextAutoSize значение AlignmentState.AutoSize
221 Записывает в NextMinWidth значение AlignmentState.MinWidth
222 Записывает в NextMinHeight значение AlignmentState.MinHeight
223 Записывает в NextMaxWidth значение AlignmentState.MaxWidth
224 Записывает в NextMaxHeight значение AlignmentState.MaxHeight
```

<a id="sym-327312"></a>

## SlateIM::FSlateIMManager::OnSlateIMModalOpened

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 227 · prototype

```
void SlateIM::FSlateIMManager::OnSlateIMModalOpened()
```

[Разбор связанной реализации](symbols-0328.md#sym-327257)

<a id="sym-327313"></a>

## SlateIM::FSlateIMManager::OnSlateIMModalClosed

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 228 · prototype

```
void SlateIM::FSlateIMManager::OnSlateIMModalClosed()
```

[Разбор связанной реализации](symbols-0328.md#sym-327258)

<a id="sym-327314"></a>

## SlateIM::FSlateIMManager::CanUpdateSlateIM

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 229 · prototype

```
bool SlateIM::FSlateIMManager::CanUpdateSlateIM() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327259)

<a id="sym-327315"></a>

## SlateIM::FSlateIMManager::ValidateRootName

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 241 · prototype

```
void SlateIM::FSlateIMManager::ValidateRootName(FName RootName) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327260)

<a id="sym-327316"></a>

## SlateIM::FSlateIMManager::Tick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 243 · prototype

```
void SlateIM::FSlateIMManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327261)

<a id="sym-327317"></a>

## SlateIM::FSlateIMManager::OnSlateShutdown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 245 · prototype

```
void SlateIM::FSlateIMManager::OnSlateShutdown()
```

[Разбор связанной реализации](symbols-0328.md#sym-327262)

<a id="sym-327318"></a>

## SlateIM::FSlateIMManager::RemoveUnusedChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 247 · prototype

```
void SlateIM::FSlateIMManager::RemoveUnusedChildren(FContainerNode & Container)
```

[Разбор связанной реализации](symbols-0328.md#sym-327263)

<a id="sym-327319"></a>

## SlateIM::FSlateIMManager::PopContainer_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 249 · prototype

```
void SlateIM::FSlateIMManager::PopContainer_Internal()
```

[Разбор связанной реализации](symbols-0328.md#sym-327264)

<a id="sym-327320"></a>

## SlateIM::FSlateIMManager::FindRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 273 · function

```
FRootNode * SlateIM::FSlateIMManager::FindRoot(const FName WindowId)
```

AST · строки 273–284

```
275 Операция — static_assert(std::is_base_of_v<ISlateIMRoot, RootType>, "RootType must be a subclass of ISlateIMRoot.");
276 Объявляет — FRootNode* RootNode = RootMap.Find(WindowId);
278 Если (RootNode && RootNode->RootWidget && RootNode->RootWidget->IsA<RootType>())
280   Возвращает RootNode
283 Возвращает nullptr
```

<a id="sym-327321"></a>

## SlateIM::FSlateIMManager::PopContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 287 · function

```
void SlateIM::FSlateIMManager::PopContainer()
```

AST · строки 287–291

```
289 Вызывает checkf(GetCurrentContainer<ContainerType>().IsValid(), TEXT("The container being popped is not the expected type. Are your Begin and End function calls mismatched?"))
290 Вызывает PopContainer_Internal()
```

<a id="sym-327322"></a>

## SlateIM::FSlateIMManager::GetCurrentContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 294 · function

```
TSharedPtr<ContainerType> SlateIM::FSlateIMManager::GetCurrentContainer() const
```

AST · строки 294–304

```
296 Операция — static_assert(std::is_base_of_v<ISlateIMContainer, ContainerType>, "ContainerType must derive from ISlateIMContainer");
297 Объявляет — TSharedPtr<ISlateIMContainer> Container = CurrentRoot->CurrentContainerStack.IsEmpty() ? nullptr : CurrentRoot->CurrentContainerStack.Top().Widget;
298 Если (Container && Container->IsA<ContainerType>())
300   Возвращает StaticCastSharedPtr<ContainerType>(Container)
303 Возвращает nullptr
```

<a id="sym-327323"></a>

## SlateIM::FSlateIMManager::FindMostRecentContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 307 · function

```
TSharedPtr<ContainerType> SlateIM::FSlateIMManager::FindMostRecentContainer() const
```

AST · строки 307–321

```
309 Операция — static_assert(std::is_base_of_v<ISlateIMContainer, ContainerType>, "ContainerType must derive from ISlateIMContainer");
311 Цикл — for (int32 i = CurrentRoot->CurrentContainerStack.Num() - 1; i >= 0; --i)
313   Объявляет — TSharedPtr<ISlateIMContainer> Container = CurrentRoot->CurrentContainerStack[i].Widget;
314   Если (Container && Container->IsA<ContainerType>())
316     Возвращает StaticCastSharedPtr<ContainerType>(Container)
320 Возвращает nullptr
```

<a id="sym-327324"></a>

## SlateIM::FSlateIMManager::BeginIMWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMManager.h, строка 324 · function

```
TSharedPtr<WidgetType> SlateIM::FSlateIMManager::BeginIMWidget()
```

AST · строки 324–344

```
326 Записывает в bBuildingImmediateModeWidgets значение true
328 Вызывает EnsureCurrentContainerNode()
329 Вызывает AdvanceToNextWidget()
331 Если (std::is_base_of_v<SWidget, WidgetType>)
333   Возвращает GetCurrentChild().GetWidget<WidgetType>()
335 Иначе
335   Если (std::is_base_of_v<ISlateIMChild, WidgetType>)
337     Возвращает GetCurrentChild().GetChild<WidgetType>()
339   Иначе
341     Вызывает checkNoEntry()
342     Возвращает nullptr
```

<a id="sym-327325"></a>

## SlateIM::FSlateIMDataStore::SLATE_METADATA_TYPE

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 15 · prototype

```
SlateIM::FSlateIMDataStore::SLATE_METADATA_TYPE(FSlateIMDataStore,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-327326"></a>

## SlateIM::FSlateIMDataStore::FSlateIMDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 17 · function

```
SlateIM::FSlateIMDataStore::FSlateIMDataStore(DataType && InData)
```

AST · строки 17–20

```
18 Инициализирует — : Data(MoveTemp(InData))
19 Пустое тело функции.
```

<a id="sym-327327"></a>

## SlateIM::FSlateIMDataStore::FSlateIMDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 22 · function

```
SlateIM::FSlateIMDataStore::FSlateIMDataStore(const DataType & InData)
```

AST · строки 22–25

```
23 Инициализирует — : Data(InData)
24 Пустое тело функции.
```

<a id="sym-327328"></a>

## SlateIM::FSlateIMPinnedObjectResourceDataStore::FSlateIMPinnedObjectResourceDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 44 · function

```
SlateIM::FSlateIMPinnedObjectResourceDataStore::FSlateIMPinnedObjectResourceDataStore(FPinnedObjectResource && InData)
```

AST · строки 44–47

```
45 Инициализирует — : Super(MoveTemp(InData))
46 Пустое тело функции.
```

<a id="sym-327329"></a>

## SlateIM::FSlateIMPinnedObjectResourceDataStore::FSlateIMPinnedObjectResourceDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 49 · function

```
SlateIM::FSlateIMPinnedObjectResourceDataStore::FSlateIMPinnedObjectResourceDataStore(const FPinnedObjectResource & InData)
```

AST · строки 49–52

```
50 Инициализирует — : Super(InData)
51 Пустое тело функции.
```

<a id="sym-327330"></a>

## SlateIM::FSlateIMPinnedObjectResourceDataStore::GetTypeId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 54 · function

```
const FName & SlateIM::FSlateIMPinnedObjectResourceDataStore::GetTypeId()
```

Границы Ctags · строки 54–54

```
54 Объявляет — static FName Type(TEXT("FSlateIMPinnedObjectResourceDataStore"));
54 Возвращает Type
```

<a id="sym-327331"></a>

## SlateIM::FSlateIMPinnedObjectResourceDataStore::IsOfTypeImpl

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 55 · function

```
bool SlateIM::FSlateIMPinnedObjectResourceDataStore::IsOfTypeImpl(const FName & Type) const
```

AST · строки 55–55

```
55 Возвращает GetTypeId() == Type || Super::IsOfTypeImpl(Type)
```

<a id="sym-327332"></a>

## SlateIM::FSlateIMPinnedImageResourceDataStore::FSlateIMPinnedImageResourceDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 73 · function

```
SlateIM::FSlateIMPinnedImageResourceDataStore::FSlateIMPinnedImageResourceDataStore(FPinnedImageResource && InData)
```

AST · строки 73–76

```
74 Инициализирует — : Super(MoveTemp(InData))
75 Пустое тело функции.
```

<a id="sym-327333"></a>

## SlateIM::FSlateIMPinnedImageResourceDataStore::FSlateIMPinnedImageResourceDataStore

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 78 · function

```
SlateIM::FSlateIMPinnedImageResourceDataStore::FSlateIMPinnedImageResourceDataStore(const FPinnedImageResource & InData)
```

AST · строки 78–81

```
79 Инициализирует — : Super(InData)
80 Пустое тело функции.
```

<a id="sym-327334"></a>

## SlateIM::FSlateIMPinnedImageResourceDataStore::GetTypeId

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 83 · function

```
const FName & SlateIM::FSlateIMPinnedImageResourceDataStore::GetTypeId()
```

Границы Ctags · строки 83–83

```
83 Объявляет — static FName Type(TEXT("FSlateIMPinnedImageResourceDataStore"));
83 Возвращает Type
```

<a id="sym-327335"></a>

## SlateIM::FSlateIMPinnedImageResourceDataStore::IsOfTypeImpl

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlateResources.h, строка 84 · function

```
bool SlateIM::FSlateIMPinnedImageResourceDataStore::IsOfTypeImpl(const FName & Type) const
```

AST · строки 84–84

```
84 Возвращает GetTypeId() == Type || Super::IsOfTypeImpl(Type)
```

<a id="sym-327336"></a>

## FSlateIMSlotData::FSlateIMSlotData

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlotData.h, строка 26 · function

```
FSlateIMSlotData::FSlateIMSlotData(const FMargin & InPadding,const EHorizontalAlignment InHAlign,const EVerticalAlignment InVAlign,bool bInAutoSize,float InMinWidth,float InMinHeight,float InMaxWidth,float InMaxHeight)
```

AST · строки 26–37

```
27 Инициализирует — : Padding(InPadding) , HorizontalAlignment(InHAlign) , VerticalAlignment(InVAlign) , bAutoSize(bInAutoSize) , MinWidth(InMinWidth) , MinHeight(InMinHeight) , MaxWidth(InMaxWidth) , MaxHeight(InMaxHeight) , Hash(GetAlignmentHash())
36 Пустое тело функции.
```

<a id="sym-327337"></a>

## FSlateIMSlotData::GetAlignmentHash

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMSlotData.h, строка 50 · function

```
FXxHash64 FSlateIMSlotData::GetAlignmentHash() const
```

AST · строки 50–66

```
52 Объявляет — FXxHash64Builder HashBuilder;
54 Вызывает HashBuilder.Update(&Padding, sizeof(FMargin))
56 Объявляет — const char AlignmentVals[] = { (char)HorizontalAlignment, (char)VerticalAlignment };
58 Вызывает HashBuilder.Update(AlignmentVals, sizeof(AlignmentVals))
59 Вызывает HashBuilder.Update(&bAutoSize, sizeof(bAutoSize))
60 Вызывает HashBuilder.Update(&MinWidth, sizeof(MinWidth))
61 Вызывает HashBuilder.Update(&MinHeight, sizeof(MinHeight))
62 Вызывает HashBuilder.Update(&MaxWidth, sizeof(MaxWidth))
63 Вызывает HashBuilder.Update(&MaxHeight, sizeof(MaxHeight))
65 Возвращает HashBuilder.Finalize()
```

<a id="sym-327338"></a>

## ISlateIMTypeChecking::IsA

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMTypeChecking.h, строка 11 · function

```
bool ISlateIMTypeChecking::IsA() const
```

AST · строки 11–14

```
13 Возвращает IsAImpl(TType::GetTypeId())
```

<a id="sym-327339"></a>

## ISlateIMTypeChecking::~ISlateIMTypeChecking

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMTypeChecking.h, строка 16 · prototype

```
ISlateIMTypeChecking::~ISlateIMTypeChecking()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-327340"></a>

## ISlateIMTypeChecking::IsAImpl

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMTypeChecking.h, строка 19 · function

```
bool ISlateIMTypeChecking::IsAImpl(const FName &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–22

```
21 Возвращает false
```

<a id="sym-327341"></a>

## FSlateIMWidgetActivationMetadata::SLATE_METADATA_TYPE

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetActivationMetadata.h, строка 9 · prototype

```
FSlateIMWidgetActivationMetadata::SLATE_METADATA_TYPE(FSlateIMWidgetActivationMetadata,ISlateMetaData)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-327342"></a>

## FSlateIMWidgetActivationMetadata::FSlateIMWidgetActivationMetadata

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetActivationMetadata.h, строка 11 · function

```
FSlateIMWidgetActivationMetadata::FSlateIMWidgetActivationMetadata(const FName & RootName,int32 ContainerIndex,int32 WidgetIndex)
```

AST · строки 11–15

```
12 Инициализирует — : RootName(RootName) , ContainerIndex(ContainerIndex) , WidgetIndex(WidgetIndex)
15 Пустое тело функции.
```

<a id="sym-327343"></a>

## SlateIM::FWidgetScope::FWidgetScope

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 13 · function

```
SlateIM::FWidgetScope::FWidgetScope(const FMargin DefaultPadding=Defaults::Padding,const EHorizontalAlignment DefaultHAlign=Defaults::HAlign,const EVerticalAlignment DefaultVAlign=Defaults::VAlign,const bool bDefaultAutoSize=Defaults::bAutoSize,const float DefaultMinWidth=Defaults::MinWidth,const float DefaultMinHeight=Defaults::MinHeight,const float DefaultMaxWidth=Defaults::MaxWidth,const float DefaultMaxHeight=Defaults::MaxHeight)
```

AST · строки 13–35

```
21 Инициализирует — : Widget(FSlateIMManager::Get().BeginIMWidget<WidgetType>()) , AlignmentData(FSlateIMManager::Get().GetCurrentAlignmentData(DefaultPadding, DefaultHAlign, DefaultVAlign, bDefaultAutoSize, DefaultMinWidth, DefaultMinHeight, DefaultMaxWidth, DefaultMaxHeight)) , DataHash() , bIsSlotDirty(false)
26 Вызывает HashStringView(FSlateIMManager::Get().GetCurrentRoot().CurrentToolTip)
28 Если (CanHaveMetadata)
30   Если (Widget.IsValid())
32     Записывает в ActivationMetadata значение Widget->template GetMetaData<FSlateIMWidgetActivationMetadata>()
```

<a id="sym-327344"></a>

## SlateIM::FWidgetScope::FWidgetScope

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 37 · function

```
SlateIM::FWidgetScope::FWidgetScope(const bool bAutoSize)
```

AST · строки 37–40

```
38 Инициализирует — : FWidgetScope(Defaults::Padding, Defaults::HAlign, Defaults::VAlign, bAutoSize)
39 Пустое тело функции.
```

<a id="sym-327345"></a>

## SlateIM::FWidgetScope::FWidgetScope

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 42 · function

```
SlateIM::FWidgetScope::FWidgetScope(const TSharedPtr<SWidget> ExpectedWidget,const FMargin DefaultPadding=Defaults::Padding,const EHorizontalAlignment DefaultHAlign=Defaults::HAlign,const EVerticalAlignment DefaultVAlign=Defaults::VAlign,const bool bDefaultAutoSize=Defaults::bAutoSize,const float DefaultMinWidth=Defaults::MinWidth,const float DefaultMinHeight=Defaults::MinHeight,const float DefaultMaxWidth=Defaults::MaxWidth,const float DefaultMaxHeight=Defaults::MaxHeight)
```

AST · строки 42–65

```
51 Инициализирует — : Widget(FSlateIMManager::Get().BeginCustomWidget(ExpectedWidget)) , AlignmentData(FSlateIMManager::Get().GetCurrentAlignmentData(DefaultPadding, DefaultHAlign, DefaultVAlign, bDefaultAutoSize, DefaultMinWidth, DefaultMinHeight, DefaultMaxWidth, DefaultMaxHeight)) , DataHash() , bIsSlotDirty(false)
56 Вызывает HashStringView(FSlateIMManager::Get().GetCurrentRoot().CurrentToolTip)
58 Если (CanHaveMetadata)
60   Если (Widget.IsValid())
62     Записывает в ActivationMetadata значение Widget->template GetMetaData<FSlateIMWidgetActivationMetadata>()
```

<a id="sym-327346"></a>

## SlateIM::FWidgetScope::~FWidgetScope

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 67 · function

```
SlateIM::FWidgetScope::~FWidgetScope()
```

AST · строки 67–125

```
69 Если (CanHaveMetadata)
72   Если (ActivationMetadata.IsValid())
74     Объявляет — const FRootNode& Root = FSlateIMManager::Get().GetCurrentRoot();
75     Записывает в ActivationMetadata->RootName значение Root.RootName
76     Записывает в ActivationMetadata->ContainerIndex значение Root.CurrentContainerStack.Num() - 1
77     Записывает в ActivationMetadata->WidgetIndex значение Root.CurrentWidgetIndex
81 Объявляет — FRootNode& CurrentRoot = FSlateIMManager::Get().GetMutableCurrentRoot();
83 Объявляет — FWidgetHash CurrentHash = CurrentRoot.GetWidgetHash();
85 Обновляет bIsSlotDirty операцией |= с (CurrentHash.AlignmentHash != AlignmentData.Hash)
87 Если (bIsSlotDirty)
89   Вызывает FSlateIMManager::Get().UpdateCurrentChild(Widget ? FSlateIMChild(Widget.ToSharedRef()) : FSlateIMChild(), AlignmentData)
92 Если (std::is_base_of_v<SWidget, WidgetType>)
94   Если (Widget)
96     Вызывает Widget->SetEnabled(CurrentRoot.bCurrentEnabledState)
98     Записывает в DataHash значение HashBuilder.Finalize()
100     Если (CurrentHash.DataHash != DataHash)
102       Вызывает Widget->SetToolTipText(FText::FromStringView(CurrentRoot.CurrentToolTip))
103       Вызывает CurrentRoot.SetDataHash(DataHash)
106     Вызывает CurrentRoot.SetNextToolTip(FStringView())
109   Объявляет — constexpr bool bResetAlignmentData = true;
110   Вызывает FSlateIMManager::Get().EndWidget(bResetAlignmentData)
112 Иначе
114   Записывает в DataHash значение HashBuilder.Finalize()
116   Если (CurrentHash.DataHash != DataHash)
118     Вызывает CurrentRoot.SetDataHash(DataHash)
122   Объявляет — constexpr bool bResetAlignmentData = false;
123   Вызывает FSlateIMManager::Get().EndWidget(bResetAlignmentData)
```

<a id="sym-327347"></a>

## SlateIM::FWidgetScope::GetWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 127 · function

```
TSharedPtr<WidgetType> SlateIM::FWidgetScope::GetWidget()
```

AST · строки 127–127

```
127 Возвращает Widget
```

<a id="sym-327348"></a>

## SlateIM::FWidgetScope::UpdateWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 129 · function

```
void SlateIM::FWidgetScope::UpdateWidget(TSharedPtr<WidgetType> NewWidget)
```

AST · строки 129–141

```
131 Записывает в Widget значение NewWidget
132 Записывает в bIsSlotDirty значение true
134 Если (CanHaveMetadata)
136   Если (ActivationMetadata.IsValid() && Widget.IsValid() && !Widget->template GetMetaData<FSlateIMWidgetActivationMetadata>().IsValid())
138     Вызывает Widget->AddMetadata(ActivationMetadata.ToSharedRef())
```

<a id="sym-327349"></a>

## SlateIM::FWidgetScope::GetOrCreate

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 143 · function

```
TSharedPtr<WidgetType> SlateIM::FWidgetScope::GetOrCreate(const TFunction<TSharedPtr<WidgetType> (void)> & WidgetCreationFunction)
```

AST · строки 143–153

```
145 Если (!Widget)
147   Объявляет — TSharedPtr<WidgetType> NewWidget = WidgetCreationFunction();
148   Вызывает UpdateWidget(NewWidget)
151 Вызывает HashData(PTRINT(Widget.Get()))
152 Возвращает Widget
```

<a id="sym-327350"></a>

## SlateIM::FWidgetScope::HashData

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 156 · function

```
void SlateIM::FWidgetScope::HashData(const T & Data)
```

AST · строки 156–159

```
158 Вызывает HashBuilder.Update(reinterpret_cast<const char*>(&Data), sizeof(T))
```

<a id="sym-327351"></a>

## SlateIM::FWidgetScope::HashStringView

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 161 · function

```
void SlateIM::FWidgetScope::HashStringView(const FStringView & String)
```

AST · строки 161–164

```
163 Вызывает HashBuilder.Update(reinterpret_cast<const char*>(String.GetData()), String.Len() * sizeof(TCHAR))
```

<a id="sym-327352"></a>

## SlateIM::FWidgetScope::IsDataHashDirty

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 166 · function

```
bool SlateIM::FWidgetScope::IsDataHashDirty() const
```

AST · строки 166–170

```
168 Записывает в DataHash значение HashBuilder.Finalize()
169 Возвращает FSlateIMManager::Get().GetCurrentRoot().GetWidgetHash().DataHash != DataHash
```

<a id="sym-327353"></a>

## SlateIM::FWidgetScope::IsActivatedThisFrame

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 172 · function

```
bool SlateIM::FWidgetScope::IsActivatedThisFrame() const
```

AST · строки 172–175

```
174 Возвращает FSlateIMManager::Get().IsWidgetActivatedThisFrame(ActivationMetadata)
```

<a id="sym-327354"></a>

## SlateIM::FWidgetScope::GetOrCreateActivationMetadata

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Misc/SlateIMWidgetScope.h, строка 177 · function

```
TSharedPtr<FSlateIMWidgetActivationMetadata> SlateIM::FWidgetScope::GetOrCreateActivationMetadata()
```

AST · строки 177–204

```
179 Если (CanHaveMetadata)
181   Если (!ActivationMetadata.IsValid())
183     Если (Widget.IsValid())
185       Записывает в ActivationMetadata значение Widget->template GetMetaData<FSlateIMWidgetActivationMetadata>()
188     Если (!ActivationMetadata.IsValid())
190       Объявляет — const FRootNode& Root = FSlateIMManager::Get().GetCurrentRoot();
191       Объявляет — const int32 ContainerIndex = Root.CurrentContainerStack.Num() - 1;
192       Объявляет — const int32 WidgetIndex = Root.CurrentWidgetIndex;
193       Записывает в ActivationMetadata значение MakeShared<FSlateIMWidgetActivationMetadata>(Root.RootName, ContainerIndex, WidgetIndex)
196     Если (Widget.IsValid())
198       Вызывает Widget->AddMetadata(ActivationMetadata.ToSharedRef())
203 Возвращает ActivationMetadata
```

<a id="sym-327355"></a>

## ISlateIMRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/ISlateIMRoot.h, строка 18 · prototype

```
void ISlateIMRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327356"></a>

## ISlateIMRoot::IsVisible

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/ISlateIMRoot.h, строка 19 · prototype

```
bool ISlateIMRoot::IsVisible() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327357"></a>

## ISlateIMRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/ISlateIMRoot.h, строка 21 · prototype

```
FSlateIMInputState & ISlateIMRoot::GetInputState()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327358"></a>

## ISlateIMRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/ISlateIMRoot.h, строка 23 · prototype

```
TSharedRef<SDockTab> ISlateIMRoot::GetRootTab() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327359"></a>

## FSlateIMExposedRoot::FSlateIMExposedRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 10 · function

```
FSlateIMExposedRoot::FSlateIMExposedRoot()
```

AST · строки 10–14

```
11 Инициализирует — : ExposedWidget(SNew(SImWrapper)) , RootTab(SNew(SDockTab))
13 Пустое тело функции.
```

<a id="sym-327360"></a>

## FSlateIMExposedRoot::~FSlateIMExposedRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 16 · function

```
FSlateIMExposedRoot::~FSlateIMExposedRoot()
```

Передаёт управление ExposedWidget->SetContent с аргументами SNullWidget::NullWidget. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ExposedWidget->SetContent(SNullWidget::NullWidget)
```

<a id="sym-327361"></a>

## FSlateIMExposedRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 21 · function

```
void FSlateIMExposedRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

AST · строки 21–27

```
23 Вызывает ExposedWidget->SetContent(Child)
24 Вызывает ExposedWidget->SetPadding(AlignmentData.Padding)
25 Вызывает ExposedWidget->SetHAlign(AlignmentData.HorizontalAlignment)
26 Вызывает ExposedWidget->SetVAlign(AlignmentData.VerticalAlignment)
```

<a id="sym-327362"></a>

## FSlateIMExposedRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 29 · function

```
FSlateIMInputState & FSlateIMExposedRoot::GetInputState()
```

Границы Ctags · строки 29–32

```
31 Возвращает ExposedWidget->InputState
```

<a id="sym-327363"></a>

## FSlateIMExposedRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 34 · function

```
TSharedRef<SDockTab> FSlateIMExposedRoot::GetRootTab() const
```

AST · строки 34–37

```
36 Возвращает RootTab
```

<a id="sym-327364"></a>

## FSlateIMExposedRoot::GetExposedWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.cpp, строка 39 · function

```
TSharedRef<SWidget> FSlateIMExposedRoot::GetExposedWidget() const
```

AST · строки 39–42

```
41 Возвращает ExposedWidget
```

<a id="sym-327365"></a>

## FSlateIMExposedRoot::FSlateIMExposedRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 14 · prototype

```
FSlateIMExposedRoot::FSlateIMExposedRoot()
```

[Разбор связанной реализации](symbols-0328.md#sym-327359)

<a id="sym-327366"></a>

## FSlateIMExposedRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 17 · prototype

```
void FSlateIMExposedRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327361)

<a id="sym-327367"></a>

## FSlateIMExposedRoot::IsVisible

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 18 · function

```
bool FSlateIMExposedRoot::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-327368"></a>

## FSlateIMExposedRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 19 · prototype

```
FSlateIMInputState & FSlateIMExposedRoot::GetInputState()
```

[Разбор связанной реализации](symbols-0328.md#sym-327362)

<a id="sym-327369"></a>

## FSlateIMExposedRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 20 · prototype

```
TSharedRef<SDockTab> FSlateIMExposedRoot::GetRootTab() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327363)

<a id="sym-327370"></a>

## FSlateIMExposedRoot::GetExposedWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMExposedRoot.h, строка 22 · prototype

```
TSharedRef<SWidget> FSlateIMExposedRoot::GetExposedWidget() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327364)

<a id="sym-327371"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 18 · function

```
FSlateIMViewportRoot::FSlateIMViewportRoot(UGameViewportClient * InGameViewport)
```

AST · строки 18–23

```
19 Инициализирует — : GameViewport(InGameViewport) , RootTab(SNew(SDockTab))
22 Вызывает ensure(InGameViewport)
```

<a id="sym-327372"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 25 · function

```
FSlateIMViewportRoot::FSlateIMViewportRoot(ULocalPlayer * InLocalPlayer)
```

AST · строки 25–32

```
26 Инициализирует — : GameViewport(InLocalPlayer ? InLocalPlayer->ViewportClient : nullptr) , LocalPlayer(InLocalPlayer) , RootTab(SNew(SDockTab))
30 Вызывает ensure(InLocalPlayer)
31 Вызывает ensure(GameViewport.IsValid())
```

<a id="sym-327373"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 35 · function

```
FSlateIMViewportRoot::FSlateIMViewportRoot(TSharedPtr<IAssetViewport> InAssetViewport)
```

AST · строки 35–40

```
36 Инициализирует — : AssetViewport(InAssetViewport) , RootTab(SNew(SDockTab))
39 Вызывает ensure(InAssetViewport)
```

<a id="sym-327374"></a>

## FSlateIMViewportRoot::~FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 43 · function

```
FSlateIMViewportRoot::~FSlateIMViewportRoot()
```

AST с фрагментами · строки 43–66

```
45 Если (ViewportRoot)
47   Ветка препроцессора — #if WITH_EDITOR
48     Если (TSharedPtr<IAssetViewport> AssetViewportPinned = AssetViewport.Pin())
50       Вызывает AssetViewportPinned->RemoveOverlayWidget(ViewportRoot.ToSharedRef())
52     Фрагмент с неоднозначным синтаксисом — else
54   Если (GameViewport.IsValid())
56     Если (LocalPlayer.IsValid())
58       Вызывает GameViewport->RemoveViewportWidgetForPlayer(LocalPlayer.Get(), ViewportRoot.ToSharedRef())
60     Иначе
62       Вызывает GameViewport->RemoveGameLayerWidget(ViewportRoot.ToSharedRef())
```

<a id="sym-327375"></a>

## FSlateIMViewportRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 68 · function

```
void FSlateIMViewportRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

AST · строки 68–74

```
70 Если (Wrapper)
72   Вызывает Wrapper->SetContent(Child)
```

<a id="sym-327376"></a>

## FSlateIMViewportRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 76 · function

```
FSlateIMInputState & FSlateIMViewportRoot::GetInputState()
```

Границы Ctags · строки 76–80

```
78 Вызывает check(Wrapper.IsValid())
79 Возвращает Wrapper->InputState
```

<a id="sym-327377"></a>

## FSlateIMViewportRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 82 · function

```
TSharedRef<SDockTab> FSlateIMViewportRoot::GetRootTab() const
```

AST · строки 82–85

```
84 Возвращает RootTab
```

<a id="sym-327378"></a>

## FSlateIMViewportRoot::UpdateViewport

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.cpp, строка 87 · function

```
void FSlateIMViewportRoot::UpdateViewport(const SlateIM::FViewportRootLayout & Layout)
```

AST с фрагментами · строки 87–145

```
89 Если (!ViewportRoot)
91   Записывает в ViewportRoot значение SNew(SConstraintCanvas) .Visibility(EVisibility::SelfHitTestInvisible) + SConstraintCanvas::Slot() .Anchors(Layout.Anchors) .Alignment(Layout.Alignment) .Expose(Slot) [ SAssignNew(ScaleBox, SScaleBox) .Stretch(EStretch::UserSpecified) .UserSpecifiedScale(Layout.Scale) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(Wrapper, SImWrapper) ] ]
109   Ветка препроцессора — #if WITH_EDITOR
110     Если (TSharedPtr<IAssetViewport> AssetViewportPinned = AssetViewport.Pin())
112       Вызывает AssetViewportPinned->AddOverlayWidget(ViewportRoot.ToSharedRef(), Layout.ZOrder)
114     Фрагмент с неоднозначным синтаксисом — else
116   Если (GameViewport.IsValid())
118     Если (LocalPlayer.IsValid())
120       Вызывает GameViewport->AddViewportWidgetForPlayer(LocalPlayer.Get(), ViewportRoot.ToSharedRef(), Layout.ZOrder)
122     Иначе
124       Вызывает GameViewport->AddGameLayerWidget(ViewportRoot.ToSharedRef(), Layout.ZOrder)
128 Иначе
130   Вызывает Slot->SetAnchors(Layout.Anchors)
131   Вызывает Slot->SetAlignment(Layout.Alignment)
132   Вызывает ScaleBox->SetUserSpecifiedScale(Layout.Scale)
135 Если (Layout.Size.IsSet())
137   Вызывает Slot->SetAutoSize(false)
138   Вызывает Slot->SetOffset(FMargin(Layout.Offset.X, Layout.Offset.Y, Layout.Size->X, Layout.Size->Y))
140 Иначе
142   Вызывает Slot->SetAutoSize(true)
143   Вызывает Slot->SetOffset(Layout.Offset)
```

<a id="sym-327379"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 26 · prototype

```
FSlateIMViewportRoot::FSlateIMViewportRoot(UGameViewportClient * InGameViewport)
```

[Разбор связанной реализации](symbols-0328.md#sym-327371)

<a id="sym-327380"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 27 · prototype

```
FSlateIMViewportRoot::FSlateIMViewportRoot(ULocalPlayer * InLocalPlayer)
```

[Разбор связанной реализации](symbols-0328.md#sym-327372)

<a id="sym-327381"></a>

## FSlateIMViewportRoot::FSlateIMViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 29 · prototype

```
FSlateIMViewportRoot::FSlateIMViewportRoot(TSharedPtr<IAssetViewport> InLevelViewport)
```

[Разбор связанной реализации](symbols-0328.md#sym-327373)

<a id="sym-327382"></a>

## FSlateIMViewportRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 33 · prototype

```
void FSlateIMViewportRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327375)

<a id="sym-327383"></a>

## FSlateIMViewportRoot::IsVisible

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 34 · function

```
bool FSlateIMViewportRoot::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-327384"></a>

## FSlateIMViewportRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 38 · prototype

```
FSlateIMInputState & FSlateIMViewportRoot::GetInputState()
```

[Разбор связанной реализации](symbols-0328.md#sym-327376)

<a id="sym-327385"></a>

## FSlateIMViewportRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 39 · prototype

```
TSharedRef<SDockTab> FSlateIMViewportRoot::GetRootTab() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327377)

<a id="sym-327386"></a>

## FSlateIMViewportRoot::UpdateViewport

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMViewportRoot.h, строка 41 · prototype

```
void FSlateIMViewportRoot::UpdateViewport(const SlateIM::FViewportRootLayout & Layout)
```

[Разбор связанной реализации](symbols-0328.md#sym-327378)

<a id="sym-327387"></a>

## FSlateIMWindowRoot::FSlateIMWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 10 · function

```
FSlateIMWindowRoot::FSlateIMWindowRoot(TSharedRef<SWindow> Window)
```

AST · строки 10–13

```
11 Инициализирует — : RootWindow(Window) , RootTab(SNew(SDockTab))
13 Пустое тело функции.
```

<a id="sym-327388"></a>

## FSlateIMWindowRoot::~FSlateIMWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 15 · function

```
FSlateIMWindowRoot::~FSlateIMWindowRoot()
```

AST · строки 15–24

```
17 Если (RootWindow.IsValid() && FSlateApplication::IsInitialized())
19   Вызывает FSlateApplication::Get().RequestDestroyWindow(RootWindow.Pin().ToSharedRef())
20   Записывает в RootWindow значение nullptr
23 Вызывает WindowRootWidget.Reset()
```

<a id="sym-327389"></a>

## FSlateIMWindowRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 26 · function

```
void FSlateIMWindowRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

AST · строки 26–37

```
28 Вызывает check(RootWindow != Child)
30 Если (!WindowRootWidget.IsValid())
32   Записывает в WindowRootWidget значение SNew(SImWrapper)
33   Вызывает RootWindow.Pin()->SetContent(WindowRootWidget.ToSharedRef())
36 Вызывает WindowRootWidget->SetContent(Child)
```

<a id="sym-327390"></a>

## FSlateIMWindowRoot::IsVisible

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 39 · function

```
bool FSlateIMWindowRoot::IsVisible() const
```

Возвращает результат RootWindow.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает RootWindow.IsValid()
```

<a id="sym-327391"></a>

## FSlateIMWindowRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 44 · function

```
FSlateIMInputState & FSlateIMWindowRoot::GetInputState()
```

Границы Ctags · строки 44–48

```
46 Вызывает check(WindowRootWidget.IsValid())
47 Возвращает WindowRootWidget->InputState
```

<a id="sym-327392"></a>

## FSlateIMWindowRoot::UpdateWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 50 · function

```
void FSlateIMWindowRoot::UpdateWindow(const FStringView & Title)
```

AST · строки 50–60

```
52 Если (TSharedPtr<SWindow> RootWindowPin = RootWindow.Pin())
54   Объявляет — FText NewWindowTitle = FText::FromStringView(Title);
55   Если (!RootWindowPin->GetTitle().IdenticalTo(NewWindowTitle))
57     Вызывает RootWindowPin->SetTitle(NewWindowTitle)
```

<a id="sym-327393"></a>

## FSlateIMWindowRoot::GetWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 62 · function

```
TSharedPtr<SWindow> FSlateIMWindowRoot::GetWindow() const
```

Возвращает результат RootWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает RootWindow.Pin()
```

<a id="sym-327394"></a>

## FSlateIMWindowRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.cpp, строка 67 · function

```
TSharedRef<SDockTab> FSlateIMWindowRoot::GetRootTab() const
```

AST · строки 67–70

```
69 Возвращает RootTab
```

<a id="sym-327395"></a>

## FSlateIMWindowRoot::FSlateIMWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 16 · prototype

```
FSlateIMWindowRoot::FSlateIMWindowRoot(TSharedRef<SWindow> Window)
```

[Разбор связанной реализации](symbols-0328.md#sym-327387)

<a id="sym-327396"></a>

## FSlateIMWindowRoot::UpdateChild

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 19 · prototype

```
void FSlateIMWindowRoot::UpdateChild(TSharedRef<SWidget> Child,const FSlateIMSlotData & AlignmentData)
```

[Разбор связанной реализации](symbols-0328.md#sym-327389)

<a id="sym-327397"></a>

## FSlateIMWindowRoot::IsVisible

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 20 · prototype

```
bool FSlateIMWindowRoot::IsVisible() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327390)

<a id="sym-327398"></a>

## FSlateIMWindowRoot::GetInputState

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 21 · prototype

```
FSlateIMInputState & FSlateIMWindowRoot::GetInputState()
```

[Разбор связанной реализации](symbols-0328.md#sym-327391)

<a id="sym-327399"></a>

## FSlateIMWindowRoot::GetRootTab

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 22 · prototype

```
TSharedRef<SDockTab> FSlateIMWindowRoot::GetRootTab() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327394)

<a id="sym-327400"></a>

## FSlateIMWindowRoot::UpdateWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 24 · prototype

```
void FSlateIMWindowRoot::UpdateWindow(const FStringView & Title)
```

[Разбор связанной реализации](symbols-0328.md#sym-327392)

<a id="sym-327401"></a>

## FSlateIMWindowRoot::GetWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Roots/SlateIMWindowRoot.h, строка 26 · prototype

```
TSharedPtr<SWindow> FSlateIMWindowRoot::GetWindow() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327393)

<a id="sym-327402"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSlateIM)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-327403"></a>

## FSlateIMModule::StartupModule

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM.cpp, строка 11 · function

```
void FSlateIMModule::StartupModule()
```

Передаёт управление SlateIM::FSlateIMManager::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает SlateIM::FSlateIMManager::Initialize()
```

<a id="sym-327404"></a>

## FSlateIMModule::ShutdownModule

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM.cpp, строка 16 · function

```
void FSlateIMModule::ShutdownModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-327405"></a>

## FSlateIMStyle::FSlateIMStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMStyle.cpp, строка 9 · function

```
FSlateIMStyle::FSlateIMStyle()
```

AST · строки 9–23

```
10 Инициализирует — : FSlateStyleSet(TEXT("SlateIM"))
12 Объявляет — const FName ButtonStyleName = "WindowMenuBar.Button";
14 Объявляет — FButtonStyle MenuButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>(ButtonStyleName);
15 Записывает в MenuButtonStyle.NormalPadding.Left значение 6.f
16 Записывает в MenuButtonStyle.NormalPadding.Right значение 6.f
17 Записывает в MenuButtonStyle.PressedPadding.Left значение 6.f
18 Записывает в MenuButtonStyle.PressedPadding.Right значение 6.f
20 Вызывает Set("SlateIM.MenuButton", MenuButtonStyle)
22 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-327406"></a>

## FSlateIMStyle::~FSlateIMStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMStyle.cpp, строка 25 · function

```
FSlateIMStyle::~FSlateIMStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-327407"></a>

## FSlateIMStyle::Get

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMStyle.h, строка 10 · function

```
FSlateIMStyle & FSlateIMStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FSlateIMStyle Instance;
13 Возвращает Instance
```

<a id="sym-327408"></a>

## FSlateIMStyle::FSlateIMStyle

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMStyle.h, строка 16 · prototype

```
FSlateIMStyle::FSlateIMStyle()
```

[Разбор связанной реализации](symbols-0328.md#sym-327405)

<a id="sym-327409"></a>

## FSlateIMWidgetBase::FSlateIMWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 14 · function

```
FSlateIMWidgetBase::FSlateIMWidgetBase(const FStringView & Name)
```

AST · строки 14–17

```
15 Инициализирует — : WidgetName(Name)
16 Пустое тело функции.
```

<a id="sym-327410"></a>

## FSlateIMWidgetBase::~FSlateIMWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 19 · function

```
FSlateIMWidgetBase::~FSlateIMWidgetBase()
```

AST · строки 19–25

```
21 Если (FSlateApplication::IsInitialized())
23   Вызывает DisableWidget()
```

<a id="sym-327411"></a>

## FSlateIMWidgetBase::EnableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 27 · function

```
void FSlateIMWidgetBase::EnableWidget()
```

AST · строки 27–33

```
29 Если (!TickHandle.IsValid())
31   Записывает в TickHandle значение FSlateApplication::Get().OnPreTick().AddRaw(this, &FSlateIMWidgetBase::DrawWidget)
```

<a id="sym-327412"></a>

## FSlateIMWidgetBase::DisableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 35 · function

```
void FSlateIMWidgetBase::DisableWidget()
```

AST · строки 35–42

```
37 Если (TickHandle.IsValid())
39   Вызывает FSlateApplication::Get().OnPreTick().Remove(TickHandle)
40   Вызывает TickHandle.Reset()
```

<a id="sym-327413"></a>

## FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 44 · function

```
FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase(const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 44–47

```
45 Инициализирует — : FSlateIMWidgetBase(Command) , WidgetCommand(Command, CommandHelp, FConsoleCommandDelegate::CreateRaw(this, &FSlateIMWidgetWithCommandBase::ToggleWidget))
47 Пустое тело функции.
```

<a id="sym-327414"></a>

## FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 49 · function

```
FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase(const FStringView & WidgetName,const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 49–52

```
50 Инициализирует — : FSlateIMWidgetBase(WidgetName) , WidgetCommand(Command, CommandHelp, FConsoleCommandDelegate::CreateRaw(this, &FSlateIMWidgetWithCommandBase::ToggleWidget))
52 Пустое тело функции.
```

<a id="sym-327415"></a>

## FSlateIMWindowBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 54 · function

```
void FSlateIMWindowBase::DrawWidget(float DeltaTime)
```

AST · строки 54–80

```
56 Если (!SlateIM::CanUpdateSlateIM())
58   Завершает вызов без значения
61 Объявляет — const bool bIsDrawingWindow = SlateIM::BeginWindowRoot( GetWidgetName(), { .WindowTitle = WindowTitle, .WindowSize = WindowSize, .bAlwaysOnTop = bAlwaysOnTop } );
70 Если (bIsDrawingWindow)
72   Вызывает DrawWindow(DeltaTime)
74 Вызывает SlateIM::EndRoot()
76 Если (!bIsDrawingWindow)
78   Вызывает DisableWidget()
```

<a id="sym-327416"></a>

## FSlateIMNomadTabBase::FSlateIMNomadTabBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 82 · function

```
FSlateIMNomadTabBase::FSlateIMNomadTabBase(FStringView TabTitle,const TCHAR * Command,const TCHAR * CommandHelp,FSlateIcon TabIcon)
```

AST · строки 82–97

```
83 Инициализирует — : FSlateIMWidgetWithCommandBase(TabTitle, Command, CommandHelp)
85 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(GetWidgetName(), FOnSpawnTab::CreateLambda([this, TabTitleText = FText::FromStringView(TabTitle)](const FSpawnTabArgs&) { EnableWidget(); return SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab) .Label(TabTitleText) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>) { FSlateIMWidgetWithCommandBase::DisableWidget(); TabContent.Reset(); }); })) .SetIcon(TabIcon)
```

<a id="sym-327417"></a>

## FSlateIMNomadTabBase::FSlateIMNomadTabBase::__anon9c0064d80102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 86 · function

```
FSlateIMNomadTabBase::FSlateIMNomadTabBase::__anon9c0064d80102(const FSpawnTabArgs&)
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — [this, TabTitleText = FText::FromStringView(TabTitle)]
87 Вызывает EnableWidget()
89 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab) .Label(TabTitleText) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>) { FSlateIMWidgetWithCommandBase::DisableWidget(); TabContent.Reset(); })
```

<a id="sym-327418"></a>

## FSlateIMNomadTabBase::FSlateIMNomadTabBase::__anon9c0064d80102::__anon9c0064d80202

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 94 · function

```
FSlateIMNomadTabBase::FSlateIMNomadTabBase::__anon9c0064d80102::__anon9c0064d80202(TSharedRef<SDockTab>)
```

Лямбда AST · строки 94–94

```
93 Захват лямбды — [this]
94 Вызывает FSlateIMWidgetWithCommandBase::DisableWidget()
94 Вызывает TabContent.Reset()
```

<a id="sym-327419"></a>

## FSlateIMNomadTabBase::~FSlateIMNomadTabBase

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 99 · function

```
FSlateIMNomadTabBase::~FSlateIMNomadTabBase()
```

AST · строки 99–111

```
101 Если (TSharedPtr<SDockTab> RootTabPin = RootTab.Pin())
103   Вызывает RootTabPin->SetOnTabActivated(SDockTab::FOnTabActivatedCallback())
104   Вызывает RootTabPin->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
105   Вызывает RootTabPin->RequestCloseTab()
106   Вызывает RootTab.Reset()
107   Вызывает TabContent.Reset()
110 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(GetWidgetName())
```

<a id="sym-327420"></a>

## FSlateIMNomadTabBase::DisableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 113 · function

```
void FSlateIMNomadTabBase::DisableWidget()
```

AST · строки 113–122

```
115 Если (TSharedPtr<SDockTab> RootTabPin = RootTab.Pin())
117   Вызывает RootTabPin->RequestCloseTab()
118   Вызывает RootTab.Reset()
121 Вызывает FSlateIMWidgetWithCommandBase::DisableWidget()
```

<a id="sym-327421"></a>

## FSlateIMNomadTabBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 124 · function

```
void FSlateIMNomadTabBase::DrawWidget(float DeltaTime)
```

AST · строки 124–165

```
126 Если (!SlateIM::CanUpdateSlateIM())
128   Завершает вызов без значения
131 Объявляет — TSharedPtr<SDockTab> RootTabPin = RootTab.Pin();
132 Если (!RootTabPin.IsValid())
135   Записывает в RootTab значение RootTabPin = FGlobalTabmanager::Get()->TryInvokeTab(GetWidgetName())
136   Если (!RootTabPin.IsValid())
138     Вызывает UE_LOGF(LogSlateIM, Error, "Cannot invoke tab '%ls'; disabling widget", *GetWidgetName().ToString())
139     Вызывает DisableWidget()
140     Завершает вызов без значения
144 Объявляет — TSharedPtr<SWidget> NewExposedWidget;
145 Если (SlateIM::BeginExposedRoot(GetWidgetName(), NewExposedWidget))
147   Вызывает DrawContent(DeltaTime)
149 Вызывает SlateIM::EndRoot()
151 Если (NewExposedWidget.IsValid())
153   Если (NewExposedWidget != TabContent)
155     Вызывает RootTabPin->SetContent(NewExposedWidget.ToSharedRef())
156     Записывает в TabContent значение NewExposedWidget
159 Иначе
161   Вызывает RootTabPin->RequestCloseTab()
162   Вызывает TabContent.Reset()
163   Вызывает DisableWidget()
```

<a id="sym-327422"></a>

## FSlateIMExposedBase::GetExposedWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 167 · function

```
TSharedRef<SWidget> FSlateIMExposedBase::GetExposedWidget() const
```

AST · строки 167–170

```
169 Возвращает ExposedWidget.IsValid() ? ExposedWidget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-327423"></a>

## FSlateIMExposedBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIMWidgetBase.cpp, строка 172 · function

```
void FSlateIMExposedBase::DrawWidget(float DeltaTime)
```

AST · строки 172–186

```
174 Объявляет — TSharedPtr<SWidget> NewExposedWidget;
175 Если (SlateIM::BeginExposedRoot(GetWidgetName(), NewExposedWidget))
177   Вызывает DrawContent(DeltaTime)
179 Вызывает SlateIM::EndRoot()
181 Если (NewExposedWidget != ExposedWidget)
183   Записывает в ExposedWidget значение NewExposedWidget
184   Вызывает OnExposedWidgetChanged.Broadcast(GetExposedWidget())
```

<a id="sym-327424"></a>

## SlateIM::BeginContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 17 · prototype

```
void SlateIM::BeginContainer()
```

[Разбор связанной реализации](symbols-0327.md#sym-326994)

<a id="sym-327425"></a>

## SlateIM::EndContainer

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 18 · prototype

```
void SlateIM::EndContainer()
```

[Разбор связанной реализации](symbols-0327.md#sym-326995)

<a id="sym-327426"></a>

## SlateIM::BeginStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 20 · prototype

```
void SlateIM::BeginStack(EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326996)

<a id="sym-327427"></a>

## SlateIM::EndStack

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 21 · prototype

```
void SlateIM::EndStack()
```

[Разбор связанной реализации](symbols-0327.md#sym-326997)

<a id="sym-327428"></a>

## SlateIM::BeginWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 23 · prototype

```
void SlateIM::BeginWrap(EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0327.md#sym-326998)

<a id="sym-327429"></a>

## SlateIM::EndWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 24 · prototype

```
void SlateIM::EndWrap()
```

[Разбор связанной реализации](symbols-0327.md#sym-326999)

<a id="sym-327430"></a>

## SlateIM::Image_Internal

Plugins/Experimental/SlateIM/Source/SlateIM/Private/SlateIM_Internal.h, строка 26 · prototype

```
void SlateIM::Image_Internal(const FImageParams & Params,TFunctionRef<const FSlateBrush * (const TSharedRef<SImage> &)> GetBrush)
```

[Разбор связанной реализации](symbols-0328.md#sym-327117)

<a id="sym-327431"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.cpp, строка 7 · function

```
SLATE_IMPLEMENT_WIDGET(SImButton)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-327432"></a>

## SImButton::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.cpp, строка 13 · function

```
void SImButton::Construct(const FArguments & InArgs)
```

AST · строки 13–33

```
15 Объявляет — SButton::FArguments ButtonArgs;
17 Записывает в TextBox значение SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(ButtonArgs._TextStyle) .TextShapingMethod(ButtonArgs._TextShapingMethod) .TextFlowDirection(ButtonArgs._TextFlowDirection)
23 Вызывает ButtonArgs.OnClicked(InArgs._OnClicked)
25 Операция — ButtonArgs .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ TextBox.ToSharedRef() ]
32 Вызывает SButton::Construct(ButtonArgs)
```

<a id="sym-327433"></a>

## SImButton::SetText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.cpp, строка 35 · function

```
void SImButton::SetText(const FStringView & InText)
```

AST · строки 35–38

```
37 Вызывает TextBox->SetText(FText::FromStringView(InText))
```

<a id="sym-327434"></a>

## SImButton::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.h, строка 15 · function

```
SImButton::SLATE_BEGIN_ARGS(SImButton)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-327435"></a>

## SImButton::SLATE_EVENT

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.h, строка 16 · prototype

```
SImButton::SLATE_EVENT(FOnClicked,OnClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-327436"></a>

## SImButton::SetText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImButton.h, строка 21 · prototype

```
void SImButton::SetText(const FStringView & InText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327433)

<a id="sym-327437"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.cpp, строка 7 · function

```
SLATE_IMPLEMENT_WIDGET(SImCheckBox)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-327438"></a>

## SImCheckBox::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.cpp, строка 13 · function

```
void SImCheckBox::Construct(const FArguments & InArgs)
```

AST · строки 13–24

```
15 Записывает в TextBox значение SNew(STextBlock).Visibility(EVisibility::HitTestInvisible)
16 Вызывает SCheckBox::Construct( SCheckBox::FArguments() .IsChecked(InArgs._IsChecked) .OnCheckStateChanged(InArgs._OnCheckStateChanged) [ TextBox.ToSharedRef() ] )
```

<a id="sym-327439"></a>

## SImCheckBox::SetText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.cpp, строка 26 · function

```
void SImCheckBox::SetText(const FText & InText)
```

Передаёт управление TextBox->SetText с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает TextBox->SetText(InText)
```

<a id="sym-327440"></a>

## SImCheckBox::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.h, строка 14 · function

```
SImCheckBox::SLATE_BEGIN_ARGS(SImCheckBox)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-327441"></a>

## SImCheckBox::SLATE_ATTRIBUTE

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.h, строка 15 · prototype

```
SImCheckBox::SLATE_ATTRIBUTE(ECheckBoxState,IsChecked)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-327442"></a>

## SImCheckBox::SetText

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImCheckBox.h, строка 21 · prototype

```
void SImCheckBox::SetText(const FText & InText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327439)

<a id="sym-327443"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 7 · function

```
SLATE_IMPLEMENT_WIDGET(SImGraph)
```

Границы Ctags · строки 7–11

```
10 Пустое тело функции.
```

<a id="sym-327444"></a>

## SImGraph::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 13 · function

```
void SImGraph::Construct(const FArguments & InArgs)
```

Передаёт управление SetClipping с аргументами EWidgetClipping::ClipToBounds. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
```

<a id="sym-327445"></a>

## SImGraph::BeginGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 18 · function

```
void SImGraph::BeginGraph()
```

AST · строки 18–24

```
20 Перебор — for (FSlateIMLineGraphData& LineGraph : LineGraphs)
22   Записывает в LineGraph.bIsStale значение true
```

<a id="sym-327446"></a>

## SImGraph::EndGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 26 · function

```
void SImGraph::EndGraph()
```

AST · строки 26–37

```
28 Объявляет — const int32 FirstStaleIndex = LineGraphs.IndexOfByPredicate([](const FSlateIMLineGraphData& LineGraph) { return LineGraph.bIsStale; });
33 Если (FirstStaleIndex != INDEX_NONE)
35   Вызывает LineGraphs.SetNum(FirstStaleIndex, EAllowShrinking::No)
```

<a id="sym-327447"></a>

## SImGraph::EndGraph::__anon6e9b2feb0102

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 29 · function

```
SImGraph::EndGraph::__anon6e9b2feb0102(const FSlateIMLineGraphData& LineGraph)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Возвращает LineGraph.bIsStale
```

<a id="sym-327448"></a>

## SImGraph::AddLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 39 · function

```
void SImGraph::AddLineGraph(const TArrayView<FVector2D> & Points,const SlateIM::FGraphLinePointsParams & Params)
```

AST · строки 39–53

```
41 Вызывает ensure(Params.XViewRange.HasLowerBound() && Params.XViewRange.HasUpperBound())
42 Вызывает ensure(Params.YViewRange.HasLowerBound() && Params.YViewRange.HasUpperBound())
44 Объявляет — FSlateIMLineGraphData& LineGraph = GetNextLineGraph(Params.LineColor, Params.LineThickness, Params.XViewRange, Params.YViewRange);
45 Вызывает LineGraph.NormalizedPoints.Reserve(Points.Num())
47 Перебор — for (const FVector2D& Point : Points)
49   Вызывает LineGraph.NormalizedPoints.Emplace( (Point.X - Params.XViewRange.GetLowerBound().GetValue()) / (Params.XViewRange.GetUpperBound().GetValue() - Params.XViewRange.GetLowerBound().GetValue()), (Point.Y - Params.YViewRange.GetLowerBound().GetValue()) / (Params.YViewRange.GetUpperBound().GetValue() - Params.YViewRange.GetLowerBound().GetValue()))
```

<a id="sym-327449"></a>

## SImGraph::AddLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 55 · function

```
void SImGraph::AddLineGraph(const TArrayView<double> & Values,const SlateIM::FGraphLineValuesParams & Params)
```

AST · строки 55–73

```
57 Вызывает ensure(Params.ViewRange.HasLowerBound() && Params.ViewRange.HasUpperBound())
59 Объявляет — const FDoubleRange XViewRange = FDoubleRange(0.0, static_cast<double>(Values.Num()));
61 Объявляет — FSlateIMLineGraphData& LineGraph = GetNextLineGraph(Params.LineColor, Params.LineThickness, XViewRange, Params.ViewRange);
62 Вызывает LineGraph.NormalizedPoints.Reserve(Values.Num())
64 Объявляет — double XValue = 0.0;
65 Перебор — for (double Value : Values)
67   Вызывает LineGraph.NormalizedPoints.Emplace( (XValue - XViewRange.GetLowerBound().GetValue()) / (XViewRange.GetUpperBound().GetValue() - XViewRange.GetLowerBound().GetValue()), (Value - Params.ViewRange.GetLowerBound().GetValue()) / (Params.ViewRange.GetUpperBound().GetValue() - Params.ViewRange.GetLowerBound().GetValue()))
71   Обновляет XValue операцией += с 1.0
```

<a id="sym-327450"></a>

## SImGraph::OnPaint

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 75 · function

```
int32 SImGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 75–101

```
77 Объявляет — const FVector2D WidgetSize = AllottedGeometry.GetLocalSize();
79 Объявляет — TArray<FVector2D> Points;
80 Перебор — for (const FSlateIMLineGraphData& LineGraph : LineGraphs)
82   Вызывает Points.Reset(LineGraph.NormalizedPoints.Num())
84   Перебор — for (const FVector2D& NormalizedPoint : LineGraph.NormalizedPoints)
86     Вызывает Points.Emplace(WidgetSize.X * NormalizedPoint.X, WidgetSize.Y - WidgetSize.Y * NormalizedPoint.Y)
89   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::NoPixelSnapping, LineGraph.Color, true, LineGraph.LineThickness)
100 Возвращает LayerId
```

<a id="sym-327451"></a>

## SImGraph::ComputeDesiredSize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 103 · function

```
FVector2D SImGraph::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 300, 200. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–107

```
106 Возвращает FVector2D(300, 200)
```

<a id="sym-327452"></a>

## SImGraph::GetNextLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.cpp, строка 109 · function

```
FSlateIMLineGraphData & SImGraph::GetNextLineGraph(const FLinearColor & LineColor,float LineThickness,const FDoubleRange & XViewRange,const FDoubleRange & YViewRange)
```

Границы Ctags · строки 109–133

```
111 Перебор — for (FSlateIMLineGraphData& ExistingLineGraph : LineGraphs)
113   Если (ExistingLineGraph.bIsStale)
115     Вызывает ExistingLineGraph.NormalizedPoints.Reset()
116     Записывает в ExistingLineGraph.Color значение LineColor
117     Записывает в ExistingLineGraph.LineThickness значение LineThickness
118     Записывает в ExistingLineGraph.XViewRange значение XViewRange
119     Записывает в ExistingLineGraph.YViewRange значение YViewRange
120     Записывает в ExistingLineGraph.bIsStale значение false
122     Возвращает ExistingLineGraph
126 Объявляет — FSlateIMLineGraphData NewLineGraph;
127 Записывает в NewLineGraph.Color значение LineColor
128 Записывает в NewLineGraph.LineThickness значение LineThickness
129 Записывает в NewLineGraph.XViewRange значение XViewRange
130 Записывает в NewLineGraph.YViewRange значение YViewRange
132 Возвращает LineGraphs.Emplace_GetRef(MoveTemp(NewLineGraph))
```

<a id="sym-327453"></a>

## SImGraph::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 25 · function

```
SImGraph::SLATE_BEGIN_ARGS(SImGraph)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-327454"></a>

## SImGraph::SLATE_END_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 26 · prototype

```
SImGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-327455"></a>

## SImGraph::BeginGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 30 · prototype

```
UE_API void SImGraph::BeginGraph()
```

[Разбор связанной реализации](symbols-0328.md#sym-327445)

<a id="sym-327456"></a>

## SImGraph::EndGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 31 · prototype

```
UE_API void SImGraph::EndGraph()
```

[Разбор связанной реализации](symbols-0328.md#sym-327446)

<a id="sym-327457"></a>

## SImGraph::AddLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 33 · prototype

```
UE_API void SImGraph::AddLineGraph(const TArrayView<FVector2D> & Points,const SlateIM::FGraphLinePointsParams & Params)
```

[Разбор связанной реализации](symbols-0328.md#sym-327448)

<a id="sym-327458"></a>

## SImGraph::AddLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 34 · prototype

```
UE_API void SImGraph::AddLineGraph(const TArrayView<double> & Values,const SlateIM::FGraphLineValuesParams & Params)
```

[Разбор связанной реализации](symbols-0328.md#sym-327449)

<a id="sym-327459"></a>

## SImGraph::OnPaint

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 37 · prototype

```
UE_API int32 SImGraph::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327450)

<a id="sym-327460"></a>

## SImGraph::ComputeDesiredSize

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 38 · prototype

```
UE_API FVector2D SImGraph::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327451)

<a id="sym-327461"></a>

## SImGraph::GetNextLineGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImGraph.h, строка 40 · prototype

```
FSlateIMLineGraphData & SImGraph::GetNextLineGraph(const FLinearColor & LineColor,float LineThickness,const FDoubleRange & XViewRange,const FDoubleRange & YViewRange)
```

[Разбор связанной реализации](symbols-0328.md#sym-327452)

<a id="sym-327462"></a>

## SImWrapper::~SImWrapper

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 7 · function

```
SImWrapper::~SImWrapper()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-327463"></a>

## SImWrapper::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 11 · function

```
void SImWrapper::Construct(const FArguments & InArgs)
```

AST · строки 11–19

```
13 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ InArgs._Content.Widget ]
```

<a id="sym-327464"></a>

## SImWrapper::Tick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 21 · function

```
void SImWrapper::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 21–39

```
23 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
26 Цикл — for (auto It = InputState.KeyStateMap.CreateIterator(); It; ++It)
28   Если (It.Value() == ESlateIMKeyState::Released)
30     Записывает в It.Value() значение ESlateIMKeyState::Idle
35 Если (float* MouseWheelValuePtr = InputState.AnalogValueMap.Find(EKeys::MouseWheelAxis))
37   Записывает в *MouseWheelValuePtr значение 0
```

<a id="sym-327465"></a>

## SImWrapper::SupportsKeyboardFocus

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 41 · function

```
bool SImWrapper::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-327466"></a>

## SImWrapper::OnKeyDown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 46 · function

```
FReply SImWrapper::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 46–50

```
48 Записывает в InputState.KeyStateMap.FindOrAdd(KeyEvent.GetKey()) значение (KeyEvent.IsRepeat() ? ESlateIMKeyState::Held : ESlateIMKeyState::Pressed)
49 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, KeyEvent)
```

<a id="sym-327467"></a>

## SImWrapper::OnKeyUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 52 · function

```
FReply SImWrapper::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 52–56

```
54 Записывает в InputState.KeyStateMap.FindOrAdd(KeyEvent.GetKey()) значение ESlateIMKeyState::Released
55 Возвращает SCompoundWidget::OnKeyUp(MyGeometry, KeyEvent)
```

<a id="sym-327468"></a>

## SImWrapper::OnAnalogValueChanged

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 58 · function

```
FReply SImWrapper::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & AnalogInputEvent)
```

AST · строки 58–62

```
60 Записывает в InputState.AnalogValueMap.FindOrAdd(AnalogInputEvent.GetKey()) значение AnalogInputEvent.GetAnalogValue()
61 Возвращает SCompoundWidget::OnAnalogValueChanged(MyGeometry, AnalogInputEvent)
```

<a id="sym-327469"></a>

## SImWrapper::OnMouseButtonDown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 64 · function

```
FReply SImWrapper::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 64–68

```
66 Записывает в InputState.KeyStateMap.FindOrAdd(MouseEvent.GetEffectingButton()) значение (MouseEvent.IsRepeat() ? ESlateIMKeyState::Held : ESlateIMKeyState::Pressed)
67 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-327470"></a>

## SImWrapper::OnMouseButtonDoubleClick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 70 · function

```
FReply SImWrapper::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 70–74

```
72 Записывает в InputState.KeyStateMap.FindOrAdd(MouseEvent.GetEffectingButton()) значение (MouseEvent.IsRepeat() ? ESlateIMKeyState::Held : ESlateIMKeyState::Pressed)
73 Возвращает SCompoundWidget::OnMouseButtonDoubleClick(MyGeometry, MouseEvent)
```

<a id="sym-327471"></a>

## SImWrapper::OnMouseButtonUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 76 · function

```
FReply SImWrapper::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–80

```
78 Записывает в InputState.KeyStateMap.FindOrAdd(MouseEvent.GetEffectingButton()) значение ESlateIMKeyState::Released
79 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-327472"></a>

## SImWrapper::OnMouseWheel

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 82 · function

```
FReply SImWrapper::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 82–86

```
84 Записывает в InputState.AnalogValueMap.FindOrAdd(EKeys::MouseWheelAxis) значение MouseEvent.GetWheelDelta()
85 Возвращает SCompoundWidget::OnMouseWheel(MyGeometry, MouseEvent)
```

<a id="sym-327473"></a>

## SImWrapper::OnMouseMove

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 88 · function

```
FReply SImWrapper::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 88–93

```
90 Записывает в InputState.AnalogValueMap.FindOrAdd(EKeys::MouseX) значение MouseEvent.GetCursorDelta().X
91 Записывает в InputState.AnalogValueMap.FindOrAdd(EKeys::MouseY) значение MouseEvent.GetCursorDelta().Y
92 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-327474"></a>

## SImWrapper::SetContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 95 · function

```
void SImWrapper::SetContent(const TSharedRef<SWidget> & InContent)
```

AST · строки 95–101

```
97 Операция — ChildSlot [ InContent ]
```

<a id="sym-327475"></a>

## SImWrapper::SetHAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 103 · function

```
void SImWrapper::SetHAlign(EHorizontalAlignment HAlign)
```

Передаёт управление ChildSlot.SetHorizontalAlignment с аргументами HAlign. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает ChildSlot.SetHorizontalAlignment(HAlign)
```

<a id="sym-327476"></a>

## SImWrapper::SetVAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 108 · function

```
void SImWrapper::SetVAlign(EVerticalAlignment VAlign)
```

Передаёт управление ChildSlot.SetVerticalAlignment с аргументами VAlign. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ChildSlot.SetVerticalAlignment(VAlign)
```

<a id="sym-327477"></a>

## SImWrapper::SetPadding

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.cpp, строка 113 · function

```
void SImWrapper::SetPadding(TAttribute<FMargin> InPadding)
```

Передаёт управление ChildSlot.SetPadding с аргументами InPadding. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ChildSlot.SetPadding(InPadding)
```

<a id="sym-327478"></a>

## SImWrapper::SLATE_BEGIN_ARGS

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 13 · function

```
SImWrapper::SLATE_BEGIN_ARGS(SImWrapper)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-327479"></a>

## SImWrapper::SLATE_DEFAULT_SLOT

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 15 · prototype

```
SImWrapper::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-327480"></a>

## SImWrapper::Construct

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 20 · prototype

```
UE_API void SImWrapper::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0328.md#sym-327463)

<a id="sym-327481"></a>

## SImWrapper::Tick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 22 · prototype

```
UE_API void SImWrapper::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327464)

<a id="sym-327482"></a>

## SImWrapper::SupportsKeyboardFocus

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 24 · prototype

```
UE_API bool SImWrapper::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327465)

<a id="sym-327483"></a>

## SImWrapper::OnKeyDown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 26 · prototype

```
UE_API FReply SImWrapper::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327466)

<a id="sym-327484"></a>

## SImWrapper::OnKeyUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 27 · prototype

```
UE_API FReply SImWrapper::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327467)

<a id="sym-327485"></a>

## SImWrapper::OnAnalogValueChanged

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 28 · prototype

```
UE_API FReply SImWrapper::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & AnalogInputEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327468)

<a id="sym-327486"></a>

## SImWrapper::OnMouseButtonDown

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 29 · prototype

```
UE_API FReply SImWrapper::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327469)

<a id="sym-327487"></a>

## SImWrapper::OnMouseButtonDoubleClick

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 30 · prototype

```
UE_API FReply SImWrapper::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327470)

<a id="sym-327488"></a>

## SImWrapper::OnMouseButtonUp

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 31 · prototype

```
UE_API FReply SImWrapper::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327471)

<a id="sym-327489"></a>

## SImWrapper::OnMouseWheel

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 32 · prototype

```
UE_API FReply SImWrapper::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327472)

<a id="sym-327490"></a>

## SImWrapper::OnMouseMove

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 33 · prototype

```
UE_API FReply SImWrapper::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327473)

<a id="sym-327491"></a>

## SImWrapper::SetContent

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 35 · prototype

```
UE_API void SImWrapper::SetContent(const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0328.md#sym-327474)

<a id="sym-327492"></a>

## SImWrapper::SetHAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 36 · prototype

```
UE_API void SImWrapper::SetHAlign(EHorizontalAlignment HAlign)
```

[Разбор связанной реализации](symbols-0328.md#sym-327475)

<a id="sym-327493"></a>

## SImWrapper::SetVAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 37 · prototype

```
UE_API void SImWrapper::SetVAlign(EVerticalAlignment VAlign)
```

[Разбор связанной реализации](symbols-0328.md#sym-327476)

<a id="sym-327494"></a>

## SImWrapper::SetPadding

Plugins/Experimental/SlateIM/Source/SlateIM/Private/Widgets/SImWrapper.h, строка 38 · prototype

```
UE_API void SImWrapper::SetPadding(TAttribute<FMargin> InPadding)
```

[Разбор связанной реализации](symbols-0328.md#sym-327477)

<a id="sym-327495"></a>

## FSlateImTextFilter::FSlateImTextFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 18 · prototype

```
FSlateImTextFilter::FSlateImTextFilter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-327496"></a>

## FSlateImTextFilter::~FSlateImTextFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 20 · prototype

```
FSlateImTextFilter::~FSlateImTextFilter()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-327497"></a>

## FSlateImTextFilter::Filter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 28 · function

```
TArray<ArrayItemType> FSlateImTextFilter::Filter(const TArray<ArrayItemType> & InArray) const
```

AST · строки 28–39

```
30 Если (!TextFilter.IsValid())
32   Возвращает InArray
35 Возвращает InArray.FilterByPredicate([this](const ArrayItemType& Item) { return TextFilter->PassesFilter(Item); })
```

<a id="sym-327498"></a>

## FSlateImTextFilter::Filter::__anona0cfa79a0102

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 36 · function

```
FSlateImTextFilter::Filter::__anona0cfa79a0102(const ArrayItemType& Item)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает TextFilter->PassesFilter(Item)
```

<a id="sym-327499"></a>

## FSlateIMStringFilter::FSlateIMStringFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 61 · function

```
FSlateIMStringFilter::FSlateIMStringFilter()
```

AST · строки 61–71

```
65 Записывает в TextFilter значение MakeShared<TTextFilter<const FString&>>( TTextFilter<const FString&>::FItemToStringArray::CreateLambda([](const FString& InString, TArray<FString>& OutStrings) { OutStrings.Add(InString); }) )
```

<a id="sym-327500"></a>

## FSlateIMStringFilter::FSlateIMStringFilter::__anona0cfa79a0202

Plugins/Experimental/SlateIM/Source/SlateIM/Public/Misc/SlateIMStringFilter.h, строка 67 · function

```
FSlateIMStringFilter::FSlateIMStringFilter::__anona0cfa79a0202(const FString& InString, TArray<FString>& OutStrings)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Вызывает OutStrings.Add(InString)
```

<a id="sym-327501"></a>

## FSlateIMModule::StartupModule

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 56 · prototype

```
void FSlateIMModule::StartupModule()
```

[Разбор связанной реализации](symbols-0328.md#sym-327403)

<a id="sym-327502"></a>

## FSlateIMModule::ShutdownModule

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 57 · prototype

```
void FSlateIMModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0328.md#sym-327404)

<a id="sym-327503"></a>

## SlateIM::BeginWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 80 · prototype

```
bool SlateIM::BeginWindowRoot(FName UniqueName,const FStringView & WindowTitle,FVector2f WindowSize,bool bShouldReopen=false)
```

[Разбор связанной реализации](symbols-0328.md#sym-327072)

Комментарий исходника

```
Begins a new floating window root

Please use the method below with the struct parameter.

@param UniqueName a unique name to identify this window
@param WindowTitle The name of the window. This will also be displayed in the windows title bar
@param WindowSize The size to open the window at (does not update the size of an existing window)
@param bShouldReopen (optional) If this window was created with a previous call to BeginWindow and then closed, passing in true will reopen the window and false will leave it closed. If the window has never been seen this parameter does nothing and the window will open

@return the current window state. True if open, false if closed or not updating

@note Consider using FSlateIMWindowBase to handle creating and updating your Slate IM Window
```

<a id="sym-327504"></a>

## SlateIM::BeginWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 92 · prototype

```
bool SlateIM::BeginWindowRoot(FName UniqueName,const FWindowParams & Params={})
```

[Разбор связанной реализации](symbols-0328.md#sym-327073)

Комментарий исходника

```
Begins a new floating window root

@param UniqueName a unique name to identify this window
@param Params (optional) Additional parameters to create the window.

@return the current window state. True if open, false if closed or not updating

@note Consider using FSlateIMWindowBase to handle creating and updating your Slate IM Window
```

<a id="sym-327505"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 108 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,UGameViewportClient * ViewportClient,const FViewportRootLayout & Layout)
```

[Разбор связанной реализации](symbols-0328.md#sym-327074)

Комментарий исходника

```
Begins a new root in the game viewport

Please use the method below with the struct-parameter.

@param UniqueName a globally unique name to identify this root
@param ViewportClient the viewport client to add the widget to
@param Layout How to lay out the root within the viewport

@return Whether the root is valid and updating
```

<a id="sym-327506"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 119 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,UGameViewportClient * ViewportClient,const FViewportParams & Params=FViewportParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327075)

Комментарий исходника

```
Begins a new root in the game viewport

@param UniqueName a globally unique name to identify this root
@param ViewportClient the viewport client to add the widget to
@param Params (optional) Additional parameters to create the root.

@return Whether the root is valid and updating
```

<a id="sym-327507"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 132 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,ULocalPlayer * LocalPlayer,const FViewportRootLayout & Layout)
```

[Разбор связанной реализации](symbols-0328.md#sym-327076)

Комментарий исходника

```
Begins a new root in the provided player's viewport

Please use the method below with the struct-parameter.

@param UniqueName a globally unique name to identify this root
@param LocalPlayer the player whose viewport to add the widget to
@param Layout How to lay out the root within the viewport

@return Whether the root is valid and updating
```

<a id="sym-327508"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 143 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,ULocalPlayer * LocalPlayer,const FViewportParams & Params=FViewportParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327077)

Комментарий исходника

```
Begins a new root in the provided player's viewport

@param UniqueName a globally unique name to identify this root
@param LocalPlayer the player whose viewport to add the widget to
@param Params (optional) Additional parameters to create the root.

@return Whether the root is valid and updating
```

<a id="sym-327509"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 160 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,TSharedPtr<IAssetViewport> AssetViewport,const FViewportRootLayout & Layout)
```

[Разбор связанной реализации](symbols-0328.md#sym-327078)

Комментарий исходника

```
Begins a SlateIM root in the provided in editor viewport

Please use the method below with the struct-parameter.

@param UniqueName Unique identifier for this root. Must be globally unique within the same editor session
@param AssetViewport The editor viewpor to add the SlateIM content to
@param Layout How to lay out the root within the viewport

@return Whether the root is valid and updating

@note Not available in BPFL: TSharedPtr<IAssetViewport> is not Blueprint-compatible
```

<a id="sym-327510"></a>

## SlateIM::BeginViewportRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 173 · prototype

```
bool SlateIM::BeginViewportRoot(FName UniqueName,TSharedPtr<IAssetViewport> AssetViewport,const FViewportParams & Params=FViewportParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327079)

Комментарий исходника

```
Begins a SlateIM root in the provided in editor viewport

@param UniqueName Unique identifier for this root. Must be globally unique within the same editor session
@param AssetViewport The editor viewpor to add the SlateIM content to
@param Params (optional) Additional parameters to create the root.

@return Whether the root is valid and updating

@note Not available in BPFL: TSharedPtr<IAssetViewport> is not Blueprint-compatible
```

<a id="sym-327511"></a>

## SlateIM::BeginExposedRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 187 · prototype

```
bool SlateIM::BeginExposedRoot(FName UniqueName,TSharedPtr<SWidget> & OutSlateIMWidget)
```

[Разбор связанной реализации](symbols-0328.md#sym-327080)

Комментарий исходника

```
Begins a SlateIM root that exposes a slate widget for embedding in other Slate hierarchies

@param UniqueName a globally unique name to identify this root
@param OutSlateIMWidget where to output the resulting SlateIM widget to

@return Whether the root is valid and updating

@note Consider using FSlateIMExposedBase to handle creating and updating your Slate IM exposed widget
@note Not available in BPFL: TSharedPtr<SWidget> is not Blueprint-compatible
```

<a id="sym-327512"></a>

## SlateIM::EndRoot

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 192 · prototype

```
void SlateIM::EndRoot()
```

[Разбор связанной реализации](symbols-0328.md#sym-327081)

Комментарий исходника

```
Ends any Root type, must always be called regardless of the result of the Begin function
```

<a id="sym-327513"></a>

## SlateIM::BeginHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 201 · prototype

```
void SlateIM::BeginHorizontalStack(bool bMaximizeContent=false)
```

[Разбор связанной реализации](symbols-0327.md#sym-327000)

Комментарий исходника

```
Begins a horizontally stacked container. All widgets created within the Horizontal Stack container will be placed in-order left-to-right

@param bMaximizeContent (optional) Maximize() the contents of the stack
```

<a id="sym-327514"></a>

## SlateIM::EndHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 203 · prototype

```
void SlateIM::EndHorizontalStack()
```

[Разбор связанной реализации](symbols-0328.md#sym-327001)

<a id="sym-327515"></a>

## SlateIM::BeginVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 210 · prototype

```
void SlateIM::BeginVerticalStack(bool bMaximizeContent=false)
```

[Разбор связанной реализации](symbols-0328.md#sym-327002)

Комментарий исходника

```
Begins a vertically stacked container. All widgets created within the Vertical Stack container will be placed in-order top-to-bottom

@param bMaximizeContent (optional) Maximize() the contents of the stack
```

<a id="sym-327516"></a>

## SlateIM::EndVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 211 · prototype

```
void SlateIM::EndVerticalStack()
```

[Разбор связанной реализации](symbols-0328.md#sym-327003)

<a id="sym-327517"></a>

## SlateIM::BeginHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 221 · prototype

```
void SlateIM::BeginHorizontalWrap(bool bMaximizeContent=false)
```

[Разбор связанной реализации](symbols-0328.md#sym-327004)

Комментарий исходника

```
Begins a horizontally wrapped container. All widgets created within the Horizontal Wrap container will be placed in-order left-to-right until the allotted width is filled,
then the content will begin a new line and so-on.

@param bMaximizeContent (optional) Maximize() the contents of the wrap

@note Wrap box children are always AutoSize and do not support Fill
```

<a id="sym-327518"></a>

## SlateIM::EndHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 223 · prototype

```
void SlateIM::EndHorizontalWrap()
```

[Разбор связанной реализации](symbols-0328.md#sym-327005)

<a id="sym-327519"></a>

## SlateIM::BeginVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 233 · prototype

```
void SlateIM::BeginVerticalWrap(bool bMaximizeContent=false)
```

[Разбор связанной реализации](symbols-0328.md#sym-327006)

Комментарий исходника

```
Begins a vertically wrapped container. All widgets created within the Vertical Wrap container will be placed in-order top-to-bottom until the allotted height is filled,
then the content will begin a new column and so-on.

@param bMaximizeContent (optional) Maximize() the contents of the wrap

@note Wrap container children are always AutoSize and do not support Fill
```

<a id="sym-327520"></a>

## SlateIM::EndVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 235 · prototype

```
void SlateIM::EndVerticalWrap()
```

[Разбор связанной реализации](symbols-0328.md#sym-327007)

<a id="sym-327521"></a>

## SlateIM::BeginTable

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 246 · prototype

```
void SlateIM::BeginTable(const FTableViewStyle * InStyle,const FTableRowStyle * InRowStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327026)

Комментарий исходника

```
Begin a Table container. The contents are automatically scrollable if the table is sized smaller than all its content.

Please use the method below with the struct-parameter.

@param InStyle A Table View Style to override the default style. Changes to the style after the first invocation are not reflected,
			  provide a new style object to update the visuals at runtime
@param InRowStyle (optional) A Table Row Style to override the default table row style. Changing the style only affects new table rows.
```

<a id="sym-327522"></a>

## SlateIM::BeginTable

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 253 · prototype

```
void SlateIM::BeginTable(const FTableParams & Params=FTableParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327027)

Комментарий исходника

```
Begin a Table container. The contents are automatically scrollable if the table is sized smaller than all its content.

@param Params (optional) Additional parameters to create the table.
```

<a id="sym-327523"></a>

## SlateIM::EndTable

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 258 · prototype

```
void SlateIM::EndTable()
```

[Разбор связанной реализации](symbols-0328.md#sym-327028)

Комментарий исходника

```
End the current Table container.
```

<a id="sym-327524"></a>

## SlateIM::BeginTableHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 263 · prototype

```
void SlateIM::BeginTableHeader()
```

[Разбор связанной реализации](symbols-0328.md#sym-327029)

Комментарий исходника

```
Starts the header. Call this before adding any content to the table.
```

<a id="sym-327525"></a>

## SlateIM::EndTableHeader

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 268 · prototype

```
void SlateIM::EndTableHeader()
```

[Разбор связанной реализации](symbols-0328.md#sym-327030)

Комментарий исходника

```
Ends the table header.
```

<a id="sym-327526"></a>

## SlateIM::NextTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 277 · prototype

```
void SlateIM::NextTableColumn(const FName & ColumnID)
```

[Разбор связанной реализации](symbols-0328.md#sym-327031)

Комментарий исходника

```
Moves to the next column. Allows fine control of the column body.

@param ColumnID The name to use as ID for the column

@note Table columns support SetToolTip, HAlign, and VAlign. See FixedTableColumnWidth() and InitialTableColumnWidth() for size options.
```

<a id="sym-327527"></a>

## SlateIM::AddTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 287 · prototype

```
void SlateIM::AddTableColumn(const FName & ColumnID,const FStringView & ColumnLabel)
```

[Разбор связанной реализации](symbols-0328.md#sym-327032)

Комментарий исходника

```
Adds a column and immediately ends it with the given label as its body.

Please use the method below with the struct-parameter.

@param ColumnID The name to use as ID for the column
@param ColumnLabel Added a default label to the column
```

<a id="sym-327528"></a>

## SlateIM::AddTableColumn

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 295 · prototype

```
void SlateIM::AddTableColumn(const FName & ColumnID,const FTableColumnParams & Params=FTableColumnParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327033)

Комментарий исходника

```
Adds a column and immediately ends it with the given label as its body.

@param ColumnID The name to use as ID for the column
@param Params (optional) Additional parameters to create the column
```

<a id="sym-327529"></a>

## SlateIM::FixedTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 302 · prototype

```
void SlateIM::FixedTableColumnWidth(float Width)
```

[Разбор связанной реализации](symbols-0328.md#sym-327034)

Комментарий исходника

```
Set the column to a fixed width, not resizable by users. Call this before calling AddTableColumn().

@param Width The fixed width of the column
```

<a id="sym-327530"></a>

## SlateIM::InitialTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 309 · prototype

```
void SlateIM::InitialTableColumnWidth(float Width)
```

[Разбор связанной реализации](symbols-0328.md#sym-327035)

Комментарий исходника

```
Set the column to an initial width, which can then be resized by users. Call this before calling AddTableColumn().

@param Width The initial width of the column
```

<a id="sym-327531"></a>

## SlateIM::BeginTableBody

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 314 · prototype

```
void SlateIM::BeginTableBody()
```

[Разбор связанной реализации](symbols-0328.md#sym-327036)

Комментарий исходника

```
Starts a table body.
```

<a id="sym-327532"></a>

## SlateIM::EndTableBody

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 319 · prototype

```
void SlateIM::EndTableBody()
```

[Разбор связанной реализации](symbols-0328.md#sym-327037)

Комментарий исходника

```
Ends a table body.
```

<a id="sym-327533"></a>

## SlateIM::NextTableCell

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 330 · prototype

```
bool SlateIM::NextTableCell(bool * bOutRowSelected=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327038)

Комментарий исходника

```
Begin the content for the next table cell. The column and row are tracked internally based on the number of columns.

@param bOutRowSelected (optional) If supplied, will return true if the row this cell belongs to is selected.

@return Whether the contents of this table cell are visible. When false, the content can be skipped to save cycles.

@note There is no "End" function counterpart to this call. This function supports the various slot functions (Padding, HAlign, VAlign, Min/Max Width/Height, etc).
```

<a id="sym-327534"></a>

## SlateIM::BeginTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 346 · prototype

```
bool SlateIM::BeginTableRowChildren(uint32 ParentRowId,bool bDefaultExpanded=false)
```

[Разбор связанной реализации](symbols-0328.md#sym-327039)

Комментарий исходника

```
Begin adding content as a child to the current table row. NextTableCell() must still be called after this function.
If the table is a tree, a unique row id must be provided when starting a new set of child rows so that the expansion
state of the parent row is saved. Not providing a row id will cause the parent row to revert to the default expansion
state if its grandparent row is closed.

Please use the method below with the struct-parameter.

@param ParentRowId Id of the parent row. 0 to disable state saving. Row ids must be unique to its parent.
@param bDefaultExpanded (optional) Set the default expansion state of the parent (whether the children following are visible.)
  Only applies to rows with a parent id.

@return Whether the parent row is expanded or not. When false, the child content can be skipped to save cycles.
```

<a id="sym-327535"></a>

## SlateIM::BeginTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 358 · prototype

```
bool SlateIM::BeginTableRowChildren(const FTableRowChildrenParams & Params=FTableRowChildrenParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327040)

Комментарий исходника

```
Begin adding content as a child to the current table row. NextTableCell() must still be called after this function.
If the table is a tree, a unique row id must be provided when starting a new set of child rows so that the expansion
state of the parent row is saved. Not providing a row id will cause the parent row to revert to the default expansion
state if its grandparent row is closed.

@param Params (optional) Additional parameters to create the table children.

@return Whether the parent row is expanded or not. When false, the child content can be skipped to save cycles.
```

<a id="sym-327536"></a>

## SlateIM::EndTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 363 · prototype

```
void SlateIM::EndTableRowChildren()
```

[Разбор связанной реализации](symbols-0328.md#sym-327041)

Комментарий исходника

```
Stop adding child content to the parent row. This must be called no matter the result of BeginTableRowChildren()
```

<a id="sym-327537"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 375 · prototype

```
void SlateIM::BeginBorder(const FSlateBrush * BorderBrush,EOrientation Orientation,bool bAbsorbMouse=true,FMargin ContentPadding=FMargin (2.0f))
```

[Разбор связанной реализации](symbols-0328.md#sym-327008)

Комментарий исходника

```
Begin a container with a background image.

Please use the method below with the struct-parameter.

@param BorderBrush The brush to use as the background for this container
@param Orientation Which direction the contents of the container should flow
@param bAbsorbMouse (optional) Whether the container should handle all mouse inputs
@param ContentPadding (optional) How much to pad the contents of the container
```

<a id="sym-327538"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 383 · prototype

```
void SlateIM::BeginBorder(const FSlateBrush * BorderBrush,const FBorderParams & Params=FBorderParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327009)

Комментарий исходника

```
Begin a container with a background image.

@param BorderBrush The brush to use as the background for this container
@param Params (optional) Additional params to create the border
```

<a id="sym-327539"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 395 · prototype

```
void SlateIM::BeginBorder(const FName BorderStyleName,EOrientation Orientation,bool bAbsorbMouse=true,FMargin ContentPadding=FMargin (2.0f))
```

[Разбор связанной реализации](symbols-0328.md#sym-327010)

Комментарий исходника

```
Begin a container with a background image.

Please use the method below with the struct-parameter.

@param BorderStyleName The name of the brush in FAppStyle to use as the background for this container
@param Orientation Which direction the contents of the container should flow
@param bAbsorbMouse (optional) Whether the container should handle all mouse inputs
@param ContentPadding (optional) How much to pad the contents of the container
```

<a id="sym-327540"></a>

## SlateIM::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 403 · prototype

```
void SlateIM::BeginBorder(const FName BorderStyleName,const FBorderParams & Params=FBorderParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327011)

Комментарий исходника

```
Begin a container with a background image.

@param BorderStyleName The name of the brush in FAppStyle to use as the background for this container
@param Params (optional) Additional params to create the border
```

<a id="sym-327541"></a>

## SlateIM::EndBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 405 · prototype

```
void SlateIM::EndBorder()
```

[Разбор связанной реализации](symbols-0328.md#sym-327012)

<a id="sym-327542"></a>

## SlateIM::BeginScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 416 · prototype

```
bool SlateIM::BeginScrollBox(EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0328.md#sym-327013)

Комментарий исходника

```
Begins a container that will allow the user to scroll when its content is larger than the allotted space.

Please use the method below with the struct-parameter.

@param Orientation Which direction content should flow and scroll

@return Whether the user scroll the content this frame
```

<a id="sym-327543"></a>

## SlateIM::BeginScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 425 · prototype

```
bool SlateIM::BeginScrollBox(const FScrollBoxParams & Params=FScrollBoxParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327014)

Комментарий исходника

```
Begins a container that will allow the user to scroll when its content is larger than the allotted space.

@param Params (optional) Additional parameters to create the scroll box

@return Whether the user scroll the content this frame
```

<a id="sym-327544"></a>

## SlateIM::EndScrollBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 427 · prototype

```
void SlateIM::EndScrollBox()
```

[Разбор связанной реализации](symbols-0328.md#sym-327016)

<a id="sym-327545"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 439 · prototype

```
void SlateIM::BeginPopUp(const FName BorderStyleName,EOrientation Orientation,bool bAbsorbMouse=true,FMargin ContentPadding=FMargin (2.0f))
```

[Разбор связанной реализации](symbols-0328.md#sym-327018)

Комментарий исходника

```
Begin a container with a background image.

Please use the method below with the struct-parameter.

@param BorderStyleName The name of the brush in FAppStyle to use as the background for this container
@param Orientation Which direction the contents of the container should flow
@param bAbsorbMouse (optional) Whether the container should handle all mouse inputs
@param ContentPadding (optional) How much to pad the contents of the container
```

<a id="sym-327546"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 447 · prototype

```
void SlateIM::BeginPopUp(const FName BorderStyleName=TEXT ("ToolPanel.GroupBorder"),const FPopUpParams & Params=FPopUpParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327017)

Комментарий исходника

```
Begin a container with a background image.

@param BorderStyleName The name of the brush in FAppStyle to use as the background for this container
@param Params (optional) Additional parameters to create the border
```

<a id="sym-327547"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 459 · prototype

```
void SlateIM::BeginPopUp(const FSlateBrush * BorderBrush,EOrientation Orientation,bool bAbsorbMouse=true,FMargin ContentPadding=FMargin (2.0f))
```

[Разбор связанной реализации](symbols-0328.md#sym-327019)

Комментарий исходника

```
Begin a container with a background image.

Please use the method below with the struct-parameter.

@param BorderBrush The brush to use as the background for this container
@param Orientation Which direction the contents of the container should flow
@param bAbsorbMouse (optional) Whether the container should handle all mouse inputs
@param ContentPadding (optional) How much to pad the contents of the container
```

<a id="sym-327548"></a>

## SlateIM::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 467 · prototype

```
void SlateIM::BeginPopUp(const FSlateBrush * BorderBrush,const FPopUpParams & Params=FPopUpParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327020)

Комментарий исходника

```
Begin a container with a background image.

@param BorderBrush The brush to use as the background for this container
@param Params (optional) Additional params to create the border
```

<a id="sym-327549"></a>

## SlateIM::EndPopUp

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 469 · prototype

```
void SlateIM::EndPopUp()
```

[Разбор связанной реализации](symbols-0328.md#sym-327021)

<a id="sym-327550"></a>

## SlateIM::Padding

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 478 · prototype

```
void SlateIM::Padding(const FMargin NextPadding)
```

[Разбор связанной реализации](symbols-0328.md#sym-327082)

Комментарий исходника

```
Sets the padding for the next widget

@param NextPadding The padding to apply to the next widget
```

<a id="sym-327551"></a>

## SlateIM::HAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 485 · prototype

```
void SlateIM::HAlign(EHorizontalAlignment NextAlignment)
```

[Разбор связанной реализации](symbols-0328.md#sym-327083)

Комментарий исходника

```
Sets the horizontal alignment for the next widget

@param NextAlignment The alignment to apply to the next widget
```

<a id="sym-327552"></a>

## SlateIM::VAlign

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 491 · prototype

```
void SlateIM::VAlign(EVerticalAlignment NextAlignment)
```

[Разбор связанной реализации](symbols-0328.md#sym-327084)

Комментарий исходника

```
Sets the vertical alignment for the next widget

@param NextAlignment The alignment to apply to the next widget
```

<a id="sym-327553"></a>

## SlateIM::AutoSize

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 496 · prototype

```
void SlateIM::AutoSize()
```

[Разбор связанной реализации](symbols-0328.md#sym-327085)

Комментарий исходника

```
Set the next slot to AutoSize to its content
```

<a id="sym-327554"></a>

## SlateIM::Fill

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 503 · prototype

```
void SlateIM::Fill()
```

[Разбор связанной реализации](symbols-0328.md#sym-327086)

Комментарий исходника

```
Sets the next slot to Fill the remaining space in its container

@note The filled space is shared equally with any other slots set to Fill the same container
```

<a id="sym-327555"></a>

## SlateIM::MinWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 510 · prototype

```
void SlateIM::MinWidth(float InMinWidth)
```

[Разбор связанной реализации](symbols-0328.md#sym-327087)

Комментарий исходника

```
Set the minimum width the next slot can have.

@param InMinWidth The minimum width for the next slot
```

<a id="sym-327556"></a>

## SlateIM::MinHeight

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 518 · prototype

```
void SlateIM::MinHeight(float InMinHeight)
```

[Разбор связанной реализации](symbols-0328.md#sym-327088)

<a id="sym-327557"></a>

## SlateIM::MaxWidth

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 525 · prototype

```
void SlateIM::MaxWidth(float InMaxWidth)
```

[Разбор связанной реализации](symbols-0328.md#sym-327089)

<a id="sym-327558"></a>

## SlateIM::MaxHeight

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 531 · prototype

```
void SlateIM::MaxHeight(float InMaxHeight)
```

[Разбор связанной реализации](symbols-0328.md#sym-327090)

Комментарий исходника

```
Set the maximum height the next slot can have.

@param InMaxHeight The maximum height for the next slot
```

<a id="sym-327559"></a>

## SlateIM::Maximize

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 536 · prototype

```
void SlateIM::Maximize()
```

[Разбор связанной реализации](symbols-0328.md#sym-327091)

Комментарий исходника

```
Set the alignments to Fill and removes autosize.
```

<a id="sym-327560"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 549 · prototype

```
void SlateIM::Text(const FStringView & InText,const FTextBlockStyle * TextStyle)
```

[Разбор связанной реализации](symbols-0328.md#sym-327109)

Комментарий исходника

```
Display a string of text

Please use the method below with the struct-parameter.

@param InText The text string to display
@param TextStyle A Text Block Style to override the default style. Changes to the style after the first invocation are not reflected,
				provide a new style object to update the visuals at runtime
```

<a id="sym-327561"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 561 · prototype

```
void SlateIM::Text(const FStringView & InText,FSlateColor Color,const FTextBlockStyle * TextStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327110)

Комментарий исходника

```
Display a colored string of text

Please use the method below with the struct-parameter.

@param InText The text string to display
@param Color The color to display the text as
@param TextStyle (optional) A Text Block Style to override the default style. Changes to the style after the first invocation are not reflected,
				provide a new style object to update the visuals at runtime
```

<a id="sym-327562"></a>

## SlateIM::Text

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 569 · prototype

```
void SlateIM::Text(const FStringView & InText,const FTextParams & Params=FTextParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327111)

Комментарий исходника

```
Display a string of text

@param InText The text string to display
@param Params (optional) Additional parameters to create the text.
```

<a id="sym-327563"></a>

## SlateIM::EditableText

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 581 · prototype

```
bool SlateIM::EditableText(FString & InOutText,const FStringView & HintText,const FEditableTextBoxStyle * TextStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327113)

Комментарий исходника

```
Create a text input field

@param InOutText The text that is in the input field. Can have a default value
@param HintText The hint text to display when the input field is empty
@param TextStyle (optional) An Editable Text Box Style to override the default style. Changes to the style after the first invocation are not reflected,
				provide a new style object to update the visuals at runtime
				
@return Whether the user changed or committed text this frame
```

<a id="sym-327564"></a>

## SlateIM::EditableText

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 591 · prototype

```
bool SlateIM::EditableText(FString & InOutText,const FEditableTextParams & Params=FEditableTextParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327114)

Комментарий исходника

```
Create a text input field

@param InOutText The text that is in the input field. Can have a default value
@param Params (optional) Additional parameters to create the widget

@return Whether the user changed or committed text this frame
```

<a id="sym-327565"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 600 · prototype

```
void SlateIM::Image(const FSlateBrush * ImageBrush,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327118)

Комментарий исходника

```
Display a brush

@param ImageBrush The brush to display
@param ColorAndOpacity The color to tint the brush
@param DesiredSize (optional) Override the desired size to display the brush at
```

<a id="sym-327566"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 608 · prototype

```
void SlateIM::Image(const FSlateBrush * ImageBrush,const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327120)

Комментарий исходника

```
Display a brush

@param ImageBrush The brush to display
@param Params (optional) Additional parameters to display the image
```

<a id="sym-327567"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 619 · prototype

```
void SlateIM::Image(const FName ImageStyleName,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327122)

Комментарий исходника

```
Display a slate style brush

Please use the method below with the struct-parameter.

@param ImageStyleName The named of the brush to display from FAppStyle
@param ColorAndOpacity The color to tint the brush
@param DesiredSize (optional) Override the desired size to display the brush at
```

<a id="sym-327568"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 627 · prototype

```
void SlateIM::Image(const FName ImageStyleName,const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327123)

Комментарий исходника

```
Display a slate style brush

@param ImageStyleName The named of the brush to display from FAppStyle
@param Params (optional) Additional parameters to display the image
```

<a id="sym-327569"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 637 · prototype

```
void SlateIM::Image(const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327124)

Комментарий исходника

```
Display a colored box

Please use the method below with the struct-parameter.

@param ColorAndOpacity The color to display
@param DesiredSize (optional) Override the desired size to display the box at
```

<a id="sym-327570"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 644 · prototype

```
void SlateIM::Image(const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327125)

Комментарий исходника

```
Display a colored box

@param Params (optional) Additional parameters to display the block (including the color)
```

<a id="sym-327571"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 657 · prototype

```
void SlateIM::Image(UTexture2D * ImageTexture,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327126)

<a id="sym-327572"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 665 · prototype

```
void SlateIM::Image(UTexture2D * ImageTexture,const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327127)

Комментарий исходника

```
Display a texture

@param ImageTexture The texture to display
@param Params (optional) Additional parameters to display the image
```

<a id="sym-327573"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 677 · prototype

```
void SlateIM::Image(UTextureRenderTarget2D * ImageRenderTarget,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327130)

<a id="sym-327574"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 685 · prototype

```
void SlateIM::Image(UTextureRenderTarget2D * ImageRenderTarget,const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327131)

Комментарий исходника

```
Display a render target texture

@param ImageRenderTarget The render target texture to display
@param Params (optional) Additional parameters to display the image
```

<a id="sym-327575"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 697 · prototype

```
void SlateIM::Image(UMaterialInterface * ImageMaterial,FVector2D BrushSize,const FSlateColor & ColorAndOpacity,FVector2D DesiredSize=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-0328.md#sym-327134)

Комментарий исходника

```
Display a material

Please use the method below with the struct-parameter.

@param ImageMaterial The material to display
@param BrushSize The size to create the internal brush with
@param ColorAndOpacity The color to tint the brush
@param DesiredSize (optional) Override the desired size to display the brush at
```

<a id="sym-327576"></a>

## SlateIM::Image

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 706 · prototype

```
void SlateIM::Image(UMaterialInterface * ImageMaterial,FVector2D BrushSize,const FImageParams & Params=FImageParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327135)

Комментарий исходника

```
Display a material

@param ImageMaterial The material to display
@param BrushSize The size to create the internal brush with
@param Params (optional) Additional parameters to display the image
```

<a id="sym-327577"></a>

## SlateIM::Button

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 721 · prototype

```
bool SlateIM::Button(const FStringView & InText,const bool bEnabled,const FButtonStyle * InStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327139)

Комментарий исходника

```
Display a button with text

Please use the method below with the struct-parameter.

@param InText The text to display on the button
@param bEnabled Indicate if the button is enabled or not (grayed)
@param InStyle (optional) A Button Style to override the default style. Changes to the style after the first invocation are not reflected,
			  provide a new style object to update the visuals at runtime
				
@return Whether the user clicked the button this frame
```

<a id="sym-327578"></a>

## SlateIM::Button

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 730 · prototype

```
bool SlateIM::Button(const FStringView & InText,const FButtonParams & Params=FButtonParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327140)

Комментарий исходника

```
@param InText The text to display on the button
@param Params (optional) Additional parameters to create the button

@return Whether the user clicked the button this frame
```

<a id="sym-327579"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 744 · prototype

```
bool SlateIM::CheckBox(const FStringView & InLabel,bool & InOutCurrentState,const FCheckBoxStyle * CheckBoxStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327142)

Комментарий исходника

```
Display a two-state checkbox

Please use the method below with the struct-parameter.

@param InLabel The label for the checkbox
@param InOutCurrentState The current state of the checkbox. Can provide a default value.
@param CheckBoxStyle (optional) A Checkbox Style to override the default style. Changes to the style after the first invocation are not reflected,
					provide a new style object to update the visuals at runtime
				
@return Whether the user changed the state of the checkbox this frame
```

<a id="sym-327580"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 754 · prototype

```
bool SlateIM::CheckBox(bool & InOutCurrentState,const FCheckBoxParams & Params=FCheckBoxParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327143)

Комментарий исходника

```
Display a two-state checkbox

@param InOutCurrentState The current state of the checkbox. Can provide a default value.
@param Params (optional) Additional parameters to create the checkbox

@return Whether the user changed the state of the checkbox this frame
```

<a id="sym-327581"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 768 · prototype

```
bool SlateIM::CheckBox(const FStringView & InText,ECheckBoxState & InOutCurrentState,const FCheckBoxStyle * CheckBoxStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327144)

Комментарий исходника

```
Display a three-state checkbox

Please use the method below with the struct-parameter.

@param InText The label for the checkbox
@param InOutCurrentState The current state of the checkbox. Can provide a default value.
@param CheckBoxStyle (optional) A Checkbox Style to override the default style. Changes to the style after the first invocation are not reflected,
					provide a new style object to update the visuals at runtime
				
@return Whether the user changed the state of the checkbox this frame
```

<a id="sym-327582"></a>

## SlateIM::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 778 · prototype

```
bool SlateIM::CheckBox(ECheckBoxState & InOutCurrentState,const FCheckBoxParams & Params=FCheckBoxParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327145)

Комментарий исходника

```
Display a three-state checkbox

@param InOutCurrentState The current state of the checkbox. Can provide a default value.
@param Params (optional) Additional parameters to create the checkbox

@return Whether the user changed the state of the checkbox this frame
```

<a id="sym-327583"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 793 · prototype

```
bool SlateIM::SpinBox(float & InOutValue,TOptional<float> Min,TOptional<float> Max,const FSpinBoxStyle * SpinBoxStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327153)

Комментарий исходника

```
Display a float-based spin box

Please use the method below with the struct-parameter.

@param InOutValue The current value of the spin box. Can provide a default value.
@param Min The minimum value of the spin box (or unset for no limit).
@param Max The maximum value of the spin box (or unset for no limit).
@param SpinBoxStyle (optional) A Spin Box Style to override the default style. Changes to the style after the first invocation are not reflected,
					provide a new style object to update the visuals at runtime

@return Whether the user changed or committed the spin box value this frame
```

<a id="sym-327584"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 808 · prototype

```
bool SlateIM::SpinBox(double & InOutValue,TOptional<double> Min,TOptional<double> Max,const FSpinBoxStyle * SpinBoxStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327154)

Комментарий исходника

```
Display a double-based spin box

Please use the method below with the struct-parameter.

@param InOutValue The current value of the spin box. Can provide a default value.
@param Min The minimum value of the spin box (or unset for no limit).
@param Max The maximum value of the spin box (or unset for no limit).
@param SpinBoxStyle (optional) A Spin Box Style to override the default style. Changes to the style after the first invocation are not reflected,
					provide a new style object to update the visuals at runtime

@return Whether the user changed or committed the spin box value this frame
```

<a id="sym-327585"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 823 · prototype

```
bool SlateIM::SpinBox(int32 & InOutValue,TOptional<int32> Min,TOptional<int32> Max,const FSpinBoxStyle * SpinBoxStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327155)

Комментарий исходника

```
Display an integer-based spin box

Please use the method below with the struct-parameter.

@param InOutValue The current value of the spin box. Can provide a default value.
@param Min The minimum value of the spin box (or unset for no limit).
@param Max The maximum value of the spin box (or unset for no limit).
@param SpinBoxStyle (optional) A Spin Box Style to override the default style. Changes to the style after the first invocation are not reflected,
					provide a new style object to update the visuals at runtime

@return Whether the user committed the spin box value this frame
```

<a id="sym-327586"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 834 · prototype

```
bool SlateIM::SpinBox(InNumericType & InOutValue,const FSpinBoxParams<InNumericType> & Params=FSpinBoxParams<InNumericType> ())
```

Комментарий исходника

```
Display a spin box

@param InOutValue The current value of the spin box. Can provide a default value.
@param Params (optional) Additional parameters to create the spinbox

@return Whether the user committed the spin box value this frame
```

<a id="sym-327587"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 845 · prototype

```
bool SlateIM::SpinBox(float & InOutValue,const FSpinBoxParams<float> & Params)
```

[Разбор связанной реализации](symbols-0328.md#sym-327156)

Комментарий исходника

```
Display a float-based spin box

@param InOutValue The current value of the spin box. Can provide a default value.
@param Params Additional parameters to create the spinbox

@return Whether the user changed or committed the spin box value this frame
```

<a id="sym-327588"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 856 · prototype

```
bool SlateIM::SpinBox(double & InOutValue,const FSpinBoxParams<double> & Params)
```

[Разбор связанной реализации](symbols-0328.md#sym-327157)

Комментарий исходника

```
Display a double-based spin box

@param InOutValue The current value of the spin box. Can provide a default value.
@param Params Additional parameters to create the spinbox

@return Whether the user changed or committed the spin box value this frame
```

<a id="sym-327589"></a>

## SlateIM::SpinBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 867 · prototype

```
bool SlateIM::SpinBox(int32 & InOutValue,const FSpinBoxParams<int32> & Params)
```

[Разбор связанной реализации](symbols-0328.md#sym-327158)

Комментарий исходника

```
Display an int32-based spin box

@param InOutValue The current value of the spin box. Can provide a default value.
@param Params Additional parameters to create the spinbox

@return Whether the user changed or committed the spin box value this frame
```

<a id="sym-327590"></a>

## SlateIM::Slider

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 883 · prototype

```
bool SlateIM::Slider(float & InOutValue,float Min,float Max,float Step,const FSliderStyle * SliderStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327159)

Комментарий исходника

```
Display a float-based slider

Please use the method below with the struct-parameter.

@param InOutValue The current value of the slider. Can provide a default value.
@param Min The minimum value of the slider
@param Max The maximum value of the slider
@param Step The smallest incremental change that can be made to the slider's value
@param SliderStyle (optional) A Slider Style to override the default style. Changes to the style after the first invocation are not reflected,
				  provide a new style object to update the visuals at runtime

@return Whether the user changed the value of the slider this frame
```

<a id="sym-327591"></a>

## SlateIM::Slider

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 893 · prototype

```
bool SlateIM::Slider(float & InOutValue,const FSliderParams & Params=FSliderParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327160)

Комментарий исходника

```
Display a float-based slider

@param InOutValue The current value of the slider. Can provide a default value.
@param Params (optional) Additional parameters to create the slider

@return Whether the user changed the value of the slider this frame
```

<a id="sym-327592"></a>

## SlateIM::ProgressBar

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 902 · prototype

```
void SlateIM::ProgressBar(TOptional<float> Percent,const FProgressBarStyle * ProgressBarStyle)
```

[Разбор связанной реализации](symbols-0328.md#sym-327162)

Комментарий исходника

```
Display a progress bar

@param Percent The value of the progress bar (0.0 to 1.0)
@param ProgressBarStyle A Progress Bar Style to override the default style. Changes to the style after the first invocation are not reflected,
					   provide a new style object to update the visuals at runtime
```

<a id="sym-327593"></a>

## SlateIM::ProgressBar

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 910 · prototype

```
void SlateIM::ProgressBar(TOptional<float> Percent,const FProgressBarParams & Params=FProgressBarParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327163)

Комментарий исходника

```
Display a progress bar

@param Percent The value of the progress bar (0.0 to 1.0)
@param Params (optional) Additional parameters to create the progress bar
```

<a id="sym-327594"></a>

## SlateIM::ComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 925 · prototype

```
bool SlateIM::ComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,bool bForceRefresh,const FComboBoxStyle * InComboStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327173)

Комментарий исходника

```
Display a dropdown of text options

Please use the method below with the struct-parameter.

@param ComboItems The options the user can choose from
@param InOutSelectedItemIndex The index of the currently selected option
@param bForceRefresh (optional) Whether to force a refresh of the available options or the selected option (set to true for a frame when changing the list of options or manually setting the selected index)
@param InComboStyle (optional) A Combo Box Style to override the default style. Changes to the style after the first invocation are not reflected,
				   provide a new style object to update the visuals at runtime
				   
@return Whether the user changed the selected option this frame
```

<a id="sym-327595"></a>

## SlateIM::SearchableComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 939 · prototype

```
bool SlateIM::SearchableComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,bool bForceRefresh=false,const FComboBoxStyle * InComboStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327169)

Комментарий исходника

```
Display a searchable dropdown of text options

Please use the method below with the struct-parameter.

@param ComboItems The options the user can choose from
@param InOutSelectedItemIndex The index of the currently selected option
@param bForceRefresh (optional) Whether to force a refresh of the available options or the selected option (set to true for a frame when changing the list of options or manually setting the selected index)
@param InComboStyle (optional) A Combo Box Style to override the default style. Only the initial style is applied
				   
@return Whether the user changed the selected option this frame
```

<a id="sym-327596"></a>

## SlateIM::ComboBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 950 · prototype

```
bool SlateIM::ComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,const FComboBoxParams & Params=FComboBoxParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327174)

Комментарий исходника

```
Display a dropdown of text options

@param ComboItems The options the user can choose from
@param InOutSelectedItemIndex The index of the currently selected option
@param Params (optional) Additional parameter to create the combo box

@return Whether the user changed the selected option this frame
```

<a id="sym-327597"></a>

## SlateIM::SelectionList

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 965 · prototype

```
bool SlateIM::SelectionList(const TArray<FString> & ListItems,int32 & InOutSelectedItemIndex,bool bForceRefresh,const FTableViewStyle * InStyle=nullptr)
```

[Разбор связанной реализации](symbols-0328.md#sym-327175)

Комментарий исходника

```
Display a list of text options

Please use the method below with the struct-parameter.

@param ListItems The list of options the user can choose from
@param InOutSelectedItemIndex The index of the currently selected option
@param bForceRefresh (optional) Whether to force a refresh of the available options or the selected option (set to true for a frame when changing the list of options or manually setting the selected index)
@param InStyle (optional) A Table View Style to override the default style. Changes to the style after the first invocation are not reflected,
			  provide a new style object to update the visuals at runtime
				   
@return Whether the user changed the selected option this frame
```

<a id="sym-327598"></a>

## SlateIM::SelectionList

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 976 · prototype

```
bool SlateIM::SelectionList(const TArray<FString> & ListItems,int32 & InOutSelectedItemIndex,const FSelectionListParams & Params=FSelectionListParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327176)

Комментарий исходника

```
Display a list of text options

@param ListItems The list of options the user can choose from
@param InOutSelectedItemIndex The index of the currently selected option
@param Params (optional) Additional parameters to create the selection list

@return Whether the user changed the selected option this frame
```

<a id="sym-327599"></a>

## SlateIM::Spacer

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 983 · prototype

```
void SlateIM::Spacer(const FVector2D & Size)
```

[Разбор связанной реализации](symbols-0328.md#sym-327180)

Комментарий исходника

```
Create a block of empty space

@param Size The size of whitespace to create
```

<a id="sym-327600"></a>

## SlateIM::Widget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 991 · prototype

```
void SlateIM::Widget(TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0328.md#sym-327181)

Комментарий исходника

```
Add an already created slate widget to the IM hierarchy

@note Do not create the widget you are passing in here every frame. This is meant to be used to add already created widgets
@note Not available in BPFL: TSharedRef<SWidget> is not Blueprint-compatible
```

<a id="sym-327601"></a>

## SlateIM::BeginContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1000 · prototype

```
bool SlateIM::BeginContextMenuAnchor()
```

[Разбор связанной реализации](symbols-0328.md#sym-327053)

Комментарий исходника

```
Begin an area where a menu appears with a right click

@return Whether the menu is open
```

<a id="sym-327602"></a>

## SlateIM::EndContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1002 · prototype

```
void SlateIM::EndContextMenuAnchor()
```

[Разбор связанной реализации](symbols-0328.md#sym-327054)

<a id="sym-327603"></a>

## SlateIM::BeginMenuBar

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1009 · prototype

```
void SlateIM::BeginMenuBar()
```

[Разбор связанной реализации](symbols-0328.md#sym-327056)

Комментарий исходника

```
Begin a menu bar, similar to those shown at the top of windows. Can be placed anywhere.

@see AddMenuSeparator AddMenuButton AddMenuToggleButton AddMenuCheckButton BeginSubMenu
```

<a id="sym-327604"></a>

## SlateIM::EndMenuBar

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1014 · prototype

```
void SlateIM::EndMenuBar()
```

[Разбор связанной реализации](symbols-0328.md#sym-327057)

Комментарий исходника

```
End the menu bar.
```

<a id="sym-327605"></a>

## SlateIM::AddMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1019 · prototype

```
void SlateIM::AddMenuBarEntry(const FStringView & InMenuName)
```

[Разбор связанной реализации](symbols-0328.md#sym-327058)

Комментарий исходника

```
Adds a menu to the menu entry with the given name.
```

<a id="sym-327606"></a>

## SlateIM::EndMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1024 · prototype

```
void SlateIM::EndMenuBarEntry()
```

[Разбор связанной реализации](symbols-0328.md#sym-327059)

Комментарий исходника

```
Ends a menu bar entry
```

<a id="sym-327607"></a>

## SlateIM::AddMenuSection

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1031 · prototype

```
void SlateIM::AddMenuSection(const FStringView & SectionText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327061)

Комментарий исходника

```
Add a new section to the current context menu

@param SectionText The label of the section to add
```

<a id="sym-327608"></a>

## SlateIM::AddMenuSeparator

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1036 · prototype

```
void SlateIM::AddMenuSeparator()
```

[Разбор связанной реализации](symbols-0328.md#sym-327055)

Комментарий исходника

```
Add a separator to the current context menu
```

<a id="sym-327609"></a>

## SlateIM::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1048 · prototype

```
bool SlateIM::AddMenuButton(const FStringView & RowText,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327062)

Комментарий исходника

```
Add a menu item button to the current context menu

Please use the method below with the struct-parameter.

@param RowText Label for the menu item
@param ToolTipText The tooltip to display for the menu item

@return Whether the user clicked the menu item this frame
```

<a id="sym-327610"></a>

## SlateIM::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1058 · prototype

```
bool SlateIM::AddMenuButton(const FStringView & RowText,const FMenuButtonParams & Params=FMenuButtonParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327063)

Комментарий исходника

```
Add a menu item button to the current context menu

@param RowText Label for the menu item
@param Params (optional) Additional parameters to create the menu button

@return Whether the user clicked the menu item this frame
```

<a id="sym-327611"></a>

## SlateIM::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1071 · prototype

```
bool SlateIM::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327064)

Комментарий исходника

```
Display a menu item button with a checkbox

Please use the method below with the struct-parameter.

@param RowText Label for the menu item
@param InOutCurrentState The current state of the toggle
@param ToolTipText The tooltip to display for the menu item

@return Whether the user toggled the checkbox this frame
```

<a id="sym-327612"></a>

## SlateIM::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1082 · prototype

```
bool SlateIM::AddMenuToggleButton(const FStringView & RowText,bool & InOutCurrentState,const FMenuButtonParams & Params=FMenuButtonParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327065)

Комментарий исходника

```
Display a menu item button with a checkbox

@param RowText Label for the menu item
@param InOutCurrentState The current state of the toggle
@param Params (optional) Additional parameters to create the menu button

@return Whether the user toggled the checkbox this frame
```

<a id="sym-327613"></a>

## SlateIM::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1095 · prototype

```
bool SlateIM::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FStringView & ToolTipText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327066)

Комментарий исходника

```
Display a menu item button with a checkmark

Please use the method below with the struct-parameter.

@param RowText Label for the menu item
@param InOutCurrentState The current state of the checkmark
@param ToolTipText The tooltip to display for the menu item

@return Whether the user clicked the menu item this frame
```

<a id="sym-327614"></a>

## SlateIM::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1106 · prototype

```
bool SlateIM::AddMenuCheckButton(const FStringView & RowText,bool & InOutCurrentState,const FMenuButtonParams & Params=FMenuButtonParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327067)

Комментарий исходника

```
Display a menu item button with a checkmark

@param RowText Label for the menu item
@param InOutCurrentState The current state of the checkmark
@param Params (optional) Additional parameters to create the menu button

@return Whether the user clicked the menu item this frame
```

<a id="sym-327615"></a>

## SlateIM::BeginSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1113 · prototype

```
void SlateIM::BeginSubMenu(const FStringView & SubMenuText)
```

[Разбор связанной реализации](symbols-0328.md#sym-327068)

Комментарий исходника

```
Add a submenu item to the current menu

@param SubMenuText The label for the menu item
```

<a id="sym-327616"></a>

## SlateIM::EndSubMenu

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1115 · prototype

```
void SlateIM::EndSubMenu()
```

[Разбор связанной реализации](symbols-0328.md#sym-327069)

<a id="sym-327617"></a>

## SlateIM::BeginTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1124 · prototype

```
void SlateIM::BeginTabGroup(const FName & TabGroupId)
```

[Разбор связанной реализации](symbols-0328.md#sym-327092)

Комментарий исходника

```
Begin a tab group, can contain TabStacks and TabSplitters

@param TabGroupId Provide a unique identifier for this tab group
```

<a id="sym-327618"></a>

## SlateIM::EndTabGroup

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1129 · prototype

```
void SlateIM::EndTabGroup()
```

[Разбор связанной реализации](symbols-0328.md#sym-327093)

Комментарий исходника

```
Ends the current Tab Group
```

<a id="sym-327619"></a>

## SlateIM::BeginTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1134 · prototype

```
void SlateIM::BeginTabStack()
```

[Разбор связанной реализации](symbols-0328.md#sym-327094)

Комментарий исходника

```
Begin a tab stack, can only contain Tabs
```

<a id="sym-327620"></a>

## SlateIM::EndTabStack

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1139 · prototype

```
void SlateIM::EndTabStack()
```

[Разбор связанной реализации](symbols-0328.md#sym-327095)

Комментарий исходника

```
Ends the current Tab Stack
```

<a id="sym-327621"></a>

## SlateIM::BeginTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1146 · prototype

```
void SlateIM::BeginTabSplitter(EOrientation Orientation)
```

[Разбор связанной реализации](symbols-0328.md#sym-327096)

Комментарий исходника

```
Begin a tab splitter, displays child TabSplitters and TabStacks side-by-side

@param Orientation The direction to layout child TabSplitters and TabStacks
```

<a id="sym-327622"></a>

## SlateIM::EndTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1151 · prototype

```
void SlateIM::EndTabSplitter()
```

[Разбор связанной реализации](symbols-0328.md#sym-327097)

Комментарий исходника

```
Ends the current Tab Splitter
```

<a id="sym-327623"></a>

## SlateIM::TabSplitterSizeCoefficient

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1158 · prototype

```
void SlateIM::TabSplitterSizeCoefficient(float SizeCoefficient)
```

[Разбор связанной реализации](symbols-0328.md#sym-327098)

Комментарий исходника

```
Assigns the Size Coefficient for the next child of a TabSplitter

@param SizeCoefficient The weight to assign to the next child of the parent TabSplitter
```

<a id="sym-327624"></a>

## SlateIM::BeginTab

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1171 · prototype

```
bool SlateIM::BeginTab(const FName & TabId,const FSlateIcon & TabIcon,const FText & TabTitle=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327099)

Комментарий исходника

```
Begins a Tab to contain any other content

Please use the method below with the struct-parameter.

@param TabId Provide a tab id that is unique within the Tab Group
@param TabIcon An icon to display on the tab next to the title. This cannot be updated after the initial creation of the tab.
@param TabTitle (optional) The title to display for the tab if it should differ from the TabId. This cannot be updated after the initial creation of the tab.

@return Returns true if the tab is active, false otherwise. Logic to draw the contents of the tab can be skipped when this is false.
```

<a id="sym-327625"></a>

## SlateIM::BeginTab

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1181 · prototype

```
bool SlateIM::BeginTab(const FName & TabId,const FTabParams & Params=FTabParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327100)

Комментарий исходника

```
Begins a Tab to contain any other content

@param TabId Provide a tab id that is unique within the Tab Group
@param Params (optional) Additional parameters used to create the tab

@return Returns true if the tab is active, false otherwise. Logic to draw the contents of the tab can be skipped when this is false.
```

<a id="sym-327626"></a>

## SlateIM::EndTab

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1186 · prototype

```
void SlateIM::EndTab()
```

[Разбор связанной реализации](symbols-0328.md#sym-327101)

Комментарий исходника

```
Ends the current Tab. This must be called even when BeginTab returns false.
```

<a id="sym-327627"></a>

## SlateIM::ActivateTab

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1197 · prototype

```
void SlateIM::ActivateTab(const FName & TabId)
```

[Разбор связанной реализации](symbols-0328.md#sym-327102)

Комментарий исходника

```
Causes a one-time activation of a tab in its parent tab well. Can be used at any point during layout.

To use this effectively, all tab ids should be unique. Only the first tab registered with the given id will be activated.
Can be called multiple times to activate multiple tabs in the same update.
@see ActivateInParent(ETabActivationCause).

@param TabId The tab id to activate.
```

<a id="sym-327628"></a>

## SlateIM::CanUpdateSlateIM

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1206 · prototype

```
bool SlateIM::CanUpdateSlateIM()
```

[Разбор связанной реализации](symbols-0328.md#sym-327103)

Комментарий исходника

```
SlateIM updates are disabled in specific scenarios (like when a SlateIM::ModalDialog is open), use this function to react accordingly

@return Whether SlateIM can update currently
```

<a id="sym-327629"></a>

## SlateIM::BeginDisabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1213 · prototype

```
void SlateIM::BeginDisabledState()
```

[Разбор связанной реализации](symbols-0328.md#sym-327104)

Комментарий исходника

```
Disables all widgets until EndDisabledState is called.

@note It is not possible to enable a widget inside a disabled parent widget by calling EndDisabledState before a child is created inside a disabled Widget.
```

<a id="sym-327630"></a>

## SlateIM::EndDisabledState

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1215 · prototype

```
void SlateIM::EndDisabledState()
```

[Разбор связанной реализации](symbols-0328.md#sym-327105)

<a id="sym-327631"></a>

## SlateIM::SetToolTip

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1222 · prototype

```
void SlateIM::SetToolTip(const FStringView & NextToolTip)
```

[Разбор связанной реализации](symbols-0328.md#sym-327106)

Комментарий исходника

```
Sets the tooltip to be used for the next widget created. Resets after tooltip is used

@param NextToolTip The tooltip to display
```

<a id="sym-327632"></a>

## SlateIM::ModalDialog

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1239 · prototype

```
EAppReturnType::Type SlateIM::ModalDialog(EAppMsgType::Type MessageType,const FStringView & DialogText,EAppMsgCategory Category,const FStringView & DialogTitle=FStringView ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327107)

Комментарий исходника

```
Opens a modal dialog of the specified type. This function will not return until the user closes the modal dialog

Please use the method below with the struct-parameter.

@param MessageType The type of options the user can respond to the dialog with
@param DialogText The message to display to the user
@param Category The type of dialog to display
@param DialogTitle (optional) The title to display in the dialog window

@return The option the user selected

@note SlateIM updates are disable while a SlateIM modal is open
@see CanUpdateSlateIM()
```

<a id="sym-327633"></a>

## SlateIM::ModalDialog

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1253 · prototype

```
EAppReturnType::Type SlateIM::ModalDialog(EAppMsgType::Type MessageType,const FStringView & DialogText,const FModalDialogParams & Params=FModalDialogParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327108)

Комментарий исходника

```
Opens a modal dialog of the specified type. This function will not return until the user closes the modal dialog

@param MessageType The type of options the user can respond to the dialog with
@param DialogText The message to display to the user
@param Params (optional) Additional parameters used to create the dialog

@return The option the user selected

@note SlateIM updates are disable while a SlateIM modal is open
@see CanUpdateSlateIM()
```

<a id="sym-327634"></a>

## SlateIM::TextFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1266 · function

```
bool SlateIM::TextFilter(FSlateImTextFilter<ItemType> & InFilter,const FEditableTextParams & Params=FEditableTextParams ())
```

AST · строки 1266–1274

```
1268 Если (EditableText(InFilter.InputText, Params) && InFilter.TextFilter.IsValid())
1270   Вызывает InFilter.TextFilter->SetRawFilterText(FText::FromString(InFilter.InputText))
1271   Возвращает true
1273 Возвращает false
```

<a id="sym-327635"></a>

## SlateIM::TextFilter

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1289 · function

```
bool SlateIM::TextFilter(FSlateImTextFilter<ItemType> & InFilter,const FStringView & HintText)
```

AST · строки 1289–1292

```
1291 Возвращает TextFilter<ItemType>(InFilter, {.HintText = HintText})
```

<a id="sym-327636"></a>

## SlateIM::IsHovered

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1301 · prototype

```
bool SlateIM::IsHovered()
```

[Разбор связанной реализации](symbols-0328.md#sym-327070)

Комментарий исходника

```
Query whether the last widget is hovered or not

@return true if the cursor is hovering the last rendered widget, false otherwise
```

<a id="sym-327637"></a>

## SlateIM::IsFocused

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1309 · prototype

```
bool SlateIM::IsFocused(EFocusDepth Depth=EFocusDepth::IncludingDescendants)
```

[Разбор связанной реализации](symbols-0328.md#sym-327071)

Комментарий исходника

```
Query whether the previous widget is focused

@param Depth (optional) How far to check for focus. Includes child widgets by default.
@return true if the previous widget has focus (for the specified depth), false otherwise
```

<a id="sym-327638"></a>

## SlateIM::BeginGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1316 · prototype

```
void SlateIM::BeginGraph()
```

[Разбор связанной реализации](symbols-0328.md#sym-327043)

Комментарий исходника

```
Begin a graph widget, call graphing functions between this and EndGraph to include multiple graphs in a single chart
```

<a id="sym-327639"></a>

## SlateIM::EndGraph

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1321 · prototype

```
void SlateIM::EndGraph()
```

[Разбор связанной реализации](symbols-0328.md#sym-327044)

Комментарий исходника

```
Call when finished calling graphing functions for the widget
```

<a id="sym-327640"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1334 · prototype

```
void SlateIM::GraphLine(const TArrayView<FVector2D> & Points,const FLinearColor & LineColor,float LineThickness,const FDoubleRange & XViewRange,const FDoubleRange & YViewRange)
```

[Разбор связанной реализации](symbols-0328.md#sym-327045)

Комментарий исходника

```
Add a line graph of 2D vectors to the graph widget

Please use the method below with the struct-parameter.

@param Points The X,Y points to plot on the graph
@param LineColor The color of the line to draw for this graph
@param LineThickness How thick to draw the line
@param XViewRange The min and max X values to horizontally scale the graph to
@param YViewRange The min and max Y values to vertically scale the graph to
```

<a id="sym-327641"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1342 · prototype

```
void SlateIM::GraphLine(const TArrayView<FVector2D> & Points,const FGraphLinePointsParams & Params=FGraphLinePointsParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327046)

Комментарий исходника

```
Add a line graph of 2D vectors to the graph widget

@param Points The X,Y points to plot on the graph
@param Params Additional parameters to draw the line
```

<a id="sym-327642"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1355 · prototype

```
void SlateIM::GraphLine(const TArrayView<double> & Values,const FLinearColor & LineColor,float LineThickness,const FDoubleRange & ViewRange)
```

[Разбор связанной реализации](symbols-0328.md#sym-327047)

Комментарий исходника

```
Add a line graph of values to the graph widget.
The value index is used as the X-value when plotting, the graph will scale horizontally to fit all values in the array.

Please use the method below with the struct-parameter.

@param Values The Y values to plot on the graph
@param LineColor The color of the line to draw for this graph
@param LineThickness How thick to draw the line
@param ViewRange The min and max Y values to vertically scale the graph to
```

<a id="sym-327643"></a>

## SlateIM::GraphLine

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1364 · prototype

```
void SlateIM::GraphLine(const TArrayView<double> & Values,const FGraphLineValuesParams & Params=FGraphLineValuesParams ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327048)

Комментарий исходника

```
Add a line graph of values to the graph widget.
The value index is used as the X-value when plotting, the graph will scale horizontally to fit all values in the array.

@param Values The Y values to plot on the graph
@param Params Additional parameters to draw the line
```

<a id="sym-327644"></a>

## SlateIM::IsKeyPressed

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1376 · prototype

```
bool SlateIM::IsKeyPressed(const FKey & InKey)
```

[Разбор связанной реализации](symbols-0328.md#sym-327049)

Комментарий исходника

```
Query whether a key was pressed this frame.

Only considers input events that make it to the SlateIM root. Input events handled by child widgets will not be considered.

@param InKey The key to query the state of
@return true if the key was just pressed this frame
```

<a id="sym-327645"></a>

## SlateIM::IsKeyHeld

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1386 · prototype

```
bool SlateIM::IsKeyHeld(const FKey & InKey)
```

[Разбор связанной реализации](symbols-0328.md#sym-327050)

Комментарий исходника

```
Query whether a key is being held this frame.

Only considers input events that make it to the SlateIM root. Input events handled by child widgets will not be considered.

@param InKey The key to query the state of
@return true if the key was pressed or held this frame
```

<a id="sym-327646"></a>

## SlateIM::IsKeyReleased

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1396 · prototype

```
bool SlateIM::IsKeyReleased(const FKey & InKey)
```

[Разбор связанной реализации](symbols-0328.md#sym-327051)

Комментарий исходника

```
Query whether a key was released this frame.

Only considers input events that make it to the SlateIM root. Input events handled by child widgets will not be considered.

@param InKey The key to query the state of
@return true if the key was just released this frame
```

<a id="sym-327647"></a>

## SlateIM::GetKeyAnalogValue

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1406 · prototype

```
float SlateIM::GetKeyAnalogValue(const FKey & InKey)
```

[Разбор связанной реализации](symbols-0328.md#sym-327052)

Комментарий исходника

```
Retrieve the analog value for a key

Only considers input events that make it to the SlateIM root. Input events handled by child widgets will not be considered.

@param InKey The key to query the state of
@return the last analog value the SlateIM root received for the specified key
```

<a id="sym-327648"></a>

## SlateIM::Canvas::BeginCanvas

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1420 · prototype

```
void SlateIM::Canvas::BeginCanvas(int32 Width,int32 Height,const FCanvasParams & CanvasParams=FCanvasParams ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326958)

Комментарий исходника

```
Begin queueing commands to draw to a canvas render target.

@param Width The width of the canvas in pixels.
@param Height The height of the canvas in pixels.
@param Params Additional parameters to create the canvas.
```

<a id="sym-327649"></a>

## SlateIM::Canvas::EndCanvas

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1425 · prototype

```
void SlateIM::Canvas::EndCanvas()
```

[Разбор связанной реализации](symbols-0327.md#sym-326960)

Комментарий исходника

```
Ends the currently drawn canvas and executes all queued commands.
```

<a id="sym-327650"></a>

## SlateIM::Canvas::Invalidate

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1430 · prototype

```
void SlateIM::Canvas::Invalidate()
```

[Разбор связанной реализации](symbols-0327.md#sym-326961)

Комментарий исходника

```
Invalidate the current canvas, forcing a redraw if its UpdateType is set to Invalidation.
```

<a id="sym-327651"></a>

## SlateIM::Canvas::SetClip

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1433 · prototype

```
void SlateIM::Canvas::SetClip(const FVector2f & ClipPosition)
```

[Разбор связанной реализации](symbols-0327.md#sym-326962)

Комментарий исходника

```
Sets the position of the lower-right corner of the clipping region of the canvas
```

<a id="sym-327652"></a>

## SlateIM::Canvas::SetDrawColor

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1436 · prototype

```
void SlateIM::Canvas::SetDrawColor(const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0327.md#sym-326964)

Комментарий исходника

```
Sets the draw color of the canvas.
```

<a id="sym-327653"></a>

## SlateIM::Canvas::SetDrawColor

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1437 · prototype

```
void SlateIM::Canvas::SetDrawColor(const FColor & Color)
```

[Разбор связанной реализации](symbols-0327.md#sym-326966)

<a id="sym-327654"></a>

## SlateIM::Canvas::DrawItem

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1447 · prototype

```
void SlateIM::Canvas::DrawItem(TSharedRef<FCanvasItem> ItemPtr,const FVector2f & CanvasPosition=FVector2f::ZeroVector)
```

[Разбор связанной реализации](symbols-0327.md#sym-326968)

Комментарий исходника

```
Queue drawing a canvas item to the canvas.

@param Item The canvas item to draw. The item *must* stay in scope until EndCanvas().
@param CanvasPosition (optional) The position to draw the item on the canvas.

@note Not available in BPFL: TSharedRef<FCanvasItem> is not Blueprint-compatible
```

<a id="sym-327655"></a>

## SlateIM::Canvas::DrawIcon

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1456 · prototype

```
void SlateIM::Canvas::DrawIcon(const FCanvasIcon & Icon,const FVector2f & CanvasPosition=FVector2f::ZeroVector,const FVector2f & Scale=FVector2f::UnitVector)
```

[Разбор связанной реализации](symbols-0327.md#sym-326970)

Комментарий исходника

```
Queue drawing a canvas icon (texture) to the canvas.

@param Icon The icon to draw. The texture draw area is in pixels.
@param CanvasPosition (optional) The position of the icon on the canvas, in pixels.
@param Scale (optional) The scale of the icon.
```

<a id="sym-327656"></a>

## SlateIM::Canvas::DrawLine

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1466 · prototype

```
void SlateIM::Canvas::DrawLine(const FVector2D & CanvasPositionA,const FVector2D & CanvasPositionB,float Thickness=1.0f,const FLinearColor & RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0327.md#sym-326972)

Комментарий исходника

```
Queue drawing a line to the canvas.

@param CanvasPositionA One end of the line on the canvas, in pixels.
@param CanvasPositionB The other end of the line on the canvas, in pixels.
@param Thickness (optional) The thickness of the line in pixels.
@param RenderColor (optional) The color of the line.
```

<a id="sym-327657"></a>

## SlateIM::Canvas::DrawTexture

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1476 · prototype

```
void SlateIM::Canvas::DrawTexture(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FTileRenderParams & RenderParams=FTileRenderParams ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326974)

Комментарий исходника

```
Queue drawing a texture to the canvas.

@param RenderTexture The texture to draw.
@param CanvasPosition The position of the texture on the canvas, in pixels.
@param CanvasSize The size of the texture on the canvas, in pixels.
@param RenderParams (optional) Additional parameters to draw the tile.
```

<a id="sym-327658"></a>

## SlateIM::Canvas::DrawMaterial

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1486 · prototype

```
void SlateIM::Canvas::DrawMaterial(UMaterialInterface * RenderMaterial,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FTileRenderParams & RenderParams=FTileRenderParams ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326976)

Комментарий исходника

```
Queue drawing a material to the canvas.

@param RenderMaterial The material to draw.
@param CanvasPosition The position of the material on the canvas, in pixels.
@param CanvasSize The size of the material on the canvas, in pixels.
@param RenderParams (optional) Additional parameters to draw the tile. RenderColor and BlendMode are not used.
```

<a id="sym-327659"></a>

## SlateIM::Canvas::DrawText

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1496 · prototype

```
void SlateIM::Canvas::DrawText(UFont * RenderFont,const FString & RenderText,const FVector2D & CanvasPosition,const FTextRenderParams & RenderParams)
```

[Разбор связанной реализации](symbols-0327.md#sym-326978)

Комментарий исходника

```
Queue drawing text to the canvas.

@param RenderFont The font used to render the text.
@param RenderText The string to render.
@param CanvasPosition The position of the text on the canvas, in pixels.
@param RenderParams (optional) Additional parameters to draw the text.
```

<a id="sym-327660"></a>

## SlateIM::Canvas::DrawText

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1509 · prototype

```
void SlateIM::Canvas::DrawText(UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,const FVector2f & Scale=FVector2f::UnitVector,const FFontRenderInfo & RenderInfo=FFontRenderInfo ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326980)

Комментарий исходника

```
Queue drawing text to the canvas.

Alternate method allowing the use of FFontRenderInfo.

@param RenderFont The font used to render the text.
@param RenderText The string to render.
@param CanvasPosition The position of the text on the canvas, in pixels.
@param Scale (optional) The scale of the text on the canvas.
@param RenderInfo (optional) Extra optional parameters for rendering the text.
```

<a id="sym-327661"></a>

## SlateIM::Canvas::DrawWrappedText

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1527 · prototype

```
void SlateIM::Canvas::DrawWrappedText(const UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,bool bCenterTextX,bool bCenterTextY,const FVector2f & Scale=FVector2f::UnitVector,const FFontRenderInfo & RenderInfo=FFontRenderInfo ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326982)

Комментарий исходника

```
Queue drawing wrapped text to canvas.

Uses FFontRenderInfo for text effets.

Text size / wrapping is automatically computed based on the position of the text and the @see SetCanvasClip.
The default clipping position is the entire canvas. It does not reset between queued calls.

@param RenderFont The font used to render the text.
@param RenderText The text to render.
@param CanvasPosition The position of the text on the canvas, in pixels.
@param bCenterTextX If true, the text is centered on the given draw position on the X axis.
@param bCenterTextY If true, the text is centered on the given draw position on the Y axis.
@param Scale (optional) The scale of the text on the canvas.
@param RenderInfo (optional) Extra optional parameters for rendering the text.
```

<a id="sym-327662"></a>

## SlateIM::Canvas::DrawBorder

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1542 · prototype

```
void SlateIM::Canvas::DrawBorder(UTexture * BorderTexture,UTexture * BackgroundTexture,UTexture * LeftBorderTexture,UTexture * RightBorderTexture,UTexture * TopBorderTexture,UTexture * BottomBorderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FBorderRenderParams & RenderParams=FBorderRenderParams ())
```

[Разбор связанной реализации](symbols-0327.md#sym-326984)

Комментарий исходника

```
Queue drawing a border to the canvas.

@param BorderTexture The texture for the center of the border.
@param BackgroundTexture The texture for the background of the border.
@param LeftBorderTexture The texture for the left of the border.
@param RightBorderTexture The texture for the right of the border.
@param TopBorderTexture The texture for the top of the border.
@param BottomBorderTexture The texture for the bottom of the border.
@param CanvasPosition The position of the border on the canvas, in pixels.
@param CanvasSize The size of the border on the canvas, in pixels.
@param RenderParams (optional) Additional parameters to draw the border.
```

<a id="sym-327663"></a>

## SlateIM::Canvas::DrawBox

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1552 · prototype

```
void SlateIM::Canvas::DrawBox(const FVector2D & CanvasPosition,const FVector2D & CanvasSize,float Thickness=1.0f,FLinearColor RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0327.md#sym-326986)

Комментарий исходника

```
Queue drawing an unfilled box to the canvas.

@param CanvasPosition The position of the box on the canvas, in pixels.
@param CanvasSize The size of the box on the canvas, in pixels.
@param Thickness (optional) The thicknses of the lines to draw.
@param RenderColor (optional) The color of the lines to draw.
```

<a id="sym-327664"></a>

## SlateIM::Canvas::DrawTriangles

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1562 · prototype

```
void SlateIM::Canvas::DrawTriangles(UTexture * RenderTexture,TSharedRef<TArray<FCanvasUVTri>> Triangles)
```

[Разбор связанной реализации](symbols-0327.md#sym-326988)

Комментарий исходника

```
Queue drawing a series of texture-filled triangles to the canvas.

@param RenderTexture The texture to draw with.
@param Triangles The list of triangles to draw.

@note Not available in BPFL: TSharedRef<TArray<FCanvasUVTri>> is not Blueprint-compatible
```

<a id="sym-327665"></a>

## SlateIM::Canvas::DrawMaterialTriangles

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1572 · prototype

```
void SlateIM::Canvas::DrawMaterialTriangles(UMaterialInterface * RenderMaterial,TSharedRef<TArray<FCanvasUVTri>> Triangles)
```

[Разбор связанной реализации](symbols-0327.md#sym-326990)

Комментарий исходника

```
Queue drawing a series of material-filled triangles to the canvas.

@param RenderTexture The texture to draw with.
@param Triangles The list of triangles to draw.

@note Not available in BPFL: TSharedRef<TArray<FCanvasUVTri>> is not Blueprint-compatible
```

<a id="sym-327666"></a>

## SlateIM::Canvas::DrawPolygon

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIM.h, строка 1583 · prototype

```
void SlateIM::Canvas::DrawPolygon(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & Radius,int32 NumberOfSides,FLinearColor RenderColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0327.md#sym-326992)

Комментарий исходника

```
Queue drawing a filled polygon to the canvas.

@param RenderTexture The texture to draw with.
@param CanvasPosition The position of the center of the polygon on the canvas, in pixels.
@param Radius The radius of the polygon, in pixels.
@param NumberOfSides The number of sides of the polygon.
@param RenderColor (optional) The color of the polygon.
```

<a id="sym-327667"></a>

## FSlateIMWindowParams::operator SlateIM::FWindowParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 263 · function

```
FSlateIMWindowParams::operator SlateIM::FWindowParams() const
```

Границы Ctags · строки 263–271

```
265 Возвращает { WindowTitle, WindowSize, bShouldReopen, bAlwaysOnTop }
```

<a id="sym-327668"></a>

## FSlateIMTableParams::operator SlateIM::FTableParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 293 · function

```
FSlateIMTableParams::operator SlateIM::FTableParams() const
```

Границы Ctags · строки 293–300

```
295 Возвращает { nullptr, nullptr, SelectionMode.GetValue() }
```

<a id="sym-327669"></a>

## FSlateIMTableColumnParams::operator SlateIM::FTableColumnParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 312 · function

```
FSlateIMTableColumnParams::operator SlateIM::FTableColumnParams() const
```

Границы Ctags · строки 312–315

```
314 Возвращает { Label }
```

<a id="sym-327670"></a>

## FSlateIMTableRowChildrenParams::operator SlateIM::FTableRowChildrenParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 331 · function

```
FSlateIMTableRowChildrenParams::operator SlateIM::FTableRowChildrenParams() const
```

Границы Ctags · строки 331–337

```
333 Возвращает { static_cast<uint32>(ParentRowId), bDefaultExpanded }
```

<a id="sym-327671"></a>

## FSlateIMTextParams::operator SlateIM::FTextParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 395 · function

```
FSlateIMTextParams::operator SlateIM::FTextParams() const
```

Границы Ctags · строки 395–401

```
397 Возвращает { Color, nullptr }
```

<a id="sym-327672"></a>

## FSlateIMEditableTextParams::operator SlateIM::FEditableTextParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 413 · function

```
FSlateIMEditableTextParams::operator SlateIM::FEditableTextParams() const
```

Границы Ctags · строки 413–419

```
415 Возвращает { HintText, nullptr }
```

<a id="sym-327673"></a>

## FSlateIMButtonParams::operator SlateIM::FButtonParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 445 · function

```
FSlateIMButtonParams::operator SlateIM::FButtonParams() const
```

Границы Ctags · строки 445–451

```
447 Возвращает { bEnabled, nullptr }
```

<a id="sym-327674"></a>

## FSlateIMCheckBoxParams::operator SlateIM::FCheckBoxParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 463 · function

```
FSlateIMCheckBoxParams::operator SlateIM::FCheckBoxParams() const
```

Границы Ctags · строки 463–469

```
465 Возвращает { Label, nullptr }
```

<a id="sym-327675"></a>

## FSlateIMSpinBoxFloatParams::operator SlateIM::FSpinBoxParams<float>

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 485 · function

```
FSlateIMSpinBoxFloatParams::operator SlateIM::FSpinBoxParams<float>() const
```

Границы Ctags · строки 485–492

```
487 Возвращает { Min, Max, nullptr }
```

<a id="sym-327676"></a>

## FSlateIMSpinBoxDoubleParams::operator SlateIM::FSpinBoxParams<double>

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 508 · function

```
FSlateIMSpinBoxDoubleParams::operator SlateIM::FSpinBoxParams<double>() const
```

Границы Ctags · строки 508–515

```
510 Возвращает { Min, Max, nullptr }
```

<a id="sym-327677"></a>

## FSlateIMSpinBoxInt32Params::operator SlateIM::FSpinBoxParams<int32>

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 531 · function

```
FSlateIMSpinBoxInt32Params::operator SlateIM::FSpinBoxParams<int32>() const
```

Границы Ctags · строки 531–538

```
533 Возвращает { Min, Max, nullptr }
```

<a id="sym-327678"></a>

## FSlateIMSliderParams::operator SlateIM::FSliderParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 558 · function

```
FSlateIMSliderParams::operator SlateIM::FSliderParams() const
```

Границы Ctags · строки 558–566

```
560 Возвращает { Min, Max, Step, nullptr }
```

<a id="sym-327679"></a>

## FSlateIMProgressBarParams::operator SlateIM::FProgressBarParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 574 · function

```
FSlateIMProgressBarParams::operator SlateIM::FProgressBarParams() const
```

Границы Ctags · строки 574–577

```
576 Возвращает { nullptr }
```

<a id="sym-327680"></a>

## FSlateIMComboBoxParams::operator SlateIM::FComboBoxParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 594 · function

```
FSlateIMComboBoxParams::operator SlateIM::FComboBoxParams() const
```

Границы Ctags · строки 594–601

```
596 Возвращает { bForceRefresh, bSearchable, nullptr }
```

<a id="sym-327681"></a>

## FSlateIMSelectionListParams::operator SlateIM::FSelectionListParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 614 · function

```
FSlateIMSelectionListParams::operator SlateIM::FSelectionListParams() const
```

Границы Ctags · строки 614–620

```
616 Возвращает { bForceRefresh, nullptr }
```

<a id="sym-327682"></a>

## FSlateIMMenuButtonParams::operator SlateIM::FMenuButtonParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 632 · function

```
FSlateIMMenuButtonParams::operator SlateIM::FMenuButtonParams() const
```

Границы Ctags · строки 632–635

```
634 Возвращает { ToolTipText }
```

<a id="sym-327683"></a>

## FSlateIMTabParams::operator SlateIM::FTabParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 673 · function

```
FSlateIMTabParams::operator SlateIM::FTabParams() const
```

Границы Ctags · строки 673–679

```
675 Возвращает { FSlateIcon(TabIcon.StyleSetName, TabIcon.StyleName, TabIcon.SmallStyleName, TabIcon.StatusOverlayStyleName), TabTitle }
```

<a id="sym-327684"></a>

## FSlateIMModalDialogParams::operator SlateIM::FModalDialogParams

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMParameters.h, строка 695 · function

```
FSlateIMModalDialogParams::operator SlateIM::FModalDialogParams() const
```

Границы Ctags · строки 695–701

```
697 Возвращает { Category, Title }
```

<a id="sym-327685"></a>

## FSlateIMWidgetBase::FSlateIMWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 26 · prototype

```
UE_API FSlateIMWidgetBase::FSlateIMWidgetBase(const FStringView & Name)
```

[Разбор связанной реализации](symbols-0328.md#sym-327409)

<a id="sym-327686"></a>

## FSlateIMWidgetBase::~FSlateIMWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 27 · prototype

```
UE_API FSlateIMWidgetBase::~FSlateIMWidgetBase()
```

[Разбор связанной реализации](symbols-0328.md#sym-327410)

<a id="sym-327687"></a>

## FSlateIMWidgetBase::ToggleWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 29 · function

```
void FSlateIMWidgetBase::ToggleWidget()
```

AST · строки 29–29

```
29 Операция — IsWidgetEnabled() ? DisableWidget() : EnableWidget()
```

<a id="sym-327688"></a>

## FSlateIMWidgetBase::EnableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 30 · prototype

```
UE_API void FSlateIMWidgetBase::EnableWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327411)

<a id="sym-327689"></a>

## FSlateIMWidgetBase::DisableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 31 · prototype

```
UE_API void FSlateIMWidgetBase::DisableWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327412)

<a id="sym-327690"></a>

## FSlateIMWidgetBase::IsWidgetEnabled

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 33 · function

```
bool FSlateIMWidgetBase::IsWidgetEnabled() const
```

Возвращает результат TickHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TickHandle.IsValid()
```

<a id="sym-327691"></a>

## FSlateIMWidgetBase::GetWidgetName

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 35 · function

```
const FName & FSlateIMWidgetBase::GetWidgetName() const
```

Границы Ctags · строки 35–35

```
35 Возвращает WidgetName
```

<a id="sym-327692"></a>

## FSlateIMWidgetBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 38 · prototype

```
void FSlateIMWidgetBase::DrawWidget(float DeltaTime)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327693"></a>

## FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 51 · prototype

```
UE_API FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase(const TCHAR * Command,const TCHAR * CommandHelp)
```

[Разбор связанной реализации](symbols-0328.md#sym-327413)

<a id="sym-327694"></a>

## FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 52 · prototype

```
UE_API FSlateIMWidgetWithCommandBase::FSlateIMWidgetWithCommandBase(const FStringView & WidgetName,const TCHAR * Command,const TCHAR * CommandHelp)
```

[Разбор связанной реализации](symbols-0328.md#sym-327414)

<a id="sym-327695"></a>

## FSlateIMWindowBase::FSlateIMWindowBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 64 · function

```
FSlateIMWindowBase::FSlateIMWindowBase(FStringView WindowTitle,FVector2f WindowSize,const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 64–66

```
65 Инициализирует — : FSlateIMWindowBase(WindowTitle, WindowSize, /* Always On Top */ false, Command, CommandHelp)
66 Пустое тело функции.
```

<a id="sym-327696"></a>

## FSlateIMWindowBase::FSlateIMWindowBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 68 · function

```
FSlateIMWindowBase::FSlateIMWindowBase(FStringView WindowTitle,FVector2f WindowSize,bool bAlwaysOnTop,const TCHAR * Command,const TCHAR * CommandHelp)
```

AST · строки 68–73

```
69 Инициализирует — : FSlateIMWidgetWithCommandBase(Command, CommandHelp) , WindowTitle(WindowTitle) , WindowSize(WindowSize) , bAlwaysOnTop(bAlwaysOnTop)
73 Пустое тело функции.
```

<a id="sym-327697"></a>

## FSlateIMWindowBase::DrawWindow

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 76 · prototype

```
void FSlateIMWindowBase::DrawWindow(float DeltaTime)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327698"></a>

## FSlateIMWindowBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 79 · prototype

```
UE_API void FSlateIMWindowBase::DrawWidget(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327415)

<a id="sym-327699"></a>

## FSlateIMNomadTabBase::FSlateIMNomadTabBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 92 · prototype

```
UE_API FSlateIMNomadTabBase::FSlateIMNomadTabBase(FStringView TabTitle,const TCHAR * Command,const TCHAR * CommandHelp,FSlateIcon TabIcon=FSlateIcon ())
```

[Разбор связанной реализации](symbols-0328.md#sym-327416)

<a id="sym-327700"></a>

## FSlateIMNomadTabBase::~FSlateIMNomadTabBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 93 · prototype

```
UE_API FSlateIMNomadTabBase::~FSlateIMNomadTabBase()
```

[Разбор связанной реализации](symbols-0328.md#sym-327419)

<a id="sym-327701"></a>

## FSlateIMNomadTabBase::DisableWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 95 · prototype

```
UE_API void FSlateIMNomadTabBase::DisableWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327420)

<a id="sym-327702"></a>

## FSlateIMNomadTabBase::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 98 · prototype

```
void FSlateIMNomadTabBase::DrawContent(float DeltaTime)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327703"></a>

## FSlateIMNomadTabBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 101 · prototype

```
UE_API void FSlateIMNomadTabBase::DrawWidget(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327421)

<a id="sym-327704"></a>

## FSlateIMExposedBase::FSlateIMExposedBase

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 115 · function

```
FSlateIMExposedBase::FSlateIMExposedBase(const FStringView & Name)
```

AST · строки 115–118

```
116 Инициализирует — : FSlateIMWidgetBase(Name)
117 Пустое тело функции.
```

<a id="sym-327705"></a>

## FSlateIMExposedBase::GetExposedWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 121 · prototype

```
UE_API TSharedRef<SWidget> FSlateIMExposedBase::GetExposedWidget() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327422)

Комментарий исходника

```
Get the widget to embed in your existing slate hierarchy
```

<a id="sym-327706"></a>

## FSlateIMExposedBase::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 123 · prototype

```
FSlateIMExposedBase::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExposedWidgetChanged,TSharedRef<SWidget>)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExposedWidgetChanged,TSharedRef<SWidget>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-327707"></a>

## FSlateIMExposedBase::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 127 · prototype

```
void FSlateIMExposedBase::DrawContent(float DeltaTime)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-327708"></a>

## FSlateIMExposedBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIM/Public/SlateIMWidgetBase.h, строка 130 · prototype

```
UE_API void FSlateIMExposedBase::DrawWidget(float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327423)

<a id="sym-327709"></a>

## USlateIMBlueprintFunctionLibrary::BeginWindowRoot

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 37 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginWindowRoot(FName UniqueName,const FSlateIMWindowParams & Params)
```

Возвращает результат SlateIM::BeginWindowRoot с аргументами UniqueName, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает SlateIM::BeginWindowRoot(UniqueName, Params)
```

<a id="sym-327710"></a>

## USlateIMBlueprintFunctionLibrary::BeginViewportClientRoot

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 52 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginViewportClientRoot(FName UniqueName,UGameViewportClient * ViewportClient,const FSlateIMViewportParams & Params)
```

Возвращает результат SlateIM::BeginViewportRoot с аргументами UniqueName, ViewportClient, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает SlateIM::BeginViewportRoot(UniqueName, ViewportClient, Params)
```

<a id="sym-327711"></a>

## USlateIMBlueprintFunctionLibrary::BeginViewportPlayerRoot

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 69 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginViewportPlayerRoot(FName UniqueName,ULocalPlayer * LocalPlayer,const FSlateIMViewportParams & Params)
```

Возвращает результат SlateIM::BeginViewportRoot с аргументами UniqueName, LocalPlayer, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает SlateIM::BeginViewportRoot(UniqueName, LocalPlayer, Params)
```

<a id="sym-327712"></a>

## USlateIMBlueprintFunctionLibrary::EndRoot

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 78 · function

```
void USlateIMBlueprintFunctionLibrary::EndRoot()
```

Передаёт управление SlateIM::EndRoot без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает SlateIM::EndRoot()
```

<a id="sym-327713"></a>

## USlateIMBlueprintFunctionLibrary::BeginHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 89 · function

```
void USlateIMBlueprintFunctionLibrary::BeginHorizontalStack(bool bMaximizeContent=false)
```

Передаёт управление SlateIM::BeginHorizontalStack с аргументами bMaximizeContent. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает SlateIM::BeginHorizontalStack(bMaximizeContent)
```

<a id="sym-327714"></a>

## USlateIMBlueprintFunctionLibrary::EndHorizontalStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 95 · function

```
void USlateIMBlueprintFunctionLibrary::EndHorizontalStack()
```

Передаёт управление SlateIM::EndHorizontalStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает SlateIM::EndHorizontalStack()
```

<a id="sym-327715"></a>

## USlateIMBlueprintFunctionLibrary::BeginVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 106 · function

```
void USlateIMBlueprintFunctionLibrary::BeginVerticalStack(bool bMaximizeContent=false)
```

Передаёт управление SlateIM::BeginVerticalStack с аргументами bMaximizeContent. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает SlateIM::BeginVerticalStack(bMaximizeContent)
```

<a id="sym-327716"></a>

## USlateIMBlueprintFunctionLibrary::EndVerticalStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 112 · function

```
void USlateIMBlueprintFunctionLibrary::EndVerticalStack()
```

Передаёт управление SlateIM::EndVerticalStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает SlateIM::EndVerticalStack()
```

<a id="sym-327717"></a>

## USlateIMBlueprintFunctionLibrary::BeginHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 126 · function

```
void USlateIMBlueprintFunctionLibrary::BeginHorizontalWrap(bool bMaximizeContent=false)
```

Передаёт управление SlateIM::BeginHorizontalWrap с аргументами bMaximizeContent. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает SlateIM::BeginHorizontalWrap(bMaximizeContent)
```

<a id="sym-327718"></a>

## USlateIMBlueprintFunctionLibrary::EndHorizontalWrap

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 132 · function

```
void USlateIMBlueprintFunctionLibrary::EndHorizontalWrap()
```

Передаёт управление SlateIM::EndHorizontalWrap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает SlateIM::EndHorizontalWrap()
```

<a id="sym-327719"></a>

## USlateIMBlueprintFunctionLibrary::BeginVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 146 · function

```
void USlateIMBlueprintFunctionLibrary::BeginVerticalWrap(bool bMaximizeContent=false)
```

Передаёт управление SlateIM::BeginVerticalWrap с аргументами bMaximizeContent. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает SlateIM::BeginVerticalWrap(bMaximizeContent)
```

<a id="sym-327720"></a>

## USlateIMBlueprintFunctionLibrary::EndVerticalWrap

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 152 · function

```
void USlateIMBlueprintFunctionLibrary::EndVerticalWrap()
```

Передаёт управление SlateIM::EndVerticalWrap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает SlateIM::EndVerticalWrap()
```

<a id="sym-327721"></a>

## USlateIMBlueprintFunctionLibrary::BeginTable

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 163 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTable(const FSlateIMTableParams & Params)
```

Передаёт управление SlateIM::BeginTable с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает SlateIM::BeginTable(Params)
```

<a id="sym-327722"></a>

## USlateIMBlueprintFunctionLibrary::EndTable

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 172 · function

```
void USlateIMBlueprintFunctionLibrary::EndTable()
```

Передаёт управление SlateIM::EndTable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает SlateIM::EndTable()
```

<a id="sym-327723"></a>

## USlateIMBlueprintFunctionLibrary::BeginTableHeader

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 181 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTableHeader()
```

Передаёт управление SlateIM::BeginTableHeader без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает SlateIM::BeginTableHeader()
```

<a id="sym-327724"></a>

## USlateIMBlueprintFunctionLibrary::EndTableHeader

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 190 · function

```
void USlateIMBlueprintFunctionLibrary::EndTableHeader()
```

Передаёт управление SlateIM::EndTableHeader без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает SlateIM::EndTableHeader()
```

<a id="sym-327725"></a>

## USlateIMBlueprintFunctionLibrary::NextTableColumn

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 203 · function

```
void USlateIMBlueprintFunctionLibrary::NextTableColumn(const FName & ColumnID)
```

Передаёт управление SlateIM::NextTableColumn с аргументами ColumnID. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает SlateIM::NextTableColumn(ColumnID)
```

<a id="sym-327726"></a>

## USlateIMBlueprintFunctionLibrary::AddTableColumn

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 215 · function

```
void USlateIMBlueprintFunctionLibrary::AddTableColumn(const FName & ColumnID,const FSlateIMTableColumnParams & Params)
```

Передаёт управление SlateIM::AddTableColumn с аргументами ColumnID, Params. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает SlateIM::AddTableColumn(ColumnID, Params)
```

<a id="sym-327727"></a>

## USlateIMBlueprintFunctionLibrary::FixedTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 226 · function

```
void USlateIMBlueprintFunctionLibrary::FixedTableColumnWidth(float Width)
```

Передаёт управление SlateIM::FixedTableColumnWidth с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает SlateIM::FixedTableColumnWidth(Width)
```

<a id="sym-327728"></a>

## USlateIMBlueprintFunctionLibrary::InitialTableColumnWidth

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 237 · function

```
void USlateIMBlueprintFunctionLibrary::InitialTableColumnWidth(float Width)
```

Передаёт управление SlateIM::InitialTableColumnWidth с аргументами Width. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает SlateIM::InitialTableColumnWidth(Width)
```

<a id="sym-327729"></a>

## USlateIMBlueprintFunctionLibrary::BeginTableBody

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 246 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTableBody()
```

Передаёт управление SlateIM::BeginTableBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает SlateIM::BeginTableBody()
```

<a id="sym-327730"></a>

## USlateIMBlueprintFunctionLibrary::EndTableBody

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 255 · function

```
void USlateIMBlueprintFunctionLibrary::EndTableBody()
```

Передаёт управление SlateIM::EndTableBody без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает SlateIM::EndTableBody()
```

<a id="sym-327731"></a>

## USlateIMBlueprintFunctionLibrary::NextTableCell

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 270 · function

```
bool USlateIMBlueprintFunctionLibrary::NextTableCell(bool & bOutRowSelected)
```

Возвращает результат SlateIM::NextTableCell с аргументами &bOutRowSelected. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает SlateIM::NextTableCell(&bOutRowSelected)
```

<a id="sym-327732"></a>

## USlateIMBlueprintFunctionLibrary::BeginTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 286 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginTableRowChildren(const FSlateIMTableRowChildrenParams & Params)
```

Возвращает результат SlateIM::BeginTableRowChildren с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает SlateIM::BeginTableRowChildren(Params)
```

<a id="sym-327733"></a>

## USlateIMBlueprintFunctionLibrary::EndTableRowChildren

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 295 · function

```
void USlateIMBlueprintFunctionLibrary::EndTableRowChildren()
```

Передаёт управление SlateIM::EndTableRowChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает SlateIM::EndTableRowChildren()
```

<a id="sym-327734"></a>

## USlateIMBlueprintFunctionLibrary::BeginBorder

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 307 · function

```
void USlateIMBlueprintFunctionLibrary::BeginBorder(FName BorderStyleName,const FSlateIMBorderParams & Params)
```

Передаёт управление SlateIM::BeginBorder с аргументами BorderStyleName, Params. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает SlateIM::BeginBorder(BorderStyleName, Params)
```

<a id="sym-327735"></a>

## USlateIMBlueprintFunctionLibrary::EndBorder

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 313 · function

```
void USlateIMBlueprintFunctionLibrary::EndBorder()
```

Передаёт управление SlateIM::EndBorder без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает SlateIM::EndBorder()
```

<a id="sym-327736"></a>

## USlateIMBlueprintFunctionLibrary::BeginScrollBox

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 326 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginScrollBox(const FSlateIMScrollBoxParams & Params)
```

Возвращает результат SlateIM::BeginScrollBox с аргументами Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает SlateIM::BeginScrollBox(Params)
```

<a id="sym-327737"></a>

## USlateIMBlueprintFunctionLibrary::EndScrollBox

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 332 · function

```
void USlateIMBlueprintFunctionLibrary::EndScrollBox()
```

Передаёт управление SlateIM::EndScrollBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает SlateIM::EndScrollBox()
```

<a id="sym-327738"></a>

## USlateIMBlueprintFunctionLibrary::BeginPopUp

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 344 · function

```
void USlateIMBlueprintFunctionLibrary::BeginPopUp(const FName BorderStyleName,const FSlateIMPopUpParams & Params)
```

Передаёт управление SlateIM::BeginPopUp с аргументами BorderStyleName, Params. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает SlateIM::BeginPopUp(BorderStyleName, Params)
```

<a id="sym-327739"></a>

## USlateIMBlueprintFunctionLibrary::EndPopUp

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 350 · function

```
void USlateIMBlueprintFunctionLibrary::EndPopUp()
```

Передаёт управление SlateIM::EndPopUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает SlateIM::EndPopUp()
```

<a id="sym-327740"></a>

## USlateIMBlueprintFunctionLibrary::Padding

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 361 · function

```
void USlateIMBlueprintFunctionLibrary::Padding(const FMargin NextPadding)
```

Передаёт управление SlateIM::Padding с аргументами NextPadding. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает SlateIM::Padding(NextPadding)
```

<a id="sym-327741"></a>

## USlateIMBlueprintFunctionLibrary::HAlign

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 372 · function

```
void USlateIMBlueprintFunctionLibrary::HAlign(EHorizontalAlignment NextAlignment)
```

Передаёт управление SlateIM::HAlign с аргументами NextAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает SlateIM::HAlign(NextAlignment)
```

<a id="sym-327742"></a>

## USlateIMBlueprintFunctionLibrary::VAlign

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 383 · function

```
void USlateIMBlueprintFunctionLibrary::VAlign(EVerticalAlignment NextAlignment)
```

Передаёт управление SlateIM::VAlign с аргументами NextAlignment. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает SlateIM::VAlign(NextAlignment)
```

<a id="sym-327743"></a>

## USlateIMBlueprintFunctionLibrary::AutoSize

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 392 · function

```
void USlateIMBlueprintFunctionLibrary::AutoSize()
```

Передаёт управление SlateIM::AutoSize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает SlateIM::AutoSize()
```

<a id="sym-327744"></a>

## USlateIMBlueprintFunctionLibrary::Fill

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 403 · function

```
void USlateIMBlueprintFunctionLibrary::Fill()
```

Передаёт управление SlateIM::Fill без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает SlateIM::Fill()
```

<a id="sym-327745"></a>

## USlateIMBlueprintFunctionLibrary::MinWidth

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 414 · function

```
void USlateIMBlueprintFunctionLibrary::MinWidth(float MinWidth)
```

Передаёт управление SlateIM::MinWidth с аргументами MinWidth. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает SlateIM::MinWidth(MinWidth)
```

<a id="sym-327746"></a>

## USlateIMBlueprintFunctionLibrary::MinHeight

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 425 · function

```
void USlateIMBlueprintFunctionLibrary::MinHeight(float MinHeight)
```

Передаёт управление SlateIM::MinHeight с аргументами MinHeight. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает SlateIM::MinHeight(MinHeight)
```

<a id="sym-327747"></a>

## USlateIMBlueprintFunctionLibrary::MaxWidth

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 436 · function

```
void USlateIMBlueprintFunctionLibrary::MaxWidth(float MaxWidth)
```

Передаёт управление SlateIM::MaxWidth с аргументами MaxWidth. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает SlateIM::MaxWidth(MaxWidth)
```

<a id="sym-327748"></a>

## USlateIMBlueprintFunctionLibrary::MaxHeight

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 447 · function

```
void USlateIMBlueprintFunctionLibrary::MaxHeight(float MaxHeight)
```

Передаёт управление SlateIM::MaxHeight с аргументами MaxHeight. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает SlateIM::MaxHeight(MaxHeight)
```

<a id="sym-327749"></a>

## USlateIMBlueprintFunctionLibrary::Maximize

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 456 · function

```
void USlateIMBlueprintFunctionLibrary::Maximize()
```

Передаёт управление SlateIM::Maximize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает SlateIM::Maximize()
```

<a id="sym-327750"></a>

## USlateIMBlueprintFunctionLibrary::Text

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 468 · function

```
void USlateIMBlueprintFunctionLibrary::Text(const FString & InText,const FSlateIMTextParams & Params)
```

Передаёт управление SlateIM::Text с аргументами InText, Params. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает SlateIM::Text(InText, Params)
```

<a id="sym-327751"></a>

## USlateIMBlueprintFunctionLibrary::EditableText

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 482 · function

```
bool USlateIMBlueprintFunctionLibrary::EditableText(FString & InOutText,const FSlateIMEditableTextParams & Params)
```

Возвращает результат SlateIM::EditableText с аргументами InOutText, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает SlateIM::EditableText(InOutText, Params)
```

<a id="sym-327752"></a>

## USlateIMBlueprintFunctionLibrary::ImageName

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 494 · function

```
void USlateIMBlueprintFunctionLibrary::ImageName(const FName ImageStyleName,const FSlateIMImageParams & Params)
```

Передаёт управление SlateIM::Image с аргументами ImageStyleName, Params. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает SlateIM::Image(ImageStyleName, Params)
```

<a id="sym-327753"></a>

## USlateIMBlueprintFunctionLibrary::ImageBlock

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 505 · function

```
void USlateIMBlueprintFunctionLibrary::ImageBlock(const FSlateIMImageParams & Params)
```

Передаёт управление SlateIM::Image с аргументами Params. Сам вызов записан как отдельная инструкция.

AST · строки 505–508

```
507 Вызывает SlateIM::Image(Params)
```

<a id="sym-327754"></a>

## USlateIMBlueprintFunctionLibrary::Image

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 517 · function

```
void USlateIMBlueprintFunctionLibrary::Image(UTexture2D * ImageTexture,const FSlateIMImageParams & Params)
```

Передаёт управление SlateIM::Image с аргументами ImageTexture, Params. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает SlateIM::Image(ImageTexture, Params)
```

<a id="sym-327755"></a>

## USlateIMBlueprintFunctionLibrary::ImageTexture

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 529 · function

```
void USlateIMBlueprintFunctionLibrary::ImageTexture(UTextureRenderTarget2D * ImageRenderTarget,const FSlateIMImageParams & Params)
```

Передаёт управление SlateIM::Image с аргументами ImageRenderTarget, Params. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает SlateIM::Image(ImageRenderTarget, Params)
```

<a id="sym-327756"></a>

## USlateIMBlueprintFunctionLibrary::ImageMaterial

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 542 · function

```
void USlateIMBlueprintFunctionLibrary::ImageMaterial(UMaterialInterface * ImageMaterial,FVector2D BrushSize,const FSlateIMImageParams & Params)
```

Передаёт управление SlateIM::Image с аргументами ImageMaterial, BrushSize, Params. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает SlateIM::Image(ImageMaterial, BrushSize, Params)
```

<a id="sym-327757"></a>

## USlateIMBlueprintFunctionLibrary::Button

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 556 · function

```
bool USlateIMBlueprintFunctionLibrary::Button(const FString & InText,const FSlateIMButtonParams & Params)
```

Возвращает результат SlateIM::Button с аргументами InText, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает SlateIM::Button(InText, Params)
```

<a id="sym-327758"></a>

## USlateIMBlueprintFunctionLibrary::CheckBox

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 570 · function

```
bool USlateIMBlueprintFunctionLibrary::CheckBox(bool & InOutCurrentState,const FSlateIMCheckBoxParams & Params)
```

Возвращает результат SlateIM::CheckBox с аргументами InOutCurrentState, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает SlateIM::CheckBox(InOutCurrentState, Params)
```

<a id="sym-327759"></a>

## USlateIMBlueprintFunctionLibrary::SpinBoxFloat

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 584 · function

```
bool USlateIMBlueprintFunctionLibrary::SpinBoxFloat(float & InOutValue,const FSlateIMSpinBoxFloatParams & Params)
```

AST · строки 584–587

```
586 Возвращает SlateIM::SpinBox<float>(InOutValue, Params)
```

<a id="sym-327760"></a>

## USlateIMBlueprintFunctionLibrary::SpinBoxDouble

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 598 · function

```
bool USlateIMBlueprintFunctionLibrary::SpinBoxDouble(double & InOutValue,const FSlateIMSpinBoxDoubleParams & Params)
```

AST · строки 598–601

```
600 Возвращает SlateIM::SpinBox<double>(InOutValue, Params)
```

<a id="sym-327761"></a>

## USlateIMBlueprintFunctionLibrary::SpinBoxInt32

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 612 · function

```
bool USlateIMBlueprintFunctionLibrary::SpinBoxInt32(int32 & InOutValue,const FSlateIMSpinBoxInt32Params & Params)
```

AST · строки 612–615

```
614 Возвращает SlateIM::SpinBox<int32>(InOutValue, Params)
```

<a id="sym-327762"></a>

## USlateIMBlueprintFunctionLibrary::Slider

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 626 · function

```
bool USlateIMBlueprintFunctionLibrary::Slider(float & InOutValue,const FSlateIMSliderParams & Params)
```

Возвращает результат SlateIM::Slider с аргументами InOutValue, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает SlateIM::Slider(InOutValue, Params)
```

<a id="sym-327763"></a>

## USlateIMBlueprintFunctionLibrary::ProgressBar

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 638 · function

```
void USlateIMBlueprintFunctionLibrary::ProgressBar(TOptional<float> Percent,const FSlateIMProgressBarParams & Params)
```

Передаёт управление SlateIM::ProgressBar с аргументами Percent, Params. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает SlateIM::ProgressBar(Percent, Params)
```

<a id="sym-327764"></a>

## USlateIMBlueprintFunctionLibrary::ComboBox

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 653 · function

```
bool USlateIMBlueprintFunctionLibrary::ComboBox(const TArray<FString> & ComboItems,int32 & InOutSelectedItemIndex,const FSlateIMComboBoxParams & Params)
```

Возвращает результат SlateIM::ComboBox с аргументами ComboItems, InOutSelectedItemIndex, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает SlateIM::ComboBox(ComboItems, InOutSelectedItemIndex, Params)
```

<a id="sym-327765"></a>

## USlateIMBlueprintFunctionLibrary::SelectionList

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 668 · function

```
bool USlateIMBlueprintFunctionLibrary::SelectionList(const TArray<FString> & ListItems,int32 & InOutSelectedItemIndex,const FSlateIMSelectionListParams & Params)
```

Возвращает результат SlateIM::SelectionList с аргументами ListItems, InOutSelectedItemIndex, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает SlateIM::SelectionList(ListItems, InOutSelectedItemIndex, Params)
```

<a id="sym-327766"></a>

## USlateIMBlueprintFunctionLibrary::Spacer

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 679 · function

```
void USlateIMBlueprintFunctionLibrary::Spacer(const FVector2D & Size)
```

Передаёт управление SlateIM::Spacer с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает SlateIM::Spacer(Size)
```

<a id="sym-327767"></a>

## USlateIMBlueprintFunctionLibrary::BeginContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 690 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginContextMenuAnchor()
```

Возвращает результат SlateIM::BeginContextMenuAnchor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 690–693

```
692 Возвращает SlateIM::BeginContextMenuAnchor()
```

<a id="sym-327768"></a>

## USlateIMBlueprintFunctionLibrary::EndContextMenuAnchor

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 696 · function

```
void USlateIMBlueprintFunctionLibrary::EndContextMenuAnchor()
```

Передаёт управление SlateIM::EndContextMenuAnchor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает SlateIM::EndContextMenuAnchor()
```

<a id="sym-327769"></a>

## USlateIMBlueprintFunctionLibrary::BeginMenuBar

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 707 · function

```
void USlateIMBlueprintFunctionLibrary::BeginMenuBar()
```

Передаёт управление SlateIM::BeginMenuBar без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает SlateIM::BeginMenuBar()
```

<a id="sym-327770"></a>

## USlateIMBlueprintFunctionLibrary::EndMenuBar

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 716 · function

```
void USlateIMBlueprintFunctionLibrary::EndMenuBar()
```

Передаёт управление SlateIM::EndMenuBar без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 716–719

```
718 Вызывает SlateIM::EndMenuBar()
```

<a id="sym-327771"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 725 · function

```
void USlateIMBlueprintFunctionLibrary::AddMenuBarEntry(const FString & InMenuName)
```

Передаёт управление SlateIM::AddMenuBarEntry с аргументами InMenuName. Сам вызов записан как отдельная инструкция.

AST · строки 725–728

```
727 Вызывает SlateIM::AddMenuBarEntry(InMenuName)
```

<a id="sym-327772"></a>

## USlateIMBlueprintFunctionLibrary::EndMenuBarEntry

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 734 · function

```
void USlateIMBlueprintFunctionLibrary::EndMenuBarEntry()
```

Передаёт управление SlateIM::EndMenuBarEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает SlateIM::EndMenuBarEntry()
```

<a id="sym-327773"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuSection

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 745 · function

```
void USlateIMBlueprintFunctionLibrary::AddMenuSection(const FString & SectionText)
```

Передаёт управление SlateIM::AddMenuSection с аргументами SectionText. Сам вызов записан как отдельная инструкция.

AST · строки 745–748

```
747 Вызывает SlateIM::AddMenuSection(SectionText)
```

<a id="sym-327774"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuSeparator

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 754 · function

```
void USlateIMBlueprintFunctionLibrary::AddMenuSeparator()
```

Передаёт управление SlateIM::AddMenuSeparator без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает SlateIM::AddMenuSeparator()
```

<a id="sym-327775"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuButton

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 768 · function

```
bool USlateIMBlueprintFunctionLibrary::AddMenuButton(const FString & RowText,const FSlateIMMenuButtonParams & Params)
```

Возвращает результат SlateIM::AddMenuButton с аргументами RowText, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает SlateIM::AddMenuButton(RowText, Params)
```

<a id="sym-327776"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuToggleButton

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 783 · function

```
bool USlateIMBlueprintFunctionLibrary::AddMenuToggleButton(const FString & RowText,bool & InOutCurrentState,const FSlateIMMenuButtonParams & Params)
```

Возвращает результат SlateIM::AddMenuToggleButton с аргументами RowText, InOutCurrentState, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает SlateIM::AddMenuToggleButton(RowText, InOutCurrentState, Params)
```

<a id="sym-327777"></a>

## USlateIMBlueprintFunctionLibrary::AddMenuCheckButton

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 798 · function

```
bool USlateIMBlueprintFunctionLibrary::AddMenuCheckButton(const FString & RowText,bool & InOutCurrentState,const FSlateIMMenuButtonParams & Params)
```

Возвращает результат SlateIM::AddMenuCheckButton с аргументами RowText, InOutCurrentState, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает SlateIM::AddMenuCheckButton(RowText, InOutCurrentState, Params)
```

<a id="sym-327778"></a>

## USlateIMBlueprintFunctionLibrary::BeginSubMenu

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 809 · function

```
void USlateIMBlueprintFunctionLibrary::BeginSubMenu(const FString & SubMenuText)
```

Передаёт управление SlateIM::BeginSubMenu с аргументами SubMenuText. Сам вызов записан как отдельная инструкция.

AST · строки 809–812

```
811 Вызывает SlateIM::BeginSubMenu(SubMenuText)
```

<a id="sym-327779"></a>

## USlateIMBlueprintFunctionLibrary::EndSubMenu

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 815 · function

```
void USlateIMBlueprintFunctionLibrary::EndSubMenu()
```

Передаёт управление SlateIM::EndSubMenu без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает SlateIM::EndSubMenu()
```

<a id="sym-327780"></a>

## USlateIMBlueprintFunctionLibrary::BeginTabGroup

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 826 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTabGroup(FName TabGroupId)
```

Передаёт управление SlateIM::BeginTabGroup с аргументами TabGroupId. Сам вызов записан как отдельная инструкция.

AST · строки 826–829

```
828 Вызывает SlateIM::BeginTabGroup(TabGroupId)
```

<a id="sym-327781"></a>

## USlateIMBlueprintFunctionLibrary::EndTabGroup

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 835 · function

```
void USlateIMBlueprintFunctionLibrary::EndTabGroup()
```

Передаёт управление SlateIM::EndTabGroup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 835–838

```
837 Вызывает SlateIM::EndTabGroup()
```

<a id="sym-327782"></a>

## USlateIMBlueprintFunctionLibrary::BeginTabStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 844 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTabStack()
```

Передаёт управление SlateIM::BeginTabStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 844–847

```
846 Вызывает SlateIM::BeginTabStack()
```

<a id="sym-327783"></a>

## USlateIMBlueprintFunctionLibrary::EndTabStack

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 853 · function

```
void USlateIMBlueprintFunctionLibrary::EndTabStack()
```

Передаёт управление SlateIM::EndTabStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 853–856

```
855 Вызывает SlateIM::EndTabStack()
```

<a id="sym-327784"></a>

## USlateIMBlueprintFunctionLibrary::BeginTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 864 · function

```
void USlateIMBlueprintFunctionLibrary::BeginTabSplitter(TEnumAsByte<EOrientation> Orientation)
```

Передаёт управление SlateIM::BeginTabSplitter с аргументами Orientation. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает SlateIM::BeginTabSplitter(Orientation)
```

<a id="sym-327785"></a>

## USlateIMBlueprintFunctionLibrary::EndTabSplitter

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 873 · function

```
void USlateIMBlueprintFunctionLibrary::EndTabSplitter()
```

Передаёт управление SlateIM::EndTabSplitter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 873–876

```
875 Вызывает SlateIM::EndTabSplitter()
```

<a id="sym-327786"></a>

## USlateIMBlueprintFunctionLibrary::TabSplitterSizeCoefficient

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 884 · function

```
void USlateIMBlueprintFunctionLibrary::TabSplitterSizeCoefficient(float SizeCoefficient)
```

Передаёт управление SlateIM::TabSplitterSizeCoefficient с аргументами SizeCoefficient. Сам вызов записан как отдельная инструкция.

AST · строки 884–887

```
886 Вызывает SlateIM::TabSplitterSizeCoefficient(SizeCoefficient)
```

<a id="sym-327787"></a>

## USlateIMBlueprintFunctionLibrary::BeginTab

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 898 · function

```
bool USlateIMBlueprintFunctionLibrary::BeginTab(const FName & TabId,const FSlateIMTabParams & Params)
```

Возвращает результат SlateIM::BeginTab с аргументами TabId, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает SlateIM::BeginTab(TabId, Params)
```

<a id="sym-327788"></a>

## USlateIMBlueprintFunctionLibrary::EndTab

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 907 · function

```
void USlateIMBlueprintFunctionLibrary::EndTab()
```

Передаёт управление SlateIM::EndTab без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает SlateIM::EndTab()
```

<a id="sym-327789"></a>

## USlateIMBlueprintFunctionLibrary::ActivateTab

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 922 · function

```
void USlateIMBlueprintFunctionLibrary::ActivateTab(const FName & TabId)
```

Передаёт управление SlateIM::ActivateTab с аргументами TabId. Сам вызов записан как отдельная инструкция.

AST · строки 922–925

```
924 Вызывает SlateIM::ActivateTab(TabId)
```

<a id="sym-327790"></a>

## USlateIMBlueprintFunctionLibrary::CanUpdateSlateIM

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 933 · function

```
bool USlateIMBlueprintFunctionLibrary::CanUpdateSlateIM()
```

Возвращает результат SlateIM::CanUpdateSlateIM без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–936

```
935 Возвращает SlateIM::CanUpdateSlateIM()
```

<a id="sym-327791"></a>

## USlateIMBlueprintFunctionLibrary::BeginDisabledState

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 944 · function

```
void USlateIMBlueprintFunctionLibrary::BeginDisabledState()
```

Передаёт управление SlateIM::BeginDisabledState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 944–947

```
946 Вызывает SlateIM::BeginDisabledState()
```

<a id="sym-327792"></a>

## USlateIMBlueprintFunctionLibrary::EndDisabledState

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 950 · function

```
void USlateIMBlueprintFunctionLibrary::EndDisabledState()
```

Передаёт управление SlateIM::EndDisabledState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 950–953

```
952 Вызывает SlateIM::EndDisabledState()
```

<a id="sym-327793"></a>

## USlateIMBlueprintFunctionLibrary::SetToolTip

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 961 · function

```
void USlateIMBlueprintFunctionLibrary::SetToolTip(const FString & NextToolTip)
```

Передаёт управление SlateIM::SetToolTip с аргументами NextToolTip. Сам вызов записан как отдельная инструкция.

AST · строки 961–964

```
963 Вызывает SlateIM::SetToolTip(NextToolTip)
```

<a id="sym-327794"></a>

## USlateIMBlueprintFunctionLibrary::ModalDialog

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 979 · function

```
EAppReturnType::Type USlateIMBlueprintFunctionLibrary::ModalDialog(EAppMsgType::Type MessageType,const FString & DialogText,const FSlateIMModalDialogParams & Params)
```

Возвращает результат SlateIM::ModalDialog с аргументами MessageType, DialogText, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает SlateIM::ModalDialog(MessageType, DialogText, Params)
```

<a id="sym-327795"></a>

## USlateIMBlueprintFunctionLibrary::IsHovered

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 990 · function

```
bool USlateIMBlueprintFunctionLibrary::IsHovered()
```

Возвращает результат SlateIM::IsHovered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает SlateIM::IsHovered()
```

<a id="sym-327796"></a>

## USlateIMBlueprintFunctionLibrary::IsFocused

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1002 · function

```
bool USlateIMBlueprintFunctionLibrary::IsFocused(ESlateIMFocusDepth Depth)
```

Возвращает результат SlateIM::IsFocused с аргументами Depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1002–1005

```
1004 Возвращает SlateIM::IsFocused(Depth)
```

<a id="sym-327797"></a>

## USlateIMBlueprintFunctionLibrary::BeginGraph

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1011 · function

```
void USlateIMBlueprintFunctionLibrary::BeginGraph()
```

Передаёт управление SlateIM::BeginGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1011–1014

```
1013 Вызывает SlateIM::BeginGraph()
```

<a id="sym-327798"></a>

## USlateIMBlueprintFunctionLibrary::EndGraph

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1020 · function

```
void USlateIMBlueprintFunctionLibrary::EndGraph()
```

Передаёт управление SlateIM::EndGraph без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1020–1023

```
1022 Вызывает SlateIM::EndGraph()
```

<a id="sym-327799"></a>

## USlateIMBlueprintFunctionLibrary::GraphLinePoints

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1032 · function

```
void USlateIMBlueprintFunctionLibrary::GraphLinePoints(const TArray<FVector2D> & Points,const FSlateIMGraphLinePointsParams & Params)
```

AST · строки 1032–1035

```
1034 Вызывает SlateIM::GraphLine(const_cast<TArray<FVector2D>&>(Points), Params)
```

<a id="sym-327800"></a>

## USlateIMBlueprintFunctionLibrary::GraphLineValues

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1045 · function

```
void USlateIMBlueprintFunctionLibrary::GraphLineValues(const TArray<double> & Values,const FSlateIMGraphLineValuesParams & Params)
```

AST · строки 1045–1048

```
1047 Вызывает SlateIM::GraphLine(const_cast<TArray<double>&>(Values), Params)
```

<a id="sym-327801"></a>

## USlateIMBlueprintFunctionLibrary::IsKeyPressed

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1059 · function

```
bool USlateIMBlueprintFunctionLibrary::IsKeyPressed(const FKey & InKey)
```

Возвращает результат SlateIM::IsKeyPressed с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1062

```
1061 Возвращает SlateIM::IsKeyPressed(InKey)
```

<a id="sym-327802"></a>

## USlateIMBlueprintFunctionLibrary::IsKeyHeld

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1073 · function

```
bool USlateIMBlueprintFunctionLibrary::IsKeyHeld(const FKey & InKey)
```

Возвращает результат SlateIM::IsKeyHeld с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1076

```
1075 Возвращает SlateIM::IsKeyHeld(InKey)
```

<a id="sym-327803"></a>

## USlateIMBlueprintFunctionLibrary::IsKeyReleased

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1087 · function

```
bool USlateIMBlueprintFunctionLibrary::IsKeyReleased(const FKey & InKey)
```

Возвращает результат SlateIM::IsKeyReleased с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает SlateIM::IsKeyReleased(InKey)
```

<a id="sym-327804"></a>

## USlateIMBlueprintFunctionLibrary::GetKeyAnalogValue

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1101 · function

```
float USlateIMBlueprintFunctionLibrary::GetKeyAnalogValue(const FKey & InKey)
```

Возвращает результат SlateIM::GetKeyAnalogValue с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает SlateIM::GetKeyAnalogValue(InKey)
```

<a id="sym-327805"></a>

## USlateIMBlueprintFunctionLibrary::BeginCanvas

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1114 · function

```
void USlateIMBlueprintFunctionLibrary::BeginCanvas(int32 Width,int32 Height,const FSlateIMEngineCanvasParams & CanvasParams)
```

Передаёт управление SlateIM::Canvas::BeginCanvas с аргументами Width, Height, CanvasParams. Сам вызов записан как отдельная инструкция.

AST · строки 1114–1117

```
1116 Вызывает SlateIM::Canvas::BeginCanvas(Width, Height, CanvasParams)
```

<a id="sym-327806"></a>

## USlateIMBlueprintFunctionLibrary::EndCanvas

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1123 · function

```
void USlateIMBlueprintFunctionLibrary::EndCanvas()
```

Передаёт управление SlateIM::Canvas::EndCanvas без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает SlateIM::Canvas::EndCanvas()
```

<a id="sym-327807"></a>

## USlateIMBlueprintFunctionLibrary::Invalidate

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1132 · function

```
void USlateIMBlueprintFunctionLibrary::Invalidate()
```

Передаёт управление SlateIM::Canvas::Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1135

```
1134 Вызывает SlateIM::Canvas::Invalidate()
```

<a id="sym-327808"></a>

## USlateIMBlueprintFunctionLibrary::SetClip

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1139 · function

```
void USlateIMBlueprintFunctionLibrary::SetClip(const FVector2f & ClipPosition)
```

Передаёт управление SlateIM::Canvas::SetClip с аргументами ClipPosition. Сам вызов записан как отдельная инструкция.

AST · строки 1139–1142

```
1141 Вызывает SlateIM::Canvas::SetClip(ClipPosition)
```

<a id="sym-327809"></a>

## USlateIMBlueprintFunctionLibrary::SetLinearDrawColor

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1146 · function

```
void USlateIMBlueprintFunctionLibrary::SetLinearDrawColor(const FLinearColor & Color)
```

Передаёт управление SlateIM::Canvas::SetDrawColor с аргументами Color. Сам вызов записан как отдельная инструкция.

AST · строки 1146–1149

```
1148 Вызывает SlateIM::Canvas::SetDrawColor(Color)
```

<a id="sym-327810"></a>

## USlateIMBlueprintFunctionLibrary::SetDrawColor

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1152 · function

```
void USlateIMBlueprintFunctionLibrary::SetDrawColor(const FColor & Color)
```

Передаёт управление SlateIM::Canvas::SetDrawColor с аргументами Color. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает SlateIM::Canvas::SetDrawColor(Color)
```

<a id="sym-327811"></a>

## USlateIMBlueprintFunctionLibrary::DrawIcon

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1165 · function

```
void USlateIMBlueprintFunctionLibrary::DrawIcon(const FCanvasIcon & Icon,const FVector2f & CanvasPosition,const FVector2f & Scale)
```

Передаёт управление SlateIM::Canvas::DrawIcon с аргументами Icon, CanvasPosition, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 1165–1168

```
1167 Вызывает SlateIM::Canvas::DrawIcon(Icon, CanvasPosition, Scale)
```

<a id="sym-327812"></a>

## USlateIMBlueprintFunctionLibrary::DrawLine

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1179 · function

```
void USlateIMBlueprintFunctionLibrary::DrawLine(const FVector2D & CanvasPositionA,const FVector2D & CanvasPositionB,float Thickness,FLinearColor RenderColor)
```

Передаёт управление SlateIM::Canvas::DrawLine с аргументами CanvasPositionA, CanvasPositionB, Thickness, RenderColor. Сам вызов записан как отдельная инструкция.

AST · строки 1179–1182

```
1181 Вызывает SlateIM::Canvas::DrawLine(CanvasPositionA, CanvasPositionB, Thickness, RenderColor)
```

<a id="sym-327813"></a>

## USlateIMBlueprintFunctionLibrary::DrawTexture

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1193 · function

```
void USlateIMBlueprintFunctionLibrary::DrawTexture(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FSlateIMEngineTileRenderParams & RenderParams)
```

Передаёт управление SlateIM::Canvas::DrawTexture с аргументами RenderTexture, CanvasPosition, CanvasSize, RenderParams. Сам вызов записан как отдельная инструкция.

AST · строки 1193–1196

```
1195 Вызывает SlateIM::Canvas::DrawTexture(RenderTexture, CanvasPosition, CanvasSize, RenderParams)
```

<a id="sym-327814"></a>

## USlateIMBlueprintFunctionLibrary::DrawMaterial

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1207 · function

```
void USlateIMBlueprintFunctionLibrary::DrawMaterial(UMaterialInterface * RenderMaterial,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FSlateIMEngineTileRenderParams & RenderParams)
```

Передаёт управление SlateIM::Canvas::DrawMaterial с аргументами RenderMaterial, CanvasPosition, CanvasSize, RenderParams. Сам вызов записан как отдельная инструкция.

AST · строки 1207–1210

```
1209 Вызывает SlateIM::Canvas::DrawMaterial(RenderMaterial, CanvasPosition, CanvasSize, RenderParams)
```

<a id="sym-327815"></a>

## USlateIMBlueprintFunctionLibrary::DrawText

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1221 · function

```
void USlateIMBlueprintFunctionLibrary::DrawText(UFont * RenderFont,const FString & RenderText,const FVector2D & CanvasPosition,const FSlateIMEngineTextRenderParams & RenderParams)
```

Передаёт управление SlateIM::Canvas::DrawText с аргументами RenderFont, RenderText, CanvasPosition, RenderParams. Сам вызов записан как отдельная инструкция.

AST · строки 1221–1224

```
1223 Вызывает SlateIM::Canvas::DrawText(RenderFont, RenderText, CanvasPosition, RenderParams)
```

<a id="sym-327816"></a>

## USlateIMBlueprintFunctionLibrary::DrawTextRenderInfo

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1238 · function

```
void USlateIMBlueprintFunctionLibrary::DrawTextRenderInfo(UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,const FVector2f & Scale,const FFontRenderInfo & RenderInfo)
```

Передаёт управление SlateIM::Canvas::DrawText с аргументами RenderFont, RenderText, CanvasPosition, Scale, RenderInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1241

```
1240 Вызывает SlateIM::Canvas::DrawText(RenderFont, RenderText, CanvasPosition, Scale, RenderInfo)
```

<a id="sym-327817"></a>

## USlateIMBlueprintFunctionLibrary::DrawWrappedText

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1260 · function

```
void USlateIMBlueprintFunctionLibrary::DrawWrappedText(const UFont * RenderFont,const FString & RenderText,const FVector2f & CanvasPosition,bool bCenterTextX,bool bCenterTextY,const FVector2f & Scale,const FFontRenderInfo & RenderInfo)
```

Передаёт управление SlateIM::Canvas::DrawWrappedText с аргументами RenderFont, RenderText, CanvasPosition, bCenterTextX, bCenterTextY, Scale, RenderInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1260–1263

```
1262 Вызывает SlateIM::Canvas::DrawWrappedText(RenderFont, RenderText, CanvasPosition, bCenterTextX, bCenterTextY, Scale, RenderInfo)
```

<a id="sym-327818"></a>

## USlateIMBlueprintFunctionLibrary::DrawBorder

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1279 · function

```
void USlateIMBlueprintFunctionLibrary::DrawBorder(UTexture * BorderTexture,UTexture * BackgroundTexture,UTexture * LeftBorderTexture,UTexture * RightBorderTexture,UTexture * TopBorderTexture,UTexture * BottomBorderTexture,const FVector2D & CanvasPosition,const FVector2D & CanvasSize,const FSlateIMEngineBorderRenderParams & RenderParams)
```

Передаёт управление SlateIM::Canvas::DrawBorder с аргументами BorderTexture, BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1282

```
1281 Вызывает SlateIM::Canvas::DrawBorder(BorderTexture, BackgroundTexture, LeftBorderTexture, RightBorderTexture, TopBorderTexture, BottomBorderTexture, CanvasPosition, CanvasSize, RenderParams)
```

<a id="sym-327819"></a>

## USlateIMBlueprintFunctionLibrary::DrawBox

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1294 · function

```
void USlateIMBlueprintFunctionLibrary::DrawBox(const FVector2D & CanvasPosition,const FVector2D & CanvasSize,float Thickness,FLinearColor RenderColor)
```

Передаёт управление SlateIM::Canvas::DrawBox с аргументами CanvasPosition, CanvasSize, Thickness, RenderColor. Сам вызов записан как отдельная инструкция.

AST · строки 1294–1297

```
1296 Вызывает SlateIM::Canvas::DrawBox(CanvasPosition, CanvasSize, Thickness, RenderColor)
```

<a id="sym-327820"></a>

## USlateIMBlueprintFunctionLibrary::DrawPolygon

Plugins/Experimental/SlateIM/Source/SlateIMBlueprint/Public/SlateIMBlueprintFunctionLibrary.h, строка 1309 · function

```
void USlateIMBlueprintFunctionLibrary::DrawPolygon(UTexture * RenderTexture,const FVector2D & CanvasPosition,const FVector2D & Radius,int32 NumberOfSides,FLinearColor RenderColor)
```

Передаёт управление SlateIM::Canvas::DrawPolygon с аргументами RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor. Сам вызов записан как отдельная инструкция.

AST · строки 1309–1312

```
1311 Вызывает SlateIM::Canvas::DrawPolygon(RenderTexture, CanvasPosition, Radius, NumberOfSides, RenderColor)
```

<a id="sym-327821"></a>

## USlateIMEngineCanvasDrawCommandList::USlateIMEngineCanvasDrawCommandList

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 5 · function

```
USlateIMEngineCanvasDrawCommandList::USlateIMEngineCanvasDrawCommandList()
```

AST · строки 5–9

```
6 Инициализирует — : UpdateType(ESlateIMEngineCanvasUpdateType::EveryFrame) , bInvalidated(true)
8 Пустое тело функции.
```

<a id="sym-327822"></a>

## USlateIMEngineCanvasDrawCommandList::GetUpdateType

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 11 · function

```
ESlateIMEngineCanvasUpdateType USlateIMEngineCanvasDrawCommandList::GetUpdateType() const
```

AST · строки 11–14

```
13 Возвращает UpdateType
```

<a id="sym-327823"></a>

## USlateIMEngineCanvasDrawCommandList::SetUpdateType

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 16 · function

```
void USlateIMEngineCanvasDrawCommandList::SetUpdateType(ESlateIMEngineCanvasUpdateType InUpdateType)
```

Выполняет присваивание UpdateType из InUpdateType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в UpdateType значение InUpdateType
```

<a id="sym-327824"></a>

## USlateIMEngineCanvasDrawCommandList::Invalidate

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 21 · function

```
void USlateIMEngineCanvasDrawCommandList::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в bInvalidated значение true
```

<a id="sym-327825"></a>

## USlateIMEngineCanvasDrawCommandList::NeedsUpdate

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 26 · function

```
bool USlateIMEngineCanvasDrawCommandList::NeedsUpdate() const
```

AST · строки 26–40

```
28 Выбор ветви — switch (UpdateType)
30   Ветка ESlateIMEngineCanvasUpdateType::Invalidation
31     Возвращает bInvalidated
33   Ветка ESlateIMEngineCanvasUpdateType::EveryFrame
34     Возвращает true
36   Ветка default
37     Вызывает ensureAlwaysMsgf(false, TEXT("Invalid update time [%d]."), static_cast<uint8>(UpdateType))
38     Возвращает false
```

<a id="sym-327826"></a>

## USlateIMEngineCanvasDrawCommandList::EnqueueCommand

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 42 · function

```
void USlateIMEngineCanvasDrawCommandList::EnqueueCommand(FCanvasDrawCommand && InDrawCommand)
```

AST · строки 42–45

```
44 Вызывает DrawCommands.Add(Forward<FCanvasDrawCommand>(InDrawCommand))
```

<a id="sym-327827"></a>

## USlateIMEngineCanvasDrawCommandList::ProcessCommands

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Private/Implementation/SlateIMEngineCanvasDrawCommandList.cpp, строка 47 · function

```
void USlateIMEngineCanvasDrawCommandList::ProcessCommands(UCanvas * InCanvas,int32 InWidth,int32 InHeight)
```

AST · строки 47–59

```
49 Перебор — for (const FCanvasDrawCommand& DrawCommand : DrawCommands)
51   Вызывает DrawCommand.ExecuteIfBound(InCanvas)
55 Вызывает DrawCommands.Reset()
58 Записывает в bInvalidated значение false
```

<a id="sym-327828"></a>

## USlateIMEngineCanvasDrawCommandList::DECLARE_DELEGATE_OneParam

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 21 · prototype

```
USlateIMEngineCanvasDrawCommandList::DECLARE_DELEGATE_OneParam(FCanvasDrawCommand,UCanvas *)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FCanvasDrawCommand,UCanvas *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-327829"></a>

## USlateIMEngineCanvasDrawCommandList::GetUpdateType

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 25 · prototype

```
ESlateIMEngineCanvasUpdateType USlateIMEngineCanvasDrawCommandList::GetUpdateType() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327822)

<a id="sym-327830"></a>

## USlateIMEngineCanvasDrawCommandList::SetUpdateType

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 27 · prototype

```
void USlateIMEngineCanvasDrawCommandList::SetUpdateType(ESlateIMEngineCanvasUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0328.md#sym-327823)

<a id="sym-327831"></a>

## USlateIMEngineCanvasDrawCommandList::Invalidate

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 29 · prototype

```
void USlateIMEngineCanvasDrawCommandList::Invalidate()
```

[Разбор связанной реализации](symbols-0328.md#sym-327824)

<a id="sym-327832"></a>

## USlateIMEngineCanvasDrawCommandList::NeedsUpdate

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 31 · prototype

```
bool USlateIMEngineCanvasDrawCommandList::NeedsUpdate() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327825)

<a id="sym-327833"></a>

## USlateIMEngineCanvasDrawCommandList::EnqueueCommand

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 33 · prototype

```
void USlateIMEngineCanvasDrawCommandList::EnqueueCommand(FCanvasDrawCommand && InDrawCommand)
```

[Разбор связанной реализации](symbols-0328.md#sym-327826)

<a id="sym-327834"></a>

## USlateIMEngineCanvasDrawCommandList::ProcessCommands

Plugins/Experimental/SlateIM/Source/SlateIMEngine/Public/Implementation/SlateIMEngineCanvasDrawCommandList.h, строка 36 · prototype

```
void USlateIMEngineCanvasDrawCommandList::ProcessCommands(UCanvas * InCanvas,int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0328.md#sym-327827)

<a id="sym-327835"></a>

## ASlateIMInGameNomadTab::Init

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 11 · function

```
void ASlateIMInGameNomadTab::Init(const FName & InTabName,const FStringView & InTabTitle,const FSlateIcon & InTabIcon)
```

AST · строки 11–16

```
13 Записывает в TabName значение InTabName
14 Записывает в TabTitle значение FText::FromStringView(InTabTitle)
15 Записывает в TabIcon значение InTabIcon
```

<a id="sym-327836"></a>

## ASlateIMInGameNomadTab::OnWidgetStarted

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 18 · function

```
void ASlateIMInGameNomadTab::OnWidgetStarted()
```

AST · строки 18–32

```
20 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab) .Label(TabTitle) .OnTabActivated_Lambda([this](TSharedRef<SDockTab>, ETabActivationCause) { OnTabActivated(); }) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>) { OnTabDeactivated(); }); })) .SetIcon(TabIcon)
```

<a id="sym-327837"></a>

## ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 21 · function

```
ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102(const FSpawnTabArgs&)
```

Лямбда AST · строки 21–30

```
20 Захват лямбды — [this]
22 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .TabRole(ETabRole::NomadTab) .Label(TabTitle) .OnTabActivated_Lambda([this](TSharedRef<SDockTab>, ETabActivationCause) { OnTabActivated(); }) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>) { OnTabDeactivated(); })
```

<a id="sym-327838"></a>

## ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102::__anonff163e810202

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 27 · function

```
ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102::__anonff163e810202(TSharedRef<SDockTab>, ETabActivationCause)
```

Лямбда AST · строки 27–27

```
26 Захват лямбды — [this]
27 Вызывает OnTabActivated()
```

<a id="sym-327839"></a>

## ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102::__anonff163e810302

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 29 · function

```
ASlateIMInGameNomadTab::OnWidgetStarted::__anonff163e810102::__anonff163e810302(TSharedRef<SDockTab>)
```

Лямбда AST · строки 29–29

```
28 Захват лямбды — [this]
29 Вызывает OnTabDeactivated()
```

<a id="sym-327840"></a>

## ASlateIMInGameNomadTab::OnWidgetStopped

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 34 · function

```
void ASlateIMInGameNomadTab::OnWidgetStopped()
```

AST · строки 34–46

```
36 Если (TSharedPtr<SDockTab> RootTabPin = RootTab.Pin())
38   Вызывает RootTabPin->SetOnTabActivated(SDockTab::FOnTabActivatedCallback())
39   Вызывает RootTabPin->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
40   Вызывает RootTabPin->RequestCloseTab()
41   Вызывает RootTab.Reset()
42   Вызывает TabContent.Reset()
45 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabName)
```

<a id="sym-327841"></a>

## ASlateIMInGameNomadTab::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 48 · function

```
void ASlateIMInGameNomadTab::DrawWidget(const float DeltaTime)
```

AST с фрагментами · строки 48–83

```
50 Если (!SlateIM::CanUpdateSlateIM())
52   Завершает вызов без значения
55 Объявляет — TSharedPtr<SDockTab> RootTabPin = RootTab.Pin();
56 Если (!RootTabPin.IsValid())
59   Записывает в RootTab значение RootTabPin = FGlobalTabmanager::Get()->TryInvokeTab(TabName)
60   Вызывает check(RootTabPin.IsValid())
63 Объявляет — TSharedPtr<SWidget> NewExposedWidget;
64 Если (SlateIM::BeginExposedRoot(TabName, NewExposedWidget))
66   Вызывает DrawContent(DeltaTime)
68 Вызывает SlateIM::EndRoot()
70 Если (NewExposedWidget.IsValid())
72   Если (NewExposedWidget != TabContent)
74     Вызывает RootTabPin->SetContent(NewExposedWidget.ToSharedRef())
75     Записывает в TabContent значение NewExposedWidget
78 Иначе
80   Вызывает RootTabPin->RequestCloseTab()
81   Вызывает OnTabDeactivated()
```

<a id="sym-327842"></a>

## ASlateIMInGameNomadTab::OnTabActivated

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 85 · function

```
void ASlateIMInGameNomadTab::OnTabActivated()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-327843"></a>

## ASlateIMInGameNomadTab::OnTabDeactivated

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameNomadTab.cpp, строка 89 · function

```
void ASlateIMInGameNomadTab::OnTabDeactivated()
```

AST · строки 89–97

```
91 Вызывает TabContent.Reset()
92 Если (!bDestroyRequested)
94   Записывает в bDestroyRequested значение true
95   Вызывает Server_Destroy()
```

<a id="sym-327844"></a>

## ASlateIMInGameWidgetBase::ASlateIMInGameWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 12 · function

```
ASlateIMInGameWidgetBase::ASlateIMInGameWidgetBase()
```

AST · строки 12–22

```
14 Записывает в PrimaryActorTick.bCanEverTick значение false
15 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
17 Записывает в bReplicates значение true
18 Записывает в bAlwaysRelevant значение true
20 Вызывает SetNetUpdateFrequency(3.f)
21 Вызывает SetMinNetUpdateFrequency(3.f)
```

<a id="sym-327845"></a>

## ASlateIMInGameWidgetBase::BeginPlay

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 24 · function

```
void ASlateIMInGameWidgetBase::BeginPlay()
```

AST · строки 24–32

```
26 Вызывает Super::BeginPlay()
28 Если (IsLocallyControlled())
30   Вызывает StartWidget()
```

<a id="sym-327846"></a>

## ASlateIMInGameWidgetBase::EndPlay

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 34 · function

```
void ASlateIMInGameWidgetBase::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 34–42

```
36 Если (IsLocallyControlled())
38   Вызывает StopWidget()
41 Вызывает Super::EndPlay(Reason)
```

<a id="sym-327847"></a>

## ASlateIMInGameWidgetBase::OnRep_Owner

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 44 · function

```
void ASlateIMInGameWidgetBase::OnRep_Owner()
```

AST · строки 44–59

```
46 Вызывает Super::OnRep_Owner()
48 Если (HasActorBegunPlay())
50   Если (IsLocallyControlled())
52     Вызывает StartWidget()
54   Иначе
56     Вызывает StopWidget()
```

<a id="sym-327848"></a>

## ASlateIMInGameWidgetBase::PreReplication

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 61 · function

```
void ASlateIMInGameWidgetBase::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

AST · строки 61–71

```
63 Вызывает Super::PreReplication(ChangedPropertyTracker)
65 Ветка препроцессора — #if WITH_SERVER_CODE
66   Если (HasAuthority())
68     Вызывает GenerateServerSnapshot()
```

<a id="sym-327849"></a>

## ASlateIMInGameWidgetBase::IsNetRelevantFor

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 73 · function

```
bool ASlateIMInGameWidgetBase::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 73–76

```
75 Возвращает GetOwner() != nullptr && GetOwner() == RealViewer
```

<a id="sym-327850"></a>

## ASlateIMInGameWidgetBase::GetPlayerController

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 78 · function

```
APlayerController * ASlateIMInGameWidgetBase::GetPlayerController() const
```

AST · строки 78–81

```
80 Возвращает Cast<APlayerController>(GetOwner())
```

<a id="sym-327851"></a>

## ASlateIMInGameWidgetBase::IsLocallyControlled

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 83 · function

```
bool ASlateIMInGameWidgetBase::IsLocallyControlled() const
```

AST · строки 83–91

```
85 Если (APlayerController* OwnerPlayerController = GetPlayerController())
87   Возвращает OwnerPlayerController->IsLocalController()
90 Возвращает false
```

<a id="sym-327852"></a>

## ASlateIMInGameWidgetBase::GetInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 93 · function

```
ASlateIMInGameWidgetBase * ASlateIMInGameWidgetBase::GetInGameWidget(const APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

AST · строки 93–106

```
95 Если (ensure(Owner && InGameWidgetClass))
97   Цикл — for (TActorIterator<ASlateIMInGameWidgetBase> It(Owner->GetWorld(), InGameWidgetClass); It; ++It)
99     Если (It->GetOwner() == Owner)
101       Возвращает *It
105 Возвращает nullptr
```

<a id="sym-327853"></a>

## ASlateIMInGameWidgetBase::EnableInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 108 · function

```
void ASlateIMInGameWidgetBase::EnableInGameWidget(APlayerController * Owner,const bool bEnable,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

AST · строки 108–118

```
110 Если (bEnable)
112   Вызывает GetOrOpenInGameWidget(Owner, InGameWidgetClass)
114 Иначе
116   Вызывает DestroyInGameWidget(Owner, InGameWidgetClass)
```

<a id="sym-327854"></a>

## ASlateIMInGameWidgetBase::StartWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 120 · function

```
void ASlateIMInGameWidgetBase::StartWidget()
```

AST · строки 120–128

```
122 Если (!WidgetTickHandle.IsValid())
124   Записывает в WidgetTickHandle значение FSlateApplication::Get().OnPreTick().AddUObject(this, &ASlateIMInGameWidgetBase::TickWidget)
126   Вызывает OnWidgetStarted()
```

<a id="sym-327855"></a>

## ASlateIMInGameWidgetBase::StopWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 130 · function

```
void ASlateIMInGameWidgetBase::StopWidget()
```

AST · строки 130–139

```
132 Если (WidgetTickHandle.IsValid())
134   Вызывает FSlateApplication::Get().OnPreTick().Remove(WidgetTickHandle)
135   Вызывает WidgetTickHandle.Reset()
137   Вызывает OnWidgetStopped()
```

<a id="sym-327856"></a>

## ASlateIMInGameWidgetBase::TickWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 141 · function

```
void ASlateIMInGameWidgetBase::TickWidget(const float DeltaTime)
```

AST · строки 141–149

```
143 Если (!SlateIM::CanUpdateSlateIM())
145   Завершает вызов без значения
148 Вызывает DrawWidget(DeltaTime)
```

<a id="sym-327857"></a>

## ASlateIMInGameWidgetBase::GetOrOpenInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 151 · function

```
ASlateIMInGameWidgetBase * ASlateIMInGameWidgetBase::GetOrOpenInGameWidget(APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

AST · строки 151–178

```
153 Если (ensure(Owner && InGameWidgetClass))
155   Если (ASlateIMInGameWidgetBase* ExistingWidget = GetInGameWidget(Owner, InGameWidgetClass))
157     Возвращает ExistingWidget
160   Если (GetDefault<ASlateIMInGameWidgetBase>(InGameWidgetClass)->bReplicates && Owner->GetWorld()->GetNetMode() == ENetMode::NM_Client)
162     Вызывает UE_LOGF(LogActor, Error, "In game widget %ls was requested but it's replicated and needs server permission.", *InGameWidgetClass->GetName())
164   Иначе
166     Объявляет — FActorSpawnParameters Params;
167     Записывает в Params.Owner значение Owner
169     Если (ASlateIMInGameWidgetBase* NewWidget = Owner->GetWorld()->SpawnActor<ASlateIMInGameWidgetBase>(InGameWidgetClass, Params))
171       Вызывает NewWidget->AttachToActor(Owner, FAttachmentTransformRules::KeepRelativeTransform)
172       Возвращает NewWidget
177 Возвращает nullptr
```

<a id="sym-327858"></a>

## ASlateIMInGameWidgetBase::DestroyInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 180 · function

```
void ASlateIMInGameWidgetBase::DestroyInGameWidget(const APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

AST · строки 180–196

```
182 Если (ensure(Owner && InGameWidgetClass))
184   Если (ASlateIMInGameWidgetBase* OpenedWidget = GetInGameWidget(Owner, InGameWidgetClass))
186     Если (GetDefault<ASlateIMInGameWidgetBase>(InGameWidgetClass)->bReplicates && Owner->GetWorld()->GetNetMode() == ENetMode::NM_Client)
188       Вызывает UE_LOGF(LogActor, Error, "Destruction of in game widget %ls was requested but it is replicated and needs server permission.", *InGameWidgetClass->GetName())
190     Иначе
192       Вызывает OpenedWidget->Destroy()
```

<a id="sym-327859"></a>

## ASlateIMInGameWidgetBase::Server_Destroy_Implementation

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetBase.cpp, строка 198 · function

```
void ASlateIMInGameWidgetBase::Server_Destroy_Implementation()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Destroy()
```

<a id="sym-327860"></a>

## USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.cpp, строка 12 · function

```
USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager()
```

AST · строки 12–24

```
14 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
15   Если (HasAnyFlags(RF_ClassDefaultObject))
17     Вызывает UCheatManager::RegisterForOnCheatManagerCreated(FOnCheatManagerCreated::FDelegate::CreateLambda( [](UCheatManager* CheatManager) { CheatManager->AddCheatManagerExtension(NewObject<ThisClass>(CheatManager)); }))
```

<a id="sym-327861"></a>

## USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager::__anon6d819e5f0102

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.cpp, строка 19 · function

```
USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager::__anon6d819e5f0102(UCheatManager* CheatManager)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Вызывает CheatManager->AddCheatManagerExtension(NewObject<ThisClass>(CheatManager))
```

<a id="sym-327862"></a>

## USlateIMInGameWidgetCheatManager::ToggleSlateIMInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.cpp, строка 26 · function

```
void USlateIMInGameWidgetCheatManager::ToggleSlateIMInGameWidget(const FString & Path) const
```

AST · строки 26–52

```
28 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
29   Объявляет — APlayerController* PlayerController = GetPlayerController();
30   Если (!PlayerController)
32     Завершает вызов без значения
35   Объявляет — const TSoftClassPtr<ASlateIMInGameWidgetBase> InGameWidgetClass = FSlateIMInGameWidgetModularFeature::FindWidgetClass(SlateIMInGameWidget::ModularFeatureName, Path);
36   Если (InGameWidgetClass.Get() == nullptr)
38     Вызывает UE_LOGF(LogConsoleResponse, Warning, "No in game widget with path '%ls'", *Path)
39     Завершает вызов без значения
42   Объявляет — const bool bIsMenuEnabled = ASlateIMInGameWidgetBase::GetInGameWidget(PlayerController, InGameWidgetClass.Get()) != nullptr;
44   Если (PlayerController->GetLocalRole() != ENetRole::ROLE_Authority)
46     Вызывает PlayerController->ServerExec(FString::Printf(TEXT("EnableInGameWidgetFromClass %s %d"), *InGameWidgetClass.ToString(), bIsMenuEnabled ? 0 : 1))
47     Завершает вызов без значения
50   Вызывает EnableInGameWidgetFromClass(InGameWidgetClass.ToString(), !bIsMenuEnabled)
```

<a id="sym-327863"></a>

## USlateIMInGameWidgetCheatManager::EnableInGameWidgetFromClass

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.cpp, строка 54 · function

```
void USlateIMInGameWidgetCheatManager::EnableInGameWidgetFromClass(const FString & ClassPath,const bool bEnable) const
```

AST · строки 54–72

```
56 Ветка препроцессора — #if UE_WITH_CHEAT_MANAGER
57   Объявляет — APlayerController* PlayerController = GetPlayerController();
58   Если (!PlayerController)
60     Завершает вызов без значения
63   Объявляет — const TSoftClassPtr<ASlateIMInGameWidgetBase> WidgetClass(ClassPath);
64   Объявляет — UClass* MenuClass = WidgetClass.LoadSynchronous();
65   Если (!MenuClass)
67     Завершает вызов без значения
70   Вызывает ASlateIMInGameWidgetBase::EnableInGameWidget(PlayerController, bEnable, MenuClass)
```

<a id="sym-327864"></a>

## USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.h, строка 15 · prototype

```
USlateIMInGameWidgetCheatManager::USlateIMInGameWidgetCheatManager()
```

[Разбор связанной реализации](symbols-0328.md#sym-327860)

<a id="sym-327865"></a>

## USlateIMInGameWidgetCheatManager::ToggleSlateIMInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.h, строка 18 · prototype

```
void USlateIMInGameWidgetCheatManager::ToggleSlateIMInGameWidget(const FString & Path) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327862)

<a id="sym-327866"></a>

## USlateIMInGameWidgetCheatManager::EnableInGameWidgetFromClass

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetCheatManager.h, строка 22 · prototype

```
void USlateIMInGameWidgetCheatManager::EnableInGameWidgetFromClass(const FString & ClassPath,const bool bEnable) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327863)

<a id="sym-327867"></a>

## FSlateIMInGameWidgetModularFeature::FSlateIMInGameWidgetModularFeature

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetModularFeature.cpp, строка 14 · function

```
FSlateIMInGameWidgetModularFeature::FSlateIMInGameWidgetModularFeature(const FString & InPath,const TSubclassOf<ASlateIMInGameWidgetBase> & InWidgetClass)
```

AST · строки 14–19

```
15 Инициализирует — : Path(InPath) , WidgetClass(InWidgetClass.Get()) , WidgetCommand(*FString::Printf(TEXT("SlateIM.ToggleInGameWidget.%s"), *InPath), TEXT(""), FConsoleCommandWithWorldDelegate::CreateRaw(this, &FSlateIMInGameWidgetModularFeature::ToggleWidget))
18 Пустое тело функции.
```

<a id="sym-327868"></a>

## FSlateIMInGameWidgetModularFeature::FindWidgetClass

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetModularFeature.cpp, строка 21 · function

```
TSoftClassPtr<ASlateIMInGameWidgetBase> FSlateIMInGameWidgetModularFeature::FindWidgetClass(const FName Type,const FString & InPath)
```

AST · строки 21–40

```
23 Объявляет — TArray<FSlateIMInGameWidgetModularFeature*> DebugWidgetModularFeatures = IModularFeatures::Get().GetModularFeatureImplementations<FSlateIMInGameWidgetModularFeature>(Type);
24 Перебор — for (FSlateIMInGameWidgetModularFeature* DebugWidgetModularFeature : DebugWidgetModularFeatures)
26   Если (!DebugWidgetModularFeature)
28     Переходит к следующей итерации — continue;
31   Если (!InPath.Equals(DebugWidgetModularFeature->Path, ESearchCase::IgnoreCase))
33     Переходит к следующей итерации — continue;
36   Возвращает DebugWidgetModularFeature->WidgetClass
39 Возвращает {}
```

<a id="sym-327869"></a>

## FSlateIMInGameWidgetModularFeature::ToggleWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWidgetModularFeature.cpp, строка 42 · function

```
void FSlateIMInGameWidgetModularFeature::ToggleWidget(UWorld * World)
```

AST · строки 42–58

```
44 Цикл — for (FConstPlayerControllerIterator Iterator=World->GetPlayerControllerIterator(); Iterator; ++Iterator)
46   Если (APlayerController* PlayerController = Iterator->Get())
48     Если (PlayerController->IsLocalController())
50       Если (USlateIMInGameWidgetCheatManager* WidgetCheatManager = PlayerController->CheatManager->FindCheatManagerExtension<USlateIMInGameWidgetCheatManager>())
52         Вызывает WidgetCheatManager->ToggleSlateIMInGameWidget(Path)
53         Завершает вызов без значения
```

<a id="sym-327870"></a>

## ASlateIMInGameWindow::Init

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWindow.cpp, строка 9 · function

```
void ASlateIMInGameWindow::Init(const FName & InWindowName,const FStringView & InWindowTitle)
```

AST · строки 9–13

```
11 Записывает в WindowName значение InWindowName
12 Записывает в WindowTitle значение InWindowTitle
```

<a id="sym-327871"></a>

## ASlateIMInGameWindow::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Private/SlateIMInGameWindow.cpp, строка 15 · function

```
void ASlateIMInGameWindow::DrawWidget(const float DeltaTime)
```

AST · строки 15–36

```
17 Объявляет — const bool bIsDrawingWindow = SlateIM::BeginWindowRoot( WindowName, { .WindowTitle = WindowTitle, .WindowSize = WindowSize } );
25 Если (bIsDrawingWindow)
27   Вызывает DrawContent(DeltaTime)
29 Вызывает SlateIM::EndRoot()
31 Если (!bIsDrawingWindow && !bDestroyRequested)
33   Записывает в bDestroyRequested значение true
34   Вызывает Server_Destroy()
```

<a id="sym-327872"></a>

## ASlateIMInGameNomadTab::Init

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 17 · prototype

```
UE_API void ASlateIMInGameNomadTab::Init(const FName & InTabName,const FStringView & InTabTitle,const FSlateIcon & InTabIcon)
```

[Разбор связанной реализации](symbols-0328.md#sym-327835)

<a id="sym-327873"></a>

## ASlateIMInGameNomadTab::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 18 · function

```
void ASlateIMInGameNomadTab::DrawContent(const float DeltaTime)
```

Границы Ctags · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-327874"></a>

## ASlateIMInGameNomadTab::OnWidgetStarted

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 19 · prototype

```
UE_API void ASlateIMInGameNomadTab::OnWidgetStarted()
```

[Разбор связанной реализации](symbols-0328.md#sym-327836)

<a id="sym-327875"></a>

## ASlateIMInGameNomadTab::OnWidgetStopped

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 20 · prototype

```
UE_API void ASlateIMInGameNomadTab::OnWidgetStopped()
```

[Разбор связанной реализации](symbols-0328.md#sym-327840)

<a id="sym-327876"></a>

## ASlateIMInGameNomadTab::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 23 · prototype

```
UE_API void ASlateIMInGameNomadTab::DrawWidget(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327841)

<a id="sym-327877"></a>

## ASlateIMInGameNomadTab::OnTabActivated

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 25 · prototype

```
void ASlateIMInGameNomadTab::OnTabActivated()
```

[Разбор связанной реализации](symbols-0328.md#sym-327842)

<a id="sym-327878"></a>

## ASlateIMInGameNomadTab::OnTabDeactivated

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameNomadTab.h, строка 26 · prototype

```
void ASlateIMInGameNomadTab::OnTabDeactivated()
```

[Разбор связанной реализации](symbols-0328.md#sym-327843)

<a id="sym-327879"></a>

## ASlateIMInGameWidgetBase::ASlateIMInGameWidgetBase

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 20 · prototype

```
UE_API ASlateIMInGameWidgetBase::ASlateIMInGameWidgetBase()
```

[Разбор связанной реализации](symbols-0328.md#sym-327844)

<a id="sym-327880"></a>

## ASlateIMInGameWidgetBase::BeginPlay

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 22 · prototype

```
UE_API void ASlateIMInGameWidgetBase::BeginPlay()
```

[Разбор связанной реализации](symbols-0328.md#sym-327845)

<a id="sym-327881"></a>

## ASlateIMInGameWidgetBase::EndPlay

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 23 · prototype

```
UE_API void ASlateIMInGameWidgetBase::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0328.md#sym-327846)

<a id="sym-327882"></a>

## ASlateIMInGameWidgetBase::OnRep_Owner

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 25 · prototype

```
UE_API void ASlateIMInGameWidgetBase::OnRep_Owner()
```

[Разбор связанной реализации](symbols-0328.md#sym-327847)

<a id="sym-327883"></a>

## ASlateIMInGameWidgetBase::PreReplication

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 26 · prototype

```
UE_API void ASlateIMInGameWidgetBase::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-0328.md#sym-327848)

<a id="sym-327884"></a>

## ASlateIMInGameWidgetBase::IsNetRelevantFor

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 27 · prototype

```
UE_API bool ASlateIMInGameWidgetBase::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327849)

<a id="sym-327885"></a>

## ASlateIMInGameWidgetBase::GetPlayerController

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 29 · prototype

```
UE_API APlayerController * ASlateIMInGameWidgetBase::GetPlayerController() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327850)

<a id="sym-327886"></a>

## ASlateIMInGameWidgetBase::IsLocallyControlled

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 30 · prototype

```
bool ASlateIMInGameWidgetBase::IsLocallyControlled() const
```

[Разбор связанной реализации](symbols-0328.md#sym-327851)

<a id="sym-327887"></a>

## ASlateIMInGameWidgetBase::GetInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 32 · prototype

```
UE_API ASlateIMInGameWidgetBase * ASlateIMInGameWidgetBase::GetInGameWidget(const APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

[Разбор связанной реализации](symbols-0328.md#sym-327852)

<a id="sym-327888"></a>

## ASlateIMInGameWidgetBase::EnableInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 33 · prototype

```
UE_API void ASlateIMInGameWidgetBase::EnableInGameWidget(APlayerController * Owner,const bool bEnable,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

[Разбор связанной реализации](symbols-0328.md#sym-327853)

<a id="sym-327889"></a>

## ASlateIMInGameWidgetBase::GenerateServerSnapshot

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 37 · function

```
void ASlateIMInGameWidgetBase::GenerateServerSnapshot()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-327890"></a>

## ASlateIMInGameWidgetBase::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 40 · function

```
void ASlateIMInGameWidgetBase::DrawWidget(const float DeltaTime)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-327891"></a>

## ASlateIMInGameWidgetBase::StartWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 42 · prototype

```
UE_API void ASlateIMInGameWidgetBase::StartWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327854)

<a id="sym-327892"></a>

## ASlateIMInGameWidgetBase::StopWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 43 · prototype

```
UE_API void ASlateIMInGameWidgetBase::StopWidget()
```

[Разбор связанной реализации](symbols-0328.md#sym-327855)

<a id="sym-327893"></a>

## ASlateIMInGameWidgetBase::TickWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 44 · prototype

```
void ASlateIMInGameWidgetBase::TickWidget(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327856)

<a id="sym-327894"></a>

## ASlateIMInGameWidgetBase::OnWidgetStarted

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 46 · function

```
void ASlateIMInGameWidgetBase::OnWidgetStarted()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-327895"></a>

## ASlateIMInGameWidgetBase::OnWidgetStopped

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 47 · function

```
void ASlateIMInGameWidgetBase::OnWidgetStopped()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-327896"></a>

## ASlateIMInGameWidgetBase::GetOrOpenInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 49 · prototype

```
ASlateIMInGameWidgetBase * ASlateIMInGameWidgetBase::GetOrOpenInGameWidget(APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

[Разбор связанной реализации](symbols-0328.md#sym-327857)

<a id="sym-327897"></a>

## ASlateIMInGameWidgetBase::DestroyInGameWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 50 · prototype

```
void ASlateIMInGameWidgetBase::DestroyInGameWidget(const APlayerController * Owner,const TSubclassOf<ASlateIMInGameWidgetBase> & InGameWidgetClass)
```

[Разбор связанной реализации](symbols-0328.md#sym-327858)

<a id="sym-327898"></a>

## ASlateIMInGameWidgetBase::Server_Destroy

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetBase.h, строка 55 · prototype

```
UE_API void ASlateIMInGameWidgetBase::Server_Destroy()
```

Явное объявление · строки 55–55

```
55 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется Server_Destroy_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0328.md#sym-327859)

<a id="sym-327899"></a>

## FSlateIMInGameWidgetModularFeature::FSlateIMInGameWidgetModularFeature

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetModularFeature.h, строка 22 · prototype

```
UE_API FSlateIMInGameWidgetModularFeature::FSlateIMInGameWidgetModularFeature(const FString & InPath,const TSubclassOf<ASlateIMInGameWidgetBase> & InWidgetClass)
```

[Разбор связанной реализации](symbols-0328.md#sym-327867)

<a id="sym-327900"></a>

## FSlateIMInGameWidgetModularFeature::FindWidgetClass

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetModularFeature.h, строка 24 · prototype

```
TSoftClassPtr<ASlateIMInGameWidgetBase> FSlateIMInGameWidgetModularFeature::FindWidgetClass(const FName Type,const FString & InPath)
```

[Разбор связанной реализации](symbols-0328.md#sym-327868)

<a id="sym-327901"></a>

## FSlateIMInGameWidgetModularFeature::ToggleWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWidgetModularFeature.h, строка 27 · prototype

```
void FSlateIMInGameWidgetModularFeature::ToggleWidget(UWorld * World)
```

[Разбор связанной реализации](symbols-0328.md#sym-327869)

<a id="sym-327902"></a>

## ASlateIMInGameWindow::Init

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWindow.h, строка 17 · prototype

```
UE_API void ASlateIMInGameWindow::Init(const FName & InWindowName,const FStringView & InWindowTitle)
```

[Разбор связанной реализации](symbols-0328.md#sym-327870)

<a id="sym-327903"></a>

## ASlateIMInGameWindow::DrawContent

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWindow.h, строка 19 · function

```
void ASlateIMInGameWindow::DrawContent(const float DeltaTime)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-327904"></a>

## ASlateIMInGameWindow::DrawWidget

Plugins/Experimental/SlateIM/Source/SlateIMInGame/Public/SlateIMInGameWindow.h, строка 22 · prototype

```
UE_API void ASlateIMInGameWindow::DrawWidget(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0328.md#sym-327871)

<a id="sym-327905"></a>

## FSlateIMInGameModule::StartupModule

Plugins/Experimental/SlateIM/Source/SlateIMInGame/SlateIMInGameModule.cpp, строка 5 · function

```
void FSlateIMInGameModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-327906"></a>

## FSlateIMInGameModule::ShutdownModule

Plugins/Experimental/SlateIM/Source/SlateIMInGame/SlateIMInGameModule.cpp, строка 9 · function

```
void FSlateIMInGameModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-327907"></a>

## FSlateIMInGameModule::StartupModule

Plugins/Experimental/SlateIM/Source/SlateIMInGame/SlateIMInGameModule.h, строка 10 · prototype

```
void FSlateIMInGameModule::StartupModule()
```

[Разбор связанной реализации](symbols-0328.md#sym-327905)

<a id="sym-327908"></a>

## FSlateIMInGameModule::ShutdownModule

Plugins/Experimental/SlateIM/Source/SlateIMInGame/SlateIMInGameModule.h, строка 11 · prototype

```
void FSlateIMInGameModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0328.md#sym-327906)

<a id="sym-327909"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateMVVMModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,SlateMVVM)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-327910"></a>

## UE::Slate::MVVM::Private::FBinding::FBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 17 · function

```
UE::Slate::MVVM::Private::FBinding::FBinding(UE::FieldNotification::FFieldId WhenChanged,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

AST · строки 17–22

```
19 Инициализирует — : CompleteDelegate(MoveTemp(Delegate)) , FieldId(WhenChanged)
21 Пустое тело функции.
```

<a id="sym-327911"></a>

## UE::Slate::MVVM::Private::FBinding::FBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 23 · function

```
UE::Slate::MVVM::Private::FBinding::FBinding(UE::FieldNotification::FFieldId WhenChanged,FSimpleDelegate Delegate)
```

AST · строки 23–28

```
25 Инициализирует — : SimpleDelegate(MoveTemp(Delegate)) , FieldId(WhenChanged)
27 Пустое тело функции.
```

<a id="sym-327912"></a>

## UE::Slate::MVVM::Private::FBinding::GetFieldId

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 30 · function

```
UE::FieldNotification::FFieldId UE::Slate::MVVM::Private::FBinding::GetFieldId() const
```

AST · строки 30–33

```
32 Возвращает FieldId
```

<a id="sym-327913"></a>

## UE::Slate::MVVM::Private::FBinding::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 35 · function

```
void UE::Slate::MVVM::Private::FBinding::Execute(UObject * Object)
```

AST · строки 35–39

```
37 Вызывает SimpleDelegate.ExecuteIfBound()
38 Вызывает CompleteDelegate.ExecuteIfBound(Object, FieldId)
```

<a id="sym-327914"></a>

## UE::Slate::MVVM::Private::FSource::FSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 59 · function

```
UE::Slate::MVVM::Private::FSource::FSource(TScriptInterface<INotifyFieldValueChanged> InSource)
```

AST · строки 59–61

```
60 Инициализирует — : Source(InSource.GetObject())
61 Пустое тело функции.
```

<a id="sym-327915"></a>

## UE::Slate::MVVM::Private::FSource::GetSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 62 · function

```
TScriptInterface<INotifyFieldValueChanged> UE::Slate::MVVM::Private::FSource::GetSource() const
```

AST · строки 62–66

```
64 Объявляет — UObject* FoundObject = Source.Get();
65 Возвращает FoundObject ? TScriptInterface<INotifyFieldValueChanged>(FoundObject) : TScriptInterface<INotifyFieldValueChanged>()
```

<a id="sym-327916"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::~FViewModelBindingsImpl

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 85 · prototype

```
UE::Slate::MVVM::Private::FViewModelBindingsImpl::~FViewModelBindingsImpl()
```

[Разбор связанной реализации](symbols-0328.md#sym-327934)

<a id="sym-327917"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 87 · prototype

```
FSource * UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindSource(FSourceInstanceId ToEvaluate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327935)

<a id="sym-327918"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 88 · prototype

```
FDependency * UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindDependency(FSourceInstanceId ToEvaluate)
```

Реализация для этой записи пока не установлена.

<a id="sym-327919"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Test_ValidFieldId

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 89 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Test_ValidFieldId(TScriptInterface<INotifyFieldValueChanged> Source,UE::FieldNotification::FFieldId WhenField) const
```

[Разбор связанной реализации](symbols-0328.md#sym-327936)

<a id="sym-327920"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 91 · prototype

```
FViewModelBindings::FBuilder UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddSource(TScriptInterface<INotifyFieldValueChanged> Value)
```

[Разбор связанной реализации](symbols-0328.md#sym-327937)

<a id="sym-327921"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 92 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveSource(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327938)

<a id="sym-327922"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::SetSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 93 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::SetSource(FSourceInstanceId Source,TScriptInterface<INotifyFieldValueChanged> Value)
```

[Разбор связанной реализации](symbols-0328.md#sym-327939)

<a id="sym-327923"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 94 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327941)

<a id="sym-327924"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 95 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenFieldId,FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327942)

<a id="sym-327925"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveAllBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 96 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveAllBindings(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327943)

<a id="sym-327926"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 97 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327944)

<a id="sym-327927"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 98 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenField,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327945)

<a id="sym-327928"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::SortDependencies

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 99 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::SortDependencies()
```

[Разбор связанной реализации](symbols-0328.md#sym-327946)

<a id="sym-327929"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 100 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute()
```

[Разбор связанной реализации](symbols-0328.md#sym-327947)

<a id="sym-327930"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 101 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327948)

<a id="sym-327931"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Evaluate

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 102 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Evaluate(FSourceInstanceId Source)
```

Реализация для этой записи пока не установлена.

<a id="sym-327932"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::UnbindBindingsImpl

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 105 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::UnbindBindingsImpl(FSource * Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327940)

<a id="sym-327933"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::HandleFieldChanged

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 106 · prototype

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::HandleFieldChanged(UObject * Source,UE::FieldNotification::FFieldId FieldId)
```

[Разбор связанной реализации](symbols-0328.md#sym-327949)

<a id="sym-327934"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::~FViewModelBindingsImpl

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 114 · function

```
UE::Slate::MVVM::Private::FViewModelBindingsImpl::~FViewModelBindingsImpl()
```

AST · строки 114–121

```
117 Перебор — for (auto& SourcePair : Sources)
119   Вызывает UnbindBindingsImpl(SourcePair.Value.Get())
```

<a id="sym-327935"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 123 · function

```
FSource * UE::Slate::MVVM::Private::FViewModelBindingsImpl::FindSource(FSourceInstanceId SourceId)
```

AST · строки 123–127

```
125 Объявляет — TUniquePtr<FSource>* Source = Sources.Find(SourceId);
126 Возвращает Source ? Source->Get() : nullptr
```

<a id="sym-327936"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Test_ValidFieldId

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 129 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Test_ValidFieldId(TScriptInterface<INotifyFieldValueChanged> Interface,UE::FieldNotification::FFieldId WhenField) const
```

AST · строки 129–138

```
131 Ветка препроцессора — #if DO_CHECK
132   Если (ensure(Interface.GetInterface() && Interface.GetObject()))
134     Объявляет — UE::FieldNotification::FFieldId FoundFieldId = Interface->GetFieldNotificationDescriptor().GetField(Interface.GetObject()->GetClass(), WhenField.GetName());
135     Вызывает checkf(FoundFieldId.IsValid() && FoundFieldId == WhenField, TEXT("The FieldId is not part of that class."))
```

<a id="sym-327937"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 140 · function

```
FViewModelBindings::FBuilder UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddSource(TScriptInterface<INotifyFieldValueChanged> Value)
```

AST · строки 140–157

```
142 Если (Value.GetObject() && Value.GetInterface())
144   Объявляет — FSourceInstanceId SourceId = FSourceInstanceId::Create(Value.GetObject());
145   Если (FSource* FoundSource = FindSource(SourceId))
147     Возвращает FViewModelBindings::FBuilder(*this, SourceId)
149   Иначе
151     Записывает в bDirty_Dependency значение true
152     Вызывает Sources.Emplace(SourceId, MakeUnique<FSource>(Value))
153     Возвращает FViewModelBindings::FBuilder(*this, SourceId)
156 Возвращает FViewModelBindings::FBuilder(*this, FSourceInstanceId())
```

<a id="sym-327938"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 159 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveSource(FSourceInstanceId SourceId)
```

AST · строки 159–183

```
161 Объявляет — TUniquePtr<FSource> Source;
162 Вызывает Sources.RemoveAndCopyValue(SourceId, Source)
163 Если (ensure(Source))
165   Вызывает UnbindBindingsImpl(Source.Get())
168 Цикл — for (int32 Index = Dependencies.Num() - 1; Index >= 0; --Index)
170   Объявляет — const FDependency* Dependency = Dependencies[Index].Get();
171   Если (Dependency->ParentId == SourceId)
173     Вызывает Dependencies.RemoveAtSwap(Index)
174     Вызывает RemoveSource(Dependency->ChildId)
175     Записывает в Index значение Dependencies.Num() - 1
177   Иначе
177     Если (Dependency->ChildId == SourceId)
179       Вызывает Dependencies.RemoveAtSwap(Index)
180       Записывает в bDirty_Dependency значение true
```

<a id="sym-327939"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::SetSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 185 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::SetSource(FSourceInstanceId SourceId,TScriptInterface<INotifyFieldValueChanged> NewValue)
```

AST · строки 185–231

```
187 Если (FSource* FoundSource = FindSource(SourceId))
189   Объявляет — TScriptInterface<INotifyFieldValueChanged> PreviousValue = FoundSource->GetSource();
190   Если (PreviousValue == NewValue)
192     Завершает вызов без значения
196   Вызывает UnbindBindingsImpl(FoundSource)
199   Записывает в FoundSource->Source значение NewValue.GetObject()
202   Если (NewValue.GetObject() && NewValue.GetInterface())
204     Перебор — for (TUniquePtr<FBinding>& Binding : FoundSource->Bindings)
206       Если (!FoundSource->Delegates.Contains(Binding->GetFieldId()))
208         Объявляет — FDelegateHandle Handle = NewValue->AddFieldValueChangedDelegate(Binding->GetFieldId(), INotifyFieldValueChanged::FFieldValueChangedDelegate::CreateRaw(this, &FViewModelBindingsImpl::HandleFieldChanged));
209         Вызывает FoundSource->Delegates.Emplace(Binding->GetFieldId(), Handle)
215   Вызывает SortDependencies()
216   Перебор — for (TUniquePtr<FDependency>& Dependency : Dependencies)
218     Если (Dependency->ParentId == SourceId && !Dependency->ParentFieldId.IsValid())
220       Объявляет — UObject* NewDependencyValue = Dependency->SourceDelegate.IsBound() ? Dependency->SourceDelegate.Execute() : nullptr;
221       Вызывает SetSource(Dependency->ChildId, NewDependencyValue)
226   Если (NewValue.GetObject() && NewValue.GetInterface())
228     Вызывает Execute(SourceId)
```

<a id="sym-327940"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::UnbindBindingsImpl

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 233 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::UnbindBindingsImpl(FSource * Source)
```

AST · строки 233–244

```
235 Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = Source->GetSource();
236 Если (Interface.GetObject() && Interface.GetInterface())
238   Перебор — for (auto& DelegatePair : Source->Delegates)
240     Вызывает Interface->RemoveFieldValueChangedDelegate(DelegatePair.Key, DelegatePair.Value)
243 Вызывает Source->Delegates.Reset()
```

<a id="sym-327941"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 246 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding(FSourceInstanceId SourceId,UE::FieldNotification::FFieldId WhenFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

AST · строки 246–264

```
248 Объявляет — FSource* Source = FindSource(SourceId);
249 Если (ensure(Source))
251   Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = Source->GetSource();
252   Вызывает Test_ValidFieldId(Interface, WhenFieldId)
254   Если (ensure(Interface.GetInterface() && Interface.GetObject()))
256     Вызывает Source->Bindings.Add(MakeUnique<FBinding>(WhenFieldId, MoveTemp(Delegate)))
257     Если (!Source->Delegates.Contains(WhenFieldId))
259       Объявляет — FDelegateHandle Handle = Interface->AddFieldValueChangedDelegate(WhenFieldId, INotifyFieldValueChanged::FFieldValueChangedDelegate::CreateRaw(this, &FViewModelBindingsImpl::HandleFieldChanged));
260       Вызывает Source->Delegates.Emplace(WhenFieldId, Handle)
```

<a id="sym-327942"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 266 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddBinding(FSourceInstanceId SourceId,UE::FieldNotification::FFieldId WhenFieldId,FSimpleDelegate Delegate)
```

AST · строки 266–284

```
268 Объявляет — FSource* Source = FindSource(SourceId);
269 Если (ensure(Source))
271   Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = Source->GetSource();
272   Вызывает Test_ValidFieldId(Interface, WhenFieldId)
274   Если (ensure(Interface.GetInterface() && Interface.GetObject()))
276     Вызывает Source->Bindings.Add(MakeUnique<FBinding>(WhenFieldId, MoveTemp(Delegate)))
277     Если (!Source->Delegates.Contains(WhenFieldId))
279       Объявляет — FDelegateHandle Handle = Interface->AddFieldValueChangedDelegate(WhenFieldId, INotifyFieldValueChanged::FFieldValueChangedDelegate::CreateRaw(this, &FViewModelBindingsImpl::HandleFieldChanged));
280       Вызывает Source->Delegates.Emplace(WhenFieldId, Handle)
```

<a id="sym-327943"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveAllBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 286 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::RemoveAllBindings(FSourceInstanceId SourceId)
```

AST · строки 286–294

```
288 Если (FSource* FoundSource = FindSource(SourceId))
290   Вызывает UnbindBindingsImpl(FoundSource)
291   Вызывает FoundSource->Bindings.Empty()
292   Вызывает FoundSource->Delegates.Empty()
```

<a id="sym-327944"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 296 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

Выполняет присваивание bDirty_Dependency из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в bDirty_Dependency значение true
```

<a id="sym-327945"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 301 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenField,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

Выполняет присваивание bDirty_Dependency из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в bDirty_Dependency значение true
```

<a id="sym-327946"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::SortDependencies

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 306 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::SortDependencies()
```

AST · строки 306–313

```
308 Если (bDirty_Dependency)
311   Записывает в bDirty_Dependency значение false
```

<a id="sym-327947"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 315 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute()
```

AST · строки 315–321

```
317 Перебор — for (auto& SourcePair : Sources)
319   Вызывает Execute(SourcePair.Key)
```

<a id="sym-327948"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 323 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::Execute(FSourceInstanceId SourceId)
```

AST · строки 323–343

```
325 Если (ensure(SourceId.IsValid()))
327   Вызывает SortDependencies()
329   Объявляет — FSource* Source = FindSource(SourceId);
330   Если (ensure(Source))
333     Объявляет — TScriptInterface<INotifyFieldValueChanged> Interface = Source->GetSource();
334     Если (ensure(Interface.GetInterface() && Interface.GetObject()))
336       Перебор — for (TUniquePtr<FBinding>& Binding : Source->Bindings)
338         Вызывает Binding->Execute(Interface.GetObject())
```

<a id="sym-327949"></a>

## UE::Slate::MVVM::Private::FViewModelBindingsImpl::HandleFieldChanged

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 345 · function

```
void UE::Slate::MVVM::Private::FViewModelBindingsImpl::HandleFieldChanged(UObject * InSourceObject,UE::FieldNotification::FFieldId InFieldId)
```

AST · строки 345–371

```
347 Объявляет — FSourceInstanceId SourceId = FSourceInstanceId::Create(InSourceObject);
348 Если (FSource* Source = FindSource(SourceId))
351   Вызывает SortDependencies()
352   Перебор — for (TUniquePtr<FDependency>& Dependency : Dependencies)
354     Если (Dependency->ParentId == SourceId && InFieldId == Dependency->ParentFieldId)
356       Объявляет — UObject* NewValue = Dependency->SourceDelegate.IsBound() ? Dependency->SourceDelegate.Execute() : nullptr;
357       Вызывает SetSource(Dependency->ChildId, NewValue)
362   Вызывает check(Source->Delegates.Contains(InFieldId))
363   Перебор — for (TUniquePtr<FBinding>& Binding : Source->Bindings)
365     Если (Binding->GetFieldId() == InFieldId)
367       Вызывает Binding->Execute(InSourceObject)
```

<a id="sym-327950"></a>

## UE::Slate::MVVM::FSourceInstanceId::Create

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 379 · function

```
FSourceInstanceId UE::Slate::MVVM::FSourceInstanceId::Create(const UObject * Object)
```

AST · строки 379–384

```
381 Объявляет — FSourceInstanceId Result;
382 Записывает в Result.ObjectKey значение FObjectKey(Object)
383 Возвращает Result
```

<a id="sym-327951"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 389 · function

```
UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder(Private::FViewModelBindingsImpl & InInstance,FSourceInstanceId InId)
```

Границы Ctags · строки 389–392

```
392 Пустое тело функции.
```

<a id="sym-327952"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 394 · function

```
FViewModelBindings::FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding(UE::FieldNotification::FFieldId WhenField,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

Границы Ctags · строки 394–398

```
396 Вызывает Instance.AddBinding(GetId(), WhenField, MoveTemp(Delegate))
397 Возвращает *this
```

<a id="sym-327953"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 400 · function

```
FViewModelBindings::FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding(UE::FieldNotification::FFieldId WhenField,FSimpleDelegate Delegate)
```

Границы Ctags · строки 400–404

```
402 Вызывает Instance.AddBinding(GetId(), WhenField, MoveTemp(Delegate))
403 Возвращает *this
```

<a id="sym-327954"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 406 · function

```
FViewModelBindings::FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency(FSourceInstanceId WhenChanged,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

Границы Ctags · строки 406–410

```
408 Вызывает Instance.AddDependency(GetId(), WhenChanged, MoveTemp(EvaluateDelegate))
409 Возвращает *this
```

<a id="sym-327955"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 412 · function

```
FViewModelBindings::FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency(FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenField,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

Границы Ctags · строки 412–416

```
414 Вызывает Instance.AddDependency(GetId(), WhenChanged, WhenField, MoveTemp(EvaluateDelegate))
415 Возвращает *this
```

<a id="sym-327956"></a>

## UE::Slate::MVVM::FViewModelBindings::FViewModelBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 421 · function

```
UE::Slate::MVVM::FViewModelBindings::FViewModelBindings()
```

AST · строки 421–424

```
423 Записывает в Impl значение MakePimpl<Private::FViewModelBindingsImpl>()
```

<a id="sym-327957"></a>

## UE::Slate::MVVM::FViewModelBindings::AddSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 426 · function

```
FViewModelBindings::FBuilder UE::Slate::MVVM::FViewModelBindings::AddSource(TScriptInterface<INotifyFieldValueChanged> Value)
```

Возвращает результат Impl->AddSource с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает Impl->AddSource(Value)
```

<a id="sym-327958"></a>

## UE::Slate::MVVM::FViewModelBindings::RemoveSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 431 · function

```
void UE::Slate::MVVM::FViewModelBindings::RemoveSource(FSourceInstanceId SourceId)
```

AST · строки 431–432

```
432 Пустое тело функции.
```

<a id="sym-327959"></a>

## UE::Slate::MVVM::FViewModelBindings::SetSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 434 · function

```
void UE::Slate::MVVM::FViewModelBindings::SetSource(FSourceInstanceId,TScriptInterface<INotifyFieldValueChanged> Value)
```

AST · строки 434–435

```
435 Пустое тело функции.
```

<a id="sym-327960"></a>

## UE::Slate::MVVM::FViewModelBindings::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 437 · function

```
void UE::Slate::MVVM::FViewModelBindings::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenField,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

AST · строки 437–440

```
439 Возвращает Impl->AddBinding(Source, WhenField, MoveTemp(Delegate))
```

<a id="sym-327961"></a>

## UE::Slate::MVVM::FViewModelBindings::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 442 · function

```
void UE::Slate::MVVM::FViewModelBindings::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenField,FSimpleDelegate Delegate)
```

AST · строки 442–445

```
444 Возвращает Impl->AddBinding(Source, WhenField, MoveTemp(Delegate))
```

<a id="sym-327962"></a>

## UE::Slate::MVVM::FViewModelBindings::RemoveAllBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 447 · function

```
void UE::Slate::MVVM::FViewModelBindings::RemoveAllBindings(FSourceInstanceId Source)
```

Передаёт управление Impl->RemoveAllBindings с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает Impl->RemoveAllBindings(Source)
```

<a id="sym-327963"></a>

## UE::Slate::MVVM::FViewModelBindings::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 452 · function

```
void UE::Slate::MVVM::FViewModelBindings::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

AST · строки 452–455

```
454 Вызывает Impl->AddDependency(ToEvaluate, WhenChanged, MoveTemp(EvaluateDelegate))
```

<a id="sym-327964"></a>

## UE::Slate::MVVM::FViewModelBindings::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 457 · function

```
void UE::Slate::MVVM::FViewModelBindings::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenField,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

AST · строки 457–460

```
459 Вызывает Impl->AddDependency(ToEvaluate, WhenChanged, WhenField, MoveTemp(EvaluateDelegate))
```

<a id="sym-327965"></a>

## UE::Slate::MVVM::FViewModelBindings::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 462 · function

```
void UE::Slate::MVVM::FViewModelBindings::Execute()
```

Передаёт управление Impl->Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает Impl->Execute()
```

<a id="sym-327966"></a>

## UE::Slate::MVVM::FViewModelBindings::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Private/SlateViewModelBindings.cpp, строка 467 · function

```
void UE::Slate::MVVM::FViewModelBindings::Execute(FSourceInstanceId Source)
```

Передаёт управление Impl->Execute с аргументами Source. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает Impl->Execute(Source)
```

<a id="sym-327967"></a>

## UE::Slate::MVVM::FSourceInstanceId::FSourceInstanceId

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 21 · prototype

```
UE::Slate::MVVM::FSourceInstanceId::FSourceInstanceId()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-327968"></a>

## UE::Slate::MVVM::FSourceInstanceId::IsValid

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 23 · function

```
bool UE::Slate::MVVM::FSourceInstanceId::IsValid() const
```

AST · строки 23–26

```
25 Возвращает ObjectKey != FObjectKey()
```

<a id="sym-327969"></a>

## UE::Slate::MVVM::FSourceInstanceId::operator bool

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 28 · function

```
UE::Slate::MVVM::FSourceInstanceId::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 28–31

```
30 Возвращает IsValid()
```

<a id="sym-327970"></a>

## UE::Slate::MVVM::FSourceInstanceId::operator ==

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 33 · function

```
bool UE::Slate::MVVM::FSourceInstanceId::operator ==(const FSourceInstanceId & Other) const
```

Результат определяет оператор == для левого операнда ObjectKey и правого операнда Other.ObjectKey.

AST · строки 33–36

```
35 Возвращает ObjectKey == Other.ObjectKey
```

<a id="sym-327971"></a>

## UE::Slate::MVVM::GetTypeHash

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 38 · function

```
uint32 UE::Slate::MVVM::GetTypeHash(const FSourceInstanceId & Key)
```

Возвращает результат GetTypeHash с аргументами Key.ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetTypeHash(Key.ObjectKey)
```

<a id="sym-327972"></a>

## UE::Slate::MVVM::FSourceInstanceId::Create

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 44 · prototype

```
FSourceInstanceId UE::Slate::MVVM::FSourceInstanceId::Create(const UObject * Object)
```

[Разбор связанной реализации](symbols-0328.md#sym-327950)

<a id="sym-327973"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 56 · prototype

```
UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder(Private::FViewModelBindingsImpl & Instance,FSourceInstanceId Id)
```

[Разбор связанной реализации](symbols-0328.md#sym-327951)

<a id="sym-327974"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 57 · prototype

```
UE::Slate::MVVM::FViewModelBindings::FBuilder::FBuilder(const FBuilder &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-327975"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::operator =

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 58 · prototype

```
FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::operator =(const FBuilder &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-327976"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 60 · prototype

```
FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding(UE::FieldNotification::FFieldId WhenFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327952)

<a id="sym-327977"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 61 · prototype

```
FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddBinding(UE::FieldNotification::FFieldId WhenFieldId,FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327953)

<a id="sym-327978"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 62 · prototype

```
FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency(FSourceInstanceId WhenChanged,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327954)

<a id="sym-327979"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 63 · prototype

```
FBuilder & UE::Slate::MVVM::FViewModelBindings::FBuilder::AddDependency(FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenFieldId,FViewModelBindings::FEvaluateSourceDelegate EvaluateDelegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327955)

<a id="sym-327980"></a>

## UE::Slate::MVVM::FViewModelBindings::FBuilder::GetId

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 65 · function

```
FSourceInstanceId UE::Slate::MVVM::FViewModelBindings::FBuilder::GetId() const
```

AST · строки 65–68

```
67 Возвращает Id
```

<a id="sym-327981"></a>

## UE::Slate::MVVM::FViewModelBindings::FViewModelBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 76 · prototype

```
UE::Slate::MVVM::FViewModelBindings::FViewModelBindings()
```

[Разбор связанной реализации](symbols-0328.md#sym-327956)

<a id="sym-327982"></a>

## UE::Slate::MVVM::FViewModelBindings::FViewModelBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 77 · prototype

```
UE::Slate::MVVM::FViewModelBindings::FViewModelBindings(const FViewModelBindings &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-327983"></a>

## UE::Slate::MVVM::FViewModelBindings::operator =

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 78 · prototype

```
FViewModelBindings & UE::Slate::MVVM::FViewModelBindings::operator =(const FViewModelBindings &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-327984"></a>

## UE::Slate::MVVM::FViewModelBindings::AddSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 81 · prototype

```
FBuilder UE::Slate::MVVM::FViewModelBindings::AddSource(TScriptInterface<INotifyFieldValueChanged> Value)
```

[Разбор связанной реализации](symbols-0328.md#sym-327957)

Комментарий исходника

```
Add a source that can provide notification when a value changes.
```

<a id="sym-327985"></a>

## UE::Slate::MVVM::FViewModelBindings::RemoveSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 87 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::RemoveSource(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327958)

Комментарий исходника

```
Add a source that can provide notification when a value changes.
It will evaluate the dependencies.
```

<a id="sym-327986"></a>

## UE::Slate::MVVM::FViewModelBindings::SetSource

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 93 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::SetSource(FSourceInstanceId Source,TScriptInterface<INotifyFieldValueChanged> Value)
```

[Разбор связанной реализации](symbols-0328.md#sym-327959)

Комментарий исходника

```
Set the new source value of a created source.
It will evaluate the dependencies and execute the bindings of that source.
```

<a id="sym-327987"></a>

## UE::Slate::MVVM::FViewModelBindings::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 96 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenFieldId,INotifyFieldValueChanged::FFieldValueChangedDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327960)

Комментарий исходника

```
Add a delegate to execute when a field changed.
```

<a id="sym-327988"></a>

## UE::Slate::MVVM::FViewModelBindings::AddBinding

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 99 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::AddBinding(FSourceInstanceId Source,UE::FieldNotification::FFieldId WhenFieldId,FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0328.md#sym-327961)

Комментарий исходника

```
Add a delegate to execute when a field changed.
```

<a id="sym-327989"></a>

## UE::Slate::MVVM::FViewModelBindings::RemoveAllBindings

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 105 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::RemoveAllBindings(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327962)

Комментарий исходника

```
Remove all added delegates from that source.
```

<a id="sym-327990"></a>

## UE::Slate::MVVM::FViewModelBindings::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 112 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,FEvaluateSourceDelegate EvaluateDelegate)
```

Комментарий исходника

```
The source ToEvaluate depends on the source WhenChanged.
When the WhenChanged value changes via SetSource, execute all ToEvaluate bindings.
It may cascade to evaluate dependency of dependency.
```

<a id="sym-327991"></a>

## UE::Slate::MVVM::FViewModelBindings::AddDependency

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 120 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::AddDependency(FSourceInstanceId ToEvaluate,FSourceInstanceId WhenChanged,UE::FieldNotification::FFieldId WhenFieldId,FEvaluateSourceDelegate EvaluateDelegate)
```

Комментарий исходника

```
The source ToEvaluate depends on the source WhenChanged.
When the WhenChanged value changes via SetSource, execute all ToEvaluate bindings.
Also, when the WhenField triggers, execute all ToEvalute bindings.
It may cascade to evaluate dependency of dependency.
```

<a id="sym-327992"></a>

## UE::Slate::MVVM::FViewModelBindings::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 126 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::Execute()
```

[Разбор связанной реализации](symbols-0328.md#sym-327965)

Комментарий исходника

```
Execute the bindings of all the sources.
The Dependency will be executed only if the FieldId changes (executing a binding, trigger a modification that execute another binding).
```

<a id="sym-327993"></a>

## UE::Slate::MVVM::FViewModelBindings::Execute

Plugins/Experimental/SlateModelViewViewModel/Source/SlateMVVM/Public/SlateViewModelBindings.h, строка 132 · prototype

```
void UE::Slate::MVVM::FViewModelBindings::Execute(FSourceInstanceId Source)
```

[Разбор связанной реализации](symbols-0328.md#sym-327966)

Комментарий исходника

```
Execute the bindings for that source.
The Dependency will be executed only if the FieldId changes (executing a binding, trigger a modification that execute another binding).
```

<a id="sym-327994"></a>

## FSlateScreenReader::FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.cpp, строка 10 · function

```
FSlateScreenReader::FSlateScreenReader(const TSharedRef<GenericApplication> & InPlatformApplication)
```

AST · строки 10–17

```
11 Инициализирует — : FScreenReaderBase(InPlatformApplication)
16 Вызывает InPlatformApplication->GetAccessibleMessageHandler()->GetAccessibleUserRegistry().UnregisterAllUsers()
```

<a id="sym-327995"></a>

## FSlateScreenReader::~FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.cpp, строка 19 · function

```
FSlateScreenReader::~FSlateScreenReader()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-327996"></a>

## FSlateScreenReader::OnAccessibleEventRaised

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.cpp, строка 24 · function

```
void FSlateScreenReader::OnAccessibleEventRaised(const FAccessibleEventArgs & Args)
```

AST · строки 24–47

```
27 Вызывает check(IsInGameThread())
28 Если (IsActive())
30   Выбор ветви — switch (Args.Event)
32     Ветка EAccessibleEvent::FocusChange
35       Если (Args.NewValue.GetValue<bool>())
37         Объявляет — TSharedPtr<FScreenReaderUser> User = GetUser(Args.UserIndex);
38         Если (User)
40           Вызывает User->RequestSpeakWidget(Args.Widget)
43       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-327997"></a>

## FSlateScreenReader::OnActivate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.cpp, строка 49 · function

```
void FSlateScreenReader::OnActivate()
```

Передаёт управление UE_LOGF с аргументами LogSlateScreenReader, Verbose, "On activation of Slate screen reader.". Сам вызов записан как отдельная инструкция.

AST · строки 49–53

```
51 Вызывает UE_LOGF(LogSlateScreenReader, Verbose, "On activation of Slate screen reader.")
```

<a id="sym-327998"></a>

## FSlateScreenReader::OnDeactivate

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.cpp, строка 55 · function

```
void FSlateScreenReader::OnDeactivate()
```

Передаёт управление UE_LOGF с аргументами LogSlateScreenReader, Verbose, "Deactivation of Slate screen reader.". Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
57 Вызывает UE_LOGF(LogSlateScreenReader, Verbose, "Deactivation of Slate screen reader.")
```

<a id="sym-327999"></a>

## FSlateScreenReader::FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 19 · prototype

```
FSlateScreenReader::FSlateScreenReader()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-328000"></a>

## FSlateScreenReader::FSlateScreenReader

Plugins/Experimental/SlateScreenReader/Source/SlateScreenReader/Private/SlateScreenReader.h, строка 20 · prototype

```
FSlateScreenReader::FSlateScreenReader(const FSlateScreenReader & Other)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

