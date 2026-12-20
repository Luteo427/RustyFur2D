# Записи 123001–124000

[По модулям](README.md) · [Предыдущий том](symbols-0123.md) · [Следующий том](symbols-0125.md)

<a id="sym-123001"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 88 · function

```
void FChaosVDMetricsViewerState::SetHeatmapCellSize(uint32 InValue,bool bSendUpdateEvent)
```

AST · строки 88–98

```
90 Записывает в HeatmapCellSize значение FMath::Max(InValue, Chaos::VD::PerformanceMetrics::SettingsBounds::MinCellSize)
92 Если (bSendUpdateEvent)
94   Вызывает UChaosVDMetricsViewSettings::SetHeatmapCellSize(HeatmapCellSize)
96   Вызывает HeatmapCellSizeChangedDelegate.Broadcast(HeatmapCellSize)
```

<a id="sym-123002"></a>

## FChaosVDMetricsViewerState::ResetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 100 · function

```
void FChaosVDMetricsViewerState::ResetHeatmapCellSize()
```

Передаёт управление SetHeatmapCellSize с аргументами Chaos::VD::PerformanceMetrics::SettingsBounds::MinCellSize. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает SetHeatmapCellSize(Chaos::VD::PerformanceMetrics::SettingsBounds::MinCellSize)
```

<a id="sym-123003"></a>

## FChaosVDMetricsViewerState::SetEditorModeTools

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 105 · function

```
void FChaosVDMetricsViewerState::SetEditorModeTools(const TWeakPtr<FEditorModeTools> InWeakEditorModeTools)
```

Выполняет присваивание EditorModeToolsWeakPtr из InWeakEditorModeTools. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в EditorModeToolsWeakPtr значение InWeakEditorModeTools
```

<a id="sym-123004"></a>

## FChaosVDMetricsViewerState::GetPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 110 · function

```
FChaosVDPlaybackViewportClient * FChaosVDMetricsViewerState::GetPlaybackViewportClient()
```

AST · строки 110–126

```
112 Если (TSharedPtr<FEditorModeTools> EditorModeToolsPtr = EditorModeToolsWeakPtr.Pin())
114   Если (FEditorViewportClient* EditorClient = EditorModeToolsPtr->GetHoveredViewportClient())
116     Если (TSharedPtr<SEditorViewport> EditorViewport = EditorClient->GetEditorViewportWidget())
118       Если (EditorViewport->GetType() == ChaosViewportType)
120         Возвращает static_cast<FChaosVDPlaybackViewportClient*>(EditorModeToolsPtr->GetHoveredViewportClient())
125 Возвращает nullptr
```

<a id="sym-123005"></a>

## FChaosVDMetricsViewerState::GetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 128 · function

```
FChaosVDHeatmapColorSettings & FChaosVDMetricsViewerState::GetHeatmapColorSettings()
```

Границы Ctags · строки 128–131

```
130 Возвращает HeatmapColorSettings
```

<a id="sym-123006"></a>

## FChaosVDMetricsViewerState::SetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 133 · function

```
void FChaosVDMetricsViewerState::SetHeatmapColorSettings(FChaosVDHeatmapColorSettings & ColorSettings)
```

AST · строки 133–138

```
135 Записывает в HeatmapColorSettings значение ColorSettings
137 Вызывает UChaosVDMetricsViewSettings::SetHeatmapColorSettings(HeatmapColorSettings)
```

<a id="sym-123007"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 140 · function

```
void FChaosVDMetricsViewerState::SetHeatmapCellMinThreshold(double InMin,bool bSendUpdateEvent)
```

AST · строки 140–148

```
142 Записывает в HeatmapCellMin значение InMin
144 Если (bSendUpdateEvent)
146   Вызывает UChaosVDMetricsViewSettings::SetHeatmapCellMinThreshold(SelectedComplexity, SelectedMetric, InMin)
```

<a id="sym-123008"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 150 · function

```
double FChaosVDMetricsViewerState::GetHeatmapCellMinThreshold()
```

AST · строки 150–153

```
152 Возвращает HeatmapCellMin
```

<a id="sym-123009"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 155 · function

```
void FChaosVDMetricsViewerState::SetHeatmapCellMaxThreshold(double InMax,bool bSendUpdateEvent)
```

AST · строки 155–163

```
157 Записывает в HeatmapCellMax значение InMax
159 Если (bSendUpdateEvent)
161   Вызывает UChaosVDMetricsViewSettings::SetHeatmapCellMaxThreshold(SelectedComplexity, SelectedMetric, InMax)
```

<a id="sym-123010"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 165 · function

```
double FChaosVDMetricsViewerState::GetHeatmapCellMaxThreshold()
```

AST · строки 165–168

```
167 Возвращает HeatmapCellMax
```

<a id="sym-123011"></a>

## FChaosVDMetricsViewerState::SetHistogramFilter

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 170 · function

```
void FChaosVDMetricsViewerState::SetHistogramFilter(double InMin,double InMax)
```

AST · строки 170–181

```
172 Если (InMin == HistogramMin && InMax == HistogramMax)
174   Завершает вызов без значения
177 Записывает в HistogramMin значение InMin
178 Записывает в HistogramMax значение InMax
180 Вызывает HistogramFilterChangedDelegate.Broadcast(InMin, InMax)
```

<a id="sym-123012"></a>

## FChaosVDMetricsViewerState::GetHistogramFilter

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 183 · function

```
void FChaosVDMetricsViewerState::GetHistogramFilter(double & OutMin,double & OutMax)
```

AST · строки 183–187

```
185 Записывает в OutMin значение HistogramMin
186 Записывает в OutMax значение HistogramMax
```

<a id="sym-123013"></a>

## FChaosVDMetricsViewerState::SetParticleMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 189 · function

```
void FChaosVDMetricsViewerState::SetParticleMetrics(const TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> & InParticleEntries)
```

Выполняет присваивание ParticleEntries из InParticleEntries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–192

```
191 Записывает в ParticleEntries значение InParticleEntries
```

<a id="sym-123014"></a>

## FChaosVDMetricsViewerState::GetParticleEntries

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 194 · function

```
TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> FChaosVDMetricsViewerState::GetParticleEntries()
```

AST · строки 194–197

```
196 Возвращает ParticleEntries
```

<a id="sym-123015"></a>

## FChaosVDMetricsViewerState::IsParticleDataValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 199 · function

```
bool FChaosVDMetricsViewerState::IsParticleDataValid()
```

AST · строки 199–202

```
201 Возвращает ParticleEntries && !ParticleEntries->IsEmpty()
```

<a id="sym-123016"></a>

## FChaosVDMetricsViewerState::UpdateDataFromSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.cpp, строка 204 · function

```
void FChaosVDMetricsViewerState::UpdateDataFromSettings()
```

AST · строки 204–213

```
206 Если (UChaosVDMetricsViewSettings* MetricsSettings = FChaosVDSettingsManager::Get().GetSettingsObject<UChaosVDMetricsViewSettings>())
208   Записывает в HeatmapCellMin значение MetricsSettings->GetHeatmapCellMinThreshold(SelectedComplexity, SelectedMetric)
209   Записывает в HeatmapCellMax значение MetricsSettings->GetHeatmapCellMaxThreshold(SelectedComplexity, SelectedMetric)
210   Записывает в HeatmapCellSize значение MetricsSettings->GetHeatmapCellSize()
211   Записывает в HeatmapColorSettings значение MetricsSettings->HeatmapColorSettings
```

<a id="sym-123017"></a>

## FChaosVDMetricsViewerState::OnSelectedMetricChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 23 · prototype

```
TMulticastDelegateRegistration<FSelectedMetricChangedSignature> & FChaosVDMetricsViewerState::OnSelectedMetricChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-123018"></a>

## FChaosVDMetricsViewerState::OnSelectionBoxChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 24 · prototype

```
TMulticastDelegateRegistration<FSelectionBoxChangedSignature> & FChaosVDMetricsViewerState::OnSelectionBoxChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-123019"></a>

## FChaosVDMetricsViewerState::OnHeatmapCellSizeChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 25 · prototype

```
TMulticastDelegateRegistration<FHeatmapCellSizeChangedSignature> & FChaosVDMetricsViewerState::OnHeatmapCellSizeChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-123020"></a>

## FChaosVDMetricsViewerState::OnHistogramFilterChanged

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 26 · prototype

```
TMulticastDelegateRegistration<FHistogramFilterSignature> & FChaosVDMetricsViewerState::OnHistogramFilterChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-123021"></a>

## FChaosVDMetricsViewerState::SetSelectedComplexity

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 28 · prototype

```
void FChaosVDMetricsViewerState::SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions Complexity)
```

[Разбор связанной реализации](symbols-0123.md#sym-122994)

<a id="sym-123022"></a>

## FChaosVDMetricsViewerState::GetSelectedComplexity

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 30 · prototype

```
ChaosVDCollisionComplexityFilteringOptions FChaosVDMetricsViewerState::GetSelectedComplexity()
```

[Разбор связанной реализации](symbols-0123.md#sym-122996)

<a id="sym-123023"></a>

## FChaosVDMetricsViewerState::SetSelectedMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 32 · prototype

```
void FChaosVDMetricsViewerState::SetSelectedMetric(ChaosVDParticleMetricsType Metric)
```

[Разбор связанной реализации](symbols-0123.md#sym-122995)

<a id="sym-123024"></a>

## FChaosVDMetricsViewerState::GetSelectedMetric

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 33 · prototype

```
ChaosVDParticleMetricsType FChaosVDMetricsViewerState::GetSelectedMetric()
```

[Разбор связанной реализации](symbols-0123.md#sym-122997)

<a id="sym-123025"></a>

## FChaosVDMetricsViewerState::SetSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 35 · prototype

```
void FChaosVDMetricsViewerState::SetSelectionBox(const FBox2D & InFilterBox)
```

[Разбор связанной реализации](symbols-0123.md#sym-122998)

<a id="sym-123026"></a>

## FChaosVDMetricsViewerState::GetSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 36 · prototype

```
const FBox2D & FChaosVDMetricsViewerState::GetSelectionBox() const
```

[Разбор связанной реализации](symbols-0123.md#sym-122999)

<a id="sym-123027"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 38 · prototype

```
uint32 FChaosVDMetricsViewerState::GetHeatmapCellSize() const
```

[Разбор связанной реализации](symbols-0123.md#sym-123000)

<a id="sym-123028"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 39 · prototype

```
void FChaosVDMetricsViewerState::SetHeatmapCellSize(uint32 InValue,bool bSendUpdateEvent=true)
```

[Разбор связанной реализации](symbols-0124.md#sym-123001)

<a id="sym-123029"></a>

## FChaosVDMetricsViewerState::ResetHeatmapCellSize

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 40 · prototype

```
void FChaosVDMetricsViewerState::ResetHeatmapCellSize()
```

[Разбор связанной реализации](symbols-0124.md#sym-123002)

<a id="sym-123030"></a>

## FChaosVDMetricsViewerState::SetEditorModeTools

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 42 · prototype

```
void FChaosVDMetricsViewerState::SetEditorModeTools(const TWeakPtr<FEditorModeTools> InWeakEditorModeTools)
```

[Разбор связанной реализации](symbols-0124.md#sym-123003)

<a id="sym-123031"></a>

## FChaosVDMetricsViewerState::GetPlaybackViewportClient

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 43 · prototype

```
FChaosVDPlaybackViewportClient * FChaosVDMetricsViewerState::GetPlaybackViewportClient()
```

[Разбор связанной реализации](symbols-0124.md#sym-123004)

<a id="sym-123032"></a>

## FChaosVDMetricsViewerState::GetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 44 · prototype

```
FChaosVDHeatmapColorSettings & FChaosVDMetricsViewerState::GetHeatmapColorSettings()
```

[Разбор связанной реализации](symbols-0124.md#sym-123005)

<a id="sym-123033"></a>

## FChaosVDMetricsViewerState::SetHeatmapColorSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 45 · prototype

```
void FChaosVDMetricsViewerState::SetHeatmapColorSettings(FChaosVDHeatmapColorSettings & ColorSettings)
```

[Разбор связанной реализации](symbols-0124.md#sym-123006)

<a id="sym-123034"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 47 · prototype

```
void FChaosVDMetricsViewerState::SetHeatmapCellMinThreshold(double InMin,bool bSendUpdateEvent=true)
```

[Разбор связанной реализации](symbols-0124.md#sym-123007)

<a id="sym-123035"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellMinThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 48 · prototype

```
double FChaosVDMetricsViewerState::GetHeatmapCellMinThreshold()
```

[Разбор связанной реализации](symbols-0124.md#sym-123008)

<a id="sym-123036"></a>

## FChaosVDMetricsViewerState::SetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 50 · prototype

```
void FChaosVDMetricsViewerState::SetHeatmapCellMaxThreshold(double InMax,bool bSendUpdateEvent=true)
```

[Разбор связанной реализации](symbols-0124.md#sym-123009)

<a id="sym-123037"></a>

## FChaosVDMetricsViewerState::GetHeatmapCellMaxThreshold

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 51 · prototype

```
double FChaosVDMetricsViewerState::GetHeatmapCellMaxThreshold()
```

[Разбор связанной реализации](symbols-0124.md#sym-123010)

<a id="sym-123038"></a>

## FChaosVDMetricsViewerState::SetHistogramFilter

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 53 · prototype

```
void FChaosVDMetricsViewerState::SetHistogramFilter(double InMin,double InMax)
```

[Разбор связанной реализации](symbols-0124.md#sym-123011)

<a id="sym-123039"></a>

## FChaosVDMetricsViewerState::GetHistogramFilter

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 54 · prototype

```
void FChaosVDMetricsViewerState::GetHistogramFilter(double & OutMin,double & OutMax)
```

[Разбор связанной реализации](symbols-0124.md#sym-123012)

<a id="sym-123040"></a>

## FChaosVDMetricsViewerState::SetParticleMetrics

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 56 · prototype

```
void FChaosVDMetricsViewerState::SetParticleMetrics(const TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> & InParticleEntries)
```

[Разбор связанной реализации](symbols-0124.md#sym-123013)

<a id="sym-123041"></a>

## FChaosVDMetricsViewerState::GetParticleEntries

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 57 · prototype

```
TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> FChaosVDMetricsViewerState::GetParticleEntries()
```

[Разбор связанной реализации](symbols-0124.md#sym-123014)

<a id="sym-123042"></a>

## FChaosVDMetricsViewerState::IsParticleDataValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 58 · prototype

```
bool FChaosVDMetricsViewerState::IsParticleDataValid()
```

[Разбор связанной реализации](symbols-0124.md#sym-123015)

<a id="sym-123043"></a>

## FChaosVDMetricsViewerState::UpdateDataFromSettings

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SChaosVDMetricsViewerState.h, строка 60 · prototype

```
void FChaosVDMetricsViewerState::UpdateDataFromSettings()
```

[Разбор связанной реализации](symbols-0124.md#sym-123016)

<a id="sym-123044"></a>

## Chaos::VD::PerformanceMetrics::Private::TransformBox2D

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 58 · function

```
UE::Math::TBox2<T> Chaos::VD::PerformanceMetrics::Private::TransformBox2D(const UE::Math::TBox2<T> & Box,const TTransform2<T> & Transform)
```

AST · строки 58–80

```
60 Если (!Box.bIsValid)
62   Возвращает UE::Math::TBox2<T>(ForceInit)
65 Объявляет — UE::Math::TVector2<T> Centre, Extents;
66 Вызывает Box.GetCenterAndExtents(Centre, Extents)
68 Объявляет — const UE::Math::TVector2<T> TransformedCentre = Transform.TransformPoint(Centre);
70 Объявляет — const TMatrix2x2<T>& Matrix = Transform.GetMatrix();
72 Объявляет — T M00, M01, M10, M11;
73 Вызывает Matrix.GetMatrix(M00, M01, M10, M11)
74 Объявляет — const UE::Math::TVector2<T> AbsTransformX(FMath::Abs(M00), FMath::Abs(M10));
75 Объявляет — const UE::Math::TVector2<T> AbsTransformY(FMath::Abs(M01), FMath::Abs(M11));
77 Объявляет — const UE::Math::TVector2<T> NewHalfExtents = AbsTransformX * Extents.X + AbsTransformY * Extents.Y;
79 Возвращает UE::Math::TBox2<T>(TransformedCentre - NewHalfExtents, TransformedCentre + NewHalfExtents)
```

<a id="sym-123045"></a>

## Chaos::VD::PerformanceMetrics::Private::GetAxisShadowColor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 82 · function

```
FLinearColor Chaos::VD::PerformanceMetrics::Private::GetAxisShadowColor(const FLinearColor & Color)
```

AST · строки 82–87

```
84 Объявляет — FLinearColor ColorHSV = Color.LinearRGBToHSV();
85 Обновляет ColorHSV.B операцией *= с .2f
86 Возвращает ColorHSV.HSVToLinearRGB()
```

<a id="sym-123046"></a>

## Chaos::VD::PerformanceMetrics::Private::LerpColor3

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 89 · function

```
FLinearColor Chaos::VD::PerformanceMetrics::Private::LerpColor3(const FLinearColor & LeftColor,const FLinearColor & RightColor,float Factor)
```

AST · строки 89–94

```
91 Возвращает FLinearColor( FMath::Lerp(LeftColor.R, RightColor.R, Factor), FMath::Lerp(LeftColor.G, RightColor.G, Factor), FMath::Lerp(LeftColor.B, RightColor.B, Factor), 1.f)
```

<a id="sym-123047"></a>

## Chaos::VD::PerformanceMetrics::Private::GetAxisShadowOffset

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 96 · function

```
FVector2f Chaos::VD::PerformanceMetrics::Private::GetAxisShadowOffset(FVector2f OriginPoint,FVector2f EndPoint)
```

AST · строки 96–101

```
98 Объявляет — const float DeltaX = FMath::Abs(EndPoint.X - OriginPoint.X);
99 Объявляет — const float DeltaY = FMath::Abs(EndPoint.Y - OriginPoint.Y);
100 Возвращает (DeltaX > DeltaY) ? FVector2f(0.f, 1.f) : FVector2f(1.f, 0.f)
```

<a id="sym-123048"></a>

## Chaos::VD::PerformanceMetrics::Private::GetHeatValueColor

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 103 · function

```
FColor Chaos::VD::PerformanceMetrics::Private::GetHeatValueColor(float NormalizedValue,const FChaosVDHeatmapColorSettings & ColorProperties)
```

AST · строки 103–142

```
107 Объявляет — FLinearColor Result;
108 Объявляет — const float LowpointRatio = FMath::Clamp(ColorProperties.LowpointRatio, 0.f, 1.f);
109 Объявляет — const float MidpointRatio = FMath::Clamp(ColorProperties.MidpointRatio, 0.f, 1.f);
111 Если (NormalizedValue > 1.f)
113   Записывает в Result значение Private::LerpColor3(ColorProperties.HighValueColor, ColorProperties.MaxValueColor, NormalizedValue - 1.f)
115 Иначе
117   Если (NormalizedValue > LowpointRatio)
119     Объявляет — FColor StartColor = ColorProperties.LowValueColor;
120     Объявляет — FColor EndColor = ColorProperties.MidpointValueColor;
121     Объявляет — FVector2D StartRange = FVector2D(LowpointRatio, MidpointRatio);
123     Если (NormalizedValue > MidpointRatio)
125       Записывает в StartColor значение EndColor
126       Записывает в EndColor значение ColorProperties.HighValueColor
127       Записывает в StartRange значение FVector2D(MidpointRatio, 1.f)
129     Объявляет — const FVector2D EndRange(0.f, 1.f);
130     Объявляет — const float ColorFactor = FMath::GetMappedRangeValueUnclamped(StartRange, EndRange, NormalizedValue);
131     Записывает в Result значение Private::LerpColor3(StartColor, EndColor, ColorFactor)
133   Иначе
135     Записывает в Result значение ColorProperties.LowValueColor
139 Объявляет — const float EaseInValue = (NormalizedValue > 1.f) ? 1.f : pow(NormalizedValue, ColorProperties.AlphaFactor);
140 Записывает в Result.A значение FMath::Lerp(ColorProperties.MinAlpha, ColorProperties.MaxAlpha, EaseInValue)
141 Возвращает Result.ToFColor(true)
```

<a id="sym-123049"></a>

## SLATE_IMPLEMENT_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 146 · function

```
SLATE_IMPLEMENT_WIDGET(SCVDMetricsHeatmapView)
```

Границы Ctags · строки 146–150

```
149 Пустое тело функции.
```

<a id="sym-123050"></a>

## SCVDMetricsHeatmapView::SCVDMetricsHeatmapView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 152 · function

```
SCVDMetricsHeatmapView::SCVDMetricsHeatmapView()
```

AST · строки 152–154

```
152 Инициализирует — : CommandList(MakeShareable(new FUICommandList))
153 Пустое тело функции.
```

<a id="sym-123051"></a>

## SCVDMetricsHeatmapView::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 156 · function

```
void SCVDMetricsHeatmapView::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> InCVDScene,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

AST · строки 156–190

```
159 Вызывает SetClipping(EWidgetClipping::ClipToBounds)
160 Вызывает BindCommands()
162 Записывает в CVDScene значение InCVDScene
163 Записывает в ViewerState значение InViewerState
164 Записывает в QuadTree значение MakeUnique<TQuadTree<int32, 16>>(FBox2d(ForceInitToZero))
166 Объявляет — TSharedRef<SOverlay> GridOverlay = SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(10.f) [ SAssignNew(Toolbar, SCVDMetricsHeatmapToolbar, ViewerState) .EditorCommands(CommandList) ];
176 Операция — ChildSlot [ GridOverlay ]
181 Вызывает ViewerState->OnSelectedMetricChanged().AddSPLambda(this, [this](const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity) { RefreshHeatmapView(true); })
186 Вызывает ViewerState->OnHeatmapCellSizeChanged().AddSPLambda(this, [this](int32 InCellSize) { RefreshHeatmapView(false); })
```

<a id="sym-123052"></a>

## SCVDMetricsHeatmapView::Construct::__anon121a3dce0102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 182 · function

```
SCVDMetricsHeatmapView::Construct::__anon121a3dce0102(const ChaosVDParticleMetricsType& Metrics, const ChaosVDCollisionComplexityFilteringOptions& Complexity)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this]
183 Вызывает RefreshHeatmapView(true)
```

<a id="sym-123053"></a>

## SCVDMetricsHeatmapView::Construct::__anon121a3dce0202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 187 · function

```
SCVDMetricsHeatmapView::Construct::__anon121a3dce0202(int32 InCellSize)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — [this]
188 Вызывает RefreshHeatmapView(false)
```

<a id="sym-123054"></a>

## SCVDMetricsHeatmapView::RefreshHeatmapView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 192 · function

```
void SCVDMetricsHeatmapView::RefreshHeatmapView(bool bInvalidateBounds)
```

AST · строки 192–228

```
194 Вызывает CellData.Reset()
195 Вызывает CalculatedCells.Reset()
197 Если (!ViewerState || !ViewerState->IsParticleDataValid())
199   Если (QuadTree)
201     Вызывает QuadTree->Empty()
203   Завершает вызов без значения
206 Объявляет — TArray<TSharedPtr<FParticleMetricEntry>> ParticleMetrics = *ViewerState->GetParticleEntries();
208 Если (bInvalidateBounds || !QuadTree)
210   Объявляет — FBox2d TotalBounds(ForceInitToZero);
212   Перебор — for(const TSharedPtr<FParticleMetricEntry>& Entry : ParticleMetrics)
214     Обновляет TotalBounds операцией += с FBox2d(FVector2D(Entry->ParticleBounds.Min.X, Entry->ParticleBounds.Min.Y), FVector2D(Entry->ParticleBounds.Max.X, Entry->ParticleBounds.Max.Y))
216   Записывает в QuadTree значение MakeUnique<TQuadTree<int32, 16>>(TotalBounds)
218 Иначе
220   Вызывает QuadTree->Empty()
223 Цикл — for (int32 Index = 0; Index < ParticleMetrics.Num(); Index++)
225   Объявляет — const TSharedPtr<FParticleMetricEntry>& Entry = ParticleMetrics[Index];
226   Вызывает QuadTree->Insert(Index, FBox2d(FVector2D(Entry->ParticleBounds.Min.X, Entry->ParticleBounds.Min.Y), FVector2D(Entry->ParticleBounds.Max.X, Entry->ParticleBounds.Max.Y)))
```

<a id="sym-123055"></a>

## SCVDMetricsHeatmapView::FocusEditorView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 230 · function

```
void SCVDMetricsHeatmapView::FocusEditorView() const
```

AST · строки 230–242

```
232 Если (ViewerState)
234   Если (FChaosVDPlaybackViewportClient* ViewportClient = ViewerState->GetPlaybackViewportClient())
236     Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
237     Записывает в State.FocusCenter значение -FVector2D(ViewTransform.GetLocation().X, ViewTransform.GetLocation().Y)
239     Вызывает UpdateTransform()
```

<a id="sym-123056"></a>

## SCVDMetricsHeatmapView::FocusSampleBounds

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 244 · function

```
void SCVDMetricsHeatmapView::FocusSampleBounds()
```

AST · строки 244–265

```
246 Записывает в bIsTrackingCamera значение false
247 Если (ViewerState && ViewerState->IsParticleDataValid())
249   Объявляет — const FVector2d Extent(ViewerState->GetHeatmapCellSize() * 0.5f);
250   Объявляет — FBox SelectionBox(ForceInitToZero);
252   Объявляет — FVector Avg = FVector::ZeroVector;
254   Объявляет — TArray<TSharedPtr<FParticleMetricEntry>> ParticleMetrics = *(ViewerState->GetParticleEntries());
255   Перебор — for (const TSharedPtr<FParticleMetricEntry>& Particle : ParticleMetrics)
257     Обновляет Avg операцией += с Particle->ParticleBounds.GetCenter()
260   Обновляет Avg операцией /= с ParticleMetrics.Num()
262   Записывает в State.FocusCenter значение -FVector2D(Avg.X, Avg.Y)
263   Вызывает UpdateTransform()
```

<a id="sym-123057"></a>

## SCVDMetricsHeatmapView::Teleport

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 267 · function

```
void SCVDMetricsHeatmapView::Teleport()
```

AST · строки 267–281

```
269 Если (ViewerState)
271   Если (FChaosVDPlaybackViewportClient* ViewportClient = ViewerState->GetPlaybackViewportClient())
273     Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
275     Объявляет — FVector WorldLocation = FVector(CursorWorldPosition, 400);
277     Вызывает ViewTransform.SetLocation(WorldLocation)
278     Вызывает ViewportClient->Invalidate()
```

<a id="sym-123058"></a>

## SCVDMetricsHeatmapView::BindCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 283 · function

```
void SCVDMetricsHeatmapView::BindCommands()
```

AST · строки 283–309

```
285 Объявляет — const FChaosVDMetricsHeatmapCommands& Commands = FChaosVDMetricsHeatmapCommands::Get();
287 Объявляет — FUIAction FocusBoundsAction;
288 Записывает в FocusBoundsAction.ExecuteAction значение FExecuteAction::CreateSP(this, &SCVDMetricsHeatmapView::FocusSampleBounds)
289 Записывает в FocusBoundsAction.CanExecuteAction значение FCanExecuteAction::CreateSPLambda(this, [this] { return ViewerState && ViewerState->IsParticleDataValid(); })
293 Вызывает CommandList->MapAction(Commands.FocusBounds, FocusBoundsAction)
295 Объявляет — FUIAction TrackEditorViewAction;
296 Записывает в TrackEditorViewAction.ExecuteAction значение FExecuteAction::CreateSPLambda(this, [this]() { bIsTrackingCamera = !bIsTrackingCamera; })
300 Записывает в TrackEditorViewAction.CanExecuteAction значение FCanExecuteAction::CreateSPLambda(this, [this]() { return ViewerState && ViewerState->IsParticleDataValid(); })
304 Записывает в TrackEditorViewAction.GetActionCheckState значение FGetActionCheckState::CreateSPLambda(this, [this]() { return bIsTrackingCamera ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
308 Вызывает CommandList->MapAction(Commands.TrackEditorView, TrackEditorViewAction)
```

<a id="sym-123059"></a>

## SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 290 · function

```
SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0302
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Возвращает ViewerState && ViewerState->IsParticleDataValid()
```

<a id="sym-123060"></a>

## SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 297 · function

```
SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0402()
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Записывает в bIsTrackingCamera значение !bIsTrackingCamera
```

<a id="sym-123061"></a>

## SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 301 · function

```
SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0502()
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [this]
302 Возвращает ViewerState && ViewerState->IsParticleDataValid()
```

<a id="sym-123062"></a>

## SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 305 · function

```
SCVDMetricsHeatmapView::BindCommands::__anon121a3dce0602()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает bIsTrackingCamera ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-123063"></a>

## SCVDMetricsHeatmapView::Tick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 311 · function

```
void SCVDMetricsHeatmapView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 311–317

```
313 Если (bIsTrackingCamera)
315   Вызывает FocusEditorView()
```

<a id="sym-123064"></a>

## SCVDMetricsHeatmapView::OnMouseButtonDown

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 319 · function

```
FReply SCVDMetricsHeatmapView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 319–343

```
321 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
322 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
324 Записывает в TotalMouseDelta значение 0.0f
326 Если (bIsLeftMouseButtonEffecting || bIsRightMouseButtonEffecting)
328   Если (bIsLeftMouseButtonEffecting)
330     Записывает в SelectionStart значение SelectionEnd = CursorWorldPosition
334   Если (bIsRightMouseButtonEffecting)
336     Записывает в bIsTrackingCamera значение false
339   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
342 Возвращает FReply::Unhandled()
```

<a id="sym-123065"></a>

## SCVDMetricsHeatmapView::OnMouseButtonUp

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 345 · function

```
FReply SCVDMetricsHeatmapView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 345–384

```
347 Если (!HasMouseCapture())
349   Возвращает FReply::Unhandled()
352 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
353 Объявляет — const bool bIsRightMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
355 Записывает в TotalMouseDelta значение 0.0f
357 Если (bIsLeftMouseButtonEffecting || bIsRightMouseButtonEffecting)
359   Вызывает UpdateMouseByEvent(MyGeometry, MouseEvent)
361   Объявляет — FReply ReplyState = FReply::Handled();
363   Если (bIsLeftMouseButtonEffecting)
365     Записывает в SelectionEnd значение CursorWorldPosition
366     Вызывает UpdateSelectionBox()
367     Записывает в bIsFiltering значение false
370   Если (bIsRightMouseButtonEffecting)
372     Записывает в bIsPanning значение false
375   Если (HasMouseCapture() && !IsMouseDragging())
377     Вызывает ReplyState.ReleaseMouseCapture()
380   Возвращает ReplyState
383 Возвращает FReply::Unhandled()
```

<a id="sym-123066"></a>

## SCVDMetricsHeatmapView::OnMouseButtonDoubleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 386 · function

```
FReply SCVDMetricsHeatmapView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 386–403

```
388 Объявляет — const bool bIsLeftMouseButtonEffecting = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
390 Объявляет — bool bHandled = false;
392 Если (IsScreenRectValid())
394   Если (bIsLeftMouseButtonEffecting)
396     Вызывает Teleport()
398     Записывает в bHandled значение true
402 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-123067"></a>

## SCVDMetricsHeatmapView::UpdateMouseByEvent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 405 · function

```
void SCVDMetricsHeatmapView::UpdateMouseByEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 405–409

```
407 Записывает в CursorScreenSpacePosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
408 Записывает в CursorWorldPosition значение State.ScreenToWorld.TransformPoint(FVector2D(CursorScreenSpacePosition))
```

<a id="sym-123068"></a>

## SCVDMetricsHeatmapView::UpdateTransform

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 411 · function

```
void SCVDMetricsHeatmapView::UpdateTransform() const
```

AST · строки 411–418

```
413 Объявляет — FTransform2d Translation(1.0f, State.FocusCenter);
414 Объявляет — FTransform2d ScaledExtentsOffset(State.Scale, State.ScreenRect.GetExtent());
416 Записывает в State.WorldToScreen значение Concatenate(Translation, ScaledExtentsOffset)
417 Записывает в State.ScreenToWorld значение State.WorldToScreen.Inverse()
```

<a id="sym-123069"></a>

## SCVDMetricsHeatmapView::OnMouseMove

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 420 · function

```
FReply SCVDMetricsHeatmapView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 420–468

```
422 Объявляет — const FVector2f CursorDelta = MouseEvent.GetCursorDelta();
424 Вызывает UpdateMouseByEvent(MyGeometry, MouseEvent)
426 Если (HasMouseCapture())
428   Обновляет TotalMouseDelta операцией += с CursorDelta.Size()
430   Объявляет — const bool bIsLeftMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
431   Объявляет — const bool bIsRightMouseButtonDown = MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
432   Объявляет — const bool bIsDragTrigger = TotalMouseDelta > FSlateApplication::Get().GetDragTriggerDistance();
434   Объявляет — const bool bIsDragging = IsMouseDragging();
436   Если (bIsLeftMouseButtonDown)
438     Если (!bIsFiltering && bIsDragTrigger && !bIsDragging)
440       Записывает в bIsFiltering значение true
443     Если (bIsFiltering)
445       Записывает в SelectionEnd значение CursorWorldPosition
446       Возвращает FReply::Handled()
450   Если (bIsRightMouseButtonDown)
452     Если (!bIsPanning && bIsDragTrigger && !bIsDragging)
454       Записывает в bIsPanning значение true
455       Записывает в LastCursorWorldDragPosition значение CursorWorldPosition
458     Если (bIsPanning)
460       Обновляет State.FocusCenter операцией += с (CursorWorldPosition - LastCursorWorldDragPosition)
461       Вызывает UpdateTransform()
462       Возвращает FReply::Handled()
467 Возвращает FReply::Unhandled()
```

<a id="sym-123070"></a>

## SCVDMetricsHeatmapView::OnMouseWheel

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 470 · function

```
FReply SCVDMetricsHeatmapView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 470–491

```
472 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
474 Если (IsScreenRectValid() && !IsMouseDragging())
476   Объявляет — const FVector2D CursorLocalPosition = CursorScreenSpacePosition - (MyGeometry.GetLocalSize() * 0.5f);
477   Объявляет — const FVector2D Position0 = State.ScreenToWorld.TransformVector(CursorLocalPosition);
478   Объявляет — const float Delta = 1.0f + FMath::Abs(MouseEvent.GetWheelDelta() / Private::ZoomDeltaScalingFactor);
479   Записывает в State.Scale значение FMath::Clamp( State.Scale * (MouseEvent.GetWheelDelta() > 0 ? Delta : (1.0f / Delta)), SCVDMetricsHeatmapState::HeatmapMinScale, SCVDMetricsHeatmapState::HeatmapMaxScale)
482   Вызывает UpdateTransform()
484   Объявляет — const FVector2D Position1 = State.ScreenToWorld.TransformVector(CursorLocalPosition);
485   Обновляет State.FocusCenter операцией += с (Position1 - Position0)
486   Вызывает UpdateTransform()
488   Возвращает FReply::Handled()
490 Возвращает FReply::Unhandled()
```

<a id="sym-123071"></a>

## SCVDMetricsHeatmapView::OnPaint

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 493 · function

```
int32 SCVDMetricsHeatmapView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 493–515

```
502 Записывает в State.ScreenRect значение FBox2f(FVector2f::ZeroVector, AllottedGeometry.GetLocalSize())
504 Вызывает UpdateTransform()
506 Записывает в LayerId значение PaintSpatialData(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
507 Записывает в LayerId значение PaintGrid(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
508 Записывает в LayerId значение PaintEditorView(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
509 Записывает в LayerId значение PaintSelectionBounds(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
510 Записывает в LayerId значение PaintAxes(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
511 Записывает в LayerId значение PaintLegend(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
513 Возвращает Super::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-123072"></a>

## SCVDMetricsHeatmapView::PaintGrid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 517 · function

```
int32 SCVDMetricsHeatmapView::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 517–582

```
523 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
525 Объявляет — const FBox2f ViewRectS(FVector2f(ForceInitToZero), AllottedGeometry.GetLocalSize());
526 Объявляет — const FBox2d ViewRectW = Private::TransformBox2D(FBox2D(ViewRectS), State.ScreenToWorld);
527 Если (ViewRectW.GetArea() <= 0.0f)
529   Возвращает LayerId
532 Объявляет — const int32 CellSizeW = ViewerState->GetHeatmapCellSize();
533 Объявляет — const float CellSizeS = State.Scale * CellSizeW;
535 Объявляет — const FBox2f VisibleGridRectW( FVector2f( FMath::Max(FMath::FloorToFloat(ViewRectW.Min.X / CellSizeW) * CellSizeW, ViewRectW.Min.X), FMath::Max(FMath::FloorToFloat(ViewRectW.Min.Y / CellSizeW) * CellSizeW, ViewRectW.Min.Y)), FVector2f( FMath::Min(FMath::CeilToFloat(ViewRectW.Max.X / CellSizeW) * CellSizeW, ViewRectW.Max.X), FMath::Min(FMath::CeilToFloat(ViewRectW.Max.Y / CellSizeW) * CellSizeW, ViewRectW.Max.Y)));
543 Объявляет — FLinearColor Color = FLinearColor(0.1f, 0.1f, 0.1f, 0.25f);
545 Объявляет — const FInt64Vector2 TopLeftW( FMath::FloorToFloat(VisibleGridRectW.Min.X / CellSizeW) * CellSizeW - (CellSizeW * 0.5f), FMath::FloorToFloat(VisibleGridRectW.Min.Y / CellSizeW) * CellSizeW - (CellSizeW * 0.5f));
549 Объявляет — const FInt64Vector2 BottomRightW( FMath::CeilToFloat(VisibleGridRectW.Max.X / CellSizeW) * CellSizeW + (CellSizeW * 0.5f), FMath::CeilToFloat(VisibleGridRectW.Max.Y / CellSizeW) * CellSizeW + (CellSizeW * 0.5f));
553 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
556 Цикл — for (int64 Y = TopLeftW.Y; Y <= BottomRightW.Y; Y += CellSizeW)
558   Объявляет — const FVector2d LineStartW(TopLeftW.X, Y);
559   Объявляет — const FVector2d LineEndW(BottomRightW.X, Y);
561   Объявляет — const FVector2f LineStartS(State.WorldToScreen.TransformPoint(LineStartW));
562   Объявляет — const FVector2f LineEndS(State.WorldToScreen.TransformPoint(LineEndW));
564   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, PaintGeometry, { LineStartS, LineEndS }, ESlateDrawEffect::None, Color, false, Private::GridThickness)
569 Цикл — for (int64 X = TopLeftW.X; X <= BottomRightW.X; X += CellSizeW)
571   Объявляет — const FVector2d LineStartW(X, TopLeftW.Y);
572   Объявляет — const FVector2d LineEndW(X, BottomRightW.Y);
574   Объявляет — const FVector2f LineStartS(State.WorldToScreen.TransformPoint(LineStartW));
575   Объявляет — const FVector2f LineEndS(State.WorldToScreen.TransformPoint(LineEndW));
577   Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, PaintGeometry, { LineStartS, LineEndS }, ESlateDrawEffect::None, Color, false, Private::GridThickness)
581 Возвращает LayerId + 1
```

<a id="sym-123073"></a>

## SCVDMetricsHeatmapView::PaintSpatialCell

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 584 · function

```
int32 SCVDMetricsHeatmapView::PaintSpatialCell(const SCVDMetricsHeatmapCellData & Cell,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 584–615

```
591 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
593 Объявляет — const FLinearColor PointColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange);
594 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
596 Объявляет — const int32 CellSizeW = ViewerState->GetHeatmapCellSize();
597 Объявляет — const float CellSizeS = State.Scale * CellSizeW;
599 Объявляет — double Top = ViewerState->GetHeatmapCellMaxThreshold() * CellSizeW * CellSizeW;
600 Объявляет — double Bottom = ViewerState->GetHeatmapCellMinThreshold() * CellSizeW * CellSizeW;
602 Объявляет — float Factor = (Top - Bottom) < KINDA_SMALL_NUMBER ? 0 : FMath::Max(Cell.CalculatedMetric - Bottom, 0.0) / (Top - Bottom);
603 Объявляет — const FVector2d GridTopLeftW(Cell.XCoord, Cell.YCoord);
604 Объявляет — const FVector2f GridTopLeftS(State.WorldToScreen.TransformPoint(GridTopLeftW));
606 Объявляет — const FPaintGeometry SampleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(CellSizeS), FSlateLayoutTransform(GridTopLeftS));
609 Объявляет — const FColor ValueColor = Private::GetHeatValueColor(Factor, ViewerState->GetHeatmapColorSettings());
611 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, SampleGeometry, WhiteBrush, ESlateDrawEffect::None, ValueColor)
614 Возвращает LayerId + 1
```

<a id="sym-123074"></a>

## SCVDMetricsHeatmapView::PaintEditorView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 617 · function

```
int32 SCVDMetricsHeatmapView::PaintEditorView(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 617–725

```
619 Если (FChaosVDPlaybackViewportClient* ViewportClient = ViewerState->GetPlaybackViewportClient())
621   Объявляет — FViewportCameraTransform& ViewTransform = ViewportClient->GetViewTransform();
623   Объявляет — FVector WorldLocation = ViewTransform.GetLocation();
625   Объявляет — FRotator ViewRotation = ViewportClient->GetViewRotation();
626   Объявляет — FRotationMatrix RotMatrix(ViewRotation);
628   Объявляет — FVector Forward = RotMatrix.GetScaledAxis(EAxis::X);
629   Объявляет — FVector Right = RotMatrix.GetScaledAxis(EAxis::Y);
630   Объявляет — FVector Up = RotMatrix.GetScaledAxis(EAxis::Z);
632   Объявляет — float FarPlane = ViewportClient->GetFarClipPlaneOverride();
633   Записывает в FarPlane значение FarPlane > 0 ? FarPlane : 20000
634   Объявляет — float FarWidth = 2 * FarPlane * FMath::Tan(FMath::DegreesToRadians(ViewportClient->ViewFOV / 2));
635   Объявляет — float FarHeight = FarWidth / ViewportClient->AspectRatio;
637   Объявляет — float VerticalFOV = FMath::Atan2(FarHeight / 2,FarPlane) * 2;
639   Объявляет — FVector FarCenter = WorldLocation + Forward * FarPlane;
641   Объявляет — FVector TopLeft = FarCenter - Right * (FarWidth / 2) + Up * (FarHeight / 2);
642   Объявляет — FVector TopRight = FarCenter + Right * (FarWidth / 2) + Up * (FarHeight / 2);
643   Объявляет — FVector BottomLeft = FarCenter - Right * (FarWidth / 2) - Up * (FarHeight / 2);
644   Объявляет — FVector BottomRight = FarCenter + Right * (FarWidth / 2) - Up * (FarHeight / 2);
646   Объявляет — const FVector2d EditorViewW(WorldLocation.X, WorldLocation.Y);
647   Объявляет — const FVector2f EditorViewS(State.WorldToScreen.TransformPoint(EditorViewW));
649   Объявляет — const FVector2d TopLeftW(TopLeft.X, TopLeft.Y);
650   Объявляет — const FVector2f TopLeftS(State.WorldToScreen.TransformPoint(TopLeftW));
652   Объявляет — const FVector2d TopRightW(TopRight.X, TopRight.Y);
653   Объявляет — const FVector2f TopRightS(State.WorldToScreen.TransformPoint(TopRightW));
655   Объявляет — const FVector2d BottomLeftW(BottomLeft.X, BottomLeft.Y);
656   Объявляет — const FVector2f BottomLeftS(State.WorldToScreen.TransformPoint(BottomLeftW));
658   Объявляет — const FVector2d BottomRightW(BottomRight.X, BottomRight.Y);
659   Объявляет — const FVector2f BottomRightS(State.WorldToScreen.TransformPoint(BottomRightW));
661   Объявляет — const FVector2f PointExtents = FVector2f(2.5f);
663   Объявляет — const FLinearColor PointColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange);
664   Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
666   Объявляет — const FPaintGeometry SamplePointGeometry = AllottedGeometry.ToPaintGeometry(PointExtents * 2.0f, FSlateLayoutTransform(EditorViewS - PointExtents / 2));
668   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, SamplePointGeometry, WhiteBrush, ESlateDrawEffect::None, PointColor)
671   Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
673   Объявляет — const float HalfFOV = ViewportClient->ViewFOV/2;
674   Объявляет — const float HalfVFOV = FMath::RadiansToDegrees(VerticalFOV) / 2;
676   Объявляет — FVector LeftNorm = Forward.RotateAngleAxis((90 + HalfFOV), Up);
677   Объявляет — FVector RightNorm = Forward.RotateAngleAxis(-(90 + HalfFOV), Up);
679   Объявляет — FVector TopNorm = Forward.RotateAngleAxis(-(90 + HalfVFOV), Right);
680   Объявляет — FVector BottomNorm = Forward.RotateAngleAxis((90 + HalfVFOV), Right);
683   Если ((LeftNorm.Z >= 0) != (TopNorm.Z >= 0))
685     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { EditorViewS, TopLeftS }, ESlateDrawEffect::None, PointColor, false, 1.5)
688   Если ((RightNorm.Z >= 0) != (TopNorm.Z >= 0))
690     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { EditorViewS, TopRightS }, ESlateDrawEffect::None, PointColor, false, 1.5)
693   Если ((LeftNorm.Z >= 0) != (BottomNorm.Z >= 0))
695     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { EditorViewS, BottomLeftS }, ESlateDrawEffect::None, PointColor, false, 1.5)
698   Если ((RightNorm.Z >= 0) != (BottomNorm.Z >= 0))
700     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { EditorViewS, BottomRightS }, ESlateDrawEffect::None, PointColor, false, 1.5)
703   Если ((Forward.Z >= 0) != (TopNorm.Z >= 0))
705     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { TopLeftS, TopRightS }, ESlateDrawEffect::None, PointColor, false, 1.5)
708   Если ((Forward.Z >= 0) != (BottomNorm.Z >= 0))
710     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { BottomLeftS, BottomRightS }, ESlateDrawEffect::None, PointColor, false, 1.5)
713   Если ((Forward.Z >= 0) != (LeftNorm.Z >= 0))
715     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { TopLeftS, BottomLeftS }, ESlateDrawEffect::None, PointColor, false, 1.5)
718   Если ((Forward.Z >= 0) != (RightNorm.Z >= 0))
720     Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, PaintGeometry, { TopRightS, BottomRightS }, ESlateDrawEffect::None, PointColor, false, 1.5)
724 Возвращает LayerId + 1
```

<a id="sym-123075"></a>

## SCVDMetricsHeatmapView::PaintSpatialData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 727 · function

```
int32 SCVDMetricsHeatmapView::PaintSpatialData(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 727–865

```
733 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
735 Если (!ViewerState || !ViewerState->IsParticleDataValid())
737   Возвращает LayerId + 1
740 Объявляет — const FLinearColor PointColor = USlateThemeManager::Get().GetColor(EStyleColor::AccentOrange);
741 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
743 Объявляет — TArray<TSharedPtr<FParticleMetricEntry>> ParticleMetrics = *ViewerState->GetParticleEntries();
745 Объявляет — const FBox2f ViewRectS(FVector2f(ForceInitToZero), AllottedGeometry.GetLocalSize());
746 Объявляет — const FBox2d ViewRectW = Private::TransformBox2D(FBox2D(ViewRectS), State.ScreenToWorld);
747 Если (ViewRectW.GetArea() <= 0.0f)
749   Возвращает LayerId
752 Объявляет — const int32 CellSizeW = ViewerState->GetHeatmapCellSize();
753 Объявляет — const float CellSizeS = State.Scale * CellSizeW;
755 Объявляет — const FBox2f VisibleGridRectW( FVector2f( FMath::Max(FMath::FloorToFloat(ViewRectW.Min.X / CellSizeW) * CellSizeW, ViewRectW.Min.X), FMath::Max(FMath::FloorToFloat(ViewRectW.Min.Y / CellSizeW) * CellSizeW, ViewRectW.Min.Y)), FVector2f( FMath::Min(FMath::CeilToFloat(ViewRectW.Max.X / CellSizeW) * CellSizeW, ViewRectW.Max.X), FMath::Min(FMath::CeilToFloat(ViewRectW.Max.Y / CellSizeW) * CellSizeW, ViewRectW.Max.Y)));
763 Объявляет — FLinearColor Color = FLinearColor(0.1f, 0.1f, 0.1f, 0.25f);
764 Объявляет — const FInt64Vector2 TopLeftW( FMath::FloorToFloat(VisibleGridRectW.Min.X / CellSizeW) * CellSizeW - (CellSizeW * 0.5f), FMath::FloorToFloat(VisibleGridRectW.Min.Y / CellSizeW) * CellSizeW - (CellSizeW * 0.5f));
768 Объявляет — const FInt64Vector2 BottomRightW( FMath::CeilToFloat(VisibleGridRectW.Max.X / CellSizeW) * CellSizeW + (CellSizeW * 0.5f), FMath::CeilToFloat(VisibleGridRectW.Max.Y / CellSizeW) * CellSizeW + (CellSizeW * 0.5f));
772 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry();
775 Вызывает CellData.RemoveAllSwap([this, &ViewRectS, &AllottedGeometry, &MyCullingRect, &OutDrawElements, &LayerId, &CellSizeW](const SCVDMetricsHeatmapCellData& Item) { const FVector2d GridTopLeftW(Item.XCoord, Item.YCoord); const FVector2d GridBottomRightW(Item.XCoord + CellSizeW, Item.YCoord + CellSizeW); const FVector2f GridTopLeftS(State.WorldToScreen.TransformPoint(GridTopLeftW)); const FVector2f GridBottomRightS(State.WorldToScreen.TransformPoint(GridBottomRightW)); if (ViewRectS.Intersect(FBox2f(GridTopLeftS, GridBottomRightS))) { PaintSpatialCell(Item, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId); return false; } CalculatedCells.Remove(GridTopLeftW); return true; })
793 Объявляет — TArray<int32> ComplexityEntriesIndexes;
794 Вызывает ComplexityEntriesIndexes.Reserve(32)
797 Цикл — for (int64 Y = TopLeftW.Y; Y <= BottomRightW.Y; Y += CellSizeW)
799   Цикл — for (int64 X = TopLeftW.X; X <= BottomRightW.X; X += CellSizeW)
801     Объявляет — const FVector2d GridTopLeftW(X, Y);
802     Объявляет — const FVector2d GridBottomRightW(X + CellSizeW, Y + CellSizeW);
804     Объявляет — const FVector2f GridTopLeftS(State.WorldToScreen.TransformPoint(GridTopLeftW));
805     Объявляет — const FVector2f GridBottomRightS(State.WorldToScreen.TransformPoint(GridBottomRightW));
807     Объявляет — FBox2d Grid2D = FBox2d(GridTopLeftW, GridBottomRightW);
809     Если (CalculatedCells.Contains(GridTopLeftW))
811       Переходит к следующей итерации — continue;
814     Если (QuadTree->GetTreeBox().Intersect(Grid2D))
816       Объявляет — SCVDMetricsHeatmapCellData NewData;
817       Записывает в NewData.XCoord значение X
818       Записывает в NewData.YCoord значение Y
819       Объявляет — FParticleMetricEntry GridStats;
820       Вызывает ComplexityEntriesIndexes.Reset()
822       Вызывает QuadTree->GetElements(Grid2D, ComplexityEntriesIndexes)
824       Объявляет — FBox ParticlesBounds;
826       Объявляет — double Stat = 0;
828       Перебор — for (int32 EntryIndex : ComplexityEntriesIndexes)
830         Если (TSharedPtr<FParticleMetricEntry>& ParticleEntry = ParticleMetrics[EntryIndex])
832           Объявляет — float Volume = ParticleEntry->GetVolumeSafe();
833           Объявляет — double Metric = ParticleEntry->GetMetric(ViewerState->GetSelectedComplexity(), ViewerState->GetSelectedMetric());
835           Объявляет — FBox2d ParticleBounds = FBox2d(FVector2d(ParticleEntry->ParticleBounds.Min.X, ParticleEntry->ParticleBounds.Min.Y), FVector2d(ParticleEntry->ParticleBounds.Max.X, ParticleEntry->ParticleBounds.Max.Y));
837           Объявляет — double OverlapArea = Grid2D.Overlap(ParticleBounds).GetArea();
838           Объявляет — double Area = FMath::Max(ParticleBounds.GetArea(), UE_KINDA_SMALL_NUMBER);
842           Если (ViewerState->GetSelectedMetric() == ChaosVDParticleMetricsType::PrimitiveDensity)
844             Обновляет Metric операцией *= с Volume * (OverlapArea / Area)
846           Иначе
846             Если (ViewerState->GetSelectedMetric() == ChaosVDParticleMetricsType::MemoryUsage)
848               Обновляет Metric операцией *= с (OverlapArea / Area)
851           Обновляет Stat операцией += с Metric
855       Записывает в NewData.CalculatedMetric значение Stat
857       Вызывает CellData.Add(NewData)
858       Вызывает CalculatedCells.Add(GridTopLeftW)
859       Вызывает PaintSpatialCell(NewData, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
864 Возвращает LayerId + 1
```

<a id="sym-123076"></a>

## SCVDMetricsHeatmapView::PaintSpatialData::__anon121a3dce0702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 776 · function

```
SCVDMetricsHeatmapView::PaintSpatialData::__anon121a3dce0702(const SCVDMetricsHeatmapCellData& Item)
```

Лямбда AST · строки 776–791

```
775 Захват лямбды — [this, &ViewRectS, &AllottedGeometry, &MyCullingRect, &OutDrawElements, &LayerId, &CellSizeW]
777 Объявляет — const FVector2d GridTopLeftW(Item.XCoord, Item.YCoord);
778 Объявляет — const FVector2d GridBottomRightW(Item.XCoord + CellSizeW, Item.YCoord + CellSizeW);
780 Объявляет — const FVector2f GridTopLeftS(State.WorldToScreen.TransformPoint(GridTopLeftW));
781 Объявляет — const FVector2f GridBottomRightS(State.WorldToScreen.TransformPoint(GridBottomRightW));
783 Если (ViewRectS.Intersect(FBox2f(GridTopLeftS, GridBottomRightS)))
785   Вызывает PaintSpatialCell(Item, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId)
786   Возвращает false
789 Вызывает CalculatedCells.Remove(GridTopLeftW)
790 Возвращает true
```

<a id="sym-123077"></a>

## SCVDMetricsHeatmapView::PaintSelectionBounds

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 868 · function

```
int32 SCVDMetricsHeatmapView::PaintSelectionBounds(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 868–895

```
870 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
872 Объявляет — const FBox2D FilterBox = FBox2D(FVector2D::Min(SelectionStart, SelectionEnd), FVector2D::Max(SelectionStart, SelectionEnd));
873 Если (FilterBox.GetArea() > 0.0f)
875   Объявляет — const FVector2D SelectionMinBounds = State.WorldToScreen.TransformPoint(FilterBox.Min);
876   Объявляет — const FVector2D SelectionMaxBounds = State.WorldToScreen.TransformPoint(FilterBox.Max);
877   Объявляет — const bool bAntiAlias = true;
878   Объявляет — const ESlateDrawEffect UsedEffect = ESlateDrawEffect::None;
880   Объявляет — TArray<FVector2D> LinePoints;
881   Вызывает LinePoints.Add(SelectionMinBounds)
882   Вызывает LinePoints.Add(FVector2D(SelectionMinBounds.X, SelectionMaxBounds.Y))
883   Вызывает LinePoints.Add(SelectionMaxBounds)
884   Вызывает LinePoints.Add(FVector2D(SelectionMaxBounds.X, SelectionMinBounds.Y))
885   Вызывает LinePoints.Add(SelectionMinBounds)
887   Объявляет — const FSlateColor FilterColor = FSlateColor::UseForeground();
889   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, UsedEffect, FilterColor.GetSpecifiedColor(), bAntiAlias, Private::FilterThickness)
894 Возвращает LayerId + 1
```

<a id="sym-123078"></a>

## SCVDMetricsHeatmapView::PaintAxes

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 897 · function

```
int32 SCVDMetricsHeatmapView::PaintAxes(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 897–987

```
903 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
905 Объявляет — const FVector2f AxisOrigin( State.ScreenRect.Min.X + Private::AxesXOffset, State.ScreenRect.Max.Y - Private::AxesYOffset);
908 Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
909 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
911 Объявляет — const FVector2f TextSize = FontMeasureService->Measure(TEXT("Z"), SmallLayoutFont);
912 Объявляет — const float XL(TextSize.X);
913 Объявляет — const float YL(TextSize.Y);
915 Объявляет — const FQuat2f Rotation(0);
917 Объявляет — auto DrawAxis = [&Rotation, &AxisOrigin, &SmallLayoutFont, XL, YL]( const FGeometry& AllottedGeometry, FVector2f Axis, const FText& AxisName, const FLinearColor& AxisBaseColor, const FLinearColor& AxisShadowColor, FSlateWindowElementList& OutDrawElements, int32 LayerId) { const FVector2f AxisUnitVec = Rotation.TransformVector(Axis); const FVector2f AxisVec = Private::AxisSize * AxisUnitVec; const FVector2f AxisEnd = AxisOrigin + AxisVec; const FVector2f AxisShadowOffset = Private::GetAxisShadowOffset(AxisOrigin, AxisEnd); /// Line (shadow) FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), {AxisOrigin + AxisShadowOffset, AxisEnd + AxisShadowOffset}, ESlateDrawEffect::None, AxisShadowColor, true, Private::AxesOutlineThickness); // Line (foreground) FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), {AxisOrigin, AxisEnd}, ESlateDrawEffect::None, AxisBaseColor, true, Private::AxesOutlineThickness); const FVector2f TextVec = (Private::AxisSize + Private::AxisTextDistance) * AxisUnitVec; const FVector2f TextEnd = AxisOrigin + TextVec; const FSlateLayoutTransform Offset(FVector2f(TextEnd.X - 0.5f * XL, TextEnd.Y - 0.5f * YL)); const FSlateLayoutTransform ShadowOffset(FVector2f(1.0f, 1.0f)); // Text (shadow) FSlateDrawElement::MakeText(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(Offset.Concatenate(ShadowOffset)), AxisName, SmallLayoutFont, ESlateDrawEffect::None, AxisShadowColor); // Text (foreground) FSlateDrawElement::MakeText(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(Offset), AxisName, SmallLayoutFont, ESlateDrawEffect::None, AxisBaseColor); return LayerId; };
954 Объявляет — const bool bUsingLUFCoordinateSystem = AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward;
958 Объявляет — const FLinearColor XAxisBaseColor = AxisDisplayInfo::GetAxisColor(EAxisList::X);
959 Объявляет — const FLinearColor XAxisShadowColor = Private::GetAxisShadowColor(XAxisBaseColor);
960 Записывает в LayerId значение DrawAxis(AllottedGeometry, FVector2f(bUsingLUFCoordinateSystem ? FVector3f::ForwardVector : FVector3f::XAxisVector), AxisDisplayInfo::GetAxisDisplayNameShort(bUsingLUFCoordinateSystem ? EAxisList::Forward : EAxisList::X), XAxisBaseColor, XAxisShadowColor, OutDrawElements, LayerId)
967 Объявляет — const FLinearColor YAxisBaseColor = AxisDisplayInfo::GetAxisColor(EAxisList::Y);
968 Объявляет — const FLinearColor YAxisShadowColor = Private::GetAxisShadowColor(YAxisBaseColor);
969 Записывает в LayerId значение DrawAxis(AllottedGeometry, FVector2f(bUsingLUFCoordinateSystem ? FVector3f::LeftVector : FVector3f::YAxisVector), AxisDisplayInfo::GetAxisDisplayNameShort(bUsingLUFCoordinateSystem ? EAxisList::Left : EAxisList::Y), YAxisBaseColor, YAxisShadowColor, OutDrawElements, LayerId)
974 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush(TEXT("WhiteTexture"));
977 Объявляет — const FPaintGeometry AxisCenterPointOuterGeometry = AllottedGeometry.ToPaintGeometry( Private::AxisCenterPointOuterSize, FSlateLayoutTransform(AxisOrigin - (Private::AxisCenterPointOuterSize * 0.5f)));
979 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++LayerId, AxisCenterPointOuterGeometry, WhiteBrush, ESlateDrawEffect::None, Private::AxisCenterPointOuterColor)
982 Объявляет — const FPaintGeometry AxisCenterPointInnerGeometry = AllottedGeometry.ToPaintGeometry( Private::AxisCenterPointInnerSize, FSlateLayoutTransform(AxisOrigin - (Private::AxisCenterPointInnerSize * 0.5f)));
984 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, ++LayerId, AxisCenterPointInnerGeometry, WhiteBrush, ESlateDrawEffect::None, Private::AxisCenterPointInnerColor)
986 Возвращает LayerId + 1
```

<a id="sym-123079"></a>

## SCVDMetricsHeatmapView::PaintAxes::__anon121a3dce0802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 921 · function

```
SCVDMetricsHeatmapView::PaintAxes::__anon121a3dce0802( const FGeometry& AllottedGeometry, FVector2f Axis, const FText& AxisName, const FLinearColor& AxisBaseColor, const FLinearColor& AxisShadowColor, FSlateWindowElementList& OutDrawElements, int32 LayerId)
```

Лямбда AST · строки 921–952

```
917 Захват лямбды — [&Rotation, &AxisOrigin, &SmallLayoutFont, XL, YL]
922 Объявляет — const FVector2f AxisUnitVec = Rotation.TransformVector(Axis);
923 Объявляет — const FVector2f AxisVec = Private::AxisSize * AxisUnitVec;
924 Объявляет — const FVector2f AxisEnd = AxisOrigin + AxisVec;
926 Объявляет — const FVector2f AxisShadowOffset = Private::GetAxisShadowOffset(AxisOrigin, AxisEnd);
929 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), {AxisOrigin + AxisShadowOffset, AxisEnd + AxisShadowOffset}, ESlateDrawEffect::None, AxisShadowColor, true, Private::AxesOutlineThickness)
934 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), {AxisOrigin, AxisEnd}, ESlateDrawEffect::None, AxisBaseColor, true, Private::AxesOutlineThickness)
937 Объявляет — const FVector2f TextVec = (Private::AxisSize + Private::AxisTextDistance) * AxisUnitVec;
938 Объявляет — const FVector2f TextEnd = AxisOrigin + TextVec;
940 Объявляет — const FSlateLayoutTransform Offset(FVector2f(TextEnd.X - 0.5f * XL, TextEnd.Y - 0.5f * YL));
941 Объявляет — const FSlateLayoutTransform ShadowOffset(FVector2f(1.0f, 1.0f));
944 Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(Offset.Concatenate(ShadowOffset)), AxisName, SmallLayoutFont, ESlateDrawEffect::None, AxisShadowColor)
948 Вызывает FSlateDrawElement::MakeText(OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(Offset), AxisName, SmallLayoutFont, ESlateDrawEffect::None, AxisBaseColor)
951 Возвращает LayerId
```

<a id="sym-123080"></a>

## SCVDMetricsHeatmapView::PaintLegend

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 989 · function

```
int32 SCVDMetricsHeatmapView::PaintLegend(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 989–1035

```
995 Объявляет — using namespace Chaos::VD::PerformanceMetrics;
997 Объявляет — const FPaintGeometry GradientGeometry = AllottedGeometry.ToPaintGeometry( FVector2d(Private::LegendWidth, Private::LegendHeight), FSlateLayoutTransform{FVector2d( AllottedGeometry.GetLocalSize().X - Private::LegendXOffset - Private::LegendWidth, AllottedGeometry.GetLocalSize().Y - Private::LegendYOffset - Private::LegendHeight)});
1003 Объявляет — const FPaintGeometry OutlineGeometry = AllottedGeometry.ToPaintGeometry( FVector2d( Private::LegendWidth + Private::LegendOutlineThickness * 2, Private::LegendHeight + Private::LegendOutlineThickness * 2), FSlateLayoutTransform{FVector2d( AllottedGeometry.GetLocalSize().X - Private::LegendXOffset - Private::LegendWidth - Private::LegendOutlineThickness, AllottedGeometry.GetLocalSize().Y - Private::LegendYOffset - Private::LegendHeight - Private::LegendOutlineThickness)});
1013 Объявляет — const FChaosVDHeatmapColorSettings& ColorProperties = ViewerState->GetHeatmapColorSettings();
1015 Объявляет — TArray<FSlateGradientStop> GradientStops;
1016 Объявляет — const float ThresholdRangeWidth = Private::LegendWidth * Private::ThresholdPositionRatio;
1018 Перебор — for (const float Percentage : {ColorProperties.LowpointRatio, ColorProperties.MidpointRatio, 1.0f})
1020   Вызывает GradientStops.Add(FSlateGradientStop( ThresholdRangeWidth * Percentage, Private::GetHeatValueColor(Percentage, ColorProperties).WithAlpha(255)))
1024 Вызывает GradientStops.Add(FSlateGradientStop(ThresholdRangeWidth, ColorProperties.HighValueColor))
1025 Вызывает GradientStops.Add(FSlateGradientStop(Private::LegendWidth, ColorProperties.MaxValueColor))
1027 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, OutlineGeometry, FAppStyle::GetBrush(TEXT("WhiteTexture")), ESlateDrawEffect::None, USlateThemeManager::Get().GetColor(EStyleColor::Black))
1031 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, ++LayerId, GradientGeometry, GradientStops, Orient_Vertical, ESlateDrawEffect::None)
1034 Возвращает LayerId + 1
```

<a id="sym-123081"></a>

## SCVDMetricsHeatmapView::UpdateSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 1037 · function

```
void SCVDMetricsHeatmapView::UpdateSelectionBox()
```

AST · строки 1037–1053

```
1039 Объявляет — FBox2D NewFilterBox(FVector2D::Min(SelectionStart, SelectionEnd), FVector2D::Max(SelectionStart, SelectionEnd));
1040 Если (NewFilterBox.GetArea() <= 0.0f)
1042   Вызывает NewFilterBox.Init()
1045 Если (ViewerState)
1047   Объявляет — const FBox2D CurrentFilterBox = ViewerState->GetSelectionBox();
1048   Если (CurrentFilterBox != NewFilterBox)
1050     Вызывает ViewerState->SetSelectionBox(NewFilterBox)
```

<a id="sym-123082"></a>

## SCVDMetricsHeatmapView::IsScreenRectValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 1055 · function

```
bool SCVDMetricsHeatmapView::IsScreenRectValid() const
```

AST · строки 1055–1058

```
1057 Возвращает State.ScreenRect.bIsValid
```

<a id="sym-123083"></a>

## SCVDMetricsHeatmapView::IsMouseDragging

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.cpp, строка 1060 · function

```
bool SCVDMetricsHeatmapView::IsMouseDragging() const
```

AST · строки 1060–1063

```
1062 Возвращает bIsPanning || bIsFiltering
```

<a id="sym-123084"></a>

## SCVDMetricsHeatmapView::SLATE_DECLARE_WIDGET

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 45 · prototype

```
SCVDMetricsHeatmapView::SLATE_DECLARE_WIDGET(SCVDMetricsHeatmapView,SCompoundWidget)
```

[Одноимённые определения макроса](macros.md#macro-1807)

<a id="sym-123085"></a>

## SCVDMetricsHeatmapView::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 48 · function

```
SCVDMetricsHeatmapView::SLATE_BEGIN_ARGS(SCVDMetricsHeatmapView)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-123086"></a>

## SCVDMetricsHeatmapView::SCVDMetricsHeatmapView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 51 · prototype

```
SLATE_END_ARGS () SCVDMetricsHeatmapView::SCVDMetricsHeatmapView()
```

Реализация для этой записи пока не установлена.

<a id="sym-123087"></a>

## SCVDMetricsHeatmapView::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 53 · prototype

```
void SCVDMetricsHeatmapView::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> InCVDScene,TSharedPtr<FChaosVDMetricsViewerState> InViewerState)
```

[Разбор связанной реализации](symbols-0124.md#sym-123051)

<a id="sym-123088"></a>

## SCVDMetricsHeatmapView::RefreshHeatmapView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 55 · prototype

```
void SCVDMetricsHeatmapView::RefreshHeatmapView(bool bInvalidateBounds=true)
```

[Разбор связанной реализации](symbols-0124.md#sym-123054)

<a id="sym-123089"></a>

## SCVDMetricsHeatmapView::FocusEditorView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 57 · prototype

```
void SCVDMetricsHeatmapView::FocusEditorView() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123055)

<a id="sym-123090"></a>

## SCVDMetricsHeatmapView::FocusSampleBounds

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 58 · prototype

```
void SCVDMetricsHeatmapView::FocusSampleBounds()
```

[Разбор связанной реализации](symbols-0124.md#sym-123056)

<a id="sym-123091"></a>

## SCVDMetricsHeatmapView::Teleport

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 60 · prototype

```
void SCVDMetricsHeatmapView::Teleport()
```

[Разбор связанной реализации](symbols-0124.md#sym-123057)

<a id="sym-123092"></a>

## SCVDMetricsHeatmapView::BindCommands

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 63 · prototype

```
void SCVDMetricsHeatmapView::BindCommands()
```

[Разбор связанной реализации](symbols-0124.md#sym-123058)

<a id="sym-123093"></a>

## SCVDMetricsHeatmapView::Tick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 64 · prototype

```
void SCVDMetricsHeatmapView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0124.md#sym-123063)

<a id="sym-123094"></a>

## SCVDMetricsHeatmapView::UpdateMouseByEvent

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 66 · prototype

```
void SCVDMetricsHeatmapView::UpdateMouseByEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123067)

<a id="sym-123095"></a>

## SCVDMetricsHeatmapView::UpdateTransform

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 67 · prototype

```
void SCVDMetricsHeatmapView::UpdateTransform() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123068)

<a id="sym-123096"></a>

## SCVDMetricsHeatmapView::OnPaint

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 68 · prototype

```
int32 SCVDMetricsHeatmapView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123071)

<a id="sym-123097"></a>

## SCVDMetricsHeatmapView::OnMouseButtonDown

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 69 · prototype

```
FReply SCVDMetricsHeatmapView::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123064)

<a id="sym-123098"></a>

## SCVDMetricsHeatmapView::OnMouseButtonUp

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 70 · prototype

```
FReply SCVDMetricsHeatmapView::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123065)

<a id="sym-123099"></a>

## SCVDMetricsHeatmapView::OnMouseButtonDoubleClick

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 71 · prototype

```
FReply SCVDMetricsHeatmapView::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123066)

<a id="sym-123100"></a>

## SCVDMetricsHeatmapView::OnMouseMove

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 72 · prototype

```
FReply SCVDMetricsHeatmapView::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123069)

<a id="sym-123101"></a>

## SCVDMetricsHeatmapView::OnMouseWheel

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 73 · prototype

```
FReply SCVDMetricsHeatmapView::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123070)

<a id="sym-123102"></a>

## SCVDMetricsHeatmapView::PaintGrid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 75 · prototype

```
int32 SCVDMetricsHeatmapView::PaintGrid(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123072)

<a id="sym-123103"></a>

## SCVDMetricsHeatmapView::PaintSpatialCell

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 76 · prototype

```
int32 SCVDMetricsHeatmapView::PaintSpatialCell(const SCVDMetricsHeatmapCellData & Cell,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123073)

<a id="sym-123104"></a>

## SCVDMetricsHeatmapView::PaintEditorView

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 77 · prototype

```
int32 SCVDMetricsHeatmapView::PaintEditorView(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123074)

<a id="sym-123105"></a>

## SCVDMetricsHeatmapView::PaintSpatialData

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 78 · prototype

```
int32 SCVDMetricsHeatmapView::PaintSpatialData(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123075)

<a id="sym-123106"></a>

## SCVDMetricsHeatmapView::PaintSelectionBounds

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 79 · prototype

```
int32 SCVDMetricsHeatmapView::PaintSelectionBounds(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123077)

<a id="sym-123107"></a>

## SCVDMetricsHeatmapView::PaintAxes

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 80 · prototype

```
int32 SCVDMetricsHeatmapView::PaintAxes(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123078)

<a id="sym-123108"></a>

## SCVDMetricsHeatmapView::PaintLegend

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 81 · prototype

```
int32 SCVDMetricsHeatmapView::PaintLegend(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123080)

<a id="sym-123109"></a>

## SCVDMetricsHeatmapView::UpdateSelectionBox

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 83 · prototype

```
void SCVDMetricsHeatmapView::UpdateSelectionBox()
```

[Разбор связанной реализации](symbols-0124.md#sym-123081)

<a id="sym-123110"></a>

## SCVDMetricsHeatmapView::IsScreenRectValid

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 85 · prototype

```
bool SCVDMetricsHeatmapView::IsScreenRectValid() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123082)

<a id="sym-123111"></a>

## SCVDMetricsHeatmapView::IsMouseDragging

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SMetricsHeatmap.h, строка 86 · prototype

```
bool SCVDMetricsHeatmapView::IsMouseDragging() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123083)

<a id="sym-123112"></a>

## SPerfMetricsViewer::Construct

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 44 · function

```
void SPerfMetricsViewer::Construct(const FArguments & InArgs,const TWeakPtr<FChaosVDScene> & InCVDScene,const TWeakPtr<SChaosVDMainTab> & InWeakMainTab)
```

AST · строки 44–259

```
46 Записывает в WeakCVDScene значение InCVDScene
47 Записывает в WeakMainTab значение InWeakMainTab
49 Записывает в ViewerState значение MakeShared<FChaosVDMetricsViewerState>()
50 Вызывает ViewerState->SetParticleMetrics(MakeShared<TArray<TSharedPtr<FParticleMetricEntry>>>())
52 Если (TSharedPtr<SChaosVDMainTab> MainTab = InWeakMainTab.Pin())
54   Вызывает ViewerState->SetEditorModeTools(MainTab->GetEditorModeManager().AsWeak())
57 Вызывает ViewerState->UpdateDataFromSettings()
59 Операция — ChildSlot[ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(NoPadding) [ SNew(SBorder) .Padding(FMargin(0, 0, 0, 2.0)) [ GenerateMainToolbarWidget() ] ] + SVerticalBox::Slot() .FillHeight(1) .Padding(NoPadding) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) +SSplitter::Slot() .Resizable(true) .Value(0.6f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(6.0, 6.0, 6.0, 4.0)) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("ComplexitySelectLabel","Selected Collision Complexity: ")) ] +SHorizontalBox::Slot() [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "ComboButton") .ContentPadding(FMargin(4.0f, 2.0f)) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection("SelectParameter", LOCTEXT("SelectParameter", "Select Parameter")); MenuBuilder.AddMenuEntry( LOCTEXT("SimpleSelectorLabel", "Simple"), LOCTEXT("SimpleSelectorTooltip", "Simple"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Simple); }), FCanExecuteAction()) ); MenuBuilder.AddMenuEntry( LOCTEXT("ComplexSelectorLabel", "Complex"), LOCTEXT("ComplexSelectorTooltip", "Complex"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Complex); }), FCanExecuteAction()) ); MenuBuilder.AddMenuEntry( LOCTEXT("AllSelectorLabel", "All"), LOCTEXT("AllSelectorTooltip", "All"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::All); }), FCanExecuteAction()) ); MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { switch (ViewerState->GetSelectedComplexity()) { case ChaosVDCollisionComplexityFilteringOptions::Simple: return LOCTEXT("SimpleSelectorLabel", "Simple"); case ChaosVDCollisionComplexityFilteringOptions::Complex: return LOCTEXT("ComplexSelectorLabel", "Complex"); case ChaosVDCollisionComplexityFilteringOptions::All: return LOCTEXT("AllSelectorLabel", "All"); } return LOCTEXT("SimpleSelectorLabel", "Simple"); }) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(6.0, 4.0, 6.0, 4.0)) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("MetricSelectLabel","Selected Metric: ")) ] +SHorizontalBox::Slot() [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "ComboButton") .ContentPadding(FMargin(4.0f, 2.0f)) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection("SelectParameter", LOCTEXT("SelectParameter", "Select Parameter")); MenuBuilder.AddMenuEntry( LOCTEXT("PrimitiveDensitySelectorLabel", "Primitive Density"), LOCTEXT("PrimitiveDensitySelectorTooltip", "Primitive Density"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::PrimitiveDensity); }), FCanExecuteAction()) ); MenuBuilder.AddMenuEntry( LOCTEXT("MemoryUsageSelectorLabel", "Memory Usage"), LOCTEXT("MemoryUsageSelectorTooltip", "Memory Usage"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::MemoryUsage); }), FCanExecuteAction()) ); MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([this]() { switch (ViewerState->GetSelectedMetric()) { case ChaosVDParticleMetricsType::PrimitiveDensity: return LOCTEXT("PrimitiveDensitySelectorLabel", "Primitive Density"); case ChaosVDParticleMetricsType::MemoryUsage: return LOCTEXT("MemoryUsageSelectorLabel", "Memory Usage"); } return LOCTEXT("SelectParameterEllipsis", "Select Metric ..."); }) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(6.0, 4.0, 6.0, 4.0)) .FillHeight(1) [ SAssignNew(Metrics, SChaosVDMetricsView, InCVDScene, ViewerState) ] ] +SSplitter::Slot() .Value(0.4f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) + SSplitter::Slot() .Value(0.6f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(Heatmap, SCVDMetricsHeatmapView, InCVDScene, ViewerState) ] ] + SSplitter::Slot() .Resizable(true) .Value(0.4f) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(Histogram, SCVDMetricsHistogramPanelView, ViewerState) ] ] ] ] ]
```

<a id="sym-123113"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0102

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 100 · function

```
TSharedRef<SWidget> SPerfMetricsViewer::Construct::__anon34b6ee8d0102()
```

Лямбда AST · строки 100–139

```
99 Захват лямбды — [this]
101 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
102 Вызывает MenuBuilder.BeginSection("SelectParameter", LOCTEXT("SelectParameter", "Select Parameter"))
103 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SimpleSelectorLabel", "Simple"), LOCTEXT("SimpleSelectorTooltip", "Simple"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Simple); }), FCanExecuteAction()) )
114 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ComplexSelectorLabel", "Complex"), LOCTEXT("ComplexSelectorTooltip", "Complex"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Complex); }), FCanExecuteAction()) )
125 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AllSelectorLabel", "All"), LOCTEXT("AllSelectorTooltip", "All"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::All); }), FCanExecuteAction()) )
136 Вызывает MenuBuilder.EndSection()
138 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-123114"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0202

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 109 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0202()
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [this]
110 Вызывает ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Simple)
```

<a id="sym-123115"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0302

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 120 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0302()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Вызывает ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::Complex)
```

<a id="sym-123116"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0402

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 131 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0102::__anon34b6ee8d0402()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Вызывает ViewerState->SetSelectedComplexity(ChaosVDCollisionComplexityFilteringOptions::All)
```

<a id="sym-123117"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0502

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 144 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0502()
```

Лямбда AST · строки 144–155

```
143 Захват лямбды — [this]
145 Выбор ветви — switch (ViewerState->GetSelectedComplexity())
147   Ветка ChaosVDCollisionComplexityFilteringOptions::Simple
148     Возвращает LOCTEXT("SimpleSelectorLabel", "Simple")
149   Ветка ChaosVDCollisionComplexityFilteringOptions::Complex
150     Возвращает LOCTEXT("ComplexSelectorLabel", "Complex")
151   Ветка ChaosVDCollisionComplexityFilteringOptions::All
152     Возвращает LOCTEXT("AllSelectorLabel", "All")
154 Возвращает LOCTEXT("SimpleSelectorLabel", "Simple")
```

<a id="sym-123118"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0602

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 177 · function

```
TSharedRef<SWidget> SPerfMetricsViewer::Construct::__anon34b6ee8d0602()
```

Лямбда AST · строки 177–205

```
176 Захват лямбды — [this]
178 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
179 Вызывает MenuBuilder.BeginSection("SelectParameter", LOCTEXT("SelectParameter", "Select Parameter"))
180 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PrimitiveDensitySelectorLabel", "Primitive Density"), LOCTEXT("PrimitiveDensitySelectorTooltip", "Primitive Density"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::PrimitiveDensity); }), FCanExecuteAction()) )
191 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MemoryUsageSelectorLabel", "Memory Usage"), LOCTEXT("MemoryUsageSelectorTooltip", "Memory Usage"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::MemoryUsage); }), FCanExecuteAction()) )
202 Вызывает MenuBuilder.EndSection()
204 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-123119"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0602::__anon34b6ee8d0702

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 186 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0602::__anon34b6ee8d0702()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Вызывает ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::PrimitiveDensity)
```

<a id="sym-123120"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0602::__anon34b6ee8d0802

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 197 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0602::__anon34b6ee8d0802()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this]
198 Вызывает ViewerState->SetSelectedMetric(ChaosVDParticleMetricsType::MemoryUsage)
```

<a id="sym-123121"></a>

## SPerfMetricsViewer::Construct::__anon34b6ee8d0902

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 210 · function

```
SPerfMetricsViewer::Construct::__anon34b6ee8d0902()
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — [this]
211 Выбор ветви — switch (ViewerState->GetSelectedMetric())
213   Ветка ChaosVDParticleMetricsType::PrimitiveDensity
214     Возвращает LOCTEXT("PrimitiveDensitySelectorLabel", "Primitive Density")
215   Ветка ChaosVDParticleMetricsType::MemoryUsage
216     Возвращает LOCTEXT("MemoryUsageSelectorLabel", "Memory Usage")
218 Возвращает LOCTEXT("SelectParameterEllipsis", "Select Metric ...")
```

<a id="sym-123122"></a>

## SPerfMetricsViewer::SetTargetSolverID

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 261 · function

```
void SPerfMetricsViewer::SetTargetSolverID(FTargetSolverEntry NewTarget)
```

Выполняет присваивание CurrentTargetSolver из NewTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 261–264

```
263 Записывает в CurrentTargetSolver значение NewTarget
```

<a id="sym-123123"></a>

## SPerfMetricsViewer::AnalyzeCurrentFrame

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 266 · function

```
void SPerfMetricsViewer::AnalyzeCurrentFrame(TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> & OutMetrics,TWeakPtr<FChaosVDScene> WeakCVDScenePtr,int32 SolverID)
```

AST · строки 266–290

```
268 Объявляет — TSharedPtr<FChaosVDScene> CVDScene = WeakCVDScenePtr.Pin();
269 Если (!CVDScene || !OutMetrics)
271   Завершает вызов без значения
274 Объявляет — AChaosVDSolverInfoActor* SolverInfo = CVDScene->GetSolverInfoActor(SolverID);
275 Если (UChaosVDParticleDataComponent* ParticleDataComponent = SolverInfo ? SolverInfo->GetParticleDataComponent() : nullptr)
277   Вызывает ParticleDataComponent->VisitAllParticleInstances([OutMetrics, CVDScene](const TSharedRef<FChaosVDSceneParticle>& InParticleInstance) { if (InParticleInstance->IsActive()) { FParticleMetricEntry Entry; ChaosVDMetrics::CalculateMetrics(InParticleInstance, CVDScene->AsWeak(), Entry); OutMetrics->Add(MakeShared<FParticleMetricEntry>(Entry)); } return true; })
289 Завершает вызов без значения
```

<a id="sym-123124"></a>

## SPerfMetricsViewer::AnalyzeCurrentFrame::__anon34b6ee8d0a02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 278 · function

```
SPerfMetricsViewer::AnalyzeCurrentFrame::__anon34b6ee8d0a02(const TSharedRef<FChaosVDSceneParticle>& InParticleInstance)
```

Лямбда AST · строки 278–286

```
277 Захват лямбды — [OutMetrics, CVDScene]
279 Если (InParticleInstance->IsActive())
281   Объявляет — FParticleMetricEntry Entry;
282   Вызывает ChaosVDMetrics::CalculateMetrics(InParticleInstance, CVDScene->AsWeak(), Entry)
283   Вызывает OutMetrics->Add(MakeShared<FParticleMetricEntry>(Entry))
285 Возвращает true
```

<a id="sym-123125"></a>

## SPerfMetricsViewer::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 292 · function

```
void SPerfMetricsViewer::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

AST · строки 292–306

```
294 Записывает в bAbortPendingAnalysis значение true
296 Вызывает SetTargetSolverID(FTargetSolverEntry())
298 Если (ViewerState)
300   Вызывает ViewerState->SetParticleMetrics(MakeShared<TArray<TSharedPtr<FParticleMetricEntry>>>())
303 Вызывает Metrics->ApplyFiltering()
304 Вызывает Heatmap->RefreshHeatmapView()
305 Вызывает Histogram->UpdateHistogram()
```

<a id="sym-123126"></a>

## SPerfMetricsViewer::GenerateSolverSelectorMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 308 · function

```
TSharedRef<SWidget> SPerfMetricsViewer::GenerateSolverSelectorMenu()
```

AST · строки 308–334

```
310 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
311 Вызывает MenuBuilder.BeginSection("CVDComplexityTargetSelector", LOCTEXT("CVDComplexityTargetSelectorMenu", "Available Solvers"))
313 Если (TSharedPtr<FChaosVDScene> ScenePtr = WeakCVDScene.Pin())
315   Перебор — for (const TPair<int32, AChaosVDSolverInfoActor*>& SolverWithID : ScenePtr->GetSolverInfoActorsMap())
317     Если (AChaosVDSolverInfoActor* SolverInfo = SolverWithID.Value)
319       Объявляет — FTargetSolverEntry SolverEntry;
320       Записывает в SolverEntry.Name значение FText::AsCultureInvariant(SolverInfo->GetSolverName().ToString())
321       Записывает в SolverEntry.ID значение SolverWithID.Key
322       Вызывает MenuBuilder.AddMenuEntry( SolverEntry.Name, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPerfMetricsViewer::SetTargetSolverID, SolverEntry), EUIActionRepeatMode::RepeatDisabled))
332 Вызывает MenuBuilder.EndSection()
333 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-123127"></a>

## SPerfMetricsViewer::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 336 · function

```
TSharedRef<SWidget> SPerfMetricsViewer::GenerateMainToolbarWidget()
```

AST · строки 336–344

```
338 Вызывает RegisterMainToolbarMenu()
339 Объявляет — FToolMenuContext MenuContext;
340 Объявляет — UChaosVDPerfMetricsViewerToolbarMenuContext* CommonContextObject = NewObject<UChaosVDPerfMetricsViewerToolbarMenuContext>();
341 Записывает в CommonContextObject->ViewerInstance значение SharedThis(this)
342 Вызывает MenuContext.AddObject(CommonContextObject)
343 Возвращает UToolMenus::Get()->GenerateWidget(ToolBarName, MenuContext)
```

<a id="sym-123128"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 346 · function

```
void SPerfMetricsViewer::RegisterMainToolbarMenu()
```

AST · строки 346–414

```
348 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
350 Объявляет — UToolMenu* ToolBar = ToolMenus->FindMenu(ToolBarName);
351 Если (!ToolBar || !ToolMenus->IsMenuRegistered(ToolBarName))
353   Записывает в ToolBar значение UToolMenus::Get()->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
356 Вызывает ToolBar->Sections.Empty()
358 Объявляет — FToolMenuSection& Section = ToolBar->AddSection(TEXT("ComplexityViewer.Toolbar"));
359 Объявляет — TAttribute<FText> SolverSelectorButtonLabel;
360 Вызывает SolverSelectorButtonLabel.Bind(this, &SPerfMetricsViewer::GetSolverSelectorButtonLabel)
361 Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton("TargetSolverDataSelector", FUIAction(), FOnGetContent::CreateSP(this, &SPerfMetricsViewer::GenerateSolverSelectorMenu), SolverSelectorButtonLabel, LOCTEXT("SolverSelectorButtonToolTip", "Select from which solver we should generate the complexity view.")))
362 Объявляет — FCanExecuteAction CanAnalyze = FCanExecuteAction::CreateSPLambda(this, [this]() { return CurrentTargetSolver.ID != INDEX_NONE && !bProcessingTask; });
367 Объявляет — const FUIAction AnalyzeFrameAction = FUIAction( FExecuteAction::CreateSPLambda(this, [this](){ if (bProcessingTask) { return; } bProcessingTask = true; bAbortPendingAnalysis = false; TWeakPtr<SPerfMetricsViewer> WeakMetricsViewerPtr = SharedThis(this); TWeakPtr<FChaosVDScene> WeakCVDScenePtr = WeakCVDScene; int32 SolverID = CurrentTargetSolver.ID; Async(EAsyncExecution::ThreadPool, [SolverID, WeakMetricsViewerPtr, WeakCVDScenePtr]() { TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> MetricsPtr = MakeShared<TArray<TSharedPtr<FParticleMetricEntry>>>(); SPerfMetricsViewer::AnalyzeCurrentFrame(MetricsPtr, WeakCVDScenePtr, SolverID); AsyncTask(ENamedThreads::GameThread, [WeakMetricsViewerPtr, MetricsPtr]() { if (TSharedPtr<SPerfMetricsViewer> MetricsViewer = WeakMetricsViewerPtr.Pin()) { // If a new recording is being loaded while the old analysis finishes, discard the results. if (!MetricsViewer->bAbortPendingAnalysis) { MetricsViewer->ViewerState->SetParticleMetrics(MetricsPtr); MetricsViewer->Metrics->ApplyFiltering(); MetricsViewer->Heatmap->RefreshHeatmapView(); MetricsViewer->Histogram->UpdateHistogram(); } MetricsViewer->bAbortPendingAnalysis = false; MetricsViewer->bProcessingTask = false; } }); }); }), CanAnalyze, EUIActionRepeatMode::RepeatDisabled);
408 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton("AnalyzeFrameButton", AnalyzeFrameAction, TAttribute<FText>::CreateLambda([this]() { return bProcessingTask ? LOCTEXT("AnalyzeFrameButtonProcessingLabel", "Processing... ") : LOCTEXT("AnalyzeFrameButtonLabel", "Analyze Current Frame"); }), LOCTEXT("AnalyzeFrameButtonToolTip", "Analyzes the current loaded frame and generates a complexity report")))
```

<a id="sym-123129"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0b02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 363 · function

```
SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0b02()
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this]
364 Возвращает CurrentTargetSolver.ID != INDEX_NONE && !bProcessingTask
```

<a id="sym-123130"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 368 · function

```
SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02()
```

Лямбда AST · строки 368–406

```
368 Захват лямбды — [this]
369 Если (bProcessingTask)
371   Завершает вызов без значения
374 Записывает в bProcessingTask значение true
375 Записывает в bAbortPendingAnalysis значение false
377 Объявляет — TWeakPtr<SPerfMetricsViewer> WeakMetricsViewerPtr = SharedThis(this);
378 Объявляет — TWeakPtr<FChaosVDScene> WeakCVDScenePtr = WeakCVDScene;
380 Объявляет — int32 SolverID = CurrentTargetSolver.ID;
382 Вызывает Async(EAsyncExecution::ThreadPool, [SolverID, WeakMetricsViewerPtr, WeakCVDScenePtr]() { TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> MetricsPtr = MakeShared<TArray<TSharedPtr<FParticleMetricEntry>>>(); SPerfMetricsViewer::AnalyzeCurrentFrame(MetricsPtr, WeakCVDScenePtr, SolverID); AsyncTask(ENamedThreads::GameThread, [WeakMetricsViewerPtr, MetricsPtr]() { if (TSharedPtr<SPerfMetricsViewer> MetricsViewer = WeakMetricsViewerPtr.Pin()) { // If a new recording is being loaded while the old analysis finishes, discard the results. if (!MetricsViewer->bAbortPendingAnalysis) { MetricsViewer->ViewerState->SetParticleMetrics(MetricsPtr); MetricsViewer->Metrics->ApplyFiltering(); MetricsViewer->Heatmap->RefreshHeatmapView(); MetricsViewer->Histogram->UpdateHistogram(); } MetricsViewer->bAbortPendingAnalysis = false; MetricsViewer->bProcessingTask = false; } }); })
```

<a id="sym-123131"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02::__anon34b6ee8d0d02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 383 · function

```
SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02::__anon34b6ee8d0d02()
```

Лямбда AST · строки 383–403

```
382 Захват лямбды — [SolverID, WeakMetricsViewerPtr, WeakCVDScenePtr]
384 Объявляет — TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> MetricsPtr = MakeShared<TArray<TSharedPtr<FParticleMetricEntry>>>();
385 Вызывает SPerfMetricsViewer::AnalyzeCurrentFrame(MetricsPtr, WeakCVDScenePtr, SolverID)
387 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakMetricsViewerPtr, MetricsPtr]() { if (TSharedPtr<SPerfMetricsViewer> MetricsViewer = WeakMetricsViewerPtr.Pin()) { // If a new recording is being loaded while the old analysis finishes, discard the results. if (!MetricsViewer->bAbortPendingAnalysis) { MetricsViewer->ViewerState->SetParticleMetrics(MetricsPtr); MetricsViewer->Metrics->ApplyFiltering(); MetricsViewer->Heatmap->RefreshHeatmapView(); MetricsViewer->Histogram->UpdateHistogram(); } MetricsViewer->bAbortPendingAnalysis = false; MetricsViewer->bProcessingTask = false; } })
```

<a id="sym-123132"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02::__anon34b6ee8d0d02::__anon34b6ee8d0e02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 388 · function

```
SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0c02::__anon34b6ee8d0d02::__anon34b6ee8d0e02()
```

Лямбда AST · строки 388–402

```
387 Захват лямбды — [WeakMetricsViewerPtr, MetricsPtr]
389 Если (TSharedPtr<SPerfMetricsViewer> MetricsViewer = WeakMetricsViewerPtr.Pin())
392   Если (!MetricsViewer->bAbortPendingAnalysis)
394     Вызывает MetricsViewer->ViewerState->SetParticleMetrics(MetricsPtr)
395     Вызывает MetricsViewer->Metrics->ApplyFiltering()
396     Вызывает MetricsViewer->Heatmap->RefreshHeatmapView()
397     Вызывает MetricsViewer->Histogram->UpdateHistogram()
399   Записывает в MetricsViewer->bAbortPendingAnalysis значение false
400   Записывает в MetricsViewer->bProcessingTask значение false
```

<a id="sym-123133"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0f02

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 410 · function

```
SPerfMetricsViewer::RegisterMainToolbarMenu::__anon34b6ee8d0f02()
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [this]
411 Возвращает bProcessingTask ? LOCTEXT("AnalyzeFrameButtonProcessingLabel", "Processing... ") : LOCTEXT("AnalyzeFrameButtonLabel", "Analyze Current Frame")
```

<a id="sym-123134"></a>

## SPerfMetricsViewer::GetSolverSelectorButtonLabel

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.cpp, строка 416 · function

```
FText SPerfMetricsViewer::GetSolverSelectorButtonLabel() const
```

AST · строки 416–419

```
418 Возвращает CurrentTargetSolver.ID == INDEX_NONE ? LOCTEXT("SolverSelectorButtonDefaultLabel", "Select a Solver...") : CurrentTargetSolver.Name
```

<a id="sym-123135"></a>

## SPerfMetricsViewer::SLATE_BEGIN_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 22 · function

```
SPerfMetricsViewer::SLATE_BEGIN_ARGS(SPerfMetricsViewer)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-123136"></a>

## SPerfMetricsViewer::SLATE_END_ARGS

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 24 · prototype

```
SPerfMetricsViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-123137"></a>

## SPerfMetricsViewer::AnalyzeCurrentFrame

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 27 · prototype

```
void SPerfMetricsViewer::AnalyzeCurrentFrame(TSharedPtr<TArray<TSharedPtr<FParticleMetricEntry>>> & OutMetrics,TWeakPtr<FChaosVDScene> WeakCVDScenePtr,int32 SolverID)
```

[Разбор связанной реализации](symbols-0124.md#sym-123123)

<a id="sym-123138"></a>

## SPerfMetricsViewer::SetTargetSolverID

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 34 · prototype

```
void SPerfMetricsViewer::SetTargetSolverID(FTargetSolverEntry NewTarget)
```

[Разбор связанной реализации](symbols-0124.md#sym-123122)

<a id="sym-123139"></a>

## SPerfMetricsViewer::HandleRecordingFirstFrameLoaded

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 35 · prototype

```
void SPerfMetricsViewer::HandleRecordingFirstFrameLoaded(TWeakPtr<FChaosVDPlaybackController> InController)
```

[Разбор связанной реализации](symbols-0124.md#sym-123125)

<a id="sym-123140"></a>

## SPerfMetricsViewer::RegisterMainToolbarMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 55 · prototype

```
void SPerfMetricsViewer::RegisterMainToolbarMenu()
```

[Разбор связанной реализации](symbols-0124.md#sym-123128)

<a id="sym-123141"></a>

## SPerfMetricsViewer::GenerateMainToolbarWidget

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 56 · prototype

```
TSharedRef<SWidget> SPerfMetricsViewer::GenerateMainToolbarWidget()
```

[Разбор связанной реализации](symbols-0124.md#sym-123127)

<a id="sym-123142"></a>

## SPerfMetricsViewer::GenerateSolverSelectorMenu

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 57 · prototype

```
TSharedRef<SWidget> SPerfMetricsViewer::GenerateSolverSelectorMenu()
```

[Разбор связанной реализации](symbols-0124.md#sym-123126)

<a id="sym-123143"></a>

## SPerfMetricsViewer::GetSolverSelectorButtonLabel

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Private/PerformanceMetrics/Widgets/SPerfMetricsViewer.h, строка 58 · prototype

```
FText SPerfMetricsViewer::GetSolverSelectorButtonLabel() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123134)

<a id="sym-123144"></a>

## FChaosVDBuiltInExtensionsModule::StartupModule

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Public/ChaosVDBuiltInExtensions.h, строка 14 · prototype

```
void FChaosVDBuiltInExtensionsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0123.md#sym-122686)

<a id="sym-123145"></a>

## FChaosVDBuiltInExtensionsModule::ShutdownModule

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Public/ChaosVDBuiltInExtensions.h, строка 15 · prototype

```
void FChaosVDBuiltInExtensionsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0123.md#sym-122687)

<a id="sym-123146"></a>

## FChaosVDBuiltInExtensionsModule::CreateAndRegisterExtensionInstance

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Public/ChaosVDBuiltInExtensions.h, строка 19 · prototype

```
void FChaosVDBuiltInExtensionsModule::CreateAndRegisterExtensionInstance()
```

[Разбор связанной реализации](symbols-0124.md#sym-123148)

<a id="sym-123147"></a>

## FChaosVDBuiltInExtensionsModule::UnregisterCreatedExtensions

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Public/ChaosVDBuiltInExtensions.h, строка 21 · prototype

```
void FChaosVDBuiltInExtensionsModule::UnregisterCreatedExtensions()
```

[Разбор связанной реализации](symbols-0123.md#sym-122688)

<a id="sym-123148"></a>

## FChaosVDBuiltInExtensionsModule::CreateAndRegisterExtensionInstance

Plugins/ChaosVD/Source/ChaosVDBuiltInExtensions/Public/ChaosVDBuiltInExtensions.h, строка 27 · function

```
void FChaosVDBuiltInExtensionsModule::CreateAndRegisterExtensionInstance()
```

AST · строки 27–32

```
29 Объявляет — TSharedRef<ExtensionType> NewExtension = MakeShared<ExtensionType>();
30 Вызывает FChaosVDExtensionsManager::Get().RegisterExtension(NewExtension)
31 Вызывает AvailableExtensions.Add(NewExtension)
```

<a id="sym-123149"></a>

## FAnimNode_ChooserPlayer::FAnimNode_ChooserPlayer

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 23 · prototype

```
FAnimNode_ChooserPlayer::FAnimNode_ChooserPlayer()
```

[Разбор связанной реализации](symbols-0124.md#sym-123166)

<a id="sym-123150"></a>

## FAnimNode_ChooserPlayer::GetContextData

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 26 · function

```
TConstArrayView<FInstancedStruct> FAnimNode_ChooserPlayer::GetContextData() const
```

AST · строки 26–26

```
26 Возвращает ChooserContextDefinition
```

<a id="sym-123151"></a>

## FAnimNode_ChooserPlayer::Initialize_AnyThread

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 63 · prototype

```
void FAnimNode_ChooserPlayer::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123169)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-123152"></a>

## FAnimNode_ChooserPlayer::Evaluate_AnyThread

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 64 · prototype

```
void FAnimNode_ChooserPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0124.md#sym-123171)

<a id="sym-123153"></a>

## FAnimNode_ChooserPlayer::UpdateAssetPlayer

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 68 · prototype

```
void FAnimNode_ChooserPlayer::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123170)

Комментарий исходника

```
FAnimNode_AssetPlayerBase interface
```

<a id="sym-123154"></a>

## FAnimNode_ChooserPlayer::GetGroupName

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 69 · prototype

```
FName FAnimNode_ChooserPlayer::GetGroupName() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123172)

<a id="sym-123155"></a>

## FAnimNode_ChooserPlayer::GetGroupRole

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 70 · prototype

```
EAnimGroupRole::Type FAnimNode_ChooserPlayer::GetGroupRole() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123173)

<a id="sym-123156"></a>

## FAnimNode_ChooserPlayer::GetGroupMethod

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 71 · prototype

```
EAnimSyncMethod FAnimNode_ChooserPlayer::GetGroupMethod() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123174)

<a id="sym-123157"></a>

## FAnimNode_ChooserPlayer::GetIgnoreForRelevancyTest

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 72 · prototype

```
bool FAnimNode_ChooserPlayer::GetIgnoreForRelevancyTest() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123175)

<a id="sym-123158"></a>

## FAnimNode_ChooserPlayer::IsLooping

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 73 · prototype

```
bool FAnimNode_ChooserPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123179)

<a id="sym-123159"></a>

## FAnimNode_ChooserPlayer::SetGroupName

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 74 · prototype

```
bool FAnimNode_ChooserPlayer::SetGroupName(FName InGroupName)
```

[Разбор связанной реализации](symbols-0124.md#sym-123176)

<a id="sym-123160"></a>

## FAnimNode_ChooserPlayer::SetGroupRole

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 75 · prototype

```
bool FAnimNode_ChooserPlayer::SetGroupRole(EAnimGroupRole::Type InRole)
```

[Разбор связанной реализации](symbols-0124.md#sym-123177)

<a id="sym-123161"></a>

## FAnimNode_ChooserPlayer::SetGroupMethod

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 76 · prototype

```
bool FAnimNode_ChooserPlayer::SetGroupMethod(EAnimSyncMethod InMethod)
```

[Разбор связанной реализации](symbols-0124.md#sym-123178)

<a id="sym-123162"></a>

## FAnimNode_ChooserPlayer::SetIgnoreForRelevancyTest

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 77 · prototype

```
bool FAnimNode_ChooserPlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

[Разбор связанной реализации](symbols-0124.md#sym-123180)

<a id="sym-123163"></a>

## FAnimNode_ChooserPlayer::ChooseAsset

Plugins/Chooser/Source/Chooser/Internal/AnimNode_ChooserPlayer.h, строка 81 · prototype

```
UAnimationAsset * FAnimNode_ChooserPlayer::ChooseAsset(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123167)

<a id="sym-123164"></a>

## GetTypeHash

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 17 · function

```
uint32 GetTypeHash(const FAnimCurveOverride & CurveOverride)
```

AST · строки 17–20

```
19 Возвращает HashCombine(GetTypeHash(CurveOverride.CurveName.ToString()), GetTypeHash(CurveOverride.CurveValue))
```

<a id="sym-123165"></a>

## FAnimCurveOverrideList::ComputeHash

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 22 · function

```
void FAnimCurveOverrideList::ComputeHash()
```

AST · строки 22–32

```
24 Если (Values.Num() == 0)
26   Записывает в Hash значение 0
28 Иначе
30   Записывает в Hash значение GetArrayHash(&Values[0], Values.Num())
```

<a id="sym-123166"></a>

## FAnimNode_ChooserPlayer::FAnimNode_ChooserPlayer

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 34 · function

```
FAnimNode_ChooserPlayer::FAnimNode_ChooserPlayer()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-123167"></a>

## FAnimNode_ChooserPlayer::ChooseAsset

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 38 · function

```
UAnimationAsset * FAnimNode_ChooserPlayer::ChooseAsset(const FAnimationUpdateContext & Context)
```

AST · строки 38–92

```
40 Объявляет — using namespace UE::Anim;
42 Если (Chooser.IsValid())
45   Записывает в Settings значение DefaultSettings
47   Записывает в Settings.PlayingAsset значение GetAnimAsset()
48   Записывает в Settings.PlayingAssetAccumulatedTime значение GetAccumulatedTime()
49   Записывает в Settings.bIsPlayingAssetMirrored значение GetMirror()
50   Записывает в Settings.PlayingAssetBlendParameters значение GetBlendParameters()
51   Записывает в Settings.AnimationUpdateContext значение &Context
53   Объявляет — FChooserEvaluationContext ChooserContext;
54   Вызывает ChooserContext.AddObjectParam(Context.GetAnimInstanceObject())
55   Вызывает ChooserContext.AddStructParam(Settings)
57   Объявляет — const FObjectChooserBase& ChooserBase = Chooser.Get<FObjectChooserBase>();
58   Если (bStartFromMatchingPose)
60     Если (IPoseSearchProvider* PoseSearchProvider = IPoseSearchProvider::Get())
62       Объявляет — TArray<const UObject*, TInlineAllocator<128>> ChosenAssets;
63       Вызывает ChooserBase.ChooseMulti(ChooserContext, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&ChosenAssets](UObject* InResult) { ChosenAssets.Add(InResult); return FObjectChooserBase::EIteratorStatus::Continue; }))
69       Объявляет — IPoseSearchProvider::FSearchPlayingAsset PlayingAsset;
70       Записывает в PlayingAsset.Asset значение GetAnimAsset()
71       Записывает в PlayingAsset.AccumulatedTime значение GetAccumulatedTime()
72       Записывает в PlayingAsset.bMirrored значение GetMirror()
73       Записывает в PlayingAsset.BlendParameters значение GetBlendParameters()
75       Объявляет — const IPoseSearchProvider::FSearchResult SearchResult = PoseSearchProvider->Search(Context, ChosenAssets, PlayingAsset, IPoseSearchProvider::FSearchFutureAsset() );
76       Если (UAnimationAsset* SelectedAnimationAsset = Cast<UAnimationAsset>(SearchResult.SelectedAsset))
78         Если (!SearchResult.bIsFromContinuingPlaying)
80           Записывает в Settings.bForceBlendTo значение true
81           Записывает в Settings.StartTime значение SearchResult.TimeOffsetSeconds
82           Записывает в Settings.bMirror значение SearchResult.bMirrored
84         Возвращает SelectedAnimationAsset
89   Возвращает Cast<UAnimationAsset>(ChooserBase.ChooseObject(ChooserContext))
91 Возвращает nullptr
```

<a id="sym-123168"></a>

## FAnimNode_ChooserPlayer::ChooseAsset::__anonf244dd3f0102

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 64 · function

```
FAnimNode_ChooserPlayer::ChooseAsset::__anonf244dd3f0102(UObject* InResult)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — [&ChosenAssets]
65 Вызывает ChosenAssets.Add(InResult)
66 Возвращает FObjectChooserBase::EIteratorStatus::Continue
```

<a id="sym-123169"></a>

## FAnimNode_ChooserPlayer::Initialize_AnyThread

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 94 · function

```
void FAnimNode_ChooserPlayer::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 94–108

```
96 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
97 Вызывает FAnimNode_BlendStack_Standalone::Initialize_AnyThread(Context)
99 Если (!bInitialized)
101   Если (FObjectChooserBase* ObjectChooser = Chooser.GetMutablePtr<FObjectChooserBase>())
103     Вызывает ObjectChooser->Compile(this,false)
106   Записывает в bInitialized значение true
```

<a id="sym-123170"></a>

## FAnimNode_ChooserPlayer::UpdateAssetPlayer

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 111 · function

```
void FAnimNode_ChooserPlayer::UpdateAssetPlayer(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 111–222

```
113 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(UpdateAassetPlayer)
114 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
116 Если (!Chooser.IsValid())
119   Завершает вызов без значения
122 Объявляет — const bool bJustBecameRelevant = !UpdateCounter.WasSynchronizedCounter(Context.AnimInstanceProxy->GetUpdateCounter());
123 Вызывает UpdateCounter.SynchronizeWith(Context.AnimInstanceProxy->GetUpdateCounter())
125 Если (CurrentAsset != nullptr && AnimPlayers.IsEmpty())
128   Если (EvaluationFrequency != EChooserEvaluationFrequency::OnInitialUpdate)
131     Записывает в CurrentAsset значение nullptr
136 Объявляет — UAnimationAsset* NewAsset = CurrentAsset;
138 Если (EvaluationFrequency == EChooserEvaluationFrequency::OnUpdate || CurrentAsset == nullptr)
140   Записывает в NewAsset значение ChooseAsset(Context)
142 Иначе
142   Если (EvaluationFrequency == EChooserEvaluationFrequency::OnLoop)
144     Если (!AnimPlayers.IsEmpty())
146       Объявляет — FBlendStackAnimPlayer& Player = AnimPlayers[0];
147       Если (Player.GetPlayRate() * Context.GetDeltaTime() + Player.GetAccumulatedTime() > CurrentAsset->GetPlayLength())
149         Записывает в NewAsset значение ChooseAsset(Context)
153   Иначе
153     Если (EvaluationFrequency == EChooserEvaluationFrequency::OnBecomeRelevant && bJustBecameRelevant)
155       Записывает в NewAsset значение ChooseAsset(Context)
165 Если (Settings.bForceBlendTo || bJustBecameRelevant || NewAsset != CurrentAsset || AnimPlayers.IsEmpty() || CurrentMirror != Settings.bMirror || (!FMath::IsNearlyEqual(CurrentStartTime, Settings.StartTime, Settings.MinDeltaTimeToForceBlendTo) && Settings.PlaybackRate == 0.0f) || CurrentCurveOverridesHash != Settings.CurveOverrides.Hash)
170   Записывает в Settings.bForceBlendTo значение false
171   Записывает в CurrentCurveOverridesHash значение Settings.CurveOverrides.Hash
172   Записывает в CurrentMirror значение Settings.bMirror
174   Объявляет — float BlendTime = bJustBecameRelevant ? 0 : Settings.BlendTime;
176   Объявляет — bool bLoop = Settings.bForceLooping;
177   Если (!bLoop)
179     Если (const UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(NewAsset))
181       Записывает в bLoop значение Sequence->bLoop
183     Иначе
183       Если (const UBlendSpace* BlendSpace = Cast<UBlendSpace>(NewAsset))
185         Записывает в bLoop значение BlendSpace->bLoop
189   Вызывает FAnimNode_BlendStack_Standalone::BlendTo(Context, NewAsset, Settings.StartTime, bLoop, Settings.bMirror, MirrorDataTable, Settings.BlendTime, Settings.BlendProfile, Settings.BlendOption, Settings.bUseInertialBlend, NAME_None, FVector::Zero(), Settings.PlaybackRate, 0.f, GetGroupName(), GetGroupRole(), GetGroupMethod())
194   Если (!Settings.CurveOverrides.Values.IsEmpty())
196     Объявляет — TBaseBlendedCurve<FDefaultAllocator, UE::Anim::FCurveElement>& OverrideCurve = AnimPlayers[0].OverrideCurve;
197     Вызывает OverrideCurve.Reserve(Settings.CurveOverrides.Values.Num())
198     Перебор — for (const FAnimCurveOverride& CurveOverride : Settings.CurveOverrides.Values)
200       Вызывает OverrideCurve.Add(CurveOverride.CurveName, CurveOverride.CurveValue)
204   Записывает в CurrentAsset значение NewAsset
205   Записывает в CurrentStartTime значение Settings.StartTime
209 Объявляет — const FVector BlendParameters(BlendSpaceX, BlendSpaceY, 0);
210 Объявляет — const EBlendStack_BlendspaceUpdateMode BlendspaceUpdateMode = bUpdateAllActiveBlendSpaces ? EBlendStack_BlendspaceUpdateMode::UpdateAll : EBlendStack_BlendspaceUpdateMode::UpdateActiveOnly;
214 Вызывает UpdateBlendspaceParameters(BlendspaceUpdateMode, BlendParameters)
216 Вызывает FAnimNode_BlendStack_Standalone::UpdateAssetPlayer(Context)
218 Объявляет — FString Name;
219 Вызывает Chooser.Get<FObjectChooserBase>().GetDebugName(Name)
221 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("Name"), ToCStr(Name))
```

<a id="sym-123171"></a>

## FAnimNode_ChooserPlayer::Evaluate_AnyThread

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 224 · function

```
void FAnimNode_ChooserPlayer::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 224–230

```
226 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
227 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER_VERBOSE(MotionMatching, !IsInGameThread())
229 Вызывает FAnimNode_BlendStack_Standalone::Evaluate_AnyThread(Output)
```

<a id="sym-123172"></a>

## FAnimNode_ChooserPlayer::GetGroupName

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 232 · function

```
FName FAnimNode_ChooserPlayer::GetGroupName() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами FName, GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает GET_ANIM_NODE_DATA(FName, GroupName)
```

<a id="sym-123173"></a>

## FAnimNode_ChooserPlayer::GetGroupRole

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 237 · function

```
EAnimGroupRole::Type FAnimNode_ChooserPlayer::GetGroupRole() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами TEnumAsByte<EAnimGroupRole::Type>, GroupRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает GET_ANIM_NODE_DATA(TEnumAsByte<EAnimGroupRole::Type>, GroupRole)
```

<a id="sym-123174"></a>

## FAnimNode_ChooserPlayer::GetGroupMethod

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 242 · function

```
EAnimSyncMethod FAnimNode_ChooserPlayer::GetGroupMethod() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами EAnimSyncMethod, Method. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает GET_ANIM_NODE_DATA(EAnimSyncMethod, Method)
```

<a id="sym-123175"></a>

## FAnimNode_ChooserPlayer::GetIgnoreForRelevancyTest

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 247 · function

```
bool FAnimNode_ChooserPlayer::GetIgnoreForRelevancyTest() const
```

Возвращает результат GET_ANIM_NODE_DATA с аргументами bool, bIgnoreForRelevancyTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 247–250

```
249 Возвращает GET_ANIM_NODE_DATA(bool, bIgnoreForRelevancyTest)
```

<a id="sym-123176"></a>

## FAnimNode_ChooserPlayer::SetGroupName

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 252 · function

```
bool FAnimNode_ChooserPlayer::SetGroupName(FName InGroupName)
```

AST · строки 252–265

```
254 Ветка препроцессора — #if WITH_EDITORONLY_DATA
255   Записывает в GroupName значение InGroupName
258 Если (FName* GroupNamePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(FName, GroupName))
260   Записывает в *GroupNamePtr значение InGroupName
261   Возвращает true
264 Возвращает false
```

<a id="sym-123177"></a>

## FAnimNode_ChooserPlayer::SetGroupRole

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 267 · function

```
bool FAnimNode_ChooserPlayer::SetGroupRole(EAnimGroupRole::Type InRole)
```

AST · строки 267–280

```
269 Ветка препроцессора — #if WITH_EDITORONLY_DATA
270   Записывает в GroupRole значение InRole
273 Если (TEnumAsByte<EAnimGroupRole::Type>* GroupRolePtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(TEnumAsByte<EAnimGroupRole::Type>, GroupRole))
275   Записывает в *GroupRolePtr значение InRole
276   Возвращает true
279 Возвращает false
```

<a id="sym-123178"></a>

## FAnimNode_ChooserPlayer::SetGroupMethod

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 282 · function

```
bool FAnimNode_ChooserPlayer::SetGroupMethod(EAnimSyncMethod InMethod)
```

AST · строки 282–295

```
284 Ветка препроцессора — #if WITH_EDITORONLY_DATA
285   Записывает в Method значение InMethod
288 Если (EAnimSyncMethod* MethodPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(EAnimSyncMethod, Method))
290   Записывает в *MethodPtr значение InMethod
291   Возвращает true
294 Возвращает false
```

<a id="sym-123179"></a>

## FAnimNode_ChooserPlayer::IsLooping

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 297 · function

```
bool FAnimNode_ChooserPlayer::IsLooping() const
```

AST · строки 297–304

```
299 Если (!AnimPlayers.IsEmpty())
301   Возвращает AnimPlayers[0].IsLooping()
303 Возвращает false
```

<a id="sym-123180"></a>

## FAnimNode_ChooserPlayer::SetIgnoreForRelevancyTest

Plugins/Chooser/Source/Chooser/Private/AnimNode_ChooserPlayer.cpp, строка 307 · function

```
bool FAnimNode_ChooserPlayer::SetIgnoreForRelevancyTest(bool bInIgnoreForRelevancyTest)
```

AST с фрагментами · строки 307–320

```
309 Ветка препроцессора — #if WITH_EDITORONLY_DATA
310   Записывает в bIgnoreForRelevancyTest значение bInIgnoreForRelevancyTest
313 Если (bool* bIgnoreForRelevancyTestPtr = GET_INSTANCE_ANIM_NODE_DATA_PTR(bool, bIgnoreForRelevancyTest))
315   Записывает в *bIgnoreForRelevancyTestPtr значение bInIgnoreForRelevancyTest
316   Возвращает true
319 Возвращает false
```

<a id="sym-123181"></a>

## FBoolContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 14 · function

```
bool FBoolContextProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

Возвращает результат Binding.GetValue с аргументами Context, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Binding.GetValue(Context, OutResult)
```

<a id="sym-123182"></a>

## FBoolContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 19 · function

```
bool FBoolContextProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

Возвращает результат Binding.SetValue с аргументами Context, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Binding.SetValue(Context, InValue)
```

<a id="sym-123183"></a>

## FBoolColumn::FBoolColumn

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 24 · function

```
FBoolColumn::FBoolColumn()
```

AST · строки 24–27

```
26 Вызывает InputValue.InitializeAs(FBoolContextProperty::StaticStruct())
```

<a id="sym-123184"></a>

## FBoolColumn::Filter

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 29 · function

```
void FBoolColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 29–61

```
31 Объявляет — bool Result = false;
32 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterBoolBase>().GetValue(Context, Result))
35   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result)
37   Ветка препроцессора — #if WITH_EDITOR
38     Если (Context.DebuggingInfo.bCurrentDebugTarget)
40       Записывает в TestValue значение Result
44   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
46     Если (RowValuesWithAny.IsValidIndex(IndexData.Index))
49       Если (RowValuesWithAny[IndexData.Index] == EBoolColumnCellValue::MatchAny || Result == static_cast<bool>(RowValuesWithAny[IndexData.Index]))
51         Вызывает IndexListOut.Push(IndexData)
56 Иначе
59   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123185"></a>

## FBoolColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 64 · function

```
void FBoolColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 64–73

```
66 Объявляет — FText DisplayName;
67 Вызывает InputValue.Get<FChooserParameterBoolBase>().GetDisplayName(DisplayName)
68 Объявляет — FName PropertyName("RowData",ColumnIndex);
69 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Enum, StaticEnum<EBoolColumnCellValue>());
70 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
71 Вызывает PropertyBag.AddProperties({PropertyDesc})
72 Вызывает PropertyBag.SetValueEnum(PropertyName, RowValuesWithAny[RowIndex])
```

<a id="sym-123186"></a>

## FBoolColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/BoolColumn.cpp, строка 75 · function

```
void FBoolColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 75–84

```
77 Объявляет — FName PropertyName("RowData", ColumnIndex);
79 Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = PropertyBag.GetValueEnum(PropertyName, StaticEnum<EBoolColumnCellValue>());
80 Если (uint8* Value = Result.TryGetValue())
82   Записывает в RowValuesWithAny[RowIndex] значение static_cast<EBoolColumnCellValue>(*Value)
```

<a id="sym-123187"></a>

## DEFINE_LOG_CATEGORY

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogChooser) const
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-123188"></a>

## UChooserTable::UChooserTable

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 29 · function

```
UChooserTable::UChooserTable(const FObjectInitializer & Initializer)
```

AST · строки 29–33

```
30 Инициализирует — :Super(Initializer)
31 Пустое тело функции.
```

<a id="sym-123189"></a>

## UChooserTable::PostLoad

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 35 · function

```
void UChooserTable::PostLoad()
```

AST · строки 35–104

```
37 Вызывает Super::PostLoad()
39 Перебор — for (FInstancedStruct& ColumnData : ColumnsStructs)
41   Если (ColumnData.IsValid())
43     Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
44     Вызывает Column.PostLoad()
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Записывает в CachedPreviousOutputObjectType значение OutputObjectType
50   Записывает в CachedPreviousResultType значение ResultType
52   Если (Version < 1)
54     Если (ParentTable)
56       Записывает в RootChooser значение ParentTable
57       Записывает в ParentTable значение nullptr
59       Вызывает SetFlags(RF_Transactional)
62       Если (GetOuter() == GetPackage())
64         Вызывает Rename(nullptr, RootChooser)
68     Если (RootChooser == nullptr && NestedChoosers.IsEmpty() && NestedObjects.IsEmpty())
71       Объявляет — TArray<UObject*> ChildObjects;
72       Вызывает GetObjectsWithOuter(GetPackage(), ChildObjects, EGetObjectsFlags::IncludeNestedObjects)
73       Перебор — for (UObject* ChildObject : ChildObjects)
75         Если (UChooserTable* Chooser = Cast<UChooserTable>(ChildObject))
77           Если (Chooser != this)
79             Вызывает NestedChoosers.Add(Chooser)
84     Записывает в Version значение 1
87   Если (Version < 2 && NestedObjects.IsEmpty())
89     Перебор — for(UChooserTable* NestedChooser : NestedChoosers)
91       Вызывает NestedObjects.Add(NestedChooser)
93     Записывает в Version значение 2
96   Если (Version < 3)
98     Вызывает NestedChoosers.Reset()
99     Записывает в Version значение 3
103 Вызывает Compile()
```

<a id="sym-123190"></a>

## UChooserTable::BeginDestroy

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 106 · function

```
void UChooserTable::BeginDestroy()
```

AST · строки 106–117

```
108 Вызывает ColumnsStructs.Empty()
109 Ветка препроцессора — #if WITH_EDITORONLY_DATA
110   Вызывает ResultsStructs.Empty()
112   Вызывает NestedChoosers.Empty()
113   Вызывает NestedObjects.Empty()
115 Вызывает CookedResults.Empty()
116 Вызывает Super::BeginDestroy()
```

<a id="sym-123191"></a>

## UChooserTable::GetAssetRegistryTags

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 121 · function

```
void UChooserTable::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 121–126

```
123 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
124 Вызывает Super::GetAssetRegistryTags(OutTags)
125 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-123192"></a>

## UChooserTable::GetAssetRegistryTags

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 128 · function

```
void UChooserTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 128–148

```
130 Вызывает Super::GetAssetRegistryTags(Context)
133 Объявляет — TStringBuilder<256> PropertyNamesBuilder;
134 Вызывает PropertyNamesBuilder.Append(PropertyTagDelimiter)
136 Перебор — for(const FInstancedStruct& Column : ColumnsStructs)
138   Если (const FChooserColumnBase* ColumnBase = Column.GetPtr<FChooserColumnBase>())
140     Если (FChooserParameterBase* Parameter = const_cast<FChooserColumnBase*>(ColumnBase)->GetInputValue())
142       Вызывает Parameter->AddSearchNames(PropertyNamesBuilder)
147 Вызывает Context.AddTag(FAssetRegistryTag(PropertyNamesTag, PropertyNamesBuilder.ToString(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-123193"></a>

## UChooserTable::AddCompileDependency

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 150 · function

```
void UChooserTable::AddCompileDependency(const UStruct * InStructType)
```

AST · строки 150–169

```
152 Объявляет — UStruct* StructType = const_cast<UStruct*>(InStructType);
153 Если (!CompileDependencies.Contains(StructType))
155   Если (UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(StructType))
157     Вызывает UserDefinedStruct->ChangedEvent.AddUObject(this, &UChooserTable::OnDependentStructChanged)
158     Вызывает CompileDependencies.Add(StructType)
160   Иначе
160     Если (UClass* Class = Cast<UClass>(StructType))
162       Если (UBlueprint* Blueprint = Cast<UBlueprint>(Class->ClassGeneratedBy))
164         Вызывает Blueprint->OnCompiled().AddUObject(this, &UChooserTable::OnDependencyCompiled)
165         Вызывает CompileDependencies.Add(StructType)
```

<a id="sym-123194"></a>

## UChooserTable::Compile

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 173 · function

```
void UChooserTable::Compile(bool bForce)
```

AST · строки 173–208

```
175 Объявляет — IHasContextClass* ContextOwner = GetRootChooser();
177 Перебор — for (FInstancedStruct& ColumnData : ColumnsStructs)
179   Если (ColumnData.IsValid())
181     Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
182     Вызывает Column.Compile(ContextOwner, bForce)
186 Ветка препроцессора — #if WITH_EDITORONLY_DATA
187   Перебор — for(FInstancedStruct& ResultData : ResultsStructs)
189     Если (ResultData.IsValid())
191       Объявляет — FObjectChooserBase& Result = ResultData.GetMutable<FObjectChooserBase>();
192       Вызывает Result.Compile(ContextOwner, bForce)
197 Если (IsCookedData())
199   Перебор — for(FInstancedStruct& ResultData : CookedResults)
201     Если (ResultData.IsValid())
203       Объявляет — FObjectChooserBase& Result = ResultData.GetMutable<FObjectChooserBase>();
204       Вызывает Result.Compile(ContextOwner, bForce)
```

<a id="sym-123195"></a>

## UChooserTable::Serialize

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 210 · function

```
void UChooserTable::Serialize(FArchive & Ar)
```

AST · строки 210–268

```
212 Ветка препроцессора — #if WITH_EDITORONLY_DATA
213   Если (Ar.IsSaving())
215     Вызывает PopulateCookedData(Ar.IsCooking())
219 Вызывает Super::Serialize(Ar)
221 Ветка препроцессора — #if WITH_EDITORONLY_DATA
222   Если (Ar.IsLoading())
226     Если (ContextObjectType_DEPRECATED)
228       Вызывает ContextData.SetNum(1)
229       Вызывает ContextData[0].InitializeAs<FContextObjectTypeClass>()
230       Объявляет — FContextObjectTypeClass& Context = ContextData[0].GetMutable<FContextObjectTypeClass>();
231       Записывает в Context.Class значение ContextObjectType_DEPRECATED
232       Записывает в Context.Direction значение EContextObjectDirection::ReadWrite
233       Записывает в ContextObjectType_DEPRECATED значение nullptr
236     Если (Results_DEPRECATED.Num() > 0 || Columns_DEPRECATED.Num() > 0)
238       Вызывает ResultsStructs.Reserve(Results_DEPRECATED.Num())
239       Вызывает ColumnsStructs.Reserve(Columns_DEPRECATED.Num())
241       Перебор — for (TScriptInterface<IObjectChooser>& Result : Results_DEPRECATED)
243         Вызывает ResultsStructs.SetNum(ResultsStructs.Num() + 1)
244         Объявляет — IObjectChooser* ResultInterface = Result.GetInterface();
245         Если (ResultInterface)
247           Вызывает ResultInterface->ConvertToInstancedStruct(ResultsStructs.Last())
251       Перебор — for (TScriptInterface<IChooserColumn>& Column : Columns_DEPRECATED)
253         Вызывает ColumnsStructs.SetNum(ColumnsStructs.Num() + 1)
254         Объявляет — IChooserColumn* ColumnInterface = Column.GetInterface();
255         Если (ColumnInterface)
257           Вызывает ColumnInterface->ConvertToInstancedStruct(ColumnsStructs.Last())
261       Вызывает Results_DEPRECATED.SetNum(0)
262       Вызывает Columns_DEPRECATED.SetNum(0)
265     Записывает в bIsCookedPackage значение Ar.IsLoadingFromCookedPackage()
```

<a id="sym-123196"></a>

## UChooserTable::RemoveDisabledData

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 271 · function

```
void UChooserTable::RemoveDisabledData()
```

AST · строки 271–300

```
274 Вызывает ColumnsStructs.RemoveAll([](const FInstancedStruct& ColumnStruct) { return !ColumnStruct.IsValid() || ColumnStruct.Get<FChooserColumnBase>().bDisabled; })
280 Объявляет — TArray<int> RowsToDelete;
281 Объявляет — const int NumResults = ResultsStructs.Num();
282 Цикл — for (int ResultIndex = NumResults - 1; ResultIndex>=0; ResultIndex--)
284   Если (IsRowDisabled(ResultIndex))
286     Вызывает RowsToDelete.Add(ResultIndex)
290 Вызывает DisabledRows.SetNum(0)
292 Перебор — for (uint32 Index : RowsToDelete)
294   Вызывает ResultsStructs.RemoveAt(Index)
296 Перебор — for(FInstancedStruct& Column : ColumnsStructs)
298   Вызывает Column.GetMutable<FChooserColumnBase>().DeleteRows(RowsToDelete)
```

<a id="sym-123197"></a>

## UChooserTable::RemoveDisabledData::__anona0ef08480102

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 275 · function

```
UChooserTable::RemoveDisabledData::__anona0ef08480102(const FInstancedStruct& ColumnStruct)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — []
276 Возвращает !ColumnStruct.IsValid() || ColumnStruct.Get<FChooserColumnBase>().bDisabled
```

<a id="sym-123198"></a>

## UChooserTable::PopulateCookedData

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 302 · function

```
void UChooserTable::PopulateCookedData(bool bCooking)
```

AST · строки 302–324

```
304 Если (bCooking)
306   Вызывает RemoveDisabledData()
309   Записывает в CookedResults значение ResultsStructs
311 Иначе
315   Вызывает CookedResults.Empty()
316   Цикл — for (int32 ResultIndex = 0; ResultIndex < ResultsStructs.Num(); ++ResultIndex)
318     Если (!IsRowDisabled(ResultIndex))
320       Вызывает CookedResults.Add(ResultsStructs[ResultIndex])
```

<a id="sym-123199"></a>

## ReplaceReferencesInTable

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 328 · function

```
void ReplaceReferencesInTable(UChooserTable * ChooserToReplace,UChooserTable * ReplaceWith,UChooserTable * Table)
```

AST · строки 328–391

```
330 Вызывает Table->Modify()
332 Перебор — for(FInstancedStruct& ResultData : Table->ResultsStructs)
334   Если (FNestedChooser* NestedChooserResult = ResultData.GetMutablePtr<FNestedChooser>())
336     Если (NestedChooserResult->Chooser == ChooserToReplace)
338       Записывает в NestedChooserResult->Chooser значение ReplaceWith
342   Если (FNestedChooser* NestedChooserFallback = Table->FallbackResult.GetMutablePtr<FNestedChooser>())
344     Если (NestedChooserFallback->Chooser == ChooserToReplace)
346       Записывает в NestedChooserFallback->Chooser значение ReplaceWith
351 Перебор — for (FInstancedStruct& ColumnData : Table->ColumnsStructs)
353   Если (FOutputObjectColumn* OutputObjectColumn = ColumnData.GetMutablePtr<FOutputObjectColumn>())
355     Перебор — for(FChooserOutputObjectRowData& RowData : OutputObjectColumn->RowValues)
357       Если (FNestedChooser* NestedChooserResult = RowData.Value.GetMutablePtr<FNestedChooser>())
359         Если (NestedChooserResult->Chooser == ChooserToReplace)
361           Записывает в NestedChooserResult->Chooser значение ReplaceWith
366     Если (FNestedChooser* NestedChooserFallback = OutputObjectColumn->FallbackValue.Value.GetMutablePtr<FNestedChooser>())
368       Если (NestedChooserFallback->Chooser == ChooserToReplace)
370         Записывает в NestedChooserFallback->Chooser значение ReplaceWith
374     Если (FNestedChooser* NestedChooserDefault = OutputObjectColumn->DefaultRowValue.Value.GetMutablePtr<FNestedChooser>())
376       Если (NestedChooserDefault->Chooser == ChooserToReplace)
378         Записывает в NestedChooserDefault->Chooser значение ReplaceWith
384 Перебор — for (FInstancedStruct& ColumnData : Table->ColumnsStructs)
386   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
387   Вызывает Column.ReplaceReferences(ChooserToReplace, ReplaceWith)
390 Вызывает Table->PostEditChange()
```

<a id="sym-123200"></a>

## ReplaceReferences

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 393 · function

```
void ReplaceReferences(UChooserTable * ChooserToReplace,UChooserTable * ReplaceWith,UChooserTable * RootTable)
```

AST · строки 393–410

```
395 Вызывает ReplaceReferencesInTable(ChooserToReplace, ReplaceWith, RootTable)
397 Перебор — for(UObject* NestedObject : RootTable->NestedObjects)
399   Если (UChooserTable* NestedChooser = Cast<UChooserTable>(NestedObject))
401     Вызывает ReplaceReferencesInTable(ChooserToReplace, ReplaceWith, NestedChooser)
404     Если (NestedChooser->GetOuter() == ChooserToReplace)
406       Вызывает NestedChooser->Rename(nullptr, RootTable)
```

<a id="sym-123201"></a>

## UChooserTable::DeleteNestedChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 412 · function

```
void UChooserTable::DeleteNestedChooser(UChooserTable * ChooserToDelete)
```

AST · строки 412–420

```
414 Объявляет — static FName DeletedChooserName = "DeletedNestedChooser";
415 Вызывает DeletedChooserName.SetNumber(DeletedChooserName.GetNumber() + 1)
416 Вызывает ChooserToDelete->Rename(*DeletedChooserName.ToString())
417 Вызывает Modify(true)
418 Вызывает RemoveNestedChooser(ChooserToDelete)
419 Вызывает ReplaceReferences(ChooserToDelete, nullptr, this)
```

<a id="sym-123202"></a>

## RemoveReferencesFromColumns

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 422 · function

```
void RemoveReferencesFromColumns(UObject * ObjectToDelete,UChooserTable * ChooserTable)
```

AST · строки 422–441

```
424 Перебор — for (FInstancedStruct& ColumnData : ChooserTable->ColumnsStructs)
426   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
427   Вызывает Column.ReplaceReferences(ObjectToDelete, nullptr)
430 Перебор — for (UObject* NestedObject : ChooserTable->NestedObjects)
432   Если (UChooserTable* NestedChooser = Cast<UChooserTable>(NestedObject))
434     Перебор — for (FInstancedStruct& ColumnData : NestedChooser->ColumnsStructs)
436       Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
437       Вызывает Column.ReplaceReferences(ObjectToDelete, nullptr)
```

<a id="sym-123203"></a>

## UChooserTable::DeleteNestedObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 443 · function

```
void UChooserTable::DeleteNestedObject(UObject * ObjectToDelete)
```

AST · строки 443–452

```
445 Объявляет — static FName DeletedObjectName = "DeletedNestedObject";
446 Вызывает DeletedObjectName.SetNumber(DeletedObjectName.GetNumber() + 1)
447 Вызывает ObjectToDelete->Rename(*DeletedObjectName.ToString())
448 Вызывает Modify(true)
449 Вызывает RemoveNestedObject(ObjectToDelete)
450 Вызывает RemoveReferencesFromColumns(ObjectToDelete, this)
451 Вызывает PostEditChange()
```

<a id="sym-123204"></a>

## UChooserTable::IsDataValid

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 458 · function

```
EDataValidationResult UChooserTable::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 458–464

```
461 Вызывает const_cast<UChooserTable*>(this)->Compile(true)
463 Возвращает Super::IsDataValid(Context)
```

<a id="sym-123205"></a>

## UChooserTable::PostEditUndo

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 466 · function

```
void UChooserTable::PostEditUndo()
```

AST · строки 466–477

```
468 Вызывает UObject::PostEditUndo()
470 Если (CachedPreviousOutputObjectType != OutputObjectType || CachedPreviousResultType != ResultType)
472   Вызывает OnOutputObjectTypeChanged.Broadcast(OutputObjectType)
473   Записывает в CachedPreviousOutputObjectType значение OutputObjectType
474   Записывает в CachedPreviousResultType значение ResultType
476 Вызывает OnContextClassChanged.Broadcast()
```

<a id="sym-123206"></a>

## UChooserTable::PostEditChangeProperty

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 479 · function

```
void UChooserTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 479–513

```
481 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
483 Если (PropertyChangedEvent.Property)
485   Объявляет — static FName OutputObjectTypeName = "OutputObjectType";
486   Объявляет — static FName ResultTypeName = "ResultType";
487   Если (PropertyChangedEvent.Property->GetName() == OutputObjectTypeName)
489     Если (CachedPreviousOutputObjectType != OutputObjectType)
491       Вызывает OnOutputObjectTypeChanged.Broadcast(OutputObjectType)
492       Записывает в CachedPreviousOutputObjectType значение OutputObjectType
495   Иначе
495     Если (PropertyChangedEvent.Property->GetName() == ResultTypeName)
497       Если (CachedPreviousResultType != ResultType)
499         Вызывает OnOutputObjectTypeChanged.Broadcast(OutputObjectType)
500         Записывает в CachedPreviousResultType значение ResultType
503     Иначе
505       Вызывает OnContextClassChanged.Broadcast()
508 Иначе
510   Вызывает OnOutputObjectTypeChanged.Broadcast(OutputObjectType)
511   Вызывает OnContextClassChanged.Broadcast()
```

<a id="sym-123207"></a>

## UChooserTable::AddRecentContextObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 515 · function

```
void UChooserTable::AddRecentContextObject(const FString & ObjectName) const
```

AST · строки 515–519

```
517 Объявляет — FScopeLock Lock(&DebugLock);
518 Вызывает RecentContextObjects.AddUnique(ObjectName)
```

<a id="sym-123208"></a>

## UChooserTable::IterateRecentContextObjects

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 521 · function

```
void UChooserTable::IterateRecentContextObjects(TFunction<void (const FString &)> Callback) const
```

AST · строки 521–529

```
523 Объявляет — FScopeLock Lock(&DebugLock);
524 Вызывает RecentContextObjects.StableSort()
525 Перебор — for (const FString& ObjectName : RecentContextObjects)
527   Вызывает Callback(ObjectName)
```

<a id="sym-123209"></a>

## UChooserTable::UpdateDebugging

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 531 · function

```
void UChooserTable::UpdateDebugging(FChooserEvaluationContext & Context) const
```

AST · строки 531–575

```
533 Объявляет — const UChooserTable* RootTable = GetRootChooser();
535 Перебор — for (const FStructView& Param : Context.Params)
537   Если (const FChooserEvaluationInputObject* ObjectParam = Param.GetPtr<const FChooserEvaluationInputObject>())
539     Если (UObject* ContextObject = ObjectParam->Object)
541       Объявляет — FString DebugName = ContextObject->GetName();
542       Если (UObject* Outer = ContextObject->GetTypedOuter(AActor::StaticClass()))
544         Обновляет DebugName операцией += с " in " + Outer->GetName()
547       Если (UWorld* World = ContextObject->GetWorld())
549         Если (World->IsPreviewWorld())
551           Обновляет DebugName операцией += с " (Preview)"
553         Иначе
553           Если (World->GetNetMode() == ENetMode::NM_DedicatedServer)
555             Обновляет DebugName операцией += с " (Server)"
557           Иначе
557             Если (World->GetNetMode() == ENetMode::NM_Client)
559               Обновляет DebugName операцией += с FString(" (Client ") + FString::FromInt(World->GetOutermost()->GetPIEInstanceID()) + ")"
563       Вызывает AddRecentContextObject(DebugName)
565       Если (DebugName == RootTable->GetDebugTargetName())
567         Записывает в bDebugTestValuesValid значение true
568         Записывает в Context.DebuggingInfo.bCurrentDebugTarget значение true
569         Завершает вызов без значения
574 Записывает в Context.DebuggingInfo.bCurrentDebugTarget значение false
```

<a id="sym-123210"></a>

## UChooserTable::ResultAssetFilter

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 579 · function

```
bool UChooserTable::ResultAssetFilter(const FAssetData & AssetData)
```

AST · строки 579–582

```
581 Возвращает !AssetData.IsInstanceOf(OutputObjectType)
```

<a id="sym-123211"></a>

## UChooserTable::EvaluateChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 584 · function

```
FObjectChooserBase::EIteratorStatus UChooserTable::EvaluateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

AST · строки 584–590

```
586 Возвращает EvaluateChooser(Context, Chooser, FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback::CreateLambda([Callback](const TSoftObjectPtr<UObject>& ObjectPtr) { return Callback.Execute(ObjectPtr.Get()); }))
```

<a id="sym-123212"></a>

## UChooserTable::EvaluateChooser::__anona0ef08480202

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 587 · function

```
UChooserTable::EvaluateChooser::__anona0ef08480202(const TSoftObjectPtr<UObject>& ObjectPtr)
```

Лямбда AST · строки 587–589

```
586 Захват лямбды — [Callback]
588 Возвращает Callback.Execute(ObjectPtr.Get())
```

<a id="sym-123213"></a>

## UChooserTable::EvaluateChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 592 · function

```
FObjectChooserBase::EIteratorStatus UChooserTable::EvaluateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback Callback)
```

AST · строки 592–825

```
595 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EvaluateChooser)
597 Если (Chooser == nullptr)
599   Возвращает FObjectChooserBase::EIteratorStatus::Failed
602 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Chooser->GetName())
604 Вызывает VALIDATE_CHOOSER_CONTEXT(Chooser, Chooser->ContextData, Context)
606 Ветка препроцессора — #if WITH_EDITOR
608   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EvaluateChooser_Debugging)
609   Вызывает Chooser->UpdateDebugging(Context)
613 Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
614   Записывает в Context.DebuggingInfo.CurrentChooser значение Chooser
617 Объявляет — const TArray<FInstancedStruct>* ResultsArray = &Chooser->CookedResults;
619 Ветка препроцессора — #if WITH_EDITORONLY_DATA
620   Если (!Chooser->IsCookedData())
622     Записывает в ResultsArray значение &Chooser->ResultsStructs
627 Объявляет — uint32 Count = ResultsArray->Num();
628 Объявляет — uint32 BufferSize = Count * sizeof(FChooserIndexArray::FIndexData);
630 Объявляет — FChooserIndexArray Indices1(static_cast<FChooserIndexArray::FIndexData*>(FMemory_Alloca(BufferSize)), Count);
631 Объявляет — FChooserIndexArray Indices2(static_cast<FChooserIndexArray::FIndexData*>(FMemory_Alloca(BufferSize)), Count);
633 Цикл — for(uint32 i=0;i<Count;i++)
635   Если (!Chooser->IsRowDisabled(i))
637     Вызывает Indices1.Push({i, 0})
642 Объявляет — static constexpr int32 ScratchAreaAlignment = 16;
643 Объявляет — int32 TotalScratchAreaSize = 0;
644 Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
646   Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
647   Обновляет TotalScratchAreaSize операцией += с Align(Column.GetScratchAreaSize(), ScratchAreaAlignment)
649 Объявляет — TArrayView<uint8> ScratchArea((uint8*)FMemory_Alloca_Aligned(TotalScratchAreaSize * sizeof(uint8), ScratchAreaAlignment), TotalScratchAreaSize);
650 Объявляет — auto DeinitializeScratchAreas = [Chooser, ScratchArea, TotalScratchAreaSize]() { if (TotalScratchAreaSize > 0) { // deinitializing all the ScratchArea(s) int32 ScratchAreaStart = 0; for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs) { const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>(); const int32 ColumnScratchAreaSize = Column.GetScratchAreaSize(); // @todo: maybe initialize ScratchArea only for column that has filters and are not bDisabled TArrayView<uint8> ColumnScratchArea = ScratchArea.Slice(ScratchAreaStart, ColumnScratchAreaSize); Column.DeinitializeScratchArea(ColumnScratchArea); ScratchAreaStart += Align(ColumnScratchAreaSize, ScratchAreaAlignment); } } };
669 Объявляет — FChooserIndexArray* IndicesOut = &Indices1;
670 Объявляет — FChooserIndexArray* IndicesIn = &Indices2;
672 Объявляет — int32 ScratchAreaStart = 0;
673 Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
675   Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
676   Объявляет — const int32 ColumnScratchAreaSize = Column.GetScratchAreaSize();
679   Объявляет — TArrayView<uint8> ColumnScratchArea = ScratchArea.Slice(ScratchAreaStart, ColumnScratchAreaSize);
680   Вызывает Column.InitializeScratchArea(ColumnScratchArea)
681   Обновляет ScratchAreaStart операцией += с Align(ColumnScratchAreaSize, ScratchAreaAlignment)
683   Ветка препроцессора — #if WITH_EDITORONLY_DATA
684     Если (Column.bDisabled)
686       Переходит к следующей итерации — continue;
690   Если (Column.HasFilters())
692     Вызывает Swap(IndicesIn, IndicesOut)
693     Вызывает IndicesOut->SetNum(0)
694     Вызывает Column.Filter(Context, *IndicesIn, *IndicesOut, ColumnScratchArea)
696     Если (IndicesIn->HasCosts() || Column.HasCosts())
698       Вызывает IndicesOut->SetHasCosts()
702 Вызывает check(ScratchAreaStart == TotalScratchAreaSize)
705 Если (IndicesOut->Num() > 1 && IndicesOut->HasCosts())
707   Вызывает Algo::Sort(*IndicesOut)
710 Объявляет — bool bAnyRowSucceeded = false;
713 Перебор — for (FChooserIndexArray::FIndexData& SelectedIndexData : *IndicesOut)
715   Если (ResultsArray->IsValidIndex(SelectedIndexData.Index))
720     Записывает в ScratchAreaStart значение 0
721     Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
723       Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
724       Объявляет — const int32 ColumnScratchAreaSize = Column.GetScratchAreaSize();
726       Объявляет — TArrayView<uint8> ColumnScratchArea = ScratchArea.Slice(ScratchAreaStart, ColumnScratchAreaSize);
727       Обновляет ScratchAreaStart операцией += с Align(ColumnScratchAreaSize, ScratchAreaAlignment)
729       Ветка препроцессора — #if WITH_EDITORONLY_DATA
730         Если (Column.bDisabled)
732           Переходит к следующей итерации — continue;
736       Вызывает Column.SetOutputs(Context, SelectedIndexData.Index, ColumnScratchArea)
738     Вызывает check(ScratchAreaStart == TotalScratchAreaSize)
741     Если (const FObjectChooserBase* SelectedResult = (*ResultsArray)[SelectedIndexData.Index].GetPtr<FObjectChooserBase>())
743       Объявляет — FObjectChooserBase::EIteratorStatus Status = SelectedResult->ChooseMulti(Context, Callback);
745       Если (Status != FObjectChooserBase::EIteratorStatus::Failed)
747         Записывает в bAnyRowSucceeded значение true
750       Если (Status == FObjectChooserBase::EIteratorStatus::Stop)
752         Вызывает DeinitializeScratchAreas()
753         Вызывает TRACE_CHOOSER_EVALUATION(Chooser, Context, SelectedIndexData.Index)
754         Ветка препроцессора — #if WITH_EDITOR
755           Вызывает Chooser->SetDebugSelectedRow(SelectedIndexData.Index)
757         Возвращает FObjectChooserBase::EIteratorStatus::Stop
764 Если (!bAnyRowSucceeded)
766   Вызывает TRACE_CHOOSER_EVALUATION(Chooser, Context, ChooserColumn_SpecialIndex_Fallback)
767   Ветка препроцессора — #if WITH_EDITOR
768     Вызывает Chooser->SetDebugSelectedRow(ChooserColumn_SpecialIndex_Fallback)
771   Если (Chooser->FallbackResult.IsValid())
773     Объявляет — const FObjectChooserBase& SelectedResult = Chooser->FallbackResult.Get<FObjectChooserBase>();
774     Объявляет — FObjectChooserBase::EIteratorStatus Status = SelectedResult.ChooseMulti(Context, Callback);
775     Если (Status != FObjectChooserBase::EIteratorStatus::Failed)
778       Записывает в ScratchAreaStart значение 0
779       Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
781         Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
782         Объявляет — const int32 ColumnScratchAreaSize = Column.GetScratchAreaSize();
784         Объявляет — TArrayView<uint8> ColumnScratchArea = ScratchArea.Slice(ScratchAreaStart, ColumnScratchAreaSize);
785         Обновляет ScratchAreaStart операцией += с Align(ColumnScratchAreaSize, ScratchAreaAlignment)
786         Вызывает Column.SetOutputs(Context, ChooserColumn_SpecialIndex_Fallback, ColumnScratchArea)
788       Вызывает check(ScratchAreaStart == TotalScratchAreaSize)
790     Если (Status == FObjectChooserBase::EIteratorStatus::Stop)
792       Вызывает DeinitializeScratchAreas()
794       Возвращает FObjectChooserBase::EIteratorStatus::Stop
799 Ветка препроцессора — #if WITH_EDITOR
800   Если (Context.DebuggingInfo.bCurrentDebugTarget)
802     Объявляет — TArray<int32> SelectedIndices;
803     Вызывает SelectedIndices.Reserve(FMath::Max(IndicesOut->Num(), 1u))
804     Если (IndicesOut->Num() == 0)
806       Вызывает SelectedIndices.Add(ChooserColumn_SpecialIndex_Fallback)
808     Иначе
810       Перебор — for(const FChooserIndexArray::FIndexData& IndexEntry : *IndicesOut)
812         Вызывает SelectedIndices.Add(IndexEntry.Index)
816     Вызывает Chooser->SetDebugSelectedRows(SelectedIndices)
820 Вызывает TRACE_CHOOSER_EVALUATION(Chooser, Context, *IndicesOut)
822 Вызывает DeinitializeScratchAreas()
824 Возвращает bAnyRowSucceeded ? FObjectChooserBase::EIteratorStatus::Continue : FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-123214"></a>

## UChooserTable::EvaluateChooser::__anona0ef08480302

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 651 · function

```
UChooserTable::EvaluateChooser::__anona0ef08480302()
```

Лямбда AST · строки 651–667

```
650 Захват лямбды — [Chooser, ScratchArea, TotalScratchAreaSize]
652 Если (TotalScratchAreaSize > 0)
655   Объявляет — int32 ScratchAreaStart = 0;
656   Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
658     Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
659     Объявляет — const int32 ColumnScratchAreaSize = Column.GetScratchAreaSize();
662     Объявляет — TArrayView<uint8> ColumnScratchArea = ScratchArea.Slice(ScratchAreaStart, ColumnScratchAreaSize);
663     Вызывает Column.DeinitializeScratchArea(ColumnScratchArea)
664     Обновляет ScratchAreaStart операцией += с Align(ColumnScratchAreaSize, ScratchAreaAlignment)
```

<a id="sym-123215"></a>

## UChooserTable::IterateChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 827 · function

```
FObjectChooserBase::EIteratorStatus UChooserTable::IterateChooser(const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

AST · строки 827–831

```
829 Объявляет — FChooserEvaluationContext Context;
830 Возвращает IterateChooser(Context, Chooser, Callback)
```

<a id="sym-123216"></a>

## UChooserTable::IterateChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 833 · function

```
FObjectChooserBase::EIteratorStatus UChooserTable::IterateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

AST · строки 833–905

```
835 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IterateChooser)
837 Если (Chooser == nullptr)
839   Возвращает FObjectChooserBase::EIteratorStatus::Continue
842 Объявляет — const TArray<FInstancedStruct>* ResultsArray = &Chooser->CookedResults;
844 Ветка препроцессора — #if WITH_EDITORONLY_DATA
845   Если (!Chooser->IsCookedData())
847     Записывает в ResultsArray значение &Chooser->ResultsStructs
851 Объявляет — uint32 Count = ResultsArray->Num();
852 Объявляет — uint32 BufferSize = Count * sizeof(FChooserIndexArray::FIndexData);
854 Объявляет — FChooserIndexArray Indices(static_cast<FChooserIndexArray::FIndexData*>(FMemory_Alloca(BufferSize)), Count);
856 Цикл — for(uint32 i=0;i<Count;i++)
858   Если (!Chooser->IsRowDisabled(i))
860     Вызывает Indices.Push({i, 0})
864 Перебор — for (FChooserIndexArray::FIndexData& SelectedIndexData : Indices)
866   Если (ResultsArray->IsValidIndex(SelectedIndexData.Index))
868     Объявляет — const FObjectChooserBase& SelectedResult = (*ResultsArray)[SelectedIndexData.Index].Get<FObjectChooserBase>();
870     Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
872       Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
874       Ветка препроцессора — #if WITH_EDITORONLY_DATA
875         Если (Column.bDisabled)
877           Переходит к следующей итерации — continue;
881       Вызывает Column.SetOutputs(Context, SelectedIndexData.Index)
884     Объявляет — FObjectChooserBase::EIteratorStatus Status = SelectedResult.IterateObjects(Context, Callback);
885     Если (Status == FObjectChooserBase::EIteratorStatus::Stop)
887       Возвращает FObjectChooserBase::EIteratorStatus::Stop
892 Если (Chooser->FallbackResult.IsValid())
894   Объявляет — const FObjectChooserBase& SelectedResult = Chooser->FallbackResult.Get<FObjectChooserBase>();
895   Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
897     Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
898     Вызывает Column.SetOutputs(Context, ChooserColumn_SpecialIndex_Fallback)
901   Возвращает SelectedResult.IterateObjects(Context, Callback)
904 Возвращает FObjectChooserBase::EIteratorStatus::Continue
```

<a id="sym-123217"></a>

## FEvaluateChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 907 · function

```
void FEvaluateChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

AST · строки 907–914

```
909 Вызывает UChooserTable::EvaluateChooser(Context, Chooser, FObjectChooserSoftObjectIteratorCallback::CreateLambda([&Result](const TSoftObjectPtr<UObject>& InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; }))
```

<a id="sym-123218"></a>

## FEvaluateChooser::ChooseObject::__anona0ef08480402

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 910 · function

```
FEvaluateChooser::ChooseObject::__anona0ef08480402(const TSoftObjectPtr<UObject>& InResult)
```

Лямбда AST · строки 910–913

```
909 Захват лямбды — [&Result]
911 Записывает в Result значение InResult
912 Возвращает FObjectChooserBase::EIteratorStatus::Stop
```

<a id="sym-123219"></a>

## FEvaluateChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 916 · function

```
UObject * FEvaluateChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 916–926

```
918 Объявляет — UObject* Result = nullptr;
919 Вызывает UChooserTable::EvaluateChooser(Context, Chooser, FObjectChooserIteratorCallback::CreateLambda([&Result](UObject* InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; }))
925 Возвращает Result
```

<a id="sym-123220"></a>

## FEvaluateChooser::ChooseObject::__anona0ef08480502

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 920 · function

```
FEvaluateChooser::ChooseObject::__anona0ef08480502(UObject* InResult)
```

Лямбда AST · строки 920–923

```
919 Захват лямбды — [&Result]
921 Записывает в Result значение InResult
922 Возвращает FObjectChooserBase::EIteratorStatus::Stop
```

<a id="sym-123221"></a>

## FEvaluateChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 928 · function

```
FObjectChooserBase::EIteratorStatus FEvaluateChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат UChooserTable::EvaluateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает UChooserTable::EvaluateChooser(Context, Chooser, Callback)
```

<a id="sym-123222"></a>

## FEvaluateChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 933 · function

```
FObjectChooserBase::EIteratorStatus FEvaluateChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserSoftObjectIteratorCallback Callback) const
```

Возвращает результат UChooserTable::EvaluateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–937

```
936 Возвращает UChooserTable::EvaluateChooser(Context, Chooser, Callback)
```

<a id="sym-123223"></a>

## FEvaluateChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 939 · function

```
FObjectChooserBase::EIteratorStatus FEvaluateChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат UChooserTable::IterateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает UChooserTable::IterateChooser(Context, Chooser, Callback)
```

<a id="sym-123224"></a>

## FEvaluateChooser::GetDebugName

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 944 · function

```
void FEvaluateChooser::GetDebugName(FString & OutDebugName) const
```

AST · строки 944–950

```
946 Если (Chooser)
948   Записывает в OutDebugName значение Chooser.GetName()
```

<a id="sym-123225"></a>

## FNestedChooser::FNestedChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 953 · function

```
FNestedChooser::FNestedChooser()
```

AST · строки 953–955

```
954 Пустое тело функции.
```

<a id="sym-123226"></a>

## FNestedChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 957 · function

```
void FNestedChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

AST · строки 957–964

```
959 Вызывает UChooserTable::EvaluateChooser(Context, Chooser, FObjectChooserSoftObjectIteratorCallback::CreateLambda([&Result](const TSoftObjectPtr<UObject>& InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; }))
```

<a id="sym-123227"></a>

## FNestedChooser::ChooseObject::__anona0ef08480602

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 960 · function

```
FNestedChooser::ChooseObject::__anona0ef08480602(const TSoftObjectPtr<UObject>& InResult)
```

Лямбда AST · строки 960–963

```
959 Захват лямбды — [&Result]
961 Записывает в Result значение InResult
962 Возвращает FObjectChooserBase::EIteratorStatus::Stop
```

<a id="sym-123228"></a>

## FNestedChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 966 · function

```
UObject * FNestedChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 966–976

```
968 Объявляет — UObject* Result = nullptr;
969 Вызывает UChooserTable::EvaluateChooser(Context, Chooser, FObjectChooserIteratorCallback::CreateLambda([&Result](UObject* InResult) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; }))
975 Возвращает Result
```

<a id="sym-123229"></a>

## FNestedChooser::ChooseObject::__anona0ef08480702

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 970 · function

```
FNestedChooser::ChooseObject::__anona0ef08480702(UObject* InResult)
```

Лямбда AST · строки 970–973

```
969 Захват лямбды — [&Result]
971 Записывает в Result значение InResult
972 Возвращает FObjectChooserBase::EIteratorStatus::Stop
```

<a id="sym-123230"></a>

## FNestedChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 978 · function

```
FObjectChooserBase::EIteratorStatus FNestedChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат UChooserTable::EvaluateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает UChooserTable::EvaluateChooser(Context, Chooser, Callback)
```

<a id="sym-123231"></a>

## FNestedChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 983 · function

```
FObjectChooserBase::EIteratorStatus FNestedChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserSoftObjectIteratorCallback Callback) const
```

Возвращает результат UChooserTable::EvaluateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает UChooserTable::EvaluateChooser(Context, Chooser, Callback)
```

<a id="sym-123232"></a>

## FNestedChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 988 · function

```
FObjectChooserBase::EIteratorStatus FNestedChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат UChooserTable::IterateChooser с аргументами Context, Chooser, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает UChooserTable::IterateChooser(Context, Chooser, Callback)
```

<a id="sym-123233"></a>

## FNestedChooser::GetDebugName

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 993 · function

```
void FNestedChooser::GetDebugName(FString & OutDebugName) const
```

AST · строки 993–996

```
995 Записывает в OutDebugName значение GetNameSafe(Chooser)
```

<a id="sym-123234"></a>

## __anona0ef08480811::TestCook

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 1000 · function

```
void __anona0ef08480811::TestCook()
```

AST · строки 1000–1006

```
1002 Цикл — for (TObjectIterator<UChooserTable> It; It; ++It)
1004   Вызывает It->PopulateCookedData(true)
```

<a id="sym-123235"></a>

## UChooserTable::AddNestedChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 1015 · function

```
void UChooserTable::AddNestedChooser(UChooserTable * Chooser)
```

Передаёт управление AddNestedObject с аргументами Chooser. Сам вызов записан как отдельная инструкция.

AST · строки 1015–1018

```
1017 Вызывает AddNestedObject(Chooser)
```

<a id="sym-123236"></a>

## UChooserTable::AddNestedObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 1020 · function

```
void UChooserTable::AddNestedObject(UObject * Object)
```

AST · строки 1020–1050

```
1022 Вызывает check(Object)
1023 Вызывает ensure(!RootChooser)
1024 Вызывает ensure(!NestedObjects.Contains(Object))
1026 Объявляет — FName NewObjectName = Object->GetFName();
1027 Объявляет — FString NewChooserPlainName = NewObjectName.GetPlainNameString();
1028 Объявляет — bool bNameConflict = false;
1029 Объявляет — int MaxNumber = NewObjectName.GetNumber();
1030 Перебор — for(UObject* NestedObjectIterator : NestedObjects)
1032   Объявляет — FName NestedObjectName = NestedObjectIterator->GetFName();
1033   Если (NestedObjectName.GetPlainNameString() == NewChooserPlainName)
1035     Записывает в MaxNumber значение FMath::Max(MaxNumber, NestedObjectName.GetNumber())
1036     Если (NestedObjectName.GetNumber() == NewObjectName.GetNumber())
1038       Записывает в bNameConflict значение true
1042 Если (bNameConflict)
1044   Вызывает NewObjectName.SetNumber(MaxNumber + 1)
1045   Вызывает Object->Rename(*NewObjectName.ToString())
1048 Вызывает NestedObjects.Add(Object)
1049 Вызывает NestedObjectsChanged.Broadcast()
```

<a id="sym-123237"></a>

## UChooserTable::RemoveNestedChooser

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 1052 · function

```
void UChooserTable::RemoveNestedChooser(UChooserTable * Chooser)
```

AST · строки 1052–1077

```
1056 Объявляет — TArray<int32> RowsToDelete;
1057 Вызывает RowsToDelete.Reserve(Chooser->ResultsStructs.Num() + 1)
1058 Цикл — for (int32 RowIndex = Chooser->ResultsStructs.Num() - 1; RowIndex >= 0; --RowIndex)
1060   Вызывает RowsToDelete.Add(RowIndex)
1062 Вызывает RowsToDelete.Add(ChooserColumn_SpecialIndex_Fallback)
1066 Перебор — for(FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
1068   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
1069   Вызывает Column.DeleteRows(RowsToDelete)
1072 Вызывает Chooser->ResultsStructs.Reset()
1073 Вызывает Chooser->DisabledRows.Reset()
1074 Вызывает Chooser->FallbackResult.Reset()
1076 Вызывает RemoveNestedObject(Chooser)
```

<a id="sym-123238"></a>

## UChooserTable::RemoveNestedObject

Plugins/Chooser/Source/Chooser/Private/Chooser.cpp, строка 1079 · function

```
void UChooserTable::RemoveNestedObject(UObject * Object)
```

AST · строки 1079–1084

```
1081 Вызывает ensure(NestedObjects.Contains(Object))
1082 Вызывает NestedObjects.Remove(Object)
1083 Вызывает NestedObjectsChanged.Broadcast()
```

<a id="sym-123239"></a>

## __anona9839c030111::AnimInstanceSync

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 13 · function

```
void __anona9839c030111::AnimInstanceSync(UAnimInstance * AnimInstance)
```

AST · строки 13–25

```
15 Операция — class UFinishFlyingAnimInstanceTasks : public UAnimInstance { public: static void Execute(UAnimInstance* AnimInstance) { check(AnimInstance); static_cast<UFinishFlyingAnimInstanceTasks*>(AnimInstance)->GetProxyOnAnyThread<FAnimInstanceProxy>(); } }
24 Вызывает UFinishFlyingAnimInstanceTasks::Execute(AnimInstance)
```

<a id="sym-123240"></a>

## __anona9839c030111::AnimInstanceSync::UFinishFlyingAnimInstanceTasks::Execute

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 18 · function

```
void __anona9839c030111::AnimInstanceSync::UFinishFlyingAnimInstanceTasks::Execute(UAnimInstance * AnimInstance)
```

AST · строки 18–22

```
20 Вызывает check(AnimInstance)
21 Вызывает static_cast<UFinishFlyingAnimInstanceTasks*>(AnimInstance)->GetProxyOnAnyThread<FAnimInstanceProxy>()
```

<a id="sym-123241"></a>

## UChooserFunctionLibrary::UChooserFunctionLibrary

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 29 · function

```
UChooserFunctionLibrary::UChooserFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjectInitializer)
31 Пустое тело функции.
```

<a id="sym-123242"></a>

## StaticEvaluateChooser

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 34 · function

```
FObjectChooserBase::EIteratorStatus StaticEvaluateChooser(const UObject * ContextObject,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

AST · строки 34–39

```
37 Объявляет — FChooserEvaluationContext Context(const_cast<UObject*>(ContextObject));
38 Возвращает UChooserTable::EvaluateChooser(Context, Chooser, Callback)
```

<a id="sym-123243"></a>

## UChooserFunctionLibrary::EvaluateChooser

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 41 · function

```
UObject * UChooserFunctionLibrary::EvaluateChooser(const UObject * ContextObject,const UChooserTable * Chooser,TSubclassOf<UObject> ObjectClass)
```

AST · строки 41–55

```
43 Объявляет — UObject* Result = nullptr;
44 Вызывает StaticEvaluateChooser(ContextObject, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result, ObjectClass](UObject* InResult) { if (InResult && (ObjectClass == nullptr || InResult->IsA(ObjectClass))) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } return FObjectChooserBase::EIteratorStatus::Failed; }))
54 Возвращает Result
```

<a id="sym-123244"></a>

## UChooserFunctionLibrary::EvaluateChooser::__anona9839c030202

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 45 · function

```
UChooserFunctionLibrary::EvaluateChooser::__anona9839c030202(UObject* InResult)
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [&Result, ObjectClass]
46 Если (InResult && (ObjectClass == nullptr || InResult->IsA(ObjectClass)))
48   Записывает в Result значение InResult
49   Возвращает FObjectChooserBase::EIteratorStatus::Stop
51 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-123245"></a>

## UChooserFunctionLibrary::AddChooserObjectInput

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 57 · function

```
void UChooserFunctionLibrary::AddChooserObjectInput(FChooserEvaluationContext & Context,UObject * Object)
```

Передаёт управление Context.AddObjectParam с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Context.AddObjectParam(Object)
```

<a id="sym-123246"></a>

## UChooserFunctionLibrary::GetChooserObjectInput

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 62 · function

```
UObject * UChooserFunctionLibrary::GetChooserObjectInput(FChooserEvaluationContext & Context,int32 Index,TSubclassOf<UObject> ObjectClass)
```

AST · строки 62–72

```
64 Если (Index < Context.Params.Num())
66   Если (FChooserEvaluationInputObject* ObjectParam = Context.Params[Index].GetPtr<FChooserEvaluationInputObject>())
68     Возвращает ObjectParam->Object
71 Возвращает nullptr
```

<a id="sym-123247"></a>

## UChooserFunctionLibrary::GetChooserObject

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 74 · function

```
UObject * UChooserFunctionLibrary::GetChooserObject(FChooserEvaluationContext & Context,TSubclassOf<UObject> ObjectClass)
```

AST · строки 74–98

```
76 Перебор — for (FStructView& ContextParam : Context.Params)
78   Если (FChooserEvaluationInputObject* ObjectParam = ContextParam.GetPtr<FChooserEvaluationInputObject>())
80     Если (UObject* ObjectParamObject = ObjectParam->Object)
82       Если (ObjectParamObject->IsA(ObjectClass))
84         Возвращает ObjectParamObject
87       Если (const UClass* ObjectParamObjectClass = ObjectParamObject->GetClass())
89         Если (ObjectParamObjectClass->ImplementsInterface(ObjectClass))
91           Возвращает ObjectParamObject
97 Возвращает nullptr
```

<a id="sym-123248"></a>

## UChooserFunctionLibrary::AddChooserStructInput

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 100 · function

```
void UChooserFunctionLibrary::AddChooserStructInput(FChooserEvaluationContext & Inputs,int32 Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает checkNoEntry()
```

<a id="sym-123249"></a>

## DEFINE_FUNCTION

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 105 · function

```
DEFINE_FUNCTION(UChooserFunctionLibrary::execAddChooserStructInput)
```

AST · строки 105–133

```
108 Записывает в Stack.MostRecentPropertyAddress значение nullptr
109 Записывает в Stack.MostRecentPropertyContainer значение nullptr
111 Вызывает P_GET_STRUCT_REF(FChooserEvaluationContext, ChooserContext)
113 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
114 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
115 Объявляет — uint8* ValuePtr = Stack.MostRecentPropertyAddress;
116 Операция — P_FINISH
118 Если (!ValueProp || !ValuePtr)
120   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("ChooserTable", "InstancedStruct_MakeInvalidValueWarning", "Failed to resolve the Value for Add Chooser Struct Input") );
125   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
127 Иначе
129   Операция — P_NATIVE_BEGIN
130   Вызывает ChooserContext.Params.Add(FStructView(ValueProp->Struct, ValuePtr))
131   Операция — P_NATIVE_END
```

<a id="sym-123250"></a>

## UChooserFunctionLibrary::AddChooserStructInputOutput

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 135 · function

```
void UChooserFunctionLibrary::AddChooserStructInputOutput(FChooserEvaluationContext & Inputs,int32 Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает checkNoEntry()
```

<a id="sym-123251"></a>

## DEFINE_FUNCTION

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 140 · function

```
DEFINE_FUNCTION(UChooserFunctionLibrary::execAddChooserStructInputOutput)
```

AST · строки 140–169

```
143 Записывает в Stack.MostRecentPropertyAddress значение nullptr
144 Записывает в Stack.MostRecentPropertyContainer значение nullptr
146 Вызывает P_GET_STRUCT_REF(FChooserEvaluationContext, ChooserContext)
148 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
149 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
150 Объявляет — uint8* ValuePtr = Stack.MostRecentPropertyAddress;
151 Операция — P_FINISH
153 Если (!ValueProp || !ValuePtr)
155   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("ChooserTable", "InstancedStruct_MakeInvalidValueWarning", "Failed to resolve the Value for Add Chooser Struct Input") );
160   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
162 Иначе
164   Операция — P_NATIVE_BEGIN
165   Вызывает ChooserContext.OutputArrays.Add({static_cast<uint32>(ChooserContext.Params.Num())})
166   Вызывает ChooserContext.Params.Add(FStructView(ValueProp->Struct, ValuePtr))
167   Операция — P_NATIVE_END
```

<a id="sym-123252"></a>

## UChooserFunctionLibrary::GetChooserStructOutput

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 171 · function

```
void UChooserFunctionLibrary::GetChooserStructOutput(FChooserEvaluationContext & Context,int index,int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает checkNoEntry()
```

<a id="sym-123253"></a>

## DEFINE_FUNCTION

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 176 · function

```
DEFINE_FUNCTION(UChooserFunctionLibrary::execGetChooserStructOutput)
```

AST · строки 176–209

```
178 Вызывает P_GET_STRUCT_REF(FChooserEvaluationContext, Outputs)
179 Вызывает P_GET_PROPERTY(FIntProperty, Index)
182 Записывает в Stack.MostRecentPropertyAddress значение nullptr
183 Записывает в Stack.MostRecentPropertyContainer значение nullptr
184 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
186 Объявляет — const FStructProperty* ValueProp = CastField<FStructProperty>(Stack.MostRecentProperty);
187 Объявляет — void* ValuePtr = Stack.MostRecentPropertyAddress;
189 Операция — P_FINISH
191 Если (!ValueProp || !ValuePtr)
193   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("ChooserTable","GetChooserStructOutput_InvalidValueWarning", "Failed to resolve the Value for Get Chooser Struct Output") );
198   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
200 Иначе
202   Операция — P_NATIVE_BEGIN
203   Если (Outputs.Params.Num() > Index && Outputs.Params[Index].IsValid() && Outputs.Params[Index].GetScriptStruct()->IsChildOf(ValueProp->Struct))
205     Вызывает ValueProp->Struct->CopyScriptStruct(ValuePtr, Outputs.Params[Index].GetMemory())
207   Операция — P_NATIVE_END
```

<a id="sym-123254"></a>

## UChooserFunctionLibrary::GetChooserStructOutputArray

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 211 · function

```
void UChooserFunctionLibrary::GetChooserStructOutputArray(FChooserEvaluationContext & Context,int index,TArray<int32> & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает checkNoEntry()
```

<a id="sym-123255"></a>

## DEFINE_FUNCTION

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 216 · function

```
DEFINE_FUNCTION(UChooserFunctionLibrary::execGetChooserStructOutputArray)
```

AST · строки 216–266

```
218 Вызывает P_GET_STRUCT_REF(FChooserEvaluationContext, Outputs)
219 Вызывает P_GET_PROPERTY(FIntProperty, Index)
222 Записывает в Stack.MostRecentPropertyAddress значение nullptr
223 Записывает в Stack.MostRecentPropertyContainer значение nullptr
224 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
226 Объявляет — const FArrayProperty* ArrayProp = CastField<FArrayProperty>(Stack.MostRecentProperty);
227 Объявляет — void* ArrayPtr = Stack.MostRecentPropertyAddress;
229 Операция — P_FINISH
231 Если (!ArrayProp || !ArrayPtr)
233   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("ChooserTable","GetChooserStructOutput_InvalidValueWarning", "Failed to resolve the Value for Get Chooser Struct Output") );
238   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
240 Иначе
242   Операция — P_NATIVE_BEGIN
243   Если (const FStructProperty *StructProperty = CastField<FStructProperty>(ArrayProp->Inner))
245     Если (Outputs.OutputArrays.IsValidIndex(Index))
247       Объявляет — TArray<FInstancedStruct> SourceArray = Outputs.OutputArrays[Index].OutputValues;
249       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayPtr);
250       Вызывает ArrayHelper.EmptyAndAddValues(SourceArray.Num())
252       Объявляет — int ElementIndex = 0;
253       Перебор — for (FInstancedStruct& SourceEntry : SourceArray)
255         Объявляет — uint8* TargetElementPtr = ArrayHelper.GetRawPtr(ElementIndex);
256         Если (SourceEntry.GetScriptStruct() == StructProperty->Struct)
258           Вызывает StructProperty->Struct->CopyScriptStruct(TargetElementPtr, SourceEntry.GetMemory())
260         Операция — ElementIndex ++
264   Операция — P_NATIVE_END
```

<a id="sym-123256"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBase

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 268 · function

```
UObject * UChooserFunctionLibrary::EvaluateObjectChooserBase(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass)
```

AST · строки 268–309

```
270 Объявляет — UObject* Result = nullptr;
272 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetFirstObjectParam()))
274   Вызывает AnimInstanceSync(AnimInstance)
277 Если (const FObjectChooserBase* ObjectChooserPtr = ObjectChooser.GetPtr<FObjectChooserBase>())
279   Вызывает ObjectChooserPtr->ChooseMulti(Context, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result, bResultIsClass, ObjectClass](UObject* InResult) { if (InResult) { bool bTypesMatch = true; if (ObjectClass && InResult) { if (bResultIsClass) { UClass* ResultClass = Cast<UClass>(InResult); bTypesMatch = ResultClass && ResultClass->IsChildOf(ObjectClass); } else { bTypesMatch = InResult->IsA(ObjectClass); } } if (bTypesMatch) { Result = InResult; return FObjectChooserBase::EIteratorStatus::Stop; } } return FObjectChooserBase::EIteratorStatus::Failed; }))
308 Возвращает Result
```

<a id="sym-123257"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBase::__anona9839c030302

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 280 · function

```
UChooserFunctionLibrary::EvaluateObjectChooserBase::__anona9839c030302(UObject* InResult)
```

Лямбда AST · строки 280–305

```
279 Захват лямбды — [&Result, bResultIsClass, ObjectClass]
281 Если (InResult)
283   Объявляет — bool bTypesMatch = true;
285   Если (ObjectClass && InResult)
287     Если (bResultIsClass)
289       Объявляет — UClass* ResultClass = Cast<UClass>(InResult);
290       Записывает в bTypesMatch значение ResultClass && ResultClass->IsChildOf(ObjectClass)
292     Иначе
294       Записывает в bTypesMatch значение InResult->IsA(ObjectClass)
298   Если (bTypesMatch)
300     Записывает в Result значение InResult
301     Возвращает FObjectChooserBase::EIteratorStatus::Stop
304 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-123258"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseSoft

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 311 · function

```
TSoftObjectPtr<UObject> UChooserFunctionLibrary::EvaluateObjectChooserBaseSoft(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass)
```

AST · строки 311–326

```
313 Объявляет — TSoftObjectPtr<UObject> Result;
315 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetFirstObjectParam()))
317   Вызывает AnimInstanceSync(AnimInstance)
320 Если (const FObjectChooserBase* ObjectChooserPtr = ObjectChooser.GetPtr<FObjectChooserBase>())
322   Вызывает ObjectChooserPtr->ChooseObject(Context, Result)
325 Возвращает Result
```

<a id="sym-123259"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 330 · function

```
TArray<UObject * > UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass)
```

AST · строки 330–377

```
332 Объявляет — TArray<UObject*> Result;
334 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetFirstObjectParam()))
336   Вызывает AnimInstanceSync(AnimInstance)
339 Если (const FObjectChooserBase* ObjectChooserPtr = ObjectChooser.GetPtr<FObjectChooserBase>())
341   Вызывает ObjectChooserPtr->ChooseMulti(Context, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result, &Context, bResultIsClass, ObjectClass](UObject* InResult) { bool bTypesMatch = true; if (ObjectClass && InResult) { if (bResultIsClass) { UClass* ResultClass = Cast<UClass>(InResult); bTypesMatch = ResultClass && ResultClass->IsChildOf(ObjectClass); } else { bTypesMatch = InResult->IsA(ObjectClass); } } if (bTypesMatch) { Result.Add(InResult); // todo: move this into a context function for(auto& OutputArray : Context.OutputArrays) { OutputArray.OutputValues.Add(FInstancedStruct(Context.Params[OutputArray.SourceParamIndex])); } return FObjectChooserBase::EIteratorStatus::Continue; } else { return FObjectChooserBase::EIteratorStatus::Failed; } }))
376 Возвращает Result
```

<a id="sym-123260"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti::__anona9839c030402

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 342 · function

```
UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti::__anona9839c030402(UObject* InResult)
```

Лямбда AST · строки 342–373

```
341 Захват лямбды — [&Result, &Context, bResultIsClass, ObjectClass]
343 Объявляет — bool bTypesMatch = true;
345 Если (ObjectClass && InResult)
347   Если (bResultIsClass)
349     Объявляет — UClass* ResultClass = Cast<UClass>(InResult);
350     Записывает в bTypesMatch значение ResultClass && ResultClass->IsChildOf(ObjectClass)
352   Иначе
354     Записывает в bTypesMatch значение InResult->IsA(ObjectClass)
358 Если (bTypesMatch)
360   Вызывает Result.Add(InResult)
363   Перебор — for(auto& OutputArray : Context.OutputArrays)
365     Вызывает OutputArray.OutputValues.Add(FInstancedStruct(Context.Params[OutputArray.SourceParamIndex]))
367   Возвращает FObjectChooserBase::EIteratorStatus::Continue
369 Иначе
371   Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-123261"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 379 · function

```
TArray<TSoftObjectPtr<UObject>> UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass)
```

AST · строки 379–405

```
381 Объявляет — TArray<TSoftObjectPtr<UObject>> Result;
383 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.GetFirstObjectParam()))
385   Вызывает AnimInstanceSync(AnimInstance)
388 Если (const FObjectChooserBase* ObjectChooserPtr = ObjectChooser.GetPtr<FObjectChooserBase>())
390   Вызывает ObjectChooserPtr->ChooseMulti(Context, FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback::CreateLambda([&Result, &Context](const TSoftObjectPtr<UObject>& InResult) { Result.Add(InResult); // todo: move this into a context function for(auto& OutputArray : Context.OutputArrays) { OutputArray.OutputValues.Add(FInstancedStruct(Context.Params[OutputArray.SourceParamIndex])); } return FObjectChooserBase::EIteratorStatus::Continue; }))
404 Возвращает Result
```

<a id="sym-123262"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft::__anona9839c030502

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 391 · function

```
UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft::__anona9839c030502(const TSoftObjectPtr<UObject>& InResult)
```

Лямбда AST · строки 391–401

```
390 Захват лямбды — [&Result, &Context]
392 Вызывает Result.Add(InResult)
395 Перебор — for(auto& OutputArray : Context.OutputArrays)
397   Вызывает OutputArray.OutputValues.Add(FInstancedStruct(Context.Params[OutputArray.SourceParamIndex]))
400 Возвращает FObjectChooserBase::EIteratorStatus::Continue
```

<a id="sym-123263"></a>

## UChooserFunctionLibrary::MakeEvaluateChooser

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 407 · function

```
FInstancedStruct UChooserFunctionLibrary::MakeEvaluateChooser(UChooserTable * Chooser)
```

AST · строки 407–413

```
409 Объявляет — FInstancedStruct Struct;
410 Вызывает Struct.InitializeAs(FEvaluateChooser::StaticStruct())
411 Записывает в Struct.GetMutable<FEvaluateChooser>().Chooser значение Chooser
412 Возвращает Struct
```

<a id="sym-123264"></a>

## UChooserFunctionLibrary::MakeChooserEvaluationContext

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 415 · function

```
FChooserEvaluationContext UChooserFunctionLibrary::MakeChooserEvaluationContext()
```

AST · строки 415–419

```
417 Объявляет — FChooserEvaluationContext Context;
418 Возвращает Context
```

<a id="sym-123265"></a>

## UChooserFunctionLibrary::EvaluateChooserMulti

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 421 · function

```
TArray<UObject * > UChooserFunctionLibrary::EvaluateChooserMulti(const UObject * ContextObject,const UChooserTable * Chooser,TSubclassOf<UObject> ObjectClass)
```

AST · строки 421–446

```
423 Объявляет — TArray<UObject*> Result;
424 Вызывает StaticEvaluateChooser(ContextObject, Chooser, FObjectChooserBase::FObjectChooserIteratorCallback::CreateLambda([&Result, ObjectClass](UObject* InResult) { if (InResult && (ObjectClass == nullptr || InResult->IsA(ObjectClass))) { Result.Add(InResult); return FObjectChooserBase::EIteratorStatus::Continue; } else { return FObjectChooserBase::EIteratorStatus::Failed; } }))
437 Цикл — for (int Index = 0; Index < Result.Num(); ++Index)
439   Если (Result[Index] && !Result[Index]->IsA(ObjectClass))
441     Записывает в Result[Index] значение nullptr
445 Возвращает Result
```

<a id="sym-123266"></a>

## UChooserFunctionLibrary::EvaluateChooserMulti::__anona9839c030602

Plugins/Chooser/Source/Chooser/Private/ChooserFunctionLibrary.cpp, строка 425 · function

```
UChooserFunctionLibrary::EvaluateChooserMulti::__anona9839c030602(UObject* InResult)
```

Лямбда AST · строки 425–435

```
424 Захват лямбды — [&Result, ObjectClass]
426 Если (InResult && (ObjectClass == nullptr || InResult->IsA(ObjectClass)))
428   Вызывает Result.Add(InResult)
429   Возвращает FObjectChooserBase::EIteratorStatus::Continue
431 Иначе
433   Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-123267"></a>

## FChooserModule::StartupModule

Plugins/Chooser/Source/Chooser/Private/ChooserModule.cpp, строка 8 · function

```
void FChooserModule::StartupModule()
```

AST · строки 8–11

```
10 Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &ChooserExtension)
```

<a id="sym-123268"></a>

## FChooserModule::ShutdownModule

Plugins/Chooser/Source/Chooser/Private/ChooserModule.cpp, строка 13 · function

```
void FChooserModule::ShutdownModule()
```

AST · строки 13–16

```
15 Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &ChooserExtension)
```

<a id="sym-123269"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/Chooser/Private/ChooserModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FChooserModule,Chooser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-123270"></a>

## FChooserModule::StartupModule

Plugins/Chooser/Source/Chooser/Private/ChooserModule.h, строка 13 · prototype

```
void FChooserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0124.md#sym-123267)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-123271"></a>

## FChooserModule::ShutdownModule

Plugins/Chooser/Source/Chooser/Private/ChooserModule.h, строка 14 · prototype

```
void FChooserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0124.md#sym-123268)

<a id="sym-123272"></a>

## FChooserPlayerSettings::Serialize

Plugins/Chooser/Source/Chooser/Private/ChooserPlayerSettings.cpp, строка 6 · function

```
bool FChooserPlayerSettings::Serialize(FArchive & Ar)
```

AST · строки 6–20

```
8 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
9 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
11   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
12   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
15     Записывает в BlendOption значение EAlphaBlendOption::Linear
19 Возвращает false
```

<a id="sym-123273"></a>

## FChooserPlayerSettings::Serialize

Plugins/Chooser/Source/Chooser/Private/ChooserPlayerSettings.cpp, строка 22 · function

```
bool FChooserPlayerSettings::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 22–37

```
24 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
25 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
27 Если (Ar.IsLoading() && Ar.IsSerializingDefaults())
29   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
30   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
33     Записывает в BlendOption значение EAlphaBlendOption::Linear
36 Возвращает false
```

<a id="sym-123274"></a>

## FChooserPropertyBinding::GetUniqueId

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 32 · function

```
FName FChooserPropertyBinding::GetUniqueId() const
```

AST · строки 32–51

```
34 Объявляет — FString Result;
35 Объявляет — bool First = true;
36 Перебор — for (const auto& Element : PropertyBindingChain)
38   Если (First)
40     Записывает в First значение false
42   Иначе
44     Обновляет Result операцией += с TEXT(".")
47   Обновляет Result операцией += с Element.ToString()
50 Возвращает FName(Result)
```

<a id="sym-123275"></a>

## FCompiledBindingCacheId::operator ==

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 60 · function

```
bool FCompiledBindingCacheId::operator ==(const FCompiledBindingCacheId & Other) const
```

AST · строки 60–65

```
62 Возвращает ContextIndex == Other.ContextIndex &&Type == Other.Type && BindingPath == Other.BindingPath
```

<a id="sym-123276"></a>

## GetTypeHash

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 68 · function

```
uint32 GetTypeHash(const FCompiledBindingCacheId & Id)
```

AST · строки 68–71

```
70 Возвращает HashCombineFast(GetTypeHash(Id.ContextIndex),HashCombineFast(GetTypeHash(Id.Type), GetTypeHash(Id.BindingPath)))
```

<a id="sym-123277"></a>

## FChooserPropertyBinding::Compile

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 76 · function

```
void FChooserPropertyBinding::Compile(IHasContextClass * Owner,bool bForce)
```

AST · строки 76–316

```
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompilePropertyChain)
80 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Записывает в CompileMessage значение FText()
84 Объявляет — TConstArrayView<FInstancedStruct> ContextData = Owner->GetContextData();
86 Объявляет — int CompiledBindingSerialNumber = 0;
88 Если ((PropertyBindingChain.IsEmpty() && !IsBoundToRoot) || !ContextData.IsValidIndex(ContextIndex))
90   Ветка препроцессора — #if WITH_EDITORONLY_DATA
91     Записывает в CompileMessage значение LOCTEXT("No Property Bound", "No Property Bound")
93   Вызывает UE_ASSET_LOG(LogChooser, Error, Owner->GetContextOwnerAsset(), TEXT("Missing property binding."))
94   Записывает в CompiledBinding значение nullptr
95   Завершает вызов без значения
98 Объявляет — const UStruct* StructType = nullptr;
99 Если (const FContextObjectTypeClass* ClassContext = ContextData[ContextIndex].GetPtr<FContextObjectTypeClass>())
101   Записывает в StructType значение ClassContext->Class
103 Иначе
103   Если (const FContextObjectTypeStruct* StructContext = ContextData[ContextIndex].GetPtr<FContextObjectTypeStruct>())
105     Записывает в StructType значение StructContext->Struct
108 Если (StructType == nullptr)
110   Ветка препроцессора — #if WITH_EDITORONLY_DATA
111     Записывает в CompileMessage значение FText::Format(LOCTEXT("No valid struct", "No valid Context Object/Struct at index: {0}"), FText::FromString(FString::FromInt(ContextIndex)))
113   Вызывает UE_ASSET_LOG(LogChooser, Error, Owner->GetContextOwnerAsset(), TEXT("No valid Context Object/Struct at index: %d"), ContextIndex)
114   Записывает в CompiledBinding значение nullptr
115   Завершает вызов без значения
118 Объявляет — FCompiledBindingCacheId Id;
119 Записывает в Id.Type значение StructType
120 Записывает в Id.BindingPath значение GetUniqueId()
121 Записывает в Id.ContextIndex значение ContextIndex
124 Объявляет — FScopeLock Lock(&CompiledBindingCacheLock);
125 Если (TWeakPtr<UE::Chooser::FCompiledBinding>* Binding = CompiledBindingCache.Find(Id))
127   Если (Binding->IsValid())
129     Объявляет — bool bUseCachedBinding = true;
130     Ветка препроцессора — #if WITH_EDITOR
131       Если (bForce && CompiledBinding)
136         Если (Binding->Pin()->SerialNumber <= CompiledBinding->SerialNumber)
138           Записывает в bUseCachedBinding значение false
139           Записывает в CompiledBindingSerialNumber значение CompiledBinding->SerialNumber + 1
140           Вызывает CompiledBindingCache.Remove(Id)
145     Если (bUseCachedBinding)
147       Записывает в CompiledBinding значение Binding->Pin()
149       Ветка препроцессора — #if WITH_EDITOR
150         Перебор — for (const UStruct* Dependency : CompiledBinding->Dependencies)
152           Вызывает Owner->AddCompileDependency(Dependency)
155       Завершает вызов без значения
161 Объявляет — TSharedPtr<UE::Chooser::FCompiledBinding> NewCompiledBinding = MakeShared<UE::Chooser::FCompiledBinding>();
162 Объявляет — UE::Chooser::FCompiledBinding& OutCompiledBinding = *NewCompiledBinding.Get();
164 Записывает в OutCompiledBinding.TargetType значение StructType
165 Вызывает OutCompiledBinding.CompiledChain.SetNum(0)
166 Записывает в OutCompiledBinding.ContextIndex значение ContextIndex
168 Объявляет — const int PropertyChainLength = PropertyBindingChain.Num();
169 Объявляет — int CurrentOffset = 0;
170 Цикл — for(int PropertyChainIndex = 0; PropertyChainIndex < PropertyChainLength - 1; PropertyChainIndex++)
172   Ветка препроцессора — #if WITH_EDITOR
173     Вызывает Owner->AddCompileDependency(StructType)
174     Вызывает OutCompiledBinding.Dependencies.AddUnique(StructType)
177   Объявляет — bool bFound = false;
178   Если (const FStructProperty* StructProperty = FindFProperty<FStructProperty>(StructType, PropertyBindingChain[PropertyChainIndex]))
180     Записывает в bFound значение true
182     Обновляет CurrentOffset операцией += с StructProperty->GetOffset_ForInternal()
183     Записывает в StructType значение StructProperty->Struct
185   Иначе
185     Если (const FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(StructType, PropertyBindingChain[PropertyChainIndex]))
187       Записывает в bFound значение true
189       Обновляет CurrentOffset операцией += с ObjectProperty->GetOffset_ForInternal()
190       Вызывает OutCompiledBinding.CompiledChain.Add(UE::Chooser::FCompiledBindingElement(CurrentOffset))
191       Записывает в StructType значение ObjectProperty->PropertyClass
193       Записывает в CurrentOffset значение 0
196     Иначе
196       Если (const UClass* ClassType = Cast<const UClass>(StructType))
198         Если (UFunction* Function = ClassType->FindFunctionByName(PropertyBindingChain[PropertyChainIndex]))
200           Записывает в bFound значение true
201           Вызывает ensure(CurrentOffset == 0)
202           Вызывает OutCompiledBinding.CompiledChain.Add(UE::Chooser::FCompiledBindingElement(Function))
203           Записывает в StructType значение CastField<FObjectProperty>(Function->GetReturnProperty())->PropertyClass
207   Если (!bFound)
209     Ветка препроцессора — #if WITH_EDITORONLY_DATA
210       Записывает в CompileMessage значение FText::Format(LOCTEXT("Property Not Found", "Property/Function: {0} not Found on Class/Struct: {1}"), FText::FromName(PropertyBindingChain[PropertyChainIndex]), StructType->GetDisplayNameText())
212     Вызывает UE_ASSET_LOG(LogChooser, Error, Owner->GetContextOwnerAsset(), TEXT("Property/Function: %s not Found on Class/Struct %s"), *PropertyBindingChain[PropertyChainIndex].ToString(), *StructType->GetName())
213     Записывает в CompiledBinding значение nullptr
214     Завершает вызов без значения
218 Объявляет — bool bFound = false;
219 Если (PropertyBindingChain.IsEmpty() && IsBoundToRoot)
222   Вызывает OutCompiledBinding.CompiledChain.Add(UE::Chooser::FCompiledBindingElement(0))
224   Если (const FContextObjectTypeStruct* StructContext = ContextData[ContextIndex].GetPtr<FContextObjectTypeStruct>())
226     Записывает в OutCompiledBinding.StructType значение StructContext->Struct
228   Записывает в bFound значение true
230 Иначе
232   Ветка препроцессора — #if WITH_EDITOR
233     Вызывает Owner->AddCompileDependency(StructType)
234     Вызывает OutCompiledBinding.Dependencies.AddUnique(StructType)
237   Если (const FProperty* BaseProperty = FindFProperty<FProperty>(StructType, PropertyBindingChain.Last()))
239     Записывает в bFound значение true
242     Обновляет CurrentOffset операцией += с BaseProperty->GetOffset_ForInternal()
243     Вызывает OutCompiledBinding.CompiledChain.Add(UE::Chooser::FCompiledBindingElement(CurrentOffset))
245     Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(BaseProperty))
247       Записывает в OutCompiledBinding.CompiledChain.Last().Mask значение BoolProperty->GetFieldMask()
248       Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Bool
250     Если (BaseProperty->IsA<FFloatProperty>())
252       Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Float
254     Иначе
254       Если (BaseProperty->IsA<FDoubleProperty>())
256         Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Double
258       Иначе
258         Если (BaseProperty->IsA<FIntProperty>())
260           Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Int32
262         Иначе
262           Если (BaseProperty->IsA<FSoftObjectProperty>())
264             Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::SoftObjectRef
266           Иначе
266             Если (BaseProperty->IsA<FStructProperty>())
268               Записывает в OutCompiledBinding.StructType значение CastField<FStructProperty>(BaseProperty)->Struct
271   Иначе
274     Если (const UClass* ClassType = Cast<const UClass>(StructType))
276       Если (UFunction* Function = ClassType->FindFunctionByName(PropertyBindingChain.Last()))
278         Записывает в bFound значение true
280         Объявляет — const FProperty* ReturnProperty = Function->GetReturnProperty();
281         Вызывает OutCompiledBinding.CompiledChain.Add(UE::Chooser::FCompiledBindingElement(Function))
282         Если (ReturnProperty->IsA<FFloatProperty>())
284           Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Float
286         Иначе
286           Если (ReturnProperty->IsA<FDoubleProperty>())
288             Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Double
290           Иначе
290             Если (ReturnProperty->IsA<FIntProperty>())
292               Записывает в OutCompiledBinding.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Int32
299 Если (bFound)
301   Объявляет — FScopeLock Lock(&CompiledBindingCacheLock);
302   Ветка препроцессора — #if WITH_EDITORONLY_DATA
303     Записывает в NewCompiledBinding->SerialNumber значение CompiledBindingSerialNumber
305   Вызывает CompiledBindingCache.Add(Id, NewCompiledBinding)
306   Записывает в CompiledBinding значение NewCompiledBinding
308 Иначе
310   Ветка препроцессора — #if WITH_EDITORONLY_DATA
311     Записывает в CompileMessage значение FText::Format(LOCTEXT("Property Not Found", "Property/Function: {0} not Found on Class/Struct: {1}"), FText::FromName(PropertyBindingChain.Last()), StructType->GetDisplayNameText())
313   Вызывает UE_ASSET_LOG(LogChooser, Error, Owner->GetContextOwnerAsset(), TEXT("Property/Function: %s not Found on Class/Struct %s"), *PropertyBindingChain.Last().ToString(), *StructType->GetName())
314   Записывает в CompiledBinding значение nullptr
```

<a id="sym-123278"></a>

## FChooserEnumPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 319 · function

```
void FChooserEnumPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

AST · строки 319–329

```
321 Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property))
323   Записывает в Enum значение EnumProperty->GetEnum()
325 Иначе
325   Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property))
327     Записывает в Enum значение ByteProperty->Enum
```

<a id="sym-123279"></a>

## FChooserObjectPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 331 · function

```
void FChooserObjectPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

AST · строки 331–337

```
333 Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
335   Записывает в AllowedClass значение ObjectProperty->PropertyClass
```

<a id="sym-123280"></a>

## FChooserStructPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 339 · function

```
void FChooserStructPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

AST · строки 339–362

```
341 Записывает в StructType значение nullptr
343 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
345   Записывает в StructType значение StructProperty->Struct
347 Иначе
347   Если (this->IsBoundToRoot)
350     Если (HasContext)
352       Объявляет — TConstArrayView<FInstancedStruct> ContextData = HasContext->GetContextData();
353       Если (ContextData.IsValidIndex(ContextIndex))
355         Если (const FContextObjectTypeStruct* StructContext = ContextData[ContextIndex].GetPtr<FContextObjectTypeStruct>())
357           Записывает в StructType значение StructContext->Struct
```

<a id="sym-123281"></a>

## UE::Chooser::RuntimeValidateContext

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 369 · function

```
void UE::Chooser::RuntimeValidateContext(const UObject * Chooser,const TArray<FInstancedStruct> & ContextData,FChooserEvaluationContext & Context)
```

AST · строки 369–477

```
371 Если (!CVarEnableDetailedWarnings.GetValueOnAnyThread())
373   Завершает вызов без значения
376 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ValidateChooserContext)
377 Объявляет — int ContextNum = ContextData.Num();
378 Цикл — for (int i = 0; i < ContextNum; i++)
380   Объявляет — const FContextObjectTypeClass* ExpectedClassType = ContextData[i].GetPtr<FContextObjectTypeClass>();
381   Объявляет — const FContextObjectTypeStruct* ExpectedStructType = ContextData[i].GetPtr<FContextObjectTypeStruct>();
383   Если (ExpectedClassType)
385     Если (ExpectedClassType->Class)
387       Если (Context.Params.IsValidIndex(i) && Context.Params[i].IsValid())
389         Если (FChooserEvaluationInputObject* InputObjectParam = Context.Params[i].GetPtr<FChooserEvaluationInputObject>())
391           Если (InputObjectParam->Object)
393             Если (!InputObjectParam->Object->GetClass()->IsChildOf(ExpectedClassType->Class))
395               Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an object of type %ls, but an object of type %ls was passed in.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedClassType->Class->GetName()), ToCStr(InputObjectParam->Object->GetClass()->GetName()))
399           Иначе
401             Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an object of type %ls, but null was passed in.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedClassType->Class->GetName()))
406         Иначе
408           Если (Context.Params[i].GetScriptStruct())
410             Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an object of type %ls, but was passed a struct of type %ls.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedClassType->Class->GetName()), ToCStr(Context.Params[i].GetScriptStruct()->GetName()))
413           Иначе
416             Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an object of type %ls, but was passed a null struct param", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedClassType->Class->GetName()))
421       Иначе
423         Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an object of type %ls, but nothing was passed in.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedClassType->Class->GetName()))
428   Иначе
428     Если (ExpectedStructType)
430       Если (ExpectedStructType->Struct)
432         Если (Context.Params.IsValidIndex(i) && Context.Params[i].IsValid())
434           Если (FChooserEvaluationInputObject* InputObjectParam = Context.Params[i].GetPtr<FChooserEvaluationInputObject>())
436             Если (InputObjectParam->Object)
438               Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an struct of type %ls, but was passed a object of type %ls.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedStructType->Struct->GetName()), ToCStr(InputObjectParam->Object->GetClass()->GetName()))
441             Иначе
443               Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an struct of type %ls, but was passed a null object.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedStructType->Struct->GetName()))
447           Иначе
449             Если (Context.Params[i].GetScriptStruct() != ExpectedStructType->Struct)
451               Если (Context.Params[i].GetScriptStruct())
453                 Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an struct of type %ls, but was passed a struct of type %ls.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedStructType->Struct->GetName()), ToCStr(Context.Params[i].GetScriptStruct()->GetName()))
456               Иначе
458                 Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an struct of type %ls, but was passed a null struct parameter.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedStructType->Struct->GetName()))
464         Иначе
466           Вызывает UE_LOGF(LogChooser, Error, "Chooser Table: %ls ContextData entry %d expects an struct of type %ls, but nothing was passed in.", ToCStr(Chooser->GetName()), i, ToCStr(ExpectedStructType->Struct->GetName()))
471     Иначе
```

<a id="sym-123282"></a>

## UE::Chooser::ResolveCompiledPropertyChain

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 480 · function

```
bool UE::Chooser::ResolveCompiledPropertyChain(FChooserEvaluationContext & Context,const FChooserPropertyBinding & Binding,FResolvedPropertyChainResult & Result)
```

AST · строки 480–565

```
482 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Chooser_ResolveCompiledPropertyChain)
484 Объявляет — const UStruct* InputType = nullptr;
485 Объявляет — uint8* Container = nullptr;
487 Если (!Binding.CompiledBinding.IsValid())
489   Возвращает false
492 Объявляет — const FCompiledBinding& CompiledBinding = *Binding.CompiledBinding.Get();
494 Если (!Context.Params.IsValidIndex(CompiledBinding.ContextIndex))
496   Вызывает UE_LOGF(LogChooser, Error, "Invalid Index {%d} while resolving compiled property chain.", CompiledBinding.ContextIndex)
497   Возвращает false
500 Если (FChooserEvaluationInputObject* ObjectInput = Context.Params[CompiledBinding.ContextIndex].GetPtr<FChooserEvaluationInputObject>())
502   Объявляет — UObject* Object = ObjectInput->Object.Get();
503   Записывает в Container значение reinterpret_cast<uint8*>(Object)
504   Если (Object)
506     Записывает в InputType значение Object->GetClass()
509 Иначе
511   Записывает в Container значение Context.Params[CompiledBinding.ContextIndex].GetMemory()
512   Записывает в InputType значение Context.Params[CompiledBinding.ContextIndex].GetScriptStruct()
515 Если (Container == nullptr || InputType == nullptr)
517   Возвращает false
520 Если (!InputType->IsChildOf(CompiledBinding.TargetType))
522   Вызывает UE_LOGF(LogChooser, Error, "Property Binding compiled for type: {%ls} is being evaluated on incompatible type: {%ls}.", ToCStr(CompiledBinding.TargetType->GetName()), ToCStr(InputType->GetName()))
523   Возвращает false
526 Цикл — for (int i = 0; i<CompiledBinding.CompiledChain.Num() - 1; i++)
528   Если (Container)
530     Объявляет — const FCompiledBindingElement& Element = CompiledBinding.CompiledChain[i];
531     Если (!Element.bIsFunction)
533       Записывает в Container значение *reinterpret_cast<uint8**>(Container + CompiledBinding.CompiledChain[i].Offset)
535     Иначе
537       Объявляет — UObject* Object = reinterpret_cast<UObject*>(Container);
538       Если (Element.Function->IsNative())
540         Объявляет — FFrame Stack(Object, Element.Function, nullptr, nullptr, Element.Function->ChildProperties);
541         Вызывает Element.Function->Invoke(Object, Stack, &Container)
543       Иначе
545         Вызывает Object->ProcessEvent(Element.Function, &Container)
551 Записывает в Result.Container значение Container
552 Объявляет — const FCompiledBindingElement& Last = CompiledBinding.CompiledChain.Last();
553 Если (Last.bIsFunction)
555   Записывает в Result.Function значение Last.Function
557 Иначе
559   Записывает в Result.PropertyOffset значение Last.Offset
560   Записывает в Result.Mask значение Last.Mask
562 Записывает в Result.PropertyType значение CompiledBinding.PropertyType
563 Записывает в Result.StructType значение CompiledBinding.StructType
564 Возвращает true
```

<a id="sym-123283"></a>

## UE::Chooser::ResolvePropertyChain

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 567 · function

```
bool UE::Chooser::ResolvePropertyChain(uint8 * Container,const UStruct * & StructType,const FChooserPropertyBinding & PropertyBinding,FResolvedPropertyChainResult & Result)
```

AST · строки 567–707

```
569 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Chooser_ResolvePropertyChain)
571 Если (PropertyBinding.PropertyBindingChain.Num() == 0)
573   Если (PropertyBinding.IsBoundToRoot)
575     Записывает в Result.Container значение Container
576     Записывает в Result.StructType значение StructType
577     Возвращает true
579   Иначе
581     Возвращает false
585 Объявляет — const int PropertyChainLength = PropertyBinding.PropertyBindingChain.Num();
586 Цикл — for(int PropertyChainIndex = 0; PropertyChainIndex < PropertyChainLength - 1; PropertyChainIndex++)
588   Если (const FStructProperty* StructProperty = FindFProperty<FStructProperty>(StructType, PropertyBinding.PropertyBindingChain[PropertyChainIndex]))
590     Записывает в StructType значение StructProperty->Struct
591     Записывает в Container значение StructProperty->ContainerPtrToValuePtr<uint8>(Container)
593   Иначе
593     Если (const FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(StructType, PropertyBinding.PropertyBindingChain[PropertyChainIndex]))
595       Записывает в StructType значение ObjectProperty->PropertyClass
596       Записывает в Container значение static_cast<uint8*>(*ObjectProperty->ContainerPtrToValuePtr<TObjectPtr<UObject>>(Container))
597       Если (Container == nullptr)
599         Возвращает false
602     Иначе
605       Если (const UClass* ClassType = Cast<const UClass>(StructType))
607         Если (UFunction* Function = ClassType->FindFunctionByName(PropertyBinding.PropertyBindingChain[PropertyChainIndex]))
609           Объявляет — UObject* Object = reinterpret_cast<UObject*>(Container);
610           Если (Function->IsNative())
612             Объявляет — FFrame Stack(Object, Function, nullptr, nullptr, Function->ChildProperties);
613             Вызывает Function->Invoke(Object, Stack, &Container)
615           Иначе
617             Вызывает Object->ProcessEvent(Function, &Container)
620           Если (Container == nullptr)
622             Возвращает false
624           Иначе
626             Записывает в StructType значение reinterpret_cast<UObject*>(Container)->GetClass()
629         Иначе
631           Возвращает false
634       Иначе
636         Возвращает false
642 Объявляет — bool bFound = false;
644 Если (const FProperty* BaseProperty = FindFProperty<FProperty>(StructType, PropertyBinding.PropertyBindingChain.Last()))
646   Записывает в bFound значение true
648   Записывает в Result.Container значение Container
649   Записывает в Result.PropertyOffset значение BaseProperty->GetOffset_ForInternal()
651   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(BaseProperty))
653     Записывает в Result.Mask значение BoolProperty->GetFieldMask()
654     Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Bool
656   Если (BaseProperty->IsA<FFloatProperty>())
658     Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Float
660   Иначе
660     Если (BaseProperty->IsA<FDoubleProperty>())
662       Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Double
664     Иначе
664       Если (BaseProperty->IsA<FIntProperty>())
666         Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Int32
668       Иначе
668         Если (BaseProperty->IsA<FSoftObjectProperty>())
670           Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::SoftObjectRef
672         Иначе
672           Если (BaseProperty->IsA<FStructProperty>())
674             Записывает в Result.StructType значение CastField<FStructProperty>(BaseProperty)->Struct
677 Иначе
680   Если (const UClass* ClassType = Cast<const UClass>(StructType))
682     Если (UFunction* Function = ClassType->FindFunctionByName(PropertyBinding.PropertyBindingChain.Last()))
684       Записывает в bFound значение true
686       Записывает в Result.Container значение Container
687       Записывает в Result.Function значение Function
689       Объявляет — const FProperty* ReturnProperty = Function->GetReturnProperty();
690       Если (ReturnProperty->IsA<FFloatProperty>())
692         Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Float
694       Иначе
694         Если (ReturnProperty->IsA<FDoubleProperty>())
696           Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Double
698         Иначе
698           Если (ReturnProperty->IsA<FIntProperty>())
700             Записывает в Result.PropertyType значение UE::Chooser::EChooserPropertyAccessType::Int32
706 Возвращает bFound
```

<a id="sym-123284"></a>

## UE::Chooser::ResolvePropertyChain

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 709 · function

```
bool UE::Chooser::ResolvePropertyChain(FChooserEvaluationContext & Context,const FChooserPropertyBinding & PropertyBinding,FResolvedPropertyChainResult & Result)
```

AST · строки 709–753

```
711 Объявляет — bool bUseCompiledChain = PropertyBinding.CompiledBinding.IsValid();
713 Ветка препроцессора — #if WITH_EDITOR
714   Если (!CVarUseCompiledPropertyChainsInEditor.GetValueOnAnyThread())
716     Записывает в bUseCompiledChain значение false
720 Если (bUseCompiledChain)
722   Возвращает ResolveCompiledPropertyChain(Context,PropertyBinding,Result)
725 Если (Context.Params.IsValidIndex(PropertyBinding.ContextIndex))
727   Объявляет — uint8* Container = nullptr;
728   Объявляет — const UStruct* StructType = nullptr;
729   Если (FChooserEvaluationInputObject* ObjectParam = Context.Params[PropertyBinding.ContextIndex].GetPtr<FChooserEvaluationInputObject>())
731     Записывает в Container значение static_cast<uint8*>(ObjectParam->Object)
732     Если (Container)
734       Записывает в StructType значение ObjectParam->Object->GetClass()
737   Иначе
739     Записывает в Container значение Context.Params[PropertyBinding.ContextIndex].GetMemory()
740     Записывает в StructType значение Context.Params[PropertyBinding.ContextIndex].GetScriptStruct()
744   Если (Container == nullptr || StructType == nullptr)
746     Возвращает false
749   Возвращает ResolvePropertyChain(Container, StructType, PropertyBinding, Result)
752 Возвращает false
```

<a id="sym-123285"></a>

## UE::Chooser::CopyPropertyChain

Plugins/Chooser/Source/Chooser/Private/ChooserPropertyAccess.cpp, строка 757 · function

```
void UE::Chooser::CopyPropertyChain(const TArray<FBindingChainElement> & InBindingChain,FChooserPropertyBinding & OutPropertyBinding)
```

AST · строки 757–776

```
759 Вызывает OutPropertyBinding.PropertyBindingChain.Empty()
761 Если (InBindingChain.Num() == 0)
763   Записывает в OutPropertyBinding.ContextIndex значение -1
765 Иначе
767   Записывает в OutPropertyBinding.ContextIndex значение InBindingChain[0].ArrayIndex
770 Цикл — for (int32 i = 1; i < InBindingChain.Num(); ++i)
772   Вызывает OutPropertyBinding.PropertyBindingChain.Emplace(InBindingChain[i].Field.GetFName())
775 Записывает в OutPropertyBinding.IsBoundToRoot значение (InBindingChain.Num()==1)
```

<a id="sym-123286"></a>

## UChooserSignature::UChooserSignature

Plugins/Chooser/Source/Chooser/Private/ChooserSignature.cpp, строка 6 · function

```
UChooserSignature::UChooserSignature(const FObjectInitializer & Initializer)
```

AST · строки 6–10

```
7 Инициализирует — : Super(Initializer)
8 Пустое тело функции.
```

<a id="sym-123287"></a>

## __anon681dad770111::GetContextObject

Plugins/Chooser/Source/Chooser/Private/ChooserTrace.cpp, строка 31 · function

```
UObject * __anon681dad770111::GetContextObject(const FChooserEvaluationContext & Context)
```

AST · строки 31–41

```
33 Перебор — for (const FStructView& ContextEntry : Context.Params)
35   Если (const FChooserEvaluationInputObject* ContextObjectInput = ContextEntry.GetPtr<FChooserEvaluationInputObject>())
37     Возвращает ContextObjectInput->Object
40 Возвращает nullptr
```

<a id="sym-123288"></a>

## FChooserTrace::OutputChooserValueArchive

Plugins/Chooser/Source/Chooser/Private/ChooserTrace.cpp, строка 46 · function

```
void FChooserTrace::OutputChooserValueArchive(const FChooserEvaluationContext & Context,const TCHAR * InKey,const FBufferArchive & InValueArchive)
```

AST · строки 46–71

```
48 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(ChooserChannel);
50 Если (!bChannelEnabled || Context.DebuggingInfo.CurrentChooser == nullptr)
52   Завершает вызов без значения
55 Объявляет — const UObject* ContextObject = GetContextObject(Context);
57 Если (ContextObject == nullptr || CANNOT_TRACE_OBJECT(ContextObject->GetWorld()))
59   Завершает вызов без значения
62 Вызывает TRACE_OBJECT(Context.DebuggingInfo.CurrentChooser)
63 Вызывает TRACE_OBJECT(ContextObject)
65 Операция — UE_TRACE_LOG(Chooser, ChooserValue, ChooserChannel) << ChooserValue.RecordingTime(FObjectTrace::GetWorldElapsedTime(ContextObject->GetWorld())) << ChooserValue.ChooserId(FObjectTrace::GetObjectId(Context.DebuggingInfo.CurrentChooser)) << ChooserValue.OwnerId(FObjectTrace::GetObjectId(ContextObject)) << ChooserValue.Key(InKey) << ChooserValue.Value(InValueArchive.GetData(), InValueArchive.Num())
```

<a id="sym-123289"></a>

## FChooserTrace::OutputChooserEvaluation

Plugins/Chooser/Source/Chooser/Private/ChooserTrace.cpp, строка 73 · function

```
void FChooserTrace::OutputChooserEvaluation(const UObject * InChooser,const FChooserEvaluationContext & Context,int32 Index)
```

AST · строки 73–96

```
75 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(ChooserChannel);
76 Если (!bChannelEnabled || InChooser == nullptr)
78   Завершает вызов без значения
81 Объявляет — const UObject* ContextObject = GetContextObject(Context);
83 Если (ContextObject == nullptr || CANNOT_TRACE_OBJECT(ContextObject->GetWorld()))
85   Завершает вызов без значения
88 Вызывает TRACE_OBJECT(InChooser)
89 Вызывает TRACE_OBJECT(ContextObject)
91 Операция — UE_TRACE_LOG(Chooser, ChooserEvaluation2, ChooserChannel) << ChooserEvaluation2.RecordingTime(FObjectTrace::GetWorldElapsedTime(ContextObject->GetWorld())) << ChooserEvaluation2.ChooserId(FObjectTrace::GetObjectId(InChooser)) << ChooserEvaluation2.OwnerId(FObjectTrace::GetObjectId(ContextObject)) << ChooserEvaluation2.SelectedIndices(&Index, 1)
```

<a id="sym-123290"></a>

## FChooserTrace::OutputChooserEvaluation

Plugins/Chooser/Source/Chooser/Private/ChooserTrace.cpp, строка 98 · function

```
void FChooserTrace::OutputChooserEvaluation(const UObject * InChooser,const FChooserEvaluationContext & Context,const FChooserIndexArray & SelectedIndexArray)
```

AST · строки 98–136

```
100 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(ChooserChannel);
101 Если (!bChannelEnabled || InChooser == nullptr)
103   Завершает вызов без значения
106 Объявляет — const UObject* ContextObject = GetContextObject(Context);
108 Если (ContextObject == nullptr || CANNOT_TRACE_OBJECT(ContextObject->GetWorld()))
110   Завершает вызов без значения
113 Вызывает TRACE_OBJECT(InChooser)
114 Вызывает TRACE_OBJECT(ContextObject)
116 Объявляет — TArray<int32> SelectedIndices;
117 Вызывает SelectedIndices.Reserve(FMath::Max(SelectedIndexArray.Num(), 1u))
118 Если (SelectedIndexArray.Num() == 0)
120   Вызывает SelectedIndices.Add(ChooserColumn_SpecialIndex_Fallback)
122 Иначе
124   Перебор — for(const FChooserIndexArray::FIndexData& IndexEntry : SelectedIndexArray)
126     Вызывает SelectedIndices.Add(IndexEntry.Index)
131 Операция — UE_TRACE_LOG(Chooser, ChooserEvaluation2, ChooserChannel) << ChooserEvaluation2.RecordingTime(FObjectTrace::GetWorldElapsedTime(ContextObject->GetWorld())) << ChooserEvaluation2.ChooserId(FObjectTrace::GetObjectId(InChooser)) << ChooserEvaluation2.OwnerId(FObjectTrace::GetObjectId(ContextObject)) << ChooserEvaluation2.SelectedIndices(&SelectedIndices[0], SelectedIndices.Num())
```

<a id="sym-123291"></a>

## FBoolCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 9 · function

```
bool FBoolCVarProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

AST · строки 9–20

```
11 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
12 Если (Variable)
14   Записывает в OutResult значение Variable->GetBool()
15   Возвращает true
18 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
19 Возвращает false
```

<a id="sym-123292"></a>

## FBoolCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 22 · function

```
bool FBoolCVarProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

AST · строки 22–33

```
24 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
25 Если (Variable)
27   Вызывает Variable->Set(InValue)
28   Возвращает true
31 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
32 Возвращает false
```

<a id="sym-123293"></a>

## FBoolCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 35 · function

```
void FBoolCVarProperty::GetDisplayName(FText & OutName) const
```

AST · строки 35–38

```
37 Записывает в OutName значение FText::FromString(VariableName)
```

<a id="sym-123294"></a>

## FFloatCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 40 · function

```
bool FFloatCVarProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

AST · строки 40–51

```
42 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
43 Если (Variable)
45   Записывает в OutResult значение Variable->GetFloat()
46   Возвращает true
49 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
50 Возвращает false
```

<a id="sym-123295"></a>

## FFloatCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 53 · function

```
bool FFloatCVarProperty::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

AST · строки 53–64

```
55 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
56 Если (Variable)
58   Вызывает Variable->Set(static_cast<float>(InValue))
59   Возвращает true
62 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
63 Возвращает false
```

<a id="sym-123296"></a>

## FFloatCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 66 · function

```
void FFloatCVarProperty::GetDisplayName(FText & OutName) const
```

AST · строки 66–69

```
68 Записывает в OutName значение FText::FromString(VariableName)
```

<a id="sym-123297"></a>

## FEnumCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 71 · function

```
bool FEnumCVarProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

AST · строки 71–82

```
73 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
74 Если (Variable)
76   Записывает в OutResult значение Variable->GetInt()
77   Возвращает true
80 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
81 Возвращает false
```

<a id="sym-123298"></a>

## FEnumCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 84 · function

```
bool FEnumCVarProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

AST · строки 84–95

```
86 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
87 Если (Variable)
89   Вызывает Variable->Set(InValue)
90   Возвращает true
93 Вызывает UE_LOGF(LogChooser, Warning, "Failed to find console variable '%ls'.", *VariableName)
94 Возвращает false
```

<a id="sym-123299"></a>

## FEnumCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.cpp, строка 97 · function

```
void FEnumCVarProperty::GetDisplayName(FText & OutName) const
```

AST · строки 97–100

```
99 Записывает в OutName значение FText::FromString(VariableName)
```

<a id="sym-123300"></a>

## FBoolCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 20 · prototype

```
bool FBoolCVarProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123291)

<a id="sym-123301"></a>

## FBoolCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 21 · prototype

```
bool FBoolCVarProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123292)

<a id="sym-123302"></a>

## FBoolCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 22 · prototype

```
void FBoolCVarProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123293)

<a id="sym-123303"></a>

## FFloatCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 34 · prototype

```
bool FFloatCVarProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123294)

<a id="sym-123304"></a>

## FFloatCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 35 · prototype

```
bool FFloatCVarProperty::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123295)

<a id="sym-123305"></a>

## FFloatCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 36 · prototype

```
void FFloatCVarProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123296)

<a id="sym-123306"></a>

## FEnumCVarProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 52 · prototype

```
bool FEnumCVarProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123297)

<a id="sym-123307"></a>

## FEnumCVarProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 53 · prototype

```
bool FEnumCVarProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123298)

<a id="sym-123308"></a>

## FEnumCVarProperty::GetDisplayName

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 55 · prototype

```
void FEnumCVarProperty::GetDisplayName(FText & OutName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123299)

<a id="sym-123309"></a>

## FEnumCVarProperty::GetEnum

Plugins/Chooser/Source/Chooser/Private/ConsoleVariableParameters.h, строка 58 · function

```
const UEnum * FEnumCVarProperty::GetEnum() const
```

AST · строки 58–58

```
58 Возвращает Enum
```

<a id="sym-123310"></a>

## FEnumContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 13 · function

```
bool FEnumContextProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

Возвращает результат Binding.GetValue с аргументами Context, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Binding.GetValue(Context, OutResult)
```

<a id="sym-123311"></a>

## FEnumContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 18 · function

```
bool FEnumContextProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

Возвращает результат Binding.SetValue с аргументами Context, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Binding.SetValue(Context, InValue)
```

<a id="sym-123312"></a>

## FEnumColumn::FEnumColumn

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 23 · function

```
FEnumColumn::FEnumColumn()
```

AST · строки 23–28

```
25 Ветка препроцессора — #if WITH_EDITOR
26   Вызывает InputValue.InitializeAs(FEnumContextProperty::StaticStruct())
```

<a id="sym-123313"></a>

## FEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 30 · function

```
void FEnumColumn::PostLoad()
```

AST · строки 30–69

```
32 Вызывает Super::PostLoad()
34 Если (InputValue.IsValid())
36   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Объявляет — const UEnum* Enum = nullptr;
41   Если (InputValue.IsValid())
43     Записывает в Enum значение InputValue.Get<FChooserParameterEnumBase>().GetEnum()
46   Перебор — for(FChooserEnumRowData& CellData : RowValues)
49     Если (CellData.CompareNotEqual_DEPRECATED)
51       Записывает в CellData.CompareNotEqual_DEPRECATED значение false
52       Записывает в CellData.Comparison значение EEnumColumnCellValueComparison::MatchNotEqual
55     Если (Enum)
57       Если (Enum->IsValidEnumName(CellData.ValueName))
59         Записывает в CellData.Value значение Enum->GetValueByName(CellData.ValueName)
61       Иначе
64         Записывает в CellData.ValueName значение Enum->GetNameByValue(CellData.Value)
```

<a id="sym-123314"></a>

## FChooserEnumRowData::Evaluate

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 71 · function

```
bool FChooserEnumRowData::Evaluate(const uint8 LeftHandSide) const
```

AST · строки 71–87

```
73 Выбор ветви — switch (Comparison)
75   Ветка EEnumColumnCellValueComparison::MatchEqual
76     Возвращает LeftHandSide == Value
78   Ветка EEnumColumnCellValueComparison::MatchNotEqual
79     Возвращает LeftHandSide != Value
81   Ветка EEnumColumnCellValueComparison::MatchAny
82     Возвращает true
84   Ветка default
85     Возвращает false
```

<a id="sym-123315"></a>

## FEnumColumn::Filter

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 89 · function

```
void FEnumColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 89–121

```
91 Объявляет — uint8 Result = 0;
92 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterEnumBase>().GetValue(Context, Result))
95   Ветка препроцессора — #if WITH_EDITOR
96     Если (Context.DebuggingInfo.bCurrentDebugTarget)
98       Записывает в TestValue значение Result
102   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result)
104   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
106     Если (RowValues.IsValidIndex(IndexData.Index))
108       Объявляет — const FChooserEnumRowData& RowValue = RowValues[IndexData.Index];
109       Если (RowValue.Evaluate(Result))
111         Вызывает IndexListOut.Push(IndexData)
116 Иначе
119   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123316"></a>

## FEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 124 · function

```
void FEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 124–141

```
126 Объявляет — FText DisplayName;
127 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
128 Объявляет — FName PropertyName("RowData",ColumnIndex);
131 Объявляет — FInstancedPropertyBag Struct;
132 Вызывает Struct.AddProperty("Value", EPropertyBagPropertyType::Enum, const_cast<UEnum*>(InputValue.Get<FChooserParameterEnumBase>().GetEnum()))
133 Вызывает Struct.SetValueEnum("Value", RowValues[RowIndex].Value, InputValue.Get<FChooserParameterEnumBase>().GetEnum())
134 Вызывает Struct.AddProperty("Comparison", EPropertyBagPropertyType::Enum, StaticEnum<EEnumColumnCellValueComparison>())
135 Вызывает Struct.SetValueEnum("Comparison", static_cast<uint8>(RowValues[RowIndex].Comparison), StaticEnum<EEnumColumnCellValueComparison>())
137 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, const_cast<UPropertyBag*>(Struct.GetPropertyBagStruct()));
138 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
139 Вызывает PropertyBag.AddProperties({PropertyDesc})
140 Вызывает PropertyBag.SetValueStruct(PropertyName, Struct.GetValue())
```

<a id="sym-123317"></a>

## FEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 143 · function

```
void FEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 143–169

```
145 Объявляет — FName PropertyName("RowData",ColumnIndex);
147 Объявляет — FInstancedPropertyBag Struct;
148 Вызывает Struct.AddProperty("Value", EPropertyBagPropertyType::Enum, InputValue.Get<FChooserParameterEnumBase>().GetEnum())
149 Вызывает Struct.AddProperty("Comparison", EPropertyBagPropertyType::Enum, StaticEnum<EEnumColumnCellValueComparison>())
151 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, const_cast<UPropertyBag*>(Struct.GetPropertyBagStruct()));
152 Если (FStructView* StructView = Result.TryGetValue())
154   Объявляет — const UScriptStruct* StructDefinition = StructView->GetScriptStruct();
155   Если (const FEnumProperty* ValueEnumProperty = CastField<FEnumProperty>(StructDefinition->FindPropertyByName("Value")))
157     Вызывает ValueEnumProperty->GetValue_InContainer(StructView->GetMemory(), &RowValues[RowIndex].Value)
159   Иначе
159     Если (const FByteProperty* ValueByteProperty = CastField<FByteProperty>(StructDefinition->FindPropertyByName("Value")))
161       Вызывает ValueByteProperty->GetValue_InContainer(StructView->GetMemory(), &RowValues[RowIndex].Value)
164   Если (const FEnumProperty* ComparisonProperty = CastField<FEnumProperty>(StructDefinition->FindPropertyByName("Comparison")))
166     Вызывает ComparisonProperty->GetValue_InContainer(StructView->GetMemory(), &RowValues[RowIndex].Comparison)
```

<a id="sym-123318"></a>

## FEnumColumn::EnumChanged

Plugins/Chooser/Source/Chooser/Private/EnumColumn.cpp, строка 171 · function

```
void FEnumColumn::EnumChanged(const UEnum * Enum)
```

AST · строки 171–191

```
173 Если (InputValue.IsValid())
175   Если (Enum == InputValue.Get<FChooserParameterEnumBase>().GetEnum())
177     Перебор — for(FChooserEnumRowData& CellData : RowValues)
179       Если (Enum->IsValidEnumName(CellData.ValueName))
181         Записывает в CellData.Value значение Enum->GetValueByName(CellData.ValueName)
183       Иначе
186         Записывает в CellData.ValueName значение Enum->GetNameByValue(CellData.Value)
```

<a id="sym-123319"></a>

## FFloatDistanceColumn::FFloatDistanceColumn

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 13 · function

```
FFloatDistanceColumn::FFloatDistanceColumn()
```

AST · строки 13–16

```
15 Вызывает InputValue.InitializeAs(FFloatContextProperty::StaticStruct())
```

<a id="sym-123320"></a>

## FFloatDistanceColumn::AutoPopulate

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 19 · function

```
void FFloatDistanceColumn::AutoPopulate(int32 RowIndex,UObject * OutputObject)
```

AST · строки 19–34

```
21 Если (AutoPopulator)
23   Если (RowValues.IsValidIndex(RowIndex) && !RowValues[RowIndex].DisableAutoPopulate)
25     Объявляет — float Result = 0.f;
26     Объявляет — bool Success = false;
27     Вызывает static_cast<UFloatAutoPopulator*>(AutoPopulator->GetDefaultObject())->NativeAutoPopulate(OutputObject, Success, Result)
28     Если (Success)
30       Записывает в RowValues[RowIndex].Value значение Result
```

<a id="sym-123321"></a>

## FFloatDistanceColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 36 · function

```
bool FFloatDistanceColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 36–65

```
38 Если (!bFilterOverMaxDistance)
41   Возвращает true
44 Если (RowValues.IsValidIndex(RowIndex))
46   Объявляет — const FChooserFloatDistanceRowData& RowValue = RowValues[RowIndex];
48   Если (bWrapInput)
50     Объявляет — double WrappedValue = FMath::Wrap(TestValue, MinValue, MaxValue);
51     Объявляет — double Distance = fabs(WrappedValue - RowValue.Value);
52     Если (Distance > 0.5 * MaxValue - MinValue)
54       Записывает в Distance значение MaxValue - MinValue - Distance
56     Возвращает Distance <= MaxDistance
58   Иначе
60     Возвращает fabs(TestValue - RowValue.Value) <= MaxDistance
64 Возвращает false
```

<a id="sym-123322"></a>

## FFloatDistanceColumn::EditorTestCost

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 68 · function

```
float FFloatDistanceColumn::EditorTestCost(int32 RowIndex) const
```

AST · строки 68–91

```
70 Если (RowValues.IsValidIndex(RowIndex))
72   Объявляет — const FChooserFloatDistanceRowData& RowValue = RowValues[RowIndex];
74   Если (bWrapInput)
76     Объявляет — double WrappedValue = FMath::Wrap(TestValue, MinValue, MaxValue);
77     Объявляет — double Distance = fabs(WrappedValue - RowValue.Value);
78     Если (Distance > 0.5 * MaxValue - MinValue)
80       Записывает в Distance значение MaxValue - MinValue - Distance
82     Возвращает FMath::Min(Distance / MaxDistance, 1.f)
84   Иначе
86     Возвращает FMath::Min(fabs(TestValue - RowValue.Value) / MaxDistance, 1.f)
90 Возвращает 0.0f
```

<a id="sym-123323"></a>

## FFloatDistanceColumn::Filter

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 95 · function

```
void FFloatDistanceColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 95–155

```
97 Объявляет — double Result = 0.0f;
98 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterFloatBase>().GetValue(Context, Result))
101   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result)
103   Ветка препроцессора — #if WITH_EDITOR
104     Если (Context.DebuggingInfo.bCurrentDebugTarget)
106       Записывает в TestValue значение Result
110   Если (bWrapInput)
112     Объявляет — double WrappedValue = FMath::Wrap(Result, MinValue, MaxValue);
113     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
115       Если (RowValues.Num() > static_cast<int>(IndexData.Index))
117         Объявляет — const FChooserFloatDistanceRowData& RowValue = RowValues[IndexData.Index];
119         Объявляет — double Distance = fabs(WrappedValue - RowValue.Value);
120         Если (Distance > 0.5 * MaxValue - MinValue)
122           Записывает в Distance значение MaxValue - MinValue - Distance
125         Если (!bFilterOverMaxDistance || Distance < MaxDistance)
127           Объявляет — float Cost = FMath::Min(Distance / MaxDistance, 1.0);
128           Вызывает IndexListOut.Push({IndexData.Index, IndexData.Cost + CostMultiplier * Cost})
133   Иначе
135     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
137       Если (RowValues.IsValidIndex(IndexData.Index))
139         Объявляет — const FChooserFloatDistanceRowData& RowValue = RowValues[IndexData.Index];
140         Объявляет — double Distance = fabs(Result - RowValue.Value);
141         Если (!bFilterOverMaxDistance || Distance < MaxDistance)
143           Объявляет — float Cost = FMath::Min(Distance / MaxDistance, 1.0);
144           Вызывает IndexListOut.Push({IndexData.Index, IndexData.Cost + CostMultiplier * Cost})
150 Иначе
153   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123324"></a>

## FFloatDistanceColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 158 · function

```
void FFloatDistanceColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 158–168

```
160 Объявляет — FText DisplayName;
161 Вызывает InputValue.Get<FChooserParameterFloatBase>().GetDisplayName(DisplayName)
162 Объявляет — FName PropertyName("RowData", ColumnIndex);
163 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserFloatDistanceRowData::StaticStruct());
164 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
165 Вызывает PropertyBag.AddProperties({PropertyDesc})
167 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123325"></a>

## FFloatDistanceColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/FloatDistanceColumn.cpp, строка 170 · function

```
void FFloatDistanceColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 170–179

```
172 Объявляет — FName PropertyName("RowData", ColumnIndex);
174 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserFloatDistanceRowData::StaticStruct());
175 Если (FStructView* StructView = Result.TryGetValue())
177   Записывает в RowValues[RowIndex] значение StructView->Get<FChooserFloatDistanceRowData>()
```

<a id="sym-123326"></a>

## FFloatContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 12 · function

```
bool FFloatContextProperty::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

Возвращает результат Binding.SetValue с аргументами Context, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Binding.SetValue(Context, InValue)
```

<a id="sym-123327"></a>

## FFloatContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 17 · function

```
bool FFloatContextProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

Возвращает результат Binding.GetValue с аргументами Context, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Binding.GetValue(Context, OutResult)
```

<a id="sym-123328"></a>

## FFloatRangeColumn::FFloatRangeColumn

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 22 · function

```
FFloatRangeColumn::FFloatRangeColumn()
```

AST · строки 22–25

```
24 Вызывает InputValue.InitializeAs(FFloatContextProperty::StaticStruct())
```

<a id="sym-123329"></a>

## FFloatRangeColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 28 · function

```
bool FFloatRangeColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 28–52

```
30 Если (RowValues.IsValidIndex(RowIndex))
32   Объявляет — const FChooserFloatRangeRowData& RowValue = RowValues[RowIndex];
34   Если (bWrapInput)
36     Объявляет — double TestResult = FMath::Wrap(TestValue, MinValue, MaxValue);
37     Если (RowValue.Max < RowValue.Min)
39       Возвращает (RowValue.bNoMin || TestResult >= RowValue.Min) || (RowValue.bNoMax || TestResult <= RowValue.Max)
41     Иначе
43       Возвращает (RowValue.bNoMin || TestResult >= RowValue.Min) && (RowValue.bNoMax || TestResult <= RowValue.Max)
46   Иначе
48     Возвращает (RowValue.bNoMin || TestValue >= RowValue.Min) && (RowValue.bNoMax || TestValue <= RowValue.Max)
51 Возвращает false
```

<a id="sym-123330"></a>

## FFloatRangeColumn::Filter

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 55 · function

```
void FFloatRangeColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 55–114

```
57 Объявляет — double Result = 0.0f;
58 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterFloatBase>().GetValue(Context, Result))
61   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result)
63   Ветка препроцессора — #if WITH_EDITOR
64     Если (Context.DebuggingInfo.bCurrentDebugTarget)
66       Записывает в TestValue значение Result
70   Если (bWrapInput)
72     Записывает в Result значение FMath::Wrap(Result, MinValue, MaxValue)
74     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
76       Если (RowValues.Num() > static_cast<int>(IndexData.Index))
78         Объявляет — const FChooserFloatRangeRowData& RowValue = RowValues[IndexData.Index];
79         Если (RowValue.Max < RowValue.Min)
81           Если ((RowValue.bNoMin || Result >= RowValue.Min) || (RowValue.bNoMax || Result <= RowValue.Max))
83             Вызывает IndexListOut.Push(IndexData)
86         Иначе
86           Если ((RowValue.bNoMin || Result >= RowValue.Min) && (RowValue.bNoMax || Result <= RowValue.Max))
88             Вызывает IndexListOut.Push(IndexData)
93   Иначе
95     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
97       Если (RowValues.Num() > static_cast<int>(IndexData.Index))
99         Объявляет — const FChooserFloatRangeRowData& RowValue = RowValues[IndexData.Index];
100         Если ((RowValue.bNoMin || Result >= RowValue.Min) && (RowValue.bNoMax || Result <= RowValue.Max))
102           Вызывает IndexListOut.Push(IndexData)
109 Иначе
112   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123331"></a>

## FFloatRangeColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 117 · function

```
void FFloatRangeColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 117–127

```
119 Объявляет — FText DisplayName;
120 Вызывает InputValue.Get<FChooserParameterFloatBase>().GetDisplayName(DisplayName)
121 Объявляет — FName PropertyName("RowData", ColumnIndex);
122 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserFloatRangeRowData::StaticStruct());
123 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
124 Вызывает PropertyBag.AddProperties({PropertyDesc})
126 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123332"></a>

## FFloatRangeColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/FloatRangeColumn.cpp, строка 129 · function

```
void FFloatRangeColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 129–138

```
131 Объявляет — FName PropertyName("RowData", ColumnIndex);
133 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserFloatRangeRowData::StaticStruct());
134 Если (FStructView* StructView = Result.TryGetValue())
136   Записывает в RowValues[RowIndex] значение StructView->Get<FChooserFloatRangeRowData>()
```

<a id="sym-123333"></a>

## FGameplayTagContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 13 · function

```
bool FGameplayTagContextProperty::GetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer * & OutResult) const
```

Возвращает результат Binding.GetValuePtr с аргументами Context, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Binding.GetValuePtr(Context, OutResult)
```

<a id="sym-123334"></a>

## FGameplayTagContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 18 · function

```
bool FGameplayTagContextProperty::SetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer & Value) const
```

Возвращает результат Binding.SetValue с аргументами Context, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Binding.SetValue(Context, Value)
```

<a id="sym-123335"></a>

## FGameplayTagColumn::FGameplayTagColumn

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 23 · function

```
FGameplayTagColumn::FGameplayTagColumn()
```

AST · строки 23–26

```
25 Вызывает InputValue.InitializeAs(FGameplayTagContextProperty::StaticStruct())
```

<a id="sym-123336"></a>

## FGameplayTagColumn::TestRow

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 28 · function

```
bool FGameplayTagColumn::TestRow(int32 RowIndex,const FGameplayTagContainer & Value) const
```

AST · строки 28–79

```
30 Если (RowValues.IsValidIndex(RowIndex))
32   Объявляет — bool bPasses = false;
34   Если (RowValues[RowIndex].IsEmpty())
37     Записывает в bPasses значение !bInvertMatchingLogic
39   Иначе
41     Объявляет — const FGameplayTagContainer* A;
42     Объявляет — const FGameplayTagContainer* B;
43     Если (TagMatchDirection == EGameplayTagMatchDirection::RowValueInInput)
45       Записывает в A значение &Value
46       Записывает в B значение &RowValues[RowIndex]
48     Иначе
50       Записывает в A значение &RowValues[RowIndex]
51       Записывает в B значение &Value
55     Если (TagMatchType == EGameplayContainerMatchType::All)
57       Если (bMatchExact ? A->HasAllExact(*B) : A->HasAll(*B))
59         Записывает в bPasses значение true
62     Иначе
64       Если (bMatchExact ? A->HasAnyExact(*B) : A->HasAny(*B))
66         Записывает в bPasses значение true
71   Если (bInvertMatchingLogic)
73     Записывает в bPasses значение !bPasses
76   Возвращает bPasses
78 Возвращает false
```

<a id="sym-123337"></a>

## FGameplayTagColumn::Filter

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 81 · function

```
void FGameplayTagColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 81–108

```
83 Объявляет — const FGameplayTagContainer* Result = nullptr;
84 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterGameplayTagBase>().GetValue(Context,Result))
86   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result->ToString())
88   Ветка препроцессора — #if WITH_EDITOR
89     Если (Context.DebuggingInfo.bCurrentDebugTarget)
91       Записывает в TestValue значение *Result
95   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
97     Если (TestRow(IndexData.Index, *Result))
99       Вызывает IndexListOut.Push(IndexData)
103 Иначе
106   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123338"></a>

## FGameplayTagColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 111 · function

```
void FGameplayTagColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 111–120

```
113 Объявляет — FText DisplayName;
114 Вызывает InputValue.Get<FChooserParameterGameplayTagBase>().GetDisplayName(DisplayName)
115 Объявляет — FName PropertyName("RowData",ColumnIndex);
116 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FGameplayTagContainer::StaticStruct());
117 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
118 Вызывает PropertyBag.AddProperties({PropertyDesc})
119 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123339"></a>

## FGameplayTagColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/GameplayTagColumn.cpp, строка 122 · function

```
void FGameplayTagColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 122–131

```
124 Объявляет — FName PropertyName("RowData", ColumnIndex);
126 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FGameplayTagContainer::StaticStruct());
127 Если (FStructView* StructView = Result.TryGetValue())
129   Записывает в RowValues[RowIndex] значение StructView->Get<FGameplayTagContainer>()
```

<a id="sym-123340"></a>

## FGameplayTagQueryColumn::FGameplayTagQueryColumn

Plugins/Chooser/Source/Chooser/Private/GameplayTagQueryColumn.cpp, строка 14 · function

```
FGameplayTagQueryColumn::FGameplayTagQueryColumn()
```

AST · строки 14–17

```
16 Вызывает InputValue.InitializeAs(FGameplayTagContextProperty::StaticStruct())
```

<a id="sym-123341"></a>

## FGameplayTagQueryColumn::TestRow

Plugins/Chooser/Source/Chooser/Private/GameplayTagQueryColumn.cpp, строка 19 · function

```
bool FGameplayTagQueryColumn::TestRow(int32 RowIndex,const FGameplayTagContainer & Value) const
```

AST · строки 19–26

```
21 Если (RowValues.IsValidIndex(RowIndex))
23   Возвращает RowValues[RowIndex].Matches(Value)
25 Возвращает false
```

<a id="sym-123342"></a>

## FGameplayTagQueryColumn::Filter

Plugins/Chooser/Source/Chooser/Private/GameplayTagQueryColumn.cpp, строка 28 · function

```
void FGameplayTagQueryColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 28–55

```
30 Объявляет — const FGameplayTagContainer* Result = nullptr;
31 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterGameplayTagBase>().GetValue(Context,Result))
33   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result->ToString())
35   Ветка препроцессора — #if WITH_EDITOR
36     Если (Context.DebuggingInfo.bCurrentDebugTarget)
38       Записывает в TestValue значение *Result
42   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
44     Если (TestRow(IndexData.Index, *Result))
46       Вызывает IndexListOut.Push(IndexData)
50 Иначе
53   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123343"></a>

## FGameplayTagQueryColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/GameplayTagQueryColumn.cpp, строка 58 · function

```
void FGameplayTagQueryColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 58–67

```
60 Объявляет — FText DisplayName;
61 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
62 Объявляет — FName PropertyName("RowData", ColumnIndex);
63 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FGameplayTagQuery::StaticStruct());
64 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
65 Вызывает PropertyBag.AddProperties({PropertyDesc})
66 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123344"></a>

## FGameplayTagQueryColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/GameplayTagQueryColumn.cpp, строка 69 · function

```
void FGameplayTagQueryColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 69–78

```
71 Объявляет — FName PropertyName("RowData", ColumnIndex);
73 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FGameplayTagQuery::StaticStruct());
74 Если (FStructView* StructView = Result.TryGetValue())
76   Записывает в RowValues[RowIndex] значение StructView->Get<FGameplayTagQuery>()
```

<a id="sym-123345"></a>

## FMultiEnumColumn::FMultiEnumColumn

Plugins/Chooser/Source/Chooser/Private/MultiEnumColumn.cpp, строка 11 · function

```
FMultiEnumColumn::FMultiEnumColumn()
```

AST · строки 11–16

```
13 Ветка препроцессора — #if WITH_EDITOR
14   Вызывает InputValue.InitializeAs(FEnumContextProperty::StaticStruct())
```

<a id="sym-123346"></a>

## FMultiEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Private/MultiEnumColumn.cpp, строка 18 · function

```
void FMultiEnumColumn::PostLoad()
```

AST · строки 18–26

```
20 Вызывает Super::PostLoad()
22 Если (InputValue.IsValid())
24   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123347"></a>

## FMultiEnumColumn::Filter

Plugins/Chooser/Source/Chooser/Private/MultiEnumColumn.cpp, строка 28 · function

```
void FMultiEnumColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 28–62

```
30 Объявляет — uint8 Result = 0;
31 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterEnumBase>().GetValue(Context, Result))
34   Ветка препроцессора — #if WITH_EDITOR
35     Если (Context.DebuggingInfo.bCurrentDebugTarget)
37       Записывает в TestValue значение Result
41   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result)
44   Объявляет — uint32 ResultBit = 1 << Result;
45   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
47     Если (RowValues.IsValidIndex(IndexData.Index))
49       Объявляет — const FChooserMultiEnumRowData& RowValue = RowValues[IndexData.Index];
50       Если (RowValue.Evaluate(ResultBit))
52         Вызывает IndexListOut.Push(IndexData)
57 Иначе
60   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123348"></a>

## FMultiEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/MultiEnumColumn.cpp, строка 65 · function

```
void FMultiEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 65–88

```
67 Объявляет — FText DisplayName;
68 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
69 Объявляет — FName PropertyName("RowData",ColumnIndex);
70 Если (const UEnum* Enum = InputValue.Get<FChooserParameterEnumBase>().GetEnum())
72   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagContainerType::Array, EPropertyBagPropertyType::Enum, Enum);
73   Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
74   Вызывает PropertyBag.AddProperties({PropertyDesc})
76   Объявляет — FPropertyBagArrayRef ArrayRef = PropertyBag.GetMutableArrayRef(PropertyName).GetValue();
78   Объявляет — int32 NumEnums = Enum->NumEnums();
79   Цикл — for(int32 i=0; i<NumEnums; i++)
81     Если (RowValues[RowIndex].Value & (1 << Enum->GetValueByIndex(i)))
83       Вызывает ArrayRef.AddValue()
84       Вызывает ArrayRef.SetValueEnum(ArrayRef.Num()-1,Enum->GetValueByIndex(i), Enum)
```

<a id="sym-123349"></a>

## FMultiEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/MultiEnumColumn.cpp, строка 90 · function

```
void FMultiEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 90–106

```
92 Объявляет — FName PropertyName("RowData",ColumnIndex);
94 Если (const UEnum* Enum = InputValue.Get<FChooserParameterEnumBase>().GetEnum())
96   Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> Result = PropertyBag.GetArrayRef(PropertyName);
97   Если (const FPropertyBagArrayRef* ArrayRef = Result.TryGetValue())
99     Записывает в RowValues[RowIndex].Value значение 0
100     Цикл — for(int32 i = 0; i<ArrayRef->Num(); i++)
102       Обновляет RowValues[RowIndex].Value операцией |= с (1 << ArrayRef->GetValueEnum(i, Enum).GetValue())
```

<a id="sym-123350"></a>

## FNameContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 14 · function

```
bool FNameContextProperty::GetValue(FChooserEvaluationContext & Context,FName & OutResult) const
```

AST · строки 14–28

```
16 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
17 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
19   Если (Result.Function == nullptr)
21     Объявляет — const FName* Name = reinterpret_cast<const FName*>(Result.Container + Result.PropertyOffset);
22     Записывает в OutResult значение *Name
23     Возвращает true
27 Возвращает false
```

<a id="sym-123351"></a>

## FNameContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 30 · function

```
bool FNameContextProperty::SetValue(FChooserEvaluationContext & Context,const FName & OutputName) const
```

AST · строки 30–44

```
32 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
33 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
35   Если (Result.Function == nullptr)
37     Объявляет — FName* Name = reinterpret_cast<FName*>(Result.Container + Result.PropertyOffset);
38     Записывает в *Name значение OutputName
39     Возвращает true
43 Возвращает false
```

<a id="sym-123352"></a>

## FChooserNameColumn::FChooserNameColumn

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 46 · function

```
FChooserNameColumn::FChooserNameColumn()
```

AST · строки 46–51

```
48 Ветка препроцессора — #if WITH_EDITOR
49   Вызывает InputValue.InitializeAs(FNameContextProperty::StaticStruct())
```

<a id="sym-123353"></a>

## FChooserNameRowData::Evaluate

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 53 · function

```
bool FChooserNameRowData::Evaluate(const FName & LeftHandSide) const
```

AST · строки 53–69

```
55 Выбор ветви — switch (Comparison)
57   Ветка ENameColumnCellValueComparison::MatchEqual
58     Возвращает LeftHandSide == Value
60   Ветка ENameColumnCellValueComparison::MatchNotEqual
61     Возвращает LeftHandSide != Value
63   Ветка ENameColumnCellValueComparison::MatchAny
64     Возвращает true
66   Ветка default
67     Возвращает false
```

<a id="sym-123354"></a>

## FChooserNameColumn::Filter

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 71 · function

```
void FChooserNameColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 71–103

```
73 Объявляет — FName Result;
74 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterNameBase>().GetValue(Context, Result))
77   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result.ToString())
79   Ветка препроцессора — #if WITH_EDITOR
80     Если (Context.DebuggingInfo.bCurrentDebugTarget)
82       Записывает в TestValue значение Result
86   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
88     Если (RowValues.IsValidIndex(IndexData.Index))
90       Объявляет — const FChooserNameRowData& RowValue = RowValues[IndexData.Index];
91       Если (RowValue.Evaluate(Result))
93         Вызывает IndexListOut.Push(IndexData)
98 Иначе
101   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123355"></a>

## FChooserNameColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 105 · function

```
void FChooserNameColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 105–117

```
107 Если (RowValues.IsValidIndex(RowIndex))
109   Объявляет — FText DisplayName;
110   Вызывает InputValue.Get<FChooserParameterNameBase>().GetDisplayName(DisplayName)
111   Объявляет — FName PropertyName("RowData",ColumnIndex);
112   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserNameRowData::StaticStruct());
113   Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
114   Вызывает PropertyBag.AddProperties({PropertyDesc})
115   Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123356"></a>

## FChooserNameColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/NameColumn.cpp, строка 119 · function

```
void FChooserNameColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 119–131

```
121 Объявляет — FName PropertyName("RowData", ColumnIndex);
123 Если (RowValues.IsValidIndex(RowIndex))
125   Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserNameRowData::StaticStruct());
126   Если (FStructView* StructView = Result.TryGetValue())
128     Записывает в RowValues[RowIndex] значение StructView->Get<FChooserNameRowData>()
```

<a id="sym-123357"></a>

## FAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Asset.cpp, строка 7 · function

```
UObject * FAssetChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 7–10

```
9 Возвращает Asset
```

<a id="sym-123358"></a>

## FAssetChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Asset.cpp, строка 12 · function

```
FObjectChooserBase::EIteratorStatus FAssetChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат Callback.Execute с аргументами Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Callback.Execute(Asset)
```

<a id="sym-123359"></a>

## FSoftAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Asset.cpp, строка 17 · function

```
void FSoftAssetChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

AST · строки 17–20

```
19 Записывает в Result значение Asset.ToSoftObjectPath()
```

<a id="sym-123360"></a>

## FSoftAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Asset.cpp, строка 22 · function

```
UObject * FSoftAssetChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

Возвращает результат Asset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Asset.Get()
```

<a id="sym-123361"></a>

## FSoftAssetChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Asset.cpp, строка 27 · function

```
FObjectChooserBase::EIteratorStatus FSoftAssetChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 27–30

```
29 Возвращает Callback.Execute(Asset.LoadSynchronous())
```

<a id="sym-123362"></a>

## FClassChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Class.cpp, строка 7 · function

```
UObject * FClassChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 7–10

```
9 Возвращает Class
```

<a id="sym-123363"></a>

## FClassChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Private/ObjectChooser_Class.cpp, строка 12 · function

```
FObjectChooserBase::EIteratorStatus FClassChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

Возвращает результат Callback.Execute с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Callback.Execute(Class)
```

<a id="sym-123364"></a>

## FObjectClassColumn::FObjectClassColumn

Plugins/Chooser/Source/Chooser/Private/ObjectClassColumn.cpp, строка 14 · function

```
FObjectClassColumn::FObjectClassColumn()
```

AST · строки 14–19

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Вызывает InputValue.InitializeAs(FObjectContextProperty::StaticStruct())
```

<a id="sym-123365"></a>

## FChooserObjectClassRowData::Evaluate

Plugins/Chooser/Source/Chooser/Private/ObjectClassColumn.cpp, строка 21 · function

```
bool FChooserObjectClassRowData::Evaluate(const UObject * LeftHandSide) const
```

AST · строки 21–45

```
23 Если (Value && LeftHandSide)
25   Выбор ветви — switch (Comparison)
27     Ветка EObjectClassColumnCellValueComparison::Equal
28       Возвращает LeftHandSide->GetClass() == Value.Get()
30     Ветка EObjectClassColumnCellValueComparison::NotEqual
31       Возвращает LeftHandSide->GetClass() != Value.Get()
33     Ветка EObjectClassColumnCellValueComparison::SubClassOf
34       Возвращает LeftHandSide->GetClass()->IsChildOf(Value.Get())
36     Ветка EObjectClassColumnCellValueComparison::NotSubClassOf
37       Возвращает !LeftHandSide->GetClass()->IsChildOf(Value.Get())
39     Ветка default
40       Возвращает false
44 Возвращает true
```

<a id="sym-123366"></a>

## FObjectClassColumn::Filter

Plugins/Chooser/Source/Chooser/Private/ObjectClassColumn.cpp, строка 47 · function

```
void FObjectClassColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 47–78

```
49 Объявляет — UObject* Result = nullptr;
50 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterObjectBase>().GetValue(Context, Result))
53   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result->GetPathName())
54   Ветка препроцессора — #if WITH_EDITOR
55     Если (Context.DebuggingInfo.bCurrentDebugTarget)
57       Записывает в TestValue значение Result
61   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
63     Если (RowValues.IsValidIndex(IndexData.Index))
65       Объявляет — const FChooserObjectClassRowData& RowValue = RowValues[IndexData.Index];
66       Если (RowValue.Evaluate(Result))
68         Вызывает IndexListOut.Push(IndexData)
73 Иначе
76   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123367"></a>

## FObjectClassColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/ObjectClassColumn.cpp, строка 80 · function

```
void FObjectClassColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 80–89

```
82 Объявляет — FText DisplayName;
83 Вызывает InputValue.Get<FChooserParameterObjectBase>().GetDisplayName(DisplayName)
84 Объявляет — FName PropertyName("RowData",ColumnIndex);
85 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserObjectClassRowData::StaticStruct());
86 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
87 Вызывает PropertyBag.AddProperties({PropertyDesc})
88 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123368"></a>

## FObjectClassColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/ObjectClassColumn.cpp, строка 91 · function

```
void FObjectClassColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 91–100

```
93 Объявляет — FName PropertyName("RowData", ColumnIndex);
95 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserObjectClassRowData::StaticStruct());
96 Если (FStructView* StructView = Result.TryGetValue())
98   Записывает в RowValues[RowIndex] значение StructView->Get<FChooserObjectClassRowData>()
```

<a id="sym-123369"></a>

## FObjectContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 14 · function

```
bool FObjectContextProperty::GetValue(FChooserEvaluationContext & Context,FSoftObjectPath & OutResult) const
```

AST · строки 14–37

```
16 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
17 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
19   Если (Result.Function == nullptr)
22     Если (Result.PropertyType == UE::Chooser::EChooserPropertyAccessType::SoftObjectRef)
24       Объявляет — const FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<const FSoftObjectPtr*>(Result.Container + Result.PropertyOffset);
25       Записывает в OutResult значение SoftObjectPtr.ToSoftObjectPath()
26       Возвращает true
30     Объявляет — const UObject** LoadedObject = reinterpret_cast<const UObject**>(Result.Container + Result.PropertyOffset);
31     Записывает в OutResult значение *LoadedObject
32     Возвращает true
36 Возвращает false
```

<a id="sym-123370"></a>

## FObjectContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 39 · function

```
bool FObjectContextProperty::GetValue(FChooserEvaluationContext & Context,UObject * & OutResult) const
```

AST · строки 39–62

```
41 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
42 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
44   Если (Result.Function == nullptr)
47     Если (Result.PropertyType == UE::Chooser::EChooserPropertyAccessType::SoftObjectRef)
49       Объявляет — const FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<const FSoftObjectPtr*>(Result.Container + Result.PropertyOffset);
50       Записывает в OutResult значение SoftObjectPtr.Get()
51       Возвращает true
55     Объявляет — UObject** LoadedObject = reinterpret_cast<UObject**>(Result.Container + Result.PropertyOffset);
56     Записывает в OutResult значение *LoadedObject
57     Возвращает true
61 Возвращает false
```

<a id="sym-123371"></a>

## FObjectContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 65 · function

```
bool FObjectContextProperty::SetValue(FChooserEvaluationContext & Context,UObject * OutputObject) const
```

AST · строки 65–86

```
67 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
68 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
70   Если (Result.Function == nullptr)
72     Если (Result.PropertyType == UE::Chooser::EChooserPropertyAccessType::SoftObjectRef)
74       Объявляет — FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<FSoftObjectPtr*>(Result.Container + Result.PropertyOffset);
75       Записывает в SoftObjectPtr значение OutputObject
76       Возвращает true
79     Объявляет — UObject** ObjectPtr = reinterpret_cast<UObject**>(Result.Container + Result.PropertyOffset);
80     Записывает в *ObjectPtr значение OutputObject
81     Возвращает true
85 Возвращает false
```

<a id="sym-123372"></a>

## FObjectContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 88 · function

```
bool FObjectContextProperty::SetValue(FChooserEvaluationContext & Context,const FSoftObjectPath & InValue) const
```

AST · строки 88–109

```
90 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
91 Если (UE::Chooser::ResolvePropertyChain(Context, Binding, Result))
93   Если (Result.Function == nullptr)
95     Если (Result.PropertyType == UE::Chooser::EChooserPropertyAccessType::SoftObjectRef)
97       Объявляет — FSoftObjectPtr& SoftObjectPtr = *reinterpret_cast<FSoftObjectPtr*>(Result.Container + Result.PropertyOffset);
98       Записывает в SoftObjectPtr значение InValue
99       Возвращает true
102     Объявляет — UObject** ObjectPtr = reinterpret_cast<UObject**>(Result.Container + Result.PropertyOffset);
103     Записывает в *ObjectPtr значение InValue.ResolveObject()
104     Возвращает true
108 Возвращает false
```

<a id="sym-123373"></a>

## FObjectColumn::FObjectColumn

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 111 · function

```
FObjectColumn::FObjectColumn()
```

AST · строки 111–116

```
113 Ветка препроцессора — #if WITH_EDITOR
114   Вызывает InputValue.InitializeAs(FObjectContextProperty::StaticStruct())
```

<a id="sym-123374"></a>

## FChooserObjectRowData::Evaluate

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 118 · function

```
bool FChooserObjectRowData::Evaluate(const FSoftObjectPath & LeftHandSide) const
```

AST · строки 118–134

```
120 Выбор ветви — switch (Comparison)
122   Ветка EObjectColumnCellValueComparison::MatchEqual
123     Возвращает LeftHandSide == Value.ToSoftObjectPath()
125   Ветка EObjectColumnCellValueComparison::MatchNotEqual
126     Возвращает LeftHandSide != Value.ToSoftObjectPath()
128   Ветка EObjectColumnCellValueComparison::MatchAny
129     Возвращает true
131   Ветка default
132     Возвращает false
```

<a id="sym-123375"></a>

## FObjectColumn::Filter

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 136 · function

```
void FObjectColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 136–168

```
138 Объявляет — FSoftObjectPath Result;
139 Если (InputValue.IsValid() && InputValue.Get<FChooserParameterObjectBase>().GetValue(Context, Result))
142   Вызывает TRACE_CHOOSER_VALUE(Context, ToCStr(InputValue.Get<FChooserParameterBase>().GetDebugName()), Result.ToString())
144   Ветка препроцессора — #if WITH_EDITOR
145     Если (Context.DebuggingInfo.bCurrentDebugTarget)
147       Записывает в TestValue значение Result
151   Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
153     Если (RowValues.IsValidIndex(IndexData.Index))
155       Объявляет — const FChooserObjectRowData& RowValue = RowValues[IndexData.Index];
156       Если (RowValue.Evaluate(Result))
158         Вызывает IndexListOut.Push(IndexData)
163 Иначе
166   Записывает в IndexListOut значение IndexListIn
```

<a id="sym-123376"></a>

## FObjectColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 170 · function

```
void FObjectColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 170–179

```
172 Объявляет — FText DisplayName;
173 Вызывает InputValue.Get<FChooserParameterObjectBase>().GetDisplayName(DisplayName)
174 Объявляет — FName PropertyName("RowData",ColumnIndex);
175 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserObjectRowData::StaticStruct());
176 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
177 Вызывает PropertyBag.AddProperties({PropertyDesc})
178 Вызывает PropertyBag.SetValueStruct(PropertyName, RowValues[RowIndex])
```

<a id="sym-123377"></a>

## FObjectColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/ObjectColumn.cpp, строка 181 · function

```
void FObjectColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 181–190

```
183 Объявляет — FName PropertyName("RowData", ColumnIndex);
185 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserObjectRowData::StaticStruct());
186 Если (FStructView* StructView = Result.TryGetValue())
188   Записывает в RowValues[RowIndex] значение StructView->Get<FChooserObjectRowData>()
```

<a id="sym-123378"></a>

## FOutputBoolColumn::FOutputBoolColumn

Plugins/Chooser/Source/Chooser/Private/OutputBoolColumn.cpp, строка 11 · function

```
FOutputBoolColumn::FOutputBoolColumn()
```

AST · строки 11–14

```
13 Вызывает InputValue.InitializeAs(FBoolContextProperty::StaticStruct())
```

<a id="sym-123379"></a>

## FOutputBoolColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputBoolColumn.cpp, строка 16 · function

```
void FOutputBoolColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 16–41

```
18 Если (InputValue.IsValid())
20   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
22     Объявляет — bool bValue = GetValueForIndex(RowIndex);
23     Вызывает InputValue.Get<FChooserParameterBoolBase>().SetValue(Context, bValue)
25     Ветка препроцессора — #if WITH_EDITOR
26       Если (Context.DebuggingInfo.bCurrentDebugTarget)
28         Записывает в TestValue значение bValue
32   Иначе
34     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
35       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputBoolColumn::SetOutputs"), RowIndex)
36       Ветка препроцессора — #else
37         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputBoolColumn::SetOutputs", RowIndex)
```

<a id="sym-123380"></a>

## FOutputBoolColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputBoolColumn.cpp, строка 44 · function

```
void FOutputBoolColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 44–53

```
46 Объявляет — FText DisplayName;
47 Вызывает InputValue.Get<FChooserParameterBoolBase>().GetDisplayName(DisplayName)
48 Объявляет — FName PropertyName("RowData",ColumnIndex);
49 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Bool);
50 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
51 Вызывает PropertyBag.AddProperties({PropertyDesc})
52 Вызывает PropertyBag.SetValueFloat(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123381"></a>

## FOutputBoolColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputBoolColumn.cpp, строка 55 · function

```
void FOutputBoolColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 55–64

```
57 Объявляет — FName PropertyName("RowData", ColumnIndex);
59 Объявляет — TValueOrError<bool, EPropertyBagResult> Result = PropertyBag.GetValueBool(PropertyName);
60 Если (bool* Value = Result.TryGetValue())
62   Записывает в GetValueForIndex(RowIndex) значение *Value
```

<a id="sym-123382"></a>

## FOutputEnumColumn::FOutputEnumColumn

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 11 · function

```
FOutputEnumColumn::FOutputEnumColumn()
```

AST · строки 11–16

```
13 Ветка препроцессора — #if WITH_EDITOR
14   Вызывает InputValue.InitializeAs(FEnumContextProperty::StaticStruct())
```

<a id="sym-123383"></a>

## FOutputEnumColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 18 · function

```
void FOutputEnumColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 18–43

```
20 Если (InputValue.IsValid())
22   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
24     Объявляет — const FChooserOutputEnumRowData& Value = GetValueForIndex(RowIndex);
25     Вызывает InputValue.Get<FChooserParameterEnumBase>().SetValue(Context, Value.Value)
27     Ветка препроцессора — #if WITH_EDITOR
28       Если (Context.DebuggingInfo.bCurrentDebugTarget)
30         Записывает в TestValue значение Value.Value
34   Иначе
36     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
37       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputEnumColumn::SetOutputs"), RowIndex)
38       Ветка препроцессора — #else
39         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputEnumColumn::SetOutputs", RowIndex)
```

<a id="sym-123384"></a>

## FOutputEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 46 · function

```
void FOutputEnumColumn::PostLoad()
```

AST · строки 46–82

```
48 Вызывает Super::PostLoad()
50 Если (InputValue.IsValid())
52   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
54   Если (const UEnum* Enum = InputValue.Get<FChooserParameterEnumBase>().GetEnum())
56     Перебор — for(FChooserOutputEnumRowData& CellData : RowValues)
58       Если (Enum)
60         Если (Enum->IsValidEnumName(CellData.ValueName))
62           Записывает в CellData.Value значение Enum->GetValueByName(CellData.ValueName)
64         Иначе
67           Записывает в CellData.ValueName значение Enum->GetNameByValue(CellData.Value)
71     Если (Enum->IsValidEnumName(FallbackValue.ValueName))
73       Записывает в FallbackValue.Value значение Enum->GetValueByName(FallbackValue.ValueName)
75     Иначе
78       Записывает в FallbackValue.ValueName значение Enum->GetNameByValue(FallbackValue.Value)
```

<a id="sym-123385"></a>

## FOutputEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 87 · function

```
void FOutputEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 87–99

```
89 Объявляет — FText DisplayName;
90 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
91 Объявляет — FName PropertyName("RowData",ColumnIndex);
95 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Enum, InputValue.Get<FChooserParameterEnumBase>().GetEnum());
96 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
97 Вызывает PropertyBag.AddProperties({PropertyDesc})
98 Вызывает PropertyBag.SetValueEnum(PropertyName, GetValueForIndex(RowIndex).Value, InputValue.Get<FChooserParameterEnumBase>().GetEnum())
```

<a id="sym-123386"></a>

## FOutputEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 101 · function

```
void FOutputEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 101–110

```
103 Объявляет — FName PropertyName("RowData",ColumnIndex);
105 Объявляет — TValueOrError<uint8, EPropertyBagResult> Result = PropertyBag.GetValueEnum(PropertyName, InputValue.Get<FChooserParameterEnumBase>().GetEnum());
106 Если (uint8* Value = Result.TryGetValue())
108   Записывает в GetValueForIndex(RowIndex).Value значение *Value
```

<a id="sym-123387"></a>

## FOutputEnumColumn::EnumChanged

Plugins/Chooser/Source/Chooser/Private/OutputEnumColumn.cpp, строка 112 · function

```
void FOutputEnumColumn::EnumChanged(const UEnum * Enum)
```

AST · строки 112–142

```
114 Если (InputValue.IsValid())
116   Если (Enum == InputValue.Get<FChooserParameterEnumBase>().GetEnum())
118     Перебор — for(FChooserOutputEnumRowData& CellData : RowValues)
120       Если (Enum->IsValidEnumName(CellData.ValueName))
122         Записывает в CellData.Value значение Enum->GetValueByName(CellData.ValueName)
124       Иначе
127         Записывает в CellData.ValueName значение Enum->GetNameByValue(CellData.Value)
131     Если (Enum->IsValidEnumName(FallbackValue.ValueName))
133       Записывает в FallbackValue.Value значение Enum->GetValueByName(FallbackValue.ValueName)
135     Иначе
138       Записывает в FallbackValue.ValueName значение Enum->GetNameByValue(FallbackValue.Value)
```

<a id="sym-123388"></a>

## FOutputFloatColumn::FOutputFloatColumn

Plugins/Chooser/Source/Chooser/Private/OutputFloatColumn.cpp, строка 11 · function

```
FOutputFloatColumn::FOutputFloatColumn()
```

AST · строки 11–14

```
13 Вызывает InputValue.InitializeAs(FFloatContextProperty::StaticStruct())
```

<a id="sym-123389"></a>

## FOutputFloatColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputFloatColumn.cpp, строка 16 · function

```
void FOutputFloatColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 16–41

```
18 Если (InputValue.IsValid())
20   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
22     Объявляет — double Value = GetValueForIndex(RowIndex);
23     Вызывает InputValue.Get<FChooserParameterFloatBase>().SetValue(Context, Value)
25     Ветка препроцессора — #if WITH_EDITOR
26       Если (Context.DebuggingInfo.bCurrentDebugTarget)
28         Записывает в TestValue значение Value
32   Иначе
34     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
35       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputFloatColumn::SetOutputs"), RowIndex)
36       Ветка препроцессора — #else
37         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputFloatColumn::SetOutputs", RowIndex)
```

<a id="sym-123390"></a>

## FOutputFloatColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputFloatColumn.cpp, строка 44 · function

```
void FOutputFloatColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 44–53

```
46 Объявляет — FText DisplayName;
47 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
48 Объявляет — FName PropertyName("RowData",ColumnIndex);
49 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Float);
50 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
51 Вызывает PropertyBag.AddProperties({PropertyDesc})
52 Вызывает PropertyBag.SetValueFloat(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123391"></a>

## FOutputFloatColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputFloatColumn.cpp, строка 55 · function

```
void FOutputFloatColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 55–64

```
57 Объявляет — FName PropertyName("RowData", ColumnIndex);
59 Объявляет — TValueOrError<float, EPropertyBagResult> Result = PropertyBag.GetValueFloat(PropertyName);
60 Если (float* Value = Result.TryGetValue())
62   Записывает в GetValueForIndex(RowIndex) значение *Value
```

<a id="sym-123392"></a>

## FOutputGameplayTagColumn::FOutputGameplayTagColumn

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagColumn.cpp, строка 13 · function

```
FOutputGameplayTagColumn::FOutputGameplayTagColumn()
```

AST · строки 13–16

```
15 Вызывает InputValue.InitializeAs(FGameplayTagContextProperty::StaticStruct())
```

<a id="sym-123393"></a>

## FOutputGameplayTagColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagColumn.cpp, строка 18 · function

```
void FOutputGameplayTagColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 18–42

```
20 Если (InputValue.IsValid())
22   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
24     Объявляет — const FGameplayTagContainer& OutputTags = GetValueForIndex(RowIndex);
25     Вызывает InputValue.Get<FChooserParameterGameplayTagBase>().SetValue(Context, OutputTags)
26     Ветка препроцессора — #if WITH_EDITOR
27       Если (Context.DebuggingInfo.bCurrentDebugTarget)
29         Записывает в TestValue значение OutputTags
33   Иначе
35     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
36       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputGameplayTagColumn::SetOutputs"), RowIndex)
37       Ветка препроцессора — #else
38         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputGameplayTagColumn::SetOutputs", RowIndex)
```

<a id="sym-123394"></a>

## FOutputGameplayTagColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagColumn.cpp, строка 45 · function

```
void FOutputGameplayTagColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 45–54

```
47 Объявляет — FText DisplayName;
48 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
49 Объявляет — FName PropertyName("RowData", ColumnIndex);
50 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FGameplayTagContainer::StaticStruct());
51 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
52 Вызывает PropertyBag.AddProperties({PropertyDesc})
53 Вызывает PropertyBag.SetValueStruct(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123395"></a>

## FOutputGameplayTagColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagColumn.cpp, строка 56 · function

```
void FOutputGameplayTagColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 56–65

```
58 Объявляет — FName PropertyName("RowData", ColumnIndex);
60 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FGameplayTagContainer::StaticStruct());
61 Если (FStructView* StructView = Result.TryGetValue())
63   Записывает в GetValueForIndex(RowIndex) значение StructView->Get<FGameplayTagContainer>()
```

<a id="sym-123396"></a>

## FGameplayTagQueryContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagQueryColumn.cpp, строка 13 · function

```
bool FGameplayTagQueryContextProperty::SetValue(FChooserEvaluationContext & Context,const FGameplayTagQuery & Value) const
```

Возвращает результат Binding.SetValue с аргументами Context, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Binding.SetValue(Context, Value)
```

<a id="sym-123397"></a>

## FOutputGameplayTagQueryColumn::FOutputGameplayTagQueryColumn

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagQueryColumn.cpp, строка 18 · function

```
FOutputGameplayTagQueryColumn::FOutputGameplayTagQueryColumn()
```

AST · строки 18–21

```
20 Вызывает InputValue.InitializeAs(FGameplayTagQueryContextProperty::StaticStruct())
```

<a id="sym-123398"></a>

## FOutputGameplayTagQueryColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagQueryColumn.cpp, строка 23 · function

```
void FOutputGameplayTagQueryColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 23–47

```
25 Если (InputValue.IsValid())
27   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
29     Объявляет — const FGameplayTagQuery& OutputTagQuery = GetValueForIndex(RowIndex);
30     Вызывает InputValue.Get<FChooserParameterGameplayTagQueryBase>().SetValue(Context, OutputTagQuery)
31     Ветка препроцессора — #if WITH_EDITOR
32       Если (Context.DebuggingInfo.bCurrentDebugTarget)
34         Записывает в TestValue значение OutputTagQuery
38   Иначе
40     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
41       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputGameplayTagQueryColumn::SetOutputs"), RowIndex)
42       Ветка препроцессора — #else
43         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputGameplayTagQueryColumn::SetOutputs", RowIndex)
```

<a id="sym-123399"></a>

## FOutputGameplayTagQueryColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagQueryColumn.cpp, строка 50 · function

```
void FOutputGameplayTagQueryColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 50–59

```
52 Объявляет — FText DisplayName;
53 Вызывает InputValue.Get<FChooserParameterBase>().GetDisplayName(DisplayName)
54 Объявляет — FName PropertyName("RowData", ColumnIndex);
55 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FGameplayTagQuery::StaticStruct());
56 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
57 Вызывает PropertyBag.AddProperties({PropertyDesc})
58 Вызывает PropertyBag.SetValueStruct(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123400"></a>

## FOutputGameplayTagQueryColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputGameplayTagQueryColumn.cpp, строка 61 · function

```
void FOutputGameplayTagQueryColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 61–70

```
63 Объявляет — FName PropertyName("RowData", ColumnIndex);
65 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FGameplayTagQuery::StaticStruct());
66 Если (FStructView* StructView = Result.TryGetValue())
68   Записывает в GetValueForIndex(RowIndex) значение StructView->Get<FGameplayTagQuery>()
```

<a id="sym-123401"></a>

## FChooserOutputNameColumn::FChooserOutputNameColumn

Plugins/Chooser/Source/Chooser/Private/OutputNameColumn.cpp, строка 15 · function

```
FChooserOutputNameColumn::FChooserOutputNameColumn()
```

AST · строки 15–20

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Вызывает InputValue.InitializeAs(FNameContextProperty::StaticStruct())
```

<a id="sym-123402"></a>

## FChooserOutputNameColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputNameColumn.cpp, строка 22 · function

```
void FChooserOutputNameColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 22–47

```
24 Если (InputValue.IsValid())
26   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
28     Объявляет — FName Value = GetValueForIndex(RowIndex);
29     Вызывает InputValue.Get<FNameContextProperty>().SetValue(Context, Value)
31     Ветка препроцессора — #if WITH_EDITOR
32       Если (Context.DebuggingInfo.bCurrentDebugTarget)
34         Записывает в TestValue значение Value
38   Иначе
40     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
41       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FChooserOutputNameColumn::SetOutputs"), RowIndex)
42       Ветка препроцессора — #else
43         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FChooserOutputNameColumn::SetOutputs", RowIndex)
```

<a id="sym-123403"></a>

## FChooserOutputNameColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputNameColumn.cpp, строка 50 · function

```
void FChooserOutputNameColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 50–59

```
52 Объявляет — FText DisplayName;
53 Вызывает InputValue.Get<FChooserParameterNameBase>().GetDisplayName(DisplayName)
54 Объявляет — FName PropertyName("RowData",ColumnIndex);
55 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Name);
56 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
57 Вызывает PropertyBag.AddProperties({PropertyDesc})
58 Вызывает PropertyBag.SetValueName(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123404"></a>

## FChooserOutputNameColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputNameColumn.cpp, строка 61 · function

```
void FChooserOutputNameColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 61–70

```
63 Объявляет — FName PropertyName("RowData", ColumnIndex);
65 Объявляет — TValueOrError<FName, EPropertyBagResult> Result = PropertyBag.GetValueName(PropertyName);
66 Если (FName* Name = Result.TryGetValue())
68   Записывает в GetValueForIndex(RowIndex) значение *Name
```

<a id="sym-123405"></a>

## FOutputObjectColumn::FOutputObjectColumn

Plugins/Chooser/Source/Chooser/Private/OutputObjectColumn.cpp, строка 14 · function

```
FOutputObjectColumn::FOutputObjectColumn()
```

AST · строки 14–19

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Вызывает InputValue.InitializeAs(FObjectContextProperty::StaticStruct())
```

<a id="sym-123406"></a>

## FOutputObjectColumn::Compile

Plugins/Chooser/Source/Chooser/Private/OutputObjectColumn.cpp, строка 21 · function

```
void FOutputObjectColumn::Compile(IHasContextClass * Owner,bool bForce)
```

AST · строки 21–33

```
23 Вызывает FChooserColumnBase::Compile(Owner, bForce)
25 Перебор — for(FChooserOutputObjectRowData& Value : RowValues)
27   Если (Value.Value.IsValid())
29     Объявляет — FObjectChooserBase& Result = Value.Value.GetMutable<FObjectChooserBase>();
30     Вызывает Result.Compile(Owner, bForce)
```

<a id="sym-123407"></a>

## FOutputObjectColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputObjectColumn.cpp, строка 35 · function

```
void FOutputObjectColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 35–61

```
37 Если (InputValue.IsValid())
39   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
41     Объявляет — TSoftObjectPtr<UObject> Result;
42     Объявляет — const FObjectChooserBase* Value = GetValueForIndex(RowIndex).Value.GetPtr<FObjectChooserBase>();
43     Если (Value)
45       Вызывает Value->ChooseObject(Context, Result)
47     Если (const FChooserParameterObjectBase* OutputParameter = InputValue.GetPtr<FChooserParameterObjectBase>())
49       Вызывает OutputParameter->SetValue(Context, Result.ToSoftObjectPath())
52   Иначе
54     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
55       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputObjectColumn::SetOutputs"), RowIndex)
56       Ветка препроцессора — #else
57         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputObjectColumn::SetOutputs", RowIndex)
```

<a id="sym-123408"></a>

## FOutputObjectColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputObjectColumn.cpp, строка 64 · function

```
void FOutputObjectColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 64–74

```
66 Объявляет — FText DisplayName;
67 Вызывает InputValue.Get<FChooserParameterObjectBase>().GetDisplayName(DisplayName)
68 Объявляет — FName PropertyName("RowData",ColumnIndex);
69 Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, FChooserOutputObjectRowData::StaticStruct());
70 Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
71 Вызывает PropertyBag.AddProperties({PropertyDesc})
73 Вызывает PropertyBag.SetValueStruct(PropertyName, GetValueForIndex(RowIndex))
```

<a id="sym-123409"></a>

## FOutputObjectColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputObjectColumn.cpp, строка 76 · function

```
void FOutputObjectColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 76–85

```
78 Объявляет — FName PropertyName("RowData", ColumnIndex);
80 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, FChooserOutputObjectRowData::StaticStruct());
81 Если (FStructView* StructView = Result.TryGetValue())
83   Записывает в GetValueForIndex(RowIndex) значение StructView->Get<FChooserOutputObjectRowData>()
```

<a id="sym-123410"></a>

## FStructContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 12 · function

```
bool FStructContextProperty::SetValue(FChooserEvaluationContext & Context,const FInstancedStruct & InValue) const
```

AST · строки 12–29

```
14 Объявляет — void* TargetData;
15 Объявляет — const UStruct* StructType;
16 Если (Binding.GetStructPtr(Context, TargetData, StructType))
18   Если (StructType == InValue.GetScriptStruct())
20     Вызывает InValue.GetScriptStruct()->CopyScriptStruct(TargetData, InValue.GetMemory())
21     Возвращает true
23   Иначе
25     Возвращает false
28 Возвращает false
```

<a id="sym-123411"></a>

## FOutputStructColumn::InputValueChanged

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 33 · function

```
void FOutputStructColumn::InputValueChanged()
```

Передаёт управление StructTypeChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает StructTypeChanged()
```

<a id="sym-123412"></a>

## FOutputStructColumn::StructTypeChanged

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 38 · function

```
void FOutputStructColumn::StructTypeChanged()
```

AST · строки 38–62

```
40 Если (InputValue.IsValid())
42   Объявляет — const UScriptStruct* Struct = InputValue.Get<FChooserParameterStructBase>().GetStructType();
44   Если (DefaultRowValue.GetScriptStruct() != Struct)
46     Вызывает DefaultRowValue.InitializeAs(Struct)
49   Если (FallbackValue.GetScriptStruct() != Struct)
51     Вызывает FallbackValue.InitializeAs(Struct)
54   Перебор — for (FInstancedStruct& RowValue : RowValues)
56     Если (RowValue.GetScriptStruct() != Struct)
58       Вызывает RowValue.InitializeAs(Struct)
```

<a id="sym-123413"></a>

## FOutputStructColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 64 · function

```
void FOutputStructColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 64–84

```
66 Если (InputValue.IsValid())
68   Объявляет — const FChooserParameterStructBase& StructInput = InputValue.Get<FChooserParameterStructBase>();
71   Если (StructInput.GetStructType())
73     Объявляет — FText DisplayName;
74     Вызывает StructInput.GetDisplayName(DisplayName)
75     Объявляет — FName PropertyName("RowData",ColumnIndex);
77     Объявляет — FInstancedStruct& Value = GetValueForIndex(RowIndex);
78     Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Struct, Value.GetScriptStruct());
79     Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", DisplayName.ToString()))
80     Вызывает PropertyBag.AddProperties({PropertyDesc})
81     Вызывает PropertyBag.SetValueStruct(PropertyName, FConstStructView(Value.GetScriptStruct(), Value.GetMemory()))
```

<a id="sym-123414"></a>

## FOutputStructColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 86 · function

```
void FOutputStructColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 86–104

```
88 Если (InputValue.IsValid())
90   Объявляет — const FChooserParameterStructBase& StructInput = InputValue.Get<FChooserParameterStructBase>();
91   Если (StructInput.GetStructType())
93     Объявляет — FName PropertyName("RowData", ColumnIndex);
95     Объявляет — FInstancedStruct& Value = GetValueForIndex(RowIndex);
97     Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = PropertyBag.GetValueStruct(PropertyName, Value.GetScriptStruct());
98     Если (FStructView* StructView = Result.TryGetValue())
100       Вызывает GetValueForIndex(RowIndex).GetScriptStruct()->CopyScriptStruct(Value.GetMutableMemory(), StructView->GetMemory())
```

<a id="sym-123415"></a>

## FOutputStructColumn::FOutputStructColumn

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 108 · function

```
FOutputStructColumn::FOutputStructColumn()
```

AST · строки 108–111

```
110 Вызывает InputValue.InitializeAs(FStructContextProperty::StaticStruct())
```

<a id="sym-123416"></a>

## FOutputStructColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/OutputStructColumn.cpp, строка 113 · function

```
void FOutputStructColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 113–141

```
115 Если (InputValue.IsValid())
117   Если (RowIndex == ChooserColumn_SpecialIndex_Fallback || RowValues.IsValidIndex(RowIndex))
119     Объявляет — const FInstancedStruct& OutputValue = GetValueForIndex(RowIndex);
121     Если (OutputValue.IsValid())
123       Вызывает InputValue.Get<FChooserParameterStructBase>().SetValue(Context, OutputValue)
124       Ветка препроцессора — #if WITH_EDITOR
125         Если (Context.DebuggingInfo.bCurrentDebugTarget)
127           Записывает в TestValue значение OutputValue
132   Иначе
134     Ветка препроцессора — #if CHOOSER_DEBUGGING_ENABLED
135       Вызывает UE_ASSET_LOG(LogChooser, Error, Context.DebuggingInfo.CurrentChooser, TEXT("Invalid index %d passed to FOutputStructColumn::SetOutputs"), RowIndex)
136       Ветка препроцессора — #else
137         Вызывает UE_LOGF(LogChooser, Error, "Invalid index %d passed to FOutputStructColumn::SetOutputs", RowIndex)
```

<a id="sym-123417"></a>

## FRandomizeContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 11 · function

```
bool FRandomizeContextProperty::GetValue(FChooserEvaluationContext & Context,FChooserRandomizationContext * & OutResult) const
```

Возвращает результат Binding.GetValuePtr с аргументами Context,OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает Binding.GetValuePtr(Context,OutResult)
```

<a id="sym-123418"></a>

## FRandomizeColumn::FRandomizeColumn

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 16 · function

```
FRandomizeColumn::FRandomizeColumn()
```

AST · строки 16–19

```
18 Вызывает InputValue.InitializeAs(FRandomizeContextProperty::StaticStruct())
```

<a id="sym-123419"></a>

## GetRepeatProbabilityMultiplier

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 21 · function

```
float GetRepeatProbabilityMultiplier(const TArray<float> & RepeatProbabilityMultipliers,const FRandomizationState * State,uint32 Index)
```

AST · строки 21–34

```
23 Если (State)
25   Объявляет — int32 RecentlySelectedIndex = State->RecentlySelectedRows.Find(Index);
26   Если (RecentlySelectedIndex != INDEX_NONE)
29     Записывает в RecentlySelectedIndex значение (State->LastSelectedRow - RecentlySelectedIndex + State->RecentlySelectedRows.Num()) % State->RecentlySelectedRows.Num()
30     Возвращает RepeatProbabilityMultipliers[RecentlySelectedIndex]
33 Возвращает 1.0
```

<a id="sym-123420"></a>

## FRandomizeColumn::Filter

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 36 · function

```
void FRandomizeColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 36–192

```
38 Объявляет — int Count = IndexListIn.Num();
39 Объявляет — int Selection = 0;
41 Объявляет — FChooserRandomizationContext* RandomizationContext = nullptr;
42 Если (InputValue.IsValid())
44   Вызывает InputValue.Get<FChooserParameterRandomizeBase>().GetValue(Context,RandomizationContext)
47 Если (Count > 1)
49   Объявляет — FRandomizationState* State = nullptr;
50   Если (RandomizationContext)
52     Записывает в State значение &RandomizationContext->StateMap.FindOrAdd(this, FRandomizationState())
54     Если (State->RecentlySelectedRows.Num() != RepeatProbabilityMultipliers.Num())
56       Вызывает State->RecentlySelectedRows.Init(-1, RepeatProbabilityMultipliers.Num())
57       Записывает в State->LastSelectedRow значение 0
61   Если (IndexListIn.HasCosts())
64     Объявляет — float LowestCost = UE_MAX_FLT;
65     Объявляет — uint32 LowestCostIndex = 0;
66     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
68       Если (IndexData.Cost < LowestCost)
70         Записывает в LowestCost значение IndexData.Cost
71         Записывает в LowestCostIndex значение IndexData.Index
76     Объявляет — float TotalWeight = 0;
77     Объявляет — int MinCount = 0;
78     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
80       Если (FMath::IsNearlyEqual(LowestCost, IndexData.Cost, EqualCostThreshold))
82         Объявляет — float RowWeight = 1.0f;
83         Если (RowValues.Num() > static_cast<int32>(IndexData.Index))
85           Записывает в RowWeight значение RowValues[IndexData.Index]
88         Записывает в RowWeight значение RowWeight * GetRepeatProbabilityMultiplier(RepeatProbabilityMultipliers, State, IndexData.Index)
90         Обновляет TotalWeight операцией += с RowWeight
91         Операция — MinCount++
95     Если (MinCount == 1)
98       Вызывает IndexListOut.Push({LowestCostIndex, LowestCost})
99       Завершает вызов без значения
102     Объявляет — float AddWeight = 0.0f;
103     Если (TotalWeight < UE_SMALL_NUMBER)
106       Записывает в TotalWeight значение 1.0f
107       Записывает в AddWeight значение 1.0f / static_cast<float>(MinCount)
111     Объявляет — const float RandomNumber = Context.RandomStream ? Context.RandomStream->RandRange(0.f, TotalWeight) : FMath::FRandRange(0.0f, TotalWeight);
112     Объявляет — float Weight = 0;
115     Цикл — for (; Selection < Count - 1; Selection++)
117       Объявляет — const FChooserIndexArray::FIndexData& IndexData = IndexListIn[Selection];
118       Если (FMath::IsNearlyEqual(LowestCost, IndexData.Cost, EqualCostThreshold))
120         Объявляет — float RowWeight = 1.0f;
122         Если (RowValues.IsValidIndex(IndexData.Index))
124           Записывает в RowWeight значение RowValues[IndexData.Index]
127         Записывает в RowWeight значение AddWeight + RowWeight * GetRepeatProbabilityMultiplier(RepeatProbabilityMultipliers, State, IndexData.Index)
129         Обновляет Weight операцией += с RowWeight
130         Если (Weight > RandomNumber)
132           Выходит из ближайшего цикла или switch — break;
137   Иначе
140     Объявляет — float TotalWeight = 0;
141     Перебор — for (const FChooserIndexArray::FIndexData& IndexData : IndexListIn)
143       Объявляет — float RowWeight = 1.0f;
144       Если (RowValues.Num() > static_cast<int32>(IndexData.Index))
146         Записывает в RowWeight значение RowValues[IndexData.Index]
149       Записывает в RowWeight значение RowWeight * GetRepeatProbabilityMultiplier(RepeatProbabilityMultipliers, State, IndexData.Index)
151       Обновляет TotalWeight операцией += с RowWeight
154     Объявляет — float AddWeight = 0.0f;
155     Если (TotalWeight < UE_SMALL_NUMBER)
158       Записывает в TotalWeight значение 1.0f
159       Записывает в AddWeight значение 1.0f / static_cast<float>(IndexListIn.Num())
163     Объявляет — const float RandomNumber = Context.RandomStream ? Context.RandomStream->RandRange(0.f, TotalWeight) : FMath::FRandRange(0.0f, TotalWeight);
164     Объявляет — float Weight = 0;
167     Цикл — for (; Selection < Count - 1; Selection++)
169       Объявляет — const FChooserIndexArray::FIndexData& IndexData = IndexListIn[Selection];
170       Объявляет — float RowWeight = 1.0f;
172       Если (RowValues.IsValidIndex(IndexData.Index))
174         Записывает в RowWeight значение RowValues[IndexData.Index]
177       Записывает в RowWeight значение AddWeight + RowWeight * GetRepeatProbabilityMultiplier(RepeatProbabilityMultipliers, State, IndexData.Index)
179       Обновляет Weight операцией += с RowWeight
180       Если (Weight > RandomNumber)
182         Выходит из ближайшего цикла или switch — break;
188 Если (Selection < Count)
190   Вызывает IndexListOut.Push(IndexListIn[Selection])
```

<a id="sym-123421"></a>

## FRandomizeColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 194 · function

```
void FRandomizeColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 194–212

```
196 Если (InputValue.IsValid() && RowValues.IsValidIndex((RowIndex)))
198   Объявляет — FChooserRandomizationContext* RandomizationContext = nullptr;
199   Вызывает InputValue.Get<FChooserParameterRandomizeBase>().GetValue(Context,RandomizationContext)
200   Если (RandomizationContext)
202     Если (FRandomizationState* State = RandomizationContext->StateMap.Find(this))
204       Если (State->RecentlySelectedRows.Num() > 0)
206         Записывает в State->LastSelectedRow значение (State->LastSelectedRow + 1) % State->RecentlySelectedRows.Num()
207         Записывает в State->RecentlySelectedRows[State->LastSelectedRow] значение RowIndex
```

<a id="sym-123422"></a>

## FRandomizeColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 215 · function

```
void FRandomizeColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 215–225

```
217 Если (RowValues.IsValidIndex(RowIndex))
219   Объявляет — FName PropertyName("RowData",ColumnIndex);
220   Объявляет — FPropertyBagPropertyDesc PropertyDesc(PropertyName, EPropertyBagPropertyType::Float);
221   Вызывает PropertyDesc.MetaData.Add(FPropertyBagPropertyDescMetaData("DisplayName", "Randomize"))
222   Вызывает PropertyBag.AddProperties({PropertyDesc})
223   Вызывает PropertyBag.SetValueFloat(PropertyName, RowValues[RowIndex])
```

<a id="sym-123423"></a>

## FRandomizeColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Private/RandomizeColumn.cpp, строка 227 · function

```
void FRandomizeColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 227–236

```
229 Объявляет — FName PropertyName("RowData", ColumnIndex);
231 Объявляет — TValueOrError<float, EPropertyBagResult> Result = PropertyBag.GetValueFloat(PropertyName);
232 Если (float* Value = Result.TryGetValue())
234   Записывает в RowValues[RowIndex] значение *Value
```

<a id="sym-123424"></a>

## FRewindDebuggerChooserRuntime::RecordingStarted

Plugins/Chooser/Source/Chooser/Private/RewindDebuggerChooserRuntime.cpp, строка 5 · function

```
void FRewindDebuggerChooserRuntime::RecordingStarted()
```

AST · строки 5–8

```
7 Вызывает UE::Trace::ToggleChannel(TEXT("Chooser"), true)
```

<a id="sym-123425"></a>

## FRewindDebuggerChooserRuntime::RecordingStopped

Plugins/Chooser/Source/Chooser/Private/RewindDebuggerChooserRuntime.cpp, строка 10 · function

```
void FRewindDebuggerChooserRuntime::RecordingStopped()
```

AST · строки 10–13

```
12 Вызывает UE::Trace::ToggleChannel(TEXT("Chooser"), false)
```

<a id="sym-123426"></a>

## FRewindDebuggerChooserRuntime::RecordingStarted

Plugins/Chooser/Source/Chooser/Private/RewindDebuggerChooserRuntime.h, строка 12 · prototype

```
void FRewindDebuggerChooserRuntime::RecordingStarted()
```

[Разбор связанной реализации](symbols-0124.md#sym-123424)

<a id="sym-123427"></a>

## FRewindDebuggerChooserRuntime::RecordingStopped

Plugins/Chooser/Source/Chooser/Private/RewindDebuggerChooserRuntime.h, строка 13 · prototype

```
void FRewindDebuggerChooserRuntime::RecordingStopped()
```

[Разбор связанной реализации](symbols-0124.md#sym-123425)

<a id="sym-123428"></a>

## FBoolContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 35 · prototype

```
UE_API bool FBoolContextProperty::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123181)

<a id="sym-123429"></a>

## FBoolContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 36 · prototype

```
UE_API bool FBoolContextProperty::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123182)

<a id="sym-123430"></a>

## FBoolContextProperty::PostLoad

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 38 · function

```
void FBoolContextProperty::PostLoad()
```

AST · строки 38–45

```
40 Если (PropertyBindingChain_DEPRECATED.Num() > 0)
42   Записывает в Binding.PropertyBindingChain значение PropertyBindingChain_DEPRECATED
43   Вызывает PropertyBindingChain_DEPRECATED.SetNum(0)
```

<a id="sym-123431"></a>

## FBoolContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 47 · prototype

```
FBoolContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123432"></a>

## FBoolColumn::FBoolColumn

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 56 · prototype

```
UE_API FBoolColumn::FBoolColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123183)

<a id="sym-123433"></a>

## FBoolColumn::Filter

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 72 · prototype

```
UE_API void FBoolColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123184)

<a id="sym-123434"></a>

## FBoolColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 76 · function

```
bool FBoolColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 76–79

```
78 Возвращает RowValuesWithAny.IsValidIndex(RowIndex) && (RowValuesWithAny[RowIndex] == EBoolColumnCellValue::MatchAny || TestValue == static_cast<bool>(RowValuesWithAny[RowIndex]))
```

<a id="sym-123435"></a>

## FBoolColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 81 · function

```
void FBoolColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 81–85

```
83 Объявляет — FMemoryReaderView Reader(Value);
84 Операция — Reader << TestValue
```

<a id="sym-123436"></a>

## FBoolColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 87 · prototype

```
UE_API void FBoolColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123185)

<a id="sym-123437"></a>

## FBoolColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 88 · prototype

```
UE_API void FBoolColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123186)

<a id="sym-123438"></a>

## FBoolColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 91 · function

```
void FBoolColumn::PostLoad()
```

AST · строки 91–110

```
93 Ветка препроцессора — #if WITH_EDITORONLY_DATA
94   Если (RowValues_DEPRECATED.Num() > 0)
96     Вызывает RowValuesWithAny.SetNum(0,EAllowShrinking::No)
97     Вызывает RowValuesWithAny.Reserve(RowValues_DEPRECATED.Num())
98     Перебор — for(bool Value : RowValues_DEPRECATED)
100       Вызывает RowValuesWithAny.Add(Value ? EBoolColumnCellValue::MatchTrue : EBoolColumnCellValue::MatchFalse)
102     Вызывает RowValues_DEPRECATED.SetNum(0)
106 Если (InputValue.IsValid())
108   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123439"></a>

## FBoolColumn::CHOOSER_COLUMN_BOILERPLATE2

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 112 · prototype

```
FBoolColumn::CHOOSER_COLUMN_BOILERPLATE2(FChooserParameterBoolBase,RowValuesWithAny)
```

[Одноимённые определения макроса](macros.md#macro-185)

<a id="sym-123440"></a>

## UDEPRECATED_ChooserParameterBool_ContextProperty::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 125 · function

```
void UDEPRECATED_ChooserParameterBool_ContextProperty::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 125–130

```
127 Вызывает OutInstancedStruct.InitializeAs(FBoolContextProperty::StaticStruct())
128 Объявляет — FBoolContextProperty& Property = OutInstancedStruct.GetMutable<FBoolContextProperty>();
129 Записывает в Property.Binding.PropertyBindingChain значение PropertyBindingChain
```

<a id="sym-123441"></a>

## UDEPRECATED_ChooserColumnBool::UDEPRECATED_ChooserColumnBool

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 138 · function

```
UDEPRECATED_ChooserColumnBool::UDEPRECATED_ChooserColumnBool()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-123442"></a>

## UDEPRECATED_ChooserColumnBool::UDEPRECATED_ChooserColumnBool

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 139 · function

```
UDEPRECATED_ChooserColumnBool::UDEPRECATED_ChooserColumnBool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 139–142

```
141 Записывает в InputValue значение ObjectInitializer.CreateDefaultSubobject<UDEPRECATED_ChooserParameterBool_ContextProperty>(this, "InputValue")
```

<a id="sym-123443"></a>

## UDEPRECATED_ChooserColumnBool::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/BoolColumn.h, строка 152 · function

```
void UDEPRECATED_ChooserColumnBool::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 152–167

```
154 Вызывает OutInstancedStruct.InitializeAs(FBoolColumn::StaticStruct())
155 Объявляет — FBoolColumn& Column = OutInstancedStruct.GetMutable<FBoolColumn>();
156 Если (IChooserParameterBool* InputValueInterface = InputValue.GetInterface())
158   Вызывает InputValueInterface->ConvertToInstancedStruct(Column.InputValue)
161 Вызывает Column.RowValuesWithAny.SetNum(0,EAllowShrinking::No)
162 Вызывает Column.RowValuesWithAny.Reserve(RowValues.Num())
163 Перебор — for(bool Value : RowValues)
165   Вызывает Column.RowValuesWithAny.Add(Value ? EBoolColumnCellValue::MatchTrue : EBoolColumnCellValue::MatchFalse)
```

<a id="sym-123444"></a>

## UChooserTable::UChooserTable

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 26 · function

```
UChooserTable::UChooserTable()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-123445"></a>

## UChooserTable::BeginDestroy

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 27 · prototype

```
void UChooserTable::BeginDestroy()
```

[Разбор связанной реализации](symbols-0124.md#sym-123190)

<a id="sym-123446"></a>

## UChooserTable::PostLoad

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 29 · prototype

```
void UChooserTable::PostLoad()
```

[Разбор связанной реализации](symbols-0124.md#sym-123189)

<a id="sym-123447"></a>

## UChooserTable::Compile

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 30 · prototype

```
void UChooserTable::Compile(bool bForce=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123194)

<a id="sym-123448"></a>

## UChooserTable::Serialize

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 31 · prototype

```
void UChooserTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0124.md#sym-123195)

<a id="sym-123449"></a>

## UChooserTable::RemoveDisabledData

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 34 · prototype

```
void UChooserTable::RemoveDisabledData()
```

[Разбор связанной реализации](symbols-0124.md#sym-123196)

<a id="sym-123450"></a>

## UChooserTable::PopulateCookedData

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 35 · prototype

```
void UChooserTable::PopulateCookedData(bool bCooking)
```

[Разбор связанной реализации](symbols-0124.md#sym-123198)

<a id="sym-123451"></a>

## UChooserTable::DeleteNestedChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 36 · prototype

```
void UChooserTable::DeleteNestedChooser(UChooserTable * NestedChooser)
```

[Разбор связанной реализации](symbols-0124.md#sym-123201)

<a id="sym-123452"></a>

## UChooserTable::DeleteNestedObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 37 · prototype

```
void UChooserTable::DeleteNestedObject(UObject * ObjectToDelete)
```

[Разбор связанной реализации](symbols-0124.md#sym-123203)

<a id="sym-123453"></a>

## UChooserTable::IsRowDisabled

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 40 · function

```
bool UChooserTable::IsRowDisabled(int32 RowIndex) const
```

AST · строки 40–47

```
42 Ветка препроцессора — #if WITH_EDITORONLY_DATA
43   Возвращает !IsCookedData() && DisabledRows.IsValidIndex(RowIndex) && DisabledRows[RowIndex]
44   Ветка препроцессора — #else
45     Возвращает false
```

<a id="sym-123454"></a>

## UChooserTable::IsDataValid

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 49 · prototype

```
EDataValidationResult UChooserTable::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123204)

<a id="sym-123455"></a>

## UChooserTable::GetAssetRegistryTags

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 51 · prototype

```
void UChooserTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123192)

<a id="sym-123456"></a>

## UChooserTable::GetAssetRegistryTags

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 53 · prototype

```
void UChooserTable::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123191)

<a id="sym-123457"></a>

## UChooserTable::OnDependentStructChanged

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 55 · function

```
void UChooserTable::OnDependentStructChanged(UUserDefinedStruct * Blueprint)
```

Передаёт управление Compile с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает Compile(true)
```

<a id="sym-123458"></a>

## UChooserTable::OnDependencyCompiled

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 56 · function

```
void UChooserTable::OnDependencyCompiled(UBlueprint * Blueprint)
```

Передаёт управление Compile с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает Compile(true)
```

<a id="sym-123459"></a>

## UChooserTable::AddCompileDependency

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 57 · prototype

```
void UChooserTable::AddCompileDependency(const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0124.md#sym-123193)

<a id="sym-123460"></a>

## UChooserTable::PostEditUndo

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 60 · prototype

```
void UChooserTable::PostEditUndo()
```

[Разбор связанной реализации](symbols-0124.md#sym-123205)

<a id="sym-123461"></a>

## UChooserTable::PostEditChangeProperty

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 61 · prototype

```
void UChooserTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0124.md#sym-123206)

<a id="sym-123462"></a>

## UChooserTable::SetDebugSelectedRow

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 64 · function

```
void UChooserTable::SetDebugSelectedRow(int32 Index) const
```

AST · строки 64–64

```
64 Записывает в DebugSelectedRows значение { Index }
```

<a id="sym-123463"></a>

## UChooserTable::SetDebugSelectedRows

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 65 · function

```
void UChooserTable::SetDebugSelectedRows(const TArray<int32> & Indices) const
```

Выполняет присваивание DebugSelectedRows из Indices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в DebugSelectedRows значение Indices
```

<a id="sym-123464"></a>

## UChooserTable::GetDebugSelectedRows

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 66 · function

```
const TArray<int32> & UChooserTable::GetDebugSelectedRows() const
```

Границы Ctags · строки 66–66

```
66 Возвращает DebugSelectedRows
```

<a id="sym-123465"></a>

## UChooserTable::HasDebugTarget

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 67 · function

```
bool UChooserTable::HasDebugTarget() const
```

AST · строки 67–67

```
67 Возвращает !DebugTargetName.IsEmpty()
```

<a id="sym-123466"></a>

## UChooserTable::SetDebugTarget

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 69 · function

```
void UChooserTable::SetDebugTarget(FString Name)
```

Выполняет присваивание DebugTargetName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в DebugTargetName значение Name
```

<a id="sym-123467"></a>

## UChooserTable::ResetDebugTarget

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 70 · function

```
void UChooserTable::ResetDebugTarget()
```

AST · строки 70–70

```
70 Записывает в DebugTargetName значение ""
```

<a id="sym-123468"></a>

## UChooserTable::GetDebugTargetName

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 71 · function

```
const FString & UChooserTable::GetDebugTargetName() const
```

Границы Ctags · строки 71–71

```
71 Возвращает DebugTargetName
```

<a id="sym-123469"></a>

## UChooserTable::AddRecentContextObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 74 · prototype

```
void UChooserTable::AddRecentContextObject(const FString & ObjectName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123207)

<a id="sym-123470"></a>

## UChooserTable::IterateRecentContextObjects

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 75 · prototype

```
void UChooserTable::IterateRecentContextObjects(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123208)

<a id="sym-123471"></a>

## UChooserTable::UpdateDebugging

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 76 · prototype

```
void UChooserTable::UpdateDebugging(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123209)

<a id="sym-123472"></a>

## UChooserTable::SetEnableDebugTesting

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 82 · function

```
void UChooserTable::SetEnableDebugTesting(bool bValue)
```

AST · строки 82–85

```
84 Записывает в GetRootChooser()->bEnableDebugTesting значение bValue
```

<a id="sym-123473"></a>

## UChooserTable::GetEnableDebugTesting

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 87 · function

```
bool UChooserTable::GetEnableDebugTesting() const
```

AST · строки 87–90

```
89 Возвращает GetRootChooser()->bEnableDebugTesting
```

<a id="sym-123474"></a>

## UChooserTable::SetDebugTestValuesValid

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 92 · function

```
void UChooserTable::SetDebugTestValuesValid(bool bValue) const
```

AST · строки 92–95

```
94 Записывает в GetRootChooser()->bDebugTestValuesValid значение bValue
```

<a id="sym-123475"></a>

## UChooserTable::GetDebugTestValuesValid

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 97 · function

```
bool UChooserTable::GetDebugTestValuesValid() const
```

AST · строки 97–100

```
99 Возвращает GetRootChooser()->bDebugTestValuesValid
```

<a id="sym-123476"></a>

## UChooserTable::GetRootChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 140 · function

```
UChooserTable * UChooserTable::GetRootChooser()
```

AST · строки 140–140

```
140 Возвращает RootChooser ? RootChooser.Get() : this
```

<a id="sym-123477"></a>

## UChooserTable::GetRootChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 141 · function

```
const UChooserTable * UChooserTable::GetRootChooser() const
```

AST · строки 141–141

```
141 Возвращает RootChooser ? RootChooser.Get() : this
```

<a id="sym-123478"></a>

## UChooserTable::GetContextOwner

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 143 · function

```
UChooserTable * UChooserTable::GetContextOwner()
```

AST · строки 143–143

```
143 Возвращает RootChooser ? RootChooser.Get() : this
```

<a id="sym-123479"></a>

## UChooserTable::GetContextOwner

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 144 · function

```
const UChooserTable * UChooserTable::GetContextOwner() const
```

AST · строки 144–144

```
144 Возвращает RootChooser ? RootChooser.Get() : this
```

<a id="sym-123480"></a>

## UChooserTable::GetContextData

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 154 · function

```
TConstArrayView<FInstancedStruct> UChooserTable::GetContextData() const
```

AST · строки 154–154

```
154 Возвращает GetRootChooser()->ContextData
```

<a id="sym-123481"></a>

## UChooserTable::AddNestedChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 170 · prototype

```
void UChooserTable::AddNestedChooser(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0124.md#sym-123235)

<a id="sym-123482"></a>

## UChooserTable::RemoveNestedChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 171 · prototype

```
void UChooserTable::RemoveNestedChooser(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0124.md#sym-123237)

<a id="sym-123483"></a>

## UChooserTable::AddNestedObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 174 · prototype

```
void UChooserTable::AddNestedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0124.md#sym-123236)

<a id="sym-123484"></a>

## UChooserTable::RemoveNestedObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 175 · prototype

```
void UChooserTable::RemoveNestedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0124.md#sym-123238)

<a id="sym-123485"></a>

## UChooserTable::ResultAssetFilter

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 197 · prototype

```
bool UChooserTable::ResultAssetFilter(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0124.md#sym-123210)

<a id="sym-123486"></a>

## UChooserTable::IsCookedData

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 206 · function

```
bool UChooserTable::IsCookedData() const
```

AST · строки 206–213

```
208 Ветка препроцессора — #if WITH_EDITORONLY_DATA
209   Возвращает bIsCookedPackage
210   Ветка препроцессора — #else
211     Возвращает true
```

<a id="sym-123487"></a>

## UChooserTable::EvaluateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 214 · prototype

```
FObjectChooserBase::EIteratorStatus UChooserTable::EvaluateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

[Разбор связанной реализации](symbols-0124.md#sym-123211)

<a id="sym-123488"></a>

## UChooserTable::EvaluateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 215 · prototype

```
FObjectChooserBase::EIteratorStatus UChooserTable::EvaluateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback Callback)
```

[Разбор связанной реализации](symbols-0124.md#sym-123213)

<a id="sym-123489"></a>

## UChooserTable::IterateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 216 · prototype

```
FObjectChooserBase::EIteratorStatus UChooserTable::IterateChooser(FChooserEvaluationContext & Context,const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

[Разбор связанной реализации](symbols-0124.md#sym-123216)

<a id="sym-123490"></a>

## UChooserTable::IterateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 217 · prototype

```
FObjectChooserBase::EIteratorStatus UChooserTable::IterateChooser(const UChooserTable * Chooser,FObjectChooserBase::FObjectChooserIteratorCallback Callback)
```

[Разбор связанной реализации](symbols-0124.md#sym-123215)

<a id="sym-123491"></a>

## FNestedChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 225 · prototype

```
void FNestedChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123226)

<a id="sym-123492"></a>

## FNestedChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 226 · prototype

```
UObject * FNestedChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123228)

<a id="sym-123493"></a>

## FNestedChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 227 · prototype

```
EIteratorStatus FNestedChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123230)

<a id="sym-123494"></a>

## FNestedChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 228 · prototype

```
EIteratorStatus FNestedChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserSoftObjectIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123231)

<a id="sym-123495"></a>

## FNestedChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 229 · prototype

```
EIteratorStatus FNestedChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123232)

<a id="sym-123496"></a>

## FNestedChooser::GetDebugName

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 230 · prototype

```
void FNestedChooser::GetDebugName(FString & OutDebugName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123233)

<a id="sym-123497"></a>

## FNestedChooser::FNestedChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 234 · prototype

```
FNestedChooser::FNestedChooser()
```

[Разбор связанной реализации](symbols-0124.md#sym-123225)

<a id="sym-123498"></a>

## FEvaluateChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 244 · prototype

```
void FEvaluateChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123217)

<a id="sym-123499"></a>

## FEvaluateChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 245 · prototype

```
UObject * FEvaluateChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123219)

<a id="sym-123500"></a>

## FEvaluateChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 246 · prototype

```
EIteratorStatus FEvaluateChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123221)

<a id="sym-123501"></a>

## FEvaluateChooser::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 247 · prototype

```
EIteratorStatus FEvaluateChooser::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserSoftObjectIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123222)

<a id="sym-123502"></a>

## FEvaluateChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 248 · prototype

```
EIteratorStatus FEvaluateChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123223)

<a id="sym-123503"></a>

## FEvaluateChooser::GetDebugName

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 249 · prototype

```
void FEvaluateChooser::GetDebugName(FString & OutDebugName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123224)

<a id="sym-123504"></a>

## FEvaluateChooser::GetReferencedObject

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 252 · function

```
UObject * FEvaluateChooser::GetReferencedObject() const
```

AST · строки 252–252

```
252 Возвращает Chooser
```

<a id="sym-123505"></a>

## FEvaluateChooser::FEvaluateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 256 · function

```
FEvaluateChooser::FEvaluateChooser()
```

AST · строки 256–256

```
256 Инициализирует — : Chooser(nullptr)
256 Пустое тело функции.
```

<a id="sym-123506"></a>

## FEvaluateChooser::FEvaluateChooser

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 257 · function

```
FEvaluateChooser::FEvaluateChooser(TObjectPtr<UChooserTable> Table)
```

AST · строки 257–257

```
257 Инициализирует — : Chooser(Table)
257 Пустое тело функции.
```

<a id="sym-123507"></a>

## UDEPRECATED_ObjectChooser_EvaluateChooser::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/Chooser.h, строка 271 · function

```
void UDEPRECATED_ObjectChooser_EvaluateChooser::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 271–276

```
273 Вызывает OutInstancedStruct.InitializeAs(FEvaluateChooser::StaticStruct())
274 Объявляет — FEvaluateChooser& AssetChooser = OutInstancedStruct.GetMutable<FEvaluateChooser>();
275 Записывает в AssetChooser.Chooser значение Chooser
```

<a id="sym-123508"></a>

## UChooserFunctionLibrary::EvaluateChooser

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 31 · prototype

```
UE_API UObject * UChooserFunctionLibrary::EvaluateChooser(const UObject * ContextObject,const UChooserTable * ChooserTable,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0124.md#sym-123243)

Комментарий исходника

```
Evaluate a chooser table and return the selected UObject, or null

@param ContextObject			(in) An Object from which the parameters to the Chooser Table will be read
@param ChooserTable			(in) The ChooserTable asset
@param ObjectClass			(in) Expected type of result object
```

<a id="sym-123509"></a>

## UChooserFunctionLibrary::EvaluateChooserMulti

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 41 · prototype

```
UE_API TArray<UObject * > UChooserFunctionLibrary::EvaluateChooserMulti(const UObject * ContextObject,const UChooserTable * ChooserTable,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0124.md#sym-123265)

Комментарий исходника

```
Evaluate a chooser table and return the list of all selected UObjects

@param ContextObject			(in) An Object from which the parameters to the Chooser Table will be read
@param ChooserTable			(in) The ChooserTable asset
@param ObjectClass			(in) Expected type of result objects
```

<a id="sym-123510"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBase

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 52 · prototype

```
UE_API UObject * UChooserFunctionLibrary::EvaluateObjectChooserBase(struct FChooserEvaluationContext & Context,const struct FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123256)

Комментарий исходника

```
Evaluate an ObjectChooserBase and return the selected UObject, or null

@param Context			(in) A struct reference to the chooser evaluation context
@param ObjectChooser		(in) An Instanced struct containing an ObjectChooserBase implementation, such as EvaluateChooser, or EvaluateProxyAsset
@param ObjectClass		(in) Expected type of result object (or the type of UClass if bResultIsClass is true)
@param bResultIsClass		(in) The Object being returned is a UClass, and the ObjectClass parameter indicates what it must be a subclass of
```

<a id="sym-123511"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseSoft

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 56 · prototype

```
UE_API TSoftObjectPtr<UObject> UChooserFunctionLibrary::EvaluateObjectChooserBaseSoft(struct FChooserEvaluationContext & Context,const struct FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123258)

<a id="sym-123512"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 67 · prototype

```
UE_API TArray<UObject * > UChooserFunctionLibrary::EvaluateObjectChooserBaseMulti(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123259)

Комментарий исходника

```
Evaluate a chooser table and return all selected UObjects

@param Context			(in) A struct reference to the chooser evaluation context
@param ObjectChooser		(in) An Instanced struct containing an ObjectChooserBase implementation, such as EvaluateChooser, or EvaluateProxyAsset
@param ObjectClass		(in) Expected type of result object (or the type of UClass if bResultIsClass is true)
@param bResultIsClass		(in) The Object being returned is a UClass, and the ObjectClass parameter indicates what it must be a subclass of
```

<a id="sym-123513"></a>

## UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 70 · prototype

```
UE_API TArray<TSoftObjectPtr<UObject>> UChooserFunctionLibrary::EvaluateObjectChooserBaseMultiSoft(FChooserEvaluationContext & Context,const FInstancedStruct & ObjectChooser,TSubclassOf<UObject> ObjectClass,bool bResultIsClass=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123261)

<a id="sym-123514"></a>

## UChooserFunctionLibrary::AddChooserObjectInput

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 79 · prototype

```
UE_API void UChooserFunctionLibrary::AddChooserObjectInput(FChooserEvaluationContext & Context,UObject * Object)
```

[Разбор связанной реализации](symbols-0124.md#sym-123245)

Комментарий исходника

```
Add an Object to a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Object				(in) The Object to add
```

<a id="sym-123515"></a>

## UChooserFunctionLibrary::GetChooserObjectInput

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 88 · prototype

```
UObject * UChooserFunctionLibrary::GetChooserObjectInput(FChooserEvaluationContext & Context,int32 Index,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0124.md#sym-123246)

Комментарий исходника

```
Get an Object from a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Index				(in) the context index to get the object from
```

<a id="sym-123516"></a>

## UChooserFunctionLibrary::GetChooserObject

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 98 · prototype

```
UObject * UChooserFunctionLibrary::GetChooserObject(FChooserEvaluationContext & Context,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0124.md#sym-123247)

Комментарий исходника

```
Get an Object from a ChooserEvaluation context by class or interface
Experimental, this feature might be removed without warning, not for production use

@param Context			(in) A struct reference to the chooser evaluation context
@param ObjectClass		(in) the wanted object class or interface
```

<a id="sym-123517"></a>

## UChooserFunctionLibrary::AddChooserStructInput

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 107 · prototype

```
UE_API void UChooserFunctionLibrary::AddChooserStructInput(FChooserEvaluationContext & Context,int32 Value)
```

[Разбор связанной реализации](symbols-0124.md#sym-123248)

Комментарий исходника

```
Add a Struct to a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Object				(in) The Object to add
```

<a id="sym-123518"></a>

## UChooserFunctionLibrary::DECLARE_FUNCTION

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 109 · prototype

```
UChooserFunctionLibrary::DECLARE_FUNCTION(execAddChooserStructInput)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-123519"></a>

## UChooserFunctionLibrary::AddChooserStructInputOutput

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 118 · prototype

```
UE_API void UChooserFunctionLibrary::AddChooserStructInputOutput(FChooserEvaluationContext & Context,int32 Value)
```

[Разбор связанной реализации](symbols-0124.md#sym-123250)

Комментарий исходника

```
Add a Struct with output to a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Object				(in) The Object to add
```

<a id="sym-123520"></a>

## UChooserFunctionLibrary::DECLARE_FUNCTION

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 120 · prototype

```
UChooserFunctionLibrary::DECLARE_FUNCTION(execAddChooserStructInputOutput)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-123521"></a>

## UChooserFunctionLibrary::GetChooserStructOutput

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 129 · prototype

```
UE_API void UChooserFunctionLibrary::GetChooserStructOutput(FChooserEvaluationContext & Context,int Index,int32 & Value)
```

[Разбор связанной реализации](symbols-0124.md#sym-123252)

Комментарий исходника

```
Get a Struct to a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Object				(in) The Object to add
```

<a id="sym-123522"></a>

## UChooserFunctionLibrary::DECLARE_FUNCTION

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 131 · prototype

```
UChooserFunctionLibrary::DECLARE_FUNCTION(execGetChooserStructOutput)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-123523"></a>

## UChooserFunctionLibrary::GetChooserStructOutputArray

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 140 · prototype

```
UE_API void UChooserFunctionLibrary::GetChooserStructOutputArray(FChooserEvaluationContext & Context,int Index,TArray<int32> & Value)
```

[Разбор связанной реализации](symbols-0124.md#sym-123254)

Комментарий исходника

```
Get a Struct to a ChooserEvaluation context

@param Context			(in) A struct reference to the chooser evaluation context
@param Object				(in) The Object to add
```

<a id="sym-123524"></a>

## UChooserFunctionLibrary::DECLARE_FUNCTION

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 142 · prototype

```
UChooserFunctionLibrary::DECLARE_FUNCTION(execGetChooserStructOutputArray)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-123525"></a>

## UChooserFunctionLibrary::MakeEvaluateChooser

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 150 · prototype

```
UE_API FInstancedStruct UChooserFunctionLibrary::MakeEvaluateChooser(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0124.md#sym-123263)

Комментарий исходника

```
Create an EvaluateChooser struct

@param Chooser				(in) the ChooserTable asset to evaluate
```

<a id="sym-123526"></a>

## UChooserFunctionLibrary::MakeChooserEvaluationContext

Plugins/Chooser/Source/Chooser/Public/ChooserFunctionLibrary.h, строка 154 · prototype

```
UE_API FChooserEvaluationContext UChooserFunctionLibrary::MakeChooserEvaluationContext()
```

[Разбор связанной реализации](symbols-0124.md#sym-123264)

<a id="sym-123527"></a>

## FChooserIndexArray::FIndexData::FIndexData

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 13 · function

```
FChooserIndexArray::FIndexData::FIndexData(uint32 InIndex)
```

AST · строки 13–13

```
13 Инициализирует — : Index(InIndex), Cost(0)
13 Пустое тело функции.
```

<a id="sym-123528"></a>

## FChooserIndexArray::FIndexData::FIndexData

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 15 · function

```
FChooserIndexArray::FIndexData::FIndexData(uint32 InIndex,float InCost)
```

AST · строки 15–15

```
15 Инициализирует — : Index(InIndex), Cost(InCost)
15 Пустое тело функции.
```

<a id="sym-123529"></a>

## FChooserIndexArray::FIndexData::operator uint32

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 18 · function

```
FChooserIndexArray::FIndexData::operator uint32() const
```

Границы Ctags · строки 18–18

```
18 Возвращает Index
```

<a id="sym-123530"></a>

## FChooserIndexArray::FIndexData::operator <

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 22 · function

```
bool FChooserIndexArray::FIndexData::operator <(const FIndexData & Other) const
```

Результат определяет оператор < для левого операнда Cost и правого операнда Other.Cost.

AST · строки 22–22

```
22 Возвращает Cost < Other.Cost
```

<a id="sym-123531"></a>

## FChooserIndexArray::FChooserIndexArray

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 25 · function

```
FChooserIndexArray::FChooserIndexArray(FIndexData * InData,uint32 InMaxSize)
```

AST · строки 25–25

```
25 Инициализирует — : Data(InData), MaxSize(InMaxSize), Size(0)
25 Пустое тело функции.
```

<a id="sym-123532"></a>

## FChooserIndexArray::begin

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 30 · function

```
iterator FChooserIndexArray::begin()
```

AST · строки 30–30

```
30 Возвращает Data
```

<a id="sym-123533"></a>

## FChooserIndexArray::begin

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 31 · function

```
const_iterator FChooserIndexArray::begin() const
```

AST · строки 31–31

```
31 Возвращает Data
```

<a id="sym-123534"></a>

## FChooserIndexArray::end

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 32 · function

```
iterator FChooserIndexArray::end()
```

AST · строки 32–32

```
32 Возвращает Data + Size
```

<a id="sym-123535"></a>

## FChooserIndexArray::end

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 33 · function

```
const_iterator FChooserIndexArray::end() const
```

AST · строки 33–33

```
33 Возвращает Data + Size
```

<a id="sym-123536"></a>

## FChooserIndexArray::Push

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 36 · function

```
void FChooserIndexArray::Push(const FIndexData & Value)
```

AST · строки 36–40

```
38 Вызывает check(Size < MaxSize)
39 Записывает в Data[Size++] значение Value
```

<a id="sym-123537"></a>

## FChooserIndexArray::IsEmpty

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 42 · function

```
bool FChooserIndexArray::IsEmpty() const
```

Результат определяет оператор == для левого операнда Size и правого операнда 0.

AST · строки 42–45

```
44 Возвращает Size == 0
```

<a id="sym-123538"></a>

## FChooserIndexArray::Num

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 47 · function

```
uint32 FChooserIndexArray::Num() const
```

AST · строки 47–50

```
49 Возвращает Size
```

<a id="sym-123539"></a>

## FChooserIndexArray::SetNum

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 52 · function

```
void FChooserIndexArray::SetNum(uint32 Num)
```

AST · строки 52–56

```
54 Вызывает check(Num <= MaxSize)
55 Записывает в Size значение Num
```

<a id="sym-123540"></a>

## FChooserIndexArray::operator [] 

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 58 · function

```
FIndexData & FChooserIndexArray::operator [] (uint32 Index)
```

Границы Ctags · строки 58–62

```
60 Вызывает check(Index < MaxSize)
61 Возвращает Data[Index]
```

<a id="sym-123541"></a>

## FChooserIndexArray::operator [] 

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 64 · function

```
const FIndexData & FChooserIndexArray::operator [] (uint32 Index) const
```

Границы Ctags · строки 64–68

```
66 Вызывает check(Index < MaxSize)
67 Возвращает Data[Index]
```

<a id="sym-123542"></a>

## FChooserIndexArray::operator =

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 70 · function

```
void FChooserIndexArray::operator =(const FChooserIndexArray & Other)
```

AST · строки 70–75

```
72 Вызывает check(MaxSize >= Other.Size)
73 Записывает в Size значение Other.Size
74 Вызывает FMemory::Memcpy(Data,Other.Data, Size*sizeof(FIndexData))
```

<a id="sym-123543"></a>

## FChooserIndexArray::GetData

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 77 · function

```
FIndexData * FChooserIndexArray::GetData()
```

AST · строки 77–77

```
77 Возвращает Data
```

<a id="sym-123544"></a>

## FChooserIndexArray::HasCosts

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 79 · function

```
bool FChooserIndexArray::HasCosts() const
```

AST · строки 79–79

```
79 Возвращает bHasCosts
```

<a id="sym-123545"></a>

## FChooserIndexArray::SetHasCosts

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 80 · function

```
void FChooserIndexArray::SetHasCosts()
```

Выполняет присваивание bHasCosts из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в bHasCosts значение true
```

<a id="sym-123546"></a>

## GetData

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 88 · function

```
FChooserIndexArray::FIndexData * GetData(FChooserIndexArray & Array)
```

Возвращает результат Array.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Array.GetData()
```

<a id="sym-123547"></a>

## GetNum

Plugins/Chooser/Source/Chooser/Public/ChooserIndexArray.h, строка 93 · function

```
uint32 GetNum(FChooserIndexArray & Array)
```

Возвращает результат Array.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Array.Num()
```

<a id="sym-123548"></a>

## FChooserParameterNameBase::GetValue

Plugins/Chooser/Source/Chooser/Public/ChooserParameterName.h, строка 16 · function

```
bool FChooserParameterNameBase::GetValue(FChooserEvaluationContext & Context,FName & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-123549"></a>

## FChooserParameterNameBase::SetValue

Plugins/Chooser/Source/Chooser/Public/ChooserParameterName.h, строка 17 · function

```
bool FChooserParameterNameBase::SetValue(FChooserEvaluationContext & Context,const FName & InValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-123550"></a>

## FChooserParameterNameBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/ChooserParameterName.h, строка 20 · function

```
FLinearColor FChooserParameterNameBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.4f, 0.910000f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLinearColor(0.0f, 0.4f, 0.910000f, 1.0f)
```

<a id="sym-123551"></a>

## UE::Chooser::FCompiledBindingElement::FCompiledBindingElement

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 23 · function

```
UE::Chooser::FCompiledBindingElement::FCompiledBindingElement()
```

AST · строки 23–25

```
23 Инициализирует — : bIsFunction(false), Offset(0)
24 Пустое тело функции.
```

<a id="sym-123552"></a>

## UE::Chooser::FCompiledBindingElement::FCompiledBindingElement

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 27 · function

```
UE::Chooser::FCompiledBindingElement::FCompiledBindingElement(int InOffset)
```

AST · строки 27–32

```
29 Записывает в bIsFunction значение false
30 Записывает в Offset значение InOffset
31 Записывает в Mask значение 0
```

<a id="sym-123553"></a>

## UE::Chooser::FCompiledBindingElement::FCompiledBindingElement

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 34 · function

```
UE::Chooser::FCompiledBindingElement::FCompiledBindingElement(UFunction * InFunction)
```

AST · строки 34–38

```
36 Записывает в bIsFunction значение true
37 Записывает в Function значение InFunction
```

<a id="sym-123554"></a>

## FChooserPropertyBinding::~FChooserPropertyBinding

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 86 · prototype

```
FChooserPropertyBinding::~FChooserPropertyBinding()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123555"></a>

## FChooserPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 103 · function

```
void FChooserPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-123556"></a>

## FChooserPropertyBinding::GetUniqueId

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 108 · prototype

```
UE_API FName FChooserPropertyBinding::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0124.md#sym-123274)

<a id="sym-123557"></a>

## FChooserPropertyBinding::Compile

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 110 · prototype

```
UE_API void FChooserPropertyBinding::Compile(IHasContextClass * HasContext,bool bForce=false)
```

[Разбор связанной реализации](symbols-0124.md#sym-123277)

<a id="sym-123558"></a>

## FChooserPropertyBinding::GetValuePtr

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 113 · prototype

```
bool FChooserPropertyBinding::GetValuePtr(FChooserEvaluationContext & Context,T * & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123570)

<a id="sym-123559"></a>

## FChooserPropertyBinding::GetStructPtr

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 116 · prototype

```
bool FChooserPropertyBinding::GetStructPtr(FChooserEvaluationContext & Context,T * & Value,UStruct const * & StructType) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123571)

<a id="sym-123560"></a>

## FChooserPropertyBinding::GetStructValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 119 · prototype

```
bool FChooserPropertyBinding::GetStructValue(FChooserEvaluationContext & Context,T & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123572)

<a id="sym-123561"></a>

## FChooserPropertyBinding::GetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 122 · prototype

```
bool FChooserPropertyBinding::GetValue(FChooserEvaluationContext & Context,T & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123573)

<a id="sym-123562"></a>

## FChooserPropertyBinding::SetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 125 · prototype

```
TEnableIf<TIsArithmetic<T>::Value,bool>::Type FChooserPropertyBinding::SetValue(FChooserEvaluationContext & Context,const T & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123574)

<a id="sym-123563"></a>

## FChooserPropertyBinding::SetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 128 · prototype

```
TEnableIf<!TIsArithmetic<T>::Value,bool>::Type FChooserPropertyBinding::SetValue(FChooserEvaluationContext & Context,const T & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123575)

<a id="sym-123564"></a>

## FChooserEnumPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 140 · prototype

```
UE_API void FChooserEnumPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

[Разбор связанной реализации](symbols-0124.md#sym-123278)

<a id="sym-123565"></a>

## FChooserObjectPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 153 · prototype

```
UE_API void FChooserObjectPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

[Разбор связанной реализации](symbols-0124.md#sym-123279)

<a id="sym-123566"></a>

## FChooserStructPropertyBinding::SetPropertyData

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 166 · prototype

```
UE_API void FChooserStructPropertyBinding::SetPropertyData(const IHasContextClass * HasContext,FField * Property)
```

[Разбор связанной реализации](symbols-0124.md#sym-123280)

<a id="sym-123567"></a>

## UE::Chooser::RuntimeValidateContext

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 208 · prototype

```
void UE::Chooser::RuntimeValidateContext(const UObject * Asset,const TArray<FInstancedStruct> & ContextData,FChooserEvaluationContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123281)

<a id="sym-123568"></a>

## UE::Chooser::ResolvePropertyChain

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 224 · prototype

```
bool UE::Chooser::ResolvePropertyChain(FChooserEvaluationContext & Context,const FChooserPropertyBinding & Binding,FResolvedPropertyChainResult & Result)
```

[Разбор связанной реализации](symbols-0124.md#sym-123284)

<a id="sym-123569"></a>

## UE::Chooser::CopyPropertyChain

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 227 · prototype

```
void UE::Chooser::CopyPropertyChain(const TArray<FBindingChainElement> & InBindingChain,FChooserPropertyBinding & OutPropertyBinding)
```

[Разбор связанной реализации](symbols-0124.md#sym-123285)

<a id="sym-123570"></a>

## FChooserPropertyBinding::GetValuePtr

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 232 · function

```
bool FChooserPropertyBinding::GetValuePtr(FChooserEvaluationContext & Context,T * & OutResult) const
```

AST · строки 232–246

```
234 Объявляет — using namespace UE::Chooser;
236 Объявляет — FResolvedPropertyChainResult Result;
237 Если (ResolvePropertyChain(Context, *this, Result))
239   Если (Result.Function == nullptr)
241     Записывает в OutResult значение reinterpret_cast<T*>(Result.Container + Result.PropertyOffset)
242     Возвращает true
245 Возвращает false
```

<a id="sym-123571"></a>

## FChooserPropertyBinding::GetStructPtr

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 249 · function

```
bool FChooserPropertyBinding::GetStructPtr(FChooserEvaluationContext & Context,T * & OutResult,UStruct const * & OutStructType) const
```

AST · строки 249–264

```
251 Объявляет — using namespace UE::Chooser;
253 Объявляет — FResolvedPropertyChainResult Result;
254 Если (ResolvePropertyChain(Context, *this, Result))
256   Если (Result.Function == nullptr)
258     Записывает в OutResult значение reinterpret_cast<T*>(Result.Container + Result.PropertyOffset)
259     Записывает в OutStructType значение Result.StructType
260     Возвращает true
263 Возвращает false
```

<a id="sym-123572"></a>

## FChooserPropertyBinding::GetStructValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 267 · function

```
bool FChooserPropertyBinding::GetStructValue(FChooserEvaluationContext & Context,T & OutResult) const
```

AST · строки 267–286

```
269 Объявляет — UE::Chooser::FResolvedPropertyChainResult Result;
270 Если (ResolvePropertyChain(Context, *this, Result))
272   Если (Result.Function)
274     Объявляет — UObject* Object = reinterpret_cast<UObject*>(Result.Container);
275     Вызывает Object->ProcessEvent(Result.Function, &OutResult)
276     Возвращает true
278   Иначе
280     Записывает в OutResult значение *reinterpret_cast<T*>(Result.Container + Result.PropertyOffset)
281     Возвращает true
285 Возвращает false
```

<a id="sym-123573"></a>

## FChooserPropertyBinding::GetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 289 · function

```
bool FChooserPropertyBinding::GetValue(FChooserEvaluationContext & Context,T & OutResult) const
```

AST · строки 289–397

```
291 Объявляет — using namespace UE::Chooser;
293 Объявляет — FResolvedPropertyChainResult Result;
294 Если (ResolvePropertyChain(Context, *this, Result))
296   Если (Result.Function == nullptr)
298     Выбор ветви — switch (Result.PropertyType)
300       Ветка EChooserPropertyAccessType::Float
302         Объявляет — float FloatResult = *reinterpret_cast<float*>(Result.Container + Result.PropertyOffset);
303         Записывает в OutResult значение static_cast<T>(FloatResult)
304         Выходит из ближайшего цикла или switch — break;
306       Ветка EChooserPropertyAccessType::Double
308         Объявляет — double DoubleResult = *reinterpret_cast<double*>(Result.Container + Result.PropertyOffset);
309         Записывает в OutResult значение static_cast<T>(DoubleResult)
310         Выходит из ближайшего цикла или switch — break;
312       Ветка EChooserPropertyAccessType::Int32
314         Объявляет — int32 IntResult = *reinterpret_cast<int*>(Result.Container + Result.PropertyOffset);
315         Записывает в OutResult значение static_cast<T>(IntResult)
316         Выходит из ближайшего цикла или switch — break;
318       Ветка EChooserPropertyAccessType::Bool
320         Объявляет — uint8* ByteValue = Result.Container + Result.PropertyOffset;
321         Записывает в OutResult значение !!(*ByteValue & Result.Mask)
322         Выходит из ближайшего цикла или switch — break;
324       Ветка default
325         Записывает в OutResult значение *reinterpret_cast<T*>(Result.Container + Result.PropertyOffset)
326         Выходит из ближайшего цикла или switch — break;
329   Иначе
331     Объявляет — UObject* Object = reinterpret_cast<UObject*>(Result.Container);
332     Если (Result.Function->IsNative())
334       Объявляет — FFrame Stack(Object, Result.Function, nullptr, nullptr, Result.Function->ChildProperties);
335       Выбор ветви — switch (Result.PropertyType)
337         Ветка EChooserPropertyAccessType::Float
339           Объявляет — float FloatResult = 0;
340           Вызывает Result.Function->Invoke(Object, Stack, &FloatResult)
341           Записывает в OutResult значение static_cast<T>(FloatResult)
342           Выходит из ближайшего цикла или switch — break;
344         Ветка EChooserPropertyAccessType::Double
346           Объявляет — double DoubleResult = 0;
347           Вызывает Result.Function->Invoke(Object, Stack, &DoubleResult)
348           Записывает в OutResult значение static_cast<T>(DoubleResult)
349           Выходит из ближайшего цикла или switch — break;
351         Ветка EChooserPropertyAccessType::Int32
353           Объявляет — int32 IntResult = 0;
354           Вызывает Result.Function->Invoke(Object, Stack, &IntResult)
355           Записывает в OutResult значение static_cast<T>(IntResult)
356           Выходит из ближайшего цикла или switch — break;
358         Ветка default
359           Вызывает Result.Function->Invoke(Object, Stack, &OutResult)
360           Выходит из ближайшего цикла или switch — break;
363     Иначе
365       Выбор ветви — switch (Result.PropertyType)
367         Ветка EChooserPropertyAccessType::Float
369           Объявляет — float FloatResult = 0;
370           Вызывает Object->ProcessEvent(Result.Function, &FloatResult)
371           Записывает в OutResult значение static_cast<T>(FloatResult)
372           Выходит из ближайшего цикла или switch — break;
374         Ветка EChooserPropertyAccessType::Double
376           Объявляет — double DoubleResult = 0;
377           Вызывает Object->ProcessEvent(Result.Function, &DoubleResult)
378           Записывает в OutResult значение static_cast<T>(DoubleResult)
379           Выходит из ближайшего цикла или switch — break;
381         Ветка EChooserPropertyAccessType::Int32
383           Объявляет — int32 IntResult = 0;
384           Вызывает Object->ProcessEvent(Result.Function, &IntResult)
385           Записывает в OutResult значение static_cast<T>(IntResult)
386           Выходит из ближайшего цикла или switch — break;
388         Ветка default
389           Вызывает Object->ProcessEvent(Result.Function, &OutResult)
390           Выходит из ближайшего цикла или switch — break;
394   Возвращает true
396 Возвращает false
```

<a id="sym-123574"></a>

## FChooserPropertyBinding::SetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 400 · function

```
TEnableIf<TIsArithmetic<T>::Value,bool>::Type FChooserPropertyBinding::SetValue(FChooserEvaluationContext & Context,const T & Value) const
```

AST · строки 400–452

```
402 Объявляет — using namespace UE::Chooser;
404 Объявляет — FResolvedPropertyChainResult Result;
405 Если (ResolvePropertyChain(Context, *this, Result))
407   Если (Result.Function == nullptr)
409     Выбор ветви — switch (Result.PropertyType)
411       Ветка EChooserPropertyAccessType::None
413         Записывает в *reinterpret_cast<T*>(Result.Container + Result.PropertyOffset) значение Value
414         Выходит из ближайшего цикла или switch — break;
416       Ветка EChooserPropertyAccessType::Float
418         Записывает в *reinterpret_cast<float*>(Result.Container + Result.PropertyOffset) значение static_cast<float>(Value)
419         Выходит из ближайшего цикла или switch — break;
421       Ветка EChooserPropertyAccessType::Double
423         Записывает в *reinterpret_cast<double*>(Result.Container + Result.PropertyOffset) значение static_cast<double>(Value)
424         Выходит из ближайшего цикла или switch — break;
426       Ветка EChooserPropertyAccessType::Int32
428         Записывает в *reinterpret_cast<int*>(Result.Container + Result.PropertyOffset) значение static_cast<int>(Value)
429         Выходит из ближайшего цикла или switch — break;
431       Ветка EChooserPropertyAccessType::Bool
433         Объявляет — uint8* ByteValue = Result.Container + Result.PropertyOffset;
434         Если (Result.Mask == 255)
436           Записывает в *reinterpret_cast<bool*>(Result.Container + Result.PropertyOffset) значение static_cast<bool>(Value)
438         Иначе
440           Записывает в *ByteValue значение ((*ByteValue) & ~Result.Mask) | (Value ? Result.Mask : 0)
442         Выходит из ближайшего цикла или switch — break;
444       Ветка default
445         Записывает в *reinterpret_cast<T*>(Result.Container + Result.PropertyOffset) значение Value
446         Выходит из ближайшего цикла или switch — break;
448     Возвращает true
451 Возвращает false
```

<a id="sym-123575"></a>

## FChooserPropertyBinding::SetValue

Plugins/Chooser/Source/Chooser/Public/ChooserPropertyAccess.h, строка 455 · function

```
TEnableIf<!TIsArithmetic<T>::Value,bool>::Type FChooserPropertyBinding::SetValue(FChooserEvaluationContext & Context,const T & Value) const
```

AST · строки 455–469

```
457 Объявляет — using namespace UE::Chooser;
459 Объявляет — FResolvedPropertyChainResult Result;
460 Если (ResolvePropertyChain(Context, *this, Result))
462   Если (Result.Function == nullptr)
464     Записывает в *reinterpret_cast<T*>(Result.Container + Result.PropertyOffset) значение Value
465     Возвращает true
468 Возвращает false
```

<a id="sym-123576"></a>

## UChooserSignature::UChooserSignature

Plugins/Chooser/Source/Chooser/Public/ChooserSignature.h, строка 20 · function

```
UChooserSignature::UChooserSignature()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-123577"></a>

## UChooserSignature::GetContextData

Plugins/Chooser/Source/Chooser/Public/ChooserSignature.h, строка 35 · function

```
TConstArrayView<FInstancedStruct> UChooserSignature::GetContextData() const
```

AST · строки 35–35

```
35 Возвращает ContextData
```

<a id="sym-123578"></a>

## UChooserSignature::GetContextOwnerName

Plugins/Chooser/Source/Chooser/Public/ChooserSignature.h, строка 36 · function

```
FString UChooserSignature::GetContextOwnerName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает GetName()
```

<a id="sym-123579"></a>

## UChooserSignature::GetContextOwnerAsset

Plugins/Chooser/Source/Chooser/Public/ChooserSignature.h, строка 37 · function

```
UObject * UChooserSignature::GetContextOwnerAsset()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 37–37

```
37 Возвращает this
```

<a id="sym-123580"></a>

## FChooserTrace::OutputChooserEvaluation

Plugins/Chooser/Source/Chooser/Public/ChooserTrace.h, строка 23 · prototype

```
UE_API void FChooserTrace::OutputChooserEvaluation(const UObject * ChooserAsset,const FChooserEvaluationContext & Context,int32 SelectedIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123289)

<a id="sym-123581"></a>

## FChooserTrace::OutputChooserEvaluation

Plugins/Chooser/Source/Chooser/Public/ChooserTrace.h, строка 24 · prototype

```
UE_API void FChooserTrace::OutputChooserEvaluation(const UObject * ChooserAsset,const FChooserEvaluationContext & Context,const FChooserIndexArray & SelectedIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123290)

<a id="sym-123582"></a>

## FChooserTrace::OutputChooserValueArchive

Plugins/Chooser/Source/Chooser/Public/ChooserTrace.h, строка 25 · prototype

```
UE_API void FChooserTrace::OutputChooserValueArchive(const FChooserEvaluationContext & Context,const TCHAR * Key,const FBufferArchive & ValueArchive)
```

[Разбор связанной реализации](symbols-0124.md#sym-123288)

<a id="sym-123583"></a>

## FChooserTrace::OutputChooserValue

Plugins/Chooser/Source/Chooser/Public/ChooserTrace.h, строка 28 · function

```
void FChooserTrace::OutputChooserValue(const FChooserEvaluationContext & Context,const TCHAR * Key,const T & Value)
```

AST · строки 28–33

```
30 Объявляет — FBufferArchive Archive;
31 Операция — Archive << const_cast<T&>(Value)
32 Вызывает OutputChooserValueArchive(Context,Key,Archive)
```

<a id="sym-123584"></a>

## FAnimCurveOverrideList::ComputeHash

Plugins/Chooser/Source/Chooser/Public/ChooserTypes.h, строка 53 · prototype

```
void FAnimCurveOverrideList::ComputeHash()
```

[Разбор связанной реализации](symbols-0124.md#sym-123165)

<a id="sym-123585"></a>

## FChooserPlayerSettings::Serialize

Plugins/Chooser/Source/Chooser/Public/ChooserTypes.h, строка 61 · prototype

```
bool FChooserPlayerSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0124.md#sym-123272)

<a id="sym-123586"></a>

## FChooserPlayerSettings::Serialize

Plugins/Chooser/Source/Chooser/Public/ChooserTypes.h, строка 62 · prototype

```
bool FChooserPlayerSettings::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0124.md#sym-123273)

<a id="sym-123587"></a>

## FEnumContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 37 · prototype

```
UE_API bool FEnumContextProperty::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123310)

<a id="sym-123588"></a>

## FEnumContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 38 · prototype

```
UE_API bool FEnumContextProperty::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123311)

<a id="sym-123589"></a>

## FEnumContextProperty::PostLoad

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 40 · function

```
void FEnumContextProperty::PostLoad()
```

AST · строки 40–51

```
42 Если (PropertyBindingChain_DEPRECATED.Num() > 0)
44   Записывает в Binding.PropertyBindingChain значение PropertyBindingChain_DEPRECATED
45   Вызывает PropertyBindingChain_DEPRECATED.SetNum(0)
46   Ветка препроцессора — #if WITH_EDITORONLY_DATA
47     Записывает в Binding.Enum значение Enum_DEPRECATED
48     Записывает в Enum_DEPRECATED значение nullptr
```

<a id="sym-123590"></a>

## FEnumContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 53 · prototype

```
FEnumContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123591"></a>

## FEnumContextProperty::GetEnum

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 56 · function

```
const UEnum * FEnumContextProperty::GetEnum() const
```

AST · строки 56–56

```
56 Возвращает Binding.Enum
```

<a id="sym-123592"></a>

## FChooserEnumRowData::Evaluate

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 85 · prototype

```
bool FChooserEnumRowData::Evaluate(const uint8 LeftHandSide) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123314)

<a id="sym-123593"></a>

## FEnumColumnBase::EnumChanged

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 94 · function

```
void FEnumColumnBase::EnumChanged(const UEnum * Enum)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-123594"></a>

## FEnumColumn::FEnumColumn

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 102 · prototype

```
UE_API FEnumColumn::FEnumColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123312)

<a id="sym-123595"></a>

## FEnumColumn::Filter

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 117 · prototype

```
UE_API void FEnumColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123315)

<a id="sym-123596"></a>

## FEnumColumn::GetEnum

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 120 · function

```
const UEnum * FEnumColumn::GetEnum() const
```

AST · строки 120–128

```
122 Объявляет — const UEnum* Enum = nullptr;
123 Если (const FChooserParameterEnumBase* Input = InputValue.GetPtr<FChooserParameterEnumBase>())
125   Записывает в Enum значение Input->GetEnum()
127 Возвращает Enum
```

<a id="sym-123597"></a>

## FEnumColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 131 · function

```
bool FEnumColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 131–134

```
133 Возвращает RowValues.IsValidIndex(RowIndex) && RowValues[RowIndex].Evaluate(TestValue)
```

<a id="sym-123598"></a>

## FEnumColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 136 · function

```
void FEnumColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 136–140

```
138 Объявляет — FMemoryReaderView Reader(Value);
139 Операция — Reader << TestValue
```

<a id="sym-123599"></a>

## FEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 142 · prototype

```
UE_API void FEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123316)

<a id="sym-123600"></a>

## FEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 143 · prototype

```
UE_API void FEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123317)

<a id="sym-123601"></a>

## FEnumColumn::EnumChanged

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 145 · prototype

```
UE_API void FEnumColumn::EnumChanged(const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0124.md#sym-123318)

<a id="sym-123602"></a>

## FEnumColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 148 · prototype

```
FEnumColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterEnumBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123603"></a>

## FEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 150 · prototype

```
UE_API void FEnumColumn::PostLoad()
```

[Разбор связанной реализации](symbols-0124.md#sym-123313)

<a id="sym-123604"></a>

## UDEPRECATED_ChooserParameterEnum_ContextProperty::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 162 · function

```
void UDEPRECATED_ChooserParameterEnum_ContextProperty::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 162–167

```
164 Вызывает OutInstancedStruct.InitializeAs(FEnumContextProperty::StaticStruct())
165 Объявляет — FEnumContextProperty& Property = OutInstancedStruct.GetMutable<FEnumContextProperty>();
166 Записывает в Property.Binding.PropertyBindingChain значение PropertyBindingChain
```

<a id="sym-123605"></a>

## UDEPRECATED_ChooserColumnEnum::UDEPRECATED_ChooserColumnEnum

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 175 · prototype

```
UDEPRECATED_ChooserColumnEnum::UDEPRECATED_ChooserColumnEnum()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123606"></a>

## UDEPRECATED_ChooserColumnEnum::UDEPRECATED_ChooserColumnEnum

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 176 · function

```
UDEPRECATED_ChooserColumnEnum::UDEPRECATED_ChooserColumnEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 176–179

```
178 Записывает в InputValue значение ObjectInitializer.CreateDefaultSubobject<UDEPRECATED_ChooserParameterEnum_ContextProperty>(this, "InputValue")
```

<a id="sym-123607"></a>

## UDEPRECATED_ChooserColumnEnum::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/EnumColumn.h, строка 187 · function

```
void UDEPRECATED_ChooserColumnEnum::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 187–196

```
189 Вызывает OutInstancedStruct.InitializeAs(FEnumColumn::StaticStruct())
190 Объявляет — FEnumColumn& Column = OutInstancedStruct.GetMutable<FEnumColumn>();
191 Если (IChooserParameterEnum* InputValueInterface = InputValue.GetInterface())
193   Вызывает InputValueInterface->ConvertToInstancedStruct(Column.InputValue)
195 Записывает в Column.RowValues значение RowValues
```

<a id="sym-123608"></a>

## UFloatAutoPopulator::NativeAutoPopulate

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 37 · function

```
void UFloatAutoPopulator::NativeAutoPopulate(UObject * InObject,bool & OutSuccess,float & OutValue)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-123609"></a>

## FFloatDistanceColumn::FFloatDistanceColumn

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 45 · prototype

```
UE_API FFloatDistanceColumn::FFloatDistanceColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123319)

<a id="sym-123610"></a>

## FFloatDistanceColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 87 · function

```
bool FFloatDistanceColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-123611"></a>

## FFloatDistanceColumn::Filter

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 88 · prototype

```
UE_API void FFloatDistanceColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123323)

<a id="sym-123612"></a>

## FFloatDistanceColumn::HasCosts

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 90 · function

```
bool FFloatDistanceColumn::HasCosts() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–90

```
90 Возвращает true
```

<a id="sym-123613"></a>

## FFloatDistanceColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 94 · prototype

```
UE_API bool FFloatDistanceColumn::EditorTestFilter(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123321)

<a id="sym-123614"></a>

## FFloatDistanceColumn::EditorTestCost

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 95 · prototype

```
UE_API float FFloatDistanceColumn::EditorTestCost(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123322)

<a id="sym-123615"></a>

## FFloatDistanceColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 97 · function

```
void FFloatDistanceColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 97–101

```
99 Объявляет — FMemoryReaderView Reader(Value);
100 Операция — Reader << TestValue
```

<a id="sym-123616"></a>

## FFloatDistanceColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 103 · prototype

```
UE_API void FFloatDistanceColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123324)

<a id="sym-123617"></a>

## FFloatDistanceColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 104 · prototype

```
UE_API void FFloatDistanceColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123325)

<a id="sym-123618"></a>

## FFloatDistanceColumn::AutoPopulates

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 106 · function

```
bool FFloatDistanceColumn::AutoPopulates() const
```

Результат определяет оператор != для левого операнда AutoPopulator и правого операнда nullptr.

AST · строки 106–106

```
106 Возвращает AutoPopulator != nullptr
```

<a id="sym-123619"></a>

## FFloatDistanceColumn::AutoPopulate

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 107 · prototype

```
UE_API void FFloatDistanceColumn::AutoPopulate(int32 RowIndex,UObject * OutputObject)
```

[Разбор связанной реализации](symbols-0124.md#sym-123320)

<a id="sym-123620"></a>

## FFloatDistanceColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 110 · function

```
void FFloatDistanceColumn::PostLoad()
```

AST · строки 110–116

```
112 Если (InputValue.IsValid())
114   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123621"></a>

## FFloatDistanceColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/FloatDistanceColumn.h, строка 118 · prototype

```
FFloatDistanceColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterFloatBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123622"></a>

## FFloatContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 21 · prototype

```
UE_API bool FFloatContextProperty::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123327)

<a id="sym-123623"></a>

## FFloatContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 22 · prototype

```
UE_API bool FFloatContextProperty::SetValue(FChooserEvaluationContext & Context,double Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123326)

<a id="sym-123624"></a>

## FFloatContextProperty::PostLoad

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 30 · function

```
void FFloatContextProperty::PostLoad()
```

AST · строки 30–37

```
32 Если (PropertyBindingChain_DEPRECATED.Num() > 0)
34   Записывает в Binding.PropertyBindingChain значение PropertyBindingChain_DEPRECATED
35   Вызывает PropertyBindingChain_DEPRECATED.SetNum(0)
```

<a id="sym-123625"></a>

## FFloatContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 39 · prototype

```
FFloatContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123626"></a>

## FFloatRangeColumn::FFloatRangeColumn

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 68 · prototype

```
UE_API FFloatRangeColumn::FFloatRangeColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123328)

<a id="sym-123627"></a>

## FFloatRangeColumn::Filter

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 93 · prototype

```
UE_API void FFloatRangeColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123330)

<a id="sym-123628"></a>

## FFloatRangeColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 97 · prototype

```
UE_API bool FFloatRangeColumn::EditorTestFilter(int32 RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123329)

<a id="sym-123629"></a>

## FFloatRangeColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 99 · function

```
void FFloatRangeColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 99–103

```
101 Объявляет — FMemoryReaderView Reader(Value);
102 Операция — Reader << TestValue
```

<a id="sym-123630"></a>

## FFloatRangeColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 105 · prototype

```
UE_API void FFloatRangeColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123331)

<a id="sym-123631"></a>

## FFloatRangeColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 106 · prototype

```
UE_API void FFloatRangeColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123332)

<a id="sym-123632"></a>

## FFloatRangeColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 109 · function

```
void FFloatRangeColumn::PostLoad()
```

AST · строки 109–115

```
111 Если (InputValue.IsValid())
113   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123633"></a>

## FFloatRangeColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 117 · prototype

```
FFloatRangeColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterFloatBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123634"></a>

## UDEPRECATED_ChooserParameterFloat_ContextProperty::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 131 · function

```
void UDEPRECATED_ChooserParameterFloat_ContextProperty::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 131–136

```
133 Вызывает OutInstancedStruct.InitializeAs(FFloatContextProperty::StaticStruct())
134 Объявляет — FFloatContextProperty& Property = OutInstancedStruct.GetMutable<FFloatContextProperty>();
135 Записывает в Property.Binding.PropertyBindingChain значение PropertyBindingChain
```

<a id="sym-123635"></a>

## UDEPRECATED_ChooserColumnFloatRange::UDEPRECATED_ChooserColumnFloatRange

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 144 · function

```
UDEPRECATED_ChooserColumnFloatRange::UDEPRECATED_ChooserColumnFloatRange()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-123636"></a>

## UDEPRECATED_ChooserColumnFloatRange::UDEPRECATED_ChooserColumnFloatRange

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 145 · function

```
UDEPRECATED_ChooserColumnFloatRange::UDEPRECATED_ChooserColumnFloatRange(const FObjectInitializer & ObjectInitializer)
```

AST · строки 145–148

```
147 Записывает в InputValue значение ObjectInitializer.CreateDefaultSubobject<UDEPRECATED_ChooserParameterFloat_ContextProperty>(this, "InputValue")
```

<a id="sym-123637"></a>

## UDEPRECATED_ChooserColumnFloatRange::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/FloatRangeColumn.h, строка 158 · function

```
void UDEPRECATED_ChooserColumnFloatRange::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 158–167

```
160 Вызывает OutInstancedStruct.InitializeAs(FFloatRangeColumn::StaticStruct())
161 Объявляет — FFloatRangeColumn& Column = OutInstancedStruct.GetMutable<FFloatRangeColumn>();
162 Если (IChooserParameterFloat* InputValueInterface = InputValue.GetInterface())
164   Вызывает InputValueInterface->ConvertToInstancedStruct(Column.InputValue)
166 Записывает в Column.RowValues значение RowValues
```

<a id="sym-123638"></a>

## FGameplayTagContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 29 · prototype

```
UE_API bool FGameplayTagContextProperty::GetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer * & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123333)

<a id="sym-123639"></a>

## FGameplayTagContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 30 · prototype

```
UE_API bool FGameplayTagContextProperty::SetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123334)

<a id="sym-123640"></a>

## FGameplayTagContextProperty::PostLoad

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 32 · function

```
void FGameplayTagContextProperty::PostLoad()
```

AST · строки 32–39

```
34 Если (PropertyBindingChain_DEPRECATED.Num() > 0)
36   Записывает в Binding.PropertyBindingChain значение PropertyBindingChain_DEPRECATED
37   Вызывает PropertyBindingChain_DEPRECATED.SetNum(0)
```

<a id="sym-123641"></a>

## FGameplayTagContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 41 · prototype

```
FGameplayTagContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123642"></a>

## FGameplayTagColumn::FGameplayTagColumn

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 58 · prototype

```
UE_API FGameplayTagColumn::FGameplayTagColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123335)

<a id="sym-123643"></a>

## FGameplayTagColumn::TestRow

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 88 · prototype

```
UE_API bool FGameplayTagColumn::TestRow(int32 RowIndex,const FGameplayTagContainer & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123336)

<a id="sym-123644"></a>

## FGameplayTagColumn::Filter

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 90 · prototype

```
UE_API void FGameplayTagColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123337)

<a id="sym-123645"></a>

## FGameplayTagColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 94 · function

```
bool FGameplayTagColumn::EditorTestFilter(int32 RowIndex) const
```

Возвращает результат TestRow с аргументами RowIndex, TestValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает TestRow(RowIndex, TestValue)
```

<a id="sym-123646"></a>

## FGameplayTagColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 99 · function

```
void FGameplayTagColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 99–105

```
101 Объявляет — FMemoryReaderView Reader(Value);
102 Объявляет — FString Tags;
103 Операция — Reader << Tags
104 Вызывает TestValue.FromExportString(Tags)
```

<a id="sym-123647"></a>

## FGameplayTagColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 107 · prototype

```
UE_API void FGameplayTagColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123338)

<a id="sym-123648"></a>

## FGameplayTagColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 108 · prototype

```
UE_API void FGameplayTagColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123339)

<a id="sym-123649"></a>

## FGameplayTagColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 111 · function

```
void FGameplayTagColumn::PostLoad()
```

AST · строки 111–117

```
113 Если (InputValue.IsValid())
115   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123650"></a>

## FGameplayTagColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 119 · prototype

```
FGameplayTagColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterGameplayTagBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123651"></a>

## UDEPRECATED_ChooserParameterGameplayTag_ContextProperty::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 132 · function

```
void UDEPRECATED_ChooserParameterGameplayTag_ContextProperty::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 132–137

```
134 Вызывает OutInstancedStruct.InitializeAs(FGameplayTagContextProperty::StaticStruct())
135 Объявляет — FGameplayTagContextProperty& Property = OutInstancedStruct.GetMutable<FGameplayTagContextProperty>();
136 Записывает в Property.Binding.PropertyBindingChain значение PropertyBindingChain
```

<a id="sym-123652"></a>

## UDEPRECATED_ChooserColumnGameplayTag::UDEPRECATED_ChooserColumnGameplayTag

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 145 · function

```
UDEPRECATED_ChooserColumnGameplayTag::UDEPRECATED_ChooserColumnGameplayTag()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-123653"></a>

## UDEPRECATED_ChooserColumnGameplayTag::UDEPRECATED_ChooserColumnGameplayTag

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 146 · function

```
UDEPRECATED_ChooserColumnGameplayTag::UDEPRECATED_ChooserColumnGameplayTag(const FObjectInitializer & ObjectInitializer)
```

AST · строки 146–149

```
148 Записывает в InputValue значение ObjectInitializer.CreateDefaultSubobject<UDEPRECATED_ChooserParameterGameplayTag_ContextProperty>(this, "InputValue")
```

<a id="sym-123654"></a>

## UDEPRECATED_ChooserColumnGameplayTag::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/GameplayTagColumn.h, строка 163 · function

```
void UDEPRECATED_ChooserColumnGameplayTag::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 163–172

```
165 Вызывает OutInstancedStruct.InitializeAs(FGameplayTagColumn::StaticStruct())
166 Объявляет — FGameplayTagColumn& Column = OutInstancedStruct.GetMutable<FGameplayTagColumn>();
167 Если (IChooserParameterGameplayTag* InputValueInterface = InputValue.GetInterface())
169   Вызывает InputValueInterface->ConvertToInstancedStruct(Column.InputValue)
171 Записывает в Column.RowValues значение RowValues
```

<a id="sym-123655"></a>

## FGameplayTagQueryColumn::FGameplayTagQueryColumn

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 19 · prototype

```
UE_API FGameplayTagQueryColumn::FGameplayTagQueryColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123340)

<a id="sym-123656"></a>

## FGameplayTagQueryColumn::TestRow

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 34 · prototype

```
UE_API bool FGameplayTagQueryColumn::TestRow(int32 RowIndex,const FGameplayTagContainer & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123341)

<a id="sym-123657"></a>

## FGameplayTagQueryColumn::Filter

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 36 · prototype

```
UE_API void FGameplayTagQueryColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123342)

<a id="sym-123658"></a>

## FGameplayTagQueryColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 40 · function

```
bool FGameplayTagQueryColumn::EditorTestFilter(int32 RowIndex) const
```

Возвращает результат TestRow с аргументами RowIndex, TestValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TestRow(RowIndex, TestValue)
```

<a id="sym-123659"></a>

## FGameplayTagQueryColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 45 · function

```
void FGameplayTagQueryColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 45–51

```
47 Объявляет — FMemoryReaderView Reader(Value);
48 Объявляет — FString Tags;
49 Операция — Reader << Tags
50 Вызывает TestValue.FromExportString(Tags)
```

<a id="sym-123660"></a>

## FGameplayTagQueryColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 53 · prototype

```
UE_API void FGameplayTagQueryColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123343)

<a id="sym-123661"></a>

## FGameplayTagQueryColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 54 · prototype

```
UE_API void FGameplayTagQueryColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123344)

<a id="sym-123662"></a>

## FGameplayTagQueryColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 57 · function

```
void FGameplayTagQueryColumn::PostLoad()
```

AST · строки 57–63

```
59 Если (InputValue.IsValid())
61   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123663"></a>

## FGameplayTagQueryColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/GameplayTagQueryColumn.h, строка 65 · prototype

```
FGameplayTagQueryColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterGameplayTagBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123664"></a>

## IChooserColumn::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 23 · function

```
void IChooserColumn::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-123665"></a>

## FChooserColumnBase::~FChooserColumnBase

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 39 · prototype

```
FChooserColumnBase::~FChooserColumnBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123666"></a>

## FChooserColumnBase::PostLoad

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 40 · function

```
void FChooserColumnBase::PostLoad()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-123667"></a>

## FChooserColumnBase::Filter

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 42 · function

```
void FChooserColumnBase::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-123668"></a>

## FChooserColumnBase::Filter

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 45 · function

```
void FChooserColumnBase::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut,TArrayView<uint8> ScratchArea) const
```

Передаёт управление Filter с аргументами Context, IndexListIn, IndexListOut. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Filter(Context, IndexListIn, IndexListOut)
```

<a id="sym-123669"></a>

## FChooserColumnBase::HasCosts

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 50 · function

```
bool FChooserColumnBase::HasCosts() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-123670"></a>

## FChooserColumnBase::HasFilters

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 51 · function

```
bool FChooserColumnBase::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-123671"></a>

## FChooserColumnBase::HasOutputs

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 52 · function

```
bool FChooserColumnBase::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-123672"></a>

## FChooserColumnBase::SetOutputs

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 54 · function

```
void FChooserColumnBase::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-123673"></a>

## FChooserColumnBase::SetOutputs

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 57 · function

```
void FChooserColumnBase::SetOutputs(FChooserEvaluationContext & Context,int RowIndex,TArrayView<uint8> ScratchArea) const
```

Передаёт управление SetOutputs с аргументами Context, RowIndex. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetOutputs(Context, RowIndex)
```

<a id="sym-123674"></a>

## FChooserColumnBase::Compile

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 62 · function

```
void FChooserColumnBase::Compile(IHasContextClass * Owner,bool bForce)
```

AST · строки 62–74

```
64 Ветка препроцессора — #if WITH_EDITORONLY_DATA
65   Если (bDisabled)
67     Завершает вызов без значения
70 Если (FChooserParameterBase* Input = GetInputValue())
72   Вызывает Input->Compile(Owner, bForce)
```

<a id="sym-123675"></a>

## FChooserColumnBase::SetTestValue

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 76 · function

```
void FChooserColumnBase::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-123676"></a>

## FChooserColumnBase::GetInputValue

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 77 · function

```
FChooserParameterBase * FChooserColumnBase::GetInputValue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 77–77

```
77 Возвращает nullptr
```

<a id="sym-123677"></a>

## FChooserColumnBase::GetInputValuePtr

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 78 · function

```
FInstancedStruct * FChooserColumnBase::GetInputValuePtr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 78–78

```
78 Возвращает nullptr
```

<a id="sym-123678"></a>

## FChooserColumnBase::GetScratchAreaSize

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 81 · function

```
int32 FChooserColumnBase::GetScratchAreaSize() const
```

AST · строки 81–81

```
81 Возвращает 0
```

<a id="sym-123679"></a>

## FChooserColumnBase::InitializeScratchArea

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 83 · function

```
void FChooserColumnBase::InitializeScratchArea(TArrayView<uint8> ScratchArea) const
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-123680"></a>

## FChooserColumnBase::DeinitializeScratchArea

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 85 · function

```
void FChooserColumnBase::DeinitializeScratchArea(TArrayView<uint8> ScratchArea) const
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-123681"></a>

## FChooserColumnBase::Initialize

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 88 · function

```
void FChooserColumnBase::Initialize(UChooserTable * OuterChooser)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-123682"></a>

## FChooserColumnBase::RowValuesPropertyName

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 90 · function

```
FName FChooserColumnBase::RowValuesPropertyName()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает FName()
```

<a id="sym-123683"></a>

## FChooserColumnBase::SetNumRows

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 91 · function

```
void FChooserColumnBase::SetNumRows(int32 NumRows)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-123684"></a>

## FChooserColumnBase::DeleteRows

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 92 · function

```
void FChooserColumnBase::DeleteRows(TArrayView<int> RowIndices)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-123685"></a>

## FChooserColumnBase::MoveRow

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 93 · function

```
void FChooserColumnBase::MoveRow(int SourceIndex,int TargetIndex)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-123686"></a>

## FChooserColumnBase::InsertRows

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 94 · function

```
void FChooserColumnBase::InsertRows(int Index,int Count)
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-123687"></a>

## FChooserColumnBase::CopyRow

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 95 · function

```
void FChooserColumnBase::CopyRow(FChooserColumnBase & SourceColumn,int SourceIndex,int TargetIndex)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-123688"></a>

## FChooserColumnBase::CopyFallback

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 96 · function

```
void FChooserColumnBase::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-123689"></a>

## FChooserColumnBase::GetInputBaseType

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 98 · function

```
UScriptStruct * FChooserColumnBase::GetInputBaseType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-123690"></a>

## FChooserColumnBase::GetInputType

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 99 · function

```
const UScriptStruct * FChooserColumnBase::GetInputType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 99–99

```
99 Возвращает nullptr
```

<a id="sym-123691"></a>

## FChooserColumnBase::SetInputType

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 100 · function

```
void FChooserColumnBase::SetInputType(const UScriptStruct * Type)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-123692"></a>

## FChooserColumnBase::InputValueChanged

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 101 · function

```
void FChooserColumnBase::InputValueChanged()
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-123693"></a>

## FChooserColumnBase::HasPrimaryInput

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 103 · function

```
bool FChooserColumnBase::HasPrimaryInput()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-123694"></a>

## FChooserColumnBase::IsRandomizeColumn

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 110 · function

```
bool FChooserColumnBase::IsRandomizeColumn() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-123695"></a>

## FChooserColumnBase::AutoPopulates

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 112 · function

```
bool FChooserColumnBase::AutoPopulates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-123696"></a>

## FChooserColumnBase::AutoPopulate

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 113 · function

```
void FChooserColumnBase::AutoPopulate(int32 RowIndex,UObject * OutputObject)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-123697"></a>

## FChooserColumnBase::EditorTestCost

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 115 · function

```
float FChooserColumnBase::EditorTestCost(int32 RowIndex) const
```

AST · строки 115–115

```
115 Возвращает 0.0f
```

<a id="sym-123698"></a>

## FChooserColumnBase::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 116 · function

```
bool FChooserColumnBase::EditorTestFilter(int32 RowIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-123699"></a>

## FChooserColumnBase::AddToDetails

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 118 · function

```
void FChooserColumnBase::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-123700"></a>

## FChooserColumnBase::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 119 · function

```
void FChooserColumnBase::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-123701"></a>

## FChooserColumnBase::ReplaceReferences

Plugins/Chooser/Source/Chooser/Public/IChooserColumn.h, строка 121 · function

```
void FChooserColumnBase::ReplaceReferences(UObject * ReferenceToReplace,UObject * ReplaceWith)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-123702"></a>

## FChooserParameterBase::GetDebugName

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 17 · function

```
FString FChooserParameterBase::GetDebugName() const
```

AST · строки 17–22

```
19 Объявляет — FText Name;
20 Вызывает GetDisplayName(Name)
21 Возвращает Name.ToString()
```

<a id="sym-123703"></a>

## FChooserParameterBase::GetDisplayName

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 24 · function

```
void FChooserParameterBase::GetDisplayName(FText & OutName) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-123704"></a>

## FChooserParameterBase::AddSearchNames

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 25 · function

```
void FChooserParameterBase::AddSearchNames(FStringBuilderBase & Builder) const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-123705"></a>

## FChooserParameterBase::ReplaceString

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 26 · function

```
void FChooserParameterBase::ReplaceString(FStringView FindString,ESearchCase::Type,bool MatchWholeWord,FStringView ReplaceString)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-123706"></a>

## FChooserParameterBase::PostLoad

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 28 · function

```
void FChooserParameterBase::PostLoad()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-123707"></a>

## FChooserParameterBase::Compile

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 29 · function

```
void FChooserParameterBase::Compile(IHasContextClass * Owner,bool bForce)
```

Границы Ctags · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-123708"></a>

## FChooserParameterBase::HasCompileErrors

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 30 · function

```
bool FChooserParameterBase::HasCompileErrors(FText & OutMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-123709"></a>

## FChooserParameterBase::GetIconName

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 33 · function

```
FName FChooserParameterBase::GetIconName() const
```

AST · строки 33–37

```
35 Объявляет — FText Unused;
36 Возвращает HasCompileErrors(Unused) ? FName("Icons.WarningWithColor") : FName("Kismet.Tabs.Variables")
```

<a id="sym-123710"></a>

## FChooserParameterBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 38 · function

```
FLinearColor FChooserParameterBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.1f, 0.6f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FLinearColor(0.0f, 0.1f, 0.6f, 1.0f)
```

<a id="sym-123711"></a>

## FChooserParameterBase::~FChooserParameterBase

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBase.h, строка 44 · prototype

```
FChooserParameterBase::~FChooserParameterBase()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123712"></a>

## IChooserParameterBool::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBool.h, строка 22 · function

```
void IChooserParameterBool::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-123713"></a>

## FChooserParameterBoolBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBool.h, строка 31 · function

```
bool FChooserParameterBoolBase::GetValue(FChooserEvaluationContext & Context,bool & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-123714"></a>

## FChooserParameterBoolBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBool.h, строка 32 · function

```
bool FChooserParameterBoolBase::SetValue(FChooserEvaluationContext & Context,bool InValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-123715"></a>

## FChooserParameterBoolBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/IChooserParameterBool.h, строка 35 · function

```
FLinearColor FChooserParameterBoolBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.300000f, 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FLinearColor(0.300000f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-123716"></a>

## IChooserParameterEnum::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IChooserParameterEnum.h, строка 21 · function

```
void IChooserParameterEnum::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-123717"></a>

## FChooserParameterEnumBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterEnum.h, строка 29 · function

```
bool FChooserParameterEnumBase::GetValue(FChooserEvaluationContext & Context,uint8 & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-123718"></a>

## FChooserParameterEnumBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterEnum.h, строка 30 · function

```
bool FChooserParameterEnumBase::SetValue(FChooserEvaluationContext & Context,uint8 InValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-123719"></a>

## FChooserParameterEnumBase::GetEnum

Plugins/Chooser/Source/Chooser/Public/IChooserParameterEnum.h, строка 33 · function

```
const UEnum * FChooserParameterEnumBase::GetEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–33

```
33 Возвращает nullptr
```

<a id="sym-123720"></a>

## FChooserParameterEnumBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/IChooserParameterEnum.h, строка 35 · function

```
FLinearColor FChooserParameterEnumBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.160000f, 0.131270f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FLinearColor(0.0f, 0.160000f, 0.131270f, 1.0f)
```

<a id="sym-123721"></a>

## IChooserParameterFloat::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IChooserParameterFloat.h, строка 22 · function

```
void IChooserParameterFloat::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-123722"></a>

## FChooserParameterFloatBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterFloat.h, строка 31 · function

```
bool FChooserParameterFloatBase::GetValue(FChooserEvaluationContext & Context,double & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-123723"></a>

## FChooserParameterFloatBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterFloat.h, строка 32 · function

```
bool FChooserParameterFloatBase::SetValue(FChooserEvaluationContext & Context,double InValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-123724"></a>

## FChooserParameterFloatBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/IChooserParameterFloat.h, строка 35 · function

```
FLinearColor FChooserParameterFloatBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.039216f, 0.666667f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FLinearColor(0.039216f, 0.666667f, 0.0f, 1.0f)
```

<a id="sym-123725"></a>

## IChooserParameterGameplayTag::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IChooserParameterGameplayTag.h, строка 25 · function

```
void IChooserParameterGameplayTag::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-123726"></a>

## FChooserParameterGameplayTagBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterGameplayTag.h, строка 32 · function

```
bool FChooserParameterGameplayTagBase::GetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer * & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-123727"></a>

## FChooserParameterGameplayTagBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterGameplayTag.h, строка 33 · function

```
bool FChooserParameterGameplayTagBase::SetValue(FChooserEvaluationContext & Context,const FGameplayTagContainer & Value) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-123728"></a>

## FChooserParameterGameplayTagQueryBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterGameplayTag.h, строка 40 · function

```
bool FChooserParameterGameplayTagQueryBase::SetValue(FChooserEvaluationContext & Context,const FGameplayTagQuery & Value) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-123729"></a>

## FChooserParameterObjectBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 16 · function

```
bool FChooserParameterObjectBase::GetValue(FChooserEvaluationContext & Context,FSoftObjectPath & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-123730"></a>

## FChooserParameterObjectBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 17 · function

```
bool FChooserParameterObjectBase::GetValue(FChooserEvaluationContext & Context,UObject * & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-123731"></a>

## FChooserParameterObjectBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 18 · function

```
bool FChooserParameterObjectBase::SetValue(FChooserEvaluationContext & Context,const FSoftObjectPath & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-123732"></a>

## FChooserParameterObjectBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 19 · function

```
bool FChooserParameterObjectBase::SetValue(FChooserEvaluationContext & Context,UObject * OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-123733"></a>

## FChooserParameterObjectBase::GetAllowedClass

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 22 · function

```
UClass * FChooserParameterObjectBase::GetAllowedClass() const
```

Возвращает результат UObject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UObject::StaticClass()
```

<a id="sym-123734"></a>

## FChooserParameterObjectBase::GetIconColor

Plugins/Chooser/Source/Chooser/Public/IChooserParameterObject.h, строка 24 · function

```
FLinearColor FChooserParameterObjectBase::GetIconColor() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.4f, 0.910000f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FLinearColor(0.0f, 0.4f, 0.910000f, 1.0f)
```

<a id="sym-123735"></a>

## FChooserParameterRandomizeBase::GetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterRandomize.h, строка 34 · function

```
bool FChooserParameterRandomizeBase::GetValue(FChooserEvaluationContext & Context,FChooserRandomizationContext * & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-123736"></a>

## FChooserParameterRandomizeBase::IsBound

Plugins/Chooser/Source/Chooser/Public/IChooserParameterRandomize.h, строка 35 · function

```
bool FChooserParameterRandomizeBase::IsBound() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-123737"></a>

## FChooserParameterStructBase::SetValue

Plugins/Chooser/Source/Chooser/Public/IChooserParameterStruct.h, строка 17 · function

```
bool FChooserParameterStructBase::SetValue(FChooserEvaluationContext & Context,const FInstancedStruct & Value) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-123738"></a>

## FChooserParameterStructBase::GetStructType

Plugins/Chooser/Source/Chooser/Public/IChooserParameterStruct.h, строка 20 · function

```
UScriptStruct * FChooserParameterStructBase::GetStructType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-123739"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChooser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-123740"></a>

## IHasContextClass::GetContextData

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 26 · function

```
TConstArrayView<FInstancedStruct> IHasContextClass::GetContextData() const
```

AST · строки 26–26

```
26 Возвращает TConstArrayView<FInstancedStruct>()
```

<a id="sym-123741"></a>

## IHasContextClass::GetContextOwnerName

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 28 · function

```
FString IHasContextClass::GetContextOwnerName() const
```

AST · строки 28–28

```
28 Возвращает ""
```

<a id="sym-123742"></a>

## IHasContextClass::GetContextOwnerAsset

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 29 · function

```
UObject * IHasContextClass::GetContextOwnerAsset()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-123743"></a>

## IHasContextClass::Compile

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 31 · function

```
void IHasContextClass::Compile(bool bForce=false)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-123744"></a>

## IHasContextClass::AddCompileDependency

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 33 · function

```
void IHasContextClass::AddCompileDependency(const UStruct * Struct)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-123745"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Chooser/Source/Chooser/Public/IHasContext.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FChooserOutputObjectTypeChanged,const UClass * OutputObjectType)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FChooserOutputObjectTypeChanged,const UClass * OutputObjectType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-123746"></a>

## IObjectChooser::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 30 · function

```
void IObjectChooser::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-123747"></a>

## FChooserEvaluationInputObject::FChooserEvaluationInputObject

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 46 · function

```
FChooserEvaluationInputObject::FChooserEvaluationInputObject()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-123748"></a>

## FChooserEvaluationInputObject::FChooserEvaluationInputObject

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 47 · function

```
FChooserEvaluationInputObject::FChooserEvaluationInputObject(UObject * InObject)
```

AST · строки 47–47

```
47 Инициализирует — : Object(InObject)
47 Пустое тело функции.
```

<a id="sym-123749"></a>

## FChooserEvaluationOutputArray::FChooserEvaluationOutputArray

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 57 · function

```
FChooserEvaluationOutputArray::FChooserEvaluationOutputArray()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-123750"></a>

## FChooserEvaluationOutputArray::FChooserEvaluationOutputArray

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 58 · function

```
FChooserEvaluationOutputArray::FChooserEvaluationOutputArray(uint32 InSourceParamIndex)
```

Выполняет присваивание SourceParamIndex из InSourceParamIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в SourceParamIndex значение InSourceParamIndex
```

<a id="sym-123751"></a>

## FChooserEvaluationContext::FChooserEvaluationContext

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 70 · function

```
FChooserEvaluationContext::FChooserEvaluationContext()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-123752"></a>

## FChooserEvaluationContext::FChooserEvaluationContext

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 71 · function

```
FChooserEvaluationContext::FChooserEvaluationContext(UObject * ContextObject)
```

Передаёт управление AddObjectParam с аргументами ContextObject. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает AddObjectParam(ContextObject)
```

<a id="sym-123753"></a>

## FChooserEvaluationContext::AddObjectParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 77 · function

```
void FChooserEvaluationContext::AddObjectParam(UObject * Param)
```

AST · строки 77–81

```
79 Вызывает ObjectParams.Add(Param)
80 Вызывает AddStructParam(ObjectParams.Last())
```

<a id="sym-123754"></a>

## FChooserEvaluationContext::GetFirstObjectParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 84 · function

```
UObject * FChooserEvaluationContext::GetFirstObjectParam()
```

AST · строки 84–87

```
86 Возвращает ObjectParams.Num() > 0 ? ObjectParams[0].Object : nullptr
```

<a id="sym-123755"></a>

## FChooserEvaluationContext::GetFirstObjectParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 90 · function

```
const UObject * FChooserEvaluationContext::GetFirstObjectParam() const
```

AST · строки 90–93

```
92 Возвращает ObjectParams.Num() > 0 ? ObjectParams[0].Object : nullptr
```

<a id="sym-123756"></a>

## FChooserEvaluationContext::AddStructViewParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 97 · function

```
void FChooserEvaluationContext::AddStructViewParam(FStructView Param)
```

Передаёт управление Params.Add с аргументами Param. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает Params.Add(Param)
```

<a id="sym-123757"></a>

## FChooserEvaluationContext::AddStructParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 105 · function

```
void FChooserEvaluationContext::AddStructParam(T & Param)
```

AST · строки 105–108

```
107 Вызывает AddStructViewParam(FStructView::Make(Param))
```

<a id="sym-123758"></a>

## FObjectChooserBase::~FObjectChooserBase

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 132 · prototype

```
FObjectChooserBase::~FObjectChooserBase()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123759"></a>

## FObjectChooserBase::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 142 · prototype

```
FObjectChooserBase::DECLARE_DELEGATE_RetVal_OneParam(EIteratorStatus,FObjectChooserIteratorCallback,UObject *)
```

Явное объявление · строки 142–142

```
Объявляет одноадресный делегат. Аргументы объявления — (EIteratorStatus,FObjectChooserIteratorCallback,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-123760"></a>

## FObjectChooserBase::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 143 · prototype

```
FObjectChooserBase::DECLARE_DELEGATE_RetVal_OneParam(EIteratorStatus,FObjectChooserSoftObjectIteratorCallback,const TSoftObjectPtr<UObject> &)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (EIteratorStatus,FObjectChooserSoftObjectIteratorCallback,const TSoftObjectPtr<UObject> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-123761"></a>

## FObjectChooserBase::Compile

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 145 · function

```
void FObjectChooserBase::Compile(class IHasContextClass * HasContext,bool bForce)
```

Границы Ctags · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-123762"></a>

## FObjectChooserBase::HasCompileErrors

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 146 · function

```
bool FObjectChooserBase::HasCompileErrors(FText & Message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-123763"></a>

## FObjectChooserBase::ChooseObject

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 148 · function

```
void FObjectChooserBase::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

AST · строки 148–152

```
151 Записывает в Result значение TSoftObjectPtr<UObject>(ChooseObject(Context))
```

<a id="sym-123764"></a>

## FObjectChooserBase::ChooseObject

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 154 · function

```
UObject * FObjectChooserBase::ChooseObject(FChooserEvaluationContext & Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 154–154

```
154 Возвращает nullptr
```

<a id="sym-123765"></a>

## FObjectChooserBase::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 155 · function

```
EIteratorStatus FObjectChooserBase::ChooseMulti(FChooserEvaluationContext & ContextData,FObjectChooserIteratorCallback Callback) const
```

AST · строки 155–163

```
158 Если (UObject* Result = ChooseObject(ContextData))
160   Возвращает Callback.Execute(Result)
162 Возвращает EIteratorStatus::Failed
```

<a id="sym-123766"></a>

## FObjectChooserBase::ChooseMulti

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 165 · function

```
EIteratorStatus FObjectChooserBase::ChooseMulti(FChooserEvaluationContext & ContextData,FObjectChooserSoftObjectIteratorCallback Callback) const
```

AST · строки 165–176

```
168 Объявляет — TSoftObjectPtr<UObject> Result;
169 Вызывает ChooseObject(ContextData, Result)
170 Если (!Result.IsNull())
172   Возвращает Callback.Execute(Result)
175 Возвращает EIteratorStatus::Failed
```

<a id="sym-123767"></a>

## FObjectChooserBase::IterateObjects

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 179 · function

```
EIteratorStatus FObjectChooserBase::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 179–179

```
179 Возвращает EIteratorStatus::Continue
```

<a id="sym-123768"></a>

## FObjectChooserBase::GetDebugName

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 180 · function

```
void FObjectChooserBase::GetDebugName(FString & OutDebugName) const
```

Границы Ctags · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-123769"></a>

## FObjectChooserBase::GetReferencedObject

Plugins/Chooser/Source/Chooser/Public/IObjectChooser.h, строка 184 · function

```
UObject * FObjectChooserBase::GetReferencedObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 184–184

```
184 Возвращает nullptr
```

<a id="sym-123770"></a>

## FChooserMultiEnumRowData::Evaluate

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 25 · function

```
bool FChooserMultiEnumRowData::Evaluate(const uint32 LeftHandSide) const
```

AST · строки 25–28

```
27 Возвращает Value == 0 || Value & LeftHandSide
```

<a id="sym-123771"></a>

## FMultiEnumColumn::FMultiEnumColumn

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 36 · prototype

```
UE_API FMultiEnumColumn::FMultiEnumColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123345)

<a id="sym-123772"></a>

## FMultiEnumColumn::Filter

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 51 · prototype

```
UE_API void FMultiEnumColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123347)

<a id="sym-123773"></a>

## FMultiEnumColumn::GetEnum

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 54 · function

```
const UEnum * FMultiEnumColumn::GetEnum() const
```

AST · строки 54–62

```
56 Объявляет — const UEnum* Enum = nullptr;
57 Если (const FChooserParameterEnumBase* Input = InputValue.GetPtr<FChooserParameterEnumBase>())
59   Записывает в Enum значение Input->GetEnum()
61 Возвращает Enum
```

<a id="sym-123774"></a>

## FMultiEnumColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 65 · function

```
bool FMultiEnumColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 65–68

```
67 Возвращает RowValues.IsValidIndex(RowIndex) && RowValues[RowIndex].Evaluate(1 << TestValue)
```

<a id="sym-123775"></a>

## FMultiEnumColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 70 · function

```
void FMultiEnumColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 70–74

```
72 Объявляет — FMemoryReaderView Reader(Value);
73 Операция — Reader << TestValue
```

<a id="sym-123776"></a>

## FMultiEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 76 · prototype

```
UE_API void FMultiEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123348)

<a id="sym-123777"></a>

## FMultiEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 77 · prototype

```
UE_API void FMultiEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123349)

<a id="sym-123778"></a>

## FMultiEnumColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 80 · prototype

```
FMultiEnumColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterEnumBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123779"></a>

## FMultiEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/MultiEnumColumn.h, строка 82 · prototype

```
UE_API void FMultiEnumColumn::PostLoad()
```

[Разбор связанной реализации](symbols-0124.md#sym-123346)

<a id="sym-123780"></a>

## FNameContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 24 · prototype

```
UE_API bool FNameContextProperty::GetValue(FChooserEvaluationContext & Context,FName & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123350)

<a id="sym-123781"></a>

## FNameContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 25 · prototype

```
UE_API bool FNameContextProperty::SetValue(FChooserEvaluationContext & Context,const FName & InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123351)

<a id="sym-123782"></a>

## FNameContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 27 · prototype

```
FNameContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123783"></a>

## FChooserNameRowData::Evaluate

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 51 · prototype

```
bool FChooserNameRowData::Evaluate(const FName & LeftHandSide) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123353)

<a id="sym-123784"></a>

## FChooserNameColumn::FChooserNameColumn

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 59 · prototype

```
UE_API FChooserNameColumn::FChooserNameColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123352)

<a id="sym-123785"></a>

## FChooserNameColumn::Filter

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 72 · prototype

```
UE_API void FChooserNameColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123354)

<a id="sym-123786"></a>

## FChooserNameColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 76 · function

```
bool FChooserNameColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 76–79

```
78 Возвращает RowValues.IsValidIndex(RowIndex) && RowValues[RowIndex].Evaluate(TestValue)
```

<a id="sym-123787"></a>

## FChooserNameColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 80 · function

```
void FChooserNameColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 80–86

```
82 Объявляет — FMemoryReaderView Reader(Value);
83 Объявляет — FString StringName;
84 Операция — Reader << StringName
85 Записывает в TestValue значение FName(StringName)
```

<a id="sym-123788"></a>

## FChooserNameColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 88 · prototype

```
UE_API void FChooserNameColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123355)

<a id="sym-123789"></a>

## FChooserNameColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 89 · prototype

```
UE_API void FChooserNameColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123356)

<a id="sym-123790"></a>

## FChooserNameColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 92 · prototype

```
FChooserNameColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterNameBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123791"></a>

## FChooserNameColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/NameColumn.h, строка 95 · function

```
void FChooserNameColumn::PostLoad()
```

AST · строки 95–103

```
97 Вызывает Super::PostLoad()
99 Если (InputValue.IsValid())
101   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123792"></a>

## FAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 17 · prototype

```
UE_API UObject * FAssetChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123357)

Комментарий исходника

```
FObjectChooserBase interface
```

<a id="sym-123793"></a>

## FAssetChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 18 · prototype

```
UE_API EIteratorStatus FAssetChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123358)

<a id="sym-123794"></a>

## FAssetChooser::GetReferencedObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 21 · function

```
UObject * FAssetChooser::GetReferencedObject() const
```

AST · строки 21–21

```
21 Возвращает Asset
```

<a id="sym-123795"></a>

## FSoftAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 34 · prototype

```
UE_API void FSoftAssetChooser::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123359)

Комментарий исходника

```
FObjectChooserBase interface
```

<a id="sym-123796"></a>

## FSoftAssetChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 35 · prototype

```
UE_API UObject * FSoftAssetChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123360)

<a id="sym-123797"></a>

## FSoftAssetChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 36 · prototype

```
UE_API EIteratorStatus FSoftAssetChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123361)

<a id="sym-123798"></a>

## FSoftAssetChooser::GetReferencedObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 39 · function

```
UObject * FSoftAssetChooser::GetReferencedObject() const
```

Возвращает результат Asset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Asset.LoadSynchronous()
```

<a id="sym-123799"></a>

## UDEPRECATED_ObjectChooser_Asset::ConvertToInstancedStruct

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Asset.h, строка 53 · function

```
void UDEPRECATED_ObjectChooser_Asset::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 53–58

```
55 Вызывает OutInstancedStruct.InitializeAs(FAssetChooser::StaticStruct())
56 Объявляет — FAssetChooser& AssetChooser = OutInstancedStruct.GetMutable<FAssetChooser>();
57 Записывает в AssetChooser.Asset значение Asset
```

<a id="sym-123800"></a>

## FClassChooser::ChooseObject

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Class.h, строка 17 · prototype

```
UE_API UObject * FClassChooser::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123362)

Комментарий исходника

```
FObjectChooserBase interface
```

<a id="sym-123801"></a>

## FClassChooser::IterateObjects

Plugins/Chooser/Source/Chooser/Public/ObjectChooser_Class.h, строка 18 · prototype

```
UE_API EIteratorStatus FClassChooser::IterateObjects(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123363)

<a id="sym-123802"></a>

## FChooserObjectClassRowData::Evaluate

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 36 · prototype

```
bool FChooserObjectClassRowData::Evaluate(const UObject * LeftHandSide) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123365)

<a id="sym-123803"></a>

## FObjectClassColumn::FObjectClassColumn

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 44 · prototype

```
UE_API FObjectClassColumn::FObjectClassColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123364)

<a id="sym-123804"></a>

## FObjectClassColumn::Filter

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 59 · prototype

```
UE_API void FObjectClassColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123366)

<a id="sym-123805"></a>

## FObjectClassColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 63 · function

```
bool FObjectClassColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 63–73

```
65 Если (RowValues.IsValidIndex(RowIndex))
67   Если (UObject* Object = TestValue.ResolveObject())
69     Возвращает RowValues[RowIndex].Evaluate(Object)
72 Возвращает false
```

<a id="sym-123806"></a>

## FObjectClassColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 75 · function

```
void FObjectClassColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 75–81

```
77 Объявляет — FMemoryReaderView Reader(Value);
78 Объявляет — FString Path;
79 Операция — Reader << Path
80 Вызывает TestValue.SetPath(Path)
```

<a id="sym-123807"></a>

## FObjectClassColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 83 · prototype

```
UE_API void FObjectClassColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123367)

<a id="sym-123808"></a>

## FObjectClassColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 84 · prototype

```
UE_API void FObjectClassColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123368)

<a id="sym-123809"></a>

## FObjectClassColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 87 · prototype

```
FObjectClassColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterObjectBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123810"></a>

## FObjectClassColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/ObjectClassColumn.h, строка 90 · function

```
void FObjectClassColumn::PostLoad()
```

AST · строки 90–98

```
92 Вызывает Super::PostLoad()
94 Если (InputValue.IsValid())
96   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123811"></a>

## FObjectContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 24 · prototype

```
UE_API bool FObjectContextProperty::GetValue(FChooserEvaluationContext & Context,FSoftObjectPath & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123369)

<a id="sym-123812"></a>

## FObjectContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 25 · prototype

```
UE_API bool FObjectContextProperty::GetValue(FChooserEvaluationContext & Context,UObject * & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123370)

<a id="sym-123813"></a>

## FObjectContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 26 · prototype

```
UE_API bool FObjectContextProperty::SetValue(FChooserEvaluationContext & Context,UObject * InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123371)

<a id="sym-123814"></a>

## FObjectContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 27 · prototype

```
UE_API bool FObjectContextProperty::SetValue(FChooserEvaluationContext & Context,const FSoftObjectPath & InValue) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123372)

<a id="sym-123815"></a>

## FObjectContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 29 · prototype

```
FObjectContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123816"></a>

## FObjectContextProperty::GetAllowedClass

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 32 · function

```
UClass * FObjectContextProperty::GetAllowedClass() const
```

AST · строки 32–32

```
32 Возвращает Binding.AllowedClass
```

<a id="sym-123817"></a>

## FChooserObjectRowData::Evaluate

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 57 · prototype

```
bool FChooserObjectRowData::Evaluate(const FSoftObjectPath & LeftHandSide) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123374)

<a id="sym-123818"></a>

## FObjectColumn::FObjectColumn

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 65 · prototype

```
UE_API FObjectColumn::FObjectColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123373)

<a id="sym-123819"></a>

## FObjectColumn::Filter

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 80 · prototype

```
UE_API void FObjectColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123375)

<a id="sym-123820"></a>

## FObjectColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 84 · function

```
bool FObjectColumn::EditorTestFilter(int32 RowIndex) const
```

AST · строки 84–87

```
86 Возвращает RowValues.IsValidIndex(RowIndex) && RowValues[RowIndex].Evaluate(TestValue)
```

<a id="sym-123821"></a>

## FObjectColumn::SetTestValue

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 88 · function

```
void FObjectColumn::SetTestValue(TArrayView<const uint8> Value)
```

AST · строки 88–94

```
90 Объявляет — FMemoryReaderView Reader(Value);
91 Объявляет — FString Path;
92 Операция — Reader << Path
93 Вызывает TestValue.SetPath(Path)
```

<a id="sym-123822"></a>

## FObjectColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 96 · prototype

```
UE_API void FObjectColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123376)

<a id="sym-123823"></a>

## FObjectColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 97 · prototype

```
UE_API void FObjectColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123377)

<a id="sym-123824"></a>

## FObjectColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 100 · prototype

```
FObjectColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterObjectBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123825"></a>

## FObjectColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/ObjectColumn.h, строка 103 · function

```
void FObjectColumn::PostLoad()
```

AST · строки 103–111

```
105 Вызывает Super::PostLoad()
107 Если (InputValue.IsValid())
109   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123826"></a>

## FOutputBoolColumn::FOutputBoolColumn

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 18 · prototype

```
UE_API FOutputBoolColumn::FOutputBoolColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123378)

<a id="sym-123827"></a>

## FOutputBoolColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 19 · function

```
bool FOutputBoolColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-123828"></a>

## FOutputBoolColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 20 · function

```
bool FOutputBoolColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-123829"></a>

## FOutputBoolColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 21 · prototype

```
UE_API void FOutputBoolColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123379)

<a id="sym-123830"></a>

## FOutputBoolColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 29 · prototype

```
UE_API void FOutputBoolColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123380)

<a id="sym-123831"></a>

## FOutputBoolColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 30 · prototype

```
UE_API void FOutputBoolColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123381)

<a id="sym-123832"></a>

## FOutputBoolColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 31 · function

```
void FOutputBoolColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 31–31

```
31 Записывает в bFallbackValue значение static_cast<FOutputBoolColumn&>(SourceColumn).bFallbackValue
```

<a id="sym-123833"></a>

## FOutputBoolColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 34 · function

```
bool & FOutputBoolColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 34–37

```
36 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? bFallbackValue : RowValues[Index]
```

<a id="sym-123834"></a>

## FOutputBoolColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 39 · function

```
bool FOutputBoolColumn::GetValueForIndex(int32 Index) const
```

AST · строки 39–42

```
41 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? bFallbackValue : RowValues[Index]
```

<a id="sym-123835"></a>

## FOutputBoolColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputBoolColumn.h, строка 56 · prototype

```
FOutputBoolColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterBoolBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123836"></a>

## FOutputEnumColumn::FOutputEnumColumn

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 34 · prototype

```
UE_API FOutputEnumColumn::FOutputEnumColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123382)

<a id="sym-123837"></a>

## FOutputEnumColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 35 · function

```
bool FOutputEnumColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-123838"></a>

## FOutputEnumColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 36 · function

```
bool FOutputEnumColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-123839"></a>

## FOutputEnumColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 37 · prototype

```
UE_API void FOutputEnumColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123383)

<a id="sym-123840"></a>

## FOutputEnumColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 50 · prototype

```
UE_API void FOutputEnumColumn::PostLoad()
```

[Разбор связанной реализации](symbols-0124.md#sym-123384)

<a id="sym-123841"></a>

## FOutputEnumColumn::GetEnum

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 59 · function

```
const UEnum * FOutputEnumColumn::GetEnum() const
```

AST · строки 59–67

```
61 Объявляет — const UEnum* Enum = nullptr;
62 Если (const FChooserParameterEnumBase* Input = InputValue.GetPtr<FChooserParameterEnumBase>())
64   Записывает в Enum значение Input->GetEnum()
66 Возвращает Enum
```

<a id="sym-123842"></a>

## FOutputEnumColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 71 · prototype

```
UE_API void FOutputEnumColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123385)

<a id="sym-123843"></a>

## FOutputEnumColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 72 · prototype

```
UE_API void FOutputEnumColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123386)

<a id="sym-123844"></a>

## FOutputEnumColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 73 · function

```
void FOutputEnumColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 73–73

```
73 Записывает в FallbackValue значение static_cast<FOutputEnumColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123845"></a>

## FOutputEnumColumn::EnumChanged

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 75 · prototype

```
UE_API void FOutputEnumColumn::EnumChanged(const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0124.md#sym-123387)

<a id="sym-123846"></a>

## FOutputEnumColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 77 · function

```
FChooserOutputEnumRowData & FOutputEnumColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 77–80

```
79 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123847"></a>

## FOutputEnumColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 81 · function

```
const FChooserOutputEnumRowData & FOutputEnumColumn::GetValueForIndex(int32 Index) const
```

Границы Ctags · строки 81–84

```
83 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123848"></a>

## FOutputEnumColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputEnumColumn.h, строка 86 · prototype

```
FOutputEnumColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterEnumBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123849"></a>

## FOutputFloatColumn::FOutputFloatColumn

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 18 · prototype

```
UE_API FOutputFloatColumn::FOutputFloatColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123388)

<a id="sym-123850"></a>

## FOutputFloatColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 19 · function

```
bool FOutputFloatColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-123851"></a>

## FOutputFloatColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 20 · function

```
bool FOutputFloatColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-123852"></a>

## FOutputFloatColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 21 · prototype

```
UE_API void FOutputFloatColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123389)

<a id="sym-123853"></a>

## FOutputFloatColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 29 · prototype

```
UE_API void FOutputFloatColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123390)

<a id="sym-123854"></a>

## FOutputFloatColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 30 · prototype

```
UE_API void FOutputFloatColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123391)

<a id="sym-123855"></a>

## FOutputFloatColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 31 · function

```
void FOutputFloatColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 31–31

```
31 Записывает в FallbackValue значение static_cast<FOutputFloatColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123856"></a>

## FOutputFloatColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 34 · function

```
double & FOutputFloatColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 34–37

```
36 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123857"></a>

## FOutputFloatColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 39 · function

```
double FOutputFloatColumn::GetValueForIndex(int32 Index) const
```

AST · строки 39–42

```
41 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123858"></a>

## FOutputFloatColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputFloatColumn.h, строка 56 · prototype

```
FOutputFloatColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterFloatBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123859"></a>

## FOutputGameplayTagColumn::FOutputGameplayTagColumn

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 19 · prototype

```
UE_API FOutputGameplayTagColumn::FOutputGameplayTagColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123392)

<a id="sym-123860"></a>

## FOutputGameplayTagColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 21 · function

```
bool FOutputGameplayTagColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-123861"></a>

## FOutputGameplayTagColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 22 · function

```
bool FOutputGameplayTagColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-123862"></a>

## FOutputGameplayTagColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 23 · prototype

```
UE_API void FOutputGameplayTagColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123393)

<a id="sym-123863"></a>

## FOutputGameplayTagColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 38 · prototype

```
UE_API void FOutputGameplayTagColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123394)

<a id="sym-123864"></a>

## FOutputGameplayTagColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 39 · prototype

```
UE_API void FOutputGameplayTagColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123395)

<a id="sym-123865"></a>

## FOutputGameplayTagColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 40 · function

```
void FOutputGameplayTagColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 40–40

```
40 Записывает в FallbackValue значение static_cast<FOutputGameplayTagColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123866"></a>

## FOutputGameplayTagColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 47 · function

```
FGameplayTagContainer & FOutputGameplayTagColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 47–50

```
49 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123867"></a>

## FOutputGameplayTagColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 52 · function

```
const FGameplayTagContainer & FOutputGameplayTagColumn::GetValueForIndex(int32 Index) const
```

Границы Ctags · строки 52–55

```
54 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123868"></a>

## FOutputGameplayTagColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagColumn.h, строка 57 · prototype

```
FOutputGameplayTagColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterGameplayTagBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123869"></a>

## FGameplayTagQueryContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 23 · prototype

```
UE_API bool FGameplayTagQueryContextProperty::SetValue(FChooserEvaluationContext & Context,const FGameplayTagQuery & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123396)

<a id="sym-123870"></a>

## FGameplayTagQueryContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 25 · prototype

```
FGameplayTagQueryContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123871"></a>

## FOutputGameplayTagQueryColumn::FOutputGameplayTagQueryColumn

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 33 · prototype

```
UE_API FOutputGameplayTagQueryColumn::FOutputGameplayTagQueryColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123397)

<a id="sym-123872"></a>

## FOutputGameplayTagQueryColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 35 · function

```
bool FOutputGameplayTagQueryColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-123873"></a>

## FOutputGameplayTagQueryColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 36 · function

```
bool FOutputGameplayTagQueryColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-123874"></a>

## FOutputGameplayTagQueryColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 37 · prototype

```
UE_API void FOutputGameplayTagQueryColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123398)

<a id="sym-123875"></a>

## FOutputGameplayTagQueryColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 52 · prototype

```
UE_API void FOutputGameplayTagQueryColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123399)

<a id="sym-123876"></a>

## FOutputGameplayTagQueryColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 53 · prototype

```
UE_API void FOutputGameplayTagQueryColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123400)

<a id="sym-123877"></a>

## FOutputGameplayTagQueryColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 54 · function

```
void FOutputGameplayTagQueryColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 54–54

```
54 Записывает в FallbackValue значение static_cast<FOutputGameplayTagQueryColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123878"></a>

## FOutputGameplayTagQueryColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 61 · function

```
FGameplayTagQuery & FOutputGameplayTagQueryColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 61–64

```
63 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123879"></a>

## FOutputGameplayTagQueryColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 66 · function

```
const FGameplayTagQuery & FOutputGameplayTagQueryColumn::GetValueForIndex(int32 Index) const
```

Границы Ctags · строки 66–69

```
68 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123880"></a>

## FOutputGameplayTagQueryColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputGameplayTagQueryColumn.h, строка 71 · prototype

```
FOutputGameplayTagQueryColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterGameplayTagQueryBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123881"></a>

## FChooserOutputNameColumn::FChooserOutputNameColumn

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 22 · prototype

```
UE_API FChooserOutputNameColumn::FChooserOutputNameColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123401)

<a id="sym-123882"></a>

## FChooserOutputNameColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 23 · function

```
bool FChooserOutputNameColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-123883"></a>

## FChooserOutputNameColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 24 · function

```
bool FChooserOutputNameColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-123884"></a>

## FChooserOutputNameColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 25 · prototype

```
UE_API void FChooserOutputNameColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123402)

<a id="sym-123885"></a>

## FChooserOutputNameColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 35 · prototype

```
UE_API void FChooserOutputNameColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123403)

<a id="sym-123886"></a>

## FChooserOutputNameColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 36 · prototype

```
UE_API void FChooserOutputNameColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123404)

<a id="sym-123887"></a>

## FChooserOutputNameColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 37 · function

```
void FChooserOutputNameColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 37–37

```
37 Записывает в FallbackValue значение static_cast<FChooserOutputNameColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123888"></a>

## FChooserOutputNameColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 40 · function

```
FName & FChooserOutputNameColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 40–52

```
42 Если (Index == ChooserColumn_SpecialIndex_Fallback)
44   Возвращает FallbackValue
46 Иначе
46   Если (!RowValues.IsValidIndex(Index))
48     Возвращает FallbackValue
51 Возвращает RowValues[Index]
```

<a id="sym-123889"></a>

## FChooserOutputNameColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 54 · function

```
FName FChooserOutputNameColumn::GetValueForIndex(int32 Index) const
```

AST · строки 54–66

```
56 Если (Index == ChooserColumn_SpecialIndex_Fallback)
58   Возвращает FallbackValue
60 Иначе
60   Если (!RowValues.IsValidIndex(Index))
62     Возвращает FallbackValue
65 Возвращает RowValues[Index]
```

<a id="sym-123890"></a>

## FChooserOutputNameColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 72 · prototype

```
FChooserOutputNameColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterNameBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123891"></a>

## FChooserOutputNameColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/OutputNameColumn.h, строка 75 · function

```
void FChooserOutputNameColumn::PostLoad()
```

AST · строки 75–83

```
77 Вызывает Super::PostLoad()
79 Если (InputValue.IsValid())
81   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123892"></a>

## FOutputObjectColumn::FOutputObjectColumn

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 30 · prototype

```
UE_API FOutputObjectColumn::FOutputObjectColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123405)

<a id="sym-123893"></a>

## FOutputObjectColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 49 · function

```
bool FOutputObjectColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-123894"></a>

## FOutputObjectColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 50 · function

```
bool FOutputObjectColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-123895"></a>

## FOutputObjectColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 51 · prototype

```
UE_API void FOutputObjectColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123407)

<a id="sym-123896"></a>

## FOutputObjectColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 54 · prototype

```
UE_API void FOutputObjectColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123408)

<a id="sym-123897"></a>

## FOutputObjectColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 55 · prototype

```
UE_API void FOutputObjectColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123409)

<a id="sym-123898"></a>

## FOutputObjectColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 56 · function

```
void FOutputObjectColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 56–56

```
56 Записывает в FallbackValue значение static_cast<FOutputObjectColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123899"></a>

## FOutputObjectColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 59 · function

```
FChooserOutputObjectRowData & FOutputObjectColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 59–62

```
61 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123900"></a>

## FOutputObjectColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 64 · function

```
const FChooserOutputObjectRowData & FOutputObjectColumn::GetValueForIndex(int32 Index) const
```

Границы Ctags · строки 64–67

```
66 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123901"></a>

## FOutputObjectColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 69 · prototype

```
FOutputObjectColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterObjectBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123902"></a>

## FOutputObjectColumn::Compile

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 71 · prototype

```
UE_API void FOutputObjectColumn::Compile(IHasContextClass * Owner,bool bForce)
```

[Разбор связанной реализации](symbols-0124.md#sym-123406)

<a id="sym-123903"></a>

## FOutputObjectColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/OutputObjectColumn.h, строка 74 · function

```
void FOutputObjectColumn::PostLoad()
```

AST · строки 74–82

```
76 Вызывает Super::PostLoad()
78 Если (InputValue.IsValid())
80   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123904"></a>

## FStructContextProperty::SetValue

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 23 · prototype

```
UE_API bool FStructContextProperty::SetValue(FChooserEvaluationContext & Context,const FInstancedStruct & Value) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123410)

<a id="sym-123905"></a>

## FStructContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 25 · prototype

```
FStructContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123906"></a>

## FStructContextProperty::GetStructType

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 28 · function

```
UScriptStruct * FStructContextProperty::GetStructType() const
```

AST · строки 28–28

```
28 Возвращает Binding.StructType
```

<a id="sym-123907"></a>

## FOutputStructColumn::FOutputStructColumn

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 37 · prototype

```
UE_API FOutputStructColumn::FOutputStructColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123415)

<a id="sym-123908"></a>

## FOutputStructColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 38 · function

```
bool FOutputStructColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-123909"></a>

## FOutputStructColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 39 · function

```
bool FOutputStructColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-123910"></a>

## FOutputStructColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 40 · prototype

```
UE_API void FOutputStructColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123416)

<a id="sym-123911"></a>

## FOutputStructColumn::InputValueChanged

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 46 · prototype

```
void FOutputStructColumn::InputValueChanged()
```

[Разбор связанной реализации](symbols-0124.md#sym-123411)

<a id="sym-123912"></a>

## FOutputStructColumn::StructTypeChanged

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 47 · prototype

```
UE_API void FOutputStructColumn::StructTypeChanged()
```

[Разбор связанной реализации](symbols-0124.md#sym-123412)

<a id="sym-123913"></a>

## FOutputStructColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 50 · prototype

```
UE_API void FOutputStructColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123413)

<a id="sym-123914"></a>

## FOutputStructColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 51 · prototype

```
UE_API void FOutputStructColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123414)

<a id="sym-123915"></a>

## FOutputStructColumn::CopyFallback

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 52 · function

```
void FOutputStructColumn::CopyFallback(FChooserColumnBase & SourceColumn)
```

AST · строки 52–52

```
52 Записывает в FallbackValue значение static_cast<FOutputStructColumn&>(SourceColumn).FallbackValue
```

<a id="sym-123916"></a>

## FOutputStructColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 55 · function

```
FInstancedStruct & FOutputStructColumn::GetValueForIndex(int32 Index)
```

Границы Ctags · строки 55–58

```
57 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123917"></a>

## FOutputStructColumn::GetValueForIndex

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 60 · function

```
const FInstancedStruct & FOutputStructColumn::GetValueForIndex(int32 Index) const
```

Границы Ctags · строки 60–63

```
62 Возвращает Index == ChooserColumn_SpecialIndex_Fallback ? FallbackValue : RowValues[Index]
```

<a id="sym-123918"></a>

## FOutputStructColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/OutputStructColumn.h, строка 77 · prototype

```
FOutputStructColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterStructBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123919"></a>

## FRandomizeContextProperty::GetValue

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 22 · prototype

```
UE_API bool FRandomizeContextProperty::GetValue(FChooserEvaluationContext & Context,FChooserRandomizationContext * & OutResult) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123417)

<a id="sym-123920"></a>

## FRandomizeContextProperty::IsBound

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 23 · function

```
bool FRandomizeContextProperty::IsBound() const
```

AST · строки 23–26

```
25 Возвращает Binding.IsBoundToRoot || !Binding.PropertyBindingChain.IsEmpty()
```

<a id="sym-123921"></a>

## FRandomizeContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 28 · prototype

```
FRandomizeContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-123922"></a>

## FRandomizeColumn::FRandomizeColumn

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 36 · prototype

```
UE_API FRandomizeColumn::FRandomizeColumn()
```

[Разбор связанной реализации](symbols-0124.md#sym-123418)

<a id="sym-123923"></a>

## FRandomizeColumn::Filter

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 58 · prototype

```
UE_API void FRandomizeColumn::Filter(FChooserEvaluationContext & Context,const FChooserIndexArray & IndexListIn,FChooserIndexArray & IndexListOut) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123420)

<a id="sym-123924"></a>

## FRandomizeColumn::SetOutputs

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 59 · prototype

```
UE_API void FRandomizeColumn::SetOutputs(FChooserEvaluationContext & Context,int RowIndex) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123421)

<a id="sym-123925"></a>

## FRandomizeColumn::HasFilters

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 61 · function

```
bool FRandomizeColumn::HasFilters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-123926"></a>

## FRandomizeColumn::HasOutputs

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 62 · function

```
bool FRandomizeColumn::HasOutputs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-123927"></a>

## FRandomizeColumn::EditorTestFilter

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 65 · function

```
bool FRandomizeColumn::EditorTestFilter(int32 RowIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–68

```
67 Возвращает true
```

<a id="sym-123928"></a>

## FRandomizeColumn::AddToDetails

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 70 · prototype

```
UE_API void FRandomizeColumn::AddToDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123422)

<a id="sym-123929"></a>

## FRandomizeColumn::SetFromDetails

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 71 · prototype

```
UE_API void FRandomizeColumn::SetFromDetails(FInstancedPropertyBag & PropertyBag,int32 ColumnIndex,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0124.md#sym-123423)

<a id="sym-123930"></a>

## FRandomizeColumn::HasPrimaryInput

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 73 · function

```
bool FRandomizeColumn::HasPrimaryInput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-123931"></a>

## FRandomizeColumn::PostLoad

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 79 · function

```
void FRandomizeColumn::PostLoad()
```

AST · строки 79–93

```
81 Ветка препроцессора — #if WITH_EDITORONLY_DATA
82   Если (RepeatProbabilityMultiplier < 1.0f && RepeatProbabilityMultipliers.Num() == 0)
84     Вызывает RepeatProbabilityMultipliers.Add(RepeatProbabilityMultiplier)
85     Записывает в RepeatProbabilityMultiplier значение 1.0f
89 Если (InputValue.IsValid())
91   Вызывает InputValue.GetMutable<FChooserParameterBase>().PostLoad()
```

<a id="sym-123932"></a>

## FRandomizeColumn::Compile

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 95 · function

```
void FRandomizeColumn::Compile(IHasContextClass * Owner,bool bForce)
```

AST · строки 95–105

```
97 Если (FChooserParameterRandomizeBase* Input = InputValue.GetMutablePtr<FChooserParameterRandomizeBase>())
100   Если (Input->IsBound())
102     Вызывает Input->Compile(Owner, bForce)
```

<a id="sym-123933"></a>

## FRandomizeColumn::CHOOSER_COLUMN_BOILERPLATE

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 107 · prototype

```
FRandomizeColumn::CHOOSER_COLUMN_BOILERPLATE(FChooserParameterRandomizeBase)
```

[Одноимённые определения макроса](macros.md#macro-184)

<a id="sym-123934"></a>

## FRandomizeColumn::IsRandomizeColumn

Plugins/Chooser/Source/Chooser/Public/RandomizeColumn.h, строка 110 · function

```
bool FRandomizeColumn::IsRandomizeColumn() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-123935"></a>

## UAssetDefinition_ChooserSignature::GetThumbnailBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.cpp, строка 12 · function

```
const FSlateBrush * UAssetDefinition_ChooserSignature::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 12–15

```
14 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconLarge")
```

<a id="sym-123936"></a>

## UAssetDefinition_ChooserSignature::GetIconBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.cpp, строка 17 · function

```
const FSlateBrush * UAssetDefinition_ChooserSignature::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 17–20

```
19 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall")
```

<a id="sym-123937"></a>

## UAssetDefinition_ChooserSignature::OpenAssets

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.cpp, строка 22 · function

```
EAssetCommandResult UAssetDefinition_ChooserSignature::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 22–28

```
24 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
25 Вызывает FSimpleAssetEditor::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Objects)
27 Возвращает EAssetCommandResult::Handled
```

<a id="sym-123938"></a>

## UAssetDefinition_ChooserSignature::GetAssetDisplayName

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 17 · function

```
FText UAssetDefinition_ChooserSignature::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition_ChooserSignature", "ChooserSignatureDisplayName", "Chooser Signature". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetDefinition_ChooserSignature", "ChooserSignatureDisplayName", "Chooser Signature")
```

<a id="sym-123939"></a>

## UAssetDefinition_ChooserSignature::GetAssetColor

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 18 · function

```
FLinearColor UAssetDefinition_ChooserSignature::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,128,64))
```

<a id="sym-123940"></a>

## UAssetDefinition_ChooserSignature::GetIconBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 19 · prototype

```
const FSlateBrush * UAssetDefinition_ChooserSignature::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123936)

<a id="sym-123941"></a>

## UAssetDefinition_ChooserSignature::GetThumbnailBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 20 · prototype

```
const FSlateBrush * UAssetDefinition_ChooserSignature::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123935)

<a id="sym-123942"></a>

## UAssetDefinition_ChooserSignature::GetAssetClass

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ChooserSignature::GetAssetClass() const
```

Возвращает результат UChooserSignature::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UChooserSignature::StaticClass()
```

<a id="sym-123943"></a>

## UAssetDefinition_ChooserSignature::GetAssetCategories

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ChooserSignature::GetAssetCategories() const
```

AST · строки 22–30

```
24 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation), FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_ChooserSignatureSubMenu", "Data Table"), ECategoryMenuType::Section) };
29 Возвращает Categories
```

<a id="sym-123944"></a>

## UAssetDefinition_ChooserSignature::OpenAssets

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserSignature.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_ChooserSignature::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123937)

<a id="sym-123945"></a>

## UAssetDefinition_ChooserTable::GetThumbnailBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.cpp, строка 12 · function

```
const FSlateBrush * UAssetDefinition_ChooserTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 12–15

```
14 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconLarge")
```

<a id="sym-123946"></a>

## UAssetDefinition_ChooserTable::GetIconBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.cpp, строка 17 · function

```
const FSlateBrush * UAssetDefinition_ChooserTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 17–20

```
19 Возвращает UE::ChooserEditor::FChooserEditorStyle::Get().GetBrush("ChooserEditor.ChooserTableIconSmall")
```

<a id="sym-123947"></a>

## UAssetDefinition_ChooserTable::OpenAssets

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.cpp, строка 22 · function

```
EAssetCommandResult UAssetDefinition_ChooserTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 22–32

```
24 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
26 Перебор — for (UObject* Object : Objects)
28   Вызывает UE::ChooserEditor::FChooserTableEditor::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Object)
31 Возвращает EAssetCommandResult::Handled
```

<a id="sym-123948"></a>

## UAssetDefinition_ChooserTable::GetAssetDisplayName

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 17 · function

```
FText UAssetDefinition_ChooserTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ChooserTable", "Chooser Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ChooserTable", "Chooser Table")
```

<a id="sym-123949"></a>

## UAssetDefinition_ChooserTable::GetAssetColor

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 18 · function

```
FLinearColor UAssetDefinition_ChooserTable::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,128,64))
```

<a id="sym-123950"></a>

## UAssetDefinition_ChooserTable::GetIconBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 19 · prototype

```
const FSlateBrush * UAssetDefinition_ChooserTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123946)

<a id="sym-123951"></a>

## UAssetDefinition_ChooserTable::GetThumbnailBrush

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 20 · prototype

```
const FSlateBrush * UAssetDefinition_ChooserTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123945)

<a id="sym-123952"></a>

## UAssetDefinition_ChooserTable::GetAssetClass

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ChooserTable::GetAssetClass() const
```

Возвращает результат UChooserTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UChooserTable::StaticClass()
```

<a id="sym-123953"></a>

## UAssetDefinition_ChooserTable::GetAssetCategories

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ChooserTable::GetAssetCategories() const
```

AST · строки 22–30

```
24 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation), FAssetCategoryPath(EAssetCategoryPaths::Data, NSLOCTEXT("AssetDefinition", "AssetDefinition_ChooserTableSubMenu", "Data Table"), ECategoryMenuType::Section) };
29 Возвращает Categories
```

<a id="sym-123954"></a>

## UAssetDefinition_ChooserTable::OpenAssets

Plugins/Chooser/Source/ChooserEditor/Private/AssetDefinition_ChooserTable.h, строка 31 · prototype

```
EAssetCommandResult UAssetDefinition_ChooserTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0124.md#sym-123947)

<a id="sym-123955"></a>

## UE::ChooserEditor::CreateBoolColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateBoolColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 23–88

```
25 Объявляет — FBoolColumn* BoolColumn = static_cast<FBoolColumn*>(Column);
27 Если (Row == ColumnWidget_SpecialIndex_Fallback)
29   Возвращает SNullWidget::NullWidget
31 Если (Row == ColumnWidget_SpecialIndex_Header)
33   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
34   Объявляет — const FText ColumnTooltip = LOCTEXT("Bool Tooltip", "Bool: cells pass if the cell value is equal to the column input value, or the cell is set to \"Any\"");
35   Объявляет — const FText ColumnName = LOCTEXT("Bool","Bool");
37   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
38   Если (Chooser->GetEnableDebugTesting())
40     Записывает в DebugWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(SCheckBox).IsEnabled_Lambda([Chooser](){ return !Chooser->HasDebugTarget(); }) .IsChecked_Lambda([BoolColumn]() { return BoolColumn->TestValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Chooser, BoolColumn](ECheckBoxState NewValue) { BoolColumn->TestValue = NewValue == ECheckBoxState::Checked; }) ] + SHorizontalBox::Slot().FillWidth(1)
51   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
56 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().MaxWidth(100).HAlign(HAlign_Center) [ SNew(SButton).ButtonStyle(FAppStyle::Get(),"FlatButton").HAlign(HAlign_Center) .Text_Lambda([Row, BoolColumn]() { if (!BoolColumn->RowValuesWithAny.IsValidIndex(Row)) { return FText(); } switch (BoolColumn->RowValuesWithAny[Row]) { case EBoolColumnCellValue::MatchAny: return LOCTEXT("Any","Any"); case EBoolColumnCellValue::MatchTrue: return LOCTEXT("True","True"); case EBoolColumnCellValue::MatchFalse: return LOCTEXT("False","False"); } return FText(); }) .OnClicked_Lambda([Chooser, Row, BoolColumn]() { if (BoolColumn->RowValuesWithAny.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Bool Cell Data", "Edit Bool Cell Data")); Chooser->Modify(true); BoolColumn->RowValuesWithAny[Row] = static_cast<EBoolColumnCellValue>((static_cast<int>(BoolColumn->RowValuesWithAny[Row]) + 1) % 3); } return FReply::Handled(); }) ] + SHorizontalBox::Slot().FillWidth(1)
```

<a id="sym-123956"></a>

## UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0102

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 44 · function

```
UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0102()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [Chooser]
44 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-123957"></a>

## UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0202

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 45 · function

```
UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0202()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [BoolColumn]
45 Возвращает BoolColumn->TestValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-123958"></a>

## UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0302

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 46 · function

```
UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0302(ECheckBoxState NewValue)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — [Chooser, BoolColumn]
46 Записывает в BoolColumn->TestValue значение NewValue == ECheckBoxState::Checked
```

<a id="sym-123959"></a>

## UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0402

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 63 · function

```
UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0402()
```

Лямбда AST · строки 63–75

```
62 Захват лямбды — [Row, BoolColumn]
64 Если (!BoolColumn->RowValuesWithAny.IsValidIndex(Row))
66   Возвращает FText()
68 Выбор ветви — switch (BoolColumn->RowValuesWithAny[Row])
70   Ветка EBoolColumnCellValue::MatchAny
70     Возвращает LOCTEXT("Any","Any")
71   Ветка EBoolColumnCellValue::MatchTrue
71     Возвращает LOCTEXT("True","True")
72   Ветка EBoolColumnCellValue::MatchFalse
72     Возвращает LOCTEXT("False","False")
74 Возвращает FText()
```

<a id="sym-123960"></a>

## UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0502

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 77 · function

```
UE::ChooserEditor::CreateBoolColumnWidget::__anon7503e7fd0502()
```

Лямбда AST · строки 77–85

```
76 Захват лямбды — [Chooser, Row, BoolColumn]
78 Если (BoolColumn->RowValuesWithAny.IsValidIndex(Row))
80   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Bool Cell Data", "Edit Bool Cell Data"));
81   Вызывает Chooser->Modify(true)
82   Записывает в BoolColumn->RowValuesWithAny[Row] значение static_cast<EBoolColumnCellValue>((static_cast<int>(BoolColumn->RowValuesWithAny[Row]) + 1) % 3)
84 Возвращает FReply::Handled()
```

<a id="sym-123961"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 90 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputBoolColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 90–156

```
92 Объявляет — FOutputBoolColumn* BoolColumn = static_cast<FOutputBoolColumn*>(Column);
94 Если (Row == ColumnWidget_SpecialIndex_Header)
96   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
97   Объявляет — const FText ColumnTooltip = LOCTEXT("Output Bool Tooltip", "Output Bool: Writes the value from the cell from the selected row to the bound property");
98   Объявляет — const FText ColumnName = LOCTEXT("Output Bool","Output Bool");
100   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
101   Если (Chooser->GetEnableDebugTesting())
103     Записывает в DebugWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(SCheckBox).IsEnabled_Lambda([Chooser](){ return !Chooser->HasDebugTarget(); }) .IsChecked_Lambda([BoolColumn]() { return BoolColumn->TestValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] + SHorizontalBox::Slot().FillWidth(1)
113   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
115 Иначе
115   Если (Row == ColumnWidget_SpecialIndex_Fallback)
118     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([ BoolColumn]() { return BoolColumn->bFallbackValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([Chooser, BoolColumn](ECheckBoxState State) { const FScopedTransaction Transaction(LOCTEXT("Change Bool Value", "Change Bool Value")); Chooser->Modify(true); BoolColumn->bFallbackValue = State == ECheckBoxState::Checked; }) ] + SHorizontalBox::Slot().FillWidth(1)
134 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew (SCheckBox) .OnCheckStateChanged_Lambda([Chooser, BoolColumn,Row](ECheckBoxState State) { if (BoolColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Change Bool Value", "Change Bool Value")); Chooser->Modify(true); BoolColumn->RowValues[Row] = (State == ECheckBoxState::Checked); } }) .IsChecked_Lambda([BoolColumn, Row]() { const bool value = (BoolColumn->RowValues.IsValidIndex(Row)) ? BoolColumn->RowValues[Row] : false; return value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] + SHorizontalBox::Slot().FillWidth(1)
```

<a id="sym-123962"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0602

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 107 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0602()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [Chooser]
107 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-123963"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0702

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 108 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0702()
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [BoolColumn]
108 Возвращает BoolColumn->TestValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-123964"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0802

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 123 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0802()
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [ BoolColumn]
123 Возвращает BoolColumn->bFallbackValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-123965"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0902

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 125 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0902(ECheckBoxState State)
```

Лямбда AST · строки 125–129

```
124 Захват лямбды — [Chooser, BoolColumn]
126 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Bool Value", "Change Bool Value"));
127 Вызывает Chooser->Modify(true)
128 Записывает в BoolColumn->bFallbackValue значение State == ECheckBoxState::Checked
```

<a id="sym-123966"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0a02

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 141 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0a02(ECheckBoxState State)
```

Лямбда AST · строки 141–148

```
140 Захват лямбды — [Chooser, BoolColumn,Row]
142 Если (BoolColumn->RowValues.IsValidIndex(Row))
144   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Bool Value", "Change Bool Value"));
145   Вызывает Chooser->Modify(true)
146   Записывает в BoolColumn->RowValues[Row] значение (State == ECheckBoxState::Checked)
```

<a id="sym-123967"></a>

## UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0b02

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 150 · function

```
UE::ChooserEditor::CreateOutputBoolColumnWidget::__anon7503e7fd0b02()
```

Лямбда AST · строки 150–153

```
149 Захват лямбды — [BoolColumn, Row]
151 Объявляет — const bool value = (BoolColumn->RowValues.IsValidIndex(Row)) ? BoolColumn->RowValues[Row] : false;
152 Возвращает value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-123968"></a>

## UE::ChooserEditor::CreateBoolPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 158 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateBoolPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 158–167

```
160 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
162 Объявляет — FBoolContextProperty* ContextProperty = reinterpret_cast<FBoolContextProperty*>(Value);
164 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(true).BindingColor("BooleanPinTypeColor").TypeFilter("bool") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-123969"></a>

## UE::ChooserEditor::CreateBoolPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 169 · function

```
void UE::ChooserEditor::CreateBoolPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 169–172

```
171 Вызывает CreatePropertyAccessMenus<FBoolContextProperty>("bool", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-123970"></a>

## UE::ChooserEditor::RegisterBoolWidgets

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.cpp, строка 174 · function

```
void UE::ChooserEditor::RegisterBoolWidgets()
```

AST · строки 174–181

```
176 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterBoolBase::StaticStruct(), CreateBoolPropertyMenus)
178 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FBoolContextProperty::StaticStruct(), CreateBoolPropertyWidget)
179 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FBoolColumn::StaticStruct(), CreateBoolColumnWidget)
180 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputBoolColumn::StaticStruct(), CreateOutputBoolColumnWidget)
```

<a id="sym-123971"></a>

## UE::ChooserEditor::RegisterBoolWidgets

Plugins/Chooser/Source/ChooserEditor/Private/BoolColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterBoolWidgets()
```

[Разбор связанной реализации](symbols-0124.md#sym-123970)

<a id="sym-123972"></a>

## FChooserAnalyzer::FChooserAnalyzer

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.cpp, строка 12 · function

```
FChooserAnalyzer::FChooserAnalyzer(TraceServices::IAnalysisSession & InSession,FChooserProvider & InProvider)
```

AST · строки 12–16

```
13 Инициализирует — : Session(InSession) , Provider(InProvider)
15 Пустое тело функции.
```

<a id="sym-123973"></a>

## FChooserAnalyzer::OnAnalysisBegin

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.cpp, строка 18 · function

```
void FChooserAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 18–25

```
20 Объявляет — auto& Builder = Context.InterfaceBuilder;
22 Вызывает Builder.RouteEvent(RouteId_ChooserEvaluation, "Chooser", "ChooserEvaluation")
23 Вызывает Builder.RouteEvent(RouteId_ChooserEvaluation2, "Chooser", "ChooserEvaluation2")
24 Вызывает Builder.RouteEvent(RouteId_ChooserValue, "Chooser", "ChooserValue")
```

<a id="sym-123974"></a>

## FChooserAnalyzer::OnEvent

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.cpp, строка 27 · function

```
bool FChooserAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 27–67

```
29 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FChooserAnalyzer"))
31 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
33 Объявляет — const auto& EventData = Context.EventData;
34 Выбор ветви — switch (RouteId)
36   Ветка RouteId_ChooserEvaluation
38     Объявляет — uint64 ChooserId = EventData.GetValue<uint64>("ChooserId");
39     Объявляет — uint64 OwnerId = EventData.GetValue<uint64>("OwnerId");
40     Объявляет — int32 SelectedIndex = EventData.GetValue<int32>("SelectedIndex");
41     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
42     Вызывает Provider.AppendChooserEvaluation(ChooserId, OwnerId, { SelectedIndex }, RecordingTime)
43     Выходит из ближайшего цикла или switch — break;
45   Ветка RouteId_ChooserEvaluation2
47     Объявляет — uint64 ChooserId = EventData.GetValue<uint64>("ChooserId");
48     Объявляет — uint64 OwnerId = EventData.GetValue<uint64>("OwnerId");
49     Объявляет — TArrayView<const int32> SelectedIndices = EventData.GetArrayView<int32>("SelectedIndices");
50     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
51     Вызывает Provider.AppendChooserEvaluation(ChooserId, OwnerId, SelectedIndices, RecordingTime)
52     Выходит из ближайшего цикла или switch — break;
54   Ветка RouteId_ChooserValue
56     Объявляет — uint64 ChooserId = EventData.GetValue<uint64>("ChooserId");
57     Объявляет — uint64 OwnerId = EventData.GetValue<uint64>("OwnerId");
58     Объявляет — FString Key = TraceServices::FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Key", Context);
59     Объявляет — double RecordingTime = EventData.GetValue<double>("RecordingTime");
60     Объявляет — TArrayView<const uint8> SerializedData = EventData.GetArrayView<uint8>("Value");
61     Вызывает Provider.AppendChooserValue(ChooserId, OwnerId, RecordingTime, FName(Key), SerializedData)
62     Выходит из ближайшего цикла или switch — break;
66 Возвращает true
```

<a id="sym-123975"></a>

## FChooserAnalyzer::FChooserAnalyzer

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.h, строка 13 · prototype

```
FChooserAnalyzer::FChooserAnalyzer(TraceServices::IAnalysisSession & InSession,FChooserProvider & InProvider)
```

[Разбор связанной реализации](symbols-0124.md#sym-123972)

<a id="sym-123976"></a>

## FChooserAnalyzer::OnAnalysisBegin

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.h, строка 15 · prototype

```
void FChooserAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123973)

<a id="sym-123977"></a>

## FChooserAnalyzer::OnAnalysisEnd

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.h, строка 16 · function

```
void FChooserAnalyzer::OnAnalysisEnd()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-123978"></a>

## FChooserAnalyzer::OnEvent

Plugins/Chooser/Source/ChooserEditor/Private/ChooserAnalyzer.h, строка 17 · prototype

```
bool FChooserAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0124.md#sym-123974)

<a id="sym-123979"></a>

## UE::ChooserEditor::GetPropertyMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 20 · function

```
TSharedRef<SWidget> UE::ChooserEditor::GetPropertyMenu(UChooserTable * Chooser,FChooserColumnBase * Column)
```

AST · строки 20–33

```
22 Объявляет — FMenuBuilder MenuBuilder(true, MakeShared<FUICommandList>());
24 Если (UStruct* ColumnInputType = Column->GetInputBaseType())
26   Вызывает FObjectChooserWidgetFactories::CreateParametersMenu(ColumnInputType,Chooser, Chooser->GetContextOwner(), Column->GetInputValuePtr(), MenuBuilder, [Column](){ Column->InputValueChanged(); })
32 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-123980"></a>

## UE::ChooserEditor::GetPropertyMenu::__anonc5c479c60102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 27 · function

```
UE::ChooserEditor::GetPropertyMenu::__anonc5c479c60102()
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — [Column]
28 Вызывает Column->InputValueChanged()
```

<a id="sym-123981"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 36 · function

```
TSharedRef<SWidget> UE::ChooserEditor::MakeColumnHeaderWidget(UChooserTable * Chooser,FChooserColumnBase * Column,const FText & ColumnName,const FText & ColumnTooltip,const FSlateBrush * ColumnIcon,TSharedPtr<SWidget> DebugWidget,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 36–199

```
38 Объявляет — TSharedPtr<SWidget> InputValueWidget = nullptr;
40 Если (Column->HasPrimaryInput())
42   Записывает в InputValueWidget значение SNew(SComboButton) .ButtonContent() [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .HeightOverride(16.0f) [ SNew(SImage) .Image_Lambda([Column]() { static FName PropertyIcon(TEXT("Kismet.Tabs.Variables")); FName IconName = PropertyIcon; if (FChooserParameterBase* InputValue = Column->GetInputValue()) { IconName = InputValue->GetIconName(); } return FAppStyle::GetBrush(IconName); }) .ColorAndOpacity_Lambda([Column]() { if (FChooserParameterBase* InputValue = Column->GetInputValue()) { return InputValue->GetIconColor(); } return FLinearColor::Gray; }) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([Column]() { if (FChooserParameterBase* InputValue = Column->GetInputValue()) { FText DisplayName; InputValue->GetDisplayName(DisplayName); return DisplayName; } return LOCTEXT("Bind Input Value", "[None]"); }) ] ] .ToolTipText_Lambda([Column]() { bool bHasErrors = false; FText ErrorMessage; if (FChooserParameterBase* InputValue = Column->GetInputValue()) { bHasErrors = InputValue->HasCompileErrors(ErrorMessage); } return bHasErrors ? ErrorMessage : LOCTEXT("Select value to Bind", "Select value to Bind"); }) .OnGetMenuContent_Lambda([Chooser, Column]() { return GetPropertyMenu(Chooser, Column); })
115 Объявляет — TSharedRef<SVerticalBox> ColumnHeaderWidget = SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SBorder) .ToolTipText(ColumnTooltip) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Content() [ SNew(SImage).Image(ColumnIcon) ] ] + SHorizontalBox::Slot().VAlign(VAlign_Center).FillWidth(1) [ SNew(STextBlock) .Margin(FMargin(5, 0, 0, 0)) .Text(ColumnName) .ToolTipText(ColumnTooltip) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ToggleDisableTooltip","Toggle disable this column.  Disabled columns will not be evaluated and will be stripped from cooked data.")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked_Lambda([Column, Chooser]() { FScopedTransaction Transaction(LOCTEXT("Toggle Disable Column", "Toggle Disable Column")); Chooser->Modify(); Column->bDisabled = !Column->bDisabled; return FReply::Handled(); }) .Content() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Visible")) .Visibility_Lambda([Column]() { return Column->bDisabled ? EVisibility::Hidden : EVisibility::Visible; }) ] + SOverlay::Slot() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Hidden")) .Visibility_Lambda([Column]() { return Column->bDisabled ? EVisibility::Visible : EVisibility::Hidden; }) ] ] ] ] + SVerticalBox::Slot().AutoHeight() [ InputValueWidget ? InputValueWidget.ToSharedRef() : SNullWidget::NullWidget ];
170 Если (DebugWidget.IsValid())
172   Операция — ColumnHeaderWidget->AddSlot().AutoHeight() [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(FMargin(0,5,0,0)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SBorder) .ToolTipText(LOCTEXT("DebugTooltip","Debug Value: This value either comes from the attached debug target, or is manually entered.  It is used to colorize the column cells based on how they would evaulate for the given input.")) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Content() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Debug")) ] ] + SHorizontalBox::Slot().FillWidth(1) [ DebugWidget.ToSharedRef() ] ] ]
198 Возвращает ColumnHeaderWidget
```

<a id="sym-123982"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 56 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60202()
```

Лямбда AST · строки 56–67

```
55 Захват лямбды — [Column]
57 Объявляет — static FName PropertyIcon(TEXT("Kismet.Tabs.Variables"));
59 Объявляет — FName IconName = PropertyIcon;
61 Если (FChooserParameterBase* InputValue = Column->GetInputValue())
63   Записывает в IconName значение InputValue->GetIconName()
66 Возвращает FAppStyle::GetBrush(IconName)
```

<a id="sym-123983"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 69 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60302()
```

Лямбда AST · строки 69–75

```
68 Захват лямбды — [Column]
70 Если (FChooserParameterBase* InputValue = Column->GetInputValue())
72   Возвращает InputValue->GetIconColor()
74 Возвращает FLinearColor::Gray
```

<a id="sym-123984"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 86 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60402()
```

Лямбда AST · строки 86–94

```
85 Захват лямбды — [Column]
87 Если (FChooserParameterBase* InputValue = Column->GetInputValue())
89   Объявляет — FText DisplayName;
90   Вызывает InputValue->GetDisplayName(DisplayName)
91   Возвращает DisplayName
93 Возвращает LOCTEXT("Bind Input Value", "[None]")
```

<a id="sym-123985"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 98 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60502()
```

Лямбда AST · строки 98–108

```
97 Захват лямбды — [Column]
99 Объявляет — bool bHasErrors = false;
100 Объявляет — FText ErrorMessage;
102 Если (FChooserParameterBase* InputValue = Column->GetInputValue())
104   Записывает в bHasErrors значение InputValue->HasCompileErrors(ErrorMessage)
107 Возвращает bHasErrors ? ErrorMessage : LOCTEXT("Select value to Bind", "Select value to Bind")
```

<a id="sym-123986"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 110 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60602()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [Chooser, Column]
111 Возвращает GetPropertyMenu(Chooser, Column)
```

<a id="sym-123987"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60702

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 143 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60702()
```

Лямбда AST · строки 143–148

```
142 Захват лямбды — [Column, Chooser]
144 Объявляет — FScopedTransaction Transaction(LOCTEXT("Toggle Disable Column", "Toggle Disable Column"));
145 Вызывает Chooser->Modify()
146 Записывает в Column->bDisabled значение !Column->bDisabled
147 Возвращает FReply::Handled()
```

<a id="sym-123988"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60802

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 155 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60802()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [Column]
155 Возвращает Column->bDisabled ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-123989"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60902

Plugins/Chooser/Source/ChooserEditor/Private/ChooserColumnHeader.cpp, строка 160 · function

```
UE::ChooserEditor::MakeColumnHeaderWidget::__anonc5c479c60902()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [Column]
160 Возвращает Column->bDisabled ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-123990"></a>

## UChooserRowDetails::ResultAssetFilter

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.cpp, строка 21 · function

```
bool UChooserRowDetails::ResultAssetFilter(const FAssetData & AssetData)
```

AST · строки 21–28

```
23 Если (Chooser)
25   Возвращает Chooser->ResultAssetFilter(AssetData)
27 Возвращает true
```

<a id="sym-123991"></a>

## UE::ChooserEditor::FChooserDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.cpp, строка 33 · function

```
void UE::ChooserEditor::FChooserDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 33–51

```
35 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
36 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
37 Вызывает check(!Objects.IsEmpty())
39 Объявляет — UChooserTable* Chooser = Cast<UChooserTable>(Objects[0]);
41 Объявляет — IDetailCategoryBuilder& HiddenCategory = DetailBuilder.EditCategory(TEXT("Hidden"));
43 Объявляет — TArray<TSharedRef<IPropertyHandle>> HiddenProperties;
44 Вызывает HiddenCategory.GetDefaultProperties(HiddenProperties)
45 Перебор — for(TSharedRef<IPropertyHandle>& PropertyHandle : HiddenProperties)
49   Вызывает PropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-123992"></a>

## UE::ChooserEditor::FChooserRowDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.cpp, строка 54 · function

```
void UE::ChooserEditor::FChooserRowDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 54–65

```
56 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
57 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
58 Вызывает check(!Objects.IsEmpty())
60 Объявляет — UChooserRowDetails* Row = Cast<UChooserRowDetails>(Objects[0]);
61 Объявляет — UChooserTable* Chooser = Row->Chooser;
63 Объявляет — TSharedPtr<IPropertyHandle> ChooserProperty = DetailBuilder.GetProperty("Chooser", Row->StaticClass());
64 Вызывает DetailBuilder.HideProperty(ChooserProperty)
```

<a id="sym-123993"></a>

## UE::ChooserEditor::FChooserColumnDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.cpp, строка 68 · function

```
void UE::ChooserEditor::FChooserColumnDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 68–93

```
70 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
71 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
72 Вызывает check(!Objects.IsEmpty())
74 Объявляет — UChooserColumnDetails* Column = Cast<UChooserColumnDetails>(Objects[0]);
75 Объявляет — UChooserTable* Chooser = Column->Chooser;
77 Если (Chooser->ColumnsStructs.IsValidIndex(Column->Column))
79   Объявляет — IDetailCategoryBuilder& PropertiesCategory = DetailBuilder.EditCategory("Column Properties");
81   Объявляет — TSharedPtr<IPropertyHandle> ChooserProperty = DetailBuilder.GetProperty("Chooser", Column->StaticClass());
82   Вызывает DetailBuilder.HideProperty(ChooserProperty)
84   Объявляет — TSharedPtr<IPropertyHandle> ColumnsArrayProperty = ChooserProperty->GetChildHandle("ColumnsStructs");
85   Объявляет — TSharedPtr<IPropertyHandle> CurrentColumnProperty = ColumnsArrayProperty->AsArray()->GetElement(Column->Column);
87   Объявляет — IDetailPropertyRow& NewColumnProperty = PropertiesCategory.AddProperty(CurrentColumnProperty);
89   Вызывает NewColumnProperty.ShowPropertyButtons(false)
91   Вызывает NewColumnProperty.CustomWidget(true)
```

<a id="sym-123994"></a>

## UChooserRowDetails::ResultAssetFilter

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 20 · prototype

```
bool UChooserRowDetails::ResultAssetFilter(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0124.md#sym-123990)

<a id="sym-123995"></a>

## UE::ChooserEditor::FChooserDetails::FChooserDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 36 · function

```
UE::ChooserEditor::FChooserDetails::FChooserDetails()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-123996"></a>

## UE::ChooserEditor::FChooserDetails::~FChooserDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 37 · prototype

```
UE::ChooserEditor::FChooserDetails::~FChooserDetails()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-123997"></a>

## UE::ChooserEditor::FChooserDetails::MakeInstance

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 39 · function

```
TSharedRef<IDetailCustomization> UE::ChooserEditor::FChooserDetails::MakeInstance()
```

AST · строки 39–42

```
41 Возвращает MakeShareable( new FChooserDetails() )
```

<a id="sym-123998"></a>

## UE::ChooserEditor::FChooserDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 45 · prototype

```
void UE::ChooserEditor::FChooserDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0124.md#sym-123991)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-123999"></a>

## UE::ChooserEditor::FChooserRowDetails::FChooserRowDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 51 · function

```
UE::ChooserEditor::FChooserRowDetails::FChooserRowDetails()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-124000"></a>

## UE::ChooserEditor::FChooserRowDetails::~FChooserRowDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 52 · prototype

```
UE::ChooserEditor::FChooserRowDetails::~FChooserRowDetails()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

