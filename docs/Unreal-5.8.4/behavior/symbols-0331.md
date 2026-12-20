# Записи 330001–331000

[По модулям](README.md) · [Предыдущий том](symbols-0330.md) · [Следующий том](symbols-0332.md)

<a id="sym-330001"></a>

## FFakeTerminalSession::IsRunning

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 59 · function

```
bool FFakeTerminalSession::IsRunning() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-330002"></a>

## MakeMouseEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 66 · function

```
FPointerEvent MakeMouseEvent(const FVector2D & ScreenPosition,FKey Button=EKeys::LeftMouseButton,bool bShift=false)
```

AST · строки 66–77

```
68 Объявляет — FModifierKeysState Modifiers(bShift, bShift, false, false, false, false, false, false, false);
69 Возвращает FPointerEvent( 0, ScreenPosition, ScreenPosition, EmptyPressedButtons, Button, 0.0f, Modifiers)
```

<a id="sym-330003"></a>

## MakeWheelEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 80 · function

```
FPointerEvent MakeWheelEvent(float WheelDelta,bool bCtrl=false)
```

AST · строки 80–91

```
82 Объявляет — FModifierKeysState Modifiers(false, false, bCtrl, bCtrl, false, false, false, false, false);
83 Возвращает FPointerEvent( 0, FVector2D::ZeroVector, FVector2D::ZeroVector, EmptyPressedButtons, EKeys::Invalid, WheelDelta, Modifiers)
```

<a id="sym-330004"></a>

## InitializeMinimalTerminal

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 101 · function

```
void InitializeMinimalTerminal(int32 Columns=80,int32 Rows=24,int32 ScrollbackLimit=100)
```

AST · строки 101–110

```
103 Записывает в Terminal->ViewportColumns значение Columns
104 Записывает в Terminal->ViewportRows значение Rows
105 Вызывает Terminal->Buffer.Initialize(Columns, Rows, ScrollbackLimit)
106 Вызывает Terminal->Parser.SetBuffer(&Terminal->Buffer)
107 Записывает в Terminal->bInitialized значение true
108 Записывает в Terminal->CellWidth значение 8.0f
109 Записывает в Terminal->CellHeight значение 16.0f
```

<a id="sym-330005"></a>

## WriteText

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 113 · function

```
void WriteText(const FString & Text)
```

Передаёт управление ParseTerminalString с аргументами Terminal->Parser, Text. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает ParseTerminalString(Terminal->Parser, Text)
```

<a id="sym-330006"></a>

## GenerateScrollback

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 119 · function

```
void GenerateScrollback(int32 LineCount=50)
```

AST · строки 119–125

```
121 Цикл — for (int32 Index = 0; Index < LineCount; ++Index)
123   Вызывает WriteText(FString::Printf(TEXT("Line %d\r\n"), Index))
```

<a id="sym-330007"></a>

## MakeGeometry

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 128 · function

```
FGeometry MakeGeometry() const
```

AST · строки 128–133

```
130 Объявляет — const float Width = Terminal->ViewportColumns * Terminal->CellWidth;
131 Объявляет — const float Height = Terminal->ViewportRows * Terminal->CellHeight;
132 Возвращает FGeometry::MakeRoot(FVector2D(Width, Height), FSlateLayoutTransform(FVector2D::ZeroVector))
```

<a id="sym-330008"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 135 · function

```
END_DEFINE_SPEC(FSTerminalSpec)
```

Границы Ctags · строки 135–1170

```
139 Вызывает BeforeEach([this]() { Terminal = SNew(STerminal); InitializeMinimalTerminal(); })
145 Вызывает AfterEach([this]() { Terminal.Reset(); })
154 Вызывает Describe("Buffer Coordinate Mapping", [this]() { It("should map viewport rows correctly with scrollback", [this]() { GenerateScrollback(); TestTrue(TEXT("has scrollback"), Terminal->Buffer.GetScrollbackLength() > 0); const int32 TopRow = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 BottomRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, 0); TestEqual(TEXT("viewport spans ViewportRows"), BottomRow - TopRow, Terminal->ViewportRows - 1); }); It("should shift rows with scroll offset", [this]() { GenerateScrollback(); const int32 RowAtOffset0 = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 RowAtOffset5 = Terminal->Buffer.GetAbsoluteRow(0, 5); TestEqual(TEXT("offset shifts by 5"), RowAtOffset0 - RowAtOffset5, 5); }); It("should compute correct scrollback length", [this]() { TestEqual(TEXT("no scrollback initially"), Terminal->Buffer.GetScrollbackLength(), 0); GenerateScrollback(); const int32 ExpectedScrollback = Terminal->Buffer.GetTotalRows() - Terminal->ViewportRows; TestEqual(TEXT("scrollback = total - viewport"), Terminal->Buffer.GetScrollbackLength(), ExpectedScrollback); }); })
184 Вызывает Describe("PixelToCell", [this]() { It("should map top-left pixel to cell (0, topRow)", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f)); TestEqual(TEXT("column"), Cell.X, 0); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset)); }); It("should map bottom-right pixel to last cell", [this]() { const FGeometry Geometry = MakeGeometry(); const float MaxX = (Terminal->ViewportColumns - 1) * Terminal->CellWidth + 1.0f; const float MaxY = (Terminal->ViewportRows - 1) * Terminal->CellHeight + 1.0f; const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MaxX, MaxY)); TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset)); }); It("should clamp negative coordinates to (0, topRow)", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(-100.0f, -100.0f)); TestEqual(TEXT("column"), Cell.X, 0); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset)); }); It("should clamp overflow coordinates to last cell", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(9999.0f, 9999.0f)); TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset)); }); It("should map mid-cell pixel to correct column", [this]() { const FGeometry Geometry = MakeGeometry(); const float MidX = 3.0f * Terminal->CellWidth + Terminal->CellWidth * 0.5f; const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MidX, 0.0f)); TestEqual(TEXT("column"), Cell.X, 3); }); It("should account for scroll offset", [this]() { GenerateScrollback(); Terminal->ScrollOffset = 5; const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f)); TestEqual(TEXT("scrolled row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, 5)); }); })
242 Вызывает Describe("IsCellSelected", [this]() { It("should return false when no selection exists", [this]() { TestFalse(TEXT("no selection"), Terminal->IsCellSelected(0, 0)); }); It("should detect single-row selection", [this]() { Terminal->SelectionAnchor = FIntPoint(2, 0); Terminal->SelectionActive = FIntPoint(5, 0); Terminal->bHasSelection = true; TestFalse(TEXT("before start"), Terminal->IsCellSelected(0, 1)); TestTrue(TEXT("at start"), Terminal->IsCellSelected(0, 2)); TestTrue(TEXT("middle"), Terminal->IsCellSelected(0, 3)); TestTrue(TEXT("at end"), Terminal->IsCellSelected(0, 5)); TestFalse(TEXT("after end"), Terminal->IsCellSelected(0, 6)); }); It("should detect multi-row selection", [this]() { Terminal->SelectionAnchor = FIntPoint(5, 1); Terminal->SelectionActive = FIntPoint(3, 3); Terminal->bHasSelection = true; TestFalse(TEXT("row 0"), Terminal->IsCellSelected(0, 5)); TestFalse(TEXT("row 1, col 4"), Terminal->IsCellSelected(1, 4)); TestTrue(TEXT("row 1, col 5"), Terminal->IsCellSelected(1, 5)); TestTrue(TEXT("row 1, col 79"), Terminal->IsCellSelected(1, 79)); TestTrue(TEXT("row 2, col 0"), Terminal->IsCellSelected(2, 0)); TestTrue(TEXT("row 2, col 79"), Terminal->IsCellSelected(2, 79)); TestTrue(TEXT("row 3, col 0"), Terminal->IsCellSelected(3, 0)); TestTrue(TEXT("row 3, col 3"), Terminal->IsCellSelected(3, 3)); TestFalse(TEXT("row 3, col 4"), Terminal->IsCellSelected(3, 4)); TestFalse(TEXT("row 4"), Terminal->IsCellSelected(4, 0)); }); It("should handle reverse selection (anchor after active)", [this]() { Terminal->SelectionAnchor = FIntPoint(5, 2); Terminal->SelectionActive = FIntPoint(2, 0); Terminal->bHasSelection = true; TestTrue(TEXT("start of reverse"), Terminal->IsCellSelected(0, 2)); TestTrue(TEXT("middle row"), Terminal->IsCellSelected(1, 0)); TestTrue(TEXT("end of reverse"), Terminal->IsCellSelected(2, 5)); TestFalse(TEXT("outside"), Terminal->IsCellSelected(2, 6)); }); It("should handle degenerate single-cell selection", [this]() { Terminal->SelectionAnchor = FIntPoint(3, 2); Terminal->SelectionActive = FIntPoint(3, 2); Terminal->bHasSelection = true; TestTrue(TEXT("exact cell"), Terminal->IsCellSelected(2, 3)); TestFalse(TEXT("adjacent cell"), Terminal->IsCellSelected(2, 4)); }); It("should work during active drag (bSelecting)", [this]() { Terminal->SelectionAnchor = FIntPoint(0, 0); Terminal->SelectionActive = FIntPoint(10, 0); Terminal->bSelecting = true; Terminal->bHasSelection = false; TestTrue(TEXT("cell within drag"), Terminal->IsCellSelected(0, 5)); }); })
313 Вызывает Describe("GetSelectedText", [this]() { It("should return empty when no selection", [this]() { TestEqual(TEXT("empty"), Terminal->GetSelectedText(), FString()); }); It("should return selected text from a single row", [this]() { WriteText(TEXT("Hello World")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; TestEqual(TEXT("selected text"), Terminal->GetSelectedText(), TEXT("Hello")); }); It("should return text across multiple rows", [this]() { WriteText(TEXT("AAAA\r\nBBBB\r\nCCCC")); const int32 Row0 = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 Row1 = Terminal->Buffer.GetAbsoluteRow(1, 0); Terminal->SelectionAnchor = FIntPoint(2, Row0); Terminal->SelectionActive = FIntPoint(1, Row1); Terminal->bHasSelection = true; const FString Selected = Terminal->GetSelectedText(); TestTrue(TEXT("starts with AA"), Selected.StartsWith(TEXT("AA"))); TestTrue(TEXT("ends with BB"), Selected.EndsWith(TEXT("BB"))); }); It("should return text from scrollback", [this]() { GenerateScrollback(); const int32 ScrollbackRow = Terminal->Buffer.GetAbsoluteRow(0, 10); Terminal->SelectionAnchor = FIntPoint(0, ScrollbackRow); Terminal->SelectionActive = FIntPoint(3, ScrollbackRow); Terminal->bHasSelection = true; TestTrue(TEXT("non-empty from scrollback"), Terminal->GetSelectedText().Len() > 0); }); })
357 Вызывает Describe("ClearSelection", [this]() { It("should reset all selection state", [this]() { Terminal->SelectionAnchor = FIntPoint(1, 2); Terminal->SelectionActive = FIntPoint(3, 4); Terminal->bHasSelection = true; Terminal->bSelecting = true; Terminal->SelectionAutoScrollDirection = 3; Terminal->ClearSelection(); TestFalse(TEXT("bHasSelection"), Terminal->bHasSelection); TestFalse(TEXT("bSelecting"), Terminal->bSelecting); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); TestEqual(TEXT("anchor reset"), Terminal->SelectionAnchor, FIntPoint(-1, -1)); TestEqual(TEXT("active reset"), Terminal->SelectionActive, FIntPoint(-1, -1)); }); })
381 Вызывает Describe("Single Click", [this]() { It("should clear existing selection on single click", [this]() { Terminal->SelectionAnchor = FIntPoint(0, 0); Terminal->SelectionActive = FIntPoint(10, 0); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f))); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f))); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); }); It("should degenerate to no selection when start equals end", [this]() { const FGeometry Geometry = MakeGeometry(); const FVector2D Position(10.0f, 10.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(Position)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(Position)); TestFalse(TEXT("no selection"), Terminal->bHasSelection); }); })
408 Вызывает Describe("Double-Click Word Selection", [this]() { It("should select a word on double-click", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); // Position over 'W' in "World" (column 6). const FVector2D ClickPosition(6.0f * Terminal->CellWidth + 1.0f, 1.0f); // First click. Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); // Second click (double-click). Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 6); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 10); }); })
431 Вызывает Describe("Triple-Click Line Selection", [this]() { It("should select entire row on triple-click", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); const FVector2D ClickPosition(10.0f, 1.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("anchor col 0"), Terminal->SelectionAnchor.X, 0); TestEqual(TEXT("active col last"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1); }); })
455 Вызывает Describe("Drag Selection", [this]() { It("should create selection when dragging across cells", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); const FVector2D StartPosition(0.0f, 1.0f); const FVector2D EndPosition(4.0f * Terminal->CellWidth + 1.0f, 1.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition)); TestTrue(TEXT("selecting"), Terminal->bSelecting); Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition)); TestNotEqual(TEXT("active moved"), Terminal->SelectionActive.X, Terminal->SelectionAnchor.X); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestFalse(TEXT("no longer selecting"), Terminal->bSelecting); }); It("should create multi-row selection when dragging vertically", [this]() { WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\n")); const FGeometry Geometry = MakeGeometry(); const FVector2D StartPosition(2.0f * Terminal->CellWidth, 0.5f * Terminal->CellHeight); const FVector2D EndPosition(5.0f * Terminal->CellWidth, 2.5f * Terminal->CellHeight); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition)); Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestTrue(TEXT("spans multiple rows"), Terminal->SelectionAnchor.Y != Terminal->SelectionActive.Y); }); })
497 Вызывает Describe("Drag Auto-Scroll", [this]() { BeforeEach([this]() { GenerateScrollback(); }); It("should set positive auto-scroll when dragging above viewport", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestTrue(TEXT("auto-scroll direction > 0"), Terminal->SelectionAutoScrollDirection > 0); TestTrue(TEXT("scroll offset increased"), Terminal->ScrollOffset > 0); }); It("should set negative auto-scroll when dragging below viewport", [this]() { Terminal->ScrollOffset = 10; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f; Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY))); TestTrue(TEXT("auto-scroll direction < 0"), Terminal->SelectionAutoScrollDirection < 0); TestTrue(TEXT("scroll offset decreased"), Terminal->ScrollOffset < 10); }); It("should set SelectionActive to top viewport row when dragging above", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); const int32 TopVisibleRow = Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset); TestEqual(TEXT("active at top of viewport"), Terminal->SelectionActive.Y, TopVisibleRow); }); It("should set SelectionActive to bottom viewport row when dragging below", [this]() { Terminal->ScrollOffset = 10; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f; Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY))); const int32 BottomVisibleRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset); TestEqual(TEXT("active at bottom of viewport"), Terminal->SelectionActive.Y, BottomVisibleRow); }); It("should preserve column during auto-scroll", [this]() { const FGeometry Geometry = MakeGeometry(); const float TargetColumnX = 10.0f * Terminal->CellWidth + 1.0f; Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, -20.0f))); TestEqual(TEXT("column preserved"), Terminal->SelectionActive.X, 10); }); It("should scale scroll speed with distance outside viewport", [this]() { const FGeometry Geometry = MakeGeometry(); // Slightly outside: -5px = less than one cell height above. Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f))); const int32 SmallDirection = Terminal->SelectionAutoScrollDirection; Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f))); // Far outside: -80px = multiple cell heights above. // Use a different click position to avoid double-click detection. Terminal->ScrollOffset = 0; Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(200.0f, 100.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -80.0f))); const int32 LargeDirection = Terminal->SelectionAutoScrollDirection; TestTrue(TEXT("far outside scrolls faster"), LargeDirection >= SmallDirection); }); It("should clear auto-scroll when mouse returns inside viewport", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestNotEqual(TEXT("auto-scroll set"), Terminal->SelectionAutoScrollDirection, 0); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); }); It("should clear auto-scroll on mouse button up", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); }); It("should clamp scroll offset when no scrollback available", [this]() { Terminal.Reset(); Terminal = SNew(STerminal); InitializeMinimalTerminal(); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -50.0f))); TestEqual(TEXT("offset stays 0"), Terminal->ScrollOffset, 0); }); })
620 Вызывает Describe("Shift+Arrow Keyboard Selection", [this]() { BeforeEach([this]() { WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\nLine 3\r\n")); Terminal->Buffer.Cursor.Row = 2; Terminal->Buffer.Cursor.Column = 3; }); // Vertical movement. It("should start selection at cursor on first Shift+Up", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("anchor row"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow); TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 3); TestEqual(TEXT("active row moved up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1); }); It("should start selection at cursor on first Shift+Down", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row moved down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1); }); It("should extend selection with multiple Shift+Up presses", [this]() { // Cursor at row 2 - press Shift+Up twice to reach row 0. const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active moved 2 rows up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 2); TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow); }); It("should not extend selection past last row with Shift+Down", [this]() { Terminal->Buffer.Cursor.Row = 3; Terminal->Buffer.Cursor.Column = 0; const int32 LastRow = Terminal->Buffer.GetTotalRows() - 1; const FGeometry Geometry = MakeGeometry(); for (int32 Index = 0; Index < 30; ++Index) { Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true)); } TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestTrue(TEXT("active at or before last row"), Terminal->SelectionActive.Y <= LastRow); }); // Horizontal movement. It("should move Shift+Left within a row", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 2); TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y); }); It("should move Shift+Right within a row", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 4); TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y); }); // Line wrapping. It("should handle Shift+Left wrapping to previous row", [this]() { Terminal->Buffer.Cursor.Column = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row wrapped up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1); TestEqual(TEXT("active col at end"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1); }); It("should handle Shift+Right wrapping to next row", [this]() { Terminal->Buffer.Cursor.Column = Terminal->ViewportColumns - 1; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row wrapped down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1); TestEqual(TEXT("active col at start"), Terminal->SelectionActive.X, 0); }); // Viewport scrolling. It("should scroll viewport when selection extends above visible area", [this]() { Terminal.Reset(); Terminal = SNew(STerminal); InitializeMinimalTerminal(80, 5, 100); for (int32 Index = 0; Index < 20; ++Index) { WriteText(FString::Printf(TEXT("Line %d\r\n"), Index)); } Terminal->ScrollOffset = 0; Terminal->Buffer.Cursor.Row = 0; Terminal->Buffer.Cursor.Column = 0; const FGeometry Geometry = FGeometry::MakeRoot( FVector2D(Terminal->ViewportColumns * Terminal->CellWidth, Terminal->ViewportRows * Terminal->CellHeight), FSlateLayoutTransform(FVector2D::ZeroVector)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); TestTrue(TEXT("viewport scrolled"), Terminal->ScrollOffset > 0); }); })
759 Вызывает Describe("Mouse Wheel Scrolling", [this]() { It("should scroll up on positive wheel delta", [this]() { GenerateScrollback(); TestEqual(TEXT("initial scroll offset"), Terminal->ScrollOffset, 0); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); }); It("should not scroll below zero", [this]() { Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(-1.0f)); TestEqual(TEXT("clamped to zero"), Terminal->ScrollOffset, 0); }); It("should not scroll above max scrollback", [this]() { GenerateScrollback(); const int32 MaxScrollback = Terminal->Buffer.GetScrollbackLength(); Terminal->ScrollOffset = MaxScrollback; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(100.0f)); TestEqual(TEXT("clamped to max"), Terminal->ScrollOffset, MaxScrollback); }); It("should preserve selection when scrolling", [this]() { GenerateScrollback(); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(5, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestTrue(TEXT("selection preserved"), Terminal->bHasSelection); TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor, FIntPoint(0, AbsoluteRow)); TestEqual(TEXT("active unchanged"), Terminal->SelectionActive, FIntPoint(5, AbsoluteRow)); }); })
814 Вызывает Describe("Focus", [this]() { It("should set focus flag on focus received", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnFocusReceived(Geometry, FFocusEvent()); TestTrue(TEXT("has focus"), Terminal->bHasFocus); }); It("should clear drag state on focus lost", [this]() { Terminal->bSelecting = true; Terminal->SelectionAutoScrollDirection = 3; Terminal->OnFocusLost(FFocusEvent()); TestFalse(TEXT("selecting cleared"), Terminal->bSelecting); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); TestFalse(TEXT("focus flag"), Terminal->bHasFocus); }); })
841 Вызывает Describe("Alternate Buffer Scrolling", [this]() { It("should not scroll in alternate screen buffer", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1049h")); // Activate alternate buffer Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0); }); It("should scroll normally after leaving alternate buffer", [this]() { WriteText(TEXT("\x1B[?1049h")); // Activate WriteText(TEXT("\x1B[?1049l")); // Deactivate GenerateScrollback(); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); }); })
872 Вызывает Describe("Mouse Tracking", [this]() { It("should not adjust ScrollOffset when mouse tracking is active", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1000h")); // Enable normal mouse tracking Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0); }); It("should resume normal scrolling when mouse tracking is disabled", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1000h")); // Enable WriteText(TEXT("\x1B[?1000l")); // Disable const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); }); })
899 Вызывает Describe("Keyboard Input", [this]() { It("should copy the selection on the platform copy shortcut instead of sending ETX", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; WriteText(TEXT("Hello")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeCopyPasteKeyEvent(EKeys::C)); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); TestEqual(TEXT("no bytes sent to the shell"), FakeSession->WrittenBytes.Num(), 0); FString ClipboardText; FPlatformApplicationMisc::ClipboardPaste(ClipboardText); TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("Hello"))); }); It("should send ETX on Ctrl+C when there is no selection", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03)); } }); #if PLATFORM_MAC It("should send ETX on Ctrl+C even with a selection (copy is Cmd+C on macOS)", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; WriteText(TEXT("Hello")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03)); } TestTrue(TEXT("selection preserved"), Terminal->bHasSelection); }); #endif It("should send 0x0F to the shell when Ctrl+O is pressed", [this]() { // This is the originally reported regression: Ctrl+O (nano's Write Out) must reach the PTY. const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::O, false, true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("SI (Ctrl+O)"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x0F)); } }); It("should consume unmapped modified keys without writing to the session", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); const FReply Reply = Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Gamepad_FaceButton_Bottom, false, true)); TestTrue(TEXT("reply is handled"), Reply.IsEventHandled()); TestEqual(TEXT("no bytes written"), FakeSession->WrittenBytes.Num(), 0); }); })
991 Вызывает Describe("Shortcut Handlers", [this]() { Describe("HandleShiftArrowSelection", [this]() { It("should handle Shift+Up by starting a selection at the cursor", [this]() { TestFalse(TEXT("no selection initially"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true)); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("selection started"), Terminal->bHasSelection); }); It("should decline non-arrow keys", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::A, /*bShift*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline when Ctrl is also held", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true, /*bCtrl*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); }); Describe("HandleCopyShortcut", [this]() { It("should copy the selection and clear it when the copy modifier is held", [this]() { WriteText(TEXT("World")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); FString ClipboardText; FPlatformApplicationMisc::ClipboardPaste(ClipboardText); TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("World"))); }); It("should decline without a selection so the translator can send ETX", [this]() { TestFalse(TEXT("no selection"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline when the copy modifier is not held", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline for keys other than C", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); }); Describe("HandlePasteShortcut", [this]() { It("should write clipboard contents to the session when the paste modifier is held", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; FPlatformApplicationMisc::ClipboardCopy(TEXT("paste me")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("some bytes written"), FakeSession->WrittenBytes.Num() > 0); }); It("should wrap the paste in bracketed-paste markers when enabled", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; Terminal->Parser.bBracketedPaste = true; FPlatformApplicationMisc::ClipboardCopy(TEXT("x")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); const TArray<uint8> Expected = { 0x1B, '[', '2', '0', '0', '~', 'x', 0x1B, '[', '2', '0', '1', '~' }; TestEqual(TEXT("byte sequence"), FakeSession->WrittenBytes, Expected); }); It("should decline when the paste modifier is not held", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline for keys other than V", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); }); })
1109 Вызывает Describe("Instance Registry", [this]() { It("should include the constructed terminal", [this]() { const TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances(); TestTrue(TEXT("registry contains the BeforeEach-constructed terminal"), Instances.ContainsByPredicate( [this](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == Terminal.Get(); })); }); It("should drop entries for destroyed terminals", [this]() { TSharedPtr<STerminal> Extra = SNew(STerminal); STerminal* ExtraRaw = Extra.Get(); TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances(); TestTrue(TEXT("extra terminal registered"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; })); Extra.Reset(); Instances = STerminal::GetAllInstances(); TestFalse(TEXT("extra terminal pruned after destruction"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; })); }); It("should report fresh output as recent activity", [this]() { InitializeMinimalTerminal(); const double Now = FApp::GetCurrentTime(); Terminal->LastOutputTime = Now; constexpr double Window = 5.0; const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestTrue(TEXT("zero-silence terminal counts as active"), bActive); }); It("should report stale output as idle", [this]() { InitializeMinimalTerminal(); const double Now = FApp::GetCurrentTime(); constexpr double Window = 5.0; Terminal->LastOutputTime = Now - (Window + 1.0); const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestFalse(TEXT("terminal silent past the window is idle"), bActive); }); It("should report a terminal that has never produced output as idle", [this]() { InitializeMinimalTerminal(); Terminal->LastOutputTime = 0.0; const double Now = FApp::GetCurrentTime(); constexpr double Window = 5.0; const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestFalse(TEXT("zero LastOutputTime never counts as active"), bActive); }); })
```

<a id="sym-330009"></a>

## END_DEFINE_SPEC::__anona970d0db0102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anona970d0db0102()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Записывает в Terminal значение SNew(STerminal)
142 Вызывает InitializeMinimalTerminal()
```

<a id="sym-330010"></a>

## END_DEFINE_SPEC::__anona970d0db0202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anona970d0db0202()
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [this]
147 Вызывает Terminal.Reset()
```

<a id="sym-330011"></a>

## END_DEFINE_SPEC::__anona970d0db0302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 155 · function

```
END_DEFINE_SPEC::__anona970d0db0302()
```

Лямбда AST · строки 155–182

```
154 Захват лямбды — [this]
156 Вызывает It("should map viewport rows correctly with scrollback", [this]() { GenerateScrollback(); TestTrue(TEXT("has scrollback"), Terminal->Buffer.GetScrollbackLength() > 0); const int32 TopRow = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 BottomRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, 0); TestEqual(TEXT("viewport spans ViewportRows"), BottomRow - TopRow, Terminal->ViewportRows - 1); })
166 Вызывает It("should shift rows with scroll offset", [this]() { GenerateScrollback(); const int32 RowAtOffset0 = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 RowAtOffset5 = Terminal->Buffer.GetAbsoluteRow(0, 5); TestEqual(TEXT("offset shifts by 5"), RowAtOffset0 - RowAtOffset5, 5); })
174 Вызывает It("should compute correct scrollback length", [this]() { TestEqual(TEXT("no scrollback initially"), Terminal->Buffer.GetScrollbackLength(), 0); GenerateScrollback(); const int32 ExpectedScrollback = Terminal->Buffer.GetTotalRows() - Terminal->ViewportRows; TestEqual(TEXT("scrollback = total - viewport"), Terminal->Buffer.GetScrollbackLength(), ExpectedScrollback); })
```

<a id="sym-330012"></a>

## END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0402()
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — [this]
158 Вызывает GenerateScrollback()
159 Вызывает TestTrue(TEXT("has scrollback"), Terminal->Buffer.GetScrollbackLength() > 0)
161 Объявляет — const int32 TopRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
162 Объявляет — const int32 BottomRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, 0);
163 Вызывает TestEqual(TEXT("viewport spans ViewportRows"), BottomRow - TopRow, Terminal->ViewportRows - 1)
```

<a id="sym-330013"></a>

## END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0502()
```

Лямбда AST · строки 167–172

```
166 Захват лямбды — [this]
168 Вызывает GenerateScrollback()
169 Объявляет — const int32 RowAtOffset0 = Terminal->Buffer.GetAbsoluteRow(0, 0);
170 Объявляет — const int32 RowAtOffset5 = Terminal->Buffer.GetAbsoluteRow(0, 5);
171 Вызывает TestEqual(TEXT("offset shifts by 5"), RowAtOffset0 - RowAtOffset5, 5)
```

<a id="sym-330014"></a>

## END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 175 · function

```
END_DEFINE_SPEC::__anona970d0db0302::__anona970d0db0602()
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [this]
176 Вызывает TestEqual(TEXT("no scrollback initially"), Terminal->Buffer.GetScrollbackLength(), 0)
178 Вызывает GenerateScrollback()
179 Объявляет — const int32 ExpectedScrollback = Terminal->Buffer.GetTotalRows() - Terminal->ViewportRows;
180 Вызывает TestEqual(TEXT("scrollback = total - viewport"), Terminal->Buffer.GetScrollbackLength(), ExpectedScrollback)
```

<a id="sym-330015"></a>

## END_DEFINE_SPEC::__anona970d0db0702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 185 · function

```
END_DEFINE_SPEC::__anona970d0db0702()
```

Лямбда AST · строки 185–236

```
184 Захват лямбды — [this]
186 Вызывает It("should map top-left pixel to cell (0, topRow)", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f)); TestEqual(TEXT("column"), Cell.X, 0); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset)); })
194 Вызывает It("should map bottom-right pixel to last cell", [this]() { const FGeometry Geometry = MakeGeometry(); const float MaxX = (Terminal->ViewportColumns - 1) * Terminal->CellWidth + 1.0f; const float MaxY = (Terminal->ViewportRows - 1) * Terminal->CellHeight + 1.0f; const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MaxX, MaxY)); TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset)); })
204 Вызывает It("should clamp negative coordinates to (0, topRow)", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(-100.0f, -100.0f)); TestEqual(TEXT("column"), Cell.X, 0); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset)); })
212 Вызывает It("should clamp overflow coordinates to last cell", [this]() { const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(9999.0f, 9999.0f)); TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1); TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset)); })
220 Вызывает It("should map mid-cell pixel to correct column", [this]() { const FGeometry Geometry = MakeGeometry(); const float MidX = 3.0f * Terminal->CellWidth + Terminal->CellWidth * 0.5f; const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MidX, 0.0f)); TestEqual(TEXT("column"), Cell.X, 3); })
228 Вызывает It("should account for scroll offset", [this]() { GenerateScrollback(); Terminal->ScrollOffset = 5; const FGeometry Geometry = MakeGeometry(); const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f)); TestEqual(TEXT("scrolled row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, 5)); })
```

<a id="sym-330016"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0802()
```

Лямбда AST · строки 187–192

```
186 Захват лямбды — [this]
188 Объявляет — const FGeometry Geometry = MakeGeometry();
189 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f));
190 Вызывает TestEqual(TEXT("column"), Cell.X, 0)
191 Вызывает TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset))
```

<a id="sym-330017"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0902()
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — [this]
196 Объявляет — const FGeometry Geometry = MakeGeometry();
197 Объявляет — const float MaxX = (Terminal->ViewportColumns - 1) * Terminal->CellWidth + 1.0f;
198 Объявляет — const float MaxY = (Terminal->ViewportRows - 1) * Terminal->CellHeight + 1.0f;
199 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MaxX, MaxY));
200 Вызывает TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1)
201 Вызывает TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset))
```

<a id="sym-330018"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 205 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0a02()
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [this]
206 Объявляет — const FGeometry Geometry = MakeGeometry();
207 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(-100.0f, -100.0f));
208 Вызывает TestEqual(TEXT("column"), Cell.X, 0)
209 Вызывает TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset))
```

<a id="sym-330019"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0b02()
```

Лямбда AST · строки 213–218

```
212 Захват лямбды — [this]
214 Объявляет — const FGeometry Geometry = MakeGeometry();
215 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(9999.0f, 9999.0f));
216 Вызывает TestEqual(TEXT("column"), Cell.X, Terminal->ViewportColumns - 1)
217 Вызывает TestEqual(TEXT("row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset))
```

<a id="sym-330020"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 221 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0c02()
```

Лямбда AST · строки 221–226

```
220 Захват лямбды — [this]
222 Объявляет — const FGeometry Geometry = MakeGeometry();
223 Объявляет — const float MidX = 3.0f * Terminal->CellWidth + Terminal->CellWidth * 0.5f;
224 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(MidX, 0.0f));
225 Вызывает TestEqual(TEXT("column"), Cell.X, 3)
```

<a id="sym-330021"></a>

## END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anona970d0db0702::__anona970d0db0d02()
```

Лямбда AST · строки 229–235

```
228 Захват лямбды — [this]
230 Вызывает GenerateScrollback()
231 Записывает в Terminal->ScrollOffset значение 5
232 Объявляет — const FGeometry Geometry = MakeGeometry();
233 Объявляет — const FIntPoint Cell = Terminal->PixelToCell(Geometry, FVector2D(0.0f, 0.0f));
234 Вызывает TestEqual(TEXT("scrolled row"), Cell.Y, Terminal->Buffer.GetAbsoluteRow(0, 5))
```

<a id="sym-330022"></a>

## END_DEFINE_SPEC::__anona970d0db0e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 243 · function

```
END_DEFINE_SPEC::__anona970d0db0e02()
```

Лямбда AST · строки 243–311

```
242 Захват лямбды — [this]
244 Вызывает It("should return false when no selection exists", [this]() { TestFalse(TEXT("no selection"), Terminal->IsCellSelected(0, 0)); })
249 Вызывает It("should detect single-row selection", [this]() { Terminal->SelectionAnchor = FIntPoint(2, 0); Terminal->SelectionActive = FIntPoint(5, 0); Terminal->bHasSelection = true; TestFalse(TEXT("before start"), Terminal->IsCellSelected(0, 1)); TestTrue(TEXT("at start"), Terminal->IsCellSelected(0, 2)); TestTrue(TEXT("middle"), Terminal->IsCellSelected(0, 3)); TestTrue(TEXT("at end"), Terminal->IsCellSelected(0, 5)); TestFalse(TEXT("after end"), Terminal->IsCellSelected(0, 6)); })
262 Вызывает It("should detect multi-row selection", [this]() { Terminal->SelectionAnchor = FIntPoint(5, 1); Terminal->SelectionActive = FIntPoint(3, 3); Terminal->bHasSelection = true; TestFalse(TEXT("row 0"), Terminal->IsCellSelected(0, 5)); TestFalse(TEXT("row 1, col 4"), Terminal->IsCellSelected(1, 4)); TestTrue(TEXT("row 1, col 5"), Terminal->IsCellSelected(1, 5)); TestTrue(TEXT("row 1, col 79"), Terminal->IsCellSelected(1, 79)); TestTrue(TEXT("row 2, col 0"), Terminal->IsCellSelected(2, 0)); TestTrue(TEXT("row 2, col 79"), Terminal->IsCellSelected(2, 79)); TestTrue(TEXT("row 3, col 0"), Terminal->IsCellSelected(3, 0)); TestTrue(TEXT("row 3, col 3"), Terminal->IsCellSelected(3, 3)); TestFalse(TEXT("row 3, col 4"), Terminal->IsCellSelected(3, 4)); TestFalse(TEXT("row 4"), Terminal->IsCellSelected(4, 0)); })
280 Вызывает It("should handle reverse selection (anchor after active)", [this]() { Terminal->SelectionAnchor = FIntPoint(5, 2); Terminal->SelectionActive = FIntPoint(2, 0); Terminal->bHasSelection = true; TestTrue(TEXT("start of reverse"), Terminal->IsCellSelected(0, 2)); TestTrue(TEXT("middle row"), Terminal->IsCellSelected(1, 0)); TestTrue(TEXT("end of reverse"), Terminal->IsCellSelected(2, 5)); TestFalse(TEXT("outside"), Terminal->IsCellSelected(2, 6)); })
292 Вызывает It("should handle degenerate single-cell selection", [this]() { Terminal->SelectionAnchor = FIntPoint(3, 2); Terminal->SelectionActive = FIntPoint(3, 2); Terminal->bHasSelection = true; TestTrue(TEXT("exact cell"), Terminal->IsCellSelected(2, 3)); TestFalse(TEXT("adjacent cell"), Terminal->IsCellSelected(2, 4)); })
302 Вызывает It("should work during active drag (bSelecting)", [this]() { Terminal->SelectionAnchor = FIntPoint(0, 0); Terminal->SelectionActive = FIntPoint(10, 0); Terminal->bSelecting = true; Terminal->bHasSelection = false; TestTrue(TEXT("cell within drag"), Terminal->IsCellSelected(0, 5)); })
```

<a id="sym-330023"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db0f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 245 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db0f02()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Вызывает TestFalse(TEXT("no selection"), Terminal->IsCellSelected(0, 0))
```

<a id="sym-330024"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 250 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1002()
```

Лямбда AST · строки 250–260

```
249 Захват лямбды — [this]
251 Записывает в Terminal->SelectionAnchor значение FIntPoint(2, 0)
252 Записывает в Terminal->SelectionActive значение FIntPoint(5, 0)
253 Записывает в Terminal->bHasSelection значение true
255 Вызывает TestFalse(TEXT("before start"), Terminal->IsCellSelected(0, 1))
256 Вызывает TestTrue(TEXT("at start"), Terminal->IsCellSelected(0, 2))
257 Вызывает TestTrue(TEXT("middle"), Terminal->IsCellSelected(0, 3))
258 Вызывает TestTrue(TEXT("at end"), Terminal->IsCellSelected(0, 5))
259 Вызывает TestFalse(TEXT("after end"), Terminal->IsCellSelected(0, 6))
```

<a id="sym-330025"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 263 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1102()
```

Лямбда AST · строки 263–278

```
262 Захват лямбды — [this]
264 Записывает в Terminal->SelectionAnchor значение FIntPoint(5, 1)
265 Записывает в Terminal->SelectionActive значение FIntPoint(3, 3)
266 Записывает в Terminal->bHasSelection значение true
268 Вызывает TestFalse(TEXT("row 0"), Terminal->IsCellSelected(0, 5))
269 Вызывает TestFalse(TEXT("row 1, col 4"), Terminal->IsCellSelected(1, 4))
270 Вызывает TestTrue(TEXT("row 1, col 5"), Terminal->IsCellSelected(1, 5))
271 Вызывает TestTrue(TEXT("row 1, col 79"), Terminal->IsCellSelected(1, 79))
272 Вызывает TestTrue(TEXT("row 2, col 0"), Terminal->IsCellSelected(2, 0))
273 Вызывает TestTrue(TEXT("row 2, col 79"), Terminal->IsCellSelected(2, 79))
274 Вызывает TestTrue(TEXT("row 3, col 0"), Terminal->IsCellSelected(3, 0))
275 Вызывает TestTrue(TEXT("row 3, col 3"), Terminal->IsCellSelected(3, 3))
276 Вызывает TestFalse(TEXT("row 3, col 4"), Terminal->IsCellSelected(3, 4))
277 Вызывает TestFalse(TEXT("row 4"), Terminal->IsCellSelected(4, 0))
```

<a id="sym-330026"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 281 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1202()
```

Лямбда AST · строки 281–290

```
280 Захват лямбды — [this]
282 Записывает в Terminal->SelectionAnchor значение FIntPoint(5, 2)
283 Записывает в Terminal->SelectionActive значение FIntPoint(2, 0)
284 Записывает в Terminal->bHasSelection значение true
286 Вызывает TestTrue(TEXT("start of reverse"), Terminal->IsCellSelected(0, 2))
287 Вызывает TestTrue(TEXT("middle row"), Terminal->IsCellSelected(1, 0))
288 Вызывает TestTrue(TEXT("end of reverse"), Terminal->IsCellSelected(2, 5))
289 Вызывает TestFalse(TEXT("outside"), Terminal->IsCellSelected(2, 6))
```

<a id="sym-330027"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 293 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1302()
```

Лямбда AST · строки 293–300

```
292 Захват лямбды — [this]
294 Записывает в Terminal->SelectionAnchor значение FIntPoint(3, 2)
295 Записывает в Terminal->SelectionActive значение FIntPoint(3, 2)
296 Записывает в Terminal->bHasSelection значение true
298 Вызывает TestTrue(TEXT("exact cell"), Terminal->IsCellSelected(2, 3))
299 Вызывает TestFalse(TEXT("adjacent cell"), Terminal->IsCellSelected(2, 4))
```

<a id="sym-330028"></a>

## END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 303 · function

```
END_DEFINE_SPEC::__anona970d0db0e02::__anona970d0db1402()
```

Лямбда AST · строки 303–310

```
302 Захват лямбды — [this]
304 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, 0)
305 Записывает в Terminal->SelectionActive значение FIntPoint(10, 0)
306 Записывает в Terminal->bSelecting значение true
307 Записывает в Terminal->bHasSelection значение false
309 Вызывает TestTrue(TEXT("cell within drag"), Terminal->IsCellSelected(0, 5))
```

<a id="sym-330029"></a>

## END_DEFINE_SPEC::__anona970d0db1502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 314 · function

```
END_DEFINE_SPEC::__anona970d0db1502()
```

Лямбда AST · строки 314–355

```
313 Захват лямбды — [this]
315 Вызывает It("should return empty when no selection", [this]() { TestEqual(TEXT("empty"), Terminal->GetSelectedText(), FString()); })
320 Вызывает It("should return selected text from a single row", [this]() { WriteText(TEXT("Hello World")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; TestEqual(TEXT("selected text"), Terminal->GetSelectedText(), TEXT("Hello")); })
331 Вызывает It("should return text across multiple rows", [this]() { WriteText(TEXT("AAAA\r\nBBBB\r\nCCCC")); const int32 Row0 = Terminal->Buffer.GetAbsoluteRow(0, 0); const int32 Row1 = Terminal->Buffer.GetAbsoluteRow(1, 0); Terminal->SelectionAnchor = FIntPoint(2, Row0); Terminal->SelectionActive = FIntPoint(1, Row1); Terminal->bHasSelection = true; const FString Selected = Terminal->GetSelectedText(); TestTrue(TEXT("starts with AA"), Selected.StartsWith(TEXT("AA"))); TestTrue(TEXT("ends with BB"), Selected.EndsWith(TEXT("BB"))); })
345 Вызывает It("should return text from scrollback", [this]() { GenerateScrollback(); const int32 ScrollbackRow = Terminal->Buffer.GetAbsoluteRow(0, 10); Terminal->SelectionAnchor = FIntPoint(0, ScrollbackRow); Terminal->SelectionActive = FIntPoint(3, ScrollbackRow); Terminal->bHasSelection = true; TestTrue(TEXT("non-empty from scrollback"), Terminal->GetSelectedText().Len() > 0); })
```

<a id="sym-330030"></a>

## END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 316 · function

```
END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1602()
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [this]
317 Вызывает TestEqual(TEXT("empty"), Terminal->GetSelectedText(), FString())
```

<a id="sym-330031"></a>

## END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 321 · function

```
END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1702()
```

Лямбда AST · строки 321–329

```
320 Захват лямбды — [this]
322 Вызывает WriteText(TEXT("Hello World"))
323 Объявляет — const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
324 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, AbsoluteRow)
325 Записывает в Terminal->SelectionActive значение FIntPoint(4, AbsoluteRow)
326 Записывает в Terminal->bHasSelection значение true
328 Вызывает TestEqual(TEXT("selected text"), Terminal->GetSelectedText(), TEXT("Hello"))
```

<a id="sym-330032"></a>

## END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 332 · function

```
END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1802()
```

Лямбда AST · строки 332–343

```
331 Захват лямбды — [this]
333 Вызывает WriteText(TEXT("AAAA\r\nBBBB\r\nCCCC"))
334 Объявляет — const int32 Row0 = Terminal->Buffer.GetAbsoluteRow(0, 0);
335 Объявляет — const int32 Row1 = Terminal->Buffer.GetAbsoluteRow(1, 0);
336 Записывает в Terminal->SelectionAnchor значение FIntPoint(2, Row0)
337 Записывает в Terminal->SelectionActive значение FIntPoint(1, Row1)
338 Записывает в Terminal->bHasSelection значение true
340 Объявляет — const FString Selected = Terminal->GetSelectedText();
341 Вызывает TestTrue(TEXT("starts with AA"), Selected.StartsWith(TEXT("AA")))
342 Вызывает TestTrue(TEXT("ends with BB"), Selected.EndsWith(TEXT("BB")))
```

<a id="sym-330033"></a>

## END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 346 · function

```
END_DEFINE_SPEC::__anona970d0db1502::__anona970d0db1902()
```

Лямбда AST · строки 346–354

```
345 Захват лямбды — [this]
347 Вызывает GenerateScrollback()
348 Объявляет — const int32 ScrollbackRow = Terminal->Buffer.GetAbsoluteRow(0, 10);
349 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, ScrollbackRow)
350 Записывает в Terminal->SelectionActive значение FIntPoint(3, ScrollbackRow)
351 Записывает в Terminal->bHasSelection значение true
353 Вызывает TestTrue(TEXT("non-empty from scrollback"), Terminal->GetSelectedText().Len() > 0)
```

<a id="sym-330034"></a>

## END_DEFINE_SPEC::__anona970d0db1a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 358 · function

```
END_DEFINE_SPEC::__anona970d0db1a02()
```

Лямбда AST · строки 358–375

```
357 Захват лямбды — [this]
359 Вызывает It("should reset all selection state", [this]() { Terminal->SelectionAnchor = FIntPoint(1, 2); Terminal->SelectionActive = FIntPoint(3, 4); Terminal->bHasSelection = true; Terminal->bSelecting = true; Terminal->SelectionAutoScrollDirection = 3; Terminal->ClearSelection(); TestFalse(TEXT("bHasSelection"), Terminal->bHasSelection); TestFalse(TEXT("bSelecting"), Terminal->bSelecting); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); TestEqual(TEXT("anchor reset"), Terminal->SelectionAnchor, FIntPoint(-1, -1)); TestEqual(TEXT("active reset"), Terminal->SelectionActive, FIntPoint(-1, -1)); })
```

<a id="sym-330035"></a>

## END_DEFINE_SPEC::__anona970d0db1a02::__anona970d0db1b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 360 · function

```
END_DEFINE_SPEC::__anona970d0db1a02::__anona970d0db1b02()
```

Лямбда AST · строки 360–374

```
359 Захват лямбды — [this]
361 Записывает в Terminal->SelectionAnchor значение FIntPoint(1, 2)
362 Записывает в Terminal->SelectionActive значение FIntPoint(3, 4)
363 Записывает в Terminal->bHasSelection значение true
364 Записывает в Terminal->bSelecting значение true
365 Записывает в Terminal->SelectionAutoScrollDirection значение 3
367 Вызывает Terminal->ClearSelection()
369 Вызывает TestFalse(TEXT("bHasSelection"), Terminal->bHasSelection)
370 Вызывает TestFalse(TEXT("bSelecting"), Terminal->bSelecting)
371 Вызывает TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0)
372 Вызывает TestEqual(TEXT("anchor reset"), Terminal->SelectionAnchor, FIntPoint(-1, -1))
373 Вызывает TestEqual(TEXT("active reset"), Terminal->SelectionActive, FIntPoint(-1, -1))
```

<a id="sym-330036"></a>

## END_DEFINE_SPEC::__anona970d0db1c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 382 · function

```
END_DEFINE_SPEC::__anona970d0db1c02()
```

Лямбда AST · строки 382–406

```
381 Захват лямбды — [this]
383 Вызывает It("should clear existing selection on single click", [this]() { Terminal->SelectionAnchor = FIntPoint(0, 0); Terminal->SelectionActive = FIntPoint(10, 0); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f))); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f))); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); })
396 Вызывает It("should degenerate to no selection when start equals end", [this]() { const FGeometry Geometry = MakeGeometry(); const FVector2D Position(10.0f, 10.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(Position)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(Position)); TestFalse(TEXT("no selection"), Terminal->bHasSelection); })
```

<a id="sym-330037"></a>

## END_DEFINE_SPEC::__anona970d0db1c02::__anona970d0db1d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 384 · function

```
END_DEFINE_SPEC::__anona970d0db1c02::__anona970d0db1d02()
```

Лямбда AST · строки 384–394

```
383 Захват лямбды — [this]
385 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, 0)
386 Записывает в Terminal->SelectionActive значение FIntPoint(10, 0)
387 Записывает в Terminal->bHasSelection значение true
389 Объявляет — const FGeometry Geometry = MakeGeometry();
390 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f)))
391 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(50.0f, 50.0f)))
393 Вызывает TestFalse(TEXT("selection cleared"), Terminal->bHasSelection)
```

<a id="sym-330038"></a>

## END_DEFINE_SPEC::__anona970d0db1c02::__anona970d0db1e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 397 · function

```
END_DEFINE_SPEC::__anona970d0db1c02::__anona970d0db1e02()
```

Лямбда AST · строки 397–405

```
396 Захват лямбды — [this]
398 Объявляет — const FGeometry Geometry = MakeGeometry();
399 Объявляет — const FVector2D Position(10.0f, 10.0f);
401 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(Position))
402 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(Position))
404 Вызывает TestFalse(TEXT("no selection"), Terminal->bHasSelection)
```

<a id="sym-330039"></a>

## END_DEFINE_SPEC::__anona970d0db1f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 409 · function

```
END_DEFINE_SPEC::__anona970d0db1f02()
```

Лямбда AST · строки 409–429

```
408 Захват лямбды — [this]
410 Вызывает It("should select a word on double-click", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); // Position over 'W' in "World" (column 6). const FVector2D ClickPosition(6.0f * Terminal->CellWidth + 1.0f, 1.0f); // First click. Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); // Second click (double-click). Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 6); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 10); })
```

<a id="sym-330040"></a>

## END_DEFINE_SPEC::__anona970d0db1f02::__anona970d0db2002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 411 · function

```
END_DEFINE_SPEC::__anona970d0db1f02::__anona970d0db2002()
```

Лямбда AST · строки 411–428

```
410 Захват лямбды — [this]
412 Вызывает WriteText(TEXT("Hello World"))
413 Объявляет — const FGeometry Geometry = MakeGeometry();
416 Объявляет — const FVector2D ClickPosition(6.0f * Terminal->CellWidth + 1.0f, 1.0f);
419 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition))
420 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition))
423 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition))
425 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
426 Вызывает TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 6)
427 Вызывает TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 10)
```

<a id="sym-330041"></a>

## END_DEFINE_SPEC::__anona970d0db2102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 432 · function

```
END_DEFINE_SPEC::__anona970d0db2102()
```

Лямбда AST · строки 432–449

```
431 Захват лямбды — [this]
433 Вызывает It("should select entire row on triple-click", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); const FVector2D ClickPosition(10.0f, 1.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition)); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("anchor col 0"), Terminal->SelectionAnchor.X, 0); TestEqual(TEXT("active col last"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1); })
```

<a id="sym-330042"></a>

## END_DEFINE_SPEC::__anona970d0db2102::__anona970d0db2202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 434 · function

```
END_DEFINE_SPEC::__anona970d0db2102::__anona970d0db2202()
```

Лямбда AST · строки 434–448

```
433 Захват лямбды — [this]
435 Вызывает WriteText(TEXT("Hello World"))
436 Объявляет — const FGeometry Geometry = MakeGeometry();
437 Объявляет — const FVector2D ClickPosition(10.0f, 1.0f);
439 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition))
440 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition))
441 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition))
442 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(ClickPosition))
443 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(ClickPosition))
445 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
446 Вызывает TestEqual(TEXT("anchor col 0"), Terminal->SelectionAnchor.X, 0)
447 Вызывает TestEqual(TEXT("active col last"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1)
```

<a id="sym-330043"></a>

## END_DEFINE_SPEC::__anona970d0db2302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 456 · function

```
END_DEFINE_SPEC::__anona970d0db2302()
```

Лямбда AST · строки 456–491

```
455 Захват лямбды — [this]
457 Вызывает It("should create selection when dragging across cells", [this]() { WriteText(TEXT("Hello World")); const FGeometry Geometry = MakeGeometry(); const FVector2D StartPosition(0.0f, 1.0f); const FVector2D EndPosition(4.0f * Terminal->CellWidth + 1.0f, 1.0f); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition)); TestTrue(TEXT("selecting"), Terminal->bSelecting); Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition)); TestNotEqual(TEXT("active moved"), Terminal->SelectionActive.X, Terminal->SelectionAnchor.X); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestFalse(TEXT("no longer selecting"), Terminal->bSelecting); })
476 Вызывает It("should create multi-row selection when dragging vertically", [this]() { WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\n")); const FGeometry Geometry = MakeGeometry(); const FVector2D StartPosition(2.0f * Terminal->CellWidth, 0.5f * Terminal->CellHeight); const FVector2D EndPosition(5.0f * Terminal->CellWidth, 2.5f * Terminal->CellHeight); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition)); Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition)); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestTrue(TEXT("spans multiple rows"), Terminal->SelectionAnchor.Y != Terminal->SelectionActive.Y); })
```

<a id="sym-330044"></a>

## END_DEFINE_SPEC::__anona970d0db2302::__anona970d0db2402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 458 · function

```
END_DEFINE_SPEC::__anona970d0db2302::__anona970d0db2402()
```

Лямбда AST · строки 458–474

```
457 Захват лямбды — [this]
459 Вызывает WriteText(TEXT("Hello World"))
460 Объявляет — const FGeometry Geometry = MakeGeometry();
462 Объявляет — const FVector2D StartPosition(0.0f, 1.0f);
463 Объявляет — const FVector2D EndPosition(4.0f * Terminal->CellWidth + 1.0f, 1.0f);
465 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition))
466 Вызывает TestTrue(TEXT("selecting"), Terminal->bSelecting)
468 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition))
469 Вызывает TestNotEqual(TEXT("active moved"), Terminal->SelectionActive.X, Terminal->SelectionAnchor.X)
471 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition))
472 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
473 Вызывает TestFalse(TEXT("no longer selecting"), Terminal->bSelecting)
```

<a id="sym-330045"></a>

## END_DEFINE_SPEC::__anona970d0db2302::__anona970d0db2502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 477 · function

```
END_DEFINE_SPEC::__anona970d0db2302::__anona970d0db2502()
```

Лямбда AST · строки 477–490

```
476 Захват лямбды — [this]
478 Вызывает WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\n"))
479 Объявляет — const FGeometry Geometry = MakeGeometry();
481 Объявляет — const FVector2D StartPosition(2.0f * Terminal->CellWidth, 0.5f * Terminal->CellHeight);
482 Объявляет — const FVector2D EndPosition(5.0f * Terminal->CellWidth, 2.5f * Terminal->CellHeight);
484 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(StartPosition))
485 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(EndPosition))
486 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(EndPosition))
488 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
489 Вызывает TestTrue(TEXT("spans multiple rows"), Terminal->SelectionAnchor.Y != Terminal->SelectionActive.Y)
```

<a id="sym-330046"></a>

## END_DEFINE_SPEC::__anona970d0db2602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 498 · function

```
END_DEFINE_SPEC::__anona970d0db2602()
```

Лямбда AST · строки 498–614

```
497 Захват лямбды — [this]
499 Вызывает BeforeEach([this]() { GenerateScrollback(); })
504 Вызывает It("should set positive auto-scroll when dragging above viewport", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestTrue(TEXT("auto-scroll direction > 0"), Terminal->SelectionAutoScrollDirection > 0); TestTrue(TEXT("scroll offset increased"), Terminal->ScrollOffset > 0); })
514 Вызывает It("should set negative auto-scroll when dragging below viewport", [this]() { Terminal->ScrollOffset = 10; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f; Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY))); TestTrue(TEXT("auto-scroll direction < 0"), Terminal->SelectionAutoScrollDirection < 0); TestTrue(TEXT("scroll offset decreased"), Terminal->ScrollOffset < 10); })
527 Вызывает It("should set SelectionActive to top viewport row when dragging above", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); const int32 TopVisibleRow = Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset); TestEqual(TEXT("active at top of viewport"), Terminal->SelectionActive.Y, TopVisibleRow); })
537 Вызывает It("should set SelectionActive to bottom viewport row when dragging below", [this]() { Terminal->ScrollOffset = 10; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f; Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY))); const int32 BottomVisibleRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset); TestEqual(TEXT("active at bottom of viewport"), Terminal->SelectionActive.Y, BottomVisibleRow); })
550 Вызывает It("should preserve column during auto-scroll", [this]() { const FGeometry Geometry = MakeGeometry(); const float TargetColumnX = 10.0f * Terminal->CellWidth + 1.0f; Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, -20.0f))); TestEqual(TEXT("column preserved"), Terminal->SelectionActive.X, 10); })
560 Вызывает It("should scale scroll speed with distance outside viewport", [this]() { const FGeometry Geometry = MakeGeometry(); // Slightly outside: -5px = less than one cell height above. Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f))); const int32 SmallDirection = Terminal->SelectionAutoScrollDirection; Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f))); // Far outside: -80px = multiple cell heights above. // Use a different click position to avoid double-click detection. Terminal->ScrollOffset = 0; Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(200.0f, 100.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -80.0f))); const int32 LargeDirection = Terminal->SelectionAutoScrollDirection; TestTrue(TEXT("far outside scrolls faster"), LargeDirection >= SmallDirection); })
581 Вызывает It("should clear auto-scroll when mouse returns inside viewport", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestNotEqual(TEXT("auto-scroll set"), Terminal->SelectionAutoScrollDirection, 0); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); })
592 Вызывает It("should clear auto-scroll on mouse button up", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f))); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); })
602 Вызывает It("should clamp scroll offset when no scrollback available", [this]() { Terminal.Reset(); Terminal = SNew(STerminal); InitializeMinimalTerminal(); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f))); Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -50.0f))); TestEqual(TEXT("offset stays 0"), Terminal->ScrollOffset, 0); })
```

<a id="sym-330047"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 500 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2702()
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [this]
501 Вызывает GenerateScrollback()
```

<a id="sym-330048"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 505 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2802()
```

Лямбда AST · строки 505–512

```
504 Захват лямбды — [this]
506 Объявляет — const FGeometry Geometry = MakeGeometry();
507 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
508 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f)))
510 Вызывает TestTrue(TEXT("auto-scroll direction > 0"), Terminal->SelectionAutoScrollDirection > 0)
511 Вызывает TestTrue(TEXT("scroll offset increased"), Terminal->ScrollOffset > 0)
```

<a id="sym-330049"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 515 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2902()
```

Лямбда AST · строки 515–525

```
514 Захват лямбды — [this]
516 Записывает в Terminal->ScrollOffset значение 10
517 Объявляет — const FGeometry Geometry = MakeGeometry();
518 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
520 Объявляет — const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f;
521 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY)))
523 Вызывает TestTrue(TEXT("auto-scroll direction < 0"), Terminal->SelectionAutoScrollDirection < 0)
524 Вызывает TestTrue(TEXT("scroll offset decreased"), Terminal->ScrollOffset < 10)
```

<a id="sym-330050"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 528 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2a02()
```

Лямбда AST · строки 528–535

```
527 Захват лямбды — [this]
529 Объявляет — const FGeometry Geometry = MakeGeometry();
530 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
531 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f)))
533 Объявляет — const int32 TopVisibleRow = Terminal->Buffer.GetAbsoluteRow(0, Terminal->ScrollOffset);
534 Вызывает TestEqual(TEXT("active at top of viewport"), Terminal->SelectionActive.Y, TopVisibleRow)
```

<a id="sym-330051"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 538 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2b02()
```

Лямбда AST · строки 538–548

```
537 Захват лямбды — [this]
539 Записывает в Terminal->ScrollOffset значение 10
540 Объявляет — const FGeometry Geometry = MakeGeometry();
541 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
543 Объявляет — const float BelowY = Terminal->ViewportRows * Terminal->CellHeight + 20.0f;
544 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, BelowY)))
546 Объявляет — const int32 BottomVisibleRow = Terminal->Buffer.GetAbsoluteRow(Terminal->ViewportRows - 1, Terminal->ScrollOffset);
547 Вызывает TestEqual(TEXT("active at bottom of viewport"), Terminal->SelectionActive.Y, BottomVisibleRow)
```

<a id="sym-330052"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 551 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2c02()
```

Лямбда AST · строки 551–558

```
550 Захват лямбды — [this]
552 Объявляет — const FGeometry Geometry = MakeGeometry();
553 Объявляет — const float TargetColumnX = 10.0f * Terminal->CellWidth + 1.0f;
554 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, 10.0f)))
555 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(TargetColumnX, -20.0f)))
557 Вызывает TestEqual(TEXT("column preserved"), Terminal->SelectionActive.X, 10)
```

<a id="sym-330053"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 561 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2d02()
```

Лямбда AST · строки 561–579

```
560 Захват лямбды — [this]
562 Объявляет — const FGeometry Geometry = MakeGeometry();
565 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
566 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f)))
567 Объявляет — const int32 SmallDirection = Terminal->SelectionAutoScrollDirection;
569 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -5.0f)))
573 Записывает в Terminal->ScrollOffset значение 0
574 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(200.0f, 100.0f)))
575 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -80.0f)))
576 Объявляет — const int32 LargeDirection = Terminal->SelectionAutoScrollDirection;
578 Вызывает TestTrue(TEXT("far outside scrolls faster"), LargeDirection >= SmallDirection)
```

<a id="sym-330054"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 582 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2e02()
```

Лямбда AST · строки 582–590

```
581 Захват лямбды — [this]
583 Объявляет — const FGeometry Geometry = MakeGeometry();
584 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
585 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f)))
586 Вызывает TestNotEqual(TEXT("auto-scroll set"), Terminal->SelectionAutoScrollDirection, 0)
588 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
589 Вызывает TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0)
```

<a id="sym-330055"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 593 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db2f02()
```

Лямбда AST · строки 593–600

```
592 Захват лямбды — [this]
594 Объявляет — const FGeometry Geometry = MakeGeometry();
595 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
596 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f)))
597 Вызывает Terminal->OnMouseButtonUp(Geometry, MakeMouseEvent(FVector2D(10.0f, -20.0f)))
599 Вызывает TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0)
```

<a id="sym-330056"></a>

## END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db3002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 603 · function

```
END_DEFINE_SPEC::__anona970d0db2602::__anona970d0db3002()
```

Лямбда AST · строки 603–613

```
602 Захват лямбды — [this]
604 Вызывает Terminal.Reset()
605 Записывает в Terminal значение SNew(STerminal)
606 Вызывает InitializeMinimalTerminal()
608 Объявляет — const FGeometry Geometry = MakeGeometry();
609 Вызывает Terminal->OnMouseButtonDown(Geometry, MakeMouseEvent(FVector2D(10.0f, 10.0f)))
610 Вызывает Terminal->OnMouseMove(Geometry, MakeMouseEvent(FVector2D(10.0f, -50.0f)))
612 Вызывает TestEqual(TEXT("offset stays 0"), Terminal->ScrollOffset, 0)
```

<a id="sym-330057"></a>

## END_DEFINE_SPEC::__anona970d0db3102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 621 · function

```
END_DEFINE_SPEC::__anona970d0db3102()
```

Лямбда AST · строки 621–753

```
620 Захват лямбды — [this]
622 Вызывает BeforeEach([this]() { WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\nLine 3\r\n")); Terminal->Buffer.Cursor.Row = 2; Terminal->Buffer.Cursor.Column = 3; })
631 Вызывает It("should start selection at cursor on first Shift+Up", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("anchor row"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow); TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 3); TestEqual(TEXT("active row moved up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1); })
643 Вызывает It("should start selection at cursor on first Shift+Down", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row moved down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1); })
653 Вызывает It("should extend selection with multiple Shift+Up presses", [this]() { // Cursor at row 2 - press Shift+Up twice to reach row 0. const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active moved 2 rows up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 2); TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow); })
665 Вызывает It("should not extend selection past last row with Shift+Down", [this]() { Terminal->Buffer.Cursor.Row = 3; Terminal->Buffer.Cursor.Column = 0; const int32 LastRow = Terminal->Buffer.GetTotalRows() - 1; const FGeometry Geometry = MakeGeometry(); for (int32 Index = 0; Index < 30; ++Index) { Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true)); } TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestTrue(TEXT("active at or before last row"), Terminal->SelectionActive.Y <= LastRow); })
683 Вызывает It("should move Shift+Left within a row", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 2); TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y); })
693 Вызывает It("should move Shift+Right within a row", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 4); TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y); })
705 Вызывает It("should handle Shift+Left wrapping to previous row", [this]() { Terminal->Buffer.Cursor.Column = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row wrapped up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1); TestEqual(TEXT("active col at end"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1); })
717 Вызывает It("should handle Shift+Right wrapping to next row", [this]() { Terminal->Buffer.Cursor.Column = Terminal->ViewportColumns - 1; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true)); TestTrue(TEXT("has selection"), Terminal->bHasSelection); const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0); TestEqual(TEXT("active row wrapped down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1); TestEqual(TEXT("active col at start"), Terminal->SelectionActive.X, 0); })
731 Вызывает It("should scroll viewport when selection extends above visible area", [this]() { Terminal.Reset(); Terminal = SNew(STerminal); InitializeMinimalTerminal(80, 5, 100); for (int32 Index = 0; Index < 20; ++Index) { WriteText(FString::Printf(TEXT("Line %d\r\n"), Index)); } Terminal->ScrollOffset = 0; Terminal->Buffer.Cursor.Row = 0; Terminal->Buffer.Cursor.Column = 0; const FGeometry Geometry = FGeometry::MakeRoot( FVector2D(Terminal->ViewportColumns * Terminal->CellWidth, Terminal->ViewportRows * Terminal->CellHeight), FSlateLayoutTransform(FVector2D::ZeroVector)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true)); TestTrue(TEXT("viewport scrolled"), Terminal->ScrollOffset > 0); })
```

<a id="sym-330058"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 623 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3202()
```

Лямбда AST · строки 623–627

```
622 Захват лямбды — [this]
624 Вызывает WriteText(TEXT("Line 0\r\nLine 1\r\nLine 2\r\nLine 3\r\n"))
625 Записывает в Terminal->Buffer.Cursor.Row значение 2
626 Записывает в Terminal->Buffer.Cursor.Column значение 3
```

<a id="sym-330059"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 632 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3302()
```

Лямбда AST · строки 632–641

```
631 Захват лямбды — [this]
633 Объявляет — const FGeometry Geometry = MakeGeometry();
634 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true))
636 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
637 Объявляет — const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0);
638 Вызывает TestEqual(TEXT("anchor row"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow)
639 Вызывает TestEqual(TEXT("anchor col"), Terminal->SelectionAnchor.X, 3)
640 Вызывает TestEqual(TEXT("active row moved up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1)
```

<a id="sym-330060"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 644 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3402()
```

Лямбда AST · строки 644–651

```
643 Захват лямбды — [this]
645 Объявляет — const FGeometry Geometry = MakeGeometry();
646 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true))
648 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
649 Объявляет — const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0);
650 Вызывает TestEqual(TEXT("active row moved down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1)
```

<a id="sym-330061"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 654 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3502()
```

Лямбда AST · строки 654–663

```
653 Захват лямбды — [this]
656 Объявляет — const FGeometry Geometry = MakeGeometry();
657 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true))
658 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true))
660 Объявляет — const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0);
661 Вызывает TestEqual(TEXT("active moved 2 rows up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 2)
662 Вызывает TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor.Y, CursorAbsoluteRow)
```

<a id="sym-330062"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 666 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3602()
```

Лямбда AST · строки 666–679

```
665 Захват лямбды — [this]
667 Записывает в Terminal->Buffer.Cursor.Row значение 3
668 Записывает в Terminal->Buffer.Cursor.Column значение 0
669 Объявляет — const int32 LastRow = Terminal->Buffer.GetTotalRows() - 1;
671 Объявляет — const FGeometry Geometry = MakeGeometry();
672 Цикл — for (int32 Index = 0; Index < 30; ++Index)
674   Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Down, true))
677 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
678 Вызывает TestTrue(TEXT("active at or before last row"), Terminal->SelectionActive.Y <= LastRow)
```

<a id="sym-330063"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 684 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3702()
```

Лямбда AST · строки 684–691

```
683 Захват лямбды — [this]
685 Объявляет — const FGeometry Geometry = MakeGeometry();
686 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true))
688 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
689 Вызывает TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 2)
690 Вызывает TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y)
```

<a id="sym-330064"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 694 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3802()
```

Лямбда AST · строки 694–701

```
693 Захват лямбды — [this]
695 Объявляет — const FGeometry Geometry = MakeGeometry();
696 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true))
698 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
699 Вызывает TestEqual(TEXT("active col"), Terminal->SelectionActive.X, 4)
700 Вызывает TestEqual(TEXT("same row"), Terminal->SelectionActive.Y, Terminal->SelectionAnchor.Y)
```

<a id="sym-330065"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 706 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3902()
```

Лямбда AST · строки 706–715

```
705 Захват лямбды — [this]
707 Записывает в Terminal->Buffer.Cursor.Column значение 0
708 Объявляет — const FGeometry Geometry = MakeGeometry();
709 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Left, true))
711 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
712 Объявляет — const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0);
713 Вызывает TestEqual(TEXT("active row wrapped up"), Terminal->SelectionActive.Y, CursorAbsoluteRow - 1)
714 Вызывает TestEqual(TEXT("active col at end"), Terminal->SelectionActive.X, Terminal->ViewportColumns - 1)
```

<a id="sym-330066"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 718 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3a02()
```

Лямбда AST · строки 718–727

```
717 Захват лямбды — [this]
719 Записывает в Terminal->Buffer.Cursor.Column значение Terminal->ViewportColumns - 1
720 Объявляет — const FGeometry Geometry = MakeGeometry();
721 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Right, true))
723 Вызывает TestTrue(TEXT("has selection"), Terminal->bHasSelection)
724 Объявляет — const int32 CursorAbsoluteRow = Terminal->Buffer.GetAbsoluteRow(2, 0);
725 Вызывает TestEqual(TEXT("active row wrapped down"), Terminal->SelectionActive.Y, CursorAbsoluteRow + 1)
726 Вызывает TestEqual(TEXT("active col at start"), Terminal->SelectionActive.X, 0)
```

<a id="sym-330067"></a>

## END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 732 · function

```
END_DEFINE_SPEC::__anona970d0db3102::__anona970d0db3b02()
```

Лямбда AST · строки 732–752

```
731 Захват лямбды — [this]
733 Вызывает Terminal.Reset()
734 Записывает в Terminal значение SNew(STerminal)
735 Вызывает InitializeMinimalTerminal(80, 5, 100)
736 Цикл — for (int32 Index = 0; Index < 20; ++Index)
738   Вызывает WriteText(FString::Printf(TEXT("Line %d\r\n"), Index))
740 Записывает в Terminal->ScrollOffset значение 0
741 Записывает в Terminal->Buffer.Cursor.Row значение 0
742 Записывает в Terminal->Buffer.Cursor.Column значение 0
744 Объявляет — const FGeometry Geometry = FGeometry::MakeRoot( FVector2D(Terminal->ViewportColumns * Terminal->CellWidth, Terminal->ViewportRows * Terminal->CellHeight), FSlateLayoutTransform(FVector2D::ZeroVector));
748 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true))
749 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Up, true))
751 Вызывает TestTrue(TEXT("viewport scrolled"), Terminal->ScrollOffset > 0)
```

<a id="sym-330068"></a>

## END_DEFINE_SPEC::__anona970d0db3c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 760 · function

```
END_DEFINE_SPEC::__anona970d0db3c02()
```

Лямбда AST · строки 760–808

```
759 Захват лямбды — [this]
761 Вызывает It("should scroll up on positive wheel delta", [this]() { GenerateScrollback(); TestEqual(TEXT("initial scroll offset"), Terminal->ScrollOffset, 0); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); })
772 Вызывает It("should not scroll below zero", [this]() { Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(-1.0f)); TestEqual(TEXT("clamped to zero"), Terminal->ScrollOffset, 0); })
781 Вызывает It("should not scroll above max scrollback", [this]() { GenerateScrollback(); const int32 MaxScrollback = Terminal->Buffer.GetScrollbackLength(); Terminal->ScrollOffset = MaxScrollback; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(100.0f)); TestEqual(TEXT("clamped to max"), Terminal->ScrollOffset, MaxScrollback); })
793 Вызывает It("should preserve selection when scrolling", [this]() { GenerateScrollback(); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(5, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestTrue(TEXT("selection preserved"), Terminal->bHasSelection); TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor, FIntPoint(0, AbsoluteRow)); TestEqual(TEXT("active unchanged"), Terminal->SelectionActive, FIntPoint(5, AbsoluteRow)); })
```

<a id="sym-330069"></a>

## END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 762 · function

```
END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3d02()
```

Лямбда AST · строки 762–770

```
761 Захват лямбды — [this]
763 Вызывает GenerateScrollback()
764 Вызывает TestEqual(TEXT("initial scroll offset"), Terminal->ScrollOffset, 0)
766 Объявляет — const FGeometry Geometry = MakeGeometry();
767 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f))
769 Вызывает TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0)
```

<a id="sym-330070"></a>

## END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 773 · function

```
END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3e02()
```

Лямбда AST · строки 773–779

```
772 Захват лямбды — [this]
774 Записывает в Terminal->ScrollOffset значение 0
775 Объявляет — const FGeometry Geometry = MakeGeometry();
776 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(-1.0f))
778 Вызывает TestEqual(TEXT("clamped to zero"), Terminal->ScrollOffset, 0)
```

<a id="sym-330071"></a>

## END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 782 · function

```
END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db3f02()
```

Лямбда AST · строки 782–791

```
781 Захват лямбды — [this]
783 Вызывает GenerateScrollback()
784 Объявляет — const int32 MaxScrollback = Terminal->Buffer.GetScrollbackLength();
785 Записывает в Terminal->ScrollOffset значение MaxScrollback
787 Объявляет — const FGeometry Geometry = MakeGeometry();
788 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(100.0f))
790 Вызывает TestEqual(TEXT("clamped to max"), Terminal->ScrollOffset, MaxScrollback)
```

<a id="sym-330072"></a>

## END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db4002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 794 · function

```
END_DEFINE_SPEC::__anona970d0db3c02::__anona970d0db4002()
```

Лямбда AST · строки 794–807

```
793 Захват лямбды — [this]
795 Вызывает GenerateScrollback()
796 Объявляет — const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
797 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, AbsoluteRow)
798 Записывает в Terminal->SelectionActive значение FIntPoint(5, AbsoluteRow)
799 Записывает в Terminal->bHasSelection значение true
801 Объявляет — const FGeometry Geometry = MakeGeometry();
802 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f))
804 Вызывает TestTrue(TEXT("selection preserved"), Terminal->bHasSelection)
805 Вызывает TestEqual(TEXT("anchor unchanged"), Terminal->SelectionAnchor, FIntPoint(0, AbsoluteRow))
806 Вызывает TestEqual(TEXT("active unchanged"), Terminal->SelectionActive, FIntPoint(5, AbsoluteRow))
```

<a id="sym-330073"></a>

## END_DEFINE_SPEC::__anona970d0db4102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 815 · function

```
END_DEFINE_SPEC::__anona970d0db4102()
```

Лямбда AST · строки 815–835

```
814 Захват лямбды — [this]
816 Вызывает It("should set focus flag on focus received", [this]() { const FGeometry Geometry = MakeGeometry(); Terminal->OnFocusReceived(Geometry, FFocusEvent()); TestTrue(TEXT("has focus"), Terminal->bHasFocus); })
824 Вызывает It("should clear drag state on focus lost", [this]() { Terminal->bSelecting = true; Terminal->SelectionAutoScrollDirection = 3; Terminal->OnFocusLost(FFocusEvent()); TestFalse(TEXT("selecting cleared"), Terminal->bSelecting); TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0); TestFalse(TEXT("focus flag"), Terminal->bHasFocus); })
```

<a id="sym-330074"></a>

## END_DEFINE_SPEC::__anona970d0db4102::__anona970d0db4202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 817 · function

```
END_DEFINE_SPEC::__anona970d0db4102::__anona970d0db4202()
```

Лямбда AST · строки 817–822

```
816 Захват лямбды — [this]
818 Объявляет — const FGeometry Geometry = MakeGeometry();
819 Вызывает Terminal->OnFocusReceived(Geometry, FFocusEvent())
821 Вызывает TestTrue(TEXT("has focus"), Terminal->bHasFocus)
```

<a id="sym-330075"></a>

## END_DEFINE_SPEC::__anona970d0db4102::__anona970d0db4302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 825 · function

```
END_DEFINE_SPEC::__anona970d0db4102::__anona970d0db4302()
```

Лямбда AST · строки 825–834

```
824 Захват лямбды — [this]
826 Записывает в Terminal->bSelecting значение true
827 Записывает в Terminal->SelectionAutoScrollDirection значение 3
829 Вызывает Terminal->OnFocusLost(FFocusEvent())
831 Вызывает TestFalse(TEXT("selecting cleared"), Terminal->bSelecting)
832 Вызывает TestEqual(TEXT("auto-scroll cleared"), Terminal->SelectionAutoScrollDirection, 0)
833 Вызывает TestFalse(TEXT("focus flag"), Terminal->bHasFocus)
```

<a id="sym-330076"></a>

## END_DEFINE_SPEC::__anona970d0db4402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 842 · function

```
END_DEFINE_SPEC::__anona970d0db4402()
```

Лямбда AST · строки 842–866

```
841 Захват лямбды — [this]
843 Вызывает It("should not scroll in alternate screen buffer", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1049h")); // Activate alternate buffer Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0); })
855 Вызывает It("should scroll normally after leaving alternate buffer", [this]() { WriteText(TEXT("\x1B[?1049h")); // Activate WriteText(TEXT("\x1B[?1049l")); // Deactivate GenerateScrollback(); const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); })
```

<a id="sym-330077"></a>

## END_DEFINE_SPEC::__anona970d0db4402::__anona970d0db4502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 844 · function

```
END_DEFINE_SPEC::__anona970d0db4402::__anona970d0db4502()
```

Лямбда AST · строки 844–853

```
843 Захват лямбды — [this]
845 Вызывает GenerateScrollback()
846 Вызывает WriteText(TEXT("\x1B[?1049h"))
847 Записывает в Terminal->ScrollOffset значение 0
849 Объявляет — const FGeometry Geometry = MakeGeometry();
850 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f))
852 Вызывает TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0)
```

<a id="sym-330078"></a>

## END_DEFINE_SPEC::__anona970d0db4402::__anona970d0db4602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 856 · function

```
END_DEFINE_SPEC::__anona970d0db4402::__anona970d0db4602()
```

Лямбда AST · строки 856–865

```
855 Захват лямбды — [this]
857 Вызывает WriteText(TEXT("\x1B[?1049h"))
858 Вызывает WriteText(TEXT("\x1B[?1049l"))
859 Вызывает GenerateScrollback()
861 Объявляет — const FGeometry Geometry = MakeGeometry();
862 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f))
864 Вызывает TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0)
```

<a id="sym-330079"></a>

## END_DEFINE_SPEC::__anona970d0db4702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 873 · function

```
END_DEFINE_SPEC::__anona970d0db4702()
```

Лямбда AST · строки 873–897

```
872 Захват лямбды — [this]
874 Вызывает It("should not adjust ScrollOffset when mouse tracking is active", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1000h")); // Enable normal mouse tracking Terminal->ScrollOffset = 0; const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f)); TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0); })
886 Вызывает It("should resume normal scrolling when mouse tracking is disabled", [this]() { GenerateScrollback(); WriteText(TEXT("\x1B[?1000h")); // Enable WriteText(TEXT("\x1B[?1000l")); // Disable const FGeometry Geometry = MakeGeometry(); Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f)); TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0); })
```

<a id="sym-330080"></a>

## END_DEFINE_SPEC::__anona970d0db4702::__anona970d0db4802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 875 · function

```
END_DEFINE_SPEC::__anona970d0db4702::__anona970d0db4802()
```

Лямбда AST · строки 875–884

```
874 Захват лямбды — [this]
876 Вызывает GenerateScrollback()
877 Вызывает WriteText(TEXT("\x1B[?1000h"))
878 Записывает в Terminal->ScrollOffset значение 0
880 Объявляет — const FGeometry Geometry = MakeGeometry();
881 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(3.0f))
883 Вызывает TestEqual(TEXT("scroll offset stays 0"), Terminal->ScrollOffset, 0)
```

<a id="sym-330081"></a>

## END_DEFINE_SPEC::__anona970d0db4702::__anona970d0db4902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 887 · function

```
END_DEFINE_SPEC::__anona970d0db4702::__anona970d0db4902()
```

Лямбда AST · строки 887–896

```
886 Захват лямбды — [this]
888 Вызывает GenerateScrollback()
889 Вызывает WriteText(TEXT("\x1B[?1000h"))
890 Вызывает WriteText(TEXT("\x1B[?1000l"))
892 Объявляет — const FGeometry Geometry = MakeGeometry();
893 Вызывает Terminal->OnMouseWheel(Geometry, MakeWheelEvent(1.0f))
895 Вызывает TestTrue(TEXT("scrolled up"), Terminal->ScrollOffset > 0)
```

<a id="sym-330082"></a>

## END_DEFINE_SPEC::__anona970d0db4a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 900 · function

```
END_DEFINE_SPEC::__anona970d0db4a02()
```

Лямбда AST · строки 900–989

```
899 Захват лямбды — [this]
901 Вызывает It("should copy the selection on the platform copy shortcut instead of sending ETX", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; WriteText(TEXT("Hello")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeCopyPasteKeyEvent(EKeys::C)); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); TestEqual(TEXT("no bytes sent to the shell"), FakeSession->WrittenBytes.Num(), 0); FString ClipboardText; FPlatformApplicationMisc::ClipboardPaste(ClipboardText); TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("Hello"))); })
923 Вызывает It("should send ETX on Ctrl+C when there is no selection", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03)); } })
938 Ветка препроцессора — #if PLATFORM_MAC
939   Вызывает It("should send ETX on Ctrl+C even with a selection (copy is Cmd+C on macOS)", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; WriteText(TEXT("Hello")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03)); } TestTrue(TEXT("selection preserved"), Terminal->bHasSelection); })
962 Вызывает It("should send 0x0F to the shell when Ctrl+O is pressed", [this]() { // This is the originally reported regression: Ctrl+O (nano's Write Out) must reach the PTY. const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::O, false, true)); TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1); if (FakeSession->WrittenBytes.Num() == 1) { TestEqual(TEXT("SI (Ctrl+O)"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x0F)); } })
978 Вызывает It("should consume unmapped modified keys without writing to the session", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; const FGeometry Geometry = MakeGeometry(); const FReply Reply = Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Gamepad_FaceButton_Bottom, false, true)); TestTrue(TEXT("reply is handled"), Reply.IsEventHandled()); TestEqual(TEXT("no bytes written"), FakeSession->WrittenBytes.Num(), 0); })
```

<a id="sym-330083"></a>

## END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 902 · function

```
END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4b02()
```

Лямбда AST · строки 902–921

```
901 Захват лямбды — [this]
903 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
904 Записывает в Terminal->Session значение FakeSession
906 Вызывает WriteText(TEXT("Hello"))
907 Объявляет — const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
908 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, AbsoluteRow)
909 Записывает в Terminal->SelectionActive значение FIntPoint(4, AbsoluteRow)
910 Записывает в Terminal->bHasSelection значение true
912 Объявляет — const FGeometry Geometry = MakeGeometry();
913 Вызывает Terminal->OnKeyDown(Geometry, MakeCopyPasteKeyEvent(EKeys::C))
915 Вызывает TestFalse(TEXT("selection cleared"), Terminal->bHasSelection)
916 Вызывает TestEqual(TEXT("no bytes sent to the shell"), FakeSession->WrittenBytes.Num(), 0)
918 Объявляет — FString ClipboardText;
919 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
920 Вызывает TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("Hello")))
```

<a id="sym-330084"></a>

## END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 924 · function

```
END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4c02()
```

Лямбда AST · строки 924–936

```
923 Захват лямбды — [this]
925 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
926 Записывает в Terminal->Session значение FakeSession
928 Объявляет — const FGeometry Geometry = MakeGeometry();
929 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true))
931 Вызывает TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1)
932 Если (FakeSession->WrittenBytes.Num() == 1)
934   Вызывает TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03))
```

<a id="sym-330085"></a>

## END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 940 · function

```
END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4d02()
```

Лямбда AST · строки 940–959

```
939 Захват лямбды — [this]
941 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
942 Записывает в Terminal->Session значение FakeSession
944 Вызывает WriteText(TEXT("Hello"))
945 Объявляет — const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
946 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, AbsoluteRow)
947 Записывает в Terminal->SelectionActive значение FIntPoint(4, AbsoluteRow)
948 Записывает в Terminal->bHasSelection значение true
950 Объявляет — const FGeometry Geometry = MakeGeometry();
951 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::C, /*bShift*/ false, /*bCtrl*/ true))
953 Вызывает TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1)
954 Если (FakeSession->WrittenBytes.Num() == 1)
956   Вызывает TestEqual(TEXT("ETX"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x03))
958 Вызывает TestTrue(TEXT("selection preserved"), Terminal->bHasSelection)
```

<a id="sym-330086"></a>

## END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 963 · function

```
END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4e02()
```

Лямбда AST · строки 963–976

```
962 Захват лямбды — [this]
965 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
966 Записывает в Terminal->Session значение FakeSession
968 Объявляет — const FGeometry Geometry = MakeGeometry();
969 Вызывает Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::O, false, true))
971 Вызывает TestEqual(TEXT("byte count"), FakeSession->WrittenBytes.Num(), 1)
972 Если (FakeSession->WrittenBytes.Num() == 1)
974   Вызывает TestEqual(TEXT("SI (Ctrl+O)"), FakeSession->WrittenBytes[0], static_cast<uint8>(0x0F))
```

<a id="sym-330087"></a>

## END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 979 · function

```
END_DEFINE_SPEC::__anona970d0db4a02::__anona970d0db4f02()
```

Лямбда AST · строки 979–988

```
978 Захват лямбды — [this]
980 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
981 Записывает в Terminal->Session значение FakeSession
983 Объявляет — const FGeometry Geometry = MakeGeometry();
984 Объявляет — const FReply Reply = Terminal->OnKeyDown(Geometry, MakeKeyEvent(EKeys::Gamepad_FaceButton_Bottom, false, true));
986 Вызывает TestTrue(TEXT("reply is handled"), Reply.IsEventHandled())
987 Вызывает TestEqual(TEXT("no bytes written"), FakeSession->WrittenBytes.Num(), 0)
```

<a id="sym-330088"></a>

## END_DEFINE_SPEC::__anona970d0db5002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 992 · function

```
END_DEFINE_SPEC::__anona970d0db5002()
```

Лямбда AST · строки 992–1103

```
991 Захват лямбды — [this]
993 Вызывает Describe("HandleShiftArrowSelection", [this]() { It("should handle Shift+Up by starting a selection at the cursor", [this]() { TestFalse(TEXT("no selection initially"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true)); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("selection started"), Terminal->bHasSelection); }); It("should decline non-arrow keys", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::A, /*bShift*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline when Ctrl is also held", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true, /*bCtrl*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); })
1018 Вызывает Describe("HandleCopyShortcut", [this]() { It("should copy the selection and clear it when the copy modifier is held", [this]() { WriteText(TEXT("World")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); FString ClipboardText; FPlatformApplicationMisc::ClipboardPaste(ClipboardText); TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("World"))); }); It("should decline without a selection so the translator can send ETX", [this]() { TestFalse(TEXT("no selection"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline when the copy modifier is not held", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline for keys other than C", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); })
1061 Вызывает Describe("HandlePasteShortcut", [this]() { It("should write clipboard contents to the session when the paste modifier is held", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; FPlatformApplicationMisc::ClipboardCopy(TEXT("paste me")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("some bytes written"), FakeSession->WrittenBytes.Num() > 0); }); It("should wrap the paste in bracketed-paste markers when enabled", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; Terminal->Parser.bBracketedPaste = true; FPlatformApplicationMisc::ClipboardCopy(TEXT("x")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); const TArray<uint8> Expected = { 0x1B, '[', '2', '0', '0', '~', 'x', 0x1B, '[', '2', '0', '1', '~' }; TestEqual(TEXT("byte sequence"), FakeSession->WrittenBytes, Expected); }); It("should decline when the paste modifier is not held", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); It("should decline for keys other than V", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); }); })
```

<a id="sym-330089"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 994 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102()
```

Лямбда AST · строки 994–1016

```
993 Захват лямбды — [this]
995 Вызывает It("should handle Shift+Up by starting a selection at the cursor", [this]() { TestFalse(TEXT("no selection initially"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true)); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("selection started"), Terminal->bHasSelection); })
1005 Вызывает It("should decline non-arrow keys", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::A, /*bShift*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
1011 Вызывает It("should decline when Ctrl is also held", [this]() { const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true, /*bCtrl*/ true)); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
```

<a id="sym-330090"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 996 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5202()
```

Лямбда AST · строки 996–1003

```
995 Захват лямбды — [this]
997 Вызывает TestFalse(TEXT("no selection initially"), Terminal->bHasSelection)
999 Объявляет — const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true));
1001 Вызывает TestTrue(TEXT("reply set"), Reply.IsSet())
1002 Вызывает TestTrue(TEXT("selection started"), Terminal->bHasSelection)
```

<a id="sym-330091"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1006 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5302()
```

Лямбда AST · строки 1006–1009

```
1005 Захват лямбды — [this]
1007 Объявляет — const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::A, /*bShift*/ true));
1008 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330092"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1012 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5102::__anona970d0db5402()
```

Лямбда AST · строки 1012–1015

```
1011 Захват лямбды — [this]
1013 Объявляет — const TOptional<FReply> Reply = Terminal->HandleShiftArrowSelection(MakeKeyEvent(EKeys::Up, /*bShift*/ true, /*bCtrl*/ true));
1014 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330093"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1019 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502()
```

Лямбда AST · строки 1019–1059

```
1018 Захват лямбды — [this]
1020 Вызывает It("should copy the selection and clear it when the copy modifier is held", [this]() { WriteText(TEXT("World")); const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0); Terminal->SelectionAnchor = FIntPoint(0, AbsoluteRow); Terminal->SelectionActive = FIntPoint(4, AbsoluteRow); Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestFalse(TEXT("selection cleared"), Terminal->bHasSelection); FString ClipboardText; FPlatformApplicationMisc::ClipboardPaste(ClipboardText); TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("World"))); })
1038 Вызывает It("should decline without a selection so the translator can send ETX", [this]() { TestFalse(TEXT("no selection"), Terminal->bHasSelection); const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
1046 Вызывает It("should decline when the copy modifier is not held", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
1053 Вызывает It("should decline for keys other than C", [this]() { Terminal->bHasSelection = true; const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
```

<a id="sym-330094"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1021 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5602()
```

Лямбда AST · строки 1021–1036

```
1020 Захват лямбды — [this]
1022 Вызывает WriteText(TEXT("World"))
1023 Объявляет — const int32 AbsoluteRow = Terminal->Buffer.GetAbsoluteRow(0, 0);
1024 Записывает в Terminal->SelectionAnchor значение FIntPoint(0, AbsoluteRow)
1025 Записывает в Terminal->SelectionActive значение FIntPoint(4, AbsoluteRow)
1026 Записывает в Terminal->bHasSelection значение true
1028 Объявляет — const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true);
1030 Вызывает TestTrue(TEXT("reply set"), Reply.IsSet())
1031 Вызывает TestFalse(TEXT("selection cleared"), Terminal->bHasSelection)
1033 Объявляет — FString ClipboardText;
1034 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1035 Вызывает TestEqual(TEXT("clipboard roundtrip"), ClipboardText, FString(TEXT("World")))
```

<a id="sym-330095"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1039 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5702()
```

Лямбда AST · строки 1039–1044

```
1038 Захват лямбды — [this]
1040 Вызывает TestFalse(TEXT("no selection"), Terminal->bHasSelection)
1042 Объявляет — const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true);
1043 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330096"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1047 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5802()
```

Лямбда AST · строки 1047–1051

```
1046 Захват лямбды — [this]
1048 Записывает в Terminal->bHasSelection значение true
1049 Объявляет — const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ false);
1050 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330097"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1054 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5502::__anona970d0db5902()
```

Лямбда AST · строки 1054–1058

```
1053 Захват лямбды — [this]
1055 Записывает в Terminal->bHasSelection значение true
1056 Объявляет — const TOptional<FReply> Reply = Terminal->HandleCopyShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true);
1057 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330098"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1062 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02()
```

Лямбда AST · строки 1062–1102

```
1061 Захват лямбды — [this]
1063 Вызывает It("should write clipboard contents to the session when the paste modifier is held", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; FPlatformApplicationMisc::ClipboardCopy(TEXT("paste me")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); TestTrue(TEXT("some bytes written"), FakeSession->WrittenBytes.Num() > 0); })
1076 Вызывает It("should wrap the paste in bracketed-paste markers when enabled", [this]() { const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>(); Terminal->Session = FakeSession; Terminal->Parser.bBracketedPaste = true; FPlatformApplicationMisc::ClipboardCopy(TEXT("x")); const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true); TestTrue(TEXT("reply set"), Reply.IsSet()); const TArray<uint8> Expected = { 0x1B, '[', '2', '0', '0', '~', 'x', 0x1B, '[', '2', '0', '1', '~' }; TestEqual(TEXT("byte sequence"), FakeSession->WrittenBytes, Expected); })
1091 Вызывает It("should decline when the paste modifier is not held", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ false); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
1097 Вызывает It("should decline for keys other than V", [this]() { const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true); TestFalse(TEXT("reply unset"), Reply.IsSet()); })
```

<a id="sym-330099"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1064 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5b02()
```

Лямбда AST · строки 1064–1074

```
1063 Захват лямбды — [this]
1065 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
1066 Записывает в Terminal->Session значение FakeSession
1068 Вызывает FPlatformApplicationMisc::ClipboardCopy(TEXT("paste me"))
1070 Объявляет — const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true);
1072 Вызывает TestTrue(TEXT("reply set"), Reply.IsSet())
1073 Вызывает TestTrue(TEXT("some bytes written"), FakeSession->WrittenBytes.Num() > 0)
```

<a id="sym-330100"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1077 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5c02()
```

Лямбда AST · строки 1077–1089

```
1076 Захват лямбды — [this]
1078 Объявляет — const TSharedRef<FFakeTerminalSession> FakeSession = MakeShared<FFakeTerminalSession>();
1079 Записывает в Terminal->Session значение FakeSession
1080 Записывает в Terminal->Parser.bBracketedPaste значение true
1082 Вызывает FPlatformApplicationMisc::ClipboardCopy(TEXT("x"))
1084 Объявляет — const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ true);
1086 Вызывает TestTrue(TEXT("reply set"), Reply.IsSet())
1087 Объявляет — const TArray<uint8> Expected = { 0x1B, '[', '2', '0', '0', '~', 'x', 0x1B, '[', '2', '0', '1', '~' };
1088 Вызывает TestEqual(TEXT("byte sequence"), FakeSession->WrittenBytes, Expected)
```

<a id="sym-330101"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1092 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5d02()
```

Лямбда AST · строки 1092–1095

```
1091 Захват лямбды — [this]
1093 Объявляет — const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::V), /*bCopyPasteModifier*/ false);
1094 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330102"></a>

## END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1098 · function

```
END_DEFINE_SPEC::__anona970d0db5002::__anona970d0db5a02::__anona970d0db5e02()
```

Лямбда AST · строки 1098–1101

```
1097 Захват лямбды — [this]
1099 Объявляет — const TOptional<FReply> Reply = Terminal->HandlePasteShortcut(MakeKeyEvent(EKeys::C), /*bCopyPasteModifier*/ true);
1100 Вызывает TestFalse(TEXT("reply unset"), Reply.IsSet())
```

<a id="sym-330103"></a>

## END_DEFINE_SPEC::__anona970d0db5f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1110 · function

```
END_DEFINE_SPEC::__anona970d0db5f02()
```

Лямбда AST · строки 1110–1169

```
1109 Захват лямбды — [this]
1111 Вызывает It("should include the constructed terminal", [this]() { const TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances(); TestTrue(TEXT("registry contains the BeforeEach-constructed terminal"), Instances.ContainsByPredicate( [this](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == Terminal.Get(); })); })
1118 Вызывает It("should drop entries for destroyed terminals", [this]() { TSharedPtr<STerminal> Extra = SNew(STerminal); STerminal* ExtraRaw = Extra.Get(); TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances(); TestTrue(TEXT("extra terminal registered"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; })); Extra.Reset(); Instances = STerminal::GetAllInstances(); TestFalse(TEXT("extra terminal pruned after destruction"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; })); })
1134 Вызывает It("should report fresh output as recent activity", [this]() { InitializeMinimalTerminal(); const double Now = FApp::GetCurrentTime(); Terminal->LastOutputTime = Now; constexpr double Window = 5.0; const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestTrue(TEXT("zero-silence terminal counts as active"), bActive); })
1146 Вызывает It("should report stale output as idle", [this]() { InitializeMinimalTerminal(); const double Now = FApp::GetCurrentTime(); constexpr double Window = 5.0; Terminal->LastOutputTime = Now - (Window + 1.0); const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestFalse(TEXT("terminal silent past the window is idle"), bActive); })
1158 Вызывает It("should report a terminal that has never produced output as idle", [this]() { InitializeMinimalTerminal(); Terminal->LastOutputTime = 0.0; const double Now = FApp::GetCurrentTime(); constexpr double Window = 5.0; const double LastOutputTime = Terminal->GetLastOutputTime(); const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window; TestFalse(TEXT("zero LastOutputTime never counts as active"), bActive); })
```

<a id="sym-330104"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1112 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6002()
```

Лямбда AST · строки 1112–1116

```
1111 Захват лямбды — [this]
1113 Объявляет — const TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances();
1114 Вызывает TestTrue(TEXT("registry contains the BeforeEach-constructed terminal"), Instances.ContainsByPredicate( [this](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == Terminal.Get(); }))
```

<a id="sym-330105"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6002::__anona970d0db6102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1115 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6002::__anona970d0db6102(const TSharedRef<STerminal>& Entry)
```

Лямбда AST · строки 1115–1115

```
1115 Захват лямбды — [this]
1115 Возвращает &Entry.Get() == Terminal.Get()
```

<a id="sym-330106"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1119 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202()
```

Лямбда AST · строки 1119–1132

```
1118 Захват лямбды — [this]
1120 Объявляет — TSharedPtr<STerminal> Extra = SNew(STerminal);
1121 Объявляет — STerminal* ExtraRaw = Extra.Get();
1123 Объявляет — TArray<TSharedRef<STerminal>> Instances = STerminal::GetAllInstances();
1124 Вызывает TestTrue(TEXT("extra terminal registered"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; }))
1127 Вызывает Extra.Reset()
1129 Записывает в Instances значение STerminal::GetAllInstances()
1130 Вызывает TestFalse(TEXT("extra terminal pruned after destruction"), Instances.ContainsByPredicate( [ExtraRaw](const TSharedRef<STerminal>& Entry) { return &Entry.Get() == ExtraRaw; }))
```

<a id="sym-330107"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202::__anona970d0db6302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1125 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202::__anona970d0db6302(const TSharedRef<STerminal>& Entry)
```

Лямбда AST · строки 1125–1125

```
1125 Захват лямбды — [ExtraRaw]
1125 Возвращает &Entry.Get() == ExtraRaw
```

<a id="sym-330108"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202::__anona970d0db6402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1131 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6202::__anona970d0db6402(const TSharedRef<STerminal>& Entry)
```

Лямбда AST · строки 1131–1131

```
1131 Захват лямбды — [ExtraRaw]
1131 Возвращает &Entry.Get() == ExtraRaw
```

<a id="sym-330109"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1135 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6502()
```

Лямбда AST · строки 1135–1144

```
1134 Захват лямбды — [this]
1136 Вызывает InitializeMinimalTerminal()
1137 Объявляет — const double Now = FApp::GetCurrentTime();
1138 Записывает в Terminal->LastOutputTime значение Now
1140 Объявляет — constexpr double Window = 5.0;
1141 Объявляет — const double LastOutputTime = Terminal->GetLastOutputTime();
1142 Объявляет — const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window;
1143 Вызывает TestTrue(TEXT("zero-silence terminal counts as active"), bActive)
```

<a id="sym-330110"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1147 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6602()
```

Лямбда AST · строки 1147–1156

```
1146 Захват лямбды — [this]
1148 Вызывает InitializeMinimalTerminal()
1149 Объявляет — const double Now = FApp::GetCurrentTime();
1150 Объявляет — constexpr double Window = 5.0;
1151 Записывает в Terminal->LastOutputTime значение Now - (Window + 1.0)
1153 Объявляет — const double LastOutputTime = Terminal->GetLastOutputTime();
1154 Объявляет — const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window;
1155 Вызывает TestFalse(TEXT("terminal silent past the window is idle"), bActive)
```

<a id="sym-330111"></a>

## END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 1159 · function

```
END_DEFINE_SPEC::__anona970d0db5f02::__anona970d0db6702()
```

Лямбда AST · строки 1159–1168

```
1158 Захват лямбды — [this]
1160 Вызывает InitializeMinimalTerminal()
1161 Записывает в Terminal->LastOutputTime значение 0.0
1163 Объявляет — const double Now = FApp::GetCurrentTime();
1164 Объявляет — constexpr double Window = 5.0;
1165 Объявляет — const double LastOutputTime = Terminal->GetLastOutputTime();
1166 Объявляет — const bool bActive = LastOutputTime > 0.0 && (Now - LastOutputTime) < Window;
1167 Вызывает TestFalse(TEXT("zero LastOutputTime never counts as active"), bActive)
```

<a id="sym-330112"></a>

## MakeTranslatorKeyEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 17 · function

```
FKeyEvent MakeTranslatorKeyEvent(FKey Key,bool bShift=false,bool bCtrl=false,bool bAlt=false)
```

AST · строки 17–22

```
20 Объявляет — const FModifierKeysState Modifiers(bShift, false, bCtrl, false, bAlt, false, false, false, false);
21 Возвращает FKeyEvent(Key, Modifiers, 0, false, 0, 0)
```

<a id="sym-330113"></a>

## MakeAltGrKeyEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 25 · function

```
FKeyEvent MakeAltGrKeyEvent(FKey Key)
```

AST · строки 25–34

```
27 Объявляет — const FModifierKeysState Modifiers( /*LeftShift*/ false, /*RightShift*/ false, /*LeftCtrl*/ true, /*RightCtrl*/ false, /*LeftAlt*/ false, /*RightAlt*/ true, /*LeftCmd*/ false, /*RightCmd*/ false, /*CapsLock*/ false);
33 Возвращает FKeyEvent(Key, Modifiers, 0, false, 0, 0)
```

<a id="sym-330114"></a>

## BytesToHex

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 37 · function

```
FString BytesToHex(const TArray<uint8> & Bytes)
```

AST · строки 37–49

```
39 Объявляет — FString Result;
40 Перебор — for (const uint8 Byte : Bytes)
42   Если (!Result.IsEmpty())
44     Вызывает Result.AppendChar(TEXT(' '))
46   Обновляет Result операцией += с FString::Printf(TEXT("%02X"), Byte)
48 Возвращает Result
```

<a id="sym-330115"></a>

## Translate

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 51 · function

```
TArray<uint8> Translate(const FKeyEvent & KeyEvent,bool bApplicationCursorKeys=false)
```

AST · строки 51–56

```
53 Объявляет — UE::Terminal::FKeyTranslationOptions Options;
54 Записывает в Options.bApplicationCursorKeys значение bApplicationCursorKeys
55 Возвращает UE::Terminal::TranslateKeyToBytes(KeyEvent, Options)
```

<a id="sym-330116"></a>

## ExpectBytes

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 63 · function

```
BEGIN_DEFINE_SPEC (FTerminalKeyTranslatorSpec,"Terminal.KeyTranslator",EAutomationTestFlags::ProductFilter|EAutomationTestFlags_ApplicationContextMask)void ExpectBytes(const TArray<uint8> & Actual,const TArray<uint8> & Expected,const FString & Label)
```

AST · строки 63–66

```
65 Вызывает TestEqual(*FString::Printf(TEXT("%s (hex)"), *Label), BytesToHex(Actual), BytesToHex(Expected))
```

<a id="sym-330117"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 68 · function

```
END_DEFINE_SPEC(FTerminalKeyTranslatorSpec)
```

Границы Ctags · строки 68–268

```
72 Вызывает Describe("Ctrl + letter", [this]() { It("should produce 0x01..0x1A for every letter", [this]() { // EKeys::A..Z are registered with single-character uppercase names. const FKey Letters[] = { EKeys::A, EKeys::B, EKeys::C, EKeys::D, EKeys::E, EKeys::F, EKeys::G, EKeys::H, EKeys::I, EKeys::J, EKeys::K, EKeys::L, EKeys::M, EKeys::N, EKeys::O, EKeys::P, EKeys::Q, EKeys::R, EKeys::S, EKeys::T, EKeys::U, EKeys::V, EKeys::W, EKeys::X, EKeys::Y, EKeys::Z }; for (int32 Index = 0; Index < UE_ARRAY_COUNT(Letters); ++Index) { const FKeyEvent Event = MakeTranslatorKeyEvent(Letters[Index], /*bShift*/ false, /*bCtrl*/ true); const uint8 Expected = static_cast<uint8>(Index + 1); // A->1, B->2, ..., Z->26 ExpectBytes(Translate(Event), { Expected }, FString::Printf(TEXT("Ctrl+%s"), *Letters[Index].ToString())); } }); It("should produce 0x0F for Ctrl+O specifically (the originally reported regression)", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::O, false, true)), { 0x0F }, TEXT("Ctrl+O")); }); })
97 Вызывает Describe("Ctrl + symbol", [this]() { It("should map Space/[/\\/]/ / ? to their control bytes", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::SpaceBar, false, true)), { 0x00 }, TEXT("Ctrl+Space")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftBracket, false, true)), { 0x1B }, TEXT("Ctrl+[")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Backslash, false, true)), { 0x1C }, TEXT("Ctrl+\\")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::RightBracket, false, true)),{ 0x1D }, TEXT("Ctrl+]")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, false, true)), { 0x1F }, TEXT("Ctrl+/")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, true, true)), { 0x7F }, TEXT("Ctrl+?")); }); })
110 Вызывает Describe("Named keys", [this]() { It("should map Enter / Tab / Escape / BackSpace unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Enter)), { 0x0D }, TEXT("Enter")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab)), { 0x09 }, TEXT("Tab")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Escape)), { 0x1B }, TEXT("Escape")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace)), { 0x7F }, TEXT("BackSpace")); }); It("should send CSI Z for Shift+Tab", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab, true)), { 0x1B, '[', 'Z' }, TEXT("Shift+Tab")); }); It("should send BS (0x08) for Ctrl+BackSpace and ESC DEL for Alt+BackSpace", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, true)), { 0x08 }, TEXT("Ctrl+BackSpace")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, false, true)), { 0x1B, 0x7F }, TEXT("Alt+BackSpace")); }); })
132 Вызывает Describe("Arrows", [this]() { It("should send ANSI CSI sequences in non-application mode", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up)), { 0x1B, '[', 'A' }, TEXT("Up")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down)), { 0x1B, '[', 'B' }, TEXT("Down")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right)), { 0x1B, '[', 'C' }, TEXT("Right")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left)), { 0x1B, '[', 'D' }, TEXT("Left")); }); It("should send SS3 sequences in application cursor mode", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up), true), { 0x1B, 'O', 'A' }, TEXT("Up (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down), true), { 0x1B, 'O', 'B' }, TEXT("Down (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right), true), { 0x1B, 'O', 'C' }, TEXT("Right (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left), true), { 0x1B, 'O', 'D' }, TEXT("Left (app)")); }); It("should send CSI with modifier parameter for modified arrows regardless of app mode", [this]() { // Ctrl+Left: modifier = 1 + 4 = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true)), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true), true), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left (app)")); // Shift+Right: modifier = 1 + 1 = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right, true)), { 0x1B, '[', '1', ';', '2', 'C' }, TEXT("Shift+Right")); // Alt+Up: modifier = 1 + 2 = 3. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up, false, false, true)), { 0x1B, '[', '1', ';', '3', 'A' }, TEXT("Alt+Up")); // Ctrl+Shift+Alt+Down: modifier = 1 + 1 + 2 + 4 = 8. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down, true, true, true)), { 0x1B, '[', '1', ';', '8', 'B' }, TEXT("Ctrl+Shift+Alt+Down")); }); })
164 Вызывает Describe("Home / End / Insert / Delete / PageUp / PageDown", [this]() { It("should send their canonical sequences unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home)), { 0x1B, '[', 'H' }, TEXT("Home")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End)), { 0x1B, '[', 'F' }, TEXT("End")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert)), { 0x1B, '[', '2', '~' }, TEXT("Insert")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete)), { 0x1B, '[', '3', '~' }, TEXT("Delete")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp)), { 0x1B, '[', '5', '~' }, TEXT("PageUp")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageDown)), { 0x1B, '[', '6', '~' }, TEXT("PageDown")); }); It("should honor DECCKM for Home and End but not for tilde-terminated keys", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home), true), { 0x1B, 'O', 'H' }, TEXT("Home (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End), true), { 0x1B, 'O', 'F' }, TEXT("End (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert), true), { 0x1B, '[', '2', '~' }, TEXT("Insert (app unchanged)")); }); It("should encode modifier parameters", [this]() { // Ctrl+Home: modifier = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home, false, true)), { 0x1B, '[', '1', ';', '5', 'H' }, TEXT("Ctrl+Home")); // Shift+End: modifier = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End, true)), { 0x1B, '[', '1', ';', '2', 'F' }, TEXT("Shift+End")); // Ctrl+Delete: modifier = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete, false, true)), { 0x1B, '[', '3', ';', '5', '~' }, TEXT("Ctrl+Delete")); // Shift+PageUp: modifier = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp, true)), { 0x1B, '[', '5', ';', '2', '~' }, TEXT("Shift+PageUp")); }); })
196 Вызывает Describe("Function keys", [this]() { It("should send SS3 sequences for F1..F4 unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1)), { 0x1B, 'O', 'P' }, TEXT("F1")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F2)), { 0x1B, 'O', 'Q' }, TEXT("F2")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F3)), { 0x1B, 'O', 'R' }, TEXT("F3")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F4)), { 0x1B, 'O', 'S' }, TEXT("F4")); }); It("should send tilde-terminated sequences for F5..F12 unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5)), { 0x1B, '[', '1', '5', '~' }, TEXT("F5")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F6)), { 0x1B, '[', '1', '7', '~' }, TEXT("F6")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F7)), { 0x1B, '[', '1', '8', '~' }, TEXT("F7")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F8)), { 0x1B, '[', '1', '9', '~' }, TEXT("F8")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F9)), { 0x1B, '[', '2', '0', '~' }, TEXT("F9")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F10)), { 0x1B, '[', '2', '1', '~' }, TEXT("F10")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F11)), { 0x1B, '[', '2', '3', '~' }, TEXT("F11")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F12)), { 0x1B, '[', '2', '4', '~' }, TEXT("F12")); }); It("should encode modifier parameters for both F-key branches", [this]() { // Ctrl+F1 (F1..F4 branch): ESC [ 1 ; 5 P ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1, false, true)), { 0x1B, '[', '1', ';', '5', 'P' }, TEXT("Ctrl+F1")); // Ctrl+F5 (F5..F12 branch): ESC [ 15 ; 5 ~ ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5, false, true)), { 0x1B, '[', '1', '5', ';', '5', '~' }, TEXT("Ctrl+F5")); }); })
227 Вызывает Describe("Alt meta", [this]() { It("should prefix ESC and emit the lowercase letter for Alt+letter", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, false, true)), { 0x1B, 'f' }, TEXT("Alt+F")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::B, false, false, true)), { 0x1B, 'b' }, TEXT("Alt+B")); }); It("should prefix ESC on top of the Ctrl-folded byte for Ctrl+Alt+letter", [this]() { // Ctrl+Alt+F -> ESC 0x06. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, true, true)), { 0x1B, 0x06 }, TEXT("Ctrl+Alt+F")); }); It("should treat Windows AltGr (LeftCtrl + RightAlt) as neither Ctrl nor Alt", [this]() { // AltGr+F must fall through to OnKeyChar; translator returns empty. ExpectBytes(Translate(MakeAltGrKeyEvent(EKeys::F)), {}, TEXT("AltGr+F")); }); })
248 Вызывает Describe("Modifier-only and unmapped", [this]() { It("should return empty for pure modifier presses", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftShift, true)), {}, TEXT("LeftShift alone")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftControl, false, true)), {}, TEXT("LeftControl alone")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftAlt, false, false, true)), {}, TEXT("LeftAlt alone")); }); It("should return empty for unmodified printable keys (they belong to OnKeyChar)", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F)), {}, TEXT("Unmodified F")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, true)), {}, TEXT("Shift+F")); }); It("should return empty for gamepad or other unmapped keys", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Gamepad_FaceButton_Bottom)), {}, TEXT("Gamepad face button")); }); })
```

<a id="sym-330118"></a>

## END_DEFINE_SPEC::__anonc30543fb0102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anonc30543fb0102()
```

Лямбда AST · строки 73–95

```
72 Захват лямбды — [this]
74 Вызывает It("should produce 0x01..0x1A for every letter", [this]() { // EKeys::A..Z are registered with single-character uppercase names. const FKey Letters[] = { EKeys::A, EKeys::B, EKeys::C, EKeys::D, EKeys::E, EKeys::F, EKeys::G, EKeys::H, EKeys::I, EKeys::J, EKeys::K, EKeys::L, EKeys::M, EKeys::N, EKeys::O, EKeys::P, EKeys::Q, EKeys::R, EKeys::S, EKeys::T, EKeys::U, EKeys::V, EKeys::W, EKeys::X, EKeys::Y, EKeys::Z }; for (int32 Index = 0; Index < UE_ARRAY_COUNT(Letters); ++Index) { const FKeyEvent Event = MakeTranslatorKeyEvent(Letters[Index], /*bShift*/ false, /*bCtrl*/ true); const uint8 Expected = static_cast<uint8>(Index + 1); // A->1, B->2, ..., Z->26 ExpectBytes(Translate(Event), { Expected }, FString::Printf(TEXT("Ctrl+%s"), *Letters[Index].ToString())); } })
91 Вызывает It("should produce 0x0F for Ctrl+O specifically (the originally reported regression)", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::O, false, true)), { 0x0F }, TEXT("Ctrl+O")); })
```

<a id="sym-330119"></a>

## END_DEFINE_SPEC::__anonc30543fb0102::__anonc30543fb0202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anonc30543fb0102::__anonc30543fb0202()
```

Лямбда AST · строки 75–89

```
74 Захват лямбды — [this]
77 Объявляет — const FKey Letters[] = { EKeys::A, EKeys::B, EKeys::C, EKeys::D, EKeys::E, EKeys::F, EKeys::G, EKeys::H, EKeys::I, EKeys::J, EKeys::K, EKeys::L, EKeys::M, EKeys::N, EKeys::O, EKeys::P, EKeys::Q, EKeys::R, EKeys::S, EKeys::T, EKeys::U, EKeys::V, EKeys::W, EKeys::X, EKeys::Y, EKeys::Z };
82 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(Letters); ++Index)
84   Объявляет — const FKeyEvent Event = MakeTranslatorKeyEvent(Letters[Index], /*bShift*/ false, /*bCtrl*/ true);
85   Объявляет — const uint8 Expected = static_cast<uint8>(Index + 1);
86   Вызывает ExpectBytes(Translate(Event), { Expected }, FString::Printf(TEXT("Ctrl+%s"), *Letters[Index].ToString()))
```

<a id="sym-330120"></a>

## END_DEFINE_SPEC::__anonc30543fb0102::__anonc30543fb0302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anonc30543fb0102::__anonc30543fb0302()
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [this]
93 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::O, false, true)), { 0x0F }, TEXT("Ctrl+O"))
```

<a id="sym-330121"></a>

## END_DEFINE_SPEC::__anonc30543fb0402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 98 · function

```
END_DEFINE_SPEC::__anonc30543fb0402()
```

Лямбда AST · строки 98–108

```
97 Захват лямбды — [this]
99 Вызывает It("should map Space/[/\\/]/ / ? to their control bytes", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::SpaceBar, false, true)), { 0x00 }, TEXT("Ctrl+Space")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftBracket, false, true)), { 0x1B }, TEXT("Ctrl+[")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Backslash, false, true)), { 0x1C }, TEXT("Ctrl+\\")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::RightBracket, false, true)),{ 0x1D }, TEXT("Ctrl+]")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, false, true)), { 0x1F }, TEXT("Ctrl+/")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, true, true)), { 0x7F }, TEXT("Ctrl+?")); })
```

<a id="sym-330122"></a>

## END_DEFINE_SPEC::__anonc30543fb0402::__anonc30543fb0502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anonc30543fb0402::__anonc30543fb0502()
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [this]
101 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::SpaceBar, false, true)), { 0x00 }, TEXT("Ctrl+Space"))
102 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftBracket, false, true)), { 0x1B }, TEXT("Ctrl+["))
103 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Backslash, false, true)), { 0x1C }, TEXT("Ctrl+\\"))
104 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::RightBracket, false, true)),{ 0x1D }, TEXT("Ctrl+]"))
105 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, false, true)), { 0x1F }, TEXT("Ctrl+/"))
106 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Slash, true, true)), { 0x7F }, TEXT("Ctrl+?"))
```

<a id="sym-330123"></a>

## END_DEFINE_SPEC::__anonc30543fb0602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anonc30543fb0602()
```

Лямбда AST · строки 111–130

```
110 Захват лямбды — [this]
112 Вызывает It("should map Enter / Tab / Escape / BackSpace unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Enter)), { 0x0D }, TEXT("Enter")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab)), { 0x09 }, TEXT("Tab")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Escape)), { 0x1B }, TEXT("Escape")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace)), { 0x7F }, TEXT("BackSpace")); })
120 Вызывает It("should send CSI Z for Shift+Tab", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab, true)), { 0x1B, '[', 'Z' }, TEXT("Shift+Tab")); })
125 Вызывает It("should send BS (0x08) for Ctrl+BackSpace and ESC DEL for Alt+BackSpace", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, true)), { 0x08 }, TEXT("Ctrl+BackSpace")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, false, true)), { 0x1B, 0x7F }, TEXT("Alt+BackSpace")); })
```

<a id="sym-330124"></a>

## END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0702()
```

Лямбда AST · строки 113–118

```
112 Захват лямбды — [this]
114 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Enter)), { 0x0D }, TEXT("Enter"))
115 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab)), { 0x09 }, TEXT("Tab"))
116 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Escape)), { 0x1B }, TEXT("Escape"))
117 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace)), { 0x7F }, TEXT("BackSpace"))
```

<a id="sym-330125"></a>

## END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0802()
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [this]
122 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Tab, true)), { 0x1B, '[', 'Z' }, TEXT("Shift+Tab"))
```

<a id="sym-330126"></a>

## END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anonc30543fb0602::__anonc30543fb0902()
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [this]
127 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, true)), { 0x08 }, TEXT("Ctrl+BackSpace"))
128 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::BackSpace, false, false, true)), { 0x1B, 0x7F }, TEXT("Alt+BackSpace"))
```

<a id="sym-330127"></a>

## END_DEFINE_SPEC::__anonc30543fb0a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 133 · function

```
END_DEFINE_SPEC::__anonc30543fb0a02()
```

Лямбда AST · строки 133–162

```
132 Захват лямбды — [this]
134 Вызывает It("should send ANSI CSI sequences in non-application mode", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up)), { 0x1B, '[', 'A' }, TEXT("Up")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down)), { 0x1B, '[', 'B' }, TEXT("Down")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right)), { 0x1B, '[', 'C' }, TEXT("Right")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left)), { 0x1B, '[', 'D' }, TEXT("Left")); })
142 Вызывает It("should send SS3 sequences in application cursor mode", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up), true), { 0x1B, 'O', 'A' }, TEXT("Up (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down), true), { 0x1B, 'O', 'B' }, TEXT("Down (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right), true), { 0x1B, 'O', 'C' }, TEXT("Right (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left), true), { 0x1B, 'O', 'D' }, TEXT("Left (app)")); })
150 Вызывает It("should send CSI with modifier parameter for modified arrows regardless of app mode", [this]() { // Ctrl+Left: modifier = 1 + 4 = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true)), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true), true), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left (app)")); // Shift+Right: modifier = 1 + 1 = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right, true)), { 0x1B, '[', '1', ';', '2', 'C' }, TEXT("Shift+Right")); // Alt+Up: modifier = 1 + 2 = 3. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up, false, false, true)), { 0x1B, '[', '1', ';', '3', 'A' }, TEXT("Alt+Up")); // Ctrl+Shift+Alt+Down: modifier = 1 + 1 + 2 + 4 = 8. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down, true, true, true)), { 0x1B, '[', '1', ';', '8', 'B' }, TEXT("Ctrl+Shift+Alt+Down")); })
```

<a id="sym-330128"></a>

## END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0b02()
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [this]
136 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up)), { 0x1B, '[', 'A' }, TEXT("Up"))
137 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down)), { 0x1B, '[', 'B' }, TEXT("Down"))
138 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right)), { 0x1B, '[', 'C' }, TEXT("Right"))
139 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left)), { 0x1B, '[', 'D' }, TEXT("Left"))
```

<a id="sym-330129"></a>

## END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 143 · function

```
END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0c02()
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [this]
144 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up), true), { 0x1B, 'O', 'A' }, TEXT("Up (app)"))
145 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down), true), { 0x1B, 'O', 'B' }, TEXT("Down (app)"))
146 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right), true), { 0x1B, 'O', 'C' }, TEXT("Right (app)"))
147 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left), true), { 0x1B, 'O', 'D' }, TEXT("Left (app)"))
```

<a id="sym-330130"></a>

## END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 151 · function

```
END_DEFINE_SPEC::__anonc30543fb0a02::__anonc30543fb0d02()
```

Лямбда AST · строки 151–161

```
150 Захват лямбды — [this]
153 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true)), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left"))
154 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Left, false, true), true), { 0x1B, '[', '1', ';', '5', 'D' }, TEXT("Ctrl+Left (app)"))
156 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Right, true)), { 0x1B, '[', '1', ';', '2', 'C' }, TEXT("Shift+Right"))
158 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Up, false, false, true)), { 0x1B, '[', '1', ';', '3', 'A' }, TEXT("Alt+Up"))
160 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Down, true, true, true)), { 0x1B, '[', '1', ';', '8', 'B' }, TEXT("Ctrl+Shift+Alt+Down"))
```

<a id="sym-330131"></a>

## END_DEFINE_SPEC::__anonc30543fb0e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anonc30543fb0e02()
```

Лямбда AST · строки 165–194

```
164 Захват лямбды — [this]
166 Вызывает It("should send their canonical sequences unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home)), { 0x1B, '[', 'H' }, TEXT("Home")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End)), { 0x1B, '[', 'F' }, TEXT("End")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert)), { 0x1B, '[', '2', '~' }, TEXT("Insert")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete)), { 0x1B, '[', '3', '~' }, TEXT("Delete")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp)), { 0x1B, '[', '5', '~' }, TEXT("PageUp")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageDown)), { 0x1B, '[', '6', '~' }, TEXT("PageDown")); })
176 Вызывает It("should honor DECCKM for Home and End but not for tilde-terminated keys", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home), true), { 0x1B, 'O', 'H' }, TEXT("Home (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End), true), { 0x1B, 'O', 'F' }, TEXT("End (app)")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert), true), { 0x1B, '[', '2', '~' }, TEXT("Insert (app unchanged)")); })
183 Вызывает It("should encode modifier parameters", [this]() { // Ctrl+Home: modifier = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home, false, true)), { 0x1B, '[', '1', ';', '5', 'H' }, TEXT("Ctrl+Home")); // Shift+End: modifier = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End, true)), { 0x1B, '[', '1', ';', '2', 'F' }, TEXT("Shift+End")); // Ctrl+Delete: modifier = 5. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete, false, true)), { 0x1B, '[', '3', ';', '5', '~' }, TEXT("Ctrl+Delete")); // Shift+PageUp: modifier = 2. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp, true)), { 0x1B, '[', '5', ';', '2', '~' }, TEXT("Shift+PageUp")); })
```

<a id="sym-330132"></a>

## END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb0f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb0f02()
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this]
168 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home)), { 0x1B, '[', 'H' }, TEXT("Home"))
169 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End)), { 0x1B, '[', 'F' }, TEXT("End"))
170 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert)), { 0x1B, '[', '2', '~' }, TEXT("Insert"))
171 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete)), { 0x1B, '[', '3', '~' }, TEXT("Delete"))
172 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp)), { 0x1B, '[', '5', '~' }, TEXT("PageUp"))
173 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageDown)), { 0x1B, '[', '6', '~' }, TEXT("PageDown"))
```

<a id="sym-330133"></a>

## END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb1002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 177 · function

```
END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb1002()
```

Лямбда AST · строки 177–181

```
176 Захват лямбды — [this]
178 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home), true), { 0x1B, 'O', 'H' }, TEXT("Home (app)"))
179 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End), true), { 0x1B, 'O', 'F' }, TEXT("End (app)"))
180 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Insert), true), { 0x1B, '[', '2', '~' }, TEXT("Insert (app unchanged)"))
```

<a id="sym-330134"></a>

## END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb1102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anonc30543fb0e02::__anonc30543fb1102()
```

Лямбда AST · строки 184–193

```
183 Захват лямбды — [this]
186 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Home, false, true)), { 0x1B, '[', '1', ';', '5', 'H' }, TEXT("Ctrl+Home"))
188 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::End, true)), { 0x1B, '[', '1', ';', '2', 'F' }, TEXT("Shift+End"))
190 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Delete, false, true)), { 0x1B, '[', '3', ';', '5', '~' }, TEXT("Ctrl+Delete"))
192 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::PageUp, true)), { 0x1B, '[', '5', ';', '2', '~' }, TEXT("Shift+PageUp"))
```

<a id="sym-330135"></a>

## END_DEFINE_SPEC::__anonc30543fb1202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 197 · function

```
END_DEFINE_SPEC::__anonc30543fb1202()
```

Лямбда AST · строки 197–225

```
196 Захват лямбды — [this]
198 Вызывает It("should send SS3 sequences for F1..F4 unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1)), { 0x1B, 'O', 'P' }, TEXT("F1")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F2)), { 0x1B, 'O', 'Q' }, TEXT("F2")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F3)), { 0x1B, 'O', 'R' }, TEXT("F3")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F4)), { 0x1B, 'O', 'S' }, TEXT("F4")); })
206 Вызывает It("should send tilde-terminated sequences for F5..F12 unmodified", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5)), { 0x1B, '[', '1', '5', '~' }, TEXT("F5")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F6)), { 0x1B, '[', '1', '7', '~' }, TEXT("F6")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F7)), { 0x1B, '[', '1', '8', '~' }, TEXT("F7")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F8)), { 0x1B, '[', '1', '9', '~' }, TEXT("F8")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F9)), { 0x1B, '[', '2', '0', '~' }, TEXT("F9")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F10)), { 0x1B, '[', '2', '1', '~' }, TEXT("F10")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F11)), { 0x1B, '[', '2', '3', '~' }, TEXT("F11")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F12)), { 0x1B, '[', '2', '4', '~' }, TEXT("F12")); })
218 Вызывает It("should encode modifier parameters for both F-key branches", [this]() { // Ctrl+F1 (F1..F4 branch): ESC [ 1 ; 5 P ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1, false, true)), { 0x1B, '[', '1', ';', '5', 'P' }, TEXT("Ctrl+F1")); // Ctrl+F5 (F5..F12 branch): ESC [ 15 ; 5 ~ ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5, false, true)), { 0x1B, '[', '1', '5', ';', '5', '~' }, TEXT("Ctrl+F5")); })
```

<a id="sym-330136"></a>

## END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 199 · function

```
END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1302()
```

Лямбда AST · строки 199–204

```
198 Захват лямбды — [this]
200 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1)), { 0x1B, 'O', 'P' }, TEXT("F1"))
201 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F2)), { 0x1B, 'O', 'Q' }, TEXT("F2"))
202 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F3)), { 0x1B, 'O', 'R' }, TEXT("F3"))
203 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F4)), { 0x1B, 'O', 'S' }, TEXT("F4"))
```

<a id="sym-330137"></a>

## END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 207 · function

```
END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1402()
```

Лямбда AST · строки 207–216

```
206 Захват лямбды — [this]
208 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5)), { 0x1B, '[', '1', '5', '~' }, TEXT("F5"))
209 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F6)), { 0x1B, '[', '1', '7', '~' }, TEXT("F6"))
210 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F7)), { 0x1B, '[', '1', '8', '~' }, TEXT("F7"))
211 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F8)), { 0x1B, '[', '1', '9', '~' }, TEXT("F8"))
212 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F9)), { 0x1B, '[', '2', '0', '~' }, TEXT("F9"))
213 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F10)), { 0x1B, '[', '2', '1', '~' }, TEXT("F10"))
214 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F11)), { 0x1B, '[', '2', '3', '~' }, TEXT("F11"))
215 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F12)), { 0x1B, '[', '2', '4', '~' }, TEXT("F12"))
```

<a id="sym-330138"></a>

## END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 219 · function

```
END_DEFINE_SPEC::__anonc30543fb1202::__anonc30543fb1502()
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [this]
221 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F1, false, true)), { 0x1B, '[', '1', ';', '5', 'P' }, TEXT("Ctrl+F1"))
223 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F5, false, true)), { 0x1B, '[', '1', '5', ';', '5', '~' }, TEXT("Ctrl+F5"))
```

<a id="sym-330139"></a>

## END_DEFINE_SPEC::__anonc30543fb1602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 228 · function

```
END_DEFINE_SPEC::__anonc30543fb1602()
```

Лямбда AST · строки 228–246

```
227 Захват лямбды — [this]
229 Вызывает It("should prefix ESC and emit the lowercase letter for Alt+letter", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, false, true)), { 0x1B, 'f' }, TEXT("Alt+F")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::B, false, false, true)), { 0x1B, 'b' }, TEXT("Alt+B")); })
235 Вызывает It("should prefix ESC on top of the Ctrl-folded byte for Ctrl+Alt+letter", [this]() { // Ctrl+Alt+F -> ESC 0x06. ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, true, true)), { 0x1B, 0x06 }, TEXT("Ctrl+Alt+F")); })
241 Вызывает It("should treat Windows AltGr (LeftCtrl + RightAlt) as neither Ctrl nor Alt", [this]() { // AltGr+F must fall through to OnKeyChar; translator returns empty. ExpectBytes(Translate(MakeAltGrKeyEvent(EKeys::F)), {}, TEXT("AltGr+F")); })
```

<a id="sym-330140"></a>

## END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 230 · function

```
END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1702()
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [this]
231 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, false, true)), { 0x1B, 'f' }, TEXT("Alt+F"))
232 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::B, false, false, true)), { 0x1B, 'b' }, TEXT("Alt+B"))
```

<a id="sym-330141"></a>

## END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1802()
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
238 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, false, true, true)), { 0x1B, 0x06 }, TEXT("Ctrl+Alt+F"))
```

<a id="sym-330142"></a>

## END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anonc30543fb1602::__anonc30543fb1902()
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [this]
244 Вызывает ExpectBytes(Translate(MakeAltGrKeyEvent(EKeys::F)), {}, TEXT("AltGr+F"))
```

<a id="sym-330143"></a>

## END_DEFINE_SPEC::__anonc30543fb1a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 249 · function

```
END_DEFINE_SPEC::__anonc30543fb1a02()
```

Лямбда AST · строки 249–267

```
248 Захват лямбды — [this]
250 Вызывает It("should return empty for pure modifier presses", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftShift, true)), {}, TEXT("LeftShift alone")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftControl, false, true)), {}, TEXT("LeftControl alone")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftAlt, false, false, true)), {}, TEXT("LeftAlt alone")); })
257 Вызывает It("should return empty for unmodified printable keys (they belong to OnKeyChar)", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F)), {}, TEXT("Unmodified F")); ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, true)), {}, TEXT("Shift+F")); })
263 Вызывает It("should return empty for gamepad or other unmapped keys", [this]() { ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Gamepad_FaceButton_Bottom)), {}, TEXT("Gamepad face button")); })
```

<a id="sym-330144"></a>

## END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 251 · function

```
END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1b02()
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — [this]
252 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftShift, true)), {}, TEXT("LeftShift alone"))
253 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftControl, false, true)), {}, TEXT("LeftControl alone"))
254 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::LeftAlt, false, false, true)), {}, TEXT("LeftAlt alone"))
```

<a id="sym-330145"></a>

## END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 258 · function

```
END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1c02()
```

Лямбда AST · строки 258–261

```
257 Захват лямбды — [this]
259 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F)), {}, TEXT("Unmodified F"))
260 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::F, true)), {}, TEXT("Shift+F"))
```

<a id="sym-330146"></a>

## END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/TerminalKeyTranslatorTests.cpp, строка 264 · function

```
END_DEFINE_SPEC::__anonc30543fb1a02::__anonc30543fb1d02()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this]
265 Вызывает ExpectBytes(Translate(MakeTranslatorKeyEvent(EKeys::Gamepad_FaceButton_Bottom)), {}, TEXT("Gamepad face button"))
```

<a id="sym-330147"></a>

## ParseBytes

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 13 · function

```
void ParseBytes(FVTParser & Parser,TArrayView<const uint8> Bytes)
```

AST · строки 13–16

```
15 Вызывает Parser.Parse(Bytes.GetData(), Bytes.Num())
```

<a id="sym-330148"></a>

## ParseString

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 19 · function

```
void ParseString(FVTParser & Parser,const FString & Text)
```

AST · строки 19–23

```
21 Объявляет — const FTCHARToUTF8 Utf8(*Text);
22 Вызывает Parser.Parse(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
```

<a id="sym-330149"></a>

## GetCharAt

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 26 · function

```
TCHAR GetCharAt(FTerminalBuffer & Buffer,int32 ViewportRow,int32 Column)
```

AST · строки 26–30

```
28 Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, 0);
29 Возвращает Buffer.GetCell(AbsoluteRow, Column).Character
```

<a id="sym-330150"></a>

## GetCellAt

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 33 · function

```
const FTerminalCell & GetCellAt(FTerminalBuffer & Buffer,int32 ViewportRow,int32 Column)
```

Границы Ctags · строки 33–37

```
35 Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, 0);
36 Возвращает Buffer.GetCell(AbsoluteRow, Column)
```

<a id="sym-330151"></a>

## GetRowText

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 40 · function

```
FString GetRowText(FTerminalBuffer & Buffer,int32 ViewportRow)
```

AST · строки 40–44

```
42 Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, 0);
43 Возвращает Buffer.GetTextInRange(AbsoluteRow, 0, AbsoluteRow, Buffer.GetColumns() - 1)
```

<a id="sym-330152"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 54 · function

```
END_DEFINE_SPEC(FVTParserSpec)
```

Границы Ctags · строки 54–897

```
58 Вызывает BeforeEach([this]() { Buffer = MakeUnique<FTerminalBuffer>(); Buffer->Initialize(80, 24, 0); Parser = MakeUnique<FVTParser>(); Parser->SetBuffer(Buffer.Get()); })
66 Вызывает AfterEach([this]() { Parser.Reset(); Buffer.Reset(); })
74 Вызывает Describe("Plain Text & C0 Controls", [this]() { It("should print ASCII text at cursor and advance cursor", [this]() { ParseString(*Parser, TEXT("Hello")); TestEqual(TEXT("char at (0,0)"), GetCharAt(*Buffer, 0, 0), TEXT('H')); TestEqual(TEXT("char at (0,4)"), GetCharAt(*Buffer, 0, 4), TEXT('o')); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 5); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0); }); It("should handle CR by moving cursor to column 0", [this]() { ParseString(*Parser, TEXT("Hello")); ParseBytes(*Parser, { 0x0D }); // CR TestEqual(TEXT("cursor column after CR"), Buffer->Cursor.Column, 0); TestEqual(TEXT("cursor row after CR"), Buffer->Cursor.Row, 0); }); It("should handle LF by moving cursor down one row", [this]() { ParseString(*Parser, TEXT("A")); ParseBytes(*Parser, { 0x0A }); // LF TestEqual(TEXT("cursor row after LF"), Buffer->Cursor.Row, 1); }); It("should handle VT and FF as LF", [this]() { ParseBytes(*Parser, { 0x0B }); // VT TestEqual(TEXT("cursor row after VT"), Buffer->Cursor.Row, 1); ParseBytes(*Parser, { 0x0C }); // FF TestEqual(TEXT("cursor row after FF"), Buffer->Cursor.Row, 2); }); It("should scroll when LF at bottom of viewport", [this]() { // Move cursor to last row. for (int32 Index = 0; Index < 23; ++Index) { ParseBytes(*Parser, { 0x0A }); } TestEqual(TEXT("cursor at bottom row"), Buffer->Cursor.Row, 23); ParseString(*Parser, TEXT("bottom")); ParseBytes(*Parser, { 0x0A }); // LF at bottom should scroll // Cursor should still be at row 23. TestEqual(TEXT("cursor row after scroll"), Buffer->Cursor.Row, 23); }); It("should handle BS by moving cursor left, stopping at column 0", [this]() { ParseString(*Parser, TEXT("AB")); ParseBytes(*Parser, { 0x08 }); // BS TestEqual(TEXT("cursor after BS"), Buffer->Cursor.Column, 1); // BS at column 0 should stop. Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x08 }); TestEqual(TEXT("cursor stays at 0"), Buffer->Cursor.Column, 0); }); It("should handle HT by advancing to next tab stop", [this]() { ParseBytes(*Parser, { 0x09 }); // HT from column 0 TestEqual(TEXT("tab to column 8"), Buffer->Cursor.Column, 8); ParseBytes(*Parser, { 0x09 }); // HT from column 8 TestEqual(TEXT("tab to column 16"), Buffer->Cursor.Column, 16); }); It("should handle BEL without crashing", [this]() { ParseBytes(*Parser, { 0x07 }); TestEqual(TEXT("cursor unchanged"), Buffer->Cursor.Column, 0); }); })
154 Вызывает Describe("CSI Cursor Movement", [this]() { It("CUU: should move cursor up", [this]() { Buffer->Cursor.Row = 5; ParseString(*Parser, TEXT("\x1B[3A")); // CUU 3 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2); }); It("CUU: should stop at top row", [this]() { Buffer->Cursor.Row = 2; ParseString(*Parser, TEXT("\x1B[10A")); TestEqual(TEXT("cursor row clamped at top"), Buffer->Cursor.Row, 0); }); It("CUU: default parameter should be 1", [this]() { Buffer->Cursor.Row = 3; ParseString(*Parser, TEXT("\x1B[A")); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2); }); It("CUD: should move cursor down", [this]() { ParseString(*Parser, TEXT("\x1B[5B")); // CUD 5 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 5); }); It("CUD: should stop at bottom row", [this]() { ParseString(*Parser, TEXT("\x1B[100B")); TestEqual(TEXT("cursor row clamped at bottom"), Buffer->Cursor.Row, 23); }); It("CUF: should move cursor right", [this]() { ParseString(*Parser, TEXT("\x1B[10C")); // CUF 10 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 10); }); It("CUF: should stop at right edge", [this]() { ParseString(*Parser, TEXT("\x1B[200C")); TestEqual(TEXT("cursor column clamped at right"), Buffer->Cursor.Column, 79); }); It("CUB: should move cursor left", [this]() { Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[3D")); // CUB 3 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 7); }); It("CUB: should stop at left edge", [this]() { Buffer->Cursor.Column = 2; ParseString(*Parser, TEXT("\x1B[10D")); TestEqual(TEXT("cursor column clamped at left"), Buffer->Cursor.Column, 0); }); It("CHA: should set cursor to absolute column (1-based)", [this]() { ParseString(*Parser, TEXT("\x1B[20G")); // CHA column 20 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19); }); It("CHA: default should be column 1", [this]() { Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[G")); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0); }); It("CUP: should set cursor to row;col (1-based)", [this]() { ParseString(*Parser, TEXT("\x1B[10;20H")); // CUP row 10, col 20 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 9); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19); }); It("CUP: default should be 1;1", [this]() { Buffer->Cursor.Row = 5; Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[H")); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0); }); })
247 Вызывает Describe("CSI Erase", [this]() { It("ED 0: should erase from cursor to end of display", [this]() { // Fill row 0 with text. ParseString(*Parser, TEXT("ABCDEFGH")); // Move cursor to (0, 4). ParseString(*Parser, TEXT("\x1B[1;5H")); // Erase from cursor to end of display. ParseString(*Parser, TEXT("\x1B[0J")); TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 3), TEXT('D')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("erased after cursor"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); }); It("ED 1: should erase from start of display to cursor", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[1J")); TestEqual(TEXT("erased before cursor"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("preserved after cursor"), GetCharAt(*Buffer, 0, 5), TEXT('F')); }); It("ED 2: should erase entire display", [this]() { ParseString(*Parser, TEXT("Hello")); ParseString(*Parser, TEXT("\x1B[2J")); TestEqual(TEXT("cell erased"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); }); It("EL 0: should erase from cursor to end of line", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[0K")); TestEqual(TEXT("preserved"), GetCharAt(*Buffer, 0, 3), TEXT('D')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("erased after"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); }); It("EL 1: should erase from start of line to cursor", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[1K")); TestEqual(TEXT("erased before"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("preserved after"), GetCharAt(*Buffer, 0, 5), TEXT('F')); }); It("EL 2: should erase entire line", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); ParseString(*Parser, TEXT("\x1B[2K")); TestEqual(TEXT("erased start"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased end"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); }); })
317 Вызывает Describe("CSI Insert/Delete", [this]() { It("ICH: should insert blank characters at cursor", [this]() { ParseString(*Parser, TEXT("ABCDEF")); ParseString(*Parser, TEXT("\x1B[1;3H")); // cursor at (0, 2) ParseString(*Parser, TEXT("\x1B[2@")); // ICH 2 TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B')); TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 2), TEXT(' ')); TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 3), TEXT(' ')); TestEqual(TEXT("C shifted right"), GetCharAt(*Buffer, 0, 4), TEXT('C')); }); It("DCH: should delete characters at cursor and shift left", [this]() { ParseString(*Parser, TEXT("ABCDEF")); ParseString(*Parser, TEXT("\x1B[1;3H")); // cursor at (0, 2) ParseString(*Parser, TEXT("\x1B[2P")); // DCH 2 TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B')); TestEqual(TEXT("E shifted left"), GetCharAt(*Buffer, 0, 2), TEXT('E')); TestEqual(TEXT("F shifted left"), GetCharAt(*Buffer, 0, 3), TEXT('F')); }); It("IL: should insert blank lines at cursor row", [this]() { ParseString(*Parser, TEXT("Line0")); ParseString(*Parser, TEXT("\x1B[2;1H")); // cursor at row 1 ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[2;1H")); // back to row 1 ParseString(*Parser, TEXT("\x1B[1L")); // IL 1 // Row 1 should now be blank; original Line1 should be pushed down. TestEqual(TEXT("blank inserted line"), GetCharAt(*Buffer, 1, 0), TEXT(' ')); TestEqual(TEXT("Line1 pushed down"), GetCharAt(*Buffer, 2, 0), TEXT('L')); }); It("DL: should delete lines at cursor row", [this]() { ParseString(*Parser, TEXT("Line0")); ParseString(*Parser, TEXT("\x1B[2;1H")); // row 1 ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[3;1H")); // row 2 ParseString(*Parser, TEXT("Line2")); ParseString(*Parser, TEXT("\x1B[2;1H")); // back to row 1 ParseString(*Parser, TEXT("\x1B[1M")); // DL 1 // Row 1 should now have Line2 content. TestEqual(TEXT("Line2 moved up"), GetCharAt(*Buffer, 1, 0), TEXT('L')); TestEqual(TEXT("Line2 content"), GetCharAt(*Buffer, 1, 4), TEXT('2')); }); })
375 Вызывает Describe("Scroll", [this]() { It("SU: should scroll up by Ps lines", [this]() { ParseString(*Parser, TEXT("Row0")); ParseString(*Parser, TEXT("\x1B[2;1H")); ParseString(*Parser, TEXT("Row1")); ParseString(*Parser, TEXT("\x1B[3;1H")); ParseString(*Parser, TEXT("Row2")); ParseString(*Parser, TEXT("\x1B[1S")); // SU 1 // Row0 should have scrolled off; Row1 should now be at viewport row 0. TestEqual(TEXT("Row1 at top"), GetCharAt(*Buffer, 0, 3), TEXT('1')); }); It("SD: should scroll down by Ps lines", [this]() { ParseString(*Parser, TEXT("Row0")); ParseString(*Parser, TEXT("\x1B[2;1H")); ParseString(*Parser, TEXT("Row1")); ParseString(*Parser, TEXT("\x1B[1T")); // SD 1 // Row0 should now be at viewport row 1; viewport row 0 should be blank. TestEqual(TEXT("blank at top"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("Row0 pushed down"), GetCharAt(*Buffer, 1, 3), TEXT('0')); }); })
407 Вызывает Describe("SGR", [this]() { It("SGR 0: should reset all attributes", [this]() { ParseString(*Parser, TEXT("\x1B[1m")); // Bold ParseString(*Parser, TEXT("\x1B[31m")); // Red foreground ParseString(*Parser, TEXT("\x1B[0m")); // Reset TestEqual(TEXT("attributes reset"), Parser->CurrentAttributes, static_cast<uint8>(ETerminalAttribute::None)); TestEqual(TEXT("foreground reset"), Parser->CurrentForeground, FColor(212, 212, 212)); TestEqual(TEXT("background reset"), Parser->CurrentBackground, FColor(30, 30, 30)); }); It("SGR 1: should set bold", [this]() { ParseString(*Parser, TEXT("\x1B[1m")); TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0); }); It("SGR 2: should set dim", [this]() { ParseString(*Parser, TEXT("\x1B[2m")); TestTrue(TEXT("dim set"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) != 0); }); It("SGR 3: should set italic", [this]() { ParseString(*Parser, TEXT("\x1B[3m")); TestTrue(TEXT("italic set"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) != 0); }); It("SGR 4: should set underline", [this]() { ParseString(*Parser, TEXT("\x1B[4m")); TestTrue(TEXT("underline set"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) != 0); }); It("SGR 7: should set inverse", [this]() { ParseString(*Parser, TEXT("\x1B[7m")); TestTrue(TEXT("inverse set"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) != 0); }); It("SGR 9: should set strikethrough", [this]() { ParseString(*Parser, TEXT("\x1B[9m")); TestTrue(TEXT("strikethrough set"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) != 0); }); It("SGR 22: should clear bold and dim", [this]() { ParseString(*Parser, TEXT("\x1B[1;2m")); // Bold + Dim ParseString(*Parser, TEXT("\x1B[22m")); // Normal intensity TestTrue(TEXT("bold cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) == 0); TestTrue(TEXT("dim cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) == 0); }); It("SGR 23: should clear italic", [this]() { ParseString(*Parser, TEXT("\x1B[3m")); ParseString(*Parser, TEXT("\x1B[23m")); TestTrue(TEXT("italic cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) == 0); }); It("SGR 24: should clear underline", [this]() { ParseString(*Parser, TEXT("\x1B[4m")); ParseString(*Parser, TEXT("\x1B[24m")); TestTrue(TEXT("underline cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) == 0); }); It("SGR 27: should clear inverse", [this]() { ParseString(*Parser, TEXT("\x1B[7m")); ParseString(*Parser, TEXT("\x1B[27m")); TestTrue(TEXT("inverse cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) == 0); }); It("SGR 29: should clear strikethrough", [this]() { ParseString(*Parser, TEXT("\x1B[9m")); ParseString(*Parser, TEXT("\x1B[29m")); TestTrue(TEXT("strikethrough cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) == 0); }); It("SGR 31: should set red foreground", [this]() { ParseString(*Parser, TEXT("\x1B[31m")); TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1]); }); It("SGR 42: should set green background", [this]() { ParseString(*Parser, TEXT("\x1B[42m")); TestEqual(TEXT("background is green"), Parser->CurrentBackground, Parser->AnsiPalette[2]); }); It("SGR 91: should set bright red foreground", [this]() { ParseString(*Parser, TEXT("\x1B[91m")); TestEqual(TEXT("foreground is bright red"), Parser->CurrentForeground, Parser->AnsiPalette[9]); }); It("SGR 102: should set bright green background", [this]() { ParseString(*Parser, TEXT("\x1B[102m")); TestEqual(TEXT("background is bright green"), Parser->CurrentBackground, Parser->AnsiPalette[10]); }); It("SGR 39: should reset to default foreground", [this]() { ParseString(*Parser, TEXT("\x1B[31m")); // Red ParseString(*Parser, TEXT("\x1B[39m")); // Default TestEqual(TEXT("foreground default"), Parser->CurrentForeground, FColor(212, 212, 212)); }); It("SGR 49: should reset to default background", [this]() { ParseString(*Parser, TEXT("\x1B[42m")); // Green bg ParseString(*Parser, TEXT("\x1B[49m")); // Default TestEqual(TEXT("background default"), Parser->CurrentBackground, FColor(30, 30, 30)); }); It("SGR 38;5;N: should set 256-color foreground", [this]() { // Color 196 in 6x6x6 cube: index 196 = 16 + 180 => r=5, g=0, b=0 // r = (196 - 16) / 36 = 5, g = ((196 - 16) % 36) / 6 = 0, b = (196 - 16) % 6 = 0 // RGB = (255, 0, 0) ParseString(*Parser, TEXT("\x1B[38;5;196m")); TestEqual(TEXT("256-color R"), Parser->CurrentForeground.R, static_cast<uint8>(255)); TestEqual(TEXT("256-color G"), Parser->CurrentForeground.G, static_cast<uint8>(0)); TestEqual(TEXT("256-color B"), Parser->CurrentForeground.B, static_cast<uint8>(0)); }); It("SGR 38;5;N: should handle grayscale ramp", [this]() { // Grayscale index 240: 8 + (240-232)*10 = 88 => RGB(88,88,88) ParseString(*Parser, TEXT("\x1B[38;5;240m")); TestEqual(TEXT("grayscale R"), Parser->CurrentForeground.R, static_cast<uint8>(88)); TestEqual(TEXT("grayscale G"), Parser->CurrentForeground.G, static_cast<uint8>(88)); TestEqual(TEXT("grayscale B"), Parser->CurrentForeground.B, static_cast<uint8>(88)); }); It("SGR 38;2;R;G;B: should set truecolor foreground", [this]() { ParseString(*Parser, TEXT("\x1B[38;2;100;150;200m")); TestEqual(TEXT("truecolor R"), Parser->CurrentForeground.R, static_cast<uint8>(100)); TestEqual(TEXT("truecolor G"), Parser->CurrentForeground.G, static_cast<uint8>(150)); TestEqual(TEXT("truecolor B"), Parser->CurrentForeground.B, static_cast<uint8>(200)); }); It("should handle multiple SGR params in one sequence", [this]() { ParseString(*Parser, TEXT("\x1B[1;31m")); // Bold + Red TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0); TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1]); }); })
568 Вызывает Describe("DECSTBM Scroll Region", [this]() { It("should set scroll region with CSI Ps;Ps r", [this]() { ParseString(*Parser, TEXT("\x1B[5;20r")); // Set region rows 5-20 (1-based) TestEqual(TEXT("scroll region top"), Parser->ScrollRegionTop, 4); TestEqual(TEXT("scroll region bottom"), Parser->ScrollRegionBottom, 19); }); It("should scroll only within region on LF at bottom", [this]() { // Set scroll region to rows 2-4 (1-based), i.e. viewport rows 1-3. ParseString(*Parser, TEXT("\x1B[2;4r")); // Write text in the region. ParseString(*Parser, TEXT("\x1B[2;1H")); // row 2 (viewport 1) ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[3;1H")); // row 3 (viewport 2) ParseString(*Parser, TEXT("Line2")); ParseString(*Parser, TEXT("\x1B[4;1H")); // row 4 (viewport 3) - bottom of region ParseString(*Parser, TEXT("Line3")); // Write something on row 1 (above region) that should not scroll. ParseString(*Parser, TEXT("\x1B[1;1H")); ParseString(*Parser, TEXT("Above")); // Move cursor to bottom of region and LF. ParseString(*Parser, TEXT("\x1B[4;1H")); ParseBytes(*Parser, { 0x0A }); // LF // "Above" on row 0 should be untouched. TestEqual(TEXT("row above region preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); // Line1 should have scrolled off; Line2 should now be at viewport row 1. TestEqual(TEXT("Line2 scrolled up"), GetCharAt(*Buffer, 1, 4), TEXT('2')); }); It("should restore full-screen scrolling with CSI r (no params)", [this]() { ParseString(*Parser, TEXT("\x1B[5;20r")); ParseString(*Parser, TEXT("\x1B[r")); // Reset // No-param DECSTBM defaults to 1;ViewportRows, setting the region to the full viewport. TestEqual(TEXT("scroll region top reset"), Parser->ScrollRegionTop, 0); TestEqual(TEXT("scroll region bottom reset"), Parser->ScrollRegionBottom, 23); }); })
617 Вызывает Describe("DEC Private Modes", [this]() { It("DECSET ?1 / DECRST ?1: application/normal cursor keys", [this]() { ParseString(*Parser, TEXT("\x1B[?1h")); // DECSET TestTrue(TEXT("application cursor keys on"), Parser->bApplicationCursorKeys); ParseString(*Parser, TEXT("\x1B[?1l")); // DECRST TestFalse(TEXT("application cursor keys off"), Parser->bApplicationCursorKeys); }); It("DECSET ?25 / DECRST ?25: show/hide cursor", [this]() { ParseString(*Parser, TEXT("\x1B[?25l")); // Hide TestFalse(TEXT("cursor hidden"), Parser->bCursorVisible); ParseString(*Parser, TEXT("\x1B[?25h")); // Show TestTrue(TEXT("cursor shown"), Parser->bCursorVisible); }); It("DECSET ?2004 / DECRST ?2004: bracketed paste mode", [this]() { ParseString(*Parser, TEXT("\x1B[?2004h")); // Enable TestTrue(TEXT("bracketed paste on"), Parser->bBracketedPaste); ParseString(*Parser, TEXT("\x1B[?2004l")); // Disable TestFalse(TEXT("bracketed paste off"), Parser->bBracketedPaste); }); It("DECSET ?1049 / DECRST ?1049: alternate screen buffer", [this]() { ParseString(*Parser, TEXT("Main")); ParseString(*Parser, TEXT("\x1B[?1049h")); // Switch to alt buffer TestTrue(TEXT("alt buffer active"), Buffer->IsAlternateBufferActive()); ParseString(*Parser, TEXT("\x1B[?1049l")); // Restore main buffer TestFalse(TEXT("main buffer restored"), Buffer->IsAlternateBufferActive()); TestEqual(TEXT("main content preserved"), GetCharAt(*Buffer, 0, 0), TEXT('M')); }); It("DECSET ?2026 / DECRST ?2026: synchronized output", [this]() { ParseString(*Parser, TEXT("\x1B[?2026h")); TestTrue(TEXT("synchronized output on"), Parser->bSynchronizedOutput); ParseString(*Parser, TEXT("\x1B[?2026l")); TestFalse(TEXT("synchronized output off"), Parser->bSynchronizedOutput); }); It("DECSET ?1000 / DECRST ?1000: normal mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1000h")); TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal); ParseString(*Parser, TEXT("\x1B[?1000l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); }); It("DECSET ?1002 / DECRST ?1002: button-event mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1002h")); TestTrue(TEXT("button-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::ButtonEvent); ParseString(*Parser, TEXT("\x1B[?1002l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); }); It("DECSET ?1003 / DECRST ?1003: any-event mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1003h")); TestTrue(TEXT("any-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Any); ParseString(*Parser, TEXT("\x1B[?1003l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); }); It("DECSET ?1006 / DECRST ?1006: SGR extended mouse encoding", [this]() { ParseString(*Parser, TEXT("\x1B[?1006h")); TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding); ParseString(*Parser, TEXT("\x1B[?1006l")); TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding); }); It("should set multiple modes in one sequence", [this]() { ParseString(*Parser, TEXT("\x1B[?1000;1006h")); TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal); TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding); ParseString(*Parser, TEXT("\x1B[?1000;1006l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding); }); })
707 Вызывает Describe("OSC", [this]() { It("OSC 0: should set window title (BEL terminated)", [this]() { ParseString(*Parser, TEXT("\x1B]0;My Title\x07")); TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("My Title")); }); It("OSC 2: should set window title (BEL terminated)", [this]() { ParseString(*Parser, TEXT("\x1B]2;Another Title\x07")); TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("Another Title")); }); It("OSC: should accept ST terminator (ESC backslash)", [this]() { ParseString(*Parser, TEXT("\x1B]0;ST Title\x1B\\")); TestEqual(TEXT("window title via ST"), Parser->WindowTitle, TEXT("ST Title")); }); })
730 Вызывает Describe("Device Status Report", [this]() { It("DSR 5n: should report status OK", [this]() { ParseString(*Parser, TEXT("\x1B[5n")); FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num()); TestTrue(TEXT("response contains 0n"), Response.Contains(TEXT("0n"))); }); It("DSR 6n: should report cursor position (1-based)", [this]() { Buffer->Cursor.Row = 4; Buffer->Cursor.Column = 9; ParseString(*Parser, TEXT("\x1B[6n")); FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num()); // Should report row 5, column 10 (1-based). TestTrue(TEXT("response contains 5;10R"), Response.Contains(TEXT("5;10R"))); }); It("Primary DA: should return a response", [this]() { ParseString(*Parser, TEXT("\x1B[c")); TestTrue(TEXT("response buffer not empty"), Parser->ResponseBuffer.Num() > 0); }); })
758 Вызывает Describe("Escape Sequences", [this]() { It("ESC 7 / ESC 8: should save and restore cursor position", [this]() { Buffer->Cursor.Row = 5; Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B\x37")); // ESC 7 (DECSC) Buffer->Cursor.Row = 0; Buffer->Cursor.Column = 0; ParseString(*Parser, TEXT("\x1B\x38")); // ESC 8 (DECRC) TestEqual(TEXT("restored row"), Buffer->Cursor.Row, 5); TestEqual(TEXT("restored column"), Buffer->Cursor.Column, 10); }); It("ESC H: should set tab stop at current column", [this]() { // Clear all tab stops first. ParseString(*Parser, TEXT("\x1B[3g")); // Set a tab stop at column 5. Buffer->Cursor.Column = 5; ParseString(*Parser, TEXT("\x1BH")); // HTS // Move to column 0 and tab. Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT TestEqual(TEXT("tab to custom stop"), Buffer->Cursor.Column, 5); }); It("CSI 0g: should clear tab stop at current column", [this]() { // Default tab stops at every 8 columns. Buffer->Cursor.Column = 8; ParseString(*Parser, TEXT("\x1B[0g")); // Clear tab at column 8 Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT // Should skip column 8 and go to 16. TestEqual(TEXT("tab skips cleared stop"), Buffer->Cursor.Column, 16); }); It("CSI 3g: should clear all tab stops", [this]() { ParseString(*Parser, TEXT("\x1B[3g")); Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT // No tab stops - should go to last column. TestEqual(TEXT("tab goes to end"), Buffer->Cursor.Column, 79); }); })
814 Вызывает Describe("UTF-8 Decoding", [this]() { It("should decode 2-byte sequence (U+00E9, e with acute)", [this]() { const uint8 Bytes[] = { 0xC3, 0xA9 }; ParseBytes(*Parser, Bytes); TestEqual(TEXT("character is e-acute"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x00E9)); }); It("should decode 3-byte sequence (U+2713, check mark)", [this]() { const uint8 Bytes[] = { 0xE2, 0x9C, 0x93 }; ParseBytes(*Parser, Bytes); TestEqual(TEXT("character is check mark"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x2713)); }); It("should decode 4-byte sequence (U+1F600, emoji)", [this]() { const uint8 Bytes[] = { 0xF0, 0x9F, 0x98, 0x80 }; ParseBytes(*Parser, Bytes); // 4-byte codepoints on platforms with 16-bit TCHAR get stored as surrogate pairs // or implementation-defined. Just verify no crash and cursor advanced. TestTrue(TEXT("cursor advanced"), Buffer->Cursor.Column >= 1); }); It("should recover from invalid continuation byte", [this]() { // Start a 2-byte sequence, then send an ASCII char instead of continuation. const uint8 Bytes[] = { 0xC3, 0x41 }; // 0xC3 expects continuation, 0x41 = 'A' ParseBytes(*Parser, Bytes); // Should recover and print 'A'. TestEqual(TEXT("recovered with A"), GetCharAt(*Buffer, 0, 0), TEXT('A')); }); It("should reject overlong encoding (C0 80 = overlong NUL)", [this]() { const uint8 Bytes[] = { 0xC0, 0x80, 0x41 }; // Overlong NUL, then 'A' ParseBytes(*Parser, Bytes); // Overlong should be rejected. 'A' should be at column 0. TestEqual(TEXT("overlong rejected, A printed"), GetCharAt(*Buffer, 0, 0), TEXT('A')); }); })
859 Вызывает Describe("Parser State Machine Resilience", [this]() { It("CAN mid-sequence should return to ground state", [this]() { // Start a CSI sequence, then CAN, then print. const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x18, 0x41 }; // ESC [ 1 CAN A ParseBytes(*Parser, Bytes); // 'A' should be printed normally. TestEqual(TEXT("A printed after CAN"), GetCharAt(*Buffer, 0, 0), TEXT('A')); }); It("SUB mid-sequence should return to ground state", [this]() { const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x1A, 0x42 }; // ESC [ 1 SUB B ParseBytes(*Parser, Bytes); TestEqual(TEXT("B printed after SUB"), GetCharAt(*Buffer, 0, 0), TEXT('B')); }); It("ESC mid-sequence should start new escape sequence", [this]() { // ESC [ 1 ESC [ 2 J - the first CSI is abandoned, second is ED 2. ParseString(*Parser, TEXT("Hello")); ParseString(*Parser, TEXT("\x1B[1\x1B[2J")); // ED 2 should have cleared the display. TestEqual(TEXT("display cleared"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); }); It("malformed CSI with private marker mid-params should be ignored", [this]() { // CSI 1 ? 2 m - a '?' appearing after the first parameter position // triggers CSI ignore per the Williams spec (0x3C-0x3F after first pos). ParseString(*Parser, TEXT("\x1B[1?2m")); ParseString(*Parser, TEXT("X")); // After the ignored sequence, 'X' should print normally. TestEqual(TEXT("X printed after ignored CSI"), GetCharAt(*Buffer, 0, 0), TEXT('X')); }); })
```

<a id="sym-330153"></a>

## END_DEFINE_SPEC::__anon32d0d4430102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 59 · function

```
END_DEFINE_SPEC::__anon32d0d4430102()
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [this]
60 Записывает в Buffer значение MakeUnique<FTerminalBuffer>()
61 Вызывает Buffer->Initialize(80, 24, 0)
62 Записывает в Parser значение MakeUnique<FVTParser>()
63 Вызывает Parser->SetBuffer(Buffer.Get())
```

<a id="sym-330154"></a>

## END_DEFINE_SPEC::__anon32d0d4430202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon32d0d4430202()
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [this]
68 Вызывает Parser.Reset()
69 Вызывает Buffer.Reset()
```

<a id="sym-330155"></a>

## END_DEFINE_SPEC::__anon32d0d4430302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon32d0d4430302()
```

Лямбда AST · строки 75–150

```
74 Захват лямбды — [this]
76 Вызывает It("should print ASCII text at cursor and advance cursor", [this]() { ParseString(*Parser, TEXT("Hello")); TestEqual(TEXT("char at (0,0)"), GetCharAt(*Buffer, 0, 0), TEXT('H')); TestEqual(TEXT("char at (0,4)"), GetCharAt(*Buffer, 0, 4), TEXT('o')); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 5); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0); })
85 Вызывает It("should handle CR by moving cursor to column 0", [this]() { ParseString(*Parser, TEXT("Hello")); ParseBytes(*Parser, { 0x0D }); // CR TestEqual(TEXT("cursor column after CR"), Buffer->Cursor.Column, 0); TestEqual(TEXT("cursor row after CR"), Buffer->Cursor.Row, 0); })
93 Вызывает It("should handle LF by moving cursor down one row", [this]() { ParseString(*Parser, TEXT("A")); ParseBytes(*Parser, { 0x0A }); // LF TestEqual(TEXT("cursor row after LF"), Buffer->Cursor.Row, 1); })
100 Вызывает It("should handle VT and FF as LF", [this]() { ParseBytes(*Parser, { 0x0B }); // VT TestEqual(TEXT("cursor row after VT"), Buffer->Cursor.Row, 1); ParseBytes(*Parser, { 0x0C }); // FF TestEqual(TEXT("cursor row after FF"), Buffer->Cursor.Row, 2); })
108 Вызывает It("should scroll when LF at bottom of viewport", [this]() { // Move cursor to last row. for (int32 Index = 0; Index < 23; ++Index) { ParseBytes(*Parser, { 0x0A }); } TestEqual(TEXT("cursor at bottom row"), Buffer->Cursor.Row, 23); ParseString(*Parser, TEXT("bottom")); ParseBytes(*Parser, { 0x0A }); // LF at bottom should scroll // Cursor should still be at row 23. TestEqual(TEXT("cursor row after scroll"), Buffer->Cursor.Row, 23); })
124 Вызывает It("should handle BS by moving cursor left, stopping at column 0", [this]() { ParseString(*Parser, TEXT("AB")); ParseBytes(*Parser, { 0x08 }); // BS TestEqual(TEXT("cursor after BS"), Buffer->Cursor.Column, 1); // BS at column 0 should stop. Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x08 }); TestEqual(TEXT("cursor stays at 0"), Buffer->Cursor.Column, 0); })
136 Вызывает It("should handle HT by advancing to next tab stop", [this]() { ParseBytes(*Parser, { 0x09 }); // HT from column 0 TestEqual(TEXT("tab to column 8"), Buffer->Cursor.Column, 8); ParseBytes(*Parser, { 0x09 }); // HT from column 8 TestEqual(TEXT("tab to column 16"), Buffer->Cursor.Column, 16); })
145 Вызывает It("should handle BEL without crashing", [this]() { ParseBytes(*Parser, { 0x07 }); TestEqual(TEXT("cursor unchanged"), Buffer->Cursor.Column, 0); })
```

<a id="sym-330156"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430402()
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [this]
78 Вызывает ParseString(*Parser, TEXT("Hello"))
79 Вызывает TestEqual(TEXT("char at (0,0)"), GetCharAt(*Buffer, 0, 0), TEXT('H'))
80 Вызывает TestEqual(TEXT("char at (0,4)"), GetCharAt(*Buffer, 0, 4), TEXT('o'))
81 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 5)
82 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0)
```

<a id="sym-330157"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430502()
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [this]
87 Вызывает ParseString(*Parser, TEXT("Hello"))
88 Вызывает ParseBytes(*Parser, { 0x0D })
89 Вызывает TestEqual(TEXT("cursor column after CR"), Buffer->Cursor.Column, 0)
90 Вызывает TestEqual(TEXT("cursor row after CR"), Buffer->Cursor.Row, 0)
```

<a id="sym-330158"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430602()
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [this]
95 Вызывает ParseString(*Parser, TEXT("A"))
96 Вызывает ParseBytes(*Parser, { 0x0A })
97 Вызывает TestEqual(TEXT("cursor row after LF"), Buffer->Cursor.Row, 1)
```

<a id="sym-330159"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 101 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430702()
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [this]
102 Вызывает ParseBytes(*Parser, { 0x0B })
103 Вызывает TestEqual(TEXT("cursor row after VT"), Buffer->Cursor.Row, 1)
104 Вызывает ParseBytes(*Parser, { 0x0C })
105 Вызывает TestEqual(TEXT("cursor row after FF"), Buffer->Cursor.Row, 2)
```

<a id="sym-330160"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430802()
```

Лямбда AST · строки 109–122

```
108 Захват лямбды — [this]
111 Цикл — for (int32 Index = 0; Index < 23; ++Index)
113   Вызывает ParseBytes(*Parser, { 0x0A })
115 Вызывает TestEqual(TEXT("cursor at bottom row"), Buffer->Cursor.Row, 23)
117 Вызывает ParseString(*Parser, TEXT("bottom"))
118 Вызывает ParseBytes(*Parser, { 0x0A })
121 Вызывает TestEqual(TEXT("cursor row after scroll"), Buffer->Cursor.Row, 23)
```

<a id="sym-330161"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430902()
```

Лямбда AST · строки 125–134

```
124 Захват лямбды — [this]
126 Вызывает ParseString(*Parser, TEXT("AB"))
127 Вызывает ParseBytes(*Parser, { 0x08 })
128 Вызывает TestEqual(TEXT("cursor after BS"), Buffer->Cursor.Column, 1)
131 Записывает в Buffer->Cursor.Column значение 0
132 Вызывает ParseBytes(*Parser, { 0x08 })
133 Вызывает TestEqual(TEXT("cursor stays at 0"), Buffer->Cursor.Column, 0)
```

<a id="sym-330162"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 137 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430a02()
```

Лямбда AST · строки 137–143

```
136 Захват лямбды — [this]
138 Вызывает ParseBytes(*Parser, { 0x09 })
139 Вызывает TestEqual(TEXT("tab to column 8"), Buffer->Cursor.Column, 8)
141 Вызывает ParseBytes(*Parser, { 0x09 })
142 Вызывает TestEqual(TEXT("tab to column 16"), Buffer->Cursor.Column, 16)
```

<a id="sym-330163"></a>

## END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anon32d0d4430302::__anon32d0d4430b02()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Вызывает ParseBytes(*Parser, { 0x07 })
148 Вызывает TestEqual(TEXT("cursor unchanged"), Buffer->Cursor.Column, 0)
```

<a id="sym-330164"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 155 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02()
```

Лямбда AST · строки 155–243

```
154 Захват лямбды — [this]
156 Вызывает It("CUU: should move cursor up", [this]() { Buffer->Cursor.Row = 5; ParseString(*Parser, TEXT("\x1B[3A")); // CUU 3 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2); })
163 Вызывает It("CUU: should stop at top row", [this]() { Buffer->Cursor.Row = 2; ParseString(*Parser, TEXT("\x1B[10A")); TestEqual(TEXT("cursor row clamped at top"), Buffer->Cursor.Row, 0); })
170 Вызывает It("CUU: default parameter should be 1", [this]() { Buffer->Cursor.Row = 3; ParseString(*Parser, TEXT("\x1B[A")); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2); })
177 Вызывает It("CUD: should move cursor down", [this]() { ParseString(*Parser, TEXT("\x1B[5B")); // CUD 5 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 5); })
183 Вызывает It("CUD: should stop at bottom row", [this]() { ParseString(*Parser, TEXT("\x1B[100B")); TestEqual(TEXT("cursor row clamped at bottom"), Buffer->Cursor.Row, 23); })
189 Вызывает It("CUF: should move cursor right", [this]() { ParseString(*Parser, TEXT("\x1B[10C")); // CUF 10 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 10); })
195 Вызывает It("CUF: should stop at right edge", [this]() { ParseString(*Parser, TEXT("\x1B[200C")); TestEqual(TEXT("cursor column clamped at right"), Buffer->Cursor.Column, 79); })
201 Вызывает It("CUB: should move cursor left", [this]() { Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[3D")); // CUB 3 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 7); })
208 Вызывает It("CUB: should stop at left edge", [this]() { Buffer->Cursor.Column = 2; ParseString(*Parser, TEXT("\x1B[10D")); TestEqual(TEXT("cursor column clamped at left"), Buffer->Cursor.Column, 0); })
215 Вызывает It("CHA: should set cursor to absolute column (1-based)", [this]() { ParseString(*Parser, TEXT("\x1B[20G")); // CHA column 20 TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19); })
221 Вызывает It("CHA: default should be column 1", [this]() { Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[G")); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0); })
228 Вызывает It("CUP: should set cursor to row;col (1-based)", [this]() { ParseString(*Parser, TEXT("\x1B[10;20H")); // CUP row 10, col 20 TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 9); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19); })
235 Вызывает It("CUP: default should be 1;1", [this]() { Buffer->Cursor.Row = 5; Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B[H")); TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0); TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0); })
```

<a id="sym-330165"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430d02()
```

Лямбда AST · строки 157–161

```
156 Захват лямбды — [this]
158 Записывает в Buffer->Cursor.Row значение 5
159 Вызывает ParseString(*Parser, TEXT("\x1B[3A"))
160 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2)
```

<a id="sym-330166"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430e02()
```

Лямбда AST · строки 164–168

```
163 Захват лямбды — [this]
165 Записывает в Buffer->Cursor.Row значение 2
166 Вызывает ParseString(*Parser, TEXT("\x1B[10A"))
167 Вызывает TestEqual(TEXT("cursor row clamped at top"), Buffer->Cursor.Row, 0)
```

<a id="sym-330167"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 171 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4430f02()
```

Лямбда AST · строки 171–175

```
170 Захват лямбды — [this]
172 Записывает в Buffer->Cursor.Row значение 3
173 Вызывает ParseString(*Parser, TEXT("\x1B[A"))
174 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 2)
```

<a id="sym-330168"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431002()
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [this]
179 Вызывает ParseString(*Parser, TEXT("\x1B[5B"))
180 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 5)
```

<a id="sym-330169"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431102()
```

Лямбда AST · строки 184–187

```
183 Захват лямбды — [this]
185 Вызывает ParseString(*Parser, TEXT("\x1B[100B"))
186 Вызывает TestEqual(TEXT("cursor row clamped at bottom"), Buffer->Cursor.Row, 23)
```

<a id="sym-330170"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 190 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431202()
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this]
191 Вызывает ParseString(*Parser, TEXT("\x1B[10C"))
192 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 10)
```

<a id="sym-330171"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 196 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431302()
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [this]
197 Вызывает ParseString(*Parser, TEXT("\x1B[200C"))
198 Вызывает TestEqual(TEXT("cursor column clamped at right"), Buffer->Cursor.Column, 79)
```

<a id="sym-330172"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431402()
```

Лямбда AST · строки 202–206

```
201 Захват лямбды — [this]
203 Записывает в Buffer->Cursor.Column значение 10
204 Вызывает ParseString(*Parser, TEXT("\x1B[3D"))
205 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 7)
```

<a id="sym-330173"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 209 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431502()
```

Лямбда AST · строки 209–213

```
208 Захват лямбды — [this]
210 Записывает в Buffer->Cursor.Column значение 2
211 Вызывает ParseString(*Parser, TEXT("\x1B[10D"))
212 Вызывает TestEqual(TEXT("cursor column clamped at left"), Buffer->Cursor.Column, 0)
```

<a id="sym-330174"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 216 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431602()
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this]
217 Вызывает ParseString(*Parser, TEXT("\x1B[20G"))
218 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19)
```

<a id="sym-330175"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 222 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431702()
```

Лямбда AST · строки 222–226

```
221 Захват лямбды — [this]
223 Записывает в Buffer->Cursor.Column значение 10
224 Вызывает ParseString(*Parser, TEXT("\x1B[G"))
225 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0)
```

<a id="sym-330176"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431802()
```

Лямбда AST · строки 229–233

```
228 Захват лямбды — [this]
230 Вызывает ParseString(*Parser, TEXT("\x1B[10;20H"))
231 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 9)
232 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 19)
```

<a id="sym-330177"></a>

## END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anon32d0d4430c02::__anon32d0d4431902()
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — [this]
237 Записывает в Buffer->Cursor.Row значение 5
238 Записывает в Buffer->Cursor.Column значение 10
239 Вызывает ParseString(*Parser, TEXT("\x1B[H"))
240 Вызывает TestEqual(TEXT("cursor row"), Buffer->Cursor.Row, 0)
241 Вызывает TestEqual(TEXT("cursor column"), Buffer->Cursor.Column, 0)
```

<a id="sym-330178"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 248 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02()
```

Лямбда AST · строки 248–313

```
247 Захват лямбды — [this]
249 Вызывает It("ED 0: should erase from cursor to end of display", [this]() { // Fill row 0 with text. ParseString(*Parser, TEXT("ABCDEFGH")); // Move cursor to (0, 4). ParseString(*Parser, TEXT("\x1B[1;5H")); // Erase from cursor to end of display. ParseString(*Parser, TEXT("\x1B[0J")); TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 3), TEXT('D')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("erased after cursor"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); })
264 Вызывает It("ED 1: should erase from start of display to cursor", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[1J")); TestEqual(TEXT("erased before cursor"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("preserved after cursor"), GetCharAt(*Buffer, 0, 5), TEXT('F')); })
275 Вызывает It("ED 2: should erase entire display", [this]() { ParseString(*Parser, TEXT("Hello")); ParseString(*Parser, TEXT("\x1B[2J")); TestEqual(TEXT("cell erased"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); })
282 Вызывает It("EL 0: should erase from cursor to end of line", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[0K")); TestEqual(TEXT("preserved"), GetCharAt(*Buffer, 0, 3), TEXT('D')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("erased after"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); })
293 Вызывает It("EL 1: should erase from start of line to cursor", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); // cursor at (0, 4) ParseString(*Parser, TEXT("\x1B[1K")); TestEqual(TEXT("erased before"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' ')); TestEqual(TEXT("preserved after"), GetCharAt(*Buffer, 0, 5), TEXT('F')); })
304 Вызывает It("EL 2: should erase entire line", [this]() { ParseString(*Parser, TEXT("ABCDEFGH")); ParseString(*Parser, TEXT("\x1B[1;5H")); ParseString(*Parser, TEXT("\x1B[2K")); TestEqual(TEXT("erased start"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("erased end"), GetCharAt(*Buffer, 0, 7), TEXT(' ')); })
```

<a id="sym-330179"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 250 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431b02()
```

Лямбда AST · строки 250–262

```
249 Захват лямбды — [this]
252 Вызывает ParseString(*Parser, TEXT("ABCDEFGH"))
254 Вызывает ParseString(*Parser, TEXT("\x1B[1;5H"))
256 Вызывает ParseString(*Parser, TEXT("\x1B[0J"))
258 Вызывает TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
259 Вызывает TestEqual(TEXT("preserved before cursor"), GetCharAt(*Buffer, 0, 3), TEXT('D'))
260 Вызывает TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' '))
261 Вызывает TestEqual(TEXT("erased after cursor"), GetCharAt(*Buffer, 0, 7), TEXT(' '))
```

<a id="sym-330180"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 265 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431c02()
```

Лямбда AST · строки 265–273

```
264 Захват лямбды — [this]
266 Вызывает ParseString(*Parser, TEXT("ABCDEFGH"))
267 Вызывает ParseString(*Parser, TEXT("\x1B[1;5H"))
268 Вызывает ParseString(*Parser, TEXT("\x1B[1J"))
270 Вызывает TestEqual(TEXT("erased before cursor"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
271 Вызывает TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' '))
272 Вызывает TestEqual(TEXT("preserved after cursor"), GetCharAt(*Buffer, 0, 5), TEXT('F'))
```

<a id="sym-330181"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 276 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431d02()
```

Лямбда AST · строки 276–280

```
275 Захват лямбды — [this]
277 Вызывает ParseString(*Parser, TEXT("Hello"))
278 Вызывает ParseString(*Parser, TEXT("\x1B[2J"))
279 Вызывает TestEqual(TEXT("cell erased"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
```

<a id="sym-330182"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 283 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431e02()
```

Лямбда AST · строки 283–291

```
282 Захват лямбды — [this]
284 Вызывает ParseString(*Parser, TEXT("ABCDEFGH"))
285 Вызывает ParseString(*Parser, TEXT("\x1B[1;5H"))
286 Вызывает ParseString(*Parser, TEXT("\x1B[0K"))
288 Вызывает TestEqual(TEXT("preserved"), GetCharAt(*Buffer, 0, 3), TEXT('D'))
289 Вызывает TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' '))
290 Вызывает TestEqual(TEXT("erased after"), GetCharAt(*Buffer, 0, 7), TEXT(' '))
```

<a id="sym-330183"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 294 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4431f02()
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — [this]
295 Вызывает ParseString(*Parser, TEXT("ABCDEFGH"))
296 Вызывает ParseString(*Parser, TEXT("\x1B[1;5H"))
297 Вызывает ParseString(*Parser, TEXT("\x1B[1K"))
299 Вызывает TestEqual(TEXT("erased before"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
300 Вызывает TestEqual(TEXT("erased at cursor"), GetCharAt(*Buffer, 0, 4), TEXT(' '))
301 Вызывает TestEqual(TEXT("preserved after"), GetCharAt(*Buffer, 0, 5), TEXT('F'))
```

<a id="sym-330184"></a>

## END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4432002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 305 · function

```
END_DEFINE_SPEC::__anon32d0d4431a02::__anon32d0d4432002()
```

Лямбда AST · строки 305–312

```
304 Захват лямбды — [this]
306 Вызывает ParseString(*Parser, TEXT("ABCDEFGH"))
307 Вызывает ParseString(*Parser, TEXT("\x1B[1;5H"))
308 Вызывает ParseString(*Parser, TEXT("\x1B[2K"))
310 Вызывает TestEqual(TEXT("erased start"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
311 Вызывает TestEqual(TEXT("erased end"), GetCharAt(*Buffer, 0, 7), TEXT(' '))
```

<a id="sym-330185"></a>

## END_DEFINE_SPEC::__anon32d0d4432102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 318 · function

```
END_DEFINE_SPEC::__anon32d0d4432102()
```

Лямбда AST · строки 318–371

```
317 Захват лямбды — [this]
319 Вызывает It("ICH: should insert blank characters at cursor", [this]() { ParseString(*Parser, TEXT("ABCDEF")); ParseString(*Parser, TEXT("\x1B[1;3H")); // cursor at (0, 2) ParseString(*Parser, TEXT("\x1B[2@")); // ICH 2 TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B')); TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 2), TEXT(' ')); TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 3), TEXT(' ')); TestEqual(TEXT("C shifted right"), GetCharAt(*Buffer, 0, 4), TEXT('C')); })
332 Вызывает It("DCH: should delete characters at cursor and shift left", [this]() { ParseString(*Parser, TEXT("ABCDEF")); ParseString(*Parser, TEXT("\x1B[1;3H")); // cursor at (0, 2) ParseString(*Parser, TEXT("\x1B[2P")); // DCH 2 TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B')); TestEqual(TEXT("E shifted left"), GetCharAt(*Buffer, 0, 2), TEXT('E')); TestEqual(TEXT("F shifted left"), GetCharAt(*Buffer, 0, 3), TEXT('F')); })
344 Вызывает It("IL: should insert blank lines at cursor row", [this]() { ParseString(*Parser, TEXT("Line0")); ParseString(*Parser, TEXT("\x1B[2;1H")); // cursor at row 1 ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[2;1H")); // back to row 1 ParseString(*Parser, TEXT("\x1B[1L")); // IL 1 // Row 1 should now be blank; original Line1 should be pushed down. TestEqual(TEXT("blank inserted line"), GetCharAt(*Buffer, 1, 0), TEXT(' ')); TestEqual(TEXT("Line1 pushed down"), GetCharAt(*Buffer, 2, 0), TEXT('L')); })
357 Вызывает It("DL: should delete lines at cursor row", [this]() { ParseString(*Parser, TEXT("Line0")); ParseString(*Parser, TEXT("\x1B[2;1H")); // row 1 ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[3;1H")); // row 2 ParseString(*Parser, TEXT("Line2")); ParseString(*Parser, TEXT("\x1B[2;1H")); // back to row 1 ParseString(*Parser, TEXT("\x1B[1M")); // DL 1 // Row 1 should now have Line2 content. TestEqual(TEXT("Line2 moved up"), GetCharAt(*Buffer, 1, 0), TEXT('L')); TestEqual(TEXT("Line2 content"), GetCharAt(*Buffer, 1, 4), TEXT('2')); })
```

<a id="sym-330186"></a>

## END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 320 · function

```
END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432202()
```

Лямбда AST · строки 320–330

```
319 Захват лямбды — [this]
321 Вызывает ParseString(*Parser, TEXT("ABCDEF"))
322 Вызывает ParseString(*Parser, TEXT("\x1B[1;3H"))
323 Вызывает ParseString(*Parser, TEXT("\x1B[2@"))
325 Вызывает TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
326 Вызывает TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B'))
327 Вызывает TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 2), TEXT(' '))
328 Вызывает TestEqual(TEXT("blank inserted"), GetCharAt(*Buffer, 0, 3), TEXT(' '))
329 Вызывает TestEqual(TEXT("C shifted right"), GetCharAt(*Buffer, 0, 4), TEXT('C'))
```

<a id="sym-330187"></a>

## END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 333 · function

```
END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432302()
```

Лямбда AST · строки 333–342

```
332 Захват лямбды — [this]
334 Вызывает ParseString(*Parser, TEXT("ABCDEF"))
335 Вызывает ParseString(*Parser, TEXT("\x1B[1;3H"))
336 Вызывает ParseString(*Parser, TEXT("\x1B[2P"))
338 Вызывает TestEqual(TEXT("A preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
339 Вызывает TestEqual(TEXT("B preserved"), GetCharAt(*Buffer, 0, 1), TEXT('B'))
340 Вызывает TestEqual(TEXT("E shifted left"), GetCharAt(*Buffer, 0, 2), TEXT('E'))
341 Вызывает TestEqual(TEXT("F shifted left"), GetCharAt(*Buffer, 0, 3), TEXT('F'))
```

<a id="sym-330188"></a>

## END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 345 · function

```
END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432402()
```

Лямбда AST · строки 345–355

```
344 Захват лямбды — [this]
346 Вызывает ParseString(*Parser, TEXT("Line0"))
347 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
348 Вызывает ParseString(*Parser, TEXT("Line1"))
349 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
350 Вызывает ParseString(*Parser, TEXT("\x1B[1L"))
353 Вызывает TestEqual(TEXT("blank inserted line"), GetCharAt(*Buffer, 1, 0), TEXT(' '))
354 Вызывает TestEqual(TEXT("Line1 pushed down"), GetCharAt(*Buffer, 2, 0), TEXT('L'))
```

<a id="sym-330189"></a>

## END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 358 · function

```
END_DEFINE_SPEC::__anon32d0d4432102::__anon32d0d4432502()
```

Лямбда AST · строки 358–370

```
357 Захват лямбды — [this]
359 Вызывает ParseString(*Parser, TEXT("Line0"))
360 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
361 Вызывает ParseString(*Parser, TEXT("Line1"))
362 Вызывает ParseString(*Parser, TEXT("\x1B[3;1H"))
363 Вызывает ParseString(*Parser, TEXT("Line2"))
364 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
365 Вызывает ParseString(*Parser, TEXT("\x1B[1M"))
368 Вызывает TestEqual(TEXT("Line2 moved up"), GetCharAt(*Buffer, 1, 0), TEXT('L'))
369 Вызывает TestEqual(TEXT("Line2 content"), GetCharAt(*Buffer, 1, 4), TEXT('2'))
```

<a id="sym-330190"></a>

## END_DEFINE_SPEC::__anon32d0d4432602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 376 · function

```
END_DEFINE_SPEC::__anon32d0d4432602()
```

Лямбда AST · строки 376–403

```
375 Захват лямбды — [this]
377 Вызывает It("SU: should scroll up by Ps lines", [this]() { ParseString(*Parser, TEXT("Row0")); ParseString(*Parser, TEXT("\x1B[2;1H")); ParseString(*Parser, TEXT("Row1")); ParseString(*Parser, TEXT("\x1B[3;1H")); ParseString(*Parser, TEXT("Row2")); ParseString(*Parser, TEXT("\x1B[1S")); // SU 1 // Row0 should have scrolled off; Row1 should now be at viewport row 0. TestEqual(TEXT("Row1 at top"), GetCharAt(*Buffer, 0, 3), TEXT('1')); })
391 Вызывает It("SD: should scroll down by Ps lines", [this]() { ParseString(*Parser, TEXT("Row0")); ParseString(*Parser, TEXT("\x1B[2;1H")); ParseString(*Parser, TEXT("Row1")); ParseString(*Parser, TEXT("\x1B[1T")); // SD 1 // Row0 should now be at viewport row 1; viewport row 0 should be blank. TestEqual(TEXT("blank at top"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); TestEqual(TEXT("Row0 pushed down"), GetCharAt(*Buffer, 1, 3), TEXT('0')); })
```

<a id="sym-330191"></a>

## END_DEFINE_SPEC::__anon32d0d4432602::__anon32d0d4432702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 378 · function

```
END_DEFINE_SPEC::__anon32d0d4432602::__anon32d0d4432702()
```

Лямбда AST · строки 378–389

```
377 Захват лямбды — [this]
379 Вызывает ParseString(*Parser, TEXT("Row0"))
380 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
381 Вызывает ParseString(*Parser, TEXT("Row1"))
382 Вызывает ParseString(*Parser, TEXT("\x1B[3;1H"))
383 Вызывает ParseString(*Parser, TEXT("Row2"))
385 Вызывает ParseString(*Parser, TEXT("\x1B[1S"))
388 Вызывает TestEqual(TEXT("Row1 at top"), GetCharAt(*Buffer, 0, 3), TEXT('1'))
```

<a id="sym-330192"></a>

## END_DEFINE_SPEC::__anon32d0d4432602::__anon32d0d4432802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 392 · function

```
END_DEFINE_SPEC::__anon32d0d4432602::__anon32d0d4432802()
```

Лямбда AST · строки 392–402

```
391 Захват лямбды — [this]
393 Вызывает ParseString(*Parser, TEXT("Row0"))
394 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
395 Вызывает ParseString(*Parser, TEXT("Row1"))
397 Вызывает ParseString(*Parser, TEXT("\x1B[1T"))
400 Вызывает TestEqual(TEXT("blank at top"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
401 Вызывает TestEqual(TEXT("Row0 pushed down"), GetCharAt(*Buffer, 1, 3), TEXT('0'))
```

<a id="sym-330193"></a>

## END_DEFINE_SPEC::__anon32d0d4432902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 408 · function

```
END_DEFINE_SPEC::__anon32d0d4432902()
```

Лямбда AST · строки 408–564

```
407 Захват лямбды — [this]
409 Вызывает It("SGR 0: should reset all attributes", [this]() { ParseString(*Parser, TEXT("\x1B[1m")); // Bold ParseString(*Parser, TEXT("\x1B[31m")); // Red foreground ParseString(*Parser, TEXT("\x1B[0m")); // Reset TestEqual(TEXT("attributes reset"), Parser->CurrentAttributes, static_cast<uint8>(ETerminalAttribute::None)); TestEqual(TEXT("foreground reset"), Parser->CurrentForeground, FColor(212, 212, 212)); TestEqual(TEXT("background reset"), Parser->CurrentBackground, FColor(30, 30, 30)); })
420 Вызывает It("SGR 1: should set bold", [this]() { ParseString(*Parser, TEXT("\x1B[1m")); TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0); })
426 Вызывает It("SGR 2: should set dim", [this]() { ParseString(*Parser, TEXT("\x1B[2m")); TestTrue(TEXT("dim set"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) != 0); })
432 Вызывает It("SGR 3: should set italic", [this]() { ParseString(*Parser, TEXT("\x1B[3m")); TestTrue(TEXT("italic set"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) != 0); })
438 Вызывает It("SGR 4: should set underline", [this]() { ParseString(*Parser, TEXT("\x1B[4m")); TestTrue(TEXT("underline set"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) != 0); })
444 Вызывает It("SGR 7: should set inverse", [this]() { ParseString(*Parser, TEXT("\x1B[7m")); TestTrue(TEXT("inverse set"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) != 0); })
450 Вызывает It("SGR 9: should set strikethrough", [this]() { ParseString(*Parser, TEXT("\x1B[9m")); TestTrue(TEXT("strikethrough set"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) != 0); })
456 Вызывает It("SGR 22: should clear bold and dim", [this]() { ParseString(*Parser, TEXT("\x1B[1;2m")); // Bold + Dim ParseString(*Parser, TEXT("\x1B[22m")); // Normal intensity TestTrue(TEXT("bold cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) == 0); TestTrue(TEXT("dim cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) == 0); })
464 Вызывает It("SGR 23: should clear italic", [this]() { ParseString(*Parser, TEXT("\x1B[3m")); ParseString(*Parser, TEXT("\x1B[23m")); TestTrue(TEXT("italic cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) == 0); })
471 Вызывает It("SGR 24: should clear underline", [this]() { ParseString(*Parser, TEXT("\x1B[4m")); ParseString(*Parser, TEXT("\x1B[24m")); TestTrue(TEXT("underline cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) == 0); })
478 Вызывает It("SGR 27: should clear inverse", [this]() { ParseString(*Parser, TEXT("\x1B[7m")); ParseString(*Parser, TEXT("\x1B[27m")); TestTrue(TEXT("inverse cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) == 0); })
485 Вызывает It("SGR 29: should clear strikethrough", [this]() { ParseString(*Parser, TEXT("\x1B[9m")); ParseString(*Parser, TEXT("\x1B[29m")); TestTrue(TEXT("strikethrough cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) == 0); })
492 Вызывает It("SGR 31: should set red foreground", [this]() { ParseString(*Parser, TEXT("\x1B[31m")); TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1]); })
498 Вызывает It("SGR 42: should set green background", [this]() { ParseString(*Parser, TEXT("\x1B[42m")); TestEqual(TEXT("background is green"), Parser->CurrentBackground, Parser->AnsiPalette[2]); })
504 Вызывает It("SGR 91: should set bright red foreground", [this]() { ParseString(*Parser, TEXT("\x1B[91m")); TestEqual(TEXT("foreground is bright red"), Parser->CurrentForeground, Parser->AnsiPalette[9]); })
510 Вызывает It("SGR 102: should set bright green background", [this]() { ParseString(*Parser, TEXT("\x1B[102m")); TestEqual(TEXT("background is bright green"), Parser->CurrentBackground, Parser->AnsiPalette[10]); })
516 Вызывает It("SGR 39: should reset to default foreground", [this]() { ParseString(*Parser, TEXT("\x1B[31m")); // Red ParseString(*Parser, TEXT("\x1B[39m")); // Default TestEqual(TEXT("foreground default"), Parser->CurrentForeground, FColor(212, 212, 212)); })
523 Вызывает It("SGR 49: should reset to default background", [this]() { ParseString(*Parser, TEXT("\x1B[42m")); // Green bg ParseString(*Parser, TEXT("\x1B[49m")); // Default TestEqual(TEXT("background default"), Parser->CurrentBackground, FColor(30, 30, 30)); })
530 Вызывает It("SGR 38;5;N: should set 256-color foreground", [this]() { // Color 196 in 6x6x6 cube: index 196 = 16 + 180 => r=5, g=0, b=0 // r = (196 - 16) / 36 = 5, g = ((196 - 16) % 36) / 6 = 0, b = (196 - 16) % 6 = 0 // RGB = (255, 0, 0) ParseString(*Parser, TEXT("\x1B[38;5;196m")); TestEqual(TEXT("256-color R"), Parser->CurrentForeground.R, static_cast<uint8>(255)); TestEqual(TEXT("256-color G"), Parser->CurrentForeground.G, static_cast<uint8>(0)); TestEqual(TEXT("256-color B"), Parser->CurrentForeground.B, static_cast<uint8>(0)); })
541 Вызывает It("SGR 38;5;N: should handle grayscale ramp", [this]() { // Grayscale index 240: 8 + (240-232)*10 = 88 => RGB(88,88,88) ParseString(*Parser, TEXT("\x1B[38;5;240m")); TestEqual(TEXT("grayscale R"), Parser->CurrentForeground.R, static_cast<uint8>(88)); TestEqual(TEXT("grayscale G"), Parser->CurrentForeground.G, static_cast<uint8>(88)); TestEqual(TEXT("grayscale B"), Parser->CurrentForeground.B, static_cast<uint8>(88)); })
550 Вызывает It("SGR 38;2;R;G;B: should set truecolor foreground", [this]() { ParseString(*Parser, TEXT("\x1B[38;2;100;150;200m")); TestEqual(TEXT("truecolor R"), Parser->CurrentForeground.R, static_cast<uint8>(100)); TestEqual(TEXT("truecolor G"), Parser->CurrentForeground.G, static_cast<uint8>(150)); TestEqual(TEXT("truecolor B"), Parser->CurrentForeground.B, static_cast<uint8>(200)); })
558 Вызывает It("should handle multiple SGR params in one sequence", [this]() { ParseString(*Parser, TEXT("\x1B[1;31m")); // Bold + Red TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0); TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1]); })
```

<a id="sym-330194"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 410 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432a02()
```

Лямбда AST · строки 410–418

```
409 Захват лямбды — [this]
411 Вызывает ParseString(*Parser, TEXT("\x1B[1m"))
412 Вызывает ParseString(*Parser, TEXT("\x1B[31m"))
413 Вызывает ParseString(*Parser, TEXT("\x1B[0m"))
415 Вызывает TestEqual(TEXT("attributes reset"), Parser->CurrentAttributes, static_cast<uint8>(ETerminalAttribute::None))
416 Вызывает TestEqual(TEXT("foreground reset"), Parser->CurrentForeground, FColor(212, 212, 212))
417 Вызывает TestEqual(TEXT("background reset"), Parser->CurrentBackground, FColor(30, 30, 30))
```

<a id="sym-330195"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 421 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432b02()
```

Лямбда AST · строки 421–424

```
420 Захват лямбды — [this]
422 Вызывает ParseString(*Parser, TEXT("\x1B[1m"))
423 Вызывает TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0)
```

<a id="sym-330196"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 427 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432c02()
```

Лямбда AST · строки 427–430

```
426 Захват лямбды — [this]
428 Вызывает ParseString(*Parser, TEXT("\x1B[2m"))
429 Вызывает TestTrue(TEXT("dim set"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) != 0)
```

<a id="sym-330197"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 433 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432d02()
```

Лямбда AST · строки 433–436

```
432 Захват лямбды — [this]
434 Вызывает ParseString(*Parser, TEXT("\x1B[3m"))
435 Вызывает TestTrue(TEXT("italic set"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) != 0)
```

<a id="sym-330198"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 439 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432e02()
```

Лямбда AST · строки 439–442

```
438 Захват лямбды — [this]
440 Вызывает ParseString(*Parser, TEXT("\x1B[4m"))
441 Вызывает TestTrue(TEXT("underline set"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) != 0)
```

<a id="sym-330199"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 445 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4432f02()
```

Лямбда AST · строки 445–448

```
444 Захват лямбды — [this]
446 Вызывает ParseString(*Parser, TEXT("\x1B[7m"))
447 Вызывает TestTrue(TEXT("inverse set"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) != 0)
```

<a id="sym-330200"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 451 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433002()
```

Лямбда AST · строки 451–454

```
450 Захват лямбды — [this]
452 Вызывает ParseString(*Parser, TEXT("\x1B[9m"))
453 Вызывает TestTrue(TEXT("strikethrough set"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) != 0)
```

<a id="sym-330201"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 457 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433102()
```

Лямбда AST · строки 457–462

```
456 Захват лямбды — [this]
458 Вызывает ParseString(*Parser, TEXT("\x1B[1;2m"))
459 Вызывает ParseString(*Parser, TEXT("\x1B[22m"))
460 Вызывает TestTrue(TEXT("bold cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) == 0)
461 Вызывает TestTrue(TEXT("dim cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Dim) == 0)
```

<a id="sym-330202"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 465 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433202()
```

Лямбда AST · строки 465–469

```
464 Захват лямбды — [this]
466 Вызывает ParseString(*Parser, TEXT("\x1B[3m"))
467 Вызывает ParseString(*Parser, TEXT("\x1B[23m"))
468 Вызывает TestTrue(TEXT("italic cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Italic) == 0)
```

<a id="sym-330203"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 472 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433302()
```

Лямбда AST · строки 472–476

```
471 Захват лямбды — [this]
473 Вызывает ParseString(*Parser, TEXT("\x1B[4m"))
474 Вызывает ParseString(*Parser, TEXT("\x1B[24m"))
475 Вызывает TestTrue(TEXT("underline cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Underline) == 0)
```

<a id="sym-330204"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 479 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433402()
```

Лямбда AST · строки 479–483

```
478 Захват лямбды — [this]
480 Вызывает ParseString(*Parser, TEXT("\x1B[7m"))
481 Вызывает ParseString(*Parser, TEXT("\x1B[27m"))
482 Вызывает TestTrue(TEXT("inverse cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Inverse) == 0)
```

<a id="sym-330205"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 486 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433502()
```

Лямбда AST · строки 486–490

```
485 Захват лямбды — [this]
487 Вызывает ParseString(*Parser, TEXT("\x1B[9m"))
488 Вызывает ParseString(*Parser, TEXT("\x1B[29m"))
489 Вызывает TestTrue(TEXT("strikethrough cleared"), (Parser->CurrentAttributes & ETerminalAttribute::Strikethrough) == 0)
```

<a id="sym-330206"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 493 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433602()
```

Лямбда AST · строки 493–496

```
492 Захват лямбды — [this]
494 Вызывает ParseString(*Parser, TEXT("\x1B[31m"))
495 Вызывает TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1])
```

<a id="sym-330207"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 499 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433702()
```

Лямбда AST · строки 499–502

```
498 Захват лямбды — [this]
500 Вызывает ParseString(*Parser, TEXT("\x1B[42m"))
501 Вызывает TestEqual(TEXT("background is green"), Parser->CurrentBackground, Parser->AnsiPalette[2])
```

<a id="sym-330208"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 505 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433802()
```

Лямбда AST · строки 505–508

```
504 Захват лямбды — [this]
506 Вызывает ParseString(*Parser, TEXT("\x1B[91m"))
507 Вызывает TestEqual(TEXT("foreground is bright red"), Parser->CurrentForeground, Parser->AnsiPalette[9])
```

<a id="sym-330209"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 511 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433902()
```

Лямбда AST · строки 511–514

```
510 Захват лямбды — [this]
512 Вызывает ParseString(*Parser, TEXT("\x1B[102m"))
513 Вызывает TestEqual(TEXT("background is bright green"), Parser->CurrentBackground, Parser->AnsiPalette[10])
```

<a id="sym-330210"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 517 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433a02()
```

Лямбда AST · строки 517–521

```
516 Захват лямбды — [this]
518 Вызывает ParseString(*Parser, TEXT("\x1B[31m"))
519 Вызывает ParseString(*Parser, TEXT("\x1B[39m"))
520 Вызывает TestEqual(TEXT("foreground default"), Parser->CurrentForeground, FColor(212, 212, 212))
```

<a id="sym-330211"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 524 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433b02()
```

Лямбда AST · строки 524–528

```
523 Захват лямбды — [this]
525 Вызывает ParseString(*Parser, TEXT("\x1B[42m"))
526 Вызывает ParseString(*Parser, TEXT("\x1B[49m"))
527 Вызывает TestEqual(TEXT("background default"), Parser->CurrentBackground, FColor(30, 30, 30))
```

<a id="sym-330212"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 531 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433c02()
```

Лямбда AST · строки 531–539

```
530 Захват лямбды — [this]
535 Вызывает ParseString(*Parser, TEXT("\x1B[38;5;196m"))
536 Вызывает TestEqual(TEXT("256-color R"), Parser->CurrentForeground.R, static_cast<uint8>(255))
537 Вызывает TestEqual(TEXT("256-color G"), Parser->CurrentForeground.G, static_cast<uint8>(0))
538 Вызывает TestEqual(TEXT("256-color B"), Parser->CurrentForeground.B, static_cast<uint8>(0))
```

<a id="sym-330213"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 542 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433d02()
```

Лямбда AST · строки 542–548

```
541 Захват лямбды — [this]
544 Вызывает ParseString(*Parser, TEXT("\x1B[38;5;240m"))
545 Вызывает TestEqual(TEXT("grayscale R"), Parser->CurrentForeground.R, static_cast<uint8>(88))
546 Вызывает TestEqual(TEXT("grayscale G"), Parser->CurrentForeground.G, static_cast<uint8>(88))
547 Вызывает TestEqual(TEXT("grayscale B"), Parser->CurrentForeground.B, static_cast<uint8>(88))
```

<a id="sym-330214"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 551 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433e02()
```

Лямбда AST · строки 551–556

```
550 Захват лямбды — [this]
552 Вызывает ParseString(*Parser, TEXT("\x1B[38;2;100;150;200m"))
553 Вызывает TestEqual(TEXT("truecolor R"), Parser->CurrentForeground.R, static_cast<uint8>(100))
554 Вызывает TestEqual(TEXT("truecolor G"), Parser->CurrentForeground.G, static_cast<uint8>(150))
555 Вызывает TestEqual(TEXT("truecolor B"), Parser->CurrentForeground.B, static_cast<uint8>(200))
```

<a id="sym-330215"></a>

## END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 559 · function

```
END_DEFINE_SPEC::__anon32d0d4432902::__anon32d0d4433f02()
```

Лямбда AST · строки 559–563

```
558 Захват лямбды — [this]
560 Вызывает ParseString(*Parser, TEXT("\x1B[1;31m"))
561 Вызывает TestTrue(TEXT("bold set"), (Parser->CurrentAttributes & ETerminalAttribute::Bold) != 0)
562 Вызывает TestEqual(TEXT("foreground is red"), Parser->CurrentForeground, Parser->AnsiPalette[1])
```

<a id="sym-330216"></a>

## END_DEFINE_SPEC::__anon32d0d4434002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 569 · function

```
END_DEFINE_SPEC::__anon32d0d4434002()
```

Лямбда AST · строки 569–613

```
568 Захват лямбды — [this]
570 Вызывает It("should set scroll region with CSI Ps;Ps r", [this]() { ParseString(*Parser, TEXT("\x1B[5;20r")); // Set region rows 5-20 (1-based) TestEqual(TEXT("scroll region top"), Parser->ScrollRegionTop, 4); TestEqual(TEXT("scroll region bottom"), Parser->ScrollRegionBottom, 19); })
577 Вызывает It("should scroll only within region on LF at bottom", [this]() { // Set scroll region to rows 2-4 (1-based), i.e. viewport rows 1-3. ParseString(*Parser, TEXT("\x1B[2;4r")); // Write text in the region. ParseString(*Parser, TEXT("\x1B[2;1H")); // row 2 (viewport 1) ParseString(*Parser, TEXT("Line1")); ParseString(*Parser, TEXT("\x1B[3;1H")); // row 3 (viewport 2) ParseString(*Parser, TEXT("Line2")); ParseString(*Parser, TEXT("\x1B[4;1H")); // row 4 (viewport 3) - bottom of region ParseString(*Parser, TEXT("Line3")); // Write something on row 1 (above region) that should not scroll. ParseString(*Parser, TEXT("\x1B[1;1H")); ParseString(*Parser, TEXT("Above")); // Move cursor to bottom of region and LF. ParseString(*Parser, TEXT("\x1B[4;1H")); ParseBytes(*Parser, { 0x0A }); // LF // "Above" on row 0 should be untouched. TestEqual(TEXT("row above region preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A')); // Line1 should have scrolled off; Line2 should now be at viewport row 1. TestEqual(TEXT("Line2 scrolled up"), GetCharAt(*Buffer, 1, 4), TEXT('2')); })
605 Вызывает It("should restore full-screen scrolling with CSI r (no params)", [this]() { ParseString(*Parser, TEXT("\x1B[5;20r")); ParseString(*Parser, TEXT("\x1B[r")); // Reset // No-param DECSTBM defaults to 1;ViewportRows, setting the region to the full viewport. TestEqual(TEXT("scroll region top reset"), Parser->ScrollRegionTop, 0); TestEqual(TEXT("scroll region bottom reset"), Parser->ScrollRegionBottom, 23); })
```

<a id="sym-330217"></a>

## END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 571 · function

```
END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434102()
```

Лямбда AST · строки 571–575

```
570 Захват лямбды — [this]
572 Вызывает ParseString(*Parser, TEXT("\x1B[5;20r"))
573 Вызывает TestEqual(TEXT("scroll region top"), Parser->ScrollRegionTop, 4)
574 Вызывает TestEqual(TEXT("scroll region bottom"), Parser->ScrollRegionBottom, 19)
```

<a id="sym-330218"></a>

## END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 578 · function

```
END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434202()
```

Лямбда AST · строки 578–603

```
577 Захват лямбды — [this]
580 Вызывает ParseString(*Parser, TEXT("\x1B[2;4r"))
583 Вызывает ParseString(*Parser, TEXT("\x1B[2;1H"))
584 Вызывает ParseString(*Parser, TEXT("Line1"))
585 Вызывает ParseString(*Parser, TEXT("\x1B[3;1H"))
586 Вызывает ParseString(*Parser, TEXT("Line2"))
587 Вызывает ParseString(*Parser, TEXT("\x1B[4;1H"))
588 Вызывает ParseString(*Parser, TEXT("Line3"))
591 Вызывает ParseString(*Parser, TEXT("\x1B[1;1H"))
592 Вызывает ParseString(*Parser, TEXT("Above"))
595 Вызывает ParseString(*Parser, TEXT("\x1B[4;1H"))
596 Вызывает ParseBytes(*Parser, { 0x0A })
599 Вызывает TestEqual(TEXT("row above region preserved"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
602 Вызывает TestEqual(TEXT("Line2 scrolled up"), GetCharAt(*Buffer, 1, 4), TEXT('2'))
```

<a id="sym-330219"></a>

## END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 606 · function

```
END_DEFINE_SPEC::__anon32d0d4434002::__anon32d0d4434302()
```

Лямбда AST · строки 606–612

```
605 Захват лямбды — [this]
607 Вызывает ParseString(*Parser, TEXT("\x1B[5;20r"))
608 Вызывает ParseString(*Parser, TEXT("\x1B[r"))
610 Вызывает TestEqual(TEXT("scroll region top reset"), Parser->ScrollRegionTop, 0)
611 Вызывает TestEqual(TEXT("scroll region bottom reset"), Parser->ScrollRegionBottom, 23)
```

<a id="sym-330220"></a>

## END_DEFINE_SPEC::__anon32d0d4434402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 618 · function

```
END_DEFINE_SPEC::__anon32d0d4434402()
```

Лямбда AST · строки 618–703

```
617 Захват лямбды — [this]
619 Вызывает It("DECSET ?1 / DECRST ?1: application/normal cursor keys", [this]() { ParseString(*Parser, TEXT("\x1B[?1h")); // DECSET TestTrue(TEXT("application cursor keys on"), Parser->bApplicationCursorKeys); ParseString(*Parser, TEXT("\x1B[?1l")); // DECRST TestFalse(TEXT("application cursor keys off"), Parser->bApplicationCursorKeys); })
627 Вызывает It("DECSET ?25 / DECRST ?25: show/hide cursor", [this]() { ParseString(*Parser, TEXT("\x1B[?25l")); // Hide TestFalse(TEXT("cursor hidden"), Parser->bCursorVisible); ParseString(*Parser, TEXT("\x1B[?25h")); // Show TestTrue(TEXT("cursor shown"), Parser->bCursorVisible); })
635 Вызывает It("DECSET ?2004 / DECRST ?2004: bracketed paste mode", [this]() { ParseString(*Parser, TEXT("\x1B[?2004h")); // Enable TestTrue(TEXT("bracketed paste on"), Parser->bBracketedPaste); ParseString(*Parser, TEXT("\x1B[?2004l")); // Disable TestFalse(TEXT("bracketed paste off"), Parser->bBracketedPaste); })
643 Вызывает It("DECSET ?1049 / DECRST ?1049: alternate screen buffer", [this]() { ParseString(*Parser, TEXT("Main")); ParseString(*Parser, TEXT("\x1B[?1049h")); // Switch to alt buffer TestTrue(TEXT("alt buffer active"), Buffer->IsAlternateBufferActive()); ParseString(*Parser, TEXT("\x1B[?1049l")); // Restore main buffer TestFalse(TEXT("main buffer restored"), Buffer->IsAlternateBufferActive()); TestEqual(TEXT("main content preserved"), GetCharAt(*Buffer, 0, 0), TEXT('M')); })
654 Вызывает It("DECSET ?2026 / DECRST ?2026: synchronized output", [this]() { ParseString(*Parser, TEXT("\x1B[?2026h")); TestTrue(TEXT("synchronized output on"), Parser->bSynchronizedOutput); ParseString(*Parser, TEXT("\x1B[?2026l")); TestFalse(TEXT("synchronized output off"), Parser->bSynchronizedOutput); })
662 Вызывает It("DECSET ?1000 / DECRST ?1000: normal mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1000h")); TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal); ParseString(*Parser, TEXT("\x1B[?1000l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); })
670 Вызывает It("DECSET ?1002 / DECRST ?1002: button-event mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1002h")); TestTrue(TEXT("button-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::ButtonEvent); ParseString(*Parser, TEXT("\x1B[?1002l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); })
678 Вызывает It("DECSET ?1003 / DECRST ?1003: any-event mouse tracking", [this]() { ParseString(*Parser, TEXT("\x1B[?1003h")); TestTrue(TEXT("any-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Any); ParseString(*Parser, TEXT("\x1B[?1003l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); })
686 Вызывает It("DECSET ?1006 / DECRST ?1006: SGR extended mouse encoding", [this]() { ParseString(*Parser, TEXT("\x1B[?1006h")); TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding); ParseString(*Parser, TEXT("\x1B[?1006l")); TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding); })
694 Вызывает It("should set multiple modes in one sequence", [this]() { ParseString(*Parser, TEXT("\x1B[?1000;1006h")); TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal); TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding); ParseString(*Parser, TEXT("\x1B[?1000;1006l")); TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None); TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding); })
```

<a id="sym-330221"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 620 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434502()
```

Лямбда AST · строки 620–625

```
619 Захват лямбды — [this]
621 Вызывает ParseString(*Parser, TEXT("\x1B[?1h"))
622 Вызывает TestTrue(TEXT("application cursor keys on"), Parser->bApplicationCursorKeys)
623 Вызывает ParseString(*Parser, TEXT("\x1B[?1l"))
624 Вызывает TestFalse(TEXT("application cursor keys off"), Parser->bApplicationCursorKeys)
```

<a id="sym-330222"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 628 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434602()
```

Лямбда AST · строки 628–633

```
627 Захват лямбды — [this]
629 Вызывает ParseString(*Parser, TEXT("\x1B[?25l"))
630 Вызывает TestFalse(TEXT("cursor hidden"), Parser->bCursorVisible)
631 Вызывает ParseString(*Parser, TEXT("\x1B[?25h"))
632 Вызывает TestTrue(TEXT("cursor shown"), Parser->bCursorVisible)
```

<a id="sym-330223"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 636 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434702()
```

Лямбда AST · строки 636–641

```
635 Захват лямбды — [this]
637 Вызывает ParseString(*Parser, TEXT("\x1B[?2004h"))
638 Вызывает TestTrue(TEXT("bracketed paste on"), Parser->bBracketedPaste)
639 Вызывает ParseString(*Parser, TEXT("\x1B[?2004l"))
640 Вызывает TestFalse(TEXT("bracketed paste off"), Parser->bBracketedPaste)
```

<a id="sym-330224"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 644 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434802()
```

Лямбда AST · строки 644–652

```
643 Захват лямбды — [this]
645 Вызывает ParseString(*Parser, TEXT("Main"))
646 Вызывает ParseString(*Parser, TEXT("\x1B[?1049h"))
647 Вызывает TestTrue(TEXT("alt buffer active"), Buffer->IsAlternateBufferActive())
649 Вызывает ParseString(*Parser, TEXT("\x1B[?1049l"))
650 Вызывает TestFalse(TEXT("main buffer restored"), Buffer->IsAlternateBufferActive())
651 Вызывает TestEqual(TEXT("main content preserved"), GetCharAt(*Buffer, 0, 0), TEXT('M'))
```

<a id="sym-330225"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 655 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434902()
```

Лямбда AST · строки 655–660

```
654 Захват лямбды — [this]
656 Вызывает ParseString(*Parser, TEXT("\x1B[?2026h"))
657 Вызывает TestTrue(TEXT("synchronized output on"), Parser->bSynchronizedOutput)
658 Вызывает ParseString(*Parser, TEXT("\x1B[?2026l"))
659 Вызывает TestFalse(TEXT("synchronized output off"), Parser->bSynchronizedOutput)
```

<a id="sym-330226"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 663 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434a02()
```

Лямбда AST · строки 663–668

```
662 Захват лямбды — [this]
664 Вызывает ParseString(*Parser, TEXT("\x1B[?1000h"))
665 Вызывает TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal)
666 Вызывает ParseString(*Parser, TEXT("\x1B[?1000l"))
667 Вызывает TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None)
```

<a id="sym-330227"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 671 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434b02()
```

Лямбда AST · строки 671–676

```
670 Захват лямбды — [this]
672 Вызывает ParseString(*Parser, TEXT("\x1B[?1002h"))
673 Вызывает TestTrue(TEXT("button-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::ButtonEvent)
674 Вызывает ParseString(*Parser, TEXT("\x1B[?1002l"))
675 Вызывает TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None)
```

<a id="sym-330228"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 679 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434c02()
```

Лямбда AST · строки 679–684

```
678 Захват лямбды — [this]
680 Вызывает ParseString(*Parser, TEXT("\x1B[?1003h"))
681 Вызывает TestTrue(TEXT("any-event tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Any)
682 Вызывает ParseString(*Parser, TEXT("\x1B[?1003l"))
683 Вызывает TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None)
```

<a id="sym-330229"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 687 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434d02()
```

Лямбда AST · строки 687–692

```
686 Захват лямбды — [this]
688 Вызывает ParseString(*Parser, TEXT("\x1B[?1006h"))
689 Вызывает TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding)
690 Вызывает ParseString(*Parser, TEXT("\x1B[?1006l"))
691 Вызывает TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding)
```

<a id="sym-330230"></a>

## END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 695 · function

```
END_DEFINE_SPEC::__anon32d0d4434402::__anon32d0d4434e02()
```

Лямбда AST · строки 695–702

```
694 Захват лямбды — [this]
696 Вызывает ParseString(*Parser, TEXT("\x1B[?1000;1006h"))
697 Вызывает TestTrue(TEXT("normal tracking on"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::Normal)
698 Вызывает TestTrue(TEXT("SGR encoding on"), Parser->bSGRMouseEncoding)
699 Вызывает ParseString(*Parser, TEXT("\x1B[?1000;1006l"))
700 Вызывает TestTrue(TEXT("tracking off"), Parser->MouseTrackingMode == FVTParser::EMouseTrackingMode::None)
701 Вызывает TestFalse(TEXT("SGR encoding off"), Parser->bSGRMouseEncoding)
```

<a id="sym-330231"></a>

## END_DEFINE_SPEC::__anon32d0d4434f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 708 · function

```
END_DEFINE_SPEC::__anon32d0d4434f02()
```

Лямбда AST · строки 708–726

```
707 Захват лямбды — [this]
709 Вызывает It("OSC 0: should set window title (BEL terminated)", [this]() { ParseString(*Parser, TEXT("\x1B]0;My Title\x07")); TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("My Title")); })
715 Вызывает It("OSC 2: should set window title (BEL terminated)", [this]() { ParseString(*Parser, TEXT("\x1B]2;Another Title\x07")); TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("Another Title")); })
721 Вызывает It("OSC: should accept ST terminator (ESC backslash)", [this]() { ParseString(*Parser, TEXT("\x1B]0;ST Title\x1B\\")); TestEqual(TEXT("window title via ST"), Parser->WindowTitle, TEXT("ST Title")); })
```

<a id="sym-330232"></a>

## END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 710 · function

```
END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435002()
```

Лямбда AST · строки 710–713

```
709 Захват лямбды — [this]
711 Вызывает ParseString(*Parser, TEXT("\x1B]0;My Title\x07"))
712 Вызывает TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("My Title"))
```

<a id="sym-330233"></a>

## END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 716 · function

```
END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435102()
```

Лямбда AST · строки 716–719

```
715 Захват лямбды — [this]
717 Вызывает ParseString(*Parser, TEXT("\x1B]2;Another Title\x07"))
718 Вызывает TestEqual(TEXT("window title"), Parser->WindowTitle, TEXT("Another Title"))
```

<a id="sym-330234"></a>

## END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 722 · function

```
END_DEFINE_SPEC::__anon32d0d4434f02::__anon32d0d4435202()
```

Лямбда AST · строки 722–725

```
721 Захват лямбды — [this]
723 Вызывает ParseString(*Parser, TEXT("\x1B]0;ST Title\x1B\\"))
724 Вызывает TestEqual(TEXT("window title via ST"), Parser->WindowTitle, TEXT("ST Title"))
```

<a id="sym-330235"></a>

## END_DEFINE_SPEC::__anon32d0d4435302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 731 · function

```
END_DEFINE_SPEC::__anon32d0d4435302()
```

Лямбда AST · строки 731–754

```
730 Захват лямбды — [this]
732 Вызывает It("DSR 5n: should report status OK", [this]() { ParseString(*Parser, TEXT("\x1B[5n")); FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num()); TestTrue(TEXT("response contains 0n"), Response.Contains(TEXT("0n"))); })
739 Вызывает It("DSR 6n: should report cursor position (1-based)", [this]() { Buffer->Cursor.Row = 4; Buffer->Cursor.Column = 9; ParseString(*Parser, TEXT("\x1B[6n")); FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num()); // Should report row 5, column 10 (1-based). TestTrue(TEXT("response contains 5;10R"), Response.Contains(TEXT("5;10R"))); })
749 Вызывает It("Primary DA: should return a response", [this]() { ParseString(*Parser, TEXT("\x1B[c")); TestTrue(TEXT("response buffer not empty"), Parser->ResponseBuffer.Num() > 0); })
```

<a id="sym-330236"></a>

## END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 733 · function

```
END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435402()
```

Лямбда AST · строки 733–737

```
732 Захват лямбды — [this]
734 Вызывает ParseString(*Parser, TEXT("\x1B[5n"))
735 Объявляет — FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num());
736 Вызывает TestTrue(TEXT("response contains 0n"), Response.Contains(TEXT("0n")))
```

<a id="sym-330237"></a>

## END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 740 · function

```
END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435502()
```

Лямбда AST · строки 740–747

```
739 Захват лямбды — [this]
741 Записывает в Buffer->Cursor.Row значение 4
742 Записывает в Buffer->Cursor.Column значение 9
743 Вызывает ParseString(*Parser, TEXT("\x1B[6n"))
744 Объявляет — FString Response(reinterpret_cast<const char*>(Parser->ResponseBuffer.GetData()), Parser->ResponseBuffer.Num());
746 Вызывает TestTrue(TEXT("response contains 5;10R"), Response.Contains(TEXT("5;10R")))
```

<a id="sym-330238"></a>

## END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 750 · function

```
END_DEFINE_SPEC::__anon32d0d4435302::__anon32d0d4435602()
```

Лямбда AST · строки 750–753

```
749 Захват лямбды — [this]
751 Вызывает ParseString(*Parser, TEXT("\x1B[c"))
752 Вызывает TestTrue(TEXT("response buffer not empty"), Parser->ResponseBuffer.Num() > 0)
```

<a id="sym-330239"></a>

## END_DEFINE_SPEC::__anon32d0d4435702

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 759 · function

```
END_DEFINE_SPEC::__anon32d0d4435702()
```

Лямбда AST · строки 759–810

```
758 Захват лямбды — [this]
760 Вызывает It("ESC 7 / ESC 8: should save and restore cursor position", [this]() { Buffer->Cursor.Row = 5; Buffer->Cursor.Column = 10; ParseString(*Parser, TEXT("\x1B\x37")); // ESC 7 (DECSC) Buffer->Cursor.Row = 0; Buffer->Cursor.Column = 0; ParseString(*Parser, TEXT("\x1B\x38")); // ESC 8 (DECRC) TestEqual(TEXT("restored row"), Buffer->Cursor.Row, 5); TestEqual(TEXT("restored column"), Buffer->Cursor.Column, 10); })
774 Вызывает It("ESC H: should set tab stop at current column", [this]() { // Clear all tab stops first. ParseString(*Parser, TEXT("\x1B[3g")); // Set a tab stop at column 5. Buffer->Cursor.Column = 5; ParseString(*Parser, TEXT("\x1BH")); // HTS // Move to column 0 and tab. Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT TestEqual(TEXT("tab to custom stop"), Buffer->Cursor.Column, 5); })
789 Вызывает It("CSI 0g: should clear tab stop at current column", [this]() { // Default tab stops at every 8 columns. Buffer->Cursor.Column = 8; ParseString(*Parser, TEXT("\x1B[0g")); // Clear tab at column 8 Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT // Should skip column 8 and go to 16. TestEqual(TEXT("tab skips cleared stop"), Buffer->Cursor.Column, 16); })
801 Вызывает It("CSI 3g: should clear all tab stops", [this]() { ParseString(*Parser, TEXT("\x1B[3g")); Buffer->Cursor.Column = 0; ParseBytes(*Parser, { 0x09 }); // HT // No tab stops - should go to last column. TestEqual(TEXT("tab goes to end"), Buffer->Cursor.Column, 79); })
```

<a id="sym-330240"></a>

## END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435802

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 761 · function

```
END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435802()
```

Лямбда AST · строки 761–772

```
760 Захват лямбды — [this]
762 Записывает в Buffer->Cursor.Row значение 5
763 Записывает в Buffer->Cursor.Column значение 10
764 Вызывает ParseString(*Parser, TEXT("\x1B\x37"))
766 Записывает в Buffer->Cursor.Row значение 0
767 Записывает в Buffer->Cursor.Column значение 0
768 Вызывает ParseString(*Parser, TEXT("\x1B\x38"))
770 Вызывает TestEqual(TEXT("restored row"), Buffer->Cursor.Row, 5)
771 Вызывает TestEqual(TEXT("restored column"), Buffer->Cursor.Column, 10)
```

<a id="sym-330241"></a>

## END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435902

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 775 · function

```
END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435902()
```

Лямбда AST · строки 775–787

```
774 Захват лямбды — [this]
777 Вызывает ParseString(*Parser, TEXT("\x1B[3g"))
780 Записывает в Buffer->Cursor.Column значение 5
781 Вызывает ParseString(*Parser, TEXT("\x1BH"))
784 Записывает в Buffer->Cursor.Column значение 0
785 Вызывает ParseBytes(*Parser, { 0x09 })
786 Вызывает TestEqual(TEXT("tab to custom stop"), Buffer->Cursor.Column, 5)
```

<a id="sym-330242"></a>

## END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435a02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 790 · function

```
END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435a02()
```

Лямбда AST · строки 790–799

```
789 Захват лямбды — [this]
792 Записывает в Buffer->Cursor.Column значение 8
793 Вызывает ParseString(*Parser, TEXT("\x1B[0g"))
795 Записывает в Buffer->Cursor.Column значение 0
796 Вызывает ParseBytes(*Parser, { 0x09 })
798 Вызывает TestEqual(TEXT("tab skips cleared stop"), Buffer->Cursor.Column, 16)
```

<a id="sym-330243"></a>

## END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435b02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 802 · function

```
END_DEFINE_SPEC::__anon32d0d4435702::__anon32d0d4435b02()
```

Лямбда AST · строки 802–809

```
801 Захват лямбды — [this]
803 Вызывает ParseString(*Parser, TEXT("\x1B[3g"))
805 Записывает в Buffer->Cursor.Column значение 0
806 Вызывает ParseBytes(*Parser, { 0x09 })
808 Вызывает TestEqual(TEXT("tab goes to end"), Buffer->Cursor.Column, 79)
```

<a id="sym-330244"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 815 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02()
```

Лямбда AST · строки 815–855

```
814 Захват лямбды — [this]
816 Вызывает It("should decode 2-byte sequence (U+00E9, e with acute)", [this]() { const uint8 Bytes[] = { 0xC3, 0xA9 }; ParseBytes(*Parser, Bytes); TestEqual(TEXT("character is e-acute"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x00E9)); })
823 Вызывает It("should decode 3-byte sequence (U+2713, check mark)", [this]() { const uint8 Bytes[] = { 0xE2, 0x9C, 0x93 }; ParseBytes(*Parser, Bytes); TestEqual(TEXT("character is check mark"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x2713)); })
830 Вызывает It("should decode 4-byte sequence (U+1F600, emoji)", [this]() { const uint8 Bytes[] = { 0xF0, 0x9F, 0x98, 0x80 }; ParseBytes(*Parser, Bytes); // 4-byte codepoints on platforms with 16-bit TCHAR get stored as surrogate pairs // or implementation-defined. Just verify no crash and cursor advanced. TestTrue(TEXT("cursor advanced"), Buffer->Cursor.Column >= 1); })
839 Вызывает It("should recover from invalid continuation byte", [this]() { // Start a 2-byte sequence, then send an ASCII char instead of continuation. const uint8 Bytes[] = { 0xC3, 0x41 }; // 0xC3 expects continuation, 0x41 = 'A' ParseBytes(*Parser, Bytes); // Should recover and print 'A'. TestEqual(TEXT("recovered with A"), GetCharAt(*Buffer, 0, 0), TEXT('A')); })
848 Вызывает It("should reject overlong encoding (C0 80 = overlong NUL)", [this]() { const uint8 Bytes[] = { 0xC0, 0x80, 0x41 }; // Overlong NUL, then 'A' ParseBytes(*Parser, Bytes); // Overlong should be rejected. 'A' should be at column 0. TestEqual(TEXT("overlong rejected, A printed"), GetCharAt(*Buffer, 0, 0), TEXT('A')); })
```

<a id="sym-330245"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435d02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 817 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435d02()
```

Лямбда AST · строки 817–821

```
816 Захват лямбды — [this]
818 Объявляет — const uint8 Bytes[] = { 0xC3, 0xA9 };
819 Вызывает ParseBytes(*Parser, Bytes)
820 Вызывает TestEqual(TEXT("character is e-acute"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x00E9))
```

<a id="sym-330246"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435e02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 824 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435e02()
```

Лямбда AST · строки 824–828

```
823 Захват лямбды — [this]
825 Объявляет — const uint8 Bytes[] = { 0xE2, 0x9C, 0x93 };
826 Вызывает ParseBytes(*Parser, Bytes)
827 Вызывает TestEqual(TEXT("character is check mark"), GetCharAt(*Buffer, 0, 0), static_cast<TCHAR>(0x2713))
```

<a id="sym-330247"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435f02

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 831 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4435f02()
```

Лямбда AST · строки 831–837

```
830 Захват лямбды — [this]
832 Объявляет — const uint8 Bytes[] = { 0xF0, 0x9F, 0x98, 0x80 };
833 Вызывает ParseBytes(*Parser, Bytes)
836 Вызывает TestTrue(TEXT("cursor advanced"), Buffer->Cursor.Column >= 1)
```

<a id="sym-330248"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4436002

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 840 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4436002()
```

Лямбда AST · строки 840–846

```
839 Захват лямбды — [this]
842 Объявляет — const uint8 Bytes[] = { 0xC3, 0x41 };
843 Вызывает ParseBytes(*Parser, Bytes)
845 Вызывает TestEqual(TEXT("recovered with A"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
```

<a id="sym-330249"></a>

## END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4436102

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 849 · function

```
END_DEFINE_SPEC::__anon32d0d4435c02::__anon32d0d4436102()
```

Лямбда AST · строки 849–854

```
848 Захват лямбды — [this]
850 Объявляет — const uint8 Bytes[] = { 0xC0, 0x80, 0x41 };
851 Вызывает ParseBytes(*Parser, Bytes)
853 Вызывает TestEqual(TEXT("overlong rejected, A printed"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
```

<a id="sym-330250"></a>

## END_DEFINE_SPEC::__anon32d0d4436202

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 860 · function

```
END_DEFINE_SPEC::__anon32d0d4436202()
```

Лямбда AST · строки 860–896

```
859 Захват лямбды — [this]
861 Вызывает It("CAN mid-sequence should return to ground state", [this]() { // Start a CSI sequence, then CAN, then print. const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x18, 0x41 }; // ESC [ 1 CAN A ParseBytes(*Parser, Bytes); // 'A' should be printed normally. TestEqual(TEXT("A printed after CAN"), GetCharAt(*Buffer, 0, 0), TEXT('A')); })
870 Вызывает It("SUB mid-sequence should return to ground state", [this]() { const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x1A, 0x42 }; // ESC [ 1 SUB B ParseBytes(*Parser, Bytes); TestEqual(TEXT("B printed after SUB"), GetCharAt(*Buffer, 0, 0), TEXT('B')); })
877 Вызывает It("ESC mid-sequence should start new escape sequence", [this]() { // ESC [ 1 ESC [ 2 J - the first CSI is abandoned, second is ED 2. ParseString(*Parser, TEXT("Hello")); ParseString(*Parser, TEXT("\x1B[1\x1B[2J")); // ED 2 should have cleared the display. TestEqual(TEXT("display cleared"), GetCharAt(*Buffer, 0, 0), TEXT(' ')); })
887 Вызывает It("malformed CSI with private marker mid-params should be ignored", [this]() { // CSI 1 ? 2 m - a '?' appearing after the first parameter position // triggers CSI ignore per the Williams spec (0x3C-0x3F after first pos). ParseString(*Parser, TEXT("\x1B[1?2m")); ParseString(*Parser, TEXT("X")); // After the ignored sequence, 'X' should print normally. TestEqual(TEXT("X printed after ignored CSI"), GetCharAt(*Buffer, 0, 0), TEXT('X')); })
```

<a id="sym-330251"></a>

## END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436302

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 862 · function

```
END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436302()
```

Лямбда AST · строки 862–868

```
861 Захват лямбды — [this]
864 Объявляет — const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x18, 0x41 };
865 Вызывает ParseBytes(*Parser, Bytes)
867 Вызывает TestEqual(TEXT("A printed after CAN"), GetCharAt(*Buffer, 0, 0), TEXT('A'))
```

<a id="sym-330252"></a>

## END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436402

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 871 · function

```
END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436402()
```

Лямбда AST · строки 871–875

```
870 Захват лямбды — [this]
872 Объявляет — const uint8 Bytes[] = { 0x1B, 0x5B, 0x31, 0x1A, 0x42 };
873 Вызывает ParseBytes(*Parser, Bytes)
874 Вызывает TestEqual(TEXT("B printed after SUB"), GetCharAt(*Buffer, 0, 0), TEXT('B'))
```

<a id="sym-330253"></a>

## END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436502

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 878 · function

```
END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436502()
```

Лямбда AST · строки 878–885

```
877 Захват лямбды — [this]
880 Вызывает ParseString(*Parser, TEXT("Hello"))
881 Вызывает ParseString(*Parser, TEXT("\x1B[1\x1B[2J"))
884 Вызывает TestEqual(TEXT("display cleared"), GetCharAt(*Buffer, 0, 0), TEXT(' '))
```

<a id="sym-330254"></a>

## END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436602

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/VTParserTests.cpp, строка 888 · function

```
END_DEFINE_SPEC::__anon32d0d4436202::__anon32d0d4436602()
```

Лямбда AST · строки 888–895

```
887 Захват лямбды — [this]
891 Вызывает ParseString(*Parser, TEXT("\x1B[1?2m"))
892 Вызывает ParseString(*Parser, TEXT("X"))
894 Вызывает TestEqual(TEXT("X printed after ignored CSI"), GetCharAt(*Buffer, 0, 0), TEXT('X'))
```

<a id="sym-330255"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/TetMeshing/Source/TetMeshing/Private/TetMeshingPlugin.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogTetMeshing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-330256"></a>

## FTetMeshingPlugin::StartupModule

Plugins/Experimental/TetMeshing/Source/TetMeshing/Private/TetMeshingPlugin.cpp, строка 15 · prototype

```
void FTetMeshingPlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-330257"></a>

## FTetMeshingPlugin::ShutdownModule

Plugins/Experimental/TetMeshing/Source/TetMeshing/Private/TetMeshingPlugin.cpp, строка 16 · prototype

```
void FTetMeshingPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0331.md#sym-330259)

<a id="sym-330258"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/TetMeshing/Source/TetMeshing/Private/TetMeshingPlugin.cpp, строка 19 · function

```
IMPLEMENT_MODULE(FTetMeshingPlugin,TetMeshing)
```

Границы Ctags · строки 19–26

```
24 Пустое тело функции.
```

<a id="sym-330259"></a>

## FTetMeshingPlugin::ShutdownModule

Plugins/Experimental/TetMeshing/Source/TetMeshing/Private/TetMeshingPlugin.cpp, строка 29 · function

```
void FTetMeshingPlugin::ShutdownModule()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-330260"></a>

## UE::Geometry::TIsosurfaceStuffing::Generate

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 41 · function

```
TIsosurfaceStuffing & UE::Geometry::TIsosurfaceStuffing::Generate()
```

Границы Ctags · строки 41–112

```
43 Объявляет — TVec3 DimsFloat = Bounds.GetSize() / CellSize;
44 Объявляет — FIntVector3 Dims;
45 Цикл — for (int32 DimIdx = 0; DimIdx < 3; ++DimIdx)
47   Записывает в Dims[DimIdx] значение FMath::CeilToInt32(DimsFloat[DimIdx]) + 1
51 Цикл — for (int32 X = 0; X < Dims.X; ++X)
53   Цикл — for (int32 Y = 0; Y < Dims.Y; ++Y)
55     Цикл — for (int32 Z = 0; Z < Dims.Z; ++Z)
57       Объявляет — FIntVector3 CenterA(X, Y, Z);
58       Объявляет — FGridPt GridA(CenterA, true);
59       Объявляет — FGridPtData CenterData[2];
60       Объявляет — TVec3 CenterPos[2];
61       Объявляет — FGridPtData CornerData[4];
62       Объявляет — TVec3 CornerPos[4];
63       Записывает в CenterData[0] значение GetGridPtData(GridA, CenterPos[0], true)
68       Цикл — for (int32 DimIdx = 0; DimIdx < 3; ++DimIdx)
70         Объявляет — FIntVector3 CenterB = CenterA;
71         Обновляет CenterB[DimIdx] операцией += с 1
72         Если (CenterB[DimIdx] >= Dims[DimIdx])
74           Переходит к следующей итерации — continue;
76         Объявляет — FGridPt GridB(CenterB, true);
77         Записывает в CenterData[1] значение GetGridPtData(GridB, CenterPos[1], true)
78         Объявляет — int32 XDim = (DimIdx + 1) % 3;
79         Объявляет — int32 YDim = (DimIdx + 2) % 3;
80         Объявляет — FGridPt CornerPts[4];
81         Цикл — for (int32 CornerIdx = 0; CornerIdx < 4; ++CornerIdx)
83           Объявляет — int32 DY = (CornerIdx & 2) >> 1;
84           Объявляет — int32 DX = DY ^ (CornerIdx & 1);
86           Объявляет — FIntVector Corner = CenterB;
87           Обновляет Corner[XDim] операцией += с DX
88           Обновляет Corner[YDim] операцией += с DY
89           Записывает в CornerPts[CornerIdx] значение FGridPt(Corner, false)
90           Записывает в CornerData[CornerIdx] значение GetGridPtData(CornerPts[CornerIdx], CornerPos[CornerIdx], true)
92         Объявляет — FGridPtData Data[4];
93         Записывает в Data[0] значение CenterData[0]
94         Записывает в Data[1] значение CenterData[1]
95         Объявляет — FGridPt Pts[4];
96         Записывает в Pts[0] значение GridA
97         Записывает в Pts[1] значение GridB
98         Цикл — for (int32 CornerIdx = 0, LastCorner = 3; CornerIdx < 4; LastCorner = CornerIdx++)
100           Записывает в Data[2] значение CornerData[LastCorner]
101           Записывает в Data[3] значение CornerData[CornerIdx]
102           Записывает в Pts[2] значение CornerPts[LastCorner]
103           Записывает в Pts[3] значение CornerPts[CornerIdx]
104           Вызывает ProcessTet(Pts, Data)
111 Возвращает *this
```

<a id="sym-330261"></a>

## UE::Geometry::TIsosurfaceStuffing::Reset

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 114 · function

```
void UE::Geometry::TIsosurfaceStuffing::Reset()
```

AST · строки 114–119

```
116 Вызывает TTetMeshGenerator<RealType>::Reset()
117 Вызывает ComputedGridPts.Reset()
118 Вызывает ComputedCutPts.Reset()
```

<a id="sym-330262"></a>

## UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 128 · function

```
UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt(FIntVector3 Idx,bool bIsCenter)
```

AST · строки 128–129

```
128 Инициализирует — : Idx(Idx), bIsCenter(bIsCenter)
129 Пустое тело функции.
```

<a id="sym-330263"></a>

## UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 130 · function

```
UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt()
```

AST · строки 130–131

```
130 Инициализирует — : Idx(-1, -1, -1), bIsCenter(false)
131 Пустое тело функции.
```

<a id="sym-330264"></a>

## UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 132 · function

```
UE::Geometry::TIsosurfaceStuffing::FGridPt::FGridPt(int32 X,int32 Y,int32 Z,bool bIsCenter)
```

AST · строки 132–133

```
132 Инициализирует — : Idx(X, Y, Z), bIsCenter(bIsCenter)
133 Пустое тело функции.
```

<a id="sym-330265"></a>

## UE::Geometry::TIsosurfaceStuffing::GetUnwarpedGridPos

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 155 · function

```
TVec3 UE::Geometry::TIsosurfaceStuffing::GetUnwarpedGridPos(const FGridPt & Pt) const
```

AST · строки 155–159

```
157 Объявляет — RealType HalfCell = CellSize * .5;
158 Возвращает Bounds.Min + TVec3(Pt.Idx.X * CellSize, Pt.Idx.Y * CellSize, Pt.Idx.Z * CellSize) - float(!Pt.bIsCenter) * TVec3(HalfCell, HalfCell, HalfCell)
```

<a id="sym-330266"></a>

## UE::Geometry::TIsosurfaceStuffing::ComputeEdgeCutPos

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 160 · function

```
TVec3 UE::Geometry::TIsosurfaceStuffing::ComputeEdgeCutPos(TVec3 APos,RealType AVal,TVec3 BPos,RealType BVal) const
```

AST · строки 160–193

```
162 Если (RootMethod == ERootFindingMethod::Bisection)
164   Вызывает checkSlow(FMath::Sign(AVal - IsoValue) != FMath::Sign(BVal - IsoValue))
165   Если (AVal > BVal)
167     Вызывает Swap(AVal, BVal)
168     Вызывает Swap(APos, BPos)
171   Объявляет — TVec3 PIso;
172   Цикл — for (int Step = 0; Step < RootModeSteps; ++Step)
174     Записывает в PIso значение (APos + BPos) * 0.5
175     Объявляет — double MidF = Implicit(PIso);
176     Если (MidF < IsoValue)
178       Записывает в APos значение PIso
178       Записывает в AVal значение MidF
180     Иначе
182       Записывает в BPos значение PIso
182       Записывает в BVal значение MidF
185   Записывает в PIso значение (APos + BPos) * 0.5
186   Возвращает PIso
188 Иначе
190   Вызывает check(false)
191   Возвращает TVec3(0, 0, 0)
```

<a id="sym-330267"></a>

## UE::Geometry::TIsosurfaceStuffing::GetMajorAxisEdgeTag

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 218 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetMajorAxisEdgeTag(int64 Axis)
```

AST · строки 218–221

```
220 Возвращает int64(Axis + 1) << 50
```

<a id="sym-330268"></a>

## UE::Geometry::TIsosurfaceStuffing::GetCornerEdgeTag

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 223 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetCornerEdgeTag(FIntVector3 Delta)
```

AST · строки 223–227

```
225 Объявляет — int32 CornerEncoded = Delta.X + Delta.Y * 2 + Delta.Z * 4 + 4;
226 Возвращает int64(CornerEncoded) << 50
```

<a id="sym-330269"></a>

## UE::Geometry::TIsosurfaceStuffing::GetEdgeID

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 230 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetEdgeID(FGridPt A,FGridPt B)
```

AST · строки 230–267

```
232 Объявляет — constexpr int64 EDGE_X = GetMajorAxisEdgeTag(0);
233 Объявляет — constexpr int64 EDGE_Y = GetMajorAxisEdgeTag(1);
234 Объявляет — constexpr int64 EDGE_Z = GetMajorAxisEdgeTag(2);
235 Если (A.bIsCenter == B.bIsCenter)
237   Если (A.Idx.X != B.Idx.X)
239     Возвращает GetGridID(FMath::Min(A.Idx.X, B.Idx.X), A.Idx.Y, A.Idx.Z, A.bIsCenter) | EDGE_X
241   Иначе
241     Если (A.Idx.Y != B.Idx.Y)
243       Возвращает GetGridID(A.Idx.X, FMath::Min(A.Idx.Y, B.Idx.Y), A.Idx.Z, A.bIsCenter) | EDGE_Y
245     Иначе
247       Возвращает GetGridID(A.Idx.X, A.Idx.Y, FMath::Min(A.Idx.Z, B.Idx.Z), A.bIsCenter) | EDGE_Z
250 Иначе
252   Объявляет — FIntVector3 Delta, CenterIdx;
253   Если (B.bIsCenter)
255     Записывает в Delta значение A.Idx - B.Idx
256     Записывает в CenterIdx значение B.Idx
258   Иначе
260     Записывает в Delta значение B.Idx - A.Idx
261     Записывает в CenterIdx значение A.Idx
263   Вызывает checkSlow(Delta.X >= 0 && Delta.X <= 1 && Delta.Y >= 0 && Delta.Y <= 1 && Delta.Z >= 0 && Delta.Z <= 1)
264   Объявляет — int64 CornerTag = GetCornerEdgeTag(Delta);
265   Возвращает GetGridID(CenterIdx, true) | CornerTag
```

<a id="sym-330270"></a>

## UE::Geometry::TIsosurfaceStuffing::GetGridID

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 269 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetGridID(const FGridPt & Pt)
```

Возвращает результат GetGridID с аргументами Pt.Idx, Pt.bIsCenter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает GetGridID(Pt.Idx, Pt.bIsCenter)
```

<a id="sym-330271"></a>

## UE::Geometry::TIsosurfaceStuffing::GetGridID

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 273 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetGridID(FIntVector3 Idx,bool bIsCenter)
```

Возвращает результат GetGridID с аргументами Idx.X, Idx.Y, Idx.Z, bIsCenter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает GetGridID(Idx.X, Idx.Y, Idx.Z, bIsCenter)
```

<a id="sym-330272"></a>

## UE::Geometry::TIsosurfaceStuffing::GetGridID

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 277 · function

```
int64 UE::Geometry::TIsosurfaceStuffing::GetGridID(int32 X,int32 Y,int32 Z,bool bIsCenter)
```

AST · строки 277–280

```
279 Возвращает ((int64)X & 0xFFFF) | (((int64)Y & 0xFFFF) << 16) | (((int64)Z & 0xFFFF) << 32) | (((int64)bIsCenter << 48))
```

<a id="sym-330273"></a>

## UE::Geometry::TIsosurfaceStuffing::GetEdges

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 282 · function

```
void UE::Geometry::TIsosurfaceStuffing::GetEdges(FGridPt Pt,int64 EdgeIDsOut[14],FGridPt OtherPtOut[14])
```

AST · строки 282–337

```
285 Объявляет — constexpr int64 EDGE_X = GetMajorAxisEdgeTag(0);
286 Объявляет — constexpr int64 EDGE_Y = GetMajorAxisEdgeTag(1);
287 Объявляет — constexpr int64 EDGE_Z = GetMajorAxisEdgeTag(2);
288 Объявляет — int64 PtID = GetGridID(Pt);
289 Записывает в OtherPtOut[0] значение FGridPt(Pt.Idx.X + 1, Pt.Idx.Y, Pt.Idx.Z, Pt.bIsCenter)
290 Записывает в EdgeIDsOut[0] значение PtID | EDGE_X
291 Записывает в OtherPtOut[1] значение FGridPt(Pt.Idx.X, Pt.Idx.Y + 1, Pt.Idx.Z, Pt.bIsCenter)
292 Записывает в EdgeIDsOut[1] значение PtID | EDGE_Y
293 Записывает в OtherPtOut[2] значение FGridPt(Pt.Idx.X, Pt.Idx.Y, Pt.Idx.Z + 1, Pt.bIsCenter)
294 Записывает в EdgeIDsOut[2] значение PtID | EDGE_Z
295 Записывает в OtherPtOut[3] значение FGridPt(Pt.Idx.X - 1, Pt.Idx.Y, Pt.Idx.Z, Pt.bIsCenter)
296 Записывает в EdgeIDsOut[3] значение GetGridID(OtherPtOut[3]) | EDGE_X
297 Записывает в OtherPtOut[4] значение FGridPt(Pt.Idx.X, Pt.Idx.Y - 1, Pt.Idx.Z, Pt.bIsCenter)
298 Записывает в EdgeIDsOut[4] значение GetGridID(OtherPtOut[4]) | EDGE_Y
299 Записывает в OtherPtOut[5] значение FGridPt(Pt.Idx.X, Pt.Idx.Y, Pt.Idx.Z - 1, Pt.bIsCenter)
300 Записывает в EdgeIDsOut[5] значение GetGridID(OtherPtOut[5]) | EDGE_Z
301 Если (Pt.bIsCenter)
303   Объявляет — int32 OutPtIdx = 6;
304   Цикл — for (int32 XOff = 0; XOff < 2; ++XOff)
306     Цикл — for (int32 YOff = 0; YOff < 2; ++YOff)
308       Цикл — for (int32 ZOff = 0; ZOff < 2; ++ZOff)
310         Записывает в OtherPtOut[OutPtIdx] значение FGridPt(Pt.Idx.X + XOff, Pt.Idx.Y + YOff, Pt.Idx.Z + ZOff, false)
311         Записывает в EdgeIDsOut[OutPtIdx] значение PtID | GetCornerEdgeTag(FIntVector3(XOff, YOff, ZOff))
312         Операция — OutPtIdx++
316   Завершает вызов без значения
318 Иначе
321   Объявляет — int32 OutPtIdx = 6;
322   Цикл — for (int32 XOff = 0; XOff < 2; ++XOff)
324     Цикл — for (int32 YOff = 0; YOff < 2; ++YOff)
326       Цикл — for (int32 ZOff = 0; ZOff < 2; ++ZOff)
328         Записывает в OtherPtOut[OutPtIdx] значение FGridPt(Pt.Idx.X - XOff, Pt.Idx.Y - YOff, Pt.Idx.Z - ZOff, true)
329         Записывает в EdgeIDsOut[OutPtIdx] значение GetGridID(OtherPtOut[OutPtIdx]) | GetCornerEdgeTag(FIntVector3(XOff, YOff, ZOff))
330         Вызывает checkSlow(EdgeIDsOut[OutPtIdx] == GetEdgeID(Pt, OtherPtOut[OutPtIdx]))
331         Операция — OutPtIdx++
335   Завершает вызов без значения
```

<a id="sym-330274"></a>

## UE::Geometry::TIsosurfaceStuffing::ImplicitValueToLabel

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 340 · function

```
int16 UE::Geometry::TIsosurfaceStuffing::ImplicitValueToLabel(RealType Value) const
```

AST · строки 340–343

```
342 Возвращает (int16)TMathUtil<RealType>::SignAsInt(Value - IsoValue)
```

<a id="sym-330275"></a>

## UE::Geometry::TIsosurfaceStuffing::LabelToImplicitValue

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 346 · function

```
RealType UE::Geometry::TIsosurfaceStuffing::LabelToImplicitValue(int16 Label) const
```

AST · строки 346–349

```
348 Возвращает RealType(Label) + IsoValue
```

<a id="sym-330276"></a>

## UE::Geometry::TIsosurfaceStuffing::GetGridPtData

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 351 · function

```
FGridPtData UE::Geometry::TIsosurfaceStuffing::GetGridPtData(const FGridPt & Pt,TVec3 & PosOut,bool bAllowWarp=true)
```

AST · строки 351–460

```
353 Объявляет — int64 GID = GetGridID(Pt);
354 Объявляет — FGridPtData* GridPtData = ComputedGridPts.Find(GID);
355 Объявляет — FGridPtData ToReturn;
356 Если (!GridPtData)
358   Записывает в PosOut значение GetUnwarpedGridPos(Pt)
359   Объявляет — RealType Value = Implicit(PosOut);
360   Объявляет — int16 Label = ImplicitValueToLabel(Value);
362   Объявляет — int32 VertexIdx = -1;
363   Если (Label >= 0)
365     Записывает в VertexIdx значение Vertices.Add(PosOut)
367   Записывает в ToReturn значение FGridPtData{ VertexIdx, Label, false }
368   Если (!bAllowWarp)
371     Вызывает ComputedGridPts.Add(GID, ToReturn)
374 Иначе
376   Если (GridPtData->VertexIndex >= 0)
378     Записывает в PosOut значение Vertices[GridPtData->VertexIndex]
380   Иначе
382     Записывает в PosOut значение GetUnwarpedGridPos(Pt)
384   Записывает в ToReturn значение *GridPtData
386 Если (bAllowWarp && !ToReturn.bWarpProcessed)
389   Объявляет — int16 LabelA = ToReturn.Label;
390   Если (LabelA == 0)
392     Записывает в ToReturn.bWarpProcessed значение true
393     Возвращает ToReturn
395   Объявляет — int64 EdgeIDs[14];
396   Объявляет — FGridPt OtherPts[14];
397   Объявляет — int64 CutPtIDs[14];
398   Объявляет — int32 HasCutPtNum = 0;
399   Вызывает GetEdges(Pt, EdgeIDs, OtherPts)
403   Объявляет — constexpr RealType AlphaLong = 0.21509;
404   Объявляет — constexpr RealType AlphaShort = 0.35900;
405   Объявляет — RealType SmallestAlpha = 2;
406   Объявляет — int32 WarpEdgeIdx = INDEX_NONE;
407   Объявляет — TVec3 WarpPos;
408   Объявляет — auto EvalEdgeRange = [this, Pt, PosOut, LabelA, &EdgeIDs, &OtherPts](int32 MinEdgeIdx, int32 MaxEdgeIdx, RealType AlphaThreshold, // Note: The following are passed by reference explicitly, rather than via capture, because PVS static analysis didn't believe in the captures: RealType& SmallestAlphaRef, int32& WarpEdgeIdxRef, TVec3& WarpPosRef, int32& HasCutPtNumRef, int64* CutPtIDsArrPtr) { RealType KeepCutAlphaThreshold = WarpEdgeIdxRef == INDEX_NONE ? AlphaThreshold : (RealType)2; for (int32 EdgeIdx = MinEdgeIdx; EdgeIdx < MaxEdgeIdx; ++EdgeIdx) { TVec3 OtherPos; FGridPtData OtherData = GetGridPtData(OtherPts[EdgeIdx], OtherPos, false); FCutData CutData; RealType Alpha; bool bHasCut = GetCutData(EdgeIDs[EdgeIdx], Pt, OtherPts[EdgeIdx], PosOut, OtherPos, LabelA, OtherData.Label, KeepCutAlphaThreshold, CutData, Alpha); if (bHasCut) { CutPtIDsArrPtr[HasCutPtNumRef++] = EdgeIDs[EdgeIdx]; // TODO: make GetCutData report whether there is actually anything in the has, and only add to this array in that case if (Alpha < AlphaThreshold) { KeepCutAlphaThreshold = 2; // stop keeping cut points if (Alpha < SmallestAlphaRef) { WarpEdgeIdxRef = EdgeIdx; SmallestAlphaRef = Alpha; WarpPosRef = CutData.CutPos; } } } } };
436   Вызывает EvalEdgeRange(0, 6, AlphaLong, SmallestAlpha, WarpEdgeIdx, WarpPos, HasCutPtNum, CutPtIDs)
437   Вызывает EvalEdgeRange(6, 14, AlphaShort, SmallestAlpha, WarpEdgeIdx, WarpPos, HasCutPtNum, CutPtIDs)
438   Записывает в ToReturn.bWarpProcessed значение true
439   Если (WarpEdgeIdx != INDEX_NONE)
441     Записывает в PosOut значение WarpPos
442     Цикл — for (int32 CutIDIdx = 0; CutIDIdx < HasCutPtNum; ++CutIDIdx)
444       Вызывает ComputedCutPts.Remove(CutPtIDs[CutIDIdx])
446     Записывает в ToReturn.Label значение 0
447     Если (ToReturn.VertexIndex >= 0)
449       Записывает в Vertices[ToReturn.VertexIndex] значение WarpPos
451     Иначе
453       Записывает в ToReturn.VertexIndex значение Vertices.Add(WarpPos)
457   Вызывает ComputedGridPts.Add(GID, ToReturn)
459 Возвращает ToReturn
```

<a id="sym-330277"></a>

## UE::Geometry::TIsosurfaceStuffing::GetGridPtData::__anon76e7e3990102

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 411 · function

```
UE::Geometry::TIsosurfaceStuffing::GetGridPtData::__anon76e7e3990102(int32 MinEdgeIdx, int32 MaxEdgeIdx, RealType AlphaThreshold, RealType& SmallestAlphaRef, int32& WarpEdgeIdxRef, TVec3& WarpPosRef, int32& HasCutPtNumRef, int64* CutPtIDsArrPtr)
```

Лямбда AST · строки 411–435

```
408 Захват лямбды — [this, Pt, PosOut, LabelA, &EdgeIDs, &OtherPts]
412 Объявляет — RealType KeepCutAlphaThreshold = WarpEdgeIdxRef == INDEX_NONE ? AlphaThreshold : (RealType)2;
413 Цикл — for (int32 EdgeIdx = MinEdgeIdx; EdgeIdx < MaxEdgeIdx; ++EdgeIdx)
415   Объявляет — TVec3 OtherPos;
416   Объявляет — FGridPtData OtherData = GetGridPtData(OtherPts[EdgeIdx], OtherPos, false);
417   Объявляет — FCutData CutData;
418   Объявляет — RealType Alpha;
419   Объявляет — bool bHasCut = GetCutData(EdgeIDs[EdgeIdx], Pt, OtherPts[EdgeIdx], PosOut, OtherPos, LabelA, OtherData.Label, KeepCutAlphaThreshold, CutData, Alpha);
420   Если (bHasCut)
422     Записывает в CutPtIDsArrPtr[HasCutPtNumRef++] значение EdgeIDs[EdgeIdx]
423     Если (Alpha < AlphaThreshold)
425       Записывает в KeepCutAlphaThreshold значение 2
426       Если (Alpha < SmallestAlphaRef)
428         Записывает в WarpEdgeIdxRef значение EdgeIdx
429         Записывает в SmallestAlphaRef значение Alpha
430         Записывает в WarpPosRef значение CutData.CutPos
```

<a id="sym-330278"></a>

## UE::Geometry::TIsosurfaceStuffing::GetAlpha

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 462 · function

```
RealType UE::Geometry::TIsosurfaceStuffing::GetAlpha(const TVec3 & APos,const TVec3 & BPos,const TVec3 & Between)
```

AST · строки 462–468

```
464 Объявляет — TVec3 Edge = BPos - APos;
465 Объявляет — RealType EdgeLenSq = Edge.Dot(Edge);
466 Объявляет — RealType Alpha = Edge.Dot(Between - APos) / EdgeLenSq;
467 Возвращает Alpha
```

<a id="sym-330279"></a>

## UE::Geometry::TIsosurfaceStuffing::GetCutData

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 470 · function

```
bool UE::Geometry::TIsosurfaceStuffing::GetCutData(int64 EdgeID,const FGridPt & A,const FGridPt & B,const TVec3 & APos,const TVec3 & BPos,int16 LabelA,int16 LabelB,RealType AlphaThreshold,FCutData & CutOut,RealType & AlphaOut)
```

AST · строки 470–497

```
472 Если (LabelB == 0 || LabelA == LabelB)
474   Возвращает false
476 Объявляет — FCutData* CutData = ComputedCutPts.Find(EdgeID);
477 Если (CutData)
479   Записывает в CutOut значение *CutData
480   Записывает в AlphaOut значение GetAlpha(APos, BPos, CutOut.CutPos)
481   Возвращает true
483 Иначе
485   Объявляет — RealType AVal = LabelToImplicitValue(LabelA);
486   Объявляет — RealType BVal = LabelToImplicitValue(LabelB);
487   Записывает в CutOut.CutPos значение ComputeEdgeCutPos(APos, AVal, BPos, BVal)
488   Записывает в CutOut.VertexIndex значение INDEX_NONE
489   Записывает в AlphaOut значение GetAlpha(APos, BPos, CutOut.CutPos)
490   Если (AlphaOut > AlphaThreshold)
493     Вызывает ComputedCutPts.Add(EdgeID, CutOut)
495   Возвращает true
```

<a id="sym-330280"></a>

## UE::Geometry::TIsosurfaceStuffing::GetOrAddCutVertex

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 499 · function

```
int32 UE::Geometry::TIsosurfaceStuffing::GetOrAddCutVertex(const FGridPt & A,const FGridPt & B)
```

AST · строки 499–509

```
501 Объявляет — int64 EID = GetEdgeID(A, B);
502 Объявляет — FCutData* CutData = ComputedCutPts.Find(EID);
503 Вызывает check(CutData)
504 Если (CutData->VertexIndex == INDEX_NONE)
506   Записывает в CutData->VertexIndex значение Vertices.Add(CutData->CutPos)
508 Возвращает CutData->VertexIndex
```

<a id="sym-330281"></a>

## UE::Geometry::TIsosurfaceStuffing::ProcessTet

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 513 · function

```
void UE::Geometry::TIsosurfaceStuffing::ProcessTet(FGridPt Pts[4],FGridPtData Data[4])
```

AST · строки 513–719

```
515 Объявляет — int32 Order[4]{ -1,-1,-1,-1 };
516 Объявляет — int32 CutV[4]{ -1,-1,-1,-1 };
520 Объявляет — auto OtherOfPair = [](int32 SubIdx) { return SubIdx ^ 1; };
524 Объявляет — auto OtherPair = [](int32 SubIdx) { return SubIdx ^ 2; };
530 Объявляет — auto NeedsFlipForParityTest = [](const int32 Order0, const TVec3& A, const TVec3& C) -> bool { // by convention, first two vertices are centers, second two are corners, so Order0 being 2 or 3 -> it's on a corner int32 EdgeABConnectsCorners = ((Order0 & 2) >> 1); int32 DiagonalACHasOddParity = ((int32(A.X > C.X) + int32(A.Y > C.Y) + int32(A.Z > C.Z)) & 1); return EdgeABConnectsCorners == DiagonalACHasOddParity; };
539 Объявляет — int32 NumOut = 0, NumOn = 0, NumIn = 0;
540 Объявляет — int32 NegIdx = INDEX_NONE, ZeroIdx = INDEX_NONE, PosIdx = INDEX_NONE;
541 Цикл — for (int32 GridPtIdx = 0; GridPtIdx < 4; ++GridPtIdx)
543   Объявляет — int16 Label = Data[GridPtIdx].Label;
544   Если (Label < 0)
546     Записывает в NegIdx значение GridPtIdx
547     Операция — NumOut++
549   Иначе
549     Если (Label == 0)
551       Записывает в ZeroIdx значение GridPtIdx
552       Операция — NumOn++
554     Иначе
556       Записывает в PosIdx значение GridPtIdx
557       Операция — NumIn++
561 Если (NumIn + NumOn == 4)
563   Если (NumOn == 4)
565     Объявляет — TVec3 Avg = (Vertices[Data[0].VertexIndex] + Vertices[Data[1].VertexIndex] + Vertices[Data[2].VertexIndex] + Vertices[Data[3].VertexIndex]) * .25;
566     Объявляет — int16 Label = ImplicitValueToLabel(Implicit(Avg));
567     Если (Label < 0)
569       Завершает вызов без значения
572   Вызывает this->AppendTet(Data[0].VertexIndex, Data[1].VertexIndex, Data[2].VertexIndex, Data[3].VertexIndex)
574 Иначе
574   Если (NumIn == 1)
576     Объявляет — FIntVector4 TetV;
577     Цикл — for (int32 TetIdx = 0; TetIdx < 4; ++TetIdx)
579       Если (Data[TetIdx].Label < 0)
581         Записывает в TetV[TetIdx] значение GetOrAddCutVertex(Pts[TetIdx], Pts[PosIdx])
583       Иначе
585         Записывает в TetV[TetIdx] значение Data[TetIdx].VertexIndex
588     Вызывает this->AppendTet(TetV.X, TetV.Y, TetV.Z, TetV.W)
590   Иначе
590     Если (NumIn == 0)
592       Завершает вызов без значения
595     Иначе
595       Если (NumOn == 1)
597         Если (Data[0].Label == Data[1].Label || Data[2].Label == Data[3].Label)
599           Записывает в Order[2] значение ZeroIdx
600           Записывает в Order[3] значение OtherOfPair(ZeroIdx)
601           Записывает в Order[1] значение OtherPair(ZeroIdx)
602           Записывает в Order[0] значение OtherOfPair(Order[1])
603           Записывает в CutV[0] значение GetOrAddCutVertex(Pts[Order[3]], Pts[Order[0]])
604           Записывает в CutV[1] значение GetOrAddCutVertex(Pts[Order[3]], Pts[Order[1]])
606           Объявляет — bool bFlipped = NeedsFlipForParityTest(Order[0], Vertices[Data[Order[0]].VertexIndex], Vertices[CutV[1]]);
607           Если (bFlipped)
609             Вызывает Swap(Order[0], Order[1])
610             Вызывает Swap(CutV[0], CutV[1])
613           Вызывает checkSlow(Data[Order[0]].Label > 0 && Data[Order[1]].Label > 0 && Data[Order[2]].Label == 0 && Data[Order[3]].Label < 0)
614           Объявляет — FIntVector4 TetVA(Data[Order[1]].VertexIndex, Data[Order[2]].VertexIndex, CutV[1], CutV[0]);
615           Объявляет — FIntVector4 TetVB(Data[Order[0]].VertexIndex, Data[Order[1]].VertexIndex, CutV[0], Data[Order[2]].VertexIndex);
616           Вызывает this->AppendTetOriented(TetVA, bFlipped)
617           Вызывает this->AppendTetOriented(TetVB, bFlipped)
619         Иначе
621           Объявляет — bool bFlipped = false;
622           Записывает в Order[0] значение ZeroIdx
623           Записывает в Order[1] значение OtherOfPair(ZeroIdx)
624           Записывает в Order[2] значение OtherPair(ZeroIdx)
625           Записывает в Order[3] значение OtherOfPair(Order[2])
626           Если (Data[Order[2]].Label < 0)
628             Вызывает Swap(Order[2], Order[3])
629             Записывает в bFlipped значение !bFlipped
632           Вызывает checkSlow(Data[Order[0]].Label == 0 && Data[Order[1]].Label > 0 && Data[Order[2]].Label > 0 && Data[Order[3]].Label < 0)
633           Записывает в CutV[0] значение GetOrAddCutVertex(Pts[Order[2]], Pts[Order[3]])
634           Записывает в CutV[1] значение GetOrAddCutVertex(Pts[Order[3]], Pts[Order[1]])
635           Объявляет — FIntVector4 TetVA(Data[Order[0]].VertexIndex, Data[Order[1]].VertexIndex, CutV[0], CutV[1]);
636           Объявляет — FIntVector4 TetVB(Data[Order[0]].VertexIndex, Data[Order[1]].VertexIndex, Data[Order[2]].VertexIndex, CutV[0]);
637           Вызывает this->AppendTetOriented(TetVA, bFlipped)
638           Вызывает this->AppendTetOriented(TetVB, bFlipped)
641       Иначе
641         Если (NumIn == 3)
643           Записывает в Order[3] значение NegIdx
644           Записывает в Order[2] значение OtherOfPair(NegIdx)
645           Записывает в Order[1] значение OtherPair(NegIdx)
646           Записывает в Order[0] значение OtherOfPair(Order[1])
647           Записывает в CutV[0] значение GetOrAddCutVertex(Pts[Order[0]], Pts[Order[3]])
648           Записывает в CutV[1] значение GetOrAddCutVertex(Pts[Order[1]], Pts[Order[3]])
650           Объявляет — bool bFlipped = NeedsFlipForParityTest(Order[0], Vertices[Data[Order[0]].VertexIndex], Vertices[CutV[1]]);
651           Если (bFlipped)
653             Вызывает Swap(Order[0], Order[1])
654             Вызывает Swap(CutV[0], CutV[1])
657           Вызывает checkSlow(Data[Order[0]].Label > 0 && Data[Order[1]].Label > 0 && Data[Order[2]].Label > 0 && Data[Order[3]].Label < 0)
658           Записывает в CutV[2] значение GetOrAddCutVertex(Pts[Order[2]], Pts[Order[3]])
659           Объявляет — FIntVector4 TetVA(CutV[0], Data[Order[0]].VertexIndex, CutV[2], Data[Order[1]].VertexIndex);
660           Объявляет — FIntVector4 TetVB(CutV[2], Data[Order[0]].VertexIndex, Data[Order[2]].VertexIndex, Data[Order[1]].VertexIndex);
661           Объявляет — FIntVector4 TetVC(CutV[0], CutV[1], Data[Order[1]].VertexIndex, CutV[2]);
662           Вызывает this->AppendTetOriented(TetVA, bFlipped)
663           Вызывает this->AppendTetOriented(TetVB, bFlipped)
664           Вызывает this->AppendTetOriented(TetVC, bFlipped)
666         Иначе
666           Если (Data[0].Label == Data[1].Label)
668             Записывает в Order[0] значение PosIdx
669             Записывает в Order[1] значение OtherOfPair(PosIdx)
670             Записывает в Order[2] значение OtherPair(PosIdx)
671             Записывает в Order[3] значение OtherOfPair(Order[2])
672             Записывает в CutV[0] значение GetOrAddCutVertex(Pts[Order[0]], Pts[Order[3]])
673             Записывает в CutV[1] значение GetOrAddCutVertex(Pts[Order[1]], Pts[Order[3]])
675             Объявляет — bool bFlipped = NeedsFlipForParityTest(Order[0], Vertices[Data[Order[0]].VertexIndex], Vertices[CutV[1]]);
676             Если (bFlipped)
678               Вызывает Swap(Order[0], Order[1])
679               Вызывает Swap(CutV[0], CutV[1])
682             Вызывает checkSlow(Data[Order[0]].Label > 0 && Data[Order[1]].Label > 0 && Data[Order[2]].Label < 0 && Data[Order[3]].Label < 0)
684             Записывает в CutV[2] значение GetOrAddCutVertex(Pts[Order[1]], Pts[Order[2]])
685             Записывает в CutV[3] значение GetOrAddCutVertex(Pts[Order[0]], Pts[Order[2]])
686             Объявляет — FIntVector4 TetVA(CutV[0], Data[Order[1]].VertexIndex, Data[Order[0]].VertexIndex, CutV[2]);
687             Объявляет — FIntVector4 TetVB(CutV[0], Data[Order[1]].VertexIndex, CutV[2], CutV[1]);
688             Объявляет — FIntVector4 TetVC(CutV[0], CutV[3], CutV[2], Data[Order[0]].VertexIndex);
689             Вызывает this->AppendTetOriented(TetVA, bFlipped)
690             Вызывает this->AppendTetOriented(TetVB, bFlipped)
691             Вызывает this->AppendTetOriented(TetVC, bFlipped)
693           Иначе
695             Вызывает checkSlow(Data[0].Label != Data[1].Label)
696             Объявляет — bool bFlipped = false;
697             Записывает в Order[0] значение NegIdx
698             Записывает в Order[1] значение OtherOfPair(NegIdx)
699             Записывает в Order[2] значение OtherPair(NegIdx)
700             Записывает в Order[3] значение OtherOfPair(Order[2])
701             Если (Data[Order[2]].Label > 0)
703               Вызывает Swap(Order[2], Order[3])
704               Записывает в bFlipped значение !bFlipped
707             Вызывает checkSlow(Data[Order[0]].Label < 0 && Data[Order[1]].Label > 0 && Data[Order[2]].Label < 0 && Data[Order[3]].Label > 0)
708             Записывает в CutV[0] значение GetOrAddCutVertex(Pts[Order[0]], Pts[Order[1]])
709             Записывает в CutV[1] значение GetOrAddCutVertex(Pts[Order[1]], Pts[Order[2]])
710             Записывает в CutV[2] значение GetOrAddCutVertex(Pts[Order[2]], Pts[Order[3]])
711             Записывает в CutV[3] значение GetOrAddCutVertex(Pts[Order[3]], Pts[Order[0]])
712             Объявляет — FIntVector4 TetVA(CutV[2], Data[Order[1]].VertexIndex, CutV[0], CutV[1]);
713             Объявляет — FIntVector4 TetVB(CutV[3], Data[Order[3]].VertexIndex, CutV[0], CutV[2]);
714             Объявляет — FIntVector4 TetVC(CutV[0], Data[Order[1]].VertexIndex, CutV[2], Data[Order[3]].VertexIndex);
715             Вызывает this->AppendTetOriented(TetVA, bFlipped)
716             Вызывает this->AppendTetOriented(TetVB, bFlipped)
717             Вызывает this->AppendTetOriented(TetVC, bFlipped)
```

<a id="sym-330282"></a>

## UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990202

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 521 · function

```
UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990202(int32 SubIdx)
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — []
522 Возвращает SubIdx ^ 1
```

<a id="sym-330283"></a>

## UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990302

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 525 · function

```
UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990302(int32 SubIdx)
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — []
526 Возвращает SubIdx ^ 2
```

<a id="sym-330284"></a>

## UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990402

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/IsosurfaceStuffing.h, строка 531 · function

```
bool UE::Geometry::TIsosurfaceStuffing::ProcessTet::__anon76e7e3990402(const int32 Order0, const TVec3& A, const TVec3& C)
```

Лямбда AST · строки 531–536

```
530 Захват лямбды — []
533 Объявляет — int32 EdgeABConnectsCorners = ((Order0 & 2) >> 1);
534 Объявляет — int32 DiagonalACHasOddParity = ((int32(A.X > C.X) + int32(A.Y > C.Y) + int32(A.Z > C.Z)) & 1);
535 Возвращает EdgeABConnectsCorners == DiagonalACHasOddParity
```

<a id="sym-330285"></a>

## UE::Geometry::TTetMeshGenerator::~TTetMeshGenerator

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 43 · function

```
UE::Geometry::TTetMeshGenerator::~TTetMeshGenerator()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-330286"></a>

## UE::Geometry::TTetMeshGenerator::Generate

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 51 · prototype

```
TTetMeshGenerator & UE::Geometry::TTetMeshGenerator::Generate()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330287"></a>

## UE::Geometry::TTetMeshGenerator::Reset

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 55 · function

```
void UE::Geometry::TTetMeshGenerator::Reset()
```

AST · строки 55–62

```
57 Вызывает Vertices.Reset()
58 Вызывает Tets.Reset()
59 Вызывает TetIDs.Reset()
60 Вызывает Triangles.Reset()
61 Вызывает TriangleIDs.Reset()
```

<a id="sym-330288"></a>

## UE::Geometry::TTetMeshGenerator::SetBufferSizes

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 68 · function

```
void UE::Geometry::TTetMeshGenerator::SetBufferSizes(int32 NumVertices,int32 NumTetrahedra,bool bIncludeTetIDs,int32 NumTriangles,bool bIncludeTriangleIDs)
```

AST · строки 68–83

```
70 Вызывает Vertices.SetNum(NumVertices)
71 Вызывает Tets.SetNum(NumTetrahedra)
72 Если (bIncludeTetIDs)
74   Записывает в bCreateTetIDs значение bIncludeTetIDs
75   Вызывает TetIDs.SetNum(NumTetrahedra)
77 Вызывает Triangles.SetNum(NumTriangles)
78 Если (bIncludeTriangleIDs)
80   Записывает в bCreateTriangleIDs значение bIncludeTriangleIDs
81   Вызывает TriangleIDs.SetNum(NumTriangles)
```

<a id="sym-330289"></a>

## UE::Geometry::TTetMeshGenerator::ExtendBufferSizes

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 87 · function

```
void UE::Geometry::TTetMeshGenerator::ExtendBufferSizes(int32 AddVertices,int32 AddTriangles,int32 AddTets)
```

AST · строки 87–112

```
89 Если (AddVertices > 0)
91   Объявляет — int32 NumVertices = Vertices.Num() + AddVertices;
92   Вызывает Vertices.SetNum(NumVertices)
94 Если (AddTriangles > 0)
96   Объявляет — int32 NumTriangles = Triangles.Num() + AddTriangles;
97   Вызывает Triangles.SetNum(NumTriangles)
98   Если (bCreateTriangleIDs)
100     Вызывает TriangleIDs.SetNum(NumTriangles)
103 Если (AddTets > 0)
105   Объявляет — int32 NumTets = Tets.Num() + AddTets;
106   Вызывает Tets.SetNum(NumTets)
107   Если (bCreateTetIDs)
109     Вызывает TetIDs.SetNum(NumTets)
```

<a id="sym-330290"></a>

## UE::Geometry::TTetMeshGenerator::AppendTet

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 115 · function

```
int32 UE::Geometry::TTetMeshGenerator::AppendTet(int32 A,int32 B,int32 C,int32 D,int32 TetID=-1)
```

AST · строки 115–122

```
117 Если (bCreateTetIDs)
119   Вызывает TetIDs.Add(TetID)
121 Возвращает Tets.Add( bReverseOrientation ? FIntVector4(A, C, B, D) : FIntVector4(A, B, C, D) )
```

<a id="sym-330291"></a>

## UE::Geometry::TTetMeshGenerator::AppendTetOriented

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/Generate/TetMeshGenerator.h, строка 124 · function

```
int32 UE::Geometry::TTetMeshGenerator::AppendTetOriented(FIntVector4 Tet,bool bFlipOrientation,int32 TetID=-1)
```

AST · строки 124–131

```
126 Если (bCreateTetIDs)
128   Вызывает TetIDs.Add(TetID)
130 Возвращает Tets.Add((bFlipOrientation ^ bReverseOrientation) ? FIntVector4(Tet.X, Tet.Z, Tet.Y, Tet.W) : FIntVector4(Tet.X, Tet.Y, Tet.Z, Tet.W))
```

<a id="sym-330292"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/TetMeshingPlugin.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTetMeshing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-330293"></a>

## ITetMeshingPlugin::Get

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/TetMeshingPlugin.h, строка 25 · function

```
ITetMeshingPlugin & ITetMeshingPlugin::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< ITetMeshingPlugin >( "ITetMeshingPlugin" )
```

<a id="sym-330294"></a>

## ITetMeshingPlugin::IsAvailable

Plugins/Experimental/TetMeshing/Source/TetMeshing/Public/TetMeshingPlugin.h, строка 35 · function

```
bool ITetMeshingPlugin::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "ITetMeshingPlugin" )
```

<a id="sym-330295"></a>

## FAndroidTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Android/AndroidTextToSpeechFactory.cpp, строка 9 · function

```
TSharedRef<FTextToSpeechBase> FAndroidTextToSpeechFactory::Create()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FFliteTextToSpeech>()
```

<a id="sym-330296"></a>

## FAndroidTextToSpeechFactory::FAndroidTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Android/AndroidTextToSpeechFactory.h, строка 13 · prototype

```
FAndroidTextToSpeechFactory::FAndroidTextToSpeechFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330297"></a>

## FAndroidTextToSpeechFactory::~FAndroidTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Android/AndroidTextToSpeechFactory.h, строка 14 · prototype

```
FAndroidTextToSpeechFactory::~FAndroidTextToSpeechFactory()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330298"></a>

## FAndroidTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Android/AndroidTextToSpeechFactory.h, строка 16 · prototype

```
TSharedRef<FTextToSpeechBase> FAndroidTextToSpeechFactory::Create()
```

[Разбор связанной реализации](symbols-0331.md#sym-330295)

<a id="sym-330299"></a>

## __anond32e619f0102

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 70 · function

```
__anond32e619f0102()
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [IdCopy, ActiveTextToSpeechMapRef]
71 Объявляет — const TWeakPtr<FTextToSpeechBase>* TTSPtr = ActiveTextToSpeechMapRef.Find(IdCopy);
72 Если (TTSPtr && TTSPtr->IsValid())
74   Вызывает TTSPtr->Pin()->OnTextToSpeechFinishSpeaking_GameThread()
```

<a id="sym-330300"></a>

## TStatId

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 76 · prototype

```
FFunctionGraphTask::CreateAndDispatchWhenReady ([IdCopy,ActiveTextToSpeechMapRef](){},,NULL,ENamedThreads::GameThread) TStatId()
```

Реализация для этой записи пока не установлена.

<a id="sym-330301"></a>

## FAppleTextToSpeech::FAppleTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 83 · function

```
@end FAppleTextToSpeech::FAppleTextToSpeech()
```

AST · строки 83–91

```
84 Инициализирует — : bIsSpeaking(false) , Volume(0.0f) , Rate(0.0f) , SpeechSynthesizer(nullptr) , SpeechSynthesizerDelegate(nullptr)
89 Пустое тело функции.
```

<a id="sym-330302"></a>

## FAppleTextToSpeech::~FAppleTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 93 · function

```
FAppleTextToSpeech::~FAppleTextToSpeech()
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-330303"></a>

## FAppleTextToSpeech::Speak

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 98 · function

```
void FAppleTextToSpeech::Speak(const FString & InStringToSpeak)
```

AST с фрагментами · строки 98–124

```
100 Если (IsActive())
102   Вызывает UE_LOGF(LogTextToSpeech, Verbose, "Apple TTS speak requested.")
103   Если (!InStringToSpeak.IsEmpty())
105     Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "String to speak: %ls", *InStringToSpeak)
106     Если (IsSpeaking())
108       Вызывает StopSpeaking()
110     Операция — SCOPED_AUTORELEASE_POOL
111     Объявляет — NSString* Announcement = InStringToSpeak.GetNSString();
112     Вызывает ensureMsgf(Announcement, TEXT("Failed to convert FString to NSString for TTS."))
113     Объявляет — AVSpeechUtterance* Utterance = [AVSpeechUtterance speechUtteranceWithString:Announcement]; checkf(Utterance, TEXT("Failed to create an utterance for text to speech."));
116     Обновляет Utterance.voice операцией = [AVSpeechSynthesisVoice voiceWithLanguage: [AVSpeechSynthesisVoice currentLanguageCode]]; // If muted, set to volume to 0 с Utterance.volume = IsMuted() ? 0.0f : Volume
119     Записывает в Utterance.rate значение Rate
120     Фрагмент с неоднозначным синтаксисом — [SpeechSynthesizer speakUtterance:Utterance]
120     Операция — ;
121     Записывает в bIsSpeaking значение true
```

<a id="sym-330304"></a>

## FAppleTextToSpeech::IsSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 126 · function

```
bool FAppleTextToSpeech::IsSpeaking() const
```

AST · строки 126–129

```
128 Возвращает IsActive() ? bIsSpeaking : false
```

<a id="sym-330305"></a>

## FAppleTextToSpeech::StopSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 131 · function

```
void FAppleTextToSpeech::StopSpeaking()
```

AST с фрагментами · строки 131–142

```
133 Если (IsActive())
135   Если (IsSpeaking())
137     Фрагмент с неоднозначным синтаксисом — [SpeechSynthesizer stopSpeakingAtBoundary:AVSpeechBoundaryImmediate]
137     Операция — ;
139   Записывает в bIsSpeaking значение false
140   Вызывает UE_LOGF(LogTextToSpeech, Verbose, "Apple TTS stopped speaking.")
```

<a id="sym-330306"></a>

## FAppleTextToSpeech::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 144 · function

```
float FAppleTextToSpeech::GetVolume() const
```

AST · строки 144–147

```
146 Возвращает Volume
```

<a id="sym-330307"></a>

## FAppleTextToSpeech::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 149 · function

```
void FAppleTextToSpeech::SetVolume(float InVolume)
```

AST · строки 149–152

```
151 Записывает в Volume значение FMath::Clamp(InVolume, 0.f, 1.0f)
```

<a id="sym-330308"></a>

## FAppleTextToSpeech::GetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 154 · function

```
float FAppleTextToSpeech::GetRate() const
```

AST · строки 154–157

```
156 Возвращает Rate
```

<a id="sym-330309"></a>

## FAppleTextToSpeech::SetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 159 · function

```
void FAppleTextToSpeech::SetRate(float InRate)
```

AST · строки 159–162

```
161 Записывает в Rate значение FMath::Clamp(InRate, 0.0f, 1.0f)
```

<a id="sym-330310"></a>

## FAppleTextToSpeech::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 164 · function

```
void FAppleTextToSpeech::Mute()
```

AST · строки 164–170

```
166 Если (IsActive() && !IsMuted())
168   Вызывает SetMuted(true)
```

<a id="sym-330311"></a>

## FAppleTextToSpeech::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 172 · function

```
void FAppleTextToSpeech::Unmute()
```

AST · строки 172–178

```
174 Если (IsActive() && IsMuted())
176   Вызывает SetMuted(false)
```

<a id="sym-330312"></a>

## FAppleTextToSpeech::OnActivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 180 · function

```
void FAppleTextToSpeech::OnActivated()
```

Текст тела в диапазоне Ctags · строки 180–210

```
182 Строка реализации — ensureMsgf(!IsActive(), TEXT("Attempting to activate an already activated TTS. FTextToSpeechBase::Activate() should already guard against this."));
183 Строка реализации — TextToSpeechId IdCopy = GetId();
184 Директива препроцессора — #if PLATFORM_MAC
185 Строка реализации — MainThreadCall(^{
186 Директива препроцессора — #else // PLATFORM_IOS
187 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
189 Директива препроцессора — #endif
190 Строка реализации — SpeechSynthesizer = [[AVSpeechSynthesizer alloc] init];
191 Строка реализации — SpeechSynthesizerDelegate = [[FSpeechSynthesizerDelegate alloc] initWithOwningTextToSpeechId:IdCopy];
192 Строка реализации — SpeechSynthesizer.delegate = SpeechSynthesizerDelegate;
195 Строка реализации — AVSpeechUtterance* Utterance = [AVSpeechUtterance speechUtteranceWithString:@"Temp"];
196 Строка реализации — checkf(Utterance, TEXT("Failed to create an utterance for TTS."));
197 Строка реализации — Volume = Utterance.volume;
198 Строка реализации — Rate = Utterance.rate;
199 Строка реализации — ensure(Volume >= 0 && Volume <= 1.0f);
200 Строка реализации — ensure(Rate >= 0 && Rate <= 1.0f);
202 Директива препроцессора — #if PLATFORM_IOS
205 Строка реализации — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Playback Active:true];
206 Директива препроцессора — #endif
207 Строка реализации — });
209 Строка реализации — UE_LOGF(LogTextToSpeech, Verbose, "Apple TTS activated.");
```

<a id="sym-330313"></a>

## FAppleTextToSpeech::OnDeactivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.cpp, строка 212 · function

```
void FAppleTextToSpeech::OnDeactivated()
```

Текст тела в диапазоне Ctags · строки 212–233

```
214 Строка реализации — ensureMsgf(IsActive(), TEXT("Attempting to deactivate an already deactivated TTS. FTextToSpeechBase::Deactivate() should already guard against this."));
216 Директива препроцессора — #if PLATFORM_MAC
217 Строка реализации — MainThreadCall(^{
218 Директива препроцессора — #else // PLATFORM_IOS
219 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
221 Директива препроцессора — #endif
222 Строка реализации — checkf(SpeechSynthesizerDelegate, TEXT("Deactivating Apple TTS with null speech synthesizer delegate. Speech synthesizer delegate must be valid throughout the lifetime of the object."));
223 Строка реализации — [SpeechSynthesizerDelegate release];
224 Строка реализации — checkf(SpeechSynthesizer, TEXT("Deactivating Apple TTS with null speech synthesizer. Speech synthesizer must be valid throughout the lifetime of the object."));
225 Строка реализации — [SpeechSynthesizer release];
226 Строка реализации — });
227 Строка реализации — UE_LOGF(LogTextToSpeech, Verbose, "Apple TTS deactivated.");
229 Директива препроцессора — #if PLATFORM_IOS
231 Строка реализации — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Playback Active:false];
232 Директива препроцессора — #endif
```

<a id="sym-330314"></a>

## FAppleTextToSpeech::FAppleTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 15 · prototype

```
FAppleTextToSpeech::FAppleTextToSpeech()
```

Реализация для этой записи пока не установлена.

<a id="sym-330315"></a>

## FAppleTextToSpeech::~FAppleTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 16 · prototype

```
FAppleTextToSpeech::~FAppleTextToSpeech()
```

[Разбор связанной реализации](symbols-0331.md#sym-330302)

<a id="sym-330316"></a>

## FAppleTextToSpeech::Speak

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 19 · prototype

```
void FAppleTextToSpeech::Speak(const FString & InStringToSpeak)
```

[Разбор связанной реализации](symbols-0331.md#sym-330303)

Комментарий исходника

```
FGenericTextToSpeech
```

<a id="sym-330317"></a>

## FAppleTextToSpeech::IsSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 20 · prototype

```
bool FAppleTextToSpeech::IsSpeaking() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330304)

<a id="sym-330318"></a>

## FAppleTextToSpeech::StopSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 21 · prototype

```
void FAppleTextToSpeech::StopSpeaking()
```

[Разбор связанной реализации](symbols-0331.md#sym-330305)

<a id="sym-330319"></a>

## FAppleTextToSpeech::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 22 · prototype

```
float FAppleTextToSpeech::GetVolume() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330306)

<a id="sym-330320"></a>

## FAppleTextToSpeech::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 23 · prototype

```
void FAppleTextToSpeech::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0331.md#sym-330307)

<a id="sym-330321"></a>

## FAppleTextToSpeech::GetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 24 · prototype

```
float FAppleTextToSpeech::GetRate() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330308)

<a id="sym-330322"></a>

## FAppleTextToSpeech::SetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 25 · prototype

```
void FAppleTextToSpeech::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0331.md#sym-330309)

<a id="sym-330323"></a>

## FAppleTextToSpeech::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 26 · prototype

```
void FAppleTextToSpeech::Mute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330310)

<a id="sym-330324"></a>

## FAppleTextToSpeech::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 27 · prototype

```
void FAppleTextToSpeech::Unmute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330311)

<a id="sym-330325"></a>

## FAppleTextToSpeech::OnActivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 29 · prototype

```
void FAppleTextToSpeech::OnActivated()
```

[Разбор связанной реализации](symbols-0331.md#sym-330312)

<a id="sym-330326"></a>

## FAppleTextToSpeech::OnDeactivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeech.h, строка 30 · prototype

```
void FAppleTextToSpeech::OnDeactivated()
```

[Разбор связанной реализации](symbols-0331.md#sym-330313)

<a id="sym-330327"></a>

## FAppleTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeechFactory.cpp, строка 6 · function

```
TSharedRef<FTextToSpeechBase> FAppleTextToSpeechFactory::Create()
```

AST · строки 6–9

```
8 Возвращает MakeShared<FAppleTextToSpeech>()
```

<a id="sym-330328"></a>

## FAppleTextToSpeechFactory::FAppleTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeechFactory.h, строка 11 · prototype

```
FAppleTextToSpeechFactory::FAppleTextToSpeechFactory()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330329"></a>

## FAppleTextToSpeechFactory::~FAppleTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeechFactory.h, строка 12 · prototype

```
FAppleTextToSpeechFactory::~FAppleTextToSpeechFactory()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330330"></a>

## FAppleTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Apple/AppleTextToSpeechFactory.h, строка 15 · prototype

```
TSharedRef<FTextToSpeechBase> FAppleTextToSpeechFactory::Create()
```

[Разбор связанной реализации](symbols-0331.md#sym-330327)

Комментарий исходника

```
ITextToSpeechFactory
```

<a id="sym-330331"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 24 · prototype

```
void usenglish_init(cst_voice * v)
```

Комментарий исходника

```
Flite requires these forward declarations for registration of voices etc
```

<a id="sym-330332"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 25 · prototype

```
cst_lexicon * cmu_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-330333"></a>

## register_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 27 · prototype

```
cst_voice * register_cmu_us_rms(const char * voxdir)
```

Комментарий исходника

```
For now we only support RMS voice
```

<a id="sym-330334"></a>

## unregister_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 28 · prototype

```
void unregister_cmu_us_rms(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-330335"></a>

## PrivateFliteSpeechStreaming::bShouldContinueStreaming

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 38 · prototype

```
std::atomic<bool> PrivateFliteSpeechStreaming::bShouldContinueStreaming(false)
```

Комментарий исходника

```
written in game thread and read in audio render thread
```

<a id="sym-330336"></a>

## PrivateFliteSpeechStreaming::flite_audio_stream_chunk

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 48 · function

```
int PrivateFliteSpeechStreaming::flite_audio_stream_chunk(const cst_wave * Wave,int ChunkStartSampleIndex,int NumSamples,int bIsLastChunk,cst_audio_streaming_info * AudioStreamingInfo)
```

AST · строки 48–85

```
51 Если (!bShouldContinueStreaming)
53   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Stopping Flite speech streaming.")
54   Возвращает CST_AUDIO_STREAM_STOP
58 Объявляет — TArray<float> PCMToFloatBuffer;
59 Вызывает PCMToFloatBuffer.AddZeroed(NumSamples)
61 Цикл — for (int32 CurrentIndex = 0; CurrentIndex < NumSamples; ++CurrentIndex)
65   Записывает в PCMToFloatBuffer[CurrentIndex] значение static_cast<float>(Wave->samples[ChunkStartSampleIndex + CurrentIndex]) / 32768.0f
66   Ветка препроцессора — #if SINE_DEBUG
68     Объявляет — float Sample = SineOsc.ProcessAudio() * 0.5f;
69     Записывает в PCMToFloatBuffer[CurrentIndex] значение Sample
72 Объявляет — FFliteSynthesizedSpeechData SpeechData(MoveTemp(PCMToFloatBuffer), static_cast<int32>(Wave->sample_rate), static_cast<int32>(Wave->num_channels));
73 Объявляет — int ReturnCode = CST_AUDIO_STREAM_CONT;
74 Если (bIsLastChunk == 1)
76   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Synthesizing last speech chunk of %i bytes.", SpeechData.GetNumSpeechSamples())
77   Записывает в bShouldContinueStreaming значение false
78   Записывает в SpeechData.bIsLastChunk значение true
79   Записывает в ReturnCode значение CST_AUDIO_STREAM_STOP
82 Вызывает ensure(FliteSpeechStreaming::OnSynthesizedSpeechChunk.IsBound())
83 Вызывает FliteSpeechStreaming::OnSynthesizedSpeechChunk.ExecuteIfBound(MoveTemp(SpeechData))
84 Возвращает ReturnCode
```

<a id="sym-330337"></a>

## FAsyncFliteSpeechSynthesisWorker::FAsyncFliteSpeechSynthesisWorker

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 96 · function

```
FAsyncFliteSpeechSynthesisWorker::FAsyncFliteSpeechSynthesisWorker(FFliteAdapter & InFliteAdapter,FString InSynthesisText)
```

AST · строки 96–101

```
97 Инициализирует — : FliteAdapter(InFliteAdapter) , SynthesisText(MoveTemp(InSynthesisText))
99 Пустое тело функции.
```

<a id="sym-330338"></a>

## FAsyncFliteSpeechSynthesisWorker::DoWork

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 106 · function

```
void FAsyncFliteSpeechSynthesisWorker::DoWork()
```

AST · строки 106–110

```
108 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Sy Background thread synthesizing %ls.", *SynthesisText)
109 Вызывает FliteAdapter.SynthesizeSpeechData_AnyThread(SynthesisText)
```

<a id="sym-330339"></a>

## FAsyncFliteSpeechSynthesisWorker::GetStatId

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 112 · function

```
TStatId FAsyncFliteSpeechSynthesisWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncFliteSpeechSynthesisWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncFliteSpeechSynthesisWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-330340"></a>

## FFliteAdapter::FFliteAdapter

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 120 · function

```
FFliteAdapter::FFliteAdapter()
```

AST · строки 120–140

```
121 Инициализирует — : FliteCurrentVoice(nullptr) , FliteAudioStreamingInfo(nullptr) , FliteRate(1.0f)
126 Вызывает flite_init()
128 Записывает в FliteAudioStreamingInfo значение new_audio_streaming_info()
131 Записывает в FliteAudioStreamingInfo->min_buffsize значение 1024
132 Записывает в FliteAudioStreamingInfo->asc значение PrivateFliteSpeechStreaming::flite_audio_stream_chunk
134 Вызывает RegisterVoices()
136 Ветка препроцессора — #if SINE_DEBUG
138   Вызывает PrivateFliteSpeechStreaming::SineOsc.Init(16000, 440, 0.5f)
```

<a id="sym-330341"></a>

## FFliteAdapter::~FFliteAdapter

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 142 · function

```
FFliteAdapter::~FFliteAdapter()
```

AST · строки 142–146

```
144 Вызывает StopSynthesizeSpeechData_GameThread()
145 Вызывает UnregisterVoices()
```

<a id="sym-330342"></a>

## FFliteAdapter::RegisterVoices

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 148 · function

```
void FFliteAdapter::RegisterVoices()
```

AST · строки 148–156

```
151 Вызывает check(FliteAudioStreamingInfo)
152 Записывает в FliteCurrentVoice значение register_cmu_us_rms(nullptr)
154 Вызывает check(FliteCurrentVoice)
155 Вызывает feat_set(FliteCurrentVoice->features, "streaming_info", audio_streaming_info_val(FliteAudioStreamingInfo))
```

<a id="sym-330343"></a>

## FFliteAdapter::UnregisterVoices

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 158 · function

```
void FFliteAdapter::UnregisterVoices()
```

AST · строки 158–166

```
161 Вызывает check(FliteCurrentVoice)
163 Вызывает unregister_cmu_us_rms(FliteCurrentVoice)
164 Записывает в FliteCurrentVoice значение nullptr
165 Записывает в FliteAudioStreamingInfo значение nullptr
```

<a id="sym-330344"></a>

## FFliteAdapter::SynthesizeSpeechData_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 168 · function

```
void FFliteAdapter::SynthesizeSpeechData_AnyThread(const FString & InText)
```

AST · строки 168–179

```
170 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Starting speech synthesis in background thread.")
172 Объявляет — auto TextSource = StringCast<ANSICHAR>(*InText);
173 Объявляет — const ANSICHAR* CharTextPtr = TextSource.Get();
175 Вызывает check(FliteCurrentVoice)
178 Вызывает flite_text_to_wave(CharTextPtr, FliteCurrentVoice)
```

<a id="sym-330345"></a>

## FFliteAdapter::StartSynthesizeSpeechData_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 181 · function

```
void FFliteAdapter::StartSynthesizeSpeechData_GameThread(const FString & InText)
```

AST · строки 181–186

```
183 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Toggling streaming flag on.")
184 Записывает в PrivateFliteSpeechStreaming::bShouldContinueStreaming значение true
185 Вызывает (new FAsyncFliteSpeechSynthesis(*this, InText))->StartBackgroundTask()
```

<a id="sym-330346"></a>

## FFliteAdapter::StopSynthesizeSpeechData_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 188 · function

```
void FFliteAdapter::StopSynthesizeSpeechData_GameThread()
```

AST · строки 188–192

```
190 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Toggling speech streaming flag off.")
191 Записывает в PrivateFliteSpeechStreaming::bShouldContinueStreaming значение false
```

<a id="sym-330347"></a>

## FFliteAdapter::GetFliteMaximumRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 201 · function

```
float FFliteAdapter::GetFliteMaximumRate() const
```

AST · строки 201–207

```
206 Возвращает 1.0f / FFliteAdapter::FliteMinimumDurationStretch
```

<a id="sym-330348"></a>

## FFliteAdapter::GetFliteMinimumRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 209 · function

```
float FFliteAdapter::GetFliteMinimumRate() const
```

AST · строки 209–213

```
212 Возвращает 1.0f / FFliteAdapter::FliteMaximumDurationStretch
```

<a id="sym-330349"></a>

## FFliteAdapter::GetRate_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 215 · function

```
float FFliteAdapter::GetRate_GameThread() const
```

AST · строки 215–221

```
217 Вызывает check(IsInGameThread())
218 Объявляет — float UnrealRate = (FliteRate - GetFliteMinimumRate()) / (GetFliteMaximumRate() - GetFliteMinimumRate());
219 Вызывает ensure(UnrealRate >= 0.0f && UnrealRate <= 1.0f)
220 Возвращает UnrealRate
```

<a id="sym-330350"></a>

## FFliteAdapter::SetRate_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.cpp, строка 223 · function

```
void FFliteAdapter::SetRate_GameThread(float InRate)
```

AST · строки 223–234

```
225 Вызывает check(IsInGameThread())
226 Вызывает ensure(InRate >= 0.0f && InRate <= 1.0f)
227 Записывает в FliteRate значение GetFliteMinimumRate() + (InRate * (GetFliteMaximumRate() - GetFliteMinimumRate()))
228 Вызывает ensure(FliteRate >= GetFliteMinimumRate() && FliteRate <= GetFliteMaximumRate())
229 Если (FliteCurrentVoice)
232   Вызывает feat_set_float(FliteCurrentVoice->features, "duration_stretch", (1.0f / FliteRate))
```

<a id="sym-330351"></a>

## FliteSpeechStreaming::DECLARE_DELEGATE_OneParam

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 13 · prototype

```
FliteSpeechStreaming::DECLARE_DELEGATE_OneParam(FOnSynthesizedSpeechChunk,FFliteSynthesizedSpeechData)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSynthesizedSpeechChunk,FFliteSynthesizedSpeechData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-330352"></a>

## FFliteAdapter::FFliteAdapter

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 26 · prototype

```
FFliteAdapter::FFliteAdapter()
```

[Разбор связанной реализации](symbols-0331.md#sym-330340)

<a id="sym-330353"></a>

## FFliteAdapter::~FFliteAdapter

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 27 · prototype

```
FFliteAdapter::~FFliteAdapter()
```

[Разбор связанной реализации](symbols-0331.md#sym-330341)

<a id="sym-330354"></a>

## FFliteAdapter::StartSynthesizeSpeechData_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 29 · prototype

```
void FFliteAdapter::StartSynthesizeSpeechData_GameThread(const FString & InText)
```

[Разбор связанной реализации](symbols-0331.md#sym-330345)

Комментарий исходника

```
Starts synthesizing the given text into speech. Must be called from the game thread.
```

<a id="sym-330355"></a>

## FFliteAdapter::StopSynthesizeSpeechData_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 31 · prototype

```
void FFliteAdapter::StopSynthesizeSpeechData_GameThread()
```

[Разбор связанной реализации](symbols-0331.md#sym-330346)

Комментарий исходника

```
Stops the synthesis of the current text
```

<a id="sym-330356"></a>

## FFliteAdapter::SynthesizeSpeechData_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 33 · prototype

```
void FFliteAdapter::SynthesizeSpeechData_AnyThread(const FString & InText)
```

[Разбор связанной реализации](symbols-0331.md#sym-330344)

Комментарий исходника

```
Called in background threads to
```

<a id="sym-330357"></a>

## FFliteAdapter::GetRate_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 41 · prototype

```
float FFliteAdapter::GetRate_GameThread() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330349)

Комментарий исходника

```
Gets the speech rate Flite is synthesizing text in Unreal units. 
* Value guaranteed to be between 0.0f and 1.0f
```

<a id="sym-330358"></a>

## FFliteAdapter::SetRate_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 46 · prototype

```
void FFliteAdapter::SetRate_GameThread(float InRate)
```

[Разбор связанной реализации](symbols-0331.md#sym-330350)

Комментарий исходника

```
Sets the speech rate for Flite to synthesize text at.
User expected to pass in a value between 0.0f and 1.0f
```

<a id="sym-330359"></a>

## FFliteAdapter::GetFliteMaximumRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 50 · prototype

```
float FFliteAdapter::GetFliteMaximumRate() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330347)

Комментарий исходника

```
Returns the maximum speech rate allowed in Flite units
```

<a id="sym-330360"></a>

## FFliteAdapter::GetFliteMinimumRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 52 · prototype

```
float FFliteAdapter::GetFliteMinimumRate() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330348)

Комментарий исходника

```
Returns the minimum speech rate allowed in Flite units
```

<a id="sym-330361"></a>

## FFliteAdapter::RegisterVoices

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 54 · prototype

```
void FFliteAdapter::RegisterVoices()
```

[Разбор связанной реализации](symbols-0331.md#sym-330342)

Комментарий исходника

```
Register all desired voices for Flite
```

<a id="sym-330362"></a>

## FFliteAdapter::UnregisterVoices

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteAdapter.h, строка 56 · prototype

```
void FFliteAdapter::UnregisterVoices()
```

[Разбор связанной реализации](symbols-0331.md#sym-330343)

Комментарий исходника

```
Unregister all voices used from Flite
```

<a id="sym-330363"></a>

## cst_safe_alloc

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteMallocOverrides.cpp, строка 20 · function

```
void * cst_safe_alloc(int size)
```

Возвращает результат cst_safe_calloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–24

```
23 Возвращает cst_safe_calloc(size)
```

<a id="sym-330364"></a>

## cst_safe_calloc

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteMallocOverrides.cpp, строка 26 · function

```
void * cst_safe_calloc(int size)
```

AST · строки 26–41

```
28 Вызывает LLM_SCOPE(ELLMTag::UI)
29 Если (size >= 0)
32   Если (size == 0)
34     Операция — ++size
36   Объявляет — void* Ptr = FMemory::Malloc(size);
37   Вызывает FMemory::Memzero(Ptr, size)
38   Возвращает Ptr
40 Возвращает nullptr
```

<a id="sym-330365"></a>

## cst_safe_realloc

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteMallocOverrides.cpp, строка 43 · function

```
void * cst_safe_realloc(void * p,int size)
```

AST · строки 43–47

```
45 Вызывает LLM_SCOPE(ELLMTag::UI)
46 Возвращает FMemory::Realloc(p, size)
```

<a id="sym-330366"></a>

## cst_free

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteMallocOverrides.cpp, строка 49 · function

```
void cst_free(void * p)
```

Передаёт управление FMemory::Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FMemory::Free(p)
```

<a id="sym-330367"></a>

## FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.cpp, строка 6 · function

```
FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData()
```

AST · строки 6–12

```
7 Инициализирует — : SampleRate(INDEX_NONE) , NumChannels(INDEX_NONE) , bIsLastChunk(false)
10 Пустое тело функции.
```

<a id="sym-330368"></a>

## FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.cpp, строка 14 · function

```
FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData(TArray<float> InSpeechBuffer,int32 InSampleRate,int32 InNumChannels)
```

AST · строки 14–21

```
15 Инициализирует — : SpeechBuffer(MoveTemp(InSpeechBuffer)) , SampleRate(InSampleRate) , NumChannels(InNumChannels) , bIsLastChunk(false)
19 Пустое тело функции.
```

<a id="sym-330369"></a>

## FFliteSynthesizedSpeechData::IsValid

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.cpp, строка 23 · function

```
bool FFliteSynthesizedSpeechData::IsValid() const
```

AST · строки 23–28

```
25 Возвращает NumChannels > 0 && NumChannels < 3 && SampleRate > 0
```

<a id="sym-330370"></a>

## FFliteSynthesizedSpeechData::Reset

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.cpp, строка 30 · function

```
void FFliteSynthesizedSpeechData::Reset()
```

AST · строки 30–35

```
32 Вызывает SpeechBuffer.Reset()
33 Записывает в SampleRate значение INDEX_NONE
34 Записывает в NumChannels значение INDEX_NONE
```

<a id="sym-330371"></a>

## FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 11 · prototype

```
FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData()
```

[Разбор связанной реализации](symbols-0331.md#sym-330367)

<a id="sym-330372"></a>

## FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 13 · prototype

```
FFliteSynthesizedSpeechData::FFliteSynthesizedSpeechData(TArray<float> InSpeechBuffer,int32 InSampleRate,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0331.md#sym-330368)

Комментарий исходника

```
TArrays to be passed by move construction
```

<a id="sym-330373"></a>

## FFliteSynthesizedSpeechData::HasData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 14 · function

```
bool FFliteSynthesizedSpeechData::HasData() const
```

AST · строки 14–14

```
14 Возвращает SpeechBuffer.Num() > 0
```

<a id="sym-330374"></a>

## FFliteSynthesizedSpeechData::IsValid

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 15 · prototype

```
bool FFliteSynthesizedSpeechData::IsValid() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330369)

<a id="sym-330375"></a>

## FFliteSynthesizedSpeechData::Reset

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 16 · prototype

```
void FFliteSynthesizedSpeechData::Reset()
```

[Разбор связанной реализации](symbols-0331.md#sym-330370)

<a id="sym-330376"></a>

## FFliteSynthesizedSpeechData::GetNumSpeechSamples

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 17 · function

```
int32 FFliteSynthesizedSpeechData::GetNumSpeechSamples() const
```

Возвращает результат SpeechBuffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает SpeechBuffer.Num()
```

<a id="sym-330377"></a>

## FFliteSynthesizedSpeechData::GetSpeechData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 18 · function

```
float * FFliteSynthesizedSpeechData::GetSpeechData()
```

Возвращает результат SpeechBuffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает SpeechBuffer.GetData()
```

<a id="sym-330378"></a>

## FFliteSynthesizedSpeechData::IsLastChunk

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteSynthesizedSpeechData.h, строка 19 · function

```
bool FFliteSynthesizedSpeechData::IsLastChunk() const
```

AST · строки 19–19

```
19 Возвращает bIsLastChunk
```

<a id="sym-330379"></a>

## FFliteTextToSpeech::FFliteTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 22 · function

```
FFliteTextToSpeech::FFliteTextToSpeech()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-330380"></a>

## FFliteTextToSpeech::~FFliteTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 26 · function

```
FFliteTextToSpeech::~FFliteTextToSpeech()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Deactivate()
```

<a id="sym-330381"></a>

## FFliteTextToSpeech::Speak

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 31 · function

```
void FFliteTextToSpeech::Speak(const FString & InStringToSpeak)
```

AST · строки 31–44

```
33 Вызывает check(IsInGameThread())
34 Если (IsActive())
36   Если (IsSpeaking())
38     Вызывает StopSpeaking()
40   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Starting to synthesize text: %ls", *InStringToSpeak)
41   Вызывает FliteAdapter->StartSynthesizeSpeechData_GameThread(InStringToSpeak)
42   Вызывает TTSSubmixListener->StartPlayback_GameThread()
```

<a id="sym-330382"></a>

## FFliteTextToSpeech::IsSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 46 · function

```
bool FFliteTextToSpeech::IsSpeaking() const
```

AST · строки 46–54

```
48 Вызывает check(IsInGameThread())
49 Если (IsActive())
51   Возвращает TTSSubmixListener->IsPlaybackActive()
53 Возвращает false
```

<a id="sym-330383"></a>

## FFliteTextToSpeech::StopSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 56 · function

```
void FFliteTextToSpeech::StopSpeaking()
```

AST · строки 56–68

```
58 Вызывает check(IsInGameThread())
59 Если (IsActive())
61   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Stopping speech synthesis.")
62   Вызывает FliteAdapter->StopSynthesizeSpeechData_GameThread()
63   Если (IsSpeaking())
65     Вызывает TTSSubmixListener->StopPlayback_GameThread()
```

<a id="sym-330384"></a>

## FFliteTextToSpeech::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 70 · function

```
float FFliteTextToSpeech::GetVolume() const
```

AST · строки 70–78

```
72 Вызывает check(IsInGameThread())
73 Если (IsActive())
75   Возвращает TTSSubmixListener->GetVolume()
77 Возвращает 0.0f
```

<a id="sym-330385"></a>

## FFliteTextToSpeech::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 80 · function

```
void FFliteTextToSpeech::SetVolume(float InVolume)
```

AST · строки 80–88

```
82 Вызывает check(IsInGameThread())
83 Если (IsActive())
85   Объявляет — float ClampedVolume = FMath::Clamp(InVolume, 0.0f, 1.0f);
86   Вызывает TTSSubmixListener->SetVolume(ClampedVolume)
```

<a id="sym-330386"></a>

## FFliteTextToSpeech::GetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 90 · function

```
float FFliteTextToSpeech::GetRate() const
```

AST · строки 90–98

```
92 Вызывает check(IsInGameThread())
93 Если (IsActive())
95   Возвращает FliteAdapter->GetRate_GameThread()
97 Возвращает 0.0f
```

<a id="sym-330387"></a>

## FFliteTextToSpeech::SetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 100 · function

```
void FFliteTextToSpeech::SetRate(float InRate)
```

AST · строки 100–109

```
102 Вызывает check(IsInGameThread())
103 Если (IsActive())
105   Объявляет — float ClampedRate = FMath::Clamp(InRate, 0.0f, 1.0f);
106   Вызывает FliteAdapter->SetRate_GameThread(ClampedRate)
```

<a id="sym-330388"></a>

## FFliteTextToSpeech::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 111 · function

```
void FFliteTextToSpeech::Mute()
```

AST · строки 111–119

```
113 Вызывает check(IsInGameThread())
114 Если (IsActive())
116   Вызывает SetMuted(true)
117   Вызывает TTSSubmixListener->Mute()
```

<a id="sym-330389"></a>

## FFliteTextToSpeech::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 121 · function

```
void FFliteTextToSpeech::Unmute()
```

AST · строки 121–129

```
123 Вызывает check(IsInGameThread())
124 Если (IsActive())
126   Вызывает SetMuted(false)
127   Вызывает TTSSubmixListener->Unmute()
```

<a id="sym-330390"></a>

## FFliteTextToSpeech::OnActivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 131 · function

```
void FFliteTextToSpeech::OnActivated()
```

AST · строки 131–153

```
133 Вызывает check(IsInGameThread())
134 Вызывает UE_LOGF(LogTextToSpeech, Verbose, "Activating speech synthesis")
135 Вызывает FliteSpeechStreaming::OnSynthesizedSpeechChunk.BindRaw(this, &FFliteTextToSpeech::OnSynthesizedSpeechChunk_AnyThread)
136 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
138   Если (FAudioDeviceHandle AudioDeviceHandle = AudioDeviceManager->GetMainAudioDeviceHandle())
140     Если (FAudioDevice* AudioDevice = AudioDeviceHandle.GetAudioDevice())
142       Записывает в FliteAdapter значение MakeUnique<FFliteAdapter>()
143       Записывает в TTSSubmixListener значение MakeShared<FFliteTextToSpeechSubmixListener>(GetId())
144       Вызывает AudioDeviceHandle->RegisterSubmixBufferListener(TTSSubmixListener->AsShared(), AudioDevice->GetMainSubmixObject())
147       Объявляет — FAudioCommandFence Fence;
148       Вызывает Fence.BeginFence()
149       Вызывает Fence.Wait()
```

<a id="sym-330391"></a>

## FFliteTextToSpeech::OnDeactivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 155 · function

```
void FFliteTextToSpeech::OnDeactivated()
```

AST · строки 155–179

```
157 Вызывает check(IsInGameThread())
158 Вызывает UE_LOGF(LogTextToSpeech, Verbose, "Deactivating text to speech.")
159 Если (IsSpeaking())
161   Вызывает StopSpeaking()
163 Если (FliteSpeechStreaming::OnSynthesizedSpeechChunk.IsBound())
165   Вызывает FliteSpeechStreaming::OnSynthesizedSpeechChunk.Unbind()
167 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
169   Если (FAudioDeviceHandle AudioDeviceHandle = AudioDeviceManager->GetMainAudioDeviceHandle())
171     Вызывает AudioDeviceHandle->UnregisterSubmixBufferListener(TTSSubmixListener->AsShared(), AudioDeviceHandle->GetMainSubmixObject())
172     Объявляет — FAudioCommandFence Fence;
173     Вызывает Fence.BeginFence()
174     Вызывает Fence.Wait()
176   Записывает в FliteAdapter значение nullptr
177   Вызывает TTSSubmixListener.Reset()
```

<a id="sym-330392"></a>

## FFliteTextToSpeech::OnSynthesizedSpeechChunk_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.cpp, строка 181 · function

```
void FFliteTextToSpeech::OnSynthesizedSpeechChunk_AnyThread(FFliteSynthesizedSpeechData InSynthesizedSpeechData)
```

AST · строки 181–187

```
183 Если (IsActive())
185   Вызывает TTSSubmixListener->QueueSynthesizedSpeechChunk_AnyThread(MoveTemp(InSynthesizedSpeechData))
```

<a id="sym-330393"></a>

## FFliteTextToSpeech::FFliteTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 13 · prototype

```
FFliteTextToSpeech::FFliteTextToSpeech()
```

[Разбор связанной реализации](symbols-0331.md#sym-330379)

<a id="sym-330394"></a>

## FFliteTextToSpeech::~FFliteTextToSpeech

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 14 · prototype

```
FFliteTextToSpeech::~FFliteTextToSpeech()
```

[Разбор связанной реализации](symbols-0331.md#sym-330380)

<a id="sym-330395"></a>

## FFliteTextToSpeech::Speak

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 17 · prototype

```
void FFliteTextToSpeech::Speak(const FString & InStringToSpeak)
```

[Разбор связанной реализации](symbols-0331.md#sym-330381)

Комментарий исходника

```
FTextToSpeechBase
```

<a id="sym-330396"></a>

## FFliteTextToSpeech::IsSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 18 · prototype

```
bool FFliteTextToSpeech::IsSpeaking() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330382)

<a id="sym-330397"></a>

## FFliteTextToSpeech::StopSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 19 · prototype

```
void FFliteTextToSpeech::StopSpeaking()
```

[Разбор связанной реализации](symbols-0331.md#sym-330383)

<a id="sym-330398"></a>

## FFliteTextToSpeech::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 20 · prototype

```
float FFliteTextToSpeech::GetVolume() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330384)

<a id="sym-330399"></a>

## FFliteTextToSpeech::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 21 · prototype

```
void FFliteTextToSpeech::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0331.md#sym-330385)

<a id="sym-330400"></a>

## FFliteTextToSpeech::GetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 22 · prototype

```
float FFliteTextToSpeech::GetRate() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330386)

<a id="sym-330401"></a>

## FFliteTextToSpeech::SetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 23 · prototype

```
void FFliteTextToSpeech::SetRate(float InRate)
```

[Разбор связанной реализации](symbols-0331.md#sym-330387)

<a id="sym-330402"></a>

## FFliteTextToSpeech::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 24 · prototype

```
void FFliteTextToSpeech::Mute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330388)

<a id="sym-330403"></a>

## FFliteTextToSpeech::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 25 · prototype

```
void FFliteTextToSpeech::Unmute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330389)

<a id="sym-330404"></a>

## FFliteTextToSpeech::OnActivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 27 · prototype

```
void FFliteTextToSpeech::OnActivated()
```

[Разбор связанной реализации](symbols-0331.md#sym-330390)

<a id="sym-330405"></a>

## FFliteTextToSpeech::OnDeactivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 28 · prototype

```
void FFliteTextToSpeech::OnDeactivated()
```

[Разбор связанной реализации](symbols-0331.md#sym-330391)

<a id="sym-330406"></a>

## FFliteTextToSpeech::OnSynthesizedSpeechChunk_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeech.h, строка 35 · prototype

```
void FFliteTextToSpeech::OnSynthesizedSpeechChunk_AnyThread(FFliteSynthesizedSpeechData InSynthesizedSpeechData)
```

[Разбор связанной реализации](symbols-0331.md#sym-330392)

Комментарий исходника

```
Callback to queue synthesized audio data into the submix listener for playback
Should only be called by worker threads in background threads
```

<a id="sym-330407"></a>

## FFliteTextToSpeechSubmixListener::FFliteTextToSpeechSubmixListener

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 12 · function

```
FFliteTextToSpeechSubmixListener::FFliteTextToSpeechSubmixListener(TextToSpeechId InOwningTTSId)
```

AST · строки 12–23

```
13 Инициализирует — : OwningTTSId(InOwningTTSId) , Volume(1.0f) , bAllowPlayback(false) , bMuted(false)
19 Вызывает check(InOwningTTSId != FTextToSpeechBase::InvalidTextToSpeechId)
22 Вызывает AudioResampler.Init(Audio::EResamplingMethod::Linear, 1.0f, 1)
```

<a id="sym-330408"></a>

## FFliteTextToSpeechSubmixListener::~FFliteTextToSpeechSubmixListener

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 25 · function

```
FFliteTextToSpeechSubmixListener::~FFliteTextToSpeechSubmixListener()
```

Передаёт управление StopPlayback_GameThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает StopPlayback_GameThread()
```

<a id="sym-330409"></a>

## FFliteTextToSpeechSubmixListener::GetListenerName

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 30 · function

```
const FString & FFliteTextToSpeechSubmixListener::GetListenerName() const
```

Границы Ctags · строки 30–34

```
32 Объявляет — static const FString ListenerName = TEXT("Flite Text-To-Speech Listener");
33 Возвращает ListenerName
```

<a id="sym-330410"></a>

## FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 36 · function

```
void FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

AST · строки 36–90

```
38 Если (!bAllowPlayback)
40   Завершает вызов без значения
42 Объявляет — const int32 NumFrames = NumSamples / NumChannels;
43 Вызывает OutputSpeechBuffer.Reset()
44 Вызывает OutputSpeechBuffer.AddZeroed(NumFrames)
46 Объявляет — bool bPlayedLastChunk = false;
47 Объявляет — int32 NumPoppedSamples = 0;
49 Объявляет — FScopeLock Lock(&SynthesizedSpeechBufferCS);
50 Если (SynthesizedSpeechBuffer.IsEmpty())
52   Завершает вызов без значения
54 Записывает в NumPoppedSamples значение SynthesizedSpeechBuffer.PopData_AudioRenderThread(OutputSpeechBuffer, NumFrames, bPlayedLastChunk)
62 Объявляет — float VolumeMultiplier = bMuted ? 0.0f : Volume.load();
63 Вызывает ensure(VolumeMultiplier >= 0 && VolumeMultiplier <= 1.0)
67 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumPoppedSamples; ++FrameIndex)
70   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < 2; ++ChannelIndex)
72     Обновляет AudioData[FrameIndex * NumChannels + ChannelIndex] операцией += с OutputSpeechBuffer[FrameIndex] * VolumeMultiplier
75 Если (bPlayedLastChunk)
77   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Finishing playing last chunk of audio.")
78   Объявляет — TextToSpeechId IdCopy = OwningTTSId;
79   Объявляет — const TMap<TextToSpeechId, TWeakPtr<FTextToSpeechBase>>& ActiveTextToSpeechMapRef = ActiveTextToSpeechMap;
80   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([IdCopy, ActiveTextToSpeechMapRef]() { const TWeakPtr<FTextToSpeechBase>* TTSPtr = ActiveTextToSpeechMapRef.Find(IdCopy); if (TTSPtr && TTSPtr->IsValid()) { TTSPtr->Pin()->OnTextToSpeechFinishSpeaking_GameThread(); } }, TStatId(), NULL, ENamedThreads::GameThread)
88   Записывает в bAllowPlayback значение false
```

<a id="sym-330411"></a>

## FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer::__anon220e08810102

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 81 · function

```
FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer::__anon220e08810102()
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [IdCopy, ActiveTextToSpeechMapRef]
82 Объявляет — const TWeakPtr<FTextToSpeechBase>* TTSPtr = ActiveTextToSpeechMapRef.Find(IdCopy);
83 Если (TTSPtr && TTSPtr->IsValid())
85   Вызывает TTSPtr->Pin()->OnTextToSpeechFinishSpeaking_GameThread()
```

<a id="sym-330412"></a>

## FFliteTextToSpeechSubmixListener::IsRenderingAudio

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 92 · function

```
bool FFliteTextToSpeechSubmixListener::IsRenderingAudio() const
```

AST · строки 92–95

```
94 Возвращает bAllowPlayback
```

<a id="sym-330413"></a>

## FFliteTextToSpeechSubmixListener::StartPlayback_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 97 · function

```
void FFliteTextToSpeechSubmixListener::StartPlayback_GameThread()
```

AST · строки 97–101

```
99 Вызывает ensure(IsInGameThread())
100 Записывает в bAllowPlayback значение true
```

<a id="sym-330414"></a>

## FFliteTextToSpeechSubmixListener::QueueSynthesizedSpeechChunk_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 103 · function

```
void FFliteTextToSpeechSubmixListener::QueueSynthesizedSpeechChunk_AnyThread(FFliteSynthesizedSpeechData InSynthesizedSpeechChunk)
```

AST · строки 103–144

```
106 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
108   Если (FAudioDeviceHandle AudioDeviceHandle = AudioDeviceManager->GetMainAudioDeviceHandle())
110     Объявляет — const int32 SampleRate = AudioDeviceHandle->GetSampleRate();
112     Объявляет — float SampleRateConversionRatio = static_cast<float>(SampleRate) / static_cast<float>(InSynthesizedSpeechChunk.SampleRate);
113     Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Sample rate conversion ratio is : %f.", SampleRateConversionRatio)
114     Вызывает AudioResampler.SetSampleRateRatio(SampleRateConversionRatio)
118     Объявляет — int32 NumConvertedSamples = InSynthesizedSpeechChunk.SampleRate / SampleRateConversionRatio;
119     Объявляет — int32 OutputSamples = INDEX_NONE;
120     Объявляет — TArray<float> SampleRateConversionBuffer;
121     Вызывает SampleRateConversionBuffer.AddZeroed(NumConvertedSamples)
123     Объявляет — int32 ErrorCode = AudioResampler.ProcessAudio(InSynthesizedSpeechChunk.GetSpeechData(), InSynthesizedSpeechChunk.GetNumSpeechSamples(), InSynthesizedSpeechChunk.IsLastChunk(), SampleRateConversionBuffer.GetData(), SampleRateConversionBuffer.Num(), OutputSamples);
124     Вызывает ensure(OutputSamples <= NumConvertedSamples)
125     Если (ErrorCode != 0)
127       Вызывает UE_LOGF(LogTextToSpeech, Warning, "Problem occured resampling Flite speech data.")
128       Вызывает ensure(false)
131     Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Calculated SRC buffer size: %i. Actual output samples: %i.", NumConvertedSamples, OutputSamples)
132     Вызывает SampleRateConversionBuffer.SetNum(OutputSamples)
134     Записывает в InSynthesizedSpeechChunk.SpeechBuffer значение MoveTemp(SampleRateConversionBuffer)
136     Объявляет — FScopeLock Lock(&SynthesizedSpeechBufferCS);
137     Вызывает SynthesizedSpeechBuffer.PushData(MoveTemp(InSynthesizedSpeechChunk))
139     Завершает вызов без значения
143 Вызывает ensure(false)
```

<a id="sym-330415"></a>

## FFliteTextToSpeechSubmixListener::StopPlayback_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 146 · function

```
void FFliteTextToSpeechSubmixListener::StopPlayback_GameThread()
```

AST · строки 146–156

```
148 Вызывает check(IsInGameThread())
149 Записывает в bAllowPlayback значение false
152 Объявляет — FScopeLock Lock(&SynthesizedSpeechBufferCS);
153 Вызывает SynthesizedSpeechBuffer.Reset_GameThread()
155 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Emptied speech buffer.")
```

<a id="sym-330416"></a>

## FFliteTextToSpeechSubmixListener::IsPlaybackActive

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 158 · function

```
bool FFliteTextToSpeechSubmixListener::IsPlaybackActive() const
```

AST · строки 158–161

```
160 Возвращает bAllowPlayback
```

<a id="sym-330417"></a>

## FFliteTextToSpeechSubmixListener::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 163 · function

```
float FFliteTextToSpeechSubmixListener::GetVolume() const
```

AST · строки 163–171

```
165 Вызывает ensure(IsInGameThread())
166 Если (bMuted)
168   Возвращает 0
170 Возвращает Volume.load()
```

<a id="sym-330418"></a>

## FFliteTextToSpeechSubmixListener::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 173 · function

```
void FFliteTextToSpeechSubmixListener::SetVolume(float InVolume)
```

AST · строки 173–178

```
175 Вызывает ensure(IsInGameThread())
176 Вызывает ensure(InVolume >= 0 && InVolume <= 1.0f)
177 Вызывает Volume.store(InVolume)
```

<a id="sym-330419"></a>

## FFliteTextToSpeechSubmixListener::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 180 · function

```
void FFliteTextToSpeechSubmixListener::Mute()
```

Выполняет присваивание bMuted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–183

```
182 Записывает в bMuted значение true
```

<a id="sym-330420"></a>

## FFliteTextToSpeechSubmixListener::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 185 · function

```
void FFliteTextToSpeechSubmixListener::Unmute()
```

Выполняет присваивание bMuted из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в bMuted значение false
```

<a id="sym-330421"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::FSynthesizedSpeechBuffer

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 199 · function

```
FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::FSynthesizedSpeechBuffer()
```

Границы Ctags · строки 199–206

```
204 Пустое тело функции.
```

<a id="sym-330422"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PushData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 208 · function

```
void FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PushData(FFliteSynthesizedSpeechData InSpeechData)
```

Границы Ctags · строки 208–218

```
210 Если (IsFull())
213   Вызывает UE_LOGF(LogTextToSpeech, Verbose, "Flite audio buffer ran out of space. ")
214   Вызывает ensure(false)
216 Записывает в SynthesizedSpeechChunks[WriteIndex] значение MoveTemp(InSpeechData)
217 Записывает в WriteIndex значение SynthesizedSpeechChunks.GetNextIndex(WriteIndex)
```

<a id="sym-330423"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PopData_AudioRenderThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 220 · function

```
int32 FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PopData_AudioRenderThread(TArray<float> & OutBuffer,int32 NumRequestedSamples,bool & bOutPoppingLastChunk)
```

Границы Ctags · строки 220–288

```
222 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Popping speech data. %i samples requested.", NumRequestedSamples)
223 Записывает в bOutPoppingLastChunk значение false
224 Если (IsEmpty() || (NumRequestedSamples < 1))
226   Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "SPeech buffer is empty. No data popped.")
227   Возвращает NumRequestedSamples
229 Объявляет — int32 NumPoppedSamples = 0;
230 Цикл с условием — while (NumPoppedSamples < NumRequestedSamples)
233   Вызывает check(NumPoppedSamples < NumRequestedSamples)
234   Объявляет — FFliteSynthesizedSpeechData& CurrentChunk = SynthesizedSpeechChunks[ReadIndex];
235   Объявляет — const int32 NumRemainingRequestedSamples = NumRequestedSamples - NumPoppedSamples;
236   Объявляет — const int32 NumRemainingSamplesInChunk = CurrentChunk.GetNumSpeechSamples() - ChunkReadIndex;
239   Если (NumRemainingSamplesInChunk == 0)
243     Записывает в ChunkReadIndex значение 0
244     Записывает в ReadIndex значение SynthesizedSpeechChunks.GetNextIndex(ReadIndex)
245     Объявляет — const bool bIsLastChunk = CurrentChunk.IsLastChunk();
246     Вызывает CurrentChunk.Reset()
248     Если (bIsLastChunk)
250       Записывает в bOutPoppingLastChunk значение true
251       Выходит из ближайшего цикла или switch — break;
254   Иначе
254     Если (NumRemainingRequestedSamples >= NumRemainingSamplesInChunk)
257       Вызывает FMemory::Memcpy(&OutBuffer[NumPoppedSamples], &CurrentChunk.GetSpeechData()[ChunkReadIndex], NumRemainingSamplesInChunk * sizeof(float))
258       Обновляет NumPoppedSamples операцией += с NumRemainingSamplesInChunk
259       Вызывает ensure(NumPoppedSamples <= NumRequestedSamples && NumPoppedSamples > 0)
260       Записывает в ChunkReadIndex значение 0
261       Записывает в ReadIndex значение SynthesizedSpeechChunks.GetNextIndex(ReadIndex)
262       Объявляет — const bool bIsLastChunk = CurrentChunk.IsLastChunk();
263       Вызывает CurrentChunk.Reset()
265       Если (bIsLastChunk)
267         Записывает в bOutPoppingLastChunk значение true
268         Выходит из ближайшего цикла или switch — break;
271     Иначе
274       Вызывает FMemory::Memcpy(&OutBuffer[NumPoppedSamples], &CurrentChunk.GetSpeechData()[ChunkReadIndex], NumRemainingRequestedSamples * sizeof(float))
275       Обновляет NumPoppedSamples операцией += с NumRemainingRequestedSamples
276       Вызывает ensure(NumPoppedSamples <= NumRequestedSamples && NumPoppedSamples > 0)
277       Обновляет ChunkReadIndex операцией += с NumRemainingRequestedSamples
280   Если (IsEmpty())
282     Выходит из ближайшего цикла или switch — break;
285 Вызывает UE_LOGF(LogTextToSpeech, VeryVerbose, "Number of samples popped: %i", NumPoppedSamples)
286 Вызывает ensure(NumPoppedSamples <= NumRequestedSamples && NumPoppedSamples > 0)
287 Возвращает NumPoppedSamples
```

<a id="sym-330424"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::Reset_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 291 · function

```
void FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::Reset_GameThread()
```

Границы Ctags · строки 291–295

```
293 Записывает в ReadIndex значение WriteIndex
294 Записывает в ChunkReadIndex значение 0
```

<a id="sym-330425"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsEmpty

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 297 · function

```
bool FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsEmpty() const
```

Границы Ctags · строки 297–300

```
299 Возвращает ReadIndex == WriteIndex
299 Операция — ;
```

<a id="sym-330426"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::GetCurrentChunk_AudioRenderThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 302 · function

```
const FFliteSynthesizedSpeechData & FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::GetCurrentChunk_AudioRenderThread() const
```

Возвращает результат индексирования SynthesizedSpeechChunks значением ReadIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SynthesizedSpeechChunks.

Границы Ctags · строки 302–305

```
304 Возвращает SynthesizedSpeechChunks[ReadIndex]
```

<a id="sym-330427"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsFull

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.cpp, строка 307 · function

```
bool FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsFull() const
```

Границы Ctags · строки 307–312

```
311 Возвращает SynthesizedSpeechChunks.GetNextIndex(WriteIndex) == ReadIndex
```

<a id="sym-330428"></a>

## FFliteTextToSpeechSubmixListener::FFliteTextToSpeechSubmixListener

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 17 · prototype

```
FFliteTextToSpeechSubmixListener::FFliteTextToSpeechSubmixListener(TextToSpeechId InOwningTTSId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330407)

<a id="sym-330429"></a>

## FFliteTextToSpeechSubmixListener::~FFliteTextToSpeechSubmixListener

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 18 · prototype

```
FFliteTextToSpeechSubmixListener::~FFliteTextToSpeechSubmixListener()
```

[Разбор связанной реализации](symbols-0331.md#sym-330408)

<a id="sym-330430"></a>

## FFliteTextToSpeechSubmixListener::StartPlayback_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 21 · prototype

```
void FFliteTextToSpeechSubmixListener::StartPlayback_GameThread()
```

[Разбор связанной реализации](symbols-0331.md#sym-330413)

Комментарий исходника

```
Starts playback and allows any queued audio datat to be played
```

<a id="sym-330431"></a>

## FFliteTextToSpeechSubmixListener::QueueSynthesizedSpeechChunk_AnyThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 26 · prototype

```
void FFliteTextToSpeechSubmixListener::QueueSynthesizedSpeechChunk_AnyThread(FFliteSynthesizedSpeechData InSynthesizedSpeechChunk)
```

[Разбор связанной реализации](symbols-0331.md#sym-330414)

Комментарий исходника

```
* Queues a chunk of synthesized audio streamed from the flite library. 
Called by background worker threads.
```

<a id="sym-330432"></a>

## FFliteTextToSpeechSubmixListener::StopPlayback_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 28 · prototype

```
void FFliteTextToSpeechSubmixListener::StopPlayback_GameThread()
```

[Разбор связанной реализации](symbols-0331.md#sym-330415)

Комментарий исходника

```
Stops playback and stops all audio from playing
```

<a id="sym-330433"></a>

## FFliteTextToSpeechSubmixListener::IsPlaybackActive

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 30 · prototype

```
bool FFliteTextToSpeechSubmixListener::IsPlaybackActive() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330416)

Комментарий исходника

```
Returns true if the submix listener is playing the queued speech audio data. Else false
```

<a id="sym-330434"></a>

## FFliteTextToSpeechSubmixListener::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 32 · prototype

```
void FFliteTextToSpeechSubmixListener::Mute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330419)

Комментарий исходника

```
Mutes the submix listener. No speech audio data will be played
```

<a id="sym-330435"></a>

## FFliteTextToSpeechSubmixListener::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 34 · prototype

```
void FFliteTextToSpeechSubmixListener::Unmute()
```

[Разбор связанной реализации](symbols-0331.md#sym-330420)

Комментарий исходника

```
Unmutes the submix listener. Speech audio data will be audible again
```

<a id="sym-330436"></a>

## FFliteTextToSpeechSubmixListener::IsMuted

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 36 · function

```
bool FFliteTextToSpeechSubmixListener::IsMuted() const
```

AST · строки 36–36

```
36 Возвращает bMuted
```

<a id="sym-330437"></a>

## FFliteTextToSpeechSubmixListener::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 38 · prototype

```
float FFliteTextToSpeechSubmixListener::GetVolume() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330417)

Комментарий исходника

```
Returns the volume the speech data is played at
```

<a id="sym-330438"></a>

## FFliteTextToSpeechSubmixListener::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 40 · prototype

```
void FFliteTextToSpeechSubmixListener::SetVolume(float InVolume)
```

[Разбор связанной реализации](symbols-0331.md#sym-330418)

Комментарий исходника

```
Sets the volume the speech data should be played at
```

<a id="sym-330439"></a>

## FFliteTextToSpeechSubmixListener::GetListenerName

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 43 · prototype

```
const FString & FFliteTextToSpeechSubmixListener::GetListenerName() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330409)

Комментарий исходника

```
ISubmixBufferListener
```

<a id="sym-330440"></a>

## FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 44 · prototype

```
void FFliteTextToSpeechSubmixListener::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-0331.md#sym-330410)

<a id="sym-330441"></a>

## FFliteTextToSpeechSubmixListener::IsRenderingAudio

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 45 · prototype

```
bool FFliteTextToSpeechSubmixListener::IsRenderingAudio() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330412)

<a id="sym-330442"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::FSynthesizedSpeechBuffer

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 51 · prototype

```
FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::FSynthesizedSpeechBuffer()
```

[Разбор связанной реализации](symbols-0331.md#sym-330421)

<a id="sym-330443"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PushData

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 53 · prototype

```
void FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PushData(FFliteSynthesizedSpeechData InSpeechData)
```

[Разбор связанной реализации](symbols-0331.md#sym-330422)

Комментарий исходника

```
Should only be called in background thread
```

<a id="sym-330444"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PopData_AudioRenderThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 61 · prototype

```
int32 FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::PopData_AudioRenderThread(TArray<float> & OutBuffer,int32 NumRequestedSamples,bool & bOutPoppingLastChunk)
```

[Разбор связанной реализации](symbols-0331.md#sym-330423)

Комментарий исходника

```
Should only be called from audio render thread 
Expects a zeroed out buffer. 
Note that it is possible for the buffer to not be empty but pop 0 data from a chunk
due to Flite's occassional streaming of a 0 data chunk with a flag indicating that the chunk 
is finished synthesizing.
```

<a id="sym-330445"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::Reset_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 63 · prototype

```
void FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::Reset_GameThread()
```

[Разбор связанной реализации](symbols-0331.md#sym-330424)

Комментарий исходника

```
Should only be called from game thread
```

<a id="sym-330446"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsEmpty

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 64 · prototype

```
bool FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsEmpty() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330425)

<a id="sym-330447"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::GetCurrentChunk_AudioRenderThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 66 · prototype

```
const FFliteSynthesizedSpeechData & FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::GetCurrentChunk_AudioRenderThread() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330426)

Комментарий исходника

```
Should only be called from audio render thread
```

<a id="sym-330448"></a>

## FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsFull

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Flite/FliteTextToSpeechSubmixListener.h, строка 68 · prototype

```
bool FFliteTextToSpeechSubmixListener::FSynthesizedSpeechBuffer::IsFull() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330427)

<a id="sym-330449"></a>

## FTextToSpeechBase::FTextToSpeechBase

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/GenericPlatform/TextToSpeechBase.cpp, строка 11 · function

```
FTextToSpeechBase::FTextToSpeechBase()
```

AST · строки 11–25

```
12 Инициализирует — : bMuted(false) , bActive(false)
15 Объявляет — static TextToSpeechId RuntimeIdCounter = 0;
16 Если (RuntimeIdCounter == TNumericLimits<TextToSpeechId>::Max())
18   Записывает в RuntimeIdCounter значение TNumericLimits<TextToSpeechId>::Min()
20 Если (RuntimeIdCounter == InvalidTextToSpeechId)
22   Операция — ++RuntimeIdCounter
24 Записывает в Id значение RuntimeIdCounter++
```

<a id="sym-330450"></a>

## FTextToSpeechBase::~FTextToSpeechBase

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/GenericPlatform/TextToSpeechBase.cpp, строка 27 · function

```
FTextToSpeechBase::~FTextToSpeechBase()
```

AST · строки 27–35

```
29 Если (TextToSpeechFinishSpeakingDelegate.IsBound())
31   Вызывает TextToSpeechFinishSpeakingDelegate.Unbind()
33 Вызывает Deactivate()
34 Записывает в Id значение InvalidTextToSpeechId
```

<a id="sym-330451"></a>

## FTextToSpeechBase::OnTextToSpeechFinishSpeaking_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/GenericPlatform/TextToSpeechBase.cpp, строка 37 · function

```
void FTextToSpeechBase::OnTextToSpeechFinishSpeaking_GameThread()
```

AST · строки 37–41

```
39 Вызывает check(IsInGameThread())
40 Вызывает TextToSpeechFinishSpeakingDelegate.ExecuteIfBound()
```

<a id="sym-330452"></a>

## FTextToSpeechBase::Activate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/GenericPlatform/TextToSpeechBase.cpp, строка 43 · function

```
void FTextToSpeechBase::Activate()
```

AST · строки 43–52

```
45 Если (!IsActive())
48   Вызывает ActiveTextToSpeechMap.FindOrAdd(Id, AsShared())
49   Вызывает OnActivated()
50   Записывает в bActive значение true
```

<a id="sym-330453"></a>

## FTextToSpeechBase::Deactivate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/GenericPlatform/TextToSpeechBase.cpp, строка 54 · function

```
void FTextToSpeechBase::Deactivate()
```

AST · строки 54–64

```
56 Если (IsActive())
58   Вызывает OnDeactivated()
59   Записывает в bActive значение false
62   Вызывает ActiveTextToSpeechMap.Remove(Id)
```

<a id="sym-330454"></a>

## FLinuxTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Linux/LinuxTextToSpeechFactory.cpp, строка 7 · function

```
TSharedRef<FTextToSpeechBase> FLinuxTextToSpeechFactory::Create()
```

AST · строки 7–10

```
9 Возвращает MakeShared<FFliteTextToSpeech>()
```

<a id="sym-330455"></a>

## FLinuxTextToSpeechFactory::FLinuxTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Linux/LinuxTextToSpeechFactory.h, строка 12 · prototype

```
FLinuxTextToSpeechFactory::FLinuxTextToSpeechFactory()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330456"></a>

## FLinuxTextToSpeechFactory::~FLinuxTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Linux/LinuxTextToSpeechFactory.h, строка 13 · prototype

```
FLinuxTextToSpeechFactory::~FLinuxTextToSpeechFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330457"></a>

## FLinuxTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Linux/LinuxTextToSpeechFactory.h, строка 15 · prototype

```
TSharedRef<FTextToSpeechBase> FLinuxTextToSpeechFactory::Create()
```

[Разбор связанной реализации](symbols-0331.md#sym-330454)

<a id="sym-330458"></a>

## UTextToSpeechEngineSubsystem::UTextToSpeechEngineSubsystem

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 9 · function

```
UTextToSpeechEngineSubsystem::UTextToSpeechEngineSubsystem()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-330459"></a>

## UTextToSpeechEngineSubsystem::~UTextToSpeechEngineSubsystem

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 14 · function

```
UTextToSpeechEngineSubsystem::~UTextToSpeechEngineSubsystem()
```

Передаёт управление RemoveAllChannels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает RemoveAllChannels()
```

<a id="sym-330460"></a>

## UTextToSpeechEngineSubsystem::Initialize

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 19 · function

```
void UTextToSpeechEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Super::Initialize с аргументами Collection. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
21 Вызывает Super::Initialize(Collection)
```

<a id="sym-330461"></a>

## UTextToSpeechEngineSubsystem::Deinitialize

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 25 · function

```
void UTextToSpeechEngineSubsystem::Deinitialize()
```

AST · строки 25–29

```
27 Вызывает RemoveAllChannels()
28 Вызывает Super::Deinitialize()
```

<a id="sym-330462"></a>

## UTextToSpeechEngineSubsystem::SpeakOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 31 · function

```
void UTextToSpeechEngineSubsystem::SpeakOnChannel(FName InChannelId,const FString & InStringToSpeak)
```

AST · строки 31–38

```
33 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
34 Если (TTS)
36   Вызывает (*TTS)->Speak(InStringToSpeak)
```

<a id="sym-330463"></a>

## UTextToSpeechEngineSubsystem::StopSpeakingOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 40 · function

```
void UTextToSpeechEngineSubsystem::StopSpeakingOnChannel(FName InChannelId)
```

AST · строки 40–48

```
42 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
43 Если (TTS)
45   Возвращает (*TTS)->StopSpeaking()
```

<a id="sym-330464"></a>

## UTextToSpeechEngineSubsystem::StopSpeakingOnAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 50 · function

```
void UTextToSpeechEngineSubsystem::StopSpeakingOnAllChannels()
```

AST · строки 50–56

```
52 Перебор — for (TPair<FName, TSharedRef<FTextToSpeechBase>> Channel : ChannelIdToTextToSpeechMap)
54   Вызывает Channel.Value->StopSpeaking()
```

<a id="sym-330465"></a>

## UTextToSpeechEngineSubsystem::IsSpeakingOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 58 · function

```
bool UTextToSpeechEngineSubsystem::IsSpeakingOnChannel(FName InChannelId) const
```

AST · строки 58–66

```
60 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
61 Если (TTS)
63   Возвращает (*TTS)->IsSpeaking()
65 Возвращает false
```

<a id="sym-330466"></a>

## UTextToSpeechEngineSubsystem::GetVolumeOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 68 · function

```
float UTextToSpeechEngineSubsystem::GetVolumeOnChannel(FName InChannelId)
```

AST · строки 68–76

```
70 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
71 Если (TTS)
73   Возвращает (*TTS)->GetVolume()
75 Возвращает 0.0f
```

<a id="sym-330467"></a>

## UTextToSpeechEngineSubsystem::SetVolumeOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 78 · function

```
void UTextToSpeechEngineSubsystem::SetVolumeOnChannel(FName InChannelId,float InVolume)
```

AST · строки 78–85

```
80 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
81 Если (TTS)
83   Вызывает (*TTS)->SetVolume(InVolume)
```

<a id="sym-330468"></a>

## UTextToSpeechEngineSubsystem::GetRateOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 87 · function

```
float UTextToSpeechEngineSubsystem::GetRateOnChannel(FName InChannelId) const
```

AST · строки 87–95

```
89 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
90 Если (TTS)
92   Возвращает (*TTS)->GetRate()
94 Возвращает 0.0f
```

<a id="sym-330469"></a>

## UTextToSpeechEngineSubsystem::SetRateOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 97 · function

```
void UTextToSpeechEngineSubsystem::SetRateOnChannel(FName InChannelId,float InRate)
```

AST · строки 97–104

```
99 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
100 Если (TTS)
102   Вызывает (*TTS)->SetRate(InRate)
```

<a id="sym-330470"></a>

## UTextToSpeechEngineSubsystem::MuteChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 106 · function

```
void UTextToSpeechEngineSubsystem::MuteChannel(FName InChannelId)
```

AST · строки 106–113

```
108 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
109 Если (TTS)
111   Вызывает (*TTS)->Mute()
```

<a id="sym-330471"></a>

## UTextToSpeechEngineSubsystem::UnmuteChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 115 · function

```
void UTextToSpeechEngineSubsystem::UnmuteChannel(FName InChannelId)
```

AST · строки 115–122

```
117 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
118 Если (TTS)
120   Вызывает (*TTS)->Unmute()
```

<a id="sym-330472"></a>

## UTextToSpeechEngineSubsystem::IsChannelMuted

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 124 · function

```
bool UTextToSpeechEngineSubsystem::IsChannelMuted(FName InChannelId) const
```

AST · строки 124–132

```
126 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
127 Если (TTS)
129   Возвращает (*TTS)->IsMuted()
131 Возвращает false
```

<a id="sym-330473"></a>

## UTextToSpeechEngineSubsystem::ActivateChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 134 · function

```
void UTextToSpeechEngineSubsystem::ActivateChannel(FName InChannelId)
```

AST · строки 134–141

```
136 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
137 Если (TTS)
139   Вызывает (*TTS)->Activate()
```

<a id="sym-330474"></a>

## UTextToSpeechEngineSubsystem::ActivateAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 143 · function

```
void UTextToSpeechEngineSubsystem::ActivateAllChannels()
```

AST · строки 143–149

```
145 Перебор — for (TPair < FName, TSharedRef<FTextToSpeechBase>>& Channel : ChannelIdToTextToSpeechMap)
147   Вызывает Channel.Value->Activate()
```

<a id="sym-330475"></a>

## UTextToSpeechEngineSubsystem::DeactivateChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 151 · function

```
void UTextToSpeechEngineSubsystem::DeactivateChannel(FName InChannelId)
```

AST · строки 151–158

```
153 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
154 Если (TTS)
156   Вызывает (*TTS)->Deactivate()
```

<a id="sym-330476"></a>

## UTextToSpeechEngineSubsystem::DeactivateAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 160 · function

```
void UTextToSpeechEngineSubsystem::DeactivateAllChannels()
```

AST · строки 160–166

```
162 Перебор — for (TPair < FName, TSharedRef<FTextToSpeechBase>>& Channel : ChannelIdToTextToSpeechMap)
164   Вызывает Channel.Value->Deactivate()
```

<a id="sym-330477"></a>

## UTextToSpeechEngineSubsystem::IsChannelActive

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 168 · function

```
bool UTextToSpeechEngineSubsystem::IsChannelActive(FName InChannelId) const
```

AST · строки 168–176

```
170 Объявляет — const TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
171 Если (TTS)
173   Возвращает (*TTS)->IsActive()
175 Возвращает false
```

<a id="sym-330478"></a>

## UTextToSpeechEngineSubsystem::AddDefaultChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 178 · function

```
void UTextToSpeechEngineSubsystem::AddDefaultChannel(FName InNewChannelId)
```

AST · строки 178–190

```
180 Если (!DoesChannelExist(InNewChannelId))
182   Объявляет — ITextToSpeechModule& Module = ITextToSpeechModule::Get();
184   Вызывает ChannelIdToTextToSpeechMap.Add(InNewChannelId, Module.GetPlatformFactory()->Create())
186 Иначе
188   Вызывает UE_LOGF(LogTextToSpeech, Warning, "The requested channel Id: %ls already exists.", *InNewChannelId.ToString())
```

<a id="sym-330479"></a>

## UTextToSpeechEngineSubsystem::AddCustomChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 192 · function

```
void UTextToSpeechEngineSubsystem::AddCustomChannel(FName InNewChannelId)
```

AST · строки 192–210

```
194 Если (!DoesChannelExist(InNewChannelId))
196   Объявляет — ITextToSpeechModule& Module = ITextToSpeechModule::Get();
197   Если (TSharedPtr<ITextToSpeechFactory> CustomFactory = Module.GetCustomFactory())
199     Вызывает ChannelIdToTextToSpeechMap.Add(InNewChannelId, CustomFactory->Create())
201   Иначе
203     Вызывает UE_LOGF(LogTextToSpeech, Warning, "Requested using custom text to speech, but no custom text to speech factory was set.")
206 Иначе
208   Вызывает UE_LOGF(LogTextToSpeech, Warning, "The requested channel Id: %ls already exists.", *InNewChannelId.ToString())
```

<a id="sym-330480"></a>

## UTextToSpeechEngineSubsystem::RemoveChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 212 · function

```
void UTextToSpeechEngineSubsystem::RemoveChannel(FName InChannelId)
```

AST · строки 212–224

```
214 Объявляет — TSharedRef<FTextToSpeechBase>* TTS = ChannelIdToTextToSpeechMap.Find(InChannelId);
215 Если (TTS)
217   Вызывает (*TTS)->Deactivate()
218   Вызывает ChannelIdToTextToSpeechMap.Remove(InChannelId)
220 Иначе
222   Вызывает UE_LOGF(LogTextToSpeech, Warning, "Channel Id: %ls does not exist. Cannot be removed.", *InChannelId.ToString())
```

<a id="sym-330481"></a>

## UTextToSpeechEngineSubsystem::RemoveAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 226 · function

```
void UTextToSpeechEngineSubsystem::RemoveAllChannels()
```

AST · строки 226–230

```
228 Вызывает DeactivateAllChannels()
229 Вызывает ChannelIdToTextToSpeechMap.Empty()
```

<a id="sym-330482"></a>

## UTextToSpeechEngineSubsystem::DoesChannelExist

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 232 · function

```
bool UTextToSpeechEngineSubsystem::DoesChannelExist(FName InChannelId) const
```

Возвращает результат ChannelIdToTextToSpeechMap.Contains с аргументами InChannelId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает ChannelIdToTextToSpeechMap.Contains(InChannelId)
```

<a id="sym-330483"></a>

## UTextToSpeechEngineSubsystem::GetNumChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechEngineSubsystem.cpp, строка 237 · function

```
int32 UTextToSpeechEngineSubsystem::GetNumChannels() const
```

Возвращает результат ChannelIdToTextToSpeechMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ChannelIdToTextToSpeechMap.Num()
```

<a id="sym-330484"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextToSpeech,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-330485"></a>

## FTextToSpeechModule::FTextToSpeechModule

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 11 · prototype

```
FTextToSpeechModule::FTextToSpeechModule()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330486"></a>

## FTextToSpeechModule::~FTextToSpeechModule

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 12 · prototype

```
FTextToSpeechModule::~FTextToSpeechModule()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330487"></a>

## FTextToSpeechModule::GetPlatformFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 14 · function

```
TSharedPtr<ITextToSpeechFactory> FTextToSpeechModule::GetPlatformFactory() const
```

AST · строки 14–17

```
16 Возвращает PlatformFactory
```

<a id="sym-330488"></a>

## FTextToSpeechModule::GetCustomFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 18 · function

```
TSharedPtr<ITextToSpeechFactory> FTextToSpeechModule::GetCustomFactory() const
```

AST · строки 18–21

```
20 Возвращает CustomFactory
```

<a id="sym-330489"></a>

## FTextToSpeechModule::SetCustomFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 22 · function

```
void FTextToSpeechModule::SetCustomFactory(const TSharedRef<ITextToSpeechFactory> & InFactory)
```

Выполняет присваивание CustomFactory из InFactory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в CustomFactory значение InFactory
```

<a id="sym-330490"></a>

## FTextToSpeechModule::StartupModule

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 29 · function

```
void FTextToSpeechModule::StartupModule()
```

AST · строки 29–32

```
31 Записывает в PlatformFactory значение MakeShared<FPlatformTextToSpeechFactory>()
```

<a id="sym-330491"></a>

## FTextToSpeechModule::ShutdownModule

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 34 · function

```
void FTextToSpeechModule::ShutdownModule()
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-330492"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/TextToSpeechModule.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogTextToSpeech)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-330493"></a>

## FWindowsTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Windows/WindowsTextToSpeechFactory.cpp, строка 9 · function

```
TSharedRef<FTextToSpeechBase> FWindowsTextToSpeechFactory::Create()
```

AST · строки 9–12

```
11 Возвращает MakeShared<FFliteTextToSpeech>()
```

<a id="sym-330494"></a>

## FWindowsTextToSpeechFactory::FWindowsTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Windows/WindowsTextToSpeechFactory.h, строка 13 · prototype

```
FWindowsTextToSpeechFactory::FWindowsTextToSpeechFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330495"></a>

## FWindowsTextToSpeechFactory::~FWindowsTextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Windows/WindowsTextToSpeechFactory.h, строка 14 · prototype

```
FWindowsTextToSpeechFactory::~FWindowsTextToSpeechFactory()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330496"></a>

## FWindowsTextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Private/Windows/WindowsTextToSpeechFactory.h, строка 16 · prototype

```
TSharedRef<FTextToSpeechBase> FWindowsTextToSpeechFactory::Create()
```

[Разбор связанной реализации](symbols-0331.md#sym-330493)

<a id="sym-330497"></a>

## ITextToSpeechFactory::~ITextToSpeechFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/ITextToSpeechFactory.h, строка 17 · prototype

```
ITextToSpeechFactory::~ITextToSpeechFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-330498"></a>

## ITextToSpeechFactory::Create

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/ITextToSpeechFactory.h, строка 23 · prototype

```
TSharedRef<FTextToSpeechBase> ITextToSpeechFactory::Create()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330499"></a>

## FTextToSpeechBase::DECLARE_DELEGATE

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 17 · prototype

```
FTextToSpeechBase::DECLARE_DELEGATE(FOnTextToSpeechFinishSpeaking)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextToSpeechFinishSpeaking). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-330500"></a>

## FTextToSpeechBase::FTextToSpeechBase

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 20 · prototype

```
FTextToSpeechBase::FTextToSpeechBase()
```

[Разбор связанной реализации](symbols-0331.md#sym-330449)

<a id="sym-330501"></a>

## FTextToSpeechBase::~FTextToSpeechBase

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 21 · prototype

```
FTextToSpeechBase::~FTextToSpeechBase()
```

[Разбор связанной реализации](symbols-0331.md#sym-330450)

<a id="sym-330502"></a>

## FTextToSpeechBase::GetId

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 23 · function

```
TextToSpeechId FTextToSpeechBase::GetId() const
```

AST · строки 23–23

```
23 Возвращает Id
```

<a id="sym-330503"></a>

## FTextToSpeechBase::OnTextToSpeechFinishSpeaking_GameThread

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 29 · prototype

```
void FTextToSpeechBase::OnTextToSpeechFinishSpeaking_GameThread()
```

[Разбор связанной реализации](symbols-0331.md#sym-330451)

Комментарий исходника

```
This should only be called by text to speech implementations to signal that 
a requessted string has successfully finished speaking.
Note that this should not be invoked when the spoken string is interrupted or stopped.
```

<a id="sym-330504"></a>

## FTextToSpeechBase::SetTextToSpeechFinishedSpeakingDelegate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 31 · function

```
void FTextToSpeechBase::SetTextToSpeechFinishedSpeakingDelegate(const FOnTextToSpeechFinishSpeaking & Delegate)
```

Выполняет присваивание TextToSpeechFinishSpeakingDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в TextToSpeechFinishSpeakingDelegate значение Delegate
```

<a id="sym-330505"></a>

## FTextToSpeechBase::Activate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 37 · prototype

```
void FTextToSpeechBase::Activate()
```

[Разбор связанной реализации](symbols-0331.md#sym-330452)

Комментарий исходника

```
Activates the TTS system and does the necessary set up.
Calls OnActivated() at the end of set up.
Override OnActivated() in child classes to provide additional set up.
```

<a id="sym-330506"></a>

## FTextToSpeechBase::Deactivate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 44 · prototype

```
void FTextToSpeechBase::Deactivate()
```

[Разбор связанной реализации](symbols-0331.md#sym-330453)

Комментарий исходника

```
Deactivates the TTS and performs tear down.
OnDeactivated() called at the start of tear down.
Override OnDeactivated() in child classes to provide additional tear down.
```

<a id="sym-330507"></a>

## FTextToSpeechBase::IsMuted

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 47 · function

```
bool FTextToSpeechBase::IsMuted() const
```

AST · строки 47–47

```
47 Возвращает bMuted
```

<a id="sym-330508"></a>

## FTextToSpeechBase::IsActive

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 50 · function

```
bool FTextToSpeechBase::IsActive() const
```

AST · строки 50–50

```
50 Возвращает bActive
```

<a id="sym-330509"></a>

## FTextToSpeechBase::Speak

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 58 · prototype

```
void FTextToSpeechBase::Speak(const FString & InStringToSpeak)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330510"></a>

## FTextToSpeechBase::IsSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 60 · prototype

```
bool FTextToSpeechBase::IsSpeaking() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330511"></a>

## FTextToSpeechBase::StopSpeaking

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 62 · prototype

```
void FTextToSpeechBase::StopSpeaking()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330512"></a>

## FTextToSpeechBase::GetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 64 · function

```
float FTextToSpeechBase::GetVolume() const
```

AST · строки 64–64

```
64 Возвращает 0.0f
```

<a id="sym-330513"></a>

## FTextToSpeechBase::SetVolume

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 66 · function

```
void FTextToSpeechBase::SetVolume(float InVolume)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-330514"></a>

## FTextToSpeechBase::GetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 69 · function

```
float FTextToSpeechBase::GetRate() const
```

AST · строки 69–69

```
69 Возвращает 0.0f
```

<a id="sym-330515"></a>

## FTextToSpeechBase::SetRate

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 71 · function

```
void FTextToSpeechBase::SetRate(float InRate)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-330516"></a>

## FTextToSpeechBase::Mute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 74 · function

```
void FTextToSpeechBase::Mute()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-330517"></a>

## FTextToSpeechBase::Unmute

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 76 · function

```
void FTextToSpeechBase::Unmute()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-330518"></a>

## FTextToSpeechBase::SetMuted

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 80 · function

```
void FTextToSpeechBase::SetMuted(bool bInMuted)
```

Выполняет присваивание bMuted из bInMuted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в bMuted значение bInMuted
```

<a id="sym-330519"></a>

## FTextToSpeechBase::OnActivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 85 · function

```
void FTextToSpeechBase::OnActivated()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-330520"></a>

## FTextToSpeechBase::OnDeactivated

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/GenericPlatform/TextToSpeechBase.h, строка 90 · function

```
void FTextToSpeechBase::OnDeactivated()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-330521"></a>

## UTextToSpeechEngineSubsystem::UTextToSpeechEngineSubsystem

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 23 · prototype

```
UTextToSpeechEngineSubsystem::UTextToSpeechEngineSubsystem()
```

[Разбор связанной реализации](symbols-0331.md#sym-330458)

<a id="sym-330522"></a>

## UTextToSpeechEngineSubsystem::~UTextToSpeechEngineSubsystem

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 24 · prototype

```
UTextToSpeechEngineSubsystem::~UTextToSpeechEngineSubsystem()
```

[Разбор связанной реализации](symbols-0331.md#sym-330459)

<a id="sym-330523"></a>

## UTextToSpeechEngineSubsystem::SpeakOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 38 · prototype

```
void UTextToSpeechEngineSubsystem::SpeakOnChannel(FName InChannelId,const FString & InStringToSpeak)
```

[Разбор связанной реализации](symbols-0331.md#sym-330462)

Комментарий исходника

```
Immediately vocalizes the requested string asynchronously on the requested text to speech channel, interrupting any string that is already being vocalized on the channel.
If the provided channel Id does not exist, nothing will be vocalized.
Before executing this function, a text to speech channel must be added and activated.
To create a platform default text to speech channel, use AddDefaultChannel.
To create a custom text to speech channel with a user-implemented C++ text to speech class, use AddCustomChannel.
This function is not intended for long strings that span multiple sentences or paragraphs.
@param InChannelId The Id of the channel to speak on.
@param InStringToSpeak The string to speak on the requested channel.
@see AddDefaultChannel, AddCustomChannel, ActivateChannel, ActivateAllChannels
```

<a id="sym-330524"></a>

## UTextToSpeechEngineSubsystem::StopSpeakingOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 46 · prototype

```
void UTextToSpeechEngineSubsystem::StopSpeakingOnChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330463)

Комментарий исходника

```
Immediately stops any currently vocalized string on the channel.
If the provided channel Id does not exist, nothing will happen.
@param InChannelId The Id of the channel speech should be stopped on.
```

<a id="sym-330525"></a>

## UTextToSpeechEngineSubsystem::StopSpeakingOnAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 50 · prototype

```
void UTextToSpeechEngineSubsystem::StopSpeakingOnAllChannels()
```

[Разбор связанной реализации](symbols-0331.md#sym-330464)

Комментарий исходника

```
Immediately stops strings from being vocalized on all text to speech channels.
```

<a id="sym-330526"></a>

## UTextToSpeechEngineSubsystem::IsSpeakingOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 57 · prototype

```
bool UTextToSpeechEngineSubsystem::IsSpeakingOnChannel(FName InChannelId) const
```

[Разбор связанной реализации](symbols-0331.md#sym-330465)

Комментарий исходника

```
Return true when the targeted text to speech channel is vocalising, otherwise false.
@param InChannelId The id of the channel to check if a string is being vocalized.
```

<a id="sym-330527"></a>

## UTextToSpeechEngineSubsystem::GetVolumeOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 65 · prototype

```
float UTextToSpeechEngineSubsystem::GetVolumeOnChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330466)

Комментарий исходника

```
Returns the current volume strings are vocalized on a text to speech channel.  Value is between 0.0f and 1.0f.
If the provided channel Id doesn't exist, 0.0f will be returned. 
@param InChannelId The Id for the channel to retrieve the volume from.
```

<a id="sym-330528"></a>

## UTextToSpeechEngineSubsystem::SetVolumeOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 74 · prototype

```
void UTextToSpeechEngineSubsystem::SetVolumeOnChannel(FName InChannelId,float InVolume)
```

[Разбор связанной реализации](symbols-0331.md#sym-330467)

Комментарий исходника

```
Sets the volume for strings vocalized on a text to speech channel. 
If the provided channel Id does not exist, nothing will happen.
@param InChannelId The Id for the channel to set for.
@param InVolume The volume to be set on the channel. The value will be clamped between 0.0f and 1.0f.
```

<a id="sym-330529"></a>

## UTextToSpeechEngineSubsystem::GetRateOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 82 · prototype

```
float UTextToSpeechEngineSubsystem::GetRateOnChannel(FName InChannelId) const
```

[Разбор связанной реализации](symbols-0331.md#sym-330468)

Комментарий исходника

```
Returns the current speech rate strings are vocalized on a text to speech channel. Value is between 0.0 and 1.0.
If the provided channel Id does not exist, 0.0f will be returned. 
@param InChannelId The Id for the channel to get the speech rate from.
```

<a id="sym-330530"></a>

## UTextToSpeechEngineSubsystem::SetRateOnChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 91 · prototype

```
void UTextToSpeechEngineSubsystem::SetRateOnChannel(FName InChannelId,float InRate)
```

[Разбор связанной реализации](symbols-0331.md#sym-330469)

Комментарий исходника

```
Sets the current speech rate strings should be vocalized on a text to speech channel.
If the provided channel does not exist, nothing will happen. 
@param InChannelId The Id for the channel to set the speech rate on.
@param InRate The speech rate to set for the channel. Value will be clamped between 0.0f and 1.0f.
```

<a id="sym-330531"></a>

## UTextToSpeechEngineSubsystem::MuteChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 99 · prototype

```
void UTextToSpeechEngineSubsystem::MuteChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330470)

Комментарий исходника

```
Mutes a text to speech channel so no vocalized strings are audible on that channel.
If the requested channel is already muted, nothing will happen.
@param InChannelId The Id for the channel to mute.
```

<a id="sym-330532"></a>

## UTextToSpeechEngineSubsystem::UnmuteChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 107 · prototype

```
void UTextToSpeechEngineSubsystem::UnmuteChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330471)

Комментарий исходника

```
Unmutes a text to speech channel so vocalized strings are audible on the channel.
If the requested channel is already unmuted, nothing will happen.
@param InChannelId The Id for the channel to unmute.
```

<a id="sym-330533"></a>

## UTextToSpeechEngineSubsystem::IsChannelMuted

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 114 · prototype

```
bool UTextToSpeechEngineSubsystem::IsChannelMuted(FName InChannelId) const
```

[Разбор связанной реализации](symbols-0331.md#sym-330472)

Комментарий исходника

```
Returns true if the text to speech channel is muted, otherwise false.
@param InChannelId The Id for the channel to check if it is muted.
```

<a id="sym-330534"></a>

## UTextToSpeechEngineSubsystem::ActivateChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 122 · prototype

```
void UTextToSpeechEngineSubsystem::ActivateChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330473)

Комментарий исходника

```
Activates a text to speech channel to accept requests to perform text to speech functionality.
If the provided channel Id does not exist, nothing will happen. 
@param InChannelId The Id of the channel to activate.
```

<a id="sym-330535"></a>

## UTextToSpeechEngineSubsystem::ActivateAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 126 · prototype

```
void UTextToSpeechEngineSubsystem::ActivateAllChannels()
```

[Разбор связанной реализации](symbols-0331.md#sym-330474)

Комментарий исходника

```
Activates all text to speech channels to accept requests for text to speech functionality.
```

<a id="sym-330536"></a>

## UTextToSpeechEngineSubsystem::DeactivateChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 134 · prototype

```
void UTextToSpeechEngineSubsystem::DeactivateChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330475)

Комментарий исходника

```
Deactivates a text to speech channel and stops any vocalized strings on that channel. Future Requests for text to speech functionality will do nothing.
If the provided channel Id does not exist, nothing will happen. 
@param InChannelId The Id for the channel to deactivate.
```

<a id="sym-330537"></a>

## UTextToSpeechEngineSubsystem::DeactivateAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 138 · prototype

```
void UTextToSpeechEngineSubsystem::DeactivateAllChannels()
```

[Разбор связанной реализации](symbols-0331.md#sym-330476)

Комментарий исходника

```
Deactivates all text to speech channels making all requests for text to speech functionality do nothing.
```

<a id="sym-330538"></a>

## UTextToSpeechEngineSubsystem::IsChannelActive

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 145 · prototype

```
bool UTextToSpeechEngineSubsystem::IsChannelActive(FName InChannelId) const
```

[Разбор связанной реализации](symbols-0331.md#sym-330477)

Комментарий исходника

```
Returns true if the text to speech channel is active, otherwise false.
@param InChannelId The Id for the channel to check if it is active.
```

<a id="sym-330539"></a>

## UTextToSpeechEngineSubsystem::AddDefaultChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 156 · prototype

```
void UTextToSpeechEngineSubsystem::AddDefaultChannel(FName InNewChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330478)

Комментарий исходника

```
Creates a new  channel for text to speech requests to be made to a platform C++ text to speech class. 
This will not create the channel if the provided channel id is not unique.
Newly added channels must be activated to use text to speech functionalities.
For out-of-the-box text to speech support, this is most likely the channel creation method you want.
@param InChannelId The Id of the channel you want to add
@see ActivateChannel, ActivateAllChannels
```

<a id="sym-330540"></a>

## UTextToSpeechEngineSubsystem::AddCustomChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 166 · prototype

```
void UTextToSpeechEngineSubsystem::AddCustomChannel(FName InNewChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330479)

Комментарий исходника

```
Creates a new text to speech channel where text to speech requests are fulfilled by a user implemented C++ text to speech class. 
If you have not specified a custom text to speech class to be used, use AddDefaultChannel instead.
This will not add a channel if the channel Id is not unique or if the user has not specified a custom text to speech class to be used in ITextToSpeechModule.
Newly added channels must be activated to use text to speech functionalities.
@see ITextToSpeechModule, AddDefaultChannel, ActivateChannel, ActivateAllChannels
```

<a id="sym-330541"></a>

## UTextToSpeechEngineSubsystem::RemoveChannel

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 174 · prototype

```
void UTextToSpeechEngineSubsystem::RemoveChannel(FName InChannelId)
```

[Разбор связанной реализации](symbols-0331.md#sym-330480)

Комментарий исходника

```
Removes a text to speech channel, preventing all further requests for text to speech functionality from the channel. 
If the provided channel Id does not exist, nothing will happen.
@param InChannelId The Id for the channel you want removed.
```

<a id="sym-330542"></a>

## UTextToSpeechEngineSubsystem::RemoveAllChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 178 · prototype

```
void UTextToSpeechEngineSubsystem::RemoveAllChannels()
```

[Разбор связанной реализации](symbols-0331.md#sym-330481)

Комментарий исходника

```
Removes all text to speech channels, preventin future requests for text to speech functionality on all channels.
```

<a id="sym-330543"></a>

## UTextToSpeechEngineSubsystem::DoesChannelExist

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 185 · prototype

```
bool UTextToSpeechEngineSubsystem::DoesChannelExist(FName InChannelId) const
```

[Разбор связанной реализации](symbols-0331.md#sym-330482)

Комментарий исходника

```
Returns true if a text to speech channel associated with a channel Id exists. Otherwise, the function returns false.
@param InChannelId The channel Id to test if it is associated with a channel.
```

<a id="sym-330544"></a>

## UTextToSpeechEngineSubsystem::GetNumChannels

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 189 · prototype

```
int32 UTextToSpeechEngineSubsystem::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0331.md#sym-330483)

Комментарий исходника

```
Returns the number of text to speech channels that have been added.
```

<a id="sym-330545"></a>

## UTextToSpeechEngineSubsystem::Initialize

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 192 · prototype

```
void UTextToSpeechEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0331.md#sym-330460)

Комментарий исходника

```
UEngineSubsystem
```

<a id="sym-330546"></a>

## UTextToSpeechEngineSubsystem::Deinitialize

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechEngineSubsystem.h, строка 193 · prototype

```
void UTextToSpeechEngineSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0331.md#sym-330461)

<a id="sym-330547"></a>

## ITextToSpeechModule::Get

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechModule.h, строка 28 · function

```
ITextToSpeechModule & ITextToSpeechModule::Get()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static const FName ModuleName = "TextToSpeech";
31 Возвращает FModuleManager::Get().LoadModuleChecked<ITextToSpeechModule>(ModuleName)
```

<a id="sym-330548"></a>

## ITextToSpeechModule::GetPlatformFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechModule.h, строка 37 · prototype

```
TSharedPtr<ITextToSpeechFactory> ITextToSpeechModule::GetPlatformFactory() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330549"></a>

## ITextToSpeechModule::GetCustomFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechModule.h, строка 43 · prototype

```
TSharedPtr<ITextToSpeechFactory> ITextToSpeechModule::GetCustomFactory() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330550"></a>

## ITextToSpeechModule::SetCustomFactory

Plugins/Experimental/TextToSpeech/Source/TextToSpeech/Public/TextToSpeechModule.h, строка 50 · prototype

```
void ITextToSpeechModule::SetCustomFactory(const TSharedRef<ITextToSpeechFactory> & InFactory)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-330551"></a>

## cst_safe_alloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 51 · prototype

```
void * cst_safe_alloc(int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331894)

Комментарий исходника

```
Global allocation (the only kind on Unix)
```

<a id="sym-330552"></a>

## cst_safe_calloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 52 · prototype

```
void * cst_safe_calloc(int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331895)

<a id="sym-330553"></a>

## cst_safe_realloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 53 · prototype

```
void * cst_safe_realloc(void * p,int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331896)

<a id="sym-330554"></a>

## new_alloc_context

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 60 · prototype

```
cst_alloc_context new_alloc_context(int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331900)

<a id="sym-330555"></a>

## delete_alloc_context

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 61 · prototype

```
void delete_alloc_context(cst_alloc_context ctx)
```

[Разбор связанной реализации](symbols-0332.md#sym-331901)

<a id="sym-330556"></a>

## cst_local_alloc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 63 · prototype

```
void * cst_local_alloc(cst_alloc_context ctx,int size)
```

[Разбор связанной реализации](symbols-0332.md#sym-331902)

<a id="sym-330557"></a>

## cst_local_free

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 64 · prototype

```
void cst_local_free(cst_alloc_context ctx,void * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331903)

<a id="sym-330558"></a>

## cst_free

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_alloc.h, строка 80 · prototype

```
void cst_free(void * p)
```

[Разбор связанной реализации](symbols-0332.md#sym-331897)

<a id="sym-330559"></a>

## cst_args

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_args.h, строка 45 · prototype

```
cst_val * cst_args(char ** argv,int argc,const char * description,cst_features * args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-0333.md#sym-332241)

<a id="sym-330560"></a>

## audio_bps

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 62 · prototype

```
int audio_bps(cst_audiofmt fmt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331308)

Комментарий исходника

```
Returns the number of bytes per sample for a given audio format
```

<a id="sym-330561"></a>

## audio_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 74 · prototype

```
cst_audiodev * audio_open(int sps,int channels,cst_audiofmt fmt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331309)

Комментарий исходника

```
Generic audio functions
```

<a id="sym-330562"></a>

## audio_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 75 · prototype

```
int audio_close(cst_audiodev * ad)
```

[Разбор связанной реализации](symbols-0332.md#sym-331310)

<a id="sym-330563"></a>

## audio_write

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 76 · prototype

```
int audio_write(cst_audiodev * ad,void * buff,int num_bytes)
```

[Разбор связанной реализации](symbols-0332.md#sym-331311)

<a id="sym-330564"></a>

## audio_flush

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 77 · prototype

```
int audio_flush(cst_audiodev * ad)
```

[Разбор связанной реализации](symbols-0332.md#sym-331313)

<a id="sym-330565"></a>

## audio_drain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 78 · prototype

```
int audio_drain(cst_audiodev * ad)
```

[Разбор связанной реализации](symbols-0332.md#sym-331312)

<a id="sym-330566"></a>

## play_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 81 · prototype

```
int play_wave(cst_wave * w)
```

[Разбор связанной реализации](symbols-0332.md#sym-331314)

Комментарий исходника

```
Generic high level audio functions
```

<a id="sym-330567"></a>

## play_wave_sync

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 82 · prototype

```
int play_wave_sync(cst_wave * w,cst_relation * rel,int (* call_back)(cst_item *))
```

[Разбор связанной реализации](symbols-0332.md#sym-331315)

<a id="sym-330568"></a>

## play_wave_client

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 84 · prototype

```
int play_wave_client(cst_wave * w,const char * servername,int port,const char * encoding)
```

[Разбор связанной реализации](symbols-0332.md#sym-331307)

<a id="sym-330569"></a>

## auserver

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 86 · prototype

```
int auserver(int port)
```

[Разбор связанной реализации](symbols-0332.md#sym-331318)

<a id="sym-330570"></a>

## play_wave_device

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 89 · prototype

```
int play_wave_device(cst_wave * w,cst_audiodev * ad)
```

Комментарий исходника

```
Play wave to specified device
```

<a id="sym-330571"></a>

## audio_open_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 92 · prototype

```
cst_audiodev * audio_open_file(int sps,int channels,cst_audiofmt fmt,const char * filename)
```

Комментарий исходника

```
Output to a file as if its an audio device
```

<a id="sym-330572"></a>

## audio_close_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 94 · prototype

```
int audio_close_file(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-330573"></a>

## audio_write_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 95 · prototype

```
int audio_write_file(cst_audiodev * ad,void * buff,int num_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-330574"></a>

## audio_drain_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 96 · prototype

```
int audio_drain_file(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-330575"></a>

## audio_flush_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 97 · prototype

```
int audio_flush_file(cst_audiodev * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-330576"></a>

## new_audio_streaming_info

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 113 · prototype

```
cst_audio_streaming_info * new_audio_streaming_info()
```

Реализация для этой записи пока не установлена.

<a id="sym-330577"></a>

## delete_audio_streaming_info

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 114 · prototype

```
void delete_audio_streaming_info(cst_audio_streaming_info * asi)
```

[Разбор связанной реализации](symbols-0332.md#sym-331282)

<a id="sym-330578"></a>

## audio_stream_chunk

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_audio.h, строка 120 · prototype

```
int audio_stream_chunk(const cst_wave * w,int start,int size,int last,cst_audio_streaming_info * asi)
```

[Разбор связанной реализации](symbols-0332.md#sym-331283)

Комментарий исходника

```
An example audio streaming callback function src/audio/au_streaming.c
```

<a id="sym-330579"></a>

## delete_cart

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cart.h, строка 71 · prototype

```
void delete_cart(cst_cart * c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0332.md#sym-331328)

<a id="sym-330580"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cart.h, строка 73 · prototype

```
CST_VAL_USER_TYPE_DCLS(cart,cst_cart) const
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330581"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 156 · prototype

```
CST_VAL_USER_TYPE_DCLS(cg_db,cst_cg_db)
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330582"></a>

## cg_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 159 · prototype

```
cst_utterance * cg_synth(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331329)

<a id="sym-330583"></a>

## mlsa_resynthesis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 160 · prototype

```
cst_wave * mlsa_resynthesis(const cst_track * t,const cst_track * str,cst_cg_db * cg_db,cst_audio_streaming_info * asc,int mlsa_speech_param)
```

[Разбор связанной реализации](symbols-0332.md#sym-331441)

<a id="sym-330584"></a>

## mlpg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 165 · prototype

```
cst_track * mlpg(const cst_track * param_track,cst_cg_db * cg_db)
```

Реализация для этой записи пока не установлена.

<a id="sym-330585"></a>

## cst_cg_load_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 167 · prototype

```
cst_voice * cst_cg_load_voice(const char * voxdir,const cst_lang lang_table[])
```

Реализация для этой записи пока не установлена.

<a id="sym-330586"></a>

## cst_cg_dump_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_cg.h, строка 169 · prototype

```
int cst_cg_dump_voice(const cst_voice * v,const cst_string * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331356)

<a id="sym-330587"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 82 · prototype

```
CST_VAL_USER_TYPE_DCLS(clunit_db,cst_clunit_db)
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330588"></a>

## clunits_dump_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 86 · prototype

```
cst_utterance * clunits_dump_units(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332096)

<a id="sym-330589"></a>

## clunits_ldom_phone_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 88 · prototype

```
char * clunits_ldom_phone_word(cst_item * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332107)

<a id="sym-330590"></a>

## clunit_get_unit_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 89 · prototype

```
int clunit_get_unit_index(cst_clunit_db * cludb,const char * unit_type,int instance)
```

[Разбор связанной реализации](symbols-0333.md#sym-332108)

<a id="sym-330591"></a>

## clunit_get_unit_index_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 92 · prototype

```
int clunit_get_unit_index_name(cst_clunit_db * cludb,const char * name)
```

[Разбор связанной реализации](symbols-0333.md#sym-332109)

<a id="sym-330592"></a>

## clunit_get_unit_type_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_clunits.h, строка 95 · prototype

```
int clunit_get_unit_type_index(cst_clunit_db * cludb,const char * name)
```

[Разбор связанной реализации](symbols-0333.md#sym-332104)

Комментарий исходника

```
Used to test if the unit name is in the database, -1 if not
```

<a id="sym-330593"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_diphone.h, строка 67 · prototype

```
CST_VAL_USER_TYPE_DCLS(diphone_db,cst_diphone_db)
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330594"></a>

## get_diphone_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_diphone.h, строка 70 · prototype

```
cst_utterance * get_diphone_units(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332113)

<a id="sym-330595"></a>

## swap_bytes_short

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_endian.h, строка 67 · prototype

```
void swap_bytes_short(short * b,int n)
```

[Разбор связанной реализации](symbols-0332.md#sym-331909)

<a id="sym-330596"></a>

## swapdouble

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_endian.h, строка 69 · prototype

```
void swapdouble(double * d)
```

[Разбор связанной реализации](symbols-0332.md#sym-331910)

<a id="sym-330597"></a>

## swapfloat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_endian.h, строка 70 · prototype

```
void swapfloat(float * f)
```

[Разбор связанной реализации](symbols-0332.md#sym-331911)

<a id="sym-330598"></a>

## setjmp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_error.h, строка 57 · prototype

```
int setjmp(register jmp_buf env)
```

Реализация для этой записи пока не установлена.

<a id="sym-330599"></a>

## longjmp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_error.h, строка 58 · prototype

```
void longjmp(register jmp_buf env,register int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-330600"></a>

## cst_errmsg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_error.h, строка 73 · prototype

```
int cst_errmsg(const char * fmt,...)
```

Комментарий исходника

```
WinCE sometimes doesn't have stdio, so this is a wrapper for
fprintf(stderr, ...)
```

<a id="sym-330601"></a>

## new_features

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 63 · prototype

```
cst_features * new_features(void)
```

[Разбор связанной реализации](symbols-0332.md#sym-331916)

Комментарий исходника

```
Constructor functions
```

<a id="sym-330602"></a>

## new_features_local

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 64 · prototype

```
cst_features * new_features_local(cst_alloc_context ctx)
```

[Разбор связанной реализации](symbols-0332.md#sym-331917)

<a id="sym-330603"></a>

## delete_features

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 65 · prototype

```
void delete_features(cst_features * f)
```

[Разбор связанной реализации](symbols-0332.md#sym-331918)

<a id="sym-330604"></a>

## feat_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 68 · prototype

```
int feat_int(const cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331922)

Комментарий исходника

```
Accessor functions
```

<a id="sym-330605"></a>

## feat_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 69 · prototype

```
float feat_float(const cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331923)

<a id="sym-330606"></a>

## feat_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 70 · prototype

```
const char * feat_string(const cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331924)

<a id="sym-330607"></a>

## feat_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 71 · prototype

```
const cst_val * feat_val(const cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331925)

<a id="sym-330608"></a>

## get_param_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 73 · prototype

```
int get_param_int(const cst_features * f,const char * name,int def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331926)

<a id="sym-330609"></a>

## get_param_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 74 · prototype

```
float get_param_float(const cst_features * f,const char * name,float def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331927)

<a id="sym-330610"></a>

## get_param_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 75 · prototype

```
const char * get_param_string(const cst_features * f,const char * name,const char * def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331928)

<a id="sym-330611"></a>

## get_param_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 76 · prototype

```
const cst_val * get_param_val(const cst_features * f,const char * name,cst_val * def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331929)

<a id="sym-330612"></a>

## feat_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 79 · prototype

```
void feat_set_int(cst_features * f,const char * name,int v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331930)

Комментарий исходника

```
Setting functions
```

<a id="sym-330613"></a>

## feat_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 80 · prototype

```
void feat_set_float(cst_features * f,const char * name,float v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331931)

<a id="sym-330614"></a>

## feat_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 81 · prototype

```
void feat_set_string(cst_features * f,const char * name,const char * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331932)

<a id="sym-330615"></a>

## feat_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 82 · prototype

```
void feat_set(cst_features * f,const char * name,const cst_val * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331933)

<a id="sym-330616"></a>

## feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 84 · prototype

```
int feat_remove(cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331921)

<a id="sym-330617"></a>

## feat_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 85 · prototype

```
int feat_present(const cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331919)

<a id="sym-330618"></a>

## feat_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 86 · prototype

```
int feat_length(const cst_features * f)
```

[Разбор связанной реализации](symbols-0332.md#sym-331920)

<a id="sym-330619"></a>

## feat_own_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 92 · prototype

```
const char * feat_own_string(cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331936)

Комментарий исходника

```
string that will be deleted when the cst_features is deleted
```

<a id="sym-330620"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 94 · prototype

```
CST_VAL_USER_TYPE_DCLS(features,cst_features)
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330621"></a>

## feat_link_into

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 98 · prototype

```
int feat_link_into(const cst_features * from,cst_features * to)
```

[Разбор связанной реализации](symbols-0332.md#sym-331935)

Комментарий исходника

```
Link FROM into TO so FROM's features will be searched after TO's features
```

<a id="sym-330622"></a>

## cst_feat_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_features.h, строка 100 · prototype

```
int cst_feat_print(cst_file fd,const cst_features * f)
```

[Разбор связанной реализации](symbols-0332.md#sym-331937)

Комментарий исходника

```
For debugging
```

<a id="sym-330623"></a>

## ph_vc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 45 · prototype

```
const cst_val * ph_vc(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330624"></a>

## ph_vlng

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 46 · prototype

```
const cst_val * ph_vlng(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330625"></a>

## ph_vheight

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 47 · prototype

```
const cst_val * ph_vheight(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330626"></a>

## ph_vrnd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 48 · prototype

```
const cst_val * ph_vrnd(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330627"></a>

## ph_vfront

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 49 · prototype

```
const cst_val * ph_vfront(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330628"></a>

## ph_ctype

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 50 · prototype

```
const cst_val * ph_ctype(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330629"></a>

## ph_cplace

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 51 · prototype

```
const cst_val * ph_cplace(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330630"></a>

## ph_cvox

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 52 · prototype

```
const cst_val * ph_cvox(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330631"></a>

## cg_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 54 · prototype

```
const cst_val * cg_duration(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330632"></a>

## cg_state_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 55 · prototype

```
const cst_val * cg_state_pos(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330633"></a>

## cg_state_place

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 56 · prototype

```
const cst_val * cg_state_place(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330634"></a>

## cg_state_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 57 · prototype

```
const cst_val * cg_state_index(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330635"></a>

## cg_state_rindex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 58 · prototype

```
const cst_val * cg_state_rindex(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330636"></a>

## cg_phone_place

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 59 · prototype

```
const cst_val * cg_phone_place(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330637"></a>

## cg_phone_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 60 · prototype

```
const cst_val * cg_phone_index(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330638"></a>

## cg_phone_rindex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 61 · prototype

```
const cst_val * cg_phone_rindex(const cst_item * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-330639"></a>

## basic_ff_register

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ffeatures.h, строка 63 · prototype

```
void basic_ff_register(cst_features * ffunctions)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 125](symbols-0331.md#sym-330960) · [строка 737](symbols-0331.md#sym-330995) · [строка 210](symbols-0332.md#sym-331094) · [строка 103](symbols-0333.md#sym-332215)

<a id="sym-330640"></a>

## cst_fopen

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 96 · prototype

```
cst_file cst_fopen(const char * path,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-330641"></a>

## cst_fwrite

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 97 · prototype

```
long cst_fwrite(cst_file fh,const void * buf,long size,long count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 122](symbols-0332.md#sym-331316) · [строка 52](symbols-0332.md#sym-331341) · [строка 60](symbols-0332.md#sym-331342) · [строка 73](symbols-0332.md#sym-331343)

<a id="sym-330642"></a>

## cst_fread

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 98 · prototype

```
long cst_fread(cst_file fh,void * buf,long size,long count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59](symbols-0332.md#sym-331360) · [строка 237](symbols-0332.md#sym-331366) · [строка 168](symbols-0332.md#sym-331657) · [строка 382](symbols-0332.md#sym-331663)

<a id="sym-330643"></a>

## cst_fprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 99 · prototype

```
int cst_fprintf(cst_file fh,const char * fmt,...)
```

[Разбор связанной реализации](symbols-0332.md#sym-331958)

<a id="sym-330644"></a>

## cst_sprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 100 · prototype

```
int cst_sprintf(char * s,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-0331.md#sym-330963) · [строка 271](symbols-0332.md#sym-331058) · [строка 284](symbols-0332.md#sym-331059) · [строка 481](symbols-0332.md#sym-331106)

<a id="sym-330645"></a>

## c99_vsnprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 110 · function

```
INLINE int c99_vsnprintf(char * str,size_t size,const char * format,va_list ap)
```

AST · строки 110–118

```
112 Объявляет — int count = -1;
113 Если (size != 0)
114   Записывает в count значение _vsnprintf_s(str, size, _TRUNCATE, format, ap)
115 Если (count == -1)
116   Записывает в count значение _vscprintf(format, ap)
117 Возвращает count
```

<a id="sym-330646"></a>

## c99_snprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 119 · function

```
INLINE int c99_snprintf(char * str,size_t size,const char * format,...)
```

AST · строки 119–128

```
121 Объявляет — int count;
122 Объявляет — va_list ap;
124 Вызывает va_start(ap, format)
125 Записывает в count значение c99_vsnprintf(str, size, format, ap)
126 Вызывает va_end(ap)
127 Возвращает count
```

<a id="sym-330647"></a>

## cst_vsprintf

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 134 · prototype

```
int cst_vsprintf(char * s,const char * fmt,va_list args)
```

[Разбор связанной реализации](symbols-0332.md#sym-331948)

<a id="sym-330648"></a>

## cst_fclose

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 136 · prototype

```
int cst_fclose(cst_file fh)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-0332.md#sym-331316) · [строка 465](symbols-0332.md#sym-331337) · [строка 415](symbols-0332.md#sym-331356) · [строка 97](symbols-0332.md#sym-331358)

<a id="sym-330649"></a>

## cst_fgetc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 137 · prototype

```
int cst_fgetc(cst_file fh)
```

Реализация для этой записи пока не установлена.

<a id="sym-330650"></a>

## cst_ftell

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 140 · prototype

```
long cst_ftell(cst_file fh)
```

Комментарий исходника

```
These aren't LFS-compliant.  I don't think we'll need >2G files.
```

<a id="sym-330651"></a>

## cst_fseek

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 141 · prototype

```
long cst_fseek(cst_file fh,long pos,int whence)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 173](symbols-0332.md#sym-331657) · [строка 433](symbols-0332.md#sym-331664) · [строка 101](symbols-0332.md#sym-331991) · [строка 394](symbols-0333.md#sym-332032)

<a id="sym-330652"></a>

## cst_filesize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 142 · prototype

```
long cst_filesize(cst_file fh)
```

Реализация для этой записи пока не установлена.

<a id="sym-330653"></a>

## cst_mmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 144 · prototype

```
cst_filemap * cst_mmap_file(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-330654"></a>

## cst_munmap_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 145 · prototype

```
int cst_munmap_file(cst_filemap * map)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 507](symbols-0332.md#sym-331892) · [строка 561](symbols-0332.md#sym-331893)

<a id="sym-330655"></a>

## cst_read_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 147 · prototype

```
cst_filemap * cst_read_whole_file(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-330656"></a>

## cst_free_whole_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 148 · prototype

```
int cst_free_whole_file(cst_filemap * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-330657"></a>

## cst_read_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 150 · prototype

```
cst_filemap * cst_read_part_file(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-330658"></a>

## cst_free_part_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 151 · prototype

```
int cst_free_part_file(cst_filemap * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-330659"></a>

## cst_urlp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 153 · prototype

```
int cst_urlp(const char * url)
```

[Разбор связанной реализации](symbols-0333.md#sym-332039)

<a id="sym-330660"></a>

## cst_url_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_file.h, строка 154 · prototype

```
cst_file cst_url_open(const char * url)
```

[Разбор связанной реализации](symbols-0333.md#sym-332040)

<a id="sym-330661"></a>

## new_item_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 71 · prototype

```
cst_item * new_item_relation(cst_relation * r,cst_item * i)
```

Комментарий исходника

```
Constructor functions
```

<a id="sym-330662"></a>

## new_item_contents

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 72 · prototype

```
cst_item_contents * new_item_contents(cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331515)

<a id="sym-330663"></a>

## delete_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 75 · prototype

```
void delete_item(cst_item * item)
```

[Разбор связанной реализации](symbols-0332.md#sym-331513)

Комментарий исходника

```
Remove this item from this references
```

<a id="sym-330664"></a>

## item_contents_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 77 · prototype

```
void item_contents_set(cst_item * current,cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331512)

<a id="sym-330665"></a>

## item_unref_contents

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 78 · prototype

```
void item_unref_contents(cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331514)

<a id="sym-330666"></a>

## item_as

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 80 · prototype

```
cst_item * item_as(const cst_item * i,const char * rname)
```

[Разбор связанной реализации](symbols-0332.md#sym-331516)

<a id="sym-330667"></a>

## item_utt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 82 · prototype

```
cst_utterance * item_utt(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331539)

<a id="sym-330668"></a>

## item_next

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 85 · prototype

```
cst_item * item_next(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331517)

Комментарий исходника

```
List accessor/manipulator function
```

<a id="sym-330669"></a>

## item_prev

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 86 · prototype

```
cst_item * item_prev(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331518)

<a id="sym-330670"></a>

## item_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 88 · prototype

```
cst_item * item_append(cst_item * i,cst_item * new_item)
```

[Разбор связанной реализации](symbols-0332.md#sym-331519)

<a id="sym-330671"></a>

## item_prepend

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 89 · prototype

```
cst_item * item_prepend(cst_item * i,cst_item * new_item)
```

[Разбор связанной реализации](symbols-0332.md#sym-331520)

<a id="sym-330672"></a>

## item_parent

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 92 · prototype

```
cst_item * item_parent(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331521)

Комментарий исходника

```
Tree accessor/manipulator function
```

<a id="sym-330673"></a>

## item_nth_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 93 · prototype

```
cst_item * item_nth_daughter(const cst_item * i,int n)
```

[Разбор связанной реализации](symbols-0332.md#sym-331523)

<a id="sym-330674"></a>

## item_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 94 · prototype

```
cst_item * item_daughter(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331522)

<a id="sym-330675"></a>

## item_last_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 95 · prototype

```
cst_item * item_last_daughter(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331524)

<a id="sym-330676"></a>

## item_first

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 96 · prototype

```
cst_item * item_first(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331525)

<a id="sym-330677"></a>

## item_last

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 97 · prototype

```
cst_item * item_last(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331526)

<a id="sym-330678"></a>

## item_add_daughter

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 99 · prototype

```
cst_item * item_add_daughter(cst_item * i,cst_item * new_item)
```

[Разбор связанной реализации](symbols-0332.md#sym-331527)

<a id="sym-330679"></a>

## item_append_sibling

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 100 · prototype

```
cst_item * item_append_sibling(cst_item * i,cst_item * new_item)
```

Реализация для этой записи пока не установлена.

<a id="sym-330680"></a>

## item_prepend_sibling

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 101 · prototype

```
cst_item * item_prepend_sibling(cst_item * i,cst_item * new_item)
```

Реализация для этой записи пока не установлена.

<a id="sym-330681"></a>

## item_feat_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 104 · prototype

```
int item_feat_present(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331528)

Комментарий исходника

```
Feature accessor/manipulator functions
```

<a id="sym-330682"></a>

## item_feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 105 · prototype

```
int item_feat_remove(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331529)

<a id="sym-330683"></a>

## item_feats

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 106 · prototype

```
cst_features * item_feats(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331530)

<a id="sym-330684"></a>

## item_feat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 107 · prototype

```
const cst_val * item_feat(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331531)

<a id="sym-330685"></a>

## item_feat_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 108 · prototype

```
int item_feat_int(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331532)

<a id="sym-330686"></a>

## item_feat_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 109 · prototype

```
float item_feat_float(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331533)

<a id="sym-330687"></a>

## item_feat_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 110 · prototype

```
const char * item_feat_string(const cst_item * i,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331534)

<a id="sym-330688"></a>

## item_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 111 · prototype

```
void item_set(const cst_item * i,const char * name,const cst_val * val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331535)

<a id="sym-330689"></a>

## item_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 112 · prototype

```
void item_set_int(const cst_item * i,const char * name,int val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331536)

<a id="sym-330690"></a>

## item_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 113 · prototype

```
void item_set_float(const cst_item * i,const char * name,float val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331537)

<a id="sym-330691"></a>

## item_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 114 · prototype

```
void item_set_string(const cst_item * i,const char * name,const char * val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331538)

<a id="sym-330692"></a>

## item_equal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 118 · prototype

```
int item_equal(const cst_item * a,const cst_item * b)
```

[Разбор связанной реализации](symbols-0332.md#sym-331540)

<a id="sym-330693"></a>

## ffeature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 120 · prototype

```
const char * ffeature_string(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331503)

<a id="sym-330694"></a>

## ffeature_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 121 · prototype

```
int ffeature_int(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331504)

<a id="sym-330695"></a>

## ffeature_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 122 · prototype

```
float ffeature_float(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331505)

<a id="sym-330696"></a>

## ffeature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 123 · prototype

```
const cst_val * ffeature(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331507)

<a id="sym-330697"></a>

## path_to_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 124 · prototype

```
cst_item * path_to_item(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331506)

<a id="sym-330698"></a>

## CST_VAL_USER_FUNCPTR_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 128 · prototype

```
CST_VAL_USER_FUNCPTR_DCLS(ffunc,cst_ffunction)
```

[Одноимённые определения макроса](macros.md#macro-196)

<a id="sym-330699"></a>

## ff_unregister

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_item.h, строка 131 · prototype

```
void ff_unregister(cst_features * ffeatures,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331510)

<a id="sym-330700"></a>

## new_lexicon

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 74 · prototype

```
cst_lexicon * new_lexicon()
```

[Разбор связанной реализации](symbols-0332.md#sym-331561)

<a id="sym-330701"></a>

## delete_lexicon

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 75 · prototype

```
void delete_lexicon(cst_lexicon * lex)
```

[Разбор связанной реализации](symbols-0332.md#sym-331562)

<a id="sym-330702"></a>

## cst_lex_make_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 77 · prototype

```
cst_val * cst_lex_make_entry(const cst_lexicon * lex,const cst_string * entry)
```

[Разбор связанной реализации](symbols-0332.md#sym-331564)

<a id="sym-330703"></a>

## cst_lex_load_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 79 · prototype

```
cst_val * cst_lex_load_addenda(const cst_lexicon * lex,const char * lexfile)
```

[Разбор связанной реализации](symbols-0332.md#sym-331563)

<a id="sym-330704"></a>

## lex_lookup

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 82 · prototype

```
cst_val * lex_lookup(const cst_lexicon * l,const char * word,const char * pos,const cst_features * feats)
```

[Разбор связанной реализации](symbols-0332.md#sym-331567)

<a id="sym-330705"></a>

## in_lex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lexicon.h, строка 84 · prototype

```
int in_lex(const cst_lexicon * l,const char * word,const char * pos,const cst_features * feats)
```

[Разбор связанной реализации](symbols-0332.md#sym-331566)

<a id="sym-330706"></a>

## new_lts_rules

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lts.h, строка 72 · prototype

```
cst_lts_rules * new_lts_rules()
```

[Разбор связанной реализации](symbols-0332.md#sym-331577)

<a id="sym-330707"></a>

## lts_apply

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lts.h, строка 74 · prototype

```
cst_val * lts_apply(const char * word,const char * feats,const cst_lts_rules * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331579)

<a id="sym-330708"></a>

## lts_apply_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lts.h, строка 75 · prototype

```
cst_val * lts_apply_val(const cst_val * wlist,const char * feats,const cst_lts_rules * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331578)

<a id="sym-330709"></a>

## lts_rewrites

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lts_rewrites.h, строка 51 · prototype

```
cst_val * lts_rewrites(const cst_val * itape,const cst_lts_rewrites * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331587)

<a id="sym-330710"></a>

## lts_rewrites_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_lts_rewrites.h, строка 52 · prototype

```
cst_val * lts_rewrites_word(const char * word,const cst_lts_rewrites * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331586)

<a id="sym-330711"></a>

## new_phoneset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 61 · prototype

```
cst_phoneset * new_phoneset()
```

Комментарий исходника

```
Constructor functions
```

<a id="sym-330712"></a>

## delete_phoneset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 62 · prototype

```
void delete_phoneset(const cst_phoneset * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331822)

<a id="sym-330713"></a>

## phone_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 64 · prototype

```
const cst_val * phone_feature(const cst_phoneset * ps,const char * phonename,const char * featname)
```

[Разбор связанной реализации](symbols-0332.md#sym-331825)

<a id="sym-330714"></a>

## phone_feature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 67 · prototype

```
const char * phone_feature_string(const cst_phoneset * ps,const char * phonename,const char * featname)
```

[Разбор связанной реализации](symbols-0332.md#sym-331826)

<a id="sym-330715"></a>

## phone_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 70 · prototype

```
int phone_id(const cst_phoneset * ps,const char * phonename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331823)

<a id="sym-330716"></a>

## phone_feat_id

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 71 · prototype

```
int phone_feat_id(const cst_phoneset * ps,const char * featname)
```

[Разбор связанной реализации](symbols-0332.md#sym-331824)

<a id="sym-330717"></a>

## item_phoneset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_phoneset.h, строка 73 · prototype

```
const cst_phoneset * item_phoneset(const cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331827)

<a id="sym-330718"></a>

## new_cst_regex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 110 · prototype

```
cst_regex * new_cst_regex(const char * str)
```

[Разбор связанной реализации](symbols-0332.md#sym-331592)

<a id="sym-330719"></a>

## delete_cst_regex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 111 · prototype

```
void delete_cst_regex(cst_regex * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331593)

<a id="sym-330720"></a>

## cst_regex_match

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 113 · prototype

```
int cst_regex_match(const cst_regex * r,const char * str)
```

[Разбор связанной реализации](symbols-0332.md#sym-331590)

<a id="sym-330721"></a>

## cst_regex_match_return

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 114 · prototype

```
cst_regstate * cst_regex_match_return(const cst_regex * r,const char * str)
```

[Разбор связанной реализации](symbols-0332.md#sym-331591)

<a id="sym-330722"></a>

## hs_regcomp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 117 · prototype

```
cst_regex * hs_regcomp(const char *)
```

[Разбор связанной реализации](symbols-0332.md#sym-331606)

Комментарий исходника

```
Internal functions from original HS code
```

<a id="sym-330723"></a>

## hs_regexec

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 118 · prototype

```
cst_regstate * hs_regexec(const cst_regex *,const char *)
```

[Разбор связанной реализации](symbols-0332.md#sym-331622)

<a id="sym-330724"></a>

## hs_regdelete

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 119 · prototype

```
void hs_regdelete(cst_regex *)
```

[Разбор связанной реализации](symbols-0332.md#sym-331607)

<a id="sym-330725"></a>

## cst_regsub

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 137 · prototype

```
size_t cst_regsub(const cst_regstate * r,const char * in,char * out,size_t max)
```

[Разбор связанной реализации](symbols-0332.md#sym-331631)

Комментарий исходника

```
Works similarly to snprintf(3), in that at most max characters are
written to out, including the trailing NUL, and the return value is
the number of characters written, *excluding* the trailing NUL.
Also works similarly to wcstombs(3) in that passing NULL as out
will count the number of characters that would be written without
doing any actual conversion, and ignoring max.  So, you could use
it like this:

rx = new_cst_regex("\\(.*\\)_\\(.*\\)");
if ((rs = cst_regex_match_return(rx, "foo_bar")) != NULL) {
size_t n;

n = cst_regsub(rs, "\\1_\\2_quux", NULL, 0) + 1;
out = cst_alloc(char, n);
cst_regsub(rs, "\\1_\\2_quux", out, n);
}
```

<a id="sym-330726"></a>

## cst_regex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_regex.h, строка 140 · prototype

```
void cst_regex_init()
```

[Разбор связанной реализации](symbols-0332.md#sym-331589)

Комментарий исходника

```
Initialize the regex engine and global regex constants
```

<a id="sym-330727"></a>

## new_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 58 · prototype

```
cst_relation * new_relation(const char * name,cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331543)

Комментарий исходника

```
Constructor functions
```

<a id="sym-330728"></a>

## delete_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 60 · prototype

```
void delete_relation(cst_relation * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331544)

<a id="sym-330729"></a>

## relation_head

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 62 · prototype

```
cst_item * relation_head(cst_relation * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331545)

<a id="sym-330730"></a>

## relation_tail

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 63 · prototype

```
cst_item * relation_tail(cst_relation * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331546)

<a id="sym-330731"></a>

## relation_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 64 · prototype

```
const char * relation_name(cst_relation * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331547)

<a id="sym-330732"></a>

## relation_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 66 · prototype

```
cst_item * relation_append(cst_relation * r,cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331548)

<a id="sym-330733"></a>

## relation_prepend

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 67 · prototype

```
cst_item * relation_prepend(cst_relation * r,cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331549)

<a id="sym-330734"></a>

## relation_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 69 · prototype

```
int relation_load(cst_relation * r,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331541)

<a id="sym-330735"></a>

## relation_save

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_relation.h, строка 70 · prototype

```
int relation_save(cst_relation * r,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331542)

<a id="sym-330736"></a>

## lpc_resynth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 47 · prototype

```
cst_wave * lpc_resynth(cst_lpcres * lpcres)
```

[Разбор связанной реализации](symbols-0333.md#sym-332118)

<a id="sym-330737"></a>

## lpc_resynth_fixedpoint

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 48 · prototype

```
cst_wave * lpc_resynth_fixedpoint(cst_lpcres * lpcres)
```

[Разбор связанной реализации](symbols-0333.md#sym-332120)

<a id="sym-330738"></a>

## lpc_resynth_spike

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 49 · prototype

```
cst_wave * lpc_resynth_spike(cst_lpcres * lpcres)
```

Реализация для этой записи пока не установлена.

<a id="sym-330739"></a>

## add_residual_windowed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 51 · prototype

```
void add_residual_windowed(int targ_size,unsigned char * targ_residual,int unit_size,const unsigned char * unit_residual)
```

Реализация для этой записи пока не установлена.

<a id="sym-330740"></a>

## add_residual_g721

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 55 · prototype

```
void add_residual_g721(int targ_size,unsigned char * targ_residual,int packed_unit_size,const unsigned char * unit_residual)
```

[Разбор связанной реализации](symbols-0333.md#sym-332138)

<a id="sym-330741"></a>

## add_residual_g721vuv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 57 · prototype

```
void add_residual_g721vuv(int targ_size,unsigned char * targ_residual,int uunit_size,const unsigned char * unit_residual)
```

[Разбор связанной реализации](symbols-0333.md#sym-332141)

<a id="sym-330742"></a>

## add_residual_vuv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sigpr.h, строка 59 · prototype

```
void add_residual_vuv(int targ_size,unsigned char * targ_residual,int packed_unit_size,const unsigned char * unit_residual)
```

[Разбор связанной реализации](symbols-0333.md#sym-332142)

<a id="sym-330743"></a>

## cst_socket_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_socket.h, строка 43 · prototype

```
int cst_socket_open(const char * host,int port)
```

Реализация для этой записи пока не установлена.

<a id="sym-330744"></a>

## cst_socket_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_socket.h, строка 44 · prototype

```
int cst_socket_close(int socket)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-0332.md#sym-331307)

<a id="sym-330745"></a>

## cst_socket_server

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_socket.h, строка 46 · prototype

```
int cst_socket_server(const char * name,int port,int (process_client)(int name,int fd))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 184](symbols-0332.md#sym-331318)

<a id="sym-330746"></a>

## new_ss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 49 · prototype

```
cst_ss * new_ss()
```

[Разбор связанной реализации](symbols-0332.md#sym-331714)

<a id="sym-330747"></a>

## delete_ss

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 50 · prototype

```
void delete_ss(cst_ss * ss)
```

[Разбор связанной реализации](symbols-0332.md#sym-331715)

<a id="sym-330748"></a>

## ss_reset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 51 · prototype

```
void ss_reset(cst_ss * ss)
```

[Разбор связанной реализации](symbols-0332.md#sym-331716)

<a id="sym-330749"></a>

## ss_mean

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 52 · prototype

```
double ss_mean(cst_ss * ss)
```

[Разбор связанной реализации](symbols-0332.md#sym-331717)

<a id="sym-330750"></a>

## ss_variance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 53 · prototype

```
double ss_variance(cst_ss * ss)
```

[Разбор связанной реализации](symbols-0332.md#sym-331718)

<a id="sym-330751"></a>

## ss_stddev

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 54 · prototype

```
double ss_stddev(cst_ss * ss)
```

[Разбор связанной реализации](symbols-0332.md#sym-331719)

<a id="sym-330752"></a>

## ss_cummulate

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 55 · prototype

```
void ss_cummulate(cst_ss * ss,double a)
```

[Разбор связанной реализации](symbols-0332.md#sym-331720)

<a id="sym-330753"></a>

## ss_cummulate_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_ss.h, строка 56 · prototype

```
void ss_cummulate_n(cst_ss * ss,double a,double count)
```

[Разбор связанной реализации](symbols-0332.md#sym-331721)

<a id="sym-330754"></a>

## cst_atof

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 54 · prototype

```
double cst_atof(const char * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 158](symbols-0333.md#sym-332050)

<a id="sym-330755"></a>

## cst_strdup

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 56 · prototype

```
cst_string * cst_strdup(const cst_string * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332005)

<a id="sym-330756"></a>

## cst_strchr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 57 · prototype

```
cst_string * cst_strchr(const cst_string * s,int c)
```

[Разбор связанной реализации](symbols-0333.md#sym-332006)

<a id="sym-330757"></a>

## cst_strrchr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 58 · prototype

```
cst_string * cst_strrchr(const cst_string * str,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-330758"></a>

## cst_member_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 64 · prototype

```
int cst_member_string(const char * str,const char * const * slist)
```

[Разбор связанной реализации](symbols-0333.md#sym-332011)

<a id="sym-330759"></a>

## cst_substr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 65 · prototype

```
char * cst_substr(const char * str,int start,int length)
```

[Разбор связанной реализации](symbols-0333.md#sym-332007)

<a id="sym-330760"></a>

## cst_string_before

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 67 · prototype

```
char * cst_string_before(const char * s,const char * c)
```

[Разбор связанной реализации](symbols-0333.md#sym-332008)

<a id="sym-330761"></a>

## cst_strcat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 68 · prototype

```
char * cst_strcat(const char * a,const char * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332012)

<a id="sym-330762"></a>

## cst_strcat3

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 69 · prototype

```
char * cst_strcat3(const char * a,const char * b,const char * c)
```

[Разбор связанной реализации](symbols-0333.md#sym-332013)

<a id="sym-330763"></a>

## cst_downcase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 71 · prototype

```
cst_string * cst_downcase(const cst_string * str)
```

[Разбор связанной реализации](symbols-0333.md#sym-332009)

<a id="sym-330764"></a>

## cst_upcase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_string.h, строка 72 · prototype

```
cst_string * cst_upcase(const cst_string * str)
```

[Разбор связанной реализации](symbols-0333.md#sym-332010)

<a id="sym-330765"></a>

## new_lpcres

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 118 · prototype

```
cst_lpcres * new_lpcres()
```

Реализация для этой записи пока не установлена.

<a id="sym-330766"></a>

## delete_lpcres

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 119 · prototype

```
void delete_lpcres(cst_lpcres * l)
```

[Разбор связанной реализации](symbols-0332.md#sym-331633)

<a id="sym-330767"></a>

## lpcres_frame_shift

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 120 · prototype

```
float lpcres_frame_shift(cst_lpcres * t,int frame)
```

[Разбор связанной реализации](symbols-0332.md#sym-331634)

<a id="sym-330768"></a>

## lpcres_resize_frames

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 121 · prototype

```
void lpcres_resize_frames(cst_lpcres * l,int num_frames)
```

[Разбор связанной реализации](symbols-0332.md#sym-331635)

<a id="sym-330769"></a>

## lpcres_resize_samples

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 122 · prototype

```
void lpcres_resize_samples(cst_lpcres * l,int num_samples)
```

[Разбор связанной реализации](symbols-0332.md#sym-331636)

<a id="sym-330770"></a>

## new_sts_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 124 · prototype

```
cst_sts_list * new_sts_list()
```

Реализация для этой записи пока не установлена.

<a id="sym-330771"></a>

## delete_sts_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 125 · prototype

```
void delete_sts_list(cst_sts_list * l)
```

[Разбор связанной реализации](symbols-0333.md#sym-332123)

<a id="sym-330772"></a>

## get_sts_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 127 · prototype

```
const unsigned short * get_sts_frame(const cst_sts_list * sts_list,int frame)
```

[Разбор связанной реализации](symbols-0333.md#sym-332126)

<a id="sym-330773"></a>

## get_sts_residual

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 128 · prototype

```
const unsigned char * get_sts_residual(const cst_sts_list * sts_list,int frame)
```

[Разбор связанной реализации](symbols-0333.md#sym-332127)

<a id="sym-330774"></a>

## get_sts_residual_fixed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 129 · prototype

```
const unsigned char * get_sts_residual_fixed(const cst_sts_list * sts_list,int frame)
```

[Разбор связанной реализации](symbols-0333.md#sym-332128)

<a id="sym-330775"></a>

## get_frame_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 131 · prototype

```
int get_frame_size(const cst_sts_list * sts_list,int frame)
```

[Разбор связанной реализации](symbols-0333.md#sym-332125)

<a id="sym-330776"></a>

## get_unit_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_sts.h, строка 132 · prototype

```
int get_unit_size(const cst_sts_list * s,int start,int end)
```

[Разбор связанной реализации](symbols-0333.md#sym-332124)

<a id="sym-330777"></a>

## CST_VAL_USER_FUNCPTR_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 51 · prototype

```
CST_VAL_USER_FUNCPTR_DCLS(breakfunc,cst_breakfunc)
```

[Одноимённые определения макроса](macros.md#macro-196)

<a id="sym-330778"></a>

## utt_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 56 · prototype

```
cst_utterance * utt_init(cst_utterance * u,cst_voice * vox)
```

[Разбор связанной реализации](symbols-0332.md#sym-331838)

Комментарий исходника

```
You must call utt_init before any of the others.
```

<a id="sym-330779"></a>

## utt_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 57 · prototype

```
cst_utterance * utt_synth(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331839)

<a id="sym-330780"></a>

## utt_synth_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 58 · prototype

```
cst_utterance * utt_synth_phones(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331842)

<a id="sym-330781"></a>

## utt_synth_tokens

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 59 · prototype

```
cst_utterance * utt_synth_tokens(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331840)

<a id="sym-330782"></a>

## utt_synth_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 60 · prototype

```
cst_utterance * utt_synth_wave(cst_wave * w,cst_voice * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331835)

<a id="sym-330783"></a>

## CST_VAL_USER_TYPE_DCLS

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 68 · prototype

```
CST_VAL_USER_TYPE_DCLS(dur_stats,dur_stats)
```

[Одноимённые определения макроса](macros.md#macro-197)

<a id="sym-330784"></a>

## default_tokenization

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 72 · prototype

```
cst_utterance * default_tokenization(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331843)

<a id="sym-330785"></a>

## default_textanalysis

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 73 · prototype

```
cst_utterance * default_textanalysis(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331845)

<a id="sym-330786"></a>

## default_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 74 · prototype

```
cst_val * default_tokentowords(cst_item * i)
```

[Разбор связанной реализации](symbols-0332.md#sym-331844)

<a id="sym-330787"></a>

## default_phrasing

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 75 · prototype

```
cst_utterance * default_phrasing(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331846)

<a id="sym-330788"></a>

## default_pos_tagger

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 76 · prototype

```
cst_utterance * default_pos_tagger(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331851)

<a id="sym-330789"></a>

## default_lexical_insertion

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 77 · prototype

```
cst_utterance * default_lexical_insertion(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331852)

<a id="sym-330790"></a>

## default_pause_insertion

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 78 · prototype

```
cst_utterance * default_pause_insertion(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331847)

<a id="sym-330791"></a>

## cart_intonation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 80 · prototype

```
cst_utterance * cart_intonation(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331848)

<a id="sym-330792"></a>

## cart_duration

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 81 · prototype

```
cst_utterance * cart_duration(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331850)

<a id="sym-330793"></a>

## flat_prosody

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 83 · prototype

```
cst_utterance * flat_prosody(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331853)

<a id="sym-330794"></a>

## apply_synth_module

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 90 · prototype

```
cst_utterance * apply_synth_module(cst_utterance * u,const cst_synth_module * mod)
```

[Разбор связанной реализации](symbols-0332.md#sym-331836)

<a id="sym-330795"></a>

## apply_synth_method

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_synth.h, строка 92 · prototype

```
cst_utterance * apply_synth_method(cst_utterance * u,const cst_synth_module meth[])
```

[Разбор связанной реализации](symbols-0332.md#sym-331837)

<a id="sym-330796"></a>

## ts_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 107 · prototype

```
cst_tokenstream * ts_open(const char * filename,const cst_string * whitespacesymbols,const cst_string * singlecharsymbols,const cst_string * prepunctsymbols,const cst_string * postpunctsymbols)
```

[Разбор связанной реализации](symbols-0333.md#sym-332021)

Комментарий исходника

```
Public functions for tokenstream manipulation
```

<a id="sym-330797"></a>

## ts_open_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 112 · prototype

```
cst_tokenstream * ts_open_string(const cst_string * string,const cst_string * whitespacesymbols,const cst_string * singlecharsymbols,const cst_string * prepunctsymbols,const cst_string * postpunctsymbols)
```

[Разбор связанной реализации](symbols-0333.md#sym-332022)

<a id="sym-330798"></a>

## ts_open_generic

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 117 · prototype

```
cst_tokenstream * ts_open_generic(const char * filename,const cst_string * whitespacesymbols,const cst_string * singlecharsymbols,const cst_string * prepunctsymbols,const cst_string * postpunctsymbols,void * streamtype_data,int (* open)(cst_tokenstream * ts,const char * filename),void (* close)(cst_tokenstream * ts),int (* eof)(cst_tokenstream * ts),int (* seek)(cst_tokenstream * ts,int pos),int (* tell)(cst_tokenstream * ts),int (* size)(cst_tokenstream * ts),int (* getc)(cst_tokenstream * ts))
```

[Разбор связанной реализации](symbols-0333.md#sym-332023)

<a id="sym-330799"></a>

## ts_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 131 · prototype

```
void ts_close(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332024)

<a id="sym-330800"></a>

## ts_utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 134 · prototype

```
int ts_utf8_sequence_length(char c0)
```

[Разбор связанной реализации](symbols-0333.md#sym-332026)

<a id="sym-330801"></a>

## ts_utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 136 · prototype

```
int ts_utf8_sequence_length(char c0)
```

[Разбор связанной реализации](symbols-0333.md#sym-332026)

<a id="sym-330802"></a>

## ts_eof

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 144 · prototype

```
int ts_eof(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332029)

<a id="sym-330803"></a>

## ts_get

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 145 · prototype

```
const cst_string * ts_get(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332037)

<a id="sym-330804"></a>

## ts_get_quoted_token

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 147 · prototype

```
const cst_string * ts_get_quoted_token(cst_tokenstream * ts,char quote,char escape)
```

[Разбор связанной реализации](symbols-0333.md#sym-332036)

<a id="sym-330805"></a>

## private_ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 151 · prototype

```
cst_string private_ts_getc(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332033)

Комментарий исходника

```
Externally specified ts interfaces may need this
```

<a id="sym-330806"></a>

## set_charclasses

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 154 · prototype

```
void set_charclasses(cst_tokenstream * ts,const cst_string * whitespace,const cst_string * singlecharsymbols,const cst_string * prepunctuation,const cst_string * postpunctuation)
```

[Разбор связанной реализации](symbols-0333.md#sym-332017)

<a id="sym-330807"></a>

## ts_read

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 160 · prototype

```
int ts_read(void * buff,int size,int num,cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332038)

<a id="sym-330808"></a>

## ts_set_stream_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 162 · prototype

```
int ts_set_stream_pos(cst_tokenstream * ts,int pos)
```

[Разбор связанной реализации](symbols-0333.md#sym-332030)

<a id="sym-330809"></a>

## ts_get_stream_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 163 · prototype

```
int ts_get_stream_pos(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332031)

<a id="sym-330810"></a>

## ts_get_stream_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_tokenstream.h, строка 164 · prototype

```
int ts_get_stream_size(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332032)

<a id="sym-330811"></a>

## new_track

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 58 · prototype

```
cst_track * new_track()
```

Реализация для этой записи пока не установлена.

<a id="sym-330812"></a>

## delete_track

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 59 · prototype

```
void delete_track(cst_track * val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331638)

<a id="sym-330813"></a>

## track_frame_shift

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 61 · prototype

```
float track_frame_shift(cst_track * t,int frame)
```

[Разбор связанной реализации](symbols-0332.md#sym-331639)

<a id="sym-330814"></a>

## cst_track_resize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 62 · prototype

```
void cst_track_resize(cst_track * t,int num_frames,int num_channels)
```

[Разбор связанной реализации](symbols-0332.md#sym-331640)

<a id="sym-330815"></a>

## cst_track_copy

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 63 · prototype

```
cst_track * cst_track_copy(const cst_track * t)
```

[Разбор связанной реализации](symbols-0332.md#sym-331641)

<a id="sym-330816"></a>

## cst_track_save_est

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 65 · prototype

```
int cst_track_save_est(cst_track * t,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331642)

<a id="sym-330817"></a>

## cst_track_save_est_binary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 66 · prototype

```
int cst_track_save_est_binary(cst_track * t,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331643)

<a id="sym-330818"></a>

## cst_track_load_est

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_track.h, строка 67 · prototype

```
int cst_track_load_est(cst_track * t,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331646)

<a id="sym-330819"></a>

## join_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 47 · prototype

```
cst_utterance * join_units(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332130)

<a id="sym-330820"></a>

## join_units_windowed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 49 · prototype

```
cst_utterance * join_units_windowed(cst_utterance * utt)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-0333.md#sym-332130)

<a id="sym-330821"></a>

## join_units_simple

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 50 · prototype

```
cst_utterance * join_units_simple(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332131)

<a id="sym-330822"></a>

## join_units_modified_lpc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 51 · prototype

```
cst_utterance * join_units_modified_lpc(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332132)

<a id="sym-330823"></a>

## asis_to_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 53 · prototype

```
cst_utterance * asis_to_pm(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332133)

<a id="sym-330824"></a>

## f0_targets_to_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 54 · prototype

```
cst_utterance * f0_targets_to_pm(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332134)

<a id="sym-330825"></a>

## concat_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 55 · prototype

```
cst_utterance * concat_units(cst_utterance * utt)
```

[Разбор связанной реализации](symbols-0333.md#sym-332135)

<a id="sym-330826"></a>

## add_residual

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 57 · prototype

```
void add_residual(int targ_size,unsigned char * targ_residual,int unit_size,const unsigned char * unit_residual)
```

[Разбор связанной реализации](symbols-0333.md#sym-332137)

<a id="sym-330827"></a>

## add_residual_pulse

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_units.h, строка 59 · prototype

```
void add_residual_pulse(int targ_size,unsigned char * targ_residual,int unit_size,const unsigned char * unit_residual)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 307](symbols-0333.md#sym-332135)

<a id="sym-330828"></a>

## utt_set_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utt_utils.h, строка 46 · prototype

```
int utt_set_wave(cst_utterance * u,cst_wave * w)
```

[Разбор связанной реализации](symbols-0332.md#sym-331857)

<a id="sym-330829"></a>

## utt_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utt_utils.h, строка 47 · prototype

```
cst_wave * utt_wave(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331856)

<a id="sym-330830"></a>

## utt_input_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utt_utils.h, строка 49 · prototype

```
const char * utt_input_text(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331858)

<a id="sym-330831"></a>

## utt_set_input_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utt_utils.h, строка 50 · prototype

```
int utt_set_input_text(cst_utterance * u,const char * text)
```

[Разбор связанной реализации](symbols-0332.md#sym-331859)

<a id="sym-330832"></a>

## new_utterance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 58 · prototype

```
cst_utterance * new_utterance()
```

Комментарий исходника

```
Constructor functions
```

<a id="sym-330833"></a>

## delete_utterance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 59 · prototype

```
void delete_utterance(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331551)

<a id="sym-330834"></a>

## utt_relation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 61 · prototype

```
cst_relation * utt_relation(const cst_utterance * u,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331555)

<a id="sym-330835"></a>

## utt_relation_create

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 62 · prototype

```
cst_relation * utt_relation_create(cst_utterance * u,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331552)

<a id="sym-330836"></a>

## utt_relation_delete

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 63 · prototype

```
int utt_relation_delete(cst_utterance * u,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331553)

<a id="sym-330837"></a>

## utt_relation_present

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_utterance.h, строка 64 · prototype

```
int utt_relation_present(cst_utterance * u,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331554)

<a id="sym-330838"></a>

## int_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 110 · prototype

```
cst_val * int_val(int i)
```

[Разбор связанной реализации](symbols-0333.md#sym-332042)

Комментарий исходника

```
Constructor functions
```

<a id="sym-330839"></a>

## float_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 111 · prototype

```
cst_val * float_val(float f)
```

[Разбор связанной реализации](symbols-0333.md#sym-332043)

<a id="sym-330840"></a>

## string_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 112 · prototype

```
cst_val * string_val(const char * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332044)

<a id="sym-330841"></a>

## val_new_typed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 113 · prototype

```
cst_val * val_new_typed(int type,void * vv)
```

[Разбор связанной реализации](symbols-0333.md#sym-332046)

<a id="sym-330842"></a>

## cons_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 114 · prototype

```
cst_val * cons_val(const cst_val * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332045)

<a id="sym-330843"></a>

## delete_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 117 · prototype

```
void delete_val(cst_val * val)
```

[Разбор связанной реализации](symbols-0333.md#sym-332048)

Комментарий исходника

```
Derefence and delete val if no other references
```

<a id="sym-330844"></a>

## delete_val_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 118 · prototype

```
void delete_val_list(cst_val * val)
```

[Разбор связанной реализации](symbols-0333.md#sym-332047)

<a id="sym-330845"></a>

## val_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 121 · prototype

```
int val_int(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332049)

Комментарий исходника

```
Accessor functions
```

<a id="sym-330846"></a>

## val_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 122 · prototype

```
float val_float(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332050)

<a id="sym-330847"></a>

## val_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 123 · prototype

```
const char * val_string(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332051)

<a id="sym-330848"></a>

## val_void

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 124 · prototype

```
void * val_void(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332055)

<a id="sym-330849"></a>

## val_generic

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 125 · prototype

```
void * val_generic(const cst_val * v,int type,const char * stype)
```

[Разбор связанной реализации](symbols-0333.md#sym-332054)

<a id="sym-330850"></a>

## val_car

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 126 · prototype

```
const cst_val * val_car(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332052)

<a id="sym-330851"></a>

## val_cdr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 127 · prototype

```
const cst_val * val_cdr(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332053)

<a id="sym-330852"></a>

## set_cdr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 129 · prototype

```
const cst_val * set_cdr(cst_val * v1,const cst_val * v2)
```

[Разбор связанной реализации](symbols-0333.md#sym-332057)

<a id="sym-330853"></a>

## set_car

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 130 · prototype

```
const cst_val * set_car(cst_val * v1,const cst_val * v2)
```

[Разбор связанной реализации](symbols-0333.md#sym-332058)

<a id="sym-330854"></a>

## cst_val_consp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 132 · prototype

```
int cst_val_consp(const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332056)

<a id="sym-330855"></a>

## val_equal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 147 · prototype

```
int val_equal(const cst_val * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332063)

Комментарий исходника

```
Some standard function
```

<a id="sym-330856"></a>

## val_less

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 148 · prototype

```
int val_less(const cst_val * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332064)

<a id="sym-330857"></a>

## val_greater

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 149 · prototype

```
int val_greater(const cst_val * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332065)

<a id="sym-330858"></a>

## val_member

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 150 · prototype

```
int val_member(const cst_val * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332066)

<a id="sym-330859"></a>

## val_member_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 151 · prototype

```
int val_member_string(const char * a,const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332067)

<a id="sym-330860"></a>

## val_stringp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 152 · prototype

```
int val_stringp(const cst_val * a)
```

[Разбор связанной реализации](symbols-0333.md#sym-332077)

<a id="sym-330861"></a>

## val_assoc_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 153 · prototype

```
const cst_val * val_assoc_string(const char * v1,const cst_val * al)
```

[Разбор связанной реализации](symbols-0333.md#sym-332078)

<a id="sym-330862"></a>

## val_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 155 · prototype

```
void val_print(cst_file fd,const cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332059)

<a id="sym-330863"></a>

## val_readlist_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 156 · prototype

```
cst_val * val_readlist_string(const char * str)
```

[Разбор связанной реализации](symbols-0333.md#sym-332080)

<a id="sym-330864"></a>

## val_reverse

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 158 · prototype

```
cst_val * val_reverse(cst_val * v)
```

[Разбор связанной реализации](symbols-0333.md#sym-332060)

<a id="sym-330865"></a>

## val_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 159 · prototype

```
cst_val * val_append(cst_val * a,cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332061)

<a id="sym-330866"></a>

## val_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 160 · prototype

```
int val_length(const cst_val * l)
```

[Разбор связанной реализации](symbols-0333.md#sym-332062)

<a id="sym-330867"></a>

## cst_utf8_explode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 161 · prototype

```
cst_val * cst_utf8_explode(const cst_string * utf8string)
```

[Разбор связанной реализации](symbols-0333.md#sym-332071)

<a id="sym-330868"></a>

## cst_implode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 162 · prototype

```
cst_string * cst_implode(const cst_val * string_list)
```

[Разбор связанной реализации](symbols-0333.md#sym-332079)

<a id="sym-330869"></a>

## cst_utf8_ord

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 164 · prototype

```
cst_val * cst_utf8_ord(const cst_val * utf8_char)
```

[Разбор связанной реализации](symbols-0333.md#sym-332073)

<a id="sym-330870"></a>

## cst_utf8_chr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 165 · prototype

```
cst_val * cst_utf8_chr(const cst_val * ord)
```

[Разбор связанной реализации](symbols-0333.md#sym-332076)

<a id="sym-330871"></a>

## cst_utf8_ord_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 167 · prototype

```
int cst_utf8_ord_string(const char * utf8_char)
```

[Разбор связанной реализации](symbols-0333.md#sym-332074)

<a id="sym-330872"></a>

## val_dec_refcount

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 170 · prototype

```
int val_dec_refcount(const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332069)

Комментарий исходника

```
make sure you know what you are doing before you call these
```

<a id="sym-330873"></a>

## val_inc_refcount

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val.h, строка 171 · prototype

```
cst_val * val_inc_refcount(const cst_val * b)
```

[Разбор связанной реализации](symbols-0333.md#sym-332068)

<a id="sym-330874"></a>

## val_int_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val_const.h, строка 367 · prototype

```
const cst_val * val_int_n(int n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0332.md#sym-331088) · [строка 203](symbols-0332.md#sym-331775) · [строка 600](symbols-0332.md#sym-331808)

<a id="sym-330875"></a>

## val_string_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_val_const.h, строка 395 · prototype

```
const cst_val * val_string_n(int n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 173](symbols-0332.md#sym-331091) · [строка 196](symbols-0332.md#sym-331092) · [строка 271](symbols-0332.md#sym-331779) · [строка 305](symbols-0332.md#sym-331782)

<a id="sym-330876"></a>

## new_vit_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 54 · prototype

```
cst_vit_cand * new_vit_cand()
```

[Разбор связанной реализации](symbols-0332.md#sym-331728)

<a id="sym-330877"></a>

## vit_cand_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 55 · prototype

```
void vit_cand_set(cst_vit_cand * vc,cst_val * val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331729)

<a id="sym-330878"></a>

## vit_cand_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 56 · prototype

```
void vit_cand_set_int(cst_vit_cand * vc,int ival)
```

[Разбор связанной реализации](symbols-0332.md#sym-331730)

<a id="sym-330879"></a>

## delete_vit_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 57 · prototype

```
void delete_vit_cand(cst_vit_cand * vc)
```

[Разбор связанной реализации](symbols-0332.md#sym-331731)

<a id="sym-330880"></a>

## new_vit_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 67 · prototype

```
cst_vit_path * new_vit_path()
```

[Разбор связанной реализации](symbols-0332.md#sym-331732)

<a id="sym-330881"></a>

## delete_vit_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 68 · prototype

```
void delete_vit_path(cst_vit_path * vp)
```

[Разбор связанной реализации](symbols-0332.md#sym-331733)

<a id="sym-330882"></a>

## new_vit_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 79 · prototype

```
cst_vit_point * new_vit_point()
```

[Разбор связанной реализации](symbols-0332.md#sym-331734)

<a id="sym-330883"></a>

## delete_vit_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 80 · prototype

```
void delete_vit_point(cst_vit_point * vp)
```

[Разбор связанной реализации](symbols-0332.md#sym-331735)

<a id="sym-330884"></a>

## new_viterbi

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 104 · prototype

```
cst_viterbi * new_viterbi(cst_vit_cand_f_t * cand_func,cst_vit_path_f_t * path_func)
```

[Разбор связанной реализации](symbols-0332.md#sym-331736)

<a id="sym-330885"></a>

## delete_viterbi

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 106 · prototype

```
void delete_viterbi(cst_viterbi * vd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331737)

<a id="sym-330886"></a>

## viterbi_initialise

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 108 · prototype

```
void viterbi_initialise(cst_viterbi * vd,cst_relation * r)
```

[Разбор связанной реализации](symbols-0332.md#sym-331738)

<a id="sym-330887"></a>

## viterbi_decode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 109 · prototype

```
void viterbi_decode(cst_viterbi * vd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331741)

<a id="sym-330888"></a>

## viterbi_result

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 110 · prototype

```
int viterbi_result(cst_viterbi * vd,const char * n)
```

[Разбор связанной реализации](symbols-0332.md#sym-331744)

<a id="sym-330889"></a>

## viterbi_copy_feature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_viterbi.h, строка 111 · prototype

```
void viterbi_copy_feature(cst_viterbi * vd,const char * featname)
```

[Разбор связанной реализации](symbols-0332.md#sym-331745)

<a id="sym-330890"></a>

## new_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_voice.h, строка 73 · prototype

```
cst_voice * new_voice()
```

Комментарий исходника

```
Constructor functions
```

<a id="sym-330891"></a>

## delete_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_voice.h, строка 74 · prototype

```
void delete_voice(cst_voice * u)
```

[Разбор связанной реализации](symbols-0332.md#sym-331861)

<a id="sym-330892"></a>

## new_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 67 · prototype

```
cst_wave * new_wave()
```

Реализация для этой записи пока не установлена.

<a id="sym-330893"></a>

## copy_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 68 · prototype

```
cst_wave * copy_wave(const cst_wave * w)
```

[Разбор связанной реализации](symbols-0332.md#sym-331651)

<a id="sym-330894"></a>

## delete_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 69 · prototype

```
void delete_wave(cst_wave * val)
```

[Разбор связанной реализации](symbols-0332.md#sym-331648)

<a id="sym-330895"></a>

## concat_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 70 · prototype

```
cst_wave * concat_wave(cst_wave * dest,const cst_wave * src)
```

[Разбор связанной реализации](symbols-0332.md#sym-331652)

<a id="sym-330896"></a>

## cst_wave_save

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 81 · prototype

```
int cst_wave_save(cst_wave * w,const char * filename,const char * type)
```

[Разбор связанной реализации](symbols-0332.md#sym-331654)

<a id="sym-330897"></a>

## cst_wave_save_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 82 · prototype

```
int cst_wave_save_riff(cst_wave * w,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331658)

<a id="sym-330898"></a>

## cst_wave_save_raw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 83 · prototype

```
int cst_wave_save_raw(cst_wave * w,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331655)

<a id="sym-330899"></a>

## cst_wave_append_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 84 · prototype

```
int cst_wave_append_riff(cst_wave * w,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331657)

<a id="sym-330900"></a>

## cst_wave_save_riff_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 86 · prototype

```
int cst_wave_save_riff_fd(cst_wave * w,cst_file fd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331659)

<a id="sym-330901"></a>

## cst_wave_save_raw_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 87 · prototype

```
int cst_wave_save_raw_fd(cst_wave * w,cst_file fd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331656)

<a id="sym-330902"></a>

## cst_wave_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 89 · prototype

```
int cst_wave_load(cst_wave * w,const char * filename,const char * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-330903"></a>

## cst_wave_load_riff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 90 · prototype

```
int cst_wave_load_riff(cst_wave * w,const char * filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331662)

<a id="sym-330904"></a>

## cst_wave_load_raw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 91 · prototype

```
int cst_wave_load_raw(cst_wave * w,const char * filename,const char * bo,int sample_rate)
```

[Разбор связанной реализации](symbols-0332.md#sym-331660)

<a id="sym-330905"></a>

## cst_wave_load_riff_header

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 94 · prototype

```
int cst_wave_load_riff_header(cst_wave_header * header,cst_file fd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331663)

<a id="sym-330906"></a>

## cst_wave_load_riff_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 95 · prototype

```
int cst_wave_load_riff_fd(cst_wave * w,cst_file fd)
```

[Разбор связанной реализации](symbols-0332.md#sym-331664)

<a id="sym-330907"></a>

## cst_wave_load_raw_fd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 96 · prototype

```
int cst_wave_load_raw_fd(cst_wave * w,cst_file fd,const char * bo,int sample_rate)
```

[Разбор связанной реализации](symbols-0332.md#sym-331661)

<a id="sym-330908"></a>

## cst_wave_resize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 99 · prototype

```
void cst_wave_resize(cst_wave * w,int samples,int num_channels)
```

[Разбор связанной реализации](symbols-0332.md#sym-331649)

<a id="sym-330909"></a>

## cst_wave_resample

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 100 · prototype

```
void cst_wave_resample(cst_wave * w,int sample_rate)
```

[Разбор связанной реализации](symbols-0332.md#sym-331653)

<a id="sym-330910"></a>

## cst_wave_rescale

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 101 · prototype

```
void cst_wave_rescale(cst_wave * w,int factor)
```

[Разбор связанной реализации](symbols-0332.md#sym-331650)

<a id="sym-330911"></a>

## new_rateconv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 124 · prototype

```
cst_rateconv * new_rateconv(int up,int down,int channels)
```

[Разбор связанной реализации](symbols-0332.md#sym-331709)

<a id="sym-330912"></a>

## delete_rateconv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 125 · prototype

```
void delete_rateconv(cst_rateconv * filt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331710)

<a id="sym-330913"></a>

## cst_rateconv_in

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 126 · prototype

```
int cst_rateconv_in(cst_rateconv * filt,const short * inptr,int max)
```

[Разбор связанной реализации](symbols-0332.md#sym-331702)

<a id="sym-330914"></a>

## cst_rateconv_leadout

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 127 · prototype

```
int cst_rateconv_leadout(cst_rateconv * filt)
```

[Разбор связанной реализации](symbols-0332.md#sym-331704)

<a id="sym-330915"></a>

## cst_rateconv_out

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 128 · prototype

```
int cst_rateconv_out(cst_rateconv * filt,short * outptr,int max)
```

[Разбор связанной реализации](symbols-0332.md#sym-331703)

<a id="sym-330916"></a>

## cst_short_to_ulaw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 153 · prototype

```
unsigned char cst_short_to_ulaw(short sample)
```

Комментарий исходника

```
Convertion functions
```

<a id="sym-330917"></a>

## cst_ulaw_to_short

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 154 · prototype

```
short cst_ulaw_to_short(unsigned char ulawbyte)
```

Реализация для этой записи пока не установлена.

<a id="sym-330918"></a>

## cst_g721_decode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 157 · prototype

```
unsigned char * cst_g721_decode(int * actual_size,int size,const unsigned char * packed_residual)
```

Реализация для этой записи пока не установлена.

<a id="sym-330919"></a>

## cst_g721_encode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wave.h, строка 159 · prototype

```
unsigned char * cst_g721_encode(int * packed_size,int actual_size,const unsigned char * unpacked_residual)
```

Реализация для этой записи пока не установлена.

<a id="sym-330920"></a>

## cst_cstr2wstr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wchar.h, строка 45 · prototype

```
wchar_t * cst_cstr2wstr(const char * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332084)

<a id="sym-330921"></a>

## cst_wstr2cstr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/cst_wchar.h, строка 46 · prototype

```
char * cst_wstr2cstr(const wchar_t * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332085)

<a id="sym-330922"></a>

## flite_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 79 · prototype

```
int flite_init()
```

[Разбор связанной реализации](symbols-0332.md#sym-331862)

Комментарий исходника

```
Public functions
```

<a id="sym-330923"></a>

## flite_voice_select

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 82 · prototype

```
cst_voice * flite_voice_select(const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331867)

Комментарий исходника

```
General top level functions
```

<a id="sym-330924"></a>

## flite_voice_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 83 · prototype

```
cst_voice * flite_voice_load(const char * voice_filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331864)

<a id="sym-330925"></a>

## flite_voice_dump

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 84 · prototype

```
int flite_voice_dump(cst_voice * voice,const char * voice_filename)
```

[Разбор связанной реализации](symbols-0332.md#sym-331863)

<a id="sym-330926"></a>

## flite_file_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 85 · prototype

```
float flite_file_to_speech(const char * filename,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331873)

<a id="sym-330927"></a>

## flite_text_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 88 · prototype

```
float flite_text_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331875)

<a id="sym-330928"></a>

## flite_phones_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 91 · prototype

```
float flite_phones_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331876)

<a id="sym-330929"></a>

## flite_ssml_file_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 94 · prototype

```
float flite_ssml_file_to_speech(const char * filename,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331832)

<a id="sym-330930"></a>

## flite_ssml_text_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 97 · prototype

```
float flite_ssml_text_to_speech(const char * text,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331833)

<a id="sym-330931"></a>

## flite_voice_add_lex_addenda

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 100 · prototype

```
int flite_voice_add_lex_addenda(cst_voice * v,const cst_string * lexfile)
```

[Разбор связанной реализации](symbols-0332.md#sym-331868)

<a id="sym-330932"></a>

## flite_text_to_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 103 · prototype

```
cst_wave * flite_text_to_wave(const char * text,cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331872)

Комментарий исходника

```
Lower lever user functions
```

<a id="sym-330933"></a>

## flite_synth_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 104 · prototype

```
cst_utterance * flite_synth_text(const char * text,cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331870)

<a id="sym-330934"></a>

## flite_synth_phones

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 105 · prototype

```
cst_utterance * flite_synth_phones(const char * phones,cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331871)

<a id="sym-330935"></a>

## flite_ts_to_speech

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 107 · prototype

```
float flite_ts_to_speech(cst_tokenstream * ts,cst_voice * voice,const char * outtype)
```

[Разбор связанной реализации](symbols-0332.md#sym-331874)

<a id="sym-330936"></a>

## flite_do_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 110 · prototype

```
cst_utterance * flite_do_synth(cst_utterance * u,cst_voice * voice,cst_uttfunc synth)
```

[Разбор связанной реализации](symbols-0332.md#sym-331869)

<a id="sym-330937"></a>

## flite_process_output

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 113 · prototype

```
float flite_process_output(cst_utterance * u,const char * outtype,int append)
```

[Разбор связанной реализации](symbols-0332.md#sym-331877)

<a id="sym-330938"></a>

## flite_mmap_clunit_voxdata

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 118 · prototype

```
int flite_mmap_clunit_voxdata(const char * voxdir,cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331892)

Комментарий исходника

```
for voices with external voxdata
```

<a id="sym-330939"></a>

## flite_munmap_clunit_voxdata

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 119 · prototype

```
int flite_munmap_clunit_voxdata(cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331893)

<a id="sym-330940"></a>

## flite_get_param_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 122 · prototype

```
int flite_get_param_int(const cst_features * f,const char * name,int def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331878)

Комментарий исходника

```
flite public export wrappers for features access
```

<a id="sym-330941"></a>

## flite_get_param_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 123 · prototype

```
float flite_get_param_float(const cst_features * f,const char * name,float def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331879)

<a id="sym-330942"></a>

## flite_get_param_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 124 · prototype

```
const char * flite_get_param_string(const cst_features * f,const char * name,const char * def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331880)

<a id="sym-330943"></a>

## flite_get_param_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 125 · prototype

```
const cst_val * flite_get_param_val(const cst_features * f,const char * name,cst_val * def)
```

[Разбор связанной реализации](symbols-0332.md#sym-331881)

<a id="sym-330944"></a>

## flite_feat_set_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 126 · prototype

```
void flite_feat_set_int(cst_features * f,const char * name,int v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331882)

<a id="sym-330945"></a>

## flite_feat_set_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 127 · prototype

```
void flite_feat_set_float(cst_features * f,const char * name,float v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331883)

<a id="sym-330946"></a>

## flite_feat_set_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 128 · prototype

```
void flite_feat_set_string(cst_features * f,const char * name,const char * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331884)

<a id="sym-330947"></a>

## flite_feat_set

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 129 · prototype

```
void flite_feat_set(cst_features * f,const char * name,const cst_val * v)
```

[Разбор связанной реализации](symbols-0332.md#sym-331885)

<a id="sym-330948"></a>

## flite_feat_remove

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 130 · prototype

```
int flite_feat_remove(cst_features * f,const char * name)
```

[Разбор связанной реализации](symbols-0332.md#sym-331886)

<a id="sym-330949"></a>

## flite_ffeature_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 132 · prototype

```
const char * flite_ffeature_string(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331887)

<a id="sym-330950"></a>

## flite_ffeature_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 133 · prototype

```
int flite_ffeature_int(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331888)

<a id="sym-330951"></a>

## flite_ffeature_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 134 · prototype

```
float flite_ffeature_float(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331889)

<a id="sym-330952"></a>

## flite_ffeature

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 135 · prototype

```
const cst_val * flite_ffeature(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331890)

<a id="sym-330953"></a>

## flite_path_to_item

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 136 · prototype

```
cst_item * flite_path_to_item(const cst_item * item,const char * featpath)
```

[Разбор связанной реализации](symbols-0332.md#sym-331891)

<a id="sym-330954"></a>

## flite_add_voice

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 140 · prototype

```
int flite_add_voice(cst_voice * voice)
```

[Разбор связанной реализации](symbols-0332.md#sym-331865)

Комментарий исходника

```
before the initial synthesis occurs
```

<a id="sym-330955"></a>

## flite_add_lang

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 141 · prototype

```
int flite_add_lang(const char * langname,void (* lang_init)(cst_voice * vox),cst_lexicon * (* lex_init)())
```

[Разбор связанной реализации](symbols-0332.md#sym-331866)

<a id="sym-330956"></a>

## utf8_grapheme_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 145 · prototype

```
void utf8_grapheme_lang_init(cst_voice * v)
```

Комментарий исходника

```
These are init functions for generic grapheme based voices
```

<a id="sym-330957"></a>

## utf8_grapheme_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/include/flite.h, строка 146 · prototype

```
cst_lexicon * utf8_grapheme_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-330958"></a>

## cmu_grapheme_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lang/cmu_grapheme_lang.c, строка 44 · function

```
cst_val * cmu_grapheme_tokentowords(cst_item * token)
```

AST · строки 44–69

```
47 Объявляет — cst_val *r;
48 Объявляет — const char *name;
50 Записывает в name значение item_name(token)
52 Если (item_feat_present(token,"phones"))
53   Возвращает cons_val(string_val(name),NULL)
55 Ветка препроцессора — #if 0
56   Если (item_feat_present(token,"nsw"))
57     Записывает в nsw значение item_feat_string(token,"nsw")
59   Записывает в utt значение item_utt(token)
60   Записывает в lex значение val_lexicon(feat_val(utt->features,"lexicon"))
63 Если (cst_strlen(name) > 0)
64   Записывает в r значение cons_val(string_val(name),0)
65 Иначе
66   Записывает в r значение NULL
68 Возвращает r
```

<a id="sym-330959"></a>

## grapheme_utt_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lang/cmu_grapheme_lang.c, строка 71 · function

```
int grapheme_utt_break(cst_tokenstream * ts,const char * token,cst_relation * tokens)
```

AST · строки 71–90

```
76 Объявляет — const char *postpunct = item_feat_string(relation_tail(tokens), "punc");
79 Если (cst_strchr(ts->whitespace,'\n') != cst_strrchr(ts->whitespace,'\n'))
81   Возвращает TRUE
82 Иначе
82   Если (strchr(postpunct,':') || strchr(postpunct,'?') || strchr(postpunct,'!'))
85     Возвращает TRUE
86   Иначе
86     Если (strchr(postpunct,'.'))
87       Возвращает TRUE
88     Иначе
89       Возвращает FALSE
```

<a id="sym-330960"></a>

## cmu_grapheme_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lang/cmu_grapheme_lang.c, строка 92 · function

```
void cmu_grapheme_lang_init(cst_voice * v)
```

AST · строки 92–128

```
95 Вызывает feat_set_string(v->features,"language","cmu_grapheme_lang")
98 Вызывает feat_set(v->features,"utt_break",breakfunc_val(&grapheme_utt_break))
101 Вызывает feat_set(v->features,"phoneset",phoneset_val(&cmu_grapheme_phoneset))
102 Вызывает feat_set_string(v->features,"silence",cmu_grapheme_phoneset.silence)
107 Вызывает feat_set_string(v->features,"text_whitespace", cst_ts_default_whitespacesymbols)
109 Вызывает feat_set_string(v->features,"text_postpunctuation", cst_ts_default_postpunctuationsymbols)
111 Вызывает feat_set_string(v->features,"text_prepunctuation", cst_ts_default_prepunctuationsymbols)
113 Вызывает feat_set_string(v->features,"text_singlecharsymbols", cst_ts_default_singlecharsymbols)
117 Вызывает feat_set(v->features,"tokentowords_func",itemfunc_val(&cmu_grapheme_tokentowords))
120 Вызывает feat_set(v->features,"phrasing_cart",cart_val(&cmu_grapheme_phrasing_cart))
122 Вызывает feat_set_string(v->features,"no_intonation_accent_model","1")
125 Вызывает basic_ff_register(v->ffunctions)
127 Завершает вызов без значения
```

<a id="sym-330961"></a>

## cmu_grapheme_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lang/cmu_grapheme_lang.h, строка 50 · prototype

```
void cmu_grapheme_lang_init(cst_voice * v)
```

[Разбор связанной реализации](symbols-0331.md#sym-330960)

<a id="sym-330962"></a>

## cst_find_u2sampa

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 44 · function

```
int cst_find_u2sampa(char * ord)
```

AST · строки 44–53

```
46 Объявляет — int i;
49 Цикл — for (i=0; i<num_unicode_sampa_mapping; i++)
50   Если (cst_streq(ord,unicode_sampa_mapping[i][0]))
51     Возвращает i
52 Возвращает -1
```

<a id="sym-330963"></a>

## cst_utf8_as_hex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 55 · function

```
int cst_utf8_as_hex(const char * in,char * out)
```

AST · строки 55–71

```
57 Объявляет — int o;
59 Записывает в o значение cst_utf8_ord_string(in)
60 Если ((o > 96) && (o < 123))
62   Вызывает cst_sprintf(out,"let_%c",(unsigned char)o)
64 Иначе
64   Если ((o > 64) && (o < 91))
66     Вызывает cst_sprintf(out,"let_%c",(unsigned char)o+32)
68   Иначе
69     Вызывает cst_sprintf(out,"u%04Xp",o)
70 Возвращает o
```

<a id="sym-330964"></a>

## cmu_grapheme_lex_lts_function

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 73 · function

```
cst_val * cmu_grapheme_lex_lts_function(const struct lexicon_struct * l,const char * word,const char * pos,const cst_features * feats)
```

AST · строки 73–115

```
77 Объявляет — cst_val *phones = 0;
78 Объявляет — cst_val *utflets = 0;
79 Объявляет — const cst_val *v;
80 Объявляет — char ord[10];
81 Объявляет — int i,phindex;
84 Записывает в utflets значение cst_utf8_explode(word)
86 Цикл — for (v=utflets; v; v=val_cdr(v))
90   Вызывает cst_utf8_as_hex(val_string(val_car(v)),ord)
91   Записывает в phindex значение cst_find_u2sampa(ord)
92   Ветка препроцессора — #if 0
93     Вызывает printf("awb_debug lookup sampa %s %s\n",val_string(val_car(v)),ord)
94     Если (phindex < 0)
95       Вызывает printf("awb_debug no sampa %s %s\n",val_string(val_car(v)),ord)
97   Цикл — for (i=4; (phindex>=0) && (i>0); i--)
99     Если (unicode_sampa_mapping[phindex][i])
100       Записывает в phones значение cons_val(string_val(unicode_sampa_mapping[phindex][i]), phones)
105 Записывает в phones значение val_reverse(phones)
106 Ветка препроцессора — #if 0
107   Вызывает printf("cmu_grapheme_lex.c: word \"%s\" ",word)
108   Вызывает val_print(stdout,phones)
109   Вызывает printf("\n")
112 Вызывает delete_val(utflets)
114 Возвращает phones
```

<a id="sym-330965"></a>

## cmu_grapheme_postlex

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 117 · function

```
cst_utterance * cmu_grapheme_postlex(cst_utterance * u)
```

AST · строки 117–120

```
119 Возвращает u
```

<a id="sym-330966"></a>

## cmu_grapheme_is_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 122 · function

```
int cmu_grapheme_is_vowel(const char * p)
```

AST · строки 122–130

```
126 Если (strchr("aeiouAEIOU",p[0]) == NULL)
127   Возвращает FALSE
128 Иначе
129   Возвращает TRUE
```

<a id="sym-330967"></a>

## cmu_grapheme_contains_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 132 · function

```
int cmu_grapheme_contains_vowel(const cst_val * r)
```

AST · строки 132–143

```
134 Объявляет — const cst_val *x;
136 Цикл — for (x=r; x; x=val_cdr(x))
138   Если (cmu_grapheme_is_vowel(val_string(val_car(x))))
139     Возвращает TRUE
142 Возвращает FALSE
```

<a id="sym-330968"></a>

## cmu_grapheme_has_vowel_in_syl

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 145 · function

```
int cmu_grapheme_has_vowel_in_syl(const cst_item * i)
```

AST · строки 145–153

```
147 Объявляет — const cst_item *n;
149 Цикл — for (n=i; n; n=item_prev(n))
150   Если (cmu_grapheme_is_vowel(ffeature_string(n,"name")))
151     Возвращает TRUE
152 Возвращает FALSE
```

<a id="sym-330969"></a>

## cmu_grapheme_syl_boundary

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 155 · function

```
int cmu_grapheme_syl_boundary(const cst_item * i,const cst_val * rest)
```

AST с фрагментами · строки 155–185

```
157 Если (!rest)
158   Возвращает TRUE
159 Иначе
159   Если (!cmu_grapheme_contains_vowel(rest))
160     Возвращает FALSE
161   Иначе
161     Если (!cmu_grapheme_has_vowel_in_syl(i))
162       Возвращает FALSE
163 Ветка препроцессора — #if 0
164   Объявляет — else if (rest && val_cdr(rest) && cst_streq("n",val_string(val_car(rest))) && !cmu_grapheme_is_vowel(val_string(val_car(rest))))
167   Возвращает FALSE
168   Объявляет — else if (rest && val_cdr(rest) && cmu_grapheme_is_vowel(ffeature_string(i,"name")) && !cmu_grapheme_is_vowel(val_string(val_car(rest))) && !cmu_grapheme_is_vowel(val_string(val_car(val_cdr(rest)))))
172   Возвращает FALSE
173   Объявляет — else if (rest && val_cdr(rest) && val_cdr(val_cdr(rest)) && !cmu_grapheme_is_vowel(val_string(val_car(rest))) && !cmu_grapheme_is_vowel(val_string(val_car(val_cdr(rest)))) && !cmu_grapheme_is_vowel(val_string(val_car(val_cdr(val_cdr(rest))))))
177   Возвращает FALSE
178   Объявляет — else if (rest && val_cdr(rest) && (cst_streq(val_string(val_car(rest)), val_string(val_car(val_cdr(rest))))))
181   Возвращает FALSE
183 Объявляет — else return TRUE;
```

<a id="sym-330970"></a>

## cmu_grapheme_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.c, строка 189 · function

```
cst_lexicon * cmu_grapheme_lex_init(void)
```

AST · строки 189–207

```
193 Объявляет — cst_lexicon *l;
195 Если (cmu_grapheme_lex.lts_function)
196   Возвращает &cmu_grapheme_lex
198 Записывает в l значение &cmu_grapheme_lex
199 Записывает в l->name значение cst_strdup("cmu_grapheme_lex")
201 Записывает в l->lts_function значение cmu_grapheme_lex_lts_function
202 Записывает в l->syl_boundary значение cmu_grapheme_syl_boundary
203 Записывает в l->postlex значение cmu_grapheme_postlex
205 Возвращает l
```

<a id="sym-330971"></a>

## cmu_grapheme_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_grapheme_lex/cmu_grapheme_lex.h, строка 44 · prototype

```
cst_lexicon * cmu_grapheme_lex_init(void)
```

[Разбор связанной реализации](symbols-0331.md#sym-330970)

<a id="sym-330972"></a>

## us_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 89 · prototype

```
cst_val * us_tokentowords(cst_item * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-330973"></a>

## cmu_indic_tokentowords_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 94 · prototype

```
cst_val * cmu_indic_tokentowords_one(cst_item * token,const char * name)
```

[Разбор связанной реализации](symbols-0331.md#sym-330992)

<a id="sym-330974"></a>

## cmu_indic_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 95 · function

```
cst_val * cmu_indic_tokentowords(cst_item * token)
```

AST · строки 95–97

```
96 Возвращает cmu_indic_tokentowords_one(token, item_feat_string(token, "name"))
```

<a id="sym-330975"></a>

## ts_utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 120 · prototype

```
int ts_utf8_sequence_length(char c0)
```

Реализация для этой записи пока не установлена.

<a id="sym-330976"></a>

## ts_utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 129 · prototype

```
int ts_utf8_sequence_length(char c0)
```

Реализация для этой записи пока не установлена.

<a id="sym-330977"></a>

## indic_digit_to_offset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 138 · function

```
int indic_digit_to_offset(const char * ind_digit)
```

AST · строки 138–179

```
143 Объявляет — int output=-1;
144 Объявляет — int i;
145 Объявляет — int offset=-1;
147 Записывает в i значение cst_utf8_ord_string(ind_digit)
149 Если ((i >= 0x0030) && (i <= 0x0039))
150   Записывает в offset значение 0x0030
151 Если ((i >= 0x0966) && (i <= 0x096F))
152   Записывает в offset значение 0x0966
153 Если ((i >= 0x09E6) && (i <= 0x09EF))
154   Записывает в offset значение 0x09E6
155 Если ((i >= 0x0A66) && (i <= 0x0A6F))
156   Записывает в offset значение 0x0A66
157 Если ((i >= 0x0AE6) && (i <= 0x0AEF))
158   Записывает в offset значение 0x0AE6
159 Если ((i >= 0x0B66) && (i <= 0x0B6F))
160   Записывает в offset значение 0x0B66
161 Если ((i >= 0x0BE6) && (i <= 0x0BEF))
162   Записывает в offset значение 0x0BE6
163 Если ((i >= 0x0C66) && (i <= 0x0C6F))
164   Записывает в offset значение 0x0C66
165 Если ((i >= 0x0CE6) && (i <= 0x0CEF))
166   Записывает в offset значение 0x0CE6
167 Если ((i >= 0x0D66) && (i <= 0x0D6F))
168   Записывает в offset значение 0x0D66
170 Если (offset == -1)
173   Возвращает -1
176 Записывает в output значение i - offset
178 Возвращает output
```

<a id="sym-330978"></a>

## indic_number_digit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 181 · function

```
cst_val * indic_number_digit(const char * digit,const indic_num_table * t)
```

AST · строки 181–198

```
183 Объявляет — int i;
185 Если ((digit == NULL) || (t == NULL))
186   Возвращает NULL
188 Записывает в i значение indic_digit_to_offset(digit)
190 Если (i == -1)
192   Вызывает printf("Error in getting int from digit %s\n", digit)
193   Возвращает NULL
197 Возвращает cons_val(string_val(num_table_digit(t,i,1)),NULL)
```

<a id="sym-330979"></a>

## indic_number_two_digit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 200 · function

```
cst_val * indic_number_two_digit(const char * digit1,const char * digit2,const indic_num_table * t)
```

AST · строки 200–240

```
204 Объявляет — int i,j;
205 Объявляет — cst_val *r = NULL;
207 Если ((digit1 == NULL) || (digit2 == NULL) || (t == NULL))
208   Возвращает NULL
210 Записывает в i значение indic_digit_to_offset(digit1)
212 Записывает в j значение indic_digit_to_offset(digit2)
214 Если (i == -1)
216   Вызывает printf("Error in getting int from digit %s\n", digit1)
217   Возвращает NULL
220 Если (j == -1)
222   Вызывает printf("Error in getting int from digit %s\n", digit2)
223   Возвращает NULL
226 Если (i == 0)
228   Вызывает printf("Single digit erroneously processed as double digit %s\n", digit2)
229   Возвращает cons_val(string_val(num_table_digit(t,i,1)),NULL)
234 Если (num_table_two_digit(t,10*(i-1)+j,3) != NULL)
235   Записывает в r значение cons_val(string_val(num_table_two_digit(t,10*(i-1)+j,3)),r)
236 Если (num_table_two_digit(t,10*(i-1)+j,2) != NULL)
237   Записывает в r значение cons_val(string_val(num_table_two_digit(t,10*(i-1)+j,2)),r)
239 Возвращает r
```

<a id="sym-330980"></a>

## indic_number_lang

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 242 · function

```
cst_val * indic_number_lang(const indic_num_table * num_table)
```

Возвращает результат string_val с аргументами num_table->lang. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает string_val(num_table->lang)
```

<a id="sym-330981"></a>

## indic_number_hundred

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 246 · function

```
cst_val * indic_number_hundred(const indic_num_table * num_table)
```

Возвращает результат string_val с аргументами num_table->hundred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает string_val(num_table->hundred)
```

<a id="sym-330982"></a>

## indic_number_thousand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 250 · function

```
cst_val * indic_number_thousand(const indic_num_table * num_table)
```

Возвращает результат string_val с аргументами num_table->thousand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает string_val(num_table->thousand)
```

<a id="sym-330983"></a>

## indic_number_lakh

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 254 · function

```
cst_val * indic_number_lakh(const indic_num_table * num_table)
```

Возвращает результат string_val с аргументами num_table->lakh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает string_val(num_table->lakh)
```

<a id="sym-330984"></a>

## indic_number_crore

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 258 · function

```
cst_val * indic_number_crore(const indic_num_table * num_table)
```

Возвращает результат string_val с аргументами num_table->crore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает string_val(num_table->crore)
```

<a id="sym-330985"></a>

## indic_number_point

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 262 · function

```
cst_val * indic_number_point(const indic_num_table * num_table)
```

AST · строки 262–269

```
264 Если (num_table->point)
265   Возвращает string_val(num_table->point)
266 Иначе
268   Возвращает string_val("point")
```

<a id="sym-330986"></a>

## indic_number

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 271 · function

```
cst_val * indic_number(const cst_val * number,const indic_num_table * num_table)
```

AST · строки 271–377

```
274 Объявляет — cst_val *r = NULL;
277 Ветка препроцессора — #if 0
278   Вызывает printf("awb_debug enter indic num ")
279   Вызывает val_print(stdout,number)
279   Вызывает printf("\n")
283 Если (number == NULL)
284   Записывает в r значение NULL
286 Иначе
286   Если ((indic_digit_to_offset(val_string(val_car(number))) == 0) && (val_length(number) == 2))
290     Если (indic_digit_to_offset(val_string(val_car(val_cdr(number)))) != 0)
292       Записывает в r значение indic_number_digit(val_string(val_car(val_cdr(number))),num_table)
294     Иначе
300   Иначе
300     Если ((indic_digit_to_offset(val_string(val_car(number))) == 0) && (val_cdr(number) != NULL))
304       Записывает в r значение indic_number(val_cdr(number),num_table)
306     Иначе
306       Если (val_length(number) == 1)
308         Записывает в r значение indic_number_digit(val_string(val_car(number)),num_table)
310       Иначе
310         Если (val_length(number) == 2)
312           Записывает в r значение indic_number_two_digit(val_string(val_car(number)), val_string(val_car(val_cdr(number))), num_table)
316         Иначе
316           Если (val_length(number) == 3)
318             Если ((!cst_streq(val_string(indic_number_lang(num_table)),"mar")) || indic_digit_to_offset(val_string(val_car(val_cdr(number)))) || indic_digit_to_offset(val_string(val_car(val_cdr(val_cdr(number))))))
321               Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), cons_val(indic_number_hundred(num_table), indic_number(val_cdr(number),num_table)))
324             Иначе
325               Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), cons_val(string_val("शंभर"), indic_number(val_cdr(number),num_table)))
328           Иначе
328             Если (val_length(number) == 4)
330               Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), cons_val(indic_number_thousand(num_table), indic_number(val_cdr(number),num_table)))
334             Иначе
334               Если (val_length(number) == 5)
336                 Записывает в r значение val_append(indic_number_two_digit(val_string(val_car(number)), val_string(val_car(val_cdr(number))), num_table), cons_val(indic_number_thousand(num_table), indic_number(val_cdr(val_cdr(number)),num_table)))
342               Иначе
342                 Если (val_length(number) == 6)
344                   Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), cons_val(indic_number_lakh(num_table), indic_number(val_cdr(number),num_table)))
348                 Иначе
348                   Если (val_length(number) == 7)
350                     Записывает в r значение val_append(indic_number_two_digit(val_string(val_car(number)), val_string(val_car(val_cdr(number))), num_table), cons_val(indic_number_lakh(num_table), indic_number(val_cdr(val_cdr(number)),num_table)))
356                   Иначе
356                     Если (val_length(number) == 8)
358                       Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), cons_val(indic_number_crore(num_table), indic_number(val_cdr(number),num_table)))
362                     Иначе
362                       Если (val_length(number) == 9)
364                         Записывает в r значение val_append(indic_number_two_digit(val_string(val_car(number)), val_string(val_car(val_cdr(number))), num_table), cons_val(indic_number_crore(num_table), indic_number(val_cdr(val_cdr(number)),num_table)))
371 Ветка препроцессора — #if 0
372   Вызывает printf("awb_debug end of indic num ")
373   Вызывает val_print(stdout,r)
373   Вызывает printf("\n")
376 Возвращает r
```

<a id="sym-330987"></a>

## indic_number_indiv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 379 · function

```
cst_val * indic_number_indiv(const cst_val * number,const indic_num_table * num_table)
```

AST · строки 379–394

```
382 Объявляет — cst_val *r = NULL;
385 Если (number == NULL)
386   Записывает в r значение NULL
387 Иначе
389   Записывает в r значение val_append(indic_number_digit(val_string(val_car(number)),num_table), indic_number_indiv(val_cdr(number),num_table))
393 Возвращает r
```

<a id="sym-330988"></a>

## indic_nump

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 433 · function

```
int indic_nump(const char * number)
```

AST · строки 433–470

```
436 Если (!number[0])
437   Возвращает FALSE
440 Если (number[0] == ',')
441   Возвращает indic_nump(&number[1])
446 Объявляет — cst_val *p;
447 Объявляет — const cst_val *q;
448 Объявляет — int flag = TRUE;
449 Объявляет — int fflag;
450 Объявляет — int ffflag = FALSE;
452 Записывает в p значение cst_utf8_explode(number)
453 Цикл — for (q=p; q && (flag==TRUE); q=val_cdr(q))
455   Записывает в fflag значение FALSE
456   Если (indic_digit_to_offset(val_string(val_car(q))) != -1)
458     Записывает в fflag значение TRUE
459     Записывает в ffflag значение TRUE
462   Иначе
462     Если (cst_streq(val_string(val_car(q)),","))
463       Записывает в fflag значение TRUE
464   Записывает в flag значение fflag
466 Вызывает delete_val(p)
466 Записывает в p значение NULL
468 Возвращает flag+ffflag
```

<a id="sym-330989"></a>

## indic_hyphenated

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 472 · function

```
int indic_hyphenated(const char * number)
```

AST · строки 472–480

```
476 Объявляет — int flag = 0;
477 Если ((number[0] == '-') || (number[0] == '/') || (number[0] == '.'))
478   Записывает в flag значение indic_nump(&number[1])
479 Возвращает flag
```

<a id="sym-330990"></a>

## indic_text_splitable

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 482 · function

```
int indic_text_splitable(const char * s,int i,int len1)
```

AST · строки 482–508

```
487 Объявляет — char *ccc, *ddd;
488 Объявляет — int len2;
490 Объявляет — int flag;
492 Записывает в ccc значение cst_strdup(&s[i])
493 Записывает в ddd значение cst_strdup(&s[i+len1])
495 Записывает в len2 значение ts_utf8_sequence_length(ddd[0])
497 Записывает в ccc[len1] значение '\0'
498 Записывает в ddd[len2] значение '\0'
501 Записывает в flag значение (indic_digit_to_offset(ccc) == -1)? !(indic_digit_to_offset(ddd) == -1): (indic_digit_to_offset(ddd) == -1)
504 Вызывает cst_free(ccc)
505 Вызывает cst_free(ddd)
507 Возвращает flag
```

<a id="sym-330991"></a>

## indic_num_normalize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 513 · function

```
cst_val * indic_num_normalize(const char * number,const indic_num_table * num_table)
```

AST · строки 513–529

```
517 Объявляет — cst_val *p, *np;
518 Объявляет — const cst_val *q;
520 Записывает в p значение cst_utf8_explode(number)
521 Записывает в np значение NULL
522 Цикл — for (q=p; q; q=val_cdr(q))
524   Если (!cst_streq(val_string(val_car(q)),","))
525     Записывает в np значение cons_val(string_val(val_string(val_car(q))),np)
527 Вызывает delete_val(p)
528 Возвращает val_reverse(np)
```

<a id="sym-330992"></a>

## cmu_indic_tokentowords_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 531 · function

```
cst_val * cmu_indic_tokentowords_one(cst_item * token,const char * name)
```

AST · строки 531–661

```
534 Объявляет — cst_val *r, *p;
535 Объявляет — const indic_num_table *num_table;
536 Объявляет — const char *variant;
537 Объявляет — cst_utterance *utt;
540 Записывает в r значение NULL
542 Если (item_feat_present(token,"phones"))
543   Возвращает cons_val(string_val(name),NULL)
545 Ветка препроцессора — #if 0
546   Если (item_feat_present(token,"nsw"))
547     Записывает в nsw значение item_feat_string(token,"nsw")
549   Записывает в utt значение item_utt(token)
550   Записывает в lex значение val_lexicon(feat_val(utt->features,"lexicon"))
552 Записывает в utt значение item_utt(token)
553 Записывает в variant значение get_param_string(utt->features, "variant", "none")
554 Если (cst_streq(variant,"hin"))
555   Записывает в num_table значение &hin_num_table
556 Иначе
556   Если (cst_streq(variant,"guj"))
557     Записывает в num_table значение &guj_num_table
558   Иначе
558     Если (cst_streq(variant,"kan"))
559       Записывает в num_table значение &kan_num_table
560     Иначе
560       Если (cst_streq(variant,"mar"))
561         Записывает в num_table значение &mar_num_table
562       Иначе
562         Если (cst_streq(variant,"nep"))
563           Записывает в num_table значение &hin_num_table
564         Иначе
564           Если (cst_streq(variant, "pan"))
565             Записывает в num_table значение &pan_num_table
566           Иначе
566             Если (cst_streq(variant, "san"))
567               Записывает в num_table значение &san_num_table
568             Иначе
568               Если (cst_streq(variant,"tam"))
569                 Записывает в num_table значение &tam_num_table
570               Иначе
570                 Если (cst_streq(variant,"tel"))
571                   Записывает в num_table значение &tel_num_table
572                 Иначе
573                   Записывает в num_table значение &eng_num_table
578 Если (cst_regex_match(cst_rx_indic_eng_number,name))
581   Записывает в p значение indic_num_normalize(name,num_table)
582   Если (val_length(p) <= 9)
584     Записывает в r значение indic_number(p, num_table)
585   Иначе
586     Записывает в r значение indic_number_indiv(p,num_table)
587   Вызывает delete_val(p)
589 Иначе
589   Если (indic_nump(name))
592     Если (indic_nump(name) == 2)
595       Записывает в p значение indic_num_normalize(name,num_table)
596       Если (val_length(p) <= 9)
597         Записывает в r значение indic_number(p, num_table)
598       Иначе
599         Записывает в r значение indic_number_indiv(p,num_table)
600       Вызывает delete_val(p)
602     Иначе
602       Если (indic_nump(name) == 1)
604         Объявляет — int len = 1;
605         Объявляет — int i = 0;
606         Объявляет — char c0;
607         Объявляет — char *aaa;
608         Объявляет — char *bbb;
609         Цикл с условием — while(name[i] != '\0')
612           Записывает в c0 значение name[i]
613           Записывает в len значение ts_utf8_sequence_length(c0)
615           Если (name[i+len] == ',')
618             Обновляет i операцией += с len
619             Записывает в c0 значение name[i]
620             Записывает в len значение ts_utf8_sequence_length(c0)
621             Обновляет i операцией += с len
622             Переходит к следующей итерации — continue;
625           Если (indic_text_splitable(name, i, len))
626             Выходит из ближайшего цикла или switch — break;
627           Обновляет i операцией += с len
629         Записывает в aaa значение cst_strdup(name)
630         Записывает в aaa[i+len] значение '\0'
631         Записывает в bbb значение cst_strdup(&name[i+len])
632         Записывает в r значение val_append(cmu_indic_tokentowords_one(token, aaa), cmu_indic_tokentowords_one(token, bbb))
634         Вызывает cst_free(aaa)
635         Вызывает cst_free(bbb)
638   Иначе
638     Если (indic_hyphenated(name))
640       Объявляет — char *aaa;
641       Записывает в aaa значение cst_strdup(&name[1])
642       Если (name[0] == '.')
644         Записывает в r значение cons_val(indic_number_point(num_table), cmu_indic_tokentowords_one(token, aaa))
647       Иначе
648         Записывает в r значение cmu_indic_tokentowords_one(token, aaa)
649       Вызывает cst_free(aaa)
652     Иначе
652       Если (cst_regex_match(cst_rx_not_indic,name))
654         Записывает в r значение us_tokentowords(token)
655       Иначе
655         Если (cst_strlen(name) > 0)
656           Записывает в r значение cons_val(string_val(name),0)
657         Иначе
658           Записывает в r значение NULL
660 Возвращает r
```

<a id="sym-330993"></a>

## indic_utt_break

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 663 · function

```
int indic_utt_break(cst_tokenstream * ts,const char * token,cst_relation * tokens)
```

AST · строки 663–685

```
667 Объявляет — const char *postpunct = item_feat_string(relation_tail(tokens), "punc");
668 Объявляет — const char *ltoken = item_name(relation_tail(tokens));
670 Если (cst_strchr(ts->whitespace,'\n') != cst_strrchr(ts->whitespace,'\n'))
672   Возвращает TRUE
673 Иначе
673   Если ((cst_strlen(ltoken) >= 3) && (cst_streq(&ltoken[cst_strlen(ltoken)-3],"।")))
675     Возвращает TRUE
676   Иначе
676     Если (strchr(postpunct,':') || strchr(postpunct,'?') || strchr(postpunct,'|') || /* if ascii '|' gets used as dvngr '|' */ strchr(postpunct,'!'))
680       Возвращает TRUE
681     Иначе
681       Если (strchr(postpunct,'.'))
682         Возвращает TRUE
683       Иначе
684         Возвращает FALSE
```

<a id="sym-330994"></a>

## is_english

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 690 · function

```
const cst_val * is_english(const cst_item * p)
```

AST · строки 690–697

```
692 Если (p && cst_regex_match(cst_rx_not_indic, flite_ffeature_string(p,"name")))
694   Возвращает (cst_val *)&val_string_one
695 Иначе
696   Возвращает (cst_val *)&val_string_zero
```

<a id="sym-330995"></a>

## cmu_indic_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.c, строка 699 · function

```
void cmu_indic_lang_init(cst_voice * v)
```

AST · строки 699–743

```
702 Вызывает feat_set_string(v->features,"language","cmu_indic_lang")
705 Вызывает feat_set(v->features,"utt_break",breakfunc_val(&indic_utt_break))
708 Вызывает feat_set(v->features,"phoneset",phoneset_val(&cmu_indic_phoneset))
709 Вызывает feat_set_string(v->features,"silence",cmu_indic_phoneset.silence)
714 Вызывает feat_set_string(v->features,"text_whitespace", cst_ts_default_whitespacesymbols)
716 Вызывает feat_set_string(v->features,"text_prepunctuation", cst_ts_default_prepunctuationsymbols)
721 Вызывает feat_set_string(v->features,"text_postpunctuation", indic_postpunctuationsymbols)
723 Вызывает feat_set_string(v->features,"text_singlecharsymbols", cst_ts_default_singlecharsymbols)
727 Вызывает feat_set(v->features,"tokentowords_func",itemfunc_val(&cmu_indic_tokentowords))
731 Вызывает feat_set(v->features,"phrasing_cart",cart_val(&cmu_indic_phrasing_cart))
734 Вызывает feat_set_string(v->features,"no_intonation_accent_model","1")
737 Вызывает basic_ff_register(v->ffunctions)
740 Вызывает ff_register(v->ffunctions, "lisp_is_english", is_english)
742 Завершает вызов без значения
```

<a id="sym-330996"></a>

## cmu_indic_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lang/cmu_indic_lang.h, строка 50 · prototype

```
void cmu_indic_lang_init(cst_voice * v)
```

[Разбор связанной реализации](symbols-0331.md#sym-330995)

<a id="sym-330997"></a>

## utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 48 · prototype

```
int utf8_sequence_length(char c0)
```

Реализация для этой записи пока не установлена.

<a id="sym-330998"></a>

## replace_car

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 207 · function

```
void replace_car(const cst_val * it,const cst_val * newcar)
```

AST · строки 207–216

```
211 Объявляет — cst_val *tbd;
213 Записывает в tbd значение (cst_val *)val_car(it)
214 Вызывает set_car((cst_val *)it,newcar)
215 Вызывает delete_val(tbd)
```

<a id="sym-330999"></a>

## replace_cdr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 218 · function

```
void replace_cdr(const cst_val * it,const cst_val * newcdr)
```

AST · строки 218–228

```
222 Объявляет — cst_val *tbd;
224 Записывает в tbd значение (cst_val *)val_cdr(it)
225 Вызывает set_cdr((cst_val *)it,newcdr)
226 Вызывает set_cdr((cst_val *)tbd,NULL)
227 Вызывает delete_val(tbd)
```

<a id="sym-331000"></a>

## cmu_indic_is_vowel

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/lang/cmu_indic_lex/cmu_indic_lex.c, строка 230 · function

```
int cmu_indic_is_vowel(const char * p)
```

AST · строки 230–237

```
233 Если (strchr("aeiouAEIOU",p[0]) == NULL)
234   Возвращает FALSE
235 Иначе
236   Возвращает TRUE
```

