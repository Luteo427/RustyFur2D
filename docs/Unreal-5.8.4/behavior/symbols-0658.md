# Записи 657001–658000

[По модулям](README.md) · [Предыдущий том](symbols-0657.md) · [Следующий том](symbols-0659.md)

<a id="sym-657001"></a>

## TDynamicStridePtr::operator --

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 216 · function

```
DataType * TDynamicStridePtr::operator --(int32)
```

AST · строки 216–221

```
218 Объявляет — DataType* orig = MyPointer;
219 Обновляет MyPointer операцией -= с Stride
220 Возвращает orig
```

<a id="sym-657002"></a>

## TDynamicStridePtr::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 223 · function

```
bool TDynamicStridePtr::operator ==(const TDynamicStridePtr & Other) const
```

Результат определяет оператор == для левого операнда Other.MyPointer и правого операнда MyPointer.

AST · строки 223–226

```
225 Возвращает Other.MyPointer == MyPointer
```

<a id="sym-657003"></a>

## TDynamicStridePtr::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 228 · function

```
bool TDynamicStridePtr::operator ==(const DataType * Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда MyPointer.

AST · строки 228–231

```
230 Возвращает Other == MyPointer
```

<a id="sym-657004"></a>

## TDynamicStridePtr::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 233 · function

```
bool TDynamicStridePtr::operator !=(const TDynamicStridePtr & Other) const
```

Результат определяет оператор != для левого операнда Other.MyPointer и правого операнда MyPointer.

AST · строки 233–236

```
235 Возвращает Other.MyPointer != MyPointer
```

<a id="sym-657005"></a>

## TDynamicStridePtr::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 238 · function

```
bool TDynamicStridePtr::operator !=(const DataType * Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда MyPointer.

AST · строки 238–241

```
240 Возвращает Other != MyPointer
```

<a id="sym-657006"></a>

## TDynamicStridePtr::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 243 · function

```
const DataType & TDynamicStridePtr::operator [](int32 Offset) const
```

Границы Ctags · строки 243–246

```
245 Возвращает *(MyPointer + (Offset * Stride))
```

<a id="sym-657007"></a>

## TDynamicStridePtr::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 248 · function

```
DataType & TDynamicStridePtr::operator [](int32 Offset)
```

Границы Ctags · строки 248–251

```
250 Возвращает *(MyPointer + (Offset * Stride))
```

<a id="sym-657008"></a>

## TDynamicStridePtr::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDsp/StridePointer.h, строка 253 · function

```
DataType & TDynamicStridePtr::operator *()
```

Границы Ctags · строки 253–256

```
255 Возвращает *MyPointer
```

<a id="sym-657009"></a>

## FHarmonixDspModule::StartupModule

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDspModule.h, строка 10 · prototype

```
void FHarmonixDspModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-657010"></a>

## FHarmonixDspModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixDsp/Public/HarmonixDspModule.h, строка 11 · prototype

```
void FHarmonixDspModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0656.md#sym-655887)

<a id="sym-657011"></a>

## FFusionPatchExtension::RegisterMenus

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.cpp, строка 23 · function

```
void FFusionPatchExtension::RegisterMenus()
```

AST · строки 23–46

```
25 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
26 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
27 Вызывает check(Section)
28 Вызывает Section->AddDynamicEntry("SoundWaveAssetConversion_CreateFusionPatch", FNewToolMenuSectionDelegate::CreateLambda([] (FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { // filter out USoundWaveProcedural assets if (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf<USoundWaveProcedural>(); })) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateFusionPatch", "Create Fusion Patch"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateFusionPatchToolTip", "Creates a Fusion Patch Asset from the selected sound waves," "where each sound wave is used as a keyzone in the Fusion Patch"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.FusionPatch"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FFusionPatchExtension::ExecuteCreateFusionPatch); InSection.AddMenuEntry("SoundWave_CreateFusionPatch", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-657012"></a>

## FFusionPatchExtension::RegisterMenus::__anon11d2e4330102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.cpp, строка 30 · function

```
FFusionPatchExtension::RegisterMenus::__anon11d2e4330102(FToolMenuSection& InSection)
```

Лямбда AST · строки 30–45

```
29 Захват лямбды — []
31 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
34   Если (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
36     Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateFusionPatch", "Create Fusion Patch");
37     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateFusionPatchToolTip", "Creates a Fusion Patch Asset from the selected sound waves," "where each sound wave is used as a keyzone in the Fusion Patch");
39     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.FusionPatch");
40     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FFusionPatchExtension::ExecuteCreateFusionPatch);
42     Вызывает InSection.AddMenuEntry("SoundWave_CreateFusionPatch", Label, ToolTip, Icon, UIAction)
```

<a id="sym-657013"></a>

## FFusionPatchExtension::RegisterMenus::__anon11d2e4330102::__anon11d2e4330202

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.cpp, строка 34 · function

```
FFusionPatchExtension::RegisterMenus::__anon11d2e4330102::__anon11d2e4330202(const FAssetData& AssetData)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-657014"></a>

## FFusionPatchExtension::ExecuteCreateFusionPatch

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.cpp, строка 48 · function

```
void FFusionPatchExtension::ExecuteCreateFusionPatch(const FToolMenuContext & MenuContext)
```

AST · строки 48–88

```
50 Объявляет — const FString DefaultSuffix = TEXT("_Patch");
51 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
53 Объявляет — UFusionPatchAssetFactory* FusionPatchFactory = NewObject<UFusionPatchAssetFactory>();
55 Объявляет — TArray<TWeakObjectPtr<USoundWave>> StagedSoundWaves;
56 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
58   Перебор — for (USoundWave* Wave : Context->LoadSelectedObjectsIf<USoundWave>([](const FAssetData& AssetData) { return !AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
60     Вызывает StagedSoundWaves.Add(Wave)
63   Если (StagedSoundWaves.Num() > 0)
66     Объявляет — FString Name;
67     Объявляет — FString PackagePath;
68     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(StagedSoundWaves[0]->GetPackage()->GetName(), DefaultSuffix, PackagePath, Name)
70     Объявляет — UFusionPatchCreateOptions::FArgs Args;
71     Записывает в Args.StagedSoundWaves значение MoveTemp(StagedSoundWaves)
72     Записывает в Args.AssetName значение Name
73     Записывает в Args.Directory значение FPackageName::GetLongPackagePath(PackagePath)
74     Объявляет — bool WasOkayPressed = false;
75     Объявляет — const UFusionPatchCreateOptions* CreateOptions = UFusionPatchCreateOptions::GetWithDialog(MoveTemp(Args), WasOkayPressed);
76     Если (WasOkayPressed)
78       Объявляет — FString UniqueName;
79       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(CreateOptions->AssetName, TEXT(""), PackagePath, UniqueName)
80       Записывает в FusionPatchFactory->CreateOptions значение CreateOptions
81       Объявляет — UObject* CreatedAsset = AssetToolsModule.Get().CreateAsset(UniqueName, CreateOptions->FusionPatchDir.Path, UFusionPatch::StaticClass(), FusionPatchFactory);
83       Объявляет — TArray<UObject*> Assets = {CreatedAsset};
84       Вызывает FAssetToolsModule::GetModule().Get().SyncBrowserToAssets(Assets)
```

<a id="sym-657015"></a>

## FFusionPatchExtension::ExecuteCreateFusionPatch::__anon11d2e4330302

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.cpp, строка 58 · function

```
FFusionPatchExtension::ExecuteCreateFusionPatch::__anon11d2e4330302(const FAssetData& AssetData)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-657016"></a>

## UAssetDefinition_FusionPatch::GetAssetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 19 · function

```
FText UAssetDefinition_FusionPatch::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "FusionPatchDefinition", "Fusion Sampler Patch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "FusionPatchDefinition", "Fusion Sampler Patch")
```

<a id="sym-657017"></a>

## UAssetDefinition_FusionPatch::GetAssetColor

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 20 · function

```
FLinearColor UAssetDefinition_FusionPatch::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами 80, 120, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FLinearColor(80, 120, 255)
```

<a id="sym-657018"></a>

## UAssetDefinition_FusionPatch::GetAssetClass

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_FusionPatch::GetAssetClass() const
```

Возвращает результат UFusionPatch::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UFusionPatch::StaticClass()
```

<a id="sym-657019"></a>

## UAssetDefinition_FusionPatch::GetAssetCategories

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_FusionPatch::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Audio };
25 Возвращает Categories
```

<a id="sym-657020"></a>

## UAssetDefinition_FusionPatch::CanImport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 27 · function

```
bool UAssetDefinition_FusionPatch::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-657021"></a>

## FFusionPatchExtension::RegisterMenus

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 34 · prototype

```
void FFusionPatchExtension::RegisterMenus()
```

[Разбор связанной реализации](symbols-0658.md#sym-657011)

<a id="sym-657022"></a>

## FFusionPatchExtension::ExecuteCreateFusionPatch

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/AssetDefinitions/AssetDefinition_FusionPatch.h, строка 35 · prototype

```
void FFusionPatchExtension::ExecuteCreateFusionPatch(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0658.md#sym-657014)

<a id="sym-657023"></a>

## FAdsrCurveEditorModelRaw::FAdsrCurveEditorModelRaw

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 25 · function

```
FAdsrCurveEditorModelRaw::FAdsrCurveEditorModelRaw(FRichCurve * InRichCurve,UObject * InOwner)
```

AST · строки 25–27

```
26 Инициализирует — : FRichCurveEditorModelRaw(InRichCurve, InOwner)
27 Пустое тело функции.
```

<a id="sym-657024"></a>

## FAdsrCurveEditorModelRaw::IsReadOnly

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 29 · function

```
bool FAdsrCurveEditorModelRaw::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-657025"></a>

## FAdsrCurveEditorModelRaw::GetColor

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 34 · function

```
FLinearColor FAdsrCurveEditorModelRaw::GetColor() const
```

AST · строки 34–37

```
36 Возвращает Color
```

<a id="sym-657026"></a>

## FAdsrSettingsDetailsCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 41 · function

```
void FAdsrSettingsDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 41–63

```
43 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, IsEnabled))->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(1,0) [ InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, Target))->CreatePropertyValueWidget() ] ]
```

<a id="sym-657027"></a>

## FAdsrSettingsDetailsCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 65 · function

```
void FAdsrSettingsDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 65–104

```
67 Записывает в MyPropertyHandle значение InStructPropertyHandle
68 Если (InStructPropertyHandle->IsValidHandle())
70   Вызывает InStructPropertyHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAdsrSettingsDetailsCustomization::RefreshCurve))
71   Объявляет — uint32 NumChildren = 0;
72   Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
74   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
76     Вызывает StructBuilder.AddProperty(InStructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef())
80 Объявляет — TArray<UObject*> Objects;
81 Вызывает InStructPropertyHandle->GetOuterObjects(Objects)
82 Если (Objects.Num() == 0)
84   Завершает вызов без значения
87 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
88 Объявляет — FCurveEditorInitParams InitParams;
89 Вызывает CurveEditor->InitCurveEditor(InitParams)
90 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
92 Вызывает RefreshCurve()
94 Объявляет — TUniquePtr<FCurveModel> CurveModel = MakeUnique<FAdsrCurveEditorModelRaw>(&RichCurve, Objects[0]);
95 Вызывает CurveModel->SetIsKeyDrawEnabled(false)
96 Объявляет — FCurveModelID CurveModelID = CurveEditor->AddCurve(MoveTemp(CurveModel));
97 Вызывает CurveEditor->PinCurve(CurveModelID)
99 Операция — StructBuilder.AddCustomRow(LOCTEXT("CurveEditor", "Curve Editor")).ValueContent() [ SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .MinimumViewPanelHeight(200.0f) ]
```

<a id="sym-657028"></a>

## FAdsrSettingsDetailsCustomization::GetAdsrSettings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 106 · function

```
FAdsrSettings FAdsrSettingsDetailsCustomization::GetAdsrSettings()
```

AST · строки 106–156

```
108 Объявляет — FAdsrSettings Settings;
109 Если (!MyPropertyHandle)
111   Возвращает Settings
114 Объявляет — uint8 Target;
115 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, Target))->GetValue(Target)
117 Объявляет — bool IsEnabled;
118 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, IsEnabled))->GetValue(IsEnabled)
120 Объявляет — float AttackTime;
121 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, AttackTime))->GetValue(AttackTime)
123 Объявляет — float DecayTime;
124 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, DecayTime))->GetValue(DecayTime)
126 Объявляет — float SustainLevel;
127 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, SustainLevel))->GetValue(SustainLevel)
129 Объявляет — float ReleaseTime;
130 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, ReleaseTime))->GetValue(ReleaseTime)
132 Объявляет — float AttackCurve;
133 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, AttackCurve))->GetValue(AttackCurve)
135 Объявляет — float DecayCurve;
136 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, DecayCurve))->GetValue(DecayCurve)
138 Объявляет — float ReleaseCurve;
139 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, ReleaseCurve))->GetValue(ReleaseCurve)
141 Объявляет — float Depth;
142 Вызывает MyPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAdsrSettings, Depth))->GetValue(Depth)
144 Записывает в Settings.Target значение (EAdsrTarget)Target
145 Записывает в Settings.IsEnabled значение IsEnabled
146 Записывает в Settings.Depth значение Depth
147 Записывает в Settings.AttackTime значение AttackTime
148 Записывает в Settings.DecayTime значение DecayTime
149 Записывает в Settings.SustainLevel значение SustainLevel
150 Записывает в Settings.ReleaseTime значение ReleaseTime
151 Записывает в Settings.AttackCurve значение AttackCurve
152 Записывает в Settings.DecayCurve значение DecayCurve
153 Записывает в Settings.ReleaseCurve значение ReleaseCurve
155 Возвращает Settings
```

<a id="sym-657029"></a>

## FAdsrSettingsDetailsCustomization::RefreshCurve

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.cpp, строка 159 · function

```
void FAdsrSettingsDetailsCustomization::RefreshCurve()
```

AST · строки 159–222

```
161 Если (!CurveEditor.IsValid())
163   Завершает вызов без значения
167 Объявляет — constexpr float CurveSampleRate = 100.0f;
168 Объявляет — constexpr float AdsrSampleRate = 48000.0f;
170 Объявляет — FAdsrSettings Settings = GetAdsrSettings();
171 Записывает в Settings.Target значение EAdsrTarget::Volume
172 Записывает в Settings.IsEnabled значение true
174 Объявляет — Audio::FAlignedFloatBuffer AdsrEnvelope;
176 Объявляет — constexpr float SustainPct = 1.0f / 3.0f;
178 Объявляет — const float SustainTime = (Settings.AttackTime + Settings.DecayTime + Settings.ReleaseTime) * SustainPct;
179 Вызывает Harmonix::Dsp::Editor::GenerateAdsrEnvelope(Settings, SustainTime, AdsrSampleRate, AdsrEnvelope)
182 Объявляет — const float EnvelopeDuration = AdsrEnvelope.Num() / AdsrSampleRate;
184 Объявляет — const int32 CurveTotalSamples = FMath::TruncToInt32(CurveSampleRate * EnvelopeDuration);
186 Объявляет — TArray<FRichCurveKey> NewKeys;
190 Объявляет — FRichCurveKey Key;
191 Записывает в Key.Time значение 0
192 Записывает в Key.Value значение 0
193 Вызывает NewKeys.Add(Key)
196 Цикл — for (int32 CurveSampleIdx = 1; CurveSampleIdx < CurveTotalSamples; ++CurveSampleIdx)
198   Объявляет — float CurveTime = CurveSampleIdx / CurveSampleRate;
199   Объявляет — int32 AdsrSampleIdx = AdsrSampleRate * CurveTime;
200   Если (!AdsrEnvelope.IsValidIndex(AdsrSampleIdx))
202     Выходит из ближайшего цикла или switch — break;
205   Объявляет — FRichCurveKey Key;
206   Записывает в Key.Time значение CurveTime
207   Записывает в Key.Value значение AdsrEnvelope[AdsrSampleIdx]
208   Вызывает NewKeys.Add(Key)
213 Объявляет — FRichCurveKey Key;
214 Записывает в Key.Time значение CurveTotalSamples / CurveSampleRate
215 Записывает в Key.Value значение 0
216 Вызывает NewKeys.Add(Key)
219 Вызывает RichCurve.SetKeys(NewKeys)
221 Вызывает CurveEditor->ZoomToFitAll()
```

<a id="sym-657030"></a>

## FAdsrSettingsDetailsCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.h, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FAdsrSettingsDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAdsrSettingsDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FAdsrSettingsDetailsCustomization)
```

<a id="sym-657031"></a>

## FAdsrSettingsDetailsCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.h, строка 21 · prototype

```
void FAdsrSettingsDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657026)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-657032"></a>

## FAdsrSettingsDetailsCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.h, строка 23 · prototype

```
void FAdsrSettingsDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657027)

<a id="sym-657033"></a>

## FAdsrSettingsDetailsCustomization::RefreshCurve

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.h, строка 27 · prototype

```
void FAdsrSettingsDetailsCustomization::RefreshCurve()
```

[Разбор связанной реализации](symbols-0658.md#sym-657029)

<a id="sym-657034"></a>

## FAdsrSettingsDetailsCustomization::GetAdsrSettings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/AdsrSettingsDetailCustomization.h, строка 29 · prototype

```
FAdsrSettings FAdsrSettingsDetailsCustomization::GetAdsrSettings()
```

[Разбор связанной реализации](symbols-0658.md#sym-657028)

<a id="sym-657035"></a>

## FKeyzoneDetailArrayBuilder::FKeyzoneDetailArrayBuilder

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 20 · function

```
FKeyzoneDetailArrayBuilder::FKeyzoneDetailArrayBuilder(TSharedRef<IPropertyHandle> InBaseProperty,const TArray<FName> & PropertyHeaderNames,bool DisplayHeaderNames=true)
```

AST · строки 20–24

```
21 Инициализирует — : FDetailArrayBuilder(InBaseProperty) , PropertyHeaderNames(PropertyHeaderNames) , DisplayHeaderNames(DisplayHeaderNames)
24 Пустое тело функции.
```

<a id="sym-657036"></a>

## FKeyzoneDetailArrayBuilder::RefreshChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 26 · function

```
void FKeyzoneDetailArrayBuilder::RefreshChildren()
```

AST · строки 26–44

```
28 Вызывает OptionsPropertyHandles.Reset()
29 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
30 Вызывает check(PropertyHandle)
32 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
33 Вызывает check(ArrayHandle)
35 Объявляет — uint32 Num;
36 Вызывает ArrayHandle->GetNumElements(Num)
37 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
39   Вызывает OptionsPropertyHandles.Add(ArrayHandle->GetElement(Idx))
43 Вызывает FDetailArrayBuilder::RefreshChildren()
```

<a id="sym-657037"></a>

## FKeyzoneDetailArrayBuilder::GenerateChildContent

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 46 · function

```
void FKeyzoneDetailArrayBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 46–53

```
48 Если (DisplayHeaderNames)
50   Вызывает GenerateChildHeaderContent(ChildrenBuilder)
52 Вызывает FDetailArrayBuilder::GenerateChildContent(ChildrenBuilder)
```

<a id="sym-657038"></a>

## FKeyzoneDetailArrayBuilder::GenerateChildHeaderContent

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 55 · function

```
void FKeyzoneDetailArrayBuilder::GenerateChildHeaderContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 55–107

```
57 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
58 Вызывает check(PropertyHandle)
60 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
61 Вызывает check(ArrayHandle)
63 Объявляет — TSharedPtr<SUniformGridPanel> GridPanel;
64 Вызывает SAssignNew(GridPanel, SUniformGridPanel).MinDesiredSlotWidth(MinDesiredSlotWidth)
66 Объявляет — uint32 NumElements;
67 Вызывает ArrayHandle->GetNumElements(NumElements)
68 Если (NumElements > 0)
70   Объявляет — TSharedRef<IPropertyHandle> Element = ArrayHandle->GetElement(0);
72   Объявляет — int32 Column = 0;
73   Объявляет — int32 Row = 0;
74   Перебор — for (const FName PropertyName : PropertyHeaderNames)
76     Если (TSharedPtr<IPropertyHandle> ChildHandle = Element->GetChildHandle(PropertyName))
78       Операция — GridPanel->AddSlot(Column, Row) [ ChildHandle->CreatePropertyNameWidget() ]
83     Иначе
85       Операция — GridPanel->AddSlot(Column, Row) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(TEXT("Invalid"))) ]
92     Обновляет Column операцией += с 1
93     Записывает в Row значение 0
96   Объявляет — TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave));
97   Операция — ChildrenBuilder.AddCustomRow(NSLOCTEXT("FusionPatch_Details", "KeyzonesHeader", "Keyzones")) .NameContent() [ SoundWaveHandle->CreatePropertyNameWidget() ] .ValueContent() [ GridPanel.ToSharedRef() ]
```

<a id="sym-657039"></a>

## FKeyzoneDetailArrayBuilder::GenerateHeaderRowContent

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 109 · function

```
void FKeyzoneDetailArrayBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 109–137

```
111 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = GetPropertyHandle();
112 Вызывает check(PropertyHandle)
114 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
115 Вызывает check(ArrayHandle)
117 Объявляет — FUIAction CopyAction;
118 Объявляет — FUIAction PasteAction;
119 Вызывает PropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
120 Вызывает NodeRow .FilterString(PropertyHandle->GetPropertyDisplayName()) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ PropertyHandle->CreatePropertyValueWidget() ] ] .CopyAction(CopyAction) .PasteAction(PasteAction)
```

<a id="sym-657040"></a>

## FFusionPatchDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 145 · function

```
void FFusionPatchDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 145–240

```
147 Объявляет — IDetailCategoryBuilder& FusionPatchDataCategory = DetailLayout.EditCategory(TEXT("Fusion Patch Data"));
149 Объявляет — IDetailCategoryBuilder& FilePathCategory = DetailLayout.EditCategory(TEXT("File Path"));
152 Объявляет — TSharedPtr<IPropertyHandle> FusionPatchDataHandle = DetailLayout.GetProperty("FusionPatchData");
153 Вызывает check(FusionPatchDataHandle)
154 Объявляет — TSharedPtr<IPropertyHandle> SettingsHandle = FusionPatchDataHandle->GetChildHandle("Settings");
155 Вызывает check(SettingsHandle)
158 Объявляет — TSharedPtr<IPropertyHandle> KeyzonesPropertyHandle = FusionPatchDataHandle->GetChildHandle("Keyzones");
159 Объявляет — TSharedPtr<IPropertyHandleArray> KeyzonesArrayHandle = KeyzonesPropertyHandle->AsArray();
160 Вызывает check(KeyzonesArrayHandle.IsValid())
162 Объявляет — TArray<FName> PropertyHeaderNames = { GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinNote), GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, RootNote), GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxNote), GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinVelocity), GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxVelocity) };
170 Объявляет — bool DisplayHeaderNames = false;
171 Объявляет — TSharedPtr<FKeyzoneDetailArrayBuilder> ArrayBuilder = MakeShared<FKeyzoneDetailArrayBuilder>(KeyzonesPropertyHandle.ToSharedRef(), PropertyHeaderNames, DisplayHeaderNames);
173 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [PropertyHeaderNames, DisplayHeaderNames](TSharedRef<IPropertyHandle> Element, int32 Index, IDetailChildrenBuilder& ChildrenBuilder) { TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave)); SoundWaveHandle->MarkHiddenByCustomization(); TSharedPtr<SUniformGridPanel> GridPanel; SAssignNew(GridPanel, SUniformGridPanel) .MinDesiredSlotWidth(FKeyzoneDetailArrayBuilder::MinDesiredSlotWidth); int32 Column = 0; for (const FName PropertyName : PropertyHeaderNames) { if (TSharedPtr<IPropertyHandle> ChildHandle = Element->GetChildHandle(PropertyName)) { // display the header names along with the property values // whene the array builder isn't displaying the header names itself if (!DisplayHeaderNames) { ChildHandle->MarkHiddenByCustomization(); GridPanel->AddSlot(Column, 0) [ ChildHandle->CreatePropertyNameWidget() ]; GridPanel->AddSlot(Column, 1) [ ChildHandle->CreatePropertyValueWidget() ]; } else // display only the property values { GridPanel->AddSlot(Column, 0) [ ChildHandle->CreatePropertyValueWidget() ]; } } else { GridPanel->AddSlot(Column, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(TEXT("Invalid"))) ]; } Column += 1; } ChildrenBuilder.AddProperty(Element).CustomWidget(true) .NameContent() [ SoundWaveHandle->CreatePropertyValueWidget() ] .ValueContent() [ GridPanel.ToSharedRef() ]; }))
234 Вызывает FusionPatchDataCategory.AddCustomBuilder(ArrayBuilder.ToSharedRef())
236 Вызывает FusionPatchDataCategory.AddProperty(SettingsHandle)
239 Вызывает DetailLayout.HideProperty(FusionPatchDataHandle)
```

<a id="sym-657041"></a>

## FFusionPatchDetailCustomization::CustomizeDetails::__anon243e2e140102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.cpp, строка 175 · function

```
FFusionPatchDetailCustomization::CustomizeDetails::__anon243e2e140102(TSharedRef<IPropertyHandle> Element, int32 Index, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 175–232

```
174 Захват лямбды — [PropertyHeaderNames, DisplayHeaderNames]
176 Объявляет — TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave));
178 Вызывает SoundWaveHandle->MarkHiddenByCustomization()
179 Объявляет — TSharedPtr<SUniformGridPanel> GridPanel;
180 Вызывает SAssignNew(GridPanel, SUniformGridPanel) .MinDesiredSlotWidth(FKeyzoneDetailArrayBuilder::MinDesiredSlotWidth)
183 Объявляет — int32 Column = 0;
184 Перебор — for (const FName PropertyName : PropertyHeaderNames)
186   Если (TSharedPtr<IPropertyHandle> ChildHandle = Element->GetChildHandle(PropertyName))
190     Если (!DisplayHeaderNames)
192       Вызывает ChildHandle->MarkHiddenByCustomization()
193       Операция — GridPanel->AddSlot(Column, 0) [ ChildHandle->CreatePropertyNameWidget() ]
197       Операция — GridPanel->AddSlot(Column, 1) [ ChildHandle->CreatePropertyValueWidget() ]
202     Иначе
204       Операция — GridPanel->AddSlot(Column, 0) [ ChildHandle->CreatePropertyValueWidget() ]
210   Иначе
212     Операция — GridPanel->AddSlot(Column, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::FromString(TEXT("Invalid"))) ]
220   Обновляет Column операцией += с 1
223 Операция — ChildrenBuilder.AddProperty(Element).CustomWidget(true) .NameContent() [ SoundWaveHandle->CreatePropertyValueWidget() ] .ValueContent() [ GridPanel.ToSharedRef() ]
```

<a id="sym-657042"></a>

## FFusionPatchDetailCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FFusionPatchDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFusionPatchDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable(new FFusionPatchDetailCustomization)
```

<a id="sym-657043"></a>

## FFusionPatchDetailCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchDetailCustomization.h, строка 23 · prototype

```
void FFusionPatchDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0658.md#sym-657040)

<a id="sym-657044"></a>

## FFusionPatchAssetNameDetailCustomization::FIdentifier::FIdentifier

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 30 · function

```
FFusionPatchAssetNameDetailCustomization::FIdentifier::FIdentifier(FProperty const * Property)
```

AST · строки 30–32

```
31 Инициализирует — : Property(Property)
32 Пустое тело функции.
```

<a id="sym-657045"></a>

## FFusionPatchAssetNameDetailCustomization::FIdentifier::IsPropertyTypeCustomized

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 34 · function

```
bool FFusionPatchAssetNameDetailCustomization::FIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 34–37

```
36 Возвращает PropertyHandle.GetProperty() == Property && PropertyHandle.GetNumPerObjectValues() == 1
```

<a id="sym-657046"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 40 · function

```
void FFusionPatchAssetNameDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 40–100

```
42 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
47 Операция — HeaderRow.ValueContent() [ // PropertyHandle->CreatePropertyValueWidget() // SNullWidget::NullWidget SNew(SEditableTextBox) .Text_Lambda([PropertyHandle]() { FString OutString; PropertyHandle->GetValue(OutString); return FText::FromString(OutString); }) .OnTextCommitted_Lambda([PropertyHandle]( const FText& Text, ETextCommit::Type Type) { PropertyHandle->SetValue(Text.ToString()); }) .ToolTipText_Lambda([]() { return LOCTEXT("FusionPatchAssetName_TT", "Asset Name"); }) .OnVerifyTextChanged_Lambda([PropertyHandle](const FText& TextToVerify, FText& OutError) -> bool { TArray<UObject*> Outers; PropertyHandle->GetOuterObjects(Outers); if (Outers.IsEmpty()) { OutError = LOCTEXT("FusionPatchAssetName_NoOuter", "Failed to find outer for naming"); return false; } UFusionPatchCreateOptions* Options = Cast<UFusionPatchCreateOptions>(Outers[0]); if (!Options) { OutError = LOCTEXT("FusionPatchAssetName_NoOuter", "Failed to find outer for naming"); return false; } // pre-emptively check for a number const FString AssetName = TextToVerify.ToString(); if (AssetName.Len() > 0 && FChar::IsDigit(AssetName[0])) { OutError = LOCTEXT("FusionPatchAssetName_StartsWithDigit", "Patch name cannot start with a number"); return false; } const FString PackagePath = Options->FusionPatchDir.Path; const FString PackageName = PackagePath / AssetName; const FString ObjectPath = FString::Printf(TEXT("%s.%s"), *PackageName, *(AssetName)); return AssetViewUtils::IsValidObjectPathForCreate(ObjectPath, UFusionPatch::StaticClass(), OutError); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-657047"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 53 · function

```
FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80102()
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — [PropertyHandle]
54 Объявляет — FString OutString;
55 Вызывает PropertyHandle->GetValue(OutString)
56 Возвращает FText::FromString(OutString)
```

<a id="sym-657048"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80202

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 59 · function

```
FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80202( const FText& Text, ETextCommit::Type Type)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [PropertyHandle]
60 Вызывает PropertyHandle->SetValue(Text.ToString())
```

<a id="sym-657049"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80302

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 63 · function

```
FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80302()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает LOCTEXT("FusionPatchAssetName_TT", "Asset Name")
```

<a id="sym-657050"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80402

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 67 · function

```
bool FFusionPatchAssetNameDetailCustomization::CustomizeHeader::__anonae03b5c80402(const FText& TextToVerify, FText& OutError)
```

Лямбда AST · строки 67–97

```
66 Захват лямбды — [PropertyHandle]
68 Объявляет — TArray<UObject*> Outers;
69 Вызывает PropertyHandle->GetOuterObjects(Outers)
71 Если (Outers.IsEmpty())
73   Записывает в OutError значение LOCTEXT("FusionPatchAssetName_NoOuter", "Failed to find outer for naming")
74   Возвращает false
77 Объявляет — UFusionPatchCreateOptions* Options = Cast<UFusionPatchCreateOptions>(Outers[0]);
78 Если (!Options)
80   Записывает в OutError значение LOCTEXT("FusionPatchAssetName_NoOuter", "Failed to find outer for naming")
81   Возвращает false
85 Объявляет — const FString AssetName = TextToVerify.ToString();
86 Если (AssetName.Len() > 0 && FChar::IsDigit(AssetName[0]))
88   Записывает в OutError значение LOCTEXT("FusionPatchAssetName_StartsWithDigit", "Patch name cannot start with a number")
89   Возвращает false
92 Объявляет — const FString PackagePath = Options->FusionPatchDir.Path;
93 Объявляет — const FString PackageName = PackagePath / AssetName;
94 Объявляет — const FString ObjectPath = FString::Printf(TEXT("%s.%s"), *PackageName, *(AssetName));
96 Возвращает AssetViewUtils::IsValidObjectPathForCreate(ObjectPath, UFusionPatch::StaticClass(), OutError)
```

<a id="sym-657051"></a>

## FFusionPatchAssetNameDetailCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 102 · function

```
void FFusionPatchAssetNameDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-657052"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 109 · function

```
void FFusionPatchCreateOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 109–234

```
111 Объявляет — static const int32 MinDesiredSlotWidth = 80;
112 Объявляет — TSharedPtr<IPropertyHandle> KeyzonesPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UFusionPatchCreateOptions, Keyzones));
113 Объявляет — TSharedPtr<IPropertyHandle> SortOptionHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UFusionPatchCreateOptions, SortOption));
114 Вызывает check(KeyzonesPropertyHandle)
115 Объявляет — TSharedPtr<IPropertyHandleArray> KeyzonesArrayHandle = KeyzonesPropertyHandle->AsArray();
116 Вызывает check(KeyzonesArrayHandle)
118 Объявляет — TSharedPtr<IPropertyHandle> AssetNameHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UFusionPatchCreateOptions, AssetName));
119 Вызывает check(AssetNameHandle)
120 Вызывает DetailLayout.RegisterInstancedCustomPropertyTypeLayout( FStrProperty::StaticClass()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FFusionPatchAssetNameDetailCustomization>(); }), MakeShared<FFusionPatchAssetNameDetailCustomization::FIdentifier>(AssetNameHandle->GetProperty()))
125 Вызывает DetailLayout.HideProperty(KeyzonesPropertyHandle)
126 Объявляет — IDetailCategoryBuilder& KeyzonesCategory = DetailLayout.EditCategory(TEXT("Keyzones"), FText::GetEmpty(), ECategoryPriority::Uncommon);
127 Вызывает KeyzonesCategory.InitiallyCollapsed(true)
129 Объявляет — uint32 NumElements = 0;
130 Вызывает KeyzonesArrayHandle->GetNumElements(NumElements)
131 Если (NumElements > 0)
133   Объявляет — TSharedRef<IPropertyHandle> Element = KeyzonesArrayHandle->GetElement(0);
134   Объявляет — TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave));
135   Объявляет — TSharedPtr<IPropertyHandle> MinNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinNote));
136   Объявляет — TSharedPtr<IPropertyHandle> MaxNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxNote));
137   Объявляет — TSharedPtr<IPropertyHandle> RootNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, RootNote));
138   Объявляет — TSharedPtr<IPropertyHandle> MinVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinVelocity));
139   Объявляет — TSharedPtr<IPropertyHandle> MaxVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxVelocity));
141   Операция — KeyzonesCategory.AddCustomRow(NSLOCTEXT("FusionoPatch_Details", "KeyzonesHeader", "Keyzones")) .NameContent() [ SoundWaveHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(MinDesiredSlotWidth) +SUniformGridPanel::Slot(0, 0) [ MinNoteHandle->CreatePropertyNameWidget() ] +SUniformGridPanel::Slot(1, 0) [ RootNoteHandle->CreatePropertyNameWidget() ] +SUniformGridPanel::Slot(2, 0) [ MaxNoteHandle->CreatePropertyNameWidget() ] +SUniformGridPanel::Slot(3, 0) [ MinVelocityHandle->CreatePropertyNameWidget() ] +SUniformGridPanel::Slot(4, 0) [ MaxVelocityHandle->CreatePropertyNameWidget() ] ]
172 Объявляет — TSharedPtr<FDetailArrayBuilder> ArrayBuilder = MakeShared<FDetailArrayBuilder>(KeyzonesPropertyHandle.ToSharedRef(), false, false, false);
174 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> Element, int32 Index, IDetailChildrenBuilder& ChildrenBuilder) { TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave)); TSharedPtr<IPropertyHandle> MinNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinNote)); TSharedPtr<IPropertyHandle> MaxNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxNote)); TSharedPtr<IPropertyHandle> RootNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, RootNote)); TSharedPtr<IPropertyHandle> MinVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinVelocity)); TSharedPtr<IPropertyHandle> MaxVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxVelocity)); UObject* SoundWave = nullptr; SoundWaveHandle->GetValue(SoundWave); if (!SoundWave) { return; } FText SoundWaveName = FText::FromString(SoundWave->GetPackage()->GetName()); ChildrenBuilder.AddCustomRow(NSLOCTEXT("FusionPatch_Details", "KeyzoneProperty", "Keyzone")) .EditCondition(TAttribute<bool>::CreateLambda([]() { return false; }), nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(SoundWaveName) ] .ValueContent() [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(MinDesiredSlotWidth) +SUniformGridPanel::Slot(0, 0) [ MinNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(1, 0) [ RootNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(2, 0) [ MaxNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(3, 0) [ MinVelocityHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(4, 0) [ MaxVelocityHandle->CreatePropertyValueWidget() ] ]; }))
227 Вызывает SortOptionHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([ArrayBuilder]() { ArrayBuilder->RefreshChildren(); }))
231 Вызывает KeyzonesCategory.AddCustomBuilder(ArrayBuilder.ToSharedRef())
233 Вызывает DetailLayout.HideProperty(KeyzonesPropertyHandle)
```

<a id="sym-657053"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80502

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 122 · function

```
FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80502
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Возвращает MakeShared<FFusionPatchAssetNameDetailCustomization>()
```

<a id="sym-657054"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80602

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 175 · function

```
FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80602(TSharedRef<IPropertyHandle> Element, int32 Index, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 175–225

```
174 Захват лямбды — []
176 Объявляет — TSharedPtr<IPropertyHandle> SoundWaveHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, SoundWave));
177 Объявляет — TSharedPtr<IPropertyHandle> MinNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinNote));
178 Объявляет — TSharedPtr<IPropertyHandle> MaxNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxNote));
179 Объявляет — TSharedPtr<IPropertyHandle> RootNoteHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, RootNote));
180 Объявляет — TSharedPtr<IPropertyHandle> MinVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MinVelocity));
181 Объявляет — TSharedPtr<IPropertyHandle> MaxVelocityHandle = Element->GetChildHandle(GET_MEMBER_NAME_CHECKED(FKeyzoneSettings, MaxVelocity));
183 Объявляет — UObject* SoundWave = nullptr;
184 Вызывает SoundWaveHandle->GetValue(SoundWave)
185 Если (!SoundWave)
187   Завершает вызов без значения
190 Объявляет — FText SoundWaveName = FText::FromString(SoundWave->GetPackage()->GetName());
192 Операция — ChildrenBuilder.AddCustomRow(NSLOCTEXT("FusionPatch_Details", "KeyzoneProperty", "Keyzone")) .EditCondition(TAttribute<bool>::CreateLambda([]() { return false; }), nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(SoundWaveName) ] .ValueContent() [ SNew(SUniformGridPanel) .MinDesiredSlotWidth(MinDesiredSlotWidth) +SUniformGridPanel::Slot(0, 0) [ MinNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(1, 0) [ RootNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(2, 0) [ MaxNoteHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(3, 0) [ MinVelocityHandle->CreatePropertyValueWidget() ] +SUniformGridPanel::Slot(4, 0) [ MaxVelocityHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-657055"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80602::__anonae03b5c80702

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 193 · function

```
FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80602::__anonae03b5c80702()
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает false
```

<a id="sym-657056"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80802

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.cpp, строка 228 · function

```
FFusionPatchCreateOptionsCustomization::CustomizeDetails::__anonae03b5c80802()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [ArrayBuilder]
229 Вызывает ArrayBuilder->RefreshChildren()
```

<a id="sym-657057"></a>

## FFusionPatchCreateOptionsCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FFusionPatchCreateOptionsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFusionPatchCreateOptionsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable(new FFusionPatchCreateOptionsCustomization)
```

<a id="sym-657058"></a>

## FFusionPatchCreateOptionsCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.h, строка 23 · prototype

```
void FFusionPatchCreateOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0658.md#sym-657052)

<a id="sym-657059"></a>

## FFusionPatchCreateOptionsCustomization::RebuildKeyzones

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchImportOptionsCustomization.h, строка 27 · prototype

```
void FFusionPatchCreateOptionsCustomization::RebuildKeyzones()
```

Реализация для этой записи пока не установлена.

<a id="sym-657060"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 12 · function

```
void FFusionPatchSettingsDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 12–23

```
14 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-657061"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 25 · function

```
void FFusionPatchSettingsDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 25–53

```
27 Объявляет — uint32 NumChildren;
28 Вызывает PropertyHandle->GetNumChildren(NumChildren)
29 Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ++ChildIdx)
31   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIdx);
32   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FFusionPatchSettings, Adsr))
34     Вызывает CustomizeArrayProperty(ChildHandle.ToSharedRef(), StructBuilder, 2)
36   Иначе
36     Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FFusionPatchSettings, Lfo))
38       Вызывает CustomizeArrayProperty(ChildHandle.ToSharedRef(), StructBuilder, 3)
40     Иначе
40       Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FFusionPatchSettings, Randomizer))
42         Вызывает CustomizeArrayProperty(ChildHandle.ToSharedRef(), StructBuilder, 3)
44       Иначе
44         Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FFusionPatchSettings, VelocityModulator))
46           Вызывает CustomizeArrayProperty(ChildHandle.ToSharedRef(), StructBuilder, 3)
48         Иначе
50           Вызывает StructBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-657062"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 55 · function

```
void FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,uint32 MaxPreviewNum)
```

AST · строки 55–80

```
57 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = PropertyHandle->AsArray();
58 Объявляет — uint32 NumElements;
59 Вызывает ArrayHandle->GetNumElements(NumElements)
60 Цикл — for (uint32 ElemIdx = 0; ElemIdx < NumElements; ++ElemIdx)
62   Объявляет — TSharedRef<IPropertyHandle> Element = ArrayHandle->GetElement(ElemIdx);
63   Объявляет — TSharedPtr<SUniformGridPanel> GridPanel;
64   Операция — StructBuilder.AddProperty(Element).CustomWidget(true) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([PropertyHandle, ElemIdx]() { return FText::FromString(FString::Printf(TEXT("%s: %d"), *PropertyHandle->GetPropertyDisplayName().ToString(), ElemIdx)); }) ] .ValueContent() [ CreateStructPropertiesPreviewValueWidget(Element, MaxPreviewNum) ]
```

<a id="sym-657063"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty::__anonfd0f73e50102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 70 · function

```
FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty::__anonfd0f73e50102()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [PropertyHandle, ElemIdx]
71 Возвращает FText::FromString(FString::Printf(TEXT("%s: %d"), *PropertyHandle->GetPropertyDisplayName().ToString(), ElemIdx))
```

<a id="sym-657064"></a>

## FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 82 · function

```
TSharedRef<SWidget> FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget(TSharedRef<IPropertyHandle> PropertyHandle,uint32 MaxPreviewNum)
```

AST · строки 82–105

```
84 Объявляет — uint32 NumChildren;
85 Вызывает PropertyHandle->GetNumChildren(NumChildren)
86 Объявляет — uint32 PreviewNum = FMath::Min(NumChildren, MaxPreviewNum);
87 Объявляет — TSharedPtr<SUniformGridPanel> GridPanel = SNew(SUniformGridPanel).MinDesiredSlotWidth(100);
88 Цикл — for (uint32 ChildIdx = 0; ChildIdx < PreviewNum; ++ChildIdx)
90   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIdx);
92   Операция — GridPanel->AddSlot(ChildIdx, 0) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([ChildHandle]() { FText ValueText; ChildHandle->GetValueAsFormattedText(ValueText); return FText::FromString(FString::Printf(TEXT("%s: %s"), *ChildHandle->GetPropertyDisplayName().ToString(), *ValueText.ToString())); }) ]
104 Возвращает GridPanel.ToSharedRef()
```

<a id="sym-657065"></a>

## FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget::__anonfd0f73e50202

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.cpp, строка 97 · function

```
FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget::__anonfd0f73e50202()
```

Лямбда AST · строки 97–101

```
96 Захват лямбды — [ChildHandle]
98 Объявляет — FText ValueText;
99 Вызывает ChildHandle->GetValueAsFormattedText(ValueText)
100 Возвращает FText::FromString(FString::Printf(TEXT("%s: %s"), *ChildHandle->GetPropertyDisplayName().ToString(), *ValueText.ToString()))
```

<a id="sym-657066"></a>

## FFusionPatchSettingsDetailCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FFusionPatchSettingsDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FFusionPatchSettingsDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FFusionPatchSettingsDetailCustomization)
```

<a id="sym-657067"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.h, строка 18 · prototype

```
void FFusionPatchSettingsDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657060)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-657068"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.h, строка 20 · prototype

```
void FFusionPatchSettingsDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657061)

<a id="sym-657069"></a>

## FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.h, строка 24 · prototype

```
void FFusionPatchSettingsDetailCustomization::CustomizeArrayProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & StructBuilder,uint32 MaxPreviewNum)
```

[Разбор связанной реализации](symbols-0658.md#sym-657062)

<a id="sym-657070"></a>

## FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/FusionPatchSettingsDetailCustomization.h, строка 26 · prototype

```
TSharedRef<SWidget> FFusionPatchSettingsDetailCustomization::CreateStructPropertiesPreviewValueWidget(TSharedRef<IPropertyHandle> PropertyHandle,uint32 MaxPreviewNum)
```

[Разбор связанной реализации](symbols-0658.md#sym-657064)

<a id="sym-657071"></a>

## FPannerDetailsCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 21 · function

```
void FPannerDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 21–43

```
23 Записывает в MyPropertyHandle значение PropertyHandle
24 Записывает в MyPropertyUtils значение StructCustomizationUtils.GetPropertyUtilities()
25 Объявляет — TArray<UObject*> Objects;
26 Вызывает PropertyHandle->GetOuterObjects(Objects)
27 Объявляет — UEnum* PannerModeEnum = StaticEnum<EPannerMode>();
29 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(300.0f) .MaxDesiredWidth(300.0f) [ SNew(SEnumComboBox, PannerModeEnum) .ContentPadding(FMargin(0.0f, 0.0f)) .CurrentValue(this, &FPannerDetailsCustomization::OnGetPannerModeEnumValue) .OnEnumSelectionChanged(this, &FPannerDetailsCustomization::OnPannerModeEnumSelectionChanged) ]
```

<a id="sym-657072"></a>

## FPannerDetailsCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 45 · function

```
void FPannerDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 45–133

```
47 Объявляет — EPannerMode PannerMode = EPannerMode::Invalid;
48 Если (FPannerDetails* PannerDetails = GetPannerDetailsPtr())
50   Записывает в PannerMode значение PannerDetails->Mode
54 Выбор ветви — switch (PannerMode)
56   Ветка EPannerMode::LegacyStereo
57   Ветка EPannerMode::Stereo
58   Ветка EPannerMode::Surround
59   Ветка EPannerMode::PolarSurround
61     Операция — StructBuilder.AddCustomRow(LOCTEXT("Pan", "Pan")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Pan"))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Value_Lambda([this]() { return OnGetFloatValue(PanName); }) .OnValueChanged_Lambda([this](float NewValue) { OnFloatValueChanged(NewValue, PanName); }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { OnFloatValueCommitted(NewValue, CommitType, PanName); }) .MinValue(-1.0f) .MaxValue(1.0f) .MinSliderValue(-1.0f) .MaxSliderValue(1.0f) .AllowSpin(true) ]
84 Выбор ветви — switch (PannerMode)
86   Ветка EPannerMode::Surround
87   Ветка EPannerMode::PolarSurround
89     Операция — StructBuilder.AddCustomRow(LOCTEXT("EdgeProximity", "Edge Proximity")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Edge Proximity"))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Value_Lambda([this]() { return OnGetFloatValue(EdgeProximityName); }) .OnValueChanged_Lambda([this](float NewValue) { OnFloatValueChanged(NewValue, EdgeProximityName); }) .OnValueCommitted_Lambda([this](float NewValue, ETextCommit::Type CommitType) { OnFloatValueCommitted(NewValue, CommitType, EdgeProximityName); }) .MinValue(0.0f) .MaxValue(1.0f) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .AllowSpin(true) ]
112 Если (PannerMode == EPannerMode::DirectAssignment)
114   Объявляет — UEnum* ChannelAssignmentEnum = StaticEnum<ESpeakerChannelAssignment>();
116   Операция — StructBuilder.AddCustomRow(LOCTEXT("EdgeProximity", "Edge Proximity")) .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Edge Proximity"))) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(300.0f) .MaxDesiredWidth(300.0f) [ SNew(SEnumComboBox, ChannelAssignmentEnum) .ContentPadding(FMargin(0.0f, 0.0f)) .CurrentValue(this, &FPannerDetailsCustomization::OnGetChannelAssignmentEnumValue) .OnEnumSelectionChanged(this, &FPannerDetailsCustomization::OnChannelAssignmentEnumSelectionChanged) ]
```

<a id="sym-657073"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 71 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670102()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this]
71 Возвращает OnGetFloatValue(PanName)
```

<a id="sym-657074"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670202

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 72 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670202(float NewValue)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [this]
72 Вызывает OnFloatValueChanged(NewValue, PanName)
```

<a id="sym-657075"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670302

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 73 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670302(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [this]
73 Вызывает OnFloatValueCommitted(NewValue, CommitType, PanName)
```

<a id="sym-657076"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670402

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 99 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670402()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает OnGetFloatValue(EdgeProximityName)
```

<a id="sym-657077"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670502

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 100 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670502(float NewValue)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [this]
100 Вызывает OnFloatValueChanged(NewValue, EdgeProximityName)
```

<a id="sym-657078"></a>

## FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670602

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 101 · function

```
FPannerDetailsCustomization::CustomizeChildren::__anon65f1ce670602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [this]
101 Вызывает OnFloatValueCommitted(NewValue, CommitType, EdgeProximityName)
```

<a id="sym-657079"></a>

## FPannerDetailsCustomization::OnPannerModeEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 135 · function

```
void FPannerDetailsCustomization::OnPannerModeEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

AST · строки 135–156

```
137 Если (FPannerDetails* PannerDetails = GetPannerDetailsPtr())
139   Если (TypeIndex < 0 || TypeIndex >= (int32)EPannerMode::Num)
141     Завершает вызов без значения
144   Объявляет — EPannerMode PannerMode = (EPannerMode)(TypeIndex);
146   Вызывает MyPropertyHandle->NotifyPreChange()
147   Записывает в PannerDetails->Mode значение PannerMode
148   Вызывает MyPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
149   Вызывает MyPropertyHandle->NotifyFinishedChangingProperties()
151   Если (MyPropertyUtils)
153     Вызывает MyPropertyUtils->ForceRefresh()
```

<a id="sym-657080"></a>

## FPannerDetailsCustomization::OnGetPannerModeEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 158 · function

```
int32 FPannerDetailsCustomization::OnGetPannerModeEnumValue() const
```

AST · строки 158–166

```
160 Если (const FPannerDetails* PannerDetails = GetPannerDetailsPtr())
162   Возвращает (int32)PannerDetails->Mode
165 Возвращает (int32)EPannerMode::Invalid
```

<a id="sym-657081"></a>

## FPannerDetailsCustomization::OnChannelAssignmentEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 168 · function

```
void FPannerDetailsCustomization::OnChannelAssignmentEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

AST · строки 168–186

```
170 Если (FPannerDetails* PannerDetails = GetPannerDetailsPtr())
172   Если (PannerDetails->Mode == EPannerMode::DirectAssignment)
174     Если (TypeIndex < 0 || TypeIndex >= (int32)ESpeakerChannelAssignment::Num)
176       Завершает вызов без значения
179     Вызывает MyPropertyHandle->NotifyPreChange()
180     Объявляет — ESpeakerChannelAssignment ChannelAssignment = (ESpeakerChannelAssignment)TypeIndex;
181     Записывает в PannerDetails->Detail.ChannelAssignment значение ChannelAssignment
182     Вызывает MyPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
183     Вызывает MyPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657082"></a>

## FPannerDetailsCustomization::OnGetChannelAssignmentEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 188 · function

```
int32 FPannerDetailsCustomization::OnGetChannelAssignmentEnumValue() const
```

AST · строки 188–199

```
190 Если (const FPannerDetails* PannerDetails = GetPannerDetailsPtr())
192   Если (PannerDetails->Mode == EPannerMode::DirectAssignment)
194     Возвращает (int32)PannerDetails->Detail.ChannelAssignment
198 Возвращает (int32)ESpeakerChannelAssignment::Invalid
```

<a id="sym-657083"></a>

## FPannerDetailsCustomization::OnGetFloatValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 201 · function

```
TOptional<float> FPannerDetailsCustomization::OnGetFloatValue(FName PropertyName) const
```

AST · строки 201–229

```
203 Объявляет — TOptional<float> OutValue;
204 Если (const FPannerDetails* PannerDetails = GetPannerDetailsPtr())
206   Если (PropertyName == PanName)
208     Выбор ветви — switch (PannerDetails->Mode)
210       Ветка EPannerMode::LegacyStereo
211       Ветка EPannerMode::Stereo
212       Ветка EPannerMode::Surround
213       Ветка EPannerMode::PolarSurround
214         Записывает в OutValue значение PannerDetails->Detail.Pan
217   Иначе
217     Если (PropertyName == EdgeProximityName)
219       Выбор ветви — switch (PannerDetails->Mode)
221         Ветка EPannerMode::Surround
222         Ветка EPannerMode::PolarSurround
223           Записывает в OutValue значение PannerDetails->Detail.EdgeProximity
228 Возвращает OutValue
```

<a id="sym-657084"></a>

## FPannerDetailsCustomization::OnFloatValueChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 231 · function

```
void FPannerDetailsCustomization::OnFloatValueChanged(float NewValue,FName PropertyName)
```

AST · строки 231–259

```
233 Если (FPannerDetails* PannerDetails = GetPannerDetailsPtr())
235   Вызывает MyPropertyHandle->NotifyPreChange()
236   Если (PropertyName == PanName)
238     Выбор ветви — switch (PannerDetails->Mode)
240       Ветка EPannerMode::LegacyStereo
241       Ветка EPannerMode::Stereo
242       Ветка EPannerMode::Surround
243       Ветка EPannerMode::PolarSurround
244         Записывает в PannerDetails->Detail.Pan значение NewValue
247   Иначе
247     Если (PropertyName == EdgeProximityName)
249       Выбор ветви — switch (PannerDetails->Mode)
251         Ветка EPannerMode::Surround
252         Ветка EPannerMode::PolarSurround
253           Записывает в PannerDetails->Detail.EdgeProximity значение NewValue
256   Вызывает MyPropertyHandle->NotifyPostChange(EPropertyChangeType::Interactive)
257   Вызывает MyPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657085"></a>

## FPannerDetailsCustomization::OnFloatValueCommitted

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 261 · function

```
void FPannerDetailsCustomization::OnFloatValueCommitted(float NewValue,ETextCommit::Type CommitType,FName PropertyName)
```

AST · строки 261–289

```
263 Если (FPannerDetails* PannerDetails = GetPannerDetailsPtr())
265   Вызывает MyPropertyHandle->NotifyPreChange()
266   Если (PropertyName == PanName)
268     Выбор ветви — switch (PannerDetails->Mode)
270       Ветка EPannerMode::LegacyStereo
271       Ветка EPannerMode::Stereo
272       Ветка EPannerMode::Surround
273       Ветка EPannerMode::PolarSurround
274         Записывает в PannerDetails->Detail.Pan значение NewValue
277   Иначе
277     Если (PropertyName == EdgeProximityName)
279       Выбор ветви — switch (PannerDetails->Mode)
281         Ветка EPannerMode::Surround
282         Ветка EPannerMode::PolarSurround
283           Записывает в PannerDetails->Detail.EdgeProximity значение NewValue
286   Вызывает MyPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
287   Вызывает MyPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657086"></a>

## FPannerDetailsCustomization::GetPannerDetailsPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 291 · function

```
FPannerDetails * FPannerDetailsCustomization::GetPannerDetailsPtr()
```

AST · строки 291–294

```
293 Возвращает const_cast<FPannerDetails*>(const_cast<const FPannerDetailsCustomization*>(this)->GetPannerDetailsPtr())
```

<a id="sym-657087"></a>

## FPannerDetailsCustomization::GetPannerDetailsPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.cpp, строка 296 · function

```
const FPannerDetails * FPannerDetailsCustomization::GetPannerDetailsPtr() const
```

AST · строки 296–310

```
298 Если (!MyPropertyHandle.IsValid() || !MyPropertyHandle->IsValidHandle())
300   Возвращает nullptr
302 Объявляет — TArray<UObject*> Objects;
303 Вызывает MyPropertyHandle->GetOuterObjects(Objects)
304 Если (Objects.Num() == 0)
306   Возвращает nullptr
309 Возвращает (FPannerDetails*)(MyPropertyHandle->GetValueBaseAddress((uint8*)(Objects[0])))
```

<a id="sym-657088"></a>

## FPannerDetailsCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FPannerDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPannerDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPannerDetailsCustomization)
```

<a id="sym-657089"></a>

## FPannerDetailsCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 26 · prototype

```
void FPannerDetailsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657071)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-657090"></a>

## FPannerDetailsCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 28 · prototype

```
void FPannerDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657072)

<a id="sym-657091"></a>

## FPannerDetailsCustomization::OnPannerModeEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 33 · prototype

```
void FPannerDetailsCustomization::OnPannerModeEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0658.md#sym-657079)

Комментарий исходника

```
enum dropdown callbacks
```

<a id="sym-657092"></a>

## FPannerDetailsCustomization::OnGetPannerModeEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 34 · prototype

```
int32 FPannerDetailsCustomization::OnGetPannerModeEnumValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657080)

<a id="sym-657093"></a>

## FPannerDetailsCustomization::OnChannelAssignmentEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 36 · prototype

```
void FPannerDetailsCustomization::OnChannelAssignmentEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0658.md#sym-657081)

<a id="sym-657094"></a>

## FPannerDetailsCustomization::OnGetChannelAssignmentEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 37 · prototype

```
int32 FPannerDetailsCustomization::OnGetChannelAssignmentEnumValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657082)

<a id="sym-657095"></a>

## FPannerDetailsCustomization::OnGetFloatValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 40 · prototype

```
TOptional<float> FPannerDetailsCustomization::OnGetFloatValue(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657083)

Комментарий исходника

```
position (float) numeric entry box callbacks
```

<a id="sym-657096"></a>

## FPannerDetailsCustomization::OnFloatValueChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 41 · prototype

```
void FPannerDetailsCustomization::OnFloatValueChanged(float NewValue,FName PropertyName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657084)

<a id="sym-657097"></a>

## FPannerDetailsCustomization::OnFloatValueCommitted

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 42 · prototype

```
void FPannerDetailsCustomization::OnFloatValueCommitted(float NewValue,ETextCommit::Type CommitType,FName PropertyName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657085)

<a id="sym-657098"></a>

## FPannerDetailsCustomization::GetPannerDetailsPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 45 · prototype

```
FPannerDetails * FPannerDetailsCustomization::GetPannerDetailsPtr()
```

[Разбор связанной реализации](symbols-0658.md#sym-657086)

Комментарий исходника

```
get the underlying FPannerDetails as a ptr
```

<a id="sym-657099"></a>

## FPannerDetailsCustomization::GetPannerDetailsPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PannerDetailsCustomization.h, строка 46 · prototype

```
const FPannerDetails * FPannerDetailsCustomization::GetPannerDetailsPtr() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657087)

<a id="sym-657100"></a>

## FPitchShifterConfigCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterConfigCustomization.cpp, строка 20 · function

```
void FPitchShifterConfigCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–47

```
23 Вызывает DetailBuilder.EditCategory(UStretcherAndPitchShifterFactoryConfig::StaticClass()->GetFName(), FText::GetEmpty(), ECategoryPriority::Important)
26 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Pitch Shifter Configuration"));
27 Цикл — for (TObjectIterator<UStretcherAndPitchShifterConfig> SettingsIt(RF_NoFlags); SettingsIt; ++SettingsIt)
29   Если (UStretcherAndPitchShifterConfig* Settings = *SettingsIt)
32     Если (Settings->HasAnyFlags(RF_ClassDefaultObject) && !Settings->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
34       Объявляет — IDetailPropertyRow* Row = CategoryBuilder.AddExternalObjects({ Settings }, EPropertyLocation::Default, FAddPropertyParams().UniqueId(Settings->GetClass()->GetFName()));
35       Если (Row)
38         Операция — Row->CustomWidget() .NameContent() [ SNew(STextBlock).Text(Settings->GetClass()->GetDisplayNameText()) ]
```

<a id="sym-657101"></a>

## FPitchShifterConfigCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterConfigCustomization.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FPitchShifterConfigCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPitchShifterConfigCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPitchShifterConfigCustomization)
```

<a id="sym-657102"></a>

## FPitchShifterConfigCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterConfigCustomization.h, строка 26 · prototype

```
void FPitchShifterConfigCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0658.md#sym-657100)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-657103"></a>

## FPitchShifterNameCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.cpp, строка 19 · function

```
void FPitchShifterNameCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–40

```
21 Записывает в PitchShifterNameValuePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPitchShifterName, Name))
23 Объявляет — FPropertyComboBoxArgs ComboArgs(PitchShifterNameValuePropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FPitchShifterNameCustomization::OnGetStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FPitchShifterNameCustomization::OnGetValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &FPitchShifterNameCustomization::OnValueStringSelected) );
28 Записывает в ComboArgs.ShowSearchForItemCount значение 1
30 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), FText::GetEmpty()) ] .ValueContent() .MaxDesiredWidth(0.0f) // don't constrain the combo button width [ PropertyCustomizationHelpers::MakePropertyComboBox(ComboArgs) ]
```

<a id="sym-657104"></a>

## FPitchShifterNameCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.cpp, строка 42 · function

```
void FPitchShifterNameCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 42–45

```
43 Пустое тело функции.
```

<a id="sym-657105"></a>

## FPitchShifterNameCustomization::OnValueStringSelected

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.cpp, строка 47 · function

```
void FPitchShifterNameCustomization::OnValueStringSelected(const FString & SelectedString)
```

AST · строки 47–53

```
49 Если (!PitchShifterNameValuePropertyHandle.IsValid() || !PitchShifterNameValuePropertyHandle->IsValidHandle())
50   Завершает вызов без значения
52 Вызывает PitchShifterNameValuePropertyHandle->SetValue(FName(SelectedString))
```

<a id="sym-657106"></a>

## FPitchShifterNameCustomization::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.cpp, строка 55 · function

```
void FPitchShifterNameCustomization::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 55–62

```
57 Перебор — for (FName Name : IStretcherAndPitchShifterFactory::GetAllRegisteredFactoryNames())
59   Вызывает OutStrings.Add(MakeShared<FString>(Name.ToString()))
60   Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-657107"></a>

## FPitchShifterNameCustomization::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.cpp, строка 64 · function

```
FString FPitchShifterNameCustomization::OnGetValueString() const
```

AST · строки 64–83

```
66 Если (!PitchShifterNameValuePropertyHandle.IsValid() || !PitchShifterNameValuePropertyHandle->IsValidHandle())
67   Возвращает LOCTEXT("PitchShifterName_None", "INVALID").ToString()
69 Объявляет — FName Name;
70 Объявляет — const FPropertyAccess::Result RowResult = PitchShifterNameValuePropertyHandle->GetValue(Name);
71 Если (RowResult == FPropertyAccess::Success)
73   Возвращает Name.ToString()
75 Иначе
75   Если (RowResult == FPropertyAccess::Fail)
77     Возвращает LOCTEXT("PitchShifterName_None", "INVALID").ToString()
79   Иначе
81     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-657108"></a>

## FPitchShifterNameCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 20 · function

```
TSharedRef<IPropertyTypeCustomization> FPitchShifterNameCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPitchShifterNameCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает MakeShareable(new FPitchShifterNameCustomization)
```

<a id="sym-657109"></a>

## FPitchShifterNameCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 26 · prototype

```
void FPitchShifterNameCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657103)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-657110"></a>

## FPitchShifterNameCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 28 · prototype

```
void FPitchShifterNameCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657104)

<a id="sym-657111"></a>

## FPitchShifterNameCustomization::OnGetStrings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 33 · prototype

```
void FPitchShifterNameCustomization::OnGetStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657106)

Комментарий исходника

```
Get list of all rows
```

<a id="sym-657112"></a>

## FPitchShifterNameCustomization::OnGetValueString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 36 · prototype

```
FString FPitchShifterNameCustomization::OnGetValueString() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657107)

Комментарий исходника

```
Gets currently selected row display string
```

<a id="sym-657113"></a>

## FPitchShifterNameCustomization::OnValueStringSelected

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/PitchShifterNameCustomization.h, строка 38 · prototype

```
void FPitchShifterNameCustomization::OnValueStringSelected(const FString & SelectedString)
```

[Разбор связанной реализации](symbols-0658.md#sym-657105)

<a id="sym-657114"></a>

## FTypedParameterCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 16 · function

```
void FTypedParameterCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–58

```
18 Записывает в TypedParameterHandle значение PropertyHandle
19 Объявляет — TArray<UObject*> Objects;
20 Вызывает PropertyHandle->GetOuterObjects(Objects)
22 Объявляет — FTypedParameter* TypedParameter = (FTypedParameter*)(PropertyHandle->GetValueBaseAddress((uint8*)(Objects[0])));
23 Вызывает ensure(TypedParameter)
25 Объявляет — EParameterType ParameterType = TypedParameter ? TypedParameter->GetType() : EParameterType::Invalid;
26 Объявляет — UEnum* PropertyTypeEnum = StaticEnum<EParameterType>();
28 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), FText::GetEmpty()) ] .ValueContent() .MinDesiredWidth(300.0f) .MaxDesiredWidth(300.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SEnumComboBox, PropertyTypeEnum) .ContentPadding(FMargin(0.0f, 0.0f)) .CurrentValue(this, &FTypedParameterCustomization::OnGetPropertyTypeEnumValue) .OnEnumSelectionChanged(this, &FTypedParameterCustomization::OnPropertyTypeEnumSelectionChanged) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .VAlign(VAlign_Center) [ SAssignNew(ValueContainerWidget, SHorizontalBox) + SHorizontalBox::Slot() [ CreateTypedValueWidget(ParameterType) ] ] ]
```

<a id="sym-657115"></a>

## FTypedParameterCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 60 · function

```
void FTypedParameterCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> PropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 60–63

```
61 Пустое тело функции.
```

<a id="sym-657116"></a>

## FTypedParameterCustomization::OnPropertyTypeEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 65 · function

```
void FTypedParameterCustomization::OnPropertyTypeEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

AST · строки 65–89

```
67 Если (FTypedParameter* TypedParameter = GetTypedParameterPtr())
69   Объявляет — EParameterType Type = (EParameterType)TypeIndex;
71   Если (Type == TypedParameter->GetType())
73     Завершает вызов без значения
76   Вызывает TypedParameterHandle->NotifyPreChange()
77   Вызывает TypedParameter->SetType(Type)
78   Вызывает TypedParameterHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
79   Вызывает TypedParameterHandle->NotifyFinishedChangingProperties()
80   Если (ValueContainerWidget.IsValid())
82     Вызывает ValueContainerWidget->ClearChildren()
83     Операция — ValueContainerWidget->AddSlot() [ CreateTypedValueWidget(Type) ]
```

<a id="sym-657117"></a>

## FTypedParameterCustomization::OnGetPropertyTypeEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 91 · function

```
int32 FTypedParameterCustomization::OnGetPropertyTypeEnumValue() const
```

AST · строки 91–99

```
93 Если (const FTypedParameter* TypedParameter = GetTypedParameterPtr())
95   Возвращает (int32)TypedParameter->GetType()
98 Возвращает (int32)EParameterType::Invalid
```

<a id="sym-657118"></a>

## FTypedParameterCustomization::GetTypedParameterPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 101 · function

```
const FTypedParameter * FTypedParameterCustomization::GetTypedParameterPtr() const
```

AST · строки 101–115

```
103 Если (!TypedParameterHandle.IsValid() || !TypedParameterHandle->IsValidHandle())
105   Возвращает nullptr
107 Объявляет — TArray<UObject*> Objects;
108 Вызывает TypedParameterHandle->GetOuterObjects(Objects)
109 Если (Objects.Num() == 0)
111   Возвращает nullptr
114 Возвращает (FTypedParameter*)(TypedParameterHandle->GetValueBaseAddress((uint8*)(Objects[0])))
```

<a id="sym-657119"></a>

## FTypedParameterCustomization::GetTypedParameterPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 118 · function

```
FTypedParameter * FTypedParameterCustomization::GetTypedParameterPtr()
```

AST · строки 118–121

```
120 Возвращает const_cast<FTypedParameter*>(const_cast<const FTypedParameterCustomization*>(this)->GetTypedParameterPtr())
```

<a id="sym-657120"></a>

## FTypedParameterCustomization::OnGetCheckedState

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 123 · function

```
ECheckBoxState FTypedParameterCustomization::OnGetCheckedState() const
```

AST · строки 123–133

```
125 Если (const FTypedParameter* TypedParameter = GetTypedParameterPtr())
127   Если (TypedParameter->IsType(EParameterType::Bool))
129     Возвращает TypedParameter->GetValue<bool>() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
132 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-657121"></a>

## FTypedParameterCustomization::OnCheckedStateChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 135 · function

```
void FTypedParameterCustomization::OnCheckedStateChanged(ECheckBoxState State)
```

AST · строки 135–145

```
137 Если (FTypedParameter* TypedParameter = GetTypedParameterPtr())
139   Вызывает TypedParameterHandle->NotifyPreChange()
140   Объявляет — bool Value = State == ECheckBoxState::Checked ? true : false;
141   Вызывает TypedParameter->SetValue<bool>(Value)
142   Вызывает TypedParameterHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
143   Вызывает TypedParameterHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657122"></a>

## FTypedParameterCustomization::OnGetTextValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 147 · function

```
FText FTypedParameterCustomization::OnGetTextValue() const
```

AST · строки 147–162

```
149 Если (const FTypedParameter* TypedParameter = GetTypedParameterPtr())
151   Если (TypedParameter->IsType(EParameterType::String))
153     Возвращает FText::FromString(TypedParameter->GetValue<FString>())
155   Иначе
155     Если (TypedParameter->IsType(EParameterType::Name))
157       Возвращает FText::FromString(TypedParameter->GetValue<FName>().ToString())
161 Возвращает FText::FromString(TEXT("INVALID DATA"))
```

<a id="sym-657123"></a>

## FTypedParameterCustomization::OnTextComitted

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 164 · function

```
void FTypedParameterCustomization::OnTextComitted(const FText & InText,ETextCommit::Type TextCommit)
```

AST · строки 164–183

```
166 Если (FTypedParameter* TypedParameter = GetTypedParameterPtr())
168   Если (TypedParameter->IsType(EParameterType::String))
170     Вызывает TypedParameterHandle->NotifyPreChange()
171     Вызывает TypedParameter->SetValue<FString>(InText.ToString())
172     Вызывает TypedParameterHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
173     Вызывает TypedParameterHandle->NotifyFinishedChangingProperties()
175   Иначе
175     Если (TypedParameter->IsType(EParameterType::Name))
177       Вызывает TypedParameterHandle->NotifyPreChange()
178       Вызывает TypedParameter->SetValue<FName>(FName(InText.ToString()))
179       Вызывает TypedParameterHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
180       Вызывает TypedParameterHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657124"></a>

## FTypedParameterCustomization::CreateTypedValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.cpp, строка 185 · function

```
TSharedRef<SWidget> FTypedParameterCustomization::CreateTypedValueWidget(EParameterType Type)
```

AST · строки 185–224

```
187 Выбор ветви — switch (Type)
189   Ветка EParameterType::Bool
190     Возвращает SNew(SCheckBox) .IsChecked(this, &FTypedParameterCustomization::OnGetCheckedState) .OnCheckStateChanged(this, &FTypedParameterCustomization::OnCheckedStateChanged)
193   Ветка EParameterType::Double
194     Возвращает CreateNumericValueWidget<double>()
195   Ветка EParameterType::Float
196     Возвращает CreateNumericValueWidget<float>()
197   Ветка EParameterType::Int8
198     Возвращает CreateNumericValueWidget<int8>()
199   Ветка EParameterType::Int16
200     Возвращает CreateNumericValueWidget<int16>()
201   Ветка EParameterType::Int32
202     Возвращает CreateNumericValueWidget<int32>()
203   Ветка EParameterType::Int64
204     Возвращает CreateNumericValueWidget<int64>()
205   Ветка EParameterType::UInt8
206     Возвращает CreateNumericValueWidget<uint8>()
207   Ветка EParameterType::UInt16
208     Возвращает CreateNumericValueWidget<uint16>()
209   Ветка EParameterType::UInt32
210     Возвращает CreateNumericValueWidget<uint32>()
211   Ветка EParameterType::UInt64
212     Возвращает CreateNumericValueWidget<uint64>()
213   Ветка EParameterType::Name
214     Возвращает SNew(SEditableTextBox) .Text(this, &FTypedParameterCustomization::OnGetTextValue) .OnTextCommitted(this, &FTypedParameterCustomization::OnTextComitted)
217   Ветка EParameterType::String
218     Возвращает SNew(SEditableTextBox) .Text(this, &FTypedParameterCustomization::OnGetTextValue) .OnTextCommitted(this, &FTypedParameterCustomization::OnTextComitted)
221   Ветка default
222     Возвращает CreateNumericValueWidget<uint32>()
```

<a id="sym-657125"></a>

## FTypedParameterCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FTypedParameterCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTypedParameterCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FTypedParameterCustomization)
```

<a id="sym-657126"></a>

## FTypedParameterCustomization::CustomizeHeader

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 25 · prototype

```
void FTypedParameterCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657114)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-657127"></a>

## FTypedParameterCustomization::CustomizeChildren

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 27 · prototype

```
void FTypedParameterCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0658.md#sym-657115)

<a id="sym-657128"></a>

## FTypedParameterCustomization::OnPropertyTypeEnumSelectionChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 32 · prototype

```
void FTypedParameterCustomization::OnPropertyTypeEnumSelectionChanged(int32 TypeIndex,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0658.md#sym-657116)

Комментарий исходника

```
enum dropdown callbacks
```

<a id="sym-657129"></a>

## FTypedParameterCustomization::OnGetPropertyTypeEnumValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 33 · prototype

```
int32 FTypedParameterCustomization::OnGetPropertyTypeEnumValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657117)

<a id="sym-657130"></a>

## FTypedParameterCustomization::CreateTypedValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 36 · prototype

```
TSharedRef<class SWidget> FTypedParameterCustomization::CreateTypedValueWidget(EParameterType Type)
```

[Разбор связанной реализации](symbols-0658.md#sym-657124)

Комментарий исходника

```
creates the actual value widget based on the parameter type
```

<a id="sym-657131"></a>

## FTypedParameterCustomization::GetTypedParameterPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 39 · prototype

```
FTypedParameter * FTypedParameterCustomization::GetTypedParameterPtr()
```

[Разбор связанной реализации](symbols-0658.md#sym-657119)

Комментарий исходника

```
get the underlying FTypedParemeter as a ptr
```

<a id="sym-657132"></a>

## FTypedParameterCustomization::GetTypedParameterPtr

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 40 · prototype

```
const FTypedParameter * FTypedParameterCustomization::GetTypedParameterPtr() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657118)

<a id="sym-657133"></a>

## FTypedParameterCustomization::OnGetNumericValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 44 · function

```
TOptional<T> FTypedParameterCustomization::OnGetNumericValue() const
```

AST · строки 44–56

```
46 Объявляет — TOptional<T> OutValue;
47 Если (const FTypedParameter* TypedParameter = GetTypedParameterPtr())
49   Если (TypedParameter->IsType<T>())
51     Записывает в OutValue значение TypedParameter->GetValue<T>()
55 Возвращает OutValue
```

<a id="sym-657134"></a>

## FTypedParameterCustomization::OnNumericValueChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 59 · function

```
void FTypedParameterCustomization::OnNumericValueChanged(T NewValue)
```

AST · строки 59–65

```
61 Если (FTypedParameter* TypedParameter = GetTypedParameterPtr())
```

<a id="sym-657135"></a>

## FTypedParameterCustomization::OnNumericValueCommitted

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 68 · function

```
void FTypedParameterCustomization::OnNumericValueCommitted(T NewValue,ETextCommit::Type CommitType)
```

AST · строки 68–77

```
70 Если (FTypedParameter* TypedParameter = GetTypedParameterPtr())
72   Вызывает TypedParameterHandle->NotifyPreChange()
73   Вызывает TypedParameter->SetValue<T>(NewValue)
74   Вызывает TypedParameterHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
75   Вызывает TypedParameterHandle->NotifyFinishedChangingProperties()
```

<a id="sym-657136"></a>

## FTypedParameterCustomization::CreateNumericValueWidget

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 82 · function

```
TSharedRef<SWidget> FTypedParameterCustomization::CreateNumericValueWidget()
```

AST · строки 82–88

```
84 Возвращает SNew(SNumericEntryBox<T>) .Value(this, &FTypedParameterCustomization::OnGetNumericValue) .OnValueChanged(this, &FTypedParameterCustomization::OnNumericValueChanged) .OnValueCommitted(this, &FTypedParameterCustomization::OnNumericValueCommitted)
```

<a id="sym-657137"></a>

## FTypedParameterCustomization::OnGetCheckedState

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 91 · prototype

```
ECheckBoxState FTypedParameterCustomization::OnGetCheckedState() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657120)

Комментарий исходника

```
check box widget callbacks
```

<a id="sym-657138"></a>

## FTypedParameterCustomization::OnCheckedStateChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 92 · prototype

```
void FTypedParameterCustomization::OnCheckedStateChanged(ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0658.md#sym-657121)

<a id="sym-657139"></a>

## FTypedParameterCustomization::OnGetTextValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 95 · prototype

```
FText FTypedParameterCustomization::OnGetTextValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657122)

Комментарий исходника

```
Text Box widget callbacks for FName and FString value types
```

<a id="sym-657140"></a>

## FTypedParameterCustomization::OnTextComitted

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Customization/TypedParameterCustomization.h, строка 96 · prototype

```
void FTypedParameterCustomization::OnTextComitted(const FText & InText,ETextCommit::Type TextCommit)
```

[Разбор связанной реализации](symbols-0658.md#sym-657123)

<a id="sym-657141"></a>

## FParseNode::ToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 47 · function

```
void FParseNode::ToJson(FString & OutJson) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает unimplemented()
```

<a id="sym-657142"></a>

## FParseNode::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 49 · prototype

```
Type FParseNode::GetType() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-657143"></a>

## FParseNode::~FParseNode

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 51 · function

```
FParseNode::~FParseNode()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-657144"></a>

## FNode_Token::FNode_Token

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 58 · function

```
FNode_Token::FNode_Token(const FString & InToken)
```

AST · строки 58–58

```
58 Инициализирует — : Token(InToken)
58 Пустое тело функции.
```

<a id="sym-657145"></a>

## FNode_Token::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 59 · function

```
Type FNode_Token::GetType() const
```

AST · строки 59–59

```
59 Возвращает Type_Token
```

<a id="sym-657146"></a>

## FNode_Token::ToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 61 · function

```
void FNode_Token::ToJson(FString & OutJson) const
```

AST · строки 61–64

```
63 Обновляет OutJson операцией += с Token
```

<a id="sym-657147"></a>

## FNode_Token::GetTokenString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 66 · function

```
const FString & FNode_Token::GetTokenString() const
```

Границы Ctags · строки 66–66

```
66 Возвращает Token
```

<a id="sym-657148"></a>

## FNode_Pair::FNode_Pair

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 76 · function

```
FNode_Pair::FNode_Pair(TSharedPtr<FNode_Token> InKey,TSharedPtr<FParseNode> InValue)
```

AST · строки 76–77

```
77 Инициализирует — : Key(InKey), Value(InValue)
77 Пустое тело функции.
```

<a id="sym-657149"></a>

## FNode_Pair::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 79 · function

```
Type FNode_Pair::GetType() const
```

AST · строки 79–79

```
79 Возвращает Type_Pair
```

<a id="sym-657150"></a>

## FNode_Pair::ToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 81 · function

```
void FNode_Pair::ToJson(FString & OutJson) const
```

AST · строки 81–88

```
83 Обновляет OutJson операцией += с '"'
84 Вызывает Key->ToJson(OutJson)
85 Обновляет OutJson операцией += с '"'
86 Обновляет OutJson операцией += с ':'
87 Вызывает Value->ToJson(OutJson)
```

<a id="sym-657151"></a>

## FNode_Pair::GetKeyString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 90 · function

```
const FString & FNode_Pair::GetKeyString() const
```

Возвращает результат Key->GetTokenString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает Key->GetTokenString()
```

<a id="sym-657152"></a>

## FNode_Pair::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 92 · function

```
TSharedPtr<FParseNode> FNode_Pair::GetValue()
```

AST · строки 92–92

```
92 Возвращает Value
```

<a id="sym-657153"></a>

## FNode_Object::FNode_Object

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 102 · function

```
FNode_Object::FNode_Object()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-657154"></a>

## FNode_Object::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 104 · function

```
Type FNode_Object::GetType() const
```

AST · строки 104–104

```
104 Возвращает Type_Object
```

<a id="sym-657155"></a>

## FNode_Object::Add

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 106 · function

```
void FNode_Object::Add(TSharedPtr<FNode_Pair> Pair)
```

Передаёт управление Pairs.Add с аргументами Pair. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает Pairs.Add(Pair)
```

<a id="sym-657156"></a>

## FNode_Object::ToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 108 · function

```
void FNode_Object::ToJson(FString & OutJson) const
```

AST · строки 108–164

```
112 Объявляет — const FString* LastKey = nullptr;
113 Объявляет — bool HasIdenticalKeys = false;
114 Перебор — for (auto Pair : Pairs)
116   Объявляет — const FString& Key = Pair->GetKeyString();
117   Если (LastKey && Pair->GetKeyString().Equals(*LastKey))
119     Записывает в HasIdenticalKeys значение true
121   Иначе
121     Если (LastKey)
123       Записывает в HasIdenticalKeys значение false
124       Выходит из ближайшего цикла или switch — break;
126   Записывает в LastKey значение &Key
130 Если (HasIdenticalKeys)
132   Обновляет OutJson операцией += с '['
133   Цикл — for (int idx = 0; idx < Pairs.Num(); ++idx)
135     Объявляет — auto Pair = Pairs[idx];
136     Обновляет OutJson операцией += с '{'
137     Вызывает Pair->ToJson(OutJson)
138     Обновляет OutJson операцией += с '}'
139     Если (idx + 1 < Pairs.Num())
140       Обновляет OutJson операцией += с ','
142   Обновляет OutJson операцией += с ']'
144 Иначе
146   Объявляет — TSet<FString> Keys;
147   Обновляет OutJson операцией += с '{'
148   Цикл — for (int idx = 0; idx < Pairs.Num(); ++idx)
150     Объявляет — auto Pair = Pairs[idx];
151     Если (Keys.Contains(Pair->GetKeyString()))
155       Переходит к следующей итерации — continue;
157     Вызывает Keys.Add(Pair->GetKeyString())
158     Вызывает Pair->ToJson(OutJson)
159     Если (idx + 1 < Pairs.Num())
160       Обновляет OutJson операцией += с ','
162   Обновляет OutJson операцией += с '}'
```

<a id="sym-657157"></a>

## FNode_Array::FNode_Array

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 173 · function

```
FNode_Array::FNode_Array()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-657158"></a>

## FNode_Array::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 175 · function

```
Type FNode_Array::GetType() const
```

AST · строки 175–175

```
175 Возвращает Type_Array
```

<a id="sym-657159"></a>

## FNode_Array::Add

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 177 · function

```
void FNode_Array::Add(TSharedPtr<FParseNode> Node)
```

Передаёт управление Values.Add с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает Values.Add(Node)
```

<a id="sym-657160"></a>

## FNode_Array::ToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 179 · function

```
void FNode_Array::ToJson(FString & OutJson) const
```

AST · строки 179–190

```
181 Обновляет OutJson операцией += с '['
182 Цикл — for (int idx = 0; idx < Values.Num(); ++idx)
184   Объявляет — auto Item = Values[idx];
185   Вызывает Item->ToJson(OutJson)
186   Если (idx + 1 < Values.Num())
187     Обновляет OutJson операцией += с ','
189 Обновляет OutJson операцией += с ']'
```

<a id="sym-657161"></a>

## FNode_Open::FNode_Open

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 202 · function

```
FNode_Open::FNode_Open()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-657162"></a>

## FNode_Open::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 203 · function

```
Type FNode_Open::GetType() const
```

AST · строки 203–203

```
203 Возвращает Type_Open
```

<a id="sym-657163"></a>

## FNode_Close::FNode_Close

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 211 · function

```
FNode_Close::FNode_Close()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-657164"></a>

## FNode_Close::GetType

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 212 · function

```
Type FNode_Close::GetType() const
```

AST · строки 212–212

```
212 Возвращает Type_Close
```

<a id="sym-657165"></a>

## FDtaParser::DtaStringToJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 216 · function

```
bool FDtaParser::DtaStringToJsonString(const FString & InDtaString,FString & OutJsonString,FString & OutErrorMessage)
```

AST · строки 216–237

```
218 Объявляет — TArray<FString> Tokens;
219 Объявляет — FParseContext Context;
220 Если (!Tokenize(InDtaString, Tokens, Context))
222   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("DtaTokenizerError", "Error parsing DTA at {0} - {1}"), FText::FromString(FString::Printf(TEXT("(%d, %d): \'%c\'"), Context.LineIdx + 1, Context.CharIdx + 1, Context.CurrentChar)), FText::FromString(Context.GetErrorAsString())).ToString()
225   Возвращает false
228 Объявляет — FString ParseError;
229 Если (!ParseToJson(Tokens, OutJsonString, ParseError))
231   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("DtaParserError", "Error parsing DTA: {0}"), FText::FromString(ParseError)).ToString()
233   Возвращает false
236 Возвращает true
```

<a id="sym-657166"></a>

## FDtaParser::ParseToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 239 · function

```
bool FDtaParser::ParseToJson(const TArray<FString> & Tokens,FString & OutJsonString,FString & OutErrorMessage)
```

AST · строки 239–413

```
241 Объявляет — TArray<TSharedPtr<FParseNode>> Stack;
242 Цикл — for (int idx = 0; idx < Tokens.Num(); ++idx)
244   Объявляет — const FString& Token_0 = Tokens[idx];
246   Если (Token_0[0] == '(')
248     Вызывает Stack.Add(MakeShared<FNode_Open>())
250   Иначе
250     Если (Token_0[0] == ')')
252       Объявляет — TArray<TSharedPtr<FParseNode>> TempStack;
254       Цикл с условием — while (!Stack.IsEmpty() && Stack.Last()->GetType() != FParseNode::Type_Open)
256         Вызывает TempStack.Add(Stack.Pop())
260       Если (!ensure(Stack.Num() > 0))
262         Записывает в OutErrorMessage значение LOCTEXT("DtaParserError_UnmatchedCloseParen", "Unmatched closing parenthesis").ToString()
263         Возвращает false
267       Вызывает Stack.Pop()
269       Если (TempStack.Num() == 0)
271         Записывает в OutErrorMessage значение LOCTEXT("DtaParserError_EmptyParens", "Empty parentheses \"()\" are not valid DTA").ToString()
272         Возвращает false
276       Если (TempStack.Last()->GetType() == FParseNode::Type_Pair)
278         Объявляет — TSharedPtr<FNode_Object> NewDict = MakeShared<FNode_Object>();
279         Цикл с условием — while (TempStack.Num())
281           Объявляет — TSharedPtr<FParseNode> Node = TempStack.Pop();
282           Объявляет — TSharedPtr<FNode_Pair> Pair = StaticCastSharedPtr<FNode_Pair>(Node);
283           Вызывает check(Pair)
284           Вызывает NewDict->Add(Pair)
287         Вызывает Stack.Add(NewDict)
289       Иначе
289         Если (TempStack.Num() > 2)
291           Объявляет — TSharedPtr<FNode_Token> Key = StaticCastSharedPtr<FNode_Token>((TempStack.Pop()));
292           Вызывает check(Key)
294           Объявляет — TSharedPtr<FParseNode> NewValue;
295           Если (TempStack.Last()->GetType() == FParseNode::Type_Pair)
297             Объявляет — TSharedPtr<FNode_Object> NewDict = MakeShared<FNode_Object>();
298             Цикл с условием — while (TempStack.Num())
300               Объявляет — TSharedPtr<FParseNode> Node = TempStack.Pop();
301               Объявляет — TSharedPtr<FNode_Pair> Pair = StaticCastSharedPtr<FNode_Pair>(Node);
302               Вызывает check(Pair)
303               Вызывает NewDict->Add(Pair)
306             Записывает в NewValue значение NewDict
308           Иначе
310             Объявляет — TSharedPtr<FNode_Array> NewArray = MakeShared<FNode_Array>();
312             Цикл с условием — while (TempStack.Num())
314               Объявляет — TSharedPtr<FParseNode> Node = TempStack.Pop();
315               Вызывает NewArray->Add(Node)
318             Записывает в NewValue значение NewArray
321           Вызывает check(NewValue)
322           Объявляет — TSharedPtr<FNode_Pair> NewPair = MakeShared<FNode_Pair>(Key, NewValue);
323           Вызывает Stack.Add(NewPair)
325         Иначе
325           Если (TempStack.Num() == 2)
327             Объявляет — TSharedPtr<FNode_Token> Key = StaticCastSharedPtr<FNode_Token>(TempStack.Pop());
328             Вызывает check(Key)
330             Объявляет — TSharedPtr<FParseNode> Value;
331             Если (TempStack.Last()->GetType() == FParseNode::Type_Pair)
333               Объявляет — TSharedPtr<FNode_Pair> Pair = StaticCastSharedPtr<FNode_Pair>(TempStack.Pop());
334               Объявляет — TSharedPtr<FNode_Object> NewDict = MakeShared<FNode_Object>();
335               Вызывает NewDict->Add(Pair)
336               Записывает в Value значение NewDict
338             Иначе
340               Записывает в Value значение TempStack.Pop()
343             Объявляет — TSharedPtr<FNode_Pair> NewPair = MakeShared<FNode_Pair>(Key, Value);
344             Вызывает Stack.Add(NewPair)
346           Иначе
348             Записывает в OutErrorMessage значение LOCTEXT("DtaParserError_SingleToken", "Expected a key-value pair but found a single token in parentheses").ToString()
349             Возвращает false
352     Иначе
354       Объявляет — TSharedPtr<FNode_Token> NewToken = MakeShared<FNode_Token>(Token_0);
355       Вызывает Stack.Add(NewToken)
359 Если (Stack.Num() == 0)
361   Записывает в OutJsonString значение TEXT("{}")
362   Возвращает true
369 Объявляет — bool bAllPairs = true;
370 Перебор — for (const auto& Node : Stack)
372   Если (Node->GetType() == FParseNode::Type_Token)
374     Записывает в OutErrorMessage значение LOCTEXT("DtaParserError_BareToken", "Unexpected token outside of parentheses").ToString()
375     Возвращает false
378   Если (Node->GetType() != FParseNode::Type_Pair)
380     Записывает в bAllPairs значение false
384 Если (bAllPairs)
387   Объявляет — TSharedPtr<FNode_Object> RootObject = MakeShared<FNode_Object>();
388   Цикл с условием — while (Stack.Num())
390     Объявляет — TSharedPtr<FNode_Pair> Pair = StaticCastSharedPtr<FNode_Pair>(Stack.Pop());
391     Вызывает check(Pair)
392     Вызывает RootObject->Add(Pair)
394   Вызывает RootObject->ToJson(OutJsonString)
396 Иначе
396   Если (Stack.Num() == 1)
399     Вызывает Stack[0]->ToJson(OutJsonString)
401   Иначе
404     Объявляет — TSharedPtr<FNode_Array> RootArray = MakeShared<FNode_Array>();
405     Перебор — for (const auto& Node : Stack)
407       Вызывает RootArray->Add(Node)
409     Вызывает RootArray->ToJson(OutJsonString)
412 Возвращает true
```

<a id="sym-657167"></a>

## FDtaParser::FParseContext::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 415 · function

```
void FDtaParser::FParseContext::Reset()
```

Границы Ctags · строки 415–421

```
417 Записывает в LineIdx значение 0
418 Записывает в CharIdx значение 0
419 Записывает в CurrentChar значение '\0'
420 Записывает в PrevChar значение '\0'
```

<a id="sym-657168"></a>

## FDtaParser::FParseContext::GetErrorAsString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 423 · function

```
FString FDtaParser::FParseContext::GetErrorAsString() const
```

Границы Ctags · строки 423–434

```
425 Выбор ветви — switch (Error)
427   Ветка ParenthesisMismatch
428     Возвращает LOCTEXT("DtaParserError_ParenMismatch", "Paranthesis Mismatch").ToString()
429   Ветка UnexpectedEndOfFile
430     Возвращает LOCTEXT("DtaParserError_UnexpectedEOF", "Unexpected End Of File").ToString()
431   Ветка default
432     Возвращает LOCTEXT("DtaParserError_Unexpected", "Unexpected Error").ToString()
```

<a id="sym-657169"></a>

## FDtaParser::Tokenize

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.cpp, строка 437 · function

```
bool FDtaParser::Tokenize(const FString & InDtaString,TArray<FString> & OutTokens,FParseContext & OutContext)
```

AST · строки 437–531

```
439 Вызывает OutTokens.Reset()
440 Вызывает OutContext.Reset()
442 Объявляет — static const int kSlack = 10;
443 Объявляет — FString Token;
444 Вызывает Token.Empty(kSlack)
446 Объявляет — int Num = InDtaString.Len();
447 Объявляет — bool IsInCommentSection = false;
448 Объявляет — int OpenParenCount = 0;
449 Цикл — for (int Pos = 0; Pos < Num; ++Pos, ++OutContext.CharIdx)
451   Записывает в OutContext.PrevChar значение OutContext.CurrentChar
452   Записывает в OutContext.CurrentChar значение InDtaString[Pos]
454   Если (OutContext.CurrentChar == '\n')
456     Операция — ++OutContext.LineIdx
457     Записывает в OutContext.CharIdx значение 0
460   Если (IsInCommentSection)
463     Если (OutContext.CurrentChar == '\n')
465       Записывает в IsInCommentSection значение false
468   Иначе
468     Если (OutContext.CurrentChar == ';')
474       Записывает в IsInCommentSection значение true
476       Если (!Token.IsEmpty())
478         Вызывает OutTokens.Add(Token)
481       Вызывает Token.Empty(kSlack)
482       Переходит к следующей итерации — continue;
484     Иначе
484       Если (FChar::IsWhitespace(OutContext.CurrentChar))
486         Если (!Token.IsEmpty())
488           Вызывает OutTokens.Add(Token)
489           Вызывает Token.Empty(kSlack)
491         Переходит к следующей итерации — continue;
493       Иначе
493         Если (OutContext.CurrentChar == '(' || OutContext.CurrentChar == ')')
495           Если (!Token.IsEmpty())
497             Вызывает OutTokens.Add(Token)
498             Вызывает Token.Empty(kSlack)
501           Если (OutContext.CurrentChar == '(')
503             Операция — ++OpenParenCount
505           Иначе
507             Операция — --OpenParenCount
510           Если (OpenParenCount < 0)
512             Записывает в OutContext.Error значение FParseContext::ParenthesisMismatch
513             Возвращает false
516           Вызывает OutTokens.Add(FString::Chr(OutContext.CurrentChar))
518         Иначе
520           Обновляет Token операцией += с OutContext.CurrentChar
524 Если (OpenParenCount > 0)
526   Записывает в OutContext.Error значение FParseContext::UnexpectedEndOfFile
527   Возвращает false
530 Возвращает true
```

<a id="sym-657170"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDtaParser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657171"></a>

## FDtaParser::DtaStringToJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 15 · prototype

```
UE_API bool FDtaParser::DtaStringToJsonString(const FString & InDtaString,FString & OutJsonString,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0658.md#sym-657165)

<a id="sym-657172"></a>

## FDtaParser::FParseContext::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 42 · prototype

```
void FDtaParser::FParseContext::Reset()
```

[Разбор связанной реализации](symbols-0658.md#sym-657167)

<a id="sym-657173"></a>

## FDtaParser::FParseContext::GetErrorAsString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 44 · prototype

```
FString FDtaParser::FParseContext::GetErrorAsString() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657168)

<a id="sym-657174"></a>

## FDtaParser::Tokenize

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 47 · prototype

```
bool FDtaParser::Tokenize(const FString & InDtaString,TArray<FString> & OutTokens,FParseContext & OutContext)
```

[Разбор связанной реализации](symbols-0658.md#sym-657169)

<a id="sym-657175"></a>

## FDtaParser::ParseToJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Dta/DtaParser.h, строка 48 · prototype

```
bool FDtaParser::ParseToJson(const TArray<FString> & Tokens,FString & OutString,FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0658.md#sym-657166)

<a id="sym-657176"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 30 · function

```
DEFINE_LOG_CATEGORY(LogFusionPatchAssetFactory)
```

Границы Ctags · строки 30–40

```
34 Записывает в SupportedClass значение UFusionPatch::StaticClass()
35 Вызывает Formats.Add(TEXT("fusion;Fusion Patch"))
36 Записывает в bText значение true
37 Записывает в bCreateNew значение false
38 Записывает в bEditorImport значение true
39 Записывает в ImportPriority значение DefaultImportPriority + 20
```

<a id="sym-657177"></a>

## UFusionPatchAssetFactory::FactoryCanImport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 42 · function

```
bool UFusionPatchAssetFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-657178"></a>

## UFusionPatchAssetFactory::CanReimport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 47 · function

```
bool UFusionPatchAssetFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 47–66

```
49 Если (UFusionPatch* FusionPatch = Cast<UFusionPatch>(Obj))
53   Если (!PreferredReimportPath.IsEmpty() && !IsSupportedFileExtension(PreferredReimportPath))
55     Вызывает UE_LOGF(LogFusionPatchAssetFactory, Warning, "%ls: Failed to reimport with new file. Invalid extension: %ls", *FusionPatch->GetPathName(), *FPaths::GetExtension(PreferredReimportPath))
56     Возвращает false
59   Если (FusionPatch->AssetImportData)
61     Вызывает FusionPatch->AssetImportData->ExtractFilenames(OutFilenames)
63   Возвращает true
65 Возвращает false
```

<a id="sym-657179"></a>

## UFusionPatchAssetFactory::SetReimportPaths

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 68 · function

```
void UFusionPatchAssetFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 68–75

```
70 Объявляет — UFusionPatch* FusionPatch = Cast<UFusionPatch>(Obj);
71 Если (FusionPatch && ensure(NewReimportPaths.Num() == 1))
73   Вызывает FusionPatch->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-657180"></a>

## UFusionPatchAssetFactory::Reimport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 77 · function

```
EReimportResult::Type UFusionPatchAssetFactory::Reimport(UObject * Obj)
```

AST · строки 77–121

```
79 Объявляет — UFusionPatch* FusionPatch = Cast<UFusionPatch>(Obj);
80 Если (!FusionPatch)
82   Возвращает EReimportResult::Failed
85 Если (!FusionPatch->AssetImportData)
87   Возвращает EReimportResult::Failed
90 Объявляет — const FString Filename = FusionPatch->AssetImportData->GetFirstFilename();
91 Если (!Filename.Len() || IFileManager::Get().FileSize(*Filename) == INDEX_NONE)
93   Возвращает EReimportResult::Failed
96 Объявляет — bool OutCanceled = false;
97 Если (UObject* ImportedObject = ImportObject(FusionPatch->GetClass(), FusionPatch->GetOuter(), *FusionPatch->GetName(), RF_Public | RF_Standalone, Filename, nullptr, OutCanceled))
100   Вызывает ensure(ImportedObject == FusionPatch)
102   Если (FusionPatch->GetOuter())
104     Вызывает FusionPatch->GetOuter()->MarkPackageDirty()
106   Иначе
108     Вызывает FusionPatch->MarkPackageDirty()
110   Возвращает EReimportResult::Succeeded
113 Если (OutCanceled)
115   Вызывает UE_LOGF(LogFusionPatchAssetFactory, Warning, "import canceled")
116   Возвращает EReimportResult::Cancelled
119 Вызывает UE_LOGF(LogFusionPatchAssetFactory, Warning, "import failed")
120 Возвращает EReimportResult::Failed
```

<a id="sym-657181"></a>

## UFusionPatchAssetFactory::CleanUp

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 123 · function

```
void UFusionPatchAssetFactory::CleanUp()
```

AST · строки 123–136

```
125 Записывает в ImportCounter значение 0
126 Записывает в ApplyOptionsToAllImport значение EApplyAllOption::Unset
127 Записывает в ReplaceExistingSamples значение true
130 Объявляет — TArray<UPackage*> PackagesToSave;
131 Вызывает Algo::Transform(ImportedObjects, PackagesToSave, [](const UObject* Object) { return Object->GetPackage(); })
132 Вызывает UEditorLoadingAndSavingUtils::SavePackagesWithDialog(PackagesToSave, true)
133 Вызывает ImportedObjects.Empty()
135 Вызывает UFactory::CleanUp()
```

<a id="sym-657182"></a>

## UFusionPatchAssetFactory::CleanUp::__anon71fbac180102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 131 · function

```
UFusionPatchAssetFactory::CleanUp::__anon71fbac180102(const UObject* Object)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Возвращает Object->GetPackage()
```

<a id="sym-657183"></a>

## UFusionPatchAssetFactory::GetReplaceExistingSamplesResponse

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 139 · function

```
bool UFusionPatchAssetFactory::GetReplaceExistingSamplesResponse(const FString & InName)
```

AST · строки 139–161

```
141 Объявляет — const FText ReplaceExistingTitle = NSLOCTEXT("FusionPatchImporter", "ReplaceExistingSamplesTitle", "Replace Existing Samples");
142 Объявляет — const FText ReplaceExistingMessage = FText::Format(NSLOCTEXT("FusionPatchImporter", "ReplaceExistingSamplesMsg", "You are Reimporting a Fusion Patch with existing samples. Would you like to reimport existing Sound Wave Assets?" "\n\nPatch Name: {0}" "\n\nYes. Reimport existing Samples. *If you made changes to any samples*, you will want to do this." "\n\nNo.  Don't reimport existing Samples. Just reimport the Fusion Patch settings"), FText::FromString(InName));
148 Объявляет — EAppReturnType::Type ReplaceExistingSamplesResponse = UEditorDialogLibrary::ShowMessage(ReplaceExistingTitle, ReplaceExistingMessage, EAppMsgType::YesNo, EAppReturnType::No, EAppMsgCategory::Info);
151 Выбор ветви — switch (ReplaceExistingSamplesResponse)
153   Ветка EAppReturnType::Yes
154     Возвращает true
155   Ветка EAppReturnType::No
156     Возвращает false
157   Ветка default
158     Вызывает ensureMsgf(false, TEXT("Unexpected response! default behavior is to NOT replace existing samples"))
159     Возвращает false
```

<a id="sym-657184"></a>

## UFusionPatchAssetFactory::GetApplyOptionsToAllImportResponse

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 163 · function

```
bool UFusionPatchAssetFactory::GetApplyOptionsToAllImportResponse()
```

AST · строки 163–179

```
165 Объявляет — const FText ReplaceExistingTitle = NSLOCTEXT("FusionPatchImporter", "ApplyOptionsToAllTitle", "Apply Options to All");
166 Объявляет — const FText ReplaceExistingMessage = NSLOCTEXT("FusionPatchImporter", "ApplyOptionsToALlMsg", "Would you like to apply the selected options to all files being imported?");
167 Объявляет — EAppReturnType::Type Response = UEditorDialogLibrary::ShowMessage(ReplaceExistingTitle, ReplaceExistingMessage, EAppMsgType::YesNo, EAppReturnType::No, EAppMsgCategory::Info);
169 Выбор ветви — switch (Response)
171   Ветка EAppReturnType::Yes
172     Возвращает true
173   Ветка EAppReturnType::No
174     Возвращает false
175   Ветка default
176     Вызывает ensureMsgf(false, TEXT("Unexpected response! default behavior is to NOT apply all"))
177     Возвращает false
```

<a id="sym-657185"></a>

## UFusionPatchAssetFactory::UpdateFusionPatchImportNotificationItem

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 182 · function

```
void UFusionPatchAssetFactory::UpdateFusionPatchImportNotificationItem(TSharedPtr<SNotificationItem> InItem,bool bImportSuccessful,FName InName)
```

AST · строки 182–195

```
184 Если (bImportSuccessful)
186   Вызывает InItem->SetCompletionState(SNotificationItem::ECompletionState::CS_Success)
187   Вызывает InItem->SetText(FText::Format(NSLOCTEXT("FusionPatchImporter", "FusionPatchImportProgressNotification_Success", "Successfully imported Fusion Patch asset: {0}"), FText::FromString(InName.ToString())))
189 Иначе
190   Вызывает InItem->SetCompletionState(SNotificationItem::ECompletionState::CS_Fail)
191   Вызывает InItem->SetText(FText::Format(NSLOCTEXT("FusionPatchImporter", "FusionPatchImportProgressNotification_Failure", "Failed to import Fusion Patch: {0}"), FText::FromString(InName.ToString())))
193 Вызывает InItem->SetExpireDuration(0.2f)
194 Вызывает InItem->ExpireAndFadeout()
```

<a id="sym-657186"></a>

## UFusionPatchAssetFactory::FactoryCreateText

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 197 · function

```
UObject * UFusionPatchAssetFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 197–335

```
199 Вызывает AdditionalImportedObjects.Empty()
202 Объявляет — UFusionPatch* FusionPatch = FindObject<UFusionPatch>(InParent, *InName.ToString());
204 Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName());
206 Объявляет — const UFusionPatchImportOptions* ImportOptions = GetDefault<UFusionPatchImportOptions>();
210 Операция — ++ImportCounter
211 Если (ApplyOptionsToAllImport == EApplyAllOption::Unset && ImportCounter > 1)
213   Записывает в ApplyOptionsToAllImport значение GetApplyOptionsToAllImportResponse() ? EApplyAllOption::Yes : EApplyAllOption::No
216 Если (ApplyOptionsToAllImport != EApplyAllOption::Yes)
218   Объявляет — UFusionPatchImportOptions::FArgs Args;
219   Записывает в Args.PatchName значение InName
221   Если (FusionPatch && !FusionPatch->SamplesImportDir.IsEmpty())
223     Записывает в Args.Directory значение FusionPatch->SamplesImportDir
225   Иначе
228     Записывает в Args.Directory значение LongPackagePath / InName.ToString()
231   Объявляет — bool WasOkayPressed = false;
232   Записывает в ImportOptions значение UFusionPatchImportOptions::GetWithDialog(MoveTemp(Args), WasOkayPressed)
233   Если (!WasOkayPressed)
236     Возвращает nullptr
239   Если (!ensure(ImportOptions))
241     Возвращает nullptr
244   Если (Warn->ReceivedUserCancel())
246     Возвращает nullptr
251   Записывает в ReplaceExistingSamples значение FusionPatch != nullptr ? GetReplaceExistingSamplesResponse(InName.ToString()) : true
254 Объявляет — const FString SourceFile = GetCurrentFilename();
255 Объявляет — FString JsonString;
256 Объявляет — const FString DtaString = FString::ConstructFromPtrSize(Buffer, BufferEnd - Buffer);
257 Объявляет — FString DtaErrorMessage;
258 Если (!FDtaParser::DtaStringToJsonString(DtaString, JsonString, DtaErrorMessage))
260   Объявляет — const FText ImportErrorMessage = FText::Format( LOCTEXT("ImportFailed_DtaToJson", "Failed to import asset:\n'{0}'.\nFailed to read .fusion file - data malformed: {1}\n"), FText::FromString(SourceFile), FText::FromString(DtaErrorMessage) );
264   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ImportErrorMessage)
265   Вызывает UE_LOGF(LogFusionPatchAssetFactory, Error, "Failed to import .fusion asset: %ls - %ls", *SourceFile, *DtaErrorMessage)
266   Возвращает nullptr
269 Объявляет — FString ErrorMessage;
270 Объявляет — TSharedPtr<FJsonObject> JsonObj = FJsonImporter::ParseJsonString(JsonString, ErrorMessage);
271 Объявляет — bool bImportSuccessful = false;
272 Если (JsonObj.IsValid())
274   Если (!FusionPatch)
276     Записывает в FusionPatch значение NewObject<UFusionPatch>(InParent, InName, Flags)
280   Объявляет — const FString SourcePath = FPaths::GetPath(SourceFile);
283   Объявляет — FNotificationInfo ImportNotificationInfo(NSLOCTEXT("FusionPatchImporter","FusionPatchImportProgressNotification_InProgress","Importing Fusion Asset(s)..."));
284   Записывает в ImportNotificationInfo.bFireAndForget значение false
285   Объявляет — TSharedPtr<SNotificationItem> ImportNotificationItem;
286   Записывает в ImportNotificationItem значение FSlateNotificationManager::Get().AddNotification(ImportNotificationInfo)
290   Объявляет — FFusionPatchJsonImporter::FImportArgs ImportArgs(InName, SourcePath, LongPackagePath, ImportOptions->SamplesImportDir.Path, ReplaceExistingSamples);
291   Записывает в ImportArgs.SampleLoadingBehavior значение ImportOptions->SampleLoadingBehavior
292   Записывает в ImportArgs.SampleCompressionType значение ImportOptions->SampleCompressionType
294   Объявляет — TArray<FString> ImportErrors;
295   Если (FFusionPatchJsonImporter::TryParseJson(JsonObj, FusionPatch, AdditionalImportedObjects, ImportArgs, ImportErrors))
297     Вызывает UE_LOGF(LogFusionPatchAssetFactory, Log, "Successfully imported FusionPatch asset")
299     Если (ensure(FusionPatch->AssetImportData))
301       Вызывает FusionPatch->AssetImportData->Update(SourceFile)
305     Записывает в FusionPatch->SamplesImportDir значение ImportArgs.SamplesDestPath
307     Записывает в bImportSuccessful значение true
308     Вызывает UpdateFusionPatchImportNotificationItem(ImportNotificationItem, bImportSuccessful, InName)
309     Вызывает ImportedObjects.Append(AdditionalImportedObjects)
310     Вызывает ImportedObjects.Add(FusionPatch)
311     Возвращает FusionPatch
313   Иначе
315     Объявляет — const FText ImportErrorMessage = FText::Format( LOCTEXT("ImportFailed_FusionPatchJsonImporter", "Failed to import asset:\n'{0}'.\nReasons:\n{1}"), FText::FromString(SourceFile), FText::FromString(FString::Printf(TEXT("%s"), *FString::Join(ImportErrors, TEXT("\n")))));
320     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ImportErrorMessage)
321     Вызывает UE_LOGF(LogFusionPatchAssetFactory, Error, "Failed to import fusion patch: %ls", *ImportErrorMessage.ToString())
323     Вызывает UpdateFusionPatchImportNotificationItem(ImportNotificationItem, bImportSuccessful, InName)
327 Иначе
329   Объявляет — const FText ImportErrorMessage = FText::Format(LOCTEXT("ImportFailed_Json", "Failed to import asset:\n'{0}'.\nFailed to read Json:\n{1}"), FText::FromString(SourceFile), FText::FromString(ErrorMessage));
330   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ImportErrorMessage)
331   Вызывает UE_LOGF(LogFusionPatchAssetFactory, Error, "Failed to read json: %ls", *ErrorMessage)
334 Возвращает nullptr
```

<a id="sym-657187"></a>

## UFusionPatchAssetFactory::FactoryCreateNew

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.cpp, строка 337 · function

```
UObject * UFusionPatchAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 337–354

```
339 Объявляет — UFusionPatch* NewAsset = NewObject<UFusionPatch>(InParent, InName, Flags);
341 Если (!NewAsset)
343   Возвращает nullptr
346 Если (CreateOptions)
348   Вызывает NewAsset->UpdateKeyzones(CreateOptions->Keyzones)
349   Вызывает NewAsset->UpdateSettings(CreateOptions->FusionPatchSettings)
350   Записывает в CreateOptions значение nullptr
353 Возвращает NewAsset
```

<a id="sym-657188"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFusionPatchAssetFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657189"></a>

## UFusionPatchAssetFactory::UFusionPatchAssetFactory

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 26 · prototype

```
UE_API UFusionPatchAssetFactory::UFusionPatchAssetFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-657190"></a>

## UFusionPatchAssetFactory::FactoryCanImport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 28 · prototype

```
UE_API bool UFusionPatchAssetFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0658.md#sym-657177)

<a id="sym-657191"></a>

## UFusionPatchAssetFactory::CanReimport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 29 · prototype

```
UE_API bool UFusionPatchAssetFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0658.md#sym-657178)

<a id="sym-657192"></a>

## UFusionPatchAssetFactory::SetReimportPaths

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 30 · prototype

```
UE_API void UFusionPatchAssetFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0658.md#sym-657179)

<a id="sym-657193"></a>

## UFusionPatchAssetFactory::Reimport

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 31 · prototype

```
UE_API EReimportResult::Type UFusionPatchAssetFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0658.md#sym-657180)

<a id="sym-657194"></a>

## UFusionPatchAssetFactory::CleanUp

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 32 · prototype

```
UE_API void UFusionPatchAssetFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0658.md#sym-657181)

<a id="sym-657195"></a>

## UFusionPatchAssetFactory::FactoryCreateText

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 34 · prototype

```
UE_API UObject * UFusionPatchAssetFactory::FactoryCreateText(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const TCHAR * & Buffer,const TCHAR * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0658.md#sym-657186)

<a id="sym-657196"></a>

## UFusionPatchAssetFactory::FactoryCreateNew

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 35 · prototype

```
UE_API UObject * UFusionPatchAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0658.md#sym-657187)

<a id="sym-657197"></a>

## UFusionPatchAssetFactory::GetReplaceExistingSamplesResponse

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 40 · prototype

```
UE_API bool UFusionPatchAssetFactory::GetReplaceExistingSamplesResponse(const FString & InName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657183)

<a id="sym-657198"></a>

## UFusionPatchAssetFactory::GetApplyOptionsToAllImportResponse

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 41 · prototype

```
UE_API bool UFusionPatchAssetFactory::GetApplyOptionsToAllImportResponse()
```

[Разбор связанной реализации](symbols-0658.md#sym-657184)

<a id="sym-657199"></a>

## UFusionPatchAssetFactory::UpdateFusionPatchImportNotificationItem

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchAssetFactory.h, строка 55 · prototype

```
UE_API void UFusionPatchAssetFactory::UpdateFusionPatchImportNotificationItem(TSharedPtr<SNotificationItem> InItem,bool bImportSuccessful,FName InName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657185)

<a id="sym-657200"></a>

## FMidiScale::FMidiScale

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 16 · function

```
FMidiScale::FMidiScale(TArray<int8> & InNotes)
```

AST · строки 16–19

```
17 Инициализирует — : Notes(InNotes)
18 Пустое тело функции.
```

<a id="sym-657201"></a>

## FMidiScale::FMidiScale

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 21 · function

```
FMidiScale::FMidiScale(TArray<int8> && InNotes)
```

AST · строки 21–24

```
22 Инициализирует — : Notes(MoveTemp(InNotes))
23 Пустое тело функции.
```

<a id="sym-657202"></a>

## FMidiScale::operator []

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 26 · function

```
int8 FMidiScale::operator [](int32 Idx) const
```

AST · строки 26–31

```
28 Объявляет — int32 NoteIdx = Idx % Notes.Num();
29 Объявляет — int32 OctaveIdx = Idx / Notes.Num();
30 Возвращает Notes[NoteIdx] + (OctaveIdx * 12)
```

<a id="sym-657203"></a>

## FMidiScale::NumNotes

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 33 · function

```
int32 FMidiScale::NumNotes() const
```

Возвращает результат Notes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Notes.Num()
```

<a id="sym-657204"></a>

## UFusionPatchImportOptions::GetWithDialog

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 43 · function

```
const UFusionPatchImportOptions * UFusionPatchImportOptions::GetWithDialog(FArgs && Args,bool & OutWasOkayPressed)
```

AST · строки 43–52

```
45 Объявляет — UFusionPatchImportOptions* Options = GetMutableDefault<UFusionPatchImportOptions>();
46 Записывает в Options->SamplesImportDir.Path значение MoveTemp(Args.Directory)
47 Объявляет — FFormatNamedArguments FormatArgs;
48 Вызывает FormatArgs.Add(TEXT("PatchName"), FText::FromName(Args.PatchName))
49 Объявляет — const FText ImportDialogTitle = FText::Format(NSLOCTEXT("FusionPatchImportOptions", "FusionPatchImportOptionsTitle", "Fusion Patch Import Options: {PatchName}"), FormatArgs);
50 Записывает в OutWasOkayPressed значение UEditorDialogLibrary::ShowObjectDetailsView(ImportDialogTitle, Options)
51 Возвращает Options
```

<a id="sym-657205"></a>

## UFusionPatchCreateOptions::GetWithDialog

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 54 · function

```
const UFusionPatchCreateOptions * UFusionPatchCreateOptions::GetWithDialog(FArgs && Args,bool & OutWasOkayPressed)
```

AST · строки 54–75

```
56 Объявляет — UFusionPatchCreateOptions* Options = GetMutableDefault<UFusionPatchCreateOptions>();
57 Записывает в Options->FusionPatchDir.Path значение MoveTemp(Args.Directory)
58 Записывает в Options->AssetName значение MoveTemp(Args.AssetName)
59 Записывает в Options->StagedSoundWaves значение MoveTemp(Args.StagedSoundWaves)
60 Вызывает Options->UpdateKeyzonesWithSettings()
61 Объявляет — const FText ImportDialogTitle = NSLOCTEXT("FusionPatchCreateOptions", "FusionPatchCreateOptionsTitle", "New Fusion Patch Options");
62 Объявляет — FEditorDialogLibraryObjectDetailsViewOptions DialogOptions;
63 Записывает в DialogOptions.bAllowResizing значение true
64 Записывает в OutWasOkayPressed значение UEditorDialogLibrary::ShowObjectDetailsView(ImportDialogTitle, Options, DialogOptions)
65 Вызывает Options->StagedSoundWaves.Empty()
68 Объявляет — FAdsrSettings& VolumeAdsr = Options->FusionPatchSettings.Adsr[0];
69 Записывает в VolumeAdsr.Target значение EAdsrTarget::Volume
70 Записывает в VolumeAdsr.IsEnabled значение true
71 Записывает в VolumeAdsr.SustainLevel значение 1.0f
72 Записывает в VolumeAdsr.Depth значение 1.0f
74 Возвращает Options
```

<a id="sym-657206"></a>

## UFusionPatchCreateOptions::UpdateKeyzonesWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 77 · function

```
void UFusionPatchCreateOptions::UpdateKeyzonesWithSettings()
```

AST · строки 77–163

```
81 Записывает в LockedNotesMask значение ELockedNoteFlag::None
82 Выбор ветви — switch (SortOption)
84   Ветка EFusionPatchKeyzoneSortOption::Lexical
85     Вызывает SortLexical()
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EFusionPatchKeyzoneSortOption::NoteNumber
88     Вызывает SortNoteNumber()
89     Выходит из ближайшего цикла или switch — break;
90   Ветка EFusionPatchKeyzoneSortOption::NoteName
91     Вызывает SortNoteName()
92     Выходит из ближайшего цикла или switch — break;
93   Ветка EFusionPatchKeyzoneSortOption::Index
94     Вызывает SortIndex()
95     Выходит из ближайшего цикла или switch — break;
99 Если (LockedNotesMask == ELockedNoteFlag::None)
101   Объявляет — const FMidiScale* Scale = nullptr;
102   Выбор ветви — switch (ScaleOption)
104     Ветка EFusionPatchKeyzoneNoteScaleOption::MajorScale
104       Записывает в Scale значение &FMidiScale::MajorScale
104       Выходит из ближайшего цикла или switch — break;
107   Если (Scale)
109     Цикл — for (int32 Idx = 0; Idx < Keyzones.Num(); ++Idx)
111       Записывает в Keyzones[Idx].RootNote значение FMath::Clamp(MinNote + (*Scale)[Idx], MinNote, MaxNote)
112       Записывает в Keyzones[Idx].MinNote значение Keyzones[Idx].RootNote
113       Записывает в Keyzones[Idx].MaxNote значение Keyzones[Idx].RootNote
115     Записывает в LockedNotesMask значение ELockedNoteFlag::Root
120 Перебор — for (FKeyzoneSettings& Keyzone : Keyzones)
122   Записывает в Keyzone.RootNote значение FMath::Clamp(Keyzone.RootNote + OctaveAdjust * 12, 0, 127)
123   Записывает в Keyzone.MinNote значение FMath::Clamp(Keyzone.MinNote + OctaveAdjust * 12, 0, 127)
124   Записывает в Keyzone.MaxNote значение FMath::Clamp(Keyzone.MaxNote + OctaveAdjust * 12, 0, 127)
128 Если (ELockedNoteFlag::None == (LockedNotesMask & ELockedNoteFlag::MinMax))
130   Выбор ветви — switch (LayoutOption)
132     Ветка EFusionPatchKeyzoneNoteLayoutOption::SingleNote
133       Вызывает LayoutSingleNote()
134       Выходит из ближайшего цикла или switch — break;
135     Ветка EFusionPatchKeyzoneNoteLayoutOption::Distribute
136       Вызывает LayoutDistribute()
137       Выходит из ближайшего цикла или switch — break;
138     Ветка EFusionPatchKeyzoneNoteLayoutOption::Layer
139       Вызывает LayoutLayer()
140       Выходит из ближайшего цикла или switch — break;
145 Если (ELockedNoteFlag::None == (LockedNotesMask & ELockedNoteFlag::Root))
147   Перебор — for (FKeyzoneSettings& Keyzone : Keyzones)
149     Выбор ветви — switch (RootNoteOption)
151       Ветка EFusionPatchKeyzoneRootNoteOption::Min
152         Записывает в Keyzone.RootNote значение Keyzone.MinNote
153         Выходит из ближайшего цикла или switch — break;
154       Ветка EFusionPatchKeyzoneRootNoteOption::Max
155         Записывает в Keyzone.RootNote значение Keyzone.MaxNote
156         Выходит из ближайшего цикла или switch — break;
157       Ветка EFusionPatchKeyzoneRootNoteOption::Centered
158         Записывает в Keyzone.RootNote значение (Keyzone.MaxNote + Keyzone.MinNote) / 2
159         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-657207"></a>

## UFusionPatchCreateOptions::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 165 · function

```
void UFusionPatchCreateOptions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 165–172

```
167 Записывает в MaxNote значение FMath::Clamp(MaxNote, 0, 127)
168 Записывает в MinNote значение FMath::Min(MinNote, MaxNote)
169 Вызывает UpdateKeyzonesWithSettings()
170 Вызывает SaveConfig()
171 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-657208"></a>

## UFusionPatchCreateOptions::SortLexical

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 174 · function

```
void UFusionPatchCreateOptions::SortLexical()
```

AST · строки 174–188

```
177 Вызывает Keyzones.Reset()
178 Цикл — for (int32 Idx = 0; Idx < StagedSoundWaves.Num(); ++Idx)
180   Объявляет — TWeakObjectPtr<USoundWave> Wave = StagedSoundWaves[Idx];
181   Объявляет — FKeyzoneSettings NewKeyzone;
182   Записывает в NewKeyzone.SoundWave значение Wave.Get()
183   Записывает в NewKeyzone.RootNote значение Idx
184   Записывает в NewKeyzone.MinNote значение Idx
185   Записывает в NewKeyzone.MaxNote значение Idx
186   Вызывает Keyzones.Add(NewKeyzone)
```

<a id="sym-657209"></a>

## UFusionPatchCreateOptions::SortNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 190 · function

```
void UFusionPatchCreateOptions::SortNoteNumber()
```

AST · строки 190–232

```
192 Вызывает Keyzones.Reset()
193 Цикл — for (int32 Idx = 0; Idx < StagedSoundWaves.Num(); ++Idx)
195   Объявляет — TWeakObjectPtr<USoundWave> Wave = StagedSoundWaves[Idx];
196   Объявляет — FKeyzoneSettings NewKeyzone;
197   Записывает в NewKeyzone.SoundWave значение Wave.Get()
199   Объявляет — FKeyzoneNoteParser::FParseResult ParseResult;
200   Если (FKeyzoneNoteParser::ParseMinRootMax(Wave->GetPackage()->GetName(), ParseResult))
202     Записывает в LockedNotesMask значение ELockedNoteFlag::MinRootMax
203     Записывает в NewKeyzone.MinNote значение ParseResult.MinNote
204     Записывает в NewKeyzone.MaxNote значение ParseResult.MaxNote
205     Записывает в NewKeyzone.RootNote значение ParseResult.RootNote
207   Иначе
207     Если (FKeyzoneNoteParser::ParseMinMax(Wave->GetPackage()->GetName(), ParseResult))
209       Записывает в LockedNotesMask значение ELockedNoteFlag::MinMax
210       Записывает в NewKeyzone.MinNote значение ParseResult.MinNote
211       Записывает в NewKeyzone.MaxNote значение ParseResult.MaxNote
212       Записывает в NewKeyzone.RootNote значение ParseResult.MinNote
214     Иначе
214       Если (FKeyzoneNoteParser::ParseRoot(Wave->GetPackage()->GetName(), ParseResult))
216         Записывает в LockedNotesMask значение ELockedNoteFlag::Root
217         Записывает в NewKeyzone.RootNote значение ParseResult.RootNote
218         Записывает в NewKeyzone.MinNote значение ParseResult.RootNote
219         Записывает в NewKeyzone.MaxNote значение ParseResult.RootNote
221       Иначе
223         Записывает в NewKeyzone.RootNote значение Idx
224         Записывает в NewKeyzone.MinNote значение Idx
225         Записывает в NewKeyzone.MaxNote значение Idx
229   Объявляет — const int32 Index = Algo::LowerBoundBy(Keyzones, NewKeyzone.RootNote, &FKeyzoneSettings::RootNote);
230   Вызывает Keyzones.Insert(NewKeyzone, Index)
```

<a id="sym-657210"></a>

## UFusionPatchCreateOptions::SortNoteName

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 234 · function

```
void UFusionPatchCreateOptions::SortNoteName()
```

AST · строки 234–261

```
236 Вызывает Keyzones.Reset()
237 Цикл — for (int32 Idx = 0; Idx < StagedSoundWaves.Num(); ++Idx)
239   Объявляет — TWeakObjectPtr<USoundWave> Wave = StagedSoundWaves[Idx];
240   Объявляет — FKeyzoneSettings NewKeyzone;
241   Записывает в NewKeyzone.SoundWave значение Wave.Get()
243   Объявляет — FKeyzoneNoteParser::FParseResult ParseResult;
244   Если (FKeyzoneNoteParser::ParseNoteName(Wave->GetPackage()->GetName(), ParseResult))
246     Записывает в LockedNotesMask значение ELockedNoteFlag::Root
247     Записывает в NewKeyzone.MinNote значение ParseResult.RootNote
248     Записывает в NewKeyzone.RootNote значение ParseResult.RootNote
249     Записывает в NewKeyzone.MaxNote значение ParseResult.RootNote
251   Иначе
253     Записывает в NewKeyzone.MinNote значение Idx
254     Записывает в NewKeyzone.RootNote значение Idx
255     Записывает в NewKeyzone.MaxNote значение Idx
258   Объявляет — const int32 Index = Algo::LowerBoundBy(Keyzones, NewKeyzone.RootNote, &FKeyzoneSettings::RootNote);
259   Вызывает Keyzones.Insert(NewKeyzone, Index)
```

<a id="sym-657211"></a>

## UFusionPatchCreateOptions::SortIndex

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 263 · function

```
void UFusionPatchCreateOptions::SortIndex()
```

AST · строки 263–288

```
265 Вызывает Keyzones.Reset()
266 Цикл — for (int32 Idx = 0; Idx < StagedSoundWaves.Num(); ++Idx)
268   Объявляет — TWeakObjectPtr<USoundWave> Wave = StagedSoundWaves[Idx];
269   Объявляет — FKeyzoneSettings NewKeyzone;
270   Записывает в NewKeyzone.SoundWave значение Wave.Get()
271   Объявляет — FKeyzoneNoteParser::FParseResult ParseResult;
272   Если (FKeyzoneNoteParser::ParseIndex(Wave->GetPackage()->GetName(), ParseResult))
274     Записывает в NewKeyzone.MinNote значение ParseResult.RootNote
275     Записывает в NewKeyzone.RootNote значение ParseResult.RootNote
276     Записывает в NewKeyzone.MaxNote значение ParseResult.RootNote
278   Иначе
280     Записывает в NewKeyzone.MinNote значение Idx
281     Записывает в NewKeyzone.RootNote значение Idx
282     Записывает в NewKeyzone.MaxNote значение Idx
285   Объявляет — const int32 Index = Algo::LowerBoundBy(Keyzones, NewKeyzone.RootNote, &FKeyzoneSettings::RootNote);
286   Вызывает Keyzones.Insert(NewKeyzone, Index)
```

<a id="sym-657212"></a>

## UFusionPatchCreateOptions::LayoutSingleNote

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 290 · function

```
void UFusionPatchCreateOptions::LayoutSingleNote()
```

AST · строки 290–353

```
292 Объявляет — int32 NumKeyzones = Keyzones.Num();
293 Если (NumKeyzones == 0)
295   Завершает вызов без значения
298 Если (LockedNotesMask == ELockedNoteFlag::None)
300   Если (NumKeyzones == 1)
302     Объявляет — FKeyzoneSettings& Keyzone = Keyzones[0];
303     Выбор ветви — switch (RootNoteOption)
305       Ветка EFusionPatchKeyzoneRootNoteOption::Min
306         Записывает в Keyzone.RootNote значение MinNote
307         Выходит из ближайшего цикла или switch — break;
308       Ветка EFusionPatchKeyzoneRootNoteOption::Max
309         Записывает в Keyzone.RootNote значение MaxNote
310         Выходит из ближайшего цикла или switch — break;
311       Ветка EFusionPatchKeyzoneRootNoteOption::Centered
312         Записывает в Keyzone.RootNote значение (MaxNote - MinNote) / 2
313         Выходит из ближайшего цикла или switch — break;
316     Записывает в Keyzone.MinNote значение Keyzone.RootNote
317     Записывает в Keyzone.MaxNote значение Keyzone.RootNote
318     Завершает вызов без значения
321   Объявляет — int32 StepOffset = 0;
322   Объявляет — float StepSize = float(MaxNote - MinNote) / float(NumKeyzones);
323   Выбор ветви — switch (RootNoteOption)
325     Ветка EFusionPatchKeyzoneRootNoteOption::Min
326       Записывает в StepOffset значение 0
327       Выходит из ближайшего цикла или switch — break;
328     Ветка EFusionPatchKeyzoneRootNoteOption::Max
329       Записывает в StepOffset значение 1
330       Выходит из ближайшего цикла или switch — break;
331     Ветка EFusionPatchKeyzoneRootNoteOption::Centered
332       Записывает в StepSize значение float(MaxNote - MinNote) / float(NumKeyzones - 1)
333       Выходит из ближайшего цикла или switch — break;
336   Цикл — for (int32 Idx = 0; Idx < NumKeyzones; ++Idx)
338     Объявляет — FKeyzoneSettings& Keyzone = Keyzones[Idx];
339     Записывает в Keyzone.RootNote значение FMath::Clamp(MinNote + FMath::FloorToInt((Idx + StepOffset) * StepSize), MinNote, MaxNote)
340     Записывает в Keyzone.MinNote значение Keyzone.RootNote
341     Записывает в Keyzone.MaxNote значение Keyzone.RootNote
344 Иначе
344   Если (LockedNotesMask == ELockedNoteFlag::Root)
346     Цикл — for (int32 Idx = 0; Idx < NumKeyzones; ++Idx)
348       Объявляет — FKeyzoneSettings& Keyzone = Keyzones[Idx];
349       Записывает в Keyzone.MinNote значение Keyzone.RootNote
350       Записывает в Keyzone.MaxNote значение Keyzone.RootNote
```

<a id="sym-657213"></a>

## UFusionPatchCreateOptions::LayoutDistribute

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 355 · function

```
void UFusionPatchCreateOptions::LayoutDistribute()
```

AST · строки 355–424

```
357 Объявляет — int32 NumKeyzones = Keyzones.Num();
358 Если (NumKeyzones == 0)
360   Завершает вызов без значения
362 Если (NumKeyzones == 1)
364   Объявляет — FKeyzoneSettings& Keyzone = Keyzones[0];
365   Записывает в Keyzone.MinNote значение FMath::Min(MinNote, Keyzone.RootNote)
366   Записывает в Keyzone.MaxNote значение FMath::Max(MaxNote, Keyzone.RootNote)
367   Завершает вызов без значения
371 Если (LockedNotesMask == ELockedNoteFlag::None)
373   Объявляет — float StepSize = float(MaxNote - MinNote) / float(NumKeyzones);
374   Цикл — for (int32 Idx = 0; Idx < NumKeyzones; ++Idx)
376     Объявляет — FKeyzoneSettings& Keyzone = Keyzones[Idx];
377     Записывает в Keyzone.MinNote значение FMath::Clamp(MinNote + FMath::FloorToInt(Idx * StepSize), MinNote, MaxNote)
378     Записывает в Keyzone.MaxNote значение FMath::Clamp(MinNote + FMath::FloorToInt((Idx + 1) * StepSize) - 1, MinNote, MaxNote)
380   Записывает в Keyzones[0].MinNote значение MinNote
381   Записывает в Keyzones.Last().MaxNote значение MaxNote
384 Иначе
384   Если (LockedNotesMask == ELockedNoteFlag::Root)
386     Выбор ветви — switch (RootNoteOption)
388       Ветка EFusionPatchKeyzoneRootNoteOption::Centered
389         Записывает в Keyzones[0].MinNote значение FMath::Min(MinNote, Keyzones[0].RootNote)
390         Записывает в Keyzones.Last().MaxNote значение FMath::Max(MaxNote, Keyzones.Last().RootNote)
392         Цикл — for (int32 Idx = 0; Idx < NumKeyzones; ++Idx)
394           Если (Idx < NumKeyzones - 1)
396             Записывает в Keyzones[Idx].MaxNote значение (Keyzones[Idx].RootNote + Keyzones[Idx+1].RootNote) / 2
398           Если (Idx > 0)
400             Записывает в Keyzones[Idx].MinNote значение (Keyzones[Idx].RootNote + Keyzones[Idx-1].RootNote) / 2
403         Выходит из ближайшего цикла или switch — break;
404       Ветка EFusionPatchKeyzoneRootNoteOption::Min
405         Цикл — for (int32 Idx = 0; Idx < NumKeyzones - 1; ++Idx)
407           Записывает в Keyzones[Idx].MaxNote значение Keyzones[Idx + 1].RootNote - 1
408           Записывает в Keyzones[Idx].MinNote значение Keyzones[Idx].RootNote
410         Записывает в Keyzones[0].MinNote значение FMath::Min(MinNote, Keyzones[0].RootNote)
411         Записывает в Keyzones.Last().MaxNote значение FMath::Max(MaxNote, Keyzones.Last().RootNote)
412         Выходит из ближайшего цикла или switch — break;
413       Ветка EFusionPatchKeyzoneRootNoteOption::Max
414         Цикл — for (int32 Idx = NumKeyzones - 1; Idx > 0; --Idx)
416           Записывает в Keyzones[Idx].MinNote значение Keyzones[Idx - 1].RootNote + 1
417           Записывает в Keyzones[Idx].MaxNote значение Keyzones[Idx].RootNote
419         Записывает в Keyzones[0].MinNote значение FMath::Min(MinNote, Keyzones[0].RootNote)
420         Записывает в Keyzones.Last().MaxNote значение FMath::Max(MaxNote, Keyzones.Last().RootNote)
421         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-657214"></a>

## UFusionPatchCreateOptions::LayoutLayer

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 426 · function

```
void UFusionPatchCreateOptions::LayoutLayer()
```

AST · строки 426–446

```
429 Если (LockedNotesMask == ELockedNoteFlag::Root)
431   Перебор — for (FKeyzoneSettings& Keyzone : Keyzones)
433     Записывает в Keyzone.MinNote значение FMath::Min(MinNote, Keyzone.RootNote)
434     Записывает в Keyzone.MaxNote значение FMath::Max(MaxNote, Keyzone.RootNote)
438 Иначе
438   Если (ELockedNoteFlag::None == (LockedNotesMask & ELockedNoteFlag::MinMax))
440     Перебор — for (FKeyzoneSettings& Keyzone : Keyzones)
442       Записывает в Keyzone.MinNote значение MinNote
443       Записывает в Keyzone.MaxNote значение MaxNote
```

<a id="sym-657215"></a>

## FKeyzoneNoteParser::ParseMinRootMax

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 449 · function

```
bool FKeyzoneNoteParser::ParseMinRootMax(const FString & Input,FParseResult & Output)
```

AST · строки 449–463

```
451 Вызывает Output.Reset()
452 Объявляет — const FRegexPattern Pattern(TEXT("_(\\d+)_(\\d+)_(\\d+)"));
454 Объявляет — FRegexMatcher Matcher(Pattern, Input);
455 Если (Matcher.FindNext())
457   Записывает в Output.MinNote значение FCString::Atoi(*Matcher.GetCaptureGroup(1))
458   Записывает в Output.RootNote значение FCString::Atoi(*Matcher.GetCaptureGroup(2))
459   Записывает в Output.MaxNote значение FCString::Atoi(*Matcher.GetCaptureGroup(3))
460   Возвращает true
462 Возвращает false
```

<a id="sym-657216"></a>

## FKeyzoneNoteParser::ParseMinMax

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 465 · function

```
bool FKeyzoneNoteParser::ParseMinMax(const FString & Input,FParseResult & Output)
```

AST · строки 465–478

```
467 Вызывает Output.Reset()
468 Объявляет — const FRegexPattern Pattern(TEXT("_(\\d+)_(\\d+)"));
470 Объявляет — FRegexMatcher Matcher(Pattern, Input);
471 Если (Matcher.FindNext())
473   Записывает в Output.MinNote значение FCString::Atoi(*Matcher.GetCaptureGroup(1))
474   Записывает в Output.MaxNote значение FCString::Atoi(*Matcher.GetCaptureGroup(2))
475   Возвращает true
477 Возвращает false
```

<a id="sym-657217"></a>

## FKeyzoneNoteParser::ParseRoot

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 480 · function

```
bool FKeyzoneNoteParser::ParseRoot(const FString & Input,FParseResult & Output)
```

AST · строки 480–492

```
482 Вызывает Output.Reset()
483 Объявляет — const FRegexPattern Pattern(TEXT("_(\\d+)"));
485 Объявляет — FRegexMatcher Matcher(Pattern, Input);
486 Если (Matcher.FindNext())
488   Записывает в Output.RootNote значение FCString::Atoi(*Matcher.GetCaptureGroup(1))
489   Возвращает true
491 Возвращает false
```

<a id="sym-657218"></a>

## FKeyzoneNoteParser::ParseNoteName

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 494 · function

```
bool FKeyzoneNoteParser::ParseNoteName(const FString & Input,FParseResult & Output)
```

AST · строки 494–506

```
496 Вызывает Output.Reset()
497 Объявляет — const FRegexPattern Pattern(TEXT("_([A-Ga-g][b#]?-?\\d+)"));
499 Объявляет — FRegexMatcher Matcher(Pattern, Input);
500 Если (Matcher.FindNext())
502   Записывает в Output.RootNote значение Harmonix::Midi::Constants::GetNoteNumberFromNoteName(TCHAR_TO_ANSI(*Matcher.GetCaptureGroup(1)))
503   Возвращает true
505 Возвращает false
```

<a id="sym-657219"></a>

## FKeyzoneNoteParser::ParseIndex

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.cpp, строка 508 · function

```
bool FKeyzoneNoteParser::ParseIndex(const FString & Input,FParseResult & Output)
```

AST · строки 508–520

```
510 Вызывает Output.Reset()
511 Объявляет — const FRegexPattern Pattern(TEXT("_(\\d+)"));
513 Объявляет — FRegexMatcher Matcher(Pattern, Input);
514 Если (Matcher.FindNext())
516   Записывает в Output.RootNote значение FCString::Atoi(*Matcher.GetCaptureGroup(1))
517   Возвращает true
519 Возвращает false
```

<a id="sym-657220"></a>

## UFusionPatchImportOptions::GetWithDialog

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 25 · prototype

```
const UFusionPatchImportOptions * UFusionPatchImportOptions::GetWithDialog(FArgs && Args,bool & OutWasOkayPressed)
```

[Разбор связанной реализации](symbols-0658.md#sym-657204)

<a id="sym-657221"></a>

## UFusionPatchImportOptions::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 41 · function

```
void UFusionPatchImportOptions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает SaveConfig()
```

<a id="sym-657222"></a>

## UFusionPatchCreateOptions::GetWithDialog

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 105 · prototype

```
const UFusionPatchCreateOptions * UFusionPatchCreateOptions::GetWithDialog(FArgs && Args,bool & OutWasOkayPressed)
```

[Разбор связанной реализации](symbols-0658.md#sym-657205)

<a id="sym-657223"></a>

## UFusionPatchCreateOptions::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 157 · prototype

```
void UFusionPatchCreateOptions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657207)

Комментарий исходника

```
UObject interface
```

<a id="sym-657224"></a>

## UFusionPatchCreateOptions::SortLexical

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 159 · prototype

```
void UFusionPatchCreateOptions::SortLexical()
```

[Разбор связанной реализации](symbols-0658.md#sym-657208)

<a id="sym-657225"></a>

## UFusionPatchCreateOptions::SortNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 161 · prototype

```
void UFusionPatchCreateOptions::SortNoteNumber()
```

[Разбор связанной реализации](symbols-0658.md#sym-657209)

<a id="sym-657226"></a>

## UFusionPatchCreateOptions::SortNoteName

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 163 · prototype

```
void UFusionPatchCreateOptions::SortNoteName()
```

[Разбор связанной реализации](symbols-0658.md#sym-657210)

<a id="sym-657227"></a>

## UFusionPatchCreateOptions::SortIndex

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 165 · prototype

```
void UFusionPatchCreateOptions::SortIndex()
```

[Разбор связанной реализации](symbols-0658.md#sym-657211)

<a id="sym-657228"></a>

## UFusionPatchCreateOptions::LayoutSingleNote

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 167 · prototype

```
void UFusionPatchCreateOptions::LayoutSingleNote()
```

[Разбор связанной реализации](symbols-0658.md#sym-657212)

<a id="sym-657229"></a>

## UFusionPatchCreateOptions::LayoutDistribute

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 169 · prototype

```
void UFusionPatchCreateOptions::LayoutDistribute()
```

[Разбор связанной реализации](symbols-0658.md#sym-657213)

<a id="sym-657230"></a>

## UFusionPatchCreateOptions::LayoutLayer

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 171 · prototype

```
void UFusionPatchCreateOptions::LayoutLayer()
```

[Разбор связанной реализации](symbols-0658.md#sym-657214)

<a id="sym-657231"></a>

## UFusionPatchCreateOptions::UpdateKeyzonesWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 173 · prototype

```
void UFusionPatchCreateOptions::UpdateKeyzonesWithSettings()
```

[Разбор связанной реализации](symbols-0658.md#sym-657206)

<a id="sym-657232"></a>

## FKeyzoneNoteParser::FParseResult::Reset

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 189 · function

```
void FKeyzoneNoteParser::FParseResult::Reset()
```

AST · строки 189–194

```
191 Записывает в MinNote значение -1
192 Записывает в RootNote значение -1
193 Записывает в MaxNote значение -1
```

<a id="sym-657233"></a>

## FKeyzoneNoteParser::ParseMinRootMax

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 197 · prototype

```
bool FKeyzoneNoteParser::ParseMinRootMax(const FString & Input,FParseResult & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657215)

<a id="sym-657234"></a>

## FKeyzoneNoteParser::ParseMinMax

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 199 · prototype

```
bool FKeyzoneNoteParser::ParseMinMax(const FString & Input,FParseResult & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657216)

<a id="sym-657235"></a>

## FKeyzoneNoteParser::ParseRoot

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 201 · prototype

```
bool FKeyzoneNoteParser::ParseRoot(const FString & Input,FParseResult & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657217)

<a id="sym-657236"></a>

## FKeyzoneNoteParser::ParseNoteName

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 203 · prototype

```
bool FKeyzoneNoteParser::ParseNoteName(const FString & Input,FParseResult & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657218)

<a id="sym-657237"></a>

## FKeyzoneNoteParser::ParseIndex

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchImportOptions.h, строка 205 · prototype

```
bool FKeyzoneNoteParser::ParseIndex(const FString & Input,FParseResult & Output)
```

[Разбор связанной реализации](symbols-0658.md#sym-657219)

<a id="sym-657238"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.cpp, строка 22 · function

```
DEFINE_LOG_CATEGORY(LogFusionPatchJsonImporter)
```

Границы Ctags · строки 22–32

```
26 Объявляет — UAutomatedAssetImportData* AutomatedAssetImportData = NewObject<UAutomatedAssetImportData>();
27 Записывает в AutomatedAssetImportData->bReplaceExisting значение ReplaceExisting
28 Записывает в AutomatedAssetImportData->Filenames значение Files
29 Записывает в AutomatedAssetImportData->DestinationPath значение DestinationPath
30 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
31 Возвращает AssetToolsModule.Get().ImportAssetsAutomated(AutomatedAssetImportData)
```

<a id="sym-657239"></a>

## FFusionPatchJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.cpp, строка 34 · function

```
bool FFusionPatchJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,UFusionPatch * FusionPatch,TArray<UObject * > & OutAdditionalImportedObjects,const FImportArgs & ImportArgs,TArray<FString> & OutErrors)
```

AST · строки 34–244

```
36 Если (!ensure(FusionPatch))
37   Возвращает false
39 Если (!ensure(JsonObj.IsValid()))
40   Возвращает false
42 Объявляет — int Version;
43 Если (!JsonObj->TryGetNumberField(TEXT("version"), Version))
45   Вызывает UE_LOGF(LogHarmonixJsonImporter, Warning, "Failed to read version number importing Fusion Patch.")
46   Возвращает false
49 Объявляет — static const int kMinVersion = 1;
50 Если (Version < kMinVersion)
52   Вызывает UE_LOGF(LogHarmonixJsonImporter, Warning, "Bad version number importing Fusion Patch! \"version\" = %d, must be >= %d)", Version, kMinVersion)
53 Операция — ;
57 Объявляет — FFusionPatchSettings PatchSettingsImport = FusionPatch->GetSettings();
58 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "presets"))
60   Объявляет — TSharedPtr<FJsonObject> PresetObject = nullptr;
61   Если (!TryGetObject(ArrayValue, PresetObject))
63     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Warning, "Unable to parse Preset in json")
64     Переходит к следующей итерации — continue;
67   Перебор — for (const auto& Pair : PresetObject->Values)
69     Объявляет — TSharedPtr<FJsonValue> Value = Pair.Value;
71     Объявляет — TSharedPtr<FJsonObject> PresetJson = nullptr;
72     Если (!TryGetObject(Value, PresetJson))
74       Вызывает UE_LOGF(LogFusionPatchJsonImporter, Warning, "Unable to parse preset in json")
75       Переходит к следующей итерации — continue;
78     Если (!FSettingsJsonImporter::TryParseJson(PresetJson, PatchSettingsImport))
80       Вызывает UE_LOGF(LogFusionPatchJsonImporter, Warning, "Unable to parse preset in json")
81       Переходит к следующей итерации — continue;
84     Выходит из ближайшего цикла или switch — break;
89 Объявляет — TArray<FString> AudioSampleFiles;
90 Объявляет — bool AllFilesExist = true;
91 Объявляет — TMap<int, int> KeyzoneIdxToPathIdx;
94 Объявляет — TArray<FKeyzoneSettings> KeyzonesImported = FusionPatch->GetKeyzones();
95 Объявляет — int NumKeyzones = 0;
96 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "keymap"))
98   Объявляет — int KeyzoneIdx = NumKeyzones;
99   Объявляет — TSharedPtr<FJsonObject> KeyzoneObject = nullptr;
100   Если (!TryGetObject(ArrayValue, KeyzoneObject))
101     Переходит к следующей итерации — continue;
103   Объявляет — TSharedPtr<FJsonObject> KeyzoneValue = nullptr;
104   Если (!TryGetObjectField(KeyzoneObject, "keyzone", KeyzoneValue))
105     Переходит к следующей итерации — continue;
108   Вызывает KeyzonesImported.SetNum(KeyzoneIdx + 1)
110   Если (!KeyzoneIdxToPathIdx.Contains(KeyzoneIdx))
112     Вызывает KeyzoneIdxToPathIdx.Add(KeyzoneIdx, -1)
115   Объявляет — FKeyzoneSettings& Settings = KeyzonesImported[KeyzoneIdx];
116   Операция — NumKeyzones++
118   Если (!FSettingsJsonImporter::TryParseJson(KeyzoneValue, Settings))
120     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Warning, "Unable to parse keyzone json")
121     Переходит к следующей итерации — continue;
124   Если (Settings.SamplePath.EndsWith(TEXT(".mogg")))
126     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Warning, "Found mogg keyzone (%ls). Will look for a .wav in the same folder.", *Settings.SamplePath)
127     Записывает в Settings.SamplePath значение Settings.SamplePath.Replace(TEXT(".mogg"), TEXT(".wav"))
130   Объявляет — FString ImportPath = FPaths::Combine(*ImportArgs.SourcePath, *Settings.SamplePath);
132   Если (!FPaths::FileExists(ImportPath))
134     Вызывает OutErrors.Add(FString::Printf(TEXT("Keyzone Idx = %d: Sample Path is invalid: %s"), KeyzoneIdx, *ImportPath))
135     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Error, "Failed to import FusionPatch. Sample Path is invalid: %ls", *ImportPath)
136     Записывает в AllFilesExist значение false
137     Переходит к следующей итерации — continue;
139   Объявляет — int32 PathIndex = AudioSampleFiles.AddUnique(ImportPath);
140   Записывает в KeyzoneIdxToPathIdx[KeyzoneIdx] значение PathIndex
145 Вызывает KeyzonesImported.SetNum(NumKeyzones)
146 Вызывает check(KeyzoneIdxToPathIdx.Num() == KeyzonesImported.Num())
148 Если (!AllFilesExist)
150   Вызывает OutErrors.Add(FString::Printf(TEXT("Not all sample paths point to valid files on disk")))
151   Вызывает UE_LOGF(LogFusionPatchJsonImporter, Error, "Failed to import FusionPatch. Not all sample paths point to valid files on disk")
152   Возвращает false
155 Объявляет — TArray<UObject*> ImportedAssets = ImportAudioSamples(AudioSampleFiles, ImportArgs.SamplesDestPath, ImportArgs.ReplaceExistingSamples);
156 Вызывает OutAdditionalImportedObjects.Append(ImportedAssets)
159 Перебор — for (UObject* Asset : ImportedAssets)
161   Если (USoundWave* SoundWave = Cast<USoundWave>(Asset))
164     Вызывает SoundWave->OverrideLoadingBehavior(ImportArgs.SampleLoadingBehavior)
168     Записывает в SoundWave->LoadingBehavior значение ImportArgs.SampleLoadingBehavior
172     Вызывает SoundWave->SetSoundAssetCompressionType(ImportArgs.SampleCompressionType, true)
176 Цикл — for (int KeyzoneIdx = 0; KeyzoneIdx < KeyzonesImported.Num(); ++KeyzoneIdx)
178   Объявляет — int32 PathIndex = KeyzoneIdxToPathIdx.Contains(KeyzoneIdx) ? KeyzoneIdxToPathIdx[KeyzoneIdx] : INDEX_NONE;
180   Если (PathIndex == INDEX_NONE)
182     Объявляет — FString SamplePath = KeyzonesImported[KeyzoneIdx].SamplePath;
183     Объявляет — FString AssetName = ImportedAssets[KeyzoneIdx]->GetName();
184     Вызывает OutErrors.Add(FString::Printf(TEXT("Imported asset (Name: %s) failed to map asset (%s) to keyzone: %d"), *AssetName, *SamplePath, KeyzoneIdx))
185     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Error, "Failed to import FusionPatch. Imported asset (Name: %ls) failed to map asset (%ls) to keyzone: %d", *AssetName, *SamplePath, KeyzoneIdx)
186     Переходит к следующей итерации — continue;
189   Если (!AudioSampleFiles.IsValidIndex(PathIndex))
191     Объявляет — FString SamplePath = KeyzonesImported[KeyzoneIdx].SamplePath;
192     Объявляет — FString AssetName = AudioSampleFiles[KeyzoneIdx];
193     Вызывает OutErrors.Add(FString::Printf(TEXT("Imported asset (Name: %s) failed to map file (%s) to keyzone: %d"), *AssetName, *SamplePath, KeyzoneIdx))
194     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Error, "Failed to import FusionPatch. Imported asset (Name: %ls) failed to map asset (%ls) to keyzone: %d", *AssetName, *SamplePath, KeyzoneIdx)
195     Переходит к следующей итерации — continue;
198   Объявляет — const FString& AudioSampleFile = AudioSampleFiles[PathIndex];
200   Объявляет — UObject** Asset = ImportedAssets.FindByPredicate([&AudioSampleFile](UObject* Asset) { USoundWave* SoundWave = Cast<USoundWave>(Asset); FString Filename = SoundWave->AssetImportData->GetFirstFilename(); UE_LOGF(LogFusionPatchJsonImporter, Log, "Comparing filenames: %ls == %ls", *AudioSampleFile, *Filename); return FPaths::IsSamePath(Filename, AudioSampleFile); });
208   Объявляет — USoundWave* SoundWave = Asset != nullptr ? Cast<USoundWave>(*Asset) : nullptr;
210   Если (!SoundWave)
214     Объявляет — const FString AudioSampleName = FPaths::GetBaseFilename(AudioSampleFile);
215     Объявляет — const FString AssetPath = ImportArgs.SamplesDestPath / AudioSampleName + "." + AudioSampleName;
216     Объявляет — UObject* ExistingObject = UEditorAssetLibrary::LoadAsset(AssetPath);
217     Записывает в SoundWave значение Cast<USoundWave>(ExistingObject)
220   Если (SoundWave)
222     Записывает в KeyzonesImported[KeyzoneIdx].SoundWave значение SoundWave
226   Если (!KeyzonesImported[KeyzoneIdx].SoundWave)
228     Объявляет — FString SamplePath = KeyzonesImported[KeyzoneIdx].SamplePath;
229     Объявляет — FString AssetName = AudioSampleFiles[KeyzoneIdx];
230     Вызывает OutErrors.Add(FString::Printf(TEXT("Imported asset (Name: %s) failed to map file (%s) to keyzone: %d"), *AssetName, *SamplePath, KeyzoneIdx))
231     Вызывает UE_LOGF(LogFusionPatchJsonImporter, Error, "Failed to import FusionPatch. Imported asset (Name: %ls) failed to map asset (%ls) to keyzone: %d", *AssetName, *SamplePath, KeyzoneIdx)
236 Если (OutErrors.Num() == 0)
238   Вызывает FusionPatch->UpdateSettings(PatchSettingsImport)
239   Вызывает FusionPatch->UpdateKeyzones(KeyzonesImported)
243 Возвращает OutErrors.Num() == 0
```

<a id="sym-657240"></a>

## FFusionPatchJsonImporter::TryParseJson::__anon1170f4ec0102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.cpp, строка 201 · function

```
FFusionPatchJsonImporter::TryParseJson::__anon1170f4ec0102(UObject* Asset)
```

Лямбда AST · строки 201–206

```
200 Захват лямбды — [&AudioSampleFile]
202 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Asset);
203 Объявляет — FString Filename = SoundWave->AssetImportData->GetFirstFilename();
204 Вызывает UE_LOGF(LogFusionPatchJsonImporter, Log, "Comparing filenames: %ls == %ls", *AudioSampleFile, *Filename)
205 Возвращает FPaths::IsSamePath(Filename, AudioSampleFile)
```

<a id="sym-657241"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFusionPatchJsonImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657242"></a>

## FFusionPatchJsonImporter::FImportArgs::FImportArgs

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.h, строка 26 · function

```
FFusionPatchJsonImporter::FImportArgs::FImportArgs()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-657243"></a>

## FFusionPatchJsonImporter::FImportArgs::FImportArgs

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.h, строка 29 · function

```
FFusionPatchJsonImporter::FImportArgs::FImportArgs(FName InName,const FString & InSourcePath,const FString & InDestPath,const FString & InSamplesDestPath,bool InReplaceExistingSamples=false,ESoundWaveLoadingBehavior SampleLoadingBehavior=ESoundWaveLoadingBehavior::Inherited,ESoundAssetCompressionType SampleCompressionType=ESoundAssetCompressionType::BinkAudio)
```

AST · строки 29–43

```
36 Инициализирует — : Name(InName) , SourcePath(InSourcePath) , DestPath(InDestPath) , SamplesDestPath(InSamplesDestPath) , ReplaceExistingSamples(InReplaceExistingSamples) , SampleLoadingBehavior(SampleLoadingBehavior) , SampleCompressionType(SampleCompressionType)
43 Пустое тело функции.
```

<a id="sym-657244"></a>

## FFusionPatchJsonImporter::ImportAudioSamples

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.h, строка 55 · prototype

```
TArray<UObject * > FFusionPatchJsonImporter::ImportAudioSamples(const TArray<FString> & Files,const FString & DestinationPath,bool ReplaceExisting)
```

Реализация для этой записи пока не установлена.

<a id="sym-657245"></a>

## FFusionPatchJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/FusionPatchJsonImporter.h, строка 57 · prototype

```
bool FFusionPatchJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,UFusionPatch * FusionPatch,TArray<UObject * > & OutAdditionalImportedObjects,const FImportArgs & ImportArgs,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0658.md#sym-657239)

<a id="sym-657246"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/HarmonixDspEditorModule.cpp, строка 25 · function

```
DEFINE_LOG_CATEGORY(LogHarmonixDspEditor)
```

Границы Ctags · строки 25–41

```
30 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
31 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("AdsrSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAdsrSettingsDetailsCustomization::MakeInstance))
32 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("TypedParameter", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FTypedParameterCustomization::MakeInstance))
33 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("PitchShifterName", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPitchShifterNameCustomization::MakeInstance))
34 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("PannerDetails", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPannerDetailsCustomization::MakeInstance))
35 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout("FusionPatchSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FFusionPatchSettingsDetailCustomization::MakeInstance))
36 Вызывает PropertyEditorModule.RegisterCustomClassLayout("StretcherAndPitchShifterFactoryConfig", FOnGetDetailCustomizationInstance::CreateStatic(&FPitchShifterConfigCustomization::MakeInstance))
37 Вызывает PropertyEditorModule.RegisterCustomClassLayout("FusionPatchCreateOptions", FOnGetDetailCustomizationInstance::CreateStatic(&FFusionPatchCreateOptionsCustomization::MakeInstance))
38 Вызывает PropertyEditorModule.RegisterCustomClassLayout(UFusionPatch::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FFusionPatchDetailCustomization::MakeInstance))
40 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FHarmonixDspEditorModule::RegisterMenus))
```

<a id="sym-657247"></a>

## FHarmonixDspEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/HarmonixDspEditorModule.cpp, строка 43 · function

```
void FHarmonixDspEditorModule::ShutdownModule()
```

AST · строки 43–53

```
45 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
46 Вызывает PropertyEditorModule.UnregisterCustomClassLayout("FusionPatch")
47 Вызывает PropertyEditorModule.UnregisterCustomClassLayout("StretcherAndPitchShifterFactoryConfig")
48 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("FusionPatchSettings")
49 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("PannerDetails")
50 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("PitchShifterName")
51 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("TypedParameter")
52 Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("AdsrSettings")
```

<a id="sym-657248"></a>

## FHarmonixDspEditorModule::RegisterMenus

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/HarmonixDspEditorModule.cpp, строка 55 · function

```
void FHarmonixDspEditorModule::RegisterMenus()
```

AST · строки 55–59

```
57 Объявляет — FToolMenuOwnerScoped MenuOwner(this);
58 Вызывает FFusionPatchExtension::RegisterMenus()
```

<a id="sym-657249"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/HarmonixDspEditorModule.cpp, строка 61 · prototype

```
IMPLEMENT_MODULE(FHarmonixDspEditorModule,HarmonixDspEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-657250"></a>

## Harmonix::Dsp::Editor::GenerateAdsrEnvelope

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/HarmonixDspEditorUtils.cpp, строка 9 · function

```
void Harmonix::Dsp::Editor::GenerateAdsrEnvelope(const FAdsrSettings & InAdsrSettings,float SustainTime,float SampleRate,Audio::FAlignedFloatBuffer & OutBuffer)
```

AST · строки 9–67

```
11 Объявляет — FAdsrSettings Settings;
12 Вызывает Settings.CopySettings(InAdsrSettings)
13 Вызывает Settings.Calculate()
14 Объявляет — Modulators::FAdsr Adsr;
15 Вызывает Adsr.UseSettings(&Settings)
16 Вызывает Adsr.Prepare(SampleRate)
23 Объявляет — const float AttackTime = 0.0;
26 Объявляет — const float ReleaseTime = Settings.AttackTime + SustainTime + Settings.DecayTime;
29 Объявляет — const float RenderTime = Settings.AttackTime + SustainTime + Settings.DecayTime + Settings.ReleaseTime;
32 Объявляет — const int32 SamplesPerAdvance = 4;
35 Объявляет — const int32 TotalSamples = FMath::TruncToInt32(SampleRate * RenderTime);
36 Объявляет — const int32 AttackFrame = FMath::TruncToInt32(SampleRate * AttackTime);
37 Объявляет — const int32 ReleaseFrame = FMath::TruncToInt32(SampleRate * ReleaseTime);
39 Объявляет — int32 NumSamples = 0;
41 Вызывает OutBuffer.SetNumUninitialized(TotalSamples)
42 Цикл с условием — while (NumSamples < TotalSamples)
44   Если (NumSamples <= AttackFrame && AttackFrame < NumSamples + SamplesPerAdvance)
46     Вызывает Adsr.Attack()
49   Если (NumSamples <= ReleaseFrame && ReleaseFrame < NumSamples + SamplesPerAdvance)
51     Вызывает Adsr.Release()
54   Вызывает Adsr.Advance(SamplesPerAdvance)
55   Объявляет — float Value = Adsr.GetValue();
56   Цикл — for (int32 Idx = 0; Idx < SamplesPerAdvance; ++Idx)
58     Если (Idx + NumSamples >= TotalSamples)
60       Выходит из ближайшего цикла или switch — break;
62     Записывает в OutBuffer[Idx + NumSamples] значение Value
65   Обновляет NumSamples операцией += с SamplesPerAdvance
```

<a id="sym-657251"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogHarmonixJsonImporter) const
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-657252"></a>

## FJsonImporter::CanImportJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 12 · function

```
bool FJsonImporter::CanImportJson(const FString & JsonString)
```

AST · строки 12–21

```
14 Объявляет — FString ErrorMessage;
15 Объявляет — TSharedPtr<FJsonObject> JsonObj = ParseJsonString(JsonString, ErrorMessage);
16 Если (JsonObj.IsValid())
18   Возвращает true
20 Возвращает false
```

<a id="sym-657253"></a>

## FJsonImporter::ParseJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 23 · function

```
TSharedPtr<FJsonObject> FJsonImporter::ParseJsonString(const FString & JsonString,FString & ErrorMessage)
```

AST · строки 23–37

```
25 Объявляет — const TSharedRef<TJsonReader<>>& Reader = TJsonReaderFactory<>::Create(JsonString);
27 Объявляет — TSharedPtr<FJsonObject> JsonObj;
28 Если (FJsonSerializer::Deserialize(Reader, JsonObj) && JsonObj.IsValid())
30   Возвращает JsonObj
32 Иначе
34   Записывает в ErrorMessage значение Reader->GetErrorMessage()
35   Возвращает nullptr
```

<a id="sym-657254"></a>

## FJsonImporter::IterValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 39 · function

```
FJsonImporter::TValueIterator FJsonImporter::IterValue(TSharedPtr<FJsonValue> Field)
```

AST · строки 39–43

```
41 Вызывает check(Field)
42 Возвращает TValueIterator(Field)
```

<a id="sym-657255"></a>

## FJsonImporter::IterField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 45 · function

```
FJsonImporter::TValueIterator FJsonImporter::IterField(TSharedPtr<FJsonObject> Object,const FString & FieldName)
```

AST · строки 45–49

```
47 Вызывает check(Object)
48 Возвращает TValueIterator(Object, FieldName)
```

<a id="sym-657256"></a>

## FJsonImporter::TryGetObjectField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 51 · function

```
bool FJsonImporter::TryGetObjectField(TSharedPtr<FJsonObject> Object,const FString & FieldName,TSharedPtr<FJsonObject> & OutObject)
```

AST · строки 51–63

```
53 Вызывает check(Object)
55 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr;
56 Если (Object->TryGetObjectField(FieldName, ObjectPtr))
58   Записывает в OutObject значение *ObjectPtr
59   Возвращает true
62 Возвращает false
```

<a id="sym-657257"></a>

## FJsonImporter::TryGetBoolField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 65 · function

```
bool FJsonImporter::TryGetBoolField(TSharedPtr<FJsonObject> Object,const FString & FieldName,bool & OutBool,bool Default)
```

AST · строки 65–86

```
67 Вызывает check(Object)
69 Объявляет — int Value;
71 Если (Object->TryGetBoolField(FieldName, OutBool))
73   Возвращает true
75 Иначе
75   Если (Object->TryGetNumberField(FieldName, Value))
77     Записывает в OutBool значение Value == 1 ? true : false
78     Возвращает true
80   Иначе
82     Записывает в OutBool значение Default
85 Возвращает false
```

<a id="sym-657258"></a>

## FJsonImporter::TryGetStringField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 88 · function

```
bool FJsonImporter::TryGetStringField(TSharedPtr<FJsonObject> Object,const FString & FieldName,FString & OutString,const FString & Default)
```

AST · строки 88–102

```
90 Вызывает check(Object)
92 Если (Object->TryGetStringField(FieldName, OutString))
94   Возвращает true
96 Иначе
98   Записывает в OutString значение Default
101 Возвращает false
```

<a id="sym-657259"></a>

## FJsonImporter::TryGetNameField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 104 · function

```
bool FJsonImporter::TryGetNameField(TSharedPtr<FJsonObject> Object,const FString & FieldName,FName & OutName,const FName & Default)
```

AST · строки 104–120

```
106 Вызывает check(Object)
108 Объявляет — FString OutString;
109 Если (Object->TryGetStringField(FieldName, OutString))
111   Записывает в OutName значение FName(OutString)
112   Возвращает true
114 Иначе
116   Записывает в OutName значение Default
119 Возвращает false
```

<a id="sym-657260"></a>

## FJsonImporter::TryGetObject

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 122 · function

```
bool FJsonImporter::TryGetObject(TSharedPtr<FJsonValue> Field,TSharedPtr<FJsonObject> & OutObject)
```

AST · строки 122–134

```
124 Вызывает check(Field)
126 Объявляет — const TSharedPtr<FJsonObject>* ObjectPtr;
127 Если (Field->TryGetObject(ObjectPtr))
129   Записывает в OutObject значение *ObjectPtr
130   Возвращает true
133 Возвращает false
```

<a id="sym-657261"></a>

## FJsonImporter::TryGetBool

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 136 · function

```
bool FJsonImporter::TryGetBool(TSharedPtr<FJsonValue> Field,bool & OutBool,bool Default)
```

AST · строки 136–157

```
138 Вызывает check(Field)
140 Объявляет — int Value;
142 Если (Field->TryGetBool(OutBool))
144   Возвращает true
146 Иначе
146   Если (Field->TryGetNumber(Value))
148     Записывает в OutBool значение Value == 1 ? true : false
149     Возвращает true
151   Иначе
153     Записывает в OutBool значение Default
156 Возвращает false
```

<a id="sym-657262"></a>

## FJsonImporter::TryGetString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 159 · function

```
bool FJsonImporter::TryGetString(TSharedPtr<FJsonValue> Field,FString & OutString,const FString & Default)
```

AST · строки 159–173

```
161 Вызывает check(Field)
163 Если (Field->TryGetString(OutString))
165   Возвращает true
167 Иначе
169   Записывает в OutString значение Default
172 Возвращает false
```

<a id="sym-657263"></a>

## FJsonImporter::TValueIterator::TValueIterator

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 180 · function

```
FJsonImporter::TValueIterator::TValueIterator(TSharedPtr<FJsonValue> Field)
```

Границы Ctags · строки 180–189

```
182 Вызывает check(Field)
184 Если (!Field->TryGetArray(ArrayPtr))
186   Записывает в ArrayPtr значение nullptr
187   Записывает в SingleValue значение Field
```

<a id="sym-657264"></a>

## FJsonImporter::TValueIterator::TValueIterator

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 191 · function

```
FJsonImporter::TValueIterator::TValueIterator(TSharedPtr<FJsonObject> Object,const FString & FieldName)
```

Границы Ctags · строки 191–200

```
193 Вызывает check(Object)
195 Если (!Object->TryGetArrayField(FieldName, ArrayPtr))
197   Записывает в SingleValue значение Object->TryGetField(FieldName)
198   Записывает в ArrayPtr значение nullptr
```

<a id="sym-657265"></a>

## FJsonImporter::TValueIterator::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 202 · function

```
const TSharedPtr<FJsonValue> & FJsonImporter::TValueIterator::operator *() const
```

Границы Ctags · строки 202–207

```
204 Если (ArrayPtr == nullptr)
205   Возвращает SingleValue
206 Возвращает (*ArrayPtr)[IterIndex]
```

<a id="sym-657266"></a>

## FJsonImporter::TValueIterator::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 209 · function

```
const TSharedPtr<FJsonValue> * FJsonImporter::TValueIterator::operator ->()
```

Границы Ctags · строки 209–214

```
211 Если (ArrayPtr == nullptr)
212   Возвращает &SingleValue
213 Возвращает &(*ArrayPtr)[IterIndex]
```

<a id="sym-657267"></a>

## FJsonImporter::TValueIterator::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 216 · function

```
bool FJsonImporter::TValueIterator::operator ==(const TValueIterator & Other) const
```

Границы Ctags · строки 216–219

```
218 Возвращает (IterIndex == Other.IterIndex) && (ArrayPtr == Other.ArrayPtr) && (SingleValue == Other.SingleValue)
```

<a id="sym-657268"></a>

## FJsonImporter::TValueIterator::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 221 · function

```
bool FJsonImporter::TValueIterator::operator !=(const TValueIterator & Other) const
```

Границы Ctags с фрагментами · строки 221–224

```
223 Возвращает !(this->operator==(Other))
```

<a id="sym-657269"></a>

## FJsonImporter::TValueIterator::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 226 · function

```
FJsonImporter::TValueIterator & FJsonImporter::TValueIterator::operator ++()
```

Границы Ctags · строки 226–229

```
228 Операция — ++IterIndex
228 Возвращает *this
```

<a id="sym-657270"></a>

## FJsonImporter::TValueIterator::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 231 · function

```
FJsonImporter::TValueIterator FJsonImporter::TValueIterator::operator ++(int)
```

Границы Ctags · строки 231–236

```
233 Объявляет — TValueIterator Temp = *this;
234 Операция — ++(*this)
235 Возвращает Temp
```

<a id="sym-657271"></a>

## FJsonImporter::TValueIterator::begin

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 238 · function

```
FJsonImporter::TValueIterator FJsonImporter::TValueIterator::begin()
```

Границы Ctags · строки 238–243

```
240 Объявляет — TValueIterator Start = *this;
241 Записывает в Start.IterIndex значение 0
242 Возвращает Start
```

<a id="sym-657272"></a>

## FJsonImporter::TValueIterator::end

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.cpp, строка 245 · function

```
int FJsonImporter::TValueIterator::end()
```

Границы Ctags · строки 245–252

```
247 Если (ArrayPtr)
248   Возвращает ArrayPtr->Num()
249 Иначе
249   Если (SingleValue)
250     Возвращает 1
251 Возвращает 0
```

<a id="sym-657273"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixJsonImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657274"></a>

## FJsonImporter::TValueIterator::TValueIterator

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 25 · prototype

```
FJsonImporter::TValueIterator::TValueIterator(TSharedPtr<FJsonValue> Field)
```

[Разбор связанной реализации](symbols-0658.md#sym-657263)

<a id="sym-657275"></a>

## FJsonImporter::TValueIterator::TValueIterator

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 26 · prototype

```
FJsonImporter::TValueIterator::TValueIterator(TSharedPtr<FJsonObject> Object,const FString & FieldName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657264)

<a id="sym-657276"></a>

## FJsonImporter::TValueIterator::operator *

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 27 · prototype

```
const TSharedPtr<FJsonValue> & FJsonImporter::TValueIterator::operator *() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657265)

<a id="sym-657277"></a>

## FJsonImporter::TValueIterator::operator ->

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 28 · prototype

```
const TSharedPtr<FJsonValue> * FJsonImporter::TValueIterator::operator ->()
```

[Разбор связанной реализации](symbols-0658.md#sym-657266)

<a id="sym-657278"></a>

## FJsonImporter::TValueIterator::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 29 · prototype

```
bool FJsonImporter::TValueIterator::operator ==(const TValueIterator & Other) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657267)

<a id="sym-657279"></a>

## FJsonImporter::TValueIterator::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 30 · prototype

```
bool FJsonImporter::TValueIterator::operator !=(const TValueIterator & Other) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657268)

<a id="sym-657280"></a>

## FJsonImporter::TValueIterator::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 31 · function

```
bool FJsonImporter::TValueIterator::operator ==(int Index) const
```

Результат определяет оператор == для левого операнда IterIndex и правого операнда Index.

AST · строки 31–31

```
31 Возвращает IterIndex == Index
```

<a id="sym-657281"></a>

## FJsonImporter::TValueIterator::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 32 · function

```
bool FJsonImporter::TValueIterator::operator !=(int Index) const
```

Результат определяет оператор != для левого операнда IterIndex и правого операнда Index.

AST · строки 32–32

```
32 Возвращает IterIndex != Index
```

<a id="sym-657282"></a>

## FJsonImporter::TValueIterator::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 33 · prototype

```
TValueIterator & FJsonImporter::TValueIterator::operator ++()
```

[Разбор связанной реализации](symbols-0658.md#sym-657269)

<a id="sym-657283"></a>

## FJsonImporter::TValueIterator::operator ++

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 34 · prototype

```
TValueIterator FJsonImporter::TValueIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-0658.md#sym-657270)

<a id="sym-657284"></a>

## FJsonImporter::TValueIterator::begin

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 35 · prototype

```
TValueIterator FJsonImporter::TValueIterator::begin()
```

[Разбор связанной реализации](symbols-0658.md#sym-657271)

<a id="sym-657285"></a>

## FJsonImporter::TValueIterator::end

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 36 · prototype

```
int FJsonImporter::TValueIterator::end()
```

[Разбор связанной реализации](symbols-0658.md#sym-657272)

<a id="sym-657286"></a>

## FJsonImporter::CanImportJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 45 · prototype

```
bool FJsonImporter::CanImportJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0658.md#sym-657252)

<a id="sym-657287"></a>

## FJsonImporter::ParseJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 47 · prototype

```
TSharedPtr<FJsonObject> FJsonImporter::ParseJsonString(const FString & JsonString,FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0658.md#sym-657253)

<a id="sym-657288"></a>

## FJsonImporter::IterValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 50 · prototype

```
TValueIterator FJsonImporter::IterValue(TSharedPtr<FJsonValue> Field)
```

[Разбор связанной реализации](symbols-0658.md#sym-657254)

Комментарий исходника

```
helpful way to iterate a vaule or field if you're not sure if it's an array or a single value
```

<a id="sym-657289"></a>

## FJsonImporter::IterField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 51 · prototype

```
TValueIterator FJsonImporter::IterField(TSharedPtr<FJsonObject> Object,const FString & FieldName)
```

[Разбор связанной реализации](symbols-0658.md#sym-657255)

<a id="sym-657290"></a>

## FJsonImporter::TryGetObjectField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 53 · prototype

```
bool FJsonImporter::TryGetObjectField(TSharedPtr<FJsonObject> Object,const FString & FieldName,TSharedPtr<FJsonObject> & OutObject)
```

[Разбор связанной реализации](symbols-0658.md#sym-657256)

<a id="sym-657291"></a>

## FJsonImporter::TryGetBoolField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 56 · prototype

```
bool FJsonImporter::TryGetBoolField(TSharedPtr<FJsonObject> Object,const FString & FieldName,bool & OutBool,bool Default=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657257)

Комментарий исходника

```
shortcut to reading a number as a bool
```

<a id="sym-657292"></a>

## FJsonImporter::TryGetStringField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 58 · prototype

```
bool FJsonImporter::TryGetStringField(TSharedPtr<FJsonObject> Object,const FString & FieldName,FString & OutString,const FString & Default=kEmptyString)
```

[Разбор связанной реализации](symbols-0658.md#sym-657258)

<a id="sym-657293"></a>

## FJsonImporter::TryGetNameField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 60 · prototype

```
bool FJsonImporter::TryGetNameField(TSharedPtr<FJsonObject> Object,const FString & FildName,FName & OutName,const FName & Default=NAME_None)
```

[Разбор связанной реализации](symbols-0658.md#sym-657259)

<a id="sym-657294"></a>

## FJsonImporter::TryGetNumberField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 63 · prototype

```
bool FJsonImporter::TryGetNumberField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutNumber,T Default=static_cast<T> (0))
```

[Разбор связанной реализации](symbols-0658.md#sym-657305)

<a id="sym-657295"></a>

## FJsonImporter::TryGetNumberField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 66 · prototype

```
bool FJsonImporter::TryGetNumberField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutNumber,TFunction<T (T)> Conversion,T Default=static_cast<T> (0))
```

[Разбор связанной реализации](symbols-0658.md#sym-657306)

<a id="sym-657296"></a>

## FJsonImporter::TryGetEnumField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 69 · prototype

```
bool FJsonImporter::TryGetEnumField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutEnum,T Default)
```

[Разбор связанной реализации](symbols-0658.md#sym-657307)

<a id="sym-657297"></a>

## FJsonImporter::TryGetObject

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 71 · prototype

```
bool FJsonImporter::TryGetObject(TSharedPtr<FJsonValue> Field,TSharedPtr<FJsonObject> & OutObject)
```

[Разбор связанной реализации](symbols-0658.md#sym-657260)

<a id="sym-657298"></a>

## FJsonImporter::TryGetBool

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 74 · prototype

```
bool FJsonImporter::TryGetBool(TSharedPtr<FJsonValue> Field,bool & OutBool,bool Default=false)
```

[Разбор связанной реализации](symbols-0658.md#sym-657261)

Комментарий исходника

```
shortcut to reading a number as a bool
```

<a id="sym-657299"></a>

## FJsonImporter::TryGetString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 76 · prototype

```
bool FJsonImporter::TryGetString(TSharedPtr<FJsonValue> Field,FString & OutString,const FString & Default=kEmptyString)
```

[Разбор связанной реализации](symbols-0658.md#sym-657262)

<a id="sym-657300"></a>

## FJsonImporter::TryGetNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 79 · prototype

```
bool FJsonImporter::TryGetNumber(TSharedPtr<FJsonValue> Field,T & OutNumber,T Default=static_cast<T> (0))
```

[Разбор связанной реализации](symbols-0658.md#sym-657308)

<a id="sym-657301"></a>

## FJsonImporter::TryGetNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 82 · prototype

```
bool FJsonImporter::TryGetNumber(TSharedPtr<FJsonValue> Field,T & OutNumber,TFunction<T (T)> Conversion,T Default=static_cast<T> (0))
```

[Разбор связанной реализации](symbols-0658.md#sym-657309)

<a id="sym-657302"></a>

## FJsonImporter::TryGetEnum

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 85 · prototype

```
bool FJsonImporter::TryGetEnum(TSharedPtr<FJsonValue> Field,T & OutEnum,T Default)
```

[Разбор связанной реализации](symbols-0658.md#sym-657310)

<a id="sym-657303"></a>

## FJsonImporter::ParseEnum

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 88 · prototype

```
bool FJsonImporter::ParseEnum(const FString & JsonString,T & OutEnum)
```

[Разбор связанной реализации](symbols-0658.md#sym-657311)

<a id="sym-657304"></a>

## FJsonImporter::EnumToJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 91 · prototype

```
bool FJsonImporter::EnumToJsonString(const T InEnum,FString & OutJsonString)
```

[Разбор связанной реализации](symbols-0658.md#sym-657312)

<a id="sym-657305"></a>

## FJsonImporter::TryGetNumberField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 95 · function

```
bool FJsonImporter::TryGetNumberField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutNumber,T Default)
```

AST · строки 95–108

```
97 Вызывает check(Object)
98 Если (Object->TryGetNumberField(FieldName, OutNumber))
100   Возвращает true
102 Иначе
104   Записывает в OutNumber значение Default
107 Возвращает false
```

<a id="sym-657306"></a>

## FJsonImporter::TryGetNumberField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 111 · function

```
bool FJsonImporter::TryGetNumberField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutNumber,TFunction<T (T)> Conversion,T Default)
```

AST · строки 111–121

```
113 Вызывает check(Object)
114 Объявляет — T BaseNumber;
115 Если (TryGetNumberField(Object, FieldName, BaseNumber, Default))
117   Записывает в OutNumber значение Conversion(BaseNumber)
118   Возвращает true
120 Возвращает false
```

<a id="sym-657307"></a>

## FJsonImporter::TryGetEnumField

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 124 · function

```
bool FJsonImporter::TryGetEnumField(TSharedPtr<FJsonObject> Object,const FString & FieldName,T & OutEnum,T Default)
```

AST · строки 124–143

```
126 Вызывает check(Object)
127 Записывает в OutEnum значение Default
128 Объявляет — FString JsonString;
129 Объявляет — int Index;
130 Если (Object->TryGetStringField(FieldName, JsonString))
132   Возвращает ParseEnum<T>(JsonString, OutEnum)
134 Иначе
134   Если (Object->TryGetNumberField(FieldName, Index))
137     Записывает в OutEnum значение static_cast<T>(Index)
138     Возвращает true
142 Возвращает false
```

<a id="sym-657308"></a>

## FJsonImporter::TryGetNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 146 · function

```
bool FJsonImporter::TryGetNumber(TSharedPtr<FJsonValue> Field,T & OutNumber,T Default)
```

AST · строки 146–159

```
148 Вызывает check(Field)
149 Если (Field->TryGetNumber(OutNumber))
151   Возвращает true
153 Иначе
155   Записывает в OutNumber значение Default
158 Возвращает false
```

<a id="sym-657309"></a>

## FJsonImporter::TryGetNumber

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 162 · function

```
bool FJsonImporter::TryGetNumber(TSharedPtr<FJsonValue> Field,T & OutNumber,TFunction<T (T)> Conversion,T Default)
```

AST · строки 162–172

```
164 Вызывает check(Field)
165 Объявляет — T BaseNumber;
166 Если (TryGetNumber(Field, OutNumber, Default))
168   Записывает в OutNumber значение Conversion(BaseNumber)
169   Возвращает true
171 Возвращает false
```

<a id="sym-657310"></a>

## FJsonImporter::TryGetEnum

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 175 · function

```
bool FJsonImporter::TryGetEnum(TSharedPtr<FJsonValue> Field,T & OutEnum,T Default)
```

AST · строки 175–191

```
177 Вызывает check(Field)
178 Записывает в OutEnum значение Default
179 Объявляет — FString JsonString;
180 Объявляет — int Index;
181 Если (Field->TryGetString(JsonString))
183   Возвращает ParseEnum(JsonString, OutEnum)
185 Если (Field->TryGetNumber(Index))
187   Записывает в OutEnum значение static_cast<T>(Index)
188   Возвращает true
190 Возвращает false
```

<a id="sym-657311"></a>

## FJsonImporter::ParseEnum

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 194 · function

```
bool FJsonImporter::ParseEnum(const FString & JsonString,T & OutEnum)
```

AST · строки 194–223

```
196 Если (JsonString.IsEmpty())
198   Возвращает false
201 Если (UEnum* Enum = StaticEnum<T>())
203   Цикл — for (int32 idx = 0; idx < Enum->NumEnums(); ++idx)
205     Объявляет — FString EnumString;
206     Если (Enum->HasMetaData(TEXT("Json"), idx))
208       Записывает в EnumString значение Enum->GetMetaData(TEXT("Json"), idx)
210     Иначе
212       Записывает в EnumString значение Enum->GetNameStringByIndex(idx)
215     Если (!EnumString.IsEmpty() && EnumString.Equals(JsonString))
217       Записывает в OutEnum значение static_cast<T>(idx)
218       Возвращает true
222 Возвращает false
```

<a id="sym-657312"></a>

## FJsonImporter::EnumToJsonString

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/JsonImporterHelper.h, строка 226 · function

```
bool FJsonImporter::EnumToJsonString(const T InEnum,FString & OutJsonString)
```

AST · строки 226–238

```
228 Если (UEnum* Enum = StaticEnum<T>())
230   Объявляет — int idx = (int)InEnum;
231   Если (Enum->HasMetaData(TEXT("Json"), idx))
233     Записывает в OutJsonString значение Enum->GetMetaData(TEXT("Json"), idx)
234     Возвращает true
237 Возвращает false
```

<a id="sym-657313"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 14 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> SettingsJson,FKeyzoneSettings & Settings)
```

AST · строки 14–57

```
16 Объявляет — FKeyzoneSettings Defaults;
17 Вызывает TryGetNumberField(SettingsJson, "root_note", Settings.RootNote, Defaults.RootNote)
18 Вызывает TryGetNumberField(SettingsJson, "min_note", Settings.MinNote, Defaults.MinNote)
19 Вызывает TryGetNumberField(SettingsJson, "max_note", Settings.MaxNote, Defaults.MaxNote)
20 Вызывает TryGetBoolField(SettingsJson, "unpitched", Settings.bUnpitched, Defaults.bUnpitched)
21 Вызывает TryGetBoolField(SettingsJson, "velocity_to_volume", Settings.bVelocityToGain, Defaults.bVelocityToGain)
23 Вызывает TryParseJson(SettingsJson, Settings.TimeStretchConfig)
25 Объявляет — const TSharedPtr<FJsonObject>* TimeStretchJson = nullptr;
26 Если (SettingsJson->TryGetObjectField(TEXT("timestretch_settings"), TimeStretchJson))
28   Вызывает TryParseJson(*TimeStretchJson, Settings.TimeStretchConfig)
31 Вызывает TryGetNumberField(SettingsJson, "random_weight", Settings.RandomWeight, Defaults.RandomWeight)
32 Вызывает TryGetNumberField(SettingsJson, "min_velocity", Settings.MinVelocity, Defaults.MinVelocity)
33 Вызывает TryGetNumberField(SettingsJson, "max_velocity", Settings.MaxVelocity, Defaults.MaxVelocity)
34 Объявляет — float VolumeDb;
35 Вызывает TryGetNumberField(SettingsJson, "volume", VolumeDb, HarmonixDsp::kDbSilence)
36 Вызывает Settings.SetVolumeDb(VolumeDb)
38 Объявляет — const TSharedPtr<FJsonObject>* PanJson = nullptr;
39 Если (SettingsJson->TryGetObjectField(TEXT("pan"), PanJson))
41   Вызывает TryParseJson(*PanJson, Settings.Pan)
44 Вызывает TryGetNumberField(SettingsJson, "fine_tune", Settings.FineTuneCents, Defaults.FineTuneCents)
46 Вызывает TryGetBoolField(SettingsJson, "is_note_off_zone", Settings.bIsNoteOffZone, Defaults.bIsNoteOffZone)
47 Вызывает TryGetNumberField(SettingsJson, "priority", Settings.Priority, Defaults.Priority)
49 Вызывает TryGetStringField(SettingsJson, "sample_path", Settings.SamplePath)
51 Вызывает TryGetNumberField(SettingsJson, "start_offset_frame", Settings.SampleStartOffset, Defaults.SampleStartOffset)
52 Вызывает TryGetNumberField(SettingsJson, "end_offset_frame", Settings.SampleEndOffset, Defaults.SampleEndOffset)
54 Вызывает TryGetBoolField(SettingsJson, "singleton", Settings.UseSingletonVoicePool)
56 Возвращает true
```

<a id="sym-657314"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 59 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FTimeStretchConfig & TimeStretchConfig)
```

AST · строки 59–95

```
61 Объявляет — FTimeStretchConfig Defaults;
62 Объявляет — bool MaintainFormant = false;
63 Вызывает TryGetBoolField(JsonObj, "maintain_time", TimeStretchConfig.bMaintainTime, Defaults.bMaintainTime)
64 Вызывает TryGetBoolField(JsonObj, "maintain_formant", MaintainFormant)
66 Объявляет — const UStretcherAndPitchShifterFactoryConfig* FactoryConfig = GetDefault<UStretcherAndPitchShifterFactoryConfig>();
67 Вызывает check(FactoryConfig)
69 Объявляет — FName AlgorithmName = FactoryConfig->DefaultFactory.Name;
70 Вызывает TryGetNameField(JsonObj, "algorithm", AlgorithmName, AlgorithmName)
72 Если (AlgorithmName == "default")
74   Записывает в TimeStretchConfig.PitchShifter значение FactoryConfig->DefaultFactory
76 Иначе
76   Если (const FPitchShifterNameRedirect* Redirect = FactoryConfig->FindFactoryNameRedirect(AlgorithmName))
78     Записывает в TimeStretchConfig.PitchShifter значение Redirect->NewName
80   Иначе
82     Записывает в TimeStretchConfig.PitchShifter значение AlgorithmName
85 Вызывает TryGetBoolField(JsonObj, "sync_tempo", TimeStretchConfig.bSyncTempo, Defaults.bSyncTempo)
86 Вызывает TryGetNumberField(JsonObj, "orig_tempo", TimeStretchConfig.OriginalTempo, Defaults.OriginalTempo)
88 Объявляет — int16 EnvelopeOrder = 0;
89 Вызывает JsonObj->TryGetNumberField(TEXT("envelope_order"), EnvelopeOrder)
91 Вызывает TimeStretchConfig.PitchShifterOptions.Add("EnvelopeOrder", EnvelopeOrder)
92 Вызывает TimeStretchConfig.PitchShifterOptions.Add("MaintainFormant", MaintainFormant)
94 Возвращает true
```

<a id="sym-657315"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 97 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FPannerDetails & OutPanDetails)
```

AST · строки 97–119

```
99 Объявляет — FPannerDetails Defaults;
100 Вызывает TryGetEnumField(JsonObj, "mode", OutPanDetails.Mode, Defaults.Mode)
101 Выбор ветви — switch (OutPanDetails.Mode)
103   Ветка EPannerMode::LegacyStereo
104   Ветка EPannerMode::Stereo
105     Вызывает TryGetNumberField(JsonObj, "position", OutPanDetails.Detail.Pan, Defaults.Detail.Pan)
106     Записывает в OutPanDetails.Detail.EdgeProximity значение 0.0f
107     Возвращает true
108   Ветка EPannerMode::Surround
109   Ветка EPannerMode::PolarSurround
110     Вызывает TryGetNumberField(JsonObj, "position", OutPanDetails.Detail.Pan, Defaults.Detail.Pan)
111     Вызывает TryGetNumberField(JsonObj, "edge_proximity", OutPanDetails.Detail.EdgeProximity, Defaults.Detail.EdgeProximity)
112     Возвращает true
114   Ветка EPannerMode::DirectAssignment
115     Вызывает TryGetEnumField(JsonObj, "position", OutPanDetails.Detail.ChannelAssignment, ESpeakerChannelAssignment::LeftFront)
116     Возвращает true
118 Возвращает false
```

<a id="sym-657316"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 121 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FFusionPatchSettings & PatchSettings)
```

AST · строки 121–278

```
123 Объявляет — FFusionPatchSettings Defaults;
124 Вызывает TryGetNumberField(JsonObj, "volume", PatchSettings.VolumeDb, HarmonixDsp::kDbSilence)
126 Вызывает TryParseJson(JsonObj, PatchSettings.PannerDetails)
128 Вызывает TryGetNumberField(JsonObj, "start_point", PatchSettings.StartPointOffsetMs, Defaults.StartPointOffsetMs)
129 Вызывает TryGetNumberField(JsonObj, "fine_tune", PatchSettings.FineTuneCents, Defaults.FineTuneCents)
130 Вызывает TryGetNumberField(JsonObj, "voice_limit", PatchSettings.MaxVoices, 8)
131 Вызывает TryGetEnumField(JsonObj, "layer_select_mode", PatchSettings.KeyzoneSelectMode, EKeyzoneSelectMode::Layers)
134 Записывает в PatchSettings.DownPitchBendCents значение -700.0f
135 Записывает в PatchSettings.UpPitchBendCents значение 700.0f
136 Объявляет — TSharedPtr<FJsonObject> PitchBendObj;
137 Если (TryGetObjectField(JsonObj, "pitch_bend", PitchBendObj))
139   Объявляет — const TArray<TSharedPtr<FJsonValue>>* RangeValues;
140   Если (PitchBendObj->TryGetArrayField(TEXT("range"), RangeValues))
142     Если (ensure(RangeValues->Num() == 2))
144       Вызывает TryGetNumber((*RangeValues)[0], PatchSettings.DownPitchBendCents, Defaults.DownPitchBendCents)
145       Вызывает TryGetNumber((*RangeValues)[1], PatchSettings.UpPitchBendCents, Defaults.UpPitchBendCents)
150 Объявляет — int32 AdsrIdx = -1;
151 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "adsrs"))
153   Операция — ++AdsrIdx
154   Если (AdsrIdx >= FFusionPatchSettings::kNumAdsrs)
155     Выходит из ближайшего цикла или switch — break;
157   Объявляет — TSharedPtr<FJsonObject> AdsrObj;
158   Если (!TryGetObject(ArrayValue, AdsrObj))
159     Переходит к следующей итерации — continue;
161   Объявляет — TSharedPtr<FJsonObject> AdsrValue;
162   Если (!TryGetObjectField(AdsrObj, "adsr", AdsrValue))
163     Переходит к следующей итерации — continue;
165   Объявляет — FAdsrSettings& AdsrSettings = PatchSettings.Adsr[AdsrIdx];
166   Если (!TryParseJson(AdsrValue, AdsrSettings))
167     Переходит к следующей итерации — continue;
170   Если (AdsrSettings.Target == EAdsrTarget::Invalid)
172     Записывает в AdsrSettings.Target значение EAdsrTarget::Volume
173     Записывает в AdsrSettings.Depth значение 1.0f
174     Записывает в AdsrSettings.IsEnabled значение true
177   Вызывает AdsrSettings.Calculate()
181 Объявляет — int LfoIdx = -1;
182 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "lfos"))
184   Операция — ++LfoIdx
186   Если (!ensure(LfoIdx < FFusionPatchSettings::kNumLfos))
187     Выходит из ближайшего цикла или switch — break;
189   Объявляет — TSharedPtr<FJsonObject> LfoObj;
190   Если (!TryGetObject(ArrayValue, LfoObj))
191     Переходит к следующей итерации — continue;
193   Объявляет — TSharedPtr<FJsonObject> LfoValue;
194   Если (!TryGetObjectField(LfoObj, "lfo", LfoValue))
195     Переходит к следующей итерации — continue;
197   Объявляет — FLfoSettings& LfoSettings = PatchSettings.Lfo[LfoIdx];
199   Если (!TryParseJson(LfoValue, LfoSettings))
200     Переходит к следующей итерации — continue;
202   Если (!LfoValue->HasField(TEXT("target")))
205     Если (LfoIdx == 0)
206       Записывает в LfoSettings.Target значение ELfoTarget::Pan
207     Иначе
207       Если (LfoIdx == 1)
208         Записывает в LfoSettings.Target значение ELfoTarget::Pitch
213 Объявляет — TSharedPtr<FJsonObject> FilterObj;
214 Если (TryGetObjectField(JsonObj, "filter", FilterObj))
216   Вызывает TryParseJson(FilterObj, PatchSettings.Filter)
218 Иначе
220   Записывает в PatchSettings.Filter.IsEnabled значение false
224 Объявляет — int RandomizerIdx = -1;
225 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "randomizers"))
227   Операция — ++RandomizerIdx
228   Если (!ensure(RandomizerIdx < FFusionPatchSettings::kNumRandomizers))
229     Выходит из ближайшего цикла или switch — break;
231   Объявляет — TSharedPtr<FJsonObject> RandomizerObj;
232   Если (!TryGetObject(ArrayValue, RandomizerObj))
233     Переходит к следующей итерации — continue;
235   Объявляет — TSharedPtr<FJsonObject> RandomizerValue;
236   Если (!TryGetObjectField(RandomizerObj, "modulator", RandomizerValue))
237     Переходит к следующей итерации — continue;
239   Вызывает TryParseJson(RandomizerValue, PatchSettings.Randomizer[RandomizerIdx])
244 Объявляет — int ModIdx = -1;
245 Перебор — for (TSharedPtr<FJsonValue> ArrayValue : IterField(JsonObj, "velocity_mods"))
247   Операция — ++ModIdx
248   Если (!ensure(ModIdx < FFusionPatchSettings::kNumModulators))
249     Выходит из ближайшего цикла или switch — break;
251   Объявляет — TSharedPtr<FJsonObject> VelocityModObj;
252   Если (!TryGetObject(ArrayValue, VelocityModObj))
253     Переходит к следующей итерации — continue;
255   Объявляет — TSharedPtr<FJsonObject> VelocityModValue;
256   Если (!TryGetObjectField(VelocityModObj, "modulator", VelocityModValue))
257     Переходит к следующей итерации — continue;
259   Вызывает TryParseJson(VelocityModValue, PatchSettings.VelocityModulator[ModIdx])
264 Объявляет — TSharedPtr<FJsonObject> PortamentoObj;
265 Если (TryGetObjectField(JsonObj, "portamento", PortamentoObj))
267   Вызывает TryParseJson(PortamentoObj, PatchSettings.Portamento)
269 Иначе
271   Записывает в PatchSettings.Portamento.IsEnabled значение false
272   Записывает в PatchSettings.Portamento.Mode значение EPortamentoMode::Legato
273   Записывает в PatchSettings.Portamento.Seconds значение 0.0f
277 Возвращает true
```

<a id="sym-657317"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 280 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FAdsrSettings & AdsrSettings)
```

AST · строки 280–296

```
283 Объявляет — static TFunction<float(float)> MsToSec = [](float Ms) { return Ms * 0.001f; };
284 Вызывает TryGetEnumField(JsonObj, "target", AdsrSettings.Target, EAdsrTarget::Invalid)
285 Вызывает TryGetNumberField(JsonObj, "depth", AdsrSettings.Depth, 0.0f)
286 Вызывает TryGetBoolField(JsonObj, "enabled", AdsrSettings.IsEnabled, false)
287 Вызывает TryGetNumberField(JsonObj, "attack", AdsrSettings.AttackTime, MsToSec, 1.0f)
288 Вызывает TryGetNumberField(JsonObj, "attack_curve", AdsrSettings.AttackCurve, 0.0f)
289 Вызывает TryGetNumberField(JsonObj, "decay", AdsrSettings.DecayTime, MsToSec, 1.0f)
290 Вызывает TryGetNumberField(JsonObj, "decay_curve", AdsrSettings.DecayCurve, 0.0f)
291 Вызывает TryGetNumberField(JsonObj, "sustain", AdsrSettings.SustainLevel, 1.0f)
292 Вызывает TryGetNumberField(JsonObj, "release", AdsrSettings.ReleaseTime, MsToSec, 1.0f)
293 Вызывает TryGetNumberField(JsonObj, "release_curve", AdsrSettings.ReleaseCurve, 0.0f)
295 Возвращает true
```

<a id="sym-657318"></a>

## FSettingsJsonImporter::TryParseJson::__anon224ca0990102

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 283 · function

```
FSettingsJsonImporter::TryParseJson::__anon224ca0990102(float Ms)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — []
283 Возвращает Ms * 0.001f
```

<a id="sym-657319"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 298 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FLfoSettings & LfoSettings)
```

AST · строки 298–311

```
300 Вызывает TryGetEnumField(JsonObj, "target", LfoSettings.Target, ELfoTarget::None)
301 Вызывает TryGetNumberField(JsonObj, "frequency", LfoSettings.Freq)
302 Вызывает TryGetNumberField(JsonObj, "depth", LfoSettings.Depth)
303 Вызывает TryGetBoolField(JsonObj, "enabled", LfoSettings.IsEnabled)
304 Вызывает TryGetEnumField(JsonObj, "shape", LfoSettings.Shape, EWaveShape::None)
305 Вызывает TryGetBoolField(JsonObj, "retrigger", LfoSettings.ShouldRetrigger, false)
306 Вызывает TryGetNumberField(JsonObj, "initial_phase", LfoSettings.InitialPhase, 0.0f)
307 Вызывает TryGetBoolField(JsonObj, "beat_sync", LfoSettings.BeatSync, false)
308 Вызывает TryGetNumberField(JsonObj, "tempo", LfoSettings.TempoBPM, 120.0f)
310 Возвращает true
```

<a id="sym-657320"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 313 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FBiquadFilterSettings & Filter)
```

AST · строки 313–322

```
315 Вызывает TryGetBoolField(JsonObj, "enabled", Filter.IsEnabled)
316 Вызывает TryGetEnumField(JsonObj, "type", Filter.Type, EBiquadFilterType::None)
317 Вызывает TryGetNumberField(JsonObj, "frequency", Filter.Freq)
318 Вызывает TryGetNumberField(JsonObj, "q", Filter.Q)
319 Вызывает TryGetNumberField(JsonObj, "gain_db", Filter.DesignedDBGain, 0.0f)
321 Возвращает true
```

<a id="sym-657321"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 324 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FModulatorSettings & ModulatorSettings)
```

AST · строки 324–330

```
326 Вызывает TryGetEnumField(JsonObj, "target", ModulatorSettings.Target, EModulatorTarget::None)
327 Вызывает TryGetNumberField(JsonObj, "range", ModulatorSettings.Range, 0.0f)
328 Вызывает TryGetNumberField(JsonObj, "depth", ModulatorSettings.Depth, 0.0f)
329 Возвращает true
```

<a id="sym-657322"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.cpp, строка 332 · function

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,FPortamentoSettings & PortamentoSettings)
```

AST · строки 332–338

```
334 Вызывает TryGetBoolField(JsonObj, "enabled", PortamentoSettings.IsEnabled, false)
335 Вызывает TryGetEnumField(JsonObj, "mode", PortamentoSettings.Mode, EPortamentoMode::Legato)
336 Вызывает TryGetNumberField(JsonObj, "time", PortamentoSettings.Seconds, 0.0f)
337 Возвращает true
```

<a id="sym-657323"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 13 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FKeyzoneSettings & OutSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657313)

<a id="sym-657324"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 15 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FPannerDetails & OutPanDetails)
```

[Разбор связанной реализации](symbols-0658.md#sym-657315)

<a id="sym-657325"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 17 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FTimeStretchConfig & TimeStretchConfig)
```

[Разбор связанной реализации](symbols-0658.md#sym-657314)

<a id="sym-657326"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 19 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FFusionPatchSettings & PatchSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657316)

<a id="sym-657327"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 21 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FAdsrSettings & AdsrSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657317)

<a id="sym-657328"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 23 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FLfoSettings & LfoSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657319)

<a id="sym-657329"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 25 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FBiquadFilterSettings & FilterSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657320)

<a id="sym-657330"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 27 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FModulatorSettings & ModulatorSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657321)

<a id="sym-657331"></a>

## FSettingsJsonImporter::TryParseJson

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/SettingsJsonImporter.h, строка 29 · prototype

```
bool FSettingsJsonImporter::TryParseJson(TSharedPtr<FJsonObject> JsonObj,struct FPortamentoSettings & PortamentoSettings)
```

[Разбор связанной реализации](symbols-0658.md#sym-657322)

<a id="sym-657332"></a>

## SMinMaxSlider::Construct

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 5 · function

```
void SMinMaxSlider::Construct(const FArguments & InDeclaration)
```

AST · строки 5–20

```
7 Вызывает SSlider::Construct(SSlider::FArguments() .MinValue(InDeclaration._MinValue) .MaxValue(InDeclaration._MaxValue) )
12 Записывает в LowerHandleValue значение InDeclaration._LowerHandleValue
13 Записывает в UpperHandleValue значение InDeclaration._UpperHandleValue
14 Записывает в OnLowerHandleValueChanged значение InDeclaration._OnLowerHandleValueChanged
15 Записывает в OnUpperHandleValueChanged значение InDeclaration._OnUpperHandleValueChanged
16 Записывает в IndentHandleAttribute значение InDeclaration._IndentHandle
17 Записывает в SliderBarColorAttribute значение InDeclaration._SliderBarColor
18 Записывает в SliderLowerHandleColorAttribute значение InDeclaration._SliderLowerHandleColor
19 Записывает в SliderUpperHandleColorAttribute значение InDeclaration._SliderUpperHandleColor
```

<a id="sym-657333"></a>

## SMinMaxSlider::GetLowerNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 22 · function

```
float SMinMaxSlider::GetLowerNormalizedValue() const
```

AST · строки 22–32

```
24 Если (MaxValue == MinValue)
26   Возвращает 1.0f
28 Иначе
30   Возвращает (LowerHandleValue.Get() - MinValue) / (MaxValue - MinValue)
```

<a id="sym-657334"></a>

## SMinMaxSlider::GetUpperNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 35 · function

```
float SMinMaxSlider::GetUpperNormalizedValue() const
```

AST · строки 35–45

```
37 Если (MaxValue == MinValue)
39   Возвращает 1.0f
41 Иначе
43   Возвращает (UpperHandleValue.Get() - MinValue) / (MaxValue - MinValue)
```

<a id="sym-657335"></a>

## SMinMaxSlider::SetLowerValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 47 · function

```
void SMinMaxSlider::SetLowerValue(TAttribute<float> InValueAttribute)
```

AST · строки 47–51

```
49 Объявляет — float NewLowerValue = InValueAttribute.Get() <= UpperHandleValue.Get() ? InValueAttribute.Get() : UpperHandleValue.Get();
50 Вызывает LowerHandleValue.Set(NewLowerValue)
```

<a id="sym-657336"></a>

## SMinMaxSlider::SetUpperValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 53 · function

```
void SMinMaxSlider::SetUpperValue(TAttribute<float> InValueAttribute)
```

AST · строки 53–57

```
55 Объявляет — float NewUpperValue = InValueAttribute.Get() >= LowerHandleValue.Get() ? InValueAttribute.Get() : LowerHandleValue.Get();
56 Вызывает UpperHandleValue.Set(NewUpperValue)
```

<a id="sym-657337"></a>

## SMinMaxSlider::OnSliderValueChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 59 · function

```
void SMinMaxSlider::OnSliderValueChanged(float NewValue)
```

AST · строки 59–69

```
61 Если (CurrentHandle == ESliderHandle::LowerHandle)
63   Вызывает OnLowerHandleValueChanged.ExecuteIfBound(NewValue)
65 Если (CurrentHandle == ESliderHandle::UpperHandle)
67   Вызывает OnUpperHandleValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-657338"></a>

## SMinMaxSlider::CalculateLowerHandlePosition

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 71 · function

```
FVector2D SMinMaxSlider::CalculateLowerHandlePosition(const FGeometry & HandleGeometry,float Value) const
```

AST · строки 71–80

```
73 Объявляет — const float ClampedValue = FMath::Clamp(GetLowerNormalizedValue(), 0.0f, 1.0f);
75 Объявляет — float XPosition = ClampedValue * HandleGeometry.GetLocalSize().X;
77 Объявляет — float YPosition = HandleGeometry.GetLocalSize().Y * 0.5f;
79 Возвращает FVector2D(XPosition, YPosition)
```

<a id="sym-657339"></a>

## SMinMaxSlider::CalculateUpperHandlePosition

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 82 · function

```
FVector2D SMinMaxSlider::CalculateUpperHandlePosition(const FGeometry & HandleGeometry,float Value) const
```

AST · строки 82–91

```
84 Объявляет — const float ClampedValue = FMath::Clamp(GetUpperNormalizedValue(), 0.0f, 1.0f);
86 Объявляет — float XPosition = ClampedValue * HandleGeometry.GetLocalSize().X;
88 Объявляет — float YPosition = HandleGeometry.GetLocalSize().Y * 0.5f;
90 Возвращает FVector2D(XPosition, YPosition)
```

<a id="sym-657340"></a>

## SMinMaxSlider::DetermineClickedHandle

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 93 · function

```
SMinMaxSlider::ESliderHandle SMinMaxSlider::DetermineClickedHandle(const FGeometry & HandleGeometry,const FVector2D & LocalMousePosition) const
```

AST · строки 93–108

```
95 Объявляет — FVector2D LowerHandlePos = CalculateLowerHandlePosition(HandleGeometry, LowerHandleValue.Get());
96 Объявляет — FVector2D UpperHandlePos = CalculateUpperHandlePosition(HandleGeometry, UpperHandleValue.Get());
98 Объявляет — float LowerHandleDistance = FVector2D::DistSquared(LowerHandlePos, LocalMousePosition);
99 Объявляет — float UpperHandleDistance = FVector2D::DistSquared(UpperHandlePos, LocalMousePosition);
101 Если (LowerHandleDistance < UpperHandleDistance)
103   Возвращает ESliderHandle::LowerHandle
105 Иначе
106   Возвращает ESliderHandle::UpperHandle
```

<a id="sym-657341"></a>

## SMinMaxSlider::OnPaint

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 110 · function

```
int32 SMinMaxSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 110–193

```
112 Объявляет — const float AllottedWidth = Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y;
113 Объявляет — const float AllottedHeight = Orientation == Orient_Horizontal ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
115 Объявляет — float HandleRotation;
116 Объявляет — FVector2f HandleTopRightPoint;
117 Объявляет — FVector2f HandleTopLeftPoint;
118 Объявляет — FVector2f SliderStartPoint;
119 Объявляет — FVector2f SliderEndPoint;
122 Объявляет — const FVector2f HandleSize = GetThumbImage()->ImageSize;
123 Объявляет — const FVector2f HalfHandleSize = 0.5f * HandleSize;
124 Объявляет — const float Indentation = IndentHandleAttribute.Get() ? HandleSize.X : 0.0f;
127 Объявляет — const float SliderPercent = FMath::Clamp(GetLowerNormalizedValue(), 0.0f, 1.0f);
128 Объявляет — const float UpperSliderPercent = FMath::Clamp(GetUpperNormalizedValue(), 0.0f, 1.0f);
130 Объявляет — const float SliderLength = AllottedWidth - (Indentation + HandleSize.X);
131 Объявляет — const float SliderHandleOffset = SliderPercent * SliderLength;
132 Объявляет — const float SliderUpperHandleOffset = UpperSliderPercent * SliderLength;
133 Объявляет — const float SliderY = 0.5f * AllottedHeight;
135 Записывает в HandleRotation значение 0.0f
136 Записывает в HandleTopRightPoint значение FVector2f(SliderUpperHandleOffset + (0.5f * Indentation), SliderY - HalfHandleSize.Y)
137 Записывает в HandleTopLeftPoint значение FVector2f(SliderHandleOffset + (0.5f * Indentation), SliderY - HalfHandleSize.Y)
139 Записывает в SliderStartPoint значение FVector2f(HalfHandleSize.X, SliderY)
140 Записывает в SliderEndPoint значение FVector2f(AllottedWidth - HalfHandleSize.X, SliderY)
142 Объявляет — FGeometry SliderGeometry = AllottedGeometry;
145 Если (Orientation == Orient_Vertical)
147   Объявляет — FSlateRenderTransform SlateRenderTransform = TransformCast<FSlateRenderTransform>(Concatenate(Inverse(FVector2f(AllottedWidth, 0)), FQuat2D(FMath::DegreesToRadians(-90.0f))));
148   Записывает в SliderGeometry значение AllottedGeometry.MakeChild( FVector2f(AllottedWidth, AllottedHeight), FSlateLayoutTransform(), SlateRenderTransform, FVector2f::ZeroVector)
154 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
155 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
158 Объявляет — auto BarTopLeft = FVector2f(SliderStartPoint.X, SliderStartPoint.Y - Style->BarThickness * 0.5f);
159 Объявляет — auto BarSize = FVector2f(SliderEndPoint.X - SliderStartPoint.X, Style->BarThickness);
160 Объявляет — auto BarImage = GetBarImage();
161 Объявляет — auto ThumbImage = GetThumbImage();
163 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(BarSize, FSlateLayoutTransform(BarTopLeft)), BarImage, DrawEffects, BarImage->GetTint(InWidgetStyle) * SliderBarColorAttribute.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
172 Операция — ++LayerId
175 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(GetThumbImage()->ImageSize, FSlateLayoutTransform(HandleTopLeftPoint)), ThumbImage, DrawEffects, ThumbImage->GetTint(InWidgetStyle) * SliderLowerHandleColorAttribute.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
183 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(GetThumbImage()->ImageSize, FSlateLayoutTransform(HandleTopRightPoint)), ThumbImage, DrawEffects, ThumbImage->GetTint(InWidgetStyle) * SliderUpperHandleColorAttribute.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
192 Возвращает LayerId
```

<a id="sym-657342"></a>

## SMinMaxSlider::PositionToValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 195 · function

```
float SMinMaxSlider::PositionToValue(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & AbsolutePosition)
```

AST · строки 195–242

```
197 Объявляет — float HandleValue = LowerHandleValue.Get();
198 Если (CurrentHandle == ESliderHandle::UpperHandle)
200   Записывает в HandleValue значение UpperHandleValue.Get()
203 Объявляет — const FVector2f LocalPosition = MyGeometry.AbsoluteToLocal(AbsolutePosition);
205 Объявляет — float RelativeValue;
206 Объявляет — float Denominator;
208 Объявляет — const float Indentation = SSlider::GetThumbImage()->ImageSize.X * (IndentHandleAttribute.Get() ? 2.f : 1.f);
209 Объявляет — const float HalfIndentation = 0.5f * Indentation;
211 Если (Orientation == Orient_Horizontal)
213   Записывает в Denominator значение MyGeometry.Size.X - Indentation
214   Записывает в RelativeValue значение (Denominator != 0.f) ? (LocalPosition.X - HalfIndentation) / Denominator : 0.f
216 Иначе
218   Записывает в Denominator значение MyGeometry.Size.Y - Indentation
220   Записывает в RelativeValue значение (Denominator != 0.f) ? ((MyGeometry.Size.Y - LocalPosition.Y) - HalfIndentation) / Denominator : 0.f
223 Записывает в RelativeValue значение FMath::Clamp(RelativeValue, 0.0f, 1.0f) * (MaxValue - MinValue) + MinValue
224 Если (bMouseUsesStep)
226   Объявляет — float direction = HandleValue - RelativeValue;
227   Объявляет — float CurrentStepSize = StepSize.Get();
228   Если (direction > CurrentStepSize / 2.0f)
230     Возвращает FMath::Clamp(HandleValue - CurrentStepSize, MinValue, MaxValue)
232   Иначе
232     Если (direction < CurrentStepSize / -2.0f)
234       Возвращает FMath::Clamp(HandleValue + CurrentStepSize, MinValue, MaxValue)
236     Иначе
238       Возвращает HandleValue
241 Возвращает RelativeValue
```

<a id="sym-657343"></a>

## SMinMaxSlider::CommitValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 244 · function

```
void SMinMaxSlider::CommitValue(float NewValue)
```

AST · строки 244–269

```
246 Объявляет — const float OldValue = GetValue();
248 Если (NewValue != OldValue)
250   Если (CurrentHandle == ESliderHandle::LowerHandle)
252     Вызывает SetLowerValue(NewValue)
254     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
256     Вызывает OnLowerHandleValueChanged.ExecuteIfBound(LowerHandleValue.Get())
259   Если (CurrentHandle == ESliderHandle::UpperHandle)
261     Вызывает SetUpperValue(NewValue)
263     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
265     Вызывает OnUpperHandleValueChanged.ExecuteIfBound(UpperHandleValue.Get())
```

<a id="sym-657344"></a>

## SMinMaxSlider::OnMouseButtonDown

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 271 · function

```
FReply SMinMaxSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 271–285

```
273 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
275   Объявляет — FVector2D LocalMousePosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
276   Записывает в CurrentHandle значение DetermineClickedHandle(MyGeometry, LocalMousePosition)
277   Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
279   Вызывает CommitValue(PositionToValue(MyGeometry, MouseEvent.GetScreenSpacePosition()))
281   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
284 Возвращает FReply::Unhandled()
```

<a id="sym-657345"></a>

## SMinMaxSlider::OnMouseButtonUp

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.cpp, строка 287 · function

```
FReply SMinMaxSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 287–300

```
290 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()))
292   Записывает в CurrentHandle значение ESliderHandle::None
293   Вызывает SetCursor(CachedCursor)
295   Возвращает FReply::Handled().ReleaseMouseCapture()
298 Возвращает FReply::Unhandled()
```

<a id="sym-657346"></a>

## SMinMaxSlider::SLATE_BEGIN_ARGS

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 16 · function

```
SMinMaxSlider::SLATE_BEGIN_ARGS(SMinMaxSlider)
```

AST · строки 16–25

```
17 Инициализирует — :_LowerHandleValue(0.0f) , _UpperHandleValue(1.0f) , _IndentHandle(true) , _SliderBarColor(FLinearColor::White) , _SliderLowerHandleColor(FLinearColor::White) , _SliderUpperHandleColor(FLinearColor::White) , _MinValue(0.0f) , _MaxValue(1.0f)
25 Пустое тело функции.
```

<a id="sym-657347"></a>

## SMinMaxSlider::SLATE_ATTRIBUTE

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 26 · prototype

```
SMinMaxSlider::SLATE_ATTRIBUTE(float,LowerHandleValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-657348"></a>

## SMinMaxSlider::GetLowerNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 41 · prototype

```
float SMinMaxSlider::GetLowerNormalizedValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657333)

<a id="sym-657349"></a>

## SMinMaxSlider::GetUpperNormalizedValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 42 · prototype

```
float SMinMaxSlider::GetUpperNormalizedValue() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657334)

<a id="sym-657350"></a>

## SMinMaxSlider::SetLowerValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 43 · prototype

```
void SMinMaxSlider::SetLowerValue(TAttribute<float> InValueAttribute)
```

[Разбор связанной реализации](symbols-0658.md#sym-657335)

<a id="sym-657351"></a>

## SMinMaxSlider::SetUpperValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 44 · prototype

```
void SMinMaxSlider::SetUpperValue(TAttribute<float> InValueAttribute)
```

[Разбор связанной реализации](symbols-0658.md#sym-657336)

<a id="sym-657352"></a>

## SMinMaxSlider::OnSliderValueChanged

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 45 · prototype

```
void SMinMaxSlider::OnSliderValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0658.md#sym-657337)

<a id="sym-657353"></a>

## SMinMaxSlider::CalculateLowerHandlePosition

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 55 · prototype

```
FVector2D SMinMaxSlider::CalculateLowerHandlePosition(const FGeometry & HandleGeometry,float Value) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657338)

<a id="sym-657354"></a>

## SMinMaxSlider::CalculateUpperHandlePosition

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 56 · prototype

```
FVector2D SMinMaxSlider::CalculateUpperHandlePosition(const FGeometry & HandleGeometry,float Value) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657339)

<a id="sym-657355"></a>

## SMinMaxSlider::DetermineClickedHandle

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 57 · prototype

```
ESliderHandle SMinMaxSlider::DetermineClickedHandle(const FGeometry & HandleGeometry,const FVector2D & LocalMousePosition) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657340)

<a id="sym-657356"></a>

## SMinMaxSlider::PositionToValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 58 · prototype

```
float SMinMaxSlider::PositionToValue(const FGeometry & MyGeometry,const UE::Slate::FDeprecateVector2DParameter & AbsolutePosition)
```

[Разбор связанной реализации](symbols-0658.md#sym-657342)

<a id="sym-657357"></a>

## SMinMaxSlider::CommitValue

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 60 · prototype

```
void SMinMaxSlider::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-0658.md#sym-657343)

<a id="sym-657358"></a>

## SMinMaxSlider::OnPaint

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 61 · prototype

```
int32 SMinMaxSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657341)

<a id="sym-657359"></a>

## SMinMaxSlider::OnMouseButtonDown

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 62 · prototype

```
FReply SMinMaxSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657344)

<a id="sym-657360"></a>

## SMinMaxSlider::OnMouseButtonUp

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Private/Widgets/SMinMaxSlider.h, строка 63 · prototype

```
FReply SMinMaxSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0658.md#sym-657345)

<a id="sym-657361"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Public/HarmonixDspEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixDspEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657362"></a>

## FHarmonixDspEditorModule::StartupModule

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Public/HarmonixDspEditorModule.h, строка 13 · prototype

```
void FHarmonixDspEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-657363"></a>

## FHarmonixDspEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Public/HarmonixDspEditorModule.h, строка 14 · prototype

```
void FHarmonixDspEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0658.md#sym-657247)

<a id="sym-657364"></a>

## FHarmonixDspEditorModule::RegisterMenus

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Public/HarmonixDspEditorModule.h, строка 17 · prototype

```
void FHarmonixDspEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0658.md#sym-657248)

<a id="sym-657365"></a>

## Harmonix::Dsp::Editor::GenerateAdsrEnvelope

Plugins/Runtime/Harmonix/Source/HarmonixDspEditor/Public/HarmonixDspEditorUtils.h, строка 10 · prototype

```
void Harmonix::Dsp::Editor::GenerateAdsrEnvelope(const FAdsrSettings & InAdsrSettings,float SustainTime,float SampleRate,Audio::FAlignedFloatBuffer & OutBuffer)
```

[Разбор связанной реализации](symbols-0658.md#sym-657250)

<a id="sym-657366"></a>

## Harmonix::Dsp::AudioAnalysis::FFTAnalyzer::Tests::FHarmonixFFTAnalyzerBasicTest::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/AudioAnalysis/FFTAnalyzerTests.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FHarmonixFFTAnalyzerBasicTest,"Harmonix.Dsp.AudioAnalysis.Fft.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::AudioAnalysis::FFTAnalyzer::Tests::FHarmonixFFTAnalyzerBasicTest::RunTest(const FString &)
```

AST · строки 15–54

```
17 Объявляет — constexpr int32 NumFramesPerBlock = 256;
18 Объявляет — constexpr float SampleRate = 48000;
20 Объявляет — FFFTAnalyzer Analyzer{ SampleRate };
21 Объявляет — FHarmonixFFTAnalyzerSettings Settings;
22 Записывает в Settings.MelScaleBinning значение true
23 Вызывает Analyzer.SetSettings(Settings)
25 Объявляет — FHarmonixFFTAnalyzerResults Results;
28 Объявляет — Audio::FAlignedFloatBuffer Buffer;
29 Вызывает Buffer.SetNumUninitialized(NumFramesPerBlock)
30 Объявляет — constexpr float Frequency = 440;
31 Объявляет — float Phase = 0;
32 Объявляет — constexpr int32 NumBlocks = 200;
33 Цикл — for (int i = 0; i < NumBlocks; ++i)
36   Вызывает HarmonixDsp::GenerateSine(Buffer.GetData(), NumFramesPerBlock, Frequency, SampleRate, Phase)
37   Вызывает Analyzer.Process(Buffer, Results)
41 Вызывает UTEST_TRUE("Got some spectrum results", Results.Spectrum.Num() > 0)
42 Объявляет — bool ABinWasGreaterThanZero = false;
43 Перебор — for (const float& SpectrumValue : Results.Spectrum)
45   Если (SpectrumValue > 0.0f)
47     Записывает в ABinWasGreaterThanZero значение true
48     Выходит из ближайшего цикла или switch — break;
51 Вызывает UTEST_TRUE("A bin read greater than zero energy", ABinWasGreaterThanZero)
53 Возвращает true
```

<a id="sym-657367"></a>

## HarmonixDspTests::AudioBuffer::FTestInitEmpty::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/AudioBufferTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestInitEmpty,"Harmonix.Dsp.AudioBuffer.Init.Empty",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixDspTests::AudioBuffer::FTestInitEmpty::RunTest(const FString &)
```

AST · строки 14–22

```
16 Объявляет — const TAudioBuffer<float> Buffer;
17 Вызывает UTEST_TRUE("Buffer is silent", Buffer.GetIsSilent())
18 Вызывает UTEST_EQUAL("Buffer has zero channels", Buffer.GetNumValidChannels(), 0)
19 Вызывает UTEST_EQUAL("Buffer has zero samples", Buffer.GetLengthInFrames(), 0)
21 Возвращает true
```

<a id="sym-657368"></a>

## HarmonixDspTests::AudioBuffer::FTestChannelCopyIsEqual::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/AudioBufferTests.cpp, строка 28 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestChannelCopyIsEqual,"Harmonix.Dsp.AudioBuffer.EqualWithTolerance.CopyIsEqual",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixDspTests::AudioBuffer::FTestChannelCopyIsEqual::RunTest(const FString &)
```

AST · строки 28–45

```
30 Объявляет — constexpr int32 NumChannels = 1;
31 Объявляет — constexpr int32 NumSamples = 1024;
34 Объявляет — TAudioBuffer<float> Buffer{NumChannels, NumSamples, EAudioBufferCleanupMode::Delete};
35 Вызывает Buffer.Fill(0.5f)
38 Объявляет — TAudioBuffer<float> BufferCopy{NumChannels, NumSamples, EAudioBufferCleanupMode::Delete};
39 Вызывает BufferCopy.Copy(Buffer)
42 Вызывает UTEST_TRUE("Copy is equal", Buffer.EqualWithTolerance(0, BufferCopy, 0, UE_SMALL_NUMBER))
44 Возвращает true
```

<a id="sym-657369"></a>

## HarmonixDspTests::AudioBuffer::FTestChannelSameIsEqual::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/AudioBufferTests.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestChannelSameIsEqual,"Harmonix.Dsp.AudioBuffer.EqualWithTolerance.SameIsEqual",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixDspTests::AudioBuffer::FTestChannelSameIsEqual::RunTest(const FString &)
```

AST · строки 51–64

```
53 Объявляет — constexpr int32 NumChannels = 1;
54 Объявляет — constexpr int32 NumSamples = 1024;
57 Объявляет — TAudioBuffer<float> Buffer{NumChannels, NumSamples, EAudioBufferCleanupMode::Delete};
58 Вызывает Buffer.Fill(0.9f)
61 Вызывает UTEST_TRUE("Same is equal", Buffer.EqualWithTolerance(0, Buffer, 0, UE_SMALL_NUMBER))
63 Возвращает true
```

<a id="sym-657370"></a>

## HarmonixDspTests::AudioBuffer::FTestChannelDifferentIsNotEqual::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/AudioBufferTests.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTestChannelDifferentIsNotEqual,"Harmonix.Dsp.AudioBuffer.EqualWithTolerance.DifferentIsNotEqual",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool HarmonixDspTests::AudioBuffer::FTestChannelDifferentIsNotEqual::RunTest(const FString &)
```

AST · строки 70–87

```
72 Объявляет — constexpr int32 NumChannels = 1;
73 Объявляет — constexpr int32 NumSamples = 1024;
76 Объявляет — TAudioBuffer<float> Buffer{NumChannels, NumSamples, EAudioBufferCleanupMode::Delete};
77 Вызывает Buffer.Fill(0.25f)
80 Объявляет — TAudioBuffer<float> Buffer2{NumChannels, NumSamples, EAudioBufferCleanupMode::Delete};
81 Вызывает Buffer.Fill(0.85f)
84 Вызывает UTEST_FALSE("Buffers are not equal", Buffer.EqualWithTolerance(0, Buffer2, 0, UE_SMALL_NUMBER))
86 Возвращает true
```

<a id="sym-657371"></a>

## Harmonix::Dsp::Dta::Tests::IsValidJson

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 11 · function

```
bool Harmonix::Dsp::Dta::Tests::IsValidJson(const FString & JsonString)
```

AST · строки 11–16

```
13 Объявляет — TSharedPtr<FJsonObject> JsonObj;
14 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JsonString);
15 Возвращает FJsonSerializer::Deserialize(Reader, JsonObj) && JsonObj.IsValid()
```

<a id="sym-657372"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_UnbalancedOpenParen::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 24 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_UnbalancedOpenParen,"Harmonix.Dsp.Dta.DtaParser.Tokenizer.UnbalancedOpenParen",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_UnbalancedOpenParen::RunTest(const FString &)
```

AST · строки 24–32

```
26 Объявляет — FString JsonString;
27 Объявляет — FString ErrorMessage;
28 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(key value"), JsonString, ErrorMessage);
29 Вызывает UTEST_FALSE("Should fail on unbalanced open paren", bResult)
30 Вызывает UTEST_TRUE("Error message should not be empty", !ErrorMessage.IsEmpty())
31 Возвращает true
```

<a id="sym-657373"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_UnbalancedCloseParen::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 38 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_UnbalancedCloseParen,"Harmonix.Dsp.Dta.DtaParser.Tokenizer.UnbalancedCloseParen",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_UnbalancedCloseParen::RunTest(const FString &)
```

AST · строки 38–46

```
40 Объявляет — FString JsonString;
41 Объявляет — FString ErrorMessage;
42 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("key value)"), JsonString, ErrorMessage);
43 Вызывает UTEST_FALSE("Should fail on unbalanced close paren", bResult)
44 Вызывает UTEST_TRUE("Error message should not be empty", !ErrorMessage.IsEmpty())
45 Возвращает true
```

<a id="sym-657374"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_EmptyParens::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 54 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_EmptyParens,"Harmonix.Dsp.Dta.DtaParser.Parser.EmptyParens",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_EmptyParens::RunTest(const FString &)
```

AST · строки 54–62

```
56 Объявляет — FString JsonString;
57 Объявляет — FString ErrorMessage;
58 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("()"), JsonString, ErrorMessage);
59 Вызывает UTEST_FALSE("Should fail on empty parens", bResult)
60 Вызывает UTEST_TRUE("Error mentions empty parentheses", ErrorMessage.Contains(TEXT("Empty parentheses")))
61 Возвращает true
```

<a id="sym-657375"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_SingleToken::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 68 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_SingleToken,"Harmonix.Dsp.Dta.DtaParser.Parser.SingleToken",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_SingleToken::RunTest(const FString &)
```

AST · строки 68–76

```
70 Объявляет — FString JsonString;
71 Объявляет — FString ErrorMessage;
72 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(foo)"), JsonString, ErrorMessage);
73 Вызывает UTEST_FALSE("Should fail on single token in parens", bResult)
74 Вызывает UTEST_TRUE("Error mentions single token", ErrorMessage.Contains(TEXT("single token")))
75 Возвращает true
```

<a id="sym-657376"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_BareTokenAtRoot::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 82 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_BareTokenAtRoot,"Harmonix.Dsp.Dta.DtaParser.Parser.BareTokenAtRoot",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_BareTokenAtRoot::RunTest(const FString &)
```

AST · строки 82–91

```
85 Объявляет — FString JsonString;
86 Объявляет — FString ErrorMessage;
87 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("s(version 1)"), JsonString, ErrorMessage);
88 Вызывает UTEST_FALSE("Should fail on bare token at root level", bResult)
89 Вызывает UTEST_TRUE("Error mentions unexpected token", ErrorMessage.Contains(TEXT("Unexpected token")))
90 Возвращает true
```

<a id="sym-657377"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_SimpleKeyValue::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 99 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_SimpleKeyValue,"Harmonix.Dsp.Dta.DtaParser.Parser.SimpleKeyValue",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_SimpleKeyValue::RunTest(const FString &)
```

AST · строки 99–108

```
101 Объявляет — FString JsonString;
102 Объявляет — FString ErrorMessage;
103 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(version 1)"), JsonString, ErrorMessage);
104 Вызывает UTEST_TRUE("Should parse successfully", bResult)
105 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"version\":1}")))
106 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
107 Возвращает true
```

<a id="sym-657378"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_QuotedStringValue::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 114 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_QuotedStringValue,"Harmonix.Dsp.Dta.DtaParser.Parser.QuotedStringValue",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_QuotedStringValue::RunTest(const FString &)
```

AST · строки 114–123

```
116 Объявляет — FString JsonString;
117 Объявляет — FString ErrorMessage;
118 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(mode \"legacy_stereo\")"), JsonString, ErrorMessage);
119 Вызывает UTEST_TRUE("Should parse successfully", bResult)
120 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"mode\":\"legacy_stereo\"}")))
121 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
122 Возвращает true
```

<a id="sym-657379"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_NestedObject::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 129 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_NestedObject,"Harmonix.Dsp.Dta.DtaParser.Parser.NestedObject",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_NestedObject::RunTest(const FString &)
```

AST · строки 129–138

```
131 Объявляет — FString JsonString;
132 Объявляет — FString ErrorMessage;
133 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(pan (mode \"stereo\")(position 0))"), JsonString, ErrorMessage);
134 Вызывает UTEST_TRUE("Should parse successfully", bResult)
135 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"pan\":{\"mode\":\"stereo\",\"position\":0}}")))
136 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
137 Возвращает true
```

<a id="sym-657380"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_ArrayValues::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 144 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_ArrayValues,"Harmonix.Dsp.Dta.DtaParser.Parser.ArrayValues",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_ArrayValues::RunTest(const FString &)
```

AST · строки 144–153

```
146 Объявляет — FString JsonString;
147 Объявляет — FString ErrorMessage;
148 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(range -200 200)"), JsonString, ErrorMessage);
149 Вызывает UTEST_TRUE("Should parse successfully", bResult)
150 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"range\":[-200,200]}")))
151 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
152 Возвращает true
```

<a id="sym-657381"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_Comments::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 159 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_Comments,"Harmonix.Dsp.Dta.DtaParser.Tokenizer.Comments",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_Comments::RunTest(const FString &)
```

AST · строки 159–167

```
161 Объявляет — FString JsonString;
162 Объявляет — FString ErrorMessage;
163 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("; this is a comment\n(key value)"), JsonString, ErrorMessage);
164 Вызывает UTEST_TRUE("Should parse successfully, ignoring comment", bResult)
165 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"key\":value}")))
166 Возвращает true
```

<a id="sym-657382"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_InlineComment::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 173 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_InlineComment,"Harmonix.Dsp.Dta.DtaParser.Tokenizer.InlineComment",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_InlineComment::RunTest(const FString &)
```

AST · строки 173–181

```
175 Объявляет — FString JsonString;
176 Объявляет — FString ErrorMessage;
177 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(key value) ; trailing comment"), JsonString, ErrorMessage);
178 Вызывает UTEST_TRUE("Should parse successfully, ignoring inline comment", bResult)
179 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"key\":value}")))
180 Возвращает true
```

<a id="sym-657383"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_DeepNesting::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 187 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_DeepNesting,"Harmonix.Dsp.Dta.DtaParser.Parser.DeepNesting",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_DeepNesting::RunTest(const FString &)
```

AST · строки 187–196

```
189 Объявляет — FString JsonString;
190 Объявляет — FString ErrorMessage;
191 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(a (b (c 1)))"), JsonString, ErrorMessage);
192 Вызывает UTEST_TRUE("Should parse successfully", bResult)
193 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"a\":{\"b\":{\"c\":1}}}")))
194 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
195 Возвращает true
```

<a id="sym-657384"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_WrappedObjectAtRoot::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 204 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_WrappedObjectAtRoot,"Harmonix.Dsp.Dta.DtaParser.Parser.WrappedObjectAtRoot",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_WrappedObjectAtRoot::RunTest(const FString &)
```

AST · строки 204–215

```
208 Объявляет — FString JsonString;
209 Объявляет — FString ErrorMessage;
210 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("((a 1)(b 2))"), JsonString, ErrorMessage);
211 Вызывает UTEST_TRUE("Should parse successfully (was crashing before fix)", bResult)
212 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"a\":1,\"b\":2}")))
213 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
214 Возвращает true
```

<a id="sym-657385"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_AnonymousObjectArray::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 221 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_AnonymousObjectArray,"Harmonix.Dsp.Dta.DtaParser.Parser.AnonymousObjectArray",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_AnonymousObjectArray::RunTest(const FString &)
```

AST · строки 221–232

```
224 Объявляет — FString JsonString;
225 Объявляет — FString ErrorMessage;
226 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString( TEXT("(items ((a 1)(b 2))((c 3)(d 4)))"), JsonString, ErrorMessage);
228 Вызывает UTEST_TRUE("Should parse successfully", bResult)
229 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"items\":[{\"a\":1,\"b\":2},{\"c\":3,\"d\":4}]}")))
230 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
231 Возвращает true
```

<a id="sym-657386"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_IdenticalKeysBecomesArray::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 238 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_IdenticalKeysBecomesArray,"Harmonix.Dsp.Dta.DtaParser.Parser.IdenticalKeysBecomesArray",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_IdenticalKeysBecomesArray::RunTest(const FString &)
```

AST · строки 238–250

```
241 Объявляет — FString JsonString;
242 Объявляет — FString ErrorMessage;
243 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString( TEXT("(parent (child (x 1))(child (x 2)))"), JsonString, ErrorMessage);
245 Вызывает UTEST_TRUE("Should parse successfully", bResult)
246 Вызывает UTEST_TRUE("Should contain array syntax", JsonString.Contains(TEXT("[")))
247 Вызывает UTEST_TRUE("Should contain child key", JsonString.Contains(TEXT("\"child\"")))
248 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
249 Возвращает true
```

<a id="sym-657387"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_PathStringValue::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 256 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_PathStringValue,"Harmonix.Dsp.Dta.DtaParser.Parser.PathStringValue",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_PathStringValue::RunTest(const FString &)
```

AST · строки 256–266

```
258 Объявляет — FString JsonString;
259 Объявляет — FString ErrorMessage;
260 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString( TEXT("(sample_path \"../samples/test.mogg\")"), JsonString, ErrorMessage);
262 Вызывает UTEST_TRUE("Should parse successfully", bResult)
263 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"sample_path\":\"../samples/test.mogg\"}")))
264 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
265 Возвращает true
```

<a id="sym-657388"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_NegativeAndFloatValues::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 272 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_NegativeAndFloatValues,"Harmonix.Dsp.Dta.DtaParser.Parser.NegativeAndFloatValues",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_NegativeAndFloatValues::RunTest(const FString &)
```

AST · строки 272–281

```
274 Объявляет — FString JsonString;
275 Объявляет — FString ErrorMessage;
276 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(TEXT("(volume -1.0000)"), JsonString, ErrorMessage);
277 Вызывает UTEST_TRUE("Should parse successfully", bResult)
278 Вызывает UTEST_EQUAL("JSON output", JsonString, FString(TEXT("{\"volume\":-1.0000}")))
279 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
280 Возвращает true
```

<a id="sym-657389"></a>

## Harmonix::Dsp::Dta::Tests::FDtaParser_FusionPatchStructure::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Dta/DtaParserTests.cpp, строка 289 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDtaParser_FusionPatchStructure,"Harmonix.Dsp.Dta.DtaParser.Integration.FusionPatchStructure",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Dta::Tests::FDtaParser_FusionPatchStructure::RunTest(const FString &)
```

AST · строки 289–359

```
294 Объявляет — const FString DtaInput = TEXT( "; test fusion patch\n" "(version 1)\n" "(keymap\n" "   (keyzone\n" "      (sample_path \"../samples/test.mogg\")\n" "      (root_note 60)\n" "      (volume -1.0000)\n" "      (pan\n" "         (mode \"legacy_stereo\")\n" "         (position 0.0000)\n" "      )\n" "   )\n" "   (keyzone\n" "      (sample_path \"../samples/test2.mogg\")\n" "      (root_note 84)\n" "      (volume -1.0000)\n" "      (pan\n" "         (mode \"legacy_stereo\")\n" "         (position 0.0000)\n" "      )\n" "   )\n" ")\n" "(presets\n" "   (Default\n" "      (volume -2.0000)\n" "      (pitch_bend\n" "         (range -200.0000 200.0000)\n" "      )\n" "      (vocoder_effect\n" "         (enabled 1)\n" "         (band\n" "            (\n" "               (gain_db 1.0000)\n" "               (solo 0)\n" "            )\n" "            (\n" "               (gain_db 1.0000)\n" "               (solo 0)\n" "            )\n" "         )\n" "      )\n" "   )\n" ")\n" );
340 Объявляет — FString JsonString;
341 Объявляет — FString ErrorMessage;
342 Объявляет — bool bResult = FDtaParser::DtaStringToJsonString(DtaInput, JsonString, ErrorMessage);
343 Вызывает UTEST_TRUE(FString::Printf(TEXT("Should parse successfully: %s"), *ErrorMessage), bResult)
344 Вызывает UTEST_TRUE("Output should not be empty", !JsonString.IsEmpty())
345 Вызывает UTEST_TRUE("JSON is valid", IsValidJson(JsonString))
348 Вызывает UTEST_TRUE("Contains version key", JsonString.Contains(TEXT("\"version\"")))
349 Вызывает UTEST_TRUE("Contains keymap key", JsonString.Contains(TEXT("\"keymap\"")))
350 Вызывает UTEST_TRUE("Contains presets key", JsonString.Contains(TEXT("\"presets\"")))
351 Вызывает UTEST_TRUE("Contains sample_path", JsonString.Contains(TEXT("\"sample_path\"")))
352 Вызывает UTEST_TRUE("Contains band key", JsonString.Contains(TEXT("\"band\"")))
353 Вызывает UTEST_TRUE("Contains gain_db", JsonString.Contains(TEXT("\"gain_db\"")))
354 Вызывает UTEST_TRUE("Contains quoted string value", JsonString.Contains(TEXT("\"legacy_stereo\"")))
355 Вызывает UTEST_TRUE("Contains negative float", JsonString.Contains(TEXT("-2.0000")))
356 Вызывает UTEST_TRUE("Contains array for range", JsonString.Contains(TEXT("[-200.0000,200.0000]")))
358 Возвращает true
```

<a id="sym-657390"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 18 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC(FHarmonixDspDjFilterSpec)
```

Границы Ctags · строки 18–160

```
22 Вызывает Describe("With defaults", [this]() { constexpr float SampleRate = 48000; constexpr int32 NumSamplesPerBlock = 128; BeforeEach([this, SampleRate]() { Filter.Reset(SampleRate); }); It("when Amount is 0, no filter is applied", [this, SampleRate, NumSamplesPerBlock]() { if (!TestEqual("Default Amount is zero", Filter.Amount.Get(), 0.0f)) { return; } Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], InputBuffer[i])) { return; } } } }); It("when Amount is -1, low-pass filter is applied", [this, SampleRate, NumSamplesPerBlock]() { Filter.Amount = -1; Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); Audio::FAlignedFloatBuffer ExpectedOutputBuffer; ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock); // make a filter we can use for comparison Audio::FStateVariableFilter FilterForComparison; FilterForComparison.Init(SampleRate, 1); FilterForComparison.SetFrequency(Filter.LowPassMinFrequency); FilterForComparison.SetQ(Filter.Resonance); FilterForComparison.SetFilterType(Audio::EFilter::LowPass); FilterForComparison.Update(); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData()); // skip the first block, which will be doing the dry->wet cross-fade if (i == 0) { continue; } for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i])) { return; } } } }); It("when Amount is 1, high-pass filter is applied", [this, SampleRate, NumSamplesPerBlock]() { Filter.Amount = 1; Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); Audio::FAlignedFloatBuffer ExpectedOutputBuffer; ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock); // make a filter we can use for comparison Audio::FStateVariableFilter FilterForComparison; FilterForComparison.Init(SampleRate, 1); FilterForComparison.SetFrequency(Filter.HighPassMaxFrequency); FilterForComparison.SetQ(Filter.Resonance); FilterForComparison.SetFilterType(Audio::EFilter::HighPass); FilterForComparison.Update(); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData()); // skip the first block, which will be doing the dry->wet cross-fade if (i == 0) { continue; } for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i])) { return; } } } }); })
```

<a id="sym-657391"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 23 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102()
```

Лямбда AST · строки 23–159

```
22 Захват лямбды — [this]
24 Объявляет — constexpr float SampleRate = 48000;
25 Объявляет — constexpr int32 NumSamplesPerBlock = 128;
27 Вызывает BeforeEach([this, SampleRate]() { Filter.Reset(SampleRate); })
32 Вызывает It("when Amount is 0, no filter is applied", [this, SampleRate, NumSamplesPerBlock]() { if (!TestEqual("Default Amount is zero", Filter.Amount.Get(), 0.0f)) { return; } Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], InputBuffer[i])) { return; } } } })
64 Вызывает It("when Amount is -1, low-pass filter is applied", [this, SampleRate, NumSamplesPerBlock]() { Filter.Amount = -1; Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); Audio::FAlignedFloatBuffer ExpectedOutputBuffer; ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock); // make a filter we can use for comparison Audio::FStateVariableFilter FilterForComparison; FilterForComparison.Init(SampleRate, 1); FilterForComparison.SetFrequency(Filter.LowPassMinFrequency); FilterForComparison.SetQ(Filter.Resonance); FilterForComparison.SetFilterType(Audio::EFilter::LowPass); FilterForComparison.Update(); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData()); // skip the first block, which will be doing the dry->wet cross-fade if (i == 0) { continue; } for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i])) { return; } } } })
112 Вызывает It("when Amount is 1, high-pass filter is applied", [this, SampleRate, NumSamplesPerBlock]() { Filter.Amount = 1; Audio::FAlignedFloatBuffer InputBuffer; InputBuffer.SetNumUninitialized(NumSamplesPerBlock); Audio::FAlignedFloatBuffer OutputBuffer; OutputBuffer.SetNumZeroed(NumSamplesPerBlock); Audio::FAlignedFloatBuffer ExpectedOutputBuffer; ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock); // make a filter we can use for comparison Audio::FStateVariableFilter FilterForComparison; FilterForComparison.Init(SampleRate, 1); FilterForComparison.SetFrequency(Filter.HighPassMaxFrequency); FilterForComparison.SetQ(Filter.Resonance); FilterForComparison.SetFilterType(Audio::EFilter::HighPass); FilterForComparison.Update(); constexpr int32 NumBlocks = 40; for (int32 i = 0; i < NumBlocks; ++i) { HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock); Filter.Process(InputBuffer, OutputBuffer); FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData()); // skip the first block, which will be doing the dry->wet cross-fade if (i == 0) { continue; } for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx) { if (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i])) { return; } } } })
```

<a id="sym-657392"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40202

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 28 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40202()
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this, SampleRate]
29 Вызывает Filter.Reset(SampleRate)
```

<a id="sym-657393"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40302

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 33 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40302()
```

Лямбда AST · строки 33–62

```
32 Захват лямбды — [this, SampleRate, NumSamplesPerBlock]
34 Если (!TestEqual("Default Amount is zero", Filter.Amount.Get(), 0.0f))
36   Завершает вызов без значения
39 Объявляет — Audio::FAlignedFloatBuffer InputBuffer;
40 Вызывает InputBuffer.SetNumUninitialized(NumSamplesPerBlock)
41 Объявляет — Audio::FAlignedFloatBuffer OutputBuffer;
42 Вызывает OutputBuffer.SetNumZeroed(NumSamplesPerBlock)
44 Объявляет — constexpr int32 NumBlocks = 40;
46 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
48   Вызывает HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock)
49   Вызывает Filter.Process(InputBuffer, OutputBuffer)
51   Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx)
53     Если (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], InputBuffer[i]))
58       Завершает вызов без значения
```

<a id="sym-657394"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40402

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 65 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40402()
```

Лямбда AST · строки 65–110

```
64 Захват лямбды — [this, SampleRate, NumSamplesPerBlock]
66 Записывает в Filter.Amount значение -1
68 Объявляет — Audio::FAlignedFloatBuffer InputBuffer;
69 Вызывает InputBuffer.SetNumUninitialized(NumSamplesPerBlock)
70 Объявляет — Audio::FAlignedFloatBuffer OutputBuffer;
71 Вызывает OutputBuffer.SetNumZeroed(NumSamplesPerBlock)
72 Объявляет — Audio::FAlignedFloatBuffer ExpectedOutputBuffer;
73 Вызывает ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock)
76 Объявляет — Audio::FStateVariableFilter FilterForComparison;
77 Вызывает FilterForComparison.Init(SampleRate, 1)
78 Вызывает FilterForComparison.SetFrequency(Filter.LowPassMinFrequency)
79 Вызывает FilterForComparison.SetQ(Filter.Resonance)
80 Вызывает FilterForComparison.SetFilterType(Audio::EFilter::LowPass)
81 Вызывает FilterForComparison.Update()
83 Объявляет — constexpr int32 NumBlocks = 40;
85 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
87   Вызывает HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock)
89   Вызывает Filter.Process(InputBuffer, OutputBuffer)
91   Вызывает FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData())
94   Если (i == 0)
96     Переходит к следующей итерации — continue;
99   Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx)
101     Если (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i]))
106       Завершает вызов без значения
```

<a id="sym-657395"></a>

## Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40502

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Effects/DjFilter.spec.cpp, строка 113 · function

```
Harmonix::Dsp::Effects::DjFilter::Tests::END_DEFINE_SPEC::__anona24a2ec40102::__anona24a2ec40502()
```

Лямбда AST · строки 113–158

```
112 Захват лямбды — [this, SampleRate, NumSamplesPerBlock]
114 Записывает в Filter.Amount значение 1
116 Объявляет — Audio::FAlignedFloatBuffer InputBuffer;
117 Вызывает InputBuffer.SetNumUninitialized(NumSamplesPerBlock)
118 Объявляет — Audio::FAlignedFloatBuffer OutputBuffer;
119 Вызывает OutputBuffer.SetNumZeroed(NumSamplesPerBlock)
120 Объявляет — Audio::FAlignedFloatBuffer ExpectedOutputBuffer;
121 Вызывает ExpectedOutputBuffer.SetNumZeroed(NumSamplesPerBlock)
124 Объявляет — Audio::FStateVariableFilter FilterForComparison;
125 Вызывает FilterForComparison.Init(SampleRate, 1)
126 Вызывает FilterForComparison.SetFrequency(Filter.HighPassMaxFrequency)
127 Вызывает FilterForComparison.SetQ(Filter.Resonance)
128 Вызывает FilterForComparison.SetFilterType(Audio::EFilter::HighPass)
129 Вызывает FilterForComparison.Update()
131 Объявляет — constexpr int32 NumBlocks = 40;
133 Цикл — for (int32 i = 0; i < NumBlocks; ++i)
135   Вызывает HarmonixDsp::GenerateWhiteNoise(InputBuffer.GetData(), NumSamplesPerBlock)
137   Вызывает Filter.Process(InputBuffer, OutputBuffer)
139   Вызывает FilterForComparison.ProcessAudio(InputBuffer.GetData(), NumSamplesPerBlock, ExpectedOutputBuffer.GetData())
142   Если (i == 0)
144     Переходит к следующей итерации — continue;
147   Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamplesPerBlock; ++SampleIdx)
149     Если (!TestEqual( FString::Printf(TEXT("Samples match in block %i, sample %i"), i, SampleIdx), OutputBuffer[i], ExpectedOutputBuffer[i]))
154       Завершает вызов без значения
```

<a id="sym-657396"></a>

## Harmonix::Dsp::Adsr::GetTestAdsrContentPath

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 19 · function

```
FString Harmonix::Dsp::Adsr::GetTestAdsrContentPath()
```

AST · строки 19–25

```
21 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("Harmonix"));
22 Вызывает check(Plugin)
23 Объявляет — FString TestAdsrContentDir = Plugin->GetContentDir() / TEXT("Editor/Tests") / TEXT("ADSR");
24 Возвращает TestAdsrContentDir
```

<a id="sym-657397"></a>

## Harmonix::Dsp::Adsr::GetAudioAdsrCapturePath

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 27 · function

```
FString Harmonix::Dsp::Adsr::GetAudioAdsrCapturePath()
```

AST · строки 27–30

```
29 Возвращает FPaths::AudioCaptureDir() / TEXT("ADSR")
```

<a id="sym-657398"></a>

## Harmonix::Dsp::Adsr::WriteDataToWav

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 32 · function

```
bool Harmonix::Dsp::Adsr::WriteDataToWav(const FString & Filename,int32 SampleRate,int32 NumChannels,const Audio::FAlignedFloatBuffer & Audio)
```

AST · строки 32–40

```
35 Объявляет — TUniquePtr<FArchive> Stream{ IFileManager::Get().CreateFileWriter(*Filename, IO_WRITE) };
37 Объявляет — const TUniquePtr<Audio::FSimpleWaveWriter> Writer = MakeUnique<Audio::FSimpleWaveWriter>(MoveTemp(Stream), SampleRate, NumChannels, true);
38 Вызывает Writer->Write(MakeArrayView(Audio.GetData(), Audio.Num()))
39 Возвращает true
```

<a id="sym-657399"></a>

## Harmonix::Dsp::Adsr::ReadDataFromWav

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 42 · function

```
bool Harmonix::Dsp::Adsr::ReadDataFromWav(const FString & Filename,int32 & OutSampleRate,int32 & OutNumChannels,Audio::FAlignedFloatBuffer & OutAudio)
```

AST · строки 42–63

```
44 Если (!IFileManager::Get().FileExists(*Filename))
46   Возвращает false
49 Объявляет — TUniquePtr<FArchive> Stream{ IFileManager::Get().CreateFileReader(*Filename, IO_READ) };
50 Объявляет — const TUniquePtr<Audio::FSimpleWaveReader> Reader = MakeUnique<Audio::FSimpleWaveReader>(MoveTemp(Stream));
51 Если (!Reader->IsDataValid())
53   Возвращает false
56 Записывает в OutSampleRate значение Reader->GetSampleRate()
57 Записывает в OutNumChannels значение Reader->GetNumChannels()
58 Вызывает OutAudio.SetNumUninitialized(Reader->GetNumSamples())
60 Объявляет — int64 NumSamplesRead;
61 Объявляет — bool AtEnd = Reader->Read(MakeArrayView(OutAudio.GetData(), OutAudio.Num()), NumSamplesRead);
62 Возвращает NumSamplesRead == OutAudio.Num() && AtEnd
```

<a id="sym-657400"></a>

## Harmonix::Dsp::Adsr::TestAdsrWithParams

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 81 · function

```
bool Harmonix::Dsp::Adsr::TestAdsrWithParams(const FParams & Params)
```

AST · строки 81–135

```
83 Объявляет — Audio::FAlignedFloatBuffer ExpectedOutput;
85 Объявляет — int32 OutSampleRate;
86 Объявляет — int32 OutNumChannels;
87 Объявляет — bool bSuccess = ReadDataFromWav(Params.ExpectedOutputFilepath, OutSampleRate, OutNumChannels, ExpectedOutput);
89 Если (!bSuccess)
91   Вызывает AddError(FString::Printf(TEXT("Unable to read file: %s"), *Params.ExpectedOutputFilepath), 1)
92   Возвращает false
95 Если (OutSampleRate != Params.SampleRate)
97   Вызывает AddError(FString::Printf(TEXT("Expected Output: %s - File SampleRate: %d, Test Params.NumChannels: %d"), *Params.ExpectedOutputFilepath, OutSampleRate, Params.SampleRate), 1)
98   Возвращает false
101 Если (OutNumChannels != Params.NumChannels)
103   Вызывает AddError(FString::Printf(TEXT("Expected Output: %s - File NumChannels: %d, Test Params.NumChannels:  %d"), *Params.ExpectedOutputFilepath, OutNumChannels, Params.NumChannels), 1)
104   Возвращает false
108 Объявляет — Audio::FAlignedFloatBuffer Buffer;
109 Вызывает Editor::GenerateAdsrEnvelope(Params.AdsrSettings, Params.SustainTime, Params.SampleRate, Buffer)
111 Если (Buffer.Num() != ExpectedOutput.Num())
113   Вызывает AddError(FString::Printf(TEXT("Expected Output: %s - Expected NumSamples to be %d, was %d"), *Params.ExpectedOutputFilepath, ExpectedOutput.Num(), Buffer.Num()), 1)
114   Возвращает false
117 Объявляет — bool bAllEqual = true;
118 Цикл — for (int32 SampleIdx = 0; SampleIdx < ExpectedOutput.Num(); ++SampleIdx)
120   Обновляет bAllEqual операцией &= с FMath::IsNearlyEqual(ExpectedOutput[SampleIdx], Buffer[SampleIdx], UE_KINDA_SMALL_NUMBER)
121   Если (!bAllEqual)
123     Вызывает AddError(FString::Printf(TEXT("Expected Output: %s: First Error Sample: %d - Expected: %.10f, was: %.10f" ), *Params.ExpectedOutputFilepath, SampleIdx, ExpectedOutput[SampleIdx], Buffer[SampleIdx]))
125     Выходит из ближайшего цикла или switch — break;
129 Если (Params.bWriteOutputToFile)
131   Вызывает WriteDataToWav(Params.ActualOutputFilepath, Params.SampleRate, Params.NumChannels, Buffer)
134 Возвращает bAllEqual
```

<a id="sym-657401"></a>

## Harmonix::Dsp::Adsr::END_DEFINE_SPEC

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 137 · function

```
Harmonix::Dsp::Adsr::END_DEFINE_SPEC(FHarmonixDspAdsrSpec)
```

Границы Ctags · строки 137–185

```
141 Вызывает Describe("Curve", [this]() { int32 NumTests = 10; for (int32 Idx = 0; Idx < NumTests + 1; ++Idx) { float Curve = FMath::GetMappedRangeValueClamped(FVector2D(0.0f, float(NumTests)), FVector2D(-1.0f, 1.0f), Idx); FParams Params; Params.SampleRate = 48000; Params.NumChannels = 1; Params.AdsrSettings.Target = EAdsrTarget::Volume; Params.AdsrSettings.IsEnabled = true; Params.AdsrSettings.AttackTime = 0.5f; Params.AdsrSettings.DecayTime = 0.5f; Params.AdsrSettings.SustainLevel = 0.5f; Params.AdsrSettings.ReleaseTime = 0.5f; Params.SustainTime = 0.5f; Params.AdsrSettings.Depth = 1.0f; Params.AdsrSettings.AttackCurve = Curve; Params.AdsrSettings.DecayCurve = Curve; Params.AdsrSettings.ReleaseCurve = Curve; FString BaseName = FString::Format(TEXT("Expected_Adsr_{0}.wav"), {Idx}); Params.ExpectedOutputFilepath = GetTestAdsrContentPath() / BaseName; IConsoleVariable* WriteOutputToFileCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("harmonix.tests.WriteOutputToFile")); int32 CVarValue = WriteOutputToFileCVar ? WriteOutputToFileCVar->GetInt() : 0; // Conditionally write the output based on the cvar value // 1: always write output // 2: write output on error Params.bWriteOutputToFile = (CVarValue == 1 || (CVarValue == 2 && HasAnyErrors())); Params.ActualOutputFilepath = GetAudioAdsrCapturePath() / FString::Format(TEXT("Out_Adsr_{0}.wav"), { Idx }); // replace '.' with ',' since test ui parses '.' as a delimiter FString TestDescription = FString::Printf(TEXT("Curve=\"%0.2f\""), Curve).Replace(TEXT("."), TEXT(",")); It(TestDescription, [Params, this] { TestAdsrWithParams(Params); }); } })
```

<a id="sym-657402"></a>

## Harmonix::Dsp::Adsr::END_DEFINE_SPEC::__anon1f0e07a40102

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 142 · function

```
Harmonix::Dsp::Adsr::END_DEFINE_SPEC::__anon1f0e07a40102()
```

Лямбда AST · строки 142–184

```
141 Захват лямбды — [this]
143 Объявляет — int32 NumTests = 10;
145 Цикл — for (int32 Idx = 0; Idx < NumTests + 1; ++Idx)
147   Объявляет — float Curve = FMath::GetMappedRangeValueClamped(FVector2D(0.0f, float(NumTests)), FVector2D(-1.0f, 1.0f), Idx);
149   Объявляет — FParams Params;
150   Записывает в Params.SampleRate значение 48000
151   Записывает в Params.NumChannels значение 1
152   Записывает в Params.AdsrSettings.Target значение EAdsrTarget::Volume
153   Записывает в Params.AdsrSettings.IsEnabled значение true
154   Записывает в Params.AdsrSettings.AttackTime значение 0.5f
155   Записывает в Params.AdsrSettings.DecayTime значение 0.5f
156   Записывает в Params.AdsrSettings.SustainLevel значение 0.5f
157   Записывает в Params.AdsrSettings.ReleaseTime значение 0.5f
158   Записывает в Params.SustainTime значение 0.5f
160   Записывает в Params.AdsrSettings.Depth значение 1.0f
161   Записывает в Params.AdsrSettings.AttackCurve значение Curve
162   Записывает в Params.AdsrSettings.DecayCurve значение Curve
163   Записывает в Params.AdsrSettings.ReleaseCurve значение Curve
165   Объявляет — FString BaseName = FString::Format(TEXT("Expected_Adsr_{0}.wav"), {Idx});
166   Записывает в Params.ExpectedOutputFilepath значение GetTestAdsrContentPath() / BaseName
168   Объявляет — IConsoleVariable* WriteOutputToFileCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("harmonix.tests.WriteOutputToFile"));
169   Объявляет — int32 CVarValue = WriteOutputToFileCVar ? WriteOutputToFileCVar->GetInt() : 0;
174   Записывает в Params.bWriteOutputToFile значение (CVarValue == 1 || (CVarValue == 2 && HasAnyErrors()))
175   Записывает в Params.ActualOutputFilepath значение GetAudioAdsrCapturePath() / FString::Format(TEXT("Out_Adsr_{0}.wav"), { Idx })
178   Объявляет — FString TestDescription = FString::Printf(TEXT("Curve=\"%0.2f\""), Curve).Replace(TEXT("."), TEXT(","));
179   Вызывает It(TestDescription, [Params, this] { TestAdsrWithParams(Params); })
```

<a id="sym-657403"></a>

## Harmonix::Dsp::Adsr::END_DEFINE_SPEC::__anon1f0e07a40102::__anon1f0e07a40202

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/Adsr.spec.cpp, строка 180 · function

```
Harmonix::Dsp::Adsr::END_DEFINE_SPEC::__anon1f0e07a40102::__anon1f0e07a40202
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [Params, this]
181 Вызывает TestAdsrWithParams(Params)
```

<a id="sym-657404"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::SetParams

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 18 · function

```
void Harmonix::Dsp::Modulators::MorphingLfo::Tests::SetParams(ETimeSyncOption SyncType,float Frequency,float Shape,bool Invert)
```

AST · строки 18–24

```
20 Записывает в LFO.SyncType значение SyncType
21 Записывает в LFO.Frequency значение Frequency
22 Записывает в LFO.Shape значение Shape
23 Записывает в LFO.Invert значение Invert
```

<a id="sym-657405"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::CheckSingleValueOutput

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 26 · function

```
void Harmonix::Dsp::Modulators::MorphingLfo::Tests::CheckSingleValueOutput(ETimeSyncOption SyncType,float Frequency,float Shape,bool Invert,const FMorphingLFO::FMusicTimingInfo * MusicTimingInfo=nullptr)
```

AST · строки 26–94

```
33 Вызывает SetParams(SyncType, Frequency, Shape, Invert)
35 Объявляет — constexpr int32 NumFrames = 128;
38 Объявляет — float ExpectedPhase;
40 Выбор ветви — switch (SyncType)
42   Ветка ETimeSyncOption::None
44     Объявляет — const float PhaseInc = Frequency / LFO.GetSampleRate();
45     Записывает в ExpectedPhase значение FMath::Fmod(PhaseInc * NumFrames, 1.0f)
46     Выходит из ближайшего цикла или switch — break;
48   Ветка ETimeSyncOption::TempoSync
50     Если (!TestNotNull("Music timing info exists", MusicTimingInfo))
52       Завершает вызов без значения
55     Объявляет — const float CyclesPerBeat = Frequency * (4.0f / MusicTimingInfo->TimeSignature.Denominator);
56     Объявляет — const float CyclesPerBar = CyclesPerBeat * MusicTimingInfo->TimeSignature.Numerator;
57     Объявляет — const float TotalPhase = (MusicTimingInfo->Timestamp.Bar - 1) * CyclesPerBar + (MusicTimingInfo->Timestamp.Beat - 1) * CyclesPerBeat;
58     Объявляет — const float FrequencyHz = Frequency * (MusicTimingInfo->Tempo / 60.0f);
59     Объявляет — const float PhaseInc = FrequencyHz / LFO.GetSampleRate();
60     Записывает в ExpectedPhase значение FMath::Fmod(TotalPhase + PhaseInc * NumFrames, 1.0f)
61     Выходит из ближайшего цикла или switch — break;
63   Ветка ETimeSyncOption::SpeedScale
65     Если (!TestNotNull("Music timing info exists", MusicTimingInfo))
67       Завершает вызов без значения
70     Объявляет — const float AdjustedFrequency = Frequency * MusicTimingInfo->Speed;
71     Объявляет — const float PhaseInc = AdjustedFrequency / LFO.GetSampleRate();
72     Записывает в ExpectedPhase значение FMath::Fmod(PhaseInc * NumFrames, 1.0f)
73     Выходит из ближайшего цикла или switch — break;
75   Ветка ETimeSyncOption::Num
76   Ветка default
77     Вызывает TestTrue("Valid sync type", false)
78     Завершает вызов без значения
82 Объявляет — float ExpectedOutput = FMorphingLFO::GetValue(Shape, ExpectedPhase);
83 Если (Invert)
85   Записывает в ExpectedOutput значение 1.0f - ExpectedOutput
89 Объявляет — float ActualOutput = -1;
90 Вызывает LFO.Advance(NumFrames, ActualOutput, MusicTimingInfo)
93 Вызывает TestEqual("Output is as expected", ActualOutput, ExpectedOutput)
```

<a id="sym-657406"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::CheckBufferOutput

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 96 · function

```
void Harmonix::Dsp::Modulators::MorphingLfo::Tests::CheckBufferOutput(ETimeSyncOption SyncType,float Frequency,float Shape,bool Invert,const FMorphingLFO::FMusicTimingInfo * MusicTimingInfo=nullptr)
```

AST · строки 96–173

```
103 Вызывает SetParams(SyncType, Frequency, Shape, Invert)
105 Объявляет — constexpr int32 NumFrames = 480;
108 Объявляет — TArray<float> LFOBuffer;
109 Вызывает LFOBuffer.SetNumUninitialized(NumFrames)
110 Вызывает LFO.Advance(LFOBuffer.GetData(), NumFrames, MusicTimingInfo)
113 Объявляет — float Phase = 0;
114 Объявляет — float PhaseInc;
116 Выбор ветви — switch (SyncType)
118   Ветка ETimeSyncOption::None
119     Записывает в PhaseInc значение Frequency / LFO.GetSampleRate()
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ETimeSyncOption::TempoSync
123     Если (!TestNotNull("Music timing info exists", MusicTimingInfo))
125       Завершает вызов без значения
128     Объявляет — const float CyclesPerBeat = Frequency * (4.0f / MusicTimingInfo->TimeSignature.Denominator);
129     Объявляет — const float CyclesPerBar = CyclesPerBeat * MusicTimingInfo->TimeSignature.Numerator;
130     Объявляет — const float TotalPhase = (MusicTimingInfo->Timestamp.Bar - 1) * CyclesPerBar + (MusicTimingInfo->Timestamp.Beat - 1) * CyclesPerBeat;
131     Записывает в Phase значение FMath::Fmod(TotalPhase, 1.0f)
133     Объявляет — const float FrequencyHz = Frequency * (MusicTimingInfo->Tempo / 60.0f);
134     Записывает в PhaseInc значение FrequencyHz / LFO.GetSampleRate()
135     Выходит из ближайшего цикла или switch — break;
137   Ветка ETimeSyncOption::SpeedScale
139     Если (!TestNotNull("Music timing info exists", MusicTimingInfo))
141       Завершает вызов без значения
144     Объявляет — const float AdjustedFrequency = Frequency * MusicTimingInfo->Speed;
145     Записывает в PhaseInc значение AdjustedFrequency / LFO.GetSampleRate()
146     Выходит из ближайшего цикла или switch — break;
148   Ветка ETimeSyncOption::Num
149   Ветка default
150     Вызывает TestTrue("Valid sync type", false)
151     Завершает вызов без значения
154 Цикл — for (int32 i = 0; i < NumFrames; ++i)
156   Объявляет — float ExpectedSample = FMorphingLFO::GetValue(Shape, Phase);
158   Если (Invert)
160     Записывает в ExpectedSample значение 1.0f - ExpectedSample
163   Если (!TestEqual( FString::Printf(TEXT("Samples match at idx %d and phase %f"), i, Phase), LFOBuffer[i], ExpectedSample))
168     Завершает вызов без значения
171   Записывает в Phase значение FMath::Fmod(Phase + PhaseInc, 1.0f)
```

<a id="sym-657407"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 175 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC(FHarmonixDspMorphingLfoSpec)
```

Границы Ctags · строки 175–270

```
179 Вызывает BeforeEach([this]() { constexpr float SampleRate = 48000; LFO.Reset(SampleRate); })
185 Вызывает Describe("Advance (single-value)", [this]() { It("SyncType = None", [this]() { // TODO: parameterize these tests constexpr float Frequency = 0.9f; constexpr float Shape = 1.3f; constexpr bool Invert = false; CheckSingleValueOutput(ETimeSyncOption::None, Frequency, Shape, Invert); }); It("SyncType = TempoSync", [this]() { // TODO: parameterize these tests constexpr float Frequency = 1.5f; constexpr float Shape = 0.2f; constexpr bool Invert = true; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Timestamp.Bar = 3; MusicTimingInfo.Timestamp.Beat = 2.5; MusicTimingInfo.TimeSignature.Numerator = 4; MusicTimingInfo.TimeSignature.Denominator = 4; MusicTimingInfo.Tempo = 134.0f; CheckSingleValueOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo); }); It("SyncType = SpeedScale", [this]() { // TODO: parameterize these tests constexpr float Frequency = 30.0f; constexpr float Shape = 2.0f; constexpr bool Invert = false; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Speed = 0.3f; CheckSingleValueOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo); }); })
228 Вызывает Describe("Advance (buffer)", [this]() { It("SyncType = None", [this]() { // TODO: parameterize these tests constexpr float Frequency = 0.9f; constexpr float Shape = 1.3f; constexpr bool Invert = false; CheckBufferOutput(ETimeSyncOption::None, Frequency, Shape, Invert); }); It("SyncType = TempoSync", [this]() { // TODO: parameterize these tests constexpr float Frequency = 1.5f; constexpr float Shape = 0.2f; constexpr bool Invert = true; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Timestamp.Bar = 3; MusicTimingInfo.Timestamp.Beat = 2.5; MusicTimingInfo.TimeSignature.Numerator = 4; MusicTimingInfo.TimeSignature.Denominator = 4; MusicTimingInfo.Tempo = 134.0f; CheckBufferOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo); }); It("SyncType = SpeedScale", [this]() { // TODO: parameterize these tests constexpr float Frequency = 30.0f; constexpr float Shape = 2.0f; constexpr bool Invert = false; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Speed = 0.3f; CheckBufferOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo); }); })
```

<a id="sym-657408"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0102

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 180 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0102()
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [this]
181 Объявляет — constexpr float SampleRate = 48000;
182 Вызывает LFO.Reset(SampleRate)
```

<a id="sym-657409"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 186 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202()
```

Лямбда AST · строки 186–226

```
185 Захват лямбды — [this]
187 Вызывает It("SyncType = None", [this]() { // TODO: parameterize these tests constexpr float Frequency = 0.9f; constexpr float Shape = 1.3f; constexpr bool Invert = false; CheckSingleValueOutput(ETimeSyncOption::None, Frequency, Shape, Invert); })
197 Вызывает It("SyncType = TempoSync", [this]() { // TODO: parameterize these tests constexpr float Frequency = 1.5f; constexpr float Shape = 0.2f; constexpr bool Invert = true; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Timestamp.Bar = 3; MusicTimingInfo.Timestamp.Beat = 2.5; MusicTimingInfo.TimeSignature.Numerator = 4; MusicTimingInfo.TimeSignature.Denominator = 4; MusicTimingInfo.Tempo = 134.0f; CheckSingleValueOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo); })
214 Вызывает It("SyncType = SpeedScale", [this]() { // TODO: parameterize these tests constexpr float Frequency = 30.0f; constexpr float Shape = 2.0f; constexpr bool Invert = false; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Speed = 0.3f; CheckSingleValueOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo); })
```

<a id="sym-657410"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0302

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 188 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0302()
```

Лямбда AST · строки 188–195

```
187 Захват лямбды — [this]
190 Объявляет — constexpr float Frequency = 0.9f;
191 Объявляет — constexpr float Shape = 1.3f;
192 Объявляет — constexpr bool Invert = false;
194 Вызывает CheckSingleValueOutput(ETimeSyncOption::None, Frequency, Shape, Invert)
```

<a id="sym-657411"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0402

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 198 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0402()
```

Лямбда AST · строки 198–212

```
197 Захват лямбды — [this]
200 Объявляет — constexpr float Frequency = 1.5f;
201 Объявляет — constexpr float Shape = 0.2f;
202 Объявляет — constexpr bool Invert = true;
204 Объявляет — FMorphingLFO::FMusicTimingInfo MusicTimingInfo{};
205 Записывает в MusicTimingInfo.Timestamp.Bar значение 3
206 Записывает в MusicTimingInfo.Timestamp.Beat значение 2.5
207 Записывает в MusicTimingInfo.TimeSignature.Numerator значение 4
208 Записывает в MusicTimingInfo.TimeSignature.Denominator значение 4
209 Записывает в MusicTimingInfo.Tempo значение 134.0f
211 Вызывает CheckSingleValueOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo)
```

<a id="sym-657412"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0502

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 215 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0202::__anon01008d3f0502()
```

Лямбда AST · строки 215–225

```
214 Захват лямбды — [this]
217 Объявляет — constexpr float Frequency = 30.0f;
218 Объявляет — constexpr float Shape = 2.0f;
219 Объявляет — constexpr bool Invert = false;
221 Объявляет — FMorphingLFO::FMusicTimingInfo MusicTimingInfo{};
222 Записывает в MusicTimingInfo.Speed значение 0.3f
224 Вызывает CheckSingleValueOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo)
```

<a id="sym-657413"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 229 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602()
```

Лямбда AST · строки 229–269

```
228 Захват лямбды — [this]
230 Вызывает It("SyncType = None", [this]() { // TODO: parameterize these tests constexpr float Frequency = 0.9f; constexpr float Shape = 1.3f; constexpr bool Invert = false; CheckBufferOutput(ETimeSyncOption::None, Frequency, Shape, Invert); })
240 Вызывает It("SyncType = TempoSync", [this]() { // TODO: parameterize these tests constexpr float Frequency = 1.5f; constexpr float Shape = 0.2f; constexpr bool Invert = true; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Timestamp.Bar = 3; MusicTimingInfo.Timestamp.Beat = 2.5; MusicTimingInfo.TimeSignature.Numerator = 4; MusicTimingInfo.TimeSignature.Denominator = 4; MusicTimingInfo.Tempo = 134.0f; CheckBufferOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo); })
257 Вызывает It("SyncType = SpeedScale", [this]() { // TODO: parameterize these tests constexpr float Frequency = 30.0f; constexpr float Shape = 2.0f; constexpr bool Invert = false; FMorphingLFO::FMusicTimingInfo MusicTimingInfo{}; MusicTimingInfo.Speed = 0.3f; CheckBufferOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo); })
```

<a id="sym-657414"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0702

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 231 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0702()
```

Лямбда AST · строки 231–238

```
230 Захват лямбды — [this]
233 Объявляет — constexpr float Frequency = 0.9f;
234 Объявляет — constexpr float Shape = 1.3f;
235 Объявляет — constexpr bool Invert = false;
237 Вызывает CheckBufferOutput(ETimeSyncOption::None, Frequency, Shape, Invert)
```

<a id="sym-657415"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0802

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 241 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0802()
```

Лямбда AST · строки 241–255

```
240 Захват лямбды — [this]
243 Объявляет — constexpr float Frequency = 1.5f;
244 Объявляет — constexpr float Shape = 0.2f;
245 Объявляет — constexpr bool Invert = true;
247 Объявляет — FMorphingLFO::FMusicTimingInfo MusicTimingInfo{};
248 Записывает в MusicTimingInfo.Timestamp.Bar значение 3
249 Записывает в MusicTimingInfo.Timestamp.Beat значение 2.5
250 Записывает в MusicTimingInfo.TimeSignature.Numerator значение 4
251 Записывает в MusicTimingInfo.TimeSignature.Denominator значение 4
252 Записывает в MusicTimingInfo.Tempo значение 134.0f
254 Вызывает CheckBufferOutput(ETimeSyncOption::TempoSync, Frequency, Shape, Invert, &MusicTimingInfo)
```

<a id="sym-657416"></a>

## Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0902

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Modulators/MorphingLfo.spec.cpp, строка 258 · function

```
Harmonix::Dsp::Modulators::MorphingLfo::Tests::END_DEFINE_SPEC::__anon01008d3f0602::__anon01008d3f0902()
```

Лямбда AST · строки 258–268

```
257 Захват лямбды — [this]
260 Объявляет — constexpr float Frequency = 30.0f;
261 Объявляет — constexpr float Shape = 2.0f;
262 Объявляет — constexpr bool Invert = false;
264 Объявляет — FMorphingLFO::FMusicTimingInfo MusicTimingInfo{};
265 Записывает в MusicTimingInfo.Speed значение 0.3f
267 Вызывает CheckBufferOutput(ETimeSyncOption::SpeedScale, Frequency, Shape, Invert, &MusicTimingInfo)
```

<a id="sym-657417"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestBool::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestBool,"Harmonix.Dsp.Parameters.Bool",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestBool::RunTest(const FString &)
```

AST · строки 14–27

```
16 Объявляет — FBoolParameter Param(false);
17 Вызывает UTEST_FALSE("Param default", Param.Default)
18 Вызывает UTEST_EQUAL("Param value is default", Param.Get(), Param.Default)
19 Вызывает UTEST_FALSE("Min is false", Param.Min)
20 Вызывает UTEST_TRUE("Max is true", Param.Max)
21 Вызывает UTEST_TRUE("Step is true (1)", Param.Step)
22 Вызывает Param.Set(true)
23 Вызывает UTEST_TRUE("Param set worked", Param.Get())
24 Вызывает Param.Set(false)
25 Вызывает UTEST_FALSE("Param set worked again", Param.Get())
26 Возвращает true
```

<a id="sym-657418"></a>

## Harmonix::Dsp::Parameters::Tests::CheckInit

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 30 · function

```
bool Harmonix::Dsp::Parameters::Tests::CheckInit(T Min,T Max,T Default,T Step,FAutomationTestBase & Test)
```

AST · строки 30–64

```
32 Объявляет — TParameter<T> Param{Min, Max, Default, Step};
34 Объявляет — const T ExpectedMin = FMath::Min(Min, Max);
35 Объявляет — const T ExpectedMax = FMath::Max(Min, Max);
36 Объявляет — const T ExpectedDefault = FMath::Clamp(Default, ExpectedMin, ExpectedMax);
38 Если (!Test.TestEqual("Default set", Param.Default, ExpectedDefault))
40   Возвращает false
43 Если (!Test.TestEqual("Value is default", Param.Get(), ExpectedDefault))
45   Возвращает false
48 Если (!Test.TestEqual("Min set", Param.Min, ExpectedMin))
50   Возвращает false
53 Если (!Test.TestEqual("Max set", Param.Max, ExpectedMax))
55   Возвращает false
58 Если (!Test.TestEqual("Step set", Param.Step, Step))
60   Возвращает false
63 Возвращает true
```

<a id="sym-657419"></a>

## Harmonix::Dsp::Parameters::Tests::CheckGetSet

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 67 · function

```
bool Harmonix::Dsp::Parameters::Tests::CheckGetSet(T Min,T Max,T Default,T Step,FAutomationTestBase & Test)
```

AST · строки 67–136

```
69 Объявляет — TParameter<T> Param{Min, Max, Default, Step};
71 Объявляет — const T ExpectedMin = FMath::Min(Min, Max);
72 Объявляет — const T ExpectedMax = FMath::Max(Min, Max);
73 Объявляет — const T ExpectedDefault = FMath::Clamp(Default, ExpectedMin, ExpectedMax);
77 Объявляет — T Value = ExpectedMin - T(1);
78 Если (Value < ExpectedMin)
80   Вызывает Param.Set(Value)
81   Если (!Test.TestEqual("Value clamped to min", Param.Get(), ExpectedMin))
83     Возвращает false
90 Объявляет — T Value = ExpectedMax + T(1);
91 Если (Value > ExpectedMax)
93   Вызывает Param.Set(Value)
94   Если (!Test.TestEqual("Value clamped to max", Param.Get(), ExpectedMax))
96     Возвращает false
102 Если (Step == 0)
104   Объявляет — T Value = ExpectedMin;
105   Объявляет — constexpr T NumIterations = 5;
106   Объявляет — const T Inc = (ExpectedMax - ExpectedMin) / NumIterations;
107   Цикл с условием — while (Value <= ExpectedMax)
109     Вызывает Param.Set(Value)
110     Если (!Test.TestEqual("Value set", Param.Get(), Value))
112       Возвращает false
114     Обновляет Value операцией += с Inc
118 Иначе
120   Объявляет — T Value = ExpectedMin;
121   Объявляет — constexpr T NumIterations = 7;
122   Объявляет — const T Inc = (ExpectedMax - ExpectedMin) / NumIterations;
123   Цикл с условием — while (Value <= ExpectedMax)
125     Вызывает Param.Set(Value)
126     Объявляет — const T Expected = ExpectedMin + Step * FMath::Floor((Value - ExpectedMin) / Step + T(0.5));
127     Если (!Test.TestEqual("Value set", Param.Get(), Expected))
129       Возвращает false
131     Обновляет Value операцией += с Inc
135 Возвращает true
```

<a id="sym-657420"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestInt32::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 142 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestInt32,"Harmonix.Dsp.Parameters.int32",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestInt32::RunTest(const FString &)
```

AST · строки 142–170

```
144 Операция — using T = int32;
146 Объявляет — constexpr T Min = 0;
147 Объявляет — constexpr T Max = 20;
148 Объявляет — constexpr T Default = 1;
149 Объявляет — constexpr T Step = 2;
150 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
151 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
154 Объявляет — constexpr T Min = 190;
155 Объявляет — constexpr T Max = -55;
156 Объявляет — constexpr T Default = 99;
157 Объявляет — constexpr T Step = 1;
158 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
159 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
162 Объявляет — constexpr T Min = -5;
163 Объявляет — constexpr T Max = 450;
164 Объявляет — constexpr T Default = 8;
165 Объявляет — constexpr T Step = 0;
166 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
167 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
169 Возвращает true
```

<a id="sym-657421"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestFloat::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 176 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestFloat,"Harmonix.Dsp.Parameters.float",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestFloat::RunTest(const FString &)
```

AST · строки 176–204

```
178 Операция — using T = float;
180 Объявляет — constexpr T Min = 0;
181 Объявляет — constexpr T Max = 20;
182 Объявляет — constexpr T Default = 1;
183 Объявляет — constexpr T Step = 2;
184 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
185 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
188 Объявляет — constexpr T Min = 190;
189 Объявляет — constexpr T Max = -55;
190 Объявляет — constexpr T Default = 99;
191 Объявляет — constexpr T Step = 1;
192 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
193 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
196 Объявляет — constexpr T Min = -5;
197 Объявляет — constexpr T Max = 450;
198 Объявляет — constexpr T Default = 8;
199 Объявляет — constexpr T Step = 0;
200 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
201 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
203 Возвращает true
```

<a id="sym-657422"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestUint8::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 210 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestUint8,"Harmonix.Dsp.Parameters.uint8",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestUint8::RunTest(const FString &)
```

AST · строки 210–238

```
212 Операция — using T = uint8;
214 Объявляет — constexpr T Min = 0;
215 Объявляет — constexpr T Max = 20;
216 Объявляет — constexpr T Default = 1;
217 Объявляет — constexpr T Step = 2;
218 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
219 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
222 Объявляет — constexpr T Min = 190;
223 Объявляет — constexpr T Max = 10;
224 Объявляет — constexpr T Default = 99;
225 Объявляет — constexpr T Step = 1;
226 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
227 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
230 Объявляет — constexpr T Min = 5;
231 Объявляет — constexpr T Max = 178;
232 Объявляет — constexpr T Default = 8;
233 Объявляет — constexpr T Step = 0;
234 Вызывает UTEST_TRUE("Init", CheckInit<T>(Min, Max, Default, Step, *this))
235 Вызывает UTEST_TRUE("GetSet", CheckGetSet<T>(Min, Max, Default, Step, *this))
237 Возвращает true
```

<a id="sym-657423"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsAssignment::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 244 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestOperatorsAssignment,"Harmonix.Dsp.Parameters.operators.assignment",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsAssignment::RunTest(const FString &)
```

AST · строки 244–280

```
246 Операция — using T = float;
248 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
249 Вызывает UTEST_EQUAL("Param1 (5.0f) == 5.0f", Param1, 5.0f)
251 Записывает в Param1 значение 10.0f
252 Вызывает UTEST_EQUAL("Param1 = 10.0f ==> Param1 == 10.0f", Param1, 10.0f)
256 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f, 0.1f);
257 Вызывает UTEST_EQUAL("Param1 (5.0f) == 5.0f", Param1, 5.0f)
259 Записывает в Param1 значение 10.09f
260 Вызывает UTEST_EQUAL("Param1 (0, 20, 5, 0.1) = 10.09f ==> Param1 == 10.1f", Param1, 10.1f)
264 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f, 0.1f);
265 Вызывает UTEST_EQUAL("Param1 (5.0f) == 5.0f", Param1, 5.0f)
267 Записывает в Param1 значение 10.01f
268 Вызывает UTEST_EQUAL("Param1 (0, 20, 5, 0.1) = 10.01f ==> Param1 == 10.0f", Param1, 10.0f)
272 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f, 0.1f);
273 Вызывает UTEST_EQUAL("Param1 (5.0f) == 5.0f", Param1, 5.0f)
275 Записывает в Param1 значение -10.01f
276 Вызывает UTEST_EQUAL("Param1 (0, 20, 5, 0.1) = -10.0f ==> Param1 == 0.0f", Param1, 0.0f)
279 Возвращает true
```

<a id="sym-657424"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsComparison::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 286 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestOperatorsComparison,"Harmonix.Dsp.Parameters.operators.comparison",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsComparison::RunTest(const FString &)
```

AST · строки 286–387

```
288 Операция — using T = float;
290 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
291 Вызывает UTEST_TRUE("Param1 (5.0f) == 5.0f", Param1 == 5.0f)
292 Вызывает UTEST_TRUE("5.0f == Param1 (5.0f)", 5.0f == Param1)
293 Вызывает UTEST_FALSE("Param1 (5.0f) != 5.0f", Param1 != 5.0f)
294 Вызывает UTEST_FALSE("5.0f != Param1 (5.0f)", 5.0f != Param1)
296 Вызывает UTEST_FALSE("Param1 (5.0f) == 10.0f", Param1 == 10.0f)
297 Вызывает UTEST_FALSE("10.0f == Param1 (5.0f)", 10.0f == Param1)
298 Вызывает UTEST_TRUE("Param1 (5.0f) != 10.0f", Param1 != 10.0f)
299 Вызывает UTEST_TRUE("10.0f != Param1 (5.0f)", 10.0f != Param1)
302 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
303 Вызывает UTEST_TRUE("Param1 (5.0f) < 10.0f", Param1 < 10.0f)
304 Вызывает UTEST_FALSE("Param1 (5.0f) > 10.0f", Param1 > 10.0f)
305 Вызывает UTEST_TRUE("Param1 (5.0f) <= 10.0f", Param1 <= 10.0f)
306 Вызывает UTEST_FALSE("Param1 (5.0f) >= 10.0f", Param1 >= 10.0f)
308 Вызывает UTEST_FALSE("10.0f < Param1 (5.0f)", 10.0f < Param1)
309 Вызывает UTEST_TRUE("10.0f > Param1 (5.0f)", 10.0f > Param1)
310 Вызывает UTEST_FALSE("10.0f <= Param1 (5.0f)", 10.0f <= Param1)
311 Вызывает UTEST_TRUE("10.0f >= Param1 (5.0f)", 10.0f >= Param1)
313 Вызывает UTEST_FALSE("Param1 (5.0f) < 5.0f", Param1 < 5.0f)
314 Вызывает UTEST_FALSE("Param1 (5.0f) > 5.0f", Param1 > 5.0f)
315 Вызывает UTEST_TRUE("Param1 (5.0f) <= 5.0f", Param1 <= 5.0f)
316 Вызывает UTEST_TRUE("Param1 (5.0f) >= 5.0f", Param1 >= 5.0f)
318 Вызывает UTEST_FALSE("Param1 (5.0f) < 0.0f", Param1 < 0.0f)
319 Вызывает UTEST_TRUE("Param1 (5.0f) > 0.0f", Param1 > 0.0f)
320 Вызывает UTEST_FALSE("Param1 (5.0f) <= 0.0f", Param1 <= 0.0f)
321 Вызывает UTEST_TRUE("Param1 (5.0f) >= 0.0f", Param1 >= 0.0f)
324 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
325 Объявляет — TParameter<T> Param2(0.0f, 10.0f, 5.0f);
326 Вызывает UTEST_TRUE("Param1 (5.0f) == Param2 (5.0f)", Param1 == Param2)
327 Вызывает UTEST_FALSE("Param1 (5.0f) != Param2 (5.0f)", Param1 != Param2)
330 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 10.0f);
331 Объявляет — TParameter<T> Param2(0.0f, 10.0f, 5.0f);
332 Вызывает UTEST_FALSE("Param1 (10.0f) == Param2 (5.0f)", Param1 == Param2)
333 Вызывает UTEST_TRUE("Param1 (10.0f) != Param2 (5.0f)", Param1 != Param2)
336 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 10.0f);
337 Объявляет — TParameter<T> Param2(0.0f, 10.0f, 5.0f);
338 Вызывает UTEST_FALSE("Param1 (10.0f) < Param2 (5.0f)", Param1 < Param2)
339 Вызывает UTEST_TRUE("Param1 (10.0f) > Param2 (5.0f)", Param1 > Param2)
340 Вызывает UTEST_FALSE("Param1 (10.0f) <= Param2 (5.0f)", Param1 <= Param2)
341 Вызывает UTEST_TRUE("Param1 (10.0f) >= Param2 (5.0f)", Param1 >= Param2)
344 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
345 Объявляет — TParameter<T> Param2(0.0f, 10.0f, 10.0f);
346 Вызывает UTEST_TRUE("Param1 (5.0f) < Param2 (10.0f)", Param1 < Param2)
347 Вызывает UTEST_FALSE("Param1 (5.0f) > Param2 (10.0f)", Param1 > Param2)
348 Вызывает UTEST_TRUE("Param1 (5.0f) <= Param2 (10.0f)", Param1 <= Param2)
349 Вызывает UTEST_FALSE("Param1 (5.0f) >= Param2 (10.0f)", Param1 >= Param2)
352 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
353 Объявляет — TParameter<T> Param2(0.0f, 10.0f, 5.0f);
354 Вызывает UTEST_FALSE("Param1 (5.0f) < Param2 (5.0f)", Param1 < Param2)
355 Вызывает UTEST_FALSE("Param1 (5.0f) > Param2 (5.0f)", Param1 > Param2)
356 Вызывает UTEST_TRUE("Param1 (5.0f) <= Param2 (5.0f)", Param1 <= Param2)
357 Вызывает UTEST_TRUE("Param1 (5.0f) >= Param2 (5.0f)", Param1 >= Param2)
360 Объявляет — TParameter<T> Param1(0.0f, 20.0f);
362 Вызывает UTEST_TRUE("pre-assignment: Param1 == 0.0f", Param1 == 0.0f)
363 Записывает в Param1 значение 5.0f
364 Вызывает UTEST_TRUE("post-assignment: Param1 == 5.0f", Param1 == 5.0f)
367 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
368 Объявляет — TParameter<T> Param2(0.0f, 10.0f);
370 Вызывает UTEST_TRUE("pre-assignment: Param1 == 5.0f", Param1 == 5.0f)
371 Вызывает UTEST_TRUE("pre-assignment: Param2 == 0.0f", Param2 == 0.0f)
373 Записывает в Param2 значение Param1
375 Вызывает UTEST_TRUE("post-assignment: Param1 == 5.0f", Param1 == 5.0f)
376 Вызывает UTEST_TRUE("post-assignment: Param2 = Param1; Param2 == 5.0f", Param2 == 5.0f)
379 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
381 Вызывает UTEST_TRUE("pre-assignment: Param1 == 5.0f", Param1 == 5.0f)
382 Записывает в Param1 значение 30.0f
383 Вызывает UTEST_TRUE("post-assignment, clamped: Param1 = 30.0f; Param1 == 20.0f", Param1 == 20.0f)
386 Возвращает true
```

<a id="sym-657425"></a>

## Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsMath::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/Parameters/ParameterTests.cpp, строка 393 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FParameterTestOperatorsMath,"Harmonix.Dsp.Parameters.operators.math",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Harmonix::Dsp::Parameters::Tests::FParameterTestOperatorsMath::RunTest(const FString &)
```

AST · строки 393–492

```
395 Операция — using T = float;
397 Объявляет — TParameter<T> Param(0.0f, 20.0f);
398 Обновляет Param операцией += с 10.0f
399 Вызывает UTEST_EQUAL("Param (-20.0f) += 10.0f ==> Param (10.0f)", Param, 10.0f)
402 Объявляет — TParameter<T> Param1(0.0f, 20.0f);
403 Объявляет — TParameter<T> Param2(0.0f, 20.0f, 10.0f);
404 Обновляет Param1 операцией += с Param2
405 Вызывает UTEST_EQUAL("Param1 (-20.0f) += Param2 (10.0f) ==> Param1 (10.0f)", Param1, 10.0f)
408 Объявляет — TParameter<T> Param(0.0f, 20.0f);
409 Обновляет Param операцией += с 30.0f
410 Вызывает UTEST_EQUAL("Param (0.0f) += 30.0f ==> Param (20.0f)", Param, 20.0f)
413 Объявляет — TParameter<T> Param(-20.0f, 20.0f, 0.0f);
414 Обновляет Param операцией -= с 10.0f
415 Вызывает UTEST_EQUAL("Param (0.0f) -= 10.0f ==> Param(-10.0f)", Param, -10.0f)
418 Объявляет — TParameter<T> Param1(-20.0f, 20.0f, 0.0f);
419 Объявляет — TParameter<T> Param2(0.0f, 20.0f, 10.0f);
420 Обновляет Param1 операцией -= с Param2
421 Вызывает UTEST_EQUAL("Param1 (0.0f) -= Param2 (10.0f) ==> Param1 (-10.0f)", Param1, -10.0f)
424 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
425 Обновляет Param операцией -= с 10.0f
426 Вызывает UTEST_EQUAL("Param (5.0f) -= 10.0f ==> Param (0.0f)", Param, 0.0f)
429 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
430 Объявляет — T Result = Param - 10.0f;
431 Вызывает UTEST_EQUAL("Param (5.0f) - 10.0f == -5.0f", Result, -5.0f)
434 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
435 Объявляет — T Result = Param + 20.0f;
436 Вызывает UTEST_EQUAL("Param (5.0f) + 20.0f == 25.0f", Result, 25.0f)
440 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
441 Обновляет Param операцией *= с 2.0f
442 Вызывает UTEST_EQUAL("Param (5.0f) *= 2.0f ==> Param (10.0f)", Param, 10.0f)
445 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
446 Объявляет — TParameter<T> Param2(0.0f, 20.0f, 2.0f);
447 Обновляет Param1 операцией *= с Param2
448 Вызывает UTEST_EQUAL("Param1 (5.0f) *= Param2 (2.0f) ==> Param1 (10.0f)", Param1, 10.0f)
451 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
452 Обновляет Param операцией *= с -2.0f
453 Вызывает UTEST_EQUAL("Param (5.0f) *= -2.0f ==> Param (0.0f)", Param, 0.0f)
456 Объявляет — TParameter<T> Param(-20.0f, 20.0f, 5.0f);
457 Обновляет Param операцией *= с -2.0f
458 Вызывает UTEST_EQUAL("Param (5.0f) *= -2.0f ==> Param (-10.0f)", Param, -10.0f)
461 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
462 Обновляет Param операцией /= с 2.0f
463 Вызывает UTEST_EQUAL("Param (5.0f) /= 2.0f ==> 2.5f", Param, 2.5f)
466 Объявляет — TParameter<T> Param1(0.0f, 20.0f, 5.0f);
467 Объявляет — TParameter<T> Param2(0.0f, 20.0f, 2.0f);
468 Обновляет Param1 операцией /= с Param2
469 Вызывает UTEST_EQUAL("Param1 (5.0f) /= Param2 (2.0f) ==> 2.5f", Param1, 2.5f)
472 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
473 Обновляет Param операцией /= с -2.0f
474 Вызывает UTEST_EQUAL("Param (5.0f) /= -2.0f ==> 0.0f", Param, 0.0f)
477 Объявляет — TParameter<T> Param(-20.0f, 20.0f, 5.0f);
478 Обновляет Param операцией /= с -2.0f
479 Вызывает UTEST_EQUAL("Param (5.0f) /= -2.0f ==> -2.5f", Param, -2.5f)
482 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
483 Объявляет — T Result = Param * 10.0f;
484 Вызывает UTEST_EQUAL("Param (5.0f) * 10.0f == 50.0f", Result, 50.0f)
487 Объявляет — TParameter<T> Param(0.0f, 20.0f, 5.0f);
488 Объявляет — T Result = Param * -10.0f;
489 Вызывает UTEST_EQUAL("Param (5.0f) * -10.0f == -50.0f", Result, -50.0f)
491 Возвращает true
```

<a id="sym-657426"></a>

## Harmonix::Dsp::Ramper::Tests::FTestRamper::FTestRamper

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/RamperTests.cpp, строка 16 · function

```
Harmonix::Dsp::Ramper::Tests::FTestRamper::FTestRamper(const FString & InName,const bool bInComplexTask)
```

AST · строки 16–17

```
17 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
17 Пустое тело функции.
```

<a id="sym-657427"></a>

## Harmonix::Dsp::Ramper::Tests::FTestRamper::FTestRamper

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/RamperTests.cpp, строка 19 · function

```
Harmonix::Dsp::Ramper::Tests::FTestRamper::FTestRamper(const FString & InName)
```

AST · строки 19–20

```
20 Инициализирует — : FAutomationTestBase(InName, false)
20 Пустое тело функции.
```

<a id="sym-657428"></a>

## Harmonix::Dsp::Ramper::Tests::FTestRamper::RunTest_LinearRamper

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/RamperTests.cpp, строка 41 · function

```
bool Harmonix::Dsp::Ramper::Tests::FTestRamper::RunTest_LinearRamper(const FString &,const FParameters & Params)
```

AST · строки 41–85

```
43 Объявляет — TLinearRamper<float> LinearRamper;
45 Вызывает UTEST_EQUAL("Linear Ramper Current Value before Initializing:", LinearRamper.GetCurrent(), 0.0f)
47 Вызывает LinearRamper.SetRampTimeMs(Params.NumRampCallsPerSecond, Params.RampTimeMs)
48 Вызывает UTEST_EQUAL("Linear Ramper Normal Increment after initializing", LinearRamper.NormalIncrement, Params.Expected.NormalIncrement)
51 Вызывает LinearRamper.SnapTo(Params.InitialValue)
52 Вызывает UTEST_EQUAL("Linear Ramper Current Value after Initializing", LinearRamper.GetCurrent(), Params.InitialValue)
54 Вызывает LinearRamper.SetTarget(Params.TargetValue)
55 Вызывает UTEST_EQUAL("Linear Ramper Current Value after setting target (no snapping)", LinearRamper.GetCurrent(), Params.InitialValue)
56 Вызывает UTEST_EQUAL("Linear Ramper Current Target after setting target", LinearRamper.GetTarget(), Params.TargetValue)
57 Вызывает UTEST_EQUAL("Linear Ramper Increment setting target", LinearRamper.Increment, Params.Expected.Increment)
59 Объявляет — TArray<float> Actual;
61 Вызывает Actual.Reset(Params.Expected.Values.Num())
64 Вызывает Actual.Add(LinearRamper.GetCurrent())
65 Цикл с условием — while (Actual.Num() < Params.Expected.Values.Num())
68   Вызывает LinearRamper.Ramp()
69   Вызывает Actual.Add(LinearRamper.GetCurrent())
70 Операция — ;
72 Вызывает UTEST_TRUE(*FString::Printf(TEXT("Ramper values should be the same:\n" "Expected: %s\n" "Actual:   %s"), *Utility::ArrayToString(Params.Expected.Values), *Utility::ArrayToString(Actual)), Utility::CheckAll(Params.Expected.Values, Actual))
79 Если (Params.Expected.ShouldReachTarget)
81   Вызывает UTEST_EQUAL("Linear ramper should have reached target value: ", LinearRamper.GetCurrent(), Params.TargetValue)
84 Возвращает true
```

<a id="sym-657429"></a>

## Harmonix::Dsp::Ramper::Tests::FTestRamper0::RunTest

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/RamperTests.cpp, строка 93 · function

```
bool Harmonix::Dsp::Ramper::Tests::FTestRamper0::RunTest(const FString & Parameters)
```

AST · строки 93–120

```
95 Объявляет — FParameters Test;
96 Записывает в Test.InitialValue значение 0.0f
97 Записывает в Test.TargetValue значение 100.0f
98 Записывает в Test.NumRampCallsPerSecond значение 10.0f
99 Записывает в Test.RampTimeMs значение 1000.0f
102 Записывает в Test.Expected.NormalIncrement значение 0.1f
103 Записывает в Test.Expected.Increment значение 10.0f
104 Записывает в Test.Expected.ShouldReachTarget значение true
105 Записывает в Test.Expected.Values значение { 0.0f, 10.0f, 20.0f, 30.0f, 40.0f, 50.0f, 60.0f, 70.0f, 80.0f, 90.0f, 100.0f }
119 Возвращает RunTest_LinearRamper(Parameters, Test)
```

<a id="sym-657430"></a>

## Harmonix::Testing::Utility::ArrayToString

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 6 · function

```
FString Harmonix::Testing::Utility::ArrayToString(const TArray<float> & Array,int MinFractionalDigits)
```

AST · строки 6–13

```
8 Объявляет — auto ValueToString = [&MinFractionalDigits](const float& Value) -> FString { return FString::SanitizeFloat(Value, MinFractionalDigits); };
12 Возвращает ArrayToString<float>(Array, ValueToString)
```

<a id="sym-657431"></a>

## Harmonix::Testing::Utility::ArrayToString::__anon382e5f3c0102

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 9 · function

```
FString Harmonix::Testing::Utility::ArrayToString::__anon382e5f3c0102(const float& Value)
```

Лямбда AST · строки 9–11

```
8 Захват лямбды — [&MinFractionalDigits]
10 Возвращает FString::SanitizeFloat(Value, MinFractionalDigits)
```

<a id="sym-657432"></a>

## Harmonix::Testing::Utility::ArrayToString

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 15 · function

```
FString Harmonix::Testing::Utility::ArrayToString(const TArray<double> & Array,int MinFractionalDigits)
```

AST · строки 15–22

```
17 Объявляет — auto ValueToString = [&MinFractionalDigits](const double& Value) -> FString { return FString::SanitizeFloat(Value, MinFractionalDigits); };
21 Возвращает ArrayToString<double>(Array, ValueToString)
```

<a id="sym-657433"></a>

## Harmonix::Testing::Utility::ArrayToString::__anon382e5f3c0202

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 18 · function

```
FString Harmonix::Testing::Utility::ArrayToString::__anon382e5f3c0202(const double& Value)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [&MinFractionalDigits]
19 Возвращает FString::SanitizeFloat(Value, MinFractionalDigits)
```

<a id="sym-657434"></a>

## Harmonix::Testing::Utility::CheckAll

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 24 · function

```
bool Harmonix::Testing::Utility::CheckAll(const TArray<float> & Array0,const TArray<float> & Array1,float Tolerance)
```

AST · строки 24–31

```
26 Объявляет — auto Comparator = [&Tolerance](const float& First, const float& Second) { return FMath::IsNearlyEqual(First, Second, Tolerance); };
30 Возвращает CheckAll<float, float>(Array0, Array1, Comparator)
```

<a id="sym-657435"></a>

## Harmonix::Testing::Utility::CheckAll::__anon382e5f3c0302

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 27 · function

```
Harmonix::Testing::Utility::CheckAll::__anon382e5f3c0302(const float& First, const float& Second)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&Tolerance]
28 Возвращает FMath::IsNearlyEqual(First, Second, Tolerance)
```

<a id="sym-657436"></a>

## Harmonix::Testing::Utility::CheckAll

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 33 · function

```
bool Harmonix::Testing::Utility::CheckAll(const TArray<double> & Array0,const TArray<double> & Array1,double Tolerance)
```

AST · строки 33–41

```
35 Объявляет — auto Comparator = [&Tolerance](const double& First, const double& Second) { return FMath::IsNearlyEqual(First, Second, Tolerance); };
40 Возвращает CheckAll<double, double>(Array0, Array1, Comparator)
```

<a id="sym-657437"></a>

## Harmonix::Testing::Utility::CheckAll::__anon382e5f3c0402

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.cpp, строка 36 · function

```
Harmonix::Testing::Utility::CheckAll::__anon382e5f3c0402(const double& First, const double& Second)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&Tolerance]
37 Возвращает FMath::IsNearlyEqual(First, Second, Tolerance)
```

<a id="sym-657438"></a>

## Harmonix::Testing::Utility::__anon846689610102

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 13 · function

```
Harmonix::Testing::Utility::__anon846689610102(const TType& Value)
```

Лямбда AST · строки 13–13

```
13 Захват лямбды — []
13 Возвращает FString::Format(TEXT("{0}"), { Value })
```

<a id="sym-657439"></a>

## Harmonix::Testing::Utility::ArrayToString

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 11 · function

```
FString Harmonix::Testing::Utility::ArrayToString(const TArray<TType> & Array,TFunction<FString (const TType &)> ValueToString=[](const TType & Value){})
```

AST · строки 11–24

```
15 Объявляет — TArray<FString> ValueStrings;
16 Вызывает ValueStrings.Reset(Array.Num())
18 Перебор — for (const TType& Value : Array)
20   Вызывает ValueStrings.Add(ValueToString(Value))
23 Возвращает FString::Printf(TEXT("{%s}"), *FString::Join(ValueStrings, TEXT(", ")))
```

<a id="sym-657440"></a>

## Harmonix::Testing::Utility::__anon846689610202

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 29 · function

```
Harmonix::Testing::Utility::__anon846689610202(const T0& First, const T1& Second)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает First == Second
```

<a id="sym-657441"></a>

## Harmonix::Testing::Utility::CheckAll

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 27 · function

```
bool Harmonix::Testing::Utility::CheckAll(const TArray<T0> & Array0,const TArray<T1> & Array1,TFunction<bool (const T0 &,const T1 &)> Comparator=[](const T0 & First,const T1 & Second){})
```

AST · строки 27–41

```
31 Если (Array0.Num() != Array1.Num())
32   Возвращает false
34 Цикл — for (int Idx = 0; Idx < Array0.Num(); ++Idx)
36   Если (!Comparator(Array0[Idx], Array1[Idx]))
37     Возвращает false
40 Возвращает true
```

<a id="sym-657442"></a>

## Harmonix::Testing::Utility::ArrayToString

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 43 · prototype

```
FString Harmonix::Testing::Utility::ArrayToString(const TArray<float> & Array,int MinFractionalDigits)
```

[Разбор связанной реализации](symbols-0658.md#sym-657430)

<a id="sym-657443"></a>

## Harmonix::Testing::Utility::ArrayToString

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 44 · prototype

```
FString Harmonix::Testing::Utility::ArrayToString(const TArray<double> & Array,int MinFractionalDigits)
```

[Разбор связанной реализации](symbols-0658.md#sym-657432)

<a id="sym-657444"></a>

## Harmonix::Testing::Utility::CheckAll

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 45 · prototype

```
bool Harmonix::Testing::Utility::CheckAll(const TArray<float> & Array0,const TArray<float> & Array1,float Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0658.md#sym-657434)

<a id="sym-657445"></a>

## Harmonix::Testing::Utility::CheckAll

Plugins/Runtime/Harmonix/Source/HarmonixDspTests/Private/TestUtility.h, строка 46 · prototype

```
bool Harmonix::Testing::Utility::CheckAll(const TArray<double> & Array0,const TArray<double> & Array1,double Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-0658.md#sym-657436)

<a id="sym-657446"></a>

## FHarmonixPluginSettingsCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/Customization/HarmonixPluginSettingsCustomization.cpp, строка 20 · function

```
void FHarmonixPluginSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–48

```
23 Вызывает DetailBuilder.EditCategory(UHarmonixPluginSettings::StaticClass()->GetFName(), FText::GetEmpty(), ECategoryPriority::Important)
26 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("Harmonix Developer Settings"));
27 Объявляет — TArray<UClass*> SettingsClasses;
28 Вызывает GetDerivedClasses(UHarmonixDeveloperSettings::StaticClass(), SettingsClasses)
29 Перебор — for (const UClass* SettingsClass : SettingsClasses)
31   Если (SettingsClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
33     Переходит к следующей итерации — continue;
36   Объявляет — UHarmonixDeveloperSettings* Settings = SettingsClass->GetDefaultObject<UHarmonixDeveloperSettings>();
37   Объявляет — IDetailPropertyRow* Row = CategoryBuilder.AddExternalObjects({ Settings }, EPropertyLocation::Default, FAddPropertyParams().UniqueId(Settings->GetClass()->GetFName()));
38   Если (Row)
41     Операция — Row->CustomWidget() .NameContent() [ SNew(STextBlock).Text(Settings->GetClass()->GetDisplayNameText()) ]
```

<a id="sym-657447"></a>

## FHarmonixPluginSettingsCustomization::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/Customization/HarmonixPluginSettingsCustomization.h, строка 14 · function

```
TSharedRef<IDetailCustomization> FHarmonixPluginSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FHarmonixPluginSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable(new FHarmonixPluginSettingsCustomization)
```

<a id="sym-657448"></a>

## FHarmonixPluginSettingsCustomization::CustomizeDetails

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/Customization/HarmonixPluginSettingsCustomization.h, строка 20 · prototype

```
void FHarmonixPluginSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0658.md#sym-657446)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-657449"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/HarmonixEditorModule.cpp, строка 15 · function

```
DEFINE_LOG_CATEGORY(LogHarmonixEditor)
```

Границы Ctags · строки 15–23

```
20 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
21 Вызывает PropertyEditorModule.RegisterCustomClassLayout("HarmonixPluginSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FHarmonixPluginSettingsCustomization::MakeInstance))
```

<a id="sym-657450"></a>

## FHarmonixEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/HarmonixEditorModule.cpp, строка 25 · function

```
void FHarmonixEditorModule::ShutdownModule()
```

AST · строки 25–29

```
27 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
28 Вызывает PropertyEditorModule.UnregisterCustomClassLayout("HarmonixPluginSettings")
```

<a id="sym-657451"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Private/HarmonixEditorModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FHarmonixEditorModule,HarmonixEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-657452"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Public/HarmonixEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHarmonixEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-657453"></a>

## FHarmonixEditorModule::StartupModule

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Public/HarmonixEditorModule.h, строка 13 · prototype

```
void FHarmonixEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-657454"></a>

## FHarmonixEditorModule::ShutdownModule

Plugins/Runtime/Harmonix/Source/HarmonixEditor/Public/HarmonixEditorModule.h, строка 14 · prototype

```
void FHarmonixEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0658.md#sym-657450)

<a id="sym-657455"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 7 · function

```
const FName & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetAnalyzerName()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static const FName AnalyzerName = "Harmonix.FFTAnalyzerResult";
10 Возвращает AnalyzerName
```

<a id="sym-657456"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 13 · function

```
const FName & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::GetDataType()
```

Границы Ctags · строки 13–16

```
15 Возвращает Metasound::GetMetasoundDataTypeName<FHarmonixFFTAnalyzerResults>()
```

<a id="sym-657457"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 18 · function

```
const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FOutputs::GetValue()
```

Границы Ctags · строки 18–22

```
20 Объявляет — static Metasound::Frontend::FAnalyzerOutput Value = { "LastFFTAnalyzerResult", Metasound::GetMetasoundDataTypeName<FHarmonixFFTAnalyzerResults>() };
21 Возвращает Value
```

<a id="sym-657458"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 24 · function

```
const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const TArray<Metasound::Frontend::FAnalyzerOutput> Outputs { FOutputs::GetValue() };
27 Возвращает Outputs
```

<a id="sym-657459"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFFTAnalyzerResultVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 30 · function

```
HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::FFFTAnalyzerResultVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 30–37

```
31 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , LastAnalyzerResult(FHarmonixFFTAnalyzerResultsWriteRef::CreateNew())
34 Объявляет — FHarmonixFFTAnalyzerResultsReadRef ReadRef = Metasound::TDataReadReference{ LastAnalyzerResult };
36 Вызывает BindOutputData(FOutputs::GetValue().Name, InParams.OperatorSettings, ReadRef)
```

<a id="sym-657460"></a>

## HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/FFTAnalyzerResultVertexAnalyzer.cpp, строка 39 · function

```
void HarmonixMetasound::Analysis::FFFTAnalyzerResultVertexAnalyzer::Execute()
```

AST · строки 39–43

```
41 Записывает в *LastAnalyzerResult значение GetVertexData<FHarmonixFFTAnalyzerResults>()
42 Вызывает MarkOutputDirty()
```

<a id="sym-657461"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 16 · function

```
const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FOutputs::GetValue()
```

Границы Ctags · строки 16–19

```
18 Возвращает Timestamp
```

<a id="sym-657462"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 21 · function

```
const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 21–31

```
23 Объявляет — static const TArray<Metasound::Frontend::FAnalyzerOutput> Outputs { FOutputs::Timestamp, FOutputs::Tempo, FOutputs::TimeSignature, FOutputs::Speed };
30 Возвращает Outputs
```

<a id="sym-657463"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 33 · function

```
const FName & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetAnalyzerName()
```

Границы Ctags · строки 33–37

```
35 Объявляет — static const FName Name = "Harmonix.MidiClock";
36 Возвращает Name
```

<a id="sym-657464"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 39 · function

```
const FName & HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::GetDataType()
```

Границы Ctags · строки 39–42

```
41 Возвращает Metasound::GetMetasoundDataTypeName<FMidiClock>()
```

<a id="sym-657465"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FMidiClockVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 44 · function

```
HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::FMidiClockVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 44–55

```
45 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , Timestamp(FMusicTimestampWriteRef::CreateNew()) , Tempo(Metasound::FFloatWriteRef::CreateNew()) , TimeSignature(FTimeSignatureWriteRef::CreateNew()) , Speed(Metasound::FFloatWriteRef::CreateNew())
51 Вызывает BindOutputData<FMusicTimestamp>(FOutputs::Timestamp.Name, InParams.OperatorSettings, Timestamp)
52 Вызывает BindOutputData<float>(FOutputs::Tempo.Name, InParams.OperatorSettings, Tempo)
53 Вызывает BindOutputData<FTimeSignature>(FOutputs::TimeSignature.Name, InParams.OperatorSettings, TimeSignature)
54 Вызывает BindOutputData<float>(FOutputs::Speed.Name, InParams.OperatorSettings, Speed)
```

<a id="sym-657466"></a>

## HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiClockVertexAnalyzer.cpp, строка 57 · function

```
void HarmonixMetasound::Analysis::FMidiClockVertexAnalyzer::Execute()
```

AST · строки 57–73

```
59 Объявляет — const FMidiClock& Clock = GetVertexData<FMidiClock>();
60 Записывает в *Timestamp значение Clock.GetMusicTimestampAtBlockEnd()
61 Записывает в *Tempo значение Clock.GetTempoAtEndOfBlock()
62 Объявляет — const FTimeSignature* TimeSigPtr = Clock.GetSongMapEvaluator().GetTimeSignatureAtBar((*Timestamp).Bar);
63 Если (TimeSigPtr)
65   Записывает в *TimeSignature значение *TimeSigPtr
67 Иначе
69   Записывает в *TimeSignature значение FTimeSignature(4, 4)
71 Записывает в *Speed значение Clock.GetSpeedAtEndOfBlock()
72 Вызывает MarkOutputDirty()
```

<a id="sym-657467"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 16 · function

```
const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 16–23

```
18 Объявляет — static const TArray<Metasound::Frontend::FAnalyzerOutput> Outputs { SongPosition, };
22 Возвращает Outputs
```

<a id="sym-657468"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 25 · function

```
const FName & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetAnalyzerName()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static const FName Name = "Harmonix.SmoothingMusicClock";
28 Возвращает Name
```

<a id="sym-657469"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 31 · function

```
const FName & HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::GetDataType()
```

Границы Ctags · строки 31–34

```
33 Возвращает Metasound::GetMetasoundDataTypeName<FMidiClock>()
```

<a id="sym-657470"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FMidiSongPosVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 36 · function

```
HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::FMidiSongPosVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 36–45

```
37 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , LastMidiClockSongPos(FMidiClockSongPositionWriteRef::CreateNew()) , SampleRate(InParams.OperatorSettings.GetSampleRate()) , BlockSize(InParams.OperatorSettings.GetNumFramesPerBlock())
42 Вызывает BindOutputData<FMidiClockSongPosition>(SongPosition.Name, InParams.OperatorSettings, LastMidiClockSongPos)
43 Записывает в History значение UMidiClockUpdateSubsystem::GetOrCreateClockHistory(InParams.AnalyzerAddress)
44 Записывает в History->SampleRate значение SampleRate
```

<a id="sym-657471"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::~FMidiSongPosVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 47 · function

```
HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::~FMidiSongPosVertexAnalyzer()
```

Выполняет присваивание History из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в History значение nullptr
```

<a id="sym-657472"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 52 · function

```
void HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::Execute()
```

AST · строки 52–111

```
54 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
56 Объявляет — const FMidiClock& Clock = GetVertexData<FMidiClock>();
57 Записывает в CurrentSongMapEvaluator значение &Clock.GetSongMapEvaluator()
59 Объявляет — TSharedPtr<const FSongMapChain> MapChain = History->GetLatestMapsForProducer();
61 Если (!MapChain->SongMaps || Clock.GetSongMapsChangedInBlock() || (LastClock.IsValid() && LastClock != Clock.AsWeak()) || Clock.GetFirstTickInLoop() != MapChain->FirstTickInLoop || Clock.GetLoopLengthTicks() != MapChain->LoopLengthTicks)
67   Объявляет — TSharedPtr<FSongMaps> Maps = MakeShared<FSongMaps>(*CurrentSongMapEvaluator);
74   Вызывает History->UpdateMaps(Maps, Clock.GetFirstTickInLoop(), Clock.GetLoopLengthTicks())
77 Записывает в LastClock значение Clock.AsWeak()
79 Записывает в LastMidiClockSongPos->CurrentSpeed значение Clock.GetSpeedAtEndOfBlock()
80 Записывает в LastMidiClockSongPos->CurrentTransportState значение Clock.GetTransportStateAtStartOfBlock()
82 Объявляет — float QuarterNotesPerSecond = Clock.GetTempoAtStartOfBlock() / 60.0f;
83 Объявляет — float FramesPerQuarterNote = SampleRate / QuarterNotesPerSecond;
84 Записывает в CurrentFramesPerTick значение FramesPerQuarterNote / (float)CurrentSongMapEvaluator->GetTicksPerQuarterNote()
86 Объявляет — const FMidiClockEvents& Events = Clock.GetMidiClockEventsInBlock();
88 Объявляет — int32 CurrentBlockFrameIndex = -1;
89 Объявляет — int32 BlockFrameAdvance = 0;
90 Перебор — for (const FMidiClockEvent& Event : Events)
92   Если (Event.BlockFrameIndex != CurrentBlockFrameIndex)
94     Записывает в CurrentBlockFrameIndex значение Event.BlockFrameIndex
95     Записывает в BlockFrameAdvance значение 0
98   Объявляет — bool FirstEventAfterSeekOrLoop = LastPosWasSeekOrLoop;
99   Записывает в LastPosWasSeekOrLoop значение false
101   Если (TryProcessAsAdvance(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
101     Переходит к следующей итерации — continue;
102   Если (TryProcessAsTempoChange(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
102     Переходит к следующей итерации — continue;
103   Если (TryProcessAsTimeSignatureChange(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
103     Переходит к следующей итерации — continue;
104   Если (TryProcessAsSpeedChange(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
104     Переходит к следующей итерации — continue;
105   Если (TryProcessAsTransportChange(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
105     Переходит к следующей итерации — continue;
106   Если (TryProcessAsLoop(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop))
106     Переходит к следующей итерации — continue;
108   Вызывает ensureMsgf(TryProcessAsSeek(Event, BlockFrameAdvance, FirstEventAfterSeekOrLoop), TEXT("Unrecognized Clock Advance Event Type!"))
110 Обновляет SampleCount операцией += с BlockSize
```

<a id="sym-657473"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsAdvance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 113 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsAdvance(const FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 113–144

```
115 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
116 Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
120   Записывает в LastAdvanceUpToTick значение AsAdvance->FirstTickToProcess + AsAdvance->NumberOfTicksToProcess
122   Если (AsAdvance->FirstTickToProcess == LastTickProcessed)
126     Обновляет BlockFrameAdvance операцией += с FMath::FloorToInt32((float)AsAdvance->NumberOfTicksToProcess * CurrentFramesPerTick)
127     Возвращает true
129   Записывает в LastTickProcessed значение AsAdvance->FirstTickToProcess
130   Записывает в LastTempoMapTickProcessed значение AsAdvance->TempoMapTick
131   Записывает в LastMidiClockSongPos->UpToTick значение LastTickProcessed
132   Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
133   Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
134   Записывает в LastMidiClockSongPos->MarkerType значение (FirstEventAfterSeekOrLoop) ? FMidiClockSongPosition::EMarkerType::FirstPositionAfterSeekLoop : FMidiClockSongPosition::EMarkerType::None
136   Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
137   Записывает в *Slot значение *LastMidiClockSongPos.Get()
140   Обновляет BlockFrameAdvance операцией += с FMath::FloorToInt32((float)AsAdvance->NumberOfTicksToProcess * CurrentFramesPerTick)
141   Возвращает true
143 Возвращает false
```

<a id="sym-657474"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTempoChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 146 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTempoChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 146–176

```
148 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
149 Если (const FTempoChange* AsTempo = Event.TryGet<FTempoChange>())
151   Объявляет — float QuarterNotesPerSecond = AsTempo->Tempo / 60.0f;
152   Объявляет — float FramesPerQuarterNote = SampleRate / QuarterNotesPerSecond;
153   Записывает в CurrentFramesPerTick значение FramesPerQuarterNote / (float)CurrentSongMapEvaluator->GetTicksPerQuarterNote()
155   Если (AsTempo->Tick == LastTickProcessed)
160     Возвращает true
162   Записывает в LastTickProcessed значение AsTempo->Tick
163   Записывает в LastTempoMapTickProcessed значение AsTempo->TempoMapTick
164   Записывает в LastMidiClockSongPos->UpToTick значение LastTickProcessed
165   Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
166   Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
167   Записывает в LastMidiClockSongPos->MarkerType значение (FirstEventAfterSeekOrLoop) ? FMidiClockSongPosition::EMarkerType::FirstPositionAfterSeekLoop : FMidiClockSongPosition::EMarkerType::None
169   Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
170   Записывает в *Slot значение *LastMidiClockSongPos.Get()
173   Возвращает true
175 Возвращает false
```

<a id="sym-657475"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTimeSignatureChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 178 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTimeSignatureChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 178–206

```
180 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
181 Если (const FTimeSignatureChange* AsTimeSig = Event.TryGet<FTimeSignatureChange>())
183   Если (AsTimeSig->Tick == LastTickProcessed)
189     Возвращает true
191   Записывает в LastTickProcessed значение AsTimeSig->Tick
192   Записывает в LastTempoMapTickProcessed значение AsTimeSig->TempoMapTick
193   Записывает в LastMidiClockSongPos->UpToTick значение LastTickProcessed
194   Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
195   Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
196   Записывает в LastMidiClockSongPos->MarkerType значение (FirstEventAfterSeekOrLoop) ? FMidiClockSongPosition::EMarkerType::FirstPositionAfterSeekLoop : FMidiClockSongPosition::EMarkerType::None
199   Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
200   Записывает в *Slot значение *LastMidiClockSongPos.Get()
203   Возвращает true
205 Возвращает false
```

<a id="sym-657476"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSpeedChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 208 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSpeedChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 208–228

```
210 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
211 Если (const FSpeedChange* AsSpeedChange = Event.TryGet<FSpeedChange>())
213   Записывает в LastMidiClockSongPos->CurrentSpeed значение AsSpeedChange->Speed
214   Если (LastTickProcessed != -1)
216     Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
217     Записывает в LastMidiClockSongPos->MarkerType значение (FirstEventAfterSeekOrLoop) ? FMidiClockSongPosition::EMarkerType::FirstPositionAfterSeekLoop : FMidiClockSongPosition::EMarkerType::None
218     Записывает в LastMidiClockSongPos->UpToTick значение LastTickProcessed
219     Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
221     Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
222     Записывает в *Slot значение *LastMidiClockSongPos.Get()
225   Возвращает true
227 Возвращает false
```

<a id="sym-657477"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTransportChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 230 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsTransportChange(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 230–250

```
232 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
233 Если (const FTransportChange* AsTransport = Event.TryGet<FTransportChange>())
235   Записывает в LastMidiClockSongPos->CurrentTransportState значение AsTransport->TransportState
236   Если (LastTickProcessed != -1)
238     Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
239     Записывает в LastMidiClockSongPos->MarkerType значение (FirstEventAfterSeekOrLoop) ? FMidiClockSongPosition::EMarkerType::FirstPositionAfterSeekLoop : FMidiClockSongPosition::EMarkerType::None
240     Записывает в LastMidiClockSongPos->UpToTick значение LastTickProcessed
241     Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
243     Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
244     Записывает в *Slot значение *LastMidiClockSongPos.Get()
247   Возвращает true
249 Возвращает false
```

<a id="sym-657478"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 252 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsLoop(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 252–275

```
254 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
255 Если (const FLoop* AsLoop = Event.TryGet<FLoop>())
257   Записывает в LastPosWasSeekOrLoop значение true
259   Если (LastAdvanceUpToTick != -1)
261     Записывает в LastTempoMapTickProcessed значение AsLoop->TempoMapTick
262     Записывает в LastMidiClockSongPos->UpToTick значение LastAdvanceUpToTick
263     Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
264     Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
265     Записывает в LastMidiClockSongPos->MarkerType значение FMidiClockSongPosition::EMarkerType::LastPositionBeforeSeekLoop
266     Записывает в LastAdvanceUpToTick значение -1
268     Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
269     Записывает в *Slot значение *LastMidiClockSongPos.Get()
272   Возвращает true
274 Возвращает false
```

<a id="sym-657479"></a>

## HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiSongPosVertexAnalyzer.cpp, строка 277 · function

```
bool HarmonixMetasound::Analysis::FMidiSongPosVertexAnalyzer::TryProcessAsSeek(const HarmonixMetasound::FMidiClockEvent & Event,int32 & BlockFrameAdvance,bool FirstEventAfterSeekOrLoop)
```

AST · строки 277–301

```
279 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
280 Если (const FSeek* AsSeek = Event.TryGet<FSeek>())
282   Записывает в LastPosWasSeekOrLoop значение true
284   Если (LastAdvanceUpToTick != -1)
286     Записывает в LastTempoMapTickProcessed значение AsSeek->TempoMapTick
287     Записывает в LastMidiClockSongPos->UpToTick значение LastAdvanceUpToTick
288     Записывает в LastMidiClockSongPos->TempoMapTick значение LastTempoMapTickProcessed
289     Записывает в LastMidiClockSongPos->SampleCount значение SampleCount + Event.BlockFrameIndex + BlockFrameAdvance
290     Записывает в LastMidiClockSongPos->MarkerType значение FMidiClockSongPosition::EMarkerType::LastPositionBeforeSeekLoop
291     Записывает в LastAdvanceUpToTick значение -1
294     Объявляет — FMidiClockSongPositionHistory::FScopedItemWriteRef Slot = History->Positions.GetNextAtomicWriteSlot();
295     Записывает в *Slot значение *LastMidiClockSongPos.Get()
298   Возвращает true
300 Возвращает false
```

<a id="sym-657480"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 9 · function

```
const FName & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetAnalyzerName()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static const FName AnalyzerName = "Harmonix.MidiStream";
12 Возвращает AnalyzerName
```

<a id="sym-657481"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 15 · function

```
const FName & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::GetDataType()
```

Границы Ctags · строки 15–18

```
17 Возвращает Metasound::GetMetasoundDataTypeName<FMidiStream>()
```

<a id="sym-657482"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 20 · function

```
const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FOutputs::GetValue()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static Metasound::Frontend::FAnalyzerOutput Value = { "LastMIDIEvent", Metasound::GetMetasoundDataTypeName<FMidiEventInfo>() };
23 Возвращает Value
```

<a id="sym-657483"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 26 · function

```
const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const TArray<Metasound::Frontend::FAnalyzerOutput> Outputs { FOutputs::GetValue() };
29 Возвращает Outputs
```

<a id="sym-657484"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FMidiStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 32 · function

```
HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::FMidiStreamVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 32–37

```
33 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , LastMidiEvent(FMidiEventInfoWriteRef::CreateNew())
36 Вызывает BindOutputData(FOutputs::GetValue().Name, InParams.OperatorSettings, Metasound::TDataReadReference{ LastMidiEvent })
```

<a id="sym-657485"></a>

## HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MidiStreamVertexAnalyzer.cpp, строка 39 · function

```
void HarmonixMetasound::Analysis::FMidiStreamVertexAnalyzer::Execute()
```

AST · строки 39–55

```
41 Объявляет — const FMidiStream& MidiStreamIn = GetVertexData<FMidiStream>();
43 Перебор — for (const FMidiStreamEvent& Event : MidiStreamIn.GetEventsInBlock())
45   Объявляет — FMidiEventInfo EventOut;
46   Если (const TSharedPtr<const FMidiClock, ESPMode::NotThreadSafe> Clock = MidiStreamIn.GetClock())
48     Записывает в EventOut.Timestamp значение Clock->GetSongMapEvaluator().TickToMusicTimestamp(Event.CurrentMidiTick)
50   Записывает в EventOut.TrackIndex значение Event.TrackIndex
51   Записывает в EventOut.MidiMessage значение Event.MidiMessage
52   Записывает в *LastMidiEvent значение MoveTemp(EventOut)
53   Вызывает MarkOutputDirty()
```

<a id="sym-657486"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetAnalyzerName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 9 · function

```
const FName & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetAnalyzerName()
```

Границы Ctags · строки 9–12

```
11 Возвращает AnalyzerName
```

<a id="sym-657487"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetDataType

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 14 · function

```
const FName & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::GetDataType()
```

Границы Ctags · строки 14–17

```
16 Возвращает Metasound::GetMetasoundDataTypeName<FMusicTransportEventStream>()
```

<a id="sym-657488"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FOutputs::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 19 · function

```
const Metasound::Frontend::FAnalyzerOutput & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FOutputs::GetValue()
```

Границы Ctags · строки 19–22

```
21 Возвращает TransportEvent
```

<a id="sym-657489"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 27 · function

```
const TArray<Metasound::Frontend::FAnalyzerOutput> & HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 27–30

```
29 Возвращает AnalyzerOutputs
```

<a id="sym-657490"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FMusicTransportEventStreamVertexAnalyzer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 34 · function

```
HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::FMusicTransportEventStreamVertexAnalyzer(const Metasound::Frontend::FCreateAnalyzerParams & InParams)
```

AST · строки 34–43

```
35 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference) , SeekDestination(FMusicSeekTargetWriteRef::CreateNew()) , LastMusicTransportEvent(FMusicTransportEventWriteRef::CreateNew()) , FramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock()) , SampleRate(InParams.OperatorSettings.GetSampleRate())
41 Вызывает BindOutputData(FOutputs::SeekDestination.Name, InParams.OperatorSettings, Metasound::TDataReadReference{ SeekDestination })
42 Вызывает BindOutputData(FOutputs::TransportEvent.Name, InParams.OperatorSettings, Metasound::TDataReadReference{ LastMusicTransportEvent })
```

<a id="sym-657491"></a>

## HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::Execute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/MusicTransportEventStreamVertexAnalyzer.cpp, строка 45 · function

```
void HarmonixMetasound::Analysis::FMusicTransportEventStreamVertexAnalyzer::Execute()
```

AST · строки 45–56

```
47 Объявляет — const FMusicTransportEventStream& MusicTransportEventStream = GetVertexData<FMusicTransportEventStream>();
48 Перебор — for (auto&& Event : MusicTransportEventStream.GetTransportEventsInBlock())
50   Записывает в *SeekDestination значение MusicTransportEventStream.GetNextSeekDestination()
51   Записывает в LastMusicTransportEvent->Time значение Metasound::FTime::FromSeconds(double(Event.SampleIndex + NumFrames) / SampleRate)
52   Записывает в LastMusicTransportEvent->Request значение Event.Request
53   Вызывает MarkOutputDirty()
55 Обновляет NumFrames операцией += с FramesPerBlock
```

<a id="sym-657492"></a>

## Harmonix::AudioReactivity::PeakTamerPrivate::SmoothValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 14 · function

```
float Harmonix::AudioReactivity::PeakTamerPrivate::SmoothValue(const float X0,const float Y1,const float DeltaTime,const float SmoothTime)
```

AST · строки 14–19

```
16 Объявляет — const float A0 = FMath::Clamp(DeltaTime / SmoothTime, 0.0f, 1.0f);
17 Объявляет — const float B1 = 1.0f - A0;
18 Возвращает X0 * A0 + Y1 * B1
```

<a id="sym-657493"></a>

## Harmonix::AudioReactivity::FPeakTamer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 22 · function

```
void Harmonix::AudioReactivity::FPeakTamer::Configure(const FHarmonixPeakTamerSettings & InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в Settings значение InSettings
```

<a id="sym-657494"></a>

## Harmonix::AudioReactivity::FPeakTamer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 27 · function

```
void Harmonix::AudioReactivity::FPeakTamer::Update(float InputValue,float DeltaTimeSeconds)
```

AST · строки 27–61

```
29 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPeakTamer::Update)
32 Записывает в InputValue значение FMath::Max(InputValue, 0.0f)
33 Записывает в DeltaTimeSeconds значение FMath::Max(DeltaTimeSeconds, 0.0f)
37 Объявляет — const float SmoothTimeSeconds = InputValue > Peak ? Settings.PeakAttackTimeSeconds : Settings.PeakReleaseTimeSeconds;
38 Записывает в Peak значение PeakTamerPrivate::SmoothValue(InputValue, Peak, DeltaTimeSeconds, SmoothTimeSeconds)
44 Объявляет — const float Max = FMath::Max(Peak, 1.0f);
45 Объявляет — const float ScaledValue = InputValue / Max;
48 Если (Settings.bEnableValueSmoothing)
50   Объявляет — const float SmoothTimeSeconds = ScaledValue > Value ? Settings.ValueAttackTimeSeconds : Settings.ValueReleaseTimeSeconds;
53   Объявляет — const float NewValue = PeakTamerPrivate::SmoothValue(ScaledValue, Value, DeltaTimeSeconds, SmoothTimeSeconds);
54   Записывает в Value значение FMath::Min(NewValue, 1.0f)
56 Иначе
58   Записывает в Value значение FMath::Min(ScaledValue, 1.0f)
```

<a id="sym-657495"></a>

## UHarmonixPeakTamer::CreateHarmonixPeakTamer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 65 · function

```
UHarmonixPeakTamer * UHarmonixPeakTamer::CreateHarmonixPeakTamer()
```

AST · строки 65–68

```
67 Возвращает NewObject<UHarmonixPeakTamer>()
```

<a id="sym-657496"></a>

## UHarmonixPeakTamer::Configure

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 70 · function

```
void UHarmonixPeakTamer::Configure(const FHarmonixPeakTamerSettings & Settings)
```

Передаёт управление PeakTamer.Configure с аргументами Settings. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает PeakTamer.Configure(Settings)
```

<a id="sym-657497"></a>

## UHarmonixPeakTamer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 75 · function

```
void UHarmonixPeakTamer::Update(const float InputValue,const float DeltaTimeSeconds)
```

Передаёт управление PeakTamer.Update с аргументами InputValue, DeltaTimeSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает PeakTamer.Update(InputValue, DeltaTimeSeconds)
```

<a id="sym-657498"></a>

## UHarmonixPeakTamer::GetPeak

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 80 · function

```
float UHarmonixPeakTamer::GetPeak() const
```

Возвращает результат PeakTamer.GetPeak без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает PeakTamer.GetPeak()
```

<a id="sym-657499"></a>

## UHarmonixPeakTamer::GetValue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Analysis/PeakTamer.cpp, строка 85 · function

```
float UHarmonixPeakTamer::GetValue() const
```

Возвращает результат PeakTamer.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает PeakTamer.GetValue()
```

<a id="sym-657500"></a>

## FMetasoundMusicClockDriver::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 52 · function

```
TOptional<FVector> FMetasoundMusicClockDriver::TryGetAudioSourceLocation() const
```

AST · строки 52–59

```
54 Если (UAudioComponent* AudioComponent = AudioComponentToWatch.Get())
56   Возвращает AudioComponent->GetComponentLocation()
58 Возвращает {}
```

<a id="sym-657501"></a>

## FMetasoundMusicClockDriver::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 61 · function

```
bool FMetasoundMusicClockDriver::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase,FMidiSongPos & OutResult) const
```

AST · строки 61–111

```
63 Объявляет — using namespace HarmonixMetasound::Analysis;
65 Вызывает check(IsInGameThread())
68 Если (!ClockHistory)
70   Возвращает false
73 Если (!CurrentMapChain || !CurrentMapChain->SongMaps)
75   Возвращает false
78 Объявляет — const FPerTimebaseSmoothedClockState* ClockState = nullptr;
80 Выбор ветви — switch (Timebase)
82   Ветка ECalibratedMusicTimebase::AudioRenderTime
82     Записывает в ClockState значение &AudioRenderState
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ECalibratedMusicTimebase::ExperiencedTime
83     Записывает в ClockState значение &PlayerExperienceState
83     Выходит из ближайшего цикла или switch — break;
84   Ветка ECalibratedMusicTimebase::VideoRenderTime
85   Ветка default
85     Записывает в ClockState значение &VideoRenderState
85     Выходит из ближайшего цикла или switch — break;
88 Объявляет — float AbsMs = ClockState->TempoMapMs + MsOffset;
89 Объявляет — float TempoMapOffsetTick = CurrentMapChain->SongMaps->MsToTick(AbsMs);
90 Объявляет — float RelativeTicks = TempoMapOffsetTick - ClockState->TempoMapTick;
91 Объявляет — float SmoothedOffsetTick = ClockState->LocalTick + RelativeTicks;
93 Если (CurrentMapChain->LoopLengthTicks > 0)
95   Цикл с условием — while (SmoothedOffsetTick < 0.0f)
97     Обновляет SmoothedOffsetTick операцией += с CurrentMapChain->LoopLengthTicks
99   Цикл с условием — while (SmoothedOffsetTick >= CurrentMapChain->LoopLengthTicks)
101     Обновляет SmoothedOffsetTick операцией -= с CurrentMapChain->LoopLengthTicks
106 Вызывает OutResult.SetByTick(SmoothedOffsetTick, *(CurrentMapChain->SongMaps))
108 Записывает в OutResult.Tempo значение CurrentMapChain->SongMaps->GetTempoAtTick(FMath::FloorToInt32(TempoMapOffsetTick))
110 Возвращает true
```

<a id="sym-657502"></a>

## FMetasoundMusicClockDriver::CalculateSongPosAtMsForLoopingOrMonotonicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 113 · function

```
FMidiSongPos FMetasoundMusicClockDriver::CalculateSongPosAtMsForLoopingOrMonotonicClock(float AbsoluteMs,float & PositionTick,bool & SeekDetected,bool & LoopDetected) const
```

AST · строки 113–172

```
115 Объявляет — using namespace HarmonixMetasound::Analysis;
116 Объявляет — FMidiSongPos OutSongPos;
117 Если (!ClockHistory)
119   Записывает в PositionTick значение 0.0f
120   Возвращает OutSongPos
123 Если (!CurrentMapChain || !CurrentMapChain->SongMaps)
125   Записывает в PositionTick значение 0.0f
126   Возвращает OutSongPos
129 Объявляет — float NewPositionTick = 0.0f;
130 Если (CurrentMapChain->LoopLengthTicks > 0)
132   Объявляет — float DrivingTick = CurrentMapChain->SongMaps->MsToTick(AbsoluteMs);
133   Объявляет — float TickPastLoop = (float)(CurrentMapChain->FirstTickInLoop + CurrentMapChain->LoopLengthTicks);
134   Если (DrivingTick >= TickPastLoop)
136     Объявляет — float WrappedTick = FMath::Fmod(DrivingTick - CurrentMapChain->FirstTickInLoop, (float)CurrentMapChain->LoopLengthTicks);
137     Записывает в LoopDetected значение (PositionTick - WrappedTick) > (float)(CurrentMapChain->LoopLengthTicks - 240)
138     Если (LoopDetected)
140       Вызывает UE_LOGF(LogMetasoundMusicClockDriver, VeryVerbose, "Detected loop when calculating song pos (%f -> %f -> %f -> %d )", PositionTick, WrappedTick, PositionTick - WrappedTick, CurrentMapChain->LoopLengthTicks)
142     Вызывает OutSongPos.SetByTick(WrappedTick, *CurrentMapChain->SongMaps)
143     Записывает в OutSongPos.Tempo значение CurrentMapChain->SongMaps->GetTempoAtTick(FMath::FloorToInt32(DrivingTick))
145     Если (!LoopDetected)
147       Записывает в SeekDetected значение CheckForSeek(PositionTick, WrappedTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
148       Если (SeekDetected)
150         Вызывает UE_LOGF(LogMetasoundMusicClockDriver, VeryVerbose, "Detected seek when calculating song pos (%f -> %f)", PositionTick, WrappedTick)
154     Записывает в PositionTick значение WrappedTick
155     Возвращает OutSongPos
157   Записывает в NewPositionTick значение DrivingTick
159 Иначе
161   Записывает в NewPositionTick значение CurrentMapChain->SongMaps->MsToTick(AbsoluteMs)
164 Вызывает OutSongPos.SetByTimeAndTick(AbsoluteMs, NewPositionTick, *(CurrentMapChain->SongMaps))
165 Записывает в SeekDetected значение CheckForSeek(PositionTick, NewPositionTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
166 Если (SeekDetected)
168   Вызывает UE_LOGF(LogMetasoundMusicClockDriver, VeryVerbose, "Detected seek when calculating song pos (%f -> %f)", PositionTick, NewPositionTick)
170 Записывает в PositionTick значение NewPositionTick
171 Возвращает OutSongPos
```

<a id="sym-657503"></a>

## FMetasoundMusicClockDriver::CalculateSongPosAtMsForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 174 · function

```
FMidiSongPos FMetasoundMusicClockDriver::CalculateSongPosAtMsForOffsetClock(float PositionMs,float ClockTickOffsetFromDrivingClock,float & PositionTick,bool & SeekDetected) const
```

AST · строки 174–206

```
176 Объявляет — using namespace HarmonixMetasound::Analysis;
178 Объявляет — FMidiSongPos OutSongPos;
180 Если (!ClockHistory)
182   Записывает в PositionTick значение 0.0f
183   Возвращает OutSongPos
186 Если (!CurrentMapChain || !CurrentMapChain->SongMaps)
188   Записывает в PositionTick значение 0.0f
189   Возвращает OutSongPos
192 Объявляет — float NewPositionTick = CurrentMapChain->SongMaps->MsToTick(PositionMs);
194 Вызывает OutSongPos.SetByTick(NewPositionTick, *CurrentMapChain->SongMaps)
195 Записывает в OutSongPos.Tempo значение CurrentMapChain->SongMaps->GetTempoAtTick(FMath::FloorToInt32(NewPositionTick - ClockTickOffsetFromDrivingClock))
197 Записывает в SeekDetected значение CheckForSeek(PositionTick, NewPositionTick, OutSongPos.Tempo, CurrentMapChain->SongMaps->GetTicksPerQuarterNote())
198 Если (SeekDetected)
200   Вызывает UE_LOGF(LogMetasoundMusicClockDriver, VeryVerbose, "Detected seek when calculating song pos (%f -> %f)", PositionTick, NewPositionTick)
203 Записывает в PositionTick значение NewPositionTick
205 Возвращает OutSongPos
```

<a id="sym-657504"></a>

## FMetasoundMusicClockDriver::CheckForSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 208 · function

```
bool FMetasoundMusicClockDriver::CheckForSeek(float FirstTick,float NextTick,float CurrentTempo,int32 TicksPerQuarter) const
```

AST · строки 208–214

```
210 Объявляет — float QuartersPerSecond = CurrentTempo / 60.0f;
211 Объявляет — float ExpectedDeltaQuarters = QuartersPerSecond * DeltaSecondsBetweenRefreshes;
212 Объявляет — float ExpectedDeltaTicks = ExpectedDeltaQuarters * (float)TicksPerQuarter;
213 Возвращает FMath::Abs(ExpectedDeltaTicks - (NextTick - FirstTick)) > (ExpectedDeltaTicks * 2.0f)
```

<a id="sym-657505"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 216 · function

```
bool FMetasoundMusicClockDriver::RefreshCurrentSongPos()
```

AST · строки 216–256

```
219 Если (ensureMsgf( IsInGameThread(), TEXT("%hs called from non-game thread.  This is not supported"), __FUNCTION__) == false)
224   Возвращает false
227 Если (AudioComponentToWatch.IsValid())
229   Если (!CurrentGeneratorHandle)
232     Вызывает AttemptToConnectToAudioComponentsMetasound(AudioComponentToWatch.Get(), OnAttachedDelegate, OnDetachedDelegate)
236 Если (bRunning)
238   Если (ClockHistory)
241     Вызывает RefreshCurrentSongPosFromHistory()
242     Возвращает true
244   Иначе
247     Если (!WasEverConnected || RunPastMusicEnd)
249       Вызывает RefreshCurrentSongPosFromWallClock()
250       Возвращает true
255 Возвращает false
```

<a id="sym-657506"></a>

## FMetasoundMusicClockDriver::OnStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 258 · function

```
void FMetasoundMusicClockDriver::OnStart()
```

AST · строки 258–267

```
260 Вызывает check(IsInGameThread())
262 Записывает в SongPosOffsetMs значение 0.0f
263 Записывает в RenderStartSampleCount значение 0
264 Записывает в RenderStartWallClockTimeSeconds значение 0.0
265 Записывает в FreeRunStartTimeSecs значение GetWallClockTime()
266 Записывает в bRunning значение true
```

<a id="sym-657507"></a>

## FMetasoundMusicClockDriver::OnPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 269 · function

```
void FMetasoundMusicClockDriver::OnPause()
```

AST · строки 269–273

```
271 Вызывает check(IsInGameThread())
272 Записывает в bRunning значение false
```

<a id="sym-657508"></a>

## FMetasoundMusicClockDriver::OnContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 275 · function

```
void FMetasoundMusicClockDriver::OnContinue()
```

AST · строки 275–283

```
277 Вызывает check(IsInGameThread())
278 Если (!ClockHistory)
280   Вызывает RefreshCurrentSongPosFromWallClock()
282 Записывает в bRunning значение true
```

<a id="sym-657509"></a>

## FMetasoundMusicClockDriver::OnStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 285 · function

```
void FMetasoundMusicClockDriver::OnStop()
```

AST · строки 285–289

```
287 Вызывает check(IsInGameThread())
288 Записывает в bRunning значение false
```

<a id="sym-657510"></a>

## FMetasoundMusicClockDriver::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 291 · function

```
void FMetasoundMusicClockDriver::Disconnect()
```

AST · строки 291–298

```
293 Вызывает check(IsInGameThread())
294 Вызывает SetClockHistory(nullptr)
295 Вызывает DetachAllCallbacks()
296 Вызывает AudioComponentToWatch.Reset()
297 Вызывает CurrentGeneratorHandle.Reset()
```

<a id="sym-657511"></a>

## FMetasoundMusicClockDriver::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 300 · function

```
const ISongMapEvaluator * FMetasoundMusicClockDriver::GetCurrentSongMapEvaluator() const
```

AST · строки 300–309

```
302 Объявляет — using namespace HarmonixMetasound::Analysis;
303 Вызывает check(IsInGameThread())
304 Если (ClockHistory && CurrentMapChain && CurrentMapChain->SongMaps)
306   Возвращает CurrentMapChain->SongMaps.Get()
308 Возвращает &DefaultMaps
```

<a id="sym-657512"></a>

## FMetasoundMusicClockDriver::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 311 · function

```
bool FMetasoundMusicClockDriver::LoopedThisFrame(ECalibratedMusicTimebase Timebase) const
```

AST · строки 311–321

```
313 Выбор ветви — switch (Timebase)
315   Ветка ECalibratedMusicTimebase::RawAudioRenderTime
316   Ветка ECalibratedMusicTimebase::AudioRenderTime
316     Возвращает AudioRenderLoopDetected
317   Ветка ECalibratedMusicTimebase::ExperiencedTime
317     Возвращает PlayerExperiencedLoopDetected
318   Ветка ECalibratedMusicTimebase::VideoRenderTime
319   Ветка default
319     Возвращает VideoRenderLoopDetected
```

<a id="sym-657513"></a>

## FMetasoundMusicClockDriver::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 323 · function

```
bool FMetasoundMusicClockDriver::SeekedThisFrame(ECalibratedMusicTimebase Timebase) const
```

AST · строки 323–333

```
325 Выбор ветви — switch (Timebase)
327   Ветка ECalibratedMusicTimebase::RawAudioRenderTime
328   Ветка ECalibratedMusicTimebase::AudioRenderTime
328     Возвращает AudioRenderSeekDetected
329   Ветка ECalibratedMusicTimebase::ExperiencedTime
329     Возвращает PlayerExperiencedSeekDetected
330   Ветка ECalibratedMusicTimebase::VideoRenderTime
331   Ветка default
331     Возвращает VideoRenderSeekDetected
```

<a id="sym-657514"></a>

## FMetasoundMusicClockDriver::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 336 · function

```
FString FMetasoundMusicClockDriver::GetDisplayName() const
```

AST · строки 336–349

```
338 Ветка препроцессора — #if WITH_EDITORONLY_DATA
340   Если (UAudioComponent* Component = AudioComponentToWatch.Get())
342     Если (UMetaSoundSource* Source = Cast<UMetaSoundSource>(Component->GetSound()))
344       Возвращает FString::Printf(TEXT("Metasound: %s"), *Source->GetDisplayName().ToString())
348 Возвращает TEXT("Metasound")
```

<a id="sym-657515"></a>

## FMetasoundMusicClockDriver::ConnectToAudioComponentsMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 352 · function

```
bool FMetasoundMusicClockDriver::ConnectToAudioComponentsMetasound(UAudioComponent * InAudioComponent,FName MetasoundOuputPinName,UMetasoundGeneratorHandle::FOnAttached::FDelegate OnGeneratorAttachedCallback,UMetasoundGeneratorHandle::FOnDetached::FDelegate OnGeneratorDetachedCallback)
```

AST · строки 352–371

```
358 Записывает в OnAttachedDelegate значение OnGeneratorAttachedCallback
359 Записывает в OnDetachedDelegate значение OnGeneratorDetachedCallback
361 Записывает в AudioComponentToWatch значение InAudioComponent
362 Записывает в MetasoundOutputName значение MetasoundOuputPinName
363 Объявляет — bool Connected = AttemptToConnectToAudioComponentsMetasound(InAudioComponent, OnGeneratorAttachedCallback, OnGeneratorDetachedCallback);
365 Если (GetState() == EMusicClockState::Running)
367   Вызывает OnStart()
370 Возвращает Connected
```

<a id="sym-657516"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 373 · function

```
bool FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound(UAudioComponent * InAudioComponent,UMetasoundGeneratorHandle::FOnAttached::FDelegate OnGeneratorAttachedCallback,UMetasoundGeneratorHandle::FOnDetached::FDelegate OnGeneratorDetachedCallback)
```

AST · строки 373–427

```
378 Объявляет — using namespace HarmonixMetasound::Analysis;
380 Вызывает check(IsInGameThread())
381 Если (!AudioComponentToWatch.IsValid() || MetasoundOutputName.IsNone())
383   Возвращает false
387 Если (!Cast<UMetaSoundSource>(AudioComponentToWatch->GetSound()))
389   Возвращает false
392 Вызывает DetachAllCallbacks()
393 Вызывает CurrentGeneratorHandle.Reset(UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(AudioComponentToWatch.Get()))
394 Если (!CurrentGeneratorHandle)
396   Возвращает false
399 Объявляет — bool WatchingOutput = CurrentGeneratorHandle->WatchOutput(MetasoundOutputName, FOnMetasoundOutputValueChangedNative::CreateLambda([](FName, const FMetaSoundOutput&) {}), FMidiSongPosVertexAnalyzer::GetAnalyzerName(), FMidiSongPosVertexAnalyzer::SongPosition.Name);
403 Если (WatchingOutput)
405   Вызывает ensure(CurrentGeneratorHandle->TryCreateAnalyzerAddress(MetasoundOutputName, FMidiSongPosVertexAnalyzer::GetAnalyzerName(), FMidiSongPosVertexAnalyzer::SongPosition.Name, MidiSongPosAnalyzerAddress))
411 Записывает в GeneratorAttachedCallbackHandle значение CurrentGeneratorHandle->OnGeneratorHandleAttached.AddLambda([this, OnGeneratorAttachedCallback]() { OnGeneratorAttached(); OnGeneratorAttachedCallback.ExecuteIfBound(); })
416 Записывает в GeneratorDetachedCallbackHandle значение CurrentGeneratorHandle->OnGeneratorHandleDetached.AddLambda([this, OnGeneratorDetachedCallback]() { OnGeneratorDetached(); OnGeneratorDetachedCallback.ExecuteIfBound(); })
421 Записывает в GeneratorIOUpdatedCallbackHandle значение CurrentGeneratorHandle->OnIOUpdatedWithChanges.AddLambda([this](const TArray<Metasound::FVertexInterfaceChange>& VertexInterfaceChanges){OnGeneratorIOUpdatedWithChanges(VertexInterfaceChanges);})
422 Объявляет — UMetasoundGeneratorHandle::FOnSetGraph::FDelegate OnSetGraph;
423 Вызывает OnSetGraph.BindLambda([this](){OnGraphSet();})
424 Записывает в GraphChangedCallbackHandle значение CurrentGeneratorHandle->AddGraphSetCallback(MoveTemp(OnSetGraph))
426 Возвращает true
```

<a id="sym-657517"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 400 · function

```
FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10102(FName, const FMetaSoundOutput&)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Пустое тело функции.
```

<a id="sym-657518"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 412 · function

```
FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10202()
```

Лямбда AST · строки 412–415

```
411 Захват лямбды — [this, OnGeneratorAttachedCallback]
413 Вызывает OnGeneratorAttached()
414 Вызывает OnGeneratorAttachedCallback.ExecuteIfBound()
```

<a id="sym-657519"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 417 · function

```
FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10302()
```

Лямбда AST · строки 417–420

```
416 Захват лямбды — [this, OnGeneratorDetachedCallback]
418 Вызывает OnGeneratorDetached()
419 Вызывает OnGeneratorDetachedCallback.ExecuteIfBound()
```

<a id="sym-657520"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 421 · function

```
FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10402(const TArray<Metasound::FVertexInterfaceChange>& VertexInterfaceChanges)
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [this]
421 Вызывает OnGeneratorIOUpdatedWithChanges(VertexInterfaceChanges)
```

<a id="sym-657521"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10502

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 423 · function

```
FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound::__anonddabffc10502()
```

Лямбда AST · строки 423–423

```
423 Захват лямбды — [this]
423 Вызывает OnGraphSet()
```

<a id="sym-657522"></a>

## FMetasoundMusicClockDriver::DetachAllCallbacks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 429 · function

```
void FMetasoundMusicClockDriver::DetachAllCallbacks()
```

AST · строки 429–445

```
431 Если (CurrentGeneratorHandle)
433   Вызывает CurrentGeneratorHandle->OnGeneratorHandleAttached.Remove(GeneratorAttachedCallbackHandle)
434   Вызывает GeneratorAttachedCallbackHandle.Reset()
435   Вызывает CurrentGeneratorHandle->OnGeneratorHandleDetached.Remove(GeneratorDetachedCallbackHandle)
436   Вызывает GeneratorDetachedCallbackHandle.Reset()
438   Вызывает CurrentGeneratorHandle->OnIOUpdatedWithChanges.Remove(GeneratorIOUpdatedCallbackHandle)
439   Вызывает GeneratorIOUpdatedCallbackHandle.Reset()
440   Вызывает CurrentGeneratorHandle->RemoveGraphSetCallback(GraphChangedCallbackHandle)
441   Вызывает GraphChangedCallbackHandle.Reset()
444 Вызывает SetClockHistory(nullptr)
```

<a id="sym-657523"></a>

## FMetasoundMusicClockDriver::OnGeneratorAttached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 447 · function

```
void FMetasoundMusicClockDriver::OnGeneratorAttached()
```

AST · строки 447–455

```
449 Записывает в WasEverConnected значение true
450 Записывает в UnderlyingGenerator значение CurrentGeneratorHandle->GetGenerator()
451 Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
452 Записывает в SmoothedAudioRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
453 Записывает в SmoothedPlayerExperienceClockHistoryCursor значение ClockHistory->CreateReadCursor()
454 Записывает в SmoothedVideoRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
```

<a id="sym-657524"></a>

## FMetasoundMusicClockDriver::OnGraphSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 457 · function

```
void FMetasoundMusicClockDriver::OnGraphSet()
```

AST · строки 457–463

```
459 Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
460 Записывает в SmoothedAudioRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
461 Записывает в SmoothedPlayerExperienceClockHistoryCursor значение ClockHistory->CreateReadCursor()
462 Записывает в SmoothedVideoRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
```

<a id="sym-657525"></a>

## FMetasoundMusicClockDriver::OnGeneratorIOUpdatedWithChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 466 · function

```
void FMetasoundMusicClockDriver::OnGeneratorIOUpdatedWithChanges(const TArray<Metasound::FVertexInterfaceChange> & VertexInterfaceChanges)
```

AST · строки 466–479

```
468 Если (!MetasoundOutputName.IsNone())
470   Если (VertexInterfaceChanges.Num() > 0)
472     Вызывает SetClockHistory(UMidiClockUpdateSubsystem::GetOrCreateClockHistory(MidiSongPosAnalyzerAddress))
473     Записывает в SmoothedAudioRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
474     Записывает в SmoothedPlayerExperienceClockHistoryCursor значение ClockHistory->CreateReadCursor()
475     Записывает в SmoothedVideoRenderClockHistoryCursor значение ClockHistory->CreateReadCursor()
```

<a id="sym-657526"></a>

## FMetasoundMusicClockDriver::OnGeneratorDetached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 482 · function

```
void FMetasoundMusicClockDriver::OnGeneratorDetached()
```

AST · строки 482–505

```
484 Объявляет — TWeakPtr<Metasound::FMetasoundGenerator> DetachingGenerator = CurrentGeneratorHandle->GetGenerator();
485 Если (DetachingGenerator != UnderlyingGenerator)
488   Завершает вызов без значения
491 Объявляет — using namespace HarmonixMetasound::Analysis;
492 Если (GetState() != EMusicClockState::Stopped)
494   Если (ClockHistory && CurrentMapChain && CurrentMapChain->SongMaps)
496     Вызывает DefaultMaps.Copy(*(CurrentMapChain->SongMaps), 0, LastTickSeen)
498   Записывает в SongPosOffsetMs значение GetCurrentSmoothedAudioRenderSongPos().SecondsIncludingCountIn * 1000.0f
499   Записывает в FreeRunStartTimeSecs значение GetWallClockTime()
501 Вызывает SetClockHistory(nullptr)
502 Записывает в SmoothedAudioRenderClockHistoryCursor значение HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor()
503 Записывает в SmoothedPlayerExperienceClockHistoryCursor значение HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor()
504 Записывает в SmoothedVideoRenderClockHistoryCursor значение HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor()
```

<a id="sym-657527"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPosFromWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 507 · function

```
void FMetasoundMusicClockDriver::RefreshCurrentSongPosFromWallClock()
```

AST · строки 507–517

```
509 Объявляет — double FreeRunTime = (GetWallClockTime() - FreeRunStartTimeSecs) * CurrentClockAdvanceRate;
510 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::RawAudioRenderTime, ((float)FreeRunTime * 1000.0) + SongPosOffsetMs, DefaultMaps)
511 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::AudioRenderTime, GetCurrentRawAudioRenderSongPos())
512 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::ExperiencedTime, GetCurrentSmoothedAudioRenderSongPos().SecondsIncludingCountIn * 1000.0f - FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs(), DefaultMaps)
513 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::VideoRenderTime, GetCurrentSmoothedAudioRenderSongPos().SecondsIncludingCountIn * 1000.0f - FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs(), DefaultMaps)
515 Объявляет — const FMidiSongPos& CurrentSmoothedAudioRenderSongPos = GetCurrentSmoothedAudioRenderSongPos();
516 Вызывает UpdateMusicPlaybackRate(CurrentSmoothedAudioRenderSongPos.Tempo, CurrentClockAdvanceRate, CurrentSmoothedAudioRenderSongPos.TimeSigNumerator, CurrentSmoothedAudioRenderSongPos.TimeSigDenominator)
```

<a id="sym-657528"></a>

## FMetasoundMusicClockDriver::HistoryFailureTypeToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 519 · function

```
FString FMetasoundMusicClockDriver::HistoryFailureTypeToString(FMetasoundMusicClockDriver::EHistoryFailureType Error)
```

AST · строки 519–530

```
521 Выбор ветви — switch (Error)
523   Ветка FMetasoundMusicClockDriver::EHistoryFailureType::None
523     Возвращает "None"
524   Ветка FMetasoundMusicClockDriver::EHistoryFailureType::NotEnoughDataInTheHistoryRing
524     Возвращает "NotEnoughDataInTheHistoryRing"
525   Ветка FMetasoundMusicClockDriver::EHistoryFailureType::NotEnoughHistory
525     Возвращает "NotEnoughHistory"
526   Ветка FMetasoundMusicClockDriver::EHistoryFailureType::LookingForTimeInTheFutureOfWhatHasEvenRendered
526     Возвращает "LookingForTimeInTheFutureOfWhatHasEvenRendered"
527   Ветка FMetasoundMusicClockDriver::EHistoryFailureType::CaughtUpToRenderPosition
527     Возвращает "CaughtUpToRenderPosition"
529 Возвращает "Unrecognized"
```

<a id="sym-657529"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPosFromHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 532 · function

```
void FMetasoundMusicClockDriver::RefreshCurrentSongPosFromHistory()
```

AST · строки 532–653

```
534 Объявляет — using namespace HarmonixMetasound::Analysis;
536 Вызывает check(IsInGameThread())
538 Если (!bRunning || !SmoothedAudioRenderClockHistoryCursor.DataAvailable())
540   Завершает вызов без значения
543 Если (!SmoothedAudioRenderClockHistoryCursor.Queue)
545   Завершает вызов без значения
548 Если (!CurrentMapChain || !CurrentMapChain->SongMaps || !CurrentMapChain->IsLatest())
550   Записывает в CurrentMapChain значение ClockHistory->GetLatestMapsForConsumer()
551   Если (!CurrentMapChain || !CurrentMapChain->SongMaps)
553     Завершает вызов без значения
557 Объявляет — auto Entry = ClockHistory->Positions.GetEntry(ClockHistory->Positions.GetLastWriteIndex());
558 Вызывает SetCurrentSongPosByTick(ECalibratedMusicTimebase::RawAudioRenderTime, Entry->Item.UpToTick, *(CurrentMapChain->SongMaps))
559 Объявляет — Metasound::FSampleCount LastRenderPosSampleCount = Entry->Item.SampleCount;
560 Объявляет — float SpeedAtRawRenderTime = Entry->Item.CurrentSpeed;
561 Записывает в LastTickSeen значение Entry->Item.UpToTick
562 Объявляет — bool bClockIsStopped = Entry->Item.CurrentTransportState != HarmonixMetasound::EMusicPlayerTransportState::Playing;
564 Если (RenderStartWallClockTimeSeconds == 0.0)
568   Записывает в RenderStartSampleCount значение LastRenderPosSampleCount
569   Записывает в RenderStartWallClockTimeSeconds значение GetWallClockTime() - (double)RenderStartSampleCount / (double)ClockHistory->SampleRate
570   Записывает в RenderSmoothingLagSeconds значение MetasoundMusicClockDriver::SmoothedAudioRenderLagSeconds
571   Вызывает ErrorTracker.Reset()
572   Записывает в LastRefreshWallClockTimeSeconds значение RenderStartWallClockTimeSeconds
575 Объявляет — double CurrentWallClockSeconds = GetWallClockTime();
576 Записывает в DeltaSecondsBetweenRefreshes значение CurrentWallClockSeconds - LastRefreshWallClockTimeSeconds
577 Записывает в LastRefreshWallClockTimeSeconds значение CurrentWallClockSeconds
579 Объявляет — double ExpectedRenderedSeconds = (CurrentWallClockSeconds - RenderStartWallClockTimeSeconds) * SyncSpeed * MetasoundMusicClockDriver::Fudge;
580 Объявляет — double RenderedSeconds = (double)LastRenderPosSampleCount / (double)ClockHistory->SampleRate;
581 Объявляет — double Error = RenderedSeconds - ExpectedRenderedSeconds;
583 Если (!bClockIsStopped)
585   Вызывает ErrorTracker.Push(Error)
587   Если (FMath::Abs(ErrorTracker.Min()) > MetasoundMusicClockDriver::MaxErrorSecondsBeforeJump)
589     Вызывает UE_LOGF(LogMetasoundMusicClockDriver, Verbose, "======== MASSIVE ERROR (%f) - SEEKING ===========", (float)Error)
590     Записывает в RenderStartSampleCount значение LastRenderPosSampleCount
591     Записывает в RenderStartWallClockTimeSeconds значение GetWallClockTime() - (double)RenderStartSampleCount / (double)ClockHistory->SampleRate
592     Записывает в ExpectedRenderedSeconds значение RenderedSeconds
593     Записывает в RenderSmoothingLagSeconds значение MetasoundMusicClockDriver::SmoothedAudioRenderLagSeconds
594     Вызывает ErrorTracker.Reset()
595     Записывает в Error значение 0
596     Записывает в SyncSpeed значение 1.0
600   Если (ExpectedRenderedSeconds > 0.0)
602     Обновляет SyncSpeed операцией += с MetasoundMusicClockDriver::kP * ErrorTracker.Min() / ExpectedRenderedSeconds
604   Записывает в SyncSpeed значение FMath::Clamp(SyncSpeed, MetasoundMusicClockDriver::SlowestCorrectionSpeed, MetasoundMusicClockDriver::FastestCorrectionSpeed)
609 Объявляет — Metasound::FSampleCount ExpectedRenderPosSampleCount = (Metasound::FSampleCount)(ExpectedRenderedSeconds * (double)ClockHistory->SampleRate);
613 Объявляет — const FMidiSongPos& CurrentSmoothedAudioRenderSongPos = GetCurrentSmoothedAudioRenderSongPos();
614 Объявляет — float SpeedAtSmoothRenderedTime = 1.0f;
615 Объявляет — float SmoothedTick = GetCurrentSongMapEvaluator()->MsToTick(CurrentSmoothedAudioRenderSongPos.SecondsIncludingCountIn * 1000.0f);
616 Объявляет — float SmoothedTempoMapTick = AudioRenderState.TempoMapTick;
617 Объявляет — EHistoryFailureType Result = CalculateSmoothedTick(ExpectedRenderPosSampleCount, LastRenderPosSampleCount, SmoothedTick, SmoothedTempoMapTick, SpeedAtSmoothRenderedTime, SmoothedAudioRenderClockHistoryCursor, RenderSmoothingLagSeconds);
619 Если (Result != EHistoryFailureType::None)
621   Если (LastRenderPosSampleCount > (RenderSmoothingLagSeconds * ClockHistory->SampleRate * 2))
623     Если (RenderSmoothingLagSeconds < 0.250f)
625       Обновляет RenderSmoothingLagSeconds операцией += с 0.005f
626       Вызывает UE_LOGF(LogMetasoundMusicClockDriver, Verbose, "(%lld) Smoothed Render Time too close to actual render time. Bumping up smoothing lag! (%f)", LastRenderPosSampleCount, RenderSmoothingLagSeconds)
628     Иначе
630       Вызывает UE_LOGF(LogMetasoundMusicClockDriver, Verbose, "(%lld) Smoothed Render Time too close to actual render time. ALREADY MAX SMOOTHING LAG! (%f)", LastRenderPosSampleCount, RenderSmoothingLagSeconds)
633   Иначе
635     Вызывает UE_LOGF(LogMetasoundMusicClockDriver, Verbose, "(%lld) Smoothed Render Time too close to actual render time. WAITING!", LastRenderPosSampleCount)
637   Завершает вызов без значения
640 Если (SmoothedTempoMapTick != SmoothedTick && CurrentMapChain->LoopLengthTicks <= 0)
644   Вызывает UpdateCurrentTicksForOffsetClock(SmoothedTick, SmoothedTempoMapTick)
646 Иначе
649   Вызывает UpdateCurrentTicksForLoopingOrMonotonicClock(SmoothedTick, SmoothedTempoMapTick)
652 Вызывает UpdateMusicPlaybackRate(CurrentSmoothedAudioRenderSongPos.Tempo, SpeedAtRawRenderTime, CurrentSmoothedAudioRenderSongPos.TimeSigNumerator, CurrentSmoothedAudioRenderSongPos.TimeSigDenominator)
```

<a id="sym-657530"></a>

## FMetasoundMusicClockDriver::SetClockHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 655 · function

```
void FMetasoundMusicClockDriver::SetClockHistory(const UMidiClockUpdateSubsystem::FClockHistoryPtr & NewHistory)
```

AST · строки 655–664

```
657 Если (NewHistory != ClockHistory)
659   Записывает в ClockHistory значение NewHistory
662   Записывает в CurrentMapChain значение nullptr
```

<a id="sym-657531"></a>

## FMetasoundMusicClockDriver::UpdateCurrentTicksForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 666 · function

```
void FMetasoundMusicClockDriver::UpdateCurrentTicksForOffsetClock(float SmoothedTick,float SmoothedTempoMapTick)
```

AST · строки 666–707

```
668 Объявляет — float SmoothedPositionMs = CurrentMapChain->SongMaps->TickToMs(SmoothedTick);
671 Обновляет SmoothedPositionMs операцией += с RenderSmoothingLagSeconds * 1000.0f
674 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::AudioRenderTime, CalculateSongPosAtMsForOffsetClock(SmoothedPositionMs, SmoothedTick - SmoothedTempoMapTick, AudioRenderState.LocalTick, AudioRenderSeekDetected))
678 Объявляет — float SmoothedTempoMapMs = CurrentMapChain->SongMaps->TickToMs(SmoothedTempoMapTick);
679 Записывает в AudioRenderState.TempoMapMs значение SmoothedTempoMapMs + (RenderSmoothingLagSeconds * 1000.0f)
680 Записывает в AudioRenderState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(AudioRenderState.TempoMapMs)
684 Объявляет — float LookBehindLagMs = FHarmonixModule::Get().GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs();
685 Объявляет — float Ms = SmoothedPositionMs;
686 Обновляет Ms операцией -= с LookBehindLagMs
688 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::ExperiencedTime, CalculateSongPosAtMsForOffsetClock(Ms, SmoothedTick - SmoothedTempoMapTick, PlayerExperienceState.LocalTick, PlayerExperiencedSeekDetected))
692 Записывает в PlayerExperienceState.TempoMapMs значение AudioRenderState.TempoMapMs - LookBehindLagMs
693 Записывает в PlayerExperienceState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(PlayerExperienceState.TempoMapMs)
697 Записывает в LookBehindLagMs значение FHarmonixModule::Get().GetMeasuredVideoToAudioRenderOffsetMs()
698 Записывает в Ms значение SmoothedPositionMs
699 Обновляет Ms операцией -= с LookBehindLagMs
701 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::VideoRenderTime, CalculateSongPosAtMsForOffsetClock(Ms, SmoothedTick - SmoothedTempoMapTick, VideoRenderState.LocalTick, VideoRenderSeekDetected))
705 Записывает в VideoRenderState.TempoMapMs значение AudioRenderState.TempoMapMs - LookBehindLagMs
706 Записывает в VideoRenderState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(VideoRenderState.TempoMapMs)
```

<a id="sym-657532"></a>

## FMetasoundMusicClockDriver::UpdateCurrentTicksForLoopingOrMonotonicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 709 · function

```
void FMetasoundMusicClockDriver::UpdateCurrentTicksForLoopingOrMonotonicClock(float SmoothedTick,float SmoothedTempoMapTick)
```

AST · строки 709–742

```
711 Записывает в AudioRenderState.TempoMapMs значение CurrentMapChain->SongMaps->TickToMs(SmoothedTempoMapTick)
714 Обновляет AudioRenderState.TempoMapMs операцией += с RenderSmoothingLagSeconds * 1000.0f
717 Записывает в AudioRenderState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(AudioRenderState.TempoMapMs)
718 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::AudioRenderTime, CalculateSongPosAtMsForLoopingOrMonotonicClock(AudioRenderState.TempoMapMs, AudioRenderState.LocalTick, AudioRenderSeekDetected, AudioRenderLoopDetected))
725 Объявляет — float LookBehindLagMs = FHarmonixModule::Get().GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs();
726 Записывает в PlayerExperienceState.TempoMapMs значение AudioRenderState.TempoMapMs - LookBehindLagMs
727 Записывает в PlayerExperienceState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(PlayerExperienceState.TempoMapMs)
728 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::ExperiencedTime, CalculateSongPosAtMsForLoopingOrMonotonicClock(PlayerExperienceState.TempoMapMs, PlayerExperienceState.LocalTick, PlayerExperiencedSeekDetected, PlayerExperiencedLoopDetected))
735 Записывает в LookBehindLagMs значение FHarmonixModule::Get().GetMeasuredVideoToAudioRenderOffsetMs()
736 Записывает в VideoRenderState.TempoMapMs значение AudioRenderState.TempoMapMs - LookBehindLagMs
737 Записывает в VideoRenderState.TempoMapTick значение CurrentMapChain->SongMaps->MsToTick(VideoRenderState.TempoMapMs)
738 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::VideoRenderTime, CalculateSongPosAtMsForLoopingOrMonotonicClock(VideoRenderState.TempoMapMs, VideoRenderState.LocalTick, VideoRenderSeekDetected, VideoRenderLoopDetected))
```

<a id="sym-657533"></a>

## FMetasoundMusicClockDriver::CalculateSmoothedTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.cpp, строка 744 · function

```
FMetasoundMusicClockDriver::EHistoryFailureType FMetasoundMusicClockDriver::CalculateSmoothedTick(Metasound::FSampleCount ExpectedRenderPosSampleCount,Metasound::FSampleCount LastRenderPosSampleCount,float & SmoothedLocalTick,float & SmoothedTempoMapTick,float & CurrentSpeed,HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor & ReadCursor,float LookBehindSeconds)
```

AST · строки 744–806

```
747 Объявляет — using namespace HarmonixMetasound::Analysis;
750 Если (MetasoundMusicClockDriver::HighWaterNumDataAvailable < ReadCursor.NumDataAvailable())
752   Записывает в MetasoundMusicClockDriver::HighWaterNumDataAvailable значение ReadCursor.NumDataAvailable()
755 Объявляет — Metasound::FSampleCount LookingForSampleFrame = ExpectedRenderPosSampleCount - (LookBehindSeconds * ClockHistory->SampleRate);
757 Объявляет — int32 NumHistoryAvailable = ReadCursor.NumDataAvailable();
758 Если (LookingForSampleFrame >= LastRenderPosSampleCount && NumHistoryAvailable > 1)
760   Цикл с условием — while (ReadCursor.NumDataAvailable() > 1)
762     Вызывает ReadCursor.ConsumeNext()
764   Записывает в NumHistoryAvailable значение ReadCursor.NumDataAvailable()
767 Если (NumHistoryAvailable == 0)
769   Возвращает EHistoryFailureType::NotEnoughDataInTheHistoryRing
772 Объявляет — FMidiClockSongPositionHistory::FScopedItemPeekRef PeekNextRef = ReadCursor.PeekNext();
774 Если (NumHistoryAvailable == 1 || PeekNextRef->SampleCount > LookingForSampleFrame)
776   Записывает в SmoothedLocalTick значение (float)PeekNextRef->UpToTick
777   Записывает в SmoothedTempoMapTick значение (float)PeekNextRef->TempoMapTick
778   Записывает в CurrentSpeed значение PeekNextRef->CurrentSpeed
779   Возвращает EHistoryFailureType::None
783 Объявляет — FMidiClockSongPositionHistory::FScopedItemPeekRef PeekOneAheadRef(ReadCursor.PeekAhead(1));
784 Цикл с условием — while (PeekOneAheadRef && PeekOneAheadRef->SampleCount <= LookingForSampleFrame)
786   Вызывает ReadCursor.PeekAhead(2, PeekOneAheadRef)
787   Вызывает ReadCursor.PeekAhead(1, PeekNextRef)
788   Вызывает ReadCursor.ConsumeNext()
792 Если (!PeekOneAheadRef)
794   Возвращает EHistoryFailureType::CaughtUpToRenderPosition
797 Вызывает check(LookingForSampleFrame >= PeekNextRef->SampleCount && LookingForSampleFrame < PeekOneAheadRef->SampleCount)
800 Объявляет — float LerpAlpha = (float)(LookingForSampleFrame - PeekNextRef->SampleCount) / (float)(PeekOneAheadRef->SampleCount - PeekNextRef->SampleCount);
801 Записывает в SmoothedLocalTick значение FMath::Lerp<float>((float)PeekNextRef->UpToTick, (float)PeekOneAheadRef->UpToTick, LerpAlpha)
802 Записывает в SmoothedTempoMapTick значение FMath::Lerp<float>((float)PeekNextRef->TempoMapTick, (float)PeekOneAheadRef->TempoMapTick, LerpAlpha)
803 Записывает в CurrentSpeed значение PeekNextRef->CurrentSpeed
805 Возвращает EHistoryFailureType::None
```

<a id="sym-657534"></a>

## FMetasoundMusicClockDriver::FMetasoundMusicClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 17 · function

```
FMetasoundMusicClockDriver::FMetasoundMusicClockDriver(UObject * WorldContextObj,const FMetasoundMusicClockSettings & Settings)
```

AST · строки 17–18

```
18 Инициализирует — : FMusicClockDriverBase(WorldContextObj, Settings)
18 Пустое тело функции.
```

<a id="sym-657535"></a>

## FMetasoundMusicClockDriver::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 20 · prototype

```
TOptional<FVector> FMetasoundMusicClockDriver::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657500)

<a id="sym-657536"></a>

## FMetasoundMusicClockDriver::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 22 · prototype

```
bool FMetasoundMusicClockDriver::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase,FMidiSongPos & OutResult) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657501)

<a id="sym-657537"></a>

## FMetasoundMusicClockDriver::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 24 · prototype

```
void FMetasoundMusicClockDriver::Disconnect()
```

[Разбор связанной реализации](symbols-0658.md#sym-657510)

<a id="sym-657538"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 25 · prototype

```
bool FMetasoundMusicClockDriver::RefreshCurrentSongPos()
```

[Разбор связанной реализации](symbols-0658.md#sym-657505)

<a id="sym-657539"></a>

## FMetasoundMusicClockDriver::OnStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 26 · prototype

```
void FMetasoundMusicClockDriver::OnStart()
```

[Разбор связанной реализации](symbols-0658.md#sym-657506)

<a id="sym-657540"></a>

## FMetasoundMusicClockDriver::OnPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 27 · prototype

```
void FMetasoundMusicClockDriver::OnPause()
```

[Разбор связанной реализации](symbols-0658.md#sym-657507)

<a id="sym-657541"></a>

## FMetasoundMusicClockDriver::OnContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 28 · prototype

```
void FMetasoundMusicClockDriver::OnContinue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657508)

<a id="sym-657542"></a>

## FMetasoundMusicClockDriver::OnStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 29 · prototype

```
void FMetasoundMusicClockDriver::OnStop()
```

[Разбор связанной реализации](symbols-0658.md#sym-657509)

<a id="sym-657543"></a>

## FMetasoundMusicClockDriver::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 30 · prototype

```
const ISongMapEvaluator * FMetasoundMusicClockDriver::GetCurrentSongMapEvaluator() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657511)

<a id="sym-657544"></a>

## FMetasoundMusicClockDriver::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 32 · prototype

```
bool FMetasoundMusicClockDriver::LoopedThisFrame(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657512)

<a id="sym-657545"></a>

## FMetasoundMusicClockDriver::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 33 · prototype

```
bool FMetasoundMusicClockDriver::SeekedThisFrame(ECalibratedMusicTimebase Timebase) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657513)

<a id="sym-657546"></a>

## FMetasoundMusicClockDriver::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 36 · prototype

```
FString FMetasoundMusicClockDriver::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657514)

<a id="sym-657547"></a>

## FMetasoundMusicClockDriver::__anon1a8844a60102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 42 · function

```
FMetasoundMusicClockDriver::__anon1a8844a60102()
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Пустое тело функции.
```

<a id="sym-657548"></a>

## FMetasoundMusicClockDriver::__anon1a8844a60202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 43 · function

```
FMetasoundMusicClockDriver::__anon1a8844a60202()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Пустое тело функции.
```

<a id="sym-657549"></a>

## FMetasoundMusicClockDriver::ConnectToAudioComponentsMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 39 · prototype

```
bool FMetasoundMusicClockDriver::ConnectToAudioComponentsMetasound(UAudioComponent * InAudioComponent,FName MetasoundOuputPinName="MIDI Clock",UMetasoundGeneratorHandle::FOnAttached::FDelegate OnGeneratorAttachedCallback=UMetasoundGeneratorHandle::FOnAttached::FDelegate::CreateLambda ([](){}),UMetasoundGeneratorHandle::FOnDetached::FDelegate OnGeneratorDetachedCallback=UMetasoundGeneratorHandle::FOnDetached::FDelegate::CreateLambda ([](){}))
```

[Разбор связанной реализации](symbols-0658.md#sym-657515)

<a id="sym-657550"></a>

## FMetasoundMusicClockDriver::OnGeneratorAttached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 48 · prototype

```
void FMetasoundMusicClockDriver::OnGeneratorAttached()
```

[Разбор связанной реализации](symbols-0658.md#sym-657523)

<a id="sym-657551"></a>

## FMetasoundMusicClockDriver::OnGeneratorDetached

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 49 · prototype

```
void FMetasoundMusicClockDriver::OnGeneratorDetached()
```

[Разбор связанной реализации](symbols-0658.md#sym-657526)

<a id="sym-657552"></a>

## FMetasoundMusicClockDriver::OnGraphSet

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 50 · prototype

```
void FMetasoundMusicClockDriver::OnGraphSet()
```

[Разбор связанной реализации](symbols-0658.md#sym-657524)

<a id="sym-657553"></a>

## FMetasoundMusicClockDriver::OnGeneratorIOUpdatedWithChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 51 · prototype

```
void FMetasoundMusicClockDriver::OnGeneratorIOUpdatedWithChanges(const TArray<Metasound::FVertexInterfaceChange> & VertexInterfaceChanges)
```

[Разбор связанной реализации](symbols-0658.md#sym-657525)

<a id="sym-657554"></a>

## FMetasoundMusicClockDriver::CalculateSongPosAtMsForLoopingOrMonotonicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 114 · prototype

```
FMidiSongPos FMetasoundMusicClockDriver::CalculateSongPosAtMsForLoopingOrMonotonicClock(float AbsoluteMs,float & PositionTick,bool & SeekDetected,bool & LoopDetected) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657502)

<a id="sym-657555"></a>

## FMetasoundMusicClockDriver::CalculateSongPosAtMsForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 115 · prototype

```
FMidiSongPos FMetasoundMusicClockDriver::CalculateSongPosAtMsForOffsetClock(float PositionMs,float ClockTickOffsetFromDrivingClock,float & PositionTick,bool & SeekDetected) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657503)

<a id="sym-657556"></a>

## FMetasoundMusicClockDriver::CheckForSeek

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 116 · prototype

```
bool FMetasoundMusicClockDriver::CheckForSeek(float FirstTick,float NextTick,float CurrentTempo,int32 TicksPerQuarter) const
```

[Разбор связанной реализации](symbols-0658.md#sym-657504)

<a id="sym-657557"></a>

## FMetasoundMusicClockDriver::UpdateCurrentTicksForOffsetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 118 · prototype

```
void FMetasoundMusicClockDriver::UpdateCurrentTicksForOffsetClock(float SmoothedTick,float SmoothedTempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657531)

<a id="sym-657558"></a>

## FMetasoundMusicClockDriver::UpdateCurrentTicksForLoopingOrMonotonicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 119 · prototype

```
void FMetasoundMusicClockDriver::UpdateCurrentTicksForLoopingOrMonotonicClock(float SmoothedTick,float SmoothedTempoMapTick)
```

[Разбор связанной реализации](symbols-0658.md#sym-657532)

<a id="sym-657559"></a>

## FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 121 · prototype

```
bool FMetasoundMusicClockDriver::AttemptToConnectToAudioComponentsMetasound(UAudioComponent * InAudioComponent,UMetasoundGeneratorHandle::FOnAttached::FDelegate OnGeneratorAttachedCallback,UMetasoundGeneratorHandle::FOnDetached::FDelegate OnGeneratorDetachedCallback)
```

[Разбор связанной реализации](symbols-0658.md#sym-657516)

<a id="sym-657560"></a>

## FMetasoundMusicClockDriver::DetachAllCallbacks

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 125 · prototype

```
void FMetasoundMusicClockDriver::DetachAllCallbacks()
```

[Разбор связанной реализации](symbols-0658.md#sym-657522)

<a id="sym-657561"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPosFromWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 126 · prototype

```
void FMetasoundMusicClockDriver::RefreshCurrentSongPosFromWallClock()
```

[Разбор связанной реализации](symbols-0658.md#sym-657527)

<a id="sym-657562"></a>

## FMetasoundMusicClockDriver::RefreshCurrentSongPosFromHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 127 · prototype

```
void FMetasoundMusicClockDriver::RefreshCurrentSongPosFromHistory()
```

[Разбор связанной реализации](symbols-0658.md#sym-657529)

<a id="sym-657563"></a>

## FMetasoundMusicClockDriver::SetClockHistory

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 129 · prototype

```
void FMetasoundMusicClockDriver::SetClockHistory(const UMidiClockUpdateSubsystem::FClockHistoryPtr &)
```

[Разбор связанной реализации](symbols-0658.md#sym-657530)

Комментарий исходника

```
always go through this to change ClockHistory
```

<a id="sym-657564"></a>

## FMetasoundMusicClockDriver::CalculateSmoothedTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 140 · prototype

```
EHistoryFailureType FMetasoundMusicClockDriver::CalculateSmoothedTick(Metasound::FSampleCount ExpectedRenderPosSampleCount,Metasound::FSampleCount LastRenderPosSampleCount,float & SmoothedTick,float & SmoothedTempoMapTick,float & CurrentSpeed,HarmonixMetasound::Analysis::FMidiClockSongPositionHistory::FReadCursor & ReadCursor,float LookBehindSeconds)
```

[Разбор связанной реализации](symbols-0658.md#sym-657533)

<a id="sym-657565"></a>

## FMetasoundMusicClockDriver::HistoryFailureTypeToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundMusicClockDriver.h, строка 144 · prototype

```
FString FMetasoundMusicClockDriver::HistoryFailureTypeToString(FMetasoundMusicClockDriver::EHistoryFailureType Error)
```

[Разбор связанной реализации](symbols-0658.md#sym-657528)

<a id="sym-657566"></a>

## UMetasoundOfflinePlayerComponent::UMetasoundOfflinePlayerComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 10 · function

```
UMetasoundOfflinePlayerComponent::UMetasoundOfflinePlayerComponent()
```

Выполняет присваивание PrimaryComponentTick.bCanEverTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-657567"></a>

## UMetasoundOfflinePlayerComponent::CreateGeneratorBasedOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 15 · function

```
UMetasoundGeneratorHandle * UMetasoundOfflinePlayerComponent::CreateGeneratorBasedOnAudioComponent(UAudioComponent * AudioComponent,int32 InSampleRate,int32 InBlockSize)
```

AST · строки 15–62

```
17 Если (!AudioComponent || !AudioComponent->GetSound())
19   Возвращает nullptr
22 Записывает в MetasoundSource значение Cast<UMetaSoundSource>(AudioComponent->GetSound())
23 Если (!MetasoundSource)
25   Возвращает nullptr
28 Записывает в SampleRate значение InSampleRate
29 Записывает в BlockSize значение InBlockSize
31 Вызывает MetasoundSource->InitResources()
33 Объявляет — FSoundGeneratorInitParams InitParams;
34 Записывает в InitParams.AudioDeviceID значение -1
35 Записывает в InitParams.AudioMixerNumOutputFrames значение BlockSize
36 Записывает в InitParams.bIsPreviewSound значение false
37 Записывает в InitParams.InstanceID значение uint64(this)
38 Записывает в InitParams.AudioComponentId значение AudioComponent->GetAudioComponentID()
39 Записывает в InitParams.NumChannels значение 1
40 Записывает в InitParams.NumFramesPerCallback значение BlockSize
41 Записывает в InitParams.SampleRate значение SampleRate
43 Объявляет — TArray<FAudioParameter> DefaultParams;
45 Записывает в Generator значение MetasoundSource->CreateSoundGenerator(InitParams, TArray<FAudioParameter>())
46 Если (!Generator)
48   Возвращает nullptr
50 Записывает в GeneratorBlockSize значение Generator->GetDesiredNumSamplesToRenderPerCallback()
52 Записывает в StartSecond значение GetWorld()->GetRealTimeSeconds()
53 Записывает в RenderedSamples значение 0
54 Вызывает ScratchBuffer.SetNum(GeneratorBlockSize)
56 Вызывает Generator->OnBeginGenerate()
58 Объявляет — UMetasoundGeneratorHandle* NewHandle = UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(AudioComponent);
59 Вызывает ensureMsgf(NewHandle, TEXT("Failed to create MetasoundGeneratorHandle for offline metasound rendering."))
61 Возвращает NewHandle
```

<a id="sym-657568"></a>

## UMetasoundOfflinePlayerComponent::CreateSharedGeneratorBasedOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 64 · function

```
TSharedPtr<Metasound::FMetasoundGeneratorHandle> UMetasoundOfflinePlayerComponent::CreateSharedGeneratorBasedOnAudioComponent(UAudioComponent * AudioComponent,int32 InSampleRate,int32 InBlockSize)
```

AST · строки 64–112

```
66 Если (!AudioComponent || !AudioComponent->GetSound())
68   Возвращает nullptr
71 Записывает в MetasoundSource значение Cast<UMetaSoundSource>(AudioComponent->GetSound())
72 Если (!MetasoundSource)
74   Возвращает nullptr
77 Записывает в SampleRate значение InSampleRate
78 Записывает в BlockSize значение InBlockSize
80 Вызывает MetasoundSource->InitResources()
82 Объявляет — FSoundGeneratorInitParams InitParams;
83 Записывает в InitParams.AudioDeviceID значение -1
84 Записывает в InitParams.AudioMixerNumOutputFrames значение BlockSize
85 Записывает в InitParams.bIsPreviewSound значение false
86 Записывает в InitParams.InstanceID значение uint64(this)
87 Записывает в InitParams.AudioComponentId значение AudioComponent->GetAudioComponentID()
88 Записывает в InitParams.NumChannels значение 1
89 Записывает в InitParams.NumFramesPerCallback значение BlockSize
90 Записывает в InitParams.SampleRate значение SampleRate
92 Объявляет — TArray<FAudioParameter> DefaultParams;
95 Записывает в Generator значение MetasoundSource->CreateSoundGenerator(InitParams, TArray<FAudioParameter>())
96 Если (!Generator)
98   Возвращает nullptr
100 Записывает в GeneratorBlockSize значение Generator->GetDesiredNumSamplesToRenderPerCallback()
102 Записывает в StartSecond значение GetWorld()->GetRealTimeSeconds()
103 Записывает в RenderedSamples значение 0
104 Вызывает ScratchBuffer.SetNum(GeneratorBlockSize)
106 Вызывает Generator->OnBeginGenerate()
108 Объявляет — TSharedPtr<Metasound::FMetasoundGeneratorHandle> NewHandle = Metasound::FMetasoundGeneratorHandle::Create(AudioComponent);
109 Вызывает ensureMsgf(NewHandle.IsValid(), TEXT("Failed to create MetasoundGeneratorHandle for offline metasound rendering."))
111 Возвращает NewHandle
```

<a id="sym-657569"></a>

## UMetasoundOfflinePlayerComponent::ReleaseGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 114 · function

```
void UMetasoundOfflinePlayerComponent::ReleaseGenerator()
```

AST · строки 114–122

```
116 Если (MetasoundSource && Generator)
118   Вызывает MetasoundSource->OnEndGenerate(Generator)
120 Записывает в MetasoundSource значение nullptr
121 Записывает в Generator значение nullptr
```

<a id="sym-657570"></a>

## UMetasoundOfflinePlayerComponent::BeginPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 124 · function

```
void UMetasoundOfflinePlayerComponent::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Super::BeginPlay()
```

<a id="sym-657571"></a>

## UMetasoundOfflinePlayerComponent::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 130 · function

```
void UMetasoundOfflinePlayerComponent::BeginDestroy()
```

AST · строки 130–134

```
132 Вызывает Super::BeginDestroy()
133 Вызывает ReleaseGenerator()
```

<a id="sym-657572"></a>

## UMetasoundOfflinePlayerComponent::GetGenerator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 136 · function

```
TSharedPtr<Metasound::FMetasoundGenerator> UMetasoundOfflinePlayerComponent::GetGenerator()
```

AST · строки 136–139

```
138 Возвращает StaticCastSharedPtr<Metasound::FMetasoundGenerator, ISoundGenerator, ESPMode::ThreadSafe>(Generator)
```

<a id="sym-657573"></a>

## UMetasoundOfflinePlayerComponent::TickComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MetasoundOfflinePlayerComponent.cpp, строка 141 · function

```
void UMetasoundOfflinePlayerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 141–163

```
143 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
145 Если (!Generator)
147   Завершает вызов без значения
150 Объявляет — const UWorld* World = GetWorld();
151 Объявляет — const double CurrentTime = World->GetRealTimeSeconds();
153 Объявляет — const double SecondsRendered = (double)RenderedSamples / (double)SampleRate;
154 Объявляет — const double SecondsOfRenderingNeeded = CurrentTime - SecondsRendered - StartSecond;
155 Объявляет — int32 SamplesNeeded = (int32)(SecondsOfRenderingNeeded * (double)SampleRate);
157 Цикл с условием — while (SamplesNeeded >= GeneratorBlockSize)
159   Вызывает Generator->GetNextBuffer(ScratchBuffer.GetData(), ScratchBuffer.Num(), true)
160   Обновляет SamplesNeeded операцией -= с GeneratorBlockSize
161   Обновляет RenderedSamples операцией += с GeneratorBlockSize
```

<a id="sym-657574"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 15 · function

```
DEFINE_LOG_CATEGORY(LogMusicClock)
```

Границы Ctags · строки 15–23

```
19 Вызывает MakeDefaultSongMap()
20 Записывает в PrimaryComponentTick.bCanEverTick значение false
21 Записывает в bAutoActivate значение false
22 Записывает в MusicTimerManager значение CreateDefaultSubobject<UMusicTimerManager>(TEXT("MusicTimerManager_MusicClockComponent"))
```

<a id="sym-657575"></a>

## UMusicClockComponent::CreateMusicClockShared

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 25 · function

```
TNotNull<UMusicClockComponent * > UMusicClockComponent::CreateMusicClockShared(UObject * WorldContextObject,bool bPersistAcrossLevelTransition)
```

AST · строки 25–58

```
32 Объявляет — AActor* OwningActor = nullptr;
33 Объявляет — UWorld* World = nullptr;
34 Если (!bPersistAcrossLevelTransition && WorldContextObject)
36   Записывает в OwningActor значение Cast<AActor>(WorldContextObject)
37   Если (!OwningActor)
39     Записывает в OwningActor значение WorldContextObject->GetTypedOuter<AActor>()
42   Записывает в World значение WorldContextObject->GetWorld()
45 Объявляет — UObject* OuterToUse = OwningActor ? OwningActor : GetTransientPackageAsObject();
46 Объявляет — TNotNull<UMusicClockComponent*> NewClock = NewObject<UMusicClockComponent>(OuterToUse);
48 Если (NewClock->GetOwner())
50   Вызывает NewClock->RegisterComponent()
52 Иначе
52   Если (World)
54     Вызывает NewClock->RegisterComponentWithWorld(World)
57 Возвращает NewClock
```

<a id="sym-657576"></a>

## UMusicClockComponent::CreateMetasoundDrivenMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 60 · function

```
UMusicClockComponent * UMusicClockComponent::CreateMetasoundDrivenMusicClock(UObject * WorldContextObject,UAudioComponent * InAudioComponent,FName MetasoundOutputPinName,bool Start,bool bPersistAcrossLevelTransition)
```

AST · строки 60–71

```
62 Объявляет — TNotNull<UMusicClockComponent*> NewClock = CreateMusicClockShared(WorldContextObject, bPersistAcrossLevelTransition);
63 Записывает в NewClock->DriveMethod значение EMusicClockDriveMethod::MetaSound
64 Записывает в NewClock->MetasoundOutputName значение MetasoundOutputPinName
65 Вызывает NewClock->ConnectToMetasoundOnAudioComponent(InAudioComponent)
66 Если (Start)
68   Вызывает NewClock->Start()
70 Возвращает NewClock
```

<a id="sym-657577"></a>

## UMusicClockComponent::CreateWallClockDrivenMusicClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 73 · function

```
UMusicClockComponent * UMusicClockComponent::CreateWallClockDrivenMusicClock(UObject * WorldContextObject,UMidiFile * InTempoMap,bool Start,bool bPersistAcrossLevelTransition)
```

AST · строки 73–82

```
75 Объявляет — TNotNull<UMusicClockComponent*> NewClock = CreateMusicClockShared(WorldContextObject, bPersistAcrossLevelTransition);
76 Вызывает NewClock->ConnectToWallClockForMidi(InTempoMap)
77 Если (Start)
79   Вызывает NewClock->Start()
81 Возвращает NewClock
```

<a id="sym-657578"></a>

## UMusicClockComponent::CreateMusicClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 84 · function

```
UMusicClockComponent * UMusicClockComponent::CreateMusicClockWithSettings(UObject * WorldContextObject,TInstancedStruct<FMusicClockSettingsBase> MusicClockSettings,bool Start,bool bPersistAcrossLevelTransition)
```

AST · строки 84–115

```
86 Объявляет — TNotNull<UMusicClockComponent*> NewClock = CreateMusicClockShared(WorldContextObject, bPersistAcrossLevelTransition);
88 Если (const FMetasoundMusicClockSettings* MetasoundClockSettings = MusicClockSettings.GetPtr<FMetasoundMusicClockSettings>())
90   Записывает в NewClock->DriveMethod значение EMusicClockDriveMethod::MetaSound
91   Записывает в NewClock->DefaultTempo значение MetasoundClockSettings->DefaultTempo
92   Записывает в NewClock->DefaultTimeSignatureNum значение MetasoundClockSettings->DefaultTimeSigNumerator
93   Записывает в NewClock->DefaultTimeSignatureDenom значение MetasoundClockSettings->DefaultTimeSigDenominator
94   Записывает в NewClock->MetasoundOutputName значение MetasoundClockSettings->MetasoundOutputName
95   Вызывает NewClock->ConnectToMetasoundOnAudioComponent(MetasoundClockSettings->AudioComponent)
97 Иначе
97   Если (const FWallClockMusicClockSettings* WallClockSettings = MusicClockSettings.GetPtr<FWallClockMusicClockSettings>())
99     Записывает в NewClock->DriveMethod значение EMusicClockDriveMethod::WallClock
100     Записывает в NewClock->DefaultTempo значение WallClockSettings->DefaultTempo
101     Записывает в NewClock->DefaultTimeSignatureNum значение WallClockSettings->DefaultTimeSigNumerator
102     Записывает в NewClock->DefaultTimeSignatureDenom значение WallClockSettings->DefaultTimeSigDenominator
103     Вызывает NewClock->ConnectToWallClockForMidi(WallClockSettings->TempoMap)
105   Иначе
107     Вызывает NewClock->ConnectToCustomClockWithSettings(MusicClockSettings)
110 Если (Start)
112   Вызывает NewClock->Start()
114 Возвращает NewClock
```

<a id="sym-657579"></a>

## UMusicClockComponent::ConnectToMetasoundOnAudioComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 118 · function

```
bool UMusicClockComponent::ConnectToMetasoundOnAudioComponent(UAudioComponent * InAudioComponent)
```

AST · строки 118–123

```
120 Записывает в DriveMethod значение EMusicClockDriveMethod::MetaSound
121 Записывает в MetasoundsAudioComponent значение InAudioComponent
122 Возвращает ConnectToMetasound()
```

<a id="sym-657580"></a>

## UMusicClockComponent::ConnectToWallClockForMidi

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 125 · function

```
void UMusicClockComponent::ConnectToWallClockForMidi(UMidiFile * InTempoMap)
```

AST · строки 125–130

```
127 Записывает в DriveMethod значение EMusicClockDriveMethod::WallClock
128 Записывает в TempoMap значение InTempoMap
129 Вызывает ConnectToWallClock()
```

<a id="sym-657581"></a>

## UMusicClockComponent::ConnectToCustomClockWithSettings

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 132 · function

```
void UMusicClockComponent::ConnectToCustomClockWithSettings(TInstancedStruct<FMusicClockSettingsBase> InMusicClockSettings)
```

AST · строки 132–137

```
134 Записывает в DriveMethod значение EMusicClockDriveMethod::Custom
135 Записывает в MusicClockSettings значение InMusicClockSettings
136 Вызывает ConnectToCustomClock()
```

<a id="sym-657582"></a>

## UMusicClockComponent::SetDefaultTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 139 · function

```
void UMusicClockComponent::SetDefaultTempo(float TempoBpm)
```

AST · строки 139–144

```
142 Вызывает ensure(GetState() == EMusicClockState::Stopped)
143 Записывает в DefaultTempo значение TempoBpm
```

<a id="sym-657583"></a>

## UMusicClockComponent::SetDefaultTimeSignatureNum

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 146 · function

```
void UMusicClockComponent::SetDefaultTimeSignatureNum(int Num)
```

AST · строки 146–150

```
148 Вызывает ensure(GetState() == EMusicClockState::Stopped)
149 Записывает в DefaultTimeSignatureNum значение Num
```

<a id="sym-657584"></a>

## UMusicClockComponent::SetDefaultTimeSignatureDenom

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 152 · function

```
void UMusicClockComponent::SetDefaultTimeSignatureDenom(int Denom)
```

AST · строки 152–156

```
154 Вызывает ensure(GetState() == EMusicClockState::Stopped)
155 Записывает в DefaultTimeSignatureDenom значение Denom
```

<a id="sym-657585"></a>

## UMusicClockComponent::UpdateClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 158 · function

```
void UMusicClockComponent::UpdateClock()
```

AST · строки 158–170

```
160 Если (ClockDriver)
162   Вызывает ClockDriver->UpdateClockForGameFrame()
163   Вызывает MusicTimerManager->UpdateForGameFrame(ClockDriver->CurrentSongPos)
165   Вызывает BroadcastSongPosChanges(TimebaseForBarAndBeatEvents)
166   Вызывает BroadcastSeekLoopDetections(ECalibratedMusicTimebase::AudioRenderTime)
167   Вызывает BroadcastSeekLoopDetections(ECalibratedMusicTimebase::ExperiencedTime)
168   Вызывает BroadcastSeekLoopDetections(ECalibratedMusicTimebase::VideoRenderTime)
```

<a id="sym-657586"></a>

## UMusicClockComponent::CreateClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 172 · function

```
void UMusicClockComponent::CreateClockDriver()
```

AST · строки 172–192

```
174 Если (DriveMethod == EMusicClockDriveMethod::WallClock)
176   Вызывает ConnectToWallClock()
178 Иначе
178   Если (DriveMethod == EMusicClockDriveMethod::MetaSound)
180     Вызывает ConnectToMetasound()
182   Иначе
182     Если (DriveMethod == EMusicClockDriveMethod::Custom)
184       Вызывает ConnectToCustomClock()
187 Если (!ClockDriver)
189   Вызывает UE_LOGF(LogMusicClock, Error, "Failed to create clock driver as configured for component '%ls', falling back to wall clock", *GetNameSafe(this))
190   Вызывает ConnectToWallClock()
```

<a id="sym-657587"></a>

## UMusicClockComponent::ConnectToMetasound

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 194 · function

```
bool UMusicClockComponent::ConnectToMetasound()
```

AST · строки 194–221

```
196 Вызывает check(DriveMethod == EMusicClockDriveMethod::MetaSound)
197 Если (!::IsValid(MetasoundsAudioComponent))
199   Возвращает false
201 Вызывает DisconnectFromClockDriver()
202 Объявляет — FMetasoundMusicClockSettings MetasoundClockSettings;
203 Записывает в MetasoundClockSettings.AudioComponent значение MetasoundsAudioComponent
204 Записывает в MetasoundClockSettings.MetasoundOutputName значение MetasoundOutputName
205 Записывает в MetasoundClockSettings.DefaultTempo значение DefaultTempo
206 Записывает в MetasoundClockSettings.DefaultTimeSigNumerator значение DefaultTimeSignatureNum
207 Записывает в MetasoundClockSettings.DefaultTimeSigDenominator значение DefaultTimeSignatureDenom
208 Объявляет — TSharedPtr<FMetasoundMusicClockDriver> MetasoundClockDriver = MakeShared<FMetasoundMusicClockDriver>(this, MetasoundClockSettings);
209 Объявляет — bool Connected = MetasoundClockDriver->ConnectToAudioComponentsMetasound( MetasoundsAudioComponent, MetasoundOutputName, UMetasoundGeneratorHandle::FOnAttached::FDelegate::CreateLambda([this](){ MusicClockConnectedEvent.Broadcast(); }), UMetasoundGeneratorHandle::FOnDetached::FDelegate::CreateLambda([this](){ MusicClockDisconnectedEvent.Broadcast(); }));
214 Записывает в MetasoundClockDriver->RunPastMusicEnd значение RunPastMusicEnd
215 Записывает в ClockDriver значение MoveTemp(MetasoundClockDriver)
216 Если (IsActive())
218   Вызывает ClockDriver->Start()
220 Возвращает Connected
```

<a id="sym-657588"></a>

## UMusicClockComponent::ConnectToMetasound::__anona76c9ff80102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 212 · function

```
UMusicClockComponent::ConnectToMetasound::__anona76c9ff80102()
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [this]
212 Вызывает MusicClockConnectedEvent.Broadcast()
```

<a id="sym-657589"></a>

## UMusicClockComponent::ConnectToMetasound::__anona76c9ff80202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 213 · function

```
UMusicClockComponent::ConnectToMetasound::__anona76c9ff80202()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Вызывает MusicClockDisconnectedEvent.Broadcast()
```

<a id="sym-657590"></a>

## UMusicClockComponent::ConnectToWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 223 · function

```
void UMusicClockComponent::ConnectToWallClock()
```

AST · строки 223–238

```
227 Вызывает DisconnectFromClockDriver()
228 Объявляет — FWallClockMusicClockSettings WallClockSettings;
229 Записывает в WallClockSettings.TempoMap значение TempoMap
230 Записывает в WallClockSettings.DefaultTempo значение DefaultTempo
231 Записывает в WallClockSettings.DefaultTimeSigNumerator значение DefaultTimeSignatureNum
232 Записывает в WallClockSettings.DefaultTimeSigDenominator значение DefaultTimeSignatureDenom
233 Записывает в ClockDriver значение MakeShared<FWallClockMusicClockDriver>(this, WallClockSettings)
234 Если (IsActive())
236   Вызывает ClockDriver->Start()
```

<a id="sym-657591"></a>

## UMusicClockComponent::ConnectToCustomClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 240 · function

```
void UMusicClockComponent::ConnectToCustomClock()
```

AST · строки 240–262

```
242 Вызывает check(DriveMethod == EMusicClockDriveMethod::Custom)
243 Вызывает DisconnectFromClockDriver()
244 Объявляет — const FMusicClockSettingsBase* Settings = MusicClockSettings.GetPtr<FMusicClockSettingsBase>();
245 Если (!Settings)
247   Вызывает UE_LOGF(LogMusicClock, Error, "Invalid settings for custom clock driver on component '%ls'", *GetNameSafe(this))
248   Завершает вызов без значения
251 Записывает в ClockDriver значение Settings->MakeInstance(this)
252 Если (!ClockDriver)
254   Вызывает UE_LOGF(LogMusicClock, Error, "Failed to create custom clock driver on component '%ls'", *GetNameSafe(this))
255   Завершает вызов без значения
258 Если (IsActive())
260   Вызывает ClockDriver->Start()
```

<a id="sym-657592"></a>

## UMusicClockComponent::DisconnectFromClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 264 · function

```
void UMusicClockComponent::DisconnectFromClockDriver()
```

AST · строки 264–271

```
266 Если (ClockDriver)
268   Вызывает ClockDriver->Disconnect()
269   Записывает в ClockDriver значение nullptr
```

<a id="sym-657593"></a>

## UMusicClockComponent::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 273 · function

```
FMidiSongPos UMusicClockComponent::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase) const
```

AST · строки 273–287

```
275 Объявляет — FMidiSongPos Result;
276 Если (ClockDriver)
278   Если (ClockDriver->CalculateSongPosWithOffset(MsOffset, Timebase, Result))
280     Возвращает Result
285 Вызывает Result.SetByTime((GetCurrentSongPosInternal(Timebase).SecondsIncludingCountIn * 1000.0f) + MsOffset, DefaultMaps)
286 Возвращает Result
```

<a id="sym-657594"></a>

## UMusicClockComponent::GetRawUnsmoothedAudioRenderPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 289 · function

```
const FMidiSongPos & UMusicClockComponent::GetRawUnsmoothedAudioRenderPos() const
```

Границы Ctags · строки 289–293

```
291 Объявляет — static const FMidiSongPos PosZero;
292 Возвращает ClockDriver ? ClockDriver->GetCurrentRawAudioRenderSongPos() : PosZero
```

<a id="sym-657595"></a>

## UMusicClockComponent::Activate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 295 · function

```
void UMusicClockComponent::Activate(bool bReset)
```

AST · строки 295–341

```
298 Объявляет — bool bShouldActivate = bReset || ShouldActivate();
299 Вызывает Super::Activate(bReset)
301 Если (!bShouldActivate)
303   Завершает вызов без значения
306 Если (bReset && GetState() != EMusicClockState::Stopped)
308   Если (ClockDriver)
310     Вызывает ClockDriver->Stop()
311     Вызывает DisconnectFromClockDriver()
313   Вызывает PlayStateEvent.Broadcast(EMusicClockState::Stopped)
316 Если (GetState() == EMusicClockState::Running)
318   Завершает вызов без значения
321 Вызывает MakeDefaultSongMap()
323 Если (!MetasoundsAudioComponent && GetOwner())
325   Записывает в MetasoundsAudioComponent значение GetOwner()->FindComponentByClass<UAudioComponent>()
328 Если (!ClockDriver)
330   Вызывает CreateClockDriver()
333 Если (ensure(ClockDriver))
335   Вызывает ClockDriver->Start()
336   Записывает в LastBroadcastBeat значение -1
337   Записывает в LastBroadcastBar значение -1
338   Вызывает UMidiClockUpdateSubsystem::TrackMusicClockComponent(this)
339   Вызывает PlayStateEvent.Broadcast(EMusicClockState::Running)
```

<a id="sym-657596"></a>

## UMusicClockComponent::Deactivate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 343 · function

```
void UMusicClockComponent::Deactivate()
```

AST · строки 343–367

```
345 Объявляет — bool bShouldDeactivate = IsActive();
346 Вызывает Super::Deactivate()
348 Если (!bShouldDeactivate)
350   Завершает вызов без значения
353 Если (GetState() == EMusicClockState::Stopped)
355   Завершает вызов без значения
358 Если (ClockDriver)
360   Вызывает ClockDriver->Stop()
362 Записывает в LastBroadcastBeat значение -1
363 Записывает в LastBroadcastBar значение -1
364 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicClockComponent(this)
365 Вызывает DisconnectFromClockDriver()
366 Вызывает PlayStateEvent.Broadcast(EMusicClockState::Stopped)
```

<a id="sym-657597"></a>

## UMusicClockComponent::BeginPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 369 · function

```
void UMusicClockComponent::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает Super::BeginPlay()
```

<a id="sym-657598"></a>

## UMusicClockComponent::EndPlay

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 374 · function

```
void UMusicClockComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 374–379

```
376 Вызывает Super::EndPlay(EndPlayReason)
377 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicClockComponent(this)
378 Вызывает DisconnectFromClockDriver()
```

<a id="sym-657599"></a>

## UMusicClockComponent::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 381 · function

```
void UMusicClockComponent::BeginDestroy()
```

AST · строки 381–386

```
383 Вызывает Super::BeginDestroy()
384 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicClockComponent(this)
385 Вызывает DisconnectFromClockDriver()
```

<a id="sym-657600"></a>

## UMusicClockComponent::SetTempoMapForWallClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 388 · function

```
void UMusicClockComponent::SetTempoMapForWallClock(UMidiFile * InTempoMap)
```

AST · строки 388–396

```
390 Вызывает ensure(GetState() == EMusicClockState::Stopped)
391 Записывает в TempoMap значение InTempoMap
392 Если (ClockDriver)
394   Вызывает UE_LOGF(LogMusicClock, Log, "Tempo Maps have changed! Clock requires restart")
```

<a id="sym-657601"></a>

## UMusicClockComponent::SetRunPastMusicEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 398 · function

```
void UMusicClockComponent::SetRunPastMusicEnd(bool bRunPastMusicEnd)
```

AST · строки 398–405

```
400 Записывает в RunPastMusicEnd значение bRunPastMusicEnd
401 Если (TSharedPtr<FMetasoundMusicClockDriver> MetasoundClockDriver = StaticCastSharedPtr<FMetasoundMusicClockDriver>(ClockDriver))
403   Записывает в MetasoundClockDriver->RunPastMusicEnd значение bRunPastMusicEnd
```

<a id="sym-657602"></a>

## UMusicClockComponent::GetRunPastMusicEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 407 · function

```
bool UMusicClockComponent::GetRunPastMusicEnd() const
```

AST · строки 407–414

```
409 Если (TSharedPtr<FMetasoundMusicClockDriver> MetasoundClockDriver = StaticCastSharedPtr<FMetasoundMusicClockDriver>(ClockDriver))
411   Возвращает MetasoundClockDriver->RunPastMusicEnd
413 Возвращает RunPastMusicEnd
```

<a id="sym-657603"></a>

## UMusicClockComponent::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 416 · function

```
float UMusicClockComponent::GetCurrentTempo() const
```

AST · строки 416–423

```
418 Если (ClockDriver)
420   Возвращает ClockDriver->Tempo
422 Возвращает 0.0f
```

<a id="sym-657604"></a>

## UMusicClockComponent::GetCurrentBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 425 · function

```
float UMusicClockComponent::GetCurrentBeatsPerMinute() const
```

AST · строки 425–432

```
427 Если (ClockDriver)
429   Возвращает ClockDriver->GetBeatsPerMinute()
431 Возвращает 0.0f
```

<a id="sym-657605"></a>

## UMusicClockComponent::GetCurrentTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 434 · function

```
void UMusicClockComponent::GetCurrentTimeSignature(int & OutNumerator,int & OutDenominator) const
```

AST · строки 434–443

```
436 Записывает в OutNumerator значение 0
437 Записывает в OutDenominator значение 0
438 Если (ClockDriver)
440   Записывает в OutNumerator значение ClockDriver->TimeSignatureNum
441   Записывает в OutDenominator значение ClockDriver->TimeSignatureDenom
```

<a id="sym-657606"></a>

## UMusicClockComponent::GetCurrentTimeSignatureStruct

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 445 · function

```
FTimeSignature UMusicClockComponent::GetCurrentTimeSignatureStruct() const
```

AST · строки 445–448

```
447 Возвращает ClockDriver ? FTimeSignature(ClockDriver->TimeSignatureNum, ClockDriver->TimeSignatureDenom) : FTimeSignature(0, 0)
```

<a id="sym-657607"></a>

## UMusicClockComponent::GetCurrentBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 450 · function

```
float UMusicClockComponent::GetCurrentBarsPerSecond() const
```

AST · строки 450–457

```
452 Если (ClockDriver)
454   Возвращает ClockDriver->CurrentBarsPerSecond
456 Возвращает 0
```

<a id="sym-657608"></a>

## UMusicClockComponent::GetCurrentSecondsPerBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 459 · function

```
float UMusicClockComponent::GetCurrentSecondsPerBar() const
```

AST · строки 459–466

```
461 Если (ClockDriver)
463   Возвращает (ClockDriver->CurrentBarsPerSecond != 0) ? (1.0f / ClockDriver->CurrentBarsPerSecond) : 0
465 Возвращает 0
```

<a id="sym-657609"></a>

## UMusicClockComponent::GetCurrentBeatsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 468 · function

```
float UMusicClockComponent::GetCurrentBeatsPerSecond() const
```

AST · строки 468–475

```
470 Если (ClockDriver)
472   Возвращает ClockDriver->CurrentBeatsPerSecond
474 Возвращает 0
```

<a id="sym-657610"></a>

## UMusicClockComponent::GetCurrentSecondsPerBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 477 · function

```
float UMusicClockComponent::GetCurrentSecondsPerBeat() const
```

AST · строки 477–484

```
479 Если (ClockDriver)
481   Возвращает (ClockDriver->CurrentBeatsPerSecond != 0) ? (1.0f / ClockDriver->CurrentBeatsPerSecond) : 0
483 Возвращает 0
```

<a id="sym-657611"></a>

## UMusicClockComponent::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 486 · function

```
float UMusicClockComponent::GetCurrentClockAdvanceRate() const
```

AST · строки 486–493

```
488 Если (ClockDriver)
490   Возвращает ClockDriver->CurrentClockAdvanceRate
492 Возвращает 0.0f
```

<a id="sym-657612"></a>

## UMusicClockComponent::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 495 · function

```
void UMusicClockComponent::Start()
```

Передаёт управление Activate с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 495–498

```
497 Вызывает Activate(false)
```

<a id="sym-657613"></a>

## UMusicClockComponent::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 500 · function

```
void UMusicClockComponent::Pause()
```

AST · строки 500–508

```
502 Если (GetState() != EMusicClockState::Running)
504   Завершает вызов без значения
506 Вызывает ClockDriver->Pause()
507 Вызывает PlayStateEvent.Broadcast(EMusicClockState::Paused)
```

<a id="sym-657614"></a>

## UMusicClockComponent::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 510 · function

```
void UMusicClockComponent::Continue()
```

AST · строки 510–518

```
512 Если (GetState() != EMusicClockState::Paused)
514   Завершает вызов без значения
516 Вызывает ClockDriver->Continue()
517 Вызывает PlayStateEvent.Broadcast(EMusicClockState::Running)
```

<a id="sym-657615"></a>

## UMusicClockComponent::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 520 · function

```
void UMusicClockComponent::Stop()
```

Передаёт управление Deactivate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает Deactivate()
```

<a id="sym-657616"></a>

## UMusicClockComponent::GetState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 525 · function

```
EMusicClockState UMusicClockComponent::GetState() const
```

AST · строки 525–533

```
527 Если (!ClockDriver)
529   Возвращает EMusicClockState::Stopped
532 Возвращает ClockDriver->GetState()
```

<a id="sym-657617"></a>

## UMusicClockComponent::GetSecondsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 536 · function

```
float UMusicClockComponent::GetSecondsIncludingCountIn(ECalibratedMusicTimebase Timebase) const
```

AST · строки 536–539

```
538 Возвращает GetSongPos(Timebase).SecondsIncludingCountIn
```

<a id="sym-657618"></a>

## UMusicClockComponent::GetSecondsFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 541 · function

```
float UMusicClockComponent::GetSecondsFromBarOne(ECalibratedMusicTimebase Timebase) const
```

AST · строки 541–544

```
543 Возвращает GetSongPos(Timebase).SecondsFromBarOne
```

<a id="sym-657619"></a>

## UMusicClockComponent::GetBarsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 546 · function

```
float UMusicClockComponent::GetBarsIncludingCountIn(ECalibratedMusicTimebase Timebase) const
```

AST · строки 546–549

```
548 Возвращает GetSongPos(Timebase).BarsIncludingCountIn
```

<a id="sym-657620"></a>

## UMusicClockComponent::GetBeatsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 551 · function

```
float UMusicClockComponent::GetBeatsIncludingCountIn(ECalibratedMusicTimebase Timebase) const
```

AST · строки 551–554

```
553 Возвращает GetSongPos(Timebase).BeatsIncludingCountIn
```

<a id="sym-657621"></a>

## UMusicClockComponent::GetTicksFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 556 · function

```
float UMusicClockComponent::GetTicksFromBarOne(ECalibratedMusicTimebase Timebase) const
```

AST · строки 556–560

```
558 Объявляет — const float Seconds = GetSecondsFromBarOne(Timebase);
559 Возвращает GetSongMaps().MsToTick(Seconds * 1000.0f)
```

<a id="sym-657622"></a>

## UMusicClockComponent::GetTicksIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 562 · function

```
float UMusicClockComponent::GetTicksIncludingCountIn(ECalibratedMusicTimebase Timebase) const
```

AST · строки 562–566

```
564 Объявляет — const float Seconds = GetSecondsIncludingCountIn(Timebase);
565 Возвращает GetSongMaps().MsToTick(Seconds * 1000.0f)
```

<a id="sym-657623"></a>

## UMusicClockComponent::GetCurrentTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 568 · function

```
FMusicTimestamp UMusicClockComponent::GetCurrentTimestamp(ECalibratedMusicTimebase Timebase) const
```

AST · строки 568–571

```
570 Возвращает GetSongPos(Timebase).Timestamp
```

<a id="sym-657624"></a>

## UMusicClockComponent::GetCurrentSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 573 · function

```
FString UMusicClockComponent::GetCurrentSectionName(ECalibratedMusicTimebase Timebase) const
```

AST · строки 573–577

```
575 Объявляет — const FMidiSongPos& SongPos = GetSongPos(Timebase);
576 Возвращает SongPos.CurrentSongSection.Name
```

<a id="sym-657625"></a>

## UMusicClockComponent::GetCurrentSectionIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 579 · function

```
int32 UMusicClockComponent::GetCurrentSectionIndex(ECalibratedMusicTimebase Timebase) const
```

AST · строки 579–583

```
581 Объявляет — const FMidiSongPos& SongPos = GetSongPos(Timebase);
582 Возвращает GetSongMaps().GetSectionIndexAtTick(SongPos.CurrentSongSection.StartTick)
```

<a id="sym-657626"></a>

## UMusicClockComponent::GetCurrentSectionStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 585 · function

```
float UMusicClockComponent::GetCurrentSectionStartMs(ECalibratedMusicTimebase Timebase) const
```

AST · строки 585–589

```
587 Объявляет — const FMidiSongPos& SongPos = GetSongPos(Timebase);
588 Возвращает GetSongMaps().TickToMs(SongPos.CurrentSongSection.StartTick)
```

<a id="sym-657627"></a>

## UMusicClockComponent::GetCurrentSectionLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 591 · function

```
float UMusicClockComponent::GetCurrentSectionLengthMs(ECalibratedMusicTimebase Timebase) const
```

AST · строки 591–595

```
593 Объявляет — const FMidiSongPos& SongPos = GetSongPos(Timebase);
594 Возвращает GetSongMaps().TickToMs(SongPos.CurrentSongSection.LengthTicks)
```

<a id="sym-657628"></a>

## UMusicClockComponent::GetDistanceFromCurrentBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 597 · function

```
float UMusicClockComponent::GetDistanceFromCurrentBeat(ECalibratedMusicTimebase Timebase) const
```

AST · строки 597–600

```
599 Возвращает FMath::Fractional(GetSongPos(Timebase).BeatsIncludingCountIn)
```

<a id="sym-657629"></a>

## UMusicClockComponent::GetDistanceToNextBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 602 · function

```
float UMusicClockComponent::GetDistanceToNextBeat(ECalibratedMusicTimebase Timebase) const
```

AST · строки 602–605

```
604 Возвращает 1 - GetDistanceFromCurrentBeat(Timebase)
```

<a id="sym-657630"></a>

## UMusicClockComponent::GetDistanceToClosestBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 607 · function

```
float UMusicClockComponent::GetDistanceToClosestBeat(ECalibratedMusicTimebase Timebase) const
```

AST · строки 607–610

```
609 Возвращает FMath::Min(GetDistanceFromCurrentBeat(Timebase), GetDistanceToNextBeat(Timebase))
```

<a id="sym-657631"></a>

## UMusicClockComponent::GetDistanceFromCurrentBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 612 · function

```
float UMusicClockComponent::GetDistanceFromCurrentBar(ECalibratedMusicTimebase Timebase) const
```

AST · строки 612–615

```
614 Возвращает FMath::Fractional(GetSongPos(Timebase).BarsIncludingCountIn)
```

<a id="sym-657632"></a>

## UMusicClockComponent::GetDistanceToNextBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 617 · function

```
float UMusicClockComponent::GetDistanceToNextBar(ECalibratedMusicTimebase Timebase) const
```

AST · строки 617–620

```
619 Возвращает 1 - GetDistanceFromCurrentBar(Timebase)
```

<a id="sym-657633"></a>

## UMusicClockComponent::GetDistanceToClosestBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 622 · function

```
float UMusicClockComponent::GetDistanceToClosestBar(ECalibratedMusicTimebase Timebase) const
```

AST · строки 622–625

```
624 Возвращает FMath::Min(GetDistanceFromCurrentBar(Timebase), GetDistanceToNextBar(Timebase))
```

<a id="sym-657634"></a>

## UMusicClockComponent::GetDeltaBar

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 627 · function

```
float UMusicClockComponent::GetDeltaBar(ECalibratedMusicTimebase Timebase) const
```

AST · строки 627–630

```
629 Возвращает ClockDriver ? ClockDriver->GetDeltaBarF(Timebase) : 0.0f
```

<a id="sym-657635"></a>

## UMusicClockComponent::GetDeltaBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 632 · function

```
float UMusicClockComponent::GetDeltaBeat(ECalibratedMusicTimebase Timebase) const
```

AST · строки 632–635

```
634 Возвращает ClockDriver ? ClockDriver->GetDeltaBeatF(Timebase) : 0.0f
```

<a id="sym-657636"></a>

## UMusicClockComponent::GetSongSections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 637 · function

```
const TArray<FSongSection> & UMusicClockComponent::GetSongSections() const
```

Границы Ctags · строки 637–640

```
639 Возвращает GetSongMaps().GetSections()
```

<a id="sym-657637"></a>

## UMusicClockComponent::GetCountInSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 642 · function

```
float UMusicClockComponent::GetCountInSeconds() const
```

AST · строки 642–645

```
644 Возвращает GetSongMaps().GetCountInSeconds()
```

<a id="sym-657638"></a>

## UMusicClockComponent::TickToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 647 · function

```
float UMusicClockComponent::TickToMs(float Tick) const
```

AST · строки 647–650

```
649 Возвращает GetSongMaps().TickToMs(Tick)
```

<a id="sym-657639"></a>

## UMusicClockComponent::BeatToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 652 · function

```
float UMusicClockComponent::BeatToMs(float Beat) const
```

AST · строки 652–655

```
654 Возвращает GetSongMaps().GetMsAtBeat(Beat)
```

<a id="sym-657640"></a>

## UMusicClockComponent::MsToBeat

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 657 · function

```
float UMusicClockComponent::MsToBeat(float Ms) const
```

AST · строки 657–661

```
660 Возвращает GetSongMaps().GetFractionalBeatAtMs(Ms) - 1.0f
```

<a id="sym-657641"></a>

## UMusicClockComponent::GetMsPerBeatAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 663 · function

```
float UMusicClockComponent::GetMsPerBeatAtMs(float Ms) const
```

AST · строки 663–666

```
665 Возвращает GetSongMaps().GetMsPerBeatAtMs(Ms)
```

<a id="sym-657642"></a>

## UMusicClockComponent::GetNumBeatsInBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 668 · function

```
float UMusicClockComponent::GetNumBeatsInBarAtMs(float Ms) const
```

AST · строки 668–671

```
670 Возвращает GetSongMaps().GetNumBeatsInPulseBarAtMs(Ms)
```

<a id="sym-657643"></a>

## UMusicClockComponent::GetBeatInBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 673 · function

```
float UMusicClockComponent::GetBeatInBarAtMs(float Ms) const
```

AST · строки 673–676

```
675 Возвращает GetSongMaps().GetBeatInPulseBarAtMs(Ms)
```

<a id="sym-657644"></a>

## UMusicClockComponent::BarToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 678 · function

```
float UMusicClockComponent::BarToMs(float Bar) const
```

AST · строки 678–686

```
680 Если (const FTimeSignature* TimeSigAtBar = GetSongMaps().GetTimeSignatureAtBar(static_cast<int32>(Bar)))
682   Возвращает BeatToMs(static_cast<float>(TimeSigAtBar->Numerator) * Bar)
685 Возвращает 0.0f
```

<a id="sym-657645"></a>

## UMusicClockComponent::GetMsPerBarAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 688 · function

```
float UMusicClockComponent::GetMsPerBarAtMs(float Ms) const
```

AST · строки 688–691

```
690 Возвращает GetSongMaps().GetMsPerBarAtMs(Ms)
```

<a id="sym-657646"></a>

## UMusicClockComponent::GetSectionNameAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 693 · function

```
FString UMusicClockComponent::GetSectionNameAtMs(float Ms) const
```

AST · строки 693–696

```
695 Возвращает GetSongMaps().GetSectionNameAtMs(Ms)
```

<a id="sym-657647"></a>

## UMusicClockComponent::GetSectionLengthMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 698 · function

```
float UMusicClockComponent::GetSectionLengthMsAtMs(float Ms) const
```

AST · строки 698–701

```
700 Возвращает GetSongMaps().GetSectionLengthMsAtMs(Ms)
```

<a id="sym-657648"></a>

## UMusicClockComponent::GetSectionStartMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 703 · function

```
float UMusicClockComponent::GetSectionStartMsAtMs(float Ms) const
```

AST · строки 703–706

```
705 Возвращает GetSongMaps().GetSectionStartMsAtMs(Ms)
```

<a id="sym-657649"></a>

## UMusicClockComponent::GetSectionEndMsAtMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 708 · function

```
float UMusicClockComponent::GetSectionEndMsAtMs(float Ms) const
```

AST · строки 708–711

```
710 Возвращает GetSongMaps().GetSectionEndMsAtMs(Ms)
```

<a id="sym-657650"></a>

## UMusicClockComponent::GetNumSections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 713 · function

```
int32 UMusicClockComponent::GetNumSections() const
```

AST · строки 713–716

```
715 Возвращает GetSongMaps().GetNumSections()
```

<a id="sym-657651"></a>

## UMusicClockComponent::GetSongLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 718 · function

```
float UMusicClockComponent::GetSongLengthMs() const
```

AST · строки 718–721

```
720 Возвращает GetSongMaps().GetSongLengthMs()
```

<a id="sym-657652"></a>

## UMusicClockComponent::GetSongLengthBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 723 · function

```
float UMusicClockComponent::GetSongLengthBeats() const
```

AST · строки 723–726

```
725 Возвращает GetSongMaps().GetSongLengthBeats()
```

<a id="sym-657653"></a>

## UMusicClockComponent::GetSongLengthBars

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 728 · function

```
float UMusicClockComponent::GetSongLengthBars() const
```

AST · строки 728–731

```
730 Возвращает GetSongMaps().GetSongLengthFractionalBars()
```

<a id="sym-657654"></a>

## UMusicClockComponent::GetSongRemainingMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 733 · function

```
float UMusicClockComponent::GetSongRemainingMs(ECalibratedMusicTimebase Timebase) const
```

AST · строки 733–737

```
735 Объявляет — const float SongLengthMs = GetSongMaps().GetSongLengthMs();
736 Возвращает SongLengthMs <= 0.f ? 0.f : SongLengthMs - (GetSongPos(Timebase).SecondsIncludingCountIn * 1000.0f)
```

<a id="sym-657655"></a>

## UMusicClockComponent::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 739 · function

```
bool UMusicClockComponent::SeekedThisFrame(ECalibratedMusicTimebase Timebase) const
```

AST · строки 739–746

```
741 Если (ClockDriver)
743   Возвращает ClockDriver->SeekedThisFrame(Timebase)
745 Возвращает false
```

<a id="sym-657656"></a>

## UMusicClockComponent::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 748 · function

```
bool UMusicClockComponent::LoopedThisFrame(ECalibratedMusicTimebase Timebase) const
```

AST · строки 748–755

```
750 Если (ClockDriver)
752   Возвращает ClockDriver->LoopedThisFrame(Timebase)
754 Возвращает false
```

<a id="sym-657657"></a>

## UMusicClockComponent::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 757 · function

```
TOptional<FVector> UMusicClockComponent::TryGetAudioSourceLocation() const
```

AST · строки 757–764

```
759 Если (ClockDriver)
761   Возвращает ClockDriver->TryGetAudioSourceLocation()
763 Возвращает {}
```

<a id="sym-657658"></a>

## UMusicClockComponent::GetSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 766 · function

```
const ISongMapEvaluator & UMusicClockComponent::GetSongMaps() const
```

Границы Ctags · строки 766–770

```
768 Объявляет — const ISongMapEvaluator* SongMaps = ClockDriver ? ClockDriver->GetCurrentSongMapEvaluator() : nullptr;
769 Возвращает SongMaps ? *SongMaps : DefaultMaps
```

<a id="sym-657659"></a>

## UMusicClockComponent::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 773 · function

```
FString UMusicClockComponent::GetDisplayName() const
```

AST · строки 773–784

```
775 Если (!DisplayName.IsEmpty())
777   Возвращает DisplayName
779 Если (ClockDriver)
781   Возвращает ClockDriver->GetDisplayName()
783 Возвращает FString::Printf(TEXT("Driverless: %s %s"), *GetNameSafe(this), *GetNameSafe(GetOwner()))
```

<a id="sym-657660"></a>

## UMusicClockComponent::SetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 786 · function

```
void UMusicClockComponent::SetDisplayName(FString Name)
```

Выполняет присваивание DisplayName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–789

```
788 Записывает в DisplayName значение Name
```

<a id="sym-657661"></a>

## UMusicClockComponent::BP_AddTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 792 · function

```
FMusicTimerHandle UMusicClockComponent::BP_AddTimer(const FMusicTimeInterval & TimeInterval,TOptional<FMusicTimestamp> StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FOnMusicalTimerExecute TimerDelegate)
```

AST · строки 792–800

```
794 Если (!StartTime.IsSet())
796   Записывает в StartTime значение Quantize(GetCurrentTimestamp(Timebase), TimeInterval.Interval, EMidiFileQuantizeDirection::Down)
799 Возвращает MusicTimerManager->BP_AddTimer(TimeInterval, StartTime.GetValue(), Timebase, bLooping, TimerDelegate)
```

<a id="sym-657662"></a>

## UMusicClockComponent::AddTimerNative

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 802 · function

```
FMusicTimerHandle UMusicClockComponent::AddTimerNative(const FMusicTimeInterval & TimeInterval,TOptional<FMusicTimestamp> StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FSimpleDelegate TimerDelegate)
```

AST · строки 802–810

```
804 Если (!StartTime.IsSet())
806   Записывает в StartTime значение Quantize(GetCurrentTimestamp(Timebase), TimeInterval.Interval, EMidiFileQuantizeDirection::Down)
809 Возвращает MusicTimerManager->AddTimerNative(TimeInterval, StartTime.GetValue(), Timebase, bLooping, TimerDelegate)
```

<a id="sym-657663"></a>

## UMusicClockComponent::RemoveTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 812 · function

```
void UMusicClockComponent::RemoveTimer(const FMusicTimerHandle & Handle)
```

Передаёт управление MusicTimerManager->RemoveTimer с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 812–815

```
814 Вызывает MusicTimerManager->RemoveTimer(Handle)
```

<a id="sym-657664"></a>

## UMusicClockComponent::PauseTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 817 · function

```
void UMusicClockComponent::PauseTimer(const FMusicTimerHandle & Handle,bool bPause)
```

Передаёт управление MusicTimerManager->PauseTimer с аргументами Handle, bPause. Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает MusicTimerManager->PauseTimer(Handle, bPause)
```

<a id="sym-657665"></a>

## UMusicClockComponent::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 822 · function

```
FMusicTimestamp UMusicClockComponent::Quantize(const FMusicTimestamp & Time,EMidiClockSubdivisionQuantization QuantizationInterval,EMidiFileQuantizeDirection InDirection) const
```

AST · строки 822–828

```
824 Объявляет — const ISongMapEvaluator& MapEvaluator = GetSongMaps();
825 Объявляет — float Tick = MapEvaluator.MusicTimestampToTick(Time);
826 Объявляет — int32 QuantizedTick = MapEvaluator.QuantizeTickToNearestSubdivision(FMath::FloorToInt32(Tick), InDirection, QuantizationInterval);
827 Возвращает MapEvaluator.TickToMusicTimestamp(QuantizedTick)
```

<a id="sym-657666"></a>

## UMusicClockComponent::GetSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 830 · function

```
const FMidiSongPos & UMusicClockComponent::GetSongPos(ECalibratedMusicTimebase Timebase) const
```

Возвращает результат GetCurrentSongPosInternal с аргументами Timebase. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 830–833

```
832 Возвращает GetCurrentSongPosInternal(Timebase)
```

<a id="sym-657667"></a>

## UMusicClockComponent::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 835 · function

```
const FMidiSongPos & UMusicClockComponent::GetPreviousSongPos(ECalibratedMusicTimebase Timebase) const
```

Возвращает результат GetPreviousSongPosInternal с аргументами Timebase. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 835–838

```
837 Возвращает GetPreviousSongPosInternal(Timebase)
```

<a id="sym-657668"></a>

## UMusicClockComponent::GetCurrentSmoothedAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 840 · function

```
FMidiSongPos UMusicClockComponent::GetCurrentSmoothedAudioRenderSongPos() const
```

Возвращает результат GetSongPos с аргументами ECalibratedMusicTimebase::AudioRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–843

```
842 Возвращает GetSongPos(ECalibratedMusicTimebase::AudioRenderTime)
```

<a id="sym-657669"></a>

## UMusicClockComponent::GetPreviousSmoothedAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 845 · function

```
FMidiSongPos UMusicClockComponent::GetPreviousSmoothedAudioRenderSongPos() const
```

Возвращает результат GetPreviousSongPos с аргументами ECalibratedMusicTimebase::AudioRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–848

```
847 Возвращает GetPreviousSongPos(ECalibratedMusicTimebase::AudioRenderTime)
```

<a id="sym-657670"></a>

## UMusicClockComponent::GetCurrentVideoRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 850 · function

```
FMidiSongPos UMusicClockComponent::GetCurrentVideoRenderSongPos() const
```

Возвращает результат GetSongPos с аргументами ECalibratedMusicTimebase::VideoRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает GetSongPos(ECalibratedMusicTimebase::VideoRenderTime)
```

<a id="sym-657671"></a>

## UMusicClockComponent::GetPreviousVideoRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 855 · function

```
FMidiSongPos UMusicClockComponent::GetPreviousVideoRenderSongPos() const
```

Возвращает результат GetPreviousSongPos с аргументами ECalibratedMusicTimebase::VideoRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает GetPreviousSongPos(ECalibratedMusicTimebase::VideoRenderTime)
```

<a id="sym-657672"></a>

## UMusicClockComponent::GetCurrentPlayerExperiencedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 860 · function

```
FMidiSongPos UMusicClockComponent::GetCurrentPlayerExperiencedSongPos() const
```

Возвращает результат GetSongPos с аргументами ECalibratedMusicTimebase::ExperiencedTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–863

```
862 Возвращает GetSongPos(ECalibratedMusicTimebase::ExperiencedTime)
```

<a id="sym-657673"></a>

## UMusicClockComponent::GetPreviousPlayerExperiencedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 865 · function

```
FMidiSongPos UMusicClockComponent::GetPreviousPlayerExperiencedSongPos() const
```

Возвращает результат GetPreviousSongPos с аргументами ECalibratedMusicTimebase::ExperiencedTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 865–868

```
867 Возвращает GetPreviousSongPos(ECalibratedMusicTimebase::ExperiencedTime)
```

<a id="sym-657674"></a>

## UMusicClockComponent::GetCurrentRawAudioRenderSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 870 · function

```
FMidiSongPos UMusicClockComponent::GetCurrentRawAudioRenderSongPos() const
```

Возвращает результат GetSongPos с аргументами ECalibratedMusicTimebase::RawAudioRenderTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает GetSongPos(ECalibratedMusicTimebase::RawAudioRenderTime)
```

<a id="sym-657675"></a>

## UMusicClockComponent::MeasureSpanProgress

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 875 · function

```
float UMusicClockComponent::MeasureSpanProgress(const FMusicalTimeSpan & Span,ECalibratedMusicTimebase Timebase) const
```

AST · строки 875–878

```
877 Возвращает Span.CalcPositionInSpan(GetCurrentSongPosInternal(Timebase), GetSongMaps())
```

<a id="sym-657676"></a>

## UMusicClockComponent::BroadcastSongPosChanges

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 880 · function

```
void UMusicClockComponent::BroadcastSongPosChanges(ECalibratedMusicTimebase Timebase)
```

AST · строки 880–912

```
882 Объявляет — const FMidiSongPos& Basis = GetCurrentSongPosInternal(Timebase);
889 Если (!Basis.IsValid())
891   Завершает вызов без значения
894 Объявляет — const int32 CurrBar = FMath::FloorToInt32(Basis.BarsIncludingCountIn);
895 Если (LastBroadcastBar != CurrBar)
897   Вызывает BarEvent.Broadcast(Basis.Timestamp.Bar)
898   Записывает в LastBroadcastBar значение CurrBar
900 Объявляет — const int32 CurrBeat = FMath::FloorToInt32(Basis.BeatsIncludingCountIn);
901 Если (LastBroadcastBeat != CurrBeat)
903   Вызывает BeatEvent.Broadcast(CurrBeat, FMath::FloorToInt32(Basis.Timestamp.Beat))
904   Записывает в LastBroadcastBeat значение CurrBeat
906 Объявляет — const FSongSection& SongSection = Basis.CurrentSongSection;
907 Если (LastBroadcastSongSection.StartTick != SongSection.StartTick || LastBroadcastSongSection.LengthTicks != SongSection.LengthTicks)
909   Вызывает SectionEvent.Broadcast(SongSection.Name, SongSection.StartTick, SongSection.LengthTicks)
910   Записывает в LastBroadcastSongSection значение FSongSection(SongSection.Name, SongSection.StartTick, SongSection.LengthTicks)
```

<a id="sym-657677"></a>

## UMusicClockComponent::GetMusicTimeDiscontinuityEventInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 914 · function

```
const FMusicTimeDiscontinuityEvent * UMusicClockComponent::GetMusicTimeDiscontinuityEventInternal(ECalibratedMusicTimebase Timebase) const
```

AST · строки 914–927

```
916 Выбор ветви — switch (Timebase)
918   Ветка ECalibratedMusicTimebase::AudioRenderTime
919     Возвращает &AudioRenderMusicTimeDiscontinuityEvent
920   Ветка ECalibratedMusicTimebase::ExperiencedTime
921     Возвращает &PlayerExperienceMusicTimeDiscontinuityEvent
922   Ветка ECalibratedMusicTimebase::VideoRenderTime
923     Возвращает &VideoRenderMusicTimeDiscontinuityEvent
924   Ветка default
925     Возвращает nullptr
```

<a id="sym-657678"></a>

## UMusicClockComponent::BroadcastSeekLoopDetections

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 929 · function

```
void UMusicClockComponent::BroadcastSeekLoopDetections(ECalibratedMusicTimebase Timebase) const
```

AST · строки 929–955

```
931 Если (!ClockDriver)
933   Завершает вызов без значения
936 Если (!SeekedThisFrame(Timebase) && !LoopedThisFrame(Timebase))
938   Завершает вызов без значения
941 Если (const FMusicTimeDiscontinuityEvent* Event = GetMusicTimeDiscontinuityEventInternal(Timebase))
943   Объявляет — const FMidiSongPos& PrevSongPos = GetPreviousSongPosInternal(Timebase);
944   Объявляет — const FMidiSongPos& CurrentSongPos = GetCurrentSongPosInternal(Timebase);
946   Если (SeekedThisFrame(Timebase))
948     Вызывает Event->Broadcast(EMusicTimeDiscontinuityType::Seek, PrevSongPos, CurrentSongPos)
950   Если (LoopedThisFrame(Timebase))
952     Вызывает Event->Broadcast(EMusicTimeDiscontinuityType::Loop, PrevSongPos, CurrentSongPos)
```

<a id="sym-657679"></a>

## UMusicClockComponent::MakeDefaultSongMap

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 957 · function

```
void UMusicClockComponent::MakeDefaultSongMap()
```

AST · строки 957–963

```
959 Вызывает DefaultMaps.EmptyAllMaps()
960 Вызывает DefaultMaps.Init(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
961 Вызывает DefaultMaps.GetTempoMap().AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(DefaultTempo), 0)
962 Вызывает DefaultMaps.GetBarMap().AddTimeSignatureAtBarIncludingCountIn(0, DefaultTimeSignatureNum, DefaultTimeSignatureDenom)
```

<a id="sym-657680"></a>

## UMusicClockComponent::GetCurrentSongPosInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 965 · function

```
const FMidiSongPos & UMusicClockComponent::GetCurrentSongPosInternal(ECalibratedMusicTimebase Timebase) const
```

Границы Ctags · строки 965–973

```
967 Если (ClockDriver)
969   Возвращает ClockDriver->GetCurrentSongPos(Timebase)
971 Объявляет — static const FMidiSongPos PosZero;
972 Возвращает PosZero
```

<a id="sym-657681"></a>

## UMusicClockComponent::GetPreviousSongPosInternal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 975 · function

```
const FMidiSongPos & UMusicClockComponent::GetPreviousSongPosInternal(ECalibratedMusicTimebase Timebase) const
```

Границы Ctags · строки 975–984

```
977 Если (ClockDriver)
979   Возвращает ClockDriver->GetPreviousSongPos(Timebase)
982 Объявляет — static const FMidiSongPos PosZero;
983 Возвращает PosZero
```

<a id="sym-657682"></a>

## UMusicClockComponent::GetPositionSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 986 · function

```
float UMusicClockComponent::GetPositionSeconds() const
```

AST · строки 986–995

```
988 Если (!ClockDriver)
990   Возвращает 0.0f
993 Объявляет — const FMidiSongPos& SongPos = ClockDriver->GetCurrentSongPos(ECalibratedMusicTimebase::VideoRenderTime);
994 Возвращает SongPos.SecondsIncludingCountIn
```

<a id="sym-657683"></a>

## UMusicClockComponent::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 997 · function

```
FMusicalTime UMusicClockComponent::GetPositionMusicalTime() const
```

AST · строки 997–1016

```
999 Объявляет — FMusicalTime Result;
1000 Если (!ClockDriver)
1002   Возвращает Result
1005 Объявляет — const FMidiSongPos& SongPos = ClockDriver->GetCurrentSongPos(ECalibratedMusicTimebase::VideoRenderTime);
1006 Если (SongPos.TimeSigDenominator < 1)
1008   Возвращает Result
1011 Записывает в Result.Bar значение SongPos.Timestamp.Bar - 1
1012 Записывает в Result.TicksPerBeat значение (MusicalTime::TicksPerQuarterNote * 4 / SongPos.TimeSigDenominator)
1013 Записывает в Result.TicksPerBar значение Result.TicksPerBeat * SongPos.TimeSigNumerator
1014 Записывает в Result.TickInBar значение static_cast<int32>((SongPos.Timestamp.Beat - 1.0f) * static_cast<float>(Result.TicksPerBeat))
1015 Возвращает Result
```

<a id="sym-657684"></a>

## UMusicClockComponent::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 1018 · function

```
int32 UMusicClockComponent::GetPositionAbsoluteTick() const
```

AST · строки 1018–1025

```
1022 Объявляет — const ISongMapEvaluator& MapEvaluator = GetSongMaps();
1023 Объявляет — float CurrentTick = MapEvaluator.FractionalBarIncludingCountInToTick(GetCurrentSongPosInternal(ECalibratedMusicTimebase::VideoRenderTime).BarsIncludingCountIn);
1024 Возвращает FMath::FloorToInt32((CurrentTick / static_cast<float>(MapEvaluator.GetTicksPerQuarterNote())) * static_cast<float>(MusicalTime::TicksPerQuarterNote))
```

<a id="sym-657685"></a>

## UMusicClockComponent::GetPositionMusicalTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 1028 · function

```
FMusicalTime UMusicClockComponent::GetPositionMusicalTime(const FMusicalTime & SourceSpaceOffset) const
```

AST · строки 1028–1044

```
1030 Объявляет — FMusicalTime Result;
1031 Объявляет — const ISongMapEvaluator& MapEvaluator = GetSongMaps();
1032 Объявляет — float CurrentTick = MapEvaluator.FractionalBarIncludingCountInToTick(GetCurrentSongPosInternal(ECalibratedMusicTimebase::VideoRenderTime).BarsIncludingCountIn);
1034 Объявляет — float OffsetTick = MapEvaluator.FractionalBarIncludingCountInToTick(static_cast<float>(SourceSpaceOffset.FractionalBar()));
1035 Объявляет — float AdjustedTick = CurrentTick - OffsetTick;
1037 Объявляет — const FTimeSignature* TimeSignature = MapEvaluator.GetTimeSignatureAtTick(FMath::FloorToInt32(AdjustedTick));
1038 Объявляет — FMusicTimestamp Timestamp = MapEvaluator.TickToMusicTimestamp(AdjustedTick);
1039 Записывает в Result.Bar значение Timestamp.Bar - 1
1040 Записывает в Result.TicksPerBeat значение (MusicalTime::TicksPerQuarterNote * 4 / TimeSignature->Denominator)
1041 Записывает в Result.TicksPerBar значение Result.TicksPerBeat * TimeSignature->Numerator
1042 Записывает в Result.TickInBar значение static_cast<int32>((Timestamp.Beat - 1.0f) * static_cast<float>(Result.TicksPerBeat))
1043 Возвращает Result
```

<a id="sym-657686"></a>

## UMusicClockComponent::GetPositionAbsoluteTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 1046 · function

```
int32 UMusicClockComponent::GetPositionAbsoluteTick(const FMusicalTime & SourceSpaceOffset) const
```

AST · строки 1046–1055

```
1050 Объявляет — const ISongMapEvaluator& MapEvaluator = GetSongMaps();
1051 Объявляет — float CurrentTick = MapEvaluator.FractionalBarIncludingCountInToTick(GetCurrentSongPosInternal(ECalibratedMusicTimebase::VideoRenderTime).BarsIncludingCountIn);
1052 Объявляет — float OffsetTick = MapEvaluator.FractionalBarIncludingCountInToTick(static_cast<float>(SourceSpaceOffset.FractionalBar()));
1053 Объявляет — float AdjustedTick = CurrentTick - OffsetTick;
1054 Возвращает FMath::FloorToInt32((AdjustedTick / static_cast<float>(MapEvaluator.GetTicksPerQuarterNote())) * static_cast<float>(MusicalTime::TicksPerQuarterNote))
```

<a id="sym-657687"></a>

## UMusicClockComponent::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockComponent.cpp, строка 1057 · function

```
FMusicalTime UMusicClockComponent::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,UFrameBasedMusicMap::EQuantizeDirection Direction) const
```

AST · строки 1057–1071

```
1059 Объявляет — FMusicalTime Result;
1060 Объявляет — const ISongMapEvaluator& MapEvaluator = GetSongMaps();
1061 Объявляет — float Tick = MapEvaluator.FractionalBarIncludingCountInToTick(static_cast<float>(MusicalTime.FractionalBar()));
1062 Объявляет — int32 QuantizedTick = MapEvaluator.QuantizeTickToNearestSubdivision(FMath::FloorToInt32(Tick), (EMidiFileQuantizeDirection)Direction, (EMidiClockSubdivisionQuantization) FrameBasedMusicMap::QuantiazationIntervalToQuartz(QuantizationInterval));
1063 Объявляет — FMusicTimestamp Timestamp = MapEvaluator.TickToMusicTimestamp(QuantizedTick);
1064 Объявляет — const FTimeSignature* TimeSignature = MapEvaluator.GetTimeSignatureAtTick(QuantizedTick);
1065 Вызывает check(TimeSignature)
1066 Записывает в Result.Bar значение Timestamp.Bar - 1
1067 Записывает в Result.TicksPerBeat значение (MusicalTime::TicksPerQuarterNote * 4 / TimeSignature->Denominator)
1068 Записывает в Result.TicksPerBar значение Result.TicksPerBeat * TimeSignature->Numerator
1069 Записывает в Result.TickInBar значение static_cast<int32>((Timestamp.Beat - 1.0f) * static_cast<float>(Result.TicksPerBeat))
1070 Возвращает Result
```

<a id="sym-657688"></a>

## FMusicClockDriverBase::ResetDefaultSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 6 · function

```
void FMusicClockDriverBase::ResetDefaultSongMaps(float DefaultTempo,int32 DefaultTimeSigNum,int32 DefaultTimeSigDenom)
```

AST · строки 6–12

```
8 Вызывает DefaultMaps.EmptyAllMaps()
9 Вызывает DefaultMaps.Init(Harmonix::Midi::Constants::GTicksPerQuarterNoteInt)
10 Вызывает DefaultMaps.GetTempoMap().AddTempoInfoPoint(Harmonix::Midi::Constants::BPMToMidiTempo(DefaultTempo), 0)
11 Вызывает DefaultMaps.GetBarMap().AddTimeSignatureAtBarIncludingCountIn(0, DefaultTimeSigNum, DefaultTimeSigDenom)
```

<a id="sym-657689"></a>

## FMusicClockDriverBase::UpdateBeatsAndBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 14 · function

```
void FMusicClockDriverBase::UpdateBeatsAndBarsPerSecond()
```

AST · строки 14–20

```
17 Объявляет — const float BPM = GetBeatsPerMinute();
18 Записывает в CurrentBeatsPerSecond значение (BPM / 60.0) * CurrentClockAdvanceRate
19 Записывает в CurrentBarsPerSecond значение (TimeSignatureNum > 0) ? (CurrentBeatsPerSecond / TimeSignatureNum) : 0
```

<a id="sym-657690"></a>

## FMusicClockDriverBase::FMusicClockDriverBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 22 · function

```
FMusicClockDriverBase::FMusicClockDriverBase(UObject * WorldContextObject,const FMusicClockSettingsBase & Settings)
```

AST · строки 22–26

```
24 Вызывает ResetDefaultSongMaps(Settings.DefaultTempo, Settings.DefaultTimeSigNumerator, Settings.DefaultTimeSigDenominator)
25 Записывает в ContextObj значение TWeakObjectPtr<UObject>(WorldContextObject)
```

<a id="sym-657691"></a>

## FMusicClockDriverBase::~FMusicClockDriverBase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 28 · function

```
FMusicClockDriverBase::~FMusicClockDriverBase()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-657692"></a>

## FMusicClockDriverBase::CalculateSongPosWithOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 32 · function

```
bool FMusicClockDriverBase::CalculateSongPosWithOffset(float MsOffset,ECalibratedMusicTimebase Timebase,FMidiSongPos & OutResult) const
```

AST · строки 32–48

```
34 Объявляет — const ISongMapEvaluator* SongMapEvaluator = GetCurrentSongMapEvaluator();
35 Если (!SongMapEvaluator)
37   Возвращает false
40 Объявляет — const FMidiSongPos& SongPos = GetCurrentSongPos(Timebase);
41 Если (!SongPos.IsValid())
43   Возвращает false
46 Вызывает OutResult.SetByTick((SongPos.SecondsIncludingCountIn * 1000.0f) + MsOffset, *SongMapEvaluator)
47 Возвращает true
```

<a id="sym-657693"></a>

## FMusicClockDriverBase::GetWallClockTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 50 · function

```
double FMusicClockDriverBase::GetWallClockTime() const
```

AST · строки 50–66

```
52 Если (TStrongObjectPtr<UObject> Obj = ContextObj.Pin())
54   Если (Obj->GetWorld())
56     Возвращает Obj->GetWorld()->GetRealTimeSeconds()
60 Если (GWorld)
62   Возвращает GWorld->GetRealTimeSeconds()
65 Возвращает 0.0
```

<a id="sym-657694"></a>

## FMusicClockDriverBase::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 69 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetCurrentSongPos(ECalibratedMusicTimebase Timebase) const
```

Границы Ctags · строки 69–72

```
71 Возвращает CurrentSongPos[GetArrayIndexForTimebase(Timebase)]
```

<a id="sym-657695"></a>

## FMusicClockDriverBase::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 74 · function

```
const FMidiSongPos & FMusicClockDriverBase::GetPreviousSongPos(ECalibratedMusicTimebase Timebase) const
```

Границы Ctags · строки 74–77

```
76 Возвращает PrevSongPos[GetArrayIndexForTimebase(Timebase)]
```

<a id="sym-657696"></a>

## FMusicClockDriverBase::GetDeltaBarF

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 79 · function

```
float FMusicClockDriverBase::GetDeltaBarF(ECalibratedMusicTimebase Timebase) const
```

AST · строки 79–82

```
81 Возвращает DeltaBarF[GetArrayIndexForTimebase(Timebase)]
```

<a id="sym-657697"></a>

## FMusicClockDriverBase::GetDeltaBeatF

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 84 · function

```
float FMusicClockDriverBase::GetDeltaBeatF(ECalibratedMusicTimebase Timebase) const
```

AST · строки 84–87

```
86 Возвращает DeltaBeatF[GetArrayIndexForTimebase(Timebase)]
```

<a id="sym-657698"></a>

## FMusicClockDriverBase::Start

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 89 · function

```
void FMusicClockDriverBase::Start()
```

AST · строки 89–99

```
91 Вызывает OnStart()
93 Перебор — for (ECalibratedMusicTimebase Timebase : TEnumRange<ECalibratedMusicTimebase>())
95   Вызывает CurrentSongPos[(int32)Timebase].Reset()
98 Записывает в MusicClockState значение EMusicClockState::Running
```

<a id="sym-657699"></a>

## FMusicClockDriverBase::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 101 · function

```
void FMusicClockDriverBase::Continue()
```

AST · строки 101–110

```
103 Если (MusicClockState != EMusicClockState::Paused)
105   Завершает вызов без значения
108 Вызывает OnContinue()
109 Записывает в MusicClockState значение EMusicClockState::Running
```

<a id="sym-657700"></a>

## FMusicClockDriverBase::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 112 · function

```
void FMusicClockDriverBase::Pause()
```

AST · строки 112–121

```
114 Если (MusicClockState != EMusicClockState::Running)
116   Завершает вызов без значения
119 Вызывает OnPause()
120 Записывает в MusicClockState значение EMusicClockState::Paused
```

<a id="sym-657701"></a>

## FMusicClockDriverBase::Stop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 123 · function

```
void FMusicClockDriverBase::Stop()
```

AST · строки 123–132

```
125 Вызывает OnStop()
126 Записывает в MusicClockState значение EMusicClockState::Stopped
128 Перебор — for (ECalibratedMusicTimebase Timebase : TEnumRange<ECalibratedMusicTimebase>())
130   Вызывает CurrentSongPos[(int32)Timebase].Reset()
```

<a id="sym-657702"></a>

## FMusicClockDriverBase::UpdateMusicPlaybackRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 134 · function

```
void FMusicClockDriverBase::UpdateMusicPlaybackRate(float InTempo,float InClockAdvanceRate,int32 InTimeSigNum,int32 InTimeSigDenom)
```

AST · строки 134–161

```
136 Объявляет — bool bHasAnyTimingChanges = false;
137 Если (!FMath::IsNearlyEqual(Tempo, InTempo))
139   Записывает в Tempo значение InTempo
140   Записывает в bHasAnyTimingChanges значение true
143 Если (!FMath::IsNearlyEqual(CurrentClockAdvanceRate, InClockAdvanceRate))
145   Записывает в CurrentClockAdvanceRate значение InClockAdvanceRate
146   Записывает в bHasAnyTimingChanges значение true
149 Если (TimeSignatureNum != InTimeSigNum || TimeSignatureDenom != InTimeSigDenom)
151   Записывает в TimeSignatureNum значение InTimeSigNum
152   Записывает в TimeSignatureDenom значение InTimeSigDenom
153   Записывает в bHasAnyTimingChanges значение true
157 Если (bHasAnyTimingChanges)
159   Вызывает UpdateBeatsAndBarsPerSecond()
```

<a id="sym-657703"></a>

## FMusicClockDriverBase::GetBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 163 · function

```
float FMusicClockDriverBase::GetBeatsPerMinute() const
```

AST · строки 163–169

```
166 Вызывает ensure(TimeSignatureDenom != 0 || Tempo == 0)
168 Возвращает Tempo * TimeSignatureDenom / 4.0f
```

<a id="sym-657704"></a>

## FMusicClockDriverBase::UpdateClockForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 171 · function

```
void FMusicClockDriverBase::UpdateClockForGameFrame()
```

AST · строки 171–205

```
174 Если (ensureMsgf( IsInGameThread(), TEXT("%hs called from non-game thread.  This is not supported!"), __FUNCTION__) == false)
178   Завершает вызов без значения
181 Если (GFrameCounter == LastUpdateFrame)
183   Завершает вызов без значения
187 Если (GetState() == EMusicClockState::Running)
189   Перебор — for (ECalibratedMusicTimebase Timebase : TEnumRange<ECalibratedMusicTimebase>())
191     Записывает в PrevSongPos[(int32)Timebase] значение CurrentSongPos[(int32)Timebase]
194   Если (RefreshCurrentSongPos())
196     Перебор — for (ECalibratedMusicTimebase Timebase : TEnumRange<ECalibratedMusicTimebase>())
198       Записывает в DeltaBarF[(int32)Timebase] значение CurrentSongPos[(int32)Timebase].BarsIncludingCountIn - PrevSongPos[(int32)Timebase].BarsIncludingCountIn
199       Записывает в DeltaBeatF[(int32)Timebase] значение CurrentSongPos[(int32)Timebase].BeatsIncludingCountIn - PrevSongPos[(int32)Timebase].BeatsIncludingCountIn
202     Записывает в LastUpdateFrame значение GFrameCounter
```

<a id="sym-657705"></a>

## FMusicClockDriverBase::GetArrayIndexForTimebase

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 207 · function

```
int32 FMusicClockDriverBase::GetArrayIndexForTimebase(ECalibratedMusicTimebase Timebase) const
```

AST · строки 207–217

```
209 Объявляет — int32 TimebaseIndex = (int32)Timebase;
210 Если (!ensure(TimebaseIndex >= 0 && TimebaseIndex < (int32)ECalibratedMusicTimebase::Count))
213   Возвращает (int32)ECalibratedMusicTimebase::VideoRenderTime
216 Возвращает TimebaseIndex
```

<a id="sym-657706"></a>

## FMusicClockDriverBase::SetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 219 · function

```
void FMusicClockDriverBase::SetCurrentSongPos(ECalibratedMusicTimebase Timebase,const FMidiSongPos & InSongPos)
```

AST · строки 219–222

```
221 Записывает в CurrentSongPos[GetArrayIndexForTimebase(Timebase)] значение InSongPos
```

<a id="sym-657707"></a>

## FMusicClockDriverBase::SetCurrentSongPosByTime

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 224 · function

```
void FMusicClockDriverBase::SetCurrentSongPosByTime(ECalibratedMusicTimebase Timebase,float InElapsedMs,const ISongMapEvaluator & Map)
```

AST · строки 224–227

```
226 Вызывает CurrentSongPos[GetArrayIndexForTimebase(Timebase)].SetByTime(InElapsedMs, Map)
```

<a id="sym-657708"></a>

## FMusicClockDriverBase::SetCurrentSongPosByTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockDriverBase.cpp, строка 229 · function

```
void FMusicClockDriverBase::SetCurrentSongPosByTick(ECalibratedMusicTimebase Timebase,float InTick,const ISongMapEvaluator & Map)
```

AST · строки 229–232

```
231 Вызывает CurrentSongPos[GetArrayIndexForTimebase(Timebase)].SetByTick(InTick, Map)
```

<a id="sym-657709"></a>

## FWallClockMusicClockSettings::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockTypes.cpp, строка 9 · function

```
TSharedPtr<FMusicClockDriverBase> FWallClockMusicClockSettings::MakeInstance(UObject * WorldContextObj) const
```

AST · строки 9–12

```
11 Возвращает MakeShared<FWallClockMusicClockDriver>(WorldContextObj, *this)
```

<a id="sym-657710"></a>

## FMetasoundMusicClockSettings::MakeInstance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicClockTypes.cpp, строка 14 · function

```
TSharedPtr<FMusicClockDriverBase> FMetasoundMusicClockSettings::MakeInstance(UObject * WorldContextObj) const
```

AST · строки 14–17

```
16 Возвращает MakeShared<FMetasoundMusicClockDriver>(WorldContextObj, *this)
```

<a id="sym-657711"></a>

## UMusicTempometerComponent::UMusicTempometerComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 10 · function

```
UMusicTempometerComponent::UMusicTempometerComponent()
```

AST · строки 10–17

```
12 Вызывает SetTickGroup(TG_PrePhysics)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
15 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
16 Вызывает PrimaryComponentTick.SetPriorityIncludingPrerequisites(true)
```

<a id="sym-657712"></a>

## UMusicTempometerComponent::PostLoad

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 19 · function

```
void UMusicTempometerComponent::PostLoad()
```

AST · строки 19–103

```
21 Вызывает Super::PostLoad()
24 Объявляет — FString DeprecatedErroneousNameString = GetName();
25 Вызывает DeprecatedErroneousNameString.RemoveFromEnd(TEXT("_GEN_VARIABLE"))
26 Объявляет — FName DeprecatedErroneousName = *DeprecatedErroneousNameString;
28 Если (UMusicTempometerComponent* DefaultTempometer = GetClass()->GetDefaultObject<UMusicTempometerComponent>())
32   Если (MPCParameters.CurrentFrameParameterNames != DefaultTempometer->MPCParameters.CurrentFrameParameterNames)
34     Завершает вызов без значения
38 Если (SecondsIncludingCountInParameterName_DEPRECATED != DeprecatedErroneousName)
40   Записывает в MPCParameters.CurrentFrameParameterNames.SecondsIncludingCountInParameterName значение SecondsIncludingCountInParameterName_DEPRECATED
41   Записывает в SecondsIncludingCountInParameterName_DEPRECATED значение DeprecatedErroneousName
44 Если (BarsIncludingCountInParameterName_DEPRECATED != DeprecatedErroneousName)
46   Записывает в MPCParameters.CurrentFrameParameterNames.BarsIncludingCountInParameterName значение BarsIncludingCountInParameterName_DEPRECATED
47   Записывает в BarsIncludingCountInParameterName_DEPRECATED значение DeprecatedErroneousName
50 Если (BeatsIncludingCountInParameterName_DEPRECATED != DeprecatedErroneousName)
52   Записывает в MPCParameters.CurrentFrameParameterNames.BeatsIncludingCountInParameterName значение BeatsIncludingCountInParameterName_DEPRECATED
53   Записывает в BeatsIncludingCountInParameterName_DEPRECATED значение DeprecatedErroneousName
56 Если (SecondsFromBarOneParameterName_DEPRECATED != DeprecatedErroneousName)
58   Записывает в MPCParameters.CurrentFrameParameterNames.SecondsFromBarOneParameterName значение SecondsFromBarOneParameterName_DEPRECATED
59   Записывает в SecondsFromBarOneParameterName_DEPRECATED значение DeprecatedErroneousName
62 Если (TimestampBarParameterName_DEPRECATED != DeprecatedErroneousName)
64   Записывает в MPCParameters.CurrentFrameParameterNames.TimestampBarParameterName значение TimestampBarParameterName_DEPRECATED
65   Записывает в TimestampBarParameterName_DEPRECATED значение DeprecatedErroneousName
68 Если (TimestampBeatInBarParameterName_DEPRECATED != DeprecatedErroneousName)
70   Записывает в MPCParameters.CurrentFrameParameterNames.TimestampBeatInBarParameterName значение TimestampBeatInBarParameterName_DEPRECATED
71   Записывает в TimestampBeatInBarParameterName_DEPRECATED значение DeprecatedErroneousName
74 Если (BarProgressParameterName_DEPRECATED != DeprecatedErroneousName)
76   Записывает в MPCParameters.CurrentFrameParameterNames.BarProgressParameterName значение BarProgressParameterName_DEPRECATED
77   Записывает в BarProgressParameterName_DEPRECATED значение DeprecatedErroneousName
80 Если (BeatProgressParameterName_DEPRECATED != DeprecatedErroneousName)
82   Записывает в MPCParameters.CurrentFrameParameterNames.BeatProgressParameterName значение BeatProgressParameterName_DEPRECATED
83   Записывает в BeatProgressParameterName_DEPRECATED значение DeprecatedErroneousName
86 Если (TimeSignatureNumeratorParameterName_DEPRECATED != DeprecatedErroneousName)
88   Записывает в MPCParameters.CurrentFrameParameterNames.TimeSignatureNumeratorParameterName значение TimeSignatureNumeratorParameterName_DEPRECATED
89   Записывает в TimeSignatureNumeratorParameterName_DEPRECATED значение DeprecatedErroneousName
92 Если (TimeSignatureDenominatorParameterName_DEPRECATED != DeprecatedErroneousName)
94   Записывает в MPCParameters.CurrentFrameParameterNames.TimeSignatureDenominatorParameterName значение TimeSignatureDenominatorParameterName_DEPRECATED
95   Записывает в TimeSignatureDenominatorParameterName_DEPRECATED значение DeprecatedErroneousName
98 Если (TempoParameterName_DEPRECATED != DeprecatedErroneousName)
100   Записывает в MPCParameters.CurrentFrameParameterNames.TempoParameterName значение TempoParameterName_DEPRECATED
101   Записывает в TempoParameterName_DEPRECATED значение DeprecatedErroneousName
```

<a id="sym-657713"></a>

## UMusicTempometerComponent::TickComponent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 105 · function

```
void UMusicTempometerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 105–117

```
107 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
109 Если (MaterialParameterCollection)
111   Вызывает UpdateCachedSongPosIfNeeded()
113 Иначе
115   Вызывает SetComponentTickEnabled(false)
```

<a id="sym-657714"></a>

## UMusicTempometerComponent::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 120 · function

```
void UMusicTempometerComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 120–128

```
122 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
124 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMusicTempometerComponent, MaterialParameterCollection))
126   Вызывает SetComponentTickEnabled(MaterialParameterCollection != nullptr)
```

<a id="sym-657715"></a>

## UMusicTempometerComponent::UpdateCachedSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 131 · function

```
void UMusicTempometerComponent::UpdateCachedSongPos() const
```

AST · строки 131–138

```
133 Записывает в LastFrameCounter значение GFrameCounter
135 Записывает в PreviousFrameSongPos значение SongPos
137 Записывает в SongPos значение MusicTempometerUtilities::UpdateMaterialParameterCollectionFromClock(GetMutableClockNoMutex(), PreviousFrameSongPos, MaterialParameterCollection, MPCParameters, MaterialParameterCollectionInstance)
```

<a id="sym-657716"></a>

## UMusicTempometerComponent::UpdateCachedSongPosIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 140 · function

```
void UMusicTempometerComponent::UpdateCachedSongPosIfNeeded() const
```

AST · строки 140–147

```
142 Объявляет — FScopeLock lock(&SongPosUpdateMutex);
143 Если (GFrameCounter != LastFrameCounter)
145   Вызывает UpdateCachedSongPos()
```

<a id="sym-657717"></a>

## UMusicTempometerComponent::FindClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 149 · function

```
UMusicClockComponent * UMusicTempometerComponent::FindClock(AActor * Actor) const
```

AST · строки 149–161

```
151 Объявляет — UMusicClockComponent* FoundClock = nullptr;
152 Перебор — for (UActorComponent* Component : Actor->GetComponents())
154   Записывает в FoundClock значение Cast<UMusicClockComponent>(Component)
155   Если (FoundClock)
157     Выходит из ближайшего цикла или switch — break;
160 Возвращает FoundClock
```

<a id="sym-657718"></a>

## UMusicTempometerComponent::SetOwnerClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTempometerComponent.cpp, строка 163 · function

```
void UMusicTempometerComponent::SetOwnerClock() const
```

AST · строки 163–166

```
165 Записывает в MusicClock значение FindClock(GetOwner())
```

<a id="sym-657719"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimer.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogMusicTimer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-657720"></a>

## FMusicTimer::FMusicTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimer.cpp, строка 8 · function

```
FMusicTimer::FMusicTimer(uint64 InUniqueIdentifier,const FMusicTimeInterval & InTimeInterval,const FMusicTimestamp & InStartTime,ECalibratedMusicTimebase InTimebase,bool InbLooping,FSimpleDelegate InDelegate)
```

AST · строки 8–16

```
9 Инициализирует — : Timebase(InTimebase) , Delegate(InDelegate) , TimeInterval(InTimeInterval) , StartTime(InStartTime) , UniqueIdentifier(InUniqueIdentifier) , bLooping(InbLooping)
15 Пустое тело функции.
```

<a id="sym-657721"></a>

## FMusicTimer::GetUniqueIdentifier

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimer.cpp, строка 18 · function

```
uint64 FMusicTimer::GetUniqueIdentifier() const
```

AST · строки 18–21

```
20 Возвращает UniqueIdentifier
```

<a id="sym-657722"></a>

## FMusicTimer::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimer.cpp, строка 23 · function

```
void FMusicTimer::Reset()
```

AST · строки 23–29

```
25 Вызывает StartTime.Reset()
26 Вызывает PausedTime.Reset()
27 Записывает в UniqueIdentifier значение 0
28 Записывает в bLooping значение false
```

<a id="sym-657723"></a>

## FMusicTimer::Update

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimer.cpp, строка 31 · function

```
bool FMusicTimer::Update(const FMusicTimestamp & CurrentMusicalTimestamp,const FTimeSignature & TimeSignature)
```

AST · строки 31–55

```
33 Объявляет — FMusicTimestamp EndTimestamp = StartTime;
34 Вызывает Harmonix::IncrementTimestampByInterval(EndTimestamp, TimeInterval, TimeSignature)
36 Объявляет — FMusicTimestamp OffsetTimeStamp = EndTimestamp;
37 Вызывает Harmonix::IncrementTimestampByOffset(OffsetTimeStamp, TimeInterval, TimeSignature)
39 Если (CurrentMusicalTimestamp >= OffsetTimeStamp)
41   Вызывает Delegate.ExecuteIfBound()
42   Если (IsLooping())
45     Записывает в StartTime значение EndTimestamp
47   Иначе
50     Возвращает true
54 Возвращает false
```

<a id="sym-657724"></a>

## FMusicTimerHandle::FMusicTimerHandle

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 5 · function

```
FMusicTimerHandle::FMusicTimerHandle(uint64 InHandle)
```

AST · строки 5–8

```
6 Инициализирует — : Handle(InHandle)
7 Пустое тело функции.
```

<a id="sym-657725"></a>

## FMusicTimerHandle::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 10 · function

```
bool FMusicTimerHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда 0.

AST · строки 10–13

```
12 Возвращает Handle != 0
```

<a id="sym-657726"></a>

## FMusicTimerHandle::Invalidate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 15 · function

```
void FMusicTimerHandle::Invalidate()
```

Выполняет присваивание Handle из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Handle значение 0
```

<a id="sym-657727"></a>

## FMusicTimerHandle::operator ==

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 20 · function

```
bool FMusicTimerHandle::operator ==(const FMusicTimerHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 20–23

```
22 Возвращает Handle == Other.Handle
```

<a id="sym-657728"></a>

## FMusicTimerHandle::operator !=

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 25 · function

```
bool FMusicTimerHandle::operator !=(const FMusicTimerHandle & Other) const
```

Результат определяет оператор != для левого операнда Handle и правого операнда Other.Handle.

AST · строки 25–28

```
27 Возвращает Handle != Other.Handle
```

<a id="sym-657729"></a>

## FMusicTimerHandle::ToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 30 · function

```
FString FMusicTimerHandle::ToString() const
```

AST · строки 30–33

```
32 Возвращает FString::Printf(TEXT("%llu"), Handle)
```

<a id="sym-657730"></a>

## FMusicTimerHandle::GetUniqueIdentifier

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 35 · function

```
uint64 FMusicTimerHandle::GetUniqueIdentifier() const
```

AST · строки 35–38

```
37 Возвращает Handle
```

<a id="sym-657731"></a>

## GetTypeHash

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerHandle.cpp, строка 40 · function

```
uint32 GetTypeHash(const FMusicTimerHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GetTypeHash(InHandle.Handle)
```

<a id="sym-657732"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMusicTimerManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-657733"></a>

## UMusicTimerManager::BP_AddTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 11 · function

```
FMusicTimerHandle UMusicTimerManager::BP_AddTimer(const FMusicTimeInterval & TimeInterval,FMusicTimestamp StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FOnMusicalTimerExecute TimerDelegate)
```

AST · строки 11–19

```
13 Объявляет — auto Lambda = TDelegate<void(void)>::CreateLambda([TimerDelegate]() { TimerDelegate.ExecuteIfBound(); });
18 Возвращает AddTimerNative(TimeInterval, StartTime, Timebase, bLooping, Lambda)
```

<a id="sym-657734"></a>

## UMusicTimerManager::BP_AddTimer::__anon7a9f82950102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 14 · function

```
UMusicTimerManager::BP_AddTimer::__anon7a9f82950102()
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [TimerDelegate]
15 Вызывает TimerDelegate.ExecuteIfBound()
```

<a id="sym-657735"></a>

## UMusicTimerManager::AddTimerNative

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 21 · function

```
FMusicTimerHandle UMusicTimerManager::AddTimerNative(const FMusicTimeInterval & TimeInterval,FMusicTimestamp StartTime,ECalibratedMusicTimebase Timebase,bool bLooping,FSimpleDelegate TimerDelegate)
```

AST · строки 21–26

```
23 Объявляет — FMusicTimerHandle Handle(GetUniqueTimerId());
24 Вызывает PendingTimers.Add(MakeUnique<FMusicTimer>(Handle.GetUniqueIdentifier(), TimeInterval, StartTime, Timebase, bLooping, TimerDelegate))
25 Возвращает Handle
```

<a id="sym-657736"></a>

## UMusicTimerManager::UpdateForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 28 · function

```
void UMusicTimerManager::UpdateForGameFrame(const TStaticArray<FMidiSongPos,(int32)ECalibratedMusicTimebase::Count> & CurrentSongPositions)
```

AST · строки 28–63

```
30 Если (GFrameCounter == LastUpdateFrame)
32   Завершает вызов без значения
35 Вызывает ActiveTimers.Append(MoveTemp(PendingTimers))
36 Вызывает PendingTimers.Empty()
38 Цикл — for (auto Iter = ActiveTimers.CreateIterator(); Iter; ++Iter)
40   Объявляет — TUniquePtr<FMusicTimer>& CurrentTimer = *Iter;
41   Если (!CurrentTimer || !CurrentTimer->GetUniqueIdentifier())
43     Вызывает Iter.RemoveCurrentSwap()
44     Переходит к следующей итерации — continue;
47   Если (CurrentTimer->IsPaused())
49     Переходит к следующей итерации — continue;
52   Объявляет — const FMidiSongPos& MidiSongPos = CurrentSongPositions[static_cast<int32>(CurrentTimer->GetTimebase())];
53   Объявляет — const FMusicTimestamp& CurrentMusicalTimestamp = MidiSongPos.Timestamp;
54   Объявляет — FTimeSignature TimeSignature(MidiSongPos.TimeSigNumerator, MidiSongPos.TimeSigDenominator);
55   Если (bool bDone = CurrentTimer->Update(CurrentMusicalTimestamp, TimeSignature))
57     Вызывает Iter.RemoveCurrentSwap()
61 Записывает в LastUpdateFrameSongPositions значение CurrentSongPositions
62 Записывает в LastUpdateFrame значение GFrameCounter
```

<a id="sym-657737"></a>

## UMusicTimerManager::RemoveTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 65 · function

```
void UMusicTimerManager::RemoveTimer(const FMusicTimerHandle & Handle)
```

AST · строки 65–78

```
67 Вызывает PendingTimers.RemoveAll([Handle](const TUniquePtr<FMusicTimer>& Timer) { return Timer && Timer->GetUniqueIdentifier() == Handle.GetUniqueIdentifier(); })
71 Перебор — for (TUniquePtr<FMusicTimer>& ActiveTimer : ActiveTimers)
73   Если (ActiveTimer && ActiveTimer->GetUniqueIdentifier() == Handle.GetUniqueIdentifier())
75     Вызывает ActiveTimer->Reset()
```

<a id="sym-657738"></a>

## UMusicTimerManager::RemoveTimer::__anon7a9f82950202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 67 · function

```
UMusicTimerManager::RemoveTimer::__anon7a9f82950202(const TUniquePtr<FMusicTimer>& Timer)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [Handle]
67 Возвращает Timer && Timer->GetUniqueIdentifier() == Handle.GetUniqueIdentifier()
```

<a id="sym-657739"></a>

## UMusicTimerManager::PauseTimer

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 80 · function

```
void UMusicTimerManager::PauseTimer(const FMusicTimerHandle & Handle,bool bPause)
```

AST · строки 80–118

```
82 Объявляет — auto MatchesHandleLambda = [&Handle](const TUniquePtr<FMusicTimer>& Timer) -> bool { return Timer && Timer->GetUniqueIdentifier() == Handle.GetUniqueIdentifier(); };
87 Объявляет — TUniquePtr<FMusicTimer>* FoundTimer = PendingTimers.FindByPredicate(MatchesHandleLambda);
88 Если (!FoundTimer)
91   Записывает в FoundTimer значение ActiveTimers.FindByPredicate(MatchesHandleLambda)
94 Объявляет — FMusicTimer* Timer = FoundTimer ? (*FoundTimer).Get() : nullptr;
95 Если (!Timer || bPause == Timer->IsPaused())
97   Завершает вызов без значения
100 Объявляет — const FMusicTimestamp LastFrameMusicalTimestamp = LastUpdateFrameSongPositions[static_cast<int32>(Timer->GetTimebase())].Timestamp;
101 Если (bPause)
103   Записывает в Timer->PausedTime значение LastFrameMusicalTimestamp
105 Иначе
107   Объявляет — const FMidiSongPos& LastFrameMidiSongPos = LastUpdateFrameSongPositions[static_cast<int32>(Timer->GetTimebase())];
108   Объявляет — FTimeSignature LastFrameTimeSignature(LastFrameMidiSongPos.TimeSigNumerator, LastFrameMidiSongPos.TimeSigDenominator);
110   Объявляет — const FMusicTimestamp& PausedTime = Timer->PausedTime.GetValue();
111   Объявляет — const int32 BeatsPerBar = LastFrameTimeSignature.Numerator;
112   Объявляет — const float CurrentAbsoluteBeats = float(LastFrameMusicalTimestamp.Bar - 1) * BeatsPerBar + (LastFrameMusicalTimestamp.Beat - 1.0f);
113   Объявляет — const float PausedbsoluteBeats = float(PausedTime.Bar - 1) * BeatsPerBar + (PausedTime.Beat - 1.0f);
114   Объявляет — const float PausedDeltaBeats = CurrentAbsoluteBeats - PausedbsoluteBeats;
115   Вызывает Harmonix::IncrementTimestampByBeats(Timer->StartTime, PausedDeltaBeats, LastFrameTimeSignature)
116   Вызывает Timer->PausedTime.Reset()
```

<a id="sym-657740"></a>

## UMusicTimerManager::PauseTimer::__anon7a9f82950302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 83 · function

```
bool UMusicTimerManager::PauseTimer::__anon7a9f82950302(const TUniquePtr<FMusicTimer>& Timer)
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [&Handle]
84 Возвращает Timer && Timer->GetUniqueIdentifier() == Handle.GetUniqueIdentifier()
```

<a id="sym-657741"></a>

## UMusicTimerManager::Quantize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/MusicTimerManager.cpp, строка 120 · function

```
FMusicTimestamp UMusicTimerManager::Quantize(const UMusicClockComponent * MusicClock,const FMusicTimestamp & Time,EMidiClockSubdivisionQuantization QuantizationInterval,EMidiFileQuantizeDirection InDirection) const
```

AST · строки 120–128

```
122 Если (!MusicClock)
124   Возвращает FMusicTimestamp()
127 Возвращает MusicClock->Quantize(Time, QuantizationInterval, InDirection)
```

<a id="sym-657742"></a>

## FWallClockMusicClockDriver::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 5 · function

```
TOptional<FVector> FWallClockMusicClockDriver::TryGetAudioSourceLocation() const
```

AST · строки 5–8

```
7 Возвращает {}
```

<a id="sym-657743"></a>

## FWallClockMusicClockDriver::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 10 · function

```
void FWallClockMusicClockDriver::Disconnect()
```

Выполняет присваивание TempoMapMidi из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в TempoMapMidi значение nullptr
```

<a id="sym-657744"></a>

## FWallClockMusicClockDriver::RefreshCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 15 · function

```
bool FWallClockMusicClockDriver::RefreshCurrentSongPos()
```

AST · строки 15–33

```
17 Вызывает check(IsInGameThread())
18 Объявляет — double RunTime = GetWallClockTime() - StartTimeSecs;
20 Объявляет — const ISongMapEvaluator* Maps = GetCurrentSongMapEvaluator();
21 Вызывает check(Maps)
24 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::ExperiencedTime, (float)(RunTime * 1000.0), *Maps)
25 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::RawAudioRenderTime, GetCurrentPlayerExperiencedSongPos().SecondsIncludingCountIn * 1000.0f + FHarmonixModule::GetMeasuredUserExperienceAndReactionToAudioRenderOffsetMs(), *Maps)
26 Вызывает SetCurrentSongPosByTime(ECalibratedMusicTimebase::VideoRenderTime, GetCurrentRawAudioRenderSongPos().SecondsIncludingCountIn * 1000.0f - FHarmonixModule::GetMeasuredVideoToAudioRenderOffsetMs(), *Maps)
27 Вызывает SetCurrentSongPos(ECalibratedMusicTimebase::AudioRenderTime, GetCurrentRawAudioRenderSongPos())
29 Объявляет — const FMidiSongPos& CurrentSmoothedAudioRenderSongPos = GetCurrentSmoothedAudioRenderSongPos();
30 Вызывает UpdateMusicPlaybackRate(CurrentSmoothedAudioRenderSongPos.Tempo, CurrentClockAdvanceRate, CurrentSmoothedAudioRenderSongPos.TimeSigNumerator, CurrentSmoothedAudioRenderSongPos.TimeSigDenominator)
32 Возвращает true
```

<a id="sym-657745"></a>

## FWallClockMusicClockDriver::OnStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 35 · function

```
void FWallClockMusicClockDriver::OnStart()
```

AST · строки 35–40

```
37 Вызывает check(IsInGameThread())
38 Записывает в StartTimeSecs значение GetWallClockTime()
39 Записывает в PauseTimeSecs значение 0.0
```

<a id="sym-657746"></a>

## FWallClockMusicClockDriver::OnPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 42 · function

```
void FWallClockMusicClockDriver::OnPause()
```

AST · строки 42–46

```
44 Вызывает check(IsInGameThread())
45 Записывает в PauseTimeSecs значение GetWallClockTime()
```

<a id="sym-657747"></a>

## FWallClockMusicClockDriver::OnContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 48 · function

```
void FWallClockMusicClockDriver::OnContinue()
```

AST · строки 48–55

```
50 Вызывает check(IsInGameThread())
51 Объявляет — double CurrentTime = GetWallClockTime();
52 Обновляет StartTimeSecs операцией += с (CurrentTime - PauseTimeSecs)
53 Записывает в PauseTimeSecs значение 0.0
54 Вызывает RefreshCurrentSongPos()
```

<a id="sym-657748"></a>

## FWallClockMusicClockDriver::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 57 · function

```
const ISongMapEvaluator * FWallClockMusicClockDriver::GetCurrentSongMapEvaluator() const
```

AST · строки 57–65

```
59 Вызывает check(IsInGameThread())
60 Если (TempoMapMidi.IsValid())
62   Возвращает TempoMapMidi->GetSongMaps()
64 Возвращает &DefaultMaps
```

<a id="sym-657749"></a>

## FWallClockMusicClockDriver::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.cpp, строка 68 · function

```
FString FWallClockMusicClockDriver::GetDisplayName() const
```

AST · строки 68–71

```
70 Возвращает FString::Printf(TEXT("Wall: %.3f bpm"), GetBeatsPerMinute())
```

<a id="sym-657750"></a>

## FWallClockMusicClockDriver::FWallClockMusicClockDriver

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 9 · function

```
FWallClockMusicClockDriver::FWallClockMusicClockDriver(UObject * WorldContextObj,const FWallClockMusicClockSettings & Settings)
```

AST · строки 9–12

```
10 Инициализирует — : FMusicClockDriverBase(WorldContextObj, Settings) , TempoMapMidi(Settings.TempoMap)
12 Пустое тело функции.
```

<a id="sym-657751"></a>

## FWallClockMusicClockDriver::TryGetAudioSourceLocation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 14 · prototype

```
TOptional<FVector> FWallClockMusicClockDriver::TryGetAudioSourceLocation() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657742)

<a id="sym-657752"></a>

## FWallClockMusicClockDriver::Disconnect

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 16 · prototype

```
void FWallClockMusicClockDriver::Disconnect()
```

[Разбор связанной реализации](symbols-0658.md#sym-657743)

<a id="sym-657753"></a>

## FWallClockMusicClockDriver::RefreshCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 17 · prototype

```
bool FWallClockMusicClockDriver::RefreshCurrentSongPos()
```

[Разбор связанной реализации](symbols-0658.md#sym-657744)

<a id="sym-657754"></a>

## FWallClockMusicClockDriver::OnStart

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 18 · prototype

```
void FWallClockMusicClockDriver::OnStart()
```

[Разбор связанной реализации](symbols-0658.md#sym-657745)

<a id="sym-657755"></a>

## FWallClockMusicClockDriver::OnPause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 19 · prototype

```
void FWallClockMusicClockDriver::OnPause()
```

[Разбор связанной реализации](symbols-0658.md#sym-657746)

<a id="sym-657756"></a>

## FWallClockMusicClockDriver::OnContinue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 20 · prototype

```
void FWallClockMusicClockDriver::OnContinue()
```

[Разбор связанной реализации](symbols-0658.md#sym-657747)

<a id="sym-657757"></a>

## FWallClockMusicClockDriver::OnStop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 21 · function

```
void FWallClockMusicClockDriver::OnStop()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-657758"></a>

## FWallClockMusicClockDriver::GetCurrentSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 22 · prototype

```
const ISongMapEvaluator * FWallClockMusicClockDriver::GetCurrentSongMapEvaluator() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657748)

<a id="sym-657759"></a>

## FWallClockMusicClockDriver::LoopedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 24 · function

```
bool FWallClockMusicClockDriver::LoopedThisFrame(ECalibratedMusicTimebase Timebase) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-657760"></a>

## FWallClockMusicClockDriver::SeekedThisFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 25 · function

```
bool FWallClockMusicClockDriver::SeekedThisFrame(ECalibratedMusicTimebase Timebase) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-657761"></a>

## FWallClockMusicClockDriver::GetDisplayName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Components/WallClockMusicClockDriver.h, строка 28 · prototype

```
FString FWallClockMusicClockDriver::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0658.md#sym-657749)

<a id="sym-657762"></a>

## HarmonixMetasound::FFusionSyncLink::FFusionSyncLink

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 22 · function

```
HarmonixMetasound::FFusionSyncLink::FFusionSyncLink()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-657763"></a>

## HarmonixMetasound::FFusionSyncLink::~FFusionSyncLink

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 25 · function

```
HarmonixMetasound::FFusionSyncLink::~FFusionSyncLink()
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Task.Wait()
```

<a id="sym-657764"></a>

## HarmonixMetasound::FFusionSyncLink::KickAsyncRender

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 33 · function

```
void HarmonixMetasound::FFusionSyncLink::KickAsyncRender(FRenderFunction && InRenderFunction)
```

AST · строки 33–36

```
35 Записывает в Task значение UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(InRenderFunction), LowLevelTasks::ETaskPriority::High)
```

<a id="sym-657765"></a>

## HarmonixMetasound::FFusionSyncLink::GetTask

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 42 · function

```
UE::Tasks::FTask HarmonixMetasound::FFusionSyncLink::GetTask() const
```

AST · строки 42–45

```
44 Возвращает Task
```

<a id="sym-657766"></a>

## HarmonixMetasound::FFusionSyncLink::PostExecute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 53 · function

```
void HarmonixMetasound::FFusionSyncLink::PostExecute()
```

AST · строки 53–61

```
55 Если (!Task.IsCompleted())
57   Вызывает UE_LOGF(LogFusionAsync, Warning, "Fusion Async Render: Task created, but was never checked for completion. This probably means you are missing a Fusion Synchronizer Node!")
58   Вызывает Task.Wait()
60 Записывает в Task значение {}
```

<a id="sym-657767"></a>

## HarmonixMetasound::FFusionSyncLink::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/FusionSyncLink.h, строка 66 · function

```
void HarmonixMetasound::FFusionSyncLink::Reset()
```

AST · строки 66–73

```
68 Если (!Task.IsCompleted())
70   Вызывает Task.Wait()
72 Записывает в Task значение {}
```

<a id="sym-657768"></a>

## UHarmonixMetasoundMusicAsset::AssetIsMissingHarmoixMusicInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMetasoundMusicAsset.cpp, строка 9 · function

```
bool UHarmonixMetasoundMusicAsset::AssetIsMissingHarmoixMusicInterface(const FAssetData & AssetData)
```

AST · строки 9–18

```
11 Ветка препроцессора — #if WITH_EDITORONLY_DATA
12   Объявляет — bool GotDocInfo = false;
13   Объявляет — Metasound::Frontend::FMetaSoundClassInfo ClassInfo(AssetData);
14   Возвращает !ClassInfo.InheritsInterface(HarmonixMetasound::MusicAssetInterface::FrontendVersion.Name)
15   Ветка препроцессора — #else
16     Возвращает false
```

<a id="sym-657769"></a>

## UHarmonixMusicAsset::CreateFrameBasedMusicMap

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicAsset.cpp, строка 10 · function

```
void UHarmonixMusicAsset::CreateFrameBasedMusicMap(UFrameBasedMusicMap * Map) const
```

AST · строки 10–19

```
12 Если (!MidiSongMap)
14   Завершает вызов без значения
17 Вызывает check(MidiSongMap->GetSongMaps())
18 Вызывает MidiSongMap->GetSongMaps()->FillInFrameBasedMusicMap(Map)
```

<a id="sym-657770"></a>

## UHarmonixMusicAsset::GatherMarkers

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicAsset.cpp, строка 21 · function

```
FMarkerProviderResults UHarmonixMusicAsset::GatherMarkers(const UFrameBasedMusicMap * Map) const
```

AST · строки 21–28

```
23 Если (!MidiSongMap)
25   Возвращает FMarkerProviderResults()
27 Возвращает MidiSongMap->GatherMarkers(Map)
```

<a id="sym-657771"></a>

## UHarmonixMusicAsset::PrepareToPlay_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicAsset.cpp, строка 30 · function

```
FMusicHandle UHarmonixMusicAsset::PrepareToPlay_Internal(UObject * PlaybackContext,UAudioComponent * OnComponent,float FromSeconds,bool IsAudition)
```

AST · строки 30–34

```
32 Объявляет — UHarmonixMusicHandle* MusicHandle = UHarmonixMusicHandle::Instantiate(this, PlaybackContext, OnComponent, FromSeconds, IsAudition);
33 Возвращает MusicHandle
```

<a id="sym-657772"></a>

## UHarmonixMusicAsset::Play_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicAsset.cpp, строка 36 · function

```
FMusicHandle UHarmonixMusicAsset::Play_Internal(UObject * PlaybackContext,UAudioComponent * OnComponent,float FromSeconds,bool IsAudition)
```

AST · строки 36–44

```
38 Объявляет — FMusicHandle MusicHandle = PrepareToPlay(PlaybackContext, OnComponent, FromSeconds, IsAudition);
39 Если (MusicHandle)
41   Вызывает MusicHandle->Play()
43 Возвращает MusicHandle
```

<a id="sym-657773"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 13 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixMusicHandle,Log,All)
```

Границы Ctags · строки 13–69

```
17 Вызывает check(PlaybackContext)
18 Вызывает check(!OnComponent || PlaybackContext->GetWorld() == OnComponent->GetWorld())
21 Если (!ensureAlwaysMsgf(Asset->GetMetaSoundSource(), TEXT("Attempt to instantiate a HarmonixMusicHandle for a HarmonixMusicAsset that has no MetaSound failed.")))
23   Возвращает nullptr
26 Объявляет — UWorld* World = PlaybackContext->GetWorld();
28 Объявляет — UHarmonixMusicHandle* TheHandle = NewObject<UHarmonixMusicHandle>(World, NAME_None, RF_Transient);
29 Записывает в TheHandle->PlayingAsset значение Asset
32 Если (!OnComponent)
34   Записывает в TheHandle->AudioComponent значение NewObject<UAudioComponent>(World, NAME_None, EObjectFlags::RF_Transient)
35   Если (!TheHandle->AudioComponent)
37     Возвращает nullptr
39   Записывает в TheHandle->AudioComponent->bAllowSpatialization значение false
41 Иначе
43   Записывает в TheHandle->AudioComponent значение OnComponent
44   Вызывает TheHandle->AudioComponent->Stop()
46 Если (bIsAudition)
48   Вызывает TheHandle->AudioComponent->SetUISound(true)
51 Записывает в TheHandle->AudioComponent->Sound значение Asset->GetMetaSoundSource()
52 Вызывает TheHandle->AudioComponent->Play()
55 Записывает в TheHandle->MusicClockComponent значение NewObject<UMusicClockComponent>(World, NAME_None, RF_Transient)
56 Записывает в TheHandle->MusicClockComponent->MetasoundOutputName значение HarmonixMetasound::MusicAssetInterface::MidiClockOut.Resolve()
57 Вызывает TheHandle->MusicClockComponent->ConnectToMetasoundOnAudioComponent(TheHandle->AudioComponent)
58 Вызывает TheHandle->MusicClockComponent->Start()
66 Записывает в TheHandle->CurrentTransportState значение EMusicHanldeTransportState::ReadyToPlay
68 Возвращает TheHandle
```

<a id="sym-657774"></a>

## UHarmonixMusicHandle::IsValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 71 · function

```
bool UHarmonixMusicHandle::IsValid() const
```

AST · строки 71–81

```
73 Если (PlayingAsset && AudioComponent)
75   Если (!bHasStarted || (bHasStarted && AudioComponent->GetPlayState() != EAudioComponentPlayState::Stopped))
77     Возвращает true
80 Возвращает false
```

<a id="sym-657775"></a>

## UHarmonixMusicHandle::Play

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 83 · function

```
bool UHarmonixMusicHandle::Play(float FromSeconds)
```

AST · строки 83–100

```
85 Объявляет — using namespace HarmonixMetasound::MusicAssetInterface;
87 Если (!AudioComponent || !MusicClockComponent)
89   Возвращает false
92 Объявляет — FAudioParameter SeekTargetSeconds(SeekTargetSecondsIn.Resolve(), FromSeconds);
93 Вызывает AudioComponent->Activate()
94 Вызывает AudioComponent->SetParameter(MoveTemp(SeekTargetSeconds))
95 Вызывает AudioComponent->SetTriggerParameter(SeekIn.Resolve())
96 Вызывает AudioComponent->SetTriggerParameter(PlayIn.Resolve())
97 Вызывает MusicClockComponent->Start()
98 Записывает в CurrentTransportState значение EMusicHanldeTransportState::Playing
99 Возвращает true
```

<a id="sym-657776"></a>

## UHarmonixMusicHandle::Tick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 102 · function

```
void UHarmonixMusicHandle::Tick(float DeltaSeconds)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-657777"></a>

## UHarmonixMusicHandle::Pause

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 107 · function

```
void UHarmonixMusicHandle::Pause()
```

AST · строки 107–112

```
109 Объявляет — using namespace HarmonixMetasound::MusicAssetInterface;
110 Вызывает AudioComponent->SetTriggerParameter(PauseIn.Resolve())
111 Записывает в CurrentTransportState значение EMusicHanldeTransportState::Paused
```

<a id="sym-657778"></a>

## UHarmonixMusicHandle::Continue

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 114 · function

```
void UHarmonixMusicHandle::Continue()
```

AST · строки 114–119

```
116 Объявляет — using namespace HarmonixMetasound::MusicAssetInterface;
117 Вызывает AudioComponent->SetTriggerParameter(ContinueIn.Resolve())
118 Записывает в CurrentTransportState значение EMusicHanldeTransportState::Playing
```

<a id="sym-657779"></a>

## UHarmonixMusicHandle::Stop_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 121 · function

```
void UHarmonixMusicHandle::Stop_Internal()
```

AST · строки 121–137

```
123 Объявляет — using namespace HarmonixMetasound::MusicAssetInterface;
124 Если (MusicClockComponent)
126   Вызывает MusicClockComponent->Stop()
127   Записывает в MusicClockComponent значение nullptr
129 Если (AudioComponent)
131   Вызывает AudioComponent->SetTriggerParameter(StopIn.Resolve())
132   Вызывает AudioComponent->Deactivate()
133   Записывает в AudioComponent значение nullptr
135 Записывает в PlayingAsset значение nullptr
136 Записывает в CurrentTransportState значение EMusicHanldeTransportState::Stale
```

<a id="sym-657780"></a>

## UHarmonixMusicHandle::Kill_Internal

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 139 · function

```
void UHarmonixMusicHandle::Kill_Internal()
```

AST · строки 139–155

```
141 Объявляет — using namespace HarmonixMetasound::MusicAssetInterface;
142 Если (MusicClockComponent)
144   Вызывает MusicClockComponent->Stop()
145   Записывает в MusicClockComponent значение nullptr
147 Если (AudioComponent)
149   Вызывает AudioComponent->SetTriggerParameter(KillIn.Resolve())
150   Вызывает AudioComponent->Deactivate()
151   Записывает в AudioComponent значение nullptr
153 Записывает в PlayingAsset значение nullptr
154 Записывает в CurrentTransportState значение EMusicHanldeTransportState::Stale
```

<a id="sym-657781"></a>

## UHarmonixMusicHandle::IsUsingAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 157 · function

```
bool UHarmonixMusicHandle::IsUsingAsset(const UObject * Asset) const
```

AST · строки 157–160

```
159 Возвращает IsValid() && PlayingAsset == Asset
```

<a id="sym-657782"></a>

## UHarmonixMusicHandle::GetMusicClockSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixMusicHandle.cpp, строка 162 · function

```
TScriptInterface<IMusicEnvironmentClockSource> UHarmonixMusicHandle::GetMusicClockSource()
```

AST · строки 162–165

```
164 Возвращает MusicClockComponent
```

<a id="sym-657783"></a>

## HarmonixWaveMusicAsset::GetOutputFormatFromChannelCount

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 28 · function

```
EMetaSoundOutputAudioFormat HarmonixWaveMusicAsset::GetOutputFormatFromChannelCount(int32 NumChannels)
```

AST · строки 28–39

```
30 Выбор ветви — switch (NumChannels)
32   Ветка 1
32     Возвращает EMetaSoundOutputAudioFormat::Mono
33   Ветка 2
33     Возвращает EMetaSoundOutputAudioFormat::Stereo
34   Ветка 4
34     Возвращает EMetaSoundOutputAudioFormat::Quad
35   Ветка 6
35     Возвращает EMetaSoundOutputAudioFormat::FiveDotOne
36   Ветка 8
36     Возвращает EMetaSoundOutputAudioFormat::SevenDotOne
38 Возвращает EMetaSoundOutputAudioFormat::Mono
```

<a id="sym-657784"></a>

## HarmonixWaveMusicAsset::MakeBuilder

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 41 · function

```
UMetaSoundSourceBuilder * HarmonixWaveMusicAsset::MakeBuilder(FMetaSoundBuilderNodeOutputHandle & OnPlayNodeOutput,FMetaSoundBuilderNodeInputHandle & OnFinishedNodeInput,TArray<FMetaSoundBuilderNodeInputHandle> & AudioOutNodeInputs,int32 NumChannels)
```

AST · строки 41–61

```
46 Объявляет — UMetaSoundBuilderSubsystem* MetaSoundBuilderSubsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>();
47 Если (!MetaSoundBuilderSubsystem)
49   Возвращает nullptr
51 Объявляет — EMetaSoundBuilderResult Result;
52 Объявляет — EMetaSoundOutputAudioFormat OutFormat = GetOutputFormatFromChannelCount(NumChannels);
53 Объявляет — UMetaSoundSourceBuilder* SourceBuilder = MetaSoundBuilderSubsystem->CreateSourceBuilder(BuilderName, OnPlayNodeOutput, OnFinishedNodeInput, AudioOutNodeInputs, Result, OutFormat, true);
54 Вызывает check(AudioOutNodeInputs.Num() == NumChannels)
55 Если (!ensureMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Unable to create the metasound source builder for the WaveMusicAssetBuilder!")))
57   Возвращает nullptr
59 Вызывает MetaSoundBuilderSubsystem->RegisterSourceBuilder(BuilderName, SourceBuilder)
60 Возвращает SourceBuilder
```

<a id="sym-657785"></a>

## HarmonixWaveMusicAsset::DestroyBuilder

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 63 · function

```
void HarmonixWaveMusicAsset::DestroyBuilder()
```

AST · строки 63–70

```
65 Объявляет — UMetaSoundBuilderSubsystem* MetaSoundBuilderSubsystem = GEngine->GetEngineSubsystem<UMetaSoundBuilderSubsystem>();
66 Если (MetaSoundBuilderSubsystem)
68   Вызывает MetaSoundBuilderSubsystem->UnregisterSourceBuilder(BuilderName)
```

<a id="sym-657786"></a>

## HarmonixWaveMusicAsset::MakeMetasoundStandardNode

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 72 · function

```
FMetaSoundNodeHandle HarmonixWaveMusicAsset::MakeMetasoundStandardNode(UMetaSoundSourceBuilder * Builder,const FName & Namespace,const TCHAR * Name,const TCHAR * Varient,EMetaSoundBuilderResult & Result)
```

AST · строки 72–76

```
74 Объявляет — Metasound::FNodeClassName ClassName = { Namespace, Name, Varient };
75 Возвращает Builder->AddNodeByClassName(ClassName, Result)
```

<a id="sym-657787"></a>

## HarmonixWaveMusicAsset::MakeAppropriateWavePlayerNode

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 78 · function

```
FMetaSoundNodeHandle HarmonixWaveMusicAsset::MakeAppropriateWavePlayerNode(UMetaSoundSourceBuilder * Builder,int32 NumChannels)
```

AST · строки 78–111

```
80 Объявляет — FMetaSoundNodeHandle RetVal;
81 Объявляет — EMetaSoundOutputAudioFormat Format = GetOutputFormatFromChannelCount(NumChannels);
82 Объявляет — const FName* Varient = nullptr;
83 Выбор ветви — switch (Format)
85   Ветка EMetaSoundOutputAudioFormat::Mono
86     Записывает в Varient значение &Metasound::EngineNodes::MonoVariant
87     Выходит из ближайшего цикла или switch — break;
88   Ветка EMetaSoundOutputAudioFormat::Stereo
89     Записывает в Varient значение &Metasound::EngineNodes::StereoVariant
90     Выходит из ближайшего цикла или switch — break;
91   Ветка EMetaSoundOutputAudioFormat::Quad
92     Записывает в Varient значение &Metasound::EngineNodes::QuadVariant
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EMetaSoundOutputAudioFormat::FiveDotOne
95     Записывает в Varient значение &Metasound::EngineNodes::FiveDotOneVariant
96     Выходит из ближайшего цикла или switch — break;
97   Ветка EMetaSoundOutputAudioFormat::SevenDotOne
98     Записывает в Varient значение &Metasound::EngineNodes::SevenDotOneVariant
99     Выходит из ближайшего цикла или switch — break;
100   Ветка default
101     Возвращает RetVal
104 Объявляет — EMetaSoundBuilderResult Result;
105 Записывает в RetVal значение MakeMetasoundStandardNode(Builder, Metasound::EngineNodes::Namespace, TEXT("Wave Player"), *Varient->ToString(), Result)
106 Если (!ensureAlwaysMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Unable to add Wave Player - %s node"), *Varient->ToString()))
108   Вызывает check(!RetVal.IsSet())
110 Возвращает RetVal
```

<a id="sym-657788"></a>

## HarmonixWaveMusicAsset::GetChannelName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 126 · function

```
const TCHAR * HarmonixWaveMusicAsset::GetChannelName(int32 ChannelIndex,int32 TotalChannels)
```

AST · строки 126–131

```
128 Вызывает check(ChannelIndex >= 0 && ChannelIndex < 8)
129 Вызывает check(TotalChannels > 0 && TotalChannels < 9)
130 Возвращает kChannelNames[TotalChannels][ChannelIndex]
```

<a id="sym-657789"></a>

## HarmonixWaveMusicAsset::ConnectAudioOutput

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 133 · function

```
bool HarmonixWaveMusicAsset::ConnectAudioOutput(UMetaSoundSourceBuilder * Builder,FMetaSoundNodeHandle WavePlayer,TArray<FMetaSoundBuilderNodeInputHandle> & AudioOutNodeInputs)
```

AST · строки 133–145

```
135 Объявляет — EMetaSoundBuilderResult Result;
136 Цикл — for (int32 Ch = 0; Ch < AudioOutNodeInputs.Num(); ++Ch)
138   Вызывает Builder->ConnectNodeToGraphOutput(WavePlayer, GetChannelName(Ch, AudioOutNodeInputs.Num()), AudioOutNodeInputs[Ch], Result)
139   Если (!ensureMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Unable to conect node output WavePlayer:%s to Graph Output!"), GetChannelName(Ch, AudioOutNodeInputs.Num())))
141     Возвращает false
144 Возвращает true
```

<a id="sym-657790"></a>

## UHarmonixWaveMusicAsset::GetSongLengthSeconds

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 148 · function

```
float UHarmonixWaveMusicAsset::GetSongLengthSeconds() const
```

Возвращает результат WaveFile->GetDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает WaveFile->GetDuration()
```

<a id="sym-657791"></a>

## UHarmonixWaveMusicAsset::PostEditChangeProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 154 · function

```
void UHarmonixWaveMusicAsset::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Выполняет присваивание CachedMetasound из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в CachedMetasound значение nullptr
```

<a id="sym-657792"></a>

## UHarmonixWaveMusicAsset::GetMetaSoundSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/HarmonixWaveMusicAsset.cpp, строка 204 · function

```
UMetaSoundSource * UHarmonixWaveMusicAsset::GetMetaSoundSource()
```

AST с фрагментами · строки 204–284

```
206 Объявляет — using namespace HarmonixMetasound::Nodes;
207 Объявляет — using namespace HarmonixWaveMusicAsset;
209 Если (CachedMetasound)
211   Возвращает CachedMetasound
214 Если (!WaveFile)
216   Возвращает nullptr
219 Объявляет — EMetaSoundBuilderResult Result;
220 Объявляет — FMetaSoundBuilderNodeOutputHandle OnPlayNodeOutput;
221 Объявляет — FMetaSoundBuilderNodeInputHandle OnFinishedNodeInput;
222 Объявляет — TArray<FMetaSoundBuilderNodeInputHandle> AudioOutNodeInputs;
224 Объявляет — UMetaSoundSourceBuilder* SourceBuilder = MakeBuilder(OnPlayNodeOutput, OnFinishedNodeInput, AudioOutNodeInputs, WaveFile->NumChannels);
225 Если (!SourceBuilder)
225   Возвращает nullptr
227 Операция — ON_SCOPE_EXIT { DestroyBuilder(); }
230 Вызывает SourceBuilder->AddInterface(HarmonixMetasound::MusicAssetInterface::GetVersion().Name, Result)
231 Если (!ensureMsgf(Result == EMetaSoundBuilderResult::Succeeded, TEXT("Unable to add Harmonix Music Interface to the MetaSound!")))
233   Возвращает nullptr
237 Объявляет — FMetaSoundNodeHandle TriggerToTransport = ADD_HMX_NODE(TriggerToTransportNode);
238 Объявляет — FMetaSoundNodeHandle TransportToTrigger = ADD_HMX_NODE(TransportToTriggerNode);
239 Объявляет — FMetaSoundNodeHandle SecondsToMsMultiplier = ADD_MSS_NODE(Metasound::StandardNodes::Namespace, TEXT("Multiply"), TEXT("Float"));
240 Объявляет — FMetaSoundNodeHandle SeekTargetConverter = ADD_HMX_NODE(TimeMsToSeekTarget);
241 Объявляет — FMetaSoundNodeHandle AnyStop = ADD_MSS_NODE(TEXT("TriggerAny"), TEXT("Trigger Any (2)"), TEXT(""));
242 Объявляет — FMetaSoundNodeHandle WaveController = ADD_HMX_NODE(TransportWavePlayerControllerNode);
243 Объявляет — FMetaSoundNodeHandle MidiPlayer = ADD_HMX_NODE(MidiPlayerNode);
246 Объявляет — FMetaSoundNodeHandle WavePlayer = MakeAppropriateWavePlayerNode(SourceBuilder, WaveFile->NumChannels);
247 Если (!WavePlayer.IsSet())
247   Возвращает nullptr
249 Вызывает SET_NODE_INPUT(SecondsToMsMultiplier, TEXT("AdditionalOperands"), 1000.0f)
250 Вызывает SET_NODE_INPUT(WavePlayer, TEXT("Wave Asset"), (UObject*)WaveFile.Get())
251 Вызывает SET_NODE_INPUT(MidiPlayer, MidiPlayerNode::Inputs::MidiFileAssetName, (UObject*)MidiSongMap.Get())
253 Вызывает CONNECT_NODES(SecondsToMsMultiplier, TEXT("Out"), SeekTargetConverter, TimeMsToSeekTarget::Inputs::TimeMsName)
254 Вызывает CONNECT_NODES(SeekTargetConverter, TimeMsToSeekTarget::Outputs::SeekTargetName, TriggerToTransport, TriggerToTransportNode::Inputs::SeekDestinationName)
255 Вызывает CONNECT_NODES(TriggerToTransport, TriggerToTransportNode::Outputs::TransportName,TransportToTrigger, TransportToTriggerNode::Inputs::TransportName)
256 Вызывает CONNECT_NODES(TriggerToTransport, TriggerToTransportNode::Outputs::TransportName, WaveController, TransportWavePlayerControllerNode::Inputs::TransportName)
257 Вызывает CONNECT_NODES(TriggerToTransport, TriggerToTransportNode::Outputs::TransportName, MidiPlayer, MidiPlayerNode::Inputs::TransportName)
258 Вызывает CONNECT_NODES(TransportToTrigger, TransportToTriggerNode::Outputs::TransportStopName, AnyStop, TEXT("In 0"))
259 Вызывает CONNECT_NODES(TransportToTrigger, TransportToTriggerNode::Outputs::TransportKillName, AnyStop, TEXT("In 1"))
260 Вызывает CONNECT_NODES(WaveController, TransportWavePlayerControllerNode::Outputs::TransportPlayName, WavePlayer, TEXT("Play"))
261 Вызывает CONNECT_NODES(WaveController, TransportWavePlayerControllerNode::Outputs::TransportStopName, WavePlayer, TEXT("Stop"))
262 Вызывает CONNECT_NODES(WaveController, TransportWavePlayerControllerNode::Outputs::StartTimeName, WavePlayer, TEXT("Start Time"))
263 Вызывает CONNECT_NODES(MidiPlayer, MidiPlayerNode::Outputs::MidiClockName, WaveController, TransportWavePlayerControllerNode::Inputs::MidiClockName)
265 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::PlayIn, TriggerToTransport, TriggerToTransportNode::Inputs::TransportPlayName)
266 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::PauseIn, TriggerToTransport, TriggerToTransportNode::Inputs::TransportPauseName)
267 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::ContinueIn, TriggerToTransport, TriggerToTransportNode::Inputs::TransportContinueName)
268 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::StopIn, TriggerToTransport, TriggerToTransportNode::Inputs::TransportStopName)
269 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::KillIn, TriggerToTransport, TriggerToTransportNode::Inputs::TransportKillName)
270 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::SeekIn, TriggerToTransport, TriggerToTransportNode::Inputs::TriggerSeekName)
271 Вызывает CONNECT_GRAPH_IN_TO_NODE(HarmonixMetasound::MusicAssetInterface::SeekTargetSecondsIn, SecondsToMsMultiplier, TEXT("PrimaryOperand"))
273 Вызывает CONNECT_NODE_TO_GRAPH_OUT(AnyStop, TEXT("Out"), OnFinishedNodeInput)
274 Вызывает CONNECT_NODE_TO_NAMED_GRAPH_OUT(MidiPlayer, MidiPlayerNode::Outputs::MidiClockName, HarmonixMetasound::MusicAssetInterface::MidiClockOut)
277 Если (!ConnectAudioOutput(SourceBuilder, WavePlayer, AudioOutNodeInputs))
277   Возвращает nullptr
279 Объявляет — FString MetasoundName = FString::Format(TEXT("{0}_MetaSound"), {GetFName().ToString()});
280 Записывает в CachedMetasound значение Cast<UMetaSoundSource>(SourceBuilder->BuildNewMetaSound(*MetasoundName).GetObject())
281 Вызывает check(CachedMetasound)
283 Возвращает CachedMetasound
```

<a id="sym-657793"></a>

## HarmonixMetasound::FMidiAsset::FMidiAsset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiAsset.cpp, строка 13 · function

```
HarmonixMetasound::FMidiAsset::FMidiAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

AST · строки 13–23

```
15 Если (InInitData.IsValid())
17   Если (InInitData->CheckTypeCast<FMidiFileProxy>())
20     Записывает в MidiFileProxy значение MakeShared<FMidiFileProxy, ESPMode::ThreadSafe>(InInitData->GetAs<FMidiFileProxy>())
```

<a id="sym-657794"></a>

## HarmonixMetasound::FMidiAsset::IsMidiValid

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiAsset.cpp, строка 25 · function

```
bool HarmonixMetasound::FMidiAsset::IsMidiValid() const
```

Возвращает результат MidiFileProxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MidiFileProxy.IsValid()
```

<a id="sym-657795"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHarmonixMidiClock,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-657796"></a>

## HarmonixMetasound::FMidiClock::FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 42 · function

```
HarmonixMetasound::FMidiClock::FMidiClock(const FOperatorSettings & InSettings)
```

AST · строки 42–77

```
43 Инициализирует — : SongMapEvaluator(MakeShared<FSongMapsWithAlternateTempoSource>(MakeShared<FSongMaps>(120.0f, 4, 4))) , CurrentTempoInfoPointIndex(0) , CurrentTimeSignaturePointIndex(0) , TickResidualWhenDriven(0.0f) , BlockSize(InSettings.GetNumFramesPerBlock()) , CurrentBlockFrameIndex(0) , FirstTickProcessedThisBlock(-1) , LastProcessedMidiTick(-1) , NextMidiTickToProcess(0) , NextTempoMapTickToProcess(0) , SampleRate(InSettings.GetSampleRate()) , SampleCount(0) , FramesUntilNextProcess(0) , TransportAtBlockStart(EMusicPlayerTransportState::Invalid) , TransportAtBlockEnd(EMusicPlayerTransportState::Invalid) , SpeedAtBlockStart(0.0f) , SpeedAtBlockEnd(0.0f) , CurrentLocalSpeed(-1.0f) , TempoAtBlockStart(0.0f) , TempoAtBlockEnd(0.0f) , TimeSignatureAtBlockStart(FTimeSignature(0,1)) , TimeSignatureAtBlockEnd(FTimeSignature(0,1)) , NumTransportChangeInBlock(0) , NumSpeedChangeInBlock(0) , NumTempoChangeInBlock(0) , NumTimeSignatureChangeInBlock(0) , NextTempoChangeTick(std::numeric_limits<int32>::max()) , NextTimeSigChangeTick(std::numeric_limits<int32>::max()) , NextTempoOrTimeSigChangeTick(std::numeric_limits<int32>::max()) , FirstTickInLoop(-1) , LoopLengthTicks(0) , MidiDataChangedInBlock(false) , NeedsSeekToDrivingClock(false)
76 Пустое тело функции.
```

<a id="sym-657797"></a>

## HarmonixMetasound::FMidiClock::FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 79 · function

```
HarmonixMetasound::FMidiClock::FMidiClock(const FMidiClock & Other)
```

AST · строки 79–117

```
80 Инициализирует — : TSharedFromThis<FMidiClock, ESPMode::NotThreadSafe>(Other) , SongMapEvaluator(MakeShared<FSongMapsWithAlternateTempoSource>(Other.SongMapEvaluator)) , CurrentTempoInfoPointIndex(Other.CurrentTempoInfoPointIndex) , CurrentTimeSignaturePointIndex(Other.CurrentTimeSignaturePointIndex) , ExternalClockDriver(Other.ExternalClockDriver) , TickResidualWhenDriven(Other.TickResidualWhenDriven) , BlockSize(Other.BlockSize) , CurrentBlockFrameIndex(Other.CurrentBlockFrameIndex) , FirstTickProcessedThisBlock(Other.FirstTickProcessedThisBlock) , LastProcessedMidiTick(Other.LastProcessedMidiTick) , NextMidiTickToProcess(Other.NextMidiTickToProcess) , NextTempoMapTickToProcess(Other.NextTempoMapTickToProcess) , SampleRate(Other.SampleRate) , SampleCount(Other.SampleCount) , FramesUntilNextProcess(Other.FramesUntilNextProcess) , TransportAtBlockStart(Other.TransportAtBlockStart) , TransportAtBlockEnd(Other.TransportAtBlockEnd) , SpeedAtBlockStart(Other.SpeedAtBlockStart) , SpeedAtBlockEnd(Other.SpeedAtBlockEnd) , CurrentLocalSpeed(Other.CurrentLocalSpeed) , TempoAtBlockStart(Other.TempoAtBlockStart) , TempoAtBlockEnd(Other.TempoAtBlockEnd) , TimeSignatureAtBlockStart(Other.TimeSignatureAtBlockStart) , TimeSignatureAtBlockEnd(Other.TimeSignatureAtBlockEnd) , NumTransportChangeInBlock(Other.NumTransportChangeInBlock) , NumSpeedChangeInBlock(Other.NumSpeedChangeInBlock) , NumTempoChangeInBlock(Other.NumTempoChangeInBlock) , NumTimeSignatureChangeInBlock(Other.NumTimeSignatureChangeInBlock) , NextTempoChangeTick(Other.NextTempoChangeTick) , NextTimeSigChangeTick(Other.NextTimeSigChangeTick) , NextTempoOrTimeSigChangeTick(Other.NextTempoOrTimeSigChangeTick) , FirstTickInLoop(Other.FirstTickInLoop) , LoopLengthTicks(Other.LoopLengthTicks) , MidiDataChangedInBlock(Other.MidiDataChangedInBlock) , NeedsSeekToDrivingClock(Other.NeedsSeekToDrivingClock) , MidiClockEventsInBlock(Other.MidiClockEventsInBlock)
116 Пустое тело функции.
```

<a id="sym-657798"></a>

## HarmonixMetasound::FMidiClock::~FMidiClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 119 · function

```
HarmonixMetasound::FMidiClock::~FMidiClock()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-657799"></a>

## HarmonixMetasound::FMidiClock::operator =

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 123 · function

```
FMidiClock & HarmonixMetasound::FMidiClock::operator =(const FMidiClock & Other)
```

Границы Ctags · строки 123–164

```
125 Если (this != &Other)
127   Записывает в SongMapEvaluator значение Other.SongMapEvaluator
128   Записывает в CurrentTempoInfoPointIndex значение Other.CurrentTempoInfoPointIndex
129   Записывает в CurrentTimeSignaturePointIndex значение Other.CurrentTimeSignaturePointIndex
130   Записывает в ExternalClockDriver значение Other.ExternalClockDriver
131   Записывает в TickResidualWhenDriven значение Other.TickResidualWhenDriven
132   Записывает в BlockSize значение Other.BlockSize
133   Записывает в CurrentBlockFrameIndex значение Other.CurrentBlockFrameIndex
134   Записывает в FirstTickProcessedThisBlock значение Other.FirstTickProcessedThisBlock
135   Записывает в LastProcessedMidiTick значение Other.LastProcessedMidiTick
136   Записывает в NextMidiTickToProcess значение Other.NextMidiTickToProcess
137   Записывает в NextTempoMapTickToProcess значение Other.NextTempoMapTickToProcess
138   Записывает в SampleRate значение Other.SampleRate
139   Записывает в SampleCount значение Other.SampleCount
140   Записывает в FramesUntilNextProcess значение Other.FramesUntilNextProcess
141   Записывает в TransportAtBlockStart значение Other.TransportAtBlockStart
142   Записывает в TransportAtBlockEnd значение Other.TransportAtBlockEnd
143   Записывает в SpeedAtBlockStart значение Other.SpeedAtBlockStart
144   Записывает в SpeedAtBlockEnd значение Other.SpeedAtBlockEnd
145   Записывает в CurrentLocalSpeed значение Other.CurrentLocalSpeed
146   Записывает в TempoAtBlockStart значение Other.TempoAtBlockStart
147   Записывает в TempoAtBlockEnd значение Other.TempoAtBlockEnd
148   Записывает в TimeSignatureAtBlockStart значение Other.TimeSignatureAtBlockStart
149   Записывает в TimeSignatureAtBlockEnd значение Other.TimeSignatureAtBlockEnd
150   Записывает в NumTransportChangeInBlock значение Other.NumTransportChangeInBlock
151   Записывает в NumSpeedChangeInBlock значение Other.NumSpeedChangeInBlock
152   Записывает в NumTempoChangeInBlock значение Other.NumTempoChangeInBlock
153   Записывает в NextTempoChangeTick значение Other.NextTempoChangeTick
154   Записывает в NextTimeSigChangeTick значение Other.NextTimeSigChangeTick
155   Записывает в NextTempoOrTimeSigChangeTick значение Other.NextTempoOrTimeSigChangeTick
156   Записывает в FirstTickInLoop значение Other.FirstTickInLoop
157   Записывает в LoopLengthTicks значение Other.LoopLengthTicks
158   Записывает в MidiDataChangedInBlock значение Other.MidiDataChangedInBlock
159   Записывает в NeedsSeekToDrivingClock значение Other.NeedsSeekToDrivingClock
160   Записывает в MidiClockEventsInBlock значение Other.MidiClockEventsInBlock
163 Возвращает *this
```

<a id="sym-657800"></a>

## HarmonixMetasound::FMidiClock::AttachToSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 166 · function

```
void HarmonixMetasound::FMidiClock::AttachToSongMapEvaluator(TSharedPtr<ISongMapEvaluator> SongMaps,bool ResetToStart)
```

AST · строки 166–190

```
168 Записывает в MidiDataChangedInBlock значение true
169 Если (!SongMaps)
171   Записывает в SongMaps значение MakeShared<FSongMaps>(TempoAtBlockEnd, TimeSignatureAtBlockEnd.Numerator, TimeSignatureAtBlockEnd.Denominator)
174 Если (ExternalClockDriver)
177   Вызывает RebuildSongMapEvaluator(ExternalClockDriver->SongMapEvaluator->GetSongMapsWithTempoMap(), SongMaps)
179 Иначе
182   Вызывает RebuildSongMapEvaluator(SongMaps, SongMaps)
185 Если (ResetToStart)
187   Вызывает SeekTo(CurrentBlockFrameIndex, 0, 0)
189 Вызывает PostTempoOrTimeSignatureEventsIfNeeded()
```

<a id="sym-657801"></a>

## HarmonixMetasound::FMidiClock::SongMapsChanged

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 192 · function

```
void HarmonixMetasound::FMidiClock::SongMapsChanged()
```

AST · строки 192–196

```
194 Записывает в MidiDataChangedInBlock значение true
195 Вызывает PostTempoOrTimeSignatureEventsIfNeeded()
```

<a id="sym-657802"></a>

## HarmonixMetasound::FMidiClock::DetachFromSongMaps

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 198 · function

```
void HarmonixMetasound::FMidiClock::DetachFromSongMaps()
```

Передаёт управление AttachToSongMapEvaluator с аргументами nullptr, false. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает AttachToSongMapEvaluator(nullptr, false)
```

<a id="sym-657803"></a>

## HarmonixMetasound::FMidiClock::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 203 · function

```
void HarmonixMetasound::FMidiClock::Reset(const FOperatorSettings & InSettings)
```

AST · строки 203–239

```
205 Записывает в SongMapEvaluator значение MakeShared<FSongMapsWithAlternateTempoSource>(MakeShared<FSongMaps>(120.0f, 4, 4))
206 Записывает в CurrentTempoInfoPointIndex значение 0
207 Записывает в CurrentTimeSignaturePointIndex значение 0
208 Записывает в TickResidualWhenDriven значение 0.0f
209 Записывает в BlockSize значение InSettings.GetNumFramesPerBlock()
210 Записывает в CurrentBlockFrameIndex значение 0
211 Записывает в FirstTickProcessedThisBlock значение -1
212 Записывает в LastProcessedMidiTick значение -1
213 Записывает в NextMidiTickToProcess значение 0
214 Записывает в NextTempoMapTickToProcess значение 0
215 Записывает в SampleRate значение InSettings.GetSampleRate()
216 Записывает в SampleCount значение 0
217 Записывает в FramesUntilNextProcess значение 0
218 Записывает в TransportAtBlockStart значение EMusicPlayerTransportState::Invalid
219 Записывает в TransportAtBlockEnd значение EMusicPlayerTransportState::Invalid
220 Записывает в SpeedAtBlockStart значение 0.0f
221 Записывает в SpeedAtBlockEnd значение 0.0f
222 Записывает в CurrentLocalSpeed значение -1.0f
223 Записывает в TempoAtBlockStart значение 0.0f
224 Записывает в TempoAtBlockEnd значение 0.0f
225 Записывает в TimeSignatureAtBlockStart значение FTimeSignature(0, 1)
226 Записывает в TimeSignatureAtBlockEnd значение FTimeSignature(0, 1)
227 Записывает в NumTransportChangeInBlock значение 0
228 Записывает в NumSpeedChangeInBlock значение 0
229 Записывает в NumTempoChangeInBlock значение 0
230 Записывает в NumTimeSignatureChangeInBlock значение 0
231 Записывает в NextTempoChangeTick значение std::numeric_limits<int32>::max()
232 Записывает в NextTimeSigChangeTick значение std::numeric_limits<int32>::max()
233 Записывает в NextTempoOrTimeSigChangeTick значение std::numeric_limits<int32>::max()
234 Записывает в FirstTickInLoop значение -1
235 Записывает в LoopLengthTicks значение 0
236 Записывает в MidiDataChangedInBlock значение false
237 Записывает в NeedsSeekToDrivingClock значение false
238 Вызывает MidiClockEventsInBlock.Reset()
```

<a id="sym-657804"></a>

## HarmonixMetasound::FMidiClock::SetDrivingClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 241 · function

```
void HarmonixMetasound::FMidiClock::SetDrivingClock(FConstSharedMidiClockPtr NewExternalClockDriver)
```

AST · строки 241–251

```
243 Записывает в MidiDataChangedInBlock значение true
244 Записывает в ExternalClockDriver значение NewExternalClockDriver
245 Записывает в TickResidualWhenDriven значение 0.0f
246 Записывает в NeedsSeekToDrivingClock значение true
247 Вызывает RebuildSongMapEvaluator(ExternalClockDriver ? ExternalClockDriver->SongMapEvaluator->GetSongMapsWithTempoMap() : SongMapEvaluator->GetSongMapsWithOtherMaps(), SongMapEvaluator->GetSongMapsWithOtherMaps())
```

<a id="sym-657805"></a>

## HarmonixMetasound::FMidiClock::PrepareBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 253 · function

```
void HarmonixMetasound::FMidiClock::PrepareBlock()
```

AST · строки 253–279

```
255 Записывает в FirstTickProcessedThisBlock значение -1
257 Записывает в NumTransportChangeInBlock значение 0
258 Записывает в TransportAtBlockStart значение TransportAtBlockEnd
260 Записывает в NumSpeedChangeInBlock значение 0
261 Записывает в SpeedAtBlockStart значение SpeedAtBlockEnd
263 Записывает в NumTempoChangeInBlock значение 0
264 Записывает в TempoAtBlockStart значение TempoAtBlockEnd
266 Записывает в NumTimeSignatureChangeInBlock значение 0
267 Записывает в TimeSignatureAtBlockStart значение TimeSignatureAtBlockEnd
269 Записывает в CurrentBlockFrameIndex значение 0
271 Записывает в MidiDataChangedInBlock значение false
273 Вызывает MidiClockEventsInBlock.Reset()
275 Если (ExternalClockDriver && ExternalClockDriver->MidiDataChangedInBlock)
277   Вызывает RebuildSongMapEvaluator(ExternalClockDriver->SongMapEvaluator->GetSongMapsWithTempoMap(), SongMapEvaluator->GetSongMapsWithOtherMaps())
```

<a id="sym-657806"></a>

## HarmonixMetasound::FMidiClock::SetTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 281 · function

```
void HarmonixMetasound::FMidiClock::SetTransportState(int32 BlockFrameIndex,EMusicPlayerTransportState TransportState)
```

Передаёт управление AddTransportStateChangeToBlock с аргументами BlockFrameIndex, TransportState. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает AddTransportStateChangeToBlock(BlockFrameIndex, TransportState)
```

<a id="sym-657807"></a>

## HarmonixMetasound::FMidiClock::SetSpeed

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 286 · function

```
void HarmonixMetasound::FMidiClock::SetSpeed(int32 BlockFrameIndex,float Speed)
```

AST · строки 286–290

```
288 Записывает в CurrentLocalSpeed значение Speed
289 Вызывает AddSpeedChangeToBlock(BlockFrameIndex, Speed, true)
```

<a id="sym-657808"></a>

## HarmonixMetasound::FMidiClock::SetTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 292 · function

```
void HarmonixMetasound::FMidiClock::SetTempo(int32 BlockFrameIndex,int32 Tick,float Bpm,int32 TempoMapTick)
```

Передаёт управление AddTempoChangeToBlock с аргументами BlockFrameIndex, Tick, Bpm, TempoMapTick. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает AddTempoChangeToBlock(BlockFrameIndex, Tick, Bpm, TempoMapTick)
```

<a id="sym-657809"></a>

## HarmonixMetasound::HarmonixMetasound::FMidiClock::SetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 297 · function

```
void HarmonixMetasound::HarmonixMetasound::FMidiClock::SetTimeSignature(int32 BlockFrameIndex,int32 Tick,const FTimeSignature & TimeSignature,int32 TempoMapTick)
```

Передаёт управление AddTimeSignatureChangeToBlock с аргументами BlockFrameIndex, Tick, TimeSignature, TempoMapTick. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 297–300

```
299 Вызывает AddTimeSignatureChangeToBlock(BlockFrameIndex, Tick, TimeSignature, TempoMapTick)
```

<a id="sym-657810"></a>

## HarmonixMetasound::FMidiClock::SeekTo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 302 · function

```
void HarmonixMetasound::FMidiClock::SeekTo(int32 BlockFrameIndex,const FMusicSeekTarget & InTarget)
```

AST · строки 302–319

```
304 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
306 Объявляет — int32 Tick = 0;
307 Выбор ветви — switch (InTarget.Type)
309   Ветка ESeekPointType::BarBeat
310     Записывает в Tick значение SongMapEvaluator->MusicTimestampToTick(InTarget.BarBeat)
311     Выходит из ближайшего цикла или switch — break;
312   Ветка default
313   Ветка ESeekPointType::Millisecond
314     Записывает в Tick значение SongMapEvaluator->MsToTick(InTarget.Ms)
315     Выходит из ближайшего цикла или switch — break;
318 Вызывает SeekTo(BlockFrameIndex, Tick, NextTempoMapTickToProcess)
```

<a id="sym-657811"></a>

## HarmonixMetasound::FMidiClock::SeekTo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 321 · function

```
void HarmonixMetasound::FMidiClock::SeekTo(int32 BlockFrameIndex,int32 Tick,int32 TempoMapTick)
```

AST · строки 321–328

```
323 Если (NextMidiTickToProcess != Tick)
325   Вызывает AddSeekToBlock(BlockFrameIndex, Tick, TempoMapTick)
326   Записывает в SampleCount значение FMath::Max<FSampleCount>(FSampleCount(SongMapEvaluator->TickToMs(NextMidiTickToProcess) / 1000.0f * SampleRate), 0)
```

<a id="sym-657812"></a>

## HarmonixMetasound::FMidiClock::AddTransientLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 330 · function

```
void HarmonixMetasound::FMidiClock::AddTransientLoop(int32 BlockFrameIndex,int32 NewFirstTickInLoop,int32 NewLoopLengthTicks)
```

Передаёт управление AddLoopToBlock с аргументами BlockFrameIndex, NewFirstTickInLoop, NewLoopLengthTicks, NextTempoMapTickToProcess. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает AddLoopToBlock(BlockFrameIndex, NewFirstTickInLoop, NewLoopLengthTicks, NextTempoMapTickToProcess)
```

<a id="sym-657813"></a>

## HarmonixMetasound::FMidiClock::SetupPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 335 · function

```
void HarmonixMetasound::FMidiClock::SetupPersistentLoop(int32 NewFirstTickInLoop,int32 NewLoopLengthTicks)
```

AST · строки 335–342

```
337 Если (ensureAlwaysMsgf(NewLoopLengthTicks > (Harmonix::Midi::Constants::GTicksPerQuarterNoteInt / 4), TEXT("For performance reasons, Midi Clock loops must be at least a 1/16th note long!")))
339   Записывает в FirstTickInLoop значение NewFirstTickInLoop
340   Записывает в LoopLengthTicks значение NewLoopLengthTicks
```

<a id="sym-657814"></a>

## HarmonixMetasound::FMidiClock::ClearPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 344 · function

```
void HarmonixMetasound::FMidiClock::ClearPersistentLoop()
```

AST · строки 344–348

```
346 Записывает в FirstTickInLoop значение -1
347 Записывает в LoopLengthTicks значение 0
```

<a id="sym-657815"></a>

## HarmonixMetasound::FMidiClock::HasPersistentLoop

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 350 · function

```
bool HarmonixMetasound::FMidiClock::HasPersistentLoop() const
```

AST · строки 350–353

```
352 Возвращает FirstTickInLoop != -1 && LoopLengthTicks > 0
```

<a id="sym-657816"></a>

## HarmonixMetasound::FMidiClock::GetLoopStartMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 355 · function

```
float HarmonixMetasound::FMidiClock::GetLoopStartMs() const
```

AST · строки 355–363

```
357 Если (!HasPersistentLoop() || FirstTickInLoop <= 0)
359   Возвращает 0.0f
362 Возвращает SongMapEvaluator->TickToMs(FirstTickInLoop)
```

<a id="sym-657817"></a>

## HarmonixMetasound::FMidiClock::GetLoopEndMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 365 · function

```
float HarmonixMetasound::FMidiClock::GetLoopEndMs() const
```

AST · строки 365–373

```
367 Если (!HasPersistentLoop())
369   Возвращает 0.0f
372 Возвращает SongMapEvaluator->TickToMs(FirstTickInLoop + LoopLengthTicks)
```

<a id="sym-657818"></a>

## HarmonixMetasound::FMidiClock::GetLoopLengthMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 375 · function

```
float HarmonixMetasound::FMidiClock::GetLoopLengthMs() const
```

AST · строки 375–378

```
377 Возвращает GetLoopEndMs() - GetLoopStartMs()
```

<a id="sym-657819"></a>

## HarmonixMetasound::FMidiClock::Advance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 380 · function

```
void HarmonixMetasound::FMidiClock::Advance(const FMidiClock & DrivingClock,int32 StartFrame,int32 NumFrames)
```

AST · строки 380–414

```
382 Объявляет — int32 EndFrame = StartFrame + NumFrames;
383 Объявляет — const TArray<FMidiClockEvent>& ClockEvents = DrivingClock.GetMidiClockEventsInBlock();
384 Объявляет — int32 Index = Algo::LowerBoundBy(ClockEvents, StartFrame, &FMidiClockEvent::BlockFrameIndex);
385 Если (ClockEvents.IsValidIndex(0) && NeedsSeekToDrivingClock)
387   Записывает в NeedsSeekToDrivingClock значение false
388   Объявляет — int32 DrivingClocksTick = DrivingClock.GetNextTickToProcessAtBlockFrame(StartFrame);
389   Если (DrivingClocksTick >= 0)
391     Объявляет — int32 OurStartTick = DrivingClocksTick;
392     Если (!FMath::IsNearlyEqual(CurrentLocalSpeed, 1.0f, 0.0001))
394       Объявляет — float FractionalToTick = (float)OurStartTick * CurrentLocalSpeed;
395       Записывает в OurStartTick значение FMath::FloorToInt32(FractionalToTick)
396       Записывает в TickResidualWhenDriven значение FMath::Fractional(FractionalToTick)
398     Записывает в OurStartTick значение WrapTickIfLooping(OurStartTick)
399     Вызывает SeekTo(CurrentBlockFrameIndex, OurStartTick, DrivingClocksTick)
403 Цикл с условием — while (ClockEvents.IsValidIndex(Index))
405   Объявляет — const FMidiClockEvent& Event = ClockEvents[Index];
406   Если (Event.BlockFrameIndex >= EndFrame)
408     Завершает вызов без значения
411   Вызывает HandleClockEvent(DrivingClock, Event)
412   Операция — ++Index
```

<a id="sym-657820"></a>

## HarmonixMetasound::FMidiClock::Advance

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 416 · function

```
void HarmonixMetasound::FMidiClock::Advance(int32 StartFrame,int32 NumFrames)
```

AST · строки 416–444

```
418 Если (TransportAtBlockEnd != EMusicPlayerTransportState::Playing && TransportAtBlockEnd != EMusicPlayerTransportState::Continuing)
420   Вызывает UE_LOGF(LogMIDI, Error, "FMidiClock: Attempt to advance clock that is not playing!")
421   Завершает вызов без значения
424 Объявляет — int32 BlockFrameIndex = StartFrame;
425 Цикл с условием — while (NumFrames > FramesUntilNextProcess)
427   Обновляет BlockFrameIndex операцией += с FramesUntilNextProcess
428   Обновляет NumFrames операцией -= с FramesUntilNextProcess
429   Записывает в FramesUntilNextProcess значение kMidiGranularity
430   Объявляет — FSampleCount TargetFrame = SampleCount + (FSampleCount)((float)kMidiGranularity * SpeedAtBlockEnd);
431   Объявляет — float TargetMs = ((float)TargetFrame * 1000.0f) / SampleRate;
432   Объявляет — bool bDidLoop = AdvanceToMs(BlockFrameIndex, TargetMs);
437   Если (!bDidLoop)
440     Записывает в SampleCount значение TargetFrame
443 Обновляет FramesUntilNextProcess операцией -= с NumFrames
```

<a id="sym-657821"></a>

## HarmonixMetasound::FMidiClock::AdvanceToTick

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 446 · function

```
bool HarmonixMetasound::FMidiClock::AdvanceToTick(int32 BlockFrameIndex,int32 UpToTick,int32 TempoMapTick)
```

AST · строки 446–495

```
448 Объявляет — using namespace MidiClockMessageTypes;
450 Объявляет — bool bDidLoop = false;
452 Объявляет — int32 TickAfterLoop = FirstTickInLoop + LoopLengthTicks;
453 Если (HasPersistentLoop() && UpToTick > TickAfterLoop)
456   Если (NextMidiTickToProcess > FirstTickInLoop)
458     Объявляет — int32 TicksToAdvance = TickAfterLoop - NextMidiTickToProcess;
459     Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, TicksToAdvance, TempoMapTick)
460     Обновляет TempoMapTick операцией += с TicksToAdvance
461     Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, TempoMapTick)
462     Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
463     Записывает в bDidLoop значение true
466   Объявляет — int NumTicksLeftToProcess = UpToTick - TickAfterLoop;
467   Цикл с условием — while (NumTicksLeftToProcess)
469     Объявляет — int32 TicksThisPass = FMath::Min(LoopLengthTicks, NumTicksLeftToProcess);
470     Обновляет NumTicksLeftToProcess операцией -= с TicksThisPass
471     Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, TicksThisPass, TempoMapTick)
472     Обновляет TempoMapTick операцией += с TicksThisPass
473     Если (NumTicksLeftToProcess > 0)
475       Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, TempoMapTick)
476       Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
477       Записывает в bDidLoop значение true
481 Иначе
483   Объявляет — int32 NumTicks = UpToTick - NextMidiTickToProcess;
484   Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, NumTicks, TempoMapTick)
485   Если (HasPersistentLoop() && NextMidiTickToProcess >= (FirstTickInLoop + LoopLengthTicks))
487     Обновляет TempoMapTick операцией += с NumTicks
488     Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, TempoMapTick)
489     Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
490     Записывает в bDidLoop значение true
493 Записывает в SampleCount значение FMath::Max<FSampleCount>(FSampleCount(SongMapEvaluator->TickToMs(NextMidiTickToProcess) / 1000.0f * SampleRate), 0)
494 Возвращает bDidLoop
```

<a id="sym-657822"></a>

## HarmonixMetasound::FMidiClock::AdvanceToMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 497 · function

```
bool HarmonixMetasound::FMidiClock::AdvanceToMs(int32 BlockFrameIndex,float Ms)
```

AST · строки 497–566

```
499 Если (!ensureMsgf(!ExternalClockDriver, TEXT("Can't Advance an FMidiClock by Ms when it is being driven by another clock!")))
501   Возвращает false
504 Объявляет — using namespace MidiClockMessageTypes;
506 Объявляет — bool bDidLoop = false;
508 Объявляет — int32 ToFutureTick = FMath::RoundToInt32(SongMapEvaluator->MsToTick(Ms));
516 Объявляет — int32 TickAfterLoop = FirstTickInLoop + LoopLengthTicks;
517 Если (HasPersistentLoop() && ToFutureTick > TickAfterLoop)
520   Если (NextMidiTickToProcess < TickAfterLoop)
522     Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, TickAfterLoop - NextMidiTickToProcess, NextMidiTickToProcess)
525   Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, FirstTickInLoop)
526   Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
527   Записывает в bDidLoop значение true
529   Объявляет — float MsRemainingAfterProcessingToLoopEnd = Ms - GetLoopEndMs();
531   Цикл с условием — while (MsRemainingAfterProcessingToLoopEnd > 0.0f)
533     Записывает в ToFutureTick значение SongMapEvaluator->MsToTick(GetLoopStartMs() + MsRemainingAfterProcessingToLoopEnd)
534     Если (ToFutureTick > TickAfterLoop)
536       Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, TickAfterLoop - NextMidiTickToProcess, NextMidiTickToProcess)
537       Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, FirstTickInLoop)
538       Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
539       Обновляет MsRemainingAfterProcessingToLoopEnd операцией -= с GetLoopLengthMs()
541     Иначе
543       Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, ToFutureTick - NextMidiTickToProcess, NextMidiTickToProcess)
544       Записывает в MsRemainingAfterProcessingToLoopEnd значение 0.0f
549   Записывает в SampleCount значение FMath::Max<FSampleCount>(FSampleCount(SongMapEvaluator->TickToMs(NextMidiTickToProcess) / 1000.0f * SampleRate), 0)
551 Иначе
553   Если (ToFutureTick > NextMidiTickToProcess)
555     Вызывает AddAdvanceToBlock(BlockFrameIndex, NextMidiTickToProcess, ToFutureTick - NextMidiTickToProcess, NextMidiTickToProcess)
556     Если (HasPersistentLoop() && LastProcessedMidiTick == TickAfterLoop)
558       Вызывает AddLoopToBlock(BlockFrameIndex, FirstTickInLoop, LoopLengthTicks, FirstTickInLoop)
559       Вызывает check(NextMidiTickToProcess == FirstTickInLoop)
560       Записывает в bDidLoop значение true
562     Записывает в SampleCount значение FMath::Max<FSampleCount>(FSampleCount(Ms / 1000.0f * SampleRate), 0)
565 Возвращает bDidLoop
```

<a id="sym-657823"></a>

## HarmonixMetasound::FMidiClock::GetSpeedAtBlockSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 568 · function

```
float HarmonixMetasound::FMidiClock::GetSpeedAtBlockSampleFrame(int32 FrameIndex) const
```

AST · строки 568–588

```
570 Если (NumSpeedChangeInBlock == 0 || FrameIndex == 0)
572   Возвращает SpeedAtBlockStart
575 Объявляет — float SpeedCandidate = SpeedAtBlockStart;
576 Перебор — for (const FMidiClockEvent& ClockEvent : MidiClockEventsInBlock)
578   Если (const MidiClockMessageTypes::FSpeedChange* AsSpeedChange = ClockEvent.TryGet<MidiClockMessageTypes::FSpeedChange>())
580     Если (ClockEvent.BlockFrameIndex > FrameIndex)
582       Выходит из ближайшего цикла или switch — break;
584     Записывает в SpeedCandidate значение AsSpeedChange->Speed
587 Возвращает SpeedCandidate
```

<a id="sym-657824"></a>

## HarmonixMetasound::FMidiClock::GetTempoAtBlockSampleFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 590 · function

```
float HarmonixMetasound::FMidiClock::GetTempoAtBlockSampleFrame(int32 FrameIndex) const
```

AST · строки 590–615

```
592 Если (ExternalClockDriver)
594   Возвращает ExternalClockDriver->GetTempoAtBlockSampleFrame(FrameIndex)
597 Если (NumTempoChangeInBlock == 0 || FrameIndex == 0)
599   Возвращает TempoAtBlockStart
602 Объявляет — float TempoCandidate = TempoAtBlockStart;
603 Перебор — for (const FMidiClockEvent& ClockEvent : MidiClockEventsInBlock)
605   Если (const MidiClockMessageTypes::FTempoChange* AsTempoChange = ClockEvent.TryGet<MidiClockMessageTypes::FTempoChange>())
607     Если (ClockEvent.BlockFrameIndex > FrameIndex)
609       Выходит из ближайшего цикла или switch — break;
611     Записывает в TempoCandidate значение AsTempoChange->Tempo
614 Возвращает TempoCandidate
```

<a id="sym-657825"></a>

## HarmonixMetasound::FMidiClock::GetCurrentSongPosMs

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 617 · function

```
float HarmonixMetasound::FMidiClock::GetCurrentSongPosMs() const
```

Возвращает результат SongMapEvaluator->TickToMs с аргументами NextMidiTickToProcess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–623

```
622 Возвращает SongMapEvaluator->TickToMs(NextMidiTickToProcess)
```

<a id="sym-657826"></a>

## HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockEnd

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 625 · function

```
FMusicTimestamp HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockEnd() const
```

Возвращает результат SongMapEvaluator->TickToMusicTimestamp с аргументами NextMidiTickToProcess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает SongMapEvaluator->TickToMusicTimestamp(NextMidiTickToProcess)
```

<a id="sym-657827"></a>

## HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 630 · function

```
FMusicTimestamp HarmonixMetasound::FMidiClock::GetMusicTimestampAtBlockOffset(const int32 Offset) const
```

AST · строки 630–633

```
632 Возвращает SongMapEvaluator->TickToMusicTimestamp(GetNextTickToProcessAtBlockFrame(Offset))
```

<a id="sym-657828"></a>

## HarmonixMetasound::FMidiClock::GetSongPosMsAtBlockOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 635 · function

```
float HarmonixMetasound::FMidiClock::GetSongPosMsAtBlockOffset(int32 Offset) const
```

AST · строки 635–638

```
637 Возвращает SongMapEvaluator->TickToMs(GetNextTickToProcessAtBlockFrame(Offset))
```

<a id="sym-657829"></a>

## HarmonixMetasound::FMidiClock::WrapTickIfLooping

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 640 · function

```
int32 HarmonixMetasound::FMidiClock::WrapTickIfLooping(int32 Tick) const
```

AST · строки 640–652

```
642 Если (HasPersistentLoop())
645   Объявляет — int32 LastTickInLoop = FirstTickInLoop + LoopLengthTicks - 1;
646   Если (Tick > LastTickInLoop)
648     Возвращает FirstTickInLoop + ((Tick - LastTickInLoop - 1) % LoopLengthTicks)
651 Возвращает Tick
```

<a id="sym-657830"></a>

## HarmonixMetasound::FMidiClock::GetNextTickToProcessAtBlockFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 654 · function

```
int32 HarmonixMetasound::FMidiClock::GetNextTickToProcessAtBlockFrame(int32 BlockFrame) const
```

AST · строки 654–708

```
656 Если (BlockFrame == 0)
658   Возвращает FirstTickProcessedThisBlock < 0 ? 0 : FirstTickProcessedThisBlock
661 Объявляет — int32 FoundNextTick = FirstTickProcessedThisBlock;
662 Объявляет — int32 AtBlockIndex = 0;
664 Объявляет — using namespace MidiClockMessageTypes;
666 Перебор — for (const FMidiClockEvent& Event : MidiClockEventsInBlock)
668   Если (Event.BlockFrameIndex > BlockFrame)
670     Выходит из ближайшего цикла или switch — break;
673   Если (const FSeek* AsSeek = Event.TryGet<FSeek>())
675     Записывает в FoundNextTick значение AsSeek->NewNextTick
676     Записывает в AtBlockIndex значение Event.BlockFrameIndex
678   Иначе
678     Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
680       Если (Event.BlockFrameIndex == BlockFrame)
682         Записывает в FoundNextTick значение AsAdvance->FirstTickToProcess
684       Иначе
686         Записывает в FoundNextTick значение AsAdvance->FirstTickToProcess + AsAdvance->NumberOfTicksToProcess
688       Записывает в AtBlockIndex значение Event.BlockFrameIndex
690     Иначе
690       Если (const FLoop* AsLoop = Event.TryGet<FLoop>())
692         Записывает в FoundNextTick значение AsLoop->FirstTickInLoop
693         Записывает в AtBlockIndex значение Event.BlockFrameIndex
695       Иначе
695         Если (const FTempoChange* AsTempoChange = Event.TryGet<FTempoChange>())
697           Записывает в FoundNextTick значение AsTempoChange->Tick
698           Записывает в AtBlockIndex значение Event.BlockFrameIndex
700         Иначе
700           Если (const FTimeSignatureChange* AsTimeSigChange = Event.TryGet<FTimeSignatureChange>())
702             Записывает в FoundNextTick значение AsTimeSigChange->Tick
703             Записывает в AtBlockIndex значение Event.BlockFrameIndex
707 Возвращает FoundNextTick < 0 ? 0 : FoundNextTick
```

<a id="sym-657831"></a>

## HarmonixMetasound::FMidiClock::AddEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 710 · function

```
void HarmonixMetasound::FMidiClock::AddEvent(const FMidiClockEvent & InEvent,bool bRequireSequential)
```

AST · строки 710–718

```
712 Если (bRequireSequential && !MidiClockEventsInBlock.IsEmpty())
714   Вызывает check(MidiClockEventsInBlock.Last().BlockFrameIndex <= InEvent.BlockFrameIndex)
717 Вызывает MidiClockEventsInBlock.Add(InEvent)
```

<a id="sym-657832"></a>

## HarmonixMetasound::FMidiClock::HandleClockEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 720 · function

```
void HarmonixMetasound::FMidiClock::HandleClockEvent(const FMidiClock & DrivingClock,const FMidiClockEvent & Event)
```

AST · строки 720–765

```
722 Объявляет — using namespace MidiClockMessageTypes;
724 Если (const FLoop* AsLoop = Event.TryGet<FLoop>())
726   Объявляет — const int32 Tick = WrapTickIfLooping(AsLoop->FirstTickInLoop);
727   Вызывает SeekTo(Event.BlockFrameIndex, Tick, AsLoop->TempoMapTick)
728   Записывает в TickResidualWhenDriven значение 0.0f
730 Иначе
730   Если (const FSeek* AsSeek = Event.TryGet<FSeek>())
732     Объявляет — const int32 Tick = WrapTickIfLooping(AsSeek->NewNextTick);
733     Вызывает SeekTo(Event.BlockFrameIndex, Tick, AsSeek->TempoMapTick)
734     Записывает в TickResidualWhenDriven значение 0.0f
736   Иначе
736     Если (const FAdvance* AsAdvance = Event.TryGet<FAdvance>())
739       Объявляет — int32 UpToTick;
740       Если (FMath::IsNearlyEqual(CurrentLocalSpeed, 1.0f, 0.0001))
742         Записывает в UpToTick значение NextMidiTickToProcess + AsAdvance->NumberOfTicksToProcess
744       Иначе
746         Объявляет — float FractionalToTick = (float)NextMidiTickToProcess + ((float)AsAdvance->NumberOfTicksToProcess * CurrentLocalSpeed) + TickResidualWhenDriven;
747         Записывает в UpToTick значение FMath::FloorToInt32(FractionalToTick)
748         Записывает в TickResidualWhenDriven значение FMath::Fractional(FractionalToTick)
751       Вызывает AdvanceToTick(Event.BlockFrameIndex, UpToTick, AsAdvance->TempoMapTick)
753     Иначе
753       Если (const FTempoChange* AsTempoChange = Event.TryGet<FTempoChange>())
755         Вызывает AddTempoChangeToBlock(Event.BlockFrameIndex, NextMidiTickToProcess, AsTempoChange->Tempo, AsTempoChange->TempoMapTick)
757       Иначе
757         Если (const FSpeedChange* AsSpeedChange = Event.TryGet<FSpeedChange>())
759           Вызывает AddSpeedChangeToBlock(Event.BlockFrameIndex, AsSpeedChange->Speed, false)
761         Иначе
761           Если (const FTransportChange* AsTransportChange = Event.TryGet<FTransportChange>())
763             Вызывает AddTransportStateChangeToBlock(Event.BlockFrameIndex, AsTransportChange->TransportState)
```

<a id="sym-657833"></a>

## HarmonixMetasound::FMidiClock::PostTempoOrTimeSignatureEventsIfNeeded

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 767 · function

```
void HarmonixMetasound::FMidiClock::PostTempoOrTimeSignatureEventsIfNeeded()
```

AST · строки 767–819

```
769 Если (SongMapEvaluator->GetNumTempoChanges() == 0 || ExternalClockDriver)
771   Записывает в CurrentTempoInfoPointIndex значение -1
772   Если (!ExternalClockDriver)
774     Вызывает AddTempoChangeToBlock(CurrentBlockFrameIndex, NextMidiTickToProcess, 120.0f, NextMidiTickToProcess)
776   Записывает в NextTempoChangeTick значение std::numeric_limits<int32>::max()
778 Иначе
780   Записывает в CurrentTempoInfoPointIndex значение SongMapEvaluator->GetTempoPointIndexForTick(NextMidiTickToProcess > 0 ? NextMidiTickToProcess : 0)
781   Вызывает check(CurrentTempoInfoPointIndex >= 0 && CurrentTempoInfoPointIndex < SongMapEvaluator->GetNumTempoChanges())
782   Вызывает AddTempoChangeToBlock(CurrentBlockFrameIndex, NextMidiTickToProcess, SongMapEvaluator->GetTempoInfoPoint(CurrentTempoInfoPointIndex)->GetBPM(), NextMidiTickToProcess)
783   Если ((CurrentTempoInfoPointIndex + 1) < SongMapEvaluator->GetNumTempoChanges())
785     Записывает в NextTempoChangeTick значение SongMapEvaluator->GetTempoChangePointTick(CurrentTempoInfoPointIndex + 1)
787   Иначе
789     Записывает в NextTempoChangeTick значение std::numeric_limits<int32>::max()
793 Если (SongMapEvaluator->GetNumTimeSignatureChanges() == 0)
795   Записывает в CurrentTimeSignaturePointIndex значение -1
796   Вызывает AddTimeSignatureChangeToBlock(CurrentBlockFrameIndex, NextMidiTickToProcess, FTimeSignature(4,4), NextTempoMapTickToProcess)
797   Записывает в NextTimeSigChangeTick значение std::numeric_limits<int32>::max()
799 Иначе
801   Записывает в CurrentTimeSignaturePointIndex значение SongMapEvaluator->GetTimeSignaturePointIndexForTick(NextMidiTickToProcess > 0 ? NextMidiTickToProcess : 0)
802   Вызывает check(CurrentTimeSignaturePointIndex >= 0 && CurrentTimeSignaturePointIndex < SongMapEvaluator->GetNumTimeSignatureChanges())
803   Вызывает AddTimeSignatureChangeToBlock(CurrentBlockFrameIndex, NextMidiTickToProcess, SongMapEvaluator->GetTimeSignaturePoint(CurrentTimeSignaturePointIndex)->TimeSignature, NextTempoMapTickToProcess)
804   Если ((CurrentTimeSignaturePointIndex + 1) < SongMapEvaluator->GetNumTimeSignatureChanges())
806     Записывает в NextTimeSigChangeTick значение SongMapEvaluator->GetTimeSignatureChangePointTick(CurrentTimeSignaturePointIndex + 1)
808   Иначе
810     Записывает в NextTimeSigChangeTick значение std::numeric_limits<int32>::max()
812   Записывает в NextTempoOrTimeSigChangeTick значение FMath::Min(NextTimeSigChangeTick, NextTempoChangeTick)
815 Если (CurrentLocalSpeed < 0.0f)
817   Вызывает SetSpeed(CurrentBlockFrameIndex, 1.0f)
```

<a id="sym-657834"></a>

## HarmonixMetasound::FMidiClock::AddTransportStateChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 821 · function

```
void HarmonixMetasound::FMidiClock::AddTransportStateChangeToBlock(int32 BlockFrameIndex,EMusicPlayerTransportState NewTransportState)
```

AST · строки 821–848

```
823 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
825 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
827 Если (TransportAtBlockEnd == NewTransportState)
830   Завершает вызов без значения
833 Если (NewTransportState == EMusicPlayerTransportState::Playing || NewTransportState == EMusicPlayerTransportState::Prepared)
835   Вызывает PostTempoOrTimeSignatureEventsIfNeeded()
836   Записывает в FramesUntilNextProcess значение 0
839 Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FTransportChange(NewTransportState)))
840 Операция — NumTransportChangeInBlock++
842 Если (BlockFrameIndex == 0)
844   Записывает в TransportAtBlockStart значение NewTransportState
847 Записывает в TransportAtBlockEnd значение NewTransportState
```

<a id="sym-657835"></a>

## HarmonixMetasound::FMidiClock::AddTimeSignatureChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 850 · function

```
void HarmonixMetasound::FMidiClock::AddTimeSignatureChangeToBlock(int32 BlockFrameIndex,int32 Tick,const FTimeSignature & TimeSignature,int32 TempoMapTick)
```

AST · строки 850–888

```
852 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
854 Вызывает check(Tick >= NextMidiTickToProcess)
856 Если (FirstTickProcessedThisBlock == -1)
858   Записывает в FirstTickProcessedThisBlock значение Tick
861 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
862 Записывает в NextMidiTickToProcess значение Tick
863 Записывает в NextTempoMapTickToProcess значение TempoMapTick
865 Если (TimeSignatureAtBlockEnd == TimeSignature)
868   Завершает вызов без значения
871 Если (MidiClockMessageTypes::FTimeSignatureChange* PreviousTimeSigChangeOnSameTick = LookForEventOnMidiTick<MidiClockMessageTypes::FTimeSignatureChange>(BlockFrameIndex))
873   Записывает в PreviousTimeSigChangeOnSameTick->TimeSignature значение TimeSignature
874   Записывает в PreviousTimeSigChangeOnSameTick->TempoMapTick значение TempoMapTick
876 Иначе
878   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FTimeSignatureChange(Tick, FTimeSignature(TimeSignature), TempoMapTick)))
879   Операция — NumTimeSignatureChangeInBlock++
882 Если (BlockFrameIndex == 0)
884   Записывает в TimeSignatureAtBlockStart значение TimeSignature
887 Записывает в TimeSignatureAtBlockEnd значение TimeSignature
```

<a id="sym-657836"></a>

## HarmonixMetasound::FMidiClock::AddTempoChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 890 · function

```
void HarmonixMetasound::FMidiClock::AddTempoChangeToBlock(int32 BlockFrameIndex,int32 Tick,float NewTempo,int32 TempoMapTick)
```

AST · строки 890–928

```
892 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
894 Вызывает check(Tick >= NextMidiTickToProcess)
896 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
897 Записывает в NextMidiTickToProcess значение Tick
898 Записывает в NextTempoMapTickToProcess значение TempoMapTick
900 Если (FirstTickProcessedThisBlock == -1)
902   Записывает в FirstTickProcessedThisBlock значение Tick
905 Если (TempoAtBlockEnd == NewTempo)
908   Завершает вызов без значения
911 Если (MidiClockMessageTypes::FTempoChange* PreviousTempoChangeOnSameTick = LookForEventOnMidiTick<MidiClockMessageTypes::FTempoChange>(BlockFrameIndex))
913   Записывает в PreviousTempoChangeOnSameTick->Tempo значение NewTempo
914   Записывает в PreviousTempoChangeOnSameTick->TempoMapTick значение TempoMapTick
916 Иначе
918   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FTempoChange(Tick, NewTempo, TempoMapTick)))
919   Операция — NumTempoChangeInBlock++
922 Если (BlockFrameIndex == 0)
924   Записывает в TempoAtBlockStart значение NewTempo
927 Записывает в TempoAtBlockEnd значение NewTempo
```

<a id="sym-657837"></a>

## HarmonixMetasound::FMidiClock::AddSpeedChangeToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 930 · function

```
void HarmonixMetasound::FMidiClock::AddSpeedChangeToBlock(int32 BlockFrameIndex,float NewSpeed,bool bIsNewLocalSpeed)
```

AST · строки 930–971

```
932 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
934 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
936 Если (ExternalClockDriver)
939   Если (bIsNewLocalSpeed)
941     Обновляет NewSpeed операцией *= с ExternalClockDriver->GetSpeedAtBlockSampleFrame(BlockFrameIndex)
943   Иначе
945     Обновляет NewSpeed операцией *= с CurrentLocalSpeed
949 Если (SpeedAtBlockEnd == NewSpeed)
952   Завершает вызов без значения
955 Если (MidiClockMessageTypes::FSpeedChange* PreviousSpeedChangeOnSameTick = LookForEventOnBlockFrameIndex<MidiClockMessageTypes::FSpeedChange>(BlockFrameIndex))
957   Записывает в PreviousSpeedChangeOnSameTick->Speed значение NewSpeed
959 Иначе
961   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FSpeedChange(NewSpeed)))
962   Операция — NumSpeedChangeInBlock++
965 Если (BlockFrameIndex == 0)
967   Записывает в SpeedAtBlockStart значение NewSpeed
970 Записывает в SpeedAtBlockEnd значение NewSpeed
```

<a id="sym-657838"></a>

## HarmonixMetasound::FMidiClock::AddLoopToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 973 · function

```
void HarmonixMetasound::FMidiClock::AddLoopToBlock(int32 BlockFrameIndex,int32 FirstTick,int32 LoopLength,int32 TempoMapTick)
```

AST · строки 973–1001

```
975 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
976 Вызывает check(LastProcessedMidiTick == FirstTick + LoopLength - 1)
978 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
980 Если (NextMidiTickToProcess == FirstTick)
982   Завершает вызов без значения
985 Если (MidiClockMessageTypes::FLoop* PreviousLoopOnSameTick = LookForEventOnBlockFrameIndex<MidiClockMessageTypes::FLoop>(BlockFrameIndex))
987   Записывает в PreviousLoopOnSameTick->LengthInTicks значение LoopLength
988   Записывает в PreviousLoopOnSameTick->FirstTickInLoop значение FirstTick
989   Записывает в PreviousLoopOnSameTick->TempoMapTick значение TempoMapTick
991 Иначе
993   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FLoop(FirstTick, LoopLength, TempoMapTick)))
996 Записывает в NextMidiTickToProcess значение FirstTick
997 Записывает в NextTempoMapTickToProcess значение TempoMapTick
1000 Вызывает PostTempoOrTimeSignatureEventsIfNeeded()
```

<a id="sym-657839"></a>

## HarmonixMetasound::FMidiClock::AddSeekToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 1003 · function

```
void HarmonixMetasound::FMidiClock::AddSeekToBlock(int32 BlockFrameIndex,int32 ToTick,int32 TempoMapTick)
```

AST · строки 1003–1030

```
1005 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
1007 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
1009 Если (NextMidiTickToProcess == ToTick)
1011   Завершает вызов без значения
1014 Если (MidiClockMessageTypes::FSeek* PreviousSeekOnSameTick = LookForEventOnBlockFrameIndex<MidiClockMessageTypes::FSeek>(BlockFrameIndex))
1016   Вызывает check(PreviousSeekOnSameTick->LastTickProcessedBeforeSeek == LastProcessedMidiTick)
1017   Записывает в PreviousSeekOnSameTick->NewNextTick значение ToTick
1018   Записывает в PreviousSeekOnSameTick->TempoMapTick значение TempoMapTick
1020 Иначе
1022   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FSeek(LastProcessedMidiTick, ToTick, TempoMapTick)))
1025 Записывает в NextMidiTickToProcess значение ToTick
1026 Записывает в NextTempoMapTickToProcess значение TempoMapTick
1029 Вызывает PostTempoOrTimeSignatureEventsIfNeeded()
```

<a id="sym-657840"></a>

## HarmonixMetasound::FMidiClock::AddAdvanceToBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 1032 · function

```
void HarmonixMetasound::FMidiClock::AddAdvanceToBlock(int32 BlockFrameIndex,int32 FirstTick,int32 NumTicks,int32 TempoMapTick)
```

AST · строки 1032–1113

```
1034 Вызывает check(BlockFrameIndex >= CurrentBlockFrameIndex)
1035 Вызывает check(FirstTick == NextMidiTickToProcess)
1037 Записывает в CurrentBlockFrameIndex значение BlockFrameIndex
1039 Если (FirstTickProcessedThisBlock == -1)
1041   Записывает в FirstTickProcessedThisBlock значение FirstTick
1045 Цикл с условием — while (FirstTick <= NextTempoOrTimeSigChangeTick && NextTempoOrTimeSigChangeTick < (FirstTick + NumTicks))
1048   Объявляет — int32 SpanNumTicks = NextTempoOrTimeSigChangeTick - FirstTick;
1049   Если (SpanNumTicks > 0)
1051     Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FAdvance(FirstTick, SpanNumTicks, TempoMapTick)))
1052     Обновляет TempoMapTick операцией += с SpanNumTicks
1053     Записывает в NextMidiTickToProcess значение FirstTick + SpanNumTicks
1054     Записывает в LastProcessedMidiTick значение NextMidiTickToProcess - 1
1055     Записывает в FirstTick значение NextMidiTickToProcess
1056     Обновляет NumTicks операцией -= с SpanNumTicks
1058   Вызывает check(NextMidiTickToProcess == NextTempoOrTimeSigChangeTick)
1061   Если (NextMidiTickToProcess == NextTempoChangeTick && CurrentTempoInfoPointIndex != -1)
1063     Операция — CurrentTempoInfoPointIndex++
1064     Объявляет — const FTempoInfoPoint* TempoPoint = SongMapEvaluator->GetTempoInfoPoint(CurrentTempoInfoPointIndex);
1065     Вызывает check(TempoPoint)
1066     Если (!ExternalClockDriver)
1068       Вызывает AddTempoChangeToBlock(BlockFrameIndex, TempoPoint->StartTick, TempoPoint->GetBPM(), TempoMapTick)
1070     Объявляет — int32 NextTempoInfoPointIndex = CurrentTempoInfoPointIndex + 1;
1071     Если (NextTempoInfoPointIndex < SongMapEvaluator->GetNumTempoChanges())
1073       Объявляет — const FTempoInfoPoint* NextTempoPoint = SongMapEvaluator->GetTempoInfoPoint(NextTempoInfoPointIndex);
1074       Вызывает check(NextTempoPoint)
1075       Записывает в NextTempoChangeTick значение NextTempoPoint->StartTick
1077     Иначе
1079       Записывает в NextTempoChangeTick значение std::numeric_limits<int32>::max()
1083   Если (NextMidiTickToProcess == NextTimeSigChangeTick && CurrentTimeSignaturePointIndex != -1)
1085     Операция — CurrentTimeSignaturePointIndex++
1086     Объявляет — const FTimeSignaturePoint* TimeSignaturePoint = SongMapEvaluator->GetTimeSignaturePoint(CurrentTimeSignaturePointIndex);
1087     Вызывает check(TimeSignaturePoint)
1088     Вызывает AddTimeSignatureChangeToBlock(BlockFrameIndex, TimeSignaturePoint->StartTick, TimeSignaturePoint->TimeSignature, TempoMapTick)
1089     Объявляет — int32 NextTimeSignaturePointIndex = CurrentTimeSignaturePointIndex + 1;
1090     Если (NextTimeSignaturePointIndex < SongMapEvaluator->GetNumTimeSignatureChanges())
1092       Объявляет — const FTimeSignaturePoint* NextTimeSigPoint = SongMapEvaluator->GetTimeSignaturePoint(NextTimeSignaturePointIndex);
1093       Вызывает check(NextTimeSigPoint)
1094       Записывает в NextTimeSigChangeTick значение NextTimeSigPoint->StartTick
1096     Иначе
1098       Записывает в NextTimeSigChangeTick значение std::numeric_limits<int32>::max()
1101   Записывает в NextTempoOrTimeSigChangeTick значение FMath::Min(NextTimeSigChangeTick, NextTempoChangeTick)
1104 Если (NumTicks > 0)
1106   Вызывает AddEvent(FMidiClockEvent(BlockFrameIndex, MidiClockMessageTypes::FAdvance(FirstTick, NumTicks, TempoMapTick)))
1107   Записывает в NextMidiTickToProcess значение FirstTick + NumTicks
1108   Обновляет TempoMapTick операцией += с NumTicks
1109   Записывает в LastProcessedMidiTick значение NextMidiTickToProcess - 1
1112 Записывает в NextTempoMapTickToProcess значение TempoMapTick
```

<a id="sym-657841"></a>

## HarmonixMetasound::FMidiClock::RebuildSongMapEvaluator

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiClock.cpp, строка 1115 · function

```
void HarmonixMetasound::FMidiClock::RebuildSongMapEvaluator(const TSharedPtr<const ISongMapEvaluator> & MapWithTempo,const TSharedPtr<const ISongMapEvaluator> & MapWithOtherMaps)
```

AST · строки 1115–1119

```
1117 Записывает в SongMapEvaluator значение MakeShared<FSongMapsWithAlternateTempoSource>(MapWithTempo, MapWithOtherMaps)
1118 Вызывает SongMapsChanged()
```

<a id="sym-657842"></a>

## FMidiEventInfo::GetChannel

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 12 · function

```
uint8 FMidiEventInfo::GetChannel() const
```

AST · строки 12–15

```
14 Возвращает MidiMessage.IsStd() ? MidiMessage.GetStdChannel() : 0
```

<a id="sym-657843"></a>

## FMidiEventInfo::IsNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 17 · function

```
bool FMidiEventInfo::IsNote() const
```

AST · строки 17–20

```
19 Возвращает IsNoteOn() || IsNoteOff()
```

<a id="sym-657844"></a>

## FMidiEventInfo::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 22 · function

```
bool FMidiEventInfo::IsNoteOn() const
```

Возвращает результат MidiMessage.IsNoteOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MidiMessage.IsNoteOn()
```

<a id="sym-657845"></a>

## FMidiEventInfo::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 27 · function

```
bool FMidiEventInfo::IsNoteOff() const
```

Возвращает результат MidiMessage.IsNoteOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MidiMessage.IsNoteOff()
```

<a id="sym-657846"></a>

## FMidiEventInfo::GetNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 32 · function

```
uint8 FMidiEventInfo::GetNoteNumber() const
```

AST · строки 32–35

```
34 Возвращает IsNote() ? MidiMessage.GetStdData1() : 0
```

<a id="sym-657847"></a>

## FMidiEventInfo::GetVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 37 · function

```
uint8 FMidiEventInfo::GetVelocity() const
```

AST · строки 37–40

```
39 Возвращает IsNote() ? MidiMessage.GetStdData2() : 0
```

<a id="sym-657848"></a>

## UMidiEventInfoBlueprintLibrary::IsMidiEventInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 42 · function

```
bool UMidiEventInfoBlueprintLibrary::IsMidiEventInfo(const FMetaSoundOutput & Output)
```

AST · строки 42–45

```
44 Возвращает Output.IsType<FMidiEventInfo>()
```

<a id="sym-657849"></a>

## UMidiEventInfoBlueprintLibrary::GetMidiEventInfo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 47 · function

```
FMidiEventInfo UMidiEventInfoBlueprintLibrary::GetMidiEventInfo(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 47–52

```
49 Объявляет — FMidiEventInfo Info;
50 Записывает в Success значение Output.Get(Info)
51 Возвращает Info
```

<a id="sym-657850"></a>

## UMidiEventInfoBlueprintLibrary::GetChannel

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 54 · function

```
int32 UMidiEventInfoBlueprintLibrary::GetChannel(const FMidiEventInfo & Event)
```

Возвращает результат Event.GetChannel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Event.GetChannel()
```

<a id="sym-657851"></a>

## UMidiEventInfoBlueprintLibrary::IsNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 59 · function

```
bool UMidiEventInfoBlueprintLibrary::IsNote(const FMidiEventInfo & Event)
```

Возвращает результат Event.IsNote без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Event.IsNote()
```

<a id="sym-657852"></a>

## UMidiEventInfoBlueprintLibrary::IsNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 64 · function

```
bool UMidiEventInfoBlueprintLibrary::IsNoteOn(const FMidiEventInfo & Event)
```

Возвращает результат Event.IsNoteOn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Event.IsNoteOn()
```

<a id="sym-657853"></a>

## UMidiEventInfoBlueprintLibrary::IsNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 69 · function

```
bool UMidiEventInfoBlueprintLibrary::IsNoteOff(const FMidiEventInfo & Event)
```

Возвращает результат Event.IsNoteOff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Event.IsNoteOff()
```

<a id="sym-657854"></a>

## UMidiEventInfoBlueprintLibrary::GetNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 74 · function

```
int32 UMidiEventInfoBlueprintLibrary::GetNoteNumber(const FMidiEventInfo & Event)
```

Возвращает результат Event.GetNoteNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Event.GetNoteNumber()
```

<a id="sym-657855"></a>

## UMidiEventInfoBlueprintLibrary::GetVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiEventInfo.cpp, строка 79 · function

```
int32 UMidiEventInfoBlueprintLibrary::GetVelocity(const FMidiEventInfo & Event)
```

Возвращает результат Event.GetVelocity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Event.GetVelocity()
```

<a id="sym-657856"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMIDIStepSequence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-657857"></a>

## DEFINE_AUDIORENDERABLE_ASSET

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 12 · function

```
DEFINE_AUDIORENDERABLE_ASSET(HarmonixMetasound,FMidiStepSequenceAsset,MIDIStepSequenceAsset,UMidiStepSequence)
```

Границы Ctags · строки 12–32

```
16 Если (Pages.IsValidIndex(PageIdx))
18   Объявляет — const FStepSequencePage& PageData = Pages[PageIdx];
19   Перебор — for (const FStepSequenceRow& CurrentRow : PageData.Rows)
21     Перебор — for (const FStepSequenceCell& CurrentCell : CurrentRow.Cells)
23       Если (CurrentCell.bEnabled)
25         Возвращает false
31 Возвращает true
```

<a id="sym-657858"></a>

## FStepSequenceTable::GetFirstValidPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 34 · function

```
int32 FStepSequenceTable::GetFirstValidPage(bool bPlayBlankPages) const
```

AST · строки 34–50

```
36 Если (bPlayBlankPages)
38   Возвращает 0
41 Цикл — for (int32 PageIdx = 0; PageIdx < Pages.Num(); ++PageIdx)
43   Если (!IsPageBlank(PageIdx))
45     Возвращает PageIdx
49 Возвращает 0
```

<a id="sym-657859"></a>

## FStepSequenceTable::GetUnusedPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 53 · function

```
void FStepSequenceTable::GetUnusedPages(bool bPlayBlankPages,TBitArray<FDefaultBitArrayAllocator> & OutUnusedPages) const
```

AST · строки 53–67

```
55 Если (!bPlayBlankPages)
57   Цикл — for (int32 PageIdx = 0; PageIdx < Pages.Num(); ++PageIdx)
60     Если (OutUnusedPages.IsValidIndex(PageIdx))
62       Записывает в OutUnusedPages[PageIdx] значение IsPageBlank(PageIdx)
```

<a id="sym-657860"></a>

## FStepSequenceTable::CalculateNumValidPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 69 · function

```
int32 FStepSequenceTable::CalculateNumValidPages(bool bPlayBlankPages) const
```

AST · строки 69–74

```
71 Объявляет — TBitArray UnusedPages(false, Pages.Num());
72 Вызывает GetUnusedPages(bPlayBlankPages, UnusedPages)
73 Возвращает UnusedPages.Num() - UnusedPages.CountSetBits()
```

<a id="sym-657861"></a>

## FStepSequenceTable::CalculateAutoPageIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 76 · function

```
int32 FStepSequenceTable::CalculateAutoPageIndex(int32 TotalPagesProgressed,bool bPlayBlankPages,bool bLoop) const
```

AST · строки 76–108

```
79 Объявляет — TBitArray UnusedPages(false, Pages.Num());
80 Вызывает GetUnusedPages(bPlayBlankPages, UnusedPages)
82 Объявляет — int32 NumValidPages = UnusedPages.Num() - UnusedPages.CountSetBits();
84 Если (NumValidPages == 0 || (!bLoop && TotalPagesProgressed >= NumValidPages))
87   Возвращает INDEX_NONE
90 Объявляет — int32 TargetPage = TotalPagesProgressed % NumValidPages;
93 Объявляет — int32 BlankPageProbeCount = TargetPage;
94 Цикл — for (int32 PageIdx = 0; PageIdx <= BlankPageProbeCount; ++PageIdx)
96   Если (UnusedPages[PageIdx])
98     Операция — ++BlankPageProbeCount
99     Операция — ++TargetPage
100     Если (!UnusedPages.IsValidIndex(TargetPage))
102       Записывает в TargetPage значение 0
107 Возвращает TargetPage
```

<a id="sym-657862"></a>

## UMidiStepSequence::UMidiStepSequence

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 110 · function

```
UMidiStepSequence::UMidiStepSequence(const FObjectInitializer & Initializer)
```

AST · строки 110–118

```
112 Если (StepTable.Notes.Num() == 0)
114   Вызывает SetNumPages(0)
115   Вызывает SetNumPages(Pages)
116   Вызывает StepTable.Notes.SetNum(Rows)
```

<a id="sym-657863"></a>

## UMidiStepSequence::PostReinitProperties

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 120 · function

```
void UMidiStepSequence::PostReinitProperties()
```

AST · строки 120–130

```
122 Вызывает Super::PostReinitProperties()
124 Если (StepTable.Notes.Num() == 0)
126   Вызывает SetNumPages(0)
127   Вызывает SetNumPages(Pages)
128   Вызывает StepTable.Notes.SetNum(Rows)
```

<a id="sym-657864"></a>

## UMidiStepSequence::SetNumPages

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 132 · function

```
void UMidiStepSequence::SetNumPages(int32 Count)
```

AST · строки 132–153

```
134 Если (Count == Pages)
136   Завершает вызов без значения
139 Записывает в Pages значение FMath::Clamp(Count, kMinPages, kMaxPages)
140 Вызывает StepTable.Pages.SetNum(Pages)
141 Перебор — for (auto& Page : StepTable.Pages)
143   Вызывает Page.Rows.SetNum(Rows)
144   Перебор — for (auto& Row : Page.Rows)
146     Вызывает Row.Cells.SetNum(Columns)
152 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657865"></a>

## UMidiStepSequence::SetNumRows

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 155 · function

```
void UMidiStepSequence::SetNumRows(int32 Count)
```

AST · строки 155–177

```
157 Если (Count == Rows)
159   Завершает вызов без значения
162 Записывает в Rows значение FMath::Clamp(Count, kMinRows, kMaxRows)
163 Перебор — for (auto& Page : StepTable.Pages)
165   Вызывает Page.Rows.SetNum(Rows)
166   Перебор — for (auto& Row : Page.Rows)
168     Вызывает Row.Cells.SetNum(Columns)
172 Вызывает StepTable.Notes.SetNum(Rows)
176 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657866"></a>

## UMidiStepSequence::DisableRowsAbove

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 179 · function

```
void UMidiStepSequence::DisableRowsAbove(int32 FirstDisabledRow)
```

AST · строки 179–204

```
181 Объявляет — FStepSequenceTable* RenderableTable = nullptr;
183 Если (RenderableSequenceTable)
185   Записывает в RenderableTable значение *RenderableSequenceTable
188 Цикл — for (int32 PageIndex = 0; PageIndex < StepTable.Pages.Num(); ++PageIndex)
190   Цикл — for (int32 RowIndex = 0; RowIndex < StepTable.Pages[PageIndex].Rows.Num(); ++RowIndex)
192     Записывает в StepTable.Pages[PageIndex].Rows[RowIndex].bRowEnabled значение RowIndex < FirstDisabledRow
195     Если (RenderableTable)
197       Если (RenderableTable->Pages.IsValidIndex(PageIndex) && RenderableTable->Pages[PageIndex].Rows.IsValidIndex(RowIndex))
199         Записывает в RenderableTable->Pages[PageIndex].Rows[RowIndex].bRowEnabled значение RowIndex < FirstDisabledRow
```

<a id="sym-657867"></a>

## UMidiStepSequence::SetNumColumns

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 206 · function

```
void UMidiStepSequence::SetNumColumns(int32 Count)
```

AST · строки 206–225

```
208 Если (Count == Columns)
210   Завершает вызов без значения
213 Записывает в Columns значение FMath::Clamp(Count, kMinColumns, kMaxColumns)
214 Перебор — for (auto& Page : StepTable.Pages)
216   Перебор — for (auto& Row : Page.Rows)
218     Вызывает Row.Cells.SetNum(Columns)
224 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657868"></a>

## UMidiStepSequence::SetRowNoteNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 227 · function

```
bool UMidiStepSequence::SetRowNoteNumber(int32 RowIndex,int32 MidiNoteNumber)
```

AST · строки 227–244

```
229 Если (!StepTable.Notes.IsValidIndex(RowIndex))
231   Возвращает false
234 Записывает в StepTable.Notes[RowIndex].NoteNumber значение MidiNoteNumber
237 Если (RenderableSequenceTable)
239   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
240   Записывает в Table->Notes[RowIndex].NoteNumber значение MidiNoteNumber
243 Возвращает true
```

<a id="sym-657869"></a>

## UMidiStepSequence::SetRowVelocity

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 246 · function

```
bool UMidiStepSequence::SetRowVelocity(int32 RowIndex,int32 Velocity)
```

AST · строки 246–263

```
248 Если (!StepTable.Notes.IsValidIndex(RowIndex))
250   Возвращает false
253 Записывает в StepTable.Notes[RowIndex].Velocity значение Velocity
256 Если (RenderableSequenceTable)
258   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
259   Записывает в Table->Notes[RowIndex].Velocity значение Velocity
262 Возвращает true
```

<a id="sym-657870"></a>

## UMidiStepSequence::SetStepSkipIndex

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 265 · function

```
bool UMidiStepSequence::SetStepSkipIndex(int32 StepIndex)
```

AST · строки 265–277

```
267 Записывает в StepTable.StepSkipIndex значение StepIndex
270 Если (RenderableSequenceTable)
272   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
273   Записывает в Table->StepSkipIndex значение StepIndex
276 Возвращает true
```

<a id="sym-657871"></a>

## UMidiStepSequence::SetCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 279 · function

```
FStepSequenceCell UMidiStepSequence::SetCell(int32 Row,int32 Column,bool State)
```

Возвращает результат SetCellOnPage с аргументами 0, Row, Column, State. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает SetCellOnPage(0, Row, Column, State)
```

<a id="sym-657872"></a>

## UMidiStepSequence::SetCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 284 · function

```
FStepSequenceCell UMidiStepSequence::SetCellOnPage(int32 Page,int32 Row,int32 Column,bool State)
```

AST · строки 284–301

```
286 Если (Page < 0 || Page >= Pages || Row < 0 || Row >= Rows || Column < 0 || Column >= Columns)
288   Возвращает FStepSequenceCell()
291 Записывает в StepTable.Pages[Page].Rows[Row].Cells[Column].bEnabled значение State
294 Если (RenderableSequenceTable)
296   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
297   Записывает в Table->Pages[Page].Rows[Row].Cells[Column].bEnabled значение State
300 Возвращает StepTable.Pages[Page].Rows[Row].Cells[Column]
```

<a id="sym-657873"></a>

## UMidiStepSequence::SetCellContinuation

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 303 · function

```
FStepSequenceCell UMidiStepSequence::SetCellContinuation(int32 Row,int32 Column,bool bState)
```

Возвращает результат SetCellContinuationOnPage с аргументами 0, Row, Column, bState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает SetCellContinuationOnPage(0, Row, Column, bState)
```

<a id="sym-657874"></a>

## UMidiStepSequence::SetCellContinuationOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 308 · function

```
FStepSequenceCell UMidiStepSequence::SetCellContinuationOnPage(int32 Page,int32 Row,int32 Column,bool bState)
```

AST · строки 308–325

```
310 Если (Page < 0 || Page >= Pages || Row < 0 || Row >= Rows || Column < 0 || Column >= Columns)
312   Возвращает FStepSequenceCell()
315 Записывает в StepTable.Pages[Page].Rows[Row].Cells[Column].bContinuation значение bState
318 Если (RenderableSequenceTable)
320   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
321   Записывает в Table->Pages[Page].Rows[Row].Cells[Column].bContinuation значение bState
324 Возвращает StepTable.Pages[Page].Rows[Row].Cells[Column]
```

<a id="sym-657875"></a>

## UMidiStepSequence::GetCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 327 · function

```
FStepSequenceCell UMidiStepSequence::GetCell(int32 Row,int32 Column)
```

Возвращает результат GetCellOnPage с аргументами 0, Row, Column. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает GetCellOnPage(0, Row, Column)
```

<a id="sym-657876"></a>

## UMidiStepSequence::GetCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 332 · function

```
FStepSequenceCell UMidiStepSequence::GetCellOnPage(int32 Page,int32 Row,int32 Column)
```

AST · строки 332–340

```
334 Если (Page < 0 || Page >= Pages || Row < 0 || Row >= Rows || Column < 0 || Column >= Columns)
336   Возвращает FStepSequenceCell()
339 Возвращает StepTable.Pages[Page].Rows[Row].Cells[Column]
```

<a id="sym-657877"></a>

## UMidiStepSequence::ToggleCell

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 342 · function

```
FStepSequenceCell UMidiStepSequence::ToggleCell(int32 Row,int32 Column)
```

Возвращает результат ToggleCellOnPage с аргументами 0, Row, Column. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает ToggleCellOnPage(0, Row, Column)
```

<a id="sym-657878"></a>

## UMidiStepSequence::ToggleCellOnPage

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 347 · function

```
FStepSequenceCell UMidiStepSequence::ToggleCellOnPage(int32 Page,int32 Row,int32 Column)
```

AST · строки 347–364

```
349 Если (Page < 0 || Page >= Pages || Row < 0 || Row >= Rows || Column < 0 || Column >= Columns)
351   Возвращает FStepSequenceCell()
354 Записывает в StepTable.Pages[Page].Rows[Row].Cells[Column].bEnabled значение !StepTable.Pages[Page].Rows[Row].Cells[Column].bEnabled
357 Если (RenderableSequenceTable)
359   Объявляет — FStepSequenceTable* Table = *RenderableSequenceTable;
360   Записывает в Table->Pages[Page].Rows[Row].Cells[Column].bEnabled значение StepTable.Pages[Page].Rows[Row].Cells[Column].bEnabled
363 Возвращает StepTable.Pages[Page].Rows[Row].Cells[Column]
```

<a id="sym-657879"></a>

## UMidiStepSequence::SetStepTable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 366 · function

```
void UMidiStepSequence::SetStepTable(const FStepSequenceTable & NewStepTable)
```

AST · строки 366–422

```
374 Если (NewStepTable.Pages.Num() < kMinPages || NewStepTable.Pages.Num() > kMaxPages)
376   Завершает вызов без значения
379 Объявляет — int NumRows = NewStepTable.Pages[0].Rows.Num();
381 Если (NumRows < kMinRows || NumRows > kMaxRows)
383   Завершает вызов без значения
386 Если (NewStepTable.Notes.Num() != NumRows)
388   Завершает вызов без значения
391 Объявляет — int NumColumns = NewStepTable.Pages[0].Rows[0].Cells.Num();
393 Если (NumColumns < kMinColumns || NumColumns > kMaxColumns)
395   Завершает вызов без значения
398 Перебор — for (const FStepSequencePage& Page : NewStepTable.Pages)
400   Если (Page.Rows.Num() != NumRows)
402     Завершает вызов без значения
405   Перебор — for (const FStepSequenceRow& Row : Page.Rows)
407     Если (Row.Cells.Num() != NumColumns)
409       Завершает вызов без значения
414 Записывает в StepTable значение NewStepTable
417 Записывает в Pages значение StepTable.Pages.Num()
418 Записывает в Rows значение NumRows
419 Записывает в Columns значение NumColumns
421 Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657880"></a>

## UMidiStepSequence::PostEditChangeChainProperty

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 425 · function

```
void UMidiStepSequence::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 425–510

```
427 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
429 Объявляет — const FProperty* PropertyChanged = PropertyChangedChainEvent.Property;
430 Объявляет — const EPropertyChangeType::Type PropertyChangeType = PropertyChangedChainEvent.ChangeType;
432 Объявляет — FName ChangedPropertyName = PropertyChanged->GetFName();
433 Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UMidiStepSequence, Columns))
435   Перебор — for (auto& Page : StepTable.Pages)
437     Перебор — for (auto& Row : Page.Rows)
439       Вызывает Row.Cells.SetNum(Columns)
442   Вызывает UpdateRenderableForNonTrivialChange()
443   Завершает вызов без значения
445 Иначе
445   Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UMidiStepSequence, Rows))
447     Перебор — for (auto& Page : StepTable.Pages)
449       Вызывает Page.Rows.SetNum(Rows)
450       Перебор — for (auto& Row : Page.Rows)
452         Вызывает Row.Cells.SetNum(Columns)
456     Вызывает StepTable.Notes.SetNum(Rows)
458     Вызывает UpdateRenderableForNonTrivialChange()
459     Завершает вызов без значения
461   Иначе
461     Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UMidiStepSequence, Pages))
463       Вызывает StepTable.Pages.SetNum(Pages)
465       Перебор — for (auto& Page : StepTable.Pages)
467         Вызывает Page.Rows.SetNum(Rows)
468         Перебор — for (auto& Row : Page.Rows)
470           Вызывает Row.Cells.SetNum(Columns)
474       Вызывает UpdateRenderableForNonTrivialChange()
475       Завершает вызов без значения
477     Иначе
477       Если (ChangedPropertyName == GET_MEMBER_NAME_CHECKED(UMidiStepSequence, CurrentPageNumber))
479         Вызывает SetClampedCurrentPageNumber(CurrentPageNumber)
480         Завершает вызов без значения
484 Объявляет — const FProperty* MemberChanged = PropertyChangedChainEvent.PropertyChain.GetHead()->GetValue();
485 Если (MemberChanged->GetFName() != GET_MEMBER_NAME_CHECKED(UMidiStepSequence, StepTable))
487   Завершает вызов без значения
491 Если (!RenderableSequenceTable)
493   Завершает вызов без значения
497 Объявляет — Harmonix::EPostEditAction PostEditAction = Harmonix::GetPropertyPostEditAction(PropertyChanged, PropertyChangeType);
499 Если (PostEditAction == Harmonix::EPostEditAction::UpdateTrivial)
502   Объявляет — FStepSequenceTable* CopyToStruct = *RenderableSequenceTable;
503   Вызывает Harmonix::CopyStructProperty(CopyToStruct, &StepTable, PropertyChangedChainEvent)
505 Иначе
505   Если (PostEditAction == Harmonix::EPostEditAction::UpdateNonTrivial)
507     Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657881"></a>

## UMidiStepSequence::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 513 · function

```
TSharedPtr<Audio::IProxyData> UMidiStepSequence::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 513–520

```
515 Если (!RenderableSequenceTable)
517   Записывает в RenderableSequenceTable значение MakeShared<FStepSequenceTableProxy::QueueType>(StepTable)
519 Возвращает MakeShared<FStepSequenceTableProxy>(RenderableSequenceTable)
```

<a id="sym-657882"></a>

## UMidiStepSequence::GetClampedCurrentPageNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 523 · function

```
const int32 UMidiStepSequence::GetClampedCurrentPageNumber()
```

Возвращает результат FMath::Clamp с аргументами CurrentPageNumber, 1, Pages. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает FMath::Clamp(CurrentPageNumber, 1, Pages)
```

<a id="sym-657883"></a>

## UMidiStepSequence::SetClampedCurrentPageNumber

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 528 · function

```
void UMidiStepSequence::SetClampedCurrentPageNumber(int32 InPageNumber)
```

AST · строки 528–531

```
530 Записывает в CurrentPageNumber значение FMath::Clamp(InPageNumber, 1, Pages)
```

<a id="sym-657884"></a>

## UMidiStepSequence::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 534 · function

```
void UMidiStepSequence::UpdateRenderableForNonTrivialChange()
```

AST · строки 534–542

```
537 Если (!RenderableSequenceTable)
539   Завершает вызов без значения
541 Вызывает RenderableSequenceTable->SetNewSettings(StepTable)
```

<a id="sym-657885"></a>

## FStepSequenceNote::NetSerialize

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStepSequence.cpp, строка 544 · function

```
bool FStepSequenceNote::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 544–551

```
546 Операция — Ar << NoteNumber
547 Операция — Ar << Velocity
549 Записывает в bOutSuccess значение true
550 Возвращает true
```

<a id="sym-657886"></a>

## HarmonixMetasound::DEFINE_LOG_CATEGORY

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 14 · prototype

```
HarmonixMetasound::DEFINE_LOG_CATEGORY(LogMidiStreamDataType)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-657887"></a>

## HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 18 · function

```
HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent(const FMidiVoiceGeneratorBase * Owner,const FMidiMsg & Message)
```

AST · строки 18–21

```
19 Инициализирует — : FMidiStreamEvent(Owner != nullptr ? Owner->GetIdBits() : static_cast<uint32>(0), Message)
20 Пустое тело функции.
```

<a id="sym-657888"></a>

## HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 23 · function

```
HarmonixMetasound::FMidiStreamEvent::FMidiStreamEvent(const uint32 OwnerId,const FMidiMsg & Message)
```

AST · строки 23–27

```
24 Инициализирует — : MidiMessage(Message) , VoiceId(OwnerId, MidiMessage)
26 Пустое тело функции.
```

<a id="sym-657889"></a>

## HarmonixMetasound::FMidiStream::SetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 29 · function

```
void HarmonixMetasound::FMidiStream::SetClock(const FMidiClock & InClock)
```

AST · строки 29–32

```
31 Записывает в Clock значение InClock.AsWeak()
```

<a id="sym-657890"></a>

## HarmonixMetasound::FMidiStream::ResetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 34 · function

```
void HarmonixMetasound::FMidiStream::ResetClock()
```

Передаёт управление Clock.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Clock.Reset()
```

<a id="sym-657891"></a>

## HarmonixMetasound::FMidiStream::GetClock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 39 · function

```
TSharedPtr<const FMidiClock,ESPMode::NotThreadSafe> HarmonixMetasound::FMidiStream::GetClock() const
```

Возвращает результат Clock.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает Clock.Pin()
```

<a id="sym-657892"></a>

## HarmonixMetasound::FMidiStream::PrepareBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 45 · function

```
void HarmonixMetasound::FMidiStream::PrepareBlock()
```

Передаёт управление EventsInBlock.Empty с аргументами 32. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает EventsInBlock.Empty(32)
```

<a id="sym-657893"></a>

## HarmonixMetasound::FMidiStream::AddMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 50 · function

```
void HarmonixMetasound::FMidiStream::AddMidiEvent(const FMidiStreamEvent & Event)
```

AST · строки 50–55

```
52 Вызывает check (EventsInBlock.IsEmpty() || EventsInBlock.Last().BlockSampleFrameIndex <= Event.BlockSampleFrameIndex)
53 Вызывает EventsInBlock.Add(Event)
54 Вызывает TrackNote(Event)
```

<a id="sym-657894"></a>

## HarmonixMetasound::FMidiStream::InsertMidiEvent

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 57 · function

```
void HarmonixMetasound::FMidiStream::InsertMidiEvent(const FMidiStreamEvent & Event)
```

AST · строки 57–62

```
59 Объявляет — int32 AtIndex = Algo::UpperBound(EventsInBlock, Event, [](const FMidiStreamEvent& NewEvent, const FMidiStreamEvent& ExistingEvent){ return NewEvent.BlockSampleFrameIndex < ExistingEvent.BlockSampleFrameIndex; });
60 Вызывает EventsInBlock.Insert(Event, AtIndex)
61 Вызывает TrackNote(Event)
```

<a id="sym-657895"></a>

## HarmonixMetasound::FMidiStream::InsertMidiEvent::__anond0e36f100102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 59 · function

```
HarmonixMetasound::FMidiStream::InsertMidiEvent::__anond0e36f100102(const FMidiStreamEvent& NewEvent, const FMidiStreamEvent& ExistingEvent)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает NewEvent.BlockSampleFrameIndex < ExistingEvent.BlockSampleFrameIndex
```

<a id="sym-657896"></a>

## HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 64 · function

```
void HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn(const FMidiStreamEvent & Event)
```

AST · строки 64–75

```
66 Вызывает check(Event.MidiMessage.IsNoteOff())
67 Объявляет — int32 NumRemoved = EventsInBlock.RemoveAll([&](const FMidiStreamEvent& EventInList) { return EventInList.MidiMessage.IsNoteOn() && EventInList.GetVoiceId() == Event.GetVoiceId(); });
71 Если (NumRemoved == 0)
73   Вызывает AddMidiEvent(Event)
```

<a id="sym-657897"></a>

## HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn::__anond0e36f100202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 68 · function

```
HarmonixMetasound::FMidiStream::AddNoteOffEventOrCancelPendingNoteOn::__anond0e36f100202(const FMidiStreamEvent& EventInList)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [&]
69 Возвращает EventInList.MidiMessage.IsNoteOn() && EventInList.GetVoiceId() == Event.GetVoiceId()
```

<a id="sym-657898"></a>

## HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 77 · function

```
void HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn(const FMidiStreamEvent & Event)
```

AST · строки 77–88

```
79 Вызывает check(Event.MidiMessage.IsNoteOff())
80 Объявляет — int32 NumRemoved = EventsInBlock.RemoveAll([&](const FMidiStreamEvent& EventInList) { return EventInList.MidiMessage.IsNoteOn() && EventInList.GetVoiceId() == Event.GetVoiceId(); });
84 Если (NumRemoved == 0)
86   Вызывает InsertMidiEvent(Event)
```

<a id="sym-657899"></a>

## HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn::__anond0e36f100302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 81 · function

```
HarmonixMetasound::FMidiStream::InsertNoteOffEventOrCancelPendingNoteOn::__anond0e36f100302(const FMidiStreamEvent& EventInList)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&]
82 Возвращает EventInList.MidiMessage.IsNoteOn() && EventInList.GetVoiceId() == Event.GetVoiceId()
```

<a id="sym-657900"></a>

## HarmonixMetasound::FMidiStream::GetMidiTrackText

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 90 · function

```
const FString * HarmonixMetasound::FMidiStream::GetMidiTrackText(int32 TrackNumber,int32 TextIndex) const
```

AST · строки 90–108

```
92 Если (!MidiFileSourceOfEvents || TrackNumber < 0 || TextIndex < 0)
94   Возвращает nullptr
97 Объявляет — TSharedPtr<FMidiFileData> MidiFile = MidiFileSourceOfEvents->GetMidiFile();
98 Если (TrackNumber >= MidiFile->Tracks.Num())
100   Возвращает nullptr
102 Объявляет — const FMidiTextRepository* Repository = MidiFile->Tracks[TrackNumber].GetTextRepository();
103 Если (TextIndex >= Repository->Num())
105   Возвращает nullptr
107 Возвращает &(*Repository)[TextIndex]
```

<a id="sym-657901"></a>

## HarmonixMetasound::FMidiStream::Copy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 110 · function

```
void HarmonixMetasound::FMidiStream::Copy(const FMidiStream & From,FMidiStream & To,const FEventFilter & Filter,const FEventTransformer & Transformer)
```

AST · строки 110–132

```
113 Если (const TSharedPtr<const FMidiClock, ESPMode::NotThreadSafe> FromClock = From.GetClock())
115   Вызывает To.SetClock(*FromClock)
119 Вызывает To.EventsInBlock.Reset()
122 Записывает в To.ActiveNotes значение From.ActiveNotes
125 Перебор — for (const FMidiStreamEvent& Event : From.GetEventsInBlock())
127   Если (Filter(Event))
129     Вызывает To.AddMidiEvent(Transformer(Event))
```

<a id="sym-657902"></a>

## HarmonixMetasound::FMidiStream::Merge

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 134 · function

```
void HarmonixMetasound::FMidiStream::Merge(const FMidiStream & From,FMidiStream & To,const FEventFilter & Filter,const FEventTransformer & Transformer)
```

AST · строки 134–173

```
136 Если (!ensure(&From != &To))
138   Завершает вызов без значения
141 Объявляет — const auto FromClock = From.GetClock();
142 Объявляет — const auto ToClock = To.GetClock();
145 Если (FromClock.IsValid() && !ToClock.IsValid())
147   Вызывает To.SetClock(*FromClock)
151 Перебор — for (const FMidiStreamEvent& Event : From.GetEventsInBlock())
153   Если (Filter(Event))
155     Вызывает To.InsertMidiEvent(Transformer(Event))
161 Перебор — for (const FMidiStreamEvent& ActiveNote : From.ActiveNotes)
163   Вызывает check(ActiveNote.MidiMessage.IsNoteOn())
165   Если (!To.ActiveNotes.ContainsByPredicate([&ActiveNote](const FMidiStreamEvent& TrackedEvent) { return ActiveNote.TrackIndex == TrackedEvent.TrackIndex && ActiveNote.VoiceId == TrackedEvent.GetVoiceId(); }))
170     Вызывает To.ActiveNotes.Add(Transformer(ActiveNote))
```

<a id="sym-657903"></a>

## HarmonixMetasound::FMidiStream::Merge::__anond0e36f100402

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 166 · function

```
HarmonixMetasound::FMidiStream::Merge::__anond0e36f100402(const FMidiStreamEvent& TrackedEvent)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [&ActiveNote]
167 Возвращает ActiveNote.TrackIndex == TrackedEvent.TrackIndex && ActiveNote.VoiceId == TrackedEvent.GetVoiceId()
```

<a id="sym-657904"></a>

## HarmonixMetasound::FMidiStream::Merge

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 175 · function

```
void HarmonixMetasound::FMidiStream::Merge(const FMidiStream & FromA,const FMidiStream & FromB,FMidiStream & To,const FEventFilter & Filter,const FEventTransformer & Transformer)
```

AST · строки 175–197

```
183 Вызывает To.ActiveNotes.Empty()
186 Вызывает Merge(FromA, To, Filter, Transformer)
189 Объявляет — const auto RemapTransform = [&To, &Transformer](const FMidiStreamEvent& Event) { FMidiStreamEvent TransformedEvent = Transformer(Event); const uint32 GeneratorId = TransformedEvent.GetVoiceId().GetGeneratorId(); TransformedEvent.VoiceId.ReassignGenerator(To.GeneratorMap.FindOrAdd(GeneratorId).GetIdBits()); return TransformedEvent; };
196 Вызывает Merge(FromB, To, Filter, RemapTransform)
```

<a id="sym-657905"></a>

## HarmonixMetasound::FMidiStream::Merge::__anond0e36f100502

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 190 · function

```
HarmonixMetasound::FMidiStream::Merge::__anond0e36f100502(const FMidiStreamEvent& Event)
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [&To, &Transformer]
191 Объявляет — FMidiStreamEvent TransformedEvent = Transformer(Event);
192 Объявляет — const uint32 GeneratorId = TransformedEvent.GetVoiceId().GetGeneratorId();
193 Вызывает TransformedEvent.VoiceId.ReassignGenerator(To.GeneratorMap.FindOrAdd(GeneratorId).GetIdBits())
194 Возвращает TransformedEvent
```

<a id="sym-657906"></a>

## HarmonixMetasound::FMidiStream::NoteIsActive

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 199 · function

```
bool HarmonixMetasound::FMidiStream::NoteIsActive(const FMidiStreamEvent & Event) const
```

AST · строки 199–205

```
201 Возвращает ActiveNotes.ContainsByPredicate([&Event](const FMidiStreamEvent& ActiveNote) { return Event.TrackIndex == ActiveNote.TrackIndex && Event.GetVoiceId() == ActiveNote.GetVoiceId(); })
```

<a id="sym-657907"></a>

## HarmonixMetasound::FMidiStream::NoteIsActive::__anond0e36f100602

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 202 · function

```
HarmonixMetasound::FMidiStream::NoteIsActive::__anond0e36f100602(const FMidiStreamEvent& ActiveNote)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [&Event]
203 Возвращает Event.TrackIndex == ActiveNote.TrackIndex && Event.GetVoiceId() == ActiveNote.GetVoiceId()
```

<a id="sym-657908"></a>

## HarmonixMetasound::FMidiStream::TrackNote

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 207 · function

```
void HarmonixMetasound::FMidiStream::TrackNote(const FMidiStreamEvent & Event)
```

AST · строки 207–244

```
209 Если (!Event.MidiMessage.IsNoteMessage())
211   Завершает вызов без значения
214 Если (Event.MidiMessage.IsNoteOn())
216   Объявляет — const int32 TrackIndex = Event.TrackIndex;
217   Объявляет — const FMidiVoiceId VoiceId = Event.GetVoiceId();
219   Если (!ActiveNotes.ContainsByPredicate([TrackIndex, VoiceId](const HarmonixMetasound::FMidiStreamEvent& TrackedEvent) { return TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId(); }))
224     Вызывает ActiveNotes.Add(Event)
227 Иначе
227   Если (Event.MidiMessage.IsNoteOff())
229     Объявляет — const int32 TrackIndex = Event.TrackIndex;
230     Объявляет — const FMidiVoiceId VoiceId = Event.GetVoiceId();
232     Вызывает ActiveNotes.RemoveAll([TrackIndex, VoiceId](const HarmonixMetasound::FMidiStreamEvent& TrackedEvent) { return TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId(); })
240   Иначе
242     Вызывает ActiveNotes.Reset()
```

<a id="sym-657909"></a>

## HarmonixMetasound::FMidiStream::TrackNote::__anond0e36f100702

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 220 · function

```
HarmonixMetasound::FMidiStream::TrackNote::__anond0e36f100702(const HarmonixMetasound::FMidiStreamEvent& TrackedEvent)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [TrackIndex, VoiceId]
221 Возвращает TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId()
```

<a id="sym-657910"></a>

## HarmonixMetasound::FMidiStream::TrackNote::__anond0e36f100802

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStream.cpp, строка 233 · function

```
HarmonixMetasound::FMidiStream::TrackNote::__anond0e36f100802(const HarmonixMetasound::FMidiStreamEvent& TrackedEvent)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [TrackIndex, VoiceId]
234 Возвращает TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId()
```

<a id="sym-657911"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStutterSequence.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMIDIStutterSequence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-657912"></a>

## DEFINE_AUDIORENDERABLE_ASSET

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStutterSequence.cpp, строка 12 · function

```
DEFINE_AUDIORENDERABLE_ASSET(HarmonixMetasound,FStutterSequenceAsset,StutterSequenceAsset,UMidiStutterSequence)
```

Границы Ctags · строки 12–49

```
17 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
19 Объявляет — const FProperty* PropertyChanged = PropertyChangedChainEvent.Property;
20 Объявляет — const EPropertyChangeType::Type PropertyChangeType = PropertyChangedChainEvent.ChangeType;
23 Объявляет — const FProperty* MemberChanged = PropertyChangedChainEvent.PropertyChain.GetHead()->GetValue();
24 Если (MemberChanged->GetFName() != GET_MEMBER_NAME_CHECKED(UMidiStutterSequence, StutterTable))
26   Завершает вызов без значения
30 Если (!RenderableStutterTable)
32   Завершает вызов без значения
36 Объявляет — Harmonix::EPostEditAction PostEditAction = Harmonix::GetPropertyPostEditAction(PropertyChanged, PropertyChangeType);
38 Если (PostEditAction == Harmonix::EPostEditAction::UpdateTrivial)
41   Объявляет — FStutterSequenceTable* CopyToStruct = *RenderableStutterTable;
42   Вызывает Harmonix::CopyStructProperty(CopyToStruct, &StutterTable, PropertyChangedChainEvent)
44 Иначе
44   Если (PostEditAction == Harmonix::EPostEditAction::UpdateNonTrivial)
46     Вызывает UpdateRenderableForNonTrivialChange()
```

<a id="sym-657913"></a>

## UMidiStutterSequence::CreateProxyData

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStutterSequence.cpp, строка 52 · function

```
TSharedPtr<Audio::IProxyData> UMidiStutterSequence::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 52–59

```
54 Если (!RenderableStutterTable)
56   Записывает в RenderableStutterTable значение MakeShared<FStutterSequenceTableProxy::QueueType>(StutterTable)
58 Возвращает MakeShared<FStutterSequenceTableProxy>(RenderableStutterTable)
```

<a id="sym-657914"></a>

## UMidiStutterSequence::UpdateRenderableForNonTrivialChange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MidiStutterSequence.cpp, строка 61 · function

```
void UMidiStutterSequence::UpdateRenderableForNonTrivialChange()
```

AST · строки 61–69

```
64 Если (!RenderableStutterTable)
66   Завершает вызов без значения
68 Вызывает RenderableStutterTable->SetNewSettings(StutterTable)
```

<a id="sym-657915"></a>

## FMusicTimeInterval::FMusicTimeInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 6 · prototype

```
FMusicTimeInterval::FMusicTimeInterval()
```

Явное объявление · строки 6–6

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-657916"></a>

## FMusicTimeInterval::FMusicTimeInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 8 · function

```
FMusicTimeInterval::FMusicTimeInterval(EMidiClockSubdivisionQuantization InInterval,EMidiClockSubdivisionQuantization InOffset,int32 InIntervalMultiplier,int32 InOffsetMultiplier)
```

AST · строки 8–15

```
9 Инициализирует — : Interval(InInterval) , Offset(InOffset) , IntervalMultiplier(InIntervalMultiplier) , OffsetMultiplier(InOffsetMultiplier)
13 Пустое тело функции.
```

<a id="sym-657917"></a>

## FMusicTimeInterval::GetIntervalBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 17 · function

```
float FMusicTimeInterval::GetIntervalBeats(const FTimeSignature & TimeSignature) const
```

AST · строки 17–20

```
19 Возвращает Harmonix::Midi::Constants::SubdivisionToBeats(Interval, TimeSignature) * IntervalMultiplier
```

<a id="sym-657918"></a>

## FMusicTimeInterval::GetOffsetBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 22 · function

```
float FMusicTimeInterval::GetOffsetBeats(const FTimeSignature & TimeSignature) const
```

AST · строки 22–33

```
24 Объявляет — const float IntervalBeats = GetIntervalBeats(TimeSignature);
26 Если (FMath::IsNearlyZero(IntervalBeats))
28   Возвращает 0.0f
31 Объявляет — const float OffsetBeats = Harmonix::Midi::Constants::SubdivisionToBeats(Offset, TimeSignature) * OffsetMultiplier;
32 Возвращает FMath::Fmod(OffsetBeats, IntervalBeats)
```

<a id="sym-657919"></a>

## Harmonix::IncrementTimestampByBeats

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 37 · function

```
void Harmonix::IncrementTimestampByBeats(FMusicTimestamp & Timestamp,float Beats,const FTimeSignature & TimeSignature)
```

AST · строки 37–55

```
40 Если (TimeSignature.Numerator == 0)
42   Завершает вызов без значения
46 Обновляет Timestamp.Beat операцией += с Beats
50 Цикл с условием — while (Timestamp.Beat >= static_cast<float>(TimeSignature.Numerator + 1))
52   Операция — ++Timestamp.Bar
53   Обновляет Timestamp.Beat операцией -= с TimeSignature.Numerator
```

<a id="sym-657920"></a>

## Harmonix::IncrementTimestampByInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 57 · function

```
void Harmonix::IncrementTimestampByInterval(FMusicTimestamp & Timestamp,const FMusicTimeInterval & Interval,const FTimeSignature & TimeSignature)
```

AST · строки 57–71

```
63 Объявляет — const float IntervalBeats = Interval.GetIntervalBeats(TimeSignature);
65 Если (FMath::IsNearlyZero(IntervalBeats))
67   Завершает вызов без значения
70 Вызывает IncrementTimestampByBeats(Timestamp, IntervalBeats, TimeSignature)
```

<a id="sym-657921"></a>

## Harmonix::IncrementTimestampByOffset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimeInterval.cpp, строка 73 · function

```
void Harmonix::IncrementTimestampByOffset(FMusicTimestamp & Timestamp,const FMusicTimeInterval & Interval,const FTimeSignature & TimeSignature)
```

AST · строки 73–87

```
79 Объявляет — const float OffsetBeats = Interval.GetOffsetBeats(TimeSignature);
81 Если (FMath::IsNearlyZero(OffsetBeats))
83   Завершает вызов без значения
86 Вызывает IncrementTimestampByBeats(Timestamp, OffsetBeats, TimeSignature)
```

<a id="sym-657922"></a>

## UMusicTimestampBlueprintLibrary::IsMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimestamp.cpp, строка 9 · function

```
bool UMusicTimestampBlueprintLibrary::IsMusicTimestamp(const FMetaSoundOutput & Output)
```

AST · строки 9–12

```
11 Возвращает Output.IsType<FMusicTimestamp>()
```

<a id="sym-657923"></a>

## UMusicTimestampBlueprintLibrary::GetMusicTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTimestamp.cpp, строка 14 · function

```
FMusicTimestamp UMusicTimestampBlueprintLibrary::GetMusicTimestamp(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 14–19

```
16 Объявляет — FMusicTimestamp Timestamp;
17 Записывает в Success значение Output.Get(Timestamp)
18 Возвращает Timestamp
```

<a id="sym-657924"></a>

## HarmonixMetasound::FMusicTransportEventStream::FMusicTransportEventStream

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 14 · function

```
HarmonixMetasound::FMusicTransportEventStream::FMusicTransportEventStream(const FOperatorSettings & InSettings)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-657925"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 18 · function

```
void HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest(EMusicPlayerTransportRequest InRequest,int32 AtSampleIndex)
```

AST · строки 18–42

```
20 Объявляет — const FRequestEvent NewEvent({ AtSampleIndex, InRequest });
21 Вызывает TransportEventsThisBlock.Insert(NewEvent, Algo::UpperBoundBy(TransportEventsThisBlock, AtSampleIndex, [](const FRequestEvent& In){ return In.SampleIndex; }))
24 Вызывает check(TransportEventsThisBlock.Num() > 0)
26 Выбор ветви — switch (const EMusicPlayerTransportRequest LastRequest = TransportEventsThisBlock.Last().Request)
28   Ветка EMusicPlayerTransportRequest::Prepare
29   Ветка EMusicPlayerTransportRequest::Play
30   Ветка EMusicPlayerTransportRequest::Pause
31   Ветка EMusicPlayerTransportRequest::Continue
32   Ветка EMusicPlayerTransportRequest::Stop
33   Ветка EMusicPlayerTransportRequest::Kill
34     Записывает в LastTransportStateRequest значение LastRequest
35     Выходит из ближайшего цикла или switch — break;
36   Ветка EMusicPlayerTransportRequest::None
37   Ветка EMusicPlayerTransportRequest::Seek
38   Ветка EMusicPlayerTransportRequest::Count
39   Ветка default
40     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-657926"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest::__anon295d3caf0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 21 · function

```
HarmonixMetasound::FMusicTransportEventStream::AddTransportRequest::__anon295d3caf0102(const FRequestEvent& In)
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — []
21 Возвращает In.SampleIndex
```

<a id="sym-657927"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 44 · function

```
void HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest(int32 AtSampleIndex,const FMusicSeekTarget & Target)
```

AST · строки 44–49

```
46 Записывает в NextSeekDestination значение Target
47 Объявляет — FRequestEvent NewEvent({ AtSampleIndex, EMusicPlayerTransportRequest::Seek });
48 Вызывает TransportEventsThisBlock.Insert(NewEvent, Algo::UpperBoundBy(TransportEventsThisBlock, AtSampleIndex, [](const FRequestEvent& In) { return In.SampleIndex; }))
```

<a id="sym-657928"></a>

## HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest::__anon295d3caf0202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 48 · function

```
HarmonixMetasound::FMusicTransportEventStream::AddSeekRequest::__anon295d3caf0202(const FRequestEvent& In)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает In.SampleIndex
```

<a id="sym-657929"></a>

## HarmonixMetasound::FMusicTransportEventStream::AdvanceBlock

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 51 · function

```
void HarmonixMetasound::FMusicTransportEventStream::AdvanceBlock()
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-657930"></a>

## HarmonixMetasound::FMusicTransportEventStream::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 56 · function

```
void HarmonixMetasound::FMusicTransportEventStream::Reset()
```

Передаёт управление TransportEventsThisBlock.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает TransportEventsThisBlock.Empty()
```

<a id="sym-657931"></a>

## HarmonixMetasound::FMusicTransportControllable::FMusicTransportControllable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 61 · function

```
HarmonixMetasound::FMusicTransportControllable::FMusicTransportControllable(EMusicPlayerTransportState InitialState)
```

AST · строки 61–64

```
62 Инициализирует — : TransportState(InitialState)
63 Пустое тело функции.
```

<a id="sym-657932"></a>

## HarmonixMetasound::FMusicTransportControllable::Init

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 66 · function

```
void HarmonixMetasound::FMusicTransportControllable::Init(const FMusicTransportEventStream & TransportEventStream,FTransportInitFn && InitFn)
```

AST · строки 66–77

```
68 Объявляет — const EMusicPlayerTransportRequest LastTransportStateRequest = TransportEventStream.GetLastTransportStateRequest();
70 Если (LastTransportStateRequest == FMusicTransportEventStream::InitialTransportStateRequest)
72   Завершает вызов без значения
75 Объявляет — const EMusicPlayerTransportState DesiredState = GetDesiredState(LastTransportStateRequest);
76 Записывает в TransportState значение InitFn(DesiredState)
```

<a id="sym-657933"></a>

## HarmonixMetasound::FMusicTransportControllable::GetNextTransportState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 79 · function

```
EMusicPlayerTransportState HarmonixMetasound::FMusicTransportControllable::GetNextTransportState(EMusicPlayerTransportState DesiredState) const
```

AST · строки 79–106

```
81 Выбор ветви — switch (DesiredState)
83   Ветка EMusicPlayerTransportState::Invalid
84   Ветка EMusicPlayerTransportState::Preparing
85   Ветка EMusicPlayerTransportState::Prepared
86   Ветка EMusicPlayerTransportState::Stopping
87   Ветка EMusicPlayerTransportState::Killing
88     Возвращает EMusicPlayerTransportState::Prepared
90   Ветка EMusicPlayerTransportState::Starting
91   Ветка EMusicPlayerTransportState::Playing
92   Ветка EMusicPlayerTransportState::Continuing
93     Возвращает EMusicPlayerTransportState::Playing
95   Ветка EMusicPlayerTransportState::Seeking
96     Возвращает GetTransportState()
98   Ветка EMusicPlayerTransportState::Pausing
99   Ветка EMusicPlayerTransportState::Paused
100     Возвращает EMusicPlayerTransportState::Paused
102   Ветка default
103     Вызывает checkNoEntry()
104     Возвращает EMusicPlayerTransportState::Invalid
```

<a id="sym-657934"></a>

## HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 109 · function

```
void HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans(FMusicTransportEventStreamReadRef & InTransportPin,int32 InBlockSize,TransportSpanProcessor & Callback)
```

AST · строки 109–113

```
111 Объявляет — TransportSpanPostProcessor PostProcessor = [](int32, int32, EMusicPlayerTransportState) {};
112 Вызывает ExecuteTransportSpans(InTransportPin, InBlockSize, Callback, PostProcessor)
```

<a id="sym-657935"></a>

## HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans::__anon295d3caf0302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 111 · function

```
HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans::__anon295d3caf0302(int32, int32, EMusicPlayerTransportState)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Пустое тело функции.
```

<a id="sym-657936"></a>

## HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 115 · function

```
void HarmonixMetasound::FMusicTransportControllable::ExecuteTransportSpans(FMusicTransportEventStreamReadRef & InTransportPin,int32 InBlockSize,TransportSpanProcessor & Callback,TransportSpanPostProcessor & PostProcessor)
```

AST · строки 115–158

```
117 Объявляет — const FMusicTransportEventStream::FEventList& TransportChangesThisBlock = InTransportPin->GetTransportEventsInBlock();
117 Операция — ;
119 Если (TransportChangesThisBlock.IsEmpty())
121   Вызывает Callback(0, InBlockSize, TransportState)
122   Вызывает PostProcessor(0, InBlockSize, TransportState)
123   Завершает вызов без значения
126 Объявляет — int32 SampleIndex = 0;
128 Если (TransportChangesThisBlock[0].SampleIndex > 0)
131   Записывает в TransportState значение Callback(SampleIndex, TransportChangesThisBlock[0].SampleIndex, TransportState)
132   Вызывает PostProcessor(SampleIndex, TransportChangesThisBlock[0].SampleIndex, TransportState)
133   Записывает в SampleIndex значение TransportChangesThisBlock[0].SampleIndex
136 Цикл — for (int32 NextEventIndex = 0; SampleIndex < InBlockSize; ++NextEventIndex)
138   Объявляет — int32 SpanEnd = (NextEventIndex+1) < TransportChangesThisBlock.Num() ? FMath::Min(TransportChangesThisBlock[NextEventIndex+1].SampleIndex, InBlockSize) : InBlockSize;
142   Объявляет — const EMusicPlayerTransportState DesiredState = GetDesiredState(TransportChangesThisBlock[NextEventIndex].Request);
144   Если (DesiredState == EMusicPlayerTransportState::Seeking && IsEffectivelyStopped())
146     Записывает в bReceivedSeekWhileStopped значение true
149   Записывает в TransportState значение Callback(SampleIndex, SpanEnd, DesiredState)
150   Вызывает PostProcessor(SampleIndex, SpanEnd, TransportState)
151   Если (TransportState == EMusicPlayerTransportState::Starting || TransportState == EMusicPlayerTransportState::Playing)
153     Записывает в bReceivedSeekWhileStopped значение false
156   Записывает в SampleIndex значение SpanEnd
```

<a id="sym-657937"></a>

## HarmonixMetasound::FMusicTransportControllable::StateToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 160 · function

```
FString HarmonixMetasound::FMusicTransportControllable::StateToString(EMusicPlayerTransportState S)
```

AST · строки 160–177

```
162 Выбор ветви — switch (S)
164   Ветка EMusicPlayerTransportState::Invalid
164     Возвращает TEXT("Invalid")
165   Ветка EMusicPlayerTransportState::Preparing
165     Возвращает TEXT("Preparing")
166   Ветка EMusicPlayerTransportState::Prepared
166     Возвращает TEXT("Prepared")
167   Ветка EMusicPlayerTransportState::Starting
167     Возвращает TEXT("Starting")
168   Ветка EMusicPlayerTransportState::Playing
168     Возвращает TEXT("Playing")
169   Ветка EMusicPlayerTransportState::Seeking
169     Возвращает TEXT("Seeking")
170   Ветка EMusicPlayerTransportState::Pausing
170     Возвращает TEXT("Pausing")
171   Ветка EMusicPlayerTransportState::Paused
171     Возвращает TEXT("Paused")
172   Ветка EMusicPlayerTransportState::Continuing
172     Возвращает TEXT("Continuing")
173   Ветка EMusicPlayerTransportState::Stopping
173     Возвращает TEXT("Stopping")
174   Ветка EMusicPlayerTransportState::Killing
174     Возвращает TEXT("Killing")
176 Возвращает TEXT("<unknown>")
```

<a id="sym-657938"></a>

## HarmonixMetasound::FMusicTransportControllable::GetDesiredState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 179 · function

```
EMusicPlayerTransportState HarmonixMetasound::FMusicTransportControllable::GetDesiredState(EMusicPlayerTransportRequest Request) const
```

AST · строки 179–230

```
181 Выбор ветви — switch (Request)
183   Ветка EMusicPlayerTransportRequest::Prepare
184     Если (TransportState == EMusicPlayerTransportState::Invalid)
186       Возвращает EMusicPlayerTransportState::Preparing
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EMusicPlayerTransportRequest::Play
190     Если (TransportState == EMusicPlayerTransportState::Prepared)
192       Возвращает EMusicPlayerTransportState::Starting
194     Если (TransportState == EMusicPlayerTransportState::Paused)
196       Возвращает EMusicPlayerTransportState::Continuing
198     Выходит из ближайшего цикла или switch — break;
199   Ветка EMusicPlayerTransportRequest::Seek
200     Возвращает EMusicPlayerTransportState::Seeking
201   Ветка EMusicPlayerTransportRequest::Pause
202     Если (TransportState == EMusicPlayerTransportState::Playing)
204       Возвращает EMusicPlayerTransportState::Pausing
206     Выходит из ближайшего цикла или switch — break;
207   Ветка EMusicPlayerTransportRequest::Continue
208     Если (TransportState == EMusicPlayerTransportState::Paused)
210       Возвращает EMusicPlayerTransportState::Continuing
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EMusicPlayerTransportRequest::Stop
214     Если (TransportState == EMusicPlayerTransportState::Playing || TransportState == EMusicPlayerTransportState::Paused)
216       Возвращает EMusicPlayerTransportState::Stopping
218     Выходит из ближайшего цикла или switch — break;
219   Ветка EMusicPlayerTransportRequest::Kill
220     Если (TransportState == EMusicPlayerTransportState::Playing || TransportState == EMusicPlayerTransportState::Paused)
222       Возвращает EMusicPlayerTransportState::Killing
224     Выходит из ближайшего цикла или switch — break;
225   Ветка default
226     Выходит из ближайшего цикла или switch — break;
229 Возвращает TransportState
```

<a id="sym-657939"></a>

## HarmonixMetasound::FMusicTransportControllable::IsEffectivelyStopped

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 232 · function

```
bool HarmonixMetasound::FMusicTransportControllable::IsEffectivelyStopped() const
```

AST · строки 232–242

```
235 Операция — static_assert((uint32)EMusicPlayerTransportState::NumStates == 11);
237 Возвращает TransportState == EMusicPlayerTransportState::Invalid || TransportState == EMusicPlayerTransportState::Preparing || TransportState == EMusicPlayerTransportState::Prepared || TransportState == EMusicPlayerTransportState::Stopping || TransportState == EMusicPlayerTransportState::Killing
```

<a id="sym-657940"></a>

## HarmonixMetasound::MusicPlayerTransportStateToString

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/MusicTransport.cpp, строка 244 · function

```
FString HarmonixMetasound::MusicPlayerTransportStateToString(EMusicPlayerTransportState State)
```

AST · строки 244–261

```
246 Выбор ветви — switch (State)
248   Ветка EMusicPlayerTransportState::Invalid
248     Возвращает TEXT("Invalid")
249   Ветка EMusicPlayerTransportState::Preparing
249     Возвращает TEXT("Preparing")
250   Ветка EMusicPlayerTransportState::Prepared
250     Возвращает TEXT("Prepared")
251   Ветка EMusicPlayerTransportState::Starting
251     Возвращает TEXT("Starting")
252   Ветка EMusicPlayerTransportState::Playing
252     Возвращает TEXT("Playing")
253   Ветка EMusicPlayerTransportState::Seeking
253     Возвращает TEXT("Seeking")
254   Ветка EMusicPlayerTransportState::Pausing
254     Возвращает TEXT("Pausing")
255   Ветка EMusicPlayerTransportState::Paused
255     Возвращает TEXT("Paused")
256   Ветка EMusicPlayerTransportState::Continuing
256     Возвращает TEXT("Continuing")
257   Ветка EMusicPlayerTransportState::Stopping
257     Возвращает TEXT("Stopping")
258   Ветка EMusicPlayerTransportState::Killing
258     Возвращает TEXT("Killing")
260 Возвращает TEXT("<Unrecognized>")
```

<a id="sym-657941"></a>

## UTimeSignatureBlueprintLibrary::IsTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/TimeSignature.cpp, строка 11 · function

```
bool UTimeSignatureBlueprintLibrary::IsTimeSignature(const FMetaSoundOutput & Output)
```

AST · строки 11–14

```
13 Возвращает Output.IsType<FTimeSignature>()
```

<a id="sym-657942"></a>

## UTimeSignatureBlueprintLibrary::GetTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/DataTypes/TimeSignature.cpp, строка 16 · function

```
FTimeSignature UTimeSignatureBlueprintLibrary::GetTimeSignature(const FMetaSoundOutput & Output,bool & Success)
```

AST · строки 16–21

```
18 Объявляет — FTimeSignature TimeSignature;
19 Записывает в Success значение Output.Get(TimeSignature)
20 Возвращает TimeSignature
```

<a id="sym-657943"></a>

## HarmonixMetasound::MusicAssetInterface::GetVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.cpp, строка 19 · function

```
const FMetasoundFrontendVersion & HarmonixMetasound::MusicAssetInterface::GetVersion()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static const FMetasoundFrontendVersion Version = { AUDIO_PARAMETER_INTERFACE_NAMESPACE, { 1, 0 } };
22 Возвращает Version
```

<a id="sym-657944"></a>

## HarmonixMetasound::MusicAssetInterface::CreateInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.cpp, строка 35 · function

```
Audio::FParameterInterfacePtr HarmonixMetasound::MusicAssetInterface::CreateInterface()
```

AST · строки 35–124

```
37 Операция — struct FInterface : public Audio::FParameterInterface { FInterface() : Audio::FParameterInterface{ FrontendVersion.Name, FrontendVersion.Number.ToInterfaceVersion() } { using namespace Metasound; Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfacePlay", "Play"), LOCTEXT("HarmonixMusicAssetInterfacePlay_Description", "Starts the music playing."), GetMetasoundDataTypeName<FTrigger>(), PlayIn.Resolve(), FText(), 0 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfacePause", "Pause"), LOCTEXT("HarmonixMusicAssetInterfacePause_Description", "Pauses the music."), GetMetasoundDataTypeName<FTrigger>(), PauseIn.Resolve(), FText(), 1 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceContinue", "Continue"), LOCTEXT("HarmonixMusicAssetInterfaceContinue_Description", "Continues music that was paused."), GetMetasoundDataTypeName<FTrigger>(), ContinueIn.Resolve(), FText(), 2 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceStop", "Stop"), LOCTEXT("HarmonixMusicAssetInterfaceStop_Description", "Stops the music playback."), GetMetasoundDataTypeName<FTrigger>(), StopIn.Resolve(), FText(), 3 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceKill", "Kill"), LOCTEXT("HarmonixMusicAssetInterfaceKill_Description", "Kills the music playback."), GetMetasoundDataTypeName<FTrigger>(), KillIn.Resolve(), FText(), 4 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceSeek", "Seek"), LOCTEXT("HarmonixMusicAssetInterfaceSeek_Description", "Triggers a seek."), GetMetasoundDataTypeName<FTrigger>(), SeekIn.Resolve(), FText(), 5 }); Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceSeekTarget", "SeekTargetSeconds"), LOCTEXT("HarmonixMusicAssetInterfaceSeekTarget_Description", "The position the music should seek to."), GetMetasoundDataTypeName<float>(), SeekTargetSecondsIn.Resolve(), FText(), 6 }); Outputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceMidiClockOut", "MIDI Clock"), LOCTEXT("HarmonixMusicAssetInterfaceMidiClockOut_Description", "A MIDI Clock output to drive musical time."), GetMetasoundDataTypeName<HarmonixMetasound::FMidiClock>(), MidiClockOut.Resolve() }); } }
117 Объявляет — static Audio::FParameterInterfacePtr InterfacePtr;
118 Если (InterfacePtr.IsValid() == false)
120   Записывает в InterfacePtr значение MakeShared<FInterface>()
123 Возвращает InterfacePtr
```

<a id="sym-657945"></a>

## HarmonixMetasound::MusicAssetInterface::CreateInterface::FInterface::FInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.cpp, строка 39 · function

```
HarmonixMetasound::MusicAssetInterface::CreateInterface::FInterface::FInterface()
```

AST файла · строки 39–114

```
40 Инициализирует — : Audio::FParameterInterface{ FrontendVersion.Name, FrontendVersion.Number.ToInterfaceVersion() }
42 Объявляет — using namespace Metasound;
44 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfacePlay", "Play"), LOCTEXT("HarmonixMusicAssetInterfacePlay_Description", "Starts the music playing."), GetMetasoundDataTypeName<FTrigger>(), PlayIn.Resolve(), FText(), 0 })
53 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfacePause", "Pause"), LOCTEXT("HarmonixMusicAssetInterfacePause_Description", "Pauses the music."), GetMetasoundDataTypeName<FTrigger>(), PauseIn.Resolve(), FText(), 1 })
62 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceContinue", "Continue"), LOCTEXT("HarmonixMusicAssetInterfaceContinue_Description", "Continues music that was paused."), GetMetasoundDataTypeName<FTrigger>(), ContinueIn.Resolve(), FText(), 2 })
71 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceStop", "Stop"), LOCTEXT("HarmonixMusicAssetInterfaceStop_Description", "Stops the music playback."), GetMetasoundDataTypeName<FTrigger>(), StopIn.Resolve(), FText(), 3 })
80 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceKill", "Kill"), LOCTEXT("HarmonixMusicAssetInterfaceKill_Description", "Kills the music playback."), GetMetasoundDataTypeName<FTrigger>(), KillIn.Resolve(), FText(), 4 })
89 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceSeek", "Seek"), LOCTEXT("HarmonixMusicAssetInterfaceSeek_Description", "Triggers a seek."), GetMetasoundDataTypeName<FTrigger>(), SeekIn.Resolve(), FText(), 5 })
98 Вызывает Inputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceSeekTarget", "SeekTargetSeconds"), LOCTEXT("HarmonixMusicAssetInterfaceSeekTarget_Description", "The position the music should seek to."), GetMetasoundDataTypeName<float>(), SeekTargetSecondsIn.Resolve(), FText(), 6 })
107 Вызывает Outputs.Add( { LOCTEXT("HarmonixMusicAssetInterfaceMidiClockOut", "MIDI Clock"), LOCTEXT("HarmonixMusicAssetInterfaceMidiClockOut_Description", "A MIDI Clock output to drive musical time."), GetMetasoundDataTypeName<HarmonixMetasound::FMidiClock>(), MidiClockOut.Resolve() })
```

<a id="sym-657946"></a>

## HarmonixMetasound::RegisterHarmonixMetasoundMusicInterfaces

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.cpp, строка 128 · function

```
void HarmonixMetasound::RegisterHarmonixMetasoundMusicInterfaces()
```

AST · строки 128–132

```
130 Объявляет — Audio::IAudioParameterInterfaceRegistry& AudioParamRegistry = Audio::IAudioParameterInterfaceRegistry::Get();
131 Вызывает AudioParamRegistry.RegisterInterface(MusicAssetInterface::CreateInterface())
```

<a id="sym-657947"></a>

## HarmonixMetasound::MusicAssetInterface::GetVersion

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.h, строка 11 · prototype

```
const FMetasoundFrontendVersion & HarmonixMetasound::MusicAssetInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0658.md#sym-657943)

<a id="sym-657948"></a>

## HarmonixMetasound::MusicAssetInterface::CreateInterface

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.h, строка 12 · prototype

```
Audio::FParameterInterfacePtr HarmonixMetasound::MusicAssetInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0658.md#sym-657944)

<a id="sym-657949"></a>

## HarmonixMetasound::RegisterHarmonixMetasoundMusicInterfaces

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/Interfaces/HarmonixMusicInterfaces.h, строка 25 · prototype

```
void HarmonixMetasound::RegisterHarmonixMetasoundMusicInterfaces()
```

[Разбор связанной реализации](symbols-0658.md#sym-657946)

<a id="sym-657950"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiChannelFilter.cpp, строка 7 · function

```
void Harmonix::Midi::Ops::FMidiChannelFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 7–27

```
9 Объявляет — const auto Filter = [this](const HarmonixMetasound::FMidiStreamEvent& Event) { if (Event.MidiMessage.IsStd()) { const uint8 ChannelIdx = Event.MidiMessage.GetStdChannel(); check(ChannelIdx < 16); return GetChannelEnabled(ChannelIdx + 1); } // Pass non-std messages return true; };
23 Вызывает HarmonixMetasound::FMidiStream::Copy(InStream, OutStream, Filter)
26 Вызывает StuckNoteGuard.Process(InStream, OutStream, Filter)
```

<a id="sym-657951"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::Process::__anon21a70d490102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiChannelFilter.cpp, строка 10 · function

```
Harmonix::Midi::Ops::FMidiChannelFilter::Process::__anon21a70d490102(const HarmonixMetasound::FMidiStreamEvent& Event)
```

Лямбда AST · строки 10–20

```
9 Захват лямбды — [this]
11 Если (Event.MidiMessage.IsStd())
13   Объявляет — const uint8 ChannelIdx = Event.MidiMessage.GetStdChannel();
14   Вызывает check(ChannelIdx < 16)
15   Возвращает GetChannelEnabled(ChannelIdx + 1)
19 Возвращает true
```

<a id="sym-657952"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::SetChannelEnabled

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiChannelFilter.cpp, строка 29 · function

```
void Harmonix::Midi::Ops::FMidiChannelFilter::SetChannelEnabled(const uint8 Channel,const bool Enabled)
```

AST · строки 29–41

```
31 Объявляет — const uint16 ChannelMask = MidiChannelToBitmask(Channel);
33 Если (Enabled)
35   Обновляет EnabledChannels операцией |= с ChannelMask
37 Иначе
39   Обновляет EnabledChannels операцией &= с ~ChannelMask
```

<a id="sym-657953"></a>

## Harmonix::Midi::Ops::FMidiChannelFilter::GetChannelEnabled

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiChannelFilter.cpp, строка 43 · function

```
bool Harmonix::Midi::Ops::FMidiChannelFilter::GetChannelEnabled(const uint8 Channel) const
```

AST · строки 43–47

```
45 Объявляет — const uint16 ChannelMask = MidiChannelToBitmask(Channel);
46 Возвращает (EnabledChannels & ChannelMask) == ChannelMask
```

<a id="sym-657954"></a>

## Harmonix::Midi::Ops::FMidiNoteFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiNoteFilter.cpp, строка 7 · function

```
void Harmonix::Midi::Ops::FMidiNoteFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 7–43

```
9 Объявляет — const auto Filter = [this](const HarmonixMetasound::FMidiStreamEvent& Event) { // Note ons must pass note number and velocity check if (Event.MidiMessage.IsNoteOn()) { const uint8 NoteNumber = Event.MidiMessage.GetStdData1(); const uint8 Velocity = Event.MidiMessage.GetStdData2(); return NoteNumber >= MinNoteNumber && NoteNumber <= MaxNoteNumber && Velocity >= MinVelocity && Velocity <= MaxVelocity; } // Note offs must pass note number check if (Event.MidiMessage.IsNoteOff()) { const uint8 NoteNumber = Event.MidiMessage.GetStdData1(); return NoteNumber >= MinNoteNumber && NoteNumber <= MaxNoteNumber; } // Handle all notes off/kill if (Event.MidiMessage.IsNoteMessage()) { return true; } return IncludeOtherEvents.Get(); };
39 Вызывает HarmonixMetasound::FMidiStream::Copy(InStream, OutStream, Filter)
42 Вызывает StuckNoteGuard.Process(InStream, OutStream, Filter)
```

<a id="sym-657955"></a>

## Harmonix::Midi::Ops::FMidiNoteFilter::Process::__anon20a141660102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiNoteFilter.cpp, строка 10 · function

```
Harmonix::Midi::Ops::FMidiNoteFilter::Process::__anon20a141660102(const HarmonixMetasound::FMidiStreamEvent& Event)
```

Лямбда AST · строки 10–36

```
9 Захват лямбды — [this]
12 Если (Event.MidiMessage.IsNoteOn())
14   Объявляет — const uint8 NoteNumber = Event.MidiMessage.GetStdData1();
15   Объявляет — const uint8 Velocity = Event.MidiMessage.GetStdData2();
16   Возвращает NoteNumber >= MinNoteNumber && NoteNumber <= MaxNoteNumber && Velocity >= MinVelocity && Velocity <= MaxVelocity
23 Если (Event.MidiMessage.IsNoteOff())
25   Объявляет — const uint8 NoteNumber = Event.MidiMessage.GetStdData1();
26   Возвращает NoteNumber >= MinNoteNumber && NoteNumber <= MaxNoteNumber
30 Если (Event.MidiMessage.IsNoteMessage())
32   Возвращает true
35 Возвращает IncludeOtherEvents.Get()
```

<a id="sym-657956"></a>

## Harmonix::Midi::Ops::MidiChannelToBitmask

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiOps.cpp, строка 9 · function

```
uint16 Harmonix::Midi::Ops::MidiChannelToBitmask(const uint8 MidiChannel)
```

AST · строки 9–26

```
12 Если (MidiChannel == 0)
14   Возвращает AllChannelsOn
18 Если (MidiChannel > 16)
20   Вызывает UE_LOGF(LogHarmonixMidiOps, Warning, "Provided a MIDI channel > 16. You probably didn't mean to do that. Failing gracefully, probably.")
21   Возвращает AllChannelsOff
25 Возвращает 1 << (MidiChannel - 1)
```

<a id="sym-657957"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::FMidiStreamWriter

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiStreamWriter.cpp, строка 10 · function

```
Harmonix::Midi::Ops::FMidiStreamWriter::FMidiStreamWriter(TUniquePtr<FArchive> && InArchive)
```

AST · строки 10–12

```
11 Инициализирует — : Archive(MoveTemp(InArchive))
12 Пустое тело функции.
```

<a id="sym-657958"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiStreamWriter.cpp, строка 14 · function

```
void Harmonix::Midi::Ops::FMidiStreamWriter::Process(const FMidiStream & InStream)
```

AST · строки 14–28

```
16 Вызывает ensureMsgf(InStream.GetClock(), TEXT("Midi stream must have a midi clock for the MidiStreamWriter to process it"))
17 Если (TSharedPtr<const FMidiClock, ESPMode::NotThreadSafe> MidiClock = InStream.GetClock())
19   Объявляет — using namespace MidiClockMessageTypes;
20   Перебор — for (const FMidiClockEvent& ClockEvent : MidiClock->GetMidiClockEventsInBlock())
22     Если (const FAdvance* AsAdvance = ClockEvent.TryGet<MidiClockMessageTypes::FAdvance>())
24       Вызывает Process(InStream, AsAdvance->FirstTickToProcess, AsAdvance->LastTickToProcess())
```

<a id="sym-657959"></a>

## Harmonix::Midi::Ops::FMidiStreamWriter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiStreamWriter.cpp, строка 30 · function

```
void Harmonix::Midi::Ops::FMidiStreamWriter::Process(const FMidiStream & InStream,int32 FirstTickToProcess,int32 LastTickToProcess)
```

AST · строки 30–87

```
32 Объявляет — bool AddedEvents = false;
33 Перебор — for (const FMidiStreamEvent& MidiEvent : InStream.GetEventsInBlock())
35   Если (FirstTickToProcess <= MidiEvent.CurrentMidiTick && MidiEvent.CurrentMidiTick <= LastTickToProcess)
37     Объявляет — const int32 OffsetTick = MidiEvent.CurrentMidiTick - FirstTickToProcess;
38     Объявляет — const int32 MidiTick = NextWriteTick + OffsetTick;
39     Объявляет — FMidiTrack& MidiTrack = MidiTracks.FindOrAdd(MidiEvent.TrackIndex);
40     Если (MidiEvent.MidiMessage.IsText())
42       Объявляет — uint16 TextIndex = MidiEvent.MidiMessage.GetTextIndex();
43       Объявляет — const FString* EventText = InStream.GetMidiTrackText(MidiEvent.TrackIndex, TextIndex);
44       Если (EventText == nullptr)
46         Переходит к следующей итерации — continue;
51       Объявляет — FMidiTextRepository& TextRepository = *MidiTrack.GetTextRepository();
52       Если (!TextRepository.IsValidIndex(TextIndex))
54         Вызывает TextRepository.SetNum(TextIndex + 1)
55         Записывает в TextRepository[TextIndex] значение *EventText
59       Если (!ensure(TextRepository[TextIndex] == *EventText))
61         Записывает в TextRepository[TextIndex] значение *EventText
65       Вызывает MidiTrack.AddEvent(FMidiEvent(MidiTick, MidiEvent.MidiMessage))
66       Записывает в AddedEvents значение true
68     Иначе
70       Вызывает MidiTrack.AddEvent(FMidiEvent(MidiTick, MidiEvent.MidiMessage))
71       Записывает в AddedEvents значение true
76 Обновляет NextWriteTick операцией += с LastTickToProcess - FirstTickToProcess + 1
78 Если (AddedEvents)
80   Вызывает Archive->Seek(0)
81   Объявляет — FMidiWriter MidiWriter = FMidiWriter(*Archive);
82   Перебор — for (TPair<int32, const FMidiTrack&> Pair : MidiTracks)
84     Вызывает Pair.Value.WriteStdMidi(MidiWriter)
```

<a id="sym-657960"></a>

## Harmonix::Midi::Ops::FMidiTrackFilter::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiTrackFilter.cpp, строка 7 · function

```
void Harmonix::Midi::Ops::FMidiTrackFilter::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 7–32

```
9 Объявляет — const auto Filter = [this](const HarmonixMetasound::FMidiStreamEvent& Event) { ensure(Event.TrackIndex >= 0 && Event.TrackIndex <= UINT16_MAX); const uint16 TrackIndex = static_cast<uint16>(Event.TrackIndex); bool IncludeEvent = false; if (TrackIndex == 0) { IncludeEvent = IncludeConductorTrack; } else if (TrackIndex >= MinTrackIdx && TrackIndex <= MaxTrackIdx) { IncludeEvent = true; } return IncludeEvent; };
28 Вызывает HarmonixMetasound::FMidiStream::Copy(InStream, OutStream, Filter)
31 Вызывает StuckNoteGuard.Process(InStream, OutStream, Filter)
```

<a id="sym-657961"></a>

## Harmonix::Midi::Ops::FMidiTrackFilter::Process::__anond6ba59850102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiTrackFilter.cpp, строка 10 · function

```
Harmonix::Midi::Ops::FMidiTrackFilter::Process::__anond6ba59850102(const HarmonixMetasound::FMidiStreamEvent& Event)
```

Лямбда AST · строки 10–25

```
9 Захват лямбды — [this]
11 Вызывает ensure(Event.TrackIndex >= 0 && Event.TrackIndex <= UINT16_MAX)
12 Объявляет — const uint16 TrackIndex = static_cast<uint16>(Event.TrackIndex);
13 Объявляет — bool IncludeEvent = false;
15 Если (TrackIndex == 0)
17   Записывает в IncludeEvent значение IncludeConductorTrack
19 Иначе
19   Если (TrackIndex >= MinTrackIdx && TrackIndex <= MaxTrackIdx)
21     Записывает в IncludeEvent значение true
24 Возвращает IncludeEvent
```

<a id="sym-657962"></a>

## Harmonix::Midi::Ops::FMidiTrackFilter::SetTrackRange

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/MidiTrackFilter.cpp, строка 34 · function

```
void Harmonix::Midi::Ops::FMidiTrackFilter::SetTrackRange(const uint16 InMinTrackIdx,const uint16 InMaxTrackIdx,const bool InIncludeConductorTrack)
```

AST · строки 34–39

```
36 Записывает в MinTrackIdx значение FMath::Clamp(InMinTrackIdx, 0, UINT16_MAX)
37 Записывает в MaxTrackIdx значение FMath::Clamp(InMaxTrackIdx, MinTrackIdx, UINT16_MAX)
38 Записывает в IncludeConductorTrack значение InIncludeConductorTrack
```

<a id="sym-657963"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Enable

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 7 · function

```
void Harmonix::Midi::Ops::FPulseGenerator::Enable(const bool bEnable)
```

Выполняет присваивание Enabled из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в Enabled значение bEnable
```

<a id="sym-657964"></a>

## Harmonix::Midi::Ops::FPulseGenerator::SetInterval

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 12 · function

```
void Harmonix::Midi::Ops::FPulseGenerator::SetInterval(const FMusicTimeInterval & NewInterval)
```

AST · строки 12–18

```
14 Записывает в Interval значение NewInterval
17 Записывает в Interval.IntervalMultiplier значение FMath::Max(Interval.IntervalMultiplier, 1)
```

<a id="sym-657965"></a>

## Harmonix::Midi::Ops::FPulseGenerator::SetDutyCycle

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 20 · function

```
void Harmonix::Midi::Ops::FPulseGenerator::SetDutyCycle(float InDutyCycle)
```

AST · строки 20–23

```
22 Записывает в DutyCycle значение FMath::Clamp(InDutyCycle, 0.0f, 1.0f)
```

<a id="sym-657966"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 25 · function

```
void Harmonix::Midi::Ops::FPulseGenerator::Reset()
```

Передаёт управление NextPulses.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает NextPulses.Reset()
```

<a id="sym-657967"></a>

## Harmonix::Midi::Ops::FPulseGenerator::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 30 · function

```
void Harmonix::Midi::Ops::FPulseGenerator::Process(const HarmonixMetasound::FMidiClock & MidiClock,const TFunctionRef<void (const FPulseInfo &)> & TriggerPulseOn,const TFunctionRef<void (const FPulseInfo &)> & TriggerPulseOff)
```

AST · строки 30–149

```
35 Объявляет — bool bIntervalIsValid = Interval.Interval != EMidiClockSubdivisionQuantization::None;
36 Объявляет — bool bTimeSigIsValid = CurrentTimeSignature.Numerator > 0 && CurrentTimeSignature.Denominator > 0;
39 Если (NextPulses.IsEmpty())
41   Записывает в CurrentTimeSignature значение *MidiClock.GetSongMapEvaluator().GetTimeSignatureAtTick(MidiClock.GetLastProcessedMidiTick())
42   Записывает в bTimeSigIsValid значение CurrentTimeSignature.Numerator > 0 && CurrentTimeSignature.Denominator > 0
45   Объявляет — const FMusicTimestamp ClockCurrentTimestamp = MidiClock.GetMusicTimestampAtBlockOffset(0);
46   Объявляет — FPulse& PulseOn = NextPulses.Add_GetRef(FPulse::On(FMusicTimestamp()));
47   Записывает в PulseOn.Timestamp.Bar значение ClockCurrentTimestamp.Bar
48   Записывает в PulseOn.Timestamp.Beat значение 1
49   Вызывает IncrementTimestampByOffset(PulseOn.Timestamp, Interval, CurrentTimeSignature)
50   Цикл с условием — while (bIntervalIsValid && bTimeSigIsValid && PulseOn.Timestamp < ClockCurrentTimestamp)
52     Вызывает IncrementTimestampByInterval(PulseOn.Timestamp, Interval, CurrentTimeSignature)
56 Объявляет — using namespace HarmonixMetasound;
57 Объявляет — using namespace HarmonixMetasound::MidiClockMessageTypes;
59 Перебор — for (const FMidiClockEvent& ClockEvent : MidiClock.GetMidiClockEventsInBlock())
61   Если (const FAdvance* AsAdvance = ClockEvent.TryGet<FAdvance>())
63     Если (NextPulses.IsEmpty())
65       Завершает вызов без значения
69     Объявляет — FPulse Pulse = NextPulses[0];
70     Объявляет — int32 PulseTick = MidiClock.GetSongMapEvaluator().MusicTimestampToTick(Pulse.Timestamp);
72     Цикл с условием — while (bIntervalIsValid && bTimeSigIsValid && AsAdvance->LastTickToProcess() >= PulseTick)
74       Если (Pulse.Type == FPulse::EType::On)
76         Объявляет — FPulse NextPulseOff = FPulse::Off(Pulse.Timestamp);
77         Объявляет — const float IntervalBeats = Interval.GetIntervalBeats(CurrentTimeSignature);
78         Объявляет — const float DutyCycleClamped = FMath::Clamp(DutyCycle, 0.0f, 1.0f);
79         Вызывает IncrementTimestampByBeats(NextPulseOff.Timestamp, IntervalBeats * DutyCycleClamped, CurrentTimeSignature)
81         Объявляет — int32 NextPulseOffTick = MidiClock.GetSongMapEvaluator().MusicTimestampToTick(NextPulseOff.Timestamp);
84         Если (NextPulseOffTick > PulseTick)
86           Вызывает TriggerPulseOn({ ClockEvent.BlockFrameIndex, PulseTick })
87           Вызывает NextPulses.Add(NextPulseOff)
90         Объявляет — FPulse NextPulseOn = FPulse::On(Pulse.Timestamp);
91         Вызывает IncrementTimestampByInterval(NextPulseOn.Timestamp, Interval, CurrentTimeSignature)
92         Вызывает NextPulses.Add(NextPulseOn)
94         Вызывает NextPulses.RemoveAt(0)
96       Иначе
98         Вызывает TriggerPulseOff({ ClockEvent.BlockFrameIndex, PulseTick })
99         Вызывает NextPulses.RemoveAt(0)
102       Если (NextPulses.IsEmpty())
104         Выходит из ближайшего цикла или switch — break;
107       Записывает в Pulse значение NextPulses[0]
108       Записывает в PulseTick значение MidiClock.GetSongMapEvaluator().MusicTimestampToTick(Pulse.Timestamp)
111   Иначе
111     Если (const FTimeSignatureChange* AsTimeSigChange = ClockEvent.TryGet<FTimeSignatureChange>())
113       Записывает в CurrentTimeSignature значение AsTimeSigChange->TimeSignature
114       Записывает в bTimeSigIsValid значение CurrentTimeSignature.Numerator > 0 && CurrentTimeSignature.Denominator > 0
118       Перебор — for (FPulse& Pulse : NextPulses)
120         Записывает в Pulse.Timestamp значение MidiClock.GetSongMapEvaluator().TickToMusicTimestamp(AsTimeSigChange->Tick)
121         Вызывает IncrementTimestampByOffset(Pulse.Timestamp, Interval, CurrentTimeSignature)
124     Иначе
124       Если (const FLoop* AsLoop = ClockEvent.TryGet<FLoop>())
127         Перебор — for (FPulse& Pulse : NextPulses)
129           Записывает в Pulse.Timestamp значение MidiClock.GetSongMapEvaluator().TickToMusicTimestamp(AsLoop->FirstTickInLoop)
130           Вызывает IncrementTimestampByOffset(Pulse.Timestamp, Interval, CurrentTimeSignature)
133       Иначе
133         Если (const FSeek* AsSeek = ClockEvent.TryGet<FSeek>())
135           Перебор — for (FPulse& Pulse : NextPulses)
138             Объявляет — const FMusicTimestamp ClockCurrentTimestamp = MidiClock.GetSongMapEvaluator().TickToMusicTimestamp(AsSeek->NewNextTick);
139             Записывает в Pulse.Timestamp.Bar значение ClockCurrentTimestamp.Bar
140             Записывает в Pulse.Timestamp.Beat значение 1
141             Вызывает IncrementTimestampByOffset(Pulse.Timestamp, Interval, CurrentTimeSignature)
142             Цикл с условием — while (bIntervalIsValid && bTimeSigIsValid && Pulse.Timestamp < ClockCurrentTimestamp)
144               Вызывает IncrementTimestampByInterval(Pulse.Timestamp, Interval, CurrentTimeSignature)
```

<a id="sym-657968"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Reset

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 151 · function

```
void Harmonix::Midi::Ops::FMidiPulseGenerator::Reset()
```

AST · строки 151–156

```
153 Вызывает FPulseGenerator::Reset()
155 Вызывает LastNoteOn.Reset()
```

<a id="sym-657969"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 158 · function

```
void Harmonix::Midi::Ops::FMidiPulseGenerator::Process(const HarmonixMetasound::FMidiClock & MidiClock,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 158–191

```
160 Вызывает OutStream.PrepareBlock()
163 Если (GetInterval().Interval == EMidiClockSubdivisionQuantization::None && LastNoteOn.IsSet())
165   Вызывает check(LastNoteOn->MidiMessage.IsNoteOn())
166   Объявляет — const int32 NoteOffSample = 0;
169   Объявляет — const int32 NoteOffTick = MidiClock.GetNextTickToProcessAtBlockFrame(0);
171   Объявляет — FMidiMsg Msg{ FMidiMsg::CreateAllNotesOff() };
172   Объявляет — HarmonixMetasound::FMidiStreamEvent Event{ &VoiceGenerator, Msg };
173   Записывает в Event.BlockSampleFrameIndex значение NoteOffSample
174   Записывает в Event.AuthoredMidiTick значение NoteOffTick
175   Записывает в Event.CurrentMidiTick значение NoteOffTick
176   Записывает в Event.TrackIndex значение 1
177   Вызывает OutStream.InsertMidiEvent(Event)
179   Вызывает LastNoteOn.Reset()
182 Вызывает FPulseGenerator::Process(MidiClock, [this, &OutStream](const FPulseInfo& Pulse) { PulseNoteOn(Pulse.BlockFrameIndex, Pulse.Tick, OutStream); }, [this, &OutStream](const FPulseInfo& Pulse) { PulseNoteOff(Pulse.BlockFrameIndex, Pulse.Tick, OutStream); })
```

<a id="sym-657970"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Process::__anond3a04cf70102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 184 · function

```
Harmonix::Midi::Ops::FMidiPulseGenerator::Process::__anond3a04cf70102(const FPulseInfo& Pulse)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this, &OutStream]
185 Вызывает PulseNoteOn(Pulse.BlockFrameIndex, Pulse.Tick, OutStream)
```

<a id="sym-657971"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::Process::__anond3a04cf70202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 188 · function

```
Harmonix::Midi::Ops::FMidiPulseGenerator::Process::__anond3a04cf70202(const FPulseInfo& Pulse)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this, &OutStream]
189 Вызывает PulseNoteOff(Pulse.BlockFrameIndex, Pulse.Tick, OutStream)
```

<a id="sym-657972"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 193 · function

```
void Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOn(const int32 BlockFrameIndex,const int32 PulseTick,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 193–207

```
195 Если (Enabled)
197   Объявляет — FMidiMsg Msg{ FMidiMsg::CreateNoteOn(Channel - 1, NoteNumber, Velocity) };
198   Объявляет — HarmonixMetasound::FMidiStreamEvent Event{ &VoiceGenerator, Msg };
199   Записывает в Event.BlockSampleFrameIndex значение BlockFrameIndex
200   Записывает в Event.AuthoredMidiTick значение PulseTick
201   Записывает в Event.CurrentMidiTick значение PulseTick
202   Записывает в Event.TrackIndex значение Track
203   Вызывает OutStream.InsertMidiEvent(Event)
205   Вызывает LastNoteOn.Emplace(MoveTemp(Event))
```

<a id="sym-657973"></a>

## Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOff

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/PulseGenerator.cpp, строка 209 · function

```
void Harmonix::Midi::Ops::FMidiPulseGenerator::PulseNoteOff(const int32 BlockFrameIndex,const int32 PulseTick,HarmonixMetasound::FMidiStream & OutStream)
```

AST · строки 209–228

```
212 Если (LastNoteOn.IsSet())
214   Вызывает check(LastNoteOn->MidiMessage.IsNoteOn())
216   Объявляет — const int32 NoteOffTick = PulseTick;
218   Объявляет — FMidiMsg Msg{ FMidiMsg::CreateNoteOff(LastNoteOn->MidiMessage.GetStdChannel(), LastNoteOn->MidiMessage.GetStdData1()) };
219   Объявляет — HarmonixMetasound::FMidiStreamEvent Event{ &VoiceGenerator, Msg };
220   Записывает в Event.BlockSampleFrameIndex значение BlockFrameIndex
221   Записывает в Event.AuthoredMidiTick значение PulseTick
222   Записывает в Event.CurrentMidiTick значение PulseTick
223   Записывает в Event.TrackIndex значение LastNoteOn->TrackIndex
224   Вызывает OutStream.InsertMidiEvent(Event)
226   Вызывает LastNoteOn.Reset()
```

<a id="sym-657974"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::Process

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 7 · function

```
void Harmonix::Midi::Ops::FStuckNoteGuard::Process(const HarmonixMetasound::FMidiStream & InStream,HarmonixMetasound::FMidiStream & OutStream,const FIncludeNotePredicate & Predicate)
```

AST · строки 7–30

```
12 Вызывает TrackNotes(InStream, Predicate)
15 Цикл — for (auto It = ActiveNotes.CreateIterator(); It; ++It)
17   Если (!Predicate(*It))
20     Вызывает check(It->MidiMessage.IsNoteOn())
21     Объявляет — const uint8 Channel = It->MidiMessage.GetStdChannel();
22     Объявляет — const uint8 NoteNumber = It->MidiMessage.GetStdData1();
23     Объявляет — HarmonixMetasound::FMidiStreamEvent NoteOffEvent{ It->GetVoiceId().GetGeneratorId(), FMidiMsg::CreateNoteOff(Channel, NoteNumber) };
24     Вызывает OutStream.InsertMidiEvent(NoteOffEvent)
27     Вызывает It.RemoveCurrent()
```

<a id="sym-657975"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 32 · function

```
void Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes(const HarmonixMetasound::FMidiStream & StreamToCompare,const FUnstickNoteFn & UnstickNoteFn)
```

AST · строки 32–44

```
34 Вызывает TrackNotes(StreamToCompare, [](const HarmonixMetasound::FMidiStreamEvent&) { return true; })
36 Цикл — for (auto It = ActiveNotes.CreateIterator(); It; ++It)
38   Если (!StreamToCompare.NoteIsActive(*It))
40     Вызывает UnstickNoteFn(*It)
41     Вызывает It.RemoveCurrent()
```

<a id="sym-657976"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes::__anon10e612ba0102

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 34 · function

```
Harmonix::Midi::Ops::FStuckNoteGuard::UnstickNotes::__anon10e612ba0102(const HarmonixMetasound::FMidiStreamEvent&)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает true
```

<a id="sym-657977"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 46 · function

```
void Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes(const HarmonixMetasound::FMidiStream & InStream,const FIncludeNotePredicate & Predicate)
```

AST · строки 46–83

```
48 Перебор — for (const HarmonixMetasound::FMidiStreamEvent& Event : InStream.GetEventsInBlock())
51   Если (Event.MidiMessage.IsNoteOn() && Predicate(Event))
53     Объявляет — const int32 TrackIndex = Event.TrackIndex;
54     Объявляет — const FMidiVoiceId VoiceId = Event.GetVoiceId();
56     Если (!ActiveNotes.ContainsByPredicate([TrackIndex, VoiceId](const HarmonixMetasound::FMidiStreamEvent& TrackedEvent) { return TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId(); }))
61       Вызывает ActiveNotes.Add(Event)
65   Иначе
65     Если (Event.MidiMessage.IsNoteOff() && Predicate(Event))
67       Объявляет — const int32 TrackIndex = Event.TrackIndex;
68       Объявляет — const FMidiVoiceId VoiceId = Event.GetVoiceId();
70       Вызывает ActiveNotes.RemoveAll([TrackIndex, VoiceId](const HarmonixMetasound::FMidiStreamEvent& TrackedEvent) { return TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId(); })
78     Иначе
78       Если (Event.MidiMessage.IsAllNotesOff() || Event.MidiMessage.IsAllNotesKill())
80         Вызывает ActiveNotes.Reset()
```

<a id="sym-657978"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes::__anon10e612ba0202

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 57 · function

```
Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes::__anon10e612ba0202(const HarmonixMetasound::FMidiStreamEvent& TrackedEvent)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [TrackIndex, VoiceId]
58 Возвращает TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId()
```

<a id="sym-657979"></a>

## Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes::__anon10e612ba0302

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MidiOps/StuckNoteGuard.cpp, строка 71 · function

```
Harmonix::Midi::Ops::FStuckNoteGuard::TrackNotes::__anon10e612ba0302(const HarmonixMetasound::FMidiStreamEvent& TrackedEvent)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [TrackIndex, VoiceId]
72 Возвращает TrackIndex == TrackedEvent.TrackIndex && VoiceId == TrackedEvent.GetVoiceId()
```

<a id="sym-657980"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 6 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogUMusicClock,Log,All)
```

Границы Ctags · строки 6–10

```
9 Пустое тело функции.
```

<a id="sym-657981"></a>

## UMusicClock::BeginDestroy

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 12 · function

```
void UMusicClock::BeginDestroy()
```

AST · строки 12–16

```
14 Вызывает UMidiClockUpdateSubsystem::StopTrackingMusicClock(this)
15 Вызывает Super::BeginDestroy()
```

<a id="sym-657982"></a>

## UMusicClock::SetSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 18 · function

```
void UMusicClock::SetSource(const TScriptInterface<IMusicSource> & InSource)
```

AST · строки 18–34

```
20 Записывает в SourceObject значение InSource.GetObject()
21 Записывает в SourceInterfaceCache значение InSource ? Cast<IMusicSource>(InSource.GetObject()) : nullptr
24 Записывает в CachedClockState значение EMusicClockState::Stopped
25 Вызывает CurrentPos.Reset()
26 Вызывает PrevPos.Reset()
27 Записывает в DeltaBarF значение 0.f
28 Записывает в DeltaBeatF значение 0.f
29 Записывает в LastBroadcastBar значение -1
30 Записывает в LastBroadcastBeat значение -1
31 Записывает в LastBroadcastSection значение FSongSection()
32 Записывает в bLoopedThisFrame значение false
33 Записывает в bSeekedThisFrame значение false
```

<a id="sym-657983"></a>

## UMusicClock::GetSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 36 · function

```
TScriptInterface<IMusicSource> UMusicClock::GetSource() const
```

AST · строки 36–43

```
38 Если (UObject* Obj = SourceObject.Get())
40   Возвращает TScriptInterface<IMusicSource>(Obj)
42 Возвращает {}
```

<a id="sym-657984"></a>

## UMusicClock::GetValidSource

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 45 · function

```
IMusicSource * UMusicClock::GetValidSource() const
```

AST · строки 45–48

```
47 Возвращает SourceObject.IsValid() ? SourceInterfaceCache : nullptr
```

<a id="sym-657985"></a>

## UMusicClock::UpdateForGameFrame

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 50 · function

```
void UMusicClock::UpdateForGameFrame()
```

AST · строки 50–165

```
52 Если (!IsInGameThread())
54   Завершает вызов без значения
57 Если (GFrameCounter == LastUpdateFrame)
59   Завершает вызов без значения
62 Объявляет — IMusicSource* SourcePtr = GetValidSource();
63 Если (!SourcePtr)
66   Если (SourceInterfaceCache != nullptr)
68     Записывает в SourceInterfaceCache значение nullptr
70   Если (CachedClockState != EMusicClockState::Stopped)
72     Записывает в CachedClockState значение EMusicClockState::Stopped
73     Вызывает CurrentPos.Reset()
74     Вызывает PrevPos.Reset()
75     Записывает в DeltaBarF значение 0.f
76     Записывает в DeltaBeatF значение 0.f
77     Записывает в Tempo значение 0.f
78     Записывает в CurrentBeatsPerSecondCached значение 0.f
79     Записывает в CurrentBarsPerSecondCached значение 0.f
80     Записывает в ClockAdvanceRate значение 1.f
81     Записывает в bLoopedThisFrame значение false
82     Записывает в bSeekedThisFrame значение false
83     Вызывает PlayStateEvent.Broadcast(EMusicClockState::Stopped)
85   Записывает в LastUpdateFrame значение GFrameCounter
86   Завершает вызов без значения
89 Объявляет — EMusicClockState PrevClockState = CachedClockState;
90 Объявляет — Harmonix::ESourceState SourceState = SourcePtr->GetSourceState();
93 Объявляет — EMusicClockState NewClockState;
94 Выбор ветви — switch (SourceState)
96   Ветка Harmonix::ESourceState::Running
96     Записывает в NewClockState значение EMusicClockState::Running
96     Выходит из ближайшего цикла или switch — break;
97   Ветка Harmonix::ESourceState::Paused
97     Записывает в NewClockState значение EMusicClockState::Paused
97     Выходит из ближайшего цикла или switch — break;
98   Ветка Harmonix::ESourceState::Preparing
98     Записывает в NewClockState значение EMusicClockState::Stopped
98     Выходит из ближайшего цикла или switch — break;
99   Ветка Harmonix::ESourceState::Stopped
99     Записывает в NewClockState значение EMusicClockState::Stopped
99     Выходит из ближайшего цикла или switch — break;
100   Ветка default
100     Записывает в NewClockState значение EMusicClockState::Stopped
100     Выходит из ближайшего цикла или switch — break;
102 Записывает в CachedClockState значение NewClockState
104 Если (SourceState == Harmonix::ESourceState::Running)
106   Записывает в PrevPos значение CurrentPos
107   Записывает в CurrentPos значение SourcePtr->GetCurrentSongPos()
109   Записывает в DeltaBarF значение CurrentPos.BarsIncludingCountIn - PrevPos.BarsIncludingCountIn
110   Записывает в DeltaBeatF значение CurrentPos.BeatsIncludingCountIn - PrevPos.BeatsIncludingCountIn
112   Записывает в bLoopedThisFrame значение SourcePtr->LoopedThisFrame()
113   Записывает в bSeekedThisFrame значение SourcePtr->SeekedThisFrame()
115   Вызывает UpdatePlaybackRate(CurrentPos, SourcePtr->GetCurrentClockAdvanceRate())
116   Вызывает BroadcastSongPosChanges()
118 Иначе
118   Если (SourceState == Harmonix::ESourceState::Stopped)
121     Если (PrevClockState != EMusicClockState::Stopped)
123       Вызывает CurrentPos.Reset()
124       Вызывает PrevPos.Reset()
125       Записывает в DeltaBarF значение 0.f
126       Записывает в DeltaBeatF значение 0.f
127       Записывает в Tempo значение 0.f
128       Записывает в CurrentBeatsPerSecondCached значение 0.f
129       Записывает в CurrentBarsPerSecondCached значение 0.f
130       Записывает в ClockAdvanceRate значение 1.f
132     Записывает в bLoopedThisFrame значение false
133     Записывает в bSeekedThisFrame значение false
135   Иначе
135     Если (SourceState == Harmonix::ESourceState::Preparing)
139       Если (PrevClockState != EMusicClockState::Stopped)
141         Вызывает CurrentPos.Reset()
142         Вызывает PrevPos.Reset()
143         Записывает в DeltaBarF значение 0.f
144         Записывает в DeltaBeatF значение 0.f
146       Записывает в bLoopedThisFrame значение false
147       Записывает в bSeekedThisFrame значение false
149     Иначе
152       Записывает в DeltaBarF значение 0.f
153       Записывает в DeltaBeatF значение 0.f
154       Записывает в bLoopedThisFrame значение false
155       Записывает в bSeekedThisFrame значение false
159 Если (NewClockState != PrevClockState)
161   Вызывает PlayStateEvent.Broadcast(NewClockState)
164 Записывает в LastUpdateFrame значение GFrameCounter
```

<a id="sym-657986"></a>

## UMusicClock::GetState

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 167 · function

```
EMusicClockState UMusicClock::GetState() const
```

AST · строки 167–170

```
169 Возвращает CachedClockState
```

<a id="sym-657987"></a>

## UMusicClock::GetCurrentSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 172 · function

```
const FMidiSongPos & UMusicClock::GetCurrentSongPos() const
```

Границы Ctags · строки 172–175

```
174 Возвращает CurrentPos
```

<a id="sym-657988"></a>

## UMusicClock::GetPreviousSongPos

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 177 · function

```
const FMidiSongPos & UMusicClock::GetPreviousSongPos() const
```

Границы Ctags · строки 177–180

```
179 Возвращает PrevPos
```

<a id="sym-657989"></a>

## UMusicClock::GetSecondsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 182 · function

```
float UMusicClock::GetSecondsIncludingCountIn() const
```

AST · строки 182–185

```
184 Возвращает CurrentPos.SecondsIncludingCountIn
```

<a id="sym-657990"></a>

## UMusicClock::GetSecondsFromBarOne

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 187 · function

```
float UMusicClock::GetSecondsFromBarOne() const
```

AST · строки 187–190

```
189 Возвращает CurrentPos.SecondsFromBarOne
```

<a id="sym-657991"></a>

## UMusicClock::GetBarsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 192 · function

```
float UMusicClock::GetBarsIncludingCountIn() const
```

AST · строки 192–195

```
194 Возвращает CurrentPos.BarsIncludingCountIn
```

<a id="sym-657992"></a>

## UMusicClock::GetBeatsIncludingCountIn

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 197 · function

```
float UMusicClock::GetBeatsIncludingCountIn() const
```

AST · строки 197–200

```
199 Возвращает CurrentPos.BeatsIncludingCountIn
```

<a id="sym-657993"></a>

## UMusicClock::GetCurrentTimestamp

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 202 · function

```
FMusicTimestamp UMusicClock::GetCurrentTimestamp() const
```

AST · строки 202–205

```
204 Возвращает CurrentPos.Timestamp
```

<a id="sym-657994"></a>

## UMusicClock::GetCurrentTempo

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 207 · function

```
float UMusicClock::GetCurrentTempo() const
```

AST · строки 207–210

```
209 Возвращает Tempo
```

<a id="sym-657995"></a>

## UMusicClock::GetCurrentBeatsPerMinute

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 212 · function

```
float UMusicClock::GetCurrentBeatsPerMinute() const
```

AST · строки 212–216

```
214 Вызывает ensure(TimeSignatureDenom != 0 || Tempo == 0)
215 Возвращает Tempo * TimeSignatureDenom / 4.0f
```

<a id="sym-657996"></a>

## UMusicClock::GetCurrentBeatsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 218 · function

```
float UMusicClock::GetCurrentBeatsPerSecond() const
```

AST · строки 218–221

```
220 Возвращает CurrentBeatsPerSecondCached
```

<a id="sym-657997"></a>

## UMusicClock::GetCurrentBarsPerSecond

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 223 · function

```
float UMusicClock::GetCurrentBarsPerSecond() const
```

AST · строки 223–226

```
225 Возвращает CurrentBarsPerSecondCached
```

<a id="sym-657998"></a>

## UMusicClock::GetCurrentClockAdvanceRate

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 228 · function

```
float UMusicClock::GetCurrentClockAdvanceRate() const
```

AST · строки 228–231

```
230 Возвращает ClockAdvanceRate
```

<a id="sym-657999"></a>

## UMusicClock::GetCurrentTimeSignature

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 233 · function

```
void UMusicClock::GetCurrentTimeSignature(int & OutNumerator,int & OutDenominator) const
```

AST · строки 233–237

```
235 Записывает в OutNumerator значение TimeSignatureNum
236 Записывает в OutDenominator значение TimeSignatureDenom
```

<a id="sym-658000"></a>

## UMusicClock::GetCurrentSectionName

Plugins/Runtime/Harmonix/Source/HarmonixMetasound/Private/HarmonixMetasound/MusicClock/MusicClock.cpp, строка 239 · function

```
FString UMusicClock::GetCurrentSectionName() const
```

AST · строки 239–242

```
241 Возвращает CurrentPos.CurrentSongSection.Name
```

