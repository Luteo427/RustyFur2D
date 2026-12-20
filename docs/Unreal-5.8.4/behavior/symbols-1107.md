# Записи 1106001–1107000

[По модулям](README.md) · [Предыдущий том](symbols-1106.md) · [Следующий том](symbols-1108.md)

<a id="sym-1106001"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070102

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 101 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070102
```

Лямбда AST · строки 101–104

```
100 Захват лямбды — [CacheStats = ZenStats.General]
102 Объявляет — int64 CacheTotal = CacheStats.Hits + CacheStats.Misses;
103 Возвращает CacheTotal == 0 ? LOCTEXT("CacheNoHitRateValue", "-") : FText::AsPercent(CacheStats.HitRatio, &SingleDecimalFormatting)
```

<a id="sym-1106002"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070202

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 121 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070202
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [bHaveStats, CacheHits = ZenStats.General.Hits]
122 Возвращает bHaveStats ? FText::AsNumber(CacheHits) : LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106003"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070302

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 140 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070302
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [bHaveStats, CacheMisses = ZenStats.General.Misses]
141 Возвращает bHaveStats ? FText::AsNumber(CacheMisses) : LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106004"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070402

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 159 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070402
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [bHaveStats, CacheWrites = ZenStats.General.Writes]
160 Возвращает bHaveStats ? FText::AsNumber(CacheWrites) : LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106005"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070502

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 178 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070502
```

Лямбда AST · строки 178–184

```
177 Захват лямбды — [bHaveStats, Requests = ZenStats.Request.Count]
179 Если (bHaveStats)
181   Возвращает FText::AsNumber(Requests)
183 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106006"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070602

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 201 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070602
```

Лямбда AST · строки 201–207

```
200 Захват лямбды — [bHaveStats, BadRequests = ZenStats.General.BadRequestCount]
202 Если (bHaveStats)
204   Возвращает FText::AsNumber(BadRequests)
206 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106007"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070702

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 266 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070702
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [EndpointStats]
266 Возвращает FText::FromString(EndpointStats.Name)
```

<a id="sym-1106008"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070802

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 273 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070802
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [EndpointStats]
273 Возвращает FText::AsPercent(EndpointStats.HitRatio, &SingleDecimalFormatting)
```

<a id="sym-1106009"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070902

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 281 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070902
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [DownloadedMB = EndpointStats.DownloadedMB]
282 Объявляет — uint64 DownloadedBytes = uint64(DownloadedMB*1024*1024);
283 Возвращает FText::AsMemory(DownloadedBytes, (DownloadedBytes > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC)
```

<a id="sym-1106010"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070a02

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 293 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070a02
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [UploadedMB = EndpointStats.UploadedMB]
294 Объявляет — uint64 UploadedBytes = uint64(UploadedMB*1024*1024);
295 Возвращает FText::AsMemory(UploadedBytes, (UploadedBytes > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC)
```

<a id="sym-1106011"></a>

## SZenCacheStatistics::GetGridPanel::__anon3f3986070b02

Source/Editor/StorageServerWidgets/Private/SZenCacheStatistics.cpp, строка 303 · function

```
SZenCacheStatistics::GetGridPanel::__anon3f3986070b02
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [EndpointStats]
303 Возвращает FText::FromString(EndpointStats.Url)
```

<a id="sym-1106012"></a>

## SZenCidStoreStatistics::Construct

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 16 · function

```
void SZenCidStoreStatistics::Construct(const FArguments & InArgs)
```

AST · строки 16–34

```
18 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
20 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
33 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenCidStoreStatistics::UpdateGridPanels))
```

<a id="sym-1106013"></a>

## SZenCidStoreStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 36 · function

```
EActiveTimerReturnType SZenCidStoreStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 36–46

```
38 Операция — (*GridSlot) [ GetGridPanel() ]
43 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
45 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1106014"></a>

## SZenCidStoreStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 48 · function

```
TSharedRef<SWidget> SZenCidStoreStatistics::GetGridPanel()
```

AST · строки 48–211

```
50 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
52 Объявляет — bool bHaveStats = false;
53 Объявляет — UE::Zen::FZenCacheStats ZenStats;
55 Если (TSharedPtr<UE::Zen::FZenServiceInstance> ServiceInstance = ZenServiceInstance.Get())
57   Если (ServiceInstance->GetCacheStats(ZenStats))
59     Записывает в bHaveStats значение true
63 Объявляет — int64 TotalHits = ZenStats.General.CidHits;
64 Объявляет — int64 TotalMisses = ZenStats.General.CidMisses;
65 Объявляет — int64 TotalWrites = ZenStats.General.CidWrites;
66 Объявляет — int64 Requests = ZenStats.General.CidHits + ZenStats.General.CidMisses + ZenStats.General.CidWrites;
68 Объявляет — const static FNumberFormattingOptions SingleDecimalFormatting = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
73 Объявляет — int32 Row = 0;
75 Объявляет — const float RowMargin = 0.0f;
76 Объявляет — const float TitleMargin = 10.0f;
77 Объявляет — const float ColumnMargin = 10.0f;
78 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
79 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
82 Операция — Panel->AddSlot(0, Row) .ColumnSpan(2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("CASCid", "Local Cid Store")) ]
92 Операция — Row++
94 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CidStoreHitRate", "Hit Rate")) ]
101 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalHits, TotalMisses] { if (bHaveStats && ((TotalHits+TotalMisses) > 0)) { double HitRate = static_cast<double>(TotalHits) / static_cast<double>(TotalHits + TotalMisses); return FText::AsPercent(HitRate, &SingleDecimalFormatting); } return LOCTEXT("UnavailableValue", "-"); }) ]
116 Операция — Row++
118 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CidStoreHitQuantity", "Hits")) ]
125 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalHits] { if (bHaveStats) { return FText::AsNumber(TotalHits); } return LOCTEXT("UnavailableValue", "-"); }) ]
139 Операция — Row++
141 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CidStoreMissQuantity", "Misses")) ]
148 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalMisses] { if (bHaveStats) { return FText::AsNumber(TotalMisses); } return LOCTEXT("UnavailableValue", "-"); }) ]
162 Операция — Row++
164 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("CidStoreWriteQuantity", "Writes")) ]
171 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalWrites] { if (bHaveStats) { return FText::AsNumber(TotalWrites); } return LOCTEXT("UnavailableValue", "-"); }) ]
185 Операция — Row++
187 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectRequests", "Requests")) ]
194 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, Requests] { if (bHaveStats) { return FText::AsNumber(Requests); } return LOCTEXT("UnavailableValue", "-"); }) ]
208 Операция — Row++
210 Возвращает Panel
```

<a id="sym-1106015"></a>

## SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00102

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 106 · function

```
SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00102
```

Лямбда AST · строки 106–113

```
105 Захват лямбды — [bHaveStats, TotalHits, TotalMisses]
107 Если (bHaveStats && ((TotalHits+TotalMisses) > 0))
109   Объявляет — double HitRate = static_cast<double>(TotalHits) / static_cast<double>(TotalHits + TotalMisses);
110   Возвращает FText::AsPercent(HitRate, &SingleDecimalFormatting)
112 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106016"></a>

## SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00202

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 130 · function

```
SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00202
```

Лямбда AST · строки 130–136

```
129 Захват лямбды — [bHaveStats, TotalHits]
131 Если (bHaveStats)
133   Возвращает FText::AsNumber(TotalHits)
135 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106017"></a>

## SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00302

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 153 · function

```
SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00302
```

Лямбда AST · строки 153–159

```
152 Захват лямбды — [bHaveStats, TotalMisses]
154 Если (bHaveStats)
156   Возвращает FText::AsNumber(TotalMisses)
158 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106018"></a>

## SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00402

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 176 · function

```
SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00402
```

Лямбда AST · строки 176–182

```
175 Захват лямбды — [bHaveStats, TotalWrites]
177 Если (bHaveStats)
179   Возвращает FText::AsNumber(TotalWrites)
181 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106019"></a>

## SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00502

Source/Editor/StorageServerWidgets/Private/SZenCidStoreStatistics.cpp, строка 199 · function

```
SZenCidStoreStatistics::GetGridPanel::__anonfb0a7af00502
```

Лямбда AST · строки 199–205

```
198 Захват лямбды — [bHaveStats, Requests]
200 Если (bHaveStats)
202   Возвращает FText::AsNumber(Requests)
204 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106020"></a>

## SZenStoreStausDialog::Construct

Source/Editor/StorageServerWidgets/Private/SZenDialogs.cpp, строка 21 · function

```
void SZenStoreStausDialog::Construct(const FArguments & InArgs)
```

AST · строки 21–72

```
23 Объявляет — TSharedPtr<UE::Zen::FServiceInstanceManager> ServiceInstanceManager = MakeShared<UE::Zen::FServiceInstanceManager>();
25 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) .VAlign(VAlign_Top) [ SNew(SZenServiceStatus) .ZenServiceInstance(ServiceInstanceManager.ToSharedRef(), &UE::Zen::FServiceInstanceManager::GetZenServiceInstance) ] // Stats panel + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 10.0f, 0.0f, 0.0f) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SZenCacheStatistics) .ZenServiceInstance(ServiceInstanceManager.ToSharedRef(), &UE::Zen::FServiceInstanceManager::GetZenServiceInstance) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SZenProjectStatistics) .ZenServiceInstance(ServiceInstanceManager.ToSharedRef(), &UE::Zen::FServiceInstanceManager::GetZenServiceInstance) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SZenCidStoreStatistics) .ZenServiceInstance(ServiceInstanceManager.ToSharedRef(), &UE::Zen::FServiceInstanceManager::GetZenServiceInstance) ] ] ]
```

<a id="sym-1106021"></a>

## SZenProjectStatistics::Construct

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 16 · function

```
void SZenProjectStatistics::Construct(const FArguments & InArgs)
```

AST · строки 16–34

```
18 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
20 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
33 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenProjectStatistics::UpdateGridPanels))
```

<a id="sym-1106022"></a>

## SZenProjectStatistics::UpdateGridPanels

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 36 · function

```
EActiveTimerReturnType SZenProjectStatistics::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 36–46

```
38 Операция — (*GridSlot) [ GetGridPanel() ]
43 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
45 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1106023"></a>

## SZenProjectStatistics::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 48 · function

```
TSharedRef<SWidget> SZenProjectStatistics::GetGridPanel()
```

AST · строки 48–233

```
50 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
52 Объявляет — bool bHaveStats = false;
53 Объявляет — UE::Zen::FZenProjectStats ZenStats;
55 Если (TSharedPtr<UE::Zen::FZenServiceInstance> ServiceInstance = ZenServiceInstance.Get())
57   Если (ServiceInstance->GetProjectStats(ZenStats))
59     Записывает в bHaveStats значение true
63 Объявляет — int64 TotalHits = ZenStats.General.Op.HitCount + ZenStats.General.Chunk.HitCount;
64 Объявляет — int64 TotalMisses = ZenStats.General.Op.MissCount + ZenStats.General.Chunk.MissCount;
65 Объявляет — int64 TotalWrites = ZenStats.General.Op.WriteCount + ZenStats.General.Chunk.WriteCount;
67 Объявляет — const static FNumberFormattingOptions SingleDecimalFormatting = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
72 Объявляет — int32 Row = 0;
74 Объявляет — const float RowMargin = 0.0f;
75 Объявляет — const float TitleMargin = 10.0f;
76 Объявляет — const float ColumnMargin = 10.0f;
77 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
78 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
81 Операция — Panel->AddSlot(0, Row) .ColumnSpan(2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("CAS", "Local Project Store")) ]
91 Операция — Row++
93 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectHitRate", "Hit Rate")) ]
100 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalHits, TotalMisses] { if (bHaveStats && ((TotalHits+TotalMisses) > 0)) { double HitRate = static_cast<double>(TotalHits) / static_cast<double>(TotalHits + TotalMisses); return FText::AsPercent(HitRate, &SingleDecimalFormatting); } return LOCTEXT("UnavailableValue", "-"); }) ]
115 Операция — Row++
117 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectHitQuantity", "Hits")) ]
124 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalHits] { if (bHaveStats) { return FText::AsNumber(TotalHits); } return LOCTEXT("UnavailableValue", "-"); }) ]
138 Операция — Row++
140 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectMissQuantity", "Misses")) ]
147 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalMisses] { if (bHaveStats) { return FText::AsNumber(TotalMisses); } return LOCTEXT("UnavailableValue", "-"); }) ]
161 Операция — Row++
163 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectWriteQuantity", "Writes")) ]
170 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, TotalWrites] { if (bHaveStats) { return FText::AsNumber(TotalWrites); } return LOCTEXT("UnavailableValue", "-"); }) ]
184 Операция — Row++
186 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectRequests", "Requests")) ]
193 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, Requests = ZenStats.General.RequestCount] { if (bHaveStats) { return FText::AsNumber(Requests); } return LOCTEXT("UnavailableValue", "-"); }) ]
207 Операция — Row++
209 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text(LOCTEXT("ProjectBadRequests", "Bad Requests")) ]
216 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([bHaveStats, BadRequests = ZenStats.General.BadRequestCount] { if (bHaveStats) { return FText::AsNumber(BadRequests); } return LOCTEXT("UnavailableValue", "-"); }) ]
230 Операция — Row++
232 Возвращает Panel
```

<a id="sym-1106024"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0102

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 105 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0102
```

Лямбда AST · строки 105–112

```
104 Захват лямбды — [bHaveStats, TotalHits, TotalMisses]
106 Если (bHaveStats && ((TotalHits+TotalMisses) > 0))
108   Объявляет — double HitRate = static_cast<double>(TotalHits) / static_cast<double>(TotalHits + TotalMisses);
109   Возвращает FText::AsPercent(HitRate, &SingleDecimalFormatting)
111 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106025"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0202

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 129 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0202
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [bHaveStats, TotalHits]
130 Если (bHaveStats)
132   Возвращает FText::AsNumber(TotalHits)
134 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106026"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0302

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 152 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0302
```

Лямбда AST · строки 152–158

```
151 Захват лямбды — [bHaveStats, TotalMisses]
153 Если (bHaveStats)
155   Возвращает FText::AsNumber(TotalMisses)
157 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106027"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0402

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 175 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0402
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [bHaveStats, TotalWrites]
176 Если (bHaveStats)
178   Возвращает FText::AsNumber(TotalWrites)
180 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106028"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0502

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 198 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0502
```

Лямбда AST · строки 198–204

```
197 Захват лямбды — [bHaveStats, Requests = ZenStats.General.RequestCount]
199 Если (bHaveStats)
201   Возвращает FText::AsNumber(Requests)
203 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106029"></a>

## SZenProjectStatistics::GetGridPanel::__anond58f8a8a0602

Source/Editor/StorageServerWidgets/Private/SZenProjectStatistics.cpp, строка 221 · function

```
SZenProjectStatistics::GetGridPanel::__anond58f8a8a0602
```

Лямбда AST · строки 221–227

```
220 Захват лямбды — [bHaveStats, BadRequests = ZenStats.General.BadRequestCount]
222 Если (bHaveStats)
224   Возвращает FText::AsNumber(BadRequests)
226 Возвращает LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106030"></a>

## SZenServiceStatus::Construct

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 19 · function

```
void SZenServiceStatus::Construct(const FArguments & InArgs)
```

AST · строки 19–38

```
21 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
23 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
36 Вызывает UpdateState(0.0, 0.0)
37 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SZenServiceStatus::UpdateState))
```

<a id="sym-1106031"></a>

## SZenServiceStatus::UpdateState

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 40 · function

```
EActiveTimerReturnType SZenServiceStatus::UpdateState(double InCurrentTime,float InDeltaTime)
```

AST · строки 40–69

```
42 Объявляет — uint32 LastStateIndex = ActiveStateIndex.load(std::memory_order_relaxed);
43 Объявляет — uint32 NextStateIndex = (LastStateIndex + 1)%NumState;
44 Объявляет — FState& NextState = State[NextStateIndex];
45 Записывает в NextState.bGotRunContext значение UE::Zen::TryGetLocalServiceRunContext(NextState.RunContext)
46 Записывает в NextState.Version значение UE::Zen::GetLocalServiceInstallVersion(false)
47 Если (NextState.bGotRunContext)
49   Записывает в NextState.bIsRunning значение UE::Zen::IsLocalServiceRunning(*NextState.RunContext.GetDataPath(), &NextState.LocalPort)
52 Записывает в NextState.GCStatus значение UE::Zen::FGCStatus{}
53 Записывает в NextState.bHaveStats значение false
54 Если (NextState.bIsRunning)
56   Если (TSharedPtr<UE::Zen::FZenServiceInstance> ServiceInstance = ZenServiceInstance.Get())
58     Вызывает ServiceInstance->GetGCStatus(NextState.GCStatus)
59     Если (ServiceInstance->GetCacheStats(NextState.ZenCacheStats) && ServiceInstance->GetProjectStats(NextState.ZenProjectStats))
61       Записывает в NextState.bHaveStats значение true
66 Вызывает ActiveStateIndex.compare_exchange_weak(LastStateIndex, NextStateIndex, std::memory_order_relaxed)
68 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1106032"></a>

## SZenServiceStatus::ExploreDataPath_OnClicked

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 71 · function

```
FReply SZenServiceStatus::ExploreDataPath_OnClicked()
```

AST · строки 71–81

```
73 Объявляет — const FState& CurrentState = GetCurrentState();
74 Если (CurrentState.bGotRunContext)
76   Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(CurrentState.RunContext.GetDataPath()));
77   Вызывает FPlatformProcess::ExploreFolder(*FullPath)
78   Возвращает FReply::Handled()
80 Возвращает FReply::Unhandled()
```

<a id="sym-1106033"></a>

## SZenServiceStatus::ExploreExecutablePath_OnClicked

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 83 · function

```
FReply SZenServiceStatus::ExploreExecutablePath_OnClicked()
```

AST · строки 83–93

```
85 Объявляет — const FState& CurrentState = GetCurrentState();
86 Если (CurrentState.bGotRunContext)
88   Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(FPaths::GetPath(CurrentState.RunContext.GetExecutable())));
89   Вызывает FPlatformProcess::ExploreFolder(*FullPath)
90   Возвращает FReply::Handled()
92 Возвращает FReply::Unhandled()
```

<a id="sym-1106034"></a>

## SZenServiceStatus::GetCurrentState

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 95 · function

```
const SZenServiceStatus::FState & SZenServiceStatus::GetCurrentState() const
```

Границы Ctags · строки 95–98

```
97 Возвращает State[ActiveStateIndex.load(std::memory_order_relaxed)]
```

<a id="sym-1106035"></a>

## SZenServiceStatus::GetGridPanel

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 100 · function

```
TSharedRef<SWidget> SZenServiceStatus::GetGridPanel()
```

AST · строки 100–421

```
102 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
104 Объявляет — const static FNumberFormattingOptions SingleDecimalFormatting = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
109 Объявляет — int32 Row = 0;
111 Объявляет — const float RowMargin = 0.0f;
112 Объявляет — const float ColumnMargin = 10.0f;
113 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
114 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
116 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_Status", "Status")) ]
125 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); FText ServiceStatus = LOCTEXT("ServiceStatus_NotInstalled", "Not installed"); if (CurrentState.bGotRunContext) { if (CurrentState.bIsRunning && (CurrentState.LocalPort != 0)) { ServiceStatus = LOCTEXT("ServiceStatus_Running", "Running"); } else { ServiceStatus = LOCTEXT("ServiceStatus_Stopped", "Stopped"); } } return ServiceStatus; }) ]
148 Операция — ++Row
150 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_Version", "Version")) ]
159 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); return FText::FromString(CurrentState.Version); }) ]
170 Операция — ++Row
172 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_Port", "Port")) ]
181 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.LocalPort == 0 ? LOCTEXT("ServiceStatus_NoPortValue", "-") : FText::AsNumber(CurrentState.LocalPort, &FNumberFormattingOptions::DefaultNoGrouping()); }) ]
192 Операция — ++Row
194 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_Browse", "Browse")) ]
203 Операция — Panel->AddSlot(1, Row) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(350) .Padding(FMargin(ColumnMargin, RowMargin)) .VAlign(VAlign_Bottom) [ SNew(SHyperlink) .Style(FAppStyle::Get(), TEXT("NavigationHyperlink")) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); FText BrowseText = LOCTEXT("ServiceStatus_NoBrowseValue", "-"); if (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0)) { BrowseText = FText::Format(LOCTEXT("ServiceStatus_BrowseLink", "http://localhost:{0}/dashboard/"), FText::AsNumber(CurrentState.LocalPort, &FNumberFormattingOptions::DefaultNoGrouping())); } return BrowseText; }) .OnNavigate_Lambda([this] { const FState& CurrentState = GetCurrentState(); if (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0)) { FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/"), CurrentState.LocalPort), nullptr, nullptr); } }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ServiceStatus_BrowseToolTip", "Browse the contents of zenserver in your web browser")) .IsEnabled_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0); }) .OnClicked_Lambda([this] { const FState& CurrentState = GetCurrentState(); if (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0)) { FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/"), CurrentState.LocalPort), nullptr, nullptr); return FReply::Handled(); } return FReply::Unhandled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.WebBrowser")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
266 Операция — ++Row
268 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_GCStatus", "GC Status")) ]
277 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.LocalPort == 0 ? LOCTEXT("ServiceStatus_NoGCStatusValue", "-") : FText::FromString(CurrentState.GCStatus.Description); }) ]
288 Операция — ++Row
290 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_DiskSpace", "Disk Space")) ]
299 Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); const uint64 TotalDiskSpace = uint64(CurrentState.ZenCacheStats.General.Size.Disk) + uint64(CurrentState.ZenProjectStats.General.Size.Disk) + uint64(CurrentState.ZenCacheStats.CID.Size.Total); return CurrentState.bHaveStats ? FText::AsMemory(TotalDiskSpace, (TotalDiskSpace > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC) : LOCTEXT("UnavailableValue", "-"); }) ]
311 Операция — ++Row
313 Операция — Panel->AddSlot(0, Row) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_DataPath", "Data path")) ]
323 Операция — Panel->AddSlot(1, Row) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(350) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.bGotRunContext ? FText::FromString(CurrentState.RunContext.GetDataPath()) : LOCTEXT("ServiceStatus_NoDataPathValue", "-"); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ExploreDataPathButtonToolTip", "Explore the Data Path")) .IsEnabled_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.bGotRunContext; }) .OnClicked(this, &SZenServiceStatus::ExploreDataPath_OnClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.FolderExplore")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
364 Операция — ++Row
366 Операция — Panel->AddSlot(0, Row) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ServiceStatus_ExecutablePath", "Executable path")) ]
376 Операция — Panel->AddSlot(1, Row) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() //.MaxWidth(350) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .Text_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.bGotRunContext ? FText::FromString(FPaths::GetPath(CurrentState.RunContext.GetExecutable())) : LOCTEXT("ServiceStatus_NoExecutablePathValue", "-"); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ExploreExecutablePathButtonToolTip", "Explore the Executable Path")) .IsEnabled_Lambda([this] { const FState& CurrentState = GetCurrentState(); return CurrentState.bGotRunContext; }) .OnClicked(this, &SZenServiceStatus::ExploreExecutablePath_OnClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Zen.FolderExplore")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
417 Операция — ++Row
420 Возвращает Panel
```

<a id="sym-1106036"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0102

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 130 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0102
```

Лямбда AST · строки 130–145

```
129 Захват лямбды — [this]
131 Объявляет — const FState& CurrentState = GetCurrentState();
132 Объявляет — FText ServiceStatus = LOCTEXT("ServiceStatus_NotInstalled", "Not installed");
133 Если (CurrentState.bGotRunContext)
135   Если (CurrentState.bIsRunning && (CurrentState.LocalPort != 0))
137     Записывает в ServiceStatus значение LOCTEXT("ServiceStatus_Running", "Running")
139   Иначе
141     Записывает в ServiceStatus значение LOCTEXT("ServiceStatus_Stopped", "Stopped")
144 Возвращает ServiceStatus
```

<a id="sym-1106037"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0202

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 164 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0202
```

Лямбда AST · строки 164–167

```
163 Захват лямбды — [this]
165 Объявляет — const FState& CurrentState = GetCurrentState();
166 Возвращает FText::FromString(CurrentState.Version)
```

<a id="sym-1106038"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0302

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 186 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0302
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [this]
187 Объявляет — const FState& CurrentState = GetCurrentState();
188 Возвращает CurrentState.LocalPort == 0 ? LOCTEXT("ServiceStatus_NoPortValue", "-") : FText::AsNumber(CurrentState.LocalPort, &FNumberFormattingOptions::DefaultNoGrouping())
```

<a id="sym-1106039"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0402

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 216 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0402
```

Лямбда AST · строки 216–225

```
215 Захват лямбды — [this]
217 Объявляет — const FState& CurrentState = GetCurrentState();
218 Объявляет — FText BrowseText = LOCTEXT("ServiceStatus_NoBrowseValue", "-");
219 Если (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0))
221   Записывает в BrowseText значение FText::Format(LOCTEXT("ServiceStatus_BrowseLink", "http://localhost:{0}/dashboard/"), FText::AsNumber(CurrentState.LocalPort, &FNumberFormattingOptions::DefaultNoGrouping()))
224 Возвращает BrowseText
```

<a id="sym-1106040"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0502

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 227 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0502
```

Лямбда AST · строки 227–233

```
226 Захват лямбды — [this]
228 Объявляет — const FState& CurrentState = GetCurrentState();
229 Если (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0))
231   Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/"), CurrentState.LocalPort), nullptr, nullptr)
```

<a id="sym-1106041"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0602

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 244 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0602
```

Лямбда AST · строки 244–247

```
243 Захват лямбды — [this]
245 Объявляет — const FState& CurrentState = GetCurrentState();
246 Возвращает CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0)
```

<a id="sym-1106042"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0702

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 249 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0702
```

Лямбда AST · строки 249–257

```
248 Захват лямбды — [this]
250 Объявляет — const FState& CurrentState = GetCurrentState();
251 Если (CurrentState.bGotRunContext && CurrentState.bIsRunning && (CurrentState.LocalPort != 0))
253   Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("http://localhost:%d/dashboard/"), CurrentState.LocalPort), nullptr, nullptr)
254   Возвращает FReply::Handled()
256 Возвращает FReply::Unhandled()
```

<a id="sym-1106043"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0802

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 282 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0802
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Объявляет — const FState& CurrentState = GetCurrentState();
284 Возвращает CurrentState.LocalPort == 0 ? LOCTEXT("ServiceStatus_NoGCStatusValue", "-") : FText::FromString(CurrentState.GCStatus.Description)
```

<a id="sym-1106044"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0902

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 304 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0902
```

Лямбда AST · строки 304–308

```
303 Захват лямбды — [this]
305 Объявляет — const FState& CurrentState = GetCurrentState();
306 Объявляет — const uint64 TotalDiskSpace = uint64(CurrentState.ZenCacheStats.General.Size.Disk) + uint64(CurrentState.ZenProjectStats.General.Size.Disk) + uint64(CurrentState.ZenCacheStats.CID.Size.Total);
307 Возвращает CurrentState.bHaveStats ? FText::AsMemory(TotalDiskSpace, (TotalDiskSpace > 1024) ? &SingleDecimalFormatting : nullptr, nullptr, EMemoryUnitStandard::IEC) : LOCTEXT("UnavailableValue", "-")
```

<a id="sym-1106045"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0a02

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 337 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0a02
```

Лямбда AST · строки 337–340

```
336 Захват лямбды — [this]
338 Объявляет — const FState& CurrentState = GetCurrentState();
339 Возвращает CurrentState.bGotRunContext ? FText::FromString(CurrentState.RunContext.GetDataPath()) : LOCTEXT("ServiceStatus_NoDataPathValue", "-")
```

<a id="sym-1106046"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0b02

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 351 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0b02
```

Лямбда AST · строки 351–354

```
350 Захват лямбды — [this]
352 Объявляет — const FState& CurrentState = GetCurrentState();
353 Возвращает CurrentState.bGotRunContext
```

<a id="sym-1106047"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0c02

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 390 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0c02
```

Лямбда AST · строки 390–393

```
389 Захват лямбды — [this]
391 Объявляет — const FState& CurrentState = GetCurrentState();
392 Возвращает CurrentState.bGotRunContext ? FText::FromString(FPaths::GetPath(CurrentState.RunContext.GetExecutable())) : LOCTEXT("ServiceStatus_NoExecutablePathValue", "-")
```

<a id="sym-1106048"></a>

## SZenServiceStatus::GetGridPanel::__anon3b00a35d0d02

Source/Editor/StorageServerWidgets/Private/SZenServiceStatus.cpp, строка 404 · function

```
SZenServiceStatus::GetGridPanel::__anon3b00a35d0d02
```

Лямбда AST · строки 404–407

```
403 Захват лямбды — [this]
405 Объявляет — const FState& CurrentState = GetCurrentState();
406 Возвращает CurrentState.bGotRunContext
```

<a id="sym-1106049"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogZenDashboardWorkpaces,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1106050"></a>

## __anon50a8a2aa0111::RunZenExe

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 29 · function

```
bool __anon50a8a2aa0111::RunZenExe(FString Cmd)
```

AST · строки 29–71

```
31 Объявляет — FString ZenExePath = UE::Zen::GetLocalInstallUtilityPath();
33 Объявляет — FMonitoredProcess ZenExeProcess(ZenExePath, Cmd, true);
34 Объявляет — bool bLaunched = ZenExeProcess.Launch();
35 Если (!bLaunched)
37   Вызывает UE_LOGF(LogZenDashboardWorkpaces, Warning, "Failed to launch zen utility: '%ls'.", *ZenExePath)
38   Возвращает false
41 Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
42 Цикл с условием — while (ZenExeProcess.Update())
44   Объявляет — double Duration = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
45   Если (Duration > 10.f)
47     Вызывает ZenExeProcess.Cancel(true)
48     Вызывает UE_LOGF(LogZenDashboardWorkpaces, Warning, "Cancelled launch of zen utility: '%ls %ls' due to timeout.", *ZenExePath, *Cmd)
50     Цикл с условием — while (ZenExeProcess.Update())
52       Записывает в Duration значение FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime)
53       Если (Duration > 15.f)
55         Вызывает UE_LOGF(LogZenDashboardWorkpaces, Warning, "Cancelled launch of zen utility: '%ls'. Failed waiting for termination.", *ZenExePath)
56         Выходит из ближайшего цикла или switch — break;
59       Вызывает FPlatformProcess::Sleep(0.2f)
62     Объявляет — FString OutputString = ZenExeProcess.GetFullOutputWithoutDelegate();
63     Вызывает UE_LOGF(LogZenDashboardWorkpaces, Warning, "Launch of zen utility: '%ls' failed. Output: '%ls'", *ZenExePath, *OutputString)
64     Возвращает false
67   Вызывает FPlatformProcess::Sleep(0.1f)
70 Возвращает true
```

<a id="sym-1106051"></a>

## SZenNewWorkspace::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 76 · function

```
SZenNewWorkspace::SLATE_BEGIN_ARGS(SZenNewWorkspace)
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-1106052"></a>

## SZenNewWorkspace::SLATE_EVENT

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 78 · prototype

```
SZenNewWorkspace::SLATE_EVENT(FOnClicked,OnCloseClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1106053"></a>

## SZenNewWorkspace::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 79 · function

```
SZenNewWorkspace::SLATE_END_ARGS()
```

Границы Ctags · строки 79–168

```
83 Записывает в OnCloseClicked значение InArgs._OnCloseClicked
85 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked(this, &SZenNewWorkspace::OnGoBack) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Back")) ] ] + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("NewWorkspacePath", "Workspace Path:")) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) .Padding(0, 0, 0, 3) [ SNew(SEditableTextBox) .Text(this, &SZenNewWorkspace::GetCurrentPath) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(6.f, 2.f)) .OnClicked(this, &SZenNewWorkspace::OnBrowseClick) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderOpen")) ] ] ] + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .Padding(0.f, 4.f) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SButton) .ContentPadding(FMargin(6.f, 2.f)) .OnClicked(this, &SZenNewWorkspace::OnGoBack) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Check")) .ColorAndOpacity(FStyleColors::AccentGreen) ] ] ]
```

<a id="sym-1106054"></a>

## SZenNewWorkspace::GetCurrentPath

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 171 · function

```
FText SZenNewWorkspace::GetCurrentPath() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FText::GetEmpty()
```

<a id="sym-1106055"></a>

## SZenNewWorkspace::OnGoBack

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 176 · function

```
FReply SZenNewWorkspace::OnGoBack() const
```

AST · строки 176–183

```
178 Если (OnCloseClicked.IsBound())
180   Вызывает OnCloseClicked.Execute()
182 Возвращает FReply::Handled()
```

<a id="sym-1106056"></a>

## SZenNewWorkspace::OnBrowseClick

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 185 · function

```
FReply SZenNewWorkspace::OnBrowseClick()
```

AST · строки 185–213

```
187 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
188 Если (DesktopPlatform)
190   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
191   Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
193   Объявляет — FString FolderName;
194   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, LOCTEXT("FolderDialogTitle", "Choose a directory").ToString(), "", FolderName );
201   Если (bFolderSelected)
203     Если (!FolderName.EndsWith(TEXT("/")))
205       Обновляет FolderName операцией += с TEXT("/")
208     Записывает в SelectedDir значение FolderName
212 Возвращает FReply::Handled()
```

<a id="sym-1106057"></a>

## SZenWorkspaceShareRow::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 222 · function

```
SZenWorkspaceShareRow::SLATE_BEGIN_ARGS(SZenWorkspaceShareRow)
```

AST · строки 222–223

```
223 Пустое тело функции.
```

<a id="sym-1106058"></a>

## SZenWorkspaceShareRow::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 224 · prototype

```
SZenWorkspaceShareRow::SLATE_ATTRIBUTE(UE::Zen::FZenWorkspaces::Workspace,WorkspaceInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1106059"></a>

## SZenWorkspaceShareRow::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 225 · prototype

```
SZenWorkspaceShareRow::SLATE_ATTRIBUTE(UE::Zen::FZenWorkspaces::Share,ShareInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1106060"></a>

## SZenWorkspaceShareRow::SLATE_END_ARGS

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 226 · function

```
SZenWorkspaceShareRow::SLATE_END_ARGS()
```

Границы Ctags · строки 226–330

```
230 Записывает в WorkspaceInfo значение InArgs._WorkspaceInfo.Get()
231 Записывает в ShareInfo значение InArgs._ShareInfo.Get()
233 Объявляет — const float RowMargin = 10.f;
234 Объявляет — const float ColumnMargin = 0.f;
235 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
237 Операция — this->ChildSlot [ SNew(SBorder) //.Padding(10.f, 10.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(2) [ SNew(SGridPanel) + SGridPanel::Slot(0, 0) [ SNew(SBox) [ SNew(STextBlock) .Font(TitleFont) .Margin(FMargin(RowMargin, ColumnMargin)) .ColorAndOpacity(FStyleColors::AccentWhite) .Text(LOCTEXT("SharesId", "ShareId")) ] ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Margin(FMargin(RowMargin, ColumnMargin)) .Text_Lambda([this]() { return FText::FromString(ShareInfo.Id); }) ] + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Margin(FMargin(RowMargin, ColumnMargin)) .Font(TitleFont) .ColorAndOpacity(FStyleColors::AccentWhite) .Text(LOCTEXT("SharePath", "Path")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Margin(FMargin(RowMargin, ColumnMargin)) .Text_Lambda([this]() { return FText::FromString(ShareInfo.Dir); }) ] + SGridPanel::Slot(0, 2) [ SNew(STextBlock) .Margin(FMargin(RowMargin, ColumnMargin)) .Font(TitleFont) .ColorAndOpacity(FStyleColors::AccentWhite) .Text(LOCTEXT("ShareAlias", "Alias")) ] + SGridPanel::Slot(1, 2) [ SNew(STextBlock) .Margin(FMargin(RowMargin, ColumnMargin)) .Text_Lambda([this]() { return FText::FromString(ShareInfo.Alias); }) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .OnClicked(this, &SZenWorkspaceShareRow::OnDeleteClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.XCircle")) .ColorAndOpacity(FStyleColors::AccentRed) ] ] ] ] ]
```

<a id="sym-1106061"></a>

## SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0202

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 267 · function

```
SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0202()
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [this]
268 Возвращает FText::FromString(ShareInfo.Id)
```

<a id="sym-1106062"></a>

## SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0302

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 286 · function

```
SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0302()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Возвращает FText::FromString(ShareInfo.Dir)
```

<a id="sym-1106063"></a>

## SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0402

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 305 · function

```
SZenWorkspaceShareRow::SLATE_END_ARGS::__anon50a8a2aa0402()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает FText::FromString(ShareInfo.Alias)
```

<a id="sym-1106064"></a>

## SZenWorkspaceShareRow::OnDeleteClicked

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 332 · function

```
FReply SZenWorkspaceShareRow::OnDeleteClicked()
```

AST · строки 332–343

```
334 Объявляет — TStringBuilder<128> ShareRemoveCommand;
335 Операция — ShareRemoveCommand << "workspace-share remove " << WorkspaceInfo.Id << " " << ShareInfo.Id
337 Если (RunZenExe(ShareRemoveCommand.ToString()))
339   Вызывает SetVisibility(EVisibility::Collapsed)
342 Возвращает FReply::Handled()
```

<a id="sym-1106065"></a>

## SZenWorkspaceRow::SLATE_BEGIN_ARGS

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 352 · function

```
SZenWorkspaceRow::SLATE_BEGIN_ARGS(SZenWorkspaceRow)
```

AST · строки 352–353

```
353 Пустое тело функции.
```

<a id="sym-1106066"></a>

## SZenWorkspaceRow::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 354 · prototype

```
SZenWorkspaceRow::SLATE_ATTRIBUTE(UE::Zen::FZenWorkspaces::Workspace,WorkspaceInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1106067"></a>

## SZenWorkspaceRow::SLATE_ATTRIBUTE

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 355 · function

```
SZenWorkspaceRow::SLATE_ATTRIBUTE(int32,IndexNumber)
```

Границы Ctags · строки 355–481

```
360 Записывает в WorkspaceInfo значение InArgs._WorkspaceInfo.Get()
361 Записывает в IndexNumber значение InArgs._IndexNumber.Get()
363 Объявляет — const float RowMargin = 0.f;
364 Объявляет — const float ColumnMargin = 10.f;
365 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
367 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Secondary")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SGridPanel) // base path row + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(FStyleColors::AccentWhite) .Font(TitleFont) .Text(LOCTEXT("ZenWorkspaces_Path", "Root dir")) ] + SGridPanel::Slot(1, 0) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { return FText::FromString(WorkspaceInfo.BaseDir); }) ] // id row + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(FStyleColors::AccentWhite) .Font(TitleFont) .Text(LOCTEXT("ZenWorkspaces_Id", "Id")) ] + SGridPanel::Slot(1, 1) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { return FText::FromString(WorkspaceInfo.Id); }) ] + SGridPanel::Slot(0, 2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .ColorAndOpacity(FStyleColors::AccentWhite) .Font(TitleFont) .Text(LOCTEXT("ZenWorkspaces_Dynamic", "Dynamic shares")) .ToolTipText(LOCTEXT("WorkspacesDynamic_Tooltip", "Does this workspace allow for creating shares using the /ws http endpoint")) ] + SGridPanel::Slot(1, 2) [ SNew(STextBlock) .Margin(FMargin(ColumnMargin, RowMargin)) .Text_Lambda([this] { FText DynamicStatus = LOCTEXT("WorkspaceStatus_Disabled", "Disabled"); if (WorkspaceInfo.bDynamicShare) { DynamicStatus = LOCTEXT("WorkspaceStatus_Enabled", "Enabled"); } return DynamicStatus; }) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 10.f, 0.f) [ SNew(SBox) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .OnClicked(this, &SZenWorkspaceRow::OnDeleteClicked) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Delete")) .ColorAndOpacity(FStyleColors::AccentRed) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 8.f) [ ConstructShareList() ] ] ] ]
```

<a id="sym-1106068"></a>

## SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0502

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 402 · function

```
SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0502
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Возвращает FText::FromString(WorkspaceInfo.BaseDir)
```

<a id="sym-1106069"></a>

## SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0602

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 421 · function

```
SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0602
```

Лямбда AST · строки 421–423

```
420 Захват лямбды — [this]
422 Возвращает FText::FromString(WorkspaceInfo.Id)
```

<a id="sym-1106070"></a>

## SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0702

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 440 · function

```
SZenWorkspaceRow::SLATE_ATTRIBUTE::__anon50a8a2aa0702
```

Лямбда AST · строки 440–448

```
439 Захват лямбды — [this]
441 Объявляет — FText DynamicStatus = LOCTEXT("WorkspaceStatus_Disabled", "Disabled");
442 Если (WorkspaceInfo.bDynamicShare)
444   Записывает в DynamicStatus значение LOCTEXT("WorkspaceStatus_Enabled", "Enabled")
447 Возвращает DynamicStatus
```

<a id="sym-1106071"></a>

## SZenWorkspaceRow::OnDeleteClicked

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 483 · function

```
FReply SZenWorkspaceRow::OnDeleteClicked()
```

AST · строки 483–502

```
485 Объявляет — TStringBuilder<128> WorkspaceRemoveCommand;
486 Операция — WorkspaceRemoveCommand << "workspace remove " << WorkspaceInfo.Id
488 Цикл — for (int Idx = 0; Idx < WorkspaceInfo.WorkspaceShares.Num(); ++Idx)
490   Объявляет — TStringBuilder<128> ShareRemoveCommand;
491   Операция — ShareRemoveCommand << "workspace-share remove " << WorkspaceInfo.Id << " " << WorkspaceInfo.WorkspaceShares[Idx].Id
493   Вызывает RunZenExe(ShareRemoveCommand.ToString())
496 Если (RunZenExe(WorkspaceRemoveCommand.ToString()))
498   Вызывает SetVisibility(EVisibility::Collapsed)
501 Возвращает FReply::Handled()
```

<a id="sym-1106072"></a>

## SZenWorkspaceRow::ConstructShareList

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 505 · function

```
TSharedRef<SWidget> SZenWorkspaceRow::ConstructShareList()
```

AST · строки 505–553

```
507 Объявляет — const float RowMargin = 0.f;
508 Объявляет — const float ColumnMargin = 10.f;
509 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
511 Объявляет — TSharedRef<SVerticalBox> Widget = SNew(SVerticalBox);
513 Если (WorkspaceInfo.WorkspaceShares.IsEmpty())
515   Возвращает Widget
518 Цикл — for (int32 Idx = 0; Idx < WorkspaceInfo.WorkspaceShares.Num(); ++Idx)
520   Операция — Widget->AddSlot() .AutoHeight() .Padding(0.f, 1.f) [ SNew(SZenWorkspaceShareRow) .WorkspaceInfo(WorkspaceInfo) .ShareInfo(WorkspaceInfo.WorkspaceShares[Idx]) ]
530 Объявляет — TSharedRef<SBorder> Result = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(TitleFont) .Margin(FMargin(RowMargin, ColumnMargin)) .ColorAndOpacity(FStyleColors::AccentWhite) .Text(LOCTEXT("Shares", "Shared folders:")) ] +SVerticalBox::Slot() [ Widget ] ];
552 Возвращает Result
```

<a id="sym-1106073"></a>

## SZenWorkspaces::Construct

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 561 · function

```
void SZenWorkspaces::Construct(const FArguments & InArgs)
```

AST · строки 561–631

```
563 Записывает в ZenServiceInstance значение InArgs._ZenServiceInstance
564 Записывает в UpdateFrequency значение InArgs._UpdateFrequency.Get()
566 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
568 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f) .HAlign(HAlign_Fill) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ZenWorkspacesExpand", "Workspaces")) .OnClicked(this, &SZenWorkspaces::ZenWorkspacesArea_Toggle) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SZenWorkspaces::ZenWorkspacesArea_Icon) .ColorAndOpacity(FStyleColors::White) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.f) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text(LOCTEXT("ZenWorkspaces", "Workspaces")) ] ] ] + SVerticalBox::Slot() .MaxHeight(400) .Padding(0.f, 8.f) [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) .Visibility(EVisibility::Collapsed) + SWidgetSwitcher::Slot() [ SAssignNew(WorkspaceArea, SVerticalBox) + SVerticalBox::Slot() .Expose(GridSlot) [ GetWorkspaceList() ] ] + SWidgetSwitcher::Slot() [ SNew(SZenNewWorkspace) .OnCloseClicked(this, &SZenWorkspaces::OnBackToMainWidget) ] ] ]
630 Вызывает UpdateWorkspaces(0, true)
```

<a id="sym-1106074"></a>

## SZenWorkspaces::GetWorkspaceList

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 633 · function

```
TSharedRef<SWidget> SZenWorkspaces::GetWorkspaceList()
```

AST · строки 633–655

```
635 Объявляет — TSharedPtr<SScrollBox> WorkspaceItems = SNew(SScrollBox);
637 Объявляет — const float RowMargin = 0.f;
638 Объявляет — const float ColumnMargin = 10.f;
639 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
641 Объявляет — int32 Idx = 1;
642 Перебор — for (UE::Zen::FZenWorkspaces::Workspace& Workspace : Workspaces.ZenWorkspaces)
644   Операция — WorkspaceItems->AddSlot() .Padding(16.f, 4.f) .VAlign(VAlign_Center) [ SNew(SZenWorkspaceRow) .WorkspaceInfo(Workspace) .IndexNumber(Idx++) ]
654 Возвращает WorkspaceItems.ToSharedRef()
```

<a id="sym-1106075"></a>

## SZenWorkspaces::ZenWorkspacesArea_Toggle

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 657 · function

```
FReply SZenWorkspaces::ZenWorkspacesArea_Toggle() const
```

AST · строки 657–672

```
659 Если (WidgetSwitcher)
661   Если (WidgetSwitcher->GetVisibility() == EVisibility::Visible)
663     Вызывает WidgetSwitcher->SetVisibility(EVisibility::Collapsed)
665   Иначе
667     Вызывает WidgetSwitcher->SetVisibility(EVisibility::Visible)
671 Возвращает FReply::Handled()
```

<a id="sym-1106076"></a>

## SZenWorkspaces::OnBackToMainWidget

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 674 · function

```
FReply SZenWorkspaces::OnBackToMainWidget()
```

AST · строки 674–678

```
676 Вызывает WidgetSwitcher->SetActiveWidgetIndex(0)
677 Возвращает FReply::Handled()
```

<a id="sym-1106077"></a>

## SZenWorkspaces::OnCreateNewWorkspaceClicked

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 680 · function

```
FReply SZenWorkspaces::OnCreateNewWorkspaceClicked()
```

AST · строки 680–684

```
682 Вызывает WidgetSwitcher->SetActiveWidgetIndex(1)
683 Возвращает FReply::Handled()
```

<a id="sym-1106078"></a>

## SZenWorkspaces::ZenWorkspacesArea_Icon

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 686 · function

```
const FSlateBrush * SZenWorkspaces::ZenWorkspacesArea_Icon() const
```

AST · строки 686–691

```
688 Возвращает (WidgetSwitcher && WidgetSwitcher->GetVisibility() == EVisibility::Visible) ? FAppStyle::Get().GetBrush("Icons.ChevronDown") : FAppStyle::Get().GetBrush("Icons.ChevronRight")
```

<a id="sym-1106079"></a>

## SZenWorkspaces::UpdateWorkspaces

Source/Editor/StorageServerWidgets/Private/SZenWorkspaces.cpp, строка 693 · function

```
void SZenWorkspaces::UpdateWorkspaces(float InDeltaTime,bool bForce)
```

AST · строки 693–724

```
695 Объявляет — static double AccumulatedDeltaTime = 0.f;
697 Обновляет AccumulatedDeltaTime операцией += с InDeltaTime
698 Если (AccumulatedDeltaTime >= UpdateFrequency || bForce)
700   Записывает в AccumulatedDeltaTime значение 0.f
702   Объявляет — UE::Zen::FZenWorkspaces RecentWorkspaces;
703   Если (TSharedPtr<UE::Zen::FZenServiceInstance> ServiceInstance = ZenServiceInstance.Get())
705     Вызывает ServiceInstance->GetWorkspaces(RecentWorkspaces)
708   Если (RecentWorkspaces == Workspaces)
710     Завершает вызов без значения
713   Записывает в Workspaces значение RecentWorkspaces
714   Если (GridSlot)
716     Операция — (*GridSlot) [ GetWorkspaceList() ]
722   Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
```

<a id="sym-1106080"></a>

## UE::Zen::FServiceInstanceManager::GetZenServiceInstance

Source/Editor/StorageServerWidgets/Private/ZenServiceInstanceManager.cpp, строка 10 · function

```
TSharedPtr<FZenServiceInstance> UE::Zen::FServiceInstanceManager::GetZenServiceInstance() const
```

AST · строки 10–33

```
12 Объявляет — UE::Zen::FZenLocalServiceRunContext RunContext;
13 Если (UE::Zen::TryGetLocalServiceRunContext(RunContext))
15   Объявляет — uint16 LocalPort = 0;
16   Если (UE::Zen::IsLocalServiceRunning(*RunContext.GetDataPath(), &LocalPort) && (LocalPort != 0))
18     Если (LocalPort != CurrentPort)
20       Записывает в CurrentPort значение LocalPort
21       Объявляет — UE::Zen::FServiceSettings ServiceSettings;
22       Вызывает ServiceSettings.SettingsVariant.Emplace<UE::Zen::FServiceConnectSettings>()
23       Объявляет — UE::Zen::FServiceConnectSettings& ConnectExistingSettings = ServiceSettings.SettingsVariant.Get<UE::Zen::FServiceConnectSettings>();
24       Записывает в ConnectExistingSettings.HostName значение TEXT("localhost")
25       Записывает в ConnectExistingSettings.Port значение LocalPort
26       Записывает в CurrentInstance значение MakeShared<FZenServiceInstance>(MoveTemp(ServiceSettings))
29     Возвращает CurrentInstance
32 Возвращает nullptr
```

<a id="sym-1106081"></a>

## UAssetDefinition_StringTable::OpenAssets

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.cpp, строка 11 · function

```
EAssetCommandResult UAssetDefinition_StringTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 11–21

```
13 Объявляет — FStringTableEditorModule& StringTableEditorModule = FModuleManager::LoadModuleChecked<FStringTableEditorModule>("StringTableEditor");
15 Перебор — for (UStringTable* StringTable : OpenArgs.LoadObjects<UStringTable>())
17   Вызывает StringTableEditorModule.CreateStringTableEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, StringTable)
20 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1106082"></a>

## UAssetDefinition_StringTable::GetAssetDisplayName

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 18 · function

```
FText UAssetDefinition_StringTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_StringTable", "String Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_StringTable", "String Table")
```

<a id="sym-1106083"></a>

## UAssetDefinition_StringTable::GetAssetColor

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 19 · function

```
FLinearColor UAssetDefinition_StringTable::GetAssetColor() const
```

AST · строки 19–19

```
19 Возвращает FLinearColor(FColor(255, 196, 128))
```

<a id="sym-1106084"></a>

## UAssetDefinition_StringTable::GetAssetClass

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 20 · function

```
TSoftClassPtr<UObject> UAssetDefinition_StringTable::GetAssetClass() const
```

Возвращает результат UStringTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает UStringTable::StaticClass()
```

<a id="sym-1106085"></a>

## UAssetDefinition_StringTable::GetAssetCategories

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_StringTable::GetAssetCategories() const
```

AST · строки 21–25

```
23 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "StringTable", "Data Table"), ECategoryMenuType::Section) };
24 Возвращает Categories
```

<a id="sym-1106086"></a>

## UAssetDefinition_StringTable::CanLocalize

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 26 · function

```
FAssetSupportResponse UAssetDefinition_StringTable::CanLocalize(const FAssetData & InAsset) const
```

Возвращает результат FAssetSupportResponse::NotSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FAssetSupportResponse::NotSupported()
```

<a id="sym-1106087"></a>

## UAssetDefinition_StringTable::OpenAssets

Source/Editor/StringTableEditor/Private/AssetDefinition_StringTable.h, строка 30 · prototype

```
EAssetCommandResult UAssetDefinition_StringTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106081)

<a id="sym-1106088"></a>

## SStringTableEntryRow::Construct

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 40 · function

```
void SStringTableEntryRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,FStringTableEditor & InOwnerEditor,TSharedRef<FStringTableEditor::FCachedStringTableEntry> InCachedStringTableEntry)
```

AST · строки 40–46

```
42 Записывает в OwnerEditor значение &InOwnerEditor
43 Записывает в CachedStringTableEntry значение InCachedStringTableEntry
45 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-1106089"></a>

## SStringTableEntryRow::GenerateWidgetForColumn

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 48 · function

```
TSharedRef<SWidget> SStringTableEntryRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–105

```
50 Объявляет — TSharedPtr<SWidget> Return;
52 Если (ColumnName == FStringTableEditor::StringTableDummyColumnId)
54   Записывает в Return значение SNew(SBorder) .BorderImage(&FCoreStyle::Get().GetWidgetStyle<FHeaderRowStyle>("TableView.Header").BackgroundBrush)
57 Иначе
57   Если (ColumnName == FStringTableEditor::StringTableKeyColumnId)
59     Записывает в Return значение SNew(SBox) .Padding(4) [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(FText::FromString(CachedStringTableEntry->Key)) ]
67   Иначе
67     Если (ColumnName == FStringTableEditor::StringTableSourceStringColumnId)
69       Записывает в Return значение SNew(SBorder) .BorderImage(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageReadOnly) [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(CachedStringTableEntry->SourceString)) .ModiferKeyForNewLine(EModifierKey::Shift) .OnTextCommitted(this, &SStringTableEntryRow::OnSourceStringCommitted) ]
78     Иначе
78       Если (ColumnName == FStringTableEditor::StringTableDevNotesColumnId)
80         Записывает в Return значение SNew(SBorder) .BorderImage(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageReadOnly) [ SNew(SMultiLineEditableTextBox) .Text(FText::FromString(CachedStringTableEntry->DevNotes)) .ModiferKeyForNewLine(EModifierKey::Shift) .OnTextCommitted(this, &SStringTableEntryRow::OnDevNotesCommitted) ]
89       Иначе
89         Если (ColumnName == FStringTableEditor::StringTableDeleteColumnId)
91           Записывает в Return значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStringTableEntryRow::OnDeleteEntryClicked) .ToolTipText(LOCTEXT("DeleteEntryTooltip", "Delete this entry from the string table")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Cross")) ]
104 Возвращает Return.IsValid() ? Return.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1106090"></a>

## SStringTableEntryRow::OnSourceStringCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 108 · function

```
void SStringTableEntryRow::OnSourceStringCommitted(const FText & InText,ETextCommit::Type)
```

AST · строки 108–116

```
110 Объявляет — const FString NewSourceString = InText.ToString();
111 Если (!NewSourceString.IsEmpty() && !CachedStringTableEntry->SourceString.Equals(NewSourceString, ESearchCase::CaseSensitive))
113   Записывает в CachedStringTableEntry->SourceString значение NewSourceString
114   Вызывает OwnerEditor->SetEntry(CachedStringTableEntry->Key, CachedStringTableEntry->SourceString, CachedStringTableEntry->DevNotes)
```

<a id="sym-1106091"></a>

## SStringTableEntryRow::OnDevNotesCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 118 · function

```
void SStringTableEntryRow::OnDevNotesCommitted(const FText & InText,ETextCommit::Type)
```

AST · строки 118–126

```
120 Объявляет — const FString NewDevNotes = InText.ToString();
121 Если (!CachedStringTableEntry->DevNotes.Equals(NewDevNotes, ESearchCase::CaseSensitive))
123   Записывает в CachedStringTableEntry->DevNotes значение NewDevNotes
124   Вызывает OwnerEditor->SetEntry(CachedStringTableEntry->Key, CachedStringTableEntry->SourceString, CachedStringTableEntry->DevNotes)
```

<a id="sym-1106092"></a>

## SStringTableEntryRow::OnDeleteEntryClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 128 · function

```
FReply SStringTableEntryRow::OnDeleteEntryClicked()
```

AST · строки 128–132

```
130 Вызывает OwnerEditor->DeleteEntry(CachedStringTableEntry->Key)
131 Возвращает FReply::Handled()
```

<a id="sym-1106093"></a>

## FStringTableEditor::RegisterTabSpawners

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 138 · function

```
void FStringTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 138–147

```
140 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_StringTableEditor", "String Table Editor"))
142 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
144 Вызывает InTabManager->RegisterTabSpawner(StringTableTabId, FOnSpawnTab::CreateSP(this, &FStringTableEditor::SpawnTab_StringTable) ) .SetDisplayName(LOCTEXT("StringTableTab", "String Table")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-1106094"></a>

## FStringTableEditor::UnregisterTabSpawners

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 149 · function

```
void FStringTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 149–154

```
151 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
153 Вызывает InTabManager->UnregisterTabSpawner(StringTableTabId)
```

<a id="sym-1106095"></a>

## FStringTableEditor::~FStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 156 · function

```
FStringTableEditor::~FStringTableEditor()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-1106096"></a>

## FStringTableEditor::PostUndo

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 161 · function

```
void FStringTableEditor::PostUndo(bool bSuccess)
```

Передаёт управление HandleUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает HandleUndoRedo()
```

<a id="sym-1106097"></a>

## FStringTableEditor::PostRedo

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 166 · function

```
void FStringTableEditor::PostRedo(bool bSuccess)
```

Передаёт управление HandleUndoRedo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает HandleUndoRedo()
```

<a id="sym-1106098"></a>

## FStringTableEditor::HandleUndoRedo

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 171 · function

```
void FStringTableEditor::HandleUndoRedo()
```

AST · строки 171–178

```
173 Объявляет — const UStringTable* StringTable = GetStringTable();
174 Если (StringTable)
176   Вызывает HandlePostChange()
```

<a id="sym-1106099"></a>

## FStringTableEditor::GetStringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 180 · function

```
const UStringTable * FStringTableEditor::GetStringTable() const
```

AST · строки 180–183

```
182 Возвращает Cast<const UStringTable>(GetEditingObject())
```

<a id="sym-1106100"></a>

## FStringTableEditor::RefreshStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 185 · function

```
void FStringTableEditor::RefreshStringTableEditor(const FString & NewSelection)
```

Передаёт управление HandlePostChange с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает HandlePostChange(NewSelection)
```

<a id="sym-1106101"></a>

## FStringTableEditor::HandlePostChange

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 190 · function

```
void FStringTableEditor::HandlePostChange(const FString & NewSelection)
```

AST · строки 190–205

```
193 Объявляет — FString CachedSelection = NewSelection;
194 Если (CachedSelection.IsEmpty())
196   Объявляет — TArray<TSharedPtr<FCachedStringTableEntry>> SelectedEntries;
197   Вызывает StringTableEntriesListView->GetSelectedItems(SelectedEntries)
198   Если (SelectedEntries.Num() == 1)
200     Записывает в CachedSelection значение SelectedEntries[0]->Key
204 Вызывает RefreshCachedStringTable(CachedSelection)
```

<a id="sym-1106102"></a>

## FStringTableEditor::InitStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 207 · function

```
void FStringTableEditor::InitStringTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStringTable * StringTable)
```

AST · строки 207–233

```
209 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_StringTableEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(StringTableTabId, ETabState::OpenedTab) ) );
221 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
222 Объявляет — const bool bCreateDefaultToolbar = true;
223 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, FStringTableEditorModule::StringTableEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, StringTable)
225 Объявляет — FStringTableEditorModule& StringTableEditorModule = FModuleManager::LoadModuleChecked<FStringTableEditorModule>("StringTableEditor");
226 Вызывает AddMenuExtender(StringTableEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
227 Вызывает AddToolbarExtender(StringTableEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
229 Вызывает RegenerateMenusAndToolbars()
232 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-1106103"></a>

## FStringTableEditor::GetToolkitFName

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 235 · function

```
FName FStringTableEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "StringTableEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FName("StringTableEditor")
```

<a id="sym-1106104"></a>

## FStringTableEditor::GetBaseToolkitName

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 240 · function

```
FText FStringTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "String Table Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает LOCTEXT("AppLabel", "String Table Editor")
```

<a id="sym-1106105"></a>

## FStringTableEditor::GetWorldCentricTabPrefix

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 245 · function

```
FString FStringTableEditor::GetWorldCentricTabPrefix() const
```

AST · строки 245–248

```
247 Возвращает LOCTEXT("WorldCentricTabPrefix", "StringTable ").ToString()
```

<a id="sym-1106106"></a>

## FStringTableEditor::GetWorldCentricTabColorScale

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 250 · function

```
FLinearColor FStringTableEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.2f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает FLinearColor(0.0f, 0.0f, 0.2f, 0.5f)
```

<a id="sym-1106107"></a>

## FStringTableEditor::SpawnTab_StringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 255 · function

```
TSharedRef<SDockTab> FStringTableEditor::SpawnTab_StringTable(const FSpawnTabArgs & Args)
```

AST с фрагментами · строки 255–477

```
257 Вызывает check(Args.GetTabId().TabType == StringTableTabId)
259 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
260 Записывает в CommandList значение MakeShareable(new FUICommandList)
261 Вызывает CommandList->MapAction( GenericCommands.Delete, FExecuteAction::CreateSP(this, &FStringTableEditor::ExecuteDelete), FCanExecuteAction::CreateSP(this, &FStringTableEditor::CanExecuteDelete))
266 Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
269 Если (StringTable)
271   Вызывает StringTable->SetFlags(RF_Transactional)
274 Записывает в EntryTextFilter значение MakeShareable(new FEntryTextFilter(FEntryTextFilter::FItemToStringArray::CreateLambda([](const TSharedPtr<FCachedStringTableEntry>& InItem, OUT TArray< FString >& StringArray) { StringArray.Add(InItem->Key); StringArray.Add(InItem->SourceString); StringArray.Add(InItem->DevNotes); })))
280 Объявляет — TSharedRef<SDockTab> StringTableTab = SNew(SDockTab) .Label(LOCTEXT("StringTableTitle", "String Table")) .TabColorScale(GetTabColorScale()) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NamespaceLabel", "Namespace:")) ] +SHorizontalBox::Slot() .Padding(2) .VAlign(VAlign_Center) [ SAssignNew(NamespaceEditableTextBox, SEditableTextBox) .Text(this, &FStringTableEditor::GetNamespace) .OnTextChanged(this, &FStringTableEditor::OnNamespaceChanged) .OnTextCommitted(this, &FStringTableEditor::OnNamespaceCommitted) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ImportFromCSVLabel", "Import from CSV")) .OnClicked(this, &FStringTableEditor::OnImportFromCSVClicked) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ExportToCSVLabel", "Export to CSV")) .OnClicked(this, &FStringTableEditor::OnExportToCSVClicked) .ButtonStyle(FAppStyle::Get(), "FlatButton.Default") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 4, 0, 4) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &FStringTableEditor::OnFilterTextChanged) ] ] +SVerticalBox::Slot() [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(StringTableEntriesListView, SListView<TSharedPtr<FCachedStringTableEntry>>) .ListItemsSource(&CachedStringTableEntries) .OnGenerateRow(this, &FStringTableEditor::OnGenerateStringTableEntryRow) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &FStringTableEditor::OnConstructContextMenu) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(StringTableDummyColumnId) .DefaultLabel(FText::GetEmpty()) .FixedWidth(20) +SHeaderRow::Column(StringTableKeyColumnId) .DefaultLabel(LOCTEXT("KeyColumnLabel", "Key")) .FillWidth(0.2f) +SHeaderRow::Column(StringTableSourceStringColumnId) .DefaultLabel(LOCTEXT("SourceStringColumnLabel", "Source String")) .FillWidth(1.0f) +SHeaderRow::Column(StringTableDevNotesColumnId) .DefaultLabel(LOCTEXT("DevNotesColumnLabel", "Developer Notes")) .ToolTipText(LOCTEXT("DenNotesColumnLabelToolTip", "Notes to give translators additional context that will aid them in translating the source string (details on format parameters, homograph disambiguation, tone, etc)")) .FillWidth(0.5f) +SHeaderRow::Column(StringTableDeleteColumnId) .DefaultLabel(FText::GetEmpty()) .FixedWidth(28) ) ] ] +SVerticalBox::Slot() .Padding(0, 4, 0, 0) .AutoHeight() [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("KeyLabel", "Key:")) ] +SHorizontalBox::Slot() .FillWidth(0.2f) .Padding(2) .VAlign(VAlign_Center) [ SAssignNew(KeyEditableTextBox, SEditableTextBox) .OnTextChanged(this, &FStringTableEditor::OnKeyChanged) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SourceStringLabel", "Source String:")) ] +SHorizontalBox::Slot() .Padding(2) .VAlign(VAlign_Center) [ SAssignNew(SourceStringEditableTextBox, SMultiLineEditableTextBox) .ModiferKeyForNewLine(EModifierKey::Shift) .OnTextCommitted(this, &FStringTableEditor::OnSourceStringCommitted) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DevNotesLabel", "Dev Notes:")) ] +SHorizontalBox::Slot() .Padding(2) .VAlign(VAlign_Center) [ SAssignNew(DevNotesEditableTextBox, SMultiLineEditableTextBox) .ModiferKeyForNewLine(EModifierKey::Shift) .OnTextCommitted(this, &FStringTableEditor::OnSourceStringCommitted) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("AddLabel", "Add")) .OnClicked(this, &FStringTableEditor::OnAddClicked) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) ] ] ] ];
474 Вызывает RefreshCachedStringTable()
476 Возвращает StringTableTab
```

<a id="sym-1106108"></a>

## FStringTableEditor::SpawnTab_StringTable::__anonac56da910102

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 274 · function

```
FStringTableEditor::SpawnTab_StringTable::__anonac56da910102(const TSharedPtr<FCachedStringTableEntry>& InItem, OUT TArray< FString >& StringArray)
```

Лямбда AST · строки 274–278

```
274 Захват лямбды — []
275 Вызывает StringArray.Add(InItem->Key)
276 Вызывает StringArray.Add(InItem->SourceString)
277 Вызывает StringArray.Add(InItem->DevNotes)
```

<a id="sym-1106109"></a>

## FStringTableEditor::OnConstructContextMenu

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 479 · function

```
TSharedPtr<SWidget> FStringTableEditor::OnConstructContextMenu()
```

AST · строки 479–491

```
481 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
482 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
484 Вызывает MenuBuilder.BeginSection("EditOperations", LOCTEXT("StringTableEditOperationsLabel", "Edit"))
486 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
488 Вызывает MenuBuilder.EndSection()
490 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1106110"></a>

## FStringTableEditor::OnGenerateStringTableEntryRow

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 493 · function

```
TSharedRef<ITableRow> FStringTableEditor::OnGenerateStringTableEntryRow(TSharedPtr<FCachedStringTableEntry> CachedStringTableEntry,const TSharedRef<STableViewBase> & Table)
```

AST · строки 493–496

```
495 Возвращает SNew(SStringTableEntryRow, Table, *this, CachedStringTableEntry.ToSharedRef())
```

<a id="sym-1106111"></a>

## FStringTableEditor::RefreshCachedStringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 498 · function

```
void FStringTableEditor::RefreshCachedStringTable(const FString & InCachedSelection)
```

AST · строки 498–546

```
500 Вызывает CachedStringTableEntries.Reset()
502 Объявляет — TSharedPtr<FCachedStringTableEntry> SelectedStringTableEntry;
504 Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
505 Если (StringTable)
507   Вызывает StringTable->GetStringTable()->EnumerateSourceStrings([&](const FString& InKey, const FString& InSourceString, const FString& InDevNotes) { TSharedRef<FCachedStringTableEntry> NewStringTableEntry = MakeShared<FCachedStringTableEntry>(InKey, InSourceString, InDevNotes); if (EntryTextFilter->PassesFilter(NewStringTableEntry)) { CachedStringTableEntries.Add(NewStringTableEntry); } if (InCachedSelection.Equals(InKey, ESearchCase::CaseSensitive)) { SelectedStringTableEntry = NewStringTableEntry; } return true; // continue enumeration })
525 Вызывает CachedStringTableEntries.Sort([](const TSharedPtr<FCachedStringTableEntry>& InEntryOne, const TSharedPtr<FCachedStringTableEntry>& InEntryTwo) { return InEntryOne->Key < InEntryTwo->Key; })
530 Вызывает StringTableEntriesListView->RequestListRefresh()
532 Если (!SelectedStringTableEntry.IsValid() && CachedStringTableEntries.Num() > 0)
534   Записывает в SelectedStringTableEntry значение CachedStringTableEntries[0]
537 Если (SelectedStringTableEntry.IsValid())
539   Вызывает StringTableEntriesListView->SetSelection(SelectedStringTableEntry)
540   Вызывает StringTableEntriesListView->RequestScrollIntoView(SelectedStringTableEntry)
542 Иначе
544   Вызывает StringTableEntriesListView->ClearSelection()
```

<a id="sym-1106112"></a>

## FStringTableEditor::RefreshCachedStringTable::__anonac56da910202

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 508 · function

```
FStringTableEditor::RefreshCachedStringTable::__anonac56da910202(const FString& InKey, const FString& InSourceString, const FString& InDevNotes)
```

Лямбда AST · строки 508–522

```
507 Захват лямбды — [&]
509 Объявляет — TSharedRef<FCachedStringTableEntry> NewStringTableEntry = MakeShared<FCachedStringTableEntry>(InKey, InSourceString, InDevNotes);
511 Если (EntryTextFilter->PassesFilter(NewStringTableEntry))
513   Вызывает CachedStringTableEntries.Add(NewStringTableEntry)
516 Если (InCachedSelection.Equals(InKey, ESearchCase::CaseSensitive))
518   Записывает в SelectedStringTableEntry значение NewStringTableEntry
521 Возвращает true
```

<a id="sym-1106113"></a>

## FStringTableEditor::RefreshCachedStringTable::__anonac56da910302

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 526 · function

```
FStringTableEditor::RefreshCachedStringTable::__anonac56da910302(const TSharedPtr<FCachedStringTableEntry>& InEntryOne, const TSharedPtr<FCachedStringTableEntry>& InEntryTwo)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — []
527 Возвращает InEntryOne->Key < InEntryTwo->Key
```

<a id="sym-1106114"></a>

## FStringTableEditor::GetNamespace

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 548 · function

```
FText FStringTableEditor::GetNamespace() const
```

AST · строки 548–556

```
550 Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
551 Если (StringTable)
553   Возвращает FText::FromString(StringTable->GetStringTable()->GetNamespace())
555 Возвращает FText::GetEmpty()
```

<a id="sym-1106115"></a>

## FStringTableEditor::OnNamespaceChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 558 · function

```
void FStringTableEditor::OnNamespaceChanged(const FText & InText)
```

AST · строки 558–565

```
560 Объявляет — FText ErrorText;
561 Объявляет — const FText ErrorCtx = LOCTEXT("TextNamespaceErrorCtx", "Namespace");
562 Вызывает IsValidIdentity(InText, &ErrorText, &ErrorCtx)
564 Вызывает NamespaceEditableTextBox->SetError(ErrorText)
```

<a id="sym-1106116"></a>

## FStringTableEditor::OnNamespaceCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 567 · function

```
void FStringTableEditor::OnNamespaceCommitted(const FText & InText,ETextCommit::Type)
```

AST · строки 567–584

```
569 Если (IsValidIdentity(InText))
571   Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
572   Если (StringTable)
574     Объявляет — const FString NewNamespace = InText.ToString();
575     Если (!StringTable->GetStringTable()->GetNamespace().Equals(NewNamespace, ESearchCase::CaseSensitive))
577       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetNamespace", "Set Namespace"));
578       Вызывает StringTable->Modify()
579       Вызывает StringTable->GetMutableStringTable()->SetNamespace(NewNamespace)
580       Вызывает HandlePostChange()
```

<a id="sym-1106117"></a>

## FStringTableEditor::SetEntry

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 586 · function

```
void FStringTableEditor::SetEntry(const FString & InKey,const FString & InSourceString,const FString & InDevNotes)
```

AST · строки 586–596

```
588 Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
589 Если (StringTable)
591   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetStringTableEntry", "Set String Table Entry"));
592   Вызывает StringTable->Modify()
593   Вызывает StringTable->GetMutableStringTable()->SetSourceString(InKey, InSourceString, InDevNotes)
594   Вызывает HandlePostChange(InKey)
```

<a id="sym-1106118"></a>

## FStringTableEditor::DeleteEntry

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 598 · function

```
void FStringTableEditor::DeleteEntry(const FString & InKey)
```

AST · строки 598–608

```
600 Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
601 Если (StringTable)
603   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteStringTableEntry", "Delete String Table Entry"));
604   Вызывает StringTable->Modify()
605   Вызывает StringTable->GetMutableStringTable()->RemoveSourceString(InKey)
606   Вызывает HandlePostChange()
```

<a id="sym-1106119"></a>

## FStringTableEditor::IsValidIdentity

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 610 · function

```
bool FStringTableEditor::IsValidIdentity(const FText & InIdentity,FText * OutReason,const FText * InErrorCtx) const
```

AST · строки 610–614

```
612 Объявляет — const FString InvalidIdentityChars = FString::Printf(TEXT("%s%c%c"), INVALID_NAME_CHARACTERS, TextNamespaceUtil::PackageNamespaceStartMarker, TextNamespaceUtil::PackageNamespaceEndMarker);
613 Возвращает FName::IsValidXName(InIdentity.ToString(), InvalidIdentityChars, OutReason, InErrorCtx)
```

<a id="sym-1106120"></a>

## FStringTableEditor::OnKeyChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 616 · function

```
void FStringTableEditor::OnKeyChanged(const FText & InText)
```

AST · строки 616–640

```
618 Объявляет — FText ErrorText;
619 Объявляет — const FText ErrorCtx = LOCTEXT("TextKeyErrorCtx", "Key");
620 Объявляет — const bool bIsValidName = IsValidIdentity(InText, &ErrorText, &ErrorCtx);
622 Если (InText.IsEmptyOrWhitespace())
624   Записывает в ErrorText значение LOCTEXT("Error_EmptyKey", "Key cannot be empty.")
626 Иначе
626   Если (bIsValidName)
628     Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
629     Если (StringTable)
631       Объявляет — const FString NewKey = KeyEditableTextBox->GetText().ToString();
632       Если (StringTable->GetStringTable()->FindEntry(NewKey).IsValid())
634         Записывает в ErrorText значение LOCTEXT("Warning_DuplicateKey", "This key is already being used by this string table. Adding this entry will replace the existing entry.")
639 Вызывает KeyEditableTextBox->SetError(ErrorText)
```

<a id="sym-1106121"></a>

## FStringTableEditor::OnSourceStringCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 642 · function

```
void FStringTableEditor::OnSourceStringCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 642–648

```
644 Если (InCommitType == ETextCommit::OnEnter)
646   Вызывает OnAddClicked()
```

<a id="sym-1106122"></a>

## FStringTableEditor::OnFilterTextChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 650 · function

```
void FStringTableEditor::OnFilterTextChanged(const FText & InNewText)
```

AST · строки 650–658

```
652 Вызывает EntryTextFilter->SetRawFilterText(InNewText)
653 Вызывает SearchBox->SetError(EntryTextFilter->GetFilterErrorText())
655 Вызывает RefreshCachedStringTable()
657 Вызывает StringTableEntriesListView->RebuildList()
```

<a id="sym-1106123"></a>

## FStringTableEditor::CanExecuteDelete

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 660 · function

```
bool FStringTableEditor::CanExecuteDelete() const
```

AST · строки 660–663

```
662 Возвращает StringTableEntriesListView->GetNumItemsSelected() > 0
```

<a id="sym-1106124"></a>

## FStringTableEditor::ExecuteDelete

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 665 · function

```
void FStringTableEditor::ExecuteDelete()
```

AST · строки 665–672

```
667 Объявляет — const TArray<TSharedPtr<FCachedStringTableEntry>>& Items = StringTableEntriesListView->GetSelectedItems();
668 Перебор — for (const auto& Item : Items)
670   Вызывает DeleteEntry(Item->Key)
```

<a id="sym-1106125"></a>

## FStringTableEditor::OnAddClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 674 · function

```
FReply FStringTableEditor::OnAddClicked()
```

AST · строки 674–691

```
676 Объявляет — const FText NewKey = KeyEditableTextBox->GetText();
677 Объявляет — const FText NewSourceString = SourceStringEditableTextBox->GetText();
679 Если (!NewKey.IsEmptyOrWhitespace() && IsValidIdentity(NewKey) && !NewSourceString.IsEmpty())
681   Вызывает SetEntry(NewKey.ToString(), NewSourceString.ToString(), DevNotesEditableTextBox->GetText().ToString())
683   Вызывает KeyEditableTextBox->SetText(FText::GetEmpty())
684   Вызывает SourceStringEditableTextBox->SetText(FText::GetEmpty())
685   Вызывает DevNotesEditableTextBox->SetText(FText::GetEmpty())
687   Вызывает KeyEditableTextBox->SetError(FText::GetEmpty())
690 Возвращает FReply::Handled()
```

<a id="sym-1106126"></a>

## FStringTableEditor::OnImportFromCSVClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 693 · function

```
FReply FStringTableEditor::OnImportFromCSVClicked()
```

AST · строки 693–729

```
695 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
697 Если (DesktopPlatform)
699   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_IMPORT);
701   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(StringTableEntriesListView.ToSharedRef());
702   Объявляет — const void* const ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
706   Объявляет — TArray<FString> OutFiles;
707   Если (DesktopPlatform->OpenFileDialog( ParentWindowHandle, LOCTEXT("ImportStringTableTitle", "Choose a string table CSV file...").ToString(), DefaultPath, TEXT(""), TEXT("String Table CSV (*.csv)|*.csv"), EFileDialogFlags::None, OutFiles ))
717     Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
718     Если (StringTable)
720       Объявляет — const FScopedTransaction Transaction(LOCTEXT("ImportStringTableEntries", "Import String Table Entries"));
721       Вызывает StringTable->Modify()
722       Вызывает StringTable->GetMutableStringTable()->ImportStringsFromCSVFile(OutFiles[0])
723       Вызывает HandlePostChange()
728 Возвращает FReply::Handled()
```

<a id="sym-1106127"></a>

## FStringTableEditor::OnExportToCSVClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.cpp, строка 731 · function

```
FReply FStringTableEditor::OnExportToCSVClicked()
```

AST · строки 731–764

```
733 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
735 Если (DesktopPlatform)
737   Объявляет — const FString DefaultPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_EXPORT);
739   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(StringTableEntriesListView.ToSharedRef());
740   Объявляет — const void* const ParentWindowHandle = (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid()) ? ParentWindow->GetNativeWindow()->GetOSWindowHandle() : nullptr;
744   Объявляет — TArray<FString> OutFiles;
745   Если (DesktopPlatform->SaveFileDialog( ParentWindowHandle, LOCTEXT("ExportStringTableTitle", "Choose a string table CSV file...").ToString(), DefaultPath, TEXT(""), TEXT("String Table CSV (*.csv)|*.csv"), EFileDialogFlags::None, OutFiles ))
755     Объявляет — UStringTable* StringTable = Cast<UStringTable>(GetEditingObject());
756     Если (StringTable)
758       Вызывает StringTable->GetStringTable()->ExportStringsToCSVFile(OutFiles[0])
763 Возвращает FReply::Handled()
```

<a id="sym-1106128"></a>

## FStringTableEditor::RegisterTabSpawners

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 21 · prototype

```
void FStringTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106093)

<a id="sym-1106129"></a>

## FStringTableEditor::UnregisterTabSpawners

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 22 · prototype

```
void FStringTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106094)

<a id="sym-1106130"></a>

## FStringTableEditor::InitStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 31 · prototype

```
void FStringTableEditor::InitStringTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStringTable * StringTable)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106102)

Комментарий исходника

```
Edits the specified string table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	StringTable				The string table to edit
```

<a id="sym-1106131"></a>

## FStringTableEditor::FStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 34 · prototype

```
FStringTableEditor::FStringTableEditor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106132"></a>

## FStringTableEditor::~FStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 37 · prototype

```
FStringTableEditor::~FStringTableEditor()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106095)

Комментарий исходника

```
Destructor
```

<a id="sym-1106133"></a>

## FStringTableEditor::GetToolkitFName

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 40 · prototype

```
FName FStringTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106103)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1106134"></a>

## FStringTableEditor::GetBaseToolkitName

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 41 · prototype

```
FText FStringTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106104)

<a id="sym-1106135"></a>

## FStringTableEditor::GetWorldCentricTabPrefix

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 42 · prototype

```
FString FStringTableEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106105)

<a id="sym-1106136"></a>

## FStringTableEditor::GetWorldCentricTabColorScale

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 43 · prototype

```
FLinearColor FStringTableEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106106)

<a id="sym-1106137"></a>

## FStringTableEditor::RefreshStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 46 · prototype

```
void FStringTableEditor::RefreshStringTableEditor(const FString & NewSelection=FString ())
```

[Разбор связанной реализации](symbols-1107.md#sym-1106100)

Комментарий исходника

```
~ IStringTableEditor
```

<a id="sym-1106138"></a>

## FStringTableEditor::PostUndo

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 49 · prototype

```
void FStringTableEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106096)

Комментарий исходника

```
~ FEditorUndoClient
```

<a id="sym-1106139"></a>

## FStringTableEditor::PostRedo

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 50 · prototype

```
void FStringTableEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106097)

<a id="sym-1106140"></a>

## FStringTableEditor::HandleUndoRedo

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 51 · prototype

```
void FStringTableEditor::HandleUndoRedo()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106098)

<a id="sym-1106141"></a>

## FStringTableEditor::GetStringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 54 · prototype

```
const UStringTable * FStringTableEditor::GetStringTable() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106099)

Комментарий исходника

```
Get the string table being edited
```

<a id="sym-1106142"></a>

## FStringTableEditor::HandlePostChange

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 57 · prototype

```
void FStringTableEditor::HandlePostChange(const FString & NewSelection=FString ())
```

[Разбор связанной реализации](symbols-1107.md#sym-1106101)

Комментарий исходника

```
Called after the string table has been changed
```

<a id="sym-1106143"></a>

## FStringTableEditor::FCachedStringTableEntry::FCachedStringTableEntry

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 63 · function

```
FStringTableEditor::FCachedStringTableEntry::FCachedStringTableEntry(FString InKey,FString InSourceString,FString InDevNotes)
```

AST · строки 63–68

```
64 Инициализирует — : Key(MoveTemp(InKey)) , SourceString(MoveTemp(InSourceString)) , DevNotes(MoveTemp(InDevNotes))
67 Пустое тело функции.
```

<a id="sym-1106144"></a>

## FStringTableEditor::SpawnTab_StringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 76 · prototype

```
TSharedRef<SDockTab> FStringTableEditor::SpawnTab_StringTable(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106107)

Комментарий исходника

```
Spawns the tab with the string table inside
```

<a id="sym-1106145"></a>

## FStringTableEditor::OnGenerateStringTableEntryRow

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 79 · prototype

```
TSharedRef<ITableRow> FStringTableEditor::OnGenerateStringTableEntryRow(TSharedPtr<FCachedStringTableEntry> CachedStringTableEntry,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106110)

Комментарий исходника

```
Create the row for the given cached string table entry
```

<a id="sym-1106146"></a>

## FStringTableEditor::RefreshCachedStringTable

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 82 · prototype

```
void FStringTableEditor::RefreshCachedStringTable(const FString & InCachedSelection=FString ())
```

[Разбор связанной реализации](symbols-1107.md#sym-1106111)

Комментарий исходника

```
Refresh the cached string table editor UI
```

<a id="sym-1106147"></a>

## FStringTableEditor::GetNamespace

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 85 · prototype

```
FText FStringTableEditor::GetNamespace() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106114)

Комментарий исходника

```
Get the current namespace used by this table
```

<a id="sym-1106148"></a>

## FStringTableEditor::OnNamespaceChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 88 · prototype

```
void FStringTableEditor::OnNamespaceChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106115)

Комментарий исходника

```
Handle for the namespace being changed. Verify that the namespace is valid.
```

<a id="sym-1106149"></a>

## FStringTableEditor::OnNamespaceCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 91 · prototype

```
void FStringTableEditor::OnNamespaceCommitted(const FText & InText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106116)

Комментарий исходника

```
Handler for the namespace being committed.
```

<a id="sym-1106150"></a>

## FStringTableEditor::SetEntry

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 94 · prototype

```
void FStringTableEditor::SetEntry(const FString & InKey,const FString & InSourceString,const FString & InDevNotes)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106117)

Комментарий исходника

```
Set the value of an entry in the string table
```

<a id="sym-1106151"></a>

## FStringTableEditor::DeleteEntry

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 97 · prototype

```
void FStringTableEditor::DeleteEntry(const FString & InKey)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106118)

Комментарий исходника

```
Delete the given entry from the string table
```

<a id="sym-1106152"></a>

## FStringTableEditor::IsValidIdentity

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 100 · prototype

```
bool FStringTableEditor::IsValidIdentity(const FText & InIdentity,FText * OutReason=nullptr,const FText * InErrorCtx=nullptr) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106119)

Комментарий исходника

```
Check the given text to see whether it's valid to be used as identity (namespace or key)
```

<a id="sym-1106153"></a>

## FStringTableEditor::OnKeyChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 103 · prototype

```
void FStringTableEditor::OnKeyChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106120)

Комментарий исходника

```
Handle for the key being changed. Verify that the key is valid and unique.
```

<a id="sym-1106154"></a>

## FStringTableEditor::OnSourceStringCommitted

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 106 · prototype

```
void FStringTableEditor::OnSourceStringCommitted(const FText & InText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106121)

Комментарий исходника

```
Handler for the source string being committed. Treat as if "Add" were pressed.
```

<a id="sym-1106155"></a>

## FStringTableEditor::OnFilterTextChanged

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 109 · prototype

```
void FStringTableEditor::OnFilterTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106122)

Комментарий исходника

```
Handler for the search box string being changed.
```

<a id="sym-1106156"></a>

## FStringTableEditor::CanExecuteDelete

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 112 · prototype

```
bool FStringTableEditor::CanExecuteDelete() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106123)

Комментарий исходника

```
Check function for context menu delete action.
```

<a id="sym-1106157"></a>

## FStringTableEditor::ExecuteDelete

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 115 · prototype

```
void FStringTableEditor::ExecuteDelete()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106124)

Комментарий исходника

```
Handler for context menu delete action.
```

<a id="sym-1106158"></a>

## FStringTableEditor::OnConstructContextMenu

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 118 · prototype

```
TSharedPtr<SWidget> FStringTableEditor::OnConstructContextMenu()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106109)

Комментарий исходника

```
Handler for when opening the context menu in the list view.
```

<a id="sym-1106159"></a>

## FStringTableEditor::OnAddClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 121 · prototype

```
FReply FStringTableEditor::OnAddClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106125)

Комментарий исходника

```
Handler for the "Add" button
```

<a id="sym-1106160"></a>

## FStringTableEditor::OnImportFromCSVClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 124 · prototype

```
FReply FStringTableEditor::OnImportFromCSVClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106126)

Комментарий исходника

```
Handler for the "Import from CSV" button
```

<a id="sym-1106161"></a>

## FStringTableEditor::OnExportToCSVClicked

Source/Editor/StringTableEditor/Private/StringTableEditor.h, строка 127 · prototype

```
FReply FStringTableEditor::OnExportToCSVClicked()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106127)

Комментарий исходника

```
Handler for the "Export to CSV" button
```

<a id="sym-1106162"></a>

## IMPLEMENT_MODULE

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FStringTableEditorModule,StringTableEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1106163"></a>

## FStringTableEditorModule::StartupModule

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 19 · function

```
void FStringTableEditorModule::StartupModule()
```

AST · строки 19–26

```
21 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
22 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
24 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
25 Вызывает AssetTools.GetOnPackageMigration().AddRaw(this, &FStringTableEditorModule::OnPackageMigration)
```

<a id="sym-1106164"></a>

## FStringTableEditorModule::ShutdownModule

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 28 · function

```
void FStringTableEditorModule::ShutdownModule()
```

AST · строки 28–37

```
30 Если (FAssetToolsModule* AssetToolsModule = FModuleManager::GetModulePtr<FAssetToolsModule>("AssetTools"))
32   Вызывает AssetToolsModule->Get().GetOnPackageMigration().RemoveAll(this)
35 Вызывает MenuExtensibilityManager.Reset()
36 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1106165"></a>

## FStringTableEditorModule::CreateStringTableEditor

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 39 · function

```
TSharedRef<IStringTableEditor> FStringTableEditorModule::CreateStringTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UStringTable * StringTable)
```

AST · строки 39–44

```
41 Объявляет — TSharedRef<FStringTableEditor> NewStringTableEditor(new FStringTableEditor());
42 Вызывает NewStringTableEditor->InitStringTableEditor(Mode, InitToolkitHost, StringTable)
43 Возвращает NewStringTableEditor
```

<a id="sym-1106166"></a>

## FStringTableEditorModule::OnPackageMigration

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 46 · function

```
void FStringTableEditorModule::OnPackageMigration(UE::AssetTools::FPackageMigrationContext & MigrationContext)
```

AST · строки 46–76

```
48 Объявляет — constexpr auto ForEachStringTableInTheWay = [](UE::AssetTools::FPackageMigrationContext& MigrationContext, TFunctionRef<void(UStringTable*)> Callback) { const TArray<UPackage*>& MovedPackages = MigrationContext.GetMovedOutOfTheWayPackages(); for (UPackage* Package : MovedPackages) { UObject* MainAsset = Package->FindAssetInPackage(); if (UStringTable* StringTableAsset = Cast<UStringTable>(MainAsset)) { Callback(StringTableAsset); } } };
62 Если (MigrationContext.GetCurrentStep() == UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InTheWayPackagesMoved)
64   Вызывает ForEachStringTableInTheWay(MigrationContext, [](UStringTable* StringTableAsset) { FStringTableRegistry::Get().UnregisterStringTable(StringTableAsset->GetStringTableId()); })
69 Иначе
69   Если (MigrationContext.GetCurrentStep() == UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::EndMigration)
71     Вызывает ForEachStringTableInTheWay(MigrationContext, [](UStringTable* StringTableAsset) { FStringTableRegistry::Get().RegisterStringTable(StringTableAsset->GetStringTableId(), StringTableAsset->GetMutableStringTable()); })
```

<a id="sym-1106167"></a>

## FStringTableEditorModule::OnPackageMigration::__anon2a6493d70102

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 49 · function

```
FStringTableEditorModule::OnPackageMigration::__anon2a6493d70102(UE::AssetTools::FPackageMigrationContext& MigrationContext, TFunctionRef<void(UStringTable*)> Callback)
```

Лямбда AST · строки 49–59

```
48 Захват лямбды — []
50 Объявляет — const TArray<UPackage*>& MovedPackages = MigrationContext.GetMovedOutOfTheWayPackages();
51 Перебор — for (UPackage* Package : MovedPackages)
53   Объявляет — UObject* MainAsset = Package->FindAssetInPackage();
54   Если (UStringTable* StringTableAsset = Cast<UStringTable>(MainAsset))
56     Вызывает Callback(StringTableAsset)
```

<a id="sym-1106168"></a>

## FStringTableEditorModule::OnPackageMigration::__anon2a6493d70202

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 65 · function

```
FStringTableEditorModule::OnPackageMigration::__anon2a6493d70202(UStringTable* StringTableAsset)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Вызывает FStringTableRegistry::Get().UnregisterStringTable(StringTableAsset->GetStringTableId())
```

<a id="sym-1106169"></a>

## FStringTableEditorModule::OnPackageMigration::__anon2a6493d70302

Source/Editor/StringTableEditor/Private/StringTableEditorModule.cpp, строка 72 · function

```
FStringTableEditorModule::OnPackageMigration::__anon2a6493d70302(UStringTable* StringTableAsset)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Вызывает FStringTableRegistry::Get().RegisterStringTable(StringTableAsset->GetStringTableId(), StringTableAsset->GetMutableStringTable())
```

<a id="sym-1106170"></a>

## IStringTableEditor::RefreshStringTableEditor

Source/Editor/StringTableEditor/Public/IStringTableEditor.h, строка 15 · prototype

```
void IStringTableEditor::RefreshStringTableEditor(const FString & NewSelection=FString ())
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1106171"></a>

## FStringTableEditorModule::StartupModule

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 26 · prototype

```
UE_API void FStringTableEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106163)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1106172"></a>

## FStringTableEditorModule::ShutdownModule

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 27 · prototype

```
UE_API void FStringTableEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106164)

<a id="sym-1106173"></a>

## FStringTableEditorModule::CreateStringTableEditor

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 38 · prototype

```
UE_API TSharedRef<IStringTableEditor> FStringTableEditorModule::CreateStringTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UStringTable * StringTable)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106165)

Комментарий исходника

```
Creates an instance of string table editor object.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	StringTable				The string table to start editing

@return	Interface to the new string table editor
```

<a id="sym-1106174"></a>

## FStringTableEditorModule::GetMenuExtensibilityManager

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 41 · function

```
TSharedPtr<FExtensibilityManager> FStringTableEditorModule::GetMenuExtensibilityManager()
```

AST · строки 41–41

```
41 Возвращает MenuExtensibilityManager
```

<a id="sym-1106175"></a>

## FStringTableEditorModule::GetToolBarExtensibilityManager

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 43 · function

```
TSharedPtr<FExtensibilityManager> FStringTableEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 43–43

```
43 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1106176"></a>

## FStringTableEditorModule::OnPackageMigration

Source/Editor/StringTableEditor/Public/StringTableEditorModule.h, строка 49 · prototype

```
UE_API void FStringTableEditorModule::OnPackageMigration(UE::AssetTools::FPackageMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106166)

<a id="sym-1106177"></a>

## UE::StructUtils::SetPropertyDescFromPin

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 52 · function

```
void UE::StructUtils::SetPropertyDescFromPin(FPropertyBagPropertyDesc & Desc,const FEdGraphPinType & PinType)
```

AST · строки 52–192

```
54 Объявляет — const UPropertyBagSchema* Schema = GetDefault<UPropertyBagSchema>();
55 Вызывает check(Schema)
58 Вызывает Desc.ContainerTypes.Reset()
61 Выбор ветви — switch (PinType.ContainerType)
63   Ветка EPinContainerType::Array
64     Вызывает Desc.ContainerTypes.Add(EPropertyBagContainerType::Array)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка EPinContainerType::Set
67     Вызывает Desc.ContainerTypes.Add(EPropertyBagContainerType::Set)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EPinContainerType::Map
70     Вызывает Desc.ContainerTypes.Add(EPropertyBagContainerType::Map)
71     Выходит из ближайшего цикла или switch — break;
72   Ветка default
73     Выходит из ближайшего цикла или switch — break;
76 Объявляет — auto SetDescTypeFromPinType = []( const FName& Category, const FName& SubCategory, const TWeakObjectPtr<UObject>& SubCategoryObject, EPropertyBagPropertyType& OutType, TObjectPtr<const UObject>& OutTypeObject) { if (Category == UEdGraphSchema_K2::PC_Boolean) { OutType = EPropertyBagPropertyType::Bool; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_Byte) { if (UEnum* Enum = Cast<UEnum>(SubCategoryObject)) { OutType = EPropertyBagPropertyType::Enum; OutTypeObject = SubCategoryObject.Get(); } else { OutType = EPropertyBagPropertyType::Byte; OutTypeObject = nullptr; } } else if (Category == UEdGraphSchema_K2::PC_Int) { OutType = EPropertyBagPropertyType::Int32; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_Int64) { OutType = EPropertyBagPropertyType::Int64; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_Real) { if (SubCategory == UEdGraphSchema_K2::PC_Float) { OutType = EPropertyBagPropertyType::Float; OutTypeObject = nullptr; } else if (SubCategory == UEdGraphSchema_K2::PC_Double) { OutType = EPropertyBagPropertyType::Double; OutTypeObject = nullptr; } } else if (Category == UEdGraphSchema_K2::PC_Name) { OutType = EPropertyBagPropertyType::Name; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_String) { OutType = EPropertyBagPropertyType::String; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_Text) { OutType = EPropertyBagPropertyType::Text; OutTypeObject = nullptr; } else if (Category == UEdGraphSchema_K2::PC_Enum) { OutType = EPropertyBagPropertyType::Enum; OutTypeObject = SubCategoryObject.Get(); } else if (Category == UEdGraphSchema_K2::PC_Struct) { OutType = EPropertyBagPropertyType::Struct; OutTypeObject = SubCategoryObject.Get(); } else if (Category == UEdGraphSchema_K2::PC_Object) { OutType = EPropertyBagPropertyType::Object; OutTypeObject = SubCategoryObject.Get(); } else if (Category == UEdGraphSchema_K2::PC_SoftObject) { OutType = EPropertyBagPropertyType::SoftObject; OutTypeObject = SubCategoryObject.Get(); } else if (Category == UEdGraphSchema_K2::PC_Class) { OutType = EPropertyBagPropertyType::Class; OutTypeObject = SubCategoryObject.Get(); } else if (Category == UEdGraphSchema_K2::PC_SoftClass) { OutType = EPropertyBagPropertyType::SoftClass; OutTypeObject = SubCategoryObject.Get(); } else { ensureMsgf(false, TEXT("Unhandled pin category %s"), *Category.ToString()); } };
175 Если (PinType.ContainerType == EPinContainerType::Map)
177   Вызывает SetDescTypeFromPinType(PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject, Desc.KeyType, Desc.KeyTypeObject)
179   Если (PinType.PinValueType.TerminalCategory == NAME_None)
181     Вызывает SetDescTypeFromPinType(PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject, Desc.ValueType, Desc.ValueTypeObject)
183   Иначе
185     Вызывает SetDescTypeFromPinType(PinType.PinValueType.TerminalCategory, PinType.PinValueType.TerminalSubCategory, PinType.PinValueType.TerminalSubCategoryObject, Desc.ValueType, Desc.ValueTypeObject)
188 Иначе
190   Вызывает SetDescTypeFromPinType(PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject, Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-1106178"></a>

## UE::StructUtils::SetPropertyDescFromPin::__anon8bf0e1b20102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 82 · function

```
UE::StructUtils::SetPropertyDescFromPin::__anon8bf0e1b20102( const FName& Category, const FName& SubCategory, const TWeakObjectPtr<UObject>& SubCategoryObject, EPropertyBagPropertyType& OutType, TObjectPtr<const UObject>& OutTypeObject)
```

Лямбда AST · строки 82–173

```
76 Захват лямбды — []
83 Если (Category == UEdGraphSchema_K2::PC_Boolean)
85   Записывает в OutType значение EPropertyBagPropertyType::Bool
86   Записывает в OutTypeObject значение nullptr
88 Иначе
88   Если (Category == UEdGraphSchema_K2::PC_Byte)
90     Если (UEnum* Enum = Cast<UEnum>(SubCategoryObject))
92       Записывает в OutType значение EPropertyBagPropertyType::Enum
93       Записывает в OutTypeObject значение SubCategoryObject.Get()
95     Иначе
97       Записывает в OutType значение EPropertyBagPropertyType::Byte
98       Записывает в OutTypeObject значение nullptr
101   Иначе
101     Если (Category == UEdGraphSchema_K2::PC_Int)
103       Записывает в OutType значение EPropertyBagPropertyType::Int32
104       Записывает в OutTypeObject значение nullptr
106     Иначе
106       Если (Category == UEdGraphSchema_K2::PC_Int64)
108         Записывает в OutType значение EPropertyBagPropertyType::Int64
109         Записывает в OutTypeObject значение nullptr
111       Иначе
111         Если (Category == UEdGraphSchema_K2::PC_Real)
113           Если (SubCategory == UEdGraphSchema_K2::PC_Float)
115             Записывает в OutType значение EPropertyBagPropertyType::Float
116             Записывает в OutTypeObject значение nullptr
118           Иначе
118             Если (SubCategory == UEdGraphSchema_K2::PC_Double)
120               Записывает в OutType значение EPropertyBagPropertyType::Double
121               Записывает в OutTypeObject значение nullptr
124         Иначе
124           Если (Category == UEdGraphSchema_K2::PC_Name)
126             Записывает в OutType значение EPropertyBagPropertyType::Name
127             Записывает в OutTypeObject значение nullptr
129           Иначе
129             Если (Category == UEdGraphSchema_K2::PC_String)
131               Записывает в OutType значение EPropertyBagPropertyType::String
132               Записывает в OutTypeObject значение nullptr
134             Иначе
134               Если (Category == UEdGraphSchema_K2::PC_Text)
136                 Записывает в OutType значение EPropertyBagPropertyType::Text
137                 Записывает в OutTypeObject значение nullptr
139               Иначе
139                 Если (Category == UEdGraphSchema_K2::PC_Enum)
141                   Записывает в OutType значение EPropertyBagPropertyType::Enum
142                   Записывает в OutTypeObject значение SubCategoryObject.Get()
144                 Иначе
144                   Если (Category == UEdGraphSchema_K2::PC_Struct)
146                     Записывает в OutType значение EPropertyBagPropertyType::Struct
147                     Записывает в OutTypeObject значение SubCategoryObject.Get()
149                   Иначе
149                     Если (Category == UEdGraphSchema_K2::PC_Object)
151                       Записывает в OutType значение EPropertyBagPropertyType::Object
152                       Записывает в OutTypeObject значение SubCategoryObject.Get()
154                     Иначе
154                       Если (Category == UEdGraphSchema_K2::PC_SoftObject)
156                         Записывает в OutType значение EPropertyBagPropertyType::SoftObject
157                         Записывает в OutTypeObject значение SubCategoryObject.Get()
159                       Иначе
159                         Если (Category == UEdGraphSchema_K2::PC_Class)
161                           Записывает в OutType значение EPropertyBagPropertyType::Class
162                           Записывает в OutTypeObject значение SubCategoryObject.Get()
164                         Иначе
164                           Если (Category == UEdGraphSchema_K2::PC_SoftClass)
166                             Записывает в OutType значение EPropertyBagPropertyType::SoftClass
167                             Записывает в OutTypeObject значение SubCategoryObject.Get()
169                           Иначе
171                             Вызывает ensureMsgf(false, TEXT("Unhandled pin category %s"), *Category.ToString())
```

<a id="sym-1106179"></a>

## UE::StructUtils::GetPropertyDescAsPin

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 195 · function

```
FEdGraphPinType UE::StructUtils::GetPropertyDescAsPin(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 195–318

```
197 Объявляет — UEnum* PropertyTypeEnum = StaticEnum<EPropertyBagPropertyType>();
198 Вызывает check(PropertyTypeEnum)
199 Объявляет — const UPropertyBagSchema* Schema = GetDefault<UPropertyBagSchema>();
200 Вызывает check(Schema)
202 Объявляет — FEdGraphPinType PinType;
203 Записывает в PinType.PinSubCategory значение NAME_None
207 Объявляет — const EPropertyBagContainerType ContainerType = Desc.ContainerTypes.GetFirstContainerType();
208 Выбор ветви — switch (ContainerType)
210   Ветка EPropertyBagContainerType::Array
211     Записывает в PinType.ContainerType значение EPinContainerType::Array
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EPropertyBagContainerType::Set
214     Записывает в PinType.ContainerType значение EPinContainerType::Set
215     Выходит из ближайшего цикла или switch — break;
216   Ветка EPropertyBagContainerType::Map
217     Записывает в PinType.ContainerType значение EPinContainerType::Map
218     Выходит из ближайшего цикла или switch — break;
219   Ветка default
220     Записывает в PinType.ContainerType значение EPinContainerType::None
223 Объявляет — auto SetPinTypeFromDescType = []( const EPropertyBagPropertyType& Type, const TObjectPtr<const UObject>& TypeObject, FName& OutCategory, FName& OutSubCategory, TWeakObjectPtr<UObject>& OutSubCategoryObject) { switch (Type) { case EPropertyBagPropertyType::Bool: OutCategory = UEdGraphSchema_K2::PC_Boolean; break; case EPropertyBagPropertyType::Byte: OutCategory = UEdGraphSchema_K2::PC_Byte; break; case EPropertyBagPropertyType::Int32: OutCategory = UEdGraphSchema_K2::PC_Int; break; case EPropertyBagPropertyType::Int64: OutCategory = UEdGraphSchema_K2::PC_Int64; break; case EPropertyBagPropertyType::Float: OutCategory = UEdGraphSchema_K2::PC_Real; OutSubCategory = UEdGraphSchema_K2::PC_Float; break; case EPropertyBagPropertyType::Double: OutCategory = UEdGraphSchema_K2::PC_Real; OutSubCategory = UEdGraphSchema_K2::PC_Double; break; case EPropertyBagPropertyType::Name: OutCategory = UEdGraphSchema_K2::PC_Name; break; case EPropertyBagPropertyType::String: OutCategory = UEdGraphSchema_K2::PC_String; break; case EPropertyBagPropertyType::Text: OutCategory = UEdGraphSchema_K2::PC_Text; break; case EPropertyBagPropertyType::Enum: //Always use the byte type. The compiler will generate the proper FByteProperty or FEnumProperty OutCategory = UEdGraphSchema_K2::PC_Byte; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::Struct: OutCategory = UEdGraphSchema_K2::PC_Struct; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::Object: OutCategory = UEdGraphSchema_K2::PC_Object; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::SoftObject: OutCategory = UEdGraphSchema_K2::PC_SoftObject; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::Class: OutCategory = UEdGraphSchema_K2::PC_Class; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::SoftClass: OutCategory = UEdGraphSchema_K2::PC_SoftClass; OutSubCategoryObject = const_cast<UObject*>(TypeObject.Get()); break; case EPropertyBagPropertyType::Int8: // Warning : Type only partially supported (Blueprint does not support the int8 type) OutCategory = UEdGraphSchema_K2::PC_Int; break; case EPropertyBagPropertyType::Int16: // Warning : Type only partially supported (Blueprint does not support the int16 type) OutCategory = UEdGraphSchema_K2::PC_Int; break; case EPropertyBagPropertyType::UInt16: // Warning : Type only partially supported (Blueprint does not support the uint16 type) OutCategory = UEdGraphSchema_K2::PC_Int; break; case EPropertyBagPropertyType::UInt32: // Warning : Type only partially supported (Blueprint does not support the uint32 type) OutCategory = UEdGraphSchema_K2::PC_Int; break; case EPropertyBagPropertyType::UInt64: // Warning : Type only partially supported (Blueprint does not support the uint64 type) OutCategory = UEdGraphSchema_K2::PC_Int64; break; default: ensureMsgf(false, TEXT("Unhandled value type %s"), *UEnum::GetValueAsString(Type)); break; } };
307 Если (PinType.ContainerType == EPinContainerType::Map)
309   Вызывает SetPinTypeFromDescType(Desc.KeyType, Desc.KeyTypeObject, PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject)
310   Вызывает SetPinTypeFromDescType(Desc.ValueType, Desc.ValueTypeObject, PinType.PinValueType.TerminalCategory, PinType.PinValueType.TerminalSubCategory, PinType.PinValueType.TerminalSubCategoryObject)
312 Иначе
314   Вызывает SetPinTypeFromDescType(Desc.ValueType, Desc.ValueTypeObject, PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject)
317 Возвращает PinType
```

<a id="sym-1106180"></a>

## UE::StructUtils::GetPropertyDescAsPin::__anon8bf0e1b20202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 229 · function

```
UE::StructUtils::GetPropertyDescAsPin::__anon8bf0e1b20202( const EPropertyBagPropertyType& Type, const TObjectPtr<const UObject>& TypeObject, FName& OutCategory, FName& OutSubCategory, TWeakObjectPtr<UObject>& OutSubCategoryObject)
```

Лямбда AST · строки 229–305

```
223 Захват лямбды — []
230 Выбор ветви — switch (Type)
232   Ветка EPropertyBagPropertyType::Bool
233     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Boolean
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EPropertyBagPropertyType::Byte
236     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Byte
237     Выходит из ближайшего цикла или switch — break;
238   Ветка EPropertyBagPropertyType::Int32
239     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int
240     Выходит из ближайшего цикла или switch — break;
241   Ветка EPropertyBagPropertyType::Int64
242     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int64
243     Выходит из ближайшего цикла или switch — break;
244   Ветка EPropertyBagPropertyType::Float
245     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Real
246     Записывает в OutSubCategory значение UEdGraphSchema_K2::PC_Float
247     Выходит из ближайшего цикла или switch — break;
248   Ветка EPropertyBagPropertyType::Double
249     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Real
250     Записывает в OutSubCategory значение UEdGraphSchema_K2::PC_Double
251     Выходит из ближайшего цикла или switch — break;
252   Ветка EPropertyBagPropertyType::Name
253     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Name
254     Выходит из ближайшего цикла или switch — break;
255   Ветка EPropertyBagPropertyType::String
256     Записывает в OutCategory значение UEdGraphSchema_K2::PC_String
257     Выходит из ближайшего цикла или switch — break;
258   Ветка EPropertyBagPropertyType::Text
259     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Text
260     Выходит из ближайшего цикла или switch — break;
261   Ветка EPropertyBagPropertyType::Enum
263     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Byte
264     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
265     Выходит из ближайшего цикла или switch — break;
266   Ветка EPropertyBagPropertyType::Struct
267     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Struct
268     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
269     Выходит из ближайшего цикла или switch — break;
270   Ветка EPropertyBagPropertyType::Object
271     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Object
272     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
273     Выходит из ближайшего цикла или switch — break;
274   Ветка EPropertyBagPropertyType::SoftObject
275     Записывает в OutCategory значение UEdGraphSchema_K2::PC_SoftObject
276     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
277     Выходит из ближайшего цикла или switch — break;
278   Ветка EPropertyBagPropertyType::Class
279     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Class
280     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
281     Выходит из ближайшего цикла или switch — break;
282   Ветка EPropertyBagPropertyType::SoftClass
283     Записывает в OutCategory значение UEdGraphSchema_K2::PC_SoftClass
284     Записывает в OutSubCategoryObject значение const_cast<UObject*>(TypeObject.Get())
285     Выходит из ближайшего цикла или switch — break;
286   Ветка EPropertyBagPropertyType::Int8
287     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int
288     Выходит из ближайшего цикла или switch — break;
289   Ветка EPropertyBagPropertyType::Int16
290     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EPropertyBagPropertyType::UInt16
293     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EPropertyBagPropertyType::UInt32
296     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EPropertyBagPropertyType::UInt64
299     Записывает в OutCategory значение UEdGraphSchema_K2::PC_Int64
300     Выходит из ближайшего цикла или switch — break;
301   Ветка default
302     Вызывает ensureMsgf(false, TEXT("Unhandled value type %s"), *UEnum::GetValueAsString(Type))
303     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1106181"></a>

## UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 320 · function

```
bool UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 320–354

```
322 Объявляет — auto IsValidType = [](EPropertyBagPropertyType Type, const TObjectPtr<const UObject>& TypeObject) { switch (Type) { case EPropertyBagPropertyType::Int8: case EPropertyBagPropertyType::Int16: case EPropertyBagPropertyType::UInt16: case EPropertyBagPropertyType::UInt32: return false; case EPropertyBagPropertyType::Enum: case EPropertyBagPropertyType::Struct: case EPropertyBagPropertyType::Object: case EPropertyBagPropertyType::SoftObject: case EPropertyBagPropertyType::Class: case EPropertyBagPropertyType::SoftClass: return TypeObject != nullptr; default: return true; } };
343 Если (Desc.ContainerTypes.Num() > 1)
345   Возвращает false
348 Если (Desc.KeyType != EPropertyBagPropertyType::None && !IsValidType(Desc.KeyType, Desc.KeyTypeObject))
350   Возвращает false
353 Возвращает IsValidType(Desc.ValueType, Desc.ValueTypeObject)
```

<a id="sym-1106182"></a>

## UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc::__anon8bf0e1b20302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 323 · function

```
UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc::__anon8bf0e1b20302(EPropertyBagPropertyType Type, const TObjectPtr<const UObject>& TypeObject)
```

Лямбда AST · строки 323–341

```
322 Захват лямбды — []
324 Выбор ветви — switch (Type)
326   Ветка EPropertyBagPropertyType::Int8
327   Ветка EPropertyBagPropertyType::Int16
328   Ветка EPropertyBagPropertyType::UInt16
329   Ветка EPropertyBagPropertyType::UInt32
330     Возвращает false
331   Ветка EPropertyBagPropertyType::Enum
332   Ветка EPropertyBagPropertyType::Struct
333   Ветка EPropertyBagPropertyType::Object
334   Ветка EPropertyBagPropertyType::SoftObject
335   Ветка EPropertyBagPropertyType::Class
336   Ветка EPropertyBagPropertyType::SoftClass
337     Возвращает TypeObject != nullptr
338   Ветка default
339     Возвращает true
```

<a id="sym-1106183"></a>

## UE::StructUtils::Private::HasMissingType

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 359 · function

```
bool UE::StructUtils::Private::HasMissingType(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 359–383

```
361 Если (!PropertyHandle)
363   Возвращает false
367 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
369   Возвращает StructProperty->Struct == FPropertyBagMissingStruct::StaticStruct()
372 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyHandle->GetProperty()))
374   Возвращает ObjectProperty->PropertyClass == UPropertyBagMissingObject::StaticClass()
377 Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyHandle->GetProperty()))
379   Возвращает EnumProperty->GetEnum() == StaticEnum<EPropertyBagMissingEnum>()
382 Возвращает false
```

<a id="sym-1106184"></a>

## UE::StructUtils::Private::GetCommonPropertyDescs

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 386 · function

```
TArray<FPropertyBagPropertyDesc> UE::StructUtils::Private::GetCommonPropertyDescs(const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 386–396

```
388 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs;
390 Если (const UPropertyBag* BagStruct = GetCommonBagStruct(StructProperty))
392   Записывает в PropertyDescs значение BagStruct->GetPropertyDescs()
395 Возвращает PropertyDescs
```

<a id="sym-1106185"></a>

## UE::StructUtils::Private::SetPropertyDescs

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 399 · function

```
void UE::StructUtils::Private::SetPropertyDescs(const TSharedPtr<IPropertyHandle> & StructProperty,const TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs)
```

AST · строки 399–420

```
401 Если (ensure(IsScriptStruct<FInstancedPropertyBag>(StructProperty)))
404   Объявляет — const UPropertyBag* NewBagStruct = UPropertyBag::GetOrCreateFromDescs(PropertyDescs);
407   Вызывает StructProperty->EnumerateRawData([&NewBagStruct](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { if (FInstancedPropertyBag* Bag = static_cast<FInstancedPropertyBag*>(RawData)) { Bag->MigrateToNewBagStruct(NewBagStruct); } } return true; })
```

<a id="sym-1106186"></a>

## UE::StructUtils::Private::SetPropertyDescs::__anon8bf0e1b20402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 408 · function

```
UE::StructUtils::Private::SetPropertyDescs::__anon8bf0e1b20402(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 408–418

```
407 Захват лямбды — [&NewBagStruct]
409 Если (RawData)
411   Если (FInstancedPropertyBag* Bag = static_cast<FInstancedPropertyBag*>(RawData))
413     Вызывает Bag->MigrateToNewBagStruct(NewBagStruct)
417 Возвращает true
```

<a id="sym-1106187"></a>

## UE::StructUtils::Private::GetPropertyNameSafe

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 422 · function

```
FName UE::StructUtils::Private::GetPropertyNameSafe(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 422–430

```
424 Объявляет — const FProperty* Property = PropertyHandle ? PropertyHandle->GetProperty() : nullptr;
425 Если (Property != nullptr)
427   Возвращает Property->GetFName()
429 Возвращает FName()
```

<a id="sym-1106188"></a>

## UE::StructUtils::Private::IsUniqueName

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 433 · function

```
bool UE::StructUtils::Private::IsUniqueName(const FName NewName,const FName OldName,const TSharedPtr<IPropertyHandle> & StructProperty)
```

AST · строки 433–472

```
435 Если (NewName == OldName)
437   Возвращает false
440 Если (!StructProperty || !StructProperty->IsValidHandle())
442   Возвращает false
445 Объявляет — bool bFound = false;
447 Если (ensure(IsScriptStruct<FInstancedPropertyBag>(StructProperty)))
449   Вызывает StructProperty->EnumerateConstRawData([&bFound, NewName](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(RawData)) { if (const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct()) { const bool bContains = BagStruct->GetPropertyDescs().ContainsByPredicate([NewName](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == NewName; }); if (bContains) { bFound = true; return false; // Stop iterating } } } return true; })
471 Возвращает !bFound
```

<a id="sym-1106189"></a>

## UE::StructUtils::Private::IsUniqueName::__anon8bf0e1b20502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 450 · function

```
UE::StructUtils::Private::IsUniqueName::__anon8bf0e1b20502(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 450–468

```
449 Захват лямбды — [&bFound, NewName]
451 Если (const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(RawData))
453   Если (const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct())
455     Объявляет — const bool bContains = BagStruct->GetPropertyDescs().ContainsByPredicate([NewName](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == NewName; });
459     Если (bContains)
461       Записывает в bFound значение true
462       Возвращает false
467 Возвращает true
```

<a id="sym-1106190"></a>

## UE::StructUtils::Private::IsUniqueName::__anon8bf0e1b20502::__anon8bf0e1b20602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 456 · function

```
UE::StructUtils::Private::IsUniqueName::__anon8bf0e1b20502::__anon8bf0e1b20602(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — [NewName]
457 Возвращает Desc.Name == NewName
```

<a id="sym-1106191"></a>

## UE::StructUtils::Private::CanHaveMemberVariableOfType

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 474 · function

```
bool UE::StructUtils::Private::CanHaveMemberVariableOfType(const FEdGraphPinType & PinType)
```

AST · строки 474–486

```
476 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Exec || PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard || PinType.PinCategory == UEdGraphSchema_K2::PC_MCDelegate || PinType.PinCategory == UEdGraphSchema_K2::PC_Delegate || PinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
482   Возвращает false
485 Возвращает true
```

<a id="sym-1106192"></a>

## UE::StructUtils::Private::GetAccessSpecifierNameFromFlags

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 488 · function

```
FText UE::StructUtils::Private::GetAccessSpecifierNameFromFlags(const EPropertyFlags Flags)
```

AST · строки 488–499

```
491 Если (!!(Flags & (CPF_NativeAccessSpecifierPrivate | CPF_NativeAccessSpecifierProtected)))
493   Возвращает LOCTEXT("AccessSpecifierPrivate", "Private")
495 Иначе
497   Возвращает LOCTEXT("AccessSpecifierPublic", "Public")
```

<a id="sym-1106193"></a>

## UE::StructUtils::Private::ArePropertiesIdentical

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 502 · function

```
bool UE::StructUtils::Private::ArePropertiesIdentical(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,const FInstancedPropertyBag & InTargetInstance)
```

AST · строки 502–527

```
508 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
515   Возвращает false
518 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
520   Возвращает false
523 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
524 Объявляет — const uint8* TargetValueAddress = InTargetInstance.GetValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
526 Возвращает InSourcePropertyDesc->CachedProperty->Identical(SourceValueAddress, TargetValueAddress)
```

<a id="sym-1106194"></a>

## UE::StructUtils::Private::CopyPropertyValue

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 530 · function

```
void UE::StructUtils::Private::CopyPropertyValue(const FPropertyBagPropertyDesc * InSourcePropertyDesc,const FInstancedPropertyBag & InSourceInstance,const FPropertyBagPropertyDesc * InTargetPropertyDesc,FInstancedPropertyBag & InTargetInstance)
```

AST · строки 530–547

```
532 Если (!InSourceInstance.IsValid() || !InTargetInstance.IsValid() || !InSourcePropertyDesc || !InSourcePropertyDesc->CachedProperty || !InTargetPropertyDesc || !InTargetPropertyDesc->CachedProperty)
534   Завершает вызов без значения
538 Если (!InSourcePropertyDesc->CompatibleType(*InTargetPropertyDesc))
540   Завершает вызов без значения
543 Объявляет — const uint8* SourceValueAddress = InSourceInstance.GetValue().GetMemory() + InSourcePropertyDesc->CachedProperty->GetOffset_ForInternal();
544 Объявляет — uint8* TargetValueAddress = InTargetInstance.GetMutableValue().GetMemory() + InTargetPropertyDesc->CachedProperty->GetOffset_ForInternal();
546 Вызывает InSourcePropertyDesc->CachedProperty->CopyCompleteValue(TargetValueAddress, SourceValueAddress)
```

<a id="sym-1106195"></a>

## UE::StructUtils::Private::GetFilteredVariableTypeTree

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 549 · function

```
void UE::StructUtils::Private::GetFilteredVariableTypeTree(const TSharedPtr<IPropertyHandle> & BagStructProperty,TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & TypeTree,const ETypeTreeFilter TypeTreeFilter,const UPropertyBagSchema * Schema)
```

AST с фрагментами · строки 549–607

```
552 Если (!BagStructProperty || !BagStructProperty->IsValidHandle())
554   Завершает вызов без значения
557 Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_RetVal_TwoParams(bool, FIsPinTypeAccepted, FEdGraphPinType, bool)
557 Операция — ;
558 Объявляет — FIsPinTypeAccepted IsPinTypeAcceptedDelegate{};
560 Если (TOptional<FFindUserFunctionResult> Result = FindUserFunction(BagStructProperty, Metadata::IsPinTypeAcceptedName); Result.IsSet())
562   Вызывает check(Result.GetValue().Function && Result.GetValue().Target)
563   Записывает в IsPinTypeAcceptedDelegate значение FIsPinTypeAccepted::CreateUFunction(Result.GetValue().Target, Result.GetValue().Function->GetFName())
566 Объявляет — auto IsPinTypeAccepted = [&IsPinTypeAcceptedDelegate](const FEdGraphPinType& InPinType, bool bInIsChild) -> bool { if (IsPinTypeAcceptedDelegate.IsBound()) { return IsPinTypeAcceptedDelegate.Execute(InPinType, bInIsChild); } else { return true; } };
578 Объявляет — TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> TempTypeTree;
579 Вызывает Schema->GetVariableTypeTree(TempTypeTree, TypeTreeFilter)
582 Перебор — for (TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType : TempTypeTree)
584   Если (!PinType.IsValid() || !IsPinTypeAccepted(PinType->GetPinType(/*bForceLoadSubCategoryObject*/false), /*bInIsChild=*/ false))
586     Переходит к следующей итерации — continue;
589   Цикл — for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num();)
591     Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex];
592     Если (Child.IsValid())
594       Объявляет — const FEdGraphPinType& ChildPinType = Child->GetPinType(/*bForceLoadSubCategoryObject*/false);
596       Если (!CanHaveMemberVariableOfType(ChildPinType) || !IsPinTypeAccepted(ChildPinType, /*bInIsChild=*/ true))
598         Вызывает PinType->Children.RemoveAt(ChildIndex)
599         Переходит к следующей итерации — continue;
602     Операция — ++ChildIndex
605   Вызывает TypeTree.Add(PinType)
```

<a id="sym-1106196"></a>

## UE::StructUtils::Private::GetFilteredVariableTypeTree::__anon8bf0e1b20702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 567 · function

```
bool UE::StructUtils::Private::GetFilteredVariableTypeTree::__anon8bf0e1b20702(const FEdGraphPinType& InPinType, bool bInIsChild)
```

Лямбда AST · строки 567–576

```
566 Захват лямбды — [&IsPinTypeAcceptedDelegate]
568 Если (IsPinTypeAcceptedDelegate.IsBound())
570   Возвращает IsPinTypeAcceptedDelegate.Execute(InPinType, bInIsChild)
572 Иначе
574   Возвращает true
```

<a id="sym-1106197"></a>

## UE::StructUtils::Private::CanDeleteProperty

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 609 · function

```
bool UE::StructUtils::Private::CanDeleteProperty(const TSharedPtr<IPropertyHandle> & InStructProperty,const TSharedPtr<IPropertyHandle> & ChildPropertyHandle)
```

AST с фрагментами · строки 609–638

```
611 Если (!InStructProperty || !InStructProperty->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle())
613   Возвращает false
618 Если (TOptional<FFindUserFunctionResult> Result = FindUserFunction(InStructProperty, Metadata::CanRemovePropertyName); Result.IsSet())
620   Вызывает check(Result.GetValue().Function && Result.GetValue().Target)
622   Объявляет — FName PropertyName = ChildPropertyHandle->GetProperty()->GetFName();
623   Объявляет — const UPropertyBag* PropertyBag = GetCommonBagStruct(InStructProperty);
624   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag ? PropertyBag->FindPropertyDescByName(PropertyName) : nullptr;
626   Если (!PropertyDesc)
628     Возвращает false
631   Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_RetVal_TwoParams(bool, FGetCanDeleteProperty, FGuid, FName)
631   Операция — ;
632   Возвращает FGetCanDeleteProperty::CreateUFunction(Result.GetValue().Target, Result.GetValue().Function->GetFName()).Execute(PropertyDesc->ID, PropertyDesc->Name)
634 Иначе
636   Возвращает true
```

<a id="sym-1106198"></a>

## UE::StructUtils::Private::DeleteProperty

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 640 · function

```
void UE::StructUtils::Private::DeleteProperty(TSharedPtr<IPropertyHandle> InStructProperty,TSharedPtr<IPropertyHandle> ChildPropertyHandle,const TSharedPtr<IPropertyUtilities> & PropUtils)
```

AST · строки 640–660

```
642 Если (!InStructProperty || !InStructProperty->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle())
644   Завершает вызов без значения
647 Если (!CanDeleteProperty(InStructProperty, ChildPropertyHandle))
649   Завершает вызов без значения
652 Вызывает ApplyChangesToPropertyDescs( FText::Format(LOCTEXT("OnPropertyDeleted", "Deleted property: {0}"), ChildPropertyHandle->GetPropertyDisplayName()), InStructProperty, [&ChildPropertyHandle](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr; PropertyDescs.RemoveAll([Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; }); })
```

<a id="sym-1106199"></a>

## UE::StructUtils::Private::DeleteProperty::__anon8bf0e1b20802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 656 · function

```
UE::StructUtils::Private::DeleteProperty::__anon8bf0e1b20802(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 656–659

```
655 Захват лямбды — [&ChildPropertyHandle]
657 Объявляет — const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr;
658 Вызывает PropertyDescs.RemoveAll([Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; })
```

<a id="sym-1106200"></a>

## UE::StructUtils::Private::DeleteProperty::__anon8bf0e1b20802::__anon8bf0e1b20902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 658 · function

```
UE::StructUtils::Private::DeleteProperty::__anon8bf0e1b20802::__anon8bf0e1b20902(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [Property]
658 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1106201"></a>

## UE::StructUtils::Private::GetPinInfo

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 662 · function

```
FEdGraphPinType UE::StructUtils::Private::GetPinInfo(const TSharedPtr<IPropertyHandle> & ChildPropertyHandle,const TSharedPtr<IPropertyHandle> & InBagStructProperty)
```

AST · строки 662–679

```
665 Если (!InBagStructProperty || !InBagStructProperty->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle())
667   Возвращает FEdGraphPinType()
670 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs = Private::GetCommonPropertyDescs(InBagStructProperty);
672 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
673 Если (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; }))
675   Возвращает GetPropertyDescAsPin(*Desc)
678 Возвращает FEdGraphPinType()
```

<a id="sym-1106202"></a>

## UE::StructUtils::Private::GetPinInfo::__anon8bf0e1b20a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 673 · function

```
UE::StructUtils::Private::GetPinInfo::__anon8bf0e1b20a02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [Property]
673 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1106203"></a>

## UE::StructUtils::Private::PinInfoChanged

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 681 · function

```
void UE::StructUtils::Private::PinInfoChanged(TSharedPtr<IPropertyHandle> ChildPropertyHandle,const TSharedPtr<IPropertyHandle> & InBagStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,const FEdGraphPinType & PinType)
```

AST · строки 681–701

```
684 Если (!InBagStructProperty || !InBagStructProperty->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle())
686   Завершает вызов без значения
689 Вызывает ApplyChangesToPropertyDescs( FText::Format(LOCTEXT("OnPropertyTypeChanged", "Changed property type: {0}"), ChildPropertyHandle->GetPropertyDisplayName()), InBagStructProperty, [&PinType, &ChildPropertyHandle](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { // Find and change struct type const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr; if (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; })) { SetPropertyDescFromPin(*Desc, PinType); } })
```

<a id="sym-1106204"></a>

## UE::StructUtils::Private::PinInfoChanged::__anon8bf0e1b20b02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 693 · function

```
UE::StructUtils::Private::PinInfoChanged::__anon8bf0e1b20b02(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 693–700

```
692 Захват лямбды — [&PinType, &ChildPropertyHandle]
695 Объявляет — const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr;
696 Если (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; }))
698   Вызывает SetPropertyDescFromPin(*Desc, PinType)
```

<a id="sym-1106205"></a>

## UE::StructUtils::Private::PinInfoChanged::__anon8bf0e1b20b02::__anon8bf0e1b20c02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 696 · function

```
UE::StructUtils::Private::PinInfoChanged::__anon8bf0e1b20b02::__anon8bf0e1b20c02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — [Property]
696 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1106206"></a>

## UE::StructUtils::Private::GetDesiredInputWidgetSizeByType

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 703 · function

```
FOptionalSize UE::StructUtils::Private::GetDesiredInputWidgetSizeByType(const TSharedPtr<IPropertyHandle> & ChildPropertyHandle)
```

AST · строки 703–721

```
705 Объявляет — static constexpr float StringPropertyDesiredSize = 120.f;
706 Объявляет — static constexpr float NamePropertyDesiredSize = 50.f;
708 Если (const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr)
710   Если (Property->IsA(FStrProperty::StaticClass()))
712     Возвращает StringPropertyDesiredSize
714   Иначе
714     Если (Property->IsA(FNameProperty::StaticClass()))
716       Возвращает NamePropertyDesiredSize
720 Возвращает {}
```

<a id="sym-1106207"></a>

## UE::StructUtils::CreateTypeSelectionWidget

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 724 · function

```
TSharedRef<SWidget> UE::StructUtils::CreateTypeSelectionWidget(TSharedPtr<IPropertyHandle> ChildPropertyHandle,const TSharedPtr<IPropertyHandle> & InBagStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,SPinTypeSelector::ESelectorType SelectorType,const bool bAllowContainers,TSubclassOf<UEdGraphSchema> PropertyBagSchemaClass)
```

AST · строки 724–755

```
726 Объявляет — const UPropertyBagSchema* Schema = PropertyBagSchemaClass ? GetDefault<UPropertyBagSchema>(PropertyBagSchemaClass) : GetDefault<UPropertyBagSchema>();
728 Возвращает SNew(SBox) .HAlign(HAlign_Right) .Padding(FMargin(4, 0)) [ SNew(STypeSelector, FGetPinTypeTree::CreateLambda( [BagStructProperty = InBagStructProperty, SchemaWeak = TWeakObjectPtr<const UPropertyBagSchema>(Schema)] (TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, const ETypeTreeFilter TypeTreeFilter) { if (const UPropertyBagSchema* Schema = SchemaWeak.Get()) { UE::StructUtils::Private::GetFilteredVariableTypeTree(BagStructProperty, TypeTree, TypeTreeFilter, Schema); } })) .TargetPinType_Lambda([ChildPropertyHandle = ChildPropertyHandle, BagStructProperty = InBagStructProperty]() { return Private::GetPinInfo(ChildPropertyHandle, BagStructProperty); }) .OnPinTypeChanged_Lambda([ChildPropertyHandle = ChildPropertyHandle, BagStructProperty = InBagStructProperty, PropUtils = InPropUtils](const FEdGraphPinType& PinType) { return Private::PinInfoChanged(ChildPropertyHandle, BagStructProperty, PropUtils, PinType); }) .Schema(Schema) .bAllowContainers(bAllowContainers) .SelectorType(SelectorType) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1106208"></a>

## UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20d02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 735 · function

```
UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20d02(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, const ETypeTreeFilter TypeTreeFilter)
```

Лямбда AST · строки 735–740

```
733 Захват лямбды — [BagStructProperty = InBagStructProperty, SchemaWeak = TWeakObjectPtr<const UPropertyBagSchema>(Schema)]
736 Если (const UPropertyBagSchema* Schema = SchemaWeak.Get())
738   Вызывает UE::StructUtils::Private::GetFilteredVariableTypeTree(BagStructProperty, TypeTree, TypeTreeFilter, Schema)
```

<a id="sym-1106209"></a>

## UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20e02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 742 · function

```
UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20e02()
```

Лямбда AST · строки 742–744

```
741 Захват лямбды — [ChildPropertyHandle = ChildPropertyHandle, BagStructProperty = InBagStructProperty]
743 Возвращает Private::GetPinInfo(ChildPropertyHandle, BagStructProperty)
```

<a id="sym-1106210"></a>

## UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20f02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 746 · function

```
UE::StructUtils::CreateTypeSelectionWidget::__anon8bf0e1b20f02(const FEdGraphPinType& PinType)
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — [ChildPropertyHandle = ChildPropertyHandle, BagStructProperty = InBagStructProperty, PropUtils = InPropUtils]
747 Возвращает Private::PinInfoChanged(ChildPropertyHandle, BagStructProperty, PropUtils, PinType)
```

<a id="sym-1106211"></a>

## UE::StructUtils::GetCommonBagStruct

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 757 · function

```
const UPropertyBag * UE::StructUtils::GetCommonBagStruct(TSharedPtr<IPropertyHandle> StructProperty)
```

AST · строки 757–784

```
759 Объявляет — const UPropertyBag* CommonBagStruct = nullptr;
761 Если (ensure(Private::IsScriptStruct<FInstancedPropertyBag>(StructProperty)))
763   Вызывает StructProperty->EnumerateConstRawData([&CommonBagStruct](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (RawData) { const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(RawData); const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct(); if (CommonBagStruct && CommonBagStruct != BagStruct) { // Multiple struct types on the sources - show nothing set CommonBagStruct = nullptr; return false; } CommonBagStruct = BagStruct; } return true; })
783 Возвращает CommonBagStruct
```

<a id="sym-1106212"></a>

## UE::StructUtils::GetCommonBagStruct::__anon8bf0e1b21002

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 764 · function

```
UE::StructUtils::GetCommonBagStruct::__anon8bf0e1b21002(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 764–780

```
763 Захват лямбды — [&CommonBagStruct]
765 Если (RawData)
767   Объявляет — const FInstancedPropertyBag* Bag = static_cast<const FInstancedPropertyBag*>(RawData);
769   Объявляет — const UPropertyBag* BagStruct = Bag->GetPropertyBagStruct();
770   Если (CommonBagStruct && CommonBagStruct != BagStruct)
773     Записывает в CommonBagStruct значение nullptr
774     Возвращает false
776   Записывает в CommonBagStruct значение BagStruct
779 Возвращает true
```

<a id="sym-1106213"></a>

## UE::StructUtils::ExtractPropertyBagSchemaClass

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 786 · function

```
TSubclassOf<UPropertyBagSchema> UE::StructUtils::ExtractPropertyBagSchemaClass(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

AST · строки 786–811

```
788 Объявляет — FString PropertyBagSchemaClassName;
791 Если (const FString* InstancePropertyBagSchemaClassName = InPropertyBagHandle->GetInstanceMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName))
793   Записывает в PropertyBagSchemaClassName значение *InstancePropertyBagSchemaClassName
797 Если (PropertyBagSchemaClassName.IsEmpty())
799   Если (FProperty* MetaDataProperty = InPropertyBagHandle->GetMetaDataProperty())
801     Записывает в PropertyBagSchemaClassName значение MetaDataProperty->GetMetaData(UE::StructUtils::Metadata::PropertyBagSchemaClassName)
805 Если (!PropertyBagSchemaClassName.IsEmpty())
807   Возвращает FindObject<UClass>(nullptr, *PropertyBagSchemaClassName)
810 Возвращает nullptr
```

<a id="sym-1106214"></a>

## UE::StructUtils::ExtractPropertyBagSchemaCDO

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 813 · function

```
const UPropertyBagSchema * UE::StructUtils::ExtractPropertyBagSchemaCDO(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

AST · строки 813–823

```
815 Объявляет — TSubclassOf<UPropertyBagSchema> SchemaClass = ExtractPropertyBagSchemaClass(InPropertyBagHandle);
817 Если (const UPropertyBagSchema* Schema = SchemaClass ? GetDefault<UPropertyBagSchema>(SchemaClass) : GetDefault<UPropertyBagSchema>())
819   Возвращает Schema
822 Возвращает nullptr
```

<a id="sym-1106215"></a>

## UE::StructUtils::ExtractHierarchyRoot

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 825 · function

```
UPropertyBagHierarchyRoot * UE::StructUtils::ExtractHierarchyRoot(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

AST · строки 825–840

```
827 Если (!InPropertyBagHandle->IsValidHandle())
829   Возвращает nullptr
832 Если (const UPropertyBagSchema* Schema = ExtractPropertyBagSchemaCDO(InPropertyBagHandle))
834   Объявляет — TArray<UObject*> OuterObjects;
835   Вызывает InPropertyBagHandle->GetOuterObjects(OuterObjects)
836   Возвращает Schema->GetHierarchyRoot(OuterObjects)
839 Возвращает nullptr
```

<a id="sym-1106216"></a>

## UE::StructUtils::ApplyChangesToPropertyDescs

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 842 · function

```
void UE::StructUtils::ApplyChangesToPropertyDescs(const FText & SessionName,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (TArray<FPropertyBagPropertyDesc> &)> Function)
```

AST · строки 842–866

```
844 Если (!StructProperty || !StructProperty.Get()->IsValidHandle())
846   Завершает вызов без значения
849 Объявляет — FScopedTransaction Transaction(SessionName);
850 Объявляет — TArray<FPropertyBagPropertyDesc> PropertyDescs = Private::GetCommonPropertyDescs(StructProperty);
851 Вызывает StructProperty->NotifyPreChange()
853 Если (UPropertyBagHierarchyRoot* Root = ExtractHierarchyRoot(StructProperty.ToSharedRef()))
855   Вызывает Root->Modify()
858 Вызывает Function(PropertyDescs)
860 Вызывает Private::SetPropertyDescs(StructProperty, PropertyDescs)
862 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
863 Вызывает StructProperty->NotifyFinishedChangingProperties()
865 Вызывает StructProperty->RequestRebuildChildren()
```

<a id="sym-1106217"></a>

## UE::StructUtils::ApplyChangesToPropertyDescs

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 868 · function

```
void UE::StructUtils::ApplyChangesToPropertyDescs(const FText & SessionName,const TSharedPtr<IPropertyHandle> & StructProperty,const TSharedPtr<IPropertyUtilities> & PropUtils,TFunctionRef<void (TArray<FPropertyBagPropertyDesc> &)> Function)
```

Передаёт управление ApplyChangesToPropertyDescs с аргументами SessionName, StructProperty, Function. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает ApplyChangesToPropertyDescs(SessionName, StructProperty, Function)
```

<a id="sym-1106218"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 873 · function

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const TSharedPtr<IPropertyHandle> PropertyHandle,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

AST · строки 873–882

```
875 Вызывает ApplyChangesToPropertyDescs(SessionName, StructProperty, [Function = std::move(Function), Property = PropertyHandle->GetProperty()](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { if (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& OutDesc) { return OutDesc.CachedProperty == Property; })) { Function(*Desc); } })
```

<a id="sym-1106219"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 876 · function

```
UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21102(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 876–881

```
875 Захват лямбды — [Function = std::move(Function), Property = PropertyHandle->GetProperty()]
877 Если (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& OutDesc) { return OutDesc.CachedProperty == Property; }))
879   Вызывает Function(*Desc)
```

<a id="sym-1106220"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21102::__anon8bf0e1b21202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 877 · function

```
UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21102::__anon8bf0e1b21202(const FPropertyBagPropertyDesc& OutDesc)
```

Лямбда AST · строки 877–877

```
877 Захват лямбды — [Property]
877 Возвращает OutDesc.CachedProperty == Property
```

<a id="sym-1106221"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 884 · function

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const FPropertyBagPropertyDesc & PropertyDesc,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

AST · строки 884–893

```
886 Вызывает ApplyChangesToPropertyDescs(SessionName, StructProperty, [Function = std::move(Function), &PropertyDesc](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { if (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([&PropertyDesc](const FPropertyBagPropertyDesc& OutDesc) { return OutDesc == PropertyDesc; })) { Function(*Desc); } })
```

<a id="sym-1106222"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 887 · function

```
UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21302(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 887–892

```
886 Захват лямбды — [Function = std::move(Function), &PropertyDesc]
888 Если (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([&PropertyDesc](const FPropertyBagPropertyDesc& OutDesc) { return OutDesc == PropertyDesc; }))
890   Вызывает Function(*Desc)
```

<a id="sym-1106223"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21302::__anon8bf0e1b21402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 888 · function

```
UE::StructUtils::ApplyChangesToSinglePropertyDesc::__anon8bf0e1b21302::__anon8bf0e1b21402(const FPropertyBagPropertyDesc& OutDesc)
```

Лямбда AST · строки 888–888

```
888 Захват лямбды — [&PropertyDesc]
888 Возвращает OutDesc == PropertyDesc
```

<a id="sym-1106224"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 895 · function

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const FPropertyBagPropertyDesc & PropertyDesc,const TSharedPtr<IPropertyHandle> & StructProperty,const TSharedPtr<IPropertyUtilities> & PropUtils,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

Передаёт управление ApplyChangesToSinglePropertyDesc с аргументами SessionName, PropertyDesc, StructProperty, Function. Сам вызов записан как отдельная инструкция.

AST · строки 895–898

```
897 Вызывает ApplyChangesToSinglePropertyDesc(SessionName, PropertyDesc, StructProperty, Function)
```

<a id="sym-1106225"></a>

## FHierarchyCategoryDetailsDragDropHandler::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 920 · prototype

```
FHierarchyCategoryDetailsDragDropHandler::DECLARE_DELEGATE_RetVal_ThreeParams(TOptional<EItemDropZone>,FCanAcceptHierarchyDrop,const FDragDropEvent &,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone)
```

Явное объявление · строки 920–920

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FCanAcceptHierarchyDrop,const FDragDropEvent &,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1106226"></a>

## FHierarchyCategoryDetailsDragDropHandler::DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 921 · prototype

```
FHierarchyCategoryDetailsDragDropHandler::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnHierarchyDrop,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone)
```

Явное объявление · строки 921–921

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnHierarchyDrop,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1106227"></a>

## FHierarchyCategoryDetailsDragDropHandler::FHierarchyCategoryDetailsDragDropHandler

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 923 · function

```
FHierarchyCategoryDetailsDragDropHandler::FHierarchyCategoryDetailsDragDropHandler(TSharedPtr<FHierarchyElementViewModel> InCategoryVM)
```

AST · строки 923–926

```
924 Инициализирует — : CategoryVM(InCategoryVM)
925 Пустое тело функции.
```

<a id="sym-1106228"></a>

## FHierarchyCategoryDetailsDragDropHandler::CreateDragDropOperation

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 928 · function

```
TSharedPtr<FDragDropOperation> FHierarchyCategoryDetailsDragDropHandler::CreateDragDropOperation() const
```

AST · строки 928–939

```
930 Объявляет — TSharedPtr<FHierarchyElementViewModel> PinnedVM = CategoryVM.Pin();
931 Если (!PinnedVM.IsValid())
933   Возвращает nullptr
936 Объявляет — TSharedPtr<FHierarchyDragDropOp> DragOp = MakeShared<FHierarchyDragDropOp>(FDataHierarchyDragDropContext({FDraggedElementEntry{PinnedVM}}));
937 Вызывает DragOp->Construct()
938 Возвращает DragOp
```

<a id="sym-1106229"></a>

## FHierarchyCategoryDetailsDragDropHandler::UseHandleWidget

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 941 · function

```
bool FHierarchyCategoryDetailsDragDropHandler::UseHandleWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 941–941

```
941 Возвращает true
```

<a id="sym-1106230"></a>

## FHierarchyCategoryDetailsDragDropHandler::BindCanAcceptDrop

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 943 · function

```
void FHierarchyCategoryDetailsDragDropHandler::BindCanAcceptDrop(FCanAcceptHierarchyDrop && InDelegate)
```

AST · строки 943–943

```
943 Записывает в CanAcceptDropDelegate значение MoveTemp(InDelegate)
```

<a id="sym-1106231"></a>

## FHierarchyCategoryDetailsDragDropHandler::BindOnDrop

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 944 · function

```
void FHierarchyCategoryDetailsDragDropHandler::BindOnDrop(FOnHierarchyDrop && InDelegate)
```

AST · строки 944–944

```
944 Записывает в OnDropDelegate значение MoveTemp(InDelegate)
```

<a id="sym-1106232"></a>

## FHierarchyCategoryDetailsDragDropHandler::CanAcceptDrop

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 947 · function

```
TOptional<EItemDropZone> FHierarchyCategoryDetailsDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

AST · строки 947–955

```
949 Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedElement = ExtractDraggedElement(DragDropSource);
950 Если (DraggedElement.IsValid() && CanAcceptDropDelegate.IsBound())
952   Возвращает CanAcceptDropDelegate.Execute(DragDropSource, DraggedElement, DropZone)
954 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1106233"></a>

## FHierarchyCategoryDetailsDragDropHandler::AcceptDrop

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 957 · function

```
bool FHierarchyCategoryDetailsDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

AST · строки 957–965

```
959 Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedElement = ExtractDraggedElement(DragDropSource);
960 Если (DraggedElement.IsValid() && OnDropDelegate.IsBound())
962   Возвращает OnDropDelegate.Execute(DraggedElement, DropZone).IsEventHandled()
964 Возвращает false
```

<a id="sym-1106234"></a>

## FHierarchyCategoryDetailsDragDropHandler::ExtractDraggedElement

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 969 · function

```
TSharedPtr<FHierarchyElementViewModel> FHierarchyCategoryDetailsDragDropHandler::ExtractDraggedElement(const FDragDropEvent & DragDropEvent)
```

AST · строки 969–980

```
971 Если (const TSharedPtr<FPropertyBagDetailsDragDropOp> PropertyOp = DragDropEvent.GetOperationAs<FPropertyBagDetailsDragDropOp>())
973   Возвращает PropertyOp->GetHierarchyElement()
975 Если (const TSharedPtr<FHierarchyDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
977   Возвращает HierarchyOp->GetDraggedElement().Pin()
979 Возвращает nullptr
```

<a id="sym-1106235"></a>

## FHierarchyPropertyCategoryBuilder::FHierarchyPropertyCategoryBuilder

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 991 · prototype

```
FHierarchyPropertyCategoryBuilder::FHierarchyPropertyCategoryBuilder(const UPropertyBagHierarchyCategory & InHierarchyCategory,TSharedRef<FPropertyBagInstanceDataDetails> InOwningDetails)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106240)

<a id="sym-1106236"></a>

## FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 993 · prototype

```
void FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106241)

<a id="sym-1106237"></a>

## FHierarchyPropertyCategoryBuilder::InitiallyCollapsed

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 995 · prototype

```
bool FHierarchyPropertyCategoryBuilder::InitiallyCollapsed() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106244)

<a id="sym-1106238"></a>

## FHierarchyPropertyCategoryBuilder::GetName

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 997 · prototype

```
FName FHierarchyPropertyCategoryBuilder::GetName() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106245)

<a id="sym-1106239"></a>

## FHierarchyPropertyCategoryBuilder::GenerateChildContent

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 999 · prototype

```
void FHierarchyPropertyCategoryBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106246)

<a id="sym-1106240"></a>

## FHierarchyPropertyCategoryBuilder::FHierarchyPropertyCategoryBuilder

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1007 · function

```
FHierarchyPropertyCategoryBuilder::FHierarchyPropertyCategoryBuilder(const UPropertyBagHierarchyCategory & InHierarchyCategory,TSharedRef<FPropertyBagInstanceDataDetails> InOwningDetails)
```

AST · строки 1007–1012

```
1008 Инициализирует — : HierarchyCategory(&InHierarchyCategory) , CustomBuilderRowName(HierarchyCategory->GetCategoryName()) , OwningDetails(InOwningDetails)
1011 Пустое тело функции.
```

<a id="sym-1106241"></a>

## FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1014 · function

```
void FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 1014–1085

```
1016 Операция — NodeRow.NameContent() [ SNew(STextBlock) .Text_UObject(HierarchyCategory.Get(), &UHierarchyCategory::GetCategoryAsText) .ToolTipText_UObject(HierarchyCategory.Get(), &UHierarchyCategory::GetTooltip) ]
1023 Вызывает NodeRow.FilterString(FText::FromName(CustomBuilderRowName))
1026 Если (OwningDetails.IsValid() && HierarchyCategory.IsValid())
1028   Объявляет — UPropertyBagHierarchyViewModel* HierarchyVM = OwningDetails.Pin()->GetHierarchyViewModel();
1029   Если (HierarchyVM)
1031     Объявляет — TSharedPtr<FHierarchyRootViewModel> RootVM = HierarchyVM->GetHierarchyRootViewModel();
1032     Объявляет — TSharedPtr<FHierarchyElementViewModel> CategoryVM = RootVM ? RootVM->FindViewModelForChild(HierarchyCategory.Get(), true) : nullptr;
1034     Если (CategoryVM.IsValid())
1036       Объявляет — TSharedPtr<FHierarchyCategoryDetailsDragDropHandler> DragDropHandler = MakeShared<FHierarchyCategoryDetailsDragDropHandler>(CategoryVM);
1038       Вызывает DragDropHandler->BindCanAcceptDrop( FHierarchyCategoryDetailsDragDropHandler::FCanAcceptHierarchyDrop::CreateLambda( [CategoryVM](const FDragDropEvent& DragDropEvent, TSharedPtr<FHierarchyElementViewModel> DraggedElementVM, EItemDropZone DropZone) -> TOptional<EItemDropZone> { if (!DraggedElementVM.IsValid()) { return TOptional<EItemDropZone>(); } FHierarchyElementViewModel::FResultWithUserFeedback Result = CategoryVM->CanDropOn(DraggedElementVM, DropZone); // Update decorators on whichever op type is active if (const TSharedPtr<FPropertyBagDetailsDragDropOp> PropertyOp = DragDropEvent.GetOperationAs<FPropertyBagDetailsDragDropOp>()) { TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride; if (Result.UserFeedback.IsSet()) { const FSlateBrush* Brush = FAppStyle::Get().GetBrush(Result.bResult ? "Graph.ConnectorFeedback.OK" : "Graph.ConnectorFeedback.Error"); DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush); } PropertyOp->SetDecoration(Result.bResult ? EPropertyBagDropState::Valid : EPropertyBagDropState::Invalid, MoveTemp(DecorationOverride)); } else if (const TSharedPtr<FHierarchyDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>()) { HierarchyOp->SetDescription(Result.UserFeedback.IsSet() ? Result.UserFeedback.GetValue() : FText::GetEmpty()); } return Result.bResult ? DropZone : TOptional<EItemDropZone>(); }))
1068       Вызывает DragDropHandler->BindOnDrop( FHierarchyCategoryDetailsDragDropHandler::FOnHierarchyDrop::CreateLambda( [CategoryVM](TSharedPtr<FHierarchyElementViewModel> DroppedElementVM, EItemDropZone DropZone) -> FReply { if (!DroppedElementVM.IsValid()) { return FReply::Unhandled(); } CategoryVM->OnDroppedOn(DroppedElementVM, DropZone); return FReply::Handled(); }))
1081       Вызывает NodeRow.DragDropHandler(MoveTemp(DragDropHandler))
```

<a id="sym-1106242"></a>

## FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent::__anon8bf0e1b21502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1041 · function

```
TOptional<EItemDropZone> FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent::__anon8bf0e1b21502(const FDragDropEvent& DragDropEvent, TSharedPtr<FHierarchyElementViewModel> DraggedElementVM, EItemDropZone DropZone)
```

Лямбда AST · строки 1041–1066

```
1040 Захват лямбды — [CategoryVM]
1042 Если (!DraggedElementVM.IsValid())
1044   Возвращает TOptional<EItemDropZone>()
1047 Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback Result = CategoryVM->CanDropOn(DraggedElementVM, DropZone);
1050 Если (const TSharedPtr<FPropertyBagDetailsDragDropOp> PropertyOp = DragDropEvent.GetOperationAs<FPropertyBagDetailsDragDropOp>())
1052   Объявляет — TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride;
1053   Если (Result.UserFeedback.IsSet())
1055     Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush(Result.bResult ? "Graph.ConnectorFeedback.OK" : "Graph.ConnectorFeedback.Error");
1056     Вызывает DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush)
1058   Вызывает PropertyOp->SetDecoration(Result.bResult ? EPropertyBagDropState::Valid : EPropertyBagDropState::Invalid, MoveTemp(DecorationOverride))
1060 Иначе
1060   Если (const TSharedPtr<FHierarchyDragDropOp> HierarchyOp = DragDropEvent.GetOperationAs<FHierarchyDragDropOp>())
1062     Вызывает HierarchyOp->SetDescription(Result.UserFeedback.IsSet() ? Result.UserFeedback.GetValue() : FText::GetEmpty())
1065 Возвращает Result.bResult ? DropZone : TOptional<EItemDropZone>()
```

<a id="sym-1106243"></a>

## FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent::__anon8bf0e1b21602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1071 · function

```
FReply FHierarchyPropertyCategoryBuilder::GenerateHeaderRowContent::__anon8bf0e1b21602(TSharedPtr<FHierarchyElementViewModel> DroppedElementVM, EItemDropZone DropZone)
```

Лямбда AST · строки 1071–1079

```
1070 Захват лямбды — [CategoryVM]
1072 Если (!DroppedElementVM.IsValid())
1074   Возвращает FReply::Unhandled()
1077 Вызывает CategoryVM->OnDroppedOn(DroppedElementVM, DropZone)
1078 Возвращает FReply::Handled()
```

<a id="sym-1106244"></a>

## FHierarchyPropertyCategoryBuilder::InitiallyCollapsed

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1087 · function

```
bool FHierarchyPropertyCategoryBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1087–1090

```
1089 Возвращает false
```

<a id="sym-1106245"></a>

## FHierarchyPropertyCategoryBuilder::GetName

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1092 · function

```
FName FHierarchyPropertyCategoryBuilder::GetName() const
```

AST · строки 1092–1095

```
1094 Возвращает CustomBuilderRowName
```

<a id="sym-1106246"></a>

## FHierarchyPropertyCategoryBuilder::GenerateChildContent

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1097 · function

```
void FHierarchyPropertyCategoryBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1097–1129

```
1099 Если (!OwningDetails.IsValid())
1101   Завершает вызов без значения
1104 Объявляет — TArray<const UPropertyBagHierarchyCategory*> ContainedCategories;
1105 Вызывает HierarchyCategory->GetChildrenOfType(ContainedCategories, false)
1107 Перебор — for (const UPropertyBagHierarchyCategory* ContainedHierarchyCategory : ContainedCategories)
1110   Если (ContainedHierarchyCategory->DoesOneChildExist<UPropertyBagHierarchyProperty>(true))
1112     Вызывает ChildrenBuilder.AddCustomBuilder(MakeShared<FHierarchyPropertyCategoryBuilder>(*ContainedHierarchyCategory, OwningDetails.Pin().ToSharedRef()))
1116 Объявляет — TArray<const UPropertyBagHierarchyProperty*> ContainedProperties;
1117 Вызывает HierarchyCategory->GetChildrenOfType<>(ContainedProperties, false)
1119 Перебор — for (const UPropertyBagHierarchyProperty* ContainedHierarchyProperty : ContainedProperties)
1121   Объявляет — TObjectKey<const UPropertyBagHierarchyProperty> Key(ContainedHierarchyProperty);
1122   Если (const TSharedPtr<IPropertyHandle>* PropertyHandle = OwningDetails.Pin()->GetHierarchyPropertyHandleMap().Find(Key))
1124     Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(PropertyHandle->ToSharedRef());
1125     Вызывает PropertyRow.Visibility(MakeAttributeSP(OwningDetails.Pin().Get(), &FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty, PropertyRow.GetPropertyHandle()))
1126     Вызывает OwningDetails.Pin()->OnChildRowAdded(PropertyRow)
```

<a id="sym-1106247"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1138 · function

```
FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(const FPropertyBagInstanceDataDetails::FConstructParams & ConstructParams)
```

AST · строки 1138–1163

```
1139 Инициализирует — : FInstancedStructDataDetails(ConstructParams.BagStructProperty.IsValid() ? ConstructParams.BagStructProperty->GetChildHandle(TEXT("Value")) : nullptr) , BagStructProperty(ConstructParams.BagStructProperty) , PropUtils(ConstructParams.PropUtils) , bAllowContainers(ConstructParams.bAllowContainers) , ChildRowFeatures(ConstructParams.ChildRowFeatures) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bFixedLayout(false) , bAllowArrays(true)
1149 Вызывает ensure(UE::StructUtils::Private::IsScriptStruct<FInstancedPropertyBag>(BagStructProperty))
1150 Вызывает ensure(PropUtils != nullptr)
1152 Если (BagStructProperty.IsValid() && BagStructProperty->IsValidHandle())
1154   Записывает в PropertyBagSchema значение UE::StructUtils::ExtractPropertyBagSchemaCDO(BagStructProperty.ToSharedRef())
1156   Записывает в HierarchyData.HierarchyRoot значение UE::StructUtils::ExtractHierarchyRoot(BagStructProperty.ToSharedRef())
1157   Если (HierarchyData.HierarchyRoot.IsValid())
1159     Записывает в HierarchyData.OnNavigateToHierarchyPropertyRequestedDelegate значение ConstructParams.HierarchyParams.OnNavigateToHierarchyPropertyRequested
1160     Записывает в HierarchyData.HierarchyViewModel значение ConstructParams.HierarchyParams.HierarchyViewModel
```

<a id="sym-1106248"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1166 · function

```
FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(TSharedPtr<IPropertyHandle> InStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,const bool bInFixedLayout,const bool bInAllowContainers)
```

AST · строки 1166–1185

```
1167 Инициализирует — : FInstancedStructDataDetails(InStructProperty.IsValid() ? InStructProperty->GetChildHandle(TEXT("Value")) : nullptr) , BagStructProperty(InStructProperty) , PropUtils(InPropUtils) , bAllowContainers(bInAllowContainers) , ChildRowFeatures(bInFixedLayout ? EPropertyBagChildRowFeatures::Fixed : EPropertyBagChildRowFeatures::Default) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bFixedLayout(bInFixedLayout) // For backwards compatibility , bAllowArrays(bInAllowContainers)
1177 Вызывает ensure(UE::StructUtils::Private::IsScriptStruct<FInstancedPropertyBag>(BagStructProperty))
1178 Вызывает ensure(PropUtils != nullptr)
1180 Если (BagStructProperty.IsValid() && BagStructProperty->IsValidHandle())
1182   Записывает в PropertyBagSchema значение UE::StructUtils::ExtractPropertyBagSchemaCDO(BagStructProperty.ToSharedRef())
1183   Записывает в HierarchyData.HierarchyRoot значение UE::StructUtils::ExtractHierarchyRoot(BagStructProperty.ToSharedRef())
```

<a id="sym-1106249"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1187 · function

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 1187–1214

```
1189 Если (!HierarchyData.HierarchyRoot.IsValid())
1191   Завершает вызов без значения
1195 Объявляет — FDetailWidgetRow& AdvancedWidgetRow = ChildrenBuilder.AddCustomRow(INVTEXT("Advanced"));
1196 Вызывает AdvancedWidgetRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FPropertyBagInstanceDataDetails::GetAdvancedButtonVisibility))
1198 Операция — AdvancedWidgetRow.WholeRowContent() .HAlign(HAlign_Center) [ SAssignNew(ShowAdvancedButton, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DisplayedAdvancedProperties", "Display advanced properties")) .OnClicked_Lambda([this]() { bShouldShowAdvanced = !bShouldShowAdvanced; return FReply::Handled(); }) [ SNew(SImage) .Image(this, &FPropertyBagInstanceDataDetails::GetAdvancedImage) ] ]
```

<a id="sym-1106250"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow::__anon8bf0e1b21702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1205 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow::__anon8bf0e1b21702()
```

Лямбда AST · строки 1205–1208

```
1204 Захват лямбды — [this]
1206 Записывает в bShouldShowAdvanced значение !bShouldShowAdvanced
1207 Возвращает FReply::Handled()
```

<a id="sym-1106251"></a>

## FPropertyBagInstanceDataDetails::AddChildRows

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1216 · function

```
void FPropertyBagInstanceDataDetails::AddChildRows(IDetailChildrenBuilder & ChildBuilder,const TArray<TSharedPtr<IPropertyHandle>> & ChildProperties)
```

AST · строки 1216–1266

```
1218 Если (HierarchyData.HierarchyRoot.IsValid() && BagStructProperty.IsValid() && BagStructProperty->IsValidHandle())
1220   Объявляет — void* BagStructPtr = nullptr;
1221   Объявляет — FPropertyAccess::Result Result = BagStructProperty->GetValueData(BagStructPtr);
1223   Если (Result == FPropertyAccess::Fail)
1225     Завершает вызов без значения
1228   Объявляет — FInstancedPropertyBag* Bag = static_cast<FInstancedPropertyBag*>(BagStructPtr);
1231   Объявляет — TArray<const UPropertyBagHierarchyProperty*> AllHierarchyProperties;
1232   Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType(AllHierarchyProperties, true)
1234   Вызывает HierarchyData.HierarchyPropertyHandleMap.Empty()
1235   Вызывает HierarchyData.PropertyPathPropertyMap.Empty()
1236   Перебор — for(const UPropertyBagHierarchyProperty* HierarchyProperty : AllHierarchyProperties)
1238     Если (const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByID(HierarchyProperty->GetPropertyId()))
1240       Объявляет — const TSharedPtr<IPropertyHandle>* MatchingPropertyHandle = ChildProperties.FindByPredicate([PropertyDesc](const TSharedPtr<IPropertyHandle>& Candidate) { return Candidate->GetProperty() == PropertyDesc->CachedProperty; });
1245       Если (MatchingPropertyHandle)
1247         Вызывает HierarchyData.HierarchyPropertyHandleMap.Add(TObjectKey<const UPropertyBagHierarchyProperty>(HierarchyProperty), *MatchingPropertyHandle)
1248         Вызывает HierarchyData.PropertyPathPropertyMap.Add(FString((*MatchingPropertyHandle)->GetPropertyPath()), HierarchyProperty)
1254   Вызывает GenerateHierarchySectionRow(ChildBuilder)
1256   Вызывает GenerateHierarchyRootRows(ChildBuilder)
1258   Вызывает GenerateHierarchyLeftoverPropertyRows(ChildBuilder, ChildProperties)
1260   Вызывает GenerateHierarchyShowAdvancedRow(ChildBuilder)
1262 Иначе
1264   Вызывает FInstancedStructDataDetails::AddChildRows(ChildBuilder, ChildProperties)
```

<a id="sym-1106252"></a>

## FPropertyBagInstanceDataDetails::AddChildRows::__anon8bf0e1b21802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1241 · function

```
FPropertyBagInstanceDataDetails::AddChildRows::__anon8bf0e1b21802(const TSharedPtr<IPropertyHandle>& Candidate)
```

Лямбда AST · строки 1241–1243

```
1240 Захват лямбды — [PropertyDesc]
1242 Возвращает Candidate->GetProperty() == PropertyDesc->CachedProperty
```

<a id="sym-1106253"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1268 · function

```
void FPropertyBagInstanceDataDetails::OnGroupRowAdded(IDetailGroup & GroupRow,int32 Level,const FString & Category) const
```

AST с фрагментами · строки 1268–1504

```
1270 Объявляет — using namespace UE::StructUtils;
1272 Объявляет — FDetailWidgetRow& FolderRow = GroupRow.HeaderRow();
1273 Объявляет — TWeakPtr<const FPropertyBagInstanceDataDetails> WeakSelf = SharedThis<const FPropertyBagInstanceDataDetails>(this);
1274 Объявляет — TWeakPtr<IPropertyHandle> WeakPropertyBagHandle = BagStructProperty;
1276 Объявляет — FString FullCategoryName = GroupRow.GetGroupName().ToString();
1279 Если (EnumHasAllFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::DragAndDrop | EPropertyBagChildRowFeatures::Menu_Categories))
1281   Объявляет — TSharedPtr<FPropertyBagDetailsDragDropHandlerTarget> DragDropHandler = MakeShared<FPropertyBagDetailsDragDropHandlerTarget>();
1283   Вызывает DragDropHandler->BindCanAcceptDragDrop( FCanAcceptPropertyBagDetailsRowDropOp::CreateLambda( [FullCategoryName](const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone) -> TOptional<EItemDropZone> { if (!DropOp.IsValid() || DropZone != EItemDropZone::OntoItem) { DropOp->SetDecoration(EPropertyBagDropState::Invalid); return TOptional<EItemDropZone>(); } TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride; if (Metadata::AreCategoriesEnabled(DropOp->PropertyDesc) && Metadata::GetCategory(DropOp->PropertyDesc).Equals(FullCategoryName)) { const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OKWarn"); DecorationOverride.Emplace(LOCTEXT("OnSameCategoryDragDropDecoratorMessage", "Already in this category"), Brush); DropOp->SetDecoration(EPropertyBagDropState::SourceIsTarget, std::move(DecorationOverride)); return TOptional<EItemDropZone>(); } const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK"); DecorationOverride.Emplace(LOCTEXT("OnNewCategoryDragDropDecoratorMessage", "Move to this category"), Brush); DropOp->SetDecoration(EPropertyBagDropState::Valid, std::move(DecorationOverride)); return DropZone; }))
1310   Вызывает DragDropHandler->BindOnHandleDragDrop( FOnPropertyBagDetailsRowDropOp::CreateLambda( [WeakSelf, FullCategoryName, BagStructProperty = WeakPropertyBagHandle, PropUtils = PropUtils](const FPropertyBagPropertyDesc& DroppedPropertyDesc, const EItemDropZone DropZone) -> FReply { if (!BagStructProperty.IsValid()) { return FReply::Unhandled(); } if (ensure(DroppedPropertyDesc.CachedProperty && DropZone == EItemDropZone::OntoItem)) { const TSharedPtr<const FPropertyBagInstanceDataDetails> DetailsSP = WeakSelf.Pin(); const UPropertyBag* ChildBagStruct = DetailsSP ? GetCommonBagStruct(DetailsSP->BagStructProperty) : nullptr; // Validate these properties are still part of the bag. if (!ChildBagStruct || !ChildBagStruct->FindPropertyDescByProperty(DroppedPropertyDesc.CachedProperty)) { return FReply::Unhandled(); } ApplyChangesToSinglePropertyDesc( LOCTEXT("DragToChangeCategory", "Change property category"), DroppedPropertyDesc, BagStructProperty.Pin(), [&DroppedPropertyDesc, &FullCategoryName](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, FullCategoryName); }); return FReply::Handled(); } return FReply::Unhandled(); }))
1345   Вызывает FolderRow.DragDropHandler(std::move(DragDropHandler))
1348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bIsFixed = bFixedLayout || (ChildRowFeatures == EPropertyBagChildRowFeatures::Fixed);
1350 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS /*** EDITABLE NAME BLOCK ***/ const TSharedPtr<SInlineEditableTextBlock> EditableInlineNameWidget = SNew(SInlineEditableTextBlock) .MultiLine(false) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(FText::FromString(Category)) .OnVerifyTextChanged_Lambda([](const FText& InText, FText& OutErrorMessage) { if (InText.IsEmpty()) { OutErrorMessage = LOCTEXT("InlineEmptyCategoryName", "Name is empty"); return false; } else if (InText.ToString().Len() > Constants::MaxCategoryLength) { OutErrorMessage = LOCTEXT("InlineInvalidCategoryLength", "Too many characters"); return false; } else if (!FName::IsValidXName(InText.ToString(), Constants::InvalidCategoryCharacters)) { OutErrorMessage = LOCTEXT("InlineInvalidCategoryName", "Invalid character(s)"); return false; } return true; }) .OnTextCommitted_Lambda([FullCategoryName, Category = Category, BagStructProperty = BagStructProperty, PropUtils = PropUtils](const FText& InNewText, const ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter || InCommitType == ETextCommit::OnUserMovedFocus) { using namespace UE::StructUtils; ApplyChangesToPropertyDescs( LOCTEXT("InlineRenameCategory", "Rename category"), BagStructProperty, [&InNewText, OldCategory = FullCategoryName, &Category](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { FString NewCategory = OldCategory; NewCategory.ReplaceInline(*Category, *InNewText.ToString(), ESearchCase::CaseSensitive); for (FPropertyBagPropertyDesc& Desc : PropertyDescs) { if (Metadata::AreCategoriesEnabled(Desc)) { FString DescCategory = Metadata::GetCategory(Desc); if (DescCategory.StartsWith(OldCategory)) { DescCategory.ReplaceInline(*OldCategory, *NewCategory); Metadata::SetCategory(Desc, DescCategory); } } } }); } }) .IsReadOnly(bIsFixed || !EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Renaming));
1409 Объявляет — const TSharedPtr<SBorder> NameContent = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1, 0) [ EditableInlineNameWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer).Size(1) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DeleteCategory", "Delete this category.")) .Visibility(bIsFixed ? EVisibility::Collapsed : EVisibility::Visible) .OnClicked_Lambda([GroupName = GroupRow.GetGroupName(), BagStructProperty = BagStructProperty, PropUtils = PropUtils]() { ApplyChangesToPropertyDescs( LOCTEXT("OnCategoryDeleted", "Delete category"), BagStructProperty, [GroupName](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { for (FPropertyBagPropertyDesc& Desc : PropertyDescs) { if (Metadata::GetCategory(Desc).Equals(GroupName.ToString())) { Metadata::RemoveCategory(Desc); } } }); return FReply::Handled(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SImage) .DesiredSizeOverride(FVector2D(16)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ];
1465 Вызывает NameContent->SetBorderBackgroundColor(TAttribute<FSlateColor>::CreateLambda([NameContent, Level]() { int32 ColorIndex = 0; int32 Increment = 1; for (int i = 0; i < Level + 1; ++i) { ColorIndex += Increment; if (ColorIndex == 0 || ColorIndex == 3) { Increment = -Increment; } } static constexpr uint8 ColorOffsets[] = { 0, 4, (4 + 2), (6 + 4), (10 + 6) }; const FSlateColor BaseSlateColor = NameContent->IsHovered() ? FAppStyle::Get().GetSlateColor("Colors.Header") : FAppStyle::Get().GetSlateColor("Colors.Panel"); const FColor BaseColor = BaseSlateColor.GetSpecifiedColor().ToFColor(true); const FColor ColorWithOffset( BaseColor.R + ColorOffsets[ColorIndex], BaseColor.G + ColorOffsets[ColorIndex], BaseColor.B + ColorOffsets[ColorIndex]); return FSlateColor(FLinearColor::FromSRGBColor(ColorWithOffset)); }))
1497 Операция — FolderRow .ShouldAutoExpand(true) .WholeRowContent() .HAlign(HAlign_Fill) [ NameContent.ToSharedRef() ]
```

<a id="sym-1106254"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1286 · function

```
TOptional<EItemDropZone> FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21902(const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone)
```

Лямбда AST · строки 1286–1308

```
1285 Захват лямбды — [FullCategoryName]
1287 Если (!DropOp.IsValid() || DropZone != EItemDropZone::OntoItem)
1289   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Invalid)
1290   Возвращает TOptional<EItemDropZone>()
1293 Объявляет — TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride;
1295 Если (Metadata::AreCategoriesEnabled(DropOp->PropertyDesc) && Metadata::GetCategory(DropOp->PropertyDesc).Equals(FullCategoryName))
1298   Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OKWarn");
1299   Вызывает DecorationOverride.Emplace(LOCTEXT("OnSameCategoryDragDropDecoratorMessage", "Already in this category"), Brush)
1300   Вызывает DropOp->SetDecoration(EPropertyBagDropState::SourceIsTarget, std::move(DecorationOverride))
1301   Возвращает TOptional<EItemDropZone>()
1304 Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK");
1305 Вызывает DecorationOverride.Emplace(LOCTEXT("OnNewCategoryDragDropDecoratorMessage", "Move to this category"), Brush)
1306 Вызывает DropOp->SetDecoration(EPropertyBagDropState::Valid, std::move(DecorationOverride))
1307 Возвращает DropZone
```

<a id="sym-1106255"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1313 · function

```
FReply FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21a02(const FPropertyBagPropertyDesc& DroppedPropertyDesc, const EItemDropZone DropZone)
```

Лямбда AST · строки 1313–1342

```
1312 Захват лямбды — [WeakSelf, FullCategoryName, BagStructProperty = WeakPropertyBagHandle, PropUtils = PropUtils]
1314 Если (!BagStructProperty.IsValid())
1316   Возвращает FReply::Unhandled()
1319 Если (ensure(DroppedPropertyDesc.CachedProperty && DropZone == EItemDropZone::OntoItem))
1321   Объявляет — const TSharedPtr<const FPropertyBagInstanceDataDetails> DetailsSP = WeakSelf.Pin();
1322   Объявляет — const UPropertyBag* ChildBagStruct = DetailsSP ? GetCommonBagStruct(DetailsSP->BagStructProperty) : nullptr;
1324   Если (!ChildBagStruct || !ChildBagStruct->FindPropertyDescByProperty(DroppedPropertyDesc.CachedProperty))
1326     Возвращает FReply::Unhandled()
1329   Вызывает ApplyChangesToSinglePropertyDesc( LOCTEXT("DragToChangeCategory", "Change property category"), DroppedPropertyDesc, BagStructProperty.Pin(), [&DroppedPropertyDesc, &FullCategoryName](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, FullCategoryName); })
1338   Возвращает FReply::Handled()
1341 Возвращает FReply::Unhandled()
```

<a id="sym-1106256"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21a02::__anon8bf0e1b21b02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1334 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21a02::__anon8bf0e1b21b02(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 1334–1336

```
1333 Захват лямбды — [&DroppedPropertyDesc, &FullCategoryName]
1335 Вызывает Metadata::SetCategory(Desc, FullCategoryName)
```

<a id="sym-1106257"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21c02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1359 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21c02(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 1359–1377

```
1358 Захват лямбды — []
1360 Если (InText.IsEmpty())
1362   Записывает в OutErrorMessage значение LOCTEXT("InlineEmptyCategoryName", "Name is empty")
1363   Возвращает false
1365 Иначе
1365   Если (InText.ToString().Len() > Constants::MaxCategoryLength)
1367     Записывает в OutErrorMessage значение LOCTEXT("InlineInvalidCategoryLength", "Too many characters")
1368     Возвращает false
1370   Иначе
1370     Если (!FName::IsValidXName(InText.ToString(), Constants::InvalidCategoryCharacters))
1372       Записывает в OutErrorMessage значение LOCTEXT("InlineInvalidCategoryName", "Invalid character(s)")
1373       Возвращает false
1376 Возвращает true
```

<a id="sym-1106258"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21d02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1379 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21d02(const FText& InNewText, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1379–1405

```
1378 Захват лямбды — [FullCategoryName, Category = Category, BagStructProperty = BagStructProperty, PropUtils = PropUtils]
1380 Если (InCommitType == ETextCommit::OnEnter || InCommitType == ETextCommit::OnUserMovedFocus)
1382   Объявляет — using namespace UE::StructUtils;
1384   Вызывает ApplyChangesToPropertyDescs( LOCTEXT("InlineRenameCategory", "Rename category"), BagStructProperty, [&InNewText, OldCategory = FullCategoryName, &Category](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { FString NewCategory = OldCategory; NewCategory.ReplaceInline(*Category, *InNewText.ToString(), ESearchCase::CaseSensitive); for (FPropertyBagPropertyDesc& Desc : PropertyDescs) { if (Metadata::AreCategoriesEnabled(Desc)) { FString DescCategory = Metadata::GetCategory(Desc); if (DescCategory.StartsWith(OldCategory)) { DescCategory.ReplaceInline(*OldCategory, *NewCategory); Metadata::SetCategory(Desc, DescCategory); } } } })
```

<a id="sym-1106259"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21d02::__anon8bf0e1b21e02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1388 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21d02::__anon8bf0e1b21e02(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 1388–1403

```
1387 Захват лямбды — [&InNewText, OldCategory = FullCategoryName, &Category]
1389 Объявляет — FString NewCategory = OldCategory;
1390 Вызывает NewCategory.ReplaceInline(*Category, *InNewText.ToString(), ESearchCase::CaseSensitive)
1391 Перебор — for (FPropertyBagPropertyDesc& Desc : PropertyDescs)
1393   Если (Metadata::AreCategoriesEnabled(Desc))
1395     Объявляет — FString DescCategory = Metadata::GetCategory(Desc);
1396     Если (DescCategory.StartsWith(OldCategory))
1398       Вызывает DescCategory.ReplaceInline(*OldCategory, *NewCategory)
1399       Вызывает Metadata::SetCategory(Desc, DescCategory)
```

<a id="sym-1106260"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21f02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1437 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21f02()
```

Лямбда AST · строки 1437–1453

```
1436 Захват лямбды — [GroupName = GroupRow.GetGroupName(), BagStructProperty = BagStructProperty, PropUtils = PropUtils]
1438 Вызывает ApplyChangesToPropertyDescs( LOCTEXT("OnCategoryDeleted", "Delete category"), BagStructProperty, [GroupName](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { for (FPropertyBagPropertyDesc& Desc : PropertyDescs) { if (Metadata::GetCategory(Desc).Equals(GroupName.ToString())) { Metadata::RemoveCategory(Desc); } } })
1452 Возвращает FReply::Handled()
```

<a id="sym-1106261"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21f02::__anon8bf0e1b22002

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1442 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b21f02::__anon8bf0e1b22002(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 1442–1450

```
1441 Захват лямбды — [GroupName]
1443 Перебор — for (FPropertyBagPropertyDesc& Desc : PropertyDescs)
1445   Если (Metadata::GetCategory(Desc).Equals(GroupName.ToString()))
1447     Вызывает Metadata::RemoveCategory(Desc)
```

<a id="sym-1106262"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b22102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1466 · function

```
FPropertyBagInstanceDataDetails::OnGroupRowAdded::__anon8bf0e1b22102()
```

Лямбда AST · строки 1466–1495

```
1465 Захват лямбды — [NameContent, Level]
1467 Объявляет — int32 ColorIndex = 0;
1468 Объявляет — int32 Increment = 1;
1470 Цикл — for (int i = 0; i < Level + 1; ++i)
1472   Обновляет ColorIndex операцией += с Increment
1474   Если (ColorIndex == 0 || ColorIndex == 3)
1476     Записывает в Increment значение -Increment
1480 Объявляет — static constexpr uint8 ColorOffsets[] = { 0, 4, (4 + 2), (6 + 4), (10 + 6) };
1485 Объявляет — const FSlateColor BaseSlateColor = NameContent->IsHovered() ? FAppStyle::Get().GetSlateColor("Colors.Header") : FAppStyle::Get().GetSlateColor("Colors.Panel");
1487 Объявляет — const FColor BaseColor = BaseSlateColor.GetSpecifiedColor().ToFColor(true);
1489 Объявляет — const FColor ColorWithOffset( BaseColor.R + ColorOffsets[ColorIndex], BaseColor.G + ColorOffsets[ColorIndex], BaseColor.B + ColorOffsets[ColorIndex]);
1494 Возвращает FSlateColor(FLinearColor::FromSRGBColor(ColorWithOffset))
```

<a id="sym-1106263"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1506 · function

```
void FPropertyBagInstanceDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST с фрагментами · строки 1506–2376

```
1508 Объявляет — using namespace UE::StructUtils;
1509 Объявляет — TSharedPtr<SWidget> NameWidget;
1510 Объявляет — TSharedPtr<SWidget> PropertyValueWidget;
1511 Объявляет — FDetailWidgetRow DetailWidgetRow;
1513 Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = ChildRow.GetPropertyHandle();
1514 Вызывает check(ChildPropertyHandle)
1516 Вызывает ChildRow.GetDefaultWidgets(NameWidget, PropertyValueWidget, DetailWidgetRow)
1518 Записывает в PropertyValueWidget значение SNew(SBox) .MinDesiredWidth(Private::GetDesiredInputWidgetSizeByType(ChildPropertyHandle)) .Content() [ PropertyValueWidget.ToSharedRef() ]
1525 Объявляет — TWeakPtr<FPropertyBagInstanceDataDetails> WeakSelf = SharedThis<FPropertyBagInstanceDataDetails>(this);
1527 Объявляет — const UPropertyBag* BagStruct = BagStructProperty ? GetCommonBagStruct(BagStructProperty) : nullptr;
1528 Объявляет — const FProperty* ChildProperty = ChildPropertyHandle->GetProperty();
1529 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = BagStruct ? BagStruct->FindPropertyDescByProperty(ChildProperty) : nullptr;
1531 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bIsFixed = bFixedLayout || ChildRowFeatures == EPropertyBagChildRowFeatures::Fixed;
1533 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Validate data and check if it's editable
	// If there's no common bag struct, that might just mean that Multiple Values are selected if (!ChildProperty || ChildProperty->HasMetaData(Metadata::HideInDetailPanelsName) || !BagStruct)
1539 Вызывает ChildRow.Visibility(EVisibility::Collapsed)
1540 Завершает вызов без значения
1543 Объявляет — bool bEditable = BagStructProperty->IsEditable();
1546 Объявляет — FText WarningOnProperty;
1547 Если (!ensure(PropertyDesc) || PropertyDesc->ContainerTypes.Num() > 1)
1550   Записывает в WarningOnProperty значение LOCTEXT("NestedContainersWarning", "This property type (nested container) is not supported in the property bag UI.")
1552 Иначе
1552   Если ((PropertyDesc->ValueType == EPropertyBagPropertyType::UInt32 || PropertyDesc->ValueType == EPropertyBagPropertyType::UInt64) && !bIsFixed)
1555     Записывает в WarningOnProperty значение LOCTEXT("UnsignedTypesWarning", "Unsigned types are not supported through the property type selection. If you change the type, you will not be able to change it back.")
1557   Иначе
1557     Если (Private::HasMissingType(ChildPropertyHandle))
1559       Записывает в WarningOnProperty значение LOCTEXT("MissingTypeWarning", "The property is missing type. The Struct, Enum, or Object may have been removed.")
1561     Иначе
1561       Если (!FInstancedPropertyBag::IsPropertyNameValid(Private::GetPropertyNameSafe(ChildPropertyHandle)))
1563         Записывает в WarningOnProperty значение LOCTEXT("InvalidNameWarning", "The property's name contains invalid characters. Dynamically named properties with invalid characters may be rejected in future releases.")
1567 Если (HasPropertyOverrides())
1569   Объявляет — TAttribute<bool> EditConditionValue = TAttribute<bool>::CreateLambda( [WeakSelf, ChildPropertyHandle]() -> bool { if (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin()) { return Self->IsPropertyOverridden(ChildPropertyHandle) == EPropertyOverrideState::Yes; } return true; });
1579   Объявляет — FOnBooleanValueChanged OnEditConditionChanged = FOnBooleanValueChanged::CreateLambda([WeakSelf, ChildPropertyHandle](bool bNewValue) { if (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin()) { Self->SetPropertyOverride(ChildPropertyHandle, bNewValue); } });
1587   Вызывает ChildRow.EditCondition(MoveTemp(EditConditionValue), MoveTemp(OnEditConditionChanged))
1589   Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateLambda([WeakSelf](TSharedPtr<IPropertyHandle> PropertyHandle) { if (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin()) { return !Self->IsDefaultValue(PropertyHandle); } return false; });
1597   Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateLambda([WeakSelf](TSharedPtr<IPropertyHandle> PropertyHandle) { if (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin()) { Self->ResetToDefault(PropertyHandle); } });
1604   Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
1606   Вызывает ChildRow.OverrideResetToDefault(ResetOverride)
1609 Если (!bIsFixed)
1612   Объявляет — TSharedRef<SHorizontalBox> PropertyDetailsWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(3, 0) .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ToolTipText(WarningOnProperty) .Visibility_Lambda([WarningOnProperty]() { return WarningOnProperty.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .DesiredSizeOverride(FVector2D(12)) .ColorAndOpacity(FLinearColor(1.f, 0.8f, 0.f, 1.f)) .Image(FAppStyle::GetBrush("Icons.Error")) ] ];
1634   Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::CompactTypeSelector))
1636     Операция — PropertyDetailsWidget->AddSlot() .HAlign(HAlign_Left) .Padding(1, 0) .AutoWidth() [ CreateTypeSelectionWidget(ChildPropertyHandle, BagStructProperty, PropUtils, SPinTypeSelector::ESelectorType::Compact, bAllowContainers, GetPropertyBagSchemaClass()) ]
1646   Объявляет — TSharedPtr<SInlineEditableTextBlock> EditableInlineNameWidget = SNew(SInlineEditableTextBlock) .IsReadOnly(!EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Renaming)) .ToolTipText_Lambda([ChildPropertyHandle]() -> FText { return ChildPropertyHandle->HasMetaData(Metadata::Specifiers::ToolTipName) ? FText::FromString(ChildPropertyHandle->GetMetaData(Metadata::Specifiers::ToolTipName)) : FText::GetEmpty(); }) .Font(IDetailLayoutBuilder::GetDetailFont()) .MultiLine(false) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([ChildPropertyHandle]() { const FName PropertyName = Private::GetPropertyNameSafe(ChildPropertyHandle); return FText::FromName(PropertyName); }) .OnVerifyTextChanged_Lambda([BagStructProperty = BagStructProperty, ChildPropertyHandle](const FText& InText, FText& OutErrorMessage) { if (InText.IsEmpty()) { OutErrorMessage = LOCTEXT("InlineEmptyPropertyName", "Name is empty"); return false; } // Check for invalid characters upon renaming. if (!FInstancedPropertyBag::IsPropertyNameValid(InText.ToString())) { OutErrorMessage = LOCTEXT("InlineInvalidPropertyName", "Invalid character(s)"); return false; } const FName OldName = Private::GetPropertyNameSafe(ChildPropertyHandle); // Bypass if the name is the exact same. if (InText.ToString().Equals(OldName.ToString())) { return true; } // Sanitize out any other characters that we allowed for convenience but are not valid, like spaces. const FName NewName = FInstancedPropertyBag::SanitizePropertyName(InText.ToString()); // Bypass if sanitized name is the same. if (NewName == OldName) { return true; } if (!Private::IsUniqueName(NewName, OldName, BagStructProperty)) { OutErrorMessage = LOCTEXT("InlinePropertyUniqueName", "Property must have unique name"); return false; } // Name is OK. return true; }) .OnTextCommitted_Lambda([BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle](const FText& InNewText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnCleared) { return; } const FName NewName = FInstancedPropertyBag::SanitizePropertyName(InNewText.ToString()); const FName OldName = Private::GetPropertyNameSafe(ChildPropertyHandle); if (NewName == OldName) { return; } if (!ensureMsgf(Private::IsUniqueName(NewName, OldName, BagStructProperty), TEXT("Should have already been addressed in OnVerifyTextChanged."))) { return; } ApplyChangesToPropertyDescs( FText::Format(LOCTEXT("OnPropertyNameChanged", "Change property name: {0} -> {1}"), FText::FromName(OldName), FText::FromName(NewName)), BagStructProperty, [&NewName, &ChildPropertyHandle](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { const FProperty* Property = ChildPropertyHandle->GetProperty(); if (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; })) { Desc->Name = NewName; } }); });
1737   Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Deprecated))
1740     Операция — PropertyDetailsWidget->AddSlot() .HAlign(HAlign_Left) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SBox) .Content() [ SNew(SComboButton) .MenuContent() [ PRAGMA_DISABLE_DEPRECATION_WARNINGS OnPropertyNameContent(ChildPropertyHandle, EditableInlineNameWidget) PRAGMA_ENABLE_DEPRECATION_WARNINGS ] .ContentPadding(FMargin(0, 0, 2, 0)) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ButtonContent() [ EditableInlineNameWidget.ToSharedRef() ] ] ]
1764   Иначе
1766     Операция — PropertyDetailsWidget->AddSlot() .HAlign(HAlign_Left) .AutoWidth() .Padding(0, 0, 3, 0) [ EditableInlineNameWidget.ToSharedRef() ]
1776   Операция — PropertyDetailsWidget->AddSlot() .FillWidth(1) [ SNew(SSpacer) .Size(1) ]
1784   Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::AccessSpecifierButton))
1786     Объявляет — using namespace UE::StructUtils::Metadata;
1787     Операция — PropertyDetailsWidget->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SetAccessSpecifier", "Set the access specifier on the property to Public or Private.")) .OnClicked_Lambda([ChildPropertyHandle, BagStructProperty = BagStructProperty, PropUtils = PropUtils]() { FProperty* Property = ChildPropertyHandle->GetProperty(); ApplyChangesToSinglePropertyDesc( LOCTEXT("OnPropertyAccessSpecifierChanged", "Set access specifier."), ChildPropertyHandle, BagStructProperty, [Property, BagStructProperty](FPropertyBagPropertyDesc& Desc) { const bool bIsPrivate = !Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic); Desc.PropertyFlags &= ~CPF_NativeAccessSpecifiers; if (bIsPrivate) { Desc.PropertyFlags |= CPF_NativeAccessSpecifierPublic; } else { Desc.PropertyFlags |= CPF_NativeAccessSpecifierPrivate; } }); return FReply::Handled(); }) .ButtonStyle(FAppStyle::Get(), "SimpleButton") [ SNew(SImage) .DesiredSizeOverride(FVector2D(16)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([ChildPropertyHandle]() { check(ChildPropertyHandle); if (const FProperty* Property = ChildPropertyHandle->GetProperty()) { // For now, treat protected as private. TODO: Add toggle for protected. if (Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { return FAppStyle::Get().GetBrush("Icons.Visible"); } } return FAppStyle::Get().GetBrush("Icons.Hidden"); }) ] ]
1846   Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::DropDownMenuButton) && EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::AllMenuOptions))
1849     Объявляет — static constexpr bool bInShouldCloseWindowAfterMenuSelection = true;
1850     Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
1852     Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Menu_TypeSelector))
1854       Вызывает MenuBuilder.BeginSection(/*InExtensionHook=*/NAME_None, LOCTEXT("DropDownMenuSectionTypeSelector", "Type"))
1855       Вызывает MenuBuilder.AddWidget( CreateTypeSelectionWidget( ChildPropertyHandle, BagStructProperty, PropUtils, SPinTypeSelector::ESelectorType::Full, bAllowContainers, GetPropertyBagSchemaClass()), /*InLabel=*/FText::GetEmpty())
1864       Вызывает MenuBuilder.EndSection()
1867     Объявляет — const bool bMenuRenameEnabled = EnumHasAllFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Renaming | EPropertyBagChildRowFeatures::Menu_Rename);
1868     Объявляет — const bool bMenuDeleteEnabled = EnumHasAllFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Deletion | EPropertyBagChildRowFeatures::Menu_Delete);
1870     Если (bMenuRenameEnabled | bMenuDeleteEnabled)
1872       Вызывает MenuBuilder.BeginSection(/*InExtensionHook=*/NAME_None, LOCTEXT("DropDownMenuSectionGeneral", "General"))
1875       Если (bMenuRenameEnabled)
1877         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropDownMenuRenameProperty", "Rename property"), LOCTEXT("DropDownMenuRenamePropertyToolTip", "Enable the inline property renaming."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([NameWidgetWeak = EditableInlineNameWidget.ToWeakPtr()]() { if (TSharedPtr<SInlineEditableTextBlock> NameWidget = NameWidgetWeak.Pin()) { NameWidget->EnterEditingMode(); } })))
1890       Если (bMenuDeleteEnabled)
1892         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropDownMenuRemoveProperty", "Remove property"), LOCTEXT("DropDownMenuRemovePropertyToolTip", "Delete the property."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateLambda([BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]() { Private::DeleteProperty(BagStructProperty, ChildPropertyHandle, PropUtils); })) )
1903       Вызывает MenuBuilder.EndSection()
1906     Если (HierarchyData.HierarchyRoot.IsValid())
1908       Если (HierarchyData.OnNavigateToHierarchyPropertyRequestedDelegate.IsBound())
1910         Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropDownMenuEditPropertyInHierarchyEditor", "Edit in Hierarchy Editor"), LOCTEXT("DropDownMenUEditPropertyInHierarchyEditorToolTip", "Edit this property in the Hierarchy Editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.EditHierarchy"), FUIAction(FExecuteAction::CreateLambda([this, PropertyDesc]() { HierarchyData.OnNavigateToHierarchyPropertyRequestedDelegate.Execute(*PropertyDesc); })) )
1923     Если (!HierarchyData.HierarchyRoot.IsValid())
1926       Объявляет — auto BuildMetadataSpecifierSubMenu = []( TAttribute<FText>&& TextAttribute, FOnVerifyTextChanged&& OnVerifyTextDelegate, FOnTextCommitted&& OnTextCommittedDelegate) -> FNewMenuDelegate { TSharedRef<SWidget> TextBox = SNew(SMultiLineEditableTextBox) .WrapTextAt(400) .Text(MoveTemp(TextAttribute)) .OnVerifyTextChanged(MoveTemp(OnVerifyTextDelegate)) .OnTextCommitted(OnTextCommittedDelegate); return FNewMenuDelegate::CreateLambda( [TextBox](FMenuBuilder& OutMenuBuilder) { OutMenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .MinWidth(Constants::MinSubMenuTextBoxWidth) .MaxWidth(Constants::MaxSubMenuTextBoxWidth) .Padding(Constants::SubMenuTextBoxPadding, 0) .AutoWidth() [ TextBox ], FText::GetEmpty(), /*bNoIndent=*/true, /*bInSearchable=*/true); }); };
1958       Если (EnumHasAllFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Categories | EPropertyBagChildRowFeatures::Menu_Categories))
1960         Вызывает MenuBuilder.BeginSection(/*InExtensionHook=*/NAME_None, LOCTEXT("DropDownMenuSectionCategory", "Category"))
1962         Если (ChildPropertyHandle->HasMetaData(Metadata::CategoryName))
1964           Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropDownMenuClearCategory", "Clear category"), LOCTEXT("DropDownMenuClearCategoryToolTip", "Remove the property from its current category."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateLambda([ChildPropertyHandle, StructProperty = BagStructProperty, PropUtils = PropUtils]() { ApplyChangesToSinglePropertyDesc( LOCTEXT("DropDownMenuOnCategoryCleared", "Clear property category"), ChildPropertyHandle, StructProperty, [](FPropertyBagPropertyDesc& Desc) { Metadata::RemoveCategory(Desc); }); })))
1981         Объявляет — FOnVerifyTextChanged ValidateCategoryNameDelegate = FOnVerifyTextChanged::CreateLambda([](const FText& InText, FText& OutMessage) { if (InText.ToString().Len() > Constants::MaxCategoryLength) { OutMessage = LOCTEXT("DropDownMenuInvalidCategoryName", "Invalid category name"); return false; } else { return true; } });
1994         Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::CategoryName), LOCTEXT("DropDownMenuSubMenuCategoryTooltip", "Set the category of this property. Subcategories can be created with the '|' character."), BuildMetadataSpecifierSubMenu( TAttribute<FText>::CreateLambda([ChildPropertyHandle]() { FText GroupLabel = FText::FromString(""); if (ChildPropertyHandle && ChildPropertyHandle->HasMetaData(Metadata::CategoryName)) { GroupLabel = FText::FromString(ChildPropertyHandle->GetMetaData(Metadata::CategoryName)); } return GroupLabel; }), FOnVerifyTextChanged::CreateLambda([](const FText& InText, FText& OutMessage) { if (InText.ToString().Len() > Constants::MaxCategoryLength) { OutMessage = LOCTEXT("DropDownMenuInvalidCategoryName", "Invalid category name"); return false; } else { return true; } }), FOnTextCommitted::CreateLambda([StructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle](const FText& CommittedText, const ETextCommit::Type CommitType) { if (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus) { ApplyChangesToSinglePropertyDesc( LOCTEXT("DropDownMenuOnCategoryEdited", "Edit property category"), ChildPropertyHandle, StructProperty, [&CommittedText](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, CommittedText.ToString()); }); } })), /*bInOpenSubMenuOnClick=*/true)
2037         Вызывает MenuBuilder.EndSection()
2041       Если (EnumHasAllFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::Menu_MetadataSpecifiers))
2043         Вызывает MenuBuilder.BeginSection(/*InExtensionHook=*/NAME_None, LOCTEXT("DropDownMenuSectionMetadataSpecifiers", "Specifiers"))
2045         Объявляет — auto BuildGenericSpecifierSubMenu = [this, ChildPropertyHandle, BuildMetadataSpecifierSubMenu](const FName& SpecifierName, const bool bIsNumeric = false) { return BuildMetadataSpecifierSubMenu( TAttribute<FText>::CreateLambda([SpecifierName, ChildPropertyHandle]() { return ChildPropertyHandle.IsValid() ? FText::FromString(ChildPropertyHandle->GetMetaData(SpecifierName)) : FText::GetEmpty(); }), !bIsNumeric ? FOnVerifyTextChanged() : FOnVerifyTextChanged::CreateLambda([](const FText& InText, FText& OutMessage) -> bool { if (!InText.IsEmpty() && !InText.IsNumeric()) { OutMessage = LOCTEXT("DropDownMenuSpecifierNumericValueExpected", "Value is not numeric"); return false; } else { return true; } }), FOnTextCommitted::CreateLambda( [SpecifierName, StructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle] (const FText& CommittedText, const ETextCommit::Type CommitType) { if (CommitType != ETextCommit::OnCleared) { ApplyChangesToSinglePropertyDesc( FText::Format(LOCTEXT("DropDownMenuOnSetSpecifier", "Set metadata specifier '{0}' value"), FText::FromName(SpecifierName)), ChildPropertyHandle, StructProperty, [SpecifierName, &CommittedText](FPropertyBagPropertyDesc& Desc) { // If empty, remove the specifier if (CommittedText.IsEmpty()) { Desc.RemoveMetadata(SpecifierName); } else { Desc.SetMetaData(SpecifierName, CommittedText.ToString()); } }); } })); };
2094         Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::ToolTipName), LOCTEXT("DropDownMenuSubMenuTooltipTooltip", "Set the tooltip for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::ToolTipName), /*bInOpenSubMenuOnClick=*/true)
2100         Если (Metadata::Specifiers::SupportsClamping(*PropertyDesc))
2102           Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::ClampMinName), LOCTEXT("DropDownMenuSubMenuClampMinTooltip", "Set the min value for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::ClampMinName, /*bIsNumeric=*/true), /*bInOpenSubMenuOnClick=*/true)
2108           Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::ClampMaxName), LOCTEXT("DropDownMenuSubMenuClampMaxTooltip", "Set the max value for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::ClampMaxName, /*bIsNumeric=*/true), /*bInOpenSubMenuOnClick=*/true)
2114           Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::UIMinName), LOCTEXT("DropDownMenuSubMenuUIMinTooltip", "Set the min UI value for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::UIMinName, /*bIsNumeric=*/true), /*bInOpenSubMenuOnClick=*/true)
2120           Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::UIMaxName), LOCTEXT("DropDownMenuSubMenuUIMaxTooltip", "Set the max UI value for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::UIMaxName, /*bIsNumeric=*/true), /*bInOpenSubMenuOnClick=*/true)
2127         Если (Metadata::Specifiers::SupportsSettingUnits(*PropertyDesc))
2129           Вызывает MenuBuilder.AddSubMenu( FText::FromName(Metadata::Specifiers::UnitsName), LOCTEXT("DropDownMenuSubMenuUnitsTooltip", "Set the units descriptor for this property."), BuildGenericSpecifierSubMenu(Metadata::Specifiers::UnitsName), /*bInOpenSubMenuOnClick=*/true)
2136         Вызывает MenuBuilder.EndSection()
2141     Операция — PropertyDetailsWidget->AddSlot() .HAlign(HAlign_Right) .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SBox) .Content() [ SNew(SComboButton) .MenuContent() [ MenuBuilder.MakeWidget() ] .HasDownArrow(true) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ButtonContent() [ SNullWidget::NullWidget ] ] ]
2165   Если (EnumHasAnyFlags(ChildRowFeatures, EPropertyBagChildRowFeatures::DragAndDrop) && PropertyDesc != nullptr)
2167     Объявляет — TSharedPtr<FPropertyBagDetailsDragDropHandler> DragDropHandler = MakeShared<FPropertyBagDetailsDragDropHandler>(*PropertyDesc);
2169     Если (HierarchyData.HierarchyRoot.IsValid() && HierarchyData.HierarchyViewModel.IsValid())
2172       Объявляет — UPropertyBagHierarchyViewModel* HierarchyVM = HierarchyData.HierarchyViewModel.Get();
2173       Объявляет — TSharedPtr<FHierarchyRootViewModel> RootVM = HierarchyVM->GetHierarchyRootViewModel();
2176       Объявляет — FHierarchyElementIdentity Identity = UPropertyBagHierarchyProperty::ConstructIdentity(*PropertyDesc);
2177       Объявляет — TSharedPtr<FHierarchyElementViewModel> ElementVM = RootVM ? RootVM->FindViewModelForChild(Identity, true) : nullptr;
2179       Если (ElementVM.IsValid())
2182         Вызывает DragDropHandler->SetHierarchyElement(ElementVM)
2185         Вызывает DragDropHandler->BindCanAcceptDragDrop( FCanAcceptPropertyBagDetailsRowDropOp::CreateLambda( [ElementVM](const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone) -> TOptional<EItemDropZone> { if (!DropOp.IsValid()) { return TOptional<EItemDropZone>(); } TSharedPtr<FHierarchyElementViewModel> DraggedElementVM = DropOp->GetHierarchyElement(); if (!DraggedElementVM.IsValid()) { DropOp->SetDecoration(EPropertyBagDropState::Invalid); return TOptional<EItemDropZone>(); } FHierarchyElementViewModel::FResultWithUserFeedback Result = ElementVM->CanDropOn(DraggedElementVM, DropZone); if (Result.bResult) { TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride; if (Result.UserFeedback.IsSet()) { const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK"); DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush); } DropOp->SetDecoration(EPropertyBagDropState::Valid, MoveTemp(DecorationOverride)); return DropZone; } else { TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride; if (Result.UserFeedback.IsSet()) { const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error"); DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush); } DropOp->SetDecoration(EPropertyBagDropState::Invalid, MoveTemp(DecorationOverride)); return TOptional<EItemDropZone>(); } }))
2227         Вызывает DragDropHandler->BindOnHandleHierarchyElementDrop( FOnPropertyBagHierarchyElementDropOp::CreateLambda( [ElementVM](TSharedPtr<FHierarchyElementViewModel> DroppedElementVM, EItemDropZone DropZone) -> FReply { if (!DroppedElementVM.IsValid()) { return FReply::Unhandled(); } ElementVM->OnDroppedOn(DroppedElementVM, DropZone); return FReply::Handled(); }))
2241     Иначе
2241       Если (!HierarchyData.HierarchyRoot.IsValid())
2244         Вызывает DragDropHandler->BindCanAcceptDragDrop( FCanAcceptPropertyBagDetailsRowDropOp::CreateLambda( [PropertyDesc](const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone) -> TOptional<EItemDropZone> { if (!PropertyDesc || !DropOp.IsValid()) { DropOp->SetDecoration(EPropertyBagDropState::Invalid); return TOptional<EItemDropZone>(); } if (DropZone == EItemDropZone::OntoItem && PropertyDesc->ID != DropOp->PropertyDesc.ID) { DropOp->SetDecoration(EPropertyBagDropState::Invalid); return TOptional<EItemDropZone>(); } // No effect to drop in these cases. Either source == target, or moving source above/below target puts source in same location. if (*PropertyDesc == DropOp->PropertyDesc || (DropZone == EItemDropZone::AboveItem && DropOp->PropertyDesc.GetCachedIndex() == PropertyDesc->GetCachedIndex() - 1) || (DropZone == EItemDropZone::BelowItem && DropOp->PropertyDesc.GetCachedIndex() == PropertyDesc->GetCachedIndex() + 1)) { DropOp->SetDecoration(EPropertyBagDropState::SourceIsTarget); return TOptional<EItemDropZone>(); } DropOp->SetDecoration(EPropertyBagDropState::Valid); return DropZone; }))
2273         Вызывает DragDropHandler->BindOnHandleDragDrop( FOnPropertyBagDetailsRowDropOp::CreateLambda( [WeakSelf, PropertyDesc = *PropertyDesc, PropertyBagHandle = BagStructProperty, PropUtils = PropUtils](const FPropertyBagPropertyDesc& DroppedPropertyDesc, EItemDropZone DropZone) -> FReply { using namespace UE::StructUtils; const TSharedPtr<FPropertyBagInstanceDataDetails> DetailsSP = WeakSelf.Pin(); const UPropertyBag* ChildBagStruct = DetailsSP ? GetCommonBagStruct(DetailsSP->BagStructProperty) : nullptr; // Validate these properties are still part of the bag. if (!ChildBagStruct || !ChildBagStruct->FindPropertyDescByProperty(PropertyDesc.CachedProperty) || !ChildBagStruct->FindPropertyDescByProperty(DroppedPropertyDesc.CachedProperty)) { return FReply::Unhandled(); } EPropertyBagAlterationResult Result = EPropertyBagAlterationResult::InternalError; DetailsSP->BagStructProperty->EnumerateRawData([DropZone, &PropertyDesc, &DroppedPropertyDesc, &Result](void* RawData, const int32 /*DataIndex*/, const int32 /*NumData*/) { if (FInstancedPropertyBag* PropertyBag = RawData ? static_cast<FInstancedPropertyBag*>(RawData) : nullptr) { Result = PropertyBag->ReorderProperty(DroppedPropertyDesc.Name, PropertyDesc.Name, DropZone == EItemDropZone::AboveItem); } return true; }); if (Result == EPropertyBagAlterationResult::Success) { ApplyChangesToSinglePropertyDesc( LOCTEXT("DragDropReorderProperties", "Reordered properties"), DroppedPropertyDesc, PropertyBagHandle, [PropertyDesc](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, Metadata::GetCategory(PropertyDesc)); }); return FReply::Handled(); } else { return FReply::Unhandled(); } }))
2322     Вызывает ChildRow.DragDropHandler(DragDropHandler)
2325     Записывает в NameWidget значение SNew(StructUtilsEditor::SDraggableBox) .DragDropHandler(DragDropHandler) .RequireDirectHover(true) .Content() [ PropertyDetailsWidget ]
2334     Записывает в PropertyValueWidget значение SNew(StructUtilsEditor::SDraggableBox) .DragDropHandler(DragDropHandler) .RequireDirectHover(true) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() [ PropertyValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1) [ SNullWidget::NullWidget ] ]
2355   Иначе
2358     Записывает в NameWidget значение PropertyDetailsWidget
2363 Операция — ChildRow .IsEnabled(bEditable) .CustomWidget(/*bShowChildren=*/true) .NameContent() .HAlign(HAlign_Fill) [ NameWidget.ToSharedRef() ] .ValueContent() .HAlign(HAlign_Fill) [ PropertyValueWidget.ToSharedRef() ]
```

<a id="sym-1106264"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1571 · function

```
bool FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22202()
```

Лямбда AST · строки 1571–1577

```
1570 Захват лямбды — [WeakSelf, ChildPropertyHandle]
1572 Если (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin())
1574   Возвращает Self->IsPropertyOverridden(ChildPropertyHandle) == EPropertyOverrideState::Yes
1576 Возвращает true
```

<a id="sym-1106265"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1580 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22302(bool bNewValue)
```

Лямбда AST · строки 1580–1585

```
1579 Захват лямбды — [WeakSelf, ChildPropertyHandle]
1581 Если (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin())
1583   Вызывает Self->SetPropertyOverride(ChildPropertyHandle, bNewValue)
```

<a id="sym-1106266"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1590 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22402(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 1590–1596

```
1589 Захват лямбды — [WeakSelf]
1591 Если (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin())
1593   Возвращает !Self->IsDefaultValue(PropertyHandle)
1595 Возвращает false
```

<a id="sym-1106267"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1598 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22502(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 1598–1603

```
1597 Захват лямбды — [WeakSelf]
1599 Если (const TSharedPtr<FPropertyBagInstanceDataDetails> Self = WeakSelf.Pin())
1601   Вызывает Self->ResetToDefault(PropertyHandle)
```

<a id="sym-1106268"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1625 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22602()
```

Лямбда AST · строки 1625–1627

```
1624 Захват лямбды — [WarningOnProperty]
1626 Возвращает WarningOnProperty.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1106269"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1649 · function

```
FText FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22702()
```

Лямбда AST · строки 1649–1653

```
1648 Захват лямбды — [ChildPropertyHandle]
1650 Возвращает ChildPropertyHandle->HasMetaData(Metadata::Specifiers::ToolTipName) ? FText::FromString(ChildPropertyHandle->GetMetaData(Metadata::Specifiers::ToolTipName)) : FText::GetEmpty()
```

<a id="sym-1106270"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1658 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22802()
```

Лямбда AST · строки 1658–1661

```
1657 Захват лямбды — [ChildPropertyHandle]
1659 Объявляет — const FName PropertyName = Private::GetPropertyNameSafe(ChildPropertyHandle);
1660 Возвращает FText::FromName(PropertyName)
```

<a id="sym-1106271"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1663 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22902(const FText& InText, FText& OutErrorMessage)
```

Лямбда AST · строки 1663–1701

```
1662 Захват лямбды — [BagStructProperty = BagStructProperty, ChildPropertyHandle]
1664 Если (InText.IsEmpty())
1666   Записывает в OutErrorMessage значение LOCTEXT("InlineEmptyPropertyName", "Name is empty")
1667   Возвращает false
1671 Если (!FInstancedPropertyBag::IsPropertyNameValid(InText.ToString()))
1673   Записывает в OutErrorMessage значение LOCTEXT("InlineInvalidPropertyName", "Invalid character(s)")
1674   Возвращает false
1677 Объявляет — const FName OldName = Private::GetPropertyNameSafe(ChildPropertyHandle);
1679 Если (InText.ToString().Equals(OldName.ToString()))
1681   Возвращает true
1685 Объявляет — const FName NewName = FInstancedPropertyBag::SanitizePropertyName(InText.ToString());
1688 Если (NewName == OldName)
1690   Возвращает true
1693 Если (!Private::IsUniqueName(NewName, OldName, BagStructProperty))
1695   Записывает в OutErrorMessage значение LOCTEXT("InlinePropertyUniqueName", "Property must have unique name")
1696   Возвращает false
1700 Возвращает true
```

<a id="sym-1106272"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1703 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02(const FText& InNewText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1703–1733

```
1702 Захват лямбды — [BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
1704 Если (InCommitType == ETextCommit::OnCleared)
1706   Завершает вызов без значения
1709 Объявляет — const FName NewName = FInstancedPropertyBag::SanitizePropertyName(InNewText.ToString());
1710 Объявляет — const FName OldName = Private::GetPropertyNameSafe(ChildPropertyHandle);
1712 Если (NewName == OldName)
1714   Завершает вызов без значения
1717 Если (!ensureMsgf(Private::IsUniqueName(NewName, OldName, BagStructProperty), TEXT("Should have already been addressed in OnVerifyTextChanged.")))
1719   Завершает вызов без значения
1722 Вызывает ApplyChangesToPropertyDescs( FText::Format(LOCTEXT("OnPropertyNameChanged", "Change property name: {0} -> {1}"), FText::FromName(OldName), FText::FromName(NewName)), BagStructProperty, [&NewName, &ChildPropertyHandle](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { const FProperty* Property = ChildPropertyHandle->GetProperty(); if (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; })) { Desc->Name = NewName; } })
```

<a id="sym-1106273"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02::__anon8bf0e1b22b02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1726 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02::__anon8bf0e1b22b02(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 1726–1732

```
1725 Захват лямбды — [&NewName, &ChildPropertyHandle]
1727 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
1728 Если (FPropertyBagPropertyDesc* Desc = PropertyDescs.FindByPredicate([Property](const FPropertyBagPropertyDesc& Desc) { return Desc.CachedProperty == Property; }))
1730   Записывает в Desc->Name значение NewName
```

<a id="sym-1106274"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02::__anon8bf0e1b22b02::__anon8bf0e1b22c02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1728 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22a02::__anon8bf0e1b22b02::__anon8bf0e1b22c02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 1728–1728

```
1728 Захват лямбды — [Property]
1728 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1106275"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22d02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1799 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22d02()
```

Лямбда AST · строки 1799–1820

```
1798 Захват лямбды — [ChildPropertyHandle, BagStructProperty = BagStructProperty, PropUtils = PropUtils]
1800 Объявляет — FProperty* Property = ChildPropertyHandle->GetProperty();
1801 Вызывает ApplyChangesToSinglePropertyDesc( LOCTEXT("OnPropertyAccessSpecifierChanged", "Set access specifier."), ChildPropertyHandle, BagStructProperty, [Property, BagStructProperty](FPropertyBagPropertyDesc& Desc) { const bool bIsPrivate = !Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic); Desc.PropertyFlags &= ~CPF_NativeAccessSpecifiers; if (bIsPrivate) { Desc.PropertyFlags |= CPF_NativeAccessSpecifierPublic; } else { Desc.PropertyFlags |= CPF_NativeAccessSpecifierPrivate; } })
1819 Возвращает FReply::Handled()
```

<a id="sym-1106276"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22d02::__anon8bf0e1b22e02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1806 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22d02::__anon8bf0e1b22e02(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 1806–1817

```
1805 Захват лямбды — [Property, BagStructProperty]
1807 Объявляет — const bool bIsPrivate = !Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic);
1808 Обновляет Desc.PropertyFlags операцией &= с ~CPF_NativeAccessSpecifiers
1809 Если (bIsPrivate)
1811   Обновляет Desc.PropertyFlags операцией |= с CPF_NativeAccessSpecifierPublic
1813 Иначе
1815   Обновляет Desc.PropertyFlags операцией |= с CPF_NativeAccessSpecifierPrivate
```

<a id="sym-1106277"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22f02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1827 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b22f02()
```

Лямбда AST · строки 1827–1839

```
1826 Захват лямбды — [ChildPropertyHandle]
1828 Вызывает check(ChildPropertyHandle)
1829 Если (const FProperty* Property = ChildPropertyHandle->GetProperty())
1832   Если (Property->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
1834     Возвращает FAppStyle::Get().GetBrush("Icons.Visible")
1838 Возвращает FAppStyle::Get().GetBrush("Icons.Hidden")
```

<a id="sym-1106278"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23002

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1882 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23002()
```

Лямбда AST · строки 1882–1887

```
1881 Захват лямбды — [NameWidgetWeak = EditableInlineNameWidget.ToWeakPtr()]
1883 Если (TSharedPtr<SInlineEditableTextBlock> NameWidget = NameWidgetWeak.Pin())
1885   Вызывает NameWidget->EnterEditingMode()
```

<a id="sym-1106279"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1897 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23102()
```

Лямбда AST · строки 1897–1899

```
1896 Захват лямбды — [BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
1898 Вызывает Private::DeleteProperty(BagStructProperty, ChildPropertyHandle, PropUtils)
```

<a id="sym-1106280"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1915 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23202()
```

Лямбда AST · строки 1915–1917

```
1914 Захват лямбды — [this, PropertyDesc]
1916 Вызывает HierarchyData.OnNavigateToHierarchyPropertyRequestedDelegate.Execute(*PropertyDesc)
```

<a id="sym-1106281"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1930 · function

```
FNewMenuDelegate FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23302( TAttribute<FText>&& TextAttribute, FOnVerifyTextChanged&& OnVerifyTextDelegate, FOnTextCommitted&& OnTextCommittedDelegate)
```

Лямбда AST · строки 1930–1955

```
1926 Захват лямбды — []
1931 Объявляет — TSharedRef<SWidget> TextBox = SNew(SMultiLineEditableTextBox) .WrapTextAt(400) .Text(MoveTemp(TextAttribute)) .OnVerifyTextChanged(MoveTemp(OnVerifyTextDelegate)) .OnTextCommitted(OnTextCommittedDelegate);
1937 Возвращает FNewMenuDelegate::CreateLambda( [TextBox](FMenuBuilder& OutMenuBuilder) { OutMenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .MinWidth(Constants::MinSubMenuTextBoxWidth) .MaxWidth(Constants::MaxSubMenuTextBoxWidth) .Padding(Constants::SubMenuTextBoxPadding, 0) .AutoWidth() [ TextBox ], FText::GetEmpty(), /*bNoIndent=*/true, /*bInSearchable=*/true); })
```

<a id="sym-1106282"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23302::__anon8bf0e1b23402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1939 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23302::__anon8bf0e1b23402(FMenuBuilder& OutMenuBuilder)
```

Лямбда AST · строки 1939–1954

```
1938 Захват лямбды — [TextBox]
1940 Вызывает OutMenuBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .MinWidth(Constants::MinSubMenuTextBoxWidth) .MaxWidth(Constants::MaxSubMenuTextBoxWidth) .Padding(Constants::SubMenuTextBoxPadding, 0) .AutoWidth() [ TextBox ], FText::GetEmpty(), /*bNoIndent=*/true, /*bInSearchable=*/true)
```

<a id="sym-1106283"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1969 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23502()
```

Лямбда AST · строки 1969–1978

```
1968 Захват лямбды — [ChildPropertyHandle, StructProperty = BagStructProperty, PropUtils = PropUtils]
1970 Вызывает ApplyChangesToSinglePropertyDesc( LOCTEXT("DropDownMenuOnCategoryCleared", "Clear property category"), ChildPropertyHandle, StructProperty, [](FPropertyBagPropertyDesc& Desc) { Metadata::RemoveCategory(Desc); })
```

<a id="sym-1106284"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23502::__anon8bf0e1b23602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1975 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23502::__anon8bf0e1b23602(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 1975–1977

```
1974 Захват лямбды — []
1976 Вызывает Metadata::RemoveCategory(Desc)
```

<a id="sym-1106285"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1982 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23702(const FText& InText, FText& OutMessage)
```

Лямбда AST · строки 1982–1992

```
1981 Захват лямбды — []
1983 Если (InText.ToString().Len() > Constants::MaxCategoryLength)
1985   Записывает в OutMessage значение LOCTEXT("DropDownMenuInvalidCategoryName", "Invalid category name")
1986   Возвращает false
1988 Иначе
1990   Возвращает true
```

<a id="sym-1106286"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 1999 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23802()
```

Лямбда AST · строки 1999–2007

```
1998 Захват лямбды — [ChildPropertyHandle]
2000 Объявляет — FText GroupLabel = FText::FromString("");
2001 Если (ChildPropertyHandle && ChildPropertyHandle->HasMetaData(Metadata::CategoryName))
2003   Записывает в GroupLabel значение FText::FromString(ChildPropertyHandle->GetMetaData(Metadata::CategoryName))
2006 Возвращает GroupLabel
```

<a id="sym-1106287"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2009 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23902(const FText& InText, FText& OutMessage)
```

Лямбда AST · строки 2009–2019

```
2008 Захват лямбды — []
2010 Если (InText.ToString().Len() > Constants::MaxCategoryLength)
2012   Записывает в OutMessage значение LOCTEXT("DropDownMenuInvalidCategoryName", "Invalid category name")
2013   Возвращает false
2015 Иначе
2017   Возвращает true
```

<a id="sym-1106288"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2022 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23a02(const FText& CommittedText, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 2022–2034

```
2021 Захват лямбды — [StructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
2023 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
2025   Вызывает ApplyChangesToSinglePropertyDesc( LOCTEXT("DropDownMenuOnCategoryEdited", "Edit property category"), ChildPropertyHandle, StructProperty, [&CommittedText](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, CommittedText.ToString()); })
```

<a id="sym-1106289"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23a02::__anon8bf0e1b23b02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2030 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23a02::__anon8bf0e1b23b02(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 2030–2032

```
2029 Захват лямбды — [&CommittedText]
2031 Вызывает Metadata::SetCategory(Desc, CommittedText.ToString())
```

<a id="sym-1106290"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2046 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02(const FName& SpecifierName, const bool bIsNumeric = false)
```

Лямбда AST · строки 2046–2092

```
2045 Захват лямбды — [this, ChildPropertyHandle, BuildMetadataSpecifierSubMenu]
2047 Возвращает BuildMetadataSpecifierSubMenu( TAttribute<FText>::CreateLambda([SpecifierName, ChildPropertyHandle]() { return ChildPropertyHandle.IsValid() ? FText::FromString(ChildPropertyHandle->GetMetaData(SpecifierName)) : FText::GetEmpty(); }), !bIsNumeric ? FOnVerifyTextChanged() : FOnVerifyTextChanged::CreateLambda([](const FText& InText, FText& OutMessage) -> bool { if (!InText.IsEmpty() && !InText.IsNumeric()) { OutMessage = LOCTEXT("DropDownMenuSpecifierNumericValueExpected", "Value is not numeric"); return false; } else { return true; } }), FOnTextCommitted::CreateLambda( [SpecifierName, StructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle] (const FText& CommittedText, const ETextCommit::Type CommitType) { if (CommitType != ETextCommit::OnCleared) { ApplyChangesToSinglePropertyDesc( FText::Format(LOCTEXT("DropDownMenuOnSetSpecifier", "Set metadata specifier '{0}' value"), FText::FromName(SpecifierName)), ChildPropertyHandle, StructProperty, [SpecifierName, &CommittedText](FPropertyBagPropertyDesc& Desc) { // If empty, remove the specifier if (CommittedText.IsEmpty()) { Desc.RemoveMetadata(SpecifierName); } else { Desc.SetMetaData(SpecifierName, CommittedText.ToString()); } }); } }))
```

<a id="sym-1106291"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23d02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2049 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23d02()
```

Лямбда AST · строки 2049–2053

```
2048 Захват лямбды — [SpecifierName, ChildPropertyHandle]
2050 Возвращает ChildPropertyHandle.IsValid() ? FText::FromString(ChildPropertyHandle->GetMetaData(SpecifierName)) : FText::GetEmpty()
```

<a id="sym-1106292"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23e02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2057 · function

```
bool FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23e02(const FText& InText, FText& OutMessage)
```

Лямбда AST · строки 2057–2067

```
2056 Захват лямбды — []
2058 Если (!InText.IsEmpty() && !InText.IsNumeric())
2060   Записывает в OutMessage значение LOCTEXT("DropDownMenuSpecifierNumericValueExpected", "Value is not numeric")
2061   Возвращает false
2063 Иначе
2065   Возвращает true
```

<a id="sym-1106293"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23f02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2071 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23f02(const FText& CommittedText, const ETextCommit::Type CommitType)
```

Лямбда AST · строки 2071–2091

```
2069 Захват лямбды — [SpecifierName, StructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
2072 Если (CommitType != ETextCommit::OnCleared)
2074   Вызывает ApplyChangesToSinglePropertyDesc( FText::Format(LOCTEXT("DropDownMenuOnSetSpecifier", "Set metadata specifier '{0}' value"), FText::FromName(SpecifierName)), ChildPropertyHandle, StructProperty, [SpecifierName, &CommittedText](FPropertyBagPropertyDesc& Desc) { // If empty, remove the specifier if (CommittedText.IsEmpty()) { Desc.RemoveMetadata(SpecifierName); } else { Desc.SetMetaData(SpecifierName, CommittedText.ToString()); } })
```

<a id="sym-1106294"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23f02::__anon8bf0e1b24002

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2079 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b23c02::__anon8bf0e1b23f02::__anon8bf0e1b24002(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 2079–2089

```
2078 Захват лямбды — [SpecifierName, &CommittedText]
2081 Если (CommittedText.IsEmpty())
2083   Вызывает Desc.RemoveMetadata(SpecifierName)
2085 Иначе
2087   Вызывает Desc.SetMetaData(SpecifierName, CommittedText.ToString())
```

<a id="sym-1106295"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2188 · function

```
TOptional<EItemDropZone> FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24102(const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone)
```

Лямбда AST · строки 2188–2224

```
2187 Захват лямбды — [ElementVM]
2189 Если (!DropOp.IsValid())
2191   Возвращает TOptional<EItemDropZone>()
2194 Объявляет — TSharedPtr<FHierarchyElementViewModel> DraggedElementVM = DropOp->GetHierarchyElement();
2195 Если (!DraggedElementVM.IsValid())
2197   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Invalid)
2198   Возвращает TOptional<EItemDropZone>()
2201 Объявляет — FHierarchyElementViewModel::FResultWithUserFeedback Result = ElementVM->CanDropOn(DraggedElementVM, DropZone);
2202 Если (Result.bResult)
2204   Объявляет — TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride;
2205   Если (Result.UserFeedback.IsSet())
2207     Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK");
2208     Вызывает DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush)
2210   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Valid, MoveTemp(DecorationOverride))
2211   Возвращает DropZone
2213 Иначе
2215   Объявляет — TOptional<FPropertyBagDetailsDragDropOp::FDecoration> DecorationOverride;
2216   Если (Result.UserFeedback.IsSet())
2218     Объявляет — const FSlateBrush* Brush = FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error");
2219     Вызывает DecorationOverride.Emplace(Result.UserFeedback.GetValue(), Brush)
2221   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Invalid, MoveTemp(DecorationOverride))
2222   Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1106296"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2230 · function

```
FReply FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24202(TSharedPtr<FHierarchyElementViewModel> DroppedElementVM, EItemDropZone DropZone)
```

Лямбда AST · строки 2230–2238

```
2229 Захват лямбды — [ElementVM]
2231 Если (!DroppedElementVM.IsValid())
2233   Возвращает FReply::Unhandled()
2236 Вызывает ElementVM->OnDroppedOn(DroppedElementVM, DropZone)
2237 Возвращает FReply::Handled()
```

<a id="sym-1106297"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2247 · function

```
TOptional<EItemDropZone> FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24302(const TSharedPtr<FPropertyBagDetailsDragDropOp>& DropOp, EItemDropZone DropZone)
```

Лямбда AST · строки 2247–2271

```
2246 Захват лямбды — [PropertyDesc]
2248 Если (!PropertyDesc || !DropOp.IsValid())
2250   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Invalid)
2251   Возвращает TOptional<EItemDropZone>()
2254 Если (DropZone == EItemDropZone::OntoItem && PropertyDesc->ID != DropOp->PropertyDesc.ID)
2256   Вызывает DropOp->SetDecoration(EPropertyBagDropState::Invalid)
2257   Возвращает TOptional<EItemDropZone>()
2261 Если (*PropertyDesc == DropOp->PropertyDesc || (DropZone == EItemDropZone::AboveItem && DropOp->PropertyDesc.GetCachedIndex() == PropertyDesc->GetCachedIndex() - 1) || (DropZone == EItemDropZone::BelowItem && DropOp->PropertyDesc.GetCachedIndex() == PropertyDesc->GetCachedIndex() + 1))
2265   Вызывает DropOp->SetDecoration(EPropertyBagDropState::SourceIsTarget)
2266   Возвращает TOptional<EItemDropZone>()
2269 Вызывает DropOp->SetDecoration(EPropertyBagDropState::Valid)
2270 Возвращает DropZone
```

<a id="sym-1106298"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2276 · function

```
FReply FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402(const FPropertyBagPropertyDesc& DroppedPropertyDesc, EItemDropZone DropZone)
```

Лямбда AST · строки 2276–2318

```
2275 Захват лямбды — [WeakSelf, PropertyDesc = *PropertyDesc, PropertyBagHandle = BagStructProperty, PropUtils = PropUtils]
2277 Объявляет — using namespace UE::StructUtils;
2279 Объявляет — const TSharedPtr<FPropertyBagInstanceDataDetails> DetailsSP = WeakSelf.Pin();
2280 Объявляет — const UPropertyBag* ChildBagStruct = DetailsSP ? GetCommonBagStruct(DetailsSP->BagStructProperty) : nullptr;
2282 Если (!ChildBagStruct || !ChildBagStruct->FindPropertyDescByProperty(PropertyDesc.CachedProperty) || !ChildBagStruct->FindPropertyDescByProperty(DroppedPropertyDesc.CachedProperty))
2286   Возвращает FReply::Unhandled()
2289 Объявляет — EPropertyBagAlterationResult Result = EPropertyBagAlterationResult::InternalError;
2291 Вызывает DetailsSP->BagStructProperty->EnumerateRawData([DropZone, &PropertyDesc, &DroppedPropertyDesc, &Result](void* RawData, const int32 /*DataIndex*/, const int32 /*NumData*/) { if (FInstancedPropertyBag* PropertyBag = RawData ? static_cast<FInstancedPropertyBag*>(RawData) : nullptr) { Result = PropertyBag->ReorderProperty(DroppedPropertyDesc.Name, PropertyDesc.Name, DropZone == EItemDropZone::AboveItem); } return true; })
2301 Если (Result == EPropertyBagAlterationResult::Success)
2303   Вызывает ApplyChangesToSinglePropertyDesc( LOCTEXT("DragDropReorderProperties", "Reordered properties"), DroppedPropertyDesc, PropertyBagHandle, [PropertyDesc](FPropertyBagPropertyDesc& Desc) { Metadata::SetCategory(Desc, Metadata::GetCategory(PropertyDesc)); })
2312   Возвращает FReply::Handled()
2314 Иначе
2316   Возвращает FReply::Unhandled()
```

<a id="sym-1106299"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402::__anon8bf0e1b24502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2292 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402::__anon8bf0e1b24502(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 2292–2299

```
2291 Захват лямбды — [DropZone, &PropertyDesc, &DroppedPropertyDesc, &Result]
2293 Если (FInstancedPropertyBag* PropertyBag = RawData ? static_cast<FInstancedPropertyBag*>(RawData) : nullptr)
2295   Записывает в Result значение PropertyBag->ReorderProperty(DroppedPropertyDesc.Name, PropertyDesc.Name, DropZone == EItemDropZone::AboveItem)
2298 Возвращает true
```

<a id="sym-1106300"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402::__anon8bf0e1b24602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2308 · function

```
FPropertyBagInstanceDataDetails::OnChildRowAdded::__anon8bf0e1b24402::__anon8bf0e1b24602(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 2308–2310

```
2307 Захват лямбды — [PropertyDesc]
2309 Вызывает Metadata::SetCategory(Desc, Metadata::GetCategory(PropertyDesc))
```

<a id="sym-1106301"></a>

## FPropertyBagInstanceDataDetails::IsPropertyOverridden

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2378 · function

```
FPropertyBagInstanceDataDetails::EPropertyOverrideState FPropertyBagInstanceDataDetails::IsPropertyOverridden(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

AST · строки 2378–2420

```
2380 Если (!ChildPropertyHandle)
2382   Возвращает EPropertyOverrideState::Undetermined
2385 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
2386 Если (!Property)
2388   Возвращает EPropertyOverrideState::Undetermined
2391 Объявляет — int32 NumValues = 0;
2392 Объявляет — int32 NumOverrides = 0;
2394 Вызывает EnumeratePropertyBags(BagStructProperty, [Property, &NumValues, &NumOverrides] (const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider) { NumValues++; if (const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct()) { const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property); if (PropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID)) { NumOverrides++; } } return true; })
2411 Если (NumOverrides == 0)
2413   Возвращает EPropertyOverrideState::No
2415 Иначе
2415   Если (NumOverrides == NumValues)
2417     Возвращает EPropertyOverrideState::Yes
2419 Возвращает EPropertyOverrideState::Undetermined
```

<a id="sym-1106302"></a>

## FPropertyBagInstanceDataDetails::IsPropertyOverridden::__anon8bf0e1b24702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2397 · function

```
FPropertyBagInstanceDataDetails::IsPropertyOverridden::__anon8bf0e1b24702(const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider)
```

Лямбда AST · строки 2397–2409

```
2395 Захват лямбды — [Property, &NumValues, &NumOverrides]
2398 Операция — NumValues++
2399 Если (const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct())
2401   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property);
2402   Если (PropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID))
2404     Операция — NumOverrides++
2408 Возвращает true
```

<a id="sym-1106303"></a>

## FPropertyBagInstanceDataDetails::SetPropertyOverride

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2422 · function

```
void FPropertyBagInstanceDataDetails::SetPropertyOverride(TSharedPtr<IPropertyHandle> ChildPropertyHandle,const bool bIsOverridden)
```

AST · строки 2422–2453

```
2424 Если (!ChildPropertyHandle)
2426   Завершает вызов без значения
2429 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
2430 Вызывает check(Property)
2432 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("OverrideChange", "Change Override for {0}"), FText::FromName(ChildPropertyHandle->GetProperty()->GetFName())));
2434 Вызывает PreChangeOverrides()
2436 Вызывает EnumeratePropertyBags( BagStructProperty, [Property, bIsOverridden] (const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider) { if (const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct()) { if (const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property)) { OverrideProvider.SetPropertyOverride(PropertyDesc->ID, bIsOverridden); } } return true; })
2452 Вызывает PostChangeOverrides()
```

<a id="sym-1106304"></a>

## FPropertyBagInstanceDataDetails::SetPropertyOverride::__anon8bf0e1b24802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2440 · function

```
FPropertyBagInstanceDataDetails::SetPropertyOverride::__anon8bf0e1b24802(const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider)
```

Лямбда AST · строки 2440–2450

```
2438 Захват лямбды — [Property, bIsOverridden]
2441 Если (const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct())
2443   Если (const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property))
2445     Вызывает OverrideProvider.SetPropertyOverride(PropertyDesc->ID, bIsOverridden)
2449 Возвращает true
```

<a id="sym-1106305"></a>

## FPropertyBagInstanceDataDetails::IsDefaultValue

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2455 · function

```
bool FPropertyBagInstanceDataDetails::IsDefaultValue(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

AST · строки 2455–2502

```
2457 Если (!ChildPropertyHandle)
2459   Возвращает true
2462 Объявляет — int32 NumValues = 0;
2463 Объявляет — int32 NumOverridden = 0;
2464 Объявляет — int32 NumIdentical = 0;
2466 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
2467 Вызывает check(Property)
2469 Вызывает EnumeratePropertyBags( BagStructProperty, [Property, &NumValues, &NumOverridden, &NumIdentical] (const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider) { NumValues++; const UPropertyBag* DefaultBag = DefaultPropertyBag.GetPropertyBagStruct(); const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct(); if (Bag && DefaultBag) { const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property); const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultBag->FindPropertyDescByProperty(Property); if (PropertyDesc && DefaultPropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID)) { NumOverridden++; if (UE::StructUtils::Private::ArePropertiesIdentical(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, PropertyBag)) { NumIdentical++; } } } return true; })
2496 Если (NumOverridden == NumIdentical)
2498   Возвращает true
2501 Возвращает false
```

<a id="sym-1106306"></a>

## FPropertyBagInstanceDataDetails::IsDefaultValue::__anon8bf0e1b24902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2473 · function

```
FPropertyBagInstanceDataDetails::IsDefaultValue::__anon8bf0e1b24902(const FInstancedPropertyBag& DefaultPropertyBag, const FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider)
```

Лямбда AST · строки 2473–2494

```
2471 Захват лямбды — [Property, &NumValues, &NumOverridden, &NumIdentical]
2474 Операция — NumValues++
2476 Объявляет — const UPropertyBag* DefaultBag = DefaultPropertyBag.GetPropertyBagStruct();
2477 Объявляет — const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct();
2478 Если (Bag && DefaultBag)
2480   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property);
2481   Объявляет — const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultBag->FindPropertyDescByProperty(Property);
2482   Если (PropertyDesc && DefaultPropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID))
2486     Операция — NumOverridden++
2487     Если (UE::StructUtils::Private::ArePropertiesIdentical(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, PropertyBag))
2489       Операция — NumIdentical++
2493 Возвращает true
```

<a id="sym-1106307"></a>

## FPropertyBagInstanceDataDetails::ResetToDefault

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2504 · function

```
void FPropertyBagInstanceDataDetails::ResetToDefault(TSharedPtr<IPropertyHandle> ChildPropertyHandle)
```

AST · строки 2504–2540

```
2506 Если (!ChildPropertyHandle)
2508   Завершает вызов без значения
2511 Объявляет — const FProperty* Property = ChildPropertyHandle->GetProperty();
2512 Вызывает check(Property)
2514 Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("ResetToDefault", "Reset {0} to default value"), FText::FromName(ChildPropertyHandle->GetProperty()->GetFName())));
2515 Вызывает ChildPropertyHandle->NotifyPreChange()
2517 Вызывает EnumeratePropertyBags( BagStructProperty, [Property] (const FInstancedPropertyBag& DefaultPropertyBag, FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider) { const UPropertyBag* DefaultBag = DefaultPropertyBag.GetPropertyBagStruct(); const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct(); if (Bag && DefaultBag) { const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property); const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultBag->FindPropertyDescByProperty(Property); if (PropertyDesc && DefaultPropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID)) { UE::StructUtils::Private::CopyPropertyValue(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, PropertyBag); } } return true; })
2538 Вызывает ChildPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
2539 Вызывает ChildPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1106308"></a>

## FPropertyBagInstanceDataDetails::ResetToDefault::__anon8bf0e1b24a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2521 · function

```
FPropertyBagInstanceDataDetails::ResetToDefault::__anon8bf0e1b24a02(const FInstancedPropertyBag& DefaultPropertyBag, FInstancedPropertyBag& PropertyBag, const IPropertyBagOverrideProvider& OverrideProvider)
```

Лямбда AST · строки 2521–2536

```
2519 Захват лямбды — [Property]
2522 Объявляет — const UPropertyBag* DefaultBag = DefaultPropertyBag.GetPropertyBagStruct();
2523 Объявляет — const UPropertyBag* Bag = PropertyBag.GetPropertyBagStruct();
2524 Если (Bag && DefaultBag)
2526   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = Bag->FindPropertyDescByProperty(Property);
2527   Объявляет — const FPropertyBagPropertyDesc* DefaultPropertyDesc = DefaultBag->FindPropertyDescByProperty(Property);
2528   Если (PropertyDesc && DefaultPropertyDesc && OverrideProvider.IsPropertyOverridden(PropertyDesc->ID))
2532     Вызывает UE::StructUtils::Private::CopyPropertyValue(DefaultPropertyDesc, DefaultPropertyBag, PropertyDesc, PropertyBag)
2535 Возвращает true
```

<a id="sym-1106309"></a>

## FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2542 · function

```
EVisibility FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

AST · строки 2542–2564

```
2544 Если (bShouldShowAdvanced)
2546   Возвращает EVisibility::Visible
2552 Если (const TWeakObjectPtr<const UPropertyBagHierarchyProperty>* Property = HierarchyData.PropertyPathPropertyMap.Find(FString(ChildPropertyHandle->GetPropertyPath())))
2554   Если (Property != nullptr && Property->IsValid())
2556     Если (const FPropertyBagPropertyMetadata_Common* CommonMetaData = (*Property)->FindPropertyMetaDataOfType<FPropertyBagPropertyMetadata_Common>())
2558       Возвращает CommonMetaData->bAdvanced ? EVisibility::Collapsed : EVisibility::Visible
2563 Возвращает EVisibility::Visible
```

<a id="sym-1106310"></a>

## FPropertyBagInstanceDataDetails::GetActiveHierarchySection

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2566 · function

```
TWeakObjectPtr<const UHierarchySection> FPropertyBagInstanceDataDetails::GetActiveHierarchySection() const
```

AST · строки 2566–2569

```
2568 Возвращает HierarchyData.ActiveHierarchySection
```

<a id="sym-1106311"></a>

## FPropertyBagInstanceDataDetails::GetHierarchyPropertyHandleMap

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2571 · function

```
const TMap<TObjectKey<const UPropertyBagHierarchyProperty>,TSharedPtr<IPropertyHandle>> & FPropertyBagInstanceDataDetails::GetHierarchyPropertyHandleMap() const
```

Границы Ctags · строки 2571–2574

```
2573 Возвращает HierarchyData.HierarchyPropertyHandleMap
```

<a id="sym-1106312"></a>

## FPropertyBagInstanceDataDetails::GetHierarchyViewModel

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2576 · function

```
UPropertyBagHierarchyViewModel * FPropertyBagInstanceDataDetails::GetHierarchyViewModel() const
```

Возвращает результат HierarchyData.HierarchyViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2576–2579

```
2578 Возвращает HierarchyData.HierarchyViewModel.Get()
```

<a id="sym-1106313"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2581 · function

```
TSharedRef<SWidget> FPropertyBagInstanceDataDetails::OnPropertyNameContent(TSharedPtr<IPropertyHandle> ChildPropertyHandle,TSharedPtr<SInlineEditableTextBlock> InlineWidget) const
```

AST · строки 2581–2660

```
2583 Объявляет — constexpr bool bInShouldCloseWindowAfterMenuSelection = true;
2584 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
2586 Объявляет — auto MoveProperty = [PropertyBagHandle = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle](const int32 Delta) { if (!PropertyBagHandle || !PropertyBagHandle->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle()) { return; } UE::StructUtils::ApplyChangesToPropertyDescs( LOCTEXT("OnPropertyMoved", "Move Property"), PropertyBagHandle, [&ChildPropertyHandle, &Delta](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { // Move if (PropertyDescs.Num() > 1) { const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr; const int32 PropertyIndex = PropertyDescs.IndexOfByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; }); if (PropertyIndex != INDEX_NONE) { const int32 NewPropertyIndex = FMath::Clamp(PropertyIndex + Delta, 0, PropertyDescs.Num() - 1); PropertyDescs.Swap(PropertyIndex, NewPropertyIndex); } } }); };
2610 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) .Padding(FMargin(12, 0, 12, 0)) [ UE::StructUtils::CreateTypeSelectionWidget(ChildPropertyHandle, BagStructProperty, PropUtils, SPinTypeSelector::ESelectorType::Full, bAllowContainers, GetPropertyBagSchemaClass()) ], FText::GetEmpty())
2624 Вызывает MenuBuilder.AddSeparator()
2626 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Rename", "Rename"), LOCTEXT("Rename_ToolTip", "Rename property"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([InlineWidget]() { InlineWidget->EnterEditingMode(); })) )
2633 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Remove", "Remove"), LOCTEXT("Remove_ToolTip", "Remove property"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateLambda([BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]() { UE::StructUtils::Private::DeleteProperty(BagStructProperty, ChildPropertyHandle, PropUtils); })) )
2643 Вызывает MenuBuilder.AddSeparator()
2645 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveUp", "Move Up"), LOCTEXT("MoveUp_ToolTip", "Move property up in the list"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowUp"), FUIAction(FExecuteAction::CreateLambda(MoveProperty, -1)) )
2652 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveDown", "Move Down"), LOCTEXT("MoveDown_ToolTip", "Move property down in the list"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowDown"), FUIAction(FExecuteAction::CreateLambda(MoveProperty, +1)) )
2659 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1106314"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2587 · function

```
FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02(const int32 Delta)
```

Лямбда AST · строки 2587–2608

```
2586 Захват лямбды — [PropertyBagHandle = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
2588 Если (!PropertyBagHandle || !PropertyBagHandle->IsValidHandle() || !ChildPropertyHandle || !ChildPropertyHandle->IsValidHandle())
2590   Завершает вызов без значения
2593 Вызывает UE::StructUtils::ApplyChangesToPropertyDescs( LOCTEXT("OnPropertyMoved", "Move Property"), PropertyBagHandle, [&ChildPropertyHandle, &Delta](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { // Move if (PropertyDescs.Num() > 1) { const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr; const int32 PropertyIndex = PropertyDescs.IndexOfByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; }); if (PropertyIndex != INDEX_NONE) { const int32 NewPropertyIndex = FMath::Clamp(PropertyIndex + Delta, 0, PropertyDescs.Num() - 1); PropertyDescs.Swap(PropertyIndex, NewPropertyIndex); } } })
```

<a id="sym-1106315"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02::__anon8bf0e1b24c02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2595 · function

```
FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02::__anon8bf0e1b24c02(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 2595–2607

```
2594 Захват лямбды — [&ChildPropertyHandle, &Delta]
2597 Если (PropertyDescs.Num() > 1)
2599   Объявляет — const FProperty* Property = ChildPropertyHandle ? ChildPropertyHandle->GetProperty() : nullptr;
2600   Объявляет — const int32 PropertyIndex = PropertyDescs.IndexOfByPredicate([Property](const FPropertyBagPropertyDesc& Desc){ return Desc.CachedProperty == Property; });
2601   Если (PropertyIndex != INDEX_NONE)
2603     Объявляет — const int32 NewPropertyIndex = FMath::Clamp(PropertyIndex + Delta, 0, PropertyDescs.Num() - 1);
2604     Вызывает PropertyDescs.Swap(PropertyIndex, NewPropertyIndex)
```

<a id="sym-1106316"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02::__anon8bf0e1b24c02::__anon8bf0e1b24d02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2600 · function

```
FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24b02::__anon8bf0e1b24c02::__anon8bf0e1b24d02(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 2600–2600

```
2600 Захват лямбды — [Property]
2600 Возвращает Desc.CachedProperty == Property
```

<a id="sym-1106317"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24e02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2630 · function

```
FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24e02()
```

Лямбда AST · строки 2630–2630

```
2630 Захват лямбды — [InlineWidget]
2630 Вызывает InlineWidget->EnterEditingMode()
```

<a id="sym-1106318"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24f02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2638 · function

```
FPropertyBagInstanceDataDetails::OnPropertyNameContent::__anon8bf0e1b24f02()
```

Лямбда AST · строки 2638–2640

```
2637 Захват лямбды — [BagStructProperty = BagStructProperty, PropUtils = PropUtils, ChildPropertyHandle]
2639 Вызывает UE::StructUtils::Private::DeleteProperty(BagStructProperty, ChildPropertyHandle, PropUtils)
```

<a id="sym-1106319"></a>

## FPropertyBagInstanceDataDetails::GetPropertyBagSchemaClass

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2662 · function

```
TSubclassOf<UPropertyBagSchema> FPropertyBagInstanceDataDetails::GetPropertyBagSchemaClass() const
```

AST · строки 2662–2665

```
2664 Возвращает PropertyBagSchema.IsValid() ? PropertyBagSchema->GetClass() : UPropertyBagSchema::StaticClass()
```

<a id="sym-1106320"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2667 · function

```
void FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 2667–2788

```
2669 Если (!HierarchyData.HierarchyRoot.IsValid())
2671   Завершает вызов без значения
2674 Объявляет — TArray<const UHierarchySection*> OrderedSections;
2675 Объявляет — TMap<const UHierarchySection*, TArray<const UHierarchyCategory*>> SectionCategoryMap;
2677 Объявляет — UHierarchyRoot* Root = HierarchyData.HierarchyRoot.Get();
2678 Перебор — for(const UHierarchyElement* Child : Root->GetChildren())
2680   Если (const UHierarchyCategory* HierarchyCategory = Cast<UHierarchyCategory>(Child))
2682     Объявляет — const FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = HierarchyCategory->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>();
2683     Если (SectionAssociation && SectionAssociation->Section.IsValid())
2685       Вызывает SectionCategoryMap.FindOrAdd(SectionAssociation->Section.Get()).Add(HierarchyCategory)
2691 Если (SectionCategoryMap.Num() > 0)
2693   Объявляет — TSharedRef<SWrapBox> SectionsBox = SNew(SWrapBox).UseAllottedSize(true);
2696   Перебор — for(const TObjectPtr<UHierarchySection>& Section : Root->GetSectionData())
2699     Если (!SectionCategoryMap.Contains(Section))
2701       Переходит к следующей итерации — continue;
2704     Объявляет — TArray<const UHierarchyCategory*>& HierarchyCategories = SectionCategoryMap[Section];
2706     Если (HierarchyCategories.Num() > 0)
2709       Объявляет — bool bDoesUserParamExist = false;
2710       Перебор — for(const UHierarchyCategory* Category : HierarchyCategories)
2712         Обновляет bDoesUserParamExist операцией |= с Category->DoesOneChildExist<UPropertyBagHierarchyProperty>(true)
2714         Если (bDoesUserParamExist)
2716           Выходит из ближайшего цикла или switch — break;
2720       Если (bDoesUserParamExist)
2722         Операция — SectionsBox->AddSlot() .Padding(FMargin(2.f)) [ SNew(SBox) .Padding(FMargin(0.f, 4.f, 0.f, 0.f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged_Lambda([this, Section](ECheckBoxState NewState) { HierarchyData.ActiveHierarchySection = Section; OnRegenerateChildren.ExecuteIfBound(); }) .IsChecked_Lambda([this, Section]() { return HierarchyData.ActiveHierarchySection == Section ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text_UObject(Section.Get(), &UHierarchySection::GetSectionNameAsText) .ToolTipText_UObject(Section.Get(), &UHierarchySection::GetTooltip) ] ] ]
2752   Если (SectionsBox->GetChildren()->Num() > 0)
2754     Операция — SectionsBox->AddSlot() .Padding(FMargin(2.f)) [ SNew(SBox) .Padding(FMargin(0.f, 4.f, 0.f, 0.f)) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { HierarchyData.ActiveHierarchySection = nullptr; OnRegenerateChildren.ExecuteIfBound(); }) .IsChecked_Lambda([this]() { return HierarchyData.ActiveHierarchySection == nullptr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(FText::FromString("All")) ] ] ]
2779     Объявляет — FDetailWidgetRow& Row = ChildrenBuilder.AddCustomRow(FText::FromString("Sections"));
2780     Вызывает Row.RowTag(FName("Sections"))
2782     Операция — Row.WholeRowContent() [ SectionsBox ]
```

<a id="sym-1106321"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25002

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2731 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25002(ECheckBoxState NewState)
```

Лямбда AST · строки 2731–2734

```
2730 Захват лямбды — [this, Section]
2732 Записывает в HierarchyData.ActiveHierarchySection значение Section
2733 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1106322"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25102

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2736 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25102()
```

Лямбда AST · строки 2736–2738

```
2735 Захват лямбды — [this, Section]
2737 Возвращает HierarchyData.ActiveHierarchySection == Section ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1106323"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25202

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2763 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25202(ECheckBoxState NewState)
```

Лямбда AST · строки 2763–2766

```
2762 Захват лямбды — [this]
2764 Записывает в HierarchyData.ActiveHierarchySection значение nullptr
2765 Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1106324"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25302

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2768 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow::__anon8bf0e1b25302()
```

Лямбда AST · строки 2768–2770

```
2767 Захват лямбды — [this]
2769 Возвращает HierarchyData.ActiveHierarchySection == nullptr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1106325"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyRootRows

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2790 · function

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyRootRows(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 2790–2835

```
2792 Если (!HierarchyData.HierarchyRoot.IsValid())
2794   Завершает вызов без значения
2798 Объявляет — TArray<const UPropertyBagHierarchyCategory*> Categories;
2799 Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType(Categories, false)
2801 Перебор — for(const UPropertyBagHierarchyCategory* Category : Categories)
2803   Объявляет — const UHierarchySection* Section = nullptr;
2804   Если (const FDataHierarchyElementMetaData_SectionAssociation* SectionAssociation = Category->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>())
2806     Если (SectionAssociation->Section.IsValid())
2808       Записывает в Section значение SectionAssociation->Section.Get()
2813   Если ((HierarchyData.ActiveHierarchySection == nullptr || Section == HierarchyData.ActiveHierarchySection) && Category->DoesOneChildExist<UPropertyBagHierarchyProperty>(true))
2815     Вызывает ChildrenBuilder.AddCustomBuilder(MakeShared<FHierarchyPropertyCategoryBuilder>(*Category, SharedThis(this)))
2820 Объявляет — TArray<const UPropertyBagHierarchyProperty*> HierarchyPropertiesUnderRoot;
2821 Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType(HierarchyPropertiesUnderRoot, false)
2822 Перебор — for(const UPropertyBagHierarchyProperty* HierarchyProperty : HierarchyPropertiesUnderRoot)
2825   Если (HierarchyData.ActiveHierarchySection == nullptr)
2827     Если (HierarchyData.HierarchyPropertyHandleMap.Contains(HierarchyProperty))
2829       Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(HierarchyData.HierarchyPropertyHandleMap[HierarchyProperty].ToSharedRef());
2830       Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty, PropertyRow.GetPropertyHandle()))
2831       Вызывает OnChildRowAdded(PropertyRow)
```

<a id="sym-1106326"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2837 · function

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows(IDetailChildrenBuilder & ChildrenBuilder,const TArray<TSharedPtr<IPropertyHandle>> & AllChildPropertyHandles)
```

AST · строки 2837–2866

```
2839 Если (!HierarchyData.HierarchyRoot.IsValid())
2841   Завершает вызов без значения
2845 Если (HierarchyData.ActiveHierarchySection == nullptr)
2847   Объявляет — TArray<const UPropertyBagHierarchyProperty*> AllHierarchyProperties;
2848   Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType(AllHierarchyProperties, true)
2850   Объявляет — TArray<TSharedPtr<IPropertyHandle>> LeftoverProperties = AllChildPropertyHandles;
2851   Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandlesInHierarchy;
2852   Вызывает HierarchyData.HierarchyPropertyHandleMap.GenerateValueArray(PropertyHandlesInHierarchy)
2854   Вызывает LeftoverProperties.RemoveAll([PropertyHandlesInHierarchy](TSharedPtr<IPropertyHandle> RemovalCandidate) { return PropertyHandlesInHierarchy.Contains(RemovalCandidate); })
2859   Перебор — for (TSharedPtr<IPropertyHandle> LeftoverProperty : LeftoverProperties)
2861     Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(LeftoverProperty.ToSharedRef());
2862     Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateSP(this, &FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty, PropertyRow.GetPropertyHandle()))
2863     Вызывает OnChildRowAdded(PropertyRow)
```

<a id="sym-1106327"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows::__anon8bf0e1b25402

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2855 · function

```
FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows::__anon8bf0e1b25402(TSharedPtr<IPropertyHandle> RemovalCandidate)
```

Лямбда AST · строки 2855–2857

```
2854 Захват лямбды — [PropertyHandlesInHierarchy]
2856 Возвращает PropertyHandlesInHierarchy.Contains(RemovalCandidate)
```

<a id="sym-1106328"></a>

## FPropertyBagInstanceDataDetails::GetAdvancedImage

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2868 · function

```
const FSlateBrush * FPropertyBagInstanceDataDetails::GetAdvancedImage() const
```

AST · строки 2868–2899

```
2870 Объявляет — FName ResourceName;
2871 Если (bShouldShowAdvanced)
2873   Если (ShowAdvancedButton->IsHovered())
2875     Объявляет — static const FName ExpandedHoveredName = "DetailsView.PulldownArrow.Up.Hovered";
2876     Записывает в ResourceName значение ExpandedHoveredName
2878   Иначе
2880     Объявляет — static const FName ExpandedName = "DetailsView.PulldownArrow.Up";
2881     Записывает в ResourceName значение ExpandedName
2884 Иначе
2886   Если (ShowAdvancedButton->IsHovered())
2888     Объявляет — static const FName CollapsedHoveredName = "DetailsView.PulldownArrow.Down.Hovered";
2889     Записывает в ResourceName значение CollapsedHoveredName
2891   Иначе
2893     Объявляет — static const FName CollapsedName = "DetailsView.PulldownArrow.Down";
2894     Записывает в ResourceName значение CollapsedName
2898 Возвращает FAppStyle::GetBrush(ResourceName)
```

<a id="sym-1106329"></a>

## FPropertyBagInstanceDataDetails::GetAdvancedButtonVisibility

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2901 · function

```
EVisibility FPropertyBagInstanceDataDetails::GetAdvancedButtonVisibility() const
```

AST · строки 2901–2968

```
2903 Если (HierarchyData.HierarchyRoot.IsValid())
2906   Если (HierarchyData.ActiveHierarchySection == nullptr)
2908     Объявляет — TArray<UPropertyBagHierarchyProperty*> AllHierarchyProperties;
2909     Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType<UPropertyBagHierarchyProperty>(AllHierarchyProperties, true)
2911     Перебор — for(UPropertyBagHierarchyProperty* Prop : AllHierarchyProperties)
2913       Если (FPropertyBagPropertyMetadata_Common* CommonMetaData = Prop->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Common>())
2915         Если (CommonMetaData->bAdvanced)
2917           Возвращает EVisibility::Visible
2923   Иначе
2926     Объявляет — TArray<const UPropertyBagHierarchyCategory*> Categories;
2927     Объявляет — bool bRecursiveCategoryLoopup = false;
2928     Вызывает HierarchyData.HierarchyRoot->GetChildrenOfType(Categories, bRecursiveCategoryLoopup)
2930     Перебор — for(const UPropertyBagHierarchyCategory* Category : Categories)
2932       Объявляет — const UHierarchySection* CategorySection = nullptr;
2935       Если (const FDataHierarchyElementMetaData_SectionAssociation* SectionMetaData = Category->FindMetaDataOfType<FDataHierarchyElementMetaData_SectionAssociation>())
2937         Если (SectionMetaData->Section.IsValid())
2939           Записывает в CategorySection значение SectionMetaData->Section.Get()
2943       Если (CategorySection != HierarchyData.ActiveHierarchySection)
2945         Переходит к следующей итерации — continue;
2949       Объявляет — TArray<UPropertyBagHierarchyProperty*> Props;
2950       Объявляет — bool bRecursivePropertyLookup = true;
2951       Вызывает Category->GetChildrenOfType<UPropertyBagHierarchyProperty>(Props, bRecursivePropertyLookup)
2953       Перебор — for(UPropertyBagHierarchyProperty* Prop : Props)
2955         Если (FPropertyBagPropertyMetadata_Common* CommonMetaData = Prop->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Common>())
2957           Если (CommonMetaData->bAdvanced)
2959             Возвращает EVisibility::Visible
2967 Возвращает EVisibility::Collapsed
```

<a id="sym-1106330"></a>

## FPropertyBagDetails::MakeInstance

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2972 · function

```
TSharedRef<IPropertyTypeCustomization> FPropertyBagDetails::MakeInstance()
```

AST · строки 2972–2975

```
2974 Возвращает MakeShared<FPropertyBagDetails>()
```

<a id="sym-1106331"></a>

## FPropertyBagDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 2977 · function

```
void FPropertyBagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST с фрагментами · строки 2977–3058

```
2979 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
2981 Записывает в StructProperty значение StructPropertyHandle
2982 Вызывает check(StructProperty)
2984 Записывает в PropertyBagSchemaCDO значение UE::StructUtils::ExtractPropertyBagSchemaCDO(StructPropertyHandle)
2986 Если (const FProperty* MetaDataProperty = StructProperty->GetMetaDataProperty())
2988   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bFixedLayout = MetaDataProperty->HasMetaData(UE::StructUtils::Metadata::FixedLayoutName);
2990   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bAllowContainers = MetaDataProperty->HasMetaData(UE::StructUtils::Metadata::AllowContainersName) ? MetaDataProperty->GetBoolMetaData(UE::StructUtils::Metadata::AllowContainersName) : true;
2996   Если (MetaDataProperty->HasMetaData(UE::StructUtils::Metadata::DefaultTypeName))
2998     Если (UEnum* Enum = StaticEnum<EPropertyBagPropertyType>())
3000       Объявляет — int32 EnumIndex = Enum->GetIndexByNameString(MetaDataProperty->GetMetaData(UE::StructUtils::Metadata::DefaultTypeName));
3001       Если (EnumIndex != INDEX_NONE)
3003         Записывает в DefaultType значение EPropertyBagPropertyType(Enum->GetValueByIndex(EnumIndex))
3009   Объявляет — const FString* ChildRowFeaturesString = StructProperty->GetInstanceMetaData(UE::StructUtils::Metadata::ChildRowFeaturesName);
3010   Если (!ChildRowFeaturesString)
3012     Записывает в ChildRowFeaturesString значение MetaDataProperty->FindMetaData(UE::StructUtils::Metadata::ChildRowFeaturesName)
3015   Если (ChildRowFeaturesString)
3017     Если (const UEnum* Enum = StaticEnum<EPropertyBagChildRowFeatures>())
3019       Объявляет — const int32 EnumIndex = Enum->GetIndexByNameString(*ChildRowFeaturesString);
3020       Если (EnumIndex != INDEX_NONE)
3022         Записывает в ChildRowFeatures значение static_cast<EPropertyBagChildRowFeatures>(Enum->GetValueByIndex(EnumIndex))
3028   Если (MetaDataProperty->HasMetaData(UE::StructUtils::Metadata::ShowOnlyInnerPropertiesName) || StructProperty->GetInstanceMetaData(UE::StructUtils::Metadata::ShowOnlyInnerPropertiesName))
3031     Завершает вызов без значения
3035 Объявляет — TSharedPtr<SHorizontalBox> ValueWidget = SNew(SHorizontalBox);
3036 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!bFixedLayout && ChildRowFeatures != EPropertyBagChildRowFeatures::Fixed)
3038 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { ValueWidget->AddSlot() .AutoWidth() [ MakeAddPropertyWidget(StructProperty, PropUtils, DefaultType).ToSharedRef() ]
```

<a id="sym-1106332"></a>

## FPropertyBagDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3060 · function

```
void FPropertyBagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 3060–3118

```
3063 Если (StructProperty.IsValid() && StructProperty->IsValidHandle())
3065   Записывает в HierarchyRoot значение UE::StructUtils::ExtractHierarchyRoot(StructProperty.ToSharedRef())
3069 Если (HierarchyRoot.IsValid() && StructProperty.IsValid() && StructProperty->IsValidHandle() && PropUtils.IsValid())
3071   Объявляет — TArray<UObject*> OuterObjects;
3072   Вызывает StructProperty->GetOuterObjects(OuterObjects)
3073   Объявляет — TSharedPtr<FPropertyPath> PropertyPath = StructProperty->CreateFPropertyPath();
3075   Если (OuterObjects.Num() == 1 && PropertyPath.IsValid())
3077     Объявляет — FStructUtilsEditorModule& Module = FModuleManager::GetModuleChecked<FStructUtilsEditorModule>("StructUtilsEditor");
3078     Записывает в HierarchyViewModelOwner значение Module.AcquireHierarchyViewModel(HierarchyRoot.Get(), OuterObjects[0], PropertyPath.ToSharedRef(), PropUtils.ToSharedRef())
3081 Иначе
3083   Вызывает HierarchyViewModelOwner.Reset()
3086 Объявляет — FPropertyBagInstanceDataDetails::FConstructParams::FHierarchyParams HierarchyParams;
3087 Записывает в HierarchyParams.OnNavigateToHierarchyPropertyRequested значение FPropertyBagInstanceDataDetails::FPropertyBagPropertyDelegate::CreateSP(this, &FPropertyBagDetails::NavigateToHierarchyProperty)
3088 Записывает в HierarchyParams.HierarchyViewModel значение HierarchyViewModelOwner.IsValid() ? HierarchyViewModelOwner->Get() : nullptr
3089 Объявляет — FPropertyBagInstanceDataDetails::FConstructParams Params { .BagStructProperty = StructProperty, .PropUtils = PropUtils, .bAllowContainers = bAllowContainers, PRAGMA_DISABLE_DEPRECATION_WARNINGS .ChildRowFeatures = bFixedLayout ? EPropertyBagChildRowFeatures::Fixed : ChildRowFeatures, PRAGMA_ENABLE_DEPRECATION_WARNINGS .HierarchyParams = HierarchyParams };
3100 Объявляет — const UPropertyBagDetailsExtension* Extension = GetDefault<UPropertyBagDetailsExtension>();
3101 Если (const FString* ExtensionClassName = StructPropertyHandle->GetInstanceMetaData(UE::StructUtils::Metadata::ExtensionClass))
3103   Если (UClass* ExtensionClass = FindObject<UClass>(nullptr, *ExtensionClassName))
3105     Если (ExtensionClass->IsChildOf(UPropertyBagDetailsExtension::StaticClass()))
3107       Если (const UPropertyBagDetailsExtension* CustomExtension = GetDefault<UPropertyBagDetailsExtension>(ExtensionClass))
3109         Записывает в Extension значение CustomExtension
3116 Объявляет — const TSharedRef<FPropertyBagInstanceDataDetails> InstanceDetails = Extension->CreateInstanceDataDetails(Params);
3117 Вызывает StructBuilder.AddCustomBuilder(InstanceDetails)
```

<a id="sym-1106333"></a>

## FPropertyBagDetails::SummonHierarchyEditor

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3120 · function

```
FReply FPropertyBagDetails::SummonHierarchyEditor(TSharedPtr<IPropertyHandle> InPropertyBagHandle,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

AST · строки 3120–3214

```
3122 Если (!InPropertyBagHandle.IsValid() || !InPropertyBagHandle->IsValidHandle() || !InPropertyUtilities.IsValid())
3124   Возвращает FReply::Unhandled()
3127 Объявляет — UPropertyBagHierarchyRoot* HierarchyRoot = UE::StructUtils::ExtractHierarchyRoot(InPropertyBagHandle.ToSharedRef());
3129 Если (!HierarchyRoot)
3131   Возвращает FReply::Unhandled()
3134 Объявляет — TArray<UObject*> OuterObjects;
3135 Вызывает InPropertyBagHandle->GetOuterObjects(OuterObjects)
3137 Если (OuterObjects.Num() != 1)
3139   Возвращает FReply::Unhandled()
3142 Объявляет — TSharedPtr<FPropertyPath> PropertyPath = InPropertyBagHandle->CreateFPropertyPath();
3143 Если (!PropertyPath.IsValid())
3145   Возвращает FReply::Unhandled()
3148 Объявляет — FStructUtilsEditorModule& Module = FModuleManager::GetModuleChecked<FStructUtilsEditorModule>("StructUtilsEditor");
3151 Если (PropertyBagHierarchyEditorWindow.IsValid() && PropertyBagHierarchyEditor.IsValid() && PropertyBagHierarchyEditor.Pin()->GetHierarchyRoot() == HierarchyRoot)
3158   Вызывает Module.AcquireHierarchyViewModel(HierarchyRoot, OuterObjects[0], PropertyPath.ToSharedRef(), InPropertyUtilities.ToSharedRef())
3160   Объявляет — TSharedPtr<SWindow> ExistingWindow = PropertyBagHierarchyEditorWindow.Pin();
3161   Объявляет — FWindowDrawAttentionParameters Parameters;
3162   Записывает в Parameters.RequestType значение EWindowDrawAttentionRequestType::UntilActivated
3163   Вызывает ExistingWindow->DrawAttention(Parameters)
3164   Объявляет — bool bForce = false;
3165   Вызывает ExistingWindow->BringToFront(bForce)
3166   Возвращает FReply::Handled()
3169 Объявляет — bool bNewWindow = false;
3171 Объявляет — TSharedPtr<SWindow> Window;
3173 Объявляет — FString OwnerName = OuterObjects[0]->GetName();
3175 Объявляет — FText Title = FText::FormatOrdered(INVTEXT("{0} - {1}"), FText::FromString(OwnerName), InPropertyBagHandle->GetPropertyDisplayName());
3177 Если (!PropertyBagHierarchyEditorWindow.IsValid())
3179   Записывает в Window значение SNew(SWindow) .Title(Title) .ClientSize(FVector2f(750.f, 450.f))
3183   Записывает в PropertyBagHierarchyEditorWindow значение Window
3184   Записывает в bNewWindow значение true
3186 Иначе
3188   Записывает в Window значение PropertyBagHierarchyEditorWindow.Pin()
3191 Вызывает Window->SetTitle(Title)
3193 Объявляет — TSharedRef<FPropertyBagHierarchyViewModelOwner> ViewModelOwner = Module.AcquireHierarchyViewModel(HierarchyRoot, OuterObjects[0], PropertyPath.ToSharedRef(), InPropertyUtilities.ToSharedRef());
3195 Объявляет — TSharedPtr<SPropertyBagHierarchyEditor> NewPropertyBagHierarchyEditor = SNew(SPropertyBagHierarchyEditor, ViewModelOwner) .OnCloseRequested_Static(&FPropertyBagDetails::ClosePropertyBagHierarchyEditorWindow);
3198 Записывает в PropertyBagHierarchyEditor значение NewPropertyBagHierarchyEditor
3199 Вызывает Window->SetContent(NewPropertyBagHierarchyEditor.ToSharedRef())
3201 Если (bNewWindow)
3203   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef(), true)
3205 Иначе
3207   Объявляет — FWindowDrawAttentionParameters Parameters;
3208   Записывает в Parameters.RequestType значение EWindowDrawAttentionRequestType::Stop
3209   Вызывает Window->DrawAttention(Parameters)
3210   Вызывает Window->BringToFront(false)
3213 Возвращает FReply::Handled()
```

<a id="sym-1106334"></a>

## FPropertyBagDetails::NavigateToHierarchyProperty

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3216 · function

```
void FPropertyBagDetails::NavigateToHierarchyProperty(const FPropertyBagPropertyDesc & Desc)
```

AST · строки 3216–3232

```
3218 Если (!Desc.ID.IsValid())
3220   Завершает вызов без значения
3223 Если (!PropertyBagHierarchyEditor.IsValid() || !PropertyBagHierarchyEditor.Pin()->GetPropertyBagHandle().IsValid() || !PropertyBagHierarchyEditor.Pin()->GetPropertyBagHandle()->IsSamePropertyNode(StructProperty))
3225   Вызывает SummonHierarchyEditor(StructProperty.ToSharedRef(), PropUtils.ToSharedRef())
3228 Если (PropertyBagHierarchyEditor.IsValid())
3230   Вызывает PropertyBagHierarchyEditor.Pin()->NavigateToProperty(Desc, true)
```

<a id="sym-1106335"></a>

## FPropertyBagDetails::ClosePropertyBagHierarchyEditorWindow

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3234 · function

```
void FPropertyBagDetails::ClosePropertyBagHierarchyEditorWindow()
```

AST · строки 3234–3240

```
3236 Если (PropertyBagHierarchyEditorWindow.IsValid())
3238   Вызывает PropertyBagHierarchyEditorWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1106336"></a>

## FPropertyBagDetails::MakeAddPropertyWidget

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3242 · function

```
TSharedPtr<SWidget> FPropertyBagDetails::MakeAddPropertyWidget(TSharedPtr<IPropertyHandle> InStructProperty,TSharedPtr<IPropertyUtilities> InPropUtils,EPropertyBagPropertyType DefaultType,const FSlateColor IconColor)
```

AST · строки 3242–3327

```
3244 Объявляет — const FText RemoveAllPropertiesText = LOCTEXT("OnRemoveAllProperties", "Remove all Properties");
3246 Объявляет — TSharedRef<SHorizontalBox> Container = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("AddProperty_Tooltip", "Add new property")) .OnClicked_Lambda([StructProperty = InStructProperty, PropUtils = InPropUtils, DefaultType]() { constexpr int32 MaxIterations = 100; FName NewName(TEXT("NewProperty")); int32 Number = 1; while (!UE::StructUtils::Private::IsUniqueName(NewName, FName(), StructProperty) && Number < MaxIterations) { Number++; NewName.SetNumber(Number); } if (Number == MaxIterations) { return FReply::Handled(); } UE::StructUtils::ApplyChangesToPropertyDescs( LOCTEXT("OnPropertyAdded", "Add Property"), StructProperty, [&NewName, DefaultType](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { PropertyDescs.Emplace(NewName, DefaultType); }); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(IconColor) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) [ PropertyCustomizationHelpers::MakeEmptyButton( FSimpleDelegate::CreateLambda([StructProperty = InStructProperty, PropUtils = InPropUtils, RemoveAllPropertiesText]() { UE::StructUtils::ApplyChangesToPropertyDescs( RemoveAllPropertiesText, StructProperty, [](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { PropertyDescs.Empty(); }); }), RemoveAllPropertiesText ) ];
3307 Если (UPropertyBagHierarchyRoot* Root = UE::StructUtils::ExtractHierarchyRoot(InStructProperty.ToSharedRef()))
3309   Операция — Container->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("EditHierarchy_Tooltip", "Summon Hierarchy Editor to edit categories and metadata.")) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked_Static(&SummonHierarchyEditor, InStructProperty, InPropUtils) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.EditHierarchy")) .ColorAndOpacity(IconColor) ] ]
3326 Возвращает Container
```

<a id="sym-1106337"></a>

## FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25502

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3256 · function

```
FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25502()
```

Лямбда AST · строки 3256–3279

```
3255 Захват лямбды — [StructProperty = InStructProperty, PropUtils = InPropUtils, DefaultType]
3257 Объявляет — constexpr int32 MaxIterations = 100;
3258 Объявляет — FName NewName(TEXT("NewProperty"));
3259 Объявляет — int32 Number = 1;
3260 Цикл с условием — while (!UE::StructUtils::Private::IsUniqueName(NewName, FName(), StructProperty) && Number < MaxIterations)
3262   Операция — Number++
3263   Вызывает NewName.SetNumber(Number)
3265 Если (Number == MaxIterations)
3267   Возвращает FReply::Handled()
3270 Вызывает UE::StructUtils::ApplyChangesToPropertyDescs( LOCTEXT("OnPropertyAdded", "Add Property"), StructProperty, [&NewName, DefaultType](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { PropertyDescs.Emplace(NewName, DefaultType); })
3277 Возвращает FReply::Handled()
```

<a id="sym-1106338"></a>

## FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25502::__anon8bf0e1b25602

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3273 · function

```
FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25502::__anon8bf0e1b25602(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 3273–3275

```
3272 Захват лямбды — [&NewName, DefaultType]
3274 Вызывает PropertyDescs.Emplace(NewName, DefaultType)
```

<a id="sym-1106339"></a>

## FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25702

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3293 · function

```
FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25702()
```

Лямбда AST · строки 3293–3301

```
3292 Захват лямбды — [StructProperty = InStructProperty, PropUtils = InPropUtils, RemoveAllPropertiesText]
3294 Вызывает UE::StructUtils::ApplyChangesToPropertyDescs( RemoveAllPropertiesText, StructProperty, [](TArray<FPropertyBagPropertyDesc>& PropertyDescs) { PropertyDescs.Empty(); })
```

<a id="sym-1106340"></a>

## FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25702::__anon8bf0e1b25802

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3298 · function

```
FPropertyBagDetails::MakeAddPropertyWidget::__anon8bf0e1b25702::__anon8bf0e1b25802(TArray<FPropertyBagPropertyDesc>& PropertyDescs)
```

Лямбда AST · строки 3298–3300

```
3297 Захват лямбды — []
3299 Вызывает PropertyDescs.Empty()
```

<a id="sym-1106341"></a>

## UPropertyBagSchema::SupportsPinTypeContainer

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3330 · function

```
bool UPropertyBagSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

AST · строки 3330–3333

```
3332 Возвращает ContainerType == EPinContainerType::None || ContainerType == EPinContainerType::Array || ContainerType == EPinContainerType::Set || ContainerType == EPinContainerType::Map
```

<a id="sym-1106342"></a>

## UPropertyBagSchema::GetHierarchyRoot

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3335 · function

```
UPropertyBagHierarchyRoot * UPropertyBagSchema::GetHierarchyRoot(const TArray<UObject * > & ObjectsWithProperty) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3335–3338

```
3337 Возвращает nullptr
```

<a id="sym-1106343"></a>

## UPropertyBagSchema::GetHierarchyPropertyMetaDataTypes

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3340 · function

```
TArray<UScriptStruct * > UPropertyBagSchema::GetHierarchyPropertyMetaDataTypes(const FPropertyBagPropertyDesc & Desc) const
```

AST · строки 3340–3352

```
3342 Объявляет — TArray<UScriptStruct*> Result;
3344 Вызывает Result.Add(FPropertyBagPropertyMetadata_Common::StaticStruct())
3346 Если (Desc.IsNumericType() && Desc.ValueType != EPropertyBagPropertyType::Bool && Desc.ContainerTypes.IsEmpty())
3348   Вызывает Result.Add(FPropertyBagPropertyMetadata_Numeric::StaticStruct())
3351 Возвращает Result
```

<a id="sym-1106344"></a>

## UPropertyBagSchema::GetHierarchyCategoryType

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3354 · function

```
TSubclassOf<UPropertyBagHierarchyCategory> UPropertyBagSchema::GetHierarchyCategoryType() const
```

Возвращает результат UPropertyBagHierarchyCategory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3354–3357

```
3356 Возвращает UPropertyBagHierarchyCategory::StaticClass()
```

<a id="sym-1106345"></a>

## UPropertyBagSchema::GetHierarchySectionType

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3359 · function

```
TSubclassOf<UPropertyBagHierarchySection> UPropertyBagSchema::GetHierarchySectionType() const
```

Возвращает результат UPropertyBagHierarchySection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3359–3362

```
3361 Возвращает UPropertyBagHierarchySection::StaticClass()
```

<a id="sym-1106346"></a>

## UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3364 · function

```
void UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy(const FInstancedPropertyBag & PropertyBag,UPropertyBagHierarchyRoot & HierarchyRoot) const
```

AST · строки 3364–3497

```
3366 Если (PropertyBag.GetPropertyBagStruct() == nullptr)
3368   Завершает вызов без значения
3371 Объявляет — TMap<const FPropertyBagPropertyDesc*, TArray<FString>> PropertyCategoryMap;
3373 Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag.GetPropertyBagStruct()->GetPropertyDescs())
3375   Объявляет — TArray<FString>& Array = PropertyCategoryMap.Add(&Desc);
3377   Объявляет — FString CategoryString = Desc.GetMetaData(UE::StructUtils::Metadata::CategoryName);
3378   Объявляет — TArray<FString> CategoriesOfDesc;
3379   Вызывает CategoryString.ParseIntoArray(CategoriesOfDesc, TEXT("|"), true)
3381   Если (CategoriesOfDesc.Num() > 0)
3383     Вызывает Array.Append(CategoriesOfDesc)
3387 Объявляет — auto GenerateHierarchyRecursive = [&](auto&& Self, const FPropertyBagPropertyDesc& Desc, const TArray<FString>& CategoryChain, UHierarchyElement* Outer) -> void { if (CategoryChain.Num() > 0) { TArray<UPropertyBagHierarchyCategory*> ExistingCategories; Outer->GetChildrenOfType<UPropertyBagHierarchyCategory>(ExistingCategories, false); FString CurrentCategory = CategoryChain[0]; UPropertyBagHierarchyCategory* HierarchyCategory = nullptr; UPropertyBagHierarchyCategory** ExistingHierarchyCategory = ExistingCategories.FindByPredicate([CurrentCategory](UPropertyBagHierarchyCategory* Candidate) { return Candidate->GetCategoryName().ToString().Equals(CurrentCategory); }); if (ExistingHierarchyCategory) { HierarchyCategory = *ExistingHierarchyCategory; } else { HierarchyCategory = NewObject<UPropertyBagHierarchyCategory>(Outer, GetHierarchyCategoryType()); HierarchyCategory->SetCategoryName(FName(CurrentCategory)); Outer->GetChildrenMutable().Add(HierarchyCategory); } TArray<FString> ChildCategoryChain = CategoryChain; ChildCategoryChain.RemoveAt(0); Self(Self, Desc, ChildCategoryChain, HierarchyCategory); } else { TArray<UScriptStruct*> PropertyMetaDataTypes = GetHierarchyPropertyMetaDataTypes(Desc); UPropertyBagHierarchyProperty* HierarchyProperty = NewObject<UPropertyBagHierarchyProperty>(Outer); HierarchyProperty->Initialize(Desc); Outer->GetChildrenMutable().Add(HierarchyProperty); for (UScriptStruct* MetaDataScriptStruct : PropertyMetaDataTypes) { HierarchyProperty->PropertyMetadata.Values.Add(FInstancedStruct(MetaDataScriptStruct)); } if (FPropertyBagPropertyMetadata_Common* CommonMetaData = HierarchyProperty->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Common>()) { if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName)) { CommonMetaData->Tooltip = FText::FromString(Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName)); } } if (FPropertyBagPropertyMetadata_Numeric* NumericMetaData = HierarchyProperty->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Numeric>()) { if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ClampMinName)) { float ClampMinValue; if (LexTryParseString(ClampMinValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ClampMinName))) { NumericMetaData->bUseClampMin = true; NumericMetaData->ClampMin = ClampMinValue; } } if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ClampMaxName)) { float ClampMaxValue; if (LexTryParseString(ClampMaxValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ClampMaxName))) { NumericMetaData->bUseClampMax = true; NumericMetaData->ClampMax = ClampMaxValue; } } if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UIMinName)) { float UIMinValue; if (LexTryParseString(UIMinValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UIMinName))) { NumericMetaData->bUseUIMin = true; NumericMetaData->UIMin = UIMinValue; } } if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UIMaxName)) { float UIMaxValue; if (LexTryParseString(UIMaxValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UIMaxName))) { NumericMetaData->bUseUIMax = true; NumericMetaData->UIMax = UIMaxValue; } } if (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UnitsName)) { FString UnitString = Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UnitsName); if (TOptional<EUnit> Unit = FUnitConversion::UnitFromString(*UnitString)) { NumericMetaData->bUseUnit = true; NumericMetaData->Unit = Unit.GetValue(); } } } } };
3493 Перебор — for (const auto& PropertyData : PropertyCategoryMap)
3495   Вызывает GenerateHierarchyRecursive(GenerateHierarchyRecursive, *PropertyData.Key, PropertyData.Value, &HierarchyRoot)
```

<a id="sym-1106347"></a>

## UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy::__anon8bf0e1b25902

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3388 · function

```
void UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy::__anon8bf0e1b25902(auto&& Self, const FPropertyBagPropertyDesc& Desc, const TArray<FString>& CategoryChain, UHierarchyElement* Outer)
```

Лямбда AST · строки 3388–3491

```
3387 Захват лямбды — [&]
3389 Если (CategoryChain.Num() > 0)
3391   Объявляет — TArray<UPropertyBagHierarchyCategory*> ExistingCategories;
3392   Вызывает Outer->GetChildrenOfType<UPropertyBagHierarchyCategory>(ExistingCategories, false)
3394   Объявляет — FString CurrentCategory = CategoryChain[0];
3396   Объявляет — UPropertyBagHierarchyCategory* HierarchyCategory = nullptr;
3398   Объявляет — UPropertyBagHierarchyCategory** ExistingHierarchyCategory = ExistingCategories.FindByPredicate([CurrentCategory](UPropertyBagHierarchyCategory* Candidate) { return Candidate->GetCategoryName().ToString().Equals(CurrentCategory); });
3403   Если (ExistingHierarchyCategory)
3405     Записывает в HierarchyCategory значение *ExistingHierarchyCategory
3407   Иначе
3409     Записывает в HierarchyCategory значение NewObject<UPropertyBagHierarchyCategory>(Outer, GetHierarchyCategoryType())
3410     Вызывает HierarchyCategory->SetCategoryName(FName(CurrentCategory))
3411     Вызывает Outer->GetChildrenMutable().Add(HierarchyCategory)
3414   Объявляет — TArray<FString> ChildCategoryChain = CategoryChain;
3415   Вызывает ChildCategoryChain.RemoveAt(0)
3416   Вызывает Self(Self, Desc, ChildCategoryChain, HierarchyCategory)
3418 Иначе
3420   Объявляет — TArray<UScriptStruct*> PropertyMetaDataTypes = GetHierarchyPropertyMetaDataTypes(Desc);
3421   Объявляет — UPropertyBagHierarchyProperty* HierarchyProperty = NewObject<UPropertyBagHierarchyProperty>(Outer);
3422   Вызывает HierarchyProperty->Initialize(Desc)
3423   Вызывает Outer->GetChildrenMutable().Add(HierarchyProperty)
3425   Перебор — for (UScriptStruct* MetaDataScriptStruct : PropertyMetaDataTypes)
3427     Вызывает HierarchyProperty->PropertyMetadata.Values.Add(FInstancedStruct(MetaDataScriptStruct))
3430   Если (FPropertyBagPropertyMetadata_Common* CommonMetaData = HierarchyProperty->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Common>())
3432     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName))
3434       Записывает в CommonMetaData->Tooltip значение FText::FromString(Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName))
3438   Если (FPropertyBagPropertyMetadata_Numeric* NumericMetaData = HierarchyProperty->FindPropertyMetaDataOfTypeMutable<FPropertyBagPropertyMetadata_Numeric>())
3440     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ClampMinName))
3442       Объявляет — float ClampMinValue;
3443       Если (LexTryParseString(ClampMinValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ClampMinName)))
3445         Записывает в NumericMetaData->bUseClampMin значение true
3446         Записывает в NumericMetaData->ClampMin значение ClampMinValue
3450     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::ClampMaxName))
3452       Объявляет — float ClampMaxValue;
3453       Если (LexTryParseString(ClampMaxValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::ClampMaxName)))
3455         Записывает в NumericMetaData->bUseClampMax значение true
3456         Записывает в NumericMetaData->ClampMax значение ClampMaxValue
3460     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UIMinName))
3462       Объявляет — float UIMinValue;
3463       Если (LexTryParseString(UIMinValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UIMinName)))
3465         Записывает в NumericMetaData->bUseUIMin значение true
3466         Записывает в NumericMetaData->UIMin значение UIMinValue
3470     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UIMaxName))
3472       Объявляет — float UIMaxValue;
3473       Если (LexTryParseString(UIMaxValue, *Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UIMaxName)))
3475         Записывает в NumericMetaData->bUseUIMax значение true
3476         Записывает в NumericMetaData->UIMax значение UIMaxValue
3480     Если (Desc.HasMetaData(UE::StructUtils::Metadata::Specifiers::UnitsName))
3482       Объявляет — FString UnitString = Desc.GetMetaData(UE::StructUtils::Metadata::Specifiers::UnitsName);
3483       Если (TOptional<EUnit> Unit = FUnitConversion::UnitFromString(*UnitString))
3485         Записывает в NumericMetaData->bUseUnit значение true
3486         Записывает в NumericMetaData->Unit значение Unit.GetValue()
```

<a id="sym-1106348"></a>

## UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy::__anon8bf0e1b25902::__anon8bf0e1b25a02

Source/Editor/StructUtilsEditor/Private/Customizations/PropertyBagDetails.cpp, строка 3399 · function

```
UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy::__anon8bf0e1b25902::__anon8bf0e1b25a02(UPropertyBagHierarchyCategory* Candidate)
```

Лямбда AST · строки 3399–3401

```
3398 Захват лямбды — [CurrentCategory]
3400 Возвращает Candidate->GetCategoryName().ToString().Equals(CurrentCategory)
```

<a id="sym-1106349"></a>

## StructUtilsEditor::SDraggableBox::Construct

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.cpp, строка 10 · function

```
void StructUtilsEditor::SDraggableBox::Construct(const FArguments & InArgs)
```

AST · строки 10–19

```
12 Записывает в DragDropHandler значение InArgs._DragDropHandler
13 Записывает в bRequireDirectHover значение InArgs._RequireDirectHover
15 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1106350"></a>

## StructUtilsEditor::SDraggableBox::OnMouseButtonDown

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.cpp, строка 21 · function

```
FReply StructUtilsEditor::SDraggableBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 21–24

```
23 Возвращает FReply::Handled().DetectDrag(SharedThis<SWidget>(this), EKeys::LeftMouseButton)
```

<a id="sym-1106351"></a>

## StructUtilsEditor::SDraggableBox::OnDragDetected

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.cpp, строка 26 · function

```
FReply StructUtilsEditor::SDraggableBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 26–41

```
28 Если (!bRequireDirectHover || IsDirectlyHovered())
30   Если (DragDropHandler && MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
32     Объявляет — const TSharedPtr<FDragDropOperation> DragDropOp = DragDropHandler->CreateDragDropOperation();
33     Если (DragDropOp.IsValid())
35       Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
40 Возвращает FReply::Unhandled()
```

<a id="sym-1106352"></a>

## StructUtilsEditor::SDraggableBox::OnCursorQuery

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.cpp, строка 43 · function

```
FCursorReply StructUtilsEditor::SDraggableBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 43–53

```
45 Если (!bRequireDirectHover || IsDirectlyHovered())
47   Возвращает CursorEvent.IsMouseButtonDown(EKeys::LeftMouseButton) ? FCursorReply::Cursor(EMouseCursor::GrabHandClosed) : FCursorReply::Cursor(EMouseCursor::GrabHand)
49 Иначе
51   Возвращает FCursorReply::Unhandled()
```

<a id="sym-1106353"></a>

## StructUtilsEditor::SDraggableBox::SLATE_BEGIN_ARGS

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.h, строка 14 · function

```
StructUtilsEditor::SDraggableBox::SLATE_BEGIN_ARGS(SDraggableBox)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1106354"></a>

## StructUtilsEditor::SDraggableBox::SLATE_DEFAULT_SLOT

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.h, строка 15 · prototype

```
StructUtilsEditor::SDraggableBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1106355"></a>

## StructUtilsEditor::SDraggableBox::OnMouseButtonDown

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.h, строка 23 · prototype

```
FReply StructUtilsEditor::SDraggableBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106350)

Комментарий исходника

```
~Begin SWidget interface
```

<a id="sym-1106356"></a>

## StructUtilsEditor::SDraggableBox::OnDragDetected

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.h, строка 24 · prototype

```
FReply StructUtilsEditor::SDraggableBox::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106351)

<a id="sym-1106357"></a>

## StructUtilsEditor::SDraggableBox::OnCursorQuery

Source/Editor/StructUtilsEditor/Private/Customizations/SDraggableBox.h, строка 25 · prototype

```
FCursorReply StructUtilsEditor::SDraggableBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106352)

<a id="sym-1106358"></a>

## FPinTypeSelectorCustomFilterProxy::FPinTypeSelectorCustomFilterProxy

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 18 · function

```
FPinTypeSelectorCustomFilterProxy::FPinTypeSelectorCustomFilterProxy(TSharedRef<IPinTypeSelectorFilter> InFilter,FSimpleDelegate InOnFilterChanged)
```

AST · строки 18–23

```
19 Инициализирует — : Filter(InFilter)
22 Записывает в OnFilterChanged_DelegateHandle значение Filter->RegisterOnFilterChanged(InOnFilterChanged)
```

<a id="sym-1106359"></a>

## FPinTypeSelectorCustomFilterProxy::~FPinTypeSelectorCustomFilterProxy

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 25 · function

```
FPinTypeSelectorCustomFilterProxy::~FPinTypeSelectorCustomFilterProxy()
```

Передаёт управление Filter->UnregisterOnFilterChanged с аргументами OnFilterChanged_DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает Filter->UnregisterOnFilterChanged(OnFilterChanged_DelegateHandle)
```

<a id="sym-1106360"></a>

## FPinTypeSelectorCustomFilterProxy::RegisterOnFilterChanged

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 31 · function

```
FDelegateHandle FPinTypeSelectorCustomFilterProxy::RegisterOnFilterChanged(const FSimpleDelegate InOnFilterChanged)
```

Возвращает результат Filter->RegisterOnFilterChanged с аргументами InOnFilterChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Filter->RegisterOnFilterChanged(InOnFilterChanged)
```

<a id="sym-1106361"></a>

## FPinTypeSelectorCustomFilterProxy::UnregisterOnFilterChanged

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 36 · function

```
void FPinTypeSelectorCustomFilterProxy::UnregisterOnFilterChanged(const FDelegateHandle InDelegateHandle)
```

Передаёт управление Filter->UnregisterOnFilterChanged с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Filter->UnregisterOnFilterChanged(InDelegateHandle)
```

<a id="sym-1106362"></a>

## FPinTypeSelectorCustomFilterProxy::GetFilterOptionsWidget

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 41 · function

```
TSharedPtr<SWidget> FPinTypeSelectorCustomFilterProxy::GetFilterOptionsWidget()
```

Возвращает результат Filter->GetFilterOptionsWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Filter->GetFilterOptionsWidget()
```

<a id="sym-1106363"></a>

## FPinTypeSelectorCustomFilterProxy::ShouldShowPinTypeTreeItem

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 46 · function

```
bool FPinTypeSelectorCustomFilterProxy::ShouldShowPinTypeTreeItem(const FPinTypeTreeItem InItem) const
```

Возвращает результат Filter->ShouldShowPinTypeTreeItem с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Filter->ShouldShowPinTypeTreeItem(InItem)
```

<a id="sym-1106364"></a>

## STypeSelector::Construct

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 59 · function

```
void STypeSelector::Construct(const FArguments & InArgs,FGetPinTypeTree GetPinTypeTreeFunc)
```

AST · строки 59–174

```
62 Если (InArgs._SelectorType != ESelectorType::Compact)
65   Объявляет — SPinTypeSelector::FArguments ParentArgs;
66   Записывает в ParentArgs._TargetPinType значение InArgs._TargetPinType
67   Записывает в ParentArgs._Schema значение InArgs._Schema
68   Записывает в ParentArgs._SchemaAction значение InArgs._SchemaAction
69   Записывает в ParentArgs._TypeTreeFilter значение InArgs._TypeTreeFilter
70   Записывает в ParentArgs._bAllowArrays значение InArgs._bAllowContainers
71   Записывает в ParentArgs._TreeViewWidth значение InArgs._TreeViewWidth
72   Записывает в ParentArgs._TreeViewHeight значение InArgs._TreeViewHeight
73   Записывает в ParentArgs._OnPinTypePreChanged значение InArgs._OnPinTypePreChanged
74   Записывает в ParentArgs._OnPinTypeChanged значение InArgs._OnPinTypeChanged
75   Записывает в ParentArgs._SelectorType значение InArgs._SelectorType
76   Записывает в ParentArgs._ReadOnly значение InArgs._ReadOnly
77   Записывает в ParentArgs._CustomFilters значение InArgs._CustomFilters
78   Записывает в ParentArgs._OnPinTypeChanged значение InArgs._OnPinTypeChanged
79   Вызывает SPinTypeSelector::Construct(ParentArgs, GetPinTypeTreeFunc)
80   Завершает вызов без значения
83 Записывает в SearchText значение FText::GetEmpty()
85 Записывает в ReadOnly значение InArgs._ReadOnly
87 Записывает в OnTypeChanged значение InArgs._OnPinTypeChanged
88 Записывает в OnTypePreChanged значение InArgs._OnPinTypePreChanged
90 Вызывает check(GetPinTypeTreeFunc.IsBound())
91 Записывает в GetPinTypeTree значение GetPinTypeTreeFunc
93 Записывает в Schema значение InArgs._Schema
94 Записывает в SchemaAction значение InArgs._SchemaAction
95 Записывает в TypeTreeFilter значение InArgs._TypeTreeFilter
96 Записывает в TreeViewWidth значение InArgs._TreeViewWidth
97 Записывает в TreeViewHeight значение InArgs._TreeViewHeight
99 Записывает в TargetPinType значение InArgs._TargetPinType
100 Записывает в SelectorType значение InArgs._SelectorType
102 Записывает в NumFilteredPinTypeItems значение 0
103 Записывает в NumValidPinTypeItems значение 0
105 Записывает в bIsRightMousePressed значение false
107 Если (InArgs._CustomFilters.Num() > 0)
109   Перебор — for (const TSharedPtr<IPinTypeSelectorFilter>& Filter : InArgs._CustomFilters)
111     Вызывает CustomFilters.Add(MakeShared<FPinTypeSelectorCustomFilterProxy>(Filter.ToSharedRef(), FSimpleDelegate::CreateSP(this, &STypeSelector::OnCustomFilterChanged)))
114 Иначе
114   Если (UClass* PinTypeSelectorFilterClass = GetDefault<UPinTypeSelectorFilter>()->FilterClass.LoadSynchronous())
116     Объявляет — const TSharedPtr<IPinTypeSelectorFilter> SelectorFilter = GetDefault<UPinTypeSelectorFilter>(PinTypeSelectorFilterClass)->GetPinTypeSelectorFilter();
117     Вызывает CustomFilters.Add(MakeShared<FPinTypeSelectorCustomFilterProxy>(SelectorFilter.ToSharedRef(), FSimpleDelegate::CreateSP(this, &STypeSelector::OnCustomFilterChanged)))
120 Объявляет — const TSharedPtr<SWidget> ReadOnlyWidget = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(2.0f, 3.0f, 2.0f, 3.0f)) .AutoWidth() [ // Read-only version does not display container or secondary type separately, so we need to jam it all in the one image SNew(SLayeredImage, TAttribute<const FSlateBrush*>(this, &STypeSelector::GetSecondaryTypeIconImage), TAttribute<FSlateColor>(this, &STypeSelector::GetSecondaryTypeIconColor)) .Image(this, &STypeSelector::GetTypeIconImage) .ColorAndOpacity(this, &STypeSelector::GetTypeIconColor) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(STextBlock) .Text(this, &STypeSelector::GetTypeDescription, false) .Font(InArgs._Font) .ColorAndOpacity(FSlateColor::UseForeground()) ];
145 Операция — SAssignNew(TypeComboButton, SComboButton) .OnGetMenuContent(this, &STypeSelector::GetMenuContent, false) .ContentPadding(0.0f) .ToolTipText(this, &STypeSelector::GetToolTipForSelector) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ButtonContent() [ SNew(SLayeredImage, TAttribute<const FSlateBrush*>(this, &STypeSelector::GetSecondaryTypeIconImage), TAttribute<FSlateColor>(this, &STypeSelector::GetSecondaryTypeIconColor)) .Image(this, &STypeSelector::GetTypeIconImage) .ColorAndOpacity(this, &STypeSelector::GetTypeIconColor) ]
160 Операция — this->ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this]() { return ReadOnly.Get() ? 1 : 0; }) + SWidgetSwitcher::Slot() // editable version .Padding(-6.0f, 0.0f, 0.0f, 0.0f) [ TypeComboButton.ToSharedRef() ] + SWidgetSwitcher::Slot() // read-only version [ ReadOnlyWidget.ToSharedRef() ] ]
```

<a id="sym-1106365"></a>

## STypeSelector::Construct::__anon244ee7b30102

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 163 · function

```
STypeSelector::Construct::__anon244ee7b30102()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [this]
163 Возвращает ReadOnly.Get() ? 1 : 0
```

<a id="sym-1106366"></a>

## STypeSelector::OnMouseButtonDown

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 176 · function

```
FReply STypeSelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 176–184

```
178 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
180   Записывает в bIsRightMousePressed значение true
183 Возвращает FReply::Unhandled()
```

<a id="sym-1106367"></a>

## STypeSelector::OnMouseButtonUp

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 186 · function

```
FReply STypeSelector::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 186–205

```
188 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && bIsRightMousePressed)
191   Вызывает FSlateApplication::Get().PushMenu(TypeComboButton.ToSharedRef(), FWidgetPath(), GetPinContainerTypeMenuContent(), MyGeometry.AbsolutePosition, FPopupTransitionEffect(FPopupTransitionEffect::SubMenu))
197   Записывает в bIsRightMousePressed значение false
198   Возвращает FReply::Handled()
200 Иначе
202   Записывает в bIsRightMousePressed значение false
203   Возвращает FReply::Unhandled()
```

<a id="sym-1106368"></a>

## STypeSelector::GetMenuContent

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 207 · function

```
TSharedRef<SWidget> STypeSelector::GetMenuContent(const bool bForSecondaryType)
```

AST · строки 207–212

```
210 Вызывает TypeTreeRoot.Reset()
211 Возвращает SPinTypeSelector::GetMenuContent(bForSecondaryType)
```

<a id="sym-1106369"></a>

## STypeSelector::GetToolTipForSelector

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.cpp, строка 214 · function

```
FText STypeSelector::GetToolTipForSelector() const
```

AST · строки 214–227

```
216 Объявляет — FText TooltipText;
217 Если (IsEnabled())
219   Записывает в TooltipText значение NSLOCTEXT("STypeSelector", "PinTypeSelectorTooltip", "Left click to select the variable's type. Right click to select a container type.")
221 Иначе
223   Записывает в TooltipText значение NSLOCTEXT("STypeSelector", "DisabledPinTypeSelectorTooltip", "Cannot edit variable type when they are inherited from parent.")
226 Возвращает FText::Format(INVTEXT("Type: {0}\n{1}"), GetTypeDescription(/*bIncludeSubcategory=*/false), TooltipText)
```

<a id="sym-1106370"></a>

## STypeSelector::SLATE_BEGIN_ARGS

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 24 · function

```
STypeSelector::SLATE_BEGIN_ARGS(STypeSelector)
```

AST · строки 24–33

```
25 Инициализирует — : _Schema(nullptr) , _SchemaAction(nullptr) , _TypeTreeFilter(ETypeTreeFilter::None) , _bAllowContainers(true) , _TreeViewWidth(300.f) , _TreeViewHeight(350.f) , _Font(FAppStyle::GetFontStyle(TEXT("NormalFont"))) , _SelectorType(ESelectorType::Full) , _ReadOnly(false)
33 Пустое тело функции.
```

<a id="sym-1106371"></a>

## STypeSelector::SLATE_ATTRIBUTE

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 35 · prototype

```
STypeSelector::SLATE_ATTRIBUTE(FEdGraphPinType,TargetPinType)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1106372"></a>

## STypeSelector::OnMouseButtonDown

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 53 · prototype

```
UE_API FReply STypeSelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106366)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1106373"></a>

## STypeSelector::OnMouseButtonUp

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 54 · prototype

```
UE_API FReply STypeSelector::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106367)

<a id="sym-1106374"></a>

## STypeSelector::GetMenuContent

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 57 · prototype

```
UE_API TSharedRef<SWidget> STypeSelector::GetMenuContent(bool bForSecondaryType)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106368)

<a id="sym-1106375"></a>

## STypeSelector::GetToolTipForSelector

Source/Editor/StructUtilsEditor/Private/Customizations/STypeSelector.h, строка 60 · prototype

```
UE_API FText STypeSelector::GetToolTipForSelector() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106369)

<a id="sym-1106376"></a>

## FPropertyBagPropertyMetadata_Common::PostEditChange

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 20 · function

```
void FPropertyBagPropertyMetadata_Common::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FPropertyBagHierarchyPropertyViewModel> PropertyViewModel)
```

AST · строки 20–77

```
22 Если (!PropertyViewModel.IsValid())
24   Завершает вызов без значения
26 Объявляет — UPropertyBagHierarchyViewModel* ViewModel = Cast<UPropertyBagHierarchyViewModel>(PropertyViewModel->GetHierarchyViewModel());
28 Если (PropertyChangedEvent.Property)
30   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyViewModel->GetPropertyDesc();
32   Если (PropertyDesc == nullptr)
34     Завершает вызов без значения
38   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Common, Tooltip))
40     Вызывает UE::StructUtils::ApplyChangesToSinglePropertyDesc( LOCTEXT("ChangedTooltip", "Changed tooltip"), *PropertyDesc, ViewModel->GetPropertyBagHandle(), [Tooltip = Tooltip](FPropertyBagPropertyDesc& Desc) { // If empty, remove the specifier if (Tooltip.IsEmpty()) { Desc.RemoveMetadata(UE::StructUtils::Metadata::Specifiers::ToolTipName); } else { Desc.SetMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName, Tooltip.ToString()); } })
58   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Common, bAdvanced))
60     Вызывает UE::StructUtils::ApplyChangesToSinglePropertyDesc( LOCTEXT("ToggleAdvanced", "Toggled advance"), *PropertyDesc, ViewModel->GetPropertyBagHandle(), [bInAdvanced = bAdvanced](FPropertyBagPropertyDesc& Desc) { if (bInAdvanced) { Desc.PropertyFlags |= CPF_AdvancedDisplay; } else { Desc.PropertyFlags &= ~CPF_AdvancedDisplay; } })
```

<a id="sym-1106377"></a>

## FPropertyBagPropertyMetadata_Common::PostEditChange::__anona71accf10102

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 45 · function

```
FPropertyBagPropertyMetadata_Common::PostEditChange::__anona71accf10102(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 45–55

```
44 Захват лямбды — [Tooltip = Tooltip]
47 Если (Tooltip.IsEmpty())
49   Вызывает Desc.RemoveMetadata(UE::StructUtils::Metadata::Specifiers::ToolTipName)
51 Иначе
53   Вызывает Desc.SetMetaData(UE::StructUtils::Metadata::Specifiers::ToolTipName, Tooltip.ToString())
```

<a id="sym-1106378"></a>

## FPropertyBagPropertyMetadata_Common::PostEditChange::__anona71accf10202

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 65 · function

```
FPropertyBagPropertyMetadata_Common::PostEditChange::__anona71accf10202(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 65–74

```
64 Захват лямбды — [bInAdvanced = bAdvanced]
66 Если (bInAdvanced)
68   Обновляет Desc.PropertyFlags операцией |= с CPF_AdvancedDisplay
70 Иначе
72   Обновляет Desc.PropertyFlags операцией &= с ~CPF_AdvancedDisplay
```

<a id="sym-1106379"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 79 · function

```
void FPropertyBagPropertyMetadata_Numeric::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FPropertyBagHierarchyPropertyViewModel> PropertyViewModel)
```

AST с фрагментами · строки 79–216

```
81 Объявляет — using namespace UE::StructUtils::Metadata::Specifiers;
83 Если (!PropertyViewModel.IsValid())
85   Завершает вызов без значения
88 Объявляет — UPropertyBagHierarchyViewModel* ViewModel = Cast<UPropertyBagHierarchyViewModel>(PropertyViewModel->GetHierarchyViewModel());
90 Если (PropertyChangedEvent.Property)
92   Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyViewModel->GetPropertyDesc();
94   Если (PropertyDesc == nullptr)
96     Завершает вызов без значения
100   Операция — struct SessionName { FText UsePropSessionName; FText PropSessionName; }
105   Объявляет — SessionName ClampMinSessionName{LOCTEXT("ChangedUseClampMin", "Changed Use Clamp Min"), LOCTEXT("ChangedClampMin", "Changed Clamp Min")};
106   Объявляет — SessionName ClampMaxSessionName{LOCTEXT("ChangedUseClampMax", "Changed Use Clamp Max"), LOCTEXT("ChangedClampMax", "Changed Clamp Max")};
107   Объявляет — SessionName UIMinSessionName{LOCTEXT("ChangedUseUIMin", "Changed Use UI Min"), LOCTEXT("ChangedUIMin", "Changed UI Min")};
108   Объявляет — SessionName UIMaxSessionName{LOCTEXT("ChangedUseUIMax", "Changed Use UI Max"), LOCTEXT("ChangedUIMax", "Changed UI Max")};
109   Объявляет — SessionName UnitSessionName{LOCTEXT("ChangedUseUnit", "Changed Use Unit"), LOCTEXT("ChangedUnit", "Changed Unit")};
112   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = ViewModel->GetPropertyBagHandle();
113   Объявляет — auto TreatPropertyChange = [ChangeType = PropertyChangedEvent.ChangeType, &PropertyHandle, PropertyDesc, this]<typename PropType>(const SessionName& InSessionName, bool bUsePropValue, PropType (FPropertyBagPropertyMetadata_Numeric::*PropMemberPtr) , const PropType& PropDefaultValue, const TArray<FName>& PropNames, const auto& SanitizePropertyFunc) { static_assert(std::is_invocable_v<decltype(SanitizePropertyFunc), PropType>); static_assert(std::is_same_v<decltype(SanitizePropertyFunc(std::declval<PropType>())), FString>); // Case where the user toggle the UseCustomValue checkbox. if (ChangeType == EPropertyChangeType::ToggleEditable) { // Back to default value if we are not using a custom value. if (!bUsePropValue) { this->*PropMemberPtr = PropDefaultValue; } UE::StructUtils::ApplyChangesToSinglePropertyDesc( InSessionName.UsePropSessionName, *PropertyDesc, PropertyHandle, [&SanitizePropertyFunc, bUsePropValue, PropValue = this->*PropMemberPtr, &PropNames](FPropertyBagPropertyDesc& Desc) { if (bUsePropValue) { for (FName PropName : PropNames) { Desc.SetMetaData(PropName, SanitizePropertyFunc(PropValue)); } } else { for (FName PropName : PropNames) { Desc.RemoveMetadata(PropName); } } }); } else // Modified the value per se. { UE::StructUtils::ApplyChangesToSinglePropertyDesc( InSessionName.PropSessionName, *PropertyDesc, PropertyHandle, [&SanitizePropertyFunc, PropValue = this->*PropMemberPtr, &PropNames](FPropertyBagPropertyDesc& Desc) { for (FName PropName : PropNames) { Desc.SetMetaData(PropName, SanitizePropertyFunc(PropValue)); } }); } };
164   Объявляет — auto SanitizeFloatFunc = [](float InFloat) -> FString {return FString::SanitizeFloat(InFloat);};
165   Объявляет — auto SanitizeUnitFunc = [](EUnit InUnit) -> FString {return FUnitConversion::GetUnitDisplayString(InUnit);};
166   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Numeric, ClampMin))
168     Вызывает TreatPropertyChange(ClampMinSessionName, bUseClampMin, &FPropertyBagPropertyMetadata_Numeric::ClampMin, DefaultClampMin, {ClampMinName}, SanitizeFloatFunc)
176   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Numeric, ClampMax))
178     Вызывает TreatPropertyChange(ClampMaxSessionName, bUseClampMax, &FPropertyBagPropertyMetadata_Numeric::ClampMax, DefaultClampMax, {ClampMaxName}, SanitizeFloatFunc)
186   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Numeric, UIMin))
188     Вызывает TreatPropertyChange(UIMinSessionName, bUseUIMin, &FPropertyBagPropertyMetadata_Numeric::UIMin, DefaultUIMin, {UIMinName}, SanitizeFloatFunc)
196   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Numeric, UIMax))
198     Вызывает TreatPropertyChange(UIMaxSessionName, bUseUIMax, &FPropertyBagPropertyMetadata_Numeric::UIMax, DefaultUIMax, {UIMaxName}, SanitizeFloatFunc)
206   Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(FPropertyBagPropertyMetadata_Numeric, Unit))
208     Вызывает TreatPropertyChange(UnitSessionName, bUseUnit, &FPropertyBagPropertyMetadata_Numeric::Unit, DefaultUnit, {UnitsName, ForceUnitsName}, SanitizeUnitFunc)
```

<a id="sym-1106380"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10302

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 131 · function

```
FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10302(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 131–146

```
130 Захват лямбды — [&SanitizePropertyFunc, bUsePropValue, PropValue = this->*PropMemberPtr, &PropNames]
132 Если (bUsePropValue)
134   Перебор — for (FName PropName : PropNames)
136     Вызывает Desc.SetMetaData(PropName, SanitizePropertyFunc(PropValue))
139 Иначе
141   Перебор — for (FName PropName : PropNames)
143     Вызывает Desc.RemoveMetadata(PropName)
```

<a id="sym-1106381"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10402

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 155 · function

```
FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10402(FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 155–160

```
154 Захват лямбды — [&SanitizePropertyFunc, PropValue = this->*PropMemberPtr, &PropNames]
156 Перебор — for (FName PropName : PropNames)
158   Вызывает Desc.SetMetaData(PropName, SanitizePropertyFunc(PropValue))
```

<a id="sym-1106382"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10502

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 164 · function

```
FString FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10502(float InFloat)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает FString::SanitizeFloat(InFloat)
```

<a id="sym-1106383"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10602

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 165 · function

```
FString FPropertyBagPropertyMetadata_Numeric::PostEditChange::__anona71accf10602(EUnit InUnit)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает FUnitConversion::GetUnitDisplayString(InUnit)
```

<a id="sym-1106384"></a>

## UPropertyBagHierarchyProperty::Initialize

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 218 · function

```
void UPropertyBagHierarchyProperty::Initialize(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 218–221

```
220 Вызывает SetIdentity(ConstructIdentity(InPropertyDesc))
```

<a id="sym-1106385"></a>

## UPropertyBagHierarchyProperty::GetArchetype

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 223 · function

```
UPropertyBagHierarchyProperty * UPropertyBagHierarchyProperty::GetArchetype() const
```

AST · строки 223–233

```
226 Объявляет — UPropertyBagHierarchyProperty* PropertyBagHierarchyProperty = NewObject<UPropertyBagHierarchyProperty>(GetTransientPackageAsObject(), NAME_None, RF_ArchetypeObject);
228 Перебор — for (const FInstancedStruct& MetaDataElement : PropertyMetadata.Values)
230   Вызывает PropertyBagHierarchyProperty->FindOrAddPropertyMetaData(MetaDataElement.GetScriptStruct())
232 Возвращает PropertyBagHierarchyProperty
```

<a id="sym-1106386"></a>

## UPropertyBagHierarchyProperty::ConstructIdentity

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 235 · function

```
FHierarchyElementIdentity UPropertyBagHierarchyProperty::ConstructIdentity(const FPropertyBagPropertyDesc & PropertyDesc)
```

Возвращает результат FHierarchyElementIdentity с аргументами {PropertyDesc.ID}, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает FHierarchyElementIdentity({PropertyDesc.ID}, {})
```

<a id="sym-1106387"></a>

## UPropertyBagHierarchyProperty::GetPropertyId

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 240 · function

```
FGuid UPropertyBagHierarchyProperty::GetPropertyId() const
```

AST · строки 240–248

```
242 Если (Identity.Guids.Num() == 1)
244   Возвращает Identity.Guids[0]
247 Возвращает FGuid()
```

<a id="sym-1106388"></a>

## UPropertyBagHierarchyProperty::FindOrAddPropertyMetaData

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 250 · function

```
FInstancedStruct * UPropertyBagHierarchyProperty::FindOrAddPropertyMetaData(const UScriptStruct * InScriptStruct)
```

AST · строки 250–258

```
252 Если (!ContainsPropertyMetaDataOfType(InScriptStruct))
254   Возвращает &PropertyMetadata.Values.Add_GetRef(FInstancedStruct(InScriptStruct))
257 Возвращает FindPropertyMetaDataOfTypeMutable(InScriptStruct)
```

<a id="sym-1106389"></a>

## UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 260 · function

```
bool UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType(const UScriptStruct * InScriptStruct)
```

AST · строки 260–268

```
262 Объявляет — FInstancedStruct* FoundStruct = PropertyMetadata.Values.FindByPredicate([InScriptStruct](const FInstancedStruct& Candidate) { return Candidate.GetScriptStruct() == InScriptStruct; });
267 Возвращает FoundStruct ? true : false
```

<a id="sym-1106390"></a>

## UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType::__anona71accf10702

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 263 · function

```
UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType::__anona71accf10702(const FInstancedStruct& Candidate)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [InScriptStruct]
264 Возвращает Candidate.GetScriptStruct() == InScriptStruct
```

<a id="sym-1106391"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 270 · function

```
const FInstancedStruct * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType(const UScriptStruct * InScriptStruct) const
```

AST · строки 270–283

```
272 Объявляет — const FInstancedStruct* FoundStruct = PropertyMetadata.Values.FindByPredicate([InScriptStruct](const FInstancedStruct& Candidate) { return Candidate.GetScriptStruct() == InScriptStruct; });
277 Если (FoundStruct)
279   Возвращает FoundStruct
282 Возвращает nullptr
```

<a id="sym-1106392"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType::__anona71accf10802

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 273 · function

```
UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType::__anona71accf10802(const FInstancedStruct& Candidate)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [InScriptStruct]
274 Возвращает Candidate.GetScriptStruct() == InScriptStruct
```

<a id="sym-1106393"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 285 · function

```
FInstancedStruct * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable(const UScriptStruct * InScriptStruct)
```

AST · строки 285–298

```
287 Объявляет — FInstancedStruct* FoundStruct = PropertyMetadata.Values.FindByPredicate([InScriptStruct](const FInstancedStruct& Candidate) { return Candidate.GetScriptStruct() == InScriptStruct; });
292 Если (FoundStruct)
294   Возвращает FoundStruct
297 Возвращает nullptr
```

<a id="sym-1106394"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable::__anona71accf10902

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 288 · function

```
UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable::__anona71accf10902(const FInstancedStruct& Candidate)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [InScriptStruct]
289 Возвращает Candidate.GetScriptStruct() == InScriptStruct
```

<a id="sym-1106395"></a>

## FPropertyBagHierarchyPropertyViewModel::FPropertyBagHierarchyPropertyViewModel

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 300 · function

```
FPropertyBagHierarchyPropertyViewModel::FPropertyBagHierarchyPropertyViewModel(UPropertyBagHierarchyProperty * InProperty,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

AST · строки 300–304

```
301 Инициализирует — : FHierarchyItemViewModel(InProperty, InParent, InHierarchyViewModel)
302 Пустое тело функции.
```

<a id="sym-1106396"></a>

## FPropertyBagHierarchyPropertyViewModel::UpdateMetaData

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 306 · function

```
void FPropertyBagHierarchyPropertyViewModel::UpdateMetaData()
```

AST · строки 306–343

```
308 Объявляет — const FPropertyBagPropertyDesc* Desc = GetPropertyDesc();
309 Если (Desc == nullptr)
311   Завершает вызов без значения
314 Объявляет — TSharedPtr<IPropertyHandle> PropertyBagHandle = Cast<UPropertyBagHierarchyViewModel>(HierarchyViewModel.Get())->GetPropertyBagHandle();
317 Если (!PropertyBagHandle.IsValid() || !PropertyBagHandle->IsValidHandle())
319   Завершает вызов без значения
323 Если (const UPropertyBagSchema* PropertyBagSchemaCDO = UE::StructUtils::ExtractPropertyBagSchemaCDO(PropertyBagHandle.ToSharedRef()))
325   Объявляет — TArray<UScriptStruct*> AvailableMetaDataTypes = PropertyBagSchemaCDO->GetHierarchyPropertyMetaDataTypes(*Desc);
327   Вызывает GetDataMutable<UPropertyBagHierarchyProperty>()->PropertyMetadata.Values.RemoveAll([AvailableMetaDataTypes](const FInstancedStruct& RemovalCandidate) { return !AvailableMetaDataTypes.Contains(RemovalCandidate.GetScriptStruct()); })
332   Перебор — for (UScriptStruct* AvailableType : AvailableMetaDataTypes)
334     Вызывает GetDataMutable<UPropertyBagHierarchyProperty>()->FindOrAddPropertyMetaData(AvailableType)
338   Вызывает GetDataMutable<UPropertyBagHierarchyProperty>()->PropertyMetadata.Values.Sort([AvailableMetaDataTypes](const FInstancedStruct& StructA, const FInstancedStruct& StructB) { return AvailableMetaDataTypes.IndexOfByKey(StructA.GetScriptStruct()) < AvailableMetaDataTypes.IndexOfByKey(StructB.GetScriptStruct()); })
```

<a id="sym-1106397"></a>

## FPropertyBagHierarchyPropertyViewModel::UpdateMetaData::__anona71accf10a02

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 328 · function

```
FPropertyBagHierarchyPropertyViewModel::UpdateMetaData::__anona71accf10a02(const FInstancedStruct& RemovalCandidate)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [AvailableMetaDataTypes]
329 Возвращает !AvailableMetaDataTypes.Contains(RemovalCandidate.GetScriptStruct())
```

<a id="sym-1106398"></a>

## FPropertyBagHierarchyPropertyViewModel::UpdateMetaData::__anona71accf10b02

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 339 · function

```
FPropertyBagHierarchyPropertyViewModel::UpdateMetaData::__anona71accf10b02(const FInstancedStruct& StructA, const FInstancedStruct& StructB)
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [AvailableMetaDataTypes]
340 Возвращает AvailableMetaDataTypes.IndexOfByKey(StructA.GetScriptStruct()) < AvailableMetaDataTypes.IndexOfByKey(StructB.GetScriptStruct())
```

<a id="sym-1106399"></a>

## FPropertyBagHierarchyPropertyViewModel::DoesExternalDataStillExist

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 345 · function

```
bool FPropertyBagHierarchyPropertyViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

AST · строки 345–349

```
348 Возвращает GetPropertyDesc() ? true : false
```

<a id="sym-1106400"></a>

## FPropertyBagHierarchyPropertyViewModel::SyncViewModelsToDataInternal

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 351 · function

```
void FPropertyBagHierarchyPropertyViewModel::SyncViewModelsToDataInternal()
```

Передаёт управление UpdateMetaData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает UpdateMetaData()
```

<a id="sym-1106401"></a>

## FPropertyBagHierarchyPropertyViewModel::GetPropertyDesc

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 356 · function

```
const FPropertyBagPropertyDesc * FPropertyBagHierarchyPropertyViewModel::GetPropertyDesc() const
```

AST · строки 356–359

```
358 Возвращает Cast<UPropertyBagHierarchyViewModel>(HierarchyViewModel)->GetPropertyDescForProperty(GetData<UPropertyBagHierarchyProperty>()->GetPropertyId())
```

<a id="sym-1106402"></a>

## FPropertyBagHierarchyPropertyViewModel::PostEditChange

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 361 · function

```
void FPropertyBagHierarchyPropertyViewModel::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 361–380

```
363 Если (PropertyChangedEvent.Property)
365   Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(PropertyChangedEvent.Property->Owner.ToUObject()))
367     Объявляет — FInstancedStruct* FoundStruct = GetDataMutable<UPropertyBagHierarchyProperty>()->PropertyMetadata.Values.FindByPredicate([ScriptStruct](const FInstancedStruct& Candidate) { return Candidate.GetScriptStruct() == ScriptStruct; });
372     Если (FoundStruct && FoundStruct->GetScriptStruct()->IsChildOf<FPropertyBagPropertyMetadata_Base>())
374       Вызывает FoundStruct->GetMutablePtr<FPropertyBagPropertyMetadata_Base>()->PostEditChange(PropertyChangedEvent, SharedThis(this))
379 Вызывает Cast<UPropertyBagHierarchyViewModel>(HierarchyViewModel)->RebuildDetails()
```

<a id="sym-1106403"></a>

## FPropertyBagHierarchyPropertyViewModel::PostEditChange::__anona71accf10c02

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 368 · function

```
FPropertyBagHierarchyPropertyViewModel::PostEditChange::__anona71accf10c02(const FInstancedStruct& Candidate)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [ScriptStruct]
369 Возвращает Candidate.GetScriptStruct() == ScriptStruct
```

<a id="sym-1106404"></a>

## FPropertyBagHierarchyPropertyViewModel::ToString

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 382 · function

```
FString FPropertyBagHierarchyPropertyViewModel::ToString() const
```

AST · строки 382–386

```
384 Объявляет — const FPropertyBagPropertyDesc* Desc = GetPropertyDesc();
385 Возвращает Desc ? Desc->Name.ToString() : TEXT("Unidentified")
```

<a id="sym-1106405"></a>

## UPropertyBagHierarchyViewModel::Initialize

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 388 · function

```
void UPropertyBagHierarchyViewModel::Initialize(UObject * InOwningObject,TSharedRef<FPropertyPath> InPropertyPath)
```

AST · строки 388–419

```
390 Если (!InOwningObject)
392   Завершает вызов без значения
395 Записывает в OwningObject значение InOwningObject
396 Записывает в PropertyPathToPropertyBag значение InPropertyPath
400 Объявляет — FPropertyRowGeneratorArgs Args;
401 Записывает в PropertyRowGenerator значение FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
402 Вызывает PropertyRowGenerator->SetObjects({InOwningObject})
403 Вызывает RegeneratePropertyBagHandle()
406 Если (GeneratedPropertyBagHandle.IsValid())
408   Записывает в PropertyBagSchema значение UE::StructUtils::ExtractPropertyBagSchemaCDO(GeneratedPropertyBagHandle.ToSharedRef())
409   Записывает в HierarchyRoot значение UE::StructUtils::ExtractHierarchyRoot(GeneratedPropertyBagHandle.ToSharedRef())
413 Вызывает AddMissingPropertiesToRoot(false)
416 Записывает в LastHash значение UE::StructUtils::CalcPropertyDescArrayHash(GetPropertyDescs())
418 Вызывает Super::Initialize()
```

<a id="sym-1106406"></a>

## UPropertyBagHierarchyViewModel::BeginDestroy

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 421 · function

```
void UPropertyBagHierarchyViewModel::BeginDestroy()
```

AST · строки 421–426

```
423 Вызывает Finalize()
425 Вызывает Super::BeginDestroy()
```

<a id="sym-1106407"></a>

## UPropertyBagHierarchyViewModel::RegeneratePropertyBagHandle

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 428 · function

```
void UPropertyBagHierarchyViewModel::RegeneratePropertyBagHandle()
```

AST · строки 428–439

```
430 Если (!PropertyPathToPropertyBag.IsValid() || !PropertyRowGenerator.IsValid())
432   Завершает вызов без значения
435 Если (TSharedPtr<IDetailTreeNode> TreeNode = FindNode(PropertyRowGenerator->GetRootTreeNodes(), PropertyPathToPropertyBag.ToSharedRef()))
437   Записывает в GeneratedPropertyBagHandle значение TreeNode->CreatePropertyHandle()
```

<a id="sym-1106408"></a>

## UPropertyBagHierarchyViewModel::GetPropertyDescForProperty

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 441 · function

```
const FPropertyBagPropertyDesc * UPropertyBagHierarchyViewModel::GetPropertyDescForProperty(FGuid PropertyId) const
```

AST · строки 441–452

```
443 Если (const FInstancedPropertyBag* PropertyBag = GetPropertyBag())
445   Если (const UPropertyBag* PropertyBagStruct = PropertyBag->GetPropertyBagStruct())
447     Возвращает PropertyBagStruct->FindPropertyDescByID(PropertyId)
451 Возвращает nullptr
```

<a id="sym-1106409"></a>

## UPropertyBagHierarchyViewModel::GetPropertyDescs

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 454 · function

```
TConstArrayView<FPropertyBagPropertyDesc> UPropertyBagHierarchyViewModel::GetPropertyDescs() const
```

AST · строки 454–465

```
456 Если (const FInstancedPropertyBag* PropertyBag = GetPropertyBag())
458   Если (const UPropertyBag* PropertyBagStruct = PropertyBag->GetPropertyBagStruct())
460     Возвращает PropertyBagStruct->GetPropertyDescs()
464 Возвращает {}
```

<a id="sym-1106410"></a>

## UPropertyBagHierarchyViewModel::SetPropertyUtilities

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 467 · function

```
void UPropertyBagHierarchyViewModel::SetPropertyUtilities(TSharedRef<IPropertyUtilities> InPropertyUtilities)
```

Выполняет присваивание PropertyUtilities из InPropertyUtilities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 467–470

```
469 Записывает в PropertyUtilities значение InPropertyUtilities
```

<a id="sym-1106411"></a>

## UPropertyBagHierarchyViewModel::RebuildDetails

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 472 · function

```
void UPropertyBagHierarchyViewModel::RebuildDetails() const
```

AST · строки 472–480

```
476 Если (PropertyUtilities.IsValid())
478   Вызывает PropertyUtilities.Pin()->RequestForceRefresh()
```

<a id="sym-1106412"></a>

## UPropertyBagHierarchyViewModel::Tick

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 482 · function

```
void UPropertyBagHierarchyViewModel::Tick(float DeltaTime)
```

AST · строки 482–498

```
485 Если (!GeneratedPropertyBagHandle.IsValid() || !GeneratedPropertyBagHandle->IsValidHandle())
487   Вызывает RegeneratePropertyBagHandle()
491 Объявляет — uint64 CurrentHash = UE::StructUtils::CalcPropertyDescArrayHash(GetPropertyDescs());
492 Если (LastHash != CurrentHash)
494   Вызывает AddMissingPropertiesToRoot(false)
495   Вызывает RequestFullRefreshNextFrame()
496   Записывает в LastHash значение CurrentHash
```

<a id="sym-1106413"></a>

## UPropertyBagHierarchyViewModel::IsTickable

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 500 · function

```
bool UPropertyBagHierarchyViewModel::IsTickable() const
```

AST · строки 500–508

```
505 Возвращает !HasAnyFlags(RF_ClassDefaultObject | RF_MirroredGarbage) && !IsUnreachable() && IsInitialized() && !IsFinalized()
```

<a id="sym-1106414"></a>

## UPropertyBagHierarchyViewModel::GetStatId

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 510 · function

```
TStatId UPropertyBagHierarchyViewModel::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами PropertyBagHierarchyViewModel, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(PropertyBagHierarchyViewModel, STATGROUP_Tickables)
```

<a id="sym-1106415"></a>

## UPropertyBagHierarchyViewModel::GetHierarchyRoot

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 515 · function

```
UHierarchyRoot * UPropertyBagHierarchyViewModel::GetHierarchyRoot() const
```

Возвращает результат HierarchyRoot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает HierarchyRoot.Get()
```

<a id="sym-1106416"></a>

## UPropertyBagHierarchyViewModel::OnHierarchyChanged

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 520 · function

```
void UPropertyBagHierarchyViewModel::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

AST · строки 520–545

```
522 Вызывает Super::OnHierarchyChanged(Payload)
524 Если (Payload.IsValid())
526   Если (Payload.GetScriptStruct() == FHierarchyChangedPayload_ElementsDeleted::StaticStruct())
528     Объявляет — TArray<TSharedPtr<FHierarchyElementViewModel>> DeletedElementViewModel = Payload.GetPtr<FHierarchyChangedPayload_ElementsDeleted>()->DeletedElementViewModels;
530     Объявляет — bool bContainsHierarchyElement = DeletedElementViewModel.ContainsByPredicate([](TSharedPtr<FHierarchyElementViewModel> Candidate) { return Candidate->GetData()->IsA<UHierarchyCategory>() || Candidate->GetData()->IsA<UHierarchyItem>(); });
537     Если (bContainsHierarchyElement)
539       Вызывает AddMissingPropertiesToRoot(true)
544 Вызывает RebuildDetails()
```

<a id="sym-1106417"></a>

## UPropertyBagHierarchyViewModel::OnHierarchyChanged::__anona71accf10d02

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 531 · function

```
UPropertyBagHierarchyViewModel::OnHierarchyChanged::__anona71accf10d02(TSharedPtr<FHierarchyElementViewModel> Candidate)
```

Лямбда AST · строки 531–533

```
530 Захват лямбды — []
532 Возвращает Candidate->GetData()->IsA<UHierarchyCategory>() || Candidate->GetData()->IsA<UHierarchyItem>()
```

<a id="sym-1106418"></a>

## UPropertyBagHierarchyViewModel::GetCategoryDataClass

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 547 · function

```
TSubclassOf<UHierarchyCategory> UPropertyBagHierarchyViewModel::GetCategoryDataClass() const
```

AST · строки 547–555

```
549 Если (PropertyBagSchema.IsValid())
551   Возвращает PropertyBagSchema->GetHierarchyCategoryType()
554 Возвращает nullptr
```

<a id="sym-1106419"></a>

## UPropertyBagHierarchyViewModel::GetSectionDataClass

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 557 · function

```
TSubclassOf<UHierarchySection> UPropertyBagHierarchyViewModel::GetSectionDataClass() const
```

AST · строки 557–565

```
559 Если (PropertyBagSchema.IsValid())
561   Возвращает PropertyBagSchema->GetHierarchySectionType()
564 Возвращает nullptr
```

<a id="sym-1106420"></a>

## UPropertyBagHierarchyViewModel::CreateCustomViewModelForElement

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 567 · function

```
TSharedPtr<FHierarchyElementViewModel> UPropertyBagHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

AST · строки 567–581

```
569 Если (UPropertyBagHierarchyProperty* Property = Cast<UPropertyBagHierarchyProperty>(Element))
571   Возвращает MakeShared<FPropertyBagHierarchyPropertyViewModel>(Property, Parent.ToSharedRef(), this)
573 Если (UHierarchyRoot* Root = Cast<UHierarchyRoot>(Element))
576   Объявляет — bool bIsForHierarchy = GetHierarchyRoot() == Element;
577   Возвращает MakeShared<FPropertyBagHierarchyScriptRootViewModel>(Root, this, bIsForHierarchy)
580 Возвращает nullptr
```

<a id="sym-1106421"></a>

## UPropertyBagHierarchyViewModel::PostUndo

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 583 · function

```
void UPropertyBagHierarchyViewModel::PostUndo(bool bSuccess)
```

AST · строки 583–588

```
585 Вызывает RebuildDetails()
587 Вызывает Super::PostUndo(bSuccess)
```

<a id="sym-1106422"></a>

## UPropertyBagHierarchyViewModel::PostRedo

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 590 · function

```
void UPropertyBagHierarchyViewModel::PostRedo(bool bSuccess)
```

AST · строки 590–595

```
592 Вызывает RebuildDetails()
594 Вызывает Super::PostRedo(bSuccess)
```

<a id="sym-1106423"></a>

## UPropertyBagHierarchyViewModel::GetPropertyBag

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 597 · function

```
const FInstancedPropertyBag * UPropertyBagHierarchyViewModel::GetPropertyBag() const
```

AST · строки 597–614

```
599 Если (PropertyPathToPropertyBag.IsValid() && OwningObject.IsValid())
601   Возвращает PropertyPathToPropertyBag->GetLeafMostProperty().Property->ContainerPtrToValuePtr<FInstancedPropertyBag>(OwningObject.Get())
604 Если (GeneratedPropertyBagHandle.IsValid() && GeneratedPropertyBagHandle->IsValidHandle())
606   Объявляет — void* DataPtr = nullptr;
607   Если (GeneratedPropertyBagHandle->GetValueData(DataPtr) == FPropertyAccess::Result::Success)
609     Возвращает (const FInstancedPropertyBag*) DataPtr
613 Возвращает nullptr
```

<a id="sym-1106424"></a>

## UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 616 · function

```
void UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot(bool bSendNotification)
```

AST · строки 616–664

```
618 Если (!HierarchyRoot.IsValid() || !PropertyBagSchema.IsValid())
620   Завершает вызов без значения
623 Объявляет — const FInstancedPropertyBag* InstancedPropertyBag = GetPropertyBag();
624 Объявляет — const UPropertyBag* PropertyBag = InstancedPropertyBag ? InstancedPropertyBag->GetPropertyBagStruct() : nullptr;
627 Если (!PropertyBag || PropertyBag->GetPropertyDescs().IsEmpty())
629   Завершает вызов без значения
632 Объявляет — TArray<UPropertyBagHierarchyProperty*> NewProperties;
634 Объявляет — TArray<const UPropertyBagHierarchyProperty*> AllContainedProperties;
635 Вызывает HierarchyRoot->GetChildrenOfType(AllContainedProperties, true)
637 Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
639   Если (!AllContainedProperties.ContainsByPredicate([Desc](const UPropertyBagHierarchyProperty* Candidate) { return Candidate->GetPropertyId() == Desc.ID; }))
644     Объявляет — UPropertyBagHierarchyProperty* NewHierarchyProperty = NewObject<UPropertyBagHierarchyProperty>(HierarchyRoot.Get());
645     Вызывает NewHierarchyProperty->Initialize(Desc)
646     Вызывает HierarchyRoot->GetChildrenMutable().Add(NewHierarchyProperty)
647     Вызывает NewProperties.Add(NewHierarchyProperty)
651 Если (NewProperties.Num() > 0)
653   Если (HierarchyRootViewModel.IsValid())
655     Вызывает HierarchyRootViewModel->SyncViewModelsToData()
658   Если (bSendNotification)
660     Объявляет — FNotificationInfo Info(FText::FormatOrdered(LOCTEXT("AddedMissingPropertiesToRoot", "Added missing {0}|plural(one=property, other=properties) to the hierarchy root."), NewProperties.Num()));
661     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1106425"></a>

## UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot::__anona71accf10e02

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 640 · function

```
UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot::__anona71accf10e02(const UPropertyBagHierarchyProperty* Candidate)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — [Desc]
641 Возвращает Candidate->GetPropertyId() == Desc.ID
```

<a id="sym-1106426"></a>

## UPropertyBagHierarchyViewModel::FindPropertyHandleRecursive

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 666 · function

```
bool UPropertyBagHierarchyViewModel::FindPropertyHandleRecursive(const TSharedPtr<IPropertyHandle> & PropertyHandle,TSharedRef<FPropertyPath> PropertyPath)
```

AST · строки 666–691

```
668 Если (PropertyHandle && PropertyHandle->IsValidHandle())
670   Объявляет — uint32 ChildrenCount = 0;
671   Вызывает PropertyHandle->GetNumChildren(ChildrenCount)
672   Цикл — for (uint32 Index = 0; Index < ChildrenCount; ++Index)
674     Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(Index);
675     Если (FindPropertyHandleRecursive(ChildHandle, PropertyPath))
677       Возвращает true
681   Если (PropertyHandle->GetProperty())
683     Если (FPropertyPath::AreEqual(PropertyHandle->CreateFPropertyPath().ToSharedRef(), PropertyPath))
685       Возвращает true
690 Возвращает false
```

<a id="sym-1106427"></a>

## UPropertyBagHierarchyViewModel::FindTreeNodeRecursive

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 693 · function

```
TSharedPtr<IDetailTreeNode> UPropertyBagHierarchyViewModel::FindTreeNodeRecursive(const TSharedRef<IDetailTreeNode> & RootNode,TSharedRef<FPropertyPath> PropertyPath)
```

AST · строки 693–713

```
695 Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
696 Вызывает RootNode->GetChildren(Children)
697 Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
699   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(Child, PropertyPath);
700   Если (FoundNode.IsValid())
702     Возвращает FoundNode
706 Объявляет — TSharedPtr<IPropertyHandle> Handle = RootNode->CreatePropertyHandle();
707 Если (FindPropertyHandleRecursive(Handle, PropertyPath))
709   Возвращает RootNode
712 Возвращает nullptr
```

<a id="sym-1106428"></a>

## UPropertyBagHierarchyViewModel::FindNode

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 715 · function

```
TSharedPtr<IDetailTreeNode> UPropertyBagHierarchyViewModel::FindNode(const TArray<TSharedRef<IDetailTreeNode>> & RootNodes,TSharedRef<FPropertyPath> PropertyPath)
```

AST · строки 715–727

```
717 Перебор — for (const TSharedRef<IDetailTreeNode>& CategoryNode : RootNodes)
719   Объявляет — TSharedPtr<IDetailTreeNode> FoundNode = FindTreeNodeRecursive(CategoryNode, PropertyPath);
720   Если (FoundNode.IsValid())
722     Возвращает FoundNode
726 Возвращает nullptr
```

<a id="sym-1106429"></a>

## FPropertyBagHierarchyScriptRootViewModel::PostEditHierarchyStructure

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 729 · function

```
void FPropertyBagHierarchyScriptRootViewModel::PostEditHierarchyStructure()
```

AST · строки 729–736

```
731 Вызывает FHierarchyRootViewModel::PostEditHierarchyStructure()
732 Если (UPropertyBagHierarchyRoot* PropBagRootViewModel = Cast<UPropertyBagHierarchyRoot>(Element))
734   Вызывает PropBagRootViewModel->OnHierarchyModified.Broadcast()
```

<a id="sym-1106430"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::FPropertyBagHierarchyViewModelPropertyEditorPolicy

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 738 · function

```
FPropertyBagHierarchyViewModelPropertyEditorPolicy::FPropertyBagHierarchyViewModelPropertyEditorPolicy()
```

Передаёт управление PropertyEditorPolicy::RegisterArchetypePolicy с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает PropertyEditorPolicy::RegisterArchetypePolicy(this)
```

<a id="sym-1106431"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::~FPropertyBagHierarchyViewModelPropertyEditorPolicy

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 743 · function

```
FPropertyBagHierarchyViewModelPropertyEditorPolicy::~FPropertyBagHierarchyViewModelPropertyEditorPolicy()
```

Передаёт управление PropertyEditorPolicy::UnregisterArchetypePolicy с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 743–746

```
745 Вызывает PropertyEditorPolicy::UnregisterArchetypePolicy(this)
```

<a id="sym-1106432"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::GetArchetypeForObject

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/PropertyBagHierarchyViewModel.cpp, строка 748 · function

```
UObject * FPropertyBagHierarchyViewModelPropertyEditorPolicy::GetArchetypeForObject(const UObject * Object) const
```

AST · строки 748–755

```
750 Если (const UPropertyBagHierarchyProperty* PropertyBagProperty = Cast<UPropertyBagHierarchyProperty>(Object))
752   Возвращает PropertyBagProperty->GetArchetype()
754 Возвращает {}
```

<a id="sym-1106433"></a>

## SPropertyBagHierarchyEditor::Construct

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 22 · function

```
void SPropertyBagHierarchyEditor::Construct(const FArguments & InArgs,TSharedRef<FPropertyBagHierarchyViewModelOwner> InHierarchyViewModelOwner)
```

AST · строки 22–71

```
24 Записывает в OnCloseRequested значение InArgs._OnCloseRequested
26 Записывает в HierarchyViewModelOwner значение InHierarchyViewModelOwner
27 Объявляет — UPropertyBagHierarchyViewModel* HierarchyViewModel = HierarchyViewModelOwner->Get();
29 Объявляет — TSharedPtr<IPropertyHandle> PropertyBagHandle = HierarchyViewModel->GetPropertyBagHandle();
30 Если (!PropertyBagHandle.IsValid())
32   Вызывает UE_LOGF(LogStructUtilsEditor, Warning, "SPropertyBagHierarchyEditor::Construct — HierarchyViewModel has no valid property bag handle.")
33   Завершает вызов без значения
36 Записывает в PropertyBagSchemaCDO значение UE::StructUtils::ExtractPropertyBagSchemaCDO(PropertyBagHandle.ToSharedRef())
37 Записывает в HierarchyRoot значение HierarchyViewModel->GetHierarchyRoot()
39 Если (!PropertyBagSchemaCDO.IsValid())
41   Вызывает UE_LOGF(LogStructUtilsEditor, Warning, "SPropertyBagHierarchyEditor::Construct — Failed to extract PropertyBagSchema CDO.")
42   Завершает вызов без значения
45 Если (!HierarchyRoot.IsValid())
47   Вызывает UE_LOGF(LogStructUtilsEditor, Warning, "SPropertyBagHierarchyEditor::Construct — HierarchyViewModel has no valid hierarchy root.")
48   Завершает вызов без значения
51 Объявляет — TArray<UObject*> OutOuterObjects;
52 Вызывает PropertyBagHandle->GetOuterObjects(OutOuterObjects)
53 Вызывает Algo::Transform(OutOuterObjects, OuterObjects, [](UObject* Object) { return TWeakObjectPtr<UObject>(Object); })
58 Если (GEditor)
60   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
62     Вызывает AssetEditorSubsystem->OnAssetClosedInEditor().AddSP(this, &SPropertyBagHierarchyEditor::OnAssetEditorClosed)
66 Операция — ChildSlot [ SNew(SDataHierarchyEditor, HierarchyViewModel) .OnGenerateRowContentWidget(this, &SPropertyBagHierarchyEditor::OnGenerateRowContentWidget) ]
```

<a id="sym-1106434"></a>

## SPropertyBagHierarchyEditor::Construct::__anon1fb57fbf0102

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 54 · function

```
SPropertyBagHierarchyEditor::Construct::__anon1fb57fbf0102(UObject* Object)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Возвращает TWeakObjectPtr<UObject>(Object)
```

<a id="sym-1106435"></a>

## SPropertyBagHierarchyEditor::GetPropertyBagHandle

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 73 · function

```
TSharedPtr<IPropertyHandle> SPropertyBagHierarchyEditor::GetPropertyBagHandle() const
```

AST · строки 73–81

```
75 Если (HierarchyViewModelOwner.IsValid())
77   Возвращает HierarchyViewModelOwner->Get()->GetPropertyBagHandle()
80 Возвращает nullptr
```

<a id="sym-1106436"></a>

## SPropertyBagHierarchyEditor::~SPropertyBagHierarchyEditor

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 83 · function

```
SPropertyBagHierarchyEditor::~SPropertyBagHierarchyEditor()
```

AST · строки 83–94

```
85 Если (GEditor)
87   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
89     Вызывает AssetEditorSubsystem->OnAssetClosedInEditor().RemoveAll(this)
93 Вызывает HierarchyViewModelOwner.Reset()
```

<a id="sym-1106437"></a>

## SPropertyBagHierarchyEditor::NavigateToProperty

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 96 · function

```
void SPropertyBagHierarchyEditor::NavigateToProperty(const FPropertyBagPropertyDesc & PropertyDesc,bool bAddIfNotFound)
```

AST · строки 96–143

```
98 Если (!HierarchyViewModelOwner.IsValid())
100   Завершает вызов без значения
103 Объявляет — UPropertyBagHierarchyViewModel* HierarchyViewModel = HierarchyViewModelOwner->Get();
105 Объявляет — FHierarchyElementIdentity Identity = UPropertyBagHierarchyProperty::ConstructIdentity(PropertyDesc);
106 Объявляет — TSharedPtr<FHierarchyElementViewModel> FoundViewModel = HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, true);
108 Если (!FoundViewModel.IsValid())
110   Если (bAddIfNotFound)
112     Объявляет — UHierarchyElement* Root = HierarchyViewModel->GetHierarchyRootViewModel()->GetDataMutable();
114     Объявляет — UPropertyBagHierarchyProperty* NewHierarchyProperty = NewObject<UPropertyBagHierarchyProperty>(Root);
115     Вызывает NewHierarchyProperty->Initialize(PropertyDesc)
116     Вызывает Root->GetChildrenMutable().Add(NewHierarchyProperty)
117     Вызывает HierarchyViewModel->GetHierarchyRootViewModel()->SyncViewModelsToData()
118     Записывает в FoundViewModel значение HierarchyViewModel->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, false)
120     Вызывает HierarchyViewModel->SetActiveHierarchySection(nullptr)
122     Вызывает HierarchyViewModel->RebuildDetails()
124     Объявляет — FNotificationInfo Info(FText::FormatOrdered(LOCTEXT("MissingHierarchyPropertyAdded", "Property {0} was added to the hierarchy so it can be edited."), FText::FromName(PropertyDesc.Name)));
127     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
133 Вызывает RegisterActiveTimer(0.25f, FWidgetActiveTimerDelegate::CreateLambda([this, Identity](double InCurrentTime, float InDeltaTime) { if (HierarchyViewModelOwner.IsValid()) { UPropertyBagHierarchyViewModel* VM = HierarchyViewModelOwner->Get(); VM->NavigateToElementInHierarchy(VM->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, true).ToSharedRef()); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1106438"></a>

## SPropertyBagHierarchyEditor::NavigateToProperty::__anon1fb57fbf0202

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 134 · function

```
SPropertyBagHierarchyEditor::NavigateToProperty::__anon1fb57fbf0202(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 134–142

```
133 Захват лямбды — [this, Identity]
135 Если (HierarchyViewModelOwner.IsValid())
137   Объявляет — UPropertyBagHierarchyViewModel* VM = HierarchyViewModelOwner->Get();
138   Вызывает VM->NavigateToElementInHierarchy(VM->GetHierarchyRootViewModel()->FindViewModelForChild(Identity, true).ToSharedRef())
141 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1106439"></a>

## SPropertyBagHierarchyEditor::OnGenerateRowContentWidget

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 145 · function

```
TSharedRef<SWidget> SPropertyBagHierarchyEditor::OnGenerateRowContentWidget(TSharedRef<FHierarchyElementViewModel> ElementViewModel) const
```

AST · строки 145–177

```
147 Если (ElementViewModel->GetDataMutable()->IsA<UPropertyBagHierarchyProperty>())
149   Объявляет — TSharedRef<FPropertyBagHierarchyPropertyViewModel> HierarchyPropertyViewModel = StaticCastSharedRef<FPropertyBagHierarchyPropertyViewModel>(ElementViewModel);
151   Объявляет — const FPropertyBagPropertyDesc* Desc = HierarchyPropertyViewModel->GetPropertyDesc();
152   Объявляет — FEdGraphPinType PinType = Desc ? UE::StructUtils::GetPropertyDescAsPin(*Desc) : FEdGraphPinType();
154   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType)) .ColorAndOpacity(PropertyBagSchemaCDO->GetPinTypeColor(PinType)) ] + SHorizontalBox::Slot() [ SNew(SHierarchyElement, HierarchyPropertyViewModel) ]
169 Если (ElementViewModel->GetDataMutable()->IsA<UPropertyBagHierarchyCategory>())
171   Объявляет — TSharedRef<FHierarchyCategoryViewModel> HierarchyCategoryViewModel = StaticCastSharedRef<FHierarchyCategoryViewModel>(ElementViewModel);
172   Возвращает SNew(SHierarchyElement, HierarchyCategoryViewModel) .Style(&FDataHierarchyEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("HierarchyEditor.Category"))
176 Возвращает SNew(STextBlock).Text(ElementViewModel->ToStringAsText())
```

<a id="sym-1106440"></a>

## SPropertyBagHierarchyEditor::OnAssetEditorClosed

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.cpp, строка 179 · function

```
void SPropertyBagHierarchyEditor::OnAssetEditorClosed(UObject * Object,IAssetEditorInstance * AssetEditorInstance) const
```

AST · строки 179–185

```
181 Если (OuterObjects.Contains(Object))
183   Вызывает OnCloseRequested.ExecuteIfBound()
```

<a id="sym-1106441"></a>

## SPropertyBagHierarchyEditor::SLATE_BEGIN_ARGS

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 25 · function

```
SPropertyBagHierarchyEditor::SLATE_BEGIN_ARGS(SPropertyBagHierarchyEditor)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1106442"></a>

## SPropertyBagHierarchyEditor::SLATE_EVENT

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 27 · prototype

```
SPropertyBagHierarchyEditor::SLATE_EVENT(FSimpleDelegate,OnCloseRequested)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1106443"></a>

## SPropertyBagHierarchyEditor::~SPropertyBagHierarchyEditor

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 31 · prototype

```
UE_API SPropertyBagHierarchyEditor::~SPropertyBagHierarchyEditor()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106436)

<a id="sym-1106444"></a>

## SPropertyBagHierarchyEditor::GetPropertyBagHandle

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 34 · prototype

```
UE_API TSharedPtr<IPropertyHandle> SPropertyBagHierarchyEditor::GetPropertyBagHandle() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106435)

Комментарий исходника

```
Returns the property handle that we generated ourselves via property row generator.
```

<a id="sym-1106445"></a>

## SPropertyBagHierarchyEditor::GetHierarchyRoot

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 37 · function

```
UHierarchyRoot * SPropertyBagHierarchyEditor::GetHierarchyRoot() const
```

Возвращает результат HierarchyRoot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает HierarchyRoot.Get()
```

<a id="sym-1106446"></a>

## SPropertyBagHierarchyEditor::NavigateToProperty

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 38 · prototype

```
UE_API void SPropertyBagHierarchyEditor::NavigateToProperty(const FPropertyBagPropertyDesc & PropertyDesc,bool bAddIfNotFound=false)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106437)

<a id="sym-1106447"></a>

## SPropertyBagHierarchyEditor::OnGenerateRowContentWidget

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 41 · prototype

```
TSharedRef<SWidget> SPropertyBagHierarchyEditor::OnGenerateRowContentWidget(TSharedRef<FHierarchyElementViewModel> ElementViewModel) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106439)

<a id="sym-1106448"></a>

## SPropertyBagHierarchyEditor::OnAssetEditorClosed

Source/Editor/StructUtilsEditor/Private/HierarchyEditor/SPropertyBagHierarchyEditor.h, строка 42 · prototype

```
void SPropertyBagHierarchyEditor::OnAssetEditorClosed(UObject * Object,IAssetEditorInstance * AssetEditorInstance) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106440)

<a id="sym-1106449"></a>

## FInstancedStructProvider::Reset

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 31 · function

```
void FInstancedStructProvider::Reset()
```

Выполняет присваивание StructProperty из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в StructProperty значение nullptr
```

<a id="sym-1106450"></a>

## FInstancedStructProvider::IsValid

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 36 · function

```
bool FInstancedStructProvider::IsValid() const
```

AST · строки 36–50

```
38 Объявляет — bool bHasValidData = false;
39 Вызывает EnumerateInstances([&bHasValidData](const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package) { if (ScriptStruct && Memory) { bHasValidData = true; return false; // Stop } return true; // Continue })
49 Возвращает bHasValidData
```

<a id="sym-1106451"></a>

## FInstancedStructProvider::IsValid::__anon6318c6660102

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 40 · function

```
FInstancedStructProvider::IsValid::__anon6318c6660102(const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package)
```

Лямбда AST · строки 40–47

```
39 Захват лямбды — [&bHasValidData]
41 Если (ScriptStruct && Memory)
43   Записывает в bHasValidData значение true
44   Возвращает false
46 Возвращает true
```

<a id="sym-1106452"></a>

## FInstancedStructProvider::GetBaseStructure

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 52 · function

```
const UStruct * FInstancedStructProvider::GetBaseStructure() const
```

AST · строки 52–76

```
55 Объявляет — auto FindCommonBaseStruct = [](const UScriptStruct* StructA, const UScriptStruct* StructB) { const UScriptStruct* CommonBaseStruct = StructA; while (CommonBaseStruct && StructB && !StructB->IsChildOf(CommonBaseStruct)) { CommonBaseStruct = Cast<UScriptStruct>(CommonBaseStruct->GetSuperStruct()); } return CommonBaseStruct; };
65 Объявляет — const UScriptStruct* CommonStruct = nullptr;
66 Вызывает EnumerateInstances([&CommonStruct, &FindCommonBaseStruct](const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package) { if (ScriptStruct) { CommonStruct = FindCommonBaseStruct(ScriptStruct, CommonStruct); } return true; // Continue })
75 Возвращает CommonStruct
```

<a id="sym-1106453"></a>

## FInstancedStructProvider::GetBaseStructure::__anon6318c6660202

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 56 · function

```
FInstancedStructProvider::GetBaseStructure::__anon6318c6660202(const UScriptStruct* StructA, const UScriptStruct* StructB)
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — []
57 Объявляет — const UScriptStruct* CommonBaseStruct = StructA;
58 Цикл с условием — while (CommonBaseStruct && StructB && !StructB->IsChildOf(CommonBaseStruct))
60   Записывает в CommonBaseStruct значение Cast<UScriptStruct>(CommonBaseStruct->GetSuperStruct())
62 Возвращает CommonBaseStruct
```

<a id="sym-1106454"></a>

## FInstancedStructProvider::GetBaseStructure::__anon6318c6660302

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 67 · function

```
FInstancedStructProvider::GetBaseStructure::__anon6318c6660302(const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package)
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [&CommonStruct, &FindCommonBaseStruct]
68 Если (ScriptStruct)
70   Записывает в CommonStruct значение FindCommonBaseStruct(ScriptStruct, CommonStruct)
72 Возвращает true
```

<a id="sym-1106455"></a>

## FInstancedStructProvider::GetInstances

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 78 · function

```
void FInstancedStructProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 78–96

```
82 Вызывает EnumerateInstances([&OutInstances, ExpectedBaseStructure](const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package) { TSharedPtr<FStructOnScope> Result; if (ExpectedBaseStructure && ScriptStruct && ScriptStruct->IsChildOf(ExpectedBaseStructure)) { Result = MakeShared<FStructOnScope>(ScriptStruct, Memory); Result->SetPackage(Package); } OutInstances.Add(Result); return true; // Continue })
```

<a id="sym-1106456"></a>

## FInstancedStructProvider::GetInstances::__anon6318c6660402

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 83 · function

```
FInstancedStructProvider::GetInstances::__anon6318c6660402(const UScriptStruct* ScriptStruct, uint8* Memory, UPackage* Package)
```

Лямбда AST · строки 83–95

```
82 Захват лямбды — [&OutInstances, ExpectedBaseStructure]
84 Объявляет — TSharedPtr<FStructOnScope> Result;
86 Если (ExpectedBaseStructure && ScriptStruct && ScriptStruct->IsChildOf(ExpectedBaseStructure))
88   Записывает в Result значение MakeShared<FStructOnScope>(ScriptStruct, Memory)
89   Вызывает Result->SetPackage(Package)
92 Вызывает OutInstances.Add(Result)
94 Возвращает true
```

<a id="sym-1106457"></a>

## FInstancedStructProvider::IsPropertyIndirection

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 98 · function

```
bool FInstancedStructProvider::IsPropertyIndirection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-1106458"></a>

## FInstancedStructProvider::GetValueBaseAddress

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 103 · function

```
uint8 * FInstancedStructProvider::GetValueBaseAddress(uint8 * ParentValueAddress,const UStruct * ExpectedBaseStructure) const
```

AST · строки 103–117

```
105 Если (!ParentValueAddress)
107   Возвращает nullptr
110 Объявляет — FInstancedStruct& InstancedStruct = *reinterpret_cast<FInstancedStruct*>(ParentValueAddress);
111 Если (ExpectedBaseStructure && InstancedStruct.GetScriptStruct() && InstancedStruct.GetScriptStruct()->IsChildOf(ExpectedBaseStructure))
113   Возвращает InstancedStruct.GetMutableMemory()
116 Возвращает nullptr
```

<a id="sym-1106459"></a>

## FInstancedStructProvider::EnumerateInstances

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 119 · function

```
void FInstancedStructProvider::EnumerateInstances(TFunctionRef<bool (const UScriptStruct * ScriptStruct,uint8 * Memory,UPackage * Package)> InFunc) const
```

AST · строки 119–146

```
121 Если (!StructProperty.IsValid() || !StructProperty->IsValidHandle())
123   Завершает вызов без значения
126 Объявляет — TArray<UPackage*> Packages;
127 Вызывает StructProperty->GetOuterPackages(Packages)
129 Вызывает StructProperty->EnumerateRawData([&InFunc, &Packages](void* RawData, const int32 DataIndex, const int32 /*NumDatas*/) { const UScriptStruct* ScriptStruct = nullptr; uint8* Memory = nullptr; UPackage* Package = nullptr; if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { ScriptStruct = InstancedStruct->GetScriptStruct(); Memory = InstancedStruct->GetMutableMemory(); if (ensureMsgf(Packages.IsValidIndex(DataIndex), TEXT("Expecting packges and raw data to match."))) { Package = Packages[DataIndex]; } } return InFunc(ScriptStruct, Memory, Package); })
```

<a id="sym-1106460"></a>

## FInstancedStructProvider::EnumerateInstances::__anon6318c6660502

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 130 · function

```
FInstancedStructProvider::EnumerateInstances::__anon6318c6660502(void* RawData, const int32 DataIndex, const int32 )
```

Лямбда AST · строки 130–145

```
129 Захват лямбды — [&InFunc, &Packages]
131 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
132 Объявляет — uint8* Memory = nullptr;
133 Объявляет — UPackage* Package = nullptr;
134 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
136   Записывает в ScriptStruct значение InstancedStruct->GetScriptStruct()
137   Записывает в Memory значение InstancedStruct->GetMutableMemory()
138   Если (ensureMsgf(Packages.IsValidIndex(DataIndex), TEXT("Expecting packges and raw data to match.")))
140     Записывает в Package значение Packages[DataIndex]
144 Возвращает InFunc(ScriptStruct, Memory, Package)
```

<a id="sym-1106461"></a>

## FInstancedStructDataDetails::FInstancedStructDataDetails

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 150 · function

```
FInstancedStructDataDetails::FInstancedStructDataDetails(TSharedPtr<IPropertyHandle> InStructProperty)
```

AST · строки 150–159

```
152 Ветка препроцессора — #if DO_CHECK
153   Объявляет — FStructProperty* StructProp = CastFieldChecked<FStructProperty>(InStructProperty->GetProperty());
154   Вызывает check(StructProp)
155   Вызывает check(StructProp->Struct == FInstancedStruct::StaticStruct())
158 Записывает в StructProperty значение InStructProperty
```

<a id="sym-1106462"></a>

## FInstancedStructDataDetails::~FInstancedStructDataDetails

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 161 · function

```
FInstancedStructDataDetails::~FInstancedStructDataDetails()
```

Передаёт управление UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.Remove с аргументами UserDefinedStructReinstancedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.Remove(UserDefinedStructReinstancedHandle)
```

<a id="sym-1106463"></a>

## FInstancedStructDataDetails::GetPropertyCategories

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 166 · function

```
TArray<FString> FInstancedStructDataDetails::GetPropertyCategories(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 166–198

```
168 Объявляет — static const FName CategoryName = FName(TEXT("Category"));
169 Объявляет — static const FName EnableCategoriesName = FName(TEXT("EnableCategories"));
172 Если (!PropertyHandle->HasMetaData(EnableCategoriesName))
174   Возвращает { }
177 Объявляет — const FString& PropertyCategory = PropertyHandle->GetMetaData(CategoryName).TrimStartAndEnd();
178 Если (PropertyCategory.IsEmpty())
180   Возвращает { }
183 Объявляет — constexpr bool bCullEmpty = true;
184 Объявляет — TArray<FString> CategoriesToAdd;
185 Вызывает PropertyCategory.ParseIntoArray(CategoriesToAdd, TEXT("|"), bCullEmpty)
188 Цикл — for (int32 Index = 0; Index < CategoriesToAdd.Num(); ++Index)
190   Объявляет — FString& CategoryToAdd = CategoriesToAdd[Index];
191   Вызывает CategoryToAdd.TrimStartAndEndInline()
194   Вызывает CategoryToAdd.TrimCharInline(TEXT('|'), nullptr)
197 Возвращает CategoriesToAdd
```

<a id="sym-1106464"></a>

## FInstancedStructDataDetails::OnUserDefinedStructReinstancedHandle

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 200 · function

```
void FInstancedStructDataDetails::OnUserDefinedStructReinstancedHandle(const UUserDefinedStruct & Struct)
```

Передаёт управление OnStructLayoutChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает OnStructLayoutChanges()
```

<a id="sym-1106465"></a>

## FInstancedStructDataDetails::SetOnRebuildChildren

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 205 · function

```
void FInstancedStructDataDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-1106466"></a>

## FInstancedStructDataDetails::GetInstanceTypes

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 210 · function

```
TArray<TWeakObjectPtr<const UStruct>> FInstancedStructDataDetails::GetInstanceTypes() const
```

AST · строки 210–234

```
212 Объявляет — TArray<TWeakObjectPtr<const UStruct>> Result;
214 Если (!StructProperty.IsValid() || !StructProperty->IsValidHandle())
216   Возвращает Result
219 Вызывает StructProperty->EnumerateConstRawData([&Result](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { TWeakObjectPtr<const UStruct>& Type = Result.AddDefaulted_GetRef(); if (const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData)) { Result.Add(InstancedStruct->GetScriptStruct()); } else { Result.Add(nullptr); } return true; })
233 Возвращает Result
```

<a id="sym-1106467"></a>

## FInstancedStructDataDetails::GetInstanceTypes::__anon6318c6660602

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 220 · function

```
FInstancedStructDataDetails::GetInstanceTypes::__anon6318c6660602(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 220–231

```
219 Захват лямбды — [&Result]
221 Объявляет — TWeakObjectPtr<const UStruct>& Type = Result.AddDefaulted_GetRef();
222 Если (const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData))
224   Вызывает Result.Add(InstancedStruct->GetScriptStruct())
226 Иначе
228   Вызывает Result.Add(nullptr)
230 Возвращает true
```

<a id="sym-1106468"></a>

## FInstancedStructDataDetails::GetPropertyGroups

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 236 · function

```
void FInstancedStructDataDetails::GetPropertyGroups(const TArray<TSharedPtr<IPropertyHandle>> & InProperties,IDetailChildrenBuilder & InChildBuilder,TMap<TSharedPtr<IPropertyHandle>,IDetailGroup * > & OutPropertyToGroup) const
```

AST · строки 236–290

```
242 Объявляет — TMap<FString, IDetailGroup*> CategoryToGroup;
244 Перебор — for (const TSharedPtr<IPropertyHandle>& PropertyHandle : InProperties)
246   Объявляет — TArray<FString> CategoriesToAdd = GetPropertyCategories(PropertyHandle);
247   Если (CategoriesToAdd.IsEmpty())
249     Переходит к следующей итерации — continue;
253   Объявляет — FString CompleteCategory;
256   Объявляет — IDetailGroup* CurrentGroup = nullptr;
257   Цикл — for (int32 Index = 0; Index < CategoriesToAdd.Num(); ++Index)
259     Объявляет — FString& CategoryToAdd = CategoriesToAdd[Index];
260     Записывает в CompleteCategory значение CompleteCategory.IsEmpty() ? CategoryToAdd : FString::Join(TArray({CompleteCategory, CategoryToAdd}), TEXT("|"))
265     Если (!CategoryToGroup.Contains(CompleteCategory))
267       Если (CurrentGroup)
270         Записывает в CurrentGroup значение &CurrentGroup->AddGroup(FName(CompleteCategory), FText::FromString(CategoryToAdd))
272       Иначе
275         Записывает в CurrentGroup значение &InChildBuilder.AddGroup(FName(CompleteCategory), FText::FromString(CategoryToAdd))
278       Вызывает OnGroupRowAdded(*CurrentGroup, Index, CategoryToAdd)
279       Вызывает CategoryToGroup.Add(CompleteCategory, CurrentGroup)
281     Иначе
283       Записывает в CurrentGroup значение CategoryToGroup[CompleteCategory]
287   Вызывает check(CurrentGroup)
288   Вызывает OutPropertyToGroup.Add(PropertyHandle, CurrentGroup)
```

<a id="sym-1106469"></a>

## FInstancedStructDataDetails::OnStructLayoutChanges

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 292 · function

```
void FInstancedStructDataDetails::OnStructLayoutChanges()
```

AST · строки 292–296

```
294 Записывает в bCanHandleStructValuePostChange значение false
295 Записывает в bStructChangeDetected значение true
```

<a id="sym-1106470"></a>

## FInstancedStructDataWithHeaderDetails::FInstancedStructDataWithHeaderDetails

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 298 · function

```
FInstancedStructDataWithHeaderDetails::FInstancedStructDataWithHeaderDetails(TSharedPtr<IPropertyHandle> InStructProperty)
```

AST · строки 298–301

```
299 Инициализирует — : FInstancedStructDataDetails(InStructProperty)
300 Пустое тело функции.
```

<a id="sym-1106471"></a>

## FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 303 · function

```
void FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 303–348

```
305 Вызывает FInstancedStructDataDetails::GenerateHeaderRowContent(NodeRow)
309 Объявляет — const UScriptStruct* CommonStructType = nullptr;
310 Объявляет — bool bAllSameType = true;
311 Вызывает StructProperty->EnumerateConstRawData([&CommonStructType, &bAllSameType](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (const FInstancedStruct* StructData = static_cast<const FInstancedStruct*>(RawData)) { if (const UScriptStruct* StructType = StructData->GetScriptStruct()) { if (CommonStructType == nullptr) { CommonStructType = StructType; } else if (CommonStructType != StructType) { bAllSameType = false; return false; } } else { return false; } } return true; })
336 Если (CommonStructType && bAllSameType)
338   Записывает в NodeRow.WholeRowWidget.Widget значение SNew(SBox) .Padding(4.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(CommonStructType->GetDisplayNameText()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ]
```

<a id="sym-1106472"></a>

## FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent::__anon6318c6660702

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 312 · function

```
FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent::__anon6318c6660702(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 312–334

```
311 Захват лямбды — [&CommonStructType, &bAllSameType]
313 Если (const FInstancedStruct* StructData = static_cast<const FInstancedStruct*>(RawData))
315   Если (const UScriptStruct* StructType = StructData->GetScriptStruct())
317     Если (CommonStructType == nullptr)
319       Записывает в CommonStructType значение StructType
321     Иначе
321       Если (CommonStructType != StructType)
323         Записывает в bAllSameType значение false
324         Возвращает false
327   Иначе
329     Возвращает false
333 Возвращает true
```

<a id="sym-1106473"></a>

## FInstancedStructArrayBuilder::FInstancedStructArrayBuilder

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 350 · function

```
FInstancedStructArrayBuilder::FInstancedStructArrayBuilder(TSharedRef<IPropertyHandle> InArrayHandle)
```

AST · строки 350–353

```
351 Инициализирует — : FDetailArrayBuilder(InArrayHandle, false, false, false)
352 Пустое тело функции.
```

<a id="sym-1106474"></a>

## FInstancedStructArrayBuilder::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 355 · function

```
void FInstancedStructArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

Передаёт управление FDetailArrayBuilder::GenerateHeaderRowContent с аргументами NodeRow. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает FDetailArrayBuilder::GenerateHeaderRowContent(NodeRow)
```

<a id="sym-1106475"></a>

## FInstancedStructArrayBuilder::GenerateChildContent

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 360 · function

```
void FInstancedStructArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

Передаёт управление FDetailArrayBuilder::GenerateChildContent с аргументами ChildrenBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает FDetailArrayBuilder::GenerateChildContent(ChildrenBuilder)
```

<a id="sym-1106476"></a>

## FInstancedStructDataDetails::OnStructHandlePostChange

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 365 · function

```
void FInstancedStructDataDetails::OnStructHandlePostChange()
```

AST · строки 365–376

```
367 Если (bCanHandleStructValuePostChange)
369   Объявляет — TArray<TWeakObjectPtr<const UStruct>> InstanceTypes = GetInstanceTypes();
370   Если (InstanceTypes != CachedInstanceTypes)
372     Записывает в bStructChangeDetected значение false
373     Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1106477"></a>

## FInstancedStructDataDetails::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 378 · function

```
void FInstancedStructDataDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 378–385

```
380 Вызывает StructProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FInstancedStructDataDetails::OnStructHandlePostChange))
381 Если (!UserDefinedStructReinstancedHandle.IsValid())
383   Записывает в UserDefinedStructReinstancedHandle значение UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.AddSP(this, &FInstancedStructDataDetails::OnUserDefinedStructReinstancedHandle)
```

<a id="sym-1106478"></a>

## FInstancedStructDataDetails::GenerateChildContent

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 387 · function

```
void FInstancedStructDataDetails::GenerateChildContent(IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 387–429

```
390 Объявляет — TSharedRef<FInstancedStructProvider> NewStructProvider = MakeShared<FInstancedStructProvider>(StructProperty);
392 Объявляет — bool bCustomizedProperty = false;
394 Объявляет — const UStruct* BaseStruct = NewStructProvider->GetBaseStructure();
395 Если (BaseStruct)
397   Объявляет — static const FName EditModuleName("PropertyEditor");
398   Если (const FPropertyEditorModule* EditModule = FModuleManager::GetModulePtr<FPropertyEditorModule>(EditModuleName))
400     Если (EditModule->IsCustomizedStruct(BaseStruct, FCustomPropertyTypeLayoutMap()))
402       Записывает в bCustomizedProperty значение true
407 Если (bCustomizedProperty)
410   Объявляет — const FText Label = BaseStruct->GetDisplayNameText();
411   Объявляет — const FName PropertyName = StructProperty->GetProperty()->GetFName();
415   Вызывает ChildBuilder.AddChildStructure( StructProperty.ToSharedRef(), NewStructProvider, PropertyName, Label )
419 Иначе
421   Вызывает StructProperty->RemoveChildren()
422   Объявляет — TArray<TSharedPtr<IPropertyHandle>> ChildProperties = StructProperty->AddChildStructure(NewStructProvider);
423   Вызывает AddChildRows(ChildBuilder, ChildProperties)
426 Записывает в bCanHandleStructValuePostChange значение true
428 Записывает в CachedInstanceTypes значение GetInstanceTypes()
```

<a id="sym-1106479"></a>

## FInstancedStructDataDetails::AddChildRows

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 431 · function

```
void FInstancedStructDataDetails::AddChildRows(IDetailChildrenBuilder & ChildBuilder,const TArray<TSharedPtr<IPropertyHandle>> & ChildProperties)
```

AST · строки 431–443

```
434 Объявляет — TMap<TSharedPtr<IPropertyHandle>, IDetailGroup*> PropertyToGroup;
435 Вызывает GetPropertyGroups(ChildProperties, ChildBuilder, PropertyToGroup)
437 Перебор — for (TSharedPtr<IPropertyHandle> ChildHandle : ChildProperties)
439   Объявляет — IDetailGroup** PropertyGroupPtr = PropertyToGroup.Find(ChildHandle);
440   Объявляет — IDetailGroup* PropertyGroup = PropertyGroupPtr ? *PropertyGroupPtr : nullptr;
441   Вызывает AddChildRow(ChildBuilder, ChildHandle, PropertyGroup)
```

<a id="sym-1106480"></a>

## FInstancedStructDataDetails::AddChildRow

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 445 · function

```
void FInstancedStructDataDetails::AddChildRow(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> ChildHandle,IDetailGroup * PropertyGroup)
```

AST · строки 445–458

```
448 Если (PropertyGroup)
450   Объявляет — IDetailPropertyRow& Row = PropertyGroup->AddPropertyRow(ChildHandle.ToSharedRef());
451   Вызывает OnChildRowAdded(Row)
453 Иначе
455   Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(ChildHandle.ToSharedRef());
456   Вызывает OnChildRowAdded(Row)
```

<a id="sym-1106481"></a>

## FInstancedStructDataDetails::Tick

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 460 · function

```
void FInstancedStructDataDetails::Tick(float DeltaTime)
```

AST · строки 460–469

```
463 Объявляет — TArray<TWeakObjectPtr<const UStruct>> InstanceTypes = GetInstanceTypes();
464 Если (bStructChangeDetected || InstanceTypes != CachedInstanceTypes)
466   Записывает в bStructChangeDetected значение false
467   Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-1106482"></a>

## FInstancedStructDataDetails::GetName

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 471 · function

```
FName FInstancedStructDataDetails::GetName() const
```

AST · строки 471–475

```
473 Объявляет — static const FName Name("InstancedStructDataDetails");
474 Возвращает Name
```

<a id="sym-1106483"></a>

## FInstancedStructDetails::MakeInstance

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 480 · function

```
TSharedRef<IPropertyTypeCustomization> FInstancedStructDetails::MakeInstance()
```

AST · строки 480–483

```
482 Возвращает MakeShared<FInstancedStructDetails>()
```

<a id="sym-1106484"></a>

## FInstancedStructDetails::~FInstancedStructDetails

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 485 · function

```
FInstancedStructDetails::~FInstancedStructDetails()
```

AST · строки 485–491

```
487 Если (OnObjectsReinstancedHandle.IsValid())
489   Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(OnObjectsReinstancedHandle)
```

<a id="sym-1106485"></a>

## FInstancedStructDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 493 · function

```
void FInstancedStructDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 493–517

```
495 Записывает в StructProperty значение StructPropertyHandle
496 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities()
498 Записывает в OnObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddSP(this, &FInstancedStructDetails::OnObjectsReinstanced)
500 Если (!StructProperty->HasMetaData(UE::StructUtils::Metadata::HideStructTypeName) || StructProperty->GetMetaData(UE::StructUtils::Metadata::HideStructTypeName) == TEXT("false"))
502   Вызывает HeaderRow .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FInstancedStructDetails::OnCopyInstancedStruct))) .PasteAction(FUIAction(FExecuteAction::CreateSP(this, &FInstancedStructDetails::OnPasteInstancedStruct), FCanExecuteAction::CreateSP(this, &FInstancedStructDetails::CanPasteInstancedStruct))) .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) .VAlign(VAlign_Center) [ SAssignNew(StructPicker, SInstancedStructPicker, StructProperty, PropUtils) ] .IsEnabled(StructProperty->IsEditable())
```

<a id="sym-1106486"></a>

## FInstancedStructDetails::OnCopyInstancedStruct

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 519 · function

```
void FInstancedStructDetails::OnCopyInstancedStruct() const
```

AST · строки 519–525

```
521 Объявляет — FString Value;
522 Вызывает StructProperty->GetValueAsFormattedString(Value, PPF_Copy)
524 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-1106487"></a>

## FInstancedStructDetails::CanPasteInstancedStruct

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 527 · function

```
bool FInstancedStructDetails::CanPasteInstancedStruct() const
```

AST · строки 527–570

```
529 Объявляет — FString Value;
530 Вызывает FPlatformApplicationMisc::ClipboardPaste(Value)
532 Если (StructProperty && StructPicker && !Value.IsEmpty())
534   Объявляет — bool bCanPasteValue = true;
535   Объявляет — FInstancedStruct TempInstancedStructValue;
539   Объявляет — const TCHAR* Buffer = *Value;
540   Записывает в bCanPasteValue значение TempInstancedStructValue.ImportTextItem(Buffer, PPF_Copy, nullptr, nullptr)
544   Если (bCanPasteValue)
546     Если (!StructPicker->CanChangeStructType())
549       Вызывает StructProperty->EnumerateConstRawData([&bCanPasteValue, &TempInstancedStructValue](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData); bCanPasteValue = InstancedStruct && InstancedStruct->GetScriptStruct() == TempInstancedStructValue.GetScriptStruct(); return bCanPasteValue; })
556     Иначе
556       Если (const UScriptStruct* BaseScriptStruct = StructPicker->GetBaseScriptStruct())
559         Если (const UScriptStruct* TempInstancedScriptStruct = TempInstancedStructValue.GetScriptStruct())
561           Записывает в bCanPasteValue значение TempInstancedScriptStruct->IsChildOf(BaseScriptStruct)
566   Возвращает bCanPasteValue
569 Возвращает false
```

<a id="sym-1106488"></a>

## FInstancedStructDetails::CanPasteInstancedStruct::__anon6318c6660802

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 550 · function

```
FInstancedStructDetails::CanPasteInstancedStruct::__anon6318c6660802(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 550–554

```
549 Захват лямбды — [&bCanPasteValue, &TempInstancedStructValue]
551 Объявляет — const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData);
552 Записывает в bCanPasteValue значение InstancedStruct && InstancedStruct->GetScriptStruct() == TempInstancedStructValue.GetScriptStruct()
553 Возвращает bCanPasteValue
```

<a id="sym-1106489"></a>

## FInstancedStructDetails::OnPasteInstancedStruct

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 572 · function

```
void FInstancedStructDetails::OnPasteInstancedStruct()
```

AST · строки 572–579

```
574 Объявляет — FString Value;
575 Вызывает FPlatformApplicationMisc::ClipboardPaste(Value)
577 Объявляет — FScopedTransaction Transaction(LOCTEXT("Paste", "Paste Property"));
578 Вызывает StructProperty->SetValueFromFormattedString(*Value, PPF_Copy)
```

<a id="sym-1106490"></a>

## FInstancedStructDetails::OnObjectsReinstanced

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 581 · function

```
void FInstancedStructDetails::OnObjectsReinstanced(const FReplacementObjectMap & ObjectMap)
```

AST · строки 581–588

```
584 Если (!ObjectMap.IsEmpty() && PropUtils.IsValid())
586   Вызывает PropUtils->RequestRefresh()
```

<a id="sym-1106491"></a>

## FInstancedStructDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 590 · function

```
void FInstancedStructDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 590–594

```
592 Объявляет — TSharedRef<FInstancedStructDataDetails> DataDetails = MakeShared<FInstancedStructDataDetails>(StructPropertyHandle);
593 Вызывает StructBuilder.AddCustomBuilder(DataDetails)
```

<a id="sym-1106492"></a>

## FInstancedStructArrayDetails::MakeInstance

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 596 · function

```
TSharedRef<IPropertyTypeCustomization> FInstancedStructArrayDetails::MakeInstance()
```

AST · строки 596–599

```
598 Возвращает MakeShared<FInstancedStructArrayDetails>()
```

<a id="sym-1106493"></a>

## FInstancedStructArrayDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 601 · function

```
void FInstancedStructArrayDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 601–604

```
602 Пустое тело функции.
```

<a id="sym-1106494"></a>

## FInstancedStructArrayDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 606 · function

```
void FInstancedStructArrayDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 606–620

```
608 Объявляет — TSharedPtr<IPropertyHandle> ValuesHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInstancedStructArray, Values));
610 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = ValuesHandle->AsArray();
612 Если (!ArrayHandle.IsValid())
614   Завершает вызов без значения
617 Объявляет — TSharedRef<FInstancedStructArrayBuilder> ArrayBuilder = MakeShared<FInstancedStructArrayBuilder>(ValuesHandle.ToSharedRef());
618 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FInstancedStructArrayDetails::OnGenerateArrayElementWidget))
619 Вызывает ChildBuilder.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-1106495"></a>

## FInstancedStructArrayDetails::OnGenerateArrayElementWidget

Source/Editor/StructUtilsEditor/Private/InstancedStructDetails.cpp, строка 622 · function

```
void FInstancedStructArrayDetails::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 Index,IDetailChildrenBuilder & DetailChildrenBuilder)
```

AST · строки 622–625

```
624 Вызывает DetailChildrenBuilder.AddCustomBuilder(MakeShared<FInstancedStructDataWithHeaderDetails>(PropertyHandle))
```

<a id="sym-1106496"></a>

## UE::StructUtils::Private::FindMetaValue

Source/Editor/StructUtilsEditor/Private/PropertyBagDiff.cpp, строка 18 · function

```
const FString * UE::StructUtils::Private::FindMetaValue(const FPropertyBagPropertyDesc & Desc,FName Key)
```

AST · строки 18–28

```
20 Перебор — for (const FPropertyBagPropertyDescMetaData& Entry : Desc.MetaData)
22   Если (Entry.Key == Key)
24     Возвращает &Entry.Value
27 Возвращает nullptr
```

<a id="sym-1106497"></a>

## UE::StructUtils::Private::PropertyValuesIdentical

Source/Editor/StructUtilsEditor/Private/PropertyBagDiff.cpp, строка 31 · function

```
bool UE::StructUtils::Private::PropertyValuesIdentical(const FInstancedPropertyBag & Old,const FPropertyBagPropertyDesc & OldDesc,const FInstancedPropertyBag & New,const FPropertyBagPropertyDesc & NewDesc)
```

AST · строки 31–51

```
33 Объявляет — const FProperty* OldProp = OldDesc.CachedProperty;
34 Объявляет — const FProperty* NewProp = NewDesc.CachedProperty;
35 Если (!OldProp || !NewProp)
38   Возвращает true
41 Объявляет — const uint8* OldBase = Old.GetValue().GetMemory();
42 Объявляет — const uint8* NewBase = New.GetValue().GetMemory();
43 Если (!OldBase || !NewBase)
45   Возвращает true
48 Объявляет — const void* OldAddr = OldProp->ContainerPtrToValuePtr<void>(OldBase);
49 Объявляет — const void* NewAddr = NewProp->ContainerPtrToValuePtr<void>(NewBase);
50 Возвращает OldProp->Identical(OldAddr, NewAddr, PPF_None)
```

<a id="sym-1106498"></a>

## UE::StructUtils::DiffPropertyBags

Source/Editor/StructUtilsEditor/Private/PropertyBagDiff.cpp, строка 54 · function

```
void UE::StructUtils::DiffPropertyBags(const FInstancedPropertyBag & Old,const FInstancedPropertyBag & New,TArray<FPropertyBagDiffEntry> & OutDiffs)
```

AST · строки 54–238

```
56 Объявляет — using namespace Private;
58 Объявляет — const UPropertyBag* OldBagStruct = Old.GetPropertyBagStruct();
59 Объявляет — const UPropertyBag* NewBagStruct = New.GetPropertyBagStruct();
61 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> OldDescs = OldBagStruct ? OldBagStruct->GetPropertyDescs() : TConstArrayView<FPropertyBagPropertyDesc>{};
62 Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> NewDescs = NewBagStruct ? NewBagStruct->GetPropertyDescs() : TConstArrayView<FPropertyBagPropertyDesc>{};
64 Объявляет — TMap<FGuid, const FPropertyBagPropertyDesc*> OldByID;
65 Вызывает OldByID.Reserve(OldDescs.Num())
66 Перебор — for (const FPropertyBagPropertyDesc& Desc : OldDescs)
68   Вызывает OldByID.Add(Desc.ID, &Desc)
71 Объявляет — TMap<FGuid, const FPropertyBagPropertyDesc*> NewByID;
72 Вызывает NewByID.Reserve(NewDescs.Num())
73 Перебор — for (const FPropertyBagPropertyDesc& Desc : NewDescs)
75   Вызывает NewByID.Add(Desc.ID, &Desc)
78 Объявляет — auto MakeDiff = [](const FPropertyBagPropertyDesc* OldDesc, const FPropertyBagPropertyDesc* NewDesc) { check(OldDesc || NewDesc); FPropertyBagDiffEntry Entry{}; // To satisfy static analyzer, ternary operator was throwing a warning. if (OldDesc) { Entry.PropertyID = OldDesc->ID; } else { check(NewDesc); Entry.PropertyID = NewDesc->ID; } Entry.OldName = OldDesc ? OldDesc->Name : NAME_None; Entry.NewName = NewDesc ? NewDesc->Name : NAME_None; Entry.OldDesc = OldDesc; Entry.NewDesc = NewDesc; return Entry; };
101 Перебор — for (const FPropertyBagPropertyDesc& OldDesc : OldDescs)
103   Объявляет — const FPropertyBagPropertyDesc* const* NewDescPtrPtr = NewByID.Find(OldDesc.ID);
104   Если (!NewDescPtrPtr)
106     Объявляет — FPropertyBagDiffEntry Entry = MakeDiff(&OldDesc, nullptr);
107     Записывает в Entry.DiffType значение EPropertyBagDiffType::Removed
108     Вызывает OutDiffs.Add(MoveTemp(Entry))
109     Переходит к следующей итерации — continue;
112   Объявляет — const FPropertyBagPropertyDesc& NewDesc = **NewDescPtrPtr;
114   Объявляет — auto MakeBase = [&MakeDiff, &OldDesc, &NewDesc]() { return MakeDiff(&OldDesc, &NewDesc); };
119   Если (OldDesc.Name != NewDesc.Name)
121     Объявляет — FPropertyBagDiffEntry Entry = MakeBase();
122     Записывает в Entry.DiffType значение EPropertyBagDiffType::Renamed
123     Вызывает OutDiffs.Add(MoveTemp(Entry))
126   Объявляет — const bool bTypeChanged = !OldDesc.CompatibleType(NewDesc);
128   Если (bTypeChanged)
130     Объявляет — FPropertyBagDiffEntry Entry = MakeBase();
131     Записывает в Entry.DiffType значение EPropertyBagDiffType::TypeChanged
132     Вызывает OutDiffs.Add(MoveTemp(Entry))
135   Если (OldDesc.PropertyFlags != NewDesc.PropertyFlags)
137     Объявляет — FPropertyBagDiffEntry Entry = MakeBase();
138     Записывает в Entry.DiffType значение EPropertyBagDiffType::FlagsChanged
139     Вызывает OutDiffs.Add(MoveTemp(Entry))
144   Объявляет — TSet<FName> AllKeys;
145   Вызывает AllKeys.Reserve(OldDesc.MetaData.Num() + NewDesc.MetaData.Num())
146   Перебор — for (const FPropertyBagPropertyDescMetaData& Meta : OldDesc.MetaData)
148     Вызывает AllKeys.Add(Meta.Key)
151   Перебор — for (const FPropertyBagPropertyDescMetaData& Meta : NewDesc.MetaData)
153     Вызывает AllKeys.Add(Meta.Key)
156   Перебор — for (const FName Key : AllKeys)
158     Объявляет — const FString* OldVal = FindMetaValue(OldDesc, Key);
159     Объявляет — const FString* NewVal = FindMetaValue(NewDesc, Key);
160     Объявляет — const bool bDiffers = (OldVal == nullptr) != (NewVal == nullptr) || (OldVal && NewVal && *OldVal != *NewVal);
162     Если (!bDiffers)
164       Переходит к следующей итерации — continue;
167     Объявляет — FPropertyBagDiffEntry Entry = MakeBase();
168     Если (Key == CategoryMetaKey)
170       Записывает в Entry.DiffType значение EPropertyBagDiffType::CategoryChanged
172     Иначе
174       Записывает в Entry.DiffType значение EPropertyBagDiffType::MetaDataChanged
175       Записывает в Entry.MetaDataKey значение Key
177     Вызывает OutDiffs.Add(MoveTemp(Entry))
182   Если (!bTypeChanged && !PropertyValuesIdentical(Old, OldDesc, New, NewDesc))
184     Объявляет — FPropertyBagDiffEntry Entry = MakeBase();
185     Записывает в Entry.DiffType значение EPropertyBagDiffType::ValueChanged
186     Вызывает OutDiffs.Add(MoveTemp(Entry))
191 Перебор — for (const FPropertyBagPropertyDesc& NewDesc : NewDescs)
193   Если (!OldByID.Contains(NewDesc.ID))
195     Объявляет — FPropertyBagDiffEntry Entry = MakeDiff(nullptr, &NewDesc);
196     Записывает в Entry.DiffType значение EPropertyBagDiffType::Added
197     Вызывает OutDiffs.Add(MoveTemp(Entry))
203 Объявляет — TArray<FGuid> OldOrderedIDs;
204 Вызывает OldOrderedIDs.Reserve(OldDescs.Num())
205 Перебор — for (const FPropertyBagPropertyDesc& Desc : OldDescs)
207   Если (NewByID.Contains(Desc.ID))
209     Вызывает OldOrderedIDs.Add(Desc.ID)
213 Объявляет — TMap<FGuid, int32> NewOrderedIndexByID;
214 Вызывает NewOrderedIndexByID.Reserve(OldOrderedIDs.Num())
215 Объявляет — int32 NewOrderedIdx = 0;
216 Перебор — for (const FPropertyBagPropertyDesc& Desc : NewDescs)
218   Если (OldByID.Contains(Desc.ID))
220     Вызывает NewOrderedIndexByID.Add(Desc.ID, NewOrderedIdx++)
224 Цикл — for (int32 OldOrderedIdx = 0; OldOrderedIdx < OldOrderedIDs.Num(); ++OldOrderedIdx)
226   Объявляет — const FGuid& ID = OldOrderedIDs[OldOrderedIdx];
227   Объявляет — const int32 NewIdx = NewOrderedIndexByID.FindChecked(ID);
228   Если (NewIdx != OldOrderedIdx)
230     Объявляет — const FPropertyBagPropertyDesc* OldDesc = OldByID.FindChecked(ID);
231     Объявляет — const FPropertyBagPropertyDesc* NewDesc = NewByID.FindChecked(ID);
233     Объявляет — FPropertyBagDiffEntry Entry = MakeDiff(OldDesc, NewDesc);
234     Записывает в Entry.DiffType значение EPropertyBagDiffType::Reordered
235     Вызывает OutDiffs.Add(MoveTemp(Entry))
```

<a id="sym-1106499"></a>

## UE::StructUtils::DiffPropertyBags::__anona133582a0102

Source/Editor/StructUtilsEditor/Private/PropertyBagDiff.cpp, строка 79 · function

```
UE::StructUtils::DiffPropertyBags::__anona133582a0102(const FPropertyBagPropertyDesc* OldDesc, const FPropertyBagPropertyDesc* NewDesc)
```

Лямбда AST · строки 79–98

```
78 Захват лямбды — []
80 Вызывает check(OldDesc || NewDesc)
81 Объявляет — FPropertyBagDiffEntry Entry{};
83 Если (OldDesc)
85   Записывает в Entry.PropertyID значение OldDesc->ID
87 Иначе
89   Вызывает check(NewDesc)
90   Записывает в Entry.PropertyID значение NewDesc->ID
93 Записывает в Entry.OldName значение OldDesc ? OldDesc->Name : NAME_None
94 Записывает в Entry.NewName значение NewDesc ? NewDesc->Name : NAME_None
95 Записывает в Entry.OldDesc значение OldDesc
96 Записывает в Entry.NewDesc значение NewDesc
97 Возвращает Entry
```

<a id="sym-1106500"></a>

## UE::StructUtils::DiffPropertyBags::__anona133582a0202

Source/Editor/StructUtilsEditor/Private/PropertyBagDiff.cpp, строка 115 · function

```
UE::StructUtils::DiffPropertyBags::__anona133582a0202()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [&MakeDiff, &OldDesc, &NewDesc]
116 Возвращает MakeDiff(&OldDesc, &NewDesc)
```

<a id="sym-1106501"></a>

## FPropertyBagDetailsDragDropOp::FDecoration::FDecoration

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 24 · function

```
FPropertyBagDetailsDragDropOp::FDecoration::FDecoration(const FText & InMessage,const FSlateBrush * InIcon,const FLinearColor & InColor)
```

Границы Ctags · строки 24–27

```
27 Пустое тело функции.
```

<a id="sym-1106502"></a>

## FPropertyBagDetailsDragDropOp::FPropertyBagDetailsDragDropOp

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 29 · function

```
FPropertyBagDetailsDragDropOp::FPropertyBagDetailsDragDropOp(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 29–52

```
30 Инициализирует — : PropertyDesc(InPropertyDesc)
32 Объявляет — FEdGraphPinType PinType = UE::StructUtils::GetPropertyDescAsPin(InPropertyDesc);
34 Объявляет — TSharedRef<SWidget> DefaultDecorator = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SImage) .Image(FBlueprintEditorUtils::GetIconFromPin(PinType)) .ColorAndOpacity(GetDefault<UPropertyBagSchema>()->GetPinTypeColor(PinType)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromName(InPropertyDesc.Name)) ];
49 Вызывает FGraphEditorDragDropAction::Construct()
51 Вызывает SetFeedbackMessage(DefaultDecorator)
```

<a id="sym-1106503"></a>

## FPropertyBagDetailsDragDropOp::SetDecoration

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 54 · function

```
void FPropertyBagDetailsDragDropOp::SetDecoration(const EPropertyBagDropState NewDropState,TOptional<FDecoration> OverriddenDecoration)
```

AST · строки 54–97

```
56 Если (CurrentDropState == NewDropState)
58   Завершает вызов без значения
61 Объявляет — FText Message;
62 Объявляет — const FSlateBrush* Icon = nullptr;
63 Объявляет — FLinearColor Color = FLinearColor::White;
65 Если (OverriddenDecoration)
67   Записывает в Icon значение OverriddenDecoration->Icon
68   Записывает в Message значение OverriddenDecoration->Message
69   Записывает в Color значение OverriddenDecoration->IconColor
70   Записывает в bDropTargetValid значение NewDropState == EPropertyBagDropState::Valid
72 Иначе
72   Если (NewDropState == EPropertyBagDropState::Valid)
74     Записывает в Icon значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK")
75     Записывает в Message значение PropertyBagDragDrop::Constants::DefaultValidTargetText
76     Записывает в bDropTargetValid значение true
78   Иначе
78     Если (NewDropState == EPropertyBagDropState::SourceIsTarget)
80       Записывает в Icon значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OKWarn")
81       Записывает в Color значение FLinearColor::White.CopyWithNewOpacity(0.5f)
82       Записывает в Message значение PropertyBagDragDrop::Constants::DefaultSourceIsTargetText
83       Записывает в bDropTargetValid значение false
85     Иначе
87       Вызывает check(NewDropState == EPropertyBagDropState::Invalid)
88       Записывает в Icon значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error")
89       Записывает в Message значение PropertyBagDragDrop::Constants::DefaultSourceIsTargetText
90       Записывает в bDropTargetValid значение false
93 Вызывает SetSimpleFeedbackMessage(Icon, Color, Message)
94 Вызывает SetDecoratorVisibility(true)
96 Записывает в CurrentDropState значение NewDropState
```

<a id="sym-1106504"></a>

## FPropertyBagDetailsDragDropOp::HoverTargetChanged

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 99 · function

```
void FPropertyBagDetailsDragDropOp::HoverTargetChanged()
```

AST · строки 99–125

```
101 Объявляет — IPropertyBagEdGraphDragAndDrop* Graph = Cast<IPropertyBagEdGraphDragAndDrop>(GetHoveredGraph());
102 Если (!Graph)
104   Вызывает SetDecoration(EPropertyBagDropState::Invalid)
105   Вызывает SetDecoratorVisibility(false)
106   Завершает вызов без значения
109 Объявляет — bool bIsValid = false;
111 Если (const UEdGraphPin* Pin = GetHoveredPin())
113   Записывает в bIsValid значение Graph->CanReceivePropertyBagDetailsDropOnGraphPin(Pin)
115 Иначе
115   Если (const UEdGraphNode* Node = GetHoveredNode())
117     Записывает в bIsValid значение Graph->CanReceivePropertyBagDetailsDropOnGraphNode(Node)
119   Иначе
121     Записывает в bIsValid значение Graph->CanReceivePropertyBagDetailsDropOnGraph(CastChecked<UEdGraph>(Graph))
124 Вызывает SetDecoration(bIsValid ? EPropertyBagDropState::Valid : EPropertyBagDropState::Invalid)
```

<a id="sym-1106505"></a>

## FPropertyBagDetailsDragDropOp::GetIconVisible

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 127 · function

```
EVisibility FPropertyBagDetailsDragDropOp::GetIconVisible() const
```

AST · строки 127–130

```
129 Возвращает EVisibility::Visible
```

<a id="sym-1106506"></a>

## FPropertyBagDetailsDragDropOp::GetErrorIconVisible

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 132 · function

```
EVisibility FPropertyBagDetailsDragDropOp::GetErrorIconVisible() const
```

AST · строки 132–136

```
135 Возвращает EVisibility::Collapsed
```

<a id="sym-1106507"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnPin

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 138 · function

```
FReply FPropertyBagDetailsDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 138–150

```
140 Если (UEdGraphPin* Pin = GetHoveredPin())
142   Объявляет — const IPropertyBagEdGraphDragAndDrop* PropertyBagGraph = GetPropertyBagEdGraphDragAndDropInterface();
143   Если (PropertyBagGraph && PropertyBagGraph->CanReceivePropertyBagDetailsDropOnGraphPin(Pin))
145     Возвращает PropertyBagGraph->OnPropertyBagDetailsDropOnGraphPin(PropertyDesc, Pin, GraphPosition)
149 Возвращает FReply::Handled()
```

<a id="sym-1106508"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnNode

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 152 · function

```
FReply FPropertyBagDetailsDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 152–165

```
154 Если (UEdGraphNode* Node = GetHoveredNode())
156   Объявляет — const IPropertyBagEdGraphDragAndDrop* PropertyBagGraph = GetPropertyBagEdGraphDragAndDropInterface();
157   Если (PropertyBagGraph && PropertyBagGraph->CanReceivePropertyBagDetailsDropOnGraphNode(Node))
160     Возвращает PropertyBagGraph->OnPropertyBagDetailsDropOnGraphNode(PropertyDesc, Node, GraphPosition)
164 Возвращает FReply::Handled()
```

<a id="sym-1106509"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnPanel

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 167 · function

```
FReply FPropertyBagDetailsDragDropOp::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST с фрагментами · строки 167–177

```
169 Вызывает check(&Graph == GetHoveredGraph())
170 Объявляет — const IPropertyBagEdGraphDragAndDrop* PropertyBagGraph = GetPropertyBagEdGraphDragAndDropInterface();
171 Если (PropertyBagGraph && PropertyBagGraph->CanReceivePropertyBagDetailsDropOnGraph(&Graph))
173   Возвращает PropertyBagGraph->OnPropertyBagDetailsDropOnGraph(PropertyDesc, &Graph, GraphPosition)
176 Возвращает FReply::Handled()
```

<a id="sym-1106510"></a>

## FPropertyBagDetailsDragDropOp::SetHierarchyElement

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 179 · function

```
void FPropertyBagDetailsDragDropOp::SetHierarchyElement(TSharedPtr<FHierarchyElementViewModel> InElement)
```

Выполняет присваивание HierarchyElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в HierarchyElement значение InElement
```

<a id="sym-1106511"></a>

## FPropertyBagDetailsDragDropOp::GetHierarchyElement

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 184 · function

```
TSharedPtr<FHierarchyElementViewModel> FPropertyBagDetailsDragDropOp::GetHierarchyElement() const
```

Возвращает результат HierarchyElement.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает HierarchyElement.Pin()
```

<a id="sym-1106512"></a>

## FPropertyBagDetailsDragDropOp::GetPropertyBagEdGraphDragAndDropInterface

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 189 · function

```
IPropertyBagEdGraphDragAndDrop * FPropertyBagDetailsDragDropOp::GetPropertyBagEdGraphDragAndDropInterface() const
```

AST · строки 189–193

```
191 Объявляет — UEdGraph* Graph = GetHoveredGraph();
192 Возвращает Graph ? Cast<IPropertyBagEdGraphDragAndDrop>(Graph) : nullptr
```

<a id="sym-1106513"></a>

## FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 195 · function

```
FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget(const FCanAcceptPropertyBagDetailsRowDropOp & CanAcceptDragDrop,const FOnPropertyBagDetailsRowDropOp & OnDragDrop)
```

AST · строки 195–197

```
196 Инициализирует — : CanAcceptDetailsRowDropOp(CanAcceptDragDrop) , OnHandleDetailsRowDropOp(OnDragDrop)
197 Пустое тело функции.
```

<a id="sym-1106514"></a>

## FPropertyBagDetailsDragDropHandlerTarget::CreateDragDropOperation

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 199 · function

```
TSharedPtr<FDragDropOperation> FPropertyBagDetailsDragDropHandlerTarget::CreateDragDropOperation() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 199–202

```
201 Возвращает nullptr
```

<a id="sym-1106515"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindCanAcceptDragDrop

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 204 · function

```
void FPropertyBagDetailsDragDropHandlerTarget::BindCanAcceptDragDrop(FCanAcceptPropertyBagDetailsRowDropOp && CanAcceptDragDrop)
```

AST · строки 204–207

```
206 Записывает в CanAcceptDetailsRowDropOp значение MoveTemp(CanAcceptDragDrop)
```

<a id="sym-1106516"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleDragDrop

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 209 · function

```
void FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleDragDrop(FOnPropertyBagDetailsRowDropOp && OnDragDrop)
```

AST · строки 209–212

```
211 Записывает в OnHandleDetailsRowDropOp значение MoveTemp(OnDragDrop)
```

<a id="sym-1106517"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleHierarchyElementDrop

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 214 · function

```
void FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleHierarchyElementDrop(FOnPropertyBagHierarchyElementDropOp && OnDrop)
```

AST · строки 214–217

```
216 Записывает в OnHandleHierarchyElementDropOp значение MoveTemp(OnDrop)
```

<a id="sym-1106518"></a>

## FPropertyBagDetailsDragDropHandlerTarget::CanAcceptDrop

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 219 · function

```
TOptional<EItemDropZone> FPropertyBagDetailsDragDropHandlerTarget::CanAcceptDrop(const FDragDropEvent & DragDropSource,const EItemDropZone DropZone) const
```

AST · строки 219–231

```
222 Если (const TSharedPtr<FPropertyBagDetailsDragDropOp> DropOp = DragDropSource.GetOperationAs<FPropertyBagDetailsDragDropOp>())
224   Если (CanAcceptDetailsRowDropOp.IsBound())
226     Возвращает CanAcceptDetailsRowDropOp.Execute(DropOp, DropZone)
230 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1106519"></a>

## FPropertyBagDetailsDragDropHandlerTarget::AcceptDrop

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 233 · function

```
bool FPropertyBagDetailsDragDropHandlerTarget::AcceptDrop(const FDragDropEvent & DragDropSource,const EItemDropZone DropZone) const
```

AST · строки 233–257

```
235 Если (const TSharedPtr<FPropertyBagDetailsDragDropOp> DropOp = DragDropSource.GetOperationAs<FPropertyBagDetailsDragDropOp>())
238   Если (OnHandleHierarchyElementDropOp.IsBound())
240     Если (TSharedPtr<FHierarchyElementViewModel> Element = DropOp->GetHierarchyElement())
242       Возвращает OnHandleHierarchyElementDropOp.Execute(Element, DropZone).IsEventHandled()
246     Возвращает false
250   Если (OnHandleDetailsRowDropOp.IsBound())
252     Возвращает OnHandleDetailsRowDropOp.Execute(DropOp->PropertyDesc, DropZone).IsEventHandled()
256 Возвращает false
```

<a id="sym-1106520"></a>

## FPropertyBagDetailsDragDropHandler::FPropertyBagDetailsDragDropHandler

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 259 · function

```
FPropertyBagDetailsDragDropHandler::FPropertyBagDetailsDragDropHandler(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 259–260

```
260 Инициализирует — : PropertyDesc(InPropertyDesc)
260 Пустое тело функции.
```

<a id="sym-1106521"></a>

## FPropertyBagDetailsDragDropHandler::CreateDragDropOperation

Source/Editor/StructUtilsEditor/Private/PropertyBagDragDropHandler.cpp, строка 262 · function

```
TSharedPtr<FDragDropOperation> FPropertyBagDetailsDragDropHandler::CreateDragDropOperation() const
```

AST · строки 262–271

```
264 Если (TSharedPtr<FPropertyBagDetailsDragDropOp> DragOp = MakeShared<FPropertyBagDetailsDragDropOp>(PropertyDesc))
266   Вызывает DragOp->SetHierarchyElement(HierarchyElement.Pin())
267   Возвращает DragOp
270 Возвращает nullptr
```

<a id="sym-1106522"></a>

## UE::StructUtils::Private::GetCommonScriptStruct

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 26 · function

```
FPropertyAccess::Result UE::StructUtils::Private::GetCommonScriptStruct(const TSharedPtr<IPropertyHandle> & StructProperty,const UScriptStruct * & OutCommonStruct)
```

AST · строки 26–59

```
29 Объявляет — bool bHasResult = false;
30 Объявляет — bool bHasMultipleValues = false;
32 Вызывает StructProperty->EnumerateConstRawData([&OutCommonStruct, &bHasResult, &bHasMultipleValues](const void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData)) { const UScriptStruct* Struct = InstancedStruct->GetScriptStruct(); if (!bHasResult) { OutCommonStruct = Struct; } else if (OutCommonStruct != Struct) { bHasMultipleValues = true; } bHasResult = true; } return true; })
53 Если (bHasMultipleValues)
55   Возвращает FPropertyAccess::MultipleValues
58 Возвращает bHasResult ? FPropertyAccess::Success : FPropertyAccess::Fail
```

<a id="sym-1106523"></a>

## UE::StructUtils::Private::GetCommonScriptStruct::__anon638ae8b10102

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 33 · function

```
UE::StructUtils::Private::GetCommonScriptStruct::__anon638ae8b10102(const void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 33–51

```
32 Захват лямбды — [&OutCommonStruct, &bHasResult, &bHasMultipleValues]
34 Если (const FInstancedStruct* InstancedStruct = static_cast<const FInstancedStruct*>(RawData))
36   Объявляет — const UScriptStruct* Struct = InstancedStruct->GetScriptStruct();
38   Если (!bHasResult)
40     Записывает в OutCommonStruct значение Struct
42   Иначе
42     Если (OutCommonStruct != Struct)
44       Записывает в bHasMultipleValues значение true
47   Записывает в bHasResult значение true
50 Возвращает true
```

<a id="sym-1106524"></a>

## FInstancedStructFilter::IsStructAllowed

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 64 · function

```
bool FInstancedStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 64–127

```
66 Объявляет — bool bStructAllowed = true;
67 Если (!AllowedStructs.IsEmpty())
69   Записывает в bStructAllowed значение false
70   Перебор — for (const TSoftObjectPtr<const UScriptStruct>& AllowedStruct : AllowedStructs)
72     Если (bAllowChildStructs ? InStruct->IsChildOf(AllowedStruct.Get()) : InStruct == AllowedStruct)
74       Записывает в bStructAllowed значение true
75       Выходит из ближайшего цикла или switch — break;
79 Если (!DisallowedStructs.IsEmpty())
81   Перебор — for (const TSoftObjectPtr<const UScriptStruct>& DisallowedStruct : DisallowedStructs)
83     Если (bAllowChildStructs ? InStruct->IsChildOf(DisallowedStruct.Get()) : DisallowedStruct == InStruct)
85       Записывает в bStructAllowed значение false
86       Выходит из ближайшего цикла или switch — break;
91 Если (!bStructAllowed)
93   Возвращает false
96 Если (InStruct->IsA<UUserDefinedStruct>())
98   Возвращает bAllowUserDefinedStructs
101 Объявляет — static const FName NAME_HiddenMetaTag = "Hidden";
102 Если (InStruct->HasMetaData(NAME_HiddenMetaTag))
104   Возвращает false
107 Если (InStruct == BaseStruct)
109   Возвращает bAllowBaseStruct
113 Если (BaseStruct.IsValid() && !InStruct->IsChildOf(BaseStruct.Get()))
115   Возвращает false
118 Если (AssetReferenceFilter.IsValid())
120   Если (!AssetReferenceFilter->PassesFilter(FAssetData(InStruct)))
122     Возвращает false
126 Возвращает true
```

<a id="sym-1106525"></a>

## FInstancedStructFilter::IsUnloadedStructAllowed

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 129 · function

```
bool FInstancedStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 129–133

```
132 Возвращает bAllowUserDefinedStructs
```

<a id="sym-1106526"></a>

## SInstancedStructPicker::Construct

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 137 · function

```
void SInstancedStructPicker::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InStructProperty,TSharedPtr<IPropertyUtilities> InPropertyUtils)
```

AST · строки 137–180

```
140 Записывает в OnStructPicked значение InArgs._OnStructPicked
141 Записывает в AllowedStructs значение InArgs._AllowedStructs
142 Записывает в DisallowedStructs значение InArgs._DisallowedStructs
143 Записывает в StructProperty значение MoveTemp(InStructProperty)
144 Записывает в PropUtils значение MoveTemp(InPropertyUtils)
146 Если (!StructProperty.IsValid() || !PropUtils.IsValid())
148   Завершает вызов без значения
151 Записывает в bCanChangeStructType значение !StructProperty->HasMetaData(UE::StructUtils::Metadata::StructTypeConstName)
153 Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &SInstancedStructPicker::GenerateStructPicker) .ContentPadding(0) .IsEnabled(StructProperty->IsEditable() && bCanChangeStructType) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(this, &SInstancedStructPicker::GetDisplayValueIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SInstancedStructPicker::GetDisplayValueString) .ToolTipText(this, &SInstancedStructPicker::GetTooltipText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
```

<a id="sym-1106527"></a>

## SInstancedStructPicker::GetBaseScriptStruct

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 182 · function

```
const UScriptStruct * SInstancedStructPicker::GetBaseScriptStruct() const
```

AST · строки 182–235

```
184 Объявляет — using namespace UE::StructUtils::Private;
186 Объявляет — const FString& BaseStructFunctionName = StructProperty->GetMetaData(UE::StructUtils::Metadata::BaseStructFunctionName);
187 Если (!BaseStructFunctionName.IsEmpty())
189   Если (TOptional<FFindUserFunctionResult> Result = FindUserFunction(StructProperty,UE::StructUtils::Metadata::BaseStructFunctionName); Result.IsSet())
191     Вызывает check(Result.GetValue().Function && Result.GetValue().Target)
193     Вызывает DECLARE_DELEGATE_RetVal_OneParam(TObjectPtr<UScriptStruct>, FGetBaseStruct, UE::StructUtils::FInstancedStructBaseStructQueryParams)
195     Объявляет — UE::StructUtils::FInstancedStructBaseStructQueryParams Parameters{};
198     Объявляет — TSharedPtr<IPropertyHandle> CurrHandle = StructProperty;
199     Цикл с условием — while (CurrHandle.IsValid())
201       Если (const FProperty* Property = CurrHandle->GetProperty())
203         Вызывает Parameters.PropertyChainWithArrayIndex.Emplace(Property, CurrHandle->GetArrayIndex())
206       Записывает в CurrHandle значение CurrHandle->GetParentHandle()
209     Вызывает Algo::Reverse(Parameters.PropertyChainWithArrayIndex)
211     Если (const UScriptStruct* BaseStruct = FGetBaseStruct::CreateUFunction(Result.GetValue().Target, Result.GetValue().Function->GetFName()).Execute(Parameters))
213       Возвращает BaseStruct
218 Объявляет — const FString& BaseStructName = StructProperty->GetMetaData(UE::StructUtils::Metadata::BaseStructName);
219 Если (!BaseStructName.IsEmpty())
221   Если (UScriptStruct* Struct = UClass::TryFindTypeSlow<UScriptStruct>(BaseStructName))
223     Возвращает Struct
229   Возвращает nullptr
231 Иначе
233   Возвращает nullptr
```

<a id="sym-1106528"></a>

## SInstancedStructPicker::GetDisplayValueString

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 237 · function

```
FText SInstancedStructPicker::GetDisplayValueString() const
```

AST · строки 237–256

```
239 Объявляет — const UScriptStruct* CommonStruct = nullptr;
240 Объявляет — const FPropertyAccess::Result Result = UE::StructUtils::Private::GetCommonScriptStruct(StructProperty, CommonStruct);
242 Если (Result == FPropertyAccess::Success)
244   Если (CommonStruct)
246     Возвращает CommonStruct->GetDisplayNameText()
248   Возвращает LOCTEXT("NullScriptStruct", "None")
250 Если (Result == FPropertyAccess::MultipleValues)
252   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
255 Возвращает FText::GetEmpty()
```

<a id="sym-1106529"></a>

## SInstancedStructPicker::GetTooltipText

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 258 · function

```
FText SInstancedStructPicker::GetTooltipText() const
```

AST · строки 258–269

```
260 Объявляет — const UScriptStruct* CommonStruct = nullptr;
261 Объявляет — const FPropertyAccess::Result Result = UE::StructUtils::Private::GetCommonScriptStruct(StructProperty, CommonStruct);
263 Если (CommonStruct && Result == FPropertyAccess::Success)
265   Возвращает CommonStruct->GetToolTipText()
268 Возвращает GetDisplayValueString()
```

<a id="sym-1106530"></a>

## SInstancedStructPicker::GetDisplayValueIcon

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 271 · function

```
const FSlateBrush * SInstancedStructPicker::GetDisplayValueIcon() const
```

AST · строки 271–280

```
273 Объявляет — const UScriptStruct* CommonStruct = nullptr;
274 Если (UE::StructUtils::Private::GetCommonScriptStruct(StructProperty, CommonStruct) == FPropertyAccess::Success)
276   Возвращает FSlateIconFinder::FindIconBrushForClass(CommonStruct, "ClassIcon.Object")
279 Возвращает nullptr
```

<a id="sym-1106531"></a>

## SInstancedStructPicker::GenerateStructPicker

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 282 · function

```
TSharedRef<SWidget> SInstancedStructPicker::GenerateStructPicker()
```

AST · строки 282–395

```
284 Объявляет — static const FName NAME_ExcludeBaseStruct = "ExcludeBaseStruct";
285 Объявляет — static const FName NAME_ExcludeChildStructs = "ExcludeChildStructs";
286 Объявляет — static const FName NAME_HideViewOptions = "HideViewOptions";
287 Объявляет — static const FName NAME_ShowTreeView = "ShowTreeView";
289 Объявляет — const bool bExcludeBaseStruct = StructProperty->HasMetaData(NAME_ExcludeBaseStruct);
290 Объявляет — const bool bExcludeChildStructs = StructProperty->HasMetaData(NAME_ExcludeChildStructs);
291 Объявляет — const bool bAllowNone = !(StructProperty->GetMetaDataProperty()->PropertyFlags & CPF_NoClear);
292 Объявляет — const bool bHideViewOptions = StructProperty->HasMetaData(NAME_HideViewOptions);
293 Объявляет — const bool bShowTreeView = StructProperty->HasMetaData(NAME_ShowTreeView);
295 Объявляет — const UScriptStruct* BaseScriptStruct = GetBaseScriptStruct();
297 Объявляет — TSharedRef<FInstancedStructFilter> StructFilter = MakeShared<FInstancedStructFilter>();
298 Записывает в StructFilter->BaseStruct значение BaseScriptStruct
299 Записывает в StructFilter->bAllowUserDefinedStructs значение BaseScriptStruct == nullptr
300 Записывает в StructFilter->bAllowBaseStruct значение !bExcludeBaseStruct
301 Записывает в StructFilter->bAllowChildStructs значение !bExcludeChildStructs
303 Если (GEditor && StructProperty)
305   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
307   Объявляет — TArray<UPackage*> OuterPackages;
308   Вызывает StructProperty->GetOuterPackages(OuterPackages)
309   Перебор — for (UPackage* OuterPackage : OuterPackages)
311     Вызывает AssetReferenceFilterContext.AddReferencingAsset(FAssetData(OuterPackage))
314   Записывает в StructFilter->AssetReferenceFilter значение GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
316   Объявляет — auto SoftPointerTransform = [](const UScriptStruct* InStruct) -> TSoftObjectPtr<const UScriptStruct> { return InStruct; };
321   Вызывает Algo::Transform(PropertyCustomizationHelpers::GetStructsFromMetadataString(StructProperty->GetMetaData("AllowedClasses")), StructFilter->AllowedStructs, SoftPointerTransform)
322   Вызывает Algo::Transform(PropertyCustomizationHelpers::GetStructsFromMetadataString(StructProperty->GetMetaData("DisallowedClasses")), StructFilter->DisallowedStructs, SoftPointerTransform)
324   Вызывает StructFilter->AllowedStructs.Append(AllowedStructs)
325   Вызывает StructFilter->DisallowedStructs.Append(DisallowedStructs)
327   Объявляет — TArray<UObject*> OwningObjects;
328   Вызывает StructProperty->GetOuterObjects(OwningObjects)
330   Вызывает DECLARE_DELEGATE_RetVal(TArray<TSoftObjectPtr<UScriptStruct>>, FGetClasses)
332   Объявляет — auto GatherStructs = [this, &OwningObjects](const FName MetaName, TArray<TSoftObjectPtr<const UScriptStruct>>& OutStructs) { const FString& FunctionName = StructProperty->GetMetaData(MetaName); if (!FunctionName.IsEmpty()) { // First look for a library function assuming fully qualified path, e.g. /Script/ModuleName.ClassName:FunctionName if (FunctionName.Contains(TEXT("."))) { const UFunction* Function = FindObject<UFunction>(nullptr, *FunctionName, EFindObjectFlags::ExactClass); if (ensureMsgf(Function && Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("Invalid %s: %s"), *MetaName.ToString(), *FunctionName)) { UObject* FunctionCDO = Function->GetOwnerClass()->GetDefaultObject(); OutStructs.Append(FGetClasses::CreateUFunction(FunctionCDO, Function->GetFName()).Execute()); } } else { for (UObject* OwningObject : OwningObjects) { const UFunction* Function = OwningObject ? OwningObject->FindFunction(*FunctionName) : nullptr; if (Function != nullptr) { OutStructs.Append(FGetClasses::CreateUFunction(OwningObject, Function->GetFName()).Execute()); } } } } };
361   Вызывает GatherStructs("GetAllowedClasses", StructFilter->AllowedStructs)
362   Вызывает GatherStructs("GetDisallowedClasses", StructFilter->DisallowedStructs)
364 Иначе
366   Записывает в StructFilter->AllowedStructs значение AllowedStructs
367   Записывает в StructFilter->DisallowedStructs значение DisallowedStructs
370 Объявляет — const UScriptStruct* SelectedStruct = nullptr;
371 Вызывает UE::StructUtils::Private::GetCommonScriptStruct(StructProperty, SelectedStruct)
373 Объявляет — FStructViewerInitializationOptions Options;
374 Записывает в Options.bShowNoneOption значение bAllowNone
375 Записывает в Options.StructFilter значение StructFilter
376 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
377 Записывает в Options.DisplayMode значение bShowTreeView ? EStructViewerDisplayMode::TreeView : EStructViewerDisplayMode::ListView
378 Записывает в Options.bAllowViewOptions значение !bHideViewOptions
379 Записывает в Options.SelectedStruct значение SelectedStruct
380 Записывает в Options.PropertyHandle значение StructProperty
382 Объявляет — const FOnStructPicked OnPicked(FOnStructPicked::CreateSP(this, &SInstancedStructPicker::StructPicked));
384 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, OnPicked) ] ]
```

<a id="sym-1106532"></a>

## SInstancedStructPicker::GenerateStructPicker::__anon638ae8b10202

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 317 · function

```
TSoftObjectPtr<const UScriptStruct> SInstancedStructPicker::GenerateStructPicker::__anon638ae8b10202(const UScriptStruct* InStruct)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — []
318 Возвращает InStruct
```

<a id="sym-1106533"></a>

## SInstancedStructPicker::GenerateStructPicker::__anon638ae8b10302

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 333 · function

```
SInstancedStructPicker::GenerateStructPicker::__anon638ae8b10302(const FName MetaName, TArray<TSoftObjectPtr<const UScriptStruct>>& OutStructs)
```

Лямбда AST · строки 333–359

```
332 Захват лямбды — [this, &OwningObjects]
334 Объявляет — const FString& FunctionName = StructProperty->GetMetaData(MetaName);
335 Если (!FunctionName.IsEmpty())
338   Если (FunctionName.Contains(TEXT(".")))
340     Объявляет — const UFunction* Function = FindObject<UFunction>(nullptr, *FunctionName, EFindObjectFlags::ExactClass);
341     Если (ensureMsgf(Function && Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("Invalid %s: %s"), *MetaName.ToString(), *FunctionName))
343       Объявляет — UObject* FunctionCDO = Function->GetOwnerClass()->GetDefaultObject();
344       Вызывает OutStructs.Append(FGetClasses::CreateUFunction(FunctionCDO, Function->GetFName()).Execute())
347   Иначе
349     Перебор — for (UObject* OwningObject : OwningObjects)
351       Объявляет — const UFunction* Function = OwningObject ? OwningObject->FindFunction(*FunctionName) : nullptr;
352       Если (Function != nullptr)
354         Вызывает OutStructs.Append(FGetClasses::CreateUFunction(OwningObject, Function->GetFName()).Execute())
```

<a id="sym-1106534"></a>

## SInstancedStructPicker::StructPicked

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 397 · function

```
void SInstancedStructPicker::StructPicked(const UScriptStruct * InStruct)
```

AST · строки 397–461

```
399 Если (StructProperty && StructProperty->IsValidHandle())
401   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnStructPicked", "Set Struct"));
403   Объявляет — TArray<UObject*> OuterObjects;
404   Вызывает OuterObjects.Reserve(StructProperty->GetNumOuterObjects())
405   Вызывает StructProperty->GetOuterObjects(OuterObjects)
407   Если (OuterObjects.IsEmpty())
409     Вызывает StructProperty->NotifyPreChange()
411     Вызывает StructProperty->EnumerateRawData([InStruct](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { InstancedStruct->InitializeAs(InStruct); } return true; })
420     Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
421     Вызывает StructProperty->NotifyFinishedChangingProperties()
423   Иначе
425     Объявляет — FInstancedStruct InstancedStruct;
426     Вызывает InstancedStruct.InitializeAs(InStruct)
428     Объявляет — TArray<FString> NewValues;
429     Вызывает NewValues.Reserve(OuterObjects.Num())
430     Перебор — for (UObject* OuterObject : OuterObjects)
432       Если (!OuterObject)
434         Переходит к следующей итерации — continue;
437       Вызывает InstancedStruct.ExportTextItem( NewValues.Emplace_GetRef(), FInstancedStruct(), OuterObject, PPF_None, OuterObject->GetOutermost())
446     Вызывает StructProperty->SetPerObjectValues(NewValues, EPropertyValueSetFlags::NotTransactable)
450   Вызывает StructProperty->SetExpanded(true)
453   Если (PropUtils.IsValid())
455     Вызывает PropUtils->RequestRefresh()
459 Вызывает ComboButton->SetIsOpen(false)
460 Вызывает OnStructPicked.ExecuteIfBound(InStruct)
```

<a id="sym-1106535"></a>

## SInstancedStructPicker::StructPicked::__anon638ae8b10402

Source/Editor/StructUtilsEditor/Private/SInstancedStructPicker.cpp, строка 412 · function

```
SInstancedStructPicker::StructPicked::__anon638ae8b10402(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 412–418

```
411 Захват лямбды — [InStruct]
413 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
415   Вызывает InstancedStruct->InitializeAs(InStruct)
417 Возвращает true
```

<a id="sym-1106536"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStructUtilsEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1106537"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStructUtilsEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1106538"></a>

## FStructUtilsEditorModule::StartupModule

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 30 · function

```
void FStructUtilsEditorModule::StartupModule()
```

AST · строки 30–47

```
32 Объявляет — using namespace UE::StructUtilsEditor::Private;
33 Записывает в FInstancedStructTypeName значение FInstancedStruct::StaticStruct()->GetFName()
34 Записывает в FInstancedPropertyBagTypeName значение FInstancedPropertyBag::StaticStruct()->GetFName()
35 Записывает в FInstancedStructArrayTypeName значение FInstancedStructArray::StaticStruct()->GetFName()
38 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FInstancedStructTypeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FInstancedStructDetails::MakeInstance))
40 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FInstancedPropertyBagTypeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPropertyBagDetails::MakeInstance))
41 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FInstancedStructArrayTypeName, FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FInstancedStructArrayDetails::MakeInstance))
42 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
44 Записывает в HierarchyViewModelPropertyEditorPolicy значение MakeUnique<FPropertyBagHierarchyViewModelPropertyEditorPolicy>()
46 Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddRaw(this, &FStructUtilsEditorModule::OnPostGarbageCollect)
```

<a id="sym-1106539"></a>

## FStructUtilsEditorModule::ShutdownModule

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 49 · function

```
void FStructUtilsEditorModule::ShutdownModule()
```

AST · строки 49–67

```
51 Объявляет — using namespace UE::StructUtilsEditor::Private;
53 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
54 Вызывает HierarchyViewModelMap.Empty()
56 Вызывает HierarchyViewModelPropertyEditorPolicy.Reset()
59 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
61   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
62   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FInstancedStructTypeName)
63   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FInstancedPropertyBagTypeName)
64   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FInstancedStructArrayTypeName)
65   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-1106540"></a>

## FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 69 · function

```
FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner(UPropertyBagHierarchyViewModel * InViewModel)
```

AST · строки 69–72

```
70 Инициализирует — : ViewModel(InViewModel)
71 Пустое тело функции.
```

<a id="sym-1106541"></a>

## FPropertyBagHierarchyViewModelOwner::~FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 74 · function

```
FPropertyBagHierarchyViewModelOwner::~FPropertyBagHierarchyViewModelOwner()
```

AST · строки 74–92

```
80 Если (GExitPurge || !UObjectInitialized())
82   Завершает вызов без значения
85 Если (UPropertyBagHierarchyViewModel* VM = ViewModel.Get())
89   Вызывает VM->Finalize()
90   Вызывает VM->MarkAsGarbage()
```

<a id="sym-1106542"></a>

## FStructUtilsEditorModule::AcquireHierarchyViewModel

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 94 · function

```
TSharedRef<FPropertyBagHierarchyViewModelOwner> FStructUtilsEditorModule::AcquireHierarchyViewModel(UPropertyBagHierarchyRoot * InHierarchyRoot,UObject * InOwningObject,TSharedRef<FPropertyPath> InPropertyPath,TSharedRef<IPropertyUtilities> PropertyUtilities)
```

AST · строки 94–120

```
100 Если (TWeakPtr<FPropertyBagHierarchyViewModelOwner>* Existing = HierarchyViewModelMap.Find(InHierarchyRoot))
102   Если (TSharedPtr<FPropertyBagHierarchyViewModelOwner> ExistingOwner = Existing->Pin())
105     Вызывает ExistingOwner->Get()->SetPropertyUtilities(PropertyUtilities)
106     Возвращает ExistingOwner.ToSharedRef()
114 Объявляет — UPropertyBagHierarchyViewModel* NewVM = NewObject<UPropertyBagHierarchyViewModel>(GetTransientPackage());
115 Объявляет — TSharedRef<FPropertyBagHierarchyViewModelOwner> NewOwner = MakeShared<FPropertyBagHierarchyViewModelOwner>(NewVM);
116 Вызывает HierarchyViewModelMap.Add(InHierarchyRoot, NewOwner)
117 Вызывает NewVM->Initialize(InOwningObject, InPropertyPath)
118 Вызывает NewVM->SetPropertyUtilities(PropertyUtilities)
119 Возвращает NewOwner
```

<a id="sym-1106543"></a>

## FStructUtilsEditorModule::OnPostGarbageCollect

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 122 · function

```
void FStructUtilsEditorModule::OnPostGarbageCollect()
```

AST · строки 122–131

```
124 Цикл — for (auto It = HierarchyViewModelMap.CreateIterator(); It; ++It)
126   Если (!It->Key.IsValid() || !It->Value.IsValid())
128     Вызывает It.RemoveCurrent()
```

<a id="sym-1106544"></a>

## FStructUtilsEditorModule::PreChange

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 133 · function

```
void FStructUtilsEditorModule::PreChange(const UUserDefinedStruct * StructToReinstantiate,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1106545"></a>

## FStructUtilsEditorModule::PostChange

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorModule.cpp, строка 137 · function

```
void FStructUtilsEditorModule::PostChange(const UUserDefinedStruct * StructToReinstantiate,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 137–148

```
139 Если (!StructToReinstantiate)
141   Завершает вызов без значения
144 Если (UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.IsBound())
146   Вызывает UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.Broadcast(*StructToReinstantiate)
```

<a id="sym-1106546"></a>

## UE::StructUtils::Private::CreateUserDefinedStruct

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 18 · function

```
TNotNull<UUserDefinedStruct * > UE::StructUtils::Private::CreateUserDefinedStruct(TNotNull<UObject * > InOuter,FName Name,const FCreateUserDefinedStructArgs & Args)
```

AST · строки 18–46

```
20 Объявляет — UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(InOuter, Name, Args.UserDefinedStructFlags);
21 Вызывает check(Struct)
23 Объявляет — UUserDefinedStructEditorData* UDSEditorData = NewObject<UUserDefinedStructEditorData>(Struct, FName(), RF_Transactional);
24 Записывает в Struct->EditorData значение UDSEditorData
25 Вызывает check(Struct->EditorData)
27 Записывает в Struct->Guid значение FGuid::NewGuid()
28 Если (Args.bIsBlueprintType)
30   Вызывает UDSEditorData->MetaData.Add(FBlueprintTags::BlueprintType, TEXT("true"))
32 Если (!Args.bAddPropertyIDToPropertyName)
34   Вызывает UDSEditorData->MetaData.Add(NAME_GeneratePropertyWithoutID, TEXT("true"))
36 Объявляет — TMap<FName, FString>& Map = Struct->GetPackage()->GetMetaData().ObjectMetaDataMap.FindOrAdd(FSoftObjectPath(Struct));
37 Вызывает Map.Append(UDSEditorData->MetaData)
39 Вызывает Struct->Bind()
40 Объявляет — constexpr bool bRelinkExistingProperties = true;
41 Вызывает Struct->StaticLink(bRelinkExistingProperties)
42 Вызывает UDSEditorData->RecreateDefaultInstance()
44 Записывает в Struct->Status значение UDSS_UpToDate
45 Возвращает Struct
```

<a id="sym-1106547"></a>

## UE::StructUtils::Private::FindUserDefinedStruct

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 48 · function

```
UUserDefinedStruct * UE::StructUtils::Private::FindUserDefinedStruct(TNotNull<UObject * > InOuter,FName Name)
```

AST · строки 48–51

```
50 Возвращает Cast<UUserDefinedStruct>(StaticFindObject(UUserDefinedStruct::StaticClass(), InOuter, Name.ToString()))
```

<a id="sym-1106548"></a>

## UE::StructUtils::Private::Equal

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 53 · function

```
bool UE::StructUtils::Private::Equal(const FStructVariableDescription & A,const FStructVariableDescription & B)
```

AST · строки 53–59

```
55 Возвращает A.HasSameType(B) && A.VarName == B.VarName && A.VarGuid == B.VarGuid && A.DefaultValue == B.DefaultValue
```

<a id="sym-1106549"></a>

## UE::StructUtils::Private::CreateUserDefinedVariableFromDesc

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 61 · function

```
TValueOrError<FStructVariableDescription,void> UE::StructUtils::Private::CreateUserDefinedVariableFromDesc(const FPropertyBagPropertyDesc & PropertyDesc,bool bNameWithID)
```

AST · строки 61–115

```
63 Если (!UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc(PropertyDesc))
65   Возвращает MakeError()
68 Объявляет — const FEdGraphPinType GraphPin = UE::StructUtils::GetPropertyDescAsPin(PropertyDesc);
70 Объявляет — auto IsAllowableBlueprintVariableType = [](const UObject* Object) { if (Object) { constexpr bool bForInternalUse = false; if (const UClass* Class = Cast<const UClass>(Object)) { return UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Class, bForInternalUse); } else if (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(Object)) { return UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ScriptStruct, bForInternalUse); } else if (const UEnum* Enum = Cast<const UEnum>(Object)) { return UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Enum); } } return true; };
92 Если (!IsAllowableBlueprintVariableType(GraphPin.PinSubCategoryObject.Get()))
94   Возвращает MakeError()
98 Если (!IsAllowableBlueprintVariableType(GraphPin.PinValueType.TerminalSubCategoryObject.Get()))
100   Возвращает MakeError()
103 Объявляет — FStructVariableDescription Result;
104 Вызывает Result.SetPinType(GraphPin)
105 Записывает в Result.FriendlyName значение PropertyDesc.Name.ToString()
106 Записывает в Result.VarName значение PropertyDesc.Name
107 Если (bNameWithID)
110   Записывает в Result.VarName значение *FString::Printf(TEXT("%s_%s"), *Result.FriendlyName, *PropertyDesc.ID.ToString(EGuidFormats::Digits))
112 Записывает в Result.VarGuid значение PropertyDesc.ID
114 Возвращает MakeValue(MoveTemp(Result))
```

<a id="sym-1106550"></a>

## UE::StructUtils::Private::CreateUserDefinedVariableFromDesc::__anon6e7567d00102

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 71 · function

```
UE::StructUtils::Private::CreateUserDefinedVariableFromDesc::__anon6e7567d00102(const UObject* Object)
```

Лямбда AST · строки 71–89

```
70 Захват лямбды — []
72 Если (Object)
74   Объявляет — constexpr bool bForInternalUse = false;
75   Если (const UClass* Class = Cast<const UClass>(Object))
77     Возвращает UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Class, bForInternalUse)
79   Иначе
79     Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(Object))
81       Возвращает UEdGraphSchema_K2::IsAllowableBlueprintVariableType(ScriptStruct, bForInternalUse)
83     Иначе
83       Если (const UEnum* Enum = Cast<const UEnum>(Object))
85         Возвращает UEdGraphSchema_K2::IsAllowableBlueprintVariableType(Enum)
88 Возвращает true
```

<a id="sym-1106551"></a>

## UE::StructUtils::Private::CreateUserDefinedVariableFromDesc

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 117 · function

```
TValueOrError<FStructVariableDescription,void> UE::StructUtils::Private::CreateUserDefinedVariableFromDesc(const FInstancedPropertyBag & InstancedPropertyBag,const FPropertyBagPropertyDesc & PropertyDesc,bool bNameWithID)
```

AST · строки 117–133

```
119 Объявляет — TValueOrError<FStructVariableDescription, void> Result = CreateUserDefinedVariableFromDesc(PropertyDesc, bNameWithID);
120 Если (Result.HasError())
122   Возвращает MakeError()
125 Объявляет — const UScriptStruct* PropertyBag = InstancedPropertyBag.GetValue().GetScriptStruct();
126 Если (const FProperty* Property = PropertyBag->FindPropertyByName(PropertyDesc.Name))
128   Объявляет — UObject* OwningObject = const_cast<UScriptStruct*>(PropertyBag);
129   Объявляет — const bool bValueAsString = FBlueprintEditorUtils::PropertyValueToString(Property, InstancedPropertyBag.GetValue().GetMemory(), Result.GetValue().DefaultValue, OwningObject, PPF_DuplicateVerbatim);
130   Вызывает ensure(bValueAsString)
132 Возвращает Result
```

<a id="sym-1106552"></a>

## UE::StructUtils::Private::GetPropertyDescs

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 135 · function

```
TValueOrError<TArray<FStructVariableDescription>,void> UE::StructUtils::Private::GetPropertyDescs(const FInstancedPropertyBag & PropertyBag,const TArrayView<const FPropertyBagPropertyDesc> PropertyDescs,bool bNameWithID)
```

AST · строки 135–150

```
137 Объявляет — TArray<FStructVariableDescription> VariablesDescriptions;
138 Вызывает VariablesDescriptions.Reserve(PropertyDescs.Num())
139 Объявляет — TArray<FPropertyBagPropertyDesc> SanitizedPropertyDescs = UPropertyBag::SanitizePropertyDescs(PropertyDescs);
140 Перебор — for (const FPropertyBagPropertyDesc& Desc : SanitizedPropertyDescs)
142   Объявляет — TValueOrError<FStructVariableDescription, void> Variable = CreateUserDefinedVariableFromDesc(PropertyBag, Desc, bNameWithID);
143   Если (Variable.HasError())
145     Возвращает MakeError()
147   Вызывает VariablesDescriptions.Add(Variable.StealValue())
149 Возвращает MakeValue(MoveTemp(VariablesDescriptions))
```

<a id="sym-1106553"></a>

## UE::StructUtils::CreateUserDefinedStructFromDescs

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 155 · function

```
TValueOrError<UUserDefinedStruct *,void> UE::StructUtils::CreateUserDefinedStructFromDescs(TNotNull<UObject * > UDSPackage,const FInstancedPropertyBag & PropertyBag,FName UserDefinedStructName,const FCreateUserDefinedStructArgs & Args)
```

AST · строки 155–185

```
157 Если (Private::FindUserDefinedStruct(UDSPackage, UserDefinedStructName))
159   Возвращает MakeError()
162 Объявляет — TNotNull<UUserDefinedStruct*> UserDefinedStruct = Private::CreateUserDefinedStruct(UDSPackage, UserDefinedStructName, Args);
163 Если (!PropertyBag.IsValid())
165   Возвращает MakeValue(UserDefinedStruct)
168 Объявляет — TArrayView<const FPropertyBagPropertyDesc> PropertyDescs = PropertyBag.GetPropertyBagStruct()->GetPropertyDescs();
169 Если (PropertyDescs.IsEmpty())
171   Возвращает MakeValue(UserDefinedStruct)
174 Объявляет — TValueOrError<TArray<FStructVariableDescription>, void> VariableDescriptionsResult = Private::GetPropertyDescs(PropertyBag, PropertyDescs, Args.bAddPropertyIDToPropertyName);
175 Если (VariableDescriptionsResult.HasError())
177   Возвращает MakeError()
180 Объявляет — TNotNull<UUserDefinedStructEditorData*> EditorData = CastChecked<UUserDefinedStructEditorData>(UserDefinedStruct->EditorData);
181 Записывает в EditorData->VariablesDescriptions значение VariableDescriptionsResult.StealValue()
182 Вызывает FStructureEditorUtils::CompileStructure(UserDefinedStruct)
184 Возвращает MakeValue(UserDefinedStruct)
```

<a id="sym-1106554"></a>

## UE::StructUtils::UpdateUserDefinedStructFromDescs

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 187 · function

```
TValueOrError<bool,void> UE::StructUtils::UpdateUserDefinedStructFromDescs(TNotNull<UUserDefinedStruct * > UserDefinedStruct,const FInstancedPropertyBag & PropertyBag)
```

AST · строки 187–240

```
189 Объявляет — bool bEqual = true;
190 Объявляет — UUserDefinedStructEditorData* EditorData = Cast<UUserDefinedStructEditorData>(UserDefinedStruct->EditorData);
191 Если (ensure(EditorData))
193   Объявляет — TArrayView<const FPropertyBagPropertyDesc> PropertyDescs;
194   Если (PropertyBag.IsValid())
196     Записывает в PropertyDescs значение PropertyBag.GetPropertyBagStruct()->GetPropertyDescs()
199   Объявляет — const FString* FoundGeneratePropertyWithoutID = EditorData->MetaData.Find(Private::NAME_GeneratePropertyWithoutID);
200   Объявляет — const bool bNameWithoutID = FoundGeneratePropertyWithoutID ? *FoundGeneratePropertyWithoutID == TEXT("true") : false;
201   Объявляет — TValueOrError<TArray<FStructVariableDescription>, void> VariableDescriptionsResult = Private::GetPropertyDescs(PropertyBag, PropertyDescs, !bNameWithoutID);
202   Если (VariableDescriptionsResult.HasError())
204     Возвращает MakeError()
207   Объявляет — TArray<FStructVariableDescription>& VariablesDescriptions = VariableDescriptionsResult.GetValue();
208   Записывает в bEqual значение EditorData->VariablesDescriptions.Num() == VariablesDescriptions.Num()
209   Если (bEqual)
211     Цикл — for (int32 Index = 0; Index < VariablesDescriptions.Num(); ++Index)
213       Если (!Private::Equal(VariablesDescriptions[Index], EditorData->VariablesDescriptions[Index]))
215         Записывает в bEqual значение false
216         Выходит из ближайшего цикла или switch — break;
221   Если (!bEqual)
224     Если (const uint8* StructData = UserDefinedStruct->GetDefaultInstance())
226       Перебор — for (FStructVariableDescription& Description : VariablesDescriptions)
228         Если (FProperty* Property = EditorData->FindProperty(UserDefinedStruct, Description.VarName))
230           Вызывает FBlueprintEditorUtils::PropertyValueToString(Property, StructData, Description.CurrentDefaultValue, UserDefinedStruct)
234     Записывает в EditorData->VariablesDescriptions значение MoveTemp(VariablesDescriptions)
235     Вызывает FStructureEditorUtils::CompileStructure(UserDefinedStruct)
239 Возвращает MakeValue(!bEqual)
```

<a id="sym-1106555"></a>

## UE::StructUtils::Private::FindUserFunction

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtils.cpp, строка 245 · function

```
TOptional<FFindUserFunctionResult> UE::StructUtils::Private::FindUserFunction(const TSharedPtr<IPropertyHandle> & InStructProperty,FName InFuncMetadataName)
```

AST · строки 245–293

```
247 Объявляет — FProperty* MetadataProperty = InStructProperty->GetMetaDataProperty();
249 Объявляет — FFindUserFunctionResult Result{};
251 Если (!MetadataProperty || !MetadataProperty->HasMetaData(InFuncMetadataName))
253   Возвращает {}
256 Объявляет — FString FunctionName = MetadataProperty->GetMetaData(InFuncMetadataName);
257 Если (FunctionName.IsEmpty())
259   Возвращает {}
262 Объявляет — TArray<UObject*> OutObjects;
263 Вызывает InStructProperty->GetOuterObjects(OutObjects)
266 Если (FunctionName.Contains(TEXT(".")))
268   Записывает в Result.Function значение FindObject<UFunction>(nullptr, *FunctionName, EFindObjectFlags::ExactClass)
270   Если (ensureMsgf(Result.Function && Result.Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("[%s] Didn't find function %s or expected it to be static"), *InFuncMetadataName.ToString(), *FunctionName))
272     Объявляет — UObject* FunctionCDO = Result.Function->GetOuterUClass()->GetDefaultObject();
273     Записывает в Result.Target значение FunctionCDO
275   Иначе
277     Возвращает {}
280 Иначе
280   Если (OutObjects.Num() > 0)
282     Записывает в Result.Target значение OutObjects[0]
283     Записывает в Result.Function значение Result.Target->GetClass() ? Result.Target->GetClass()->FindFunctionByName(*FunctionName) : nullptr
287 Если (!ensureMsgf(Result.Function && Result.Function->IsNative(), TEXT("[%s] Didn't find function %s or expected it to be native"), *InFuncMetadataName.ToString(), *FunctionName))
289   Возвращает {}
292 Возвращает (Result.Target != nullptr && Result.Function != nullptr) ? Result : TOptional<FFindUserFunctionResult>{}
```

<a id="sym-1106556"></a>

## UE::StructUtils::Private::FindUserFunction

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtilsPrivate.h, строка 21 · prototype

```
TOptional<FFindUserFunctionResult> UE::StructUtils::Private::FindUserFunction(const TSharedPtr<IPropertyHandle> & InStructProperty,FName InFuncMetadataName)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106555)

Комментарий исходника

```
@return the member and the member function that exist on the property handle object.
```

<a id="sym-1106557"></a>

## UE::StructUtils::Private::IsScriptStruct

Source/Editor/StructUtilsEditor/Private/StructUtilsEditorUtilsPrivate.h, строка 25 · function

```
requires TModels_V<CStaticStructProvider,T> bool UE::StructUtils::Private::IsScriptStruct(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 25–35

```
27 Если (!PropertyHandle)
29   Возвращает false
33 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(PropertyHandle->GetProperty());
34 Возвращает StructProperty && StructProperty->Struct->IsA(TBaseStructure<T>::Get()->GetClass())
```

<a id="sym-1106558"></a>

## UE::StructUtils::Metadata::AreCategoriesEnabled

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 32 · function

```
bool UE::StructUtils::Metadata::AreCategoriesEnabled(const FPropertyBagPropertyDesc & Desc)
```

Возвращает результат Desc.HasMetaData с аргументами EnableCategoriesName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Desc.HasMetaData(EnableCategoriesName)
```

<a id="sym-1106559"></a>

## UE::StructUtils::Metadata::EnableCategories

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 37 · function

```
void UE::StructUtils::Metadata::EnableCategories(FPropertyBagPropertyDesc & OutDesc)
```

AST · строки 37–43

```
39 Если (!AreCategoriesEnabled(OutDesc))
41   Вызывает OutDesc.MetaData.Emplace(FPropertyBagPropertyDescMetaData(EnableCategoriesName, {}))
```

<a id="sym-1106560"></a>

## UE::StructUtils::Metadata::DisableCategories

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 45 · function

```
void UE::StructUtils::Metadata::DisableCategories(FPropertyBagPropertyDesc & OutDesc)
```

AST · строки 45–51

```
47 Вызывает OutDesc.MetaData.RemoveAllSwap([](const FPropertyBagPropertyDescMetaData& MetaData) { return MetaData.Key == EnableCategoriesName; })
```

<a id="sym-1106561"></a>

## UE::StructUtils::Metadata::DisableCategories::__anondeaf63390102

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 48 · function

```
UE::StructUtils::Metadata::DisableCategories::__anondeaf63390102(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает MetaData.Key == EnableCategoriesName
```

<a id="sym-1106562"></a>

## UE::StructUtils::Metadata::SetCategory

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 53 · function

```
void UE::StructUtils::Metadata::SetCategory(FPropertyBagPropertyDesc & OutDesc,const FString & InGroupLabel,const bool bAutoEnableCategories)
```

AST · строки 53–61

```
55 Вызывает OutDesc.SetMetaData(CategoryName, InGroupLabel)
57 Если (bAutoEnableCategories)
59   Вызывает EnableCategories(OutDesc)
```

<a id="sym-1106563"></a>

## UE::StructUtils::Metadata::RemoveCategory

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 63 · function

```
void UE::StructUtils::Metadata::RemoveCategory(FPropertyBagPropertyDesc & OutDesc,const bool bAutoDisableCategories)
```

AST · строки 63–74

```
65 Вызывает OutDesc.MetaData.RemoveAllSwap([](const FPropertyBagPropertyDescMetaData& MetaData) { return MetaData.Key == CategoryName; })
70 Если (bAutoDisableCategories)
72   Вызывает DisableCategories(OutDesc)
```

<a id="sym-1106564"></a>

## UE::StructUtils::Metadata::RemoveCategory::__anondeaf63390202

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 66 · function

```
UE::StructUtils::Metadata::RemoveCategory::__anondeaf63390202(const FPropertyBagPropertyDescMetaData& MetaData)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает MetaData.Key == CategoryName
```

<a id="sym-1106565"></a>

## UE::StructUtils::Metadata::GetCategory

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 76 · function

```
FString UE::StructUtils::Metadata::GetCategory(const FPropertyBagPropertyDesc & InDesc)
```

Возвращает результат InDesc.GetMetaData с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает InDesc.GetMetaData(CategoryName)
```

<a id="sym-1106566"></a>

## UE::StructUtils::Metadata::Specifiers::SupportsClamping

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 91 · function

```
bool UE::StructUtils::Metadata::Specifiers::SupportsClamping(const FPropertyBagPropertyDesc & InDesc)
```

Возвращает результат InDesc.IsNumericType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает InDesc.IsNumericType()
```

<a id="sym-1106567"></a>

## UE::StructUtils::Metadata::Specifiers::SupportsSettingUnits

Source/Editor/StructUtilsEditor/Private/StructUtilsMetadata.cpp, строка 96 · function

```
bool UE::StructUtils::Metadata::Specifiers::SupportsSettingUnits(const FPropertyBagPropertyDesc & InDesc)
```

Возвращает результат InDesc.IsNumericType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает InDesc.IsNumericType()
```

<a id="sym-1106568"></a>

## UE::StructUtils::Tests::Private::MakeBag

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 15 · function

```
FInstancedPropertyBag UE::StructUtils::Tests::Private::MakeBag(TArray<FPropertyBagPropertyDesc> Descs)
```

AST · строки 15–21

```
17 Объявляет — const UPropertyBag* BagStruct = UPropertyBag::GetOrCreateFromDescs(Descs);
18 Объявляет — FInstancedPropertyBag Bag;
19 Вызывает Bag.InitializeFromBagStruct(BagStruct)
20 Возвращает Bag
```

<a id="sym-1106569"></a>

## UE::StructUtils::Tests::Private::MakeDesc

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 24 · function

```
FPropertyBagPropertyDesc UE::StructUtils::Tests::Private::MakeDesc(const FGuid & ID,FName Name,EPropertyBagPropertyType Type,EPropertyFlags Flags=CPF_Edit,TArray<FPropertyBagPropertyDescMetaData> MetaData={})
```

AST · строки 24–33

```
26 Объявляет — FPropertyBagPropertyDesc Desc(Name, Type);
27 Записывает в Desc.ID значение ID
28 Записывает в Desc.PropertyFlags значение static_cast<uint64>(Flags)
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в Desc.MetaData значение MoveTemp(MetaData)
32 Возвращает Desc
```

<a id="sym-1106570"></a>

## UE::StructUtils::Tests::Private::FindDiff

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 36 · function

```
const FPropertyBagDiffEntry * UE::StructUtils::Tests::Private::FindDiff(const TArray<FPropertyBagDiffEntry> & Diffs,const FGuid & ID,EPropertyBagDiffType Type)
```

AST · строки 36–46

```
38 Перебор — for (const FPropertyBagDiffEntry& Entry : Diffs)
40   Если (Entry.PropertyID == ID && Entry.DiffType == Type)
42     Возвращает &Entry
45 Возвращает nullptr
```

<a id="sym-1106571"></a>

## UE::StructUtils::Tests::Private::CountDiffsOfType

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 48 · function

```
int32 UE::StructUtils::Tests::Private::CountDiffsOfType(const TArray<FPropertyBagDiffEntry> & Diffs,EPropertyBagDiffType Type)
```

AST · строки 48–59

```
50 Объявляет — int32 Count = 0;
51 Перебор — for (const FPropertyBagDiffEntry& Entry : Diffs)
53   Если (Entry.DiffType == Type)
55     Операция — ++Count
58 Возвращает Count
```

<a id="sym-1106572"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_AddedRemoved::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 65 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_AddedRemoved::RunTest(const FString & Parameters)
```

AST · строки 65–90

```
67 Объявляет — using namespace Private;
69 Объявляет — const FGuid IDKept = FGuid::NewGuid();
70 Объявляет — const FGuid IDRemoved = FGuid::NewGuid();
71 Объявляет — const FGuid IDAdded = FGuid::NewGuid();
73 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(IDKept, "Kept", EPropertyBagPropertyType::Int32), MakeDesc(IDRemoved, "Removed", EPropertyBagPropertyType::Float), });
78 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(IDKept, "Kept", EPropertyBagPropertyType::Int32), MakeDesc(IDAdded, "Added", EPropertyBagPropertyType::Bool), });
83 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
84 Вызывает DiffPropertyBags(Old, New, Diffs)
86 Вызывает UTEST_EQUAL("Two diff entries (one Added + one Removed)", Diffs.Num(), 2)
87 Вызывает UTEST_NOT_NULL("Removed entry present", FindDiff(Diffs, IDRemoved, EPropertyBagDiffType::Removed))
88 Вызывает UTEST_NOT_NULL("Added entry present", FindDiff(Diffs, IDAdded, EPropertyBagDiffType::Added))
89 Возвращает true
```

<a id="sym-1106573"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_Rename::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 95 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_Rename::RunTest(const FString & Parameters)
```

AST · строки 95–116

```
97 Объявляет — using namespace Private;
99 Объявляет — const FGuid ID = FGuid::NewGuid();
101 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "OldName", EPropertyBagPropertyType::Int32) });
102 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "NewName", EPropertyBagPropertyType::Int32) });
104 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
105 Вызывает DiffPropertyBags(Old, New, Diffs)
107 Вызывает UTEST_EQUAL("Exactly one diff entry", Diffs.Num(), 1)
108 Объявляет — const FPropertyBagDiffEntry* RenameEntry = FindDiff(Diffs, ID, EPropertyBagDiffType::Renamed);
109 Вызывает UTEST_NOT_NULL("Renamed entry present", RenameEntry)
110 Если (RenameEntry)
112   Вызывает UTEST_EQUAL("Renamed OldName", RenameEntry->OldName, FName("OldName"))
113   Вызывает UTEST_EQUAL("Renamed NewName", RenameEntry->NewName, FName("NewName"))
115 Возвращает true
```

<a id="sym-1106574"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_TypeChanged::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 121 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_TypeChanged::RunTest(const FString & Parameters)
```

AST · строки 121–136

```
123 Объявляет — using namespace Private;
125 Объявляет — const FGuid ID = FGuid::NewGuid();
127 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32) });
128 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Float) });
130 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
131 Вызывает DiffPropertyBags(Old, New, Diffs)
133 Вызывает UTEST_EQUAL("Exactly one diff entry", Diffs.Num(), 1)
134 Вызывает UTEST_NOT_NULL("TypeChanged entry present", FindDiff(Diffs, ID, EPropertyBagDiffType::TypeChanged))
135 Возвращает true
```

<a id="sym-1106575"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_ValueChanged::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 141 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_ValueChanged::RunTest(const FString & Parameters)
```

AST · строки 141–168

```
143 Объявляет — using namespace Private;
145 Объявляет — const FGuid IDA = FGuid::NewGuid();
146 Объявляет — const FGuid IDB = FGuid::NewGuid();
148 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(IDA, "A", EPropertyBagPropertyType::Int32), MakeDesc(IDB, "B", EPropertyBagPropertyType::Float), });
152 Вызывает Old.SetValueInt32("A", 1)
153 Вызывает Old.SetValueFloat("B", 1.0f)
155 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(IDA, "A", EPropertyBagPropertyType::Int32), MakeDesc(IDB, "B", EPropertyBagPropertyType::Float), });
159 Вызывает New.SetValueInt32("A", 1)
160 Вызывает New.SetValueFloat("B", 99.f)
162 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
163 Вызывает DiffPropertyBags(Old, New, Diffs)
165 Вызывает UTEST_EQUAL("Exactly one diff entry", Diffs.Num(), 1)
166 Вызывает UTEST_NOT_NULL("ValueChanged on B", FindDiff(Diffs, IDB, EPropertyBagDiffType::ValueChanged))
167 Возвращает true
```

<a id="sym-1106576"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_CategoryChanged::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 174 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_CategoryChanged::RunTest(const FString & Parameters)
```

AST · строки 174–189

```
176 Объявляет — using namespace Private;
178 Объявляет — const FGuid ID = FGuid::NewGuid();
180 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Category"), TEXT("First") } }) });
181 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Category"), TEXT("Second") } }) });
183 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
184 Вызывает DiffPropertyBags(Old, New, Diffs)
186 Вызывает UTEST_NOT_NULL("CategoryChanged entry present", FindDiff(Diffs, ID, EPropertyBagDiffType::CategoryChanged))
187 Вызывает UTEST_EQUAL("No MetaDataChanged entry", CountDiffsOfType(Diffs, EPropertyBagDiffType::MetaDataChanged), 0)
188 Возвращает true
```

<a id="sym-1106577"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_MetaDataChanged::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 194 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_MetaDataChanged::RunTest(const FString & Parameters)
```

AST · строки 194–214

```
196 Объявляет — using namespace Private;
198 Объявляет — const FGuid ID = FGuid::NewGuid();
200 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Tooltip"), TEXT("Hello") } }) });
201 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Tooltip"), TEXT("World") } }) });
203 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
204 Вызывает DiffPropertyBags(Old, New, Diffs)
206 Объявляет — const FPropertyBagDiffEntry* MetaEntry = FindDiff(Diffs, ID, EPropertyBagDiffType::MetaDataChanged);
207 Вызывает UTEST_NOT_NULL("MetaDataChanged entry present", MetaEntry)
208 Если (MetaEntry)
210   Вызывает UTEST_EQUAL("MetaDataKey is Tooltip", MetaEntry->MetaDataKey, FName("Tooltip"))
212 Вызывает UTEST_EQUAL("No CategoryChanged entry", CountDiffsOfType(Diffs, EPropertyBagDiffType::CategoryChanged), 0)
213 Возвращает true
```

<a id="sym-1106578"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_FlagsChanged::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 220 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_FlagsChanged::RunTest(const FString & Parameters)
```

AST · строки 220–235

```
222 Объявляет — using namespace Private;
224 Объявляет — const FGuid ID = FGuid::NewGuid();
226 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, CPF_Edit) });
227 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32, static_cast<EPropertyFlags>(CPF_Edit | CPF_BlueprintReadOnly)) });
230 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
231 Вызывает DiffPropertyBags(Old, New, Diffs)
233 Вызывает UTEST_NOT_NULL("FlagsChanged entry present", FindDiff(Diffs, ID, EPropertyBagDiffType::FlagsChanged))
234 Возвращает true
```

<a id="sym-1106579"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_Reordered::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 240 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_Reordered::RunTest(const FString & Parameters)
```

AST · строки 240–264

```
242 Объявляет — using namespace Private;
244 Объявляет — const FGuid IDA = FGuid::NewGuid();
245 Объявляет — const FGuid IDB = FGuid::NewGuid();
247 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(IDA, "A", EPropertyBagPropertyType::Int32), MakeDesc(IDB, "B", EPropertyBagPropertyType::Int32), });
251 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(IDB, "B", EPropertyBagPropertyType::Int32), MakeDesc(IDA, "A", EPropertyBagPropertyType::Int32), });
256 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
257 Вызывает DiffPropertyBags(Old, New, Diffs)
260 Вызывает UTEST_EQUAL("Two Reordered entries", CountDiffsOfType(Diffs, EPropertyBagDiffType::Reordered), 2)
261 Вызывает UTEST_NOT_NULL("Reordered A", FindDiff(Diffs, IDA, EPropertyBagDiffType::Reordered))
262 Вызывает UTEST_NOT_NULL("Reordered B", FindDiff(Diffs, IDB, EPropertyBagDiffType::Reordered))
263 Возвращает true
```

<a id="sym-1106580"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_CombinedChanges::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 269 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_CombinedChanges::RunTest(const FString & Parameters)
```

AST · строки 269–290

```
271 Объявляет — using namespace Private;
273 Объявляет — const FGuid ID = FGuid::NewGuid();
275 Объявляет — FInstancedPropertyBag Old = MakeBag({ MakeDesc(ID, "OldName", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Category"), TEXT("First") } }) });
276 Вызывает Old.SetValueInt32("OldName", 1)
278 Объявляет — FInstancedPropertyBag New = MakeBag({ MakeDesc(ID, "NewName", EPropertyBagPropertyType::Int32, CPF_Edit, { { FName("Category"), TEXT("Second") } }) });
279 Вызывает New.SetValueInt32("NewName", 42)
281 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
282 Вызывает DiffPropertyBags(Old, New, Diffs)
284 Вызывает UTEST_NOT_NULL("Renamed entry", FindDiff(Diffs, ID, EPropertyBagDiffType::Renamed))
285 Ветка препроцессора — #if WITH_EDITORONLY_DATA
286   Вызывает UTEST_NOT_NULL("CategoryChanged entry", FindDiff(Diffs, ID, EPropertyBagDiffType::CategoryChanged))
288 Вызывает UTEST_NOT_NULL("ValueChanged entry", FindDiff(Diffs, ID, EPropertyBagDiffType::ValueChanged))
289 Возвращает true
```

<a id="sym-1106581"></a>

## UE::StructUtils::Tests::FTest_PropertyBagDiff_EmptyAndIdentical::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/PropertyBagDiffTests.cpp, строка 295 · function

```
bool UE::StructUtils::Tests::FTest_PropertyBagDiff_EmptyAndIdentical::RunTest(const FString & Parameters)
```

AST · строки 295–334

```
297 Объявляет — using namespace Private;
301 Объявляет — FInstancedPropertyBag Empty1;
302 Объявляет — FInstancedPropertyBag Empty2;
303 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
304 Вызывает DiffPropertyBags(Empty1, Empty2, Diffs)
305 Вызывает UTEST_EQUAL("Empty vs empty produces no diffs", Diffs.Num(), 0)
310 Объявляет — const FGuid ID = FGuid::NewGuid();
311 Объявляет — FInstancedPropertyBag Bag = MakeBag({ MakeDesc(ID, "P", EPropertyBagPropertyType::Int32) });
312 Вызывает Bag.SetValueInt32("P", 7)
313 Объявляет — FInstancedPropertyBag Copy = Bag;
314 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
315 Вызывает DiffPropertyBags(Bag, Copy, Diffs)
316 Вызывает UTEST_EQUAL("Identical bag vs copy produces no diffs", Diffs.Num(), 0)
321 Объявляет — const FGuid IDA = FGuid::NewGuid();
322 Объявляет — const FGuid IDB = FGuid::NewGuid();
323 Объявляет — FInstancedPropertyBag Empty;
324 Объявляет — FInstancedPropertyBag NonEmpty = MakeBag({ MakeDesc(IDA, "A", EPropertyBagPropertyType::Int32), MakeDesc(IDB, "B", EPropertyBagPropertyType::Float), });
328 Объявляет — TArray<FPropertyBagDiffEntry> Diffs;
329 Вызывает DiffPropertyBags(Empty, NonEmpty, Diffs)
330 Вызывает UTEST_EQUAL("Empty vs non-empty: every property is Added", CountDiffsOfType(Diffs, EPropertyBagDiffType::Added), 2)
333 Возвращает true
```

<a id="sym-1106582"></a>

## UE::StructUtils::Private::GetPropertyValue_InContainer

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 15 · function

```
T UE::StructUtils::Private::GetPropertyValue_InContainer(TNotNull<const FProperty * > Property,TNotNull<const uint8 * > Container)
```

AST · строки 15–20

```
17 Объявляет — T LocalValue{};
18 Вызывает Property->GetValue_InContainer(Container, &LocalValue)
19 Возвращает LocalValue
```

<a id="sym-1106583"></a>

## UE::StructUtils::Private::TryGetUDSPropertyValue_InContainer

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 23 · function

```
TOptional<T> UE::StructUtils::Private::TryGetUDSPropertyValue_InContainer(TNotNull<const UUserDefinedStruct * > UserDefinedStruct,FName PropertyName,const uint8 * Container)
```

AST · строки 23–45

```
25 Если (Container == nullptr)
27   Возвращает {}
30 Объявляет — const UUserDefinedStructEditorData* EditorData = Cast<UUserDefinedStructEditorData>(UserDefinedStruct->EditorData);
31 Если (EditorData == nullptr)
33   Возвращает {}
36 Объявляет — const FProperty* Property = EditorData->FindProperty(UserDefinedStruct, PropertyName);
37 Если (Property == nullptr)
39   Возвращает {}
42 Объявляет — T LocalValue{};
43 Вызывает Property->GetValue_InContainer(Container, &LocalValue)
44 Возвращает LocalValue
```

<a id="sym-1106584"></a>

## UE::StructUtils::Private::TryGetPropertyValue_InContainer

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 48 · function

```
TOptional<T> UE::StructUtils::Private::TryGetPropertyValue_InContainer(TNotNull<const UScriptStruct * > ScriptStruct,FName PropertyName,const uint8 * Container)
```

AST · строки 48–64

```
50 Если (Container == nullptr)
52   Возвращает {}
55 Объявляет — const FProperty* Property = ScriptStruct->FindPropertyByName(PropertyName);
56 Если (Property == nullptr)
58   Возвращает {}
61 Объявляет — T LocalValue{};
62 Вызывает Property->GetValue_InContainer(Container, &LocalValue)
63 Возвращает LocalValue
```

<a id="sym-1106585"></a>

## UE::StructUtils::Private::TrySetUDSPropertyValue_InContainer

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 67 · function

```
bool UE::StructUtils::Private::TrySetUDSPropertyValue_InContainer(TNotNull<UUserDefinedStruct * > UserDefinedStruct,FName PropertyName,uint8 * Container,T Value)
```

AST · строки 67–88

```
69 Если (Container == nullptr)
71   Возвращает false
74 Объявляет — const UUserDefinedStructEditorData* EditorData = Cast<UUserDefinedStructEditorData>(UserDefinedStruct->EditorData);
75 Если (EditorData == nullptr)
77   Возвращает false
80 Объявляет — const FProperty* Property = EditorData->FindProperty(UserDefinedStruct, PropertyName);
81 Если (Property == nullptr)
83   Возвращает false
86 Вызывает Property->SetValue_InContainer(Container, &Value)
87 Возвращает true
```

<a id="sym-1106586"></a>

## UE::StructUtils::Private::FTest_UserDefinedStructReinstancer::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 93 · function

```
bool UE::StructUtils::Private::FTest_UserDefinedStructReinstancer::RunTest(const FString & Parameters)
```

AST · строки 93–225

```
95 Объявляет — static const FName AName("A");
96 Объявляет — static const FName BName("B");
97 Объявляет — static const FName CName("C");
99 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> UDSContainer(NewObject<UTestObjectThatContainsStruct>());
102 Объявляет — FInstancedPropertyBag BagA;
103 Вызывает BagA.AddProperties({ { AName, EPropertyBagPropertyType::String }, // add a string to check if the stomp allocator might find something { BName, EPropertyBagPropertyType::Int32 } })
107 Вызывает BagA.SetValueString(AName, TEXT("A"))
108 Вызывает BagA.SetValueInt32(BName, 2)
110 Объявляет — UUserDefinedStruct* UserDefinedStruct = nullptr;
112 Объявляет — UE::StructUtils::FCreateUserDefinedStructArgs Args;
113 Записывает в Args.bAddPropertyIDToPropertyName значение true
114 Записывает в Args.bIsBlueprintType значение false
115 Объявляет — TValueOrError<UUserDefinedStruct*, void> Result = UE::StructUtils::CreateUserDefinedStructFromDescs(UDSContainer.Get(), BagA, "UDS", Args);
117 Вызывает UTEST_TRUE("UUserDefinedStruct created", Result.HasValue())
118 Записывает в UserDefinedStruct значение Result.GetValue()
119 Вызывает UTEST_TRUE("UUserDefinedStruct valid", UserDefinedStruct != nullptr)
123 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestInstancedObject1(NewObject<UTestObjectThatContainsStruct>());
124 Записывает в TestInstancedObject1->InstancedStruct значение UserDefinedStruct
125 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestInstancedObject2(NewObject<UTestObjectThatContainsStruct>());
126 Записывает в TestInstancedObject2->Container.InstancedStruct значение UserDefinedStruct
127 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestContainerObject1(NewObject<UTestObjectThatContainsStruct>());
128 Вызывает TestContainerObject1->InstancedStructContainer.InsertAt(0, TArrayView<FInstancedStruct>(&TestInstancedObject1->InstancedStruct, 1))
129 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestContainerObject2(NewObject<UTestObjectThatContainsStruct>());
130 Вызывает TestContainerObject2->Container.InstancedStructContainer.InsertAt(0, TArrayView<FInstancedStruct>(&TestInstancedObject1->InstancedStruct, 1))
131 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestBagObject1(NewObject<UTestObjectThatContainsStruct>());
132 Вызывает TestBagObject1->InstancedPropertyBag.AddProperties({{"MyStruct1", EPropertyBagPropertyType::Struct, UserDefinedStruct}})
133 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestBagObject2(NewObject<UTestObjectThatContainsStruct>());
134 Вызывает TestBagObject2->Container.InstancedPropertyBag.AddProperties({ {"MyStruct2", EPropertyBagPropertyType::Struct, UserDefinedStruct} })
137 Вызывает UTEST_TRUE("TestInstancedObject1.InstancedStruct struct", TestInstancedObject1->InstancedStruct.GetScriptStruct() == UserDefinedStruct)
138 Вызывает UTEST_TRUE("TestInstancedObject1.Container.InstancedStruct struct", TestInstancedObject1->Container.InstancedStruct.GetScriptStruct() == nullptr)
139 Вызывает UTEST_TRUE("TestInstancedObject2.InstancedStruct struct", TestInstancedObject2->Container.InstancedStruct.GetScriptStruct() == UserDefinedStruct)
140 Вызывает UTEST_TRUE("TestInstancedObject2.Container.InstancedStruct struct", TestInstancedObject2->InstancedStruct.GetScriptStruct() == nullptr)
142 Вызывает UTEST_TRUE("TestContainerObject1.InstancedStructContainer struct", TestContainerObject1->InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
143 Вызывает UTEST_TRUE("TestContainerObject1.Container.InstancedStructContainer struct", TestContainerObject1->Container.InstancedStructContainer.Num() == 0)
144 Вызывает UTEST_TRUE("TestContainerObject2.InstancedStructContainer struct", TestContainerObject2->Container.InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
145 Вызывает UTEST_TRUE("TestContainerObject2.Container.InstancedStructContainer struct", TestContainerObject2->InstancedStructContainer.Num() == 0)
147 Вызывает UTEST_TRUE("TestBagObject1.InstancedPropertyBag struct", TestBagObject1->InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
148 Вызывает UTEST_TRUE("TestBagObject1.Container.InstancedPropertyBag struct", TestBagObject1->Container.InstancedPropertyBag.GetValue().GetScriptStruct() == nullptr)
149 Вызывает UTEST_TRUE("TestBagObject2.InstancedPropertyBag struct", TestBagObject2->Container.InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
150 Вызывает UTEST_TRUE("TestBagObject2.Container.InstancedPropertyBag struct", TestBagObject2->InstancedPropertyBag.GetValue().GetScriptStruct() == nullptr)
152 Вызывает UTEST_TRUE("TestInstancedObject1 B Value", 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject1->InstancedStruct.GetMemory()).Get(0))
153 Вызывает UTEST_TRUE("TestInstancedObject1 B Value", !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject1->Container.InstancedStruct.GetMemory()).IsSet())
154 Вызывает UTEST_TRUE("TestInstancedObject2 B Value", !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject2->InstancedStruct.GetMemory()).IsSet())
155 Вызывает UTEST_TRUE("TestInstancedObject2 B Value", 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject2->Container.InstancedStruct.GetMemory()).Get(0))
157 Вызывает UTEST_TRUE("TestContainerObject1 B Value", 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestContainerObject1->InstancedStructContainer[0].GetMemory()).Get(0))
158 Вызывает UTEST_TRUE("TestContainerObject2 B Value", 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestContainerObject2->Container.InstancedStructContainer[0].GetMemory()).Get(0))
160 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestBagObject1->InstancedPropertyBag.GetValueStruct("MyStruct1");
161 Вызывает UTEST_TRUE(TEXT("BagResult1"), BagResult1.HasValue())
162 Вызывает UTEST_TRUE(TEXT("BagResult1 struct"), BagResult1.GetValue().GetScriptStruct() == UserDefinedStruct)
163 Вызывает UTEST_TRUE(TEXT("BagResult1 B Value"), 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, BagResult1.GetValue().GetMemory()).Get(0))
164 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestBagObject2->Container.InstancedPropertyBag.GetValueStruct("MyStruct2");
165 Вызывает UTEST_TRUE(TEXT("BagResult2"), BagResult2.HasValue())
166 Вызывает UTEST_TRUE(TEXT("BagResult2 struct"), BagResult2.GetValue().GetScriptStruct() == UserDefinedStruct)
167 Вызывает UTEST_TRUE(TEXT("BagResult2 B Value"), 2 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, BagResult2.GetValue().GetMemory()).Get(0))
172 Вызывает BagA.AddProperties({ { CName, EPropertyBagPropertyType::Int32 } })
173 Вызывает BagA.SetValueInt32(BName, 22)
174 Вызывает BagA.SetValueInt32(CName, 3)
176 Объявляет — const TValueOrError<bool, void> ModifyResult = UE::StructUtils::UpdateUserDefinedStructFromDescs(UserDefinedStruct, BagA);
177 Вызывает UTEST_TRUE("UUserDefinedStruct modified", ModifyResult.HasValue() && ModifyResult.GetValue())
180 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1.InstancedStruct struct"), TestInstancedObject1->InstancedStruct.GetScriptStruct() == UserDefinedStruct)
181 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1.Container.InstancedStruct struct"), TestInstancedObject1->Container.InstancedStruct.GetScriptStruct() == nullptr)
182 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2.InstancedStruct struct"), TestInstancedObject2->Container.InstancedStruct.GetScriptStruct() == UserDefinedStruct)
183 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2.Container.InstancedStruct struct"), TestInstancedObject2->InstancedStruct.GetScriptStruct() == nullptr)
185 Вызывает UTEST_TRUE(TEXT("TestContainerObject1.InstancedStructContainer struct"), TestContainerObject1->InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
186 Вызывает UTEST_TRUE(TEXT("TestContainerObject1.Container.InstancedStructContainer struct"), TestContainerObject1->Container.InstancedStructContainer.Num() == 0)
187 Вызывает UTEST_TRUE(TEXT("TestContainerObject2.InstancedStructContainer struct"), TestContainerObject2->Container.InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
188 Вызывает UTEST_TRUE(TEXT("TestContainerObject2.Container.InstancedStructContainer struct"), TestContainerObject2->InstancedStructContainer.Num() == 0)
190 Вызывает UTEST_TRUE(TEXT("TestBagObject1.InstancedPropertyBag struct"), TestBagObject1->InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
191 Вызывает UTEST_TRUE(TEXT("TestBagObject1.Container.InstancedPropertyBag struct"), TestBagObject1->Container.InstancedPropertyBag.GetValue().GetScriptStruct() == nullptr)
192 Вызывает UTEST_TRUE(TEXT("TestBagObject2.InstancedPropertyBag struct"), TestBagObject2->Container.InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
193 Вызывает UTEST_TRUE(TEXT("TestBagObject2.Container.InstancedPropertyBag struct"), TestBagObject2->InstancedPropertyBag.GetValue().GetScriptStruct() == nullptr)
195 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject1->InstancedStruct.GetMemory()).Get(0))
196 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1 B Value"), !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject1->Container.InstancedStruct.GetMemory()).IsSet())
197 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2 B Value"), !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject2->InstancedStruct.GetMemory()).IsSet())
198 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestInstancedObject2->Container.InstancedStruct.GetMemory()).Get(0))
200 Вызывает UTEST_TRUE(TEXT("TestContainerObject1 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestContainerObject1->InstancedStructContainer[0].GetMemory()).Get(0))
201 Вызывает UTEST_TRUE(TEXT("TestContainerObject2 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, TestContainerObject2->Container.InstancedStructContainer[0].GetMemory()).Get(0))
203 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestInstancedObject1->InstancedStruct.GetMemory()).Get(0))
204 Вызывает UTEST_TRUE(TEXT("TestInstancedObject1 C Value"), !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestInstancedObject1->Container.InstancedStruct.GetMemory()).IsSet())
205 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2 C Value"), !TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestInstancedObject2->InstancedStruct.GetMemory()).IsSet())
206 Вызывает UTEST_TRUE(TEXT("TestInstancedObject2 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestInstancedObject2->Container.InstancedStruct.GetMemory()).Get(0))
208 Вызывает UTEST_TRUE(TEXT("TestContainerObject1 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestContainerObject1->InstancedStructContainer[0].GetMemory()).Get(0))
209 Вызывает UTEST_TRUE(TEXT("TestContainerObject2 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, TestContainerObject2->Container.InstancedStructContainer[0].GetMemory()).Get(0))
211 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestBagObject1->InstancedPropertyBag.GetValueStruct("MyStruct1");
212 Вызывает UTEST_TRUE(TEXT("Bag1Result1"), BagResult1.HasValue())
213 Вызывает UTEST_TRUE(TEXT("BagResult1 struct"), BagResult1.GetValue().GetScriptStruct() == UserDefinedStruct)
214 Вызывает UTEST_TRUE(TEXT("Bag1Result1 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, BagResult1.GetValue().GetMemory()).Get(0))
215 Вызывает UTEST_TRUE(TEXT("Bag1Result1 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, BagResult1.GetValue().GetMemory()).Get(0))
216 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestBagObject2->Container.InstancedPropertyBag.GetValueStruct("MyStruct2");
217 Вызывает UTEST_TRUE(TEXT("Bag1Result2"), BagResult2.HasValue())
218 Вызывает UTEST_TRUE(TEXT("BagResult2 struct"), BagResult2.GetValue().GetScriptStruct() == UserDefinedStruct)
219 Вызывает UTEST_TRUE(TEXT("Bag1Result2 B Value"), 22 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, BName, BagResult2.GetValue().GetMemory()).Get(0))
220 Вызывает UTEST_TRUE(TEXT("Bag1Result2 C Value"), 3 == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, CName, BagResult2.GetValue().GetMemory()).Get(0))
224 Возвращает true
```

<a id="sym-1106587"></a>

## UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 230 · function

```
bool UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest(const FString & Parameters)
```

AST · строки 230–354

```
232 Объявляет — static const FName AName("A");
233 Объявляет — static const FName BName("B");
234 Объявляет — static const FName CName("C");
236 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> UDSContainer(NewObject<UTestObjectThatContainsStruct>());
239 Объявляет — FInstancedPropertyBag BagA;
240 Вызывает BagA.AddProperties({ { AName, EPropertyBagPropertyType::Int32 }, { BName, EPropertyBagPropertyType::Int32 }, { CName, EPropertyBagPropertyType::Int32 }, })
245 Вызывает BagA.SetValueInt32(AName, 1)
246 Вызывает BagA.SetValueInt32(BName, 2)
247 Вызывает BagA.SetValueInt32(CName, 3)
249 Объявляет — UUserDefinedStruct* UserDefinedStruct = nullptr;
251 Объявляет — UE::StructUtils::FCreateUserDefinedStructArgs Args;
252 Записывает в Args.bAddPropertyIDToPropertyName значение true
253 Записывает в Args.bIsBlueprintType значение false
254 Объявляет — TValueOrError<UUserDefinedStruct*, void> Result = UE::StructUtils::CreateUserDefinedStructFromDescs(UDSContainer.Get(), BagA, "UDS", Args);
256 Вызывает UTEST_TRUE("UUserDefinedStruct created", Result.HasValue())
257 Записывает в UserDefinedStruct значение Result.GetValue()
258 Вызывает UTEST_TRUE("UUserDefinedStruct valid", UserDefinedStruct != nullptr)
262 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestInstancedObject(NewObject<UTestObjectThatContainsStruct>());
263 Записывает в TestInstancedObject->InstancedStruct значение UserDefinedStruct
264 Записывает в TestInstancedObject->Container.InstancedStruct значение UserDefinedStruct
265 Вызывает TestInstancedObject->InstancedStructContainer.InsertAt(0, TArrayView<FInstancedStruct>(&TestInstancedObject->InstancedStruct, 1))
266 Вызывает TestInstancedObject->Container.InstancedStructContainer.InsertAt(0, TArrayView<FInstancedStruct>(&TestInstancedObject->InstancedStruct, 1))
267 Вызывает TestInstancedObject->InstancedPropertyBag.AddProperties({{"MyStruct1", EPropertyBagPropertyType::Struct, UserDefinedStruct}})
268 Вызывает TestInstancedObject->Container.InstancedPropertyBag.AddProperties({ {"MyStruct2", EPropertyBagPropertyType::Struct, UserDefinedStruct} })
270 Объявляет — auto TestStruct = [this, TestInstancedObject, UserDefinedStruct]() { UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TestInstancedObject->InstancedStruct.GetScriptStruct() == UserDefinedStruct); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), TestInstancedObject->Container.InstancedStruct.GetScriptStruct() == UserDefinedStruct); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TestInstancedObject->InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer struct"), TestInstancedObject->Container.InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct); UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), TestInstancedObject->InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), TestInstancedObject->Container.InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct); TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1"); UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), BagResult1.HasValue()); UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag.GetStruct"), BagResult1.GetValue().GetScriptStruct() == UserDefinedStruct); TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2"); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), BagResult2.HasValue()); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag.GetStruct"), BagResult2.GetValue().GetScriptStruct() == UserDefinedStruct); return true; };
289 Объявляет — auto TestValue = [this, TestInstancedObject, UserDefinedStruct](FName PropertyName, int32 Value) { UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMemory()).Get(0)); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStruct.GetMemory()).Get(0)); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory()).Get(0)); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStructContainer[0].GetMemory()).Get(0)); TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1"); UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult1.GetValue().GetMemory()).Get(0)); TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2"); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult2.GetValue().GetMemory()).Get(0)); return true; };
304 Объявляет — auto SetValue = [this, TestInstancedObject, UserDefinedStruct](FName PropertyName, int32 Value) { UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMutableMemory(), Value)); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStruct.GetMutableMemory(), Value)); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory(), Value)); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer struct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStructContainer[0].GetMemory(), Value)); TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1"); UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult1.GetValue().GetMemory(), Value)); TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2"); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult2.GetValue().GetMemory(), Value)); return true; };
319 Вызывает UTEST_TRUE(TEXT("Initial Test Struct"), TestStruct())
320 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(AName, 1))
321 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(BName, 2))
322 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(CName, 3))
325 Вызывает BagA.SetValueInt32(BName, -2)
326 Объявляет — const TValueOrError<bool, void> ModifyResult = UE::StructUtils::UpdateUserDefinedStructFromDescs(UserDefinedStruct, BagA);
327 Вызывает UTEST_TRUE("UUserDefinedStruct modified", ModifyResult.HasValue() && ModifyResult.GetValue())
330 Вызывает UTEST_TRUE(TEXT("Initial Test Struct"), TestStruct())
331 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(AName, 1))
332 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(BName, -2))
333 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(CName, 3))
337 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), SetValue(CName, 33))
338 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(CName, 33))
343 Вызывает BagA.SetValueInt32(CName, -3)
344 Объявляет — const TValueOrError<bool, void> ModifyResult = UE::StructUtils::UpdateUserDefinedStructFromDescs(UserDefinedStruct, BagA);
345 Вызывает UTEST_TRUE("UUserDefinedStruct modified", ModifyResult.HasValue() && ModifyResult.GetValue())
348 Вызывает UTEST_TRUE(TEXT("Initial Test Struct"), TestStruct())
349 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(AName, 1))
350 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(BName, -2))
351 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(CName, 33))
353 Возвращает true
```

<a id="sym-1106588"></a>

## UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0102

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 271 · function

```
UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0102()
```

Лямбда AST · строки 271–287

```
270 Захват лямбды — [this, TestInstancedObject, UserDefinedStruct]
272 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TestInstancedObject->InstancedStruct.GetScriptStruct() == UserDefinedStruct)
273 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), TestInstancedObject->Container.InstancedStruct.GetScriptStruct() == UserDefinedStruct)
274 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TestInstancedObject->InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
275 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer struct"), TestInstancedObject->Container.InstancedStructContainer[0].GetScriptStruct() == UserDefinedStruct)
276 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), TestInstancedObject->InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
277 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), TestInstancedObject->Container.InstancedPropertyBag.GetValue().GetScriptStruct() != UserDefinedStruct)
279 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1");
280 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), BagResult1.HasValue())
281 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag.GetStruct"), BagResult1.GetValue().GetScriptStruct() == UserDefinedStruct)
282 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2");
283 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), BagResult2.HasValue())
284 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag.GetStruct"), BagResult2.GetValue().GetScriptStruct() == UserDefinedStruct)
286 Возвращает true
```

<a id="sym-1106589"></a>

## UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0202

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 290 · function

```
UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0202(FName PropertyName, int32 Value)
```

Лямбда AST · строки 290–302

```
289 Захват лямбды — [this, TestInstancedObject, UserDefinedStruct]
291 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMemory()).Get(0))
292 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStruct.GetMemory()).Get(0))
293 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory()).Get(0))
294 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStructContainer[0].GetMemory()).Get(0))
296 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1");
297 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult1.GetValue().GetMemory()).Get(0))
298 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2");
299 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), Value == TryGetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult2.GetValue().GetMemory()).Get(0))
301 Возвращает true
```

<a id="sym-1106590"></a>

## UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0302

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 305 · function

```
UE::StructUtils::Private::FTest_UserDefinedStructReinstancerDefaultValues::RunTest::__anonc7a3395a0302(FName PropertyName, int32 Value)
```

Лямбда AST · строки 305–317

```
304 Захват лямбды — [this, TestInstancedObject, UserDefinedStruct]
306 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMutableMemory(), Value))
307 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStruct.GetMutableMemory(), Value))
308 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory(), Value))
309 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStructContainer struct"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, TestInstancedObject->Container.InstancedStructContainer[0].GetMemory(), Value))
311 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult1 = TestInstancedObject->InstancedPropertyBag.GetValueStruct("MyStruct1");
312 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedPropertyBag"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult1.GetValue().GetMemory(), Value))
313 Объявляет — TValueOrError<FStructView, EPropertyBagResult> BagResult2 = TestInstancedObject->Container.InstancedPropertyBag.GetValueStruct("MyStruct2");
314 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedPropertyBag"), TrySetUDSPropertyValue_InContainer<int32>(UserDefinedStruct, PropertyName, BagResult2.GetValue().GetMemory(), Value))
316 Возвращает true
```

<a id="sym-1106591"></a>

## UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 360 · function

```
bool UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest(const FString & Parameters)
```

AST · строки 360–520

```
362 Объявляет — static const FName AName("A");
363 Объявляет — static const FName BName("B");
364 Объявляет — static const FName CName("C");
365 Объявляет — static const FName DName("D");
367 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> UDSContainer(NewObject<UTestObjectThatContainsStruct>());
369 Объявляет — FInstancedPropertyBag BagA;
370 Вызывает BagA.AddProperties({ { CName, EPropertyBagPropertyType::Int32 } })
371 Вызывает BagA.SetValueInt32(CName, 3)
374 Объявляет — UUserDefinedStruct* UserDefinedStruct = nullptr;
376 Объявляет — UE::StructUtils::FCreateUserDefinedStructArgs Args;
377 Записывает в Args.bAddPropertyIDToPropertyName значение true
378 Записывает в Args.bIsBlueprintType значение false
379 Объявляет — TValueOrError<UUserDefinedStruct*, void> Result = UE::StructUtils::CreateUserDefinedStructFromDescs(UDSContainer.Get(), BagA, "UDS", Args);
381 Вызывает UTEST_TRUE("UUserDefinedStruct created", Result.HasValue())
382 Записывает в UserDefinedStruct значение Result.GetValue()
383 Вызывает UTEST_TRUE("UUserDefinedStruct valid", UserDefinedStruct != nullptr)
387 Объявляет — FInstancedPropertyBag BagB;
388 Вызывает BagB.AddProperties({ { AName, EPropertyBagPropertyType::Int32 }, { BName, EPropertyBagPropertyType::Int32 }, {"MyStruct", EPropertyBagPropertyType::Struct, UserDefinedStruct} })
393 Вызывает BagB.SetValueInt32(AName, 1)
394 Вызывает BagB.SetValueInt32(BName, 2)
397 Объявляет — TStrongObjectPtr<UTestObjectThatContainsStruct> TestInstancedObject(NewObject<UTestObjectThatContainsStruct>());
398 Записывает в TestInstancedObject->InstancedStruct значение BagB.GetValue()
399 Объявляет — FConstStructView BagBValue = BagB.GetValue();
400 Вызывает TestInstancedObject->InstancedStructContainer.InsertAt(0, TArrayView<FConstStructView>(&BagBValue, 1))
402 Объявляет — auto TestStruct = [this, TestInstancedObject](TNotNull<const UScriptStruct*> ScriptStruct, TNotNull<const UScriptStruct*> MyStruct) { UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TestInstancedObject->InstancedStruct.GetScriptStruct() == ScriptStruct); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TestInstancedObject->InstancedStructContainer[0].GetScriptStruct() == ScriptStruct); const FProperty* Property = ScriptStruct->FindPropertyByName("MyStruct"); UTEST_TRUE(TEXT("Property"), Property != nullptr); const FStructProperty* StructProperty = CastField<const FStructProperty>(Property); UTEST_TRUE(TEXT("StructProperty"), StructProperty != nullptr); if (StructProperty == nullptr) // C6011 { return false; } UTEST_TRUE(TEXT("StructProperty == MyStruct"), MyStruct == StructProperty->Struct); return true; };
418 Объявляет — auto TestValue = [this, TestInstancedObject](FName PropertyName, int32 Value) { const UScriptStruct* ScriptStruct = TestInstancedObject->InstancedStruct.GetScriptStruct(); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == TryGetPropertyValue_InContainer<int32>(ScriptStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMemory()).Get(0)); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == TryGetPropertyValue_InContainer<int32>(ScriptStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory()).Get(0)); return true; };
426 Объявляет — auto TestPropertyCDValue = [this, TestInstancedObject](int32 Value, int32 Index) { const UScriptStruct* ScriptStruct = TestInstancedObject->InstancedStruct.GetScriptStruct(); const FStructProperty* StructProperty = CastField<const FStructProperty>(ScriptStruct->FindPropertyByName("MyStruct")); if (StructProperty == nullptr) // C6011 { return false; } // The struct is 2 integers (C and D). void* StructData = FMemory::Malloc(StructProperty->Struct->GetStructureSize()); StructProperty->Struct->InitializeStruct(StructData); StructProperty->GetValue_InContainer(TestInstancedObject->InstancedStruct.GetMemory(), StructData); int32 CStructValue1 = reinterpret_cast<int32*>(StructData)[Index]; StructProperty->GetValue_InContainer(TestInstancedObject->InstancedStructContainer[0].GetMemory(), StructData); int32 CStructValue2 = reinterpret_cast<int32*>(StructData)[Index]; StructProperty->Struct->DestroyStruct(StructData); FMemory::Free(StructData); UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == CStructValue1); UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == CStructValue2); return true; };
453 Вызывает UTEST_TRUE(TEXT("Initial Test Struct"), TestStruct(BagB.GetValue().GetScriptStruct(), UserDefinedStruct))
454 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(AName, 1))
455 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestValue(BName, 2))
456 Вызывает UTEST_TRUE(TEXT("Initial Test Values"), TestPropertyCDValue(3, 0))
462 Вызывает UTEST_TRUE(TEXT("Assign"), EPropertyBagResult::Success == BagA.SetValueInt32(CName, -3))
463 Вызывает BagA.AddProperties({ { DName, EPropertyBagPropertyType::Int32 } })
464 Вызывает UTEST_TRUE(TEXT("Assign"), EPropertyBagResult::Success == BagA.SetValueInt32(DName, 4))
465 Объявляет — const TValueOrError<bool, void> ModifyResult = UE::StructUtils::UpdateUserDefinedStructFromDescs(UserDefinedStruct, BagA);
466 Вызывает UTEST_TRUE(TEXT("UUserDefinedStruct modified"), ModifyResult.HasValue() && ModifyResult.GetValue())
469 Объявляет — const UScriptStruct* OldBagBStruct = BagB.GetValue().GetScriptStruct();
470 Вызывает UTEST_TRUE(TEXT("Modified Test Struct A"), OldBagBStruct->FindPropertyByName(AName) != nullptr)
471 Вызывает UTEST_TRUE(TEXT("Modified Test Struct B"), OldBagBStruct->FindPropertyByName(BName) != nullptr)
472 Объявляет — const FProperty* MyStructProperty = OldBagBStruct->FindPropertyByName("MyStruct");
473 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructProperty != nullptr)
474 Объявляет — const FStructProperty* MyStructStructProperty = CastField<const FStructProperty>(MyStructProperty);
475 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructStructProperty != nullptr)
476 Если (MyStructStructProperty == nullptr)
478   Возвращает false
480 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructStructProperty->Struct != nullptr)
481 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Newer"), (MyStructStructProperty->Struct->StructFlags & STRUCT_NewerVersionExists) != 0)
485 Объявляет — const UScriptStruct* NewBagBStruct = TestInstancedObject->InstancedStruct.GetScriptStruct();
486 Вызывает UTEST_TRUE(TEXT("Modified Test Struct A"), NewBagBStruct->FindPropertyByName(AName) != nullptr)
487 Вызывает UTEST_TRUE(TEXT("Modified Test Struct B"), NewBagBStruct->FindPropertyByName(BName) != nullptr)
488 Объявляет — const FProperty* MyStructProperty = NewBagBStruct->FindPropertyByName("MyStruct");
489 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructProperty != nullptr)
490 Объявляет — const FStructProperty* MyStructStructProperty = CastField<const FStructProperty>(MyStructProperty);
491 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructStructProperty != nullptr)
492 Если (MyStructStructProperty == nullptr)
494   Возвращает false
496 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Struct"), MyStructStructProperty->Struct != nullptr)
497 Вызывает UTEST_TRUE(TEXT("Modified Test Struct Newer"), (MyStructStructProperty->Struct->StructFlags & STRUCT_NewerVersionExists) == 0)
499 Объявляет — const UUserDefinedStruct* NewUDS = Cast<UUserDefinedStruct>(MyStructStructProperty->Struct);
500 Вызывает UTEST_TRUE(TEXT("Modified is UDS"), NewUDS != nullptr)
501 Если (NewUDS == nullptr)
503   Возвращает false
505 Объявляет — const UUserDefinedStructEditorData* EditorData = Cast<UUserDefinedStructEditorData>(NewUDS->EditorData);
506 Вызывает UTEST_TRUE(TEXT("Modified is UDS editor data"), EditorData != nullptr)
507 Если (EditorData == nullptr)
509   Возвращает false
511 Вызывает UTEST_TRUE(TEXT("Modified Find Struct C"), EditorData->FindProperty(NewUDS, CName) != nullptr)
512 Вызывает UTEST_TRUE(TEXT("Modified Find Struct D"), EditorData->FindProperty(NewUDS, DName) != nullptr)
513 Вызывает UTEST_TRUE(TEXT("Modified Test Values"), TestValue(AName, 1))
514 Вызывает UTEST_TRUE(TEXT("Modified Test Values"), TestValue(BName, 2))
515 Вызывает UTEST_TRUE(TEXT("Modified Test Values"), TestPropertyCDValue(-3, 0))
516 Вызывает UTEST_TRUE(TEXT("Modified Test Values"), TestPropertyCDValue(4, 1))
519 Возвращает true
```

<a id="sym-1106592"></a>

## UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0402

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 403 · function

```
UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0402(TNotNull<const UScriptStruct*> ScriptStruct, TNotNull<const UScriptStruct*> MyStruct)
```

Лямбда AST · строки 403–416

```
402 Захват лямбды — [this, TestInstancedObject]
404 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), TestInstancedObject->InstancedStruct.GetScriptStruct() == ScriptStruct)
405 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStructContainer"), TestInstancedObject->InstancedStructContainer[0].GetScriptStruct() == ScriptStruct)
406 Объявляет — const FProperty* Property = ScriptStruct->FindPropertyByName("MyStruct");
407 Вызывает UTEST_TRUE(TEXT("Property"), Property != nullptr)
408 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(Property);
409 Вызывает UTEST_TRUE(TEXT("StructProperty"), StructProperty != nullptr)
410 Если (StructProperty == nullptr)
412   Возвращает false
414 Вызывает UTEST_TRUE(TEXT("StructProperty == MyStruct"), MyStruct == StructProperty->Struct)
415 Возвращает true
```

<a id="sym-1106593"></a>

## UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0502

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 419 · function

```
UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0502(FName PropertyName, int32 Value)
```

Лямбда AST · строки 419–424

```
418 Захват лямбды — [this, TestInstancedObject]
420 Объявляет — const UScriptStruct* ScriptStruct = TestInstancedObject->InstancedStruct.GetScriptStruct();
421 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == TryGetPropertyValue_InContainer<int32>(ScriptStruct, PropertyName, TestInstancedObject->InstancedStruct.GetMemory()).Get(0))
422 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == TryGetPropertyValue_InContainer<int32>(ScriptStruct, PropertyName, TestInstancedObject->InstancedStructContainer[0].GetMemory()).Get(0))
423 Возвращает true
```

<a id="sym-1106594"></a>

## UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0602

Source/Editor/StructUtilsEditor/Private/Tests/StructReinstancerTests.cpp, строка 427 · function

```
UE::StructUtils::Private::FTest_PropertyBagReinstancer::RunTest::__anonc7a3395a0602(int32 Value, int32 Index)
```

Лямбда AST · строки 427–451

```
426 Захват лямбды — [this, TestInstancedObject]
428 Объявляет — const UScriptStruct* ScriptStruct = TestInstancedObject->InstancedStruct.GetScriptStruct();
429 Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(ScriptStruct->FindPropertyByName("MyStruct"));
430 Если (StructProperty == nullptr)
432   Возвращает false
436 Объявляет — void* StructData = FMemory::Malloc(StructProperty->Struct->GetStructureSize());
437 Вызывает StructProperty->Struct->InitializeStruct(StructData)
439 Вызывает StructProperty->GetValue_InContainer(TestInstancedObject->InstancedStruct.GetMemory(), StructData)
440 Объявляет — int32 CStructValue1 = reinterpret_cast<int32*>(StructData)[Index];
441 Вызывает StructProperty->GetValue_InContainer(TestInstancedObject->InstancedStructContainer[0].GetMemory(), StructData)
442 Объявляет — int32 CStructValue2 = reinterpret_cast<int32*>(StructData)[Index];
444 Вызывает StructProperty->Struct->DestroyStruct(StructData)
445 Вызывает FMemory::Free(StructData)
447 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.InstancedStruct"), Value == CStructValue1)
448 Вызывает UTEST_TRUE(TEXT("TestInstancedObject.Container.InstancedStruct"), Value == CStructValue2)
450 Возвращает true
```

<a id="sym-1106595"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPropertyBagHierarchyModified)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyBagHierarchyModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1106596"></a>

## FPropertyBagPropertyMetadata_Base::~FPropertyBagPropertyMetadata_Base

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 55 · prototype

```
FPropertyBagPropertyMetadata_Base::~FPropertyBagPropertyMetadata_Base()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106597"></a>

## FPropertyBagPropertyMetadata_Base::PostEditChange

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 57 · function

```
void FPropertyBagPropertyMetadata_Base::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FPropertyBagHierarchyPropertyViewModel> PropertyViewModel)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1106598"></a>

## FPropertyBagPropertyMetadata_Common::PostEditChange

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 73 · prototype

```
void FPropertyBagPropertyMetadata_Common::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FPropertyBagHierarchyPropertyViewModel> PropertyViewModel)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106376)

<a id="sym-1106599"></a>

## FPropertyBagPropertyMetadata_Numeric::PostEditChange

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 117 · prototype

```
void FPropertyBagPropertyMetadata_Numeric::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,TSharedPtr<FPropertyBagHierarchyPropertyViewModel> PropertyViewModel)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106379)

<a id="sym-1106600"></a>

## UPropertyBagHierarchyProperty::Initialize

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 126 · prototype

```
void UPropertyBagHierarchyProperty::Initialize(const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106384)

<a id="sym-1106601"></a>

## UPropertyBagHierarchyProperty::GetArchetype

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 128 · prototype

```
UPropertyBagHierarchyProperty * UPropertyBagHierarchyProperty::GetArchetype() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106385)

<a id="sym-1106602"></a>

## UPropertyBagHierarchyProperty::ConstructIdentity

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 130 · prototype

```
FHierarchyElementIdentity UPropertyBagHierarchyProperty::ConstructIdentity(const FPropertyBagPropertyDesc & PropertyDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106386)

<a id="sym-1106603"></a>

## UPropertyBagHierarchyProperty::GetPropertyId

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 132 · prototype

```
FGuid UPropertyBagHierarchyProperty::GetPropertyId() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106387)

<a id="sym-1106604"></a>

## UPropertyBagHierarchyProperty::FindOrAddPropertyMetaData

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 134 · prototype

```
FInstancedStruct * UPropertyBagHierarchyProperty::FindOrAddPropertyMetaData(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106388)

<a id="sym-1106605"></a>

## UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 136 · prototype

```
bool UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106389)

<a id="sym-1106606"></a>

## UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 139 · function

```
bool UPropertyBagHierarchyProperty::ContainsPropertyMetaDataOfType()
```

AST · строки 139–143

```
141 Операция — static_assert(TIsDerivedFrom<T, FPropertyBagPropertyMetadata_Base>::IsDerived, "MetaData must be of type FPropertyBagPropertyMetadata_Base!");
142 Возвращает ContainsPropertyMetaDataOfType(T::StaticStruct)
```

<a id="sym-1106607"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 145 · prototype

```
const FInstancedStruct * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106391)

<a id="sym-1106608"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 147 · prototype

```
FInstancedStruct * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable(const UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106393)

<a id="sym-1106609"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 150 · function

```
const T * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfType() const
```

AST · строки 150–160

```
152 Операция — static_assert(TIsDerivedFrom<T, FPropertyBagPropertyMetadata_Base>::IsDerived, "MetaData must be of type FPropertyBagPropertyMetadata_Base!");
154 Если (const FInstancedStruct* Result = FindPropertyMetaDataOfType(T::StaticStruct()))
156   Возвращает Result->GetPtr<T>()
159 Возвращает nullptr
```

<a id="sym-1106610"></a>

## UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 163 · function

```
T * UPropertyBagHierarchyProperty::FindPropertyMetaDataOfTypeMutable()
```

AST · строки 163–173

```
165 Операция — static_assert(TIsDerivedFrom<T, FPropertyBagPropertyMetadata_Base>::IsDerived, "MetaData must be of type FPropertyBagPropertyMetadata_Base!");
167 Если (FInstancedStruct* Result = FindPropertyMetaDataOfTypeMutable(T::StaticStruct()))
169   Возвращает Result->GetMutablePtr<T>()
172 Возвращает nullptr
```

<a id="sym-1106611"></a>

## FPropertyBagHierarchyPropertyViewModel::FPropertyBagHierarchyPropertyViewModel

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 182 · prototype

```
FPropertyBagHierarchyPropertyViewModel::FPropertyBagHierarchyPropertyViewModel(UPropertyBagHierarchyProperty * InProperty,TSharedRef<FHierarchyElementViewModel> InParent,TWeakObjectPtr<UDataHierarchyViewModelBase> InHierarchyViewModel)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106395)

<a id="sym-1106612"></a>

## FPropertyBagHierarchyPropertyViewModel::UpdateMetaData

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 184 · prototype

```
void FPropertyBagHierarchyPropertyViewModel::UpdateMetaData()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106396)

<a id="sym-1106613"></a>

## FPropertyBagHierarchyPropertyViewModel::GetPropertyDesc

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 186 · prototype

```
const FPropertyBagPropertyDesc * FPropertyBagHierarchyPropertyViewModel::GetPropertyDesc() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106401)

<a id="sym-1106614"></a>

## FPropertyBagHierarchyPropertyViewModel::PostEditChange

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 188 · prototype

```
void FPropertyBagHierarchyPropertyViewModel::PostEditChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106402)

<a id="sym-1106615"></a>

## FPropertyBagHierarchyPropertyViewModel::RepresentsExternalData

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 189 · function

```
bool FPropertyBagHierarchyPropertyViewModel::RepresentsExternalData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 189–189

```
189 Возвращает true
```

<a id="sym-1106616"></a>

## FPropertyBagHierarchyPropertyViewModel::DoesExternalDataStillExist

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 190 · prototype

```
bool FPropertyBagHierarchyPropertyViewModel::DoesExternalDataStillExist(const UHierarchyDataRefreshContext * Context) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106399)

<a id="sym-1106617"></a>

## FPropertyBagHierarchyPropertyViewModel::SyncViewModelsToDataInternal

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 191 · prototype

```
void FPropertyBagHierarchyPropertyViewModel::SyncViewModelsToDataInternal()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106400)

<a id="sym-1106618"></a>

## FPropertyBagHierarchyPropertyViewModel::CanDeleteInternal

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 195 · function

```
bool FPropertyBagHierarchyPropertyViewModel::CanDeleteInternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-1106619"></a>

## FPropertyBagHierarchyPropertyViewModel::ToString

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 198 · prototype

```
FString FPropertyBagHierarchyPropertyViewModel::ToString() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106404)

<a id="sym-1106620"></a>

## UPropertyBagHierarchyViewModel::Initialize

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 220 · prototype

```
void UPropertyBagHierarchyViewModel::Initialize(UObject * InOwningObject,TSharedRef<FPropertyPath> InPropertyPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106405)

Комментарий исходника

```
Initializes the hierarchy view model. Internally creates a PropertyRowGenerator to generate a stable property handle
that survives details panel refreshes. The property handle is used by ApplyChangesToSinglePropertyDesc to notify
pre/post change when editing property metadata (tooltips, clamp values, etc.) via the hierarchy editor.

Note: PropertyUtilities must be set separately via SetPropertyUtilities() after Initialize returns.
This is because Initialize triggers a PropertyRowGenerator layout rebuild which re-enters AcquireHierarchyViewModel,
and setting utilities during that reentrancy would overwrite them with the generator's internal utilities.

@param InOwningObject The UObject that owns the property bag (e.g. the Blueprint CDO or actor). Used to populate the PropertyRowGenerator.
@param InPropertyPath Path to the FInstancedPropertyBag property within the owning object. Used to locate the property bag handle in the generated property tree.
```

<a id="sym-1106621"></a>

## UPropertyBagHierarchyViewModel::BeginDestroy

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 222 · prototype

```
void UPropertyBagHierarchyViewModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106406)

<a id="sym-1106622"></a>

## UPropertyBagHierarchyViewModel::RegeneratePropertyBagHandle

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 224 · prototype

```
void UPropertyBagHierarchyViewModel::RegeneratePropertyBagHandle()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106407)

<a id="sym-1106623"></a>

## UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 226 · prototype

```
void UPropertyBagHierarchyViewModel::AddMissingPropertiesToRoot(bool bSendNotification=false)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106424)

<a id="sym-1106624"></a>

## UPropertyBagHierarchyViewModel::GetPropertyDescForProperty

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 228 · prototype

```
const FPropertyBagPropertyDesc * UPropertyBagHierarchyViewModel::GetPropertyDescForProperty(FGuid PropertyId) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106408)

<a id="sym-1106625"></a>

## UPropertyBagHierarchyViewModel::GetPropertyDescs

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 229 · prototype

```
TConstArrayView<FPropertyBagPropertyDesc> UPropertyBagHierarchyViewModel::GetPropertyDescs() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106409)

<a id="sym-1106626"></a>

## UPropertyBagHierarchyViewModel::GetPropertyBagHandle

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 231 · function

```
TSharedPtr<IPropertyHandle> UPropertyBagHierarchyViewModel::GetPropertyBagHandle() const
```

AST · строки 231–231

```
231 Возвращает GeneratedPropertyBagHandle
```

<a id="sym-1106627"></a>

## UPropertyBagHierarchyViewModel::GetPropertyUtilities

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 232 · function

```
TSharedPtr<IPropertyUtilities> UPropertyBagHierarchyViewModel::GetPropertyUtilities() const
```

AST · строки 232–232

```
232 Возвращает PropertyUtilities.IsValid() ? PropertyUtilities.Pin() : nullptr
```

<a id="sym-1106628"></a>

## UPropertyBagHierarchyViewModel::GetCurrentPropertyPath

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 233 · function

```
TSharedRef<FPropertyPath> UPropertyBagHierarchyViewModel::GetCurrentPropertyPath() const
```

Возвращает результат PropertyPathToPropertyBag.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает PropertyPathToPropertyBag.ToSharedRef()
```

<a id="sym-1106629"></a>

## UPropertyBagHierarchyViewModel::SetPropertyUtilities

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 236 · prototype

```
void UPropertyBagHierarchyViewModel::SetPropertyUtilities(TSharedRef<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106410)

Комментарий исходника

```
Updates the property utilities reference. Call when a new details panel instance provides fresh utilities.
```

<a id="sym-1106630"></a>

## UPropertyBagHierarchyViewModel::RebuildDetails

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 238 · prototype

```
void UPropertyBagHierarchyViewModel::RebuildDetails() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106411)

<a id="sym-1106631"></a>

## UPropertyBagHierarchyViewModel::GetHierarchyRoot

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 240 · prototype

```
UHierarchyRoot * UPropertyBagHierarchyViewModel::GetHierarchyRoot() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106415)

<a id="sym-1106632"></a>

## UPropertyBagHierarchyViewModel::Tick

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 243 · prototype

```
void UPropertyBagHierarchyViewModel::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106412)

<a id="sym-1106633"></a>

## UPropertyBagHierarchyViewModel::IsTickable

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 244 · prototype

```
bool UPropertyBagHierarchyViewModel::IsTickable() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106413)

<a id="sym-1106634"></a>

## UPropertyBagHierarchyViewModel::GetStatId

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 245 · prototype

```
TStatId UPropertyBagHierarchyViewModel::GetStatId() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106414)

<a id="sym-1106635"></a>

## UPropertyBagHierarchyViewModel::OnHierarchyChanged

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 247 · prototype

```
void UPropertyBagHierarchyViewModel::OnHierarchyChanged(const TInstancedStruct<FHierarchyChangedPayload> & Payload)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106416)

<a id="sym-1106636"></a>

## UPropertyBagHierarchyViewModel::GetCategoryDataClass

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 248 · prototype

```
TSubclassOf<UHierarchyCategory> UPropertyBagHierarchyViewModel::GetCategoryDataClass() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106418)

<a id="sym-1106637"></a>

## UPropertyBagHierarchyViewModel::GetSectionDataClass

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 249 · prototype

```
TSubclassOf<UHierarchySection> UPropertyBagHierarchyViewModel::GetSectionDataClass() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106419)

<a id="sym-1106638"></a>

## UPropertyBagHierarchyViewModel::CreateCustomViewModelForElement

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 250 · prototype

```
TSharedPtr<FHierarchyElementViewModel> UPropertyBagHierarchyViewModel::CreateCustomViewModelForElement(UHierarchyElement * Element,TSharedPtr<FHierarchyElementViewModel> Parent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106420)

<a id="sym-1106639"></a>

## UPropertyBagHierarchyViewModel::SupportsSourcePanel

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 252 · function

```
bool UPropertyBagHierarchyViewModel::SupportsSourcePanel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 252–252

```
252 Возвращает false
```

<a id="sym-1106640"></a>

## UPropertyBagHierarchyViewModel::GetHierarchySelectionMode

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 253 · function

```
ESelectionMode::Type UPropertyBagHierarchyViewModel::GetHierarchySelectionMode() const
```

AST · строки 253–253

```
253 Возвращает ESelectionMode::Multi
```

<a id="sym-1106641"></a>

## UPropertyBagHierarchyViewModel::PostUndo

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 254 · prototype

```
void UPropertyBagHierarchyViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106421)

<a id="sym-1106642"></a>

## UPropertyBagHierarchyViewModel::PostRedo

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 255 · prototype

```
void UPropertyBagHierarchyViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106422)

<a id="sym-1106643"></a>

## UPropertyBagHierarchyViewModel::GetPropertyBag

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 257 · prototype

```
const FInstancedPropertyBag * UPropertyBagHierarchyViewModel::GetPropertyBag() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106423)

<a id="sym-1106644"></a>

## UPropertyBagHierarchyViewModel::FindPropertyHandleRecursive

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 259 · prototype

```
bool UPropertyBagHierarchyViewModel::FindPropertyHandleRecursive(const TSharedPtr<IPropertyHandle> & PropertyHandle,TSharedRef<FPropertyPath> PropertyPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106426)

<a id="sym-1106645"></a>

## UPropertyBagHierarchyViewModel::FindTreeNodeRecursive

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 260 · prototype

```
TSharedPtr<IDetailTreeNode> UPropertyBagHierarchyViewModel::FindTreeNodeRecursive(const TSharedRef<IDetailTreeNode> & RootNode,TSharedRef<FPropertyPath> PropertyPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106427)

<a id="sym-1106646"></a>

## UPropertyBagHierarchyViewModel::FindNode

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 261 · prototype

```
TSharedPtr<IDetailTreeNode> UPropertyBagHierarchyViewModel::FindNode(const TArray<TSharedRef<IDetailTreeNode>> & RootNodes,TSharedRef<FPropertyPath> PropertyPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106428)

<a id="sym-1106647"></a>

## FPropertyBagHierarchyScriptRootViewModel::FPropertyBagHierarchyScriptRootViewModel

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 279 · function

```
FPropertyBagHierarchyScriptRootViewModel::FPropertyBagHierarchyScriptRootViewModel(UHierarchyRoot * Root,TWeakObjectPtr<UPropertyBagHierarchyViewModel> ViewModel,bool bInIsForHierarchy)
```

AST · строки 279–281

```
280 Инициализирует — : FHierarchyRootViewModel(Root, ViewModel, bInIsForHierarchy)
281 Пустое тело функции.
```

<a id="sym-1106648"></a>

## FPropertyBagHierarchyScriptRootViewModel::PostEditHierarchyStructure

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 283 · prototype

```
void FPropertyBagHierarchyScriptRootViewModel::PostEditHierarchyStructure()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106429)

<a id="sym-1106649"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::FPropertyBagHierarchyViewModelPropertyEditorPolicy

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 289 · prototype

```
FPropertyBagHierarchyViewModelPropertyEditorPolicy::FPropertyBagHierarchyViewModelPropertyEditorPolicy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106430)

<a id="sym-1106650"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::~FPropertyBagHierarchyViewModelPropertyEditorPolicy

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 291 · prototype

```
FPropertyBagHierarchyViewModelPropertyEditorPolicy::~FPropertyBagHierarchyViewModelPropertyEditorPolicy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106431)

<a id="sym-1106651"></a>

## FPropertyBagHierarchyViewModelPropertyEditorPolicy::GetArchetypeForObject

Source/Editor/StructUtilsEditor/Public/HierarchyEditor/PropertyBagHierarchyViewModel.h, строка 293 · prototype

```
UObject * FPropertyBagHierarchyViewModelPropertyEditorPolicy::GetArchetypeForObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106432)

<a id="sym-1106652"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphPin

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 52 · prototype

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106658)

<a id="sym-1106653"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphNode

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 53 · prototype

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphNode(const UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106659)

<a id="sym-1106654"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraph

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 54 · prototype

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraph(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106660)

<a id="sym-1106655"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphPin

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 55 · prototype

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphPin(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphPin * Pin,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106661)

<a id="sym-1106656"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphNode

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 56 · prototype

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphNode(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphNode * Node,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106662)

<a id="sym-1106657"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraph

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 57 · prototype

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraph(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraph * Graph,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106663)

<a id="sym-1106658"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphPin

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 77 · function

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–80

```
79 Возвращает false
```

<a id="sym-1106659"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphNode

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 82 · function

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraphNode(const UEdGraphNode * Node) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-1106660"></a>

## IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraph

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 87 · function

```
bool IPropertyBagEdGraphDragAndDrop::CanReceivePropertyBagDetailsDropOnGraph(const UEdGraph * Graph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-1106661"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphPin

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 92 · function

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphPin(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphPin * Pin,const FVector2f & GraphPosition) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FReply::Handled()
```

<a id="sym-1106662"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphNode

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 97 · function

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraphNode(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphNode * Node,const FVector2f & GraphPosition) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FReply::Handled()
```

<a id="sym-1106663"></a>

## IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraph

Source/Editor/StructUtilsEditor/Public/IPropertyBagEditorGraph.h, строка 102 · function

```
FReply IPropertyBagEdGraphDragAndDrop::OnPropertyBagDetailsDropOnGraph(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraph * Graph,const FVector2f & GraphPosition) const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FReply::Handled()
```

<a id="sym-1106664"></a>

## FInstancePropertyBagStructureDataProvider::FInstancePropertyBagStructureDataProvider

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 14 · function

```
FInstancePropertyBagStructureDataProvider::FInstancePropertyBagStructureDataProvider(FInstancedPropertyBag & InPropertyBag)
```

AST · строки 14–17

```
15 Инициализирует — : PropertyBag(InPropertyBag)
16 Пустое тело функции.
```

<a id="sym-1106665"></a>

## FInstancePropertyBagStructureDataProvider::IsValid

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 19 · function

```
bool FInstancePropertyBagStructureDataProvider::IsValid() const
```

Возвращает результат PropertyBag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает PropertyBag.IsValid()
```

<a id="sym-1106666"></a>

## FInstancePropertyBagStructureDataProvider::GetBaseStructure

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 24 · function

```
const UStruct * FInstancePropertyBagStructureDataProvider::GetBaseStructure() const
```

AST · строки 24–27

```
26 Возвращает PropertyBag.IsValid() ? PropertyBag.GetPropertyBagStruct() : nullptr
```

<a id="sym-1106667"></a>

## FInstancePropertyBagStructureDataProvider::GetInstances

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 29 · function

```
void FInstancePropertyBagStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 29–39

```
31 Если (PropertyBag.IsValid())
33   Объявляет — const UStruct* Struct = PropertyBag.GetPropertyBagStruct();
34   Если (ExpectedBaseStructure && Struct && Struct == ExpectedBaseStructure)
36     Вызывает OutInstances.Add(MakeShared<FStructOnScope>(Struct, PropertyBag.GetMutableValue().GetMemory()))
```

<a id="sym-1106668"></a>

## TInstancedPropertyBagStructureDataProvider::TInstancedPropertyBagStructureDataProvider

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 55 · function

```
TInstancedPropertyBagStructureDataProvider::TInstancedPropertyBagStructureDataProvider(const TSharedPtr<BagInstanceType> & InPropertyBag)
```

AST · строки 55–58

```
56 Инициализирует — : PropertyBagInstances( {InPropertyBag} )
57 Пустое тело функции.
```

<a id="sym-1106669"></a>

## TInstancedPropertyBagStructureDataProvider::TInstancedPropertyBagStructureDataProvider

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 60 · function

```
TInstancedPropertyBagStructureDataProvider::TInstancedPropertyBagStructureDataProvider(const TArray<TSharedPtr<BagInstanceType>> & InPropertyBagInstances)
```

AST · строки 60–63

```
61 Инициализирует — : PropertyBagInstances(InPropertyBagInstances)
62 Пустое тело функции.
```

<a id="sym-1106670"></a>

## TInstancedPropertyBagStructureDataProvider::IsValid

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 65 · function

```
bool TInstancedPropertyBagStructureDataProvider::IsValid() const
```

AST · строки 65–84

```
67 Объявляет — const UStruct* BaseStructure = GetBaseStructure();
68 Если (BaseStructure != nullptr)
70   Перебор — for (const TSharedPtr<BagInstanceType>& BagInstance : PropertyBagInstances)
72     Если (BagInstance.IsValid() && BagInstance->IsValid())
74       Объявляет — const UStruct* Struct = BagInstance->GetPropertyBagStruct();
75       Если (Struct->IsChildOf(BaseStructure))
77         Возвращает true
83 Возвращает false
```

<a id="sym-1106671"></a>

## TInstancedPropertyBagStructureDataProvider::GetBaseStructure

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 86 · function

```
const UStruct * TInstancedPropertyBagStructureDataProvider::GetBaseStructure() const
```

AST · строки 86–91

```
88 Возвращает (PropertyBagInstances.Num() > 0) ? FStructOnScopeStructureDataProvider::FindBaseStructure(PropertyBagInstances) : nullptr
```

<a id="sym-1106672"></a>

## TInstancedPropertyBagStructureDataProvider::GetInstances

Source/Editor/StructUtilsEditor/Public/InstancedPropertyBagStructureDataProvider.h, строка 93 · function

```
void TInstancedPropertyBagStructureDataProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

AST · строки 93–109

```
95 Если (PropertyBagInstances.Num() > 0 && ExpectedBaseStructure != nullptr)
97   Перебор — for (auto& BagInstance : PropertyBagInstances)
99     Если (BagInstance.IsValid() && BagInstance->IsValid())
101       Объявляет — const UStruct* Struct = BagInstance->GetPropertyBagStruct();
102       Если (Struct && Struct->IsChildOf(ExpectedBaseStructure))
104         Вызывает OutInstances.Add(MakeShared<FStructOnScope>(Struct, BagInstance->GetMutableValue().GetMemory()))
```

<a id="sym-1106673"></a>

## FInstancedStructDetails::~FInstancedStructDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 29 · prototype

```
UE_API FInstancedStructDetails::~FInstancedStructDetails()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106484)

<a id="sym-1106674"></a>

## FInstancedStructDetails::MakeInstance

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 32 · prototype

```
UE_API TSharedRef<IPropertyTypeCustomization> FInstancedStructDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106483)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1106675"></a>

## FInstancedStructDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 35 · prototype

```
UE_API void FInstancedStructDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106485)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1106676"></a>

## FInstancedStructDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 36 · prototype

```
UE_API void FInstancedStructDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106491)

<a id="sym-1106677"></a>

## FInstancedStructDetails::OnCopyInstancedStruct

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 40 · prototype

```
UE_API void FInstancedStructDetails::OnCopyInstancedStruct() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106486)

<a id="sym-1106678"></a>

## FInstancedStructDetails::CanPasteInstancedStruct

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 42 · prototype

```
UE_API bool FInstancedStructDetails::CanPasteInstancedStruct() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106487)

<a id="sym-1106679"></a>

## FInstancedStructDetails::OnPasteInstancedStruct

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 43 · prototype

```
UE_API void FInstancedStructDetails::OnPasteInstancedStruct()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106489)

<a id="sym-1106680"></a>

## FInstancedStructDetails::OnObjectsReinstanced

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 46 · prototype

```
UE_API void FInstancedStructDetails::OnObjectsReinstanced(const FReplacementObjectMap & ObjectMap)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106490)

<a id="sym-1106681"></a>

## FInstancedStructDataDetails::FInstancedStructDataDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 67 · prototype

```
UE_API FInstancedStructDataDetails::FInstancedStructDataDetails(TSharedPtr<IPropertyHandle> InStructProperty)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106461)

<a id="sym-1106682"></a>

## FInstancedStructDataDetails::~FInstancedStructDataDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 68 · prototype

```
UE_API FInstancedStructDataDetails::~FInstancedStructDataDetails()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106462)

<a id="sym-1106683"></a>

## FInstancedStructDataDetails::SetOnRebuildChildren

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 71 · prototype

```
UE_API void FInstancedStructDataDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106465)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-1106684"></a>

## FInstancedStructDataDetails::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 72 · prototype

```
UE_API void FInstancedStructDataDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106477)

<a id="sym-1106685"></a>

## FInstancedStructDataDetails::GenerateChildContent

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 73 · prototype

```
UE_API void FInstancedStructDataDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106478)

<a id="sym-1106686"></a>

## FInstancedStructDataDetails::Tick

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 74 · prototype

```
UE_API void FInstancedStructDataDetails::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106481)

<a id="sym-1106687"></a>

## FInstancedStructDataDetails::RequiresTick

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 75 · function

```
bool FInstancedStructDataDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1106688"></a>

## FInstancedStructDataDetails::InitiallyCollapsed

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 76 · function

```
bool FInstancedStructDataDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-1106689"></a>

## FInstancedStructDataDetails::GetName

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 77 · prototype

```
UE_API FName FInstancedStructDataDetails::GetName() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106482)

<a id="sym-1106690"></a>

## FInstancedStructDataDetails::OnGroupRowAdded

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 81 · function

```
void FInstancedStructDataDetails::OnGroupRowAdded(IDetailGroup & GroupRow,int32 Level,const FString & Category) const
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1106691"></a>

## FInstancedStructDataDetails::OnChildRowAdded

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 83 · function

```
void FInstancedStructDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1106692"></a>

## FInstancedStructDataDetails::GetPropertyCategories

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 86 · prototype

```
UE_API TArray<FString> FInstancedStructDataDetails::GetPropertyCategories(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106463)

<a id="sym-1106693"></a>

## FInstancedStructDataDetails::AddChildRows

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 88 · prototype

```
UE_API void FInstancedStructDataDetails::AddChildRows(IDetailChildrenBuilder & ChildBuilder,const TArray<TSharedPtr<IPropertyHandle>> & ChildProperties)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106479)

Комментарий исходника

```
Add all the rows for a child properties.
```

<a id="sym-1106694"></a>

## FInstancedStructDataDetails::AddChildRow

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 90 · prototype

```
UE_API void FInstancedStructDataDetails::AddChildRow(IDetailChildrenBuilder & ChildBuilder,TSharedPtr<IPropertyHandle> ChildHandle,IDetailGroup * PropertyGroup)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106480)

Комментарий исходника

```
Add all the rows for a child's property.
```

<a id="sym-1106695"></a>

## FInstancedStructDataDetails::OnUserDefinedStructReinstancedHandle

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 93 · prototype

```
UE_API void FInstancedStructDataDetails::OnUserDefinedStructReinstancedHandle(const class UUserDefinedStruct & Struct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106464)

<a id="sym-1106696"></a>

## FInstancedStructDataDetails::OnStructValuePreChange

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 96 · prototype

```
UE_API void FInstancedStructDataDetails::OnStructValuePreChange()
```

Комментарий исходника

```
Pre/Post change notifications for struct value changes
```

<a id="sym-1106697"></a>

## FInstancedStructDataDetails::OnStructValuePostChange

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 97 · prototype

```
UE_API void FInstancedStructDataDetails::OnStructValuePostChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1106698"></a>

## FInstancedStructDataDetails::OnStructHandlePostChange

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 98 · prototype

```
UE_API void FInstancedStructDataDetails::OnStructHandlePostChange()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106476)

<a id="sym-1106699"></a>

## FInstancedStructDataDetails::GetInstanceTypes

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 101 · prototype

```
UE_API TArray<TWeakObjectPtr<const UStruct>> FInstancedStructDataDetails::GetInstanceTypes() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106466)

Комментарий исходника

```
Returns type of the instanced struct for each instance/object being edited.
```

<a id="sym-1106700"></a>

## FInstancedStructDataDetails::GetPropertyGroups

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 109 · prototype

```
UE_API void FInstancedStructDataDetails::GetPropertyGroups(const TArray<TSharedPtr<IPropertyHandle>> & InProperties,IDetailChildrenBuilder & InChildBuilder,TMap<TSharedPtr<IPropertyHandle>,IDetailGroup * > & OutPropertyToGroup) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106468)

Комментарий исходника

```
Adds groups for the specified properties. One group is created for each unique category (from property metadata) that the properties have.
If a category is pipe-separated (eg, Foo|Bar), one group is added for "Foo" and another one for "Foo|Bar". In the returned map, the key is the
property, and the value is the group. If the property doesn't have a group (category), then it will not have an entry in the map. Note that
the property must opt-in to grouping by specifying the "EnableCategories" metadata tag.
```

<a id="sym-1106701"></a>

## FInstancedStructDataDetails::OnStructLayoutChanges

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 128 · prototype

```
UE_API void FInstancedStructDataDetails::OnStructLayoutChanges()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106469)

<a id="sym-1106702"></a>

## FInstancedStructDataWithHeaderDetails::FInstancedStructDataWithHeaderDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 134 · prototype

```
FInstancedStructDataWithHeaderDetails::FInstancedStructDataWithHeaderDetails(TSharedPtr<IPropertyHandle> InStructProperty)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106470)

<a id="sym-1106703"></a>

## FInstancedStructDataWithHeaderDetails::~FInstancedStructDataWithHeaderDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 135 · prototype

```
FInstancedStructDataWithHeaderDetails::~FInstancedStructDataWithHeaderDetails()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106704"></a>

## FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 137 · prototype

```
void FInstancedStructDataWithHeaderDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106471)

<a id="sym-1106705"></a>

## FInstancedStructArrayBuilder::FInstancedStructArrayBuilder

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 143 · prototype

```
FInstancedStructArrayBuilder::FInstancedStructArrayBuilder(TSharedRef<IPropertyHandle> InArrayHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106473)

<a id="sym-1106706"></a>

## FInstancedStructArrayBuilder::~FInstancedStructArrayBuilder

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 144 · prototype

```
FInstancedStructArrayBuilder::~FInstancedStructArrayBuilder()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106707"></a>

## FInstancedStructArrayBuilder::GenerateHeaderRowContent

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 146 · prototype

```
void FInstancedStructArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106474)

<a id="sym-1106708"></a>

## FInstancedStructArrayBuilder::GenerateChildContent

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 147 · prototype

```
void FInstancedStructArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106475)

<a id="sym-1106709"></a>

## FInstancedStructArrayDetails::FInstancedStructArrayDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 156 · prototype

```
FInstancedStructArrayDetails::FInstancedStructArrayDetails()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106710"></a>

## FInstancedStructArrayDetails::~FInstancedStructArrayDetails

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 157 · prototype

```
FInstancedStructArrayDetails::~FInstancedStructArrayDetails()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106711"></a>

## FInstancedStructArrayDetails::MakeInstance

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 159 · prototype

```
TSharedRef<IPropertyTypeCustomization> FInstancedStructArrayDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106492)

<a id="sym-1106712"></a>

## FInstancedStructArrayDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 161 · prototype

```
void FInstancedStructArrayDetails::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106493)

<a id="sym-1106713"></a>

## FInstancedStructArrayDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 162 · prototype

```
void FInstancedStructArrayDetails::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106494)

<a id="sym-1106714"></a>

## FInstancedStructArrayDetails::OnGenerateArrayElementWidget

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 165 · prototype

```
void FInstancedStructArrayDetails::OnGenerateArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 Index,IDetailChildrenBuilder & DetailChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106495)

<a id="sym-1106715"></a>

## FInstancedStructProvider::FInstancedStructProvider

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 171 · prototype

```
FInstancedStructProvider::FInstancedStructProvider()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106716"></a>

## FInstancedStructProvider::FInstancedStructProvider

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 173 · function

```
FInstancedStructProvider::FInstancedStructProvider(const TSharedPtr<IPropertyHandle> & InStructProperty)
```

AST · строки 173–176

```
174 Инициализирует — : StructProperty(InStructProperty)
175 Пустое тело функции.
```

<a id="sym-1106717"></a>

## FInstancedStructProvider::~FInstancedStructProvider

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 178 · prototype

```
FInstancedStructProvider::~FInstancedStructProvider()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106718"></a>

## FInstancedStructProvider::Reset

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 180 · prototype

```
UE_API void FInstancedStructProvider::Reset()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106449)

<a id="sym-1106719"></a>

## FInstancedStructProvider::IsValid

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 181 · prototype

```
UE_API bool FInstancedStructProvider::IsValid() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106450)

<a id="sym-1106720"></a>

## FInstancedStructProvider::GetBaseStructure

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 182 · prototype

```
UE_API const UStruct * FInstancedStructProvider::GetBaseStructure() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106452)

<a id="sym-1106721"></a>

## FInstancedStructProvider::GetInstances

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 183 · prototype

```
UE_API void FInstancedStructProvider::GetInstances(TArray<TSharedPtr<FStructOnScope>> & OutInstances,const UStruct * ExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106455)

<a id="sym-1106722"></a>

## FInstancedStructProvider::IsPropertyIndirection

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 184 · prototype

```
UE_API bool FInstancedStructProvider::IsPropertyIndirection() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106457)

<a id="sym-1106723"></a>

## FInstancedStructProvider::GetValueBaseAddress

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 185 · prototype

```
UE_API uint8 * FInstancedStructProvider::GetValueBaseAddress(uint8 * ParentValueAddress,const UStruct * ExpectedBaseStructure) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106458)

<a id="sym-1106724"></a>

## FInstancedStructProvider::EnumerateInstances

Source/Editor/StructUtilsEditor/Public/InstancedStructDetails.h, строка 188 · prototype

```
UE_API void FInstancedStructProvider::EnumerateInstances(TFunctionRef<bool (const UScriptStruct * ScriptStruct,uint8 * Memory,UPackage * Package)> InFunc) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106459)

<a id="sym-1106725"></a>

## ENUM_CLASS_FLAGS

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 80 · prototype

```
ENUM_CLASS_FLAGS(EPropertyBagChildRowFeatures)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1106726"></a>

## UE::StructUtils::SetPropertyDescFromPin

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 84 · prototype

```
void UE::StructUtils::SetPropertyDescFromPin(FPropertyBagPropertyDesc & Desc,const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106177)

<a id="sym-1106727"></a>

## UE::StructUtils::GetPropertyDescAsPin

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 85 · prototype

```
FEdGraphPinType UE::StructUtils::GetPropertyDescAsPin(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106179)

<a id="sym-1106728"></a>

## UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 86 · prototype

```
bool UE::StructUtils::CanCreateValidGraphPinTypeForPropertyDesc(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106181)

<a id="sym-1106729"></a>

## UE::StructUtils::CreateTypeSelectionWidget

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 88 · prototype

```
TSharedRef<SWidget> UE::StructUtils::CreateTypeSelectionWidget(TSharedPtr<IPropertyHandle> ChildPropertyHandle,const TSharedPtr<IPropertyHandle> & InBagStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,ESelectorType SelectorType,bool bAllowContainers=true,TSubclassOf<UEdGraphSchema> PropertyBagSchemaClass=nullptr)
```

Комментарий исходника

```
Creates type selection pill widget.
```

<a id="sym-1106730"></a>

## UE::StructUtils::GetCommonBagStruct

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 91 · prototype

```
const UPropertyBag * UE::StructUtils::GetCommonBagStruct(TSharedPtr<IPropertyHandle> StructProperty)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106211)

Комментарий исходника

```
@return property bag struct common to all edited properties.
```

<a id="sym-1106731"></a>

## UE::StructUtils::ExtractPropertyBagSchemaClass

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 93 · prototype

```
TSubclassOf<UPropertyBagSchema> UE::StructUtils::ExtractPropertyBagSchemaClass(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106213)

<a id="sym-1106732"></a>

## UE::StructUtils::ExtractPropertyBagSchemaCDO

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 94 · prototype

```
const UPropertyBagSchema * UE::StructUtils::ExtractPropertyBagSchemaCDO(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106214)

<a id="sym-1106733"></a>

## UE::StructUtils::ExtractHierarchyRoot

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 95 · prototype

```
UPropertyBagHierarchyRoot * UE::StructUtils::ExtractHierarchyRoot(TSharedRef<IPropertyHandle> InPropertyBagHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106215)

<a id="sym-1106734"></a>

## UE::StructUtils::ApplyChangesToPropertyDescs

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 105 · prototype

```
void UE::StructUtils::ApplyChangesToPropertyDescs(const FText & SessionName,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (TArray<FPropertyBagPropertyDesc> &)> Function)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106216)

Комментарий исходника

```
Allows the mutation of the property descriptors on a Property Bag property via the provided callback.
Handles the whole transaction internally, including building a new Property Bag Struct (if necessary).

@param SessionName Name of the transaction
@param StructProperty The Property Bag handle
@param Function The callback that does the mutation
```

<a id="sym-1106735"></a>

## UE::StructUtils::ApplyChangesToPropertyDescs

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 108 · prototype

```
void UE::StructUtils::ApplyChangesToPropertyDescs(const FText & SessionName,const TSharedPtr<IPropertyHandle> & StructProperty,const TSharedPtr<IPropertyUtilities> & PropUtils,TFunctionRef<void (TArray<FPropertyBagPropertyDesc> &)> Function)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106217)

<a id="sym-1106736"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 119 · prototype

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const TSharedPtr<IPropertyHandle> PropertyHandle,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106218)

Комментарий исходника

```
Allows the mutation of a single property descriptor on a Property Bag property via the provided callback.
Handles the whole transaction internally, including building a new Property Bag Struct (if necessary).

@param SessionName Name of the transaction
@param PropertyHandle A child handle of the Property Bag to mutate
@param StructProperty The Property Bag handle
@param Function The callback that does the mutation
```

<a id="sym-1106737"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 130 · prototype

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const FPropertyBagPropertyDesc & PropertyDesc,const TSharedPtr<IPropertyHandle> & StructProperty,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106221)

Комментарий исходника

```
Allows the mutation of a single property descriptor on a Property Bag property via the provided callback.
Handles the whole transaction internally, including building a new Property Bag Struct (if necessary).

@param SessionName Name of the transaction
@param PropertyDesc The child descriptor to edit
@param StructProperty The Property Bag handle
@param Function The callback that does the mutation
```

<a id="sym-1106738"></a>

## UE::StructUtils::ApplyChangesToSinglePropertyDesc

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 133 · prototype

```
void UE::StructUtils::ApplyChangesToSinglePropertyDesc(const FText & SessionName,const FPropertyBagPropertyDesc & PropertyDesc,const TSharedPtr<IPropertyHandle> & StructProperty,const TSharedPtr<IPropertyUtilities> & PropUtils,TFunctionRef<void (FPropertyBagPropertyDesc &)> Function)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106224)

<a id="sym-1106739"></a>

## FPropertyBagDetails::FPropertyBagDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 144 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPropertyBagDetails::FPropertyBagDetails()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106740"></a>

## FPropertyBagDetails::~FPropertyBagDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 145 · prototype

```
FPropertyBagDetails::~FPropertyBagDetails()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106741"></a>

## FPropertyBagDetails::FPropertyBagDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 146 · prototype

```
FPropertyBagDetails::FPropertyBagDetails(const FPropertyBagDetails & Other)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106742"></a>

## FPropertyBagDetails::FPropertyBagDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 147 · prototype

```
FPropertyBagDetails::FPropertyBagDetails(FPropertyBagDetails && Other)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106743"></a>

## FPropertyBagDetails::operator =

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 148 · prototype

```
FPropertyBagDetails & FPropertyBagDetails::operator =(const FPropertyBagDetails & Other)
```

Явное объявление · строки 148–148

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106744"></a>

## FPropertyBagDetails::operator =

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 149 · prototype

```
FPropertyBagDetails & FPropertyBagDetails::operator =(FPropertyBagDetails && Other)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106745"></a>

## FPropertyBagDetails::MakeInstance

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 153 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedRef<IPropertyTypeCustomization> FPropertyBagDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106330)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1106746"></a>

## FPropertyBagDetails::MakeAddPropertyWidget

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 156 · prototype

```
UE_API TSharedPtr<SWidget> FPropertyBagDetails::MakeAddPropertyWidget(TSharedPtr<IPropertyHandle> InStructProperty,TSharedPtr<IPropertyUtilities> InPropUtils,EPropertyBagPropertyType DefaultType=EPropertyBagPropertyType::Bool,FSlateColor IconColor=FSlateColor::UseForeground ())
```

[Разбор связанной реализации](symbols-1107.md#sym-1106336)

Комментарий исходника

```
Creates add property widget.
```

<a id="sym-1106747"></a>

## FPropertyBagDetails::CustomizeHeader

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 160 · prototype

```
UE_API void FPropertyBagDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106331)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1106748"></a>

## FPropertyBagDetails::CustomizeChildren

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 161 · prototype

```
UE_API void FPropertyBagDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106332)

<a id="sym-1106749"></a>

## FPropertyBagDetails::SummonHierarchyEditor

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 163 · prototype

```
FReply FPropertyBagDetails::SummonHierarchyEditor(TSharedPtr<IPropertyHandle> InPropertyBagHandle,TSharedPtr<IPropertyUtilities> InPropertyUtilities)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106333)

<a id="sym-1106750"></a>

## FPropertyBagDetails::NavigateToHierarchyProperty

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 164 · prototype

```
void FPropertyBagDetails::NavigateToHierarchyProperty(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106334)

<a id="sym-1106751"></a>

## FPropertyBagDetails::ClosePropertyBagHierarchyEditorWindow

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 166 · prototype

```
void FPropertyBagDetails::ClosePropertyBagHierarchyEditorWindow()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106335)

<a id="sym-1106752"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 225 · prototype

```
UE_API FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(const FConstructParams & ConstructParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1106753"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 226 · prototype

```
UE_API FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(TSharedPtr<IPropertyHandle> InStructProperty,const TSharedPtr<IPropertyUtilities> & InPropUtils,bool bInFixedLayout,bool bInAllowContainers=true)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106248)

<a id="sym-1106754"></a>

## FPropertyBagInstanceDataDetails::~FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 230 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPropertyBagInstanceDataDetails::~FPropertyBagInstanceDataDetails()
```

Явное объявление · строки 230–230

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106755"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 231 · prototype

```
FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(const FPropertyBagInstanceDataDetails & Other)
```

Явное объявление · строки 231–231

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106756"></a>

## FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 232 · prototype

```
FPropertyBagInstanceDataDetails::FPropertyBagInstanceDataDetails(FPropertyBagInstanceDataDetails && Other)
```

Явное объявление · строки 232–232

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106757"></a>

## FPropertyBagInstanceDataDetails::operator =

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 233 · prototype

```
FPropertyBagInstanceDataDetails & FPropertyBagInstanceDataDetails::operator =(const FPropertyBagInstanceDataDetails & Other)
```

Явное объявление · строки 233–233

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106758"></a>

## FPropertyBagInstanceDataDetails::operator =

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 234 · prototype

```
FPropertyBagInstanceDataDetails & FPropertyBagInstanceDataDetails::operator =(FPropertyBagInstanceDataDetails && Other)
```

Явное объявление · строки 234–234

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106759"></a>

## FPropertyBagInstanceDataDetails::AddChildRows

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 237 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void FPropertyBagInstanceDataDetails::AddChildRows(IDetailChildrenBuilder & ChildBuilder,const TArray<TSharedPtr<IPropertyHandle>> & ChildProperties)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106251)

<a id="sym-1106760"></a>

## FPropertyBagInstanceDataDetails::OnGroupRowAdded

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 238 · prototype

```
UE_API void FPropertyBagInstanceDataDetails::OnGroupRowAdded(IDetailGroup & GroupRow,int32 Level,const FString & Category) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106253)

<a id="sym-1106761"></a>

## FPropertyBagInstanceDataDetails::OnChildRowAdded

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 239 · prototype

```
UE_API void FPropertyBagInstanceDataDetails::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106263)

<a id="sym-1106762"></a>

## FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::~IPropertyBagOverrideProvider

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 252 · prototype

```
FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::~IPropertyBagOverrideProvider()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106763"></a>

## FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::IsPropertyOverridden

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 254 · prototype

```
bool FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::IsPropertyOverridden(const FGuid PropertyID) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1106764"></a>

## FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::SetPropertyOverride

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 255 · prototype

```
void FPropertyBagInstanceDataDetails::IPropertyBagOverrideProvider::SetPropertyOverride(const FGuid PropertyID,const bool bIsOverridden) const
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1106765"></a>

## FPropertyBagInstanceDataDetails::HasPropertyOverrides

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 269 · function

```
bool FPropertyBagInstanceDataDetails::HasPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–272

```
271 Возвращает false
```

<a id="sym-1106766"></a>

## FPropertyBagInstanceDataDetails::PreChangeOverrides

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 275 · function

```
void FPropertyBagInstanceDataDetails::PreChangeOverrides()
```

AST · строки 275–280

```
279 Вызывает checkf(false, TEXT("PreChangeOverrides() is expected to be implemented when HasPropertyOverrides() returns true."))
```

<a id="sym-1106767"></a>

## FPropertyBagInstanceDataDetails::PostChangeOverrides

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 283 · function

```
void FPropertyBagInstanceDataDetails::PostChangeOverrides()
```

AST · строки 283–289

```
288 Вызывает checkf(false, TEXT("PostChangeOverrides() is expected to be implemented when HasPropertyOverrides() returns true."))
```

<a id="sym-1106768"></a>

## FPropertyBagInstanceDataDetails::EnumeratePropertyBags

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 296 · function

```
void FPropertyBagInstanceDataDetails::EnumeratePropertyBags(TSharedPtr<IPropertyHandle> PropertyBagHandle,const EnumeratePropertyBagFuncRef & Func) const
```

AST · строки 296–299

```
298 Вызывает checkf(false, TEXT("EnumeratePropertyBags() is expected to be implemented when HasPropertyOverrides() returns true."))
```

<a id="sym-1106769"></a>

## FPropertyBagInstanceDataDetails::IsPropertyOverridden

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 302 · prototype

```
UE_API EPropertyOverrideState FPropertyBagInstanceDataDetails::IsPropertyOverridden(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106301)

Комментарий исходника

```
@return true if property of specified child property is overridden.
```

<a id="sym-1106770"></a>

## FPropertyBagInstanceDataDetails::SetPropertyOverride

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 305 · prototype

```
UE_API void FPropertyBagInstanceDataDetails::SetPropertyOverride(TSharedPtr<IPropertyHandle> ChildPropertyHandle,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106303)

Комментарий исходника

```
Called to set the override state of specified child property.
```

<a id="sym-1106771"></a>

## FPropertyBagInstanceDataDetails::IsDefaultValue

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 308 · prototype

```
UE_API bool FPropertyBagInstanceDataDetails::IsDefaultValue(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106305)

Комментарий исходника

```
@return true if the child property has default value.
```

<a id="sym-1106772"></a>

## FPropertyBagInstanceDataDetails::ResetToDefault

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 311 · prototype

```
UE_API void FPropertyBagInstanceDataDetails::ResetToDefault(TSharedPtr<IPropertyHandle> ChildPropertyHandle)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106307)

Комментарий исходника

```
Called to reset the child property to default value.
```

<a id="sym-1106773"></a>

## FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 314 · prototype

```
UE_API EVisibility FPropertyBagInstanceDataDetails::ShouldShowHierarchyProperty(TSharedPtr<IPropertyHandle> ChildPropertyHandle) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106309)

Комментарий исходника

```
~ Public Hierarchy Editor API
```

<a id="sym-1106774"></a>

## FPropertyBagInstanceDataDetails::GetActiveHierarchySection

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 316 · prototype

```
UE_API TWeakObjectPtr<const UHierarchySection> FPropertyBagInstanceDataDetails::GetActiveHierarchySection() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106310)

<a id="sym-1106775"></a>

## FPropertyBagInstanceDataDetails::GetHierarchyPropertyHandleMap

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 319 · prototype

```
UE_API const TMap<TObjectKey<const UPropertyBagHierarchyProperty>,TSharedPtr<IPropertyHandle>> & FPropertyBagInstanceDataDetails::GetHierarchyPropertyHandleMap() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106311)

Комментарий исходника

```
Retrieves the hierarchy property handle map. Only meaningful if used in conjunction with a hierarchy root.
```

<a id="sym-1106776"></a>

## FPropertyBagInstanceDataDetails::GetHierarchyViewModel

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 322 · prototype

```
UE_API UPropertyBagHierarchyViewModel * FPropertyBagInstanceDataDetails::GetHierarchyViewModel() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106312)

Комментарий исходника

```
Retrieves the hierarchy view model, if available.
```

<a id="sym-1106777"></a>

## FPropertyBagInstanceDataDetails::OnPropertyNameContent

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 327 · prototype

```
UE_API TSharedRef<SWidget> FPropertyBagInstanceDataDetails::OnPropertyNameContent(TSharedPtr<IPropertyHandle> ChildPropertyHandle,TSharedPtr<SInlineEditableTextBlock> InlineWidget) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106313)

<a id="sym-1106778"></a>

## FPropertyBagInstanceDataDetails::GetPropertyBagSchemaClass

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 346 · prototype

```
TSubclassOf<UPropertyBagSchema> FPropertyBagInstanceDataDetails::GetPropertyBagSchemaClass() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106319)

<a id="sym-1106779"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 349 · prototype

```
void FPropertyBagInstanceDataDetails::GenerateHierarchySectionRow(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106320)

Комментарий исходника

```
~ Hierarchy Editor API
```

<a id="sym-1106780"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyRootRows

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 350 · prototype

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyRootRows(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106325)

<a id="sym-1106781"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 351 · prototype

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyLeftoverPropertyRows(IDetailChildrenBuilder & ChildrenBuilder,const TArray<TSharedPtr<IPropertyHandle>> & AllChildPropertyHandles)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106326)

<a id="sym-1106782"></a>

## FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 352 · prototype

```
void FPropertyBagInstanceDataDetails::GenerateHierarchyShowAdvancedRow(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106249)

<a id="sym-1106783"></a>

## FPropertyBagInstanceDataDetails::GetAdvancedImage

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 354 · prototype

```
const FSlateBrush * FPropertyBagInstanceDataDetails::GetAdvancedImage() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106328)

<a id="sym-1106784"></a>

## FPropertyBagInstanceDataDetails::GetAdvancedButtonVisibility

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 355 · prototype

```
EVisibility FPropertyBagInstanceDataDetails::GetAdvancedButtonVisibility() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106329)

<a id="sym-1106785"></a>

## UPropertyBagDetailsExtension::CreateInstanceDataDetails

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 381 · function

```
TSharedRef<FPropertyBagInstanceDataDetails> UPropertyBagDetailsExtension::CreateInstanceDataDetails(const FPropertyBagInstanceDataDetails::FConstructParams & Params) const
```

AST · строки 381–384

```
383 Возвращает MakeShared<FPropertyBagInstanceDataDetails>(Params)
```

<a id="sym-1106786"></a>

## UPropertyBagSchema::SupportsPinTypeContainer

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 395 · prototype

```
UE_API bool UPropertyBagSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106341)

<a id="sym-1106787"></a>

## UPropertyBagSchema::GetHierarchyRoot

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 398 · prototype

```
UE_API UPropertyBagHierarchyRoot * UPropertyBagSchema::GetHierarchyRoot(const TArray<UObject * > & ObjectsWithProperty) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106342)

Комментарий исходника

```
Retrieves the hierarchy root from the given objects that own the property bag. Optional.
```

<a id="sym-1106788"></a>

## UPropertyBagSchema::GetHierarchyPropertyMetaDataTypes

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 401 · prototype

```
UE_API TArray<UScriptStruct * > UPropertyBagSchema::GetHierarchyPropertyMetaDataTypes(const FPropertyBagPropertyDesc & Desc) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106343)

Комментарий исходника

```
Defines the property metadata for a given property. Useful if you want to add custom data to your properties.
```

<a id="sym-1106789"></a>

## UPropertyBagSchema::GetHierarchyCategoryType

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 404 · prototype

```
UE_API TSubclassOf<UPropertyBagHierarchyCategory> UPropertyBagSchema::GetHierarchyCategoryType() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106344)

Комментарий исходника

```
Defines the category type within the hierarchy. Useful if you want to subclass and add your own properties.
```

<a id="sym-1106790"></a>

## UPropertyBagSchema::GetHierarchySectionType

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 407 · prototype

```
UE_API TSubclassOf<UPropertyBagHierarchySection> UPropertyBagSchema::GetHierarchySectionType() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106345)

Комментарий исходника

```
Defines the section type within the hierarchy. Useful if you want to subclass and add your own properties.
```

<a id="sym-1106791"></a>

## UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy

Source/Editor/StructUtilsEditor/Public/PropertyBagDetails.h, строка 410 · prototype

```
UE_API void UPropertyBagSchema::TransferPropertyBagMetadataIntoHierarchy(const FInstancedPropertyBag & PropertyBag,UPropertyBagHierarchyRoot & HierarchyRoot) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106346)

Комментарий исходника

```
Post Load helper function. Override if you know what you are doing.
```

<a id="sym-1106792"></a>

## UE::StructUtils::DiffPropertyBags

Source/Editor/StructUtilsEditor/Public/PropertyBagDiff.h, строка 76 · prototype

```
void UE::StructUtils::DiffPropertyBags(const FInstancedPropertyBag & Old,const FInstancedPropertyBag & New,TArray<FPropertyBagDiffEntry> & OutDiffs)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106498)

Комментарий исходника

```
Computes per-property differences between two property bags.
Identity is matched by FPropertyBagPropertyDesc::ID so renames are
detected as a single Renamed entry instead of an Added/Removed pair.

One property may produce multiple entries when more than one dimension
changed (e.g. Renamed + ValueChanged + CategoryChanged are emitted
independently). The caller is responsible for keeping Old and New
alive while iterating the returned descriptor pointers.
```

<a id="sym-1106793"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TOptional<EItemDropZone>,FCanAcceptPropertyBagDetailsRowDropOp,TSharedPtr<FPropertyBagDetailsDragDropOp>,EItemDropZone)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<EItemDropZone>,FCanAcceptPropertyBagDetailsRowDropOp,TSharedPtr<FPropertyBagDetailsDragDropOp>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1106794"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnPropertyBagDetailsRowDropOp,const FPropertyBagPropertyDesc &,EItemDropZone)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnPropertyBagDetailsRowDropOp,const FPropertyBagPropertyDesc &,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1106795"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 17 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnPropertyBagHierarchyElementDropOp,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnPropertyBagHierarchyElementDropOp,TSharedPtr<FHierarchyElementViewModel>,EItemDropZone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1106796"></a>

## FPropertyBagDetailsDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 34 · prototype

```
FPropertyBagDetailsDragDropOp::DRAG_DROP_OPERATOR_TYPE(FPropertyBagDetailsDragDropOp,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1106797"></a>

## FPropertyBagDetailsDragDropOp::FDecoration::FDecoration

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 38 · prototype

```
FPropertyBagDetailsDragDropOp::FDecoration::FDecoration(const FText & InMessage,const FSlateBrush * InIcon=nullptr,const FLinearColor & InColor=FLinearColor::White)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106501)

<a id="sym-1106798"></a>

## FPropertyBagDetailsDragDropOp::FPropertyBagDetailsDragDropOp

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 49 · prototype

```
UE_API FPropertyBagDetailsDragDropOp::FPropertyBagDetailsDragDropOp(const FPropertyBagPropertyDesc & InPropertyDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106502)

Комментарий исходника

```
Property Bag Details - Drop Operation Constructor for property elements.
@param InPropertyDesc Property description for the dropped property.
```

<a id="sym-1106799"></a>

## FPropertyBagDetailsDragDropOp::SetDecoration

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 56 · prototype

```
UE_API void FPropertyBagDetailsDragDropOp::SetDecoration(EPropertyBagDropState NewDropState,TOptional<FDecoration> OverriddenDecoration={})
```

[Разбор связанной реализации](symbols-1107.md#sym-1106503)

Комментарий исходника

```
Sets the pop up widget's icon and text.
@param NewDropState The state of the drop operation.
@param OverriddenDecoration An optional overridden decorator for the UI, including Message, Icon, and IconColor
```

<a id="sym-1106800"></a>

## FPropertyBagDetailsDragDropOp::HoverTargetChanged

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 60 · prototype

```
UE_API void FPropertyBagDetailsDragDropOp::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106504)

Комментарий исходника

```
Event when the drag and drop operation changes hover targets.
```

<a id="sym-1106801"></a>

## FPropertyBagDetailsDragDropOp::GetIconVisible

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 63 · prototype

```
UE_API EVisibility FPropertyBagDetailsDragDropOp::GetIconVisible() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106505)

Комментарий исходника

```
Visibility of the cursor decorator icon.
```

<a id="sym-1106802"></a>

## FPropertyBagDetailsDragDropOp::GetErrorIconVisible

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 65 · prototype

```
UE_API EVisibility FPropertyBagDetailsDragDropOp::GetErrorIconVisible() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106506)

Комментарий исходника

```
Visibility of the cursor decorator error icon.
```

<a id="sym-1106803"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnPin

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 67 · prototype

```
UE_API FReply FPropertyBagDetailsDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106507)

<a id="sym-1106804"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnNode

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 68 · prototype

```
UE_API FReply FPropertyBagDetailsDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106508)

<a id="sym-1106805"></a>

## FPropertyBagDetailsDragDropOp::DroppedOnPanel

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 69 · prototype

```
UE_API FReply FPropertyBagDetailsDragDropOp::DroppedOnPanel(const TSharedRef<SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106509)

<a id="sym-1106806"></a>

## FPropertyBagDetailsDragDropOp::SetHierarchyElement

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 78 · prototype

```
UE_API void FPropertyBagDetailsDragDropOp::SetHierarchyElement(TSharedPtr<FHierarchyElementViewModel> InElement)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106510)

Комментарий исходника

```
Optional hierarchy element view model for hierarchy-based drag & drop in the details panel.
```

<a id="sym-1106807"></a>

## FPropertyBagDetailsDragDropOp::GetHierarchyElement

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 79 · prototype

```
UE_API TSharedPtr<FHierarchyElementViewModel> FPropertyBagDetailsDragDropOp::GetHierarchyElement() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106511)

<a id="sym-1106808"></a>

## FPropertyBagDetailsDragDropOp::GetPropertyBagEdGraphDragAndDropInterface

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 82 · prototype

```
UE_API IPropertyBagEdGraphDragAndDrop * FPropertyBagDetailsDragDropOp::GetPropertyBagEdGraphDragAndDropInterface() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106512)

<a id="sym-1106809"></a>

## FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 91 · prototype

```
FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1106810"></a>

## FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 93 · prototype

```
UE_API FPropertyBagDetailsDragDropHandlerTarget::FPropertyBagDetailsDragDropHandlerTarget(const FCanAcceptPropertyBagDetailsRowDropOp & CanAcceptDragDrop,const FOnPropertyBagDetailsRowDropOp & OnDragDrop)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106513)

<a id="sym-1106811"></a>

## FPropertyBagDetailsDragDropHandlerTarget::CreateDragDropOperation

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 96 · prototype

```
UE_API TSharedPtr<FDragDropOperation> FPropertyBagDetailsDragDropHandlerTarget::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106514)

Комментарий исходника

```
Creates the drag and drop operation. Disabled for the target. Enabled in subclasses.
```

<a id="sym-1106812"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindCanAcceptDragDrop

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 98 · prototype

```
UE_API void FPropertyBagDetailsDragDropHandlerTarget::BindCanAcceptDragDrop(FCanAcceptPropertyBagDetailsRowDropOp && CanAcceptDragDrop)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106515)

<a id="sym-1106813"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleDragDrop

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 99 · prototype

```
UE_API void FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleDragDrop(FOnPropertyBagDetailsRowDropOp && OnDragDrop)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106516)

<a id="sym-1106814"></a>

## FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleHierarchyElementDrop

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 102 · prototype

```
UE_API void FPropertyBagDetailsDragDropHandlerTarget::BindOnHandleHierarchyElementDrop(FOnPropertyBagHierarchyElementDropOp && OnDrop)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106517)

Комментарий исходника

```
Bind a hierarchy-element-based drop handler. Used when the dropped element may not have a valid PropertyDesc (e.g. categories).
```

<a id="sym-1106815"></a>

## FPropertyBagDetailsDragDropHandlerTarget::UseHandleWidget

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 105 · function

```
bool FPropertyBagDetailsDragDropHandlerTarget::UseHandleWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1106816"></a>

## FPropertyBagDetailsDragDropHandlerTarget::CanAcceptDrop

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 111 · prototype

```
UE_API TOptional<EItemDropZone> FPropertyBagDetailsDragDropHandlerTarget::CanAcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106518)

<a id="sym-1106817"></a>

## FPropertyBagDetailsDragDropHandlerTarget::AcceptDrop

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 112 · prototype

```
UE_API bool FPropertyBagDetailsDragDropHandlerTarget::AcceptDrop(const FDragDropEvent & DragDropSource,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106519)

<a id="sym-1106818"></a>

## FPropertyBagDetailsDragDropHandler::FPropertyBagDetailsDragDropHandler

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 124 · prototype

```
UE_API FPropertyBagDetailsDragDropHandler::FPropertyBagDetailsDragDropHandler(const FPropertyBagPropertyDesc & InPropertyDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106520)

<a id="sym-1106819"></a>

## FPropertyBagDetailsDragDropHandler::SetHierarchyElement

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 127 · function

```
void FPropertyBagDetailsDragDropHandler::SetHierarchyElement(TSharedPtr<FHierarchyElementViewModel> InElement)
```

Выполняет присваивание HierarchyElement из InElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в HierarchyElement значение InElement
```

<a id="sym-1106820"></a>

## FPropertyBagDetailsDragDropHandler::CreateDragDropOperation

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 130 · prototype

```
UE_API TSharedPtr<FDragDropOperation> FPropertyBagDetailsDragDropHandler::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106521)

<a id="sym-1106821"></a>

## FPropertyBagDetailsDragDropHandler::UseHandleWidget

Source/Editor/StructUtilsEditor/Public/PropertyBagDragDropHandler.h, строка 133 · function

```
bool FPropertyBagDetailsDragDropHandler::UseHandleWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-1106822"></a>

## FInstancedStructFilter::IsStructAllowed

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 40 · prototype

```
UE_API bool FInstancedStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106524)

<a id="sym-1106823"></a>

## FInstancedStructFilter::IsUnloadedStructAllowed

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 41 · prototype

```
UE_API bool FInstancedStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106525)

<a id="sym-1106824"></a>

## SInstancedStructPicker::SLATE_BEGIN_ARGS

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 50 · function

```
SInstancedStructPicker::SLATE_BEGIN_ARGS(SInstancedStructPicker)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1106825"></a>

## SInstancedStructPicker::SLATE_EVENT

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 51 · prototype

```
SInstancedStructPicker::SLATE_EVENT(FOnStructPicked,OnStructPicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1106826"></a>

## SInstancedStructPicker::GetBaseScriptStruct

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 58 · prototype

```
const UScriptStruct * SInstancedStructPicker::GetBaseScriptStruct() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106527)

<a id="sym-1106827"></a>

## SInstancedStructPicker::CanChangeStructType

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 60 · function

```
bool SInstancedStructPicker::CanChangeStructType() const
```

AST · строки 60–63

```
62 Возвращает bCanChangeStructType
```

<a id="sym-1106828"></a>

## SInstancedStructPicker::GetDisplayValueString

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 81 · prototype

```
UE_API FText SInstancedStructPicker::GetDisplayValueString() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106528)

<a id="sym-1106829"></a>

## SInstancedStructPicker::GetTooltipText

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 82 · prototype

```
UE_API FText SInstancedStructPicker::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106529)

<a id="sym-1106830"></a>

## SInstancedStructPicker::GetDisplayValueIcon

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 83 · prototype

```
UE_API const FSlateBrush * SInstancedStructPicker::GetDisplayValueIcon() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106530)

<a id="sym-1106831"></a>

## SInstancedStructPicker::GenerateStructPicker

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 84 · prototype

```
UE_API TSharedRef<SWidget> SInstancedStructPicker::GenerateStructPicker()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106531)

<a id="sym-1106832"></a>

## SInstancedStructPicker::StructPicked

Source/Editor/StructUtilsEditor/Public/SInstancedStructPicker.h, строка 85 · prototype

```
UE_API void SInstancedStructPicker::StructPicked(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106534)

<a id="sym-1106833"></a>

## UE::StructUtils::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/StructUtilsEditor/Public/StructUtilsDelegates.h, строка 13 · prototype

```
UE::StructUtils::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnUserDefinedStructReinstanced,const UUserDefinedStruct &)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserDefinedStructReinstanced,const UUserDefinedStruct &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1106834"></a>

## FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 35 · prototype

```
UE_API FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner(UPropertyBagHierarchyViewModel * InViewModel)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106540)

<a id="sym-1106835"></a>

## FPropertyBagHierarchyViewModelOwner::~FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 36 · prototype

```
UE_API FPropertyBagHierarchyViewModelOwner::~FPropertyBagHierarchyViewModelOwner()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106541)

<a id="sym-1106836"></a>

## FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 38 · prototype

```
FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner(const FPropertyBagHierarchyViewModelOwner &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106837"></a>

## FPropertyBagHierarchyViewModelOwner::operator =

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 39 · prototype

```
FPropertyBagHierarchyViewModelOwner & FPropertyBagHierarchyViewModelOwner::operator =(const FPropertyBagHierarchyViewModelOwner &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106838"></a>

## FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 40 · prototype

```
FPropertyBagHierarchyViewModelOwner::FPropertyBagHierarchyViewModelOwner(FPropertyBagHierarchyViewModelOwner &&)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1106839"></a>

## FPropertyBagHierarchyViewModelOwner::operator =

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 41 · prototype

```
FPropertyBagHierarchyViewModelOwner & FPropertyBagHierarchyViewModelOwner::operator =(FPropertyBagHierarchyViewModelOwner &&)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1106840"></a>

## FPropertyBagHierarchyViewModelOwner::Get

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 43 · function

```
UPropertyBagHierarchyViewModel * FPropertyBagHierarchyViewModelOwner::Get() const
```

Возвращает результат ViewModel.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ViewModel.Get()
```

<a id="sym-1106841"></a>

## FStructUtilsEditorModule::StartupModule

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 56 · prototype

```
UE_API void FStructUtilsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106538)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-1106842"></a>

## FStructUtilsEditorModule::ShutdownModule

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 57 · prototype

```
UE_API void FStructUtilsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106539)

<a id="sym-1106843"></a>

## FStructUtilsEditorModule::AcquireHierarchyViewModel

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 66 · prototype

```
UE_API TSharedRef<FPropertyBagHierarchyViewModelOwner> FStructUtilsEditorModule::AcquireHierarchyViewModel(UPropertyBagHierarchyRoot * InHierarchyRoot,UObject * InOwningObject,TSharedRef<FPropertyPath> InPropertyPath,TSharedRef<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106542)

Комментарий исходника

```
Returns a shared owner of the hierarchy view model for the given root, creating one if needed.

Hold the returned TSharedRef for as long as the view model is needed. When the last consumer
drops it, the view model is finalized and marked as garbage, immediately stopping its editor
tick. Subsequent calls for the same root will produce a fresh view model.
```

<a id="sym-1106844"></a>

## FStructUtilsEditorModule::PreChange

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 75 · prototype

```
UE_API void FStructUtilsEditorModule::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106544)

Комментарий исходника

```
INotifyOnStructChanged
```

<a id="sym-1106845"></a>

## FStructUtilsEditorModule::PostChange

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 76 · prototype

```
UE_API void FStructUtilsEditorModule::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106545)

<a id="sym-1106846"></a>

## FStructUtilsEditorModule::OnPostGarbageCollect

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorModule.h, строка 80 · prototype

```
void FStructUtilsEditorModule::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106543)

<a id="sym-1106847"></a>

## UE::StructUtils::CreateUserDefinedStructFromDescs

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorUtils.h, строка 36 · prototype

```
UE_API TValueOrError<UUserDefinedStruct *,void> UE::StructUtils::CreateUserDefinedStructFromDescs(TNotNull<UObject * > UserDefinedStructOuter,const FInstancedPropertyBag & PropertyBag,FName UserDefinedStructName,const FCreateUserDefinedStructArgs & Args)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106553)

Комментарий исходника

```
@return a new user defined struct created from a property bag.
Fails if the name is already used by another asset
or if the asset could not be created
or the FInstancedPropertyBag contains type that are not supported by UserDefinedStruct.
```

<a id="sym-1106848"></a>

## UE::StructUtils::UpdateUserDefinedStructFromDescs

Source/Editor/StructUtilsEditor/Public/StructUtilsEditorUtils.h, строка 43 · prototype

```
UE_API TValueOrError<bool,void> UE::StructUtils::UpdateUserDefinedStructFromDescs(TNotNull<UUserDefinedStruct * > Struct,const FInstancedPropertyBag & PropertyBag)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106554)

Комментарий исходника

```
Update, if needed, an existing user defined struct to have the exact same properties and default value as the property bag.
@return true if an update occurs.
Fails if FInstancedPropertyBag contains type that are not supported by UserDefinedStruct.
```

<a id="sym-1106849"></a>

## UE::StructUtils::Metadata::AreCategoriesEnabled

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 68 · prototype

```
bool UE::StructUtils::Metadata::AreCategoriesEnabled(const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106558)

Комментарий исходника

```
If organizing by category is enabled for this property.
```

<a id="sym-1106850"></a>

## UE::StructUtils::Metadata::EnableCategories

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 70 · prototype

```
void UE::StructUtils::Metadata::EnableCategories(FPropertyBagPropertyDesc & OutDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106559)

Комментарий исходника

```
Enable category organization for this property.
```

<a id="sym-1106851"></a>

## UE::StructUtils::Metadata::DisableCategories

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 72 · prototype

```
void UE::StructUtils::Metadata::DisableCategories(FPropertyBagPropertyDesc & OutDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106560)

Комментарий исходника

```
Disable category organization for this property.
```

<a id="sym-1106852"></a>

## UE::StructUtils::Metadata::SetCategory

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 74 · prototype

```
void UE::StructUtils::Metadata::SetCategory(FPropertyBagPropertyDesc & OutDesc,const FString & InGroupLabel,bool bAutoEnableCategories=true)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106562)

Комментарий исходника

```
Set the category for this property.
```

<a id="sym-1106853"></a>

## UE::StructUtils::Metadata::RemoveCategory

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 76 · prototype

```
void UE::StructUtils::Metadata::RemoveCategory(FPropertyBagPropertyDesc & OutDesc,bool bAutoDisableCategories=true)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106563)

Комментарий исходника

```
Remove the category for this property.
```

<a id="sym-1106854"></a>

## UE::StructUtils::Metadata::GetCategory

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 78 · prototype

```
FString UE::StructUtils::Metadata::GetCategory(const FPropertyBagPropertyDesc & InDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106565)

Комментарий исходника

```
Get the category for this property.
```

<a id="sym-1106855"></a>

## UE::StructUtils::Metadata::Specifiers::SupportsClamping

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 90 · prototype

```
bool UE::StructUtils::Metadata::Specifiers::SupportsClamping(const FPropertyBagPropertyDesc & InDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106566)

<a id="sym-1106856"></a>

## UE::StructUtils::Metadata::Specifiers::SupportsSettingUnits

Source/Editor/StructUtilsEditor/Public/StructUtilsMetadata.h, строка 91 · prototype

```
bool UE::StructUtils::Metadata::Specifiers::SupportsSettingUnits(const FPropertyBagPropertyDesc & InDesc)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106567)

<a id="sym-1106857"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 54 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogEditorStructViewer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1106858"></a>

## FStructViewerFilterFuncs::IfInChildOfStructsSet

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 56 · function

```
EStructFilterReturn FStructViewerFilterFuncs::IfInChildOfStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

AST · строки 56–76

```
58 Вызывает check(InStruct)
60 Если (InSet.Num())
63   Перебор — for (const UScriptStruct* CurStruct : InSet)
65     Если (InStruct->IsChildOf(CurStruct))
67       Возвращает EStructFilterReturn::Passed
71   Возвращает EStructFilterReturn::Failed
75 Возвращает EStructFilterReturn::NoItems
```

<a id="sym-1106859"></a>

## FStructViewerFilterFuncs::IfMatchesAllInChildOfStructsSet

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 78 · function

```
EStructFilterReturn FStructViewerFilterFuncs::IfMatchesAllInChildOfStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

AST · строки 78–100

```
80 Вызывает check(InStruct)
82 Если (InSet.Num())
85   Перебор — for (const UScriptStruct* CurStruct : InSet)
87     Если (!InStruct->IsChildOf(CurStruct))
90       Возвращает EStructFilterReturn::Failed
95   Возвращает EStructFilterReturn::Passed
99 Возвращает EStructFilterReturn::NoItems
```

<a id="sym-1106860"></a>

## FStructViewerFilterFuncs::IfInStructsSet

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 102 · function

```
EStructFilterReturn FStructViewerFilterFuncs::IfInStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

AST · строки 102–115

```
104 Вызывает check(InStruct)
106 Если (InSet.Num())
108   Возвращает InSet.Contains(InStruct) ? EStructFilterReturn::Passed : EStructFilterReturn::Failed
114 Возвращает EStructFilterReturn::NoItems
```

<a id="sym-1106861"></a>

## FStructHierarchy::FStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 120 · prototype

```
FStructHierarchy::FStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106902)

<a id="sym-1106862"></a>

## FStructHierarchy::~FStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 121 · prototype

```
FStructHierarchy::~FStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106903)

<a id="sym-1106863"></a>

## FStructHierarchy::Get

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 124 · prototype

```
FStructHierarchy & FStructHierarchy::Get()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106904)

Комментарий исходника

```
Get the singleton instance, creating it if required
```

<a id="sym-1106864"></a>

## FStructHierarchy::GetPtr

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 127 · prototype

```
FStructHierarchy * FStructHierarchy::GetPtr()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106905)

Комментарий исходника

```
Get the singleton instance, or null if it doesn't exist
```

<a id="sym-1106865"></a>

## FStructHierarchy::DestroyInstance

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 130 · prototype

```
void FStructHierarchy::DestroyInstance()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106906)

Комментарий исходника

```
Destroy the singleton instance
```

<a id="sym-1106866"></a>

## FStructHierarchy::DECLARE_MULTICAST_DELEGATE

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 133 · prototype

```
FStructHierarchy::DECLARE_MULTICAST_DELEGATE(FPopulateStructViewer)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FPopulateStructViewer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1106867"></a>

## FStructHierarchy::GetPopulateStructViewerDelegate

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 134 · function

```
FPopulateStructViewer & FStructHierarchy::GetPopulateStructViewerDelegate()
```

Границы Ctags · строки 134–137

```
136 Возвращает PopulateStructViewerDelegate
```

<a id="sym-1106868"></a>

## FStructHierarchy::GetStructRootNode

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 140 · function

```
TSharedRef<FStructViewerNodeData> FStructHierarchy::GetStructRootNode() const
```

Возвращает результат StructRootNode.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает StructRootNode.ToSharedRef()
```

<a id="sym-1106869"></a>

## FStructHierarchy::FindNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 151 · prototype

```
TSharedPtr<FStructViewerNodeData> FStructHierarchy::FindNodeByStructPath(const TSharedRef<FStructViewerNodeData> & InRootNode,const FSoftObjectPath & InStructPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106910)

Комментарий исходника

```
Finds the node, recursively going deeper into the hierarchy.
@param InRootNode	The node to start the search from.
@param InStructPath	The path name of the struct to find the node for.
@return The node.
```

<a id="sym-1106870"></a>

## FStructHierarchy::FindNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 152 · function

```
TSharedPtr<FStructViewerNodeData> FStructHierarchy::FindNodeByStructPath(const FSoftObjectPath & InStructPath)
```

AST · строки 152–155

```
154 Возвращает FindNodeByStructPath(GetStructRootNode(), InStructPath)
```

<a id="sym-1106871"></a>

## FStructHierarchy::UpdateStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 158 · prototype

```
void FStructHierarchy::UpdateStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106907)

Комментарий исходника

```
Update the struct hierarchy if it is pending a refresh
```

<a id="sym-1106872"></a>

## FStructHierarchy::DirtyStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 162 · prototype

```
void FStructHierarchy::DirtyStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106908)

Комментарий исходника

```
Dirty the struct hierarchy so it will be rebuilt on the next call to UpdateStructHierarchy
```

<a id="sym-1106873"></a>

## FStructHierarchy::PopulateStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 165 · prototype

```
void FStructHierarchy::PopulateStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106909)

Комментарий исходника

```
Populates the struct hierarchy tree, pulling in all the loaded and unloaded structs.
```

<a id="sym-1106874"></a>

## FStructHierarchy::FindAndRemoveNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 175 · prototype

```
bool FStructHierarchy::FindAndRemoveNodeByStructPath(const TSharedRef<FStructViewerNodeData> & InRootNode,const FSoftObjectPath & InStructPath)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106911)

Комментарий исходника

```
Recursively searches through the hierarchy to find and remove the asset. Used when deleting assets.

@param InRootNode	The node to start the search from.
@param InStructPath	The path name of the struct to delete

@return Returns true if the struct was found and deleted successfully.
```

<a id="sym-1106875"></a>

## FStructHierarchy::FindAndRemoveNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 176 · function

```
bool FStructHierarchy::FindAndRemoveNodeByStructPath(const FSoftObjectPath & InStructPath)
```

AST · строки 176–179

```
178 Возвращает FindAndRemoveNodeByStructPath(GetStructRootNode(), InStructPath)
```

<a id="sym-1106876"></a>

## FStructHierarchy::AddAsset

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 182 · prototype

```
void FStructHierarchy::AddAsset(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106912)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is added.
```

<a id="sym-1106877"></a>

## FStructHierarchy::RemoveAsset

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 185 · prototype

```
void FStructHierarchy::RemoveAsset(const FAssetData & InRemovedAssetData)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106913)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is removed.
```

<a id="sym-1106878"></a>

## FStructHierarchy::OnReloadComplete

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 188 · prototype

```
void FStructHierarchy::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106914)

Комментарий исходника

```
Called when reload has finished
```

<a id="sym-1106879"></a>

## FStructHierarchy::OnModulesChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 191 · prototype

```
void FStructHierarchy::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106915)

Комментарий исходника

```
Called when modules are loaded or unloaded
```

<a id="sym-1106880"></a>

## StructViewer::Helpers::IsStructAllowed

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 218 · function

```
bool StructViewer::Helpers::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const TWeakObjectPtr<const UScriptStruct> InStruct)
```

AST · строки 218–225

```
220 Если (InInitOptions.StructFilter.IsValid())
222   Возвращает InInitOptions.StructFilter->IsStructAllowed(InInitOptions, InStruct.Get(), MakeShared<FStructViewerFilterFuncs>())
224 Возвращает true
```

<a id="sym-1106881"></a>

## StructViewer::Helpers::IsStructAllowed_UnloadedStruct

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 232 · function

```
bool StructViewer::Helpers::IsStructAllowed_UnloadedStruct(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath)
```

AST · строки 232–239

```
234 Если (InInitOptions.StructFilter.IsValid())
236   Возвращает InInitOptions.StructFilter->IsUnloadedStructAllowed(InInitOptions, InStructPath, MakeShared<FStructViewerFilterFuncs>())
238 Возвращает true
```

<a id="sym-1106882"></a>

## StructViewer::Helpers::PassesFilter

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 247 · function

```
bool StructViewer::Helpers::PassesFilter(const FString & InTestString,const FTextFilterExpressionEvaluator & InTextFilter)
```

AST · строки 247–250

```
249 Возвращает InTextFilter.TestTextFilter(FBasicStringFilterExpressionContext(InTestString))
```

<a id="sym-1106883"></a>

## StructViewer::Helpers::AddChildren_Tree

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 265 · function

```
bool StructViewer::Helpers::AddChildren_Tree(const FStructViewerInitializationOptions & InInitOptions,const TSharedRef<FStructViewerNode> & InOutRootNode,const TSharedRef<FStructViewerNodeData> & InOriginalRootNode,const FTextFilterExpressionEvaluator & InTextFilter,const bool bInShowUnloadedStructs,const EStructViewerDeveloperType InAllowedDeveloperType,const bool bInInternalStructs,const TArray<const UScriptStruct * > & InternalStructs,const TArray<FDirectoryPath> & InternalPaths)
```

AST · строки 265–354

```
277 Объявляет — static const FString DeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir());
278 Объявляет — static const FString UserDeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameUserDeveloperDir());
280 Объявляет — const UScriptStruct* OriginalRootNodeStruct = InOriginalRootNode->GetStruct();
283 Объявляет — const FString GeneratedStructPathString = InOriginalRootNode->GetStructPath().ToString();
284 Объявляет — bool bPassesDeveloperFilter = true;
285 Если (InAllowedDeveloperType == EStructViewerDeveloperType::SVDT_None)
287   Записывает в bPassesDeveloperFilter значение !GeneratedStructPathString.StartsWith(DeveloperPathWithSlash)
289 Иначе
289   Если (InAllowedDeveloperType == EStructViewerDeveloperType::SVDT_CurrentUser)
291     Если (GeneratedStructPathString.StartsWith(DeveloperPathWithSlash))
293       Записывает в bPassesDeveloperFilter значение GeneratedStructPathString.StartsWith(UserDeveloperPathWithSlash)
299 Объявляет — bool bPassesInternalFilter = true;
300 Если (!bInInternalStructs && InternalPaths.Num() > 0)
302   Перебор — for (const FDirectoryPath& InternalPath : InternalPaths)
304     Если (GeneratedStructPathString.StartsWith(InternalPath.Path))
306       Записывает в bPassesInternalFilter значение false
307       Выходит из ближайшего цикла или switch — break;
311 Если (!bInInternalStructs && InternalStructs.Num() > 0 && bPassesInternalFilter && OriginalRootNodeStruct)
313   Перебор — for (const UScriptStruct* InternalStruct : InternalStructs)
315     Если (OriginalRootNodeStruct->IsChildOf(InternalStruct))
317       Записывает в bPassesInternalFilter значение false
318       Выходит из ближайшего цикла или switch — break;
324 Объявляет — bool bReturnPassesFilter = false;
325 Если (OriginalRootNodeStruct)
327   Записывает в bReturnPassesFilter значение bPassesDeveloperFilter && bPassesInternalFilter && IsStructAllowed(InInitOptions, OriginalRootNodeStruct) && (PassesFilter(InOriginalRootNode->GetStructName(), InTextFilter) || PassesFilter(InOriginalRootNode->GetStructDisplayName().ToString(), InTextFilter))
330 Иначе
332   Если (bInShowUnloadedStructs)
334     Записывает в bReturnPassesFilter значение bPassesDeveloperFilter && bPassesInternalFilter && IsStructAllowed_UnloadedStruct(InInitOptions, InOutRootNode->GetStructPath()) && (PassesFilter(InOriginalRootNode->GetStructName(), InTextFilter) || PassesFilter(InOriginalRootNode->GetStructDisplayName().ToString(), InTextFilter))
338 Вызывает InOutRootNode->PassedFilter(bReturnPassesFilter)
340 Перебор — for (const TSharedPtr<FStructViewerNodeData>& ChildNode : InOriginalRootNode->GetChildNodes())
342   Объявляет — TSharedRef<FStructViewerNode> NewNode = MakeShared<FStructViewerNode>(ChildNode.ToSharedRef(), InInitOptions.PropertyHandle, /*bPassedFilter*/false);
344   Объявляет — const bool bChildrenPassesFilter = AddChildren_Tree(InInitOptions, NewNode, ChildNode.ToSharedRef(), InTextFilter, bInShowUnloadedStructs, InAllowedDeveloperType, bInInternalStructs, InternalStructs, InternalPaths);
345   Обновляет bReturnPassesFilter операцией |= с bChildrenPassesFilter
347   Если (bChildrenPassesFilter)
349     Вызывает InOutRootNode->AddChild(NewNode)
353 Возвращает bReturnPassesFilter
```

<a id="sym-1106884"></a>

## StructViewer::Helpers::GetStructTree

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 368 · function

```
void StructViewer::Helpers::GetStructTree(const FStructViewerInitializationOptions & InInitOptions,TSharedPtr<FStructViewerNode> & InOutRootNode,const FTextFilterExpressionEvaluator & InTextFilter,const bool bInShowUnloadedStructs,const EStructViewerDeveloperType InAllowedDeveloperType=EStructViewerDeveloperType::SVDT_All,const bool bInInternalStructs=true,const TArray<const UScriptStruct * > & InternalStructs=TArray<const UScriptStruct * > (),const TArray<FDirectoryPath> & InternalPaths=TArray<FDirectoryPath> ())
```

AST · строки 368–385

```
379 Объявляет — const TSharedRef<FStructViewerNodeData> StructRootNode = FStructHierarchy::Get().GetStructRootNode();
382 Записывает в InOutRootNode значение MakeShared<FStructViewerNode>()
384 Вызывает AddChildren_Tree(InInitOptions, InOutRootNode.ToSharedRef(), StructRootNode, InTextFilter, bInShowUnloadedStructs, InAllowedDeveloperType, bInInternalStructs, InternalStructs, InternalPaths)
```

<a id="sym-1106885"></a>

## StructViewer::Helpers::AddChildren_List

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 400 · function

```
void StructViewer::Helpers::AddChildren_List(const FStructViewerInitializationOptions & InInitOptions,TArray<TSharedPtr<FStructViewerNode>> & InOutNodeList,const TSharedRef<FStructViewerNodeData> & InOriginalRootNode,const FTextFilterExpressionEvaluator & InTextFilter,const bool bInShowUnloadedStructs,const EStructViewerDeveloperType InAllowedDeveloperType,const bool bInInternalStructs,const TArray<const UScriptStruct * > & InternalStructs,const TArray<FDirectoryPath> & InternalPaths)
```

AST · строки 400–483

```
412 Объявляет — static const FString DeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir());
413 Объявляет — static const FString UserDeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameUserDeveloperDir());
415 Объявляет — const UScriptStruct* OriginalRootNodeStruct = InOriginalRootNode->GetStruct();
418 Объявляет — FString GeneratedStructPathString = InOriginalRootNode->GetStructPath().ToString();
419 Объявляет — bool bPassesDeveloperFilter = true;
420 Если (InAllowedDeveloperType == EStructViewerDeveloperType::SVDT_None)
422   Записывает в bPassesDeveloperFilter значение !GeneratedStructPathString.StartsWith(DeveloperPathWithSlash)
424 Иначе
424   Если (InAllowedDeveloperType == EStructViewerDeveloperType::SVDT_CurrentUser)
426     Если (GeneratedStructPathString.StartsWith(DeveloperPathWithSlash))
428       Записывает в bPassesDeveloperFilter значение GeneratedStructPathString.StartsWith(UserDeveloperPathWithSlash)
434 Объявляет — bool bPassesInternalFilter = true;
435 Если (!bInInternalStructs && InternalPaths.Num() > 0)
437   Перебор — for (const FDirectoryPath& InternalPath : InternalPaths)
439     Если (GeneratedStructPathString.StartsWith(InternalPath.Path))
441       Записывает в bPassesInternalFilter значение false
442       Выходит из ближайшего цикла или switch — break;
446 Если (!bInInternalStructs && InternalStructs.Num() > 0 && bPassesInternalFilter && OriginalRootNodeStruct)
448   Перебор — for (const UScriptStruct* InternalStruct : InternalStructs)
450     Если (OriginalRootNodeStruct->IsChildOf(InternalStruct))
452       Записывает в bPassesInternalFilter значение false
453       Выходит из ближайшего цикла или switch — break;
459 Объявляет — bool bPassedFilter = false;
460 Если (OriginalRootNodeStruct)
462   Записывает в bPassedFilter значение bPassesDeveloperFilter && bPassesInternalFilter && IsStructAllowed(InInitOptions, OriginalRootNodeStruct) && (PassesFilter(InOriginalRootNode->GetStructName(), InTextFilter) || PassesFilter(InOriginalRootNode->GetStructDisplayName().ToString(), InTextFilter))
465 Иначе
467   Если (bInShowUnloadedStructs)
469     Записывает в bPassedFilter значение bPassesDeveloperFilter && bPassesInternalFilter && IsStructAllowed_UnloadedStruct(InInitOptions, InOriginalRootNode->GetStructPath()) && (PassesFilter(InOriginalRootNode->GetStructName(), InTextFilter) || PassesFilter(InOriginalRootNode->GetStructDisplayName().ToString(), InTextFilter))
474 Если (bPassedFilter)
476   Вызывает InOutNodeList.Add(MakeShared<FStructViewerNode>(InOriginalRootNode, InInitOptions.PropertyHandle, bPassedFilter))
479 Перебор — for (const TSharedPtr<FStructViewerNodeData>& ChildNode : InOriginalRootNode->GetChildNodes())
481   Вызывает AddChildren_List(InInitOptions, InOutNodeList, ChildNode.ToSharedRef(), InTextFilter, bInShowUnloadedStructs, InAllowedDeveloperType, bInInternalStructs, InternalStructs, InternalPaths)
```

<a id="sym-1106886"></a>

## StructViewer::Helpers::GetStructList

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 497 · function

```
void StructViewer::Helpers::GetStructList(const FStructViewerInitializationOptions & InInitOptions,TArray<TSharedPtr<FStructViewerNode>> & InOutNodeList,const FTextFilterExpressionEvaluator & InTextFilter,const bool bInShowUnloadedStructs,const EStructViewerDeveloperType InAllowedDeveloperType=EStructViewerDeveloperType::SVDT_All,const bool bInInternalStructs=true,const TArray<const UScriptStruct * > & InternalStructs=TArray<const UScriptStruct * > (),const TArray<FDirectoryPath> & InternalPaths=TArray<FDirectoryPath> ())
```

AST · строки 497–515

```
508 Объявляет — const TSharedRef<FStructViewerNodeData> StructRootNode = FStructHierarchy::Get().GetStructRootNode();
511 Перебор — for (const TSharedPtr<FStructViewerNodeData>& ChildNode : StructRootNode->GetChildNodes())
513   Вызывает AddChildren_List(InInitOptions, InOutNodeList, ChildNode.ToSharedRef(), InTextFilter, bInShowUnloadedStructs, InAllowedDeveloperType, bInInternalStructs, InternalStructs, InternalPaths)
```

<a id="sym-1106887"></a>

## StructViewer::Helpers::OpenAssetEditor

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 520 · function

```
void StructViewer::Helpers::OpenAssetEditor(const UUserDefinedStruct * InStruct)
```

AST · строки 520–526

```
522 Если (InStruct)
524   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(const_cast<UUserDefinedStruct*>(InStruct))
```

<a id="sym-1106888"></a>

## StructViewer::Helpers::OpenStructInIDE

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 531 · function

```
void StructViewer::Helpers::OpenStructInIDE(const UScriptStruct * InStruct)
```

Передаёт управление FSourceCodeNavigation::NavigateToStruct с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает FSourceCodeNavigation::NavigateToStruct(InStruct)
```

<a id="sym-1106889"></a>

## StructViewer::Helpers::CopyStructPathToClipboard

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 539 · function

```
void StructViewer::Helpers::CopyStructPathToClipboard(const UScriptStruct * InStruct)
```

AST · строки 539–545

```
541 Если (InStruct)
543   Вызывает FPlatformApplicationMisc::ClipboardCopy(*InStruct->GetStructPathName().ToString())
```

<a id="sym-1106890"></a>

## StructViewer::Helpers::FindInContentBrowser

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 550 · function

```
void StructViewer::Helpers::FindInContentBrowser(const UScriptStruct * InStruct)
```

AST · строки 550–558

```
552 Если (InStruct)
554   Объявляет — TArray<UObject*> Objects;
555   Вызывает Objects.Add(const_cast<UScriptStruct*>(InStruct))
556   Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1106891"></a>

## StructViewer::Helpers::CreateMenu

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 560 · function

```
TSharedRef<SWidget> StructViewer::Helpers::CreateMenu(const UScriptStruct * InStruct)
```

AST · строки 560–603

```
563 Объявляет — TSharedPtr<FUICommandList> Commands;
565 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
566 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Commands);
568 Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InStruct))
570   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StructViewerMenuEditStructAsset", "Edit Struct..."), LOCTEXT("StructViewerMenuEditStructAsset_Tooltip", "Open the struct in the asset editor."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&StructViewer::Helpers::OpenAssetEditor, UserDefinedStruct)) )
577   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StructViewerMenuFindContent", "Find in Content Browser..."), LOCTEXT("StructViewerMenuFindContent_Tooltip", "Find in Content Browser"), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&StructViewer::Helpers::FindInContentBrowser, InStruct)) )
584 Иначе
586   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StructViewerMenuOpenSourceCode", "Open Source Code..."), LOCTEXT("StructViewerMenuOpenSourceCode_Tooltip", "Open the source file for this struct in the IDE."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&StructViewer::Helpers::OpenStructInIDE, InStruct)) )
594 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("StructViewerMenuCopyStructPath", "Copy Struct Path"), LOCTEXT("StructViewerMenuCopyStructPath_Tooltip", "Copies the path for this struct (e.g '/Script/Module.StructName') to the clipboard."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&StructViewer::Helpers::CopyStructPathToClipboard, InStruct)) )
602 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1106892"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 608 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStructItemDoubleClickDelegate,TSharedPtr<FStructViewerNode>)
```

Явное объявление · строки 608–608

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStructItemDoubleClickDelegate,TSharedPtr<FStructViewerNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1106893"></a>

## SStructItem::SLATE_BEGIN_ARGS

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 615 · function

```
SStructItem::SLATE_BEGIN_ARGS(SStructItem)
```

AST · строки 615–621

```
616 Инициализирует — : _StructDisplayName() , _bIsInStructViewer(true) , _bDynamicStructLoading(true) , _HighlightText() , _TextColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
621 Пустое тело функции.
```

<a id="sym-1106894"></a>

## SStructItem::SLATE_ARGUMENT

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 624 · function

```
SStructItem::SLATE_ARGUMENT(FText,StructDisplayName)
```

Границы Ctags · строки 624–746

```
649 Записывает в StructDisplayName значение InArgs._StructDisplayName
650 Записывает в bIsInStructViewer значение InArgs._bIsInStructViewer
651 Записывает в bDynamicStructLoading значение InArgs._bDynamicStructLoading
652 Записывает в AssociatedNode значение InArgs._AssociatedNode
653 Записывает в OnDoubleClicked значение InArgs._OnStructItemDoubleClicked
655 Объявляет — auto BuildToolTip = [this]() -> TSharedPtr<SToolTip> { TSharedPtr<SToolTip> ToolTip; TSharedPtr<IPropertyHandle> PropertyHandle = AssociatedNode->GetPropertyHandle(); if (PropertyHandle && AssociatedNode->IsRestricted()) { FText RestrictionToolTip; PropertyHandle->GenerateRestrictionToolTip(*AssociatedNode->GetStructName(), RestrictionToolTip); ToolTip = SNew(SToolTip).Text(RestrictionToolTip); } else if (!AssociatedNode->GetStructPath().IsNull()) { const UScriptStruct* Struct = AssociatedNode->GetStruct(); if (Struct != nullptr && Struct->GetBoolMetaDataHierarchical("ShowTooltip")) { const FText ToolTipText = FText::Format(LOCTEXT("ToolTipFormat", "{0}\n\n{1}"), AssociatedNode->GetStruct()->GetToolTipText(), FText::FromString(AssociatedNode->GetStructPath().ToString()) ); ToolTip = SNew(SToolTip).Text(ToolTipText); } else { ToolTip = SNew(SToolTip).Text(FText::FromString(AssociatedNode->GetStructPath().ToString())); } } return ToolTip; };
688 Объявляет — const bool bIsRestricted = AssociatedNode->IsRestricted();
690 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 6.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SStructItem::GetIconImage) .Visibility(this, &SStructItem::GetIconVisibility) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 3.0f, 6.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(StructDisplayName) .HighlightText(InArgs._HighlightText) .ColorAndOpacity(this, &SStructItem::GetTextColor) .ToolTip(BuildToolTip()) .IsEnabled(!bIsRestricted) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(SComboButton) .ContentPadding(FMargin(2.0f)) .Visibility(this, &SStructItem::ShowOptions) .OnGetMenuContent(this, &SStructItem::GenerateDropDown) ] ]
736 Записывает в TextColor значение InArgs._TextColor
738 Вызывает UE_LOGF(LogEditorStructViewer, VeryVerbose, "STRUCT [%ls]", *StructDisplayName.ToString())
740 Вызывает STableRow<TSharedPtr<FString>>::ConstructInternal( STableRow::FArguments() .ShowSelection(true) .OnDragDetected(InArgs._OnDragDetected), InOwnerTableView )
```

<a id="sym-1106895"></a>

## SStructItem::SLATE_ARGUMENT::__anon8ecb24260102

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 656 · function

```
TSharedPtr<SToolTip> SStructItem::SLATE_ARGUMENT::__anon8ecb24260102()
```

Лямбда AST · строки 656–686

```
655 Захват лямбды — [this]
657 Объявляет — TSharedPtr<SToolTip> ToolTip;
659 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = AssociatedNode->GetPropertyHandle();
660 Если (PropertyHandle && AssociatedNode->IsRestricted())
662   Объявляет — FText RestrictionToolTip;
663   Вызывает PropertyHandle->GenerateRestrictionToolTip(*AssociatedNode->GetStructName(), RestrictionToolTip)
665   Записывает в ToolTip значение SNew(SToolTip).Text(RestrictionToolTip)
667 Иначе
667   Если (!AssociatedNode->GetStructPath().IsNull())
669     Объявляет — const UScriptStruct* Struct = AssociatedNode->GetStruct();
670     Если (Struct != nullptr && Struct->GetBoolMetaDataHierarchical("ShowTooltip"))
672       Объявляет — const FText ToolTipText = FText::Format(LOCTEXT("ToolTipFormat", "{0}\n\n{1}"), AssociatedNode->GetStruct()->GetToolTipText(), FText::FromString(AssociatedNode->GetStructPath().ToString()) );
677       Записывает в ToolTip значение SNew(SToolTip).Text(ToolTipText)
679     Иначе
681       Записывает в ToolTip значение SNew(SToolTip).Text(FText::FromString(AssociatedNode->GetStructPath().ToString()))
685 Возвращает ToolTip
```

<a id="sym-1106896"></a>

## SStructItem::OnMouseButtonDoubleClick

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 749 · function

```
FReply SStructItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 749–775

```
752 Если (bIsInStructViewer)
754   Если (bDynamicStructLoading && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
756     Вызывает AssociatedNode->LoadStruct()
760   Если (const UUserDefinedStruct* UserDefinedStruct = AssociatedNode->GetStructAsset())
762     Вызывает StructViewer::Helpers::OpenAssetEditor(UserDefinedStruct)
764   Иначе
764     Если (const UScriptStruct* Struct = AssociatedNode->GetStruct())
766       Вызывает StructViewer::Helpers::OpenStructInIDE(Struct)
769 Иначе
771   Вызывает OnDoubleClicked.ExecuteIfBound(AssociatedNode)
774 Возвращает FReply::Handled()
```

<a id="sym-1106897"></a>

## SStructItem::ShowOptions

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 777 · function

```
EVisibility SStructItem::ShowOptions() const
```

AST · строки 777–783

```
780 Возвращает (bIsInStructViewer && AssociatedNode->GetStruct()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1106898"></a>

## SStructItem::GenerateDropDown

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 790 · function

```
TSharedRef<SWidget> SStructItem::GenerateDropDown()
```

AST · строки 790–798

```
792 Если (const UScriptStruct* Struct = AssociatedNode->GetStruct())
794   Возвращает StructViewer::Helpers::CreateMenu(Struct)
797 Возвращает SNullWidget::NullWidget
```

<a id="sym-1106899"></a>

## SStructItem::GetTextColor

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 801 · function

```
FSlateColor SStructItem::GetTextColor() const
```

AST · строки 801–813

```
803 Объявляет — const TSharedPtr<ITypedTableView<TSharedPtr<FString>>> OwnerWidget = OwnerTablePtr.Pin();
804 Объявляет — const TSharedPtr<FString>* MyItem = OwnerWidget->Private_ItemFromWidget(this);
805 Объявляет — const bool bIsSelected = OwnerWidget->Private_IsItemSelected(*MyItem);
807 Если (bIsSelected)
809   Возвращает FSlateColor::UseForeground()
812 Возвращает TextColor
```

<a id="sym-1106900"></a>

## SStructItem::GetIconImage

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 815 · function

```
const FSlateBrush * SStructItem::GetIconImage() const
```

AST · строки 815–823

```
817 Если (!AssociatedNode)
819   Возвращает nullptr
822 Возвращает FSlateIconFinder::FindIconBrushForClass(AssociatedNode->GetStruct(), "ClassIcon.Object")
```

<a id="sym-1106901"></a>

## SStructItem::GetIconVisibility

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 825 · function

```
EVisibility SStructItem::GetIconVisibility() const
```

AST · строки 825–831

```
827 Объявляет — const UScriptStruct* Struct = AssociatedNode ? AssociatedNode->GetStruct() : nullptr;
828 Возвращает Struct && Struct->GetBoolMetaDataHierarchical("ShowIcon") && GetIconImage() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1106902"></a>

## FStructHierarchy::FStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 853 · function

```
FStructHierarchy::FStructHierarchy()
```

AST · строки 853–867

```
856 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
857 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FStructHierarchy::DirtyStructHierarchy)
858 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddRaw(this, &FStructHierarchy::AddAsset)
859 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FStructHierarchy::RemoveAsset)
862 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FStructHierarchy::OnReloadComplete)
864 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FStructHierarchy::OnModulesChanged)
866 Вызывает PopulateStructHierarchy()
```

<a id="sym-1106903"></a>

## FStructHierarchy::~FStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 869 · function

```
FStructHierarchy::~FStructHierarchy()
```

AST · строки 869–887

```
872 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
874   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
875   Если (AssetRegistry)
877     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
878     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
879     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
883   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
886 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
```

<a id="sym-1106904"></a>

## FStructHierarchy::Get

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 889 · function

```
FStructHierarchy & FStructHierarchy::Get()
```

Границы Ctags · строки 889–897

```
891 Если (!Singleton)
893   Записывает в Singleton значение MakeUnique<FStructHierarchy>()
894   Вызывает Singleton->PopulateStructHierarchy()
896 Возвращает *Singleton
```

<a id="sym-1106905"></a>

## FStructHierarchy::GetPtr

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 899 · function

```
FStructHierarchy * FStructHierarchy::GetPtr()
```

Возвращает результат Singleton.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает Singleton.Get()
```

<a id="sym-1106906"></a>

## FStructHierarchy::DestroyInstance

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 904 · function

```
void FStructHierarchy::DestroyInstance()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает Singleton.Reset()
```

<a id="sym-1106907"></a>

## FStructHierarchy::UpdateStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 909 · function

```
void FStructHierarchy::UpdateStructHierarchy()
```

AST · строки 909–916

```
911 Если (bRefreshStructHierarchy)
913   Записывает в bRefreshStructHierarchy значение false
914   Вызывает PopulateStructHierarchy()
```

<a id="sym-1106908"></a>

## FStructHierarchy::DirtyStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 918 · function

```
void FStructHierarchy::DirtyStructHierarchy()
```

Выполняет присваивание bRefreshStructHierarchy из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 918–921

```
920 Записывает в bRefreshStructHierarchy значение true
```

<a id="sym-1106909"></a>

## FStructHierarchy::PopulateStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 923 · function

```
void FStructHierarchy::PopulateStructHierarchy()
```

AST · строки 923–1004

```
925 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("RebuildingStructHierarchy", "Rebuilding Struct Hierarchy"));
926 Вызывает SlowTask.MakeDialog()
929 Записывает в StructRootNode значение MakeShared<FStructViewerNodeData>()
933 Объявляет — TMap<const UScriptStruct*, TSharedPtr<FStructViewerNodeData>> DataNodes;
934 Вызывает DataNodes.Add(nullptr, StructRootNode)
936 Объявляет — TSet<const UScriptStruct*> Visited;
937 Объявляет — UPackage* TransientPackage = GetTransientPackage();
940 Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
942   Объявляет — const UScriptStruct* CurrentStruct = *StructIt;
943   Если (Visited.Contains(CurrentStruct) || CurrentStruct->GetOutermost() == TransientPackage)
946     Переходит к следующей итерации — continue;
949   Цикл с условием — while (CurrentStruct)
951     Объявляет — const UScriptStruct* SuperStruct = Cast<UScriptStruct>(CurrentStruct->GetSuperStruct());
953     Объявляет — TSharedPtr<FStructViewerNodeData>& ParentEntryRef = DataNodes.FindOrAdd(SuperStruct);
954     Если (!ParentEntryRef.IsValid())
956       Вызывает check(SuperStruct)
957       Записывает в ParentEntryRef значение MakeShared<FStructViewerNodeData>(SuperStruct)
961     Объявляет — TSharedPtr<FStructViewerNodeData> ParentEntry = ParentEntryRef;
963     Объявляет — TSharedPtr<FStructViewerNodeData>& MyEntryRef = DataNodes.FindOrAdd(CurrentStruct);
964     Если (!MyEntryRef.IsValid())
966       Записывает в MyEntryRef значение MakeShared<FStructViewerNodeData>(CurrentStruct)
970     Если (!Visited.Contains(CurrentStruct))
972       Вызывает ParentEntry->AddChild(MyEntryRef.ToSharedRef())
973       Вызывает Visited.Add(CurrentStruct)
976     Записывает в CurrentStruct значение SuperStruct
983 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
985 Объявляет — FARFilter Filter;
986 Вызывает Filter.ClassPaths.Add(UUserDefinedStruct::StaticClass()->GetClassPathName())
987 Записывает в Filter.bRecursiveClasses значение true
989 Объявляет — TArray<FAssetData> UserDefinedStructsList;
990 Вызывает AssetRegistryModule.Get().GetAssets(Filter, UserDefinedStructsList)
992 Перебор — for (const FAssetData& UserDefinedStructData : UserDefinedStructsList)
994   Если (!UserDefinedStructData.IsAssetLoaded())
997     Вызывает StructRootNode->AddChild(MakeShared<FStructViewerNodeData>(UserDefinedStructData))
1003 Вызывает PopulateStructViewerDelegate.Broadcast()
```

<a id="sym-1106910"></a>

## FStructHierarchy::FindNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1006 · function

```
TSharedPtr<FStructViewerNodeData> FStructHierarchy::FindNodeByStructPath(const TSharedRef<FStructViewerNodeData> & InRootNode,const FSoftObjectPath & InStructPath)
```

AST · строки 1006–1026

```
1009 Если (InRootNode->GetStructPath() == InStructPath)
1011   Возвращает InRootNode
1015 Перебор — for (const TSharedPtr<FStructViewerNodeData>& ChildNode : InRootNode->GetChildNodes())
1018   Объявляет — TSharedPtr<FStructViewerNodeData> ReturnNode = FindNodeByStructPath(ChildNode.ToSharedRef(), InStructPath);
1019   Если (ReturnNode)
1021     Возвращает ReturnNode
1025 Возвращает nullptr
```

<a id="sym-1106911"></a>

## FStructHierarchy::FindAndRemoveNodeByStructPath

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1028 · function

```
bool FStructHierarchy::FindAndRemoveNodeByStructPath(const TSharedRef<FStructViewerNodeData> & InRootNode,const FSoftObjectPath & InStructPath)
```

AST · строки 1028–1047

```
1031 Если (InRootNode->RemoveChild(InStructPath))
1033   Возвращает true
1037 Перебор — for (const TSharedPtr<FStructViewerNodeData>& ChildNode : InRootNode->GetChildNodes())
1040   Если (FindAndRemoveNodeByStructPath(ChildNode.ToSharedRef(), InStructPath))
1042     Возвращает true
1046 Возвращает false
```

<a id="sym-1106912"></a>

## FStructHierarchy::AddAsset

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1049 · function

```
void FStructHierarchy::AddAsset(const FAssetData & InAddedAssetData)
```

AST · строки 1049–1070

```
1051 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1052 Если (!AssetRegistryModule.Get().IsLoadingAssets())
1055   Объявляет — UClass* AssetClass = InAddedAssetData.GetClass();
1057   Если (AssetClass && AssetClass->IsChildOf(UScriptStruct::StaticClass()))
1060     Если (!FindNodeByStructPath(InAddedAssetData.GetSoftObjectPath()))
1063       Вызывает StructRootNode->AddChild(MakeShared<FStructViewerNodeData>(InAddedAssetData))
1066       Вызывает PopulateStructViewerDelegate.Broadcast()
```

<a id="sym-1106913"></a>

## FStructHierarchy::RemoveAsset

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1072 · function

```
void FStructHierarchy::RemoveAsset(const FAssetData & InRemovedAssetData)
```

AST · строки 1072–1079

```
1074 Если (FindAndRemoveNodeByStructPath(InRemovedAssetData.GetSoftObjectPath()))
1077   Вызывает PopulateStructViewerDelegate.Broadcast()
```

<a id="sym-1106914"></a>

## FStructHierarchy::OnReloadComplete

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1081 · function

```
void FStructHierarchy::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление DirtyStructHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает DirtyStructHierarchy()
```

<a id="sym-1106915"></a>

## FStructHierarchy::OnModulesChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1086 · function

```
void FStructHierarchy::OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

AST · строки 1086–1092

```
1088 Если (ReasonForChange == EModuleChangeReason::ModuleLoaded || ReasonForChange == EModuleChangeReason::ModuleUnloaded)
1090   Вызывает DirtyStructHierarchy()
```

<a id="sym-1106916"></a>

## SStructViewer::Construct

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1095 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SStructViewer::Construct(const FArguments & InArgs,const FStructViewerInitializationOptions & InInitOptions)
```

AST · строки 1095–1352

```
1097 Записывает в bNeedsRefresh значение true
1098 Записывает в NumStructs значение 0
1100 Записывает в bCanShowInternalStructs значение true
1103 Вызывает UStructViewerSettings::OnSettingChanged().AddSP(this, &SStructViewer::HandleSettingChanged)
1105 Записывает в InitOptions значение InInitOptions
1107 Записывает в OnStructPicked значение InArgs._OnStructPickedDelegate
1109 Записывает в TextFilterPtr значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::BasicString))
1111 Записывает в bSaveExpansionStates значение true
1112 Записывает в bPendingSetExpansionStates значение false
1114 Записывает в bEnableStructDynamicLoading значение InInitOptions.bEnableStructDynamicLoading
1116 Объявляет — EVisibility HeaderVisibility = (this->InitOptions.Mode == EStructViewerMode::StructBrowsing) ? EVisibility::Visible : EVisibility::Collapsed;
1119 Записывает в bShowUnloadedStructs значение InitOptions.bShowUnloadedStructs
1120 Объявляет — bool bHasTitle = InitOptions.ViewerTitleString.IsEmpty() == false;
1123 Если (InitOptions.DisplayMode == EStructViewerDisplayMode::DefaultView)
1126   Если (InitOptions.Mode == EStructViewerMode::StructBrowsing)
1128     Записывает в InitOptions.DisplayMode значение EStructViewerDisplayMode::TreeView
1130   Иначе
1132     Записывает в InitOptions.DisplayMode значение EStructViewerDisplayMode::ListView
1137 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
1138 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
1139 Объявляет — FOnContextMenuOpening OnContextMenuOpening;
1140 Если (InitOptions.Mode == EStructViewerMode::StructBrowsing)
1142   Записывает в OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SStructViewer::BuildMenuWidget)
1145 Вызывает SAssignNew(StructList, SListView<TSharedPtr<FStructViewerNode>>) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&RootTreeItems) // Generates the actual widget for a tree item .OnGenerateRow(this, &SStructViewer::OnGenerateRowForStructViewer) // Generates the right click menu. .OnContextMenuOpening(OnContextMenuOpening) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SStructViewer::OnStructViewerSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) +SHeaderRow::Column(TEXT("Struct")) .DefaultLabel(NSLOCTEXT("StructViewer", "Struct", "Struct")) )
1162 Вызывает SAssignNew(StructTree, STreeView<TSharedPtr<FStructViewerNode>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootTreeItems) // Called to child items for any given parent item .OnGetChildren(this, &SStructViewer::OnGetChildrenForStructViewerTree) // Called to handle recursively expanding/collapsing items .OnSetExpansionRecursive(this, &SStructViewer::SetAllExpansionStates_Helper) // Generates the actual widget for a tree item .OnGenerateRow(this, &SStructViewer::OnGenerateRowForStructViewer) // Generates the right click menu. .OnContextMenuOpening(OnContextMenuOpening) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SStructViewer::OnStructViewerSelectionChanged) // Called when the expansion state of an item changes .OnExpansionChanged(this, &SStructViewer::OnStructViewerExpansionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(TEXT("Struct")) .DefaultLabel(NSLOCTEXT("StructViewer", "Struct", "Struct")) )
1185 Объявляет — TSharedRef<STreeView<TSharedPtr<FStructViewerNode>>> StructTreeView = StructTree.ToSharedRef();
1186 Объявляет — TSharedRef<SListView<TSharedPtr<FStructViewerNode>>> StructListView = StructList.ToSharedRef();
1189 Объявляет — TSharedPtr<SWidget> StructViewerContent = SNew(SBox) .MaxDesiredHeight(800.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(InitOptions.bShowBackgroundBorder ? "ToolPanel.GroupBorder" : "NoBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(bHasTitle ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(FAppStyle::GetColor("MultiboxHookColor")) .Text(InitOptions.ViewerTitleString) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f, 2.0f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SStructViewer::OnFilterTextChanged) .OnTextCommitted(this, &SStructViewer::OnFilterTextCommitted) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Visibility(HeaderVisibility) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, StructTreeView) .Visibility(InitOptions.DisplayMode == EStructViewerDisplayMode::TreeView ? EVisibility::Visible : EVisibility::Collapsed) [ StructTreeView ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, StructListView) .Visibility(InitOptions.DisplayMode == EStructViewerDisplayMode::ListView ? EVisibility::Visible : EVisibility::Collapsed) [ StructListView ] ] ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] ] // Bottom panel +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Asset count +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8, 0) [ SNew(STextBlock) .Text(this, &SStructViewer::GetStructCountText) ] // View mode combo button +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ViewOptionsComboButton, SComboButton) .ContentPadding(0) .ForegroundColor(this, &SStructViewer::GetViewButtonForegroundColor) .ButtonStyle(FAppStyle::Get(), "ToggleButton") // Use the tool bar item style for this button .OnGetMenuContent(this, &SStructViewer::GetViewButtonContent) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage).Image(FAppStyle::GetBrush("GenericViewButton")) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("ViewButton", "View Options")) ] ] ] ] ] ];
1322 Если (ViewOptionsComboButton.IsValid())
1324   Вызывает ViewOptionsComboButton->SetVisibility(InitOptions.bAllowViewOptions ? EVisibility::Visible : EVisibility::Collapsed)
1329 Если (InitOptions.Mode == EStructViewerMode::StructPicker && InitOptions.DisplayMode == EStructViewerDisplayMode::ListView)
1331   Операция — this->ChildSlot [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FStructViewerNode>>, SearchBox, StructList) [ StructViewerContent.ToSharedRef() ] ]
1339 Иначе
1341   Операция — this->ChildSlot [ StructViewerContent.ToSharedRef() ]
1348 Вызывает FStructHierarchy::Get().GetPopulateStructViewerDelegate().AddSP(this, &SStructViewer::Refresh)
1351 Записывает в bPendingFocusNextFrame значение true
```

<a id="sym-1106917"></a>

## SStructViewer::GetContent

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1355 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SStructViewer::GetContent()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1355–1358

```
1357 Возвращает SharedThis(this)
```

<a id="sym-1106918"></a>

## SStructViewer::~SStructViewer

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1360 · function

```
SStructViewer::~SStructViewer()
```

AST · строки 1360–1370

```
1363 Если (FStructHierarchy* StructHierarchy = FStructHierarchy::GetPtr())
1365   Вызывает StructHierarchy->GetPopulateStructViewerDelegate().RemoveAll(this)
1369 Вызывает UStructViewerSettings::OnSettingChanged().RemoveAll(this)
```

<a id="sym-1106919"></a>

## SStructViewer::ClearSelection

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1372 · function

```
void SStructViewer::ClearSelection()
```

Передаёт управление StructTree->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1372–1375

```
1374 Вызывает StructTree->ClearSelection()
```

<a id="sym-1106920"></a>

## SStructViewer::OnGetChildrenForStructViewerTree

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1377 · function

```
void SStructViewer::OnGetChildrenForStructViewerTree(TSharedPtr<FStructViewerNode> InParent,TArray<TSharedPtr<FStructViewerNode>> & OutChildren)
```

AST · строки 1377–1381

```
1380 Записывает в OutChildren значение InParent->GetChildNodes()
```

<a id="sym-1106921"></a>

## SStructViewer::OnStructViewerSelectionChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1383 · function

```
void SStructViewer::OnStructViewerSelectionChanged(TSharedPtr<FStructViewerNode> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1383–1412

```
1386 Если (SelectInfo == ESelectInfo::OnNavigation && InitOptions.DisplayMode == EStructViewerDisplayMode::ListView)
1388   Завершает вызов без значения
1392 Если (Item.IsValid() == false || Item->IsRestricted())
1394   Завершает вызов без значения
1397 Если (InitOptions.Mode != EStructViewerMode::StructBrowsing)
1400   Вызывает Item->LoadStruct()
1403   Если (Item->PassedFilter())
1405     Вызывает OnStructPicked.ExecuteIfBound(Item->GetStruct())
1407   Иначе
1409     Вызывает OnStructPicked.ExecuteIfBound(nullptr)
```

<a id="sym-1106922"></a>

## SStructViewer::OnStructViewerExpansionChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1414 · function

```
void SStructViewer::OnStructViewerExpansionChanged(TSharedPtr<FStructViewerNode> Item,bool bExpanded)
```

AST · строки 1414–1423

```
1417 Если (!Item.IsValid() || Item->IsRestricted())
1419   Завершает вызов без значения
1422 Вызывает ExpansionStateMap.Add(Item->GetStructPath(), bExpanded)
```

<a id="sym-1106923"></a>

## SStructViewer::BuildMenuWidget

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1425 · function

```
TSharedPtr<SWidget> SStructViewer::BuildMenuWidget()
```

AST · строки 1425–1457

```
1427 Объявляет — TArray<TSharedPtr<FStructViewerNode>> SelectedList;
1430 Если (InitOptions.DisplayMode == EStructViewerDisplayMode::TreeView)
1432   Записывает в SelectedList значение StructTree->GetSelectedItems()
1434 Иначе
1436   Записывает в SelectedList значение StructList->GetSelectedItems()
1440 Если (SelectedList.Num() == 0)
1442   Возвращает SNullWidget::NullWidget
1446 Объявляет — const UScriptStruct* RightClickStruct = SelectedList[0]->GetStruct();
1447 Если (bEnableStructDynamicLoading && !RightClickStruct)
1449   Вызывает SelectedList[0]->LoadStruct()
1450   Записывает в RightClickStruct значение SelectedList[0]->GetStruct()
1453   Вызывает Refresh()
1456 Возвращает StructViewer::Helpers::CreateMenu(RightClickStruct)
```

<a id="sym-1106924"></a>

## SStructViewer::OnGenerateRowForStructViewer

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1459 · function

```
TSharedRef<ITableRow> SStructViewer::OnGenerateRowForStructViewer(TSharedPtr<FStructViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1459–1484

```
1462 Объявляет — float AlphaValue = Item->PassedFilter() ? 1.0f : 0.5f;
1463 Объявляет — TSharedRef<SStructItem> ReturnRow = SNew(SStructItem, OwnerTable) .StructDisplayName(Item->GetStructDisplayName(InitOptions.NameTypeToDisplay)) .HighlightText(SearchBox->GetText()) .TextColor(FLinearColor(1.0f, 1.0f, 1.0f, AlphaValue)) .AssociatedNode(Item) .bIsInStructViewer(InitOptions.Mode == EStructViewerMode::StructBrowsing) .bDynamicStructLoading(bEnableStructDynamicLoading) .OnDragDetected(this, &SStructViewer::OnDragDetected) .OnStructItemDoubleClicked(FOnStructItemDoubleClickDelegate::CreateSP(this, &SStructViewer::ToggleExpansionState_Helper));
1474 Если (!bPendingSetExpansionStates)
1476   Объявляет — bool* bIsExpanded = ExpansionStateMap.Find(Item->GetStructPath());
1477   Если (bIsExpanded && *bIsExpanded)
1479     Записывает в bPendingSetExpansionStates значение true
1483 Возвращает ReturnRow
```

<a id="sym-1106925"></a>

## SStructViewer::GetSelectedItems

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1486 · function

```
const TArray<TSharedPtr<FStructViewerNode>> SStructViewer::GetSelectedItems() const
```

AST · строки 1486–1493

```
1488 Если (InitOptions.DisplayMode == EStructViewerDisplayMode::ListView)
1490   Возвращает StructList->GetSelectedItems()
1492 Возвращает StructTree->GetSelectedItems()
```

<a id="sym-1106926"></a>

## SStructViewer::GetNumItems

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1495 · function

```
const int SStructViewer::GetNumItems() const
```

AST · строки 1495–1498

```
1497 Возвращает NumStructs
```

<a id="sym-1106927"></a>

## SStructViewer::GetViewButtonForegroundColor

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1500 · function

```
FSlateColor SStructViewer::GetViewButtonForegroundColor() const
```

AST · строки 1500–1506

```
1502 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
1503 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
1505 Возвращает ViewOptionsComboButton->IsHovered() ? FAppStyle::GetSlateColor(InvertedForegroundName) : FAppStyle::GetSlateColor(DefaultForegroundName)
```

<a id="sym-1106928"></a>

## SStructViewer::GetViewButtonContent

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1508 · function

```
TSharedRef<SWidget> SStructViewer::GetViewButtonContent()
```

AST · строки 1508–1578

```
1512 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/ true);
1514 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ExpandAll", "Expand All"), LOCTEXT("ExpandAll_Tooltip", "Expands the entire tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SStructViewer::SetAllExpansionStates, bool(true))), NAME_None, EUserInterfaceActionType::Button)
1515 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CollapseAll", "Collapse All"), LOCTEXT("CollapseAll_Tooltip", "Collapses the entire tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SStructViewer::SetAllExpansionStates, bool(false))), NAME_None, EUserInterfaceActionType::Button)
1517 Вызывает MenuBuilder.BeginSection("Filters", LOCTEXT("StructViewerFiltersHeading", "Struct Filters"))
1519 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInternalStructsOption", "Show Internal Structs"), LOCTEXT("ShowInternalStructsOptionToolTip", "Shows internal-use only structs in the view."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructViewer::ToggleShowInternalStructs), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructViewer::IsShowingInternalStructs) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1532 Вызывает MenuBuilder.EndSection()
1534 Вызывает MenuBuilder.BeginSection("DeveloperViewType", LOCTEXT("DeveloperViewTypeHeading", "Developer Folder Filter"))
1536 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoneDeveloperViewOption", "None"), LOCTEXT("NoneDeveloperViewOptionToolTip", "Filter structs to show no structs in developer folders."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructViewer::SetCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructViewer::IsCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_None) ), NAME_None, EUserInterfaceActionType::RadioButton )
1549 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CurrentUserDeveloperViewOption", "Current Developer"), LOCTEXT("CurrentUserDeveloperViewOptionToolTip", "Filter structs to allow structs in the current user's development folder."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructViewer::SetCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_CurrentUser), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructViewer::IsCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_CurrentUser) ), NAME_None, EUserInterfaceActionType::RadioButton )
1562 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AllUsersDeveloperViewOption", "All Developers"), LOCTEXT("AllUsersDeveloperViewOptionToolTip", "Filter structs to allow structs in all users' development folders."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStructViewer::SetCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_All), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SStructViewer::IsCurrentDeveloperViewType, EStructViewerDeveloperType::SVDT_All) ), NAME_None, EUserInterfaceActionType::RadioButton )
1575 Вызывает MenuBuilder.EndSection()
1577 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1106929"></a>

## SStructViewer::SetCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1580 · function

```
void SStructViewer::SetCurrentDeveloperViewType(EStructViewerDeveloperType NewType)
```

AST · строки 1580–1587

```
1582 Если (ensure((int)NewType < (int)EStructViewerDeveloperType::SVDT_Max) && NewType != GetDefault<UStructViewerSettings>()->DeveloperFolderType)
1584   Записывает в GetMutableDefault<UStructViewerSettings>()->DeveloperFolderType значение NewType
1585   Вызывает GetMutableDefault<UStructViewerSettings>()->PostEditChange()
```

<a id="sym-1106930"></a>

## SStructViewer::GetCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1589 · function

```
EStructViewerDeveloperType SStructViewer::GetCurrentDeveloperViewType() const
```

AST · строки 1589–1597

```
1591 Если (!InitOptions.bAllowViewOptions)
1593   Возвращает EStructViewerDeveloperType::SVDT_All
1596 Возвращает GetDefault<UStructViewerSettings>()->DeveloperFolderType
```

<a id="sym-1106931"></a>

## SStructViewer::IsCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1599 · function

```
bool SStructViewer::IsCurrentDeveloperViewType(EStructViewerDeveloperType ViewType) const
```

AST · строки 1599–1602

```
1601 Возвращает GetCurrentDeveloperViewType() == ViewType
```

<a id="sym-1106932"></a>

## SStructViewer::GetInternalOnlyStructs

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1604 · function

```
void SStructViewer::GetInternalOnlyStructs(TArray<TSoftObjectPtr<const UScriptStruct>> & Structs)
```

AST · строки 1604–1611

```
1606 Если (!InitOptions.bAllowViewOptions)
1608   Завершает вызов без значения
1610 Записывает в Structs значение GetDefault<UStructViewerProjectSettings>()->InternalOnlyStructs
```

<a id="sym-1106933"></a>

## SStructViewer::GetInternalOnlyPaths

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1613 · function

```
void SStructViewer::GetInternalOnlyPaths(TArray<FDirectoryPath> & Paths)
```

AST · строки 1613–1620

```
1615 Если (!InitOptions.bAllowViewOptions)
1617   Завершает вызов без значения
1619 Записывает в Paths значение GetDefault<UStructViewerProjectSettings>()->InternalOnlyPaths
```

<a id="sym-1106934"></a>

## SStructViewer::GetStructCountText

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1622 · function

```
FText SStructViewer::GetStructCountText() const
```

AST · строки 1622–1633

```
1624 Объявляет — const int32 NumSelectedStructs = GetSelectedItems().Num();
1625 Если (NumSelectedStructs == 0)
1627   Возвращает FText::Format(LOCTEXT("StructCountLabel", "{0} {0}|plural(one=item,other=items)"), NumStructs)
1629 Иначе
1631   Возвращает FText::Format(LOCTEXT("StructCountLabelPlusSelection", "{0} {0}|plural(one=item,other=items) ({1} selected)"), NumStructs, NumSelectedStructs)
```

<a id="sym-1106935"></a>

## SStructViewer::ExpandRootNodes

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1635 · function

```
void SStructViewer::ExpandRootNodes()
```

AST · строки 1635–1642

```
1637 Цикл — for (int32 NodeIdx = 0; NodeIdx < RootTreeItems.Num(); ++NodeIdx)
1639   Вызывает ExpansionStateMap.Add(RootTreeItems[NodeIdx]->GetStructPath(), true)
1640   Вызывает StructTree->SetItemExpansion(RootTreeItems[NodeIdx], true)
```

<a id="sym-1106936"></a>

## SStructViewer::OnDragDetected

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1644 · function

```
FReply SStructViewer::OnDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 1644–1666

```
1646 Если (InitOptions.Mode == EStructViewerMode::StructBrowsing)
1648   Объявляет — const TArray<TSharedPtr<FStructViewerNode>> SelectedItems = GetSelectedItems();
1650   Если (SelectedItems.Num() > 0 && SelectedItems[0].IsValid())
1652     Объявляет — TSharedRef<FStructViewerNode> Item = SelectedItems[0].ToSharedRef();
1654     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1657     Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(Item->GetStructPath());
1658     Если (AssetData.IsValid())
1660       Возвращает FReply::Handled().BeginDragDrop(FContentBrowserDataDragDropOp::Legacy_New(MakeArrayView(&AssetData, 1)))
1665 Возвращает FReply::Unhandled()
```

<a id="sym-1106937"></a>

## SStructViewer::OnFilterTextChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1668 · function

```
void SStructViewer::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1668–1676

```
1671 Вызывает TextFilterPtr->SetFilterText(InFilterText)
1672 Вызывает SearchBox->SetError(TextFilterPtr->GetFilterErrorText())
1675 Вызывает Refresh()
```

<a id="sym-1106938"></a>

## SStructViewer::OnFilterTextCommitted

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1678 · function

```
void SStructViewer::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 1678–1705

```
1680 Если (CommitInfo == ETextCommit::OnEnter)
1682   Если (InitOptions.Mode == EStructViewerMode::StructPicker)
1684     Объявляет — TArray<TSharedPtr<FStructViewerNode>> SelectedList = StructList->GetSelectedItems();
1685     Если (SelectedList.Num() > 0)
1687       Объявляет — TSharedPtr<FStructViewerNode> FirstSelected = SelectedList[0];
1688       Объявляет — const UScriptStruct* Struct = FirstSelected->GetStruct();
1691       Если (bEnableStructDynamicLoading && !Struct)
1693         Вызывает FirstSelected->LoadStruct()
1694         Записывает в Struct значение FirstSelected->GetStruct()
1698       Если (Struct && FirstSelected->PassedFilter())
1700         Вызывает OnStructPicked.ExecuteIfBound(Struct)
```

<a id="sym-1106939"></a>

## SStructViewer::SetAllExpansionStates

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1707 · function

```
void SStructViewer::SetAllExpansionStates(bool bInExpansionState)
```

AST · строки 1707–1714

```
1710 Цикл — for (int32 ChildIndex = 0; ChildIndex < RootTreeItems.Num(); ChildIndex++)
1712   Вызывает SetAllExpansionStates_Helper(RootTreeItems[ChildIndex], bInExpansionState)
```

<a id="sym-1106940"></a>

## SStructViewer::SetAllExpansionStates_Helper

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1716 · function

```
void SStructViewer::SetAllExpansionStates_Helper(TSharedPtr<FStructViewerNode> InNode,bool bInExpansionState)
```

AST · строки 1716–1725

```
1718 Вызывает StructTree->SetItemExpansion(InNode, bInExpansionState)
1721 Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : InNode->GetChildNodes())
1723   Вызывает SetAllExpansionStates_Helper(ChildNode, bInExpansionState)
```

<a id="sym-1106941"></a>

## SStructViewer::ToggleExpansionState_Helper

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1727 · function

```
void SStructViewer::ToggleExpansionState_Helper(TSharedPtr<FStructViewerNode> InNode)
```

AST · строки 1727–1731

```
1729 Объявляет — const bool bExpanded = StructTree->IsItemExpanded(InNode);
1730 Вызывает StructTree->SetItemExpansion(InNode, !bExpanded)
```

<a id="sym-1106942"></a>

## SStructViewer::ExpandFilteredInNodes

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1733 · function

```
bool SStructViewer::ExpandFilteredInNodes(TSharedPtr<FStructViewerNode> InNode)
```

AST · строки 1733–1748

```
1735 Объявляет — bool bShouldExpand = InNode->PassedFilter();
1737 Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : InNode->GetChildNodes())
1739   Обновляет bShouldExpand операцией |= с ExpandFilteredInNodes(ChildNode)
1742 Если (bShouldExpand)
1744   Вызывает StructTree->SetItemExpansion(InNode, true)
1747 Возвращает bShouldExpand
```

<a id="sym-1106943"></a>

## SStructViewer::MapExpansionStatesInTree

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1750 · function

```
void SStructViewer::MapExpansionStatesInTree(TSharedPtr<FStructViewerNode> InItem)
```

AST · строки 1750–1759

```
1752 Вызывает ExpansionStateMap.Add(InItem->GetStructPath(), StructTree->IsItemExpanded(InItem))
1755 Перебор — for (const TSharedPtr<FStructViewerNode>& ChildItem : InItem->GetChildNodes())
1757   Вызывает MapExpansionStatesInTree(ChildItem)
```

<a id="sym-1106944"></a>

## SStructViewer::SetExpansionStatesInTree

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1761 · function

```
void SStructViewer::SetExpansionStatesInTree(TSharedPtr<FStructViewerNode> InItem)
```

AST · строки 1761–1782

```
1763 Объявляет — const bool* bIsExpanded = ExpansionStateMap.Find(InItem->GetStructPath());
1764 Если (bIsExpanded)
1766   Вызывает StructTree->SetItemExpansion(InItem, *bIsExpanded)
1769   Если (*bIsExpanded)
1771     Перебор — for (const TSharedPtr<FStructViewerNode>& ChildItem : InItem->GetChildNodes())
1773       Вызывает SetExpansionStatesInTree(ChildItem)
1777 Иначе
1780   Вызывает StructTree->SetItemExpansion(InItem, false)
```

<a id="sym-1106945"></a>

## SStructViewer::CountTreeItems

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1784 · function

```
int32 SStructViewer::CountTreeItems(FStructViewerNode * Node)
```

AST · строки 1784–1797

```
1786 Если (Node == nullptr)
1788   Возвращает 0
1791 Объявляет — int32 Count = 1;
1792 Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : Node->GetChildNodes())
1794   Обновляет Count операцией += с CountTreeItems(ChildNode.Get())
1796 Возвращает Count
```

<a id="sym-1106946"></a>

## SStructViewer::Populate

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1799 · function

```
void SStructViewer::Populate()
```

AST · строки 1799–1946

```
1801 Записывает в bPendingSetExpansionStates значение false
1804 Если (InitOptions.DisplayMode == EStructViewerDisplayMode::TreeView)
1806   Если (bSaveExpansionStates)
1808     Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : RootTreeItems)
1811       Объявляет — bool* bIsExpanded = ExpansionStateMap.Find(ChildNode->GetStructPath());
1812       Если ((bIsExpanded && !*bIsExpanded) || !bIsExpanded)
1814         Вызывает StructTree->SetItemExpansion(ChildNode, false)
1818       Вызывает MapExpansionStatesInTree(ChildNode)
1823   Записывает в bSaveExpansionStates значение true
1827 Вызывает RootTreeItems.Empty()
1829 Объявляет — const bool ShowingInternalStructs = IsShowingInternalStructs();
1831 Объявляет — TArray<const UScriptStruct*> InternalStructs;
1832 Объявляет — TArray<FDirectoryPath> InternalPaths;
1835 Если (!ShowingInternalStructs)
1837   Объявляет — TArray<TSoftObjectPtr<const UScriptStruct>> InternalStructNames;
1838   Вызывает GetInternalOnlyPaths(InternalPaths)
1839   Вызывает GetInternalOnlyStructs(InternalStructNames)
1842   Перебор — for (const TSoftObjectPtr<const UScriptStruct>& InternalStructName : InternalStructNames)
1844     Объявляет — const TSharedPtr<FStructViewerNodeData> StructNode = FStructHierarchy::Get().FindNodeByStructPath(InternalStructName.ToSoftObjectPath());
1845     Если (StructNode.IsValid())
1847       Если (const UScriptStruct* Struct = StructNode->GetStruct())
1849         Вызывает InternalStructs.Add(Struct)
1856 Если (InitOptions.DisplayMode == EStructViewerDisplayMode::TreeView)
1859   Объявляет — TSharedPtr<FStructViewerNode> RootNode;
1862   Вызывает StructViewer::Helpers::GetStructTree(InitOptions, RootNode, *TextFilterPtr, bShowUnloadedStructs, GetCurrentDeveloperViewType(), ShowingInternalStructs, InternalStructs, InternalPaths)
1865   Вызывает RootNode->SortChildrenRecursive()
1868   Объявляет — const bool bRestoreExpansionState = TextFilterPtr->GetFilterType() == ETextFilterExpressionType::Empty;
1871   Перебор — for (const TSharedPtr<FStructViewerNode>& ChildItem : RootNode->GetChildNodes())
1873     Вызывает RootTreeItems.Add(ChildItem)
1874     Если (bRestoreExpansionState)
1876       Вызывает SetExpansionStatesInTree(ChildItem)
1880     Если (TextFilterPtr->GetFilterType() != ETextFilterExpressionType::Empty)
1882       Вызывает ExpandFilteredInNodes(ChildItem)
1887   Если (InitOptions.bShowNoneOption && InitOptions.Mode == EStructViewerMode::StructPicker)
1891     Вызывает RootTreeItems.Insert(MakeShared<FStructViewerNode>(), 0)
1894   Записывает в NumStructs значение 0
1895   Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : RootTreeItems)
1897     Обновляет NumStructs операцией += с CountTreeItems(ChildNode.Get())
1901   Вызывает StructTree->RequestTreeRefresh()
1903 Иначе
1906   Вызывает StructViewer::Helpers::GetStructList(InitOptions, RootTreeItems, *TextFilterPtr, bShowUnloadedStructs, GetCurrentDeveloperViewType(), ShowingInternalStructs, InternalStructs, InternalPaths)
1909   Вызывает FStructViewerNode::SortNodes(RootTreeItems, InitOptions.PropertyHandle)
1912   Перебор — for (const TSharedPtr<FStructViewerNode>& Node : RootTreeItems)
1914     Если (Node.IsValid())
1916       Если (InitOptions.SelectedStruct == Node->GetStruct())
1918         Вызывает StructList->RequestScrollIntoView(Node)
1924   Если (InitOptions.bShowNoneOption && InitOptions.Mode == EStructViewerMode::StructPicker)
1926     Объявляет — TSharedRef<FStructViewerNode> NoneNode = MakeShared<FStructViewerNode>();
1930     Если (StructViewer::Helpers::PassesFilter(NoneNode->GetStructName(), *TextFilterPtr) || StructViewer::Helpers::PassesFilter(NoneNode->GetStructDisplayName().ToString(), *TextFilterPtr))
1933       Вызывает RootTreeItems.Insert(MoveTemp(NoneNode), 0)
1937   Записывает в NumStructs значение 0
1938   Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : RootTreeItems)
1940     Обновляет NumStructs операцией += с CountTreeItems(ChildNode.Get())
1944   Вызывает StructList->RequestListRefresh()
```

<a id="sym-1106947"></a>

## SStructViewer::OnKeyDown

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1948 · function

```
FReply SStructViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат StructTree->OnKeyDown с аргументами MyGeometry, InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1948–1952

```
1951 Возвращает StructTree->OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1106948"></a>

## SStructViewer::OnFocusReceived

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1954 · function

```
FReply SStructViewer::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1954–1966

```
1956 Если (RootTreeItems.Num() > 0)
1958   Вызывает StructTree->SetItemSelection(RootTreeItems[0], true, ESelectInfo::OnMouseClick)
1959   Вызывает StructTree->SetItemExpansion(RootTreeItems[0], true)
1960   Вызывает OnStructViewerSelectionChanged(RootTreeItems[0], ESelectInfo::OnMouseClick)
1963 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox.ToSharedRef(), EFocusCause::SetDirectly)
1965 Возвращает FReply::Unhandled()
```

<a id="sym-1106949"></a>

## SStructViewer::SupportsKeyboardFocus

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1968 · function

```
bool SStructViewer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1968–1971

```
1970 Возвращает true
```

<a id="sym-1106950"></a>

## SStructViewer::DestroyStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1973 · function

```
void SStructViewer::DestroyStructHierarchy()
```

Передаёт управление FStructHierarchy::DestroyInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1973–1976

```
1975 Вызывает FStructHierarchy::DestroyInstance()
```

<a id="sym-1106951"></a>

## SStructViewer::Refresh

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1978 · function

```
void SStructViewer::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1978–1981

```
1980 Записывает в bNeedsRefresh значение true
```

<a id="sym-1106952"></a>

## SStructViewer::Tick

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 1983 · function

```
void SStructViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1983–2014

```
1986 Вызывает FStructHierarchy::Get().UpdateStructHierarchy()
1989 Если (bPendingFocusNextFrame && SearchBox.IsValid())
1991   Объявляет — FWidgetPath WidgetToFocusPath;
1992   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBox.ToSharedRef(), WidgetToFocusPath)
1993   Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
1994   Записывает в bPendingFocusNextFrame значение false
1997 Если (bNeedsRefresh)
1999   Записывает в bNeedsRefresh значение false
2000   Вызывает Populate()
2002   Если (InitOptions.bExpandRootNodes)
2004     Вызывает ExpandRootNodes()
2008 Если (bPendingSetExpansionStates)
2010   Вызывает check(RootTreeItems.Num() > 0)
2011   Вызывает SetExpansionStatesInTree(RootTreeItems[0])
2012   Записывает в bPendingSetExpansionStates значение false
```

<a id="sym-1106953"></a>

## SStructViewer::IsStructAllowed

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 2016 · function

```
bool SStructViewer::IsStructAllowed(const UScriptStruct * InStruct) const
```

Возвращает результат StructViewer::Helpers::IsStructAllowed с аргументами InitOptions, InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2016–2019

```
2018 Возвращает StructViewer::Helpers::IsStructAllowed(InitOptions, InStruct)
```

<a id="sym-1106954"></a>

## SStructViewer::HandleSettingChanged

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 2021 · function

```
void SStructViewer::HandleSettingChanged(FName PropertyName)
```

AST · строки 2021–2029

```
2023 Если ((PropertyName == "DisplayInternalClasses") || (PropertyName == "DeveloperFolderType") || (PropertyName == NAME_None))
2027   Вызывает Refresh()
```

<a id="sym-1106955"></a>

## SStructViewer::ToggleShowInternalStructs

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 2031 · function

```
void SStructViewer::ToggleShowInternalStructs()
```

AST · строки 2031–2036

```
2033 Вызывает check(IsToggleShowInternalStructsAllowed())
2034 Записывает в GetMutableDefault<UStructViewerSettings>()->DisplayInternalStructs значение !GetDefault<UStructViewerSettings>()->DisplayInternalStructs
2035 Вызывает GetMutableDefault<UStructViewerSettings>()->PostEditChange()
```

<a id="sym-1106956"></a>

## SStructViewer::IsToggleShowInternalStructsAllowed

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 2038 · function

```
bool SStructViewer::IsToggleShowInternalStructsAllowed() const
```

AST · строки 2038–2041

```
2040 Возвращает bCanShowInternalStructs
```

<a id="sym-1106957"></a>

## SStructViewer::IsShowingInternalStructs

Source/Editor/StructViewer/Private/SStructViewer.cpp, строка 2043 · function

```
bool SStructViewer::IsShowingInternalStructs() const
```

AST · строки 2043–2050

```
2045 Если (!InitOptions.bAllowViewOptions)
2047   Возвращает true
2049 Возвращает IsToggleShowInternalStructsAllowed() && GetDefault<UStructViewerSettings>()->DisplayInternalStructs
```

<a id="sym-1106958"></a>

## SStructViewer::SLATE_BEGIN_ARGS

Source/Editor/StructViewer/Private/SStructViewer.h, строка 29 · function

```
SStructViewer::SLATE_BEGIN_ARGS(SStructViewer)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1106959"></a>

## SStructViewer::SLATE_ARGUMENT

Source/Editor/StructViewer/Private/SStructViewer.h, строка 33 · prototype

```
SStructViewer::SLATE_ARGUMENT(FOnStructPicked,OnStructPickedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1106960"></a>

## SStructViewer::GetContent

Source/Editor/StructViewer/Private/SStructViewer.h, строка 46 · prototype

```
TSharedRef<SWidget> SStructViewer::GetContent()
```

Комментарий исходника

```
Gets the widget contents of the app
```

<a id="sym-1106961"></a>

## SStructViewer::~SStructViewer

Source/Editor/StructViewer/Private/SStructViewer.h, строка 48 · prototype

```
SStructViewer::~SStructViewer()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106918)

<a id="sym-1106962"></a>

## SStructViewer::ClearSelection

Source/Editor/StructViewer/Private/SStructViewer.h, строка 51 · prototype

```
void SStructViewer::ClearSelection()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106919)

Комментарий исходника

```
Empty the selection set.
```

<a id="sym-1106963"></a>

## SStructViewer::Tick

Source/Editor/StructViewer/Private/SStructViewer.h, строка 54 · prototype

```
void SStructViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106952)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1106964"></a>

## SStructViewer::OnKeyDown

Source/Editor/StructViewer/Private/SStructViewer.h, строка 55 · prototype

```
FReply SStructViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106947)

<a id="sym-1106965"></a>

## SStructViewer::OnFocusReceived

Source/Editor/StructViewer/Private/SStructViewer.h, строка 56 · prototype

```
FReply SStructViewer::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106948)

<a id="sym-1106966"></a>

## SStructViewer::SupportsKeyboardFocus

Source/Editor/StructViewer/Private/SStructViewer.h, строка 57 · prototype

```
bool SStructViewer::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106949)

<a id="sym-1106967"></a>

## SStructViewer::IsStructAllowed

Source/Editor/StructViewer/Private/SStructViewer.h, строка 60 · prototype

```
bool SStructViewer::IsStructAllowed(const UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106953)

Комментарий исходника

```
Test to see whether the given struct would be allowed by this struct viewer
```

<a id="sym-1106968"></a>

## SStructViewer::DestroyStructHierarchy

Source/Editor/StructViewer/Private/SStructViewer.h, строка 63 · prototype

```
void SStructViewer::DestroyStructHierarchy()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106950)

Комментарий исходника

```
Destroys the internal Struct Hierarchy database
```

<a id="sym-1106969"></a>

## SStructViewer::OnGetChildrenForStructViewerTree

Source/Editor/StructViewer/Private/SStructViewer.h, строка 71 · prototype

```
void SStructViewer::OnGetChildrenForStructViewerTree(TSharedPtr<FStructViewerNode> InParent,TArray<TSharedPtr<FStructViewerNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106920)

Комментарий исходника

```
Retrieves the children for the input node.
@param InParent				The parent node to retrieve the children from.
@param OutChildren			List of children for the parent node.
```

<a id="sym-1106970"></a>

## SStructViewer::OnGenerateRowForStructViewer

Source/Editor/StructViewer/Private/SStructViewer.h, строка 74 · prototype

```
TSharedRef<ITableRow> SStructViewer::OnGenerateRowForStructViewer(TSharedPtr<FStructViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106924)

Комментарий исходника

```
Creates the row widget when called by Slate when an item appears on the tree.
```

<a id="sym-1106971"></a>

## SStructViewer::OnDragDetected

Source/Editor/StructViewer/Private/SStructViewer.h, строка 77 · prototype

```
FReply SStructViewer::OnDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106936)

Комментарий исходника

```
Invoked when the user attempts to drag an item out of the struct browser
```

<a id="sym-1106972"></a>

## SStructViewer::OnFilterTextChanged

Source/Editor/StructViewer/Private/SStructViewer.h, строка 80 · prototype

```
void SStructViewer::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106937)

Комментарий исходника

```
Called by Slate when the filter box changes text.
```

<a id="sym-1106973"></a>

## SStructViewer::OnFilterTextCommitted

Source/Editor/StructViewer/Private/SStructViewer.h, строка 83 · prototype

```
void SStructViewer::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106938)

Комментарий исходника

```
Called when enter is hit in search box
```

<a id="sym-1106974"></a>

## SStructViewer::OnStructViewerSelectionChanged

Source/Editor/StructViewer/Private/SStructViewer.h, строка 86 · prototype

```
void SStructViewer::OnStructViewerSelectionChanged(TSharedPtr<FStructViewerNode> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106921)

Комментарий исходника

```
Called by Slate when an item is selected from the tree/list.
```

<a id="sym-1106975"></a>

## SStructViewer::OnStructViewerExpansionChanged

Source/Editor/StructViewer/Private/SStructViewer.h, строка 89 · prototype

```
void SStructViewer::OnStructViewerExpansionChanged(TSharedPtr<FStructViewerNode> Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106922)

Комментарий исходника

```
Called by Slate when an item is expanded/collapsed from the tree/list.
```

<a id="sym-1106976"></a>

## SStructViewer::SetAllExpansionStates

Source/Editor/StructViewer/Private/SStructViewer.h, строка 96 · prototype

```
void SStructViewer::SetAllExpansionStates(bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106939)

Комментарий исходника

```
Sets all expansion states in the tree.

@param bInExpansionState			The expansion state to set the tree to.
```

<a id="sym-1106977"></a>

## SStructViewer::SetAllExpansionStates_Helper

Source/Editor/StructViewer/Private/SStructViewer.h, строка 104 · prototype

```
void SStructViewer::SetAllExpansionStates_Helper(TSharedPtr<FStructViewerNode> InNode,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106940)

Комментарий исходника

```
A helper function to recursively set the tree.

@param	InNode						The current node in the tree.
@param	bInExpansionState			The expansion state to set the tree to.
```

<a id="sym-1106978"></a>

## SStructViewer::ToggleExpansionState_Helper

Source/Editor/StructViewer/Private/SStructViewer.h, строка 111 · prototype

```
void SStructViewer::ToggleExpansionState_Helper(TSharedPtr<FStructViewerNode> InNode)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106941)

Комментарий исходника

```
A helper function to toggle expansion state of a single node

@param	InNode						The node to toggle expansion.
```

<a id="sym-1106979"></a>

## SStructViewer::BuildMenuWidget

Source/Editor/StructViewer/Private/SStructViewer.h, строка 114 · prototype

```
TSharedPtr<SWidget> SStructViewer::BuildMenuWidget()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106923)

Комментарий исходника

```
Builds the right click menu widget for the selected node.
```

<a id="sym-1106980"></a>

## SStructViewer::ExpandFilteredInNodes

Source/Editor/StructViewer/Private/SStructViewer.h, строка 121 · prototype

```
bool SStructViewer::ExpandFilteredInNodes(TSharedPtr<FStructViewerNode> InNode)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106942)

Комментарий исходника

```
Recursive function to expand nodes not filtered out of the tree
@param	InNode				The current node to inspect for expansion.

@return bool				true if the child expanded, thus the parent should.
```

<a id="sym-1106981"></a>

## SStructViewer::MapExpansionStatesInTree

Source/Editor/StructViewer/Private/SStructViewer.h, строка 126 · prototype

```
void SStructViewer::MapExpansionStatesInTree(TSharedPtr<FStructViewerNode> InItem)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106943)

Комментарий исходника

```
Recursive function to map the expansion states of items in the tree.
@param InItem		The current item to examine the expansion state of.
```

<a id="sym-1106982"></a>

## SStructViewer::SetExpansionStatesInTree

Source/Editor/StructViewer/Private/SStructViewer.h, строка 131 · prototype

```
void SStructViewer::SetExpansionStatesInTree(TSharedPtr<FStructViewerNode> InItem)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106944)

Комментарий исходника

```
Recursive function to set the expansion states of items in the tree.
@param InItem		The current item to set the expansion state of.
```

<a id="sym-1106983"></a>

## SStructViewer::Refresh

Source/Editor/StructViewer/Private/SStructViewer.h, строка 134 · prototype

```
void SStructViewer::Refresh()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106951)

Комментарий исходника

```
Sends a requests to the Struct Viewer to refresh itself the next chance it gets
```

<a id="sym-1106984"></a>

## SStructViewer::Populate

Source/Editor/StructViewer/Private/SStructViewer.h, строка 137 · prototype

```
void SStructViewer::Populate()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106946)

Комментарий исходника

```
Populates the tree with items based on the current filter.
```

<a id="sym-1106985"></a>

## SStructViewer::GetSelectedItems

Source/Editor/StructViewer/Private/SStructViewer.h, строка 140 · prototype

```
const TArray<TSharedPtr<FStructViewerNode>> SStructViewer::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106925)

Комментарий исходника

```
Returns an array of the currently selected StructViewerNodes
```

<a id="sym-1106986"></a>

## SStructViewer::ExpandRootNodes

Source/Editor/StructViewer/Private/SStructViewer.h, строка 143 · prototype

```
void SStructViewer::ExpandRootNodes()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106935)

Комментарий исходника

```
Expands all of the root nodes
```

<a id="sym-1106987"></a>

## SStructViewer::GetViewButtonForegroundColor

Source/Editor/StructViewer/Private/SStructViewer.h, строка 146 · prototype

```
FSlateColor SStructViewer::GetViewButtonForegroundColor() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106927)

Комментарий исходника

```
Returns the foreground color for the view button
```

<a id="sym-1106988"></a>

## SStructViewer::GetViewButtonContent

Source/Editor/StructViewer/Private/SStructViewer.h, строка 149 · prototype

```
TSharedRef<SWidget> SStructViewer::GetViewButtonContent()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106928)

Комментарий исходника

```
Handler for when the view combo button is clicked
```

<a id="sym-1106989"></a>

## SStructViewer::GetStructCountText

Source/Editor/StructViewer/Private/SStructViewer.h, строка 152 · prototype

```
FText SStructViewer::GetStructCountText() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106934)

Комментарий исходника

```
Gets the text for the struct count label
```

<a id="sym-1106990"></a>

## SStructViewer::SetCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.h, строка 155 · prototype

```
void SStructViewer::SetCurrentDeveloperViewType(EStructViewerDeveloperType NewType)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106929)

Комментарий исходника

```
Sets the view type and updates lists accordingly
```

<a id="sym-1106991"></a>

## SStructViewer::GetCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.h, строка 158 · prototype

```
EStructViewerDeveloperType SStructViewer::GetCurrentDeveloperViewType() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106930)

Комментарий исходника

```
Gets the current view type (list or tile)
```

<a id="sym-1106992"></a>

## SStructViewer::IsCurrentDeveloperViewType

Source/Editor/StructViewer/Private/SStructViewer.h, строка 161 · prototype

```
bool SStructViewer::IsCurrentDeveloperViewType(EStructViewerDeveloperType ViewType) const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106931)

Комментарий исходника

```
Returns true if ViewType is the current view type
```

<a id="sym-1106993"></a>

## SStructViewer::ToggleShowInternalStructs

Source/Editor/StructViewer/Private/SStructViewer.h, строка 164 · prototype

```
void SStructViewer::ToggleShowInternalStructs()
```

[Разбор связанной реализации](symbols-1107.md#sym-1106955)

Комментарий исходника

```
Toggle whether internal use structs should be shown or not
```

<a id="sym-1106994"></a>

## SStructViewer::IsShowingInternalStructs

Source/Editor/StructViewer/Private/SStructViewer.h, строка 167 · prototype

```
bool SStructViewer::IsShowingInternalStructs() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106957)

Комментарий исходника

```
Whether or not it's possible to show internal use structs
```

<a id="sym-1106995"></a>

## SStructViewer::IsToggleShowInternalStructsAllowed

Source/Editor/StructViewer/Private/SStructViewer.h, строка 170 · prototype

```
bool SStructViewer::IsToggleShowInternalStructsAllowed() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106956)

Комментарий исходника

```
Whether or not it's possible to show internal use structs
```

<a id="sym-1106996"></a>

## SStructViewer::GetNumItems

Source/Editor/StructViewer/Private/SStructViewer.h, строка 173 · prototype

```
const int SStructViewer::GetNumItems() const
```

[Разбор связанной реализации](symbols-1107.md#sym-1106926)

Комментарий исходника

```
Get the total number of structs passing the current filters.
```

<a id="sym-1106997"></a>

## SStructViewer::CountTreeItems

Source/Editor/StructViewer/Private/SStructViewer.h, строка 176 · prototype

```
int32 SStructViewer::CountTreeItems(FStructViewerNode * Node)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106945)

Комментарий исходника

```
Count the number of tree items in the specified hierarchy
```

<a id="sym-1106998"></a>

## SStructViewer::HandleSettingChanged

Source/Editor/StructViewer/Private/SStructViewer.h, строка 179 · prototype

```
void SStructViewer::HandleSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106954)

Комментарий исходника

```
Handle the settings for StructViewer changing.
```

<a id="sym-1106999"></a>

## SStructViewer::GetInternalOnlyStructs

Source/Editor/StructViewer/Private/SStructViewer.h, строка 182 · prototype

```
void SStructViewer::GetInternalOnlyStructs(TArray<TSoftObjectPtr<const UScriptStruct>> & Structs)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106932)

Комментарий исходника

```
Accessor for the struct names that have been marked as internal only in settings
```

<a id="sym-1107000"></a>

## SStructViewer::GetInternalOnlyPaths

Source/Editor/StructViewer/Private/SStructViewer.h, строка 185 · prototype

```
void SStructViewer::GetInternalOnlyPaths(TArray<FDirectoryPath> & Paths)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106933)

Комментарий исходника

```
Accessor for the struct paths that have been marked as internal only in settings
```

