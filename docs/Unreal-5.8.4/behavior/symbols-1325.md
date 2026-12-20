# Записи 1324001–1325000

[По модулям](README.md) · [Предыдущий том](symbols-1324.md) · [Следующий том](symbols-1326.md)

<a id="sym-1324001"></a>

## UCurveFloat::operator ==

Source/Runtime/Engine/Private/Curves/CurveFloat.cpp, строка 74 · function

```
bool UCurveFloat::operator ==(const UCurveFloat & Curve) const
```

AST · строки 74–77

```
76 Возвращает bIsEventCurve == Curve.bIsEventCurve && FloatCurve == Curve.FloatCurve
```

<a id="sym-1324002"></a>

## FRuntimeCurveLinearColor::GetLinearColorValue

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 15 · function

```
FLinearColor FRuntimeCurveLinearColor::GetLinearColorValue(float InTime) const
```

AST · строки 15–38

```
17 Если (ExternalCurve)
19   Возвращает ExternalCurve->GetLinearColorValue(InTime)
22 Объявляет — FLinearColor Result;
23 Записывает в Result.R значение ColorCurves[0].Eval(InTime)
24 Записывает в Result.G значение ColorCurves[1].Eval(InTime)
25 Записывает в Result.B значение ColorCurves[2].Eval(InTime)
28 Если (ColorCurves[3].GetNumKeys() == 0)
30   Записывает в Result.A значение 1.0f
32 Иначе
34   Записывает в Result.A значение ColorCurves[3].Eval(InTime)
37 Возвращает Result
```

<a id="sym-1324003"></a>

## UCurveLinearColor::UCurveLinearColor

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 40 · function

```
UCurveLinearColor::UCurveLinearColor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–69

```
41 Инициализирует — : Super(ObjectInitializer) , AdjustHue(0.0f) , AdjustSaturation(1.0f) , AdjustBrightness(1.0f) , AdjustBrightnessCurve(1.0f) , AdjustVibrance(0.0f) , AdjustMinAlpha(0.0f) , AdjustMaxAlpha(1.0f)
50 Ветка препроцессора — #if WITH_EDITOR
52   Если (FloatCurves[0].GetNumKeys() == 0 && FloatCurves[1].GetNumKeys() == 0 && FloatCurves[2].GetNumKeys() == 0)
57     Вызывает FloatCurves[0].AddKey(0.f, 0.f)
58     Вызывает FloatCurves[1].AddKey(0.f, 0.f)
59     Вызывает FloatCurves[2].AddKey(0.f, 0.f)
60     Вызывает FloatCurves[3].AddKey(0.f, 1.f)
63     Вызывает FloatCurves[0].AddKey(1.f, 1.f)
64     Вызывает FloatCurves[1].AddKey(1.f, 1.f)
65     Вызывает FloatCurves[2].AddKey(1.f, 1.f)
66     Вызывает FloatCurves[3].AddKey(1.f, 1.f)
```

<a id="sym-1324004"></a>

## UCurveLinearColor::GetLinearColorValue

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 71 · function

```
FLinearColor UCurveLinearColor::GetLinearColorValue(float InTime) const
```

Возвращает результат GetAdjustedColorValue с аргументами InTime, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GetAdjustedColorValue(InTime, false)
```

<a id="sym-1324005"></a>

## UCurveLinearColor::GetClampedLinearColorValue

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 76 · function

```
FLinearColor UCurveLinearColor::GetClampedLinearColorValue(float InTime) const
```

Возвращает результат GetAdjustedColorValue с аргументами InTime, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetAdjustedColorValue(InTime, true)
```

<a id="sym-1324006"></a>

## UCurveLinearColor::GetAdjustedColorValue

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 81 · function

```
FLinearColor UCurveLinearColor::GetAdjustedColorValue(float InTime,bool bClampOver1Always) const
```

AST · строки 81–143

```
85 Объявляет — const FLinearColor OriginalColor = GetUnadjustedLinearColorValue(InTime);
91 Объявляет — const bool bShouldClampValue = bClampOver1Always || ( FMath::Max3(OriginalColor.R,OriginalColor.G,OriginalColor.B) < 1.0f+UE_KINDA_SMALL_NUMBER );
95 Объявляет — FLinearColor HSVColor = OriginalColor.LinearRGBToHSV();
96 Объявляет — float& PixelHue = HSVColor.R;
97 Объявляет — float& PixelSaturation = HSVColor.G;
98 Объявляет — float& PixelValue = HSVColor.B;
101 Обновляет PixelValue операцией *= с AdjustBrightness
104 Если (!FMath::IsNearlyEqual(AdjustBrightnessCurve, 1.0f, (float)UE_KINDA_SMALL_NUMBER) && AdjustBrightnessCurve != 0.0f)
107   Записывает в PixelValue значение FMath::Pow(PixelValue, AdjustBrightnessCurve)
111 Если (!FMath::IsNearlyZero(AdjustVibrance, (float)UE_KINDA_SMALL_NUMBER))
113   Объявляет — const float SatRaisePow = 5.0f;
114   Объявляет — const float InvSatRaised = FMath::Pow(1.0f - PixelSaturation, SatRaisePow);
116   Объявляет — const float ClampedVibrance = FMath::Clamp(AdjustVibrance, 0.0f, 1.0f);
117   Объявляет — const float HalfVibrance = ClampedVibrance * 0.5f;
119   Объявляет — const float SatProduct = HalfVibrance * InvSatRaised;
121   Обновляет PixelSaturation операцией += с SatProduct
125 Обновляет PixelSaturation операцией *= с AdjustSaturation
128 Обновляет PixelHue операцией += с AdjustHue
132 Если (bShouldClampValue)
134   Записывает в PixelValue значение FMath::Clamp(PixelValue, 0.0f, 1.0f)
138 Объявляет — FLinearColor LinearColor = HSVColor.HSVToLinearRGB();
141 Записывает в LinearColor.A значение FMath::Lerp(AdjustMinAlpha, AdjustMaxAlpha, OriginalColor.A)
142 Возвращает LinearColor
```

<a id="sym-1324007"></a>

## UCurveLinearColor::GetUnadjustedLinearColorValue

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 145 · function

```
FLinearColor UCurveLinearColor::GetUnadjustedLinearColorValue(float InTime) const
```

AST · строки 145–166

```
147 Объявляет — FLinearColor Result;
149 Записывает в Result.R значение FloatCurves[0].Eval(InTime)
150 Записывает в Result.G значение FloatCurves[1].Eval(InTime)
151 Записывает в Result.B значение FloatCurves[2].Eval(InTime)
154 Если (FloatCurves[3].GetNumKeys() == 0)
156   Записывает в Result.A значение 1.0f
158 Иначе
160   Записывает в Result.A значение FloatCurves[3].Eval(InTime)
165 Возвращает Result
```

<a id="sym-1324008"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 173 · function

```
TArray<FRichCurveEditInfoConst> UCurveLinearColor::GetCurves() const
```

AST · строки 173–181

```
175 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
176 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[0], RedCurveName))
177 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[1], GreenCurveName))
178 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[2], BlueCurveName))
179 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[3], AlphaCurveName))
180 Возвращает Curves
```

<a id="sym-1324009"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 183 · function

```
void UCurveLinearColor::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 183–189

```
185 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[0], RedCurveName))
186 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[1], GreenCurveName))
187 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[2], BlueCurveName))
188 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[3], AlphaCurveName))
```

<a id="sym-1324010"></a>

## UCurveLinearColor::GetCurves

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 191 · function

```
TArray<FRichCurveEditInfo> UCurveLinearColor::GetCurves()
```

AST · строки 191–199

```
193 Объявляет — TArray<FRichCurveEditInfo> Curves;
194 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[0], RedCurveName))
195 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[1], GreenCurveName))
196 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[2], BlueCurveName))
197 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[3], AlphaCurveName))
198 Возвращает Curves
```

<a id="sym-1324011"></a>

## UCurveLinearColor::operator ==

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 201 · function

```
bool UCurveLinearColor::operator ==(const UCurveLinearColor & Curve) const
```

AST · строки 201–204

```
203 Возвращает (FloatCurves[0] == Curve.FloatCurves[0]) && (FloatCurves[1] == Curve.FloatCurves[1]) && (FloatCurves[2] == Curve.FloatCurves[2]) && (FloatCurves[3] == Curve.FloatCurves[3])
```

<a id="sym-1324012"></a>

## UCurveLinearColor::IsValidCurve

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 206 · function

```
bool UCurveLinearColor::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 206–212

```
208 Возвращает CurveInfo.CurveToEdit == &FloatCurves[0] || CurveInfo.CurveToEdit == &FloatCurves[1] || CurveInfo.CurveToEdit == &FloatCurves[2] || CurveInfo.CurveToEdit == &FloatCurves[3]
```

<a id="sym-1324013"></a>

## UCurveLinearColor::PostEditChangeProperty

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 216 · function

```
void UCurveLinearColor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1324014"></a>

## UCurveLinearColor::DrawThumbnail

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 221 · function

```
void UCurveLinearColor::DrawThumbnail(FCanvas * Canvas,FVector2D StartXY,FVector2D SizeXY)
```

AST · строки 221–240

```
226 Объявляет — FCanvasTileItem DrawItem(StartXY, FVector2D(1.f, SizeXY.Y), FLinearColor::Black);
229 Объявляет — float Width = SizeXY.X;
230 Вызывает check( Width > 1.f )
231 Цикл — for (float x = 0.f; x < Width; ++x)
233   Записывает в DrawItem.Position.X значение StartXY.X + x
235   Объявляет — FLinearColor Color = GetLinearColorValue(x * (1.f / (Width-1)) );
237   Вызывает DrawItem.SetColor(Color)
238   Вызывает DrawItem.Draw(Canvas)
```

<a id="sym-1324015"></a>

## UCurveLinearColor::PushToSourceData

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 243 · function

```
void UCurveLinearColor::PushToSourceData(TArrayView<FFloat16Color> & SrcData,int32 Start,int32 Width)
```

AST · строки 243–250

```
245 Вызывает check( Width > 1 )
246 Цикл — for (int32 x = 0; x < Width; x++)
248   Записывает в SrcData[Start + x] значение GetLinearColorValue(x * (1.f / (Width-1)) )
```

<a id="sym-1324016"></a>

## UCurveLinearColor::PushUnadjustedToSourceData

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 252 · function

```
void UCurveLinearColor::PushUnadjustedToSourceData(TArrayView<FFloat16Color> & SrcData,int32 Start,int32 Width)
```

AST · строки 252–259

```
254 Вызывает check( Width > 1 )
255 Цикл — for (int32 x = 0; x < Width; x++)
257   Записывает в SrcData[Start + x] значение GetUnadjustedLinearColorValue(x * (1.f / (Width-1)) )
```

<a id="sym-1324017"></a>

## UCurveLinearColor::OnCurveChanged

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 261 · function

```
void UCurveLinearColor::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

Передаёт управление Super::OnCurveChanged с аргументами ChangedCurveEditInfos. Сам вызов записан как отдельная инструкция.

AST · строки 261–265

```
264 Вызывает Super::OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1324018"></a>

## UCurveLinearColor::PostLoad

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 268 · function

```
void UCurveLinearColor::PostLoad()
```

AST · строки 268–279

```
270 Вызывает Super::PostLoad()
272 Ветка препроцессора — #if WITH_EDITOR
273   Если (GetLinkerCustomVersion(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::UnclampRGBColorCurves)
275     Вызывает FMessageLog("LoadErrors").Warning(FText::Format(NSLOCTEXT("CurveEditor", "CurveDataUpdate", "Linear color curves now accurately handle RGB values > 1. If you were relying on HSV clamping, please update {0}"), FText::FromString(GetName())))
```

<a id="sym-1324019"></a>

## UCurveLinearColor::Serialize

Source/Runtime/Engine/Private/Curves/CurveLinearColor.cpp, строка 281 · function

```
void UCurveLinearColor::Serialize(FArchive & Ar)
```

AST · строки 281–285

```
283 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
284 Вызывает Super::Serialize(Ar)
```

<a id="sym-1324020"></a>

## UCurveLinearColorAtlas::UCurveLinearColorAtlas

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 14 · function

```
UCurveLinearColorAtlas::UCurveLinearColorAtlas(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–34

```
15 Инициализирует — : Super(ObjectInitializer)
20 Записывает в TextureSize значение 256
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Записывает в MipGenSettings значение TMGS_NoMipmaps
25 Записывает в Filter значение TextureFilter::TF_Bilinear
26 Записывает в SRGB значение false
27 Записывает в AddressX значение TA_Clamp
28 Записывает в AddressY значение TA_Clamp
29 Записывает в CompressionSettings значение TC_HDR
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Записывает в bDisableAllAdjustments значение false
32   Записывает в bHasCachedColorAdjustments значение false
```

<a id="sym-1324021"></a>

## UCurveLinearColorAtlas::CanEditChange

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 36 · function

```
bool UCurveLinearColorAtlas::CanEditChange(const FProperty * InProperty) const
```

AST · строки 36–61

```
38 Если (!Super::CanEditChange(InProperty))
40   Возвращает false
43 Если (bDisableAllAdjustments && (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightness) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightnessCurve) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightness) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustSaturation) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustVibrance) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustRGBCurve) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustHue) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustMinAlpha) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, AdjustMaxAlpha) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, bChromaKeyTexture) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, ChromaKeyThreshold) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UTexture, ChromaKeyColor)))
57   Возвращает false
60 Возвращает true
```

<a id="sym-1324022"></a>

## UCurveLinearColorAtlas::PostEditChangeProperty

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 63 · function

```
void UCurveLinearColorAtlas::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 63–162

```
65 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
67 Объявляет — bool bRequiresNotifyMaterials = false;
69 Если (PropertyChangedEvent.Property != nullptr)
71   Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
73   Если ( PropertyName == GET_MEMBER_NAME_CHECKED(UCurveLinearColorAtlas, TextureSize) )
75     Записывает в TextureSize значение FMath::Max<uint32>(TextureSize,2)
77     Вызывает UpdateTextures()
78     Записывает в bRequiresNotifyMaterials значение true
80   Иначе
80     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCurveLinearColorAtlas, GradientCurves))
85       Цикл — for (int32 i = 0; i < GradientCurves.Num(); ++i)
87         Если (GradientCurves[i] != nullptr)
91           Вызывает GradientCurves[i]->OnUpdateCurve.RemoveAll(this)
92           Вызывает GradientCurves[i]->OnUpdateCurve.AddUObject(this, &UCurveLinearColorAtlas::OnCurveUpdated)
95       Вызывает UpdateTextures()
96       Записывает в bRequiresNotifyMaterials значение true
98     Иначе
98       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UCurveLinearColorAtlas, bDisableAllAdjustments))
100         Если (bDisableAllAdjustments)
102           Вызывает CacheAndResetColorAdjustments()
104         Иначе
106           Вызывает RestoreCachedColorAdjustments()
109         Вызывает UpdateTextures()
110         Записывает в bRequiresNotifyMaterials значение true
112       Иначе
112         Если (bDisableAllAdjustments)
114           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightness))
116             Записывает в AdjustBrightness значение 0.0f
118           Иначе
118             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightnessCurve))
120               Записывает в AdjustBrightnessCurve значение 0.0f
122             Иначе
122               Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustBrightness))
124                 Записывает в AdjustBrightness значение 0.0f
126               Иначе
126                 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustSaturation))
128                   Записывает в AdjustSaturation значение 0.0f
130                 Иначе
130                   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustVibrance))
132                     Записывает в AdjustVibrance значение 0.0f
134                   Иначе
134                     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustRGBCurve))
136                       Записывает в AdjustRGBCurve значение 0.0f
138                     Иначе
138                       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustHue))
140                         Записывает в AdjustHue значение 0.0f
142                       Иначе
142                         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustMinAlpha))
144                           Записывает в AdjustMinAlpha значение 0.0f
146                         Иначе
146                           Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, AdjustMaxAlpha))
148                             Записывает в AdjustMaxAlpha значение 0.0f
150                           Иначе
150                             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UTexture, bChromaKeyTexture))
152                               Записывает в bChromaKeyTexture значение false
158 Если (bRequiresNotifyMaterials)
160   Вызывает NotifyMaterials()
```

<a id="sym-1324023"></a>

## UCurveLinearColorAtlas::CacheAndResetColorAdjustments

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 164 · function

```
void UCurveLinearColorAtlas::CacheAndResetColorAdjustments()
```

AST · строки 164–189

```
166 Вызывает Modify()
168 Записывает в bHasCachedColorAdjustments значение true
170 Записывает в CachedColorAdjustments.bChromaKeyTexture значение bChromaKeyTexture
171 Записывает в CachedColorAdjustments.AdjustBrightness значение AdjustBrightness
172 Записывает в CachedColorAdjustments.AdjustBrightnessCurve значение AdjustBrightnessCurve
173 Записывает в CachedColorAdjustments.AdjustVibrance значение AdjustVibrance
174 Записывает в CachedColorAdjustments.AdjustSaturation значение AdjustSaturation
175 Записывает в CachedColorAdjustments.AdjustRGBCurve значение AdjustRGBCurve
176 Записывает в CachedColorAdjustments.AdjustHue значение AdjustHue
177 Записывает в CachedColorAdjustments.AdjustMinAlpha значение AdjustMinAlpha
178 Записывает в CachedColorAdjustments.AdjustMaxAlpha значение AdjustMaxAlpha
180 Записывает в AdjustBrightness значение 1.0f
181 Записывает в AdjustBrightnessCurve значение 1.0f
182 Записывает в AdjustVibrance значение 0.0f
183 Записывает в AdjustSaturation значение 1.0f
184 Записывает в AdjustRGBCurve значение 1.0f
185 Записывает в AdjustHue значение 0.0f
186 Записывает в AdjustMinAlpha значение 0.0f
187 Записывает в AdjustMaxAlpha значение 1.0f
188 Записывает в bChromaKeyTexture значение false
```

<a id="sym-1324024"></a>

## UCurveLinearColorAtlas::RestoreCachedColorAdjustments

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 191 · function

```
void UCurveLinearColorAtlas::RestoreCachedColorAdjustments()
```

AST · строки 191–207

```
193 Если (bHasCachedColorAdjustments)
195   Вызывает Modify()
197   Записывает в AdjustBrightness значение CachedColorAdjustments.AdjustBrightness
198   Записывает в AdjustBrightnessCurve значение CachedColorAdjustments.AdjustBrightnessCurve
199   Записывает в AdjustVibrance значение CachedColorAdjustments.AdjustVibrance
200   Записывает в AdjustSaturation значение CachedColorAdjustments.AdjustSaturation
201   Записывает в AdjustRGBCurve значение CachedColorAdjustments.AdjustRGBCurve
202   Записывает в AdjustHue значение CachedColorAdjustments.AdjustHue
203   Записывает в AdjustMinAlpha значение CachedColorAdjustments.AdjustMinAlpha
204   Записывает в AdjustMaxAlpha значение CachedColorAdjustments.AdjustMaxAlpha
205   Записывает в bChromaKeyTexture значение CachedColorAdjustments.bChromaKeyTexture
```

<a id="sym-1324025"></a>

## UCurveLinearColorAtlas::PostLoad

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 210 · function

```
void UCurveLinearColorAtlas::PostLoad()
```

AST · строки 210–234

```
212 Ветка препроцессора — #if WITH_EDITOR
213   Цикл — for (int32 i = 0; i < GradientCurves.Num(); ++i)
215     Если (GradientCurves[i] != nullptr)
217       Вызывает GradientCurves[i]->OnUpdateCurve.AddUObject(this, &UCurveLinearColorAtlas::OnCurveUpdated)
224   Если ( 1 )
226     Вызывает UpdateTextures()
233 Вызывает Super::PostLoad()
```

<a id="sym-1324026"></a>

## RenderGradient

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 237 · function

```
void RenderGradient(TArrayView<FFloat16Color> & InSrcData,UObject * Gradient,int32 Start,int32 Width,bool bUseUnadjustedColor)
```

AST · строки 237–261

```
239 Объявляет — UCurveLinearColor* GradientCurve = Cast<UCurveLinearColor>(Gradient);
240 Если ( GradientCurve )
243   Если (bUseUnadjustedColor)
245     Вызывает GradientCurve->PushUnadjustedToSourceData(InSrcData, Start, Width)
247   Иначе
249     Вызывает GradientCurve->PushToSourceData(InSrcData, Start, Width)
252 Иначе
254   Объявляет — FFloat16Color White16 = FLinearColor::White;
256   Цикл — for (int32 x = 0; x < Width; x++)
258     Записывает в InSrcData[Start + x] значение White16
```

<a id="sym-1324027"></a>

## UCurveLinearColorAtlas::OnCurveUpdated

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 264 · function

```
void UCurveLinearColorAtlas::OnCurveUpdated(UCurveBase * Curve,EPropertyChangeType::Type ChangeType)
```

AST · строки 264–297

```
270 Если (ChangeType == EPropertyChangeType::Interactive)
272   Завершает вызов без значения
281 Объявляет — UCurveLinearColor* Gradient = CastChecked<UCurveLinearColor>(Curve);
283 Объявляет — int32 SlotIndex = GradientCurves.Find(Gradient);
285 Если ( SlotIndex == INDEX_NONE )
290   Вызывает Gradient->OnUpdateCurve.RemoveAll(this)
291   Завершает вызов без значения
296 Вызывает UpdateTextures()
```

<a id="sym-1324028"></a>

## UCurveLinearColorAtlas::UpdateTextures

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 300 · function

```
void UCurveLinearColorAtlas::UpdateTextures()
```

AST · строки 300–344

```
302 Вызывает LLM_SCOPE(ELLMTag::Textures)
304 Записывает в TextureSize значение FMath::Max<uint32>(TextureSize,2)
305 Вызывает check( TextureSize > 1 )
308 Объявляет — uint32 NumCurves = GradientCurves.Num();
309 Объявляет — uint32 TextureHeight = FMath::Max<uint32>(NumCurves,1);
311 Вызывает PreEditChange(nullptr)
313 Если (Source.GetSizeX() != TextureSize || Source.GetSizeY() != TextureHeight || Source.GetFormat() != TSF_RGBA16F )
317   Вызывает Source.Init(TextureSize, TextureHeight, 1, 1, TSF_RGBA16F)
320 Объявляет — const int32 TextureNumPixels = TextureSize * TextureHeight;
321 Объявляет — FFloat16Color * SrcData = (FFloat16Color *) Source.LockMip(0);
323 Объявляет — TArrayView<FFloat16Color> SrcDataArrayView(SrcData,TextureNumPixels);
324 Вызывает check( Source.CalcMipSize(0) == SrcDataArrayView.NumBytes() )
326 Цикл — for (uint32 i = 0; i < NumCurves; ++i)
328   Вызывает RenderGradient(SrcDataArrayView, GradientCurves[i], i*TextureSize, TextureSize, bDisableAllAdjustments)
331 Объявляет — FFloat16Color White16 = FLinearColor::White;
333 Цикл — for (uint32 y = NumCurves; y < TextureHeight; y++)
336   Цикл — for (uint32 x = 0; x < TextureSize; x++)
338     Записывает в SrcData[y*TextureSize + x] значение White16
342 Вызывает Source.UnlockMip(0)
343 Вызывает PostEditChange()
```

<a id="sym-1324029"></a>

## UCurveLinearColorAtlas::BuildLightingGuid

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 348 · function

```
FGuid UCurveLinearColorAtlas::BuildLightingGuid()
```

Возвращает результат BuildLightingGuidFromHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает BuildLightingGuidFromHash()
```

<a id="sym-1324030"></a>

## UCurveLinearColorAtlas::GetCurveIndex

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 354 · function

```
bool UCurveLinearColorAtlas::GetCurveIndex(UCurveLinearColor * InCurve,int32 & Index)
```

AST · строки 354–362

```
356 Записывает в Index значение GradientCurves.Find(InCurve)
357 Если (Index != INDEX_NONE)
359   Возвращает true
361 Возвращает false
```

<a id="sym-1324031"></a>

## UCurveLinearColorAtlas::GetCurvePosition

Source/Runtime/Engine/Private/Curves/CurveLinearColorAtlas.cpp, строка 364 · function

```
bool UCurveLinearColorAtlas::GetCurvePosition(UCurveLinearColor * InCurve,float & Position)
```

AST · строки 364–374

```
366 Объявляет — int32 Index = GradientCurves.Find(InCurve);
367 Записывает в Position значение 0.0f
368 Если (Index != INDEX_NONE)
370   Записывает в Position значение (float)Index
371   Возвращает true
373 Возвращает false
```

<a id="sym-1324032"></a>

## FCurveOwnerInterface::GetCurveColor

Source/Runtime/Engine/Private/Curves/CurveOwnerInterface.cpp, строка 9 · function

```
FLinearColor FCurveOwnerInterface::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 9–29

```
11 Объявляет — FString CurveName = CurveInfo.CurveName.ToString();
13 Если (CurveName == TEXT("X") || CurveName == TEXT("R"))
15   Возвращает FLinearColor(1.0f, 0.05f, 0.05f)
18 Если (CurveName == TEXT("Y") || CurveName == TEXT("G"))
20   Возвращает FLinearColor(0.05f, 1.0f, 0.05f)
23 Если (CurveName == TEXT("Z") || CurveName == TEXT("B"))
25   Возвращает FLinearColor(0.1f, 0.2f, 1.0f)
28 Возвращает FLinearColor(0.2f, 0.2f, 0.2f)
```

<a id="sym-1324033"></a>

## FRuntimeVectorCurve::GetValue

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 11 · function

```
FVector FRuntimeVectorCurve::GetValue(float InTime) const
```

AST · строки 11–23

```
13 Если (ExternalCurve)
15   Возвращает ExternalCurve->GetVectorValue(InTime)
18 Объявляет — FVector Result;
19 Записывает в Result.X значение VectorCurves[0].Eval(InTime)
20 Записывает в Result.Y значение VectorCurves[1].Eval(InTime)
21 Записывает в Result.Z значение VectorCurves[2].Eval(InTime)
22 Возвращает Result
```

<a id="sym-1324034"></a>

## FRuntimeVectorCurve::GetRichCurve

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 25 · function

```
FRichCurve * FRuntimeVectorCurve::GetRichCurve(int32 Index)
```

AST · строки 25–40

```
27 Если (Index < 0 || Index >= 3)
29   Возвращает nullptr
32 Если (ExternalCurve != nullptr)
34   Возвращает &(ExternalCurve->FloatCurves[Index])
36 Иначе
38   Возвращает &(VectorCurves[Index])
```

<a id="sym-1324035"></a>

## FRuntimeVectorCurve::GetRichCurveConst

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 42 · function

```
const FRichCurve * FRuntimeVectorCurve::GetRichCurveConst(int32 Index) const
```

AST · строки 42–57

```
44 Если (Index < 0 || Index >= 3)
46   Возвращает nullptr
49 Если (ExternalCurve != nullptr)
51   Возвращает &(ExternalCurve->FloatCurves[Index])
53 Иначе
55   Возвращает &(VectorCurves[Index])
```

<a id="sym-1324036"></a>

## UCurveVector::UCurveVector

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 59 · function

```
UCurveVector::UCurveVector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 59–62

```
60 Инициализирует — : Super(ObjectInitializer)
61 Пустое тело функции.
```

<a id="sym-1324037"></a>

## UCurveVector::GetVectorValue

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 64 · function

```
FVector UCurveVector::GetVectorValue(float InTime) const
```

AST · строки 64–71

```
66 Объявляет — FVector Result;
67 Записывает в Result.X значение FloatCurves[0].Eval(InTime)
68 Записывает в Result.Y значение FloatCurves[1].Eval(InTime)
69 Записывает в Result.Z значение FloatCurves[2].Eval(InTime)
70 Возвращает Result
```

<a id="sym-1324038"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 77 · function

```
TArray<FRichCurveEditInfoConst> UCurveVector::GetCurves() const
```

AST · строки 77–84

```
79 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
80 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[0], XCurveName))
81 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[1], YCurveName))
82 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[2], ZCurveName))
83 Возвращает Curves
```

<a id="sym-1324039"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 86 · function

```
void UCurveVector::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 86–91

```
88 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[0], XCurveName))
89 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[1], YCurveName))
90 Вызывает Curves.Add(FRichCurveEditInfoConst(&FloatCurves[2], ZCurveName))
```

<a id="sym-1324040"></a>

## UCurveVector::GetCurves

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 93 · function

```
TArray<FRichCurveEditInfo> UCurveVector::GetCurves()
```

AST · строки 93–100

```
95 Объявляет — TArray<FRichCurveEditInfo> Curves;
96 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[0], XCurveName))
97 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[1], YCurveName))
98 Вызывает Curves.Add(FRichCurveEditInfo(&FloatCurves[2], ZCurveName))
99 Возвращает Curves
```

<a id="sym-1324041"></a>

## UCurveVector::operator ==

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 102 · function

```
bool UCurveVector::operator ==(const UCurveVector & Curve) const
```

AST · строки 102–105

```
104 Возвращает (FloatCurves[0] == Curve.FloatCurves[0]) && (FloatCurves[1] == Curve.FloatCurves[1]) && (FloatCurves[2] == Curve.FloatCurves[2])
```

<a id="sym-1324042"></a>

## UCurveVector::IsValidCurve

Source/Runtime/Engine/Private/Curves/CurveVector.cpp, строка 107 · function

```
bool UCurveVector::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 107–112

```
109 Возвращает CurveInfo.CurveToEdit == &FloatCurves[0] || CurveInfo.CurveToEdit == &FloatCurves[1] || CurveInfo.CurveToEdit == &FloatCurves[2]
```

<a id="sym-1324043"></a>

## FIndexedCurve::GetIndexSafe

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 11 · function

```
int32 FIndexedCurve::GetIndexSafe(FKeyHandle KeyHandle) const
```

AST · строки 11–14

```
13 Возвращает IsKeyHandleValid(KeyHandle) ? *KeyHandlesToIndices.Find(KeyHandle) : INDEX_NONE
```

<a id="sym-1324044"></a>

## FIndexedCurve::IsKeyHandleValid

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 16 · function

```
bool FIndexedCurve::IsKeyHandleValid(FKeyHandle KeyHandle) const
```

AST · строки 16–26

```
18 Объявляет — const int32 NumKeys = GetNumKeys();
19 Вызывает EnsureAllIndicesHaveHandles_Internal(NumKeys)
21 Если (const int32* IndexPtr = FindIndex(KeyHandle))
23   Возвращает (*IndexPtr >= 0 && *IndexPtr < NumKeys)
25 Возвращает false
```

<a id="sym-1324045"></a>

## FIndexedCurve::EnsureAllIndicesHaveHandles_Internal

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 32 · function

```
void FIndexedCurve::EnsureAllIndicesHaveHandles_Internal(const int32 NumKeys) const
```

AST · строки 32–38

```
34 Если (KeyHandlesToIndices.Num() != NumKeys)
36   Вызывает KeyHandlesToIndices.EnsureAllIndicesHaveHandles(NumKeys)
```

<a id="sym-1324046"></a>

## FIndexedCurve::GetNextKey

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 40 · function

```
FKeyHandle FIndexedCurve::GetNextKey(FKeyHandle KeyHandle) const
```

AST · строки 40–53

```
42 Если (const int32* KeyIndex = FindIndex(KeyHandle))
44   Объявляет — const int32 NextKeyIndex = *KeyIndex + 1;
46   Если (NextKeyIndex < GetNumKeys())
48     Возвращает GetKeyHandle(NextKeyIndex)
52 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324047"></a>

## FIndexedCurve::GetPreviousKey

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 55 · function

```
FKeyHandle FIndexedCurve::GetPreviousKey(FKeyHandle KeyHandle) const
```

AST · строки 55–68

```
57 Если (const int32* KeyIndex = FindIndex(KeyHandle))
59   Объявляет — const int32 PrevKeyIndex = *KeyIndex - 1;
61   Если (PrevKeyIndex >= 0)
63     Возвращает GetKeyHandle(PrevKeyIndex)
67 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324048"></a>

## FIndexedCurve::GetIndex

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 70 · function

```
int32 FIndexedCurve::GetIndex(FKeyHandle KeyHandle) const
```

AST · строки 70–75

```
72 Объявляет — const int32* KeyIndex = FindIndex(KeyHandle);
73 Вызывает check(KeyIndex)
74 Возвращает *KeyIndex
```

<a id="sym-1324049"></a>

## FIndexedCurve::GetKeyHandle

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 78 · function

```
FKeyHandle FIndexedCurve::GetKeyHandle(int32 KeyIndex) const
```

AST · строки 78–87

```
80 Если (KeyIndex >= 0 && KeyIndex < GetNumKeys())
82   Вызывает EnsureIndexHasAHandle(KeyIndex)
83   Возвращает *KeyHandlesToIndices.FindKey(KeyIndex)
86 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324050"></a>

## FIndexedCurve::ShiftCurve

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 89 · function

```
void FIndexedCurve::ShiftCurve(float DeltaTime)
```

AST · строки 89–102

```
91 Вызывает EnsureAllIndicesHaveHandles()
93 Объявляет — TSet<FKeyHandle> KeyHandles;
94 Вызывает KeyHandles.Reserve(KeyHandlesToIndices.Num())
96 Цикл — for (auto It = KeyHandlesToIndices.CreateConstIterator(); It; ++It)
98   Вызывает KeyHandles.Add(*It)
101 Вызывает ShiftCurve(DeltaTime, KeyHandles)
```

<a id="sym-1324051"></a>

## FIndexedCurve::ShiftCurve

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 104 · function

```
void FIndexedCurve::ShiftCurve(float DeltaTime,const TSet<FKeyHandle> & KeyHandles)
```

AST · строки 104–117

```
106 Если (KeyHandles.Num() != 0)
108   Цикл — for (auto It = KeyHandles.CreateConstIterator(); It; ++It)
110     Объявляет — const FKeyHandle& KeyHandle = *It;
111     Если (KeyHandlesToIndices.Find(KeyHandle) != nullptr)
113       Вызывает SetKeyTime(KeyHandle, GetKeyTime(KeyHandle) + DeltaTime)
```

<a id="sym-1324052"></a>

## FIndexedCurve::ScaleCurve

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 119 · function

```
void FIndexedCurve::ScaleCurve(float ScaleOrigin,float ScaleFactor)
```

AST · строки 119–132

```
121 Вызывает EnsureAllIndicesHaveHandles()
123 Объявляет — TSet<FKeyHandle> KeyHandles;
124 Вызывает KeyHandles.Reserve(KeyHandlesToIndices.Num())
126 Цикл — for (auto It = KeyHandlesToIndices.CreateConstIterator(); It; ++It)
128   Вызывает KeyHandles.Add(*It)
131 Вызывает ScaleCurve(ScaleOrigin, ScaleFactor, KeyHandles)
```

<a id="sym-1324053"></a>

## FIndexedCurve::ScaleCurve

Source/Runtime/Engine/Private/Curves/IndexedCurve.cpp, строка 134 · function

```
void FIndexedCurve::ScaleCurve(float ScaleOrigin,float ScaleFactor,const TSet<FKeyHandle> & KeyHandles)
```

AST · строки 134–147

```
136 Если (KeyHandles.Num() != 0)
138   Цикл — for (auto It = KeyHandles.CreateConstIterator(); It; ++It)
140     Объявляет — const FKeyHandle& KeyHandle = *It;
141     Если (KeyHandlesToIndices.Find(KeyHandle) != nullptr)
143       Вызывает SetKeyTime(KeyHandle, (GetKeyTime(KeyHandle) - ScaleOrigin) * ScaleFactor + ScaleOrigin)
```

<a id="sym-1324054"></a>

## FIntegralCurve::Evaluate

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 7 · function

```
int32 FIntegralCurve::Evaluate(float Time,int32 InDefaultValue) const
```

AST · строки 7–40

```
10 Объявляет — int32 ReturnVal = DefaultValue == MAX_int32 ? InDefaultValue : DefaultValue;
12 Если (Keys.Num() == 0 || (bUseDefaultValueBeforeFirstKey && Time < Keys[0].Time))
16 Иначе
16   Если (Keys.Num() < 2 || Time < Keys[0].Time)
19     Записывает в ReturnVal значение Keys[0].Value
21   Иначе
21     Если (Time < Keys[Keys.Num() - 1].Time)
24       Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
26         Если (Time < Keys[i].Time)
28           Записывает в ReturnVal значение Keys[FMath::Max(0, i - 1)].Value
29           Выходит из ближайшего цикла или switch — break;
33     Иначе
36       Записывает в ReturnVal значение Keys[Keys.Num() - 1].Value
39 Возвращает ReturnVal
```

<a id="sym-1324055"></a>

## FIntegralCurve::GetKeyIterator

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 43 · function

```
TArray<FIntegralKey>::TConstIterator FIntegralCurve::GetKeyIterator() const
```

Возвращает результат Keys.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Keys.CreateConstIterator()
```

<a id="sym-1324056"></a>

## FIntegralCurve::AddKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 49 · function

```
FKeyHandle FIntegralCurve::AddKey(float InTime,int32 InValue,FKeyHandle InKeyHandle)
```

AST · строки 49–58

```
51 Объявляет — int32 Index = 0;
52 Цикл — for (; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
52   Операция — ;
53 Вызывает Keys.Insert(FIntegralKey(InTime, InValue), Index)
55 Вызывает KeyHandlesToIndices.Add(InKeyHandle, Index)
57 Возвращает GetKeyHandle(Index)
```

<a id="sym-1324057"></a>

## FIntegralCurve::DeleteKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 61 · function

```
void FIntegralCurve::DeleteKey(FKeyHandle InKeyHandle)
```

AST · строки 61–68

```
63 Объявляет — int32 Index = GetIndex(InKeyHandle);
65 Вызывает Keys.RemoveAt(Index)
67 Вызывает KeyHandlesToIndices.Remove(InKeyHandle)
```

<a id="sym-1324058"></a>

## FIntegralCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 71 · function

```
FKeyHandle FIntegralCurve::UpdateOrAddKey(float InTime,int32 Value,float KeyTimeTolerance)
```

AST · строки 71–93

```
73 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
75   Объявляет — float KeyTime = Keys[KeyIndex].Time;
77   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
79     Записывает в Keys[KeyIndex].Value значение Value
80     Возвращает GetKeyHandle(KeyIndex)
83   Если (KeyTime > InTime)
87     Выходит из ближайшего цикла или switch — break;
92 Возвращает AddKey(InTime, Value)
```

<a id="sym-1324059"></a>

## FIntegralCurve::SetKeyTime

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 96 · function

```
void FIntegralCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 96–110

```
98 Если (IsKeyHandleValid(KeyHandle))
100   Объявляет — const FIntegralKey OldKey = GetKey(KeyHandle);
102   Вызывает DeleteKey(KeyHandle)
103   Вызывает AddKey(NewTime, OldKey.Value, KeyHandle)
106   Объявляет — FIntegralKey& NewKey = GetKey(KeyHandle);
107   Записывает в NewKey значение OldKey
108   Записывает в NewKey.Time значение NewTime
```

<a id="sym-1324060"></a>

## FIntegralCurve::GetKeyTime

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 113 · function

```
float FIntegralCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 113–121

```
115 Если (!IsKeyHandleValid(KeyHandle))
117   Возвращает 0.f
120 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1324061"></a>

## FIntegralCurve::SetKeyValue

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 124 · function

```
void FIntegralCurve::SetKeyValue(FKeyHandle KeyHandle,int32 NewValue)
```

AST · строки 124–130

```
126 Если (IsKeyHandleValid(KeyHandle))
128   Записывает в GetKey(KeyHandle).Value значение NewValue
```

<a id="sym-1324062"></a>

## FIntegralCurve::GetKeyValue

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 133 · function

```
int32 FIntegralCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

AST · строки 133–141

```
135 Если (!IsKeyHandleValid(KeyHandle))
137   Возвращает 0.f
140 Возвращает GetKey(KeyHandle).Value
```

<a id="sym-1324063"></a>

## FIntegralCurve::GetKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 144 · function

```
FIntegralKey & FIntegralCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 144–148

```
146 Вызывает EnsureAllIndicesHaveHandles()
147 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324064"></a>

## FIntegralCurve::GetKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 151 · function

```
FIntegralKey FIntegralCurve::GetKey(FKeyHandle KeyHandle) const
```

AST · строки 151–155

```
153 Вызывает EnsureAllIndicesHaveHandles()
154 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324065"></a>

## FIntegralCurve::FindKey

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 158 · function

```
FKeyHandle FIntegralCurve::FindKey(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 158–184

```
160 Объявляет — int32 Start = 0;
161 Объявляет — int32 End = Keys.Num() - 1;
164 Цикл с условием — while (Start <= End)
166   Объявляет — int32 TestPos = Start + (End - Start) / 2;
167   Объявляет — float TestKeyTime = Keys[TestPos].Time;
169   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
171     Возвращает GetKeyHandle(TestPos)
173   Иначе
173     Если (TestKeyTime < KeyTime)
175       Записывает в Start значение TestPos + 1
177     Иначе
179       Записывает в End значение TestPos - 1
183 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324066"></a>

## FIntegralCurve::FindKeyBeforeOrAt

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 186 · function

```
FKeyHandle FIntegralCurve::FindKeyBeforeOrAt(float KeyTime) const
```

AST · строки 186–226

```
189 Если (Keys.Num() == 0 || KeyTime < Keys[0].Time)
191   Возвращает FKeyHandle::Invalid()
195 Если (KeyTime >= Keys[Keys.Num() - 1].Time)
197   Возвращает GetKeyHandle(Keys.Num() - 1)
201 Объявляет — int32 Start = 0;
202 Объявляет — int32 End = Keys.Num() - 1;
203 Объявляет — int32 FoundIndex = -1;
204 Цикл с условием — while (FoundIndex < 0)
206   Объявляет — int32 TestPos = (Start + End) / 2;
207   Объявляет — float TestKeyTime = Keys[TestPos].Time;
208   Объявляет — float NextTestKeyTime = Keys[TestPos + 1].Time;
209   Если (TestKeyTime <= KeyTime)
211     Если (NextTestKeyTime > KeyTime)
213       Записывает в FoundIndex значение TestPos
215     Иначе
217       Записывает в Start значение TestPos + 1
220   Иначе
222     Записывает в End значение TestPos
225 Возвращает GetKeyHandle(FoundIndex)
```

<a id="sym-1324067"></a>

## FIntegralCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/IntegralCurve.cpp, строка 228 · function

```
void FIntegralCurve::RemoveRedundantKeys()
```

AST · строки 228–257

```
230 Объявляет — TArray<FKeyHandle> KeyHandlesToRemove;
231 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
233   Если (KeyIndex + 2 < Keys.Num())
235     Объявляет — const FIntegralKey& CurrentKey = Keys[KeyIndex];
236     Объявляет — const FIntegralKey& NextKeyOne = Keys[KeyIndex + 1];
237     Объявляет — const FIntegralKey& NextKeyTwo = Keys[KeyIndex + 2];
239     Если (CurrentKey.Value == NextKeyOne.Value && NextKeyOne.Value == NextKeyTwo.Value)
241       Вызывает KeyHandlesToRemove.Add(GetKeyHandle(KeyIndex + 1))
246 Перебор — for (const FKeyHandle& Handle : KeyHandlesToRemove)
248   Вызывает DeleteKey(Handle)
252 Если (Keys.Num() == 1)
254   Записывает в DefaultValue значение Keys[0].Value
255   Вызывает DeleteKey(GetKeyHandle(0))
```

<a id="sym-1324068"></a>

## FKeyHandle::FKeyHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 9 · function

```
UE_AUTORTFM_ALWAYS_OPEN FKeyHandle::FKeyHandle()
```

AST · строки 9–31

```
11 Объявляет — static std::atomic<uint32> LastKeyHandleIndex = 1;
12 Записывает в Index значение ++LastKeyHandleIndex
14 Если (Index == 0)
17   Если (IsRunningCookCommandlet())
21     Цикл с условием — while (Index == 0)
23       Записывает в Index значение ++LastKeyHandleIndex
26   Иначе
28     Вызывает check(Index != 0)
```

<a id="sym-1324069"></a>

## FKeyHandle::FKeyHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 33 · function

```
FKeyHandle::FKeyHandle(uint32 SpecificIndex)
```

AST · строки 33–35

```
34 Инициализирует — : Index(SpecificIndex)
35 Пустое тело функции.
```

<a id="sym-1324070"></a>

## FKeyHandle::Invalid

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 37 · function

```
FKeyHandle FKeyHandle::Invalid()
```

Возвращает результат FKeyHandle с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FKeyHandle(0)
```

<a id="sym-1324071"></a>

## FKeyHandle::IsValid

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 42 · function

```
bool FKeyHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда 0.

AST · строки 42–45

```
44 Возвращает Index != 0
```

<a id="sym-1324072"></a>

## FKeyHandleMap::Initialize

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 47 · function

```
void FKeyHandleMap::Initialize(TArrayView<const FKeyHandle> InKeyHandles)
```

AST · строки 47–57

```
49 Вызывает Empty(InKeyHandles.Num())
51 Цикл — for (int32 Index = 0; Index < InKeyHandles.Num(); ++Index)
53   Объявляет — const FKeyHandle& Handle = InKeyHandles[Index];
54   Вызывает KeyHandles.Add(Handle)
55   Вызывает KeyHandlesToIndices.Add(Handle, Index)
```

<a id="sym-1324073"></a>

## FKeyHandleMap::Add

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 62 · function

```
void FKeyHandleMap::Add(const FKeyHandle & InHandle,int32 InIndex)
```

AST · строки 62–89

```
65 Если (InIndex > KeyHandles.Num())
67   Вызывает KeyHandles.Reserve(InIndex+1)
68   Цикл — for(int32 NewIndex = KeyHandles.Num(); NewIndex < InIndex; ++NewIndex)
70     Вызывает KeyHandles.AddDefaulted()
71     Вызывает KeyHandlesToIndices.Add(KeyHandles.Last(), NewIndex)
73   Вызывает KeyHandles.Add(InHandle)
75 Иначе
77   Если (InIndex < KeyHandles.Num())
79     Цикл — for (auto It = KeyHandlesToIndices.CreateIterator(); It; ++It)
81       Объявляет — int32& KeyIndex = It.Value();
82       Если (KeyIndex >= InIndex)
82         Операция — ++KeyIndex
85   Вызывает KeyHandles.Insert(InHandle, InIndex)
88 Вызывает KeyHandlesToIndices.Add(InHandle, InIndex)
```

<a id="sym-1324074"></a>

## FKeyHandleMap::SetKeyHandles

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 92 · function

```
void FKeyHandleMap::SetKeyHandles(int32 Num)
```

AST · строки 92–102

```
94 Вызывает KeyHandles.Reserve(Num)
95 Вызывает KeyHandlesToIndices.Reserve(Num)
96 Цикл — for (int32 Index = 0; Index < Num; ++Index)
98   Объявляет — FKeyHandle Handle;
99   Вызывает KeyHandles.Add(Handle)
100   Вызывает KeyHandlesToIndices.Add(Handle, Index)
```

<a id="sym-1324075"></a>

## FKeyHandleMap::Empty

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 105 · function

```
void FKeyHandleMap::Empty(int32 ExpectedNumElements)
```

AST · строки 105–109

```
107 Вызывает KeyHandlesToIndices.Empty(ExpectedNumElements)
108 Вызывает KeyHandles.Empty(ExpectedNumElements)
```

<a id="sym-1324076"></a>

## FKeyHandleMap::Reserve

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 112 · function

```
void FKeyHandleMap::Reserve(int32 NumElements)
```

AST · строки 112–116

```
114 Вызывает KeyHandlesToIndices.Reserve(NumElements)
115 Вызывает KeyHandles.Reserve(NumElements)
```

<a id="sym-1324077"></a>

## FKeyHandleMap::Remove

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 119 · function

```
void FKeyHandleMap::Remove(const FKeyHandle & InHandle)
```

AST · строки 119–133

```
121 Объявляет — int32 Index = INDEX_NONE;
122 Если (KeyHandlesToIndices.RemoveAndCopyValue(InHandle, Index))
125   Цикл — for (auto It = KeyHandlesToIndices.CreateIterator(); It; ++It)
127     Объявляет — int32& KeyIndex = It.Value();
128     Если (KeyIndex >= Index)
128       Операция — --KeyIndex
131   Вызывает KeyHandles.RemoveAt(Index)
```

<a id="sym-1324078"></a>

## FKeyHandleMap::FindKey

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 135 · function

```
const FKeyHandle * FKeyHandleMap::FindKey(int32 KeyIndex) const
```

AST · строки 135–142

```
137 Если (KeyIndex >= 0 && KeyIndex < KeyHandles.Num())
139   Возвращает &KeyHandles[KeyIndex]
141 Возвращает nullptr
```

<a id="sym-1324079"></a>

## FKeyHandleMap::Serialize

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 144 · function

```
bool FKeyHandleMap::Serialize(FArchive & Ar)
```

AST · строки 144–154

```
147 Если ( Ar.IsTransacting() )
149   Операция — Ar << KeyHandlesToIndices
150   Операция — Ar << KeyHandles
153 Возвращает true
```

<a id="sym-1324080"></a>

## FKeyHandleMap::EnsureAllIndicesHaveHandles

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 156 · function

```
void FKeyHandleMap::EnsureAllIndicesHaveHandles(int32 NumIndices)
```

AST · строки 156–176

```
158 Если (KeyHandles.Num() > NumIndices)
160   Цикл — for (int32 Index = NumIndices; Index < KeyHandles.Num(); ++Index)
162     Вызывает KeyHandlesToIndices.Remove(KeyHandles[Index])
165   Вызывает KeyHandles.SetNum(NumIndices)
167 Иначе
167   Если (KeyHandles.Num() < NumIndices)
169     Вызывает KeyHandles.Reserve(NumIndices)
170     Цикл — for (int32 NewIndex = KeyHandles.Num(); NewIndex < NumIndices; ++NewIndex)
172       Вызывает KeyHandles.AddDefaulted()
173       Вызывает KeyHandlesToIndices.Add(KeyHandles.Last(), NewIndex)
```

<a id="sym-1324081"></a>

## FKeyHandleMap::EnsureIndexHasAHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 178 · function

```
void FKeyHandleMap::EnsureIndexHasAHandle(int32 KeyIndex)
```

AST · строки 178–185

```
180 Объявляет — const FKeyHandle* KeyHandle = FindKey(KeyIndex);
181 Если (!KeyHandle)
183   Вызывает Add(FKeyHandle(), KeyIndex)
```

<a id="sym-1324082"></a>

## FKeyHandleLookupTable::GetIndex

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 187 · function

```
int32 FKeyHandleLookupTable::GetIndex(FKeyHandle KeyHandle)
```

AST · строки 187–191

```
189 Объявляет — const int32* Index = KeyHandlesToIndices.Find(KeyHandle);
190 Возвращает Index ? *Index : INDEX_NONE
```

<a id="sym-1324083"></a>

## FKeyHandleLookupTable::FindOrAddKeyHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 193 · function

```
FKeyHandle FKeyHandleLookupTable::FindOrAddKeyHandle(int32 Index)
```

AST · строки 193–207

```
195 Если (KeyHandles.IsValidIndex(Index))
197   Возвращает KeyHandles[Index]
201 Объявляет — FKeyHandle NewKeyHandle;
203 Вызывает KeyHandles.Insert(Index, NewKeyHandle)
204 Вызывает KeyHandlesToIndices.Add(NewKeyHandle, Index)
206 Возвращает NewKeyHandle
```

<a id="sym-1324084"></a>

## FKeyHandleLookupTable::MoveHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 209 · function

```
void FKeyHandleLookupTable::MoveHandle(int32 OldIndex,int32 NewIndex)
```

AST · строки 209–227

```
211 Если (KeyHandles.IsValidIndex(OldIndex))
213   Объявляет — FKeyHandle Handle = KeyHandles[OldIndex];
215   Вызывает KeyHandles.RemoveAt(OldIndex)
216   Вызывает RelocateKeyHandles(OldIndex, -1)
218   Если (NewIndex < KeyHandles.GetMaxIndex())
221     Вызывает RelocateKeyHandles(NewIndex, 1)
224   Вызывает KeyHandles.Insert(NewIndex, Handle)
225   Вызывает KeyHandlesToIndices.Add(Handle, NewIndex)
```

<a id="sym-1324085"></a>

## FKeyHandleLookupTable::AllocateHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 229 · function

```
FKeyHandle FKeyHandleLookupTable::AllocateHandle(int32 Index)
```

AST · строки 229–242

```
231 Объявляет — FKeyHandle NewKeyHandle;
233 Если (Index < KeyHandles.GetMaxIndex())
236   Вызывает RelocateKeyHandles(Index, 1)
239 Вызывает KeyHandles.Insert(Index, NewKeyHandle)
240 Вызывает KeyHandlesToIndices.Add(NewKeyHandle, Index)
241 Возвращает NewKeyHandle
```

<a id="sym-1324086"></a>

## FKeyHandleLookupTable::DeallocateHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 244 · function

```
void FKeyHandleLookupTable::DeallocateHandle(int32 Index)
```

AST · строки 244–254

```
246 Если (KeyHandles.IsValidIndex(Index))
248   Вызывает KeyHandlesToIndices.Remove(KeyHandles[Index])
249   Вызывает KeyHandles.RemoveAt(Index, 1)
252   Вызывает RelocateKeyHandles(Index+1, -1)
```

<a id="sym-1324087"></a>

## FKeyHandleLookupTable::ReplaceHandle

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 256 · function

```
void FKeyHandleLookupTable::ReplaceHandle(int32 Index,FKeyHandle HandleToReplace)
```

AST · строки 256–264

```
258 Если (KeyHandles.IsValidIndex(Index) && !KeyHandlesToIndices.Contains(HandleToReplace))
260   Вызывает KeyHandlesToIndices.Remove(KeyHandles[Index])
261   Вызывает KeyHandlesToIndices.Add(HandleToReplace, Index)
262   Записывает в KeyHandles[Index] значение HandleToReplace
```

<a id="sym-1324088"></a>

## FKeyHandleLookupTable::Reset

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 266 · function

```
void FKeyHandleLookupTable::Reset()
```

AST · строки 266–270

```
268 Вызывает KeyHandles.Reset()
269 Вызывает KeyHandlesToIndices.Reset()
```

<a id="sym-1324089"></a>

## FKeyHandleLookupTable::Serialize

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 272 · function

```
bool FKeyHandleLookupTable::Serialize(FArchive & Ar)
```

AST · строки 272–309

```
275 Если (Ar.IsTransacting())
278   Объявляет — int32 NumHandles = KeyHandles.GetMaxIndex();
279   Операция — Ar << NumHandles
281   Объявляет — FKeyHandle InvalidHandle = FKeyHandle::Invalid();
283   Если (Ar.IsLoading())
285     Вызывает KeyHandles.Empty(NumHandles)
286     Цикл — for (int32 Index = 0; Index < NumHandles; ++Index)
288       Объявляет — FKeyHandle Handle = InvalidHandle;
289       Операция — Ar << Handle
290       Если (Handle != InvalidHandle)
292         Вызывает KeyHandles.Insert(Index, Handle)
296   Иначе
296     Если (Ar.IsSaving())
298       Цикл — for (int32 Index = 0; Index < NumHandles; ++Index)
300         Объявляет — FKeyHandle Handle = KeyHandles.IsAllocated(Index) ? KeyHandles[Index] : InvalidHandle;
301         Операция — Ar << Handle
305   Операция — Ar << KeyHandlesToIndices
308 Возвращает true
```

<a id="sym-1324090"></a>

## FKeyHandleLookupTable::RelocateKeyHandles

Source/Runtime/Engine/Private/Curves/KeyHandle.cpp, строка 311 · function

```
void FKeyHandleLookupTable::RelocateKeyHandles(int32 StartAtIndex,int32 DeltaIndex)
```

AST · строки 311–350

```
313 Если (DeltaIndex == 0)
315   Завершает вызов без значения
318 Объявляет — const int32 OldNumKeys = KeyHandles.GetMaxIndex();
319 Объявляет — const int32 NewNumKeys = KeyHandles.GetMaxIndex() + DeltaIndex;
322 Объявляет — const int32 StartIndex = DeltaIndex > 0 ? OldNumKeys-1 : StartAtIndex;
323 Объявляет — const int32 EndIndex = DeltaIndex > 0 ? StartAtIndex-1 : OldNumKeys;
324 Объявляет — const int32 Inc = DeltaIndex > 0 ? -1 : 1;
326 Если (DeltaIndex > 0)
329   Вызывает KeyHandles.Reserve(NewNumKeys)
333 Цикл — for (int32 FixupIndex = StartIndex; FixupIndex != EndIndex; FixupIndex += Inc)
335   Если (KeyHandles.IsAllocated(FixupIndex))
337     Объявляет — FKeyHandle Handle = KeyHandles[FixupIndex];
339     Вызывает KeyHandles.Insert(FixupIndex+DeltaIndex, Handle)
340     Вызывает KeyHandlesToIndices.Add(Handle, FixupIndex+DeltaIndex)
342     Вызывает KeyHandles.RemoveAt(FixupIndex)
346 Если (DeltaIndex < 0)
348   Вызывает KeyHandles.Shrink()
```

<a id="sym-1324091"></a>

## FLinearColorRamp::SetFrom

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 17 · function

```
void FLinearColorRamp::SetFrom(const FLinearColorRamp & Other)
```

AST · строки 17–24

```
19 Записывает в RichCurves[0] значение Other.RichCurves[0]
20 Записывает в RichCurves[1] значение Other.RichCurves[1]
21 Записывает в RichCurves[2] значение Other.RichCurves[2]
22 Записывает в RichCurves[3] значение Other.RichCurves[3]
23 Вызывает OnCurveChanged(GetCurves())
```

<a id="sym-1324092"></a>

## FLinearColorRamp::IsEmpty

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 27 · function

```
bool FLinearColorRamp::IsEmpty() const
```

AST · строки 27–33

```
29 Возвращает (RichCurves[0].IsEmpty() && RichCurves[1].IsEmpty() && RichCurves[2].IsEmpty() && RichCurves[3].IsEmpty())
```

<a id="sym-1324093"></a>

## FLinearColorRamp::Reset

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 35 · function

```
void FLinearColorRamp::Reset()
```

AST · строки 35–41

```
37 Вызывает RichCurves[0].Reset()
38 Вызывает RichCurves[1].Reset()
39 Вызывает RichCurves[2].Reset()
40 Вызывает RichCurves[3].Reset()
```

<a id="sym-1324094"></a>

## FLinearColorRamp::SetColorAtTime

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 43 · function

```
void FLinearColorRamp::SetColorAtTime(float Time,const FLinearColor & Color,bool bOnlyRBG)
```

AST · строки 43–52

```
45 Вызывает RichCurves[0].AddKey(Time, Color.R)
46 Вызывает RichCurves[1].AddKey(Time, Color.G)
47 Вызывает RichCurves[2].AddKey(Time, Color.B)
48 Если (!bOnlyRBG)
50   Вызывает RichCurves[3].AddKey(Time, Color.A)
```

<a id="sym-1324095"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 54 · function

```
TArray<FRichCurveEditInfoConst> FLinearColorRamp::GetCurves() const
```

AST · строки 54–62

```
56 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
57 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0], UE::LinearColorMap::Private::RedCurveName))
58 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1], UE::LinearColorMap::Private::GreenCurveName))
59 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2], UE::LinearColorMap::Private::BlueCurveName))
60 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3], UE::LinearColorMap::Private::AlphaCurveName))
61 Возвращает Curves
```

<a id="sym-1324096"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 64 · function

```
void FLinearColorRamp::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 64–70

```
66 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[0],UE::LinearColorMap::Private::RedCurveName))
67 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[1],UE::LinearColorMap::Private::GreenCurveName))
68 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[2],UE::LinearColorMap::Private::BlueCurveName))
69 Вызывает Curves.Add(FRichCurveEditInfoConst(&RichCurves[3],UE::LinearColorMap::Private::AlphaCurveName))
```

<a id="sym-1324097"></a>

## FLinearColorRamp::GetCurves

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 72 · function

```
TArray<FRichCurveEditInfo> FLinearColorRamp::GetCurves()
```

AST · строки 72–80

```
74 Объявляет — TArray<FRichCurveEditInfo> Curves;
75 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[0], UE::LinearColorMap::Private::RedCurveName))
76 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[1], UE::LinearColorMap::Private::GreenCurveName))
77 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[2], UE::LinearColorMap::Private::BlueCurveName))
78 Вызывает Curves.Add(FRichCurveEditInfo(&RichCurves[3], UE::LinearColorMap::Private::AlphaCurveName))
79 Возвращает Curves
```

<a id="sym-1324098"></a>

## FLinearColorRamp::ModifyOwner

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 82 · function

```
void FLinearColorRamp::ModifyOwner()
```

AST · строки 82–84

```
83 Пустое тело функции.
```

<a id="sym-1324099"></a>

## FLinearColorRamp::GetOwners

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 86 · function

```
TArray<const UObject * > FLinearColorRamp::GetOwners() const
```

AST · строки 86–90

```
88 Объявляет — static TArray<const UObject*> EmptyObjectArray;
89 Возвращает EmptyObjectArray
```

<a id="sym-1324100"></a>

## FLinearColorRamp::MakeTransactional

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 92 · function

```
void FLinearColorRamp::MakeTransactional()
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-1324101"></a>

## FLinearColorRamp::OnCurveChanged

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 96 · function

```
void FLinearColorRamp::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 96–107

```
98 Объявляет — TArray<FRichCurve*> ChangedCurves;
99 Перебор — for (const FRichCurveEditInfo& ChangedCurveEditInfo : ChangedCurveEditInfos)
101   Вызывает ChangedCurves.Add((FRichCurve*)ChangedCurveEditInfo.CurveToEdit)
103 Если (ChangedCurves.Num() > 0)
105   Вызывает OnColorCurveChangedDelegate.Broadcast(ChangedCurves)
```

<a id="sym-1324102"></a>

## FLinearColorRamp::IsLinearColorCurve

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 109 · function

```
bool FLinearColorRamp::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1324103"></a>

## FLinearColorRamp::GetLinearColorValue

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 114 · function

```
FLinearColor FLinearColorRamp::GetLinearColorValue(float InTime) const
```

AST · строки 114–121

```
116 Возвращает FLinearColor( RichCurves[0].Eval(InTime), RichCurves[1].Eval(InTime), RichCurves[2].Eval(InTime), RichCurves[3].Eval(InTime))
```

<a id="sym-1324104"></a>

## FLinearColorRamp::HasAnyAlphaKeys

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 123 · function

```
bool FLinearColorRamp::HasAnyAlphaKeys() const
```

AST · строки 123–126

```
125 Возвращает RichCurves[3].GetNumKeys() != 0
```

<a id="sym-1324105"></a>

## FLinearColorRamp::IsValidCurve

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 128 · function

```
bool FLinearColorRamp::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 128–134

```
130 Возвращает (CurveInfo.CurveToEdit == &RichCurves[0] || CurveInfo.CurveToEdit == &RichCurves[1] || CurveInfo.CurveToEdit == &RichCurves[2] || CurveInfo.CurveToEdit == &RichCurves[3])
```

<a id="sym-1324106"></a>

## FLinearColorRamp::GetCurveColor

Source/Runtime/Engine/Private/Curves/LinearColorRamp.cpp, строка 136 · function

```
FLinearColor FLinearColorRamp::GetCurveColor(FRichCurveEditInfo CurveInfo) const
```

AST · строки 136–151

```
138 Если (CurveInfo.CurveToEdit == &RichCurves[0])
140   Возвращает FLinearColor::Red
142 Иначе
142   Если (CurveInfo.CurveToEdit == &RichCurves[1])
144     Возвращает FLinearColor::Green
146   Иначе
146     Если (CurveInfo.CurveToEdit == &RichCurves[2])
148       Возвращает FLinearColor::Blue
150 Возвращает FLinearColor::White
```

<a id="sym-1324107"></a>

## FNameCurveKey::operator ==

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 11 · function

```
bool FNameCurveKey::operator ==(const FNameCurveKey & Curve) const
```

AST · строки 11–14

```
13 Возвращает ((Time == Curve.Time) && (Value == Curve.Value))
```

<a id="sym-1324108"></a>

## FNameCurveKey::operator !=

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 17 · function

```
bool FNameCurveKey::operator !=(const FNameCurveKey & Other) const
```

AST · строки 17–20

```
19 Возвращает !(*this == Other)
```

<a id="sym-1324109"></a>

## FNameCurveKey::Serialize

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 23 · function

```
bool FNameCurveKey::Serialize(FArchive & Ar)
```

AST · строки 23–27

```
25 Операция — Ar << Time << Value
26 Возвращает true
```

<a id="sym-1324110"></a>

## FNameCurve::AddKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 33 · function

```
FKeyHandle FNameCurve::AddKey(float InTime,const FName & InValue,FKeyHandle KeyHandle)
```

AST · строки 33–44

```
35 Объявляет — int32 Index = 0;
38 Цикл — for(; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
38   Операция — ;
39 Вызывает Keys.Insert(FNameCurveKey(InTime, InValue), Index)
41 Вызывает KeyHandlesToIndices.Add(KeyHandle, Index)
43 Возвращает GetKeyHandle(Index)
```

<a id="sym-1324111"></a>

## FNameCurve::DeleteKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 47 · function

```
void FNameCurve::DeleteKey(FKeyHandle KeyHandle)
```

AST · строки 47–54

```
50 Объявляет — int32 Index = GetIndex(KeyHandle);
51 Вызывает Keys.RemoveAt(Index)
53 Вызывает KeyHandlesToIndices.Remove(KeyHandle)
```

<a id="sym-1324112"></a>

## FNameCurve::FindKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 57 · function

```
FKeyHandle FNameCurve::FindKey(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 57–84

```
59 Объявляет — int32 Start = 0;
60 Объявляет — int32 End = Keys.Num()-1;
63 Цикл с условием — while (Start <= End)
65   Объявляет — int32 TestPos = Start + (End-Start) / 2;
66   Объявляет — float TestKeyTime = Keys[TestPos].Time;
68   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
70     Возвращает GetKeyHandle(TestPos)
73   Если (TestKeyTime < KeyTime)
75     Записывает в Start значение TestPos+1
77   Иначе
79     Записывает в End значение TestPos-1
83 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324113"></a>

## FNameCurve::GetKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 87 · function

```
FNameCurveKey & FNameCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 87–91

```
89 Вызывает EnsureAllIndicesHaveHandles()
90 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324114"></a>

## FNameCurve::GetKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 94 · function

```
FNameCurveKey FNameCurve::GetKey(FKeyHandle KeyHandle) const
```

AST · строки 94–98

```
96 Вызывает EnsureAllIndicesHaveHandles()
97 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324115"></a>

## FNameCurve::GetKeyTime

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 101 · function

```
float FNameCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 101–109

```
103 Если (!IsKeyHandleValid(KeyHandle))
105   Возвращает 0.f
108 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1324116"></a>

## FNameCurve::SetKeyTime

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 112 · function

```
void FNameCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 112–126

```
114 Если (IsKeyHandleValid(KeyHandle))
116   Объявляет — const FNameCurveKey OldKey = GetKey(KeyHandle);
118   Вызывает DeleteKey(KeyHandle)
119   Вызывает AddKey(NewTime, OldKey.Value, KeyHandle)
122   Объявляет — FNameCurveKey& NewKey = GetKey(KeyHandle);
123   Записывает в NewKey значение OldKey
124   Записывает в NewKey.Time значение NewTime
```

<a id="sym-1324117"></a>

## FNameCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Curves/NameCurve.cpp, строка 128 · function

```
FKeyHandle FNameCurve::UpdateOrAddKey(float InTime,const FName & InValue,float KeyTimeTolerance)
```

AST · строки 128–152

```
131 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
133   Объявляет — float KeyTime = Keys[KeyIndex].Time;
135   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
137     Записывает в Keys[KeyIndex].Value значение InValue
139     Возвращает GetKeyHandle(KeyIndex)
142   Если (KeyTime > InTime)
146     Выходит из ближайшего цикла или switch — break;
151 Возвращает AddKey(InTime, InValue)
```

<a id="sym-1324118"></a>

## FRealCurve::CycleTime

Source/Runtime/Engine/Private/Curves/RealCurve.cpp, строка 7 · function

```
void FRealCurve::CycleTime(float MinTime,float MaxTime,float & InTime,int & CycleCount)
```

AST · строки 7–34

```
9 Объявляет — float InitTime = InTime;
10 Объявляет — float Duration = MaxTime - MinTime;
12 Если (InTime > MaxTime)
14   Записывает в CycleCount значение FMath::FloorToInt((MaxTime - InTime) / Duration)
15   Записывает в InTime значение InTime + Duration * CycleCount
17 Иначе
17   Если (InTime < MinTime)
19     Записывает в CycleCount значение FMath::FloorToInt((InTime - MinTime) / Duration)
20     Записывает в InTime значение InTime - Duration * CycleCount
23 Если (InTime == MaxTime && InitTime < MinTime)
25   Записывает в InTime значение MinTime
28 Если (InTime == MinTime && InitTime > MaxTime)
30   Записывает в InTime значение MaxTime
33 Записывает в CycleCount значение FMath::Abs(CycleCount)
```

<a id="sym-1324119"></a>

## FRealCurve::FindKey

Source/Runtime/Engine/Private/Curves/RealCurve.cpp, строка 36 · function

```
FKeyHandle FRealCurve::FindKey(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 36–45

```
38 Объявляет — const int32 KeyIndex = GetKeyIndex(KeyTime, KeyTimeTolerance);
39 Если (KeyIndex >= 0)
41   Возвращает GetKeyHandle(KeyIndex)
44 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324120"></a>

## FRealCurve::KeyExistsAtTime

Source/Runtime/Engine/Private/Curves/RealCurve.cpp, строка 47 · function

```
bool FRealCurve::KeyExistsAtTime(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 47–50

```
49 Возвращает GetKeyIndex(KeyTime, KeyTimeTolerance) >= 0
```

<a id="sym-1324121"></a>

## SetModesFromLegacy

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 15 · function

```
void SetModesFromLegacy(FRichCurveKey & InKey,EInterpCurveMode InterpMode)
```

AST · строки 15–46

```
17 Записывает в InKey.InterpMode значение RCIM_Linear
18 Записывает в InKey.TangentWeightMode значение RCTWM_WeightedNone
19 Записывает в InKey.TangentMode значение RCTM_Auto
21 Если (InterpMode == CIM_Constant)
23   Записывает в InKey.InterpMode значение RCIM_Constant
25 Иначе
25   Если (InterpMode == CIM_Linear)
27     Записывает в InKey.InterpMode значение RCIM_Linear
29   Иначе
31     Записывает в InKey.InterpMode значение RCIM_Cubic
33     Если (InterpMode == CIM_CurveAuto || InterpMode == CIM_CurveAutoClamped)
35       Записывает в InKey.TangentMode значение RCTM_Auto
37     Иначе
37       Если (InterpMode == CIM_CurveBreak)
39         Записывает в InKey.TangentMode значение RCTM_Break
41       Иначе
41         Если (InterpMode == CIM_CurveUser)
43           Записывает в InKey.TangentMode значение RCTM_User
```

<a id="sym-1324122"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 49 · function

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<float> & InPoint)
```

AST · строки 49–61

```
51 Вызывает SetModesFromLegacy(*this, InPoint.InterpMode)
53 Записывает в Time значение InPoint.InVal
54 Записывает в Value значение InPoint.OutVal
56 Записывает в ArriveTangent значение InPoint.ArriveTangent
57 Записывает в ArriveTangentWeight значение 0.f
59 Записывает в LeaveTangent значение InPoint.LeaveTangent
60 Записывает в LeaveTangentWeight значение 0.f
```

<a id="sym-1324123"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 63 · function

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FVector2D> & InPoint,int32 ComponentIndex)
```

AST · строки 63–85

```
65 Вызывает SetModesFromLegacy(*this, InPoint.InterpMode)
67 Записывает в Time значение InPoint.InVal
69 Если (ComponentIndex == 0)
71   Записывает в Value значение InPoint.OutVal.X
72   Записывает в ArriveTangent значение InPoint.ArriveTangent.X
73   Записывает в LeaveTangent значение InPoint.LeaveTangent.X
75 Иначе
77   Записывает в Value значение InPoint.OutVal.Y
78   Записывает в ArriveTangent значение InPoint.ArriveTangent.Y
79   Записывает в LeaveTangent значение InPoint.LeaveTangent.Y
83 Записывает в ArriveTangentWeight значение 0.f
84 Записывает в LeaveTangentWeight значение 0.f
```

<a id="sym-1324124"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 87 · function

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FVector> & InPoint,int32 ComponentIndex)
```

AST · строки 87–114

```
89 Вызывает SetModesFromLegacy(*this, InPoint.InterpMode)
91 Записывает в Time значение InPoint.InVal
93 Если (ComponentIndex == 0)
95   Записывает в Value значение InPoint.OutVal.X
96   Записывает в ArriveTangent значение InPoint.ArriveTangent.X
97   Записывает в LeaveTangent значение InPoint.LeaveTangent.X
99 Иначе
99   Если (ComponentIndex == 1)
101     Записывает в Value значение InPoint.OutVal.Y
102     Записывает в ArriveTangent значение InPoint.ArriveTangent.Y
103     Записывает в LeaveTangent значение InPoint.LeaveTangent.Y
105   Иначе
107     Записывает в Value значение InPoint.OutVal.Z
108     Записывает в ArriveTangent значение InPoint.ArriveTangent.Z
109     Записывает в LeaveTangent значение InPoint.LeaveTangent.Z
112 Записывает в ArriveTangentWeight значение 0.f
113 Записывает в LeaveTangentWeight значение 0.f
```

<a id="sym-1324125"></a>

## FRichCurveKey::FRichCurveKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 116 · function

```
FRichCurveKey::FRichCurveKey(const FInterpCurvePoint<FTwoVectors> & InPoint,int32 ComponentIndex)
```

AST · строки 116–161

```
118 Вызывает SetModesFromLegacy(*this, InPoint.InterpMode)
120 Записывает в Time значение InPoint.InVal
122 Если (ComponentIndex == 0)
124   Записывает в Value значение InPoint.OutVal.v1.X
125   Записывает в ArriveTangent значение InPoint.ArriveTangent.v1.X
126   Записывает в LeaveTangent значение InPoint.LeaveTangent.v1.X
128 Иначе
128   Если (ComponentIndex == 1)
130     Записывает в Value значение InPoint.OutVal.v1.Y
131     Записывает в ArriveTangent значение InPoint.ArriveTangent.v1.Y
132     Записывает в LeaveTangent значение InPoint.LeaveTangent.v1.Y
134   Иначе
134     Если (ComponentIndex == 2)
136       Записывает в Value значение InPoint.OutVal.v1.Z
137       Записывает в ArriveTangent значение InPoint.ArriveTangent.v1.Z
138       Записывает в LeaveTangent значение InPoint.LeaveTangent.v1.Z
140     Иначе
140       Если (ComponentIndex == 3)
142         Записывает в Value значение InPoint.OutVal.v2.X
143         Записывает в ArriveTangent значение InPoint.ArriveTangent.v2.X
144         Записывает в LeaveTangent значение InPoint.LeaveTangent.v2.X
146       Иначе
146         Если (ComponentIndex == 4)
148           Записывает в Value значение InPoint.OutVal.v2.Y
149           Записывает в ArriveTangent значение InPoint.ArriveTangent.v2.Y
150           Записывает в LeaveTangent значение InPoint.LeaveTangent.v2.Y
152         Иначе
154           Записывает в Value значение InPoint.OutVal.v2.Z
155           Записывает в ArriveTangent значение InPoint.ArriveTangent.v2.Z
156           Записывает в LeaveTangent значение InPoint.LeaveTangent.v2.Z
159 Записывает в ArriveTangentWeight значение 0.f
160 Записывает в LeaveTangentWeight значение 0.f
```

<a id="sym-1324126"></a>

## FRichCurveKey::Serialize

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 163 · function

```
bool FRichCurveKey::Serialize(FArchive & Ar)
```

AST · строки 163–220

```
165 Если (Ar.UEVer() < VER_UE4_SERIALIZE_RICH_CURVE_KEY)
167   Возвращает false
170 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
174 Операция — Ar << InterpMode
175 Операция — Ar << TangentMode
176 Операция — Ar << TangentWeightMode
177 Операция — Ar << Time
178 Операция — Ar << Value
179 Операция — Ar << ArriveTangent
180 Операция — Ar << ArriveTangentWeight
181 Операция — Ar << LeaveTangent
182 Операция — Ar << LeaveTangentWeight
184 Если (Ar.IsLoading())
186   Если (TangentWeightMode != RCTWM_WeightedNone && TangentWeightMode != RCTWM_WeightedArrive && TangentWeightMode != RCTWM_WeightedLeave && TangentWeightMode != RCTWM_WeightedBoth)
191     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RichCurveKeyInvalidTangentMode)
193       Записывает в TangentWeightMode значение RCTWM_WeightedNone
196       Объявляет — const bool bHasArriveWeight = !FMath::IsNearlyZero(ArriveTangentWeight);
197       Объявляет — const bool bHasLeaveWeight = !FMath::IsNearlyZero(LeaveTangentWeight);
199       Если (bHasArriveWeight && bHasLeaveWeight)
201         Записывает в TangentWeightMode значение RCTWM_WeightedBoth
203       Иначе
203         Если (bHasArriveWeight)
205           Записывает в TangentWeightMode значение RCTWM_WeightedArrive
207         Иначе
207           Если (bHasLeaveWeight)
209             Записывает в TangentWeightMode значение RCTWM_WeightedLeave
212     Иначе
214       Вызывает ensureMsgf(false, TEXT("FRichCurveKey found with invalid TangentWeightMode value of %i"), static_cast<int32>(TangentWeightMode))
219 Возвращает true
```

<a id="sym-1324127"></a>

## FRichCurveKey::operator ==

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 222 · function

```
bool FRichCurveKey::operator ==(const FRichCurveKey & Curve) const
```

AST · строки 222–229

```
224 Возвращает (Time == Curve.Time) && (Value == Curve.Value) && (InterpMode == Curve.InterpMode) && (TangentMode == Curve.TangentMode) && (TangentWeightMode == Curve.TangentWeightMode) && ((InterpMode != RCIM_Cubic) || //also verify if it is cubic that tangents are the same ((ArriveTangent == Curve.ArriveTangent) && (LeaveTangent == Curve.LeaveTangent) ))
```

<a id="sym-1324128"></a>

## FRichCurveKey::operator !=

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 232 · function

```
bool FRichCurveKey::operator !=(const FRichCurveKey & Other) const
```

AST · строки 232–235

```
234 Возвращает !(*this == Other)
```

<a id="sym-1324129"></a>

## FRichCurve::GetCopyOfKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 240 · function

```
TArray<FRichCurveKey> FRichCurve::GetCopyOfKeys() const
```

AST · строки 240–243

```
242 Возвращает Keys
```

<a id="sym-1324130"></a>

## FRichCurve::GetConstRefOfKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 245 · function

```
const TArray<FRichCurveKey> & FRichCurve::GetConstRefOfKeys() const
```

Границы Ctags · строки 245–248

```
247 Возвращает Keys
```

<a id="sym-1324131"></a>

## FRichCurve::GetKeyIterator

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 251 · function

```
TArray<FRichCurveKey>::TConstIterator FRichCurve::GetKeyIterator() const
```

Возвращает результат Keys.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает Keys.CreateConstIterator()
```

<a id="sym-1324132"></a>

## FRichCurve::GetKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 257 · function

```
FRichCurveKey & FRichCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 257–261

```
259 Вызывает EnsureAllIndicesHaveHandles()
260 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324133"></a>

## FRichCurve::GetKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 264 · function

```
FRichCurveKey FRichCurve::GetKey(FKeyHandle KeyHandle) const
```

AST · строки 264–268

```
266 Вызывает EnsureAllIndicesHaveHandles()
267 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324134"></a>

## FRichCurve::GetKeyRef

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 270 · function

```
const FRichCurveKey & FRichCurve::GetKeyRef(FKeyHandle KeyHandle) const
```

Границы Ctags · строки 270–274

```
272 Вызывает EnsureAllIndicesHaveHandles()
273 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324135"></a>

## FRichCurve::GetFirstKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 276 · function

```
FRichCurveKey FRichCurve::GetFirstKey() const
```

AST · строки 276–280

```
278 Вызывает check(Keys.Num() > 0)
279 Возвращает Keys[0]
```

<a id="sym-1324136"></a>

## FRichCurve::GetLastKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 283 · function

```
FRichCurveKey FRichCurve::GetLastKey() const
```

AST · строки 283–287

```
285 Вызывает check(Keys.Num() > 0)
286 Возвращает Keys[Keys.Num()-1]
```

<a id="sym-1324137"></a>

## FRichCurve::GetFirstMatchingKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 290 · function

```
FRichCurveKey * FRichCurve::GetFirstMatchingKey(const TArray<FKeyHandle> & KeyHandles)
```

AST · строки 290–301

```
292 Перебор — for (const auto& KeyHandle : KeyHandles)
294   Если (IsKeyHandleValid(KeyHandle))
296     Возвращает &GetKey(KeyHandle)
300 Возвращает nullptr
```

<a id="sym-1324138"></a>

## FRichCurve::AddKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 303 · function

```
FKeyHandle FRichCurve::AddKey(const float InTime,const float InValue,const bool bUnwindRotation,FKeyHandle NewHandle)
```

AST · строки 303–339

```
305 Объявляет — int32 Index = 0;
306 Если (Keys.Num() == 0 || Keys.Last().Time < InTime)
308   Записывает в Index значение Keys.Num()
310 Иначе
312   Цикл — for (; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
312     Операция — ;
314 Вызывает Keys.Insert(FRichCurveKey(InTime, InValue), Index)
319 Если ( Index > 0 && bUnwindRotation )
321   Объявляет — const float OldValue = Keys[ Index - 1 ].Value;
322   Объявляет — float NewValue = Keys[ Index ].Value;
324   Цикл с условием — while( NewValue - OldValue > 180.0f )
326     Обновляет NewValue операцией -= с 360.0f
328   Цикл с условием — while( NewValue - OldValue < -180.0f )
330     Обновляет NewValue операцией += с 360.0f
333   Записывает в Keys[Index].Value значение NewValue
336 Вызывает KeyHandlesToIndices.Add(NewHandle, Index)
338 Возвращает NewHandle
```

<a id="sym-1324139"></a>

## FRichCurve::ReserveKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 342 · function

```
void FRichCurve::ReserveKeys(const int32 Number)
```

AST · строки 342–346

```
344 Вызывает Keys.Reserve(Number)
345 Вызывает KeyHandlesToIndices.Reserve(Number)
```

<a id="sym-1324140"></a>

## FRichCurve::SetKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 349 · function

```
void FRichCurve::SetKeys(const TArray<FRichCurveKey> & InKeys)
```

AST · строки 349–362

```
351 Вызывает Reset()
353 Вызывает Keys.SetNum(InKeys.Num())
354 Вызывает KeyHandlesToIndices.SetKeyHandles(InKeys.Num())
356 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
358   Записывает в Keys[Index] значение InKeys[Index]
361 Вызывает AutoSetTangents()
```

<a id="sym-1324141"></a>

## FRichCurve::DeleteKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 365 · function

```
void FRichCurve::DeleteKey(FKeyHandle InKeyHandle)
```

AST · строки 365–373

```
367 Объявляет — int32 Index = GetIndex(InKeyHandle);
369 Вызывает Keys.RemoveAt(Index)
370 Вызывает AutoSetTangents()
372 Вызывает KeyHandlesToIndices.Remove(InKeyHandle)
```

<a id="sym-1324142"></a>

## FRichCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 376 · function

```
FKeyHandle FRichCurve::UpdateOrAddKey(float InTime,float InValue,const bool bUnwindRotation,float KeyTimeTolerance)
```

AST · строки 376–400

```
379 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
381   Объявляет — float KeyTime = Keys[KeyIndex].Time;
383   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
385     Записывает в Keys[KeyIndex].Value значение InValue
387     Возвращает GetKeyHandle(KeyIndex)
390   Если (KeyTime > InTime)
394     Выходит из ближайшего цикла или switch — break;
399 Возвращает AddKey(InTime, InValue, bUnwindRotation)
```

<a id="sym-1324143"></a>

## FRichCurve::SetKeyTime

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 403 · function

```
void FRichCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 403–417

```
405 Если (IsKeyHandleValid(KeyHandle))
407   Объявляет — const FRichCurveKey OldKey = GetKey(KeyHandle);
409   Вызывает DeleteKey(KeyHandle)
410   Вызывает AddKey(NewTime, OldKey.Value, false, KeyHandle)
413   Объявляет — FRichCurveKey& NewKey = GetKey(KeyHandle);
414   Записывает в NewKey значение OldKey
415   Записывает в NewKey.Time значение NewTime
```

<a id="sym-1324144"></a>

## FRichCurve::GetKeyTime

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 420 · function

```
float FRichCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 420–428

```
422 Если (!IsKeyHandleValid(KeyHandle))
424   Возвращает 0.f
427 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1324145"></a>

## FRichCurve::GetKeyIndex

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 431 · function

```
int32 FRichCurve::GetKeyIndex(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 431–457

```
433 Объявляет — int32 Start = 0;
434 Объявляет — int32 End = Keys.Num() - 1;
437 Цикл с условием — while (Start <= End)
439   Объявляет — int32 TestPos = Start + (End - Start) / 2;
440   Объявляет — float TestKeyTime = Keys[TestPos].Time;
442   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
444     Возвращает TestPos
446   Иначе
446     Если (TestKeyTime < KeyTime)
448       Записывает в Start значение TestPos + 1
450     Иначе
452       Записывает в End значение TestPos - 1
456 Возвращает INDEX_NONE
```

<a id="sym-1324146"></a>

## FRichCurve::SetKeyValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 459 · function

```
void FRichCurve::SetKeyValue(FKeyHandle KeyHandle,float NewValue,bool bAutoSetTangents)
```

AST · строки 459–472

```
461 Если (!IsKeyHandleValid(KeyHandle))
463   Завершает вызов без значения
466 Записывает в GetKey(KeyHandle).Value значение NewValue
468 Если (bAutoSetTangents)
470   Вызывает AutoSetTangents()
```

<a id="sym-1324147"></a>

## FRichCurve::GetKeyValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 475 · function

```
float FRichCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

AST · строки 475–483

```
477 Если (!IsKeyHandleValid(KeyHandle))
479   Возвращает 0.f
482 Возвращает GetKey(KeyHandle).Value
```

<a id="sym-1324148"></a>

## FRichCurve::IsConstant

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 485 · function

```
bool FRichCurve::IsConstant(float Tolerance) const
```

AST · строки 485–502

```
487 Если (Keys.Num() <= 1)
489   Возвращает true
492 Объявляет — const FRichCurveKey& RefKey = Keys[0];
493 Перебор — for (const FRichCurveKey& Key : Keys)
495   Если (!FMath::IsNearlyEqual(Key.Value, RefKey.Value, Tolerance) || Key.InterpMode == ERichCurveInterpMode::RCIM_Cubic)
497     Возвращает false
501 Возвращает true
```

<a id="sym-1324149"></a>

## FRichCurve::GetKeyTimeValuePair

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 504 · function

```
TPair<float,float> FRichCurve::GetKeyTimeValuePair(FKeyHandle KeyHandle) const
```

AST · строки 504–513

```
506 Если (!IsKeyHandleValid(KeyHandle))
508   Возвращает TPair<float, float>(0.f, 0.f)
511 Объявляет — const FRichCurveKey& Key = GetKey(KeyHandle);
512 Возвращает TPair<float, float>(Key.Time, Key.Value)
```

<a id="sym-1324150"></a>

## FRichCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 515 · function

```
void FRichCurve::SetKeyInterpMode(FKeyHandle KeyHandle,ERichCurveInterpMode NewInterpMode)
```

Передаёт управление SetKeyInterpMode с аргументами KeyHandle, NewInterpMode, true. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает SetKeyInterpMode(KeyHandle, NewInterpMode, true)
```

<a id="sym-1324151"></a>

## FRichCurve::SetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 520 · function

```
void FRichCurve::SetKeyInterpMode(FKeyHandle KeyHandle,ERichCurveInterpMode NewInterpMode,bool bAutoSetTangents)
```

AST · строки 520–532

```
522 Если (!IsKeyHandleValid(KeyHandle))
524   Завершает вызов без значения
527 Записывает в GetKey(KeyHandle).InterpMode значение NewInterpMode
528 Если (bAutoSetTangents)
530   Вызывает AutoSetTangents()
```

<a id="sym-1324152"></a>

## FRichCurve::SetKeyTangentMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 535 · function

```
void FRichCurve::SetKeyTangentMode(FKeyHandle KeyHandle,ERichCurveTangentMode NewTangentMode,bool bAutoSetTangents)
```

AST · строки 535–547

```
537 Если (!IsKeyHandleValid(KeyHandle))
539   Завершает вызов без значения
542 Записывает в GetKey(KeyHandle).TangentMode значение NewTangentMode
543 Если (bAutoSetTangents)
545   Вызывает AutoSetTangents()
```

<a id="sym-1324153"></a>

## FRichCurve::SetKeyTangentWeightMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 550 · function

```
void FRichCurve::SetKeyTangentWeightMode(FKeyHandle KeyHandle,ERichCurveTangentWeightMode NewTangentWeightMode,bool bAutoSetTangents)
```

AST · строки 550–562

```
552 Если (!IsKeyHandleValid(KeyHandle))
554   Завершает вызов без значения
557 Записывает в GetKey(KeyHandle).TangentWeightMode значение NewTangentWeightMode
558 Если (bAutoSetTangents)
560   Вызывает AutoSetTangents()
```

<a id="sym-1324154"></a>

## FRichCurve::GetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 565 · function

```
ERichCurveInterpMode FRichCurve::GetKeyInterpMode(FKeyHandle KeyHandle) const
```

AST · строки 565–573

```
567 Если (!IsKeyHandleValid(KeyHandle))
569   Возвращает RCIM_Linear
572 Возвращает GetKey(KeyHandle).InterpMode
```

<a id="sym-1324155"></a>

## FRichCurve::GetKeyTangentMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 576 · function

```
ERichCurveTangentMode FRichCurve::GetKeyTangentMode(FKeyHandle KeyHandle) const
```

AST · строки 576–584

```
578 Если (!IsKeyHandleValid(KeyHandle))
580   Возвращает RCTM_Auto
583 Возвращает GetKey(KeyHandle).TangentMode
```

<a id="sym-1324156"></a>

## FRichCurve::GetTimeRange

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 587 · function

```
void FRichCurve::GetTimeRange(float & MinTime,float & MaxTime) const
```

AST · строки 587–599

```
589 Если (Keys.Num() == 0)
591   Записывает в MinTime значение 0.f
592   Записывает в MaxTime значение 0.f
594 Иначе
596   Записывает в MinTime значение Keys[0].Time
597   Записывает в MaxTime значение Keys[Keys.Num()-1].Time
```

<a id="sym-1324157"></a>

## FeaturePointMethod

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 605 · function

```
void FeaturePointMethod(T & Function,float StartTime,float EndTime,float StartValue,float Mu,int Depth,int MaxDepth,float & MaxV,float & MinVal)
```

AST · строки 605–640

```
607 Если (Depth >= MaxDepth)
609   Завершает вызов без значения
612 Объявляет — float PrevValue = StartValue;
613 Объявляет — float PrevTangent = StartValue - Function.Eval(StartTime-Mu);
614 Обновляет EndTime операцией += с Mu
618 Объявляет — const float RelativeEndTime = EndTime - StartTime;
619 Цикл — for (float f = Mu; f < RelativeEndTime; f += Mu)
621   Объявляет — const float CurrentTime = StartTime + f;
622   Объявляет — float Value = Function.Eval(CurrentTime);
624   Записывает в MaxV значение FMath::Max(Value, MaxV)
625   Записывает в MinVal значение FMath::Min(Value, MinVal)
627   Объявляет — float CurTangent = Value - PrevValue;
630   Если (FMath::Sign(CurTangent) != FMath::Sign(PrevTangent))
633     Объявляет — float FeaturePointTime = CurrentTime-Mu*2.0f;
634     Вызывает FeaturePointMethod(Function, FeaturePointTime, CurrentTime, Function.Eval(FeaturePointTime), Mu*0.4f,Depth+1, MaxDepth, MaxV, MinVal)
637   Записывает в PrevTangent значение CurTangent
638   Записывает в PrevValue значение Value
```

<a id="sym-1324158"></a>

## FRichCurve::GetValueRange

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 643 · function

```
void FRichCurve::GetValueRange(float & MinValue,float & MaxValue) const
```

AST · строки 643–670

```
645 Если (Keys.Num() == 0)
647   Записывает в MinValue значение MaxValue = 0.f
649 Иначе
651   Объявляет — int32 LastKeyIndex = Keys.Num()-1;
652   Записывает в MinValue значение MaxValue = Keys[0].Value
654   Цикл — for (int32 i = 0; i < Keys.Num(); i++)
656     Объявляет — const FRichCurveKey& Key = Keys[i];
658     Записывает в MinValue значение FMath::Min(MinValue, Key.Value)
659     Записывает в MaxValue значение FMath::Max(MaxValue, Key.Value)
661     Если (Key.InterpMode == RCIM_Cubic && i != LastKeyIndex)
663       Объявляет — const FRichCurveKey& NextKey = Keys[i+1];
664       Объявляет — float TimeStep = (NextKey.Time - Key.Time) * 0.2f;
666       Вызывает FeaturePointMethod(*this, Key.Time, NextKey.Time, Key.Value, TimeStep, 0, 3, MaxValue, MinValue)
```

<a id="sym-1324159"></a>

## FRichCurve::Reset

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 673 · function

```
void FRichCurve::Reset()
```

AST · строки 673–677

```
675 Вызывает Keys.Empty()
676 Вызывает KeyHandlesToIndices.Empty()
```

<a id="sym-1324160"></a>

## FRichCurve::AutoSetTangents

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 680 · function

```
void FRichCurve::AutoSetTangents(float Tension)
```

AST · строки 680–755

```
683 Цикл — for (int32 KeyIndex = 0; KeyIndex<Keys.Num(); KeyIndex++)
685   Объявляет — FRichCurveKey& Key = Keys[KeyIndex];
686   Объявляет — float ArriveTangent = Key.ArriveTangent;
687   Объявляет — float LeaveTangent = Key.LeaveTangent;
690   Объявляет — bool bNeedsComputeTangent = false;
691   Объявляет — const FRichCurveKey* PrevKey = &Key;
692   Объявляет — const FRichCurveKey* CurrentKey = &Key;
693   Объявляет — const FRichCurveKey* NextKey = &Key;
695   Если (KeyIndex == 0)
698     Если (KeyIndex < (Keys.Num() - 1) && Key.TangentMode == RCTM_Auto)
700       Записывает в LeaveTangent значение 0.0f
703   Иначе
705     Если (KeyIndex < Keys.Num() - 1)
707       Записывает в PrevKey значение &Keys[KeyIndex-1]
709       Если (Key.InterpMode == RCIM_Cubic && (Key.TangentMode == RCTM_Auto))
711         Записывает в NextKey значение &Keys[KeyIndex+1]
712         Записывает в bNeedsComputeTangent значение true
714       Иначе
714         Если ((PrevKey->InterpMode == RCIM_Constant) || (Key.InterpMode == RCIM_Constant))
716           Записывает в LeaveTangent значение 0.0f
718           Если (PrevKey->InterpMode != RCIM_Cubic)
720             Записывает в ArriveTangent значение 0.0f
725     Иначе
728       Если (Key.InterpMode == RCIM_Cubic && Key.TangentMode == RCTM_Auto)
730         Записывает в ArriveTangent значение 0.0f
735   Если (bNeedsComputeTangent)
737     Вызывает ComputeCurveTangent( PrevKey->Time, // Previous time PrevKey->Value, // Previous point CurrentKey->Time, // Current time CurrentKey->Value, // Current point NextKey->Time, // Next time NextKey->Value, // Next point Tension, // Tension false, // Want clamping? ArriveTangent)
749     Записывает в LeaveTangent значение ArriveTangent
752   Записывает в Key.ArriveTangent значение ArriveTangent
753   Записывает в Key.LeaveTangent значение LeaveTangent
```

<a id="sym-1324161"></a>

## FRichCurve::ReadjustTimeRange

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 758 · function

```
void FRichCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 758–875

```
761 Объявляет — float ModifiedDuration = OldEndTime - OldStartTime;
763 Если (bInsert)
765   Цикл — for(int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
767     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
768     Если (CurrentTime >= OldStartTime)
770       Обновляет CurrentTime операцией += с ModifiedDuration
774 Иначе
778   Объявляет — bool bAddNewKey = false;
779   Объявляет — float NewValue = 0.f;
780   Объявляет — TArray<int32> KeysToDelete;
782   Цикл — for(int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
784     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
792     Если ( CurrentTime >= OldStartTime && CurrentTime <= OldEndTime)
798       Записывает в bAddNewKey значение true
799       Если (OldStartTime != 0.f)
801         Записывает в NewValue значение Eval(OldStartTime)
803       Иначе
805         Записывает в NewValue значение Eval(OldEndTime)
808       Вызывает KeysToDelete.Add(KeyIndex)
810     Иначе
810       Если (CurrentTime > OldEndTime)
812         Обновляет CurrentTime операцией -= с ModifiedDuration
816   Если (bAddNewKey)
818     Цикл — for (int32 KeyIndex = KeysToDelete.Num()-1; KeyIndex >= 0; --KeyIndex)
820       Объявляет — const FKeyHandle KeyHandle = GetKeyHandle(KeysToDelete[KeyIndex]);
821       Если (IsKeyHandleValid(KeyHandle))
823         Вызывает DeleteKey(KeyHandle)
827     Вызывает UpdateOrAddKey(OldStartTime, NewValue)
831 Вызывает RemoveRedundantAutoTangentKeys(0.f)
834 Объявляет — float MinTime, MaxTime;
835 Вызывает GetTimeRange(MinTime, MaxTime)
837 Объявляет — bool bNeedToDeleteKey=false;
840 Если (MinTime < NewMinTimeRange)
842   Объявляет — float NewValue = Eval(NewMinTimeRange);
843   Вызывает UpdateOrAddKey(NewMinTimeRange, NewValue)
845   Записывает в bNeedToDeleteKey значение true
849 Если (MaxTime > NewMaxTimeRange)
851   Объявляет — float NewValue = Eval(NewMaxTimeRange);
852   Вызывает UpdateOrAddKey(NewMaxTimeRange, NewValue)
854   Записывает в bNeedToDeleteKey значение true
858 Если (bNeedToDeleteKey)
861   Вызывает EnsureAllIndicesHaveHandles()
862   Цикл — for (int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
864     Если (Keys[KeyIndex].Time < NewMinTimeRange || Keys[KeyIndex].Time > NewMaxTimeRange)
866       Объявляет — const FKeyHandle* KeyHandle = KeyHandlesToIndices.FindKey(KeyIndex);
867       Если (KeyHandle && IsKeyHandleValid(*KeyHandle))
869         Вызывает DeleteKey(*KeyHandle)
870         Операция — --KeyIndex
```

<a id="sym-1324162"></a>

## FRichCurve::BakeCurve

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 877 · function

```
void FRichCurve::BakeCurve(float SampleRate)
```

AST · строки 877–888

```
879 Если (Keys.Num() == 0)
881   Завершает вызов без значения
884 Объявляет — float FirstKeyTime = Keys[0].Time;
885 Объявляет — float LastKeyTime = Keys[Keys.Num()-1].Time;
887 Вызывает BakeCurve(SampleRate, FirstKeyTime, LastKeyTime)
```

<a id="sym-1324163"></a>

## FRichCurve::BakeCurve

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 890 · function

```
void FRichCurve::BakeCurve(float SampleRate,float FirstKeyTime,float LastKeyTime)
```

AST · строки 890–914

```
892 Если (Keys.Num() == 0)
894   Завершает вызов без значения
899 Объявляет — TArray<TPair<float, float> > BakedKeys;
900 Вызывает BakedKeys.Reserve(((LastKeyTime - FirstKeyTime) / SampleRate) - 1)
903 Цикл — for (float Time = FirstKeyTime + SampleRate; Time < LastKeyTime; )
905   Объявляет — const float Value = Eval(Time);
906   Вызывает BakedKeys.Add(TPair<float, float>(Time, Value))
907   Обновляет Time операцией += с SampleRate
910 Перебор — for (const TPair<float,float>& NewKey : BakedKeys)
912   Вызывает UpdateOrAddKey(NewKey.Key, NewKey.Value)
```

<a id="sym-1324164"></a>

## FRichCurve::RemoveRedundantAutoTangentKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 916 · function

```
void FRichCurve::RemoveRedundantAutoTangentKeys(float Tolerance)
```

AST · строки 916–919

```
918 Вызывает RemoveRedundantKeys(Tolerance, FFrameRate(0,0))
```

<a id="sym-1324165"></a>

## FRichCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 921 · function

```
void FRichCurve::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate)
```

AST · строки 921–929

```
923 Если (Keys.Num() < 3)
925   Завершает вызов без значения
928 Вызывает RemoveRedundantKeysInternal(Tolerance, 0, Keys.Num() - 1, SampleRate)
```

<a id="sym-1324166"></a>

## FRichCurve::RemoveRedundantAutoTangentKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 931 · function

```
void FRichCurve::RemoveRedundantAutoTangentKeys(float Tolerance,float FirstKeyTime,float LastKeyTime)
```

AST · строки 931–934

```
933 Вызывает RemoveRedundantKeys(Tolerance, FirstKeyTime, LastKeyTime, FFrameRate(0,0))
```

<a id="sym-1324167"></a>

## FRichCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 936 · function

```
void FRichCurve::RemoveRedundantKeys(float Tolerance,float FirstKeyTime,float LastKeyTime,FFrameRate SampleRate)
```

AST · строки 936–963

```
938 Если (FirstKeyTime >= LastKeyTime)
940   Завершает вызов без значения
942 Объявляет — int32 StartKey = -1;
943 Объявляет — int32 EndKey = -1;
944 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
946   Объявляет — const float CurrentKeyTime = Keys[KeyIndex].Time;
948   Если (CurrentKeyTime <= FirstKeyTime)
950     Записывает в StartKey значение KeyIndex
952   Если (CurrentKeyTime >= LastKeyTime)
954     Записывает в EndKey значение KeyIndex
955     Выходит из ближайшего цикла или switch — break;
959 Если ((StartKey != INDEX_NONE) && (EndKey != INDEX_NONE))
961   Вызывает RemoveRedundantKeysInternal(Tolerance, StartKey, EndKey, SampleRate)
```

<a id="sym-1324168"></a>

## FRichCurve::RemoveRedundantKeysInternal

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 966 · function

```
void FRichCurve::RemoveRedundantKeysInternal(float Tolerance,int32 InStartKeepKey,int32 InEndKeepKey,FFrameRate SampleRate)
```

AST · строки 966–1102

```
968 Если (Keys.Num() < 3)
970   Завершает вызов без значения
973 Объявляет — const int32 ActualStartKeepKey = FMath::Max(InStartKeepKey, 0);
974 Объявляет — const int32 ActualEndKeepKey = FMath::Min(InEndKeepKey, Keys.Num()-1);
976 Вызывает check(ActualStartKeepKey < ActualEndKeepKey)
977 Если ((ActualEndKeepKey - ActualStartKeepKey) < 2)
980   Завершает вызов без значения
984 Объявляет — TArray<FKeyHandle> AllHandlesByIndex;
985 Объявляет — TArray<FKeyHandle> KeepHandles;
988 Объявляет — const bool bHasKeyHandles = KeyHandlesToIndices.Num() != 0;
989 Если (bHasKeyHandles)
991   Вызывает check(KeyHandlesToIndices.Num() == Keys.Num())
992   Вызывает AllHandlesByIndex.AddZeroed(Keys.Num())
993   Вызывает KeepHandles.Reserve(Keys.Num())
995   Перебор — for (const TPair<FKeyHandle, int32>& HandleIndexPair : KeyHandlesToIndices.GetMap())
997     Записывает в AllHandlesByIndex[HandleIndexPair.Value] значение HandleIndexPair.Key
1002 Объявляет — TArray<FRichCurveKey> NewKeys;
1003 Вызывает NewKeys.Reserve(Keys.Num())
1006 Цикл — for(int32 StartKeepIndex = 0; StartKeepIndex <= ActualStartKeepKey; ++StartKeepIndex)
1008   Вызывает NewKeys.Add(Keys[StartKeepIndex])
1010   Если (bHasKeyHandles)
1012     Вызывает KeepHandles.Add(AllHandlesByIndex[StartKeepIndex])
1017 Объявляет — int32 MostRecentKeepKeyIndex = 0;
1019 Объявляет — const bool bTryRemoveUserTangentKeys = SampleRate.IsValid();
1020 Цикл — for (int32 TestIndex = ActualStartKeepKey+1; TestIndex < ActualEndKeepKey; ++TestIndex) //Loop within the bounds of the first and last key
1022   Объявляет — bool bKeepKey = false;
1024   Если (bTryRemoveUserTangentKeys)
1026     Объявляет — const FFrameTime KeyOneFrameTime = SampleRate.AsFrameTime(Keys[MostRecentKeepKeyIndex].Time);
1027     Объявляет — const FFrameTime KeyTwoFrameTime = SampleRate.AsFrameTime(Keys[TestIndex + 1].Time);
1029     Объявляет — FFrameTime SampleFrameTime = KeyOneFrameTime;
1030     Объявляет — const float ToRemoveKeyTime = Keys[TestIndex].Time;
1034     Цикл с условием — while (SampleFrameTime <= KeyTwoFrameTime)
1036       Объявляет — const float SampleSeconds = SampleRate.AsSeconds(SampleFrameTime);
1037       Объявляет — const float ValueWithoutKey = UE::Curves::EvalForTwoKeys(Keys[MostRecentKeepKeyIndex], Keys[TestIndex + 1], SampleSeconds);
1039       Объявляет — const FRichCurveKey& KeyOne = SampleSeconds <= ToRemoveKeyTime ? Keys[MostRecentKeepKeyIndex] : Keys[TestIndex];
1040       Объявляет — const FRichCurveKey& KeyTwo = SampleSeconds <= ToRemoveKeyTime ? Keys[TestIndex] : Keys[TestIndex + 1];
1041       Объявляет — const float ValueWithKey = UE::Curves::EvalForTwoKeys(KeyOne, KeyTwo, SampleSeconds);
1043       Если (FMath::Abs(ValueWithoutKey - ValueWithKey) > Tolerance)
1045         Записывает в bKeepKey значение true
1046         Выходит из ближайшего цикла или switch — break;
1050       Обновляет SampleFrameTime.FrameNumber операцией += с 1
1053   Иначе
1055     Объявляет — auto IsNonUserTangentKey = [](const FRichCurveKey& Key) { return Key.TangentMode != RCTM_User && Key.TangentMode != RCTM_Break; };
1060     Записывает в bKeepKey значение true
1061     Если (IsNonUserTangentKey(Keys[MostRecentKeepKeyIndex]) && IsNonUserTangentKey(Keys[TestIndex + 1]) && IsNonUserTangentKey(Keys[TestIndex]))
1063       Объявляет — const float KeyValue = Keys[TestIndex].Value;
1064       Объявляет — const float ValueWithoutKey = UE::Curves::EvalForTwoKeys(Keys[MostRecentKeepKeyIndex], Keys[TestIndex + 1], Keys[TestIndex].Time);
1066       Записывает в bKeepKey значение FMath::Abs(ValueWithoutKey - KeyValue) > Tolerance
1070   Если (bKeepKey)
1072     Записывает в MostRecentKeepKeyIndex значение TestIndex
1073     Вызывает NewKeys.Add(Keys[TestIndex])
1075     Если (bHasKeyHandles)
1077       Вызывает KeepHandles.Add(AllHandlesByIndex[TestIndex])
1083 Цикл — for (int32 EndKeepIndex = ActualEndKeepKey; EndKeepIndex < Keys.Num(); ++EndKeepIndex)
1085   Вызывает NewKeys.Add(Keys[EndKeepIndex])
1086   Если (bHasKeyHandles)
1088     Вызывает KeepHandles.Add(AllHandlesByIndex[EndKeepIndex])
1091 Записывает в Keys значение MoveTemp(NewKeys)
1094 Вызывает AutoSetTangents()
1096 Если (bHasKeyHandles)
1099   Вызывает check(Keys.Num() == KeepHandles.Num())
1100   Вызывает KeyHandlesToIndices.Initialize(KeepHandles)
```

<a id="sym-1324169"></a>

## FRichCurve::RemoveRedundantKeysInternal::__anondaa7f50a0102

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1056 · function

```
FRichCurve::RemoveRedundantKeysInternal::__anondaa7f50a0102(const FRichCurveKey& Key)
```

Лямбда AST · строки 1056–1058

```
1055 Захват лямбды — []
1057 Возвращает Key.TangentMode != RCTM_User && Key.TangentMode != RCTM_Break
```

<a id="sym-1324170"></a>

## FRichCurve::RemapTimeValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1104 · function

```
void FRichCurve::RemapTimeValue(float & InTime,float & CycleValueOffset) const
```

AST · строки 1104–1161

```
1106 Объявляет — const int32 NumKeys = Keys.Num();
1108 Если (NumKeys < 2)
1110   Завершает вызов без значения
1113 Если (InTime <= Keys[0].Time)
1115   Если (PreInfinityExtrap != RCCE_Linear && PreInfinityExtrap != RCCE_Constant)
1117     Объявляет — float MinTime = Keys[0].Time;
1118     Объявляет — float MaxTime = Keys[NumKeys - 1].Time;
1120     Объявляет — int CycleCount = 0;
1121     Вызывает CycleTime(MinTime, MaxTime, InTime, CycleCount)
1123     Если (PreInfinityExtrap == RCCE_CycleWithOffset)
1125       Объявляет — float DV = Keys[0].Value - Keys[NumKeys - 1].Value;
1126       Записывает в CycleValueOffset значение DV * CycleCount
1128     Иначе
1128       Если (PreInfinityExtrap == RCCE_Oscillate)
1130         Если (CycleCount % 2 == 1)
1132           Записывает в InTime значение MinTime + (MaxTime - InTime)
1137 Иначе
1137   Если (InTime >= Keys[NumKeys - 1].Time)
1139     Если (PostInfinityExtrap != RCCE_Linear && PostInfinityExtrap != RCCE_Constant)
1141       Объявляет — float MinTime = Keys[0].Time;
1142       Объявляет — float MaxTime = Keys[NumKeys - 1].Time;
1144       Объявляет — int CycleCount = 0;
1145       Вызывает CycleTime(MinTime, MaxTime, InTime, CycleCount)
1147       Если (PostInfinityExtrap == RCCE_CycleWithOffset)
1149         Объявляет — float DV = Keys[NumKeys - 1].Value - Keys[0].Value;
1150         Записывает в CycleValueOffset значение DV * CycleCount
1152       Иначе
1152         Если (PostInfinityExtrap == RCCE_Oscillate)
1154           Если (CycleCount % 2 == 1)
1156             Записывает в InTime значение MinTime + (MaxTime - InTime)
```

<a id="sym-1324171"></a>

## FRichCurve::Eval

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1163 · function

```
float FRichCurve::Eval(float InTime,float InDefaultValue) const
```

AST · строки 1163–1253

```
1166 Объявляет — float CycleValueOffset = 0;
1167 Вызывает RemapTimeValue(InTime, CycleValueOffset)
1169 Объявляет — const int32 NumKeys = Keys.Num();
1172 Объявляет — float InterpVal = DefaultValue == MAX_flt ? InDefaultValue : DefaultValue;
1174 Если (NumKeys == 0)
1178 Иначе
1178   Если (NumKeys < 2 || (InTime < Keys[0].Time))
1180     Если (PreInfinityExtrap == RCCE_Linear && NumKeys > 1)
1182       Объявляет — float DT = Keys[1].Time - Keys[0].Time;
1184       Если (FMath::IsNearlyZero(DT))
1186         Записывает в InterpVal значение Keys[0].Value
1188       Иначе
1190         Объявляет — float DV = Keys[1].Value - Keys[0].Value;
1191         Объявляет — float Slope = DV / DT;
1193         Записывает в InterpVal значение Slope * (InTime - Keys[0].Time) + Keys[0].Value
1196     Иначе
1199       Записывает в InterpVal значение Keys[0].Value
1202   Иначе
1202     Если (InTime <= Keys[NumKeys - 1].Time)
1205       Объявляет — int32 first = 1;
1206       Объявляет — int32 last = NumKeys - 1;
1207       Объявляет — int32 count = last - first;
1209       Цикл с условием — while (count > 0)
1211         Объявляет — const int32 step = count / 2;
1212         Объявляет — const int32 middle = first + step;
1214         Если (InTime >= Keys[middle].Time)
1216           Записывает в first значение middle + 1
1217           Обновляет count операцией -= с step + 1
1219         Иначе
1221           Записывает в count значение step
1225       Записывает в InterpVal значение UE::Curves::EvalForTwoKeys(Keys[first - 1], Keys[first], InTime)
1227     Иначе
1229       Если (PostInfinityExtrap == RCCE_Linear)
1231         Объявляет — float DT = Keys[NumKeys - 2].Time - Keys[NumKeys - 1].Time;
1233         Если (FMath::IsNearlyZero(DT))
1235           Записывает в InterpVal значение Keys[NumKeys - 1].Value
1237         Иначе
1239           Объявляет — float DV = Keys[NumKeys - 2].Value - Keys[NumKeys - 1].Value;
1240           Объявляет — float Slope = DV / DT;
1242           Записывает в InterpVal значение Slope * (InTime - Keys[NumKeys - 1].Time) + Keys[NumKeys - 1].Value
1245       Иначе
1248         Записывает в InterpVal значение Keys[NumKeys - 1].Value
1252 Возвращает InterpVal+CycleValueOffset
```

<a id="sym-1324172"></a>

## FRichCurve::operator ==

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1256 · function

```
bool FRichCurve::operator ==(const FRichCurve & Curve) const
```

AST · строки 1256–1277

```
1258 Если (Keys.Num() != Curve.Keys.Num())
1260   Возвращает false
1263 Цикл — for(int32 i = 0;i<Keys.Num();++i)
1265   Если (!(Keys[i] == Curve.Keys[i]))
1267     Возвращает false
1271 Если (PreInfinityExtrap != Curve.PreInfinityExtrap || PostInfinityExtrap != Curve.PostInfinityExtrap)
1273   Возвращает false
1276 Возвращает true
```

<a id="sym-1324173"></a>

## FindRichCurveCompressionFormat

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1279 · function

```
ERichCurveCompressionFormat FindRichCurveCompressionFormat(const FRichCurve & Curve)
```

AST · строки 1279–1330

```
1281 Если (Curve.Keys.Num() == 0)
1283   Возвращает RCCF_Empty
1286 Если (Curve.IsConstant())
1288   Возвращает RCCF_Constant
1291 Объявляет — const FRichCurveKey& RefKey = Curve.Keys[0];
1292 Объявляет — bool bIsMixed = false;
1293 Объявляет — bool bIsWeighted = false;
1294 Перебор — for (const FRichCurveKey& Key : Curve.Keys)
1296   Если (Key.InterpMode == RCIM_Cubic)
1298     Если (Key.TangentWeightMode != RCTWM_WeightedNone)
1300       Записывает в bIsWeighted значение true
1301       Выходит из ближайшего цикла или switch — break;
1304   Если (Key.InterpMode != RefKey.InterpMode)
1306     Записывает в bIsMixed значение true
1310 Если (bIsWeighted)
1312   Возвращает RCCF_Weighted
1314 Иначе
1314   Если (bIsMixed)
1316     Возвращает RCCF_Mixed
1318 Выбор ветви — switch (RefKey.InterpMode)
1320   Ветка RCIM_Constant
1321     Возвращает RCCF_Mixed
1322   Ветка RCIM_None
1323   Ветка default
1324     Возвращает RCCF_Constant
1325   Ветка RCIM_Linear
1326     Возвращает RCCF_Linear
1327   Ветка RCIM_Cubic
1328     Возвращает RCCF_Cubic
```

<a id="sym-1324174"></a>

## FindRichCurveKeyFormat

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1332 · function

```
ERichCurveKeyTimeCompressionFormat FindRichCurveKeyFormat(const FRichCurve & Curve,float ErrorThreshold,float SampleRate,ERichCurveCompressionFormat CompressionFormat)
```

AST · строки 1332–1475

```
1334 Объявляет — const int32 NumKeys = Curve.Keys.Num();
1335 Если (NumKeys == 0 || CompressionFormat == RCCF_Constant || CompressionFormat == RCCF_Empty || ErrorThreshold <= 0.0f || SampleRate <= 0.0f)
1337   Возвращает RCKTCF_float32
1340 Объявляет — auto EvalForTwoKeys = [](const FRichCurveKey& Key1, float KeyTime1, const FRichCurveKey& Key2, float KeyTime2, float InTime) { const float Diff = KeyTime2 - KeyTime1; if (Diff > 0.f && Key1.InterpMode != RCIM_Constant) { const float Alpha = (InTime - KeyTime1) / Diff; const float P0 = Key1.Value; const float P3 = Key2.Value; if (Key1.InterpMode == RCIM_Linear) { return FMath::Lerp(P0, P3, Alpha); } else if(UE::Curves::IsItNotWeighted(Key1,Key2)) { const float OneThird = 1.0f / 3.0f; const float P1 = P0 + (Key1.LeaveTangent * Diff * OneThird); const float P2 = P3 - (Key2.ArriveTangent * Diff * OneThird); return UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha); } else //it's weighted { return UE::Curves::WeightedEvalForTwoKeys( Key1.Value, KeyTime1, Key1.LeaveTangent, Key1.LeaveTangentWeight, Key1.TangentWeightMode, Key2.Value, KeyTime2, Key2.ArriveTangent, Key2.ArriveTangentWeight, Key2.TangentWeightMode, InTime); } } else { return Key1.Value; } };
1376 Объявляет — auto DecayTime = [](const FRichCurveKey& Key, float MinTime, float DeltaTime, float InvDeltaTime, float QuantizationScale, float InvQuantizationScale) { // 0.0f -> 0, 1.0f -> 255 for 8 bits const float NormalizedTime = FMath::Clamp((Key.Time - MinTime) * InvDeltaTime, 0.0f, 1.0f); const float QuantizedTime = FMath::RoundHalfFromZero(NormalizedTime * QuantizationScale); const float LossyNormalizedTime = QuantizedTime * InvQuantizationScale; return (LossyNormalizedTime * DeltaTime) + MinTime; };
1385 Объявляет — const float MinTime = Curve.Keys[0].Time;
1386 Объявляет — const float MaxTime = Curve.Keys.Last().Time;
1387 Объявляет — const float DeltaTime = MaxTime - MinTime;
1388 Объявляет — const float InvDeltaTime = 1.0f / DeltaTime;
1389 Объявляет — const float SampleRateIncrement = 1.0f / SampleRate;
1392 Объявляет — bool bFitsOn16Bits = true;
1394 Объявляет — int32 CurrentLossyKey = 0;
1395 Объявляет — int32 CurrentRefKey = 0;
1396 Объявляет — float CurrentTime = MinTime;
1397 Цикл с условием — while (CurrentTime <= MaxTime && bFitsOn16Bits)
1399   Если (CurrentTime > Curve.Keys[CurrentRefKey + 1].Time)
1401     Операция — CurrentRefKey++
1403     Если (CurrentRefKey >= NumKeys)
1405       Выходит из ближайшего цикла или switch — break;
1409   Объявляет — float LossyTime1_16;
1410   Объявляет — float LossyTime2_16 = DecayTime(Curve.Keys[CurrentLossyKey + 1], MinTime, DeltaTime, InvDeltaTime, 65535.0f, 1.0f / 65535.0f);
1411   Если (CurrentTime > LossyTime2_16)
1413     Операция — CurrentLossyKey++
1415     Если (CurrentLossyKey >= NumKeys)
1417       Выходит из ближайшего цикла или switch — break;
1420     Записывает в LossyTime1_16 значение LossyTime2_16
1421     Записывает в LossyTime2_16 значение DecayTime(Curve.Keys[CurrentLossyKey + 1], MinTime, DeltaTime, InvDeltaTime, 65535.0f, 1.0f / 65535.0f)
1423   Иначе
1425     Записывает в LossyTime1_16 значение DecayTime(Curve.Keys[CurrentLossyKey], MinTime, DeltaTime, InvDeltaTime, 65535.0f, 1.0f / 65535.0f)
1428   Объявляет — const float Result_16 = EvalForTwoKeys(Curve.Keys[CurrentLossyKey], LossyTime1_16, Curve.Keys[CurrentLossyKey + 1], LossyTime2_16, CurrentTime);
1429   Объявляет — const float Result_Ref = UE::Curves::EvalForTwoKeys(Curve.Keys[CurrentRefKey], Curve.Keys[CurrentRefKey + 1], CurrentTime);
1431   Объявляет — const float Error_16 = FMath::Abs(Result_Ref - Result_16);
1433   Обновляет bFitsOn16Bits операцией &= с Error_16 <= ErrorThreshold
1435   Обновляет CurrentTime операцией += с SampleRateIncrement
1453 Объявляет — int32 SizeInterpMode = 0;
1454 Если (CompressionFormat == RCCF_Mixed)
1456   Обновляет SizeInterpMode операцией += с NumKeys * sizeof(uint8)
1458 Иначе
1458   Если (CompressionFormat == RCCF_Weighted)
1460     Обновляет SizeInterpMode операцией += с NumKeys * 2 * sizeof(uint8)
1464 Объявляет — const int32 SizeUInt16 = Align(Align(SizeInterpMode, sizeof(uint16)) + (NumKeys * sizeof(uint16)), sizeof(float)) + (2 * sizeof(float));
1465 Объявляет — const int32 SizeFloat32 = Align(SizeInterpMode, sizeof(float)) + NumKeys * sizeof(float);
1467 Если (bFitsOn16Bits && SizeUInt16 < SizeFloat32)
1469   Возвращает RCKTCF_uint16
1471 Иначе
1473   Возвращает RCKTCF_float32
```

<a id="sym-1324175"></a>

## FindRichCurveKeyFormat::__anondaa7f50a0202

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1341 · function

```
FindRichCurveKeyFormat::__anondaa7f50a0202(const FRichCurveKey& Key1, float KeyTime1, const FRichCurveKey& Key2, float KeyTime2, float InTime)
```

Лямбда AST · строки 1341–1374

```
1340 Захват лямбды — []
1342 Объявляет — const float Diff = KeyTime2 - KeyTime1;
1344 Если (Diff > 0.f && Key1.InterpMode != RCIM_Constant)
1346   Объявляет — const float Alpha = (InTime - KeyTime1) / Diff;
1347   Объявляет — const float P0 = Key1.Value;
1348   Объявляет — const float P3 = Key2.Value;
1350   Если (Key1.InterpMode == RCIM_Linear)
1352     Возвращает FMath::Lerp(P0, P3, Alpha)
1354   Иначе
1354     Если (UE::Curves::IsItNotWeighted(Key1,Key2))
1356       Объявляет — const float OneThird = 1.0f / 3.0f;
1357       Объявляет — const float P1 = P0 + (Key1.LeaveTangent * Diff * OneThird);
1358       Объявляет — const float P2 = P3 - (Key2.ArriveTangent * Diff * OneThird);
1360       Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha)
1362     Иначе
1364       Возвращает UE::Curves::WeightedEvalForTwoKeys( Key1.Value, KeyTime1, Key1.LeaveTangent, Key1.LeaveTangentWeight, Key1.TangentWeightMode, Key2.Value, KeyTime2, Key2.ArriveTangent, Key2.ArriveTangentWeight, Key2.TangentWeightMode, InTime)
1370 Иначе
1372   Возвращает Key1.Value
```

<a id="sym-1324176"></a>

## FindRichCurveKeyFormat::__anondaa7f50a0302

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1377 · function

```
FindRichCurveKeyFormat::__anondaa7f50a0302(const FRichCurveKey& Key, float MinTime, float DeltaTime, float InvDeltaTime, float QuantizationScale, float InvQuantizationScale)
```

Лямбда AST · строки 1377–1383

```
1376 Захват лямбды — []
1379 Объявляет — const float NormalizedTime = FMath::Clamp((Key.Time - MinTime) * InvDeltaTime, 0.0f, 1.0f);
1380 Объявляет — const float QuantizedTime = FMath::RoundHalfFromZero(NormalizedTime * QuantizationScale);
1381 Объявляет — const float LossyNormalizedTime = QuantizedTime * InvQuantizationScale;
1382 Возвращает (LossyNormalizedTime * DeltaTime) + MinTime
```

<a id="sym-1324177"></a>

## FRichCurve::CompressCurve

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1477 · function

```
void FRichCurve::CompressCurve(FCompressedRichCurve & OutCurve,float ErrorThreshold,float SampleRate) const
```

AST с фрагментами · строки 1477–1682

```
1479 Объявляет — const ERichCurveCompressionFormat CompressionFormat = FindRichCurveCompressionFormat(*this);
1480 Записывает в OutCurve.CompressionFormat значение CompressionFormat
1482 Объявляет — const ERichCurveKeyTimeCompressionFormat KeyFormat = FindRichCurveKeyFormat(*this, ErrorThreshold, SampleRate, CompressionFormat);
1483 Записывает в OutCurve.KeyTimeCompressionFormat значение KeyFormat
1485 Записывает в OutCurve.PreInfinityExtrap значение PreInfinityExtrap
1486 Записывает в OutCurve.PostInfinityExtrap значение PostInfinityExtrap
1488 Если (CompressionFormat == RCCF_Empty)
1490   Записывает в OutCurve.ConstantValueNumKeys.ConstantValue значение DefaultValue
1491   Вызывает OutCurve.CompressedKeys.Empty()
1493 Иначе
1493   Если (CompressionFormat == RCCF_Constant)
1495     Записывает в OutCurve.ConstantValueNumKeys.ConstantValue значение Keys[0].Value
1496     Вызывает OutCurve.CompressedKeys.Empty()
1498   Иначе
1500     Объявляет — int32 PackedDataSize = 0;
1506     Если (CompressionFormat == RCCF_Mixed)
1508       Обновляет PackedDataSize операцией += с Keys.Num() * sizeof(uint8)
1510     Иначе
1510       Если (CompressionFormat == RCCF_Weighted)
1513         Обновляет PackedDataSize операцией += с Keys.Num() * 2 * sizeof(uint8)
1516     Если (KeyFormat == RCKTCF_uint16)
1518       Записывает в PackedDataSize значение Align(PackedDataSize, sizeof(uint16))
1519       Обновляет PackedDataSize операцией += с Keys.Num() * sizeof(uint16)
1520       Записывает в PackedDataSize значение Align(PackedDataSize, sizeof(float))
1521       Обновляет PackedDataSize операцией += с 2 * sizeof(float)
1523     Иначе
1525       Вызывает check(KeyFormat == RCKTCF_float32)
1526       Записывает в PackedDataSize значение Align(PackedDataSize, sizeof(float))
1527       Обновляет PackedDataSize операцией += с Keys.Num() * sizeof(float)
1530     Обновляет PackedDataSize операцией += с Keys.Num() * sizeof(float)
1533     Если (CompressionFormat == RCCF_Cubic)
1535       Обновляет PackedDataSize операцией += с Keys.Num() * 2 * sizeof(float)
1537     Иначе
1537       Если (CompressionFormat == RCCF_Mixed)
1539         Ветка препроцессора — #if MIXEDKEY_STRIPS_TANGENTS
1540           Перебор — for (const FRichCurveKey& Key : Keys)
1542             Если (Key.InterpMode == RCIM_Cubic)
1544               Обновляет PackedDataSize операцией += с 2 * sizeof(float)
1547           Ветка препроцессора — #else
1548             Обновляет PackedDataSize операцией += с Keys.Num() * 2 * sizeof(float)
1551       Иначе
1551         Если (CompressionFormat == RCCF_Weighted)
1554           Обновляет PackedDataSize операцией += с Keys.Num() * 4 * sizeof(float)
1557     Вызывает OutCurve.CompressedKeys.Empty(PackedDataSize)
1562     Вызывает OutCurve.CompressedKeys.AddZeroed(PackedDataSize)
1564     Объявляет — int32 WriteOffset = 0;
1565     Объявляет — uint8* BasePtr = OutCurve.CompressedKeys.GetData();
1567     Записывает в OutCurve.ConstantValueNumKeys.NumKeys значение Keys.Num()
1570     Если (CompressionFormat == RCCF_Mixed)
1572       Объявляет — uint8* InterpModes = BasePtr + WriteOffset;
1573       Обновляет WriteOffset операцией += с Keys.Num() * sizeof(uint8)
1575       Перебор — for (const FRichCurveKey& Key : Keys)
1577         Если (Key.InterpMode == RCIM_Linear)
1579           Записывает в *InterpModes++ значение (uint8)RCCF_Linear
1581         Иначе
1581           Если (Key.InterpMode == RCIM_Cubic)
1583             Записывает в *InterpModes++ значение (uint8)RCCF_Cubic
1585           Иначе
1587             Записывает в *InterpModes++ значение (uint8)RCCF_Constant
1591     Иначе
1591       Если (CompressionFormat == RCCF_Weighted)
1593         Объявляет — uint8* InterpModes = BasePtr + WriteOffset;
1594         Обновляет WriteOffset операцией += с Keys.Num() * 2 * sizeof(uint8)
1596         Перебор — for (const FRichCurveKey& Key : Keys)
1598           Если (Key.InterpMode == RCIM_Linear)
1600             Записывает в *InterpModes++ значение (uint8)RCCF_Linear
1602           Иначе
1602             Если (Key.InterpMode == RCIM_Cubic)
1604               Записывает в *InterpModes++ значение (uint8)RCCF_Cubic
1606             Иначе
1608               Записывает в *InterpModes++ значение (uint8)RCCF_Constant
1611           Записывает в *InterpModes++ значение (uint8)Key.TangentWeightMode
1617     Если (KeyFormat == RCKTCF_uint16)
1619       Объявляет — const float MinTime = Keys[0].Time;
1620       Объявляет — const float MaxTime = Keys.Last().Time;
1621       Объявляет — const float DeltaTime = MaxTime - MinTime;
1622       Объявляет — const float InvDeltaTime = 1.0f / DeltaTime;
1624       Объявляет — const int32 KeySize = sizeof(uint16);
1626       Записывает в WriteOffset значение Align(WriteOffset, sizeof(uint16))
1628       Объявляет — uint8* KeyTimes8 = BasePtr + WriteOffset;
1629       Объявляет — uint16* KeyTimes16 = reinterpret_cast<uint16*>(KeyTimes8);
1630       Обновляет WriteOffset операцией += с Keys.Num() * KeySize
1632       Перебор — for (const FRichCurveKey& Key : Keys)
1634         Объявляет — const float NormalizedTime = FMath::Clamp((Key.Time - MinTime) * InvDeltaTime, 0.0f, 1.0f);
1635         Объявляет — const uint16 QuantizedTime = (uint16)FMath::RoundHalfFromZero(NormalizedTime * 65535.0f);
1636         Записывает в *KeyTimes16++ значение QuantizedTime
1639       Записывает в WriteOffset значение Align(WriteOffset, sizeof(float))
1640       Объявляет — float* RangeData = reinterpret_cast<float*>(BasePtr + WriteOffset);
1641       Обновляет WriteOffset операцией += с 2 * sizeof(float)
1643       Записывает в RangeData[0] значение MinTime
1644       Записывает в RangeData[1] значение DeltaTime
1646     Иначе
1648       Записывает в WriteOffset значение Align(WriteOffset, sizeof(float))
1649       Объявляет — float* KeyTimes = reinterpret_cast<float*>(BasePtr + WriteOffset);
1650       Обновляет WriteOffset операцией += с Keys.Num() * sizeof(float)
1652       Перебор — for (const FRichCurveKey& Key : Keys)
1654         Записывает в *KeyTimes++ значение Key.Time
1659     Объявляет — float* KeyData = reinterpret_cast<float*>(BasePtr + WriteOffset);
1660     Перебор — for (const FRichCurveKey& Key : Keys)
1662       Записывает в *KeyData++ значение Key.Value
1664       Ветка препроцессора — #if MIXEDKEY_STRIPS_TANGENTS
1665         Если (Key.InterpMode == RCIM_Cubic)
1667           Если (CompressionFormat == RCCF_Mixed || Key.InterpMode == RCIM_Cubic || CompressionFormat == RCCF_Weighted)
1667             Операция — 
1670       Вызывает check(CompressionFormat == RCCF_Cubic || CompressionFormat == RCCF_Mixed|| CompressionFormat == RCCF_Weighted)
1671       Записывает в *KeyData++ значение Key.ArriveTangent
1672       Записывает в *KeyData++ значение Key.LeaveTangent
1674       Если (CompressionFormat == RCCF_Weighted)
1676         Записывает в *KeyData++ значение Key.ArriveTangentWeight
1677         Записывает в *KeyData++ значение Key.LeaveTangentWeight
1680     Вызывает check(((uint8*)KeyData - BasePtr) == PackedDataSize)
```

<a id="sym-1324178"></a>

## FRichCurve::ConvertToChaosCurve

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1684 · function

```
void FRichCurve::ConvertToChaosCurve(Chaos::FLinearCurve & OutCurve) const
```

AST · строки 1684–1692

```
1686 Вызывает OutCurve.Keys.Reset()
1688 Перебор — for (const FRichCurveKey& Key: Keys)
1690   Вызывает OutCurve.Keys.Add({ Key.Time, Key.Value })
```

<a id="sym-1324179"></a>

## Quantized16BitKeyTimeAdapter::Quantized16BitKeyTimeAdapter

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1707 · function

```
Quantized16BitKeyTimeAdapter::Quantized16BitKeyTimeAdapter(const uint8 * BasePtr,int32 KeyTimesOffset,int32 NumKeys)
```

AST · строки 1707–1716

```
1709 Объявляет — const int32 RangeDataOffset = Align(KeyTimesOffset + (NumKeys * sizeof(uint16)), sizeof(float));
1710 Записывает в KeyDataOffset значение RangeDataOffset + RangeDataSize
1711 Объявляет — const float* RangeData = reinterpret_cast<const float*>(BasePtr + RangeDataOffset);
1713 Записывает в KeyTimes значение reinterpret_cast<const uint16*>(BasePtr + KeyTimesOffset)
1714 Записывает в MinTime значение RangeData[0]
1715 Записывает в DeltaTime значение RangeData[1]
```

<a id="sym-1324180"></a>

## Quantized16BitKeyTimeAdapter::GetTime

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1718 · function

```
float Quantized16BitKeyTimeAdapter::GetTime(int32 KeyIndex) const
```

AST · строки 1718–1722

```
1720 Объявляет — const float KeyNormalizedTime = KeyTimes[KeyIndex] * QuantizationScale;
1721 Возвращает (KeyNormalizedTime * DeltaTime) + MinTime
```

<a id="sym-1324181"></a>

## Float32BitKeyTimeAdapter::Float32BitKeyTimeAdapter

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1735 · function

```
Float32BitKeyTimeAdapter::Float32BitKeyTimeAdapter(const uint8 * BasePtr,int32 KeyTimesOffset,int32 NumKeys)
```

AST · строки 1735–1739

```
1737 Записывает в KeyTimes значение reinterpret_cast<const float*>(BasePtr + KeyTimesOffset)
1738 Записывает в KeyDataOffset значение Align(KeyTimesOffset + (NumKeys * sizeof(float)), sizeof(float))
```

<a id="sym-1324182"></a>

## Float32BitKeyTimeAdapter::GetTime

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1741 · function

```
float Float32BitKeyTimeAdapter::GetTime(int32 KeyIndex) const
```

Возвращает результат индексирования KeyTimes значением KeyIndex. Проверка допустимости индекса внутри оператора [] зависит от типа KeyTimes.

AST · строки 1741–1744

```
1743 Возвращает KeyTimes[KeyIndex]
```

<a id="sym-1324183"></a>

## UniformKeyDataAdapter::UniformKeyDataAdapter

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1756 · function

```
UniformKeyDataAdapter::UniformKeyDataAdapter(const uint8 * BasePtr,const KeyTimeAdapterType & KeyTimeAdapter)
```

AST · строки 1756–1758

```
1757 Инициализирует — : KeyData(reinterpret_cast<const float*>(BasePtr + KeyTimeAdapter.KeyDataOffset))
1758 Пустое тело функции.
```

<a id="sym-1324184"></a>

## UniformKeyDataAdapter::GetKeyDataHandle

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1760 · function

```
KeyDataHandle UniformKeyDataAdapter::GetKeyDataHandle(int32 KeyIndexToQuery) const
```

AST · строки 1760–1763

```
1762 Возвращает Format == RCCF_Cubic ? (KeyIndexToQuery * 3) : KeyIndexToQuery
```

<a id="sym-1324185"></a>

## UniformKeyDataAdapter::GetKeyValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1765 · function

```
float UniformKeyDataAdapter::GetKeyValue(KeyDataHandle Handle) const
```

Возвращает результат индексирования KeyData значением Handle. Проверка допустимости индекса внутри оператора [] зависит от типа KeyData.

AST · строки 1765–1768

```
1767 Возвращает KeyData[Handle]
```

<a id="sym-1324186"></a>

## UniformKeyDataAdapter::GetKeyArriveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1770 · function

```
float UniformKeyDataAdapter::GetKeyArriveTangent(KeyDataHandle Handle) const
```

AST · строки 1770–1773

```
1772 Возвращает KeyData[Handle + 1]
```

<a id="sym-1324187"></a>

## UniformKeyDataAdapter::GetKeyLeaveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1775 · function

```
float UniformKeyDataAdapter::GetKeyLeaveTangent(KeyDataHandle Handle) const
```

AST · строки 1775–1778

```
1777 Возвращает KeyData[Handle + 2]
```

<a id="sym-1324188"></a>

## UniformKeyDataAdapter::GetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1780 · function

```
ERichCurveCompressionFormat UniformKeyDataAdapter::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 1780–1783

```
1782 Возвращает Format
```

<a id="sym-1324189"></a>

## UniformKeyDataAdapter::GetKeyTangentWeightMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1785 · function

```
ERichCurveTangentWeightMode UniformKeyDataAdapter::GetKeyTangentWeightMode(int32 KeyIndex) const
```

AST · строки 1785–1788

```
1787 Возвращает RCTWM_WeightedNone
```

<a id="sym-1324190"></a>

## UniformKeyDataAdapter::GetKeyArriveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1790 · function

```
float UniformKeyDataAdapter::GetKeyArriveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1790–1793

```
1792 Возвращает 0.0f
```

<a id="sym-1324191"></a>

## UniformKeyDataAdapter::GetKeyLeaveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1795 · function

```
float UniformKeyDataAdapter::GetKeyLeaveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1795–1798

```
1797 Возвращает 0.0f
```

<a id="sym-1324192"></a>

## MixedKeyDataAdapter::MixedKeyDataAdapter

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1808 · function

```
MixedKeyDataAdapter::MixedKeyDataAdapter(const uint8 * BasePtr,int32 InterpModesOffset,const KeyTimeAdapterType & KeyTimeAdapter)
```

AST · строки 1808–1812

```
1810 Записывает в InterpModes значение BasePtr + InterpModesOffset
1811 Записывает в KeyData значение reinterpret_cast<const float*>(BasePtr + KeyTimeAdapter.KeyDataOffset)
```

<a id="sym-1324193"></a>

## MixedKeyDataAdapter::GetKeyDataHandle

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1814 · function

```
KeyDataHandle MixedKeyDataAdapter::GetKeyDataHandle(int32 KeyIndexToQuery) const
```

AST · строки 1814–1827

```
1816 Ветка препроцессора — #if MIXEDKEY_STRIPS_TANGENTS
1817   Объявляет — int32 Offset = 0;
1818   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeyIndexToQuery; ++KeyIndex)
1820     Обновляет Offset операцией += с InterpModes[KeyIndex] == RCCF_Cubic ? 3 : 1
1823   Возвращает Offset
1824   Ветка препроцессора — #else
1825     Возвращает KeyIndexToQuery * 3
```

<a id="sym-1324194"></a>

## MixedKeyDataAdapter::GetKeyValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1829 · function

```
float MixedKeyDataAdapter::GetKeyValue(KeyDataHandle Handle) const
```

Возвращает результат индексирования KeyData значением Handle. Проверка допустимости индекса внутри оператора [] зависит от типа KeyData.

AST · строки 1829–1832

```
1831 Возвращает KeyData[Handle]
```

<a id="sym-1324195"></a>

## MixedKeyDataAdapter::GetKeyArriveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1834 · function

```
float MixedKeyDataAdapter::GetKeyArriveTangent(KeyDataHandle Handle) const
```

AST · строки 1834–1837

```
1836 Возвращает KeyData[Handle + 1]
```

<a id="sym-1324196"></a>

## MixedKeyDataAdapter::GetKeyLeaveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1839 · function

```
float MixedKeyDataAdapter::GetKeyLeaveTangent(KeyDataHandle Handle) const
```

AST · строки 1839–1842

```
1841 Возвращает KeyData[Handle + 2]
```

<a id="sym-1324197"></a>

## MixedKeyDataAdapter::GetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1844 · function

```
ERichCurveCompressionFormat MixedKeyDataAdapter::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 1844–1847

```
1846 Возвращает (ERichCurveCompressionFormat)InterpModes[KeyIndex]
```

<a id="sym-1324198"></a>

## MixedKeyDataAdapter::GetKeyTangentWeightMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1849 · function

```
ERichCurveTangentWeightMode MixedKeyDataAdapter::GetKeyTangentWeightMode(int32 KeyIndex) const
```

AST · строки 1849–1852

```
1851 Возвращает RCTWM_WeightedNone
```

<a id="sym-1324199"></a>

## MixedKeyDataAdapter::GetKeyArriveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1854 · function

```
float MixedKeyDataAdapter::GetKeyArriveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1854–1857

```
1856 Возвращает 0.0f
```

<a id="sym-1324200"></a>

## MixedKeyDataAdapter::GetKeyLeaveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1859 · function

```
float MixedKeyDataAdapter::GetKeyLeaveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1859–1862

```
1861 Возвращает 0.0f
```

<a id="sym-1324201"></a>

## WeightedKeyDataAdapter::WeightedKeyDataAdapter

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1872 · function

```
WeightedKeyDataAdapter::WeightedKeyDataAdapter(const uint8 * BasePtr,int32 InterpModesOffset,const KeyTimeAdapterType & KeyTimeAdapter)
```

AST · строки 1872–1876

```
1874 Записывает в InterpModes значение BasePtr + InterpModesOffset
1875 Записывает в KeyData значение reinterpret_cast<const float*>(BasePtr + KeyTimeAdapter.KeyDataOffset)
```

<a id="sym-1324202"></a>

## WeightedKeyDataAdapter::GetKeyDataHandle

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1878 · function

```
KeyDataHandle WeightedKeyDataAdapter::GetKeyDataHandle(int32 KeyIndexToQuery) const
```

AST · строки 1878–1881

```
1880 Возвращает KeyIndexToQuery * 5
```

<a id="sym-1324203"></a>

## WeightedKeyDataAdapter::GetKeyValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1883 · function

```
float WeightedKeyDataAdapter::GetKeyValue(KeyDataHandle Handle) const
```

Возвращает результат индексирования KeyData значением Handle. Проверка допустимости индекса внутри оператора [] зависит от типа KeyData.

AST · строки 1883–1886

```
1885 Возвращает KeyData[Handle]
```

<a id="sym-1324204"></a>

## WeightedKeyDataAdapter::GetKeyArriveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1888 · function

```
float WeightedKeyDataAdapter::GetKeyArriveTangent(KeyDataHandle Handle) const
```

AST · строки 1888–1891

```
1890 Возвращает KeyData[Handle + 1]
```

<a id="sym-1324205"></a>

## WeightedKeyDataAdapter::GetKeyLeaveTangent

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1893 · function

```
float WeightedKeyDataAdapter::GetKeyLeaveTangent(KeyDataHandle Handle) const
```

AST · строки 1893–1896

```
1895 Возвращает KeyData[Handle + 2]
```

<a id="sym-1324206"></a>

## WeightedKeyDataAdapter::GetKeyArriveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1898 · function

```
float WeightedKeyDataAdapter::GetKeyArriveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1898–1901

```
1900 Возвращает KeyData[Handle + 3]
```

<a id="sym-1324207"></a>

## WeightedKeyDataAdapter::GetKeyLeaveTangentWeight

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1903 · function

```
float WeightedKeyDataAdapter::GetKeyLeaveTangentWeight(KeyDataHandle Handle) const
```

AST · строки 1903–1906

```
1905 Возвращает KeyData[Handle + 4]
```

<a id="sym-1324208"></a>

## WeightedKeyDataAdapter::GetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1908 · function

```
ERichCurveCompressionFormat WeightedKeyDataAdapter::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 1908–1911

```
1910 Возвращает (ERichCurveCompressionFormat)InterpModes[(KeyIndex * 2)]
```

<a id="sym-1324209"></a>

## WeightedKeyDataAdapter::GetKeyTangentWeightMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1913 · function

```
ERichCurveTangentWeightMode WeightedKeyDataAdapter::GetKeyTangentWeightMode(int32 KeyIndex) const
```

AST · строки 1913–1916

```
1915 Возвращает (ERichCurveTangentWeightMode)InterpModes[(KeyIndex * 2)+1]
```

<a id="sym-1324210"></a>

## CycleTime

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1920 · function

```
void CycleTime(float MinTime,float MaxTime,float & InTime,int & CycleCount)
```

AST · строки 1920–1947

```
1922 Объявляет — float InitTime = InTime;
1923 Объявляет — float Duration = MaxTime - MinTime;
1925 Если (InTime > MaxTime)
1927   Записывает в CycleCount значение FMath::FloorToInt((MaxTime-InTime)/Duration)
1928   Записывает в InTime значение InTime + Duration*CycleCount
1930 Иначе
1930   Если (InTime < MinTime)
1932     Записывает в CycleCount значение FMath::FloorToInt((InTime-MinTime)/Duration)
1933     Записывает в InTime значение InTime - Duration*CycleCount
1936 Если (InTime == MaxTime && InitTime < MinTime)
1938   Записывает в InTime значение MinTime
1941 Если (InTime == MinTime && InitTime > MaxTime)
1943   Записывает в InTime значение MaxTime
1946 Записывает в CycleCount значение FMath::Abs(CycleCount)
```

<a id="sym-1324211"></a>

## RemapTimeValue

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1950 · function

```
float RemapTimeValue(float InTime,const KeyTimeAdapterType & KeyTimeAdapter,const KeyDataAdapterType & KeyDataAdapter,int32 NumKeys,ERichCurveExtrapolation InfinityExtrap,int32 KeyIndex0,int32 KeyIndex1,float & CycleValueOffset)
```

AST · строки 1950–1979

```
1954 Объявляет — const float MinTime = KeyTimeAdapter.GetTime(0);
1955 Объявляет — const float MaxTime = KeyTimeAdapter.GetTime(NumKeys - 1);
1957 Объявляет — int CycleCount = 0;
1958 Вызывает CycleTime(MinTime, MaxTime, InTime, CycleCount)
1960 Если (InfinityExtrap == RCCE_CycleWithOffset)
1962   Объявляет — const KeyDataHandle ValueHandle0 = KeyDataAdapter.GetKeyDataHandle(KeyIndex0);
1963   Объявляет — const float KeyValue0 = KeyDataAdapter.GetKeyValue(ValueHandle0);
1964   Объявляет — const KeyDataHandle ValueHandle1 = KeyDataAdapter.GetKeyDataHandle(KeyIndex1);
1965   Объявляет — const float KeyValue1 = KeyDataAdapter.GetKeyValue(ValueHandle1);
1967   Объявляет — const float DV = KeyValue0 - KeyValue1;
1968   Записывает в CycleValueOffset значение DV * CycleCount
1970 Иначе
1970   Если (InfinityExtrap == RCCE_Oscillate)
1972     Если (CycleCount % 2 == 1)
1974       Записывает в InTime значение MinTime + (MaxTime - InTime)
1978 Возвращает InTime
```

<a id="sym-1324212"></a>

## InterpEvalExtrapolate

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 1982 · function

```
float InterpEvalExtrapolate(float InTime,const KeyTimeAdapterType & KeyTimeAdapter,const KeyDataAdapterType & KeyDataAdapter,ERichCurveExtrapolation InfinityExtrap,int32 KeyIndex0,int32 KeyIndex1,float KeyTime0)
```

AST · строки 1982–2013

```
1986 Объявляет — const KeyDataHandle ValueHandle0 = KeyDataAdapter.GetKeyDataHandle(KeyIndex0);
1987 Объявляет — const float KeyValue0 = KeyDataAdapter.GetKeyValue(ValueHandle0);
1989 Если (InfinityExtrap == RCCE_Linear)
1991   Объявляет — const float KeyTime1 = KeyTimeAdapter.GetTime(KeyIndex1);
1992   Объявляет — const float DT = KeyTime1 - KeyTime0;
1994   Если (FMath::IsNearlyZero(DT))
1996     Возвращает KeyValue0
1998   Иначе
2000     Объявляет — const KeyDataHandle ValueHandle1 = KeyDataAdapter.GetKeyDataHandle(KeyIndex1);
2001     Объявляет — const float KeyValue1 = KeyDataAdapter.GetKeyValue(ValueHandle1);
2002     Объявляет — const float DV = KeyValue1 - KeyValue0;
2003     Объявляет — const float Slope = DV / DT;
2005     Возвращает Slope * (InTime - KeyTime0) + KeyValue0
2008 Иначе
2011   Возвращает KeyValue0
```

<a id="sym-1324213"></a>

## InterpEval

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2017 · function

```
float InterpEval(float InTime,const KeyTimeAdapterType & KeyTimeAdapter,const KeyDataAdapterType & KeyDataAdapter,int32 NumKeys,ERichCurveExtrapolation PreInfinityExtrap,ERichCurveExtrapolation PostInfinityExtrap)
```

AST · строки 2017–2135

```
2019 Объявляет — float CycleValueOffset = 0.0;
2021 Объявляет — const float FirstKeyTime = KeyTimeAdapter.GetTime(0);
2022 Если (InTime < FirstKeyTime)
2024   Если (PreInfinityExtrap != RCCE_Linear && PreInfinityExtrap != RCCE_Constant)
2026     Записывает в InTime значение RemapTimeValue(InTime, KeyTimeAdapter, KeyDataAdapter, NumKeys, PreInfinityExtrap, 0, NumKeys - 1, CycleValueOffset)
2028   Иначе
2030     Возвращает InterpEvalExtrapolate(InTime, KeyTimeAdapter, KeyDataAdapter, PreInfinityExtrap, 0, 1, FirstKeyTime)
2034 Объявляет — const float LastKeyTime = KeyTimeAdapter.GetTime(NumKeys - 1);
2035 Если (InTime > LastKeyTime)
2037   Если (PostInfinityExtrap != RCCE_Linear && PostInfinityExtrap != RCCE_Constant)
2039     Записывает в InTime значение RemapTimeValue(InTime, KeyTimeAdapter, KeyDataAdapter, NumKeys, PostInfinityExtrap, NumKeys - 1, 0, CycleValueOffset)
2041   Иначе
2043     Возвращает InterpEvalExtrapolate(InTime, KeyTimeAdapter, KeyDataAdapter, PostInfinityExtrap, NumKeys - 1, NumKeys - 2, LastKeyTime)
2048 Объявляет — int32 First = 1;
2049 Объявляет — int32 Last = NumKeys - 1;
2050 Объявляет — int32 Count = Last - First;
2052 Цикл с условием — while (Count > 0)
2054   Объявляет — const int32 Step = Count / 2;
2055   Объявляет — const int32 Middle = First + Step;
2058   Объявляет — const float KeyTime = KeyTimeAdapter.GetTime(Middle);
2059   Если (InTime >= KeyTime)
2061     Записывает в First значение Middle + 1
2062     Обновляет Count операцией -= с Step + 1
2064   Иначе
2066     Записывает в Count значение Step
2070 Объявляет — const float KeyTime0 = KeyTimeAdapter.GetTime(First - 1);
2071 Объявляет — const float KeyTime1 = KeyTimeAdapter.GetTime(First);
2072 Объявляет — const float Diff = KeyTime1 - KeyTime0;
2074 Объявляет — const KeyDataHandle KeyValueHandle0 = KeyDataAdapter.GetKeyDataHandle(First - 1);
2075 Объявляет — const float KeyValue0 = KeyDataAdapter.GetKeyValue(KeyValueHandle0);
2077 Объявляет — const auto IsItNotWeighted = [&KeyDataAdapter](KeyDataHandle Handle0, KeyDataHandle Handle1) -> bool { const ERichCurveTangentWeightMode Mode0 = KeyDataAdapter.GetKeyTangentWeightMode(Handle0); const ERichCurveTangentWeightMode Mode1 = KeyDataAdapter.GetKeyTangentWeightMode(Handle1); return (Mode0 == RCTWM_WeightedNone || Mode0 == RCTWM_WeightedArrive) && (Mode1 == RCTWM_WeightedNone || Mode1 == RCTWM_WeightedLeave); };
2087 Объявляет — const ERichCurveCompressionFormat KeyInterpMode0 = KeyDataAdapter.GetKeyInterpMode(First - 1);
2088 Объявляет — float InterpolatedValue;
2089 Если (Diff > 0.0f)
2091   Объявляет — const KeyDataHandle KeyValueHandle1 = KeyDataAdapter.GetKeyDataHandle(First);
2092   Объявляет — const float KeyValue1 = KeyDataAdapter.GetKeyValue(KeyValueHandle1);
2094   Объявляет — const float Alpha = (InTime - KeyTime0) / Diff;
2096   Если (KeyInterpMode0 != RCCF_Constant)
2098     Объявляет — const float P0 = KeyValue0;
2099     Объявляет — const float P3 = KeyValue1;
2101     Если (KeyInterpMode0 == RCCF_Linear)
2103       Записывает в InterpolatedValue значение FMath::Lerp(P0, P3, Alpha)
2105     Иначе
2105       Если (IsItNotWeighted(KeyValueHandle0, KeyValueHandle1))
2107         Объявляет — const float OneThird = 1.0f / 3.0f;
2108         Объявляет — const float ScaledDiff = Diff * OneThird;
2109         Объявляет — const float KeyLeaveTangent0 = KeyDataAdapter.GetKeyLeaveTangent(KeyValueHandle0);
2110         Объявляет — const float KeyArriveTangent1 = KeyDataAdapter.GetKeyArriveTangent(KeyValueHandle1);
2111         Объявляет — const float P1 = P0 + (KeyLeaveTangent0 * ScaledDiff);
2112         Объявляет — const float P2 = P3 - (KeyArriveTangent1 * ScaledDiff);
2114         Записывает в InterpolatedValue значение UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha)
2116       Иначе
2118         Возвращает UE::Curves::WeightedEvalForTwoKeys( KeyValue0, KeyTime0, KeyDataAdapter.GetKeyLeaveTangent(KeyValueHandle0), KeyDataAdapter.GetKeyLeaveTangentWeight(KeyValueHandle0), KeyDataAdapter.GetKeyTangentWeightMode(First - 1), KeyValue1, KeyTime1, KeyDataAdapter.GetKeyArriveTangent(KeyValueHandle1), KeyDataAdapter.GetKeyArriveTangentWeight(KeyValueHandle1), KeyDataAdapter.GetKeyTangentWeightMode(First), InTime)
2124   Иначе
2126     Записывает в InterpolatedValue значение InTime < KeyTime1 ? KeyValue0 : KeyValue1
2129 Иначе
2131   Записывает в InterpolatedValue значение KeyValue0
2134 Возвращает InterpolatedValue + CycleValueOffset
```

<a id="sym-1324214"></a>

## InterpEval::__anondaa7f50a0402

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2078 · function

```
bool InterpEval::__anondaa7f50a0402(KeyDataHandle Handle0, KeyDataHandle Handle1)
```

Лямбда AST · строки 2078–2083

```
2077 Захват лямбды — [&KeyDataAdapter]
2079 Объявляет — const ERichCurveTangentWeightMode Mode0 = KeyDataAdapter.GetKeyTangentWeightMode(Handle0);
2080 Объявляет — const ERichCurveTangentWeightMode Mode1 = KeyDataAdapter.GetKeyTangentWeightMode(Handle1);
2082 Возвращает (Mode0 == RCTWM_WeightedNone || Mode0 == RCTWM_WeightedArrive) && (Mode1 == RCTWM_WeightedNone || Mode1 == RCTWM_WeightedLeave)
```

<a id="sym-1324215"></a>

## UE::Anim::RichCurve::Private::StaticEval_Empty

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2142 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Empty(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2142–2145

```
2144 Возвращает Args.ConstantValueNumKeys.ConstantValue == MAX_flt ? Args.DefaultValue : Args.ConstantValueNumKeys.ConstantValue
```

<a id="sym-1324216"></a>

## UE::Anim::RichCurve::Private::StaticEval_Constant

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2148 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Constant(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2148–2151

```
2150 Возвращает Args.ConstantValueNumKeys.ConstantValue
```

<a id="sym-1324217"></a>

## UE::Anim::RichCurve::Private::StaticEval_Linear_u16

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2154 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Linear_u16(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2154–2160

```
2156 Объявляет — const int32 KeyTimesOffset = 0;
2157 Объявляет — Quantized16BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2158 Объявляет — UniformKeyDataAdapter<RCCF_Linear> KeyDataAdapter(Args.CompressedKeys, KeyTimeAdapter);
2159 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324218"></a>

## UE::Anim::RichCurve::Private::StaticEval_Linear_f32

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2163 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Linear_f32(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2163–2169

```
2165 Объявляет — const int32 KeyTimesOffset = 0;
2166 Объявляет — Float32BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2167 Объявляет — UniformKeyDataAdapter<RCCF_Linear> KeyDataAdapter(Args.CompressedKeys, KeyTimeAdapter);
2168 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324219"></a>

## UE::Anim::RichCurve::Private::StaticEval_Cubic_u16

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2172 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Cubic_u16(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2172–2178

```
2174 Объявляет — const int32 KeyTimesOffset = 0;
2175 Объявляет — Quantized16BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2176 Объявляет — UniformKeyDataAdapter<RCCF_Cubic> KeyDataAdapter(Args.CompressedKeys, KeyTimeAdapter);
2177 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324220"></a>

## UE::Anim::RichCurve::Private::StaticEval_Cubic_f32

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2181 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Cubic_f32(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2181–2187

```
2183 Объявляет — const int32 KeyTimesOffset = 0;
2184 Объявляет — Float32BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2185 Объявляет — UniformKeyDataAdapter<RCCF_Cubic> KeyDataAdapter(Args.CompressedKeys, KeyTimeAdapter);
2186 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324221"></a>

## UE::Anim::RichCurve::Private::StaticEval_Mixed_u16

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2190 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Mixed_u16(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2190–2197

```
2192 Объявляет — const int32 InterpModesOffset = 0;
2193 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(Args.ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(uint16));
2194 Объявляет — Quantized16BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2195 Объявляет — MixedKeyDataAdapter KeyDataAdapter(Args.CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2196 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324222"></a>

## UE::Anim::RichCurve::Private::StaticEval_Mixed_f32

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2200 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Mixed_f32(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2200–2207

```
2202 Объявляет — const int32 InterpModesOffset = 0;
2203 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(Args.ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(float));
2204 Объявляет — Float32BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2205 Объявляет — MixedKeyDataAdapter KeyDataAdapter(Args.CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2206 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324223"></a>

## UE::Anim::RichCurve::Private::StaticEval_Weighted_u16

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2210 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Weighted_u16(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2210–2217

```
2212 Объявляет — const int32 InterpModesOffset = 0;
2213 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(2 * Args.ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(uint16));
2214 Объявляет — Quantized16BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2215 Объявляет — WeightedKeyDataAdapter KeyDataAdapter(Args.CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2216 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324224"></a>

## UE::Anim::RichCurve::Private::StaticEval_Weighted_f32

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2220 · function

```
float UE::Anim::RichCurve::Private::StaticEval_Weighted_f32(const FCompressedRichCurve::FStaticEvalArgs & Args)
```

AST · строки 2220–2227

```
2222 Объявляет — const int32 InterpModesOffset = 0;
2223 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(2 * Args.ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(float));
2224 Объявляет — Float32BitKeyTimeAdapter KeyTimeAdapter(Args.CompressedKeys, KeyTimesOffset, Args.ConstantValueNumKeys.NumKeys);
2225 Объявляет — WeightedKeyDataAdapter KeyDataAdapter(Args.CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2226 Возвращает InterpEval(Args.Time, KeyTimeAdapter, KeyDataAdapter, Args.ConstantValueNumKeys.NumKeys, Args.PreInfinityExtrap, Args.PostInfinityExtrap)
```

<a id="sym-1324225"></a>

## GetKeyInterpMode

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2266 · function

```
ERichCurveInterpMode GetKeyInterpMode(ERichCurveCompressionFormat Format)
```

AST · строки 2266–2290

```
2268 Выбор ветви — switch (Format)
2270   Ветка ERichCurveCompressionFormat::RCCF_Linear
2271     Возвращает ERichCurveInterpMode::RCIM_Linear
2273   Ветка ERichCurveCompressionFormat::RCCF_Cubic
2274     Возвращает ERichCurveInterpMode::RCIM_Cubic
2276   Ветка ERichCurveCompressionFormat::RCCF_Weighted
2277     Возвращает ERichCurveInterpMode::RCIM_Cubic
2279   Ветка ERichCurveCompressionFormat::RCCF_Constant
2280     Возвращает ERichCurveInterpMode::RCIM_Constant
2282   Ветка ERichCurveCompressionFormat::RCCF_Empty
2283     Возвращает ERichCurveInterpMode::RCIM_None
2285   Ветка ERichCurveCompressionFormat::RCCF_Mixed
2286     Вызывает check(false)
2289 Возвращает ERichCurveInterpMode::RCIM_None
```

<a id="sym-1324226"></a>

## __anondaa7f50a0502

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2298 · function

```
__anondaa7f50a0502()
```

Лямбда AST · строки 2298–2300

```
2297 Захват лямбды — []
2299 Возвращает FRichCurveKey(0.f, ConstantValueNumKeys.ConstantValue)
```

<a id="sym-1324227"></a>

## __anondaa7f50a0602

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2303 · function

```
__anondaa7f50a0602()
```

Лямбда AST · строки 2303–2305

```
2302 Захват лямбды — []
2304 Возвращает FRichCurveKey(0.f, ConstantValueNumKeys.ConstantValue)
```

<a id="sym-1324228"></a>

## __anondaa7f50a0702

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2311 · function

```
__anondaa7f50a0702()
```

Лямбда AST · строки 2311–2313

```
2310 Захват лямбды — []
2312 Возвращает FRichCurveKey(0.f, ConstantValueNumKeys.ConstantValue)
```

<a id="sym-1324229"></a>

## __anondaa7f50a0802

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2316 · function

```
__anondaa7f50a0802()
```

Лямбда AST · строки 2316–2318

```
2315 Захват лямбды — []
2317 Возвращает FRichCurveKey(0.f, ConstantValueNumKeys.ConstantValue)
```

<a id="sym-1324230"></a>

## __anondaa7f50a0902

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2324 · function

```
__anondaa7f50a0902()
```

Лямбда AST · строки 2324–2331

```
2323 Захват лямбды — []
2325 Объявляет — const int32 KeyTimesOffset = 0;
2326 Объявляет — const Quantized16BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2327 Объявляет — const UniformKeyDataAdapter<RCCF_Linear> KeyDataAdapter(CompressedKeys, KeyTimeAdapter);
2329 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2330 Возвращает FRichCurveKey(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle))
```

<a id="sym-1324231"></a>

## __anondaa7f50a0a02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2334 · function

```
__anondaa7f50a0a02()
```

Лямбда AST · строки 2334–2341

```
2333 Захват лямбды — []
2335 Объявляет — const int32 KeyTimesOffset = 0;
2336 Объявляет — const Float32BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2337 Объявляет — const UniformKeyDataAdapter<RCCF_Linear> KeyDataAdapter(CompressedKeys, KeyTimeAdapter);
2339 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2340 Возвращает FRichCurveKey(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle))
```

<a id="sym-1324232"></a>

## __anondaa7f50a0b02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2347 · function

```
__anondaa7f50a0b02()
```

Лямбда AST · строки 2347–2354

```
2346 Захват лямбды — []
2348 Объявляет — const int32 KeyTimesOffset = 0;
2349 Объявляет — const Quantized16BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2350 Объявляет — const UniformKeyDataAdapter<RCCF_Cubic> KeyDataAdapter(CompressedKeys, KeyTimeAdapter);
2352 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2353 Возвращает FRichCurveKey(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), RCIM_Cubic)
```

<a id="sym-1324233"></a>

## __anondaa7f50a0c02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2357 · function

```
__anondaa7f50a0c02()
```

Лямбда AST · строки 2357–2364

```
2356 Захват лямбды — []
2358 Объявляет — const int32 KeyTimesOffset = 0;
2359 Объявляет — const Float32BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2360 Объявляет — const UniformKeyDataAdapter<RCCF_Cubic> KeyDataAdapter(CompressedKeys, KeyTimeAdapter);
2362 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2363 Возвращает FRichCurveKey(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), RCIM_Cubic)
```

<a id="sym-1324234"></a>

## __anondaa7f50a0d02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2370 · function

```
__anondaa7f50a0d02()
```

Лямбда AST · строки 2370–2381

```
2369 Захват лямбды — []
2371 Объявляет — const int32 InterpModesOffset = 0;
2372 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(uint16));
2373 Объявляет — const Quantized16BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2374 Объявляет — const MixedKeyDataAdapter KeyDataAdapter(CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2376 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2377 Объявляет — const FRichCurveKey Key(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), GetKeyInterpMode(KeyDataAdapter.GetKeyInterpMode(Index)));
2380 Возвращает Key
```

<a id="sym-1324235"></a>

## __anondaa7f50a0e02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2384 · function

```
__anondaa7f50a0e02()
```

Лямбда AST · строки 2384–2395

```
2383 Захват лямбды — []
2385 Объявляет — const int32 InterpModesOffset = 0;
2386 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(float));
2387 Объявляет — const Float32BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2388 Объявляет — const MixedKeyDataAdapter KeyDataAdapter(CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2390 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2391 Объявляет — FRichCurveKey Key(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), GetKeyInterpMode(KeyDataAdapter.GetKeyInterpMode(Index)));
2394 Возвращает Key
```

<a id="sym-1324236"></a>

## __anondaa7f50a0f02

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2401 · function

```
__anondaa7f50a0f02()
```

Лямбда AST · строки 2401–2417

```
2400 Захват лямбды — []
2402 Объявляет — const int32 InterpModesOffset = 0;
2403 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(2 * ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(uint16));
2404 Объявляет — const Quantized16BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2405 Объявляет — const WeightedKeyDataAdapter KeyDataAdapter(CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2407 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2408 Объявляет — FRichCurveKey Key(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), GetKeyInterpMode(KeyDataAdapter.GetKeyInterpMode(Index)));
2411 Записывает в Key.TangentMode значение ERichCurveTangentMode::RCTM_User
2412 Записывает в Key.TangentWeightMode значение KeyDataAdapter.GetKeyTangentWeightMode(Index)
2413 Записывает в Key.ArriveTangentWeight значение KeyDataAdapter.GetKeyArriveTangentWeight(Handle)
2414 Записывает в Key.LeaveTangentWeight значение KeyDataAdapter.GetKeyLeaveTangentWeight(Handle)
2416 Возвращает Key
```

<a id="sym-1324237"></a>

## __anondaa7f50a1002

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2420 · function

```
__anondaa7f50a1002()
```

Лямбда AST · строки 2420–2437

```
2419 Захват лямбды — []
2421 Объявляет — const int32 InterpModesOffset = 0;
2422 Объявляет — const int32 KeyTimesOffset = InterpModesOffset + Align(2 * ConstantValueNumKeys.NumKeys * sizeof(uint8), sizeof(float));
2423 Объявляет — const Float32BitKeyTimeAdapter KeyTimeAdapter(CompressedKeys, KeyTimesOffset, ConstantValueNumKeys.NumKeys);
2424 Объявляет — const WeightedKeyDataAdapter KeyDataAdapter(CompressedKeys, InterpModesOffset, KeyTimeAdapter);
2426 Объявляет — const KeyDataHandle Handle = KeyDataAdapter.GetKeyDataHandle(Index);
2428 Объявляет — FRichCurveKey Key(KeyTimeAdapter.GetTime(Index), KeyDataAdapter.GetKeyValue(Handle), KeyDataAdapter.GetKeyArriveTangent(Handle), KeyDataAdapter.GetKeyLeaveTangent(Handle), GetKeyInterpMode(KeyDataAdapter.GetKeyInterpMode(Index)));
2431 Записывает в Key.TangentMode значение ERichCurveTangentMode::RCTM_User
2432 Записывает в Key.TangentWeightMode значение KeyDataAdapter.GetKeyTangentWeightMode(Index)
2433 Записывает в Key.ArriveTangentWeight значение KeyDataAdapter.GetKeyArriveTangentWeight(Handle)
2434 Записывает в Key.LeaveTangentWeight значение KeyDataAdapter.GetKeyLeaveTangentWeight(Handle)
2436 Возвращает Key
```

<a id="sym-1324238"></a>

## FCompressedRichCurve::PopulateCurve

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2441 · function

```
void FCompressedRichCurve::PopulateCurve(FRichCurve & OutCurve) const
```

AST · строки 2441–2452

```
2443 Если (CompressionFormat != RCCF_Constant)
2445   Объявляет — TArray<FRichCurveKey> Keys;
2446   Цикл — for (int32 KeyIndex = 0; KeyIndex < ConstantValueNumKeys.NumKeys; ++KeyIndex)
2448     Вызывает Keys.Add(ToRichCurveMap[CompressionFormat][KeyTimeCompressionFormat](ConstantValueNumKeys, CompressedKeys.GetData(), KeyIndex))
2450   Вызывает OutCurve.SetKeys(Keys)
```

<a id="sym-1324239"></a>

## FCompressedRichCurve::Eval

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2454 · function

```
float FCompressedRichCurve::Eval(float InTime,float InDefaultValue) const
```

AST · строки 2454–2467

```
2456 Объявляет — FStaticEvalArgs Args;
2457 Записывает в Args.CompressionFormat значение CompressionFormat
2458 Записывает в Args.KeyTimeCompressionFormat значение KeyTimeCompressionFormat
2459 Записывает в Args.PreInfinityExtrap значение PreInfinityExtrap
2460 Записывает в Args.PostInfinityExtrap значение PostInfinityExtrap
2461 Записывает в Args.ConstantValueNumKeys значение ConstantValueNumKeys
2462 Записывает в Args.CompressedKeys значение CompressedKeys.GetData()
2463 Записывает в Args.Time значение InTime
2464 Записывает в Args.DefaultValue значение InDefaultValue
2466 Возвращает StaticEval(Args)
```

<a id="sym-1324240"></a>

## FCompressedRichCurve::StaticEval

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2469 · function

```
float FCompressedRichCurve::StaticEval(ERichCurveCompressionFormat CompressionFormat,ERichCurveKeyTimeCompressionFormat KeyTimeCompressionFormat,ERichCurveExtrapolation PreInfinityExtrap,ERichCurveExtrapolation PostInfinityExtrap,FCompressedRichCurve::TConstantValueNumKeys ConstantValueNumKeys,const uint8 * CompressedKeys,float InTime,float InDefaultValue)
```

AST · строки 2469–2482

```
2471 Объявляет — FStaticEvalArgs Args;
2472 Записывает в Args.CompressionFormat значение CompressionFormat
2473 Записывает в Args.KeyTimeCompressionFormat значение KeyTimeCompressionFormat
2474 Записывает в Args.PreInfinityExtrap значение PreInfinityExtrap
2475 Записывает в Args.PostInfinityExtrap значение PostInfinityExtrap
2476 Записывает в Args.ConstantValueNumKeys значение ConstantValueNumKeys
2477 Записывает в Args.CompressedKeys значение CompressedKeys
2478 Записывает в Args.Time значение InTime
2479 Записывает в Args.DefaultValue значение InDefaultValue
2481 Возвращает StaticEval(Args)
```

<a id="sym-1324241"></a>

## FCompressedRichCurve::StaticEval

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2484 · function

```
float FCompressedRichCurve::StaticEval(const FStaticEvalArgs & Args)
```

AST · строки 2484–2490

```
2487 Объявляет — const UE::Anim::RichCurve::Private::InterpEvalFun EvalFun = UE::Anim::RichCurve::Private::InterpEvalMap[Args.CompressionFormat][Args.KeyTimeCompressionFormat];
2488 Объявляет — const float Value = (*EvalFun)(Args);
2489 Возвращает Value
```

<a id="sym-1324242"></a>

## FCompressedRichCurve::Serialize

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2492 · function

```
bool FCompressedRichCurve::Serialize(FArchive & Ar)
```

AST · строки 2492–2520

```
2494 Операция — Ar << CompressionFormat
2495 Операция — Ar << KeyTimeCompressionFormat
2496 Операция — Ar << PreInfinityExtrap
2497 Операция — Ar << PostInfinityExtrap
2499 Объявляет — int32 NumKeysOrConstant = ConstantValueNumKeys.NumKeys;
2500 Операция — Ar << NumKeysOrConstant
2501 Записывает в ConstantValueNumKeys.NumKeys значение NumKeysOrConstant
2503 Если (Ar.IsLoading())
2505   Объявляет — int32 NumBytes;
2506   Операция — Ar << NumBytes
2508   Вызывает CompressedKeys.Empty(NumBytes)
2509   Вызывает CompressedKeys.AddUninitialized(NumBytes)
2510   Вызывает Ar.Serialize(CompressedKeys.GetData(), NumBytes)
2512 Иначе
2514   Объявляет — int32 NumBytes = CompressedKeys.Num();
2515   Операция — Ar << NumBytes
2516   Вызывает Ar.Serialize(CompressedKeys.GetData(), NumBytes)
2519 Возвращает true
```

<a id="sym-1324243"></a>

## FCompressedRichCurve::operator ==

Source/Runtime/Engine/Private/Curves/RichCurve.cpp, строка 2522 · function

```
bool FCompressedRichCurve::operator ==(const FCompressedRichCurve & Other) const
```

AST · строки 2522–2530

```
2524 Возвращает CompressionFormat == Other.CompressionFormat && KeyTimeCompressionFormat == Other.KeyTimeCompressionFormat && PreInfinityExtrap == Other.PreInfinityExtrap && PostInfinityExtrap == Other.PostInfinityExtrap && ConstantValueNumKeys.NumKeys == Other.ConstantValueNumKeys.NumKeys && CompressedKeys == Other.CompressedKeys
```

<a id="sym-1324244"></a>

## FSimpleCurveKey::Serialize

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 10 · function

```
bool FSimpleCurveKey::Serialize(FArchive & Ar)
```

AST · строки 10–18

```
14 Операция — Ar << Time
15 Операция — Ar << Value
17 Возвращает true
```

<a id="sym-1324245"></a>

## FSimpleCurveKey::operator ==

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 21 · function

```
bool FSimpleCurveKey::operator ==(const FSimpleCurveKey & Curve) const
```

AST · строки 21–24

```
23 Возвращает (Time == Curve.Time) && (Value == Curve.Value)
```

<a id="sym-1324246"></a>

## FSimpleCurveKey::operator !=

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 26 · function

```
bool FSimpleCurveKey::operator !=(const FSimpleCurveKey & Other) const
```

AST · строки 26–29

```
28 Возвращает !(*this == Other)
```

<a id="sym-1324247"></a>

## FSimpleCurve::GetCopyOfKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 34 · function

```
TArray<FSimpleCurveKey> FSimpleCurve::GetCopyOfKeys() const
```

AST · строки 34–37

```
36 Возвращает Keys
```

<a id="sym-1324248"></a>

## FSimpleCurve::GetConstRefOfKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 39 · function

```
const TArray<FSimpleCurveKey> & FSimpleCurve::GetConstRefOfKeys() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Keys
```

<a id="sym-1324249"></a>

## FSimpleCurve::GetKeyIterator

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 44 · function

```
TArray<FSimpleCurveKey>::TConstIterator FSimpleCurve::GetKeyIterator() const
```

Возвращает результат Keys.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Keys.CreateConstIterator()
```

<a id="sym-1324250"></a>

## FSimpleCurve::GetKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 49 · function

```
FSimpleCurveKey & FSimpleCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 49–53

```
51 Вызывает EnsureAllIndicesHaveHandles()
52 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324251"></a>

## FSimpleCurve::GetKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 55 · function

```
FSimpleCurveKey FSimpleCurve::GetKey(FKeyHandle KeyHandle) const
```

AST · строки 55–59

```
57 Вызывает EnsureAllIndicesHaveHandles()
58 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324252"></a>

## FSimpleCurve::GetFirstKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 61 · function

```
FSimpleCurveKey FSimpleCurve::GetFirstKey() const
```

AST · строки 61–65

```
63 Вызывает check(Keys.Num() > 0)
64 Возвращает Keys[0]
```

<a id="sym-1324253"></a>

## FSimpleCurve::GetLastKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 67 · function

```
FSimpleCurveKey FSimpleCurve::GetLastKey() const
```

AST · строки 67–71

```
69 Вызывает check(Keys.Num() > 0)
70 Возвращает Keys[Keys.Num()-1]
```

<a id="sym-1324254"></a>

## FSimpleCurve::GetFirstMatchingKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 73 · function

```
FSimpleCurveKey * FSimpleCurve::GetFirstMatchingKey(const TArray<FKeyHandle> & KeyHandles)
```

AST · строки 73–84

```
75 Перебор — for (const FKeyHandle& KeyHandle : KeyHandles)
77   Если (IsKeyHandleValid(KeyHandle))
79     Возвращает &GetKey(KeyHandle)
83 Возвращает nullptr
```

<a id="sym-1324255"></a>

## FSimpleCurve::AddKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 86 · function

```
FKeyHandle FSimpleCurve::AddKey(const float InTime,const float InValue,const bool bUnwindRotation,FKeyHandle NewHandle)
```

AST · строки 86–115

```
88 Объявляет — int32 Index = 0;
89 Цикл — for(; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
89   Операция — ;
90 Вызывает Keys.Insert(FSimpleCurveKey(InTime, InValue), Index)
95 Если ( Index > 0 && bUnwindRotation )
97   Объявляет — const float OldValue = Keys[ Index - 1 ].Value;
98   Объявляет — float NewValue = Keys[ Index ].Value;
100   Цикл с условием — while( NewValue - OldValue > 180.0f )
102     Обновляет NewValue операцией -= с 360.0f
104   Цикл с условием — while( NewValue - OldValue < -180.0f )
106     Обновляет NewValue операцией += с 360.0f
109   Записывает в Keys[Index].Value значение NewValue
112 Вызывает KeyHandlesToIndices.Add(NewHandle, Index)
114 Возвращает NewHandle
```

<a id="sym-1324256"></a>

## FSimpleCurve::SetKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 118 · function

```
void FSimpleCurve::SetKeys(const TArray<FSimpleCurveKey> & InKeys)
```

AST · строки 118–127

```
120 Вызывает Reset()
122 Цикл — for (int32 Index = 0; Index < InKeys.Num(); ++Index)
124   Вызывает Keys.Add(InKeys[Index])
125   Вызывает KeyHandlesToIndices.Add(FKeyHandle(), Index)
```

<a id="sym-1324257"></a>

## FSimpleCurve::DeleteKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 130 · function

```
void FSimpleCurve::DeleteKey(FKeyHandle InKeyHandle)
```

AST · строки 130–137

```
132 Объявляет — int32 Index = GetIndex(InKeyHandle);
134 Вызывает Keys.RemoveAt(Index)
136 Вызывает KeyHandlesToIndices.Remove(InKeyHandle)
```

<a id="sym-1324258"></a>

## FSimpleCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 140 · function

```
FKeyHandle FSimpleCurve::UpdateOrAddKey(float InTime,float InValue,const bool bUnwindRotation,float KeyTimeTolerance)
```

AST · строки 140–164

```
143 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
145   Объявляет — float KeyTime = Keys[KeyIndex].Time;
147   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
149     Записывает в Keys[KeyIndex].Value значение InValue
151     Возвращает GetKeyHandle(KeyIndex)
154   Если (KeyTime > InTime)
158     Выходит из ближайшего цикла или switch — break;
163 Возвращает AddKey(InTime, InValue, bUnwindRotation)
```

<a id="sym-1324259"></a>

## FSimpleCurve::SetKeyTime

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 167 · function

```
void FSimpleCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 167–176

```
169 Если (IsKeyHandleValid(KeyHandle))
171   Объявляет — const FSimpleCurveKey OldKey = GetKey(KeyHandle);
173   Вызывает DeleteKey(KeyHandle)
174   Вызывает AddKey(NewTime, OldKey.Value, false, KeyHandle)
```

<a id="sym-1324260"></a>

## FSimpleCurve::GetKeyTime

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 179 · function

```
float FSimpleCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 179–187

```
181 Если (!IsKeyHandleValid(KeyHandle))
183   Возвращает 0.f
186 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1324261"></a>

## FSimpleCurve::GetKeyIndex

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 190 · function

```
int32 FSimpleCurve::GetKeyIndex(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 190–216

```
192 Объявляет — int32 Start = 0;
193 Объявляет — int32 End = Keys.Num()-1;
196 Цикл с условием — while (Start <= End)
198   Объявляет — int32 TestPos = Start + (End-Start) / 2;
199   Объявляет — float TestKeyTime = Keys[TestPos].Time;
201   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
203     Возвращает TestPos
205   Иначе
205     Если (TestKeyTime < KeyTime)
207       Записывает в Start значение TestPos+1
209     Иначе
211       Записывает в End значение TestPos-1
215 Возвращает INDEX_NONE
```

<a id="sym-1324262"></a>

## FSimpleCurve::SetKeyValue

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 219 · function

```
void FSimpleCurve::SetKeyValue(FKeyHandle KeyHandle,float NewValue,bool)
```

AST · строки 219–227

```
221 Если (!IsKeyHandleValid(KeyHandle))
223   Завершает вызов без значения
226 Записывает в GetKey(KeyHandle).Value значение NewValue
```

<a id="sym-1324263"></a>

## FSimpleCurve::GetKeyValue

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 230 · function

```
float FSimpleCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

AST · строки 230–238

```
232 Если (!IsKeyHandleValid(KeyHandle))
234   Возвращает 0.f
237 Возвращает GetKey(KeyHandle).Value
```

<a id="sym-1324264"></a>

## FSimpleCurve::GetKeyTimeValuePair

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 240 · function

```
TPair<float,float> FSimpleCurve::GetKeyTimeValuePair(FKeyHandle KeyHandle) const
```

AST · строки 240–249

```
242 Если (!IsKeyHandleValid(KeyHandle))
244   Возвращает TPair<float, float>(0.f, 0.f)
247 Объявляет — const FSimpleCurveKey& Key = GetKey(KeyHandle);
248 Возвращает TPair<float,float>(Key.Time, Key.Value)
```

<a id="sym-1324265"></a>

## FSimpleCurve::GetTimeRange

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 251 · function

```
void FSimpleCurve::GetTimeRange(float & MinTime,float & MaxTime) const
```

AST · строки 251–263

```
253 Если (Keys.Num() == 0)
255   Записывает в MinTime значение 0.f
256   Записывает в MaxTime значение 0.f
258 Иначе
260   Записывает в MinTime значение Keys[0].Time
261   Записывает в MaxTime значение Keys[Keys.Num()-1].Time
```

<a id="sym-1324266"></a>

## FSimpleCurve::GetValueRange

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 265 · function

```
void FSimpleCurve::GetValueRange(float & MinValue,float & MaxValue) const
```

AST · строки 265–283

```
267 Если (Keys.Num() == 0)
269   Записывает в MinValue значение MaxValue = 0.f
271 Иначе
273   Записывает в MinValue значение MaxValue = Keys[0].Value
275   Цикл — for (int32 i = 0; i < Keys.Num(); i++)
277     Объявляет — const FSimpleCurveKey& Key = Keys[i];
279     Записывает в MinValue значение FMath::Min(MinValue, Key.Value)
280     Записывает в MaxValue значение FMath::Max(MaxValue, Key.Value)
```

<a id="sym-1324267"></a>

## FSimpleCurve::Reset

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 285 · function

```
void FSimpleCurve::Reset()
```

AST · строки 285–289

```
287 Вызывает Keys.Empty()
288 Вызывает KeyHandlesToIndices.Empty()
```

<a id="sym-1324268"></a>

## FSimpleCurve::ReadjustTimeRange

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 291 · function

```
void FSimpleCurve::ReadjustTimeRange(float NewMinTimeRange,float NewMaxTimeRange,bool bInsert,float OldStartTime,float OldEndTime)
```

AST · строки 291–413

```
294 Объявляет — float ModifiedDuration = OldEndTime - OldStartTime;
296 Если (bInsert)
298   Цикл — for(int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
300     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
301     Если (CurrentTime >= OldStartTime)
303       Обновляет CurrentTime операцией += с ModifiedDuration
307 Иначе
311   Объявляет — bool bAddNewKey = false;
312   Объявляет — float NewValue = 0.f;
313   Объявляет — TArray<int32> KeysToDelete;
315   Цикл — for(int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
317     Объявляет — float& CurrentTime = Keys[KeyIndex].Time;
325     Если ( CurrentTime >= OldStartTime && CurrentTime <= OldEndTime)
331       Записывает в bAddNewKey значение true
332       Если (OldStartTime != 0.f)
334         Записывает в NewValue значение Eval(OldStartTime)
336       Иначе
338         Записывает в NewValue значение Eval(OldEndTime)
341       Вызывает KeysToDelete.Add(KeyIndex)
343     Иначе
343       Если (CurrentTime > OldEndTime)
345         Обновляет CurrentTime операцией -= с ModifiedDuration
349   Если (bAddNewKey)
351     Цикл — for (int32 KeyIndex = KeysToDelete.Num()-1; KeyIndex >= 0; --KeyIndex)
353       Объявляет — const FKeyHandle* KeyHandle = KeyHandlesToIndices.FindKey(KeysToDelete[KeyIndex]);
354       Если (KeyHandle)
356         Вызывает DeleteKey(*KeyHandle)
360     Вызывает UpdateOrAddKey(OldStartTime, NewValue)
365 Объявляет — TArray<FSimpleCurveKey> NewKeys;
366 Вызывает Exchange(NewKeys, Keys)
368 Цикл — for(int32 KeyIndex=0; KeyIndex<NewKeys.Num(); ++KeyIndex)
370   Вызывает UpdateOrAddKey(NewKeys[KeyIndex].Time, NewKeys[KeyIndex].Value)
374 Объявляет — float MinTime, MaxTime;
375 Вызывает GetTimeRange(MinTime, MaxTime)
377 Объявляет — bool bNeedToDeleteKey=false;
380 Если (MinTime < NewMinTimeRange)
382   Объявляет — float NewValue = Eval(NewMinTimeRange);
383   Вызывает UpdateOrAddKey(NewMinTimeRange, NewValue)
385   Записывает в bNeedToDeleteKey значение true
389 Если (MaxTime > NewMaxTimeRange)
391   Объявляет — float NewValue = Eval(NewMaxTimeRange);
392   Вызывает UpdateOrAddKey(NewMaxTimeRange, NewValue)
394   Записывает в bNeedToDeleteKey значение true
398 Если (bNeedToDeleteKey)
400   Цикл — for (int32 KeyIndex=0; KeyIndex<Keys.Num(); ++KeyIndex)
402     Если (Keys[KeyIndex].Time < NewMinTimeRange || Keys[KeyIndex].Time > NewMaxTimeRange)
404       Объявляет — const FKeyHandle* KeyHandle = KeyHandlesToIndices.FindKey(KeyIndex);
405       Если (KeyHandle)
407         Вызывает DeleteKey(*KeyHandle)
408         Операция — --KeyIndex
```

<a id="sym-1324269"></a>

## FSimpleCurve::BakeCurve

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 415 · function

```
void FSimpleCurve::BakeCurve(float SampleRate)
```

AST · строки 415–426

```
417 Если (Keys.Num() == 0)
419   Завершает вызов без значения
422 Объявляет — float FirstKeyTime = Keys[0].Time;
423 Объявляет — float LastKeyTime = Keys[Keys.Num()-1].Time;
425 Вызывает BakeCurve(SampleRate, FirstKeyTime, LastKeyTime)
```

<a id="sym-1324270"></a>

## FSimpleCurve::BakeCurve

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 428 · function

```
void FSimpleCurve::BakeCurve(float SampleRate,float FirstKeyTime,float LastKeyTime)
```

AST · строки 428–452

```
430 Если (Keys.Num() == 0)
432   Завершает вызов без значения
437 Объявляет — TArray<TPair<float, float> > BakedKeys;
438 Вызывает BakedKeys.Reserve(((LastKeyTime - FirstKeyTime) / SampleRate) - 1)
441 Цикл — for (float Time = FirstKeyTime + SampleRate; Time < LastKeyTime; )
443   Объявляет — const float Value = Eval(Time);
444   Вызывает BakedKeys.Add(TPair<float, float>(Time, Value))
445   Обновляет Time операцией += с SampleRate
448 Перебор — for (const TPair<float, float>& NewKey : BakedKeys)
450   Вызывает UpdateOrAddKey(NewKey.Key, NewKey.Value)
```

<a id="sym-1324271"></a>

## FSimpleCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 454 · function

```
void FSimpleCurve::RemoveRedundantKeys(float Tolerance,FFrameRate SampleRate)
```

AST · строки 454–462

```
456 Если (Keys.Num() < 3)
458   Завершает вызов без значения
461 Вызывает RemoveRedundantKeysInternal(Tolerance, 0, Keys.Num() - 1)
```

<a id="sym-1324272"></a>

## FSimpleCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 464 · function

```
void FSimpleCurve::RemoveRedundantKeys(float Tolerance,float FirstKeyTime,float LastKeyTime,FFrameRate SampleRate)
```

AST · строки 464–491

```
466 Если (FirstKeyTime >= LastKeyTime)
468   Завершает вызов без значения
470 Объявляет — int32 StartKey = -1;
471 Объявляет — int32 EndKey = -1;
472 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
474   Объявляет — const float CurrentKeyTime = Keys[KeyIndex].Time;
476   Если (CurrentKeyTime <= FirstKeyTime)
478     Записывает в StartKey значение KeyIndex
480   Если (CurrentKeyTime >= LastKeyTime)
482     Записывает в EndKey значение KeyIndex
483     Выходит из ближайшего цикла или switch — break;
487 Если ((StartKey != INDEX_NONE) && (EndKey != INDEX_NONE))
489   Вызывает RemoveRedundantKeysInternal(Tolerance, StartKey, EndKey)
```

<a id="sym-1324273"></a>

## FSimpleCurve::EvalForTwoKeys

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 493 · function

```
float FSimpleCurve::EvalForTwoKeys(const FSimpleCurveKey & Key1,const FSimpleCurveKey & Key2,const float InTime) const
```

AST · строки 493–509

```
495 Объявляет — const float Diff = Key2.Time - Key1.Time;
497 Если (Diff > 0.f && InterpMode != RCIM_Constant)
499   Объявляет — const float Alpha = (InTime - Key1.Time) / Diff;
500   Объявляет — const float P0 = Key1.Value;
501   Объявляет — const float P3 = Key2.Value;
503   Возвращает FMath::Lerp(P0, P3, Alpha)
505 Иначе
507   Возвращает Key1.Value
```

<a id="sym-1324274"></a>

## FSimpleCurve::RemoveRedundantKeysInternal

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 511 · function

```
void FSimpleCurve::RemoveRedundantKeysInternal(float Tolerance,int32 InStartKeepKey,int32 InEndKeepKey)
```

AST · строки 511–643

```
513 Объявляет — int32 NumKeys = Keys.Num();
514 Если (NumKeys < 3)
516   Завершает вызов без значения
519 Объявляет — const int32 ActualStartKeepKey = FMath::Max(InStartKeepKey, 0);
520 Объявляет — const int32 ActualEndKeepKey = FMath::Min(InEndKeepKey, NumKeys - 1);
522 Вызывает check(ActualStartKeepKey < ActualEndKeepKey)
523 Если ((ActualEndKeepKey - ActualStartKeepKey) < 2)
526   Завершает вызов без значения
537 Объявляет — TArray<int32> KeepIndices;
538 Вызывает KeepIndices.Reserve(NumKeys)
539 Объявляет — int32 NextEvalIndex = 0;
540 Цикл — for (; NextEvalIndex <= ActualStartKeepKey; ++NextEvalIndex)
542   Вызывает KeepIndices.Add(NextEvalIndex)
546 Объявляет — auto ShouldKeepMiddleKey = [this, Tolerance](const FSimpleCurveKey* Start, const FSimpleCurveKey* Middle, const FSimpleCurveKey* End) { const float KeyValue = Middle->Value; const float ValueWithoutKey = EvalForTwoKeys(*Start, *End, Middle->Time); return FMath::Abs(ValueWithoutKey - KeyValue) > Tolerance; };
553 Вызывает check(KeepIndices.Num() >= 1)
554 Цикл — for (;;)
557   Объявляет — bool bSkippedKeys = false;
558   Объявляет — const FSimpleCurveKey* EvalStartKey = &Keys[KeepIndices.Last()];
559   Цикл с условием — while (NextEvalIndex < ActualEndKeepKey)
561     Объявляет — const FSimpleCurveKey* EvalMiddleKey = &Keys[NextEvalIndex];
562     Объявляет — const FSimpleCurveKey* EvalEndKey = &Keys[NextEvalIndex + 1];
563     Если (ShouldKeepMiddleKey(EvalStartKey, EvalMiddleKey, EvalEndKey))
565       Выходит из ближайшего цикла или switch — break;
567     Операция — ++NextEvalIndex
568     Записывает в bSkippedKeys значение true
571   Если (bSkippedKeys)
573     Объявляет — bool bRemovedKeys = false;
576     Цикл с условием — while (KeepIndices.Last() > ActualStartKeepKey) // ActualStartKeepKey and earlier are not removable
578       Объявляет — int32 NumKeepIndices = KeepIndices.Num();
579       Вызывает check(NumKeepIndices >= 2)
580       Записывает в EvalStartKey значение &Keys[KeepIndices[NumKeepIndices - 2]]
581       Объявляет — const FSimpleCurveKey* EvalMiddleKey = &Keys[KeepIndices[NumKeepIndices - 1]];
582       Объявляет — const FSimpleCurveKey* EvalEndKey = &Keys[NextEvalIndex];
583       Если (ShouldKeepMiddleKey(EvalStartKey, EvalMiddleKey, EvalEndKey))
585         Выходит из ближайшего цикла или switch — break;
587       Вызывает KeepIndices.Pop(EAllowShrinking::No)
588       Вызывает check(KeepIndices.Num() >= 1)
589       Записывает в bRemovedKeys значение true
591     Если (bRemovedKeys)
593       Переходит к следующей итерации — continue;
596   Если (NextEvalIndex >= ActualEndKeepKey)
599     Выходит из ближайшего цикла или switch — break;
603   Вызывает KeepIndices.Add(NextEvalIndex)
604   Операция — ++NextEvalIndex
608 Цикл — for (; NextEvalIndex < NumKeys; ++NextEvalIndex)
610   Вызывает KeepIndices.Add(NextEvalIndex)
614 Объявляет — TArray<FKeyHandle> AllHandlesByIndex;
615 Если (KeyHandlesToIndices.Num() != 0)
618   Вызывает AllHandlesByIndex.AddZeroed(NumKeys)
620   Вызывает check(KeyHandlesToIndices.Num() == NumKeys)
621   Перебор — for (const TPair<FKeyHandle, int32>& HandleIndexPair : KeyHandlesToIndices.GetMap())
623     Записывает в AllHandlesByIndex[HandleIndexPair.Value] значение HandleIndexPair.Key
626 Иначе
628   Вызывает AllHandlesByIndex.AddDefaulted(NumKeys)
632 Объявляет — int32 NumKeepKeys = KeepIndices.Num();
633 Объявляет — TArray<FSimpleCurveKey> NewKeys;
634 Вызывает NewKeys.Reserve(NumKeepKeys)
635 Вызывает KeyHandlesToIndices.Empty()
636 Цикл — for (int32 NewIndex = 0; NewIndex < NumKeepKeys; ++NewIndex)
638   Объявляет — int32 OldIndex = KeepIndices[NewIndex];
639   Вызывает NewKeys.Add(MoveTemp(Keys[OldIndex]))
640   Вызывает KeyHandlesToIndices.Add(AllHandlesByIndex[OldIndex], NewIndex)
642 Записывает в Keys значение MoveTemp(NewKeys)
```

<a id="sym-1324275"></a>

## FSimpleCurve::RemoveRedundantKeysInternal::__anonc5cfd34e0102

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 547 · function

```
FSimpleCurve::RemoveRedundantKeysInternal::__anonc5cfd34e0102(const FSimpleCurveKey* Start, const FSimpleCurveKey* Middle, const FSimpleCurveKey* End)
```

Лямбда AST · строки 547–551

```
546 Захват лямбды — [this, Tolerance]
548 Объявляет — const float KeyValue = Middle->Value;
549 Объявляет — const float ValueWithoutKey = EvalForTwoKeys(*Start, *End, Middle->Time);
550 Возвращает FMath::Abs(ValueWithoutKey - KeyValue) > Tolerance
```

<a id="sym-1324276"></a>

## FSimpleCurve::RemapTimeValue

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 645 · function

```
void FSimpleCurve::RemapTimeValue(float & InTime,float & CycleValueOffset) const
```

AST · строки 645–702

```
647 Объявляет — const int32 NumKeys = Keys.Num();
649 Если (NumKeys < 2)
651   Завершает вызов без значения
654 Если (InTime <= Keys[0].Time)
656   Если (PreInfinityExtrap != RCCE_Linear && PreInfinityExtrap != RCCE_Constant)
658     Объявляет — float MinTime = Keys[0].Time;
659     Объявляет — float MaxTime = Keys[NumKeys - 1].Time;
661     Объявляет — int CycleCount = 0;
662     Вызывает CycleTime(MinTime, MaxTime, InTime, CycleCount)
664     Если (PreInfinityExtrap == RCCE_CycleWithOffset)
666       Объявляет — float DV = Keys[0].Value - Keys[NumKeys - 1].Value;
667       Записывает в CycleValueOffset значение DV * CycleCount
669     Иначе
669       Если (PreInfinityExtrap == RCCE_Oscillate)
671         Если (CycleCount % 2 == 1)
673           Записывает в InTime значение MinTime + (MaxTime - InTime)
678 Иначе
678   Если (InTime >= Keys[NumKeys - 1].Time)
680     Если (PostInfinityExtrap != RCCE_Linear && PostInfinityExtrap != RCCE_Constant)
682       Объявляет — float MinTime = Keys[0].Time;
683       Объявляет — float MaxTime = Keys[NumKeys - 1].Time;
685       Объявляет — int CycleCount = 0;
686       Вызывает CycleTime(MinTime, MaxTime, InTime, CycleCount)
688       Если (PostInfinityExtrap == RCCE_CycleWithOffset)
690         Объявляет — float DV = Keys[NumKeys - 1].Value - Keys[0].Value;
691         Записывает в CycleValueOffset значение DV * CycleCount
693       Иначе
693         Если (PostInfinityExtrap == RCCE_Oscillate)
695           Если (CycleCount % 2 == 1)
697             Записывает в InTime значение MinTime + (MaxTime - InTime)
```

<a id="sym-1324277"></a>

## FSimpleCurve::Eval

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 704 · function

```
float FSimpleCurve::Eval(float InTime,float InDefaultValue) const
```

AST · строки 704–794

```
707 Объявляет — float CycleValueOffset = 0;
708 Вызывает RemapTimeValue(InTime, CycleValueOffset)
710 Объявляет — const int32 NumKeys = Keys.Num();
713 Объявляет — float InterpVal = DefaultValue == MAX_flt ? InDefaultValue : DefaultValue;
715 Если (NumKeys == 0)
719 Иначе
719   Если (NumKeys < 2 || (InTime <= Keys[0].Time))
721     Если (PreInfinityExtrap == RCCE_Linear && NumKeys > 1)
723       Объявляет — float DT = Keys[1].Time - Keys[0].Time;
725       Если (FMath::IsNearlyZero(DT))
727         Записывает в InterpVal значение Keys[0].Value
729       Иначе
731         Объявляет — float DV = Keys[1].Value - Keys[0].Value;
732         Объявляет — float Slope = DV / DT;
734         Записывает в InterpVal значение Slope * (InTime - Keys[0].Time) + Keys[0].Value
737     Иначе
740       Записывает в InterpVal значение Keys[0].Value
743   Иначе
743     Если (InTime < Keys[NumKeys - 1].Time)
746       Объявляет — int32 first = 1;
747       Объявляет — int32 last = NumKeys - 1;
748       Объявляет — int32 count = last - first;
750       Цикл с условием — while (count > 0)
752         Объявляет — int32 step = count / 2;
753         Объявляет — int32 middle = first + step;
755         Если (InTime >= Keys[middle].Time)
757           Записывает в first значение middle + 1
758           Обновляет count операцией -= с step + 1
760         Иначе
762           Записывает в count значение step
766       Записывает в InterpVal значение EvalForTwoKeys(Keys[first - 1], Keys[first], InTime)
768     Иначе
770       Если (PostInfinityExtrap == RCCE_Linear)
772         Объявляет — float DT = Keys[NumKeys - 2].Time - Keys[NumKeys - 1].Time;
774         Если (FMath::IsNearlyZero(DT))
776           Записывает в InterpVal значение Keys[NumKeys - 1].Value
778         Иначе
780           Объявляет — float DV = Keys[NumKeys - 2].Value - Keys[NumKeys - 1].Value;
781           Объявляет — float Slope = DV / DT;
783           Записывает в InterpVal значение Slope * (InTime - Keys[NumKeys - 1].Time) + Keys[NumKeys - 1].Value
786       Иначе
789         Записывает в InterpVal значение Keys[NumKeys - 1].Value
793 Возвращает InterpVal + CycleValueOffset
```

<a id="sym-1324278"></a>

## FSimpleCurve::operator ==

Source/Runtime/Engine/Private/Curves/SimpleCurve.cpp, строка 797 · function

```
bool FSimpleCurve::operator ==(const FSimpleCurve & Curve) const
```

AST · строки 797–813

```
799 Если (Keys.Num() != Curve.Keys.Num())
801   Возвращает false
804 Цикл — for(int32 i = 0;i<Keys.Num();++i)
806   Если (!(Keys[i] == Curve.Keys[i]))
808     Возвращает false
812 Возвращает true
```

<a id="sym-1324279"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSpline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1324280"></a>

## UE::Spline::GetDefaultSplineType

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 33 · function

```
UE::Spline::ESplineType UE::Spline::GetDefaultSplineType()
```

AST · строки 33–42

```
35 Выбор ветви — switch (GImplementation)
37   Ветка default
38   Ветка 0
38     Возвращает UE::Spline::ESplineType::Unimplemented
39   Ветка 1
39     Возвращает UE::Spline::ESplineType::LegacyTangent
40   Ветка 2
40     Возвращает UE::Spline::ESplineType::Tangent
```

<a id="sym-1324281"></a>

## FSpline::FSpline

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 50 · function

```
FSpline::FSpline()
```

AST · строки 50–57

```
52 Вызывает SetCurrentImplementation(UE::Spline::GetDefaultSplineType())
54 Ветка препроцессора — #if WITH_EDITOR
55   Записывает в PreviousImplementation значение UE::Spline::ESplineType::Unimplemented
```

<a id="sym-1324282"></a>

## FSpline::FSpline

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 59 · function

```
FSpline::FSpline(UE::Spline::ESplineType InType)
```

AST · строки 59–66

```
61 Вызывает SetCurrentImplementation(InType)
63 Ветка препроцессора — #if WITH_EDITOR
64   Записывает в PreviousImplementation значение UE::Spline::ESplineType::Unimplemented
```

<a id="sym-1324283"></a>

## FSpline::FSpline

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 68 · function

```
FSpline::FSpline(const FSpline & Other)
```

AST · строки 68–71

```
70 Записывает в *this значение Other
```

<a id="sym-1324284"></a>

## FSpline::operator =

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 73 · function

```
FSpline & FSpline::operator =(const FSpline & Other)
```

Границы Ctags · строки 73–92

```
75 Вызывает SetCurrentImplementation(Other.CurrentImplementation)
77 Выбор ветви — switch (CurrentImplementation)
79   Ветка default
80     Выходит из ближайшего цикла или switch — break;
82   Ветка UE::Spline::ESplineType::LegacyTangent
83     Записывает в *LegacySplineImpl значение *Other.LegacySplineImpl
84     Выходит из ближайшего цикла или switch — break;
86   Ветка UE::Spline::ESplineType::Tangent
87     Записывает в *Get<UE::Spline::ESplineType::Tangent>() значение *Other.Get<UE::Spline::ESplineType::Tangent>()
88     Выходит из ближайшего цикла или switch — break;
91 Возвращает *this
```

<a id="sym-1324285"></a>

## FSpline::operator =

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 94 · function

```
FSpline & FSpline::operator =(const FSplineCurves & Other)
```

Границы Ctags · строки 94–101

```
96 Вызывает SetCurrentImplementation(UE::Spline::ESplineType::Tangent)
98 Записывает в *Get<UE::Spline::ESplineType::Tangent>() значение FTangentSpline(Other)
100 Возвращает *this
```

<a id="sym-1324286"></a>

## FSpline::Evaluate

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 103 · function

```
FVector FSpline::Evaluate(float Param) const
```

AST · строки 103–118

```
105 Выбор ветви — switch (CurrentImplementation)
107   Ветка default
108     Выходит из ближайшего цикла или switch — break;
110   Ветка UE::Spline::ESplineType::LegacyTangent
111     Возвращает LegacySplineImpl->PositionCurve.Eval(Param)
113   Ветка UE::Spline::ESplineType::Tangent
114     Возвращает Get<UE::Spline::ESplineType::Tangent>()->EvaluatePosition(Param)
117 Возвращает FVector()
```

<a id="sym-1324287"></a>

## FSpline::EvaluateDerivative

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 120 · function

```
FVector FSpline::EvaluateDerivative(float Param) const
```

AST · строки 120–135

```
122 Выбор ветви — switch (CurrentImplementation)
124   Ветка default
125     Выходит из ближайшего цикла или switch — break;
127   Ветка UE::Spline::ESplineType::LegacyTangent
128     Возвращает LegacySplineImpl->PositionCurve.EvalDerivative(Param)
130   Ветка UE::Spline::ESplineType::Tangent
131     Возвращает Get<UE::Spline::ESplineType::Tangent>()->EvaluateDerivative(Param)
134 Возвращает FVector()
```

<a id="sym-1324288"></a>

## FSpline::GetParameterSpace

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 137 · function

```
UE::Geometry::FInterval1f FSpline::GetParameterSpace() const
```

AST · строки 137–158

```
139 Объявляет — using UE::Geometry::FInterval1f;
141 Выбор ветви — switch (CurrentImplementation)
143   Ветка default
144     Выходит из ближайшего цикла или switch — break;
146   Ветка UE::Spline::ESplineType::LegacyTangent
147     Если (LegacySplineImpl->PositionCurve.Points.Num() > 0)
149       Возвращает FInterval1f(LegacySplineImpl->PositionCurve.Points[0].InVal, LegacySplineImpl->PositionCurve.Points.Last().InVal)
151     Выходит из ближайшего цикла или switch — break;
153   Ветка UE::Spline::ESplineType::Tangent
154     Возвращает Get<UE::Spline::ESplineType::Tangent>()->GetParameterSpace()
157 Возвращает FInterval1f()
```

<a id="sym-1324289"></a>

## FSpline::GetNumberOfSegments

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 160 · function

```
int32 FSpline::GetNumberOfSegments() const
```

AST · строки 160–174

```
162 Выбор ветви — switch (CurrentImplementation)
164   Ветка default
165     Возвращает 0
167   Ветка UE::Spline::ESplineType::LegacyTangent
168     Возвращает LegacySplineImpl->PositionCurve.bIsLooped ? LegacySplineImpl->PositionCurve.Points.Num() : FMath::Max(LegacySplineImpl->PositionCurve.Points.Num() - 1, 0)
170   Ветка UE::Spline::ESplineType::Tangent
172     Возвращает SplineImpl->GetNumberOfSegments()
```

<a id="sym-1324290"></a>

## FSpline::Reset

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 176 · function

```
void FSpline::Reset()
```

AST · строки 176–199

```
178 Выбор ветви — switch (CurrentImplementation)
180   Ветка default
181     Выходит из ближайшего цикла или switch — break;
183   Ветка UE::Spline::ESplineType::LegacyTangent
184     Вызывает LegacySplineImpl->PositionCurve.Reset()
185     Вызывает LegacySplineImpl->PositionCurve.ClearLoopKey()
186     Вызывает LegacySplineImpl->RotationCurve.Reset()
187     Вызывает LegacySplineImpl->RotationCurve.ClearLoopKey()
188     Вызывает LegacySplineImpl->ScaleCurve.Reset()
189     Вызывает LegacySplineImpl->ScaleCurve.ClearLoopKey()
190     Вызывает LegacySplineImpl->ReparamTable.Reset()
191     Вызывает LegacySplineImpl->ReparamTable.ClearLoopKey()
192     Выходит из ближайшего цикла или switch — break;
194   Ветка UE::Spline::ESplineType::Tangent
196     Вызывает SplineImpl->Clear()
197     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324291"></a>

## FSpline::operator ==

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 201 · function

```
bool FSpline::operator ==(const FSpline & Other) const
```

AST · строки 201–223

```
203 Если (CurrentImplementation != Other.CurrentImplementation)
205   Возвращает false
208 Выбор ветви — switch (CurrentImplementation)
210   Ветка default
211     Возвращает false
213   Ветка UE::Spline::ESplineType::LegacyTangent
214     Возвращает LegacySplineImpl->PositionCurve == Other.LegacySplineImpl->PositionCurve && LegacySplineImpl->RotationCurve == Other.LegacySplineImpl->RotationCurve && LegacySplineImpl->ScaleCurve == Other.LegacySplineImpl->ScaleCurve
218   Ветка UE::Spline::ESplineType::Tangent
220     Возвращает SplineImpl->IsEqual(Other.SplineImpl.Get())
```

<a id="sym-1324292"></a>

## FSpline::operator !=

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 225 · function

```
bool FSpline::operator !=(const FSpline & Other) const
```

AST · строки 225–228

```
227 Возвращает !(*this == Other)
```

<a id="sym-1324293"></a>

## FSpline::Serialize

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 230 · function

```
bool FSpline::Serialize(FArchive & Ar)
```

AST · строки 230–249

```
232 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
239 Если (Ar.IsLoading())
241   Вызывает SerializeLoad(Ar)
243 Иначе
245   Вызывает SerializeSave(Ar)
248 Возвращает true
```

<a id="sym-1324294"></a>

## FSpline::SerializeLoad

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 251 · function

```
void FSpline::SerializeLoad(FArchive & Ar)
```

AST · строки 251–272

```
253 Объявляет — uint8 PreviousImpl;
254 Операция — Ar << PreviousImpl
256 Ветка препроцессора — #if WITH_EDITOR
257   Записывает в PreviousImplementation значение static_cast<UE::Spline::ESplineType>(PreviousImpl)
260 Вызывает SetCurrentImplementation(static_cast<UE::Spline::ESplineType>(PreviousImpl))
262 Выбор ветви — switch (CurrentImplementation)
264   Ветка default
264     Выходит из ближайшего цикла или switch — break;
266   Ветка UE::Spline::ESplineType::LegacyTangent
266     Операция — Ar << *LegacySplineImpl
266     Выходит из ближайшего цикла или switch — break;
268   Ветка UE::Spline::ESplineType::Tangent
270     Операция — Ar << *SplineImpl
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324295"></a>

## FSpline::SerializeSave

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 274 · function

```
void FSpline::SerializeSave(FArchive & Ar) const
```

AST · строки 274–289

```
276 Объявляет — uint8 CurrentImpl = static_cast<uint8>(CurrentImplementation);
277 Операция — Ar << CurrentImpl
279 Выбор ветви — switch (CurrentImplementation)
281   Ветка default
281     Выходит из ближайшего цикла или switch — break;
283   Ветка UE::Spline::ESplineType::LegacyTangent
283     Операция — Ar << *LegacySplineImpl
283     Выходит из ближайшего цикла или switch — break;
285   Ветка UE::Spline::ESplineType::Tangent
287     Операция — Ar << *SplineImpl
287     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324296"></a>

## FSpline::ExportTextItem

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 294 · function

```
bool FSpline::ExportTextItem(FString & ValueStr,FSpline const & DefaultValue,class UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

AST · строки 294–319

```
297 Объявляет — TArray<uint8> SplineWriteBuffer;
298 Объявляет — FMemoryWriter MemWriter(SplineWriteBuffer);
299 Вызывает SerializeSave(MemWriter)
301 Если (bEncodeAsHex)
303   Объявляет — FString HexStr = FString::FromHexBlob(SplineWriteBuffer.GetData(), SplineWriteBuffer.Num());
304   Записывает в ValueStr значение FString::Printf(TEXT("SplineData SplineDataLen=%d SplineData=%s\r\n"), HexStr.Len(), *HexStr)
306 Иначе
308   Объявляет — FString Base64String = FBase64::Encode(SplineWriteBuffer);
313   Вызывает Base64String.ReplaceCharInline('/', '-')
315   Записывает в ValueStr значение FString::Printf(TEXT("SplineData SplineDataLen=%d SplineData=%s\r\n"), Base64String.Len(), *Base64String)
318 Возвращает true
```

<a id="sym-1324297"></a>

## FSpline::ImportTextItem

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 321 · function

```
bool FSpline::ImportTextItem(const TCHAR * & SourceText,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 321–368

```
326 Если (FParse::Command(&SourceText, TEXT("SplineData")))
328   Объявляет — static const TCHAR SplineDataLenToken[] = TEXT("SplineDataLen=");
329   Объявляет — const TCHAR* FoundSplineDataLenStart = FCString::Strifind(SourceText, SplineDataLenToken);
330   Если (FoundSplineDataLenStart)
332     Записывает в SourceText значение FoundSplineDataLenStart + FCString::Strlen(SplineDataLenToken)
333     Объявляет — int32 SplineDataLen = FCString::Atoi(SourceText);
335     Объявляет — static const TCHAR SplineDataToken[] = TEXT("SplineData=");
336     Объявляет — const TCHAR* FoundSplineDataStart = FCString::Strifind(SourceText, SplineDataToken);
337     Если (FoundSplineDataStart)
339       Записывает в SourceText значение FoundSplineDataStart + FCString::Strlen(SplineDataToken)
340       Объявляет — FString SplineData = FString::ConstructFromPtrSize(SourceText, SplineDataLen);
343       Вызывает SplineData.ReplaceCharInline('-', '/')
345       Объявляет — TArray<uint8> SplineReadBuffer;
346       Объявляет — bool bDecoded;
348       Если (bEncodeAsHex)
350         Вызывает SplineReadBuffer.SetNum(SplineDataLen / 2)
351         Записывает в bDecoded значение FString::ToHexBlob(SplineData, SplineReadBuffer.GetData(), SplineReadBuffer.Num())
353       Иначе
355         Записывает в bDecoded значение FBase64::Decode(SplineData, SplineReadBuffer)
358       Если (bDecoded)
360         Объявляет — FMemoryReader MemReader(SplineReadBuffer);
361         Вызывает SerializeLoad(MemReader)
367 Возвращает true
```

<a id="sym-1324298"></a>

## FSpline::GetCurrentImplementation

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 370 · function

```
UE::Spline::ESplineType FSpline::GetCurrentImplementation() const
```

AST · строки 370–373

```
372 Возвращает CurrentImplementation
```

<a id="sym-1324299"></a>

## FSpline::GetPreviousImplementation

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 376 · function

```
UE::Spline::ESplineType FSpline::GetPreviousImplementation() const
```

AST · строки 376–379

```
378 Возвращает PreviousImplementation
```

<a id="sym-1324300"></a>

## FSpline::GetDefaultImplementation

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 382 · function

```
UE::Spline::ESplineType FSpline::GetDefaultImplementation()
```

Возвращает результат UE::Spline::GetDefaultSplineType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает UE::Spline::GetDefaultSplineType()
```

<a id="sym-1324301"></a>

## FSpline::SetCurrentImplementation

Source/Runtime/Engine/Private/Curves/Spline.cpp, строка 387 · function

```
void FSpline::SetCurrentImplementation(UE::Spline::ESplineType Implementation)
```

AST · строки 387–400

```
389 Записывает в CurrentImplementation значение Implementation
391 Вызывает LegacySplineImpl.Reset()
392 Вызывает SplineImpl.Reset()
394 Выбор ветви — switch (CurrentImplementation)
396   Ветка default
396     Выходит из ближайшего цикла или switch — break;
397   Ветка UE::Spline::ESplineType::LegacyTangent
397     Записывает в LegacySplineImpl значение MakeUnique<FLegacyTangentSpline>()
397     Выходит из ближайшего цикла или switch — break;
398   Ветка UE::Spline::ESplineType::Tangent
398     Записывает в SplineImpl значение MakeUnique<FTangentSpline>()
398     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324302"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTangentSpline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1324303"></a>

## GetParameterizationPolicy

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 67 · function

```
UE::Geometry::Spline::EParameterizationPolicy GetParameterizationPolicy()
```

AST · строки 67–76

```
69 Выбор ветви — switch (UE::Spline::GParameterizationPolicy)
71   Ветка default
72   Ветка 0
72     Возвращает UE::Geometry::Spline::EParameterizationPolicy::Uniform
73   Ветка 1
73     Возвращает UE::Geometry::Spline::EParameterizationPolicy::ChordLength
74   Ветка 2
74     Возвращает UE::Geometry::Spline::EParameterizationPolicy::Centripetal
```

<a id="sym-1324304"></a>

## ConvertInterpCurveModeToTangentMode

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 81 · function

```
UE::Geometry::Spline::ETangentMode ConvertInterpCurveModeToTangentMode(EInterpCurveMode Mode)
```

AST · строки 81–101

```
83 Выбор ветви — switch (Mode)
85   Ветка CIM_Linear
86     Возвращает UE::Geometry::Spline::ETangentMode::LegacyLinear
87   Ветка CIM_CurveAuto
88     Возвращает UE::Geometry::Spline::ETangentMode::LegacyAuto
89   Ветка CIM_Constant
90     Возвращает UE::Geometry::Spline::ETangentMode::Constant
91   Ветка CIM_CurveUser
92     Возвращает UE::Geometry::Spline::ETangentMode::User
93   Ветка CIM_CurveBreak
94     Возвращает UE::Geometry::Spline::ETangentMode::Broken
95   Ветка CIM_CurveAutoClamped
96     Возвращает UE::Geometry::Spline::ETangentMode::LegacyAutoClamped
97   Ветка CIM_Unknown
98   Ветка default
99     Возвращает UE::Geometry::Spline::ETangentMode::Unknown
```

<a id="sym-1324305"></a>

## ConvertTangentModeToInterpCurveMode

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 106 · function

```
EInterpCurveMode ConvertTangentModeToInterpCurveMode(UE::Geometry::Spline::ETangentMode Mode)
```

AST · строки 106–129

```
108 Выбор ветви — switch (Mode)
110   Ветка UE::Geometry::Spline::ETangentMode::LegacyLinear
111   Ветка UE::Geometry::Spline::ETangentMode::Linear
112     Возвращает CIM_Linear
113   Ветка UE::Geometry::Spline::ETangentMode::Auto
114   Ветка UE::Geometry::Spline::ETangentMode::LegacyAuto
115     Возвращает CIM_CurveAuto
116   Ветка UE::Geometry::Spline::ETangentMode::Constant
117     Возвращает CIM_Constant
118   Ветка UE::Geometry::Spline::ETangentMode::User
119     Возвращает CIM_CurveUser
120   Ветка UE::Geometry::Spline::ETangentMode::Broken
121     Возвращает CIM_CurveBreak
122   Ветка UE::Geometry::Spline::ETangentMode::AutoClamped
123   Ветка UE::Geometry::Spline::ETangentMode::LegacyAutoClamped
124     Возвращает CIM_CurveAutoClamped
125   Ветка UE::Geometry::Spline::ETangentMode::Unknown
126   Ветка default
127     Возвращает CIM_Unknown
```

<a id="sym-1324306"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 131 · function

```
FTangentSpline::FTangentSpline()
```

AST · строки 131–141

```
135 Объявляет — UE::Geometry::Spline::TTangentBezierSpline<float> AutoRegister;
137 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName)
138 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName)
140 Вызывает ValidateRotScale()
```

<a id="sym-1324307"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 143 · function

```
FTangentSpline::FTangentSpline(const FTangentSpline & Other)
```

AST · строки 143–148

```
145 Записывает в *this значение Other
147 Вызывает ValidateRotScale()
```

<a id="sym-1324308"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 150 · function

```
FTangentSpline::FTangentSpline(const FLegacyTangentSpline & Other)
```

AST · строки 150–204

```
152 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName)
153 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName)
155 Объявляет — TArray<FTangentBezierControlPoint> Points;
156 Объявляет — TArray<float> Parameters;
157 Цикл — for (int32 Idx = 0; Idx < Other.PositionCurve.Points.Num(); Idx++)
159   Объявляет — const FInterpCurvePoint<FVector>& Position = Other.PositionCurve.Points[Idx];
161   Объявляет — FTangentBezierControlPoint& Point = Points.AddDefaulted_GetRef();
162   Записывает в Point.Position значение Position.OutVal
163   Записывает в Point.TangentIn значение Position.ArriveTangent
164   Записывает в Point.TangentOut значение Position.LeaveTangent
165   Записывает в Point.TangentMode значение ConvertInterpCurveModeToTangentMode(Position.InterpMode)
167   Вызывает Parameters.Add(Position.InVal)
171 Вызывает GetSpline().SetPoints(Points, UE::Geometry::Spline::EParameterizationPolicy::Uniform)
172 Вызывает SetParameters(Parameters)
174 Вызывает ResetRotation()
175 Вызывает ResetScale()
176 Цикл — for (int32 Idx = 0; Idx < Other.PositionCurve.Points.Num(); Idx++)
178   Если (Other.RotationCurve.Points.IsValidIndex(Idx))
180     Вызывает SetAttributeValue<FQuat>(RotationAttrName, Other.RotationCurve.Points[Idx].OutVal, Idx)
183   Если (Other.ScaleCurve.Points.IsValidIndex(Idx))
185     Вызывает SetAttributeValue<FVector>(ScaleAttrName, Other.ScaleCurve.Points[Idx].OutVal, Idx)
188 Вызывает ValidateRotScale()
190 Объявляет — FUpdateSplineParams UpdateParams;
191 Записывает в UpdateParams.bClosedLoop значение Other.PositionCurve.bIsLooped
197 Если (Other.PositionCurve.bIsLooped && Other.PositionCurve.Points.Num() > 0 && Other.PositionCurve.LoopKeyOffset > 0.0f && Other.PositionCurve.LoopKeyOffset != 1.f)
199   Записывает в UpdateParams.bLoopPositionOverride значение true
200   Записывает в UpdateParams.LoopPosition значение Other.PositionCurve.Points.Last().InVal + Other.PositionCurve.LoopKeyOffset
203 Вызывает UpdateSpline(UpdateParams)
```

<a id="sym-1324309"></a>

## FTangentSpline::FTangentSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 206 · function

```
FTangentSpline::FTangentSpline(const FSplineCurves & Other)
```

AST · строки 206–275

```
208 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName)
209 Вызывает CreateAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName)
211 Объявляет — TArray<FTangentBezierControlPoint> Points;
212 Объявляет — TArray<float> Parameters;
213 Цикл — for (int32 Idx = 0; Idx < Other.Position.Points.Num(); Idx++)
215   Объявляет — const FInterpCurvePoint<FVector>& Position = Other.Position.Points[Idx];
217   Объявляет — FTangentBezierControlPoint& Point = Points.AddDefaulted_GetRef();
218   Записывает в Point.Position значение Position.OutVal
219   Записывает в Point.TangentIn значение Position.ArriveTangent
220   Записывает в Point.TangentOut значение Position.LeaveTangent
221   Записывает в Point.TangentMode значение ConvertInterpCurveModeToTangentMode(Position.InterpMode)
223   Вызывает Parameters.Add(Position.InVal)
227 Вызывает GetSpline().SetPoints(Points, UE::Geometry::Spline::EParameterizationPolicy::Uniform)
228 Вызывает SetParameters(Parameters)
230 Вызывает ResetRotation()
231 Вызывает ResetScale()
232 Цикл — for (int32 Idx = 0; Idx < Other.Position.Points.Num(); Idx++)
234   Объявляет — FQuat Rotation = FQuat::Identity;
235   Если (Other.Rotation.Points.IsValidIndex(Idx))
237     Записывает в Rotation значение Other.Rotation.Points[Idx].OutVal
239   Иначе
241     Вызывает UE_LOGF(LogTangentSpline, Warning, "Number of rotation values (%d) different than the number of position values (%d)!", Other.Rotation.Points.Num(), Other.Position.Points.Num())
244   Объявляет — FVector Scale = FVector::OneVector;
245   Если (Other.Scale.Points.IsValidIndex(Idx))
247     Записывает в Scale значение Other.Scale.Points[Idx].OutVal
249   Иначе
251     Вызывает UE_LOGF(LogTangentSpline, Warning, "Number of scale values (%d) different than the number of position values (%d)!", Other.Scale.Points.Num(), Other.Position.Points.Num())
254   Вызывает SetAttributeValue<FQuat>(RotationAttrName, Rotation, Idx)
255   Вызывает SetAttributeValue<FVector>(ScaleAttrName, Scale, Idx)
257 Вызывает ValidateRotScale()
259 Объявляет — FUpdateSplineParams UpdateParams;
260 Записывает в UpdateParams.bClosedLoop значение Other.Position.bIsLooped
266 Если (Other.Position.bIsLooped && Other.Position.Points.Num() > 0 && Other.Position.LoopKeyOffset > 0.0f && Other.Position.LoopKeyOffset != 1.f)
268   Записывает в UpdateParams.bLoopPositionOverride значение true
269   Записывает в UpdateParams.LoopPosition значение Other.Position.Points.Last().InVal + Other.Position.LoopKeyOffset
272 Вызывает UpdateSpline(UpdateParams)
274 Записывает в Version значение Other.Version
```

<a id="sym-1324310"></a>

## FTangentSpline::operator =

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 278 · function

```
FTangentSpline & FTangentSpline::operator =(const FTangentSpline & Other)
```

Границы Ctags · строки 278–291

```
280 Если (this != &Other)
282   Вызывает TMultiSpline::operator=(Other)
283   Записывает в PositionCurve значение Other.PositionCurve
284   Записывает в RotationCurve значение Other.RotationCurve
285   Записывает в ScaleCurve значение Other.ScaleCurve
286   Записывает в ReparamStepsPerSegment значение Other.ReparamStepsPerSegment
287   Записывает в Version значение Other.Version
290 Возвращает *this
```

<a id="sym-1324311"></a>

## FTangentSpline::operator !=

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 293 · function

```
bool FTangentSpline::operator !=(const FTangentSpline & Other) const
```

AST · строки 293–296

```
295 Возвращает !(*this == Other)
```

<a id="sym-1324312"></a>

## FTangentSpline::IsNearlyEqual

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 298 · function

```
bool FTangentSpline::IsNearlyEqual(const FTangentSpline & Other,const float RelativeTolerance,const float AbsoluteTolerance) const
```

AST · строки 298–419

```
300 Объявляет — const int32 NumPoints = GetNumberOfPoints();
301 Если (Other.GetNumberOfPoints() != NumPoints)
303   Возвращает false
306 Цикл — for (int32 PointIdx = 0; PointIdx < NumPoints; ++PointIdx)
308   Объявляет — const FVector Location = GetLocation(PointIdx);
309   Объявляет — const FVector OtherLocation = Other.GetLocation(PointIdx);
310   Объявляет — const float LocationMagDelta = (Location - OtherLocation).Length();
311   Объявляет — const float LocationMagTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(Location.Length(), OtherLocation.Length()));
312   Если (LocationMagDelta > LocationMagTolerance)
314     Возвращает false
317   Объявляет — const FVector InTangent = GetInTangent(PointIdx);
318   Объявляет — const FVector OtherInTangent = Other.GetInTangent(PointIdx);
319   Объявляет — const float InTangentDelta = (InTangent - OtherInTangent).Length();
320   Объявляет — const float InTangentTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(InTangent.Length(), OtherInTangent.Length()));
321   Если (InTangentDelta > InTangentTolerance)
323     Возвращает false
326   Объявляет — const FVector OutTangent = GetOutTangent(PointIdx);
327   Объявляет — const FVector OtherOutTangent = Other.GetOutTangent(PointIdx);
328   Объявляет — const float OutTangentDelta = (OutTangent - OtherOutTangent).Length();
329   Объявляет — const float OutTangentTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(OutTangent.Length(), OtherOutTangent.Length()));
330   Если (OutTangentDelta > OutTangentTolerance)
332     Возвращает false
335   Объявляет — const FQuat Rotation = GetRotation(PointIdx);
336   Объявляет — const FQuat OtherRotation = Other.GetRotation(PointIdx);
337   Объявляет — const FQuat OtherRotationNeg = FQuat(-OtherRotation.X, -OtherRotation.Y, -OtherRotation.Z, -OtherRotation.W);
339   Объявляет — auto QuatComponentsNearlyEqual = [AbsoluteTolerance, RelativeTolerance](const FQuat& A, const FQuat& B) { const float DX = FMath::Abs(A.X - B.X); const float TX = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.X), FMath::Abs(B.X))); if (DX > TX) return false; const float DY = FMath::Abs(A.Y - B.Y); const float TY = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.Y), FMath::Abs(B.Y))); if (DY > TY) return false; const float DZ = FMath::Abs(A.Z - B.Z); const float TZ = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.Z), FMath::Abs(B.Z))); if (DZ > TZ) return false; const float DW = FMath::Abs(A.W - B.W); const float TW = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.W), FMath::Abs(B.W))); return DW <= TW; };
358   Если (!QuatComponentsNearlyEqual(Rotation, OtherRotation) && !QuatComponentsNearlyEqual(Rotation, OtherRotationNeg))
360     Возвращает false
363   Объявляет — const FVector Scale = GetScale(PointIdx);
364   Объявляет — const FVector OtherScale = Other.GetScale(PointIdx);
365   Объявляет — const float ScaleMagDelta = (Scale - OtherScale).Length();
366   Объявляет — const float ScaleMagTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(Scale.Length(), OtherScale.Length()));
367   Если (ScaleMagDelta > ScaleMagTolerance)
369     Возвращает false
372   Объявляет — const float Parameter = GetParameterAtIndex(PointIdx);
373   Объявляет — const float OtherParameter = Other.GetParameterAtIndex(PointIdx);
374   Объявляет — const float ParameterDelta = FMath::Abs(Parameter - OtherParameter);
375   Объявляет — const float ParameterTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(Parameter), FMath::Abs(OtherParameter)));
376   Если (ParameterDelta > ParameterTolerance)
378     Возвращает false
382 Объявляет — const TArray<FName> OtherFloatChannelNames = Other.GetAttributeChannelNamesByValueType<float>();
383 Перебор — for (const FName& FloatChannelName : GetAttributeChannelNamesByValueType<float>())
385   Если (!OtherFloatChannelNames.Contains(FloatChannelName))
387     Возвращает false
390   Объявляет — const int32 NumFloatChannelPoints = NumAttributeValues<float>(FloatChannelName);
391   Если (Other.NumAttributeValues<float>(FloatChannelName) != NumFloatChannelPoints)
393     Возвращает false
396   Цикл — for (int32 FloatChannelIdx = 0; FloatChannelIdx < NumFloatChannelPoints; ++FloatChannelIdx)
398     Объявляет — const float FloatChannelValue = GetAttributeValue<float>(FloatChannelName, FloatChannelIdx);
399     Объявляет — const float OtherFloatChannelValue = Other.GetAttributeValue<float>(FloatChannelName, FloatChannelIdx);
400     Объявляет — const float FloatChannelDelta = FMath::Abs(FloatChannelValue - OtherFloatChannelValue);
401     Объявляет — const float FloatChannelTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(FloatChannelValue), FMath::Abs(OtherFloatChannelValue)));
402     Если (FloatChannelDelta > FloatChannelTolerance)
404       Возвращает false
407     Объявляет — const float FloatChannelParameter = GetAttributeParameter<float>(FloatChannelName, FloatChannelIdx);
408     Объявляет — const float OtherFloatChannelParameter = Other.GetAttributeParameter<float>(FloatChannelName, FloatChannelIdx);
409     Объявляет — const float ParameterDelta = FMath::Abs(FloatChannelParameter - OtherFloatChannelParameter);
410     Объявляет — const float ParameterTolerance = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(FloatChannelParameter), FMath::Abs(OtherFloatChannelParameter)));
411     Если (ParameterDelta > ParameterTolerance)
413       Возвращает false
418 Возвращает true
```

<a id="sym-1324313"></a>

## FTangentSpline::IsNearlyEqual::__anona5fbbc080102

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 340 · function

```
FTangentSpline::IsNearlyEqual::__anona5fbbc080102(const FQuat& A, const FQuat& B)
```

Лямбда AST · строки 340–356

```
339 Захват лямбды — [AbsoluteTolerance, RelativeTolerance]
341 Объявляет — const float DX = FMath::Abs(A.X - B.X);
342 Объявляет — const float TX = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.X), FMath::Abs(B.X)));
343 Если (DX > TX)
343   Возвращает false
345 Объявляет — const float DY = FMath::Abs(A.Y - B.Y);
346 Объявляет — const float TY = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.Y), FMath::Abs(B.Y)));
347 Если (DY > TY)
347   Возвращает false
349 Объявляет — const float DZ = FMath::Abs(A.Z - B.Z);
350 Объявляет — const float TZ = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.Z), FMath::Abs(B.Z)));
351 Если (DZ > TZ)
351   Возвращает false
353 Объявляет — const float DW = FMath::Abs(A.W - B.W);
354 Объявляет — const float TW = FMath::Max(AbsoluteTolerance, RelativeTolerance * FMath::Max(FMath::Abs(A.W), FMath::Abs(B.W)));
355 Возвращает DW <= TW
```

<a id="sym-1324314"></a>

## FTangentSpline::Serialize

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 421 · function

```
bool FTangentSpline::Serialize(FArchive & Ar)
```

AST · строки 421–433

```
423 Вызывает TMultiSpline::Serialize(Ar)
424 Операция — Ar << ReparamStepsPerSegment
426 Если (Ar.IsLoading())
429   Вызывает RebuildLegacyCurves()
432 Возвращает true
```

<a id="sym-1324315"></a>

## FTangentSpline::GetSegmentLength

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 435 · function

```
float FTangentSpline::GetSegmentLength(const int32 Index,const float Param,const FVector & Scale3D) const
```

AST · строки 435–494

```
437 Объявляет — const int32 NumPoints = GetNumberOfPoints();
438 Объявляет — const int32 LastPoint = NumPoints - 1;
440 Вызывает check(Index >= 0 && ((IsClosedLoop() && Index < NumPoints) || (!IsClosedLoop() && Index < LastPoint)))
441 Вызывает check(Param >= 0.0f && Param <= 1.0f)
449 Операция — struct FLegendreGaussCoefficient { float Abscissa; float Weight; }
455 Объявляет — static const FLegendreGaussCoefficient LegendreGaussCoefficients[] = { { 0.0f, 0.5688889f }, { -0.5384693f, 0.47862867f }, { 0.5384693f, 0.47862867f }, { -0.90617985f, 0.23692688f }, { 0.90617985f, 0.23692688f } };
464 Объявляет — const auto& P0 = GetSpline().GetValue(Index);
465 Объявляет — const auto& T0 = GetSpline().GetTangentOut(Index);
466 Объявляет — const auto& P1 = GetSpline().GetValue(Index == LastPoint ? 0 : Index + 1);
467 Объявляет — const auto& T1 = GetSpline().GetTangentIn(Index == LastPoint ? 0 : Index + 1);
470 Если (GetSpline().GetTangentModes()[Index] == UE::Geometry::Spline::ETangentMode::Linear || GetSpline().GetTangentModes()[Index] == UE::Geometry::Spline::ETangentMode::LegacyLinear)
473   Возвращает ((P1 - P0) * Scale3D).Size() * Param
477 Объявляет — const FVector Coeff1 = ((P0 - P1) * 2.0f + T0 + T1) * 3.0f;
478 Объявляет — const FVector Coeff2 = (P1 - P0) * 6.0f - T0 * 4.0f - T1 * 2.0f;
479 Объявляет — const FVector Coeff3 = T0;
481 Объявляет — const float HalfParam = Param * 0.5f;
483 Объявляет — float Length = 0.0f;
484 Перебор — for (const auto& LegendreGaussCoefficient : LegendreGaussCoefficients)
487   Объявляет — const float Alpha = HalfParam * (1.0f + LegendreGaussCoefficient.Abscissa);
488   Объявляет — const FVector Derivative = ((Coeff1 * Alpha + Coeff2) * Alpha + Coeff3) * Scale3D;
489   Обновляет Length операцией += с Derivative.Size() * LegendreGaussCoefficient.Weight
491 Обновляет Length операцией *= с HalfParam
493 Возвращает Length
```

<a id="sym-1324316"></a>

## FTangentSpline::GetSplineLength

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 496 · function

```
float FTangentSpline::GetSplineLength() const
```

AST · строки 496–501

```
499 Объявляет — const float MaxParameter = GetParameterSpace().Max;
500 Возвращает GetDistanceAtParameter(MaxParameter)
```

<a id="sym-1324317"></a>

## FTangentSpline::SetClosedLoop

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 503 · function

```
void FTangentSpline::SetClosedLoop(bool bInClosedLoop)
```

Передаёт управление SetClosedLoop с аргументами bInClosedLoop, true. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает SetClosedLoop(bInClosedLoop, true)
```

<a id="sym-1324318"></a>

## FTangentSpline::SetClosedLoop

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 508 · function

```
void FTangentSpline::SetClosedLoop(bool bInClosedLoop,bool bUpdateSpline)
```

AST · строки 508–535

```
510 Если (bInClosedLoop == GetSpline().IsClosedLoop())
512   Завершает вызов без значения
514 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTangentSpline::SetClosedLoop)
516 Вызывает MarkReparamTableDirty()
517 Вызывает MarkLegacyCurvesDirty()
519 Вызывает GetSpline().SetClosedLoop(bInClosedLoop)
521 Если (UE::Geometry::Spline::TTangentBezierSpline<FVector>* ScaleChild = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName))
523   Вызывает ScaleChild->SetClosedLoop(bInClosedLoop)
526 Если (UE::Geometry::Spline::TTangentBezierSpline<FQuat>* RotChild = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName))
528   Вызывает RotChild->SetClosedLoop(bInClosedLoop)
531 Если (bUpdateSpline)
533   Вызывает UpdateSpline()
```

<a id="sym-1324319"></a>

## FTangentSpline::Reset

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 537 · function

```
void FTangentSpline::Reset()
```

AST · строки 537–547

```
539 Вызывает Clear()
540 Вызывает GetSpline().SetTangentModes(TArray<UE::Geometry::Spline::ETangentMode>())
541 Вызывает PositionCurve.Reset()
542 Вызывает RotationCurve.Reset()
543 Вызывает ScaleCurve.Reset()
545 Вызывает MarkReparamTableDirty()
546 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324320"></a>

## FTangentSpline::ResetRotation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 549 · function

```
void FTangentSpline::ResetRotation()
```

AST · строки 549–565

```
551 Вызывает ClearAttributeChannel(RotationAttrName)
553 Цикл — for (int32 Idx = 0; Idx < GetNumberOfPoints(); Idx++)
555   Вызывает AddAttributeValue<FQuat>(RotationAttrName, FQuat::Identity, static_cast<float>(Idx))
558 Вызывает SetAttributeChannelRange(RotationAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
559 Если (UE::Geometry::Spline::TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName))
561   Вызывает RotSpline->SetKnotVector(GetSpline().GetKnotVector())
564 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324321"></a>

## FTangentSpline::ResetScale

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 567 · function

```
void FTangentSpline::ResetScale()
```

AST · строки 567–583

```
569 Вызывает ClearAttributeChannel(ScaleAttrName)
571 Цикл — for (int32 Idx = 0; Idx < GetNumberOfPoints(); Idx++)
573   Вызывает AddAttributeValue<FVector>(ScaleAttrName, FVector::OneVector, static_cast<float>(Idx))
576 Вызывает SetAttributeChannelRange(ScaleAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
577 Если (UE::Geometry::Spline::TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName))
579   Вызывает ScaleSpline->SetKnotVector(GetSpline().GetKnotVector())
582 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324322"></a>

## FTangentSpline::AddPoint

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 585 · function

```
void FTangentSpline::AddPoint(const FSplinePoint & Point)
```

AST с фрагментами · строки 585–674

```
587 Объявляет — using namespace UE::Geometry::Spline;
589 Вызывает ValidateRotScale()
590 Операция — ON_SCOPE_EXIT { SetAttributeChannelRange(ScaleAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
593 Вызывает SetAttributeChannelRange(RotationAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
594 Вызывает ValidateRotScale()
```

<a id="sym-1324323"></a>

## FTangentSpline::InsertPoint

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 676 · function

```
void FTangentSpline::InsertPoint(const FSplinePoint & Point,int32 Index)
```

AST с фрагментами · строки 676–775

```
678 Объявляет — using namespace UE::Geometry::Spline;
680 Объявляет — const int32 NumPoints = GetNumberOfPoints();
683 Если (Index < 0 || Index > NumPoints)
685   Завершает вызов без значения
688 Вызывает ValidateRotScale()
689 Операция — ON_SCOPE_EXIT { SetAttributeChannelRange(ScaleAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
692 Вызывает SetAttributeChannelRange(RotationAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
693 Вызывает ValidateRotScale()
```

<a id="sym-1324324"></a>

## FTangentSpline::GetPoint

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 777 · function

```
FSplinePoint FTangentSpline::GetPoint(int32 Index) const
```

AST · строки 777–796

```
779 Объявляет — FSplinePoint Point;
781 Если (Index < 0 || Index >= GetNumberOfPoints())
783   Возвращает Point
786 Записывает в Point.InputKey значение GetParameterAtIndex(Index)
787 Записывает в Point.Position значение GetSpline().GetValue(Index)
788 Записывает в Point.ArriveTangent значение GetSpline().GetTangentIn(Index)
789 Записывает в Point.LeaveTangent значение GetSpline().GetTangentOut(Index)
790 Записывает в Point.Rotation значение GetAttributeValue<FQuat>(RotationAttrName, Index).Rotator()
791 Записывает в Point.Scale значение GetAttributeValue<FVector>(ScaleAttrName, Index)
792 Объявляет — EInterpCurveMode InterpCurveMode = ConvertTangentModeToInterpCurveMode(GetSpline().GetTangentModes()[Index]);
793 Записывает в Point.Type значение ConvertInterpCurveModeToSplinePointType(InterpCurveMode)
795 Возвращает Point
```

<a id="sym-1324325"></a>

## FTangentSpline::RemovePoint

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 799 · function

```
void FTangentSpline::RemovePoint(int32 Index)
```

AST с фрагментами · строки 799–834

```
801 Объявляет — using namespace UE::Geometry::Spline;
803 Вызывает ValidateRotScale()
804 Операция — ON_SCOPE_EXIT { SetAttributeChannelRange(ScaleAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
807 Вызывает SetAttributeChannelRange(RotationAttrName, FInterval1f(0.f, 1.f), EMappingRangeSpace::Normalized)
809 Вызывает ValidateRotScale()
```

<a id="sym-1324326"></a>

## FTangentSpline::GetNumberOfPoints

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 836 · function

```
int32 FTangentSpline::GetNumberOfPoints() const
```

AST · строки 836–839

```
838 Возвращает GetSpline().GetNumPoints()
```

<a id="sym-1324327"></a>

## FTangentSpline::SetLocation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 841 · function

```
void FTangentSpline::SetLocation(int32 Index,const FVector & InLocation)
```

AST · строки 841–852

```
843 Если (Index < 0 || Index >= GetNumberOfPoints())
845   Завершает вызов без значения
848 Вызывает GetSpline().ModifyPoint(Index, { InLocation, GetSpline().GetTangentIn(Index), GetSpline().GetTangentOut(Index), GetSpline().GetTangentMode(Index) })
850 Вызывает MarkReparamTableDirty()
851 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324328"></a>

## FTangentSpline::GetLocation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 854 · function

```
FVector FTangentSpline::GetLocation(const int32 Index) const
```

AST · строки 854–862

```
856 Если (Index < 0 || Index >= GetNumberOfPoints())
858   Возвращает FVector()
861 Возвращает GetSpline().GetValue(Index)
```

<a id="sym-1324329"></a>

## FTangentSpline::SetInTangent

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 864 · function

```
void FTangentSpline::SetInTangent(const int32 Index,const FVector & InTangent)
```

AST · строки 864–876

```
866 Если (Index < 0 || Index >= GetNumberOfPoints())
868   Завершает вызов без значения
871 Вызывает GetSpline().SetPointTangentMode(Index, UE::Geometry::Spline::ETangentMode::User)
872 Вызывает GetSpline().SetTangentIn(Index, InTangent)
874 Вызывает MarkReparamTableDirty()
875 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324330"></a>

## FTangentSpline::GetInTangent

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 878 · function

```
FVector FTangentSpline::GetInTangent(const int32 Index) const
```

AST · строки 878–886

```
880 Если (Index < 0 || Index >= GetNumberOfPoints())
882   Возвращает FVector()
885 Возвращает GetSpline().GetTangentIn(Index)
```

<a id="sym-1324331"></a>

## FTangentSpline::SetOutTangent

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 888 · function

```
void FTangentSpline::SetOutTangent(const int32 Index,const FVector & OutTangent)
```

AST · строки 888–900

```
890 Если (Index < 0 || Index >= GetNumberOfPoints())
892   Завершает вызов без значения
895 Вызывает GetSpline().SetPointTangentMode(Index, UE::Geometry::Spline::ETangentMode::User)
896 Вызывает GetSpline().SetTangentOut(Index, OutTangent)
898 Вызывает MarkReparamTableDirty()
899 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324332"></a>

## FTangentSpline::GetOutTangent

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 902 · function

```
FVector FTangentSpline::GetOutTangent(const int32 Index) const
```

AST · строки 902–910

```
904 Если (Index < 0 || Index >= GetNumberOfPoints())
906   Возвращает FVector()
909 Возвращает GetSpline().GetTangentOut(Index)
```

<a id="sym-1324333"></a>

## FTangentSpline::SetRotation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 912 · function

```
void FTangentSpline::SetRotation(int32 Index,const FQuat & InRotation)
```

AST · строки 912–924

```
914 Если (Index < 0 || Index >= GetNumberOfPoints())
916   Завершает вызов без значения
919 Вызывает ValidateRotScale()
921 Вызывает SetAttributeValue<FQuat>(RotationAttrName, InRotation, Index)
923 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324334"></a>

## FTangentSpline::GetRotation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 926 · function

```
FQuat FTangentSpline::GetRotation(const int32 Index) const
```

AST · строки 926–934

```
928 Если (Index < 0 || Index >= GetNumberOfPoints())
930   Возвращает FQuat::Identity
933 Возвращает GetAttributeValue<FQuat>(RotationAttrName, Index)
```

<a id="sym-1324335"></a>

## FTangentSpline::SetScale

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 936 · function

```
void FTangentSpline::SetScale(int32 Index,const FVector & InScale)
```

AST · строки 936–948

```
938 Если (Index < 0 || Index >= GetNumberOfPoints())
940   Завершает вызов без значения
943 Вызывает ValidateRotScale()
945 Вызывает SetAttributeValue<FVector>(ScaleAttrName, InScale, Index)
947 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324336"></a>

## FTangentSpline::GetScale

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 950 · function

```
FVector FTangentSpline::GetScale(const int32 Index) const
```

AST · строки 950–958

```
952 Если (Index < 0 || Index >= GetNumberOfPoints())
954   Возвращает FVector::OneVector
957 Возвращает GetAttributeValue<FVector>(ScaleAttrName, Index)
```

<a id="sym-1324337"></a>

## FTangentSpline::SetSplinePointType

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 960 · function

```
void FTangentSpline::SetSplinePointType(int32 Index,EInterpCurveMode Type)
```

AST · строки 960–971

```
962 Если (Index < 0 || Index >= GetNumberOfPoints())
964   Завершает вызов без значения
967 Вызывает GetSpline().SetPointTangentMode(Index, ConvertInterpCurveModeToTangentMode(Type))
969 Вызывает MarkReparamTableDirty()
970 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324338"></a>

## FTangentSpline::GetSplinePointType

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 973 · function

```
EInterpCurveMode FTangentSpline::GetSplinePointType(int32 Index) const
```

AST · строки 973–981

```
975 Если (Index < 0 || Index >= GetNumberOfPoints())
977   Возвращает CIM_Unknown
980 Возвращает ConvertTangentModeToInterpCurveMode(GetSpline().GetTangentMode(Index))
```

<a id="sym-1324339"></a>

## FTangentSpline::Reparameterize

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 983 · function

```
void FTangentSpline::Reparameterize()
```

AST · строки 983–986

```
985 Вызывает Reparameterize(GetParameterizationPolicy())
```

<a id="sym-1324340"></a>

## FTangentSpline::Reparameterize

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 988 · function

```
void FTangentSpline::Reparameterize(UE::Geometry::Spline::EParameterizationPolicy ParameterizationPolicy)
```

AST · строки 988–1015

```
990 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTangentSpline::Reparameterize)
992 Объявляет — using namespace UE::Geometry::Spline;
996 Вызывает GetSpline().Reparameterize(ParameterizationPolicy)
997 Вызывает GetSpline().UpdateTangents()
999 Объявляет — const TArray<FKnot> NewKnotVector = GetSpline().GetKnotVector();
1001 Если (TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<TTangentBezierSpline<FVector>>(ScaleAttrName))
1003   Вызывает ScaleSpline->SetKnotVector(NewKnotVector)
1004   Вызывает ScaleSpline->UpdateTangents()
1007 Если (TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<TTangentBezierSpline<FQuat>>(RotationAttrName))
1009   Вызывает RotSpline->SetKnotVector(NewKnotVector)
1010   Вызывает RotSpline->UpdateTangents()
1013 Вызывает MarkReparamTableDirty()
1014 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324341"></a>

## FTangentSpline::SetParameterAtIndex

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1017 · function

```
bool FTangentSpline::SetParameterAtIndex(int32 Index,float Parameter)
```

AST · строки 1017–1086

```
1019 Объявляет — const int32 NumPoints = GetNumberOfPoints();
1021 Если (Index < 0 || Index >= NumPoints)
1023   Возвращает false
1026 Объявляет — auto ExecuteSetParameter = [this, Index, Parameter]() { GetSpline().SetParameter(Index, Parameter); if (UE::Geometry::Spline::TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName)) { RotSpline->SetParameter(Index, Parameter); } if (UE::Geometry::Spline::TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName)) { ScaleSpline->SetParameter(Index, Parameter); } };
1041 Объявляет — const float CurrentPointParameter = GetParameterAtIndex(Index);
1044 Если (Parameter == CurrentPointParameter)
1046   Возвращает true
1050 Если (NumPoints == 1)
1052   Вызывает ExecuteSetParameter()
1053   Возвращает true
1056 Объявляет — const int32 PreviousIndex = Index > 0 ? Index - 1 : INDEX_NONE;
1057 Если (PreviousIndex != INDEX_NONE)
1059   Объявляет — const float PreviousPointParameter = GetParameterAtIndex(PreviousIndex);
1062   Если (Parameter <= PreviousPointParameter)
1064     Возвращает false
1068 Объявляет — const int32 NextIndex = Index < NumPoints - 1 ? Index + 1 : INDEX_NONE;
1069 Если (NextIndex != INDEX_NONE)
1071   Объявляет — const float NextPointParameter = GetParameterAtIndex(NextIndex);
1074   Если (Parameter >= NextPointParameter)
1076     Возвращает false
1080 Вызывает ExecuteSetParameter()
1082 Вызывает MarkReparamTableDirty()
1083 Вызывает MarkLegacyCurvesDirty()
1085 Возвращает true
```

<a id="sym-1324342"></a>

## FTangentSpline::SetParameterAtIndex::__anona5fbbc080202

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1027 · function

```
FTangentSpline::SetParameterAtIndex::__anona5fbbc080202()
```

Лямбда AST · строки 1027–1039

```
1026 Захват лямбды — [this, Index, Parameter]
1028 Вызывает GetSpline().SetParameter(Index, Parameter)
1030 Если (UE::Geometry::Spline::TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName))
1032   Вызывает RotSpline->SetParameter(Index, Parameter)
1035 Если (UE::Geometry::Spline::TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName))
1037   Вызывает ScaleSpline->SetParameter(Index, Parameter)
```

<a id="sym-1324343"></a>

## FTangentSpline::SetParameters

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1088 · function

```
bool FTangentSpline::SetParameters(const TArray<float> & InParameters)
```

AST с фрагментами · строки 1088–1153

```
1090 Объявляет — using namespace UE::Geometry::Spline;
1092 Объявляет — const int32 NumPoints = GetNumberOfPoints();
1094 Если (InParameters.Num() != NumPoints)
1096   Вызывает UE_LOGF(LogTangentSpline, Warning, "SetParameters must be provided an array equal in size to the current number of points!")
1097   Возвращает false
1100 Объявляет — TArray<FKnot> Knots;
1102 Объявляет — auto IsEndpoint = [this, NumPoints](const int32 PointIdx) -> bool { // If we are closed, there are no endpoints. if (IsClosedLoop() && NumPoints >= 2) { return false; } // If we are open and the first or last point, we are an endpoint. return PointIdx == 0 || PointIdx == NumPoints - 1; };
1114 Цикл — for (int32 ParameterIdx = 0; ParameterIdx < InParameters.Num(); ++ParameterIdx)
1116   Если (ParameterIdx > 0)
1119     Если (InParameters[ParameterIdx] <= InParameters[ParameterIdx - 1])
1121       Возвращает false
1125   Вызывает Knots.Emplace(InParameters[ParameterIdx], IsEndpoint(ParameterIdx) ? 4 : 3)
1129 Если (IsClosedLoop() && NumPoints >= 2)
1131   Объявляет — const float OldClosingSegmentKnotDelta = GetSpline().GetSegmentParameterRange(GetNumberOfSegments() - 1).Length();
1133   Записывает в Knots.Last().Multiplicity значение 3
1134   Вызывает Knots.Emplace(Knots.Last().Value + OldClosingSegmentKnotDelta, 3)
1137 Вызывает GetSpline().SetKnotVector(Knots)
1139 Если (TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<TTangentBezierSpline<FVector>>(ScaleAttrName))
1141   Вызывает ScaleSpline->SetKnotVector(Knots)
1144 Если (TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<TTangentBezierSpline<FQuat>>(RotationAttrName))
1146   Вызывает RotSpline->SetKnotVector(Knots)
1149 Вызывает MarkReparamTableDirty()
1150 Вызывает MarkLegacyCurvesDirty()
1152 Возвращает true
```

<a id="sym-1324344"></a>

## FTangentSpline::SetParameters::__anona5fbbc080302

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1103 · function

```
bool FTangentSpline::SetParameters::__anona5fbbc080302(const int32 PointIdx)
```

Лямбда AST · строки 1103–1112

```
1102 Захват лямбды — [this, NumPoints]
1105 Если (IsClosedLoop() && NumPoints >= 2)
1107   Возвращает false
1111 Возвращает PointIdx == 0 || PointIdx == NumPoints - 1
```

<a id="sym-1324345"></a>

## FTangentSpline::GetParameterAtIndex

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1155 · function

```
float FTangentSpline::GetParameterAtIndex(int32 Index) const
```

AST · строки 1155–1158

```
1157 Возвращает GetSpline().GetParameter(Index)
```

<a id="sym-1324346"></a>

## FTangentSpline::GetParameterAtDistance

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1160 · function

```
float FTangentSpline::GetParameterAtDistance(float Distance) const
```

AST · строки 1160–1167

```
1162 Вызывает UpdateReparamTable()
1164 Объявляет — UE::TReadScopeLock Lock(ReparamTableRWLock);
1166 Возвращает ReparamTable.Eval(Distance)
```

<a id="sym-1324347"></a>

## FTangentSpline::GetDistanceAtParameter

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1169 · function

```
float FTangentSpline::GetDistanceAtParameter(float Parameter) const
```

AST · строки 1169–1212

```
1171 Если (!GetParameterSpace().Contains(Parameter))
1173   Возвращает 0.f
1176 Вызывает UpdateReparamTable()
1178 Объявляет — UE::TReadScopeLock Lock(ReparamTableRWLock);
1179 Если (ReparamTable.Points.IsEmpty())
1181   Возвращает 0.f
1184 Если (Parameter <= ReparamTable.Points[0].OutVal)
1186   Возвращает ReparamTable.Points[0].InVal
1189 Если (Parameter >= ReparamTable.Points.Last().OutVal)
1191   Возвращает ReparamTable.Points.Last().InVal
1193 Объявляет — const int32 NumReparamPoints = ReparamTable.Points.Num();
1194 Объявляет — int32 Low = 0;
1195 Объявляет — int32 High = NumReparamPoints - 1;
1196 Цикл с условием — while (High - Low > 1)
1198   Объявляет — const int32 Mid = (Low + High) / 2;
1200   Если (ReparamTable.Points[Mid].OutVal < Parameter)
1202     Записывает в Low значение Mid
1204   Иначе
1206     Записывает в High значение Mid
1210 Объявляет — const float Alpha = FInterval1f(ReparamTable.Points[Low].OutVal, ReparamTable.Points[High].OutVal).GetT(Parameter);
1211 Возвращает FMath::Lerp(ReparamTable.Points[Low].InVal, ReparamTable.Points[High].InVal, Alpha)
```

<a id="sym-1324348"></a>

## FTangentSpline::GetIndexAtParameter

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1214 · function

```
int32 FTangentSpline::GetIndexAtParameter(float Parameter) const
```

AST · строки 1214–1239

```
1216 Если (!GetParameterSpace().Contains(Parameter))
1218   Возвращает INDEX_NONE
1221 Объявляет — int32 MinIndex = 0;
1222 Объявляет — int32 MaxIndex = GetNumberOfSegments();
1224 Цикл с условием — while (MaxIndex - MinIndex > 1)
1226   Объявляет — int32 MidIndex = (MinIndex + MaxIndex) / 2;
1228   Если (GetSpline().GetParameter(MidIndex) <= Parameter)
1230     Записывает в MinIndex значение MidIndex
1232   Иначе
1234     Записывает в MaxIndex значение MidIndex
1238 Возвращает MinIndex
```

<a id="sym-1324349"></a>

## FTangentSpline::GetOrientation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1241 · function

```
FQuat FTangentSpline::GetOrientation(int32 Index) const
```

AST · строки 1241–1249

```
1243 Если (Index < 0 || Index >= GetNumberOfPoints())
1245   Возвращает FQuat::Identity
1248 Возвращает GetOrientation(GetParameterAtIndex(Index))
```

<a id="sym-1324350"></a>

## FTangentSpline::GetOrientation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1251 · function

```
FQuat FTangentSpline::GetOrientation(float Param) const
```

AST · строки 1251–1267

```
1253 Если (!GetParameterSpace().Contains(Param))
1255   Возвращает FQuat::Identity
1258 Объявляет — FQuat Rotation = EvaluateRotation(Param);
1259 Вызывает Rotation.Normalize()
1261 Объявляет — FVector Direction = EvaluateDerivative(Param);
1262 Записывает в Direction значение Direction.GetSafeNormal()
1264 Объявляет — const FVector UpVector = Rotation.RotateVector(FVector::UpVector);
1266 Возвращает FRotationMatrix::MakeFromXZ(Direction, UpVector).ToQuat()
```

<a id="sym-1324351"></a>

## FTangentSpline::SetOrientation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1269 · function

```
void FTangentSpline::SetOrientation(int32 Index,const FQuat & InOrientation)
```

AST · строки 1269–1295

```
1271 Если (Index < 0 || Index >= GetNumberOfPoints())
1273   Завершает вызов без значения
1277 Объявляет — const FQuat RelativeRotation = InOrientation * GetOrientation(Index).Inverse();
1280 Вызывает SetRotation(Index, FQuat::FindBetween(FVector::UpVector, InOrientation.GetUpVector()))
1283 Объявляет — const FVector OldInTangent = GetInTangent(Index);
1284 Объявляет — const FVector OldInTangentDirection = OldInTangent.GetSafeNormal();
1285 Объявляет — const float InTangentMag = OldInTangent.Length();
1286 Объявляет — const FVector NewInTangentDirection = RelativeRotation.RotateVector(OldInTangentDirection);
1288 Объявляет — const FVector OldOutTangent = GetOutTangent(Index);
1289 Объявляет — const FVector OldOutTangentDirection = OldOutTangent.GetSafeNormal();
1290 Объявляет — const float OutTangentMag = OldOutTangent.Length();
1291 Объявляет — const FVector NewOutTangentDirection = RelativeRotation.RotateVector(OldOutTangentDirection);
1293 Вызывает SetInTangent(Index, InTangentMag * NewInTangentDirection)
1294 Вызывает SetOutTangent(Index, OutTangentMag * NewOutTangentDirection)
```

<a id="sym-1324352"></a>

## FTangentSpline::FindNearest

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1297 · function

```
float FTangentSpline::FindNearest(const FVector & InLocation,float & OutSquaredDistance) const
```

AST · строки 1297–1300

```
1299 Возвращает GetSpline().FindNearest(InLocation, OutSquaredDistance)
```

<a id="sym-1324353"></a>

## FTangentSpline::FindNearestOnSegment

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1302 · function

```
float FTangentSpline::FindNearestOnSegment(const FVector & InLocation,int32 SegmentIndex,float & OutSquaredDistance) const
```

AST · строки 1302–1305

```
1304 Возвращает GetSpline().FindNearestOnSegment(InLocation, SegmentIndex, OutSquaredDistance)
```

<a id="sym-1324354"></a>

## FTangentSpline::EvaluatePosition

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1307 · function

```
FVector FTangentSpline::EvaluatePosition(float Parameter) const
```

AST · строки 1307–1318

```
1309 Если (UE::Spline::GUseLegacyPositionEvaluation)
1311   Вызывает RebuildLegacyCurves()
1312   Возвращает PositionCurve.Eval(Parameter)
1314 Иначе
1316   Возвращает Evaluate(Parameter)
```

<a id="sym-1324355"></a>

## FTangentSpline::EvaluateDerivative

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1320 · function

```
FVector FTangentSpline::EvaluateDerivative(float Parameter) const
```

AST · строки 1320–1323

```
1322 Возвращает GetSpline().GetTangent(Parameter)
```

<a id="sym-1324356"></a>

## FTangentSpline::EvaluateRotation

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1325 · function

```
FQuat FTangentSpline::EvaluateRotation(float Parameter) const
```

AST · строки 1325–1336

```
1327 Если (UE::Spline::GUseLegacyRotationEvaluation)
1329   Вызывает RebuildLegacyCurves()
1330   Возвращает RotationCurve.Eval(Parameter)
1332 Иначе
1334   Возвращает FTangentSpline::EvaluateAttribute<FQuat>(RotationAttrName, Parameter)
```

<a id="sym-1324357"></a>

## FTangentSpline::EvaluateScale

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1338 · function

```
FVector FTangentSpline::EvaluateScale(float Parameter) const
```

AST · строки 1338–1349

```
1340 Если (UE::Spline::GUseLegacyScaleEvaluation)
1342   Вызывает RebuildLegacyCurves()
1343   Возвращает ScaleCurve.Eval(Parameter)
1345 Иначе
1347   Возвращает FTangentSpline::EvaluateAttribute<FVector>(ScaleAttrName, Parameter)
```

<a id="sym-1324358"></a>

## FTangentSpline::UpdateSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1351 · function

```
void FTangentSpline::UpdateSpline()
```

AST · строки 1351–1361

```
1353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTangentSpline::UpdateSpline)
1355 Вызывает UpdateTangents()
1358 Вызывает RebuildLegacyCurves()
1360 Операция — ++Version
```

<a id="sym-1324359"></a>

## FTangentSpline::UpdateSpline

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1363 · function

```
void FTangentSpline::UpdateSpline(const FUpdateSplineParams & Params)
```

AST · строки 1363–1429

```
1365 Объявляет — using namespace UE::Geometry::Spline;
1367 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTangentSpline::UpdateSpline)
1369 Записывает в CachedUpdateSplineParams значение Params
1371 Если (UE::Spline::GSkipDoubleUpdate)
1374   Объявляет — constexpr bool bUpdateSpline = false;
1375   Вызывает SetClosedLoop(Params.bClosedLoop, bUpdateSpline)
1377 Иначе
1379   Вызывает SetClosedLoop(Params.bClosedLoop)
1382 Вызывает GetSpline().SetStationaryEndpoints(Params.bStationaryEndpoints)
1383 Записывает в ReparamStepsPerSegment значение Params.ReparamStepsPerSegment
1385 Если (Params.bClosedLoop)
1387   Объявляет — const int32 NumPoints = GetNumberOfPoints();
1389   Если (NumPoints > 0)
1391     Объявляет — const float LastParam = GetParameterAtIndex(NumPoints - 1);
1392     Объявляет — const float LoopKey = Params.bLoopPositionOverride ? Params.LoopPosition // user-specified absolute closing key : LastParam + 1.0f;
1396     Если (LoopKey > LastParam)
1398       Вызывает GetSpline().SetParameter(GetNumberOfPoints(), LoopKey)
1400       Если (TTangentBezierSpline<FVector>* ScaleChild = GetTypedAttributeChannel<TTangentBezierSpline<FVector>>(ScaleAttrName))
1402         Вызывает ScaleChild->SetParameter(GetNumberOfPoints(), LoopKey)
1405       Если (TTangentBezierSpline<FQuat>* RotChild = GetTypedAttributeChannel<TTangentBezierSpline<FQuat>>(RotationAttrName))
1407         Вызывает RotChild->SetParameter(GetNumberOfPoints(), LoopKey)
1410     Иначе
1414       Если (UE::Spline::GSkipDoubleUpdate)
1417         Объявляет — constexpr bool bUpdateSpline = false;
1418         Вызывает SetClosedLoop(false, bUpdateSpline)
1420       Иначе
1422         Вызывает SetClosedLoop(false)
1428 Вызывает UpdateSpline()
```

<a id="sym-1324360"></a>

## FTangentSpline::UpdateTangents

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1431 · function

```
void FTangentSpline::UpdateTangents()
```

AST · строки 1431–1457

```
1433 Объявляет — using namespace UE::Geometry::Spline;
1435 Вызывает GetSpline().UpdateTangents()
1437 Перебор — for (const FName& ChannelName : GetAttributeChannelNamesByValueType<float>())
1439   Если (TTangentBezierSpline<float>* Channel = GetTypedAttributeChannel<TTangentBezierSpline<float>>(ChannelName))
1441     Вызывает Channel->UpdateTangents()
1445 Если (TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<TTangentBezierSpline<FVector>>(ScaleAttrName))
1447   Вызывает ScaleSpline->UpdateTangents()
1450 Если (TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<TTangentBezierSpline<FQuat>>(RotationAttrName))
1452   Вызывает RotSpline->UpdateTangents()
1455 Вызывает MarkReparamTableDirty()
1456 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324361"></a>

## FTangentSpline::MarkReparamTableDirty

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1459 · function

```
void FTangentSpline::MarkReparamTableDirty()
```

Передаёт управление ReparamTableNextVersion.Increment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1459–1462

```
1461 Вызывает ReparamTableNextVersion.Increment()
```

<a id="sym-1324362"></a>

## FTangentSpline::UpdateReparamTable

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1464 · function

```
void FTangentSpline::UpdateReparamTable() const
```

AST · строки 1464–1508

```
1466 Объявляет — const int32 NumSegments = GetNumberOfSegments();
1468 Объявляет — auto IsReparamTableDirty = [this]() { return ReparamTableNextVersion.GetValue() != ReparamTableVersion; };
1473 Если (!IsReparamTableDirty() || ReparamStepsPerSegment == 0 || NumSegments == 0)
1475   Завершает вызов без значения
1478 Объявляет — UE::TWriteScopeLock Lock(ReparamTableRWLock);
1480 Если (!IsReparamTableDirty())
1482   Завершает вызов без значения
1486 Объявляет — const uint32 CachedNextVersion = ReparamTableNextVersion.GetValue();
1488 Вызывает ReparamTable.Points.Reset(NumSegments * ReparamStepsPerSegment + 1)
1489 Объявляет — float AccumulatedLength = 0.0f;
1490 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
1492   Объявляет — FInterval1f SegmentParameterRange = GetSegmentParameterRange(SegmentIndex);
1494   Вызывает ReparamTable.Points.Emplace(AccumulatedLength, SegmentParameterRange.Min, 0.0f, 0.0f, CIM_Linear)
1496   Цикл — for (int32 Step = 1; Step < ReparamStepsPerSegment; ++Step)
1498     Объявляет — const float SegmentT = static_cast<float>(Step) / ReparamStepsPerSegment;
1499     Вызывает ReparamTable.Points.Emplace(GetSegmentLength(SegmentIndex, SegmentT, CachedUpdateSplineParams.Scale3D) + AccumulatedLength, SegmentParameterRange.Interpolate(SegmentT), 0.0f, 0.0f, CIM_Linear)
1502   Обновляет AccumulatedLength операцией += с GetSegmentLength(SegmentIndex, 1.0f, CachedUpdateSplineParams.Scale3D)
1505 Вызывает ReparamTable.Points.Emplace(AccumulatedLength, GetParameterSpace().Max, 0.0f, 0.0f, CIM_Linear)
1507 Записывает в ReparamTableVersion значение CachedNextVersion
```

<a id="sym-1324363"></a>

## FTangentSpline::UpdateReparamTable::__anona5fbbc080402

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1469 · function

```
FTangentSpline::UpdateReparamTable::__anona5fbbc080402()
```

Лямбда AST · строки 1469–1471

```
1468 Захват лямбды — [this]
1470 Возвращает ReparamTableNextVersion.GetValue() != ReparamTableVersion
```

<a id="sym-1324364"></a>

## FTangentSpline::MarkLegacyCurvesDirty

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1510 · function

```
void FTangentSpline::MarkLegacyCurvesDirty()
```

AST · строки 1510–1520

```
1512 Если (UE::Spline::GImmediatelyUpdateLegacyCurves)
1514   Вызывает RebuildLegacyCurves()
1516 Иначе
1518   Вызывает LegacyCurvesNextVersion.Increment()
```

<a id="sym-1324365"></a>

## FTangentSpline::RebuildLegacyCurves

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1522 · function

```
void FTangentSpline::RebuildLegacyCurves() const
```

AST · строки 1522–1583

```
1524 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTangentSpline::RebuildLegacyCurves)
1529 Объявляет — auto AreLegacyCurvesDirty = [this]() { return LegacyCurvesNextVersion.GetValue() != LegacyCurvesVersion || UE::Spline::GImmediatelyUpdateLegacyCurves; };
1534 Если (!AreLegacyCurvesDirty())
1536   Завершает вызов без значения
1539 Вызывает PositionCurve.Points.Reset(GetNumberOfPoints())
1540 Вызывает RotationCurve.Points.Reset(GetNumberOfPoints())
1541 Вызывает ScaleCurve.Points.Reset(GetNumberOfPoints())
1543 Операция — using FRotationChannel = UE::Geometry::Spline::TTangentBezierSpline<FQuat>;
1544 Операция — using FScaleChannel = UE::Geometry::Spline::TTangentBezierSpline<FVector>;
1546 Объявляет — const FRotationChannel* RotationChannel = GetTypedAttributeChannel<FRotationChannel>(RotationAttrName);
1547 Объявляет — const FScaleChannel* ScaleChannel = GetTypedAttributeChannel<FScaleChannel>(ScaleAttrName);
1549 Цикл — for (int32 i = 0; i < GetNumberOfPoints(); ++i)
1551   Объявляет — const float AttributeParameter = static_cast<float>(i);
1554   Вызывает PositionCurve.Points.Emplace(AttributeParameter, GetSpline().GetValue(i), GetSpline().GetTangentIn(i), GetSpline().GetTangentOut(i), ConvertTangentModeToInterpCurveMode(GetSpline().GetTangentModes()[i]))
1555   Вызывает RotationCurve.Points.Emplace(AttributeParameter, RotationChannel ? RotationChannel->GetValue(i) : FQuat::Identity)
1556   Записывает в RotationCurve.Points.Last().InterpMode значение CIM_CurveAuto
1557   Вызывает ScaleCurve.Points.Emplace(AttributeParameter, ScaleChannel ? ScaleChannel->GetValue(i) : FVector::OneVector)
1558   Записывает в ScaleCurve.Points.Last().InterpMode значение CIM_CurveAuto
1561 Вызывает Algo::SortBy(RotationCurve.Points, &FInterpCurvePoint<FQuat>::InVal)
1562 Вызывает Algo::SortBy(ScaleCurve.Points, &FInterpCurvePoint<FVector>::InVal)
1564 Если (IsClosedLoop())
1566   Объявляет — const float ClosingParameter = GetParameterAtIndex(GetNumberOfPoints());
1567   Вызывает PositionCurve.SetLoopKey(ClosingParameter)
1568   Вызывает RotationCurve.SetLoopKey(ClosingParameter)
1569   Вызывает ScaleCurve.SetLoopKey(ClosingParameter)
1571 Иначе
1573   Вызывает PositionCurve.ClearLoopKey()
1574   Вызывает RotationCurve.ClearLoopKey()
1575   Вызывает ScaleCurve.ClearLoopKey()
1578 Вызывает PositionCurve.AutoSetTangents(0.f, false)
1579 Вызывает RotationCurve.AutoSetTangents(0.f, false)
1580 Вызывает ScaleCurve.AutoSetTangents(0.f, false)
1582 Записывает в LegacyCurvesVersion значение LegacyCurvesNextVersion.GetValue()
```

<a id="sym-1324366"></a>

## FTangentSpline::RebuildLegacyCurves::__anona5fbbc080502

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1530 · function

```
FTangentSpline::RebuildLegacyCurves::__anona5fbbc080502()
```

Лямбда AST · строки 1530–1532

```
1529 Захват лямбды — [this]
1531 Возвращает LegacyCurvesNextVersion.GetValue() != LegacyCurvesVersion || UE::Spline::GImmediatelyUpdateLegacyCurves
```

<a id="sym-1324367"></a>

## FTangentSpline::ConvertToTangentBezierControlPoint

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1585 · function

```
FTangentSpline::FTangentBezierControlPoint FTangentSpline::ConvertToTangentBezierControlPoint(const FSplinePoint & Point) const
```

AST · строки 1585–1594

```
1587 Объявляет — FTangentBezierControlPoint NewPoint;
1588 Записывает в NewPoint.Position значение Point.Position
1589 Записывает в NewPoint.TangentIn значение Point.ArriveTangent
1590 Записывает в NewPoint.TangentOut значение Point.LeaveTangent
1591 Записывает в NewPoint.TangentMode значение ConvertInterpCurveModeToTangentMode( ConvertSplinePointTypeToInterpCurveMode(Point.Type))
1593 Возвращает NewPoint
```

<a id="sym-1324368"></a>

## FTangentSpline::UpdatePointAttributes

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1596 · function

```
void FTangentSpline::UpdatePointAttributes(const FSplinePoint & Point,int32 PointIndex)
```

AST · строки 1596–1607

```
1598 Если (PointIndex < 0)
1600   Завершает вызов без значения
1603 Вызывает SetRotation(PointIndex, Point.Rotation.Quaternion())
1604 Вызывает SetScale(PointIndex, Point.Scale)
1606 Вызывает MarkLegacyCurvesDirty()
```

<a id="sym-1324369"></a>

## FTangentSpline::ConvertIndexToInternalParameter

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1609 · function

```
float FTangentSpline::ConvertIndexToInternalParameter(int32 Index,float Fraction) const
```

AST · строки 1609–1628

```
1612 Если (GetNumberOfPoints() <= 1)
1613   Возвращает 0.0f
1616 Записывает в Index значение FMath::Clamp(Index, 0, GetNumberOfPoints() - 1)
1619 Если (FMath::IsNearlyZero(Fraction))
1620   Возвращает GetSpline().GetParameter(Index)
1623 Объявляет — int32 NextIndex = FMath::Min(Index + 1, GetNumberOfPoints() - 1);
1624 Объявляет — float StartParam = GetSpline().GetParameter(Index);
1625 Объявляет — float EndParam = GetSpline().GetParameter(NextIndex);
1627 Возвращает FMath::Lerp(StartParam, EndParam, Fraction)
```

<a id="sym-1324370"></a>

## FTangentSpline::ConvertInternalParameterToNearestPointIndex

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1630 · function

```
int32 FTangentSpline::ConvertInternalParameterToNearestPointIndex(float Parameter) const
```

AST · строки 1630–1652

```
1633 Если (GetNumberOfPoints() <= 1)
1634   Возвращает 0
1637 Цикл — for (int32 i = 0; i < GetNumberOfPoints() - 1; i++)
1639   Объявляет — float StartParam = GetSpline().GetParameter(i);
1640   Объявляет — float EndParam = GetSpline().GetParameter(i + 1);
1642   Если (Parameter >= StartParam && Parameter <= EndParam)
1645     Объявляет — float Fraction = (Parameter - StartParam) / FMath::Max(EndParam - StartParam, UE_SMALL_NUMBER);
1646     Возвращает (Fraction <= 0.5f) ? i : (i + 1)
1651 Возвращает (Parameter < GetSpline().GetParameter(0)) ? 0 : (GetNumberOfPoints() - 1)
```

<a id="sym-1324371"></a>

## FTangentSpline::ValidateRotScale

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1654 · function

```
void FTangentSpline::ValidateRotScale() const
```

AST · строки 1654–1688

```
1656 Если (!UE::Spline::GValidateRotScale)
1658   Завершает вызов без значения
1662 Объявляет — UE::Geometry::Spline::TTangentBezierSpline<FQuat>* RotSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FQuat>>(RotationAttrName);
1663 Объявляет — UE::Geometry::Spline::TTangentBezierSpline<FVector>* ScaleSpline = GetTypedAttributeChannel<UE::Geometry::Spline::TTangentBezierSpline<FVector>>(ScaleAttrName);
1664 Вызывает ensure(RotSpline && ScaleSpline)
1666 Если (RotSpline && ScaleSpline)
1669   Объявляет — int32 NumControlPoints = GetNumberOfPoints();
1670   Объявляет — int32 NumRotPoints = RotSpline->GetNumPoints();
1671   Объявляет — int32 NumScalePoints = ScaleSpline->GetNumPoints();
1672   Вызывает ensure(NumControlPoints == NumRotPoints && NumRotPoints == NumScalePoints)
1675   Цикл — for (int32 i = 0; i < NumControlPoints; i++)
1677     Объявляет — float InternalParam = GetSpline().GetParameter(i);
1679     Объявляет — float ExpectedRotParam = MapParameterToChildSpace(RotationAttrName, InternalParam);
1680     Объявляет — float ActualRotParam = RotSpline->GetParameter(i);
1681     Вызывает ensure(FMath::IsNearlyEqual(ExpectedRotParam, ActualRotParam, UE_KINDA_SMALL_NUMBER))
1683     Объявляет — float ExpectedScaleParam = MapParameterToChildSpace(ScaleAttrName, InternalParam);
1684     Объявляет — float ActualScaleParam = ScaleSpline->GetParameter(i);
1685     Вызывает ensure(FMath::IsNearlyEqual(ExpectedScaleParam, ActualScaleParam, UE_KINDA_SMALL_NUMBER))
```

<a id="sym-1324372"></a>

## FLegacyTangentSpline::Serialize

Source/Runtime/Engine/Private/Curves/Splines/TangentSpline.cpp, строка 1690 · function

```
bool FLegacyTangentSpline::Serialize(FArchive & Ar)
```

AST · строки 1690–1699

```
1692 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1693 Операция — Ar << PositionCurve
1694 Операция — Ar << RotationCurve
1695 Операция — Ar << ScaleCurve
1696 Операция — Ar << ReparamTable
1698 Возвращает true
```

<a id="sym-1324373"></a>

## FStringCurveKey::operator ==

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 11 · function

```
bool FStringCurveKey::operator ==(const FStringCurveKey & Curve) const
```

AST · строки 11–14

```
13 Возвращает ((Time == Curve.Time) && (Value == Curve.Value))
```

<a id="sym-1324374"></a>

## FStringCurveKey::operator !=

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 17 · function

```
bool FStringCurveKey::operator !=(const FStringCurveKey & Other) const
```

AST · строки 17–20

```
19 Возвращает !(*this == Other)
```

<a id="sym-1324375"></a>

## FStringCurveKey::Serialize

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 23 · function

```
bool FStringCurveKey::Serialize(FArchive & Ar)
```

AST · строки 23–27

```
25 Операция — Ar << Time << Value
26 Возвращает true
```

<a id="sym-1324376"></a>

## FStringCurve::AddKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 33 · function

```
FKeyHandle FStringCurve::AddKey(float InTime,const FString & InValue,FKeyHandle KeyHandle)
```

AST · строки 33–44

```
35 Объявляет — int32 Index = 0;
38 Цикл — for(; Index < Keys.Num() && Keys[Index].Time < InTime; ++Index)
38   Операция — ;
39 Вызывает Keys.Insert(FStringCurveKey(InTime, InValue), Index)
41 Вызывает KeyHandlesToIndices.Add(KeyHandle, Index)
43 Возвращает GetKeyHandle(Index)
```

<a id="sym-1324377"></a>

## FStringCurve::DeleteKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 47 · function

```
void FStringCurve::DeleteKey(FKeyHandle KeyHandle)
```

AST · строки 47–54

```
50 Объявляет — int32 Index = GetIndex(KeyHandle);
51 Вызывает Keys.RemoveAt(Index)
53 Вызывает KeyHandlesToIndices.Remove(KeyHandle)
```

<a id="sym-1324378"></a>

## FStringCurve::Eval

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 57 · function

```
FString FStringCurve::Eval(float Time,const FString & InDefaultValue) const
```

AST · строки 57–90

```
60 Объявляет — FString ReturnVal = DefaultValue.IsEmpty() ? InDefaultValue : DefaultValue;
62 Если (Keys.Num() == 0 || Time < Keys[0].Time)
66 Иначе
66   Если (Keys.Num() < 2 || Time < Keys[0].Time)
69     Записывает в ReturnVal значение Keys[0].Value
71   Иначе
71     Если (Time < Keys[Keys.Num() - 1].Time)
74       Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
76         Если (Time < Keys[i].Time)
78           Записывает в ReturnVal значение Keys[FMath::Max(0, i - 1)].Value
79           Выходит из ближайшего цикла или switch — break;
83     Иначе
86       Записывает в ReturnVal значение Keys[Keys.Num() - 1].Value
89 Возвращает ReturnVal
```

<a id="sym-1324379"></a>

## FStringCurve::FindKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 93 · function

```
FKeyHandle FStringCurve::FindKey(float KeyTime,float KeyTimeTolerance) const
```

AST · строки 93–120

```
95 Объявляет — int32 Start = 0;
96 Объявляет — int32 End = Keys.Num()-1;
99 Цикл с условием — while (Start <= End)
101   Объявляет — int32 TestPos = Start + (End-Start) / 2;
102   Объявляет — float TestKeyTime = Keys[TestPos].Time;
104   Если (FMath::IsNearlyEqual(TestKeyTime, KeyTime, KeyTimeTolerance))
106     Возвращает GetKeyHandle(TestPos)
109   Если (TestKeyTime < KeyTime)
111     Записывает в Start значение TestPos+1
113   Иначе
115     Записывает в End значение TestPos-1
119 Возвращает FKeyHandle::Invalid()
```

<a id="sym-1324380"></a>

## FStringCurve::GetKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 123 · function

```
FStringCurveKey & FStringCurve::GetKey(FKeyHandle KeyHandle)
```

Границы Ctags · строки 123–127

```
125 Вызывает EnsureAllIndicesHaveHandles()
126 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324381"></a>

## FStringCurve::GetKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 130 · function

```
FStringCurveKey FStringCurve::GetKey(FKeyHandle KeyHandle) const
```

AST · строки 130–134

```
132 Вызывает EnsureAllIndicesHaveHandles()
133 Возвращает Keys[GetIndex(KeyHandle)]
```

<a id="sym-1324382"></a>

## FStringCurve::GetKeyTime

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 137 · function

```
float FStringCurve::GetKeyTime(FKeyHandle KeyHandle) const
```

AST · строки 137–145

```
139 Если (!IsKeyHandleValid(KeyHandle))
141   Возвращает 0.f
144 Возвращает GetKey(KeyHandle).Time
```

<a id="sym-1324383"></a>

## FStringCurve::GetKeyValue

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 148 · function

```
FString FStringCurve::GetKeyValue(FKeyHandle KeyHandle) const
```

AST · строки 148–156

```
150 Если (!IsKeyHandleValid(KeyHandle))
152   Возвращает FString()
155 Возвращает GetKey(KeyHandle).Value
```

<a id="sym-1324384"></a>

## FStringCurve::SetKeyTime

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 159 · function

```
void FStringCurve::SetKeyTime(FKeyHandle KeyHandle,float NewTime)
```

AST · строки 159–173

```
161 Если (IsKeyHandleValid(KeyHandle))
163   Объявляет — const FStringCurveKey OldKey = GetKey(KeyHandle);
165   Вызывает DeleteKey(KeyHandle)
166   Вызывает AddKey(NewTime, OldKey.Value, KeyHandle)
169   Объявляет — FStringCurveKey& NewKey = GetKey(KeyHandle);
170   Записывает в NewKey значение OldKey
171   Записывает в NewKey.Time значение NewTime
```

<a id="sym-1324385"></a>

## FStringCurve::SetKeyValue

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 175 · function

```
void FStringCurve::SetKeyValue(FKeyHandle KeyHandle,FString NewValue)
```

AST · строки 175–181

```
177 Если (IsKeyHandleValid(KeyHandle))
179   Записывает в GetKey(KeyHandle).Value значение NewValue
```

<a id="sym-1324386"></a>

## FStringCurve::UpdateOrAddKey

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 183 · function

```
FKeyHandle FStringCurve::UpdateOrAddKey(float InTime,const FString & InValue,float KeyTimeTolerance)
```

AST · строки 183–207

```
186 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
188   Объявляет — float KeyTime = Keys[KeyIndex].Time;
190   Если (FMath::IsNearlyEqual(KeyTime, InTime, KeyTimeTolerance))
192     Записывает в Keys[KeyIndex].Value значение InValue
194     Возвращает GetKeyHandle(KeyIndex)
197   Если (KeyTime > InTime)
201     Выходит из ближайшего цикла или switch — break;
206 Возвращает AddKey(InTime, InValue)
```

<a id="sym-1324387"></a>

## FStringCurve::RemoveRedundantKeys

Source/Runtime/Engine/Private/Curves/StringCurve.cpp, строка 209 · function

```
void FStringCurve::RemoveRedundantKeys()
```

AST · строки 209–238

```
211 Объявляет — TArray<FKeyHandle> KeyHandlesToRemove;
212 Цикл — for (int32 KeyIndex = 0; KeyIndex < Keys.Num(); ++KeyIndex)
214   Если (KeyIndex + 2 < Keys.Num())
216     Объявляет — const FStringCurveKey& CurrentKey = Keys[KeyIndex];
217     Объявляет — const FStringCurveKey& NextKeyOne = Keys[KeyIndex + 1];
218     Объявляет — const FStringCurveKey& NextKeyTwo = Keys[KeyIndex + 2];
220     Если (CurrentKey.Value == NextKeyOne.Value && NextKeyOne.Value == NextKeyTwo.Value)
222       Вызывает KeyHandlesToRemove.Add(GetKeyHandle(KeyIndex + 1))
227 Перебор — for (const FKeyHandle& Handle : KeyHandlesToRemove)
229   Вызывает DeleteKey(Handle)
233 Если (Keys.Num() == 1)
235   Записывает в DefaultValue значение Keys[0].Value
236   Вызывает DeleteKey(GetKeyHandle(0))
```

<a id="sym-1324388"></a>

## UDPICustomScalingRule::GetDPIScaleBasedOnSize

Source/Runtime/Engine/Private/DPICustomScalingRule.cpp, строка 9 · function

```
float UDPICustomScalingRule::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

AST · строки 9–12

```
11 Возвращает 1
```

<a id="sym-1324389"></a>

## UDamageType::UDamageType

Source/Runtime/Engine/Private/DamageType.cpp, строка 7 · function

```
UDamageType::UDamageType(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–15

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в DamageImpulse значение 800.0f
11 Записывает в DestructibleImpulse значение 800.0f
12 Записывает в DestructibleDamageSpreadScale значение 1.0f
13 Записывает в bScaleMomentumByMass значение true
14 Записывает в DamageFalloff значение 1.0f
```

<a id="sym-1324390"></a>

## UDataAsset::GetAssetRegistryTags

Source/Runtime/Engine/Private/DataAsset.cpp, строка 15 · function

```
void UDataAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 15–28

```
18 Объявляет — UClass* NativeParentClass = GetClass();
19 Цикл с условием — while (!NativeParentClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
21   Записывает в NativeParentClass значение NativeParentClass->GetSuperClass()
23 Вызывает check(NativeParentClass)
25 Вызывает Context.AddTag(FAssetRegistryTag(NativeClassTag, FObjectPropertyBase::GetExportPath(NativeParentClass), FAssetRegistryTag::TT_Alphabetical))
27 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1324391"></a>

## UDataAsset::GetDisplayNameText

Source/Runtime/Engine/Private/DataAsset.cpp, строка 31 · function

```
FText UDataAsset::GetDisplayNameText() const
```

AST · строки 31–34

```
33 Возвращает FText::AsCultureInvariant(GetName())
```

<a id="sym-1324392"></a>

## UDataAsset::Serialize

Source/Runtime/Engine/Private/DataAsset.cpp, строка 38 · function

```
void UDataAsset::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 38–47

```
40 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
41 Вызывает Super::Serialize(Record)
43 Если (UnderlyingArchive.IsLoading() && (UnderlyingArchive.UEVer() < VER_UE4_ADD_TRANSACTIONAL_TO_DATA_ASSETS))
45   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-1324393"></a>

## UPrimaryDataAsset::UpdateAssetBundleData

Source/Runtime/Engine/Private/DataAsset.cpp, строка 49 · function

```
void UPrimaryDataAsset::UpdateAssetBundleData()
```

AST · строки 49–57

```
52 Если (UAssetManager::IsInitialized())
54   Вызывает AssetBundleData.Reset()
55   Вызывает UAssetManager::Get().InitializeAssetBundlesFromMetadata(this, AssetBundleData)
```

<a id="sym-1324394"></a>

## UPrimaryDataAsset::PreSave

Source/Runtime/Engine/Private/DataAsset.cpp, строка 59 · function

```
void UPrimaryDataAsset::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 59–70

```
61 Вызывает Super::PreSave(ObjectSaveContext)
63 Вызывает UpdateAssetBundleData()
65 Если (UAssetManager::IsInitialized())
68   Вызывает UAssetManager::Get().RefreshAssetData(this)
```

<a id="sym-1324395"></a>

## UPrimaryDataAsset::GetPrimaryAssetId

Source/Runtime/Engine/Private/DataAsset.cpp, строка 73 · function

```
FPrimaryAssetId UPrimaryDataAsset::GetPrimaryAssetId() const
```

AST · строки 73–122

```
75 Если (HasAnyFlags(RF_ClassDefaultObject))
77   Объявляет — UClass* BestPrimaryAssetTypeClass = nullptr;
78   Объявляет — UClass* SearchPrimaryAssetTypeClass = GetClass()->GetSuperClass();
81   Если (GetClass()->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic) || SearchPrimaryAssetTypeClass == UPrimaryDataAsset::StaticClass())
83     Возвращает FPrimaryAssetId()
87   Цикл с условием — while (SearchPrimaryAssetTypeClass)
89     Если (SearchPrimaryAssetTypeClass->GetSuperClass() == UPrimaryDataAsset::StaticClass())
92       Записывает в BestPrimaryAssetTypeClass значение SearchPrimaryAssetTypeClass
93       Выходит из ближайшего цикла или switch — break;
95     Иначе
95       Если (SearchPrimaryAssetTypeClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
98         Записывает в BestPrimaryAssetTypeClass значение SearchPrimaryAssetTypeClass
99         Выходит из ближайшего цикла или switch — break;
101       Иначе
103         Записывает в SearchPrimaryAssetTypeClass значение SearchPrimaryAssetTypeClass->GetSuperClass()
107   Если (BestPrimaryAssetTypeClass)
110     Объявляет — FName PrimaryAssetType = BestPrimaryAssetTypeClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic) ? BestPrimaryAssetTypeClass->GetFName() : FPackageName::GetShortFName(BestPrimaryAssetTypeClass->GetOutermost()->GetFName());
112     Возвращает FPrimaryAssetId(PrimaryAssetType, FPackageName::GetShortFName(GetOutermost()->GetName()))
116   Возвращает FPrimaryAssetId()
121 Возвращает FPrimaryAssetId(GetClass()->GetFName(), GetFName())
```

<a id="sym-1324396"></a>

## UPrimaryDataAsset::PostLoad

Source/Runtime/Engine/Private/DataAsset.cpp, строка 124 · function

```
void UPrimaryDataAsset::PostLoad()
```

AST · строки 124–139

```
126 Вызывает Super::PostLoad()
128 Ветка препроцессора — #if WITH_EDITORONLY_DATA
129   Объявляет — FAssetBundleData OldData = AssetBundleData;
131   Вызывает UpdateAssetBundleData()
133   Если (UAssetManager::IsInitialized() && OldData != AssetBundleData)
136     Вызывает UAssetManager::Get().RefreshAssetData(this)
```

<a id="sym-1324397"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInBunch::FInBunch(UNetConnection * InConnection,uint8 * Src,int64 CountBits)
```

AST · строки 20–44

```
21 Инициализирует — : FNetBitReader (InConnection->PackageMap, Src, CountBits) , PacketId ( 0 ) , Next ( nullptr ) , Connection ( InConnection ) , ChIndex ( 0 ) , ChName ( NAME_None ) , ChSequence ( 0 ) , bOpen ( 0 ) , bClose ( 0 ) , bIsReplicationPaused( 0 ) , bReliable ( 0 ) , bPartial ( 0 ) , bPartialInitial ( 0 ) , bPartialFinal ( 0 ) , bHasPackageMapExports ( 0 ) , bHasMustBeMappedGUIDs ( 0 ) , bPartialCustomExportsFinal( 0 ) , bIgnoreRPCs ( 0 ) , CloseReason( EChannelCloseReason::Destroyed )
41 Вызывает check(Connection)
43 Вызывает SetByteSwapping(Connection->bNeedsByteSwapping)
```

<a id="sym-1324398"></a>

## FInBunch::FInBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 47 · function

```
FInBunch::FInBunch(FInBunch & InBunch,bool CopyBuffer)
```

AST · строки 47–75

```
49 Записывает в PacketId значение InBunch.PacketId
50 Записывает в Next значение InBunch.Next
51 Записывает в Connection значение InBunch.Connection
52 Записывает в ChIndex значение InBunch.ChIndex
53 Записывает в ChName значение InBunch.ChName
54 Записывает в ChSequence значение InBunch.ChSequence
55 Записывает в bOpen значение InBunch.bOpen
56 Записывает в bClose значение InBunch.bClose
57 Записывает в bIsReplicationPaused значение InBunch.bIsReplicationPaused
58 Записывает в bReliable значение InBunch.bReliable
59 Записывает в bPartial значение InBunch.bPartial
60 Записывает в bPartialInitial значение InBunch.bPartialInitial
61 Записывает в bPartialFinal значение InBunch.bPartialFinal
62 Записывает в bHasPackageMapExports значение InBunch.bHasPackageMapExports
63 Записывает в bHasMustBeMappedGUIDs значение InBunch.bHasMustBeMappedGUIDs
64 Записывает в bPartialCustomExportsFinal значение InBunch.bPartialCustomExportsFinal
65 Записывает в bIgnoreRPCs значение InBunch.bIgnoreRPCs
66 Записывает в CloseReason значение InBunch.CloseReason
67 Записывает в PackageMap значение InBunch.PackageMap
69 Если (CopyBuffer)
71   Вызывает FBitReader::operator=(InBunch)
74 Записывает в Pos значение 0
```

<a id="sym-1324399"></a>

## FInBunch::CountMemory

Source/Runtime/Engine/Private/DataBunch.cpp, строка 78 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FInBunch::CountMemory(FArchive & Ar) const
```

AST · строки 78–86

```
80 Цикл — for (const FInBunch* Current = this; Current; Current = Current->Next)
82   Вызывает Current->FNetBitReader::CountMemory(Ar)
83   Объявляет — const SIZE_T MemberSize = sizeof(*this) - sizeof(FNetBitReader);
84   Вызывает Ar.CountBytes(MemberSize, MemberSize)
```

<a id="sym-1324400"></a>

## FInBunch::EngineNetVer

Source/Runtime/Engine/Private/DataBunch.cpp, строка 88 · function

```
uint32 FInBunch::EngineNetVer() const
```

Возвращает результат Connection->GetNetworkCustomVersion с аргументами FEngineNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Connection->GetNetworkCustomVersion(FEngineNetworkCustomVersion::Guid)
```

<a id="sym-1324401"></a>

## FInBunch::GameNetVer

Source/Runtime/Engine/Private/DataBunch.cpp, строка 93 · function

```
uint32 FInBunch::GameNetVer() const
```

Возвращает результат Connection->GetNetworkCustomVersion с аргументами FGameNetworkCustomVersion::Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Connection->GetNetworkCustomVersion(FGameNetworkCustomVersion::Guid)
```

<a id="sym-1324402"></a>

## FInBunch::SetEngineNetVer

Source/Runtime/Engine/Private/DataBunch.cpp, строка 98 · function

```
void FInBunch::SetEngineNetVer(const uint32 InEngineNetVer)
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-1324403"></a>

## FInBunch::SetGameNetVer

Source/Runtime/Engine/Private/DataBunch.cpp, строка 103 · function

```
void FInBunch::SetGameNetVer(const uint32 InGameNetVer)
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-1324404"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 116 · function

```
FOutBunch::FOutBunch()
```

AST · строки 116–118

```
117 Инициализирует — : FNetBitWriter( 0 )
118 Пустое тело функции.
```

<a id="sym-1324405"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 121 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOutBunch::FOutBunch(UChannel * InChannel,bool bInClose)
```

AST · строки 121–156

```
122 Инициализирует — : FNetBitWriter ( InChannel->Connection->PackageMap, InChannel->Connection->GetMaxSingleBunchSizeBits()) , Next ( nullptr ) , Channel ( InChannel ) , Time ( 0 ) , ChIndex ( InChannel->ChIndex ) , ChName ( InChannel->ChName ) , ChSequence ( 0 ) , PacketId ( 0 ) , ReceivedAck ( 0 ) , bOpen ( 0 ) , bClose ( bInClose ) , bIsReplicationPaused ( 0 ) , bReliable ( 0 ) , bPartial ( 0 ) , bPartialInitial ( 0 ) , bPartialFinal ( 0 ) , bHasPackageMapExports ( 0 ) , bHasMustBeMappedGUIDs ( 0 ) , bPartialCustomExportsFinal ( 0 ) , bOutWantsFullInitState ( 0 ) , CloseReason( EChannelCloseReason::Destroyed )
144 Вызывает checkSlow(!Channel->Closing)
145 Вызывает checkSlow(Channel->Connection->Channels[Channel->ChIndex]==Channel)
148 Вызывает SetByteSwapping(Channel->Connection->bNeedsByteSwapping)
151 Если ( Channel->NumOutRec >= RELIABLE_BUFFER-1+bClose )
153   Вызывает SetOverflowed(-1)
154   Завершает вызов без значения
```

<a id="sym-1324406"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 157 · function

```
FOutBunch::FOutBunch(UPackageMap * InPackageMap,int64 MaxBits)
```

AST · строки 157–180

```
158 Инициализирует — : FNetBitWriter ( InPackageMap, MaxBits ) , Next ( nullptr ) , Channel ( nullptr ) , Time ( 0 ) , ChIndex ( 0 ) , ChName ( ) , ChSequence ( 0 ) , PacketId ( 0 ) , ReceivedAck ( 0 ) , bOpen ( 0 ) , bClose ( 0 ) , bIsReplicationPaused ( 0 ) , bReliable ( 0 ) , bPartial ( 0 ) , bPartialInitial ( 0 ) , bPartialFinal ( 0 ) , bHasPackageMapExports ( 0 ) , bHasMustBeMappedGUIDs ( 0 ) , bPartialCustomExportsFinal ( 0 ) , bOutWantsFullInitState ( 0 ) , CloseReason( EChannelCloseReason::Destroyed )
179 Пустое тело функции.
```

<a id="sym-1324407"></a>

## FOutBunch::FOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 183 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOutBunch::FOutBunch(int64 InMaxBits)
```

AST · строки 183–186

```
184 Инициализирует — : FOutBunch(static_cast<UPackageMap*>(nullptr), InMaxBits)
185 Пустое тело функции.
```

<a id="sym-1324408"></a>

## FOutBunch::Reset

Source/Runtime/Engine/Private/DataBunch.cpp, строка 188 · function

```
void FOutBunch::Reset()
```

AST · строки 188–192

```
190 Вызывает FNetBitWriter::Reset()
191 Вызывает NetTokensPendingExport.Reset()
```

<a id="sym-1324409"></a>

## FOutBunch::CountMemory

Source/Runtime/Engine/Private/DataBunch.cpp, строка 194 · function

```
void FOutBunch::CountMemory(FArchive & Ar) const
```

AST · строки 194–202

```
196 Цикл — for (const FOutBunch* Current = this; Current; Current = Current->Next)
198   Вызывает Current->FNetBitWriter::CountMemory(Ar)
199   Объявляет — const SIZE_T MemberSize = sizeof(*this) - sizeof(FNetBitWriter);
200   Вызывает Ar.CountBytes(MemberSize, MemberSize)
```

<a id="sym-1324410"></a>

## FOutBunch::~FOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 204 · function

```
FOutBunch::~FOutBunch()
```

AST · строки 204–207

```
206 Вызывает UE_NET_TRACE_DESTROY_COLLECTOR(TraceCollector.Get())
```

<a id="sym-1324411"></a>

## FControlChannelOutBunch::FControlChannelOutBunch

Source/Runtime/Engine/Private/DataBunch.cpp, строка 209 · function

```
FControlChannelOutBunch::FControlChannelOutBunch(UChannel * InChannel,bool bClose)
```

AST · строки 209–215

```
210 Инициализирует — : FOutBunch(InChannel, bClose)
212 Вызывает checkSlow(Cast<UControlChannel>(InChannel) != nullptr)
214 Записывает в bReliable значение true
```

<a id="sym-1324412"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY(LogNet)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324413"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY(LogNetSubObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324414"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogRep)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324415"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 54 · prototype

```
DEFINE_LOG_CATEGORY(LogNetPlayerMovement)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324416"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 55 · prototype

```
DEFINE_LOG_CATEGORY(LogNetTraffic)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324417"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 56 · prototype

```
DEFINE_LOG_CATEGORY(LogNetLifecycle)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324418"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 57 · prototype

```
DEFINE_LOG_CATEGORY(LogRepTraffic)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324419"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY(LogNetDormancy)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324420"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataChannel.cpp, строка 59 · prototype

```
DEFINE_LOG_CATEGORY(LogSecurity)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324421"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/DataChannel.cpp, строка 60 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetPartialBunch,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1324422"></a>

## UE::Net::FTearOffSetter::FTearOffSetter

Source/Runtime/Engine/Private/DataChannel.cpp, строка 188 · prototype

```
UE::Net::FTearOffSetter::FTearOffSetter()
```

Явное объявление · строки 188–188

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1324423"></a>

## UE::Net::FTearOffSetter::SetTearOff

Source/Runtime/Engine/Private/DataChannel.cpp, строка 191 · function

```
void UE::Net::FTearOffSetter::SetTearOff(AActor * Actor)
```

Выполняет присваивание Actor->bTearOff из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в Actor->bTearOff значение true
```

<a id="sym-1324424"></a>

## IsBunchTooLarge

Source/Runtime/Engine/Private/DataChannel.cpp, строка 199 · function

```
const bool IsBunchTooLarge(UNetConnection * Connection,T * Bunch)
```

AST · строки 199–202

```
201 Возвращает !Connection->IsUnlimitedBunchSizeAllowed() && Bunch != nullptr && Bunch->GetNumBytes() > NetMaxConstructedPartialBunchSizeBytes
```

<a id="sym-1324425"></a>

## DataChannelInternal::FSubObjectReplicatedInfo::FSubObjectReplicatedInfo

Source/Runtime/Engine/Private/DataChannel.cpp, строка 236 · function

```
DataChannelInternal::FSubObjectReplicatedInfo::FSubObjectReplicatedInfo(UObject * InSubObject)
```

AST · строки 236–236

```
236 Инициализирует — : SubObject(InSubObject), SubObjectOwner(CurrentSubObjectOwner)
236 Пустое тело функции.
```

<a id="sym-1324426"></a>

## DataChannelInternal::FSubObjectReplicatedInfo::operator ==

Source/Runtime/Engine/Private/DataChannel.cpp, строка 238 · function

```
bool DataChannelInternal::FSubObjectReplicatedInfo::operator ==(const FSubObjectReplicatedInfo & rhs) const
```

Результат определяет оператор == для левого операнда SubObject и правого операнда rhs.SubObject.

AST · строки 238–238

```
238 Возвращает SubObject == rhs.SubObject
```

<a id="sym-1324427"></a>

## DataChannelInternal::FSubObjectReplicatedInfo::Describe

Source/Runtime/Engine/Private/DataChannel.cpp, строка 240 · function

```
FString DataChannelInternal::FSubObjectReplicatedInfo::Describe(AActor * ReplicatedActor) const
```

AST · строки 240–247

```
242 Возвращает FString::Printf(TEXT("Subobject %s(%s)::%s [owner %s]"), *ReplicatedActor->GetName(), ReplicatedActor->HasActorBegunPlay() ? TEXT("BegunPlay") : ReplicatedActor->IsActorBeginningPlay() ? TEXT("BeginningPlay") : TEXT("HasNotBegunPlay"), *SubObject->GetName(), *GetPathNameSafe(SubObjectOwner))
```

<a id="sym-1324428"></a>

## UChannel::Init

Source/Runtime/Engine/Private/DataChannel.cpp, строка 276 · function

```
void UChannel::Init(UNetConnection * InConnection,int32 InChIndex,EChannelCreateFlags CreateFlags)
```

AST · строки 276–292

```
279 Если (InConnection->GetUChildConnection() != NULL)
281   Записывает в Connection значение ((UChildConnection*)InConnection)->Parent
283 Иначе
285   Записывает в Connection значение InConnection
287 Записывает в ChIndex значение InChIndex
288 Записывает в OpenedLocally значение EnumHasAnyFlags(CreateFlags, EChannelCreateFlags::OpenedLocally)
289 Записывает в OpenPacketId значение FPacketIdRange()
290 Записывает в bPausedUntilReliableACK значение 0
291 Записывает в SentClosingBunch значение 0
```

<a id="sym-1324429"></a>

## UChannel::SetClosingFlag

Source/Runtime/Engine/Private/DataChannel.cpp, строка 295 · function

```
void UChannel::SetClosingFlag()
```

Выполняет присваивание Closing из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в Closing значение 1
```

<a id="sym-1324430"></a>

## UChannel::Close

Source/Runtime/Engine/Private/DataChannel.cpp, строка 301 · function

```
int64 UChannel::Close(EChannelCloseReason Reason)
```

AST · строки 301–339

```
303 Вызывает check(OpenedLocally || ChIndex == 0)
304 Вызывает check(Connection->Channels[ChIndex]==this)
306 Объявляет — int64 NumBits = 0;
308 Если ( !Closing && ( Connection->GetConnectionState() == USOCK_Open || Connection->GetConnectionState() == USOCK_Pending || (Connection->GetConnectionState() == USOCK_Closing && ChIndex == 0)) && !SentClosingBunch)
310   Если ( ChIndex == 0 )
312     Вызывает UE_LOGF(LogNet, Log, "UChannel::Close: Sending CloseBunch. ChIndex == 0. Name: %ls", *Describe())
315   Вызывает UE_LOGF(LogNetDormancy, Verbose, "UChannel::Close: Sending CloseBunch. Reason: %ls, %ls", LexToString(Reason), *Describe())
318   Объявляет — PacketHandler* Handler = Connection->Handler.Get();
320   Если ((Handler == nullptr || Handler->IsFullyInitialized()) && Connection->HasReceivedClientPacket())
322     Объявляет — FOutBunch CloseBunch( this, 1 );
324     Записывает в SentClosingBunch значение 1
326     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
327       Записывает в CloseBunch.DebugString значение FString::Printf(TEXT("%.2f Close: %s"), Connection->Driver->GetElapsedTime(), *Describe())
329     Вызывает check(!CloseBunch.IsError())
330     Вызывает check(CloseBunch.bClose)
331     Записывает в CloseBunch.bReliable значение 1
332     Записывает в CloseBunch.CloseReason значение Reason
333     Вызывает SendBunch( &CloseBunch, 0 )
334     Записывает в NumBits значение CloseBunch.GetNumBits()
338 Возвращает NumBits
```

<a id="sym-1324431"></a>

## UChannel::ConditionalCleanUp

Source/Runtime/Engine/Private/DataChannel.cpp, строка 341 · function

```
void UChannel::ConditionalCleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

AST · строки 341–363

```
343 Если (IsValidChecked(this) && !bPooled)
347   Объявляет — UNetDriver* Driver = Connection ? Connection->GetDriver() : nullptr;
348   Если ( CleanUp( bForDestroy, CloseReason ) )
351     Если (Driver && !bForDestroy)
353       Вызывает Driver->ReleaseToChannelPool(this)
357     Если (!bPooled)
359       Вызывает MarkAsGarbage()
```

<a id="sym-1324432"></a>

## UChannel::CleanUp

Source/Runtime/Engine/Private/DataChannel.cpp, строка 365 · function

```
bool UChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

AST · строки 365–415

```
368 Вызывает checkSlow(Connection != NULL)
369 Вызывает checkSlow(Connection->Channels[ChIndex] == this)
372 Если (ChIndex == 0 && !Closing)
374   Вызывает UE_LOGF(LogNet, Log, "UChannel::CleanUp: ChIndex == 0. Closing connection. %ls", *Describe())
375   Вызывает Connection->Close(ENetCloseResult::ControlChannelClose)
379 Если (OutRec != NULL && !Connection->IsInternalAck())
381   Записывает в Connection->PendingOutRec[ChIndex] значение OutRec->ChSequence
385 Цикл — for (FOutBunch* Out = OutRec, *NextOut; Out != NULL; Out = NextOut)
387   Записывает в NextOut значение Out->Next
388   Операция — delete Out
390 Записывает в OutRec значение nullptr
391 Цикл — for (FInBunch* In = InRec, *NextIn; In != NULL; In = NextIn)
393   Записывает в NextIn значение In->Next
394   Операция — delete In
396 Записывает в InRec значение nullptr
397 Если (InPartialBunch != NULL)
399   Операция — delete InPartialBunch
400   Записывает в InPartialBunch значение NULL
403 Если (ChIndex != INDEX_NONE && Connection->IsReservingDestroyedChannels())
405   Вызывает Connection->AddReservedChannel(ChIndex)
409 Вызывает verifySlow(Connection->OpenChannels.Remove(this) == 1)
410 Вызывает Connection->StopTickingChannel(this)
411 Записывает в Connection->Channels[ChIndex] значение NULL
412 Записывает в Connection значение NULL
414 Возвращает true
```

<a id="sym-1324433"></a>

## UChannel::BeginDestroy

Source/Runtime/Engine/Private/DataChannel.cpp, строка 418 · function

```
void UChannel::BeginDestroy()
```

AST · строки 418–426

```
420 Если (!HasAnyFlags(RF_ClassDefaultObject))
422   Вызывает ConditionalCleanUp(true, EChannelCloseReason::Destroyed)
425 Вызывает Super::BeginDestroy()
```

<a id="sym-1324434"></a>

## UChannel::Serialize

Source/Runtime/Engine/Private/DataChannel.cpp, строка 428 · function

```
void UChannel::Serialize(FArchive & Ar)
```

AST · строки 428–451

```
430 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UChannel::Serialize")
432 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("Super", Super::Serialize(Ar))
434 Если (Ar.IsCountingMemory())
436   Если (InRec)
438     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("InRec", InRec->CountMemory(Ar))
441   Если (OutRec)
443     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("OutRec", OutRec->CountMemory(Ar))
446   Если (InPartialBunch)
448     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("InPartialBunch", InPartialBunch->CountMemory(Ar))
```

<a id="sym-1324435"></a>

## UChannel::ReceivedAcks

Source/Runtime/Engine/Private/DataChannel.cpp, строка 453 · function

```
bool UChannel::ReceivedAcks(EChannelCloseReason & OutCloseReason)
```

AST · строки 453–538

```
455 Вызывает check(Connection->Channels[ChIndex]==this)
464 Объявляет — bool bCleanup = false;
465 Объявляет — EChannelCloseReason CloseReason = EChannelCloseReason::Destroyed;
467 Цикл с условием — while( OutRec && OutRec->ReceivedAck )
469   Если (OutRec->bOpen)
471     Объявляет — bool OpenFinished = true;
472     Если (OutRec->bPartial)
475       Объявляет — FOutBunch* OpenBunch = OutRec;
476       Цикл с условием — while (OpenBunch)
478         Вызывает UE_LOGF(LogNet, VeryVerbose, "   Channel %i open partials %d ackd %d final %d ", ChIndex, OpenBunch->PacketId, OpenBunch->ReceivedAck, OpenBunch->bPartialFinal)
480         Если (!OpenBunch->ReceivedAck)
482           Записывает в OpenFinished значение false
483           Выходит из ближайшего цикла или switch — break;
485         Если (OpenBunch->bPartialFinal)
487           Выходит из ближайшего цикла или switch — break;
490         Записывает в OpenBunch значение OpenBunch->Next
493     Если (OpenFinished)
495       Вызывает UE_LOGF(LogNet, VeryVerbose, "Channel %i is fully acked. PacketID: %d", ChIndex, OutRec->PacketId )
496       Записывает в OpenAcked значение 1
498     Иначе
501       Выходит из ближайшего цикла или switch — break;
505   Записывает в bCleanup значение bCleanup || !!OutRec->bClose
507   Если (OutRec->bClose)
509     Записывает в CloseReason значение OutRec->CloseReason
512   Объявляет — FOutBunch* Release = OutRec;
513   Записывает в OutRec значение OutRec->Next
514   Операция — delete Release
515   Операция — NumOutRec--
518 Если (OpenTemporary && OpenAcked)
521   Вызывает UE_LOGF(LogNetDormancy, Verbose, "ReceivedAcks: Cleaning up after close acked. CloseReason: %ls %ls", LexToString(CloseReason), *Describe())
523   Вызывает check(!OutRec)
524   Вызывает ConditionalCleanUp(false, CloseReason)
526 Иначе
526   Если (bCleanup)
530     Вызывает UE_LOGF(LogNetDormancy, Verbose, "ReceivedAcks: Channel queued for cleaning up after close acked. CloseReason: %ls %ls", LexToString(CloseReason), *Describe())
532     Вызывает check(!OutRec)
533     Записывает в OutCloseReason значение CloseReason
534     Возвращает true
537 Возвращает false
```

<a id="sym-1324436"></a>

## UChannel::ReceivedAcks

Source/Runtime/Engine/Private/DataChannel.cpp, строка 540 · function

```
void UChannel::ReceivedAcks()
```

AST · строки 540–547

```
542 Объявляет — EChannelCloseReason CloseReason;
543 Если (ReceivedAcks(CloseReason))
545   Вызывает ConditionalCleanUp(false, CloseReason)
```

<a id="sym-1324437"></a>

## UChannel::Tick

Source/Runtime/Engine/Private/DataChannel.cpp, строка 549 · function

```
void UChannel::Tick()
```

AST · строки 549–556

```
551 Вызывает checkSlow(Connection->Channels[ChIndex]==this)
552 Если (bPendingDormancy && ReadyForDormancy())
554   Вызывает BecomeDormant()
```

<a id="sym-1324438"></a>

## UChannel::AssertInSequenced

Source/Runtime/Engine/Private/DataChannel.cpp, строка 559 · function

```
void UChannel::AssertInSequenced()
```

AST · строки 559–566

```
561 Ветка препроцессора — #if DO_CHECK
563   Цикл — for( FInBunch* In=InRec; In && In->Next; In=In->Next )
564     Вызывает check(In->Next->ChSequence>In->ChSequence)
```

<a id="sym-1324439"></a>

## UChannel::ReceivedSequencedBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 569 · function

```
bool UChannel::ReceivedSequencedBunch(FInBunch & Bunch)
```

AST · строки 569–600

```
571 Вызывает SCOPED_NAMED_EVENT(UChannel_ReceivedSequencedBunch, FColor::Green)
573 Если ( !Closing )
575   Вызывает ReceivedBunch( Bunch )
579 Если ( Bunch.bClose )
581   Записывает в Dormant значение (Bunch.CloseReason == EChannelCloseReason::Dormancy)
584   Если ( InRec )
586     Вызывает ensureMsgf(false, TEXT("Close Anomaly %i / %i"), Bunch.ChSequence, InRec->ChSequence )
589   Если ( ChIndex == 0 )
591     Вызывает UE_LOGF(LogNet, Log, "UChannel::ReceivedSequencedBunch: Bunch.bClose == true. ChIndex == 0. Calling ConditionalCleanUp." )
594   Вызывает UE_LOGF(LogNetTraffic, Log, "UChannel::ReceivedSequencedBunch: Bunch.bClose == true. Calling ConditionalCleanUp. ChIndex: %i Reason: %ls", ChIndex, LexToString(Bunch.CloseReason))
596   Вызывает ConditionalCleanUp(false, Bunch.CloseReason)
597   Возвращает true
599 Возвращает false
```

<a id="sym-1324440"></a>

## UChannel::ReceivedRawBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 603 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UChannel::ReceivedRawBunch(FInBunch & Bunch,bool & bOutSkipAck)
```

AST · строки 603–756

```
605 Вызывает SCOPE_CYCLE_COUNTER(Stat_ChannelReceivedRawBunch)
607 Вызывает SCOPED_NAMED_EVENT(UChannel_ReceivedRawBunch, FColor::Green)
611 Если ( Bunch.bHasPackageMapExports && !Connection->IsInternalAck() )
613   Вызывает Cast<UPackageMapClient>( Connection->PackageMap )->ReceiveNetGUIDBunch( Bunch )
615   Если ( Bunch.IsError() )
617     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ReceivedNetGUIDBunchFail)
619     Вызывает UE_LOGF( LogNetTraffic, Error, "UChannel::ReceivedRawBunch: Bunch.IsError() after ReceiveNetGUIDBunch. ChIndex: %i", ChIndex )
621     Завершает вызов без значения
625 Если ( Connection->IsInternalAck() && Broken )
627   Если (Bunch.bClose && (!Bunch.bPartial || Bunch.bPartialFinal))
629     Вызывает UE_LOGF(LogNetTraffic, Log, "Replay handling a close bunch for a broken channel: %ls", *Bunch.ToString())
631     Записывает в Dormant значение (Bunch.CloseReason == EChannelCloseReason::Dormancy)
632     Вызывает ConditionalCleanUp(true, Bunch.CloseReason)
635   Завершает вызов без значения
638 Вызывает check(Connection->Channels[ChIndex]==this)
640 Если ( Bunch.bReliable && Bunch.ChSequence != Connection->InReliable[ChIndex] + 1 )
643   Вызывает check( !Connection->IsInternalAck() )
645   Вызывает checkSlow(!Bunch.bOpen)
648   Вызывает check(Bunch.ChSequence>Connection->InReliable[ChIndex])
652   Если (Bunch.bPartialCustomExportsFinal)
654     Вызывает UE_LOGF(LogNetPartialBunch, Warning, "New Pessimistic Nak Performed on %ls", *Bunch.ToString())
655     Записывает в bOutSkipAck значение true
659   Вызывает UE_LOGF(LogNetTraffic, Log, "      Queuing bunch with unreceived dependency: %d / %d", Bunch.ChSequence, Connection->InReliable[ChIndex]+1 )
660   Объявляет — FInBunch** InPtr;
661   Цикл — for( InPtr=&InRec; *InPtr; InPtr=&(*InPtr)->Next )
663     Если ( Bunch.ChSequence==(*InPtr)->ChSequence )
666       Завершает вызов без значения
668     Иначе
668       Если ( Bunch.ChSequence<(*InPtr)->ChSequence )
671         Выходит из ближайшего цикла или switch — break;
675   Объявляет — FInBunch* New = new FInBunch(Bunch);
676   Записывает в New->Next значение *InPtr
677   Записывает в *InPtr значение New
678   Операция — NumInRec++
679   Вызывает Connection->GetDriver()->GetMetrics()->SetMaxInt(UE::Net::Metric::IncomingReliableMessageQueueMaxSize, NumInRec)
681   Если ( NumInRec >= RELIABLE_BUFFER )
683     Вызывает Bunch.SetError()
684     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::MaxReliableExceeded)
686     Вызывает UE_LOGF( LogNetTraffic, Error, "UChannel::ReceivedRawBunch: Too many reliable messages queued up" )
688     Завершает вызов без значения
691   Вызывает checkSlow(NumInRec<=RELIABLE_BUFFER)
694 Иначе
696   Объявляет — bool bDeleted = ReceivedNextBunch( Bunch, bOutSkipAck );
698   Если ( Bunch.IsError() )
700     Вызывает UE_LOGF( LogNetTraffic, Error, "UChannel::ReceivedRawBunch: Bunch.IsError() after ReceivedNextBunch 1" )
702     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ReceivedNextBunchFail)
704     Завершает вызов без значения
707   Если (bDeleted)
709     Завершает вызов без значения
713   Цикл с условием — while( InRec )
716     Вызывает check( !Connection->IsInternalAck() )
718     Если ( InRec->ChSequence!=Connection->InReliable[ChIndex]+1 )
719       Выходит из ближайшего цикла или switch — break;
720     Вызывает UE_LOGF(LogNetTraffic, Log, "      Channel %d Unleashing queued bunch", ChIndex )
721     Объявляет — FInBunch* Release = InRec;
722     Записывает в InRec значение InRec->Next
723     Операция — NumInRec--
726     Записывает в Release->Next значение nullptr
730     Объявляет — bool bLocalSkipAck = false;
732     Записывает в bDeleted значение ReceivedNextBunch( *Release, bLocalSkipAck )
734     Если ( bLocalSkipAck )
736       Вызывает UE_LOGF( LogNetTraffic, Warning, "UChannel::ReceivedRawBunch: bLocalSkipAck == true for already acked packet" )
739     Если ( Bunch.IsError() )
741       Вызывает UE_LOGF( LogNetTraffic, Error, "UChannel::ReceivedRawBunch: Bunch.IsError() after ReceivedNextBunch 2" )
743       Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ReceivedNextBunchQueueFail)
745       Завершает вызов без значения
748     Операция — delete Release
749     Если (bDeleted)
751       Завершает вызов без значения
```

<a id="sym-1324441"></a>

## LogPartialBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 759 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void LogPartialBunch(const FString & Label,const FInBunch & UberBunch,const FInBunch & PartialBunch)
```

AST с фрагментами · строки 759–766

```
762 Если (UE_LOG_ACTIVE(LogNetPartialBunch, Verbose))
764   Вызывает UE_LOG(LogNetPartialBunch, Verbose, TEXT("%s Channel: %d ChSequence: %d. NumBits Total: %" INT64_FMT ". NumBytes Left: %" INT64_FMT ". Rel: %d CRC 0x%X"), *Label, PartialBunch.ChIndex, PartialBunch.ChSequence, PartialBunch.GetNumBits(), UberBunch.GetBytesLeft(), UberBunch.bReliable, FCrc::MemCrc_DEPRECATED(PartialBunch.GetData(), PartialBunch.GetNumBytes()))
```

<a id="sym-1324442"></a>

## UChannel::ReceivedNextBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 768 · function

```
bool UChannel::ReceivedNextBunch(FInBunch & Bunch,bool & bOutSkipAck)
```

AST с фрагментами · строки 768–1084

```
776 Если ( Bunch.bReliable )
779   Вызывает check( Bunch.ChSequence == Connection->InReliable[Bunch.ChIndex] + 1 )
781   Записывает в Connection->InReliable[Bunch.ChIndex] значение Bunch.ChSequence
784 Объявляет — FInBunch* HandleBunch = &Bunch;
785 Если (Bunch.bPartial)
787   Записывает в HandleBunch значение NULL
788   Если (Bunch.bPartialInitial)
792     Если (InPartialBunch != NULL)
794       Если (!InPartialBunch->bPartialFinal)
796         Если ( InPartialBunch->bReliable )
798           Если ( Bunch.bReliable )
800             Вызывает UE_LOGF(LogNetPartialBunch, Warning, "Reliable partial trying to destroy reliable partial 1. %ls", *Describe())
802             Вызывает Bunch.SetError()
803             Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialInitialReliableDestroy)
805             Возвращает false
807           Вызывает UE_LOGF(LogNetPartialBunch, Log, "Unreliable partial trying to destroy reliable partial 1" )
808           Записывает в bOutSkipAck значение true
809           Возвращает false
813         Вызывает UE_LOGF(LogNetPartialBunch, Verbose, "Incomplete partial bunch. Channel: %d ChSequence: %d", InPartialBunch->ChIndex, InPartialBunch->ChSequence)
816       Операция — delete InPartialBunch
817       Записывает в InPartialBunch значение NULL
820     Записывает в InPartialBunch значение new FInBunch(Bunch, false)
822     Если ( InPartialBunch!=nullptr )
824       Если ( !Bunch.bHasPackageMapExports && Bunch.GetBitsLeft() > 0 )
827         Если ( !Bunch.bPartialCustomExportsFinal && Bunch.GetBitsLeft() % 8 != 0 )
829           Вызывает UE_LOG(LogNetPartialBunch, Warning, TEXT("Corrupt partial bunch. Initial partial bunches are expected to be byte-aligned. BitsLeft = %" INT64_FMT ". %s"), Bunch.GetBitsLeft(), *Describe())
831           Вызывает Bunch.SetError()
832           Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialInitialNonByteAligned)
834           Возвращает false
837         Вызывает InPartialBunch->AppendDataFromChecked( Bunch.GetDataPosChecked(), Bunch.GetBitsLeft() )
839         Вызывает LogPartialBunch(TEXT("Received new partial bunch."), Bunch, *InPartialBunch)
841       Иначе
843         Вызывает LogPartialBunch(TEXT("Received New partial bunch. It only contained NetGUIDs."), Bunch, *InPartialBunch)
847   Иначе
855     Объявляет — bool bSequenceMatches = false;
856     Если (InPartialBunch)
858       Объявляет — const bool bReliableSequencesMatches = Bunch.ChSequence == InPartialBunch->ChSequence + 1;
859       Объявляет — const bool bUnreliableSequenceMatches = bReliableSequencesMatches || (Bunch.ChSequence == InPartialBunch->ChSequence);
864       Записывает в bSequenceMatches значение InPartialBunch->bReliable ? bReliableSequencesMatches : bUnreliableSequenceMatches
867     Если ( InPartialBunch && !InPartialBunch->bPartialFinal && bSequenceMatches && InPartialBunch->bReliable == Bunch.bReliable )
870       Вызывает UE_LOG(LogNetPartialBunch, Verbose, TEXT("Merging Partial Bunch: %" INT64_FMT " Bits."), Bunch.GetBitsLeft() )
871       Вызывает UE_LOGF(LogNetPartialBunch, VeryVerbose, " %ls", *Bunch.ToString() )
873       Если ( !Bunch.bHasPackageMapExports && Bunch.GetBitsLeft() > 0 )
875         Вызывает InPartialBunch->AppendDataFromChecked( Bunch.GetDataPosChecked(), Bunch.GetBitsLeft() )
880       Если (!Bunch.bHasPackageMapExports && !Bunch.bPartialCustomExportsFinal && !Bunch.bPartialFinal && (Bunch.GetBitsLeft() % 8 != 0))
882         Вызывает UE_LOG(LogNetPartialBunch, Warning, TEXT("Corrupt partial bunch. Non-final partial bunches are expected to be byte-aligned. bHasPackageMapExports = %d, bPartialFinal = %d, BitsLeft = %" INT64_FMT ". %s"), Bunch.bHasPackageMapExports ? 1 : 0, Bunch.bPartialFinal ? 1 : 0, Bunch.GetBitsLeft(), *Describe())
885         Вызывает Bunch.SetError()
886         Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialNonByteAligned)
888         Возвращает false
892       Записывает в InPartialBunch->ChSequence значение Bunch.ChSequence
894       Если (Bunch.bPartialFinal)
896         Вызывает LogPartialBunch(TEXT("Completed Partial Bunch."), Bunch, *InPartialBunch)
898         Если ( Bunch.bHasPackageMapExports )
901           Вызывает UE_LOGF(LogNetPartialBunch, Warning, "Corrupt partial bunch. Final partial bunch has package map exports. %ls", *Describe())
903           Вызывает Bunch.SetError()
904           Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialFinalPackageMapExports)
906           Возвращает false
909         Записывает в HandleBunch значение InPartialBunch
911         Записывает в InPartialBunch->bPartialFinal значение true
912         Записывает в InPartialBunch->bClose значение Bunch.bClose
913         Записывает в InPartialBunch->CloseReason значение Bunch.CloseReason
914         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InPartialBunch->bIsReplicationPaused = Bunch.bIsReplicationPaused;
916         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InPartialBunch->bHasMustBeMappedGUIDs = Bunch.bHasMustBeMappedGUIDs;
919       Иначе
921         Вызывает LogPartialBunch(TEXT("Received Partial Bunch."), Bunch, *InPartialBunch)
924     Иначе
929       Вызывает check( !Connection->IsInternalAck())
931       Записывает в bOutSkipAck значение true
933       Если ( InPartialBunch && InPartialBunch->bReliable )
935         Если ( Bunch.bReliable )
937           Вызывает UE_LOGF(LogNetPartialBunch, Warning, "Reliable partial trying to destroy reliable partial 2. %ls", *Describe())
939           Вызывает Bunch.SetError()
940           Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialMergeReliableDestroy)
942           Возвращает false
945         Вызывает UE_LOGF( LogNetPartialBunch, Log, "Unreliable partial trying to destroy reliable partial 2" )
946         Возвращает false
949       Если (UE_LOG_ACTIVE(LogNetPartialBunch,Verbose))
951         Если (InPartialBunch)
953           Вызывает LogPartialBunch(TEXT("Received Partial Bunch Out of Sequence."), Bunch, *InPartialBunch)
955         Иначе
957           Вызывает UE_LOGF(LogNetPartialBunch, Verbose, "Received Partial Bunch Out of Sequence when InPartialBunch was NULL!")
961       Если (InPartialBunch)
963         Операция — delete InPartialBunch
964         Записывает в InPartialBunch значение NULL
971   Если (InPartialBunch && IsBunchTooLarge(Connection, InPartialBunch))
973     Вызывает UE_LOG(LogNetPartialBunch, Error, TEXT("Received a partial bunch exceeding max allowed size. BunchSize=%" INT64_FMT ", MaximumSize=%d Channel: %s"), InPartialBunch->GetNumBytes(), NetMaxConstructedPartialBunchSizeBytes, *Describe())
975     Вызывает Bunch.SetError()
976     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::PartialTooLarge)
978     Возвращает false
984   Если (!bOutSkipAck && Bunch.bPartialCustomExportsFinal)
986     Вызывает UE_LOGF(LogNetPartialBunch, Verbose, "Partial CustomExports Bunch (ChSequence %d PacketId %d) is being processed.", Bunch.ChSequence, Bunch.PacketId)
988     Вызывает ensureMsgf(!HandleBunch, TEXT("Code logic error:  CustomExports Bunch is going to be read as if it contains other data"))
989     Вызывает ensureMsgf(!Bunch.bPartialFinal, TEXT("CustomExports Bunch was also marked as the final bunch (therefore no data depended on this)"))
990     Вызывает ensureMsgf(InPartialBunch, TEXT("CustomExports Bunch was not properly merged into a Partial Bunch"))
991     Если (InPartialBunch && !Connection->IsInternalAck())
993       Записывает в InPartialBunch->bPartialCustomExportsFinal значение Bunch.bPartialCustomExportsFinal
994       Вызывает CastChecked<UPackageMapClient>(Connection->PackageMap)->ReceiveCustomExportsBunch(*InPartialBunch)
996       Если (InPartialBunch->IsError())
998         Вызывает AddToChainResultPtr(InPartialBunch->ExtendedError, ENetCloseResult::ReceivedNetGUIDBunchFail)
999         Вызывает UE_LOGF(LogNetTraffic, Error, "UChannel::ReceivedRawBunch: Bunch.IsError() after ReceiveCustomExportsBunch. ChIndex: %i", ChIndex)
1000         Возвращает false
1004       Вызывает InPartialBunch->ResetData(*InPartialBunch, 0, InPartialBunch->GetNumBits())
1005       Записывает в InPartialBunch->bPartialCustomExportsFinal значение false
1010 Если ( HandleBunch != NULL )
1012   Объявляет — const bool bBothSidesCanOpen = Connection->Driver && Connection->Driver->ChannelDefinitionMap[ChName].bServerOpen && Connection->Driver->ChannelDefinitionMap[ChName].bClientOpen;
1014   Если ( HandleBunch->bOpen )
1016     Если ( !bBothSidesCanOpen )
1019       Вызывает checkf(!OpenedLocally, TEXT("Received channel open command for channel that was already opened locally. %s"), *Describe())
1021       Если (!ensure( OpenPacketId.First == INDEX_NONE && OpenPacketId.Last == INDEX_NONE ))
1023         Вызывает UE_LOGF( LogNetTraffic, Error, "Received channel open command for channel that was already opened locally. %ls", *Describe() )
1025         Вызывает Bunch.SetError()
1026         Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::AlreadyOpen)
1028         Возвращает false
1035     Записывает в OpenPacketId.First значение HandleBunch->PacketId
1036     Записывает в OpenPacketId.Last значение Bunch.PacketId
1037     Записывает в OpenAcked значение true
1039     Вызывает UE_LOGF( LogNetTraffic, Verbose, "ReceivedNextBunch: Channel now fully open. ChIndex: %i, OpenPacketId.First: %i, OpenPacketId.Last: %i", ChIndex, OpenPacketId.First, OpenPacketId.Last )
1042   Если ( !bBothSidesCanOpen )
1046     Если ( !OpenedLocally && !OpenAcked )
1048       Если ( HandleBunch->bReliable )
1050         Вызывает UE_LOGF( LogNetTraffic, Error, "ReceivedNextBunch: Reliable bunch before channel was fully open. ChSequence: %i, OpenPacketId.First: %i, OpenPacketId.Last: %i, bPartial: %i, %ls", Bunch.ChSequence, OpenPacketId.First, OpenPacketId.Last, ( int32 )HandleBunch->bPartial, *Describe() )
1052         Вызывает Bunch.SetError()
1053         Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ReliableBeforeOpen)
1055         Возвращает false
1058       Если ( !ensure( !Connection->IsInternalAck()) )
1061         Записывает в Broken значение 1
1062         Возвращает false
1066       Записывает в bOutSkipAck значение true
1068       Вызывает UE_LOGF( LogNetTraffic, Verbose, "ReceivedNextBunch: Skipping bunch since channel isn't fully open. ChIndex: %i", ChIndex )
1069       Возвращает false
1075     Вызывает check( OpenPacketId.First != INDEX_NONE )
1076     Вызывает check( OpenPacketId.Last != INDEX_NONE )
1080   Возвращает ReceivedSequencedBunch( *HandleBunch )
1083 Возвращает false
```

<a id="sym-1324443"></a>

## UChannel::AppendExportBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1087 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

AST · строки 1087–1093

```
1089 Объявляет — UPackageMapClient * PackageMapClient = CastChecked< UPackageMapClient >( Connection->PackageMap );
1092 Вызывает PackageMapClient->AppendExportBunches( OutExportBunches )
```

<a id="sym-1324444"></a>

## UChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1096 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FOutBunch * > UChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

AST · строки 1096–1100

```
1098 Объявляет — UPackageMapClient* PackageMapClient = CastChecked< UPackageMapClient >(Connection->PackageMap);
1099 Возвращает PackageMapClient->GetAdditionalRequiredBunches(OutgoingBunch, Flags)
```

<a id="sym-1324445"></a>

## UChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1103 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

AST · строки 1103–1134

```
1105 Объявляет — UPackageMapClient * PackageMapClient = CastChecked< UPackageMapClient >( Connection->PackageMap );
1107 Объявляет — TArray< FNetworkGUID >& MustBeMappedGuidsInLastBunch = PackageMapClient->GetMustBeMappedGuidsInLastBunch();
1109 Если ( MustBeMappedGuidsInLastBunch.Num() > 0 )
1112   Объявляет — FOutBunch TempBunch( *Bunch );
1114   Вызывает Bunch->Reset()
1117   Объявляет — uint16 NumMustBeMappedGUIDs = MustBeMappedGuidsInLastBunch.Num();
1118   Операция — *Bunch << NumMustBeMappedGUIDs
1120   Перебор — for (FNetworkGUID& NetGUID : MustBeMappedGuidsInLastBunch)
1122     Операция — *Bunch << NetGUID
1125   Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackMustBeMappedGuids(NumMustBeMappedGUIDs, Bunch->GetNumBits(), Connection))
1128   Вызывает Bunch->SerializeBits( TempBunch.GetData(), TempBunch.GetNumBits() )
1130   Записывает в Bunch->bHasMustBeMappedGUIDs значение 1
1132   Вызывает MustBeMappedGuidsInLastBunch.Reset()
```

<a id="sym-1324446"></a>

## UActorChannel::UActorChannel

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1139 · function

```
UActorChannel::UActorChannel(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1139–1149

```
1140 Инициализирует — : UChannel(ObjectInitializer) #if !UE_BUILD_SHIPPING , bBlockChannelFailure(false)
1145 Записывает в ChName значение NAME_Actor
1146 Записывает в bClearRecentActorRefs значение true
1147 Записывает в bHoldQueuedExportBunchesAndGUIDs значение false
1148 Записывает в QueuedCloseReason значение EChannelCloseReason::Destroyed
```

<a id="sym-1324447"></a>

## UActorChannel::~UActorChannel

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1152 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UActorChannel::~UActorChannel()
```

AST · строки 1152–1155

```
1153 Пустое тело функции.
```

<a id="sym-1324448"></a>

## UActorChannel::AppendExportBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1158 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UActorChannel::AppendExportBunches(TArray<FOutBunch * > & OutExportBunches)
```

AST с фрагментами · строки 1158–1189

```
1160 Вызывает ensureMsgf(false, TEXT("%hs is deprecated. Use GetAdditionalRequiredBunches"), __func__)
1162 Если (bHoldQueuedExportBunchesAndGUIDs)
1164   Завершает вызов без значения
1167 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Super::AppendExportBunches( OutExportBunches );
1169 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // We don't want to append QueuedExportBunches to these bunches, since these were for queued RPC's, and we don't want to record RPC's during bResendAllDataSinceOpen if ( Connection->ResendAllDataState == EResendAllDataState::None )
1175 Перебор — for ( const FOutBunch* ExportBunch : QueuedExportBunches )
1177   Если ( ExportBunch != nullptr )
1179     Вызывает NETWORK_PROFILER( GNetworkProfiler.TrackExportBunch( ExportBunch->GetNumBits(), Connection ) )
1183 Если ( QueuedExportBunches.Num() )
1185   Вызывает OutExportBunches.Append( QueuedExportBunches )
1186   Вызывает QueuedExportBunches.Empty()
```

<a id="sym-1324449"></a>

## UActorChannel::GetAdditionalRequiredBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1191 · function

```
TArray<FOutBunch * > UActorChannel::GetAdditionalRequiredBunches(const FOutBunch & OutgoingBunch,EChannelGetAdditionalRequiredBunchesFlags Flags)
```

AST · строки 1191–1221

```
1193 Объявляет — TArray<FOutBunch*> AdditionalBunches;
1197 Обновляет Flags операцией |= с bHoldQueuedExportBunchesAndGUIDs ? EChannelGetAdditionalRequiredBunchesFlags::SkipNetGUIDExports : EChannelGetAdditionalRequiredBunchesFlags::None
1199 Записывает в AdditionalBunches значение Super::GetAdditionalRequiredBunches(OutgoingBunch, Flags)
1202 Если (Connection->ResendAllDataState == EResendAllDataState::None)
1205   Перебор — for (const FOutBunch* ExportBunch : QueuedExportBunches)
1207     Если (ExportBunch != nullptr)
1209       Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackExportBunch(ExportBunch->GetNumBits(), Connection))
1213   Если (QueuedExportBunches.Num())
1215     Вызывает AdditionalBunches.Append(QueuedExportBunches)
1216     Вызывает QueuedExportBunches.Empty()
1220 Возвращает AdditionalBunches
```

<a id="sym-1324450"></a>

## UActorChannel::AppendMustBeMappedGuids

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1223 · function

```
void UActorChannel::AppendMustBeMappedGuids(FOutBunch * Bunch)
```

AST · строки 1223–1247

```
1225 Если (bHoldQueuedExportBunchesAndGUIDs)
1227   Завершает вызов без значения
1231 Если ( Connection->ResendAllDataState == EResendAllDataState::None )
1233   Если ( QueuedMustBeMappedGuidsInLastBunch.Num() > 0 )
1236     Объявляет — UPackageMapClient * PackageMapClient = CastChecked< UPackageMapClient >( Connection->PackageMap );
1238     Вызывает PackageMapClient->GetMustBeMappedGuidsInLastBunch().Append( QueuedMustBeMappedGuidsInLastBunch )
1240     Вызывает QueuedMustBeMappedGuidsInLastBunch.Reset()
1246 Вызывает Super::AppendMustBeMappedGuids( Bunch )
```

<a id="sym-1324451"></a>

## UChannel::SendBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1249 · function

```
FPacketIdRange UChannel::SendBunch(FOutBunch * Bunch,bool Merge)
```

AST с фрагментами · строки 1249–1521

```
1251 Вызывает LLM_SCOPE_BYTAG(NetChannel)
1253 Если (!ensure(ChIndex != -1))
1256   Возвращает FPacketIdRange(INDEX_NONE)
1259 Если (!ensureMsgf(!IsBunchTooLarge(Connection, Bunch), TEXT("Attempted to send bunch exceeding max allowed size. BunchSize=%" INT64_FMT ", MaximumSize=%d Channel: %s"), Bunch->GetNumBytes(), NetMaxConstructedPartialBunchSizeBytes, *Describe()))
1261   Вызывает UE_LOG(LogNetPartialBunch, Error, TEXT("Attempted to send bunch exceeding max allowed size. BunchSize=%" INT64_FMT ", MaximumSize=%d Channel: %s"), Bunch->GetNumBytes(), NetMaxConstructedPartialBunchSizeBytes, *Describe())
1262   Вызывает Bunch->SetError()
1263   Возвращает FPacketIdRange(INDEX_NONE)
1266 Вызывает check(!Closing)
1267 Вызывает checkf(Connection->Channels[ChIndex]==this, TEXT("This: %s, Connection->Channels[ChIndex]: %s"), *Describe(), Connection->Channels[ChIndex] ? *Connection->Channels[ChIndex]->Describe() : TEXT("Null"))
1268 Вызывает check(!Bunch->IsError())
1269 Вызывает check( !Bunch->bHasPackageMapExports )
1273 Объявляет — const bool bDormancyClose = Bunch->bClose && (Bunch->CloseReason == EChannelCloseReason::Dormancy);
1275 Если (OpenedLocally && ((OpenPacketId.First == INDEX_NONE) || ((Connection->ResendAllDataState != EResendAllDataState::None) && !bDormancyClose)))
1277   Объявляет — bool bOpenBunch = true;
1279   Если (Connection->ResendAllDataState == EResendAllDataState::SinceCheckpoint)
1281     Записывает в bOpenBunch значение !bOpenedForCheckpoint
1282     Записывает в bOpenedForCheckpoint значение true
1285   Если (bOpenBunch)
1287     Записывает в Bunch->bOpen значение 1
1288     Записывает в OpenTemporary значение !Bunch->bReliable
1293 Вызывает check(!OpenTemporary || !Bunch->bReliable)
1296 Объявляет — const int64 MAX_SINGLE_BUNCH_SIZE_BITS = Connection->GetMaxSingleBunchSizeBits();
1299 Объявляет — const int64 MAX_SINGLE_BUNCH_SIZE_BYTES = MAX_SINGLE_BUNCH_SIZE_BITS / 8;
1302 Объявляет — const int64 MAX_PARTIAL_BUNCH_SIZE_BITS = MAX_SINGLE_BUNCH_SIZE_BYTES * 8;
1304 Объявляет — TArray<FOutBunch*>& OutgoingBunches = Connection->GetOutgoingBunches();
1305 Вызывает OutgoingBunches.Reset()
1309 Если (!Connection->IsInternalAck())
1311   Записывает в OutgoingBunches значение GetAdditionalRequiredBunches(*Bunch)
1314 Если ( OutgoingBunches.Num() )
1318   Записывает в Merge значение false
1321 Если ( Connection->Driver->IsServer() )
1324   Вызывает UE_NET_TRACE_SCOPE(MustBeMappedGuids_IsAtStartOfBunch, *Bunch, GetTraceCollector(*Bunch), ENetTraceVerbosity::Trace)
1327   Вызывает AppendMustBeMappedGuids( Bunch )
1329   Если ( Bunch->bHasMustBeMappedGUIDs )
1332     Записывает в Merge значение false
1339 Объявляет — int32 PreExistingBits = 0;
1340 Объявляет — FOutBunch* OutBunch = NULL;
1341 Если ( Merge && Connection->LastOut.ChIndex == Bunch->ChIndex && Connection->LastOut.bReliable == Bunch->bReliable // Don't merge bunches of different reliability, since for example a reliable RPC can cause a bunch with properties to become reliable, introducing unnecessary latency for the properties. && Connection->AllowMerge && Connection->LastEnd.GetNumBits() && Connection->LastEnd.GetNumBits()==Connection->SendBuffer.GetNumBits() && Connection->LastOut.GetNumBits() + Bunch->GetNumBits() <= MAX_SINGLE_BUNCH_SIZE_BITS )
1351   Вызывает check(!Connection->LastOut.IsError())
1352   Записывает в PreExistingBits значение Connection->LastOut.GetNumBits()
1353   Вызывает Connection->LastOut.SerializeBits( Bunch->GetData(), Bunch->GetNumBits() )
1354   Обновляет Connection->LastOut.bOpen операцией |= с Bunch->bOpen
1355   Обновляет Connection->LastOut.bClose операцией |= с Bunch->bClose
1356   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1357     Вызывает SetTraceCollector(Connection->LastOut, GetTraceCollector(*Bunch))
1358     Вызывает SetTraceCollector(*Bunch, nullptr)
1361   Записывает в OutBunch значение Connection->LastOutBunch
1362   Записывает в Bunch значение &Connection->LastOut
1363   Вызывает check(!Bunch->IsError())
1364   Вызывает Connection->PopLastStart()
1365   Операция — Connection->Driver->OutBunches--
1371 Если ( Bunch->GetNumBits() > MAX_SINGLE_BUNCH_SIZE_BITS )
1373   Объявляет — uint8 *data = Bunch->GetData();
1374   Объявляет — int64 bitsLeft = Bunch->GetNumBits();
1375   Записывает в Merge значение false
1377   Цикл с условием — while(bitsLeft > 0)
1379     Объявляет — FOutBunch * PartialBunch = new FOutBunch(this, false);
1380     Объявляет — int64 bitsThisBunch = FMath::Min<int64>(bitsLeft, MAX_PARTIAL_BUNCH_SIZE_BITS);
1381     Вызывает PartialBunch->SerializeBits(data, bitsThisBunch)
1383     Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1385       Вызывает SetTraceCollector(*PartialBunch, GetTraceCollector(*Bunch))
1386       Вызывает SetTraceCollector(*Bunch, nullptr)
1389     Вызывает OutgoingBunches.Add(PartialBunch)
1391     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1392       Записывает в PartialBunch->DebugString значение FString::Printf(TEXT("Partial[%d]: %s"), OutgoingBunches.Num(), *Bunch->DebugString)
1395     Обновляет bitsLeft операцией -= с bitsThisBunch
1396     Обновляет data операцией += с (bitsThisBunch >> 3)
1398     Вызывает UE_LOG(LogNetPartialBunch, Log, TEXT("	Making partial bunch from content bunch. bitsThisBunch: %" INT64_FMT " bitsLeft: %" INT64_FMT), bitsThisBunch, bitsLeft )
1400     Вызывает ensure(bitsLeft == 0 || bitsThisBunch % 8 == 0)
1403 Иначе
1405   Вызывает OutgoingBunches.Add(Bunch)
1412 Объявляет — FPacketIdRange PacketIdRange;
1414 Объявляет — const bool bOverflowsReliable = (NumOutRec + OutgoingBunches.Num() >= RELIABLE_BUFFER + Bunch->bClose);
1416 Если ((GCVarNetPartialBunchReliableThreshold > 0) && (OutgoingBunches.Num() >= GCVarNetPartialBunchReliableThreshold) && !Connection->IsInternalAck())
1418   Если (!bOverflowsReliable)
1420     Вызывает UE_LOGF(LogNetPartialBunch, Log, "	OutgoingBunches.Num (%d) exceeds reliable threashold (%d). Making bunches reliable. Property replication will be paused on this channel until these are ACK'd.", OutgoingBunches.Num(), GCVarNetPartialBunchReliableThreshold)
1421     Записывает в Bunch->bReliable значение true
1422     Записывает в bPausedUntilReliableACK значение true
1424   Иначе
1427     Вызывает UE_LOGF(LogNetPartialBunch, Warning, "	OutgoingBunches.Num (%d) exceeds reliable threashold (%d) but this would overflow the reliable buffer! Consider sending less stuff. Channel: %ls", OutgoingBunches.Num(), GCVarNetPartialBunchReliableThreshold, *Describe())
1431 Если (Bunch->bReliable && bOverflowsReliable)
1433   Вызывает UE_LOGF(LogNetPartialBunch, Warning, "SendBunch: Reliable partial bunch overflows reliable buffer! %ls", *Describe() )
1434   Вызывает UE_LOGF(LogNetPartialBunch, Warning, "   Num OutgoingBunches: %d. NumOutRec: %d", OutgoingBunches.Num(), NumOutRec )
1435   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PrintReliableBunchBuffer();
1437   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Bail out, we can't recover from this (without increasing RELIABLE_BUFFER) FString ErrorMsg = NSLOCTEXT("NetworkErrors", "ClientReliableBufferOverflow", "Outgoing reliable buffer overflow").ToString();
1442   Вызывает Connection->SendCloseReason(ENetCloseResult::ReliableBufferOverflow)
1443   Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg)
1444   Вызывает Connection->FlushNet(true)
1445   Вызывает Connection->Close(ENetCloseResult::ReliableBufferOverflow)
1447   Возвращает PacketIdRange
1450 Вызывает UE_CLOGF((OutgoingBunches.Num() > 1), LogNetPartialBunch, Log, "Sending %d Bunches. Channel: %d %ls", OutgoingBunches.Num(), Bunch->ChIndex, *Describe())
1451 Цикл — for( int32 PartialNum = 0; PartialNum < OutgoingBunches.Num(); ++PartialNum)
1453   Объявляет — FOutBunch * NextBunch = OutgoingBunches[PartialNum];
1455   Записывает в NextBunch->bReliable значение Bunch->bReliable
1456   Записывает в NextBunch->bOpen значение Bunch->bOpen
1457   Записывает в NextBunch->bClose значение Bunch->bClose
1458   Записывает в NextBunch->CloseReason значение Bunch->CloseReason
1459   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NextBunch->bIsReplicationPaused = Bunch->bIsReplicationPaused;
1461   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NextBunch->ChIndex = Bunch->ChIndex;
1463   Записывает в NextBunch->ChName значение Bunch->ChName
1465   Если ( !(NextBunch->bHasPackageMapExports || NextBunch->bPartialCustomExportsFinal))
1467     Обновляет NextBunch->bHasMustBeMappedGUIDs операцией |= с Bunch->bHasMustBeMappedGUIDs
1470   Если (OutgoingBunches.Num() > 1)
1472     Записывает в NextBunch->bPartial значение 1
1473     Записывает в NextBunch->bPartialInitial значение (PartialNum == 0 ? 1: 0)
1474     Записывает в NextBunch->bPartialFinal значение (PartialNum == OutgoingBunches.Num() - 1 ? 1: 0)
1475     Обновляет NextBunch->bOpen операцией &= с (PartialNum == 0)
1476     Записывает в NextBunch->bClose значение (Bunch->bClose && (OutgoingBunches.Num()-1 == PartialNum))
1478   Вызывает ensureMsgf(!NextBunch->bPartialCustomExportsFinal || NextBunch->bPartial, TEXT("Can't have PackageMapExtensions without being part of a partial bunch"))
1480   Объявляет — FOutBunch *ThisOutBunch = PrepBunch(NextBunch, OutBunch, Merge);
1482   Если (UE_LOG_ACTIVE(LogNetPartialBunch,Verbose) && (OutgoingBunches.Num() > 1))
1484     Вызывает UE_LOG(LogNetPartialBunch, Verbose, TEXT("	Bunch[%d]: Bytes: %" INT64_FMT " Bits: %" INT64_FMT " ChSequence: %d NetGUIDs: %d CustomExports: %d 0x%X"), PartialNum, ThisOutBunch->GetNumBytes(), ThisOutBunch->GetNumBits(), ThisOutBunch->ChSequence, ThisOutBunch->bHasPackageMapExports, ThisOutBunch->bPartialCustomExportsFinal, FCrc::MemCrc_DEPRECATED(ThisOutBunch->GetData(), ThisOutBunch->GetNumBytes()))
1485     Вызывает UE_LOGF(LogNetPartialBunch, VeryVerbose, "	 %ls", *ThisOutBunch->GetDebugString())
1489   Объявляет — int32 PacketId = SendRawBunch(ThisOutBunch, Merge, GetTraceCollector(*NextBunch));
1490   Если (PartialNum == 0)
1492     Записывает в PacketIdRange значение FPacketIdRange(PacketId)
1494   Иначе
1496     Записывает в PacketIdRange.Last значение PacketId
1500   Записывает в Connection->LastOut значение *ThisOutBunch
1501   Записывает в Connection->LastEnd значение FBitWriterMark( Connection->SendBuffer )
1505 Если (Bunch->bOpen && (Connection->ResendAllDataState == EResendAllDataState::None))
1507   Записывает в OpenPacketId значение PacketIdRange
1513 Цикл — for (auto It = OutgoingBunches.CreateIterator(); It; ++It)
1515   Объявляет — FOutBunch *DeleteBunch = *It;
1516   Если (DeleteBunch != Bunch)
1517     Операция — delete DeleteBunch
1520 Возвращает PacketIdRange
```

<a id="sym-1324452"></a>

## UChannel::PrepBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1526 · function

```
FOutBunch * UChannel::PrepBunch(FOutBunch * Bunch,FOutBunch * OutBunch,bool Merge)
```

AST с фрагментами · строки 1526–1593

```
1528 Если ( Connection->ResendAllDataState != EResendAllDataState::None )
1530   Возвращает Bunch
1534 Если ( Bunch->bReliable )
1537   Если ( OutBunch==NULL )
1539     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1540       Если (!(NumOutRec<RELIABLE_BUFFER-1+Bunch->bClose))
1542         Вызывает UE_LOGF(LogNetTraffic, Warning, "PrepBunch: Reliable buffer overflow! %ls", *Describe())
1543         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PrintReliableBunchBuffer();
1545         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1547       Ветка препроцессора — #else
1548         Вызывает check(NumOutRec<RELIABLE_BUFFER-1+Bunch->bClose)
1551     Записывает в Bunch->Next значение NULL
1552     Записывает в Bunch->ChSequence значение ++Connection->OutReliable[ChIndex]
1553     Операция — NumOutRec++
1554     Вызывает Connection->GetDriver()->GetMetrics()->SetMaxInt(UE::Net::Metric::OutgoingReliableMessageQueueMaxSize, NumOutRec)
1555     Записывает в OutBunch значение new FOutBunch(*Bunch)
1556     Объявляет — FOutBunch** OutLink = &OutRec;
1557     Цикл с условием — while(*OutLink) // This was rewritten from a single-line for loop due to compiler complaining about empty body for loops (-Wempty-body)
1559       Записывает в OutLink значение &(*OutLink)->Next
1561     Записывает в *OutLink значение OutBunch
1563   Иначе
1565     Записывает в Bunch->Next значение OutBunch->Next
1566     Записывает в *OutBunch значение *Bunch
1568   Записывает в Connection->LastOutBunch значение OutBunch
1570   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1571     Если (CVarNetReliableDebug.GetValueOnAnyThread() == 1)
1573       Вызывает UE_LOGF(LogNetTraffic, Warning, "%ls. Reliable: %ls", *Describe(), *Bunch->DebugString)
1575     Если (CVarNetReliableDebug.GetValueOnAnyThread() == 2)
1577       Вызывает UE_LOGF(LogNetTraffic, Warning, "%ls. Reliable: %ls", *Describe(), *Bunch->DebugString)
1578       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PrintReliableBunchBuffer();
1580       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_LOGF(LogNetTraffic, Warning, "");
1586 Иначе
1588   Записывает в OutBunch значение Bunch
1589   Записывает в Connection->LastOutBunch значение NULL
1592 Возвращает OutBunch
```

<a id="sym-1324453"></a>

## UChannel::SendRawBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1595 · function

```
int32 UChannel::SendRawBunch(FOutBunch * OutBunch,bool Merge,const FNetTraceCollector * Collector)
```

AST · строки 1595–1613

```
1600 Записывает в OutBunch->ReceivedAck значение 0
1601 Объявляет — int32 PacketId = Connection->SendRawBunch(*OutBunch, Merge, Collector);
1602 Если ( OpenPacketId.First==INDEX_NONE && OpenedLocally )
1604   Записывает в OpenPacketId значение FPacketIdRange(PacketId)
1607 Если ( OutBunch->bClose )
1609   Вызывает SetClosingFlag()
1612 Возвращает PacketId
```

<a id="sym-1324454"></a>

## UChannel::Describe

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1615 · function

```
FString UChannel::Describe()
```

AST · строки 1615–1618

```
1617 Возвращает FString::Printf(TEXT("[UChannel] ChIndex: %d, Closing: %d %s"), ChIndex, (int32)Closing, Connection ? *Connection->Describe() : TEXT( "NULL CONNECTION" ))
```

<a id="sym-1324455"></a>

## UChannel::IsNetReady

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1620 · function

```
int32 UChannel::IsNetReady(bool Saturate)
```

AST с фрагментами · строки 1620–1631

```
1623 Если (NumOutRec >= RELIABLE_BUFFER - 1)
1625   Возвращает false
1628 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Connection->IsNetReady(Saturate);
1630 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1324456"></a>

## UChannel::IsNetReady

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1633 · function

```
bool UChannel::IsNetReady() const
```

AST · строки 1633–1641

```
1636 Если ( NumOutRec>=RELIABLE_BUFFER-1 )
1638   Возвращает false
1640 Возвращает Connection->IsNetReady()
```

<a id="sym-1324457"></a>

## UChannel::ReceivedAck

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1643 · function

```
void UChannel::ReceivedAck(int32 AckPacketId)
```

AST · строки 1643–1646

```
1644 Пустое тело функции.
```

<a id="sym-1324458"></a>

## UChannel::ReceivedNak

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1648 · function

```
void UChannel::ReceivedNak(int32 NakPacketId)
```

AST · строки 1648–1677

```
1650 Цикл — for( FOutBunch* Out=OutRec; Out; Out=Out->Next )
1653   Если ( Out->PacketId==NakPacketId && !Out->ReceivedAck )
1655     Вызывает check(Out->bReliable)
1656     Вызывает UE_LOGF(LogNetTraffic, Log, "      Channel %i nak); resending %i...", Out->ChIndex, Out->ChSequence )
1658     Объявляет — FNetTraceCollector* Collector = Connection->GetOutTraceCollector();
1659     Если (Collector)
1663       Объявляет — FNetTraceCollector* TempCollector = UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace);
1664       Если (TempCollector!=nullptr)
1666         Вызывает UE_NET_TRACE(ResendBunch, TempCollector, 0U, Out->GetNumBits(), ENetTraceVerbosity::Trace)
1667         Вызывает Connection->SendRawBunch(*Out, 0, TempCollector)
1668         Вызывает UE_NET_TRACE_DESTROY_COLLECTOR(TempCollector)
1671     Иначе
1673       Вызывает Connection->SendRawBunch( *Out, 0 )
```

<a id="sym-1324459"></a>

## UChannel::PrintReliableBunchBuffer

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1679 · function

```
void UChannel::PrintReliableBunchBuffer()
```

AST · строки 1679–1688

```
1681 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1682   Цикл — for( FOutBunch* Out=OutRec; Out; Out=Out->Next )
1684     Вызывает UE_LOGF(LogNetTraffic, Warning, "Out: %ls", *Out->DebugString )
1686   Вызывает UE_LOGF(LogNetTraffic, Warning, "-------------------------\n")
```

<a id="sym-1324460"></a>

## UChannel::AddedToChannelPool

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1690 · function

```
void UChannel::AddedToChannelPool()
```

AST · строки 1690–1718

```
1692 Вызывает check(!Connection)
1693 Вызывает check(!InRec)
1694 Вызывает check(!OutRec)
1695 Вызывает check(!InPartialBunch)
1697 Записывает в bPooled значение true
1699 Записывает в OpenAcked значение false
1700 Записывает в Closing значение false
1701 Записывает в Dormant значение false
1702 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsReplicationPaused = false;
1704 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OpenTemporary = false;
1706 Записывает в Broken значение false
1707 Записывает в bTornOff значение false
1708 Записывает в bPendingDormancy значение false
1709 Записывает в bIsInDormancyHysteresis значение false
1710 Записывает в bPausedUntilReliableACK значение false
1711 Записывает в SentClosingBunch значение false
1712 Записывает в bOpenedForCheckpoint значение false
1713 Записывает в ChIndex значение 0
1714 Записывает в OpenedLocally значение false
1715 Записывает в OpenPacketId значение FPacketIdRange()
1716 Записывает в NumInRec значение 0
1717 Записывает в NumOutRec значение 0
```

<a id="sym-1324461"></a>

## UChannel::HasAcknowledgedAllReliableData

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1720 · function

```
bool UChannel::HasAcknowledgedAllReliableData() const
```

Результат определяет оператор == для левого операнда NumOutRec и правого операнда 0.

AST · строки 1720–1723

```
1722 Возвращает NumOutRec == 0
```

<a id="sym-1324462"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1733 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Hello)
```

[Одноимённые определения макроса](macros.md#macro-632)

Комментарий исходника

```
control channel message implementation
```

<a id="sym-1324463"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1734 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Welcome)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324464"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1735 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Upgrade)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324465"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1736 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Challenge)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324466"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1737 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Netspeed)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324467"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1738 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Login)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324468"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1739 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Failure)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324469"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1740 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Join)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324470"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1741 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(JoinSplit)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324471"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1742 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Skip)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324472"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1743 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(Abort)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324473"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1744 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(PCSwap)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324474"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1745 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(ActorChannelFailure)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324475"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1746 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(DebugText)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324476"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1747 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(NetGUIDAssign)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324477"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1748 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(SecurityViolation)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324478"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1749 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(GameSpecific)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324479"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1750 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(EncryptionAck)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324480"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1751 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(DestructionInfo)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324481"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1752 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(CloseReason)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324482"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1753 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(NetPing)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324483"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1754 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(BeaconWelcome)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324484"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1755 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(BeaconJoin)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324485"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1756 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(BeaconAssignGUID)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324486"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1757 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(BeaconNetGUIDAck)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324487"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1758 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(IrisProtocolMismatch)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324488"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1759 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(IrisNetRefHandleError)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324489"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1760 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(IrisNetRefHandleErrorWithDiagnosticMessage)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324490"></a>

## IMPLEMENT_CONTROL_CHANNEL_MESSAGE

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1761 · prototype

```
IMPLEMENT_CONTROL_CHANNEL_MESSAGE(IrisProtocolMismatchWithCDOState)
```

[Одноимённые определения макроса](macros.md#macro-632)

<a id="sym-1324491"></a>

## UControlChannel::Init

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1763 · function

```
void UControlChannel::Init(UNetConnection * InConnection,int32 InChannelIndex,EChannelCreateFlags CreateFlags)
```

AST · строки 1763–1771

```
1765 Вызывает Super::Init( InConnection, InChannelIndex, CreateFlags )
1770 Записывает в bNeedsEndianInspection значение !EnumHasAnyFlags(CreateFlags, EChannelCreateFlags::OpenedLocally)
```

<a id="sym-1324492"></a>

## UControlChannel::CheckEndianess

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1774 · function

```
bool UControlChannel::CheckEndianess(FInBunch & Bunch)
```

AST · строки 1774–1814

```
1777 Объявляет — bool bConnectionOk = false;
1779 Объявляет — const uint8* HelloMessage = Bunch.GetData();
1781 Если (Bunch.GetNumBytes() >= 2)
1783   Если (HelloMessage[0] == NMT_Hello)
1786     Объявляет — uint8 OtherPlatformIsLittle = HelloMessage[1];
1787     Вызывает checkSlow(OtherPlatformIsLittle == !!OtherPlatformIsLittle)
1788     Объявляет — uint8 IsLittleEndian = uint8(PLATFORM_LITTLE_ENDIAN);
1789     Вызывает check(IsLittleEndian == !!IsLittleEndian)
1791     Вызывает UE_LOGF(LogNet, Log, "Remote platform little endian=%d", int32(OtherPlatformIsLittle))
1792     Вызывает UE_LOGF(LogNet, Log, "This platform little endian=%d", int32(IsLittleEndian))
1795     Если (OtherPlatformIsLittle ^ IsLittleEndian)
1799       Вызывает Bunch.SetByteSwapping(true)
1800       Записывает в Connection->bNeedsByteSwapping значение true
1802     Иначе
1805       Вызывает Bunch.SetByteSwapping(false)
1806       Записывает в Connection->bNeedsByteSwapping значение false
1809     Записывает в bConnectionOk значение true
1810     Записывает в bNeedsEndianInspection значение false
1813 Возвращает bConnectionOk
```

<a id="sym-1324493"></a>

## UControlChannel::ReceivedBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 1817 · function

```
void UControlChannel::ReceivedBunch(FInBunch & Bunch)
```

AST с фрагментами · строки 1817–2164

```
1819 Вызывает check(!Closing)
1821 Вызывает UE_NET_TRACE_SCOPE(ControlChannel, Bunch, Connection->GetInTraceCollector(), ENetTraceVerbosity::Trace)
1824 Если (Connection && bNeedsEndianInspection && !CheckEndianess(Bunch))
1827   Вызывает UE_LOGF(LogNet, Warning, "UControlChannel::ReceivedBunch: NetConnection::Close() [%ls] [%ls] [%ls] from CheckEndianess(). FAILED. Closing connection.", Connection->Driver ? *Connection->Driver->NetDriverName.ToString() : TEXT("NULL"), Connection->PlayerController ? *Connection->PlayerController->GetName() : TEXT("NoPC"), Connection->OwningActor ? *Connection->OwningActor->GetName() : TEXT("No Owner"))
1832   Вызывает Connection->Close(ENetCloseResult::ControlChannelEndianCheck)
1833   Завершает вызов без значения
1836 Объявляет — bool bStopReadingBunch = false;
1838 Цикл с условием — while (!Bunch.AtEnd() && bStopReadingBunch == false && Connection != nullptr && Connection->GetConnectionState() != USOCK_Closed) // if the connection got closed, we don't care about the rest
1840   Объявляет — uint8 MessageType = 0;
1841   Операция — Bunch << MessageType
1842   Если (Bunch.IsError())
1844     Выходит из ближайшего цикла или switch — break;
1846   Объявляет — int32 Pos = Bunch.GetPosBits();
1848   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(FNetControlMessageInfo::GetName(MessageType), Bunch, Connection ? Connection->GetInTraceCollector() : nullptr, ENetTraceVerbosity::Trace)
1851   Если (MessageType == NMT_ActorChannelFailure)
1853     Если (Connection->Driver->ServerConnection == NULL)
1855       Объявляет — int32 ChannelIndex;
1857       Если (FNetControlMessage<NMT_ActorChannelFailure>::Receive(Bunch, ChannelIndex))
1859         Вызывает UE_LOGF(LogNet, Log, "Server connection received: %ls %d %ls", FNetControlMessageInfo::GetName(MessageType), ChannelIndex, *Describe())
1862         Если (ChannelIndex >= 0 && ChannelIndex < Connection->Channels.Num())
1865           Объявляет — UActorChannel* ActorChan = Cast<UActorChannel>(Connection->Channels[ChannelIndex]);
1867           Вызывает UE_CLOGF(ActorChan != nullptr, LogNet, Log, "Actor channel failed: %ls", *ActorChan->Describe())
1870           Если (ActorChan != nullptr && ActorChan->Actor != nullptr)
1873             Если (ActorChan->Actor == Connection->PlayerController)
1875               Вызывает UE_LOGF(LogNet, Warning, "UControlChannel::ReceivedBunch: NetConnection::Close() [%ls] [%ls] [%ls] from failed to initialize the PlayerController channel. Closing connection.", Connection->Driver ? *Connection->Driver->NetDriverName.ToString() : TEXT("NULL"), Connection->PlayerController ? *Connection->PlayerController->GetName() : TEXT("NoPC"), Connection->OwningActor ? *Connection->OwningActor->GetName() : TEXT("No Owner"))
1880               Вызывает Connection->Close(ENetCloseResult::ControlChannelPlayerChannelFail)
1883             Иначе
1883               Если (Connection->PlayerController != nullptr)
1885                 Вызывает Connection->PlayerController->NotifyActorChannelFailure(ActorChan)
1889               Иначе
1898         Иначе
1900           Вызывает UE_LOGF(LogNet, Warning, "UControlChannel::ReceivedBunch: The client is sending an actor channel failure message with an invalid actor channel index.")
1905   Иначе
1905     Если (MessageType == NMT_GameSpecific)
1908       Объявляет — uint8 MessageByte;
1909       Объявляет — FString MessageStr;
1910       Если (FNetControlMessage<NMT_GameSpecific>::Receive(Bunch, MessageByte, MessageStr))
1912         Объявляет — UGameInstance* GameInstance = nullptr;
1913         Если (Connection->Driver->World != NULL && Connection->Driver->World->GetGameInstance() != NULL)
1915           Записывает в GameInstance значение Connection->Driver->World->GetGameInstance()
1917         Иначе
1919           Объявляет — FWorldContext* Context = GEngine->GetWorldContextFromPendingNetGameNetDriver(Connection->Driver);
1920           Записывает в GameInstance значение Context ? Context->OwningGameInstance.Get() : nullptr
1922         Если (GameInstance)
1924           Вызывает LLM_SCOPE_BYNAME(TEXT("Networking/GameControlMessage"))
1925           Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GameInstance->GetPackage(), ELLMTagSet::Assets)
1926           Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH(GameInstance->GetClass(), ELLMTagSet::AssetClasses)
1927           Вызывает UE_TRACE_METADATA_SCOPE_ASSET(GameInstance, GameInstance->GetClass())
1928           Вызывает GameInstance->HandleGameNetControlMessage(Connection, MessageByte, MessageStr)
1932     Иначе
1932       Если (MessageType == NMT_SecurityViolation)
1934         Объявляет — FString DebugMessage;
1935         Если (FNetControlMessage<NMT_SecurityViolation>::Receive(Bunch, DebugMessage))
1937           Вызывает UE_LOGF(LogSecurity, Warning, "%ls: Closed: %ls", *Connection->RemoteAddressToString(), *DebugMessage)
1938           Записывает в bStopReadingBunch значение true
1941       Иначе
1941         Если (MessageType == NMT_DestructionInfo)
1943           Если (!Connection->Driver->IsServer())
1945             Вызывает ReceiveDestructionInfo(Bunch)
1947           Иначе
1949             Вызывает UE_LOGF(LogNet, Warning, "UControlChannel::ReceivedBunch: Server received a NMT_DestructionInfo which is not supported. Closing connection.")
1950             Вызывает Connection->Close(ENetCloseResult::ClientSentDestructionInfo)
1953         Иначе
1953           Если (MessageType == NMT_CloseReason)
1955             Объявляет — FString CloseReasonList;
1957             Если (FNetControlMessage<NMT_CloseReason>::Receive(Bunch, CloseReasonList) && !CloseReasonList.IsEmpty())
1959               Вызывает Connection->HandleReceiveCloseReason(CloseReasonList)
1962           Иначе
1962             Если (MessageType == NMT_NetPing)
1964               Объявляет — ENetPingControlMessage NetPingMessageType;
1965               Объявляет — FString MessageStr;
1967               Если (FNetControlMessage<NMT_NetPing>::Receive(Bunch, NetPingMessageType, MessageStr) && NetPingMessageType <= ENetPingControlMessage::Max)
1970                 Вызывает UE::Net::FNetPing::HandleNetPingControlMessage(Connection, NetPingMessageType, MessageStr)
1973             Иначе
1973               Если (MessageType == NMT_IrisProtocolMismatchWithCDOState)
1975                 Объявляет — uint64 NetRefHandleId = 0;
1976                 Объявляет — TArray<uint8> ClientCDOStateBytes;
1977                 Если (FNetControlMessage<NMT_IrisProtocolMismatchWithCDOState>::Receive(Bunch, NetRefHandleId, ClientCDOStateBytes))
1979                   Если (UReplicationSystem* IrisRepSystem = Connection->Driver->GetReplicationSystem())
1981                     Вызывает IrisRepSystem->ReportProtocolMismatch(NetRefHandleId, Connection->GetConnectionHandle().GetParentConnectionId(), ClientCDOStateBytes)
1985               Иначе
1985                 Если (MessageType == NMT_IrisProtocolMismatch)
1987                   Объявляет — uint64 NetRefHandleId = 0;
1988                   Если (FNetControlMessage<NMT_IrisProtocolMismatch>::Receive(Bunch, NetRefHandleId))
1990                     Если (UReplicationSystem* IrisRepSystem = Connection->Driver->GetReplicationSystem())
1992                       Вызывает IrisRepSystem->ReportProtocolMismatch(NetRefHandleId, Connection->GetConnectionHandle().GetParentConnectionId(), TArray<uint8>())
1996                 Иначе
1996                   Если (MessageType == NMT_IrisNetRefHandleError)
1998                     Объявляет — UE::Net::ENetRefHandleError NetRefHandleError = UE::Net::ENetRefHandleError::None;
1999                     Объявляет — uint64 NetRefHandleId = 0;
2000                     Объявляет — TArray<uint64> ExtraNetRefs;
2001                     Если (FNetControlMessage<NMT_IrisNetRefHandleError>::Receive(Bunch, NetRefHandleError, NetRefHandleId, ExtraNetRefs))
2003                       Если (UReplicationSystem* IrisRepSystem = Connection->Driver->GetReplicationSystem())
2005                         Вызывает IrisRepSystem->ReportErrorWithNetRefHandle(NetRefHandleError, NetRefHandleId, Connection->GetConnectionHandle().GetParentConnectionId(), ExtraNetRefs)
2009                   Иначе
2009                     Если (MessageType == NMT_IrisNetRefHandleErrorWithDiagnosticMessage)
2011                       Объявляет — UE::Net::ENetRefHandleError NetRefHandleError = UE::Net::ENetRefHandleError::None;
2012                       Объявляет — uint64 NetRefHandleId = 0;
2013                       Объявляет — TArray<uint64> ExtraNetRefs;
2014                       Объявляет — FString DiagnosticMessage;
2015                       Если (FNetControlMessage<NMT_IrisNetRefHandleErrorWithDiagnosticMessage>::Receive(Bunch, NetRefHandleError, NetRefHandleId, ExtraNetRefs, DiagnosticMessage))
2017                         Если (UReplicationSystem* IrisRepSystem = Connection->Driver->GetReplicationSystem())
2019                           Вызывает IrisRepSystem->ReportErrorWithNetRefHandle(NetRefHandleError, NetRefHandleId, Connection->GetConnectionHandle().GetParentConnectionId(), ExtraNetRefs, DiagnosticMessage)
2023                     Иначе
2023                       Если (Connection->Driver->Notify != nullptr)
2026                         Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
2027                           Если (Connection->Driver->ShouldReplicateTransactionally())
2029                             Объявляет — static FName TransactionalWorkName("UControlChannel::ReceivedBunch NotifyControlMessage");
2030                             Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, [this, MessageType, &Bunch]() { Connection->Driver->Notify->NotifyControlMessage(Connection, MessageType, Bunch); })
2035                           Фрагмент с неоднозначным синтаксисом — else
2038                         Вызывает Connection->Driver->Notify->NotifyControlMessage(Connection, MessageType, Bunch)
2043   Если (Pos == Bunch.GetPosBits() && !Bunch.IsError())
2045     Выбор ветви — switch (MessageType)
2047       Ветка NMT_Hello
2048         Вызывает FNetControlMessage<NMT_Hello>::Discard(Bunch)
2049         Выходит из ближайшего цикла или switch — break;
2050       Ветка NMT_Welcome
2051         Вызывает FNetControlMessage<NMT_Welcome>::Discard(Bunch)
2052         Выходит из ближайшего цикла или switch — break;
2053       Ветка NMT_Upgrade
2054         Вызывает FNetControlMessage<NMT_Upgrade>::Discard(Bunch)
2055         Выходит из ближайшего цикла или switch — break;
2056       Ветка NMT_Challenge
2057         Вызывает FNetControlMessage<NMT_Challenge>::Discard(Bunch)
2058         Выходит из ближайшего цикла или switch — break;
2059       Ветка NMT_Netspeed
2060         Вызывает FNetControlMessage<NMT_Netspeed>::Discard(Bunch)
2061         Выходит из ближайшего цикла или switch — break;
2062       Ветка NMT_Login
2063         Вызывает FNetControlMessage<NMT_Login>::Discard(Bunch)
2064         Выходит из ближайшего цикла или switch — break;
2065       Ветка NMT_Failure
2066         Вызывает FNetControlMessage<NMT_Failure>::Discard(Bunch)
2067         Выходит из ближайшего цикла или switch — break;
2068       Ветка NMT_Join
2070         Выходит из ближайшего цикла или switch — break;
2071       Ветка NMT_JoinSplit
2072         Вызывает FNetControlMessage<NMT_JoinSplit>::Discard(Bunch)
2073         Выходит из ближайшего цикла или switch — break;
2074       Ветка NMT_Skip
2075         Вызывает FNetControlMessage<NMT_Skip>::Discard(Bunch)
2076         Выходит из ближайшего цикла или switch — break;
2077       Ветка NMT_Abort
2078         Вызывает FNetControlMessage<NMT_Abort>::Discard(Bunch)
2079         Выходит из ближайшего цикла или switch — break;
2080       Ветка NMT_PCSwap
2081         Вызывает FNetControlMessage<NMT_PCSwap>::Discard(Bunch)
2082         Выходит из ближайшего цикла или switch — break;
2083       Ветка NMT_ActorChannelFailure
2084         Вызывает FNetControlMessage<NMT_ActorChannelFailure>::Discard(Bunch)
2085         Выходит из ближайшего цикла или switch — break;
2086       Ветка NMT_DebugText
2087         Вызывает FNetControlMessage<NMT_DebugText>::Discard(Bunch)
2088         Выходит из ближайшего цикла или switch — break;
2089       Ветка NMT_NetGUIDAssign
2090         Вызывает FNetControlMessage<NMT_NetGUIDAssign>::Discard(Bunch)
2091         Выходит из ближайшего цикла или switch — break;
2092       Ветка NMT_EncryptionAck
2094         Выходит из ближайшего цикла или switch — break;
2095       Ветка NMT_CloseReason
2096         Вызывает FNetControlMessage<NMT_CloseReason>::Discard(Bunch)
2097         Выходит из ближайшего цикла или switch — break;
2098       Ветка NMT_NetPing
2099         Вызывает FNetControlMessage<NMT_NetPing>::Discard(Bunch)
2100         Выходит из ближайшего цикла или switch — break;
2101       Ветка NMT_BeaconWelcome
2103         Выходит из ближайшего цикла или switch — break;
2104       Ветка NMT_BeaconJoin
2105         Вызывает FNetControlMessage<NMT_BeaconJoin>::Discard(Bunch)
2106         Выходит из ближайшего цикла или switch — break;
2107       Ветка NMT_BeaconAssignGUID
2108         Вызывает FNetControlMessage<NMT_BeaconAssignGUID>::Discard(Bunch)
2109         Выходит из ближайшего цикла или switch — break;
2110       Ветка NMT_BeaconNetGUIDAck
2111         Вызывает FNetControlMessage<NMT_BeaconNetGUIDAck>::Discard(Bunch)
2112         Выходит из ближайшего цикла или switch — break;
2113       Ветка NMT_IrisProtocolMismatch
2114         Вызывает FNetControlMessage<NMT_IrisProtocolMismatch>::Discard(Bunch)
2115         Выходит из ближайшего цикла или switch — break;
2116       Ветка NMT_IrisNetRefHandleError
2117         Вызывает FNetControlMessage<NMT_IrisNetRefHandleError>::Discard(Bunch)
2118         Выходит из ближайшего цикла или switch — break;
2119       Ветка NMT_JoinNoPawn
2120         Вызывает FNetControlMessage<NMT_JoinNoPawn>::Discard(Bunch)
2121         Выходит из ближайшего цикла или switch — break;
2122       Ветка NMT_JoinNoPawnSplit
2123         Вызывает FNetControlMessage<NMT_JoinNoPawnSplit>::Discard(Bunch)
2124         Выходит из ближайшего цикла или switch — break;
2125       Ветка NMT_CloseChildConnection
2126         Вызывает FNetControlMessage<NMT_CloseChildConnection>::Discard(Bunch)
2127         Выходит из ближайшего цикла или switch — break;
2128       Ветка NMT_IrisNetRefHandleErrorWithDiagnosticMessage
2129         Вызывает FNetControlMessage<NMT_IrisNetRefHandleErrorWithDiagnosticMessage>::Discard(Bunch)
2130         Выходит из ближайшего цикла или switch — break;
2131       Ветка NMT_IrisProtocolMismatchWithCDOState
2132         Вызывает FNetControlMessage<NMT_IrisProtocolMismatchWithCDOState>::Discard(Bunch)
2133         Выходит из ближайшего цикла или switch — break;
2134       Ветка default
2138         Вызывает check(!FNetControlMessageInfo::IsRegistered(MessageType))
2140         Вызывает UE_LOGF(LogNet, Log, "Received unknown control channel message %i. Closing connection.", int32(MessageType))
2141         Вызывает Connection->Close(ENetCloseResult::ControlChannelMessageUnknown)
2142         Завершает вызов без значения
2145   Если ( Bunch.IsError() )
2147     Вызывает UE_LOGF( LogNet, Error, "Failed to read control channel message '%ls'", FNetControlMessageInfo::GetName( MessageType ) )
2149     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ControlChannelMessagePayloadFail)
2151     Записывает в bStopReadingBunch значение true
2155 Если ( Bunch.IsError() )
2157   Вызывает UE_LOGF( LogNet, Error, "UControlChannel::ReceivedBunch: Failed to read control channel message" )
2159   Если (Connection != nullptr)
2161     Вызывает Connection->Close(AddToAndConsumeChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ControlChannelMessageFail))
```

<a id="sym-1324494"></a>

## UControlChannel::ReceivedBunch::__anonc80d116b0102

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2031 · function

```
UControlChannel::ReceivedBunch::__anonc80d116b0102()
```

Лямбда AST · строки 2031–2033

```
2030 Захват лямбды — [this, MessageType, &Bunch]
2032 Вызывает Connection->Driver->Notify->NotifyControlMessage(Connection, MessageType, Bunch)
```

<a id="sym-1324495"></a>

## UControlChannel::QueueMessage

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2166 · function

```
void UControlChannel::QueueMessage(const FOutBunch * Bunch)
```

AST · строки 2166–2187

```
2168 Вызывает LLM_SCOPE_BYTAG(NetChannel)
2170 Если (QueuedMessages.Num() >= MAX_QUEUED_CONTROL_MESSAGES)
2173   Вызывает UE_LOGF(LogNet, Log, "Overflowed control channel message queue, disconnecting client")
2175   Вызывает Connection->SetConnectionState(USOCK_Closed)
2177 Иначе
2179   Объявляет — int32 Index = QueuedMessages.AddZeroed();
2180   Объявляет — FQueuedControlMessage& CurMessage = QueuedMessages[Index];
2182   Вызывает CurMessage.Data.AddUninitialized(Bunch->GetNumBytes())
2183   Вызывает FMemory::Memcpy(CurMessage.Data.GetData(), Bunch->GetData(), Bunch->GetNumBytes())
2185   Записывает в CurMessage.CountBits значение Bunch->GetNumBits()
```

<a id="sym-1324496"></a>

## UControlChannel::SendBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2189 · function

```
FPacketIdRange UControlChannel::SendBunch(FOutBunch * Bunch,bool Merge)
```

AST · строки 2189–2213

```
2192 Если (QueuedMessages.Num() > 0 || NumOutRec >= RELIABLE_BUFFER - 1 + Bunch->bClose)
2194   Вызывает QueueMessage(Bunch)
2195   Возвращает FPacketIdRange(INDEX_NONE)
2197 Иначе
2199   Если (!Bunch->IsError())
2201     Возвращает Super::SendBunch(Bunch, Merge)
2203   Иначе
2207     Вызывает UE_LOGF(LogNet, Error, "Control channel bunch overflowed")
2208     Вызывает ensureMsgf(false, TEXT("Control channel bunch overflowed"))
2209     Вызывает Connection->Close(ENetCloseResult::ControlChannelBunchOverflowed)
2210     Возвращает FPacketIdRange(INDEX_NONE)
```

<a id="sym-1324497"></a>

## UControlChannel::Tick

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2215 · function

```
void UControlChannel::Tick()
```

AST · строки 2215–2283

```
2217 Вызывает Super::Tick()
2219 Если ( !OpenAcked )
2221   Объявляет — int32 Count = 0;
2222   Цикл — for (FOutBunch* Out = OutRec; Out; Out = Out->Next)
2224     Если (!Out->ReceivedAck)
2226       Операция — Count++
2230   Если (Count > 8)
2232     Завершает вызов без значения
2236   Цикл — for( FOutBunch* Out=OutRec; Out; Out=Out->Next )
2238     Если ( !Out->ReceivedAck )
2240       Объявляет — const double Wait = Connection->Driver->GetElapsedTime() - Out->Time;
2241       Вызывает checkSlow(Wait >= 0.0)
2242       Если (Wait > 1.0)
2244         Вызывает UE_LOGF(LogNetTraffic, Log, "Channel %i ack timeout); resending %i...", ChIndex, Out->ChSequence )
2245         Вызывает check(Out->bReliable)
2246         Вызывает Connection->SendRawBunch( *Out, 0 )
2251 Иначе
2254   Цикл с условием — while (QueuedMessages.Num() > 0 && !Closing)
2256     Объявляет — FControlChannelOutBunch Bunch(this, 0);
2257     Если (Bunch.IsError())
2259       Выходит из ближайшего цикла или switch — break;
2261     Иначе
2263       Записывает в Bunch.bReliable значение 1
2264       Вызывает Bunch.SerializeBits(QueuedMessages[0].Data.GetData(), QueuedMessages[0].CountBits)
2266       Если (!Bunch.IsError())
2268         Вызывает Super::SendBunch(&Bunch, 1)
2269         Вызывает QueuedMessages.RemoveAt(0, 1)
2271       Иначе
2275         Вызывает ensureMsgf(false, TEXT("Control channel queued bunch overflowed"))
2276         Вызывает UE_LOGF(LogNet, Error, "Control channel queued bunch overflowed")
2277         Вызывает Connection->Close(ENetCloseResult::ControlChannelQueueBunchOverflowed)
2278         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324498"></a>

## UControlChannel::Describe

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2286 · function

```
FString UControlChannel::Describe()
```

Возвращает результат UChannel::Describe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2289

```
2288 Возвращает UChannel::Describe()
```

<a id="sym-1324499"></a>

## UControlChannel::SendDestructionInfo

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2291 · function

```
int64 UControlChannel::SendDestructionInfo(FActorDestructionInfo * DestructionInfo)
```

AST с фрагментами · строки 2291–2326

```
2293 Объявляет — int64 NumBits = 0;
2295 Вызывает checkf(Connection && Connection->PackageMap, TEXT("SendDestructionInfo requires a valid connection and package map: %s"), *Describe())
2296 Вызывает checkf(DestructionInfo, TEXT("SendDestructionInfo was passed an invalid desctruction info: %s"), *Describe())
2298 Если (!Closing && (Connection->GetConnectionState() == USOCK_Open || Connection->GetConnectionState() == USOCK_Pending))
2302   Если (UObject* ObjOuter = DestructionInfo->ObjOuter.Get())
2304     Объявляет — FOutBunch InfoBunch(Connection->PackageMap, false);
2305     Вызывает check(!InfoBunch.IsError())
2306     Записывает в InfoBunch.bReliable значение 1
2308     Объявляет — uint8 MessageType = NMT_DestructionInfo;
2309     Операция — InfoBunch << MessageType
2311     Объявляет — EChannelCloseReason Reason = DestructionInfo->Reason;
2312     Операция — InfoBunch << Reason
2314     Вызывает Connection->PackageMap->WriteObject(InfoBunch, ObjOuter, DestructionInfo->NetGUID, DestructionInfo->PathName)
2316     Вызывает UE_LOG(LogNetTraffic, Log, TEXT("SendDestructionInfo: NetGUID <%s> Path: %s. Bits: %" INT64_FMT), *DestructionInfo->NetGUID.ToString(), *DestructionInfo->PathName, InfoBunch.GetNumBits())
2317     Вызывает UE_LOG(LogNetDormancy, Verbose, TEXT("SendDestructionInfo: NetGUID <%s> Path: %s. Bits: %" INT64_FMT), *DestructionInfo->NetGUID.ToString(), *DestructionInfo->PathName, InfoBunch.GetNumBits())
2319     Вызывает SendBunch(&InfoBunch, false)
2321     Записывает в NumBits значение InfoBunch.GetNumBits()
2325 Возвращает NumBits
```

<a id="sym-1324500"></a>

## UControlChannel::ReceiveDestructionInfo

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2328 · function

```
void UControlChannel::ReceiveDestructionInfo(FInBunch & Bunch)
```

AST · строки 2328–2389

```
2330 Вызывает checkf(Connection && Connection->PackageMap && Connection->Driver, TEXT("UControlChannel::ReceiveDestructionInfo requires a valid connection, package map, and driver: %s"), *Describe())
2331 Вызывает checkf(!Connection->Driver->IsServer(), TEXT("UControlChannel::ReceiveDestructionInfo should not be called on a server: %s"), *Describe())
2333 Объявляет — EChannelCloseReason CloseReason = EChannelCloseReason::Destroyed;
2334 Операция — Bunch << CloseReason
2336 Объявляет — FNetworkGUID NetGUID;
2337 Объявляет — UObject* Object = nullptr;
2339 Если (Connection->PackageMap->SerializeObject(Bunch, UObject::StaticClass(), Object, &NetGUID))
2341   Если (AActor* TheActor = Cast<AActor>(Object))
2343     Вызывает checkf(TheActor->IsValidLowLevel(), TEXT("ReceiveDestructionInfo serialized an invalid actor: %s"), *Describe())
2344     Вызывает checkSlow(Connection->IsValidLowLevel())
2345     Вызывает checkSlow(Connection->Driver->IsValidLowLevel())
2347     Если (TheActor->GetTearOff() && !Connection->Driver->ShouldClientDestroyTearOffActors())
2349       Вызывает Connection->Driver->ClientSetActorTornOff(TheActor)
2351     Иначе
2351       Если (Dormant && (CloseReason == EChannelCloseReason::Dormancy) && !TheActor->GetTearOff())
2353         Вызывает Connection->Driver->ClientSetActorDormant(TheActor)
2354         Вызывает Connection->Driver->NotifyActorFullyDormantForConnection(TheActor, Connection)
2356       Иначе
2356         Если (!TheActor->bNetTemporary && TheActor->GetWorld() != nullptr && !IsEngineExitRequested() && Connection->Driver->ShouldClientDestroyActor(TheActor))
2362           Перебор — for (UActorComponent* Component : TheActor->GetComponents())
2364             Вызывает Connection->Driver->MoveMappedObjectToUnmapped(Component)
2368           Вызывает Connection->Driver->MoveMappedObjectToUnmapped(TheActor)
2370           Вызывает TheActor->PreDestroyFromReplication()
2371           Вызывает TheActor->Destroy(true)
2373           Если (UE::Net::FilterGuidRemapping != 0)
2376             Если (NetGUID.IsValid() && Connection != nullptr && Connection->Driver != nullptr && Connection->Driver->GetNetGuidCache().IsValid())
2378               Вызывает Connection->Driver->GetNetGuidCache()->ImportedNetGuids.Remove(NetGUID)
2382           Если (UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Connection->PackageMap))
2384             Вызывает PackageMapClient->SetHasQueuedBunches(NetGUID, false)
```

<a id="sym-1324501"></a>

## UActorChannel::Init

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2395 · function

```
void UActorChannel::Init(UNetConnection * InConnection,int32 InChannelIndex,EChannelCreateFlags CreateFlags)
```

AST · строки 2395–2406

```
2397 Вызывает Super::Init( InConnection, InChannelIndex, CreateFlags )
2399 Записывает в RelevantTime значение Connection->Driver->GetElapsedTime()
2400 Записывает в LastUpdateTime значение Connection->Driver->GetElapsedTime() - Connection->Driver->SpawnPrioritySeconds
2401 Записывает в bForceCompareProperties значение false
2402 Записывает в bActorIsPendingKill значение false
2403 Записывает в CustomTimeDilation значение 1.0f
2405 Вызывает UE_LOGF(LogNetLifecycle, Log, "UActorChannel::Init: ChIndex: %d Actor: %ls", ChIndex, *GetFullNameSafe(Actor))
```

<a id="sym-1324502"></a>

## UActorChannel::SetClosingFlag

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2408 · function

```
void UActorChannel::SetClosingFlag()
```

AST · строки 2408–2416

```
2410 Если ( Actor && Connection )
2412   Вызывает Connection->RemoveActorChannel( Actor )
2415 Вызывает UChannel::SetClosingFlag()
```

<a id="sym-1324503"></a>

## UActorChannel::ReleaseReferences

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2418 · function

```
void UActorChannel::ReleaseReferences(bool bKeepReplicators)
```

AST · строки 2418–2423

```
2420 Вызывает CleanupReplicators(bKeepReplicators)
2421 Вызывает GetCreatedSubObjects().Empty()
2422 Записывает в Actor значение nullptr
```

<a id="sym-1324504"></a>

## UActorChannel::BreakAndReleaseReferences

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2425 · function

```
void UActorChannel::BreakAndReleaseReferences()
```

AST · строки 2425–2429

```
2427 Записывает в Broken значение true
2428 Вызывает ReleaseReferences(false)
```

<a id="sym-1324505"></a>

## UActorChannel::Close

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2431 · function

```
int64 UActorChannel::Close(EChannelCloseReason Reason)
```

AST · строки 2431–2477

```
2433 Вызывает UE_LOGF(LogNetLifecycle, Log, "UActorChannel::Close: ChIndex: %d Actor: %ls", ChIndex, *GetFullNameSafe(Actor))
2435 Объявляет — FScopedRepContext RepContext(Connection, Actor);
2437 Вызывает UE_LOGF(LogNetTraffic, Log, "UActorChannel::Close: ChIndex: %d, Actor: %ls, Reason: %ls", ChIndex, *GetFullNameSafe(Actor), LexToString(Reason))
2438 Объявляет — int64 NumBits = UChannel::Close(Reason);
2440 Если (Actor != nullptr)
2442   Объявляет — bool bKeepReplicators = false;
2444   Если (Connection)
2446     Если (Reason == EChannelCloseReason::Dormancy)
2448       Объявляет — const bool bIsDriverValid = Connection->Driver != nullptr;
2449       Объявляет — const bool bIsServer = bIsDriverValid && Connection->Driver->IsServer();
2450       Если (bIsDriverValid)
2452         Если (!bIsServer)
2454           Вызывает Connection->Driver->ClientSetActorDormant(Actor)
2456         Иначе
2458           Вызывает ensureMsgf(Actor->NetDormancy > DORM_Awake, TEXT("Dormancy should have been canceled if game code changed NetDormancy: %s [%s]"), *GetFullNameSafe(Actor), *UEnum::GetValueAsString<ENetDormancy>(Actor->NetDormancy))
2461         Вызывает Connection->Driver->NotifyActorFullyDormantForConnection(Actor, Connection)
2466       Записывает в bKeepReplicators значение (GNetDormancyValidate > 0) || (bIsServer && GbNetReuseReplicatorsForDormantObjects)
2470     Вызывает Connection->RemoveActorChannel( Actor )
2473   Вызывает ReleaseReferences(bKeepReplicators)
2476 Возвращает NumBits
```

<a id="sym-1324506"></a>

## UActorChannel::CleanupReplicators

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2479 · function

```
void UActorChannel::CleanupReplicators(const bool bKeepReplicators)
```

AST · строки 2479–2552

```
2481 Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
2482   Объявляет — TArray<TWeakObjectPtr<UObject>, TInlineAllocator<16>> ReferencesToRemove;
2485 Ветка препроцессора — #if DO_REPLICATED_OBJECT_CHANNELREF_CHECKS
2488   Объявляет — TArray<TWeakObjectPtr<UObject>, TInlineAllocator<16>> ReferencesToSwap;
2492 Цикл — for (auto CompIt = ReplicationMap.CreateIterator(); CompIt; ++CompIt)
2494   Объявляет — TSharedRef< FObjectReplicator >& ObjectReplicatorRef = CompIt.Value();
2498   Если (bKeepReplicators && ObjectReplicatorRef->GetObject() != nullptr)
2500     Вызывает LLM_SCOPE_BYTAG(NetConnection)
2502     Ветка препроцессора — #if DO_REPLICATED_OBJECT_CHANNELREF_CHECKS
2504       Если (Actor != ObjectReplicatorRef->ObjectPtr)
2506         Вызывает ReferencesToSwap.Add(ObjectReplicatorRef->GetWeakObjectPtr())
2519     Вызывает Connection->StoreDormantReplicator(Actor, ObjectReplicatorRef->GetObject(), ObjectReplicatorRef)
2520     Вызывает ObjectReplicatorRef->StopReplicating(this)
2522   Иначе
2524     Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
2526       Если (Actor != ObjectReplicatorRef->ObjectPtr)
2528         Вызывает ReferencesToRemove.Add(ObjectReplicatorRef->GetWeakObjectPtr())
2531     Вызывает ObjectReplicatorRef->CleanUp()
2535 Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
2536   Если (ReferencesToRemove.Num() > 0)
2538     Вызывает Connection->Driver->GetNetworkObjectList().RemoveMultipleSubObjectChannelReference(Actor, ReferencesToRemove, this)
2542 Ветка препроцессора — #if DO_REPLICATED_OBJECT_CHANNELREF_CHECKS
2543   Если (ReferencesToSwap.Num() > 0)
2545     Вызывает Connection->Driver->GetNetworkObjectList().SwapMultipleReferencesForDormancy(Actor, ReferencesToSwap, this, Connection)
2549 Вызывает ReplicationMap.Empty()
2551 Вызывает ActorReplicator.Reset()
```

<a id="sym-1324507"></a>

## UActorChannel::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2554 · function

```
void UActorChannel::MoveMappedObjectToUnmapped(const UObject * Object)
```

AST · строки 2554–2560

```
2556 Если (Connection && Connection->Driver)
2558   Вызывает Connection->Driver->MoveMappedObjectToUnmapped(Object)
```

<a id="sym-1324508"></a>

## UActorChannel::DestroyActorAndComponents

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2562 · function

```
void UActorChannel::DestroyActorAndComponents(EChannelCloseReason Reason)
```

AST с фрагментами · строки 2562–2627

```
2565 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS for (UObject* SubObject : CreateSubObjects)
2568 Если (SubObject != nullptr)
2571   Вызывает MoveMappedObjectToUnmapped(SubObject)
2573   Если (Connection != nullptr && Connection->Driver != nullptr)
2575     Вызывает Connection->Driver->NotifySubObjectDestroyed(SubObject)
2578   Вызывает Actor->OnSubobjectDestroyFromReplication(SubObject)
2580   Вызывает SubObject->PreDestroyFromReplication()
2581   Вызывает SubObject->MarkAsGarbage()
2585 Вызывает CreateSubObjects.Empty()
2586 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Destroy the actor if (Actor != nullptr)
2593 Перебор — for (UActorComponent* Component : Actor->GetComponents())
2595   Вызывает MoveMappedObjectToUnmapped(Component)
2599 Если (UE::Net::Private::bRemapStableSubobjects)
2601   Объявляет — TArray<UObject*> Inners;
2602   Вызывает GetObjectsWithOuter(Actor, Inners)
2603   Перебор — for (const UObject* Inner : Inners)
2605     Если (Inner->IsNameStableForNetworking())
2607       Вызывает MoveMappedObjectToUnmapped(Inner)
2613 Вызывает MoveMappedObjectToUnmapped(Actor)
2615 Вызывает Actor->PreDestroyFromReplication()
2616 Вызывает Actor->Destroy(true)
2619 Если (UE::Net::FilterGuidRemapping != 0)
2622   Если (ActorNetGUID.IsValid() && Connection != nullptr && Connection->Driver != nullptr && Connection->Driver->GetNetGuidCache().IsValid())
2624     Вызывает Connection->Driver->GetNetGuidCache()->ImportedNetGuids.Remove(ActorNetGUID)
```

<a id="sym-1324509"></a>

## UActorChannel::CleanUp

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2629 · function

```
bool UActorChannel::CleanUp(const bool bForDestroy,EChannelCloseReason CloseReason)
```

AST с фрагментами · строки 2629–2795

```
2631 Вызывает UE_LOGF(LogNetLifecycle, Log, "UActorChannel::CleanUp: ChIndex: %d Actor: %ls", ChIndex, *GetFullNameSafe(Actor))
2633 Вызывает SCOPE_CYCLE_COUNTER(Stat_ActorChanCleanUp)
2635 Вызывает checkf(Connection != nullptr, TEXT("UActorChannel::CleanUp: Connection is null!"))
2636 Вызывает checkf(Connection->Driver != nullptr, TEXT("UActorChannel::CleanUp: Connection->Driver is null!"))
2638 Вызывает Connection->Driver->NotifyActorChannelCleanedUp(this, CloseReason)
2640 Объявляет — const bool bIsServer = Connection->Driver->IsServer();
2642 Вызывает UE_LOGF( LogNetTraffic, Log, "UActorChannel::CleanUp (ChIndex: %i): %ls | NetGuid: %ls | Reason: %ls", ChIndex, *GetFullNameSafe(Actor), *ActorNetGUID.ToString(), LexToString(CloseReason))
2644 Если (!bIsServer && QueuedBunches.Num() > 0 && ChIndex >= 0 && !bForDestroy)
2646   Вызывает LLM_SCOPE_BYTAG(NetConnection)
2649   Вызывает checkf(ActorNetGUID.IsValid() || Connection->IsInternalAck(), TEXT("UActorChannel::Cleanup: ActorNetGUID is invalid! Channel: %i"), ChIndex)
2651   Если (ActorNetGUID.IsValid())
2653     Объявляет — auto& ChannelsStillProcessing = Connection->KeepProcessingActorChannelBunchesMap.FindOrAdd(ActorNetGUID);
2655     Ветка препроцессора — #if DO_CHECK
2656       Если (ensureMsgf(!ChannelsStillProcessing.Contains(this), TEXT("UActorChannel::CleanUp encountered a channel already within the KeepProcessingActorChannelBunchMap. Channel: %i"), ChIndex))
2656         Операция — 
2659     Вызывает UE_LOGF(LogNet, VeryVerbose, "UActorChannel::CleanUp: Adding to KeepProcessingActorChannelBunchesMap. Channel: %i, Num: %i", ChIndex, Connection->KeepProcessingActorChannelBunchesMap.Num())
2662     Объявляет — UNetConnection* OldConnection = Connection;
2666     Вызывает Super::CleanUp(bForDestroy, CloseReason)
2669     Записывает в Connection значение OldConnection
2671     Записывает в QueuedCloseReason значение CloseReason
2674     Вызывает ChannelsStillProcessing.Add(ObjectPtrWrap(this))
2677     Записывает в ChIndex значение -1
2680     Возвращает false
2685 Объявляет — bool bWasDormant = false;
2688 Если (!bIsServer)
2690   Вызывает check(Actor == NULL || Actor->IsValidLowLevel())
2691   Вызывает checkSlow(Connection->IsValidLowLevel())
2692   Вызывает checkSlow(Connection->Driver->IsValidLowLevel())
2695   Объявляет — bool bHandled = false;
2696   Если (IReplicatedObjectInterface* ReplicatedObject = Cast<IReplicatedObjectInterface>(Actor))
2698     Если (CloseReason == EChannelCloseReason::Relevancy)
2700       Вызывает ReplicatedObject->OnLostRelevancy()
2701       Если (!ReplicatedObject->ShouldClientDestroyWhenNotRelevant())
2703         Вызывает UE_LOGF(LogNetTraffic, VeryVerbose, "UActorChannel::CleanUp: Closed for ReplicatedObject Relevancy. %ls - [%ls] FullNetGUIDPath: %ls", *Describe(), *ActorNetGUID.ToString(), *Connection->Driver->GetNetGuidCache()->FullNetGUIDPath(ActorNetGUID))
2704         Записывает в bHandled значение true
2709   Если (!bHandled && Actor != nullptr)
2711     Если (CloseReason == EChannelCloseReason::TearOff && !Actor->GetTearOff())
2713       Вызывает UE_LOGF(LogNetTraffic, Verbose, "UActorChannel::CleanUp: Closed for TearOff but actor flag not set, last property update may have been dropped: %ls", *Describe())
2714       Вызывает UE::Net::FTearOffSetter::SetTearOff(Actor)
2717     Если (Actor->GetTearOff() && !Connection->Driver->ShouldClientDestroyTearOffActors())
2719       Если (!bTornOff)
2721         Записывает в bTornOff значение true
2722         Вызывает Connection->Driver->ClientSetActorTornOff(Actor)
2725     Иначе
2725       Если (Dormant && (CloseReason == EChannelCloseReason::Dormancy) && !Actor->GetTearOff())
2727         Вызывает Connection->Driver->ClientSetActorDormant(Actor)
2728         Вызывает Connection->Driver->NotifyActorFullyDormantForConnection(Actor, Connection)
2729         Записывает в bWasDormant значение true
2731       Иначе
2731         Если (UE::Net::bSkipDestroyNetStartupActorsOnChannelCloseDueToLevelUnloaded && (CloseReason == EChannelCloseReason::LevelUnloaded) && Actor->IsNetStartupActor())
2733           Вызывает UE_LOGF(LogNetTraffic, Verbose, "UActorChannel::CleanUp: Skipped Destroying NetStartupActor %ls due to EChannelCloseReason::LevelUnloaded", *Describe())
2735         Иначе
2735           Если (!Actor->bNetTemporary && Actor->GetWorld() != NULL && !IsEngineExitRequested() && Connection->Driver->ShouldClientDestroyActor(Actor, CloseReason))
2737             Вызывает UE_LOGF(LogNetDormancy, Verbose, "UActorChannel::CleanUp: Destroying Actor (ChIndex: %i): %ls", ChIndex, *GetFullNameSafe(Actor))
2739             Вызывает DestroyActorAndComponents(CloseReason)
2745 Вызывает SetClosingFlag()
2748 Объявляет — const bool bKeepReplicators = !bForDestroy && bWasDormant && (!bIsServer || GbNetReuseReplicatorsForDormantObjects);
2750 Вызывает CleanupReplicators( bKeepReplicators )
2753 Вызывает PendingGuidResolves.Empty()
2754 Вызывает QueuedBunchObjectReferences.Empty()
2757 Перебор — for (FOutBunch* QueuedOutBunch : QueuedExportBunches)
2759   Операция — delete QueuedOutBunch
2762 Вызывает QueuedExportBunches.Empty()
2765 Вызывает QueuedMustBeMappedGuidsInLastBunch.Empty()
2767 Если (QueuedBunches.Num() > 0)
2770   Перебор — for (FInBunch* QueuedInBunch : QueuedBunches)
2772     Операция — delete QueuedInBunch
2775   Вызывает QueuedBunches.Empty()
2777   Если (UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Connection->PackageMap))
2779     Вызывает PackageMapClient->SetHasQueuedBunches(ActorNetGUID, false)
2784 Если (ChIndex >= 0)
2786   Возвращает Super::CleanUp(bForDestroy, CloseReason)
2788 Иначе
2791   Записывает в Connection значение nullptr
2794 Возвращает true
```

<a id="sym-1324510"></a>

## UActorChannel::ReceivedNak

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2797 · function

```
void UActorChannel::ReceivedNak(int32 NakPacketId)
```

AST · строки 2797–2821

```
2799 Вызывает UChannel::ReceivedNak(NakPacketId)
2800 Цикл — for (auto CompIt = ReplicationMap.CreateIterator(); CompIt; ++CompIt)
2802   Вызывает CompIt.Value()->ReceivedNak(NakPacketId)
2805 Ветка препроцессора — #if NET_ENABLE_SUBOBJECT_REPKEYS
2807   Объявляет — FPacketRepKeyInfo * Info = SubobjectNakMap.Find(NakPacketId % SubobjectRepKeyBufferSize);
2808   Если (Info)
2810     Если (Info->PacketID == NakPacketId)
2812       Вызывает UE_LOGF(LogNetTraffic, Verbose, "ActorChannel[%d]: Reseting object keys due to Nak: %d", ChIndex, NakPacketId)
2813       Цикл — for (auto It = Info->ObjKeys.CreateIterator(); It; ++It)
2815         Записывает в SubobjectRepKeyMap.FindOrAdd(*It) значение INDEX_NONE
2816         Вызывает UE_LOGF(LogNetTraffic, Verbose, "    %d", *It)
```

<a id="sym-1324511"></a>

## UActorChannel::SetChannelActor

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2823 · function

```
void UActorChannel::SetChannelActor(AActor * InActor,ESetChannelActorFlags Flags)
```

AST · строки 2823–2902

```
2825 Вызывает check(!Closing)
2826 Вызывает check(Actor == nullptr)
2829 Объявляет — const UWorld* const World = Connection->Driver ? Connection->Driver->GetWorld() : nullptr;
2830 Если (World && InActor)
2832   Объявляет — const ULevel* const CachedLevel = InActor->GetLevel();
2833   Объявляет — const FLevelCollection* const ActorCollection = CachedLevel ? CachedLevel->GetCachedLevelCollection() : nullptr;
2834   Если (ActorCollection && ActorCollection->GetNetDriver() != Connection->Driver && ActorCollection->GetDemoNetDriver() != Connection->Driver)
2838     Вызывает UE_LOGF(LogNet, Verbose, "UActorChannel::SetChannelActor: actor %ls is not in the same level collection as the net driver (%ls)!", *GetFullNameSafe(InActor), *GetFullNameSafe(Connection->Driver))
2843 Записывает в Actor значение InActor
2847 Записывает в bActorIsPendingKill значение false
2849 Вызывает UE_LOGF(LogNetTraffic, VeryVerbose, "SetChannelActor (ChIndex: %i): Actor: %ls | NetGUID: %ls", ChIndex, *GetFullNameSafe(Actor), *ActorNetGUID.ToString() )
2852 Если (Connection->PendingOutRec.IsValidIndex(ChIndex) && Connection->PendingOutRec[ChIndex] > 0)
2856   Объявляет — int32 RealOutReliable = Connection->OutReliable[ChIndex];
2857   Записывает в Connection->OutReliable[ChIndex] значение Connection->PendingOutRec[ChIndex] - 1
2858   Цикл с условием — while (Connection->PendingOutRec[ChIndex] <= RealOutReliable)
2862     Объявляет — FOutBunch Bunch(this, 0);
2864     Если (!Bunch.IsError())
2866       Записывает в Bunch.bReliable значение true
2867       Вызывает SendBunch(&Bunch, 0)
2868       Операция — Connection->PendingOutRec[ChIndex]++
2870     Иначе
2873       Вызывает UE_LOGF(LogNetTraffic, Fatal, "SetChannelActor failed. Overflow while sending reliable bunch synchronization.")
2874       Выходит из ближайшего цикла или switch — break;
2878   Записывает в Connection->OutReliable[ChIndex] значение RealOutReliable
2879   Записывает в Connection->PendingOutRec[ChIndex] значение 0
2882 Если (Actor)
2885   Вызывает Connection->AddActorChannel(Actor, this)
2887   Вызывает check(!ReplicationMap.Contains(Actor))
2890   Если (!EnumHasAnyFlags(Flags, ESetChannelActorFlags::SkipReplicatorCreation))
2892     Записывает в ActorReplicator значение FindOrCreateReplicator(Actor)
2895   Если (!EnumHasAnyFlags(Flags, ESetChannelActorFlags::SkipMarkActive))
2898     Вызывает Connection->Driver->GetNetworkObjectList().MarkActive(Actor, Connection, Connection->Driver)
2899     Вызывает Connection->Driver->GetNetworkObjectList().ClearRecentlyDormantConnection(Actor, Connection, Connection->Driver)
```

<a id="sym-1324512"></a>

## UActorChannel::NotifyActorChannelOpen

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2904 · function

```
void UActorChannel::NotifyActorChannelOpen(AActor * InActor,FInBunch & InBunch)
```

AST · строки 2904–2944

```
2906 Объявляет — UNetDriver* const NetDriver = (Connection && Connection->Driver) ? Connection->Driver : nullptr;
2907 Объявляет — UWorld* const World = (NetDriver && NetDriver->World) ? NetDriver->World.Get() : nullptr;
2909 Объявляет — FWorldContext* const Context = GEngine->GetWorldContextFromWorld(World);
2910 Если (Context != nullptr)
2912   Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
2914     Если (Driver.NetDriver != nullptr)
2916       Вызывает Driver.NetDriver->NotifyActorChannelOpen(this, InActor)
2921 Вызывает Actor->OnActorChannelOpen(InBunch, Connection)
2924 Если (NetDriver && !NetDriver->IsServer() && !InBunch.bClose)
2926   Если (Actor->NetDormancy > DORM_Awake)
2928     Объявляет — ENetDormancy OldDormancy = Actor->NetDormancy;
2930     Записывает в Actor->NetDormancy значение DORM_Awake
2932     Если (Context != nullptr)
2934       Перебор — for (FNamedNetDriver& Driver : Context->ActiveNetDrivers)
2936         Если (Driver.NetDriver != nullptr && Driver.NetDriver != NetDriver && Driver.NetDriver->ShouldReplicateActor(InActor))
2938           Вызывает Driver.NetDriver->NotifyActorClientDormancyChanged(InActor, OldDormancy)
```

<a id="sym-1324513"></a>

## UActorChannel::Tick

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2946 · function

```
void UActorChannel::Tick()
```

AST · строки 2946–2950

```
2948 Вызывает Super::Tick()
2949 Вызывает ProcessQueuedBunches()
```

<a id="sym-1324514"></a>

## UActorChannel::CanStopTicking

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2952 · function

```
bool UActorChannel::CanStopTicking() const
```

AST · строки 2952–2955

```
2954 Возвращает Super::CanStopTicking() && PendingGuidResolves.Num() == 0 && QueuedBunches.Num() == 0
```

<a id="sym-1324515"></a>

## UActorChannel::ShouldProcessAllQueuedBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2957 · function

```
bool UActorChannel::ShouldProcessAllQueuedBunches(float CurrentTimeSeconds)
```

AST · строки 2957–2976

```
2959 Объявляет — using namespace UE::Net;
2961 Если (Connection->Driver->GetIncomingBunchFrameProcessingTimeLimit() <= 0.0f)
2963   Возвращает true
2966 Объявляет — const float SecondsWithQueuedBunches = static_cast<float>(CurrentTimeSeconds - QueuedBunchStartTime);
2967 Объявляет — const bool bExceededFailsafeTime = SecondsWithQueuedBunches > QueuedBunchTimeFailsafeSeconds;
2969 Если (bExceededFailsafeTime)
2971   Вызывает Connection->Driver->AddQueuedBunchFailsafeChannel()
2972   Вызывает UE_LOGF(LogNet, Verbose, "UActorChannel::ProcessQueuedBunches hit frame time failsafe after %.3f seconds. Processing entire queue of %d bunches for channel: %ls", SecondsWithQueuedBunches, QueuedBunches.Num(), *Describe())
2975 Возвращает bExceededFailsafeTime
```

<a id="sym-1324516"></a>

## UActorChannel::ProcessQueuedBunches

Source/Runtime/Engine/Private/DataChannel.cpp, строка 2978 · function

```
bool UActorChannel::ProcessQueuedBunches()
```

AST · строки 2978–3112

```
2980 Если (PendingGuidResolves.Num() == 0 && QueuedBunches.Num() == 0)
2982   Возвращает true
2985 Объявляет — const uint64 QueueBunchStartCycles = FPlatformTime::Cycles64();
2991 Объявляет — FNetGUIDCache* GuidCache = Connection->Driver->GetNetGuidCache().Get();
2992 Цикл — for (auto It = PendingGuidResolves.CreateIterator(); It; ++It)
2994   Если (GuidCache->GetObjectFromNetGUID(*It, true))
2997     Вызывает It.RemoveCurrent()
2999   Иначе
2999     Если (GuidCache->IsGUIDBroken(*It, true))
3002       Вызывает UE_LOGF(LogNet, Warning, "UActorChannel::ProcessQueuedBunches: Guid is broken. NetGUID: %ls, ChIndex: %i, Actor: %ls", *It->ToString(), ChIndex, *GetPathNameSafe(Actor))
3003       Вызывает It.RemoveCurrent()
3007 Если (QueuedBunches.Num() == 0)
3009   Возвращает true
3013 Обновляет bSuppressQueuedBunchWarningsDueToHitches операцией |= с Connection->Driver->DidHitchLastFrame()
3017 Объявляет — const int BunchTimeLimit = Connection->Driver->GetDuplicateLevelID() == INDEX_NONE ? CVarNetProcessQueuedBunchesMillisecondLimit.GetValueOnGameThread() : CVarNetInstantReplayProcessQueuedBunchesMillisecondLimit.GetValueOnGameThread();
3021 Объявляет — const bool bHasTimeToProcess = BunchTimeLimit == 0 || Connection->Driver->ProcessQueuedBunchesCurrentFrameMilliseconds < BunchTimeLimit;
3024 Если (bHasTimeToProcess)
3031   Если (PendingGuidResolves.Num() == 0 && (ChIndex == -1 || !Connection->KeepProcessingActorChannelBunchesMap.Contains(ActorNetGUID)) && !Connection->Driver->ShouldQueueBunchesForActorGUID(ActorNetGUID))
3035     Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ProcessQueuedBunches time"), STAT_ProcessQueuedBunchesTime, STATGROUP_Net)
3038     Объявляет — const bool bProcessAllBunches = ShouldProcessAllQueuedBunches(FPlatformTime::ToSeconds64(QueueBunchStartCycles));
3040     Объявляет — int32 BunchIndex = 0;
3041     Цикл с условием — while ((BunchIndex < QueuedBunches.Num()) && (bProcessAllBunches || !Connection->Driver->HasExceededIncomingBunchFrameProcessingTime()))
3043       Объявляет — FInBunch* QueuedInBunch = QueuedBunches[BunchIndex];
3045       Вызывает ProcessBunch(*QueuedInBunch)
3046       Операция — delete QueuedInBunch
3047       Записывает в QueuedBunches[BunchIndex] значение nullptr
3049       Операция — ++BunchIndex
3052     Вызывает UE_LOGF(LogNet, VeryVerbose, "UActorChannel::ProcessQueuedBunches: Flushing %i of %i queued bunches. ChIndex: %i, Actor: %ls", BunchIndex, QueuedBunches.Num(), ChIndex, Actor != NULL ? *Actor->GetPathName() : TEXT("NULL"))
3055     Вызывает QueuedBunches.RemoveAt(0, BunchIndex)
3058     Перебор — for (auto& ReplicatorPair : ReplicationMap)
3060       Вызывает ReplicatorPair.Value->CallRepNotifies(true)
3063     Если (UPackageMapClient * PackageMapClient = Cast< UPackageMapClient >(Connection->PackageMap))
3065       Ветка препроцессора — #if CSV_PROFILER_STATS
3066         Объявляет — FNetGUIDCache::FIsOwnerOrPawnHelper Helper(GuidCache, Connection->OwningActor, Actor);
3069       Вызывает PackageMapClient->SetHasQueuedBunches(ActorNetGUID, !QueuedBunches.IsEmpty())
3073     Если (QueuedBunches.IsEmpty())
3075       Вызывает QueuedBunchObjectReferences.Empty()
3078   Иначе
3080     Если ((FPlatformTime::Seconds() - QueuedBunchStartTime) > UE::Net::QueuedBunchTimeoutSeconds)
3082       Если (!bSuppressQueuedBunchWarningsDueToHitches && FPlatformProperties::RequiresCookedData())
3084         Вызывает UE_LOGF(LogNet, Warning, "UActorChannel::ProcessQueuedBunches: Queued bunches for longer than normal. ChIndex: %i, Actor: %ls, Queued: %i, PendingGuidResolves: %i", ChIndex, *GetPathNameSafe(Actor), QueuedBunches.Num(), PendingGuidResolves.Num())
3086         Если (UE_LOG_ACTIVE(LogNet, Log))
3088           Перебор — for (const FNetworkGUID& Guid : PendingGuidResolves)
3090             Вызывает UE_LOGF(LogNet, Log, "  PendingGuidResolve [%ls] %ls", *Guid.ToString(), *GuidCache->Describe(Guid))
3092             Объявляет — const FNetworkGUID OuterGuid = GuidCache->GetOuterNetGUID(Guid);
3093             Вызывает UE_LOGF(LogNet, Log, "      OuterGuid [%ls] %ls", *OuterGuid.ToString(), *GuidCache->Describe(OuterGuid))
3098       Записывает в QueuedBunchStartTime значение FPlatformTime::Seconds()
3103   Объявляет — const uint64 QueueBunchEndCycles = FPlatformTime::Cycles64();
3104   Объявляет — const uint64 QueueBunchDeltaCycles = QueueBunchEndCycles - QueueBunchStartCycles;
3105   Объявляет — const float QueueBunchDeltaMilliseconds = static_cast<float>(FPlatformTime::ToMilliseconds64(QueueBunchDeltaCycles));
3107   Обновляет Connection->Driver->ProcessQueuedBunchesCurrentFrameMilliseconds операцией += с QueueBunchDeltaMilliseconds
3111 Возвращает QueuedBunches.Num() == 0
```

<a id="sym-1324517"></a>

## UActorChannel::ReceivedBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3114 · function

```
void UActorChannel::ReceivedBunch(FInBunch & Bunch)
```

AST · строки 3114–3271

```
3116 Вызывает LLM_SCOPE_BYTAG(NetChannel)
3118 Вызывает check(!Closing)
3120 Если (Broken || bTornOff)
3122   Завершает вызов без значения
3125 Объявляет — TArray<TPair<FNetworkGUID, UObject*>> QueuedObjectsToTrack;
3127 Если (Connection->Driver->IsServer())
3129   Если (Bunch.bHasMustBeMappedGUIDs)
3131     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReceivedBunch: Client attempted to set bHasMustBeMappedGUIDs. Actor: %ls", *GetNameSafe(Actor))
3133     Вызывает Bunch.SetError()
3134     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ClientHasMustBeMappedGUIDs)
3136     Завершает вызов без значения
3139 Иначе
3141   Если (Bunch.bHasMustBeMappedGUIDs)
3143     Вызывает UE_NET_TRACE_SCOPE(MustBeMappedGUIDs, Bunch, Connection->GetInTraceCollector(), ENetTraceVerbosity::Trace)
3147     Объявляет — uint16 NumMustBeMappedGUIDs = 0;
3148     Операция — Bunch << NumMustBeMappedGUIDs
3150     Вызывает QueuedObjectsToTrack.Reserve(NumMustBeMappedGUIDs)
3153     Объявляет — FNetGUIDCache* GuidCache = Connection->Driver->GetNetGuidCache().Get();
3155     Ветка препроцессора — #if CSV_PROFILER_STATS
3156       Объявляет — FNetGUIDCache::FIsOwnerOrPawnHelper Helper(GuidCache, Connection->OwningActor, Actor);
3159     Цикл — for (int32 i = 0; i < NumMustBeMappedGUIDs; i++)
3161       Объявляет — FNetworkGUID NetGUID;
3162       Операция — Bunch << NetGUID
3166       Если (!GuidCache->ShouldAsyncLoad())
3168         Переходит к следующей итерации — continue;
3171       Если (FNetGuidCacheObject const * const GuidCacheObject = GuidCache->GetCacheObject(NetGUID))
3173         Если (UObject* const Object = GuidCacheObject->Object.Get())
3177           Вызывает QueuedObjectsToTrack.Emplace(NetGUID, Object)
3179         Иначе
3181           Вызывает PendingGuidResolves.Add(NetGUID)
3184           Вызывает Connection->StartTickingChannel(this)
3188           Вызывает QueuedBunchObjectReferences.Add(GuidCache->TrackQueuedBunchObjectReference(NetGUID, nullptr))
3191       Иначе
3194         Вызывает UE_LOGF(LogNet, Warning, "UActorChannel::ReceivedBunch: Received a MustBeMappedGUID that is not registered. ChIndex: %i NetGUID: %ls Channel: %ls Bunch: %ls", ChIndex, *NetGUID.ToString(), *Describe(), *Bunch.ToString())
3196         Вызывает Bunch.SetError()
3197         Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::UnregisteredMustBeMappedGUID)
3199         Завершает вызов без значения
3204   Если (Actor == NULL && Bunch.bOpen)
3207     Объявляет — FBitReaderMark Mark(Bunch);
3209     Вызывает NET_CHECKSUM(Bunch)
3211     Операция — Bunch << ActorNetGUID
3213     Вызывает Mark.Pop(Bunch)
3216     Если (Connection->IsInternalAck())
3218       Вызывает Connection->NotifyActorNetGUID(this)
3228   Если (PendingGuidResolves.Num() > 0 || QueuedBunches.Num() > 0 || Connection->KeepProcessingActorChannelBunchesMap.Contains(ActorNetGUID) || Connection->Driver->ShouldQueueBunchesForActorGUID(ActorNetGUID) || Connection->Driver->HasExceededIncomingBunchFrameProcessingTime())
3232     Если (Connection->KeepProcessingActorChannelBunchesMap.Contains(ActorNetGUID))
3234       Вызывает UE_LOGF(LogNet, Verbose, "UActorChannel::ReceivedBunch: Queuing bunch because another channel (that closed) is processing bunches for this guid still. ActorNetGUID: %ls", *ActorNetGUID.ToString())
3237     Если (QueuedBunches.Num() == 0)
3240       Записывает в QueuedBunchStartTime значение FPlatformTime::Seconds()
3241       Записывает в bSuppressQueuedBunchWarningsDueToHitches значение false
3244     Вызывает QueuedBunches.Add(new FInBunch(Bunch))
3247     Вызывает Connection->StartTickingChannel(this)
3250     Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Connection->PackageMap);
3252     Если (PackageMapClient)
3254       Вызывает PackageMapClient->SetHasQueuedBunches(ActorNetGUID, true)
3257     Если (FNetGUIDCache* LocalGuidCache = Connection->Driver->GetNetGuidCache().Get())
3259       Перебор — for (TPair<FNetworkGUID, UObject*>& NetGUIDObjectPair : QueuedObjectsToTrack)
3261         Вызывает QueuedBunchObjectReferences.Add(LocalGuidCache->TrackQueuedBunchObjectReference(NetGUIDObjectPair.Key, NetGUIDObjectPair.Value))
3265     Завершает вызов без значения
3270 Вызывает ProcessBunch(Bunch)
```

<a id="sym-1324518"></a>

## UActorChannel::ProcessBunchInternal

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3273 · function

```
void UActorChannel::ProcessBunchInternal(FInBunch & Bunch)
```

AST с фрагментами · строки 3273–3539

```
3275 Если ( Broken )
3277   Завершает вызов без значения
3280 Объявляет — uint64 StartTimeCycles = FPlatformTime::Cycles64();
3281 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT { if (Connection->Driver->GetIncomingBunchFrameProcessingTimeLimit() > 0.0f) {
3285 Объявляет — const uint64 DeltaCycles = FPlatformTime::Cycles64() - StartTimeCycles;
3286 Объявляет — const double DeltaMS = FPlatformTime::ToMilliseconds64(DeltaCycles);
3287 Вызывает Connection->Driver->AddBunchProcessingFrameTimeMS(static_cast<float>(DeltaMS))
```

<a id="sym-1324519"></a>

## UActorChannel::ProcessBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3541 · function

```
void UActorChannel::ProcessBunch(FInBunch & Bunch)
```

AST с фрагментами · строки 3541–3557

```
3543 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
3544   Если (Connection && Connection->Driver && Connection->Driver->ShouldReplicateTransactionally())
3546     Объявляет — static FName TransactionalWorkName("UActorChannel::ProcessBunch");
3547     Вызывает UE::RemoteExecutor::ExecuteTransactional(TransactionalWorkName, [this, &Bunch]() { ProcessBunchInternal(Bunch); })
3552   Фрагмент с неоднозначным синтаксисом — else
3555 Вызывает ProcessBunchInternal(Bunch)
```

<a id="sym-1324520"></a>

## UActorChannel::ProcessBunch::__anonc80d116b0202

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3548 · function

```
UActorChannel::ProcessBunch::__anonc80d116b0202()
```

Лямбда AST · строки 3548–3550

```
3547 Захват лямбды — [this, &Bunch]
3549 Вызывает ProcessBunchInternal(Bunch)
```

<a id="sym-1324521"></a>

## FScopedRoleDowngrade::FScopedRoleDowngrade

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3563 · function

```
FScopedRoleDowngrade::FScopedRoleDowngrade(AActor * InActor,const FReplicationFlags RepFlags)
```

AST · строки 3563–3575

```
3563 Инициализирует — : Actor( InActor ), ActualRemoteRole( Actor->GetRemoteRole() )
3566 Если ( ActualRemoteRole == ROLE_AutonomousProxy )
3568   Если ( !RepFlags.bNetOwner )
3570     Объявляет — constexpr bool bIsAutonomousProxy = false;
3571     Объявляет — constexpr bool bAllowForcePropertyCompare = false;
3572     Вызывает Actor->SetAutonomousProxy(bIsAutonomousProxy, bAllowForcePropertyCompare)
```

<a id="sym-1324522"></a>

## FScopedRoleDowngrade::~FScopedRoleDowngrade

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3577 · function

```
FScopedRoleDowngrade::~FScopedRoleDowngrade()
```

AST · строки 3577–3591

```
3580 Если (Actor->GetRemoteRole() != ActualRemoteRole)
3582   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(AActor, RemoteRole, Actor)
3584   Если (ActualRemoteRole == ROLE_AutonomousProxy)
3586     Объявляет — constexpr bool bIsAutonomousProxy = true;
3587     Объявляет — constexpr bool bAllowForcePropertyCompare = false;
3588     Вызывает Actor->SetAutonomousProxy(bIsAutonomousProxy, bAllowForcePropertyCompare)
```

<a id="sym-1324523"></a>

## UActorChannel::ReplicateActor

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3602 · function

```
int64 UActorChannel::ReplicateActor()
```

AST с фрагментами · строки 3602–3983

```
3604 Объявляет — using namespace UE::Net;
3605 Объявляет — using namespace UE::Net::Private;
3607 Вызывает LLM_SCOPE_BYTAG(NetChannel)
3608 Вызывает SCOPE_CYCLE_COUNTER(STAT_NetReplicateActorTime)
3610 Вызывает check(Actor)
3611 Вызывает check(!Closing)
3612 Вызывает check(Connection)
3613 Вызывает check(nullptr != Cast<UPackageMapClient>(Connection->PackageMap))
3615 Объявляет — const UWorld* const ActorWorld = Actor->GetWorld();
3616 Вызывает ensureMsgf(ActorWorld, TEXT("ActorWorld for Actor [%s] is Null"), *GetPathNameSafe(Actor))
3617 Если (ActorWorld == nullptr)
3619   Возвращает 0
3622 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
3623   Объявляет — UClass* ParentNativeClass = GetParentNativeClass(Actor->GetClass());
3624   Вызывает SCOPE_CYCLE_UOBJECT(ParentNativeClass, ParentNativeClass)
3627 Объявляет — const bool bReplay = Connection->IsReplay();
3628 Объявляет — const bool bEnableScopedCycleCounter = !bReplay && GReplicateActorTimingEnabled;
3629 Объявляет — FSimpleScopeSecondsCounter ScopedSecondsCounter(GReplicateActorTimeSeconds, bEnableScopedCycleCounter);
3631 Если (!bReplay)
3633   Операция — GNumReplicateActorCalls++
3637 Если (bIsInDormancyHysteresis && (Connection->ResendAllDataState == EResendAllDataState::None))
3639   Возвращает 0
3643 Если (bIsReplicatingActor)
3645   Объявляет — FString Error(FString::Printf(TEXT("ReplicateActor called while already replicating! %s"), *Describe()));
3646   Вызывает UE_LOGF(LogNet, Log, "%ls", *Error)
3647   Вызывает ensureMsgf(false, TEXT("%s"), *Error)
3648   Возвращает 0
3651 Если (bActorIsPendingKill)
3654   Возвращает 0
3660 Если (!IsValidChecked(Actor) || Actor->IsUnreachable())
3662   Записывает в bActorIsPendingKill значение true
3663   Вызывает ActorReplicator.Reset()
3664   Объявляет — FString Error(FString::Printf(TEXT("ReplicateActor called with PendingKill Actor! %s"), *Describe()));
3665   Вызывает UE_LOGF(LogNet, Log, "%ls", *Error)
3666   Вызывает ensureMsgf(false, TEXT("%s"), *Error)
3667   Возвращает 0
3670 Если (bPausedUntilReliableACK)
3672   Если (NumOutRec > 0)
3674     Возвращает 0
3676   Записывает в bPausedUntilReliableACK значение 0
3677   Вызывает UE_LOGF(LogNet, Verbose, "ReplicateActor: bPausedUntilReliableACK is ending now that reliables have been ACK'd. %ls", *Describe())
3680 Если (bNetReplicateOnlyBeginPlay && !IsActorReadyForReplication() && !bIsForcedSerializeFromRPC)
3682   Вызывает UE_LOGF(LogNet, Verbose, "ReplicateActor ignored since actor is not BeginPlay yet: %ls", *Describe())
3683   Возвращает 0
3686 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FNetViewer>& NetViewers = ActorWorld->GetWorldSettings()->ReplicationViewers;
3688 Объявляет — bool bIsNewlyReplicationPaused = false;
3689 Объявляет — bool bIsNewlyReplicationUnpaused = false;
3691 Если (OpenPacketId.First != INDEX_NONE && NetViewers.Num() > 0)
3693   Объявляет — bool bNewPaused = false;
3695   Объявляет — const bool bOldPaused = IsReplicationPaused();
3698   Если (bOldPaused && bNewPaused)
3700     Возвращает 0
3703   Записывает в bIsNewlyReplicationUnpaused значение bOldPaused && !bNewPaused
3704   Записывает в bIsNewlyReplicationPaused значение !bOldPaused && bNewPaused
3705   Вызывает SetReplicationPaused(bNewPaused)
3707 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // The package map shouldn't have any carry over guids // Static cast is fine here, since we check above. UPackageMapClient* PackageMapClient = static_cast<UPackageMapClient*>(Connection->PackageMap);
3712 Если (PackageMapClient->GetMustBeMappedGuidsInLastBunch().Num() != 0)
3714   Вызывает UE_LOGF(LogNet, Warning, "ReplicateActor: PackageMap->GetMustBeMappedGuidsInLastBunch().Num() != 0: %i: Channel: %ls", PackageMapClient->GetMustBeMappedGuidsInLastBunch().Num(), *Describe())
3717 Объявляет — bool bWroteSomethingImportant = bIsNewlyReplicationUnpaused || bIsNewlyReplicationPaused;
3720 Объявляет — FOutBunch Bunch( this, 0 );
3723 Объявляет — UE::Net::FNetTokenExportScope NetTokenExportScope(Bunch, Connection->GetDriver()->GetNetTokenStore(), Bunch.NetTokensPendingExport, "ReplicateActor");
3725 Если ( Bunch.IsError() )
3727   Возвращает 0
3731 Записывает в DataChannelInternal::CachedNetworkSubsystem значение ActorWorld->GetSubsystem<UNetworkSubsystem>()
3732 Вызывает check(DataChannelInternal::CachedNetworkSubsystem)
3733 Операция — ON_SCOPE_EXIT { DataChannelInternal::CachedNetworkSubsystem = nullptr; }
3738 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
3739   Вызывает SetTraceCollector(Bunch, UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace))
3742 Если (bIsNewlyReplicationPaused)
3744   Записывает в Bunch.bReliable значение true
3745   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Bunch.bIsReplicationPaused = true;
3747   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
3750 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3751   Если (CVarNetReliableDebug.GetValueOnAnyThread() > 0)
3753     Записывает в Bunch.DebugString значение FString::Printf(TEXT("%.2f ActorBunch: %s"), Connection->Driver->GetElapsedTime(), *Actor->GetName() )
3757 Ветка препроцессора — #if UE_NET_REPACTOR_NAME_DEBUG
3759   Объявляет — volatile PTRINT ActorName;
3761   Если (bReplay && (GCVarNetActorNameDebug || GCVarNetSubObjectNameDebug))
3763     Записывает в GMetAsyncDemoNameDebugChance значение HasMetAsyncDemoNameDebugChance()
3765     Если (GCVarNetActorNameDebug && GMetAsyncDemoNameDebugChance)
3767       Записывает в ActorName значение UE_NET_ALLOCA_NAME_DEBUG_BUFFER()
3769       Вызывает StoreFullName(ActorName, Actor)
3774 Вызывает FGuardValue_Bitfield(bIsReplicatingActor, true)
3775 Объявляет — FScopedRepContext RepContext(Connection, Actor);
3777 Объявляет — FReplicationFlags RepFlags;
3780 Если ( OpenPacketId.First != INDEX_NONE && (Connection->ResendAllDataState == EResendAllDataState::None) )
3782   Если ( !SpawnAcked && OpenAcked )
3787     Записывает в SpawnAcked значение 1
3788     Цикл — for (auto RepComp = ReplicationMap.CreateIterator(); RepComp; ++RepComp)
3790       Вызывает RepComp.Value()->ForceRefreshUnreliableProperties()
3794 Иначе
3796   Если (Connection->ResendAllDataState == EResendAllDataState::SinceCheckpoint)
3798     Записывает в RepFlags.bNetInitial значение !bOpenedForCheckpoint
3800   Иначе
3802     Записывает в RepFlags.bNetInitial значение true
3805   Записывает в Bunch.bClose значение Actor->bNetTemporary
3806   Записывает в Bunch.bReliable значение true
3810 Объявляет — UNetConnection* OwningConnection = Actor->GetNetConnection();
3812 Записывает в RepFlags.bNetOwner значение (OwningConnection == Connection || (OwningConnection != nullptr && OwningConnection->IsA(UChildConnection::StaticClass()) && ((UChildConnection*)OwningConnection)->Parent == Connection))
3818 Если (RepFlags.bNetInitial && OpenedLocally)
3820   Вызывает UE_NET_TRACE_SCOPE(NewActor, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
3822   Вызывает Connection->PackageMap->SerializeNewActor(Bunch, this, static_cast<AActor*&>(Actor))
3823   Записывает в bWroteSomethingImportant значение true
3825   Вызывает Actor->OnSerializeNewActor(Bunch)
3827   Записывает в RepFlags.bForceInitialDirty значение Bunch.bOutWantsFullInitState
3831 Объявляет — TUniquePtr<FScopedRoleDowngrade> ScopedRoleDowngrade;
3832 Если (Connection->Driver->CanDowngradeActorRole(Connection, Actor))
3834   Записывает в ScopedRoleDowngrade значение MakeUnique<FScopedRoleDowngrade>(Actor, RepFlags)
3837 Записывает в RepFlags.bNetSimulated значение (Actor->GetRemoteRole() == ROLE_SimulatedProxy)
3839 Если (Actor->GetRemoteRole() == ROLE_AutonomousProxy && Connection->IsProxyConnection())
3841   Записывает в RepFlags.bNetSimulated значение true
3844 Записывает в RepFlags.bRepPhysics значение Actor->GetReplicatedMovement().bRepPhysics
3845 Записывает в RepFlags.bReplay значение bReplay
3846 Записывает в RepFlags.bClientReplay значение ActorWorld->IsRecordingClientReplay()
3847 Обновляет RepFlags.bForceInitialDirty операцией |= с Connection->IsForceInitialDirty()
3848 Если (EnumHasAnyFlags(ActorReplicator->RepLayout->GetFlags(), ERepLayoutFlags::HasDynamicConditionProperties))
3850   Если (const FRepState* RepState = ActorReplicator->RepState.Get())
3852     Объявляет — const FSendingRepState* SendingRepState = RepState->GetSendingRepState();
3853     Если (const FRepChangedPropertyTracker* PropertyTracker = SendingRepState ? SendingRepState->RepChangedPropertyTracker.Get() : nullptr)
3855       Записывает в RepFlags.CondDynamicChangeCounter значение PropertyTracker->GetDynamicConditionChangeCounter()
3860 Вызывает UE_LOGF(LogNetTraffic, Log, "Replicate %ls, bNetInitial: %d, bNetOwner: %d", *Actor->GetName(), RepFlags.bNetInitial, RepFlags.bNetOwner)
3862 Объявляет — FMemMark MemMark(FMemStack::Get());
3868 Ветка препроцессора — #if USE_NETWORK_PROFILER
3869   Объявляет — const uint32 ActorReplicateStartTime = GNetworkProfiler.IsTrackingEnabled() ? FPlatformTime::Cycles() : 0;
3872 Если (!bIsNewlyReplicationPaused)
3876   Вызывает UE_NET_TRACE_OBJECT_SCOPE(ActorReplicator->ObjectNetGUID, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
3878   Объявляет — const bool bCanSkipUpdate = ActorReplicator->CanSkipUpdate(RepFlags);
3880   Если (UE::Net::bPushModelValidateSkipUpdate || !bCanSkipUpdate)
3882     Обновляет bWroteSomethingImportant операцией |= с ActorReplicator->ReplicateProperties(Bunch, RepFlags)
3885   Вызывает ensureMsgf(!UE::Net::bPushModelValidateSkipUpdate || !bCanSkipUpdate || !bWroteSomethingImportant, TEXT("Actor wrote data but we thought it was skippable: %s"), *GetFullNameSafe(Actor))
3888   Обновляет bWroteSomethingImportant операцией |= с DoSubObjectReplication(Bunch, RepFlags)
3890   Если (Connection->ResendAllDataState != EResendAllDataState::None)
3892     Объявляет — int64 NumBitsWrote = 0;
3893     Если (bWroteSomethingImportant)
3895       Вызывает SendBunch(&Bunch, 1)
3896       Записывает в NumBitsWrote значение Bunch.GetNumBits()
3899     Вызывает MemMark.Pop()
3900     Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackReplicateActor(Actor, RepFlags, FPlatformTime::Cycles() - ActorReplicateStartTime, Connection))
3901     Вызывает Connection->GetDriver()->GetMetrics()->IncrementInt(UE::Net::Metric::NumReplicatedActorBytes, (NumBitsWrote + 7) >> 3)
3903     Возвращает NumBitsWrote
3907   Обновляет bWroteSomethingImportant операцией |= с UpdateDeletedSubObjects(Bunch)
3911 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackReplicateActor(Actor, RepFlags, FPlatformTime::Cycles() - ActorReplicateStartTime, Connection))
3917 Объявляет — int64 NumBitsWrote = 0;
3918 Если (bWroteSomethingImportant)
3921   Объявляет — FPacketIdRange PacketRange = SendBunch( &Bunch, 1 );
3923   Если (!bIsNewlyReplicationPaused)
3925     Цикл — for (auto RepComp = ReplicationMap.CreateIterator(); RepComp; ++RepComp)
3927       Вызывает RepComp.Value()->PostSendBunch(PacketRange, Bunch.bReliable)
3930     Ветка препроцессора — #if NET_ENABLE_SUBOBJECT_REPKEYS
3932       Если (PendingObjKeys.Num() > 0)
3935         Цикл — for (int32 PacketId = PacketRange.First; PacketId <= PacketRange.Last; ++PacketId)
3938           Объявляет — FPacketRepKeyInfo &Info = SubobjectNakMap.FindOrAdd(PacketId % SubobjectRepKeyBufferSize);
3939           Если (Info.PacketID != PacketId)
3941             Вызывает UE_LOGF(LogNetTraffic, Verbose, "ActorChannel[%d]: Clearing out PacketRepKeyInfo for new packet: %d", ChIndex, PacketId)
3942             Вызывает Info.ObjKeys.Empty(Info.ObjKeys.Num())
3944           Записывает в Info.PacketID значение PacketId
3945           Вызывает Info.ObjKeys.Append(PendingObjKeys)
3947           Если (UE_LOG_ACTIVE(LogNetTraffic, Verbose))
3949             Объявляет — FString VerboseString;
3950             Цикл — for (auto KeyIt = PendingObjKeys.CreateIterator(); KeyIt; ++KeyIt)
3952               Обновляет VerboseString операцией += с FString::Printf(TEXT(" %d"), *KeyIt)
3955             Вызывает UE_LOGF(LogNetTraffic, Verbose, "ActorChannel[%d]: Sending ObjKeys: %ls", ChIndex, *VerboseString)
3961     Если (Actor->bNetTemporary)
3963       Вызывает LLM_SCOPE_BYTAG(NetConnection)
3964       Вызывает Connection->SentTemporaries.Add(Actor)
3967   Записывает в NumBitsWrote значение Bunch.GetNumBits()
3970 Ветка препроцессора — #if NET_ENABLE_SUBOBJECT_REPKEYS
3971   Вызывает PendingObjKeys.Empty()
3975 Записывает в LastUpdateTime значение Connection->Driver->GetElapsedTime()
3977 Вызывает MemMark.Pop()
3979 Записывает в bForceCompareProperties значение false
3981 Вызывает Connection->GetDriver()->GetMetrics()->IncrementInt(UE::Net::Metric::NumReplicatedActorBytes, (NumBitsWrote + 7) >> 3)
3982 Возвращает NumBitsWrote
```

<a id="sym-1324524"></a>

## UActorChannel::DoSubObjectReplication

Source/Runtime/Engine/Private/DataChannel.cpp, строка 3985 · function

```
bool UActorChannel::DoSubObjectReplication(FOutBunch & Bunch,FReplicationFlags & OutRepFlags)
```

AST · строки 3985–4014

```
3987 Объявляет — bool bWroteSomethingImportant = false;
3989 Если (Actor->IsUsingRegisteredSubObjectList())
3992   Обновляет bWroteSomethingImportant операцией |= с ReplicateRegisteredSubObjects(Bunch, OutRepFlags)
3994   Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
3995     Если (UE::Net::GCVarCompareSubObjectsReplicated)
3997       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Validate_ReplicatedSubObjects)
3998       Вызывает ValidateReplicatedSubObjects()
4000       Записывает в DataChannelInternal::bTrackReplicatedSubObjects значение false
4004 Иначе
4007   Обновляет bWroteSomethingImportant операцией |= с Actor->ReplicateSubobjects(this, &Bunch, &OutRepFlags)
4010 Объявляет — AActor* TempNull(nullptr);
4011 Вызывает SetCurrentSubObjectOwner(TempNull)
4013 Возвращает bWroteSomethingImportant
```

<a id="sym-1324525"></a>

## UActorChannel::UpdateDeletedSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4016 · function

```
bool UActorChannel::UpdateDeletedSubObjects(FOutBunch & Bunch)
```

AST · строки 4016–4142

```
4018 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NetDeletedSubObjects)
4020 Объявляет — bool bWroteSomethingImportant = false;
4022 Объявляет — auto DeleteSubObject = [this, &bWroteSomethingImportant, &Bunch](FNetworkGUID ObjectNetGUID, const TWeakObjectPtr<UObject>& ObjectPtrToRemove, ESubObjectDeleteFlag DeleteFlag) { if (ObjectNetGUID.IsValid()) { UE_NET_TRACE_SCOPE(ContentBlockForSubObjectDelete, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace); UE_NET_TRACE_OBJECT_SCOPE(ObjectNetGUID, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace); UE_LOGF(LogNetSubObject, Verbose, "NetSubObject: Sending request to %ls %ls::%ls (0x%p) NetGUID %ls", ToString(DeleteFlag), *Actor->GetName(), *GetNameSafe(ObjectPtrToRemove.GetEvenIfUnreachable()), ObjectPtrToRemove.GetEvenIfUnreachable(), *ObjectNetGUID.ToString()); // Write a deletion content header: WriteContentBlockForSubObjectDelete(Bunch, ObjectNetGUID, DeleteFlag); bWroteSomethingImportant = true; Bunch.bReliable = true; } else { UE_LOGF(LogNetTraffic, Error, "Unable to write subobject delete for %ls::%ls (0x%p), object replicator has invalid NetGUID", *GetPathNameSafe(Actor), *GetNameSafe(ObjectPtrToRemove.GetEvenIfUnreachable()), ObjectPtrToRemove.GetEvenIfUnreachable()); } };
4043 Объявляет — UE::Net::FDormantObjectMap* DormantObjects = Connection->GetDormantFlushedObjectsForActor(Actor);
4045 Если (DormantObjects)
4048   Цикл — for (auto RepComp = ReplicationMap.CreateIterator(); RepComp; ++RepComp)
4050     Вызывает DormantObjects->Remove(RepComp.Value()->ObjectNetGUID)
4054 Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
4055   Объявляет — TArray< TWeakObjectPtr<UObject>, TInlineAllocator<16> > SubObjectsRemoved;
4058   Объявляет — FNetworkObjectList::FActorInvalidSubObjectView InvalidSubObjects = Connection->Driver->GetNetworkObjectList().FindActorInvalidSubObjects(Actor);
4059   Если (InvalidSubObjects.HasInvalidSubObjects() && ChannelSubObjectDirtyCount != InvalidSubObjects.GetDirtyCount())
4061     Записывает в ChannelSubObjectDirtyCount значение InvalidSubObjects.GetDirtyCount()
4063     Перебор — for (const FNetworkObjectList::FSubObjectChannelReference& SubObjectRef : InvalidSubObjects.GetInvalidSubObjects())
4065       Вызывает ensure(SubObjectRef.Status != ENetSubObjectStatus::Active)
4070       Если (UObject* ObjectToRemove = SubObjectRef.SubObjectPtr.GetEvenIfUnreachable())
4072         Если (TSharedRef<FObjectReplicator>* SubObjectReplicator = ReplicationMap.Find(ObjectToRemove))
4074           Объявляет — const ESubObjectDeleteFlag DeleteFlag = SubObjectRef.IsTearOff() ? ESubObjectDeleteFlag::TearOff : ESubObjectDeleteFlag::ForceDelete;
4075           Вызывает SubObjectsRemoved.Add(SubObjectRef.SubObjectPtr)
4076           Вызывает DeleteSubObject((*SubObjectReplicator)->ObjectNetGUID, SubObjectRef.SubObjectPtr, DeleteFlag)
4077           Вызывает (*SubObjectReplicator)->CleanUp()
4078           Вызывает ReplicationMap.Remove(ObjectToRemove)
4083     Если (!SubObjectsRemoved.IsEmpty())
4085       Вызывает Connection->Driver->GetNetworkObjectList().RemoveMultipleInvalidSubObjectChannelReference(Actor, SubObjectsRemoved, this)
4086       Вызывает SubObjectsRemoved.Reset()
4092 Цикл — for (auto RepComp = ReplicationMap.CreateIterator(); RepComp; ++RepComp)
4094   Объявляет — TSharedRef<FObjectReplicator>& SubObjectReplicator = RepComp.Value();
4096   Объявляет — const TWeakObjectPtr<UObject> WeakObjPtr = SubObjectReplicator->GetWeakObjectPtr();
4097   Если (!WeakObjPtr.IsValid())
4102     Если (!ensureMsgf(ActorReplicator.Get() != &SubObjectReplicator.Get(), TEXT("UActorChannel::ReplicateActor: Actor was deleting during replication: %s"), *Describe()))
4104       Вызывает ActorReplicator.Reset()
4107     Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
4108       Вызывает SubObjectsRemoved.Add(WeakObjPtr)
4111     Вызывает DeleteSubObject(SubObjectReplicator->ObjectNetGUID, WeakObjPtr, ESubObjectDeleteFlag::Destroyed)
4112     Вызывает SubObjectReplicator->CleanUp()
4114     Вызывает RepComp.RemoveCurrent()
4118 Если (DormantObjects)
4120   Цикл — for (auto DormComp = DormantObjects->CreateConstIterator(); DormComp; ++DormComp)
4122     Объявляет — const FNetworkGUID& NetGuid = DormComp.Key();
4123     Объявляет — const TWeakObjectPtr<UObject>& WeakObjPtr = DormComp.Value();
4125     Если (!WeakObjPtr.IsValid())
4127       Вызывает DeleteSubObject(NetGuid, WeakObjPtr, ESubObjectDeleteFlag::Destroyed)
4131   Вызывает Connection->ClearDormantFlushedObjectsForActor(Actor)
4134 Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
4135   Если (!SubObjectsRemoved.IsEmpty())
4137     Вызывает Connection->Driver->GetNetworkObjectList().RemoveMultipleSubObjectChannelReference(Actor, SubObjectsRemoved, this)
4141 Возвращает bWroteSomethingImportant
```

<a id="sym-1324526"></a>

## UActorChannel::UpdateDeletedSubObjects::__anonc80d116b0302

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4023 · function

```
UActorChannel::UpdateDeletedSubObjects::__anonc80d116b0302(FNetworkGUID ObjectNetGUID, const TWeakObjectPtr<UObject>& ObjectPtrToRemove, ESubObjectDeleteFlag DeleteFlag)
```

Лямбда AST · строки 4023–4041

```
4022 Захват лямбды — [this, &bWroteSomethingImportant, &Bunch]
4024 Если (ObjectNetGUID.IsValid())
4026   Вызывает UE_NET_TRACE_SCOPE(ContentBlockForSubObjectDelete, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
4027   Вызывает UE_NET_TRACE_OBJECT_SCOPE(ObjectNetGUID, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
4029   Вызывает UE_LOGF(LogNetSubObject, Verbose, "NetSubObject: Sending request to %ls %ls::%ls (0x%p) NetGUID %ls", ToString(DeleteFlag), *Actor->GetName(), *GetNameSafe(ObjectPtrToRemove.GetEvenIfUnreachable()), ObjectPtrToRemove.GetEvenIfUnreachable(), *ObjectNetGUID.ToString())
4032   Вызывает WriteContentBlockForSubObjectDelete(Bunch, ObjectNetGUID, DeleteFlag)
4034   Записывает в bWroteSomethingImportant значение true
4035   Записывает в Bunch.bReliable значение true
4037 Иначе
4039   Вызывает UE_LOGF(LogNetTraffic, Error, "Unable to write subobject delete for %ls::%ls (0x%p), object replicator has invalid NetGUID", *GetPathNameSafe(Actor), *GetNameSafe(ObjectPtrToRemove.GetEvenIfUnreachable()), ObjectPtrToRemove.GetEvenIfUnreachable())
```

<a id="sym-1324527"></a>

## UActorChannel::CanSubObjectReplicateToClient

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4144 · function

```
bool UActorChannel::CanSubObjectReplicateToClient(const APlayerController * PlayerController,ELifetimeCondition NetCondition,FObjectKey SubObjectKey,const TStaticBitArray<COND_Max> & ConditionMap,const UE::Net::FNetConditionGroupManager & ConditionGroupManager)
```

AST · строки 4144–4177

```
4151 Объявляет — bool bCanReplicateToClient = ConditionMap[NetCondition];
4153 Если (NetCondition == COND_NetGroup)
4155   Объявляет — TArrayView<const FName> NetGroups = ConditionGroupManager.GetSubObjectNetConditionGroups(SubObjectKey);
4157   Цикл — for (int i=0; i < NetGroups.Num() && !bCanReplicateToClient; ++i)
4159     Объявляет — const FName NetGroup = NetGroups[i];
4161     Если (UE::Net::NetGroupOwner == NetGroup)
4163       Записывает в bCanReplicateToClient значение ConditionMap[COND_OwnerOnly]
4165     Иначе
4165       Если (UE::Net::NetGroupReplay == NetGroup)
4167         Записывает в bCanReplicateToClient значение ConditionMap[COND_ReplayOnly]
4169       Иначе
4171         Записывает в bCanReplicateToClient значение PlayerController->IsMemberOfNetConditionGroup(NetGroup)
4176 Возвращает bCanReplicateToClient
```

<a id="sym-1324528"></a>

## UActorChannel::ReplicateRegisteredSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4179 · function

```
bool UActorChannel::ReplicateRegisteredSubObjects(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 4179–4234

```
4181 Объявляет — using namespace UE::Net;
4182 Объявляет — using namespace UE::Net::Private;
4184 Вызывает check(Actor->IsUsingRegisteredSubObjectList())
4186 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4187   Если (GCVarCompareSubObjectsReplicated || GCVarDetectDeprecatedReplicateSubObjects)
4189     Вызывает TestLegacyReplicateSubObjects(Bunch, RepFlags)
4192     Записывает в DataChannelInternal::bTrackReplicatedSubObjects значение GCVarCompareSubObjectsReplicated
4196 Объявляет — const TStaticBitArray<COND_Max> ConditionMap = UE::Net::BuildConditionMapFromRepFlags(RepFlags);
4198 Объявляет — bool bWroteSomethingImportant = false;
4202 Вызывает SetCurrentSubObjectOwner(Actor)
4204 Обновляет bWroteSomethingImportant операцией |= с WriteSubObjects(Actor, FSubObjectRegistryGetter::GetSubObjects(Actor), Bunch, RepFlags, ConditionMap)
4208 Перебор — for( const FReplicatedComponentInfo& RepComponentInfo : FSubObjectRegistryGetter::GetReplicatedComponents(Actor) )
4210   Если (CanSubObjectReplicateToClient(Connection->PlayerController, RepComponentInfo.NetCondition, RepComponentInfo.Key, ConditionMap, DataChannelInternal::CachedNetworkSubsystem->GetNetConditionGroupManager()))
4212     Объявляет — UActorComponent* ReplicatedComponent = RepComponentInfo.Component;
4214     Вызывает checkf(IsValid(ReplicatedComponent), TEXT("Found invalid replicated component (%s) registered in %s"), *GetNameSafe(ReplicatedComponent), *Actor->GetName())
4216     Вызывает SetCurrentSubObjectOwner(ReplicatedComponent)
4217     Если (ReplicatedComponent->IsUsingRegisteredSubObjectList())
4219       Обновляет bWroteSomethingImportant операцией |= с WriteSubObjects(ReplicatedComponent, RepComponentInfo.SubObjects, Bunch, RepFlags, ConditionMap)
4221     Иначе
4224       Обновляет bWroteSomethingImportant операцией |= с ReplicatedComponent->ReplicateSubobjects(this, &Bunch, const_cast<FReplicationFlags*>(&RepFlags))
4228     Вызывает SetCurrentSubObjectOwner(Actor)
4229     Обновляет bWroteSomethingImportant операцией |= с WriteSubObjectInBunch(ReplicatedComponent, Bunch, RepFlags)
4233 Возвращает bWroteSomethingImportant
```

<a id="sym-1324529"></a>

## UActorChannel::SetCurrentSubObjectOwner

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4237 · function

```
void UActorChannel::SetCurrentSubObjectOwner(AActor * SubObjectOwner)
```

AST · строки 4237–4241

```
4239 Записывает в DataChannelInternal::CurrentSubObjectOwner значение SubObjectOwner
4240 Записывает в DataChannelInternal::bIgnoreLegacyReplicateSubObject значение false
```

<a id="sym-1324530"></a>

## UActorChannel::SetCurrentSubObjectOwner

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4243 · function

```
void UActorChannel::SetCurrentSubObjectOwner(UActorComponent * SubObjectOwner)
```

AST · строки 4243–4247

```
4245 Записывает в DataChannelInternal::CurrentSubObjectOwner значение SubObjectOwner
4246 Записывает в DataChannelInternal::bIgnoreLegacyReplicateSubObject значение SubObjectOwner && SubObjectOwner->IsUsingRegisteredSubObjectList()
```

<a id="sym-1324531"></a>

## UActorChannel::CanIgnoreDeprecatedReplicateSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4250 · function

```
bool UActorChannel::CanIgnoreDeprecatedReplicateSubObjects()
```

AST · строки 4250–4253

```
4252 Возвращает UE::Net::GCVarDetectDeprecatedReplicateSubObjects && DataChannelInternal::bTestingLegacyMethodForComparison
```

<a id="sym-1324532"></a>

## UActorChannel::ReplicateSubobject

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4256 · function

```
bool UActorChannel::ReplicateSubobject(UObject * SubObj,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 4256–4309

```
4258 Если (!IsValid(SubObj))
4260   Возвращает false
4263 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4264   Если (DataChannelInternal::bTestingLegacyMethodForComparison)
4266     Если (UE::Net::GCVarDetectDeprecatedReplicateSubObjects)
4268       Если (DataChannelInternal::CurrentSubObjectOwner == Actor)
4270         Вызывает ensureMsgf(false, TEXT("ReplicateSubObjects() should not be implemented in class %s since bReplicateUsingRegisteredSubObjectList is true. Delete the function and use AddReplicatedSubObject instead."), *Actor->GetClass()->GetName())
4273       Иначе
4275         Вызывает ensureMsgf(false, TEXT("ReplicateSubObjects() should not be implemented in class %s owned by %s (class %s) since bReplicateUsingRegisteredSubObjectList is true. Delete the function and use AddReplicatedSubObject instead."), *GetNameSafe(DataChannelInternal::CurrentSubObjectOwner?DataChannelInternal::CurrentSubObjectOwner->GetClass():nullptr), *Actor->GetName(), *Actor->GetClass()->GetName())
4280     Иначе
4282       Вызывает DataChannelInternal::LegacySubObjectsCollected.Emplace(DataChannelInternal::FSubObjectReplicatedInfo(SubObj))
4285     Возвращает false
4289 Объявляет — bool bWroteSomethingImportant = false;
4291 Если (!DataChannelInternal::bIgnoreLegacyReplicateSubObject)
4293   Записывает в bWroteSomethingImportant значение WriteSubObjectInBunch(SubObj, Bunch, RepFlags)
4295 Иначе
4297   Объявляет — using namespace UE::Net;
4299   Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4301     Объявляет — UActorComponent* Component = CastChecked<UActorComponent>(DataChannelInternal::CurrentSubObjectOwner);
4302     Объявляет — const bool bIsInRegistry = FSubObjectRegistryGetter::IsSubObjectInRegistry(Actor, Component, SubObj);
4303     Вызывает ensureMsgf(bIsInRegistry, TEXT("ReplicatedSubObject %s was replicated using the legacy method but it is not in %s::%s registered list. It won't be replicated at all."), *SubObj->GetName(), *Actor->GetName(), *Component->GetName())
4308 Возвращает bWroteSomethingImportant
```

<a id="sym-1324533"></a>

## UActorChannel::TestLegacyReplicateSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4311 · function

```
void UActorChannel::TestLegacyReplicateSubObjects(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 4311–4322

```
4313 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4315   Записывает в DataChannelInternal::bTestingLegacyMethodForComparison значение true
4317   Вызывает SetCurrentSubObjectOwner(Actor)
4318   Вызывает Actor->ReplicateSubobjects(this, &Bunch, &RepFlags)
4320   Записывает в DataChannelInternal::bTestingLegacyMethodForComparison значение false
```

<a id="sym-1324534"></a>

## UActorChannel::TestLegacyReplicateSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4324 · function

```
void UActorChannel::TestLegacyReplicateSubObjects(UActorComponent * ReplicatedComponent,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 4324–4335

```
4326 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4328   Записывает в DataChannelInternal::bTestingLegacyMethodForComparison значение true
4330   Вызывает SetCurrentSubObjectOwner(ReplicatedComponent)
4331   Вызывает ReplicatedComponent->ReplicateSubobjects(this, &Bunch, &RepFlags)
4333   Записывает в DataChannelInternal::bTestingLegacyMethodForComparison значение false
```

<a id="sym-1324535"></a>

## UActorChannel::ReplicateSubobject

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4338 · function

```
bool UActorChannel::ReplicateSubobject(UActorComponent * ReplicatedComponent,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 4338–4389

```
4340 Если (!IsValid(ReplicatedComponent))
4342   Возвращает false
4345 Объявляет — using namespace UE::Net;
4348 Если (ReplicatedComponent->IsUsingRegisteredSubObjectList() && !DataChannelInternal::bTestingLegacyMethodForComparison)
4350   Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4351     Если (GCVarCompareSubObjectsReplicated || GCVarDetectDeprecatedReplicateSubObjects)
4353       Вызывает TestLegacyReplicateSubObjects(ReplicatedComponent, Bunch, RepFlags)
4356       Записывает в DataChannelInternal::bTrackReplicatedSubObjects значение GCVarCompareSubObjectsReplicated
4360   Объявляет — bool bWroteSomethingImportant = false;
4362   Объявляет — const TStaticBitArray<COND_Max> ConditionMap = UE::Net::BuildConditionMapFromRepFlags(RepFlags);
4364   Вызывает checkf(Actor->IsUsingRegisteredSubObjectList() == false, TEXT("This code should only be hit when an Actor that does NOT support the SubObjectList is replicating an ActorComponent that does: %s replicating %s."), *Actor->GetName(), *ReplicatedComponent->GetName())
4368   Обновляет bWroteSomethingImportant операцией |= с WriteComponentSubObjects(ReplicatedComponent, Bunch, RepFlags, ConditionMap)
4370   Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4371     Если (GCVarCompareSubObjectsReplicated)
4373       Вызывает ValidateReplicatedSubObjects()
4375       Записывает в DataChannelInternal::bTrackReplicatedSubObjects значение false
4380   Вызывает SetCurrentSubObjectOwner(Actor)
4381   Обновляет bWroteSomethingImportant операцией |= с WriteSubObjectInBunch(ReplicatedComponent, Bunch, RepFlags)
4383   Возвращает bWroteSomethingImportant
4385 Иначе
4387   Возвращает ReplicateSubobject(StaticCast<UObject*>(ReplicatedComponent), Bunch, RepFlags)
```

<a id="sym-1324536"></a>

## UActorChannel::WriteComponentSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4391 · function

```
bool UActorChannel::WriteComponentSubObjects(UActorComponent * ReplicatedComponent,FOutBunch & Bunch,FReplicationFlags RepFlags,const TStaticBitArray<COND_Max> & ConditionMap)
```

AST · строки 4391–4400

```
4393 Объявляет — using namespace UE::Net;
4394 Если (const FSubObjectRegistry* SubObjectList = FSubObjectRegistryGetter::GetSubObjectsOfActorComponent(Actor, ReplicatedComponent))
4396   Возвращает WriteSubObjects(ReplicatedComponent, *SubObjectList, Bunch, RepFlags, ConditionMap)
4399 Возвращает false
```

<a id="sym-1324537"></a>

## UActorChannel::WriteSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4402 · function

```
bool UActorChannel::WriteSubObjects(UObject * SubObjectOwner,const UE::Net::FSubObjectRegistry & SubObjectList,FOutBunch & Bunch,FReplicationFlags RepFlags,const TStaticBitArray<COND_Max> & ConditionMap)
```

AST с фрагментами · строки 4402–4458

```
4404 Объявляет — using namespace UE::Net;
4405 Объявляет — using namespace UE::Net::Private;
4407 Если (SubObjectList.IsEmpty())
4409   Возвращает false
4412 Объявляет — bool bWroteSomethingImportant = false;
4414 Ветка препроцессора — #if UE_NET_REPACTOR_NAME_DEBUG
4416   Объявляет — const bool bSubObjectNameDebug = GCVarNetSubObjectNameDebug && GMetAsyncDemoNameDebugChance && Connection->IsReplay();
4417   Объявляет — volatile PTRINT SubObjName = bSubObjectNameDebug ? UE_NET_ALLOCA_NAME_DEBUG_BUFFER() : 0;
4420 Ветка препроцессора — #if UE_NET_SUBOBJECTLIST_WEAKPTR
4421   Объявляет — TArray<int32, TInlineAllocator<8>> InvalidSubObjects;
4424 Объявляет — const TArray<FSubObjectRegistry::FEntry>& SubObjects = SubObjectList.GetRegistryList();
4426 Цикл — for (int32 Index=0; Index < SubObjects.Num(); ++Index)
4428   Объявляет — const FSubObjectRegistry::FEntry& SubObjectInfo = SubObjects[Index];
4430   Если (UObject* SubObjectToReplicate = SubObjectInfo.GetSubObject())
4432     Вызывает checkf(IsValid(SubObjectToReplicate), TEXT("Found invalid subobject (%s) registered in %s::%s"), *GetNameSafe(SubObjectToReplicate), *Actor->GetName(), *GetNameSafe(SubObjectOwner))
4434     Если (CanSubObjectReplicateToClient(Connection->PlayerController, SubObjectInfo.NetCondition, SubObjectInfo.Key, ConditionMap, DataChannelInternal::CachedNetworkSubsystem->GetNetConditionGroupManager()))
4436       Ветка препроцессора — #if UE_NET_REPACTOR_NAME_DEBUG
4437         Если (bSubObjectNameDebug)
4439           Вызывает StoreSubObjectName(SubObjName, SubObjectInfo)
4442       Обновляет bWroteSomethingImportant операцией |= с WriteSubObjectInBunch(SubObjectToReplicate, Bunch, RepFlags)
4445   Ветка препроцессора — #if UE_NET_SUBOBJECTLIST_WEAKPTR
4446     Операция — else { InvalidSubObjects.Add(Index); }
4453 Ветка препроцессора — #if UE_NET_SUBOBJECTLIST_WEAKPTR
4454   Вызывает const_cast<FSubObjectRegistry&>(SubObjectList).CleanRegistryIndexes(InvalidSubObjects)
4457 Возвращает bWroteSomethingImportant
```

<a id="sym-1324538"></a>

## UActorChannel::ValidateReplicatedSubObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4460 · function

```
bool UActorChannel::ValidateReplicatedSubObjects()
```

AST · строки 4460–4498

```
4462 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
4463   Объявляет — bool bErrorDetected = false;
4464   Объявляет — const bool bLogAllErrors = UE::Net::CVarLogAllSubObjectComparisonErrors.GetValueOnAnyThread() != 0;
4466   Цикл — for (int32 i=DataChannelInternal::LegacySubObjectsCollected.Num()-1; i >= 0; i--)
4468     Объявляет — const DataChannelInternal::FSubObjectReplicatedInfo& Info = DataChannelInternal::LegacySubObjectsCollected[i];
4470     Объявляет — const bool bWasFound = DataChannelInternal::ReplicatedSubObjectsTracker.RemoveSingleSwap(Info, EAllowShrinking::No) != 0;
4472     Вызывает ensureMsgf(bWasFound, TEXT("%s was not replicated by the subobject list in %s. Only by the legacy ReplicateSubObjects method."), *Info.Describe(Actor), *Connection->GetDriver()->NetDriverName.ToString())
4474     Вызывает UE_CLOGF(!bWasFound && bLogAllErrors, LogNetSubObject, Warning, "%ls was not replicated by the subobject list.", *Info.Describe(Actor))
4476     Обновляет bErrorDetected операцией |= с !bWasFound
4480   Цикл — for (int32 i=DataChannelInternal::ReplicatedSubObjectsTracker.Num()-1; i >= 0; i--)
4482     Объявляет — const DataChannelInternal::FSubObjectReplicatedInfo& Info = DataChannelInternal::ReplicatedSubObjectsTracker[i];
4484     Вызывает ensureMsgf(false, TEXT("%s was replicated only in the registered subobject list in %s. Not in the legacy path."), *Info.Describe(Actor), *Connection->GetDriver()->NetDriverName.ToString())
4486     Вызывает UE_CLOGF(bLogAllErrors, LogNet, Warning, "%ls was replicated only in the registered subobject list. Not in the legacy path.", *Info.Describe(Actor))
4489   Обновляет bErrorDetected операцией |= с DataChannelInternal::ReplicatedSubObjectsTracker.Num() != 0
4491   Вызывает DataChannelInternal::LegacySubObjectsCollected.Reset()
4492   Вызывает DataChannelInternal::ReplicatedSubObjectsTracker.Reset()
4494   Возвращает bErrorDetected
4495   Ветка препроцессора — #else
4496     Возвращает false
```

<a id="sym-1324539"></a>

## UActorChannel::Describe

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4500 · function

```
FString UActorChannel::Describe()
```

AST · строки 4500–4510

```
4502 Если (!Actor)
4504   Возвращает FString::Printf(TEXT("Actor: None %s"), *UChannel::Describe())
4506 Иначе
4508   Возвращает FString::Printf(TEXT("[UActorChannel] Actor: %s, Role: %i, RemoteRole: %i %s"), *Actor->GetFullName(), ( int32 )Actor->GetLocalRole(), ( int32 )Actor->GetRemoteRole(), *UChannel::Describe())
```

<a id="sym-1324540"></a>

## UActorChannel::AddReferencedObjects

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4513 · function

```
void UActorChannel::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 4513–4517

```
4515 Объявляет — UActorChannel* This = CastChecked<UActorChannel>(InThis);
4516 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1324541"></a>

## UActorChannel::Serialize

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4519 · function

```
void UActorChannel::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 4519–4575

```
4521 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "UActorChannel::Serialize")
4523 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("UActorChannel::Super", Super::Serialize(Ar))
4525 Если (Ar.IsCountingMemory())
4527   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ReplicationMap", ReplicationMap.CountBytes(Ar); // ObjectReplicators are going to be counted by UNetDriver::Serialize AllOwnedReplicators. )
4533   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueudBunches", QueuedBunches.CountBytes(Ar)
4535   Перебор — for (const FInBunch* Bunch : QueuedBunches)
4537     Если (Bunch)
4539       Вызывает Bunch->CountMemory(Ar)
4542   Фрагмент с неоднозначным синтаксисом — )
4542   Операция — ;
4544   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingGuidResolves", PendingGuidResolves.CountBytes(Ar))
4545   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("CreateSubObjects", GetCreatedSubObjects().CountBytes(Ar))
4546   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedMustBeMappedGuidsInLastBunch", QueuedMustBeMappedGuidsInLastBunch.CountBytes(Ar))
4548   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedExportBunches", QueuedExportBunches.CountBytes(Ar)
4550   Перебор — for (const FOutBunch* Bunch : QueuedExportBunches)
4552     Если (Bunch)
4554       Вызывает Bunch->CountMemory(Ar)
4557   Фрагмент с неоднозначным синтаксисом — )
4557   Операция — ;
4559   Ветка препроцессора — #if NET_ENABLE_SUBOBJECT_REPKEYS
4560     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("SubobjectRepKeyMap", SubobjectRepKeyMap.CountBytes(Ar))
4562     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("SubobjectNakMap", SubobjectNakMap.CountBytes(Ar)
4564     Перебор — for (const auto& NakMapPair : SubobjectNakMap)
4566       Вызывает NakMapPair.Value.ObjKeys.CountBytes(Ar)
4568     Фрагмент с неоднозначным синтаксисом — )
4568     Операция — ;
4570     Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingObjKeys", PendingObjKeys.CountBytes(Ar))
4573   Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("QueuedBunchObjectReferences", QueuedBunchObjectReferences.CountBytes(Ar))
```

<a id="sym-1324542"></a>

## UActorChannel::PrepareForRemoteFunction

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4577 · function

```
void UActorChannel::PrepareForRemoteFunction(UObject * TargetObj)
```

AST · строки 4577–4585

```
4581 Если (Connection && Connection->Driver && Connection->Driver->IsServer())
4583   Вызывает FindOrCreateReplicator(TargetObj)
```

<a id="sym-1324543"></a>

## UActorChannel::IsActorReadyForReplication

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4587 · function

```
bool UActorChannel::IsActorReadyForReplication() const
```

AST · строки 4587–4590

```
4589 Возвращает (Actor ? (Actor->HasActorBegunPlay() || Actor->IsActorBeginningPlay()) : false)
```

<a id="sym-1324544"></a>

## UActorChannel::QueueRemoteFunctionBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4592 · function

```
void UActorChannel::QueueRemoteFunctionBunch(UObject * CallTarget,UFunction * Func,FOutBunch & Bunch)
```

AST · строки 4592–4595

```
4594 Вызывает FindOrCreateReplicator(CallTarget).Get().QueueRemoteFunctionBunch( Func, Bunch )
```

<a id="sym-1324545"></a>

## UActorChannel::BecomeDormant

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4597 · function

```
void UActorChannel::BecomeDormant()
```

AST · строки 4597–4604

```
4599 Вызывает UE_LOGF(LogNetDormancy, Verbose, "BecomeDormant: %ls", *Describe() )
4600 Записывает в bPendingDormancy значение false
4601 Записывает в bIsInDormancyHysteresis значение false
4602 Записывает в Dormant значение true
4603 Вызывает Close(EChannelCloseReason::Dormancy)
```

<a id="sym-1324546"></a>

## UActorChannel::ReadyForDormancy

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4606 · function

```
bool UActorChannel::ReadyForDormancy(bool suppressLogs)
```

AST · строки 4606–4632

```
4610 Если (!bIsInDormancyHysteresis)
4612   Цикл — for (auto MapIt = ReplicationMap.CreateIterator(); MapIt; ++MapIt)
4614     Если (!MapIt.Value()->ReadyForDormancy(suppressLogs))
4616       Возвращает false
4621 Если (DormancyHysteresis > 0 && Connection && Connection->Driver)
4623   Записывает в bIsInDormancyHysteresis значение true
4624   Объявляет — const double TimePassed = Connection->Driver->GetElapsedTime() - LastUpdateTime;
4625   Если (TimePassed < DormancyHysteresis)
4627     Возвращает false
4631 Возвращает true
```

<a id="sym-1324547"></a>

## UActorChannel::StartBecomingDormant

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4634 · function

```
void UActorChannel::StartBecomingDormant()
```

AST · строки 4634–4650

```
4636 Если (bPendingDormancy || Dormant)
4638   Завершает вызов без значения
4641 Вызывает UE_LOGF(LogNetDormancy, Verbose, "StartBecomingDormant: %ls", *Describe() )
4643 Цикл — for (auto MapIt = ReplicationMap.CreateIterator(); MapIt; ++MapIt)
4645   Вызывает MapIt.Value()->StartBecomingDormant()
4647 Записывает в bPendingDormancy значение true
4648 Записывает в bIsInDormancyHysteresis значение false
4649 Вызывает Connection->StartTickingChannel(this)
```

<a id="sym-1324548"></a>

## UActorChannel::WriteContentBlockHeader

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4652 · function

```
void UActorChannel::WriteContentBlockHeader(UObject * Obj,FNetBitWriter & Bunch,const bool bHasRepLayout)
```

AST · строки 4652–4719

```
4654 Объявляет — const int NumStartingBits = Bunch.GetNumBits();
4656 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4657   Если (GDoReplicationContextString > 0)
4659     Вызывает Connection->PackageMap->SetDebugContextString( FString::Printf(TEXT("Content Header for object: %s (Class: %s)"), *Obj->GetPathName(), *Obj->GetClass()->GetPathName() ) )
4663 Вызывает Bunch.WriteBit( bHasRepLayout ? 1 : 0 )
4666 Объявляет — const bool IsActor = Obj == Actor;
4668 Вызывает Bunch.WriteBit( IsActor ? 1 : 0 )
4670 Если ( IsActor )
4672   Вызывает NETWORK_PROFILER( GNetworkProfiler.TrackBeginContentBlock( Obj, Bunch.GetNumBits() - NumStartingBits, Connection ) )
4673   Завершает вызов без значения
4676 Вызывает check(Obj)
4677 Операция — Bunch << Obj
4678 Вызывает NET_CHECKSUM(Bunch)
4680 Если ( Connection->Driver->IsServer() )
4683   Если ( Obj->IsNameStableForNetworking() )
4685     Вызывает Bunch.WriteBit( 1 )
4687   Иначе
4690     Вызывает Bunch.WriteBit( 0 )
4693     Вызывает Bunch.WriteBit( 0 )
4695     Объявляет — UClass *ObjClass = Obj->GetClass();
4696     Операция — Bunch << ObjClass
4698     Объявляет — UObject* ObjOuter = Obj->GetOuter();
4701     Объявляет — const bool bActorIsOuter = (ObjOuter == Actor) || (!ObjOuter->IsSupportedForNetworking());
4703     Вызывает Bunch.WriteBit(bActorIsOuter ? 1 : 0)
4704     Если (!bActorIsOuter)
4706       Операция — Bunch << ObjOuter
4711 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
4712   Если (GDoReplicationContextString > 0)
4714     Вызывает Connection->PackageMap->ClearDebugContextString()
4718 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackBeginContentBlock(Obj, Bunch.GetNumBits() - NumStartingBits, Connection))
```

<a id="sym-1324549"></a>

## UActorChannel::WriteContentBlockForSubObjectDelete

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4721 · function

```
void UActorChannel::WriteContentBlockForSubObjectDelete(FOutBunch & Bunch,FNetworkGUID & GuidToDelete)
```

Передаёт управление WriteContentBlockForSubObjectDelete с аргументами Bunch, GuidToDelete, ESubObjectDeleteFlag::Destroyed. Сам вызов записан как отдельная инструкция.

AST · строки 4721–4724

```
4723 Вызывает WriteContentBlockForSubObjectDelete(Bunch, GuidToDelete, ESubObjectDeleteFlag::Destroyed)
```

<a id="sym-1324550"></a>

## UActorChannel::WriteContentBlockForSubObjectDelete

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4726 · function

```
void UActorChannel::WriteContentBlockForSubObjectDelete(FOutBunch & Bunch,FNetworkGUID & GuidToDelete,ESubObjectDeleteFlag Flag)
```

AST · строки 4726–4758

```
4728 Вызывает check( Connection->Driver->IsServer() )
4730 Объявляет — const int NumStartingBits = Bunch.GetNumBits();
4733 Вызывает Bunch.WriteBit( 0 )
4736 Вызывает Bunch.WriteBit( 0 )
4738 Вызывает check( GuidToDelete.IsValid() )
4741 Операция — Bunch << GuidToDelete
4742 Вызывает NET_CHECKSUM(Bunch)
4743 Вызывает NET_CHECKSUM(Bunch)
4746 Вызывает Bunch.WriteBit( 0 )
4749 Вызывает Bunch.WriteBit( 1 )
4751 Объявляет — uint8 DeleteFlag = static_cast<uint8>(Flag);
4752 Операция — Bunch << DeleteFlag
4754 Вызывает NET_CHECKSUM(Bunch)
4757 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackBeginContentBlock(nullptr, Bunch.GetNumBits() - NumStartingBits, Connection))
```

<a id="sym-1324551"></a>

## UActorChannel::WriteContentBlockPayload

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4760 · function

```
int32 UActorChannel::WriteContentBlockPayload(UObject * Obj,FNetBitWriter & Bunch,const bool bHasRepLayout,FNetBitWriter & Payload)
```

AST · строки 4760–4783

```
4762 Объявляет — const int32 StartHeaderBits = Bunch.GetNumBits();
4766 Вызывает UE_NET_TRACE_SCOPE(ContentBlockHeader, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
4768 Вызывает WriteContentBlockHeader( Obj, Bunch, bHasRepLayout )
4770 Объявляет — uint32 NumPayloadBits = Payload.GetNumBits();
4772 Вызывает Bunch.SerializeIntPacked( NumPayloadBits )
4775 Объявляет — const int32 HeaderNumBits = Bunch.GetNumBits() - StartHeaderBits;
4778 Вызывает UE_NET_TRACE_EVENTS(GetTraceCollector(Bunch), GetTraceCollector(Payload), Bunch)
4780 Вызывает Bunch.SerializeBits( Payload.GetData(), Payload.GetNumBits() )
4782 Возвращает HeaderNumBits
```

<a id="sym-1324552"></a>

## UActorChannel::ReadContentBlockHeader

Source/Runtime/Engine/Private/DataChannel.cpp, строка 4785 · function

```
UObject * UActorChannel::ReadContentBlockHeader(FInBunch & Bunch,bool & bObjectDeleted,bool & bOutHasRepLayout)
```

AST · строки 4785–5110

```
4787 Вызывает CA_ASSUME(Connection != nullptr)
4789 Объявляет — const bool IsServer = Connection->Driver->IsServer();
4790 Записывает в bObjectDeleted значение false
4792 Записывает в bOutHasRepLayout значение Bunch.ReadBit() != 0 ? true : false
4794 Если (Bunch.IsError())
4796   Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after bOutHasRepLayout. Actor: %ls", *Actor->GetName())
4798   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderRepLayoutFail)
4800   Возвращает nullptr
4803 Объявляет — const bool bIsActor = Bunch.ReadBit() != 0 ? true : false;
4805 Если (Bunch.IsError())
4807   Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after reading actor bit. Actor: %ls", *Actor->GetName())
4809   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderIsActorFail)
4811   Возвращает nullptr
4814 Если (bIsActor)
4817   Возвращает Actor
4825 Объявляет — FNetworkGUID NetGUID;
4826 Объявляет — UObject* SubObj = nullptr;
4829 Вызывает Connection->PackageMap->SerializeObject(Bunch, UObject::StaticClass(), SubObj, &NetGUID)
4831 Вызывает NET_CHECKSUM_OR_END(Bunch)
4833 Если (Bunch.IsError())
4835   Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after SerializeObject. SubObj: %ls, Actor: %ls", SubObj ? *SubObj->GetName() : TEXT("Null"), *Actor->GetName())
4837   Вызывает Bunch.SetError()
4838   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderObjFail)
4840   Возвращает nullptr
4843 Если (Bunch.AtEnd())
4845   Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.AtEnd() == true after SerializeObject. SubObj: %ls, Actor: %ls", SubObj ? *SubObj->GetName() : TEXT("Null"), *Actor->GetName())
4847   Вызывает Bunch.SetError()
4848   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderPrematureEnd)
4850   Возвращает nullptr
4854 Если (SubObj)
4857   Если (Cast< AActor >(SubObj) != nullptr)
4859     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Sub-object not allowed to be actor type. SubObj: %ls, Actor: %ls", *SubObj->GetName(), *Actor->GetName())
4861     Вызывает Bunch.SetError()
4862     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderSubObjectActor)
4864     Возвращает nullptr
4868   Объявляет — UActorComponent* Component = Cast<UActorComponent>(SubObj);
4869   Если (Component && !SubObj->IsIn(Actor))
4871     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Actor component not in parent actor. SubObj: %ls, Actor: %ls", *SubObj->GetFullName(), *Actor->GetFullName())
4873     Если (IsServer)
4875       Вызывает Bunch.SetError()
4876       Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderBadParent)
4878       Возвращает nullptr
4883 Если (IsServer)
4886   Если (!SubObj)
4888     Вызывает UE_LOGF(LogNetTraffic, Error, "ReadContentBlockHeader: Client attempted to create sub-object. Actor: %ls", *Actor->GetName())
4890     Вызывает Bunch.SetError()
4891     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderInvalidCreate)
4893     Возвращает nullptr
4896   Возвращает SubObj
4899 Объявляет — const bool bStablyNamed = Bunch.ReadBit() != 0 ? true : false;
4901 Если (Bunch.IsError())
4903   Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after reading stably named bit. Actor: %ls", *Actor->GetName())
4905   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderStablyNamedFail)
4907   Возвращает nullptr
4910 Если (bStablyNamed)
4913   Если (!SubObj)
4916     Если (!Connection->IsInternalAck())
4918       Вызывает UE_LOGF(LogNetTraffic, Log, "ReadContentBlockHeader: Stably named sub-object not found. Its level may have streamed out. Component: %ls, Actor: %ls", *Connection->Driver->GetNetGuidCache()->FullNetGUIDPath(NetGUID), *Actor->GetName())
4921     Возвращает nullptr
4924   Возвращает SubObj
4927 Объявляет — bool bDeleteSubObject = false;
4928 Объявляет — bool bSerializeClass = true;
4929 Объявляет — ESubObjectDeleteFlag DeleteFlag = ESubObjectDeleteFlag::Destroyed;
4931 Если (Bunch.EngineNetVer() >= FEngineNetworkCustomVersion::SubObjectDestroyFlag)
4933   Объявляет — const bool bIsDestroyMessage = Bunch.ReadBit() != 0 ? true : false;
4935   Если (bIsDestroyMessage)
4937     Записывает в bDeleteSubObject значение true
4938     Записывает в bSerializeClass значение false
4940     Объявляет — uint8 ReceivedDestroyFlag;
4941     Операция — Bunch << ReceivedDestroyFlag
4942     Записывает в DeleteFlag значение static_cast<ESubObjectDeleteFlag>(ReceivedDestroyFlag)
4944     Вызывает NET_CHECKSUM(Bunch)
4947 Иначе
4949   Записывает в bSerializeClass значение true
4953 Объявляет — UObject* SubObjClassObj = nullptr;
4954 Если (bSerializeClass)
4958   Объявляет — FNetworkGUID ClassNetGUID;
4959   Вызывает Connection->PackageMap->SerializeObject(Bunch, UObject::StaticClass(), SubObjClassObj, &ClassNetGUID)
4962   Записывает в bDeleteSubObject значение !ClassNetGUID.IsValid()
4966 Если (bDeleteSubObject)
4968   Если (SubObj)
4971     Вызывает MoveMappedObjectToUnmapped(SubObj)
4974     Вызывает GetCreatedSubObjects().Remove(SubObj)
4976     Если (Connection != nullptr && Connection->Driver != nullptr)
4978       Вызывает Connection->Driver->NotifySubObjectDestroyed(SubObj)
4981     Вызывает UE_LOGF(LogNetSubObject, Verbose, "NetSubObject: Client received request to %ls %ls::%ls (0x%p) NetGuid %ls", ToString(DeleteFlag), *Actor->GetName(), *GetNameSafe(SubObj), SubObj, *NetGUID.ToString())
4983     Если (DeleteFlag != ESubObjectDeleteFlag::TearOff)
4985       Вызывает Actor->OnSubobjectDestroyFromReplication(SubObj)
4987       Вызывает SubObj->PreDestroyFromReplication()
4988       Вызывает SubObj->MarkAsGarbage()
4992   Записывает в bObjectDeleted значение true
4993   Возвращает nullptr
4996 Объявляет — UClass* SubObjClass = Cast< UClass >(SubObjClassObj);
4998 Если (!SubObjClass)
5000   Вызывает UE_LOGF(LogNetTraffic, Warning, "UActorChannel::ReadContentBlockHeader: Unable to read sub-object class. Actor: %ls", *Actor->GetName())
5003   Если (!SubObj)
5006     Если (!Connection->IsInternalAck())
5008       Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Unable to read sub-object class (SubObj == NULL). Actor: %ls", *Actor->GetName())
5010       Вызывает Bunch.SetError()
5011       Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderNoSubObjectClass)
5012       Возвращает nullptr
5016 Иначе
5018   Если (SubObjClass == UObject::StaticClass())
5020     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: SubObjClass == UObject::StaticClass(). Actor: %ls", *Actor->GetName())
5022     Вызывает Bunch.SetError()
5023     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderUObjectSubObject)
5025     Возвращает nullptr
5028   Если (SubObjClass->IsChildOf(AActor::StaticClass()))
5030     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Sub-object cannot be actor class. Actor: %ls", *Actor->GetName())
5032     Вызывает Bunch.SetError()
5033     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderAActorSubObject)
5035     Возвращает nullptr
5039 Объявляет — UObject* ObjOuter = Actor;
5040 Если (Bunch.EngineNetVer() >= FEngineNetworkCustomVersion::SubObjectOuterChain)
5042   Объявляет — const bool bActorIsOuter = Bunch.ReadBit() != 0;
5044   Если (Bunch.IsError())
5046     Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after reading actor is outer bit. Actor: %ls", *Actor->GetName())
5047     Возвращает nullptr
5050   Если (!bActorIsOuter)
5053     Операция — Bunch << ObjOuter
5055     Если (Bunch.IsError())
5057       Вызывает UE_LOGF(LogNetTraffic, Error, "UActorChannel::ReadContentBlockHeader: Bunch.IsError() == true after serializing the subobject's outer. Actor: %ls", *Actor->GetName())
5058       Возвращает nullptr
5061     Если (ObjOuter == nullptr && SubObj == nullptr)
5065       Вызывает UE_LOGF(LogNetTraffic, Log, "UActorChannel::ReadContentBlockHeader: Unable to serialize subobject's outer, using owning actor as outer instead. Class: %ls, Actor: %ls", *GetNameSafe(SubObjClass), *GetNameSafe(Actor))
5067       Записывает в ObjOuter значение Actor
5073 Если ((SubObjClass == nullptr) && (SubObj == nullptr) && Connection->IsInternalAck())
5075   Возвращает nullptr
5078 Если (!SubObj)
5080   Вызывает check( !IsServer )
5083   Вызывает UE_LOGF( LogNetTraffic, Log, "UActorChannel::ReadContentBlockHeader: Instantiating sub-object. Class: %ls, Actor: %ls, Outer: %ls", *GetNameSafe(SubObjClass), *Actor->GetName(), *ObjOuter->GetName() )
5085   Записывает в SubObj значение NewObject< UObject >(ObjOuter, SubObjClass)
5088   Вызывает checkf(SubObj != nullptr, TEXT("UActorChannel::ReadContentBlockHeader: Subobject is NULL after instantiating. Class: %s, Actor %s"), *GetNameSafe(SubObjClass), *Actor->GetName())
5089   Вызывает checkf(SubObj->IsIn(ObjOuter), TEXT("UActorChannel::ReadContentBlockHeader: Subobject is not in Outer. SubObject: %s, Actor: %s, Outer: %s"), *SubObj->GetName(), *Actor->GetName(), *ObjOuter->GetName())
5090   Вызывает checkf(Cast< AActor >(SubObj) == nullptr, TEXT("UActorChannel::ReadContentBlockHeader: Subobject is an Actor. SubObject: %s, Actor: %s"), *SubObj->GetName(), *Actor->GetName())
5093   Вызывает Connection->Driver->GetNetGuidCache()->RegisterNetGUID_Client(NetGUID, SubObj)
5096   Вызывает Actor->OnSubobjectCreatedFromReplication( SubObj )
5099   Вызывает GetCreatedSubObjects().Add( SubObj )
5102   Если (ensureMsgf(NetGUID.IsValid(), TEXT("Channel tried to add an invalid GUID to the import list: %s"), *Describe()))
5104     Вызывает LLM_SCOPE_BYTAG(GuidCache)
5105     Вызывает Connection->Driver->GetNetGuidCache()->ImportedNetGuids.Add( NetGUID )
5109 Возвращает SubObj
```

<a id="sym-1324553"></a>

## UActorChannel::ReadContentBlockPayload

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5112 · function

```
UObject * UActorChannel::ReadContentBlockPayload(FInBunch & Bunch,FNetBitReader & OutPayload,bool & bOutHasRepLayout)
```

AST · строки 5112–5152

```
5114 Объявляет — const int32 StartHeaderBits = Bunch.GetPosBits();
5115 Объявляет — bool bObjectDeleted = false;
5116 Объявляет — UObject* RepObj = ReadContentBlockHeader( Bunch, bObjectDeleted, bOutHasRepLayout );
5118 Если ( Bunch.IsError() )
5120   Вызывает UE_LOGF( LogNet, Error, "UActorChannel::ReadContentBlockPayload: ReadContentBlockHeader FAILED. Bunch.IsError() == TRUE. Closing connection. RepObj: %ls, Channel: %i", RepObj ? *RepObj->GetFullName() : TEXT( "NULL" ), ChIndex )
5122   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockHeaderFail)
5124   Возвращает nullptr
5127 Если ( bObjectDeleted )
5129   Вызывает OutPayload.SetData( Bunch, 0 )
5132   Возвращает nullptr
5135 Объявляет — uint32 NumPayloadBits = 0;
5136 Вызывает Bunch.SerializeIntPacked( NumPayloadBits )
5138 Вызывает UE_NET_TRACE(ContentBlockHeader, Connection->GetInTraceCollector(), StartHeaderBits, Bunch.GetPosBits(), ENetTraceVerbosity::Trace)
5140 Если ( Bunch.IsError() )
5142   Вызывает UE_LOGF( LogNet, Error, "UActorChannel::ReceivedBunch: Read NumPayloadBits FAILED. Bunch.IsError() == TRUE. Closing connection. RepObj: %ls, Channel: %i", RepObj ? *RepObj->GetFullName() : TEXT( "NULL" ), ChIndex )
5144   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::ContentBlockPayloadBitsFail)
5146   Возвращает nullptr
5149 Вызывает OutPayload.SetData( Bunch, NumPayloadBits )
5151 Возвращает RepObj
```

<a id="sym-1324554"></a>

## UActorChannel::WriteFieldHeaderAndPayload

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5154 · function

```
int32 UActorChannel::WriteFieldHeaderAndPayload(FNetBitWriter & Bunch,const FClassNetCache * ClassCache,const FFieldNetCache * FieldCache,FNetFieldExportGroup * NetFieldExportGroup,FNetBitWriter & Payload,bool bIgnoreInternalAck)
```

AST · строки 5154–5197

```
5156 Объявляет — const int32 NumOriginalBits = Bunch.GetNumBits();
5158 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(FieldCache->Field.GetFName(), Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
5160 Вызывает NET_CHECKSUM( Bunch )
5162 Если ( Connection->IsInternalAck() && !bIgnoreInternalAck )
5164   Вызывает check( NetFieldExportGroup != nullptr )
5166   Объявляет — const int32 NetFieldExportHandle = NetFieldExportGroup->FindNetFieldExportHandleByChecksum( FieldCache->FieldChecksum );
5168   Вызывает check( NetFieldExportHandle >= 0 )
5170   Вызывает CastChecked<UPackageMapClient>(Connection->PackageMap)->TrackNetFieldExport( NetFieldExportGroup, NetFieldExportHandle )
5172   Вызывает check( NetFieldExportHandle < NetFieldExportGroup->NetFieldExports.Num() )
5174   Вызывает Bunch.WriteIntWrapped( NetFieldExportHandle, FMath::Max( NetFieldExportGroup->NetFieldExports.Num(), 2 ) )
5176 Иначе
5178   Объявляет — const int32 MaxFieldNetIndex = ClassCache->GetMaxIndex() + 1;
5180   Вызывает check( FieldCache->FieldNetIndex < MaxFieldNetIndex )
5182   Вызывает Bunch.WriteIntWrapped( FieldCache->FieldNetIndex, MaxFieldNetIndex )
5185 Объявляет — uint32 NumPayloadBits = Payload.GetNumBits();
5187 Вызывает Bunch.SerializeIntPacked( NumPayloadBits )
5189 Вызывает UE_NET_TRACE(FieldHeader, GetTraceCollector(Bunch), NumOriginalBits, Bunch.GetNumBits(), ENetTraceVerbosity::Trace)
5192 Вызывает UE_NET_TRACE_EVENTS(GetTraceCollector(Bunch), GetTraceCollector(Payload), Bunch)
5194 Вызывает Bunch.SerializeBits( Payload.GetData(), NumPayloadBits )
5196 Возвращает Bunch.GetNumBits() - NumOriginalBits
```

<a id="sym-1324555"></a>

## UActorChannel::ReadFieldHeaderAndPayload

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5199 · function

```
bool UActorChannel::ReadFieldHeaderAndPayload(UObject * Object,const FClassNetCache * ClassCache,FNetFieldExportGroup * NetFieldExportGroup,FNetBitReader & Bunch,const FFieldNetCache ** OutField,FNetBitReader & OutPayload) const
```

AST · строки 5199–5313

```
5201 Записывает в *OutField значение nullptr
5203 Если ( Bunch.GetBitsLeft() == 0 )
5205   Возвращает false
5208 Объявляет — const int64 HeaderBitPos = Bunch.GetPosBits();
5210 Вызывает NET_CHECKSUM( Bunch )
5212 Если ( Connection->IsInternalAck() )
5214   Если ( NetFieldExportGroup == nullptr )
5216     Вызывает UE_LOGF( LogNet, Warning, "ReadFieldHeaderAndPayload: NetFieldExportGroup was null. Object: %ls", *Object->GetFullName() )
5217     Вызывает Bunch.SetError()
5218     Возвращает false
5221   Объявляет — const int32 NetFieldExportHandle = Bunch.ReadInt( FMath::Max( NetFieldExportGroup->NetFieldExports.Num(), 2 ) );
5223   Если ( Bunch.IsError() )
5225     Вызывает UE_LOGF( LogNet, Error, "ReadFieldHeaderAndPayload: Error reading NetFieldExportHandle. Object: %ls", *Object->GetFullName() )
5226     Возвращает false
5229   Если ( !ensure( NetFieldExportHandle < NetFieldExportGroup->NetFieldExports.Num() ) )
5231     Вызывает UE_LOGF( LogRep, Error, "ReadFieldHeaderAndPayload: NetFieldExportHandle too large. Object: %ls, NetFieldExportHandle: %i", *Object->GetFullName(), NetFieldExportHandle )
5232     Вызывает Bunch.SetError()
5233     Возвращает false
5236   Объявляет — const FNetFieldExport& NetFieldExport = NetFieldExportGroup->NetFieldExports[NetFieldExportHandle];
5238   Если ( !ensure( NetFieldExport.CompatibleChecksum != 0 ) )
5240     Вызывает UE_LOGF( LogNet, Error, "ReadFieldHeaderAndPayload: NetFieldExport.CompatibleChecksum was 0. Object: %ls, Property: %ls, NetFieldExportHandle: %i", *Object->GetFullName(), *NetFieldExport.ExportName.ToString(), NetFieldExportHandle )
5241     Вызывает Bunch.SetError()
5242     Возвращает false
5245   Записывает в *OutField значение ClassCache->GetFromChecksum( NetFieldExport.CompatibleChecksum )
5247   Если ( *OutField == NULL )
5249     Если ( !NetFieldExport.bIncompatible )
5251       Вызывает UE_LOGF( LogNet, Warning, "ReadFieldHeaderAndPayload: GetFromChecksum failed (NetBackwardsCompatibility). Object: %ls, Property: %ls", *Object->GetFullName(), *NetFieldExport.ExportName.ToString() )
5252       Записывает в NetFieldExport.bIncompatible значение true
5256 Иначе
5258   Объявляет — const int32 RepIndex = Bunch.ReadInt( ClassCache->GetMaxIndex() + 1 );
5260   Если ( Bunch.IsError() )
5262     Вызывает UE_LOGF( LogRep, Error, "ReadFieldHeaderAndPayload: Error reading RepIndex. Object: %ls", *Object->GetFullName() )
5264     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::FieldHeaderRepIndex)
5266     Возвращает false
5269   Если ( RepIndex > ClassCache->GetMaxIndex() )
5271     Вызывает UE_LOGF( LogRep, Error, "ReadFieldHeaderAndPayload: RepIndex too large. Object: %ls", *Object->GetFullName() )
5273     Вызывает Bunch.SetError()
5274     Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::FieldHeaderBadRepIndex)
5276     Возвращает false
5279   Записывает в *OutField значение ClassCache->GetFromIndex( RepIndex )
5281   Если ( *OutField == NULL )
5283     Вызывает UE_LOGF( LogNet, Warning, "ReadFieldHeaderAndPayload: GetFromIndex failed. Object: %ls", *Object->GetFullName() )
5287 Объявляет — uint32 NumPayloadBits = 0;
5288 Вызывает Bunch.SerializeIntPacked( NumPayloadBits )
5290 Вызывает UE_NET_TRACE(FieldHeader, Connection->GetInTraceCollector(), HeaderBitPos, Bunch.GetPosBits(), ENetTraceVerbosity::Trace)
5292 Если ( Bunch.IsError() )
5294   Вызывает UE_LOGF( LogNet, Error, "ReadFieldHeaderAndPayload: Error reading numbits. Object: %ls, OutField: %ls", *Object->GetFullName(), ( *OutField && (*OutField)->Field ) ? *(*OutField)->Field.GetName() : TEXT( "NULL" ) )
5296   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::FieldHeaderPayloadBitsFail)
5298   Возвращает false
5301 Вызывает OutPayload.SetData( Bunch, NumPayloadBits )
5303 Если ( Bunch.IsError() )
5305   Вызывает UE_LOGF( LogNet, Error, "ReadFieldHeaderAndPayload: Error reading payload. Object: %ls, OutField: %ls", *Object->GetFullName(), ( *OutField && (*OutField)->Field ) ? *(*OutField)->Field.GetName() : TEXT( "NULL" ) )
5307   Вызывает AddToChainResultPtr(Bunch.ExtendedError, ENetCloseResult::FieldPayloadFail)
5309   Возвращает false
5312 Возвращает true
```

<a id="sym-1324556"></a>

## UActorChannel::GetOrCreateNetFieldExportGroupForClassNetCache

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5315 · function

```
FNetFieldExportGroup * UActorChannel::GetOrCreateNetFieldExportGroupForClassNetCache(const UObject * Object)
```

AST · строки 5315–5372

```
5317 Если ( !Connection->IsInternalAck() )
5319   Возвращает nullptr
5322 Вызывает check( Object )
5324 Объявляет — UClass* ObjectClass = Object->GetClass();
5326 Вызывает checkf( ObjectClass, TEXT( "ObjectClass is null. ObjectName: %s" ), *GetNameSafe( Object ) )
5327 Вызывает checkf( ObjectClass->IsValidLowLevelFast(), TEXT( "ObjectClass is invalid. ObjectName: %s" ), *GetNameSafe( Object ) )
5329 Объявляет — UPackageMapClient* PackageMapClient = ( ( UPackageMapClient* )Connection->PackageMap );
5331 Объявляет — FString NetFieldExportGroupName = ObjectClass->GetPathName();
5332 Вызывает GEngine->NetworkRemapPath(Connection, NetFieldExportGroupName, false)
5333 Обновляет NetFieldExportGroupName операцией += с ClassNetCacheSuffix
5335 Объявляет — TSharedPtr< FNetFieldExportGroup > NetFieldExportGroup = PackageMapClient->GetNetFieldExportGroup( NetFieldExportGroupName );
5337 Если ( !NetFieldExportGroup.IsValid() )
5339   Объявляет — const FClassNetCache* ClassCache = Connection->Driver->NetCache->GetClassNetCache( ObjectClass );
5341   Записывает в NetFieldExportGroup значение TSharedPtr< FNetFieldExportGroup >( new FNetFieldExportGroup() )
5343   Записывает в NetFieldExportGroup->PathName значение NetFieldExportGroupName
5345   Объявляет — int32 CurrentHandle = 0;
5347   Цикл — for ( const FClassNetCache* C = ClassCache; C; C = C->GetSuper() )
5349     Объявляет — const TArray< FFieldNetCache >& Fields = C->GetFields();
5351     Перебор — for (const FFieldNetCache& NetField : Fields)
5353       Объявляет — const FFieldVariant& Field = NetField.Field;
5354       Объявляет — FProperty* Property = CastField< FProperty >( Field.ToField() );
5356       Объявляет — const bool bIsCustomDeltaProperty = Property && IsCustomDeltaProperty( Property );
5357       Объявляет — const bool bIsFunction = Cast< UFunction >( Field.ToUObject() ) != nullptr;
5359       Если ( !bIsCustomDeltaProperty && !bIsFunction )
5361         Переходит к следующей итерации — continue;
5364       Вызывает NetFieldExportGroup->NetFieldExports.Emplace( CurrentHandle++, NetField.FieldChecksum, Field.GetFName() )
5368   Вызывает PackageMapClient->AddNetFieldExportGroup( NetFieldExportGroupName, NetFieldExportGroup )
5371 Возвращает NetFieldExportGroup.Get()
```

<a id="sym-1324557"></a>

## UActorChannel::GetNetFieldExportGroupForClassNetCache

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5374 · function

```
FNetFieldExportGroup * UActorChannel::GetNetFieldExportGroupForClassNetCache(UClass * ObjectClass)
```

AST · строки 5374–5399

```
5376 Если (!Connection->IsInternalAck())
5378   Возвращает nullptr
5381 Объявляет — FString NetFieldExportGroupName;
5383 Если (Connection->GetNetworkCustomVersion(FEngineNetworkCustomVersion::Guid) < FEngineNetworkCustomVersion::ClassNetCacheFullName)
5385   Записывает в NetFieldExportGroupName значение ObjectClass->GetName() + ClassNetCacheSuffix
5387 Иначе
5389   Записывает в NetFieldExportGroupName значение ObjectClass->GetPathName()
5390   Вызывает GEngine->NetworkRemapPath(Connection, NetFieldExportGroupName, true)
5391   Обновляет NetFieldExportGroupName операцией += с ClassNetCacheSuffix
5394 Объявляет — UPackageMapClient* PackageMapClient = CastChecked<UPackageMapClient>(Connection->PackageMap);
5396 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = PackageMapClient->GetNetFieldExportGroup(NetFieldExportGroupName);
5398 Возвращает NetFieldExportGroup.Get()
```

<a id="sym-1324558"></a>

## UActorChannel::GetActorReplicationData

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5401 · function

```
FObjectReplicator & UActorChannel::GetActorReplicationData()
```

Границы Ctags · строки 5401–5405

```
5404 Возвращает *ActorReplicator
```

<a id="sym-1324559"></a>

## UActorChannel::FindReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5407 · function

```
TSharedRef<FObjectReplicator> * UActorChannel::FindReplicator(UObject * Obj)
```

AST с фрагментами · строки 5407–5412

```
5409 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FindReplicator(Obj, nullptr);
5411 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1324560"></a>

## UActorChannel::FindReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5414 · function

```
TSharedRef<FObjectReplicator> * UActorChannel::FindReplicator(UObject * Obj,bool * bOutFoundInvalid)
```

AST · строки 5414–5439

```
5416 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(Stat_ActorChanFindOrCreateRep, GUseDetailedScopeCounters)
5419 Объявляет — TSharedRef<FObjectReplicator>* ReplicatorRefPtr = ReplicationMap.Find( Obj );
5420 Если (ReplicatorRefPtr)
5422   Если (!ReplicatorRefPtr->Get().GetWeakObjectPtr().IsValid())
5424     Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
5425       Вызывает Connection->Driver->GetNetworkObjectList().RemoveSubObjectChannelReference(Actor, ReplicatorRefPtr->Get().GetWeakObjectPtr(), this)
5428     Записывает в ReplicatorRefPtr значение nullptr
5429     Вызывает ReplicationMap.Remove(Obj)
5431     Если (bOutFoundInvalid)
5433       Записывает в *bOutFoundInvalid значение true
5438 Возвращает ReplicatorRefPtr
```

<a id="sym-1324561"></a>

## UActorChannel::CreateReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5441 · function

```
TSharedRef<FObjectReplicator> & UActorChannel::CreateReplicator(UObject * Obj)
```

Границы Ctags с фрагментами · строки 5441–5447

```
5443 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We always want to reuse the dormant replicator if it was stored in the connection previously. return CreateReplicator(Obj, true);
5446 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1324562"></a>

## UActorChannel::CreateReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5449 · function

```
TSharedRef<FObjectReplicator> & UActorChannel::CreateReplicator(UObject * Obj,bool bCheckDormantReplicators)
```

Границы Ctags · строки 5449–5510

```
5451 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(Stat_ActorChanFindOrCreateRep, GUseDetailedScopeCounters)
5454 Объявляет — TSharedPtr<FObjectReplicator> NewReplicator;
5455 Если (bCheckDormantReplicators)
5457   Записывает в NewReplicator значение Connection->FindAndRemoveDormantReplicator(Actor, Obj)
5459   Ветка препроцессора — #if DO_REPLICATED_OBJECT_CHANNELREF_CHECKS
5460     Если (NewReplicator.IsValid())
5463       Если (Obj != Actor)
5465         Если (UNetDriver* NetDriver = Connection->GetDriver())
5467           Вызывает NetDriver->GetNetworkObjectList().SwapReferenceForDormancy(Actor, Obj, Connection, this)
5474 Иначе
5477   Вызывает Connection->RemoveDormantReplicator(Actor, Obj)
5481 Если (NewReplicator.IsValid())
5483   Вызывает UE_LOGF(LogNetTraffic, Log, "CreateReplicator - Found existing replicator for (0x%p) %ls - Replicator (0x%p)", Obj , *Obj->GetName(), NewReplicator.Get())
5485 Иначе
5488   Записывает в NewReplicator значение Connection->CreateReplicatorForNewActorChannel(Obj)
5490   Вызывает UE_LOGF(LogNetTraffic, Log, "CreateReplicator - creating new replicator for (0x%p) %ls - Replicator (0x%p)", Obj, *Obj->GetName(), NewReplicator.Get())
5492   Ветка препроцессора — #if UE_REPLICATED_OBJECT_REFCOUNTING
5494     Если (Obj != Actor)
5496       Если (UNetDriver* NetDriver = Connection->GetDriver())
5498         Вызывает NetDriver->GetNetworkObjectList().AddSubObjectChannelReference(Actor, Obj, this)
5505 Объявляет — TSharedRef<FObjectReplicator>& NewRef = ReplicationMap.Add(Obj, NewReplicator.ToSharedRef());
5508 Вызывает NewRef->StartReplicating(this)
5509 Возвращает NewRef
```

<a id="sym-1324563"></a>

## UActorChannel::FindOrCreateReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5512 · function

```
TSharedRef<FObjectReplicator> & UActorChannel::FindOrCreateReplicator(UObject * Obj,bool * bOutCreated)
```

Границы Ctags · строки 5512–5529

```
5514 Объявляет — TSharedRef<FObjectReplicator>* ReplicatorRefPtr = FindReplicator(Obj);
5518 Если (bOutCreated != nullptr)
5520   Записывает в *bOutCreated значение (ReplicatorRefPtr == nullptr)
5523 Если (!ReplicatorRefPtr)
5525   Записывает в ReplicatorRefPtr значение &CreateReplicator(Obj)
5528 Возвращает *ReplicatorRefPtr
```

<a id="sym-1324564"></a>

## UActorChannel::ObjectHasReplicator

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5531 · function

```
bool UActorChannel::ObjectHasReplicator(const TWeakObjectPtr<UObject> & Obj) const
```

AST · строки 5531–5535

```
5533 Объявляет — const TSharedRef<FObjectReplicator>* ReplicatorRefPtr = ReplicationMap.Find(Obj.Get());
5534 Возвращает ReplicatorRefPtr != nullptr && Obj == ReplicatorRefPtr->Get().GetWeakObjectPtr()
```

<a id="sym-1324565"></a>

## UActorChannel::KeyNeedsToReplicate

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5538 · function

```
bool UActorChannel::KeyNeedsToReplicate(int32 ObjID,int32 RepKey)
```

AST · строки 5538–5555

```
5540 Если (bPendingDormancy)
5543   Возвращает true
5546 Объявляет — int32 &MapKey = SubobjectRepKeyMap.FindOrAdd(ObjID);
5547 Если (MapKey == RepKey)
5549   Возвращает false
5552 Записывает в MapKey значение RepKey
5553 Вызывает PendingObjKeys.Add(ObjID)
5554 Возвращает true
```

<a id="sym-1324566"></a>

## UActorChannel::AddedToChannelPool

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5558 · function

```
void UActorChannel::AddedToChannelPool()
```

AST · строки 5558–5595

```
5560 Вызывает Super::AddedToChannelPool()
5562 Вызывает check(!ActorReplicator)
5563 Вызывает check(ReplicationMap.Num() == 0)
5564 Вызывает check(QueuedBunches.Num() == 0)
5565 Вызывает check(PendingGuidResolves.Num() == 0)
5566 Вызывает check(QueuedBunchObjectReferences.Num() == 0)
5567 Вызывает check(QueuedMustBeMappedGuidsInLastBunch.Num() == 0)
5568 Вызывает check(QueuedExportBunches.Num() == 0)
5570 Вызывает ReleaseReferences(false)
5572 Записывает в ActorNetGUID значение FNetworkGUID()
5573 Записывает в CustomTimeDilation значение 0
5574 Записывает в RelevantTime значение 0
5575 Записывает в LastUpdateTime значение 0
5576 Записывает в SpawnAcked значение false
5577 Записывает в bForceCompareProperties значение false
5578 Записывает в bIsReplicatingActor значение false
5579 Записывает в bActorIsPendingKill значение false
5580 Записывает в bSkipRoleSwap значение false
5581 Записывает в bClearRecentActorRefs значение true
5582 Записывает в ChannelSubObjectDirtyCount значение 0
5583 Записывает в QueuedBunchStartTime значение 0
5584 Записывает в bSuppressQueuedBunchWarningsDueToHitches значение false
5585 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5586   Записывает в bBlockChannelFailure значение false
5588 Записывает в QueuedCloseReason значение EChannelCloseReason::Destroyed
5590 Ветка препроцессора — #if NET_ENABLE_SUBOBJECT_REPKEYS
5591   Вызывает SubobjectRepKeyMap.Empty()
5592   Вызывает SubobjectNakMap.Empty()
5593   Вызывает PendingObjKeys.Empty()
```

<a id="sym-1324567"></a>

## UActorChannel::WriteSubObjectInBunch

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5597 · function

```
bool UActorChannel::WriteSubObjectInBunch(UObject * Obj,FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 5597–5680

```
5600 Объявляет — TWeakObjectPtr<UObject> WeakObjectPtr = Obj;
5601 Если (!IsValid(Obj) || !WeakObjectPtr.IsValid())
5603   Возвращает false
5606 Вызывает check(DataChannelInternal::bTestingLegacyMethodForComparison == false)
5608 Вызывает SCOPE_CYCLE_UOBJECT(ActorChannelRepSubObj, Obj)
5610 Ветка препроцессора — #if SUBOBJECT_TRANSITION_VALIDATION
5611   Если (DataChannelInternal::bTrackReplicatedSubObjects)
5613     Вызывает DataChannelInternal::ReplicatedSubObjectsTracker.Emplace(DataChannelInternal::FSubObjectReplicatedInfo(Obj))
5617 Если (RepFlags.bUseCustomSubobjectReplication)
5619   Возвращает ReplicateSubobjectCustom(Obj, Bunch, RepFlags)
5622 Объявляет — TSharedRef<FObjectReplicator>* FoundReplicator = FindReplicator(Obj);
5623 Объявляет — const bool bFoundReplicator = (FoundReplicator != nullptr);
5626 Объявляет — const bool bNewToReplay = (Connection->ResendAllDataState == EResendAllDataState::SinceOpen) || ((Connection->ResendAllDataState == EResendAllDataState::SinceCheckpoint) && (!bFoundReplicator || (*FoundReplicator)->IsDirtyForReplay()));
5629 Объявляет — const bool bCanSkipUpdate = bFoundReplicator && !bNewToReplay && (*FoundReplicator)->CanSkipUpdate(RepFlags);
5631 Если (!UE::Net::bPushModelValidateSkipUpdate && bCanSkipUpdate)
5633   Возвращает false
5636 Объявляет — TWeakObjectPtr<UObject> WeakObj(Obj);
5642 Если ( !Connection->Driver->GetNetGuidCache()->SupportsObject( Obj, &WeakObj ) )
5644   Вызывает Connection->Driver->GetNetGuidCache()->AssignNewNetGUID_Server( Obj )
5647 Объявляет — FReplicationFlags ObjRepFlags = RepFlags;
5648 Объявляет — TSharedRef<FObjectReplicator>& ObjectReplicator = !bFoundReplicator ? CreateReplicator(Obj) : *FoundReplicator;
5650 Объявляет — const bool bIsNewSubObject = (ObjectReplicator->bSentSubObjectCreation == false) || bNewToReplay;
5652 Если (bIsNewSubObject)
5659   Записывает в Bunch.bReliable значение true
5660   Записывает в ObjectReplicator->bSentSubObjectCreation значение true
5662   Если (UE::Net::bEnableNetInitialSubObjects)
5664     Записывает в ObjRepFlags.bNetInitial значение true
5667 Вызывает UE_NET_TRACE_OBJECT_SCOPE(ObjectReplicator->ObjectNetGUID, Bunch, GetTraceCollector(Bunch), ENetTraceVerbosity::Trace)
5668 Объявляет — bool bWroteSomething = ObjectReplicator.Get().ReplicateProperties(Bunch, ObjRepFlags);
5669 Если (bIsNewSubObject && !bWroteSomething)
5672   Объявляет — FNetBitWriter EmptyPayload;
5673   Вызывает WriteContentBlockPayload( Obj, Bunch, false, EmptyPayload )
5674   Записывает в bWroteSomething значение true
5677 Вызывает ensureMsgf(!UE::Net::bPushModelValidateSkipUpdate || !bCanSkipUpdate || !bWroteSomething, TEXT("Subobject wrote data but we thought it was skippable: %s Actor: %s"), *GetFullNameSafe(Obj), *GetFullNameSafe(Actor))
5679 Возвращает bWroteSomething
```

<a id="sym-1324568"></a>

## UActorChannel::ToString

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5682 · function

```
const TCHAR * UActorChannel::ToString(UActorChannel::ESubObjectDeleteFlag DeleteFlag)
```

AST · строки 5682–5691

```
5684 Выбор ветви — switch (DeleteFlag)
5686   Ветка UActorChannel::ESubObjectDeleteFlag::Destroyed
5686     Возвращает TEXT("Destroyed")
5687   Ветка UActorChannel::ESubObjectDeleteFlag::TearOff
5687     Возвращает TEXT("TearOff")
5688   Ветка UActorChannel::ESubObjectDeleteFlag::ForceDelete
5688     Возвращает TEXT("ForceDelete")
5690 Возвращает TEXT("Missing")
```

<a id="sym-1324569"></a>

## DebugNetGUIDs

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5695 · function

```
void DebugNetGUIDs(UWorld * InWorld)
```

AST · строки 5695–5710

```
5697 Объявляет — UNetDriver *NetDriver = InWorld->NetDriver;
5698 Если (!NetDriver)
5700   Завершает вызов без значения
5703 Объявляет — UNetConnection * Connection = (NetDriver->ServerConnection ? ToRawPtr(NetDriver->ServerConnection) : (NetDriver->ClientConnections.Num() > 0 ? ToRawPtr(NetDriver->ClientConnections[0]) : NULL));
5704 Если (!Connection)
5706   Завершает вызов без значения
5709 Вызывает Connection->PackageMap->LogDebugInfo(*GLog)
```

<a id="sym-1324570"></a>

## ListOpenActorChannels

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5720 · function

```
void ListOpenActorChannels(UWorld * InWorld)
```

AST с фрагментами · строки 5720–5767

```
5722 Объявляет — UNetDriver *NetDriver = InWorld->NetDriver;
5723 Если (!NetDriver)
5725   Завершает вызов без значения
5728 Объявляет — UNetConnection * Connection = (NetDriver->ServerConnection ? ToRawPtr(NetDriver->ServerConnection) : (NetDriver->ClientConnections.Num() > 0 ? ToRawPtr(NetDriver->ClientConnections[0]) : NULL));
5729 Если (!Connection)
5731   Завершает вызов без значения
5734 Объявляет — TMap<UClass*, int32> ClassMap;
5736 Цикл — for (auto It = Connection->ActorChannelConstIterator(); It; ++It)
5738   Объявляет — UActorChannel* Chan = It.Value();
5739   Объявляет — UClass *ThisClass = Chan->Actor->GetClass();
5740   Цикл с условием — while( Cast<UBlueprintGeneratedClass>(ThisClass))
5742     Записывает в ThisClass значение ThisClass->GetSuperClass()
5745   Вызывает UE_LOGF(LogNet, Warning, "Chan[%d] %ls ", Chan->ChIndex, *Chan->Actor->GetFullName() )
5747   Объявляет — int32 &cnt = ClassMap.FindOrAdd(ThisClass);
5748   Операция — cnt++
5752 Операция — struct FCompareActorClassCount { FORCEINLINE bool operator()( int32 A, int32 B ) const { return A < B; } }
5759 Вызывает ClassMap.ValueSort( FCompareActorClassCount() )
5761 Вызывает UE_LOGF(LogNet, Warning, "-----------------------------" )
5763 Цикл — for (auto It = ClassMap.CreateIterator(); It; ++It)
5765   Вызывает UE_LOGF(LogNet, Warning, "%4d - %ls", It.Value(), *It.Key()->GetName() )
```

<a id="sym-1324571"></a>

## ListOpenActorChannels::FCompareActorClassCount::operator ()

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5754 · function

```
bool ListOpenActorChannels::FCompareActorClassCount::operator ()(int32 A,int32 B) const
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 5754–5757

```
5756 Возвращает A < B
```

<a id="sym-1324572"></a>

## DeleteDormantActor

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5777 · function

```
void DeleteDormantActor(UWorld * InWorld)
```

AST · строки 5777–5814

```
5779 Объявляет — UNetDriver *NetDriver = InWorld->NetDriver;
5780 Если (!NetDriver)
5782   Завершает вызов без значения
5785 Объявляет — UNetConnection * Connection = (NetDriver->ServerConnection ? ToRawPtr(NetDriver->ServerConnection) : (NetDriver->ClientConnections.Num() > 0 ? ToRawPtr(NetDriver->ClientConnections[0]) : NULL));
5786 Если (!Connection)
5788   Завершает вызов без значения
5791 Цикл — for (auto It = Connection->Driver->GetNetworkObjectList().GetAllObjects().CreateConstIterator(); It; ++It)
5793   Объявляет — FNetworkObjectInfo* ActorInfo = ( *It ).Get();
5795   Если ( !ActorInfo->DormantConnections.Num() )
5797     Переходит к следующей итерации — continue;
5800   Объявляет — AActor* ThisActor = ActorInfo->Actor;
5802   Вызывает UE_LOGF(LogNet, Warning, "Deleting actor %ls", *ThisActor->GetName())
5804   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
5805     Объявляет — FBox Box = ThisActor->GetComponentsBoundingBox();
5807     Вызывает DrawDebugBox( InWorld, Box.GetCenter(), Box.GetExtent(), FQuat::Identity, FColor::Red, true, 30 )
5810   Вызывает ThisActor->Destroy()
5812   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324573"></a>

## FindNetGUID

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5824 · function

```
void FindNetGUID(const TArray<FString> & Args,UWorld * InWorld)
```

AST · строки 5824–5875

```
5826 Цикл — for (FThreadSafeObjectIterator ObjIt(UNetDriver::StaticClass()); ObjIt; ++ObjIt)
5828   Объявляет — UNetDriver * Driver = Cast< UNetDriver >( *ObjIt );
5830   Если ( Driver->HasAnyFlags( RF_ClassDefaultObject | RF_ArchetypeObject ) )
5832     Переходит к следующей итерации — continue;
5835   Если (!FNetGUIDCache::IsHistoryEnabled())
5837     Вызывает UE_LOGF(LogNet, Warning, "FindNetGUID - GuidCacheHistory is not enabled")
5838     Завершает вызов без значения
5841   Если (Args.Num() <= 0)
5844     Цикл — for (auto It = Driver->GetNetGuidCache()->History.CreateIterator(); It; ++It)
5846       Объявляет — FString Str = It.Value();
5847       Объявляет — FNetworkGUID NetGUID = It.Key();
5848       Вызывает UE_LOGF(LogNet, Warning, "<%ls> - %ls", *NetGUID.ToString(), *Str)
5851   Иначе
5853     Объявляет — uint64 GUIDValue=0;
5854     Вызывает TTypeFromString<uint64>::FromString(GUIDValue, *Args[0])
5856     Объявляет — uint64 NetIndex = GUIDValue >> 1;
5857     Объявляет — bool bStatic = GUIDValue & 1;
5860     Объявляет — FNetworkGUID NetGUID = FNetworkGUID::CreateFromIndex(NetIndex, bStatic);
5863     Объявляет — FString Str = Driver->GetNetGuidCache()->History.FindRef(NetGUID);
5865     Если (!Str.IsEmpty())
5867       Вызывает UE_LOGF(LogNet, Warning, "Found: %ls", *Str)
5869     Иначе
5871       Вызывает UE_LOGF(LogNet, Warning, "No matches" )
```

<a id="sym-1324574"></a>

## TestObjectRefSerialize

Source/Runtime/Engine/Private/DataChannel.cpp, строка 5887 · function

```
void TestObjectRefSerialize(const TArray<FString> & Args,UWorld * InWorld)
```

AST · строки 5887–5924

```
5889 Если (!InWorld || Args.Num() <= 0)
5890   Завершает вызов без значения
5892 Объявляет — UObject* Object = StaticFindObject( UObject::StaticClass(), NULL, *Args[0], EFindObjectFlags::None );
5893 Если (!Object)
5895   Записывает в Object значение StaticLoadObject( UObject::StaticClass(), NULL, *Args[0], NULL, LOAD_NoWarn )
5898 Если (!Object)
5900   Вызывает UE_LOGF(LogNet, Warning, "Couldn't find object: %ls", *Args[0])
5901   Завершает вызов без значения
5904 Вызывает UE_LOGF(LogNet, Warning, "Repping reference to: %ls", *Object->GetName())
5906 Объявляет — UNetDriver *NetDriver = InWorld->GetNetDriver();
5908 Цикл — for (int32 i=0; i < NetDriver->ClientConnections.Num(); ++i)
5910   Если ( NetDriver->ClientConnections[i] && NetDriver->ClientConnections[i]->PackageMap )
5912     Объявляет — FBitWriter TempOut( 1024 * 10, true);
5913     Вызывает NetDriver->ClientConnections[i]->PackageMap->SerializeObject(TempOut, UObject::StaticClass(), Object, NULL)
```

<a id="sym-1324575"></a>

## FDataDrivenConsoleVariable::~FDataDrivenConsoleVariable

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 10 · function

```
FDataDrivenConsoleVariable::~FDataDrivenConsoleVariable()
```

AST · строки 10–16

```
12 Если (!Name.IsEmpty())
14   Вызывает UnRegister()
```

<a id="sym-1324576"></a>

## FDataDrivenConsoleVariable::Register

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 18 · function

```
void FDataDrivenConsoleVariable::Register()
```

AST · строки 18–44

```
20 Если (!Name.IsEmpty() && !bIsRegistered)
22   Объявляет — IConsoleVariable* CVarToAdd = IConsoleManager::Get().FindConsoleVariable(*Name);
23   Если (CVarToAdd == nullptr)
25     Если (Type == FDataDrivenCVarType::CVarInt)
27       Записывает в CVarToAdd значение IConsoleManager::Get().RegisterConsoleVariable(*Name, DefaultValueInt, *ToolTip, ECVF_Default | ECVF_Scalability)
29     Иначе
29       Если (Type == FDataDrivenCVarType::CVarBool)
31         Записывает в CVarToAdd значение IConsoleManager::Get().RegisterConsoleVariable(*Name, DefaultValueBool, *ToolTip, ECVF_Default | ECVF_Scalability)
33       Иначе
35         Записывает в CVarToAdd значение IConsoleManager::Get().RegisterConsoleVariable(*Name, DefaultValueFloat, *ToolTip, ECVF_Default | ECVF_Scalability)
38   Вызывает CVarToAdd->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(UDataDrivenConsoleVariableSettings::OnDataDrivenChange))
39   Записывает в ShadowName значение Name
40   Записывает в ShadowToolTip значение ToolTip
41   Записывает в ShadowType значение Type
42   Записывает в bIsRegistered значение true
```

<a id="sym-1324577"></a>

## FDataDrivenConsoleVariable::UnRegister

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 46 · function

```
void FDataDrivenConsoleVariable::UnRegister(bool bUseShadowName)
```

AST · строки 46–61

```
48 Объявляет — const FString& NameToUnregister = bUseShadowName ? ShadowName : Name;
49 Если (!NameToUnregister.IsEmpty() && bIsRegistered)
51   Объявляет — IConsoleVariable* CVarToRemove = IConsoleManager::Get().FindConsoleVariable(*NameToUnregister);
52   Если (CVarToRemove)
54     Объявляет — FConsoleVariableDelegate NullCallback;
55     Вызывает CVarToRemove->SetOnChangedCallback(NullCallback)
56     Вызывает IConsoleManager::Get().UnregisterConsoleObject(CVarToRemove, false)
59   Записывает в bIsRegistered значение false
```

<a id="sym-1324578"></a>

## FDataDrivenConsoleVariable::Refresh

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 64 · function

```
void FDataDrivenConsoleVariable::Refresh()
```

AST · строки 64–100

```
66 Если (ShadowName != Name)
69   Если (!ShadowName.IsEmpty())
71     Вызывает UnRegister(true)
73   Записывает в ShadowName значение Name
75 Иначе
75   Если (ShadowToolTip != ToolTip)
77     Вызывает UnRegister(true)
78     Записывает в ShadowToolTip значение ToolTip
80   Иначе
80     Если (ShadowType != Type)
82       Вызывает UnRegister(true)
83       Записывает в ShadowType значение Type
87 Вызывает Register()
90 Объявляет — IConsoleVariable* CVarToRefresh = IConsoleManager::Get().FindConsoleVariable(*Name);
91 Если (CVarToRefresh)
93   Выбор ветви — switch (Type)
95     Ветка FDataDrivenCVarType::CVarBool
95       Вызывает CVarToRefresh->Set(DefaultValueBool, ECVF_SetByConstructor)
95       Выходит из ближайшего цикла или switch — break;
96     Ветка FDataDrivenCVarType::CVarInt
96       Вызывает CVarToRefresh->Set(DefaultValueInt, ECVF_SetByConstructor)
96       Выходит из ближайшего цикла или switch — break;
97     Ветка FDataDrivenCVarType::CVarFloat
97       Вызывает CVarToRefresh->Set(DefaultValueFloat, ECVF_SetByConstructor)
97       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324579"></a>

## UDataDrivenConsoleVariableSettings::PostInitProperties

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 103 · function

```
void UDataDrivenConsoleVariableSettings::PostInitProperties()
```

AST · строки 103–119

```
105 Вызывает Super::PostInitProperties()
107 Если (GetDefault<UDataDrivenConsoleVariableSettings>() != this)
111   Завершает вызов без значения
115 Перебор — for (FDataDrivenConsoleVariable& CVar : CVarsArray)
117   Вызывает CVar.Register()
```

<a id="sym-1324580"></a>

## UDataDrivenConsoleVariableSettings::PostReloadConfig

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 121 · function

```
void UDataDrivenConsoleVariableSettings::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 121–133

```
123 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
129 Перебор — for (FDataDrivenConsoleVariable& CVar : CVarsArray)
131   Вызывает CVar.Register()
```

<a id="sym-1324581"></a>

## UDataDrivenConsoleVariableSettings::OnDataDrivenChange

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 135 · function

```
void UDataDrivenConsoleVariableSettings::OnDataDrivenChange(IConsoleVariable * CVar)
```

AST · строки 135–146

```
137 Если (GEngine != nullptr)
139   Объявляет — UDataDrivenCVarEngineSubsystem* Subsystem = GEngine->GetEngineSubsystem<UDataDrivenCVarEngineSubsystem>();
140   Если (Subsystem)
142     Объявляет — const IConsoleManager& ConsoleManager = IConsoleManager::Get();
143     Вызывает Subsystem->OnDataDrivenCVarDelegate.Broadcast(ConsoleManager.FindConsoleObjectName(CVar))
```

<a id="sym-1324582"></a>

## UDataDrivenConsoleVariableSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 149 · function

```
void UDataDrivenConsoleVariableSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 149–157

```
151 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
153 Перебор — for (FDataDrivenConsoleVariable& CVar : CVarsArray)
155   Вызывает CVar.Refresh()
```

<a id="sym-1324583"></a>

## UDataDrivenConsoleVariableSettings::GetCategoryName

Source/Runtime/Engine/Private/DataDrivenCVars/DataDrivenCVars.cpp, строка 160 · function

```
FName UDataDrivenConsoleVariableSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Engine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FName("Engine")
```

<a id="sym-1324584"></a>

## FNetSerializeCB::FNetSerializeCB

Source/Runtime/Engine/Private/DataReplication.cpp, строка 115 · function

```
FNetSerializeCB::FNetSerializeCB()
```

AST · строки 115–119

```
115 Инициализирует — : Driver(nullptr)
118 Вызывает check(0)
```

<a id="sym-1324585"></a>

## FNetSerializeCB::FNetSerializeCB

Source/Runtime/Engine/Private/DataReplication.cpp, строка 121 · function

```
FNetSerializeCB::FNetSerializeCB(UNetDriver * InNetDriver)
```

AST · строки 121–124

```
121 Инициализирует — : Driver(InNetDriver)
123 Пустое тело функции.
```

<a id="sym-1324586"></a>

## FNetSerializeCB::SetChangelistMgr

Source/Runtime/Engine/Private/DataReplication.cpp, строка 126 · function

```
void FNetSerializeCB::SetChangelistMgr(TSharedPtr<FReplicationChangelistMgr> InChangelistMgr)
```

Выполняет присваивание ChangelistMgr из InChangelistMgr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в ChangelistMgr значение InChangelistMgr
```

<a id="sym-1324587"></a>

## FNetSerializeCB::UpdateCachedRepLayout

Source/Runtime/Engine/Private/DataReplication.cpp, строка 133 · function

```
void FNetSerializeCB::UpdateCachedRepLayout()
```

AST · строки 133–146

```
135 Если (!CachedRequestState.RepLayout.IsValid())
137   Если (CachedRequestState.bWasRequestFromClass)
139     Записывает в CachedRequestState.RepLayout значение Driver->GetObjectClassRepLayout(CachedRequestState.ObjectClass)
141   Иначе
143     Записывает в CachedRequestState.RepLayout значение Driver->GetStructRepLayout(CachedRequestState.Struct)
```

<a id="sym-1324588"></a>

## FNetSerializeCB::UpdateCachedState

Source/Runtime/Engine/Private/DataReplication.cpp, строка 148 · function

```
void FNetSerializeCB::UpdateCachedState(UClass * ObjectClass,UStruct * Struct)
```

AST · строки 148–157

```
150 Если (CachedRequestState.ObjectClass != ObjectClass)
152   Записывает в CachedRequestState.ObjectClass значение ObjectClass
153   Записывает в CachedRequestState.Struct значение CastChecked<UScriptStruct>(Struct)
154   Записывает в CachedRequestState.bWasRequestFromClass значение true
155   Вызывает CachedRequestState.RepLayout.Reset()
```

<a id="sym-1324589"></a>

## FNetSerializeCB::UpdateCachedState

Source/Runtime/Engine/Private/DataReplication.cpp, строка 159 · function

```
void FNetSerializeCB::UpdateCachedState(UStruct * Struct)
```

AST · строки 159–168

```
161 Если (CachedRequestState.Struct != Struct || CachedRequestState.ObjectClass != nullptr)
163   Записывает в CachedRequestState.ObjectClass значение nullptr
164   Записывает в CachedRequestState.Struct значение CastChecked<UScriptStruct>(Struct)
165   Записывает в CachedRequestState.bWasRequestFromClass значение false
166   Вызывает CachedRequestState.RepLayout.Reset()
```

<a id="sym-1324590"></a>

## FNetSerializeCB::NetSerializeStruct

Source/Runtime/Engine/Private/DataReplication.cpp, строка 172 · function

```
void FNetSerializeCB::NetSerializeStruct(FNetDeltaSerializeInfo & Params)
```

AST · строки 172–217

```
174 Вызывает UpdateCachedState(Params.Struct)
175 Объявляет — FBitArchive& Ar = Params.Reader ? static_cast<FBitArchive&>(*Params.Reader) : static_cast<FBitArchive&>(*Params.Writer);
176 Записывает в Params.bOutHasMoreUnmapped значение false
178 Если (EnumHasAnyFlags(CachedRequestState.Struct->StructFlags, STRUCT_NetSerializeNative))
180   Объявляет — UScriptStruct::ICppStructOps* CppStructOps = CachedRequestState.Struct->GetCppStructOps();
181   Вызывает check(CppStructOps)
182   Объявляет — bool bSuccess = true;
184   Если (!CppStructOps->NetSerialize(Ar, Params.Map, bSuccess, Params.Data))
186     Записывает в Params.bOutHasMoreUnmapped значение true
189   Если (!bSuccess)
191     Вызывает UE_LOGF(LogRep, Warning, "NetSerializeStruct: Native NetSerialize %ls failed.", *Params.Struct->GetFullName())
194 Иначе
196   Вызывает UpdateCachedRepLayout()
197   Объявляет — UPackageMapClient* PackageMapClient = ((UPackageMapClient*)Params.Map);
199   Если (PackageMapClient && PackageMapClient->GetConnection()->IsInternalAck())
201     Если (Ar.IsSaving())
203       Объявляет — TArray< uint16 > Changed;
204       Вызывает CachedRequestState.RepLayout->SendProperties_BackwardsCompatible(nullptr, nullptr, (uint8*)Params.Data, PackageMapClient->GetConnection(), static_cast<FNetBitWriter&>(Ar), Changed)
206     Иначе
208       Объявляет — bool bHasGuidsChanged = false;
209       Вызывает CachedRequestState.RepLayout->ReceiveProperties_BackwardsCompatible(PackageMapClient->GetConnection(), nullptr, Params.Data, static_cast<FNetBitReader&>(Ar), Params.bOutHasMoreUnmapped, false, bHasGuidsChanged, Params.Object)
212   Иначе
214     Вызывает CachedRequestState.RepLayout->SerializePropertiesForStruct(Params.Struct, Ar, Params.Map, Params.Data, Params.bOutHasMoreUnmapped, Params.Object)
```

<a id="sym-1324591"></a>

## FNetSerializeCB::NetDeltaSerializeForFastArray

Source/Runtime/Engine/Private/DataReplication.cpp, строка 219 · function

```
bool FNetSerializeCB::NetDeltaSerializeForFastArray(FFastArrayDeltaSerializeParams & Params)
```

AST · строки 219–232

```
221 Вызывает UpdateCachedState(Params.DeltaSerializeInfo.Object->GetClass(), Params.DeltaSerializeInfo.Struct)
222 Вызывает UpdateCachedRepLayout()
224 Объявляет — const ERepLayoutResult Result = CachedRequestState.RepLayout->DeltaSerializeFastArrayProperty(Params, ChangelistMgr.Get());
226 Если (ERepLayoutResult::FatalError == Result && Params.DeltaSerializeInfo.Connection)
228   Вызывает Params.DeltaSerializeInfo.Connection->SetPendingCloseDueToReplicationFailure()
231 Возвращает ERepLayoutResult::Success == Result
```

<a id="sym-1324592"></a>

## FNetSerializeCB::GatherGuidReferencesForFastArray

Source/Runtime/Engine/Private/DataReplication.cpp, строка 234 · function

```
void FNetSerializeCB::GatherGuidReferencesForFastArray(FFastArrayDeltaSerializeParams & Params)
```

AST · строки 234–239

```
236 Вызывает UpdateCachedState(Params.DeltaSerializeInfo.Object->GetClass(), Params.DeltaSerializeInfo.Struct)
237 Вызывает UpdateCachedRepLayout()
238 Вызывает CachedRequestState.RepLayout->GatherGuidReferencesForFastArray(Params)
```

<a id="sym-1324593"></a>

## FNetSerializeCB::MoveGuidToUnmappedForFastArray

Source/Runtime/Engine/Private/DataReplication.cpp, строка 241 · function

```
bool FNetSerializeCB::MoveGuidToUnmappedForFastArray(FFastArrayDeltaSerializeParams & Params)
```

AST · строки 241–246

```
243 Вызывает UpdateCachedState(Params.DeltaSerializeInfo.Object->GetClass(), Params.DeltaSerializeInfo.Struct)
244 Вызывает UpdateCachedRepLayout()
245 Возвращает CachedRequestState.RepLayout->MoveMappedObjectToUnmappedForFastArray(Params)
```

<a id="sym-1324594"></a>

## FNetSerializeCB::UpdateUnmappedGuidsForFastArray

Source/Runtime/Engine/Private/DataReplication.cpp, строка 248 · function

```
void FNetSerializeCB::UpdateUnmappedGuidsForFastArray(FFastArrayDeltaSerializeParams & Params)
```

AST · строки 248–253

```
250 Вызывает UpdateCachedState(Params.DeltaSerializeInfo.Object->GetClass(), Params.DeltaSerializeInfo.Struct)
251 Вызывает UpdateCachedRepLayout()
252 Вызывает CachedRequestState.RepLayout->UpdateUnmappedGuidsForFastArray(Params)
```

<a id="sym-1324595"></a>

## FNetSerializeCB::SendCustomDeltaProperty

Source/Runtime/Engine/Private/DataReplication.cpp, строка 257 · function

```
bool FNetSerializeCB::SendCustomDeltaProperty(const FRepLayout & RepLayout,FNetDeltaSerializeInfo & Params,uint16 CustomDeltaIndex)
```

Возвращает результат RepLayout.SendCustomDeltaProperty с аргументами Params, CustomDeltaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–263

```
262 Возвращает RepLayout.SendCustomDeltaProperty(Params, CustomDeltaIndex)
```

<a id="sym-1324596"></a>

## FNetSerializeCB::ReceiveCustomDeltaProperty

Source/Runtime/Engine/Private/DataReplication.cpp, строка 265 · function

```
bool FNetSerializeCB::ReceiveCustomDeltaProperty(const FRepLayout & RepLayout,FReceivingRepState * ReceivingRepState,FNetDeltaSerializeInfo & Params,FStructProperty * ReplicatedProp)
```

Возвращает результат RepLayout.ReceiveCustomDeltaProperty с аргументами ReceivingRepState, Params, ReplicatedProp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–272

```
271 Возвращает RepLayout.ReceiveCustomDeltaProperty(ReceivingRepState, Params, ReplicatedProp)
```

<a id="sym-1324597"></a>

## FNetSerializeCB::PreSendCustomDeltaProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 274 · function

```
void FNetSerializeCB::PreSendCustomDeltaProperties(const FRepLayout & RepLayout,UObject * Object,UNetConnection * Connection,FReplicationChangelistMgr & ChangelistMgr,TArray<TSharedPtr<INetDeltaBaseState>> & CustomDeltaStates)
```

Передаёт управление RepLayout.PreSendCustomDeltaProperties с аргументами Object, Connection, ChangelistMgr, Connection->Driver->ReplicationFrame, CustomDeltaStates. Сам вызов записан как отдельная инструкция.

AST · строки 274–282

```
281 Вызывает RepLayout.PreSendCustomDeltaProperties(Object, Connection, ChangelistMgr, Connection->Driver->ReplicationFrame, CustomDeltaStates)
```

<a id="sym-1324598"></a>

## FNetSerializeCB::PostSendCustomDeltaProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 284 · function

```
void FNetSerializeCB::PostSendCustomDeltaProperties(const FRepLayout & RepLayout,UObject * Object,UNetConnection * Connection,FReplicationChangelistMgr & ChangelistMgr,TArray<TSharedPtr<INetDeltaBaseState>> & CustomDeltaStates)
```

Передаёт управление RepLayout.PostSendCustomDeltaProperties с аргументами Object, Connection, ChangelistMgr, CustomDeltaStates. Сам вызов записан как отдельная инструкция.

AST · строки 284–292

```
291 Вызывает RepLayout.PostSendCustomDeltaProperties(Object, Connection, ChangelistMgr, CustomDeltaStates)
```

<a id="sym-1324599"></a>

## FNetSerializeCB::GetNumLifetimeCustomDeltaProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 294 · function

```
uint16 FNetSerializeCB::GetNumLifetimeCustomDeltaProperties(const FRepLayout & RepLayout)
```

Возвращает результат RepLayout.GetNumLifetimeCustomDeltaProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает RepLayout.GetNumLifetimeCustomDeltaProperties()
```

<a id="sym-1324600"></a>

## FNetSerializeCB::GetLifetimeCustomDeltaPropertyRepIndex

Source/Runtime/Engine/Private/DataReplication.cpp, строка 299 · function

```
uint16 FNetSerializeCB::GetLifetimeCustomDeltaPropertyRepIndex(const FRepLayout & RepLayout,const uint16 CustomDeltaPropertyIndex)
```

Возвращает результат RepLayout.GetLifetimeCustomDeltaPropertyRepIndex с аргументами CustomDeltaPropertyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает RepLayout.GetLifetimeCustomDeltaPropertyRepIndex(CustomDeltaPropertyIndex)
```

<a id="sym-1324601"></a>

## FNetSerializeCB::GetLifetimeCustomDeltaProperty

Source/Runtime/Engine/Private/DataReplication.cpp, строка 304 · function

```
FProperty * FNetSerializeCB::GetLifetimeCustomDeltaProperty(const FRepLayout & RepLayout,const uint16 CustomDeltaPropertyIndex)
```

Возвращает результат RepLayout.GetLifetimeCustomDeltaProperty с аргументами CustomDeltaPropertyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает RepLayout.GetLifetimeCustomDeltaProperty(CustomDeltaPropertyIndex)
```

<a id="sym-1324602"></a>

## FNetSerializeCB::UpdateChangelistMgr

Source/Runtime/Engine/Private/DataReplication.cpp, строка 309 · function

```
ERepLayoutResult FNetSerializeCB::UpdateChangelistMgr(const FRepLayout & RepLayout,FSendingRepState * RESTRICT RepState,FReplicationChangelistMgr & InChangelistMgr,const UObject * InObject,const uint32 ReplicationFrame,const FReplicationFlags & RepFlags,const bool bForceCompare)
```

Возвращает результат RepLayout.UpdateChangelistMgr с аргументами RepState, InChangelistMgr, InObject, ReplicationFrame, RepFlags, bForceCompare. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–319

```
318 Возвращает RepLayout.UpdateChangelistMgr(RepState, InChangelistMgr, InObject, ReplicationFrame, RepFlags, bForceCompare)
```

<a id="sym-1324603"></a>

## FNetSerializeCB::GetLifetimeCustomDeltaPropertyCondition

Source/Runtime/Engine/Private/DataReplication.cpp, строка 321 · function

```
const ELifetimeCondition FNetSerializeCB::GetLifetimeCustomDeltaPropertyCondition(const FRepLayout & RepLayout,const uint16 CustomDeltaPropertyIndex)
```

Возвращает результат RepLayout.GetLifetimeCustomDeltaPropertyCondition с аргументами CustomDeltaPropertyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает RepLayout.GetLifetimeCustomDeltaPropertyCondition(CustomDeltaPropertyIndex)
```

<a id="sym-1324604"></a>

## FObjectReplicator::FObjectReplicator

Source/Runtime/Engine/Private/DataReplication.cpp, строка 333 · function

```
FObjectReplicator::FObjectReplicator()
```

AST · строки 333–348

```
334 Инициализирует — : bLastUpdateEmpty(false) , bOpenAckCalled(false) , bForceUpdateUnmapped(false) , bHasReplicatedProperties(false) , bSentSubObjectCreation(false) , bSupportsFastArrayDelta(false) , bCanUseNonDirtyOptimization(false) , bDirtyForReplay(true) , ObjectClass(nullptr) , ObjectPtr(nullptr) , Connection(nullptr) , OwningChannel(nullptr) , RemoteFunctions(nullptr)
347 Пустое тело функции.
```

<a id="sym-1324605"></a>

## FObjectReplicator::~FObjectReplicator

Source/Runtime/Engine/Private/DataReplication.cpp, строка 350 · function

```
FObjectReplicator::~FObjectReplicator()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает CleanUp()
```

<a id="sym-1324606"></a>

## FObjectReplicator::SendCustomDeltaProperty

Source/Runtime/Engine/Private/DataReplication.cpp, строка 355 · function

```
bool FObjectReplicator::SendCustomDeltaProperty(UObject * InObject,uint16 CustomDeltaIndex,FNetBitWriter & OutBunch,TSharedPtr<INetDeltaBaseState> & NewFullState,TSharedPtr<INetDeltaBaseState> & OldState)
```

AST · строки 355–390

```
357 Вызывает check(!NewFullState.IsValid())
358 Вызывает check(RepLayout)
360 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetSerializeItemDeltaTime, GUseDetailedScopeCounters)
362 Объявляет — UNetDriver* const ConnectionDriver = Connection->GetDriver();
363 Объявляет — FNetSerializeCB NetSerializeCB(ConnectionDriver);
364 Вызывает NetSerializeCB.SetChangelistMgr(ChangelistMgr)
366 Объявляет — FNetDeltaSerializeInfo Parms;
367 Записывает в Parms.Object значение InObject
368 Записывает в Parms.CustomDeltaObject значение GetObject()
369 Записывает в Parms.Writer значение &OutBunch
370 Записывает в Parms.Map значение Connection->PackageMap
371 Записывает в Parms.OldState значение OldState.Get()
372 Записывает в Parms.NewState значение &NewFullState
373 Записывает в Parms.NetSerializeCB значение &NetSerializeCB
374 Записывает в Parms.bIsWritingOnClient значение ConnectionDriver && ConnectionDriver->GetWorld() && ConnectionDriver->GetWorld()->IsRecordingClientReplay()
375 Записывает в Parms.CustomDeltaIndex значение CustomDeltaIndex
376 Записывает в Parms.bSupportsFastArrayDeltaStructSerialization значение bSupportsFastArrayDelta
377 Записывает в Parms.Connection значение Connection
378 Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
379   Если (ConnectionDriver && ConnectionDriver->GetWorld())
381     Записывает в Parms.bCallFastArrayClientCallbacks значение ConnectionDriver->GetWorld()->IsActorTickAndUserCallbacksEnabled()
384 Записывает в Parms.bInternalAck значение Connection->IsInternalAck()
387 Записывает в Parms.bIsInitializingBaseFromDefault значение Parms.Object && Parms.Object->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject)
389 Возвращает FNetSerializeCB::SendCustomDeltaProperty(*RepLayout, Parms, CustomDeltaIndex)
```

<a id="sym-1324607"></a>

## FObjectReplicator::InitRecentProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 396 · function

```
void FObjectReplicator::InitRecentProperties(uint8 * Source)
```

AST с фрагментами · строки 396–478

```
399 Объявляет — UObject* MyObject = GetObject();
401 Вызывает check(MyObject)
402 Вызывает check(Connection)
403 Вызывает check(!RepState.IsValid())
405 Объявляет — UNetDriver* const ConnectionDriver = Connection->GetDriver();
406 Объявляет — const bool bIsServer = ConnectionDriver->IsServer();
407 Объявляет — const bool bCreateSendingState = bIsServer || ConnectionDriver->MaySendProperties();
408 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
410 Объявляет — UClass* InObjectClass = MyObject->GetClass();
416 Объявляет — TSharedPtr<FRepChangedPropertyTracker> RepChangedPropertyTracker = bCreateSendingState ? ConnectionDriver->FindOrCreateRepChangedPropertyTracker(MyObject) : nullptr;
420 Объявляет — ECreateRepStateFlags Flags = (Connection->IsInternalAck() && bIsServer) ? ECreateRepStateFlags::SkipCreateReceivingState : ECreateRepStateFlags::None;
422 Операция — UE_AUTORTFM_OPEN { RepState = LocalRepLayout.CreateRepState(Source, RepChangedPropertyTracker, Flags); }
428 Вложенное определение — UE_AUTORTFM_ONABORT(this)
431 Операция — ;
433 Если (!bCreateSendingState)
436   Завершает вызов без значения
439 Записывает в bSupportsFastArrayDelta значение !!GSupportsFastArrayDelta
441 Если (FSendingRepState* SendingRepState = RepState->GetSendingRepState())
444   Объявляет — UObject* UseObject = reinterpret_cast<UObject*>(Source);
447   Объявляет — const uint16 NumLifetimeCustomDeltaProperties = FNetSerializeCB::GetNumLifetimeCustomDeltaProperties(LocalRepLayout);
448   Вызывает SendingRepState->RecentCustomDeltaState.SetNum(NumLifetimeCustomDeltaProperties)
450   Объявляет — const bool bIsRecordingReplay = Connection->IsInternalAck();
452   Если (bIsRecordingReplay)
454     Вызывает SendingRepState->CDOCustomDeltaState.SetNum(NumLifetimeCustomDeltaProperties)
455     Вызывает SendingRepState->CheckpointCustomDeltaState.SetNum(NumLifetimeCustomDeltaProperties)
458   Цикл — for (uint16 CustomDeltaProperty = 0; CustomDeltaProperty < NumLifetimeCustomDeltaProperties; ++CustomDeltaProperty)
460     Объявляет — FOutBunch DeltaState(Connection->PackageMap);
461     Объявляет — UE::Net::FNetTokenExportScope NetTokenExportScope(DeltaState, ConnectionDriver->GetNetTokenStore(), DeltaState.NetTokensPendingExport, "SendPropertiesForRPC");
463     Объявляет — TSharedPtr<INetDeltaBaseState>& NewState = SendingRepState->RecentCustomDeltaState[CustomDeltaProperty];
464     Вызывает NewState.Reset()
466     Объявляет — TSharedPtr<INetDeltaBaseState> OldState;
468     Вызывает SendCustomDeltaProperty(UseObject, CustomDeltaProperty, DeltaState, NewState, OldState)
470     Если (bIsRecordingReplay)
473       Записывает в SendingRepState->CDOCustomDeltaState[CustomDeltaProperty] значение NewState
474       Записывает в SendingRepState->CheckpointCustomDeltaState[CustomDeltaProperty] значение NewState
```

<a id="sym-1324608"></a>

## FObjectReplicator::ValidateAgainstState

Source/Runtime/Engine/Private/DataReplication.cpp, строка 481 · function

```
bool FObjectReplicator::ValidateAgainstState(const UObject * ObjectState)
```

AST · строки 481–518

```
483 Если (!RepLayout.IsValid())
485   Вызывает UE_LOGF(LogRep, Warning, "ValidateAgainstState: RepLayout.IsValid() == false")
486   Возвращает false
489 Если (!RepState.IsValid())
491   Вызывает UE_LOGF(LogRep, Warning, "ValidateAgainstState: RepState.IsValid() == false")
492   Возвращает false
495 Если (!ChangelistMgr.IsValid())
497   Вызывает UE_LOGF(LogRep, Warning, "ValidateAgainstState: ChangelistMgr.IsValid() == false")
498   Возвращает false
501 Объявляет — FRepChangelistState* ChangelistState = ChangelistMgr->GetRepChangelistState();
502 Если (ChangelistState == nullptr)
504   Вызывает UE_LOGF(LogRep, Warning, "ValidateAgainstState: ChangelistState == nullptr")
505   Возвращает false
508 Объявляет — FRepShadowDataBuffer ShadowData(ChangelistState->StaticBuffer.GetData());
509 Объявляет — FConstRepObjectDataBuffer ObjectData(ObjectState);
511 Если (RepLayout->DiffProperties(nullptr, ShadowData, ObjectData, EDiffPropertiesFlags::None))
513   Вызывает UE_LOGF(LogRep, Warning, "ValidateAgainstState: Properties changed for %ls", *ObjectState->GetName())
514   Возвращает false
517 Возвращает true
```

<a id="sym-1324609"></a>

## FObjectReplicator::InitWithObject

Source/Runtime/Engine/Private/DataReplication.cpp, строка 520 · function

```
void FObjectReplicator::InitWithObject(UObject * InObject,UNetConnection * InConnection,bool bUseDefaultState)
```

AST · строки 520–592

```
522 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
524 Вызывает check(GetObject() == nullptr)
525 Вызывает check(ObjectClass == nullptr)
526 Вызывает check(bLastUpdateEmpty == false)
527 Вызывает check(Connection == nullptr)
528 Вызывает check(OwningChannel == nullptr)
529 Вызывает check(!RepState.IsValid())
530 Вызывает check(RemoteFunctions == nullptr)
531 Вызывает check(!RepLayout.IsValid())
533 Вызывает SetObject(InObject)
535 Если (!WeakObjectPtr.IsValid())
539   Вызывает UE_LOGF(LogRep, Error, "InitWithObject: Invalid Object pointer %p with name `%ls`", InObject, ToCStr(GetNameSafe(InObject)))
540   Завершает вызов без значения
543 Записывает в ObjectClass значение InObject->GetClass()
544 Записывает в Connection значение InConnection
545 Записывает в RemoteFunctions значение nullptr
546 Записывает в bHasReplicatedProperties значение false
547 Записывает в bOpenAckCalled значение false
548 Записывает в RepState значение nullptr
549 Записывает в OwningChannel значение nullptr
550 Записывает в TrackedGuidMemoryBytes значение 0
552 Записывает в RepLayout значение Connection->Driver->GetObjectClassRepLayout(ObjectClass)
555 Объявляет — uint8* Source = bUseDefaultState ? (uint8*)InObject->GetArchetype() : (uint8*)InObject;
557 Если ((Source == nullptr) && bUseDefaultState)
559   Если (ObjectClass != nullptr)
561     Вызывает UE_LOGF(LogRep, Error, "FObjectReplicator::InitWithObject: Invalid object archetype, initializing shadow state to class default state: %ls", *GetFullNameSafe(InObject))
562     Записывает в Source значение (uint8*)ObjectClass->GetDefaultObject()
564   Иначе
566     Вызывает UE_LOGF(LogRep, Error, "FObjectReplicator::InitWithObject: Invalid object archetype and class, initializing shadow state to current object state: %ls", *GetFullNameSafe(InObject))
567     Записывает в Source значение (uint8*)InObject
571 Вызывает InitRecentProperties(Source)
574 Вызывает LLM_SCOPE_BYTAG(NetDriver)
575 Вызывает Connection->Driver->AllOwnedReplicators.Add(this)
578 Если (GbPushModelSkipUndirtiedFastArrays)
580   Записывает в bCanUseNonDirtyOptimization значение GbPushModelSkipUndirtiedReplicators && (RepLayout->IsEmpty() || EnumHasAnyFlags(RepLayout->GetFlags(), ERepLayoutFlags::FullPushSupport))
584 Иначе
586   Записывает в bCanUseNonDirtyOptimization значение GbPushModelSkipUndirtiedReplicators && (RepLayout->IsEmpty() || EnumHasAnyFlags(RepLayout->GetFlags(), ERepLayoutFlags::FullPushProperties)) && RepState->GetSendingRepState() && RepState->GetSendingRepState()->RecentCustomDeltaState.Num() == 0
```

<a id="sym-1324610"></a>

## FObjectReplicator::CleanUp

Source/Runtime/Engine/Private/DataReplication.cpp, строка 594 · function

```
void FObjectReplicator::CleanUp()
```

AST · строки 594–642

```
596 Если ( OwningChannel != nullptr )
598   Вызывает StopReplicating( OwningChannel )
601 Если ( Connection != nullptr )
603   Перебор — for ( const FNetworkGUID& GUID : ReferencedGuids )
605     Объявляет — TSet< FObjectReplicator* >& Replicators = Connection->Driver->GuidToReplicatorMap.FindChecked( GUID );
607     Вызывает Replicators.Remove( this )
609     Если ( Replicators.Num() == 0 )
611       Вызывает Connection->Driver->GuidToReplicatorMap.Remove( GUID )
615   Вызывает Connection->Driver->UnmappedReplicators.Remove( this )
616   Вызывает Connection->Driver->ReplicatorsWithPendingTransactions.Remove( this )
618   Обновляет Connection->Driver->TotalTrackedGuidMemoryBytes операцией -= с TrackedGuidMemoryBytes
620   Вызывает Connection->Driver->AllOwnedReplicators.Remove( this )
622 Иначе
624   Вызывает ensureMsgf( TrackedGuidMemoryBytes == 0, TEXT( "TrackedGuidMemoryBytes should be 0" ) )
625   Вызывает ensureMsgf( ReferencedGuids.Num() == 0, TEXT( "ReferencedGuids should be 0" ) )
628 Вызывает ReferencedGuids.Empty()
629 Записывает в TrackedGuidMemoryBytes значение 0
631 Вызывает SetObject( nullptr )
633 Записывает в ObjectClass значение nullptr
634 Записывает в Connection значение nullptr
635 Записывает в RemoteFunctions значение nullptr
636 Записывает в bHasReplicatedProperties значение false
637 Записывает в bSentSubObjectCreation значение false
638 Записывает в bOpenAckCalled значение false
640 Записывает в RepState значение nullptr
641 Записывает в CheckpointRepState значение nullptr
```

<a id="sym-1324611"></a>

## FObjectReplicator::StartReplicating

Source/Runtime/Engine/Private/DataReplication.cpp, строка 644 · function

```
void FObjectReplicator::StartReplicating(class UActorChannel * InActorChannel)
```

AST · строки 644–731

```
646 Вызывает check(OwningChannel == nullptr)
647 Вызывает check(InActorChannel != nullptr)
648 Вызывает check(InActorChannel->Connection == Connection)
650 Объявляет — UObject* const Object = GetObject();
651 Если (Object == nullptr)
653   Вызывает UE_LOGF(LogRep, Error, "StartReplicating: Object == nullptr")
654   Завершает вызов без значения
657 Если (!ensureMsgf(ObjectClass != nullptr, TEXT( "StartReplicating: ObjectClass == nullptr. Object = %s. Channel actor = %s. %s" ), *GetFullNameSafe(Object), *GetFullNameSafe(InActorChannel->GetActor()), *InActorChannel->Connection->Describe()))
659   Завершает вызов без значения
662 Если (UClass* const ObjectPtrClass = Object->GetClass())
665   Если (!ensureMsgf(ObjectClass == ObjectPtrClass, TEXT("StartReplicating: ObjectClass and ObjectPtr's class are not equal and they should be. Object = %s. Channel actor = %s. %s"), *GetFullNameSafe(Object), *GetFullNameSafe(InActorChannel->GetActor()), *InActorChannel->Connection->Describe()))
667     Записывает в ObjectClass значение ObjectPtrClass
671 Записывает в OwningChannel значение InActorChannel
673 Объявляет — UNetDriver* const ConnectionNetDriver = Connection->GetDriver();
676 Записывает в ObjectNetGUID значение ConnectionNetDriver->GetNetGuidCache()->GetOrAssignNetGUID( Object )
678 Объявляет — const bool bIsValidToReplicate = !ObjectNetGUID.IsDefault() && ObjectNetGUID.IsValid();
679 Если (UNLIKELY(!bIsValidToReplicate))
684   Вызывает UE_LOGF(LogRep, Error, "StartReplicating: Invalid Net GUID. Object may fail to replicate properties or handle RPCs. Object %ls", *Object->GetPathName())
685   Завершает вызов без значения
689 Записывает в bOpenAckCalled значение false
691 Если (ConnectionNetDriver->IsServer() || ConnectionNetDriver->MaySendProperties())
694   Если (!Connection->IsInternalAck())
696     Если (FSendingRepState * SendingRepState = RepState.IsValid() ? RepState->GetSendingRepState() : nullptr)
701       Вызывает check(RepLayout)
702       Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
703       Объявляет — const int32 NumLifetimeCustomDeltaProperties = FNetSerializeCB::GetNumLifetimeCustomDeltaProperties(LocalRepLayout);
705       Вызывает SendingRepState->Retirement.SetNum(NumLifetimeCustomDeltaProperties)
707       Если (OwningChannel->SpawnAcked)
711         Записывает в SendingRepState->bOpenAckedCalled значение true
712         Вызывает UE_LOGF(LogRep, Verbose, "FObjectReplicator::InitRecentProperties -  OwningChannel->SpawnAcked is true, also setting SendingRepState->bOpenAckedCalled to true. Object = %ls. Channel actor = %ls.", *GetFullNameSafe(Object), *GetFullNameSafe(InActorChannel->GetActor()))
718   Объявляет — const UWorld* const World = ConnectionNetDriver->GetWorld();
719   Объявляет — UNetDriver* const WorldNetDriver = World ? World->GetNetDriver() : nullptr;
722   Если (WorldNetDriver && WorldNetDriver->IsServer())
724     Записывает в ChangelistMgr значение WorldNetDriver->GetReplicationChangeListMgr(Object)
726   Иначе
728     Записывает в ChangelistMgr значение ConnectionNetDriver->GetReplicationChangeListMgr(Object)
```

<a id="sym-1324612"></a>

## ValidateRetirementHistory

Source/Runtime/Engine/Private/DataReplication.cpp, строка 733 · function

```
void ValidateRetirementHistory(const FPropertyRetirement & Retire,const UObject * Object)
```

AST · строки 733–750

```
735 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
736   Объявляет — FPropertyRetirement * Rec = Retire.Next;
738   Объявляет — FPacketIdRange LastRange;
740   Цикл с условием — while ( Rec != nullptr )
742     Вызывает checkf( Rec->OutPacketIdRange.Last >= Rec->OutPacketIdRange.First, TEXT( "Invalid packet id range (Last < First). Object: %s" ), *GetFullNameSafe(Object) )
743     Вызывает checkf( Rec->OutPacketIdRange.First >= LastRange.Last, TEXT( "Invalid packet id range (First < LastRange.Last). Object: %s" ), *GetFullNameSafe(Object) )
745     Записывает в LastRange значение Rec->OutPacketIdRange
747     Записывает в Rec значение Rec->Next
```

<a id="sym-1324613"></a>

## FObjectReplicator::StopReplicating

Source/Runtime/Engine/Private/DataReplication.cpp, строка 752 · function

```
void FObjectReplicator::StopReplicating(class UActorChannel * InActorChannel)
```

AST · строки 752–792

```
754 Вызывает check(OwningChannel != nullptr)
755 Вызывает check(OwningChannel->Connection == Connection)
756 Вызывает check(OwningChannel == InActorChannel)
758 Записывает в OwningChannel значение nullptr
760 Объявляет — const UObject* Object = GetObject();
762 Если (FSendingRepState* SendingRepState = RepState.IsValid() ? RepState->GetSendingRepState() : nullptr)
765   Цикл — for (int32 i = SendingRepState->Retirement.Num() - 1; i >= 0; i--)
767     Объявляет — FPropertyRetirement& Retirement = SendingRepState->Retirement[i];
768     Вызывает ValidateRetirementHistory(Retirement, Object)
770     Объявляет — FPropertyRetirement* Rec = Retirement.Next;
771     Записывает в Retirement.Next значение nullptr
774     Цикл с условием — while (Rec != nullptr)
776       Объявляет — FPropertyRetirement* Next = Rec->Next;
777       Операция — delete Rec
778       Записывает в Rec значение Next
782   Вызывает SendingRepState->Retirement.Empty()
785 Вызывает PendingLocalRPCs.Empty()
787 Если (RemoteFunctions != nullptr)
789   Операция — delete RemoteFunctions
790   Записывает в RemoteFunctions значение nullptr
```

<a id="sym-1324614"></a>

## FObjectReplicator::ReceivedNak

Source/Runtime/Engine/Private/DataReplication.cpp, строка 888 · function

```
void FObjectReplicator::ReceivedNak(int32 NakPacketId)
```

AST · строки 888–982

```
890 Объявляет — const UObject* Object = GetObject();
892 Если (Object == nullptr)
894   Вызывает UE_LOGF(LogNet, Verbose, "FObjectReplicator::ReceivedNak: Object == nullptr")
895   Завершает вызов без значения
897 Иначе
897   Если (ObjectClass == nullptr)
899     Вызывает UE_LOGF(LogNet, Verbose, "FObjectReplicator::ReceivedNak: ObjectClass == nullptr")
901   Иначе
901     Если (!RepLayout->IsEmpty())
903       Если (FSendingRepState* SendingRepState = RepState.IsValid() ? RepState->GetSendingRepState() : nullptr)
908         Если (SendingRepState->CustomDeltaChangeIndex != 0)
910           Операция — SendingRepState->CustomDeltaChangeIndex--
914         Цикл — for (int32 i = SendingRepState->HistoryStart; i < SendingRepState->HistoryEnd; ++i)
916           Объявляет — const int32 HistoryIndex = i % FSendingRepState::MAX_CHANGE_HISTORY;
918           Объявляет — FRepChangedHistory& HistoryItem = SendingRepState->ChangeHistory[HistoryIndex];
920           Если (!HistoryItem.Resend && HistoryItem.OutPacketIdRange.InRange(NakPacketId))
922             Вызывает check(HistoryItem.Changed.Num() > 0)
923             Записывает в HistoryItem.Resend значение true
924             Операция — ++SendingRepState->NumNaks
929         Цикл — for (int32 i = SendingRepState->Retirement.Num() - 1; i >= 0; i--)
931           Объявляет — FPropertyRetirement& Retirement = SendingRepState->Retirement[i];
932           Вызывает ValidateRetirementHistory(Retirement, Object)
935           Объявляет — FPropertyRetirement* Rec = Retirement.Next;
936           Объявляет — uint32 LastAcknowledged = 0;
937           Цикл с условием — while (Rec != nullptr)
939             Если (NakPacketId > Rec->OutPacketIdRange.Last)
942               Вызывает check(Retirement.Next == Rec)
943               Записывает в Retirement.Next значение Rec->Next
944               Записывает в LastAcknowledged значение Rec->FastArrayChangelistHistory
945               Операция — delete Rec
946               Записывает в Rec значение Retirement.Next
947               Переходит к следующей итерации — continue;
949             Иначе
949               Если (NakPacketId >= Rec->OutPacketIdRange.First && NakPacketId <= Rec->OutPacketIdRange.Last)
951                 Вызывает UE_LOGF(LogNet, VeryVerbose, "Restoring Previous Base State of dynamic property. Channel: %ls, NakId: %d, First: %d, Last: %d, Address: %ls)", *OwningChannel->Describe(), NakPacketId, Rec->OutPacketIdRange.First, Rec->OutPacketIdRange.Last, *Connection->LowLevelGetRemoteAddress(true))
956                 Если (LastAcknowledged != 0 && Rec->DynamicState.IsValid())
958                   Вызывает Rec->DynamicState->SetLastAckedHistory(LastAcknowledged)
961                 Записывает в SendingRepState->RecentCustomDeltaState[i] значение Rec->DynamicState
964                 Цикл с условием — while (Rec != nullptr)
966                   Объявляет — FPropertyRetirement * DeleteNext = Rec->Next;
967                   Операция — delete Rec
968                   Записывает в Rec значение DeleteNext
972                 Записывает в Retirement.Next значение nullptr
973                 Выходит из ближайшего цикла или switch — break;
975             Записывает в Rec значение Rec->Next
978           Вызывает ValidateRetirementHistory(Retirement, Object)
```

<a id="sym-1324615"></a>

## FObjectReplicator::ReceivedBunch

Source/Runtime/Engine/Private/DataReplication.cpp, строка 984 · function

```
bool FObjectReplicator::ReceivedBunch(FNetBitReader & Bunch,const FReplicationFlags & RepFlags,const bool bHasRepLayout,bool & bOutHasUnmapped)
```

AST · строки 984–1257

```
986 Вызывает check(RepLayout)
988 Объявляет — UObject* Object = GetObject();
990 Если (!Object)
992   Вызывает UE_LOGF(LogNet, Verbose, "ReceivedBunch: Object == nullptr")
993   Возвращает false
996 Объявляет — UNetDriver* const ConnectionNetDriver = Connection->GetDriver();
997 Объявляет — UPackageMap* const PackageMap = Connection->PackageMap;
999 Объявляет — const bool bIsServer = ConnectionNetDriver->IsServer();
1000 Объявляет — const bool bCanDelayRPCs = (CVarDelayUnmappedRPCs.GetValueOnGameThread() > 0) && !bIsServer;
1001 Объявляет — const uint32 DriverReplicationFrame = ConnectionNetDriver->ReplicationFrame;
1003 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1004   Объявляет — const bool bQueueRpcForTransactions = ConnectionNetDriver->ShouldReplicateTransactionally() && (CVarQueueRpcsForTransactions.GetValueOnGameThread() > 0);
1005   Ветка препроцессора — #else
1006     Объявляет — constexpr bool bQueueRpcForTransactions = false;
1009 Объявляет — const FClassNetCache* const ClassCache = ConnectionNetDriver->NetCache->GetClassNetCache(ObjectClass);
1011 Если (!ClassCache)
1013   Вызывает UE_LOGF(LogNet, Error, "ReceivedBunch: ClassCache == nullptr: %ls", *Object->GetFullName())
1014   Возвращает false
1017 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
1018 Объявляет — bool bGuidsChanged = false;
1019 Объявляет — FReceivingRepState* ReceivingRepState = RepState->GetReceivingRepState();
1022 Если (bHasRepLayout)
1025   Если (bIsServer)
1027     Вызывает UE_LOGF(LogNet, Error, "Server received RepLayout properties: %ls", *Object->GetFullName())
1028     Возвращает false
1031   Если (!bHasReplicatedProperties)
1034     Записывает в bHasReplicatedProperties значение true
1035     Вызывает PreNetReceive()
1038   Объявляет — EReceivePropertiesFlags ReceivePropFlags = EReceivePropertiesFlags::None;
1040   Если (ConnectionNetDriver->ShouldReceiveRepNotifiesForObject(Object))
1042     Обновляет ReceivePropFlags операцией |= с EReceivePropertiesFlags::RepNotifies
1045   Если (RepFlags.bSkipRoleSwap)
1047     Обновляет ReceivePropFlags операцией |= с EReceivePropertiesFlags::SkipRoleSwap
1050   Объявляет — bool bLocalHasUnmapped = false;
1052   Если (!LocalRepLayout.ReceiveProperties(OwningChannel, ObjectClass, RepState->GetReceivingRepState(), Object, Bunch, bLocalHasUnmapped, bGuidsChanged, ReceivePropFlags))
1054     Вызывает UE_LOGF(LogRep, Error, "RepLayout->ReceiveProperties FAILED: %ls", *Object->GetFullName())
1055     Возвращает false
1058   Обновляет bOutHasUnmapped операцией |= с bLocalHasUnmapped
1061 Объявляет — FNetFieldExportGroup* NetFieldExportGroup = OwningChannel->GetNetFieldExportGroupForClassNetCache(ObjectClass);
1063 Объявляет — FNetBitReader Reader( Bunch.PackageMap );
1066 Объявляет — const FFieldNetCache * FieldCache = nullptr;
1093 Объявляет — FNetSerializeCB NetSerializeCB(ConnectionNetDriver);
1096 Цикл с условием — while (true)
1098   Вызывает UE_NET_TRACE_NAMED_DYNAMIC_NAME_SCOPE(FieldHeaderAndPayloadScope, FName(), Bunch, OwningChannel->Connection->GetInTraceCollector(), ENetTraceVerbosity::Trace)
1100   Если (!OwningChannel->ReadFieldHeaderAndPayload(Object, ClassCache, NetFieldExportGroup, Bunch, &FieldCache, Reader))
1102     Выходит из ближайшего цикла или switch — break;
1106   Вызывает UE_NET_TRACE_OFFSET_SCOPE(Bunch.GetPosBits() - Reader.GetNumBits(), OwningChannel->Connection->GetInTraceCollector())
1108   Если (UNLIKELY(Bunch.IsError()))
1110     Вызывает UE_LOGF(LogNet, Error, "ReceivedBunch: Error reading field: %ls", *Object->GetFullName())
1111     Возвращает false
1114   Иначе
1114     Если (UNLIKELY(FieldCache == nullptr))
1116       Вызывает UE_LOGF(LogNet, Warning, "ReceivedBunch: FieldCache == nullptr: %ls", *Object->GetFullName())
1117       Переходит к следующей итерации — continue;
1120     Иначе
1120       Если (UNLIKELY(FieldCache->bIncompatible))
1123         Вызывает UE_LOGF(LogNet, Verbose, "ReceivedBunch: FieldCache->bIncompatible == true. Object: %ls, Field: %ls", *Object->GetFullName(), *FieldCache->Field.GetFName().ToString())
1124         Переходит к следующей итерации — continue;
1127   Вызывает UE_NET_TRACE_SET_SCOPE_NAME(FieldHeaderAndPayloadScope, FieldCache->Field.GetFName())
1130   Если (FStructProperty* ReplicatedProp = CastField<FStructProperty>(FieldCache->Field.ToField()))
1133     Если (bIsServer)
1135       Вызывает UE_LOGF(LogNet, Error, "Server received unwanted property value %ls in %ls", *ReplicatedProp->GetName(), *Object->GetFullName())
1136       Возвращает false
1140     Если (!bHasReplicatedProperties)
1143       Записывает в bHasReplicatedProperties значение true
1144       Вызывает PreNetReceive()
1147     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1149       Объявляет — FString DebugPropertyStr = CVarNetReplicationDebugProperty.GetValueOnAnyThread();
1150       Если (!DebugPropertyStr.IsEmpty() && ReplicatedProp->GetName().Contains(DebugPropertyStr))
1152         Вызывает UE_LOGF(LogRep, Log, "Replicating Property[%d] %ls on %ls", ReplicatedProp->RepIndex, *ReplicatedProp->GetName(), *Object->GetName())
1157     Объявляет — FNetDeltaSerializeInfo Parms;
1158     Записывает в Parms.Map значение PackageMap
1159     Записывает в Parms.Reader значение &Reader
1160     Записывает в Parms.NetSerializeCB значение &NetSerializeCB
1161     Записывает в Parms.Connection значение Connection
1162     Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1163       Если (ConnectionNetDriver && ConnectionNetDriver->GetWorld())
1165         Записывает в Parms.bCallFastArrayClientCallbacks значение ConnectionNetDriver->GetWorld()->IsActorTickAndUserCallbacksEnabled()
1168     Записывает в Parms.bInternalAck значение Connection->IsInternalAck()
1169     Записывает в Parms.Object значение Object
1171     Если (!FNetSerializeCB::ReceiveCustomDeltaProperty(LocalRepLayout, ReceivingRepState, Parms, ReplicatedProp))
1174       Если (bIsServer)
1176         Возвращает false
1179       Записывает в FieldCache->bIncompatible значение true
1180       Переходит к следующей итерации — continue;
1183     Если (Parms.bOutHasMoreUnmapped)
1185       Записывает в bOutHasUnmapped значение true
1188     Если (Parms.bGuidListsChanged)
1190       Записывает в bGuidsChanged значение true
1194     Вызывает UE_LOGF(LogRepTraffic, Log, " %ls - %ls", *Object->GetName(), *Parms.DebugName)
1197   Иначе
1197     Если ( Cast< UFunction >( FieldCache->Field.ToUObject() ) )
1199       Объявляет — ESkipRpcBehavior SkipRpcBehavior = bCanDelayRPCs ? ESkipRpcBehavior::SkipIfNotReady : ESkipRpcBehavior::NeverSkip;
1200       Если (bQueueRpcForTransactions)
1202         Записывает в SkipRpcBehavior значение ESkipRpcBehavior::AlwaysSkip
1211       Объявляет — bool bSkippedRpcExec = false;
1212       Объявляет — TSet<FNetworkGUID> UnmappedGuids;
1213       Объявляет — bool bSuccess = ReceivedRPC(Reader, UnmappedGuids, bSkippedRpcExec, RepFlags, FieldCache, SkipRpcBehavior);
1215       Если (!bSuccess)
1217         Возвращает false
1219       Иначе
1219         Если (bSkippedRpcExec)
1221           Если (bQueueRpcForTransactions && UnmappedGuids.IsEmpty())
1224             Вызывает PendingTransactionalRPCs.Emplace(FieldCache, RepFlags, Reader, DriverReplicationFrame, UnmappedGuids)
1225             Вызывает ConnectionNetDriver->ReplicatorsWithPendingTransactions.Add(this)
1227           Иначе
1231             Вызывает PendingLocalRPCs.Emplace(FieldCache, RepFlags, Reader, DriverReplicationFrame, UnmappedGuids)
1232             Записывает в bOutHasUnmapped значение true
1233             Записывает в bGuidsChanged значение true
1234             Записывает в bForceUpdateUnmapped значение true
1237         Иначе
1237           Если (!IsValid(Object))
1240             Возвращает true
1243     Иначе
1245       Вызывает UE_LOGF( LogRep, Error, "ReceivedBunch: Invalid replicated field %i in %ls", FieldCache->FieldNetIndex, *Object->GetFullName() )
1246       Возвращает false
1251 Если (bGuidsChanged)
1253   Вызывает UpdateGuidToReplicatorMap()
1256 Возвращает true
```

<a id="sym-1324616"></a>

## FScopedRPCTimingTracker::FScopedRPCTimingTracker

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1271 · function

```
FScopedRPCTimingTracker::FScopedRPCTimingTracker(UFunction * InFunction,UNetConnection * InConnection)
```

AST · строки 1271–1281

```
1272 Инициализирует — : Connection(InConnection) , Function(InFunction)
1275 Если (GReceiveRPCTimingEnabled)
1277   Записывает в StartTime значение FPlatformTime::Seconds()
1280 Вызывает ActiveTrackers.Add(this)
```

<a id="sym-1324617"></a>

## FScopedRPCTimingTracker::~FScopedRPCTimingTracker

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1283 · function

```
FScopedRPCTimingTracker::~FScopedRPCTimingTracker()
```

AST · строки 1283–1296

```
1285 Если (RPCDoS != nullptr && RPCDoS->IsRPCDoSDetectionEnabled())
1287   Вызывает RPCDoS->PostReceivedRPC()
1290 Вызывает ActiveTrackers.RemoveSingleSwap(this)
1291 Если (GReceiveRPCTimingEnabled)
1293   Объявляет — const double Elapsed = FPlatformTime::Seconds() - StartTime;
1294   Вызывает Connection->Driver->NotifyRPCProcessed(Function, Connection, Elapsed)
```

<a id="sym-1324618"></a>

## FindScopedRPCTrackers

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1309 · function

```
TArray<UFunction * > FindScopedRPCTrackers(UNetConnection * Connection=nullptr)
```

AST · строки 1309–1321

```
1311 Объявляет — TArray<UFunction*> FuncList;
1312 Перебор — for (const FScopedRPCTimingTracker* TestTracker : FScopedRPCTimingTracker::ActiveTrackers)
1314   Если (TestTracker && (Connection == nullptr || TestTracker->Connection == Connection))
1316     Вызывает FuncList.Add(TestTracker->Function)
1320 Возвращает FuncList
```

<a id="sym-1324619"></a>

## FObjectReplicator::ReceivedRPC

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1323 · function

```
bool FObjectReplicator::ReceivedRPC(FNetBitReader & Reader,TSet<FNetworkGUID> & UnmappedGuids,bool & bOutSkippedRpcExec,const FReplicationFlags & RepFlags,const FFieldNetCache * FieldCache,ESkipRpcBehavior SkipRpcBehavior)
```

AST с фрагментами · строки 1323–1477

```
1325 Вызывает check(FieldCache)
1326 Записывает в bOutSkippedRpcExec значение false
1328 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(HandleRPC)
1329 Объявляет — const bool bIsServer = Connection->Driver->IsServer();
1330 Объявляет — UObject* Object = GetObject();
1331 Объявляет — FName FunctionName = FieldCache->Field.GetFName();
1332 Объявляет — UFunction* Function = Object->FindFunction(FunctionName);
1333 Объявляет — FRPCDoSDetection* RPCDoS = Connection->GetRPCDoS();
1334 Объявляет — FScopedRPCTimingTracker ScopedTracker(Function, Connection);
1335 Вызывает SCOPE_CYCLE_COUNTER(STAT_NetReceiveRPC)
1336 Вызывает SCOPE_CYCLE_UOBJECT(Function, Function)
1338 Если (Function == nullptr)
1340   Вызывает UE_LOGF(LogNet, Error, "ReceivedRPC: Function not found. Object: %ls, Function: %ls", *Object->GetFullName(), *FunctionName.ToString())
1341   Операция — HANDLE_INCOMPATIBLE_RPC
1344 Если ((Function->FunctionFlags & FUNC_Net) == 0)
1346   Вызывает UE_LOGF(LogRep, Error, "Rejected non RPC function. Object: %ls, Function: %ls", *Object->GetFullName(), *FunctionName.ToString())
1347   Операция — HANDLE_INCOMPATIBLE_RPC
1351 Если ((Function->FunctionFlags & FUNC_NetServer) && !bIsServer)
1353   Вызывает UE_LOGF(LogRep, Error, "Rejected server RPC function due to access rights. Object: %ls, Function: %ls", *Object->GetFullName(), *FunctionName.ToString())
1354   Операция — HANDLE_INCOMPATIBLE_RPC
1357 Если ((Function->FunctionFlags & (FUNC_NetClient | FUNC_NetMulticast)) && bIsServer)
1359   Вызывает UE_LOGF(LogRep, Error, "Rejected client RPC function due to access rights. Object: %ls, Function: %ls", *Object->GetFullName(), *FunctionName.ToString())
1360   Операция — HANDLE_INCOMPATIBLE_RPC
1364 Если (RPCDoS != nullptr && bIsServer && RPCDoS->IsRPCDoSDetectionEnabled() && !Connection->IsReplay())
1366   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RPCDosDetection)
1368   Записывает в ScopedTracker.RPCDoS значение RPCDoS
1370   Если (UNLIKELY(RPCDoS->ShouldMonitorReceivedRPC()))
1372     Объявляет — ERPCNotifyResult Result = RPCDoS->NotifyReceivedRPC(Object, Function, FunctionName);
1374     Если (UNLIKELY(Result == ERPCNotifyResult::BlockRPC))
1376       Вызывает RPCDoS->TrackBlockedRPC(FunctionName)
1378       Возвращает true
1381   Иначе
1383     Вызывает RPCDoS->LightweightReceivedRPC(Function, FunctionName)
1387 Вызывает UE_LOGF(LogRepTraffic, Log, "      Received RPC: %ls", *FunctionName.ToString())
1391 Объявляет — const bool bCanExecute = Connection->Driver->ShouldCallRemoteFunction(Object, Function, RepFlags);
1393 Если (bCanExecute)
1395   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EvaluateCanExecute)
1398   Объявляет — FMemMark Mark(FMemStack::Get());
1399   Объявляет — uint8* Parms = new(FMemStack::Get(), MEM_Zeroed, Function->ParmsSize)uint8;
1402   Объявляет — UFunction* LayoutFunction = Function;
1403   Цикл с условием — while (LayoutFunction->GetSuperFunction())
1405     Записывает в LayoutFunction значение LayoutFunction->GetSuperFunction()
1408   Объявляет — TSharedPtr<FRepLayout> FuncRepLayout = Connection->Driver->GetFunctionRepLayout(LayoutFunction);
1409   Если (!FuncRepLayout.IsValid())
1411     Вызывает UE_LOGF(LogRep, Error, "ReceivedRPC: GetFunctionRepLayout returned an invalid layout.")
1412     Возвращает false
1415   Вызывает FuncRepLayout->ReceivePropertiesForRPC(Object, LayoutFunction, OwningChannel, Reader, Parms, UnmappedGuids)
1417   Если (Reader.IsError())
1419     Вызывает UE_LOGF(LogRep, Error, "ReceivedRPC: ReceivePropertiesForRPC - Reader.IsError() == true: Function: %ls, Object: %ls", *FunctionName.ToString(), *Object->GetFullName())
1420     Операция — HANDLE_INCOMPATIBLE_RPC
1423   Если (Reader.GetBitsLeft() != 0)
1425     Вызывает UE_LOGF(LogNet, Error, "ReceivedRPC: ReceivePropertiesForRPC - Mismatch read. Function: %ls, Object: %ls", *FunctionName.ToString(), *Object->GetFullName())
1426     Объявляет — HANDLE_INCOMPATIBLE_RPC } RPC_ResetLastFailedReason();
1432     Объявляет — const bool bCanDelayUnmapped = (SkipRpcBehavior == ESkipRpcBehavior::SkipIfNotReady) && (Function->FunctionFlags & FUNC_NetReliable);
1433     Объявляет — const bool bDelayUnmappedRPCs = bCanDelayUnmapped && (UnmappedGuids.Num() > 0 || PendingLocalRPCs.Num() > 0);
1434     Записывает в bOutSkippedRpcExec значение (bDelayUnmappedRPCs || SkipRpcBehavior == ESkipRpcBehavior::AlwaysSkip)
1436     Если (!bOutSkippedRpcExec)
1438       Объявляет — AActor* OwningActor = OwningChannel->Actor;
1439       Объявляет — UObject* const SubObject = Object != OwningChannel->Actor ? Object : nullptr;
1442       Вызывает Connection->Driver->ForwardRemoteFunction(OwningActor, SubObject, Function, Parms)
1445       Вызывает RPC_ResetLastFailedReason()
1449       Если (Connection->Driver->IsExecuteRPCFunctionsEnabled())
1451         Вызывает CallProcessEventForReceivedRPC(Object, Function, Parms)
1458     Цикл — for (TFieldIterator<FProperty> It(Function); It && (It->PropertyFlags & (CPF_Parm | CPF_ReturnParm)) == CPF_Parm; ++It)
1460       Вызывает It->DestroyValue_InContainer(Parms)
1463     Вызывает Mark.Pop()
1465     Если (RPC_GetLastFailedReason() != nullptr)
1467       Вызывает UE_LOGF(LogRep, Error, "ReceivedRPC: RPC_GetLastFailedReason: %ls", RPC_GetLastFailedReason())
1468       Возвращает false
1471   Иначе
1473     Вызывает UE_LOGF(LogRep, Verbose, "Rejected unwanted function %ls in %ls", *FunctionName.ToString(), *Object->GetFullName())
1476   Возвращает true
```

<a id="sym-1324620"></a>

## FObjectReplicator::CallProcessEventForReceivedRPC

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1479 · function

```
void FObjectReplicator::CallProcessEventForReceivedRPC(UObject * Object,UFunction * Function,uint8 * Params)
```

AST · строки 1479–1485

```
1481 Объявляет — UE::Net::FScopedNetContextRPC CallingRPC;
1482 Объявляет — UE::Net::Private::FScopedRemoteRPCMode ReceivingRemoteRPC(Function, UE::Net::Private::ERemoteFunctionMode::Receiving);
1484 Вызывает Object->ProcessEvent(Function, Params)
```

<a id="sym-1324621"></a>

## FObjectReplicator::UpdateGuidToReplicatorMap

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1487 · function

```
void FObjectReplicator::UpdateGuidToReplicatorMap()
```

AST · строки 1487–1563

```
1489 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
1490 Вызывает SCOPE_CYCLE_COUNTER(STAT_NetUpdateGuidToReplicatorMap)
1492 Если (Connection->Driver->IsServer())
1494   Завершает вызов без значения
1497 Объявляет — TSet<FNetworkGUID> LocalReferencedGuids;
1498 Объявляет — int32 LocalTrackedGuidMemoryBytes = 0;
1500 Вызывает check(RepLayout)
1502 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
1505 Если (RepState.IsValid())
1507   Объявляет — FNetSerializeCB NetSerializeCB(Connection->Driver);
1509   Объявляет — FNetDeltaSerializeInfo Parms;
1510   Записывает в Parms.Connection значение Connection
1511   Записывает в Parms.NetSerializeCB значение &NetSerializeCB
1512   Записывает в Parms.GatherGuidReferences значение &LocalReferencedGuids
1513   Записывает в Parms.TrackedGuidMemoryBytes значение &LocalTrackedGuidMemoryBytes
1514   Записывает в Parms.Object значение GetObject()
1515   Записывает в Parms.bInternalAck значение Connection->IsInternalAck()
1517   Вызывает LocalRepLayout.GatherGuidReferences(RepState->GetReceivingRepState(), Parms, LocalReferencedGuids, LocalTrackedGuidMemoryBytes)
1521 Перебор — for (const FRPCPendingLocalCall& PendingRPC : PendingLocalRPCs)
1523   Перебор — for (const FNetworkGUID& NetGuid : PendingRPC.UnmappedGuids)
1525     Вызывает LocalReferencedGuids.Add(NetGuid)
1527     Обновляет LocalTrackedGuidMemoryBytes операцией += с PendingRPC.UnmappedGuids.GetAllocatedSize()
1528     Обновляет LocalTrackedGuidMemoryBytes операцией += с PendingRPC.Buffer.Num()
1533 Перебор — for (const FNetworkGUID& GUID : LocalReferencedGuids)
1535   Если (!ReferencedGuids.Contains(GUID))
1537     Вызывает LLM_SCOPE_BYTAG(NetDriver)
1538     Вызывает Connection->Driver->GuidToReplicatorMap.FindOrAdd(GUID).Add(this)
1543 Перебор — for (const FNetworkGUID& GUID : ReferencedGuids)
1545   Если (!LocalReferencedGuids.Contains(GUID))
1547     Объявляет — TSet<FObjectReplicator*>& Replicators = Connection->Driver->GuidToReplicatorMap.FindChecked(GUID);
1549     Вызывает Replicators.Remove(this)
1551     Если (Replicators.Num() == 0)
1553       Вызывает Connection->Driver->GuidToReplicatorMap.Remove(GUID)
1558 Обновляет Connection->Driver->TotalTrackedGuidMemoryBytes операцией -= с TrackedGuidMemoryBytes
1559 Записывает в TrackedGuidMemoryBytes значение LocalTrackedGuidMemoryBytes
1560 Обновляет Connection->Driver->TotalTrackedGuidMemoryBytes операцией += с TrackedGuidMemoryBytes
1562 Записывает в ReferencedGuids значение MoveTemp(LocalReferencedGuids)
```

<a id="sym-1324622"></a>

## FObjectReplicator::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1565 · function

```
bool FObjectReplicator::MoveMappedObjectToUnmapped(const FNetworkGUID & GUID)
```

AST · строки 1565–1590

```
1567 Вызывает check(RepLayout)
1568 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
1570 Объявляет — FNetSerializeCB NetSerializeCB(Connection->Driver);
1571 Объявляет — FNetDeltaSerializeInfo Parms;
1572 Записывает в Parms.Connection значение Connection
1573 Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1574   Если (Connection)
1576     Объявляет — UNetDriver* ConnectionDriver = Connection->GetDriver();
1577     Если (ConnectionDriver && ConnectionDriver->GetWorld())
1579       Записывает в Parms.bCallFastArrayClientCallbacks значение ConnectionDriver->GetWorld()->IsActorTickAndUserCallbacksEnabled()
1583 Записывает в Parms.bInternalAck значение Connection->IsInternalAck()
1584 Записывает в Parms.Map значение Connection->PackageMap
1585 Записывает в Parms.Object значение GetObject()
1586 Записывает в Parms.NetSerializeCB значение &NetSerializeCB
1587 Записывает в Parms.MoveGuidToUnmapped значение &GUID
1589 Возвращает LocalRepLayout.MoveMappedObjectToUnmapped(RepState->GetReceivingRepState(), Parms, GUID)
```

<a id="sym-1324623"></a>

## FObjectReplicator::PostReceivedBunch

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1592 · function

```
void FObjectReplicator::PostReceivedBunch()
```

AST · строки 1592–1610

```
1594 Если ( GetObject() == nullptr )
1596   Вызывает UE_LOGF(LogNet, Verbose, "PostReceivedBunch: Object == nullptr")
1597   Завершает вызов без значения
1601 Объявляет — const bool bIsServer = (OwningChannel->Connection->Driver->ServerConnection == nullptr);
1602 Если (!bIsServer && bHasReplicatedProperties)
1604   Вызывает PostNetReceive()
1605   Записывает в bHasReplicatedProperties значение false
1609 Вызывает CallRepNotifies(true)
```

<a id="sym-1324624"></a>

## UpdateAckedRetirements

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1612 · function

```
FPropertyRetirement ** UpdateAckedRetirements(FPropertyRetirement & Retire,uint32 & LastAcknowledged,const int32 OutAckPacketId,const UObject * Object)
```

Границы Ctags · строки 1612–1644

```
1618 Вызывает ValidateRetirementHistory(Retire, Object)
1620 Объявляет — FPropertyRetirement** Rec = &Retire.Next;
1622 Записывает в LastAcknowledged значение 0
1623 Цикл с условием — while (*Rec != nullptr)
1625   Если (OutAckPacketId >= (*Rec)->OutPacketIdRange.Last)
1627     Вызывает UE_LOGF(LogRepTraffic, Verbose, "Deleting Property Record (%d >= %d)", OutAckPacketId, (*Rec)->OutPacketIdRange.Last)
1630     Объявляет — FPropertyRetirement* ToDelete = *Rec;
1631     Вызывает check(Retire.Next == ToDelete)
1632     Записывает в Retire.Next значение ToDelete->Next
1633     Записывает в Rec значение &Retire.Next
1635     Записывает в LastAcknowledged значение ToDelete->FastArrayChangelistHistory
1636     Операция — delete ToDelete
1637     Переходит к следующей итерации — continue;
1640   Записывает в Rec значение &(*Rec)->Next
1643 Возвращает Rec
```

<a id="sym-1324625"></a>

## FObjectReplicator::ReplicateCustomDeltaProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1646 · function

```
void FObjectReplicator::ReplicateCustomDeltaProperties(FNetBitWriter & Bunch,FReplicationFlags RepFlags,bool & bSkippedPropertyCondition)
```

AST с фрагментами · строки 1646–1825

```
1648 Вызывает check(RepLayout)
1649 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
1651 Записывает в bSkippedPropertyCondition значение false
1653 Объявляет — const int32 NumLifetimeCustomDeltaProperties = FNetSerializeCB::GetNumLifetimeCustomDeltaProperties(LocalRepLayout);
1655 Если (NumLifetimeCustomDeltaProperties <= 0)
1658   Завершает вызов без значения
1661 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_NetReplicateCustomDeltaPropTime, GUseDetailedScopeCounters)
1666 Объявляет — UObject* Object = GetObject();
1667 Объявляет — FSendingRepState* SendingRepState = RepState->GetSendingRepState();
1669 Вызывает check(Object)
1670 Вызывает check(OwningChannel)
1671 Вызывает check(Connection == OwningChannel->Connection)
1673 Объявляет — TArray<TSharedPtr<INetDeltaBaseState>>& UsingCustomDeltaStates = EResendAllDataState::None == Connection->ResendAllDataState ? SendingRepState->RecentCustomDeltaState : EResendAllDataState::SinceOpen == Connection->ResendAllDataState ? SendingRepState->CDOCustomDeltaState : SendingRepState->CheckpointCustomDeltaState;
1678 Вызывает FNetSerializeCB::PreSendCustomDeltaProperties(LocalRepLayout, Object, Connection, *ChangelistMgr, UsingCustomDeltaStates)
1680 Операция — ON_SCOPE_EXIT { FNetSerializeCB::PostSendCustomDeltaProperties(LocalRepLayout, Object, Connection, *ChangelistMgr, UsingCustomDeltaStates); }
1686 Объявляет — const TStaticBitArray<COND_Max> ConditionMap = UE::Net::BuildConditionMapFromRepFlags(RepFlags);
1689 Объявляет — FNetFieldExportGroup* NetFieldExportGroup = OwningChannel->GetOrCreateNetFieldExportGroupForClassNetCache( Object );
1691 Объявляет — FNetBitWriter TempBitWriter( Connection->PackageMap, 1024 );
1693 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1694   Вызывает SetTraceCollector(TempBitWriter, GetTraceCollector(Bunch) ? UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace) : nullptr)
1695   Операция — ON_SCOPE_EXIT { UE_NET_TRACE_DESTROY_COLLECTOR(GetTraceCollector(TempBitWriter)); }
1698 Объявляет — const bool bIsConnectionInternalAck = Connection->IsInternalAck();
1701 Вызывает TempBitWriter.NetTokenExportContext.Set(Bunch.NetTokenExportContext.Get())
1704 Цикл — for (uint16 CustomDeltaProperty = 0; CustomDeltaProperty < NumLifetimeCustomDeltaProperties; ++CustomDeltaProperty)
1706   Объявляет — ELifetimeCondition RepCondition = FNetSerializeCB::GetLifetimeCustomDeltaPropertyCondition(LocalRepLayout, CustomDeltaProperty);
1707   Объявляет — FProperty* Property = FNetSerializeCB::GetLifetimeCustomDeltaProperty(LocalRepLayout, CustomDeltaProperty);
1709   Если (RepCondition == COND_Dynamic)
1711     Если (const FRepChangedPropertyTracker* RepChangedPropertyTracker = SendingRepState->RepChangedPropertyTracker.Get())
1713       Записывает в RepCondition значение RepChangedPropertyTracker->GetDynamicCondition(Property->RepIndex)
1717   Вызывает check(RepCondition >= 0 && RepCondition < COND_Max)
1719   Если (!ConditionMap[RepCondition])
1722     Записывает в bSkippedPropertyCondition значение true
1723     Переходит к следующей итерации — continue;
1727   Объявляет — TSharedPtr<INetDeltaBaseState> NewState;
1729   Вызывает TempBitWriter.Reset()
1730   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1731     Если (FNetTraceCollector* TraceCollection = GetTraceCollector(TempBitWriter))
1733       Вызывает TraceCollection->Reset()
1737   Объявляет — TSharedPtr<INetDeltaBaseState>& OldState = UsingCustomDeltaStates[CustomDeltaProperty];
1739   Если (Connection->ResendAllDataState != EResendAllDataState::None)
1741     Если (Connection->ResendAllDataState == EResendAllDataState::SinceCheckpoint)
1743       Если (!SendCustomDeltaProperty(Object, CustomDeltaProperty, TempBitWriter, NewState, OldState))
1745         Переходит к следующей итерации — continue;
1749       Записывает в OldState значение NewState
1751     Иначе
1755       Если (!SendCustomDeltaProperty(Object, CustomDeltaProperty, TempBitWriter, NewState, OldState))
1757         Переходит к следующей итерации — continue;
1762     Вызывает WritePropertyHeaderAndPayload(Object, Property, NetFieldExportGroup, Bunch, TempBitWriter)
1764     Переходит к следующей итерации — continue;
1767   Объявляет — FPropertyRetirement** LastNext = nullptr;
1769   Если (!bIsConnectionInternalAck)
1772     Объявляет — FPropertyRetirement& Retire = SendingRepState->Retirement[CustomDeltaProperty];
1776     Объявляет — uint32 LastAcknowledged = 0;
1777     Записывает в LastNext значение UpdateAckedRetirements(Retire, LastAcknowledged, Connection->OutAckPacketId, Object)
1779     Если (LastAcknowledged != 0 && OldState.IsValid())
1781       Вызывает OldState->SetLastAckedHistory(LastAcknowledged)
1784     Вызывает check(LastNext != nullptr)
1785     Вызывает check(*LastNext == nullptr)
1787     Вызывает ValidateRetirementHistory(Retire, Object)
1793   Объявляет — const bool WroteSomething = SendCustomDeltaProperty(Object, CustomDeltaProperty, TempBitWriter, NewState, OldState);
1795   Если ( !WroteSomething )
1797     Переходит к следующей итерации — continue;
1800   Если (!bIsConnectionInternalAck)
1802     Записывает в *LastNext значение new FPropertyRetirement()
1805     Записывает в (*LastNext)->DynamicState значение OldState
1811     Если (NewState.IsValid())
1813       Записывает в (*LastNext)->FastArrayChangelistHistory значение NewState->GetChangelistHistory()
1818   Записывает в OldState значение NewState
1821   Вызывает WritePropertyHeaderAndPayload(Object, Property, NetFieldExportGroup, Bunch, TempBitWriter)
1823   Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackReplicateProperty(Property, TempBitWriter.GetNumBits(), Connection))
```

<a id="sym-1324626"></a>

## FObjectReplicator::CanSkipUpdate

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1827 · function

```
bool FObjectReplicator::CanSkipUpdate(FReplicationFlags RepFlags)
```

AST · строки 1827–1911

```
1829 Ветка препроцессора — #if WITH_PUSH_MODEL
1830   Если (!bCanUseNonDirtyOptimization)
1833     Возвращает false
1836   Объявляет — const bool bHasRPCQueued = RemoteFunctions && RemoteFunctions->GetNumBits() >= 0;
1837   Если (bHasRPCQueued)
1839     Возвращает false
1842   Объявляет — const bool bHasNoRepLayout = RepLayout->IsEmpty();
1843   Если (bHasNoRepLayout)
1846     Ветка препроцессора — #if CSV_PROFILER_STATS
1847       Операция — ++GNumSkippedObjectEmptyUpdates
1850     Записывает в bLastUpdateEmpty значение true
1851     Возвращает true
1854   Объявляет — const bool bIsNetInitial = RepFlags.bNetInitial;
1855   Если (bIsNetInitial)
1857     Возвращает false
1860   Объявляет — const FSendingRepState& SendingRepState = *RepState->GetSendingRepState();
1861   Объявляет — const FRepChangelistState& RepChangelistState = *ChangelistMgr->GetRepChangelistState();
1863   Объявляет — bool bCanSkip = true;
1866   Записывает в bCanSkip значение bCanSkip && RepChangelistState.HasValidPushModelHandle()
1869   Записывает в bCanSkip значение bCanSkip && SendingRepState.RepFlags.Value == RepFlags.Value
1872   Записывает в bCanSkip значение bCanSkip && SendingRepState.NumNaks == 0
1875   Записывает в bCanSkip значение bCanSkip && SendingRepState.LastCompareIndex > 1
1878   Записывает в bCanSkip значение bCanSkip && !(SendingRepState.bOpenAckedCalled && SendingRepState.PreOpenAckHistory.Num() > 0)
1881   Записывает в bCanSkip значение bCanSkip && SendingRepState.LastChangelistIndex == RepChangelistState.HistoryEnd
1884   Записывает в bCanSkip значение bCanSkip && SendingRepState.HistoryStart == SendingRepState.HistoryEnd
1887   Записывает в bCanSkip значение bCanSkip && Connection->ResendAllDataState == EResendAllDataState::None
1890   Записывает в bCanSkip значение bCanSkip && !OwningChannel->bForceCompareProperties
1893   Записывает в bCanSkip значение bCanSkip && (RepChangelistState.CustomDeltaChangeIndex == SendingRepState.CustomDeltaChangeIndex && !SendingRepState.HasAnyPendingRetirements())
1896   Записывает в bCanSkip значение bCanSkip && RepChangelistState.HasAnyDirtyProperties() == false
1898   Если (bCanSkip)
1900     Ветка препроцессора — #if CSV_PROFILER_STATS
1901       Операция — ++GNumSkippedObjectEmptyUpdates
1904     Записывает в bLastUpdateEmpty значение true
1907   Возвращает bCanSkip
1908   Ветка препроцессора — #else // WITH_PUSH_MODEL
1909     Возвращает false
```

<a id="sym-1324627"></a>

## FObjectReplicator::ReplicateProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1913 · function

```
bool FObjectReplicator::ReplicateProperties(FOutBunch & Bunch,FReplicationFlags RepFlags,FNetBitWriter & Writer)
```

AST · строки 1913–1917

```
1915 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
1916 Возвращает ReplicateProperties_r(Bunch, RepFlags, Writer)
```

<a id="sym-1324628"></a>

## FObjectReplicator::ReplicateProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1919 · function

```
bool FObjectReplicator::ReplicateProperties(FOutBunch & Bunch,FReplicationFlags RepFlags)
```

AST · строки 1919–1924

```
1921 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
1922 Объявляет — FNetBitWriter Writer(Bunch.PackageMap, 8192);
1923 Возвращает ReplicateProperties_r(Bunch, RepFlags, Writer)
```

<a id="sym-1324629"></a>

## FObjectReplicator::ReplicateProperties_r

Source/Runtime/Engine/Private/DataReplication.cpp, строка 1927 · function

```
bool FObjectReplicator::ReplicateProperties_r(FOutBunch & Bunch,FReplicationFlags RepFlags,FNetBitWriter & Writer)
```

AST с фрагментами · строки 1927–2124

```
1929 Объявляет — UObject* Object = GetObject();
1931 Если (Object == nullptr)
1933   Вызывает UE_LOGF(LogRep, Verbose, "ReplicateProperties: Object == nullptr")
1934   Возвращает false
1937 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1939   Вызывает check(OwningChannel)
1940   Вызывает check(RepLayout.IsValid())
1941   Вызывает check(RepState.IsValid())
1942   Вызывает check(RepState->GetSendingRepState())
1943   Вызывает check(ChangelistMgr.IsValid())
1944   Вызывает check(ChangelistMgr->GetRepChangelistState() != nullptr)
1945   Вызывает check((ChangelistMgr->GetRepChangelistState()->StaticBuffer.Num() == 0) == RepLayout->IsEmpty())
1948 Объявляет — UNetConnection* OwningChannelConnection = OwningChannel->Connection;
1951 Вызывает Writer.NetTokenExportContext.Set(Bunch.NetTokenExportContext.Get())
1953 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1955   Вызывает SetTraceCollector(Writer, GetTraceCollector(Bunch) ? UE_NET_TRACE_CREATE_COLLECTOR(ENetTraceVerbosity::Trace) : nullptr)
1958 Фрагмент с неоднозначным синтаксисом — ON_SCOPE_EXIT {
1960 Ветка препроцессора — #if UE_NET_TRACE_ENABLED
1961   Вызывает UE_NET_TRACE_DESTROY_COLLECTOR(GetTraceCollector(Writer))
1964 Вызывает Writer.NetTokenExportContext.Set(nullptr)
```

<a id="sym-1324630"></a>

## FObjectReplicator::ForceRefreshUnreliableProperties

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2126 · function

```
void FObjectReplicator::ForceRefreshUnreliableProperties()
```

AST · строки 2126–2142

```
2128 Если (GetObject() == nullptr)
2130   Вызывает UE_LOGF(LogRep, Verbose, "ForceRefreshUnreliableProperties: Object == nullptr")
2131   Завершает вызов без значения
2134 Вызывает check(!bOpenAckCalled)
2136 Если (FSendingRepState* SendingRepState = RepState->GetSendingRepState())
2138   Записывает в SendingRepState->bOpenAckedCalled значение true
2141 Записывает в bOpenAckCalled значение true
```

<a id="sym-1324631"></a>

## FObjectReplicator::PostSendBunch

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2144 · function

```
void FObjectReplicator::PostSendBunch(FPacketIdRange & PacketRange,uint8 bReliable)
```

AST · строки 2144–2247

```
2146 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
2148 Объявляет — const UObject* Object = GetObject();
2150 Если ( Object == nullptr )
2152   Вызывает UE_LOGF(LogNet, Verbose, "PostSendBunch: Object == nullptr")
2153   Завершает вызов без значения
2156 Вызывает check(RepLayout)
2160 Объявляет — const bool bSkipRetirementUpdate = OwningChannel->bPausedUntilReliableACK || (PacketRange.First == INDEX_NONE && PacketRange.Last == INDEX_NONE);
2162 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
2164 Если (FSendingRepState* SendingRepState = RepState.IsValid() ? RepState->GetSendingRepState() : nullptr)
2166   Если (!bSkipRetirementUpdate)
2171     Цикл — for (int32 i = SendingRepState->HistoryStart; i < SendingRepState->HistoryEnd; ++i)
2173       Объявляет — const int32 HistoryIndex = i % FSendingRepState::MAX_CHANGE_HISTORY;
2175       Объявляет — FRepChangedHistory & HistoryItem = SendingRepState->ChangeHistory[HistoryIndex];
2177       Если (HistoryItem.OutPacketIdRange.First == INDEX_NONE)
2179         Вызывает check(HistoryItem.Changed.Num() > 0)
2180         Вызывает check(!HistoryItem.Resend)
2182         Записывает в HistoryItem.OutPacketIdRange значение PacketRange
2184         Если (!bReliable && !SendingRepState->bOpenAckedCalled)
2186           Вызывает SendingRepState->PreOpenAckHistory.Add(HistoryItem)
2194   Иначе
2200     Если (SendingRepState->HistoryEnd > SendingRepState->HistoryStart)
2202       Объявляет — const int32 HistoryIndex = (SendingRepState->HistoryEnd - 1) % FSendingRepState::MAX_CHANGE_HISTORY;
2203       Объявляет — FRepChangedHistory& HistoryItem = SendingRepState->ChangeHistory[HistoryIndex];
2205       Если (!HistoryItem.WasSent())
2207         Вызывает HistoryItem.Reset()
2208         Операция — --SendingRepState->HistoryEnd
2213   Перебор — for (FPropertyRetirement& Retirement : SendingRepState->Retirement)
2215     Объявляет — FPropertyRetirement* Next = Retirement.Next;
2216     Объявляет — FPropertyRetirement* Prev = &Retirement;
2218     Цикл с условием — while (Next != nullptr)
2222       Если (Next->OutPacketIdRange.First == INDEX_NONE)
2224         Если (!bSkipRetirementUpdate)
2226           Записывает в Next->OutPacketIdRange значение PacketRange
2229           Записывает в Retirement.OutPacketIdRange значение PacketRange
2231         Иначе
2234           Записывает в Prev->Next значение Next->Next
2235           Операция — delete Next
2236           Записывает в Next значение Prev
2240       Записывает в Prev значение Next
2241       Записывает в Next значение Next->Next
2244     Вызывает ValidateRetirementHistory(Retirement, Object)
```

<a id="sym-1324632"></a>

## FObjectReplicator::FRPCPendingLocalCall::CountBytes

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2249 · function

```
void FObjectReplicator::FRPCPendingLocalCall::CountBytes(FArchive & Ar) const
```

Границы Ctags · строки 2249–2253

```
2251 Вызывает Buffer.CountBytes(Ar)
2252 Вызывает UnmappedGuids.CountBytes(Ar)
```

<a id="sym-1324633"></a>

## FObjectReplicator::CountBytes

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2255 · function

```
void FObjectReplicator::CountBytes(FArchive & Ar) const
```

AST с фрагментами · строки 2255–2291

```
2257 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_INIT(Ar, "FObjectReplicator::CountBytes")
2262 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RepState", if (RepState.IsValid()) { const SIZE_T SizeOfRepState = sizeof(FRepState); Ar.CountBytes(SizeOfRepState, SizeOfRepState); RepState->CountBytes(Ar); } )
2271 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("ReferencedGuids", ReferencedGuids.CountBytes(Ar))
2275 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("RemoveFuncInfo", RemoteFuncInfo.CountBytes(Ar)
2277 Если (RemoteFunctions)
2279   Вызывает RemoteFunctions->CountMemory(Ar)
2281 Фрагмент с неоднозначным синтаксисом — )
2281 Операция — ;
2283 Вызывает GRANULAR_NETWORK_MEMORY_TRACKING_TRACK("PendingLocalRPCs", PendingLocalRPCs.CountBytes(Ar)
2285 Перебор — for (const FRPCPendingLocalCall& PendingRPC : PendingLocalRPCs)
2287   Вызывает PendingRPC.Buffer.CountBytes(Ar)
2288   Вызывает PendingRPC.UnmappedGuids.CountBytes(Ar)
2290 Фрагмент с неоднозначным синтаксисом — )
2290 Операция — ;
```

<a id="sym-1324634"></a>

## FObjectReplicator::QueueRemoteFunctionBunch

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2293 · function

```
void FObjectReplicator::QueueRemoteFunctionBunch(UFunction * Func,FOutBunch & Bunch)
```

AST · строки 2293–2365

```
2295 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
2297 Если (Connection == nullptr)
2299   Завершает вызов без значения
2307 Объявляет — int32 InfoIdx = INDEX_NONE;
2308 Цикл — for (int32 i = 0; i < RemoteFuncInfo.Num(); ++i)
2310   Если (RemoteFuncInfo[i].FuncName == Func->GetFName())
2312     Записывает в InfoIdx значение i
2313     Выходит из ближайшего цикла или switch — break;
2317 Если (InfoIdx == INDEX_NONE)
2319   Записывает в InfoIdx значение RemoteFuncInfo.AddUninitialized()
2320   Записывает в RemoteFuncInfo[InfoIdx].FuncName значение Func->GetFName()
2321   Записывает в RemoteFuncInfo[InfoIdx].Calls значение 0
2324 Если (++RemoteFuncInfo[InfoIdx].Calls > CVarMaxRPCPerNetUpdate.GetValueOnAnyThread())
2326   Вызывает UE_LOGF(LogRep, Verbose, "Too many calls (%d) to RPC %ls within a single netupdate. Skipping. %ls.  LastCallTime: %.2f. CurrentTime: %.2f. LastRelevantTime: %.2f. LastUpdateTime: %.2f ", RemoteFuncInfo[InfoIdx].Calls, *Func->GetName(), *GetPathNameSafe(GetObject()), RemoteFuncInfo[InfoIdx].LastCallTimestamp, OwningChannel->Connection->Driver->GetElapsedTime(), OwningChannel->RelevantTime, OwningChannel->LastUpdateTime)
2330   Вызывает CastChecked<UPackageMapClient>(Connection->PackageMap)->GetMustBeMappedGuidsInLastBunch().Reset()
2331   Завершает вызов без значения
2334 Записывает в RemoteFuncInfo[InfoIdx].LastCallTimestamp значение OwningChannel->Connection->Driver->GetElapsedTime()
2336 Если (RemoteFunctions == nullptr)
2338   Записывает в RemoteFunctions значение new FOutBunch(OwningChannel, 0)
2341 Вызывает RemoteFunctions->SerializeBits(Bunch.GetData(), Bunch.GetNumBits())
2344 Вызывает RemoteFunctions->NetTokensPendingExport.Append(Bunch.NetTokensPendingExport)
2345 Вызывает Bunch.NetTokensPendingExport.Reset()
2347 Если (Connection->PackageMap != nullptr)
2349   Объявляет — UPackageMapClient* PackageMapClient = CastChecked<UPackageMapClient>(Connection->PackageMap);
2352   Если (PackageMapClient->GetMustBeMappedGuidsInLastBunch().Num())
2354     Вызывает OwningChannel->QueuedMustBeMappedGuidsInLastBunch.Append(PackageMapClient->GetMustBeMappedGuidsInLastBunch())
2355     Вызывает PackageMapClient->GetMustBeMappedGuidsInLastBunch().Reset()
2358   Если (!Connection->IsInternalAck())
2361     Объявляет — TArray<FOutBunch*> AdditionalBunches = PackageMapClient->GetAdditionalRequiredBunches(Bunch, EChannelGetAdditionalRequiredBunchesFlags::None);
2362     Вызывает OwningChannel->QueuedExportBunches.Append(MoveTemp(AdditionalBunches))
```

<a id="sym-1324635"></a>

## FObjectReplicator::ReadyForDormancy

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2367 · function

```
bool FObjectReplicator::ReadyForDormancy(bool bSuppressLogs)
```

AST · строки 2367–2418

```
2369 Если (GetObject() == nullptr)
2371   Вызывает UE_LOGF(LogRep, Verbose, "ReadyForDormancy: Object == nullptr")
2372   Возвращает true
2376 Если (!bLastUpdateEmpty)
2378   Вызывает UE_CLOGF(!bSuppressLogs, LogRepTraffic, Verbose, "    [%d] Not ready for dormancy. bLastUpdateEmpty = false", OwningChannel->ChIndex)
2380   Возвращает false
2383 Если (FSendingRepState* SendingRepState = RepState.IsValid() ? RepState->GetSendingRepState() : nullptr)
2385   Если (SendingRepState->HistoryStart != SendingRepState->HistoryEnd)
2388     Возвращает false
2391   Если (SendingRepState->NumNaks > 0)
2393     Возвращает false
2396   Если (!SendingRepState->bOpenAckedCalled)
2398     Возвращает false
2401   Если (SendingRepState->PreOpenAckHistory.Num() > 0)
2403     Возвращает false
2407   Перебор — for (FPropertyRetirement& Retirement : SendingRepState->Retirement)
2409     Если (Retirement.Next != nullptr)
2411       Вызывает UE_CLOGF(!bSuppressLogs, LogRepTraffic, Verbose, "    [%d] Not ready for dormancy. OutAckPacketId: %d First: %d Last: %d ", OwningChannel->ChIndex, OwningChannel->Connection->OutAckPacketId, Retirement.OutPacketIdRange.First, Retirement.OutPacketIdRange.Last)
2412       Возвращает false
2417 Возвращает true
```

<a id="sym-1324636"></a>

## FObjectReplicator::StartBecomingDormant

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2420 · function

```
void FObjectReplicator::StartBecomingDormant()
```

AST · строки 2420–2429

```
2422 Если ( GetObject() == nullptr )
2424   Вызывает UE_LOGF( LogRep, Verbose, "StartBecomingDormant: Object == nullptr" )
2425   Завершает вызов без значения
2428 Записывает в bLastUpdateEmpty значение false
```

<a id="sym-1324637"></a>

## FObjectReplicator::CallRepNotifies

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2431 · function

```
void FObjectReplicator::CallRepNotifies(bool bSkipIfChannelHasQueuedBunches) const
```

AST · строки 2431–2459

```
2435 Объявляет — UObject* Object = GetObject();
2437 Если (!IsValid(Object))
2439   Завершает вызов без значения
2442 Если (Connection && Connection->Driver && Connection->Driver->ShouldSkipRepNotifies())
2444   Завершает вызов без значения
2447 Если (bSkipIfChannelHasQueuedBunches && (OwningChannel && OwningChannel->QueuedBunches.Num() > 0))
2449   Завершает вызов без значения
2452 Объявляет — FReceivingRepState* ReceivingRepState = RepState->GetReceivingRepState();
2453 Вызывает RepLayout->CallRepNotifies(ReceivingRepState, Object)
2455 Если (IsValid(Object))
2457   Вызывает Object->PostRepNotifies()
```

<a id="sym-1324638"></a>

## FObjectReplicator::UpdateUnmappedObjects

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2461 · function

```
void FObjectReplicator::UpdateUnmappedObjects(bool & bOutHasMoreUnmapped)
```

AST · строки 2461–2629

```
2463 Объявляет — UObject* Object = GetObject();
2465 Если (!IsValid(Object))
2467   Записывает в bOutHasMoreUnmapped значение false
2468   Завершает вызов без значения
2471 Если (Connection->GetConnectionState() == USOCK_Closed)
2473   Вызывает UE_LOGF(LogNet, Verbose, "FObjectReplicator::UpdateUnmappedObjects: Connection->State == USOCK_Closed")
2474   Завершает вызов без значения
2478 Объявляет — FReceivingRepState* ReceivingRepState = RepState->GetReceivingRepState();
2479 Объявляет — const bool bHasQueuedBunches = OwningChannel && OwningChannel->QueuedBunches.Num() > 0;
2481 Вызывает checkf(bHasQueuedBunches || ReceivingRepState->RepNotifies.Num() == 0 || Connection->Driver->ShouldSkipRepNotifies(), TEXT("Failed RepState RepNotifies check. Num=%d. Object=%s. Channel QueuedBunches=%d"), ReceivingRepState->RepNotifies.Num(), *Object->GetFullName(), OwningChannel ? OwningChannel->QueuedBunches.Num() : 0)
2485 Объявляет — bool bCalledPreNetReceive = false;
2486 Объявляет — bool bSomeObjectsWereMapped = false;
2488 Вызывает check(RepLayout)
2490 Объявляет — const uint32 CurrentReplicationFrame = Connection->GetDriver()->ReplicationFrame;
2492 Объявляет — const FRepLayout& LocalRepLayout = *RepLayout;
2494 Объявляет — FNetSerializeCB NetSerializeCB(Connection->Driver);
2496 Объявляет — FNetDeltaSerializeInfo Parms;
2497 Записывает в Parms.Object значение Object
2498 Записывает в Parms.Connection значение Connection
2499 Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
2500   Если (Connection)
2502     Объявляет — UNetDriver* ConnectionDriver = Connection->GetDriver();
2503     Если (ConnectionDriver && ConnectionDriver->GetWorld())
2505       Записывает в Parms.bCallFastArrayClientCallbacks значение ConnectionDriver->GetWorld()->IsActorTickAndUserCallbacksEnabled()
2509 Записывает в Parms.bInternalAck значение Connection->IsInternalAck()
2510 Записывает в Parms.Map значение Connection->PackageMap
2511 Записывает в Parms.NetSerializeCB значение &NetSerializeCB
2513 Записывает в Parms.bUpdateUnmappedObjects значение true
2516 Вызывает LocalRepLayout.UpdateUnmappedObjects(ReceivingRepState, Connection->PackageMap, Object, Parms, bCalledPreNetReceive, bSomeObjectsWereMapped, bOutHasMoreUnmapped)
2518 Обновляет bSomeObjectsWereMapped операцией |= с Parms.bOutSomeObjectsWereMapped
2519 Обновляет bOutHasMoreUnmapped операцией |= с Parms.bOutHasMoreUnmapped
2520 Обновляет bCalledPreNetReceive операцией |= с Parms.bCalledPreNetReceive
2522 Если (bCalledPreNetReceive)
2525   Вызывает PostNetReceive()
2527   Вызывает UpdateGuidToReplicatorMap()
2533 Вызывает CallRepNotifies(false)
2535 Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Connection->PackageMap);
2537 Если (PackageMapClient && OwningChannel)
2539   Объявляет — const bool bIsServer = Connection->Driver->IsServer();
2540   Объявляет — const FClassNetCache* ClassCache = Connection->Driver->NetCache->GetClassNetCache(ObjectClass);
2543   Цикл — for (int32 RPCIndex = 0; RPCIndex < PendingLocalRPCs.Num(); RPCIndex++)
2545     Объявляет — FRPCPendingLocalCall& Pending = PendingLocalRPCs[RPCIndex];
2546     Объявляет — const FFieldNetCache* FieldCache = ClassCache->GetFromIndex(Pending.RPCFieldIndex);
2548     Объявляет — FNetBitReader Reader(Connection->PackageMap, Pending.Buffer.GetData(), Pending.NumBits);
2549     Вызывает Connection->SetNetVersionsOnArchive(Reader)
2551     Объявляет — bool bIsGuidPending = false;
2553     Перебор — for (const FNetworkGUID& Guid : Pending.UnmappedGuids)
2555       Если (PackageMapClient->IsGUIDPending(Guid))
2557         Записывает в bIsGuidPending значение true
2558         Выходит из ближайшего цикла или switch — break;
2562     Объявляет — TSet<FNetworkGUID> UnmappedGuids;
2563     Объявляет — bool bFunctionWasUnmapped = false;
2564     Объявляет — bool bSuccess = true;
2565     Объявляет — FString FunctionName = "(Unknown)";
2567     Если (FieldCache == nullptr)
2569       Вызывает UE_LOGF(LogNet, Warning, "FObjectReplicator::UpdateUnmappedObjects: FieldCache not found. Object: %ls", *Object->GetFullName())
2570       Записывает в bSuccess значение false
2572     Иначе
2575       Объявляет — ESkipRpcBehavior AllowDelay = bIsGuidPending ? ESkipRpcBehavior::SkipIfNotReady : ESkipRpcBehavior::NeverSkip;
2577       Записывает в FunctionName значение FieldCache->Field.GetName()
2578       Записывает в bSuccess значение ReceivedRPC(Reader, UnmappedGuids, bFunctionWasUnmapped, Pending.RepFlags, FieldCache, AllowDelay)
2581     Если (!bSuccess)
2583       Если (bIsServer && !Connection->IsInternalAck())
2586         Вызывает PendingLocalRPCs.Empty()
2587         Записывает в bOutHasMoreUnmapped значение false
2589         Вызывает UE_LOGF(LogNet, Error, "FObjectReplicator::UpdateUnmappedObjects: Failed executing delayed RPC %ls on Object %ls, closing connection!", *FunctionName, *Object->GetFullName())
2591         Вызывает Connection->Close()
2592         Завершает вызов без значения
2594       Иначе
2596         Вызывает UE_LOGF(LogNet, Warning, "FObjectReplicator::UpdateUnmappedObjects: Failed executing delayed RPC %ls on Object %ls, skipping RPC!", *FunctionName, *Object->GetFullName())
2599         Вызывает PendingLocalRPCs.RemoveAt(RPCIndex)
2600         Операция — RPCIndex--
2603     Иначе
2603       Если (bFunctionWasUnmapped)
2606         Записывает в Pending.UnmappedGuids значение UnmappedGuids
2607         Записывает в bOutHasMoreUnmapped значение true
2609         Выходит из ближайшего цикла или switch — break;
2611       Иначе
2614         Объявляет — const uint32 DelayedFrames = (CurrentReplicationFrame >= Pending.FrameQueuedAt) ? (CurrentReplicationFrame - Pending.FrameQueuedAt) : 0u;
2615         Если (DelayedFrames > 0)
2617           Вызывает UE_LOGF(LogNet, Verbose, "FObjectReplicator::UpdateUnmappedObjects: RPC %ls on Object %ls was finally executed after being delayed for %u frames (~%f ms)", *FunctionName, *Object->GetFullName(), DelayedFrames, DelayedFrames*(1000.f / ((GEngine->GetMaxTickRate(0.0f, true) > 0.0f) ? GEngine->GetMaxTickRate(0.0f, true) : 30.f)))
2620           Операция — Connection->TotalDelayedRPCs++
2621           Обновляет Connection->TotalDelayedRPCsFrameCount операцией += с DelayedFrames
2624         Вызывает PendingLocalRPCs.RemoveAt(RPCIndex)
2625         Операция — RPCIndex--
```

<a id="sym-1324639"></a>

## FObjectReplicator::EnqueuePendingTransactionalRPCs

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2631 · function

```
void FObjectReplicator::EnqueuePendingTransactionalRPCs()
```

AST · строки 2631–2735

```
2633 Вызывает ensureMsgf(AutoRTFM::IsClosed(), TEXT("%hs is meant to be executed inside of a transaction"), __func__)
2634 Если (!ensure(Connection) || !ensure(Connection->Driver) || !ensure(Connection->Driver->NetCache))
2636   Завершает вызов без значения
2639 Объявляет — const bool bIsServer = Connection->Driver->IsServer();
2640 Если (!ensureMsgf(bIsServer, TEXT("%hs: Expected to only be executed on the server"), __func__))
2642   Завершает вызов без значения
2645 Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Connection->PackageMap);
2646 Если (!PackageMapClient || !OwningChannel)
2648   Завершает вызов без значения
2651 Объявляет — const UObject* Object = GetObject();
2652 Объявляет — FString ObjectFullName = Object->GetFullName();
2655 Объявляет — TArray<FRPCPendingLocalCall> ServiceTheseRPCs;
2656 Вызывает Swap(PendingTransactionalRPCs, ServiceTheseRPCs)
2658 Объявляет — TArray<TUniqueFunction<void(void)>> TransactionsToEnqueue;
2659 Вызывает TransactionsToEnqueue.Reserve(ServiceTheseRPCs.Num())
2661 Перебор — for (const FRPCPendingLocalCall& Pending : ServiceTheseRPCs)
2663   Вызывает TransactionsToEnqueue.Emplace([this, Pending, ObjectFullName]() { const FClassNetCache* ClassCache = Connection->Driver->NetCache->GetClassNetCache(ObjectClass); ensureMsgf(Pending.UnmappedGuids.IsEmpty(), TEXT("PendingTransactionalRPCs are never expected to have UnmappedGuids (UnmappedGuids are in PendingLocalRPCs)")); bool bSuccess; const FFieldNetCache* FieldCache = ClassCache->GetFromIndex(Pending.RPCFieldIndex); if (FieldCache == nullptr) { UE_LOGF(LogNet, Warning, "%s: FieldCache not found. Object: %ls", __func__, *ObjectFullName); bSuccess = false; } else { // Help us keep track of this function's execution time FName FunctionName = FieldCache->Field.GetFName(); UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(FunctionName); AutoRTFM::PushOnAbortHandler(&Pending, []() { UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("Abort")); }); { UE::RemoteExecutor::FSpeculationExecutionScope OptimizationScope; FNetBitReader Reader(Connection->PackageMap, Pending.Buffer.GetData(), Pending.NumBits); Connection->SetNetVersionsOnArchive(Reader); TSet<FNetworkGUID> UnmappedGuids; bool bSkipped = false; bSuccess = ReceivedRPC(Reader, UnmappedGuids, bSkipped, Pending.RepFlags, FieldCache, ESkipRpcBehavior::NeverSkip); ensureMsgf(UnmappedGuids.IsEmpty(), TEXT("%hs: Servers are expected to never have UnmappedGuids"), __func__); ensureMsgf(!bSkipped, TEXT("%hs: We should never skip an RPC when requesting NeverSkip"), __func__); } UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("")); AutoRTFM::PopOnAbortHandler(&Pending); } if (!bSuccess) { FString FunctionName = FieldCache ? FieldCache->Field.GetName() : TEXT("Unknown"); const bool bDemoMode = Connection->IsInternalAck(); if (!bDemoMode) { // Close our connection and abort rpcs as things are invalid UE_LOGF(LogNet, Error, "%s: Failed executing delayed RPC %ls on Object %ls, closing connection!", __func__, *FunctionName, *ObjectFullName); Connection->Close(); return; } else { UE_LOGF(LogNet, Warning, "%s: Failed executing delayed RPC %ls on Object %ls, skipping RPC!", __func__, *FunctionName, *ObjectFullName); } } })
2724 Если (CVarEnqueueTransactionalRpcs.GetValueOnAnyThread(true))
2726   Вызывает UE::RemoteExecutor::EnqueueWorkList(Object->GetFName(), true, MoveTemp(TransactionsToEnqueue))
2728 Иначе
2730   Перебор — for (const TUniqueFunction<void(void)>& RpcFunc : TransactionsToEnqueue)
2732     Вызывает RpcFunc()
```

<a id="sym-1324640"></a>

## FObjectReplicator::EnqueuePendingTransactionalRPCs::__anon2719126c0102

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2664 · function

```
FObjectReplicator::EnqueuePendingTransactionalRPCs::__anon2719126c0102()
```

Лямбда AST · строки 2664–2721

```
2663 Захват лямбды — [this, Pending, ObjectFullName]
2665 Объявляет — const FClassNetCache* ClassCache = Connection->Driver->NetCache->GetClassNetCache(ObjectClass);
2667 Вызывает ensureMsgf(Pending.UnmappedGuids.IsEmpty(), TEXT("PendingTransactionalRPCs are never expected to have UnmappedGuids (UnmappedGuids are in PendingLocalRPCs)"))
2669 Объявляет — bool bSuccess;
2670 Объявляет — const FFieldNetCache* FieldCache = ClassCache->GetFromIndex(Pending.RPCFieldIndex);
2671 Если (FieldCache == nullptr)
2673   Вызывает UE_LOGF(LogNet, Warning, "%s: FieldCache not found. Object: %ls", __func__, *ObjectFullName)
2674   Записывает в bSuccess значение false
2676 Иначе
2679   Объявляет — FName FunctionName = FieldCache->Field.GetFName();
2680   Вызывает UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(FunctionName)
2681   Вызывает AutoRTFM::PushOnAbortHandler(&Pending, []() { UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("Abort")); })
2687   Объявляет — UE::RemoteExecutor::FSpeculationExecutionScope OptimizationScope;
2688   Объявляет — FNetBitReader Reader(Connection->PackageMap, Pending.Buffer.GetData(), Pending.NumBits);
2689   Вызывает Connection->SetNetVersionsOnArchive(Reader)
2691   Объявляет — TSet<FNetworkGUID> UnmappedGuids;
2692   Объявляет — bool bSkipped = false;
2693   Записывает в bSuccess значение ReceivedRPC(Reader, UnmappedGuids, bSkipped, Pending.RepFlags, FieldCache, ESkipRpcBehavior::NeverSkip)
2695   Вызывает ensureMsgf(UnmappedGuids.IsEmpty(), TEXT("%hs: Servers are expected to never have UnmappedGuids"), __func__)
2696   Вызывает ensureMsgf(!bSkipped, TEXT("%hs: We should never skip an RPC when requesting NeverSkip"), __func__)
2699   Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT(""))
2700   Вызывает AutoRTFM::PopOnAbortHandler(&Pending)
2703 Если (!bSuccess)
2705   Объявляет — FString FunctionName = FieldCache ? FieldCache->Field.GetName() : TEXT("Unknown");
2707   Объявляет — const bool bDemoMode = Connection->IsInternalAck();
2708   Если (!bDemoMode)
2711     Вызывает UE_LOGF(LogNet, Error, "%s: Failed executing delayed RPC %ls on Object %ls, closing connection!", __func__, *FunctionName, *ObjectFullName)
2713     Вызывает Connection->Close()
2714     Завершает вызов без значения
2716   Иначе
2718     Вызывает UE_LOGF(LogNet, Warning, "%s: Failed executing delayed RPC %ls on Object %ls, skipping RPC!", __func__, *FunctionName, *ObjectFullName)
```

<a id="sym-1324641"></a>

## FObjectReplicator::EnqueuePendingTransactionalRPCs::__anon2719126c0102::__anon2719126c0202

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2682 · function

```
FObjectReplicator::EnqueuePendingTransactionalRPCs::__anon2719126c0102::__anon2719126c0202()
```

Лямбда AST · строки 2682–2684

```
2681 Захват лямбды — []
2683 Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("Abort"))
```

<a id="sym-1324642"></a>

## FObjectReplicator::QueuePropertyRepNotify

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2737 · function

```
void FObjectReplicator::QueuePropertyRepNotify(UObject * Object,FProperty * Property,const int32 ElementIndex,TArray<uint8> & MetaData)
```

AST · строки 2737–2787

```
2743 Вызывает LLM_SCOPE_BYTAG(NetObjReplicator)
2745 Если (!Property->HasAnyPropertyFlags(CPF_RepNotify))
2747   Завершает вызов без значения
2750 Объявляет — FReceivingRepState* ReceivingRepState = RepState.IsValid() ? RepState->GetReceivingRepState() : nullptr;
2751 Если (ensureMsgf(ReceivingRepState, TEXT("FObjectReplicator::QueuePropertyRepNotifiy: No receiving RepState. Object=%s, Property=%s"), *GetPathNameSafe(Object), *Property->GetName()))
2758   Вызывает ReceivingRepState->RepNotifies.AddUnique(Property)
2760   Объявляет — UFunction* RepNotifyFunc = Object->FindFunctionChecked(Property->RepNotifyFunc);
2762   Если (RepNotifyFunc->NumParms > 0)
2764     Если (Property->ArrayDim != 1)
2767       Вызывает UE_LOGF(LogRepTraffic, Verbose, "Property %ls had ArrayDim: %d change", *Property->GetName(), ElementIndex)
2770       Объявляет — TArray< uint8 > & PropMetaData = ReceivingRepState->RepNotifyMetaData.FindOrAdd(Property);
2771       Вызывает PropMetaData.Add(ElementIndex)
2773     Иначе
2773       Если (MetaData.Num() > 0)
2782         Объявляет — TArray< uint8 > & PropMetaData = ReceivingRepState->RepNotifyMetaData.FindOrAdd(Property);
2783         Записывает в PropMetaData значение MetaData
```

<a id="sym-1324643"></a>

## FObjectReplicator::WritePropertyHeaderAndPayload

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2789 · function

```
void FObjectReplicator::WritePropertyHeaderAndPayload(UObject * Object,FProperty * Property,FNetFieldExportGroup * NetFieldExportGroup,FNetBitWriter & Bunch,FNetBitWriter & Payload) const
```

AST · строки 2789–2814

```
2797 Объявляет — const FClassNetCache* ClassCache = Connection->Driver->NetCache->GetClassNetCache(ObjectClass);
2799 Вызывает check(ClassCache)
2802 Объявляет — const FFieldNetCache * FieldCache = ClassCache->GetFromField(Property);
2804 Вызывает checkSlow(FieldCache)
2807 Вызывает check(FieldCache->FieldNetIndex <= ClassCache->GetMaxIndex())
2811 Объявляет — const int32 HeaderBits = static_cast<int64>(OwningChannel->WriteFieldHeaderAndPayload(Bunch, ClassCache, FieldCache, NetFieldExportGroup, Payload)) - Payload.GetNumBits();
2813 Вызывает NETWORK_PROFILER(GNetworkProfiler.TrackWritePropertyHeader(Property, HeaderBits, nullptr))
```

<a id="sym-1324644"></a>

## FScopedActorRoleSwap::FScopedActorRoleSwap

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2816 · function

```
FScopedActorRoleSwap::FScopedActorRoleSwap(AActor * InActor)
```

AST · строки 2816–2829

```
2817 Инициализирует — : Actor(InActor)
2819 Объявляет — const bool bShouldSwapRoles = Actor != nullptr && Actor->GetRemoteRole() == ROLE_Authority;
2821 Если (bShouldSwapRoles)
2823   Вызывает Actor->SwapRoles()
2825 Иначе
2827   Записывает в Actor значение nullptr
```

<a id="sym-1324645"></a>

## FScopedActorRoleSwap::~FScopedActorRoleSwap

Source/Runtime/Engine/Private/DataReplication.cpp, строка 2831 · function

```
FScopedActorRoleSwap::~FScopedActorRoleSwap()
```

AST · строки 2831–2837

```
2833 Если (Actor != nullptr)
2835   Вызывает Actor->SwapRoles()
```

<a id="sym-1324646"></a>

## LLM_DEFINE_TAG

Source/Runtime/Engine/Private/DataTable.cpp, строка 22 · prototype

```
LLM_DEFINE_TAG(DataTable)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1324647"></a>

## __anon714a5b1a0111::GatherDataTableForLocalization

Source/Runtime/Engine/Private/DataTable.cpp, строка 27 · function

```
void __anon714a5b1a0111::GatherDataTableForLocalization(const UObject * const Object,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

AST · строки 27–42

```
29 Объявляет — const UDataTable* const DataTable = CastChecked<UDataTable>(Object);
31 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromObject(DataTable, GatherTextFlags)
33 Если (DataTable->RowStruct)
35   Объявляет — const FString PathToObject = DataTable->GetPathName();
36   Перебор — for (const auto& Pair : DataTable->GetRowMap())
38     Объявляет — const FString PathToRow = PathToObject + TEXT(".") + Pair.Key.ToString();
39     Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromStructWithCallbacks(PathToRow, DataTable->RowStruct, Pair.Value, nullptr, GatherTextFlags)
```

<a id="sym-1324648"></a>

## UDataTable::FScopedDataTableChange::FScopedDataTableChange

Source/Runtime/Engine/Private/DataTable.cpp, строка 48 · function

```
UDataTable::FScopedDataTableChange::FScopedDataTableChange(UDataTable * InTable)
```

Границы Ctags · строки 48–56

```
51 Объявляет — UE::TScopeLock Lock(CriticalSection);
52 Объявляет — int32& Count = ScopeCount.FindOrAdd(Table);
53 Записывает в RowName значение NAME_None
55 Операция — ++Count
```

<a id="sym-1324649"></a>

## UDataTable::FScopedDataTableChange::FScopedDataTableChange

Source/Runtime/Engine/Private/DataTable.cpp, строка 58 · function

```
UDataTable::FScopedDataTableChange::FScopedDataTableChange(UDataTable * InTable,FName Row)
```

Границы Ctags · строки 58–67

```
61 Объявляет — UE::TScopeLock Lock(CriticalSection);
62 Объявляет — int32& Count = ScopeCount.FindOrAdd(Table);
65 Записывает в RowName значение Row
66 Операция — ++Count
```

<a id="sym-1324650"></a>

## UDataTable::FScopedDataTableChange::~FScopedDataTableChange

Source/Runtime/Engine/Private/DataTable.cpp, строка 69 · function

```
UDataTable::FScopedDataTableChange::~FScopedDataTableChange()
```

Границы Ctags · строки 69–79

```
71 Объявляет — UE::TScopeLock Lock(CriticalSection);
72 Объявляет — int32& Count = ScopeCount.FindChecked(Table);
73 Операция — --Count
74 Если (Count == 0)
76   Вызывает Table->HandleDataTableChanged(RowName)
77   Вызывает ScopeCount.Remove(Table)
```

<a id="sym-1324651"></a>

## UDataTable::UDataTable

Source/Runtime/Engine/Private/DataTable.cpp, строка 89 · function

```
UDataTable::UDataTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–100

```
90 Инициализирует — : Super(ObjectInitializer)
92 Записывает в bIgnoreExtraFields значение false
93 Записывает в bIgnoreMissingFields значение false
94 Записывает в bStripFromClientBuilds значение false
95 Записывает в bPreserveExistingValues значение false
97 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback AutomaticRegistrationOfLocalizationGatherer(UDataTable::StaticClass(), &GatherDataTableForLocalization);
```

<a id="sym-1324652"></a>

## UDataTable::PostEditChangeProperty

Source/Runtime/Engine/Private/DataTable.cpp, строка 103 · function

```
void UDataTable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 103–110

```
105 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
107 Ветка препроцессора — #if WITH_EDITORONLY_DATA
108   Вызывает HandleDataTableChanged()
```

<a id="sym-1324653"></a>

## UDataTable::LoadStructData

Source/Runtime/Engine/Private/DataTable.cpp, строка 113 · function

```
void UDataTable::LoadStructData(FStructuredArchiveSlot Slot)
```

AST · строки 113–156

```
115 Объявляет — int32 NumRows;
116 Объявляет — FStructuredArchiveArray Array = Slot.EnterArray(NumRows);
118 Объявляет — UScriptStruct* LoadUsingStruct = RowStruct;
119 Если (!LoadUsingStruct)
121   Если (NumRows > 0 && Slot.GetUnderlyingArchive().UseUnversionedPropertySerialization())
123     Вызывает UE_LOGF(LogDataTable, Error, "Failed to load DataTable '%ls' with %d rows. The rows can't be loaded with UnversionedPropertySerialization when the RowStruct is missing.", *GetPathName(), NumRows)
124     Вызывает Slot.GetUnderlyingArchive().SetError()
125     Завершает вызов без значения
127   Если (!HasAnyFlags(RF_ClassDefaultObject) && GetOutermost() != GetTransientPackage())
129     Вызывает UE_LOGF(LogDataTable, Warning, "Missing RowStruct while loading DataTable '%ls', NeedLoad: '%ls'!", *GetPathName(), HasAnyFlags(RF_NeedLoad) ? TEXT("true") : TEXT("false"))
131   Записывает в LoadUsingStruct значение FTableRowBase::StaticStruct()
134 Вызывает DATATABLE_CHANGE_SCOPE()
136 Вызывает RowMap.Reserve(NumRows)
137 Цикл — for (int32 RowIdx = 0; RowIdx < NumRows; RowIdx++)
139   Объявляет — FStructuredArchiveRecord RowRecord = Array.EnterElement().EnterRecord();
142   Объявляет — FName RowName;
143   Операция — RowRecord << SA_VALUE(TEXT("Name"), RowName)
146   Объявляет — uint8* RowData = (uint8*)FMemory::Malloc(LoadUsingStruct->GetStructureSize());
149   Вызывает LoadUsingStruct->InitializeStruct(RowData)
151   Вызывает LoadUsingStruct->SerializeItem(RowRecord.EnterField(TEXT("Value")), RowData, nullptr)
154   Вызывает RowMap.Add(RowName, RowData)
```

<a id="sym-1324654"></a>

## UDataTable::SaveStructData

Source/Runtime/Engine/Private/DataTable.cpp, строка 158 · function

```
void UDataTable::SaveStructData(FStructuredArchiveSlot Slot)
```

AST · строки 158–186

```
160 Объявляет — UScriptStruct* SaveUsingStruct = RowStruct;
161 Если (!SaveUsingStruct)
163   Если (!HasAnyFlags(RF_ClassDefaultObject) && GetOutermost() != GetTransientPackage())
165     Вызывает UE_LOGF(LogDataTable, Error, "Missing RowStruct while saving DataTable '%ls', NeedLoad: '%ls'!", *GetPathName(), HasAnyFlags(RF_NeedLoad) ? TEXT("true") : TEXT("false"))
167   Записывает в SaveUsingStruct значение FTableRowBase::StaticStruct()
170 Объявляет — int32 NumRows = RowMap.Num();
171 Объявляет — FStructuredArchiveArray Array = Slot.EnterArray(NumRows);
174 Цикл — for (auto RowIt = RowMap.CreateIterator(); RowIt; ++RowIt)
177   Объявляет — FName RowName = RowIt.Key();
178   Объявляет — FStructuredArchiveRecord Row = Array.EnterElement().EnterRecord();
179   Операция — Row << SA_VALUE(TEXT("Name"), RowName)
182   Объявляет — uint8* RowData = RowIt.Value();
184   Вызывает SaveUsingStruct->SerializeItem(Row.EnterField(TEXT("Value")), RowData, nullptr)
```

<a id="sym-1324655"></a>

## UDataTable::GetPreloadDependencies

Source/Runtime/Engine/Private/DataTable.cpp, строка 188 · function

```
void UDataTable::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 188–192

```
190 Вызывает Super::GetPreloadDependencies(OutDeps)
191 Вызывает OutDeps.Add(RowStruct)
```

<a id="sym-1324656"></a>

## UDataTable::OnPostDataImported

Source/Runtime/Engine/Private/DataTable.cpp, строка 194 · function

```
void UDataTable::OnPostDataImported(TArray<FString> & OutCollectedImportProblems)
```

AST · строки 194–226

```
196 Если (RowStruct)
198   Объявляет — const bool bIsNativeRowStruct = RowStruct->IsChildOf(FTableRowBase::StaticStruct());
200   Объявляет — FString DataTableTextNamespace = GetName();
201   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
202     Если (GIsEditor)
204       Записывает в DataTableTextNamespace значение TextNamespaceUtil::BuildFullNamespace(DataTableTextNamespace, TextNamespaceUtil::EnsurePackageNamespace(this), /*bAlwaysApplyPackageNamespace*/true)
208   Перебор — for (const TPair<FName, uint8*>& TableRowPair : RowMap)
210     Если (bIsNativeRowStruct)
212       Объявляет — FTableRowBase* CurRow = reinterpret_cast<FTableRowBase*>(TableRowPair.Value);
213       Вызывает CurRow->OnPostDataImport(this, TableRowPair.Key, OutCollectedImportProblems)
216     Ветка препроцессора — #if WITH_EDITOR
219       Вызывает StabilizeLocalizationKeys::StabilizeLocalizationKeysForStruct(RowStruct, TableRowPair.Value, DataTableTextNamespace, TableRowPair.Key.ToString())
```

<a id="sym-1324657"></a>

## UDataTable::HandleDataTableChanged

Source/Runtime/Engine/Private/DataTable.cpp, строка 228 · function

```
void UDataTable::HandleDataTableChanged(FName ChangedRowName)
```

AST · строки 228–265

```
230 Если (!IsValidChecked(this) || IsUnreachable() || HasAnyFlags(RF_BeginDestroyed))
233   Завершает вызов без значения
237 Если (RowStruct)
239   Объявляет — const bool bIsNativeRowStruct = RowStruct->IsChildOf(FTableRowBase::StaticStruct());
241   Если (bIsNativeRowStruct)
244     Если (ChangedRowName != NAME_None)
246       Объявляет — FTableRowBase* CurRow = reinterpret_cast<FTableRowBase*>(FindRowUnchecked(ChangedRowName));
248       Если (CurRow)
250         Вызывает CurRow->OnDataTableChanged(this, ChangedRowName)
253     Иначе
255       Перебор — for (const TPair<FName, uint8*>& TableRowPair : RowMap)
257         Объявляет — FTableRowBase* CurRow = reinterpret_cast<FTableRowBase*>(TableRowPair.Value);
258         Вызывает CurRow->OnDataTableChanged(this, TableRowPair.Key)
264 Вызывает OnDataTableChanged().Broadcast()
```

<a id="sym-1324658"></a>

## UDataTable::Serialize

Source/Runtime/Engine/Private/DataTable.cpp, строка 267 · function

```
void UDataTable::Serialize(FStructuredArchiveRecord Record)
```

AST · строки 267–298

```
269 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
270 Вызывает LLM_SCOPE_BYTAG(DataTable)
272 Ветка препроцессора — #if WITH_EDITORONLY_DATA
274   Если (BaseArchive.IsSaving() && RowStruct)
276     Записывает в RowStructName_DEPRECATED значение RowStruct->GetFName()
277     Записывает в RowStructPathName значение RowStruct->GetStructPathName()
281 Вызывает Super::Serialize(Record)
283 Если (RowStruct)
285   Вызывает RowStruct->ConditionalPreload()
288 Если (BaseArchive.IsLoading())
290   Вызывает DATATABLE_CHANGE_SCOPE()
291   Вызывает EmptyTable()
292   Вызывает LoadStructData(Record.EnterField(TEXT("Data")))
294 Иначе
294   Если (BaseArchive.IsSaving())
296     Вызывает SaveStructData(Record.EnterField(TEXT("Data")))
```

<a id="sym-1324659"></a>

## UDataTable::AddReferencedObjects

Source/Runtime/Engine/Private/DataTable.cpp, строка 300 · function

```
void UDataTable::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 300–318

```
302 Объявляет — UDataTable* This = CastChecked<UDataTable>(InThis);
305 Если (This->RowStruct != nullptr && This->RowStruct->RefLink != nullptr)
308   Перебор — for (const TPair<FName, uint8*>& Pair : This->RowMap)
310     Если (uint8* RowData = Pair.Value)
312       Вызывает Collector.AddPropertyReferencesWithStructARO(This->RowStruct, RowData, This)
317 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1324660"></a>

## UDataTable::GetResourceSizeEx

Source/Runtime/Engine/Private/DataTable.cpp, строка 320 · function

```
void UDataTable::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 320–329

```
322 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
324 Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RowMap.GetAllocatedSize())
325 Если (RowStruct)
327   Вызывает CumulativeResourceSize.AddDedicatedSystemMemoryBytes(RowMap.Num() * RowStruct->GetStructureSize())
```

<a id="sym-1324661"></a>

## UDataTable::FinishDestroy

Source/Runtime/Engine/Private/DataTable.cpp, строка 331 · function

```
void UDataTable::FinishDestroy()
```

AST · строки 331–338

```
333 Вызывает Super::FinishDestroy()
334 Если (!IsTemplate())
336   Вызывает EmptyTable()
```

<a id="sym-1324662"></a>

## UDataTable::GetRowStructPathName

Source/Runtime/Engine/Private/DataTable.cpp, строка 342 · function

```
FTopLevelAssetPath UDataTable::GetRowStructPathName() const
```

AST · строки 342–345

```
344 Возвращает (RowStruct) ? RowStruct->GetStructPathName() : RowStructPathName
```

<a id="sym-1324663"></a>

## UDataTable::GetAssetRegistryTags

Source/Runtime/Engine/Private/DataTable.cpp, строка 347 · function

```
void UDataTable::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 347–361

```
349 Если (AssetImportData)
351   Вызывает Context.AddTag( FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden) )
356 Объявляет — static const FName RowStructureTag = "RowStructure";
357 Вызывает Context.AddTag( FAssetRegistryTag(RowStructureTag, GetRowStructPathName().ToString(), FAssetRegistryTag::TT_Alphabetical) )
360 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1324664"></a>

## UDataTable::PostInitProperties

Source/Runtime/Engine/Private/DataTable.cpp, строка 363 · function

```
void UDataTable::PostInitProperties()
```

AST · строки 363–371

```
365 Если (!HasAnyFlags(RF_ClassDefaultObject))
367   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
370 Вызывает Super::PostInitProperties()
```

<a id="sym-1324665"></a>

## UDataTable::PostLoad

Source/Runtime/Engine/Private/DataTable.cpp, строка 373 · function

```
void UDataTable::PostLoad()
```

AST · строки 373–398

```
375 Вызывает Super::PostLoad()
376 Если (!ImportPath_DEPRECATED.IsEmpty() && AssetImportData)
378   Объявляет — FAssetImportInfo Info;
379   Вызывает Info.Insert(FAssetImportInfo::FSourceFile(ImportPath_DEPRECATED))
380   Записывает в AssetImportData->SourceData значение MoveTemp(Info)
382 Если (!RowStructName_DEPRECATED.IsNone())
384   Объявляет — UStruct* SavedRowStruct = RowStruct;
385   Если (!SavedRowStruct)
387     Записывает в SavedRowStruct значение FindFirstObjectSafe<UStruct>(*RowStructName_DEPRECATED.ToString())
389   Если (SavedRowStruct)
391     Записывает в RowStructPathName значение SavedRowStruct->GetStructPathName()
393   Иначе
395     Вызывает UE_LOGF(LogDataTable, Error, "Unable to resolved RowStruct PathName from serialized short name '%ls'!", *RowStructName_DEPRECATED.ToString())
```

<a id="sym-1324666"></a>

## UDataTable::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/Engine/Private/DataTable.cpp, строка 402 · function

```
void UDataTable::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 402–416

```
404 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
406 Объявляет — static const FName RowStructureTag("RowStructure");
407 Объявляет — FString TagValue = Context.GetAssetData().GetTagValueRef<FString>(RowStructureTag);
408 Если (!TagValue.IsEmpty() && FPackageName::IsShortPackageName(TagValue))
410   Объявляет — FTopLevelAssetPath PathName = UClass::TryConvertShortTypeNameToPathName<UField>(TagValue, ELogVerbosity::Warning, TEXT("UDataTable::ThreadedPostLoadAssetRegistryTagsOverride"));
411   Если (!PathName.IsNull())
413     Вызывает Context.AddTagToUpdate(FAssetRegistryTag(RowStructureTag, PathName.ToString(), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1324667"></a>

## UDataTable::IsDataValid

Source/Runtime/Engine/Private/DataTable.cpp, строка 418 · function

```
EDataValidationResult UDataTable::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 418–462

```
420 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
422 Если (RowStruct && RowStruct->IsChildOf(FTableRowBase::StaticStruct()))
424   Объявляет — FDataValidationContext RowContext(Context.WasAssetLoadedForValidation(), Context.GetValidationUsecase(), Context.GetAssociatedExternalObjects(), Context.GetMessageLogName());
425   Объявляет — int32 LastNumIssues = 0;
426   Перебор — for (const TPair<FName, uint8*>& TableRowPair : RowMap)
428     Объявляет — const FTableRowBase* CurRow = reinterpret_cast<FTableRowBase*>(TableRowPair.Value);
429     Записывает в Result значение CombineDataValidationResults(Result, CurRow->IsDataValid(RowContext))
431     Объявляет — const TArray<FDataValidationContext::FIssue>& Issues = RowContext.GetIssues();
432     Объявляет — const int32 NewNumIssues = Issues.Num();
433     Цикл — for (int32 IssueIdx = LastNumIssues; IssueIdx < NewNumIssues; ++IssueIdx)
435       Объявляет — const FDataValidationContext::FIssue& Issue = Issues[IssueIdx];
436       Если (Issue.TokenizedMessage.IsValid())
438         Объявляет — TSharedRef<FTokenizedMessage> TokenizedMessage = Issue.TokenizedMessage->Clone();
439         Вызывает TokenizedMessage->AddText(FText::Format(LOCTEXT("DataTableValidation.RowName", "[Row Name: {0}]"), FText::FromName(TableRowPair.Key)))
441         Вызывает Context.AddMessage(TokenizedMessage)
443       Иначе
445         Объявляет — const FText Message = FText::Format(LOCTEXT("DataTableValidation.RowNameWithMsg", "{0} [Row Name: {1}]"), Issue.Message, FText::FromName(TableRowPair.Key));
446         Если (Issue.Severity == EMessageSeverity::Error)
448           Вызывает Context.AddError(Message)
450         Иначе
452           Вызывает Context.AddWarning(Message)
457     Записывает в LastNumIssues значение NewNumIssues
461 Возвращает Result
```

<a id="sym-1324668"></a>

## UDataTable::GetEmptyUsingStruct

Source/Runtime/Engine/Private/DataTable.cpp, строка 465 · function

```
UScriptStruct & UDataTable::GetEmptyUsingStruct() const
```

Границы Ctags · строки 465–478

```
467 Объявляет — UScriptStruct* EmptyUsingStruct = RowStruct;
468 Если (!EmptyUsingStruct)
470   Если (!HasAnyFlags(RF_ClassDefaultObject) && GetOutermost() != GetTransientPackage())
472     Вызывает UE_LOGF(LogDataTable, Error, "Missing RowStruct while emptying DataTable '%ls', NeedLoad: '%ls'!", *GetPathName(), HasAnyFlags(RF_NeedLoad) ? TEXT("true") : TEXT("false"))
474   Записывает в EmptyUsingStruct значение FTableRowBase::StaticStruct()
477 Возвращает *EmptyUsingStruct
```

<a id="sym-1324669"></a>

## UDataTable::EmptyTable

Source/Runtime/Engine/Private/DataTable.cpp, строка 480 · function

```
void UDataTable::EmptyTable()
```

AST · строки 480–496

```
482 Вызывает DATATABLE_CHANGE_SCOPE()
484 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
487 Цикл — for (auto RowIt = RowMap.CreateIterator(); RowIt; ++RowIt)
489   Объявляет — uint8* RowData = RowIt.Value();
490   Вызывает EmptyUsingStruct.DestroyStruct(RowData)
491   Вызывает FMemory::Free(RowData)
495 Вызывает RowMap.Empty()
```

<a id="sym-1324670"></a>

## UDataTable::RemoveRow

Source/Runtime/Engine/Private/DataTable.cpp, строка 498 · function

```
void UDataTable::RemoveRow(FName RowName)
```

AST · строки 498–503

```
500 Вызывает DATATABLE_CHANGE_SCOPE_SINGLE_ROW(RowName)
502 Вызывает RemoveRowInternal(RowName)
```

<a id="sym-1324671"></a>

## UDataTable::RemoveRowInternal

Source/Runtime/Engine/Private/DataTable.cpp, строка 505 · function

```
void UDataTable::RemoveRowInternal(FName RowName)
```

AST · строки 505–517

```
507 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
509 Объявляет — uint8* RowData = nullptr;
510 Вызывает RowMap.RemoveAndCopyValue(RowName, RowData)
512 Если (RowData)
514   Вызывает EmptyUsingStruct.DestroyStruct(RowData)
515   Вызывает FMemory::Free(RowData)
```

<a id="sym-1324672"></a>

## UDataTable::AddRow

Source/Runtime/Engine/Private/DataTable.cpp, строка 519 · function

```
void UDataTable::AddRow(FName RowName,const FTableRowBase & RowData)
```

AST · строки 519–535

```
521 Вызывает DATATABLE_CHANGE_SCOPE_SINGLE_ROW(RowName)
523 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
526 Вызывает RemoveRowInternal(RowName)
528 Объявляет — uint8* NewRawRowData = (uint8*)FMemory::Malloc(EmptyUsingStruct.GetStructureSize());
530 Вызывает EmptyUsingStruct.InitializeStruct(NewRawRowData)
531 Вызывает EmptyUsingStruct.CopyScriptStruct(NewRawRowData, &RowData)
534 Вызывает AddRowInternal(RowName, NewRawRowData)
```

<a id="sym-1324673"></a>

## UDataTable::AddRow

Source/Runtime/Engine/Private/DataTable.cpp, строка 537 · function

```
void UDataTable::AddRow(FName RowName,const uint8 * RowData,const UScriptStruct * RowType)
```

AST · строки 537–555

```
539 Вызывает DATATABLE_CHANGE_SCOPE_SINGLE_ROW(RowName)
541 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
543 Вызывает checkf(RowType == &EmptyUsingStruct, TEXT("AddRow called with an incompatible row type! Got '%s', but expected '%s'"), *RowType->GetPathName(), *EmptyUsingStruct.GetPathName())
546 Вызывает RemoveRowInternal(RowName)
548 Объявляет — uint8* NewRawRowData = (uint8*)FMemory::Malloc(EmptyUsingStruct.GetStructureSize());
550 Вызывает EmptyUsingStruct.InitializeStruct(NewRawRowData)
551 Вызывает EmptyUsingStruct.CopyScriptStruct(NewRawRowData, RowData)
554 Вызывает AddRowInternal(RowName, NewRawRowData)
```

<a id="sym-1324674"></a>

## UDataTable::AddRowInternal

Source/Runtime/Engine/Private/DataTable.cpp, строка 557 · function

```
void UDataTable::AddRowInternal(FName RowName,uint8 * RowData)
```

Передаёт управление RowMap.Add с аргументами RowName, RowData. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает RowMap.Add(RowName, RowData)
```

<a id="sym-1324675"></a>

## UDataTable::FindTableProperty

Source/Runtime/Engine/Private/DataTable.cpp, строка 563 · function

```
FProperty * UDataTable::FindTableProperty(const FName & PropertyName) const
```

AST · строки 563–590

```
565 Объявляет — FProperty* Property = nullptr;
567 Если (RowStruct)
569   Записывает в Property значение RowStruct->FindPropertyByName(PropertyName)
570   Если (Property == nullptr && RowStruct->IsA<UUserDefinedStruct>())
572     Объявляет — const FString PropertyNameStr = PropertyName.ToString();
574     Цикл — for (TFieldIterator<FProperty> It(RowStruct); It; ++It)
576       Если (PropertyNameStr == RowStruct->GetAuthoredNameForField(*It))
578         Записывает в Property значение *It
579         Выходит из ближайшего цикла или switch — break;
583   Если (!DataTableUtils::IsSupportedTableProperty(Property))
585     Записывает в Property значение nullptr
589 Возвращает Property
```

<a id="sym-1324676"></a>

## UDataTable::CleanBeforeStructChange

Source/Runtime/Engine/Private/DataTable.cpp, строка 594 · function

```
void UDataTable::CleanBeforeStructChange()
```

AST · строки 594–627

```
596 Если (RowsSerializedWithTags.Num() > 0)
599   Вызывает EmptyTable()
601 Иначе
603   Вызывает RowsSerializedWithTags.Reset()
604   Вызывает TemporarilyReferencedObjects.Empty()
606   Операция — class FRawStructWriter : public FObjectWriter { TSet<TObjectPtr<UObject>>& TemporarilyReferencedObjects; public: FRawStructWriter(TArray<uint8>& InBytes, TSet<TObjectPtr<UObject>>& InTemporarilyReferencedObjects) : FObjectWriter(InBytes), TemporarilyReferencedObjects(InTemporarilyReferencedObjects) {} virtual FArchive& operator<<(class UObject*& Res) override { FObjectWriter::operator<<(Res); TemporarilyReferencedObjects.Add(Res); return *this; } }
620   Объявляет — FRawStructWriter MemoryWriter(RowsSerializedWithTags, TemporarilyReferencedObjects);
621   Вызывает SaveStructData(FStructuredArchiveFromArchive(MemoryWriter).GetSlot())
624   Вызывает EmptyTable()
625   Вызывает Modify()
```

<a id="sym-1324677"></a>

## UDataTable::CleanBeforeStructChange::FRawStructWriter::FRawStructWriter

Source/Runtime/Engine/Private/DataTable.cpp, строка 610 · function

```
UDataTable::CleanBeforeStructChange::FRawStructWriter::FRawStructWriter(TArray<uint8> & InBytes,TSet<TObjectPtr<UObject>> & InTemporarilyReferencedObjects)
```

AST · строки 610–611

```
611 Инициализирует — : FObjectWriter(InBytes), TemporarilyReferencedObjects(InTemporarilyReferencedObjects)
611 Пустое тело функции.
```

<a id="sym-1324678"></a>

## UDataTable::CleanBeforeStructChange::FRawStructWriter::operator <<

Source/Runtime/Engine/Private/DataTable.cpp, строка 612 · function

```
FArchive & UDataTable::CleanBeforeStructChange::FRawStructWriter::operator <<(class UObject * & Res)
```

Границы Ctags · строки 612–617

```
614 Вызывает FObjectWriter::operator<<(Res)
615 Вызывает TemporarilyReferencedObjects.Add(Res)
616 Возвращает *this
```

<a id="sym-1324679"></a>

## UDataTable::RestoreAfterStructChange

Source/Runtime/Engine/Private/DataTable.cpp, строка 629 · function

```
void UDataTable::RestoreAfterStructChange()
```

AST · строки 629–654

```
631 Вызывает DATATABLE_CHANGE_SCOPE()
633 Вызывает EmptyTable()
635 Операция — class FRawStructReader : public FObjectReader { public: FRawStructReader(TArray<uint8>& InBytes) : FObjectReader(InBytes) {} virtual FArchive& operator<<(class UObject*& Res) override { UObject* Object = nullptr; FObjectReader::operator<<(Object); FWeakObjectPtr WeakObjectPtr = Object; Res = WeakObjectPtr.Get(); return *this; } }
649 Объявляет — FRawStructReader MemoryReader(RowsSerializedWithTags);
650 Вызывает LoadStructData(FStructuredArchiveFromArchive(MemoryReader).GetSlot())
652 Вызывает TemporarilyReferencedObjects.Empty()
653 Вызывает RowsSerializedWithTags.Empty()
```

<a id="sym-1324680"></a>

## UDataTable::RestoreAfterStructChange::FRawStructReader::FRawStructReader

Source/Runtime/Engine/Private/DataTable.cpp, строка 638 · function

```
UDataTable::RestoreAfterStructChange::FRawStructReader::FRawStructReader(TArray<uint8> & InBytes)
```

AST · строки 638–638

```
638 Инициализирует — : FObjectReader(InBytes)
638 Пустое тело функции.
```

<a id="sym-1324681"></a>

## UDataTable::RestoreAfterStructChange::FRawStructReader::operator <<

Source/Runtime/Engine/Private/DataTable.cpp, строка 639 · function

```
FArchive & UDataTable::RestoreAfterStructChange::FRawStructReader::operator <<(class UObject * & Res)
```

Границы Ctags · строки 639–646

```
641 Объявляет — UObject* Object = nullptr;
642 Вызывает FObjectReader::operator<<(Object)
643 Объявляет — FWeakObjectPtr WeakObjectPtr = Object;
644 Записывает в Res значение WeakObjectPtr.Get()
645 Возвращает *this
```

<a id="sym-1324682"></a>

## UDataTable::GetTableAsString

Source/Runtime/Engine/Private/DataTable.cpp, строка 656 · function

```
FString UDataTable::GetTableAsString(const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 656–702

```
658 Объявляет — FString Result;
660 Если (RowStruct != nullptr)
662   Обновляет Result операцией += с FString::Printf(TEXT("Using RowStruct: %s\n\n"), *RowStruct->GetPathName())
665   Объявляет — TArray<FProperty*> StructProps;
666   Цикл — for (TFieldIterator<FProperty> It(RowStruct); It; ++It)
668     Объявляет — FProperty* Prop = *It;
669     Вызывает check(Prop != nullptr)
670     Вызывает StructProps.Add(Prop)
674   Обновляет Result операцией += с TEXT("---")
675   Цикл — for (int32 PropIdx=0; PropIdx<StructProps.Num(); PropIdx++)
677     Обновляет Result операцией += с TEXT(",")
678     Обновляет Result операцией += с StructProps[PropIdx]->GetName()
680   Обновляет Result операцией += с TEXT("\n")
683   Цикл — for ( auto RowIt = RowMap.CreateConstIterator(); RowIt; ++RowIt )
685     Объявляет — FName RowName = RowIt.Key();
686     Обновляет Result операцией += с RowName.ToString()
688     Объявляет — uint8* RowData = RowIt.Value();
689     Цикл — for(int32 PropIdx=0; PropIdx<StructProps.Num(); PropIdx++)
691       Обновляет Result операцией += с TEXT(",")
692       Обновляет Result операцией += с DataTableUtils::GetPropertyValueAsString(StructProps[PropIdx], RowData, InDTExportFlags)
694     Обновляет Result операцией += с TEXT("\n")
697 Иначе
699   Обновляет Result операцией += с FString("Missing RowStruct!\n")
701 Возвращает Result
```

<a id="sym-1324683"></a>

## UDataTable::GetTableAsCSV

Source/Runtime/Engine/Private/DataTable.cpp, строка 704 · function

```
FString UDataTable::GetTableAsCSV(const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 704–712

```
706 Объявляет — FString Result;
707 Если (!FDataTableExporterCSV(InDTExportFlags, Result).WriteTable(*this))
709   Записывает в Result значение TEXT("Missing RowStruct!\n")
711 Возвращает Result
```

<a id="sym-1324684"></a>

## UDataTable::GetTableAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 714 · function

```
FString UDataTable::GetTableAsJSON(const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 714–722

```
716 Объявляет — FString Result;
717 Если (!FDataTableExporterJSON(InDTExportFlags, Result).WriteTable(*this))
719   Записывает в Result значение TEXT("Missing RowStruct!\n")
721 Возвращает Result
```

<a id="sym-1324685"></a>

## UDataTable::WriteRowAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 725 · function

```
bool UDataTable::WriteRowAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const void * RowData,const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 725–728

```
727 Возвращает TDataTableExporterJSON<CharType>(InDTExportFlags, JsonWriter).WriteRow(RowStruct, RowData)
```

<a id="sym-1324686"></a>

## UDataTable::WriteRowAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 730 · prototype

```
bool UDataTable::WriteRowAsJSON(const TSharedRef<TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>>> & JsonWriter,const void * RowData,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324687"></a>

## UDataTable::WriteRowAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 731 · prototype

```
bool UDataTable::WriteRowAsJSON(const TSharedRef<TJsonWriter<ANSICHAR,TPrettyJsonPrintPolicy<ANSICHAR>>> & JsonWriter,const void * RowData,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324688"></a>

## UDataTable::CopyImportOptions

Source/Runtime/Engine/Private/DataTable.cpp, строка 733 · function

```
bool UDataTable::CopyImportOptions(UDataTable * SourceTable)
```

AST · строки 733–760

```
736 Если (!SourceTable || !ensure(RowMap.Num() == 0))
738   Возвращает false
741 Записывает в bStripFromClientBuilds значение SourceTable->bStripFromClientBuilds
742 Записывает в bIgnoreExtraFields значение SourceTable->bIgnoreExtraFields
743 Записывает в bIgnoreMissingFields значение SourceTable->bIgnoreMissingFields
744 Записывает в bPreserveExistingValues значение SourceTable->bPreserveExistingValues
745 Записывает в ImportKeyField значение SourceTable->ImportKeyField
746 Записывает в RowStruct значение SourceTable->RowStruct
748 Если (RowStruct)
750   Записывает в RowStructName_DEPRECATED значение RowStruct->GetFName()
751   Записывает в RowStructPathName значение RowStruct->GetStructPathName()
754 Если (SourceTable->AssetImportData)
756   Записывает в AssetImportData->SourceData значение SourceTable->AssetImportData->SourceData
759 Возвращает true
```

<a id="sym-1324689"></a>

## UDataTable::WriteTableAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 763 · function

```
bool UDataTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 763–766

```
765 Возвращает TDataTableExporterJSON<CharType>(InDTExportFlags, JsonWriter).WriteTable(*this)
```

<a id="sym-1324690"></a>

## UDataTable::WriteTableAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 768 · prototype

```
bool UDataTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324691"></a>

## UDataTable::WriteTableAsJSON

Source/Runtime/Engine/Private/DataTable.cpp, строка 769 · prototype

```
bool UDataTable::WriteTableAsJSON(const TSharedRef<TJsonWriter<ANSICHAR,TPrettyJsonPrintPolicy<ANSICHAR>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324692"></a>

## UDataTable::WriteTableAsJSONObject

Source/Runtime/Engine/Private/DataTable.cpp, строка 772 · function

```
bool UDataTable::WriteTableAsJSONObject(const TSharedRef<TJsonWriter<CharType,TPrettyJsonPrintPolicy<CharType>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 772–775

```
774 Возвращает TDataTableExporterJSON<CharType>(InDTExportFlags, JsonWriter).WriteTableAsObject(*this)
```

<a id="sym-1324693"></a>

## UDataTable::WriteTableAsJSONObject

Source/Runtime/Engine/Private/DataTable.cpp, строка 777 · prototype

```
bool UDataTable::WriteTableAsJSONObject(const TSharedRef<TJsonWriter<TCHAR,TPrettyJsonPrintPolicy<TCHAR>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324694"></a>

## UDataTable::WriteTableAsJSONObject

Source/Runtime/Engine/Private/DataTable.cpp, строка 778 · prototype

```
bool UDataTable::WriteTableAsJSONObject(const TSharedRef<TJsonWriter<ANSICHAR,TPrettyJsonPrintPolicy<ANSICHAR>>> & JsonWriter,const EDataTableExportFlags InDTExportFlags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1324695"></a>

## UDataTable::GetTablePropertyArray

Source/Runtime/Engine/Private/DataTable.cpp, строка 781 · function

```
TArray<FProperty * > UDataTable::GetTablePropertyArray(const TArray<const TCHAR * > & Cells,UStruct * InRowStruct,TArray<FString> & OutProblems,int32 KeyColumn)
```

AST · строки 781–876

```
783 Объявляет — TArray<FProperty*> ColumnProps;
786 Объявляет — TArray<FName> ExpectedPropNames = DataTableUtils::GetStructPropertyNames(InRowStruct);
789 Если (Cells.Num() > 1)
791   Вызывает ColumnProps.AddZeroed( Cells.Num() )
794   Объявляет — TArray<FString> TempPropertyImportNames;
795   Цикл — for (int32 ColIdx = 0; ColIdx < Cells.Num(); ++ColIdx)
797     Если (ColIdx == KeyColumn)
799       Переходит к следующей итерации — continue;
802     Объявляет — const TCHAR* ColumnValue = Cells[ColIdx];
804     Объявляет — FName PropName = DataTableUtils::MakeValidName(ColumnValue);
805     Если (PropName == NAME_None)
807       Вызывает OutProblems.Add(FString::Printf(TEXT("Missing name for column %d."), ColIdx))
809     Иначе
811       Объявляет — FProperty* ColumnProp = FindFProperty<FProperty>(InRowStruct, PropName);
813       Цикл — for (TFieldIterator<FProperty> It(InRowStruct); It && !ColumnProp; ++It)
815         Вызывает DataTableUtils::GetPropertyImportNames(*It, TempPropertyImportNames)
816         Записывает в ColumnProp значение TempPropertyImportNames.Contains(ColumnValue) ? *It : nullptr
820       Если (ColumnProp == nullptr)
822         Если (!bIgnoreExtraFields)
824           Вызывает OutProblems.Add(FString::Printf(TEXT("Cannot find Property for column '%s' in struct '%s'."), *PropName.ToString(), *InRowStruct->GetName()))
828       Иначе
831         Если (ColumnProps.Contains(ColumnProp))
833           Вызывает OutProblems.Add(FString::Printf(TEXT("Duplicate column '%s'."), *ColumnProp->GetName()))
836         Иначе
836           Если ( !DataTableUtils::IsSupportedTableProperty(ColumnProp) )
838             Вызывает OutProblems.Add(FString::Printf(TEXT("Unsupported Property type for struct member '%s'."), *ColumnProp->GetName()))
841           Иначе
843             Записывает в ColumnProps[ColIdx] значение ColumnProp
847         Вызывает ExpectedPropNames.Remove(ColumnProp->GetFName())
853 Если (!bIgnoreMissingFields)
856   Цикл — for (int32 PropIdx = 0; PropIdx < ExpectedPropNames.Num(); PropIdx++)
858     Объявляет — const FProperty* const ColumnProp = FindFProperty<FProperty>(InRowStruct, ExpectedPropNames[PropIdx]);
860     Ветка препроцессора — #if WITH_EDITOR
863       Объявляет — static const FName DataTableImportOptionalMetadataKey("DataTableImportOptional");
864       Если (ColumnProp->HasMetaData(DataTableImportOptionalMetadataKey))
866         Переходит к следующей итерации — continue;
870     Объявляет — const FString DisplayName = DataTableUtils::GetPropertyExportName(ColumnProp);
871     Вызывает OutProblems.Add(FString::Printf(TEXT("Expected column '%s' not found in input."), *DisplayName))
875 Возвращает ColumnProps
```

<a id="sym-1324696"></a>

## UDataTable::CreateTableFromCSVString

Source/Runtime/Engine/Private/DataTable.cpp, строка 878 · function

```
TArray<FString> UDataTable::CreateTableFromCSVString(const FString & InString)
```

AST · строки 878–889

```
880 Вызывает DATATABLE_CHANGE_SCOPE()
883 Объявляет — TArray<FString> OutProblems;
885 Вызывает FDataTableImporterCSV(*this, InString, OutProblems).ReadTable()
886 Вызывает OnPostDataImported(OutProblems)
888 Возвращает OutProblems
```

<a id="sym-1324697"></a>

## UDataTable::CreateTableFromJSONString

Source/Runtime/Engine/Private/DataTable.cpp, строка 891 · function

```
TArray<FString> UDataTable::CreateTableFromJSONString(const FString & InString)
```

AST · строки 891–902

```
893 Вызывает DATATABLE_CHANGE_SCOPE()
896 Объявляет — TArray<FString> OutProblems;
898 Вызывает FDataTableImporterJSON(*this, InString, OutProblems).ReadTable()
899 Вызывает OnPostDataImported(OutProblems)
901 Возвращает OutProblems
```

<a id="sym-1324698"></a>

## UDataTable::CreateTableFromOtherTable

Source/Runtime/Engine/Private/DataTable.cpp, строка 904 · function

```
TArray<FString> UDataTable::CreateTableFromOtherTable(const UDataTable * InTable)
```

AST · строки 904–937

```
906 Вызывает DATATABLE_CHANGE_SCOPE()
909 Объявляет — TArray<FString> OutProblems;
911 Если (InTable == nullptr)
913   Вызывает OutProblems.Add(TEXT("No input table provided"))
914   Возвращает OutProblems
917 Если (RowStruct && RowMap.Num() > 0)
919   Вызывает EmptyTable()
922 Записывает в RowStruct значение InTable->RowStruct
925 Объявляет — TMap<FName, uint8*> InRowMapCopy = InTable->GetRowMap();
927 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
928 Цикл — for (TMap<FName, uint8*>::TConstIterator RowMapIter(InRowMapCopy.CreateConstIterator()); RowMapIter; ++RowMapIter)
930   Объявляет — uint8* NewRawRowData = (uint8*)FMemory::Malloc(EmptyUsingStruct.GetStructureSize());
931   Вызывает EmptyUsingStruct.InitializeStruct(NewRawRowData)
932   Вызывает EmptyUsingStruct.CopyScriptStruct(NewRawRowData, RowMapIter.Value())
933   Вызывает RowMap.Add(RowMapIter.Key(), NewRawRowData)
936 Возвращает OutProblems
```

<a id="sym-1324699"></a>

## UDataTable::CreateTableFromRawData

Source/Runtime/Engine/Private/DataTable.cpp, строка 939 · function

```
TArray<FString> UDataTable::CreateTableFromRawData(TMap<FName,const uint8 * > & DataMap,UScriptStruct * InRowStruct)
```

AST · строки 939–969

```
941 Вызывает DATATABLE_CHANGE_SCOPE()
944 Объявляет — TArray<FString> OutProblems;
946 Если (InRowStruct == nullptr)
948   Вызывает OutProblems.Add(TEXT("No input struct provided"))
949   Возвращает OutProblems
952 Если (RowStruct && RowMap.Num() > 0)
954   Вызывает EmptyTable()
957 Записывает в RowStruct значение InRowStruct
959 Объявляет — UScriptStruct& EmptyUsingStruct = GetEmptyUsingStruct();
960 Цикл — for (TMap<FName, const uint8*>::TConstIterator RowMapIter(DataMap.CreateConstIterator()); RowMapIter; ++RowMapIter)
962   Объявляет — uint8* NewRawRowData = static_cast<uint8*>(FMemory::Malloc(EmptyUsingStruct.GetStructureSize()));
963   Вызывает EmptyUsingStruct.InitializeStruct(NewRawRowData)
964   Вызывает EmptyUsingStruct.CopyScriptStruct(NewRawRowData, RowMapIter.Value())
965   Вызывает RowMap.Add(RowMapIter.Key(), NewRawRowData)
968 Возвращает OutProblems
```

<a id="sym-1324700"></a>

## UDataTable::GetColumnTitles

Source/Runtime/Engine/Private/DataTable.cpp, строка 973 · function

```
TArray<FString> UDataTable::GetColumnTitles() const
```

AST · строки 973–988

```
975 Объявляет — TArray<FString> Result;
976 Вызывает Result.Add(TEXT("Name"))
977 Если (RowStruct)
979   Цикл — for (TFieldIterator<FProperty> It(RowStruct); It; ++It)
981     Объявляет — FProperty* Prop = *It;
982     Вызывает check(Prop != nullptr)
983     Объявляет — const FString DisplayName = DataTableUtils::GetPropertyExportName(Prop);
984     Вызывает Result.Add(DisplayName)
987 Возвращает Result
```

<a id="sym-1324701"></a>

## UDataTable::GetUniqueColumnTitles

Source/Runtime/Engine/Private/DataTable.cpp, строка 990 · function

```
TArray<FString> UDataTable::GetUniqueColumnTitles() const
```

AST · строки 990–1005

```
992 Объявляет — TArray<FString> Result;
993 Вызывает Result.Add(TEXT("Name"))
994 Если (RowStruct)
996   Цикл — for (TFieldIterator<FProperty> It(RowStruct); It; ++It)
998     Объявляет — FProperty* Prop = *It;
999     Вызывает check(Prop != nullptr)
1000     Объявляет — const FString DisplayName = Prop->GetName();
1001     Вызывает Result.Add(DisplayName)
1004 Возвращает Result
```

<a id="sym-1324702"></a>

## UDataTable::GetTableData

Source/Runtime/Engine/Private/DataTable.cpp, строка 1007 · function

```
TArray<TArray<FString>> UDataTable::GetTableData(const EDataTableExportFlags InDTExportFlags) const
```

AST · строки 1007–1041

```
1009 Объявляет — TArray< TArray<FString> > Result;
1011 Вызывает Result.Add(GetColumnTitles())
1014 Объявляет — TArray<FProperty*> StructProps;
1015 Если (RowStruct)
1017   Цикл — for (TFieldIterator<FProperty> It(RowStruct); It; ++It)
1019     Объявляет — FProperty* Prop = *It;
1020     Вызывает check(Prop != nullptr)
1021     Вызывает StructProps.Add(Prop)
1026 Цикл — for ( auto RowIt = RowMap.CreateConstIterator(); RowIt; ++RowIt )
1028   Объявляет — TArray<FString> RowResult;
1029   Объявляет — FName RowName = RowIt.Key();
1030   Вызывает RowResult.Add(RowName.ToString())
1032   Объявляет — uint8* RowData = RowIt.Value();
1033   Цикл — for(int32 PropIdx=0; PropIdx<StructProps.Num(); PropIdx++)
1035     Вызывает RowResult.Add(DataTableUtils::GetPropertyValueAsString(StructProps[PropIdx], RowData, InDTExportFlags))
1037   Вызывает Result.Add(RowResult)
1039 Возвращает Result
```

<a id="sym-1324703"></a>

## UDataTable::GetRowNames

Source/Runtime/Engine/Private/DataTable.cpp, строка 1045 · function

```
TArray<FName> UDataTable::GetRowNames() const
```

AST · строки 1045–1050

```
1047 Объявляет — TArray<FName> Keys;
1048 Вызывает RowMap.GetKeys(Keys)
1049 Возвращает Keys
```

<a id="sym-1324704"></a>

## UDataTable::CommonTypeCheck

Source/Runtime/Engine/Private/DataTable.cpp, строка 1052 · function

```
bool UDataTable::CommonTypeCheck(UScriptStruct * Type,const TCHAR * MethodName,const TCHAR * ContextString) const
```

AST · строки 1052–1066

```
1054 Если (RowStruct == nullptr)
1056   Вызывает UE_LOGF(LogDataTable, Error, "%ls : DataTable '%ls' has no RowStruct specified (%ls).", MethodName, *GetPathName(), ContextString)
1057   Возвращает false
1059 Иначе
1059   Если (!RowStruct->IsChildOf(Type))
1061     Вызывает UE_LOGF(LogDataTable, Error, "%ls : Incorrect type specified for DataTable '%ls' (%ls).", MethodName, *GetPathName(), ContextString)
1062     Возвращает false
1065 Возвращает true
```

<a id="sym-1324705"></a>

## UDataTable::FindRowInternal

Source/Runtime/Engine/Private/DataTable.cpp, строка 1068 · function

```
uint8 * UDataTable::FindRowInternal(UScriptStruct * Type,FName RowName,const TCHAR * ContextString,bool bWarnIfRowMissing) const
```

AST · строки 1068–1103

```
1071 Если (RowStruct == nullptr)
1073   Вызывает UE_LOGF(LogDataTable, Error, "UDataTable::FindRow : '%ls' specified no row for DataTable '%ls'.", ContextString, *GetPathName())
1074   Возвращает nullptr
1077 Если (!RowStruct->IsChildOf(Type))
1079   Вызывает UE_CLOGF(bWarnIfRowMissing, LogDataTable, Error, "UDataTable::FindRow : '%ls' specified incorrect type for DataTable '%ls'.", ContextString, *GetPathName())
1080   Возвращает nullptr
1083 Если (RowName.IsNone())
1085   Вызывает UE_CLOGF(bWarnIfRowMissing, LogDataTable, Warning, "UDataTable::FindRow : '%ls' requested invalid row 'None' from DataTable '%ls'.", ContextString, *GetPathName())
1086   Возвращает nullptr
1089 Объявляет — uint8* const* RowDataPtr = GetRowMap().Find(RowName);
1090 Если (RowDataPtr == nullptr)
1092   Если (bWarnIfRowMissing)
1094     Вызывает UE_LOGF(LogDataTable, Warning, "UDataTable::FindRow : '%ls' requested row '%ls' not in DataTable '%ls'.", ContextString, *RowName.ToString(), *GetPathName())
1096   Возвращает nullptr
1099 Объявляет — uint8* RowData = *RowDataPtr;
1100 Вызывает check(RowData)
1102 Возвращает RowData
```

<a id="sym-1324706"></a>

## FDataTableRowHandle::operator ==

Source/Runtime/Engine/Private/DataTable.cpp, строка 1105 · function

```
bool FDataTableRowHandle::operator ==(FDataTableRowHandle const & Other) const
```

AST · строки 1105–1108

```
1107 Возвращает DataTable == Other.DataTable && RowName == Other.RowName
```

<a id="sym-1324707"></a>

## FDataTableRowHandle::operator !=

Source/Runtime/Engine/Private/DataTable.cpp, строка 1110 · function

```
bool FDataTableRowHandle::operator !=(FDataTableRowHandle const & Other) const
```

AST · строки 1110–1113

```
1112 Возвращает DataTable != Other.DataTable || RowName != Other.RowName
```

<a id="sym-1324708"></a>

## FDataTableRowHandle::PostSerialize

Source/Runtime/Engine/Private/DataTable.cpp, строка 1115 · function

```
void FDataTableRowHandle::PostSerialize(const FArchive & Ar)
```

AST · строки 1115–1122

```
1117 Если (Ar.IsSaving() && !IsNull() && DataTable)
1120   Вызывает Ar.MarkSearchableName(DataTable, RowName)
```

<a id="sym-1324709"></a>

## FDataTableCategoryHandle::operator ==

Source/Runtime/Engine/Private/DataTable.cpp, строка 1124 · function

```
bool FDataTableCategoryHandle::operator ==(FDataTableCategoryHandle const & Other) const
```

AST · строки 1124–1127

```
1126 Возвращает DataTable == Other.DataTable && ColumnName == Other.ColumnName && RowContents == Other.RowContents
```

<a id="sym-1324710"></a>

## FDataTableCategoryHandle::operator !=

Source/Runtime/Engine/Private/DataTable.cpp, строка 1129 · function

```
bool FDataTableCategoryHandle::operator !=(FDataTableCategoryHandle const & Other) const
```

AST · строки 1129–1132

```
1131 Возвращает DataTable != Other.DataTable || ColumnName != Other.ColumnName || RowContents != Other.RowContents
```

<a id="sym-1324711"></a>

## FDataTableExporterCSV::FDataTableExporterCSV

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 9 · function

```
FDataTableExporterCSV::FDataTableExporterCSV(const EDataTableExportFlags InDTExportFlags,FString & OutExportText)
```

AST · строки 9–13

```
10 Инициализирует — : DTExportFlags(InDTExportFlags) , ExportedText(OutExportText)
12 Пустое тело функции.
```

<a id="sym-1324712"></a>

## FDataTableExporterCSV::~FDataTableExporterCSV

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 15 · function

```
FDataTableExporterCSV::~FDataTableExporterCSV()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1324713"></a>

## FDataTableExporterCSV::WriteTable

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 19 · function

```
bool FDataTableExporterCSV::WriteTable(const UDataTable & InDataTable)
```

AST · строки 19–72

```
21 Если (!InDataTable.RowStruct)
23   Возвращает false
27 Объявляет — FString ImportKeyField;
28 Если (!InDataTable.ImportKeyField.IsEmpty())
31   Записывает в ImportKeyField значение InDataTable.ImportKeyField
32   Обновляет ExportedText операцией += с ImportKeyField
34 Иначе
36   Обновляет ExportedText операцией += с TEXT("---")
39 Объявляет — FProperty* SkipProperty = nullptr;
40 Цикл — for (TFieldIterator<FProperty> It(InDataTable.RowStruct); It; ++It)
42   Объявляет — FProperty* BaseProp = *It;
43   Вызывает check(BaseProp)
45   Объявляет — FString ColumnHeader = DataTableUtils::GetPropertyExportName(BaseProp, DTExportFlags);
47   Если (ColumnHeader == ImportKeyField)
50     Записывает в SkipProperty значение BaseProp
51     Переходит к следующей итерации — continue;
54   Обновляет ExportedText операцией += с TEXT(",")
55   Обновляет ExportedText операцией += с ColumnHeader
57 Обновляет ExportedText операцией += с TEXT("\n")
60 Цикл — for (auto RowIt = InDataTable.GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
62   Объявляет — FName RowName = RowIt.Key();
63   Обновляет ExportedText операцией += с RowName.ToString()
65   Объявляет — uint8* RowData = RowIt.Value();
66   Вызывает WriteRow(InDataTable.RowStruct, RowData, SkipProperty)
68   Обновляет ExportedText операцией += с TEXT("\n")
71 Возвращает true
```

<a id="sym-1324714"></a>

## FDataTableExporterCSV::WriteRow

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 74 · function

```
bool FDataTableExporterCSV::WriteRow(const UScriptStruct * InRowStruct,const void * InRowData,const FProperty * SkipProperty)
```

AST · строки 74–96

```
76 Если (!InRowStruct)
78   Возвращает false
81 Цикл — for (TFieldIterator<FProperty> It(InRowStruct); It; ++It)
83   Объявляет — FProperty* BaseProp = *It;
84   Вызывает check(BaseProp)
86   Если (BaseProp == SkipProperty)
88     Переходит к следующей итерации — continue;
91   Объявляет — const void* Data = BaseProp->ContainerPtrToValuePtr<void>(InRowData, 0);
92   Вызывает WriteStructEntry(InRowData, BaseProp, Data)
95 Возвращает true
```

<a id="sym-1324715"></a>

## FDataTableExporterCSV::WriteStructEntry

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 98 · function

```
bool FDataTableExporterCSV::WriteStructEntry(const void * InRowData,FProperty * InProperty,const void * InPropertyData)
```

AST · строки 98–108

```
100 Обновляет ExportedText операцией += с TEXT(",")
102 Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsString(InProperty, (uint8*)InRowData, DTExportFlags);
103 Обновляет ExportedText операцией += с TEXT("\"")
104 Обновляет ExportedText операцией += с PropertyValue.Replace(TEXT("\""), TEXT("\"\""))
105 Обновляет ExportedText операцией += с TEXT("\"")
107 Возвращает true
```

<a id="sym-1324716"></a>

## FDataTableImporterCSV::FDataTableImporterCSV

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 114 · function

```
FDataTableImporterCSV::FDataTableImporterCSV(UDataTable & InDataTable,FString InCSVData,TArray<FString> & OutProblems)
```

AST · строки 114–119

```
115 Инициализирует — : DataTable(&InDataTable) , CSVData(MoveTemp(InCSVData)) , ImportProblems(OutProblems)
118 Пустое тело функции.
```

<a id="sym-1324717"></a>

## FDataTableImporterCSV::~FDataTableImporterCSV

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 121 · function

```
FDataTableImporterCSV::~FDataTableImporterCSV()
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-1324718"></a>

## FDataTableImporterCSV::ReadTable

Source/Runtime/Engine/Private/DataTableCSV.cpp, строка 125 · function

```
bool FDataTableImporterCSV::ReadTable()
```

AST · строки 125–276

```
127 Если (CSVData.IsEmpty())
129   Вызывает ImportProblems.Add(TEXT("Input data is empty."))
130   Возвращает false
134 Если (!DataTable->RowStruct)
136   Вызывает ImportProblems.Add(TEXT("No RowStruct specified."))
137   Возвращает false
140 Объявляет — const FCsvParser Parser(CSVData);
141 Объявляет — const auto& Rows = Parser.GetRows();
144 Если (Rows.Num() < 1)
146   Вызывает ImportProblems.Add(TEXT("Too few rows (there must be at least a header row)."))
147   Возвращает false
151 Объявляет — int32 KeyColumn = 0;
152 Если (!DataTable->ImportKeyField.IsEmpty())
155   Цикл — for (int32 ColIdx = 0; ColIdx < Rows[0].Num(); ++ColIdx)
157     Объявляет — const TCHAR* ColumnValue = Rows[0][ColIdx];
158     Если (DataTable->ImportKeyField == FString(ColumnValue))
160       Записывает в KeyColumn значение ColIdx
161       Выходит из ближайшего цикла или switch — break;
166 Объявляет — TArray<FProperty*> ColumnProps = DataTable->GetTablePropertyArray(Rows[0], DataTable->RowStruct, ImportProblems, KeyColumn);
169 Если (!DataTable->bPreserveExistingValues)
171   Вызывает DataTable->EmptyTable()
174 Объявляет — TSet<FName> NewlyAddedRows;
177 Цикл — for(int32 RowIdx=1; RowIdx<Rows.Num(); RowIdx++)
179   Объявляет — const TArray<const TCHAR*>& Cells = Rows[RowIdx];
182   Если (Cells.Num() <= KeyColumn)
184     Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' has too few cells."), RowIdx))
185     Переходит к следующей итерации — continue;
189   Если ( ColumnProps.Num() < Cells.Num() )
191     Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' has more cells than properties, is there a malformed string?"), RowIdx))
192     Переходит к следующей итерации — continue;
196   Объявляет — FName RowName = DataTableUtils::MakeValidName(Cells[KeyColumn]);
199   Если (RowName == NAME_None)
201     Если (!DataTable->ImportKeyField.IsEmpty())
203       Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' missing key field '%s'."), RowIdx, *DataTable->ImportKeyField))
205     Иначе
207       Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' missing a name."), RowIdx))
210     Переходит к следующей итерации — continue;
213   Объявляет — uint8* ExistingRowData = DataTable->bPreserveExistingValues ? DataTable->FindRowUnchecked(RowName) : nullptr;
215   Если (!DataTable->AllowDuplicateRowsOnImport())
217     Объявляет — bool bRowNameAlreadyAdded;
218     Вызывает NewlyAddedRows.Add(RowName, &bRowNameAlreadyAdded)
219     Если (bRowNameAlreadyAdded)
221       Вызывает ImportProblems.Add(FString::Printf(TEXT("Duplicate row name '%s'."), *RowName.ToString()))
222       Переходит к следующей итерации — continue;
227   Объявляет — uint8* RowData = ExistingRowData ? ExistingRowData : (uint8*)FMemory::Malloc(DataTable->RowStruct->GetStructureSize());
230   Если (!ExistingRowData)
232     Вызывает DataTable->RowStruct->InitializeStruct(RowData)
233     Вызывает DataTable->AddRowInternal(RowName, RowData)
237   Цикл — for (int32 CellIdx = 0; CellIdx < Cells.Num(); CellIdx++)
239     Если (CellIdx == KeyColumn)
241       Переходит к следующей итерации — continue;
245     Объявляет — FProperty* ColumnProp = ColumnProps[CellIdx];
246     Объявляет — const FString CellValue = Cells[CellIdx];
249     Если (DataTable->bPreserveExistingValues && CellValue.IsEmpty())
251       Переходит к следующей итерации — continue;
254     Объявляет — FString Error = DataTableUtils::AssignStringToProperty(CellValue, ColumnProp, RowData);
257     Если (Error.Len() > 0)
259       Объявляет — FString ColumnName = (ColumnProp != nullptr) ? DataTableUtils::GetPropertyExportName(ColumnProp) : FString("NONE");
262       Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning string '%s' to property '%s' on row '%s' : %s"), *CellValue, *ColumnName, *RowName.ToString(), *Error))
267   Если (Cells.Num() < ColumnProps.Num())
269     Вызывает ImportProblems.Add(FString::Printf(TEXT("Too few cells on row '%s'."), *RowName.ToString()))
273 Вызывает DataTable->Modify(true)
275 Возвращает true
```

<a id="sym-1324719"></a>

## FDataTableExporterCSV::FDataTableExporterCSV

Source/Runtime/Engine/Private/DataTableCSV.h, строка 15 · prototype

```
FDataTableExporterCSV::FDataTableExporterCSV(const EDataTableExportFlags InDTExportFlags,FString & OutExportText)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324711)

<a id="sym-1324720"></a>

## FDataTableExporterCSV::~FDataTableExporterCSV

Source/Runtime/Engine/Private/DataTableCSV.h, строка 17 · prototype

```
FDataTableExporterCSV::~FDataTableExporterCSV()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324712)

<a id="sym-1324721"></a>

## FDataTableExporterCSV::WriteTable

Source/Runtime/Engine/Private/DataTableCSV.h, строка 19 · prototype

```
bool FDataTableExporterCSV::WriteTable(const UDataTable & InDataTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324713)

<a id="sym-1324722"></a>

## FDataTableExporterCSV::WriteRow

Source/Runtime/Engine/Private/DataTableCSV.h, строка 21 · prototype

```
bool FDataTableExporterCSV::WriteRow(const UScriptStruct * InRowStruct,const void * InRowData,const FProperty * SkipProperty=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324714)

<a id="sym-1324723"></a>

## FDataTableExporterCSV::WriteStructEntry

Source/Runtime/Engine/Private/DataTableCSV.h, строка 24 · prototype

```
bool FDataTableExporterCSV::WriteStructEntry(const void * InRowData,FProperty * InProperty,const void * InPropertyData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324715)

<a id="sym-1324724"></a>

## FDataTableImporterCSV::FDataTableImporterCSV

Source/Runtime/Engine/Private/DataTableCSV.h, строка 36 · prototype

```
FDataTableImporterCSV::FDataTableImporterCSV(UDataTable & InDataTable,FString InCSVData,TArray<FString> & OutProblems)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324716)

<a id="sym-1324725"></a>

## FDataTableImporterCSV::~FDataTableImporterCSV

Source/Runtime/Engine/Private/DataTableCSV.h, строка 38 · prototype

```
FDataTableImporterCSV::~FDataTableImporterCSV()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324717)

<a id="sym-1324726"></a>

## FDataTableImporterCSV::ReadTable

Source/Runtime/Engine/Private/DataTableCSV.h, строка 40 · prototype

```
bool FDataTableImporterCSV::ReadTable()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324718)

<a id="sym-1324727"></a>

## UDataTableFunctionLibrary::UDataTableFunctionLibrary

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 15 · function

```
UDataTableFunctionLibrary::UDataTableFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1324728"></a>

## UDataTableFunctionLibrary::EvaluateCurveTableRow

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 20 · function

```
void UDataTableFunctionLibrary::EvaluateCurveTableRow(UCurveTable * CurveTable,FName RowName,float InXY,TEnumAsByte<EEvaluateCurveTableResult::Type> & OutResult,float & OutXY,const FString & ContextString)
```

AST · строки 20–36

```
22 Объявляет — FCurveTableRowHandle Handle;
23 Записывает в Handle.CurveTable значение CurveTable
24 Записывает в Handle.RowName значение RowName
26 Объявляет — bool found = Handle.Eval(InXY, &OutXY,ContextString);
28 Если (found)
30   Записывает в OutResult значение EEvaluateCurveTableResult::RowFound
32 Иначе
34   Записывает в OutResult значение EEvaluateCurveTableResult::RowNotFound
```

<a id="sym-1324729"></a>

## UDataTableFunctionLibrary::CurveTableToJson

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 39 · function

```
FString UDataTableFunctionLibrary::CurveTableToJson(UCurveTable * CurveTable)
```

AST · строки 39–46

```
41 Если (!CurveTable)
43   Возвращает FString(TEXT(""))
45 Возвращает CurveTable->GetTableAsJSON()
```

<a id="sym-1324730"></a>

## UDataTableFunctionLibrary::JsonToCurveTable

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 48 · function

```
TArray<FString> UDataTableFunctionLibrary::JsonToCurveTable(UCurveTable * CurveTable,const FString & InString)
```

AST · строки 48–55

```
50 Если (!CurveTable)
52   Возвращает TArray<FString>({ FString(TEXT("CurveTable is null")) })
54 Возвращает CurveTable->CreateTableFromJSONString(InString)
```

<a id="sym-1324731"></a>

## UDataTableFunctionLibrary::AddSimpleCurveToTable

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 57 · function

```
bool UDataTableFunctionLibrary::AddSimpleCurveToTable(UCurveTable * CurveTable,FName RowName)
```

AST · строки 57–65

```
59 Если (!CurveTable)
61   Возвращает false
63 Вызывает CurveTable->AddSimpleCurve(RowName)
64 Возвращает true
```

<a id="sym-1324732"></a>

## UDataTableFunctionLibrary::GetCurveTableRowNames

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 67 · function

```
TArray<FName> UDataTableFunctionLibrary::GetCurveTableRowNames(UCurveTable * CurveTable)
```

AST · строки 67–75

```
69 Объявляет — TArray<FName> RowNames;
70 Если (CurveTable)
72   Вызывает CurveTable->GetRowMap().GetKeys(RowNames)
74 Возвращает RowNames
```

<a id="sym-1324733"></a>

## UDataTableFunctionLibrary::SetCurveTableRowDefault

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 77 · function

```
bool UDataTableFunctionLibrary::SetCurveTableRowDefault(UCurveTable * CurveTable,FName RowName,float DefaultValue)
```

AST · строки 77–91

```
79 Если (!CurveTable)
81   Возвращает false
83 Объявляет — FString Errors;
84 Объявляет — FRealCurve* Curve = CurveTable->FindCurve(RowName, Errors, false);
85 Если (!Curve)
87   Возвращает false
89 Записывает в Curve->DefaultValue значение DefaultValue
90 Возвращает true
```

<a id="sym-1324734"></a>

## UDataTableFunctionLibrary::AddCurveTableKey

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 93 · function

```
bool UDataTableFunctionLibrary::AddCurveTableKey(UCurveTable * CurveTable,FName RowName,float InTime,float InValue)
```

AST · строки 93–107

```
95 Если (!CurveTable)
97   Возвращает false
99 Объявляет — FString Errors;
100 Объявляет — FRealCurve* Curve = CurveTable->FindCurve(RowName, Errors, false);
101 Если (!Curve)
103   Возвращает false
105 Вызывает Curve->AddKey(InTime, InValue)
106 Возвращает true
```

<a id="sym-1324735"></a>

## UDataTableFunctionLibrary::GetCurveTableKeys

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 109 · function

```
TArray<FSimpleCurveKey> UDataTableFunctionLibrary::GetCurveTableKeys(UCurveTable * CurveTable,FName RowName)
```

AST · строки 109–122

```
111 Объявляет — TArray<FSimpleCurveKey> Keys;
112 Если (CurveTable && CurveTable->GetCurveTableMode() == ECurveTableMode::SimpleCurves)
114   Объявляет — FString Context;
115   Объявляет — FSimpleCurve* Curve = CurveTable->FindSimpleCurve(RowName, Context);
116   Если (Curve)
118     Записывает в Keys значение Curve->Keys
121 Возвращает Keys
```

<a id="sym-1324736"></a>

## UDataTableFunctionLibrary::RemoveCurveTableRow

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 124 · function

```
bool UDataTableFunctionLibrary::RemoveCurveTableRow(UCurveTable * CurveTable,FName RowName)
```

AST · строки 124–133

```
126 Если (!CurveTable)
128   Возвращает false
130 Вызывает CurveTable->RemoveRow(RowName)
131 Возвращает true
```

<a id="sym-1324737"></a>

## UDataTableFunctionLibrary::RenameCurveTableRow

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 135 · function

```
bool UDataTableFunctionLibrary::RenameCurveTableRow(UCurveTable * CurveTable,const FName & RowName,const FName & NewRowName)
```

AST · строки 135–144

```
138 Если (!CurveTable)
140   Возвращает false
142 Вызывает CurveTable->RenameRow(RowName, NewRowName)
143 Возвращает true
```

<a id="sym-1324738"></a>

## UDataTableFunctionLibrary::GetDataTableRowStruct

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 146 · function

```
const UScriptStruct * UDataTableFunctionLibrary::GetDataTableRowStruct(const UDataTable * Table)
```

AST · строки 146–151

```
148 Возвращает Table ? Table->GetRowStruct() : nullptr
```

<a id="sym-1324739"></a>

## UDataTableFunctionLibrary::DoesDataTableRowExist

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 153 · function

```
bool UDataTableFunctionLibrary::DoesDataTableRowExist(const UDataTable * Table,FName RowName)
```

AST · строки 153–164

```
155 Если (!Table)
157   Возвращает false
159 Иначе
159   Если (Table->RowStruct == nullptr)
161     Возвращает false
163 Возвращает Table->GetRowMap().Find(RowName) != nullptr
```

<a id="sym-1324740"></a>

## UDataTableFunctionLibrary::GetDataTableColumnAsString

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 166 · function

```
TArray<FString> UDataTableFunctionLibrary::GetDataTableColumnAsString(const UDataTable * DataTable,FName PropertyName)
```

AST · строки 166–174

```
168 Если (DataTable && PropertyName != NAME_None)
170   Объявляет — EDataTableExportFlags ExportFlags = EDataTableExportFlags::None;
171   Возвращает DataTableUtils::GetColumnDataAsString(DataTable, PropertyName, ExportFlags)
173 Возвращает TArray<FString>()
```

<a id="sym-1324741"></a>

## UDataTableFunctionLibrary::Generic_GetDataTableRowFromName

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 176 · function

```
bool UDataTableFunctionLibrary::Generic_GetDataTableRowFromName(const UDataTable * Table,FName RowName,void * OutRowPtr)
```

AST · строки 176–197

```
178 Объявляет — bool bFoundRow = false;
180 Если (OutRowPtr && Table)
182   Объявляет — void* RowPtr = Table->FindRowUnchecked(RowName);
184   Если (RowPtr != nullptr)
186     Объявляет — const UScriptStruct* StructType = Table->GetRowStruct();
188     Если (StructType != nullptr)
190       Вызывает StructType->CopyScriptStruct(OutRowPtr, RowPtr)
191       Записывает в bFoundRow значение true
196 Возвращает bFoundRow
```

<a id="sym-1324742"></a>

## UDataTableFunctionLibrary::GetDataTableRowFromName

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 199 · function

```
bool UDataTableFunctionLibrary::GetDataTableRowFromName(UDataTable * Table,FName RowName,FTableRowBase & OutRow)
```

AST · строки 199–204

```
202 Вызывает check(0)
203 Возвращает false
```

<a id="sym-1324743"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 206 · function

```
DEFINE_FUNCTION(UDataTableFunctionLibrary::execGetDataTableRowFromName)
```

AST · строки 206–255

```
208 Вызывает P_GET_OBJECT(UDataTable, Table)
209 Вызывает P_GET_PROPERTY(FNameProperty, RowName)
211 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
212 Объявляет — void* OutRowPtr = Stack.MostRecentPropertyAddress;
214 Операция — P_FINISH
215 Объявляет — bool bSuccess = false;
217 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
218 Если (!Table)
220   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("GetDataTableRow", "MissingTableInput", "Failed to resolve the table input. Be sure the DataTable is valid.") );
224   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
226 Иначе
226   Если (StructProp && OutRowPtr)
228     Объявляет — UScriptStruct* OutputType = StructProp->Struct;
229     Объявляет — const UScriptStruct* TableType = Table->GetRowStruct();
231     Если (OutputType == TableType)
233       Операция — P_NATIVE_BEGIN
234       Записывает в bSuccess значение Generic_GetDataTableRowFromName(Table, RowName, OutRowPtr)
235       Операция — P_NATIVE_END
237     Иначе
239       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format(NSLOCTEXT("GetDataTableRow", "IncompatibleProperty", "Incompatible output parameter; the data table's type ({0}) is not the same as the return type ({1})."), FText::AsCultureInvariant(GetPathNameSafe(TableType)), FText::AsCultureInvariant(OutputType->GetPathName())) );
243       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
246   Иначе
248     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("GetDataTableRow", "MissingOutputProperty", "Failed to resolve the output parameter for GetDataTableRow.") );
252     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
254 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-1324744"></a>

## UDataTableFunctionLibrary::GetDataTableRowNames

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 257 · function

```
void UDataTableFunctionLibrary::GetDataTableRowNames(const UDataTable * Table,TArray<FName> & OutRowNames)
```

AST · строки 257–267

```
259 Если (Table)
261   Записывает в OutRowNames значение Table->GetRowNames()
263 Иначе
265   Вызывает OutRowNames.Empty()
```

<a id="sym-1324745"></a>

## UDataTableFunctionLibrary::GetDataTableColumnNames

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 269 · function

```
void UDataTableFunctionLibrary::GetDataTableColumnNames(const UDataTable * Table,TArray<FName> & OutColumnNames)
```

AST · строки 269–279

```
271 Если (Table && Table->GetRowStruct())
273   Записывает в OutColumnNames значение DataTableUtils::GetStructPropertyNames(Table->GetRowStruct())
275 Иначе
277   Вызывает OutColumnNames.Empty()
```

<a id="sym-1324746"></a>

## UDataTableFunctionLibrary::GetDataTableColumnExportNames

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 281 · function

```
void UDataTableFunctionLibrary::GetDataTableColumnExportNames(const UDataTable * Table,TArray<FString> & OutExportColumnNames)
```

AST · строки 281–292

```
283 Вызывает OutExportColumnNames.Empty()
285 Если (Table && Table->GetRowStruct())
287   Цикл — for (TFieldIterator<const FProperty> It(Table->GetRowStruct()); It; ++It)
289     Вызывает OutExportColumnNames.Add(DataTableUtils::GetPropertyExportName(*It))
```

<a id="sym-1324747"></a>

## UDataTableFunctionLibrary::GetDataTableColumnNameFromExportName

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 294 · function

```
bool UDataTableFunctionLibrary::GetDataTableColumnNameFromExportName(const UDataTable * Table,const FString & ColumnExportName,FName & OutColumnName)
```

AST · строки 294–310

```
296 Если (Table && Table->GetRowStruct())
298   Цикл — for (TFieldIterator<const FProperty> It(Table->GetRowStruct()); It; ++It)
300     Объявляет — const FString PropertyExportName = DataTableUtils::GetPropertyExportName(*It);
301     Если (PropertyExportName == ColumnExportName)
303       Записывает в OutColumnName значение It->GetFName()
304       Возвращает true
309 Возвращает false
```

<a id="sym-1324748"></a>

## UDataTableFunctionLibrary::FillDataTableFromCSVString

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 314 · function

```
bool UDataTableFunctionLibrary::FillDataTableFromCSVString(UDataTable * DataTable,const FString & InString,UScriptStruct * ImportRowStruct)
```

AST · строки 314–340

```
316 Если (!DataTable)
318   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromCSVString - The DataTable is invalid.")
319   Возвращает false
322 Объявляет — UCSVImportFactory* ImportFactory = NewObject<UCSVImportFactory>();
323 Записывает в ImportFactory->AutomatedImportSettings.bForceAutomatedImport значение ImportRowStruct != nullptr
324 Записывает в ImportFactory->AutomatedImportSettings.ImportRowStruct значение ImportRowStruct
326 Объявляет — bool bWasCancelled = false;
327 Объявляет — const TCHAR* Buffer = *InString;
328 Объявляет — UObject* Result = ImportFactory->FactoryCreateText(DataTable->GetClass() , DataTable->GetOuter() , DataTable->GetFName() , DataTable->GetFlags() , nullptr , TEXT("csv") , Buffer , Buffer + InString.Len() , nullptr , bWasCancelled);
339 Возвращает Result != nullptr && !bWasCancelled
```

<a id="sym-1324749"></a>

## UDataTableFunctionLibrary::FillDataTableFromCSVFile

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 342 · function

```
bool UDataTableFunctionLibrary::FillDataTableFromCSVFile(UDataTable * DataTable,const FString & InFilePath,UScriptStruct * ImportRowStruct)
```

AST · строки 342–363

```
344 Если (!DataTable)
346   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromCSVFile - The DataTable is invalid.")
347   Возвращает false
350 Если (!IFileManager::Get().FileExists(*InFilePath))
352   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromCSVFile - The file '%ls' doesn't exist.", *InFilePath)
353   Возвращает false
356 Вызывает DataTable->AssetImportData->Update(InFilePath)
358 Объявляет — UCSVImportFactory* ImportFactory = NewObject<UCSVImportFactory>();
359 Записывает в ImportFactory->AutomatedImportSettings.bForceAutomatedImport значение ImportRowStruct != nullptr
360 Записывает в ImportFactory->AutomatedImportSettings.ImportRowStruct значение ImportRowStruct
362 Возвращает ImportFactory->ReimportCSV(DataTable) == EReimportResult::Succeeded
```

<a id="sym-1324750"></a>

## UDataTableFunctionLibrary::FillDataTableFromJSONString

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 365 · function

```
bool UDataTableFunctionLibrary::FillDataTableFromJSONString(UDataTable * DataTable,const FString & InString,UScriptStruct * ImportRowStruct)
```

AST · строки 365–391

```
367 Если (!DataTable)
369   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromJSONString - The DataTable is invalid.")
370   Возвращает false
373 Объявляет — UCSVImportFactory* ImportFactory = NewObject<UCSVImportFactory>();
374 Записывает в ImportFactory->AutomatedImportSettings.bForceAutomatedImport значение ImportRowStruct != nullptr
375 Записывает в ImportFactory->AutomatedImportSettings.ImportRowStruct значение ImportRowStruct
377 Объявляет — bool bWasCancelled = false;
378 Объявляет — const TCHAR* Buffer = *InString;
379 Объявляет — UObject* Result = ImportFactory->FactoryCreateText(DataTable->GetClass() , DataTable->GetOuter() , DataTable->GetFName() , DataTable->GetFlags() , nullptr , TEXT("json") , Buffer , Buffer + InString.Len() , nullptr , bWasCancelled);
390 Возвращает Result != nullptr && !bWasCancelled
```

<a id="sym-1324751"></a>

## UDataTableFunctionLibrary::FillDataTableFromJSONFile

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 393 · function

```
bool UDataTableFunctionLibrary::FillDataTableFromJSONFile(UDataTable * DataTable,const FString & InFilePath,UScriptStruct * ImportRowStruct)
```

AST · строки 393–420

```
395 Если (!DataTable)
397   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromJSONFile - The DataTable is invalid.")
398   Возвращает false
401 Если (!IFileManager::Get().FileExists(*InFilePath))
403   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromJSONFile - The file '%ls' doesn't exist.", *InFilePath)
404   Возвращает false
407 Если (!InFilePath.EndsWith(TEXT(".json")))
409   Вызывает UE_LOGF(LogDataTable, Error, "FillDataTableFromJSONFile - The file is not a JSON file.")
410   Возвращает false
413 Вызывает DataTable->AssetImportData->Update(InFilePath)
415 Объявляет — UCSVImportFactory* ImportFactory = NewObject<UCSVImportFactory>();
416 Записывает в ImportFactory->AutomatedImportSettings.bForceAutomatedImport значение ImportRowStruct != nullptr
417 Записывает в ImportFactory->AutomatedImportSettings.ImportRowStruct значение ImportRowStruct
419 Возвращает ImportFactory->ReimportCSV(DataTable) == EReimportResult::Succeeded
```

<a id="sym-1324752"></a>

## UDataTableFunctionLibrary::ExportDataTableToCSVString

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 422 · function

```
bool UDataTableFunctionLibrary::ExportDataTableToCSVString(const UDataTable * DataTable,FString & OutCSVString)
```

AST · строки 422–432

```
424 Если (!DataTable || !DataTable->GetRowStruct())
426   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToCSVString - The DataTable is invalid.")
427   Возвращает false
430 Записывает в OutCSVString значение DataTable->GetTableAsCSV()
431 Возвращает true
```

<a id="sym-1324753"></a>

## UDataTableFunctionLibrary::ExportDataTableToCSVFile

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 434 · function

```
bool UDataTableFunctionLibrary::ExportDataTableToCSVFile(const UDataTable * DataTable,const FString & CSVFilePath)
```

AST · строки 434–449

```
436 Если (!DataTable || !DataTable->GetRowStruct())
438   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToCSVFile - The DataTable is invalid.")
439   Возвращает false
442 Если (!FFileHelper::SaveStringToFile(DataTable->GetTableAsCSV(), *CSVFilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
444   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToCSVFile - Failed to write file '%ls'.", *CSVFilePath)
445   Возвращает false
448 Возвращает true
```

<a id="sym-1324754"></a>

## UDataTableFunctionLibrary::ExportDataTableToJSONString

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 451 · function

```
bool UDataTableFunctionLibrary::ExportDataTableToJSONString(const UDataTable * DataTable,FString & OutJSONString)
```

AST · строки 451–461

```
453 Если (!DataTable || !DataTable->GetRowStruct())
455   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToJSONString - The DataTable is invalid.")
456   Возвращает false
459 Записывает в OutJSONString значение DataTable->GetTableAsJSON(EDataTableExportFlags::UseJsonObjectsForStructs)
460 Возвращает true
```

<a id="sym-1324755"></a>

## UDataTableFunctionLibrary::ExportDataTableToJSONFile

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 463 · function

```
bool UDataTableFunctionLibrary::ExportDataTableToJSONFile(const UDataTable * DataTable,const FString & JSONFilePath)
```

AST · строки 463–478

```
465 Если (!DataTable || !DataTable->GetRowStruct())
467   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToJSONFile - The DataTable is invalid.")
468   Возвращает false
471 Если (!FFileHelper::SaveStringToFile(DataTable->GetTableAsJSON(EDataTableExportFlags::UseJsonObjectsForStructs), *JSONFilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
473   Вызывает UE_LOGF(LogDataTable, Error, "ExportDataTableToJSONFile - Failed to write file '%ls'.", *JSONFilePath)
474   Возвращает false
477 Возвращает true
```

<a id="sym-1324756"></a>

## UDataTableFunctionLibrary::AddDataTableRow

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 480 · function

```
void UDataTableFunctionLibrary::AddDataTableRow(UDataTable * const DataTable,const FName & RowName,const FTableRowBase & RowData)
```

AST · строки 480–490

```
482 Если (!DataTable)
484   Вызывает UE_LOGF(LogDataTable, Error, "AddDataTableRow - The DataTable is invalid.")
485   Завершает вызов без значения
488 Вызывает DataTable->Modify()
489 Вызывает DataTable->AddRow(RowName, RowData)
```

<a id="sym-1324757"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 492 · function

```
DEFINE_FUNCTION(UDataTableFunctionLibrary::execAddDataTableRow)
```

AST · строки 492–544

```
494 Вызывает P_GET_OBJECT(UDataTable, DataTable)
495 Вызывает P_GET_PROPERTY(FNameProperty, RowName)
497 Записывает в Stack.MostRecentPropertyAddress значение nullptr
498 Записывает в Stack.MostRecentPropertyContainer значение nullptr
499 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
501 Объявляет — const uint8* const RowData = Stack.MostRecentPropertyAddress;
502 Объявляет — const FStructProperty* const StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
504 Операция — P_FINISH
506 Если (!DataTable)
508   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("AddDataTableRow", "MissingTableInput", "Failed to resolve the DataTable parameter.") );
512   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
514 Иначе
514   Если (StructProp && RowData)
516     Объявляет — const UScriptStruct* const RowType = StructProp->Struct;
517     Объявляет — const UScriptStruct* const TableType = DataTable->GetRowStruct();
520     Если (RowType == TableType)
522       Операция — P_NATIVE_BEGIN
523       Вызывает DataTable->Modify()
524       Вызывает DataTable->AddRow(RowName, RowData, RowType)
525       Операция — P_NATIVE_END
527     Иначе
529       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, FText::Format(NSLOCTEXT("AddDataTableRow", "IncompatibleProperty", "Incompatible RowData parameter; the data table's type ({0}) is not the same as the RowData type ({1})."), FText::AsCultureInvariant(GetPathNameSafe(TableType)), FText::AsCultureInvariant(RowType->GetPathName())) );
533       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
536   Иначе
538     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("AddDataTableRow", "MissingOutputProperty", "Failed to resolve the RowData parameter.") );
542     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
```

<a id="sym-1324758"></a>

## UDataTableFunctionLibrary::RemoveDataTableRow

Source/Runtime/Engine/Private/DataTableFunctionLibrary.cpp, строка 546 · function

```
void UDataTableFunctionLibrary::RemoveDataTableRow(UDataTable * DataTable,const FName & RowName)
```

AST · строки 546–563

```
548 Если (!DataTable)
550   Вызывает UE_LOGF(LogDataTable, Error, "RemoveDataTableRow - The DataTable is invalid.")
551   Завершает вызов без значения
554 Если (DataTable->FindRowUnchecked(RowName) != nullptr)
556   Вызывает DataTable->Modify()
557   Вызывает DataTable->RemoveRow(RowName)
559 Иначе
561   Вызывает UE_LOGF(LogDataTable, Log, "RemoveDataTableRow - Row %ls not found is %ls", *RowName.ToString(), *DataTable->GetName())
```

<a id="sym-1324759"></a>

## UE::DataTableJSON::JSONTypeToString

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 16 · function

```
const TCHAR * UE::DataTableJSON::JSONTypeToString(const EJson InType)
```

AST · строки 16–37

```
18 Выбор ветви — switch(InType)
20   Ветка EJson::None
21     Возвращает TEXT("None")
22   Ветка EJson::Null
23     Возвращает TEXT("Null")
24   Ветка EJson::String
25     Возвращает TEXT("String")
26   Ветка EJson::Number
27     Возвращает TEXT("Number")
28   Ветка EJson::Boolean
29     Возвращает TEXT("Boolean")
30   Ветка EJson::Array
31     Возвращает TEXT("Array")
32   Ветка EJson::Object
33     Возвращает TEXT("Object")
34   Ветка default
35     Возвращает TEXT("Unknown")
```

<a id="sym-1324760"></a>

## UE::DataTableJSON::WriteJSONObjectStartWithOptionalIdentifier

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 42 · function

```
void UE::DataTableJSON::WriteJSONObjectStartWithOptionalIdentifier(typename TDataTableExporterJSON<CharType>::FDataTableJsonWriter & InJsonWriter,const FString * InIdentifier)
```

AST · строки 42–52

```
44 Если (InIdentifier)
46   Вызывает InJsonWriter.WriteObjectStart(*InIdentifier)
48 Иначе
50   Вызывает InJsonWriter.WriteObjectStart()
```

<a id="sym-1324761"></a>

## UE::DataTableJSON::WriteJSONValueWithOptionalIdentifier

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 55 · function

```
void UE::DataTableJSON::WriteJSONValueWithOptionalIdentifier(typename TDataTableExporterJSON<CharType>::FDataTableJsonWriter & InJsonWriter,const FString * InIdentifier,const ValueType InValue)
```

AST · строки 55–65

```
57 Если (InIdentifier)
59   Вызывает InJsonWriter.WriteValue(*InIdentifier, InValue)
61 Иначе
63   Вызывает InJsonWriter.WriteValue(InValue)
```

<a id="sym-1324762"></a>

## DataTableJSONUtils::GetKeyFieldName

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 84 · function

```
FString DataTableJSONUtils::GetKeyFieldName(const UDataTable & InDataTable)
```

AST · строки 84–95

```
86 Объявляет — FString ExplicitString = InDataTable.ImportKeyField;
87 Если (ExplicitString.IsEmpty())
89   Возвращает TEXT("Name")
91 Иначе
93   Возвращает ExplicitString
```

<a id="sym-1324763"></a>

## FDataTableExporterJSON::FDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 100 · function

```
FDataTableExporterJSON::FDataTableExporterJSON(const EDataTableExportFlags InDTExportFlags,FString & OutExportText)
```

AST · строки 100–104

```
101 Инициализирует — : TDataTableExporterJSON<TCHAR>(InDTExportFlags, TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&OutExportText))
103 Записывает в bJsonWriterNeedsClose значение true
```

<a id="sym-1324764"></a>

## TDataTableExporterJSON::TDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 107 · function

```
TDataTableExporterJSON::TDataTableExporterJSON(const EDataTableExportFlags InDTExportFlags,TSharedRef<FDataTableJsonWriter> InJsonWriter)
```

AST · строки 107–112

```
108 Инициализирует — : DTExportFlags(InDTExportFlags) , JsonWriter(InJsonWriter) , bJsonWriterNeedsClose(false)
111 Пустое тело функции.
```

<a id="sym-1324765"></a>

## TDataTableExporterJSON::~TDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 115 · function

```
TDataTableExporterJSON::~TDataTableExporterJSON()
```

AST · строки 115–121

```
117 Если (bJsonWriterNeedsClose)
119   Вызывает JsonWriter->Close()
```

<a id="sym-1324766"></a>

## TDataTableExporterJSON::WriteTable

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 124 · function

```
bool TDataTableExporterJSON::WriteTable(const UDataTable & InDataTable)
```

AST · строки 124–153

```
126 Если (!InDataTable.RowStruct)
128   Возвращает false
131 Объявляет — FString KeyField = DataTableJSONUtils::GetKeyFieldName(InDataTable);
132 Вызывает JsonWriter->WriteArrayStart()
135 Цикл — for (auto RowIt = InDataTable.GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
137   Вызывает JsonWriter->WriteObjectStart()
140   Объявляет — const FName RowName = RowIt.Key();
141   Вызывает JsonWriter->WriteValue(KeyField, RowName.ToString())
144   Объявляет — uint8* RowData = RowIt.Value();
145   Вызывает WriteRow(InDataTable.RowStruct, RowData, &KeyField)
147   Вызывает JsonWriter->WriteObjectEnd()
150 Вызывает JsonWriter->WriteArrayEnd()
152 Возвращает true
```

<a id="sym-1324767"></a>

## TDataTableExporterJSON::WriteTableAsObject

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 156 · function

```
bool TDataTableExporterJSON::WriteTableAsObject(const UDataTable & InDataTable)
```

AST · строки 156–181

```
158 Если (!InDataTable.RowStruct)
160   Возвращает false
163 Вызывает JsonWriter->WriteObjectStart(InDataTable.GetName())
166 Цикл — for (auto RowIt = InDataTable.GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
169   Объявляет — const FName RowName = RowIt.Key();
170   Вызывает JsonWriter->WriteObjectStart(RowName.ToString())
173   Объявляет — uint8* RowData = RowIt.Value();
174   Вызывает WriteRow(InDataTable.RowStruct, RowData)
176   Вызывает JsonWriter->WriteObjectEnd()
178 Вызывает JsonWriter->WriteObjectEnd()
180 Возвращает true
```

<a id="sym-1324768"></a>

## TDataTableExporterJSON::WriteRow

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 184 · function

```
bool TDataTableExporterJSON::WriteRow(const UScriptStruct * InRowStruct,const void * InRowData,const FString * FieldToSkip)
```

AST · строки 184–192

```
186 Если (!InRowStruct)
188   Возвращает false
191 Возвращает WriteStruct(InRowStruct, InRowData, FieldToSkip)
```

<a id="sym-1324769"></a>

## TDataTableExporterJSON::WriteStruct

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 195 · function

```
bool TDataTableExporterJSON::WriteStruct(const UScriptStruct * InStruct,const void * InStructData,const FString * FieldToSkip)
```

AST · строки 195–203

```
197 Если (UE::DataTableJSON::bExportUsingPropertyVisitor)
199   Возвращает InStruct ? WriteStructUsingVisitor(InStruct, InStructData, FieldToSkip) : false
202 Возвращает WriteStructUsingFieldIterator(InStruct, InStructData, FieldToSkip)
```

<a id="sym-1324770"></a>

## TDataTableExporterJSON::WriteStructUsingFieldIterator

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 206 · function

```
bool TDataTableExporterJSON::WriteStructUsingFieldIterator(const UScriptStruct * InStruct,const void * InStructData,const FString * FieldToSkip)
```

AST · строки 206–259

```
212 Если (InStruct == TBaseStructure<FInstancedStruct>::Get())
214   Объявляет — const FInstancedStruct* Instanced = static_cast<const FInstancedStruct*>(InStructData);
215   Если (const UScriptStruct* RuntimeStruct = Instanced->GetScriptStruct())
217     Если (const uint8* RuntimeMemory = Instanced->GetMemory())
219       Вызывает JsonWriter->WriteValue(UE::DataTableJSON::InstancedStructTypeFieldName, RuntimeStruct->GetPathName())
220       Возвращает WriteStructUsingFieldIterator(RuntimeStruct, RuntimeMemory, FieldToSkip)
224   Возвращает true
227 Цикл — for (TFieldIterator<const FProperty> It(InStruct); It; ++It)
229   Объявляет — const FProperty* BaseProp = *It;
230   Вызывает check(BaseProp)
232   Объявляет — const FString Identifier = DataTableUtils::GetPropertyExportName(BaseProp, DTExportFlags);
233   Если (FieldToSkip && *FieldToSkip == Identifier)
236     Переходит к следующей итерации — continue;
239   Если (BaseProp->ArrayDim == 1)
241     Объявляет — const void* Data = BaseProp->ContainerPtrToValuePtr<void>(InStructData, 0);
242     Вызывает WriteStructEntry(InStructData, BaseProp, Data)
244   Иначе
246     Вызывает JsonWriter->WriteArrayStart(Identifier)
248     Цикл — for (int32 ArrayEntryIndex = 0; ArrayEntryIndex < BaseProp->ArrayDim; ++ArrayEntryIndex)
250       Объявляет — const void* Data = BaseProp->ContainerPtrToValuePtr<void>(InStructData, ArrayEntryIndex);
251       Вызывает WriteContainerEntry(BaseProp, Data)
254     Вызывает JsonWriter->WriteArrayEnd()
258 Возвращает true
```

<a id="sym-1324771"></a>

## TDataTableExporterJSON::WriteStructEntry

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 262 · function

```
bool TDataTableExporterJSON::WriteStructEntry(const void * InRowData,const FProperty * InProperty,const void * InPropertyData)
```

AST · строки 262–363

```
264 Объявляет — const FString Identifier = DataTableUtils::GetPropertyExportName(InProperty, DTExportFlags);
266 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProperty))
268   Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsString(EnumProp, (uint8*)InRowData, DTExportFlags);
269   Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
271 Иначе
271   Если (const FNumericProperty *NumProp = CastField<const FNumericProperty>(InProperty))
273     Если (NumProp->IsEnum())
275       Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsString(InProperty, (uint8*)InRowData, DTExportFlags);
276       Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
278     Иначе
278       Если (NumProp->IsInteger())
280         Объявляет — const int64 PropertyValue = NumProp->GetSignedIntPropertyValue(InPropertyData);
281         Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
283       Иначе
283         Если (NumProp->IsA(FFloatProperty::StaticClass()))
285           Объявляет — const float PropertyValue = (float)NumProp->GetFloatingPointPropertyValue(InPropertyData);
286           Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
288         Иначе
290           Объявляет — const double PropertyValue = NumProp->GetFloatingPointPropertyValue(InPropertyData);
291           Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
294   Иначе
294     Если (const FBoolProperty* BoolProp = CastField<const FBoolProperty>(InProperty))
296       Объявляет — const bool PropertyValue = BoolProp->GetPropertyValue(InPropertyData);
297       Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
299     Иначе
299       Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(InProperty))
301         Вызывает JsonWriter->WriteArrayStart(Identifier)
303         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, InPropertyData);
304         Цикл — for (int32 ArrayEntryIndex = 0; ArrayEntryIndex < ArrayHelper.Num(); ++ArrayEntryIndex)
306           Объявляет — const uint8* ArrayEntryData = ArrayHelper.GetRawPtr(ArrayEntryIndex);
307           Вызывает WriteContainerEntry(ArrayProp->Inner, ArrayEntryData)
310         Вызывает JsonWriter->WriteArrayEnd()
312       Иначе
312         Если (const FSetProperty* SetProp = CastField<const FSetProperty>(InProperty))
314           Вызывает JsonWriter->WriteArrayStart(Identifier)
316           Объявляет — FScriptSetHelper SetHelper(SetProp, InPropertyData);
317           Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
319             Объявляет — const uint8* SetEntryData = SetHelper.GetElementPtr(It);
320             Вызывает WriteContainerEntry(SetHelper.GetElementProperty(), SetEntryData)
323           Вызывает JsonWriter->WriteArrayEnd()
325         Иначе
325           Если (const FMapProperty* MapProp = CastField<const FMapProperty>(InProperty))
327             Вызывает JsonWriter->WriteObjectStart(Identifier)
329             Объявляет — FScriptMapHelper MapHelper(MapProp, InPropertyData);
330             Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
332               Объявляет — const uint8* MapKeyData = MapHelper.GetKeyPtr(It);
333               Объявляет — const uint8* MapValueData = MapHelper.GetValuePtr(It);
336               Объявляет — const FString KeyValue = DataTableUtils::GetPropertyValueAsStringDirect(MapHelper.GetKeyProperty(), (uint8*)MapKeyData, DTExportFlags);
337               Вызывает WriteContainerEntry(MapHelper.GetValueProperty(), MapValueData, &KeyValue)
340             Вызывает JsonWriter->WriteObjectEnd()
342           Иначе
342             Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProperty))
344               Если (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
346                 Вызывает JsonWriter->WriteObjectStart(Identifier)
347                 Вызывает WriteStruct(StructProp->Struct, InPropertyData)
348                 Вызывает JsonWriter->WriteObjectEnd()
350               Иначе
352                 Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsString(InProperty, (uint8*)InRowData, DTExportFlags);
353                 Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
356             Иначе
358               Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsString(InProperty, (uint8*)InRowData, DTExportFlags);
359               Вызывает JsonWriter->WriteValue(Identifier, PropertyValue)
362 Возвращает true
```

<a id="sym-1324772"></a>

## TDataTableExporterJSON::WriteContainerEntry

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 366 · function

```
bool TDataTableExporterJSON::WriteContainerEntry(const FProperty * InProperty,const void * InPropertyData,const FString * InIdentifier)
```

AST · строки 366–434

```
368 Объявляет — using namespace UE::DataTableJSON;
370 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProperty))
372   Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InPropertyData, DTExportFlags);
373   Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
375 Иначе
375   Если (const FNumericProperty *NumProp = CastField<const FNumericProperty>(InProperty))
377     Если (NumProp->IsEnum())
379       Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InPropertyData, DTExportFlags);
380       Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
382     Иначе
382       Если (NumProp->IsInteger())
384         Объявляет — const int64 PropertyValue = NumProp->GetSignedIntPropertyValue(InPropertyData);
385         Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
387       Иначе
389         Объявляет — const double PropertyValue = NumProp->GetFloatingPointPropertyValue(InPropertyData);
390         Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
393   Иначе
393     Если (const FBoolProperty* BoolProp = CastField<const FBoolProperty>(InProperty))
395       Объявляет — const bool PropertyValue = BoolProp->GetPropertyValue(InPropertyData);
396       Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
398     Иначе
398       Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProperty))
400         Если (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
402           Вызывает WriteJSONObjectStartWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier)
403           Вызывает WriteStruct(StructProp->Struct, InPropertyData)
404           Вызывает JsonWriter->WriteObjectEnd()
406         Иначе
408           Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InPropertyData, DTExportFlags);
409           Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
412       Иначе
412         Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(InProperty))
415           Возвращает false
417         Иначе
417           Если (const FSetProperty* SetProp = CastField<const FSetProperty>(InProperty))
420             Возвращает false
422           Иначе
422             Если (const FMapProperty* MapProp = CastField<const FMapProperty>(InProperty))
425               Возвращает false
427             Иначе
429               Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InPropertyData, DTExportFlags);
430               Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
433 Возвращает true
```

<a id="sym-1324773"></a>

## TDataTableExporterJSON::WriteStructUsingVisitor

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 437 · function

```
bool TDataTableExporterJSON::WriteStructUsingVisitor(TNotNull<const UScriptStruct * > InStruct,const void * InStructData,const FString * FieldToSkip)
```

AST · строки 437–609

```
440 Объявляет — using namespace UE::DataTableJSON;
446 Объявляет — TArray<TOptional<FString>> IdentifierOverrides;
448 Объявляет — auto PushFunc = [this, &IdentifierOverrides](const FPropertyVisitorInfo& InVisitorInfo) { const FProperty* Property = InVisitorInfo.Property; const FString Identifier = DataTableUtils::GetPropertyExportName(Property, DTExportFlags); if (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapKey || InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapValue) { // Special case for map keys since we won't write them but use their values as string when writing the map values.
				// In order to do so we don't push a new identifier, and we will set it when visiting the key value. // Then we can reset when popping the values. return; } // Process static array first to properly handle arrays of structs if (Property->ArrayDim != 1) { ensure(InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::StaticArrayIndex); if (InVisitorInfo.Index == 0) { JsonWriter->WriteArrayStart(Identifier); // Push override (empty identifier) for array elements IdentifierOverrides.AddDefaulted_GetRef().Emplace(FString{}); } } if (Property->IsA<FMapProperty>()) { JsonWriter->WriteObjectStart(Identifier); } else if (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>()) { JsonWriter->WriteArrayStart(Identifier); // Push override (empty identifier) for array elements IdentifierOverrides.AddDefaulted_GetRef().Emplace(FString{}); } else if (Property->IsA<FStructProperty>()) { if (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs)) { if (IdentifierOverrides.Num() && IdentifierOverrides.Top().IsSet()) { const FString* Override = IdentifierOverrides.Top().GetValue().IsEmpty() ? nullptr : &IdentifierOverrides.Top().GetValue(); WriteJSONObjectStartWithOptionalIdentifier<CharType>(*JsonWriter, Override); } else { JsonWriter->WriteObjectStart(Identifier); } // Push a "no override" entry when entering a struct to export it as json object. If UseJsonObjectsForStructs is not used the struct is saved as string value. IdentifierOverrides.AddDefaulted(); } } };
506 Объявляет — auto PopFunc = [this, &IdentifierOverrides](const FPropertyVisitorInfo& InVisitorInfo) { // Map keys don't do anything when pushed in the visitor scope, so nothing to do here if (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapKey) { return; } // Map element is done after writing its value; we can reset the override set by the key and close its WriteObjectStart. if (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapValue) { JsonWriter->WriteObjectEnd(); return; } const FProperty* Property = InVisitorInfo.Property; if (Property->IsA<FMapProperty>()) { JsonWriter->WriteObjectEnd(); } else if (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>()) { JsonWriter->WriteArrayEnd(); IdentifierOverrides.Pop(); } else if (Property->IsA<FStructProperty>()) { if (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs)) { // Only close object and pop override if saving structs as json objects. If not they are saved as string values so no need to close it JsonWriter->WriteObjectEnd(); IdentifierOverrides.Pop(); } } // Process static array last to properly close an array of structs if (Property->ArrayDim != 1) { ensure(InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::StaticArrayIndex); if (InVisitorInfo.Index + 1 == Property->ArrayDim) { JsonWriter->WriteArrayEnd(); IdentifierOverrides.Pop(); } } };
556 Объявляет — FPropertyVisitorPath Path(PushFunc, PopFunc);
557 Объявляет — FPropertyVisitorData Data(const_cast<void*>(InStructData), /*ParentStructData*/nullptr);
558 Объявляет — FPropertyVisitorContext Context(Path, Data, FPropertyVisitorContext::EScope::All);
560 Вызывает InStruct->Visit(Context, [FieldToSkip, this, &IdentifierOverrides](const FPropertyVisitorContext& InContext)-> EPropertyVisitorControlFlow { const FProperty* Property = InContext.Path.Top().Property; if (FieldToSkip && *FieldToSkip == DataTableUtils::GetPropertyExportName(Property, DTExportFlags)) { // Skip this field return EPropertyVisitorControlFlow::StepOver; } // Special case for map when we use the key to set the identifier for the values if (InContext.Path.Top().PropertyInfo == EPropertyVisitorInfoType::MapKey) { const FString Identifier = (DataTableUtils::GetPropertyValueAsString(Property, static_cast<uint8*>(InContext.Data.PropertyData), DTExportFlags)); JsonWriter->WriteObjectStart(Identifier); return EPropertyVisitorControlFlow::StepOver; } // FInstancedStruct: emit a "_structType" marker at the current level and recurse into the struct if (const FStructProperty* StructProp = CastField<const FStructProperty>(Property)) { if (StructProp->Struct == TBaseStructure<FInstancedStruct>::Get() && EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs)) { const FInstancedStruct* Instanced = static_cast<const FInstancedStruct*>(InContext.Data.PropertyData); if (const UScriptStruct* RuntimeStruct = Instanced->GetScriptStruct()) { JsonWriter->WriteValue(InstancedStructTypeFieldName, RuntimeStruct->GetPathName()); if (Instanced->GetMemory()) { WriteStructUsingVisitor(RuntimeStruct, Instanced->GetMemory(), /*FieldToSkip=*/nullptr); } } return EPropertyVisitorControlFlow::StepOver; } } // Use override identifier if one is set on the stack if (IdentifierOverrides.Num() && IdentifierOverrides.Top().IsSet()) { const FString* Override = IdentifierOverrides.Top().GetValue().IsEmpty() ? nullptr : &IdentifierOverrides.Top().GetValue(); return WriteVisitedEntry(Property, InContext.Data.PropertyData, Override); } const FString ExportName = DataTableUtils::GetPropertyExportName(Property, DTExportFlags); return WriteVisitedEntry(Property, InContext.Data.PropertyData, &ExportName); })
608 Возвращает true
```

<a id="sym-1324774"></a>

## TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340102

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 449 · function

```
TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340102(const FPropertyVisitorInfo& InVisitorInfo)
```

Лямбда AST · строки 449–504

```
448 Захват лямбды — [this, &IdentifierOverrides]
450 Объявляет — const FProperty* Property = InVisitorInfo.Property;
451 Объявляет — const FString Identifier = DataTableUtils::GetPropertyExportName(Property, DTExportFlags);
453 Если (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapKey || InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapValue)
459   Завершает вызов без значения
463 Если (Property->ArrayDim != 1)
465   Вызывает ensure(InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::StaticArrayIndex)
466   Если (InVisitorInfo.Index == 0)
468     Вызывает JsonWriter->WriteArrayStart(Identifier)
471     Вызывает IdentifierOverrides.AddDefaulted_GetRef().Emplace(FString{})
475 Если (Property->IsA<FMapProperty>())
477   Вызывает JsonWriter->WriteObjectStart(Identifier)
479 Иначе
479   Если (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>())
482     Вызывает JsonWriter->WriteArrayStart(Identifier)
485     Вызывает IdentifierOverrides.AddDefaulted_GetRef().Emplace(FString{})
487   Иначе
487     Если (Property->IsA<FStructProperty>())
489       Если (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
491         Если (IdentifierOverrides.Num() && IdentifierOverrides.Top().IsSet())
493           Объявляет — const FString* Override = IdentifierOverrides.Top().GetValue().IsEmpty() ? nullptr : &IdentifierOverrides.Top().GetValue();
494           Вызывает WriteJSONObjectStartWithOptionalIdentifier<CharType>(*JsonWriter, Override)
496         Иначе
498           Вызывает JsonWriter->WriteObjectStart(Identifier)
501         Вызывает IdentifierOverrides.AddDefaulted()
```

<a id="sym-1324775"></a>

## TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340202

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 507 · function

```
TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340202(const FPropertyVisitorInfo& InVisitorInfo)
```

Лямбда AST · строки 507–553

```
506 Захват лямбды — [this, &IdentifierOverrides]
509 Если (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapKey)
511   Завершает вызов без значения
515 Если (InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::MapValue)
517   Вызывает JsonWriter->WriteObjectEnd()
518   Завершает вызов без значения
521 Объявляет — const FProperty* Property = InVisitorInfo.Property;
523 Если (Property->IsA<FMapProperty>())
525   Вызывает JsonWriter->WriteObjectEnd()
527 Иначе
527   Если (Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>())
530     Вызывает JsonWriter->WriteArrayEnd()
531     Вызывает IdentifierOverrides.Pop()
533   Иначе
533     Если (Property->IsA<FStructProperty>())
535       Если (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
538         Вызывает JsonWriter->WriteObjectEnd()
539         Вызывает IdentifierOverrides.Pop()
544 Если (Property->ArrayDim != 1)
546   Вызывает ensure(InVisitorInfo.PropertyInfo == EPropertyVisitorInfoType::StaticArrayIndex)
547   Если (InVisitorInfo.Index + 1 == Property->ArrayDim)
549     Вызывает JsonWriter->WriteArrayEnd()
550     Вызывает IdentifierOverrides.Pop()
```

<a id="sym-1324776"></a>

## TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340302

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 562 · function

```
EPropertyVisitorControlFlow TDataTableExporterJSON::WriteStructUsingVisitor::__anon2f1f44340302(const FPropertyVisitorContext& InContext)
```

Лямбда AST · строки 562–606

```
561 Захват лямбды — [FieldToSkip, this, &IdentifierOverrides]
563 Объявляет — const FProperty* Property = InContext.Path.Top().Property;
564 Если (FieldToSkip && *FieldToSkip == DataTableUtils::GetPropertyExportName(Property, DTExportFlags))
567   Возвращает EPropertyVisitorControlFlow::StepOver
571 Если (InContext.Path.Top().PropertyInfo == EPropertyVisitorInfoType::MapKey)
573   Объявляет — const FString Identifier = (DataTableUtils::GetPropertyValueAsString(Property, static_cast<uint8*>(InContext.Data.PropertyData), DTExportFlags));
574   Вызывает JsonWriter->WriteObjectStart(Identifier)
575   Возвращает EPropertyVisitorControlFlow::StepOver
579 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(Property))
581   Если (StructProp->Struct == TBaseStructure<FInstancedStruct>::Get() && EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
584     Объявляет — const FInstancedStruct* Instanced = static_cast<const FInstancedStruct*>(InContext.Data.PropertyData);
585     Если (const UScriptStruct* RuntimeStruct = Instanced->GetScriptStruct())
587       Вызывает JsonWriter->WriteValue(InstancedStructTypeFieldName, RuntimeStruct->GetPathName())
588       Если (Instanced->GetMemory())
590         Вызывает WriteStructUsingVisitor(RuntimeStruct, Instanced->GetMemory(), /*FieldToSkip=*/nullptr)
593     Возвращает EPropertyVisitorControlFlow::StepOver
598 Если (IdentifierOverrides.Num() && IdentifierOverrides.Top().IsSet())
600   Объявляет — const FString* Override = IdentifierOverrides.Top().GetValue().IsEmpty() ? nullptr : &IdentifierOverrides.Top().GetValue();
601   Возвращает WriteVisitedEntry(Property, InContext.Data.PropertyData, Override)
604 Объявляет — const FString ExportName = DataTableUtils::GetPropertyExportName(Property, DTExportFlags);
605 Возвращает WriteVisitedEntry(Property, InContext.Data.PropertyData, &ExportName)
```

<a id="sym-1324777"></a>

## TDataTableExporterJSON::WriteVisitedEntry

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 612 · function

```
EPropertyVisitorControlFlow TDataTableExporterJSON::WriteVisitedEntry(TNotNull<const FProperty * > InProperty,const void * InValueAddress,const FString * InIdentifier)
```

AST · строки 612–672

```
614 Объявляет — using namespace UE::DataTableJSON;
616 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProperty))
618   Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(EnumProp, (uint8*)InValueAddress, DTExportFlags);
619   Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
621 Иначе
621   Если (const FNumericProperty* NumProp = CastField<const FNumericProperty>(InProperty))
623     Если (NumProp->IsEnum())
625       Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InValueAddress, DTExportFlags);
626       Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
628     Иначе
628       Если (NumProp->IsInteger())
630         Объявляет — const int64 PropertyValue = NumProp->GetSignedIntPropertyValue(InValueAddress);
631         Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
633       Иначе
633         Если (NumProp->IsA<FFloatProperty>())
635           Объявляет — const float PropertyValue = (float)NumProp->GetFloatingPointPropertyValue(InValueAddress);
636           Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
638         Иначе
640           Объявляет — const double PropertyValue = NumProp->GetFloatingPointPropertyValue(InValueAddress);
641           Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
644   Иначе
644     Если (const FBoolProperty* BoolProp = CastField<const FBoolProperty>(InProperty))
646       Объявляет — const bool PropertyValue = BoolProp->GetPropertyValue(InValueAddress);
647       Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
649     Иначе
649       Если (InProperty->IsA<const FStructProperty>())
651         Если (EnumHasAnyFlags(DTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
653           Возвращает EPropertyVisitorControlFlow::StepInto
656         Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InValueAddress, DTExportFlags);
657         Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
659       Иначе
659         Если (InProperty->IsA<FArrayProperty>() || InProperty->IsA<FSetProperty>() || InProperty->IsA<FMapProperty>())
663           Возвращает EPropertyVisitorControlFlow::StepInto
665         Иначе
667           Объявляет — const FString PropertyValue = DataTableUtils::GetPropertyValueAsStringDirect(InProperty, (uint8*)InValueAddress, DTExportFlags);
668           Вызывает WriteJSONValueWithOptionalIdentifier<CharType>(*JsonWriter, InIdentifier, PropertyValue)
671 Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1324778"></a>

## FDataTableImporterJSON::FDataTableImporterJSON

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 680 · function

```
FDataTableImporterJSON::FDataTableImporterJSON(UDataTable & InDataTable,const FString & InJSONData,TArray<FString> & OutProblems)
```

AST · строки 680–685

```
681 Инициализирует — : DataTable(&InDataTable) , JSONData(InJSONData) , ImportProblems(OutProblems)
684 Пустое тело функции.
```

<a id="sym-1324779"></a>

## FDataTableImporterJSON::~FDataTableImporterJSON

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 687 · function

```
FDataTableImporterJSON::~FDataTableImporterJSON()
```

AST · строки 687–689

```
688 Пустое тело функции.
```

<a id="sym-1324780"></a>

## FDataTableImporterJSON::ReadTable

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 691 · function

```
bool FDataTableImporterJSON::ReadTable()
```

AST · строки 691–736

```
693 Если (JSONData.IsEmpty())
695   Вызывает ImportProblems.Add(TEXT("Input data is empty."))
696   Возвращает false
700 Если (!DataTable->RowStruct)
702   Вызывает ImportProblems.Add(TEXT("No RowStruct specified."))
703   Возвращает false
706 Объявляет — TArray< TSharedPtr<FJsonValue> > ParsedTableRows;
708 Объявляет — const TSharedRef< TJsonReader<TCHAR> > JsonReader = TJsonReaderFactory<TCHAR>::Create(JSONData);
709 Если (!FJsonSerializer::Deserialize(JsonReader, ParsedTableRows) || ParsedTableRows.Num() == 0)
711   Вызывает ImportProblems.Add(FString::Printf(TEXT("Failed to parse the JSON data. Error: %s"), *JsonReader->GetErrorMessage()))
712   Возвращает false
717 Вызывает DataTable->EmptyTable()
720 Цикл — for (int32 RowIdx = 0; RowIdx < ParsedTableRows.Num(); ++RowIdx)
722   Объявляет — const TSharedPtr<FJsonValue>& ParsedTableRowValue = ParsedTableRows[RowIdx];
723   Объявляет — TSharedPtr<FJsonObject> ParsedTableRowObject = ParsedTableRowValue->AsObject();
724   Если (!ParsedTableRowObject.IsValid())
726     Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' is not a valid JSON object."), RowIdx))
727     Переходит к следующей итерации — continue;
730   Вызывает ReadRow(ParsedTableRowObject.ToSharedRef(), RowIdx)
733 Вызывает DataTable->Modify(true)
735 Возвращает true
```

<a id="sym-1324781"></a>

## FDataTableImporterJSON::AddRow

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 738 · function

```
bool FDataTableImporterJSON::AddRow(bool bRemoveDuplicate,FName * OutRowName)
```

AST · строки 738–771

```
740 Если (JSONData.IsEmpty())
742   Вызывает ImportProblems.Add(TEXT("Input data is empty."))
743   Возвращает false
747 Если (!DataTable->RowStruct)
749   Вызывает ImportProblems.Add(TEXT("No RowStruct specified."))
750   Возвращает false
753 Объявляет — TSharedPtr<FJsonValue> ParsedTableRow;
755 Объявляет — const TSharedRef< TJsonReader<TCHAR> > JsonReader = TJsonReaderFactory<TCHAR>::Create(JSONData);
756 Если (!FJsonSerializer::Deserialize(JsonReader, ParsedTableRow) || !ParsedTableRow.IsValid())
758   Вызывает ImportProblems.Add(FString::Printf(TEXT("Failed to parse the JSON data. Error: %s"), *JsonReader->GetErrorMessage()))
759   Возвращает false
763 Объявляет — TSharedPtr<FJsonObject> ParsedTableRowObject = ParsedTableRow->AsObject();
764 Если (!ParsedTableRowObject.IsValid())
766   Вызывает ImportProblems.Add(TEXT("Row is not a valid JSON object."))
767   Возвращает false
770 Возвращает ReadRow(ParsedTableRowObject.ToSharedRef(), 0, bRemoveDuplicate, OutRowName)
```

<a id="sym-1324782"></a>

## FDataTableImporterJSON::ReadRow

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 773 · function

```
bool FDataTableImporterJSON::ReadRow(const TSharedRef<FJsonObject> & InParsedTableRowObject,const int32 InRowIdx,bool bRemoveDuplicate,FName * OutRowName)
```

AST · строки 773–840

```
776 Объявляет — FString RowKey = DataTableJSONUtils::GetKeyFieldName(*DataTable);
777 Объявляет — FName RowName = DataTableUtils::MakeValidName(InParsedTableRowObject->GetStringField(RowKey));
780 Если (RowName.IsNone())
782   Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%d' missing key field '%s'."), InRowIdx, *RowKey))
783   Возвращает false
785 Иначе
785   Если (OutRowName != nullptr)
787     Записывает в *OutRowName значение RowName
791 Если (DataTable->GetRowMap().Find(RowName) != nullptr)
793   Если (bRemoveDuplicate)
795     Вызывает DataTable->RemoveRowInternal(RowName)
797   Иначе
797     Если (!DataTable->AllowDuplicateRowsOnImport())
799       Вызывает ImportProblems.Add(FString::Printf(TEXT("Duplicate row name '%s'."), *RowName.ToString()))
800       Возвращает false
805 Если (!DataTable->bIgnoreExtraFields)
807   Объявляет — TArray<FString> TempPropertyImportNames;
808   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& ParsedPropertyKeyValuePair : InParsedTableRowObject->Values)
810     Если (FStringView(ParsedPropertyKeyValuePair.Key) == RowKey)
813       Переходит к следующей итерации — continue;
816     Объявляет — FName PropName = DataTableUtils::MakeValidName(FString(ParsedPropertyKeyValuePair.Key));
817     Объявляет — FProperty* ColumnProp = FindFProperty<FProperty>(DataTable->RowStruct, PropName);
818     Цикл — for (TFieldIterator<FProperty> It(DataTable->RowStruct); It && !ColumnProp; ++It)
820       Вызывает DataTableUtils::GetPropertyImportNames(*It, TempPropertyImportNames)
821       Записывает в ColumnProp значение TempPropertyImportNames.Contains(FString(ParsedPropertyKeyValuePair.Key)) ? *It : nullptr
824     Если (!ColumnProp)
826       Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' cannot be found in struct '%s'."), *PropName.ToString(), *RowName.ToString(), *DataTable->RowStruct->GetName()))
832 Объявляет — uint8* RowData = (uint8*)FMemory::Malloc(DataTable->RowStruct->GetStructureSize());
833 Вызывает DataTable->RowStruct->InitializeStruct(RowData)
837 Вызывает DataTable->AddRowInternal(RowName, RowData)
839 Возвращает ReadStruct(InParsedTableRowObject, DataTable->RowStruct, RowName, RowData)
```

<a id="sym-1324783"></a>

## FDataTableImporterJSON::ReadStruct

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 842 · function

```
bool FDataTableImporterJSON::ReadStruct(const TSharedRef<FJsonObject> & InParsedObject,UScriptStruct * InStruct,const FName InRowName,void * InStructData)
```

AST · строки 842–953

```
846 Если (InStruct == TBaseStructure<FInstancedStruct>::Get())
848   Объявляет — FInstancedStruct* Instanced = static_cast<FInstancedStruct*>(InStructData);
849   Объявляет — FString StructPathName;
850   Если (!InParsedObject->TryGetStringField(UE::DataTableJSON::InstancedStructTypeFieldName, StructPathName) || StructPathName.IsEmpty())
854     Вызывает Instanced->Reset()
855     Возвращает true
859   Объявляет — FCoreRedirectObjectName OldName(StructPathName);
860   Объявляет — FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName( ECoreRedirectFlags::Type_Struct, OldName, ECoreRedirectMatchFlags::AllowPartialMatch);
862   Если (OldName != NewName)
864     Записывает в StructPathName значение NewName.ToString()
867   Объявляет — UScriptStruct* StructTypePtr = LoadObject<UScriptStruct>(nullptr, *StructPathName);
868   Если (!StructTypePtr)
870     Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%s' InstancedStruct type '%s' could not be resolved."), *InRowName.ToString(), *StructPathName))
872     Вызывает Instanced->Reset()
873     Возвращает false
875   Вызывает Instanced->InitializeAs(StructTypePtr)
876   Возвращает ReadStruct(InParsedObject, StructTypePtr, InRowName, Instanced->GetMutableMemory())
880 Объявляет — TArray<FString> TempPropertyImportNames;
881 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
883   Объявляет — FProperty* BaseProp = *It;
884   Вызывает check(BaseProp)
886   Объявляет — const FString ColumnName = DataTableUtils::GetPropertyExportName(BaseProp);
888   Объявляет — TSharedPtr<FJsonValue> ParsedPropertyValue;
889   Вызывает DataTableUtils::GetPropertyImportNames(BaseProp, TempPropertyImportNames)
890   Перебор — for (const FString& PropertyName : TempPropertyImportNames)
892     Записывает в ParsedPropertyValue значение InParsedObject->TryGetField(PropertyName)
893     Если (ParsedPropertyValue.IsValid())
895       Выходит из ближайшего цикла или switch — break;
899   Если (!ParsedPropertyValue.IsValid())
901     Ветка препроцессора — #if WITH_EDITOR
904       Объявляет — static const FName DataTableImportOptionalMetadataKey("DataTableImportOptional");
905       Если (BaseProp->HasMetaData(DataTableImportOptionalMetadataKey))
907         Переходит к следующей итерации — continue;
911     Если (!DataTable->bIgnoreMissingFields)
913       Вызывает ImportProblems.Add(FString::Printf(TEXT("Row '%s' is missing an entry for '%s'."), *InRowName.ToString(), *ColumnName))
916     Переходит к следующей итерации — continue;
919   Если (BaseProp->ArrayDim == 1)
921     Объявляет — void* Data = BaseProp->ContainerPtrToValuePtr<void>(InStructData, 0);
922     Вызывает ReadStructEntry(ParsedPropertyValue.ToSharedRef(), InRowName, ColumnName, InStructData, BaseProp, Data)
924   Иначе
926     Объявляет — const TCHAR* const ParsedPropertyType = UE::DataTableJSON::JSONTypeToString(ParsedPropertyValue->Type);
928     Объявляет — const TArray< TSharedPtr<FJsonValue> >* PropertyValuesPtr;
929     Если (!ParsedPropertyValue->TryGetArray(PropertyValuesPtr))
931       Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Array, got %s."), *ColumnName, *InRowName.ToString(), ParsedPropertyType))
932       Возвращает false
935     Если (BaseProp->ArrayDim != PropertyValuesPtr->Num())
937       Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is a static sized array with %d elements, but we have %d values to import"), *ColumnName, *InRowName.ToString(), BaseProp->ArrayDim, PropertyValuesPtr->Num()))
940     Цикл — for (int32 ArrayEntryIndex = 0; ArrayEntryIndex < BaseProp->ArrayDim; ++ArrayEntryIndex)
942       Если (PropertyValuesPtr->IsValidIndex(ArrayEntryIndex))
944         Объявляет — void* Data = BaseProp->ContainerPtrToValuePtr<void>(InStructData, ArrayEntryIndex);
945         Объявляет — const TSharedPtr<FJsonValue>& PropertyValueEntry = (*PropertyValuesPtr)[ArrayEntryIndex];
946         Вызывает ReadContainerEntry(PropertyValueEntry.ToSharedRef(), InRowName, ColumnName, ArrayEntryIndex, BaseProp, Data)
952 Возвращает true
```

<a id="sym-1324784"></a>

## FDataTableImporterJSON::ReadStructEntry

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 955 · function

```
bool FDataTableImporterJSON::ReadStructEntry(const TSharedRef<FJsonValue> & InParsedPropertyValue,const FName InRowName,const FString & InColumnName,const void * InRowData,FProperty * InProperty,void * InPropertyData)
```

AST · строки 955–1145

```
957 Объявляет — const TCHAR* const ParsedPropertyType = UE::DataTableJSON::JSONTypeToString(InParsedPropertyValue->Type);
959 Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(InProperty))
961   Объявляет — FString EnumValue;
962   Если (InParsedPropertyValue->TryGetString(EnumValue))
964     Объявляет — FString Error = DataTableUtils::AssignStringToProperty(EnumValue, InProperty, (uint8*)InRowData);
965     Если (!Error.IsEmpty())
967       Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' has invalid enum value: %s."), *InColumnName, *InRowName.ToString(), *EnumValue))
968       Возвращает false
971   Иначе
973     Объявляет — int64 PropertyValue = 0;
974     Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
976       Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Integer, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
977       Возвращает false
980     Вызывает EnumProp->GetUnderlyingProperty()->SetIntPropertyValue(InPropertyData, PropertyValue)
983 Иначе
983   Если (FNumericProperty *NumProp = CastField<FNumericProperty>(InProperty))
985     Объявляет — FString EnumValue;
986     Если (NumProp->IsEnum() && InParsedPropertyValue->TryGetString(EnumValue))
988       Объявляет — FString Error = DataTableUtils::AssignStringToProperty(EnumValue, InProperty, (uint8*)InRowData);
989       Если (!Error.IsEmpty())
991         Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' has invalid enum value: %s."), *InColumnName, *InRowName.ToString(), *EnumValue))
992         Возвращает false
995     Иначе
995       Если (NumProp->IsInteger())
997         Объявляет — int64 PropertyValue = 0;
998         Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
1000           Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Integer, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1001           Возвращает false
1004         Вызывает NumProp->SetIntPropertyValue(InPropertyData, PropertyValue)
1006       Иначе
1008         Объявляет — double PropertyValue = 0.0;
1009         Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
1011           Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Double, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1012           Возвращает false
1015         Вызывает NumProp->SetFloatingPointPropertyValue(InPropertyData, PropertyValue)
1018   Иначе
1018     Если (FBoolProperty* BoolProp = CastField<FBoolProperty>(InProperty))
1020       Объявляет — bool PropertyValue = false;
1021       Если (!InParsedPropertyValue->TryGetBool(PropertyValue))
1023         Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Boolean, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1024         Возвращает false
1027       Вызывает BoolProp->SetPropertyValue(InPropertyData, PropertyValue)
1029     Иначе
1029       Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProperty))
1031         Объявляет — const TArray< TSharedPtr<FJsonValue> >* PropertyValuesPtr;
1032         Если (!InParsedPropertyValue->TryGetArray(PropertyValuesPtr))
1034           Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Array, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1035           Возвращает false
1038         Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, InPropertyData);
1039         Вызывает ArrayHelper.EmptyValues()
1040         Перебор — for (const TSharedPtr<FJsonValue>& PropertyValueEntry : *PropertyValuesPtr)
1042           Объявляет — const int32 NewEntryIndex = ArrayHelper.AddValue();
1043           Объявляет — uint8* ArrayEntryData = ArrayHelper.GetRawPtr(NewEntryIndex);
1044           Вызывает ReadContainerEntry(PropertyValueEntry.ToSharedRef(), InRowName, InColumnName, NewEntryIndex, ArrayProp->Inner, ArrayEntryData)
1047       Иначе
1047         Если (FSetProperty* SetProp = CastField<FSetProperty>(InProperty))
1049           Объявляет — const TArray< TSharedPtr<FJsonValue> >* PropertyValuesPtr;
1050           Если (!InParsedPropertyValue->TryGetArray(PropertyValuesPtr))
1052             Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Array, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1053             Возвращает false
1056           Объявляет — FScriptSetHelper SetHelper(SetProp, InPropertyData);
1057           Вызывает SetHelper.EmptyElements()
1058           Перебор — for (const TSharedPtr<FJsonValue>& PropertyValueEntry : *PropertyValuesPtr)
1060             Объявляет — const int32 NewEntryIndex = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
1061             Объявляет — uint8* SetEntryData = SetHelper.GetElementPtr(NewEntryIndex);
1062             Вызывает ReadContainerEntry(PropertyValueEntry.ToSharedRef(), InRowName, InColumnName, NewEntryIndex, SetHelper.GetElementProperty(), SetEntryData)
1064           Вызывает SetHelper.Rehash()
1066         Иначе
1066           Если (FMapProperty* MapProp = CastField<FMapProperty>(InProperty))
1068             Объявляет — const TSharedPtr<FJsonObject>* PropertyValue;
1069             Если (!InParsedPropertyValue->TryGetObject(PropertyValue))
1071               Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected Object, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1072               Возвращает false
1075             Объявляет — FScriptMapHelper MapHelper(MapProp, InPropertyData);
1076             Вызывает MapHelper.EmptyValues()
1077             Перебор — for (const auto& PropertyValuePair : (*PropertyValue)->Values)
1079               Объявляет — const int32 NewEntryIndex = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
1080               Объявляет — uint8* MapKeyData = MapHelper.GetKeyPtr(NewEntryIndex);
1081               Объявляет — uint8* MapValueData = MapHelper.GetValuePtr(NewEntryIndex);
1084               Объявляет — const FString KeyError = DataTableUtils::AssignStringToPropertyDirect(*PropertyValuePair.Key, MapHelper.GetKeyProperty(), MapKeyData);
1085               Если (KeyError.Len() > 0)
1087                 Вызывает MapHelper.RemoveAt(NewEntryIndex)
1088                 Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning key '%s' to property '%s' on row '%s' : %s"), *PropertyValuePair.Key, *InColumnName, *InRowName.ToString(), *KeyError))
1089                 Возвращает false
1092               Если (!ReadContainerEntry(PropertyValuePair.Value.ToSharedRef(), InRowName, InColumnName, NewEntryIndex, MapHelper.GetValueProperty(), MapValueData))
1094                 Вызывает MapHelper.RemoveAt(NewEntryIndex)
1095                 Возвращает false
1098             Вызывает MapHelper.Rehash()
1100           Иначе
1100             Если (FStructProperty* StructProp = CastField<FStructProperty>(InProperty))
1102               Объявляет — const TSharedPtr<FJsonObject>* PropertyValue = nullptr;
1103               Если (InParsedPropertyValue->TryGetObject(PropertyValue))
1105                 Возвращает ReadStruct(PropertyValue->ToSharedRef(), StructProp->Struct, InRowName, InPropertyData)
1107               Иначе
1110                 Объявляет — FString PropertyValueString;
1111                 Если (!InParsedPropertyValue->TryGetString(PropertyValueString))
1113                   Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected String, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1114                   Возвращает false
1117                 Объявляет — const FString Error = DataTableUtils::AssignStringToProperty(PropertyValueString, InProperty, (uint8*)InRowData);
1118                 Если (Error.Len() > 0)
1120                   Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning string '%s' to property '%s' on row '%s' : %s"), *PropertyValueString, *InColumnName, *InRowName.ToString(), *Error))
1121                   Возвращает false
1124                 Возвращает true
1127             Иначе
1129               Объявляет — FString PropertyValue;
1130               Если (!InParsedPropertyValue->TryGetString(PropertyValue))
1132                 Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected String, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1133                 Возвращает false
1136               Объявляет — const FString Error = DataTableUtils::AssignStringToProperty(PropertyValue, InProperty, (uint8*)InRowData);
1137               Если (Error.Len() > 0)
1139                 Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning string '%s' to property '%s' on row '%s' : %s"), *PropertyValue, *InColumnName, *InRowName.ToString(), *Error))
1140                 Возвращает false
1144 Возвращает true
```

<a id="sym-1324785"></a>

## FDataTableImporterJSON::ReadContainerEntry

Source/Runtime/Engine/Private/DataTableJSON.cpp, строка 1147 · function

```
bool FDataTableImporterJSON::ReadContainerEntry(const TSharedRef<FJsonValue> & InParsedPropertyValue,const FName InRowName,const FString & InColumnName,const int32 InArrayEntryIndex,FProperty * InProperty,void * InPropertyData)
```

AST · строки 1147–1281

```
1149 Объявляет — const TCHAR* const ParsedPropertyType = UE::DataTableJSON::JSONTypeToString(InParsedPropertyValue->Type);
1151 Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(InProperty))
1153   Объявляет — FString EnumValue;
1154   Если (InParsedPropertyValue->TryGetString(EnumValue))
1156     Объявляет — FString Error = DataTableUtils::AssignStringToPropertyDirect(EnumValue, InProperty, (uint8*)InPropertyData);
1157     Если (!Error.IsEmpty())
1159       Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' has invalid enum value: %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), *EnumValue))
1160       Возвращает false
1163   Иначе
1165     Объявляет — int64 PropertyValue = 0;
1166     Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
1168       Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' is the incorrect type. Expected Integer, got %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1169       Возвращает false
1172     Вызывает EnumProp->GetUnderlyingProperty()->SetIntPropertyValue(InPropertyData, PropertyValue)
1175 Иначе
1175   Если (FNumericProperty *NumProp = CastField<FNumericProperty>(InProperty))
1177     Объявляет — FString EnumValue;
1178     Если (NumProp->IsEnum() && InParsedPropertyValue->TryGetString(EnumValue))
1180       Объявляет — FString Error = DataTableUtils::AssignStringToPropertyDirect(EnumValue, InProperty, (uint8*)InPropertyData);
1181       Если (!Error.IsEmpty())
1183         Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' has invalid enum value: %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), *EnumValue))
1184         Возвращает false
1187     Иначе
1187       Если (NumProp->IsInteger())
1189         Объявляет — int64 PropertyValue = 0;
1190         Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
1192           Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' is the incorrect type. Expected Integer, got %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1193           Возвращает false
1196         Вызывает NumProp->SetIntPropertyValue(InPropertyData, PropertyValue)
1198       Иначе
1200         Объявляет — double PropertyValue = 0.0;
1201         Если (!InParsedPropertyValue->TryGetNumber(PropertyValue))
1203           Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' is the incorrect type. Expected Double, got %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1204           Возвращает false
1207         Вызывает NumProp->SetFloatingPointPropertyValue(InPropertyData, PropertyValue)
1210   Иначе
1210     Если (FBoolProperty* BoolProp = CastField<FBoolProperty>(InProperty))
1212       Объявляет — bool PropertyValue = false;
1213       Если (!InParsedPropertyValue->TryGetBool(PropertyValue))
1215         Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' is the incorrect type. Expected Boolean, got %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1216         Возвращает false
1219       Вызывает BoolProp->SetPropertyValue(InPropertyData, PropertyValue)
1221     Иначе
1221       Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProperty))
1224         Возвращает false
1226       Иначе
1226         Если (FSetProperty* SetProp = CastField<FSetProperty>(InProperty))
1229           Возвращает false
1231         Иначе
1231           Если (FMapProperty* MapProp = CastField<FMapProperty>(InProperty))
1234             Возвращает false
1236           Иначе
1236             Если (FStructProperty* StructProp = CastField<FStructProperty>(InProperty))
1238               Объявляет — const TSharedPtr<FJsonObject>* PropertyValue = nullptr;
1239               Если (InParsedPropertyValue->TryGetObject(PropertyValue))
1241                 Возвращает ReadStruct(PropertyValue->ToSharedRef(), StructProp->Struct, InRowName, InPropertyData)
1243               Иначе
1246                 Объявляет — FString PropertyValueString;
1247                 Если (!InParsedPropertyValue->TryGetString(PropertyValueString))
1249                   Вызывает ImportProblems.Add(FString::Printf(TEXT("Property '%s' on row '%s' is the incorrect type. Expected String, got %s."), *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1250                   Возвращает false
1253                 Объявляет — const FString Error = DataTableUtils::AssignStringToPropertyDirect(PropertyValueString, InProperty, (uint8*)InPropertyData);
1254                 Если (Error.Len() > 0)
1256                   Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning string '%s' to entry %d on property '%s' on row '%s' : %s"), *PropertyValueString, InArrayEntryIndex, *InColumnName, *InRowName.ToString(), *Error))
1257                   Возвращает false
1260                 Возвращает true
1263             Иначе
1265               Объявляет — FString PropertyValue;
1266               Если (!InParsedPropertyValue->TryGetString(PropertyValue))
1268                 Вызывает ImportProblems.Add(FString::Printf(TEXT("Entry %d on property '%s' on row '%s' is the incorrect type. Expected String, got %s."), InArrayEntryIndex, *InColumnName, *InRowName.ToString(), ParsedPropertyType))
1269                 Возвращает false
1272               Объявляет — const FString Error = DataTableUtils::AssignStringToPropertyDirect(PropertyValue, InProperty, (uint8*)InPropertyData);
1273               Если (Error.Len() > 0)
1275                 Вызывает ImportProblems.Add(FString::Printf(TEXT("Problem assigning string '%s' to entry %d on property '%s' on row '%s' : %s"), *PropertyValue, InArrayEntryIndex, *InColumnName, *InRowName.ToString(), *Error))
1276                 Возвращает false
1280 Возвращает true
```

<a id="sym-1324786"></a>

## DataTableJSONUtils::GetKeyFieldName

Source/Runtime/Engine/Private/DataTableJSON.h, строка 25 · prototype

```
FString DataTableJSONUtils::GetKeyFieldName(const UDataTable & InDataTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324762)

Комментарий исходника

```
Returns what string is used as the key/name field for a data table
```

<a id="sym-1324787"></a>

## TDataTableExporterJSON::TDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.h, строка 39 · prototype

```
TDataTableExporterJSON::TDataTableExporterJSON(const EDataTableExportFlags InDTExportFlags,TSharedRef<FDataTableJsonWriter> InJsonWriter)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324764)

<a id="sym-1324788"></a>

## TDataTableExporterJSON::~TDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.h, строка 41 · prototype

```
TDataTableExporterJSON::~TDataTableExporterJSON()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324765)

<a id="sym-1324789"></a>

## TDataTableExporterJSON::WriteTable

Source/Runtime/Engine/Private/DataTableJSON.h, строка 44 · prototype

```
bool TDataTableExporterJSON::WriteTable(const UDataTable & InDataTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324766)

Комментарий исходника

```
Writes the data table out as an array of objects
```

<a id="sym-1324790"></a>

## TDataTableExporterJSON::WriteTableAsObject

Source/Runtime/Engine/Private/DataTableJSON.h, строка 47 · prototype

```
bool TDataTableExporterJSON::WriteTableAsObject(const UDataTable & InDataTable)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324767)

Комментарий исходника

```
Writes the data table out as a named object with each row being a sub value on that object
```

<a id="sym-1324791"></a>

## TDataTableExporterJSON::WriteRow

Source/Runtime/Engine/Private/DataTableJSON.h, строка 50 · prototype

```
bool TDataTableExporterJSON::WriteRow(const UScriptStruct * InRowStruct,const void * InRowData,const FString * FieldToSkip=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324768)

Комментарий исходника

```
Writes out a single row
```

<a id="sym-1324792"></a>

## TDataTableExporterJSON::WriteStruct

Source/Runtime/Engine/Private/DataTableJSON.h, строка 53 · prototype

```
bool TDataTableExporterJSON::WriteStruct(const UScriptStruct * InStruct,const void * InStructData,const FString * FieldToSkip=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324769)

Комментарий исходника

```
Writes the contents of a single row
```

<a id="sym-1324793"></a>

## TDataTableExporterJSON::WriteStructUsingFieldIterator

Source/Runtime/Engine/Private/DataTableJSON.h, строка 57 · prototype

```
bool TDataTableExporterJSON::WriteStructUsingFieldIterator(const UScriptStruct * InStruct,const void * InStructData,const FString * FieldToSkip=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324770)

Комментарий исходника

```
~ Field iterator based methods BEGIN
```

<a id="sym-1324794"></a>

## TDataTableExporterJSON::WriteStructEntry

Source/Runtime/Engine/Private/DataTableJSON.h, строка 58 · prototype

```
bool TDataTableExporterJSON::WriteStructEntry(const void * InRowData,const FProperty * InProperty,const void * InPropertyData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324771)

<a id="sym-1324795"></a>

## TDataTableExporterJSON::WriteContainerEntry

Source/Runtime/Engine/Private/DataTableJSON.h, строка 59 · prototype

```
bool TDataTableExporterJSON::WriteContainerEntry(const FProperty * InProperty,const void * InPropertyData,const FString * InIdentifier=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324772)

<a id="sym-1324796"></a>

## TDataTableExporterJSON::WriteStructUsingVisitor

Source/Runtime/Engine/Private/DataTableJSON.h, строка 63 · prototype

```
bool TDataTableExporterJSON::WriteStructUsingVisitor(TNotNull<const UScriptStruct * > InStruct,const void * InStructData,const FString * FieldToSkip=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324773)

Комментарий исходника

```
~ PropertyVisitor based methods BEGIN
```

<a id="sym-1324797"></a>

## TDataTableExporterJSON::WriteVisitedEntry

Source/Runtime/Engine/Private/DataTableJSON.h, строка 64 · prototype

```
EPropertyVisitorControlFlow TDataTableExporterJSON::WriteVisitedEntry(TNotNull<const FProperty * > InProperty,const void * InPropertyData,const FString * InIdentifier=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324777)

<a id="sym-1324798"></a>

## FDataTableExporterJSON::FDataTableExporterJSON

Source/Runtime/Engine/Private/DataTableJSON.h, строка 80 · prototype

```
FDataTableExporterJSON::FDataTableExporterJSON(const EDataTableExportFlags InDTExportFlags,FString & OutExportText)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324763)

<a id="sym-1324799"></a>

## FDataTableImporterJSON::FDataTableImporterJSON

Source/Runtime/Engine/Private/DataTableJSON.h, строка 88 · prototype

```
FDataTableImporterJSON::FDataTableImporterJSON(UDataTable & InDataTable,const FString & InJSONData,TArray<FString> & OutProblems)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324778)

<a id="sym-1324800"></a>

## FDataTableImporterJSON::~FDataTableImporterJSON

Source/Runtime/Engine/Private/DataTableJSON.h, строка 90 · prototype

```
FDataTableImporterJSON::~FDataTableImporterJSON()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324779)

<a id="sym-1324801"></a>

## FDataTableImporterJSON::ReadTable

Source/Runtime/Engine/Private/DataTableJSON.h, строка 92 · prototype

```
bool FDataTableImporterJSON::ReadTable()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324780)

<a id="sym-1324802"></a>

## FDataTableImporterJSON::AddRow

Source/Runtime/Engine/Private/DataTableJSON.h, строка 93 · prototype

```
bool FDataTableImporterJSON::AddRow(bool bRemoveDuplicate=false,FName * OutRowName=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324781)

<a id="sym-1324803"></a>

## FDataTableImporterJSON::ReadRow

Source/Runtime/Engine/Private/DataTableJSON.h, строка 96 · prototype

```
bool FDataTableImporterJSON::ReadRow(const TSharedRef<FJsonObject> & InParsedTableRowObject,const int32 InRowIdx,bool bRemoveDuplicate=false,FName * OutRowName=nullptr)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324782)

<a id="sym-1324804"></a>

## FDataTableImporterJSON::ReadStruct

Source/Runtime/Engine/Private/DataTableJSON.h, строка 98 · prototype

```
bool FDataTableImporterJSON::ReadStruct(const TSharedRef<FJsonObject> & InParsedObject,UScriptStruct * InStruct,const FName InRowName,void * InStructData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324783)

<a id="sym-1324805"></a>

## FDataTableImporterJSON::ReadStructEntry

Source/Runtime/Engine/Private/DataTableJSON.h, строка 100 · prototype

```
bool FDataTableImporterJSON::ReadStructEntry(const TSharedRef<FJsonValue> & InParsedPropertyValue,const FName InRowName,const FString & InColumnName,const void * InRowData,FProperty * InProperty,void * InPropertyData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324784)

<a id="sym-1324806"></a>

## FDataTableImporterJSON::ReadContainerEntry

Source/Runtime/Engine/Private/DataTableJSON.h, строка 102 · prototype

```
bool FDataTableImporterJSON::ReadContainerEntry(const TSharedRef<FJsonValue> & InParsedPropertyValue,const FName InRowName,const FString & InColumnName,const int32 InArrayEntryIndex,FProperty * InProperty,void * InPropertyData)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324785)

<a id="sym-1324807"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogDataTable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1324808"></a>

## DataTableUtilsImpl::GetSourceString

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 18 · function

```
FString DataTableUtilsImpl::GetSourceString(const FText & Text)
```

AST · строки 18–25

```
20 Если (const FString* SourceString = FTextInspector::GetSourceString(Text))
22   Возвращает *SourceString
24 Возвращает Text.ToString()
```

<a id="sym-1324809"></a>

## DataTableUtilsImpl::AssignStringToPropertyDirect

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 27 · function

```
void DataTableUtilsImpl::AssignStringToPropertyDirect(const FString & InString,const FProperty * InProp,uint8 * InData,const int32 InPortFlags,FStringOutputDevice & OutImportError)
```

AST · строки 27–81

```
29 Объявляет — auto DoImportText = [&](const FString& InStringToImport) { InProp->ImportText_Direct(*InStringToImport, InData, nullptr, InPortFlags, &OutImportError); };
34 Объявляет — bool bNeedsImport = true;
36 Объявляет — UEnum* Enum = nullptr;
38 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProp))
40   Записывает в Enum значение EnumProp->GetEnum()
42 Иначе
42   Если (const FByteProperty* ByteProp = CastField<const FByteProperty>(InProp))
44     Если (ByteProp->IsEnum())
46       Записывает в Enum значение ByteProp->GetIntPropertyEnum()
50 Если (Enum)
54   Объявляет — const int32 EnumIndex = Enum->GetIndexByNameString(InString);
55   Если (EnumIndex == INDEX_NONE)
58     Цикл — for(int32 EnumEntryIndex = 0; EnumEntryIndex < Enum->NumEnums(); ++EnumEntryIndex)
60       Объявляет — const FText FriendlyEnumEntryName = Enum->GetDisplayNameTextByIndex(EnumEntryIndex);
61       Если ((FriendlyEnumEntryName.ToString() == InString) || (GetSourceString(FriendlyEnumEntryName) == InString))
64         Объявляет — FString StringToImport = Enum->GetNameStringByIndex(EnumEntryIndex);
65         Если (!Enum->IsA<UUserDefinedEnum>())
67           Вызывает UE_LOGF(LogDataTable, Warning, "Could not a find matching enum entry for '%ls', but did find a matching display name. Will import using the enum entry corresponding to that display name ('%ls')", *InString, *StringToImport)
69         Вызывает DoImportText(StringToImport)
70         Записывает в bNeedsImport значение false
71         Выходит из ближайшего цикла или switch — break;
77 Если (bNeedsImport)
79   Вызывает DoImportText(InString)
```

<a id="sym-1324810"></a>

## DataTableUtilsImpl::AssignStringToPropertyDirect::__anona505590b0102

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 30 · function

```
DataTableUtilsImpl::AssignStringToPropertyDirect::__anona505590b0102(const FString& InStringToImport)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [&]
31 Вызывает InProp->ImportText_Direct(*InStringToImport, InData, nullptr, InPortFlags, &OutImportError)
```

<a id="sym-1324811"></a>

## DataTableUtilsImpl::AssignStringToProperty

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 83 · function

```
void DataTableUtilsImpl::AssignStringToProperty(const FString & InString,const FProperty * InProp,uint8 * InData,const int32 InIndex,const int32 InPortFlags,FStringOutputDevice & OutImportError)
```

AST · строки 83–87

```
85 Объявляет — uint8* ValuePtr = InProp->ContainerPtrToValuePtr<uint8>(InData, InIndex);
86 Вызывает AssignStringToPropertyDirect(InString, InProp, ValuePtr, InPortFlags, OutImportError)
```

<a id="sym-1324812"></a>

## DataTableUtilsImpl::GetPropertyValueAsStringDirect

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 89 · function

```
void DataTableUtilsImpl::GetPropertyValueAsStringDirect(const FProperty * InProp,const uint8 * InData,const int32 InPortFlags,const EDataTableExportFlags InDTExportFlags,FString & OutString)
```

AST · строки 89–215

```
91 Ветка препроцессора — #if WITH_EDITOR
92   Если (InPortFlags & PPF_PropertyWindow)
94     Объявляет — auto ExportStructAsJson = [InDTExportFlags](const UScriptStruct* InStruct, const void* InStructData) -> FString { FString JsonOutputStr; { TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonOutputStr); JsonWriter->WriteObjectStart(); FDataTableExporterJSON(InDTExportFlags, JsonWriter).WriteStruct(InStruct, InStructData); JsonWriter->WriteObjectEnd(); JsonWriter->Close(); } JsonOutputStr.ReplaceInline(TEXT("\t"), TEXT(""), ESearchCase::CaseSensitive); JsonOutputStr.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive); JsonOutputStr.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive); return JsonOutputStr; };
114     Объявляет — const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(InProp);
115     Объявляет — const FSetProperty* SetProp = CastField<const FSetProperty>(InProp);
116     Объявляет — const FMapProperty* MapProp = CastField<const FMapProperty>(InProp);
118     Если (ArrayProp && ArrayProp->Inner->IsA<FStructProperty>() && EnumHasAnyFlags(InDTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
120       Объявляет — const FStructProperty* StructInner = CastFieldChecked<const FStructProperty>(ArrayProp->Inner);
122       Вызывает OutString.AppendChar('(')
124       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, InData);
125       Цикл — for (int32 ArrayEntryIndex = 0; ArrayEntryIndex < ArrayHelper.Num(); ++ArrayEntryIndex)
127         Если (ArrayEntryIndex > 0)
129           Вызывает OutString.AppendChar(',')
130           Вызывает OutString.AppendChar(' ')
133         Объявляет — const uint8* ArrayEntryData = ArrayHelper.GetRawPtr(ArrayEntryIndex);
134         Вызывает OutString.Append(ExportStructAsJson(StructInner->Struct, ArrayEntryData))
137       Вызывает OutString.AppendChar(')')
138       Завершает вызов без значения
140     Иначе
140       Если (SetProp && SetProp->ElementProp->IsA<FStructProperty>() && EnumHasAnyFlags(InDTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
142         Объявляет — const FStructProperty* StructInner = CastFieldChecked<const FStructProperty>(SetProp->ElementProp);
144         Вызывает OutString.AppendChar('(')
146         Объявляет — FScriptSetHelper SetHelper(SetProp, InData);
147         Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
149           Если (It.GetLogicalIndex() > 0)
151             Вызывает OutString.AppendChar(',')
152             Вызывает OutString.AppendChar(' ')
155           Объявляет — const uint8* SetEntryData = SetHelper.GetElementPtr(It);
156           Вызывает OutString.Append(ExportStructAsJson(StructInner->Struct, SetEntryData))
159         Вызывает OutString.AppendChar(')')
160         Завершает вызов без значения
162       Иначе
162         Если (MapProp)
164           Вызывает OutString.AppendChar('(')
166           Объявляет — FScriptMapHelper MapHelper(MapProp, InData);
167           Цикл — for (FScriptMapHelper::FIterator It(MapHelper); It; ++It)
169             Если (It.GetLogicalIndex() > 0)
171               Вызывает OutString.AppendChar(',')
172               Вызывает OutString.AppendChar(' ')
175             Объявляет — const uint8* MapKeyData = MapHelper.GetKeyPtr(It);
176             Объявляет — const uint8* MapValueData = MapHelper.GetValuePtr(It);
178             Вызывает OutString.AppendChar('"')
179             Вызывает GetPropertyValueAsStringDirect(MapHelper.GetKeyProperty(), MapKeyData, InPortFlags, InDTExportFlags, OutString)
180             Вызывает OutString.AppendChar('"')
182             Вызывает OutString.Append(TEXT(" = "))
184             Если (MapHelper.GetValueProperty()->IsA<FStructProperty>() && EnumHasAnyFlags(InDTExportFlags, EDataTableExportFlags::UseJsonObjectsForStructs))
186               Объявляет — const FStructProperty* StructMapValue = CastFieldChecked<const FStructProperty>(MapHelper.GetValueProperty());
187               Вызывает OutString.Append(ExportStructAsJson(StructMapValue->Struct, MapValueData))
189             Иначе
191               Вызывает GetPropertyValueAsStringDirect(MapHelper.GetValueProperty(), MapValueData, InPortFlags, InDTExportFlags, OutString)
195           Вызывает OutString.AppendChar(')')
196           Завершает вызов без значения
198         Иначе
198           Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp))
200             Вызывает OutString.Append(ExportStructAsJson(StructProp->Struct, InData))
201             Завершает вызов без значения
206 Если (EnumHasAnyFlags(InDTExportFlags, EDataTableExportFlags::UseSimpleText) && InProp->IsA<FTextProperty>())
208   Объявляет — const FTextProperty* TextProp = CastFieldChecked<const FTextProperty>(InProp);
209   Объявляет — const FText& TextValue = TextProp->GetPropertyValue(InData);
210   Вызывает OutString.Append(TextValue.ToString())
211   Завершает вызов без значения
214 Вызывает InProp->ExportText_Direct(OutString, InData, InData, nullptr, InPortFlags)
```

<a id="sym-1324813"></a>

## DataTableUtilsImpl::GetPropertyValueAsStringDirect::__anona505590b0202

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 95 · function

```
FString DataTableUtilsImpl::GetPropertyValueAsStringDirect::__anona505590b0202(const UScriptStruct* InStruct, const void* InStructData)
```

Лямбда AST · строки 95–112

```
94 Захват лямбды — [InDTExportFlags]
96 Объявляет — FString JsonOutputStr;
98 Объявляет — TSharedRef<TJsonWriter<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TPrettyJsonPrintPolicy<TCHAR>>::Create(&JsonOutputStr);
100 Вызывает JsonWriter->WriteObjectStart()
101 Вызывает FDataTableExporterJSON(InDTExportFlags, JsonWriter).WriteStruct(InStruct, InStructData)
102 Вызывает JsonWriter->WriteObjectEnd()
104 Вызывает JsonWriter->Close()
107 Вызывает JsonOutputStr.ReplaceInline(TEXT("\t"), TEXT(""), ESearchCase::CaseSensitive)
108 Вызывает JsonOutputStr.ReplaceInline(TEXT("\r"), TEXT(""), ESearchCase::CaseSensitive)
109 Вызывает JsonOutputStr.ReplaceInline(TEXT("\n"), TEXT(" "), ESearchCase::CaseSensitive)
111 Возвращает JsonOutputStr
```

<a id="sym-1324814"></a>

## DataTableUtilsImpl::GetPropertyValueAsString

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 217 · function

```
void DataTableUtilsImpl::GetPropertyValueAsString(const FProperty * InProp,const uint8 * InData,const int32 InIndex,const int32 InPortFlags,const EDataTableExportFlags InDTExportFlags,FString & OutString)
```

AST · строки 217–221

```
219 Объявляет — const uint8* ValuePtr = InProp->ContainerPtrToValuePtr<uint8>(InData, InIndex);
220 Возвращает GetPropertyValueAsStringDirect(InProp, ValuePtr, InPortFlags, InDTExportFlags, OutString)
```

<a id="sym-1324815"></a>

## DataTableUtils::AssignStringToPropertyDirect

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 225 · function

```
FString DataTableUtils::AssignStringToPropertyDirect(const FString & InString,const FProperty * InProp,uint8 * InData)
```

AST · строки 225–235

```
227 Объявляет — FStringOutputDevice ImportError;
228 Если (InProp && IsSupportedTableProperty(InProp))
230   Вызывает DataTableUtilsImpl::AssignStringToPropertyDirect(InString, InProp, InData, PPF_ExternalEditor, ImportError)
233 Объявляет — FString Error = ImportError;
234 Возвращает Error
```

<a id="sym-1324816"></a>

## DataTableUtils::AssignStringToProperty

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 237 · function

```
FString DataTableUtils::AssignStringToProperty(const FString & InString,const FProperty * InProp,uint8 * InData)
```

AST · строки 237–278

```
239 Объявляет — FStringOutputDevice ImportError;
240 Если (InProp && IsSupportedTableProperty(InProp))
242   Если (InProp->ArrayDim == 1)
244     Вызывает DataTableUtilsImpl::AssignStringToProperty(InString, InProp, InData, 0, PPF_ExternalEditor, ImportError)
246   Иначе
248     Если (InString.Len() >= 2 && InString[0] == '(' && InString[InString.Len() - 1] == ')')
251       Объявляет — FString StringToSplit = InString.Mid(1, InString.Len() - 2);
253       Объявляет — TArray<FString> Values;
254       Вызывает StringToSplit.ParseIntoArray(Values, TEXT(","), 1)
256       Если (InProp->ArrayDim != Values.Num())
258         Вызывает UE_LOGF(LogDataTable, Warning, "%ls - Array is %d elements large, but we have %d values to import", *InProp->GetName(), InProp->ArrayDim, Values.Num())
261       Цикл — for (int32 Index = 0; Index < InProp->ArrayDim; ++Index)
263         Если (Values.IsValidIndex(Index))
265           Вызывает DataTableUtilsImpl::AssignStringToProperty(Values[Index], InProp, InData, Index, PPF_Delimited, ImportError)
269     Иначе
271       Вызывает UE_LOGF(LogDataTable, Warning, "%ls - Malformed array string. It must start with '(' and end with ')'", *InProp->GetName())
276 Объявляет — FString Error = ImportError;
277 Возвращает Error
```

<a id="sym-1324817"></a>

## DataTableUtils::GetPropertyValueAsStringDirect

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 280 · function

```
FString DataTableUtils::GetPropertyValueAsStringDirect(const FProperty * InProp,const uint8 * InData,const EDataTableExportFlags InDTExportFlags)
```

AST · строки 280–290

```
282 Объявляет — FString Result;
284 Если (InProp && IsSupportedTableProperty(InProp))
286   Вызывает DataTableUtilsImpl::GetPropertyValueAsStringDirect(InProp, InData, PPF_ExternalEditor, InDTExportFlags, Result)
289 Возвращает Result
```

<a id="sym-1324818"></a>

## DataTableUtils::GetPropertyValueAsString

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 292 · function

```
FString DataTableUtils::GetPropertyValueAsString(const FProperty * InProp,const uint8 * InData,const EDataTableExportFlags InDTExportFlags)
```

AST · строки 292–321

```
294 Объявляет — FString Result;
296 Если (InProp && IsSupportedTableProperty(InProp))
298   Если (InProp->ArrayDim == 1)
300     Вызывает DataTableUtilsImpl::GetPropertyValueAsString(InProp, InData, 0, PPF_ExternalEditor, InDTExportFlags, Result)
302   Иначе
304     Вызывает Result.AppendChar('(')
306     Цикл — for(int32 Index = 0; Index < InProp->ArrayDim; ++Index)
308       Вызывает DataTableUtilsImpl::GetPropertyValueAsString(InProp, InData, Index, PPF_Delimited | PPF_ExternalEditor, InDTExportFlags, Result)
310       Если ((Index + 1) < InProp->ArrayDim)
312         Вызывает Result.AppendChar(',')
316     Вызывает Result.AppendChar(')')
320 Возвращает Result
```

<a id="sym-1324819"></a>

## DataTableUtils::GetPropertyValueAsTextDirect

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 323 · function

```
FText DataTableUtils::GetPropertyValueAsTextDirect(const FProperty * InProp,const uint8 * InData)
```

AST · строки 323–336

```
325 Объявляет — FText Result;
327 Если (InProp && IsSupportedTableProperty(InProp))
329   Объявляет — FString ExportedString;
330   Вызывает DataTableUtilsImpl::GetPropertyValueAsStringDirect(InProp, InData, PPF_PropertyWindow, EDataTableExportFlags::UseJsonObjectsForStructs, ExportedString)
332   Записывает в Result значение FText::FromString(MoveTemp(ExportedString))
335 Возвращает Result
```

<a id="sym-1324820"></a>

## DataTableUtils::GetPropertyValueAsText

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 338 · function

```
FText DataTableUtils::GetPropertyValueAsText(const FProperty * InProp,const uint8 * InData)
```

AST · строки 338–372

```
340 Объявляет — FText Result;
342 Если (InProp && IsSupportedTableProperty(InProp))
344   Объявляет — FString ExportedString;
346   Если (InProp->ArrayDim == 1)
348     Вызывает DataTableUtilsImpl::GetPropertyValueAsString(InProp, InData, 0, PPF_PropertyWindow, EDataTableExportFlags::UseJsonObjectsForStructs, ExportedString)
350   Иначе
352     Вызывает ExportedString.AppendChar('(')
354     Цикл — for(int32 Index = 0; Index < InProp->ArrayDim; ++Index)
356       Вызывает DataTableUtilsImpl::GetPropertyValueAsString(InProp, InData, Index, PPF_PropertyWindow | PPF_Delimited, EDataTableExportFlags::UseJsonObjectsForStructs, ExportedString)
358       Если ((Index + 1) < InProp->ArrayDim)
360         Вызывает ExportedString.AppendChar(',')
361         Вызывает ExportedString.AppendChar(' ')
365     Вызывает ExportedString.AppendChar(')')
368   Записывает в Result значение FText::FromString(MoveTemp(ExportedString))
371 Возвращает Result
```

<a id="sym-1324821"></a>

## DataTableUtils::GetStructPropertyNames

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 374 · function

```
TArray<FName> DataTableUtils::GetStructPropertyNames(const UStruct * InStruct)
```

AST · строки 374–382

```
376 Объявляет — TArray<FName> PropNames;
377 Цикл — for (TFieldIterator<const FProperty> It(InStruct); It; ++It)
379   Вызывает PropNames.Add(It->GetFName())
381 Возвращает PropNames
```

<a id="sym-1324822"></a>

## DataTableUtils::MakeValidName

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 384 · function

```
FName DataTableUtils::MakeValidName(const FString & InString)
```

AST · строки 384–405

```
386 Объявляет — FString InvalidChars(INVALID_NAME_CHARACTERS);
388 Объявляет — FString FixedString;
389 Объявляет — TArray<TCHAR, FString::AllocatorType>& FixedCharArray = FixedString.GetCharArray();
392 Цикл — for(int32 CharIdx=0; CharIdx<InString.Len(); CharIdx++)
395   Объявляет — FString Char = InString.Mid( CharIdx, 1 );
396   Если ( !InvalidChars.Contains(Char) )
399     Вызывает FixedCharArray.Add(Char[0])
402 Вызывает FixedCharArray.Add(0)
404 Возвращает FName(*FixedString)
```

<a id="sym-1324823"></a>

## DataTableUtils::IsSupportedTableProperty

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 407 · function

```
bool DataTableUtils::IsSupportedTableProperty(const FProperty * InProp)
```

AST · строки 407–429

```
409 Возвращает ( InProp && (InProp->IsA(FIntProperty::StaticClass()) || InProp->IsA(FNumericProperty::StaticClass()) || InProp->IsA(FDoubleProperty::StaticClass()) || InProp->IsA(FFloatProperty::StaticClass()) || InProp->IsA(FNameProperty::StaticClass()) || InProp->IsA(FStrProperty::StaticClass()) || InProp->IsA(FBoolProperty::StaticClass()) || InProp->IsA(FObjectPropertyBase::StaticClass()) || InProp->IsA(FStructProperty::StaticClass()) || InProp->IsA(FByteProperty::StaticClass()) || InProp->IsA(FTextProperty::StaticClass()) || InProp->IsA(FArrayProperty::StaticClass()) || InProp->IsA(FSetProperty::StaticClass()) || InProp->IsA(FMapProperty::StaticClass()) || InProp->IsA(FEnumProperty::StaticClass()) || InProp->IsA(FFieldPathProperty::StaticClass()) ) )
```

<a id="sym-1324824"></a>

## DataTableUtils::GetPropertyExportName

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 431 · function

```
FString DataTableUtils::GetPropertyExportName(const FProperty * Prop,const EDataTableExportFlags InDTExportFlags)
```

AST · строки 431–438

```
433 Если (!ensure(Prop))
435   Возвращает FString()
437 Возвращает Prop->GetAuthoredName()
```

<a id="sym-1324825"></a>

## DataTableUtils::GetPropertyImportNames

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 440 · function

```
TArray<FString> DataTableUtils::GetPropertyImportNames(const FProperty * Prop)
```

AST · строки 440–445

```
442 Объявляет — TArray<FString> Result;
443 Вызывает GetPropertyImportNames(Prop, Result)
444 Возвращает Result
```

<a id="sym-1324826"></a>

## DataTableUtils::GetPropertyImportNames

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 447 · function

```
void DataTableUtils::GetPropertyImportNames(const FProperty * Prop,TArray<FString> & OutResult)
```

AST · строки 447–455

```
449 Вызывает OutResult.Reset()
450 Если (ensure(Prop))
452   Вызывает OutResult.AddUnique(Prop->GetName())
454 Вызывает OutResult.AddUnique(GetPropertyExportName(Prop))
```

<a id="sym-1324827"></a>

## DataTableUtils::GetPropertyDisplayName

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 457 · function

```
FText DataTableUtils::GetPropertyDisplayName(const FProperty * Prop,const FString & DefaultName)
```

AST · строки 457–466

```
459 Ветка препроцессора — #if WITH_EDITOR
460   Если (Prop)
462     Возвращает Prop->GetDisplayNameText()
465 Возвращает FText::FromString(DefaultName)
```

<a id="sym-1324828"></a>

## DataTableUtils::GetColumnDataAsString

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 468 · function

```
TArray<FString> DataTableUtils::GetColumnDataAsString(const UDataTable * InTable,const FName & PropertyName,const EDataTableExportFlags InDTExportFlags)
```

AST · строки 468–491

```
470 Объявляет — TArray<FString> Result;
471 Если (!ensure(InTable))
473   Возвращает Result
475 Если (!ensure(PropertyName != NAME_None))
477   Возвращает Result
480 Объявляет — FProperty* ColumnProperty = InTable->FindTableProperty(PropertyName);
481 Если (ColumnProperty)
483   Цикл — for (auto RowIt = InTable->GetRowMap().CreateConstIterator(); RowIt; ++RowIt)
485     Объявляет — uint8* RowData = RowIt.Value();
486     Вызывает Result.Add(GetPropertyValueAsString(ColumnProperty, RowData, InDTExportFlags))
490 Возвращает Result
```

<a id="sym-1324829"></a>

## DataTableUtils::AddRowJSON

Source/Runtime/Engine/Private/DataTableUtils.cpp, строка 493 · function

```
bool DataTableUtils::AddRowJSON(UDataTable & InDataTable,const FString & InJSONData,TArray<FString> & OutProblems,bool bRemoveDuplicate,FName * OutRowName)
```

AST · строки 493–496

```
495 Возвращает FDataTableImporterJSON(InDataTable, InJSONData, OutProblems).AddRow(bRemoveDuplicate, OutRowName)
```

<a id="sym-1324830"></a>

## UDebugDrawComponent::CreateSceneProxy

Source/Runtime/Engine/Private/Debug/DebugDrawComponent.cpp, строка 7 · function

```
FPrimitiveSceneProxy * UDebugDrawComponent::CreateSceneProxy()
```

AST · строки 7–17

```
9 Объявляет — FDebugRenderSceneProxy* Proxy = CreateDebugSceneProxy();
10 Если (Proxy != nullptr)
12   Вызывает GetDebugDrawDelegateHelper().InitDelegateHelper(Proxy)
15 Вызывает GetDebugDrawDelegateHelper().ProcessDeferredRegister()
16 Возвращает Proxy
```

<a id="sym-1324831"></a>

## UDebugDrawComponent::CreateRenderState_Concurrent

Source/Runtime/Engine/Private/Debug/DebugDrawComponent.cpp, строка 19 · function

```
void UDebugDrawComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 19–23

```
21 Вызывает Super::CreateRenderState_Concurrent(Context)
22 Вызывает GetDebugDrawDelegateHelper().RequestRegisterDebugDrawDelegate(Context)
```

<a id="sym-1324832"></a>

## UDebugDrawComponent::DestroyRenderState_Concurrent

Source/Runtime/Engine/Private/Debug/DebugDrawComponent.cpp, строка 25 · function

```
void UDebugDrawComponent::DestroyRenderState_Concurrent()
```

AST · строки 25–29

```
27 Вызывает GetDebugDrawDelegateHelper().UnregisterDebugDrawDelegate()
28 Вызывает Super::DestroyRenderState_Concurrent()
```

<a id="sym-1324833"></a>

## UDebugDrawService::ObservedFlags

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 14 · prototype

```
FEngineShowFlags UDebugDrawService::ObservedFlags(ESFIM_Editor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1324834"></a>

## UDebugDrawService::UDebugDrawService

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 16 · function

```
UDebugDrawService::UDebugDrawService(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает Delegates.Reserve(sizeof(FEngineShowFlags)*8)
```

<a id="sym-1324835"></a>

## UDebugDrawService::Register

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 22 · function

```
FDelegateHandle UDebugDrawService::Register(const TCHAR * Name,const FDebugDrawDelegate & NewDelegate)
```

AST · строки 22–38

```
24 Объявляет — const int32 Index = FEngineShowFlags::FindIndexByName(Name);
26 Объявляет — FDelegateHandle Result;
27 Если (Index != INDEX_NONE)
29   Объявляет — UE::TScopeLock ScopeLock(DelegatesLock);
30   Если (Index >= Delegates.Num())
32     Вызывает Delegates.AddZeroed(Index - Delegates.Num() + 1)
34   Записывает в Result значение Delegates[Index].Add(NewDelegate)
35   Вызывает ObservedFlags.SetSingleFlag(Index, true)
37 Возвращает Result
```

<a id="sym-1324836"></a>

## UDebugDrawService::Unregister

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 40 · function

```
void UDebugDrawService::Unregister(const FDelegateHandle HandleToRemove)
```

AST · строки 40–56

```
42 Объявляет — UE::TScopeLock ScopeLock(DelegatesLock);
43 Цикл — for (int32 Flag = 0; Flag < Delegates.Num(); ++Flag)
45   Объявляет — FDebugDrawMulticastDelegate& MulticastDelegate = Delegates[Flag];
46   Если (MulticastDelegate.Remove(HandleToRemove))
48     Если (MulticastDelegate.IsBound() == false)
50       Вызывает ObservedFlags.SetSingleFlag(Flag, false)
53     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324837"></a>

## UDebugDrawService::Draw

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 58 · function

```
void UDebugDrawService::Draw(const FEngineShowFlags Flags,FViewport * Viewport,FSceneView * View,FCanvas * Canvas,UCanvas * CanvasObject,APlayerController * PlayerController)
```

AST · строки 58–78

```
60 Если (CanvasObject == nullptr)
62   Записывает в CanvasObject значение FindObject<UCanvas>(GetTransientPackage(), TEXT("DebugCanvasObject"))
63   Если (CanvasObject == nullptr)
65     Записывает в CanvasObject значение NewObject<UCanvas>(GetTransientPackage(), TEXT("DebugCanvasObject"))
66     Вызывает CanvasObject->AddToRoot()
71 Вызывает CanvasObject->Init(View->UnscaledViewRect.Width(), View->UnscaledViewRect.Height(), View, Canvas)
73 Вызывает CanvasObject->Update()
74 Вызывает CanvasObject->SetView(View)
77 Вызывает Draw(Flags, CanvasObject, PlayerController)
```

<a id="sym-1324838"></a>

## UDebugDrawService::Draw

Source/Runtime/Engine/Private/Debug/DebugDrawService.cpp, строка 80 · function

```
void UDebugDrawService::Draw(const FEngineShowFlags Flags,UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 80–97

```
82 Если (Canvas == nullptr || Canvas->Canvas == nullptr)
84   Завершает вызов без значения
87 Объявляет — UE::TScopeLock ScopeLock(DelegatesLock);
88 Цикл — for (int32 FlagIndex = 0; FlagIndex < Delegates.Num(); ++FlagIndex)
90   Объявляет — FDebugDrawMulticastDelegate& MulticastDelegate = Delegates[FlagIndex];
92   Если (Flags.GetSingleFlag(FlagIndex) && ObservedFlags.GetSingleFlag(FlagIndex))
94     Вызывает MulticastDelegate.Broadcast(Canvas, PlayerController)
```

<a id="sym-1324839"></a>

## UReporterBase::UReporterBase

Source/Runtime/Engine/Private/Debug/ReporterBase.cpp, строка 11 · function

```
UReporterBase::UReporterBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
11 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bVisible значение false
```

<a id="sym-1324840"></a>

## UReporterBase::ToScreenSpace

Source/Runtime/Engine/Private/Debug/ReporterBase.cpp, строка 17 · function

```
FVector2D UReporterBase::ToScreenSpace(const FVector2D & InVector,UCanvas * Canvas)
```

AST · строки 17–26

```
19 Объявляет — const float DPIScale = Canvas->GetDPIScale();
21 Объявляет — FVector2D OutVector = InVector;
22 Обновляет OutVector.X операцией *= с (Canvas->SizeX / DPIScale)
23 Обновляет OutVector.Y операцией *= с (Canvas->SizeY / DPIScale)
25 Возвращает OutVector
```

<a id="sym-1324841"></a>

## UReporterBase::DrawLine

Source/Runtime/Engine/Private/Debug/ReporterBase.cpp, строка 28 · function

```
void UReporterBase::DrawLine(UCanvas * Canvas,const FVector2D & StartPos,const FVector2D & EndPos,const FLinearColor & Color,EReporterLineStyle::Type LineStyle)
```

AST · строки 28–55

```
30 Объявляет — FCanvasLineItem LineItem;
31 Вызывает LineItem.SetColor( Color )
32 Выбор ветви — switch(LineStyle)
34   Ветка EReporterLineStyle::Line
36     Вызывает LineItem.Draw( Canvas->Canvas, ToScreenSpace(StartPos, Canvas), ToScreenSpace(EndPos, Canvas) )
37     Выходит из ближайшего цикла или switch — break;
39   Ветка EReporterLineStyle::Dash
41     Объявляет — float NormalizedDashSize = DASH_LINE_SIZE / Canvas->SizeX;
42     Объявляет — FVector2D Dir = EndPos - StartPos;
43     Объявляет — float LineLength = Dir.Size();
44     Вызывает Dir.Normalize()
45     Объявляет — FVector2D CurrentLinePos = StartPos;
47     Цикл с условием — while(FVector2D::DotProduct(EndPos - CurrentLinePos, Dir) > 0)
49       Вызывает LineItem.Draw( Canvas->Canvas, ToScreenSpace(CurrentLinePos, Canvas), ToScreenSpace(CurrentLinePos + Dir * NormalizedDashSize, Canvas) )
50       Обновляет CurrentLinePos операцией += с Dir * NormalizedDashSize * 2.0f
52     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324842"></a>

## UReporterBase::DrawTriangle

Source/Runtime/Engine/Private/Debug/ReporterBase.cpp, строка 57 · function

```
void UReporterBase::DrawTriangle(UCanvas * Canvas,const FVector2D & Vertex1,const FVector2D & Vertex2,const FVector2D & Vertex3,const FLinearColor & Color)
```

AST · строки 57–62

```
59 Объявляет — FCanvasTriangleItem TriItem( ToScreenSpace(Vertex1, Canvas), ToScreenSpace(Vertex2, Canvas), ToScreenSpace(Vertex3, Canvas ), GWhiteTexture );
60 Вызывает TriItem.SetColor( Color )
61 Вызывает Canvas->DrawItem( TriItem )
```

<a id="sym-1324843"></a>

## UReporterGraph::UReporterGraph

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 10 · function

```
UReporterGraph::UReporterGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–25

```
10 Инициализирует — : Super(ObjectInitializer)
13 Записывает в AxesColor значение FLinearColor::Yellow
15 Записывает в AxisStyle значение EGraphAxisStyle::Grid
16 Записывает в DataStyle значение EGraphDataStyle::Filled
17 Записывает в LegendPosition значение ELegendPosition::Outside
18 Записывает в NumXNotches значение 10
19 Записывает в NumYNotches значение 10
20 Записывает в bOffsetDataSets значение false
21 Вызывает UseTinyFont(false)
22 Вызывает DrawCursorOnGraph(false)
24 Записывает в BackgroundColor значение FColor(0, 0, 0, 0)
```

<a id="sym-1324844"></a>

## UReporterGraph::SetGraphScreenSize

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 27 · function

```
void UReporterGraph::SetGraphScreenSize(float MinX,float MaxX,float MinY,float MaxY)
```

AST · строки 27–33

```
29 Объявляет — FVector2D Min(MinX, MinY);
30 Объявляет — FVector2D Max(MaxX, MaxY);
32 Вызывает SetGraphScreenSize(Min, Max)
```

<a id="sym-1324845"></a>

## UReporterGraph::SetGraphScreenSize

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 35 · function

```
void UReporterGraph::SetGraphScreenSize(const FVector2D & Min,const FVector2D & Max)
```

AST · строки 35–39

```
37 Записывает в GraphScreenSize.Min значение Min
38 Записывает в GraphScreenSize.Max значение Max
```

<a id="sym-1324846"></a>

## UReporterGraph::Draw

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 41 · function

```
void UReporterGraph::Draw(UCanvas * Canvas)
```

AST · строки 41–70

```
43 Если (!bVisible)
45   Завершает вызов без значения
48 Вызывает DrawBackground(Canvas)
50 Выбор ветви — switch(DataStyle)
52   Ветка EGraphDataStyle::Lines
55     Вызывает DrawAxes(Canvas)
56     Вызывает DrawData(Canvas)
57     Выходит из ближайшего цикла или switch — break;
59   Ветка EGraphDataStyle::Filled
62     Вызывает DrawData(Canvas)
63     Вызывает DrawAxes(Canvas)
64     Выходит из ближайшего цикла или switch — break;
67 Вызывает DrawLegend(Canvas)
69 Вызывает DrawThresholds(Canvas)
```

<a id="sym-1324847"></a>

## UReporterGraph::SetAxesMinMax

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 72 · function

```
void UReporterGraph::SetAxesMinMax(float MinX,float MaxX,float MinY,float MaxY)
```

AST · строки 72–78

```
74 Объявляет — FVector2D Min(MinX, MinY);
75 Объявляет — FVector2D Max(MaxX, MaxY);
77 Вызывает SetAxesMinMax(Min, Max)
```

<a id="sym-1324848"></a>

## UReporterGraph::SetAxesMinMax

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 80 · function

```
void UReporterGraph::SetAxesMinMax(const FVector2D & Min,const FVector2D & Max)
```

AST · строки 80–84

```
82 Записывает в GraphMinMaxData.Min значение Min
83 Записывает в GraphMinMaxData.Max значение Max
```

<a id="sym-1324849"></a>

## UReporterGraph::SetNumGraphLines

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 86 · function

```
void UReporterGraph::SetNumGraphLines(int32 NumDataLines)
```

AST · строки 86–98

```
88 Вызывает CurrentData.Empty()
90 Объявляет — FGraphLine NewDataLine;
92 Цикл — for(int32 i = 0; i < NumDataLines; i++)
94   Вызывает CurrentData.Add(NewDataLine)
97 Записывает в LegendWidth значение MIN_flt
```

<a id="sym-1324850"></a>

## UReporterGraph::GetGraphLine

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 100 · function

```
FGraphLine * UReporterGraph::GetGraphLine(int32 LineIndex)
```

AST · строки 100–108

```
102 Если (LineIndex < 0 || LineIndex > CurrentData.Num())
104   Возвращает NULL
107 Возвращает &CurrentData[LineIndex]
```

<a id="sym-1324851"></a>

## UReporterGraph::SetNumThresholds

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 110 · function

```
void UReporterGraph::SetNumThresholds(int32 NumThresholds)
```

AST · строки 110–122

```
112 Вызывает Thresholds.Empty()
114 Объявляет — FGraphThreshold NewThreshold;
116 Цикл — for(int32 i = 0; i < NumThresholds; i++)
118   Вызывает Thresholds.Add(NewThreshold)
121 Записывает в LegendWidth значение MIN_flt
```

<a id="sym-1324852"></a>

## UReporterGraph::GetThreshold

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 124 · function

```
FGraphThreshold * UReporterGraph::GetThreshold(int32 ThresholdIndex)
```

AST · строки 124–132

```
126 Если (!Thresholds.IsValidIndex(ThresholdIndex))
128   Возвращает NULL
131 Возвращает &Thresholds[ThresholdIndex]
```

<a id="sym-1324853"></a>

## UReporterGraph::SetBackgroundColor

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 134 · function

```
void UReporterGraph::SetBackgroundColor(FColor Color)
```

Выполняет присваивание BackgroundColor из Color. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в BackgroundColor значение Color
```

<a id="sym-1324854"></a>

## UReporterGraph::SetLegendPosition

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 139 · function

```
void UReporterGraph::SetLegendPosition(ELegendPosition::Type Position)
```

Выполняет присваивание LegendPosition из Position. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в LegendPosition значение Position
```

<a id="sym-1324855"></a>

## UReporterGraph::DrawBackground

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 144 · function

```
void UReporterGraph::DrawBackground(UCanvas * Canvas)
```

AST · строки 144–152

```
146 Объявляет — FVector2D Min = ToScreenSpace(GraphScreenSize.Min, Canvas);
147 Объявляет — FVector2D Max = ToScreenSpace(GraphScreenSize.Max, Canvas);
149 Объявляет — FCanvasTileItem TileItem(Min, GWhiteTexture, Max-Min, BackgroundColor);
150 Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
151 Вызывает Canvas->DrawItem(TileItem, Min)
```

<a id="sym-1324856"></a>

## UReporterGraph::DrawLegend

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 154 · function

```
void UReporterGraph::DrawLegend(UCanvas * Canvas)
```

AST · строки 154–186

```
156 Объявляет — FVector2D CurrentTextPos = GraphScreenSize.Max;
157 Записывает в CurrentTextPos.X значение GraphScreenSize.Min.X
158 Объявляет — UFont* Font = GetDefaultFont();
160 Объявляет — int32 DummyY, CurrentX;
161 Вызывает StringSize(Font, CurrentX, DummyY, TEXT("99.99"))
162 Объявляет — const float InsideLegendWidth = -CurrentX;
164 Цикл — for(int32 i = 0; i < CurrentData.Num(); i++)
166   Объявляет — FVector2D ScreenPos = ToScreenSpace(CurrentTextPos, Canvas);
167   Если (LegendPosition == ELegendPosition::Outside)
169     Вызывает StringSize(Font, CurrentX, DummyY, *CurrentData[i].LineName)
170     Записывает в LegendWidth значение CurrentX + 10
172   Иначе
174     Записывает в LegendWidth значение InsideLegendWidth
177   Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::FromString(*CurrentData[i].LineName), Font, CurrentData[i].Color);
178   Вызывает TextItem.EnableShadow(FColor::Black, FVector2D(1, 1))
179   Вызывает TextItem.SetColor(CurrentData[i].Color)
180   Вызывает Canvas->DrawItem(TextItem, ScreenPos.X - LegendWidth, ScreenPos.Y)
182   Обновляет CurrentTextPos.Y операцией -= с (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y) / CurrentData.Num()
```

<a id="sym-1324857"></a>

## UReporterGraph::DrawAxes

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 188 · function

```
void UReporterGraph::DrawAxes(UCanvas * Canvas)
```

AST · строки 188–212

```
190 Объявляет — const float DPIScale = Canvas->GetDPIScale();
191 Объявляет — FVector2D Min = GraphScreenSize.Min;
193 Объявляет — FVector2D XMax = GraphScreenSize.Min;
194 Записывает в XMax.X значение GraphScreenSize.Max.X
196 Объявляет — FVector2D YMax = GraphScreenSize.Min;
197 Записывает в YMax.Y значение GraphScreenSize.Max.Y
199 Объявляет — UFont* Font = GetDefaultFont();
200 Объявляет — int32 StringSizeX, StringSizeY;
202 Вызывает StringSize(Font, StringSizeX, StringSizeY, *FString::Printf(TEXT("%.2f"), GraphMinMaxData.Max.X) )
203 Объявляет — const float SizeX = ((XMax.X - Min.X) * Canvas->SizeX) / DPIScale;
204 Записывает в NumXNotches значение FMath::CeilToInt(SizeX * 0.7 / StringSizeX)
205 Вызывает DrawAxis(Canvas, Min, XMax, NumXNotches, false)
208 Вызывает StringSize(Font, StringSizeX, StringSizeY, *FString::Printf(TEXT("%.2f"), GraphMinMaxData.Max.Y))
209 Объявляет — float SizeY = ((YMax.Y - Min.Y) * Canvas->SizeY) / DPIScale;
210 Записывает в NumYNotches значение FMath::CeilToInt(SizeY * 0.7 / StringSizeY)
211 Вызывает DrawAxis(Canvas, Min, YMax, NumYNotches, true)
```

<a id="sym-1324858"></a>

## UReporterGraph::DrawAxis

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 214 · function

```
void UReporterGraph::DrawAxis(UCanvas * Canvas,FVector2D Start,FVector2D End,float NumNotches,bool bIsVerticalAxis)
```

AST · строки 214–336

```
217 Вызывает DrawLine(Canvas, Start, End, AxesColor)
220 Объявляет — float NotchDelta = (Start - End).Size() / (float)NumNotches;
221 Объявляет — FVector2D NotchDataDelta = (GraphMinMaxData.Max - GraphMinMaxData.Min) / NumNotches;
222 Объявляет — FVector2D NotchLocation = Start;
223 Объявляет — FVector2D NotchLength(0,0);
225 Объявляет — FLinearColor NotchColor = AxesColor;
228 Выбор ветви — switch(AxisStyle)
230   Ветка EGraphAxisStyle::Lines
232     Записывает в NumNotches значение 1
233     Записывает в NotchDelta значение (Start - End).Size()
234     Если (bIsVerticalAxis)
236       Записывает в NotchLength.X значение -(End.Y - Start.Y) * 0.05f
237       Обновляет NotchLocation.X операцией += с NotchLength.X * -0.5f
239     Иначе
241       Записывает в NotchLength.Y значение -(End.X - Start.X) * 0.05f
242       Обновляет NotchLocation.Y операцией += с NotchLength.Y * -0.5f
244     Выходит из ближайшего цикла или switch — break;
246   Ветка EGraphAxisStyle::Notches
248     Если (bIsVerticalAxis)
250       Записывает в NotchLength.X значение -(End.Y - Start.Y) * 0.05f
251       Обновляет NotchLocation.X операцией += с NotchLength.X * -0.5f
253     Иначе
255       Записывает в NotchLength.Y значение -(End.X - Start.X) * 0.05f
256       Обновляет NotchLocation.Y операцией += с NotchLength.Y * -0.5f
258     Выходит из ближайшего цикла или switch — break;
260   Ветка EGraphAxisStyle::Grid
262     Обновляет NotchColor операцией *= с 0.125f
264     Если (bIsVerticalAxis)
266       Записывает в NotchLength.X значение End.Y - Start.Y
268     Иначе
270       Записывает в NotchLength.Y значение End.X - Start.X
272     Выходит из ближайшего цикла или switch — break;
275 Объявляет — UFont* Font = GetDefaultFont();
276 Объявляет — const FVector2D Width = FVector2D((GraphScreenSize.Max.X - GraphScreenSize.Min.X), 0);
277 Объявляет — const FVector2D Height = FVector2D(0, (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y));
279 Цикл — for (int Index = 0; Index < NumNotches + 1; Index++)
281   Объявляет — FString NotchValue = FString::Printf(TEXT("%1.2f"), (bIsVerticalAxis ? GraphMinMaxData.Min.Y + (NotchDataDelta.Y * (Index /*+ 1*/)) : GraphMinMaxData.Min.X + (NotchDataDelta.X * (Index /*+ 1*/))));
283   Объявляет — int32 StringSizeX, StringSizeY;
284   Вызывает StringSize(Font, StringSizeX, StringSizeY, *NotchValue )
286   Объявляет — FVector2D ScreenPos = ToScreenSpace(NotchLocation, Canvas);
288   Если (bIsVerticalAxis)
290     Вызывает Canvas->Canvas->DrawShadowedString(ScreenPos.X - StringSizeX - 4, ScreenPos.Y - StringSizeY * 0.5f, *NotchValue, Font, AxesColor)
291     Вызывает DrawLine(Canvas, NotchLocation, NotchLocation + Width, NotchColor)
293   Иначе
295     Вызывает Canvas->Canvas->DrawShadowedString( ScreenPos.X - StringSizeX * 0.5f, ScreenPos.Y + (AxisStyle == EGraphAxisStyle::Grid ? + 5 : -NotchLength.Y * Canvas->SizeY), *NotchValue , Font, AxesColor)
296     Вызывает DrawLine(Canvas, NotchLocation, NotchLocation + Height, NotchColor)
299   Если (bIsVerticalAxis)
301     Обновляет NotchLocation.Y операцией += с NotchDelta
303   Иначе
305     Обновляет NotchLocation.X операцией += с NotchDelta
309 Если (bIsVerticalAxis && bDrawExtremes)
311   Цикл — for (int32 i = 0; i < CurrentData.Num(); i++)
314     Если (CurrentData[i].Data.Num() == 0)
315       Переходит к следующей итерации — continue;
317     Объявляет — FVector2D DataStart = CurrentData[i].LeftExtreme;
318     Записывает в DataStart.X значение Start.X
319     Объявляет — FVector2D TextPos = ToScreenSpace(DataToNormalized(DataStart), Canvas) /*+ DrawOffset*/;
321     Объявляет — FString Text = FString::Printf(TEXT("%.2f"), CurrentData[i].LeftExtreme.Y);
322     Объявляет — int32 StringSizeX, StringSizeY;
323     Вызывает StringSize(Font, StringSizeX, StringSizeY, *Text)
324     Вызывает Canvas->Canvas->DrawShadowedString(TextPos.X - StringSizeX * 0.5f, TextPos.Y + (AxisStyle == EGraphAxisStyle::Grid ? +5 : -NotchLength.Y * Canvas->SizeY), *Text, Font, CurrentData[i].Color)
326     Объявляет — FVector2D DataEnd = CurrentData[i].Data[CurrentData[i].Data.Num()-1];
327     Записывает в DataEnd значение DataToNormalized(DataEnd)
328     Записывает в DataEnd.X значение GraphScreenSize.Max.X
329     Записывает в TextPos значение ToScreenSpace(DataEnd, Canvas)
331     Записывает в Text значение FString::Printf(TEXT("%.2f"), CurrentData[i].RightExtreme.Y)
332     Вызывает StringSize(Font, StringSizeX, StringSizeY, *Text)
333     Вызывает Canvas->Canvas->DrawShadowedString(TextPos.X - StringSizeX * 0.5f, TextPos.Y + (AxisStyle == EGraphAxisStyle::Grid ? +5 : -NotchLength.Y * Canvas->SizeY), *Text, Font, CurrentData[i].Color)
```

<a id="sym-1324859"></a>

## UReporterGraph::DrawThresholds

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 338 · function

```
void UReporterGraph::DrawThresholds(UCanvas * Canvas)
```

AST · строки 338–360

```
340 Объявляет — UFont* Font = GetDefaultFont();
341 Цикл — for(int32 i = 0; i < Thresholds.Num(); i++)
343   Если (Thresholds[i].Threshold < GraphMinMaxData.Max.Y)
345     Объявляет — FVector2D ThresholdStart(0, Thresholds[i].Threshold);
346     Записывает в ThresholdStart значение DataToNormalized(ThresholdStart)
348     Объявляет — FVector2D ThresholdEnd = ThresholdStart;
349     Записывает в ThresholdEnd.X значение GraphScreenSize.Max.X
351     Вызывает DrawLine(Canvas, ThresholdStart, ThresholdEnd, Thresholds[i].Color, EReporterLineStyle::Dash)
352     Объявляет — FVector2D TextPos = ToScreenSpace(ThresholdEnd, Canvas);
353     Вызывает Canvas->Canvas->DrawShadowedString( TextPos.X, TextPos.Y, *Thresholds[i].ThresholdName , Font, Thresholds[i].Color)
355   Иначе
357     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1324860"></a>

## UReporterGraph::DrawData

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 362 · function

```
void UReporterGraph::DrawData(UCanvas * Canvas)
```

AST · строки 362–442

```
364 Объявляет — FVector2D Start, End;
366 Объявляет — const FVector2D Min = ToScreenSpace(GraphScreenSize.Min, Canvas);
367 Объявляет — const FVector2D Max = ToScreenSpace(GraphScreenSize.Max, Canvas);
368 Объявляет — const float Height = GraphScreenSize.Max.Y - GraphScreenSize.Min.Y;
369 Объявляет — const float dx = Height / FMath::Abs(Max.Y - Min.Y);
370 Объявляет — UFont* Font = GetDefaultFont();
371 Объявляет — int32 StringSizeX, StringSizeY;
373 Вызывает StringSize(Font, StringSizeX, StringSizeY, TEXT("0"))
375 Объявляет — float UpOffset = 0;
376 Объявляет — float DownOffset = 0;
378 Если (bDrawCursorOnGraph && DataStyle == EGraphDataStyle::Lines)
380   Вызывает DrawLine(Canvas, DataToNormalized(FVector2D(CursorLocation, GraphMinMaxData.Min.Y)), DataToNormalized(FVector2D(CursorLocation, GraphMinMaxData.Max.Y)), FLinearColor::White, EReporterLineStyle::Line)
383 Цикл — for (int32 i = 0; i < CurrentData.Num(); i++)
385   Если (IsOffsetForDataSetsEnabled())
387     Если (i % 2)
389       Обновляет UpOffset операцией += с dx
391     Иначе
393       Обновляет DownOffset операцией += с dx
397   Цикл — for (int32 j = 1; j < CurrentData[i].Data.Num(); j++)
399     Объявляет — FVector2D DataStart = Start = CurrentData[i].Data[j - 1];
400     Объявляет — FVector2D DataEnd = End = CurrentData[i].Data[j];
402     Записывает в Start значение DataToNormalized(Start)
403     Записывает в End значение DataToNormalized(End)
405     Если (DataStyle == EGraphDataStyle::Lines)
407       Объявляет — const FVector2D DrawOffset = FVector2D(UpOffset, UpOffset) * ((i % 2) ? 1.0 : -1.0f);
408       Вызывает DrawLine(Canvas, Start + DrawOffset, End + DrawOffset, CurrentData[i].Color)
410       Если (bDrawCursorOnGraph && CursorLocation >= DataStart.X && CursorLocation < DataEnd.X)
412         Объявляет — const float t = (CursorLocation - DataStart.X) / (DataEnd.X - DataStart.X);
413         Объявляет — FVector2D Location = FMath::Lerp<FVector2D, float>(DataStart, DataEnd, t);
415         Объявляет — FVector2D TextPos = ToScreenSpace(DataToNormalized(Location), Canvas) + DrawOffset;
416         Вызывает Canvas->Canvas->DrawShadowedString(StringSizeX + TextPos.X, TextPos.Y, *FString::Printf(TEXT("%1.2f"), Location.Y), Font, CurrentData[i].Color)
419     Иначе
421       Объявляет — FVector2D Position0, Position1, Position2;
424       Записывает в Position0.X значение Start.X
425       Записывает в Position0.Y значение (GraphMinMaxData.Min.Y * (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y)) + GraphScreenSize.Min.Y
426       Записывает в Position1 значение End
427       Записывает в Position2 значение Start
428       Вызывает DrawTriangle(Canvas, Position0, Position1, Position2, CurrentData[i].Color)
432       Записывает в Position0.X значение Start.X
433       Записывает в Position0.Y значение (GraphMinMaxData.Min.Y * (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y)) + GraphScreenSize.Min.Y
434       Записывает в Position1.X значение End.X
435       Записывает в Position1.Y значение (GraphMinMaxData.Min.Y * (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y)) + GraphScreenSize.Min.Y
436       Записывает в Position2 значение End
438       Вызывает DrawTriangle(Canvas, Position0, Position1, Position2, CurrentData[i].Color)
```

<a id="sym-1324861"></a>

## UReporterGraph::ToScreenSpace

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 444 · function

```
FVector2D UReporterGraph::ToScreenSpace(const FVector2D & InVector,UCanvas * Canvas)
```

AST · строки 444–453

```
446 Объявляет — const float DPIScale = Canvas->GetDPIScale();
448 Объявляет — FVector2D OutVector = InVector;
449 Записывает в OutVector.X значение (OutVector.X * Canvas->SizeX) / DPIScale
450 Записывает в OutVector.Y значение (Canvas->SizeY - (OutVector.Y * Canvas->SizeY)) / DPIScale
452 Возвращает OutVector
```

<a id="sym-1324862"></a>

## UReporterGraph::DataToNormalized

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 455 · function

```
FVector2D UReporterGraph::DataToNormalized(const FVector2D & InVector)
```

AST · строки 455–465

```
457 Объявляет — FVector2D OutVector = InVector;
458 Записывает в OutVector.X значение FMath::Clamp((OutVector.X - GraphMinMaxData.Min.X) / (GraphMinMaxData.Max.X - GraphMinMaxData.Min.X), 0.0f, 1.0f)
459 Записывает в OutVector.Y значение FMath::Clamp((OutVector.Y - GraphMinMaxData.Min.Y) / (GraphMinMaxData.Max.Y - GraphMinMaxData.Min.Y), 0.0f, 1.0f)
461 Записывает в OutVector.X значение (OutVector.X * (GraphScreenSize.Max.X - GraphScreenSize.Min.X)) + GraphScreenSize.Min.X
462 Записывает в OutVector.Y значение (OutVector.Y * (GraphScreenSize.Max.Y - GraphScreenSize.Min.Y)) + GraphScreenSize.Min.Y
464 Возвращает OutVector
```

<a id="sym-1324863"></a>

## UReporterGraph::GetDefaultFont

Source/Runtime/Engine/Private/Debug/ReporterGraph.cpp, строка 467 · function

```
UFont * UReporterGraph::GetDefaultFont()
```

AST · строки 467–475

```
469 Если (bUseTinyFont)
471   Возвращает GEngine->GetTinyFont()
474 Возвращает GEngine->GetSmallFont()
```

<a id="sym-1324864"></a>

## ADebugCameraController::ADebugCameraController

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 32 · function

```
ADebugCameraController::ADebugCameraController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–64

```
33 Инициализирует — : Super(ObjectInitializer)
35 Записывает в OriginalControllerRef значение nullptr
36 Записывает в OriginalPlayer значение nullptr
38 Записывает в SpeedScale значение 1.f
39 Записывает в InitialMaxSpeed значение 0.f
40 Записывает в InitialAccel значение 0.f
41 Записывает в InitialDecel значение 0.f
43 Записывает в bIsFrozenRendering значение false
44 Записывает в DrawFrustum значение nullptr
45 Вызывает SetHidden(false)
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
47   Записывает в bHiddenEd значение false
49 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
50 Записывает в bShouldPerformFullTickWhenPaused значение true
51 Вызывает SetAsLocalPlayerController()
53 Записывает в bIsOrbitingSelectedActor значение false
54 Записывает в bOrbitPivotUseCenter значение false
55 Записывает в LastOrbitPawnLocation значение FVector::ZeroVector
56 Записывает в OrbitPivot значение FVector::ZeroVector
57 Записывает в OrbitRadius значение MIN_ORBIT_RADIUS
59 Записывает в bEnableBufferVisualization значение false
60 Записывает в bEnableBufferVisualizationFullMode значение false
61 Записывает в bIsBufferVisualizationInputSetup значение false
62 Записывает в bLastDisplayEnabled значение true
63 Записывает в LastViewModeSettingsIndex значение 0
```

<a id="sym-1324865"></a>

## InitializeDebugCameraInputBindings

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 66 · function

```
void InitializeDebugCameraInputBindings()
```

AST · строки 66–119

```
68 Объявляет — static bool bBindingsAdded = false;
69 Если (!bBindingsAdded)
71   Записывает в bBindingsAdded значение true
73   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_Select", EKeys::LeftMouseButton))
74   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_Unselect", EKeys::Escape))
75   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_IncreaseSpeed", EKeys::Add))
76   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_IncreaseSpeed", EKeys::MouseScrollUp))
77   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_DecreaseSpeed", EKeys::Subtract))
78   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_DecreaseSpeed", EKeys::MouseScrollDown))
79   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_IncreaseFOV", EKeys::Comma))
80   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_DecreaseFOV", EKeys::Period))
81   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_ToggleDisplay", EKeys::BackSpace))
82   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_FreezeRendering", EKeys::F))
83   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_OrbitHitPoint", EKeys::O))
84   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_OrbitCenter", EKeys::O, true))
86   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_Select", EKeys::Gamepad_RightTrigger))
87   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_IncreaseSpeed", EKeys::Gamepad_RightShoulder))
88   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_DecreaseSpeed", EKeys::Gamepad_LeftShoulder))
89   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_IncreaseFOV", EKeys::Gamepad_DPad_Up))
90   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_DecreaseFOV", EKeys::Gamepad_DPad_Down))
91   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_ToggleDisplay", EKeys::Gamepad_FaceButton_Left))
92   Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_FreezeRendering", EKeys::Gamepad_FaceButton_Top))
94   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
96     Если (ADebugCameraController::EnableDebugViewmodes())
98       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_CycleViewMode", EKeys::V))
101     Если (ADebugCameraController::EnableDebugBuffers())
103       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_ToggleBufferVisualizationOverview", EKeys::B))
104       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_ToggleBufferVisualizationFull", EKeys::Enter))
105       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_BufferVisualizationUp", EKeys::Up))
106       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_BufferVisualizationDown", EKeys::Down))
107       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_BufferVisualizationLeft", EKeys::Left))
108       Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("DebugCamera_BufferVisualizationRight", EKeys::Right))
111       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DebugCamera_DisableAxisMotion", EKeys::Up, 1.f))
112       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DebugCamera_DisableAxisMotion", EKeys::Down, -1.f))
113       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DebugCamera_DisableAxisMotion", EKeys::Left, -1.f))
114       Вызывает UPlayerInput::AddEngineDefinedAxisMapping(FInputAxisKeyMapping("DebugCamera_DisableAxisMotion", EKeys::Right, 1.f))
```

<a id="sym-1324866"></a>

## ADebugCameraController::SetupInputComponent

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 121 · function

```
void ADebugCameraController::SetupInputComponent()
```

AST · строки 121–160

```
123 Вызывает Super::SetupInputComponent()
125 Вызывает InitializeDebugCameraInputBindings()
126 Вызывает InputComponent->BindAction("DebugCamera_Select", IE_Pressed, this, &ADebugCameraController::SelectTargetedObject)
127 Вызывает InputComponent->BindAction("DebugCamera_Unselect", IE_Pressed, this, &ADebugCameraController::Unselect)
129 Вызывает InputComponent->BindAction("DebugCamera_IncreaseSpeed", IE_Pressed, this, &ADebugCameraController::IncreaseCameraSpeed)
130 Вызывает InputComponent->BindAction("DebugCamera_DecreaseSpeed", IE_Pressed, this, &ADebugCameraController::DecreaseCameraSpeed)
132 Вызывает InputComponent->BindAction("DebugCamera_IncreaseFOV", IE_Pressed, this, &ADebugCameraController::IncreaseFOV)
133 Вызывает InputComponent->BindAction("DebugCamera_IncreaseFOV", IE_Repeat, this, &ADebugCameraController::IncreaseFOV)
134 Вызывает InputComponent->BindAction("DebugCamera_DecreaseFOV", IE_Pressed, this, &ADebugCameraController::DecreaseFOV)
135 Вызывает InputComponent->BindAction("DebugCamera_DecreaseFOV", IE_Repeat, this, &ADebugCameraController::DecreaseFOV)
137 Вызывает InputComponent->BindAction("DebugCamera_ToggleDisplay", IE_Pressed, this, &ADebugCameraController::ToggleDisplay)
138 Вызывает InputComponent->BindAction("DebugCamera_FreezeRendering", IE_Pressed, this, &ADebugCameraController::ToggleFreezeRendering)
139 Вызывает InputComponent->BindAction("DebugCamera_OrbitHitPoint", IE_Pressed, this, &ADebugCameraController::ToggleOrbitHitPoint)
140 Вызывает InputComponent->BindAction("DebugCamera_OrbitCenter", IE_Pressed, this, &ADebugCameraController::ToggleOrbitCenter)
142 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
144   Если (ADebugCameraController::EnableDebugViewmodes())
146     Вызывает InputComponent->BindAction("DebugCamera_CycleViewMode", IE_Pressed, this, &ADebugCameraController::CycleViewMode)
149   Если (ADebugCameraController::EnableDebugBuffers())
151     Вызывает InputComponent->BindAction("DebugCamera_ToggleBufferVisualizationOverview", IE_Pressed, this, &ADebugCameraController::ToggleBufferVisualizationOverviewMode)
152     Вызывает InputComponent->BindAction("DebugCamera_ToggleBufferVisualizationFull", IE_Pressed, this, &ADebugCameraController::ToggleBufferVisualizationFullMode)
157 Вызывает InputComponent->BindTouch(IE_Pressed, this, &ADebugCameraController::OnTouchBegin)
158 Вызывает InputComponent->BindTouch(IE_Released, this, &ADebugCameraController::OnTouchEnd)
159 Вызывает InputComponent->BindTouch(IE_Repeat, this, &ADebugCameraController::OnFingerMove)
```

<a id="sym-1324867"></a>

## ADebugCameraController::SetupBufferVisualizationOverviewInput

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 164 · function

```
void ADebugCameraController::SetupBufferVisualizationOverviewInput()
```

AST · строки 164–213

```
166 Если (InputComponent)
168   Если (bEnableBufferVisualization && !bEnableBufferVisualizationFullMode)
170     Если (!bIsBufferVisualizationInputSetup)
172       Вызывает InputComponent->BindAction("DebugCamera_BufferVisualizationUp", IE_Pressed, this, &ADebugCameraController::BufferVisualizationMoveUp)
173       Вызывает InputComponent->BindAction("DebugCamera_BufferVisualizationDown", IE_Pressed, this, &ADebugCameraController::BufferVisualizationMoveDown)
174       Вызывает InputComponent->BindAction("DebugCamera_BufferVisualizationRight", IE_Pressed, this, &ADebugCameraController::BufferVisualizationMoveRight)
175       Вызывает InputComponent->BindAction("DebugCamera_BufferVisualizationLeft", IE_Pressed, this, &ADebugCameraController::BufferVisualizationMoveLeft)
176       Вызывает InputComponent->BindAxis("DebugCamera_DisableAxisMotion", this, &ADebugCameraController::ConsumeAxisMotion)
177       Записывает в bIsBufferVisualizationInputSetup значение true
180   Иначе
182     Если (bIsBufferVisualizationInputSetup)
185       Цикл — for (int32 CurrentBindingIndex = 0; CurrentBindingIndex < InputComponent->GetNumActionBindings(); ++CurrentBindingIndex)
187         Объявляет — const FInputActionBinding& Binding = InputComponent->GetActionBinding(CurrentBindingIndex);
188         Объявляет — FName ActionName = Binding.GetActionName();
189         Если (ActionName == "DebugCamera_BufferVisualizationUp" || ActionName == "DebugCamera_BufferVisualizationDown" || ActionName == "DebugCamera_BufferVisualizationRight" || ActionName == "DebugCamera_BufferVisualizationLeft")
194           Вызывает InputComponent->RemoveActionBinding(CurrentBindingIndex)
195           Операция — --CurrentBindingIndex
200       Цикл — for (int32 CurrentAxisBindingIndex = 0; CurrentAxisBindingIndex < InputComponent->AxisBindings.Num(); ++CurrentAxisBindingIndex)
202         Объявляет — const FInputAxisBinding& Binding = InputComponent->AxisBindings[CurrentAxisBindingIndex];
203         Если (Binding.AxisName == "DebugCamera_DisableAxisMotion")
205           Вызывает InputComponent->AxisBindings.RemoveAt(CurrentAxisBindingIndex, EAllowShrinking::No)
206           Операция — --CurrentAxisBindingIndex
209       Записывает в bIsBufferVisualizationInputSetup значение false
```

<a id="sym-1324868"></a>

## ADebugCameraController::OnTouchBegin

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 217 · function

```
void ADebugCameraController::OnTouchBegin(ETouchIndex::Type FingerIndex,FVector Location)
```

AST · строки 217–223

```
219 Если (FingerIndex == ETouchIndex::Touch1)
221   Записывает в LastTouchDragLocation значение FVector2D(Location)
```

<a id="sym-1324869"></a>

## ADebugCameraController::OnTouchEnd

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 225 · function

```
void ADebugCameraController::OnTouchEnd(ETouchIndex::Type FingerIndex,FVector Location)
```

AST · строки 225–231

```
227 Если (FingerIndex == ETouchIndex::Touch1)
229   Записывает в LastTouchDragLocation значение FVector2D::ZeroVector
```

<a id="sym-1324870"></a>

## ADebugCameraController::OnFingerMove

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 235 · function

```
void ADebugCameraController::OnFingerMove(ETouchIndex::Type FingerIndex,FVector Location)
```

AST · строки 235–246

```
237 Если ( (FingerIndex == ETouchIndex::Touch1) && (!LastTouchDragLocation.IsZero()) )
239   Объявляет — FVector2D const DragDelta = (FVector2D(Location) - LastTouchDragLocation) * TouchDragRotationScale;
241   Вызывает AddYawInput(DragDelta.X)
242   Вызывает AddPitchInput(DragDelta.Y)
244   Записывает в LastTouchDragLocation значение FVector2D(Location)
```

<a id="sym-1324871"></a>

## ADebugCameraController::GetSelectedActor

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 248 · function

```
AActor * ADebugCameraController::GetSelectedActor() const
```

Возвращает результат SelectedActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает SelectedActor.Get()
```

<a id="sym-1324872"></a>

## ADebugCameraController::Select

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 253 · function

```
void ADebugCameraController::Select(FHitResult const & Hit)
```

AST · строки 253–264

```
255 Объявляет — AActor* HitActor = Hit.HitObjectHandle.FetchActor();
258 Записывает в SelectedActor значение HitActor
259 Записывает в SelectedComponent значение Hit.Component
260 Записывает в SelectedHitPoint значение Hit
263 Вызывает ReceiveOnActorSelected(HitActor, Hit.ImpactPoint, Hit.ImpactNormal, Hit)
```

<a id="sym-1324873"></a>

## ADebugCameraController::Unselect

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 267 · function

```
void ADebugCameraController::Unselect()
```

AST · строки 267–271

```
269 Вызывает SelectedActor.Reset()
270 Вызывает SelectedComponent.Reset()
```

<a id="sym-1324874"></a>

## ADebugCameraController::ConsoleCommand

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 273 · function

```
FString ADebugCameraController::ConsoleCommand(const FString & Cmd,bool bWriteToLog)
```

AST · строки 273–324

```
279 Если (Player != nullptr)
281   Объявляет — UConsole* ViewportConsole = (GEngine->GameViewport != nullptr) ? GEngine->GameViewport->ViewportConsole : nullptr;
282   Объявляет — FConsoleOutputDevice StrOut(ViewportConsole);
284   Объявляет — const int32 CmdLen = Cmd.Len();
285   Объявляет — TCHAR* CommandBuffer = (TCHAR*)FMemory::Malloc((CmdLen+1)*sizeof(TCHAR));
286   Объявляет — TCHAR* Line = (TCHAR*)FMemory::Malloc((CmdLen+1)*sizeof(TCHAR));
288   Объявляет — const TCHAR* Command = CommandBuffer;
290   Вызывает FCString::Strncpy(CommandBuffer, *Cmd.Left(CmdLen), (CmdLen+1))
293   Цикл с условием — while (FParse::Line(&Command, Line, CmdLen+1)) // The FParse::Line function expects the full array size, including the NULL character.
295     Если (Player->Exec( GetWorld(), Line, StrOut) == false)
297       Записывает в Player->PlayerController значение OriginalControllerRef
298       Вызывает Player->Exec( GetWorld(), Line, StrOut)
303       Если (Player != nullptr)
305         Записывает в Player->PlayerController значение this
311   Вызывает FMemory::Free(CommandBuffer)
312   Записывает в CommandBuffer значение nullptr
314   Вызывает FMemory::Free(Line)
315   Записывает в Line значение nullptr
317   Если (!bWriteToLog)
319     Возвращает *StrOut
323 Возвращает TEXT("")
```

<a id="sym-1324875"></a>

## ADebugCameraController::UpdateHiddenComponents

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 326 · function

```
void ADebugCameraController::UpdateHiddenComponents(const FVector & ViewLocation,TSet<FPrimitiveComponentId> & HiddenComponentsOut)
```

AST · строки 326–332

```
328 Если (OriginalControllerRef != nullptr)
330   Вызывает OriginalControllerRef->UpdateHiddenComponents(ViewLocation, HiddenComponentsOut)
```

<a id="sym-1324876"></a>

## ADebugCameraController::SpawnSpectatorPawn

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 334 · function

```
ASpectatorPawn * ADebugCameraController::SpawnSpectatorPawn()
```

AST · строки 334–374

```
336 Объявляет — ASpectatorPawn* SpawnedSpectator = nullptr;
339 Если (GetSpectatorPawn() == nullptr && IsLocalController())
341   Объявляет — AGameStateBase const* const GameState = GetWorld()->GetGameState();
342   Если (GameState)
344     Объявляет — FActorSpawnParameters SpawnParams;
345     Записывает в SpawnParams.Owner значение this
346     Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
347     Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
349     Записывает в SpawnedSpectator значение GetWorld()->SpawnActor<ASpectatorPawn>((*GameState->SpectatorClass ? *GameState->SpectatorClass : ASpectatorPawn::StaticClass()), GetSpawnLocation(), GetControlRotation(), SpawnParams)
350     Если (SpawnedSpectator)
352       Вызывает SpawnedSpectator->PossessedBy(this)
353       Вызывает SpawnedSpectator->DispatchRestart(true)
354       Если (SpawnedSpectator->PrimaryActorTick.bStartWithTickEnabled)
356         Вызывает SpawnedSpectator->SetActorTickEnabled(true)
359       Вызывает UE_LOGF(LogPlayerController, Verbose, "Spawned spectator %ls [server:%d]", *GetNameSafe(SpawnedSpectator), GetNetMode() < NM_Client)
361     Иначе
363       Вызывает UE_LOGF(LogPlayerController, Warning, "Failed to spawn spectator with class %ls", GameState->SpectatorClass ? *GameState->SpectatorClass->GetName() : TEXT("NULL"))
366   Иначе
369     Вызывает UE_LOGF(LogPlayerController, Verbose, "NULL GameState when trying to spawn spectator!")
373 Возвращает SpawnedSpectator != nullptr ? SpawnedSpectator : Super::SpawnSpectatorPawn()
```

<a id="sym-1324877"></a>

## ADebugCameraController::SetSpectatorPawn

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 376 · function

```
void ADebugCameraController::SetSpectatorPawn(ASpectatorPawn * NewSpectatorPawn)
```

AST · строки 376–394

```
378 Вызывает Super::SetSpectatorPawn(NewSpectatorPawn)
379 Если (GetSpectatorPawn())
381   Вызывает GetSpectatorPawn()->SetActorEnableCollision(false)
382   Записывает в GetSpectatorPawn()->PrimaryActorTick.bTickEvenWhenPaused значение bShouldPerformFullTickWhenPaused
383   Объявляет — USpectatorPawnMovement* SpectatorMovement = Cast<USpectatorPawnMovement>(GetSpectatorPawn()->GetMovementComponent());
384   Если (SpectatorMovement)
386     Записывает в SpectatorMovement->bIgnoreTimeDilation значение true
387     Записывает в SpectatorMovement->PrimaryComponentTick.bTickEvenWhenPaused значение bShouldPerformFullTickWhenPaused
388     Записывает в InitialMaxSpeed значение SpectatorMovement->MaxSpeed
389     Записывает в InitialAccel значение SpectatorMovement->Acceleration
390     Записывает в InitialDecel значение SpectatorMovement->Deceleration
391     Вызывает ApplySpeedScale()
```

<a id="sym-1324878"></a>

## ADebugCameraController::EndSpectatingState

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 396 · function

```
void ADebugCameraController::EndSpectatingState()
```

Передаёт управление DestroySpectatorPawn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает DestroySpectatorPawn()
```

<a id="sym-1324879"></a>

## ADebugCameraController::PostInitializeComponents

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 401 · function

```
void ADebugCameraController::PostInitializeComponents()
```

AST · строки 401–418

```
403 Вызывает Super::PostInitializeComponents()
406 Если ( MyHUD != nullptr )
408   Вызывает MyHUD->Destroy()
410 Объявляет — FActorSpawnParameters SpawnInfo;
411 Записывает в SpawnInfo.Owner значение this
412 Записывает в SpawnInfo.Instigator значение GetInstigator()
413 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
414 Обновляет SpawnInfo.ObjectFlags операцией |= с RF_Transient
415 Записывает в MyHUD значение GetWorld()->SpawnActor<ADebugCameraHUD>( SpawnInfo )
417 Вызывает ChangeState(NAME_Inactive)
```

<a id="sym-1324880"></a>

## ADebugCameraController::OnActivate

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 420 · function

```
void ADebugCameraController::OnActivate(APlayerController * OriginalPC)
```

AST · строки 420–466

```
423 Записывает в OriginalPlayer значение OriginalPC->Player
424 Записывает в OriginalControllerRef значение OriginalPC
426 Объявляет — FVector OrigCamLoc;
427 Объявляет — FRotator OrigCamRot;
428 Вызывает OriginalPC->GetPlayerViewPoint(OrigCamLoc, OrigCamRot)
429 Объявляет — float const OrigCamFOV = OriginalPC->PlayerCameraManager->GetFOVAngle();
431 Вызывает ChangeState(NAME_Spectating)
434 Вызывает SetInitialLocationAndRotation(OrigCamLoc, OrigCamRot)
436 Если (PlayerCameraManager)
438   Вызывает PlayerCameraManager->SetFOV( OrigCamFOV )
439   Вызывает PlayerCameraManager->UpdateCamera(0.0f)
443 Если (DrawFrustum == nullptr)
445   Записывает в DrawFrustum значение NewObject<UDrawFrustumComponent>(OriginalPC->PlayerCameraManager)
447 Если (DrawFrustum)
449   Вызывает DrawFrustum->SetVisibility(true)
450   Вызывает OriginalPC->SetActorHiddenInGame(false)
451   Вызывает OriginalPC->PlayerCameraManager->SetActorHiddenInGame(false)
453   Записывает в DrawFrustum->FrustumAngle значение OrigCamFOV
454   Вызывает DrawFrustum->SetAbsolute(true, true, false)
455   Вызывает DrawFrustum->SetRelativeLocation(OrigCamLoc)
456   Вызывает DrawFrustum->SetRelativeRotation(OrigCamRot)
457   Вызывает DrawFrustum->RegisterComponent()
459   Вызывает ConsoleCommand(TEXT("show camfrustums"))
462 Вызывает GetWorld()->AddController(this)
465 Вызывает ReceiveOnActivate(OriginalPC)
```

<a id="sym-1324881"></a>

## ADebugCameraController::AddCheats

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 469 · function

```
void ADebugCameraController::AddCheats(bool bForce)
```

AST · строки 469–476

```
471 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
472   Вызывает Super::AddCheats(true)
473   Ветка препроцессора — #else
474     Вызывает Super::AddCheats(bForce)
```

<a id="sym-1324882"></a>

## ADebugCameraController::OnDeactivate

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 478 · function

```
void ADebugCameraController::OnDeactivate(APlayerController * RestoredPC)
```

AST · строки 478–516

```
481 Если (bIsFrozenRendering)
483   Вызывает ConsoleCommand(TEXT("FreezeRendering"))
484   Записывает в bIsFrozenRendering значение false
487 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
489   Если (bEnableBufferVisualization)
491     Вызывает ToggleBufferVisualizationOverviewMode()
496 Записывает в bIsOrbitingSelectedActor значение false
498 Вызывает DrawFrustum->SetVisibility(false)
499 Вызывает ConsoleCommand(TEXT("show camfrustums"))
500 Вызывает DrawFrustum->UnregisterComponent()
501 Вызывает RestoredPC->SetActorHiddenInGame(true)
503 Если (RestoredPC->PlayerCameraManager)
505   Вызывает RestoredPC->PlayerCameraManager->SetActorHiddenInGame(true)
508 Записывает в OriginalControllerRef значение nullptr
509 Записывает в OriginalPlayer значение nullptr
511 Вызывает ChangeState(NAME_Inactive)
512 Вызывает GetWorld()->RemoveController(this)
515 Вызывает ReceiveOnDeactivate(RestoredPC)
```

<a id="sym-1324883"></a>

## ADebugCameraController::ToggleFreezeRendering

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 518 · function

```
void ADebugCameraController::ToggleFreezeRendering()
```

AST · строки 518–522

```
520 Вызывает ConsoleCommand(TEXT("FreezeRendering"))
521 Записывает в bIsFrozenRendering значение !bIsFrozenRendering
```

<a id="sym-1324884"></a>

## ADebugCameraController::PreProcessInput

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 524 · function

```
void ADebugCameraController::PreProcessInput(const float DeltaTime,const bool bGamePaused)
```

AST · строки 524–534

```
526 Если (bIsOrbitingSelectedActor)
528   Вызывает PreProcessInputForOrbit(DeltaTime, bGamePaused)
530 Иначе
532   Вызывает Super::PreProcessInput(DeltaTime, bGamePaused)
```

<a id="sym-1324885"></a>

## ADebugCameraController::UpdateRotation

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 536 · function

```
void ADebugCameraController::UpdateRotation(float DeltaTime)
```

AST · строки 536–546

```
538 Если (bIsOrbitingSelectedActor)
540   Вызывает UpdateRotationForOrbit(DeltaTime)
542 Иначе
544   Вызывает Super::UpdateRotation(DeltaTime)
```

<a id="sym-1324886"></a>

## ADebugCameraController::PreProcessInputForOrbit

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 548 · function

```
void ADebugCameraController::PreProcessInputForOrbit(const float DeltaTime,const bool bGamePaused)
```

AST · строки 548–563

```
550 Если (bIsOrbitingSelectedActor)
552   Если (APawn* const CurrentPawn = GetPawnOrSpectator())
554     Если (UPawnMovementComponent* MovementComponent = CurrentPawn->GetMovementComponent())
558       Записывает в MovementComponent->Velocity значение FVector::ZeroVector
559       Вызывает MovementComponent->UpdateComponentVelocity()
```

<a id="sym-1324887"></a>

## ADebugCameraController::UpdateRotationForOrbit

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 565 · function

```
void ADebugCameraController::UpdateRotationForOrbit(float DeltaTime)
```

AST · строки 565–628

```
567 Объявляет — APawn* const CurrentPawn = GetPawnOrSpectator();
569 Если (bIsOrbitingSelectedActor && CurrentPawn)
571   Объявляет — bool bUpdatePawn = false;
572   Объявляет — FRotator ViewRotation = GetControlRotation();
574   Если (!CurrentPawn->GetLastMovementInputVector().IsZero())
576     Объявляет — FRotationMatrix ObjectToWorld(ViewRotation);
577     Объявляет — FVector MoveDelta(CurrentPawn->GetActorLocation() - LastOrbitPawnLocation);
578     Объявляет — FVector MoveDeltaObj = ObjectToWorld.GetTransposed().TransformVector(MoveDelta);
582     Если (FMath::IsNearlyZero(MoveDeltaObj.Y, FVector::FReal(0.01)))
585       Объявляет — const float ForwardScale = 3.0f;
586       Записывает в OrbitRadius значение (MoveDeltaObj.X * ForwardScale > OrbitRadius - MIN_ORBIT_RADIUS) ? MIN_ORBIT_RADIUS : OrbitRadius - MoveDeltaObj.X * ForwardScale
588     Иначе
591       Объявляет — const float LateralScale = 2.0f;
592       Объявляет — FVector LateralDelta = ObjectToWorld.TransformVector(FVector(0.0f, MoveDeltaObj.Y * LateralScale, 0.0f));
593       Записывает в ViewRotation значение (OrbitPivot - LastOrbitPawnLocation - LateralDelta).ToOrientationRotator()
595     Записывает в bUpdatePawn значение true
597   Иначе
597     Если (!RotationInput.IsZero())
599       Обновляет ViewRotation операцией += с RotationInput
601       Объявляет — FVector Axis;
602       Объявляет — float Angle;
603       Объявляет — FVector OppositeViewVector = -1.0 * ViewRotation.Vector();
604       Вызывает FQuat::FindBetween(FVector::UpVector, OppositeViewVector).ToAxisAndAngle(Axis, Angle)
607       Объявляет — const float MinAngle = UE_PI / 18.f;
608       Объявляет — const float MaxAngle = UE_PI - MinAngle;
609       Если (Angle < MinAngle || Angle > MaxAngle)
611         Объявляет — float AdjustedAngle = FMath::Clamp(Angle, MinAngle, MaxAngle);
612         Записывает в OppositeViewVector значение FQuat(Axis, AdjustedAngle).RotateVector(FVector::UpVector)
613         Записывает в ViewRotation значение (-1.0 * OppositeViewVector).ToOrientationRotator()
616       Записывает в bUpdatePawn значение true
619   Если (bUpdatePawn)
621     Записывает в LastOrbitPawnLocation значение OrbitPivot - ViewRotation.Vector() * OrbitRadius
622     Вызывает CurrentPawn->SetActorLocation(LastOrbitPawnLocation)
624     Вызывает SetControlRotation(ViewRotation)
625     Вызывает CurrentPawn->FaceRotation(ViewRotation)
```

<a id="sym-1324888"></a>

## ADebugCameraController::GetPivotForOrbit

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 630 · function

```
bool ADebugCameraController::GetPivotForOrbit(FVector & PivotLocation) const
```

AST · строки 630–669

```
632 Если (SelectedActor.IsValid())
634   Если (bOrbitPivotUseCenter)
636     Объявляет — FBox BoundingBox(ForceInit);
637     Объявляет — int32 NumValidComponents = 0;
640     Объявляет — int32 NumSelectedActors = 0;
642     Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(SelectedActor.Get());
644     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MeshComponents.Num(); ++ComponentIndex)
646       Объявляет — UMeshComponent* MeshComponent = MeshComponents[ComponentIndex];
648       Если (MeshComponent->IsRegistered() && MeshComponent->IsVisible())
650         Обновляет BoundingBox операцией += с MeshComponent->Bounds.GetBox()
651         Операция — ++NumValidComponents
655     Если (NumValidComponents > 0)
657       Записывает в PivotLocation значение BoundingBox.GetCenter()
658       Возвращает true
661   Иначе
663     Записывает в PivotLocation значение SelectedHitPoint.Location
664     Возвращает true
668 Возвращает false
```

<a id="sym-1324889"></a>

## ADebugCameraController::ToggleOrbit

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 671 · function

```
void ADebugCameraController::ToggleOrbit(bool bOrbitCenter)
```

AST · строки 671–710

```
673 Если (bIsOrbitingSelectedActor)
675   Записывает в bIsOrbitingSelectedActor значение false
677 Иначе
679   Объявляет — APawn* const CurrentPawn = GetPawnOrSpectator();
680   Записывает в bOrbitPivotUseCenter значение bOrbitCenter
681   Записывает в bIsOrbitingSelectedActor значение (CurrentPawn && GetPivotForOrbit(OrbitPivot))
683   Если (bIsOrbitingSelectedActor)
685     Записывает в LastOrbitPawnLocation значение CurrentPawn->GetActorLocation()
686     Объявляет — FVector ViewVector = OrbitPivot - LastOrbitPawnLocation;
687     Объявляет — float ViewLength = ViewVector.Size();
689     Если (ViewLength == 0.0f)
691       Записывает в bIsOrbitingSelectedActor значение false
692       Завершает вызов без значения
694     Иначе
694       Если (ViewLength >= MIN_ORBIT_RADIUS)
696         Записывает в OrbitRadius значение ViewLength
698       Иначе
700         Записывает в LastOrbitPawnLocation значение OrbitPivot - ViewVector.GetSafeNormal() * MIN_ORBIT_RADIUS
701         Вызывает CurrentPawn->SetActorLocation(LastOrbitPawnLocation)
702         Записывает в OrbitRadius значение MIN_ORBIT_RADIUS
705     Объявляет — FRotator ViewRotation = ViewVector.ToOrientationRotator();
706     Вызывает SetControlRotation(ViewRotation)
707     Вызывает CurrentPawn->FaceRotation(ViewRotation)
```

<a id="sym-1324890"></a>

## ADebugCameraController::ToggleOrbitCenter

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 712 · function

```
void ADebugCameraController::ToggleOrbitCenter()
```

Передаёт управление ToggleOrbit с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 712–715

```
714 Вызывает ToggleOrbit(true)
```

<a id="sym-1324891"></a>

## ADebugCameraController::ToggleOrbitHitPoint

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 717 · function

```
void ADebugCameraController::ToggleOrbitHitPoint()
```

Передаёт управление ToggleOrbit с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает ToggleOrbit(false)
```

<a id="sym-1324892"></a>

## ADebugCameraController::EnableDebugViewmodes

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 724 · function

```
bool ADebugCameraController::EnableDebugViewmodes()
```

Возвращает результат AllowDebugViewmodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает AllowDebugViewmodes()
```

<a id="sym-1324893"></a>

## ADebugCameraController::EnableDebugBuffers

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 729 · function

```
bool ADebugCameraController::EnableDebugBuffers()
```

Возвращает результат AllowDebugViewmodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает AllowDebugViewmodes()
```

<a id="sym-1324894"></a>

## ADebugCameraController::CycleViewMode

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 734 · function

```
void ADebugCameraController::CycleViewMode()
```

AST · строки 734–775

```
736 Если (bEnableBufferVisualization)
738   Вызывает ToggleBufferVisualizationOverviewMode()
741 Если (UGameViewportClient* GameViewportClient = GetWorld()->GetGameViewport())
743   Объявляет — TArray<EViewModeIndex> DebugViewModes = UDebugCameraControllerSettings::Get()->GetCycleViewModes();
745   Если (DebugViewModes.Num() == 0)
747     Вызывает UE_LOGF(LogPlayerController, Warning, "Debug camera controller settings must specify at least one view mode for view mode cycling.")
748     Завершает вызов без значения
751   Объявляет — int32 CurrViewModeIndex = GameViewportClient->ViewModeIndex;
752   Объявляет — int32 CurrIndex = LastViewModeSettingsIndex;
754   Объявляет — int32 NextIndex = CurrIndex < DebugViewModes.Num() ? (CurrIndex + 1) % DebugViewModes.Num() : 0;
755   Объявляет — int32 NextViewModeIndex = DebugViewModes[NextIndex];
757   Если (NextViewModeIndex != CurrViewModeIndex)
759     Объявляет — FString NextViewModeName = GetViewModeName((EViewModeIndex)NextViewModeIndex);
761     Если (!NextViewModeName.IsEmpty())
763       Объявляет — FString Cmd("VIEWMODE ");
764       Обновляет Cmd операцией += с NextViewModeName
765       Вызывает GameViewportClient->ConsoleCommand(Cmd)
767     Иначе
769       Вызывает UE_LOGF(LogPlayerController, Warning, "Invalid view mode index %d.", NextViewModeIndex)
773   Записывает в LastViewModeSettingsIndex значение NextIndex
```

<a id="sym-1324895"></a>

## ADebugCameraController::GetBufferVisualizationOverviewTargets

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 777 · function

```
TArray<FString> ADebugCameraController::GetBufferVisualizationOverviewTargets()
```

AST · строки 777–816

```
779 Объявляет — TArray<FString> SelectedBuffers;
782 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.BufferVisualizationOverviewTargets"));
783 Если (CVar)
785   Объявляет — FString SelectedBufferNames = CVar->GetString();
788   Цикл с условием — while (SelectedBufferNames.Len() && SelectedBuffers.Num() < 16)
790     Объявляет — FString Left, Right;
793     Если (!SelectedBufferNames.Split(TEXT(","), &Left, &Right))
795       Записывает в Left значение SelectedBufferNames
796       Записывает в Right значение FString()
799     Вызывает Left.TrimStartInline()
800     Если (GetBufferMaterialName(*Left).IsEmpty())
802       Вызывает SelectedBuffers.Add(TEXT(""))
804     Иначе
806       Вызывает SelectedBuffers.Add(*Left)
808     Записывает в SelectedBufferNames значение Right
811 Иначе
813   Вызывает UE_LOGF(LogPlayerController, Warning, "Console variable r.BufferVisualizationOverviewTargets is not found.")
815 Возвращает SelectedBuffers
```

<a id="sym-1324896"></a>

## ADebugCameraController::ToggleBufferVisualizationOverviewMode

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 818 · function

```
void ADebugCameraController::ToggleBufferVisualizationOverviewMode()
```

AST · строки 818–852

```
820 Вызывает SetBufferVisualizationFullMode(false)
822 Если (UGameViewportClient* GameViewportClient = GetWorld()->GetGameViewport())
824   Записывает в bEnableBufferVisualization значение !bEnableBufferVisualization
826   Объявляет — FString Cmd("VIEWMODE ");
828   Если (bEnableBufferVisualization)
830     Обновляет Cmd операцией += с GetViewModeName(VMI_VisualizeBuffer)
832     Объявляет — TArray<FString> SelectedBuffers = GetBufferVisualizationOverviewTargets();
834     Если (CurrSelectedBuffer.IsEmpty() || !SelectedBuffers.Contains(CurrSelectedBuffer))
836       Вызывает GetNextBuffer(SelectedBuffers, 1)
839     Записывает в bLastDisplayEnabled значение IsDisplayEnabled()
840     Вызывает SetDisplay(false)
842   Иначе
844     Обновляет Cmd операцией += с GetViewModeName(EViewModeIndex::VMI_Lit)
845     Вызывает SetDisplay(bLastDisplayEnabled)
848   Вызывает GameViewportClient->ConsoleCommand(Cmd)
850   Вызывает SetupBufferVisualizationOverviewInput()
```

<a id="sym-1324897"></a>

## ADebugCameraController::UpdateVisualizeBufferPostProcessing

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 854 · function

```
void ADebugCameraController::UpdateVisualizeBufferPostProcessing(FFinalPostProcessSettings & InOutPostProcessingSettings)
```

AST · строки 854–869

```
856 Если (bEnableBufferVisualization)
858   Объявляет — FString BufferMaterialName = GetSelectedBufferMaterialName();
859   Если (!BufferMaterialName.IsEmpty())
861     Записывает в InOutPostProcessingSettings.bBufferVisualizationOverviewTargetIsSelected значение true
862     Записывает в InOutPostProcessingSettings.BufferVisualizationOverviewSelectedTargetMaterialName значение BufferMaterialName
863     Завершает вызов без значения
867 Записывает в InOutPostProcessingSettings.bBufferVisualizationOverviewTargetIsSelected значение false
868 Вызывает InOutPostProcessingSettings.BufferVisualizationOverviewSelectedTargetMaterialName.Empty()
```

<a id="sym-1324898"></a>

## ADebugCameraController::GetNextBuffer

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 871 · function

```
void ADebugCameraController::GetNextBuffer(int32 Step)
```

AST · строки 871–878

```
873 Если (bEnableBufferVisualization && !bEnableBufferVisualizationFullMode)
875   Объявляет — TArray<FString> OverviewBuffers = GetBufferVisualizationOverviewTargets();
876   Вызывает GetNextBuffer(OverviewBuffers, Step)
```

<a id="sym-1324899"></a>

## ADebugCameraController::GetNextBuffer

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 880 · function

```
void ADebugCameraController::GetNextBuffer(const TArray<FString> & OverviewBuffers,int32 Step)
```

AST · строки 880–951

```
882 Если (bEnableBufferVisualization && !bEnableBufferVisualizationFullMode)
884   Объявляет — int32 BufferIndex = 0;
886   Если (!CurrSelectedBuffer.IsEmpty())
888     Объявляет — bool bFoundIndex = false;
890     Цикл — for (int32 Index = 0; Index < OverviewBuffers.Num(); Index++)
892       Если (OverviewBuffers[Index] == CurrSelectedBuffer)
894         Записывает в BufferIndex значение Index
895         Записывает в bFoundIndex значение true
896         Выходит из ближайшего цикла или switch — break;
900     Если (!bFoundIndex)
902       Вызывает CurrSelectedBuffer.Empty()
906   Если (CurrSelectedBuffer.IsEmpty())
908     Перебор — for (FString Buffer : OverviewBuffers)
910       Если (!Buffer.IsEmpty())
912         Записывает в CurrSelectedBuffer значение Buffer
913         Выходит из ближайшего цикла или switch — break;
917   Иначе
919     Объявляет — int32 Incr = FMath::Abs(Step);
920     Объявляет — int32 Min = Incr == 1 ? (BufferIndex / 4) * 4 : BufferIndex % 4;
921     Объявляет — int32 Max = Min;
922     Цикл — for (int32 i = 0; i < 3 && Max + Incr < OverviewBuffers.Num(); i++)
922       Обновляет Max операцией += с Incr
924     Объявляет — auto Wrap = [&](int32 Index) { if (Index < Min) { Index = Max; } else if (Index > Max) { Index = Min; } return Index; };
938     Объявляет — int32 NextIndex = Wrap(BufferIndex + Step);
940     Цикл с условием — while (NextIndex != BufferIndex)
942       Если (!OverviewBuffers[NextIndex].IsEmpty())
944         Записывает в CurrSelectedBuffer значение OverviewBuffers[NextIndex]
945         Выходит из ближайшего цикла или switch — break;
947       Записывает в NextIndex значение Wrap(NextIndex + Step)
```

<a id="sym-1324900"></a>

## ADebugCameraController::GetNextBuffer::__anon1681762c0102

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 925 · function

```
ADebugCameraController::GetNextBuffer::__anon1681762c0102(int32 Index)
```

Лямбда AST · строки 925–936

```
924 Захват лямбды — [&]
926 Если (Index < Min)
928   Записывает в Index значение Max
930 Иначе
930   Если (Index > Max)
932     Записывает в Index значение Min
935 Возвращает Index
```

<a id="sym-1324901"></a>

## ADebugCameraController::BufferVisualizationMoveUp

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 953 · function

```
void ADebugCameraController::BufferVisualizationMoveUp()
```

Передаёт управление GetNextBuffer с аргументами -4. Сам вызов записан как отдельная инструкция.

AST · строки 953–956

```
955 Вызывает GetNextBuffer(-4)
```

<a id="sym-1324902"></a>

## ADebugCameraController::BufferVisualizationMoveDown

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 958 · function

```
void ADebugCameraController::BufferVisualizationMoveDown()
```

Передаёт управление GetNextBuffer с аргументами 4. Сам вызов записан как отдельная инструкция.

AST · строки 958–961

```
960 Вызывает GetNextBuffer(4)
```

<a id="sym-1324903"></a>

## ADebugCameraController::BufferVisualizationMoveRight

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 963 · function

```
void ADebugCameraController::BufferVisualizationMoveRight()
```

Передаёт управление GetNextBuffer с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 963–966

```
965 Вызывает GetNextBuffer(1)
```

<a id="sym-1324904"></a>

## ADebugCameraController::BufferVisualizationMoveLeft

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 968 · function

```
void ADebugCameraController::BufferVisualizationMoveLeft()
```

Передаёт управление GetNextBuffer с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 968–971

```
970 Вызывает GetNextBuffer(-1)
```

<a id="sym-1324905"></a>

## ADebugCameraController::GetBufferMaterialName

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 973 · function

```
FString ADebugCameraController::GetBufferMaterialName(const FString & InBufferName)
```

AST · строки 973–984

```
975 Если (!InBufferName.IsEmpty())
977   Если (UMaterialInterface* Material = GetBufferVisualizationData().GetMaterial(*InBufferName))
979     Возвращает Material->GetName()
983 Возвращает TEXT("")
```

<a id="sym-1324906"></a>

## ADebugCameraController::GetSelectedBufferMaterialName

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 986 · function

```
FString ADebugCameraController::GetSelectedBufferMaterialName()
```

Возвращает результат GetBufferMaterialName с аргументами CurrSelectedBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–989

```
988 Возвращает GetBufferMaterialName(CurrSelectedBuffer)
```

<a id="sym-1324907"></a>

## ADebugCameraController::ConsumeAxisMotion

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 991 · function

```
void ADebugCameraController::ConsumeAxisMotion(float Val)
```

AST · строки 991–994

```
992 Пустое тело функции.
```

<a id="sym-1324908"></a>

## ADebugCameraController::ToggleBufferVisualizationFullMode

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 996 · function

```
void ADebugCameraController::ToggleBufferVisualizationFullMode()
```

Передаёт управление SetBufferVisualizationFullMode с аргументами !bEnableBufferVisualizationFullMode. Сам вызов записан как отдельная инструкция.

AST · строки 996–999

```
998 Вызывает SetBufferVisualizationFullMode(!bEnableBufferVisualizationFullMode)
```

<a id="sym-1324909"></a>

## ADebugCameraController::SetBufferVisualizationFullMode

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1001 · function

```
void ADebugCameraController::SetBufferVisualizationFullMode(bool bFullMode)
```

AST · строки 1001–1021

```
1003 Если (bEnableBufferVisualizationFullMode != bFullMode)
1005   Объявляет — static IConsoleVariable* ICVar = IConsoleManager::Get().FindConsoleVariable(FBufferVisualizationData::GetVisualizationTargetConsoleCommandName());
1006   Если (ICVar)
1008     Записывает в bEnableBufferVisualizationFullMode значение bFullMode
1010     Объявляет — static const FName EmptyName = NAME_None;
1011     Вызывает ICVar->Set(bFullMode ? *CurrSelectedBuffer : *EmptyName.ToString(), ECVF_SetByCode)
1013     Вызывает SetupBufferVisualizationOverviewInput()
1014     Вызывает SetDisplay(bEnableBufferVisualizationFullMode)
1016   Иначе
1018     Вызывает UE_LOGF(LogPlayerController, Verbose, "Console variable %ls does not exist.", FBufferVisualizationData::GetVisualizationTargetConsoleCommandName())
```

<a id="sym-1324910"></a>

## ADebugCameraController::SelectTargetedObject

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1025 · function

```
void ADebugCameraController::SelectTargetedObject()
```

AST · строки 1025–1038

```
1027 Объявляет — FVector CamLoc;
1028 Объявляет — FRotator CamRot;
1029 Вызывает GetPlayerViewPoint(CamLoc, CamRot)
1031 Объявляет — FHitResult Hit;
1032 Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), true, this);
1033 Объявляет — bool const bHit = GetWorld()->LineTraceSingleByChannel(Hit, CamLoc, CamRot.Vector() * 5000.f * 20.f + CamLoc, ECC_Pawn, TraceParams);
1034 Если ( bHit)
1036   Вызывает Select(Hit)
```

<a id="sym-1324911"></a>

## ADebugCameraController::ShowDebugSelectedInfo

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1040 · function

```
void ADebugCameraController::ShowDebugSelectedInfo()
```

AST · строки 1040–1043

```
1042 Записывает в bShowSelectedInfo значение !bShowSelectedInfo
```

<a id="sym-1324912"></a>

## ADebugCameraController::IncreaseCameraSpeed

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1045 · function

```
void ADebugCameraController::IncreaseCameraSpeed()
```

AST · строки 1045–1049

```
1047 Обновляет SpeedScale операцией += с SPEED_SCALE_ADJUSTMENT
1048 Вызывает ApplySpeedScale()
```

<a id="sym-1324913"></a>

## ADebugCameraController::DecreaseCameraSpeed

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1051 · function

```
void ADebugCameraController::DecreaseCameraSpeed()
```

AST · строки 1051–1056

```
1053 Обновляет SpeedScale операцией -= с SPEED_SCALE_ADJUSTMENT
1054 Записывает в SpeedScale значение FMath::Max(SPEED_SCALE_ADJUSTMENT, SpeedScale)
1055 Вызывает ApplySpeedScale()
```

<a id="sym-1324914"></a>

## ADebugCameraController::ApplySpeedScale

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1058 · function

```
void ADebugCameraController::ApplySpeedScale()
```

AST · строки 1058–1071

```
1060 Объявляет — ASpectatorPawn* Spectator = GetSpectatorPawn();
1061 Если (Spectator)
1063   Объявляет — USpectatorPawnMovement* SpectatorMovement = Cast<USpectatorPawnMovement>(Spectator->GetMovementComponent());
1064   Если (SpectatorMovement)
1066     Записывает в SpectatorMovement->MaxSpeed значение InitialMaxSpeed * SpeedScale
1067     Записывает в SpectatorMovement->Acceleration значение InitialAccel * SpeedScale
1068     Записывает в SpectatorMovement->Deceleration значение InitialDecel * SpeedScale
```

<a id="sym-1324915"></a>

## ADebugCameraController::SetPawnMovementSpeedScale

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1072 · function

```
void ADebugCameraController::SetPawnMovementSpeedScale(const float NewSpeedScale)
```

AST · строки 1072–1076

```
1074 Записывает в SpeedScale значение NewSpeedScale
1075 Вызывает ApplySpeedScale()
```

<a id="sym-1324916"></a>

## ADebugCameraController::IncreaseFOV

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1078 · function

```
void ADebugCameraController::IncreaseFOV()
```

AST · строки 1078–1084

```
1080 Если (PlayerCameraManager)
1082   Вызывает PlayerCameraManager->SetFOV( PlayerCameraManager->GetFOVAngle() + 1.f )
```

<a id="sym-1324917"></a>

## ADebugCameraController::DecreaseFOV

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1085 · function

```
void ADebugCameraController::DecreaseFOV()
```

AST · строки 1085–1091

```
1087 Если (PlayerCameraManager)
1089   Вызывает PlayerCameraManager->SetFOV( PlayerCameraManager->GetFOVAngle() - 1.f )
```

<a id="sym-1324918"></a>

## ADebugCameraController::ToggleDisplay

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1093 · function

```
void ADebugCameraController::ToggleDisplay()
```

AST · строки 1093–1099

```
1095 Если (MyHUD)
1097   Вызывает MyHUD->ShowHUD()
```

<a id="sym-1324919"></a>

## ADebugCameraController::IsDisplayEnabled

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1101 · function

```
bool ADebugCameraController::IsDisplayEnabled()
```

AST · строки 1101–1104

```
1103 Возвращает (MyHUD && MyHUD->bShowHUD)
```

<a id="sym-1324920"></a>

## ADebugCameraController::SetDisplay

Source/Runtime/Engine/Private/DebugCameraController.cpp, строка 1106 · function

```
void ADebugCameraController::SetDisplay(bool bEnabled)
```

AST · строки 1106–1112

```
1108 Если (IsDisplayEnabled() != bEnabled)
1110   Вызывает ToggleDisplay()
```

<a id="sym-1324921"></a>

## UDebugCameraControllerSettings::UDebugCameraControllerSettings

Source/Runtime/Engine/Private/DebugCameraControllerSettings.cpp, строка 7 · function

```
UDebugCameraControllerSettings::UDebugCameraControllerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–19

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в SectionName значение TEXT("Debug Camera Controller")
12 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_Lit))
13 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_Unlit))
14 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_Wireframe))
15 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_Lit_DetailLighting))
16 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_ReflectionOverride))
17 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_CollisionPawn))
18 Вызывает CycleViewModes.Add(FDebugCameraControllerSettingsViewModeIndex(VMI_CollisionVisibility))
```

<a id="sym-1324922"></a>

## UDebugCameraControllerSettings::GetCycleViewModes

Source/Runtime/Engine/Private/DebugCameraControllerSettings.cpp, строка 21 · function

```
TArray<EViewModeIndex> UDebugCameraControllerSettings::GetCycleViewModes()
```

AST · строки 21–31

```
23 Объявляет — TArray<EViewModeIndex> ViewModes;
25 Перебор — for (FDebugCameraControllerSettingsViewModeIndex Mode : CycleViewModes)
27   Вызывает ViewModes.Add(Mode.ViewModeIndex)
30 Возвращает ViewModes
```

<a id="sym-1324923"></a>

## UDebugCameraControllerSettings::PostLoad

Source/Runtime/Engine/Private/DebugCameraControllerSettings.cpp, строка 35 · function

```
void UDebugCameraControllerSettings::PostLoad()
```

AST · строки 35–39

```
37 Вызывает Super::PostLoad()
38 Вызывает RemoveInvalidViewModes()
```

<a id="sym-1324924"></a>

## UDebugCameraControllerSettings::PostEditChangeProperty

Source/Runtime/Engine/Private/DebugCameraControllerSettings.cpp, строка 41 · function

```
void UDebugCameraControllerSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–45

```
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Вызывает RemoveInvalidViewModes()
```

<a id="sym-1324925"></a>

## UDebugCameraControllerSettings::RemoveInvalidViewModes

Source/Runtime/Engine/Private/DebugCameraControllerSettings.cpp, строка 47 · function

```
void UDebugCameraControllerSettings::RemoveInvalidViewModes()
```

AST · строки 47–60

```
49 Объявляет — UEnum* ViewModeIndexEnum = StaticEnum<EViewModeIndex>();
51 Цикл — for (int32 i = 0; i < CycleViewModes.Num(); i++)
53   Объявляет — FString ViewModeName = ViewModeIndexEnum->GetNameStringByIndex((int32)CycleViewModes[i].ViewModeIndex);
54   Если (ViewModeName.IsEmpty())
56     Вызывает CycleViewModes.RemoveAt(i)
57     Операция — i--
```

<a id="sym-1324926"></a>

## ADebugCameraHUD::ADebugCameraHUD

Source/Runtime/Engine/Private/DebugCameraHUD.cpp, строка 34 · function

```
ADebugCameraHUD::ADebugCameraHUD(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–38

```
35 Инициализирует — : Super(ObjectInitializer)
37 Вызывает SetHidden(false)
```

<a id="sym-1324927"></a>

## ADebugCameraHUD::DisplayMaterials

Source/Runtime/Engine/Private/DebugCameraHUD.cpp, строка 40 · function

```
bool ADebugCameraHUD::DisplayMaterials(float X,float & Y,float DY,UMeshComponent * MeshComp)
```

AST · строки 40–60

```
42 Объявляет — bool bDisplayedMaterial = false;
43 Если ( MeshComp != NULL )
45   Объявляет — FFontRenderInfo FontRenderInfo = Canvas->CreateFontRenderInfo(false, true);
47   Объявляет — UFont* Font = GEngine->GetSmallFont();
48   Цикл — for ( int32 MaterialIndex = 0; MaterialIndex < MeshComp->GetNumMaterials(); ++MaterialIndex )
50     Объявляет — UMaterialInterface* Material = MeshComp->GetMaterial(MaterialIndex);
51     Если ( Material != NULL )
53       Обновляет Y операцией += с DY
54       Вызывает Canvas->DrawText(Font, FString::Printf(TEXT("Material: '%s'"), *Material->GetFName().ToString()), X + DY, Y, 1.f, 1.f, FontRenderInfo )
55       Записывает в bDisplayedMaterial значение true
59 Возвращает bDisplayedMaterial
```

<a id="sym-1324928"></a>

## ADebugCameraHUD::PostRender

Source/Runtime/Engine/Private/DebugCameraHUD.cpp, строка 62 · function

```
void ADebugCameraHUD::PostRender()
```

AST · строки 62–274

```
64 Вызывает Super::PostRender()
66 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
67   Если (bShowHUD)
69     Объявляет — ADebugCameraController* DCC = Cast<ADebugCameraController>( PlayerOwner );
70     Объявляет — UFont* RenderFont = GEngine->GetSmallFont();
71     Если ( DCC != NULL )
73       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
74         Если (ADebugCameraController::EnableDebugBuffers() && DCC->bEnableBufferVisualizationFullMode)
76           Записывает в RenderFont значение GEngine->GetMediumFont()
77           Объявляет — FFontRenderInfo FontRenderInfo = Canvas->CreateFontRenderInfo(false, true);
79           Вызывает Canvas->SetDrawColor(255, 255, 64, 255)
80           Объявляет — FString BufferText = DCC->GetSelectedBufferMaterialName();
81           Объявляет — float xl, yl;
82           Вызывает Canvas->StrLen(RenderFont, BufferText, xl, yl)
83           Объявляет — float X = Canvas->SizeX * 0.05f;
84           Объявляет — float Y = Canvas->SizeY < 3.0f * yl ? 0.0f : Canvas->SizeY - 3.0f * yl;
85           Вызывает Canvas->DrawText(RenderFont, BufferText, X, Y, 1.f, 1.f, FontRenderInfo)
87           Завершает вызов без значения
91       Объявляет — FFontRenderInfo FontRenderInfo = Canvas->CreateFontRenderInfo(false, true);
93       Вызывает Canvas->SetDrawColor(64, 64, 255, 255)
94       Объявляет — FString MyText = "Debug Camera";
95       Объявляет — float xl, yl;
96       Вызывает Canvas->StrLen(RenderFont, MyText, xl, yl)
97       Объявляет — float X = FMath::FloorToFloat(Canvas->SizeX * 0.05f);
98       Объявляет — float Y = yl;
99       Обновляет yl операцией += с 2*Y
100       Вызывает Canvas->DrawText(RenderFont, MyText, X, yl, 1.f, 1.f, FontRenderInfo)
102       Вызывает Canvas->SetDrawColor(200, 200, 128, 255)
104       Объявляет — FVector const CamLoc = DCC->PlayerCameraManager->GetCameraLocation();
105       Объявляет — FRotator const CamRot = DCC->PlayerCameraManager->GetCameraRotation();
106       Объявляет — float const CamFOV = DCC->PlayerCameraManager->GetFOVAngle();
108       Обновляет yl операцией += с Y
110       Объявляет — FString const LocRotString = FString::Printf(TEXT("Loc=(%.1f, %.1f, %.1f) Rot=(%.1f, %.1f, %.1f)"), CamLoc.X, CamLoc.Y, CamLoc.Z, CamRot.Pitch, CamRot.Yaw, CamRot.Roll);
111       Вызывает Canvas->DrawText(RenderFont, LocRotString, X, yl, 1.f, 1.f, FontRenderInfo)
112       Обновляет yl операцией += с Y
114       Объявляет — FString const FOVString = FString::Printf(TEXT("HFOV=%.1f"), CamFOV);
115       Вызывает Canvas->DrawText(RenderFont, FOVString, X, yl, 1.f, 1.f, FontRenderInfo)
116       Обновляет yl операцией += с Y
118       Объявляет — FString const SpeedScaleString = FString::Printf(TEXT("SpeedScale=%.2fx"), DCC->SpeedScale);
119       Вызывает Canvas->DrawText(RenderFont, SpeedScaleString, X, yl, 1.f, 1.f, FontRenderInfo)
120       Обновляет yl операцией += с Y
122       Объявляет — FString const SpeedString = FString::Printf(TEXT("MaxSpeed=%.1f"), DCC->GetSpectatorPawn() && DCC->GetSpectatorPawn()->GetMovementComponent() ? DCC->GetSpectatorPawn()->GetMovementComponent()->GetMaxSpeed() : 0.f);
123       Вызывает Canvas->DrawText(RenderFont, SpeedString, X, yl, 1.f, 1.f, FontRenderInfo)
124       Обновляет yl операцией += с Y
126       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
127         Если (ADebugCameraController::EnableDebugViewmodes())
129           Объявляет — FString const ViewModeString = FString::Printf(TEXT("ViewMode=%s"), GetWorld()->GetGameViewport() ? GetViewModeName((EViewModeIndex)GetWorld()->GetGameViewport()->ViewModeIndex) : TEXT("<Not found>"));
130           Вызывает Canvas->DrawText(RenderFont, ViewModeString, X, yl, 1.f, 1.f, FontRenderInfo)
131           Обновляет yl операцией += с Y
134       Объявляет — const TCHAR* CVarComplexName = TEXT("g.DebugCameraTraceComplex");
135       Объявляет — bool bTraceComplex = true;
137       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
138         Записывает в bTraceComplex значение CVarDebugCameraTraceComplex.GetValueOnGameThread() != 0
141       Объявляет — FCollisionQueryParams TraceParams(NAME_None, FCollisionQueryParams::GetUnknownStatId(), bTraceComplex, this);
142       Записывает в TraceParams.bReturnPhysicalMaterial значение true
143       Объявляет — FHitResult Hit;
144       Объявляет — bool bHit = GetWorld()->LineTraceSingleByChannel(Hit, CamLoc, CamRot.Vector() * 100000.f + CamLoc, ECC_Visibility, TraceParams);
146       Обновляет yl операцией += с Y
147       Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("Trace info (%s = %d):"), CVarComplexName, bTraceComplex ? 1 : 0), X, yl, 1.f, 1.f, FontRenderInfo)
149       Если ( bHit )
151         Объявляет — const FActorInstanceHandle& HitHandle = Hit.HitObjectHandle;
152         Обновляет yl операцией += с Y
153         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitLoc:%s HitNorm:%s"), *Hit.Location.ToString(), *Hit.Normal.ToString() ), X, yl, 1.f, 1.f, FontRenderInfo)
154         Обновляет yl операцией += с Y
155         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitDist: %f"), Hit.Distance), X, yl, 1.f, 1.f, FontRenderInfo)
156         Обновляет yl операцией += с Y
157         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitObject: '%s'"), *HitHandle.GetName()), X, yl, 1.f, 1.f, FontRenderInfo)
158         Обновляет yl операцией += с Y
159         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitComponent: '%s'"), Hit.Component.Get() ? *Hit.Component.Get()->GetFName().ToString() : TEXT("<NULL>")), X, yl, 1.f, 1.f, FontRenderInfo)
160         Обновляет yl операцией += с Y
161         Объявляет — UClass* HitClass = HitHandle.GetRepresentedClass();
162         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitHandle Class: '%s'"), HitClass ? *HitClass->GetName() : TEXT("<Not Found>") ), X, yl, 1.f, 1.f, FontRenderInfo)
163         Обновляет yl операцией += с Y
163         Объявляет — AActor* HitActor = HitHandle.FetchActor();
164         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitActorPath: '%s'"), HitActor ? *HitActor->GetPathName() : TEXT("<Not Found>")), X, yl, 1.f, 1.f, FontRenderInfo)
165         Обновляет yl операцией += с Y
166         Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("HitPhysMat: '%s'"), Hit.PhysMaterial.Get() ? *Hit.PhysMaterial.Get()->GetPathName() : TEXT("<Not Found>")), X, yl, 1.f, 1.f, FontRenderInfo)
167         Обновляет yl операцией += с Y
169         Объявляет — bool bFoundMaterial = false;
170         Если ( Hit.Component != NULL )
172           Записывает в bFoundMaterial значение DisplayMaterials( X, yl, Y, Cast<UMeshComponent>(Hit.Component.Get()) )
174         Иначе
176           Перебор — for (UActorComponent* Component : GetComponents())
178             Объявляет — UMeshComponent* MeshComp = Cast<UMeshComponent>(Component);
179             Если (MeshComp && MeshComp->IsRegistered())
181               Записывает в bFoundMaterial значение bFoundMaterial || DisplayMaterials( X, yl, Y, MeshComp )
185         Если ( bFoundMaterial == false )
187           Обновляет yl операцией += с Y
188           Вызывает Canvas->DrawText(RenderFont, TEXT("Material: NULL"), X + Y, yl, 1.f, 1.f, FontRenderInfo )
191         Если (!DCC->bIsOrbitingSelectedActor)
193           Вызывает DrawDebugLine(GetWorld(), Hit.Location, Hit.Location + Hit.Normal*30.f, FColor::White)
195           Если (DCC->SelectedActor.IsValid())
197             Вызывает DrawDebugLine(GetWorld(), DCC->SelectedHitPoint.Location, DCC->SelectedHitPoint.Location + DCC->SelectedHitPoint.Normal*30.f, FColor::Red)
201       Иначе
203         Обновляет yl операцией += с Y
204         Вызывает Canvas->DrawText( RenderFont, TEXT("No trace Hit"), X, yl, 1.f, 1.f, FontRenderInfo)
207       Если (DCC->bShowSelectedInfo && DCC->SelectedActor.IsValid())
209         Если (DCC->bIsOrbitingSelectedActor)
211           Если (DCC->bOrbitPivotUseCenter)
213             Обновляет yl операцией += с Y
214             Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("Orbiting actor (center): '%s'"), *DCC->SelectedActor->GetFName().ToString()), X, yl, 1.f, 1.f, FontRenderInfo)
216           Иначе
218             Обновляет yl операцией += с Y
219             Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("Orbiting actor (hitpoint): '%s'"), *DCC->SelectedActor->GetFName().ToString()), X, yl, 1.f, 1.f, FontRenderInfo)
222         Иначе
224           Обновляет yl операцией += с Y
225           Вызывает Canvas->DrawText(RenderFont, FString::Printf(TEXT("Selected actor: '%s'"), *DCC->SelectedActor->GetFName().ToString()), X, yl, 1.f, 1.f, FontRenderInfo)
227         Вызывает DisplayMaterials(X, yl, Y, Cast<UMeshComponent>(DCC->SelectedComponent))
232       Обновляет yl операцией += с Y*2
234       Вызывает Canvas->SetDrawColor(64, 64, 255, 255)
235       Вызывает Canvas->DrawText(RenderFont, TEXT("Controls"), X, yl, 1.f, 1.f, FontRenderInfo)
236       Обновляет yl операцией += с Y
238       Вызывает Canvas->SetDrawColor(200, 200, 128, 255)
239       Вызывает Canvas->DrawText(RenderFont, TEXT("FOV +/-: ,/. or DPad Up/Down"), X, yl, 1.f, 1.f, FontRenderInfo)
240       Обновляет yl операцией += с Y
242       Вызывает Canvas->DrawText(RenderFont, TEXT("Speed +/-: MouseWheel or +/- or LB/RB"), X, yl, 1.f, 1.f, FontRenderInfo)
243       Обновляет yl операцией += с Y
245       Вызывает Canvas->DrawText(RenderFont, TEXT("Freeze Rendering: F or YButton"), X, yl, 1.f, 1.f, FontRenderInfo)
246       Обновляет yl операцией += с Y
248       Вызывает Canvas->DrawText(RenderFont, TEXT("Toggle Display: BackSpace or XButton"), X, yl, 1.f, 1.f, FontRenderInfo)
249       Обновляет yl операцией += с Y
251       Вызывает Canvas->DrawText(RenderFont, TEXT("Orbit Selected Hitpoint: O"), X, yl, 1.f, 1.f, FontRenderInfo)
252       Обновляет yl операцией += с Y
254       Вызывает Canvas->DrawText(RenderFont, TEXT("Orbit Selected Actor: Shift-O"), X, yl, 1.f, 1.f, FontRenderInfo)
255       Обновляет yl операцией += с Y
257       Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
259         Если (ADebugCameraController::EnableDebugBuffers())
261           Вызывает Canvas->DrawText(RenderFont, TEXT("Toggle Buffer Visualization: B ('Enter' to toggle full buffer mode)"), X, yl, 1.f, 1.f, FontRenderInfo)
262           Обновляет yl операцией += с Y
265         Если (ADebugCameraController::EnableDebugViewmodes())
267           Вызывает Canvas->DrawText(RenderFont, TEXT("Cycle View Mode: V"), X, yl, 1.f, 1.f, FontRenderInfo)
268           Обновляет yl операцией += с Y
```

<a id="sym-1324929"></a>

## FDebugCameraManager::FDebugCameraManager

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 9 · function

```
FDebugCameraManager::FDebugCameraManager()
```

AST · строки 9–14

```
11 Записывает в DebugCameraControllerClass значение ADebugCameraController::StaticClass()
13 Записывает в GameInstanceWorldChangedHandle значение FWorldDelegates::OnGameInstanceWorldChanged.AddRaw(this, &FDebugCameraManager::HandleGameInstanceWorldChanged)
```

<a id="sym-1324930"></a>

## FDebugCameraManager::~FDebugCameraManager

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 16 · function

```
FDebugCameraManager::~FDebugCameraManager()
```

Передаёт управление FWorldDelegates::OnGameInstanceWorldChanged.Remove с аргументами GameInstanceWorldChangedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FWorldDelegates::OnGameInstanceWorldChanged.Remove(GameInstanceWorldChangedHandle)
```

<a id="sym-1324931"></a>

## FDebugCameraManager::AddReferencedObjects

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 21 · function

```
void FDebugCameraManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 21–27

```
23 Перебор — for (TPair<TObjectKey<UPlayer>, FDebugCameraControllerStatus>& Pair : PlayerToDebugCameraControllerMap)
25   Вызывает Collector.AddReferencedObject(Pair.Value.DebugCameraController)
```

<a id="sym-1324932"></a>

## FDebugCameraManager::Get

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 29 · function

```
FDebugCameraManager & FDebugCameraManager::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FDebugCameraManager DebugCameraManager;
32 Возвращает DebugCameraManager
```

<a id="sym-1324933"></a>

## FDebugCameraManager::HandleGameInstanceWorldChanged

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 35 · function

```
void FDebugCameraManager::HandleGameInstanceWorldChanged(UGameInstance * GameInstance,UWorld * OldWorld,UWorld * NewWorld)
```

Передаёт управление PlayerToDebugCameraControllerMap.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает PlayerToDebugCameraControllerMap.Reset()
```

<a id="sym-1324934"></a>

## FDebugCameraManager::EnableDebugCamera

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 40 · function

```
void FDebugCameraManager::EnableDebugCamera(APlayerController * PlayerController)
```

AST · строки 40–77

```
42 Если (PlayerController && PlayerController->Player && PlayerController->IsLocalPlayerController())
44   Объявляет — ADebugCameraController* DebugCameraController = nullptr;
45   Если (FDebugCameraControllerStatus* DebugCameraControllerStatus = PlayerToDebugCameraControllerMap.Find(PlayerController->Player))
47     Если (DebugCameraControllerStatus->bIsActive)
49       Завершает вызов без значения
51     Записывает в DebugCameraController значение DebugCameraControllerStatus->DebugCameraController
54   Если (DebugCameraController == nullptr)
57     Объявляет — FActorSpawnParameters SpawnInfo;
58     Записывает в SpawnInfo.Instigator значение PlayerController->GetInstigator()
59     Записывает в DebugCameraController значение PlayerController->GetWorld()->SpawnActor<ADebugCameraController>(DebugCameraControllerClass, SpawnInfo)
60     Если (DebugCameraController != nullptr)
62       Вызывает PlayerToDebugCameraControllerMap.Add(PlayerController->Player, FDebugCameraControllerStatus(DebugCameraController, false))
66   Если (ensure(DebugCameraController != nullptr))
68     Записывает в PlayerToDebugCameraControllerMap[PlayerController->Player].bIsActive значение true
71     Вызывает DebugCameraController->OnActivate(PlayerController)
74     Вызывает PlayerController->Player->SwitchController(DebugCameraController)
```

<a id="sym-1324935"></a>

## FDebugCameraManager::DisableDebugCamera

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 79 · function

```
void FDebugCameraManager::DisableDebugCamera(APlayerController * PlayerController)
```

AST · строки 79–96

```
81 Объявляет — FDebugCameraControllerStatus* DebugCameraControllerStatus = GetDebugCameraControllerStatus(PlayerController);
82 Если (DebugCameraControllerStatus)
84   Если (DebugCameraControllerStatus->bIsActive)
86     Объявляет — TObjectPtr<ADebugCameraController> DebugCameraController = DebugCameraControllerStatus->DebugCameraController;
87     Если (DebugCameraController != nullptr && DebugCameraController->OriginalPlayer != nullptr)
89       Вызывает DebugCameraController->OriginalPlayer->SwitchController(DebugCameraController->OriginalControllerRef)
90       Вызывает DebugCameraController->OnDeactivate(DebugCameraController->OriginalControllerRef)
91       Записывает в DebugCameraController->Player значение nullptr
92       Записывает в DebugCameraControllerStatus->bIsActive значение false
```

<a id="sym-1324936"></a>

## FDebugCameraManager::IsDebugCameraActive

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 98 · function

```
bool FDebugCameraManager::IsDebugCameraActive(const APlayerController * PlayerController) const
```

AST · строки 98–102

```
100 Объявляет — const FDebugCameraControllerStatus* DebugCameraControllerStatus = GetDebugCameraControllerStatus(PlayerController);
101 Возвращает DebugCameraControllerStatus && DebugCameraControllerStatus->bIsActive
```

<a id="sym-1324937"></a>

## FDebugCameraManager::GetCameraController

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 104 · function

```
ADebugCameraController * FDebugCameraManager::GetCameraController(const APlayerController * PlayerController)
```

AST · строки 104–111

```
106 Если (const FDebugCameraControllerStatus* DebugCameraControllerStatus = GetDebugCameraControllerStatus(PlayerController))
108   Возвращает DebugCameraControllerStatus->DebugCameraController
110 Возвращает nullptr
```

<a id="sym-1324938"></a>

## FDebugCameraManager::GetDebugCameraControllerStatus

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 113 · function

```
FDebugCameraManager::FDebugCameraControllerStatus * FDebugCameraManager::GetDebugCameraControllerStatus(const APlayerController * PlayerController)
```

AST · строки 113–136

```
115 Если (PlayerController != nullptr)
117   Если (PlayerController->Player != nullptr)
119     Если (FDebugCameraControllerStatus* DebugCameraControllerStatus = PlayerToDebugCameraControllerMap.Find(PlayerController->Player))
121       Возвращает DebugCameraControllerStatus
124   Иначе
126     Перебор — for (TPair<TObjectKey<UPlayer>, FDebugCameraControllerStatus>& PlayerToDebugCameraController : PlayerToDebugCameraControllerMap)
128       Если (PlayerToDebugCameraController.Value.DebugCameraController && PlayerToDebugCameraController.Value.DebugCameraController->OriginalControllerRef == PlayerController)
130         Возвращает &PlayerToDebugCameraController.Value
135 Возвращает nullptr
```

<a id="sym-1324939"></a>

## FDebugCameraManager::GetDebugCameraControllerStatus

Source/Runtime/Engine/Private/DebugCameraManager.cpp, строка 138 · function

```
const FDebugCameraManager::FDebugCameraControllerStatus * FDebugCameraManager::GetDebugCameraControllerStatus(const APlayerController * PlayerController) const
```

AST · строки 138–161

```
140 Если (PlayerController != nullptr)
142   Если (PlayerController->Player != nullptr)
144     Если (const FDebugCameraControllerStatus* DebugCameraControllerStatus = PlayerToDebugCameraControllerMap.Find(PlayerController->Player))
146       Возвращает DebugCameraControllerStatus
149   Иначе
151     Перебор — for (const TPair<TObjectKey<UPlayer>, FDebugCameraControllerStatus>& PlayerToDebugCameraController : PlayerToDebugCameraControllerMap)
153       Если (PlayerToDebugCameraController.Value.DebugCameraController && PlayerToDebugCameraController.Value.DebugCameraController->OriginalControllerRef == PlayerController)
155         Возвращает &PlayerToDebugCameraController.Value
160 Возвращает nullptr
```

<a id="sym-1324940"></a>

## UDebugGarbageCollectionGraph::StartDrawing

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 18 · function

```
void UDebugGarbageCollectionGraph::StartDrawing()
```

AST · строки 18–27

```
20 Если (DrawHandle.IsValid())
22   Завершает вызов без значения
24 Записывает в DrawHandle значение UDebugDrawService::Register(TEXT("Game"), FDebugDrawDelegate::CreateUObject(this, &UDebugGarbageCollectionGraph::Draw))
```

<a id="sym-1324941"></a>

## UDebugGarbageCollectionGraph::StopDrawing

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 29 · function

```
void UDebugGarbageCollectionGraph::StopDrawing()
```

AST · строки 29–37

```
31 Если (!DrawHandle.IsValid())
33   Завершает вызов без значения
35 Вызывает UDebugDrawService::Unregister(DrawHandle)
36 Вызывает DrawHandle.Reset()
```

<a id="sym-1324942"></a>

## UDebugGarbageCollectionGraph::Draw

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 39 · function

```
void UDebugGarbageCollectionGraph::Draw(UCanvas * Canvas,APlayerController *)
```

AST · строки 39–105

```
41 Объявляет — static constexpr double FrameSeconds = 1 / 60.0;
42 Объявляет — static constexpr int ViewX = 20;
43 Объявляет — static constexpr int ViewY = 20;
44 Объявляет — static constexpr int ViewWidth = 400;
45 Объявляет — static constexpr int ViewHeight = 400;
46 Объявляет — static constexpr int OneMinuteSeconds = 60;
47 Объявляет — static constexpr double WidthSeconds = OneMinuteSeconds * 0.5;
48 Объявляет — static constexpr double HeightSeconds = FrameSeconds * 10;
49 Объявляет — static constexpr double PixelsPerSecond = ViewWidth / WidthSeconds;
51 Объявляет — const double LastGCTime = GetLastGCTime();
52 Объявляет — const double CurTime = FPlatformTime::Seconds();
54 Если (LastGCTime != History.back().Time)
56   Вызывает History.push_back({LastGCTime, GetLastGCDuration()})
58 Цикл с условием — while (!History.empty() && CurTime - History.front().Time > WidthSeconds)
60   Вызывает History.erase(History.begin())
63 Объявляет — auto&& DrawLine = [Canvas](double X0, double Y0, double X1, double Y1, const FLinearColor& Color, double Thickness) { FCanvasLineItem Line{FVector2D{X0, Y0}, FVector2D{X1, Y1}}; Line.SetColor(Color); Line.LineThickness = Thickness; Canvas->DrawItem(Line); };
72 Объявляет — auto&& DrawString = [Canvas](const FString& Str, int X, int Y) { FCanvasTextItem Text{FVector2D(X, Y), FText::FromString(Str), GEngine->GetSmallFont(), FLinearColor::Yellow}; Text.EnableShadow(FLinearColor::Black); Text.bCentreX = true; Text.bCentreY = true; Canvas->DrawItem(Text); };
83 Объявляет — const FLinearColor Color = FLinearColor::White;
84 Вызывает DrawLine(ViewX, ViewY + ViewHeight, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
85 Вызывает DrawLine(ViewX, ViewY, ViewX, ViewY + ViewHeight, Color, 1)
86 Вызывает DrawLine(ViewX + ViewWidth, ViewY, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
87 Вызывает DrawString(TEXT("GC Mark Durations"), ViewX + ViewWidth * 0.5, ViewY + ViewHeight + 16)
90 Цикл — for (int I = History.size() - 1; I >= 0; --I)
92   Объявляет — const auto& Item = History[I];
93   Объявляет — const double X = ViewX + ViewWidth - PixelsPerSecond * (CurTime - Item.Time);
94   Объявляет — const double H = ViewHeight * (Item.Duration / HeightSeconds);
95   Объявляет — const FLinearColor Color = Item.Duration <= (SafeDurationThreshold * 0.001) ? FLinearColor::Green : FLinearColor::Red;
99   Объявляет — const int LineThickness = 3;
101   Вызывает DrawLine(X, ViewY + ViewHeight - 1, X, ViewY + ViewHeight - H, Color, LineThickness)
102   Вызывает DrawString( FString::Printf(TEXT("%dms"), int(Item.Duration * 1000)), X, ViewY + ViewHeight - H - 11)
```

<a id="sym-1324943"></a>

## UDebugGarbageCollectionGraph::Draw::__anon238959260102

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 65 · function

```
UDebugGarbageCollectionGraph::Draw::__anon238959260102(double X0, double Y0, double X1, double Y1, const FLinearColor& Color, double Thickness)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [Canvas]
66 Объявляет — FCanvasLineItem Line{FVector2D{X0, Y0}, FVector2D{X1, Y1}};
67 Вызывает Line.SetColor(Color)
68 Записывает в Line.LineThickness значение Thickness
69 Вызывает Canvas->DrawItem(Line)
```

<a id="sym-1324944"></a>

## UDebugGarbageCollectionGraph::Draw::__anon238959260202

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 74 · function

```
UDebugGarbageCollectionGraph::Draw::__anon238959260202(const FString& Str, int X, int Y)
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [Canvas]
75 Объявляет — FCanvasTextItem Text{FVector2D(X, Y), FText::FromString(Str), GEngine->GetSmallFont(), FLinearColor::Yellow};
76 Вызывает Text.EnableShadow(FLinearColor::Black)
77 Записывает в Text.bCentreX значение true
78 Записывает в Text.bCentreY значение true
79 Вызывает Canvas->DrawItem(Text)
```

<a id="sym-1324945"></a>

## ShowDebugGraph

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 109 · function

```
void ShowDebugGraph(FOutputDevice &)
```

AST · строки 109–118

```
111 Если (GDebugGraph)
113   Завершает вызов без значения
115 Записывает в GDebugGraph значение NewObject<UDebugGarbageCollectionGraph>()
116 Вызывает GDebugGraph->AddToRoot()
117 Вызывает GDebugGraph->StartDrawing()
```

<a id="sym-1324946"></a>

## HideDebugGraph

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.cpp, строка 120 · function

```
void HideDebugGraph(FOutputDevice &)
```

AST · строки 120–129

```
122 Если (!GDebugGraph)
124   Завершает вызов без значения
126 Вызывает GDebugGraph->StopDrawing()
127 Вызывает GDebugGraph->RemoveFromRoot()
128 Записывает в GDebugGraph значение nullptr
```

<a id="sym-1324947"></a>

## UDebugGarbageCollectionGraph::StartDrawing

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.h, строка 17 · prototype

```
void UDebugGarbageCollectionGraph::StartDrawing()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324940)

<a id="sym-1324948"></a>

## UDebugGarbageCollectionGraph::StopDrawing

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.h, строка 18 · prototype

```
void UDebugGarbageCollectionGraph::StopDrawing()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324941)

<a id="sym-1324949"></a>

## UDebugGarbageCollectionGraph::Draw

Source/Runtime/Engine/Private/DebugGarbageCollectionGraph.h, строка 23 · prototype

```
void UDebugGarbageCollectionGraph::Draw(UCanvas * Canvas,class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324942)

<a id="sym-1324950"></a>

## UE::DebugDrawHelper::GetScaleAdjustedScreenLocation

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 31 · function

```
FVector3f UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(const TNotNull<const UCanvas * > Canvas,const FVector WorldLocation)
```

Возвращает результат GetScaleAdjustedScreenLocation с аргументами Canvas->SceneView, *Canvas->Canvas, WorldLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает GetScaleAdjustedScreenLocation(Canvas->SceneView, *Canvas->Canvas, WorldLocation)
```

<a id="sym-1324951"></a>

## UE::DebugDrawHelper::GetScaleAdjustedScreenLocation

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 35 · function

```
FVector3f UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(const TNotNull<const FSceneView * > View,const FCanvas & Canvas,const FVector WorldLocation)
```

Границы Ctags · строки 35–47

```
37 Объявляет — const FVector3f ScreenLocation = LWC::NarrowWorldPositionChecked(View->Project(WorldLocation));
38 Объявляет — const float InvDPIScale = 1.f / Canvas.GetDPIScale();
39 Объявляет — const FIntRect& UnscaledViewRect = View->UnscaledViewRect;
40 Объявляет — const float HalfWidth = UnscaledViewRect.Width() * 0.5f;
41 Объявляет — const float HalfHeight = UnscaledViewRect.Height() * 0.5f;
42 Объявляет — const FIntRect HalfDelta = (View->UnconstrainedViewRect - UnscaledViewRect) / 2;
44 Возвращает {(HalfDelta.Width() + (1.0f + ScreenLocation.X) * HalfWidth) * InvDPIScale , (HalfDelta.Height() + (1.0f - ScreenLocation.Y) * HalfHeight) * InvDPIScale , ScreenLocation.Z}
```

<a id="sym-1324952"></a>

## FDebugRenderSceneProxy::FMesh::FMesh

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 50 · prototype

```
FDebugRenderSceneProxy::FMesh::FMesh()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1324953"></a>

## FDebugRenderSceneProxy::FMesh::~FMesh

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 51 · prototype

```
FDebugRenderSceneProxy::FMesh::~FMesh()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1324954"></a>

## FDebugRenderSceneProxy::FMesh::FMesh

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 53 · function

```
FDebugRenderSceneProxy::FMesh::FMesh(const FMesh & Other)
```

Границы Ctags · строки 53–59

```
58 Пустое тело функции.
```

<a id="sym-1324955"></a>

## FDebugRenderSceneProxy::FDebugRenderSceneProxy

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 62 · function

```
FDebugRenderSceneProxy::FDebugRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 62–70

```
63 Инициализирует — : FPrimitiveSceneProxy(InComponent) , ViewFlagIndex(uint32(FEngineShowFlags::FindIndexByName(TEXT("Game")))) , TextWithoutShadowDistance(1500) , ViewFlagName(TEXT("Game")) , DrawType(WireMesh) , DrawAlpha(100)
69 Пустое тело функции.
```

<a id="sym-1324956"></a>

## FDebugRenderSceneProxy::FDebugRenderSceneProxy

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 72 · prototype

```
FDebugRenderSceneProxy::FDebugRenderSceneProxy(const FDebugRenderSceneProxy &)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1324957"></a>

## FDebugRenderSceneProxy::~FDebugRenderSceneProxy

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 74 · prototype

```
FDebugRenderSceneProxy::~FDebugRenderSceneProxy()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1324958"></a>

## FDebugDrawDelegateHelper::RegisterDebugDrawDelegateInternal

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 76 · function

```
void FDebugDrawDelegateHelper::RegisterDebugDrawDelegateInternal()
```

AST · строки 76–86

```
80 Если (State == InitializedState)
82   Записывает в DebugTextDrawingDelegate значение FDebugDrawDelegate::CreateRaw(this, &FDebugDrawDelegateHelper::HandleDrawDebugLabels)
83   Записывает в DebugTextDrawingDelegateHandle значение UDebugDrawService::Register(*ViewFlagName, DebugTextDrawingDelegate)
84   Записывает в State значение RegisteredState
```

<a id="sym-1324959"></a>

## FDebugDrawDelegateHelper::InitDelegateHelper

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 88 · function

```
void FDebugDrawDelegateHelper::InitDelegateHelper(const FDebugRenderSceneProxy * InSceneProxy)
```

AST · строки 88–99

```
90 Вызывает check(IsInParallelGameThread() || IsInGameThread())
92 Вызывает Texts.Reset()
93 Вызывает Texts.Append(InSceneProxy->Texts)
94 Записывает в ViewFlagName значение InSceneProxy->ViewFlagName
95 Записывает в TextWithoutShadowDistance значение InSceneProxy->TextWithoutShadowDistance
96 Записывает в State значение (State == UndefinedState) ? InitializedState : State
97 Записывает в FarClippingDistance значение InSceneProxy->FarClippingDistance
98 Записывает в AssociatedWorld значение InSceneProxy->GetScene().GetWorld()
```

<a id="sym-1324960"></a>

## FDebugDrawDelegateHelper::RequestRegisterDebugDrawDelegate

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 101 · function

```
void FDebugDrawDelegateHelper::RequestRegisterDebugDrawDelegate(FRegisterComponentContext * Context)
```

AST · строки 101–109

```
103 Записывает в bDeferredRegister значение Context != nullptr
105 Если (!bDeferredRegister)
107   Вызывает RegisterDebugDrawDelegateInternal()
```

<a id="sym-1324961"></a>

## FDebugDrawDelegateHelper::ProcessDeferredRegister

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 111 · function

```
void FDebugDrawDelegateHelper::ProcessDeferredRegister()
```

AST · строки 111–118

```
113 Если (bDeferredRegister)
115   Вызывает RegisterDebugDrawDelegateInternal()
116   Записывает в bDeferredRegister значение false
```

<a id="sym-1324962"></a>

## FDebugDrawDelegateHelper::UnregisterDebugDrawDelegate

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 120 · function

```
void FDebugDrawDelegateHelper::UnregisterDebugDrawDelegate()
```

AST · строки 120–130

```
124 Если (State == RegisteredState)
126   Вызывает check(DebugTextDrawingDelegate.IsBound())
127   Вызывает UDebugDrawService::Unregister(DebugTextDrawingDelegateHandle)
128   Записывает в State значение InitializedState
```

<a id="sym-1324963"></a>

## FDebugDrawDelegateHelper::ReregisterDebugDrawDelegate

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 132 · function

```
void FDebugDrawDelegateHelper::ReregisterDebugDrawDelegate()
```

AST · строки 132–140

```
134 Вызывает ensureMsgf(State != UndefinedState, TEXT("DrawDelegate is in an invalid State: %i !"), State)
135 Если (State == RegisteredState)
137   Вызывает UnregisterDebugDrawDelegate()
138   Вызывает RegisterDebugDrawDelegateInternal()
```

<a id="sym-1324964"></a>

## FDebugRenderSceneProxy::GetAllocatedSize

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 142 · function

```
uint32 FDebugRenderSceneProxy::GetAllocatedSize(void) const
```

AST · строки 142–155

```
144 Возвращает FPrimitiveSceneProxy::GetAllocatedSize() + Cylinders.GetAllocatedSize() + Circles.GetAllocatedSize() + ArrowLines.GetAllocatedSize() + Stars.GetAllocatedSize() + DashedLines.GetAllocatedSize() + Lines.GetAllocatedSize() + Boxes.GetAllocatedSize() + Spheres.GetAllocatedSize() + Texts.GetAllocatedSize() + CoordinateSystems.GetAllocatedSize()
```

<a id="sym-1324965"></a>

## FDebugDrawDelegateHelper::HandleDrawDebugLabels

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 158 · function

```
void FDebugDrawDelegateHelper::HandleDrawDebugLabels(UCanvas * Canvas,APlayerController * PlayerController)
```

AST · строки 158–172

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDebugDrawDelegateHelper::OnDrawDebugLabels)
162 Вызывает check (Canvas)
165 Если (Canvas->Canvas != nullptr && AssociatedWorld != Canvas->Canvas->GetScene()->GetWorld())
168   Завершает вызов без значения
171 Вызывает DrawDebugLabels(Canvas, PlayerController)
```

<a id="sym-1324966"></a>

## FDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 174 · function

```
void FDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController *)
```

AST · строки 174–199

```
176 Объявляет — const FColor OldDrawColor = Canvas->DrawColor;
177 Объявляет — const FFontRenderInfo FontRenderInfo = Canvas->CreateFontRenderInfo(true, false);
178 Объявляет — const FFontRenderInfo FontRenderInfoWithShadow = Canvas->CreateFontRenderInfo(true, true);
180 Вызывает Canvas->SetDrawColor(FColor::White)
182 Объявляет — UFont* RenderFont = GEngine->GetSmallFont();
184 Объявляет — const FSceneView* View = Canvas->SceneView;
185 Объявляет — const bool bAllowFrustumCulling = CVarDebugRenderAllowFrustumCulling.GetValueOnGameThread();
186 Объявляет — const FConvexVolume AdjustedFrustum = FDebugRenderSceneProxy::AdjustViewFrustumForFarClipping(View, FarClippingDistance);
187 Цикл — for (auto It = Texts.CreateConstIterator(); It; ++It)
189   Если (!bAllowFrustumCulling || FDebugRenderSceneProxy::PointInFrustum(It->Location, AdjustedFrustum))
191     Объявляет — const FVector3f ScreenLoc = UE::DebugDrawHelper::GetScaleAdjustedScreenLocation(Canvas, It->Location);
192     Объявляет — const FFontRenderInfo& FontInfo = TextWithoutShadowDistance >= 0 ? (FDebugRenderSceneProxy::PointInRange(It->Location, View, TextWithoutShadowDistance) ? FontRenderInfoWithShadow : FontRenderInfo) : FontRenderInfo;
193     Вызывает Canvas->SetDrawColor(It->Color)
194     Вызывает Canvas->DrawText(RenderFont, It->Text, ScreenLoc.X, ScreenLoc.Y, 1, 1, FontInfo)
198 Вызывает Canvas->SetDrawColor(OldDrawColor)
```

<a id="sym-1324967"></a>

## FDebugRenderSceneProxy::GetTypeHash

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 201 · function

```
SIZE_T FDebugRenderSceneProxy::GetTypeHash() const
```

AST · строки 201–205

```
203 Объявляет — static size_t UniquePointer;
204 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1324968"></a>

## FDebugRenderSceneProxy::GetDynamicMeshElements

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 207 · function

```
void FDebugRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 207–222

```
209 Вызывает QUICK_SCOPE_CYCLE_COUNTER( STAT_DebugRenderSceneProxy_GetDynamicMeshElements )
211 Объявляет — FMaterialCache DefaultMaterialCache(Collector);
212 Объявляет — FMaterialCache SolidMeshMaterialCache(Collector, /**bUseLight*/ true, SolidMeshMaterial.Get());
214 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
216   Если (VisibilityMap & (1 << ViewIndex))
218     Объявляет — const FSceneView* View = Views[ViewIndex];
219     Вызывает GetDynamicMeshElementsForView(View, ViewIndex, ViewFamily, VisibilityMap, Collector, DefaultMaterialCache, SolidMeshMaterialCache)
```

<a id="sym-1324969"></a>

## FDebugRenderSceneProxy::GetDynamicMeshElementsForView

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 224 · function

```
void FDebugRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,const int32 ViewIndex,const FSceneViewFamily & ViewFamily,const uint32 VisibilityMap,FMeshElementCollector & Collector,FMaterialCache & DefaultMaterialCache,FMaterialCache & SolidMeshMaterialCache) const
```

AST · строки 224–391

```
226 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDebugRenderSceneProxy::GetDynamicMeshElementsForView)
228 Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
230 Объявляет — const bool bAllowFrustumCulling = CVarDebugRenderAllowFrustumCulling.GetValueOnRenderThread();
231 Объявляет — const FConvexVolume AdjustedFrustum = AdjustViewFrustumForFarClipping(View, FarClippingDistance);
231 Операция — ;
234 Объявляет — const int32 LinesNum = Lines.Num();
235 Вызывает PDI->AddReserveLines(SDPG_World, LinesNum, false, false)
236 Перебор — for (const FDebugLine& Line : Lines)
238   Если (!bAllowFrustumCulling || SegmentInFrustum(Line.Start, Line.End, AdjustedFrustum))
240     Вызывает Line.Draw(PDI)
245 Перебор — for (const FDashedLine& Dash : DashedLines)
247   Если (!bAllowFrustumCulling || SegmentInFrustum(Dash.Start, Dash.End, AdjustedFrustum))
249     Вызывает Dash.Draw(PDI)
254 Перебор — for (const FCircle& Circle : Circles)
257   Если (!bAllowFrustumCulling || SphereInFrustum(Circle.Center, Circle.Radius, AdjustedFrustum))
259     Вызывает Circle.Draw(PDI, (Circle.DrawTypeOverride != EDrawType::Invalid) ? Circle.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector)
264 Объявляет — const uint32 ArrowsNum = ArrowLines.Num();
265 Вызывает PDI->AddReserveLines(SDPG_World, 5 * ArrowsNum, false, false)
266 Перебор — for (const FArrowLine& ArrowLine : ArrowLines)
268   Если (!bAllowFrustumCulling || SegmentInFrustum(ArrowLine.Start, ArrowLine.End, AdjustedFrustum))
270     Вызывает ArrowLine.Draw(PDI)
275 Перебор — for (const FWireStar& Star : Stars)
277   Если (!bAllowFrustumCulling || SphereInFrustum(Star.Position, Star.Size, AdjustedFrustum))
279     Вызывает Star.Draw(PDI)
284 Перебор — for (const FWireCylinder& Cylinder : Cylinders)
287   Объявляет — double BoundingSphereRadius = FMath::Sqrt(FMath::Square(Cylinder.HalfHeight) + 2.0 * FMath::Square(Cylinder.Radius));
288   Если (!bAllowFrustumCulling || SphereInFrustum(Cylinder.Base, BoundingSphereRadius, AdjustedFrustum))
290     Вызывает Cylinder.Draw(PDI, (Cylinder.DrawTypeOverride != EDrawType::Invalid) ? Cylinder.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector)
295 Перебор — for (const FDebugBox& Box : Boxes)
297   Объявляет — FVector Center, Extents;
298   Объявляет — FBox WorldBox = Box.Box.TransformBy(Box.Transform);
299   Вызывает WorldBox.GetCenterAndExtents(Center, Extents)
300   Если (!bAllowFrustumCulling || BoxInFrustum(Center, Extents, AdjustedFrustum))
302     Вызывает Box.Draw(PDI, (Box.DrawTypeOverride != EDrawType::Invalid) ? Box.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector)
307 Перебор — for (const FCone& Cone : Cones)
310   Объявляет — double Angle = FMath::Max(Cone.Angle1, Cone.Angle2) * UE_PI / 180.0;
311   Объявляет — double CosAngle = FMath::Cos(Angle);
312   Объявляет — FVector SegmentStart = Cone.ConeToWorld.TransformPosition(FVector::ZeroVector);
313   Объявляет — FVector SegmentEnd = Cone.ConeToWorld.TransformPosition(FVector::XAxisVector);
314   Объявляет — FVector Forward = (SegmentEnd - SegmentStart);
315   Объявляет — double ConeLength = Forward.Size();
317   Объявляет — FVector SphereCenter;
318   Объявляет — double Radius;
319   Если (Angle > UE_PI / 4.0)
321     Записывает в SphereCenter значение SegmentStart + CosAngle * Forward
322     Записывает в Radius значение FMath::Sin(Angle) * ConeLength
324   Иначе
326     Записывает в SphereCenter значение SegmentStart + Forward / (2.0 * CosAngle)
327     Записывает в Radius значение ConeLength / (2.0 * CosAngle)
330   Если (!bAllowFrustumCulling || SphereInFrustum(SphereCenter, Radius, AdjustedFrustum))
332     Объявляет — TArray<FVector> Verts;
333     Вызывает Cone.Draw(PDI, (Cone.DrawTypeOverride != EDrawType::Invalid) ? Cone.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector, &Verts)
338 Перебор — for (const FSphere& Sphere : Spheres)
340   Если (!bAllowFrustumCulling || SphereInFrustum(Sphere.Location, Sphere.Radius, AdjustedFrustum))
342     Вызывает Sphere.Draw(PDI, (Sphere.DrawTypeOverride != EDrawType::Invalid) ? Sphere.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector)
347 Перебор — for (const FCapsule& Capsule : Capsules)
350   Объявляет — const FVector Origin = Capsule.Base;
351   Объявляет — const double HalfAxis = FMath::Max<double>(Capsule.HalfHeight - Capsule.Radius, 1.0);
352   Объявляет — const FVector BottomEnd = Capsule.Base;
353   Объявляет — const double TotalHalfLength = (HalfAxis + Capsule.Radius);
354   Объявляет — const FVector TopEnd = Capsule.Base + 2.0 * TotalHalfLength * Capsule.Z;
355   Объявляет — const FVector SphereCenter = (TopEnd + BottomEnd) / 2.0;
357   Если (!bAllowFrustumCulling || SphereInFrustum(SphereCenter, TotalHalfLength, AdjustedFrustum))
359     Вызывает Capsule.Draw(PDI, (Capsule.DrawTypeOverride != EDrawType::Invalid) ? Capsule.DrawTypeOverride : DrawType, DrawAlpha, DefaultMaterialCache, ViewIndex, Collector)
364 Перебор — for (const FMesh& Mesh : Meshes)
366   Если (!bAllowFrustumCulling || Mesh.Box.IsValid)
368     Объявляет — FVector Center, Extents;
369     Вызывает Mesh.Box.GetCenterAndExtents(Center, Extents)
370     Если (!BoxInFrustum(Center, Extents, AdjustedFrustum))
372       Переходит к следующей итерации — continue;
375   Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
376   Вызывает MeshBuilder.AddVertices(Mesh.Vertices)
377   Вызывает MeshBuilder.AddTriangles(Mesh.Indices)
379   Объявляет — FMaterialCache& MeshMaterialCache = Mesh.Color.A == 255 ? SolidMeshMaterialCache : DefaultMaterialCache;
380   Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MeshMaterialCache[Mesh.Color], SDPG_World, false, false, ViewIndex, Collector)
384 Перебор — for (const FCoordinateSystem CoordinateSystem : CoordinateSystems)
386   Если (!bAllowFrustumCulling || SphereInFrustum(CoordinateSystem.AxisLoc, CoordinateSystem.Scale, AdjustedFrustum))
388     Вызывает CoordinateSystem.Draw(PDI)
```

<a id="sym-1324970"></a>

## FDebugRenderSceneProxy::AdjustViewFrustumForFarClipping

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 393 · function

```
FConvexVolume FDebugRenderSceneProxy::AdjustViewFrustumForFarClipping(const FSceneView * InView,double InFarClippingDistance)
```

AST · строки 393–415

```
395 Если (InView == nullptr)
397   Возвращает FConvexVolume()
400 Объявляет — FConvexVolume AdjustedFrustum = InView->ViewFrustum;
401 Объявляет — double FinalFarClippingDistance = InFarClippingDistance;
402 Если (const double OverrideFarClippingPlane = CVarDebugRenderOverrideFarClippingPlane.GetValueOnAnyThread(); OverrideFarClippingPlane > 0.0f)
404   Записывает в FinalFarClippingDistance значение OverrideFarClippingPlane
407 Если (FinalFarClippingDistance > 0.0f)
409   Объявляет — const FPlane FarPlane(InView->ViewMatrices.GetViewOrigin() + InView->GetViewDirection() * FinalFarClippingDistance, InView->GetViewDirection());
411   Вызывает GetViewFrustumBounds(AdjustedFrustum, InView->ViewMatrices.GetWorldToClip(), FarPlane, true, false)
414 Возвращает AdjustedFrustum
```

<a id="sym-1324971"></a>

## FDebugRenderSceneProxy::DrawLineArrow

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 425 · function

```
void FDebugRenderSceneProxy::DrawLineArrow(FPrimitiveDrawInterface * PDI,const FVector & Start,const FVector & End,const FColor & Color,float Mag) const
```

AST · строки 425–429

```
427 Объявляет — const FArrowLine ArrowLine(Start, End, Color, Mag);
428 Вызывает ArrowLine.Draw(PDI)
```

<a id="sym-1324972"></a>

## FDebugRenderSceneProxy::FMaterialCache::FMaterialCache

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 431 · function

```
FDebugRenderSceneProxy::FMaterialCache::FMaterialCache(FMeshElementCollector & InCollector,bool bUseLight,UMaterial * InMaterial)
```

Границы Ctags · строки 431–436

```
435 Пустое тело функции.
```

<a id="sym-1324973"></a>

## FDebugRenderSceneProxy::FMaterialCache::operator []

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 438 · function

```
FMaterialRenderProxy * FDebugRenderSceneProxy::FMaterialCache::operator [](FLinearColor Color)
```

Границы Ctags · строки 438–465

```
440 Объявляет — FMaterialRenderProxy* MeshColor = nullptr;
441 Объявляет — const uint32 HashKey = GetTypeHashHelper(Color);
442 Если (MeshColorInstances.Contains(HashKey))
444   Записывает в MeshColor значение *MeshColorInstances.Find(HashKey)
446 Иначе
448   Если (bUseFakeLight && SolidMeshMaterial.IsValid())
450     Записывает в MeshColor значение &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>( SolidMeshMaterial->GetRenderProxy(), Color, "GizmoColor" )
456   Иначе
458     Записывает в MeshColor значение &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>(GEngine->DebugMeshMaterial->GetRenderProxy(), Color)
461   Вызывает MeshColorInstances.Add(HashKey, MeshColor)
464 Возвращает MeshColor
```

<a id="sym-1324974"></a>

## FDebugRenderSceneProxy::FDebugLine::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 467 · function

```
void FDebugRenderSceneProxy::FDebugLine::Draw(FPrimitiveDrawInterface * PDI) const
```

Передаёт управление PDI->DrawLine с аргументами Start, End, Color, PriorityGroup, Thickness, 0, Thickness > 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 467–470

```
469 Вызывает PDI->DrawLine(Start, End, Color, PriorityGroup, Thickness, 0, Thickness > 0)
```

<a id="sym-1324975"></a>

## FDebugRenderSceneProxy::FWireStar::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 472 · function

```
void FDebugRenderSceneProxy::FWireStar::Draw(FPrimitiveDrawInterface * PDI) const
```

Передаёт управление DrawWireStar с аргументами PDI, Position, Size, Color, SDPG_World. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 472–475

```
474 Вызывает DrawWireStar(PDI, Position, Size, Color, SDPG_World)
```

<a id="sym-1324976"></a>

## FDebugRenderSceneProxy::FArrowLine::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 477 · function

```
void FDebugRenderSceneProxy::FArrowLine::Draw(FPrimitiveDrawInterface * PDI) const
```

Границы Ctags · строки 477–487

```
480 Объявляет — FVector Dir = End - Start;
481 Объявляет — const float DirMag = Dir.Size();
482 Обновляет Dir операцией /= с DirMag
483 Объявляет — FVector YAxis, ZAxis;
484 Вызывает Dir.FindBestAxisVectors(YAxis, ZAxis)
485 Объявляет — FMatrix ArrowTM(Dir, YAxis, ZAxis, Start);
486 Вызывает DrawDirectionalArrow(PDI, ArrowTM, Color, DirMag, Mag, SDPG_World)
```

<a id="sym-1324977"></a>

## FDebugRenderSceneProxy::FArrowLine::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 490 · function

```
void FDebugRenderSceneProxy::FArrowLine::Draw(FPrimitiveDrawInterface * PDI,const float InMag) const
```

Границы Ctags · строки 490–500

```
493 Объявляет — FVector Dir = End - Start;
494 Объявляет — const float DirMag = Dir.Size();
495 Обновляет Dir операцией /= с DirMag
496 Объявляет — FVector YAxis, ZAxis;
497 Вызывает Dir.FindBestAxisVectors(YAxis,ZAxis)
498 Объявляет — FMatrix ArrowTM(Dir,YAxis,ZAxis,Start);
499 Вызывает DrawDirectionalArrow(PDI,ArrowTM,Color,DirMag,Mag,SDPG_World)
```

<a id="sym-1324978"></a>

## FDebugRenderSceneProxy::FDashedLine::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 502 · function

```
void FDebugRenderSceneProxy::FDashedLine::Draw(FPrimitiveDrawInterface * PDI) const
```

Передаёт управление DrawDashedLine с аргументами PDI, Start, End, Color, DashSize, SDPG_World. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 502–505

```
504 Вызывает DrawDashedLine(PDI, Start, End, Color, DashSize, SDPG_World)
```

<a id="sym-1324979"></a>

## FDebugRenderSceneProxy::FDebugBox::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 507 · function

```
void FDebugRenderSceneProxy::FDebugBox::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

Границы Ctags · строки 507–517

```
509 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
511   Вызывает DrawWireBox(PDI, Transform.ToMatrixWithScale(), Box, Color, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : Thickness, 0, true)
513 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
515   Вызывает GetBoxMesh(FTransform(Box.GetCenter()).ToMatrixNoScale() * Transform.ToMatrixWithScale(), Box.GetExtent(), MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, ViewIndex, Collector)
```

<a id="sym-1324980"></a>

## FDebugRenderSceneProxy::FCircle::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 519 · function

```
void FDebugRenderSceneProxy::FCircle::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

Границы Ctags · строки 519–532

```
521 Объявляет — FVector XAxis, YAxis;
522 Вызывает Axis.FindBestAxisVectors(XAxis, YAxis)
523 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
525   Вызывает DrawCircle(PDI, Center, XAxis, YAxis, Color, Radius, (InDrawType == SolidAndWireMeshes) ? 9 : 12, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : Thickness, 0, true)
528 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
530   Вызывает GetDiscMesh(Center, XAxis, YAxis, Radius, (InDrawType == SolidAndWireMeshes) ? 9 : 12, MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, ViewIndex, Collector)
```

<a id="sym-1324981"></a>

## FDebugRenderSceneProxy::FWireCylinder::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 534 · function

```
void FDebugRenderSceneProxy::FWireCylinder::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

Границы Ctags · строки 534–547

```
536 Объявляет — FVector XAxis, YAxis;
537 Вызывает Direction.FindBestAxisVectors(XAxis, YAxis)
538 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
540   Вызывает DrawWireCylinder(PDI, Base, XAxis, YAxis, Direction, Color, Radius, HalfHeight, (InDrawType == SolidAndWireMeshes) ? 9 : 16, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : 0, 0, true)
543 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
545   Вызывает GetCylinderMesh(Base, XAxis, YAxis, Direction, Radius, HalfHeight, (InDrawType == SolidAndWireMeshes) ? 9 : 16, MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, ViewIndex, Collector)
```

<a id="sym-1324982"></a>

## FDebugRenderSceneProxy::FCone::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 549 · function

```
void FDebugRenderSceneProxy::FCone::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector,TArray<FVector> * VertsCache) const
```

Границы Ctags · строки 549–561

```
551 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
553   Объявляет — TArray<FVector> LocalVertsCache;
554   Объявляет — TArray<FVector>& Verts = VertsCache != nullptr ? *VertsCache : LocalVertsCache;
555   Вызывает DrawWireCone(PDI, Verts, ConeToWorld, 1, Angle2, (InDrawType == SolidAndWireMeshes) ? 9 : 16, Color, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : 0, 0, true)
557 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
559   Вызывает GetConeMesh(ConeToWorld, Angle1, Angle2, (InDrawType == SolidAndWireMeshes) ? 9 : 16, MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, ViewIndex, Collector)
```

<a id="sym-1324983"></a>

## FDebugRenderSceneProxy::FSphere::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 564 · function

```
void FDebugRenderSceneProxy::FSphere::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

Границы Ctags · строки 564–574

```
566 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
568   Вызывает DrawWireSphere(PDI, Location, Color.WithAlpha(255), Radius, 20, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : 0, 0, true)
570 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
572   Вызывает GetSphereMesh(Location, FVector(Radius), 20, 7, MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, false, ViewIndex, Collector)
```

<a id="sym-1324984"></a>

## FDebugRenderSceneProxy::FCapsule::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 576 · function

```
void FDebugRenderSceneProxy::FCapsule::Draw(FPrimitiveDrawInterface * PDI,EDrawType InDrawType,uint32 InDrawAlpha,FMaterialCache & MaterialCache,int32 ViewIndex,FMeshElementCollector & Collector) const
```

Границы Ctags · строки 576–591

```
578 Если (InDrawType == SolidAndWireMeshes || InDrawType == WireMesh)
580   Объявляет — const float HalfAxis = FMath::Max<float>(HalfHeight - Radius, 1.f);
581   Объявляет — const FVector BottomEnd = Base + Radius * Z;
582   Объявляет — const FVector TopEnd = BottomEnd + (2 * HalfAxis) * Z;
583   Объявляет — const float CylinderHalfHeight = (TopEnd - BottomEnd).Size() * 0.5;
584   Объявляет — const FVector CylinderLocation = BottomEnd + CylinderHalfHeight * Z;
585   Вызывает DrawWireCapsule(PDI, CylinderLocation, X, Y, Z, Color, Radius, HalfHeight, (InDrawType == SolidAndWireMeshes) ? 9 : 16, SDPG_World, InDrawType == SolidAndWireMeshes ? 2 : 0, 0, true)
587 Если (InDrawType == SolidAndWireMeshes || InDrawType == SolidMesh)
589   Вызывает GetCapsuleMesh(Base, X, Y, Z, Color, Radius, HalfHeight, (InDrawType == SolidAndWireMeshes) ? 9 : 16, MaterialCache[Color.WithAlpha(InDrawAlpha * Color.A)], SDPG_World, false, ViewIndex, Collector)
```

<a id="sym-1324985"></a>

## FDebugRenderSceneProxy::FCoordinateSystem::Draw

Source/Runtime/Engine/Private/DebugRenderSceneProxy.cpp, строка 593 · function

```
void FDebugRenderSceneProxy::FCoordinateSystem::Draw(FPrimitiveDrawInterface * PDI) const
```

Передаёт управление DrawCoordinateSystem с аргументами PDI, AxisLoc, AxisRot, Scale, SDPG_World, Thickness. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 593–596

```
595 Вызывает DrawCoordinateSystem(PDI, AxisLoc, AxisRot, Scale, SDPG_World, Thickness)
```

<a id="sym-1324986"></a>

## DebugViewShaderModeToString

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 26 · function

```
const TCHAR * DebugViewShaderModeToString(EDebugViewShaderMode InShaderMode)
```

AST · строки 26–63

```
28 Выбор ветви — switch (InShaderMode)
30   Ветка DVSM_None
31     Возвращает TEXT("DVSM_None")
32   Ветка DVSM_ShaderComplexity
33     Возвращает TEXT("DVSM_ShaderComplexity")
34   Ветка DVSM_ShaderComplexityContainedQuadOverhead
35     Возвращает TEXT("DVSM_ShaderComplexityContainedQuadOverhead")
36   Ветка DVSM_ShaderComplexityBleedingQuadOverhead
37     Возвращает TEXT("DVSM_ShaderComplexityBleedingQuadOverhead")
38   Ветка DVSM_QuadComplexity
39     Возвращает TEXT("DVSM_QuadComplexity")
40   Ветка DVSM_PrimitiveDistanceAccuracy
41     Возвращает TEXT("DVSM_PrimitiveDistanceAccuracy")
42   Ветка DVSM_MeshUVDensityAccuracy
43     Возвращает TEXT("DVSM_MeshUVDensityAccuracy")
44   Ветка DVSM_MaterialTextureScaleAccuracy
45     Возвращает TEXT("DVSM_MaterialTextureScaleAccuracy")
46   Ветка DVSM_OutputMaterialTextureScales
47     Возвращает TEXT("DVSM_OutputMaterialTextureScales")
48   Ветка DVSM_RequiredTextureResolution
49     Возвращает TEXT("DVSM_RequiredTextureResolution")
50   Ветка DVSM_LODColoration
51     Возвращает TEXT("DVSM_LODColoration")
52   Ветка DVSM_VisualizeGPUSkinCache
53     Возвращает TEXT("DVSM_VisualizeGPUSkinCache")
54   Ветка DVSM_LWCComplexity
55     Возвращает TEXT("DVSM_LWCComplexity")
56   Ветка DVSM_ShadowCasters
57     Возвращает TEXT("DVSM_ShadowCasters")
58   Ветка DVSM_StreamingDeficit
59     Возвращает TEXT("DVSM_StreamingDeficit")
60   Ветка default
61     Возвращает TEXT("DVSM_None")
```

<a id="sym-1324987"></a>

## IsDebugViewShaderModeODSCOnly

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 67 · function

```
bool IsDebugViewShaderModeODSCOnly()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–73

```
72 Возвращает false
```

<a id="sym-1324988"></a>

## SupportDebugViewModes

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 76 · function

```
bool SupportDebugViewModes()
```

AST · строки 76–83

```
81 Объявляет — static const bool bForceDisableDebugViewModes = FParse::Param(FCommandLine::Get(), TEXT("forceDisableDebugViewModes"));
82 Возвращает !bForceDisableDebugViewModes
```

<a id="sym-1324989"></a>

## ForceEnableDebugViewSupport

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 87 · function

```
bool ForceEnableDebugViewSupport(EShaderPlatform Platform)
```

AST · строки 87–91

```
89 Объявляет — static FShaderPlatformCachedIniValue<int32> CVar(TEXT("r.ForceDebugViewModes"));
90 Возвращает CVar.Get(Platform) == 1
```

<a id="sym-1324990"></a>

## ForceDisableDebugViewSupport

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 94 · function

```
bool ForceDisableDebugViewSupport(EShaderPlatform Platform)
```

AST · строки 94–101

```
99 Объявляет — static const bool bForceDisableDebugViewModes = FParse::Param(FCommandLine::Get(), TEXT("forceDisableDebugViewModes"));
100 Возвращает bForceDisableDebugViewModes
```

<a id="sym-1324991"></a>

## SupportDebugViewShaderMode

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 103 · function

```
bool SupportDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform)
```

AST · строки 103–149

```
105 Если (ForceDisableDebugViewSupport(Platform))
107   Возвращает false
111 Объявляет — const bool bSupportQuadComplexityModes = !FDataDrivenShaderPlatformInfo::GetIsLanguageSony(Platform) && (!FDataDrivenShaderPlatformInfo::GetIsLanguageMetal(Platform) || IsMetalSM6Platform(Platform));
115 Выбор ветви — switch (ShaderMode)
117   Ветка DVSM_LODColoration
118   Ветка DVSM_VisualizeGPUSkinCache
119   Ветка DVSM_StreamingDeficit
120     Возвращает true
122   Ветка DVSM_ShadowCasters
123     Возвращает DoesPlatformSupportVirtualShadowMaps(Platform)
125   Ветка DVSM_QuadComplexity
126     Возвращает bSupportQuadComplexityModes
128   Ветка препроцессора — #if WITH_EDITORONLY_DATA
130     Ветка DVSM_ShaderComplexity
131     Ветка DVSM_LWCComplexity
132       Возвращает true
133     Ветка DVSM_ShaderComplexityContainedQuadOverhead
134     Ветка DVSM_ShaderComplexityBleedingQuadOverhead
135       Возвращает bSupportQuadComplexityModes
138     Ветка DVSM_PrimitiveDistanceAccuracy
139     Ветка DVSM_MeshUVDensityAccuracy
140     Ветка DVSM_MaterialTextureScaleAccuracy
141     Ветка DVSM_RequiredTextureResolution
142     Ветка DVSM_OutputMaterialTextureScales
143       Возвращает !IsMobilePlatform(Platform)
146   Ветка default
147     Возвращает false
```

<a id="sym-1324992"></a>

## AllowDebugViewShaderMode

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 151 · function

```
bool AllowDebugViewShaderMode(EDebugViewShaderMode ShaderMode,EShaderPlatform Platform,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 151–177

```
154 Если (!SupportDebugViewShaderMode(ShaderMode, Platform))
156   Возвращает false
159 Если (ForceEnableDebugViewSupport(Platform))
161   Возвращает true
164 Ветка препроцессора — #if WITH_EDITORONLY_DATA
165   Объявляет — bool bRequireODSCShaders = IsDebugViewShaderModeODSCOnly();
166   Ветка препроцессора — #else
167     Объявляет — bool bRequireODSCShaders = true;
171 Если (bRequireODSCShaders && !ShouldCompileODSCOnlyShaders())
173   Возвращает false
176 Возвращает true
```

<a id="sym-1324993"></a>

## GetNumActorsInWorld

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 182 · function

```
int32 GetNumActorsInWorld(UWorld * InWorld)
```

AST · строки 182–196

```
184 Объявляет — int32 ActorCount = 0;
185 Цикл — for (int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels(); LevelIndex++)
187   Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
188   Если (!Level)
190     Переходит к следующей итерации — continue;
193   Обновляет ActorCount операцией += с Level->Actors.Num()
195 Возвращает ActorCount
```

<a id="sym-1324994"></a>

## WaitForShaderCompilation

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 198 · function

```
bool WaitForShaderCompilation(const FText & Message,FSlowTask * ProgressTask)
```

AST · строки 198–246

```
200 Вызывает FlushRenderingCommands()
202 Объявляет — const int32 NumShadersToBeCompiled = GShaderCompilingManager->GetNumRemainingJobs();
203 Объявляет — int32 RemainingShaders = NumShadersToBeCompiled;
204 Если (NumShadersToBeCompiled > 0)
206   Объявляет — FScopedSlowTask SlowTask(1.f, Message);
208   Цикл с условием — while (RemainingShaders > 0)
210     Вызывает FPlatformProcess::Sleep(0.01f)
211     Вызывает GShaderCompilingManager->ProcessAsyncResults(false, true)
213     Объявляет — const int32 RemainingShadersThisFrame = GShaderCompilingManager->GetNumRemainingJobs();
214     Если (RemainingShadersThisFrame > 0)
216       Объявляет — const int32 NumberOfShadersCompiledThisFrame = RemainingShaders - RemainingShadersThisFrame;
218       Объявляет — const float FrameProgress = (float)NumberOfShadersCompiledThisFrame / (float)NumShadersToBeCompiled;
219       Если (ProgressTask)
221         Вызывает ProgressTask->EnterProgressFrame(FrameProgress)
222         Вызывает SlowTask.EnterProgressFrame(FrameProgress)
223         Если (GWarn->ReceivedUserCancel())
225           Возвращает false
229     Записывает в RemainingShaders значение RemainingShadersThisFrame
232 Иначе
232   Если (ProgressTask)
234     Вызывает ProgressTask->EnterProgressFrame()
235     Если (GWarn->ReceivedUserCancel())
237       Возвращает false
242 Вызывает GShaderCompilingManager->FinishAllCompilation()
243 Вызывает FlushRenderingCommands()
245 Возвращает true
```

<a id="sym-1324995"></a>

## GetUsedMaterialsInWorld

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 252 · function

```
bool GetUsedMaterialsInWorld(UWorld * InWorld,OUT TSet<UMaterialInterface * > & OutMaterials,FSlowTask * ProgressTask)
```

AST · строки 252–327

```
254 Ветка препроцессора — #if WITH_EDITORONLY_DATA
255   Если (!InWorld)
257     Возвращает false
260   Объявляет — const int32 NumActorsInWorld = GetNumActorsInWorld(InWorld);
261   Если (!NumActorsInWorld)
263     Если (ProgressTask)
265       Вызывает ProgressTask->EnterProgressFrame()
267     Возвращает true
270   Объявляет — const float OneOverNumActorsInWorld = 1.f / (float)NumActorsInWorld;
272   Объявляет — FScopedSlowTask SlowTask(1.f, (LOCTEXT("TextureStreamingBuild_GetTextureStreamingBuildMaterials", "Getting materials to rebuild")));
274   Цикл — for (int32 LevelIndex = 0; LevelIndex < InWorld->GetNumLevels(); LevelIndex++)
276     Объявляет — ULevel* Level = InWorld->GetLevel(LevelIndex);
277     Если (!Level)
279       Переходит к следующей итерации — continue;
282     Перебор — for (AActor* Actor : Level->Actors)
284       Если (ProgressTask)
286         Вызывает ProgressTask->EnterProgressFrame(OneOverNumActorsInWorld)
287         Вызывает SlowTask.EnterProgressFrame(OneOverNumActorsInWorld)
288         Если (GWarn->ReceivedUserCancel())
290           Возвращает false
295       Если (!Actor || FActorEditorUtils::IsABuilderBrush(Actor))
297         Переходит к следующей итерации — continue;
300       Объявляет — TInlineComponentArray<UPrimitiveComponent*> Primitives;
301       Вызывает Actor->GetComponents(Primitives)
303       Перебор — for (UPrimitiveComponent* Primitive : Primitives)
305         Если (!Primitive)
307           Переходит к следующей итерации — continue;
310         Объявляет — TArray<UMaterialInterface*> Materials;
311         Вызывает Primitive->GetUsedMaterials(Materials)
313         Перебор — for (UMaterialInterface* Material : Materials)
315           Если (Material)
317             Вызывает OutMaterials.Add(Material)
323   Возвращает OutMaterials.Num() != 0
324   Ветка препроцессора — #else
325     Возвращает false
```

<a id="sym-1324996"></a>

## CompileDebugViewModeShaders

Source/Runtime/Engine/Private/DebugViewModeHelpers.cpp, строка 337 · function

```
bool CompileDebugViewModeShaders(EDebugViewShaderMode ShaderMode,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel,TSet<UMaterialInterface * > & Materials,FSlowTask * ProgressTask)
```

AST · строки 337–425

```
339 Ветка препроцессора — #if WITH_EDITORONLY_DATA
340   Если (!GShaderCompilingManager || !Materials.Num())
342     Возвращает false
345   Объявляет — const FDebugViewModeInterface* DebugViewModeInterface = FDebugViewModeInterface::GetInterface(ShaderMode);
346   Если (!DebugViewModeInterface)
348     Возвращает false
351   Объявляет — const FVertexFactoryType* LocalVertexFactory = FindVertexFactoryType(TEXT("FLocalVertexFactory"));
352   Если (!LocalVertexFactory)
354     Возвращает false
357   Объявляет — EShaderPlatform Platform = GetFeatureLevelShaderPlatform(FeatureLevel);
359   Объявляет — FMaterialShaderTypes ShaderTypes;
360   Вызывает DebugViewModeInterface->AddShaderTypes(FeatureLevel, LocalVertexFactory, ShaderTypes)
362   Объявляет — TArray<FMaterial*> PendingMaterials;
363   Вызывает PendingMaterials.Reserve(Materials.Num())
365   Цикл — for (TSet<UMaterialInterface*>::TIterator It(Materials); It; ++It)
367     Объявляет — UMaterialInterface* MaterialInterface = *It;
368     Вызывает check(MaterialInterface)
370     Объявляет — FMaterial* Material = MaterialInterface->GetMaterialResource(Platform, QualityLevel);
371     Если (!Material)
373       Переходит к следующей итерации — continue;
377     Если (Material->GetMaterialDomain() != MD_Surface || Material->IsUsedWithLandscape())
379       Вызывает It.RemoveCurrent()
380       Переходит к следующей итерации — continue;
384     Если (Material->GetGameThreadShaderMap() && Material->ShouldCacheShaders(ShaderTypes, LocalVertexFactory) && !Material->HasShaders(ShaderTypes, LocalVertexFactory))
388       Вызывает Material->CacheShaders(EMaterialShaderPrecompileMode::Default)
389       Вызывает PendingMaterials.Push(Material)
393   Объявляет — bool bAllMaterialsCompiledSuccessfully = true;
394   Цикл с условием — while (PendingMaterials.Num() > 0)
396     Объявляет — FMaterial* Material = PendingMaterials.Last();
399     Если (Material->IsCompilationFinished())
401       Обновляет bAllMaterialsCompiledSuccessfully операцией &= с Material->HasShaders(ShaderTypes, LocalVertexFactory)
402       Вызывает PendingMaterials.Pop()
403       Переходит к следующей итерации — continue;
407     Вызывает ProgressTask->TickProgress()
408     Если (GWarn->ReceivedUserCancel())
410       Записывает в bAllMaterialsCompiledSuccessfully значение false
411       Выходит из ближайшего цикла или switch — break;
415     Вызывает FPlatformProcess::Sleep(0.1f)
416     Вызывает GShaderCompilingManager->ProcessAsyncResults(false, false)
419   Возвращает bAllMaterialsCompiledSuccessfully
421   Ветка препроцессора — #else
422     Возвращает false
```

<a id="sym-1324997"></a>

## FDebugViewModeInterface::SetDrawRenderState

Source/Runtime/Engine/Private/DebugViewModeInterface.cpp, строка 16 · function

```
void FDebugViewModeInterface::SetDrawRenderState(EDebugViewShaderMode DebugViewMode,EBlendMode InBlendMode,FRenderState & DrawRenderState,bool bHasDepthPrepassForMaskedMaterial,bool bDitheredLODTransition) const
```

AST · строки 16–101

```
19 Объявляет — FBlendStateRHIRef DefaultOpaqueBlendState = TStaticBlendState< /* RT0ColorWriteMask */ CW_RGBA, /* RT0ColorBlendOp */ BO_Add, /* RT0ColorSrcBlend */ BF_One, /* RT0ColorDestBlend */ BF_Zero, /* RT0AlphaBlendOp */ BO_Add, /* RT0AlphaSrcBlend */ BF_One, /* RT0AlphaDestBlend */ BF_Zero, /* RT1ColorWriteMask */ CW_NONE >::GetRHI();
31 Если (IsTranslucentBlendMode(InBlendMode))
34   Записывает в DrawRenderState.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha, CW_NONE>::GetRHI()
35   Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
37 Иначе
39   Записывает в DrawRenderState.BlendState значение DefaultOpaqueBlendState
42   Если (IsMaskedBlendMode(InBlendMode) && bHasDepthPrepassForMaskedMaterial)
44     Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_Equal>::GetRHI()
46   Иначе
48     Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<>::GetRHI()
53 Если (DebugViewMode == DVSM_QuadComplexity || DebugViewMode == DVSM_ShaderComplexityBleedingQuadOverhead || DebugViewMode == DVSM_ShaderComplexityContainedQuadOverhead || DebugViewMode == DVSM_ShaderComplexity)
58   Если (IsOpaqueBlendMode(InBlendMode))
60     Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<true, CF_DepthNearOrEqual>::GetRHI()
62   Иначе
62     Если (IsMaskedBlendMode(InBlendMode))
64       Если (bHasDepthPrepassForMaskedMaterial)
66         Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_Equal>::GetRHI()
68       Иначе
70         Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
73     Иначе
75       Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
78   Записывает в DrawRenderState.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_One, BO_Add, BF_Zero, BF_One, CW_NONE>::GetRHI()
80 Иначе
80   Если (DebugViewMode == DVSM_OutputMaterialTextureScales)
82     Записывает в DrawRenderState.BlendState значение TStaticBlendState<>::GetRHI()
83     Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
85   Иначе
85     Если (DebugViewMode == DVSM_ShadowCasters)
88       Если (IsTranslucentBlendMode(InBlendMode))
90         Записывает в DrawRenderState.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_SourceAlpha, BF_InverseSourceAlpha, BO_Add, BF_Zero, BF_InverseSourceAlpha, CW_RED>::GetRHI()
92       Иначе
94         Записывает в DrawRenderState.BlendState значение TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_Zero, BO_Add, BF_One, BF_Zero, CW_RED>::GetRHI()
97     Иначе
97       Если (DebugViewMode == DVSM_LODColoration && bDitheredLODTransition)
99         Записывает в DrawRenderState.DepthStencilState значение TStaticDepthStencilState<false, CF_Equal>::GetRHI()
```

<a id="sym-1324998"></a>

## FDebugViewModeInterface::SetInterface

Source/Runtime/Engine/Private/DebugViewModeInterface.cpp, строка 103 · function

```
void FDebugViewModeInterface::SetInterface(FDebugViewModeInterface * Interface)
```

AST · строки 103–107

```
105 Вызывает ensure(!Singleton)
106 Записывает в Singleton значение Interface
```

<a id="sym-1324999"></a>

## FDebugViewModeInterface::AllowFallbackToDefaultMaterial

Source/Runtime/Engine/Private/DebugViewModeInterface.cpp, строка 109 · function

```
bool FDebugViewModeInterface::AllowFallbackToDefaultMaterial(bool bHasVertexPositionOffsetConnected,bool bHasPixelDepthOffsetConnected)
```

AST · строки 109–114

```
112 Возвращает !bHasVertexPositionOffsetConnected && !bHasPixelDepthOffsetConnected
```

<a id="sym-1325000"></a>

## FDebugViewModeInterface::AllowFallbackToDefaultMaterial

Source/Runtime/Engine/Private/DebugViewModeInterface.cpp, строка 116 · function

```
bool FDebugViewModeInterface::AllowFallbackToDefaultMaterial(const FMaterial * InMaterial)
```

AST · строки 116–120

```
118 Вызывает check(InMaterial)
119 Возвращает FDebugViewModeInterface::AllowFallbackToDefaultMaterial(InMaterial->HasVertexPositionOffsetConnected(), InMaterial->HasPixelDepthOffsetConnected())
```

