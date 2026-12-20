# Записи 141001–142000

[По модулям](README.md) · [Предыдущий том](symbols-0141.md) · [Следующий том](symbols-0143.md)

<a id="sym-141001"></a>

## UE::MultiUserServer::SPackageTransmissionTable::RestoreDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 60 · prototype

```
void UE::MultiUserServer::SPackageTransmissionTable::RestoreDefaultColumnVisibilities() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140990)

<a id="sym-141002"></a>

## UE::MultiUserServer::SPackageTransmissionTable::GetDefaultColumnVisibilities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 61 · prototype

```
TMap<FName,bool> UE::MultiUserServer::SPackageTransmissionTable::GetDefaultColumnVisibilities() const
```

[Разбор связанной реализации](symbols-0141.md#sym-140991)

<a id="sym-141003"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnPackageEntriesModified

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 63 · prototype

```
void UE::MultiUserServer::SPackageTransmissionTable::OnPackageEntriesModified(const TSet<FPackageTransmissionId> & Set) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140992)

<a id="sym-141004"></a>

## UE::MultiUserServer::SPackageTransmissionTable::OnPackageArrayChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTable.h, строка 64 · prototype

```
void UE::MultiUserServer::SPackageTransmissionTable::OnPackageArrayChanged(uint32 NumAdded) const
```

[Разбор связанной реализации](symbols-0141.md#sym-140993)

<a id="sym-141005"></a>

## UE::MultiUserServer::SPackageTransmissionTableFooter::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableFooter.cpp, строка 15 · function

```
void UE::MultiUserServer::SPackageTransmissionTableFooter::Construct(const FArguments & InArgs,TSharedRef<IPackageTransmissionEntrySource> InPackageEntrySource)
```

AST · строки 15–48

```
17 Записывает в PackageEntrySource значение MoveTemp(InPackageEntrySource)
18 Записывает в TotalUnfilteredNum значение InArgs._TotalUnfilteredNum
20 Если (!ensure(TotalUnfilteredNum.IsBound()))
22   Записывает в TotalUnfilteredNum значение TAttribute<uint32>::CreateLambda([this](){ return PackageEntrySource->GetEntries().Num(); })
25 Операция — ChildSlot [ SNew(SHorizontalBox) // Logs per page text +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::Format(LOCTEXT("DisplayPackagesFmt", "Displaying {0} of {1} packages"), PackageEntrySource->GetEntries().Num(), TotalUnfilteredNum.Get()); }) ] // Gap Filler +SHorizontalBox::Slot() .FillWidth(1.0) [ SNew(SSpacer) ] ]
```

<a id="sym-141006"></a>

## UE::MultiUserServer::SPackageTransmissionTableFooter::Construct::__anon03970fcd0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableFooter.cpp, строка 22 · function

```
UE::MultiUserServer::SPackageTransmissionTableFooter::Construct::__anon03970fcd0102()
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [this]
22 Возвращает PackageEntrySource->GetEntries().Num()
```

<a id="sym-141007"></a>

## UE::MultiUserServer::SPackageTransmissionTableFooter::Construct::__anon03970fcd0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableFooter.cpp, строка 36 · function

```
UE::MultiUserServer::SPackageTransmissionTableFooter::Construct::__anon03970fcd0202()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Возвращает FText::Format(LOCTEXT("DisplayPackagesFmt", "Displaying {0} of {1} packages"), PackageEntrySource->GetEntries().Num(), TotalUnfilteredNum.Get())
```

<a id="sym-141008"></a>

## UE::MultiUserServer::SPackageTransmissionTableFooter::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableFooter.h, строка 19 · function

```
UE::MultiUserServer::SPackageTransmissionTableFooter::DECLARE_DELEGATE_OneParam(FExtendContextMenu,FMenuBuilder &)
```

Границы Ctags · строки 19–22

```
22 Пустое тело функции.
```

<a id="sym-141009"></a>

## UE::MultiUserServer::SPackageTransmissionTableFooter::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableFooter.h, строка 23 · prototype

```
UE::MultiUserServer::SPackageTransmissionTableFooter::SLATE_EVENT(FExtendContextMenu,ExtendViewOptions)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-141010"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 39 · function

```
void UE::MultiUserServer::SPackageTransmissionTableRow::Construct(const FArguments & InArgs,TSharedPtr<FPackageTransmissionEntry> InPackageEntry,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedRef<FPackageTransmissionEntryTokenizer> InTokenizer)
```

AST · строки 39–49

```
41 Записывает в PackageEntry значение MoveTemp(InPackageEntry)
42 Записывает в Tokenizer значение MoveTemp(InTokenizer)
44 Записывает в HighlightText значение InArgs._HighlightText
45 Записывает в CanScrollToLogDelegate значение InArgs._CanScrollToLog
46 Записывает в ScrollToLogDelegate значение InArgs._ScrollToLog
48 Вызывает SMultiColumnTableRow<TSharedPtr<FPackageTransmissionEntry>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-141011"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST с фрагментами · строки 51–75

```
53 Если (ColumnName == TransmissionStateColumn)
55   Возвращает CreateTransmissionStateColumn()
58 Возвращает SNew(STextBlock) .HighlightText(HighlightText) .Text_Lambda([this, ColumnName]() { using FColumnWidgetFactoryFunc = FString(FPackageTransmissionEntryTokenizer::*)(const FPackageTransmissionEntry&) const; const TMap<FName, FColumnWidgetFactoryFunc> OverrideFactories = { { TimeColumn, &FPackageTransmissionEntryTokenizer::TokenizeTime }, { OriginColumn, &FPackageTransmissionEntryTokenizer::TokenizeOrigin }, { DestinationColumn, &FPackageTransmissionEntryTokenizer::TokenizeDestination }, { SizeColumn, &FPackageTransmissionEntryTokenizer::TokenizeSize }, { RevisionColumn, &FPackageTransmissionEntryTokenizer::TokenizeRevision }, { PackagePathColumn, &FPackageTransmissionEntryTokenizer::TokenizePackagePath }, { PackageNameColumn, &FPackageTransmissionEntryTokenizer::TokenizePackageName } }; return FText::FromString(Invoke(OverrideFactories[ColumnName], *Tokenizer, *PackageEntry)); })
```

<a id="sym-141012"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn::__anon66c112160102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 61 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn::__anon66c112160102()
```

Лямбда AST с фрагментами · строки 61–74

```
60 Захват лямбды — [this, ColumnName]
62 Операция — using FColumnWidgetFactoryFunc = FString(FPackageTransmissionEntryTokenizer::*)(const FPackageTransmissionEntry&) const;
63 Объявляет — const TMap<FName, FColumnWidgetFactoryFunc> OverrideFactories = { { TimeColumn, &FPackageTransmissionEntryTokenizer::TokenizeTime }, { OriginColumn, &FPackageTransmissionEntryTokenizer::TokenizeOrigin }, { DestinationColumn, &FPackageTransmissionEntryTokenizer::TokenizeDestination }, { SizeColumn, &FPackageTransmissionEntryTokenizer::TokenizeSize }, { RevisionColumn, &FPackageTransmissionEntryTokenizer::TokenizeRevision }, { PackagePathColumn, &FPackageTransmissionEntryTokenizer::TokenizePackagePath }, { PackageNameColumn, &FPackageTransmissionEntryTokenizer::TokenizePackageName } };
73 Возвращает FText::FromString(Invoke(OverrideFactories[ColumnName], *Tokenizer, *PackageEntry))
```

<a id="sym-141013"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionStateColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 78 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionStateColumn() const
```

AST · строки 78–102

```
80 Возвращает SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateTransmissionInProgressWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateTransmissionSuccessWidget() ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateTransmissionFailureWidget() ]
```

<a id="sym-141014"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 104 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget() const
```

AST · строки 104–119

```
106 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SThrobber) .Animate(SThrobber::VerticalAndOpacity) .Visibility_Lambda([this]() { return PackageEntry->TransmissionState == EPackageTransmissionState::InTransmission ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("Intransmission", "Transmitting...")) ]
```

<a id="sym-141015"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget::__anon66c112160202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 112 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget::__anon66c112160202()
```

Лямбда AST · строки 112–116

```
111 Захват лямбды — [this]
113 Возвращает PackageEntry->TransmissionState == EPackageTransmissionState::InTransmission ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-141016"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionSuccessWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 121 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionSuccessWidget() const
```

AST · строки 121–124

```
123 Возвращает SharedCreateTransmissionCompletedWidget(EPackageTransmissionState::ReceivedAndAccepted, FConcertServerStyle::Get().GetBrush("Concert.PackageTransmission.Success"))
```

<a id="sym-141017"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionFailureWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 126 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionFailureWidget() const
```

AST · строки 126–129

```
128 Возвращает SharedCreateTransmissionCompletedWidget(EPackageTransmissionState::Rejected, FConcertServerStyle::Get().GetBrush("Concert.PackageTransmission.Failure"))
```

<a id="sym-141018"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 131 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget(EPackageTransmissionState AllowedTransmissionState,const FSlateBrush * ImageBrush) const
```

AST · строки 131–166

```
133 Возвращает SNew(SButton) .ContentPadding(0.f) .IsEnabled_Lambda([this]() { return CanScrollToLog(); }) .OnPressed_Lambda([this]() { ScrollToLog(); }) .Visibility_Lambda([this, AllowedTransmissionState]() { return PackageEntry->TransmissionState == AllowedTransmissionState ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText_Lambda([this, AllowedTransmissionState]() { const FText BaseTooltip = PackageEntry->TransmissionState == AllowedTransmissionState ? LOCTEXT("PackageTransmission.Accepted", "Package received.") : LOCTEXT("PackageTransmission.Rejected", "Package was rejected by the server."); FText ErrorMessage; const bool bCanScroll = CanScrollToLog(ErrorMessage); return bCanScroll ? BaseTooltip : FText::Format(LOCTEXT("PackageTransmissionFmt", "Cannot scroll to log: {0}\n{1}"), ErrorMessage, BaseTooltip); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image(ImageBrush) ]
```

<a id="sym-141019"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 136 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160302()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает CanScrollToLog()
```

<a id="sym-141020"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 140 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160402()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [this]
141 Вызывает ScrollToLog()
```

<a id="sym-141021"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 144 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160502()
```

Лямбда AST · строки 144–148

```
143 Захват лямбды — [this, AllowedTransmissionState]
145 Возвращает PackageEntry->TransmissionState == AllowedTransmissionState ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-141022"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 150 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget::__anon66c112160602()
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [this, AllowedTransmissionState]
151 Объявляет — const FText BaseTooltip = PackageEntry->TransmissionState == AllowedTransmissionState ? LOCTEXT("PackageTransmission.Accepted", "Package received.") : LOCTEXT("PackageTransmission.Rejected", "Package was rejected by the server.");
155 Объявляет — FText ErrorMessage;
156 Объявляет — const bool bCanScroll = CanScrollToLog(ErrorMessage);
157 Возвращает bCanScroll ? BaseTooltip : FText::Format(LOCTEXT("PackageTransmissionFmt", "Cannot scroll to log: {0}\n{1}"), ErrorMessage, BaseTooltip)
```

<a id="sym-141023"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 168 · function

```
bool UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog(FText & ErrorMessage) const
```

AST · строки 168–174

```
170 Возвращает PackageEntry->MessageId && CanScrollToLogDelegate.Execute(*PackageEntry->MessageId, [this](const FConcertLogEntry& Entry) { return SharedFilterLogEntry(Entry); }, ErrorMessage)
```

<a id="sym-141024"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog::__anon66c112160702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 171 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog::__anon66c112160702(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Возвращает SharedFilterLogEntry(Entry)
```

<a id="sym-141025"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 176 · function

```
void UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog() const
```

AST · строки 176–182

```
178 Вызывает ScrollToLogDelegate.Execute(*PackageEntry->MessageId, [this](const FConcertLogEntry& Entry) { return SharedFilterLogEntry(Entry); })
```

<a id="sym-141026"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog::__anon66c112160802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 179 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog::__anon66c112160802(const FConcertLogEntry& Entry)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [this]
180 Возвращает SharedFilterLogEntry(Entry)
```

<a id="sym-141027"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedFilterLogEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.cpp, строка 184 · function

```
bool UE::MultiUserServer::SPackageTransmissionTableRow::SharedFilterLogEntry(const FConcertLogEntry & Entry) const
```

Результат определяет оператор == для левого операнда Entry.Log.MessageAction и правого операнда EConcertLogMessageAction::Process.

AST · строки 184–187

```
186 Возвращает Entry.Log.MessageAction == EConcertLogMessageAction::Process
```

<a id="sym-141028"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 37 · function

```
UE::MultiUserServer::SPackageTransmissionTableRow::SLATE_BEGIN_ARGS(SPackageTransmissionTableRow)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-141029"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SLATE_ATTRIBUTE

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 39 · prototype

```
UE::MultiUserServer::SPackageTransmissionTableRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-141030"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 47 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0142.md#sym-141011)

Комментарий исходника

```
~ Begin SMultiColumnTableRow Interface
```

<a id="sym-141031"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionStateColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 59 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionStateColumn() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141013)

<a id="sym-141032"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 61 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionInProgressWidget() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141014)

<a id="sym-141033"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionSuccessWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 62 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionSuccessWidget() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141016)

<a id="sym-141034"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionFailureWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 63 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::CreateTransmissionFailureWidget() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141017)

<a id="sym-141035"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 64 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionTableRow::SharedCreateTransmissionCompletedWidget(EPackageTransmissionState AllowedTransmissionState,const FSlateBrush * ImageBrush) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141018)

<a id="sym-141036"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 66 · function

```
bool UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog() const
```

AST · строки 66–66

```
66 Объявляет — FText Dummy;
66 Возвращает CanScrollToLog(Dummy)
```

<a id="sym-141037"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 67 · prototype

```
bool UE::MultiUserServer::SPackageTransmissionTableRow::CanScrollToLog(FText & ErrorMessage) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141023)

<a id="sym-141038"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 68 · prototype

```
void UE::MultiUserServer::SPackageTransmissionTableRow::ScrollToLog() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141025)

<a id="sym-141039"></a>

## UE::MultiUserServer::SPackageTransmissionTableRow::SharedFilterLogEntry

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionTableRow.h, строка 69 · prototype

```
bool UE::MultiUserServer::SPackageTransmissionTableRow::SharedFilterLogEntry(const FConcertLogEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141027)

<a id="sym-141040"></a>

## UE::MultiUserServer::SPackageTransmissionView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.cpp, строка 16 · function

```
void UE::MultiUserServer::SPackageTransmissionView::Construct(const FArguments & InArgs,TSharedRef<IPackageTransmissionEntrySource> InPackageEntrySource,TSharedRef<FPackageTransmissionEntryTokenizer> InTokenizer)
```

AST · строки 16–55

```
18 Записывает в PackageEntrySource значение MoveTemp(InPackageEntrySource)
19 Записывает в RootFilter значение MakeFilter(InTokenizer)
20 Записывает в FilteredModel значение MakeShared<FFilteredPackageTransmissionModel>(PackageEntrySource.ToSharedRef(), RootFilter.ToSharedRef())
22 Объявляет — const TSharedRef<SPackageTransmissionTable> Table = SNew(SPackageTransmissionTable, FilteredModel.ToSharedRef(), InTokenizer) .HighlightText_Lambda([this](){ return RootFilter->GetTextSearchFilter()->GetSearchText(); }) .CanScrollToLog(InArgs._CanScrollToLog) .ScrollToLog(InArgs._ScrollToLog) .TotalUnfilteredNum_Lambda([this](){ return PackageEntrySource->GetEntries().Num(); });
28 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f))) .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ RootFilter->BuildFilterWidgets ( FFilterWidgetArgs().RightOfSearchBar ( Table->CreateViewOptionsButton() ) ) ] +SVerticalBox::Slot() [ Table ] ] ]
```

<a id="sym-141041"></a>

## UE::MultiUserServer::SPackageTransmissionView::Construct::__anondbc9d0f10102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.cpp, строка 23 · function

```
UE::MultiUserServer::SPackageTransmissionView::Construct::__anondbc9d0f10102()
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [this]
23 Возвращает RootFilter->GetTextSearchFilter()->GetSearchText()
```

<a id="sym-141042"></a>

## UE::MultiUserServer::SPackageTransmissionView::Construct::__anondbc9d0f10202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.cpp, строка 26 · function

```
UE::MultiUserServer::SPackageTransmissionView::Construct::__anondbc9d0f10202()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает PackageEntrySource->GetEntries().Num()
```

<a id="sym-141043"></a>

## UE::MultiUserServer::SPackageTransmissionView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.h, строка 22 · function

```
UE::MultiUserServer::SPackageTransmissionView::SLATE_BEGIN_ARGS(SPackageTransmissionView)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-141044"></a>

## UE::MultiUserServer::SPackageTransmissionView::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.h, строка 24 · prototype

```
UE::MultiUserServer::SPackageTransmissionView::SLATE_EVENT(FCanScrollToLog,CanScrollToLog)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-141045"></a>

## UE::MultiUserServer::SPackageTransmissionView::CreateOptionsButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.h, строка 40 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionView::CreateOptionsButton()
```

Реализация для этой записи пока не установлена.

<a id="sym-141046"></a>

## UE::MultiUserServer::SPackageTransmissionView::CreateOptionsButtonMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/SPackageTransmissionView.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SPackageTransmissionView::CreateOptionsButtonMenu()
```

Реализация для этой записи пока не установлена.

<a id="sym-141047"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::FPackageTransmissionEntryTokenizer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 12 · function

```
UE::MultiUserServer::FPackageTransmissionEntryTokenizer::FPackageTransmissionEntryTokenizer(TSharedRef<FEndpointToUserNameCache> EndpointInfoGetter)
```

AST · строки 12–14

```
13 Инициализирует — : EndpointInfoGetter(MoveTemp(EndpointInfoGetter))
14 Пустое тело функции.
```

<a id="sym-141048"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 16 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeTime(const FPackageTransmissionEntry & Entry) const
```

AST · строки 16–20

```
18 Объявляет — const FDateTime LocalNow = FDateTime::Now();
19 Возвращает ConcertFrontendUtils::FormatTime(Entry.LocalStartTime, UMultiUserServerPackageTransmissionSettings::GetSettings()->TimestampTimeFormat, &LocalNow).ToString()
```

<a id="sym-141049"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeOrigin

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 22 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeOrigin(const FPackageTransmissionEntry & Entry) const
```

AST · строки 22–32

```
24 Выбор ветви — switch (Entry.SendDirection)
26   Ветка EPackageSendDirection::ClientToServer
26     Возвращает EndpointInfoGetter->GetEndpointDisplayString(Entry.ClientEndpointId)
27   Ветка EPackageSendDirection::ServerToClient
27     Возвращает TEXT("Server")
28   Ветка default
29     Вызывает checkNoEntry()
30     Возвращает TEXT("n/a")
```

<a id="sym-141050"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeDestination

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 34 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeDestination(const FPackageTransmissionEntry & Entry) const
```

AST · строки 34–44

```
36 Выбор ветви — switch (Entry.SendDirection)
38   Ветка EPackageSendDirection::ServerToClient
38     Возвращает EndpointInfoGetter->GetEndpointDisplayString(Entry.ClientEndpointId)
39   Ветка EPackageSendDirection::ClientToServer
39     Возвращает TEXT("Server")
40   Ветка default
41     Вызывает checkNoEntry()
42     Возвращает TEXT("n/a")
```

<a id="sym-141051"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 46 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeSize(const FPackageTransmissionEntry & Entry) const
```

AST · строки 46–50

```
48 Объявляет — const FNumericUnit<uint64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Entry.PackageNumBytes, EUnit::Bytes);
49 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-141052"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeRevision

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 52 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeRevision(const FPackageTransmissionEntry & Entry) const
```

Возвращает результат FString::FromInt с аргументами Entry.Revision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FString::FromInt(Entry.Revision)
```

<a id="sym-141053"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackagePath

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 57 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackagePath(const FPackageTransmissionEntry & Entry) const
```

Возвращает результат Entry.PackageInfo.PackageName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Entry.PackageInfo.PackageName.ToString()
```

<a id="sym-141054"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackageName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.cpp, строка 62 · function

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackageName(const FPackageTransmissionEntry & Entry) const
```

AST · строки 62–71

```
64 Объявляет — FString PackagePath = Entry.PackageInfo.PackageName.ToString();
65 Объявляет — int32 Index;
66 Если (PackagePath.FindLastChar(TEXT('/'), Index) && ensure(Index != PackagePath.Len() - 1))
68   Вызывает PackagePath.RightChopInline(Index + 1)
70 Возвращает PackagePath
```

<a id="sym-141055"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::FPackageTransmissionEntryTokenizer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 18 · prototype

```
UE::MultiUserServer::FPackageTransmissionEntryTokenizer::FPackageTransmissionEntryTokenizer(TSharedRef<FEndpointToUserNameCache> EndpointInfoGetter)
```

[Разбор связанной реализации](symbols-0142.md#sym-141047)

<a id="sym-141056"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeTime

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 20 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeTime(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141048)

<a id="sym-141057"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeOrigin

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 21 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeOrigin(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141049)

<a id="sym-141058"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeDestination

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 22 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeDestination(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141050)

<a id="sym-141059"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeSize

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 23 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeSize(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141051)

<a id="sym-141060"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeRevision

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 24 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizeRevision(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141052)

<a id="sym-141061"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackagePath

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 25 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackagePath(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141053)

<a id="sym-141062"></a>

## UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackageName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/PackageTransmission/Util/PackageTransmissionEntryTokenizer.h, строка 26 · prototype

```
FString UE::MultiUserServer::FPackageTransmissionEntryTokenizer::TokenizePackageName(const FPackageTransmissionEntry & Entry) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141054)

<a id="sym-141063"></a>

## UE::MultiUserServer::SConcertClientsTabView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 30 · function

```
void UE::MultiUserServer::SConcertClientsTabView::Construct(const FArguments & InArgs,FName InStatusBarID,TSharedRef<IConcertSyncServer> InServer,TSharedRef<FGlobalLogSource> InLogBuffer)
```

AST · строки 30–49

```
32 Записывает в Server значение MoveTemp(InServer)
33 Записывает в LogBuffer значение MoveTemp(InLogBuffer)
34 Записывает в ClientInfoCache значение MakeShared<FEndpointToUserNameCache>(Server->GetConcertServer())
35 Записывает в LogTokenizer значение MakeShared<FConcertLogTokenizer>(ClientInfoCache.ToSharedRef())
36 Записывает в PackageTransmissionModel значение MakeShared<FPackageTransmissionModel>(Server.ToSharedRef())
38 Вызывает SConcertTabViewWithManagerBase::Construct( SConcertTabViewWithManagerBase::FArguments() .ConstructUnderWindow(InArgs._ConstructUnderWindow) .ConstructUnderMajorTab(InArgs._ConstructUnderMajorTab) .CreateTabs(FCreateTabs::CreateLambda([this, &InArgs](const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout) { CreateTabs(InTabManager, InLayout, InArgs); })) .LayoutName("ConcertClientsTabView_v0.2"), InStatusBarID )
```

<a id="sym-141064"></a>

## UE::MultiUserServer::SConcertClientsTabView::Construct::__anon64fbfd0d0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 43 · function

```
UE::MultiUserServer::SConcertClientsTabView::Construct::__anon64fbfd0d0102(const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this, &InArgs]
44 Вызывает CreateTabs(InTabManager, InLayout, InArgs)
```

<a id="sym-141065"></a>

## UE::MultiUserServer::SConcertClientsTabView::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 51 · function

```
void UE::MultiUserServer::SConcertClientsTabView::ShowConnectedClients(const FGuid & SessionId) const
```

Передаёт управление ClientBrowser->ShowOnlyClientsFromSession с аргументами SessionId. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ClientBrowser->ShowOnlyClientsFromSession(SessionId)
```

<a id="sym-141066"></a>

## UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 56 · function

```
void UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab(const FGuid & ClientMessageNodeId) const
```

AST · строки 56–99

```
58 Объявляет — const FName TabId = *ClientMessageNodeId.ToString();
59 Если (const TSharedPtr<SDockTab> ExistingTab = GetTabManager()->FindExistingLiveTab(FTabId(TabId)))
61   Вызывает GetTabManager()->DrawAttention(ExistingTab.ToSharedRef())
63 Иначе
65   Объявляет — const TOptional<FConcertClientInfo> ClientInfo = ClientInfoCache->GetClientInfoFromNodeId(ClientMessageNodeId);
66   Объявляет — const TSharedRef<SDockTab> NewTab = SNew(SDockTab) .Label_Lambda([this, ClientMessageNodeId]() { const TOptional<FConcertClientInfo> ClientInfo = ClientInfoCache->GetClientInfoFromNodeId(ClientMessageNodeId); return ClientInfo ? FText::Format(LOCTEXT("ClientTabFmt", "{0} Log"), FText::FromString(ClientInfo->DisplayName)) : FText::FromString(ClientMessageNodeId.ToString(EGuidFormats::DigitsWithHyphens)); }) .ToolTipText(FText::Format(LOCTEXT("ClientTabTooltipFmt", "Logs all networked requests originating or going to client {0} (NodeId = {1})"), ClientInfo ? FText::FromString(ClientInfo->DisplayName) : FText::GetEmpty(), FText::FromString(ClientMessageNodeId.ToString()))) .TabRole(PanelTab) [ SNew(SConcertTransportLog, LogBuffer.ToSharedRef(), ClientInfoCache.ToSharedRef(), LogTokenizer.ToSharedRef()) .Filter(UE::MultiUserServer::MakeClientLogFilter(LogTokenizer.ToSharedRef(), ClientMessageNodeId, ClientInfoCache.ToSharedRef())) ];
81   Вызывает NewTab->SetTabIcon(FConcertServerStyle::Get().GetBrush(TEXT("Concert.Icon.LogSession")))
84   Если (IsGlobalLogOpen())
86     Объявляет — const FTabManager::FLiveTabSearch Search(GlobalLogTabId);
87     Вызывает GetTabManager()->InsertNewDocumentTab(TabId, Search, NewTab)
89   Иначе
91     Вызывает OpenGlobalLogTab()
93     Объявляет — const FTabManager::FLiveTabSearch Search(GlobalLogTabId);
94     Вызывает GetTabManager()->InsertNewDocumentTab(TabId, Search, NewTab)
96     Вызывает CloseGlobalLogTab()
```

<a id="sym-141067"></a>

## UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab::__anon64fbfd0d0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 68 · function

```
UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab::__anon64fbfd0d0202()
```

Лямбда AST · строки 68–73

```
67 Захват лямбды — [this, ClientMessageNodeId]
69 Объявляет — const TOptional<FConcertClientInfo> ClientInfo = ClientInfoCache->GetClientInfoFromNodeId(ClientMessageNodeId);
70 Возвращает ClientInfo ? FText::Format(LOCTEXT("ClientTabFmt", "{0} Log"), FText::FromString(ClientInfo->DisplayName)) : FText::FromString(ClientMessageNodeId.ToString(EGuidFormats::DigitsWithHyphens))
```

<a id="sym-141068"></a>

## UE::MultiUserServer::SConcertClientsTabView::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 101 · function

```
bool UE::MultiUserServer::SConcertClientsTabView::CanScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc,FText & ErrorMessage) const
```

AST · строки 101–117

```
104 Если (!GlobalTransportLog)
106   Возвращает false
109 Объявляет — const bool bCanScrollToLog = GlobalTransportLog->CanScrollToLog(MessageId, FilterFunc);
110 Если (!bCanScrollToLog)
112   Записывает в ErrorMessage значение LOCTEXT("ScrollToLog.LogNotAvailable", "The log is filtered out.")
113   Возвращает false
116 Возвращает true
```

<a id="sym-141069"></a>

## UE::MultiUserServer::SConcertClientsTabView::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 119 · function

```
void UE::MultiUserServer::SConcertClientsTabView::ScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

AST · строки 119–127

```
121 Вызывает OpenGlobalLogTab()
123 Если (ensureMsgf(GlobalTransportLog, TEXT("OpenGlobalLogTab failed to create the global log widget. Investigate.")))
125   Вызывает GlobalTransportLog->ScrollToLog(MessageId, FilterFunc)
```

<a id="sym-141070"></a>

## UE::MultiUserServer::SConcertClientsTabView::OpenGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 129 · function

```
void UE::MultiUserServer::SConcertClientsTabView::OpenGlobalLogTab() const
```

AST · строки 129–132

```
131 Вызывает GetTabManager()->TryInvokeTab(GlobalLogTabId)
```

<a id="sym-141071"></a>

## UE::MultiUserServer::SConcertClientsTabView::CloseGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 134 · function

```
void UE::MultiUserServer::SConcertClientsTabView::CloseGlobalLogTab() const
```

AST · строки 134–140

```
136 Если (const TSharedPtr<SDockTab> GlobalLogTab = GetGlobalLogTab())
138   Вызывает GlobalLogTab->RequestCloseTab()
```

<a id="sym-141072"></a>

## UE::MultiUserServer::SConcertClientsTabView::IsGlobalLogOpen

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 142 · function

```
bool UE::MultiUserServer::SConcertClientsTabView::IsGlobalLogOpen() const
```

AST · строки 142–145

```
144 Возвращает GetGlobalLogTab().IsValid()
```

<a id="sym-141073"></a>

## UE::MultiUserServer::SConcertClientsTabView::GetGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 147 · function

```
TSharedPtr<SDockTab> UE::MultiUserServer::SConcertClientsTabView::GetGlobalLogTab() const
```

AST · строки 147–150

```
149 Возвращает GetTabManager()->FindExistingLiveTab(GlobalLogTabId)
```

<a id="sym-141074"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 152 · function

```
void UE::MultiUserServer::SConcertClientsTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

AST · строки 152–204

```
154 Объявляет — const TSharedRef<FWorkspaceItem> WorkspaceItem = InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("ClientBrowser", "Client Browser"));
156 Записывает в MainPackageTransmissionTab значение MakeShared<FPackageTransmissionTabController>( PackageTransmissionTabId, InTabManager, WorkspaceItem, PackageTransmissionModel.ToSharedRef(), ClientInfoCache.ToSharedRef(), FCanScrollToLog::CreateSP(this, &SConcertClientsTabView::CanScrollToLog), FScrollToLog::CreateSP(this, &SConcertClientsTabView::ScrollToLog) )
165 Вызывает InTabManager->RegisterTabSpawner(ClientBrowserTabId, FOnSpawnTab::CreateSP(this, &SConcertClientsTabView::SpawnClientBrowserTab)) .SetDisplayName(LOCTEXT("ClientBrowserTabLabel", "Clients")) .SetGroup(WorkspaceItem) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.Client")))
169 Вызывает InTabManager->RegisterTabSpawner(GlobalLogTabId, FOnSpawnTab::CreateSP(this, &SConcertClientsTabView::SpawnGlobalLogTab)) .SetDisplayName(LOCTEXT("ServerLogTabLabel", "Server Log")) .SetGroup(WorkspaceItem) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.LogServer")))
174 Вызывает InLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->AddTab(ClientBrowserTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(PackageTransmissionTabId, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(GlobalLogTabId, ETabState::OpenedTab) ) )
```

<a id="sym-141075"></a>

## UE::MultiUserServer::SConcertClientsTabView::SpawnClientBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 206 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertClientsTabView::SpawnClientBrowserTab(const FSpawnTabArgs & InTabArgs)
```

AST · строки 206–224

```
208 Объявляет — using namespace UE::MultiUserServer;
209 Объявляет — const TSharedRef<FClientNetworkStatisticsModel> NetworkStatisticsModel = MakeShared<FClientNetworkStatisticsModel>();
211 Возвращает SNew(SDockTab) .Label(LOCTEXT("ClientBrowserTabLabel", "Clients")) .TabRole(PanelTab) [ SAssignNew(ClientBrowser, UE::MultiUserServer::SConcertNetworkBrowser, MakeShared<UE::MultiUserServer::FClientBrowserModel>(Server->GetConcertServer(), ClientInfoCache.ToSharedRef(), NetworkStatisticsModel), NetworkStatisticsModel, Server->GetConcertServer()) .RightOfSearch() [ CreateOpenGlobalLogButton() ] .OnServerDoubleClicked_Raw(this, &SConcertClientsTabView::OpenGlobalLogTab) .OnClientDoubleClicked_Raw(this, &SConcertClientsTabView::OpenClientLogTab) ]
```

<a id="sym-141076"></a>

## UE::MultiUserServer::SConcertClientsTabView::SpawnGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 226 · function

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertClientsTabView::SpawnGlobalLogTab(const FSpawnTabArgs & InTabArgs)
```

AST · строки 226–235

```
228 Возвращает SNew(SDockTab) .Label(LOCTEXT("ServerLogTabLabel", "Server Log")) .TabRole(PanelTab) [ SAssignNew(GlobalTransportLog, SConcertTransportLog, LogBuffer.ToSharedRef(), ClientInfoCache.ToSharedRef(), LogTokenizer.ToSharedRef()) .Filter(UE::MultiUserServer::MakeGlobalLogFilter(LogTokenizer.ToSharedRef())) ]
```

<a id="sym-141077"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 237 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton() const
```

AST · строки 237–274

```
239 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("OpenGlobalLogTooltip", "Opens the Server Log which logs all incoming networked messages.")) .ContentPadding(FMargin(1, 0)) .Visibility_Lambda( [this]() { const bool bIsGlobalLogOpen = IsGlobalLogOpen(); return bIsGlobalLogOpen ? EVisibility::Collapsed : EVisibility::Visible; }) .OnClicked_Lambda([this]() { OpenGlobalLogTab(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FConcertServerStyle::Get().GetBrush(TEXT("Concert.Icon.LogServer"))) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("OpenServerLog", "Open Server Log")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-141078"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton::__anon64fbfd0d0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 245 · function

```
UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton::__anon64fbfd0d0302()
```

Лямбда AST · строки 245–248

```
244 Захват лямбды — [this]
246 Объявляет — const bool bIsGlobalLogOpen = IsGlobalLogOpen();
247 Возвращает bIsGlobalLogOpen ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-141079"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton::__anon64fbfd0d0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.cpp, строка 250 · function

```
UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton::__anon64fbfd0d0402()
```

Лямбда AST · строки 250–253

```
249 Захват лямбды — [this]
251 Вызывает OpenGlobalLogTab()
252 Возвращает FReply::Handled()
```

<a id="sym-141080"></a>

## UE::MultiUserServer::SConcertClientsTabView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 36 · function

```
UE::MultiUserServer::SConcertClientsTabView::SLATE_BEGIN_ARGS(SConcertClientsTabView)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-141081"></a>

## UE::MultiUserServer::SConcertClientsTabView::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 38 · prototype

```
UE::MultiUserServer::SConcertClientsTabView::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ConstructUnderMajorTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-141082"></a>

## UE::MultiUserServer::SConcertClientsTabView::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 44 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::ShowConnectedClients(const FGuid & SessionId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141065)

<a id="sym-141083"></a>

## UE::MultiUserServer::SConcertClientsTabView::OpenGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 45 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::OpenGlobalLogTab() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141070)

<a id="sym-141084"></a>

## UE::MultiUserServer::SConcertClientsTabView::CloseGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 46 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::CloseGlobalLogTab() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141071)

<a id="sym-141085"></a>

## UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 47 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::OpenClientLogTab(const FGuid & ClientMessageNodeId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141066)

<a id="sym-141086"></a>

## UE::MultiUserServer::SConcertClientsTabView::CanScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 50 · prototype

```
bool UE::MultiUserServer::SConcertClientsTabView::CanScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc,FText & ErrorMessage) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141068)

Комментарий исходника

```
Whether it is possible to call ScrollToLog.
```

<a id="sym-141087"></a>

## UE::MultiUserServer::SConcertClientsTabView::ScrollToLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 52 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::ScrollToLog(const FGuid & MessageId,FConcertLogEntryFilterFunc FilterFunc) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141069)

Комментарий исходника

```
Scrolls to the log in the server log tab.
```

<a id="sym-141088"></a>

## UE::MultiUserServer::SConcertClientsTabView::IsGlobalLogOpen

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 54 · prototype

```
bool UE::MultiUserServer::SConcertClientsTabView::IsGlobalLogOpen() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141072)

<a id="sym-141089"></a>

## UE::MultiUserServer::SConcertClientsTabView::GetGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 55 · prototype

```
TSharedPtr<SDockTab> UE::MultiUserServer::SConcertClientsTabView::GetGlobalLogTab() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141073)

<a id="sym-141090"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 78 · prototype

```
void UE::MultiUserServer::SConcertClientsTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141074)

<a id="sym-141091"></a>

## UE::MultiUserServer::SConcertClientsTabView::SpawnClientBrowserTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 79 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertClientsTabView::SpawnClientBrowserTab(const FSpawnTabArgs & InTabArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141075)

<a id="sym-141092"></a>

## UE::MultiUserServer::SConcertClientsTabView::SpawnGlobalLogTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 80 · prototype

```
TSharedRef<SDockTab> UE::MultiUserServer::SConcertClientsTabView::SpawnGlobalLogTab(const FSpawnTabArgs & InTabArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141076)

<a id="sym-141093"></a>

## UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SConcertClientsTabView.h, строка 82 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertClientsTabView::CreateOpenGlobalLogButton() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141077)

<a id="sym-141094"></a>

## SPromptConcertLoggingEnabled::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SPromptConcertLoggingEnabled.cpp, строка 13 · function

```
void SPromptConcertLoggingEnabled::Construct(const FArguments & InArgs)
```

AST · строки 13–55

```
15 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor(0.6f, 0.6f, 0.6f, 0.8f))) .Padding(0) [ SNew(SBox) .Padding(0.f, 0.f, 0.f, 10.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EnableLoggingVisibility", "Execute Concert.EnableLogging to use this view.")) .Justification(ETextJustify::Center) ] +SVerticalBox::Slot() .Padding(0, 4, 0, 0) .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .OnClicked_Lambda([](){ ConcertTransportEvents::SetLoggingEnabled(true); return FReply::Handled(); }) .ToolTipText(LOCTEXT("EnableLoggingVisibility.Button.Tooltip", "Executes Concert.EnableLogging")) [ SNew(STextBlock) .Text(LOCTEXT("EnableLoggingVisibility.Button.Text", "Enable logging")) ] ] ] ] ]
```

<a id="sym-141095"></a>

## SPromptConcertLoggingEnabled::Construct::__anon1a824c7d0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SPromptConcertLoggingEnabled.cpp, строка 45 · function

```
SPromptConcertLoggingEnabled::Construct::__anon1a824c7d0102()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Вызывает ConcertTransportEvents::SetLoggingEnabled(true)
45 Возвращает FReply::Handled()
```

<a id="sym-141096"></a>

## SPromptConcertLoggingEnabled::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SPromptConcertLoggingEnabled.h, строка 12 · function

```
SPromptConcertLoggingEnabled::SLATE_BEGIN_ARGS(SPromptConcertLoggingEnabled)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-141097"></a>

## SPromptConcertLoggingEnabled::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/SPromptConcertLoggingEnabled.h, строка 13 · prototype

```
SPromptConcertLoggingEnabled::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-141098"></a>

## FEndpointToUserNameCache::FEndpointToUserNameCache

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 15 · function

```
FEndpointToUserNameCache::FEndpointToUserNameCache(TSharedRef<IConcertServer> InServer)
```

AST · строки 15–31

```
16 Инициализирует — : Server(MoveTemp(InServer))
18 Вызывает ConcertServerEvents::OnLiveSessionCreated().AddRaw(this, &FEndpointToUserNameCache::OnLiveSessionCreated)
19 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().AddRaw(this, &FEndpointToUserNameCache::OnLiveSessionDestroyed)
21 Перебор — for (TSharedPtr<IConcertServerSession> LiveSession : Server->GetLiveSessions())
23   Вызывает RegisterLiveSession(LiveSession.ToSharedRef())
24   Перебор — for (const FConcertSessionClientInfo& ClientInfo : LiveSession->GetSessionClients())
26     Вызывает CacheClientInfo(*LiveSession, ClientInfo)
30 Вызывает Server->OnRemoteEndpointConnectionChanged().AddRaw(this, &FEndpointToUserNameCache::OnAdminEndpointConnectionChanged)
```

<a id="sym-141099"></a>

## FEndpointToUserNameCache::~FEndpointToUserNameCache

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 33 · function

```
FEndpointToUserNameCache::~FEndpointToUserNameCache()
```

AST · строки 33–45

```
35 Вызывает ConcertServerEvents::OnLiveSessionCreated().RemoveAll(this)
36 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().RemoveAll(this)
38 Перебор — for (TWeakPtr<IConcertServerSession> Session : SubscribedToSessions)
40   Если (TSharedPtr<IConcertServerSession> PinnedSession = Session.Pin())
42     Вызывает PinnedSession->OnSessionClientChanged().RemoveAll(this)
```

<a id="sym-141100"></a>

## FEndpointToUserNameCache::IsServerEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 47 · function

```
bool FEndpointToUserNameCache::IsServerEndpoint(const FGuid & EndpointId) const
```

AST · строки 47–54

```
49 Объявляет — const bool bIsLocalSessionEndpoint = Algo::AnyOf(Server->GetLiveSessions(), [&EndpointId](const TSharedPtr<IConcertServerSession>& Session) { return Session->GetSessionInfo().ServerEndpointId == EndpointId; });
53 Возвращает bIsLocalSessionEndpoint || Server->GetServerInfo().AdminEndpointId == EndpointId
```

<a id="sym-141101"></a>

## FEndpointToUserNameCache::IsServerEndpoint::__anonf714ec0d0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 50 · function

```
FEndpointToUserNameCache::IsServerEndpoint::__anonf714ec0d0102(const TSharedPtr<IConcertServerSession>& Session)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&EndpointId]
51 Возвращает Session->GetSessionInfo().ServerEndpointId == EndpointId
```

<a id="sym-141102"></a>

## FEndpointToUserNameCache::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 56 · function

```
TOptional<FConcertClientInfo> FEndpointToUserNameCache::GetClientInfo(const FGuid & EndpointId) const
```

AST · строки 56–90

```
59 Если (const FNodeEndpointId* CachedNodeId = CachedConcertEndpointToNodeEndpoints.Find(EndpointId))
61   Если (const FConcertClientInfo* ClientData = CachedClientData.Find(*CachedNodeId))
63     Возвращает *ClientData
67 Объявляет — auto LookUpAddress = [this](const FMessageAddress& MessageAddress) -> TOptional<FConcertClientInfo> { const FNodeEndpointId NodeEndpointId = GetNodeIdFromMessagingBackend(MessageAddress); if (const FConcertClientInfo* Data = CachedClientData.Find(NodeEndpointId)) { return *Data; } return {}; };
78 Если (const TSharedPtr<IConcertServerSession> Session = ConcertUtil::GetLiveSessionClientConnectedTo(Server.Get(), EndpointId))
80   Объявляет — const FMessageAddress ConnectedClientAddress = Session->GetClientAddress(EndpointId);
81   Возвращает LookUpAddress(ConnectedClientAddress)
85 Если (const FMessageAddress RemoteAdminAddress = Server->GetRemoteAddress(EndpointId); RemoteAdminAddress.IsValid())
87   Возвращает LookUpAddress(RemoteAdminAddress)
89 Возвращает {}
```

<a id="sym-141103"></a>

## FEndpointToUserNameCache::GetClientInfo::__anonf714ec0d0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 68 · function

```
TOptional<FConcertClientInfo> FEndpointToUserNameCache::GetClientInfo::__anonf714ec0d0202(const FMessageAddress& MessageAddress)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — [this]
69 Объявляет — const FNodeEndpointId NodeEndpointId = GetNodeIdFromMessagingBackend(MessageAddress);
70 Если (const FConcertClientInfo* Data = CachedClientData.Find(NodeEndpointId))
72   Возвращает *Data
74 Возвращает {}
```

<a id="sym-141104"></a>

## FEndpointToUserNameCache::GetClientInfoFromNodeId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 92 · function

```
TOptional<FConcertClientInfo> FEndpointToUserNameCache::GetClientInfoFromNodeId(const FNodeEndpointId & EndpointId) const
```

AST · строки 92–99

```
94 Если (const FConcertClientInfo* ClientData = CachedClientData.Find(EndpointId))
96   Возвращает *ClientData
98 Возвращает {}
```

<a id="sym-141105"></a>

## FEndpointToUserNameCache::TranslateEndpointIdToNodeId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 101 · function

```
TOptional<FEndpointToUserNameCache::FNodeEndpointId> FEndpointToUserNameCache::TranslateEndpointIdToNodeId(const FGuid & EndpointId) const
```

AST · строки 101–109

```
103 Объявляет — const FNodeEndpointId* CachedNodeId = CachedConcertEndpointToNodeEndpoints.Find(EndpointId);
104 Если (CachedNodeId)
106   Возвращает *CachedNodeId
108 Возвращает {}
```

<a id="sym-141106"></a>

## FEndpointToUserNameCache::GetEndpointDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 111 · function

```
FString FEndpointToUserNameCache::GetEndpointDisplayString(const FGuid & EndpointId) const
```

AST · строки 111–124

```
113 Если (IsServerEndpoint(EndpointId))
115   Возвращает FString("Server")
118 Если (const TOptional<FConcertClientInfo> ClientInfo = GetClientInfo(EndpointId))
120   Возвращает ClientInfo->DisplayName
123 Возвращает EndpointId.ToString(EGuidFormats::DigitsWithHyphens)
```

<a id="sym-141107"></a>

## FEndpointToUserNameCache::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 126 · function

```
void FEndpointToUserNameCache::OnLiveSessionCreated(bool bSuccess,const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

Передаёт управление RegisterLiveSession с аргументами InLiveSession. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RegisterLiveSession(InLiveSession)
```

<a id="sym-141108"></a>

## FEndpointToUserNameCache::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 131 · function

```
void FEndpointToUserNameCache::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

Передаёт управление SubscribedToSessions.Remove с аргументами InLiveSession. Сам вызов записан как отдельная инструкция.

AST · строки 131–135

```
134 Вызывает SubscribedToSessions.Remove(InLiveSession)
```

<a id="sym-141109"></a>

## FEndpointToUserNameCache::OnClientInfoChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 137 · function

```
void FEndpointToUserNameCache::OnClientInfoChanged(IConcertServerSession & Session,EConcertClientStatus ConnectionStatus,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 137–151

```
139 Выбор ветви — switch (ConnectionStatus)
141   Ветка EConcertClientStatus::Disconnected
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EConcertClientStatus::Connected
145   Ветка EConcertClientStatus::Updated
146     Вызывает CacheClientInfo(Session, ClientInfo)
147     Выходит из ближайшего цикла или switch — break;
148   Ветка default
149     Вызывает checkNoEntry()
```

<a id="sym-141110"></a>

## FEndpointToUserNameCache::OnAdminEndpointConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 153 · function

```
void FEndpointToUserNameCache::OnAdminEndpointConnectionChanged(const FConcertEndpointContext & ConcertEndpointContext,EConcertRemoteEndpointConnection ConcertRemoteEndpointConnection)
```

AST · строки 153–160

```
155 Объявляет — const FMessageAddress Address = Server->GetRemoteAddress(ConcertEndpointContext.EndpointId);
156 Если (const FNodeEndpointId NodeEndpointId = GetNodeIdFromMessagingBackend(Address); ConcertRemoteEndpointConnection == EConcertRemoteEndpointConnection::Discovered && NodeEndpointId.IsValid())
158   Вызывает CachedConcertEndpointToNodeEndpoints.Add(ConcertEndpointContext.EndpointId, NodeEndpointId)
```

<a id="sym-141111"></a>

## FEndpointToUserNameCache::RegisterLiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 162 · function

```
void FEndpointToUserNameCache::RegisterLiveSession(const TSharedRef<IConcertServerSession> & InLiveSession)
```

AST · строки 162–166

```
164 Вызывает SubscribedToSessions.Add(InLiveSession)
165 Вызывает InLiveSession->OnSessionClientChanged().AddRaw(this, &FEndpointToUserNameCache::OnClientInfoChanged)
```

<a id="sym-141112"></a>

## FEndpointToUserNameCache::CacheClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 168 · function

```
void FEndpointToUserNameCache::CacheClientInfo(const IConcertServerSession & Session,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 168–176

```
170 Объявляет — const FMessageAddress Address = Session.GetClientAddress(ClientInfo.ClientEndpointId);
171 Если (const FNodeEndpointId NodeEndpointId = GetNodeIdFromMessagingBackend(Address); NodeEndpointId.IsValid())
173   Вызывает CachedConcertEndpointToNodeEndpoints.Add(ClientInfo.ClientEndpointId, NodeEndpointId)
174   Вызывает CachedClientData.Add(NodeEndpointId, ClientInfo.ClientInfo)
```

<a id="sym-141113"></a>

## FEndpointToUserNameCache::GetNodeIdFromMessagingBackend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.cpp, строка 178 · function

```
FEndpointToUserNameCache::FNodeEndpointId FEndpointToUserNameCache::GetNodeIdFromMessagingBackend(const FMessageAddress & MessageAddress) const
```

AST · строки 178–189

```
180 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
181 Объявляет — const INetworkMessagingExtension* Extension = ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName) ? &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName) : nullptr;
184 Если (Extension)
186   Возвращает Extension->GetNodeIdFromAddress(MessageAddress)
188 Возвращает {}
```

<a id="sym-141114"></a>

## FEndpointToUserNameCache::FEndpointToUserNameCache

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 30 · prototype

```
FEndpointToUserNameCache::FEndpointToUserNameCache(TSharedRef<IConcertServer> Server)
```

[Разбор связанной реализации](symbols-0142.md#sym-141098)

<a id="sym-141115"></a>

## FEndpointToUserNameCache::~FEndpointToUserNameCache

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 31 · prototype

```
FEndpointToUserNameCache::~FEndpointToUserNameCache()
```

[Разбор связанной реализации](symbols-0142.md#sym-141099)

<a id="sym-141116"></a>

## FEndpointToUserNameCache::IsServerEndpoint

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 33 · prototype

```
bool FEndpointToUserNameCache::IsServerEndpoint(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141100)

<a id="sym-141117"></a>

## FEndpointToUserNameCache::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 35 · prototype

```
TOptional<FConcertClientInfo> FEndpointToUserNameCache::GetClientInfo(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141102)

Комментарий исходника

```
Gets the client info given from any endpoint ID (any ID of a FConcertRemoteEndpoint)
```

<a id="sym-141118"></a>

## FEndpointToUserNameCache::GetClientInfoFromNodeId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 37 · prototype

```
TOptional<FConcertClientInfo> FEndpointToUserNameCache::GetClientInfoFromNodeId(const FNodeEndpointId & EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141104)

Комментарий исходника

```
Gets the client info given from any endpoint node ID (the ID from the messaging system node - corresponds to IP address).
```

<a id="sym-141119"></a>

## FEndpointToUserNameCache::TranslateEndpointIdToNodeId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 40 · prototype

```
TOptional<FNodeEndpointId> FEndpointToUserNameCache::TranslateEndpointIdToNodeId(const FGuid & EndpointId) const
```

Комментарий исходника

```
Translates a Concert endpoint Id to the corresponding messaging node Id
```

<a id="sym-141120"></a>

## FEndpointToUserNameCache::GetEndpointDisplayString

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 43 · prototype

```
FString FEndpointToUserNameCache::GetEndpointDisplayString(const FGuid & EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141106)

Комментарий исходника

```
Gets either the client's name or "Server" depending on type of endpoint this is
```

<a id="sym-141121"></a>

## FEndpointToUserNameCache::OnLiveSessionCreated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 66 · prototype

```
void FEndpointToUserNameCache::OnLiveSessionCreated(bool bSuccess,const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141107)

<a id="sym-141122"></a>

## FEndpointToUserNameCache::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 67 · prototype

```
void FEndpointToUserNameCache::OnLiveSessionDestroyed(const IConcertServer & InServer,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141108)

<a id="sym-141123"></a>

## FEndpointToUserNameCache::OnClientInfoChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 68 · prototype

```
void FEndpointToUserNameCache::OnClientInfoChanged(IConcertServerSession & Session,EConcertClientStatus ConnectionStatus,const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141109)

<a id="sym-141124"></a>

## FEndpointToUserNameCache::OnAdminEndpointConnectionChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 70 · prototype

```
void FEndpointToUserNameCache::OnAdminEndpointConnectionChanged(const FConcertEndpointContext & ConcertEndpointContext,EConcertRemoteEndpointConnection ConcertRemoteEndpointConnection)
```

[Разбор связанной реализации](symbols-0142.md#sym-141110)

<a id="sym-141125"></a>

## FEndpointToUserNameCache::RegisterLiveSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 72 · prototype

```
void FEndpointToUserNameCache::RegisterLiveSession(const TSharedRef<IConcertServerSession> & InLiveSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141111)

<a id="sym-141126"></a>

## FEndpointToUserNameCache::CacheClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 73 · prototype

```
void FEndpointToUserNameCache::CacheClientInfo(const IConcertServerSession & Session,const FConcertSessionClientInfo & ClientInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141112)

<a id="sym-141127"></a>

## FEndpointToUserNameCache::GetNodeIdFromMessagingBackend

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Clients/Util/EndpointToUserNameCache.h, строка 75 · prototype

```
FNodeEndpointId FEndpointToUserNameCache::GetNodeIdFromMessagingBackend(const FMessageAddress & MessageAddress) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141113)

<a id="sym-141128"></a>

## UE::MultiUserServer::SActivityDependencyDialog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 24 · function

```
void UE::MultiUserServer::SActivityDependencyDialog::Construct(const FArguments & InArgs,const FGuid & SessionId,const TSharedRef<IConcertSyncServer> & SyncServer,TSet<FActivityID> InBaseActivities)
```

AST · строки 24–68

```
26 Вызывает check(InArgs._OnConfirmAction.IsBound() && InArgs._AnalyseActivities.IsBound())
27 Записывает в OnConfirmActionFunc значение InArgs._OnConfirmAction
28 Записывает в GetFinalInclusionResultTextFunc значение InArgs._GetFinalInclusionResultText
29 Записывает в ConfirmDialogTitle значение InArgs._ConfirmDialogTitle
30 Записывает в ConfirmDialogMessage значение InArgs._ConfirmDialogMessage
32 Вызывает SCustomDialog::Construct( SCustomDialog::FArguments() .AutoCloseOnButtonPress(false) .Title(InArgs._Title) .Buttons({ FButton(InArgs._PerformActionButtonLabel) .SetOnClicked(FSimpleDelegate::CreateSP(this, &SActivityDependencyDialog::OnConfirmPressed)), FButton(LOCTEXT("DeleteActivity.CancelButtonLabel", "Cancel")) .SetOnClicked(FSimpleDelegate::CreateLambda([this]() { RequestDestroyWindow(); })) .SetPrimary(true) }) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() .Padding(0, 5, 0, 10) [ SNew(STextBlock) .Text(InArgs._Description) ] +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ CreateBody(InArgs, SessionId, SyncServer, MoveTemp(InBaseActivities)) ] ] )
```

<a id="sym-141129"></a>

## UE::MultiUserServer::SActivityDependencyDialog::Construct::__anon7b8f3de30102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 41 · function

```
UE::MultiUserServer::SActivityDependencyDialog::Construct::__anon7b8f3de30102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Вызывает RequestDestroyWindow()
```

<a id="sym-141130"></a>

## UE::MultiUserServer::SActivityDependencyDialog::CreateBody

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 70 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SActivityDependencyDialog::CreateBody(const FArguments & InArgs,const FGuid & InSessionId,const TSharedRef<IConcertSyncServer> & InSyncServer,TSet<FActivityID> InBaseActivities)
```

AST · строки 70–109

```
72 Объявляет — const TOptional<FConcertSyncSessionDatabaseNonNullPtr> SessionDatabase = InSyncServer->GetArchivedSessionDatabase(InSessionId);
73 Вызывает check(SessionDatabase)
75 Объявляет — ConcertSyncCore::FActivityDependencyGraph DependencyGraph = ConcertSyncCore::BuildDependencyGraphFrom(**SessionDatabase);
76 Если (ConsoleVariables::CVarLogActivityDependencyGraphOnDelete.GetValueOnGameThread())
78   Вызывает UE_LOGF(LogConcert, Log, "Analysed graph: %ls", *UE::ConcertSyncCore::Graphviz::ExportToGraphviz(DependencyGraph, **SessionDatabase))
81 Возвращает SAssignNew(DependencyView, SActivityDependencyView, MoveTemp(DependencyGraph)) .AdditionalColumns(InArgs._AdditionalColumns) .BaseActivities(MoveTemp(InBaseActivities)) .AnalyseActivities(InArgs._AnalyseActivities) .ShouldShowActivity(InArgs._ShouldShowActivity) .CreateSessionHistoryController_Lambda([this, InSessionId, InSyncServer](const SSessionHistory::FArguments& InArgs) { const TSharedPtr<FArchivedSessionHistoryController> FilteredSessionHistoryController = CreateForDeletionDialog( InSessionId, InSyncServer, InArgs ); return FilteredSessionHistoryController.ToSharedRef(); }) .GetCheckboxToolTip_Lambda([this](const int64 ActivityId, bool bIsHardDependency) { const bool bIsChecked = DependencyView->IsChecked(ActivityId); if (bIsHardDependency) { return FText::Format(LOCTEXT("Action.CheckBox.TooltipDisabledFmt", "Hard dependency. {0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked)); } if (bIsChecked) { return FText::Format(LOCTEXT("Action.CheckBox.TooltipEnabled.ApplyActionFmt", "Possible dependency.\n{0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked)); } return FText::Format(LOCTEXT("Action.CheckBox.TooltipEnabled.DoNotApplyActionFmt", "Possible dependency.\n{0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked)); })
```

<a id="sym-141131"></a>

## UE::MultiUserServer::SActivityDependencyDialog::CreateBody::__anon7b8f3de30202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 87 · function

```
UE::MultiUserServer::SActivityDependencyDialog::CreateBody::__anon7b8f3de30202(const SSessionHistory::FArguments& InArgs)
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — [this, InSessionId, InSyncServer]
88 Объявляет — const TSharedPtr<FArchivedSessionHistoryController> FilteredSessionHistoryController = CreateForDeletionDialog( InSessionId, InSyncServer, InArgs );
93 Возвращает FilteredSessionHistoryController.ToSharedRef()
```

<a id="sym-141132"></a>

## UE::MultiUserServer::SActivityDependencyDialog::CreateBody::__anon7b8f3de30302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 96 · function

```
UE::MultiUserServer::SActivityDependencyDialog::CreateBody::__anon7b8f3de30302(const int64 ActivityId, bool bIsHardDependency)
```

Лямбда AST · строки 96–108

```
95 Захват лямбды — [this]
97 Объявляет — const bool bIsChecked = DependencyView->IsChecked(ActivityId);
98 Если (bIsHardDependency)
100   Возвращает FText::Format(LOCTEXT("Action.CheckBox.TooltipDisabledFmt", "Hard dependency. {0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked))
103 Если (bIsChecked)
105   Возвращает FText::Format(LOCTEXT("Action.CheckBox.TooltipEnabled.ApplyActionFmt", "Possible dependency.\n{0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked))
107 Возвращает FText::Format(LOCTEXT("Action.CheckBox.TooltipEnabled.DoNotApplyActionFmt", "Possible dependency.\n{0}"), GetFinalInclusionResultTextFunc.Execute(ActivityId, bIsChecked))
```

<a id="sym-141133"></a>

## UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 111 · function

```
void UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed()
```

AST · строки 111–129

```
113 Объявляет — const TSharedRef<SMessageDialog> Dialog = SNew(SMessageDialog) .Title(ConfirmDialogTitle.IsSet() ? ConfirmDialogTitle.Get() : LOCTEXT("ConfirmDialog.Title", "Confirm action")) .Buttons({ FButton(LOCTEXT("ConfirmDialog.Yes", "Yes")) .SetOnClicked(FSimpleDelegate::CreateLambda([KeepAlive = SharedThis(this)]() { KeepAlive->OnConfirmActionFunc.Execute(KeepAlive->DependencyView->GetSelection()); KeepAlive->RequestDestroyWindow(); })), FButton(LOCTEXT("DeleteActivity.CancelButtonLabel", "Cancel")) .SetPrimary(true) }) .Message(ConfirmDialogMessage.IsSet() ? ConfirmDialogMessage.Get() : LOCTEXT("ConfirmDialog.DefaultMessage", "Are you sure?"));
126 Вызывает FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
```

<a id="sym-141134"></a>

## UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed::__anon7b8f3de30402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.cpp, строка 118 · function

```
UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed::__anon7b8f3de30402()
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [KeepAlive = SharedThis(this)]
119 Вызывает KeepAlive->OnConfirmActionFunc.Execute(KeepAlive->DependencyView->GetSelection())
120 Вызывает KeepAlive->RequestDestroyWindow()
```

<a id="sym-141135"></a>

## UE::MultiUserServer::SActivityDependencyDialog::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.h, строка 24 · prototype

```
UE::MultiUserServer::SActivityDependencyDialog::DECLARE_DELEGATE_OneParam(FConfirmDependencyAction,const TSet<FActivityID> &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FConfirmDependencyAction,const TSet<FActivityID> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141136"></a>

## UE::MultiUserServer::SActivityDependencyDialog::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.h, строка 27 · function

```
UE::MultiUserServer::SActivityDependencyDialog::SLATE_BEGIN_ARGS(SActivityDependencyDialog)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-141137"></a>

## UE::MultiUserServer::SActivityDependencyDialog::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.h, строка 29 · prototype

```
UE::MultiUserServer::SActivityDependencyDialog::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-141138"></a>

## UE::MultiUserServer::SActivityDependencyDialog::CreateBody

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.h, строка 69 · prototype

```
TSharedRef<SWidget> UE::MultiUserServer::SActivityDependencyDialog::CreateBody(const FArguments & InArgs,const FGuid & InSessionId,const TSharedRef<IConcertSyncServer> & InSyncServer,TSet<FActivityID> InBaseActivities)
```

[Разбор связанной реализации](symbols-0142.md#sym-141130)

<a id="sym-141139"></a>

## UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyDialog.h, строка 71 · prototype

```
void UE::MultiUserServer::SActivityDependencyDialog::OnConfirmPressed()
```

[Разбор связанной реализации](symbols-0142.md#sym-141133)

<a id="sym-141140"></a>

## UE::MultiUserServer::DependencyView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 24 · prototype

```
UE::MultiUserServer::DependencyView::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FCreateActivityColumnWidget,FActivityID)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FCreateActivityColumnWidget,FActivityID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141141"></a>

## UE::MultiUserServer::DependencyView::ShouldPerformActivityActionColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 26 · function

```
FActivityColumn UE::MultiUserServer::DependencyView::ShouldPerformActivityActionColumn(const FCreateActivityColumnWidget & CreateActivityColumnWidget)
```

AST · строки 26–44

```
28 Возвращает FActivityColumn( SHeaderRow::Column(ShouldPerformActivityActionCheckboxColumnID) .DefaultLabel(FText::GetEmpty()) .FixedWidth(22) .ShouldGenerateWidget(true) ) .ColumnSortOrder(static_cast<int32>(ConcertSharedSlate::ActivityColumn::EPredefinedColumnOrder::AvatarColor)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([CreateActivityColumnWidget](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateActivityColumnWidget.Execute(Activity->Activity.ActivityId) ]; }))
```

<a id="sym-141142"></a>

## UE::MultiUserServer::DependencyView::ShouldPerformActivityActionColumn::__anon637a8d0e0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 36 · function

```
UE::MultiUserServer::DependencyView::ShouldPerformActivityActionColumn::__anon637a8d0e0102(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [CreateActivityColumnWidget]
37 Операция — Slot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateActivityColumnWidget.Execute(Activity->Activity.ActivityId) ]
```

<a id="sym-141143"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 47 · function

```
void UE::MultiUserServer::SActivityDependencyView::Construct(const FArguments & InArgs,ConcertSyncCore::FActivityDependencyGraph InDependencyGraph)
```

AST · строки 47–114

```
49 Объявляет — using namespace DependencyView;
50 Вызывает check(InArgs._CreateSessionHistoryController.IsBound() && InArgs._AnalyseActivities.IsBound())
52 Записывает в BaseActivities значение InArgs._BaseActivities
53 Записывает в AnalyseActivitiesDelegate значение InArgs._AnalyseActivities
54 Записывает в ShouldShowActivity значение InArgs._ShouldShowActivity
55 Записывает в GetCheckboxToolTipDelegate значение InArgs._GetCheckboxToolTip
57 Записывает в DependencyGraph значение MoveTemp(InDependencyGraph)
58 Записывает в UserSelectedActivities значение BaseActivities
59 Записывает в Selection значение AnalyseActivitiesDelegate.Execute(DependencyGraph, BaseActivities)
61 Объявляет — TSharedPtr<FConcertSessionActivitiesOptions> ViewOptions = MakeShared<FConcertSessionActivitiesOptions>();
62 Записывает в ViewOptions->bEnableConnectionActivityFiltering значение false
63 Записывает в ViewOptions->bEnableLockActivityFiltering значение false
64 Записывает в ViewOptions->bEnableIgnoredActivityFiltering значение false
66 Объявляет — const FActivityColumn CheckmarkColumn = ShouldPerformActivityActionColumn(FCreateActivityColumnWidget::CreateLambda([this](FActivityID ActivityID) { const bool bIsHardDependency = Selection.HardDependencies.Contains(ActivityID); return SNew(SCheckBox) .IsEnabled_Lambda([this, ActivityID]() { return !BaseActivities.Contains(ActivityID) && (UserSelectedActivities.Contains(ActivityID) || Selection.PossibleDependencies.Contains(ActivityID)); }) .IsChecked_Lambda([this, ActivityID]() { return IsChecked(ActivityID) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ActivityID](ECheckBoxState NewState) { OnCheckBoxStateChanged(ActivityID, NewState == ECheckBoxState::Checked); }) .ToolTipText_Lambda([this, ActivityID, bIsHardDependency]() { return GetCheckboxToolTipDelegate.IsBound() ? GetCheckboxToolTipDelegate.Execute(ActivityID, bIsHardDependency) : FText::GetEmpty(); }); }));
89 Объявляет — TArray<FActivityColumn> Columns { CheckmarkColumn, ConcertSharedSlate::ActivityColumn::Operation() };
90 Перебор — for (const FActivityColumn& Column : InArgs._AdditionalColumns)
92   Вызывает Columns.Add(Column)
95 Записывает в SessionHistoryController значение InArgs._CreateSessionHistoryController.Execute( SSessionHistory::FArguments() .AllowActivity_Lambda([this](const FConcertSyncActivity& Activity, const TStructOnScope<FConcertSyncActivitySummary>&) { const bool bShouldShow = !ShouldShowActivity.IsBound() || ShouldShowActivity.Execute(Activity); return bShouldShow && (Selection.HardDependencies.Contains(Activity.ActivityId) || Selection.PossibleDependencies.Contains(Activity.ActivityId)); }) .Columns(Columns) .ViewOptions(ViewOptions) .DetailsAreaVisibility(EVisibility::Collapsed) .DarkenMutedActivities(false) .OnMakeColumnOverlayWidget(this, &SActivityDependencyView::CreateCheckboxOverlay) )
110 Операция — ChildSlot [ SessionHistoryController->GetSessionHistory() ]
```

<a id="sym-141144"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 67 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202(FActivityID ActivityID)
```

Лямбда AST · строки 67–87

```
66 Захват лямбды — [this]
68 Объявляет — const bool bIsHardDependency = Selection.HardDependencies.Contains(ActivityID);
69 Возвращает SNew(SCheckBox) .IsEnabled_Lambda([this, ActivityID]() { return !BaseActivities.Contains(ActivityID) && (UserSelectedActivities.Contains(ActivityID) || Selection.PossibleDependencies.Contains(ActivityID)); }) .IsChecked_Lambda([this, ActivityID]() { return IsChecked(ActivityID) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, ActivityID](ECheckBoxState NewState) { OnCheckBoxStateChanged(ActivityID, NewState == ECheckBoxState::Checked); }) .ToolTipText_Lambda([this, ActivityID, bIsHardDependency]() { return GetCheckboxToolTipDelegate.IsBound() ? GetCheckboxToolTipDelegate.Execute(ActivityID, bIsHardDependency) : FText::GetEmpty(); })
```

<a id="sym-141145"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 71 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0302()
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this, ActivityID]
72 Возвращает !BaseActivities.Contains(ActivityID) && (UserSelectedActivities.Contains(ActivityID) || Selection.PossibleDependencies.Contains(ActivityID))
```

<a id="sym-141146"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 76 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0402()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [this, ActivityID]
77 Возвращает IsChecked(ActivityID) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-141147"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 80 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0502(ECheckBoxState NewState)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this, ActivityID]
81 Вызывает OnCheckBoxStateChanged(ActivityID, NewState == ECheckBoxState::Checked)
```

<a id="sym-141148"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 84 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0202::__anon637a8d0e0602()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this, ActivityID, bIsHardDependency]
85 Возвращает GetCheckboxToolTipDelegate.IsBound() ? GetCheckboxToolTipDelegate.Execute(ActivityID, bIsHardDependency) : FText::GetEmpty()
```

<a id="sym-141149"></a>

## UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 98 · function

```
UE::MultiUserServer::SActivityDependencyView::Construct::__anon637a8d0e0702(const FConcertSyncActivity& Activity, const TStructOnScope<FConcertSyncActivitySummary>&)
```

Лямбда AST · строки 98–103

```
97 Захват лямбды — [this]
99 Объявляет — const bool bShouldShow = !ShouldShowActivity.IsBound() || ShouldShowActivity.Execute(Activity);
100 Возвращает bShouldShow && (Selection.HardDependencies.Contains(Activity.ActivityId) || Selection.PossibleDependencies.Contains(Activity.ActivityId))
```

<a id="sym-141150"></a>

## UE::MultiUserServer::SActivityDependencyView::IsChecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 116 · function

```
bool UE::MultiUserServer::SActivityDependencyView::IsChecked(FActivityID ActivityID) const
```

AST · строки 116–119

```
118 Возвращает UserSelectedActivities.Contains(ActivityID) || Selection.HardDependencies.Contains(ActivityID)
```

<a id="sym-141151"></a>

## UE::MultiUserServer::SActivityDependencyView::GetSelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 121 · function

```
TSet<FActivityID> UE::MultiUserServer::SActivityDependencyView::GetSelection() const
```

AST · строки 121–129

```
123 Объявляет — TSet<FActivityID> Result = UserSelectedActivities;
124 Перебор — for (const FActivityID HardDependency : Selection.HardDependencies)
126   Вызывает Result.Add(HardDependency)
128 Возвращает Result
```

<a id="sym-141152"></a>

## UE::MultiUserServer::SActivityDependencyView::OnCheckBoxStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 131 · function

```
void UE::MultiUserServer::SActivityDependencyView::OnCheckBoxStateChanged(const FActivityID ActivityId,bool bIsChecked)
```

AST · строки 131–145

```
133 Вызывает check(!BaseActivities.Contains(ActivityId))
134 Если (bIsChecked)
136   Вызывает UserSelectedActivities.Add(ActivityId)
138 Иначе
140   Вызывает UserSelectedActivities.Remove(ActivityId)
143 Записывает в Selection значение AnalyseActivitiesDelegate.Execute(DependencyGraph, UserSelectedActivities)
144 Вызывает SessionHistoryController->ReloadActivities()
```

<a id="sym-141153"></a>

## UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 147 · function

```
TSharedPtr<SWidget> UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay(TWeakPtr<SMultiColumnTableRow<TSharedPtr<FConcertSessionActivity>>> Row,TWeakPtr<FConcertSessionActivity> Activity,const FName & ColumnName)
```

AST · строки 147–197

```
149 Объявляет — TSharedPtr<FConcertSessionActivity> ActivityPin = Activity.Pin();
150 Вызывает check(ActivityPin)
152 Объявляет — const FActivityID ActivityID = ActivityPin->Activity.ActivityId;
153 Объявляет — const bool bCanEverCreate = !BaseActivities.Contains(ActivityID);
154 Если (ColumnName != DependencyView::ShouldPerformActivityActionCheckboxColumnID || !bCanEverCreate)
156   Возвращает nullptr
159 Возвращает SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility_Lambda([this, ActivityID, Row]() { return Row.Pin()->IsHovered() && CanRemoveMandatorySelection(ActivityID) ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText(LOCTEXT("MandatorilyChecked", "Click to highlight the activities that mandate this activity's selection.")) .OnClicked_Lambda([this, ActivityID]() { const TOptional<ConcertSyncCore::FActivityNodeID> NodeId = DependencyGraph.FindNodeByActivity(ActivityID); if (ensure(NodeId)) { const ConcertSyncCore::FActivityNode& Node = DependencyGraph.GetNodeById(*NodeId); const TArray<TSharedPtr<FConcertSessionActivity>>& Activities = SessionHistoryController->GetSessionHistory()->GetActivities(); TArray<TSharedPtr<FConcertSessionActivity>> NewItemSelection; for (const TSharedPtr<FConcertSessionActivity>& Activity : Activities) { if (Node.DependsOnActivity(Activity->Activity.ActivityId, DependencyGraph, {}, ConcertSyncCore::EDependencyStrength::HardDependency)) { NewItemSelection.Add(Activity); } } SessionHistoryController->GetSessionHistory()->SetSelectedActivities(NewItemSelection); } return FReply::Handled(); }) .ContentPadding(0) [ SNew(SScaleBox) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FConcertServerStyle::Get().GetBrush("Concert.HighlightHardDependencies")) ] ]
```

<a id="sym-141154"></a>

## UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay::__anon637a8d0e0802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 165 · function

```
UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay::__anon637a8d0e0802()
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this, ActivityID, Row]
166 Возвращает Row.Pin()->IsHovered() && CanRemoveMandatorySelection(ActivityID) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-141155"></a>

## UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay::__anon637a8d0e0902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 170 · function

```
UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay::__anon637a8d0e0902()
```

Лямбда AST · строки 170–187

```
169 Захват лямбды — [this, ActivityID]
171 Объявляет — const TOptional<ConcertSyncCore::FActivityNodeID> NodeId = DependencyGraph.FindNodeByActivity(ActivityID);
172 Если (ensure(NodeId))
174   Объявляет — const ConcertSyncCore::FActivityNode& Node = DependencyGraph.GetNodeById(*NodeId);
175   Объявляет — const TArray<TSharedPtr<FConcertSessionActivity>>& Activities = SessionHistoryController->GetSessionHistory()->GetActivities();
176   Объявляет — TArray<TSharedPtr<FConcertSessionActivity>> NewItemSelection;
177   Перебор — for (const TSharedPtr<FConcertSessionActivity>& Activity : Activities)
179     Если (Node.DependsOnActivity(Activity->Activity.ActivityId, DependencyGraph, {}, ConcertSyncCore::EDependencyStrength::HardDependency))
181       Вызывает NewItemSelection.Add(Activity)
184   Вызывает SessionHistoryController->GetSessionHistory()->SetSelectedActivities(NewItemSelection)
186 Возвращает FReply::Handled()
```

<a id="sym-141156"></a>

## UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 199 · function

```
bool UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection(const FActivityID ActivityID) const
```

AST · строки 199–209

```
201 Объявляет — const TOptional<ConcertSyncCore::FActivityNodeID> NodeId = DependencyGraph.FindNodeByActivity(ActivityID);
202 Объявляет — const bool bCanRemoveMandatorySelection = ensure(NodeId) && Algo::AllOf(DependencyGraph.GetNodeById(*NodeId).GetDependencies(), [this](const ConcertSyncCore::FActivityDependencyEdge& DependencyEdge) { const FActivityID TargetActivityId = DependencyGraph.GetNodeById(DependencyEdge.GetDependedOnNodeID()).GetActivityId(); return !BaseActivities.Contains(TargetActivityId); });
208 Возвращает IsChecked(ActivityID) && !UserSelectedActivities.Contains(ActivityID) && bCanRemoveMandatorySelection
```

<a id="sym-141157"></a>

## UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection::__anon637a8d0e0a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.cpp, строка 204 · function

```
UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection::__anon637a8d0e0a02(const ConcertSyncCore::FActivityDependencyEdge& DependencyEdge)
```

Лямбда AST · строки 204–207

```
203 Захват лямбды — [this]
205 Объявляет — const FActivityID TargetActivityId = DependencyGraph.GetNodeById(DependencyEdge.GetDependedOnNodeID()).GetActivityId();
206 Возвращает !BaseActivities.Contains(TargetActivityId)
```

<a id="sym-141158"></a>

## UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 24 · prototype

```
UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FAbstractSessionHistoryController>,FCreateSessionHistoryController,const SSessionHistory::FArguments &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FAbstractSessionHistoryController>,FCreateSessionHistoryController,const SSessionHistory::FArguments &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141159"></a>

## UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 26 · prototype

```
UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldShowActivity,const FConcertSyncActivity)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldShowActivity,const FConcertSyncActivity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141160"></a>

## UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 27 · function

```
UE::MultiUserServer::SActivityDependencyView::DECLARE_DELEGATE_RetVal_TwoParams(FText,FGetCheckboxToolTip,const int64 &,bool)
```

Границы Ctags · строки 27–30

```
30 Пустое тело функции.
```

<a id="sym-141161"></a>

## UE::MultiUserServer::SActivityDependencyView::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 32 · prototype

```
UE::MultiUserServer::SActivityDependencyView::SLATE_ARGUMENT(TSet<FActivityID>,BaseActivities)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The activities this view is based on. Always checked.
```

<a id="sym-141162"></a>

## UE::MultiUserServer::SActivityDependencyView::IsChecked

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 51 · prototype

```
bool UE::MultiUserServer::SActivityDependencyView::IsChecked(FActivityID ActivityID) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141150)

Комментарий исходника

```
@return Whether the given activity ID is checked
```

<a id="sym-141163"></a>

## UE::MultiUserServer::SActivityDependencyView::GetSelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 52 · prototype

```
TSet<FActivityID> UE::MultiUserServer::SActivityDependencyView::GetSelection() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141151)

<a id="sym-141164"></a>

## UE::MultiUserServer::SActivityDependencyView::OnCheckBoxStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 73 · prototype

```
void UE::MultiUserServer::SActivityDependencyView::OnCheckBoxStateChanged(const FActivityID ActivityId,bool bIsChecked)
```

[Разбор связанной реализации](symbols-0142.md#sym-141152)

<a id="sym-141165"></a>

## UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 74 · prototype

```
TSharedPtr<SWidget> UE::MultiUserServer::SActivityDependencyView::CreateCheckboxOverlay(TWeakPtr<SMultiColumnTableRow<TSharedPtr<FConcertSessionActivity>>> Row,TWeakPtr<FConcertSessionActivity> Activity,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0142.md#sym-141153)

<a id="sym-141166"></a>

## UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SActivityDependencyView.h, строка 76 · prototype

```
bool UE::MultiUserServer::SActivityDependencyView::CanRemoveMandatorySelection(const FActivityID ActivityID) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141156)

<a id="sym-141167"></a>

## UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SDeleteActivityDependenciesDialog.cpp, строка 8 · function

```
void UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct(const FArguments & InArgs,const FGuid & SessionId,const TSharedRef<IConcertSyncServer> & SyncServer,TSet<FActivityID> InBaseActivities)
```

Границы Ctags · строки 8–30

```
10 Вызывает SActivityDependencyDialog::Construct( SActivityDependencyDialog::FArguments() .Title(LOCTEXT("RemoveActivityTitle", "Remove activity")) .Description(LOCTEXT("DeleteActivity.HeaderBaseText", "Review the activities that will be deleted:")) .PerformActionButtonLabel(LOCTEXT("DeleteActivity.ConfirmButtonLabel", "Delete")) .OnConfirmAction(InArgs._OnConfirmDeletion) .AnalyseActivities_Lambda([](const ConcertSyncCore::FActivityDependencyGraph& Graph, const TSet<FActivityID>& ActivityIds) { return ConcertSyncCore::AnalyseActivityDependencies_TopDown(ActivityIds, Graph, true); }) .GetFinalInclusionResultText_Lambda([](const int64 ActivityId, bool bIsChecked) { return bIsChecked ? LOCTEXT("WillDelete", "Will delete.") : LOCTEXT("WillNotDelete", "Won't delete."); }) .ConfirmDialogTitle(LOCTEXT("ConfirmDeletion.Title", "Confirm deletion")) .ConfirmDialogMessage(LOCTEXT("ConfirmDeletion.Description", "Are you sure you want to delete the selected activities?")), SessionId, SyncServer, MoveTemp(InBaseActivities) )
```

<a id="sym-141168"></a>

## UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct::__anon5dbb811e0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SDeleteActivityDependenciesDialog.cpp, строка 17 · function

```
UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct::__anon5dbb811e0102(const ConcertSyncCore::FActivityDependencyGraph& Graph, const TSet<FActivityID>& ActivityIds)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — []
18 Возвращает ConcertSyncCore::AnalyseActivityDependencies_TopDown(ActivityIds, Graph, true)
```

<a id="sym-141169"></a>

## UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct::__anon5dbb811e0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SDeleteActivityDependenciesDialog.cpp, строка 21 · function

```
UE::MultiUserServer::SDeleteActivityDependenciesDialog::Construct::__anon5dbb811e0202(const int64 ActivityId, bool bIsChecked)
```

Лямбда AST · строки 21–25

```
20 Захват лямбды — []
22 Возвращает bIsChecked ? LOCTEXT("WillDelete", "Will delete.") : LOCTEXT("WillNotDelete", "Won't delete.")
```

<a id="sym-141170"></a>

## UE::MultiUserServer::SDeleteActivityDependenciesDialog::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SDeleteActivityDependenciesDialog.h, строка 19 · function

```
UE::MultiUserServer::SDeleteActivityDependenciesDialog::SLATE_BEGIN_ARGS(SDeleteActivityDependenciesDialog)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-141171"></a>

## UE::MultiUserServer::SDeleteActivityDependenciesDialog::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SDeleteActivityDependenciesDialog.h, строка 22 · prototype

```
UE::MultiUserServer::SDeleteActivityDependenciesDialog::SLATE_EVENT(SActivityDependencyDialog::FConfirmDependencyAction,OnConfirmDeletion)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the user confirms the deletion of the activities.
```

<a id="sym-141172"></a>

## UE::MultiUserServer::MuteActivityDependenciesDialog::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 20 · prototype

```
UE::MultiUserServer::MuteActivityDependenciesDialog::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FCreateActivityColumnWidget,FActivityID)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FCreateActivityColumnWidget,FActivityID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141173"></a>

## UE::MultiUserServer::MuteActivityDependenciesDialog::IsMutedColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 22 · function

```
FActivityColumn UE::MultiUserServer::MuteActivityDependenciesDialog::IsMutedColumn(const FCreateActivityColumnWidget & CreateActivityColumnWidget)
```

AST · строки 22–40

```
24 Возвращает FActivityColumn( SHeaderRow::Column(IsMutedColumnID) .DefaultLabel(FText::GetEmpty()) .FixedWidth(20) .ShouldGenerateWidget(true) ) // Place it right after the checkbox, see ShouldPerformActivityActionColumn in SActivityDependencyDialog.cpp .ColumnSortOrder(static_cast<int32>(ConcertSharedSlate::ActivityColumn::EPredefinedColumnOrder::AvatarColor) + 1) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([CreateActivityColumnWidget](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .VAlign(VAlign_Center) [ CreateActivityColumnWidget.Execute(Activity->Activity.ActivityId) ]; }))
```

<a id="sym-141174"></a>

## UE::MultiUserServer::MuteActivityDependenciesDialog::IsMutedColumn::__anone10390460102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 33 · function

```
UE::MultiUserServer::MuteActivityDependenciesDialog::IsMutedColumn::__anone10390460102(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 33–39

```
32 Захват лямбды — [CreateActivityColumnWidget]
34 Операция — Slot .VAlign(VAlign_Center) [ CreateActivityColumnWidget.Execute(Activity->Activity.ActivityId) ]
```

<a id="sym-141175"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 43 · function

```
void UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct(const FArguments & InArgs,const FGuid & InSessionId,const TSharedRef<IConcertSyncServer> & InSyncServer,TSet<FActivityID> InBaseActivities)
```

AST · строки 43–103

```
45 Записывает в SyncServer значение InSyncServer
46 Записывает в SessionId значение InSessionId
48 Объявляет — using namespace MuteActivityDependenciesDialog;
49 Объявляет — const FActivityColumn MutedColumn = IsMutedColumn(FCreateActivityColumnWidget::CreateLambda([this](FActivityID ActivityID) { const bool bIsMuted = IsMuted(ActivityID); return SNew(SImage) .Image(bIsMuted ? FConcertServerStyle::Get().GetBrush("Concert.Muted") : FConcertServerStyle::Get().GetBrush("Concert.Unmuted")) .ToolTipText(bIsMuted ? LOCTEXT("Muted", "Muted. Server does not send this activity to clients.") : LOCTEXT("Unmuted", "Not muted. Server sends this activity to clients.")); }));
57 Объявляет — const bool bShouldMute = InArgs._MuteOperation == EMuteOperation::Mute;
58 Объявляет — const FText DialogTitle = bShouldMute ? LOCTEXT("Mute.Title", "Mute activities") : LOCTEXT("Unmute.Title", "Unmute activities");
61 Объявляет — const FText Description = bShouldMute ? LOCTEXT("Mute.Description", "Review the activities that will be muted.\nMuted activities are not sent to clients.") : LOCTEXT("Unmute.Description", "Review the activities that will be unmuted.\nMuted activities are not sent to clients.");
64 Объявляет — const FText ButtonLabel = bShouldMute ? LOCTEXT("Mute.ButtonLabel", "Mute") : LOCTEXT("Unmute.ButtonLabel", "Unmute");
67 Объявляет — const FText ConfirmDialogTitleArg = bShouldMute ? LOCTEXT("Mute.ConfirmDialogTitle", "Confirm mute") : LOCTEXT("Unmute.ConfirmDialogTitle", "Confirm unmute");
70 Объявляет — const FText ConfirmDialogDescriptionArg = bShouldMute ? LOCTEXT("Mute.ConfirmDialogDescription", "Are you sure you want to mute the selected activities?") : LOCTEXT("Unmute.ConfirmDialogDescription", "Are you sure you want to unmute the selected activities?");
74 Вызывает SActivityDependencyDialog::Construct( SActivityDependencyDialog::FArguments() .Title(DialogTitle) .Description(Description) .PerformActionButtonLabel(ButtonLabel) .OnConfirmAction(InArgs._OnConfirmMute) .AdditionalColumns({ MutedColumn }) .AnalyseActivities_Lambda([bShouldMute](const ConcertSyncCore::FActivityDependencyGraph& Graph, const TSet<FActivityID>& ActivityIds) { return bShouldMute ? ConcertSyncCore::AnalyseActivityDependencies_TopDown(ActivityIds, Graph, true) : ConcertSyncCore::AnalyseActivityDependencies_BottomUp(ActivityIds, Graph, true); }) // Improved UX: Don't show muted activities when muting and unmuted activities when unmuting .ShouldShowActivity_Lambda([bShouldMute](const FConcertSyncActivity& Activity) { const bool bIsMuted = (Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None; return bIsMuted != bShouldMute; }) .GetFinalInclusionResultText_Lambda([this, bShouldMute](const int64 ActivityId, bool bIsChecked) { return bShouldMute ? LOCTEXT("WillMute", "Will be muted.") : LOCTEXT("WillUnmute", "Will be unmuted."); }) .ConfirmDialogTitle(ConfirmDialogTitleArg) .ConfirmDialogMessage(ConfirmDialogDescriptionArg), InSessionId, InSyncServer, MoveTemp(InBaseActivities) )
```

<a id="sym-141176"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 50 · function

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460202(FActivityID ActivityID)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — [this]
51 Объявляет — const bool bIsMuted = IsMuted(ActivityID);
52 Возвращает SNew(SImage) .Image(bIsMuted ? FConcertServerStyle::Get().GetBrush("Concert.Muted") : FConcertServerStyle::Get().GetBrush("Concert.Unmuted")) .ToolTipText(bIsMuted ? LOCTEXT("Muted", "Muted. Server does not send this activity to clients.") : LOCTEXT("Unmuted", "Not muted. Server sends this activity to clients."))
```

<a id="sym-141177"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 82 · function

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460302(const ConcertSyncCore::FActivityDependencyGraph& Graph, const TSet<FActivityID>& ActivityIds)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [bShouldMute]
83 Возвращает bShouldMute ? ConcertSyncCore::AnalyseActivityDependencies_TopDown(ActivityIds, Graph, true) : ConcertSyncCore::AnalyseActivityDependencies_BottomUp(ActivityIds, Graph, true)
```

<a id="sym-141178"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 89 · function

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460402(const FConcertSyncActivity& Activity)
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [bShouldMute]
90 Объявляет — const bool bIsMuted = (Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None;
91 Возвращает bIsMuted != bShouldMute
```

<a id="sym-141179"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 94 · function

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::Construct::__anone10390460502(const int64 ActivityId, bool bIsChecked)
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [this, bShouldMute]
95 Возвращает bShouldMute ? LOCTEXT("WillMute", "Will be muted.") : LOCTEXT("WillUnmute", "Will be unmuted.")
```

<a id="sym-141180"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.cpp, строка 105 · function

```
bool UE::MultiUserServer::SMuteActivityDependenciesDialog::IsMuted(const int64 ActivityId)
```

AST · строки 105–119

```
107 Если (TSharedPtr<IConcertSyncServer> PinnedSyncServer = SyncServer.Pin())
109   Объявляет — FConcertSyncActivity Activity;
110   Объявляет — const bool bGotActivity = (*PinnedSyncServer->GetArchivedSessionDatabase(SessionId))->GetActivity(ActivityId, Activity);
111   Вызывает check(bGotActivity)
113   Объявляет — const bool bIsMuted = (Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None;
114   Возвращает bIsMuted
118 Возвращает false
```

<a id="sym-141181"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.h, строка 25 · function

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::SLATE_BEGIN_ARGS(SMuteActivityDependenciesDialog)
```

AST · строки 25–27

```
26 Инициализирует — : _MuteOperation(EMuteOperation::Mute)
27 Пустое тело функции.
```

<a id="sym-141182"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.h, строка 29 · prototype

```
UE::MultiUserServer::SMuteActivityDependenciesDialog::SLATE_EVENT(SActivityDependencyDialog::FConfirmDependencyAction,OnConfirmMute)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the user confirms the muting of the activities.
```

<a id="sym-141183"></a>

## UE::MultiUserServer::SMuteActivityDependenciesDialog::IsMuted

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/HistoryEdition/SMuteActivityDependenciesDialog.h, строка 45 · prototype

```
bool UE::MultiUserServer::SMuteActivityDependenciesDialog::IsMuted(const int64 ActivityId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141180)

<a id="sym-141184"></a>

## SConcertTabViewBase::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewBase.cpp, строка 10 · function

```
void SConcertTabViewBase::Construct(const FArguments & InArgs,FName InStatusBarId)
```

AST · строки 10–37

```
12 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(1.0f, 2.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(1.0f, 2.0f) [ InArgs._Content.Widget ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ // This will cause a failing check if InStatusBarId is not unique SNew(SConcertStatusBar, InStatusBarId) ] ] ]
```

<a id="sym-141185"></a>

## SConcertTabViewBase::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewBase.h, строка 17 · function

```
SConcertTabViewBase::SLATE_BEGIN_ARGS(SConcertTabViewBase)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-141186"></a>

## SConcertTabViewBase::SLATE_NAMED_SLOT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewBase.h, строка 19 · prototype

```
SConcertTabViewBase::SLATE_NAMED_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
The tab's content
```

<a id="sym-141187"></a>

## SConcertTabViewWithManagerBase::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 15 · function

```
void SConcertTabViewWithManagerBase::Construct(const FArguments & InArgs,FName InStatusBarId)
```

AST · строки 15–26

```
17 Вызывает check(InArgs._ConstructUnderWindow && InArgs._ConstructUnderMajorTab)
18 Вызывает SConcertTabViewBase::Construct( SConcertTabViewBase::FArguments() .Content() [ InArgs._OverlayTabs.IsBound() ? InArgs._OverlayTabs.Execute(CreateTabs(InArgs)) : CreateTabs(InArgs) ], InStatusBarId )
```

<a id="sym-141188"></a>

## SConcertTabViewWithManagerBase::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 28 · function

```
TSharedRef<SWidget> SConcertTabViewWithManagerBase::CreateTabs(const FArguments & InArgs)
```

AST · строки 28–58

```
30 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InArgs._ConstructUnderMajorTab.ToSharedRef())
31 Вызывает TabManager->SetMainTab(InArgs._ConstructUnderMajorTab.ToSharedRef())
33 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout(InArgs._LayoutName);
34 Вызывает InArgs._CreateTabs.ExecuteIfBound(TabManager.ToSharedRef(), Layout)
35 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
36 Вызывает TabManager->SetOnPersistLayout( FTabManager::FOnPersistLayout::CreateStatic( [](const TSharedRef<FTabManager::FLayout>& InLayout) { if (InLayout->GetPrimaryArea().Pin().IsValid()) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout); } } ) )
47 Объявляет — TSharedRef<SWidget> Result = TabManager->RestoreFrom(Layout, InArgs._ConstructUnderWindow).ToSharedRef();
49 Объявляет — FMenuBarBuilder MenuBarBuilder = FMenuBarBuilder(TSharedPtr<FUICommandList>());
50 Вызывает FillInDefaultMenuItems(MenuBarBuilder)
51 Вызывает InArgs._CreateMenuBar.ExecuteIfBound(MenuBarBuilder)
53 Объявляет — const TSharedRef<SWidget> MenuWidget = MenuBarBuilder.MakeWidget();
54 Вызывает TabManager->SetAllowWindowMenuBar(true)
55 Вызывает TabManager->SetMenuMultiBox(MenuBarBuilder.GetMultiBox(), MenuWidget)
57 Возвращает Result
```

<a id="sym-141189"></a>

## SConcertTabViewWithManagerBase::CreateTabs::__anoncc03af2c0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 39 · function

```
SConcertTabViewWithManagerBase::CreateTabs::__anoncc03af2c0102(const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — []
40 Если (InLayout->GetPrimaryArea().Pin().IsValid())
42   Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-141190"></a>

## SConcertTabViewWithManagerBase::FillInDefaultMenuItems

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 60 · function

```
void SConcertTabViewWithManagerBase::FillInDefaultMenuItems(FMenuBarBuilder MenuBarBuilder)
```

AST · строки 60–74

```
62 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("WindowMenuLabel", "Window"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SConcertTabViewWithManagerBase::FillWindowMenu), "Window" )
68 Вызывает MenuBarBuilder.AddPullDownMenu( LOCTEXT("DebugMenuLabel", "Debug"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(this, &SConcertTabViewWithManagerBase::FillDebugMenu), "Debug" )
```

<a id="sym-141191"></a>

## SConcertTabViewWithManagerBase::FillWindowMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 76 · function

```
void SConcertTabViewWithManagerBase::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

Передаёт управление TabManager->PopulateLocalTabSpawnerMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает TabManager->PopulateLocalTabSpawnerMenu(MenuBuilder)
```

<a id="sym-141192"></a>

## SConcertTabViewWithManagerBase::FillDebugMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 81 · function

```
void SConcertTabViewWithManagerBase::FillDebugMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 81–91

```
83 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Icons", "View App Icons"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SConcertTabViewWithManagerBase::AddIconWindow) ) )
```

<a id="sym-141193"></a>

## SConcertTabViewWithManagerBase::AddIconWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.cpp, строка 93 · function

```
void SConcertTabViewWithManagerBase::AddIconWindow()
```

AST · строки 93–107

```
95 Объявляет — const FText AboutWindowTitle = LOCTEXT("UnrealMultiUserIcons", "Unreal Multi-User Server Icons");
96 Объявляет — TSharedPtr<SWindow> AboutWindow = SNew(SWindow) .Title( AboutWindowTitle ) .ClientSize(FVector2D(720.f, 538.f)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::FixedSize ) [ SNew(SMultiUserIcons) ];
106 Вызывает FSlateApplication::Get().AddWindow(AboutWindow.ToSharedRef())
```

<a id="sym-141194"></a>

## SConcertTabViewWithManagerBase::DECLARE_DELEGATE_TwoParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 15 · prototype

```
SConcertTabViewWithManagerBase::DECLARE_DELEGATE_TwoParams(FCreateTabs,const TSharedRef<FTabManager> &,const TSharedRef<FTabManager::FLayout> &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateTabs,const TSharedRef<FTabManager> &,const TSharedRef<FTabManager::FLayout> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-141195"></a>

## SConcertTabViewWithManagerBase::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 16 · prototype

```
SConcertTabViewWithManagerBase::DECLARE_DELEGATE_OneParam(FCreateWindowMenu,FMenuBarBuilder &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateWindowMenu,FMenuBarBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141196"></a>

## SConcertTabViewWithManagerBase::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 17 · prototype

```
SConcertTabViewWithManagerBase::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FOverlayTabs,const TSharedRef<SWidget> &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOverlayTabs,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141197"></a>

## SConcertTabViewWithManagerBase::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 19 · function

```
SConcertTabViewWithManagerBase::SLATE_BEGIN_ARGS(SConcertTabViewWithManagerBase)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-141198"></a>

## SConcertTabViewWithManagerBase::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 21 · prototype

```
SConcertTabViewWithManagerBase::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ConstructUnderMajorTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Which major tab to construct the sub-tabs under.
```

<a id="sym-141199"></a>

## SConcertTabViewWithManagerBase::GetTabManager

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 42 · function

```
TSharedPtr<FTabManager> SConcertTabViewWithManagerBase::GetTabManager() const
```

AST · строки 42–42

```
42 Возвращает TabManager
```

<a id="sym-141200"></a>

## SConcertTabViewWithManagerBase::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 49 · prototype

```
TSharedRef<SWidget> SConcertTabViewWithManagerBase::CreateTabs(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141188)

<a id="sym-141201"></a>

## SConcertTabViewWithManagerBase::FillInDefaultMenuItems

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 50 · prototype

```
void SConcertTabViewWithManagerBase::FillInDefaultMenuItems(FMenuBarBuilder MenuBarBuilder)
```

[Разбор связанной реализации](symbols-0142.md#sym-141190)

<a id="sym-141202"></a>

## SConcertTabViewWithManagerBase::FillWindowMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 51 · prototype

```
void SConcertTabViewWithManagerBase::FillWindowMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0142.md#sym-141191)

<a id="sym-141203"></a>

## SConcertTabViewWithManagerBase::FillDebugMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 52 · prototype

```
void SConcertTabViewWithManagerBase::FillDebugMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0142.md#sym-141192)

<a id="sym-141204"></a>

## SConcertTabViewWithManagerBase::AddIconWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SConcertTabViewWithManagerBase.h, строка 54 · prototype

```
void SConcertTabViewWithManagerBase::AddIconWindow()
```

[Разбор связанной реализации](symbols-0142.md#sym-141193)

<a id="sym-141205"></a>

## FArchivedConcertSessionTab::FArchivedConcertSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 34 · function

```
FArchivedConcertSessionTab::FArchivedConcertSessionTab(FGuid InspectedSessionID,TSharedRef<IConcertSyncServer> SyncServer,TAttribute<TSharedRef<SWindow>> ConstructUnderWindow)
```

AST · строки 34–39

```
35 Инициализирует — : FConcertSessionTabBase(InspectedSessionID, SyncServer) , InspectedSessionID(MoveTemp(InspectedSessionID)) , SyncServer(MoveTemp(SyncServer)) , ConstructUnderWindow(MoveTemp(ConstructUnderWindow))
39 Пустое тело функции.
```

<a id="sym-141206"></a>

## FArchivedConcertSessionTab::CreateDockContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 41 · function

```
void FArchivedConcertSessionTab::CreateDockContent(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 41–64

```
43 Объявляет — SEditableSessionHistory::FMakeSessionHistory MakeSessionHistory = SEditableSessionHistory::FMakeSessionHistory::CreateLambda([this](SSessionHistory::FArguments Arguments) { if (!HistoryController) { HistoryController = UE::MultiUserServer::CreateForInspector(InspectedSessionID, SyncServer, MoveTemp(Arguments)); } return HistoryController->GetSessionHistory(); });
52 Вызывает InDockTab->SetContent( SNew(SConcertArchivedSessionTabView, *GetTabId()) .ConstructUnderMajorTab(InDockTab) .ConstructUnderWindow(ConstructUnderWindow.Get()) .MakeSessionHistory(MoveTemp(MakeSessionHistory)) .DeleteActivities_Raw(this, &FArchivedConcertSessionTab::OnRequestDeleteActivities) .CanDeleteActivities_Raw(this, &FArchivedConcertSessionTab::CanDeleteActivities) .MuteActivities_Raw(this, &FArchivedConcertSessionTab::OnRequestMuteActivities) .CanMuteActivities_Raw(this, &FArchivedConcertSessionTab::CanMuteActivities) .UnmuteActivities_Raw(this, &FArchivedConcertSessionTab::OnRequestUnmuteActivities) .CanUnmuteActivities_Raw(this, &FArchivedConcertSessionTab::CanUnmuteActivities) )
```

<a id="sym-141207"></a>

## FArchivedConcertSessionTab::CreateDockContent::__anon799463a80102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 44 · function

```
FArchivedConcertSessionTab::CreateDockContent::__anon799463a80102(SSessionHistory::FArguments Arguments)
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — [this]
45 Если (!HistoryController)
47   Записывает в HistoryController значение UE::MultiUserServer::CreateForInspector(InspectedSessionID, SyncServer, MoveTemp(Arguments))
49 Возвращает HistoryController->GetSessionHistory()
```

<a id="sym-141208"></a>

## FArchivedConcertSessionTab::GetTabIconBrush

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 66 · function

```
const FSlateBrush * FArchivedConcertSessionTab::GetTabIconBrush() const
```

AST · строки 66–69

```
68 Возвращает FConcertFrontendStyle::Get()->GetBrush("Concert.ArchivedSession.Icon")
```

<a id="sym-141209"></a>

## UE::MultiUserServer::Private::BuildFilterFrom

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 74 · function

```
FConcertSessionFilter UE::MultiUserServer::Private::BuildFilterFrom(const TSet<FActivityID> & ToDelete)
```

AST · строки 74–83

```
76 Объявляет — FConcertSessionFilter Result;
77 Вызывает Result.ActivityIdsToExclude.Reserve(ToDelete.Num())
78 Перебор — for (const FActivityID ActivityID : ToDelete)
80   Вызывает Result.ActivityIdsToExclude.Add(ActivityID)
82 Возвращает Result
```

<a id="sym-141210"></a>

## DeleteActivitiesInArchivedSession

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 87 · function

```
UE::ConcertSyncCore::FOperationErrorResult DeleteActivitiesInArchivedSession(const TSharedRef<IConcertServer> & Server,const FGuid & ArchivedSessionId,const TSet<FActivityID> & ToDelete)
```

AST с фрагментами · строки 87–144

```
89 Объявляет — using namespace UE::ConcertSyncCore;
91 Объявляет — const FString SessionId = ArchivedSessionId.ToString(EGuidFormats::DigitsWithHyphens);
92 Вызывает UE_LOGF(LogConcert, Log, "Deleting %d activities from session %ls...", ToDelete.Num(), *SessionId)
93 Объявляет — TOptional<FString> ErrorMessage;
94 Операция — ON_SCOPE_EXIT { if (ErrorMessage) { UE_LOGF(LogConcert, Error, "Finished deleting activities from %ls with error: %ls.", *SessionId, **ErrorMessage); } else { UE_LOGF(LogConcert, Log, "Finished deleting activities from %ls successfully.", *SessionId); } }
106 Объявляет — const TOptional<FConcertSessionInfo> DeletedSessionInfo = Server->GetArchivedSessionInfo(ArchivedSessionId);
107 Если (!DeletedSessionInfo)
109   Записывает в ErrorMessage значение FString::Printf(TEXT("Session ID %s does not resolve to any archived session!"), *ArchivedSessionId.ToString())
110   Возвращает FOperationErrorResult::MakeError(FText::FromString(*ErrorMessage))
114 Объявляет — FText FailureReason;
115 Объявляет — const FConcertSessionFilter Filter = UE::MultiUserServer::Private::BuildFilterFrom(ToDelete);
117 Объявляет — FConcertSessionInfo OverrideInfo = *DeletedSessionInfo;
118 Записывает в OverrideInfo.SessionName значение DeletedSessionInfo->SessionName + FGuid::NewGuid().ToString()
119 Объявляет — const TSharedPtr<IConcertServerSession> LiveSession = Server->RestoreSession(ArchivedSessionId, OverrideInfo, Filter, FailureReason);
120 Если (!LiveSession)
122   Записывает в ErrorMessage значение FailureReason.ToString()
123   Возвращает FOperationErrorResult::MakeError(FailureReason)
125 Операция — ON_SCOPE_EXIT { Server->DestroySession(LiveSession->GetId(), FailureReason); }
131 Если (!Server->DestroySession(ArchivedSessionId, FailureReason))
133   Записывает в ErrorMessage значение FailureReason.ToString()
134   Возвращает FOperationErrorResult::MakeError(FailureReason)
137 Если (!Server->ArchiveSession(LiveSession->GetId(), DeletedSessionInfo->SessionName, Filter, FailureReason, ArchivedSessionId).IsValid())
139   Записывает в ErrorMessage значение FailureReason.ToString()
140   Возвращает FOperationErrorResult::MakeError(FailureReason)
143 Возвращает FOperationErrorResult::MakeSuccess()
```

<a id="sym-141211"></a>

## FArchivedConcertSessionTab::OnRequestDeleteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 147 · function

```
void FArchivedConcertSessionTab::OnRequestDeleteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

AST · строки 147–193

```
149 Объявляет — using namespace UE::ConcertSyncCore;
150 Объявляет — using namespace UE::MultiUserServer;
152 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> SessionDatabase = SyncServer->GetArchivedSessionDatabase(InspectedSessionID))
154   Объявляет — TSet<FActivityID> RequestedForDelete;
155   Вызывает Algo::Transform(ActivitiesToDelete, RequestedForDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return Activity->Activity.ActivityId; })
160   Объявляет — const TWeakPtr<const FArchivedConcertSessionTab> WeakTabThis = SharedThis(this);
161   Объявляет — const TSharedRef<SDeleteActivityDependenciesDialog> Dialog = SNew(SDeleteActivityDependenciesDialog, InspectedSessionID, SyncServer, MoveTemp(RequestedForDelete)) .OnConfirmDeletion_Lambda([WeakTabThis](const TSet<FActivityID>& Selection) { // Because the dialog is non-modal, the user may have closed the program in the mean time if (const TSharedPtr<const FArchivedConcertSessionTab> PinnedThis = WeakTabThis.Pin()) { const FOperationErrorResult ErrorResult = DeleteActivitiesInArchivedSession(PinnedThis->SyncServer->GetConcertServer(), PinnedThis->InspectedSessionID, Selection); if (ErrorResult.HadError()) { UE_LOGF(LogConcert, Error, "Failed to delete activities from session %ls: %ls", *PinnedThis->InspectedSessionID.ToString(), *ErrorResult.ErrorMessage->ToString()); const TSharedRef<SMessageDialog> ErrorDialog = SNew(SMessageDialog) .Title(LOCTEXT("ErrorDeletingSessions", "Error deleting sessions")) .Message(*ErrorResult.ErrorMessage) .Buttons({ SMessageDialog::FButton(LOCTEXT("Ok", "Ok")) .SetPrimary(true) }); ErrorDialog->Show(); } else { // The list needs to be refreshed after the delete operation PinnedThis->HistoryController->ReloadActivities(); } } });
189   Вызывает FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
```

<a id="sym-141212"></a>

## FArchivedConcertSessionTab::OnRequestDeleteActivities::__anon799463a80202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 156 · function

```
FArchivedConcertSessionTab::OnRequestDeleteActivities::__anon799463a80202(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Возвращает Activity->Activity.ActivityId
```

<a id="sym-141213"></a>

## FArchivedConcertSessionTab::OnRequestDeleteActivities::__anon799463a80302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 163 · function

```
FArchivedConcertSessionTab::OnRequestDeleteActivities::__anon799463a80302(const TSet<FActivityID>& Selection)
```

Лямбда AST · строки 163–187

```
162 Захват лямбды — [WeakTabThis]
165 Если (const TSharedPtr<const FArchivedConcertSessionTab> PinnedThis = WeakTabThis.Pin())
167   Объявляет — const FOperationErrorResult ErrorResult = DeleteActivitiesInArchivedSession(PinnedThis->SyncServer->GetConcertServer(), PinnedThis->InspectedSessionID, Selection);
168   Если (ErrorResult.HadError())
170     Вызывает UE_LOGF(LogConcert, Error, "Failed to delete activities from session %ls: %ls", *PinnedThis->InspectedSessionID.ToString(), *ErrorResult.ErrorMessage->ToString())
172     Объявляет — const TSharedRef<SMessageDialog> ErrorDialog = SNew(SMessageDialog) .Title(LOCTEXT("ErrorDeletingSessions", "Error deleting sessions")) .Message(*ErrorResult.ErrorMessage) .Buttons({ SMessageDialog::FButton(LOCTEXT("Ok", "Ok")) .SetPrimary(true) });
179     Вызывает ErrorDialog->Show()
181   Иначе
184     Вызывает PinnedThis->HistoryController->ReloadActivities()
```

<a id="sym-141214"></a>

## FArchivedConcertSessionTab::CanDeleteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 195 · function

```
FCanPerformActionResult FArchivedConcertSessionTab::CanDeleteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

AST · строки 195–207

```
197 Объявляет — const bool bOnlyPackagesAndTransactions = Algo::AllOf(ActivitiesToDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction; });
201 Если (!bOnlyPackagesAndTransactions)
203   Возвращает FCanPerformActionResult::No(LOCTEXT("Delete.CanDeleteActivity.OnlyPackagesAndTransactionsReason", "Only package and transaction activities can be deleted (the current selection includes other activity types)."))
206 Возвращает FCanPerformActionResult::Yes()
```

<a id="sym-141215"></a>

## FArchivedConcertSessionTab::CanDeleteActivities::__anon799463a80402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 198 · function

```
FArchivedConcertSessionTab::CanDeleteActivities::__anon799463a80402(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — []
199 Возвращает Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction
```

<a id="sym-141216"></a>

## FArchivedConcertSessionTab::OnRequestMuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 209 · function

```
void FArchivedConcertSessionTab::OnRequestMuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToMute) const
```

AST · строки 209–249

```
211 Объявляет — using namespace UE::MultiUserServer;
213 Если (UMultiUserServerUserPreferences::GetSettings()->bWarnUserAboutMuting)
215   Объявляет — const TSharedRef<SDoNotShowAgainDialog> Dialog = SNew(SDoNotShowAgainDialog) .Title(LOCTEXT("MuteTitle", "Caution: Muting")) .Buttons({ SCustomDialog::FButton(LOCTEXT("Continue", "Continue")) .SetPrimary(true) .SetOnClicked(FSimpleDelegate::CreateLambda([this, ActivitiesToMute]() { constexpr bool bShouldMute = true; SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToMute); })), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) }) .DoNotShowAgainCallback(SDoNotShowAgainDialog::FOnClosed::CreateLambda([](bool bDoNotShowAgain) { UMultiUserServerUserPreferences* UserPreferences = UMultiUserServerUserPreferences::GetSettings(); UserPreferences->bWarnUserAboutMuting = !bDoNotShowAgain; UserPreferences->SaveConfig(); })) .Content() [ SNew(STextBlock) .Text(LOCTEXT("MuteWarning", "Muted activities are not sent to clients. Activities you select are analysed for dependencies.\nExample: Muting the creation of a map also mutes editing an actor in that level.\n\nMuting is not always safe.\n\nDependency analysis cannot detect all cases:\nsometimes transactions may depend on other transaction activities having occured before.\nThis cannot be detected.")) ];
240   Вызывает FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
244 Иначе
246   Объявляет — constexpr bool bShouldMute = true;
247   Вызывает SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToMute)
```

<a id="sym-141217"></a>

## FArchivedConcertSessionTab::OnRequestMuteActivities::__anon799463a80502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 222 · function

```
FArchivedConcertSessionTab::OnRequestMuteActivities::__anon799463a80502()
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [this, ActivitiesToMute]
223 Объявляет — constexpr bool bShouldMute = true;
224 Вызывает SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToMute)
```

<a id="sym-141218"></a>

## FArchivedConcertSessionTab::OnRequestMuteActivities::__anon799463a80602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 229 · function

```
FArchivedConcertSessionTab::OnRequestMuteActivities::__anon799463a80602(bool bDoNotShowAgain)
```

Лямбда AST · строки 229–233

```
228 Захват лямбды — []
230 Объявляет — UMultiUserServerUserPreferences* UserPreferences = UMultiUserServerUserPreferences::GetSettings();
231 Записывает в UserPreferences->bWarnUserAboutMuting значение !bDoNotShowAgain
232 Вызывает UserPreferences->SaveConfig()
```

<a id="sym-141219"></a>

## FArchivedConcertSessionTab::CanMuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 251 · function

```
FCanPerformActionResult FArchivedConcertSessionTab::CanMuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

AST · строки 251–272

```
253 Объявляет — const bool bOnlyPackagesAndTransactions = Algo::AllOf(ActivitiesToDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction; });
257 Если (!bOnlyPackagesAndTransactions)
259   Возвращает FCanPerformActionResult::No(LOCTEXT("Mute.CanMuteActivity.OnlyPackagesAndTransactionsReason", "Only package and transaction activities can be deleted (the current selection includes other activity types)."))
262 Объявляет — const bool bAreAllUnmuted = Algo::AllOf(ActivitiesToDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return (Activity->Activity.Flags & EConcertSyncActivityFlags::Muted) == EConcertSyncActivityFlags::None; });
266 Если (!bAreAllUnmuted)
268   Возвращает FCanPerformActionResult::No(LOCTEXT("Mute.CanMuteActivity.NotAllUnmuted", "Some of the selected activities are muted."))
271 Возвращает FCanPerformActionResult::Yes()
```

<a id="sym-141220"></a>

## FArchivedConcertSessionTab::CanMuteActivities::__anon799463a80702

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 254 · function

```
FArchivedConcertSessionTab::CanMuteActivities::__anon799463a80702(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — []
255 Возвращает Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction
```

<a id="sym-141221"></a>

## FArchivedConcertSessionTab::CanMuteActivities::__anon799463a80802

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 263 · function

```
FArchivedConcertSessionTab::CanMuteActivities::__anon799463a80802(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — []
264 Возвращает (Activity->Activity.Flags & EConcertSyncActivityFlags::Muted) == EConcertSyncActivityFlags::None
```

<a id="sym-141222"></a>

## FArchivedConcertSessionTab::OnRequestUnmuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 274 · function

```
void FArchivedConcertSessionTab::OnRequestUnmuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToUnmute) const
```

AST · строки 274–314

```
276 Объявляет — using namespace UE::MultiUserServer;
278 Если (UMultiUserServerUserPreferences::GetSettings()->bWarnUserAboutUnmuting)
280   Объявляет — const TSharedRef<SDoNotShowAgainDialog> Dialog = SNew(SDoNotShowAgainDialog) .Title(LOCTEXT("UnmuteTitle", "Caution: Unmuting")) .Buttons({ SCustomDialog::FButton(LOCTEXT("Continue", "Continue")) .SetPrimary(true) .SetOnClicked(FSimpleDelegate::CreateLambda([this, ActivitiesToUnmute]() { constexpr bool bShouldMute = false; SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToUnmute); })), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) }) .DoNotShowAgainCallback(SDoNotShowAgainDialog::FOnClosed::CreateLambda([](bool bDoNotShowAgain) { UMultiUserServerUserPreferences* UserPreferences = UMultiUserServerUserPreferences::GetSettings(); UserPreferences->bWarnUserAboutUnmuting = !bDoNotShowAgain; UserPreferences->SaveConfig(); })) .Content() [ SNew(STextBlock) .Text(LOCTEXT("UnmuteWarning", "Unmuting is not always safe\nPay attention if this session had muted activities, was unarchived, and now you're unmuting said activities again.\n\nExample of conflict:\n1. Create package Foo\nNow mute 1 and unarchive session.\n1. Create package Foo (muted)\n2. Create package Foo\nArchive the session, and try to unmute 1. You'd end up with a history that creates Foo twice, which is not valid.\n\nSimilar invalid cases can happen with transaction activities.")) ];
305   Вызывает FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
309 Иначе
311   Объявляет — constexpr bool bShouldMute = false;
312   Вызывает SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToUnmute)
```

<a id="sym-141223"></a>

## FArchivedConcertSessionTab::OnRequestUnmuteActivities::__anon799463a80902

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 287 · function

```
FArchivedConcertSessionTab::OnRequestUnmuteActivities::__anon799463a80902()
```

Лямбда AST · строки 287–290

```
286 Захват лямбды — [this, ActivitiesToUnmute]
288 Объявляет — constexpr bool bShouldMute = false;
289 Вызывает SpawnDialogForMutingOrUnmuting(bShouldMute, ActivitiesToUnmute)
```

<a id="sym-141224"></a>

## FArchivedConcertSessionTab::OnRequestUnmuteActivities::__anon799463a80a02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 294 · function

```
FArchivedConcertSessionTab::OnRequestUnmuteActivities::__anon799463a80a02(bool bDoNotShowAgain)
```

Лямбда AST · строки 294–298

```
293 Захват лямбды — []
295 Объявляет — UMultiUserServerUserPreferences* UserPreferences = UMultiUserServerUserPreferences::GetSettings();
296 Записывает в UserPreferences->bWarnUserAboutUnmuting значение !bDoNotShowAgain
297 Вызывает UserPreferences->SaveConfig()
```

<a id="sym-141225"></a>

## FArchivedConcertSessionTab::CanUnmuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 316 · function

```
FCanPerformActionResult FArchivedConcertSessionTab::CanUnmuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

AST · строки 316–337

```
318 Объявляет — const bool bOnlyPackagesAndTransactions = Algo::AllOf(ActivitiesToDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction; });
322 Если (!bOnlyPackagesAndTransactions)
324   Возвращает FCanPerformActionResult::No(LOCTEXT("Mute.CanMuteActivity.OnlyPackagesAndTransactionsReason", "Only package and transaction activities can be deleted (the current selection includes other activity types)."))
327 Объявляет — const bool bAreAllMuted = Algo::AllOf(ActivitiesToDelete, [](const TSharedRef<FConcertSessionActivity>& Activity) { return (Activity->Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None; });
331 Если (!bAreAllMuted)
333   Возвращает FCanPerformActionResult::No(LOCTEXT("Mute.CanMuteActivity.NotAllMuted", "Some of the selected activities are not muted."))
336 Возвращает FCanPerformActionResult::Yes()
```

<a id="sym-141226"></a>

## FArchivedConcertSessionTab::CanUnmuteActivities::__anon799463a80b02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 319 · function

```
FArchivedConcertSessionTab::CanUnmuteActivities::__anon799463a80b02(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — []
320 Возвращает Activity->Activity.EventType == EConcertSyncActivityEventType::Package || Activity->Activity.EventType == EConcertSyncActivityEventType::Transaction
```

<a id="sym-141227"></a>

## FArchivedConcertSessionTab::CanUnmuteActivities::__anon799463a80c02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 328 · function

```
FArchivedConcertSessionTab::CanUnmuteActivities::__anon799463a80c02(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Возвращает (Activity->Activity.Flags & EConcertSyncActivityFlags::Muted) != EConcertSyncActivityFlags::None
```

<a id="sym-141228"></a>

## FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 339 · function

```
void FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting(bool bShouldMute,const TSet<TSharedRef<FConcertSessionActivity>> & Activities) const
```

AST · строки 339–396

```
341 Объявляет — using namespace UE::ConcertSyncCore;
342 Объявляет — using namespace UE::MultiUserServer;
344 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> SessionDatabase = SyncServer->GetArchivedSessionDatabase(InspectedSessionID))
346   Объявляет — TSet<FActivityID> Requested;
347   Вызывает Algo::Transform(Activities, Requested, [](const TSharedRef<FConcertSessionActivity>& Activity) { return Activity->Activity.ActivityId; })
352   Объявляет — const TWeakPtr<const FArchivedConcertSessionTab> WeakTabThis = SharedThis(this);
353   Объявляет — const TSharedRef<SMuteActivityDependenciesDialog> Dialog = SNew(SMuteActivityDependenciesDialog, InspectedSessionID, SyncServer, MoveTemp(Requested)) .MuteOperation(bShouldMute ? SMuteActivityDependenciesDialog::EMuteOperation::Mute : SMuteActivityDependenciesDialog::EMuteOperation::Unmute) .OnConfirmMute_Lambda([WeakTabThis, bShouldMute, this](const TSet<FActivityID>& Selection) { // Because the dialog is non-modal, the user may have closed the program in the mean time if (const TSharedPtr<const FArchivedConcertSessionTab> PinnedThis = WeakTabThis.Pin()) { const bool bSuccess = (*PinnedThis->SyncServer->GetArchivedSessionDatabase(PinnedThis->InspectedSessionID))->SetActivities(Selection, [bShouldMute](FConcertSyncActivity& Activity) { if (bShouldMute) { Activity.Flags |= EConcertSyncActivityFlags::Muted; } else { Activity.Flags &= ~EConcertSyncActivityFlags::Muted; } }); if (bSuccess) { // Need to update model for history widget HistoryController->ReloadActivities(); } else { UE_LOGF(LogConcert, Error, "Failed to mute activities from session %ls", *PinnedThis->InspectedSessionID.ToString(EGuidFormats::DigitsWithHyphens)); const TSharedRef<SMessageDialog> ErrorDialog = SNew(SMessageDialog) .Title(LOCTEXT("ErrorMutingSessions.Title", "Error muting sessions")) .Message(LOCTEXT("ErrorMutingSessions.Description", "Error writing to database")) .Buttons({ SMessageDialog::FButton(LOCTEXT("Ok", "Ok")) .SetPrimary(true) }); ErrorDialog->Show(); } } });
392   Вызывает FConcertServerUIModule::Get() .GetModalWindowManager() ->ShowFakeModalWindow(Dialog)
```

<a id="sym-141229"></a>

## FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80d02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 348 · function

```
FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80d02(const TSharedRef<FConcertSessionActivity>& Activity)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — []
349 Возвращает Activity->Activity.ActivityId
```

<a id="sym-141230"></a>

## FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80e02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 356 · function

```
FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80e02(const TSet<FActivityID>& Selection)
```

Лямбда AST · строки 356–390

```
355 Захват лямбды — [WeakTabThis, bShouldMute, this]
358 Если (const TSharedPtr<const FArchivedConcertSessionTab> PinnedThis = WeakTabThis.Pin())
360   Объявляет — const bool bSuccess = (*PinnedThis->SyncServer->GetArchivedSessionDatabase(PinnedThis->InspectedSessionID))->SetActivities(Selection, [bShouldMute](FConcertSyncActivity& Activity) { if (bShouldMute) { Activity.Flags |= EConcertSyncActivityFlags::Muted; } else { Activity.Flags &= ~EConcertSyncActivityFlags::Muted; } });
371   Если (bSuccess)
374     Вызывает HistoryController->ReloadActivities()
376   Иначе
378     Вызывает UE_LOGF(LogConcert, Error, "Failed to mute activities from session %ls", *PinnedThis->InspectedSessionID.ToString(EGuidFormats::DigitsWithHyphens))
380     Объявляет — const TSharedRef<SMessageDialog> ErrorDialog = SNew(SMessageDialog) .Title(LOCTEXT("ErrorMutingSessions.Title", "Error muting sessions")) .Message(LOCTEXT("ErrorMutingSessions.Description", "Error writing to database")) .Buttons({ SMessageDialog::FButton(LOCTEXT("Ok", "Ok")) .SetPrimary(true) });
387     Вызывает ErrorDialog->Show()
```

<a id="sym-141231"></a>

## FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80e02::__anon799463a80f02

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.cpp, строка 361 · function

```
FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting::__anon799463a80e02::__anon799463a80f02(FConcertSyncActivity& Activity)
```

Лямбда AST · строки 361–370

```
360 Захват лямбды — [bShouldMute]
362 Если (bShouldMute)
364   Обновляет Activity.Flags операцией |= с EConcertSyncActivityFlags::Muted
366 Иначе
368   Обновляет Activity.Flags операцией &= с ~EConcertSyncActivityFlags::Muted
```

<a id="sym-141232"></a>

## FArchivedConcertSessionTab::FArchivedConcertSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 20 · prototype

```
FArchivedConcertSessionTab::FArchivedConcertSessionTab(FGuid InspectedSessionID,TSharedRef<IConcertSyncServer> SyncServer,TAttribute<TSharedRef<SWindow>> ConstructUnderWindow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141205)

<a id="sym-141233"></a>

## FArchivedConcertSessionTab::CreateDockContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 25 · prototype

```
void FArchivedConcertSessionTab::CreateDockContent(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-0142.md#sym-141206)

Комментарий исходника

```
~ Begin FAbstractConcertSessionTab Interface
```

<a id="sym-141234"></a>

## FArchivedConcertSessionTab::GetTabIconBrush

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 26 · prototype

```
const FSlateBrush * FArchivedConcertSessionTab::GetTabIconBrush() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141208)

<a id="sym-141235"></a>

## FArchivedConcertSessionTab::OnOpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 27 · function

```
void FArchivedConcertSessionTab::OnOpenTab()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-141236"></a>

## FArchivedConcertSessionTab::OnRequestDeleteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 46 · prototype

```
void FArchivedConcertSessionTab::OnRequestDeleteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141211)

<a id="sym-141237"></a>

## FArchivedConcertSessionTab::CanDeleteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 47 · prototype

```
FCanPerformActionResult FArchivedConcertSessionTab::CanDeleteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141214)

<a id="sym-141238"></a>

## FArchivedConcertSessionTab::OnRequestMuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 49 · prototype

```
void FArchivedConcertSessionTab::OnRequestMuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToMute) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141216)

<a id="sym-141239"></a>

## FArchivedConcertSessionTab::CanMuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 50 · prototype

```
FCanPerformActionResult FArchivedConcertSessionTab::CanMuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141219)

<a id="sym-141240"></a>

## FArchivedConcertSessionTab::OnRequestUnmuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 52 · prototype

```
void FArchivedConcertSessionTab::OnRequestUnmuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141222)

<a id="sym-141241"></a>

## FArchivedConcertSessionTab::CanUnmuteActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 53 · prototype

```
FCanPerformActionResult FArchivedConcertSessionTab::CanUnmuteActivities(const TSet<TSharedRef<FConcertSessionActivity>> & ActivitiesToDelete) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141225)

<a id="sym-141242"></a>

## FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedConcertSessionTab.h, строка 55 · prototype

```
void FArchivedConcertSessionTab::SpawnDialogForMutingOrUnmuting(bool bShouldMute,const TSet<TSharedRef<FConcertSessionActivity>> & Activities) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141228)

<a id="sym-141243"></a>

## FArchivedSessionHistoryController::FArchivedSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 8 · function

```
FArchivedSessionHistoryController::FArchivedSessionHistoryController(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

AST · строки 8–13

```
9 Инициализирует — : FServerSessionHistoryControllerBase(MoveTemp(SessionId), MoveTemp(Arguments)) , SyncServer(MoveTemp(SyncServer))
12 Вызывает ReloadActivities()
```

<a id="sym-141244"></a>

## FArchivedSessionHistoryController::GetSessionDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 15 · function

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FArchivedSessionHistoryController::GetSessionDatabase(const FGuid & InSessionId) const
```

Возвращает результат SyncServer->GetArchivedSessionDatabase с аргументами InSessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает SyncServer->GetArchivedSessionDatabase(InSessionId)
```

<a id="sym-141245"></a>

## UE::MultiUserServer::Private::MakeArgumentsForInspector

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 24 · function

```
SSessionHistory::FArguments UE::MultiUserServer::Private::MakeArgumentsForInspector(SSessionHistory::FArguments && InArgs)
```

AST · строки 24–32

```
26 Возвращает InArgs .ColumnVisibilitySnapshot(UMultiUserServerColumnVisibilitySettings::GetSettings()->GetArchivedActivityBrowserColumnVisibility()) .SaveColumnVisibilitySnapshot_Lambda([](const FColumnVisibilitySnapshot& Snapshot) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetArchivedActivityBrowserColumnVisibility(Snapshot); })
```

<a id="sym-141246"></a>

## UE::MultiUserServer::Private::MakeArgumentsForInspector::__anon1ede1e590102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 29 · function

```
UE::MultiUserServer::Private::MakeArgumentsForInspector::__anon1ede1e590102(const FColumnVisibilitySnapshot& Snapshot)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetArchivedActivityBrowserColumnVisibility(Snapshot)
```

<a id="sym-141247"></a>

## UE::MultiUserServer::Private::FInspectorSessionHistoryController::FInspectorSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 37 · function

```
UE::MultiUserServer::Private::FInspectorSessionHistoryController::FInspectorSessionHistoryController(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

AST · строки 37–41

```
38 Инициализирует — : FArchivedSessionHistoryController(MoveTemp(SessionId), MoveTemp(SyncServer), MakeArgumentsForInspector(MoveTemp(Arguments)))
40 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnArchivedActivityBrowserColumnVisibility().AddRaw(this, &FInspectorSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated)
```

<a id="sym-141248"></a>

## UE::MultiUserServer::Private::FInspectorSessionHistoryController::~FInspectorSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 43 · function

```
UE::MultiUserServer::Private::FInspectorSessionHistoryController::~FInspectorSessionHistoryController()
```

AST · строки 43–49

```
45 Если (UMultiUserServerColumnVisibilitySettings* Settings = UMultiUserServerColumnVisibilitySettings::GetSettings(); IsValid(Settings))
47   Вызывает Settings->OnArchivedActivityBrowserColumnVisibility().RemoveAll(this)
```

<a id="sym-141249"></a>

## UE::MultiUserServer::Private::FInspectorSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 51 · function

```
void UE::MultiUserServer::Private::FInspectorSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

AST · строки 51–54

```
53 Вызывает GetSessionHistory()->OnColumnVisibilitySettingsChanged(NewValue)
```

<a id="sym-141250"></a>

## UE::MultiUserServer::Private::MakeArgumentsForDeleteDialog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 57 · function

```
SSessionHistory::FArguments UE::MultiUserServer::Private::MakeArgumentsForDeleteDialog(SSessionHistory::FArguments && InArgs)
```

AST · строки 57–65

```
59 Возвращает InArgs .ColumnVisibilitySnapshot(UMultiUserServerColumnVisibilitySettings::GetSettings()->GetDeleteActivityDialogColumnVisibility()) .SaveColumnVisibilitySnapshot_Lambda([](const FColumnVisibilitySnapshot& Snapshot) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetDeleteActivityDialogColumnVisibility(Snapshot); })
```

<a id="sym-141251"></a>

## UE::MultiUserServer::Private::MakeArgumentsForDeleteDialog::__anon1ede1e590202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 62 · function

```
UE::MultiUserServer::Private::MakeArgumentsForDeleteDialog::__anon1ede1e590202(const FColumnVisibilitySnapshot& Snapshot)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetDeleteActivityDialogColumnVisibility(Snapshot)
```

<a id="sym-141252"></a>

## UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::FDeleteDialogSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 71 · function

```
UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::FDeleteDialogSessionHistoryController(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

AST · строки 71–75

```
72 Инициализирует — : FArchivedSessionHistoryController(MoveTemp(SessionId), MoveTemp(SyncServer), MakeArgumentsForDeleteDialog(MoveTemp(Arguments)))
74 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnDeleteActivityDialogColumnVisibility().AddRaw(this, &FDeleteDialogSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated)
```

<a id="sym-141253"></a>

## UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::~FDeleteDialogSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 77 · function

```
UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::~FDeleteDialogSessionHistoryController()
```

AST · строки 77–83

```
79 Если (UMultiUserServerColumnVisibilitySettings* Settings = UMultiUserServerColumnVisibilitySettings::GetSettings(); IsValid(Settings))
81   Вызывает Settings->OnDeleteActivityDialogColumnVisibility().RemoveAll(this)
```

<a id="sym-141254"></a>

## UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 85 · function

```
void UE::MultiUserServer::Private::FDeleteDialogSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

AST · строки 85–88

```
87 Вызывает GetSessionHistory()->OnColumnVisibilitySettingsChanged(NewValue)
```

<a id="sym-141255"></a>

## UE::MultiUserServer::CreateForInspector

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 92 · function

```
TSharedPtr<FArchivedSessionHistoryController> UE::MultiUserServer::CreateForInspector(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

AST · строки 92–95

```
94 Возвращает MakeShared<Private::FInspectorSessionHistoryController>(MoveTemp(SessionId), MoveTemp(SyncServer), MoveTemp(Arguments))
```

<a id="sym-141256"></a>

## UE::MultiUserServer::CreateForDeletionDialog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.cpp, строка 97 · function

```
TSharedPtr<FArchivedSessionHistoryController> UE::MultiUserServer::CreateForDeletionDialog(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

AST · строки 97–100

```
99 Возвращает MakeShared<Private::FDeleteDialogSessionHistoryController>(MoveTemp(SessionId), MoveTemp(SyncServer), MoveTemp(Arguments))
```

<a id="sym-141257"></a>

## FArchivedSessionHistoryController::FArchivedSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.h, строка 12 · prototype

```
FArchivedSessionHistoryController::FArchivedSessionHistoryController(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

[Разбор связанной реализации](symbols-0142.md#sym-141243)

<a id="sym-141258"></a>

## FArchivedSessionHistoryController::GetSessionDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.h, строка 15 · prototype

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FArchivedSessionHistoryController::GetSessionDatabase(const FGuid & InSessionId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141244)

Комментарий исходника

```
~ Begin FServerSessionHistoryControllerBase Interface
```

<a id="sym-141259"></a>

## UE::MultiUserServer::CreateForInspector

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.h, строка 26 · prototype

```
TSharedPtr<FArchivedSessionHistoryController> UE::MultiUserServer::CreateForInspector(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

[Разбор связанной реализации](symbols-0142.md#sym-141255)

Комментарий исходника

```
Creates a controller that is supposed to use UMultiUserServerUserSettings::GetArchivedActivityBrowserColumnVisibility
```

<a id="sym-141260"></a>

## UE::MultiUserServer::CreateForDeletionDialog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/ArchivedSessionHistoryController.h, строка 29 · prototype

```
TSharedPtr<FArchivedSessionHistoryController> UE::MultiUserServer::CreateForDeletionDialog(FGuid SessionId,TSharedRef<IConcertSyncServer> SyncServer,SSessionHistory::FArguments Arguments)
```

[Разбор связанной реализации](symbols-0142.md#sym-141256)

Комментарий исходника

```
Creates a controller that is supposed to use  UMultiUserServerUserSettings::GetDeleteActivityDialogColumnVisibility
```

<a id="sym-141261"></a>

## SConcertArchivedSessionTabView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.cpp, строка 11 · function

```
void SConcertArchivedSessionTabView::Construct(const FArguments & InArgs,FName InStatusBarID)
```

AST · строки 11–25

```
13 Вызывает check(InArgs._MakeSessionHistory.IsBound() && InArgs._CanDeleteActivities.IsBound() && InArgs._CanMuteActivities.IsBound())
14 Вызывает SConcertTabViewWithManagerBase::Construct( SConcertTabViewWithManagerBase::FArguments() .ConstructUnderWindow(InArgs._ConstructUnderWindow) .ConstructUnderMajorTab(InArgs._ConstructUnderMajorTab) .CreateTabs(FCreateTabs::CreateLambda([this, &InArgs](const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout) { CreateTabs(InTabManager, InLayout, InArgs); })) .LayoutName("ConcertArchivedSessionInspector_v0.1"), InStatusBarID )
```

<a id="sym-141262"></a>

## SConcertArchivedSessionTabView::Construct::__anon22294dd60102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.cpp, строка 19 · function

```
SConcertArchivedSessionTabView::Construct::__anon22294dd60102(const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [this, &InArgs]
20 Вызывает CreateTabs(InTabManager, InLayout, InArgs)
```

<a id="sym-141263"></a>

## SConcertArchivedSessionTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.cpp, строка 27 · function

```
void SConcertArchivedSessionTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

AST · строки 27–54

```
29 Объявляет — const TSharedRef<FWorkspaceItem> WorkspaceItem = InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("ArchiveSession", "Archived Session"));
31 Вызывает InTabManager->RegisterTabSpawner(HistoryTabId, FOnSpawnTab::CreateSP(this, &SConcertArchivedSessionTabView::SpawnActivityHistory, InArgs._MakeSessionHistory, InArgs._CanDeleteActivities, InArgs._DeleteActivities, InArgs._CanMuteActivities, InArgs._MuteActivities, InArgs._CanUnmuteActivities, InArgs._UnmuteActivities )) .SetDisplayName(LOCTEXT("ActivityHistoryLabel", "History")) .SetGroup(WorkspaceItem)
42 Вызывает InLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(HistoryTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) )
```

<a id="sym-141264"></a>

## SConcertArchivedSessionTabView::SpawnActivityHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.cpp, строка 56 · function

```
TSharedRef<SDockTab> SConcertArchivedSessionTabView::SpawnActivityHistory(const FSpawnTabArgs & Args,SEditableSessionHistory::FMakeSessionHistory MakeSessionHistory,SEditableSessionHistory::FCanPerformActionOnActivities CanDeleteActivities,SEditableSessionHistory::FRequestActivitiesAction DeleteActivities,SEditableSessionHistory::FCanPerformActionOnActivities CanMuteActivities,SEditableSessionHistory::FRequestActivitiesAction MuteActivities,SEditableSessionHistory::FCanPerformActionOnActivities CanUnmuteActivities,SEditableSessionHistory::FRequestActivitiesAction UnmuteActivities)
```

AST · строки 56–80

```
66 Записывает в SessionHistory значение SNew(SEditableSessionHistory) .MakeSessionHistory(MoveTemp(MakeSessionHistory)) .CanDeleteActivities(MoveTemp(CanDeleteActivities)) .DeleteActivities(MoveTemp(DeleteActivities)) .CanMuteActivities(MoveTemp(CanMuteActivities)) .MuteActivities(MoveTemp(MuteActivities)) .CanUnmuteActivities(MoveTemp(CanUnmuteActivities)) .UnmuteActivities(MoveTemp(UnmuteActivities))
74 Возвращает SNew(SDockTab) .Label(LOCTEXT("ActivityHistoryLabel", "History")) .TabRole(PanelTab) [ SessionHistory.ToSharedRef() ]
```

<a id="sym-141265"></a>

## SConcertArchivedSessionTabView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.h, строка 19 · function

```
SConcertArchivedSessionTabView::SLATE_BEGIN_ARGS(SConcertArchivedSessionTabView)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-141266"></a>

## SConcertArchivedSessionTabView::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.h, строка 21 · prototype

```
SConcertArchivedSessionTabView::SLATE_ARGUMENT(TSharedPtr<SDockTab>,ConstructUnderMajorTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-141267"></a>

## SConcertArchivedSessionTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.h, строка 41 · prototype

```
void SConcertArchivedSessionTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141263)

<a id="sym-141268"></a>

## SConcertArchivedSessionTabView::SpawnActivityHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Archived/SConcertArchivedSessionTabView.h, строка 42 · prototype

```
TSharedRef<SDockTab> SConcertArchivedSessionTabView::SpawnActivityHistory(const FSpawnTabArgs & Args,SEditableSessionHistory::FMakeSessionHistory FMakeSessionHistory,SEditableSessionHistory::FCanPerformActionOnActivities CanDeleteActivities,SEditableSessionHistory::FRequestActivitiesAction DeleteActivities,SEditableSessionHistory::FCanPerformActionOnActivities CanMuteActivities,SEditableSessionHistory::FRequestActivitiesAction MuteActivities,SEditableSessionHistory::FCanPerformActionOnActivities CanUnmuteActivities,SEditableSessionHistory::FRequestActivitiesAction UnmuteActivities)
```

[Разбор связанной реализации](symbols-0142.md#sym-141264)

<a id="sym-141269"></a>

## UE::ConcertServerUI::Private::GetSessionName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 15 · function

```
TOptional<FString> UE::ConcertServerUI::Private::GetSessionName(const TSharedRef<IConcertSyncServer> & SyncServer,const FGuid SessionId)
```

AST · строки 15–26

```
17 Если (const TSharedPtr<IConcertServerSession> LiveSessionInfo = SyncServer->GetConcertServer()->GetLiveSession(SessionId))
19   Возвращает LiveSessionInfo->GetSessionInfo().SessionName
21 Если (const TOptional<FConcertSessionInfo> ArchivedSessionInfo = SyncServer->GetConcertServer()->GetArchivedSessionInfo(SessionId))
23   Возвращает ArchivedSessionInfo->SessionName
25 Возвращает {}
```

<a id="sym-141270"></a>

## FConcertSessionTabBase::FConcertSessionTabBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 29 · function

```
FConcertSessionTabBase::FConcertSessionTabBase(FGuid InspectedSessionID,TSharedRef<IConcertSyncServer> SyncServer)
```

AST · строки 29–32

```
30 Инициализирует — : InspectedSessionID(MoveTemp(InspectedSessionID)) , SyncServer(MoveTemp(SyncServer))
32 Пустое тело функции.
```

<a id="sym-141271"></a>

## FConcertSessionTabBase::~FConcertSessionTabBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 34 · function

```
FConcertSessionTabBase::~FConcertSessionTabBase()
```

AST · строки 34–42

```
36 Объявляет — const TSharedRef<FGlobalTabmanager>& TabManager = FGlobalTabmanager::Get();
37 Объявляет — const FTabId TabId { *GetTabId() };
38 Если (const TSharedPtr<SDockTab> TabStack = TabManager->FindExistingLiveTab(TabId))
40   Вызывает TabStack->RequestCloseTab()
```

<a id="sym-141272"></a>

## FConcertSessionTabBase::OpenSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 44 · function

```
void FConcertSessionTabBase::OpenSessionTab()
```

AST · строки 44–61

```
46 Объявляет — const TSharedRef<FGlobalTabmanager>& TabManager = FGlobalTabmanager::Get();
47 Объявляет — const FTabId TabId { *GetTabId() };
49 Вызывает EnsureInitDockTab()
50 Если (TabManager->FindExistingLiveTab(TabId))
52   Вызывает TabManager->DrawAttention(DockTab.ToSharedRef())
54 Иначе
56   Объявляет — const FTabManager::FLastMajorOrNomadTab Search(ConcertServerTabs::GetSessionBrowserTabId());
57   Вызывает TabManager->InsertNewDocumentTab(*GetTabId(), Search, DockTab.ToSharedRef())
59   Вызывает OnOpenTab()
```

<a id="sym-141273"></a>

## FConcertSessionTabBase::EnsureInitDockTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 63 · function

```
void FConcertSessionTabBase::EnsureInitDockTab()
```

AST · строки 63–80

```
65 Если (!DockTab.IsValid())
67   Записывает в DockTab значение SNew(SDockTab) .Label_Lambda([this]() { return FText::FromString( UE::ConcertServerUI::Private::GetSessionName(SyncServer, GetSessionID()) .Get(TEXT("Error getting name")) ); }) .TabRole(MajorTab)
77   Вызывает DockTab->SetTabIcon(GetTabIconBrush())
78   Вызывает CreateDockContent(DockTab.ToSharedRef())
```

<a id="sym-141274"></a>

## FConcertSessionTabBase::EnsureInitDockTab::__anon10c6a1080102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.cpp, строка 69 · function

```
FConcertSessionTabBase::EnsureInitDockTab::__anon10c6a1080102()
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [this]
70 Возвращает FText::FromString( UE::ConcertServerUI::Private::GetSessionName(SyncServer, GetSessionID()) .Get(TEXT("Error getting name")) )
```

<a id="sym-141275"></a>

## FConcertSessionTabBase::FConcertSessionTabBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 18 · prototype

```
FConcertSessionTabBase::FConcertSessionTabBase(FGuid InspectedSessionID,TSharedRef<IConcertSyncServer> SyncServer)
```

[Разбор связанной реализации](symbols-0142.md#sym-141270)

<a id="sym-141276"></a>

## FConcertSessionTabBase::~FConcertSessionTabBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 19 · prototype

```
FConcertSessionTabBase::~FConcertSessionTabBase()
```

[Разбор связанной реализации](symbols-0142.md#sym-141271)

<a id="sym-141277"></a>

## FConcertSessionTabBase::OpenSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 22 · prototype

```
void FConcertSessionTabBase::OpenSessionTab()
```

[Разбор связанной реализации](symbols-0142.md#sym-141272)

Комментарий исходника

```
Opens or draws attention to the given tab
```

<a id="sym-141278"></a>

## FConcertSessionTabBase::CreateDockContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 26 · prototype

```
void FConcertSessionTabBase::CreateDockContent(const TSharedRef<SDockTab> & DockTab)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141279"></a>

## FConcertSessionTabBase::GetTabIconBrush

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 27 · prototype

```
const FSlateBrush * FConcertSessionTabBase::GetTabIconBrush() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141280"></a>

## FConcertSessionTabBase::OnOpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 28 · prototype

```
void FConcertSessionTabBase::OnOpenTab()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141281"></a>

## FConcertSessionTabBase::GetSessionID

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 30 · function

```
FGuid FConcertSessionTabBase::GetSessionID() const
```

AST · строки 30–30

```
30 Возвращает InspectedSessionID
```

<a id="sym-141282"></a>

## FConcertSessionTabBase::GetTabId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 32 · function

```
FString FConcertSessionTabBase::GetTabId() const
```

AST · строки 32–32

```
32 Возвращает GetSessionID().ToString()
```

<a id="sym-141283"></a>

## FConcertSessionTabBase::GetSyncServer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 33 · function

```
const TSharedRef<IConcertSyncServer> & FConcertSessionTabBase::GetSyncServer() const
```

Границы Ctags · строки 33–33

```
33 Возвращает SyncServer
```

<a id="sym-141284"></a>

## FConcertSessionTabBase::EnsureInitDockTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ConcertSessionTabBase.h, строка 47 · prototype

```
void FConcertSessionTabBase::EnsureInitDockTab()
```

[Разбор связанной реализации](symbols-0142.md#sym-141273)

Комментарий исходника

```
Inits DockTab if it has not yet been inited
```

<a id="sym-141285"></a>

## FLiveConcertSessionTab::FLiveConcertSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.cpp, строка 13 · function

```
FLiveConcertSessionTab::FLiveConcertSessionTab(TSharedRef<IConcertServerSession> InInspectedSession,TSharedRef<IConcertSyncServer> InSyncServer,TAttribute<TSharedRef<SWindow>> InConstructUnderWindow,FShowConnectedClients InOnConnectedClientsClicked)
```

AST · строки 13–20

```
14 Инициализирует — : FConcertSessionTabBase(InInspectedSession->GetSessionInfo().SessionId, InSyncServer) , InspectedSession(MoveTemp(InInspectedSession)) , ConstructUnderWindow(MoveTemp(InConstructUnderWindow)) , OnConnectedClientsClicked(MoveTemp(InOnConnectedClientsClicked)) , SessionHistoryController(MakeShared<FLiveServerSessionHistoryController>(InspectedSession, InSyncServer)) , PackageViewerController(MakeShared<FConcertSessionPackageViewerController>(InspectedSession, InSyncServer))
20 Пустое тело функции.
```

<a id="sym-141286"></a>

## FLiveConcertSessionTab::CreateDockContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.cpp, строка 22 · function

```
void FLiveConcertSessionTab::CreateDockContent(const TSharedRef<SDockTab> & InDockTab)
```

AST · строки 22–37

```
24 Объявляет — const SConcertLiveSessionTabView::FRequiredWidgets WidgetArgs { InDockTab, ConstructUnderWindow.Get(), SessionHistoryController->GetSessionHistory(), PackageViewerController->GetPackageViewer() };
31 Вызывает InDockTab->SetContent( SNew(SConcertLiveSessionTabView, WidgetArgs, *GetTabId()) .OnConnectedClientsClicked_Lambda([this]() { OnConnectedClientsClicked.ExecuteIfBound(InspectedSession); }))
```

<a id="sym-141287"></a>

## FLiveConcertSessionTab::CreateDockContent::__anon1a52193c0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.cpp, строка 34 · function

```
FLiveConcertSessionTab::CreateDockContent::__anon1a52193c0102()
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [this]
35 Вызывает OnConnectedClientsClicked.ExecuteIfBound(InspectedSession)
```

<a id="sym-141288"></a>

## FLiveConcertSessionTab::GetTabIconBrush

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.cpp, строка 39 · function

```
const FSlateBrush * FLiveConcertSessionTab::GetTabIconBrush() const
```

AST · строки 39–42

```
41 Возвращает FConcertFrontendStyle::Get()->GetBrush("Concert.ActiveSession.Icon")
```

<a id="sym-141289"></a>

## FLiveConcertSessionTab::OnOpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.cpp, строка 44 · function

```
void FLiveConcertSessionTab::OnOpenTab()
```

AST · строки 44–48

```
46 Вызывает SessionHistoryController->ReloadActivities()
47 Вызывает PackageViewerController->ReloadActivities()
```

<a id="sym-141290"></a>

## FLiveConcertSessionTab::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.h, строка 23 · prototype

```
FLiveConcertSessionTab::DECLARE_DELEGATE_OneParam(FShowConnectedClients,const TSharedRef<IConcertServerSession> &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FShowConnectedClients,const TSharedRef<IConcertServerSession> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141291"></a>

## FLiveConcertSessionTab::FLiveConcertSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.h, строка 25 · prototype

```
FLiveConcertSessionTab::FLiveConcertSessionTab(TSharedRef<IConcertServerSession> InspectedSession,TSharedRef<IConcertSyncServer> SyncServer,TAttribute<TSharedRef<SWindow>> ConstructUnderWindow,FShowConnectedClients OnConnectedClientsClicked)
```

[Разбор связанной реализации](symbols-0142.md#sym-141285)

<a id="sym-141292"></a>

## FLiveConcertSessionTab::CreateDockContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.h, строка 34 · prototype

```
void FLiveConcertSessionTab::CreateDockContent(const TSharedRef<SDockTab> & InDockTab)
```

[Разбор связанной реализации](symbols-0142.md#sym-141286)

Комментарий исходника

```
~ Begin FAbstractConcertSessionTab Interface
```

<a id="sym-141293"></a>

## FLiveConcertSessionTab::GetTabIconBrush

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.h, строка 35 · prototype

```
const FSlateBrush * FLiveConcertSessionTab::GetTabIconBrush() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141288)

<a id="sym-141294"></a>

## FLiveConcertSessionTab::OnOpenTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveConcertSessionTab.h, строка 36 · prototype

```
void FLiveConcertSessionTab::OnOpenTab()
```

[Разбор связанной реализации](symbols-0142.md#sym-141289)

<a id="sym-141295"></a>

## UE::MultiUserServer::Private::MakeLiveTabSessionHistoryArguments

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 13 · function

```
SSessionHistory::FArguments UE::MultiUserServer::Private::MakeLiveTabSessionHistoryArguments()
```

AST · строки 13–21

```
15 Возвращает SSessionHistory::FArguments() .ColumnVisibilitySnapshot(UMultiUserServerColumnVisibilitySettings::GetSettings()->GetLiveActivityBrowserColumnVisibility()) .SaveColumnVisibilitySnapshot_Lambda([](const FColumnVisibilitySnapshot& Snapshot) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetLiveActivityBrowserColumnVisibility(Snapshot); })
```

<a id="sym-141296"></a>

## UE::MultiUserServer::Private::MakeLiveTabSessionHistoryArguments::__anon5d5a85240102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 18 · function

```
UE::MultiUserServer::Private::MakeLiveTabSessionHistoryArguments::__anon5d5a85240102(const FColumnVisibilitySnapshot& Snapshot)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetLiveActivityBrowserColumnVisibility(Snapshot)
```

<a id="sym-141297"></a>

## FLiveServerSessionHistoryController::FLiveServerSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 24 · function

```
FLiveServerSessionHistoryController::FLiveServerSessionHistoryController(TSharedRef<IConcertServerSession> InInspectedSession,TSharedRef<IConcertSyncServer> InSyncServer)
```

AST · строки 24–35

```
25 Инициализирует — : FServerSessionHistoryControllerBase(InInspectedSession->GetId(), UE::MultiUserServer::Private::MakeLiveTabSessionHistoryArguments()) , SyncServer(MoveTemp(InSyncServer))
28 Вызывает ReloadActivities()
29 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnLiveActivityBrowserColumnVisibility().AddRaw(this, &FLiveServerSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated)
31 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(GetSessionId()))
33   Вызывает (*Database)->OnActivityProduced().AddRaw(this, &FLiveServerSessionHistoryController::OnSessionProduced)
```

<a id="sym-141298"></a>

## FLiveServerSessionHistoryController::~FLiveServerSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 37 · function

```
FLiveServerSessionHistoryController::~FLiveServerSessionHistoryController()
```

AST · строки 37–47

```
39 Если (UMultiUserServerColumnVisibilitySettings* Settings = UMultiUserServerColumnVisibilitySettings::GetSettings(); IsValid(Settings))
41   Вызывает Settings->OnLiveActivityBrowserColumnVisibility().RemoveAll(this)
43 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(GetSessionId()))
45   Вызывает (*Database)->OnActivityProduced().RemoveAll(this)
```

<a id="sym-141299"></a>

## FLiveServerSessionHistoryController::GetSessionDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 49 · function

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FLiveServerSessionHistoryController::GetSessionDatabase(const FGuid & InSessionId) const
```

Возвращает результат SyncServer->GetLiveSessionDatabase с аргументами InSessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает SyncServer->GetLiveSessionDatabase(InSessionId)
```

<a id="sym-141300"></a>

## FLiveServerSessionHistoryController::OnSessionProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 54 · function

```
void FLiveServerSessionHistoryController::OnSessionProduced(const FConcertSyncActivity & ProducedActivity)
```

Передаёт управление ReloadActivities без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает ReloadActivities()
```

<a id="sym-141301"></a>

## FLiveServerSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.cpp, строка 59 · function

```
void FLiveServerSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

AST · строки 59–62

```
61 Вызывает GetSessionHistory()->OnColumnVisibilitySettingsChanged(NewValue)
```

<a id="sym-141302"></a>

## FLiveServerSessionHistoryController::FLiveServerSessionHistoryController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.h, строка 20 · prototype

```
FLiveServerSessionHistoryController::FLiveServerSessionHistoryController(TSharedRef<IConcertServerSession> InspectedSession,TSharedRef<IConcertSyncServer> SyncServer)
```

[Разбор связанной реализации](symbols-0142.md#sym-141297)

<a id="sym-141303"></a>

## FLiveServerSessionHistoryController::GetSessionDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.h, строка 26 · prototype

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FLiveServerSessionHistoryController::GetSessionDatabase(const FGuid & InSessionId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141299)

Комментарий исходника

```
~ Begin FServerSessionHistoryControllerBase Interface
```

<a id="sym-141304"></a>

## FLiveServerSessionHistoryController::OnSessionProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.h, строка 33 · prototype

```
void FLiveServerSessionHistoryController::OnSessionProduced(const FConcertSyncActivity & ProducedActivity)
```

[Разбор связанной реализации](symbols-0142.md#sym-141300)

<a id="sym-141305"></a>

## FLiveServerSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/LiveServerSessionHistoryController.h, строка 34 · prototype

```
void FLiveServerSessionHistoryController::OnActivityListColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

[Разбор связанной реализации](symbols-0142.md#sym-141301)

<a id="sym-141306"></a>

## FConcertSessionPackageViewerController::FConcertSessionPackageViewerController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 13 · function

```
FConcertSessionPackageViewerController::FConcertSessionPackageViewerController(TSharedRef<IConcertServerSession> InInspectedSession,TSharedRef<IConcertSyncServer> InSyncServer)
```

AST · строки 13–25

```
14 Инициализирует — : InspectedSession(MoveTemp(InInspectedSession)) , SyncServer(MoveTemp(InSyncServer)) , PackageViewer(MakePackageViewer())
18 Вызывает ReloadActivities()
19 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->OnLiveSessionContentColumnVisibility().AddRaw(this, &FConcertSessionPackageViewerController::OnSessionContentColumnVisibilitySettingsUpdated)
21 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId()))
23   Вызывает (*Database)->OnActivityProduced().AddRaw(this, &FConcertSessionPackageViewerController::OnSessionProduced)
```

<a id="sym-141307"></a>

## FConcertSessionPackageViewerController::~FConcertSessionPackageViewerController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 27 · function

```
FConcertSessionPackageViewerController::~FConcertSessionPackageViewerController()
```

AST · строки 27–38

```
29 Если (UMultiUserServerColumnVisibilitySettings* Settings = UMultiUserServerColumnVisibilitySettings::GetSettings(); IsValid(Settings))
31   Вызывает Settings->OnLiveSessionContentColumnVisibility().RemoveAll(this)
34 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId()))
36   Вызывает (*Database)->OnActivityProduced().RemoveAll(this)
```

<a id="sym-141308"></a>

## FConcertSessionPackageViewerController::ReloadActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 40 · function

```
void FConcertSessionPackageViewerController::ReloadActivities() const
```

AST · строки 40–78

```
42 Вызывает PackageViewer->ResetActivityList()
44 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId()))
46   Операция — struct FPackageActivity { FConcertSessionActivity Activity; FConcertSyncPackageEventData PackageData; }
52   Объявляет — TMap<FName, FPackageActivity> LatestPackageActivities;
53   Вызывает (*Database)->EnumeratePackageActivities([this, &LatestPackageActivities](FConcertSyncActivity&& BasePart, FConcertSyncPackageEventData& EventData) { FStructOnScope ActivitySummary; if (BasePart.EventSummary.GetPayload(ActivitySummary)) { FPackageActivity Activity{ { BasePart, ActivitySummary }, EventData }; const bool bWasRenamed = Activity.PackageData.MetaData.PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed; if (bWasRenamed) { LatestPackageActivities.Remove(EventData.MetaData.PackageInfo.PackageName); LatestPackageActivities.Emplace(EventData.MetaData.PackageInfo.NewPackageName, MoveTemp(Activity)); } else { LatestPackageActivities.Emplace(EventData.MetaData.PackageInfo.PackageName, MoveTemp(Activity)); } } return EBreakBehavior::Continue; })
73   Цикл — for (auto ActivityIt = LatestPackageActivities.CreateIterator(); ActivityIt; ++ActivityIt)
75     Вызывает PackageViewer->AppendActivity(MoveTemp(ActivityIt->Value.Activity))
```

<a id="sym-141309"></a>

## FConcertSessionPackageViewerController::ReloadActivities::__anon7c4ab8a40102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 54 · function

```
FConcertSessionPackageViewerController::ReloadActivities::__anon7c4ab8a40102(FConcertSyncActivity&& BasePart, FConcertSyncPackageEventData& EventData)
```

Лямбда AST · строки 54–71

```
53 Захват лямбды — [this, &LatestPackageActivities]
55 Объявляет — FStructOnScope ActivitySummary;
56 Если (BasePart.EventSummary.GetPayload(ActivitySummary))
58   Объявляет — FPackageActivity Activity{ { BasePart, ActivitySummary }, EventData };
59   Объявляет — const bool bWasRenamed = Activity.PackageData.MetaData.PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed;
60   Если (bWasRenamed)
62     Вызывает LatestPackageActivities.Remove(EventData.MetaData.PackageInfo.PackageName)
63     Вызывает LatestPackageActivities.Emplace(EventData.MetaData.PackageInfo.NewPackageName, MoveTemp(Activity))
65   Иначе
67     Вызывает LatestPackageActivities.Emplace(EventData.MetaData.PackageInfo.PackageName, MoveTemp(Activity))
70 Возвращает EBreakBehavior::Continue
```

<a id="sym-141310"></a>

## FConcertSessionPackageViewerController::MakePackageViewer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 80 · function

```
TSharedRef<SConcertSessionPackageViewer> FConcertSessionPackageViewerController::MakePackageViewer() const
```

AST · строки 80–86

```
82 Возвращает SNew(SConcertSessionPackageViewer) .GetClientInfo_Raw(this, &FConcertSessionPackageViewerController::GetClientInfo) .GetPackageEvent_Raw(this, &FConcertSessionPackageViewerController::GetPackageEvent) .GetSizeOfPackageActivity_Raw(this, &FConcertSessionPackageViewerController::GetSizeOfPackageEvent)
```

<a id="sym-141311"></a>

## FConcertSessionPackageViewerController::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 88 · function

```
TOptional<FConcertClientInfo> FConcertSessionPackageViewerController::GetClientInfo(FGuid ClientId) const
```

AST · строки 88–97

```
90 Объявляет — const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId());
91 Объявляет — FConcertSyncEndpointData Result;
92 Если (Database && (*Database)->GetEndpoint(ClientId, Result))
94   Возвращает Result.ClientInfo
96 Возвращает {}
```

<a id="sym-141312"></a>

## FConcertSessionPackageViewerController::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 99 · function

```
bool FConcertSessionPackageViewerController::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

AST · строки 99–106

```
101 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId()))
103   Возвращает (*Database)->GetPackageEventMetaData(Activity.Activity.EventId, OutPackageEvent.PackageRevision, OutPackageEvent.PackageInfo)
105 Возвращает false
```

<a id="sym-141313"></a>

## FConcertSessionPackageViewerController::GetSizeOfPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 108 · function

```
TOptional<int64> FConcertSessionPackageViewerController::GetSizeOfPackageEvent(const FConcertSessionActivity & Activity) const
```

AST · строки 108–127

```
110 Объявляет — const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = SyncServer->GetLiveSessionDatabase(InspectedSession->GetId());
111 Если (!Database)
113   Возвращает {}
116 Объявляет — const TSet<EConcertPackageUpdateType> PackageTypesWithSize { EConcertPackageUpdateType::Added, EConcertPackageUpdateType::Renamed, EConcertPackageUpdateType::Saved };
117 Объявляет — FConcertSyncPackageEventMetaData PackageEventMetaData;
118 Если ((*Database)->GetPackageEventMetaData(Activity.Activity.EventId, PackageEventMetaData.PackageRevision, PackageEventMetaData.PackageInfo) ; PackageTypesWithSize.Contains(PackageEventMetaData.PackageInfo.PackageUpdateType))
121   Объявляет — const FName PackageName = PackageEventMetaData.PackageInfo.PackageUpdateType == EConcertPackageUpdateType::Renamed ? PackageEventMetaData.PackageInfo.NewPackageName : PackageEventMetaData.PackageInfo.PackageName;
124   Возвращает (*Database)->GetPackageSizeForRevision(PackageName)
126 Возвращает {}
```

<a id="sym-141314"></a>

## FConcertSessionPackageViewerController::OnSessionProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 129 · function

```
void FConcertSessionPackageViewerController::OnSessionProduced(const FConcertSyncActivity & ProducedActivity) const
```

AST · строки 129–135

```
131 Если (ProducedActivity.EventType == EConcertSyncActivityEventType::Package)
133   Вызывает ReloadActivities()
```

<a id="sym-141315"></a>

## FConcertSessionPackageViewerController::OnSessionContentColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.cpp, строка 137 · function

```
void FConcertSessionPackageViewerController::OnSessionContentColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

AST · строки 137–140

```
139 Вызывает GetPackageViewer()->OnColumnVisibilitySettingsChanged(NewValue)
```

<a id="sym-141316"></a>

## FConcertSessionPackageViewerController::FConcertSessionPackageViewerController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 24 · prototype

```
FConcertSessionPackageViewerController::FConcertSessionPackageViewerController(TSharedRef<IConcertServerSession> InspectedSession,TSharedRef<IConcertSyncServer> SyncServer)
```

[Разбор связанной реализации](symbols-0142.md#sym-141306)

<a id="sym-141317"></a>

## FConcertSessionPackageViewerController::~FConcertSessionPackageViewerController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 25 · prototype

```
FConcertSessionPackageViewerController::~FConcertSessionPackageViewerController()
```

[Разбор связанной реализации](symbols-0142.md#sym-141307)

<a id="sym-141318"></a>

## FConcertSessionPackageViewerController::ReloadActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 27 · prototype

```
void FConcertSessionPackageViewerController::ReloadActivities() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141308)

<a id="sym-141319"></a>

## FConcertSessionPackageViewerController::GetPackageViewer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 28 · function

```
TSharedRef<SConcertSessionPackageViewer> FConcertSessionPackageViewerController::GetPackageViewer() const
```

AST · строки 28–28

```
28 Возвращает PackageViewer
```

<a id="sym-141320"></a>

## FConcertSessionPackageViewerController::MakePackageViewer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 38 · prototype

```
TSharedRef<SConcertSessionPackageViewer> FConcertSessionPackageViewerController::MakePackageViewer() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141310)

<a id="sym-141321"></a>

## FConcertSessionPackageViewerController::GetClientInfo

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 40 · prototype

```
TOptional<FConcertClientInfo> FConcertSessionPackageViewerController::GetClientInfo(FGuid ClientId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141311)

<a id="sym-141322"></a>

## FConcertSessionPackageViewerController::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 41 · prototype

```
bool FConcertSessionPackageViewerController::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141312)

<a id="sym-141323"></a>

## FConcertSessionPackageViewerController::GetSizeOfPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 42 · prototype

```
TOptional<int64> FConcertSessionPackageViewerController::GetSizeOfPackageEvent(const FConcertSessionActivity & Activity) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141313)

<a id="sym-141324"></a>

## FConcertSessionPackageViewerController::OnSessionProduced

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 43 · prototype

```
void FConcertSessionPackageViewerController::OnSessionProduced(const FConcertSyncActivity & ProducedActivity) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141314)

<a id="sym-141325"></a>

## FConcertSessionPackageViewerController::OnSessionContentColumnVisibilitySettingsUpdated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/ConcertSessionPackageViewerController.h, строка 45 · prototype

```
void FConcertSessionPackageViewerController::OnSessionContentColumnVisibilitySettingsUpdated(const FColumnVisibilitySnapshot & NewValue)
```

[Разбор связанной реализации](symbols-0142.md#sym-141315)

<a id="sym-141326"></a>

## UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 24 · function

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn(FName ColumnId,FText Label,int32 Width,EPredefinedPackageColumnOrder SortOrder,FGetNumericValueFromPackageActivity GetterFunc,FFormatString FormatFunc)
```

AST · строки 24–61

```
32 Возвращает FActivityColumn( SHeaderRow::Column(ColumnId) .DefaultLabel(Label) .FillSized(Width) ) .ColumnSortOrder(static_cast<int32>(SortOrder)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([GetterFunc, FormatFunc](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { Slot .HAlign(HAlign_Center) .Padding(1) [ SNew(STextBlock) .Text_Lambda([GetterFunc, FormatFunc, WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]() { const TSharedPtr<FConcertSessionActivity> PinnedActivity = WeakActivity.Pin(); check(PinnedActivity); const TOptional<int64> Size = GetterFunc.Execute(*PinnedActivity.Get()); return FText::FromString(Size ? FormatFunc(*Size) : TEXT("n/a")); }) .HighlightText(Owner->GetHighlightText()) ]; })) .PopulateSearchString(FActivityColumn::FPopulateSearchString::CreateLambda([GetterFunc, FormatFunc](const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings) { const TOptional<int64> Size = GetterFunc.Execute(Activity); const FString Text = Size ? FormatFunc(*Size) : FString(TEXT("n/a")); OutSearchStrings.Add(Text); }))
```

<a id="sym-141327"></a>

## UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 39 · function

```
UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0102(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 39–54

```
38 Захват лямбды — [GetterFunc, FormatFunc]
40 Операция — Slot .HAlign(HAlign_Center) .Padding(1) [ SNew(STextBlock) .Text_Lambda([GetterFunc, FormatFunc, WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]() { const TSharedPtr<FConcertSessionActivity> PinnedActivity = WeakActivity.Pin(); check(PinnedActivity); const TOptional<int64> Size = GetterFunc.Execute(*PinnedActivity.Get()); return FText::FromString(Size ? FormatFunc(*Size) : TEXT("n/a")); }) .HighlightText(Owner->GetHighlightText()) ]
```

<a id="sym-141328"></a>

## UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0102::__anon38a82eaf0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 46 · function

```
UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0102::__anon38a82eaf0202()
```

Лямбда AST · строки 46–51

```
45 Захват лямбды — [GetterFunc, FormatFunc, WeakActivity = TWeakPtr<FConcertSessionActivity>(Activity)]
47 Объявляет — const TSharedPtr<FConcertSessionActivity> PinnedActivity = WeakActivity.Pin();
48 Вызывает check(PinnedActivity)
49 Объявляет — const TOptional<int64> Size = GetterFunc.Execute(*PinnedActivity.Get());
50 Возвращает FText::FromString(Size ? FormatFunc(*Size) : TEXT("n/a"))
```

<a id="sym-141329"></a>

## UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 56 · function

```
UE::MultiUserServer::PackageViewerColumns::CreateNumericColumn::__anon38a82eaf0302(const TSharedRef<SConcertSessionActivities>& Owner, const FConcertSessionActivity& Activity, TArray<FString>& OutSearchStrings)
```

Лямбда AST · строки 56–60

```
55 Захват лямбды — [GetterFunc, FormatFunc]
57 Объявляет — const TOptional<int64> Size = GetterFunc.Execute(Activity);
58 Объявляет — const FString Text = Size ? FormatFunc(*Size) : FString(TEXT("n/a"));
59 Вызывает OutSearchStrings.Add(Text)
```

<a id="sym-141330"></a>

## UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 64 · function

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn(FGetPackageUpdateType GetPackageUpdateTypeFunc)
```

Границы Ctags · строки 64–122

```
66 Возвращает FActivityColumn( SHeaderRow::Column(PackageUpdateTypeColumnId) .HeaderContent() [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(FConcertServerStyle::Get().GetBrush("Concert.SessionContent.ColumnHeader")) ] ] .FixedWidth(22) // Cannot be hidden .ShouldGenerateWidget(true) ) .ColumnSortOrder(static_cast<int32>(EPredefinedPackageColumnOrder::PackageUpdateType)) .GenerateColumnWidget(FActivityColumn::FGenerateColumnWidget::CreateLambda([GetPackageUpdateTypeFunc](const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot) { if (const TOptional<EConcertPackageUpdateType> PackageUpdateType = GetPackageUpdateTypeFunc.Execute(Activity.Get())) { const TMap<EConcertPackageUpdateType, FName> PackageIcons { { EConcertPackageUpdateType::Added, TEXT("Concert.SessionContent.PackageAdded") }, { EConcertPackageUpdateType::Deleted, TEXT("Concert.SessionContent.PackageDeleted") }, { EConcertPackageUpdateType::Renamed, TEXT("Concert.SessionContent.PackageRenamed") }, { EConcertPackageUpdateType::Saved, TEXT("Concert.SessionContent.PackageSaved") }, // This one is not expected to be found but it's here for safety
					{ EConcertPackageUpdateType::Dummy, TEXT("Concert.SessionContent.ColumnHeader")}
				};
				const TMap<EConcertPackageUpdateType, FText> ToolTips {
					{ EConcertPackageUpdateType::Added, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Added", "Added packaged") },
					{ EConcertPackageUpdateType::Deleted, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Deleted", "Deleted package") },
					{ EConcertPackageUpdateType::Renamed, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Renamed", "Renamed package") },
					{ EConcertPackageUpdateType::Saved, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Saved", "Saved package") },
					
					// This one is not expected to be found but it's here for safety { EConcertPackageUpdateType::Dummy, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Dummy", "Dummy") } }; static_assert(static_cast<int32>(EConcertPackageUpdateType::Count) == 5, "You must update this TMap when you update EConcertPackageUpdateType."); Slot .HAlign(HAlign_Center) .Padding(1) [ SNew(SImage) .Image(FConcertServerStyle::Get().GetBrush(PackageIcons[*PackageUpdateType])) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ToolTipText(ToolTips[*PackageUpdateType]) ]; } else { checkNoEntry(); Slot[SNullWidget::NullWidget]; } }))
```

<a id="sym-141331"></a>

## UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn::__anon38a82eaf0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 83 · function

```
UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn::__anon38a82eaf0402(const TSharedRef<SConcertSessionActivities>& Owner, const TSharedRef<FConcertSessionActivity>& Activity, SOverlay::FScopedWidgetSlotArguments& Slot)
```

Лямбда AST · строки 83–121

```
82 Захват лямбды — [GetPackageUpdateTypeFunc]
84 Если (const TOptional<EConcertPackageUpdateType> PackageUpdateType = GetPackageUpdateTypeFunc.Execute(Activity.Get()))
86   Объявляет — const TMap<EConcertPackageUpdateType, FName> PackageIcons { { EConcertPackageUpdateType::Added, TEXT("Concert.SessionContent.PackageAdded") }, { EConcertPackageUpdateType::Deleted, TEXT("Concert.SessionContent.PackageDeleted") }, { EConcertPackageUpdateType::Renamed, TEXT("Concert.SessionContent.PackageRenamed") }, { EConcertPackageUpdateType::Saved, TEXT("Concert.SessionContent.PackageSaved") }, // This one is not expected to be found but it's here for safety { EConcertPackageUpdateType::Dummy, TEXT("Concert.SessionContent.ColumnHeader")} };
95   Объявляет — const TMap<EConcertPackageUpdateType, FText> ToolTips { { EConcertPackageUpdateType::Added, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Added", "Added packaged") }, { EConcertPackageUpdateType::Deleted, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Deleted", "Deleted package") }, { EConcertPackageUpdateType::Renamed, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Renamed", "Renamed package") }, { EConcertPackageUpdateType::Saved, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Saved", "Saved package") }, // This one is not expected to be found but it's here for safety { EConcertPackageUpdateType::Dummy, LOCTEXT("PackageUpdateTypeColumn.Tooltip.Dummy", "Dummy") } };
104   Операция — static_assert(static_cast<int32>(EConcertPackageUpdateType::Count) == 5, "You must update this TMap when you update EConcertPackageUpdateType.");
106   Операция — Slot .HAlign(HAlign_Center) .Padding(1) [ SNew(SImage) .Image(FConcertServerStyle::Get().GetBrush(PackageIcons[*PackageUpdateType])) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ToolTipText(ToolTips[*PackageUpdateType]) ]
116 Иначе
118   Вызывает checkNoEntry()
119   Операция — Slot[SNullWidget::NullWidget]
```

<a id="sym-141332"></a>

## UE::MultiUserServer::PackageViewerColumns::SizeColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 124 · function

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::SizeColumn(FGetSizeOfPackageActivity GetEventDataFunc)
```

Границы Ctags · строки 124–137

```
126 Возвращает CreateNumericColumn( SizeColumnId, LOCTEXT("Size", "Size"), 80, EPredefinedPackageColumnOrder::Size, GetEventDataFunc, [](int64 Number) { const FNumericUnit<int64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Number, EUnit::Bytes); return FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units)); })
```

<a id="sym-141333"></a>

## UE::MultiUserServer::PackageViewerColumns::SizeColumn::__anon38a82eaf0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 133 · function

```
UE::MultiUserServer::PackageViewerColumns::SizeColumn::__anon38a82eaf0502(int64 Number)
```

Лямбда AST · строки 133–136

```
132 Захват лямбды — []
134 Объявляет — const FNumericUnit<int64> Unit = FUnitConversion::QuantizeUnitsToBestFit(Number, EUnit::Bytes);
135 Возвращает FString::Printf(TEXT("%lld %s"), Unit.Value, FUnitConversion::GetUnitDisplayString(Unit.Units))
```

<a id="sym-141334"></a>

## UE::MultiUserServer::PackageViewerColumns::VersionColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 139 · function

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::VersionColumn(FGetVersionOfPackageActivity GetEventDataFunc)
```

Границы Ctags · строки 139–151

```
141 Возвращает CreateNumericColumn( VersionColumnId, LOCTEXT("Version", "Version"), 80, EPredefinedPackageColumnOrder::Version, GetEventDataFunc, [](int64 Number) { return FString::Printf(TEXT("%lld"), Number); })
```

<a id="sym-141335"></a>

## UE::MultiUserServer::PackageViewerColumns::VersionColumn::__anon38a82eaf0602

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.cpp, строка 148 · function

```
UE::MultiUserServer::PackageViewerColumns::VersionColumn::__anon38a82eaf0602(int64 Number)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает FString::Printf(TEXT("%lld"), Number)
```

<a id="sym-141336"></a>

## UE::MultiUserServer::PackageViewerColumns::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.h, строка 14 · prototype

```
UE::MultiUserServer::PackageViewerColumns::DECLARE_DELEGATE_RetVal_OneParam(TOptional<EConcertPackageUpdateType>,FGetPackageUpdateType,const FConcertSessionActivity &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EConcertPackageUpdateType>,FGetPackageUpdateType,const FConcertSessionActivity &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141337"></a>

## UE::MultiUserServer::PackageViewerColumns::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.h, строка 15 · prototype

```
UE::MultiUserServer::PackageViewerColumns::DECLARE_DELEGATE_RetVal_OneParam(TOptional<int64>,FGetNumericValueFromPackageActivity,const FConcertSessionActivity &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<int64>,FGetNumericValueFromPackageActivity,const FConcertSessionActivity &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141338"></a>

## UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.h, строка 30 · prototype

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::PackageUpdateTypeColumn(FGetPackageUpdateType GetPackageUpdateTypeFunc)
```

[Разбор связанной реализации](symbols-0142.md#sym-141330)

<a id="sym-141339"></a>

## UE::MultiUserServer::PackageViewerColumns::SizeColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.h, строка 31 · prototype

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::SizeColumn(FGetSizeOfPackageActivity GetEventDataFunc)
```

[Разбор связанной реализации](symbols-0142.md#sym-141332)

<a id="sym-141340"></a>

## UE::MultiUserServer::PackageViewerColumns::VersionColumn

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/PackageViewerColumns.h, строка 32 · prototype

```
FActivityColumn UE::MultiUserServer::PackageViewerColumns::VersionColumn(FGetVersionOfPackageActivity GetEventDataFunc)
```

[Разбор связанной реализации](symbols-0142.md#sym-141334)

<a id="sym-141341"></a>

## SConcertSessionPackageViewer::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 14 · function

```
void SConcertSessionPackageViewer::Construct(const FArguments & InArgs)
```

AST · строки 14–88

```
16 Объявляет — using namespace UE::ConcertSharedSlate;
17 Объявляет — using namespace UE::MultiUserServer;
19 Вызывает check(InArgs._GetSizeOfPackageActivity.IsBound())
21 Записывает в ActivityListViewOptions значение MakeShared<FConcertSessionActivitiesOptions>()
22 Записывает в ActivityListViewOptions->bEnableConnectionActivityFiltering значение false
23 Записывает в ActivityListViewOptions->bEnableLockActivityFiltering значение false
24 Записывает в ActivityListViewOptions->bEnablePackageActivityFiltering значение false
25 Записывает в ActivityListViewOptions->bEnableTransactionActivityFiltering значение false
27 Вызывает SAssignNew(ActivityListView, SConcertSessionActivities) .OnGetPackageEvent(InArgs._GetPackageEvent) .OnMapActivityToClient(InArgs._GetClientInfo) .HighlightText(this, &SConcertSessionPackageViewer::HighlightSearchedText) .Columns({ PackageViewerColumns::PackageUpdateTypeColumn(PackageViewerColumns::FGetPackageUpdateType::CreateSP(this, &SConcertSessionPackageViewer::GetPackageActivityUpdateType, InArgs._GetPackageEvent)), PackageViewerColumns::SizeColumn(InArgs._GetSizeOfPackageActivity), PackageViewerColumns::VersionColumn(PackageViewerColumns::FGetVersionOfPackageActivity::CreateSP(this, &SConcertSessionPackageViewer::GetVersionOfPackageActivity, InArgs._GetPackageEvent)) }) .TimeFormat(ActivityListViewOptions.Get(), &FConcertSessionActivitiesOptions::GetTimeFormat) .ConnectionActivitiesVisibility(EVisibility::Collapsed) .LockActivitiesVisibility(EVisibility::Collapsed) .PackageActivitiesVisibility(EVisibility::Visible) .TransactionActivitiesVisibility(EVisibility::Collapsed) .ReplicationActivitiesVisibility(EVisibility::Collapsed) .DetailsAreaVisibility(EVisibility::Collapsed) .IsAutoScrollEnabled(true) .ColumnVisibilitySnapshot(UMultiUserServerColumnVisibilitySettings::GetSettings()->GetLiveSessionContentColumnVisibility()) .SaveColumnVisibilitySnapshot_Lambda([](const FColumnVisibilitySnapshot& Snapshot) { UMultiUserServerColumnVisibilitySettings::GetSettings()->SetLiveSessionContentColumnVisibility(Snapshot); })
50 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(1, 1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchHint", "Search...")) .OnTextChanged(this, &SConcertSessionPackageViewer::OnSearchTextChanged) .OnTextCommitted(this, &SConcertSessionPackageViewer::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) ] +SHorizontalBox::Slot() .AutoWidth() [ ActivityListViewOptions->MakeViewOptionsComboButton() ] ] +SVerticalBox::Slot() [ ActivityListView.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ ActivityListViewOptions->MakeStatusBar( TAttribute<int32>(ActivityListView.Get(), &SConcertSessionActivities::GetTotalActivityNum), TAttribute<int32>(ActivityListView.Get(), &SConcertSessionActivities::GetDisplayedActivityNum) ) ] ]
```

<a id="sym-141342"></a>

## SConcertSessionPackageViewer::Construct::__anon77c969130102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 46 · function

```
SConcertSessionPackageViewer::Construct::__anon77c969130102(const FColumnVisibilitySnapshot& Snapshot)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Вызывает UMultiUserServerColumnVisibilitySettings::GetSettings()->SetLiveSessionContentColumnVisibility(Snapshot)
```

<a id="sym-141343"></a>

## SConcertSessionPackageViewer::ResetActivityList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 90 · function

```
void SConcertSessionPackageViewer::ResetActivityList()
```

Передаёт управление ActivityListView->ResetActivityList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает ActivityListView->ResetActivityList()
```

<a id="sym-141344"></a>

## SConcertSessionPackageViewer::AppendActivity

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 95 · function

```
void SConcertSessionPackageViewer::AppendActivity(FConcertSessionActivity Activity)
```

AST · строки 95–99

```
97 Объявляет — const TSharedRef<FConcertSessionActivity> NewActivity = MakeShared<FConcertSessionActivity>(MoveTemp(Activity));
98 Вызывает ActivityListView->Append(NewActivity)
```

<a id="sym-141345"></a>

## SConcertSessionPackageViewer::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 101 · function

```
void SConcertSessionPackageViewer::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

Передаёт управление ActivityListView->OnColumnVisibilitySettingsChanged с аргументами ColumnSnapshot. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает ActivityListView->OnColumnVisibilitySettingsChanged(ColumnSnapshot)
```

<a id="sym-141346"></a>

## SConcertSessionPackageViewer::GetPackageActivityUpdateType

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 106 · function

```
TOptional<EConcertPackageUpdateType> SConcertSessionPackageViewer::GetPackageActivityUpdateType(const FConcertSessionActivity & Activity,SConcertSessionActivities::FGetPackageEvent GetPackageEventFunc) const
```

AST · строки 106–114

```
108 Объявляет — FConcertSyncPackageEventMetaData PackageEventMetaData;
109 Если (GetPackageEventFunc.Execute(Activity, PackageEventMetaData))
111   Возвращает PackageEventMetaData.PackageInfo.PackageUpdateType
113 Возвращает {}
```

<a id="sym-141347"></a>

## SConcertSessionPackageViewer::GetVersionOfPackageActivity

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 116 · function

```
TOptional<int64> SConcertSessionPackageViewer::GetVersionOfPackageActivity(const FConcertSessionActivity & Activity,SConcertSessionActivities::FGetPackageEvent GetPackageEventFunc) const
```

AST · строки 116–127

```
118 Объявляет — FConcertSyncPackageEventMetaData PackageEventMetaData;
119 Если (GetPackageEventFunc.Execute(Activity, PackageEventMetaData))
121   Объявляет — const TSet<EConcertPackageUpdateType> NoRevisionTypes { EConcertPackageUpdateType::Deleted, EConcertPackageUpdateType::Dummy };
122   Возвращает NoRevisionTypes.Contains(PackageEventMetaData.PackageInfo.PackageUpdateType) ? TOptional<int64>{} : PackageEventMetaData.PackageRevision
126 Возвращает {}
```

<a id="sym-141348"></a>

## SConcertSessionPackageViewer::OnSearchTextChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 129 · function

```
void SConcertSessionPackageViewer::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 129–133

```
131 Записывает в SearchedText значение InSearchText
132 Вызывает SearchBox->SetError(ActivityListView->UpdateTextFilter(InSearchText))
```

<a id="sym-141349"></a>

## SConcertSessionPackageViewer::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 135 · function

```
void SConcertSessionPackageViewer::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

AST · строки 135–141

```
137 Если (!InFilterText.EqualTo(SearchedText))
139   Вызывает OnSearchTextChanged(InFilterText)
```

<a id="sym-141350"></a>

## SConcertSessionPackageViewer::HighlightSearchedText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.cpp, строка 143 · function

```
FText SConcertSessionPackageViewer::HighlightSearchedText() const
```

AST · строки 143–146

```
145 Возвращает SearchedText
```

<a id="sym-141351"></a>

## SConcertSessionPackageViewer::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 19 · function

```
SConcertSessionPackageViewer::SLATE_BEGIN_ARGS(SConcertSessionPackageViewer)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-141352"></a>

## SConcertSessionPackageViewer::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 20 · prototype

```
SConcertSessionPackageViewer::SLATE_EVENT(SConcertSessionActivities::FGetPackageEvent,GetPackageEvent)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-141353"></a>

## SConcertSessionPackageViewer::ResetActivityList

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 27 · prototype

```
void SConcertSessionPackageViewer::ResetActivityList()
```

[Разбор связанной реализации](symbols-0142.md#sym-141343)

<a id="sym-141354"></a>

## SConcertSessionPackageViewer::AppendActivity

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 28 · prototype

```
void SConcertSessionPackageViewer::AppendActivity(FConcertSessionActivity Activity)
```

[Разбор связанной реализации](symbols-0142.md#sym-141344)

<a id="sym-141355"></a>

## SConcertSessionPackageViewer::OnColumnVisibilitySettingsChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 30 · prototype

```
void SConcertSessionPackageViewer::OnColumnVisibilitySettingsChanged(const FColumnVisibilitySnapshot & ColumnSnapshot)
```

[Разбор связанной реализации](symbols-0142.md#sym-141345)

<a id="sym-141356"></a>

## SConcertSessionPackageViewer::GetPackageActivityUpdateType

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 45 · prototype

```
TOptional<EConcertPackageUpdateType> SConcertSessionPackageViewer::GetPackageActivityUpdateType(const FConcertSessionActivity & Activity,SConcertSessionActivities::FGetPackageEvent GetPackageEventFunc) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141346)

<a id="sym-141357"></a>

## SConcertSessionPackageViewer::GetVersionOfPackageActivity

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 46 · prototype

```
TOptional<int64> SConcertSessionPackageViewer::GetVersionOfPackageActivity(const FConcertSessionActivity & Activity,SConcertSessionActivities::FGetPackageEvent GetPackageEventFunc) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141347)

<a id="sym-141358"></a>

## SConcertSessionPackageViewer::OnSearchTextChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 49 · prototype

```
void SConcertSessionPackageViewer::OnSearchTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0142.md#sym-141348)

Комментарий исходника

```
Invoked when the text in the search box widget changes.
```

<a id="sym-141359"></a>

## SConcertSessionPackageViewer::OnSearchTextCommitted

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 51 · prototype

```
void SConcertSessionPackageViewer::OnSearchTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0142.md#sym-141349)

Комментарий исходника

```
Invoked when the text in the search box widget is committed.
```

<a id="sym-141360"></a>

## SConcertSessionPackageViewer::HighlightSearchedText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/PackageViewer/SConcertSessionPackageViewer.h, строка 53 · prototype

```
FText SConcertSessionPackageViewer::HighlightSearchedText() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141350)

Комментарий исходника

```
Returns the text to highlight when the search bar has a text set.
```

<a id="sym-141361"></a>

## SConcertLiveSessionTabView::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 16 · function

```
void SConcertLiveSessionTabView::Construct(const FArguments & InArgs,const FRequiredWidgets & InRequiredArgs,FName StatusBarId)
```

AST · строки 16–45

```
18 Вызывает SConcertTabViewWithManagerBase::Construct( SConcertTabViewWithManagerBase::FArguments() .ConstructUnderWindow(InRequiredArgs.ConstructUnderWindow) .ConstructUnderMajorTab(InRequiredArgs.ConstructUnderMajorTab) .CreateTabs(FCreateTabs::CreateLambda([this, &InRequiredArgs](const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout) { CreateTabs(InTabManager, InLayout, InRequiredArgs); })) .OverlayTabs_Lambda([this, &InArgs](const TSharedRef<SWidget>& Tabs) { return SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(3.f) [ CreateToolbar(InArgs) ] +SVerticalBox::Slot() .FillHeight(1.f) [ Tabs ]; }) .LayoutName("ConcertSessionInspector_v0.3"), StatusBarId )
```

<a id="sym-141362"></a>

## SConcertLiveSessionTabView::Construct::__anona49d9d6a0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 23 · function

```
SConcertLiveSessionTabView::Construct::__anona49d9d6a0102(const TSharedRef<FTabManager>& InTabManager, const TSharedRef<FTabManager::FLayout>& InLayout)
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [this, &InRequiredArgs]
24 Вызывает CreateTabs(InTabManager, InLayout, InRequiredArgs)
```

<a id="sym-141363"></a>

## SConcertLiveSessionTabView::Construct::__anona49d9d6a0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 27 · function

```
SConcertLiveSessionTabView::Construct::__anona49d9d6a0202(const TSharedRef<SWidget>& Tabs)
```

Лямбда AST · строки 27–41

```
26 Захват лямбды — [this, &InArgs]
28 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(3.f) [ CreateToolbar(InArgs) ] +SVerticalBox::Slot() .FillHeight(1.f) [ Tabs ]
```

<a id="sym-141364"></a>

## SConcertLiveSessionTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 47 · function

```
TSharedRef<SWidget> SConcertLiveSessionTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FRequiredWidgets & InRequiredArgs)
```

AST · строки 47–80

```
49 Объявляет — const TSharedRef<FWorkspaceItem> WorkspaceItem = InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("ArchiveSession", "Live Session"));
51 Вызывает InTabManager->RegisterTabSpawner(HistoryTabId, FOnSpawnTab::CreateSP(this, &SConcertLiveSessionTabView::SpawnActivityHistory, InRequiredArgs.SessionHistory)) .SetDisplayName(LOCTEXT("ActivityHistoryLabel", "History")) .SetGroup(WorkspaceItem)
55 Вызывает InTabManager->RegisterTabSpawner(SessionContentTabId, FOnSpawnTab::CreateSP(this, &SConcertLiveSessionTabView::SpawnSessionContent, InRequiredArgs.PackageViewer)) .SetDisplayName(LOCTEXT("SessionContentLabel", "Session Content")) .SetGroup(WorkspaceItem) .SetIcon(FSlateIcon(FConcertServerStyle::GetStyleSetName(), TEXT("Concert.Icon.Package")))
60 Вызывает InLayout->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(HistoryTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(SessionContentTabId, ETabState::ClosedTab) ) )
79 Возвращает InTabManager->RestoreFrom(InLayout, InRequiredArgs.ConstructUnderWindow).ToSharedRef()
```

<a id="sym-141365"></a>

## SConcertLiveSessionTabView::SpawnActivityHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 82 · function

```
TSharedRef<SDockTab> SConcertLiveSessionTabView::SpawnActivityHistory(const FSpawnTabArgs & Args,TSharedRef<SSessionHistory> SessionHistory)
```

AST · строки 82–90

```
84 Возвращает SNew(SDockTab) .Label(LOCTEXT("ActivityHistoryLabel", "History")) .TabRole(PanelTab) [ SessionHistory ]
```

<a id="sym-141366"></a>

## SConcertLiveSessionTabView::SpawnSessionContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 92 · function

```
TSharedRef<SDockTab> SConcertLiveSessionTabView::SpawnSessionContent(const FSpawnTabArgs & Args,TSharedRef<SConcertSessionPackageViewer> PackageViewer)
```

AST · строки 92–100

```
94 Возвращает SNew(SDockTab) .Label(LOCTEXT("SessionContentLabel", "Session Content")) .TabRole(PanelTab) [ PackageViewer ]
```

<a id="sym-141367"></a>

## SConcertLiveSessionTabView::CreateToolbar

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 102 · function

```
TSharedRef<SWidget> SConcertLiveSessionTabView::CreateToolbar(const FArguments & InArgs)
```

AST · строки 102–139

```
104 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ConnectedClientsTooltip", "Opens Clients tab and shows all clients connected to this session.")) .ContentPadding(FMargin(1, 0)) .OnClicked_Lambda([Callback = InArgs._OnConnectedClientsClicked]() { Callback.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FConcertServerStyle::Get().GetBrush("Concert.Icon.Client")) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("ConnectedClients", "Connected Clients")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-141368"></a>

## SConcertLiveSessionTabView::CreateToolbar::__anona49d9d6a0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.cpp, строка 114 · function

```
SConcertLiveSessionTabView::CreateToolbar::__anona49d9d6a0302()
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [Callback = InArgs._OnConnectedClientsClicked]
115 Вызывает Callback.ExecuteIfBound()
116 Возвращает FReply::Handled()
```

<a id="sym-141369"></a>

## SConcertLiveSessionTabView::FRequiredWidgets::FRequiredWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 33 · function

```
SConcertLiveSessionTabView::FRequiredWidgets::FRequiredWidgets(TSharedRef<SDockTab> ConstructUnderMajorTab,TSharedRef<SWindow> ConstructUnderWindow,TSharedRef<SSessionHistory> SessionHistoryController,TSharedRef<SConcertSessionPackageViewer> PackageViewerController)
```

AST · строки 33–41

```
37 Инициализирует — : ConstructUnderMajorTab(MoveTemp(ConstructUnderMajorTab)) , ConstructUnderWindow(MoveTemp(ConstructUnderWindow)) , SessionHistory(MoveTemp(SessionHistoryController)) , PackageViewer(MoveTemp(PackageViewerController))
41 Пустое тело функции.
```

<a id="sym-141370"></a>

## SConcertLiveSessionTabView::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 47 · function

```
SConcertLiveSessionTabView::SLATE_BEGIN_ARGS(SConcertLiveSessionTabView)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-141371"></a>

## SConcertLiveSessionTabView::SLATE_NAMED_SLOT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 48 · prototype

```
SConcertLiveSessionTabView::SLATE_NAMED_SLOT(FArguments,StatusBar)
```

[Одноимённые определения макроса](macros.md#macro-1812)

<a id="sym-141372"></a>

## SConcertLiveSessionTabView::CreateTabs

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 57 · prototype

```
TSharedRef<SWidget> SConcertLiveSessionTabView::CreateTabs(const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FLayout> & InLayout,const FRequiredWidgets & InRequiredArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141364)

Комментарий исходника

```
Spawn tabs
```

<a id="sym-141373"></a>

## SConcertLiveSessionTabView::SpawnActivityHistory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 58 · prototype

```
TSharedRef<SDockTab> SConcertLiveSessionTabView::SpawnActivityHistory(const FSpawnTabArgs & Args,TSharedRef<SSessionHistory> SessionHistory)
```

[Разбор связанной реализации](symbols-0142.md#sym-141365)

<a id="sym-141374"></a>

## SConcertLiveSessionTabView::SpawnSessionContent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 59 · prototype

```
TSharedRef<SDockTab> SConcertLiveSessionTabView::SpawnSessionContent(const FSpawnTabArgs & Args,TSharedRef<SConcertSessionPackageViewer> PackageViewer)
```

[Разбор связанной реализации](symbols-0142.md#sym-141366)

<a id="sym-141375"></a>

## SConcertLiveSessionTabView::CreateToolbar

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/Live/SConcertLiveSessionTabView.h, строка 61 · prototype

```
TSharedRef<SWidget> SConcertLiveSessionTabView::CreateToolbar(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0142.md#sym-141367)

<a id="sym-141376"></a>

## FServerSessionHistoryControllerBase::FServerSessionHistoryControllerBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 10 · function

```
FServerSessionHistoryControllerBase::FServerSessionHistoryControllerBase(FGuid SessionId,SSessionHistory::FArguments Arguments)
```

AST · строки 10–13

```
11 Инициализирует — : FAbstractSessionHistoryController(MoveTemp(Arguments.UndoHistoryReflectionProvider(MakeShared<UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider>()))) , SessionId(MoveTemp(SessionId))
13 Пустое тело функции.
```

<a id="sym-141377"></a>

## FServerSessionHistoryControllerBase::GetActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 15 · function

```
void FServerSessionHistoryControllerBase::GetActivities(int64 MaximumNumberOfActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutFetchedActivities) const
```

AST · строки 15–45

```
17 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = GetSessionDatabase(SessionId))
19   Вызывает OutEndpointClientInfoMap.Reset()
20   Вызывает OutFetchedActivities.Reset()
22   Объявляет — int64 LastActivityId = INDEX_NONE;
23   Вызывает (*Database)->GetActivityMaxId(LastActivityId)
24   Объявляет — const int64 FirstActivityIdToFetch = FMath::Max<int64>(1, LastActivityId - MaximumNumberOfActivities);
25   Вызывает (*Database)->EnumerateActivitiesInRange(FirstActivityIdToFetch, MaximumNumberOfActivities, [this, &Database, &OutEndpointClientInfoMap, &OutFetchedActivities](FConcertSyncActivity&& InActivity) { if (!OutEndpointClientInfoMap.Contains(InActivity.EndpointId)) { FConcertSyncEndpointData EndpointData; if ((*Database)->GetEndpoint(InActivity.EndpointId, EndpointData)) { OutEndpointClientInfoMap.Add(InActivity.EndpointId, EndpointData.ClientInfo); } } FStructOnScope ActivitySummary; if (InActivity.EventSummary.GetPayload(ActivitySummary)) { OutFetchedActivities.Emplace(MoveTemp(InActivity), MoveTemp(ActivitySummary)); } return EBreakBehavior::Continue; })
```

<a id="sym-141378"></a>

## FServerSessionHistoryControllerBase::GetActivities::__anon5b7460900102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 26 · function

```
FServerSessionHistoryControllerBase::GetActivities::__anon5b7460900102(FConcertSyncActivity&& InActivity)
```

Лямбда AST · строки 26–43

```
25 Захват лямбды — [this, &Database, &OutEndpointClientInfoMap, &OutFetchedActivities]
27 Если (!OutEndpointClientInfoMap.Contains(InActivity.EndpointId))
29   Объявляет — FConcertSyncEndpointData EndpointData;
30   Если ((*Database)->GetEndpoint(InActivity.EndpointId, EndpointData))
32     Вызывает OutEndpointClientInfoMap.Add(InActivity.EndpointId, EndpointData.ClientInfo)
36 Объявляет — FStructOnScope ActivitySummary;
37 Если (InActivity.EventSummary.GetPayload(ActivitySummary))
39   Вызывает OutFetchedActivities.Emplace(MoveTemp(InActivity), MoveTemp(ActivitySummary))
42 Возвращает EBreakBehavior::Continue
```

<a id="sym-141379"></a>

## FServerSessionHistoryControllerBase::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 47 · function

```
bool FServerSessionHistoryControllerBase::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

AST · строки 47–55

```
49 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = GetSessionDatabase(SessionId))
51   Возвращает (*Database)->GetPackageEventMetaData(Activity.Activity.EventId, OutPackageEvent.PackageRevision, OutPackageEvent.PackageInfo)
54 Возвращает false
```

<a id="sym-141380"></a>

## FServerSessionHistoryControllerBase::GetTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 57 · function

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FServerSessionHistoryControllerBase::GetTransactionEvent(const FConcertSessionActivity & Activity) const
```

AST · строки 57–65

```
59 Если (const TOptional<FConcertSyncSessionDatabaseNonNullPtr> Database = GetSessionDatabase(SessionId))
61   Возвращает FindOrRequestTransactionEvent(**Database, Activity.Activity.EventId)
64 Возвращает MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>().GetFuture()
```

<a id="sym-141381"></a>

## FServerSessionHistoryControllerBase::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.cpp, строка 67 · function

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FServerSessionHistoryControllerBase::FindOrRequestTransactionEvent(const FConcertSyncSessionDatabase & Database,const int64 TransactionEventId) const
```

AST · строки 67–73

```
69 Объявляет — FConcertSyncTransactionEvent TransactionEvent;
70 Возвращает Database.GetTransactionEvent(TransactionEventId, TransactionEvent, false) ? MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>(MoveTemp(TransactionEvent)).GetFuture() : MakeFulfilledPromise<TOptional<FConcertSyncTransactionEvent>>().GetFuture()
```

<a id="sym-141382"></a>

## FServerSessionHistoryControllerBase::FServerSessionHistoryControllerBase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 23 · prototype

```
FServerSessionHistoryControllerBase::FServerSessionHistoryControllerBase(FGuid SessionId,SSessionHistory::FArguments Arguments=SSessionHistory::FArguments ())
```

[Разбор связанной реализации](symbols-0142.md#sym-141376)

<a id="sym-141383"></a>

## FServerSessionHistoryControllerBase::GetActivities

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 28 · prototype

```
void FServerSessionHistoryControllerBase::GetActivities(int64 MaximumNumberOfActivities,TMap<FGuid,FConcertClientInfo> & OutEndpointClientInfoMap,TArray<FConcertSessionActivity> & OutFetchedActivities) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141377)

Комментарий исходника

```
~ Begin FAbstractSessionHistoryController Interface
```

<a id="sym-141384"></a>

## FServerSessionHistoryControllerBase::GetPackageEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 29 · prototype

```
bool FServerSessionHistoryControllerBase::GetPackageEvent(const FConcertSessionActivity & Activity,FConcertSyncPackageEventMetaData & OutPackageEvent) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141379)

<a id="sym-141385"></a>

## FServerSessionHistoryControllerBase::GetTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 30 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FServerSessionHistoryControllerBase::GetTransactionEvent(const FConcertSessionActivity & Activity) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141380)

<a id="sym-141386"></a>

## FServerSessionHistoryControllerBase::GetSessionDatabase

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 34 · prototype

```
TOptional<FConcertSyncSessionDatabaseNonNullPtr> FServerSessionHistoryControllerBase::GetSessionDatabase(const FGuid & InSessionId) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141387"></a>

## FServerSessionHistoryControllerBase::GetSessionId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 36 · function

```
const FGuid & FServerSessionHistoryControllerBase::GetSessionId() const
```

Границы Ctags · строки 36–36

```
36 Возвращает SessionId
```

<a id="sym-141388"></a>

## FServerSessionHistoryControllerBase::FindOrRequestTransactionEvent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerSessionHistoryControllerBase.h, строка 43 · prototype

```
TFuture<TOptional<FConcertSyncTransactionEvent>> FServerSessionHistoryControllerBase::FindOrRequestTransactionEvent(const FConcertSyncSessionDatabase & Database,const int64 TransactionEventId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141381)

<a id="sym-141389"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SetTransactionContext

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.cpp, строка 7 · function

```
void UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SetTransactionContext(const FConcertTransactionEventBase & InTransaction)
```

Выполняет присваивание TransactionContext из InTransaction. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 7–10

```
9 Записывает в TransactionContext значение InTransaction
```

<a id="sym-141390"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.cpp, строка 12 · function

```
bool UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName(const FSoftClassPath & ClassPath) const
```

Границы Ctags · строки 12–18

```
14 Возвращает Algo::AnyOf(TransactionContext.ExportedObjects, [ClassPath](const FConcertExportedObject& Object) { return Object.ObjectId.ObjectClassPathName.ToString() == ClassPath.ToString(); })
```

<a id="sym-141391"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName::__anond5cea4b30102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.cpp, строка 15 · function

```
UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName::__anond5cea4b30102(const FConcertExportedObject& Object)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — [ClassPath]
16 Возвращает Object.ObjectId.ObjectClassPathName.ToString() == ClassPath.ToString()
```

<a id="sym-141392"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetClassDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.cpp, строка 20 · function

```
TOptional<FString> UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetClassDisplayName(const FSoftClassPath & ClassPath) const
```

Границы Ctags · строки 20–30

```
22 Объявляет — const FString AsString = ClassPath.ToString();
23 Объявляет — int32 Index;
24 Если (AsString.FindLastChar(TEXT('/'), Index))
26   Возвращает AsString.RightChop(Index + 1)
29 Возвращает {}
```

<a id="sym-141393"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SetTransactionContext

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.h, строка 15 · prototype

```
void UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SetTransactionContext(const FConcertTransactionEventBase & InTransaction)
```

[Разбор связанной реализации](symbols-0142.md#sym-141389)

Комментарий исходника

```
~ Begin IConcertReflectionDataProvider Interface
```

<a id="sym-141394"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.h, строка 19 · prototype

```
bool UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::HasClassDisplayName(const FSoftClassPath & ClassPath) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141390)

Комментарий исходника

```
~ Begin IReflectionDataProvider Interface
```

<a id="sym-141395"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetClassDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.h, строка 20 · prototype

```
TOptional<FString> UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetClassDisplayName(const FSoftClassPath & ClassPath) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141392)

<a id="sym-141396"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SupportsGetPropertyReflectionData

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.h, строка 21 · function

```
bool UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::SupportsGetPropertyReflectionData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-141397"></a>

## UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetPropertyReflectionData

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/SessionTabs/ServerUndoHistoryReflectionDataProvider.h, строка 22 · function

```
TOptional<UndoHistory::FPropertyReflectionData> UE::MultiUserServer::FServerUndoHistoryReflectionDataProvider::GetPropertyReflectionData(const FSoftClassPath & ClassPath,FName PropertyName) const
```

AST · строки 22–22

```
22 Возвращает {}
```

<a id="sym-141398"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::OnGetOutputLog

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::ConcertServerUI::Private::FStatusBarSingleton::OnGetOutputLog()
```

AST · строки 25–38

```
27 Если (!StatusBarOutputLog)
29   Объявляет — FOutputLogCreationParams Params;
30   Записывает в Params.bCreateDockInLayoutButton значение true
31   Записывает в Params.SettingsMenuCreationFlags значение EOutputLogSettingsMenuFlags::SkipClearOnPie | EOutputLogSettingsMenuFlags::SkipOpenSourceButton | EOutputLogSettingsMenuFlags::SkipEnableWordWrapping
34   Записывает в StatusBarOutputLog значение FOutputLogModule::Get().MakeOutputLogWidget(Params)
37 Возвращает StatusBarOutputLog.ToSharedRef()
```

<a id="sym-141399"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::OnOutputLogOpened

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 40 · function

```
void UE::ConcertServerUI::Private::FStatusBarSingleton::OnOutputLogOpened(FName StatusBarWithDrawerName)
```

AST · строки 40–56

```
43 Перебор — for (TWeakPtr<SWidgetDrawer> WidgetDrawer : StatusBars)
45   Если (WidgetDrawer.IsValid())
47     Объявляет — TSharedPtr<SWidgetDrawer> PinnedDrawer = WidgetDrawer.Pin();
48     Если (StatusBarWithDrawerName != PinnedDrawer->GetDrawerName() || PinnedDrawer->IsAnyOtherDrawerOpened(OutputLogId))
50       Вызывает PinnedDrawer->CloseDrawerImmediately()
55 Вызывает FOutputLogModule::Get().FocusOutputLogConsoleBox(StatusBarOutputLog.ToSharedRef())
```

<a id="sym-141400"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::OnOutputLogDismised

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 58 · function

```
void UE::ConcertServerUI::Private::FStatusBarSingleton::OnOutputLogDismised(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-141401"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::PreShutdownSlate

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 61 · function

```
void UE::ConcertServerUI::Private::FStatusBarSingleton::PreShutdownSlate()
```

Передаёт управление StatusBarOutputLog.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает StatusBarOutputLog.Reset()
```

<a id="sym-141402"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 68 · function

```
void UE::ConcertServerUI::Private::FStatusBarSingleton::Init(TSharedRef<SWidgetDrawer> WidgetDrawer,FWidgetDrawerConfig & OutputLogDrawer)
```

AST · строки 68–88

```
70 Если (!FSlateApplication::Get().OnPreShutdown().IsBoundToObject(this))
73   Вызывает FSlateApplication::Get().OnPreShutdown().AddRaw(this, &FStatusBarSingleton::PreShutdownSlate)
76 Объявляет — const bool bIsDrawerNameUnique = !StatusBars.ContainsByPredicate([&WidgetDrawer](TWeakPtr<SWidgetDrawer> WeakDrawer) { return ensure(WeakDrawer.IsValid()) && WeakDrawer.Pin()->GetDrawerName() == WidgetDrawer->GetDrawerName(); });
81 Вызывает checkf(bIsDrawerNameUnique, TEXT("Every widget drawer is expected to have an unique ID"))
83 Вызывает StatusBars.Add(MoveTemp(WidgetDrawer))
85 Вызывает OutputLogDrawer.GetDrawerContentDelegate.BindRaw(this, &FStatusBarSingleton::OnGetOutputLog)
86 Вызывает OutputLogDrawer.OnDrawerOpenedDelegate.BindRaw(this, &FStatusBarSingleton::OnOutputLogOpened)
87 Вызывает OutputLogDrawer.OnDrawerDismissedDelegate.BindRaw(this, &FStatusBarSingleton::OnOutputLogDismised)
```

<a id="sym-141403"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::Init::__anon8c7620690102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 77 · function

```
UE::ConcertServerUI::Private::FStatusBarSingleton::Init::__anon8c7620690102(TWeakPtr<SWidgetDrawer> WeakDrawer)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — [&WidgetDrawer]
78 Возвращает ensure(WeakDrawer.IsValid()) && WeakDrawer.Pin()->GetDrawerName() == WidgetDrawer->GetDrawerName()
```

<a id="sym-141404"></a>

## UE::ConcertServerUI::Private::FStatusBarSingleton::Remove

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 90 · function

```
void UE::ConcertServerUI::Private::FStatusBarSingleton::Remove(TSharedRef<SWidgetDrawer> WidgetDrawer)
```

Передаёт управление StatusBars.RemoveSingle с аргументами WidgetDrawer. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает StatusBars.RemoveSingle(WidgetDrawer)
```

<a id="sym-141405"></a>

## SConcertStatusBar::~SConcertStatusBar

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 98 · function

```
SConcertStatusBar::~SConcertStatusBar()
```

AST · строки 98–101

```
100 Вызывает UE::ConcertServerUI::Private::GStatusBarManager.Remove(WidgetDrawer.ToSharedRef())
```

<a id="sym-141406"></a>

## SConcertStatusBar::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 103 · function

```
void SConcertStatusBar::Construct(const FArguments & InArgs,FName StatusBarId)
```

AST · строки 103–113

```
105 Операция — ChildSlot [ SNew(SBox) .HeightOverride(FAppStyle::Get().GetFloat("StatusBar.Height")) [ MakeWidgetDrawer(StatusBarId) ] ]
```

<a id="sym-141407"></a>

## SConcertStatusBar::MakeWidgetDrawer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.cpp, строка 115 · function

```
TSharedRef<SWidgetDrawer> SConcertStatusBar::MakeWidgetDrawer(FName StatusBarId)
```

AST · строки 115–146

```
117 Объявляет — using namespace UE::ConcertServerUI::Private;
119 Записывает в WidgetDrawer значение SNew(SWidgetDrawer, StatusBarId)
121 Объявляет — TSharedPtr<SMultiLineEditableTextBox> ConsoleEditBox;
122 Объявляет — FSimpleDelegate OnConsoleClosed;
123 Объявляет — FSimpleDelegate OnConsoleCommandExecuted;
124 Объявляет — const TSharedRef<SWidget> OutputLog = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 0.0f)) [ SNew(SBox) .WidthOverride(350.f) [ FOutputLogModule::Get().MakeConsoleInputBox(ConsoleEditBox, OnConsoleClosed, OnConsoleCommandExecuted) ] ];
137 Объявляет — FWidgetDrawerConfig OutputLogDrawer(OutputLogId);
138 Вызывает GStatusBarManager.Init(WidgetDrawer.ToSharedRef(), OutputLogDrawer)
139 Записывает в OutputLogDrawer.CustomWidget значение OutputLog
141 Записывает в OutputLogDrawer.ButtonText значение LOCTEXT("StatusBar_OutputLogButton", "Output Log")
142 Записывает в OutputLogDrawer.Icon значение FAppStyle::Get().GetBrush("Log.TabIcon")
143 Вызывает WidgetDrawer->RegisterDrawer(MoveTemp(OutputLogDrawer))
145 Возвращает WidgetDrawer.ToSharedRef()
```

<a id="sym-141408"></a>

## SConcertStatusBar::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.h, строка 13 · function

```
SConcertStatusBar::SLATE_BEGIN_ARGS(SConcertStatusBar)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-141409"></a>

## SConcertStatusBar::~SConcertStatusBar

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.h, строка 16 · prototype

```
SLATE_END_ARGS () SConcertStatusBar::~SConcertStatusBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-141410"></a>

## SConcertStatusBar::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.h, строка 18 · prototype

```
void SConcertStatusBar::Construct(const FArguments & InArgs,FName StatusBarId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141406)

<a id="sym-141411"></a>

## SConcertStatusBar::MakeWidgetDrawer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/StatusBar/SConcertStatusBar.h, строка 24 · prototype

```
TSharedRef<SWidgetDrawer> SConcertStatusBar::MakeWidgetDrawer(FName StatusBarId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141407)

<a id="sym-141412"></a>

## UE::ConcertFilterUtils::SetMenuWidgetWidth

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.cpp, строка 10 · function

```
TSharedRef<SWidget> UE::ConcertFilterUtils::SetMenuWidgetWidth(const TSharedRef<SWidget> & Widget,bool bNeedsPaddingFromSubmenuRightArrow,const float ForcedWidth,const float SubMenuIconRightPadding)
```

AST · строки 10–29

```
12 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, static_cast<int32>(bNeedsPaddingFromSubmenuRightArrow) * SubMenuIconRightPadding, 0.f) [ SNew(SBox) .WidthOverride(ForcedWidth) [ Widget ] ]
```

<a id="sym-141413"></a>

## UE::ConcertFilterUtils::SetMenuWidgetWidth

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 11 · prototype

```
TSharedRef<SWidget> UE::ConcertFilterUtils::SetMenuWidgetWidth(const TSharedRef<SWidget> & Widget,bool bNeedsPaddingFromSubmenuRightArrow=true,const float ForcedWidth=100.f,const float SubMenuIconRightPadding=15.f)
```

[Разбор связанной реализации](symbols-0142.md#sym-141412)

Комментарий исходника

```
Used for widgets you add using FMenuBuilder::AddSubMenu or FMenuBuilder::AddWidget. This makes sure that the widgets have the same width (for consistent visuals).
```

<a id="sym-141414"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 17 · prototype

```
UE::ConcertFilterUtils::TRadialMenuBuilder::DECLARE_DELEGATE_RetVal_OneParam(FText,FItemToText,const TSelectableItem & Item)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FItemToText,const TSelectableItem & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-141415"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 18 · prototype

```
UE::ConcertFilterUtils::TRadialMenuBuilder::DECLARE_DELEGATE_OneParam(FOnSelectItem,const TSelectableItem & Item)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectItem,const TSelectableItem & Item). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141416"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 26 · function

```
void UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu(FMenuBuilder & MenuBuilder,TAttribute<FText> LabelAttribute,TAttribute<TSelectableItem> SelectedItemAttribute,TAttribute<TArray<TSelectableItem>> ItemsAttribute,FItemToText DisplayNameDelegate,FOnSelectItem OnSelectItemDelegate,const float ForcedWidth=100.f)
```

AST · строки 26–85

```
35 Объявляет — const TSharedRef<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(MoveTemp(LabelAttribute)) ] +SHorizontalBox::Slot() .FillWidth(1.f) [ SetMenuWidgetWidth ( SNew(SComboButton) .HasDownArrow(false) .ContentPadding(FMargin(0.f, 2.f)) // So it is as high as other widgets .ButtonContent() [ SNew(STextBlock) .Text_Lambda([SelectedItemAttribute, DisplayNameDelegate](){ return DisplayNameDelegate.Execute(SelectedItemAttribute.Get()); }) ] , false, ForcedWidth) ];
60 Вызывает MenuBuilder.AddSubMenu( Widget, FNewMenuDelegate::CreateLambda( [ItemsAttribute, SelectedItemAttribute, DisplayNameDelegate, OnSelectItemDelegate](FMenuBuilder& MenuBuilder) { for (const TSelectableItem& Item : ItemsAttribute.Get()) { MenuBuilder.AddMenuEntry( DisplayNameDelegate.Execute(Item), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnSelectItemDelegate, Item](){ OnSelectItemDelegate.Execute(Item); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([SelectedItemAttribute, Item](){ return Item == SelectedItemAttribute.Get(); })), NAME_None, EUserInterfaceActionType::RadioButton ); } }), false, false )
```

<a id="sym-141417"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 55 · function

```
UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [SelectedItemAttribute, DisplayNameDelegate]
55 Возвращает DisplayNameDelegate.Execute(SelectedItemAttribute.Get())
```

<a id="sym-141418"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 64 · function

```
UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 64–81

```
63 Захват лямбды — [ItemsAttribute, SelectedItemAttribute, DisplayNameDelegate, OnSelectItemDelegate]
65 Перебор — for (const TSelectableItem& Item : ItemsAttribute.Get())
67   Вызывает MenuBuilder.AddMenuEntry( DisplayNameDelegate.Execute(Item), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OnSelectItemDelegate, Item](){ OnSelectItemDelegate.Execute(Item); }), FCanExecuteAction::CreateLambda([] { return true; }), FIsActionChecked::CreateLambda([SelectedItemAttribute, Item](){ return Item == SelectedItemAttribute.Get(); })), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-141419"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 72 · function

```
UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30302()
```

Лямбда AST · строки 72–74

```
72 Захват лямбды — [OnSelectItemDelegate, Item]
73 Вызывает OnSelectItemDelegate.Execute(Item)
```

<a id="sym-141420"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 75 · function

```
UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30402
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает true
```

<a id="sym-141421"></a>

## UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFilterUtils.h, строка 76 · function

```
UE::ConcertFilterUtils::TRadialMenuBuilder::AddRadialSubMenu::__anonb6e79ff30202::__anonb6e79ff30502()
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [SelectedItemAttribute, Item]
76 Возвращает Item == SelectedItemAttribute.Get()
```

<a id="sym-141422"></a>

## UE::MultiUserServer::TConcertFrontendFilter::TConcertFrontendFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 22 · function

```
UE::MultiUserServer::TConcertFrontendFilter::TConcertFrontendFilter(TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 22–24

```
23 Инициализирует — : FFilterBase<TFilterType>(MoveTemp(InCategory))
24 Пустое тело функции.
```

<a id="sym-141423"></a>

## UE::MultiUserServer::TConcertFrontendFilter::ExposeEditWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 27 · function

```
void UE::MultiUserServer::TConcertFrontendFilter::ExposeEditWidgets(FMenuBuilder & MenuBuilder)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-141424"></a>

## UE::MultiUserServer::TConcertFrontendFilter::ModifyContextMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 29 · function

```
void UE::MultiUserServer::TConcertFrontendFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 29–33

```
31 Вызывает MenuBuilder.BeginSection("EditFilter", NSLOCTEXT("TConcertFrontendFilter", "EditFilter", "Edit Filter"))
32 Вызывает ExposeEditWidgets(MenuBuilder)
```

<a id="sym-141425"></a>

## UE::MultiUserServer::TConcertFrontendFilter::GetToolTipText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 35 · function

```
FText UE::MultiUserServer::TConcertFrontendFilter::GetToolTipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FText::GetEmpty()
```

<a id="sym-141426"></a>

## UE::MultiUserServer::TConcertFrontendFilter::GetColor

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 36 · function

```
FLinearColor UE::MultiUserServer::TConcertFrontendFilter::GetColor() const
```

AST · строки 36–36

```
36 Возвращает FLinearColor::White
```

<a id="sym-141427"></a>

## UE::MultiUserServer::TConcertFrontendFilter::GetIconName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 37 · function

```
FName UE::MultiUserServer::TConcertFrontendFilter::GetIconName() const
```

AST · строки 37–37

```
37 Возвращает NAME_None
```

<a id="sym-141428"></a>

## UE::MultiUserServer::TConcertFrontendFilter::IsInverseFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 38 · function

```
bool UE::MultiUserServer::TConcertFrontendFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-141429"></a>

## UE::MultiUserServer::TConcertFrontendFilter::ActiveStateChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 39 · function

```
void UE::MultiUserServer::TConcertFrontendFilter::ActiveStateChanged(bool bActive)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-141430"></a>

## UE::MultiUserServer::TConcertFrontendFilter::SaveSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 40 · function

```
void UE::MultiUserServer::TConcertFrontendFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-141431"></a>

## UE::MultiUserServer::TConcertFrontendFilter::LoadSettings

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 41 · function

```
void UE::MultiUserServer::TConcertFrontendFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-141432"></a>

## UE::MultiUserServer::TConcertFrontendFilterAggregate::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 58 · function

```
bool UE::MultiUserServer::TConcertFrontendFilterAggregate::PassesFilter(TFilterType InItem) const
```

Возвращает результат Implementation.PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Implementation.PassesFilter(InItem)
```

<a id="sym-141433"></a>

## UE::MultiUserServer::TConcertFrontendFilterAggregate::TConcertFrontendFilterAggregate

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 64 · function

```
UE::MultiUserServer::TConcertFrontendFilterAggregate::TConcertFrontendFilterAggregate(TSharedPtr<FFilterCategory> InCategory,TArg &&...Arg)
```

AST · строки 64–72

```
65 Инициализирует — : Super(MoveTemp(InCategory)) , Implementation(Forward<TArg>(Arg)...)
68 Вызывает Implementation.OnChanged().AddLambda([this]() { Super::BroadcastChangedEvent(); })
```

<a id="sym-141434"></a>

## UE::MultiUserServer::TConcertFrontendFilterAggregate::TConcertFrontendFilterAggregate::__anon82c43b420102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter.h, строка 69 · function

```
UE::MultiUserServer::TConcertFrontendFilterAggregate::TConcertFrontendFilterAggregate::__anon82c43b420102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Вызывает Super::BroadcastChangedEvent()
```

<a id="sym-141435"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::TConcertFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 21 · function

```
UE::MultiUserServer::TConcertFilter_TextSearch::TConcertFilter_TextSearch()
```

AST · строки 21–28

```
22 Инициализирует — : TextFilter(MakeTextFilter())
24 Вызывает TextFilter->OnChanged().AddLambda([this] { OnChangedEvent.Broadcast(); })
```

<a id="sym-141436"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::TConcertFilter_TextSearch::__anon013d087c0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 25 · function

```
UE::MultiUserServer::TConcertFilter_TextSearch::TConcertFilter_TextSearch::__anon013d087c0102
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Вызывает OnChangedEvent.Broadcast()
```

<a id="sym-141437"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::MakeTextFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 30 · function

```
TSharedRef<TTextFilter<TFilterType>> UE::MultiUserServer::TConcertFilter_TextSearch::MakeTextFilter() const
```

AST · строки 30–33

```
32 Возвращает MakeShared<TTextFilter<TFilterType>>(TTextFilter<TFilterType>::FItemToStringArray::CreateRaw(this, &TConcertFilter_TextSearch<TFilterType>::GenerateSearchTerms))
```

<a id="sym-141438"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 36 · function

```
bool UE::MultiUserServer::TConcertFilter_TextSearch::PassesFilter(TFilterType InItem) const
```

Возвращает результат TextFilter->PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает TextFilter->PassesFilter(InItem)
```

<a id="sym-141439"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 37 · function

```
IFilter<TFilterType>::FChangedEvent & UE::MultiUserServer::TConcertFilter_TextSearch::OnChanged()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnChangedEvent
```

<a id="sym-141440"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::SetRawFilterText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 40 · function

```
void UE::MultiUserServer::TConcertFilter_TextSearch::SetRawFilterText(const FText & InFilterText)
```

Передаёт управление TextFilter->SetRawFilterText с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает TextFilter->SetRawFilterText(InFilterText)
```

<a id="sym-141441"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::GetTextFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 41 · function

```
TSharedRef<TTextFilter<TFilterType>> UE::MultiUserServer::TConcertFilter_TextSearch::GetTextFilter() const
```

AST · строки 41–41

```
41 Возвращает TextFilter
```

<a id="sym-141442"></a>

## UE::MultiUserServer::TConcertFilter_TextSearch::GenerateSearchTerms

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 46 · prototype

```
void UE::MultiUserServer::TConcertFilter_TextSearch::GenerateSearchTerms(TFilterType InItem,TArray<FString> & OutTerms) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141443"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::TConcertFrontendFilter_TextSearch

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 64 · function

```
UE::MultiUserServer::TConcertFrontendFilter_TextSearch::TConcertFrontendFilter_TextSearch(TSharedPtr<FFilterCategory> InCategory,TArg &&...Arg)
```

AST · строки 64–74

```
65 Инициализирует — : Super(MoveTemp(InCategory), Forward<TArg>(Arg)...)
67 Вызывает SAssignNew(SearchBox, SFilterSearchBox) .DelayChangeNotificationsWhileTyping(true) .OnTextChanged_Lambda([this](const FText& NewSearchText) { SearchText = NewSearchText; Super::Implementation.SetRawFilterText(NewSearchText); })
```

<a id="sym-141444"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::TConcertFrontendFilter_TextSearch::__anon013d087c0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 70 · function

```
UE::MultiUserServer::TConcertFrontendFilter_TextSearch::TConcertFrontendFilter_TextSearch::__anon013d087c0202(const FText& NewSearchText)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this]
71 Записывает в SearchText значение NewSearchText
72 Вызывает Super::Implementation.SetRawFilterText(NewSearchText)
```

<a id="sym-141445"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 76 · function

```
FString UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetName() const
```

Возвращает результат FString с аргументами "Text Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает FString("Text Search")
```

<a id="sym-141446"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetDisplayName

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 77 · function

```
FText UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "UnrealMultiUserUI.TConcertFrontendFilter_TextSearch", "DisplayLabel", "Text Search". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает NSLOCTEXT("UnrealMultiUserUI.TConcertFrontendFilter_TextSearch", "DisplayLabel", "Text Search")
```

<a id="sym-141447"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetSearchText

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 79 · function

```
const FText & UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetSearchText() const
```

Границы Ctags · строки 79–79

```
79 Возвращает SearchText
```

<a id="sym-141448"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetSearchBox

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 80 · function

```
TSharedRef<SFilterSearchBox> UE::MultiUserServer::TConcertFrontendFilter_TextSearch::GetSearchBox() const
```

Возвращает результат SearchBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-141449"></a>

## UE::MultiUserServer::TConcertFrontendFilter_TextSearch::MakeTextFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertFrontendFilter_TextSearch.h, строка 81 · function

```
TSharedRef<TTextFilter<TFilterType>> UE::MultiUserServer::TConcertFrontendFilter_TextSearch::MakeTextFilter() const
```

Возвращает результат Super::Implementation.MakeTextFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Super::Implementation.MakeTextFilter()
```

<a id="sym-141450"></a>

## UE::MultiUserServer::FFilterWidgetArgs::RightOfSearchBar

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 19 · function

```
FFilterWidgetArgs & UE::MultiUserServer::FFilterWidgetArgs::RightOfSearchBar(TSharedPtr<SWidget> Widget)
```

Границы Ctags · строки 19–19

```
19 Записывает в _RightOfSearchBar значение Widget
19 Возвращает *this
```

<a id="sym-141451"></a>

## UE::MultiUserServer::FFilterWidgetArgs::RightOfSearchBarPadding

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 20 · function

```
FFilterWidgetArgs & UE::MultiUserServer::FFilterWidgetArgs::RightOfSearchBarPadding(FMargin Widget)
```

Границы Ctags · строки 20–20

```
20 Записывает в _RightOfSearchBarPadding значение Widget
20 Возвращает *this
```

<a id="sym-141452"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::TConcertFrontendRootFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 32 · function

```
UE::MultiUserServer::TConcertFrontendRootFilter::TConcertFrontendRootFilter(TSharedRef<TTextSearchFilterType> InTextSearchFilter,TArray<TSharedRef<TConcertFrontendFilter<TFilterType>>> InFrontendFilters,TArray<TSharedRef<IFilter<TFilterType>>> InNonVisualFilters={},TSharedRef<FFilterCategory> InDefaultCategory=MakeShared<FFilterCategory> (NSLOCTEXT ("UnrealMultiUserServer.TConcertFrontendRootFilter","DefaultCategoryLabel","Default"),FText::GetEmpty ()))
```

Границы Ctags · строки 32–60

```
42 Записывает в FilterBar значение SNew(SConcertFilterBar<TFilterType>) .FilterSearchBox(TextSearchFilter->GetSearchBox()) .CreateTextFilter(SBasicFilterBar<TFilterType>::FCreateTextFilter::CreateLambda([this]() { return MakeShared<FCustomTextFilter<TFilterType>>(TextSearchFilter->MakeTextFilter()); })) .CustomFilters(InFrontendFilters) .OnFilterChanged_Raw(this, &TConcertFrontendRootFilter<TFilterType, TTextSearchFilterType>::BroadcastOnChanged)
51 Вызывает TextSearchFilter->OnChanged().AddRaw(this, &TConcertFrontendRootFilter<TFilterType, TTextSearchFilterType>::BroadcastOnChanged)
52 Перебор — for (const TSharedRef<IFilter<TFilterType>>& Filter : InFrontendFilters)
54   Вызывает Filter->OnChanged().AddRaw(this, &TConcertFrontendRootFilter<TFilterType, TTextSearchFilterType>::BroadcastOnChanged)
56 Перебор — for (const TSharedRef<IFilter<TFilterType>>& Filter : NonVisualFilters)
58   Вызывает Filter->OnChanged().AddRaw(this, &TConcertFrontendRootFilter<TFilterType, TTextSearchFilterType>::BroadcastOnChanged)
```

<a id="sym-141453"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::TConcertFrontendRootFilter::__anon8b0414460102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 45 · function

```
UE::MultiUserServer::TConcertFrontendRootFilter::TConcertFrontendRootFilter::__anon8b0414460102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [this]
46 Возвращает MakeShared<FCustomTextFilter<TFilterType>>(TextSearchFilter->MakeTextFilter())
```

<a id="sym-141454"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::BuildFilterWidgets

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 63 · function

```
TSharedRef<SWidget> UE::MultiUserServer::TConcertFrontendRootFilter::BuildFilterWidgets(const FFilterWidgetArgs & InArgs={})
```

AST · строки 63–106

```
65 Объявляет — TSharedPtr<SHorizontalBox> TopRow;
66 Объявляет — const TSharedRef<SVerticalBox> Result = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TopRow, SHorizontalBox) // Filter button +SHorizontalBox::Slot() .AutoWidth() [ SBasicFilterBar<TFilterType>::MakeAddFilterButton(FilterBar.ToSharedRef()) ] // Search bar +SHorizontalBox::Slot() .FillWidth(1.f) .Padding(0, 2) [ TextSearchFilter->GetSearchBox() ] ] +SVerticalBox::Slot() .AutoHeight() [ FilterBar.ToSharedRef() ];
95 Если (InArgs._RightOfSearchBar)
97   Операция — TopRow->AddSlot() .AutoWidth() .Padding(InArgs._RightOfSearchBarPadding) [ InArgs._RightOfSearchBar.ToSharedRef() ]
105 Возвращает Result
```

<a id="sym-141455"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::PassesFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 109 · function

```
bool UE::MultiUserServer::TConcertFrontendRootFilter::PassesFilter(TFilterType InItem) const
```

AST · строки 109–119

```
111 Объявляет — const bool bPassesActiveFilters = FilterBar->GetAllActiveFilters()->PassesAllFilters(InItem);
112 Объявляет — const bool bPassesTextSearch = TextSearchFilter->PassesFilter(InItem);
113 Объявляет — const bool bPassesNonVisualFitlers = Algo::AllOf( NonVisualFilters, [&InItem](const TSharedRef<IFilter<TFilterType>>& AndFilter){ return AndFilter->PassesFilter(InItem); } );
118 Возвращает bPassesActiveFilters && bPassesTextSearch && bPassesNonVisualFitlers
```

<a id="sym-141456"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::PassesFilter::__anon8b0414460202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 115 · function

```
UE::MultiUserServer::TConcertFrontendRootFilter::PassesFilter::__anon8b0414460202(const TSharedRef<IFilter<TFilterType>>& AndFilter)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&InItem]
115 Возвращает AndFilter->PassesFilter(InItem)
```

<a id="sym-141457"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::OnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 120 · function

```
IFilter<TFilterType>::FChangedEvent & UE::MultiUserServer::TConcertFrontendRootFilter::OnChanged()
```

Границы Ctags · строки 120–120

```
120 Возвращает OnChangedEvent
```

<a id="sym-141458"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::GetTextSearchFilter

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 123 · function

```
const TSharedRef<TTextSearchFilterType> & UE::MultiUserServer::TConcertFrontendRootFilter::GetTextSearchFilter() const
```

Границы Ctags · строки 123–123

```
123 Возвращает TextSearchFilter
```

<a id="sym-141459"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::GetDefaultCategory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 124 · function

```
TSharedRef<FFilterCategory> UE::MultiUserServer::TConcertFrontendRootFilter::GetDefaultCategory() const
```

AST · строки 124–124

```
124 Возвращает DefaultCategory
```

<a id="sym-141460"></a>

## UE::MultiUserServer::TConcertFrontendRootFilter::BroadcastOnChanged

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/ConcertRootFrontendFilter.h, строка 139 · function

```
void UE::MultiUserServer::TConcertFrontendRootFilter::BroadcastOnChanged()
```

Передаёт управление OnChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает OnChangedEvent.Broadcast()
```

<a id="sym-141461"></a>

## UConcertFilterBarContext::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 19 · prototype

```
UConcertFilterBarContext::DECLARE_DELEGATE_OneParam(FOnPopulateMenu,UToolMenu *)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141462"></a>

## UE::MultiUserServer::SConcertFilterBar::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 34 · function

```
UE::MultiUserServer::SConcertFilterBar::SLATE_BEGIN_ARGS(SConcertFilterBar)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-141463"></a>

## UE::MultiUserServer::SConcertFilterBar::SLATE_EVENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 38 · function

```
UE::MultiUserServer::SConcertFilterBar::SLATE_EVENT(SConcertFilterBar<TFilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 38–69

```
59 Объявляет — TArray<TSharedRef<FFilterBase<TFilterType>>> TransformedCustomFilters;
60 Вызывает Algo::Transform(InArgs._CustomFilters, TransformedCustomFilters, [](const TSharedRef<TConcertFrontendFilter<TFilterType>>& Item){ return Item; })
62 Объявляет — typename SBasicFilterBar<TFilterType>::FArguments Args;
63 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
64 Записывает в Args._CustomFilters значение MoveTemp(TransformedCustomFilters)
65 Записывает в Args._CreateTextFilter значение InArgs._CreateTextFilter
66 Записывает в Args._FilterSearchBox значение InArgs._FilterSearchBox
68 Вызывает SBasicFilterBar<TFilterType>::Construct(Args.FilterPillStyle(EFilterPillStyle::Basic))
```

<a id="sym-141464"></a>

## UE::MultiUserServer::SConcertFilterBar::SLATE_EVENT::__anonae112dea0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 60 · function

```
UE::MultiUserServer::SConcertFilterBar::SLATE_EVENT::__anonae112dea0102(const TSharedRef<TConcertFrontendFilter<TFilterType>>& Item)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — []
60 Возвращает Item
```

<a id="sym-141465"></a>

## UE::MultiUserServer::SConcertFilterBar::MakeAddFilterMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 73 · function

```
TSharedRef<SWidget> UE::MultiUserServer::SConcertFilterBar::MakeAddFilterMenu()
```

AST · строки 73–96

```
75 Объявляет — const FName FilterMenuName = "ConcertFilterBar.ConcertFilterBar";
76 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
78   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
79   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
80   Записывает в Menu->bCloseSelfOnly значение true
82   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { if (const UConcertFilterBarContext* Context = InMenu->FindContext<UConcertFilterBarContext>()) { Context->PopulateMenu.Execute(InMenu); } }))
91 Объявляет — UConcertFilterBarContext* Context = NewObject<UConcertFilterBarContext>();
92 Записывает в Context->PopulateMenu значение UConcertFilterBarContext::FOnPopulateMenu::CreateSP(this, &SConcertFilterBar::HandlePopulateAddFilterMenu)
94 Объявляет — const FToolMenuContext ToolMenuContext(Context);
95 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-141466"></a>

## UE::MultiUserServer::SConcertFilterBar::MakeAddFilterMenu::__anonae112dea0202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 83 · function

```
UE::MultiUserServer::SConcertFilterBar::MakeAddFilterMenu::__anonae112dea0202(UToolMenu* InMenu)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [this]
84 Если (const UConcertFilterBarContext* Context = InMenu->FindContext<UConcertFilterBarContext>())
86   Вызывает Context->PopulateMenu.Execute(InMenu)
```

<a id="sym-141467"></a>

## UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 98 · function

```
void UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu(UToolMenu * InMenu)
```

AST · строки 98–143

```
100 Вызывает Super::PopulateCommonFilterSections(InMenu)
102 Вызывает UE_CLOGF(this->AllFilterCategories.Num() > 1, LogConcert, Warning, "This widget is designed for uncategorisied filters")
103 Объявляет — FToolMenuSection& Section = InMenu->AddSection("BasicFilterBarFiltersMenu");
104 Перебор — for (const TSharedRef<FFilterBase<TFilterType>>& Filter : this->AllFrontendFilters)
106   Объявляет — const TSharedRef<TConcertFrontendFilter<TFilterType>> CastFilter = StaticCastSharedRef<TConcertFrontendFilter<TFilterType>>(Filter);
107   Вызывает Section.AddSubMenu( NAME_None, Filter->GetDisplayName(), Filter->GetToolTipText(), FNewMenuDelegate::CreateLambda([WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)](FMenuBuilder& MenuBuilder) { const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin(); if (ensure(PinnedFilter)) { PinnedFilter->ExposeEditWidgets(MenuBuilder); } }), FUIAction( FExecuteAction::CreateLambda([this, WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)]() { const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin(); if (ensure(PinnedFilter)) { Super::FrontendFilterClicked(PinnedFilter.ToSharedRef()); } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)]() { const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin(); if (ensure(PinnedFilter)) { return Super::IsFilterActive(PinnedFilter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; })), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-141468"></a>

## UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0302

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 112 · function

```
UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0302(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)]
113 Объявляет — const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin();
114 Если (ensure(PinnedFilter))
116   Вызывает PinnedFilter->ExposeEditWidgets(MenuBuilder)
```

<a id="sym-141469"></a>

## UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0402

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 121 · function

```
UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0402()
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [this, WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)]
122 Объявляет — const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin();
123 Если (ensure(PinnedFilter))
125   Вызывает Super::FrontendFilterClicked(PinnedFilter.ToSharedRef())
```

<a id="sym-141470"></a>

## UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0502

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/Filter/SConcertFilterBar.h, строка 130 · function

```
UE::MultiUserServer::SConcertFilterBar::HandlePopulateAddFilterMenu::__anonae112dea0502()
```

Лямбда AST · строки 130–139

```
129 Захват лямбды — [this, WeakFilter = TWeakPtr<TConcertFrontendFilter<TFilterType>>(CastFilter)]
131 Объявляет — const TSharedPtr<TConcertFrontendFilter<TFilterType>> PinnedFilter = WeakFilter.Pin();
132 Если (ensure(PinnedFilter))
134   Возвращает Super::IsFilterActive(PinnedFilter) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
138 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-141471"></a>

## UE::MultiUserServer::SDoNotShowAgainDialog::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SDoNotShowAgainDialog.cpp, строка 10 · function

```
void UE::MultiUserServer::SDoNotShowAgainDialog::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 10–56

```
12 Вызывает SCustomDialog::Construct( SCustomDialog::FArguments() .Title(InArgs._Title) .Buttons(InArgs._Buttons) .Content() [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .FillHeight(1.f) .Padding(0, 5, 0, 10) [ InArgs._Content.Widget ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0, 5, 0, 10) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(DoNotShowAgainCheckbox, SCheckBox) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("DoNotShowAgain", "Do not show again")) ] ] ] .OnClosed_Lambda([this, Callback = InArgs._DoNotShowAgainCallback]() { Callback.Execute(DoNotShowAgainCheckbox->IsChecked()); }) )
```

<a id="sym-141472"></a>

## UE::MultiUserServer::SDoNotShowAgainDialog::Construct::__anon82020a5c0102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SDoNotShowAgainDialog.cpp, строка 52 · function

```
UE::MultiUserServer::SDoNotShowAgainDialog::Construct::__anon82020a5c0102()
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this, Callback = InArgs._DoNotShowAgainCallback]
53 Вызывает Callback.Execute(DoNotShowAgainCheckbox->IsChecked())
```

<a id="sym-141473"></a>

## UE::MultiUserServer::SDoNotShowAgainDialog::DECLARE_DELEGATE_OneParam

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SDoNotShowAgainDialog.h, строка 17 · prototype

```
UE::MultiUserServer::SDoNotShowAgainDialog::DECLARE_DELEGATE_OneParam(FOnClosed,bool)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClosed,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-141474"></a>

## UE::MultiUserServer::SDoNotShowAgainDialog::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SDoNotShowAgainDialog.h, строка 19 · function

```
UE::MultiUserServer::SDoNotShowAgainDialog::SLATE_BEGIN_ARGS(SDoNotShowAgainDialog)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-141475"></a>

## UE::MultiUserServer::SDoNotShowAgainDialog::SLATE_ARGUMENT

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SDoNotShowAgainDialog.h, строка 21 · prototype

```
UE::MultiUserServer::SDoNotShowAgainDialog::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-141476"></a>

## SMultiUserIcons::Construct

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.cpp, строка 14 · function

```
void SMultiUserIcons::Construct(const FArguments & InArgs)
```

AST · строки 14–48

```
16 Объявляет — const TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
21 Вызывает AddHeader(VerticalBox, LOCTEXT("App", "App"))
22 Вызывает AddCategory(VerticalBox, LOCTEXT("App", "App"), { { TEXT("AppIcon"), TEXT("AppIcon.Small") } })
25 Вызывает AddHeader(VerticalBox, LOCTEXT("Icons", "New Icons"))
26 Вызывает AddCategory(VerticalBox, LOCTEXT("Ack", "Ack"), { TEXT("Concert.Ack.Ack"), TEXT("Concert.Ack.Success"), TEXT("Concert.Ack.Failure") })
27 Вызывает AddCategory(VerticalBox, LOCTEXT("Archive", "Archive"), { TEXT("Concert.Icon.Archive") })
28 Вызывает AddCategory(VerticalBox, LOCTEXT("Client", "Client"), { TEXT("Concert.Icon.Client") })
29 Вызывает AddCategory(VerticalBox, LOCTEXT("CreateMultiUser", "CreateMultiUser"), { TEXT("Concert.Icon.CreateMultiUser") })
30 Вызывает AddCategory(VerticalBox, LOCTEXT("ExportImport", "ExportImport"), { TEXT("Concert.Icon.Export"), TEXT("Concert.Icon.Import") })
31 Вызывает AddCategory(VerticalBox, LOCTEXT("LogServer", "LogServer"), { TEXT("Concert.Icon.LogServer") })
32 Вызывает AddCategory(VerticalBox, LOCTEXT("LogSession", "LogSession"), { TEXT("Concert.Icon.LogSession") })
33 Вызывает AddCategory(VerticalBox, LOCTEXT("MultiUser", "MultiUser"), { TEXT("Concert.Icon.MultiUser") })
34 Вызывает AddCategory(VerticalBox, LOCTEXT("Muting", "Muting"), { TEXT("Concert.Muted"), TEXT("Concert.Unmuted") })
35 Вызывает AddCategory(VerticalBox, LOCTEXT("Package", "Package"), { TEXT("Concert.Icon.Package") })
36 Вызывает AddCategory(VerticalBox, LOCTEXT("PackageChanged", "Package Changed"), { TEXT("Concert.SessionContent.PackageAdded"), TEXT("Concert.SessionContent.PackageDeleted"), TEXT("Concert.SessionContent.PackageRenamed"), TEXT("Concert.SessionContent.PackageSaved") })
37 Вызывает AddCategory(VerticalBox, LOCTEXT("PackageTransmission", "PackageTransmission"), { TEXT("Concert.PackageTransmission.Success"), TEXT("Concert.PackageTransmission.Failure") })
38 Вызывает AddCategory(VerticalBox, LOCTEXT("Server", "Server"), { TEXT("Concert.Icon.Server") })
40 Операция — ChildSlot [ SNew(SBorder) .Padding(20.f) [ VerticalBox ] ]
```

<a id="sym-141477"></a>

## SMultiUserIcons::AddHeader

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.cpp, строка 50 · function

```
void SMultiUserIcons::AddHeader(const TSharedRef<SVerticalBox> & VerticalBox,FText Text)
```

AST · строки 50–67

```
52 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding(0.f, 10.f, 0.f, 5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.f, 0.f, 20.f, 0.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Text) .Justification(ETextJustify::Right) ] ]
```

<a id="sym-141478"></a>

## SMultiUserIcons::AddCategory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.cpp, строка 69 · function

```
void SMultiUserIcons::AddCategory(const TSharedRef<SVerticalBox> & VerticalBox,FText Text,const TArray<FName> & IconNames)
```

AST · строки 69–107

```
71 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
73 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.f, 0.f, 20.f, 0.f) .FillWidth(0.3f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Text) .Justification(ETextJustify::Right) ] +SHorizontalBox::Slot() .FillWidth(0.7f) [ HorizontalBox ] ]
95 Перебор — for (const FName& IconName : IconNames)
97   Операция — HorizontalBox->AddSlot() .Padding(5.f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FConcertServerStyle::Get().GetBrush(IconName)) ]
```

<a id="sym-141479"></a>

## SMultiUserIcons::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.h, строка 14 · function

```
SMultiUserIcons::SLATE_BEGIN_ARGS(SMultiUserIcons)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-141480"></a>

## SMultiUserIcons::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.h, строка 16 · prototype

```
SMultiUserIcons::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-141481"></a>

## SMultiUserIcons::AddHeader

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.h, строка 22 · prototype

```
void SMultiUserIcons::AddHeader(const TSharedRef<SVerticalBox> & VerticalBox,FText Text)
```

[Разбор связанной реализации](symbols-0142.md#sym-141477)

<a id="sym-141482"></a>

## SMultiUserIcons::AddCategory

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Widgets/Util/SMultiUserIcons.h, строка 23 · prototype

```
void SMultiUserIcons::AddCategory(const TSharedRef<SVerticalBox> & VerticalBox,FText Text,const TArray<FName> & IconNames)
```

[Разбор связанной реализации](symbols-0142.md#sym-141478)

<a id="sym-141483"></a>

## ConcertServerTabs::GetSessionBrowserTabId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerTabs.cpp, строка 6 · function

```
FName ConcertServerTabs::GetSessionBrowserTabId()
```

AST · строки 6–10

```
8 Объявляет — static FName SessionBrowserTabId("SessionBrowserTabId");
9 Возвращает SessionBrowserTabId
```

<a id="sym-141484"></a>

## ConcertServerTabs::GetClientsTabID

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerTabs.cpp, строка 12 · function

```
FName ConcertServerTabs::GetClientsTabID()
```

AST · строки 12–16

```
14 Объявляет — static FName ClientsTabID("ClientsTabID");
15 Возвращает ClientsTabID
```

<a id="sym-141485"></a>

## ConcertServerTabs::GetSessionBrowserTabId

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerTabs.h, строка 10 · prototype

```
FName ConcertServerTabs::GetSessionBrowserTabId()
```

[Разбор связанной реализации](symbols-0142.md#sym-141483)

<a id="sym-141486"></a>

## ConcertServerTabs::GetClientsTabID

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerTabs.h, строка 11 · prototype

```
FName ConcertServerTabs::GetClientsTabID()
```

[Разбор связанной реализации](symbols-0142.md#sym-141484)

<a id="sym-141487"></a>

## UE::MultiUserServer::FConcertServerWindowController::FConcertServerWindowController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 26 · function

```
UE::MultiUserServer::FConcertServerWindowController::FConcertServerWindowController(const FConcertServerWindowInitParams & Params)
```

AST · строки 26–37

```
27 Инициализирует — : MultiUserServerLayoutIni(Params.MultiUserServerLayoutIni) , ServerInstance(Params.Server) , SessionBrowserController(MakeShared<FConcertServerSessionBrowserController>()) , ClientsController(MakeShared<FConcertClientsTabController>()) , ConcertComponents(Params.AdditionalConcertComponents)
33 Вызывает ConcertComponents.Add(SessionBrowserController)
34 Вызывает ConcertComponents.Add(ClientsController)
36 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FConcertServerWindowController::SaveTabManagerLayout)
```

<a id="sym-141488"></a>

## UE::MultiUserServer::FConcertServerWindowController::~FConcertServerWindowController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 39 · function

```
UE::MultiUserServer::FConcertServerWindowController::~FConcertServerWindowController()
```

AST · строки 39–43

```
41 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
42 Вызывает UnregisterFromSessionDestructionEvents()
```

<a id="sym-141489"></a>

## UE::MultiUserServer::FConcertServerWindowController::CreateWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 45 · function

```
TSharedRef<SWindow> UE::MultiUserServer::FConcertServerWindowController::CreateWindow()
```

AST · строки 45–91

```
47 Объявляет — FDisplayMetrics DisplayMetrics;
48 Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
49 Объявляет — const float DPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
51 Объявляет — constexpr bool bEmbedTitleAreaContent = true;
52 Объявляет — const FVector2D ClientSize(1000.0f * DPIScaleFactor, 800.0f * DPIScaleFactor);
53 Объявляет — TSharedRef<SWindow> RootWindowRef = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "Unreal Multi User Server")) .CreateTitleBar(!bEmbedTitleAreaContent) .SupportsMaximize(true) .SupportsMinimize(true) .IsInitiallyMaximized(false) .IsInitiallyMinimized(false) .SizingRule(ESizingRule::UserSized) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(ClientSize) .AdjustInitialSizeAndPositionForDPIScale(false);
64 Записывает в RootWindow значение RootWindowRef
66 Объявляет — constexpr bool bShowRootWindowImmediately = false;
67 Вызывает FSlateApplication::Get().AddWindow(RootWindowRef, bShowRootWindowImmediately)
68 Вызывает FGlobalTabmanager::Get()->SetRootWindow(RootWindowRef)
69 Вызывает FGlobalTabmanager::Get()->SetAllowWindowMenuBar(true)
70 Вызывает FSlateNotificationManager::Get().SetRootWindow(RootWindowRef)
72 Объявляет — const TSharedRef<FTabManager::FStack> MainStack = FTabManager::NewStack();
73 Вызывает InitComponents(MainStack)
74 Объявляет — const TSharedRef<FTabManager::FArea> MainWindowArea = FTabManager::NewPrimaryArea();
75 Объявляет — const TSharedRef<FTabManager::FLayout> DefaultLayout = FTabManager::NewLayout("UnrealMultiUserServerLayout_v1.0");
76 Вызывает MainWindowArea->Split(MainStack)
77 Вызывает DefaultLayout->AddArea(MainWindowArea)
79 Записывает в PersistentLayout значение FLayoutSaveRestore::LoadFromConfig(MultiUserServerLayoutIni, DefaultLayout)
80 Объявляет — TSharedPtr<SWidget> Content = FGlobalTabmanager::Get()->RestoreFrom(PersistentLayout.ToSharedRef(), RootWindow, bEmbedTitleAreaContent, EOutputCanBeNullptr::Never);
81 Вызывает RootWindow->SetContent(Content.ToSharedRef())
83 Вызывает RootWindow->SetOnWindowClosed(FOnWindowClosed::CreateRaw(this, &FConcertServerWindowController::OnWindowClosed))
84 Вызывает RootWindow->ShowWindow()
85 Объявляет — constexpr bool bForceWindowToFront = true;
86 Вызывает RootWindow->BringToFront(bForceWindowToFront)
88 Вызывает RegisterForSessionDestructionEvents()
89 Вызывает SessionBrowserController->OpenTab()
90 Возвращает RootWindowRef
```

<a id="sym-141490"></a>

## UE::MultiUserServer::FConcertServerWindowController::OpenSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 93 · function

```
void UE::MultiUserServer::FConcertServerWindowController::OpenSessionTab(const FGuid & SessionId)
```

AST · строки 93–99

```
95 Если (const TSharedPtr<FConcertSessionTabBase> SessionTab = GetOrRegisterSessionTab(SessionId))
97   Вызывает SessionTab->OpenSessionTab()
```

<a id="sym-141491"></a>

## UE::MultiUserServer::FConcertServerWindowController::DestroySessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 101 · function

```
void UE::MultiUserServer::FConcertServerWindowController::DestroySessionTab(const FGuid & SessionId)
```

Передаёт управление RegisteredSessions.Remove с аргументами SessionId. Сам вызов записан как отдельная инструкция.

AST · строки 101–105

```
104 Вызывает RegisteredSessions.Remove(SessionId)
```

<a id="sym-141492"></a>

## UE::MultiUserServer::FConcertServerWindowController::GetOrRegisterSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 107 · function

```
TSharedPtr<FConcertSessionTabBase> UE::MultiUserServer::FConcertServerWindowController::GetOrRegisterSessionTab(const FGuid & SessionId)
```

AST · строки 107–135

```
109 Если (const TSharedRef<FConcertSessionTabBase>* FoundId = RegisteredSessions.Find(SessionId))
111   Возвращает *FoundId
114 Если (const TSharedPtr<IConcertServerSession> Session = ServerInstance->GetConcertServer()->GetLiveSession(SessionId))
116   Объявляет — const TSharedRef<FLiveConcertSessionTab> SessionTab = MakeShared<FLiveConcertSessionTab>( Session.ToSharedRef(), ServerInstance, RootWindow.ToSharedRef(), FLiveConcertSessionTab::FShowConnectedClients::CreateSP(this, &FConcertServerWindowController::ShowConnectedClients) );
122   Вызывает RegisteredSessions.Add(SessionId, SessionTab)
123   Возвращает SessionTab
126 Объявляет — const bool bIsArchivedSession = ServerInstance->GetConcertServer()->GetArchivedSessionInfo(SessionId).IsSet();
127 Если (bIsArchivedSession)
129   Объявляет — const TSharedRef<FArchivedConcertSessionTab> SessionTab = MakeShared<FArchivedConcertSessionTab>(SessionId, ServerInstance, RootWindow.ToSharedRef());
130   Вызывает RegisteredSessions.Add(SessionId, SessionTab)
131   Возвращает SessionTab
134 Возвращает nullptr
```

<a id="sym-141493"></a>

## UE::MultiUserServer::FConcertServerWindowController::InitComponents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 137 · function

```
void UE::MultiUserServer::FConcertServerWindowController::InitComponents(const TSharedRef<FTabManager::FStack> & MainArea)
```

AST · строки 137–144

```
139 Объявляет — const FConcertComponentInitParams Params { ServerInstance, SharedThis(this), MainArea };
140 Перебор — for (const TSharedRef<IConcertComponent>& ConcertComponent : ConcertComponents)
142   Вызывает ConcertComponent->Init(Params)
```

<a id="sym-141494"></a>

## UE::MultiUserServer::FConcertServerWindowController::RegisterForSessionDestructionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 146 · function

```
void UE::MultiUserServer::FConcertServerWindowController::RegisterForSessionDestructionEvents()
```

AST · строки 146–150

```
148 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().AddSP(this, &FConcertServerWindowController::OnLiveSessionDestroyed)
149 Вызывает ConcertServerEvents::OnArchivedSessionDestroyed().AddSP(this, &FConcertServerWindowController::OnArchivedSessionDestroyed)
```

<a id="sym-141495"></a>

## UE::MultiUserServer::FConcertServerWindowController::UnregisterFromSessionDestructionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 152 · function

```
void UE::MultiUserServer::FConcertServerWindowController::UnregisterFromSessionDestructionEvents() const
```

AST · строки 152–156

```
154 Вызывает ConcertServerEvents::OnLiveSessionDestroyed().RemoveAll(this)
155 Вызывает ConcertServerEvents::OnArchivedSessionDestroyed().RemoveAll(this)
```

<a id="sym-141496"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 158 · function

```
void UE::MultiUserServer::FConcertServerWindowController::OnLiveSessionDestroyed(const IConcertServer &,TSharedRef<IConcertServerSession> InLiveSession)
```

AST · строки 158–161

```
160 Вызывает DestroySessionTab(InLiveSession->GetId())
```

<a id="sym-141497"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 163 · function

```
void UE::MultiUserServer::FConcertServerWindowController::OnArchivedSessionDestroyed(const IConcertServer &,const FGuid & InArchivedSessionId)
```

Передаёт управление DestroySessionTab с аргументами InArchivedSessionId. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает DestroySessionTab(InArchivedSessionId)
```

<a id="sym-141498"></a>

## UE::MultiUserServer::FConcertServerWindowController::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 168 · function

```
void UE::MultiUserServer::FConcertServerWindowController::ShowConnectedClients(const TSharedRef<IConcertServerSession> & ServerSession)
```

AST · строки 168–171

```
170 Вызывает ClientsController->ShowConnectedClients(ServerSession->GetId())
```

<a id="sym-141499"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnWindowClosed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 173 · function

```
void UE::MultiUserServer::FConcertServerWindowController::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 173–177

```
175 Вызывает SaveLayout()
176 Вызывает RootWindow.Reset()
```

<a id="sym-141500"></a>

## UE::MultiUserServer::FConcertServerWindowController::SaveLayout

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 179 · function

```
void UE::MultiUserServer::FConcertServerWindowController::SaveLayout() const
```

AST · строки 179–186

```
181 Если (PersistentLayout)
183   Вызывает FLayoutSaveRestore::SaveToConfig(MultiUserServerLayoutIni, PersistentLayout.ToSharedRef())
184   Вызывает GConfig->Flush(false, MultiUserServerLayoutIni)
```

<a id="sym-141501"></a>

## UE::MultiUserServer::FConcertServerWindowController::SaveTabManagerLayout

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.cpp, строка 188 · function

```
void UE::MultiUserServer::FConcertServerWindowController::SaveTabManagerLayout()
```

AST · строки 188–191

```
190 Вызывает FGlobalTabmanager::Get()->SaveAllVisualState()
```

<a id="sym-141502"></a>

## UE::MultiUserServer::FConcertServerWindowInitParams::FConcertServerWindowInitParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 32 · function

```
UE::MultiUserServer::FConcertServerWindowInitParams::FConcertServerWindowInitParams(TSharedRef<IConcertSyncServer> Server,FString MultiUserServerLayoutIni=FString ())
```

AST · строки 32–35

```
33 Инициализирует — : Server(Server) , MultiUserServerLayoutIni(MoveTemp(MultiUserServerLayoutIni))
35 Пустое тело функции.
```

<a id="sym-141503"></a>

## UE::MultiUserServer::FConcertServerWindowController::FConcertServerWindowController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 43 · prototype

```
UE::MultiUserServer::FConcertServerWindowController::FConcertServerWindowController(const FConcertServerWindowInitParams & Params)
```

[Разбор связанной реализации](symbols-0142.md#sym-141487)

<a id="sym-141504"></a>

## UE::MultiUserServer::FConcertServerWindowController::~FConcertServerWindowController

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 44 · prototype

```
UE::MultiUserServer::FConcertServerWindowController::~FConcertServerWindowController()
```

[Разбор связанной реализации](symbols-0142.md#sym-141488)

<a id="sym-141505"></a>

## UE::MultiUserServer::FConcertServerWindowController::CreateWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 46 · prototype

```
TSharedRef<SWindow> UE::MultiUserServer::FConcertServerWindowController::CreateWindow()
```

[Разбор связанной реализации](symbols-0142.md#sym-141489)

<a id="sym-141506"></a>

## UE::MultiUserServer::FConcertServerWindowController::GetRootWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 47 · function

```
TSharedPtr<SWindow> UE::MultiUserServer::FConcertServerWindowController::GetRootWindow() const
```

AST · строки 47–47

```
47 Возвращает RootWindow
```

<a id="sym-141507"></a>

## UE::MultiUserServer::FConcertServerWindowController::OpenSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 50 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::OpenSessionTab(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141490)

Комментарий исходника

```
Opens or draws attention to the tab for the given live or archived session ID
```

<a id="sym-141508"></a>

## UE::MultiUserServer::FConcertServerWindowController::DestroySessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 53 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::DestroySessionTab(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141491)

Комментарий исходника

```
Destroys the tab associated with this live or archived session ID.
```

<a id="sym-141509"></a>

## UE::MultiUserServer::FConcertServerWindowController::InitComponents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 75 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::InitComponents(const TSharedRef<FTabManager::FStack> & MainArea)
```

[Разбор связанной реализации](symbols-0142.md#sym-141493)

<a id="sym-141510"></a>

## UE::MultiUserServer::FConcertServerWindowController::GetOrRegisterSessionTab

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 78 · prototype

```
TSharedPtr<FConcertSessionTabBase> UE::MultiUserServer::FConcertServerWindowController::GetOrRegisterSessionTab(const FGuid & SessionId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141492)

Комментарий исходника

```
Gets the manager for a session tab if the session ID is valid
```

<a id="sym-141511"></a>

## UE::MultiUserServer::FConcertServerWindowController::RegisterForSessionDestructionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 80 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::RegisterForSessionDestructionEvents()
```

[Разбор связанной реализации](symbols-0142.md#sym-141494)

<a id="sym-141512"></a>

## UE::MultiUserServer::FConcertServerWindowController::UnregisterFromSessionDestructionEvents

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 81 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::UnregisterFromSessionDestructionEvents() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141495)

<a id="sym-141513"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnLiveSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 82 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::OnLiveSessionDestroyed(const IConcertServer &,TSharedRef<IConcertServerSession> InLiveSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141496)

<a id="sym-141514"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnArchivedSessionDestroyed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 83 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::OnArchivedSessionDestroyed(const IConcertServer &,const FGuid & InArchivedSessionId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141497)

<a id="sym-141515"></a>

## UE::MultiUserServer::FConcertServerWindowController::ShowConnectedClients

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 85 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::ShowConnectedClients(const TSharedRef<IConcertServerSession> & ServerSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141498)

<a id="sym-141516"></a>

## UE::MultiUserServer::FConcertServerWindowController::OnWindowClosed

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 87 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0142.md#sym-141499)

<a id="sym-141517"></a>

## UE::MultiUserServer::FConcertServerWindowController::SaveLayout

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 88 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::SaveLayout() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141500)

<a id="sym-141518"></a>

## UE::MultiUserServer::FConcertServerWindowController::SaveTabManagerLayout

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ConcertServerWindowController.h, строка 91 · prototype

```
void UE::MultiUserServer::FConcertServerWindowController::SaveTabManagerLayout()
```

[Разбор связанной реализации](symbols-0142.md#sym-141501)

Комментарий исходника

```
Saves the layout of the global tab manager (on shutdown).
```

<a id="sym-141519"></a>

## UE::MultiUserServer::FConcertComponentInitParams::FConcertComponentInitParams

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/IConcertComponent.h, строка 24 · function

```
UE::MultiUserServer::FConcertComponentInitParams::FConcertComponentInitParams(TSharedRef<IConcertSyncServer> Server,TSharedRef<FConcertServerWindowController> WindowController,TSharedRef<FTabManager::FStack> MainStack)
```

AST · строки 24–28

```
25 Инициализирует — : Server(MoveTemp(Server)) , WindowController(MoveTemp(WindowController)) , MainStack(MoveTemp(MainStack))
28 Пустое тело функции.
```

<a id="sym-141520"></a>

## UE::MultiUserServer::IConcertComponent::~IConcertComponent

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/IConcertComponent.h, строка 36 · prototype

```
UE::MultiUserServer::IConcertComponent::~IConcertComponent()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141521"></a>

## UE::MultiUserServer::IConcertComponent::Init

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/IConcertComponent.h, строка 39 · function

```
void UE::MultiUserServer::IConcertComponent::Init(const FConcertComponentInitParams & Params)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-141522"></a>

## UE::MultiUserServer::FModalWindowManager::FModalWindowManager

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 7 · function

```
UE::MultiUserServer::FModalWindowManager::FModalWindowManager(const TSharedRef<SWindow> & MainWindow)
```

Границы Ctags · строки 7–28

```
9 Вызывает MainWindow->GetOnWindowActivatedEvent().AddRaw(this, &FModalWindowManager::OnMainWindowActivated)
12 Вызывает MainWindow->GetOnWindowClosedEvent().AddLambda([this](const TSharedRef<SWindow>&) { // One way to close root window while fake modal is open: // 1. Hover MU server window icon (on Windows) // 2. Close root window bRootWindowIsValid = false; for (TWeakPtr<SWindow> ModalWindow : TArray(WindowStack)) { if (TSharedPtr<SWindow> Pin = ModalWindow.Pin()) { Pin->RequestDestroyWindow(); } } WindowStack.Empty(); })
```

<a id="sym-141523"></a>

## UE::MultiUserServer::FModalWindowManager::FModalWindowManager::__anon3bae20e80102

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 13 · function

```
UE::MultiUserServer::FModalWindowManager::FModalWindowManager::__anon3bae20e80102(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 13–27

```
12 Захват лямбды — [this]
17 Записывает в bRootWindowIsValid значение false
19 Перебор — for (TWeakPtr<SWindow> ModalWindow : TArray(WindowStack))
21   Если (TSharedPtr<SWindow> Pin = ModalWindow.Pin())
23     Вызывает Pin->RequestDestroyWindow()
26 Вызывает WindowStack.Empty()
```

<a id="sym-141524"></a>

## UE::MultiUserServer::FModalWindowManager::ShowFakeModalWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 30 · function

```
void UE::MultiUserServer::FModalWindowManager::ShowFakeModalWindow(const TSharedRef<SCustomDialog> & Dialog)
```

Границы Ctags · строки 30–37

```
32 Если (ensureMsgf(bRootWindowIsValid, TEXT("Root window has already been destroyed!")))
34   Вызывает Dialog->Show()
35   Вызывает PushWindow(Dialog)
```

<a id="sym-141525"></a>

## UE::MultiUserServer::FModalWindowManager::PushWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 39 · function

```
void UE::MultiUserServer::FModalWindowManager::PushWindow(const TSharedRef<SWindow> & Window)
```

Границы Ctags · строки 39–55

```
41 Если (ensureMsgf(bRootWindowIsValid, TEXT("Root window has already been destroyed!")))
43   Вызывает check(!WindowStack.Contains(Window))
44   Вызывает WindowStack.Push(Window)
46   Вызывает Window->GetOnWindowClosedEvent().AddLambda([this](const TSharedRef<SWindow>& Window) { // Might request window destruction twice if (WindowStack.Contains(Window)) { PopWindow(); } })
```

<a id="sym-141526"></a>

## UE::MultiUserServer::FModalWindowManager::PushWindow::__anon3bae20e80202

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 47 · function

```
UE::MultiUserServer::FModalWindowManager::PushWindow::__anon3bae20e80202(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [this]
49 Если (WindowStack.Contains(Window))
51   Вызывает PopWindow()
```

<a id="sym-141527"></a>

## UE::MultiUserServer::FModalWindowManager::PopWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 57 · function

```
void UE::MultiUserServer::FModalWindowManager::PopWindow()
```

Передаёт управление WindowStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 57–60

```
59 Вызывает WindowStack.Pop()
```

<a id="sym-141528"></a>

## UE::MultiUserServer::FModalWindowManager::OnMainWindowActivated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.cpp, строка 62 · function

```
void UE::MultiUserServer::FModalWindowManager::OnMainWindowActivated()
```

Границы Ctags · строки 62–72

```
64 Если (WindowStack.Num() > 0)
66   Если (const TSharedPtr<SWindow> PinnedWindow = WindowStack.Top().Pin())
68     Вызывает PinnedWindow->BringToFront()
69     Вызывает PinnedWindow->FlashWindow()
```

<a id="sym-141529"></a>

## UE::MultiUserServer::FModalWindowManager::FModalWindowManager

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.h, строка 22 · prototype

```
UE::MultiUserServer::FModalWindowManager::FModalWindowManager(const TSharedRef<SWindow> & MainWindow)
```

[Разбор связанной реализации](symbols-0142.md#sym-141522)

<a id="sym-141530"></a>

## UE::MultiUserServer::FModalWindowManager::ShowFakeModalWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.h, строка 24 · prototype

```
void UE::MultiUserServer::FModalWindowManager::ShowFakeModalWindow(const TSharedRef<SCustomDialog> & Dialog)
```

[Разбор связанной реализации](symbols-0142.md#sym-141524)

<a id="sym-141531"></a>

## UE::MultiUserServer::FModalWindowManager::PushWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.h, строка 27 · prototype

```
void UE::MultiUserServer::FModalWindowManager::PushWindow(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-0142.md#sym-141525)

Комментарий исходника

```
Called when a new fake modal window should be tracked on top of all windows.
```

<a id="sym-141532"></a>

## UE::MultiUserServer::FModalWindowManager::PopWindow

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.h, строка 29 · prototype

```
void UE::MultiUserServer::FModalWindowManager::PopWindow()
```

[Разбор связанной реализации](symbols-0142.md#sym-141527)

Комментарий исходника

```
Called when a fake modal window should no longer be tracked, i.e. when it is closed.
```

<a id="sym-141533"></a>

## UE::MultiUserServer::FModalWindowManager::OnMainWindowActivated

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Private/Window/ModalWindowManager.h, строка 38 · prototype

```
void UE::MultiUserServer::FModalWindowManager::OnMainWindowActivated()
```

[Разбор связанной реализации](symbols-0142.md#sym-141528)

<a id="sym-141534"></a>

## IMultiUserServerModule::Get

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Public/IMultiUserServerModule.h, строка 22 · function

```
IMultiUserServerModule & IMultiUserServerModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName ModuleName = "MultiUserServer";
25 Возвращает FModuleManager::LoadModuleChecked<IMultiUserServerModule>(ModuleName)
```

<a id="sym-141535"></a>

## IMultiUserServerModule::IsAvailable

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Public/IMultiUserServerModule.h, строка 33 · function

```
bool IMultiUserServerModule::IsAvailable()
```

AST · строки 33–37

```
35 Объявляет — static const FName ModuleName = "MultiUserServer";
36 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-141536"></a>

## IMultiUserServerModule::InitSlateForServer

Plugins/Developer/Concert/ConcertApp/MultiUserServer/Source/MultiUserServer/Public/IMultiUserServerModule.h, строка 40 · prototype

```
void IMultiUserServerModule::InitSlateForServer(FConcertSyncServerLoopInitArgs & InitArgs)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141537"></a>

## UE::ConcertInsightsClient::FClientTraceControls::FClientTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 14 · function

```
UE::ConcertInsightsClient::FClientTraceControls::FClientTraceControls()
```

AST · строки 14–21

```
16 Если (const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
18   Вызывает Client->GetConcertClient()->OnSessionStartup().AddRaw(this, &FClientTraceControls::OnSessionStart)
19   Вызывает Client->GetConcertClient()->OnSessionShutdown().AddRaw(this, &FClientTraceControls::OnSessionStopped)
```

<a id="sym-141538"></a>

## UE::ConcertInsightsClient::FClientTraceControls::~FClientTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 23 · function

```
UE::ConcertInsightsClient::FClientTraceControls::~FClientTraceControls()
```

AST · строки 23–36

```
25 Если (!IConcertSyncClientModule::IsAvailable())
27   Завершает вызов без значения
30 Если (const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
32   Вызывает Client->GetConcertClient()->OnSessionStartup().RemoveAll(this)
```

<a id="sym-141539"></a>

## UE::ConcertInsightsClient::FClientTraceControls::GetDefaultSynchronizedTraceArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 38 · function

```
ConcertInsightsCore::FStartTraceArgs UE::ConcertInsightsClient::FClientTraceControls::GetDefaultSynchronizedTraceArgs() const
```

AST · строки 38–60

```
40 Объявляет — EditorTraceUtilities::IEditorTraceUtilitiesModule& Module = EditorTraceUtilities::IEditorTraceUtilitiesModule::Get();
41 Объявляет — const EditorTraceUtilities::FStatusBarTraceSettings& Settings = Module.GetTraceSettings();
43 Объявляет — ConcertInsightsCore::FStartTraceArgs Result;
44 Выбор ветви — switch (Settings.TraceDestination)
46   Ветка EditorTraceUtilities::ETraceDestination::TraceStore
47     Записывает в Result.ConnectionType значение EConcertTraceTargetType::Network
49     Записывает в Result.Target значение UConcertInsightsClientSettings::Get()->SynchronizedTraceDestinationIP
50     Выходит из ближайшего цикла или switch — break;
51   Ветка EditorTraceUtilities::ETraceDestination::File
52     Записывает в Result.ConnectionType значение EConcertTraceTargetType::File
53     Записывает в Result.Target значение nullptr
54     Выходит из ближайшего цикла или switch — break;
55   Ветка default
56     Вызывает checkNoEntry()
59 Возвращает Result
```

<a id="sym-141540"></a>

## UE::ConcertInsightsClient::FClientTraceControls::CanSendRequestsToEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 62 · function

```
bool UE::ConcertInsightsClient::FClientTraceControls::CanSendRequestsToEndpoint(const FGuid & EndpointId,const IConcertSession & Session) const
```

AST · строки 62–68

```
65 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
66 Объявляет — const TSharedPtr<IConcertClientSession> ClientSession = Client->GetConcertClient()->GetCurrentSession();
67 Возвращает !ClientSession || EndpointId != ClientSession->GetSessionClientEndpointId()
```

<a id="sym-141541"></a>

## UE::ConcertInsightsClient::FClientTraceControls::GetInitEventArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 70 · function

```
ConcertInsightsCore::FInitArgs UE::ConcertInsightsClient::FClientTraceControls::GetInitEventArgs() const
```

AST · строки 70–80

```
72 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
73 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession();
74 Если (!Session)
76   Возвращает {}
79 Возвращает { Session->GetSessionClientEndpointId(), Session->GetLocalClientInfo().DisplayName, false }
```

<a id="sym-141542"></a>

## UE::ConcertInsightsClient::FClientTraceControls::OnSessionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 82 · function

```
void UE::ConcertInsightsClient::FClientTraceControls::OnSessionStart(TSharedRef<IConcertClientSession> Session)
```

Передаёт управление RegisterTraceRequestsHandler с аргументами Session. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает RegisterTraceRequestsHandler(Session)
```

<a id="sym-141543"></a>

## UE::ConcertInsightsClient::FClientTraceControls::OnSessionStopped

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.cpp, строка 87 · function

```
void UE::ConcertInsightsClient::FClientTraceControls::OnSessionStopped(TSharedRef<IConcertClientSession> Session)
```

Передаёт управление OnLeaveSession с аргументами *Session. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает OnLeaveSession(*Session)
```

<a id="sym-141544"></a>

## UE::ConcertInsightsClient::FClientTraceControls::GetDefaultSynchronizedTraceArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 24 · prototype

```
ConcertInsightsCore::FStartTraceArgs UE::ConcertInsightsClient::FClientTraceControls::GetDefaultSynchronizedTraceArgs() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141539)

Комментарий исходника

```
~ Begin FTraceControls Interface
```

<a id="sym-141545"></a>

## UE::ConcertInsightsClient::FClientTraceControls::CanSendRequestsToEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 25 · prototype

```
bool UE::ConcertInsightsClient::FClientTraceControls::CanSendRequestsToEndpoint(const FGuid & EndpointId,const IConcertSession & Session) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141540)

<a id="sym-141546"></a>

## UE::ConcertInsightsClient::FClientTraceControls::GetInitEventArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 26 · prototype

```
ConcertInsightsCore::FInitArgs UE::ConcertInsightsClient::FClientTraceControls::GetInitEventArgs() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141541)

<a id="sym-141547"></a>

## UE::ConcertInsightsClient::FClientTraceControls::FClientTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 31 · prototype

```
UE::ConcertInsightsClient::FClientTraceControls::FClientTraceControls()
```

[Разбор связанной реализации](symbols-0142.md#sym-141537)

<a id="sym-141548"></a>

## UE::ConcertInsightsClient::FClientTraceControls::OnSessionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 33 · prototype

```
void UE::ConcertInsightsClient::FClientTraceControls::OnSessionStart(TSharedRef<IConcertClientSession> Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141542)

<a id="sym-141549"></a>

## UE::ConcertInsightsClient::FClientTraceControls::OnSessionStopped

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ClientTraceControls.h, строка 34 · prototype

```
void UE::ConcertInsightsClient::FClientTraceControls::OnSessionStopped(TSharedRef<IConcertClientSession> Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141543)

<a id="sym-141550"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.cpp, строка 15 · function

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::StartupModule()
```

AST · строки 15–18

```
17 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FConcertInsightsClientModule::PostEngineInit)
```

<a id="sym-141551"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.cpp, строка 20 · function

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::ShutdownModule()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-141552"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::PostEngineInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.cpp, строка 23 · function

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::PostEngineInit()
```

AST · строки 23–33

```
25 Если (FSlateApplicationBase::IsInitialized())
28   Вызывает ExtendEditorStatusBarWithMultiUserWidget()
30   Записывает в TraceControls значение ConcertInsightsCore::FTraceControls::Make<FClientTraceControls>()
31   Вызывает ExtendMultiUserStatusBarWithInsights(*TraceControls)
```

<a id="sym-141553"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.h, строка 16 · prototype

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::StartupModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141550)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-141554"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.h, строка 17 · prototype

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141551)

<a id="sym-141555"></a>

## UE::ConcertInsightsClient::FConcertInsightsClientModule::PostEngineInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClient.h, строка 25 · prototype

```
void UE::ConcertInsightsClient::FConcertInsightsClientModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0142.md#sym-141552)

<a id="sym-141556"></a>

## UConcertInsightsClientSettings::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/ConcertInsightsClientSettings.h, строка 14 · function

```
UConcertInsightsClientSettings * UConcertInsightsClientSettings::Get()
```

AST · строки 14–14

```
14 Возвращает GetMutableDefault<UConcertInsightsClientSettings>()
```

<a id="sym-141557"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.cpp, строка 13 · function

```
void UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct(const FArguments & InArgs)
```

AST · строки 13–50

```
15 Операция — ChildSlot [ SNew(SEditableTextBox) .MinDesiredWidth(100.f) .Text_Lambda([](){ return FText::FromString(UConcertInsightsClientSettings::Get()->SynchronizedTraceDestinationIP); }) .OnTextCommitted_Lambda([](const FText& Text, ETextCommit::Type) { UConcertInsightsClientSettings* Settings = UConcertInsightsClientSettings::Get(); const FString TextString = Text.ToString(); if (Settings->SynchronizedTraceDestinationIP != TextString) { Settings->SynchronizedTraceDestinationIP = Text.ToString(); Settings->SaveConfig(); } }) .OnVerifyTextChanged_Lambda([](const FText& TextToVerify, FText& Error) { const FString TextString = TextToVerify.ToString(); if (TextString.Equals(TEXT("localhost"), ESearchCase::IgnoreCase)) { return true; } // Regex for matching ipv4 address stolen from https://www.oreilly.com/library/view/regular-expressions-cookbook/9780596802837/ch07s16.html const FRegexPattern Pattern(TEXT("^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$")); FRegexMatcher Matcher(Pattern, TextString); const bool bIsIp = Matcher.FindNext(); if (!bIsIp) { Error = LOCTEXT("InvalidIp", "Invalid IPv4 Address"); } return bIsIp; }) ]
```

<a id="sym-141558"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.cpp, строка 19 · function

```
UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90102()
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Возвращает FText::FromString(UConcertInsightsClientSettings::Get()->SynchronizedTraceDestinationIP)
```

<a id="sym-141559"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.cpp, строка 21 · function

```
UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90202(const FText& Text, ETextCommit::Type)
```

Лямбда AST · строки 21–29

```
20 Захват лямбды — []
22 Объявляет — UConcertInsightsClientSettings* Settings = UConcertInsightsClientSettings::Get();
23 Объявляет — const FString TextString = Text.ToString();
24 Если (Settings->SynchronizedTraceDestinationIP != TextString)
26   Записывает в Settings->SynchronizedTraceDestinationIP значение Text.ToString()
27   Вызывает Settings->SaveConfig()
```

<a id="sym-141560"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.cpp, строка 31 · function

```
UE::ConcertInsightsClient::SEditTraceDestinationWidget::Construct::__anon3ecd30c90302(const FText& TextToVerify, FText& Error)
```

Лямбда AST · строки 31–48

```
30 Захват лямбды — []
32 Объявляет — const FString TextString = TextToVerify.ToString();
33 Если (TextString.Equals(TEXT("localhost"), ESearchCase::IgnoreCase))
35   Возвращает true
39 Объявляет — const FRegexPattern Pattern(TEXT("^(?:[0-9]{1,3}\\.){3}[0-9]{1,3}$"));
40 Объявляет — FRegexMatcher Matcher(Pattern, TextString);
42 Объявляет — const bool bIsIp = Matcher.FindNext();
43 Если (!bIsIp)
45   Записывает в Error значение LOCTEXT("InvalidIp", "Invalid IPv4 Address")
47 Возвращает bIsIp
```

<a id="sym-141561"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.h, строка 14 · function

```
UE::ConcertInsightsClient::SEditTraceDestinationWidget::SLATE_BEGIN_ARGS(SEditTraceDestinationWidget)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-141562"></a>

## UE::ConcertInsightsClient::SEditTraceDestinationWidget::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SEditTraceDestinationWidget.h, строка 15 · prototype

```
UE::ConcertInsightsClient::SEditTraceDestinationWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-141563"></a>

## UE::ConcertInsightsClient::ExtendEditorStatusBarWithMultiUserWidget

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 25 · function

```
void UE::ConcertInsightsClient::ExtendEditorStatusBarWithMultiUserWidget()
```

AST · строки 25–34

```
27 Вызывает SMultiUserStatusBar::RegisterMultiUserToolMenu()
29 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(TEXT("LevelEditor.StatusBar.ToolBar"));
30 Объявляет — FToolMenuSection& MultiUserSection = Menu->AddSection(TEXT("MultiUser"), FText::GetEmpty(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
31 Вызывает MultiUserSection.AddEntry( FToolMenuEntry::InitWidget(TEXT("MultiUserStatusBar"), SNew(SMultiUserStatusBar), FText::GetEmpty(), true, false) )
```

<a id="sym-141564"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::RegisterMultiUserToolMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 36 · function

```
void UE::ConcertInsightsClient::SMultiUserStatusBar::RegisterMultiUserToolMenu()
```

AST · строки 36–44

```
38 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
39 Если (!ToolMenus->IsMenuRegistered(TEXT("MultiUser.StatusBarMenu")))
41   Вызывает ToolMenus->RegisterMenu(TEXT("MultiUser.StatusBarMenu"))
```

<a id="sym-141565"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::Construct

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 46 · function

```
void UE::ConcertInsightsClient::SMultiUserStatusBar::Construct(const FArguments & InArgs)
```

AST · строки 46–65

```
48 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText_Static(&SMultiUserStatusBar::GetConnectionTooltip) +SHorizontalBox::Slot() .AutoWidth() [ MakeComboButton() ] +SHorizontalBox::Slot() .AutoWidth() [ MakeSessionConnectionIndicator() ] ]
```

<a id="sym-141566"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeComboButton

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 67 · function

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeComboButton()
```

AST · строки 67–99

```
69 Возвращает SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .OnGetMenuContent(this, &SMultiUserStatusBar::MakeTraceMenu) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FConcertFrontendStyle::Get()->GetBrush(TEXT("Concert.MultiUser"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) // Last horizontal box should pad to the right so our status bar entry looks consistent with all the other status bar entries .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(LOCTEXT("MultiUser", "Multi User")) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) ] ]
```

<a id="sym-141567"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 101 · function

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator() const
```

AST · строки 101–130

```
103 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SScaleBox) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.FilledCircle")) .ColorAndOpacity_Lambda([this]() { return IsConnectedToSession() ? FStyleColors::AccentGreen : FStyleColors::AccentGray; }) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Static(&SMultiUserStatusBar::GetCurrentSessionLabel) ]
```

<a id="sym-141568"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator::__anond1e285d10102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 114 · function

```
UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator::__anond1e285d10102()
```

Лямбда AST · строки 114–118

```
113 Захват лямбды — [this]
115 Возвращает IsConnectedToSession() ? FStyleColors::AccentGreen : FStyleColors::AccentGray
```

<a id="sym-141569"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeTraceMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 132 · function

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeTraceMenu() const
```

AST · строки 132–144

```
134 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
135 Если (!ToolMenus->IsMenuRegistered(TEXT("MultiUser.StatusBarMenu")))
137   Вызывает ToolMenus->RegisterMenu(TEXT("MultiUser.StatusBarMenu"))
141 Объявляет — FToolMenuContext Context;
142 Объявляет — UToolMenu* Menu = UToolMenus::Get()->GenerateMenu(TEXT("MultiUser.StatusBarMenu"), Context);
143 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-141570"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::IsConnectedToSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 146 · function

```
bool UE::ConcertInsightsClient::SMultiUserStatusBar::IsConnectedToSession()
```

AST · строки 146–150

```
148 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
149 Возвращает Client && Client->GetConcertClient()->GetCurrentSession().IsValid()
```

<a id="sym-141571"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::GetConnectionTooltip

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 152 · function

```
FText UE::ConcertInsightsClient::SMultiUserStatusBar::GetConnectionTooltip()
```

AST · строки 152–160

```
154 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
155 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession();
156 Объявляет — const bool bIsConnected = Session.IsValid();
157 Возвращает bIsConnected ? FText::Format(LOCTEXT("ConnectionIndicator.OnlineFmt", "Connected to session {0}"), FText::FromString(Session->GetSessionInfo().SessionName)) : LOCTEXT("ConnectionIndicator.Offline", "Disconnected")
```

<a id="sym-141572"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::GetCurrentSessionLabel

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.cpp, строка 162 · function

```
FText UE::ConcertInsightsClient::SMultiUserStatusBar::GetCurrentSessionLabel()
```

AST · строки 162–170

```
164 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
165 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession();
166 Объявляет — const bool bIsConnected = Session.IsValid();
167 Возвращает bIsConnected ? FText::FromString(Session->GetSessionInfo().SessionName) : LOCTEXT("CurrentSession.None", "No session")
```

<a id="sym-141573"></a>

## UE::ConcertInsightsClient::ExtendEditorStatusBarWithMultiUserWidget

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 11 · prototype

```
void UE::ConcertInsightsClient::ExtendEditorStatusBarWithMultiUserWidget()
```

[Разбор связанной реализации](symbols-0142.md#sym-141563)

Комментарий исходника

```
Extends the editor status bar with the Multi-User widget.
```

<a id="sym-141574"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::RegisterMultiUserToolMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 18 · prototype

```
void UE::ConcertInsightsClient::SMultiUserStatusBar::RegisterMultiUserToolMenu()
```

[Разбор связанной реализации](symbols-0142.md#sym-141564)

Комментарий исходника

```
Register the UToolMenu for the combo button.
```

<a id="sym-141575"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::SLATE_BEGIN_ARGS

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 20 · function

```
UE::ConcertInsightsClient::SMultiUserStatusBar::SLATE_BEGIN_ARGS(SMultiUserStatusBar)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-141576"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::SLATE_END_ARGS

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 21 · prototype

```
UE::ConcertInsightsClient::SMultiUserStatusBar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-141577"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeComboButton

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 26 · prototype

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeComboButton()
```

[Разбор связанной реализации](symbols-0142.md#sym-141566)

<a id="sym-141578"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeSessionConnectionIndicator() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141567)

<a id="sym-141579"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::MakeTraceMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::ConcertInsightsClient::SMultiUserStatusBar::MakeTraceMenu() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141569)

<a id="sym-141580"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::IsConnectedToSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 31 · prototype

```
bool UE::ConcertInsightsClient::SMultiUserStatusBar::IsConnectedToSession()
```

[Разбор связанной реализации](symbols-0142.md#sym-141570)

<a id="sym-141581"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::GetConnectionTooltip

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 32 · prototype

```
FText UE::ConcertInsightsClient::SMultiUserStatusBar::GetConnectionTooltip()
```

[Разбор связанной реализации](symbols-0142.md#sym-141571)

<a id="sym-141582"></a>

## UE::ConcertInsightsClient::SMultiUserStatusBar::GetCurrentSessionLabel

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/SMultiUserStatusBar.h, строка 33 · prototype

```
FText UE::ConcertInsightsClient::SMultiUserStatusBar::GetCurrentSessionLabel()
```

[Разбор связанной реализации](symbols-0142.md#sym-141572)

<a id="sym-141583"></a>

## UE::ConcertInsightsClient::Private::IsInSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 22 · function

```
bool UE::ConcertInsightsClient::Private::IsInSession()
```

AST · строки 22–27

```
24 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
25 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession();
26 Возвращает Session.IsValid()
```

<a id="sym-141584"></a>

## UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 29 · function

```
FToolMenuEntry UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry(FClientTraceControls & Controls)
```

AST · строки 29–86

```
31 Объявляет — FToolMenuEntry ConcertTraceEntry = FToolMenuEntry::InitMenuEntry( TEXT("StartConcertTrace"), TAttribute<FText>::CreateLambda([&Controls]() { return Controls.IsTracing() ? LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.StopLabel", "Stop synchronized trace") : LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.StartLabel", "Start synchronized trace"); }), TAttribute<FText>::CreateLambda([&Controls]() { if (!Private::IsInSession()) { return LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.NotInSession", "Not in any Multi-User session. Join a session first."); } return Controls.IsTracing() ? LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.StopTrace", "Stops the synchronized trace across all participants") : LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.StartTrace", "Starts a synchronized trace across endpoints in the current Multi-User session."); }), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([&Controls]() { const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")); const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession(); if (!Session) { return; } if (Controls.IsTracing()) { Controls.StopSynchronizedTrace(); } else { FText ErrorReason; const bool bSuccess = Controls.StartSynchronizedTrace(Session.ToSharedRef(), &ErrorReason); if (!bSuccess) { FNotificationInfo Notification(LOCTEXT("NotificationTitle", "Synchronized Trace Failed")); Notification.SubText = ErrorReason; Notification.bFireAndForget = true; Notification.ExpireDuration = 4.f; FSlateNotificationManager::Get().AddNotification(Notification) ->SetCompletionState(SNotificationItem::CS_Fail); } } }), FCanExecuteAction::CreateLambda([]() { return Private::IsInSession();}) ) );
83 Записывает в ConcertTraceEntry.bShouldCloseWindowAfterMenuSelection значение false
85 Возвращает ConcertTraceEntry
```

<a id="sym-141585"></a>

## UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 34 · function

```
UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310102()
```

Лямбда AST · строки 34–38

```
33 Захват лямбды — [&Controls]
35 Возвращает Controls.IsTracing() ? LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.StopLabel", "Stop synchronized trace") : LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.StartLabel", "Start synchronized trace")
```

<a id="sym-141586"></a>

## UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 40 · function

```
UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310202()
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — [&Controls]
41 Если (!Private::IsInSession())
43   Возвращает LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.NotInSession", "Not in any Multi-User session. Join a session first.")
46 Возвращает Controls.IsTracing() ? LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.StopTrace", "Stops the synchronized trace across all participants") : LOCTEXT("Menu.Tracing.ToggleSynchronizedTrace.Tooltip.StartTrace", "Starts a synchronized trace across endpoints in the current Multi-User session.")
```

<a id="sym-141587"></a>

## UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 53 · function

```
UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310302()
```

Лямбда AST · строки 53–79

```
52 Захват лямбды — [&Controls]
54 Объявляет — const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
55 Объявляет — const TSharedPtr<IConcertClientSession> Session = Client->GetConcertClient()->GetCurrentSession();
56 Если (!Session)
58   Завершает вызов без значения
61 Если (Controls.IsTracing())
63   Вызывает Controls.StopSynchronizedTrace()
65 Иначе
67   Объявляет — FText ErrorReason;
68   Объявляет — const bool bSuccess = Controls.StartSynchronizedTrace(Session.ToSharedRef(), &ErrorReason);
69   Если (!bSuccess)
71     Объявляет — FNotificationInfo Notification(LOCTEXT("NotificationTitle", "Synchronized Trace Failed"));
72     Записывает в Notification.SubText значение ErrorReason
73     Записывает в Notification.bFireAndForget значение true
74     Записывает в Notification.ExpireDuration значение 4.f
75     Вызывает FSlateNotificationManager::Get().AddNotification(Notification) ->SetCompletionState(SNotificationItem::CS_Fail)
```

<a id="sym-141588"></a>

## UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310402

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 80 · function

```
UE::ConcertInsightsClient::Private::MakeSynchronizedTraceEntry::__anonebd55a310402()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает Private::IsInSession()
```

<a id="sym-141589"></a>

## UE::ConcertInsightsClient::Private::MakeTraceDestinationIpEntry

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 88 · function

```
FToolMenuEntry UE::ConcertInsightsClient::Private::MakeTraceDestinationIpEntry()
```

AST · строки 88–97

```
90 Возвращает FToolMenuEntry::InitWidget( TEXT("EditIp"), SNew(SEditTraceDestinationWidget), LOCTEXT("EditIp.Label", "Destination IP"), true, true, false, LOCTEXT("EditIp.ToolTip", "Enter the IP of the trace store to send all trace data to. Tracing will fail to start if the IP is invalid.") )
```

<a id="sym-141590"></a>

## UE::ConcertInsightsClient::ExtendMultiUserStatusBarWithInsights

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.cpp, строка 100 · function

```
void UE::ConcertInsightsClient::ExtendMultiUserStatusBarWithInsights(FClientTraceControls & Controls)
```

AST · строки 100–111

```
102 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(TEXT("MultiUser.StatusBarMenu"));
103 Если (!ToolMenu)
105   Завершает вызов без значения
108 Объявляет — FToolMenuSection& ControlsSection = ToolMenu->AddSection(TEXT("Tracing"), LOCTEXT("Menu.Tracing", "Tracing"));
109 Вызывает ControlsSection.AddEntry(Private::MakeSynchronizedTraceEntry(Controls))
110 Вызывает ControlsSection.AddEntry(Private::MakeTraceDestinationIpEntry())
```

<a id="sym-141591"></a>

## UE::ConcertInsightsClient::ExtendMultiUserStatusBarWithInsights

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Private/StatusBar/StatusBarExtension.h, строка 12 · prototype

```
void UE::ConcertInsightsClient::ExtendMultiUserStatusBarWithInsights(FClientTraceControls & Controls)
```

[Разбор связанной реализации](symbols-0142.md#sym-141590)

Комментарий исходника

```
Adds a sub-menu to the Multi User status bar.
```

<a id="sym-141592"></a>

## UE::ConcertInsightsClient::IConcertInsightsClientModule::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Public/IConcertInsightsClientModule.h, строка 24 · function

```
IConcertInsightsClientModule & UE::ConcertInsightsClient::IConcertInsightsClientModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "ConcertInsightsClient";
27 Возвращает FModuleManager::LoadModuleChecked<IConcertInsightsClientModule>(ModuleName)
```

<a id="sym-141593"></a>

## UE::ConcertInsightsClient::IConcertInsightsClientModule::IsAvailable

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsClient/Source/ConcertInsightsClient/Public/IConcertInsightsClientModule.h, строка 35 · function

```
bool UE::ConcertInsightsClient::IConcertInsightsClientModule::IsAvailable()
```

AST · строки 35–39

```
37 Объявляет — static const FName ModuleName = "ConcertInsightsClient";
38 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-141594"></a>

## UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/ConcertInsightsSynchronizedTrace.cpp, строка 9 · function

```
void UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-141595"></a>

## UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/ConcertInsightsSynchronizedTrace.cpp, строка 14 · function

```
void UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::ShutdownModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-141596"></a>

## UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/ConcertInsightsSynchronizedTrace.h, строка 14 · prototype

```
void UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141594)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-141597"></a>

## UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/ConcertInsightsSynchronizedTrace.h, строка 15 · prototype

```
void UE::ConcertInsightsSyncTrace::FConcertInsightsSyncTraceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141595)

<a id="sym-141598"></a>

## UE::ConcertInsightsCore::FTraceControls::FTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 15 · function

```
UE::ConcertInsightsCore::FTraceControls::FTraceControls()
```

AST · строки 15–19

```
17 Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &FTraceControls::OnTraceStarted)
18 Вызывает FTraceAuxiliary::OnTraceStopped.AddRaw(this, &FTraceControls::OnTraceStopped)
```

<a id="sym-141599"></a>

## UE::ConcertInsightsCore::FTraceControls::~FTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 21 · function

```
UE::ConcertInsightsCore::FTraceControls::~FTraceControls()
```

Передаёт управление FTraceAuxiliary::OnTraceStopped.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FTraceAuxiliary::OnTraceStopped.RemoveAll(this)
```

<a id="sym-141600"></a>

## UE::ConcertInsightsCore::FTraceControls::IsTracing

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 26 · function

```
bool UE::ConcertInsightsCore::FTraceControls::IsTracing() const
```

Возвращает результат FTraceAuxiliary::IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FTraceAuxiliary::IsConnected()
```

<a id="sym-141601"></a>

## UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 33 · function

```
bool UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace(TSharedRef<IConcertSession> Session,const FStartTraceArgs & Args,FText * FailReason)
```

AST · строки 33–72

```
35 Если (IsTracing())
37   Вызывает SET_REASON(FailReason, LOCTEXT("Reason.AlreadyRunning", "A trace is already in progress"))
38   Возвращает false
41 Если (!LocallyStartSynchronizedTrace({ Session }, Args))
43   Вызывает SET_REASON(FailReason, LOCTEXT("Reason.FailedToStart", "Failed to start local trace. See log."))
44   Возвращает false
47 Объявляет — FConcertTrace_StartSyncTrace_Request Request;
48 Записывает в Request.TraceArgs значение static_cast<FConcertTrace_StartTraceArgs>(Args)
49 Объявляет — auto SendRequest = [this, &Session, &Request](const FGuid& Endpoint) { if (CanSendRequestsToEndpoint(Endpoint, *Session)) { UE_LOGF(LogConcert, Verbose, "Sending synchronized trace request to client %ls", *Endpoint.ToString()); Session->SendCustomRequest<FConcertTrace_StartSyncTrace_Request, FConcertTrace_StartSyncTrace_Response>(Request, Endpoint) .Next([Endpoint](FConcertTrace_StartSyncTrace_Response&& Response) { UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Timeout, LogConcert, Warning, "Client %ls timed out answering synchronized trace request", *Endpoint.ToString()); UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Joined, LogConcert, Log, "Client %ls accepted synchronized trace request", *Endpoint.ToString()); UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Rejected, LogConcert, Error, "Client %ls rejected synchronized trace request", *Endpoint.ToString()); }); } };
65 Вызывает SendRequest(Session->GetSessionInfo().ServerEndpointId)
66 Перебор — for (const FGuid& ClientEndpoint : Session->GetSessionClientEndpointIds())
68   Вызывает SendRequest(ClientEndpoint)
71 Возвращает true
```

<a id="sym-141602"></a>

## UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace::__anon57f6d78a0102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 50 · function

```
UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace::__anon57f6d78a0102(const FGuid& Endpoint)
```

Лямбда AST · строки 50–63

```
49 Захват лямбды — [this, &Session, &Request]
51 Если (CanSendRequestsToEndpoint(Endpoint, *Session))
53   Вызывает UE_LOGF(LogConcert, Verbose, "Sending synchronized trace request to client %ls", *Endpoint.ToString())
55   Вызывает Session->SendCustomRequest<FConcertTrace_StartSyncTrace_Request, FConcertTrace_StartSyncTrace_Response>(Request, Endpoint) .Next([Endpoint](FConcertTrace_StartSyncTrace_Response&& Response) { UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Timeout, LogConcert, Warning, "Client %ls timed out answering synchronized trace request", *Endpoint.ToString()); UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Joined, LogConcert, Log, "Client %ls accepted synchronized trace request", *Endpoint.ToString()); UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Rejected, LogConcert, Error, "Client %ls rejected synchronized trace request", *Endpoint.ToString()); })
```

<a id="sym-141603"></a>

## UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace::__anon57f6d78a0102::__anon57f6d78a0202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 57 · function

```
UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace::__anon57f6d78a0102::__anon57f6d78a0202(FConcertTrace_StartSyncTrace_Response&& Response)
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [Endpoint]
58 Вызывает UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Timeout, LogConcert, Warning, "Client %ls timed out answering synchronized trace request", *Endpoint.ToString())
59 Вызывает UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Joined, LogConcert, Log, "Client %ls accepted synchronized trace request", *Endpoint.ToString())
60 Вызывает UE_CLOGF(Response.ErrorCode == EConcertTraceErrorCode::Rejected, LogConcert, Error, "Client %ls rejected synchronized trace request", *Endpoint.ToString())
```

<a id="sym-141604"></a>

## UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 74 · function

```
void UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace()
```

AST · строки 74–107

```
76 Если (!InProgressSynchronizedTrace)
78   Завершает вызов без значения
80 Вызывает UE_LOGF(LogConcert, Log, "Stopping synchronized trace...")
82 Объявляет — const TSharedPtr<IConcertSession> Session = InProgressSynchronizedTrace->TraceInitiator.Pin();
84 Вызывает InProgressSynchronizedTrace.Reset()
86 Если (Session)
88   Вызывает FTraceAuxiliary::Stop()
90   Объявляет — auto SendRequest = [this, &Session](const FGuid& Endpoint) { Session->SendCustomEvent(FConcertTrace_StopSyncTrace{}, { Endpoint } , EConcertMessageFlags::ReliableOrdered); };
95   Объявляет — const FGuid ServerEndpoint = Session->GetSessionInfo().ServerEndpointId;
96   Если (CanSendRequestsToEndpoint(ServerEndpoint, *Session))
98     Вызывает SendRequest(ServerEndpoint)
100   Перебор — for (const FGuid& ClientEndpointId : Session->GetSessionClientEndpointIds())
102     Вызывает SendRequest(ClientEndpointId)
106 Вызывает OnSynchronizedTraceStoppedDelegate.Broadcast()
```

<a id="sym-141605"></a>

## UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace::__anon57f6d78a0302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 91 · function

```
UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace::__anon57f6d78a0302(const FGuid& Endpoint)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this, &Session]
92 Вызывает Session->SendCustomEvent(FConcertTrace_StopSyncTrace{}, { Endpoint } , EConcertMessageFlags::ReliableOrdered)
```

<a id="sym-141606"></a>

## UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 109 · function

```
void UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler(const TSharedRef<IConcertSession> & Session)
```

AST · строки 109–125

```
111 Если (!ensure(!RegisteredSessions.Contains(Session)))
113   Завершает вызов без значения
115 Вызывает RegisteredSessions.Add(Session)
117 Вызывает Session->RegisterCustomRequestHandler<FConcertTrace_StartSyncTrace_Request, FConcertTrace_StartSyncTrace_Response>( [this, WeakSession = TWeakPtr<IConcertSession>(Session)](const FConcertSessionContext& Context, const FConcertTrace_StartSyncTrace_Request& Request, FConcertTrace_StartSyncTrace_Response& Response) { const TSharedPtr<IConcertSession> SessionPin = WeakSession.Pin(); check(SessionPin); return HandleTraceStartRequest(Context, Request, Response, SessionPin.ToSharedRef()); })
124 Вызывает Session->RegisterCustomEventHandler<FConcertTrace_StopSyncTrace>(this, &FTraceControls::HandleTraceStopRequest)
```

<a id="sym-141607"></a>

## UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler::__anon57f6d78a0402

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 119 · function

```
UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler::__anon57f6d78a0402(const FConcertSessionContext& Context, const FConcertTrace_StartSyncTrace_Request& Request, FConcertTrace_StartSyncTrace_Response& Response)
```

Лямбда AST · строки 119–123

```
118 Захват лямбды — [this, WeakSession = TWeakPtr<IConcertSession>(Session)]
120 Объявляет — const TSharedPtr<IConcertSession> SessionPin = WeakSession.Pin();
121 Вызывает check(SessionPin)
122 Возвращает HandleTraceStartRequest(Context, Request, Response, SessionPin.ToSharedRef())
```

<a id="sym-141608"></a>

## UE::ConcertInsightsCore::FTraceControls::OnLeaveSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 127 · function

```
void UE::ConcertInsightsCore::FTraceControls::OnLeaveSession(IConcertSession & Session)
```

AST · строки 127–133

```
129 Если (IsInSynchronizedTrace())
131   Вызывает StopLocalConcertTrace()
```

<a id="sym-141609"></a>

## UE::ConcertInsightsCore::FTraceControls::HandleTraceStartRequest

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 135 · function

```
EConcertSessionResponseCode UE::ConcertInsightsCore::FTraceControls::HandleTraceStartRequest(const FConcertSessionContext & Context,const FConcertTrace_StartSyncTrace_Request & Request,FConcertTrace_StartSyncTrace_Response & Response,const TSharedRef<IConcertSession> & Session)
```

AST · строки 135–155

```
142 Если (!FTraceAuxiliary::IsConnected())
144   Записывает в Response.ErrorCode значение EConcertTraceErrorCode::Joined
146   Вызывает LocallyStartSynchronizedTrace({ Session }, FStartTraceArgs{{ Request.TraceArgs }})
147   Вызывает OnSynchronizedTraceAccepted(Context, Request, Session)
149 Иначе
151   Записывает в Response.ErrorCode значение EConcertTraceErrorCode::Rejected
154 Возвращает EConcertSessionResponseCode::Success
```

<a id="sym-141610"></a>

## UE::ConcertInsightsCore::FTraceControls::OnTraceStopped

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 157 · function

```
void UE::ConcertInsightsCore::FTraceControls::OnTraceStopped(FTraceAuxiliary::EConnectionType,const FString &)
```

AST · строки 157–163

```
159 Если (InProgressSynchronizedTrace.IsSet())
161   Вызывает StopSynchronizedTrace()
```

<a id="sym-141611"></a>

## UE::ConcertInsightsCore::FTraceControls::StartLocalConcertTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 165 · function

```
bool UE::ConcertInsightsCore::FTraceControls::StartLocalConcertTrace(const FStartTraceArgs & Args)
```

AST · строки 165–183

```
167 Вызывает Trace::ToggleChannel(TEXT("ConcertChannel"), true)
169 Если (!FTraceAuxiliary::IsConnected())
171   Возвращает FTraceAuxiliary::Start( ConcertInsightsSync::ConvertTraceTargetType(Args.ConnectionType), *Args.Target, *Args.Channels, Args.Options, Args.LogCategory )
181 Вызывает SendInitEventIfNeeded()
182 Возвращает true
```

<a id="sym-141612"></a>

## UE::ConcertInsightsCore::FTraceControls::StopLocalConcertTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 185 · function

```
void UE::ConcertInsightsCore::FTraceControls::StopLocalConcertTrace()
```

Передаёт управление FTraceAuxiliary::Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает FTraceAuxiliary::Stop()
```

<a id="sym-141613"></a>

## UE::ConcertInsightsCore::FTraceControls::SendInitEventIfNeeded

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 190 · function

```
void UE::ConcertInsightsCore::FTraceControls::SendInitEventIfNeeded()
```

AST · строки 190–204

```
192 Если (!FTraceAuxiliary::IsConnected())
194   Завершает вызов без значения
197 Объявляет — const TOptional<FInitArgs> InitArgs = GetInitEventArgs();
198 Если (!InitArgs)
200   Завершает вызов без значения
203 Вызывает CONCERT_TRACE_INIT(InitArgs->EndpointId, InitArgs->DisplayString, InitArgs->bIsServer)
```

<a id="sym-141614"></a>

## UE::ConcertInsightsCore::FTraceControls::LocallyStartSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Private/TraceControls.cpp, строка 206 · function

```
bool UE::ConcertInsightsCore::FTraceControls::LocallyStartSynchronizedTrace(FSynchronizedSessionData Data,const FStartTraceArgs & Args)
```

AST · строки 206–219

```
208 Вызывает UE_LOGF(LogConcert, Log, "Starting synchronized trace.")
210 Вызывает check(!InProgressSynchronizedTrace.IsSet())
211 Записывает в InProgressSynchronizedTrace значение MoveTemp(Data)
213 Если (StartLocalConcertTrace(Args))
215   Вызывает OnSynchronizedTraceStartedDelegate.Broadcast()
216   Возвращает true
218 Возвращает false
```

<a id="sym-141615"></a>

## UE::ConcertInsightsSyncTrace::IConcertInsightsSyncTraceModule::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/IConcertInsightsSyncTraceModule.h, строка 29 · function

```
IConcertInsightsSyncTraceModule & UE::ConcertInsightsSyncTrace::IConcertInsightsSyncTraceModule::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static const FName ModuleName = "ConcertInsightsCore";
32 Возвращает FModuleManager::LoadModuleChecked<IConcertInsightsSyncTraceModule>(ModuleName)
```

<a id="sym-141616"></a>

## UE::ConcertInsightsSyncTrace::IConcertInsightsSyncTraceModule::IsAvailable

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/IConcertInsightsSyncTraceModule.h, строка 40 · function

```
bool UE::ConcertInsightsSyncTrace::IConcertInsightsSyncTraceModule::IsAvailable()
```

AST · строки 40–44

```
42 Объявляет — static const FName ModuleName = "ConcertInsightsCore";
43 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-141617"></a>

## UE::ConcertInsightsCore::FTraceControls::Make

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 38 · function

```
TUniquePtr<TControls> UE::ConcertInsightsCore::FTraceControls::Make(TArgs &&...Arg)
```

AST · строки 38–47

```
40 Объявляет — TUniquePtr<TControls> Result(new TControls(Forward<TArgs>(Arg)...));
44 Вызывает Result->SendInitEventIfNeeded()
46 Возвращает Result
```

<a id="sym-141618"></a>

## UE::ConcertInsightsCore::FTraceControls::~FTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 49 · prototype

```
UE::ConcertInsightsCore::FTraceControls::~FTraceControls()
```

[Разбор связанной реализации](symbols-0142.md#sym-141599)

<a id="sym-141619"></a>

## UE::ConcertInsightsCore::FTraceControls::IsTracing

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 52 · prototype

```
bool UE::ConcertInsightsCore::FTraceControls::IsTracing() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141600)

Комментарий исходника

```
Whether a trace is currently occuring
```

<a id="sym-141620"></a>

## UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 55 · prototype

```
bool UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace(TSharedRef<IConcertSession> Session,const FStartTraceArgs & Args,FText * FailReason=nullptr)
```

[Разбор связанной реализации](symbols-0142.md#sym-141601)

Комментарий исходника

```
Starts a synchronized trace across multiple endpoints.
```

<a id="sym-141621"></a>

## UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 56 · function

```
bool UE::ConcertInsightsCore::FTraceControls::StartSynchronizedTrace(TSharedRef<IConcertSession> Session,FText * FailReason=nullptr)
```

AST · строки 56–56

```
56 Возвращает StartSynchronizedTrace(Session, GetDefaultSynchronizedTraceArgs(), FailReason)
```

<a id="sym-141622"></a>

## UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 59 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::StopSynchronizedTrace()
```

[Разбор связанной реализации](symbols-0142.md#sym-141604)

Комментарий исходника

```
Stops a synchronized trace if one is ongoing.
```

<a id="sym-141623"></a>

## UE::ConcertInsightsCore::FTraceControls::GetDefaultSynchronizedTraceArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 62 · function

```
FStartTraceArgs UE::ConcertInsightsCore::FTraceControls::GetDefaultSynchronizedTraceArgs() const
```

AST · строки 62–62

```
62 Возвращает {}
```

<a id="sym-141624"></a>

## UE::ConcertInsightsCore::FTraceControls::IsInSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 64 · function

```
bool UE::ConcertInsightsCore::FTraceControls::IsInSynchronizedTrace() const
```

Возвращает результат InProgressSynchronizedTrace.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает InProgressSynchronizedTrace.IsSet()
```

<a id="sym-141625"></a>

## UE::ConcertInsightsCore::FTraceControls::DECLARE_EVENT

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 66 · prototype

```
UE::ConcertInsightsCore::FTraceControls::DECLARE_EVENT(FTraceControls,FOnSynchronizedTraceStarted)
```

Явное объявление · строки 66–66

```
Объявляет событие. Аргументы объявления — (FTraceControls,FOnSynchronizedTraceStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-141626"></a>

## UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceStarted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 68 · function

```
FOnSynchronizedTraceStarted & UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceStarted()
```

Границы Ctags · строки 68–68

```
68 Возвращает OnSynchronizedTraceStartedDelegate
```

<a id="sym-141627"></a>

## UE::ConcertInsightsCore::FTraceControls::DECLARE_EVENT

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 70 · prototype

```
UE::ConcertInsightsCore::FTraceControls::DECLARE_EVENT(FTraceControls,FOnSynchronizedTraceStopped)
```

Явное объявление · строки 70–70

```
Объявляет событие. Аргументы объявления — (FTraceControls,FOnSynchronizedTraceStopped). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-141628"></a>

## UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceStopped

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 72 · function

```
FOnSynchronizedTraceStopped & UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceStopped()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnSynchronizedTraceStoppedDelegate
```

<a id="sym-141629"></a>

## UE::ConcertInsightsCore::FTraceControls::FTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 76 · prototype

```
UE::ConcertInsightsCore::FTraceControls::FTraceControls()
```

[Разбор связанной реализации](symbols-0142.md#sym-141598)

<a id="sym-141630"></a>

## UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 79 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::RegisterTraceRequestsHandler(const TSharedRef<IConcertSession> & Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141606)

Комментарий исходника

```
Registers handlers for trace requests.
```

<a id="sym-141631"></a>

## UE::ConcertInsightsCore::FTraceControls::OnLeaveSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 82 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::OnLeaveSession(IConcertSession & Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141608)

Комментарий исходника

```
Called by subclasses to notify that the local application has left the session.
```

<a id="sym-141632"></a>

## UE::ConcertInsightsCore::FTraceControls::CanSendRequestsToEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 85 · function

```
bool UE::ConcertInsightsCore::FTraceControls::CanSendRequestsToEndpoint(const FGuid & EndpointId,const IConcertSession & Session) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-141633"></a>

## UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceAccepted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 87 · function

```
void UE::ConcertInsightsCore::FTraceControls::OnSynchronizedTraceAccepted(const FConcertSessionContext & Context,const FConcertTrace_StartSyncTrace_Request & Request,const TSharedRef<IConcertSession> & Session)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-141634"></a>

## UE::ConcertInsightsCore::FTraceControls::GetInitEventArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 90 · prototype

```
FInitArgs UE::ConcertInsightsCore::FTraceControls::GetInitEventArgs() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141635"></a>

## UE::ConcertInsightsCore::FTraceControls::HandleTraceStartRequest

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 110 · prototype

```
EConcertSessionResponseCode UE::ConcertInsightsCore::FTraceControls::HandleTraceStartRequest(const FConcertSessionContext & Context,const FConcertTrace_StartSyncTrace_Request & Request,FConcertTrace_StartSyncTrace_Response & Response,const TSharedRef<IConcertSession> & Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141609)

Комментарий исходника

```
Handles networked requests from other endpoints to start tracing.
```

<a id="sym-141636"></a>

## UE::ConcertInsightsCore::FTraceControls::HandleTraceStopRequest

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 112 · function

```
void UE::ConcertInsightsCore::FTraceControls::HandleTraceStopRequest(const FConcertSessionContext &,const FConcertTrace_StopSyncTrace &)
```

Передаёт управление StopLocalConcertTrace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает StopLocalConcertTrace()
```

<a id="sym-141637"></a>

## UE::ConcertInsightsCore::FTraceControls::OnTraceStarted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 115 · function

```
void UE::ConcertInsightsCore::FTraceControls::OnTraceStarted(FTraceAuxiliary::EConnectionType,const FString &)
```

Передаёт управление SendInitEventIfNeeded без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает SendInitEventIfNeeded()
```

<a id="sym-141638"></a>

## UE::ConcertInsightsCore::FTraceControls::OnTraceStopped

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 116 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::OnTraceStopped(FTraceAuxiliary::EConnectionType,const FString &)
```

[Разбор связанной реализации](symbols-0142.md#sym-141610)

<a id="sym-141639"></a>

## UE::ConcertInsightsCore::FTraceControls::StartLocalConcertTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 119 · prototype

```
bool UE::ConcertInsightsCore::FTraceControls::StartLocalConcertTrace(const FStartTraceArgs & Args)
```

[Разбор связанной реализации](symbols-0142.md#sym-141611)

Комментарий исходника

```
Starts tracing (if not already), enables the Concert trace channel, and ensures everything for ConcertInsights is set up (init event is sent).
```

<a id="sym-141640"></a>

## UE::ConcertInsightsCore::FTraceControls::StopLocalConcertTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 121 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::StopLocalConcertTrace()
```

[Разбор связанной реализации](symbols-0142.md#sym-141612)

Комментарий исходника

```
Stops tracing locally
```

<a id="sym-141641"></a>

## UE::ConcertInsightsCore::FTraceControls::SendInitEventIfNeeded

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 124 · prototype

```
void UE::ConcertInsightsCore::FTraceControls::SendInitEventIfNeeded()
```

[Разбор связанной реализации](symbols-0142.md#sym-141613)

Комментарий исходника

```
Sends the init event if we're tracing, the Concert channel is enabled, and the init event has not yet been sent during this session.
```

<a id="sym-141642"></a>

## UE::ConcertInsightsCore::FTraceControls::LocallyStartSynchronizedTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceControls.h, строка 126 · prototype

```
bool UE::ConcertInsightsCore::FTraceControls::LocallyStartSynchronizedTrace(FSynchronizedSessionData Data,const FStartTraceArgs & Args)
```

[Разбор связанной реализации](symbols-0142.md#sym-141614)

<a id="sym-141643"></a>

## UE::ConcertInsightsSync::ConvertTraceTargetType

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsCore/Source/ConcertInsightsCore/Public/TraceMessages.h, строка 23 · function

```
FTraceAuxiliary::EConnectionType UE::ConcertInsightsSync::ConvertTraceTargetType(EConcertTraceTargetType ConnectionType)
```

Границы Ctags · строки 23–26

```
25 Возвращает static_cast<FTraceAuxiliary::EConnectionType>(ConnectionType)
```

<a id="sym-141644"></a>

## UE::ConcertInsightsServer::FConcertInsightsServerModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ConcertInsightsServer.cpp, строка 9 · function

```
void UE::ConcertInsightsServer::FConcertInsightsServerModule::StartupModule()
```

AST · строки 9–12

```
11 Записывает в TraceControls значение ConcertInsightsCore::FTraceControls::Make<FServerTraceControls>()
```

<a id="sym-141645"></a>

## UE::ConcertInsightsServer::FConcertInsightsServerModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ConcertInsightsServer.cpp, строка 14 · function

```
void UE::ConcertInsightsServer::FConcertInsightsServerModule::ShutdownModule()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-141646"></a>

## UE::ConcertInsightsServer::FConcertInsightsServerModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ConcertInsightsServer.h, строка 16 · prototype

```
void UE::ConcertInsightsServer::FConcertInsightsServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141644)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-141647"></a>

## UE::ConcertInsightsServer::FConcertInsightsServerModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ConcertInsightsServer.h, строка 17 · prototype

```
void UE::ConcertInsightsServer::FConcertInsightsServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141645)

<a id="sym-141648"></a>

## UE::ConcertInsightsServer::FConcertInsightsServerModule::GetTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ConcertInsightsServer.h, строка 20 · function

```
FServerTraceControls & UE::ConcertInsightsServer::FConcertInsightsServerModule::GetTraceControls()
```

Границы Ctags · строки 20–20

```
20 Возвращает *TraceControls
```

<a id="sym-141649"></a>

## UE::ConcertInsightsServer::FServerTraceControls::FServerTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 11 · function

```
UE::ConcertInsightsServer::FServerTraceControls::FServerTraceControls()
```

AST · строки 11–14

```
13 Вызывает IConcertSyncServerModule::Get().OnServerCreated().AddRaw(this, &FServerTraceControls::OnServerCreated)
```

<a id="sym-141650"></a>

## UE::ConcertInsightsServer::FServerTraceControls::~FServerTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 16 · function

```
UE::ConcertInsightsServer::FServerTraceControls::~FServerTraceControls()
```

AST · строки 16–30

```
18 Если (IConcertSyncServerModule::IsAvailable())
20   Вызывает IConcertSyncServerModule::Get().OnServerCreated().RemoveAll(this)
23 Объявляет — const TSharedPtr<IConcertServerSession> ServerSession = InProgressSynchronizedServerTrace ? InProgressSynchronizedServerTrace->InitiatingSession.Pin() : nullptr;
24 Если (ServerSession)
26   Вызывает ServerSession->OnSessionClientChanged().RemoveAll(this)
```

<a id="sym-141651"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceAccepted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 32 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceAccepted(const FConcertSessionContext & Context,const FConcertTrace_StartSyncTrace_Request & Request,const TSharedRef<IConcertSession> & Session)
```

AST · строки 32–42

```
35 Объявляет — TSharedRef<IConcertServerSession> ServerSession = StaticCastSharedRef<IConcertServerSession>(Session);
37 Вызывает check(!InProgressSynchronizedServerTrace.IsSet())
38 Вызывает InProgressSynchronizedServerTrace.Emplace(Context.SourceEndpointId, ServerSession)
40 Вызывает ServerSession->OnSessionClientChanged().AddRaw(this, &FServerTraceControls::OnSynchronizedTraceClientChanged)
41 Вызывает OnSynchronizedTraceStopped().AddRaw(this, &FServerTraceControls::CleanUpClientsChangedDelegate)
```

<a id="sym-141652"></a>

## UE::ConcertInsightsServer::FServerTraceControls::CanSendRequestsToEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 44 · function

```
bool UE::ConcertInsightsServer::FServerTraceControls::CanSendRequestsToEndpoint(const FGuid & EndpointId,const IConcertSession & Session) const
```

AST · строки 44–47

```
46 Возвращает Session.GetSessionInfo().ServerEndpointId != EndpointId
```

<a id="sym-141653"></a>

## UE::ConcertInsightsServer::FServerTraceControls::GetInitEventArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 49 · function

```
ConcertInsightsCore::FInitArgs UE::ConcertInsightsServer::FServerTraceControls::GetInitEventArgs() const
```

AST · строки 49–52

```
51 Возвращает { {}, TEXT("Server"), true }
```

<a id="sym-141654"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnServerCreated

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 54 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::OnServerCreated(TWeakPtr<IConcertSyncServer> Server)
```

AST · строки 54–66

```
56 Если (!ensureMsgf(!ServerInstance.IsValid(), TEXT("We assume there is only one server instance per application.")))
58   Завершает вызов без значения
61 Если (const TSharedPtr<IConcertSyncServer> ServerPin = Server.Pin())
63   Записывает в ServerInstance значение Server
64   Вызывает RegisterHandlersForSessions(*ServerPin->GetConcertServer())
```

<a id="sym-141655"></a>

## UE::ConcertInsightsServer::FServerTraceControls::RegisterHandlersForSessions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 68 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::RegisterHandlersForSessions(IConcertServer & Server)
```

AST · строки 68–75

```
70 Вызывает Server.OnConcertServerSessionStartup().AddRaw(this, &FServerTraceControls::OnSessionStartup)
71 Перебор — for (const TSharedPtr<IConcertServerSession>& Session : Server.GetLiveSessions())
73   Вызывает RegisterTraceRequestsHandler(Session.ToSharedRef())
```

<a id="sym-141656"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSessionStartup

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 77 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSessionStartup(TWeakPtr<IConcertServerSession> Session)
```

AST · строки 77–83

```
79 Если (const TSharedPtr<IConcertServerSession> SessionPin = Session.Pin())
81   Вызывает RegisterTraceRequestsHandler(SessionPin.ToSharedRef())
```

<a id="sym-141657"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceClientChanged

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 85 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceClientChanged(IConcertServerSession & Session,EConcertClientStatus Status,const FConcertSessionClientInfo & ClientInfo)
```

AST · строки 85–93

```
87 Если (Status == EConcertClientStatus::Disconnected && InProgressSynchronizedServerTrace->SynchronizedTraceInstigator == ClientInfo.ClientEndpointId)
90   Вызывает StopSynchronizedTrace()
91   Вызывает CleanUpClientsChangedDelegate()
```

<a id="sym-141658"></a>

## UE::ConcertInsightsServer::FServerTraceControls::CleanUpClientsChangedDelegate

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.cpp, строка 95 · function

```
void UE::ConcertInsightsServer::FServerTraceControls::CleanUpClientsChangedDelegate()
```

AST · строки 95–103

```
97 Если (const TSharedPtr<IConcertServerSession> ServerSession = InProgressSynchronizedServerTrace ? InProgressSynchronizedServerTrace->InitiatingSession.Pin() : nullptr)
99   Вызывает ServerSession->OnSessionClientChanged().RemoveAll(this)
102 Вызывает InProgressSynchronizedServerTrace.Reset()
```

<a id="sym-141659"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceAccepted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 32 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceAccepted(const FConcertSessionContext & Context,const FConcertTrace_StartSyncTrace_Request & Request,const TSharedRef<IConcertSession> & Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141651)

Комментарий исходника

```
~ Begin FTraceControls Interface
```

<a id="sym-141660"></a>

## UE::ConcertInsightsServer::FServerTraceControls::CanSendRequestsToEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 33 · prototype

```
bool UE::ConcertInsightsServer::FServerTraceControls::CanSendRequestsToEndpoint(const FGuid & EndpointId,const IConcertSession & Session) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141652)

<a id="sym-141661"></a>

## UE::ConcertInsightsServer::FServerTraceControls::GetInitEventArgs

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 34 · prototype

```
ConcertInsightsCore::FInitArgs UE::ConcertInsightsServer::FServerTraceControls::GetInitEventArgs() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141653)

<a id="sym-141662"></a>

## UE::ConcertInsightsServer::FServerTraceControls::FServerTraceControls

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 57 · prototype

```
UE::ConcertInsightsServer::FServerTraceControls::FServerTraceControls()
```

[Разбор связанной реализации](symbols-0142.md#sym-141649)

<a id="sym-141663"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnServerCreated

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 59 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::OnServerCreated(TWeakPtr<IConcertSyncServer> Server)
```

[Разбор связанной реализации](symbols-0142.md#sym-141654)

<a id="sym-141664"></a>

## UE::ConcertInsightsServer::FServerTraceControls::RegisterHandlersForSessions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 60 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::RegisterHandlersForSessions(IConcertServer & Server)
```

[Разбор связанной реализации](symbols-0142.md#sym-141655)

<a id="sym-141665"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSessionStartup

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 62 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSessionStartup(TWeakPtr<IConcertServerSession> Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141656)

<a id="sym-141666"></a>

## UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceClientChanged

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 63 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::OnSynchronizedTraceClientChanged(IConcertServerSession & ConcertServerSession,EConcertClientStatus ConcertClientStatus,const FConcertSessionClientInfo & ConcertSessionClientInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141657)

<a id="sym-141667"></a>

## UE::ConcertInsightsServer::FServerTraceControls::CleanUpClientsChangedDelegate

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Private/ServerTraceControls.h, строка 65 · prototype

```
void UE::ConcertInsightsServer::FServerTraceControls::CleanUpClientsChangedDelegate()
```

[Разбор связанной реализации](symbols-0142.md#sym-141658)

<a id="sym-141668"></a>

## UE::ConcertInsightsServer::IConcertInsightsServerModule::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Public/IConcertInsightsServerModule.h, строка 22 · function

```
IConcertInsightsServerModule & UE::ConcertInsightsServer::IConcertInsightsServerModule::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FName ModuleName = "ConcertInsightsServer";
25 Возвращает FModuleManager::LoadModuleChecked<IConcertInsightsServerModule>(ModuleName)
```

<a id="sym-141669"></a>

## UE::ConcertInsightsServer::IConcertInsightsServerModule::IsAvailable

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsServer/Source/ConcertInsightsServer/Public/IConcertInsightsServerModule.h, строка 33 · function

```
bool UE::ConcertInsightsServer::IConcertInsightsServerModule::IsAvailable()
```

AST · строки 33–37

```
35 Объявляет — static const FName ModuleName = "ConcertInsightsEditor";
36 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-141670"></a>

## LLM_DEFINE_TAG

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 14 · prototype

```
LLM_DEFINE_TAG(ProtocolFrontendStyle)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-141671"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::InContent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 23 · function

```
FString UE::ConcertInsightsVisualizer::FConcertInsightsStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 23–27

```
25 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ConcertInsights"))->GetContentDir();
26 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-141672"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 31 · function

```
FName UE::ConcertInsightsVisualizer::FConcertInsightsStyle::GetStyleSetName()
```

AST · строки 31–34

```
33 Возвращает FName(TEXT("FConcertInsightsStyle"))
```

<a id="sym-141673"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Initialize

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 36 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Initialize()
```

AST · строки 36–51

```
38 Вызывает LLM_SCOPE_BYTAG(ProtocolFrontendStyle)
40 Если (StyleSet.IsValid())
42   Завершает вызов без значения
45 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
46 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
47 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
50 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-141674"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Shutdown

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 53 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Shutdown()
```

AST · строки 53–61

```
55 Если (StyleSet.IsValid())
57   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
58   Вызывает ensure(StyleSet.IsUnique())
59   Вызывает StyleSet.Reset()
```

<a id="sym-141675"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.cpp, строка 63 · function

```
TSharedPtr<class ISlateStyle> UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Get()
```

AST · строки 63–66

```
65 Возвращает StyleSet
```

<a id="sym-141676"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Initialize

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.h, строка 14 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0142.md#sym-141673)

<a id="sym-141677"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Shutdown

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.h, строка 15 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0142.md#sym-141674)

<a id="sym-141678"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.h, строка 17 · prototype

```
TSharedPtr<class ISlateStyle> UE::ConcertInsightsVisualizer::FConcertInsightsStyle::Get()
```

[Разбор связанной реализации](symbols-0142.md#sym-141675)

<a id="sym-141679"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::GetStyleSetName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.h, строка 18 · prototype

```
FName UE::ConcertInsightsVisualizer::FConcertInsightsStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0142.md#sym-141672)

<a id="sym-141680"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsStyle::InContent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsStyle.h, строка 22 · prototype

```
FString UE::ConcertInsightsVisualizer::FConcertInsightsStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0142.md#sym-141671)

<a id="sym-141681"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.cpp, строка 14 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::StartupModule()
```

AST · строки 14–20

```
16 Вызывает UE_LOGF(LogTemp, Log, "Initing FConcertInsightsVisualizerModule...")
18 Вызывает FConcertInsightsStyle::Initialize()
19 Вызывает RegisterInsightsExtensions()
```

<a id="sym-141682"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.cpp, строка 22 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::ShutdownModule()
```

AST · строки 22–26

```
24 Вызывает UnregisterInsightsExtensions()
25 Вызывает FConcertInsightsStyle::Shutdown()
```

<a id="sym-141683"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::RegisterInsightsExtensions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.cpp, строка 28 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::RegisterInsightsExtensions()
```

AST · строки 28–32

```
30 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &ConcertInsightsModule)
31 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-141684"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::UnregisterInsightsExtensions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.cpp, строка 34 · function

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::UnregisterInsightsExtensions()
```

AST · строки 34–38

```
36 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &ConcertInsightsModule)
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-141685"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::StartupModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.h, строка 18 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141681)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-141686"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::ShutdownModule

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.h, строка 19 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0142.md#sym-141682)

<a id="sym-141687"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::RegisterInsightsExtensions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.h, строка 30 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::RegisterInsightsExtensions()
```

[Разбор связанной реализации](symbols-0142.md#sym-141683)

Комментарий исходника

```
Registers all Concert specific modular features with Insights.
```

<a id="sym-141688"></a>

## UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::UnregisterInsightsExtensions

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/ConcertInsightsVisualizer.h, строка 31 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertInsightsVisualizerModule::UnregisterInsightsExtensions()
```

[Разбор связанной реализации](symbols-0142.md#sym-141684)

<a id="sym-141689"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnBeginSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.cpp, строка 10 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 10–29

```
12 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
14   Завершает вызов без значения
17 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
18 Если (!PerSessionData)
20   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
21   Записывает в PerSessionData->SharedData значение MakeUnique<FConcertTimingViewSession>()
22   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
24 Иначе
27   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
```

<a id="sym-141690"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnEndSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.cpp, строка 31 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 31–45

```
33 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
35   Завершает вызов без значения
38 Объявляет — const FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
39 Если (PerSessionData)
41   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
44 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-141691"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::Tick

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.cpp, строка 47 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InTimingSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 47–53

```
49 Если (const FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InTimingSession))
51   Вызывает PerSessionData->SharedData->Tick(InTimingSession, InAnalysisSession)
```

<a id="sym-141692"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::ExtendFilterMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.cpp, строка 55 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 55–61

```
57 Если (const FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession))
59   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InSession, InMenuBuilder)
```

<a id="sym-141693"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnBeginSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.h, строка 18 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141689)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender Interface
```

<a id="sym-141694"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnEndSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.h, строка 19 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141690)

<a id="sym-141695"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::Tick

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.h, строка 20 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InTimingSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141691)

<a id="sym-141696"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::ExtendFilterMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewExtender.h, строка 21 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0142.md#sym-141692)

<a id="sym-141697"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnBeginSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 18 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-141698"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnEndSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 21 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-141699"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::Tick

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 24 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 24–40

```
26 Объявляет — const FProtocolMultiEndpointProvider* ProtocolProvider = InAnalysisSession.ReadProvider<FProtocolMultiEndpointProvider>(FProtocolMultiEndpointProvider::ProviderName);
27 Если (!ensure(ProtocolProvider))
29   Завершает вызов без значения
32 Если (!ObjectTrack)
34   Записывает в ObjectTrack значение MakeShared<FProtocolTrack>(InAnalysisSession, *ProtocolProvider)
35   Вызывает ObjectTrack->SetVisibilityFlag(true)
36   Вызывает ObjectTrack->SetOrder(FTimingTrackOrder::First)
37   Вызывает InTimingSession.AddScrollableTrack(ObjectTrack)
38   Вызывает InTimingSession.InvalidateScrollableTracksOrder()
```

<a id="sym-141700"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 42 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 42–65

```
44 Если (!ObjectTrack)
46   Завершает вызов без значения
49 Вызывает InMenuBuilder.BeginSection("ConcertTracks", LOCTEXT("ConcertTracksSection", "Concert"))
51 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("TrimPackagePaths.Label", "Show full package paths"), LOCTEXT("TrimPackagePaths.Tooltip", "Whether the 1st line in every sequence should show the full path to the object."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this](){ ObjectTrack->ToggleShowObjectFullPaths(); }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this](){ return ObjectTrack->ShouldShowFullObjectPaths(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
64 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-141701"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 56 · function

```
UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120102()
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Вызывает ObjectTrack->ToggleShowObjectFullPaths()
```

<a id="sym-141702"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 57 · function

```
UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120202()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает true
```

<a id="sym-141703"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 58 · function

```
UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu::__anonab9f38120302()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [this]
58 Возвращает ObjectTrack->ShouldShowFullObjectPaths()
```

<a id="sym-141704"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ConditionalInitTraceAggregator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.cpp, строка 67 · function

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ConditionalInitTraceAggregator(const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 67–77

```
69 Если (!TraceAggregator)
71   Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
72   Объявляет — Trace::FStoreClient* StoreClient = InsightsModule.GetStoreClient();
74   Записывает в TraceAggregator значение MakeShared<FTraceAggregator>(*StoreClient, InAnalysisSession.GetTraceId())
75   Вызывает TraceAggregator->StartAggregatedAnalysis()
```

<a id="sym-141705"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnBeginSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.h, строка 24 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141697)

Комментарий исходника

```
Mirrors the ITimingViewExtender interface - called by FConcertTimingViewExtender
```

<a id="sym-141706"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnEndSession

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.h, строка 25 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141698)

<a id="sym-141707"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::Tick

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.h, строка 26 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141699)

<a id="sym-141708"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.h, строка 27 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0142.md#sym-141700)

<a id="sym-141709"></a>

## UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ConditionalInitTraceAggregator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTimingViewSession.h, строка 37 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTimingViewSession::ConditionalInitTraceAggregator(const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141704)

<a id="sym-141710"></a>

## UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::GetModuleInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTraceInsightsModule.cpp, строка 11 · function

```
void UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 11–15

```
13 Записывает в OutModuleInfo.Name значение TEXT("ConcertTrace")
14 Записывает в OutModuleInfo.DisplayName значение TEXT("Concert")
```

<a id="sym-141711"></a>

## UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::OnAnalysisBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTraceInsightsModule.cpp, строка 17 · function

```
void UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

AST · строки 17–26

```
19 Вызывает UE_LOGF(LogConcertInsights, Log, "FConcertTraceInsightsModule::OnAnalysisBegin")
21 Объявляет — const TSharedRef<FProtocolMultiEndpointProvider> Provider = MakeShared<FProtocolMultiEndpointProvider>(Session);
22 Вызывает Session.AddProvider(FProtocolMultiEndpointProvider::ProviderName, Provider)
25 Вызывает Session.AddAnalyzer(new FProtocolEndpointAnalyzer(Session, *Provider))
```

<a id="sym-141712"></a>

## UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::GetModuleInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTraceInsightsModule.h, строка 15 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141710)

Комментарий исходника

```
~ Begin TraceServices::IModule Interface
```

<a id="sym-141713"></a>

## UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::OnAnalysisBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/ConcertTraceInsightsModule.h, строка 16 · prototype

```
void UE::ConcertInsightsVisualizer::FConcertTraceInsightsModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0142.md#sym-141711)

<a id="sym-141714"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::FProtocolTrack

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 10 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::FProtocolTrack(const TraceServices::IAnalysisSession & Session,const FProtocolMultiEndpointProvider & Provider)
```

AST · строки 10–14

```
11 Инициализирует — : FTimingEventsTrack(TEXT("Concert")) , Session(Session) , Provider(Provider)
14 Пустое тело функции.
```

<a id="sym-141715"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::ToggleShowObjectFullPaths

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 16 · function

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::ToggleShowObjectFullPaths()
```

AST · строки 16–20

```
18 Записывает в bShouldShowFullObjectPaths значение !bShouldShowFullObjectPaths
19 Вызывает SetDirtyFlag()
```

<a id="sym-141716"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildDrawState

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 22 · function

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 22–28

```
24 Объявляет — TraceServices::FAnalysisSessionReadScope ReadScope(Session);
26 Объявляет — FBuildContext ContextInternal(Builder, Context);
27 Вызывает BuildSequences(ContextInternal)
```

<a id="sym-141717"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::InitTooltip

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 30 · function

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

Передаёт управление FTimingEventsTrack::InitTooltip с аргументами InOutTooltip, InTooltipEvent. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FTimingEventsTrack::InitTooltip(InOutTooltip, InTooltipEvent)
```

<a id="sym-141718"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::SearchEvent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 35 · function

```
const TSharedPtr<const ITimingEvent> UE::ConcertInsightsVisualizer::FProtocolTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

Возвращает результат FTimingEventsTrack::SearchEvent с аргументами InSearchParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FTimingEventsTrack::SearchEvent(InSearchParameters)
```

<a id="sym-141719"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 40 · function

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences(FBuildContext & Context) const
```

AST · строки 40–57

```
43 Вызывает Provider.EnumerateProtocols([&](FProtocolId ProtocolId) { Provider.EnumerateObjects(ProtocolId, [&](FObjectPath ObjectPath) { const FObjectScopeInfo Object { ProtocolId, ObjectPath }; Provider.EnumerateSequences(Context.StartTime, Context.EndTime, Object, [&](FSequenceId SequenceId) { BuildSequence(Context, { ProtocolId, ObjectPath, SequenceId }); return TraceServices::EEventEnumerate::Continue; }); return TraceServices::EEventEnumerate::Continue; }); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-141720"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 44 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102(FProtocolId ProtocolId)
```

Лямбда AST · строки 44–56

```
43 Захват лямбды — [&]
45 Вызывает Provider.EnumerateObjects(ProtocolId, [&](FObjectPath ObjectPath) { const FObjectScopeInfo Object { ProtocolId, ObjectPath }; Provider.EnumerateSequences(Context.StartTime, Context.EndTime, Object, [&](FSequenceId SequenceId) { BuildSequence(Context, { ProtocolId, ObjectPath, SequenceId }); return TraceServices::EEventEnumerate::Continue; }); return TraceServices::EEventEnumerate::Continue; })
55 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141721"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102::__anon0e18dcc80202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 46 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102::__anon0e18dcc80202(FObjectPath ObjectPath)
```

Лямбда AST · строки 46–54

```
45 Захват лямбды — [&]
47 Объявляет — const FObjectScopeInfo Object { ProtocolId, ObjectPath };
48 Вызывает Provider.EnumerateSequences(Context.StartTime, Context.EndTime, Object, [&](FSequenceId SequenceId) { BuildSequence(Context, { ProtocolId, ObjectPath, SequenceId }); return TraceServices::EEventEnumerate::Continue; })
53 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141722"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102::__anon0e18dcc80202::__anon0e18dcc80302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 49 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences::__anon0e18dcc80102::__anon0e18dcc80202::__anon0e18dcc80302(FSequenceId SequenceId)
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [&]
50 Вызывает BuildSequence(Context, { ProtocolId, ObjectPath, SequenceId })
51 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141723"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 59 · function

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence(FBuildContext & Context,const FSequenceScopeInfo & Info) const
```

AST · строки 59–86

```
62 Объявляет — const TOptional<FVector2d> Bounds = Provider.GetSequenceBounds(Info);
63 Вызывает Context.Builder.AddEvent(Bounds->X, Bounds->Y, Context.CurrentDepthOffset, *FString::Printf(TEXT("%u - %s"), Info.SequenceId, *GetObjectDisplayString(Info.ObjectPath.GetData())))
64 Операция — ++Context.CurrentDepthOffset
67 Вызывает Provider.EnumerateNetworkScopes(Context.StartTime, Context.EndTime, Info, [&](double Start, double End, const FObjectNetworkScope& NetworkScope) { const FString EventName = NetworkScope.ProcessingEndpoint ? Provider.GetEndpointDisplayName(*NetworkScope.ProcessingEndpoint) : TEXT("Transmission"); Context.Builder.AddEvent(Start, End, Context.CurrentDepthOffset, *EventName); return TraceServices::EEventEnumerate::Continue; })
75 Операция — ++Context.CurrentDepthOffset
78 Объявляет — uint32 MaxNumRows = 0;
79 Вызывает Provider.EnumerateEndpointsInSequence(Info, [&](FEndpointId EndpointId) { const uint32 NumRows = BuildCpuTimeline(Context, Info.MakeEndpointInfo(EndpointId)); MaxNumRows = FMath::Max(MaxNumRows, NumRows); return TraceServices::EEventEnumerate::Continue; })
85 Обновляет Context.CurrentDepthOffset операцией += с MaxNumRows
```

<a id="sym-141724"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence::__anon0e18dcc80402

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 68 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence::__anon0e18dcc80402(double Start, double End, const FObjectNetworkScope& NetworkScope)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [&]
69 Объявляет — const FString EventName = NetworkScope.ProcessingEndpoint ? Provider.GetEndpointDisplayName(*NetworkScope.ProcessingEndpoint) : TEXT("Transmission");
72 Вызывает Context.Builder.AddEvent(Start, End, Context.CurrentDepthOffset, *EventName)
73 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141725"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence::__anon0e18dcc80502

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 80 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence::__anon0e18dcc80502(FEndpointId EndpointId)
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [&]
81 Объявляет — const uint32 NumRows = BuildCpuTimeline(Context, Info.MakeEndpointInfo(EndpointId));
82 Записывает в MaxNumRows значение FMath::Max(MaxNumRows, NumRows)
83 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141726"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 88 · function

```
uint32 UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline(FBuildContext & Context,const FEndpointScopeInfo & Info) const
```

AST · строки 88–106

```
90 Объявляет — uint32 CpuTimelineNumRows = 0;
91 Вызывает Provider.ReadProcessingStepTimeline(Info, [&](const TraceServices::ITimeline<FObjectProcessingStep>& Timeline) { Timeline.EnumerateEventsDownSampled(Context.StartTime, Context.EndTime, Context.SecondsPerPixel, [&](double StartTime, double EndTime, uint32 Depth, const FObjectProcessingStep& Event) { const uint32 FinalOffset = Context.CurrentDepthOffset + Depth; // The top-most row is at depth 0, so +1 since we're counting the number of rows CpuTimelineNumRows = FMath::Max(CpuTimelineNumRows, Depth + 1); Context.Builder.AddEvent(StartTime, EndTime, FinalOffset, Event.EventName); return TraceServices::EEventEnumerate::Continue; }); })
105 Возвращает CpuTimelineNumRows
```

<a id="sym-141727"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline::__anon0e18dcc80602

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 92 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline::__anon0e18dcc80602(const TraceServices::ITimeline<FObjectProcessingStep>& Timeline)
```

Лямбда AST · строки 92–103

```
91 Захват лямбды — [&]
93 Вызывает Timeline.EnumerateEventsDownSampled(Context.StartTime, Context.EndTime, Context.SecondsPerPixel, [&](double StartTime, double EndTime, uint32 Depth, const FObjectProcessingStep& Event) { const uint32 FinalOffset = Context.CurrentDepthOffset + Depth; // The top-most row is at depth 0, so +1 since we're counting the number of rows CpuTimelineNumRows = FMath::Max(CpuTimelineNumRows, Depth + 1); Context.Builder.AddEvent(StartTime, EndTime, FinalOffset, Event.EventName); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-141728"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline::__anon0e18dcc80602::__anon0e18dcc80702

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 95 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline::__anon0e18dcc80602::__anon0e18dcc80702(double StartTime, double EndTime, uint32 Depth, const FObjectProcessingStep& Event)
```

Лямбда AST · строки 95–102

```
94 Захват лямбды — [&]
96 Объявляет — const uint32 FinalOffset = Context.CurrentDepthOffset + Depth;
98 Записывает в CpuTimelineNumRows значение FMath::Max(CpuTimelineNumRows, Depth + 1)
100 Вызывает Context.Builder.AddEvent(StartTime, EndTime, FinalOffset, Event.EventName)
101 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141729"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::GetObjectDisplayString

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.cpp, строка 108 · function

```
FString UE::ConcertInsightsVisualizer::FProtocolTrack::GetObjectDisplayString(const TCHAR * ObjectPath) const
```

AST · строки 108–126

```
110 Объявляет — FString ObjectPathAsString = ObjectPath;
111 Если (bShouldShowFullObjectPaths)
113   Возвращает ObjectPathAsString
116 Объявляет — const int32 FoundPosition = ObjectPathAsString.Find(TEXT("PersistentLevel."));
117 Если (FoundPosition == INDEX_NONE)
119   Возвращает ObjectPathAsString
123 Объявляет — const int32 ChopPosition = FoundPosition + 16;
124 Вызывает ObjectPathAsString.RightChopInline(ChopPosition)
125 Возвращает ObjectPathAsString
```

<a id="sym-141730"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::FProtocolTrack

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 17 · prototype

```
UE::ConcertInsightsVisualizer::FProtocolTrack::FProtocolTrack(const TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND,const FProtocolMultiEndpointProvider & Provider UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-141731"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::ToggleShowObjectFullPaths

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 20 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::ToggleShowObjectFullPaths()
```

[Разбор связанной реализации](symbols-0142.md#sym-141715)

Комментарий исходника

```
Toggles whether objects are displayed with full object paths or just the bit after PersistentLevel.
```

<a id="sym-141732"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::ShouldShowFullObjectPaths

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 22 · function

```
bool UE::ConcertInsightsVisualizer::FProtocolTrack::ShouldShowFullObjectPaths() const
```

AST · строки 22–22

```
22 Возвращает bShouldShowFullObjectPaths
```

<a id="sym-141733"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildDrawState

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 25 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0142.md#sym-141716)

Комментарий исходника

```
~ Begin FTimingEventsTrack Interface
```

<a id="sym-141734"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::InitTooltip

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 26 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141717)

<a id="sym-141735"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::SearchEvent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 27 · prototype

```
const TSharedPtr<const ITimingEvent> UE::ConcertInsightsVisualizer::FProtocolTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141718)

<a id="sym-141736"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::FBuildContext::FBuildContext

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 43 · function

```
UE::ConcertInsightsVisualizer::FProtocolTrack::FBuildContext::FBuildContext(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 43–46

```
44 Инициализирует — : Builder(Builder) , TimingContext(Context)
46 Пустое тело функции.
```

<a id="sym-141737"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::FBuildContext::GetViewport

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 48 · function

```
const FTimingTrackViewport & UE::ConcertInsightsVisualizer::FProtocolTrack::FBuildContext::GetViewport() const
```

Возвращает результат TimingContext.GetViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает TimingContext.GetViewport()
```

<a id="sym-141738"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 57 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequences(FBuildContext & Context) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141719)

<a id="sym-141739"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 58 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolTrack::BuildSequence(FBuildContext & Context,const FSequenceScopeInfo & Info) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141723)

<a id="sym-141740"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 59 · prototype

```
uint32 UE::ConcertInsightsVisualizer::FProtocolTrack::BuildCpuTimeline(FBuildContext & Context,const FEndpointScopeInfo & Info) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141726)

<a id="sym-141741"></a>

## UE::ConcertInsightsVisualizer::FProtocolTrack::GetObjectDisplayString

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Extension/Track/ProtocolTrack.h, строка 65 · prototype

```
FString UE::ConcertInsightsVisualizer::FProtocolTrack::GetObjectDisplayString(const TCHAR * ObjectPath) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141729)

Комментарий исходника

```
Gets the final display string of ObjectPath (given the value of bShouldShowFullObjectPaths).
```

<a id="sym-141742"></a>

## DEFINE_LOG_CATEGORY

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/LogConcertInsights.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogConcertInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-141743"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/LogConcertInsights.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConcertInsights,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-141744"></a>

## UE::ConcertInsightsVisualizer::Tests::END_DEFINE_SPEC

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 16 · prototype

```
FTimeSyncUtilsSpec,"Editor.Concert.Insights",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter UE::ConcertInsightsVisualizer::Tests::END_DEFINE_SPEC(FTimeSyncUtilsSpec)
```

[Одноимённые определения макроса](macros.md#macro-503)

<a id="sym-141745"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 18 · function

```
void UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define()
```

AST · строки 18–63

```
20 Вызывает BeforeEach([this]() { })
25 Вызывает Describe("Convert time correctly", [this]() { /* See documentation of ConvertSourceToTargetTime * Global 0123456789_ * Target [Init567x9] * Source -[1Init6y8] */ It("For example documentation case", [this]() { const FDateTime TargetInitUtc(2024, 2, 22, 12, 0, 1); const FDateTime SourceInitUtc(2024, 2, 22, 12, 0, 3); constexpr double TargetInitTime = 1; constexpr double SourceInitTime = 2; constexpr double SourceTime = 7; // = y from above // Compute x from tomorrow const double ConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( TargetInitUtc, SourceInitUtc, TargetInitTime, SourceInitTime, SourceTime ); // Inverse: Compute y from x const double InverseConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( SourceInitUtc, TargetInitUtc, SourceInitTime, TargetInitTime, ConvertedTime ); TestEqual(TEXT("Docu use case time"), ConvertedTime, 8.0); TestEqual(TEXT("Inverse docu use case time"), InverseConvertedTime, SourceTime); }); It("When target 30 seconds later", [this]() { }); It("When target 30 seconds earlier", [this]() { }); })
```

<a id="sym-141746"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 21 · function

```
UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90102()
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [this]
21 Пустое тело функции.
```

<a id="sym-141747"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 26 · function

```
UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202()
```

Лямбда AST · строки 26–62

```
25 Захват лямбды — [this]
32 Вызывает It("For example documentation case", [this]() { const FDateTime TargetInitUtc(2024, 2, 22, 12, 0, 1); const FDateTime SourceInitUtc(2024, 2, 22, 12, 0, 3); constexpr double TargetInitTime = 1; constexpr double SourceInitTime = 2; constexpr double SourceTime = 7; // = y from above // Compute x from tomorrow const double ConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( TargetInitUtc, SourceInitUtc, TargetInitTime, SourceInitTime, SourceTime ); // Inverse: Compute y from x const double InverseConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( SourceInitUtc, TargetInitUtc, SourceInitTime, TargetInitTime, ConvertedTime ); TestEqual(TEXT("Docu use case time"), ConvertedTime, 8.0); TestEqual(TEXT("Inverse docu use case time"), InverseConvertedTime, SourceTime); })
53 Вызывает It("When target 30 seconds later", [this]() { })
58 Вызывает It("When target 30 seconds earlier", [this]() { })
```

<a id="sym-141748"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 33 · function

```
UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90302()
```

Лямбда AST · строки 33–51

```
32 Захват лямбды — [this]
34 Объявляет — const FDateTime TargetInitUtc(2024, 2, 22, 12, 0, 1);
35 Объявляет — const FDateTime SourceInitUtc(2024, 2, 22, 12, 0, 3);
36 Объявляет — constexpr double TargetInitTime = 1;
37 Объявляет — constexpr double SourceInitTime = 2;
38 Объявляет — constexpr double SourceTime = 7;
41 Объявляет — const double ConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( TargetInitUtc, SourceInitUtc, TargetInitTime, SourceInitTime, SourceTime );
45 Объявляет — const double InverseConvertedTime = TimeSyncUtils::ConvertSourceToTargetTime( SourceInitUtc, TargetInitUtc, SourceInitTime, TargetInitTime, ConvertedTime );
49 Вызывает TestEqual(TEXT("Docu use case time"), ConvertedTime, 8.0)
50 Вызывает TestEqual(TEXT("Inverse docu use case time"), InverseConvertedTime, SourceTime)
```

<a id="sym-141749"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90402

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 54 · function

```
UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90402()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [this]
54 Пустое тело функции.
```

<a id="sym-141750"></a>

## UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90502

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Tests/TimeSyncUtils.spec.cpp, строка 59 · function

```
UE::ConcertInsightsVisualizer::Tests::FTimeSyncUtilsSpec::Define::__anon8b65c4a90202::__anon8b65c4a90502()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [this]
59 Пустое тело функции.
```

<a id="sym-141751"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 27 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendInit(FInitMessage Message)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141752"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTraceBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 28 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTraceBegin(FObjectTraceBeginMessage Message)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141753"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTraceEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 29 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTraceEnd(FObjectTraceEndMessage Message)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141754"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTransmissionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 30 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTransmissionStart(FObjectTransmissionStartMessage Message)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141755"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTransmissionReceive

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 31 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectTransmissionReceive(FObjectTransmissionReceiveMessage Message)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141756"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectSink

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 32 · prototype

```
void UE::ConcertInsightsVisualizer::IProtocolDataTarget::AppendObjectSink(FObjectSinkMessage Message)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-141757"></a>

## UE::ConcertInsightsVisualizer::IProtocolDataTarget::~IProtocolDataTarget

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/IProtocolDataTarget.h, строка 34 · prototype

```
UE::ConcertInsightsVisualizer::IProtocolDataTarget::~IProtocolDataTarget()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141758"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 37 · prototype

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141759"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 38 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FInitMessage & InitMessage)
```

AST · строки 38–38

```
38 Инициализирует — : Init(InitMessage)
38 Пустое тело функции.
```

<a id="sym-141760"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 39 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FObjectTraceBeginMessage & ObjectTraceBegin)
```

AST · строки 39–39

```
39 Инициализирует — : ObjectTraceBegin(ObjectTraceBegin)
39 Пустое тело функции.
```

<a id="sym-141761"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 40 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FObjectTraceEndMessage & ObjectTraceEnd)
```

AST · строки 40–40

```
40 Инициализирует — : ObjectTraceEnd(ObjectTraceEnd)
40 Пустое тело функции.
```

<a id="sym-141762"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 41 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FObjectTransmissionStartMessage & TransmissionStart)
```

AST · строки 41–41

```
41 Инициализирует — : TransmissionStart(TransmissionStart)
41 Пустое тело функции.
```

<a id="sym-141763"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 42 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FObjectTransmissionReceiveMessage & TransmissionEnd)
```

AST · строки 42–42

```
42 Инициализирует — : TransmissionReceive(TransmissionEnd)
42 Пустое тело функции.
```

<a id="sym-141764"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 43 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FMessage::FMessage(const FObjectSinkMessage & Sink)
```

AST · строки 43–43

```
43 Инициализирует — : Sink(Sink)
43 Пустое тело функции.
```

<a id="sym-141765"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FProtocolQueuedItem

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 50 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FProtocolQueuedItem()
```

AST · строки 50–50

```
50 Инициализирует — : Message(), Type(EMessageType::None)
50 Пустое тело функции.
```

<a id="sym-141766"></a>

## UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FProtocolQueuedItem

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 52 · function

```
UE::ConcertInsightsVisualizer::FProtocolQueuedItem::FProtocolQueuedItem(const TMessage & Message)
```

AST · строки 52–52

```
52 Инициализирует — : Message(Message), Type(TMessage::Type())
52 Пустое тело функции.
```

<a id="sym-141767"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 69 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendInit(FInitMessage Message)
```

AST · строки 69–69

```
69 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141768"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTraceBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 70 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTraceBegin(FObjectTraceBeginMessage Message)
```

AST · строки 70–70

```
70 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141769"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTraceEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 71 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTraceEnd(FObjectTraceEndMessage Message)
```

AST · строки 71–71

```
71 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141770"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTransmissionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 72 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTransmissionStart(FObjectTransmissionStartMessage Message)
```

AST · строки 72–72

```
72 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141771"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTransmissionReceive

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 73 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectTransmissionReceive(FObjectTransmissionReceiveMessage Message)
```

AST · строки 73–73

```
73 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141772"></a>

## UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectSink

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolDataQueue.h, строка 74 · function

```
void UE::ConcertInsightsVisualizer::FProtocolDataQueue::AppendObjectSink(FObjectSinkMessage Message)
```

AST · строки 74–74

```
74 Вызывает MessageQueue.Enqueue(FProtocolQueuedItem(Message))
```

<a id="sym-141773"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::FProtocolEndpointAnalyzer

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.cpp, строка 15 · function

```
UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::FProtocolEndpointAnalyzer(TraceServices::IAnalysisSession & Session,IProtocolDataTarget & DataTarget)
```

AST · строки 15–18

```
16 Инициализирует — : Session(Session) , DataTarget(DataTarget)
18 Пустое тело функции.
```

<a id="sym-141774"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.cpp, строка 20 · function

```
void UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–30

```
22 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_Init, "ConcertLogger", "Init")
25 Вызывает Builder.RouteEvent(RouteId_ObjectTraceBegin, "ConcertLogger", "ObjectTraceBegin")
26 Вызывает Builder.RouteEvent(RouteId_ObjectTraceEnd, "ConcertLogger", "ObjectTraceEnd")
27 Вызывает Builder.RouteEvent(RouteId_ObjectTransmissionStart, "ConcertLogger", "ObjectTransmissionStart")
28 Вызывает Builder.RouteEvent(RouteId_ObjectTransmissionReceive, "ConcertLogger", "ObjectTransmissionReceive")
29 Вызывает Builder.RouteEvent(RouteId_ObjectSink, "ConcertLogger", "ObjectSink")
```

<a id="sym-141775"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnEvent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.cpp, строка 32 · function

```
bool UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 32–76

```
34 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FProtocolEndpointAnalyzer"))
36 Объявляет — const FEventData& EventData = Context.EventData;
37 Объявляет — const FEventTime& EventTime = Context.EventTime;
38 Выбор ветви — switch (RouteId)
40   Ветка RouteId_Init
42     Вызывает DataTarget.AppendInit(FInitMessage(EventData, EventTime, Session))
43     Выходит из ближайшего цикла или switch — break;
45   Ветка RouteId_ObjectTraceBegin
47     Вызывает DataTarget.AppendObjectTraceBegin(FObjectTraceBeginMessage(EventData, EventTime, Session))
48     Выходит из ближайшего цикла или switch — break;
50   Ветка RouteId_ObjectTraceEnd
52     Вызывает DataTarget.AppendObjectTraceEnd(FObjectTraceEndMessage(EventData, EventTime, Session))
53     Выходит из ближайшего цикла или switch — break;
55   Ветка RouteId_ObjectTransmissionStart
57     Вызывает DataTarget.AppendObjectTransmissionStart(FObjectTransmissionStartMessage(EventData, EventTime, Session))
58     Выходит из ближайшего цикла или switch — break;
60   Ветка RouteId_ObjectTransmissionReceive
62     Вызывает DataTarget.AppendObjectTransmissionReceive(FObjectTransmissionReceiveMessage(EventData, EventTime, Session))
63     Выходит из ближайшего цикла или switch — break;
65   Ветка RouteId_ObjectSink
67     Вызывает DataTarget.AppendObjectSink(FObjectSinkMessage(EventData, EventTime, Session))
68     Выходит из ближайшего цикла или switch — break;
71   Ветка default
72     Вызывает UE_LOGF(LogConcertInsights, Warning, "Unknown RouteId %d", RouteId)
75 Возвращает true
```

<a id="sym-141776"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::FProtocolEndpointAnalyzer

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.h, строка 22 · prototype

```
UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::FProtocolEndpointAnalyzer(TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND,IProtocolDataTarget & DataTarget UE_LIFETIMEBOUND)
```

Комментарий исходника

```
@param Session Caller is responsible for ensuring it outlives the constructed object.
@param DataTarget Caller is responsible for ensuring it outlives the constructed object.
```

<a id="sym-141777"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.h, строка 25 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0142.md#sym-141774)

Комментарий исходника

```
~ Begin Trace::IAnalyzer Interface
```

<a id="sym-141778"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.h, строка 26 · function

```
void UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnAnalysisEnd()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-141779"></a>

## UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnEvent

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Analysis/ProtocolEndpointAnalyzer.h, строка 27 · prototype

```
bool UE::ConcertInsightsVisualizer::FProtocolEndpointAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0142.md#sym-141775)

<a id="sym-141780"></a>

## UE::ConcertInsightsVisualizer::ObjectTraceMessage::GetObjectPath

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/BaseObjectMessage.cpp, строка 11 · function

```
const TCHAR * UE::ConcertInsightsVisualizer::ObjectTraceMessage::GetObjectPath(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 11–19

```
16 Объявляет — FString ObjectPath;
17 Вызывает EventData.GetString("ObjectPath", ObjectPath)
18 Возвращает Session.StoreString(*ObjectPath)
```

<a id="sym-141781"></a>

## UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/BaseObjectMessage.cpp, строка 22 · function

```
UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 22–29

```
26 Инициализирует — : Protocol(EventData.GetValue<FProtocolId>("Protocol")) , SequenceId(EventData.GetValue<FSequenceId>("SequenceId")) , ObjectPath(ObjectTraceMessage::GetObjectPath(EventData, Session))
29 Пустое тело функции.
```

<a id="sym-141782"></a>

## UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/BaseObjectMessage.h, строка 26 · prototype

```
UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141783"></a>

## UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/BaseObjectMessage.h, строка 27 · prototype

```
UE::ConcertInsightsVisualizer::FBaseObjectMessage::FBaseObjectMessage(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141781)

<a id="sym-141784"></a>

## UE::ConcertInsightsVisualizer::FBaseObjectMessage::GetSoftObjectPath

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/BaseObjectMessage.h, строка 29 · function

```
FSoftObjectPath UE::ConcertInsightsVisualizer::FBaseObjectMessage::GetSoftObjectPath() const
```

Возвращает результат FSoftObjectPath с аргументами ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FSoftObjectPath(ObjectPath)
```

<a id="sym-141785"></a>

## UE::ConcertInsightsVisualizer::InitMessage::GetClientDisplayName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.cpp, строка 11 · function

```
const TCHAR * UE::ConcertInsightsVisualizer::InitMessage::GetClientDisplayName(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 11–20

```
16 Объявляет — const bool bHasDisplayName = EventData.GetValue<bool>("HasDisplayName");
17 Объявляет — FString ClientDisplayName;
18 Вызывает EventData.GetString("ClientDisplayName", ClientDisplayName)
19 Возвращает bHasDisplayName ? Session.StoreString(ClientDisplayName) : nullptr
```

<a id="sym-141786"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.cpp, строка 23 · function

```
UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session)
```

AST · строки 23–34

```
24 Инициализирует — : Version(static_cast<ConcertTrace::EConcertTraceVersion>(EventData.GetValue<uint8>("Version"))) , bHasEndpointId(EventData.GetValue<bool>("HasEndpointId")) , EndpointId_A(EventData.GetValue<uint32>("EndpointId_A")) , EndpointId_B(EventData.GetValue<uint32>("EndpointId_B")) , EndpointId_C(EventData.GetValue<uint32>("EndpointId_C")) , EndpointId_D(EventData.GetValue<uint32>("EndpointId_D")) , TraceInitUtc_Ticks(EventData.GetValue<int64>("DateTimeTicks")) , StartTime(EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"))) , ClientDisplayName(InitMessage::GetClientDisplayName(EventData, Session)) , bIsServer(EventData.GetValue<bool>("IsServer"))
34 Пустое тело функции.
```

<a id="sym-141787"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 22 · prototype

```
UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141788"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 23 · prototype

```
UE::ConcertInsightsVisualizer::FInitMessage::FInitMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-141789"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 25 · function

```
EMessageType UE::ConcertInsightsVisualizer::FInitMessage::Type()
```

AST · строки 25–25

```
25 Возвращает EMessageType::Init
```

<a id="sym-141790"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::GetVersion

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 27 · function

```
ConcertTrace::EConcertTraceVersion UE::ConcertInsightsVisualizer::FInitMessage::GetVersion() const
```

AST · строки 27–27

```
27 Возвращает Version
```

<a id="sym-141791"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::GetEndpointId

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 28 · function

```
TOptional<FGuid> UE::ConcertInsightsVisualizer::FInitMessage::GetEndpointId() const
```

AST · строки 28–28

```
28 Возвращает bHasEndpointId ? FGuid(EndpointId_A, EndpointId_B, EndpointId_C, EndpointId_D) : TOptional<FGuid>()
```

<a id="sym-141792"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::GetTraceInitTimeUtc

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 30 · function

```
FDateTime UE::ConcertInsightsVisualizer::FInitMessage::GetTraceInitTimeUtc() const
```

Возвращает результат FDateTime с аргументами TraceInitUtc_Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает FDateTime(TraceInitUtc_Ticks)
```

<a id="sym-141793"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::GetStartTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 32 · function

```
double UE::ConcertInsightsVisualizer::FInitMessage::GetStartTime() const
```

AST · строки 32–32

```
32 Возвращает StartTime
```

<a id="sym-141794"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::GetClientDisplayName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 34 · function

```
TOptional<const TCHAR * > UE::ConcertInsightsVisualizer::FInitMessage::GetClientDisplayName() const
```

AST · строки 34–34

```
34 Возвращает ClientDisplayName
```

<a id="sym-141795"></a>

## UE::ConcertInsightsVisualizer::FInitMessage::IsServer

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/InitMessage.h, строка 35 · function

```
bool UE::ConcertInsightsVisualizer::FInitMessage::IsServer() const
```

AST · строки 35–35

```
35 Возвращает bIsServer
```

<a id="sym-141796"></a>

## UE::ConcertInsightsVisualizer::ObjectSinkMessage::GetSinkName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectSinkMessage.cpp, строка 11 · function

```
const TCHAR * UE::ConcertInsightsVisualizer::ObjectSinkMessage::GetSinkName(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 11–19

```
16 Объявляет — FString SinkName;
17 Вызывает EventData.GetString("SinkName", SinkName)
18 Возвращает Session.StoreString(*SinkName)
```

<a id="sym-141797"></a>

## UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectSinkMessage.cpp, строка 22 · function

```
UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 22–30

```
27 Инициализирует — : FBaseObjectMessage(EventData, Session) , Time(EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"))) , SinkName(ObjectSinkMessage::GetSinkName(EventData, Session))
30 Пустое тело функции.
```

<a id="sym-141798"></a>

## UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectSinkMessage.h, строка 23 · prototype

```
UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141799"></a>

## UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectSinkMessage.h, строка 24 · prototype

```
UE::ConcertInsightsVisualizer::FObjectSinkMessage::FObjectSinkMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141797)

<a id="sym-141800"></a>

## UE::ConcertInsightsVisualizer::FObjectSinkMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectSinkMessage.h, строка 30 · function

```
EMessageType UE::ConcertInsightsVisualizer::FObjectSinkMessage::Type()
```

AST · строки 30–30

```
30 Возвращает EMessageType::ObjectSink
```

<a id="sym-141801"></a>

## UE::ConcertInsightsVisualizer::ObjectTraceMessage::GetEventName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.cpp, строка 11 · function

```
const TCHAR * UE::ConcertInsightsVisualizer::ObjectTraceMessage::GetEventName(const Trace::IAnalyzer::FEventData & EventData,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 11–19

```
16 Объявляет — FString EventName;
17 Вызывает EventData.GetString("EventName", EventName)
18 Возвращает Session.StoreString(*EventName)
```

<a id="sym-141802"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.cpp, строка 22 · function

```
UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 22–30

```
27 Инициализирует — : FBaseObjectMessage(EventData, Session) , Time(EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"))) , EventName(ObjectTraceMessage::GetEventName(EventData, Session))
30 Пустое тело функции.
```

<a id="sym-141803"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 19 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141804"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 20 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTraceMessage::FObjectTraceMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141802)

<a id="sym-141805"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::FObjectTraceBeginMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 30 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::FObjectTraceBeginMessage()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141806"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::FObjectTraceBeginMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 31 · function

```
UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::FObjectTraceBeginMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 31–36

```
35 Инициализирует — : FObjectTraceMessage(EventData, EventTime, Session)
36 Пустое тело функции.
```

<a id="sym-141807"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 38 · function

```
EMessageType UE::ConcertInsightsVisualizer::FObjectTraceBeginMessage::Type()
```

AST · строки 38–38

```
38 Возвращает EMessageType::ObjectTraceBegin
```

<a id="sym-141808"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::FObjectTraceEndMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 44 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::FObjectTraceEndMessage()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141809"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::FObjectTraceEndMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 45 · function

```
UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::FObjectTraceEndMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 45–50

```
49 Инициализирует — : FObjectTraceMessage(EventData, EventTime, Session)
50 Пустое тело функции.
```

<a id="sym-141810"></a>

## UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTraceMessage.h, строка 52 · function

```
EMessageType UE::ConcertInsightsVisualizer::FObjectTraceEndMessage::Type()
```

AST · строки 52–52

```
52 Возвращает EMessageType::ObjectTraceEnd
```

<a id="sym-141811"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionReceiveMessage.cpp, строка 7 · function

```
UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 7–14

```
12 Инициализирует — : FBaseObjectMessage(EventData, Session) , Time(EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle")))
14 Пустое тело функции.
```

<a id="sym-141812"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionReceiveMessage.h, строка 20 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141813"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionReceiveMessage.h, строка 21 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::FObjectTransmissionReceiveMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141811)

<a id="sym-141814"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionReceiveMessage.h, строка 27 · function

```
EMessageType UE::ConcertInsightsVisualizer::FObjectTransmissionReceiveMessage::Type()
```

AST · строки 27–27

```
27 Возвращает EMessageType::ObjectTransmissionReceive
```

<a id="sym-141815"></a>

## UE::ConcertInsightsVisualizer::ObjectTransmissionStartMessage::GetDestinationEndpointId

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.cpp, строка 9 · function

```
FGuid UE::ConcertInsightsVisualizer::ObjectTransmissionStartMessage::GetDestinationEndpointId(const Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 9–16

```
11 Объявляет — const uint32 EndpointId_A = EventData.GetValue<uint32>("DestEndpointId_A");
12 Объявляет — const uint32 EndpointId_B = EventData.GetValue<uint32>("DestEndpointId_B");
13 Объявляет — const uint32 EndpointId_C = EventData.GetValue<uint32>("DestEndpointId_C");
14 Объявляет — const uint32 EndpointId_D = EventData.GetValue<uint32>("DestEndpointId_D");
15 Возвращает FGuid(EndpointId_A, EndpointId_B, EndpointId_C, EndpointId_D)
```

<a id="sym-141816"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.cpp, строка 19 · function

```
UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

AST · строки 19–30

```
24 Инициализирует — : FBaseObjectMessage(EventData, Session) , DestinationEndpointId_A(EventData.GetValue<uint32>("DestEndpointId_A")) , DestinationEndpointId_B(EventData.GetValue<uint32>("DestEndpointId_B")) , DestinationEndpointId_C(EventData.GetValue<uint32>("DestEndpointId_C")) , DestinationEndpointId_D(EventData.GetValue<uint32>("DestEndpointId_D")) , Time(EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle")))
30 Пустое тело функции.
```

<a id="sym-141817"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.h, строка 17 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141818"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.h, строка 18 · prototype

```
UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::FObjectTransmissionStartMessage(const Trace::IAnalyzer::FEventData & EventData,const Trace::IAnalyzer::FEventTime & EventTime,TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141816)

<a id="sym-141819"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::Type

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.h, строка 24 · function

```
EMessageType UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::Type()
```

AST · строки 24–24

```
24 Возвращает EMessageType::ObjectTransmissionStart
```

<a id="sym-141820"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::GetDestinationEdnpointId

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.h, строка 26 · function

```
FGuid UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::GetDestinationEdnpointId() const
```

Возвращает результат FGuid с аргументами DestinationEndpointId_A, DestinationEndpointId_B, DestinationEndpointId_C, DestinationEndpointId_D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает FGuid(DestinationEndpointId_A, DestinationEndpointId_B, DestinationEndpointId_C, DestinationEndpointId_D)
```

<a id="sym-141821"></a>

## UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::GetTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Messages/ObjectTransmissionStartMessage.h, строка 27 · function

```
double UE::ConcertInsightsVisualizer::FObjectTransmissionStartMessage::GetTime() const
```

AST · строки 27–27

```
27 Возвращает Time
```

<a id="sym-141822"></a>

## UE::ConcertInsightsVisualizer::FObjectNetworkScope::IsEndpoint

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ObjectSequence/ObjectNetworkScope.h, строка 23 · function

```
bool UE::ConcertInsightsVisualizer::FObjectNetworkScope::IsEndpoint() const
```

Возвращает результат ProcessingEndpoint.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ProcessingEndpoint.IsSet()
```

<a id="sym-141823"></a>

## UE::ConcertInsightsVisualizer::FObjectNetworkScope::IsTransportAcrossNetwork

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ObjectSequence/ObjectNetworkScope.h, строка 24 · function

```
bool UE::ConcertInsightsVisualizer::FObjectNetworkScope::IsTransportAcrossNetwork() const
```

AST · строки 24–24

```
24 Возвращает !IsEndpoint()
```

<a id="sym-141824"></a>

## UE::ConcertInsightsVisualizer::Private::ShouldDisplayScopeInWindow

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 18 · function

```
bool UE::ConcertInsightsVisualizer::Private::ShouldDisplayScopeInWindow(double WindowStart,double WindowEnd,double ScopeStart,double ScopeEnd)
```

AST · строки 18–26

```
20 Объявляет — const bool bDoesWindowIncludeStart = WindowStart <= ScopeStart && ScopeStart <= WindowEnd;
21 Объявляет — const bool bDoesWindowIncludeEnd = WindowStart <= ScopeEnd && ScopeEnd <= WindowEnd;
22 Объявляет — const bool bDoesSequenceIncludeWindow = ScopeStart <= WindowStart && WindowEnd <= ScopeEnd;
24 Объявляет — const bool bShouldDisplayScope = bDoesWindowIncludeStart || bDoesWindowIncludeEnd || bDoesSequenceIncludeWindow;
25 Возвращает bShouldDisplayScope
```

<a id="sym-141825"></a>

## UE::ConcertInsightsVisualizer::Private::LogInitMessage

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 28 · function

```
void UE::ConcertInsightsVisualizer::Private::LogInitMessage(const TCHAR * Preamble,FEndpointId TraceFileId,const FInitMessage & Init)
```

AST · строки 28–37

```
30 Вызывает UE_LOGF(LogConcertInsights, Log, "%ls %llu: bIsServer: %d, DisplayName: %ls, UTC: %ls", Preamble, TraceFileId, Init.IsServer(), Init.GetClientDisplayName() ? *Init.GetClientDisplayName() : TEXT("none"), *Init.GetTraceInitTimeUtc().ToString(TEXT("%Y-%m-%d_%H-%Mm-%Ss-%sms")) )
```

<a id="sym-141826"></a>

## UE::ConcertInsightsVisualizer::Private::SubscribeTickerIfEnabled

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 48 · function

```
FTSTicker::FDelegateHandle UE::ConcertInsightsVisualizer::Private::SubscribeTickerIfEnabled(TCreateDelegateLambda && CreateDelegateLambda)
```

AST · строки 48–65

```
50 Если (CVarEnableGameThreadAggregation.GetValueOnAnyThread())
52   Возвращает FTSTicker::GetCoreTicker().AddTicker(CreateDelegateLambda())
63 Вызывает UE_LOGF(LogConcertInsights, Warning, "ConcertInsights will not work because console variable Insights.Concert.EnableGameThreadAggregation is set to false.")
64 Возвращает FTSTicker::FDelegateHandle{}
```

<a id="sym-141827"></a>

## UE::ConcertInsightsVisualizer::__anone88083d80102

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 74 · function

```
UE::ConcertInsightsVisualizer::__anone88083d80102
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Возвращает FTickerDelegate::CreateRaw(this, &FProtocolMultiEndpointProvider::ProcessGeneratedTraceData)
```

<a id="sym-141828"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FProtocolMultiEndpointProvider

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 71 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FProtocolMultiEndpointProvider(TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

Границы Ctags · строки 71–75

```
75 Пустое тело функции.
```

<a id="sym-141829"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::~FProtocolMultiEndpointProvider

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 77 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::~FProtocolMultiEndpointProvider()
```

AST · строки 77–83

```
79 Если (TickHandle.IsValid())
81   Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-141830"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetEndpointDisplayName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 85 · function

```
const TCHAR * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetEndpointDisplayName(FEndpointId EndpointId) const
```

AST · строки 85–98

```
87 Вызывает Session.ReadAccessCheck()
89 Объявляет — const bool bIsMainTrace = EndpointId == Session.GetTraceId();
90 Объявляет — const FInitMessage* EndpointInitdata = bIsMainTrace ? MainTraceInitData ? &MainTraceInitData.GetValue() : nullptr : EndpointInitData.Find(EndpointId);
94 Объявляет — const TCHAR* EmptyString = TEXT("Null");
95 Возвращает EndpointInitdata ? EndpointInitdata->GetClientDisplayName().Get(EmptyString) : EmptyString
```

<a id="sym-141831"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateProtocols

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 100 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateProtocols(TFunctionRef<TraceServices::EEventEnumerate (FProtocolId)> Callback) const
```

AST · строки 100–111

```
102 Вызывает Session.ReadAccessCheck()
104 Перебор — for (FProtocolId ProtocolId : ActiveProtocols)
106   Если (Callback(ProtocolId) == TraceServices::EEventEnumerate::Stop)
108     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-141832"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateObjects

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 113 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateObjects(FProtocolId Protocol,TFunctionRef<TraceServices::EEventEnumerate (FObjectPath Object)> Callback) const
```

AST · строки 113–125

```
115 Вызывает Session.ReadAccessCheck()
117 Перебор — for (const TPair<FObjectScopeInfo, FPerObjectData>& ObjectPair : PerObjectData)
119   Если (ObjectPair.Key.ProtocolId == Protocol && Callback(ObjectPair.Key.ObjectPath) == TraceServices::EEventEnumerate::Stop)
122     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-141833"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateEndpointsInSequence

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 127 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateEndpointsInSequence(const FSequenceScopeInfo & Info,TFunctionRef<TraceServices::EEventEnumerate (FEndpointId EndpointId)> Callback) const
```

AST · строки 127–144

```
129 Вызывает Session.ReadAccessCheck()
131 Объявляет — const FPerSequenceData* SequenceData = FindSequenceData(Info);
132 Если (!SequenceData)
134   Завершает вызов без значения
137 Перебор — for (FEndpointId EndpointId : SequenceData->Endpoints)
139   Если (Callback(EndpointId) == TraceServices::EEventEnumerate::Stop)
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-141834"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 146 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences(double Start,double End,const FObjectScopeInfo & Info,TFunctionRef<TraceServices::EEventEnumerate (FSequenceId Sequence)> Callback) const
```

AST · строки 146–196

```
148 Вызывает Session.ReadAccessCheck()
150 Объявляет — const FPerObjectData* ObjectData = FindObjectData(Info);
151 Если (!ObjectData)
153   Завершает вызов без значения
157 Если (ObjectData->bIsTimelineDirty)
160   Вызывает ObjectData->CachedTimelineSortedByStart.Sort([this, &Info](FSequenceId Left, FSequenceId Right) { const double LeftStartTime = FindSequenceData(Info.MakeSequenceInfo(Left))->Start; const double RightStartTime = FindSequenceData(Info.MakeSequenceInfo(Right))->Start; return LeftStartTime < RightStartTime; })
166   Записывает в ObjectData->bIsTimelineDirty значение false
170 Объявляет — const int32 LowerIndex = Algo::LowerBoundBy(ObjectData->CachedTimelineSortedByStart, Start, [this, Start, End, &Info](FSequenceId SequenceId) { const FPerSequenceData* SequenceData = FindSequenceData(Info.MakeSequenceInfo(SequenceId)); return Private::ShouldDisplayScopeInWindow(Start, End, SequenceData->Start, SequenceData->GetEndTime()) // Causes it to be included because LowerBoundBy looks <=. Also won't interfere with earlier sequences because LowerBoundBy looks for the FIRST element <=. ? FMath::Max(Start, SequenceData->Start) // Causes it to be excluded : SequenceData->Start; });
179 Если (LowerIndex >= ObjectData->CachedTimelineSortedByStart.Num())
181   Завершает вызов без значения
185 Цикл — for (int32 i = LowerIndex; i < ObjectData->CachedTimelineSortedByStart.Num(); ++i)
187   Объявляет — const FSequenceId SequenceId = ObjectData->CachedTimelineSortedByStart[i];
188   Объявляет — const FPerSequenceData* SequenceData = FindSequenceData(Info.MakeSequenceInfo(SequenceId));
190   Объявляет — const bool bIsIndexInTimeWindow = SequenceData->Start <= End;
191   Если (!bIsIndexInTimeWindow || Callback(SequenceId) == TraceServices::EEventEnumerate::Stop)
193     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-141835"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences::__anone88083d80202

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 161 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences::__anone88083d80202(FSequenceId Left, FSequenceId Right)
```

Лямбда AST · строки 161–165

```
160 Захват лямбды — [this, &Info]
162 Объявляет — const double LeftStartTime = FindSequenceData(Info.MakeSequenceInfo(Left))->Start;
163 Объявляет — const double RightStartTime = FindSequenceData(Info.MakeSequenceInfo(Right))->Start;
164 Возвращает LeftStartTime < RightStartTime
```

<a id="sym-141836"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences::__anone88083d80302

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 171 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences::__anone88083d80302(FSequenceId SequenceId)
```

Лямбда AST · строки 171–178

```
170 Захват лямбды — [this, Start, End, &Info]
172 Объявляет — const FPerSequenceData* SequenceData = FindSequenceData(Info.MakeSequenceInfo(SequenceId));
173 Возвращает Private::ShouldDisplayScopeInWindow(Start, End, SequenceData->Start, SequenceData->GetEndTime()) // Causes it to be included because LowerBoundBy looks <=. Also won't interfere with earlier sequences because LowerBoundBy looks for the FIRST element <=. ? FMath::Max(Start, SequenceData->Start) // Causes it to be excluded : SequenceData->Start
```

<a id="sym-141837"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetSequenceBounds

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 198 · function

```
TOptional<FVector2d> UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetSequenceBounds(const FSequenceScopeInfo & Info) const
```

AST · строки 198–209

```
200 Вызывает Session.ReadAccessCheck()
202 Объявляет — const FPerSequenceData* SequenceData = FindSequenceData(Info);
203 Если (SequenceData)
205   Возвращает FVector2d{ SequenceData->Start, SequenceData->GetEndTime() }
208 Возвращает {}
```

<a id="sym-141838"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 211 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes(double Start,double End,const FSequenceScopeInfo & Info,TFunctionRef<TraceServices::EEventEnumerate (double,double,const FObjectNetworkScope &)> Callback) const
```

AST · строки 211–278

```
213 Вызывает Session.ReadAccessCheck()
215 Объявляет — const FPerSequenceData* SequenceData = FindSequenceData(Info);
216 Если (!SequenceData)
218   Завершает вызов без значения
221 Операция — struct FNetworkScope { double Start; double End; TOptional<FEndpointId> EndpointId; }
229 Объявляет — TArray<FNetworkScope> Scopes;
235 Цикл — for (int32 EventIdx = 0; EventIdx < SequenceData->NetworkScopeTimeline.GetEventCount(); ++EventIdx)
237   Объявляет — const double EventStart = SequenceData->NetworkScopeTimeline.GetEventStartTime(EventIdx);
238   Объявляет — const double EventEnd = SequenceData->NetworkScopeTimeline.GetEventEndTime(EventIdx);
239   Вызывает Scopes.Add({ EventStart, EventEnd, SequenceData->NetworkScopeTimeline.GetEvent(EventIdx) })
241 Если (Scopes.IsEmpty())
243   Завершает вызов без значения
247 Вызывает Scopes.Sort([](const FNetworkScope& Left, const FNetworkScope& Right){ return Left.Start < Right.Start; })
250 Объявляет — const auto CallbackIfInRange = [Start, End, &Callback](double ScopeStart, double ScopeEnd, const FObjectNetworkScope& Event) { return Private::ShouldDisplayScopeInWindow(Start, End, ScopeStart, ScopeEnd) ? Callback(ScopeStart, ScopeEnd, Event) : TraceServices::EEventEnumerate::Continue; };
257 Если (CallbackIfInRange(Scopes[0].Start, Scopes[0].End, { Scopes[0].EndpointId }) == TraceServices::EEventEnumerate::Stop)
259   Завершает вызов без значения
261 Цикл — for (int32 i = 1; i < Scopes.Num(); ++i)
263   Объявляет — const FNetworkScope& Previous = Scopes[i - 1];
264   Объявляет — const FNetworkScope& Current = Scopes[i];
266   Объявляет — const double NetworkTransportTime = Current.Start - Previous.End;
267   Если (LIKELY(NetworkTransportTime >= 0.0) // If it is negative, we probably received bad data. && CallbackIfInRange(Previous.End, Current.Start, { {} }) == TraceServices::EEventEnumerate::Stop)
270     Завершает вызов без значения
273   Если (CallbackIfInRange(Current.Start, Current.End, { Current.EndpointId }) == TraceServices::EEventEnumerate::Stop)
275     Завершает вызов без значения
```

<a id="sym-141839"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes::__anone88083d80402

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 247 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes::__anone88083d80402(const FNetworkScope& Left, const FNetworkScope& Right)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает Left.Start < Right.Start
```

<a id="sym-141840"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes::__anone88083d80502

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 251 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes::__anone88083d80502(double ScopeStart, double ScopeEnd, const FObjectNetworkScope& Event)
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — [Start, End, &Callback]
252 Возвращает Private::ShouldDisplayScopeInWindow(Start, End, ScopeStart, ScopeEnd) ? Callback(ScopeStart, ScopeEnd, Event) : TraceServices::EEventEnumerate::Continue
```

<a id="sym-141841"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ReadProcessingStepTimeline

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 280 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ReadProcessingStepTimeline(const FEndpointScopeInfo & Info,TFunctionRef<void (const TraceServices::ITimeline<FObjectProcessingStep> & Timeline)> Callback) const
```

AST · строки 280–288

```
282 Вызывает Session.ReadAccessCheck()
284 Если (const FPerSequenceEndpointData* SequenceData = FindSequenceEndpointData(Info))
286   Вызывает Callback(SequenceData->CpuTimeline)
```

<a id="sym-141842"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 290 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendInit(FInitMessage Message)
```

AST · строки 290–308

```
292 Вызывает Private::LogInitMessage(TEXT("Received main trace file "), Session.GetTraceId(), Message)
294 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
295 Если (!MainTraceInitData.IsSet())
297   Записывает в MainTraceInitData значение MoveTemp(Message)
300   Вызывает Aggregator.StartAggregatedAnalysis()
302 Иначе
306   Вызывает UE_LOGF(LogConcertInsights, Warning, "Received init message twice for main trace file %u. Investigate.", Session.GetTraceId())
```

<a id="sym-141843"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 310 · function

```
bool UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData(float)
```

AST · строки 310–328

```
315 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
317 Вызывает Aggregator.EnumerateTraceFiles([this](uint64 TraceId) { Aggregator.ProcessEnqueuedData(TraceId, [this, TraceId](FProtocolDataQueue& DataQueue) { ProcessAggregatedTraceData(TraceId, DataQueue); }); return TraceServices::EEventEnumerate::Continue; })
327 Возвращает true
```

<a id="sym-141844"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData::__anone88083d80602

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 318 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData::__anone88083d80602(uint64 TraceId)
```

Лямбда AST · строки 318–325

```
317 Захват лямбды — [this]
319 Вызывает Aggregator.ProcessEnqueuedData(TraceId, [this, TraceId](FProtocolDataQueue& DataQueue) { ProcessAggregatedTraceData(TraceId, DataQueue); })
324 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-141845"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData::__anone88083d80602::__anone88083d80702

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 320 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData::__anone88083d80602::__anone88083d80702(FProtocolDataQueue& DataQueue)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [this, TraceId]
321 Вызывает ProcessAggregatedTraceData(TraceId, DataQueue)
```

<a id="sym-141846"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessAggregatedTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 330 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessAggregatedTraceData(FEndpointId EndpointId,FProtocolDataQueue & DataQueue)
```

AST · строки 330–351

```
332 Вызывает Session.WriteAccessCheck()
334 Объявляет — FProtocolQueuedItem Item;
335 Цикл с условием — while (DataQueue.MessageQueue.Dequeue(Item))
337   Выбор ветви — switch (Item.Type)
339     Ветка EMessageType::Init
339       Вызывает ProcessInit(EndpointId, Item.Message.Init)
339       Выходит из ближайшего цикла или switch — break;
340     Ветка EMessageType::ObjectTraceBegin
340       Вызывает ProcessObjectTraceBegin(EndpointId, Item.Message.ObjectTraceBegin)
340       Выходит из ближайшего цикла или switch — break;
341     Ветка EMessageType::ObjectTraceEnd
341       Вызывает ProcessObjectTraceEnd(EndpointId, Item.Message.ObjectTraceEnd)
341       Выходит из ближайшего цикла или switch — break;
342     Ветка EMessageType::ObjectTransmissionStart
342       Вызывает ProcessObjectTransmissionStart(EndpointId, Item.Message.TransmissionStart)
342       Выходит из ближайшего цикла или switch — break;
343     Ветка EMessageType::ObjectTransmissionReceive
343       Вызывает ProcessObjectTransmissionReceive(EndpointId, Item.Message.TransmissionReceive)
343       Выходит из ближайшего цикла или switch — break;
344     Ветка EMessageType::ObjectSink
344       Вызывает ProcessObjectSink(EndpointId, Item.Message.Sink)
344       Выходит из ближайшего цикла или switch — break;
346     Ветка EMessageType::None
346       Операция — [[fallthrough]];
347     Ветка default
348       Вызывает checkf(false, TEXT("Invalid type %u"), static_cast<uint8>(Item.Type))
```

<a id="sym-141847"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 353 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit(FEndpointId EndpointId,const FInitMessage & Init)
```

AST · строки 353–381

```
355 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
356 Если (!ensure(!EndpointInitData.Contains(EndpointId)))
358   Вызывает UE_LOGF(LogConcertInsights, Warning, "Received init message twice for aggregated trace file %llu. Investigate.", EndpointId)
359   Завершает вызов без значения
362 Объявляет — const bool bDuplicateEndpoint = Algo::AnyOf(EndpointInitData, [&Init](const TPair<FEndpointId, FInitMessage>& Entry) { const bool bSameEndpoint = Entry.Value.GetEndpointId().IsSet() == Init.GetEndpointId().IsSet() && *Entry.Value.GetEndpointId() == *Init.GetEndpointId(); const bool bDuplicateServer = Entry.Value.IsServer() == Init.IsServer(); return bSameEndpoint && bDuplicateServer; });
368 Если (bDuplicateEndpoint)
370   Вызывает UE_CLOGF(bDuplicateEndpoint, LogConcertInsights, Warning, "Session endpoint (endpoint:%ls, bServer:%d) now encountered in trace file %llu is from was already encountered before. Investigate.", Init.GetEndpointId() ? *(Init.GetEndpointId()->ToString()) : TEXT("none"), Init.IsServer(), EndpointId )
375   Вызывает UE_DEBUG_BREAK()
376   Завершает вызов без значения
379 Вызывает Private::LogInitMessage(TEXT("Processed aggregated trace file "), EndpointId, Init)
380 Вызывает EndpointInitData.Emplace(EndpointId, Init)
```

<a id="sym-141848"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit::__anone88083d80802

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 363 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit::__anone88083d80802(const TPair<FEndpointId, FInitMessage>& Entry)
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [&Init]
364 Объявляет — const bool bSameEndpoint = Entry.Value.GetEndpointId().IsSet() == Init.GetEndpointId().IsSet() && *Entry.Value.GetEndpointId() == *Init.GetEndpointId();
365 Объявляет — const bool bDuplicateServer = Entry.Value.IsServer() == Init.IsServer();
366 Возвращает bSameEndpoint && bDuplicateServer
```

<a id="sym-141849"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 383 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceBegin(FEndpointId EndpointId,const FObjectTraceMessage & Message)
```

AST · строки 383–397

```
385 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
387 Объявляет — const FEndpointScopeInfo Info { Message.Protocol, Message.ObjectPath, Message.SequenceId, EndpointId };
388 Вызывает UpdateSequenceStats(Info, Message.Time)
390 Если (const TOptional<double> ConvertedStart = ConvertEndpointCycleToTime(Info.EndpointId, Message.Time))
392   Вызывает UE_LOGF(LogConcertInsights, Verbose, "ObjectTraceBegin: Time: %f, EventName: %ls, Context: %ls", *ConvertedStart, Message.EventName, *Info.ToString())
394   Объявляет — FEndpointCpuTimeline& CpuTimeline = FindOrAddSequenceEndpointData(Info).CpuTimeline;
395   Вызывает CpuTimeline.AppendBeginEvent(*ConvertedStart, { Message.EventName })
```

<a id="sym-141850"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 399 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceEnd(FEndpointId EndpointId,const FObjectTraceMessage & Message)
```

AST · строки 399–413

```
401 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
403 Объявляет — const FEndpointScopeInfo Info { Message.Protocol, Message.ObjectPath, Message.SequenceId, EndpointId };
404 Вызывает UpdateSequenceStats(Info, Message.Time)
406 Если (const TOptional<double> ConvertedEnd = ConvertEndpointCycleToTime(Info.EndpointId, Message.Time))
408   Вызывает UE_LOGF(LogConcertInsights, Verbose, "ObjectTraceEnd: Time: %f, EventName: %ls, Context: %ls", *ConvertedEnd, Message.EventName, *Info.ToString())
410   Объявляет — FEndpointCpuTimeline& CpuTimeline = FindOrAddSequenceEndpointData(Info).CpuTimeline;
411   Вызывает CpuTimeline.AppendEndEvent(*ConvertedEnd)
```

<a id="sym-141851"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 415 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionStart(FEndpointId EndpointId,const FObjectTransmissionStartMessage & Message)
```

AST · строки 415–424

```
417 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
419 Объявляет — const FEndpointScopeInfo Info { Message.Protocol, Message.ObjectPath, Message.SequenceId, EndpointId };
420 Если (const TOptional<double> ConvertedTime = ConvertEndpointCycleToTime(Info.EndpointId, Message.GetTime()))
422   Вызывает EndOpenNetworkScope(*ConvertedTime, Info)
```

<a id="sym-141852"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionReceive

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 426 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionReceive(FEndpointId EndpointId,const FObjectTransmissionReceiveMessage & Message)
```

AST · строки 426–446

```
428 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
430 Объявляет — const TOptional<double> ConvertedTime = ConvertEndpointCycleToTime(EndpointId, Message.Time);
431 Если (!ConvertedTime)
433   Завершает вызов без значения
436 Объявляет — const FEndpointScopeInfo Info { Message.Protocol, Message.ObjectPath, Message.SequenceId, EndpointId };
437 Вызывает UE_LOGF(LogConcertInsights, Verbose, "ObjectTraceEnd: Time: %f, Context: %ls", *ConvertedTime, *Info.ToString())
438 Вызывает UpdateSequenceStats_AlreadyConverted(Info, *ConvertedTime)
441 Объявляет — FPerSequenceData& SequenceData = FindSequenceDataChecked(Info);
442 Объявляет — const bool bOpenedScope = OpenNetworkScopeIfNotOpen(Info, *ConvertedTime, SequenceData);
443 Вызывает UE_CLOGF(!bOpenedScope, LogConcertInsights, Warning, "A network scope was already open when processing %ls. Was there a duplicate transmission receive or was the receive enqueued after a CPU scope was started?", *Info.ToString() )
```

<a id="sym-141853"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectSink

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 448 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectSink(FEndpointId EndpointId,const FObjectSinkMessage & Message)
```

AST · строки 448–458

```
450 Объявляет — const TraceServices::FAnalysisSessionEditScope EditScope(Session);
452 Объявляет — const FEndpointScopeInfo Info { Message.Protocol, Message.ObjectPath, Message.SequenceId, EndpointId };
453 Если (const TOptional<double> ConvertedTime = ConvertEndpointCycleToTime(Info.EndpointId, Message.Time))
455   Вызывает EndOpenNetworkScope(*ConvertedTime, Info)
456   Записывает в FindSequenceData(Info)->SinkData значение { *ConvertedTime, EndpointId }
```

<a id="sym-141854"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::OpenNetworkScopeIfNotOpen

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 460 · function

```
bool UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::OpenNetworkScopeIfNotOpen(const FEndpointScopeInfo & Info,double ConvertedTime,FPerSequenceData & SequenceData)
```

AST · строки 460–485

```
471 Если (SequenceData.HasSequenceEnded() && SequenceData.SinkData->SinkEndpoint == Info.EndpointId)
473   Возвращает false
476 Объявляет — FPerSequenceEndpointData& EndpointData = FindOrAddSequenceEndpointData(Info);
477 Объявляет — const bool bHasOpenNetworkScope = EndpointData.LastScopeStartEventId.IsSet();
478 Если (!bHasOpenNetworkScope)
480   Объявляет — const uint64 EventId = SequenceData.NetworkScopeTimeline.AppendBeginEvent(ConvertedTime, Info.EndpointId);
481   Записывает в EndpointData.LastScopeStartEventId значение EventId
482   Возвращает true
484 Возвращает false
```

<a id="sym-141855"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EndOpenNetworkScope

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 487 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EndOpenNetworkScope(double ConvertedTime,const FEndpointScopeInfo & Info)
```

AST · строки 487–506

```
489 Вызывает UE_LOGF(LogConcertInsights, Verbose, "EndNetworkScope: Time: %f, Context: %ls", ConvertedTime, *Info.ToString())
490 Вызывает UpdateSequenceStats_AlreadyConverted(Info, ConvertedTime)
492 Объявляет — FPerSequenceEndpointData& EndpointData = FindOrAddSequenceEndpointData(Info);
493 Объявляет — const bool bHasOpenScope = EndpointData.LastScopeStartEventId.IsSet();
494 Если (bHasOpenScope)
497   Объявляет — FPerSequenceData& SequenceData = FindSequenceDataChecked(Info);
498   Вызывает SequenceData.NetworkScopeTimeline.EndEvent(*EndpointData.LastScopeStartEventId, ConvertedTime)
500   Вызывает EndpointData.LastScopeStartEventId.Reset()
502 Иначе
504   Вызывает UE_LOGF(LogConcertInsights, Warning, "No network scope was open when processing %ls. Was there a duplicate transmission start?", *Info.ToString())
```

<a id="sym-141856"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 508 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats(const FEndpointScopeInfo & Info,double Time)
```

AST · строки 508–515

```
510 Объявляет — const TOptional<double> ConvertedTime = ConvertEndpointCycleToTime(Info.EndpointId, Time);
511 Если (ConvertedTime)
513   Вызывает UpdateSequenceStats_AlreadyConverted(Info, *ConvertedTime)
```

<a id="sym-141857"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats_AlreadyConverted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 517 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats_AlreadyConverted(const FEndpointScopeInfo & Info,double Time)
```

AST · строки 517–540

```
519 Вызывает ActiveProtocols.Add(Info.ProtocolId)
522 Объявляет — FPerObjectData& ObjectData = FindOrAddObjectData(Info);
524 Объявляет — const bool bIsNewSequence = !PerSequenceData.Contains(Info);
525 Если (bIsNewSequence)
527   Вызывает ObjectData.CachedTimelineSortedByStart.Add(Info.SequenceId)
528   Записывает в ObjectData.bIsTimelineDirty значение true
531 Объявляет — FPerSequenceData& SequenceData = FindOrAddSequenceData(Info, Time);
532 Объявляет — const double NewStart = FMath::Min(SequenceData.Start, Time);
533 Объявляет — const bool bChangedStart = NewStart != SequenceData.Start;
534 Обновляет ObjectData.bIsTimelineDirty операцией |= с bChangedStart
536 Записывает в SequenceData.Start значение NewStart
537 Вызывает SequenceData.Endpoints.Add(Info.EndpointId)
539 Вызывает OpenNetworkScopeIfNotOpen(Info, Time, SequenceData)
```

<a id="sym-141858"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ConvertEndpointCycleToTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.cpp, строка 542 · function

```
TOptional<double> UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ConvertEndpointCycleToTime(FEndpointId Endpoint,double OtherEndpointTime) const
```

AST · строки 542–568

```
544 Вызывает Session.ReadAccessCheck()
545 Вызывает ensureMsgf(MainTraceInitData, TEXT("Analysis of other trace files is not supposed to have started, yet."))
547 Если (Endpoint == GetMainTraceId())
549   Возвращает OtherEndpointTime
552 Если (const FInitMessage* OtherEndpoint = EndpointInitData.Find(Endpoint); OtherEndpoint)
555   Возвращает TimeSyncUtils::ConvertSourceToTargetTime( MainTraceInitData->GetTraceInitTimeUtc(), OtherEndpoint->GetTraceInitTimeUtc(), MainTraceInitData->GetStartTime(), OtherEndpoint->GetStartTime(), OtherEndpointTime )
563 Иначе
565   Вызывает UE_LOGF(LogConcertInsights, Warning, "Endpoint %llu has no init data. Ignoring received event.", Endpoint)
566   Возвращает {}
```

<a id="sym-141859"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FProtocolMultiEndpointProvider

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 54 · prototype

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FProtocolMultiEndpointProvider(TraceServices::IAnalysisSession & Session UE_LIFETIMEBOUND)
```

[Разбор связанной реализации](symbols-0142.md#sym-141828)

<a id="sym-141860"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetEndpointDisplayName

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 58 · prototype

```
const TCHAR * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetEndpointDisplayName(FEndpointId EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141830)

Комментарий исходника

```
Utility for getting the display name of a particular endpoint. Returns nullptr if invalid.
```

<a id="sym-141861"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateProtocols

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 61 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateProtocols(TFunctionRef<TraceServices::EEventEnumerate (FProtocolId)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141831)

Комментарий исходника

```
Gets all protocols for which objects were traced.
```

<a id="sym-141862"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateObjects

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 63 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateObjects(FProtocolId Protocol,TFunctionRef<TraceServices::EEventEnumerate (FObjectPath Object)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141832)

Комментарий исходника

```
Gets all objects for which data was traced.
```

<a id="sym-141863"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateEndpointsInSequence

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 65 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateEndpointsInSequence(const FSequenceScopeInfo & Info,TFunctionRef<TraceServices::EEventEnumerate (FEndpointId EndpointId)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141833)

Комментарий исходника

```
Gets all endpoints that participate in the given sequence.
```

<a id="sym-141864"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 68 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateSequences(double Start,double End,const FObjectScopeInfo &,TFunctionRef<TraceServices::EEventEnumerate (FSequenceId Sequence)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141834)

Комментарий исходника

```
1st row. Gets the timeline of all sequences for a particular object.
```

<a id="sym-141865"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetSequenceBounds

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 71 · prototype

```
TOptional<FVector2d> UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetSequenceBounds(const FSequenceScopeInfo & Info) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141837)

Комментарий исходника

```
@return Start and end time of the sequence relative to the main trace file.
```

<a id="sym-141866"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 74 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EnumerateNetworkScopes(double Start,double End,const FSequenceScopeInfo & Info,TFunctionRef<TraceServices::EEventEnumerate (double StartTime,double EndTime,const FObjectNetworkScope & NetworkScope)> Callback) const
```

Комментарий исходника

```
2nd row. Lists out all network scopes that are active in the given time range. A scope is a time period in which an endpoint is doing processing or the object is in transit.
```

<a id="sym-141867"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ReadProcessingStepTimeline

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 77 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ReadProcessingStepTimeline(const FEndpointScopeInfo & Info,TFunctionRef<void (const TraceServices::ITimeline<FObjectProcessingStep> & Timeline)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141841)

Комментарий исходника

```
3rd row+. Gets the timeline of all processing steps performed by a specific endpoint for a particular object sequence.
```

<a id="sym-141868"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 80 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendInit(FInitMessage Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141842)

Комментарий исходника

```
~ Begin IProtocolDataTarget Interface
```

<a id="sym-141869"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTraceBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 81 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTraceBegin(FObjectTraceBeginMessage Message)
```

AST · строки 81–81

```
81 Вызывает ProcessObjectTraceBegin(Session.GetTraceId(), MoveTemp(Message))
```

<a id="sym-141870"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTraceEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 82 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTraceEnd(FObjectTraceEndMessage Message)
```

AST · строки 82–82

```
82 Вызывает ProcessObjectTraceEnd(Session.GetTraceId(), MoveTemp(Message))
```

<a id="sym-141871"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTransmissionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 83 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTransmissionStart(FObjectTransmissionStartMessage Message)
```

AST · строки 83–83

```
83 Вызывает ProcessObjectTransmissionStart(Session.GetTraceId(), MoveTemp(Message))
```

<a id="sym-141872"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTransmissionReceive

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 84 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectTransmissionReceive(FObjectTransmissionReceiveMessage Message)
```

AST · строки 84–84

```
84 Вызывает ProcessObjectTransmissionReceive(Session.GetTraceId(), MoveTemp(Message))
```

<a id="sym-141873"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectSink

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 85 · function

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::AppendObjectSink(FObjectSinkMessage Message)
```

AST · строки 85–85

```
85 Вызывает ProcessObjectSink(Session.GetTraceId(), MoveTemp(Message))
```

<a id="sym-141874"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceEndpointData::FPerSequenceEndpointData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 108 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceEndpointData::FPerSequenceEndpointData(TraceServices::ILinearAllocator & Allocator)
```

AST · строки 108–110

```
109 Инициализирует — : CpuTimeline(Allocator)
110 Пустое тело функции.
```

<a id="sym-141875"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::GetEndTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 138 · function

```
double UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::GetEndTime() const
```

AST · строки 138–138

```
138 Возвращает SinkData ? SinkData->End : std::numeric_limits<double>::infinity()
```

<a id="sym-141876"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::HasSequenceEnded

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 140 · function

```
bool UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::HasSequenceEnded() const
```

Возвращает результат SinkData.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает SinkData.IsSet()
```

<a id="sym-141877"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::FPerSequenceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 142 · function

```
UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FPerSequenceData::FPerSequenceData(TraceServices::ILinearAllocator & Allocator,double Start)
```

AST · строки 142–145

```
143 Инициализирует — : Start(Start) , NetworkScopeTimeline(Allocator)
145 Пустое тело функции.
```

<a id="sym-141878"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetMainTraceId

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 197 · function

```
uint64 UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::GetMainTraceId() const
```

Возвращает результат Session.GetTraceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает Session.GetTraceId()
```

<a id="sym-141879"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 200 · prototype

```
bool UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessGeneratedTraceData(float DeltaTime)
```

[Разбор связанной реализации](symbols-0142.md#sym-141843)

Комментарий исходника

```
Process the data from Aggregator. This is run after Slate ticks: take a look at FUserInterfaceCommand::Run.
```

<a id="sym-141880"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessAggregatedTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 201 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessAggregatedTraceData(FEndpointId EndpointId,FProtocolDataQueue & DataQueue)
```

[Разбор связанной реализации](symbols-0142.md#sym-141846)

<a id="sym-141881"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 203 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessInit(FEndpointId EndpointId,const FInitMessage & Init)
```

[Разбор связанной реализации](symbols-0142.md#sym-141847)

<a id="sym-141882"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceBegin

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 204 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceBegin(FEndpointId EndpointId,const FObjectTraceMessage & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141849)

<a id="sym-141883"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceEnd

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 205 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTraceEnd(FEndpointId EndpointId,const FObjectTraceMessage & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141850)

<a id="sym-141884"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionStart

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 206 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionStart(FEndpointId EndpointId,const FObjectTransmissionStartMessage & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141851)

<a id="sym-141885"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionReceive

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 207 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectTransmissionReceive(FEndpointId EndpointId,const FObjectTransmissionReceiveMessage & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141852)

<a id="sym-141886"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectSink

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 208 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ProcessObjectSink(FEndpointId EndpointId,const FObjectSinkMessage & Message)
```

[Разбор связанной реализации](symbols-0142.md#sym-141853)

<a id="sym-141887"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindObjectData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 211 · function

```
const FPerObjectData * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindObjectData(const FObjectScopeInfo & Info) const
```

Возвращает результат PerObjectData.Find с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает PerObjectData.Find(Info)
```

<a id="sym-141888"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 212 · function

```
const FPerSequenceData * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceData(const FSequenceScopeInfo & Info) const
```

Возвращает результат PerSequenceData.Find с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает PerSequenceData.Find(Info)
```

<a id="sym-141889"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 213 · function

```
FPerSequenceData * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceData(const FSequenceScopeInfo & Info)
```

Возвращает результат PerSequenceData.Find с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает PerSequenceData.Find(Info)
```

<a id="sym-141890"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceEndpointData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 214 · function

```
const FPerSequenceEndpointData * UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceEndpointData(const FEndpointScopeInfo & Info) const
```

Возвращает результат PerSequenceEndpointData.Find с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает PerSequenceEndpointData.Find(Info)
```

<a id="sym-141891"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddObjectData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 216 · function

```
FPerObjectData & UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddObjectData(const FObjectScopeInfo & Info)
```

Возвращает результат PerObjectData.FindOrAdd с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–216

```
216 Возвращает PerObjectData.FindOrAdd(Info)
```

<a id="sym-141892"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddSequenceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 217 · function

```
FPerSequenceData & UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddSequenceData(const FSequenceScopeInfo & Info,double Start)
```

Границы Ctags · строки 217–217

```
217 Возвращает PerSequenceData.FindOrAdd(Info, FPerSequenceData(Session.GetLinearAllocator(), Start))
```

<a id="sym-141893"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceDataChecked

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 218 · function

```
FPerSequenceData & UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindSequenceDataChecked(const FSequenceScopeInfo & Info)
```

Возвращает результат индексирования PerSequenceData значением Info. Проверка допустимости индекса внутри оператора [] зависит от типа PerSequenceData.

Границы Ctags · строки 218–218

```
218 Возвращает PerSequenceData[Info]
```

<a id="sym-141894"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddSequenceEndpointData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 219 · function

```
FPerSequenceEndpointData & UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::FindOrAddSequenceEndpointData(const FEndpointScopeInfo & Info)
```

Границы Ctags · строки 219–219

```
219 Возвращает PerSequenceEndpointData.FindOrAdd(Info, FPerSequenceEndpointData(Session.GetLinearAllocator()))
```

<a id="sym-141895"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::OpenNetworkScopeIfNotOpen

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 231 · prototype

```
bool UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::OpenNetworkScopeIfNotOpen(const FEndpointScopeInfo & Info,double ConvertedTime,FPerSequenceData & SequenceData)
```

[Разбор связанной реализации](symbols-0142.md#sym-141854)

Комментарий исходника

```
Opens a network scope.

Usually opened by TransmissionReceive.

Also used whenever any message is received to check whether a scope was opened implicitly:
At the beginning of a sequence, there is usually no TransmissionReceive but a scope needs to be opened.

@return Whether a scope was opened
```

<a id="sym-141896"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EndOpenNetworkScope

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 233 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::EndOpenNetworkScope(double ConvertedTime,const FEndpointScopeInfo & Info)
```

[Разбор связанной реализации](symbols-0142.md#sym-141855)

Комментарий исходника

```
Used by TransmissionStart or ObjectSink event to end the scope of the current network user.
```

<a id="sym-141897"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 239 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats(const FEndpointScopeInfo & Info,double Time)
```

[Разбор связанной реализации](symbols-0142.md#sym-141856)

Комментарий исходника

```
Converts Time using ConvertEndpointCycleToTime, updates ActiveProtocols, updates the known start and end times of the sequence,
and caches that events occured at the times (for speeding up search which events happened in a certain time window).
```

<a id="sym-141898"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats_AlreadyConverted

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 241 · prototype

```
void UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::UpdateSequenceStats_AlreadyConverted(const FEndpointScopeInfo & Info,double Time)
```

[Разбор связанной реализации](symbols-0142.md#sym-141857)

Комментарий исходника

```
Overload that already accepts an already converted Time (ConvertEndpointCycleToTime was already called, just store the Time that is passed in).
```

<a id="sym-141899"></a>

## UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ConvertEndpointCycleToTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/ProtocolMultiEndpointProvider.h, строка 244 · prototype

```
TOptional<double> UE::ConcertInsightsVisualizer::FProtocolMultiEndpointProvider::ConvertEndpointCycleToTime(FEndpointId Endpoint,double OtherEndpointTime) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141858)

Комментарий исходника

```
Computes what time on the main .utrace file another endpoint's time corresponds to. Fails if that endpoint did not send any init event.
```

<a id="sym-141900"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceData::FTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 11 · function

```
UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceData::FTraceData(TSharedRef<TraceServices::IAnalysisSession> InSession)
```

Передаёт управление AnalysisContext.AddAnalyzer с аргументами Analyzer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 11–16

```
15 Вызывает AnalysisContext.AddAnalyzer(Analyzer)
```

<a id="sym-141901"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceAggregator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 18 · function

```
UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceAggregator(const Trace::FStoreClient & StoreClient,uint64 MainTraceId)
```

AST · строки 18–21

```
19 Инициализирует — : StoreClient(StoreClient) , MainTraceId(MainTraceId)
21 Пустое тело функции.
```

<a id="sym-141902"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::StartAggregatedAnalysis

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 23 · function

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::StartAggregatedAnalysis()
```

AST · строки 23–31

```
25 Объявляет — const Trace::FStoreClient::FTraceInfo* MainTraceInfo = StoreClient.GetTraceInfoById(MainTraceId);
26 Если (ensure(MainTraceInfo))
29   Вызывает AnalyzeCompletedTraces(*MainTraceInfo)
```

<a id="sym-141903"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::EnumerateTraceFiles

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 33 · function

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::EnumerateTraceFiles(TFunctionRef<TraceServices::EEventEnumerate (uint64 TraceId)> Callback) const
```

AST · строки 33–42

```
35 Перебор — for (const TPair<uint64, TUniquePtr<FTraceData>>& Pair : AggregatedTraces)
37   Если (Callback(Pair.Key) == TraceServices::EEventEnumerate::Stop)
39     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-141904"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::ProcessEnqueuedData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 44 · function

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::ProcessEnqueuedData(uint64 TraceId,TFunctionRef<void (FProtocolDataQueue & DataQueue)> Callback)
```

AST · строки 44–50

```
46 Если (const TUniquePtr<FTraceData>* TraceData = AggregatedTraces.Find(TraceId))
48   Вызывает Callback(TraceData->Get()->DataQueue)
```

<a id="sym-141905"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeCompletedTraces

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 52 · function

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeCompletedTraces(const FTraceCachedInfo & MainTraceInfo)
```

AST · строки 52–64

```
54 Вызывает UE_LOGF(LogConcertInsights, Log, "Analyzing aggregated traces")
56 Цикл — for (uint32 TraceIndex = 0; TraceIndex < StoreClient.GetTraceCount(); ++TraceIndex)
58   Объявляет — const Trace::FStoreClient::FTraceInfo* TraceInfo = StoreClient.GetTraceInfo(TraceIndex);
59   Если (ensure(TraceInfo) && TraceInfo->GetId() != MainTraceInfo.Id && ShouldAnalyzeTrace(*TraceInfo, MainTraceInfo))
61     Вызывает AnalyzeTrace(TraceInfo->GetId())
```

<a id="sym-141906"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::ShouldAnalyzeTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 66 · function

```
bool UE::ConcertInsightsVisualizer::FTraceAggregator::ShouldAnalyzeTrace(const Trace::FStoreClient::FTraceInfo & ConsideredTraceInfo,const FTraceCachedInfo & MainTraceInfo)
```

AST · строки 66–79

```
68 Вызывает check(ConsideredTraceInfo.GetId() != MainTraceInfo.Id)
70 Объявляет — const FDateTime ConsideredTime(ConsideredTraceInfo.GetTimestamp());
71 Объявляет — const FDateTime MainTraceTime(MainTraceInfo.Timestamp);
75 Объявляет — const FTimespan TimeDifference = ConsideredTime <= MainTraceTime ? MainTraceTime - ConsideredTime : ConsideredTime - MainTraceTime;
78 Возвращает TimeDifference <= FTimespan::FromSeconds(5)
```

<a id="sym-141907"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.cpp, строка 81 · function

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeTrace(uint64 TraceId)
```

AST · строки 81–95

```
83 Объявляет — TUniquePtr<Trace::IInDataStream> TraceStream = StoreClient.ReadTrace(TraceId);
84 Если (!ensure(TraceStream))
86   Завершает вызов без значения
88 Вызывает UE_LOGF(LogConcertInsights, Log, "Starting analysis of aggregated trace %llu", TraceId)
90 Объявляет — Trace::IInDataStream* StreamNakedPointer = TraceStream.Get();
91 Объявляет — const TSharedPtr<TraceServices::IAnalysisSession> Session = TraceServices::CreateAnalysisSession(TraceId, TEXT("FTraceAggregator"), MoveTemp(TraceStream));
93 Объявляет — TUniquePtr<FTraceData>& TraceData = AggregatedTraces.Emplace(TraceId, MakeUnique<FTraceData>(Session.ToSharedRef()));
94 Записывает в TraceData->AnalysisProcessor значение TraceData->AnalysisContext.Process(*StreamNakedPointer)
```

<a id="sym-141908"></a>

## UE::ConcertInsightsVisualizer::FTraceCachedInfo::FTraceCachedInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 24 · function

```
UE::ConcertInsightsVisualizer::FTraceCachedInfo::FTraceCachedInfo(const Trace::FStoreClient::FTraceInfo & Info)
```

AST · строки 24–27

```
25 Инициализирует — : Id(Info.GetId()) , Timestamp(Info.GetTimestamp())
27 Пустое тело функции.
```

<a id="sym-141909"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceAggregator

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 35 · prototype

```
UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceAggregator(const Trace::FStoreClient & StoreClient UE_LIFETIMEBOUND,uint64 MainTraceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-141910"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::StartAggregatedAnalysis

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 43 · prototype

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::StartAggregatedAnalysis()
```

[Разбор связанной реализации](symbols-0142.md#sym-141902)

Комментарий исходника

```
Finds related trace files and kicks of the analyzing threads.

Data will be enqueued so it can be read from the main thread.
You are expected to call ProcessEnqueuedData at regular intervals from the main thread and transfer data, e.g. every tick.
```

<a id="sym-141911"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::EnumerateTraceFiles

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 46 · prototype

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::EnumerateTraceFiles(TFunctionRef<TraceServices::EEventEnumerate (uint64 TraceId)> Callback) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141903)

Комментарий исходника

```
Enumerates all trace files currently being analyzed.
```

<a id="sym-141912"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::ProcessEnqueuedData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 49 · prototype

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::ProcessEnqueuedData(uint64 TraceId,TFunctionRef<void (FProtocolDataQueue & DataQueue)> Callback)
```

[Разбор связанной реализации](symbols-0142.md#sym-141904)

Комментарий исходника

```
Gets the data that has been produced since the last time.
```

<a id="sym-141913"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceData::FTraceData

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 72 · prototype

```
UE::ConcertInsightsVisualizer::FTraceAggregator::FTraceData::FTraceData(TSharedRef<TraceServices::IAnalysisSession> InSession)
```

[Разбор связанной реализации](symbols-0142.md#sym-141900)

<a id="sym-141914"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeCompletedTraces

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 83 · prototype

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeCompletedTraces(const FTraceCachedInfo & MainTraceInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141905)

<a id="sym-141915"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::ShouldAnalyzeTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 85 · prototype

```
bool UE::ConcertInsightsVisualizer::FTraceAggregator::ShouldAnalyzeTrace(const Trace::FStoreClient::FTraceInfo & ConsideredTraceInfo,const FTraceCachedInfo & MainTraceInfo)
```

[Разбор связанной реализации](symbols-0142.md#sym-141906)

<a id="sym-141916"></a>

## UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeTrace

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/TraceAggregator.h, строка 86 · prototype

```
void UE::ConcertInsightsVisualizer::FTraceAggregator::AnalyzeTrace(uint64 TraceId)
```

[Разбор связанной реализации](symbols-0142.md#sym-141907)

<a id="sym-141917"></a>

## UE::ConcertInsightsVisualizer::FObjectScopeInfo::FObjectScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 21 · prototype

```
UE::ConcertInsightsVisualizer::FObjectScopeInfo::FObjectScopeInfo()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141918"></a>

## UE::ConcertInsightsVisualizer::FObjectScopeInfo::FObjectScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 22 · function

```
UE::ConcertInsightsVisualizer::FObjectScopeInfo::FObjectScopeInfo(FProtocolId ProtocolId,const FObjectPath & ObjectPath)
```

AST · строки 22–25

```
23 Инициализирует — : ProtocolId(ProtocolId) , ObjectPath(ObjectPath)
25 Пустое тело функции.
```

<a id="sym-141919"></a>

## UE::ConcertInsightsVisualizer::FObjectScopeInfo::MakeSequenceInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 27 · prototype

```
struct:FSequenceScopeInfo UE::ConcertInsightsVisualizer::FObjectScopeInfo::MakeSequenceInfo(FSequenceId SequenceId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141935)

<a id="sym-141920"></a>

## UE::ConcertInsightsVisualizer::operator ==

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 29 · function

```
bool UE::ConcertInsightsVisualizer::operator ==(const FObjectScopeInfo & Left,const FObjectScopeInfo & Right)
```

AST · строки 29–29

```
29 Возвращает Left.ProtocolId == Right.ProtocolId && Left.ObjectPath == Right.ObjectPath
```

<a id="sym-141921"></a>

## UE::ConcertInsightsVisualizer::operator !=

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 30 · function

```
bool UE::ConcertInsightsVisualizer::operator !=(const FObjectScopeInfo & Left,const FObjectScopeInfo & Right)
```

AST · строки 30–30

```
30 Возвращает !(Left == Right)
```

<a id="sym-141922"></a>

## UE::ConcertInsightsVisualizer::GetTypeHash

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 31 · function

```
uint32 UE::ConcertInsightsVisualizer::GetTypeHash(const FObjectScopeInfo & Info)
```

AST · строки 31–31

```
31 Возвращает HashCombine(GetTypeHash(Info.ProtocolId), GetTypeHash(Info.ObjectPath))
```

<a id="sym-141923"></a>

## UE::ConcertInsightsVisualizer::FSequenceScopeInfo::FSequenceScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 39 · prototype

```
UE::ConcertInsightsVisualizer::FSequenceScopeInfo::FSequenceScopeInfo()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141924"></a>

## UE::ConcertInsightsVisualizer::FSequenceScopeInfo::FSequenceScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 40 · function

```
UE::ConcertInsightsVisualizer::FSequenceScopeInfo::FSequenceScopeInfo(FProtocolId ProtocolId,const FObjectPath & ObjectPath,FSequenceId SequenceId)
```

AST · строки 40–43

```
41 Инициализирует — : FObjectScopeInfo(ProtocolId, ObjectPath) , SequenceId(SequenceId)
43 Пустое тело функции.
```

<a id="sym-141925"></a>

## UE::ConcertInsightsVisualizer::FSequenceScopeInfo::MakeEndpointInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 45 · prototype

```
struct:FEndpointScopeInfo UE::ConcertInsightsVisualizer::FSequenceScopeInfo::MakeEndpointInfo(FEndpointId EndpointId) const
```

[Разбор связанной реализации](symbols-0142.md#sym-141936)

<a id="sym-141926"></a>

## UE::ConcertInsightsVisualizer::operator ==

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 47 · function

```
bool UE::ConcertInsightsVisualizer::operator ==(const FSequenceScopeInfo & Left,const FSequenceScopeInfo & Right)
```

AST · строки 47–47

```
47 Возвращает static_cast<const FObjectScopeInfo&>(Left) == static_cast<const FObjectScopeInfo&>(Right) && Left.SequenceId == Right.SequenceId
```

<a id="sym-141927"></a>

## UE::ConcertInsightsVisualizer::operator !=

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 48 · function

```
bool UE::ConcertInsightsVisualizer::operator !=(const FSequenceScopeInfo & Left,const FSequenceScopeInfo & Right)
```

AST · строки 48–48

```
48 Возвращает !(Left == Right)
```

<a id="sym-141928"></a>

## UE::ConcertInsightsVisualizer::GetTypeHash

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 49 · function

```
uint32 UE::ConcertInsightsVisualizer::GetTypeHash(const FSequenceScopeInfo & Info)
```

AST · строки 49–49

```
49 Возвращает HashCombine(GetTypeHash(Info.SequenceId), GetTypeHash(static_cast<const FObjectScopeInfo&>(Info)))
```

<a id="sym-141929"></a>

## UE::ConcertInsightsVisualizer::FEndpointScopeInfo::FEndpointScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 55 · prototype

```
UE::ConcertInsightsVisualizer::FEndpointScopeInfo::FEndpointScopeInfo()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-141930"></a>

## UE::ConcertInsightsVisualizer::FEndpointScopeInfo::FEndpointScopeInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 56 · function

```
UE::ConcertInsightsVisualizer::FEndpointScopeInfo::FEndpointScopeInfo(FProtocolId ProtocolId,const FObjectPath & ObjectPath,FSequenceId SequenceId,FEndpointId EndpointId)
```

AST · строки 56–59

```
57 Инициализирует — : FSequenceScopeInfo(ProtocolId, ObjectPath, SequenceId) , EndpointId(EndpointId)
59 Пустое тело функции.
```

<a id="sym-141931"></a>

## UE::ConcertInsightsVisualizer::FEndpointScopeInfo::ToString

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 63 · function

```
FString UE::ConcertInsightsVisualizer::FEndpointScopeInfo::ToString() const
```

AST · строки 63–63

```
63 Возвращает FString::Printf(TEXT("Protocol: %u, Object: %s, Sequence: %u, Endpoint: %llu"), ProtocolId, ObjectPath.GetData(), SequenceId, EndpointId)
```

<a id="sym-141932"></a>

## UE::ConcertInsightsVisualizer::operator ==

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 65 · function

```
bool UE::ConcertInsightsVisualizer::operator ==(const FEndpointScopeInfo & Left,const FEndpointScopeInfo & Right)
```

AST · строки 65–65

```
65 Возвращает static_cast<const FSequenceScopeInfo&>(Left) == static_cast<const FSequenceScopeInfo&>(Right) && Left.EndpointId == Right.EndpointId
```

<a id="sym-141933"></a>

## UE::ConcertInsightsVisualizer::operator !=

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 66 · function

```
bool UE::ConcertInsightsVisualizer::operator !=(const FEndpointScopeInfo & Left,const FEndpointScopeInfo & Right)
```

AST · строки 66–66

```
66 Возвращает !(Left == Right)
```

<a id="sym-141934"></a>

## UE::ConcertInsightsVisualizer::GetTypeHash

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 67 · function

```
uint32 UE::ConcertInsightsVisualizer::GetTypeHash(const FEndpointScopeInfo & Info)
```

AST · строки 67–67

```
67 Возвращает HashCombine(GetTypeHash(Info.EndpointId), GetTypeHash(static_cast<const FSequenceScopeInfo&>(Info)))
```

<a id="sym-141935"></a>

## UE::ConcertInsightsVisualizer::FObjectScopeInfo::MakeSequenceInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 71 · function

```
FSequenceScopeInfo UE::ConcertInsightsVisualizer::FObjectScopeInfo::MakeSequenceInfo(FSequenceId SequenceId) const
```

Границы Ctags · строки 71–74

```
73 Возвращает { ProtocolId, ObjectPath, SequenceId }
```

<a id="sym-141936"></a>

## UE::ConcertInsightsVisualizer::FSequenceScopeInfo::MakeEndpointInfo

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/ScopeInfos.h, строка 76 · function

```
FEndpointScopeInfo UE::ConcertInsightsVisualizer::FSequenceScopeInfo::MakeEndpointInfo(FEndpointId EndpointId) const
```

Границы Ctags · строки 76–79

```
78 Возвращает { ProtocolId, ObjectPath, SequenceId, EndpointId }
```

<a id="sym-141937"></a>

## UE::ConcertInsightsVisualizer::operator ==

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/SequenceEndpointPair.h, строка 16 · function

```
bool UE::ConcertInsightsVisualizer::operator ==(const FSequenceEndpointPair & Left,const FSequenceEndpointPair & Right)
```

AST · строки 16–16

```
16 Возвращает Left.SequenceId == Right.SequenceId && Left.EndpointId == Right.EndpointId
```

<a id="sym-141938"></a>

## UE::ConcertInsightsVisualizer::operator !=

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/SequenceEndpointPair.h, строка 17 · function

```
bool UE::ConcertInsightsVisualizer::operator !=(const FSequenceEndpointPair & Left,const FSequenceEndpointPair & Right)
```

AST · строки 17–17

```
17 Возвращает !(Left == Right)
```

<a id="sym-141939"></a>

## UE::ConcertInsightsVisualizer::GetTypeHash

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Trace/Types/SequenceEndpointPair.h, строка 18 · function

```
uint32 UE::ConcertInsightsVisualizer::GetTypeHash(const FSequenceEndpointPair & Pair)
```

Возвращает результат HashCombine с аргументами Pair.SequenceId, Pair.EndpointId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает HashCombine(Pair.SequenceId, Pair.EndpointId)
```

<a id="sym-141940"></a>

## UE::ConcertInsightsVisualizer::TimeSyncUtils::ConvertSourceToTargetTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Util/TimeSyncUtils.cpp, строка 10 · function

```
double UE::ConcertInsightsVisualizer::TimeSyncUtils::ConvertSourceToTargetTime(const FDateTime & TargetInitUtc,const FDateTime & SourceInitUtc,double TargetInitTime,double SourceInitTime,double SourceTime)
```

AST · строки 10–44

```
34 Объявляет — const FTimespan SourceToTarget_DeltaTimestamp = TargetInitUtc - SourceInitUtc;
37 Объявляет — const double SourceTimeRelativeToSourceInit = SourceTime - SourceInitTime;
39 Объявляет — const double TargetTimeRelativeToTimeInit = SourceTimeRelativeToSourceInit - SourceToTarget_DeltaTimestamp.GetTotalSeconds();
41 Объявляет — const double TargetTime = TargetInitTime + TargetTimeRelativeToTimeInit;
43 Возвращает TargetTime
```

<a id="sym-141941"></a>

## UE::ConcertInsightsVisualizer::TimeSyncUtils::ConvertSourceToTargetTime

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Private/Util/TimeSyncUtils.h, строка 33 · prototype

```
double UE::ConcertInsightsVisualizer::TimeSyncUtils::ConvertSourceToTargetTime(const FDateTime & TargetInitUtc,const FDateTime & SourceInitUtc,double TargetInitTime,double SourceInitTime,double SourceTime)
```

[Разбор связанной реализации](symbols-0142.md#sym-141940)

Комментарий исходника

```
Given a source and target timeline, converts SourceTime to the equivalent time in the target timeline.
Time is assumed to flow at the same pace (i.e. 1s in target timeline corresponds to 1s in source timeline).

Example: Suppose in the below scenario, every character is 1 second and "[" indicates time 0 in the local timeline.
Global	0123456789_
Target	[Init567x9]
Source	-[1Init6y8]
So this function answers: Given that event y occurs in source's timeline, we want to know the value of x in target's timeline.

Given the following input:
- TargetInitUtc	= 22/02/2024 12:00:01 (random time I choose)
- SourceInitUtc	= 22/02/2024 12:00:03 (because init event occured 2s after target's init event)
- TargetInitTime = 1 (see target graph time of I)
- SourceInitTime = 2 (see source graph time of I)
- SourceTime		= 7 (see source graph time of y)
This yields x = ConvertSourceToTargetTime(22/02/2024 12:00:02, 22/02/2024 12:00:04, 1, 2, 7) = 8

@param TargetInitUtc UTC time of target's init event in target timeline
@param SourceInitUtc UTC time of source's init event in source timeline
@param TargetInitTime When the target's init event occured in the target timeline (intended in absolute seconds)
@param SourceInitTime When the source's init event occured in the source timeline (intended in absolute seconds)
@param SourceTime The time to convert into the target timeline (intended in absolute seconds)
```

<a id="sym-141942"></a>

## UE::ConcertInsightsVisualizer::IConcertInsightsVisualizerModule::Get

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Public/IConcertInsightsVisualizerModule.h, строка 20 · function

```
IConcertInsightsVisualizerModule & UE::ConcertInsightsVisualizer::IConcertInsightsVisualizerModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FName ModuleName = "ConcertInsightsVisualizer";
23 Возвращает FModuleManager::LoadModuleChecked<IConcertInsightsVisualizerModule>(ModuleName)
```

<a id="sym-141943"></a>

## UE::ConcertInsightsVisualizer::IConcertInsightsVisualizerModule::IsAvailable

Plugins/Developer/Concert/ConcertInsights/ConcertInsightsVisualizer/Source/ConcertInsightsVisualizer/Public/IConcertInsightsVisualizerModule.h, строка 31 · function

```
bool UE::ConcertInsightsVisualizer::IConcertInsightsVisualizerModule::IsAvailable()
```

AST · строки 31–35

```
33 Объявляет — static const FName ModuleName = "ConcertInsightsVisualizer";
34 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-141944"></a>

## ConcertLoggerUtil::PayloadToString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 27 · function

```
FString ConcertLoggerUtil::PayloadToString(const FStructOnScope & InPayload)
```

AST · строки 27–37

```
29 Объявляет — FString Result;
30 Если (InPayload.GetStruct() && InPayload.GetStructMemory())
32   Вызывает check(InPayload.GetStruct()->IsA<UScriptStruct>())
33   Объявляет — UScriptStruct* InStruct = (UScriptStruct*)InPayload.GetStruct();
34   Вызывает InStruct->ExportText(Result, InPayload.GetStructMemory(), InPayload.GetStructMemory(), nullptr, PPF_None, nullptr)
36 Возвращает Result
```

<a id="sym-141945"></a>

## ConcertLoggerUtil::SerializedPayloadToString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 39 · function

```
FString ConcertLoggerUtil::SerializedPayloadToString(const FConcertSessionSerializedPayload & InPayload)
```

AST · строки 39–52

```
41 Объявляет — FStructOnScope TempPayload;
42 Если (InPayload.PayloadSize < 512 && InPayload.GetPayload(TempPayload))
44   Возвращает PayloadToString(TempPayload)
46 Иначе
46   Если (InPayload.PayloadSize >= 512)
48     Возвращает TEXT("Payload string disabled. Payload is too large!")
51 Возвращает FString()
```

<a id="sym-141946"></a>

## ConcertLoggerUtil::PopulateLogMessagePayload

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 54 · function

```
void ConcertLoggerUtil::PopulateLogMessagePayload(const FConcertSessionSerializedPayload & InPayload,FConcertLog & InOutLogMessage)
```

AST · строки 54–59

```
56 Записывает в InOutLogMessage.CustomPayloadTypename значение InPayload.PayloadTypeName
57 Записывает в InOutLogMessage.CustomPayloadUncompressedByteSize значение InPayload.PayloadSize
58 Записывает в InOutLogMessage.StringPayload значение SerializedPayloadToString(InPayload)
```

<a id="sym-141947"></a>

## ConcertLoggerUtil::PopulateLogMessage

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 61 · function

```
void ConcertLoggerUtil::PopulateLogMessage(const UScriptStruct * InMessageType,const void * InMessageData,const FGuid & InSourceEndpoint,const FGuid & InDestinationEndpoint,const FDateTime & InUtcNow,const EConcertLogMessageAction InMessageAction,FConcertLog & InOutLogMessage)
```

AST · строки 61–93

```
63 Вызывает checkf(InMessageType->IsChildOf(FConcertMessageData::StaticStruct()), TEXT("PopulateLogMessage can only be used with messages deriving from FConcertMessageData!"))
65 Объявляет — const FConcertMessageData* ConcertMessageData = (const FConcertMessageData*)InMessageData;
67 Записывает в InOutLogMessage.Frame значение GFrameCounter
68 Записывает в InOutLogMessage.MessageId значение ConcertMessageData->MessageId
69 Записывает в InOutLogMessage.MessageOrderIndex значение ConcertMessageData->MessageOrderIndex
70 Записывает в InOutLogMessage.ChannelId значение ConcertMessageData->ChannelId
71 Записывает в InOutLogMessage.Timestamp значение InUtcNow
72 Записывает в InOutLogMessage.MessageAction значение InMessageAction
73 Записывает в InOutLogMessage.MessageTypeName значение InMessageType->GetFName()
74 Записывает в InOutLogMessage.OriginEndpointId значение InSourceEndpoint
75 Записывает в InOutLogMessage.DestinationEndpointId значение InDestinationEndpoint
76 Записывает в InOutLogMessage.CustomPayloadUncompressedByteSize значение 0
78 Если (InMessageType->IsChildOf(FConcertSession_CustomEvent::StaticStruct()))
80   Объявляет — const FConcertSession_CustomEvent* ConcertCustomEventData = (const FConcertSession_CustomEvent*)InMessageData;
81   Записывает в InOutLogMessage.SerializedPayload значение ConcertCustomEventData->SerializedPayload
83 Иначе
83   Если (InMessageType->IsChildOf(FConcertSession_CustomRequest::StaticStruct()))
85     Объявляет — const FConcertSession_CustomRequest* ConcertCustomRequestData = (const FConcertSession_CustomRequest*)InMessageData;
86     Записывает в InOutLogMessage.SerializedPayload значение ConcertCustomRequestData->SerializedPayload
88   Иначе
88     Если (InMessageType->IsChildOf(FConcertSession_CustomResponse::StaticStruct()))
90       Объявляет — const FConcertSession_CustomResponse* ConcertCustomResponseData = (const FConcertSession_CustomResponse*)InMessageData;
91       Записывает в InOutLogMessage.SerializedPayload значение ConcertCustomResponseData->SerializedPayload
```

<a id="sym-141948"></a>

## ConcertLoggerUtil::BuildLogMessage

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 95 · function

```
FConcertLog ConcertLoggerUtil::BuildLogMessage(const UScriptStruct * InMessageType,const void * InMessageData,const FGuid & InSourceEndpoint,const FGuid & InDestinationEndpoint,const FDateTime & InUtcNow,const EConcertLogMessageAction InMessageAction)
```

AST · строки 95–100

```
97 Объявляет — FConcertLog LogMessage;
98 Вызывает PopulateLogMessage(InMessageType, InMessageData, InSourceEndpoint, InDestinationEndpoint, InUtcNow, InMessageAction, LogMessage)
99 Возвращает LogMessage
```

<a id="sym-141949"></a>

## ConcertLoggerUtil::MessageTypeToString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 102 · function

```
FString ConcertLoggerUtil::MessageTypeToString(const UScriptStruct * InMessageType,const void * InMessageData)
```

AST · строки 102–126

```
104 Объявляет — FString MessageTypeStr = InMessageType->GetName();
106 Если (InMessageData)
108   Если (InMessageType->IsChildOf(FConcertSession_CustomEvent::StaticStruct()))
110     Объявляет — const FConcertSession_CustomEvent* ConcertCustomEventData = (const FConcertSession_CustomEvent*)InMessageData;
111     Обновляет MessageTypeStr операцией += с FString::Printf(TEXT("(%s)"), *ConcertCustomEventData->SerializedPayload.PayloadTypeName.ToString())
113   Иначе
113     Если (InMessageType->IsChildOf(FConcertSession_CustomRequest::StaticStruct()))
115       Объявляет — const FConcertSession_CustomRequest* ConcertCustomRequestData = (const FConcertSession_CustomRequest*)InMessageData;
116       Обновляет MessageTypeStr операцией += с FString::Printf(TEXT("(%s)"), *ConcertCustomRequestData->SerializedPayload.PayloadTypeName.ToString())
118     Иначе
118       Если (InMessageType->IsChildOf(FConcertSession_CustomResponse::StaticStruct()))
120         Объявляет — const FConcertSession_CustomResponse* ConcertCustomResponseData = (const FConcertSession_CustomResponse*)InMessageData;
121         Обновляет MessageTypeStr операцией += с FString::Printf(TEXT("(%s)"), *ConcertCustomResponseData->SerializedPayload.PayloadTypeName.ToString())
125 Возвращает MessageTypeStr
```

<a id="sym-141950"></a>

## ConcertLoggerUtil::GetMessageTypeString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 128 · function

```
FString ConcertLoggerUtil::GetMessageTypeString(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 128–131

```
130 Возвращает MessageTypeToString(Message->GetMessageType(), Message->GetMessageTemplate())
```

<a id="sym-141951"></a>

## ConcertLoggerUtil::GetMessageTypeString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 133 · function

```
FString ConcertLoggerUtil::GetMessageTypeString(const FConcertMessageContext & ConcertContext)
```

Возвращает результат MessageTypeToString с аргументами ConcertContext.MessageType, ConcertContext.Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает MessageTypeToString(ConcertContext.MessageType, ConcertContext.Message)
```

<a id="sym-141952"></a>

## ConcertLoggerUtil::MessageToString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 138 · function

```
FString ConcertLoggerUtil::MessageToString(const FGuid & MessageId,const UScriptStruct * InMessageType,const void * InMessageData)
```

AST · строки 138–141

```
140 Возвращает FString::Printf(TEXT("'%s' (%s)"), *MessageId.ToString(), *MessageTypeToString(InMessageType, InMessageData))
```

<a id="sym-141953"></a>

## ConcertLoggerUtil::GetMessageString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 143 · function

```
FString ConcertLoggerUtil::GetMessageString(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 143–146

```
145 Возвращает MessageToString(Message->GetMessageId(), Message->GetMessageType(), Message->GetMessageTemplate())
```

<a id="sym-141954"></a>

## ConcertLoggerUtil::GetMessageString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 148 · function

```
FString ConcertLoggerUtil::GetMessageString(const FConcertMessageContext & ConcertContext)
```

Возвращает результат MessageToString с аргументами ConcertContext.Message->MessageId, ConcertContext.MessageType, ConcertContext.Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает MessageToString(ConcertContext.Message->MessageId, ConcertContext.MessageType, ConcertContext.Message)
```

<a id="sym-141955"></a>

## ConcertLoggerUtil::ReliableHandshakeStateToString

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 153 · function

```
const TCHAR * ConcertLoggerUtil::ReliableHandshakeStateToString(const EConcertReliableHandshakeState InState)
```

AST · строки 153–164

```
155 Выбор ветви — switch (InState)
157   Ветка EConcertReliableHandshakeState::Negotiate
158     Возвращает TEXT("negotiate")
159   Ветка EConcertReliableHandshakeState::Success
160     Возвращает TEXT("success")
161   Ветка default
162     Возвращает TEXT("")
```

<a id="sym-141956"></a>

## FActiveLoggers::FActiveLoggers

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 170 · function

```
FActiveLoggers::FActiveLoggers()
```

AST · строки 170–178

```
170 Инициализирует — : EnableLoggingCommand(TEXT("Concert.EnableLogging"), TEXT("Enable Additional Logging for Concert."), FConsoleCommandDelegate::CreateRaw(this, &FActiveLoggers::EnableLogging)), DisableLoggingCommand(TEXT("Concert.DisableLogging"), TEXT("Disable Additional Logging for Concert."), FConsoleCommandDelegate::CreateRaw(this, &FActiveLoggers::DisableLogging)), ChangeConcertVerbosityCommand(TEXT("Concert.SetLoggingLevel"), TEXT("Change the logging level for Concert loggers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FActiveLoggers::ChangeVerbosity))
177 Пустое тело функции.
```

<a id="sym-141957"></a>

## FActiveLoggers::EnableLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 181 · function

```
void FActiveLoggers::EnableLogging()
```

AST · строки 181–195

```
183 Перебор — for (TWeakPtr<FConcertLogger, ESPMode::ThreadSafe>& Logger : Loggers)
185   Если (TSharedPtr<FConcertLogger, ESPMode::ThreadSafe> LoggerPtr = Logger.Pin())
187     Если (!LoggerPtr->IsLogging())
189       Вызывает LoggerPtr->StartLogging()
194 Вызывает ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent().Broadcast(true)
```

<a id="sym-141958"></a>

## FActiveLoggers::DisableLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 198 · function

```
void FActiveLoggers::DisableLogging()
```

AST · строки 198–212

```
200 Перебор — for (TWeakPtr<FConcertLogger, ESPMode::ThreadSafe>& Logger : Loggers)
202   Если (TSharedPtr<FConcertLogger, ESPMode::ThreadSafe> LoggerPtr = Logger.Pin())
204     Если (LoggerPtr->IsLogging())
206       Вызывает LoggerPtr->StopLogging()
211 Вызывает ConcertTransportEvents::OnConcertTransportLoggingEnabledChangedEvent().Broadcast(false)
```

<a id="sym-141959"></a>

## FActiveLoggers::AreAllLoggersEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 214 · function

```
bool FActiveLoggers::AreAllLoggersEnabled() const
```

AST · строки 214–221

```
216 Возвращает Algo::AllOf(Loggers, [](const TWeakPtr<FConcertLogger, ESPMode::ThreadSafe>& Logger) { TSharedPtr<FConcertLogger, ESPMode::ThreadSafe> LoggerPtr = Logger.Pin(); return LoggerPtr.IsValid() && LoggerPtr->IsLogging(); })
```

<a id="sym-141960"></a>

## FActiveLoggers::AreAllLoggersEnabled::__anon98d11ff00102

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 217 · function

```
FActiveLoggers::AreAllLoggersEnabled::__anon98d11ff00102(const TWeakPtr<FConcertLogger, ESPMode::ThreadSafe>& Logger)
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — []
218 Объявляет — TSharedPtr<FConcertLogger, ESPMode::ThreadSafe> LoggerPtr = Logger.Pin();
219 Возвращает LoggerPtr.IsValid() && LoggerPtr->IsLogging()
```

<a id="sym-141961"></a>

## FActiveLoggers::ChangeVerbosity

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 223 · function

```
void FActiveLoggers::ChangeVerbosity(const TArray<FString> & Args)
```

AST · строки 223–247

```
225 Если ( Args.Num() < 1 )
227   Вызывает UE_LOGF(LogConcert, Log, "Usage: Concert.SetLoggingLevel VerbosityLevel")
228   Завершает вызов без значения
230 Ветка препроцессора — #if !NO_LOGGING
231   Если ( Args[0] == TEXT("VeryVerbose") )
233     Вызывает LogConcert.SetVerbosity(ELogVerbosity::VeryVerbose)
234     Вызывает LogConcertDebug.SetVerbosity(ELogVerbosity::VeryVerbose)
236   Иначе
236     Если (Args[0] == TEXT("Verbose") )
238       Вызывает LogConcert.SetVerbosity(ELogVerbosity::Verbose)
239       Вызывает LogConcertDebug.SetVerbosity(ELogVerbosity::Verbose)
241     Иначе
241       Если (Args[0] == TEXT("Default") )
243         Вызывает LogConcert.SetVerbosity(ELogVerbosity::Log)
244         Вызывает LogConcertDebug.SetVerbosity(ELogVerbosity::Log)
```

<a id="sym-141962"></a>

## GetActiveLoggers

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 262 · function

```
FActiveLoggers & GetActiveLoggers()
```

Границы Ctags · строки 262–266

```
264 Объявляет — static FActiveLoggers ActiveLoggers;
265 Возвращает ActiveLoggers
```

<a id="sym-141963"></a>

## ConcertTransportEvents::IsLoggingEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 270 · function

```
bool ConcertTransportEvents::IsLoggingEnabled()
```

AST · строки 270–273

```
272 Возвращает GetActiveLoggers().AreAllLoggersEnabled()
```

<a id="sym-141964"></a>

## ConcertTransportEvents::SetLoggingEnabled

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 275 · function

```
void ConcertTransportEvents::SetLoggingEnabled(bool bEnabled)
```

AST · строки 275–285

```
277 Если (bEnabled)
279   Вызывает GetActiveLoggers().EnableLogging()
281 Иначе
283   Вызывает GetActiveLoggers().DisableLogging()
```

<a id="sym-141965"></a>

## FConcertLogger::CreateLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 288 · function

```
IConcertTransportLoggerRef FConcertLogger::CreateLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

AST · строки 288–294

```
290 Объявляет — FActiveLoggers& ActiveLoggers = GetActiveLoggers();
291 Объявляет — TSharedPtr<FConcertLogger, ESPMode::ThreadSafe> SharedLogger = MakeShared<FConcertLogger, ESPMode::ThreadSafe>(InOwnerContext, MoveTemp(LogListenerFunc));
292 Вызывает ActiveLoggers.Loggers.Add(SharedLogger)
293 Возвращает SharedLogger.ToSharedRef()
```

<a id="sym-141966"></a>

## FConcertLogger::SetVerboseLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 297 · function

```
void FConcertLogger::SetVerboseLogging(bool bInState)
```

AST · строки 297–310

```
299 Объявляет — FActiveLoggers& ActiveLoggers = GetActiveLoggers();
300 Если (bInState)
302   Вызывает ActiveLoggers.EnableLogging()
303   Вызывает ActiveLoggers.ChangeVerbosity({TEXT("VeryVerbose")})
305 Иначе
307   Вызывает ActiveLoggers.DisableLogging()
308   Вызывает ActiveLoggers.ChangeVerbosity({TEXT("Default")})
```

<a id="sym-141967"></a>

## FConcertLogger::FConcertLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 312 · function

```
FConcertLogger::FConcertLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

AST · строки 312–316

```
313 Инициализирует — : bIsLogging(false) , OwnerContext(InOwnerContext) , LogListenerFunc(MoveTemp(LogListenerFunc))
316 Пустое тело функции.
```

<a id="sym-141968"></a>

## FConcertLogger::~FConcertLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 318 · function

```
FConcertLogger::~FConcertLogger()
```

Передаёт управление InternalStopLogging без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает InternalStopLogging()
```

<a id="sym-141969"></a>

## FConcertLogger::IsLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 323 · function

```
bool FConcertLogger::IsLogging() const
```

AST · строки 323–326

```
325 Возвращает bIsLogging
```

<a id="sym-141970"></a>

## FConcertLogger::StartLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 328 · function

```
void FConcertLogger::StartLogging()
```

AST · строки 328–332

```
330 Объявляет — FScopeLock CSVArchiveLock(&CSVArchiveCS);
331 Вызывает InternalStartLogging()
```

<a id="sym-141971"></a>

## FConcertLogger::StopLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 334 · function

```
void FConcertLogger::StopLogging()
```

AST · строки 334–338

```
336 Объявляет — FScopeLock CSVArchiveLock(&CSVArchiveCS);
337 Вызывает InternalStopLogging()
```

<a id="sym-141972"></a>

## FConcertLogger::FlushLog

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 340 · function

```
void FConcertLogger::FlushLog()
```

AST · строки 340–344

```
342 Объявляет — FScopeLock CSVArchiveLock(&CSVArchiveCS);
343 Вызывает InternalFlushLog()
```

<a id="sym-141973"></a>

## FConcertLogger::LogTimeOut

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 346 · function

```
void FConcertLogger::LogTimeOut(const TSharedRef<IConcertMessage> & Message,const FGuid & EndpointId,const FDateTime & UtcNow)
```

AST · строки 346–356

```
348 Вызывает UE_LOGF(LogConcertDebug, Warning, "%ls: Message %ls timed-out sending to '%ls'.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(Message), *EndpointId.ToString())
350 Если (!IsLogging())
352   Завершает вызов без значения
355 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(Message->GetMessageType(), Message->GetMessageTemplate(), Message->GetSenderId(), EndpointId, UtcNow, EConcertLogMessageAction::TimeOut))
```

<a id="sym-141974"></a>

## FConcertLogger::LogSendAck

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 358 · function

```
void FConcertLogger::LogSendAck(const FConcertAckData & AckData,const FGuid & DestEndpoint)
```

AST · строки 358–382

```
360 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Acknowledgement '%ls' sent to '%ls' for message '%ls'.", *OwnerContext.ToString(), *AckData.MessageId.ToString(), *DestEndpoint.ToString(), *AckData.SourceMessageId.ToString())
362 Если (!IsLogging())
364   Завершает вызов без значения
367 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, AckData.MessageId, AckData.MessageOrderIndex, AckData.ChannelId, FDateTime(AckData.AckSendTimeTicks), EConcertLogMessageAction::Send, FConcertAckData::StaticStruct()->GetFName(), AckData.ConcertEndpointId, DestEndpoint, NAME_None, 0 } )
```

<a id="sym-141975"></a>

## FConcertLogger::LogSendEndpointClosed

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 384 · function

```
void FConcertLogger::LogSendEndpointClosed(const FConcertEndpointClosedData & EndpointClosedData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

AST · строки 384–408

```
386 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Endpoint closure '%ls' sent to '%ls'.", *OwnerContext.ToString(), *EndpointClosedData.MessageId.ToString(), *DestEndpoint.ToString())
388 Если (!IsLogging())
390   Завершает вызов без значения
393 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, EndpointClosedData.MessageId, EndpointClosedData.MessageOrderIndex, EndpointClosedData.ChannelId, UtcNow, EConcertLogMessageAction::Send, FConcertEndpointClosedData::StaticStruct()->GetFName(), EndpointClosedData.ConcertEndpointId, DestEndpoint, NAME_None, 0 } )
```

<a id="sym-141976"></a>

## FConcertLogger::LogSendReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 410 · function

```
void FConcertLogger::LogSendReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

AST · строки 410–440

```
412 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Handshake sent to '%ls' (state: %ls, channel: %d, index: %d).", *OwnerContext.ToString(), *DestEndpoint.ToString(), ConcertLoggerUtil::ReliableHandshakeStateToString(ReliableHandshakeData.HandshakeState), ReliableHandshakeData.ReliableChannelId, ReliableHandshakeData.NextMessageIndex )
420 Если (!IsLogging())
422   Завершает вызов без значения
425 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, ReliableHandshakeData.MessageId, ReliableHandshakeData.MessageOrderIndex, ReliableHandshakeData.ChannelId, UtcNow, EConcertLogMessageAction::Send, FConcertReliableHandshakeData::StaticStruct()->GetFName(), ReliableHandshakeData.ConcertEndpointId, DestEndpoint, NAME_None, 0 } )
```

<a id="sym-141977"></a>

## FConcertLogger::LogReceiveReliableHandshake

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 442 · function

```
void FConcertLogger::LogReceiveReliableHandshake(const FConcertReliableHandshakeData & ReliableHandshakeData,const FGuid & DestEndpoint,const FDateTime & UtcNow)
```

AST · строки 442–472

```
444 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Handshake received from '%ls' (state: %ls, channel: %d, index: %d).", *OwnerContext.ToString(), *ReliableHandshakeData.ConcertEndpointId.ToString(), ConcertLoggerUtil::ReliableHandshakeStateToString(ReliableHandshakeData.HandshakeState), ReliableHandshakeData.ReliableChannelId, ReliableHandshakeData.NextMessageIndex )
452 Если (!IsLogging())
454   Завершает вызов без значения
457 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, ReliableHandshakeData.MessageId, ReliableHandshakeData.MessageOrderIndex, ReliableHandshakeData.ChannelId, UtcNow, EConcertLogMessageAction::Receive, FConcertReliableHandshakeData::StaticStruct()->GetFName(), ReliableHandshakeData.ConcertEndpointId, DestEndpoint, NAME_None, 0 } )
```

<a id="sym-141978"></a>

## FConcertLogger::LogPublish

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 474 · function

```
void FConcertLogger::LogPublish(const TSharedRef<IConcertMessage> & Message)
```

AST · строки 474–484

```
476 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls published.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(Message))
478 Если (!IsLogging())
480   Завершает вызов без значения
483 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(Message->GetMessageType(), Message->GetMessageTemplate(), Message->GetSenderId(), FGuid(), Message->GetCreationDate(), EConcertLogMessageAction::Publish))
```

<a id="sym-141979"></a>

## FConcertLogger::LogSend

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 486 · function

```
void FConcertLogger::LogSend(const TSharedRef<IConcertMessage> & Message,const FGuid & DestEndpoint)
```

AST · строки 486–496

```
488 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls sent to '%ls'.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(Message), *DestEndpoint.ToString())
490 Если (!IsLogging())
492   Завершает вызов без значения
495 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(Message->GetMessageType(), Message->GetMessageTemplate(), Message->GetSenderId(), DestEndpoint, Message->GetCreationDate(), EConcertLogMessageAction::Send))
```

<a id="sym-141980"></a>

## FConcertLogger::LogMessageReceived

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 498 · function

```
void FConcertLogger::LogMessageReceived(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 498–508

```
500 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls received from '%ls'.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext), *ConcertContext.SenderConcertEndpointId.ToString())
502 Если (!IsLogging())
504   Завершает вызов без значения
507 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Receive))
```

<a id="sym-141981"></a>

## FConcertLogger::LogMessageQueued

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 510 · function

```
void FConcertLogger::LogMessageQueued(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 510–520

```
512 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls queued.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext))
514 Если (!IsLogging())
516   Завершает вызов без значения
519 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Queue))
```

<a id="sym-141982"></a>

## FConcertLogger::LogMessageDiscarded

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 522 · function

```
void FConcertLogger::LogMessageDiscarded(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint,const EMessageDiscardedReason Reason)
```

AST · строки 522–549

```
524 Выбор ветви — switch (Reason)
526   Ветка EMessageDiscardedReason::NotRequired
527     Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls discarded. Message was not required.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext))
528     Выходит из ближайшего цикла или switch — break;
530   Ветка EMessageDiscardedReason::AlreadyProcessed
531     Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Message %ls discarded. Message was already processed.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext))
532     Выходит из ближайшего цикла или switch — break;
534   Ветка EMessageDiscardedReason::UnknownEndpoint
535     Вызывает UE_LOGF(LogConcertDebug, Warning, "%ls: Message %ls discarded. Unknown remote endpoint '%ls'.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext), *ConcertContext.Message->ConcertEndpointId.ToString())
536     Выходит из ближайшего цикла или switch — break;
538   Ветка default
539     Вызывает checkf(false, TEXT("Unknown EMessageDiscardedReason!"))
540     Выходит из ближайшего цикла или switch — break;
543 Если (!IsLogging())
545   Завершает вызов без значения
548 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, Reason == EMessageDiscardedReason::AlreadyProcessed ? EConcertLogMessageAction::Duplicate : EConcertLogMessageAction::Discard))
```

<a id="sym-141983"></a>

## FConcertLogger::LogProcessEvent

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 551 · function

```
void FConcertLogger::LogProcessEvent(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 551–561

```
553 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Event %ls processed.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext))
555 Если (!IsLogging())
557   Завершает вызов без значения
560 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Process))
```

<a id="sym-141984"></a>

## FConcertLogger::LogProcessRequest

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 563 · function

```
void FConcertLogger::LogProcessRequest(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 563–573

```
565 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Request %ls processed.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext))
567 Если (!IsLogging())
569   Завершает вызов без значения
572 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Process))
```

<a id="sym-141985"></a>

## FConcertLogger::LogProcessResponse

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 575 · function

```
void FConcertLogger::LogProcessResponse(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 575–586

```
577 Объявляет — const FConcertResponseData* ResponseMessage = ConcertContext.GetMessage<FConcertResponseData>();
578 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Response %ls processed for request '%ls'.", *OwnerContext.ToString(), *ConcertLoggerUtil::GetMessageString(ConcertContext), *ResponseMessage->RequestMessageId.ToString())
580 Если (!IsLogging())
582   Завершает вызов без значения
585 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Process))
```

<a id="sym-141986"></a>

## FConcertLogger::LogProcessAck

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 588 · function

```
void FConcertLogger::LogProcessAck(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 588–599

```
590 Объявляет — const FConcertAckData* AckMessage = ConcertContext.GetMessage<FConcertAckData>();
591 Вызывает UE_LOGF(LogConcertDebug, VeryVerbose, "%ls: Acknowledgement '%ls' processed for message '%ls'.", *OwnerContext.ToString(), *AckMessage->MessageId.ToString(), *AckMessage->SourceMessageId.ToString())
593 Если (!IsLogging())
595   Завершает вызов без значения
598 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::Process))
```

<a id="sym-141987"></a>

## FConcertLogger::LogRemoteEndpointDiscovery

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 601 · function

```
void FConcertLogger::LogRemoteEndpointDiscovery(const FConcertMessageContext & ConcertContext,const FGuid & DestEndpoint)
```

AST · строки 601–611

```
603 Вызывает UE_LOGF(LogConcertDebug, Display, "%ls: Remote endpoint '%ls' discovered.", *OwnerContext.ToString(), *ConcertContext.SenderConcertEndpointId.ToString())
605 Если (!IsLogging())
607   Завершает вызов без значения
610 Вызывает LogQueue.Enqueue(ConcertLoggerUtil::BuildLogMessage(ConcertContext.MessageType, ConcertContext.Message, ConcertContext.SenderConcertEndpointId, DestEndpoint, ConcertContext.UtcNow, EConcertLogMessageAction::EndpointDiscovery))
```

<a id="sym-141988"></a>

## FConcertLogger::LogRemoteEndpointTimeOut

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 613 · function

```
void FConcertLogger::LogRemoteEndpointTimeOut(const FGuid & EndpointId,const FDateTime & UtcNow)
```

AST · строки 613–637

```
615 Вызывает UE_LOGF(LogConcertDebug, Display, "%ls: Remote endpoint '%ls' timed-out.", *OwnerContext.ToString(), *EndpointId.ToString())
617 Если (!IsLogging())
619   Завершает вызов без значения
622 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, FGuid(), 0, FConcertMessageData::UnreliableChannelId, UtcNow, EConcertLogMessageAction::EndpointTimeOut, NAME_None, EndpointId, FGuid(), NAME_None, 0 } )
```

<a id="sym-141989"></a>

## FConcertLogger::LogRemoteEndpointClosure

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 639 · function

```
void FConcertLogger::LogRemoteEndpointClosure(const FGuid & EndpointId,const FDateTime & UtcNow)
```

AST · строки 639–663

```
641 Вызывает UE_LOGF(LogConcertDebug, Display, "%ls: Remote endpoint '%ls' closed by remote peer.", *OwnerContext.ToString(), *EndpointId.ToString())
643 Если (!IsLogging())
645   Завершает вызов без значения
648 Вызывает LogQueue.Enqueue(FConcertLog { GFrameCounter, FGuid(), 0, FConcertMessageData::UnreliableChannelId, UtcNow, EConcertLogMessageAction::EndpointClosure, NAME_None, EndpointId, FGuid(), NAME_None, 0 } )
```

<a id="sym-141990"></a>

## FConcertLogger::InternalStartLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 665 · function

```
void FConcertLogger::InternalStartLogging()
```

AST · строки 665–676

```
667 Объявляет — const FString CSVFilename = FPaths::ProjectLogDir() / TEXT("Concert") / FString::Printf(TEXT("%s-%s-%s.csv"), FApp::GetProjectName(), *OwnerContext.EndpointFriendlyName, *FDateTime::Now().ToString());
668 Записывает в CSVArchive значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*CSVFilename, EFileWrite::FILEWRITE_AllowRead))
669 Если (CSVArchive)
671   Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
672   Вызывает CSVArchive->Serialize(&UTF8BOM, UE_ARRAY_COUNT(UTF8BOM) * sizeof(UTF8CHAR))
674 Вызывает LogHeader()
675 Записывает в bIsLogging значение CSVArchive.IsValid()
```

<a id="sym-141991"></a>

## FConcertLogger::InternalStopLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 678 · function

```
void FConcertLogger::InternalStopLogging()
```

AST · строки 678–684

```
680 Вызывает InternalFlushLog()
682 Записывает в bIsLogging значение false
683 Вызывает CSVArchive.Reset()
```

<a id="sym-141992"></a>

## FConcertLogger::InternalFlushLog

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 686 · function

```
void FConcertLogger::InternalFlushLog()
```

AST · строки 686–709

```
688 Если (!IsLogging())
690   Завершает вызов без значения
693 Если (UE::IsSavingPackage() || IsGarbageCollecting())
696   Завершает вызов без значения
700 Объявляет — FConcertLog Log;
701 Цикл с условием — while (LogQueue.Dequeue(Log))
703   Вызывает LogEntry(Log)
705 Если (CSVArchive.IsValid())
707   Вызывает CSVArchive->Flush()
```

<a id="sym-141993"></a>

## FConcertLogger::LogHeader

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 711 · function

```
void FConcertLogger::LogHeader()
```

AST · строки 711–740

```
713 Объявляет — FString CSVHeader;
714 Цикл — for (TFieldIterator<const FProperty> PropertyIt(FConcertLog::StaticStruct(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); PropertyIt; ++PropertyIt)
716   Если (PropertyIt->HasAnyPropertyFlags(CPF_Transient))
718     Переходит к следующей итерации — continue;
721   Если (!CSVHeader.IsEmpty())
723     Обновляет CSVHeader операцией += с TEXT(",")
726   Объявляет — FString PropertyName = PropertyIt->GetName();
727   Вызывает PropertyName.ReplaceInline(TEXT("\""), TEXT("\"\""))
729   Обновляет CSVHeader операцией += с TEXT("\"")
730   Обновляет CSVHeader операцией += с PropertyName
731   Обновляет CSVHeader операцией += с TEXT("\"")
733 Обновляет CSVHeader операцией += с LINE_TERMINATOR
735 Если (CSVArchive.IsValid())
737   Объявляет — FTCHARToUTF8 CSVHeaderUTF8(*CSVHeader);
738   Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVHeaderUTF8.Get(), CSVHeaderUTF8.Length() * sizeof(UTF8CHAR))
```

<a id="sym-141994"></a>

## FConcertLogger::LogEntry

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.cpp, строка 742 · function

```
void FConcertLogger::LogEntry(FConcertLog & Log)
```

AST · строки 742–791

```
744 Вызывает SCOPED_CONCERT_TRACE(FConcertLogger_LogEntry)
745 Объявляет — static const FName MessageOrderIndexPropertyName = TEXT("MessageOrderIndex");
746 Объявляет — const bool bIsReliable = Log.ChannelId != FConcertMessageData::UnreliableChannelId;
749 Если (!Log.SerializedPayload.PayloadTypeName.IsNone())
751   Вызывает ConcertLoggerUtil::PopulateLogMessagePayload(Log.SerializedPayload, Log)
755 Вызывает LogListenerFunc(Log)
757 Объявляет — FString CSVRow;
758 Цикл — for (TFieldIterator<const FProperty> PropertyIt(FConcertLog::StaticStruct(), EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::IncludeInterfaces); PropertyIt; ++PropertyIt)
760   Если (PropertyIt->HasAnyPropertyFlags(CPF_Transient))
762     Переходит к следующей итерации — continue;
765   Если (!CSVRow.IsEmpty())
767     Обновляет CSVRow операцией += с TEXT(",")
771   Объявляет — const bool bExportValue = bIsReliable || PropertyIt->GetFName() != MessageOrderIndexPropertyName;
773   Объявляет — FString PropertyValue;
774   Если (bExportValue)
776     Вызывает PropertyIt->ExportTextItem_InContainer(PropertyValue, &Log, nullptr, nullptr, PPF_None)
778   Вызывает PropertyValue.ReplaceInline(TEXT("\""), TEXT("\"\""))
780   Обновляет CSVRow операцией += с TEXT("\"")
781   Обновляет CSVRow операцией += с PropertyValue
782   Обновляет CSVRow операцией += с TEXT("\"")
784 Обновляет CSVRow операцией += с LINE_TERMINATOR
786 Если (CSVArchive.IsValid())
788   Объявляет — FTCHARToUTF8 CSVRowUTF8(*CSVRow);
789   Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVRowUTF8.Get(), CSVRowUTF8.Length() * sizeof(UTF8CHAR))
```

<a id="sym-141995"></a>

## FConcertLogger::CreateLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 19 · prototype

```
IConcertTransportLoggerRef FConcertLogger::CreateLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

[Разбор связанной реализации](symbols-0142.md#sym-141965)

Комментарий исходника

```
Factory function for use with FConcertTransportLoggerFactory
```

<a id="sym-141996"></a>

## FConcertLogger::SetVerboseLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 22 · prototype

```
void FConcertLogger::SetVerboseLogging(bool bInState)
```

[Разбор связанной реализации](symbols-0142.md#sym-141966)

Комментарий исходника

```
Static function to enable / disable verbose logging.
```

<a id="sym-141997"></a>

## FConcertLogger::FConcertLogger

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 24 · prototype

```
FConcertLogger::FConcertLogger(const FConcertEndpointContext & InOwnerContext,FLogListener LogListenerFunc)
```

[Разбор связанной реализации](symbols-0142.md#sym-141967)

<a id="sym-141998"></a>

## FConcertLogger::IsLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 28 · prototype

```
bool FConcertLogger::IsLogging() const
```

[Разбор связанной реализации](symbols-0142.md#sym-141969)

Комментарий исходника

```
IConcertTransportLogger interface
```

<a id="sym-141999"></a>

## FConcertLogger::StartLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 29 · prototype

```
void FConcertLogger::StartLogging()
```

[Разбор связанной реализации](symbols-0142.md#sym-141970)

<a id="sym-142000"></a>

## FConcertLogger::StopLogging

Plugins/Developer/Concert/ConcertMain/Source/Concert/Private/ConcertLogger.h, строка 30 · prototype

```
void FConcertLogger::StopLogging()
```

[Разбор связанной реализации](symbols-0142.md#sym-141971)

