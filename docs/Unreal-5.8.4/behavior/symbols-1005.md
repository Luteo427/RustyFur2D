# Записи 1004001–1005000

[По модулям](README.md) · [Предыдущий том](symbols-1004.md) · [Следующий том](symbols-1006.md)

<a id="sym-1004001"></a>

## FAssetTypeActions_AudioDiffable::PerformAssetDiff

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_AudioDiffable.cpp, строка 7 · function

```
void FAssetTypeActions_AudioDiffable::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

AST · строки 7–21

```
10 Если (OldAsset == nullptr && NewAsset == nullptr)
12   Завершает вызов без значения
15 Объявляет — const TSharedRef<SDetailsDiff> DetailsDiff = SDetailsDiff::CreateDiffWindow(OldAsset, NewAsset, OldRevision, NewRevision, GetSupportedClass());
17 Если (NewAsset && !FPackageName::IsTempPackage(NewAsset->GetPackage()->GetName()))
19   Вызывает DetailsDiff->SetOutputObject(NewAsset)
```

<a id="sym-1004002"></a>

## FAssetTypeActions_SoundBase::GetSupportedClass

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 19 · function

```
UClass * FAssetTypeActions_SoundBase::GetSupportedClass() const
```

Возвращает результат USoundBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает USoundBase::StaticClass()
```

<a id="sym-1004003"></a>

## FAssetTypeActions_SoundBase::AssetsActivatedOverride

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 24 · function

```
bool FAssetTypeActions_SoundBase::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

AST · строки 24–61

```
26 Если (ActivationType == EAssetTypeActivationMethod::Previewed)
28   Объявляет — USoundBase* TargetSound = NULL;
30   Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
32     Записывает в TargetSound значение Cast<USoundBase>(*ObjIt)
33     Если (TargetSound)
36       Выходит из ближайшего цикла или switch — break;
40   Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
41   Если (PreviewComp && PreviewComp->IsPlaying())
44     Если (!TargetSound || PreviewComp->Sound == TargetSound)
46       Вызывает StopSound()
48     Иначе
50       Вызывает PlaySound(TargetSound)
53   Иначе
56     Вызывает PlaySound(TargetSound)
58   Возвращает true
60 Возвращает false
```

<a id="sym-1004004"></a>

## FAssetTypeActions_SoundBase::PlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 63 · function

```
void FAssetTypeActions_SoundBase::PlaySound(USoundBase * Sound) const
```

AST · строки 63–73

```
65 Если ( Sound )
67   Вызывает GEditor->PlayPreviewSound(Sound)
69 Иначе
71   Вызывает StopSound()
```

<a id="sym-1004005"></a>

## FAssetTypeActions_SoundBase::StopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 75 · function

```
void FAssetTypeActions_SoundBase::StopSound() const
```

Передаёт управление GEditor->ResetPreviewAudioComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает GEditor->ResetPreviewAudioComponent()
```

<a id="sym-1004006"></a>

## FAssetTypeActions_SoundBase::IsSoundPlaying

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 80 · function

```
bool FAssetTypeActions_SoundBase::IsSoundPlaying(USoundBase * Sound) const
```

AST · строки 80–84

```
82 Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
83 Возвращает PreviewComp && PreviewComp->Sound == Sound && PreviewComp->IsPlaying()
```

<a id="sym-1004007"></a>

## FAssetTypeActions_SoundBase::IsSoundPlaying

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 86 · function

```
bool FAssetTypeActions_SoundBase::IsSoundPlaying(const FAssetData & AssetData) const
```

AST · строки 86–101

```
88 Объявляет — const UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
89 Если (PreviewComp && PreviewComp->Sound && PreviewComp->IsPlaying())
91   Если (PreviewComp->Sound->GetFName() == AssetData.AssetName)
93     Если (PreviewComp->Sound->GetOutermost()->GetFName() == AssetData.PackageName)
95       Возвращает true
100 Возвращает false
```

<a id="sym-1004008"></a>

## FAssetTypeActions_SoundBase::ExecutePlaySound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 103 · function

```
void FAssetTypeActions_SoundBase::ExecutePlaySound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

AST · строки 103–115

```
105 Цикл — for (auto ObjIt = Objects.CreateConstIterator(); ObjIt; ++ObjIt)
107   Объявляет — USoundBase* Sound = (*ObjIt).Get();
108   Если (Sound)
111     Вызывает PlaySound(Sound)
112     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1004009"></a>

## FAssetTypeActions_SoundBase::ExecuteStopSound

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 117 · function

```
void FAssetTypeActions_SoundBase::ExecuteStopSound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Передаёт управление StopSound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает StopSound()
```

<a id="sym-1004010"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 122 · function

```
TSharedPtr<SWidget> FAssetTypeActions_SoundBase::GetThumbnailOverlay(const FAssetData & AssetData) const
```

AST · строки 122–192

```
124 Объявляет — auto OnGetDisplayBrushLambda = [this, AssetData]() -> const FSlateBrush* { if (IsSoundPlaying(AssetData)) { return FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large"); } return FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large"); };
134 Объявляет — auto OnClickedLambda = [this, AssetData]() -> FReply { if (IsSoundPlaying(AssetData)) { StopSound(); } else { // Load and play sound PlaySound(Cast<USoundBase>(AssetData.GetAsset())); } return FReply::Handled(); };
148 Объявляет — auto OnToolTipTextLambda = [this, AssetData]() -> FText { if (IsSoundPlaying(AssetData)) { return LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound"); } return LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound"); };
158 Объявляет — TSharedPtr<SBox> Box;
159 Вызывает SAssignNew(Box, SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(FMargin(2))
164 Объявляет — auto OnGetVisibilityLambda = [this, Box, AssetData]() -> EVisibility { if (Box.IsValid() && (Box->IsHovered() || IsSoundPlaying(AssetData))) { return EVisibility::Visible; } return EVisibility::Hidden; };
174 Объявляет — TSharedPtr<SButton> Widget;
175 Операция — SAssignNew(Widget, SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText_Lambda(OnToolTipTextLambda) .Cursor(EMouseCursor::Default) // The outer widget can specify a DragHand cursor, so we need to override that here .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) .OnClicked_Lambda(OnClickedLambda) .Visibility_Lambda(OnGetVisibilityLambda) [ SNew(SImage) .Image_Lambda(OnGetDisplayBrushLambda) ]
188 Вызывает Box->SetContent(Widget.ToSharedRef())
189 Вызывает Box->SetVisibility(EVisibility::Visible)
191 Возвращает Box
```

<a id="sym-1004011"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760102

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 125 · function

```
const FSlateBrush * FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760102()
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [this, AssetData]
126 Если (IsSoundPlaying(AssetData))
128   Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Stop.Large")
131 Возвращает FAppStyle::GetBrush("MediaAsset.AssetActions.Play.Large")
```

<a id="sym-1004012"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760202

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 135 · function

```
FReply FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760202()
```

Лямбда AST · строки 135–146

```
134 Захват лямбды — [this, AssetData]
136 Если (IsSoundPlaying(AssetData))
138   Вызывает StopSound()
140 Иначе
143   Вызывает PlaySound(Cast<USoundBase>(AssetData.GetAsset()))
145 Возвращает FReply::Handled()
```

<a id="sym-1004013"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760302

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 149 · function

```
FText FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760302()
```

Лямбда AST · строки 149–156

```
148 Захват лямбды — [this, AssetData]
150 Если (IsSoundPlaying(AssetData))
152   Возвращает LOCTEXT("Thumbnail_StopSoundToolTip", "Stop selected sound")
155 Возвращает LOCTEXT("Thumbnail_PlaySoundToolTip", "Play selected sound")
```

<a id="sym-1004014"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760402

Source/Editor/AudioEditor/Private/AssetTypeActions/AssetTypeActions_SoundBase.cpp, строка 165 · function

```
EVisibility FAssetTypeActions_SoundBase::GetThumbnailOverlay::__anonc06841760402()
```

Лямбда AST · строки 165–172

```
164 Захват лямбды — [this, Box, AssetData]
166 Если (Box.IsValid() && (Box->IsHovered() || IsSoundPlaying(AssetData)))
168   Возвращает EVisibility::Visible
171 Возвращает EVisibility::Hidden
```

<a id="sym-1004015"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1004016"></a>

## FAudioComponentBroker::GetSupportedAssetClass

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 69 · function

```
UClass * FAudioComponentBroker::GetSupportedAssetClass()
```

Возвращает результат USoundBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает USoundBase::StaticClass()
```

<a id="sym-1004017"></a>

## FAudioComponentBroker::AssignAssetToComponent

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 74 · function

```
bool FAudioComponentBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

AST · строки 74–88

```
76 Если (UAudioComponent* AudioComp = Cast<UAudioComponent>(InComponent))
78   Объявляет — USoundBase* Sound = Cast<USoundBase>(InAsset);
80   Если ((Sound != NULL) || (InAsset == NULL))
82     Вызывает AudioComp->SetSound(Sound)
83     Возвращает true
87 Возвращает false
```

<a id="sym-1004018"></a>

## FAudioComponentBroker::GetAssetFromComponent

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 90 · function

```
UObject * FAudioComponentBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

AST · строки 90–97

```
92 Если (UAudioComponent* AudioComp = Cast<UAudioComponent>(InComponent))
94   Возвращает AudioComp->Sound
96 Возвращает NULL
```

<a id="sym-1004019"></a>

## FAudioEditorModule::FAudioEditorModule

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 102 · function

```
FAudioEditorModule::FAudioEditorModule()
```

AST · строки 102–107

```
104 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
106 Записывает в AudioStyleSet значение MakeShared<FSlateStyleSet>("AudioStyleSet")
```

<a id="sym-1004020"></a>

## FAudioEditorModule::StartupModule

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 109 · function

```
void FAudioEditorModule::StartupModule()
```

AST · строки 109–176

```
111 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
112 Вызывает SoundClassExtensibility.Init()
113 Вызывает SoundCueExtensibility.Init()
114 Вызывает SoundSubmixExtensibility.Init()
117 Записывает в SoundCueGraphConnectionFactory значение MakeShared<FSoundCueGraphConnectionDrawingPolicyFactory>()
118 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(SoundCueGraphConnectionFactory)
121 Записывает в SoundSubmixGraphConnectionFactory значение MakeShared<FSoundSubmixGraphConnectionDrawingPolicyFactory>()
122 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(SoundSubmixGraphConnectionFactory)
124 Объявляет — TSharedPtr<FSoundCueGraphNodeFactory> SoundCueGraphNodeFactory = MakeShared<FSoundCueGraphNodeFactory>();
125 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(SoundCueGraphNodeFactory)
128 Вызывает UReimportSoundFactory::StaticClass()
130 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
133 Объявляет — auto AddCustomProperty = [this, InPropertyModule = &PropertyModule](FName Name, FOnGetPropertyTypeCustomizationInstance InstanceGetter) { InPropertyModule->RegisterCustomPropertyTypeLayout(Name, InstanceGetter); CustomPropertyLayoutNames.Add(Name); };
138 Вызывает AddCustomProperty("SoundModulationDestinationSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundModulationDestinationLayoutCustomization::MakeInstance))
140 Вызывает AddCustomProperty("SoundModulationDefaultSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundModulationDefaultSettingsLayoutCustomization::MakeInstance))
142 Вызывает AddCustomProperty("SoundModulationDefaultRoutingSettings", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FSoundModulationDefaultRoutingSettingsLayoutCustomization::MakeInstance))
146 Объявляет — auto AddCustomClass = [this, InPropertyModule = &PropertyModule](FName Name, FOnGetDetailCustomizationInstance InstanceGetter) { InPropertyModule->RegisterCustomClassLayout(Name, InstanceGetter); CustomClassLayoutNames.Add(Name); };
153 Вызывает FModuleManager::Get().LoadModule(TEXT("AudioExtensions"))
155 Вызывает AddCustomClass("EndpointSubmix", FOnGetDetailCustomizationInstance::CreateStatic(&FEndpointSubmixDetailsCustomization::MakeInstance))
156 Вызывает AddCustomClass("SoundfieldEndpointSubmix", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundfieldEndpointSubmixDetailsCustomization::MakeInstance))
157 Вызывает AddCustomClass("SoundfieldSubmix", FOnGetDetailCustomizationInstance::CreateStatic(&FSoundfieldSubmixDetailsCustomization::MakeInstance))
159 Вызывает AddCustomClass("AudioEditorSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FAudioOutputDeviceCustomization::MakeInstance))
161 Вызывает SetupIcons()
165 Если (!IsRestrictedMode())
167   Записывает в AudioComponentBroker значение MakeShareable(new FAudioComponentBroker())
168   Вызывает FComponentAssetBrokerage::RegisterBroker(AudioComponentBroker, UAudioComponent::StaticClass(), true, true)
170 Ветка препроцессора — #if WITH_SNDFILE_IO
171   Если (!Audio::SoundFileUtils::InitSoundFileIOManager())
173     Вызывает UE_LOGF(LogAudioEditor, Display, "LibSoundFile failed to load. Importing audio will not work correctly.")
```

<a id="sym-1004021"></a>

## FAudioEditorModule::StartupModule::__anon635394fd0102

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 134 · function

```
FAudioEditorModule::StartupModule::__anon635394fd0102(FName Name, FOnGetPropertyTypeCustomizationInstance InstanceGetter)
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [this, InPropertyModule = &PropertyModule]
135 Вызывает InPropertyModule->RegisterCustomPropertyTypeLayout(Name, InstanceGetter)
136 Вызывает CustomPropertyLayoutNames.Add(Name)
```

<a id="sym-1004022"></a>

## FAudioEditorModule::StartupModule::__anon635394fd0202

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 147 · function

```
FAudioEditorModule::StartupModule::__anon635394fd0202(FName Name, FOnGetDetailCustomizationInstance InstanceGetter)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this, InPropertyModule = &PropertyModule]
148 Вызывает InPropertyModule->RegisterCustomClassLayout(Name, InstanceGetter)
149 Вызывает CustomClassLayoutNames.Add(Name)
```

<a id="sym-1004023"></a>

## FAudioEditorModule::ShutdownModule

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 178 · function

```
void FAudioEditorModule::ShutdownModule()
```

AST · строки 178–220

```
180 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
181 Ветка препроцессора — #if WITH_SNDFILE_IO
182   Вызывает Audio::SoundFileUtils::ShutdownSoundFileIOManager()
185 Вызывает SoundClassExtensibility.Reset()
186 Вызывает SoundCueExtensibility.Reset()
187 Вызывает SoundSubmixExtensibility.Reset()
189 Если (SoundCueGraphConnectionFactory.IsValid())
191   Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(SoundCueGraphConnectionFactory)
194 Если (SoundSubmixGraphConnectionFactory.IsValid())
196   Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(SoundSubmixGraphConnectionFactory)
199 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
201   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
203   Перебор — for (FName PropertyName : CustomPropertyLayoutNames)
205     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(PropertyName)
207   Вызывает CustomPropertyLayoutNames.Reset()
209   Перебор — for (FName ClassName : CustomClassLayoutNames)
211     Вызывает PropertyModule.UnregisterCustomClassLayout(ClassName)
213   Вызывает CustomClassLayoutNames.Reset()
216 Если (UObjectInitialized() && !IsRestrictedMode())
218   Вызывает FComponentAssetBrokerage::UnregisterBroker(AudioComponentBroker)
```

<a id="sym-1004024"></a>

## FAudioEditorModule::RegisterAssetActions

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 223 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FAudioEditorModule::RegisterAssetActions()
```

AST · строки 223–224

```
224 Пустое тело функции.
```

<a id="sym-1004025"></a>

## FAudioEditorModule::RegisterAudioMixerAssetActions

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 228 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void FAudioEditorModule::RegisterAudioMixerAssetActions()
```

AST · строки 228–229

```
229 Пустое тело функции.
```

<a id="sym-1004026"></a>

## FAudioEditorModule::RegisterEffectPresetAssetActions

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 232 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FAudioEditorModule::RegisterEffectPresetAssetActions()
```

AST · строки 232–260

```
235 Цикл — for (TObjectIterator<UClass> It; It; ++It)
237   Объявляет — UClass* ChildClass = *It;
238   Если (ChildClass->HasAnyClassFlags(CLASS_Abstract))
240     Переходит к следующей итерации — continue;
244   Объявляет — UClass* ParentClass = ChildClass->GetSuperClass();
245   Если (ParentClass && (ParentClass->IsChildOf(USoundEffectSourcePreset::StaticClass()) || ParentClass->IsChildOf(USoundEffectSubmixPreset::StaticClass())))
247     Объявляет — USoundEffectPreset* EffectPreset = ChildClass->GetDefaultObject<USoundEffectPreset>();
248     Если (!RegisteredActions.Contains(EffectPreset) && EffectPreset->HasAssetActions())
250       Вызывает RegisteredActions.Add(EffectPreset)
251       Объявляет — UAssetDefinition_SoundEffectPresetDynamic* Definition = NewObject<UAssetDefinition_SoundEffectPresetDynamic>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UAssetDefinition_SoundEffectPresetDynamic::StaticClass()) );
255       Вызывает Definition->Initialize(TSubclassOf<USoundEffectPreset>(ChildClass))
256       Вызывает UAssetDefinitionRegistry::Get()->RegisterAssetDefinition(Definition)
```

<a id="sym-1004027"></a>

## FAudioEditorModule::CreateSoundClassEditor

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 262 · function

```
TSharedRef<FAssetEditorToolkit> FAudioEditorModule::CreateSoundClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundClass * InSoundClass)
```

AST · строки 262–268

```
264 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
265 Объявляет — TSharedRef<FSoundClassEditor> NewSoundClassEditor(new FSoundClassEditor());
266 Вызывает NewSoundClassEditor->InitSoundClassEditor(Mode, InitToolkitHost, InSoundClass)
267 Возвращает NewSoundClassEditor
```

<a id="sym-1004028"></a>

## FAudioEditorModule::CreateSoundSubmixEditor

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 270 · function

```
TSharedRef<FAssetEditorToolkit> FAudioEditorModule::CreateSoundSubmixEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundSubmixBase * InSoundSubmix)
```

AST · строки 270–276

```
272 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
273 Объявляет — TSharedPtr<FSoundSubmixEditor> NewSubmixEditor = MakeShared<FSoundSubmixEditor>();
274 Вызывает NewSubmixEditor->Init(Mode, InitToolkitHost, InSoundSubmix)
275 Возвращает StaticCastSharedPtr<FAssetEditorToolkit>(NewSubmixEditor).ToSharedRef()
```

<a id="sym-1004029"></a>

## FAudioEditorModule::GetSoundClassMenuExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 278 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundClassMenuExtensibilityManager()
```

AST · строки 278–281

```
280 Возвращает SoundClassExtensibility.MenuExtensibilityManager
```

<a id="sym-1004030"></a>

## FAudioEditorModule::GetSoundClassToolBarExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 283 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundClassToolBarExtensibilityManager()
```

AST · строки 283–286

```
285 Возвращает SoundClassExtensibility.ToolBarExtensibilityManager
```

<a id="sym-1004031"></a>

## FAudioEditorModule::GetSoundSubmixMenuExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 288 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundSubmixMenuExtensibilityManager()
```

AST · строки 288–291

```
290 Возвращает SoundSubmixExtensibility.MenuExtensibilityManager
```

<a id="sym-1004032"></a>

## FAudioEditorModule::GetSoundSubmixToolBarExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 293 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundSubmixToolBarExtensibilityManager()
```

AST · строки 293–296

```
295 Возвращает SoundSubmixExtensibility.ToolBarExtensibilityManager
```

<a id="sym-1004033"></a>

## FAudioEditorModule::CreateSoundCueEditor

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 298 · function

```
TSharedRef<ISoundCueEditor> FAudioEditorModule::CreateSoundCueEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundCue * SoundCue)
```

AST · строки 298–304

```
300 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
301 Объявляет — TSharedRef<FSoundCueEditor> NewSoundCueEditor(new FSoundCueEditor());
302 Вызывает NewSoundCueEditor->InitSoundCueEditor(Mode, InitToolkitHost, SoundCue)
303 Возвращает NewSoundCueEditor
```

<a id="sym-1004034"></a>

## FAudioEditorModule::GetSoundCueMenuExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 306 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundCueMenuExtensibilityManager()
```

AST · строки 306–309

```
308 Возвращает SoundCueExtensibility.MenuExtensibilityManager
```

<a id="sym-1004035"></a>

## FAudioEditorModule::GetSoundCueToolBarExtensibilityManager

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 311 · function

```
TSharedPtr<FExtensibilityManager> FAudioEditorModule::GetSoundCueToolBarExtensibilityManager()
```

AST · строки 311–314

```
313 Возвращает SoundCueExtensibility.MenuExtensibilityManager
```

<a id="sym-1004036"></a>

## FAudioEditorModule::ReplaceSoundNodesInGraph

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 316 · function

```
void FAudioEditorModule::ReplaceSoundNodesInGraph(USoundCue * SoundCue,UDialogueWave * DialogueWave,TArray<USoundNode * > & NodesToReplace,const FDialogueContextMapping & ContextMapping)
```

AST · строки 316–349

```
319 Объявляет — TArray<USoundCueGraphNode*> GraphNodesToRemove;
320 Перебор — for (USoundNode* const SoundNode : NodesToReplace)
323   Объявляет — USoundNodeDialoguePlayer* DialoguePlayer = SoundCue->ConstructSoundNode<USoundNodeDialoguePlayer>();
324   Вызывает DialoguePlayer->SetDialogueWave(DialogueWave)
325   Записывает в DialoguePlayer->DialogueWaveParameter.Context значение ContextMapping.Context
328   Вызывает GraphNodesToRemove.Add(CastChecked<USoundCueGraphNode>(DialoguePlayer->GetGraphNode()))
331   Объявляет — USoundCueGraphNode* SoundGraphNode = CastChecked<USoundCueGraphNode>(SoundNode->GetGraphNode());
332   Вызывает SoundGraphNode->SetSoundNode(DialoguePlayer)
335 Перебор — for (USoundCueGraphNode* const SoundGraphNode : GraphNodesToRemove)
337   Вызывает SoundCue->GetGraph()->RemoveNode(SoundGraphNode)
341 Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
343 Перебор — for (USoundNode* const SoundNode : NodesToReplace)
346   Вызывает SoundCue->AllNodes.Remove(SoundNode)
348 Вызывает SoundCue->MarkPackageDirty()
```

<a id="sym-1004037"></a>

## FAudioEditorModule::ImportSoundWave

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 351 · function

```
USoundWave * FAudioEditorModule::ImportSoundWave(UPackage * const SoundWavePackage,const FString & InSoundWaveAssetName,const FString & InWavFilename)
```

AST · строки 351–361

```
353 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
354 Объявляет — USoundFactory* SoundWaveFactory = NewObject<USoundFactory>();
357 Записывает в SoundWaveFactory->bAutoCreateCue значение false
358 Вызывает SoundWaveFactory->SuppressImportDialogs()
360 Возвращает ImportObject<USoundWave>(SoundWavePackage, *InSoundWaveAssetName, RF_Public | RF_Standalone, *InWavFilename, nullptr, SoundWaveFactory)
```

<a id="sym-1004038"></a>

## FAudioEditorModule::IsRestrictedMode

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 363 · function

```
bool FAudioEditorModule::IsRestrictedMode() const
```

AST · строки 363–366

```
365 Возвращает bIsRestricted
```

<a id="sym-1004039"></a>

## FAudioEditorModule::SetRestrictedMode

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 368 · function

```
void FAudioEditorModule::SetRestrictedMode(bool bInRestricted)
```

Выполняет присваивание bIsRestricted из bInRestricted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в bIsRestricted значение bInRestricted
```

<a id="sym-1004040"></a>

## FAudioEditorModule::GetAudioEditorDeviceSettings

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 373 · function

```
TOptional<FAudioEditorDeviceSettings> FAudioEditorModule::GetAudioEditorDeviceSettings() const
```

AST · строки 373–383

```
375 Объявляет — FAudioEditorDeviceSettings DeviceSettings;
376 Если (const UAudioEditorSettings* AudioEditorSettings = GetDefault<UAudioEditorSettings>())
378   Записывает в DeviceSettings.bUseSystemDevice значение AudioEditorSettings->bUseSystemDevice
379   Записывает в DeviceSettings.DeviceId значение AudioEditorSettings->AudioOutputDeviceId
382 Возвращает DeviceSettings
```

<a id="sym-1004041"></a>

## FAudioEditorModule::SetupIcons

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 387 · function

```
void FAudioEditorModule::SetupIcons()
```

AST · строки 387–413

```
389 Вызывает SET_AUDIO_ICON_SIMPLE(SoundAttenuation)
390 Вызывает SET_AUDIO_ICON_SVG_SIMPLE(AmbientSound)
391 Вызывает SET_AUDIO_ICON_SIMPLE(SoundClass)
392 Вызывает SET_AUDIO_ICON_SIMPLE(SoundConcurrency)
393 Вызывает SET_AUDIO_ICON_SIMPLE(SoundCue)
394 Вызывает SET_AUDIO_ICON_SIMPLE(SoundMix)
395 Вызывает SET_AUDIO_ICON_SVG_SIMPLE(AudioVolume)
396 Вызывает SET_AUDIO_ICON_SIMPLE(SoundSourceBus)
397 Вызывает SET_AUDIO_ICON_SIMPLE(SoundSubmix)
398 Вызывает SET_AUDIO_ICON_SIMPLE(ReverbEffect)
400 Вызывает SET_AUDIO_ICON(EndpointSubmix, SoundSubmix)
401 Вызывает SET_AUDIO_ICON(SoundfieldEndpointSubmix, SoundSubmix)
402 Вызывает SET_AUDIO_ICON(SoundfieldSubmix, SoundSubmix)
404 Вызывает SET_AUDIO_ICON(SoundEffectSubmixPreset, SubmixEffectPreset)
405 Вызывает SET_AUDIO_ICON(SoundEffectSourcePreset, SourceEffectPreset)
406 Вызывает SET_AUDIO_ICON(SoundEffectSourcePresetChain, SourceEffectPresetChain_1)
407 Вызывает SET_AUDIO_ICON(ModularSynthPresetBank, SoundGenericIcon_2)
408 Вызывает SET_AUDIO_ICON(MonoWaveTableSynthPreset, SoundGenericIcon_2)
409 Вызывает SET_AUDIO_ICON(TimeSynthClip, SoundGenericIcon_2)
410 Вызывает SET_AUDIO_ICON(TimeSynthVolumeGroup, SoundGenericIcon_1)
412 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*AudioStyleSet.Get())
```

<a id="sym-1004042"></a>

## FAudioEditorModule::FExtensibilityManagers::Init

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 420 · function

```
void FAudioEditorModule::FExtensibilityManagers::Init()
```

AST · строки 420–424

```
422 Записывает в MenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
423 Записывает в ToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
```

<a id="sym-1004043"></a>

## FAudioEditorModule::FExtensibilityManagers::Reset

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 426 · function

```
void FAudioEditorModule::FExtensibilityManagers::Reset()
```

AST · строки 426–430

```
428 Вызывает MenuExtensibilityManager.Reset()
429 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1004044"></a>

## IMPLEMENT_MODULE

Source/Editor/AudioEditor/Private/AudioEditorModule.cpp, строка 452 · prototype

```
IMPLEMENT_MODULE(FAudioEditorModule,AudioEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1004045"></a>

## UAudioEditorSettings::GetAllowedMenuPositions

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 24 · function

```
TArray<FName> UAudioEditorSettings::GetAllowedMenuPositions()
```

AST · строки 24–34

```
26 Объявляет — const UEnum* EnumClass = StaticEnum<EToolMenuInsertType>();
27 Вызывает check(EnumClass)
29 Объявляет — auto ToAuthoredFName = [&EnumClass](const EToolMenuInsertType& InType) { return FName(*EnumClass->GetAuthoredNameStringByValue(static_cast<uint8>(InType))); };
33 Возвращает TArray<FName> { ToAuthoredFName(EToolMenuInsertType::First), ToAuthoredFName(EToolMenuInsertType::Last) }
```

<a id="sym-1004046"></a>

## UAudioEditorSettings::GetAllowedMenuPositions::__anonb8c863a80102

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 30 · function

```
UAudioEditorSettings::GetAllowedMenuPositions::__anonb8c863a80102(const EToolMenuInsertType& InType)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [&EnumClass]
31 Возвращает FName(*EnumClass->GetAuthoredNameStringByValue(static_cast<uint8>(InType)))
```

<a id="sym-1004047"></a>

## UAudioEditorSettings::PostInitProperties

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 36 · function

```
void UAudioEditorSettings::PostInitProperties()
```

AST · строки 36–42

```
38 Вызывает Super::PostInitProperties()
40 Вызывает ApplyAttenuationForAllAudioDevices()
41 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddUObject(this, &UAudioEditorSettings::ApplyAttenuationForAudioDevice)
```

<a id="sym-1004048"></a>

## UAudioEditorSettings::PostEditChangeProperty

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 44 · function

```
void UAudioEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–60

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioEditorSettings, bUseAudioAttenuation))
50   Вызывает ApplyAttenuationForAllAudioDevices()
53 Если (PropertyChangedEvent.Property)
55   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioEditorSettings, MenuPosition))
57     Вызывает RebuildSoundContextMenuSections()
```

<a id="sym-1004049"></a>

## UAudioEditorSettings::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 62 · function

```
void UAudioEditorSettings::RebuildSoundContextMenuSections() const
```

AST · строки 62–78

```
64 Если (UToolMenus::IsToolMenuUIEnabled())
66   Объявляет — const UAssetDefinitionRegistry* DefRegistry = UAssetDefinitionRegistry::Get();
67   Вызывает check(DefRegistry)
69   Объявляет — TArray<TObjectPtr<UAssetDefinition>> AssetDefinitions = DefRegistry->GetAllAssetDefinitions();
70   Перебор — for (TObjectPtr<UAssetDefinition> AssetDef : AssetDefinitions)
72     Если (UAssetDefinition_SoundAssetBase* SoundAssetDef = Cast<UAssetDefinition_SoundAssetBase>(AssetDef.Get()))
74       Вызывает SoundAssetDef->RebuildSoundContextMenuSections()
```

<a id="sym-1004050"></a>

## UAudioEditorSettings::SetUseAudioAttenuation

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 79 · function

```
void UAudioEditorSettings::SetUseAudioAttenuation(bool bInUseAudioAttenuation)
```

AST · строки 79–84

```
81 Записывает в bUseAudioAttenuation значение bInUseAudioAttenuation
82 Вызывает SaveConfig()
83 Вызывает ApplyAttenuationForAllAudioDevices()
```

<a id="sym-1004051"></a>

## UAudioEditorSettings::ApplyAttenuationForAllAudioDevices

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 86 · function

```
void UAudioEditorSettings::ApplyAttenuationForAllAudioDevices()
```

AST · строки 86–99

```
88 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
90   Объявляет — TArray<FAudioDevice*> AudioDevices = AudioDeviceManager->GetAudioDevices();
91   Перебор — for (FAudioDevice* Device : AudioDevices)
93     Если (Device)
95       Вызывает Device->SetUseAttenuationForNonGameWorlds(bUseAudioAttenuation)
```

<a id="sym-1004052"></a>

## UAudioEditorSettings::ApplyAttenuationForAudioDevice

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 101 · function

```
void UAudioEditorSettings::ApplyAttenuationForAudioDevice(Audio::FDeviceId InDeviceID)
```

AST · строки 101–111

```
103 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
105   Объявляет — FAudioDeviceHandle Device = AudioDeviceManager->GetAudioDevice(InDeviceID);
106   Если (Device.IsValid())
108     Вызывает Device->SetUseAttenuationForNonGameWorlds(bUseAudioAttenuation)
```

<a id="sym-1004053"></a>

## FAudioOutputDeviceCustomization::MakeInstance

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 113 · function

```
TSharedRef<IDetailCustomization> FAudioOutputDeviceCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAudioOutputDeviceCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает MakeShareable(new FAudioOutputDeviceCustomization)
```

<a id="sym-1004054"></a>

## FAudioOutputDeviceCustomization::FAudioOutputDeviceCustomization

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 118 · function

```
FAudioOutputDeviceCustomization::FAudioOutputDeviceCustomization()
```

AST · строки 118–137

```
120 Записывает в TickDelegate значение FTickerDelegate::CreateRaw(this, &FAudioOutputDeviceCustomization::Tick)
123 Если (IsDeviceSettingsEnabled())
125   Если (const UAudioEditorSettings* AudioEditorSettings = GetDefault<UAudioEditorSettings>())
127     Записывает в AudioMixerPlatforms значение AudioEditorSettings->AudioMixerPlatforms
129     Перебор — for (const FAudioPlatform& AudioPlatform : AudioMixerPlatforms)
131       Вызывает AudioBackends.Add(MakeShared<FString>(AudioPlatform.DisplayName))
136 Записывает в CurrentBackendName значение GetCurrentBackendName()
```

<a id="sym-1004055"></a>

## FAudioOutputDeviceCustomization::~FAudioOutputDeviceCustomization

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 139 · function

```
FAudioOutputDeviceCustomization::~FAudioOutputDeviceCustomization()
```

AST · строки 139–145

```
141 Если (TickDelegateHandle.IsValid())
143   Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
```

<a id="sym-1004056"></a>

## FAudioOutputDeviceCustomization::Tick

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 147 · function

```
bool FAudioOutputDeviceCustomization::Tick(float DeltaTime)
```

AST · строки 147–170

```
149 Объявляет — bool bUseSystemDefault = false;
150 Если (UseSystemDevicePropertyHandle->GetValue(bUseSystemDefault) == FPropertyAccess::Result::Success)
155   Если (bUseSystemDefault)
157     Объявляет — FString NewDeviceName = GetCurrentAudioMixerDeviceName();
158     Если (NewDeviceName != CurrentDeviceName)
160       Записывает в CurrentDeviceName значение NewDeviceName
161       Если (DeviceListComboButton.IsValid())
163         Вызывает DeviceListComboButton->Invalidate(EInvalidateWidgetReason::Paint)
169 Возвращает true
```

<a id="sym-1004057"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 172 · function

```
void FAudioOutputDeviceCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 172–300

```
174 Объявляет — using namespace Audio;
176 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("AudioOutputDevice"));
179 Если (!IsDeviceSettingsEnabled())
181   Вызывает Category.SetCategoryVisibility(false)
182   Завершает вызов без значения
185 Объявляет — const IDetailLayoutBuilder& DetailLayout = Category.GetParentLayout();
187 Вызывает AddPlatformRow(Category, DetailLayout)
189 Записывает в UseSystemDevicePropertyHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAudioEditorSettings, bUseSystemDevice))
192 Если (UseSystemDevicePropertyHandle.IsValid())
194   Объявляет — IDetailPropertyRow& UseSystemPropertyRow = Category.AddProperty(UseSystemDevicePropertyHandle);
196   Операция — UseSystemPropertyRow.CustomWidget() .NameContent() [ UseSystemDevicePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { bool bUseSystemDefault; UseSystemDevicePropertyHandle->GetValue(bUseSystemDefault); return bUseSystemDefault ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) -> void { using namespace Audio; bool bUseSystemDefault = (NewState == ECheckBoxState::Checked); UseSystemDevicePropertyHandle->SetValue(bUseSystemDefault); SetIsListeningForDeviceEvents(bUseSystemDefault); TOptional<FAudioPlatformDeviceInfo> DefaultDeviceInfo = FindDefaultOutputDevice(); if (DefaultDeviceInfo.IsSet()) { if (bUseSystemDefault) { // This avoids a UI thrash due to the asynchronous nature of device swaps. It will // take some time for the swap to complete so we set the UI name to that of the current // active device here (which is not the same for aggregate devices). CurrentDeviceName = GetCurrentAudioMixerDeviceName(); // Swap to current system default device RequestDeviceSwap(DefaultDeviceInfo->DeviceId); } else { // If we were using the system default device, and now we're not, lookup the current // system default device and set that as the current device. AudioDeviceIdPropertyHandle->SetValue(DefaultDeviceInfo->DeviceId); CurrentDeviceName = DefaultDeviceInfo->Name; } } }) ]
244 Записывает в AudioDeviceIdPropertyHandle значение DetailLayout.GetProperty(TEXT("AudioOutputDeviceId"))
245 Если (AudioDeviceIdPropertyHandle.IsValid())
247   Объявляет — IDetailPropertyRow& AudioDevicePropertyRow = Category.AddProperty(AudioDeviceIdPropertyHandle);
249   Объявляет — bool bUseSystemDefault;
250   Вызывает UseSystemDevicePropertyHandle->GetValue(bUseSystemDefault)
253   Если (bUseSystemDefault)
255     Записывает в CurrentDeviceName значение GetCurrentAudioMixerDeviceName()
257   Иначе
259     Объявляет — FString CurrentDeviceId;
260     Вызывает AudioDeviceIdPropertyHandle->GetValue(CurrentDeviceId)
261     Записывает в CurrentDeviceName значение GetDeviceNameForDeviceId(CurrentDeviceId)
264   Операция — AudioDevicePropertyRow.CustomWidget() .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Available Audio Output Devices"))) .ToolTipText(LOCTEXT("AudioOutputDeviceMenuNameToolTip", "Available Audio Output Devices")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SSimpleComboButton) .OnGetMenuContent(this, &FAudioOutputDeviceCustomization::OnGenerateDeviceMenu) .ToolTipText(LOCTEXT("AudioOutputDeviceMenuValueToolTip", "Available Audio Output Devices")) .HasDownArrow(true) .UsesSmallText(true) .IsEnabled_Lambda([this]() { bool bUseDefaultValue; UseSystemDevicePropertyHandle->GetValue(bUseDefaultValue); return !bUseDefaultValue; }) .Text_Lambda([this]() { return FText::AsCultureInvariant(CurrentDeviceName); }) ]
291   Объявляет — TSharedPtr<SWidget> NameWidget;
292   Вызывает AudioDevicePropertyRow.GetDefaultWidgets(NameWidget, DeviceListComboButton)
295 Объявляет — constexpr float TickDelay = 0.1f;
296 Если (!TickDelegateHandle.IsValid())
298   Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, TickDelay)
```

<a id="sym-1004058"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80202

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 205 · function

```
ECheckBoxState FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80202()
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [this]
206 Объявляет — bool bUseSystemDefault;
207 Вызывает UseSystemDevicePropertyHandle->GetValue(bUseSystemDefault)
209 Возвращает bUseSystemDefault ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1004059"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80302

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 212 · function

```
void FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80302(ECheckBoxState NewState)
```

Лямбда AST · строки 212–240

```
211 Захват лямбды — [this]
213 Объявляет — using namespace Audio;
215 Объявляет — bool bUseSystemDefault = (NewState == ECheckBoxState::Checked);
216 Вызывает UseSystemDevicePropertyHandle->SetValue(bUseSystemDefault)
217 Вызывает SetIsListeningForDeviceEvents(bUseSystemDefault)
219 Объявляет — TOptional<FAudioPlatformDeviceInfo> DefaultDeviceInfo = FindDefaultOutputDevice();
220 Если (DefaultDeviceInfo.IsSet())
222   Если (bUseSystemDefault)
227     Записывает в CurrentDeviceName значение GetCurrentAudioMixerDeviceName()
230     Вызывает RequestDeviceSwap(DefaultDeviceInfo->DeviceId)
232   Иначе
236     Вызывает AudioDeviceIdPropertyHandle->SetValue(DefaultDeviceInfo->DeviceId)
237     Записывает в CurrentDeviceName значение DefaultDeviceInfo->Name
```

<a id="sym-1004060"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80402

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 280 · function

```
FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80402()
```

Лямбда AST · строки 280–284

```
279 Захват лямбды — [this]
281 Объявляет — bool bUseDefaultValue;
282 Вызывает UseSystemDevicePropertyHandle->GetValue(bUseDefaultValue)
283 Возвращает !bUseDefaultValue
```

<a id="sym-1004061"></a>

## FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80502

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 286 · function

```
FAudioOutputDeviceCustomization::CustomizeDetails::__anonb8c863a80502()
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Возвращает FText::AsCultureInvariant(CurrentDeviceName)
```

<a id="sym-1004062"></a>

## FAudioOutputDeviceCustomization::AddPlatformRow

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 302 · function

```
void FAudioOutputDeviceCustomization::AddPlatformRow(IDetailCategoryBuilder & Category,const IDetailLayoutBuilder & DetailLayout)
```

AST · строки 302–344

```
304 Записывает в AudioPlatformPropertyHandle значение DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UAudioEditorSettings, AudioMixerModuleName))
305 Если (AudioPlatformPropertyHandle.IsValid())
307   Объявляет — IDetailPropertyRow& AudioPlatformPropertyRow = Category.AddProperty(AudioPlatformPropertyHandle);
309   Операция — AudioPlatformPropertyRow.CustomWidget() .NameContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT("Platform Audio API"))) .ToolTipText(LOCTEXT("AudioPlatformMenuNameToolTip", "Available Audio Platform API's. Requires restart to take effect.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SSearchableComboBox) .SearchVisibility(EVisibility::Collapsed) .InitiallySelectedItem(CurrentBackendName) .ToolTipText(LOCTEXT("AudioPlatformMenuValueToolTip", "Available Audio Platform API's. Requires restart to take effect.")) .OptionsSource(&AudioBackends) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont()); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> NewChoice, ESelectInfo::Type SelectType) { SetCurrentBackendName(*NewChoice); }) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromString(*CurrentBackendName); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1004063"></a>

## FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80602

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 325 · function

```
FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80602(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 325–329

```
324 Захват лямбды — []
326 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1004064"></a>

## FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80702

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 331 · function

```
FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80702(TSharedPtr<FString> NewChoice, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [this]
332 Вызывает SetCurrentBackendName(*NewChoice)
```

<a id="sym-1004065"></a>

## FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80802

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 337 · function

```
FAudioOutputDeviceCustomization::AddPlatformRow::__anonb8c863a80802()
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this]
338 Возвращает FText::FromString(*CurrentBackendName)
```

<a id="sym-1004066"></a>

## FAudioOutputDeviceCustomization::IsDeviceSettingsEnabled

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 346 · function

```
bool FAudioOutputDeviceCustomization::IsDeviceSettingsEnabled()
```

AST · строки 346–353

```
348 Ветка препроцессора — #if ENABLE_AUDIO_DEVICE_EDITOR_SETTINGS
349   Возвращает true
350   Ветка препроцессора — #else
351     Возвращает false
```

<a id="sym-1004067"></a>

## FAudioOutputDeviceCustomization::GetAvailableAudioOutputDevices

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 355 · function

```
TArray<Audio::FAudioPlatformDeviceInfo> FAudioOutputDeviceCustomization::GetAvailableAudioOutputDevices()
```

AST · строки 355–391

```
357 Объявляет — using namespace Audio;
359 Объявляет — TArray<FAudioPlatformDeviceInfo> OutputDevices;
361 Если (GEditor)
363   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
365     Если (Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
367       Если (IAudioPlatformDeviceInfoCache* DeviceInfoCache = MixerPlatform->GetDeviceInfoCache())
369         Записывает в OutputDevices значение DeviceInfoCache->GetAllActiveOutputDevices()
371       Иначе
373         Объявляет — uint32 NumOutputDevices = 0;
374         Вызывает MixerPlatform->GetNumOutputDevices(NumOutputDevices)
375         Вызывает OutputDevices.Reserve(NumOutputDevices)
376         Объявляет — FAudioPlatformDeviceInfo CurrentOutputDevice = MixerPlatform->GetPlatformDeviceInfo();
378         Цикл — for (uint32 i = 0; i < NumOutputDevices; ++i)
380           Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
381           Вызывает MixerPlatform->GetOutputDeviceInfo(i, DeviceInfo)
383           Вызывает OutputDevices.Emplace(MoveTemp(DeviceInfo))
390 Возвращает OutputDevices
```

<a id="sym-1004068"></a>

## FAudioOutputDeviceCustomization::FindDefaultOutputDevice

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 393 · function

```
TOptional<Audio::FAudioPlatformDeviceInfo> FAudioOutputDeviceCustomization::FindDefaultOutputDevice()
```

AST · строки 393–412

```
395 Объявляет — using namespace Audio;
397 Если (GEditor)
399   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
401     Если (Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
403       Если (IAudioPlatformDeviceInfoCache* DeviceInfoCache = MixerPlatform->GetDeviceInfoCache())
405         Возвращает DeviceInfoCache->FindDefaultOutputDevice()
411 Возвращает {}
```

<a id="sym-1004069"></a>

## FAudioOutputDeviceCustomization::GetDeviceInfo

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 414 · function

```
Audio::FAudioPlatformDeviceInfo FAudioOutputDeviceCustomization::GetDeviceInfo(const FString & InDeviceId)
```

AST · строки 414–442

```
416 Объявляет — using namespace Audio;
418 Если (GEditor)
420   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
422     Если (Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
424       Объявляет — uint32 NumOutputDevices = 0;
425       Вызывает AudioMixerPlatform->GetNumOutputDevices(NumOutputDevices)
427       Цикл — for (uint32 i = 0; i < NumOutputDevices; ++i)
429         Объявляет — FAudioPlatformDeviceInfo DeviceInfo;
430         Вызывает AudioMixerPlatform->GetOutputDeviceInfo(i, DeviceInfo)
432         Если (DeviceInfo.DeviceId == InDeviceId)
434           Возвращает DeviceInfo
441 Возвращает {}
```

<a id="sym-1004070"></a>

## FAudioOutputDeviceCustomization::GetDeviceNameForDeviceId

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 444 · function

```
FString FAudioOutputDeviceCustomization::GetDeviceNameForDeviceId(const FString & InDeviceId)
```

AST · строки 444–450

```
446 Объявляет — using namespace Audio;
448 Объявляет — FAudioPlatformDeviceInfo DeviceInfo = GetDeviceInfo(InDeviceId);
449 Возвращает DeviceInfo.Name
```

<a id="sym-1004071"></a>

## FAudioOutputDeviceCustomization::GetCurrentAudioMixerDeviceName

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 452 · function

```
FString FAudioOutputDeviceCustomization::GetCurrentAudioMixerDeviceName()
```

AST · строки 452–468

```
454 Объявляет — using namespace Audio;
456 Если (GEditor)
458   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
460     Если (Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
462       Возвращает AudioMixerPlatform->GetCurrentDeviceName()
467 Возвращает {}
```

<a id="sym-1004072"></a>

## FAudioOutputDeviceCustomization::SetIsListeningForDeviceEvents

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 470 · function

```
void FAudioOutputDeviceCustomization::SetIsListeningForDeviceEvents(bool bInListeningForDeviceEvents)
```

AST · строки 470–484

```
472 Объявляет — using namespace Audio;
474 Если (GEditor)
476   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
478     Если (Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
480       Вызывает AudioMixerPlatform->SetIsListeningForDeviceEvents(bInListeningForDeviceEvents)
```

<a id="sym-1004073"></a>

## FAudioOutputDeviceCustomization::RequestDeviceSwap

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 486 · function

```
void FAudioOutputDeviceCustomization::RequestDeviceSwap(const FString & InDeviceId)
```

AST · строки 486–500

```
488 Объявляет — using namespace Audio;
490 Если (GEditor)
492   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
494     Если (Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
496       Вызывает AudioMixerPlatform->RequestDeviceSwap(InDeviceId, /* force */true, TEXT("FAudioOutputDeviceCustomization::RequestDeviceSwap"))
```

<a id="sym-1004074"></a>

## FAudioOutputDeviceCustomization::IsAggregateHardwareDeviceId

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 502 · function

```
bool FAudioOutputDeviceCustomization::IsAggregateHardwareDeviceId(const FString & InDeviceId)
```

AST · строки 502–521

```
504 Объявляет — using namespace Audio;
506 Если (GEditor)
508   Если (FMixerDevice* AudioMixerDevice = FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(GEditor->GetEditorWorldContext().World()))
510     Если (Audio::IAudioMixerPlatformInterface* AudioMixerPlatform = AudioMixerDevice->GetAudioMixerPlatform())
512       Если (IAudioPlatformDeviceInfoCache* DeviceInfoCache = AudioMixerPlatform->GetDeviceInfoCache())
514         Возвращает DeviceInfoCache->IsAggregateHardwareDeviceId(*InDeviceId)
520 Возвращает false
```

<a id="sym-1004075"></a>

## FAudioOutputDeviceCustomization::OnGenerateDeviceMenu

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 523 · function

```
TSharedRef<SWidget> FAudioOutputDeviceCustomization::OnGenerateDeviceMenu()
```

AST · строки 523–587

```
525 Объявляет — using namespace Audio;
527 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr);
529 Объявляет — TArray<FAudioPlatformDeviceInfo> OutputDevices = GetAvailableAudioOutputDevices();
530 Объявляет — TArray<FAudioPlatformDeviceInfo> AggregateDevices;
531 Объявляет — TArray<FAudioPlatformDeviceInfo> NonAggregateDevices;
533 Перебор — for (const FAudioPlatformDeviceInfo& DeviceInfo : OutputDevices)
535   Если (IsAggregateHardwareDeviceId(DeviceInfo.DeviceId))
537     Вызывает AggregateDevices.Add(DeviceInfo)
539   Иначе
541     Вызывает NonAggregateDevices.Add(DeviceInfo)
545 Если (AggregateDevices.Num() > 0)
547   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AggregateDeviceMenuSection", "Aggregate Audio Output Devices"))
549   Перебор — for (const FAudioPlatformDeviceInfo& DeviceInfo : AggregateDevices)
551     Если (!DeviceInfo.Name.IsEmpty())
553       Вызывает MenuBuilder.AddMenuEntry( FText::FromString(DeviceInfo.Name), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAudioOutputDeviceCustomization::MenuItemDeviceSelected, DeviceInfo) ) )
564   Вызывает MenuBuilder.EndSection()
567 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AudioOutputDeviceMenuSection", "Audio Output Devices"))
569 Перебор — for (const FAudioPlatformDeviceInfo& DeviceInfo : NonAggregateDevices)
571   Если (!DeviceInfo.Name.IsEmpty())
573     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(DeviceInfo.Name), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FAudioOutputDeviceCustomization::MenuItemDeviceSelected, DeviceInfo) ) )
584 Вызывает MenuBuilder.EndSection()
586 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1004076"></a>

## FAudioOutputDeviceCustomization::MenuItemDeviceSelected

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 589 · function

```
void FAudioOutputDeviceCustomization::MenuItemDeviceSelected(Audio::FAudioPlatformDeviceInfo InDeviceInfo)
```

AST · строки 589–596

```
591 Записывает в CurrentDeviceName значение InDeviceInfo.Name
592 Вызывает AudioDeviceIdPropertyHandle->SetValue(InDeviceInfo.DeviceId)
595 Вызывает RequestDeviceSwap(InDeviceInfo.DeviceId)
```

<a id="sym-1004077"></a>

## FAudioOutputDeviceCustomization::GetCurrentBackendName

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 598 · function

```
TSharedPtr<FString> FAudioOutputDeviceCustomization::GetCurrentBackendName() const
```

AST · строки 598–621

```
600 Объявляет — FString DefaultAudioPlatform;
601 Объявляет — FString SectionName = UAudioEditorSettings::StaticClass()->GetPathName();
604 Объявляет — const bool bFoundModuleName = GConfig->GetString(*SectionName, TEXT("AudioMixerModuleName"), DefaultAudioPlatform, GEditorSettingsIni);
605 Если (!bFoundModuleName || DefaultAudioPlatform.IsEmpty())
607   Вызывает GConfig->GetString(TEXT("Audio"), TEXT("AudioMixerModuleName"), DefaultAudioPlatform, GEngineIni)
610 Объявляет — const int32 Index = AudioMixerPlatforms.IndexOfByPredicate([DefaultAudioPlatform](const FAudioPlatform& Platform) { return Platform.ModuleName == DefaultAudioPlatform; });
615 Если (AudioBackends.IsValidIndex(Index))
617   Возвращает AudioBackends[Index]
620 Возвращает MakeShared<FString>(TEXT("UNKNOWN"))
```

<a id="sym-1004078"></a>

## FAudioOutputDeviceCustomization::GetCurrentBackendName::__anonb8c863a80902

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 611 · function

```
FAudioOutputDeviceCustomization::GetCurrentBackendName::__anonb8c863a80902(const FAudioPlatform& Platform)
```

Лямбда AST · строки 611–613

```
610 Захват лямбды — [DefaultAudioPlatform]
612 Возвращает Platform.ModuleName == DefaultAudioPlatform
```

<a id="sym-1004079"></a>

## FAudioOutputDeviceCustomization::SetCurrentBackendName

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 623 · function

```
void FAudioOutputDeviceCustomization::SetCurrentBackendName(const FString & InBackendName)
```

AST · строки 623–639

```
625 Объявляет — int32 Index = AudioMixerPlatforms.IndexOfByPredicate([InBackendName](const FAudioPlatform& Platform) { return Platform.DisplayName == InBackendName; });
630 Если (AudioMixerPlatforms.IsValidIndex(Index) && AudioPlatformPropertyHandle.IsValid())
632   Вызывает AudioPlatformPropertyHandle->SetValue(AudioMixerPlatforms[Index].ModuleName)
635 Если (AudioBackends.IsValidIndex(Index))
637   Записывает в CurrentBackendName значение AudioBackends[Index]
```

<a id="sym-1004080"></a>

## FAudioOutputDeviceCustomization::SetCurrentBackendName::__anonb8c863a80a02

Source/Editor/AudioEditor/Private/AudioEditorSettings.cpp, строка 626 · function

```
FAudioOutputDeviceCustomization::SetCurrentBackendName::__anonb8c863a80a02(const FAudioPlatform& Platform)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [InBackendName]
627 Возвращает Platform.DisplayName == InBackendName
```

<a id="sym-1004081"></a>

## FSoundEffectPresetEditor::FSoundEffectPresetEditor

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 47 · function

```
FSoundEffectPresetEditor::FSoundEffectPresetEditor()
```

AST · строки 47–50

```
48 Инициализирует — : SoundEffectPreset(nullptr)
49 Пустое тело функции.
```

<a id="sym-1004082"></a>

## FSoundEffectPresetEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 52 · function

```
void FSoundEffectPresetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 52–76

```
54 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SoundEffectPresetEditor", "Sound Effect Editor"))
56 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
58 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FSoundEffectPresetEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
64 Цикл — for (int32 i = 0; i < UserWidgets.Num(); i++)
66   Объявляет — TStrongObjectPtr<UUserWidget> UserWidget = UserWidgets[i];
67   Объявляет — const FString ClassName = SoundEffectPreset->GetClass()->GetName();
68   Объявляет — FSlateIcon BPIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.CreateClassBlueprint");
70   Объявляет — const FName UserWidgetTabIdIndexed = FName(UserWidgetTabId.ToString() + FString(TEXT("_")) + FString::FromInt(i));
71   Вызывает InTabManager->RegisterTabSpawner(UserWidgetTabIdIndexed, FOnSpawnTab::CreateLambda([this, i](const FSpawnTabArgs& Args) { return SpawnTab_UserWidgetEditor(Args, i); })) .SetDisplayName(FText::Format(LOCTEXT("UserEditorTabFormat", "{0} Editor"), FText::FromString(ClassName))) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(BPIcon)
```

<a id="sym-1004083"></a>

## FSoundEffectPresetEditor::RegisterTabSpawners::__anone89785570102

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 71 · function

```
FSoundEffectPresetEditor::RegisterTabSpawners::__anone89785570102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [this, i]
71 Возвращает SpawnTab_UserWidgetEditor(Args, i)
```

<a id="sym-1004084"></a>

## FSoundEffectPresetEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 78 · function

```
void FSoundEffectPresetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 78–87

```
80 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
82 Цикл — for (int32 i = 0; i < UserWidgets.Num(); i++)
84   Объявляет — const FName UserWidgetTabIdIndexed = FName(UserWidgetTabId.ToString() + FString(TEXT("_")) + FString::FromInt(i));
85   Вызывает InTabManager->UnregisterTabSpawner(UserWidgetTabIdIndexed)
```

<a id="sym-1004085"></a>

## FSoundEffectPresetEditor::Init

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 89 · function

```
void FSoundEffectPresetEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundEffectPreset * InPresetToEdit,const TArray<UUserWidget * > & InWidgetBlueprints)
```

AST · строки 89–164

```
91 Если (!ensure(InPresetToEdit))
93   Завершает вызов без значения
96 Записывает в SoundEffectPreset значение TStrongObjectPtr<USoundEffectPreset>(InPresetToEdit)
97 Вызывает InitPresetWidgets(InWidgetBlueprints)
100 Вызывает InPresetToEdit->SetFlags(RF_Transactional)
102 Если (GEditor)
104   Вызывает GEditor->RegisterForUndo(this)
107 Объявляет — FDetailsViewArgs Args;
108 Записывает в Args.bHideSelectionTip значение true
109 Записывает в Args.NotifyHook значение this
111 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
112 Записывает в PropertiesView значение PropertyModule.CreateDetailView(Args)
113 Вызывает PropertiesView->SetObject(InPresetToEdit)
115 Объявляет — TSharedRef<FTabManager::FSplitter> TabSplitter = FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.225f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) );
125 Если (!UserWidgets.IsEmpty())
127   Вызывает TabSplitter->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.775f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.33f) ->AddTab(UserWidgetTabId, ETabState::OpenedTab) ) )
142 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SoundEffectPresetEditor_Layout_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split(TabSplitter) );
150 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
151 Объявляет — const bool bCreateDefaultToolbar = true;
152 Объявляет — const bool bToolbarFocusable = false;
153 Объявляет — const bool bUseSmallIcons = true;
154 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InPresetToEdit, bToolbarFocusable, bUseSmallIcons)
```

<a id="sym-1004086"></a>

## FSoundEffectPresetEditor::CloseWindow

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 166 · function

```
bool FSoundEffectPresetEditor::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

AST · строки 166–175

```
168 Если (FAssetEditorToolkit::CloseWindow(InCloseReason))
170   Вызывает UserWidgets.Reset()
171   Возвращает true
174 Возвращает false
```

<a id="sym-1004087"></a>

## FSoundEffectPresetEditor::GetEditorName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 177 · function

```
FName FSoundEffectPresetEditor::GetEditorName() const
```

AST · строки 177–180

```
179 Возвращает "Preset Editor"
```

<a id="sym-1004088"></a>

## FSoundEffectPresetEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 182 · function

```
FName FSoundEffectPresetEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SoundEffectPresetEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FName("SoundEffectPresetEditor")
```

<a id="sym-1004089"></a>

## FSoundEffectPresetEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 187 · function

```
FText FSoundEffectPresetEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Sound Effect Preset Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает LOCTEXT("AppLabel", "Sound Effect Preset Editor")
```

<a id="sym-1004090"></a>

## FSoundEffectPresetEditor::InitPresetWidgets

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 192 · function

```
void FSoundEffectPresetEditor::InitPresetWidgets(const TArray<UUserWidget * > & InWidgets)
```

AST · строки 192–210

```
194 Если (!SoundEffectPreset)
196   Завершает вызов без значения
199 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
201   Перебор — for (UUserWidget* Widget : InWidgets)
203     Если (Widget)
205       Вызывает UserWidgets.Add(TStrongObjectPtr<UUserWidget>(Widget))
206       Вызывает ISoundEffectPresetWidgetInterface::Execute_OnConstructed(Widget, SoundEffectPreset.Get())
```

<a id="sym-1004091"></a>

## FSoundEffectPresetEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 212 · function

```
FString FSoundEffectPresetEditor::GetWorldCentricTabPrefix() const
```

AST · строки 212–215

```
214 Возвращает LOCTEXT("WorldCentricTabPrefix", "SoundEffect ").ToString()
```

<a id="sym-1004092"></a>

## FSoundEffectPresetEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 217 · function

```
FLinearColor FSoundEffectPresetEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-1004093"></a>

## FSoundEffectPresetEditor::GetSnapLabelOrientation

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 222 · function

```
EOrientation FSoundEffectPresetEditor::GetSnapLabelOrientation() const
```

AST · строки 222–227

```
224 Возвращает FMultiBoxSettings::UseSmallToolBarIcons.Get() ? EOrientation::Orient_Horizontal : EOrientation::Orient_Vertical
```

<a id="sym-1004094"></a>

## FSoundEffectPresetEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 229 · function

```
void FSoundEffectPresetEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 229–239

```
231 Если (SoundEffectPreset)
233   Перебор — for (TStrongObjectPtr<UUserWidget>& UserWidget : UserWidgets)
235     Объявляет — const FName PropertyName = PropertyThatChanged->GetFName();
236     Вызывает ISoundEffectPresetWidgetInterface::Execute_OnPropertyChanged(UserWidget.Get(), SoundEffectPreset.Get(), PropertyName)
```

<a id="sym-1004095"></a>

## FSoundEffectPresetEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 241 · function

```
void FSoundEffectPresetEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

AST · строки 241–259

```
243 Если (SoundEffectPreset)
245   Перебор — for (TStrongObjectPtr<UUserWidget>& UserWidget : UserWidgets)
247     Объявляет — auto Node = PropertyThatChanged->GetHead();
248     Цикл с условием — while(Node)
250       Если (FProperty* Property = Node->GetValue())
252         Объявляет — const FName PropertyName = Property->GetFName();
253         Вызывает ISoundEffectPresetWidgetInterface::Execute_OnPropertyChanged(UserWidget.Get(), SoundEffectPreset.Get(), PropertyName)
255       Записывает в Node значение Node->GetNextNode()
```

<a id="sym-1004096"></a>

## FSoundEffectPresetEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 261 · function

```
TSharedRef<SDockTab> FSoundEffectPresetEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 261–270

```
263 Вызывает check(Args.GetTabId() == PropertiesTabId)
265 Возвращает SNew(SDockTab) .Label(LOCTEXT("SoundSoundEffectDetailsTitle", "Details")) [ PropertiesView.ToSharedRef() ]
```

<a id="sym-1004097"></a>

## FSoundEffectPresetEditor::SpawnTab_UserWidgetEditor

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 272 · function

```
TSharedRef<SDockTab> FSoundEffectPresetEditor::SpawnTab_UserWidgetEditor(const FSpawnTabArgs & Args,int32 WidgetIndex)
```

AST · строки 272–315

```
274 Объявляет — FName IconBrushName = ISoundEffectPresetWidgetInterface::Execute_GetIconBrushName(UserWidgets[WidgetIndex].Get());
275 Если (IconBrushName == FName())
277   Записывает в IconBrushName значение "GenericEditor.Tabs.Properties"
280 Объявляет — const FSlateBrush* IconBrush = FAppStyle::GetBrush(IconBrushName);
282 Объявляет — FText Label = FText::FromString(SoundEffectPreset->GetName());
283 Если (UserWidgets.Num() < WidgetIndex)
285   Объявляет — TSharedPtr<SDockTab> NewTab = SNew(SDockTab) .Label(Label) .TabColorScale(GetTabColorScale()) [ SNew(STextBlock) .Text(LOCTEXT("InvalidPresetEditor", "No editor available for SoundEffectPreset.  Widget Blueprint not found.")) ];
292   Вызывает NewTab->SetTabIcon(IconBrush)
293   Возвращает NewTab.ToSharedRef()
296 Объявляет — const FText CustomLabel = ISoundEffectPresetWidgetInterface::Execute_GetEditorName(UserWidgets[WidgetIndex].Get());
297 Если (!CustomLabel.IsEmpty())
299   Записывает в Label значение CustomLabel
302 Объявляет — TSharedPtr<SDockTab> NewTab = SNew(SDockTab) .Label(Label) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ UserWidgets[WidgetIndex]->TakeWidget() ] ];
313 Вызывает NewTab->SetTabIcon(IconBrush)
314 Возвращает NewTab.ToSharedRef()
```

<a id="sym-1004098"></a>

## FSoundEffectPresetEditor::PostUndo

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 317 · function

```
void FSoundEffectPresetEditor::PostUndo(bool bSuccess)
```

AST · строки 317–319

```
318 Пустое тело функции.
```

<a id="sym-1004099"></a>

## FSoundEffectPresetEditor::PostRedo

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.cpp, строка 321 · function

```
void FSoundEffectPresetEditor::PostRedo(bool bSuccess)
```

AST · строки 321–323

```
322 Пустое тело функции.
```

<a id="sym-1004100"></a>

## FSoundEffectPresetEditor::FSoundEffectPresetEditor

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 33 · prototype

```
FSoundEffectPresetEditor::FSoundEffectPresetEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004081)

<a id="sym-1004101"></a>

## FSoundEffectPresetEditor::~FSoundEffectPresetEditor

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 34 · prototype

```
FSoundEffectPresetEditor::~FSoundEffectPresetEditor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1004102"></a>

## FSoundEffectPresetEditor::Init

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 36 · prototype

```
void FSoundEffectPresetEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundEffectPreset * PresetToEdit,const TArray<UUserWidget * > & InWidgetBlueprints)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004085)

<a id="sym-1004103"></a>

## FSoundEffectPresetEditor::CloseWindow

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 39 · prototype

```
bool FSoundEffectPresetEditor::CloseWindow(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004086)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1004104"></a>

## FSoundEffectPresetEditor::GetEditorName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 40 · prototype

```
FName FSoundEffectPresetEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004087)

<a id="sym-1004105"></a>

## FSoundEffectPresetEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 41 · prototype

```
FName FSoundEffectPresetEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004088)

<a id="sym-1004106"></a>

## FSoundEffectPresetEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 42 · prototype

```
FText FSoundEffectPresetEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004089)

<a id="sym-1004107"></a>

## FSoundEffectPresetEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 43 · prototype

```
FString FSoundEffectPresetEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004091)

<a id="sym-1004108"></a>

## FSoundEffectPresetEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 44 · prototype

```
FLinearColor FSoundEffectPresetEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004092)

<a id="sym-1004109"></a>

## FSoundEffectPresetEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 45 · prototype

```
void FSoundEffectPresetEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004082)

<a id="sym-1004110"></a>

## FSoundEffectPresetEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 46 · prototype

```
void FSoundEffectPresetEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004084)

<a id="sym-1004111"></a>

## FSoundEffectPresetEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 49 · prototype

```
void FSoundEffectPresetEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004094)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1004112"></a>

## FSoundEffectPresetEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 50 · prototype

```
void FSoundEffectPresetEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004095)

<a id="sym-1004113"></a>

## FSoundEffectPresetEditor::PostUndo

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 52 · prototype

```
void FSoundEffectPresetEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004098)

<a id="sym-1004114"></a>

## FSoundEffectPresetEditor::PostRedo

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 53 · prototype

```
void FSoundEffectPresetEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004099)

<a id="sym-1004115"></a>

## FSoundEffectPresetEditor::InitPresetWidgets

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 57 · prototype

```
void FSoundEffectPresetEditor::InitPresetWidgets(const TArray<UUserWidget * > & InWidgets)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004090)

Комментарий исходника

```
Initializes all preset user widgets.
```

<a id="sym-1004116"></a>

## FSoundEffectPresetEditor::SpawnTab_UserWidgetEditor

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 60 · prototype

```
TSharedRef<SDockTab> FSoundEffectPresetEditor::SpawnTab_UserWidgetEditor(const FSpawnTabArgs & Args,int32 WidgetIndex)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004097)

Комментарий исходника

```
Spawns the tab allowing for editing/viewing the blueprint widget for the associated SoundEffectPreset
```

<a id="sym-1004117"></a>

## FSoundEffectPresetEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 63 · prototype

```
TSharedRef<SDockTab> FSoundEffectPresetEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004096)

Комментарий исходника

```
Spawns the tab allowing for editing/viewing details panel
```

<a id="sym-1004118"></a>

## FSoundEffectPresetEditor::GetSnapLabelOrientation

Source/Editor/AudioEditor/Private/Editors/SoundEffectPresetEditor.h, строка 66 · prototype

```
EOrientation FSoundEffectPresetEditor::GetSnapLabelOrientation() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004093)

Комментарий исходника

```
Get the orientation for the snap value controls.
```

<a id="sym-1004119"></a>

## UAudioBusFactory::UAudioBusFactory

Source/Editor/AudioEditor/Private/Factories/AudioBusFactory.cpp, строка 14 · function

```
UAudioBusFactory::UAudioBusFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UAudioBus::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditorImport значение false
20 Записывает в bEditAfterNew значение true
```

<a id="sym-1004120"></a>

## UAudioBusFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/AudioBusFactory.cpp, строка 23 · function

```
UObject * UAudioBusFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–28

```
25 Объявляет — UAudioBus* AudioBus = NewObject<UAudioBus>(InParent, InName, Flags);
27 Возвращает AudioBus
```

<a id="sym-1004121"></a>

## UAudioBusFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/AudioBusFactory.cpp, строка 30 · function

```
bool UAudioBusFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1004122"></a>

## UDialogueVoiceFactory::UDialogueVoiceFactory

Source/Editor/AudioEditor/Private/Factories/DialogueVoiceFactory.cpp, строка 14 · function

```
UDialogueVoiceFactory::UDialogueVoiceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UDialogueVoice::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-1004123"></a>

## UDialogueVoiceFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/DialogueVoiceFactory.cpp, строка 22 · function

```
UObject * UDialogueVoiceFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 22–25

```
24 Возвращает NewObject<UObject>(InParent, Class, Name, Flags)
```

<a id="sym-1004124"></a>

## UDialogueWaveFactory::UDialogueWaveFactory

Source/Editor/AudioEditor/Private/Factories/DialogueWaveFactory.cpp, строка 17 · function

```
UDialogueWaveFactory::UDialogueWaveFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в SupportedClass значение UDialogueWave::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1004125"></a>

## UDialogueWaveFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/DialogueWaveFactory.cpp, строка 25 · function

```
UObject * UDialogueWaveFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–39

```
27 Вызывает check(Class == SupportedClass)
28 Объявляет — UDialogueWave* DialogueWave = NewObject<UDialogueWave>(InParent, Name, Flags);
30 Если (InitialSoundWave)
32   Записывает в DialogueWave->SpokenText значение InitialSoundWave->SpokenText_DEPRECATED
33   Записывает в DialogueWave->bMature значение InitialSoundWave->bMature
36 Вызывает DialogueWave->UpdateContext(DialogueWave->ContextMappings[0], InitialSoundWave, InitialSpeakerVoice, InitialTargetVoices)
38 Возвращает DialogueWave
```

<a id="sym-1004126"></a>

## UReimportSoundFactory::UReimportSoundFactory

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 14 · function

```
UReimportSoundFactory::UReimportSoundFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–38

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение USoundWave::StaticClass()
18 Вызывает Formats.Add(TEXT("wav;Wave audio file"))
20 Ветка препроцессора — #if WITH_SNDFILE_IO
21   Вызывает Formats.Add(TEXT("aif;Audio Interchange File"))
22   Вызывает Formats.Add(TEXT("aiff;Audio Interchange File Format"))
23   Вызывает Formats.Add(TEXT("ogg;OGG Vorbis bitstream format"))
24   Вызывает Formats.Add(TEXT("flac;Free Lossless Audio Codec"))
25   Вызывает Formats.Add(TEXT("opus;OGG OPUS bitstream format"))
26   Вызывает Formats.Add(TEXT("mp3;MPEG Layer 3 Audio"))
29 Записывает в OverwriteOtherAssetTypes значение -1
31 Записывает в bCreateNew значение false
32 Записывает в bAutoCreateCue значение false
33 Записывает в bIncludeAttenuationNode значение false
34 Записывает в bIncludeModulatorNode значение false
35 Записывает в bIncludeLoopingNode значение false
36 Записывает в CueVolume значение 0.75f
37 Записывает в ImportPriority значение 1
```

<a id="sym-1004127"></a>

## UReimportSoundFactory::CanReimport

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 40 · function

```
bool UReimportSoundFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 40–62

```
42 Если (USoundWave* SoundWave = Cast<USoundWave>(Obj))
44   Вызывает SoundWave->AssetImportData->ExtractFilenames(OutFilenames)
46   Если (OutFilenames.Num() > 0 && !PreferredReimportPath.IsEmpty() && FPaths::GetExtension(PreferredReimportPath) != FPaths::GetExtension(*OutFilenames[0]))
48     Если (OverwriteOtherAssetTypes < 0)
50       Объявляет — EAppReturnType::Type ReturnValue = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format( NSLOCTEXT("ReimportSoundFactory", "ReImportOverwriteWarning", "You are attempting to re-import over existing sound(s) that was/were previously imported from a different source extension(s)/format(s).  Would you like to use the new extension(s)/format(s) instead?"), FText::FromName(*SoundWave->GetName())));
54       Записывает в OverwriteOtherAssetTypes значение ReturnValue == EAppReturnType::Yes ? 1 : 0
56     Возвращает OverwriteOtherAssetTypes != 0
59   Возвращает true
61 Возвращает false
```

<a id="sym-1004128"></a>

## UReimportSoundFactory::SetReimportPaths

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 64 · function

```
void UReimportSoundFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 64–71

```
66 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Obj);
67 Если (SoundWave && ensure(NewReimportPaths.Num() == 1))
69   Вызывает SoundWave->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-1004129"></a>

## UReimportSoundFactory::Reimport

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 73 · function

```
EReimportResult::Type UReimportSoundFactory::Reimport(UObject * Obj)
```

AST · строки 73–147

```
76 Если (!Obj || !Obj->IsA(USoundWave::StaticClass()))
78   Возвращает EReimportResult::Failed
81 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Obj);
82 Вызывает check(SoundWave)
84 Объявляет — const FString Filename = SoundWave->AssetImportData->GetFirstFilename();
85 Объявляет — const FString FileExtension = FPaths::GetExtension(Filename);
87 Ветка препроцессора — #if WITH_SNDFILE_IO
88   Объявляет — const bool bIsSupportedExtension = FCString::Stricmp(*FileExtension, TEXT("WAV")) == 0 || FCString::Stricmp(*FileExtension, TEXT("AIF")) == 0 || FCString::Stricmp(*FileExtension, TEXT("FLAC")) == 0 || FCString::Stricmp(*FileExtension, TEXT("OGG")) == 0 || FCString::Stricmp(*FileExtension, TEXT("OPUS")) == 0 || FCString::Stricmp(*FileExtension, TEXT("MP3")) == 0;
94   Ветка препроцессора — #else
95     Объявляет — const bool bIsSupportedExtension = FCString::Stricmp(*FileExtension, TEXT("WAV")) == 0;
99 Если (!bIsSupportedExtension)
101   Возвращает EReimportResult::Failed
105 Если (!Filename.Len())
109   Возвращает EReimportResult::Failed
112 Вызывает UE_LOGF(LogAudioEditor, Log, "Performing atomic reimport of [%ls]", *Filename)
115 Если (IFileManager::Get().FileSize(*Filename) == INDEX_NONE)
117   Вызывает UE_LOGF(LogAudioEditor, Warning, "-- cannot reimport: source file cannot be found.")
118   Возвращает EReimportResult::Failed
122 Вызывает SuppressImportDialogs()
124 Объявляет — bool OutCanceled = false;
125 Если (!ImportObject(SoundWave->GetClass(), SoundWave->GetOuter(), *SoundWave->GetName(), RF_Public | RF_Standalone, Filename, nullptr, OutCanceled))
127   Если (OutCanceled)
129     Вызывает UE_LOGF(LogAudioEditor, Warning, "-- import canceled")
130     Возвращает EReimportResult::Cancelled
133   Вызывает UE_LOGF(LogAudioEditor, Warning, "-- import failed")
134   Возвращает EReimportResult::Failed
137 Вызывает UE_LOGF(LogAudioEditor, Log, "-- imported successfully")
139 Вызывает SoundWave->AssetImportData->Update(Filename)
140 Вызывает SoundWave->InvalidateCompressedData()
141 Вызывает SoundWave->FreeResources()
142 Вызывает SoundWave->UpdatePlatformData()
143 Вызывает SoundWave->MarkPackageDirty()
144 Вызывает SoundWave->SetRedrawThumbnail(true)
146 Возвращает EReimportResult::Succeeded
```

<a id="sym-1004130"></a>

## UReimportSoundFactory::GetPriority

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 149 · function

```
int32 UReimportSoundFactory::GetPriority() const
```

AST · строки 149–152

```
151 Возвращает ImportPriority
```

<a id="sym-1004131"></a>

## UReimportSoundFactory::CleanUp

Source/Editor/AudioEditor/Private/Factories/ReimportSoundFactory.cpp, строка 154 · function

```
void UReimportSoundFactory::CleanUp()
```

Выполняет присваивание OverwriteOtherAssetTypes из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в OverwriteOtherAssetTypes значение -1
```

<a id="sym-1004132"></a>

## UReverbEffectFactory::UReverbEffectFactory

Source/Editor/AudioEditor/Private/Factories/ReverbEffectFactory.cpp, строка 14 · function

```
UReverbEffectFactory::UReverbEffectFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UReverbEffect::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditorImport значение false
21 Записывает в bEditAfterNew значение true
```

<a id="sym-1004133"></a>

## UReverbEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/ReverbEffectFactory.cpp, строка 24 · function

```
UObject * UReverbEffectFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–29

```
26 Объявляет — UReverbEffect* ReverbEffect = NewObject<UReverbEffect>(InParent, InName, Flags);
28 Возвращает ReverbEffect
```

<a id="sym-1004134"></a>

## USoundAttenuationFactory::USoundAttenuationFactory

Source/Editor/AudioEditor/Private/Factories/SoundAttenuationFactory.cpp, строка 14 · function

```
USoundAttenuationFactory::USoundAttenuationFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение USoundAttenuation::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditorImport значение false
20 Записывает в bEditAfterNew значение true
```

<a id="sym-1004135"></a>

## USoundAttenuationFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundAttenuationFactory.cpp, строка 23 · function

```
UObject * USoundAttenuationFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<USoundAttenuation>(InParent, Name, Flags)
```

<a id="sym-1004136"></a>

## USoundClassFactory::USoundClassFactory

Source/Editor/AudioEditor/Private/Factories/SoundClassFactory.cpp, строка 16 · function

```
USoundClassFactory::USoundClassFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SupportedClass значение USoundClass::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditorImport значение false
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1004137"></a>

## USoundClassFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundClassFactory.cpp, строка 25 · function

```
UObject * USoundClassFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–36

```
27 Объявляет — USoundClass* SoundClass = NewObject<USoundClass>(InParent, InName, Flags);
29 Объявляет — class FAudioDeviceManager* AudioDeviceManager = GEngine ? GEngine->GetAudioDeviceManager() : nullptr;
30 Если (AudioDeviceManager)
32   Вызывает AudioDeviceManager->InitSoundClasses()
35 Возвращает (SoundClass)
```

<a id="sym-1004138"></a>

## USoundConcurrencyFactory::USoundConcurrencyFactory

Source/Editor/AudioEditor/Private/Factories/SoundConcurrencyFactory.cpp, строка 14 · function

```
USoundConcurrencyFactory::USoundConcurrencyFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение USoundConcurrency::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditorImport значение false
20 Записывает в bEditAfterNew значение true
```

<a id="sym-1004139"></a>

## USoundConcurrencyFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundConcurrencyFactory.cpp, строка 23 · function

```
UObject * USoundConcurrencyFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–30

```
25 Объявляет — USoundConcurrency* NewConcurrency = NewObject<USoundConcurrency>(InParent, Name, Flags);
28 Вызывает NewConcurrency->Concurrency.SetEnableMaxCountPlatformScaling(true)
29 Возвращает NewConcurrency
```

<a id="sym-1004140"></a>

## USoundCueFactoryNew::USoundCueFactoryNew

Source/Editor/AudioEditor/Private/Factories/SoundCueFactoryNew.cpp, строка 28 · function

```
USoundCueFactoryNew::USoundCueFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–37

```
29 Инициализирует — : Super(ObjectInitializer)
32 Записывает в SupportedClass значение USoundCue::StaticClass()
34 Записывает в bCreateNew значение true
35 Записывает в bEditorImport значение false
36 Записывает в bEditAfterNew значение true
```

<a id="sym-1004141"></a>

## USoundCueFactoryNew::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundCueFactoryNew.cpp, строка 39 · function

```
UObject * USoundCueFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 39–99

```
41 Объявляет — USoundCue* SoundCue = NewObject<USoundCue>(InParent, Name, Flags);
43 Объявляет — constexpr int32 InitialPosX = -200;
44 Объявляет — constexpr int32 InitialPosY = 0;
46 Объявляет — TArray<TWeakObjectPtr<UObject>> SoundObjects;
47 Вызывает SoundObjects.Append(InitialSoundWaves)
48 Вызывает SoundObjects.Append(InitialDialogueWaves)
50 Если (SoundObjects.Num() > 0)
52   Если (SoundObjects.Num() == 1)
54     Объявляет — USoundNode* PlayerNode = USoundCueFactoryNew::CreateSoundPlayerNode(SoundCue, SoundObjects[0].Get(), InitialPosX, InitialPosY);
55     Записывает в SoundCue->FirstNode значение PlayerNode
56     Вызывает SoundCue->LinkGraphNodesFromSoundNodes()
58   Иначе
60     Объявляет — int32 PosX = InitialPosX;
61     Объявляет — int32 PosY = InitialPosY;
63     Объявляет — USoundNodeRandom* RandomNode = USoundCueFactoryNew::InsertRandomNode(SoundCue, PosX, PosY);
64     Обновляет PosX операцией -= с 300
66     Объявляет — TArray<USoundNode*> PlayerNodes;
67     Перебор — for (TWeakObjectPtr<UObject> SoundObject : SoundObjects)
69       Если (USoundNode* PlayerNode = USoundCueFactoryNew::CreateSoundPlayerNode(SoundCue, SoundObject.Get(), PosX, PosY))
71         Объявляет — const int32 ChildNodeIndex = RandomNode->ChildNodes.Num();
72         Если (ChildNodeIndex < RandomNode->GetMaxChildNodes())
74           Вызывает RandomNode->InsertChildNode(ChildNodeIndex)
75           Записывает в RandomNode->ChildNodes[ChildNodeIndex] значение PlayerNode
78         Вызывает PlayerNodes.Add(PlayerNode)
79         Обновляет PosY операцией += с 100
83     Если (SoundObjects.Num() > RandomNode->GetMaxChildNodes())
85       Вызывает UE_LOGF(LogAudio, Warning, "RandomNode is limited to %d input Sound Sources. Excess Sound Sources in SoundCue %ls will be left unconnected.", RandomNode->GetMaxChildNodes(), *Name.ToString())
88     Если (UEdGraph* SoundCueGraph = SoundCue->GetGraph())
90       Если (const USoundCueGraphSchema* GraphSchema = Cast<USoundCueGraphSchema>(SoundCueGraph->GetSchema()))
92         Вызывает GraphSchema->TryConnectNodes(PlayerNodes, RandomNode)
98 Возвращает SoundCue
```

<a id="sym-1004142"></a>

## USoundCueFactoryNew::InsertRandomNode

Source/Editor/AudioEditor/Private/Factories/SoundCueFactoryNew.cpp, строка 101 · function

```
USoundNodeRandom * USoundCueFactoryNew::InsertRandomNode(USoundCue * SoundCue,int32 NodePosX,int32 NodePosY)
```

AST · строки 101–114

```
103 Если (SoundCue)
105   Объявляет — USoundNodeRandom* RandomNode = SoundCue->ConstructSoundNode<USoundNodeRandom>();
106   Записывает в SoundCue->FirstNode значение RandomNode
107   Вызывает SoundCue->LinkGraphNodesFromSoundNodes()
108   Записывает в RandomNode->GraphNode->NodePosX значение NodePosX
109   Записывает в RandomNode->GraphNode->NodePosY значение NodePosY
111   Возвращает RandomNode
113 Возвращает nullptr
```

<a id="sym-1004143"></a>

## USoundCueFactoryNew::CreateSoundPlayerNode

Source/Editor/AudioEditor/Private/Factories/SoundCueFactoryNew.cpp, строка 116 · function

```
USoundNode * USoundCueFactoryNew::CreateSoundPlayerNode(USoundCue * SoundCue,UObject * SoundObject,int32 NodePosX,int32 NodePosY)
```

AST · строки 116–152

```
118 Если (!SoundCue || !SoundObject)
120   Возвращает nullptr
123 Если (USoundWave* SoundWave = Cast<USoundWave>(SoundObject))
125   Если (USoundNodeWavePlayer* WavePlayer = SoundCue->ConstructSoundNode<USoundNodeWavePlayer>())
127     Вызывает WavePlayer->SetSoundWave(SoundWave)
128     Записывает в WavePlayer->GraphNode->NodePosX значение NodePosX - CastChecked<USoundCueGraphNode>(WavePlayer->GetGraphNode())->EstimateNodeWidth()
129     Записывает в WavePlayer->GraphNode->NodePosY значение NodePosY
130     Возвращает WavePlayer
133 Иначе
133   Если (UDialogueWave* DialogueWave = Cast<UDialogueWave>(SoundObject))
135     Если (USoundNodeDialoguePlayer* DialoguePlayer = SoundCue->ConstructSoundNode<USoundNodeDialoguePlayer>())
137       Вызывает DialoguePlayer->SetDialogueWave(DialogueWave)
138       Записывает в DialoguePlayer->GraphNode->NodePosX значение NodePosX - CastChecked<USoundCueGraphNode>(DialoguePlayer->GetGraphNode())->EstimateNodeWidth()
139       Записывает в DialoguePlayer->GraphNode->NodePosY значение NodePosY
141       Если (DialogueWave->ContextMappings.Num() == 1)
143         Записывает в DialoguePlayer->DialogueWaveParameter.Context.Speaker значение DialogueWave->ContextMappings[0].Context.Speaker
144         Записывает в DialoguePlayer->DialogueWaveParameter.Context.Targets значение DialogueWave->ContextMappings[0].Context.Targets
147       Возвращает DialoguePlayer
151 Возвращает nullptr
```

<a id="sym-1004144"></a>

## __anon36c1c4ee0111::CanImportSoundWaves

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 56 · function

```
bool __anon36c1c4ee0111::CanImportSoundWaves()
```

AST · строки 56–75

```
59 Если (EnableUserSoundwaveImportCvar == 0)
61   Возвращает false
64 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
65 Объявляет — TSharedPtr<FPathPermissionList> AssetClassPermissionList = AssetTools.GetAssetClassPathPermissionList(EAssetClassAction::ImportAsset);
66 Если (AssetClassPermissionList && AssetClassPermissionList->HasFiltering())
68   Если (!AssetClassPermissionList->PassesFilter(USoundWave::StaticClass()->GetPathName()))
70     Возвращает false
74 Возвращает true
```

<a id="sym-1004145"></a>

## __anon36c1c4ee0111::InsertSoundNode

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 77 · function

```
void __anon36c1c4ee0111::InsertSoundNode(USoundCue * SoundCue,UClass * NodeClass,int32 NodeIndex)
```

AST · строки 77–97

```
79 Объявляет — USoundNode* SoundNode = SoundCue->ConstructSoundNode<USoundNode>(NodeClass);
82 Если (SoundNode->GetMaxChildNodes() > 0 && SoundNode->ChildNodes.Num() == 0)
84   Вызывает SoundNode->CreateStartingConnectors()
87 Записывает в SoundNode->GraphNode->NodePosX значение -150 * NodeIndex - 100
88 Записывает в SoundNode->GraphNode->NodePosY значение -35
91 Записывает в SoundNode->ChildNodes[0] значение SoundCue->FirstNode
94 Записывает в SoundCue->FirstNode значение SoundNode
96 Вызывает SoundCue->LinkGraphNodesFromSoundNodes()
```

<a id="sym-1004146"></a>

## __anon36c1c4ee0111::CreateSoundCue

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 99 · function

```
void __anon36c1c4ee0111::CreateSoundCue(USoundWave * Sound,UObject * InParent,EObjectFlags Flags,bool bIncludeAttenuationNode,bool bIncludeModulatorNode,bool bIncludeLoopingNode,float CueVolume)
```

AST · строки 99–142

```
102 Объявляет — FString SoundCueName = FString::Printf(TEXT("%s_Cue"), *Sound->GetName());
105 Объявляет — USoundCue* SoundCue = NewObject<USoundCue>(InParent, *SoundCueName, Flags);
106 Объявляет — USoundNodeWavePlayer* WavePlayer = SoundCue->ConstructSoundNode<USoundNodeWavePlayer>();
108 Объявляет — int32 NodeIndex = (int32)bIncludeAttenuationNode + (int32)bIncludeModulatorNode + (int32)bIncludeLoopingNode;
110 Записывает в WavePlayer->GraphNode->NodePosX значение -150 * NodeIndex - 100
111 Записывает в WavePlayer->GraphNode->NodePosY значение -35
114 Записывает в SoundCue->VolumeMultiplier значение CueVolume
116 Вызывает WavePlayer->SetSoundWave(Sound)
117 Записывает в SoundCue->FirstNode значение WavePlayer
118 Вызывает SoundCue->LinkGraphNodesFromSoundNodes()
120 Если (bIncludeLoopingNode)
122   Записывает в WavePlayer->bLooping значение true
125 Если (bIncludeModulatorNode)
127   Вызывает InsertSoundNode(SoundCue, USoundNodeModulator::StaticClass(), --NodeIndex)
130 Если (bIncludeAttenuationNode)
132   Вызывает InsertSoundNode(SoundCue, USoundNodeAttenuation::StaticClass(), --NodeIndex)
137 Если ((Flags & (RF_Public | RF_Standalone)) != 0)
140   Вызывает FAssetRegistryModule::AssetCreated(SoundCue)
```

<a id="sym-1004147"></a>

## USoundFactory::USoundFactory

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 145 · function

```
USoundFactory::USoundFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 145–171

```
146 Инициализирует — : Super(ObjectInitializer)
148 Записывает в SuppressImportDialogOptions значение ESuppressImportDialog::None
149 Записывает в TemplateSoundWave значение nullptr
151 Записывает в SupportedClass значение USoundWave::StaticClass()
152 Вызывает Formats.Add(TEXT("wav;Wave Audio File"))
154 Ветка препроцессора — #if WITH_SNDFILE_IO
155   Вызывает Formats.Add(TEXT("aif;Audio Interchange File"))
156   Вызывает Formats.Add(TEXT("aiff;Audio Interchange File Format"))
157   Вызывает Formats.Add(TEXT("ogg;OGG Vorbis bitstream format "))
158   Вызывает Formats.Add(TEXT("flac;Free Lossless Audio Codec"))
159   Вызывает Formats.Add(TEXT("opus;OGG OPUS bitstream format"))
160   Вызывает Formats.Add(TEXT("mp3;MPEG Layer 3 Audio"))
163 Записывает в bCreateNew значение false
164 Записывает в bAutoCreateCue значение false
165 Записывает в bIncludeAttenuationNode значение false
166 Записывает в bIncludeModulatorNode значение false
167 Записывает в bIncludeLoopingNode значение false
168 Записывает в CueVolume значение 0.75f
169 Записывает в CuePackageSuffix значение TEXT("_Cue")
170 Записывает в bEditorImport значение true
```

<a id="sym-1004148"></a>

## USoundFactory::FactoryCreateBinary

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 173 · function

```
UObject * USoundFactory::FactoryCreateBinary(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * FileType,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST с фрагментами · строки 173–234

```
186 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, Class, InParent, Name, FileType)
189 Объявляет — const uint64 Size = BufferEnd - Buffer;
190 Если (!IntFitsIn<int32>(Size))
192   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("File '%s' is too big (%umb), Max=%umb"), *Name.ToString(), Size>>20, TNumericLimits<int32>::Max()>>20)
193   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
194   Возвращает nullptr
198 Объявляет — UObject* SoundObject = nullptr;
201 Если (FCString::Stricmp(FileType, TEXT("WAV")) == 0)
203   Записывает в SoundObject значение CreateObject(Class, InParent, Name, Flags, Context, FileType, Buffer, BufferEnd, Warn)
205 Ветка препроцессора — #if WITH_SNDFILE_IO
206   Операция — else { // Read raw audio data TArray<uint8> RawAudioData
210   Вызывает RawAudioData.Empty(BufferEnd - Buffer)
211   Вызывает RawAudioData.AddUninitialized(BufferEnd - Buffer)
212   Вызывает FMemory::Memcpy(RawAudioData.GetData(), Buffer, RawAudioData.Num())
215   Объявляет — TArray<uint8> RawWaveData;
216   Если (Audio::SoundFileUtils::ConvertAudioToWav(RawAudioData, RawWaveData))
218     Объявляет — const uint8* Ptr = &RawWaveData[0];
222     Записывает в SoundObject значение CreateObject(Class, InParent, Name, Flags, Context, TEXT("WAV"), Ptr, Ptr + RawWaveData.Num(), Warn)
224   Фрагмент с неоднозначным синтаксисом — }
227 Если (!SoundObject)
230   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Failed to import sound wave %s"), *Name.ToString())
233 Возвращает SoundObject
```

<a id="sym-1004149"></a>

## USoundFactory::CreateObject

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 236 · function

```
UObject * USoundFactory::CreateObject(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,const TCHAR * FileType,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 236–806

```
249 Если (FCString::Stricmp(FileType, TEXT("WAV")) == 0)
252   Объявляет — const FString GroupName = InParent->GetFullGroupName(false);
253   Объявляет — FString CuePackageName = InParent->GetOutermost()->GetName();
254   Обновляет CuePackageName операцией += с CuePackageSuffix
255   Если (GroupName.Len() > 0 && GroupName != TEXT("None"))
257     Обновляет CuePackageName операцией += с TEXT(".")
258     Обновляет CuePackageName операцией += с GroupName
262   Объявляет — FText Reason;
263   Объявляет — const bool bCuePathIsValid = FName(*CuePackageSuffix).IsValidGroupName(Reason);
264   Объявляет — const bool bMoveCue = CuePackageSuffix.Len() > 0 && bCuePathIsValid && bAutoCreateCue;
265   Если (bAutoCreateCue)
267     Если (!bCuePathIsValid)
269       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("SoundFactory", "Import Failed", "Import failed for {0}: {1}"), FText::FromString(CuePackageName), Reason))
270       Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
271       Возвращает nullptr
275   Если (!CanImportSoundWaves())
277     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("SoundFactory", "Soundwave Import Not Allowed", "Soundwave import is not allowed ({0}: {1})"), FText::FromString(CuePackageName), Reason))
278     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
279     Возвращает nullptr
284   Объявляет — UPackage* CuePackage = bMoveCue ? CreatePackage( *CuePackageName) : nullptr;
287   Объявляет — USoundWave* ExistingSound = FindObject<USoundWave>(InParent, *Name.ToString());
292   Объявляет — const bool bFoundDeletedSound = ExistingSound && (!IsValid(ExistingSound) || !ExistingSound->IsAsset());
293   Если (bFoundDeletedSound)
295     Записывает в ExistingSound значение nullptr
298   Объявляет — TArray<UAudioComponent*> ComponentsToRestart;
299   Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
300   Если (AudioDeviceManager && ExistingSound)
303     Вызывает AudioDeviceManager->StopSoundsUsingResource(ExistingSound, &ComponentsToRestart)
308     Если (!ExistingSound->GetResourceData())
310       Объявляет — FName RuntimeFormat = ExistingSound->GetRuntimeFormat();
311       Вызывает ExistingSound->InitAudioResource(RuntimeFormat)
314     Если (ComponentsToRestart.Num() > 0)
316       Вызывает UE_LOGF(LogAudioEditor, Display, "Stopping the following AudioComponents referencing sound being imported")
317       Перебор — for (UAudioComponent* AudioComponent : ComponentsToRestart)
319         Вызывает UE_LOGF(LogAudioEditor, Display, "Component '%ls' Stopped", *AudioComponent->GetName())
320         Вызывает AudioComponent->Stop()
325   Если (!ExistingSound)
327     Вызывает UpdateTemplate()
330   Объявляет — bool bUseExistingSettings = SuppressImportDialogOptions & ESuppressImportDialog::Overwrite;
331   Если (ExistingSound && !bUseExistingSettings && !GIsAutomationTesting)
333     Обновляет SuppressImportDialogOptions операцией |= с ESuppressImportDialog::Overwrite
334     Вызывает DisplayOverwriteOptionsDialog(FText::Format( NSLOCTEXT("SoundFactory", "ImportOverwriteWarning", "You are about to import '{0}' over an existing sound."), FText::FromName(Name)))
338     Выбор ветви — switch (OverwriteYesOrNoToAllState)
341       Ветка EAppReturnType::Yes
342       Ветка EAppReturnType::YesAll
345         Записывает в bUseExistingSettings значение false
346         Выходит из ближайшего цикла или switch — break;
348       Ветка EAppReturnType::No
349       Ветка EAppReturnType::NoAll
352         Записывает в bUseExistingSettings значение true
353         Выходит из ближайшего цикла или switch — break;
355       Ветка default
357         Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
358         Возвращает nullptr
364   Объявляет — FString RootName = Name.GetPlainNameString();
365   Объявляет — FString AmbiXTag = RootName.Right(6).ToLower();
366   Объявляет — FString FuMaTag = RootName.Right(5).ToLower();
369   Объявляет — bool bIsAmbiX = (AmbiXTag == TEXT("_ambix"));
370   Объявляет — bool bIsFuMa = (FuMaTag == TEXT("_fuma"));
372   Объявляет — TArray<uint8> RawWaveData;
373   Объявляет — uint32 RawWaveDataBufferSize = BufferEnd - Buffer;
374   Вызывает RawWaveData.Empty(RawWaveDataBufferSize)
375   Вызывает RawWaveData.AddUninitialized(RawWaveDataBufferSize)
376   Вызывает FMemory::Memcpy(RawWaveData.GetData(), Buffer, RawWaveData.Num())
379   Объявляет — TArray<uint8> ConvertedRawWaveData;
382   Объявляет — FWaveModInfo WaveInfo;
383   Объявляет — FString ErrorMessage;
384   Если (!WaveInfo.ReadWaveInfo(RawWaveData.GetData(), RawWaveData.Num(), &ErrorMessage))
386     Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Unable to read wave file '%s' - \"%s\""), *Name.ToString(), *ErrorMessage)
387     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
388     Возвращает nullptr
392   Если (*WaveInfo.pBitsPerSample != 16 || !WaveInfo.IsFormatSupported())
394     Ветка препроцессора — #if WITH_SNDFILE_IO
395       Объявляет — const uint32 OrigNumSamples = Audio::SoundFileUtils::GetNumSamples(RawWaveData);
398       Если (Audio::SoundFileUtils::ConvertAudioToWav(RawWaveData, ConvertedRawWaveData))
400         Записывает в WaveInfo значение FWaveModInfo()
401         Если (!WaveInfo.ReadWaveInfo(ConvertedRawWaveData.GetData(), ConvertedRawWaveData.Num(), &ErrorMessage))
403           Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Failed to convert to 16 bit WAV source on import."))
404           Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
405           Возвращает nullptr
409         Объявляет — const uint32 ConvertedNumSamples = WaveInfo.GetNumSamples();
410         Вызывает ensure(ConvertedNumSamples == OrigNumSamples)
414       Записывает в Buffer значение ConvertedRawWaveData.GetData()
415       Записывает в RawWaveDataBufferSize значение ConvertedRawWaveData.Num() * sizeof(uint8)
417       Ветка препроцессора — #else
418         Вызывает WaveInfo.ReportImportFailure()
419         Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Only 16 bit WAV source files are supported on this editor platform."))
420         Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
421         Возвращает nullptr
426   Вызывает check(*WaveInfo.pBitsPerSample == 16)
429   Если ((bIsAmbiX || bIsFuMa) && (int32)*WaveInfo.pChannels != 4)
431     Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Tried to import ambisonics format file but requires exactly 4 channels: '%s'"), *Name.ToString())
432     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
433     Возвращает nullptr
437   Объявляет — int32 ChannelCount = (int32)*WaveInfo.pChannels;
438   Вызывает check(ChannelCount > 0)
440   Объявляет — int32 SizeOfSample = (*WaveInfo.pBitsPerSample) / 8;
442   Объявляет — int32 NumSamples = WaveInfo.SampleDataSize / SizeOfSample;
443   Объявляет — int32 NumFrames = NumSamples / ChannelCount;
445   Объявляет — const bool bLimitingSoundWaveLength = SoundWaveImportLengthLimitInSecondsCVar > 0.0f;
446   Объявляет — const float SoundDuration = (float)NumFrames / *WaveInfo.pSamplesPerSec;
447   Если (bLimitingSoundWaveLength && SoundDuration >= SoundWaveImportLengthLimitInSecondsCVar)
449     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("SoundFactory", "Soundwave is too long to import" , "{0} is {1} seconds in duration (this is over the limit of {2} seconds) {3}") , FText::FromString(CuePackageName), SoundDuration, SoundWaveImportLengthLimitInSecondsCVar, Reason))
453     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
454     Возвращает nullptr
459   Объявляет — USoundWave* Sound = (bUseExistingSettings && ExistingSound) ? ExistingSound : NewObject<USoundWave>(InParent, Name, Flags, TemplateSoundWave.Get());
463   Если (TemplateSoundWave.IsValid())
465     Записывает в Sound->SoundClassObject значение TemplateSoundWave->SoundClassObject
466     Записывает в Sound->ConcurrencySet значение TemplateSoundWave->ConcurrencySet
467     Записывает в Sound->CompressionQuality значение TemplateSoundWave->CompressionQuality
468     Записывает в Sound->SoundAssetCompressionType значение TemplateSoundWave->SoundAssetCompressionType
470     Вызывает Sound->ResetInvalidTemplateArguments()
476   Если (NumFrames > 0 && !bIsFuMa && !bIsAmbiX)
478     Объявляет — int32 EndChannelNonZero = 0;
479     Объявляет — int32 StartChannelNonZero = 0;
480     Объявляет — constexpr int16 LogDCLimit = 100;
481     Цикл — for (int32 Chan = 0; Chan < ChannelCount; ++Chan)
483       Объявляет — const int16* FirstFrame = (const int16*)WaveInfo.SampleDataStart;
484       Объявляет — const int16* LastFrame = FirstFrame + (NumFrames-1)*ChannelCount;
486       Обновляет FirstFrame операцией += с Chan
487       Обновляет LastFrame операцией += с Chan
489       Если (FMath::Abs(FirstFrame[0]) > LogDCLimit)
491         Операция — StartChannelNonZero++
494       Если (FMath::Abs(LastFrame[0]) > LogDCLimit)
496         Операция — EndChannelNonZero++
500     Если (EndChannelNonZero && StartChannelNonZero)
502       Вызывает Warn->Logf(ELogVerbosity::Log, TEXT("Imported audio has DC offsets larger than %d at the end of %d channel%s and the start of %d channel%s - may pop and not loop well: '%s'"), LogDCLimit, EndChannelNonZero, EndChannelNonZero > 1 ? TEXT("s") : TEXT(""), StartChannelNonZero, StartChannelNonZero > 1 ? TEXT("s") : TEXT(""), *Name.ToString())
504     Иначе
504       Если (EndChannelNonZero)
506         Вызывает Warn->Logf(ELogVerbosity::Log, TEXT("Imported audio has DC offsets larger than %d at the end of %d channel%s - may pop and not loop well: '%s'"), LogDCLimit, EndChannelNonZero, EndChannelNonZero > 1 ? TEXT("s") : TEXT(""), *Name.ToString())
508       Иначе
508         Если (StartChannelNonZero)
510           Вызывает Warn->Logf(ELogVerbosity::Log, TEXT("Imported audio has DC offsets larger than %d at the start of %d channel%s - may pop and not loop well: '%s'"), LogDCLimit, StartChannelNonZero, StartChannelNonZero > 1 ? TEXT("s") : TEXT(""), *Name.ToString())
514   Если (ChannelCount > 2)
517     Объявляет — TArray<int16> DeinterleavedAudioScratchBuffer;
520     Объявляет — TArray<uint8> RawChannelWaveData[SPEAKER_Count];
523     Объявляет — int16* SampleDataBuffer = (int16*)WaveInfo.SampleDataStart;
525     Объявляет — int32 TotalSize = 0;
527     Вызывает Sound->ChannelOffsets.Empty(SPEAKER_Count)
528     Вызывает Sound->ChannelOffsets.AddZeroed(SPEAKER_Count)
530     Вызывает Sound->ChannelSizes.Empty(SPEAKER_Count)
531     Вызывает Sound->ChannelSizes.AddZeroed(SPEAKER_Count)
533     Объявляет — TArray<int32> ChannelIndices;
534     Если (ChannelCount == 4)
536       Записывает в ChannelIndices значение { SPEAKER_FrontLeft, SPEAKER_FrontRight, SPEAKER_LeftSurround, SPEAKER_RightSurround }
543     Иначе
543       Если (ChannelCount == 6)
545         Записывает в ChannelIndices значение { SPEAKER_FrontLeft, SPEAKER_FrontRight, SPEAKER_FrontCenter, SPEAKER_LowFrequency, SPEAKER_LeftSurround, SPEAKER_RightSurround }
554       Иначе
554         Если (ChannelCount == 8)
556           Записывает в ChannelIndices значение { SPEAKER_FrontLeft, SPEAKER_FrontRight, SPEAKER_FrontCenter, SPEAKER_LowFrequency, SPEAKER_LeftSurround, SPEAKER_RightSurround, SPEAKER_LeftBack, SPEAKER_RightBack }
567         Иначе
569           Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Wave file '%s' has unsupported number of channels %d"), *Name.ToString(), ChannelCount)
570           Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
571           Возвращает nullptr
575     Вызывает check(ChannelCount == ChannelIndices.Num())
576     Цикл — for (int32 Chan = 0; Chan < ChannelCount; ++Chan)
579       Вызывает DeinterleavedAudioScratchBuffer.Empty(NumFrames)
580       Цикл — for (int32 Frame = 0; Frame < NumFrames; ++Frame)
582         Объявляет — const int32 SampleIndex = Frame * ChannelCount + Chan;
583         Вызывает DeinterleavedAudioScratchBuffer.Add(SampleDataBuffer[SampleIndex])
587       Вызывает SerializeWaveFile(RawChannelWaveData[Chan], (uint8*)DeinterleavedAudioScratchBuffer.GetData(), NumFrames * sizeof(int16), 1, *WaveInfo.pSamplesPerSec)
590       Записывает в Sound->ChannelOffsets[ChannelIndices[Chan]] значение TotalSize
593       Объявляет — const int32 ChannelSize = RawChannelWaveData[Chan].Num();
596       Записывает в Sound->ChannelSizes[ChannelIndices[Chan]] значение ChannelSize
599       Обновляет TotalSize операцией += с ChannelSize
607     Объявляет — FUniqueBuffer EditableBuffer = FUniqueBuffer::Alloc(TotalSize);
608     Объявляет — uint8* LockedData = (uint8*)EditableBuffer.GetData();
609     Объявляет — int16* LockedDataInt16 = reinterpret_cast<int16*>(LockedData);
611     Объявляет — int32 RawDataOffset = 0;
614     Если (bIsAmbiX || bIsFuMa)
616       Вызывает check(ChannelCount == 4)
618       Записывает в Sound->bIsAmbisonics значение true
620     Если (bIsFuMa)
622       Объявляет — int32 FuMaChannelIndices[4] = { 0, 2, 3, 1 };
623       Объявляет — const float ScalerPlus3dB = Audio::ConvertToLinear(3.0f);
625       Перебор — for (int32 ChannelIndex : FuMaChannelIndices)
627         Объявляет — const int32 ChannelSize = RawChannelWaveData[ChannelIndex].Num();
628         Вызывает FMemory::Memcpy(LockedData + RawDataOffset, RawChannelWaveData[ChannelIndex].GetData(), ChannelSize)
629         Обновляет RawDataOffset операцией += с ChannelSize
642     Иначе
644       Цикл — for (int32 Chan = 0; Chan < ChannelCount; ++Chan)
646         Объявляет — const int32 ChannelSize = RawChannelWaveData[Chan].Num();
647         Вызывает FMemory::Memcpy(LockedData + RawDataOffset, RawChannelWaveData[Chan].GetData(), ChannelSize)
648         Обновляет RawDataOffset операцией += с ChannelSize
652     Вызывает Sound->RawData.UpdatePayload(EditableBuffer.MoveToShared())
654   Иначе
657     Если (ExistingSound)
659       Вызывает ExistingSound->ChannelOffsets.Reset()
660       Вызывает ExistingSound->ChannelSizes.Reset()
661       Записывает в ExistingSound->bIsAmbisonics значение false
667     Вызывает Sound->RawData.UpdatePayload(FSharedBuffer::Clone(Buffer, RawWaveDataBufferSize))
671   Записывает в Sound->Duration значение SoundDuration
672   Вызывает Sound->SetImportedSampleRate(*WaveInfo.pSamplesPerSec)
673   Вызывает Sound->SetSampleRate(*WaveInfo.pSamplesPerSec)
674   Записывает в Sound->NumChannels значение ChannelCount
675   Записывает в Sound->TotalSamples значение *WaveInfo.pSamplesPerSec * Sound->Duration
678   Вызывает Sound->AssetImportData->Update(CurrentFilename)
680   Объявляет — int TotalNum = WaveInfo.WaveCues.Num() + WaveInfo.WaveSampleLoops.Num();
681   Вызывает Sound->CuePoints.Reset(TotalNum)
682   Объявляет — TSet<int32> WaveCuePointIDs;
683   Вызывает WaveCuePointIDs.Reserve(WaveInfo.WaveCues.Num())
686   Перебор — for (FWaveCue& WaveCue : WaveInfo.WaveCues)
688     Объявляет — FSoundWaveCuePoint NewCuePoint;
689     Записывает в NewCuePoint.CuePointID значение static_cast<int32>(WaveCue.CuePointID)
690     Записывает в NewCuePoint.FrameLength значение static_cast<int64>(WaveCue.SampleLength)
691     Записывает в NewCuePoint.FramePosition значение static_cast<int64>(WaveCue.Position)
692     Записывает в NewCuePoint.Label значение WaveCue.Label
693     Вызывает Sound->CuePoints.Add(NewCuePoint)
694     Вызывает WaveCuePointIDs.Add(NewCuePoint.CuePointID)
699   Объявляет — bool FoundInvalidSampleLoops = false;
700   Перебор — for (FWaveSampleLoop& SampleLoop : WaveInfo.WaveSampleLoops)
702     Объявляет — FSoundWaveCuePoint NewCuePoint;
703     Записывает в NewCuePoint.bIsLoopRegion значение true
704     Записывает в NewCuePoint.CuePointID значение static_cast<int32>(SampleLoop.LoopID)
705     Записывает в NewCuePoint.FramePosition значение static_cast<int64>(SampleLoop.StartFrame)
706     Записывает в NewCuePoint.FrameLength значение static_cast<int64>(SampleLoop.EndFrame) - static_cast<int64>(SampleLoop.StartFrame)
707     Если (SampleLoop.EndFrame <= SampleLoop.StartFrame)
709       Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("EndFrame must be greater than StartFrame when creating Cue Point from Sample Loop Region! LoopID = %d, StartFrame = %d, EndFrame = %d"), SampleLoop.LoopID, SampleLoop.StartFrame, SampleLoop.EndFrame)
713       Записывает в FoundInvalidSampleLoops значение true
714       Записывает в NewCuePoint.FrameLength значение 0
717     Если (WaveCuePointIDs.Contains(NewCuePoint.CuePointID))
719       Перебор — for (FSoundWaveCuePoint& CuePoint : Sound->CuePoints)
721         Если (CuePoint.CuePointID == NewCuePoint.CuePointID)
725           Записывает в CuePoint.bIsLoopRegion значение true
726           Записывает в CuePoint.FrameLength значение NewCuePoint.FrameLength
727           Выходит из ближайшего цикла или switch — break;
731     Иначе
733       Вызывает Sound->CuePoints.Add(NewCuePoint)
737   Ветка препроцессора — #if WITH_EDITORONLY_DATA
739     Записывает в Sound->CuePointOrigin значение Sound->CuePoints.IsEmpty() ? ESoundWaveCuePointOrigin::MarkerTransformation : ESoundWaveCuePointOrigin::WaveFile
744   Если (FoundInvalidSampleLoops)
746     Объявляет — FText InvalidSamplesText = NSLOCTEXT("SoundFactory", "Invalid Sample Loops", "Found sample loops with invalid start and end frames. See logs for more info.");
747     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("SoundFactory", "Import Failed", "Import failed for {0}: {1}"), FText::FromString(Name.ToString()), InvalidSamplesText))
748     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
749     Возвращает nullptr
753   Если (WaveInfo.TimecodeInfo)
755     Вызывает Sound->SetTimecodeInfo(*WaveInfo.TimecodeInfo)
757   Иначе
759     Вызывает Sound->SetTimecodeInfo(FSoundWaveTimecodeInfo{})
763   Вызывает Sound->InvalidateCompressedData(true /* bFreeResources */)
766   Если (Sound->IsStreaming(nullptr))
768     Вызывает Sound->LoadZerothChunk()
771   Вызывает Sound->PostImport()
773   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Sound)
775   Если (ExistingSound && bUseExistingSettings)
778     Вызывает Sound->PostEditChange()
782   Если (bAutoCreateCue)
784     Вызывает CreateSoundCue(Sound, bMoveCue ? CuePackage : InParent, Flags, bIncludeAttenuationNode, bIncludeModulatorNode, bIncludeLoopingNode, CueVolume)
787   Перебор — for (UAudioComponent* AudioComponent : ComponentsToRestart)
789     Вызывает AudioComponent->Play()
792   Вызывает Sound->SetRedrawThumbnail(true)
794   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("SoundFactory.SoundWaveImported"))
796   Возвращает Sound
798 Иначе
801   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Unrecognized sound format '%s' in %s"), FileType, *Name.ToString())
802   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
805 Возвращает nullptr
```

<a id="sym-1004150"></a>

## ShowUseTemplateDialog

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 808 · function

```
bool ShowUseTemplateDialog(const FString & SoundWaveName,bool & bOutRememberChoice)
```

AST · строки 808–889

```
810 Объявляет — bool bUserChoice = false;
811 Записывает в bOutRememberChoice значение false
813 Объявляет — TSharedPtr<SWindow> DialogWindow = SNew(SWindow) .Title(FText::FromString("SoundWave Import Options")) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false).SupportsMaximize(false);
819 Объявляет — TWeakPtr<SWindow> WeakWindow = DialogWindow;
821 Объявляет — TSharedPtr<SCheckBox> RememberCheckBox;
823 Вызывает DialogWindow->SetContent( SNew(SBorder) .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(5) [ SNew(STextBlock) .AutoWrapText(true) .Text(FText::Format( NSLOCTEXT("SoundFactory", "UseSoundWaveTemplate", "Use the selected Sound Wave '{0}' as a template for sound(s) being imported?"), FText::FromString(SoundWaveName))) ] + SVerticalBox::Slot().AutoHeight().Padding(5) [ SAssignNew(RememberCheckBox, SCheckBox) [ SNew(STextBlock).Text(NSLOCTEXT("SoundFactory", "RememberChoice", "Remember my choice")) ] ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Right).Padding(5) [ SNew(SUniformGridPanel).SlotPadding(5) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .Text(NSLOCTEXT("Generic", "Yes", "Yes")) .OnClicked_Lambda([WeakWindow, &bUserChoice]() { bUserChoice = true; if (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(PinnedWindow.ToSharedRef()); } return FReply::Handled(); }) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .Text(NSLOCTEXT("Generic", "No", "No")) .OnClicked_Lambda([WeakWindow]() { if (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(PinnedWindow.ToSharedRef()); } return FReply::Handled(); }) ] ] ])
884 Вызывает FSlateApplication::Get().AddModalWindow(DialogWindow.ToSharedRef(), nullptr)
886 Записывает в bOutRememberChoice значение RememberCheckBox.IsValid() && RememberCheckBox->IsChecked()
888 Возвращает bUserChoice
```

<a id="sym-1004151"></a>

## ShowUseTemplateDialog::__anon36c1c4ee0202

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 855 · function

```
ShowUseTemplateDialog::__anon36c1c4ee0202()
```

Лямбда AST · строки 855–864

```
854 Захват лямбды — [WeakWindow, &bUserChoice]
856 Записывает в bUserChoice значение true
858 Если (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin())
860   Вызывает FSlateApplication::Get().RequestDestroyWindow(PinnedWindow.ToSharedRef())
863 Возвращает FReply::Handled()
```

<a id="sym-1004152"></a>

## ShowUseTemplateDialog::__anon36c1c4ee0302

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 872 · function

```
ShowUseTemplateDialog::__anon36c1c4ee0302()
```

Лямбда AST · строки 872–879

```
871 Захват лямбды — [WeakWindow]
873 Если (TSharedPtr<SWindow> PinnedWindow = WeakWindow.Pin())
875   Вызывает FSlateApplication::Get().RequestDestroyWindow(PinnedWindow.ToSharedRef())
878 Возвращает FReply::Handled()
```

<a id="sym-1004153"></a>

## USoundFactory::SuppressImportDialogs

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 891 · function

```
void USoundFactory::SuppressImportDialogs()
```

AST · строки 891–894

```
893 Записывает в SuppressImportDialogOptions значение ESuppressImportDialog::Overwrite | ESuppressImportDialog::UseTemplate
```

<a id="sym-1004154"></a>

## USoundFactory::UpdateTemplate

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 896 · function

```
void USoundFactory::UpdateTemplate()
```

AST с фрагментами · строки 896–949

```
898 Объявляет — EUseTemplateSoundWaveDuringAssetImport& UseTemplateSoundWaveEditorSetting = GetMutableDefault<UAudioEditorPerProjectUserSettings>()->UseTemplateSoundWaveDuringAssetImport;
899 Объявляет — const bool bUseTemplate = UseTemplateSoundWaveEditorSetting != EUseTemplateSoundWaveDuringAssetImport::NeverUse;
901 Если (!IsAutomatedImport() && bUseTemplate && !TemplateSoundWave.IsValid() && !(SuppressImportDialogOptions & ESuppressImportDialog::UseTemplate))
903   Обновляет SuppressImportDialogOptions операцией |= с ESuppressImportDialog::UseTemplate
905   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
906   Объявляет — TArray<FAssetData> SelectedAssets;
907   Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
910   Если (SelectedAssets.Num() == 1)
912     Если (USoundWave* SoundWave = Cast<USoundWave>(SelectedAssets[0].GetAsset()))
914       Если (UseTemplateSoundWaveEditorSetting == EUseTemplateSoundWaveDuringAssetImport::AlwaysUse)
916         Записывает в TemplateSoundWave значение SoundWave
918         Завершает вызов без значения
921       Вызывает check(UseTemplateSoundWaveEditorSetting == EUseTemplateSoundWaveDuringAssetImport::AlwaysPrompt)
923       Объявляет — bool bRememberSelectedChoice = false;
924       Объявляет — const bool bUseTemplateSoundWave = ShowUseTemplateDialog(SoundWave->GetName(), bRememberSelectedChoice);
926       Если (bUseTemplateSoundWave)
928         Записывает в TemplateSoundWave значение SoundWave
931       Если (bRememberSelectedChoice)
933         Если (bUseTemplateSoundWave)
935           Записывает в UseTemplateSoundWaveEditorSetting значение EUseTemplateSoundWaveDuringAssetImport::AlwaysUse
937         Иначе
939           Записывает в UseTemplateSoundWaveEditorSetting значение EUseTemplateSoundWaveDuringAssetImport::NeverUse
942       Иначе
944         Записывает в UseTemplateSoundWaveEditorSetting значение EUseTemplateSoundWaveDuringAssetImport::AlwaysPrompt
```

<a id="sym-1004155"></a>

## USoundFactory::CleanUp

Source/Editor/AudioEditor/Private/Factories/SoundFactory.cpp, строка 951 · function

```
void USoundFactory::CleanUp()
```

AST · строки 951–955

```
953 Записывает в SuppressImportDialogOptions значение ESuppressImportDialog::None
954 Вызывает TemplateSoundWave.Reset()
```

<a id="sym-1004156"></a>

## FAssetClassParentFilter::IsClassAllowed

Source/Editor/AudioEditor/Private/Factories/SoundFactoryUtility.h, строка 18 · function

```
bool FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 18–22

```
20 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-1004157"></a>

## FAssetClassParentFilter::IsUnloadedClassAllowed

Source/Editor/AudioEditor/Private/Factories/SoundFactoryUtility.h, строка 24 · function

```
bool FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 24–28

```
26 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1004158"></a>

## USoundMixFactory::USoundMixFactory

Source/Editor/AudioEditor/Private/Factories/SoundMixFactory.cpp, строка 14 · function

```
USoundMixFactory::USoundMixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–23

```
15 Инициализирует — : Super(ObjectInitializer)
18 Записывает в SupportedClass значение USoundMix::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditorImport значение false
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1004159"></a>

## USoundMixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundMixFactory.cpp, строка 25 · function

```
UObject * USoundMixFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–30

```
27 Объявляет — USoundMix* Mix = NewObject<USoundMix>(InParent, InName, Flags);
29 Возвращает Mix
```

<a id="sym-1004160"></a>

## USoundSourceBusFactory::USoundSourceBusFactory

Source/Editor/AudioEditor/Private/Factories/SoundSourceBusFactory.cpp, строка 14 · function

```
USoundSourceBusFactory::USoundSourceBusFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–21

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение USoundSourceBus::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditorImport значение false
20 Записывает в bEditAfterNew значение true
```

<a id="sym-1004161"></a>

## USoundSourceBusFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceBusFactory.cpp, строка 23 · function

```
UObject * USoundSourceBusFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–28

```
25 Объявляет — USoundSourceBus* SoundSourceBus = NewObject<USoundSourceBus>(InParent, InName, Flags);
27 Возвращает SoundSourceBus
```

<a id="sym-1004162"></a>

## USoundSourceBusFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceBusFactory.cpp, строка 30 · function

```
bool USoundSourceBusFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1004163"></a>

## USoundSourceEffectFactory::USoundSourceEffectFactory

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 25 · function

```
USoundSourceEffectFactory::USoundSourceEffectFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–33

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в SupportedClass значение USoundEffectSourcePreset::StaticClass()
29 Записывает в bCreateNew значение true
30 Записывает в bEditorImport значение false
31 Записывает в bEditAfterNew значение true
32 Записывает в SoundEffectSourcepresetClass значение nullptr
```

<a id="sym-1004164"></a>

## USoundSourceEffectFactory::ConfigureProperties

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 35 · function

```
bool USoundSourceEffectFactory::ConfigureProperties()
```

AST · строки 35–61

```
37 Записывает в SoundEffectSourcepresetClass значение nullptr
40 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
42 Объявляет — FClassViewerInitializationOptions Options;
43 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
45 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShareable(new FAssetClassParentFilter);
46 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
48 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
49 Вызывает Filter->AllowedChildrenOfClasses.Add(USoundEffectSourcePreset::StaticClass())
51 Объявляет — const FText TitleText = LOCTEXT("CreateSoundSourceEffectOptions", "Pick Source Effect Class");
52 Объявляет — UClass* ChosenClass = nullptr;
53 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, USoundEffectSourcePreset::StaticClass());
55 Если (bPressedOk)
57   Записывает в SoundEffectSourcepresetClass значение ChosenClass
60 Возвращает bPressedOk
```

<a id="sym-1004165"></a>

## USoundSourceEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 63 · function

```
UObject * USoundSourceEffectFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 63–71

```
65 Объявляет — USoundEffectSourcePreset* NewSoundEffectSourcePreset = nullptr;
66 Если (SoundEffectSourcepresetClass != nullptr)
68   Записывает в NewSoundEffectSourcePreset значение NewObject<USoundEffectSourcePreset>(InParent, SoundEffectSourcepresetClass, InName, Flags)
70 Возвращает NewSoundEffectSourcePreset
```

<a id="sym-1004166"></a>

## USoundSourceEffectFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 73 · function

```
bool USoundSourceEffectFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1004167"></a>

## USoundSourceEffectChainFactory::USoundSourceEffectChainFactory

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 78 · function

```
USoundSourceEffectChainFactory::USoundSourceEffectChainFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 78–85

```
79 Инициализирует — : Super(ObjectInitializer)
81 Записывает в SupportedClass значение USoundEffectSourcePresetChain::StaticClass()
82 Записывает в bCreateNew значение true
83 Записывает в bEditorImport значение false
84 Записывает в bEditAfterNew значение true
```

<a id="sym-1004168"></a>

## USoundSourceEffectChainFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 87 · function

```
UObject * USoundSourceEffectChainFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 87–90

```
89 Возвращает NewObject<USoundEffectSourcePresetChain>(InParent, InName, Flags)
```

<a id="sym-1004169"></a>

## USoundSourceEffectChainFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSourceEffectFactory.cpp, строка 92 · function

```
bool USoundSourceEffectChainFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–95

```
94 Возвращает true
```

<a id="sym-1004170"></a>

## USoundSubmixEffectFactory::USoundSubmixEffectFactory

Source/Editor/AudioEditor/Private/Factories/SoundSubmixEffectFactory.cpp, строка 25 · function

```
USoundSubmixEffectFactory::USoundSubmixEffectFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–33

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в SupportedClass значение USoundEffectSubmixPreset::StaticClass()
29 Записывает в bCreateNew значение true
30 Записывает в bEditorImport значение false
31 Записывает в bEditAfterNew значение true
32 Записывает в SoundEffectSubmixPresetClass значение nullptr
```

<a id="sym-1004171"></a>

## USoundSubmixEffectFactory::ConfigureProperties

Source/Editor/AudioEditor/Private/Factories/SoundSubmixEffectFactory.cpp, строка 35 · function

```
bool USoundSubmixEffectFactory::ConfigureProperties()
```

AST · строки 35–61

```
37 Записывает в SoundEffectSubmixPresetClass значение nullptr
40 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
42 Объявляет — FClassViewerInitializationOptions Options;
43 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
45 Объявляет — TSharedPtr<FAssetClassParentFilter> Filter = MakeShareable(new FAssetClassParentFilter);
46 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
48 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
49 Вызывает Filter->AllowedChildrenOfClasses.Add(USoundEffectSubmixPreset::StaticClass())
51 Объявляет — const FText TitleText = LOCTEXT("CreateSoundSubmixEffectOptions", "Pick Submix Effect Class");
52 Объявляет — UClass* ChosenClass = nullptr;
53 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, USoundEffectSubmixPreset::StaticClass());
55 Если (bPressedOk)
57   Записывает в SoundEffectSubmixPresetClass значение ChosenClass
60 Возвращает bPressedOk
```

<a id="sym-1004172"></a>

## USoundSubmixEffectFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixEffectFactory.cpp, строка 63 · function

```
UObject * USoundSubmixEffectFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 63–71

```
65 Объявляет — USoundEffectSubmixPreset* NewSoundEffectSubmixPreset = nullptr;
66 Если (SoundEffectSubmixPresetClass != nullptr)
68   Записывает в NewSoundEffectSubmixPreset значение NewObject<USoundEffectSubmixPreset>(InParent, SoundEffectSubmixPresetClass, InName, Flags)
70 Возвращает NewSoundEffectSubmixPreset
```

<a id="sym-1004173"></a>

## USoundSubmixEffectFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixEffectFactory.cpp, строка 73 · function

```
bool USoundSubmixEffectFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–76

```
75 Возвращает true
```

<a id="sym-1004174"></a>

## USoundSubmixFactory::USoundSubmixFactory

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 16 · function

```
USoundSubmixFactory::USoundSubmixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–23

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в SupportedClass значение USoundSubmix::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в bEditorImport значение false
22 Записывает в bEditAfterNew значение true
```

<a id="sym-1004175"></a>

## USoundSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 25 · function

```
UObject * USoundSubmixFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–36

```
27 Объявляет — USoundSubmix* SoundSubmix = NewObject<USoundSubmix>(InParent, InName, Flags);
29 Объявляет — class FAudioDeviceManager* AudioDeviceManager = GEngine ? GEngine->GetAudioDeviceManager() : nullptr;
30 Если (AudioDeviceManager)
32   Вызывает AudioDeviceManager->InitSoundSubmixes()
35 Возвращает SoundSubmix
```

<a id="sym-1004176"></a>

## USoundSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 38 · function

```
bool USoundSubmixFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–41

```
40 Возвращает true
```

<a id="sym-1004177"></a>

## USoundfieldSubmixFactory::USoundfieldSubmixFactory

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 45 · function

```
USoundfieldSubmixFactory::USoundfieldSubmixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–52

```
46 Инициализирует — : Super(ObjectInitializer)
48 Записывает в SupportedClass значение USoundfieldSubmix::StaticClass()
49 Записывает в bCreateNew значение true
50 Записывает в bEditorImport значение false
51 Записывает в bEditAfterNew значение true
```

<a id="sym-1004178"></a>

## USoundfieldSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 54 · function

```
UObject * USoundfieldSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 54–65

```
56 Объявляет — USoundfieldSubmix* SoundSubmix = NewObject<USoundfieldSubmix>(InParent, Name, Flags);
58 Объявляет — class FAudioDeviceManager* AudioDeviceManager = GEngine ? GEngine->GetAudioDeviceManager() : nullptr;
59 Если (AudioDeviceManager)
61   Вызывает AudioDeviceManager->InitSoundSubmixes()
64 Возвращает SoundSubmix
```

<a id="sym-1004179"></a>

## USoundfieldSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 67 · function

```
bool USoundfieldSubmixFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-1004180"></a>

## UEndpointSubmixFactory::UEndpointSubmixFactory

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 74 · function

```
UEndpointSubmixFactory::UEndpointSubmixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 74–81

```
75 Инициализирует — : Super(ObjectInitializer)
77 Записывает в SupportedClass значение UEndpointSubmix::StaticClass()
78 Записывает в bCreateNew значение true
79 Записывает в bEditorImport значение false
80 Записывает в bEditAfterNew значение true
```

<a id="sym-1004181"></a>

## UEndpointSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 83 · function

```
UObject * UEndpointSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 83–94

```
85 Объявляет — UEndpointSubmix* SoundSubmix = NewObject<UEndpointSubmix>(InParent, Name, Flags);
87 Объявляет — class FAudioDeviceManager* AudioDeviceManager = GEngine ? GEngine->GetAudioDeviceManager() : nullptr;
88 Если (AudioDeviceManager)
90   Вызывает AudioDeviceManager->InitSoundSubmixes()
93 Возвращает SoundSubmix
```

<a id="sym-1004182"></a>

## UEndpointSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 96 · function

```
bool UEndpointSubmixFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–99

```
98 Возвращает true
```

<a id="sym-1004183"></a>

## USoundfieldEndpointSubmixFactory::USoundfieldEndpointSubmixFactory

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 104 · function

```
USoundfieldEndpointSubmixFactory::USoundfieldEndpointSubmixFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 104–111

```
105 Инициализирует — : Super(ObjectInitializer)
107 Записывает в SupportedClass значение USoundfieldEndpointSubmix::StaticClass()
108 Записывает в bCreateNew значение true
109 Записывает в bEditorImport значение false
110 Записывает в bEditAfterNew значение true
```

<a id="sym-1004184"></a>

## USoundfieldEndpointSubmixFactory::FactoryCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 113 · function

```
UObject * USoundfieldEndpointSubmixFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 113–124

```
115 Объявляет — USoundfieldEndpointSubmix* SoundSubmix = NewObject<USoundfieldEndpointSubmix>(InParent, Name, Flags);
117 Объявляет — class FAudioDeviceManager* AudioDeviceManager = GEngine ? GEngine->GetAudioDeviceManager() : nullptr;
118 Если (AudioDeviceManager)
120   Вызывает AudioDeviceManager->InitSoundSubmixes()
123 Возвращает SoundSubmix
```

<a id="sym-1004185"></a>

## USoundfieldEndpointSubmixFactory::CanCreateNew

Source/Editor/AudioEditor/Private/Factories/SoundSubmixFactory.cpp, строка 126 · function

```
bool USoundfieldEndpointSubmixFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-1004186"></a>

## SFindInSoundClassGraph::Construct

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 16 · function

```
void SFindInSoundClassGraph::Construct(const FArguments & InArgs,TSharedPtr<SGraphEditor> InGraphEditor)
```

AST · строки 16–94

```
18 Вызывает check(InGraphEditor.IsValid())
19 Вызывает check(InGraphEditor->GetCurrentGraph() != nullptr)
21 Записывает в GraphEditorPtr значение InGraphEditor
22 Записывает в OnResultActivated значение InArgs._OnSearchResultActivated
25 Вызывает InGraphEditor->GetCurrentGraph()->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSPLambda(this, [this](const FEdGraphEditAction& Action) { if (!SearchValue.IsEmpty()) { // Last case is to detect "Undo/Redo" of node addition/creation, as these don't appear as AddNode or RemoveNode. if (Action.Action == EEdGraphActionType::GRAPHACTION_AddNode || Action.Action == EEdGraphActionType::GRAPHACTION_RemoveNode || (Action.Action == EEdGraphActionType::GRAPHACTION_Default && Action.Nodes.IsEmpty() && Action.Graph == nullptr)) { InitiateSearch(); } } }))
38 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("Find_GraphSearchHint", "Search")) .OnTextChanged(this, &SFindInSoundClassGraph::OnSearchTextChanged) .OnTextCommitted(this, &SFindInSoundClassGraph::OnSearchTextCommitted) .DelayChangeNotificationsWhileTyping(true) .DelayChangeNotificationsWhileTypingSeconds(0.25f) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(STextBlock) .Visibility_Lambda([this](){ return SearchTextField->GetText().IsEmptyOrWhitespace() ? EVisibility::Hidden : EVisibility::Visible; }) .Text_Lambda([this]() { return FText::Format(LOCTEXT("Find_NumResultsFmt", "{0} matching {0}|plural(one=node,other=nodes)"), FoundNodeCount); }) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(4.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(ListView, SListViewType) .ListItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInSoundClassGraph::OnGenerateRow) .OnMouseButtonDoubleClick(this, &SFindInSoundClassGraph::OnSelectionDoubleClick) .SelectionMode(ESelectionMode::Single) .OnKeyDownHandler(FOnKeyDown::CreateSPLambda(this, [this](const FGeometry&, const FKeyEvent& Event) { if (Event.GetKey() == EKeys::Enter || Event.GetKey() == EKeys::SpaceBar) { TArray<FSearchResult> SelectedItems = ListView->GetSelectedItems(); if (!SelectedItems.IsEmpty()) { OnSelectionDoubleClick(SelectedItems[0]); return FReply::Handled(); } } return FReply::Unhandled(); })) ] ] ]
```

<a id="sym-1004187"></a>

## SFindInSoundClassGraph::Construct::__anon1b16761a0102

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 26 · function

```
SFindInSoundClassGraph::Construct::__anon1b16761a0102(const FEdGraphEditAction& Action)
```

Лямбда AST · строки 26–36

```
25 Захват лямбды — [this]
27 Если (!SearchValue.IsEmpty())
30   Если (Action.Action == EEdGraphActionType::GRAPHACTION_AddNode || Action.Action == EEdGraphActionType::GRAPHACTION_RemoveNode || (Action.Action == EEdGraphActionType::GRAPHACTION_Default && Action.Nodes.IsEmpty() && Action.Graph == nullptr))
33     Вызывает InitiateSearch()
```

<a id="sym-1004188"></a>

## SFindInSoundClassGraph::Construct::__anon1b16761a0202

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 62 · function

```
SFindInSoundClassGraph::Construct::__anon1b16761a0202()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Возвращает SearchTextField->GetText().IsEmptyOrWhitespace() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1004189"></a>

## SFindInSoundClassGraph::Construct::__anon1b16761a0302

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 63 · function

```
SFindInSoundClassGraph::Construct::__anon1b16761a0302()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [this]
63 Возвращает FText::Format(LOCTEXT("Find_NumResultsFmt", "{0} matching {0}|plural(one=node,other=nodes)"), FoundNodeCount)
```

<a id="sym-1004190"></a>

## SFindInSoundClassGraph::Construct::__anon1b16761a0402

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 78 · function

```
SFindInSoundClassGraph::Construct::__anon1b16761a0402(const FGeometry&, const FKeyEvent& Event)
```

Лямбда AST · строки 78–90

```
77 Захват лямбды — [this]
79 Если (Event.GetKey() == EKeys::Enter || Event.GetKey() == EKeys::SpaceBar)
81   Объявляет — TArray<FSearchResult> SelectedItems = ListView->GetSelectedItems();
82   Если (!SelectedItems.IsEmpty())
84     Вызывает OnSelectionDoubleClick(SelectedItems[0])
85     Возвращает FReply::Handled()
89 Возвращает FReply::Unhandled()
```

<a id="sym-1004191"></a>

## SFindInSoundClassGraph::FocusForUse

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 96 · function

```
void SFindInSoundClassGraph::FocusForUse()
```

AST · строки 96–104

```
99 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
100 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
103 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-1004192"></a>

## SFindInSoundClassGraph::FocusForUse

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 106 · function

```
void SFindInSoundClassGraph::FocusForUse(const FString & NewSearchTerms)
```

AST · строки 106–115

```
108 Вызывает FocusForUse()
110 Если (!NewSearchTerms.IsEmpty())
112   Вызывает SearchTextField->SetText(FText::FromString(NewSearchTerms))
113   Вызывает InitiateSearch()
```

<a id="sym-1004193"></a>

## SFindInSoundClassGraph::OnSearchTextChanged

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 117 · function

```
void SFindInSoundClassGraph::OnSearchTextChanged(const FText & Text)
```

AST · строки 117–121

```
119 Записывает в SearchValue значение Text.ToString()
120 Вызывает InitiateSearch()
```

<a id="sym-1004194"></a>

## SFindInSoundClassGraph::OnSearchTextCommitted

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 123 · function

```
void SFindInSoundClassGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 123–130

```
125 Если (CommitType == ETextCommit::OnEnter)
127   Записывает в SearchValue значение Text.ToString()
128   Вызывает InitiateSearch()
```

<a id="sym-1004195"></a>

## SFindInSoundClassGraph::InitiateSearch

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 132 · function

```
void SFindInSoundClassGraph::InitiateSearch()
```

AST · строки 132–190

```
134 Объявляет — TArray<FString> Tokens;
135 Если (SearchValue.Contains("\"") && SearchValue.ParseIntoArray(Tokens, TEXT("\""), true) > 0)
137   Перебор — for (FString& TokenIt : Tokens)
140     Записывает в TokenIt значение TokenIt.TrimQuotes()
142     Записывает в TokenIt значение TokenIt.Replace(TEXT(" "), TEXT(""))
147   Операция — struct FRemoveMatchingStrings { bool operator()(const FString& RemovalCandidate) const { return RemovalCandidate.IsEmpty(); } }
154   Вызывает Tokens.RemoveAll(FRemoveMatchingStrings())
156 Иначе
159   Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
162 Записывает в FoundNodeCount значение 0
163 Вызывает ItemsFound.Empty()
164 Если (Tokens.Num() > 0)
166   Записывает в HighlightText значение FText::FromString(SearchValue)
167   Вызывает MatchTokens(Tokens)
170 Операция — struct FSearchResultLexicalLess { [[nodiscard]] bool operator()(const FSearchResult& Lhs, const FSearchResult& Rhs) const { // Push invalid results at the bottom, if any if (!Lhs.IsValid()) { return false; } if (!Rhs.IsValid()) { return true; } // Otherwise sort lexically ascending return Lhs->SoundClass.GetName() < Rhs->SoundClass.GetName(); } }
188 Вызывает ItemsFound.StableSort(FSearchResultLexicalLess())
189 Вызывает ListView->RequestListRefresh()
```

<a id="sym-1004196"></a>

## SFindInSoundClassGraph::InitiateSearch::FRemoveMatchingStrings::operator ()

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 149 · function

```
bool SFindInSoundClassGraph::InitiateSearch::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

Возвращает результат RemovalCandidate.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает RemovalCandidate.IsEmpty()
```

<a id="sym-1004197"></a>

## SFindInSoundClassGraph::InitiateSearch::FSearchResultLexicalLess::operator ()

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 172 · function

```
bool SFindInSoundClassGraph::InitiateSearch::FSearchResultLexicalLess::operator ()(const FSearchResult & Lhs,const FSearchResult & Rhs) const
```

AST · строки 172–186

```
175 Если (!Lhs.IsValid())
177   Возвращает false
179 Если (!Rhs.IsValid())
181   Возвращает true
185 Возвращает Lhs->SoundClass.GetName() < Rhs->SoundClass.GetName()
```

<a id="sym-1004198"></a>

## SFindInSoundClassGraph::MatchTokens

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 192 · function

```
void SFindInSoundClassGraph::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 192–198

```
194 Если (TSharedPtr<SGraphEditor> GraphEditor = GraphEditorPtr.Pin())
196   Вызывает MatchTokensInGraph(GraphEditor->GetCurrentGraph(), Tokens)
```

<a id="sym-1004199"></a>

## SFindInSoundClassGraph::MatchTokensInGraph

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 200 · function

```
void SFindInSoundClassGraph::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

AST · строки 200–224

```
202 Если (!Graph)
204   Завершает вызов без значения
207 Цикл — for (auto It(Graph->Nodes.CreateConstIterator()); It; ++It)
209   Объявляет — UEdGraphNode* Node = *It;
211   Объявляет — FString NodeSearchString = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString().Replace(TEXT(" "), TEXT(""));
213   Если (StringMatchesSearchTokens(Tokens, NodeSearchString))
215     Вызывает ItemsFound.Emplace(CastChecked<USoundClassGraphNode>(Node))
216     Операция — FoundNodeCount++
220 Перебор — for (const UEdGraph* Subgraph : Graph->SubGraphs)
222   Вызывает MatchTokensInGraph(Subgraph, Tokens)
```

<a id="sym-1004200"></a>

## SFindInSoundClassGraph::OnGenerateRow

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 226 · function

```
TSharedRef<ITableRow> SFindInSoundClassGraph::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerList)
```

AST · строки 226–242

```
228 Возвращает SNew(STableRow<FSearchResult>, OwnerList) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(STextBlock) .Text(FText::FromString(GetNameSafe(InItem->SoundClass))) .HighlightText_Lambda([this](){ return HighlightText; }) ] ]
```

<a id="sym-1004201"></a>

## SFindInSoundClassGraph::OnGenerateRow::__anon1b16761a0502

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 239 · function

```
SFindInSoundClassGraph::OnGenerateRow::__anon1b16761a0502()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [this]
239 Возвращает HighlightText
```

<a id="sym-1004202"></a>

## SFindInSoundClassGraph::OnSelectionDoubleClick

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 244 · function

```
void SFindInSoundClassGraph::OnSelectionDoubleClick(FSearchResult Item)
```

AST · строки 244–250

```
246 Если (USoundClassGraphNode* Node = Item.Get())
248   Вызывает OnResultActivated.ExecuteIfBound(Node)
```

<a id="sym-1004203"></a>

## SFindInSoundClassGraph::StringMatchesSearchTokens

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.cpp, строка 252 · function

```
bool SFindInSoundClassGraph::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 252–265

```
254 Объявляет — bool bFoundAllTokens = true;
256 Перебор — for (const FString& Token : Tokens)
258   Если (!ComparisonString.Contains(Token))
260     Записывает в bFoundAllTokens значение false
261     Выходит из ближайшего цикла или switch — break;
264 Возвращает bFoundAllTokens
```

<a id="sym-1004204"></a>

## SFindInSoundClassGraph::DECLARE_DELEGATE_OneParam

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 16 · function

```
SFindInSoundClassGraph::DECLARE_DELEGATE_OneParam(FOnResultActivated,USoundClassGraphNode *)
```

Границы Ctags · строки 16–18

```
18 Пустое тело функции.
```

<a id="sym-1004205"></a>

## SFindInSoundClassGraph::SLATE_EVENT

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 19 · prototype

```
SFindInSoundClassGraph::SLATE_EVENT(FOnResultActivated,OnSearchResultActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1004206"></a>

## SFindInSoundClassGraph::FocusForUse

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 25 · prototype

```
void SFindInSoundClassGraph::FocusForUse()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004191)

Комментарий исходника

```
Focuses this widget's search box
```

<a id="sym-1004207"></a>

## SFindInSoundClassGraph::FocusForUse

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 27 · prototype

```
void SFindInSoundClassGraph::FocusForUse(const FString & NewSearchTerms)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004192)

Комментарий исходника

```
Focuses this widget's search box, and Initiates a search with given SearchTerms
```

<a id="sym-1004208"></a>

## SFindInSoundClassGraph::OnSearchTextChanged

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 34 · prototype

```
void SFindInSoundClassGraph::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004193)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-1004209"></a>

## SFindInSoundClassGraph::OnSearchTextCommitted

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 37 · prototype

```
void SFindInSoundClassGraph::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004194)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-1004210"></a>

## SFindInSoundClassGraph::OnSelectionDoubleClick

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 40 · prototype

```
void SFindInSoundClassGraph::OnSelectionDoubleClick(FSearchResult Item)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004202)

Комментарий исходника

```
Called when user double-clicks on a new result
```

<a id="sym-1004211"></a>

## SFindInSoundClassGraph::OnGenerateRow

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 43 · prototype

```
TSharedRef<ITableRow> SFindInSoundClassGraph::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerList)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004200)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-1004212"></a>

## SFindInSoundClassGraph::InitiateSearch

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 46 · prototype

```
void SFindInSoundClassGraph::InitiateSearch()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004195)

Комментарий исходника

```
Begins the search based on the SearchValue
```

<a id="sym-1004213"></a>

## SFindInSoundClassGraph::MatchTokens

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 49 · prototype

```
void SFindInSoundClassGraph::MatchTokens(const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004198)

Комментарий исходника

```
Find any results that contain all of the tokens
```

<a id="sym-1004214"></a>

## SFindInSoundClassGraph::MatchTokensInGraph

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 52 · prototype

```
void SFindInSoundClassGraph::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004199)

Комментарий исходника

```
Find any results that contain all of the tokens in provided graph
```

<a id="sym-1004215"></a>

## SFindInSoundClassGraph::StringMatchesSearchTokens

Source/Editor/AudioEditor/Private/SFindInSoundClassGraph.h, строка 55 · prototype

```
bool SFindInSoundClassGraph::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004203)

Комментарий исходника

```
Determines if a string matches the search tokens
```

<a id="sym-1004216"></a>

## SGraphNodeSoundBase::Construct

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.cpp, строка 17 · function

```
void SGraphNodeSoundBase::Construct(const FArguments & InArgs,class USoundCueGraphNode * InNode)
```

AST · строки 17–25

```
19 Записывает в this->GraphNode значение InNode
20 Записывает в this->SoundNode значение InNode
22 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
24 Вызывает this->UpdateGraphNode()
```

<a id="sym-1004217"></a>

## SGraphNodeSoundBase::CreateOutputSideAddButton

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.cpp, строка 27 · function

```
void SGraphNodeSoundBase::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 27–44

```
29 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( NSLOCTEXT("SoundNode", "SoundNodeAddPinButton", "Add input"), NSLOCTEXT("SoundNode", "SoundNodeAddPinButton_Tooltip", "Adds an input to the sound node") );
34 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
35 Обновляет AddPinPadding.Top операцией += с 6.0f
37 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-1004218"></a>

## SGraphNodeSoundBase::IsAddPinButtonVisible

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.cpp, строка 46 · function

```
EVisibility SGraphNodeSoundBase::IsAddPinButtonVisible() const
```

AST · строки 46–57

```
48 Объявляет — EVisibility ButtonVisibility = SGraphNode::IsAddPinButtonVisible();
49 Если (ButtonVisibility == EVisibility::Visible)
51   Если (!SoundNode->CanAddInputPin())
53     Записывает в ButtonVisibility значение EVisibility::Collapsed
56 Возвращает ButtonVisibility
```

<a id="sym-1004219"></a>

## SGraphNodeSoundBase::OnAddPin

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.cpp, строка 59 · function

```
FReply SGraphNodeSoundBase::OnAddPin()
```

AST · строки 59–64

```
61 Вызывает SoundNode->AddInputPin()
63 Возвращает FReply::Handled()
```

<a id="sym-1004220"></a>

## SGraphNodeSoundBase::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.h, строка 17 · function

```
SGraphNodeSoundBase::SLATE_BEGIN_ARGS(SGraphNodeSoundBase)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1004221"></a>

## SGraphNodeSoundBase::SLATE_END_ARGS

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.h, строка 18 · prototype

```
SGraphNodeSoundBase::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1004222"></a>

## SGraphNodeSoundBase::CreateOutputSideAddButton

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.h, строка 24 · prototype

```
void SGraphNodeSoundBase::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004217)

Комментарий исходника

```
SGraphNode Interface
```

<a id="sym-1004223"></a>

## SGraphNodeSoundBase::IsAddPinButtonVisible

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.h, строка 25 · prototype

```
EVisibility SGraphNodeSoundBase::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004218)

<a id="sym-1004224"></a>

## SGraphNodeSoundBase::OnAddPin

Source/Editor/AudioEditor/Private/SGraphNodeSoundBase.h, строка 26 · prototype

```
FReply SGraphNodeSoundBase::OnAddPin()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004219)

<a id="sym-1004225"></a>

## SGraphNodeSoundResult::Construct

Source/Editor/AudioEditor/Private/SGraphNodeSoundResult.cpp, строка 19 · function

```
void SGraphNodeSoundResult::Construct(const FArguments & InArgs,USoundCueGraphNode_Base * InNode)
```

AST · строки 19–26

```
21 Записывает в this->GraphNode значение InNode
23 Вызывает this->SetCursor(EMouseCursor::CardinalCross)
25 Вызывает this->UpdateGraphNode()
```

<a id="sym-1004226"></a>

## SGraphNodeSoundResult::CreateNodeContentArea

Source/Editor/AudioEditor/Private/SGraphNodeSoundResult.cpp, строка 28 · function

```
TSharedRef<SWidget> SGraphNodeSoundResult::CreateNodeContentArea()
```

AST · строки 28–60

```
30 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.SoundResultNode.Body")) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
```

<a id="sym-1004227"></a>

## SGraphNodeSoundResult::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SGraphNodeSoundResult.h, строка 14 · function

```
SGraphNodeSoundResult::SLATE_BEGIN_ARGS(SGraphNodeSoundResult)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1004228"></a>

## SGraphNodeSoundResult::SLATE_END_ARGS

Source/Editor/AudioEditor/Private/SGraphNodeSoundResult.h, строка 15 · prototype

```
SGraphNodeSoundResult::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1004229"></a>

## SGraphNodeSoundResult::CreateNodeContentArea

Source/Editor/AudioEditor/Private/SGraphNodeSoundResult.h, строка 21 · prototype

```
TSharedRef<SWidget> SGraphNodeSoundResult::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004226)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-1004230"></a>

## SSoundClassActionMenuItem::Construct

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 31 · function

```
void SSoundClassActionMenuItem::Construct(const FArguments & InArgs,TSharedPtr<FEdGraphSchemaAction> InAction,TWeakPtr<SSoundClassActionMenu> InOwner)
```

AST · строки 31–70

```
33 Вызывает check(InAction.IsValid())
35 Записывает в this->Owner значение InOwner
37 Объявляет — bool bIsNewSoundClass = false;
38 Если (InAction->GetTypeId() == FSoundClassGraphSchemaAction_NewNode::StaticGetTypeId())
40   Записывает в bIsNewSoundClass значение true
44 Если ( !bIsNewSoundClass )
46   Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InAction->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InAction->GetMenuDescription()) .HighlightText(InArgs._HighlightText) ] ]
61 Иначе
63   Объявляет — TSharedRef<SWidget> NewSoundClassWidget = CreateNewSoundClassWidget(InAction->GetMenuDescription(), InAction->GetTooltipDescription(), FCoreStyle::GetDefaultFontStyle("Regular", 9), InAction);
65   Операция — this->ChildSlot [ NewSoundClassWidget ]
```

<a id="sym-1004231"></a>

## SSoundClassActionMenuItem::CreateNewSoundClassWidget

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 72 · function

```
TSharedRef<SWidget> SSoundClassActionMenuItem::CreateNewSoundClassWidget(const FText & DisplayText,const FText & InToolTip,const FSlateFontInfo & NameFont,TSharedPtr<FEdGraphSchemaAction> & InAction)
```

AST · строки 72–109

```
74 Объявляет — FString ClassName;
75 Объявляет — FSoundClassGraphSchemaAction_NewNode* Action = static_cast<FSoundClassGraphSchemaAction_NewNode*>(InAction.Get());
76 Если ( Action )
78   Записывает в ClassName значение Action->NewSoundClassName
81 Возвращает SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(DisplayText) .Font(NameFont) .ToolTipText(InToolTip) ] +SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin(3,0) ) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(ClassName)) .ToolTipText(InToolTip) .OnTextCommitted( this, &SSoundClassActionMenuItem::OnNewSoundClassNameEntered, InAction ) .OnTextChanged( this, &SSoundClassActionMenuItem::OnNewSoundClassNameChanged, InAction ) .SelectAllTextWhenFocused( true ) .RevertTextOnEscape( true ) ] ]
```

<a id="sym-1004232"></a>

## SSoundClassActionMenuItem::OnNewSoundClassNameChanged

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 111 · function

```
void SSoundClassActionMenuItem::OnNewSoundClassNameChanged(const FText & NewText,TSharedPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 111–115

```
113 Объявляет — FSoundClassGraphSchemaAction_NewNode* Action = static_cast<FSoundClassGraphSchemaAction_NewNode*>(InAction.Get());
114 Записывает в Action->NewSoundClassName значение NewText.ToString()
```

<a id="sym-1004233"></a>

## SSoundClassActionMenuItem::OnNewSoundClassNameEntered

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 117 · function

```
void SSoundClassActionMenuItem::OnNewSoundClassNameEntered(const FText & NewText,ETextCommit::Type CommitInfo,TSharedPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 117–132

```
120 Если (CommitInfo != ETextCommit::OnEnter)
122   Завершает вызов без значения
125 Объявляет — FSoundClassGraphSchemaAction_NewNode* Action = static_cast<FSoundClassGraphSchemaAction_NewNode*>(InAction.Get());
126 Записывает в Action->NewSoundClassName значение *NewText.ToString()
128 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > ActionList;
129 Вызывает ActionList.Add( InAction )
131 Вызывает Owner.Pin()->OnActionSelected(ActionList, ESelectInfo::OnKeyPress)
```

<a id="sym-1004234"></a>

## SSoundClassActionMenu::~SSoundClassActionMenu

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 136 · function

```
SSoundClassActionMenu::~SSoundClassActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-1004235"></a>

## SSoundClassActionMenu::Construct

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 141 · function

```
void SSoundClassActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 141–165

```
143 Записывает в this->GraphObj значение InArgs._GraphObj
144 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
145 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
146 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
147 Записывает в this->bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
150 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5) [ SNew(SBox) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SSoundClassActionMenu::OnActionSelected) .OnCreateWidgetForAction( SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SSoundClassActionMenu::OnCreateWidgetForAction) ) .OnCollectAllActions(this, &SSoundClassActionMenu::CollectAllActions) .AutoExpandActionMenu(bAutoExpandActionMenu) .ShowFilterTextBox(false) ] ] )
```

<a id="sym-1004236"></a>

## SSoundClassActionMenu::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 167 · function

```
void SSoundClassActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 167–182

```
170 Объявляет — FGraphContextMenuBuilder ContextMenuBuilder(GraphObj);
171 Если (DraggedFromPins.Num() > 0)
173   Записывает в ContextMenuBuilder.FromPin значение DraggedFromPins[0]
177 Вызывает GraphObj->GetSchema()->GetGraphContextActions(ContextMenuBuilder)
181 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-1004237"></a>

## SSoundClassActionMenu::OnCreateWidgetForAction

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 184 · function

```
TSharedRef<SWidget> SSoundClassActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 184–188

```
186 Возвращает SNew(SSoundClassActionMenuItem, InCreateData->Action, SharedThis(this)) .HighlightText(InCreateData->HighlightText)
```

<a id="sym-1004238"></a>

## SSoundClassActionMenu::OnActionSelected

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.cpp, строка 191 · function

```
void SSoundClassActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 191–210

```
193 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
195   Если ( GraphObj != NULL )
197     Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++ )
199       Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
201       Если ( CurrentAction.IsValid() )
203         Вызывает FSlateApplication::Get().DismissAllMenus()
205         Вызывает CurrentAction->PerformAction(GraphObj, DraggedFromPins, NewNodePosition)
```

<a id="sym-1004239"></a>

## SSoundClassActionMenuItem::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 30 · function

```
SSoundClassActionMenuItem::SLATE_BEGIN_ARGS(SSoundClassActionMenuItem)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1004240"></a>

## SSoundClassActionMenuItem::SLATE_ATTRIBUTE

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 33 · prototype

```
SSoundClassActionMenuItem::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1004241"></a>

## SSoundClassActionMenuItem::CreateNewSoundClassWidget

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 40 · prototype

```
TSharedRef<SWidget> SSoundClassActionMenuItem::CreateNewSoundClassWidget(const FText & DisplayText,const FText & ToolTip,const FSlateFontInfo & NameFont,TSharedPtr<FEdGraphSchemaAction> & InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004231)

Комментарий исходника

```
Create the new sound class widget
```

<a id="sym-1004242"></a>

## SSoundClassActionMenuItem::OnNewSoundClassNameEntered

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 43 · prototype

```
void SSoundClassActionMenuItem::OnNewSoundClassNameEntered(const FText & NewText,ETextCommit::Type CommitInfo,TSharedPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004233)

Комментарий исходника

```
Called when confirming name for new sound class
```

<a id="sym-1004243"></a>

## SSoundClassActionMenuItem::OnNewSoundClassNameChanged

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 46 · prototype

```
void SSoundClassActionMenuItem::OnNewSoundClassNameChanged(const FText & NewText,TSharedPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004232)

Комментарий исходника

```
Called when text is changed for a new sound class name
```

<a id="sym-1004244"></a>

## SSoundClassActionMenu::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 56 · function

```
SSoundClassActionMenu::SLATE_BEGIN_ARGS(SSoundClassActionMenu)
```

AST · строки 56–60

```
57 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) , _NewNodePosition( FVector2D::ZeroVector ) , _AutoExpandActionMenu( true )
60 Пустое тело функции.
```

<a id="sym-1004245"></a>

## SSoundClassActionMenu::SLATE_ARGUMENT

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 62 · prototype

```
SSoundClassActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1004246"></a>

## SSoundClassActionMenu::~SSoundClassActionMenu

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 71 · prototype

```
SSoundClassActionMenu::~SSoundClassActionMenu()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004234)

<a id="sym-1004247"></a>

## SSoundClassActionMenu::OnActionSelected

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 83 · prototype

```
void SSoundClassActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004238)

<a id="sym-1004248"></a>

## SSoundClassActionMenu::OnCreateWidgetForAction

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 85 · prototype

```
TSharedRef<SWidget> SSoundClassActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004237)

<a id="sym-1004249"></a>

## SSoundClassActionMenu::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundClassActionMenu.h, строка 88 · prototype

```
void SSoundClassActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004236)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1004250"></a>

## SSoundCuePalette::Construct

Source/Editor/AudioEditor/Private/SSoundCuePalette.cpp, строка 12 · function

```
void SSoundCuePalette::Construct(const FArguments & InArgs)
```

AST · строки 12–24

```
15 Записывает в FilterData.InitOptions значение MakeShared<FClassViewerInitializationOptions>()
16 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
17 Записывает в FilterData.ClassFilter значение ClassViewerModule.CreateClassFilter(*FilterData.InitOptions)
18 Записывает в FilterData.FilterFuncs значение ClassViewerModule.CreateFilterFuncs()
19 Вызывает ClassViewerModule.GetOnGlobalClassViewerFilterModified().AddRaw(this, &SSoundCuePalette::OnGlobalClassViewerFilterModified)
20 Вызывает GetMutableDefault<USoundCueGraphSchema>()->UpdateSoundNodeList(FilterData)
23 Вызывает SGraphPalette::Construct(SGraphPalette::FArguments().AutoExpandActionMenu(true))
```

<a id="sym-1004251"></a>

## SSoundCuePalette::~SSoundCuePalette

Source/Editor/AudioEditor/Private/SSoundCuePalette.cpp, строка 26 · function

```
SSoundCuePalette::~SSoundCuePalette()
```

AST · строки 26–32

```
28 Если (FClassViewerModule* ClassViewerModule = FModuleManager::Get().GetModulePtr<FClassViewerModule>("ClassViewer"))
30   Вызывает ClassViewerModule->GetOnGlobalClassViewerFilterModified().RemoveAll(this)
```

<a id="sym-1004252"></a>

## SSoundCuePalette::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundCuePalette.cpp, строка 34 · function

```
void SSoundCuePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 34–43

```
36 Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
39 Вызывает GetDefault<USoundCueGraphSchema>()->GetPaletteActions(ActionMenuBuilder)
42 Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-1004253"></a>

## SSoundCuePalette::OnGlobalClassViewerFilterModified

Source/Editor/AudioEditor/Private/SSoundCuePalette.cpp, строка 45 · function

```
void SSoundCuePalette::OnGlobalClassViewerFilterModified()
```

AST · строки 45–49

```
47 Вызывает GetMutableDefault<USoundCueGraphSchema>()->UpdateSoundNodeList(FilterData)
48 Вызывает GraphActionMenu->RefreshAllActions(true)
```

<a id="sym-1004254"></a>

## SSoundCuePalette::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SSoundCuePalette.h, строка 19 · function

```
SSoundCuePalette::SLATE_BEGIN_ARGS(SSoundCuePalette)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1004255"></a>

## SSoundCuePalette::SLATE_END_ARGS

Source/Editor/AudioEditor/Private/SSoundCuePalette.h, строка 20 · prototype

```
SSoundCuePalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1004256"></a>

## SSoundCuePalette::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundCuePalette.h, строка 35 · prototype

```
void SSoundCuePalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004252)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1004257"></a>

## SSoundCuePalette::OnGlobalClassViewerFilterModified

Source/Editor/AudioEditor/Private/SSoundCuePalette.h, строка 38 · prototype

```
void SSoundCuePalette::OnGlobalClassViewerFilterModified()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004253)

Комментарий исходника

```
Callback when the class viewer filter has been modified
```

<a id="sym-1004258"></a>

## SSoundSubmixActionMenuItem::Construct

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 32 · function

```
void SSoundSubmixActionMenuItem::Construct(const FArguments & InArgs,TSharedPtr<FEdGraphSchemaAction> InAction,TWeakPtr<SSoundSubmixActionMenu> InOwner)
```

AST · строки 32–71

```
34 Вызывает check(InAction.IsValid())
36 Записывает в this->Owner значение InOwner
38 Объявляет — bool bIsNewSoundSubmix = false;
39 Если (InAction->GetTypeId() == FSoundSubmixGraphSchemaAction_NewNode::StaticGetTypeId())
41   Записывает в bIsNewSoundSubmix значение true
45 Если ( !bIsNewSoundSubmix )
47   Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InAction->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .Text(InAction->GetMenuDescription()) .HighlightText(InArgs._HighlightText) ] ]
62 Иначе
64   Объявляет — TSharedRef<SWidget> NewSoundSubmixWidget = CreateNewSoundSubmixWidget(InAction->GetMenuDescription(), InAction->GetTooltipDescription(), FCoreStyle::GetDefaultFontStyle("Regular", 9), InAction);
66   Операция — this->ChildSlot [ NewSoundSubmixWidget ]
```

<a id="sym-1004259"></a>

## SSoundSubmixActionMenuItem::CreateNewSoundSubmixWidget

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 73 · function

```
TSharedRef<SWidget> SSoundSubmixActionMenuItem::CreateNewSoundSubmixWidget(const FText & DisplayText,const FText & InToolTip,const FSlateFontInfo & NameFont,TSharedPtr<FEdGraphSchemaAction> & InAction)
```

AST · строки 73–110

```
75 Объявляет — FString SubmixName;
76 Объявляет — FSoundSubmixGraphSchemaAction_NewNode* Action = static_cast<FSoundSubmixGraphSchemaAction_NewNode*>(InAction.Get());
77 Если (Action)
79   Записывает в SubmixName значение Action->NewSoundSubmixName
82 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(DisplayText) .Font(NameFont) .ToolTipText(InToolTip) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(3,0)) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .Text(FText::FromString(SubmixName)) .ToolTipText(InToolTip) .OnTextCommitted(this, &SSoundSubmixActionMenuItem::OnNewSoundSubmixNameEntered, InAction) .OnTextChanged(this, &SSoundSubmixActionMenuItem::OnNewSoundSubmixNameChanged, InAction) .SelectAllTextWhenFocused(true) .RevertTextOnEscape(true) ] ]
```

<a id="sym-1004260"></a>

## SSoundSubmixActionMenuItem::OnNewSoundSubmixNameChanged

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 112 · function

```
void SSoundSubmixActionMenuItem::OnNewSoundSubmixNameChanged(const FText & NewText,TSharedPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 112–116

```
114 Объявляет — FSoundSubmixGraphSchemaAction_NewNode* Action = static_cast<FSoundSubmixGraphSchemaAction_NewNode*>(InAction.Get());
115 Записывает в Action->NewSoundSubmixName значение NewText.ToString()
```

<a id="sym-1004261"></a>

## SSoundSubmixActionMenuItem::OnNewSoundSubmixNameEntered

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 118 · function

```
void SSoundSubmixActionMenuItem::OnNewSoundSubmixNameEntered(const FText & NewText,ETextCommit::Type CommitInfo,TSharedPtr<FEdGraphSchemaAction> InAction)
```

AST · строки 118–133

```
121 Если (CommitInfo != ETextCommit::OnEnter)
123   Завершает вызов без значения
126 Объявляет — FSoundSubmixGraphSchemaAction_NewNode* Action = static_cast<FSoundSubmixGraphSchemaAction_NewNode*>(InAction.Get());
127 Записывает в Action->NewSoundSubmixName значение *NewText.ToString()
129 Объявляет — TArray< TSharedPtr<FEdGraphSchemaAction> > ActionList;
130 Вызывает ActionList.Add( InAction )
132 Вызывает Owner.Pin()->OnActionSelected(ActionList, ESelectInfo::OnKeyPress)
```

<a id="sym-1004262"></a>

## SSoundSubmixActionMenu::~SSoundSubmixActionMenu

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 137 · function

```
SSoundSubmixActionMenu::~SSoundSubmixActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-1004263"></a>

## SSoundSubmixActionMenu::Construct

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 142 · function

```
void SSoundSubmixActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 142–166

```
144 Записывает в this->GraphObj значение InArgs._GraphObj
145 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
146 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
147 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
148 Записывает в this->bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
151 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5) [ SNew(SBox) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SSoundSubmixActionMenu::OnActionSelected) .OnCreateWidgetForAction( SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SSoundSubmixActionMenu::OnCreateWidgetForAction) ) .OnCollectAllActions(this, &SSoundSubmixActionMenu::CollectAllActions) .AutoExpandActionMenu(bAutoExpandActionMenu) .ShowFilterTextBox(false) ] ] )
```

<a id="sym-1004264"></a>

## SSoundSubmixActionMenu::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 168 · function

```
void SSoundSubmixActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 168–182

```
171 Объявляет — FGraphContextMenuBuilder ContextMenuBuilder(GraphObj);
172 Если (DraggedFromPins.Num() > 0)
174   Записывает в ContextMenuBuilder.FromPin значение DraggedFromPins[0]
178 Вызывает GraphObj->GetSchema()->GetGraphContextActions(ContextMenuBuilder)
181 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-1004265"></a>

## SSoundSubmixActionMenu::OnCreateWidgetForAction

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 184 · function

```
TSharedRef<SWidget> SSoundSubmixActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

AST · строки 184–188

```
186 Возвращает SNew(SSoundSubmixActionMenuItem, InCreateData->Action, SharedThis(this)) .HighlightText(InCreateData->HighlightText)
```

<a id="sym-1004266"></a>

## SSoundSubmixActionMenu::OnActionSelected

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.cpp, строка 191 · function

```
void SSoundSubmixActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 191–210

```
193 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedActions.Num() == 0)
195   Если ( GraphObj != NULL )
197     Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedActions.Num(); ActionIndex++ )
199       Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedActions[ActionIndex];
201       Если ( CurrentAction.IsValid() )
203         Вызывает FSlateApplication::Get().DismissAllMenus()
205         Вызывает CurrentAction->PerformAction(GraphObj, DraggedFromPins, NewNodePosition)
```

<a id="sym-1004267"></a>

## SSoundSubmixActionMenuItem::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 30 · function

```
SSoundSubmixActionMenuItem::SLATE_BEGIN_ARGS(SSoundSubmixActionMenuItem)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-1004268"></a>

## SSoundSubmixActionMenuItem::SLATE_ATTRIBUTE

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 33 · prototype

```
SSoundSubmixActionMenuItem::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1004269"></a>

## SSoundSubmixActionMenuItem::CreateNewSoundSubmixWidget

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 40 · prototype

```
TSharedRef<SWidget> SSoundSubmixActionMenuItem::CreateNewSoundSubmixWidget(const FText & DisplayText,const FText & ToolTip,const FSlateFontInfo & NameFont,TSharedPtr<FEdGraphSchemaAction> & InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004259)

Комментарий исходника

```
Create the new sound submix widget
```

<a id="sym-1004270"></a>

## SSoundSubmixActionMenuItem::OnNewSoundSubmixNameEntered

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 43 · prototype

```
void SSoundSubmixActionMenuItem::OnNewSoundSubmixNameEntered(const FText & NewText,ETextCommit::Type CommitInfo,TSharedPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004261)

Комментарий исходника

```
Called when confirming name for new sound submix
```

<a id="sym-1004271"></a>

## SSoundSubmixActionMenuItem::OnNewSoundSubmixNameChanged

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 46 · prototype

```
void SSoundSubmixActionMenuItem::OnNewSoundSubmixNameChanged(const FText & NewText,TSharedPtr<FEdGraphSchemaAction> InAction)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004260)

Комментарий исходника

```
Called when text is changed for a new sound submix name
```

<a id="sym-1004272"></a>

## SSoundSubmixActionMenu::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 56 · function

```
SSoundSubmixActionMenu::SLATE_BEGIN_ARGS(SSoundSubmixActionMenu)
```

AST · строки 56–60

```
57 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) , _NewNodePosition( FVector2D::ZeroVector ) , _AutoExpandActionMenu( true )
60 Пустое тело функции.
```

<a id="sym-1004273"></a>

## SSoundSubmixActionMenu::SLATE_ARGUMENT

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 62 · prototype

```
SSoundSubmixActionMenu::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1004274"></a>

## SSoundSubmixActionMenu::~SSoundSubmixActionMenu

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 71 · prototype

```
SSoundSubmixActionMenu::~SSoundSubmixActionMenu()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004262)

<a id="sym-1004275"></a>

## SSoundSubmixActionMenu::OnActionSelected

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 83 · prototype

```
void SSoundSubmixActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004266)

<a id="sym-1004276"></a>

## SSoundSubmixActionMenu::OnCreateWidgetForAction

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 85 · prototype

```
TSharedRef<SWidget> SSoundSubmixActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004265)

<a id="sym-1004277"></a>

## SSoundSubmixActionMenu::CollectAllActions

Source/Editor/AudioEditor/Private/SSoundSubmixActionMenu.h, строка 88 · prototype

```
void SSoundSubmixActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004264)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-1004278"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSoundClassEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1004279"></a>

## FSoundClassEditor::ExtendToolbar

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 47 · function

```
void FSoundClassEditor::ExtendToolbar()
```

AST · строки 47–70

```
49 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
51 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateLambda([](FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Audition"); { ToolbarBuilder.AddToolBarButton(FSoundClassEditorCommands::Get().ToggleMute); ToolbarBuilder.AddToolBarButton(FSoundClassEditorCommands::Get().ToggleSolo); } ToolbarBuilder.EndSection(); }) )
66 Вызывает AddToolbarExtender(ToolbarExtender)
68 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
69 Вызывает AddToolbarExtender(AudioEditorModule->GetSoundClassToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1004280"></a>

## FSoundClassEditor::ExtendToolbar::__anon3f868b840102

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 56 · function

```
FSoundClassEditor::ExtendToolbar::__anon3f868b840102(FToolBarBuilder& ToolbarBuilder)
```

Лямбда AST · строки 56–63

```
55 Захват лямбды — []
57 Вызывает ToolbarBuilder.BeginSection("Audition")
59 Вызывает ToolbarBuilder.AddToolBarButton(FSoundClassEditorCommands::Get().ToggleMute)
60 Вызывает ToolbarBuilder.AddToolBarButton(FSoundClassEditorCommands::Get().ToggleSolo)
62 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1004281"></a>

## FSoundClassEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 75 · function

```
void FSoundClassEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 75–96

```
77 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SoundClassEditor", "Sound Class Editor"))
78 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
80 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
82 Вызывает InTabManager->RegisterTabSpawner(GraphCanvasTabId, FOnSpawnTab::CreateSP(this, &FSoundClassEditor::SpawnTab_GraphCanvas)) .SetDisplayName(LOCTEXT("GraphCanvasTab", "Graph")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
87 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FSoundClassEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
92 Вызывает InTabManager->RegisterTabSpawner(FindInSoundClassGraphTabId, FOnSpawnTab::CreateSP(this, &FSoundClassEditor::SpawnTab_Find)) .SetDisplayName(LOCTEXT("FindTab", "Find in Sound Class Graph")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults"))
```

<a id="sym-1004282"></a>

## FSoundClassEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 98 · function

```
void FSoundClassEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 98–105

```
100 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
102 Вызывает InTabManager->UnregisterTabSpawner(GraphCanvasTabId)
103 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
104 Вызывает InTabManager->UnregisterTabSpawner(FindInSoundClassGraphTabId)
```

<a id="sym-1004283"></a>

## FSoundClassEditor::InitSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 107 · function

```
void FSoundClassEditor::InitSoundClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 107–205

```
109 Записывает в SoundClass значение CastChecked<USoundClass>(ObjectToEdit)
111 Цикл с условием — while (SoundClass->ParentClass)
113   Записывает в SoundClass значение SoundClass->ParentClass
117 Вызывает SoundClass->SetFlags(RF_Transactional)
119 Вызывает GEditor->RegisterForUndo(this)
121 Вызывает FSoundClassEditorCommands::Register()
122 Вызывает BindCommands()
124 Если ( !SoundClass->SoundClassGraph )
126   Объявляет — USoundClassGraph* SoundClassGraph = CastChecked<USoundClassGraph>(FBlueprintEditorUtils::CreateNewGraph(SoundClass, NAME_None, USoundClassGraph::StaticClass(), USoundClassGraphSchema::StaticClass()));
127   Вызывает SoundClassGraph->SetRootSoundClass(SoundClass)
129   Записывает в SoundClass->SoundClassGraph значение SoundClassGraph
132 Вызывает CastChecked<USoundClassGraph>(SoundClass->SoundClassGraph)->RebuildGraph()
134 Вызывает CreateInternalWidgets()
136 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_SoundClassEditor_Layout_v3" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(GraphCanvasTabId, ETabState::OpenedTab) ) ) );
158 Записывает в FindWidget значение SNew(SFindInSoundClassGraph, GraphEditor) .OnSearchResultActivated(this, &FSoundClassEditor::OnSearchResultActivated)
161 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
162 Объявляет — const bool bCreateDefaultToolbar = true;
163 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, TEXT("SoundClassEditorApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, SoundClass)
165 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
166 Вызывает AddMenuExtender(AudioEditorModule->GetSoundClassMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
168 Вызывает ExtendToolbar()
169 Вызывает RegenerateMenusAndToolbars()
171 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
172   Если (GEditor->GetAudioDeviceManager())
174     Записывает в Debugger значение &GEditor->GetAudioDeviceManager()->GetDebugger()
178 Объявляет — bool bFoundClass = false;
179 Вызывает GraphEditor->SelectAllNodes()
180 Перебор — for (UObject* SelectedNode : GraphEditor->GetSelectedNodes())
182   Объявляет — USoundClassGraphNode* GraphNode = CastChecked<USoundClassGraphNode>(SelectedNode);
183   Если (GraphNode->SoundClass == ObjectToEdit)
185     Вызывает GraphEditor->ClearSelectionSet()
186     Вызывает GraphEditor->SetNodeSelection(GraphNode, true)
187     Вызывает GraphEditor->ZoomToFit(true)
188     Вызывает DetailsView->SetObject(ObjectToEdit)
189     Записывает в bFoundClass значение true
190     Выходит из ближайшего цикла или switch — break;
194 Если (!bFoundClass)
196   Вызывает GraphEditor->ClearSelectionSet()
198   Объявляет — const FText NotificationErrorText = FText::Format(LOCTEXT("SoundClassMalformed", "SoundClass {0} has a parent, but this parent does not have it as child!"), FText::AsCultureInvariant(ObjectToEdit->GetName()));
199   Объявляет — FNotificationInfo Info(NotificationErrorText);
200   Записывает в Info.ExpireDuration значение 3.0f
201   Записывает в Info.bFireAndForget значение true
202   Записывает в Info.Image значение FAppStyle::Get().GetBrush("Icons.Error")
203   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1004284"></a>

## FSoundClassEditor::BindCommands

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 207 · function

```
void FSoundClassEditor::BindCommands()
```

AST · строки 207–240

```
209 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FSoundClassEditor::UndoGraphAction))
213 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FSoundClassEditor::RedoGraphAction))
217 Объявляет — const FSoundClassEditorCommands& Commands = FSoundClassEditorCommands::Get();
219 Вызывает ToolkitCommands->MapAction( Commands.ToggleSolo, FExecuteAction::CreateSP(this, &FSoundClassEditor::ToggleSolo), FCanExecuteAction::CreateSP(this, &FSoundClassEditor::CanExcuteToggleSolo), FIsActionChecked::CreateSP(this, &FSoundClassEditor::IsSoloToggled))
225 Вызывает ToolkitCommands->MapAction( Commands.ToggleMute, FExecuteAction::CreateSP(this, &FSoundClassEditor::ToggleMute), FCanExecuteAction::CreateSP(this, &FSoundClassEditor::CanExcuteToggleMute), FIsActionChecked::CreateSP(this, &FSoundClassEditor::IsMuteToggled))
231 Вызывает ToolkitCommands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &FSoundClassEditor::FindInContentBrowser_Execute), FCanExecuteAction::CreateSP(this, &FSoundClassEditor::CanFindInContentBrowser))
235 Вызывает ToolkitCommands->MapAction(FSoundClassEditorCommands::Get().ViewReferences, FExecuteAction::CreateSP(this, &FSoundClassEditor::OnLaunchReferenceViewer))
238 Вызывает ToolkitCommands->MapAction(FSoundClassEditorCommands::Get().FindInSoundClassGraph, FExecuteAction::CreateSP(this, &FSoundClassEditor::ShowFindInSoundClassGraph))
```

<a id="sym-1004285"></a>

## FSoundClassEditor::FSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 242 · function

```
FSoundClassEditor::FSoundClassEditor()
```

AST · строки 242–248

```
243 Инициализирует — : SoundClass(nullptr) #if ENABLE_AUDIO_DEBUG , Debugger(nullptr)
247 Пустое тело функции.
```

<a id="sym-1004286"></a>

## FSoundClassEditor::~FSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 250 · function

```
FSoundClassEditor::~FSoundClassEditor()
```

AST · строки 250–254

```
252 Вызывает GEditor->UnregisterForUndo( this )
253 Вызывает DetailsView.Reset()
```

<a id="sym-1004287"></a>

## FSoundClassEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 256 · function

```
void FSoundClassEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SoundClass. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает Collector.AddReferencedObject(SoundClass)
```

<a id="sym-1004288"></a>

## FSoundClassEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 261 · function

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

AST · строки 261–272

```
263 Вызывает check(Args.GetTabId() == GraphCanvasTabId)
265 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("GraphCanvasTitle", "Graph")) [ GraphEditor.ToSharedRef() ];
271 Возвращает SpawnedTab
```

<a id="sym-1004289"></a>

## FSoundClassEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 274 · function

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 274–285

```
276 Вызывает check(Args.GetTabId() == PropertiesTabId)
278 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SoundClassPropertiesTitle", "Details")) [ DetailsView.ToSharedRef() ];
284 Возвращает SpawnedTab
```

<a id="sym-1004290"></a>

## FSoundClassEditor::SpawnTab_Find

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 287 · function

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

AST · строки 287–298

```
289 Вызывает check(Args.GetTabId() == FindInSoundClassGraphTabId)
291 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SoundClassFindTitle", "Find Results")) [ FindWidget.ToSharedRef() ];
297 Возвращает SpawnedTab
```

<a id="sym-1004291"></a>

## FSoundClassEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 300 · function

```
FName FSoundClassEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SoundClassEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает FName("SoundClassEditor")
```

<a id="sym-1004292"></a>

## FSoundClassEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 305 · function

```
FText FSoundClassEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Sound Class Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает LOCTEXT("AppLabel", "Sound Class Editor")
```

<a id="sym-1004293"></a>

## FSoundClassEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 310 · function

```
FString FSoundClassEditor::GetWorldCentricTabPrefix() const
```

AST · строки 310–313

```
312 Возвращает LOCTEXT( "WorldCentricTabPrefix", "Sound Class " ).ToString()
```

<a id="sym-1004294"></a>

## FSoundClassEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 315 · function

```
FLinearColor FSoundClassEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.3f, 0.2f, 0.5f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает FLinearColor( 0.3f, 0.2f, 0.5f, 0.5f )
```

<a id="sym-1004295"></a>

## FSoundClassEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 320 · function

```
void FSoundClassEditor::CreateInternalWidgets()
```

AST · строки 320–329

```
322 Записывает в GraphEditor значение CreateGraphEditorWidget()
324 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
325 Объявляет — FDetailsViewArgs DetailsViewArgs;
326 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
327 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
328 Вызывает DetailsView->SetObject( SoundClass )
```

<a id="sym-1004296"></a>

## FSoundClassEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 331 · function

```
TSharedRef<SGraphEditor> FSoundClassEditor::CreateGraphEditorWidget()
```

AST · строки 331–371

```
333 Если ( !GraphEditorCommands.IsValid() )
335   Записывает в GraphEditorCommands значение MakeShareable( new FUICommandList )
338   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP( this, &FSoundClassEditor::SelectAllNodes ), FCanExecuteAction::CreateSP( this, &FSoundClassEditor::CanSelectAllNodes ) )
343   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FSoundClassEditor::RemoveSelectedNodes ), FCanExecuteAction::CreateSP( this, &FSoundClassEditor::CanRemoveNodes ) )
349   Вызывает GraphEditorCommands->MapAction(FGlobalEditorCommonCommands::Get().FindInContentBrowser, FExecuteAction::CreateSP(this, &FSoundClassEditor::FindInContentBrowser_Execute), FCanExecuteAction::CreateSP(this, &FSoundClassEditor::CanFindInContentBrowser))
353   Вызывает GraphEditorCommands->MapAction(FSoundClassEditorCommands::Get().ViewReferences, FExecuteAction::CreateSP(this, &FSoundClassEditor::OnLaunchReferenceViewer))
357 Объявляет — FGraphAppearanceInfo AppearanceInfo;
358 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_SoundClass", "SOUND CLASS")
360 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
361 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FSoundClassEditor::OnSelectedNodesChanged)
362 Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FSoundClassEditor::OnCreateGraphActionMenu)
364 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(AppearanceInfo) .GraphToEdit(SoundClass->SoundClassGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false)
```

<a id="sym-1004297"></a>

## FSoundClassEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 373 · function

```
void FSoundClassEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 373–390

```
375 Объявляет — TArray<UObject*> Selection;
377 Если (NewSelection.Num())
379   Цикл — for(TSet<class UObject*>::TConstIterator SetIt(NewSelection);SetIt;++SetIt)
381     Объявляет — USoundClassGraphNode* GraphNode = CastChecked<USoundClassGraphNode>(*SetIt);
382     Вызывает Selection.Add(GraphNode->SoundClass)
384   Вызывает DetailsView->SetObjects(Selection)
386 Иначе
388   Вызывает DetailsView->SetObject(SoundClass)
```

<a id="sym-1004298"></a>

## FSoundClassEditor::OnCreateGraphActionMenu

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 392 · function

```
FActionMenuContent FSoundClassEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 392–403

```
394 Объявляет — TSharedRef<SSoundClassActionMenu> ActionMenu = SNew(SSoundClassActionMenu) .GraphObj(InGraph) .NewNodePosition(FDeprecateSlateVector2D(InNodePosition)) .DraggedFromPins(InDraggedPins) .AutoExpandActionMenu(bAutoExpand) .OnClosedCallback(InOnMenuClosed);
402 Возвращает FActionMenuContent( ActionMenu, ActionMenu )
```

<a id="sym-1004299"></a>

## FSoundClassEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 405 · function

```
void FSoundClassEditor::SelectAllNodes()
```

Передаёт управление GraphEditor->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает GraphEditor->SelectAllNodes()
```

<a id="sym-1004300"></a>

## FSoundClassEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 410 · function

```
bool FSoundClassEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 410–413

```
412 Возвращает true
```

<a id="sym-1004301"></a>

## FSoundClassEditor::RemoveSelectedNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 415 · function

```
void FSoundClassEditor::RemoveSelectedNodes()
```

AST · строки 415–422

```
417 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SoundClassEditorRemoveSelectedNode", "Sound Class Editor: Remove Selected SoundClasses from editor") );
419 Вызывает CastChecked<USoundClassGraph>(SoundClass->SoundClassGraph)->RecursivelyRemoveNodes(GraphEditor->GetSelectedNodes())
421 Вызывает GraphEditor->ClearSelectionSet()
```

<a id="sym-1004302"></a>

## FSoundClassEditor::CanRemoveNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 424 · function

```
bool FSoundClassEditor::CanRemoveNodes() const
```

AST · строки 424–439

```
426 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GraphEditor->GetSelectedNodes();
428 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
430   Объявляет — USoundClassGraphNode* Node = Cast<USoundClassGraphNode>(*NodeIt);
432   Если (Node && Node->CanUserDeleteNode())
434     Возвращает true
438 Возвращает false
```

<a id="sym-1004303"></a>

## FSoundClassEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 441 · function

```
void FSoundClassEditor::UndoGraphAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 441–444

```
443 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1004304"></a>

## FSoundClassEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 446 · function

```
void FSoundClassEditor::RedoGraphAction()
```

AST · строки 446–452

```
449 Вызывает GraphEditor->ClearSelectionSet()
451 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1004305"></a>

## FSoundClassEditor::ToggleSolo

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 454 · function

```
void FSoundClassEditor::ToggleSolo()
```

AST · строки 454–462

```
456 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
457   Если (Debugger)
459     Вызывает Debugger->ToggleSoloSoundClass(SoundClass->GetFName())
```

<a id="sym-1004306"></a>

## FSoundClassEditor::CanExcuteToggleSolo

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 464 · function

```
bool FSoundClassEditor::CanExcuteToggleSolo() const
```

AST · строки 464–478

```
466 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
468   Если (Debugger)
470     Объявляет — bool bIsInPIE = (GEditor != nullptr && GEditor->PlayWorld != nullptr) || GIsPlayInEditorWorld;
471     Если (bIsInPIE)
473       Возвращает !Debugger->IsMuteSoundClass(SoundClass->GetFName())
477 Возвращает false
```

<a id="sym-1004307"></a>

## FSoundClassEditor::IsSoloToggled

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 480 · function

```
bool FSoundClassEditor::IsSoloToggled() const
```

AST · строки 480–489

```
482 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
483   Если (Debugger)
485     Возвращает Debugger->IsSoloSoundClass(SoundClass->GetFName())
488 Возвращает false
```

<a id="sym-1004308"></a>

## FSoundClassEditor::ToggleMute

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 491 · function

```
void FSoundClassEditor::ToggleMute()
```

AST · строки 491–499

```
493 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
494   Если (Debugger)
496     Вызывает Debugger->ToggleMuteSoundClass(SoundClass->GetFName())
```

<a id="sym-1004309"></a>

## FSoundClassEditor::CanExcuteToggleMute

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 501 · function

```
bool FSoundClassEditor::CanExcuteToggleMute() const
```

AST · строки 501–515

```
503 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
505   Если (Debugger)
507     Объявляет — bool bIsInPIE = (GEditor != nullptr && GEditor->PlayWorld != nullptr) || GIsPlayInEditorWorld;
508     Если (bIsInPIE)
510       Возвращает !Debugger->IsSoloSoundClass(SoundClass->GetFName())
514 Возвращает false
```

<a id="sym-1004310"></a>

## FSoundClassEditor::IsMuteToggled

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 517 · function

```
bool FSoundClassEditor::IsMuteToggled() const
```

AST · строки 517–526

```
519 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
520   Если (Debugger)
522     Возвращает Debugger->IsMuteSoundClass(SoundClass->GetFName())
525 Возвращает false
```

<a id="sym-1004311"></a>

## FSoundClassEditor::FindInContentBrowser_Execute

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 528 · function

```
void FSoundClassEditor::FindInContentBrowser_Execute()
```

AST · строки 528–551

```
530 Если (GraphEditor)
532   Объявляет — const FGraphPanelSelectionSet& CurrentSelection = GraphEditor->GetSelectedNodes();
533   Если (CurrentSelection.Num() > 0)
535     Объявляет — TArray<FAssetData> AssetDatas;
536     Вызывает AssetDatas.Reserve(CurrentSelection.Num())
537     Перебор — for (UObject* Node : CurrentSelection)
539       Объявляет — USoundClassGraphNode* GraphNode = CastChecked<USoundClassGraphNode>(Node);
540       Вызывает AssetDatas.Emplace(GraphNode->SoundClass)
543     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
544     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(AssetDatas)
545     Завершает вызов без значения
550 Вызывает FAssetEditorToolkit::FindInContentBrowser_Execute()
```

<a id="sym-1004312"></a>

## FSoundClassEditor::OnLaunchReferenceViewer

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 553 · function

```
void FSoundClassEditor::OnLaunchReferenceViewer() const
```

AST · строки 553–575

```
555 Объявляет — TArray<FAssetIdentifier> Assets;
557 Объявляет — const FGraphPanelSelectionSet& CurrentSelection = GraphEditor->GetSelectedNodes();
558 Если (CurrentSelection.Num() > 0)
560   Вызывает Assets.Reserve(CurrentSelection.Num())
561   Перебор — for (UObject* Node : CurrentSelection)
563     Объявляет — USoundClassGraphNode* GraphNode = CastChecked<USoundClassGraphNode>(Node);
564     Объявляет — const FName AssetName(GraphNode->SoundClass->GetPackage()->GetFName());
565     Вызывает Assets.Add(FAssetIdentifier(AssetName))
569 Иначе
571   Вызывает Assets.Add(FAssetIdentifier(SoundClass->GetPackage()->GetFName()))
574 Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(Assets, FReferenceViewerParams())
```

<a id="sym-1004313"></a>

## FSoundClassEditor::ShowFindInSoundClassGraph

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 577 · function

```
void FSoundClassEditor::ShowFindInSoundClassGraph()
```

AST · строки 577–584

```
579 Вызывает TabManager->TryInvokeTab(FindInSoundClassGraphTabId)
580 Если (SFindInSoundClassGraph* Widget = FindWidget.Get())
582   Вызывает Widget->FocusForUse()
```

<a id="sym-1004314"></a>

## FSoundClassEditor::OnSearchResultActivated

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 586 · function

```
void FSoundClassEditor::OnSearchResultActivated(USoundClassGraphNode * Node)
```

AST · строки 586–597

```
588 Вызывает GraphEditor->ClearSelectionSet()
590 Объявляет — constexpr bool bSelect = true;
591 Вызывает GraphEditor->SetNodeSelection(Node, bSelect)
593 Объявляет — constexpr bool bOnlySelection = true;
594 Вызывает GraphEditor->ZoomToFit(bOnlySelection)
596 Вызывает DetailsView->SetObject(Node->SoundClass)
```

<a id="sym-1004315"></a>

## FSoundClassEditor::CreateSoundClass

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 599 · function

```
void FSoundClassEditor::CreateSoundClass(UEdGraphPin * FromPin,const FVector2D & Location,const FString & Name)
```

AST · строки 599–625

```
602 Если (!Name.IsEmpty() && Name != SoundClass->GetName())
605   Объявляет — FString PackagePath = SoundClass->GetPathName();
606   Объявляет — FString AssetName = FString::Printf(TEXT("/%s.%s"), *SoundClass->GetName(), *SoundClass->GetName());
607   Вызывает PackagePath.RemoveFromEnd(AssetName)
610   Объявляет — USoundClassFactory* SoundClassFactory = NewObject<USoundClassFactory>();
613   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
614   Объявляет — USoundClass* NewSoundClass = Cast<USoundClass>(AssetToolsModule.Get().CreateAsset(Name, PackagePath, USoundClass::StaticClass(), SoundClassFactory, FName("SoundClassEditorNewAsset")));
617   Если (NewSoundClass)
619     Вызывает CastChecked<USoundClassGraph>(SoundClass->SoundClassGraph)->AddNewSoundClass(FromPin, NewSoundClass, Location.X, Location.Y)
621     Вызывает NewSoundClass->PostEditChange()
622     Вызывает NewSoundClass->MarkPackageDirty()
```

<a id="sym-1004316"></a>

## FSoundClassEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundClassEditor.cpp, строка 627 · function

```
void FSoundClassEditor::PostUndo(bool bSuccess)
```

AST · строки 627–633

```
629 Вызывает GraphEditor->ClearSelectionSet()
630 Вызывает GraphEditor->NotifyGraphChanged()
632 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1004317"></a>

## FSoundClassEditor::SLATE_BEGIN_ARGS

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 31 · function

```
FSoundClassEditor::SLATE_BEGIN_ARGS(FSoundClassEditor)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1004318"></a>

## FSoundClassEditor::SLATE_END_ARGS

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 35 · prototype

```
FSoundClassEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1004319"></a>

## FSoundClassEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 38 · prototype

```
void FSoundClassEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004282)

<a id="sym-1004320"></a>

## FSoundClassEditor::InitSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 47 · prototype

```
void FSoundClassEditor::InitSoundClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004283)

Комментарий исходника

```
Edits the specified sound class object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The sound class to edit
```

<a id="sym-1004321"></a>

## FSoundClassEditor::FSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 49 · prototype

```
FSoundClassEditor::FSoundClassEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004285)

<a id="sym-1004322"></a>

## FSoundClassEditor::~FSoundClassEditor

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 50 · prototype

```
FSoundClassEditor::~FSoundClassEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004286)

<a id="sym-1004323"></a>

## FSoundClassEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 53 · prototype

```
void FSoundClassEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004287)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1004324"></a>

## FSoundClassEditor::GetReferencerName

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 54 · function

```
FString FSoundClassEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSoundClassEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает TEXT("FSoundClassEditor")
```

<a id="sym-1004325"></a>

## FSoundClassEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 60 · prototype

```
FName FSoundClassEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004291)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1004326"></a>

## FSoundClassEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 61 · prototype

```
FText FSoundClassEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004292)

<a id="sym-1004327"></a>

## FSoundClassEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 62 · prototype

```
FString FSoundClassEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004293)

<a id="sym-1004328"></a>

## FSoundClassEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 65 · prototype

```
FLinearColor FSoundClassEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004294)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-1004329"></a>

## FSoundClassEditor::CreateSoundClass

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 68 · prototype

```
void FSoundClassEditor::CreateSoundClass(class UEdGraphPin * FromPin,const FVector2D & Location,const FString & Name)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004315)

Комментарий исходника

```
ISoundClassEditor interface
```

<a id="sym-1004330"></a>

## FSoundClassEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 71 · prototype

```
void FSoundClassEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004316)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1004331"></a>

## FSoundClassEditor::PostRedo

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 72 · function

```
void FSoundClassEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает PostUndo(bSuccess)
```

<a id="sym-1004332"></a>

## FSoundClassEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 75 · prototype

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004288)

<a id="sym-1004333"></a>

## FSoundClassEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 76 · prototype

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004289)

<a id="sym-1004334"></a>

## FSoundClassEditor::SpawnTab_Find

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 77 · prototype

```
TSharedRef<SDockTab> FSoundClassEditor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004290)

<a id="sym-1004335"></a>

## FSoundClassEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 81 · prototype

```
void FSoundClassEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004295)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1004336"></a>

## FSoundClassEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 84 · prototype

```
TSharedRef<SGraphEditor> FSoundClassEditor::CreateGraphEditorWidget()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004296)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-1004337"></a>

## FSoundClassEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 87 · prototype

```
void FSoundClassEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004297)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1004338"></a>

## FSoundClassEditor::OnCreateGraphActionMenu

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 90 · prototype

```
FActionMenuContent FSoundClassEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004298)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-1004339"></a>

## FSoundClassEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 93 · prototype

```
void FSoundClassEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004299)

Комментарий исходника

```
Select every node in the graph
```

<a id="sym-1004340"></a>

## FSoundClassEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 95 · prototype

```
bool FSoundClassEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004300)

Комментарий исходника

```
Whether we can select every node
```

<a id="sym-1004341"></a>

## FSoundClassEditor::RemoveSelectedNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 98 · prototype

```
void FSoundClassEditor::RemoveSelectedNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004301)

Комментарий исходника

```
Remove the currently selected nodes from editor view
```

<a id="sym-1004342"></a>

## FSoundClassEditor::CanRemoveNodes

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 100 · prototype

```
bool FSoundClassEditor::CanRemoveNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004302)

Комментарий исходника

```
Whether we are able to remove the currently selected nodes
```

<a id="sym-1004343"></a>

## FSoundClassEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 103 · prototype

```
void FSoundClassEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004303)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-1004344"></a>

## FSoundClassEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 105 · prototype

```
void FSoundClassEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004304)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-1004345"></a>

## FSoundClassEditor::ToggleSolo

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 108 · prototype

```
void FSoundClassEditor::ToggleSolo()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004305)

Комментарий исходника

```
Toggle solo (Soloing means we just hear this)
```

<a id="sym-1004346"></a>

## FSoundClassEditor::CanExcuteToggleSolo

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 109 · prototype

```
bool FSoundClassEditor::CanExcuteToggleSolo() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004306)

<a id="sym-1004347"></a>

## FSoundClassEditor::IsSoloToggled

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 110 · prototype

```
bool FSoundClassEditor::IsSoloToggled() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004307)

<a id="sym-1004348"></a>

## FSoundClassEditor::ToggleMute

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 113 · prototype

```
void FSoundClassEditor::ToggleMute()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004308)

Комментарий исходника

```
Toggle mute (Muting means this will be explicitly silenced)
```

<a id="sym-1004349"></a>

## FSoundClassEditor::CanExcuteToggleMute

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 114 · prototype

```
bool FSoundClassEditor::CanExcuteToggleMute() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004309)

<a id="sym-1004350"></a>

## FSoundClassEditor::IsMuteToggled

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 115 · prototype

```
bool FSoundClassEditor::IsMuteToggled() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004310)

<a id="sym-1004351"></a>

## FSoundClassEditor::FindInContentBrowser_Execute

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 117 · prototype

```
void FSoundClassEditor::FindInContentBrowser_Execute()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004311)

<a id="sym-1004352"></a>

## FSoundClassEditor::OnLaunchReferenceViewer

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 118 · prototype

```
void FSoundClassEditor::OnLaunchReferenceViewer() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004312)

<a id="sym-1004353"></a>

## FSoundClassEditor::ShowFindInSoundClassGraph

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 121 · prototype

```
void FSoundClassEditor::ShowFindInSoundClassGraph()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004313)

Комментарий исходника

```
Show and focus the Find in Sound Class Graph tab.
```

<a id="sym-1004354"></a>

## FSoundClassEditor::BindCommands

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 150 · prototype

```
void FSoundClassEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004284)

Комментарий исходника

```
Bind to commands.
```

<a id="sym-1004355"></a>

## FSoundClassEditor::ExtendToolbar

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 153 · prototype

```
void FSoundClassEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004279)

Комментарий исходника

```
Helper function to grow the toolbar and add custom buttons
```

<a id="sym-1004356"></a>

## FSoundClassEditor::OnSearchResultActivated

Source/Editor/AudioEditor/Private/SoundClassEditor.h, строка 156 · prototype

```
void FSoundClassEditor::OnSearchResultActivated(USoundClassGraphNode * Node)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004314)

Комментарий исходника

```
Select & zoom to result
```

<a id="sym-1004357"></a>

## FSoundClassEditorCommands::RegisterCommands

Source/Editor/AudioEditor/Private/SoundClassEditorCommands.cpp, строка 11 · function

```
void FSoundClassEditorCommands::RegisterCommands()
```

AST · строки 11–17

```
13 Вызывает UI_COMMAND(ToggleSolo, "Solo", "Toggles Soloing this sound class", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::S))
14 Вызывает UI_COMMAND(ToggleMute, "Mute", "Toggles Muting this sound class", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::M))
15 Вызывает UI_COMMAND(ViewReferences, "Reference Viewer...", "Launches the reference viewer showing the selected asset references", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Alt, EKeys::R))
16 Вызывает UI_COMMAND(FindInSoundClassGraph, "Find in Sound Class Graph", "Find a Sound Class within this graph.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
```

<a id="sym-1004358"></a>

## FSoundClassEditorUtilities::CreateSoundClass

Source/Editor/AudioEditor/Private/SoundClassEditorUtilities.cpp, строка 16 · function

```
void FSoundClassEditorUtilities::CreateSoundClass(const class UEdGraph * Graph,class UEdGraphPin * FromPin,const FVector2D & Location,FString Name)
```

AST · строки 16–33

```
18 Вызывает check(Graph)
21 Объявляет — USoundClass* SoundClass = CastChecked<USoundClass>(Graph->GetOuter());
23 Если (SoundClass != NULL)
25   Объявляет — TSharedPtr<ISoundClassEditor> SoundClassEditor;
26   Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(SoundClass);
27   Если (FoundAssetEditor.IsValid())
29     Записывает в SoundClassEditor значение StaticCastSharedPtr<ISoundClassEditor>(FoundAssetEditor)
30     Вызывает SoundClassEditor->CreateSoundClass(FromPin, Location, Name)
```

<a id="sym-1004359"></a>

## FSoundClassAudioEditor::RefreshGraphLinks

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 25 · function

```
void FSoundClassAudioEditor::RefreshGraphLinks(UEdGraph * SoundClassGraph)
```

AST · строки 25–28

```
27 Вызывает CastChecked<USoundClassGraph>(SoundClassGraph)->RefreshGraphLinks()
```

<a id="sym-1004360"></a>

## USoundClassGraph::USoundClassGraph

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 31 · function

```
USoundClassGraph::USoundClassGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–39

```
32 Инициализирует — : Super(ObjectInitializer) , RootSoundClass(NULL)
35 Если (!USoundClass::GetSoundClassAudioEditor().IsValid())
37   Вызывает USoundClass::SetSoundClassAudioEditor(TSharedPtr<ISoundClassAudioEditor>(new FSoundClassAudioEditor()))
```

<a id="sym-1004361"></a>

## USoundClassGraph::SetRootSoundClass

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 41 · function

```
void USoundClassGraph::SetRootSoundClass(USoundClass * InSoundClass)
```

Выполняет присваивание RootSoundClass из InSoundClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в RootSoundClass значение InSoundClass
```

<a id="sym-1004362"></a>

## USoundClassGraph::GetRootSoundClass

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 46 · function

```
USoundClass * USoundClassGraph::GetRootSoundClass() const
```

AST · строки 46–49

```
48 Возвращает RootSoundClass
```

<a id="sym-1004363"></a>

## USoundClassGraph::RebuildGraph

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 51 · function

```
void USoundClassGraph::RebuildGraph()
```

AST · строки 51–69

```
53 Вызывает check(RootSoundClass)
56 Объявляет — UPackage* Package = GetOutermost();
57 Объявляет — const bool bIsDirty = Package->IsDirty();
59 Вызывает Modify()
61 Вызывает RemoveAllNodes()
63 Вызывает ConstructNodes(RootSoundClass, 0, 0)
65 Вызывает NotifyGraphChanged()
68 Вызывает Package->SetDirtyFlag(bIsDirty)
```

<a id="sym-1004364"></a>

## USoundClassGraph::AddDroppedSoundClasses

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 71 · function

```
void USoundClassGraph::AddDroppedSoundClasses(const TArray<USoundClass * > & SoundClasses,int32 NodePosX,int32 NodePosY)
```

AST · строки 71–81

```
73 Вызывает Modify()
75 Цикл — for (int32 ClassIndex = 0; ClassIndex < SoundClasses.Num(); ClassIndex++)
77   Обновляет NodePosY операцией += с ConstructNodes(SoundClasses[ClassIndex], NodePosX, NodePosY)
80 Вызывает NotifyGraphChanged()
```

<a id="sym-1004365"></a>

## USoundClassGraph::AddNewSoundClass

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 83 · function

```
void USoundClassGraph::AddNewSoundClass(UEdGraphPin * FromPin,class USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 83–91

```
85 Вызывает Modify()
87 Объявляет — USoundClassGraphNode* GraphNode = CreateNode(SoundClass, NodePosX, NodePosY, bSelectNewNode);
88 Вызывает GraphNode->AutowireNewNode(FromPin)
90 Вызывает NotifyGraphChanged()
```

<a id="sym-1004366"></a>

## USoundClassGraph::IsClassDisplayed

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 93 · function

```
bool USoundClassGraph::IsClassDisplayed(USoundClass * SoundClass) const
```

AST · строки 93–96

```
95 Возвращает FindExistingNode(SoundClass) != NULL
```

<a id="sym-1004367"></a>

## USoundClassGraph::LinkSoundClasses

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 98 · function

```
void USoundClassGraph::LinkSoundClasses()
```

AST · строки 98–137

```
100 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
102   Объявляет — USoundClassGraphNode* Node = CastChecked<USoundClassGraphNode>(Nodes[NodeIndex]);
104   Если (!Node->CheckRepresentsSoundClass())
106     Вызывает Node->SoundClass->Modify()
109     Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->SoundClass->ChildClasses.Num(); ChildIndex++)
111       Объявляет — USoundClass* ChildClass = Node->SoundClass->ChildClasses[ChildIndex];
113       Если (ChildClass)
115         Вызывает ChildClass->Modify()
116         Записывает в ChildClass->ParentClass значение NULL
120     Вызывает Node->SoundClass->ChildClasses.Empty()
122     Объявляет — UEdGraphPin* ChildPin = Node->GetChildPin();
124     Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildPin->LinkedTo.Num(); ChildIndex++)
126       Объявляет — USoundClassGraphNode* ChildNode = CastChecked<USoundClassGraphNode>(ChildPin->LinkedTo[ChildIndex]->GetOwningNode());
127       Вызывает Node->SoundClass->ChildClasses.Add(ChildNode->SoundClass)
128       Вызывает ChildNode->SoundClass->SetParentClass(Node->SoundClass)
131     Вызывает Node->SoundClass->PostEditChange()
132     Вызывает Node->SoundClass->MarkPackageDirty()
136 Вызывает RootSoundClass->RefreshAllGraphs(true)
```

<a id="sym-1004368"></a>

## USoundClassGraph::RefreshGraphLinks

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 139 · function

```
void USoundClassGraph::RefreshGraphLinks()
```

AST · строки 139–182

```
141 Вызывает Modify()
143 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
145   Объявляет — USoundClassGraphNode* Node = CastChecked<USoundClassGraphNode>(Nodes[NodeIndex]);
147   Если (!Node->CheckRepresentsSoundClass())
149     Объявляет — UEdGraphPin* ChildPin = Node->GetChildPin();
151     Вызывает Node->Modify()
153     Вызывает ChildPin->BreakAllPinLinks()
155     Если (Node->SoundClass)
157       Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->SoundClass->ChildClasses.Num(); ChildIndex++)
159         Объявляет — USoundClass* ChildClass = Node->SoundClass->ChildClasses[ChildIndex];
161         Если (ChildClass)
163           Объявляет — USoundClassGraphNode* ChildNode = FindExistingNode(ChildClass);
165           Если (!ChildNode)
168             Вызывает ConstructNodes(ChildClass, Node->NodePosX + 400, Node->NodePosY)
169             Записывает в ChildNode значение FindExistingNode(ChildClass)
172           Вызывает ChildPin->MakeLinkTo(ChildNode->GetParentPin())
177     Вызывает Node->PostEditChange()
181 Вызывает NotifyGraphChanged()
```

<a id="sym-1004369"></a>

## USoundClassGraph::RecursivelyRemoveNodes

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 184 · function

```
void USoundClassGraph::RecursivelyRemoveNodes(const TSet<class UObject * > NodesToRemove)
```

AST · строки 184–199

```
186 Вызывает Modify()
188 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(NodesToRemove); NodeIt; ++NodeIt)
190   Объявляет — USoundClassGraphNode* Node = Cast<USoundClassGraphNode>(*NodeIt);
192   Если (Node && Node->CanUserDeleteNode())
194     Вызывает RecursivelyRemoveNode(Node)
198 Вызывает LinkSoundClasses()
```

<a id="sym-1004370"></a>

## USoundClassGraph::ConstructNodes

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 201 · function

```
int32 USoundClassGraph::ConstructNodes(class USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 201–212

```
203 Вызывает check(SoundClass)
205 Объявляет — TMap<USoundClass*, int32> ChildCounts;
207 Вызывает RecursivelyGatherChildCounts(SoundClass, ChildCounts)
209 Объявляет — USoundClassGraphNode* GraphNode = CreateNode(SoundClass, NodePosX, NodePosY, bSelectNewNode);
211 Возвращает RecursivelyConstructChildNodes(GraphNode, ChildCounts)
```

<a id="sym-1004371"></a>

## USoundClassGraph::RecursivelyGatherChildCounts

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 214 · function

```
int32 USoundClassGraph::RecursivelyGatherChildCounts(USoundClass * ParentClass,TMap<USoundClass *,int32> & OutChildCounts)
```

AST · строки 214–233

```
216 Объявляет — int32 ChildSize = 0;
218 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentClass->ChildClasses.Num(); ChildIndex++)
220   Если (ParentClass->ChildClasses[ChildIndex])
222     Обновляет ChildSize операцией += с RecursivelyGatherChildCounts(ParentClass->ChildClasses[ChildIndex], OutChildCounts)
226 Если (ChildSize == 0)
228   Записывает в ChildSize значение 1
231 Вызывает OutChildCounts.Add(ParentClass, ChildSize)
232 Возвращает ChildSize
```

<a id="sym-1004372"></a>

## USoundClassGraph::RecursivelyConstructChildNodes

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 235 · function

```
int32 USoundClassGraph::RecursivelyConstructChildNodes(USoundClassGraphNode * ParentNode,const TMap<USoundClass *,int32> & InChildCounts,bool bSelectNewNode)
```

AST · строки 235–259

```
237 Объявляет — const int32 HorizontalSpacing = 400;
238 Объявляет — const int32 VerticalSpacing = 100;
240 Объявляет — USoundClass* ParentClass = ParentNode->SoundClass;
241 Объявляет — int32 TotalChildSizeY = InChildCounts.FindChecked(ParentClass) * VerticalSpacing;
242 Объявляет — int32 NodeStartY = ParentNode->NodePosY - (TotalChildSizeY * 0.5f) + (VerticalSpacing * 0.5f);
243 Объявляет — int32 NodePosX = ParentNode->NodePosX + HorizontalSpacing;
245 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentClass->ChildClasses.Num(); ChildIndex++)
247   Если (ParentClass->ChildClasses[ChildIndex])
249     Объявляет — const int32 ChildCount = InChildCounts.FindChecked(ParentClass->ChildClasses[ChildIndex]);
250     Объявляет — int32 NodePosY = NodeStartY + (ChildCount * VerticalSpacing * 0.5f) - (VerticalSpacing * 0.5f);
251     Объявляет — USoundClassGraphNode* ChildNode = CreateNode(ParentClass->ChildClasses[ChildIndex], NodePosX, NodePosY, bSelectNewNode);
252     Вызывает ParentNode->GetChildPin()->MakeLinkTo(ChildNode->GetParentPin())
253     Вызывает RecursivelyConstructChildNodes(ChildNode, InChildCounts)
254     Обновляет NodeStartY операцией += с ChildCount * VerticalSpacing
258 Возвращает TotalChildSizeY
```

<a id="sym-1004373"></a>

## USoundClassGraph::RecursivelyRemoveNode

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 261 · function

```
void USoundClassGraph::RecursivelyRemoveNode(class USoundClassGraphNode * ParentNode)
```

AST · строки 261–273

```
263 Объявляет — UEdGraphPin* ChildPin = ParentNode->GetChildPin();
265 Цикл — for (int32 ChildIndex = ChildPin->LinkedTo.Num() - 1; ChildIndex >= 0; ChildIndex--)
267   Объявляет — USoundClassGraphNode* ChildNode = CastChecked<USoundClassGraphNode>(ChildPin->LinkedTo[ChildIndex]->GetOwningNode());
268   Вызывает RecursivelyRemoveNode(ChildNode)
271 Вызывает ParentNode->Modify()
272 Вызывает RemoveNode(ParentNode)
```

<a id="sym-1004374"></a>

## USoundClassGraph::RemoveAllNodes

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 275 · function

```
void USoundClassGraph::RemoveAllNodes()
```

AST · строки 275–283

```
277 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
278 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
280   Вызывает NodesToRemove[NodeIndex]->Modify()
281   Вызывает RemoveNode(NodesToRemove[NodeIndex])
```

<a id="sym-1004375"></a>

## USoundClassGraph::CreateNode

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 285 · function

```
USoundClassGraphNode * USoundClassGraph::CreateNode(USoundClass * SoundClass,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 285–299

```
287 Объявляет — USoundClassGraphNode* GraphNode = FindExistingNode(SoundClass);
289 Если (!GraphNode)
291   Объявляет — FGraphNodeCreator<USoundClassGraphNode> NodeCreator(*this);
292   Записывает в GraphNode значение NodeCreator.CreateNode(bSelectNewNode)
293   Записывает в GraphNode->SoundClass значение SoundClass
294   Записывает в GraphNode->NodePosX значение NodePosX
295   Записывает в GraphNode->NodePosY значение NodePosY
296   Вызывает NodeCreator.Finalize()
298 Возвращает GraphNode
```

<a id="sym-1004376"></a>

## USoundClassGraph::FindExistingNode

Source/Editor/AudioEditor/Private/SoundClassGraph.cpp, строка 301 · function

```
USoundClassGraphNode * USoundClassGraph::FindExistingNode(USoundClass * SoundClass) const
```

AST · строки 301–316

```
303 Объявляет — USoundClassGraphNode* ExistingNode = NULL;
305 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
307   Объявляет — USoundClassGraphNode* Node = CastChecked<USoundClassGraphNode>(Nodes[NodeIndex]);
308   Если (Node->SoundClass == SoundClass)
310     Записывает в ExistingNode значение Node
311     Выходит из ближайшего цикла или switch — break;
315 Возвращает ExistingNode
```

<a id="sym-1004377"></a>

## USoundClassGraphNode::USoundClassGraphNode

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 25 · function

```
USoundClassGraphNode::USoundClassGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–30

```
26 Инициализирует — : Super(ObjectInitializer) , ChildPin(NULL) , ParentPin(NULL)
29 Пустое тело функции.
```

<a id="sym-1004378"></a>

## USoundClassGraphNode::CheckRepresentsSoundClass

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 32 · function

```
bool USoundClassGraphNode::CheckRepresentsSoundClass()
```

AST · строки 32–68

```
34 Если (!SoundClass)
36   Возвращает false
39 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildPin->LinkedTo.Num(); ChildIndex++)
41   Объявляет — USoundClassGraphNode* ChildNode = CastChecked<USoundClassGraphNode>(ChildPin->LinkedTo[ChildIndex]->GetOwningNode());
42   Если (!SoundClass->ChildClasses.Contains(ChildNode->SoundClass))
44     Возвращает false
48 Цикл — for (int32 ChildIndex = 0; ChildIndex < SoundClass->ChildClasses.Num(); ChildIndex++)
50   Объявляет — bool bFoundChild = false;
51   Цикл — for (int32 NodeChildIndex = 0; NodeChildIndex < ChildPin->LinkedTo.Num(); NodeChildIndex++)
53     Объявляет — USoundClassGraphNode* ChildNode = CastChecked<USoundClassGraphNode>(ChildPin->LinkedTo[NodeChildIndex]->GetOwningNode());
54     Если (ChildNode->SoundClass == SoundClass->ChildClasses[ChildIndex])
56       Записывает в bFoundChild значение true
57       Выходит из ближайшего цикла или switch — break;
61   Если (!bFoundChild)
63     Возвращает false
67 Возвращает true
```

<a id="sym-1004379"></a>

## USoundClassGraphNode::GetNodeTitleColor

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 70 · function

```
FLinearColor USoundClassGraphNode::GetNodeTitleColor() const
```

AST · строки 70–80

```
72 Если (SoundClass && SoundClass->PassiveSoundMixModifiers.Num() > 0)
74   Возвращает FLinearColor::Green
76 Иначе
78   Возвращает Super::GetNodeTitleColor()
```

<a id="sym-1004380"></a>

## USoundClassGraphNode::AllocateDefaultPins

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 82 · function

```
void USoundClassGraphNode::AllocateDefaultPins()
```

AST · строки 82–88

```
84 Вызывает check(Pins.Num() == 0)
86 Записывает в ChildPin значение CreatePin(EGPD_Output, TEXT("SoundClass"), *LOCTEXT("SoundClassChildren", "Children").ToString())
87 Записывает в ParentPin значение CreatePin(EGPD_Input, TEXT("SoundClass"), NAME_None)
```

<a id="sym-1004381"></a>

## USoundClassGraphNode::AutowireNewNode

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 90 · function

```
void USoundClassGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 90–105

```
92 Если (FromPin)
94   Объявляет — const USoundClassGraphSchema* Schema = CastChecked<USoundClassGraphSchema>(GetSchema());
96   Если (FromPin->Direction == EGPD_Input)
98     Вызывает Schema->TryCreateConnection(FromPin, ChildPin)
100   Иначе
102     Вызывает Schema->TryCreateConnection(FromPin, ParentPin)
```

<a id="sym-1004382"></a>

## USoundClassGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 107 · function

```
bool USoundClassGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 107–110

```
109 Возвращает Schema->IsA(USoundClassGraphSchema::StaticClass())
```

<a id="sym-1004383"></a>

## USoundClassGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 112 · function

```
FText USoundClassGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 112–122

```
114 Если (SoundClass)
116   Возвращает FText::FromString(SoundClass->GetName())
118 Иначе
120   Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1004384"></a>

## USoundClassGraphNode::CanUserDeleteNode

Source/Editor/AudioEditor/Private/SoundClassGraphNode.cpp, строка 124 · function

```
bool USoundClassGraphNode::CanUserDeleteNode() const
```

AST · строки 124–130

```
126 Объявляет — USoundClassGraph* SoundClassGraph = CastChecked<USoundClassGraph>(GetGraph());
129 Возвращает SoundClass != SoundClassGraph->GetRootSoundClass()
```

<a id="sym-1004385"></a>

## FSoundClassGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 30 · function

```
UEdGraphNode * FSoundClassGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 30–34

```
32 Вызывает FSoundClassEditorUtilities::CreateSoundClass(ParentGraph, FromPin, FDeprecateSlateVector2D(Location), NewSoundClassName)
33 Возвращает NULL
```

<a id="sym-1004386"></a>

## USoundClassGraphSchema::USoundClassGraphSchema

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 36 · function

```
USoundClassGraphSchema::USoundClassGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–39

```
37 Инициализирует — : Super(ObjectInitializer)
38 Пустое тело функции.
```

<a id="sym-1004387"></a>

## USoundClassGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 41 · function

```
bool USoundClassGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 41–47

```
43 Объявляет — USoundClassGraphNode* InputNode = CastChecked<USoundClassGraphNode>(InputPin->GetOwningNode());
44 Объявляет — USoundClassGraphNode* OutputNode = CastChecked<USoundClassGraphNode>(OutputPin->GetOwningNode());
46 Возвращает InputNode->SoundClass->RecurseCheckChild( OutputNode->SoundClass )
```

<a id="sym-1004388"></a>

## USoundClassGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 49 · function

```
void USoundClassGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 49–57

```
51 Объявляет — const FText Name = LOCTEXT("NewSoundClass", "New Sound Class");
52 Объявляет — const FText ToolTip = LOCTEXT("NewSoundClassTooltip", "Create a new sound class");
54 Объявляет — TSharedPtr<FSoundClassGraphSchemaAction_NewNode> NewAction(new FSoundClassGraphSchemaAction_NewNode(FText::GetEmpty(), Name, ToolTip, 0));
56 Вызывает ContextMenuBuilder.AddAction( NewAction )
```

<a id="sym-1004389"></a>

## USoundClassGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 59 · function

```
void USoundClassGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 59–70

```
61 Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundClassGraphSchemaNodeActions", LOCTEXT("ClassActionsMenuHeader", "SoundClass Actions"));
62 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
63 Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
65 Объявляет — FToolMenuSection& AssetSection = Menu->AddSection("AssetGraphSchemaNodeActions", LOCTEXT("AssetActionsMenuHeader", "Asset Actions"));
66 Вызывает AssetSection.AddMenuEntry(FGlobalEditorCommonCommands::Get().FindInContentBrowser)
67 Вызывает AssetSection.AddMenuEntry(FSoundClassEditorCommands::Get().ViewReferences)
```

<a id="sym-1004390"></a>

## USoundClassGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 72 · function

```
const FPinConnectionResponse USoundClassGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 72–110

```
75 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
77   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
81 Объявляет — const UEdGraphPin* InputPin = NULL;
82 Объявляет — const UEdGraphPin* OutputPin = NULL;
84 Если (!CategorizePinsByDirection(PinA, PinB, /*out*/ InputPin, /*out*/ OutputPin))
86   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatible", "Directions are not compatible"))
89 Если (ConnectionCausesLoop(InputPin, OutputPin))
91   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop"))
95 Если (InputPin->LinkedTo.Num() > 0)
97   Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
98   Если (InputPin == PinA)
100     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
102   Иначе
104     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
106   Возвращает FPinConnectionResponse(ReplyBreakOutputs, LOCTEXT("ConnectionReplace", "Replace existing connections"))
109 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, FText::GetEmpty())
```

<a id="sym-1004391"></a>

## USoundClassGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 112 · function

```
bool USoundClassGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 112–122

```
114 Объявляет — bool bModified = UEdGraphSchema::TryCreateConnection(PinA, PinB);
116 Если (bModified)
118   Вызывает CastChecked<USoundClassGraph>(PinA->GetOwningNode()->GetGraph())->LinkSoundClasses()
121 Возвращает bModified
```

<a id="sym-1004392"></a>

## USoundClassGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 124 · function

```
bool USoundClassGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 124–127

```
126 Возвращает true
```

<a id="sym-1004393"></a>

## USoundClassGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 129 · function

```
FLinearColor USoundClassGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 129–132

```
131 Возвращает FLinearColor::White
```

<a id="sym-1004394"></a>

## USoundClassGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 134 · function

```
void USoundClassGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 134–139

```
136 Вызывает Super::BreakNodeLinks(TargetNode)
138 Вызывает CastChecked<USoundClassGraph>(TargetNode.GetGraph())->LinkSoundClasses()
```

<a id="sym-1004395"></a>

## USoundClassGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 141 · function

```
void USoundClassGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 141–152

```
143 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakPinLinks", "Break Pin Links") );
145 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
148 Если (bSendsNodeNotifcation)
150   Вызывает CastChecked<USoundClassGraph>(TargetPin.GetOwningNode()->GetGraph())->LinkSoundClasses()
```

<a id="sym-1004396"></a>

## USoundClassGraphSchema::BreakSinglePinLink

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 154 · function

```
void USoundClassGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 154–160

```
156 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakSinglePinLink", "Break Pin Link") );
157 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
159 Вызывает CastChecked<USoundClassGraph>(SourcePin->GetOwningNode()->GetGraph())->LinkSoundClasses()
```

<a id="sym-1004397"></a>

## USoundClassGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 162 · function

```
void USoundClassGraphSchema::DroppedAssetsOnGraph(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 162–182

```
164 Объявляет — USoundClassGraph* SoundClassGraph = CastChecked<USoundClassGraph>(Graph);
166 Объявляет — TArray<USoundClass*> UndisplayedClasses;
167 Цикл — for (int32 AssetIdx = 0; AssetIdx < Assets.Num(); ++AssetIdx)
169   Объявляет — USoundClass* SoundClass = Cast<USoundClass>(Assets[AssetIdx].GetAsset());
170   Если (SoundClass && !SoundClassGraph->IsClassDisplayed(SoundClass))
172     Вызывает UndisplayedClasses.Add(SoundClass)
176 Если (UndisplayedClasses.Num() > 0)
178   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SoundClassEditorDropClasses", "Sound Class Editor: Drag and Drop Sound Class") );
180   Вызывает SoundClassGraph->AddDroppedSoundClasses(UndisplayedClasses, GraphPosition.X, GraphPosition.Y)
```

<a id="sym-1004398"></a>

## USoundClassGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Private/SoundClassGraphSchema.cpp, строка 184 · function

```
void USoundClassGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 184–207

```
186 Вызывает OutTooltipText.Reset()
187 Записывает в OutOkIcon значение false
189 Объявляет — const USoundClassGraph* SoundClassGraph = CastChecked<const USoundClassGraph>(HoverGraph);
190 Цикл — for (int32 AssetIdx = 0; AssetIdx < Assets.Num(); ++AssetIdx)
192   Объявляет — USoundClass* SoundClass = Cast<USoundClass>(Assets[AssetIdx].GetAsset());
193   Если (SoundClass)
195     Если (!SoundClassGraph->IsClassDisplayed(SoundClass))
197       Записывает в OutTooltipText значение FText::FormatOrdered(LOCTEXT("DropSoundClass", "Add {0} to Graph."), USoundClass::StaticClass()->GetDisplayNameText()).ToString()
198       Записывает в OutOkIcon значение true
199       Выходит из ближайшего цикла или switch — break;
201     Иначе
201       Если (OutTooltipText.IsEmpty())
203         Записывает в OutTooltipText значение FText::FormatOrdered(LOCTEXT("SoundClassInGraph", "{0} already in graph."), USoundClass::StaticClass()->GetDisplayNameText()).ToString()
```

<a id="sym-1004399"></a>

## USoundEffectSourcePresetClassTemplate::USoundEffectSourcePresetClassTemplate

Source/Editor/AudioEditor/Private/SoundClassTemplates.cpp, строка 10 · function

```
USoundEffectSourcePresetClassTemplate::USoundEffectSourcePresetClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : UClassTemplate(ObjectInitializer)
13 Вызывает SetGeneratedBaseClass(USoundEffectSourcePreset::StaticClass())
```

<a id="sym-1004400"></a>

## USoundEffectSubmixPresetClassTemplate::USoundEffectSubmixPresetClassTemplate

Source/Editor/AudioEditor/Private/SoundClassTemplates.cpp, строка 16 · function

```
USoundEffectSubmixPresetClassTemplate::USoundEffectSubmixPresetClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : UClassTemplate(ObjectInitializer)
19 Вызывает SetGeneratedBaseClass(USoundEffectSubmixPreset::StaticClass())
```

<a id="sym-1004401"></a>

## USynthComponentClassTemplate::USynthComponentClassTemplate

Source/Editor/AudioEditor/Private/SoundClassTemplates.cpp, строка 22 · function

```
USynthComponentClassTemplate::USynthComponentClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–26

```
23 Инициализирует — : UClassTemplate(ObjectInitializer)
25 Вызывает SetGeneratedBaseClass(USynthComponent::StaticClass())
```

<a id="sym-1004402"></a>

## USoundEffectSourcePresetClassTemplate::GetFilename

Source/Editor/AudioEditor/Private/SoundClassTemplates.h, строка 21 · function

```
FString USoundEffectSourcePresetClassTemplate::GetFilename() const
```

Возвращает результат TEXT с аргументами "SoundEffectSourceClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("SoundEffectSourceClass")
```

<a id="sym-1004403"></a>

## USoundEffectSubmixPresetClassTemplate::GetFilename

Source/Editor/AudioEditor/Private/SoundClassTemplates.h, строка 33 · function

```
FString USoundEffectSubmixPresetClassTemplate::GetFilename() const
```

Возвращает результат TEXT с аргументами "SoundEffectSubmixClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("SoundEffectSubmixClass")
```

<a id="sym-1004404"></a>

## USynthComponentClassTemplate::GetFilename

Source/Editor/AudioEditor/Private/SoundClassTemplates.h, строка 45 · function

```
FString USynthComponentClassTemplate::GetFilename() const
```

Возвращает результат TEXT с аргументами "SynthComponentClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TEXT("SynthComponentClass")
```

<a id="sym-1004405"></a>

## FSoundCueEditor::FSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 44 · function

```
FSoundCueEditor::FSoundCueEditor()
```

AST · строки 44–50

```
45 Инициализирует — : SoundCue(nullptr) #if ENABLE_AUDIO_DEBUG , Debugger(nullptr)
49 Пустое тело функции.
```

<a id="sym-1004406"></a>

## FSoundCueEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 52 · function

```
void FSoundCueEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 52–73

```
54 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SoundCueEditor", "Sound Cue Editor"))
55 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
57 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
59 Вызывает InTabManager->RegisterTabSpawner( GraphCanvasTabId, FOnSpawnTab::CreateSP(this, &FSoundCueEditor::SpawnTab_GraphCanvas) ) .SetDisplayName( LOCTEXT("GraphCanvasTab", "Viewport") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
64 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FSoundCueEditor::SpawnTab_Properties) ) .SetDisplayName( LOCTEXT("DetailsTab", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
69 Вызывает InTabManager->RegisterTabSpawner( PaletteTabId, FOnSpawnTab::CreateSP(this, &FSoundCueEditor::SpawnTab_Palette) ) .SetDisplayName( LOCTEXT("PaletteTab", "Palette") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
```

<a id="sym-1004407"></a>

## FSoundCueEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 75 · function

```
void FSoundCueEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 75–82

```
77 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
79 Вызывает InTabManager->UnregisterTabSpawner( GraphCanvasTabId )
80 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
81 Вызывает InTabManager->UnregisterTabSpawner( PaletteTabId )
```

<a id="sym-1004408"></a>

## FSoundCueEditor::~FSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 84 · function

```
FSoundCueEditor::~FSoundCueEditor()
```

AST · строки 84–94

```
87 Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
88 Если (PreviewComp && PreviewComp->IsPlaying())
90   Вызывает Stop()
93 Вызывает GEditor->UnregisterForUndo( this )
```

<a id="sym-1004409"></a>

## FSoundCueEditor::InitSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 96 · function

```
void FSoundCueEditor::InitSoundCueEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 96–168

```
98 Записывает в SoundCue значение CastChecked<USoundCue>(ObjectToEdit)
101 Вызывает SoundCue->SetFlags(RF_Transactional)
103 Вызывает GEditor->RegisterForUndo(this)
105 Вызывает FGraphEditorCommands::Register()
106 Вызывает FSoundCueGraphEditorCommands::Register()
108 Вызывает BindGraphCommands()
110 Вызывает CreateInternalWidgets()
112 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SoundCueEditor_Layout_v5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split(FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.9f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.225f) ->SetHideTabWell(true) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.65f) ->SetHideTabWell(true) ->AddTab(GraphCanvasTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.125f) ->SetHideTabWell(true) ->AddTab(PaletteTabId, ETabState::OpenedTab) ) ) );
144 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
145 Объявляет — const bool bCreateDefaultToolbar = true;
146 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TEXT("SoundCueEditorApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit, false)
148 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
149 Вызывает AddMenuExtender(AudioEditorModule->GetSoundCueMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
151 Вызывает ExtendToolbar()
152 Вызывает RegenerateMenusAndToolbars()
154 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
155   Если (GEditor->GetAudioDeviceManager())
157     Записывает в Debugger значение &GEditor->GetAudioDeviceManager()->GetDebugger()
```

<a id="sym-1004410"></a>

## FSoundCueEditor::GetSoundCue

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 170 · function

```
USoundCue * FSoundCueEditor::GetSoundCue() const
```

AST · строки 170–173

```
172 Возвращает SoundCue
```

<a id="sym-1004411"></a>

## FSoundCueEditor::SetSelection

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 175 · function

```
void FSoundCueEditor::SetSelection(TArray<UObject * > SelectedObjects)
```

AST · строки 175–181

```
177 Если (SoundCueProperties.IsValid())
179   Вызывает SoundCueProperties->SetObjects(SelectedObjects)
```

<a id="sym-1004412"></a>

## FSoundCueEditor::GetBoundsForSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 183 · function

```
bool FSoundCueEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

Возвращает результат SoundCueGraphEditor->GetBoundsForSelectedNodes с аргументами Rect, Padding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SoundCueGraphEditor->GetBoundsForSelectedNodes(Rect, Padding)
```

<a id="sym-1004413"></a>

## FSoundCueEditor::GetNumberOfSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 188 · function

```
int32 FSoundCueEditor::GetNumberOfSelectedNodes() const
```

AST · строки 188–191

```
190 Возвращает SoundCueGraphEditor->GetSelectedNodes().Num()
```

<a id="sym-1004414"></a>

## FSoundCueEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 193 · function

```
FName FSoundCueEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SoundCueEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает FName("SoundCueEditor")
```

<a id="sym-1004415"></a>

## FSoundCueEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 198 · function

```
FText FSoundCueEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "SoundCue Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает LOCTEXT("AppLabel", "SoundCue Editor")
```

<a id="sym-1004416"></a>

## FSoundCueEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 203 · function

```
FString FSoundCueEditor::GetWorldCentricTabPrefix() const
```

AST · строки 203–206

```
205 Возвращает LOCTEXT("WorldCentricTabPrefix", "SoundCue ").ToString()
```

<a id="sym-1004417"></a>

## FSoundCueEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 208 · function

```
FLinearColor FSoundCueEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1004418"></a>

## FSoundCueEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 213 · function

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

AST · строки 213–226

```
215 Вызывает check( Args.GetTabId() == GraphCanvasTabId )
217 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SoundCueGraphCanvasTitle", "Viewport"));
220 Если (SoundCueGraphEditor.IsValid())
222   Вызывает SpawnedTab->SetContent(SoundCueGraphEditor.ToSharedRef())
225 Возвращает SpawnedTab
```

<a id="sym-1004419"></a>

## FSoundCueEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 228 · function

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 228–237

```
230 Вызывает check( Args.GetTabId() == PropertiesTabId )
232 Возвращает SNew(SDockTab) .Label(LOCTEXT("SoundCueDetailsTitle", "Details")) [ SoundCueProperties.ToSharedRef() ]
```

<a id="sym-1004420"></a>

## FSoundCueEditor::SpawnTab_Palette

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 239 · function

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

AST · строки 239–248

```
241 Вызывает check( Args.GetTabId() == PaletteTabId )
243 Возвращает SNew(SDockTab) .Label(LOCTEXT("SoundCuePaletteTitle", "Palette")) [ Palette.ToSharedRef() ]
```

<a id="sym-1004421"></a>

## FSoundCueEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 250 · function

```
void FSoundCueEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SoundCue. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает Collector.AddReferencedObject(SoundCue)
```

<a id="sym-1004422"></a>

## FSoundCueEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 255 · function

```
void FSoundCueEditor::PostUndo(bool bSuccess)
```

AST · строки 255–264

```
257 Если (SoundCueGraphEditor.IsValid())
259   Вызывает SoundCueGraphEditor->ClearSelectionSet()
260   Вызывает SoundCueGraphEditor->NotifyGraphChanged()
261   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1004423"></a>

## FSoundCueEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 266 · function

```
void FSoundCueEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FProperty * PropertyThatChanged)
```

AST · строки 266–272

```
268 Если (SoundCueGraphEditor.IsValid() && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
270   Вызывает SoundCueGraphEditor->NotifyGraphChanged()
```

<a id="sym-1004424"></a>

## FSoundCueEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 274 · function

```
void FSoundCueEditor::CreateInternalWidgets()
```

AST · строки 274–287

```
276 Записывает в SoundCueGraphEditor значение CreateGraphEditorWidget()
278 Объявляет — FDetailsViewArgs Args;
279 Записывает в Args.bHideSelectionTip значение true
280 Записывает в Args.NotifyHook значение this
282 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
283 Записывает в SoundCueProperties значение PropertyModule.CreateDetailView(Args)
284 Вызывает SoundCueProperties->SetObject( SoundCue )
286 Записывает в Palette значение SNew(SSoundCuePalette)
```

<a id="sym-1004425"></a>

## FSoundCueEditor::ExtendToolbar

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 289 · function

```
void FSoundCueEditor::ExtendToolbar()
```

AST · строки 289–328

```
291 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder) { ToolbarBuilder.BeginSection("Debug"); { ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().ToggleSolo); ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().ToggleMute); } ToolbarBuilder.EndSection(); ToolbarBuilder.BeginSection("Toolbar"); { ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().PlayCue); ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().PlayNode); ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().StopCueNode); } ToolbarBuilder.EndSection(); } }
315 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
317 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic( &Local::FillToolbar ) )
324 Вызывает AddToolbarExtender(ToolbarExtender)
326 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>( "AudioEditor" );
327 Вызывает AddToolbarExtender(AudioEditorModule->GetSoundCueToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1004426"></a>

## FSoundCueEditor::ExtendToolbar::Local::FillToolbar

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 293 · function

```
void FSoundCueEditor::ExtendToolbar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 293–312

```
295 Вызывает ToolbarBuilder.BeginSection("Debug")
297 Вызывает ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().ToggleSolo)
299 Вызывает ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().ToggleMute)
301 Вызывает ToolbarBuilder.EndSection()
303 Вызывает ToolbarBuilder.BeginSection("Toolbar")
305 Вызывает ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().PlayCue)
307 Вызывает ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().PlayNode)
309 Вызывает ToolbarBuilder.AddToolBarButton(FSoundCueGraphEditorCommands::Get().StopCueNode)
311 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1004427"></a>

## FSoundCueEditor::BindGraphCommands

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 330 · function

```
void FSoundCueEditor::BindGraphCommands()
```

AST · строки 330–370

```
332 Объявляет — const FSoundCueGraphEditorCommands& Commands = FSoundCueGraphEditorCommands::Get();
334 Вызывает ToolkitCommands->MapAction( Commands.PlayCue, FExecuteAction::CreateSP(this, &FSoundCueEditor::PlayCue))
338 Вызывает ToolkitCommands->MapAction( Commands.PlayNode, FExecuteAction::CreateSP(this, &FSoundCueEditor::PlayNode), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanPlayNode ))
343 Вызывает ToolkitCommands->MapAction( Commands.StopCueNode, FExecuteAction::CreateSP(this, &FSoundCueEditor::Stop))
347 Вызывает ToolkitCommands->MapAction( Commands.TogglePlayback, FExecuteAction::CreateSP(this, &FSoundCueEditor::TogglePlayback))
351 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP( this, &FSoundCueEditor::UndoGraphAction ))
355 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP( this, &FSoundCueEditor::RedoGraphAction ))
359 Вызывает ToolkitCommands->MapAction( Commands.ToggleSolo, FExecuteAction::CreateSP(this, &FSoundCueEditor::ToggleSolo), FCanExecuteAction::CreateSP(this, &FSoundCueEditor::CanExcuteToggleSolo), FIsActionChecked::CreateSP(this, &FSoundCueEditor::IsSoloToggled))
365 Вызывает ToolkitCommands->MapAction( Commands.ToggleMute, FExecuteAction::CreateSP(this, &FSoundCueEditor::ToggleMute), FCanExecuteAction::CreateSP(this, &FSoundCueEditor::CanExcuteToggleMute), FIsActionChecked::CreateSP(this, &FSoundCueEditor::IsMuteToggled))
```

<a id="sym-1004428"></a>

## FSoundCueEditor::PlayCue

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 372 · function

```
void FSoundCueEditor::PlayCue()
```

AST · строки 372–390

```
374 Вызывает GEditor->PlayPreviewSound(SoundCue)
376 Вызывает SoundCueGraphEditor->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda( [](double InCurrentTime, float InDeltaTime) { UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent(); if (PreviewComp && PreviewComp->IsPlaying()) { return EActiveTimerReturnType::Continue; } else { return EActiveTimerReturnType::Stop; } }))
```

<a id="sym-1004429"></a>

## FSoundCueEditor::PlayCue::__anon4d2410ab0102

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 379 · function

```
FSoundCueEditor::PlayCue::__anon4d2410ab0102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 379–389

```
378 Захват лямбды — []
380 Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
381 Если (PreviewComp && PreviewComp->IsPlaying())
383   Возвращает EActiveTimerReturnType::Continue
385 Иначе
387   Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1004430"></a>

## FSoundCueEditor::PlayNode

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 392 · function

```
void FSoundCueEditor::PlayNode()
```

AST · строки 392–401

```
395 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
397 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
399   Вызывает PlaySingleNode(CastChecked<UEdGraphNode>(*NodeIt))
```

<a id="sym-1004431"></a>

## FSoundCueEditor::CanPlayNode

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 403 · function

```
bool FSoundCueEditor::CanPlayNode() const
```

AST · строки 403–406

```
405 Возвращает GetSelectedNodes().Num() == 1
```

<a id="sym-1004432"></a>

## FSoundCueEditor::Stop

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 408 · function

```
void FSoundCueEditor::Stop()
```

Передаёт управление GEditor->ResetPreviewAudioComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает GEditor->ResetPreviewAudioComponent()
```

<a id="sym-1004433"></a>

## FSoundCueEditor::TogglePlayback

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 413 · function

```
void FSoundCueEditor::TogglePlayback()
```

AST · строки 413–424

```
415 Объявляет — UAudioComponent* PreviewComp = GEditor->GetPreviewAudioComponent();
416 Если ( PreviewComp && PreviewComp->IsPlaying() )
418   Вызывает Stop()
420 Иначе
422   Вызывает PlayCue()
```

<a id="sym-1004434"></a>

## FSoundCueEditor::ToggleSolo

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 426 · function

```
void FSoundCueEditor::ToggleSolo()
```

AST · строки 426–434

```
428 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
429   Если (Debugger)
431     Вызывает Debugger->ToggleSoloSoundCue(SoundCue->GetFName())
```

<a id="sym-1004435"></a>

## FSoundCueEditor::CanExcuteToggleSolo

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 436 · function

```
bool FSoundCueEditor::CanExcuteToggleSolo() const
```

AST · строки 436–446

```
438 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
440   Если (Debugger)
442     Возвращает !Debugger->IsMuteSoundCue(SoundCue->GetFName())
445 Возвращает false
```

<a id="sym-1004436"></a>

## FSoundCueEditor::IsSoloToggled

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 448 · function

```
bool FSoundCueEditor::IsSoloToggled() const
```

AST · строки 448–457

```
450 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
451   Если (Debugger)
453     Возвращает Debugger->IsSoloSoundCue(SoundCue->GetFName())
456 Возвращает false
```

<a id="sym-1004437"></a>

## FSoundCueEditor::ToggleMute

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 459 · function

```
void FSoundCueEditor::ToggleMute()
```

AST · строки 459–467

```
461 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
462   Если (Debugger)
464     Вызывает Debugger->ToggleMuteSoundCue(SoundCue->GetFName())
```

<a id="sym-1004438"></a>

## FSoundCueEditor::CanExcuteToggleMute

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 469 · function

```
bool FSoundCueEditor::CanExcuteToggleMute() const
```

AST · строки 469–479

```
471 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
473   Если (Debugger)
475     Возвращает !Debugger->IsSoloSoundCue(SoundCue->GetFName())
478 Возвращает false
```

<a id="sym-1004439"></a>

## FSoundCueEditor::IsMuteToggled

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 481 · function

```
bool FSoundCueEditor::IsMuteToggled() const
```

AST · строки 481–490

```
483 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
484   Если (Debugger)
486     Возвращает Debugger->IsMuteSoundCue(SoundCue->GetFName())
489 Возвращает false
```

<a id="sym-1004440"></a>

## FSoundCueEditor::PlaySingleNode

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 492 · function

```
void FSoundCueEditor::PlaySingleNode(UEdGraphNode * Node)
```

AST · строки 492–505

```
494 Объявляет — USoundCueGraphNode* SoundGraphNode = Cast<USoundCueGraphNode>(Node);
496 Если (SoundGraphNode)
498   Вызывает GEditor->PlayPreviewSound(NULL, SoundGraphNode->SoundNode)
500 Иначе
503   Вызывает PlayCue()
```

<a id="sym-1004441"></a>

## FSoundCueEditor::SyncInBrowser

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 507 · function

```
void FSoundCueEditor::SyncInBrowser()
```

AST · строки 507–536

```
509 Объявляет — TArray<UObject*> ObjectsToSync;
510 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
512 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
514   Объявляет — USoundCueGraphNode* SelectedNode = Cast<USoundCueGraphNode>(*NodeIt);
516   Если (SelectedNode)
518     Объявляет — USoundNodeWavePlayer* SelectedWave = Cast<USoundNodeWavePlayer>(SelectedNode->SoundNode);
519     Если (SelectedWave && SelectedWave->GetSoundWave())
521       Вызывает ObjectsToSync.AddUnique(SelectedWave->GetSoundWave())
524     Объявляет — USoundNodeDialoguePlayer* SelectedDialogue = Cast<USoundNodeDialoguePlayer>(SelectedNode->SoundNode);
525     Если (SelectedDialogue && SelectedDialogue->GetDialogueWave())
527       Вызывает ObjectsToSync.AddUnique(SelectedDialogue->GetDialogueWave())
532 Если (ObjectsToSync.Num() > 0)
534   Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
```

<a id="sym-1004442"></a>

## FSoundCueEditor::CanSyncInBrowser

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 538 · function

```
bool FSoundCueEditor::CanSyncInBrowser() const
```

AST · строки 538–563

```
540 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
542 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
544   Объявляет — USoundCueGraphNode* SelectedNode = Cast<USoundCueGraphNode>(*NodeIt);
546   Если (SelectedNode)
548     Объявляет — USoundNodeWavePlayer* WavePlayer = Cast<USoundNodeWavePlayer>(SelectedNode->SoundNode);
550     Если (WavePlayer && WavePlayer->GetSoundWave())
552       Возвращает true
555     Объявляет — USoundNodeDialoguePlayer* SelectedDialogue = Cast<USoundNodeDialoguePlayer>(SelectedNode->SoundNode);
556     Если (SelectedDialogue && SelectedDialogue->GetDialogueWave())
558       Возвращает true
562 Возвращает false
```

<a id="sym-1004443"></a>

## FSoundCueEditor::AddInput

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 565 · function

```
void FSoundCueEditor::AddInput()
```

AST · строки 565–580

```
567 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
570 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
572   Объявляет — USoundCueGraphNode* SelectedNode = Cast<USoundCueGraphNode>(*NodeIt);
574   Если (SelectedNode)
576     Вызывает SelectedNode->AddInputPin()
577     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1004444"></a>

## FSoundCueEditor::CanAddInput

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 582 · function

```
bool FSoundCueEditor::CanAddInput() const
```

AST · строки 582–585

```
584 Возвращает GetSelectedNodes().Num() == 1
```

<a id="sym-1004445"></a>

## FSoundCueEditor::DeleteInput

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 587 · function

```
void FSoundCueEditor::DeleteInput()
```

AST · строки 587–602

```
589 Если (SoundCueGraphEditor.IsValid())
591   Объявляет — UEdGraphPin* SelectedPin = SoundCueGraphEditor->GetGraphPinForMenu();
592   Если (ensure(SelectedPin))
594     Объявляет — USoundCueGraphNode* SelectedNode = Cast<USoundCueGraphNode>(SelectedPin->GetOwningNode());
596     Если (SelectedNode && SelectedNode == SelectedPin->GetOwningNode())
598       Вызывает SelectedNode->RemoveInputPin(SelectedPin)
```

<a id="sym-1004446"></a>

## FSoundCueEditor::CanDeleteInput

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 604 · function

```
bool FSoundCueEditor::CanDeleteInput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 604–607

```
606 Возвращает true
```

<a id="sym-1004447"></a>

## FSoundCueEditor::OnCreateComment

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 609 · function

```
void FSoundCueEditor::OnCreateComment()
```

AST · строки 609–613

```
611 Объявляет — FSoundCueGraphSchemaAction_NewComment CommentAction;
612 Вызывает CommentAction.PerformAction(SoundCue->SoundCueGraph, NULL, SoundCueGraphEditor->GetPasteLocation2f())
```

<a id="sym-1004448"></a>

## FSoundCueEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 615 · function

```
TSharedRef<SGraphEditor> FSoundCueEditor::CreateGraphEditorWidget()
```

AST · строки 615–728

```
617 Если ( !GraphEditorCommands.IsValid() )
619   Записывает в GraphEditorCommands значение MakeShareable( new FUICommandList )
621   Вызывает GraphEditorCommands->MapAction( FSoundCueGraphEditorCommands::Get().PlayNode, FExecuteAction::CreateSP(this, &FSoundCueEditor::PlayNode), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanPlayNode ))
625   Вызывает GraphEditorCommands->MapAction( FSoundCueGraphEditorCommands::Get().BrowserSync, FExecuteAction::CreateSP(this, &FSoundCueEditor::SyncInBrowser), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanSyncInBrowser ))
629   Вызывает GraphEditorCommands->MapAction( FSoundCueGraphEditorCommands::Get().AddInput, FExecuteAction::CreateSP(this, &FSoundCueEditor::AddInput), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanAddInput ))
633   Вызывает GraphEditorCommands->MapAction( FSoundCueGraphEditorCommands::Get().DeleteInput, FExecuteAction::CreateSP(this, &FSoundCueEditor::DeleteInput), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanDeleteInput ))
638   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP( this, &FSoundCueEditor::OnCreateComment ) )
643   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP( this, &FSoundCueEditor::SelectAllNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanSelectAllNodes ) )
648   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FSoundCueEditor::DeleteSelectedNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanDeleteNodes ) )
653   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP( this, &FSoundCueEditor::CopySelectedNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanCopyNodes ) )
658   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP( this, &FSoundCueEditor::CutSelectedNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanCutNodes ) )
663   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP( this, &FSoundCueEditor::PasteNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanPasteNodes ) )
668   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP( this, &FSoundCueEditor::DuplicateNodes ), FCanExecuteAction::CreateSP( this, &FSoundCueEditor::CanDuplicateNodes ) )
674   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignTop) )
678   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignMiddle) )
682   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignBottom) )
686   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignLeft) )
690   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignCenter) )
694   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnAlignRight) )
698   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnStraightenConnections) )
703   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnDistributeNodesH) )
707   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &FSoundCueEditor::OnDistributeNodesV) )
712 Объявляет — FGraphAppearanceInfo AppearanceInfo;
713 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_SoundCue", "SOUND CUE")
715 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
716 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FSoundCueEditor::OnSelectedNodesChanged)
717 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FSoundCueEditor::OnNodeTitleCommitted)
718 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FSoundCueEditor::PlaySingleNode)
720 Возвращает SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(AppearanceInfo) .GraphToEdit(SoundCue->GetGraph()) .GraphEvents(InEvents) .AutoExpandActionMenu(true) .ShowGraphStateOverlay(false)
```

<a id="sym-1004449"></a>

## FSoundCueEditor::GetSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 730 · function

```
FGraphPanelSelectionSet FSoundCueEditor::GetSelectedNodes() const
```

AST · строки 730–738

```
732 Объявляет — FGraphPanelSelectionSet CurrentSelection;
733 Если (SoundCueGraphEditor.IsValid())
735   Записывает в CurrentSelection значение SoundCueGraphEditor->GetSelectedNodes()
737 Возвращает CurrentSelection
```

<a id="sym-1004450"></a>

## FSoundCueEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 740 · function

```
void FSoundCueEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 740–769

```
742 Объявляет — TArray<UObject*> Selection;
744 Если (NewSelection.Num())
746   Цикл — for(TSet<class UObject*>::TConstIterator SetIt(NewSelection);SetIt;++SetIt)
748     Если (Cast<USoundCueGraphNode_Root>(*SetIt))
750       Вызывает Selection.Add(GetSoundCue())
752     Иначе
752       Если (USoundCueGraphNode* GraphNode = Cast<USoundCueGraphNode>(*SetIt))
754         Вызывает Selection.Add(GraphNode->SoundNode)
756       Иначе
758         Вызывает Selection.Add(*SetIt)
763 Иначе
765   Вызывает Selection.Add(GetSoundCue())
768 Вызывает SetSelection(Selection)
```

<a id="sym-1004451"></a>

## FSoundCueEditor::OnNodeTitleCommitted

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 771 · function

```
void FSoundCueEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 771–779

```
773 Если (NodeBeingChanged)
775   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameNode", "Rename Node" ) );
776   Вызывает NodeBeingChanged->Modify()
777   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-1004452"></a>

## FSoundCueEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 781 · function

```
void FSoundCueEditor::SelectAllNodes()
```

Передаёт управление SoundCueGraphEditor->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает SoundCueGraphEditor->SelectAllNodes()
```

<a id="sym-1004453"></a>

## FSoundCueEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 786 · function

```
bool FSoundCueEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 786–789

```
788 Возвращает true
```

<a id="sym-1004454"></a>

## FSoundCueEditor::DeleteSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 791 · function

```
void FSoundCueEditor::DeleteSelectedNodes()
```

AST · строки 791–826

```
793 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "SoundCueEditorDeleteSelectedNode", "Delete Selected Sound Cue Node") );
795 Вызывает SoundCueGraphEditor->GetCurrentGraph()->Modify()
797 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
799 Вызывает SoundCueGraphEditor->ClearSelectionSet()
801 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
803   Объявляет — UEdGraphNode* Node = CastChecked<UEdGraphNode>(*NodeIt);
805   Если (Node->CanUserDeleteNode())
807     Если (USoundCueGraphNode* SoundGraphNode = Cast<USoundCueGraphNode>(Node))
809       Объявляет — USoundNode* DelNode = SoundGraphNode->SoundNode;
811       Вызывает FBlueprintEditorUtils::RemoveNode(NULL, SoundGraphNode, true)
814       Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
817       Вызывает SoundCue->AllNodes.Remove(DelNode)
818       Вызывает SoundCue->MarkPackageDirty()
820     Иначе
822       Вызывает FBlueprintEditorUtils::RemoveNode(NULL, Node, true)
```

<a id="sym-1004455"></a>

## FSoundCueEditor::CanDeleteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 828 · function

```
bool FSoundCueEditor::CanDeleteNodes() const
```

AST · строки 828–845

```
830 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
832 Если (SelectedNodes.Num() == 1)
834   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
836     Если (Cast<USoundCueGraphNode_Root>(*NodeIt))
839       Возвращает false
844 Возвращает SelectedNodes.Num() > 0
```

<a id="sym-1004456"></a>

## FSoundCueEditor::DeleteSelectedDuplicatableNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 847 · function

```
void FSoundCueEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 847–882

```
850 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = GetSelectedNodes();
853 Объявляет — FGraphPanelSelectionSet RemainingNodes;
854 Вызывает SoundCueGraphEditor->ClearSelectionSet()
856 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
858   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
859   Если ((Node != NULL) && Node->CanDuplicateNode())
861     Вызывает SoundCueGraphEditor->SetNodeSelection(Node, true)
863   Иначе
865     Вызывает RemainingNodes.Add(Node)
870 Вызывает DeleteSelectedNodes()
873 Вызывает SoundCueGraphEditor->ClearSelectionSet()
875 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(RemainingNodes); SelectedIter; ++SelectedIter)
877   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
879     Вызывает SoundCueGraphEditor->SetNodeSelection(Node, true)
```

<a id="sym-1004457"></a>

## FSoundCueEditor::CutSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 884 · function

```
void FSoundCueEditor::CutSelectedNodes()
```

AST · строки 884–889

```
886 Вызывает CopySelectedNodes()
888 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-1004458"></a>

## FSoundCueEditor::CanCutNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 891 · function

```
bool FSoundCueEditor::CanCutNodes() const
```

AST · строки 891–894

```
893 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-1004459"></a>

## FSoundCueEditor::CopySelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 896 · function

```
void FSoundCueEditor::CopySelectedNodes()
```

AST · строки 896–922

```
899 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
901 Объявляет — FString ExportedText;
903 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
905   Если (USoundCueGraphNode* Node = Cast<USoundCueGraphNode>(*SelectedIter))
907     Вызывает Node->PrepareForCopying()
911 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, /*out*/ ExportedText)
912 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
915 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
917   Если (USoundCueGraphNode* Node = Cast<USoundCueGraphNode>(*SelectedIter))
919     Вызывает Node->PostCopyNode()
```

<a id="sym-1004460"></a>

## FSoundCueEditor::CanCopyNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 924 · function

```
bool FSoundCueEditor::CanCopyNodes() const
```

AST · строки 924–937

```
927 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
928 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
930   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
931   Если ((Node != NULL) && Node->CanDuplicateNode())
933     Возвращает true
936 Возвращает false
```

<a id="sym-1004461"></a>

## FSoundCueEditor::PasteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 939 · function

```
void FSoundCueEditor::PasteNodes()
```

AST · строки 939–942

```
941 Вызывает PasteNodesHere(SoundCueGraphEditor->GetPasteLocation2f())
```

<a id="sym-1004462"></a>

## FSoundCueEditor::PasteNodesHere

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 944 · function

```
void FSoundCueEditor::PasteNodesHere(const FVector2D & Location)
```

AST · строки 944–1008

```
947 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "SoundCueEditorPaste", "Paste Sound Cue Node") );
948 Вызывает SoundCue->GetGraph()->Modify()
949 Вызывает SoundCue->Modify()
952 Вызывает SoundCueGraphEditor->ClearSelectionSet()
955 Объявляет — FString TextToImport;
956 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
959 Объявляет — TSet<UEdGraphNode*> PastedNodes;
960 Вызывает FEdGraphUtilities::ImportNodesFromText(SoundCue->GetGraph(), TextToImport, /*out*/ PastedNodes)
963 Объявляет — FVector2D AvgNodePosition(0.0f,0.0f);
965 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
967   Объявляет — UEdGraphNode* Node = *It;
968   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
969   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
972 Если ( PastedNodes.Num() > 0 )
974   Объявляет — float InvNumNodes = 1.0f/float(PastedNodes.Num());
975   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
976   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
979 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
981   Объявляет — UEdGraphNode* Node = *It;
983   Если (USoundCueGraphNode* SoundGraphNode = Cast<USoundCueGraphNode>(Node))
985     Вызывает SoundCue->AllNodes.Add(SoundGraphNode->SoundNode)
989   Вызывает SoundCueGraphEditor->SetNodeSelection(Node, true)
991   Записывает в Node->NodePosX значение (Node->NodePosX - AvgNodePosition.X) + Location.X
992   Записывает в Node->NodePosY значение (Node->NodePosY - AvgNodePosition.Y) + Location.Y
994   Вызывает Node->SnapToGrid(SNodePanel::GetSnapGridSize())
997   Вызывает Node->CreateNewGuid()
1001 Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
1004 Вызывает SoundCueGraphEditor->NotifyGraphChanged()
1006 Вызывает SoundCue->PostEditChange()
1007 Вызывает SoundCue->MarkPackageDirty()
```

<a id="sym-1004463"></a>

## FSoundCueEditor::CanPasteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1010 · function

```
bool FSoundCueEditor::CanPasteNodes() const
```

AST · строки 1010–1016

```
1012 Объявляет — FString ClipboardContent;
1013 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
1015 Возвращает FEdGraphUtilities::CanImportNodesFromText(SoundCue->SoundCueGraph, ClipboardContent)
```

<a id="sym-1004464"></a>

## FSoundCueEditor::DuplicateNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1018 · function

```
void FSoundCueEditor::DuplicateNodes()
```

AST · строки 1018–1023

```
1021 Вызывает CopySelectedNodes()
1022 Вызывает PasteNodes()
```

<a id="sym-1004465"></a>

## FSoundCueEditor::CanDuplicateNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1025 · function

```
bool FSoundCueEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1025–1028

```
1027 Возвращает CanCopyNodes()
```

<a id="sym-1004466"></a>

## FSoundCueEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1030 · function

```
void FSoundCueEditor::UndoGraphAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1030–1033

```
1032 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1004467"></a>

## FSoundCueEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1035 · function

```
void FSoundCueEditor::RedoGraphAction()
```

AST · строки 1035–1041

```
1038 Вызывает SoundCueGraphEditor->ClearSelectionSet()
1040 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1004468"></a>

## FSoundCueEditor::OnAlignTop

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1043 · function

```
void FSoundCueEditor::OnAlignTop()
```

AST · строки 1043–1049

```
1045 Если (SoundCueGraphEditor.IsValid())
1047   Вызывает SoundCueGraphEditor->OnAlignTop()
```

<a id="sym-1004469"></a>

## FSoundCueEditor::OnAlignMiddle

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1051 · function

```
void FSoundCueEditor::OnAlignMiddle()
```

AST · строки 1051–1057

```
1053 Если (SoundCueGraphEditor.IsValid())
1055   Вызывает SoundCueGraphEditor->OnAlignMiddle()
```

<a id="sym-1004470"></a>

## FSoundCueEditor::OnAlignBottom

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1059 · function

```
void FSoundCueEditor::OnAlignBottom()
```

AST · строки 1059–1065

```
1061 Если (SoundCueGraphEditor.IsValid())
1063   Вызывает SoundCueGraphEditor->OnAlignBottom()
```

<a id="sym-1004471"></a>

## FSoundCueEditor::OnAlignLeft

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1067 · function

```
void FSoundCueEditor::OnAlignLeft()
```

AST · строки 1067–1073

```
1069 Если (SoundCueGraphEditor.IsValid())
1071   Вызывает SoundCueGraphEditor->OnAlignLeft()
```

<a id="sym-1004472"></a>

## FSoundCueEditor::OnAlignCenter

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1075 · function

```
void FSoundCueEditor::OnAlignCenter()
```

AST · строки 1075–1081

```
1077 Если (SoundCueGraphEditor.IsValid())
1079   Вызывает SoundCueGraphEditor->OnAlignCenter()
```

<a id="sym-1004473"></a>

## FSoundCueEditor::OnAlignRight

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1083 · function

```
void FSoundCueEditor::OnAlignRight()
```

AST · строки 1083–1089

```
1085 Если (SoundCueGraphEditor.IsValid())
1087   Вызывает SoundCueGraphEditor->OnAlignRight()
```

<a id="sym-1004474"></a>

## FSoundCueEditor::OnStraightenConnections

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1091 · function

```
void FSoundCueEditor::OnStraightenConnections()
```

AST · строки 1091–1097

```
1093 Если (SoundCueGraphEditor.IsValid())
1095   Вызывает SoundCueGraphEditor->OnStraightenConnections()
```

<a id="sym-1004475"></a>

## FSoundCueEditor::OnDistributeNodesH

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1099 · function

```
void FSoundCueEditor::OnDistributeNodesH()
```

AST · строки 1099–1105

```
1101 Если (SoundCueGraphEditor.IsValid())
1103   Вызывает SoundCueGraphEditor->OnDistributeNodesH()
```

<a id="sym-1004476"></a>

## FSoundCueEditor::OnDistributeNodesV

Source/Editor/AudioEditor/Private/SoundCueEditor.cpp, строка 1107 · function

```
void FSoundCueEditor::OnDistributeNodesV()
```

AST · строки 1107–1113

```
1109 Если (SoundCueGraphEditor.IsValid())
1111   Вызывает SoundCueGraphEditor->OnDistributeNodesV()
```

<a id="sym-1004477"></a>

## FSoundCueEditor::FSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 33 · prototype

```
FSoundCueEditor::FSoundCueEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004405)

<a id="sym-1004478"></a>

## FSoundCueEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 35 · prototype

```
void FSoundCueEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004406)

<a id="sym-1004479"></a>

## FSoundCueEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 36 · prototype

```
void FSoundCueEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004407)

<a id="sym-1004480"></a>

## FSoundCueEditor::~FSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 39 · prototype

```
FSoundCueEditor::~FSoundCueEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004408)

Комментарий исходника

```
Destructor
```

<a id="sym-1004481"></a>

## FSoundCueEditor::InitSoundCueEditor

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 42 · prototype

```
void FSoundCueEditor::InitSoundCueEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004409)

Комментарий исходника

```
Edits the specified SoundCue object
```

<a id="sym-1004482"></a>

## FSoundCueEditor::GetSoundCue

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 45 · prototype

```
USoundCue * FSoundCueEditor::GetSoundCue() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004410)

Комментарий исходника

```
ISoundCueEditor interface
```

<a id="sym-1004483"></a>

## FSoundCueEditor::SetSelection

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 46 · prototype

```
void FSoundCueEditor::SetSelection(TArray<UObject * > SelectedObjects)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004411)

<a id="sym-1004484"></a>

## FSoundCueEditor::GetBoundsForSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 47 · prototype

```
bool FSoundCueEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004412)

<a id="sym-1004485"></a>

## FSoundCueEditor::GetNumberOfSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 48 · prototype

```
int32 FSoundCueEditor::GetNumberOfSelectedNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004413)

<a id="sym-1004486"></a>

## FSoundCueEditor::GetSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 49 · prototype

```
TSet<UObject * > FSoundCueEditor::GetSelectedNodes() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 405](symbols-1005.md#sym-1004431) · [строка 584](symbols-1005.md#sym-1004444)

<a id="sym-1004487"></a>

## FSoundCueEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 52 · prototype

```
FName FSoundCueEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004414)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1004488"></a>

## FSoundCueEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 53 · prototype

```
FText FSoundCueEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004415)

<a id="sym-1004489"></a>

## FSoundCueEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 54 · prototype

```
FString FSoundCueEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004416)

<a id="sym-1004490"></a>

## FSoundCueEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 55 · prototype

```
FLinearColor FSoundCueEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004417)

<a id="sym-1004491"></a>

## FSoundCueEditor::GetDocumentationLink

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 57 · function

```
FString FSoundCueEditor::GetDocumentationLink() const
```

AST · строки 57–60

```
59 Возвращает FString(TEXT("Engine/Audio/SoundCues/Editor"))
```

<a id="sym-1004492"></a>

## FSoundCueEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 63 · prototype

```
void FSoundCueEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004421)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1004493"></a>

## FSoundCueEditor::GetReferencerName

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 64 · function

```
FString FSoundCueEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSoundCueEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("FSoundCueEditor")
```

<a id="sym-1004494"></a>

## FSoundCueEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 70 · prototype

```
void FSoundCueEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004422)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-1004495"></a>

## FSoundCueEditor::PostRedo

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 71 · function

```
void FSoundCueEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает PostUndo(bSuccess)
```

<a id="sym-1004496"></a>

## FSoundCueEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 75 · prototype

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004418)

<a id="sym-1004497"></a>

## FSoundCueEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 76 · prototype

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004419)

<a id="sym-1004498"></a>

## FSoundCueEditor::SpawnTab_Palette

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 77 · prototype

```
TSharedRef<SDockTab> FSoundCueEditor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004420)

<a id="sym-1004499"></a>

## FSoundCueEditor::OnPreviewTextChanged

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 81 · prototype

```
void FSoundCueEditor::OnPreviewTextChanged(const FString & Text)
```

Комментарий исходника

```
Called when the preview text changes
```

<a id="sym-1004500"></a>

## FSoundCueEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 84 · prototype

```
void FSoundCueEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004450)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1004501"></a>

## FSoundCueEditor::OnNodeTitleCommitted

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 93 · prototype

```
void FSoundCueEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004451)

Комментарий исходника

```
Called when a node's title is committed for a rename

@param	NewText				New title text
@param	CommitInfo			How text was committed
@param	NodeBeingChanged	The node being changed
```

<a id="sym-1004502"></a>

## FSoundCueEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 96 · prototype

```
void FSoundCueEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004452)

Комментарий исходника

```
Select every node in the graph
```

<a id="sym-1004503"></a>

## FSoundCueEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 98 · prototype

```
bool FSoundCueEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004453)

Комментарий исходника

```
Whether we can select every node
```

<a id="sym-1004504"></a>

## FSoundCueEditor::DeleteSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 101 · prototype

```
void FSoundCueEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004454)

Комментарий исходника

```
Delete the currently selected nodes
```

<a id="sym-1004505"></a>

## FSoundCueEditor::CanDeleteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 103 · prototype

```
bool FSoundCueEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004455)

Комментарий исходника

```
Whether we are able to delete the currently selected nodes
```

<a id="sym-1004506"></a>

## FSoundCueEditor::DeleteSelectedDuplicatableNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 105 · prototype

```
void FSoundCueEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004456)

Комментарий исходника

```
Delete only the currently selected nodes that can be duplicated
```

<a id="sym-1004507"></a>

## FSoundCueEditor::CutSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 108 · prototype

```
void FSoundCueEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004457)

Комментарий исходника

```
Cut the currently selected nodes
```

<a id="sym-1004508"></a>

## FSoundCueEditor::CanCutNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 110 · prototype

```
bool FSoundCueEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004458)

Комментарий исходника

```
Whether we are able to cut the currently selected nodes
```

<a id="sym-1004509"></a>

## FSoundCueEditor::CopySelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 113 · prototype

```
void FSoundCueEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004459)

Комментарий исходника

```
Copy the currently selected nodes
```

<a id="sym-1004510"></a>

## FSoundCueEditor::CanCopyNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 115 · prototype

```
bool FSoundCueEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004460)

Комментарий исходника

```
Whether we are able to copy the currently selected nodes
```

<a id="sym-1004511"></a>

## FSoundCueEditor::PasteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 118 · prototype

```
void FSoundCueEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004461)

Комментарий исходника

```
Paste the contents of the clipboard
```

<a id="sym-1004512"></a>

## FSoundCueEditor::PasteNodesHere

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 120 · prototype

```
void FSoundCueEditor::PasteNodesHere(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004462)

Комментарий исходника

```
Paste the contents of the clipboard at a specific location
```

<a id="sym-1004513"></a>

## FSoundCueEditor::CanPasteNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 122 · prototype

```
bool FSoundCueEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004463)

Комментарий исходника

```
Whether we are able to paste the contents of the clipboard
```

<a id="sym-1004514"></a>

## FSoundCueEditor::DuplicateNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 125 · prototype

```
void FSoundCueEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004464)

Комментарий исходника

```
Duplicate the currently selected nodes
```

<a id="sym-1004515"></a>

## FSoundCueEditor::CanDuplicateNodes

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 127 · prototype

```
bool FSoundCueEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004465)

Комментарий исходника

```
Whether we are able to duplicate the currently selected nodes
```

<a id="sym-1004516"></a>

## FSoundCueEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 130 · prototype

```
void FSoundCueEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004466)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-1004517"></a>

## FSoundCueEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 133 · prototype

```
void FSoundCueEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004467)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-1004518"></a>

## FSoundCueEditor::OnAlignTop

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 135 · prototype

```
void FSoundCueEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004468)

<a id="sym-1004519"></a>

## FSoundCueEditor::OnAlignMiddle

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 136 · prototype

```
void FSoundCueEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004469)

<a id="sym-1004520"></a>

## FSoundCueEditor::OnAlignBottom

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 137 · prototype

```
void FSoundCueEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004470)

<a id="sym-1004521"></a>

## FSoundCueEditor::OnAlignLeft

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 138 · prototype

```
void FSoundCueEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004471)

<a id="sym-1004522"></a>

## FSoundCueEditor::OnAlignCenter

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 139 · prototype

```
void FSoundCueEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004472)

<a id="sym-1004523"></a>

## FSoundCueEditor::OnAlignRight

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 140 · prototype

```
void FSoundCueEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004473)

<a id="sym-1004524"></a>

## FSoundCueEditor::OnStraightenConnections

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 142 · prototype

```
void FSoundCueEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004474)

<a id="sym-1004525"></a>

## FSoundCueEditor::OnDistributeNodesH

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 144 · prototype

```
void FSoundCueEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004475)

<a id="sym-1004526"></a>

## FSoundCueEditor::OnDistributeNodesV

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 145 · prototype

```
void FSoundCueEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004476)

<a id="sym-1004527"></a>

## FSoundCueEditor::NotifyPostChange

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 149 · prototype

```
void FSoundCueEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004423)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1004528"></a>

## FSoundCueEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 152 · prototype

```
void FSoundCueEditor::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004424)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1004529"></a>

## FSoundCueEditor::ExtendToolbar

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 155 · prototype

```
void FSoundCueEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004425)

Комментарий исходника

```
Builds the toolbar widget for the SoundCue editor
```

<a id="sym-1004530"></a>

## FSoundCueEditor::BindGraphCommands

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 158 · prototype

```
void FSoundCueEditor::BindGraphCommands()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004427)

Комментарий исходника

```
Binds new graph commands to delegates
```

<a id="sym-1004531"></a>

## FSoundCueEditor::PlayCue

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 161 · prototype

```
void FSoundCueEditor::PlayCue()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004428)

Комментарий исходника

```
Toolbar command methods
```

<a id="sym-1004532"></a>

## FSoundCueEditor::PlayNode

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 162 · prototype

```
void FSoundCueEditor::PlayNode()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004430)

<a id="sym-1004533"></a>

## FSoundCueEditor::CanPlayNode

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 164 · prototype

```
bool FSoundCueEditor::CanPlayNode() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004431)

Комментарий исходника

```
Whether we can play the current selection of nodes
```

<a id="sym-1004534"></a>

## FSoundCueEditor::Stop

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 165 · prototype

```
void FSoundCueEditor::Stop()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004432)

<a id="sym-1004535"></a>

## FSoundCueEditor::TogglePlayback

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 167 · prototype

```
void FSoundCueEditor::TogglePlayback()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004433)

Комментарий исходника

```
Either play the cue or stop currently playing sound
```

<a id="sym-1004536"></a>

## FSoundCueEditor::ToggleSolo

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 170 · prototype

```
void FSoundCueEditor::ToggleSolo()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004434)

Комментарий исходника

```
Toggle solo explain soloing
```

<a id="sym-1004537"></a>

## FSoundCueEditor::CanExcuteToggleSolo

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 171 · prototype

```
bool FSoundCueEditor::CanExcuteToggleSolo() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004435)

<a id="sym-1004538"></a>

## FSoundCueEditor::IsSoloToggled

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 172 · prototype

```
bool FSoundCueEditor::IsSoloToggled() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004436)

<a id="sym-1004539"></a>

## FSoundCueEditor::ToggleMute

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 175 · prototype

```
void FSoundCueEditor::ToggleMute()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004437)

Комментарий исходника

```
Toggle mute
```

<a id="sym-1004540"></a>

## FSoundCueEditor::CanExcuteToggleMute

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 176 · prototype

```
bool FSoundCueEditor::CanExcuteToggleMute() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004438)

<a id="sym-1004541"></a>

## FSoundCueEditor::IsMuteToggled

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 177 · prototype

```
bool FSoundCueEditor::IsMuteToggled() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004439)

<a id="sym-1004542"></a>

## FSoundCueEditor::PlaySingleNode

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 180 · prototype

```
void FSoundCueEditor::PlaySingleNode(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004440)

Комментарий исходника

```
Plays a single specified node
```

<a id="sym-1004543"></a>

## FSoundCueEditor::SyncInBrowser

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 183 · prototype

```
void FSoundCueEditor::SyncInBrowser()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004441)

Комментарий исходника

```
Sync the content browser to the current selection of nodes
```

<a id="sym-1004544"></a>

## FSoundCueEditor::CanSyncInBrowser

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 185 · prototype

```
bool FSoundCueEditor::CanSyncInBrowser() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004442)

Комментарий исходника

```
Whether we can sync the content browser to the current selection of nodes
```

<a id="sym-1004545"></a>

## FSoundCueEditor::AddInput

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 188 · prototype

```
void FSoundCueEditor::AddInput()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004443)

Комментарий исходника

```
Add an input to the currently selected node
```

<a id="sym-1004546"></a>

## FSoundCueEditor::CanAddInput

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 190 · prototype

```
bool FSoundCueEditor::CanAddInput() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004444)

Комментарий исходника

```
Whether we can add an input to the currently selected node
```

<a id="sym-1004547"></a>

## FSoundCueEditor::DeleteInput

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 193 · prototype

```
void FSoundCueEditor::DeleteInput()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004445)

Комментарий исходника

```
Delete an input from the currently selected node
```

<a id="sym-1004548"></a>

## FSoundCueEditor::CanDeleteInput

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 195 · prototype

```
bool FSoundCueEditor::CanDeleteInput() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004446)

Комментарий исходника

```
Whether we can delete an input from the currently selected node
```

<a id="sym-1004549"></a>

## FSoundCueEditor::OnCreateComment

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 198 · prototype

```
void FSoundCueEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004447)

Комментарий исходника

```
Create comment node on graph
```

<a id="sym-1004550"></a>

## FSoundCueEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundCueEditor.h, строка 201 · prototype

```
TSharedRef<SGraphEditor> FSoundCueEditor::CreateGraphEditorWidget()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004448)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-1004551"></a>

## FSoundCueEditorUtilities::CanPasteNodes

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 24 · function

```
bool FSoundCueEditorUtilities::CanPasteNodes(const class UEdGraph * Graph)
```

AST · строки 24–33

```
26 Объявляет — bool bCanPaste = false;
27 Объявляет — TSharedPtr<class ISoundCueEditor> SoundCueEditor = GetISoundCueEditorForObject(Graph);
28 Если (SoundCueEditor.IsValid())
30   Записывает в bCanPaste значение SoundCueEditor->CanPasteNodes()
32 Возвращает bCanPaste
```

<a id="sym-1004552"></a>

## FSoundCueEditorUtilities::PasteNodesHere

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 35 · function

```
void FSoundCueEditorUtilities::PasteNodesHere(class UEdGraph * Graph,const FVector2D & Location)
```

AST · строки 35–42

```
37 Объявляет — TSharedPtr<class ISoundCueEditor> SoundCueEditor = GetISoundCueEditorForObject(Graph);
38 Если (SoundCueEditor.IsValid())
40   Вызывает SoundCueEditor->PasteNodesHere(Location)
```

<a id="sym-1004553"></a>

## FSoundCueEditorUtilities::CreateWaveContainers

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 44 · function

```
void FSoundCueEditorUtilities::CreateWaveContainers(TArray<USoundWave * > & SelectedWaves,USoundCue * SoundCue,TArray<USoundNode * > & OutPlayers,FVector2D Location)
```

AST · строки 44–65

```
46 Объявляет — const int32 NodeSpacing = 70;
48 Обновляет Location.Y операцией -= с static_cast<float>((SelectedWaves.Num() - 1) * NodeSpacing) / 2.f
50 Цикл — for(int32 WaveIndex = 0; WaveIndex < SelectedWaves.Num(); WaveIndex++)
52   Объявляет — USoundWave* NewWave = SelectedWaves[WaveIndex];
53   Если (NewWave)
55     Объявляет — USoundNodeWavePlayer* WavePlayer = SoundCue->ConstructSoundNode<USoundNodeWavePlayer>();
57     Вызывает WavePlayer->SetSoundWave(NewWave)
59     Записывает в WavePlayer->GraphNode->NodePosX значение Location.X - CastChecked<USoundCueGraphNode>(WavePlayer->GetGraphNode())->EstimateNodeWidth()
60     Записывает в WavePlayer->GraphNode->NodePosY значение Location.Y + (NodeSpacing * WaveIndex)
62     Вызывает OutPlayers.Add(WavePlayer)
```

<a id="sym-1004554"></a>

## FSoundCueEditorUtilities::CreateDialogueContainers

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 67 · function

```
void FSoundCueEditorUtilities::CreateDialogueContainers(TArray<UDialogueWave * > & SelectedDialogues,USoundCue * SoundCue,TArray<USoundNode * > & OutPlayers,FVector2D Location)
```

AST · строки 67–94

```
69 Объявляет — const int32 NodeSpacing = 70;
71 Обновляет Location.Y операцией -= с static_cast<float>((SelectedDialogues.Num() - 1) * NodeSpacing) / 2.f
73 Цикл — for (int32 Index = 0; Index < SelectedDialogues.Num(); Index++)
75   Объявляет — UDialogueWave* NewDialogue = SelectedDialogues[Index];
76   Если (NewDialogue)
78     Объявляет — USoundNodeDialoguePlayer* DialoguePlayer = SoundCue->ConstructSoundNode<USoundNodeDialoguePlayer>();
80     Вызывает DialoguePlayer->SetDialogueWave(NewDialogue)
82     Если (NewDialogue->ContextMappings.Num() == 1)
84       Записывает в DialoguePlayer->DialogueWaveParameter.Context.Speaker значение NewDialogue->ContextMappings[0].Context.Speaker
85       Записывает в DialoguePlayer->DialogueWaveParameter.Context.Targets значение NewDialogue->ContextMappings[0].Context.Targets
88     Записывает в DialoguePlayer->GraphNode->NodePosX значение Location.X - CastChecked<USoundCueGraphNode>(DialoguePlayer->GetGraphNode())->EstimateNodeWidth()
89     Записывает в DialoguePlayer->GraphNode->NodePosY значение Location.Y + (NodeSpacing * Index)
91     Вызывает OutPlayers.Add(DialoguePlayer)
```

<a id="sym-1004555"></a>

## FSoundCueEditorUtilities::GetBoundsForSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 96 · function

```
bool FSoundCueEditorUtilities::GetBoundsForSelectedNodes(const UEdGraph * Graph,class FSlateRect & Rect,float Padding)
```

AST · строки 96–104

```
98 Объявляет — TSharedPtr<class ISoundCueEditor> SoundCueEditor = GetISoundCueEditorForObject(Graph);
99 Если (SoundCueEditor.IsValid())
101   Возвращает SoundCueEditor->GetBoundsForSelectedNodes(Rect, Padding)
103 Возвращает false
```

<a id="sym-1004556"></a>

## FSoundCueEditorUtilities::GetNumberOfSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 106 · function

```
int32 FSoundCueEditorUtilities::GetNumberOfSelectedNodes(const UEdGraph * Graph)
```

AST · строки 106–114

```
108 Объявляет — TSharedPtr<class ISoundCueEditor> SoundCueEditor = GetISoundCueEditorForObject(Graph);
109 Если (SoundCueEditor.IsValid())
111   Возвращает SoundCueEditor->GetNumberOfSelectedNodes()
113 Возвращает 0
```

<a id="sym-1004557"></a>

## FSoundCueEditorUtilities::GetSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 116 · function

```
TSet<UObject * > FSoundCueEditorUtilities::GetSelectedNodes(const UEdGraph * Graph)
```

AST · строки 116–124

```
118 Объявляет — TSharedPtr<class ISoundCueEditor> SoundCueEditor = GetISoundCueEditorForObject(Graph);
119 Если (SoundCueEditor.IsValid())
121   Возвращает SoundCueEditor->GetSelectedNodes()
123 Возвращает TSet<UObject*>()
```

<a id="sym-1004558"></a>

## FSoundCueEditorUtilities::GetISoundCueEditorForObject

Source/Editor/AudioEditor/Private/SoundCueEditorUtilities.cpp, строка 126 · function

```
TSharedPtr<class ISoundCueEditor> FSoundCueEditorUtilities::GetISoundCueEditorForObject(const UObject * ObjectToFocusOn)
```

AST · строки 126–143

```
128 Вызывает check(ObjectToFocusOn)
131 Объявляет — USoundCue* SoundCue = Cast<const USoundCueGraph>(ObjectToFocusOn)->GetSoundCue();
133 Объявляет — TSharedPtr<ISoundCueEditor> SoundCueEditor;
134 Если (SoundCue != NULL)
136   Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(SoundCue);
137   Если (FoundAssetEditor.IsValid())
139     Записывает в SoundCueEditor значение StaticCastSharedPtr<ISoundCueEditor>(FoundAssetEditor)
142 Возвращает SoundCueEditor
```

<a id="sym-1004559"></a>

## FSoundCueAudioEditor::FSoundCueAudioEditor

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 16 · function

```
FSoundCueAudioEditor::FSoundCueAudioEditor()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1004560"></a>

## FSoundCueAudioEditor::~FSoundCueAudioEditor

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 21 · function

```
FSoundCueAudioEditor::~FSoundCueAudioEditor()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1004561"></a>

## FSoundCueAudioEditor::CreateNewSoundCueGraph

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 25 · function

```
UEdGraph * FSoundCueAudioEditor::CreateNewSoundCueGraph(USoundCue * InSoundCue)
```

AST · строки 25–30

```
27 Объявляет — USoundCueGraph* SoundCueGraph = CastChecked<USoundCueGraph>(FBlueprintEditorUtils::CreateNewGraph(InSoundCue, NAME_None, USoundCueGraph::StaticClass(), USoundCueGraphSchema::StaticClass()));
29 Возвращает SoundCueGraph
```

<a id="sym-1004562"></a>

## FSoundCueAudioEditor::SetupSoundNode

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 32 · function

```
void FSoundCueAudioEditor::SetupSoundNode(UEdGraph * SoundCueGraph,USoundNode * InSoundNode,bool bSelectNewNode)
```

AST · строки 32–38

```
34 Объявляет — FGraphNodeCreator<USoundCueGraphNode> NodeCreator(*SoundCueGraph);
35 Объявляет — USoundCueGraphNode* GraphNode = NodeCreator.CreateNode(bSelectNewNode);
36 Вызывает GraphNode->SetSoundNode(InSoundNode)
37 Вызывает NodeCreator.Finalize()
```

<a id="sym-1004563"></a>

## FSoundCueAudioEditor::LinkGraphNodesFromSoundNodes

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 40 · function

```
void FSoundCueAudioEditor::LinkGraphNodesFromSoundNodes(USoundCue * SoundCue)
```

AST · строки 40–74

```
43 Если (SoundCue->FirstNode != NULL)
46   Объявляет — TArray<USoundCueGraphNode_Root*> RootNodeList;
47   Вызывает SoundCue->SoundCueGraph->GetNodesOfClass<USoundCueGraphNode_Root>(/*out*/ RootNodeList)
48   Вызывает check(RootNodeList.Num() == 1)
50   Вызывает RootNodeList[0]->Pins[0]->BreakAllPinLinks()
51   Вызывает RootNodeList[0]->Pins[0]->MakeLinkTo(CastChecked<USoundCueGraphNode>(SoundCue->FirstNode->GetGraphNode())->GetOutputPin())
54 Цикл — for (TArray<USoundNode*>::TConstIterator It(SoundCue->AllNodes); It; ++It)
56   Объявляет — USoundNode* SoundNode = *It;
57   Если (SoundNode)
59     Объявляет — TArray<UEdGraphPin*> InputPins;
60     Вызывает CastChecked<USoundCueGraphNode>(SoundNode->GetGraphNode())->GetInputPins(/*out*/ InputPins)
61     Вызывает check(InputPins.Num() == SoundNode->ChildNodes.Num())
62     Цикл — for (int32 ChildIndex = 0; ChildIndex < SoundNode->ChildNodes.Num(); ChildIndex++)
64       Объявляет — USoundNode* ChildNode = SoundNode->ChildNodes[ChildIndex];
65       Если (ChildNode)
67         Вызывает InputPins[ChildIndex]->BreakAllPinLinks()
68         Вызывает InputPins[ChildIndex]->MakeLinkTo(CastChecked<USoundCueGraphNode>(ChildNode->GetGraphNode())->GetOutputPin())
```

<a id="sym-1004564"></a>

## FSoundCueAudioEditor::CompileSoundNodesFromGraphNodes

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 76 · function

```
void FSoundCueAudioEditor::CompileSoundNodesFromGraphNodes(USoundCue * SoundCue)
```

AST · строки 76–131

```
79 Объявляет — TArray<USoundNode*> ChildNodes;
80 Объявляет — TArray<UEdGraphPin*> InputPins;
82 Цикл — for (int32 NodeIndex = 0; NodeIndex < SoundCue->SoundCueGraph->Nodes.Num(); ++NodeIndex)
84   Объявляет — USoundCueGraphNode* GraphNode = Cast<USoundCueGraphNode>(SoundCue->SoundCueGraph->Nodes[NodeIndex]);
85   Если (GraphNode && GraphNode->SoundNode)
89     Вызывает GraphNode->GetInputPins(InputPins)
90     Вызывает ChildNodes.Empty()
91     Цикл — for (int32 PinIndex = 0; PinIndex < InputPins.Num(); ++PinIndex)
93       Объявляет — UEdGraphPin* ChildPin = InputPins[PinIndex];
95       Если (ChildPin->LinkedTo.Num() > 0)
97         Объявляет — USoundCueGraphNode* GraphChildNode = CastChecked<USoundCueGraphNode>(ChildPin->LinkedTo[0]->GetOwningNode());
98         Вызывает ChildNodes.Add(GraphChildNode->SoundNode)
100       Иначе
102         Вызывает ChildNodes.AddZeroed()
106     Вызывает GraphNode->SoundNode->SetFlags(RF_Transactional)
107     Вызывает GraphNode->SoundNode->Modify()
108     Вызывает GraphNode->SoundNode->SetChildNodes(ChildNodes)
109     Вызывает GraphNode->SoundNode->PostEditChange()
111   Иначе
114     Объявляет — USoundCueGraphNode_Root* RootNode = Cast<USoundCueGraphNode_Root>(SoundCue->SoundCueGraph->Nodes[NodeIndex]);
115     Если (RootNode)
117       Вызывает SoundCue->Modify()
118       Если (RootNode->Pins[0]->LinkedTo.Num() > 0)
120         Записывает в SoundCue->FirstNode значение CastChecked<USoundCueGraphNode>(RootNode->Pins[0]->LinkedTo[0]->GetOwningNode())->SoundNode
122       Иначе
124         Записывает в SoundCue->FirstNode значение nullptr
126       Вызывает SoundCue->PostEditChange()
```

<a id="sym-1004565"></a>

## FSoundCueAudioEditor::RemoveNullNodes

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 133 · function

```
void FSoundCueAudioEditor::RemoveNullNodes(USoundCue * SoundCue)
```

AST · строки 133–145

```
136 Цикл — for (int32 idx = SoundCue->SoundCueGraph->Nodes.Num() - 1; idx >= 0; --idx)
138   Объявляет — USoundCueGraphNode* Node = Cast<USoundCueGraphNode>(SoundCue->SoundCueGraph->Nodes[idx]);
140   Если (Node && Node->SoundNode == NULL)
142     Вызывает FBlueprintEditorUtils::RemoveNode(NULL, Node, true)
```

<a id="sym-1004566"></a>

## FSoundCueAudioEditor::CreateInputPin

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 147 · function

```
void FSoundCueAudioEditor::CreateInputPin(UEdGraphNode * SoundCueNode)
```

AST · строки 147–150

```
149 Вызывает CastChecked<USoundCueGraphNode>(SoundCueNode)->CreateInputPin()
```

<a id="sym-1004567"></a>

## FSoundCueAudioEditor::RenameNodePins

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 152 · function

```
void FSoundCueAudioEditor::RenameNodePins(USoundNode * SoundNode)
```

AST · строки 152–167

```
154 Объявляет — TArray<class UEdGraphPin*> InputPins;
156 Ветка препроцессора — #if WITH_EDITORONLY_DATA
157   Вызывает CastChecked<USoundCueGraphNode>(SoundNode->GetGraphNode())->GetInputPins(InputPins)
160 Цикл — for (int32 i = 0; i < InputPins.Num(); i++)
162   Если (InputPins[i])
164     Записывает в InputPins[i]->PinName значение *SoundNode->GetInputPinName(i).ToString()
```

<a id="sym-1004568"></a>

## USoundCueGraph::USoundCueGraph

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 171 · function

```
USoundCueGraph::USoundCueGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 171–178

```
172 Инициализирует — : Super(ObjectInitializer)
174 Если (!USoundCue::GetSoundCueAudioEditor().IsValid())
176   Вызывает USoundCue::SetSoundCueAudioEditor(TSharedPtr<ISoundCueAudioEditor>(new FSoundCueAudioEditor()))
```

<a id="sym-1004569"></a>

## USoundCueGraph::GetSoundCue

Source/Editor/AudioEditor/Private/SoundCueGraph.cpp, строка 180 · function

```
USoundCue * USoundCueGraph::GetSoundCue() const
```

AST · строки 180–183

```
182 Возвращает CastChecked<USoundCue>(GetOuter())
```

<a id="sym-1004570"></a>

## FSoundCueGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.cpp, строка 35 · function

```
FConnectionDrawingPolicy * FSoundCueGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 35–42

```
37 Если (Schema->IsA(USoundCueGraphSchema::StaticClass()))
39   Возвращает new FSoundCueGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
41 Возвращает nullptr
```

<a id="sym-1004571"></a>

## FSoundCueGraphConnectionDrawingPolicy::FSoundCueGraphConnectionDrawingPolicy

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.cpp, строка 48 · function

```
FSoundCueGraphConnectionDrawingPolicy::FSoundCueGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 48–62

```
49 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
53 Записывает в ActiveColor значение Settings->TraceAttackColor
54 Записывает в InactiveColor значение Settings->TraceReleaseColor
56 Записывает в ActiveWireThickness значение Settings->TraceAttackWireThickness
57 Записывает в InactiveWireThickness значение Settings->TraceReleaseWireThickness
60 Записывает в ArrowImage значение nullptr
61 Записывает в ArrowRadius значение FVector2D::ZeroVector
```

<a id="sym-1004572"></a>

## FSoundCueGraphConnectionDrawingPolicy::Draw

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.cpp, строка 64 · function

```
void FSoundCueGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & InPinGeometries,FArrangedChildren & ArrangedNodes)
```

AST · строки 64–71

```
67 Вызывает BuildAudioFlowRoadmap()
70 Вызывает FConnectionDrawingPolicy::Draw(InPinGeometries, ArrangedNodes)
```

<a id="sym-1004573"></a>

## FSoundCueGraphConnectionDrawingPolicy::BuildAudioFlowRoadmap

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.cpp, строка 73 · function

```
void FSoundCueGraphConnectionDrawingPolicy::BuildAudioFlowRoadmap()
```

AST · строки 73–148

```
75 Объявляет — UAudioComponent* PreviewAudioComponent = GEditor->GetPreviewAudioComponent();
76 Объявляет — FAudioDevice* AudioDevice = PreviewAudioComponent ? PreviewAudioComponent->GetAudioDevice() : nullptr;
78 Если (AudioDevice)
80   Объявляет — USoundCueGraph* SoundCueGraph = CastChecked<USoundCueGraph>(GraphObj);
81   Объявляет — USoundCue* SoundCue = SoundCueGraph->GetSoundCue();
84   Если (PreviewAudioComponent && PreviewAudioComponent->IsPlaying() && PreviewAudioComponent->Sound == SoundCue)
86     Объявляет — TArray<FWaveInstance*> WaveInstances;
87     Объявляет — const int32 FirstActiveIndex = AudioDevice->GetSortedActiveWaveInstances(WaveInstances, ESortedActiveWaveGetType::QueryOnly);
90     Если (FirstActiveIndex > 0)
92       Вызывает WaveInstances.RemoveAt(0, FirstActiveIndex + 1)
95     Цикл — for (int32 WaveIndex = WaveInstances.Num() - 1; WaveIndex >= 0 ; --WaveIndex)
97       Объявляет — UAudioComponent* WaveInstanceAudioComponent = UAudioComponent::GetAudioComponentFromID(WaveInstances[WaveIndex]->ActiveSound->GetAudioComponentID());
98       Если (WaveInstanceAudioComponent != PreviewAudioComponent)
100         Вызывает WaveInstances.RemoveAtSwap(WaveIndex)
104     Цикл — for (int32 WaveIndex = 0; WaveIndex < WaveInstances.Num(); ++WaveIndex)
106       Объявляет — TArray<USoundNode*> PathToWaveInstance;
107       Если (SoundCue->FindPathToNode(WaveInstances[WaveIndex]->WaveInstanceHash, PathToWaveInstance))
109         Объявляет — TArray<USoundCueGraphNode_Root*> RootNode;
110         Объявляет — TArray<UEdGraphNode*> GraphNodes;
111         Вызывает SoundCueGraph->GetNodesOfClass<USoundCueGraphNode_Root>(RootNode)
112         Вызывает check(RootNode.Num() == 1)
113         Вызывает GraphNodes.Add(RootNode[0])
115         Объявляет — TArray<double> NodeTimes;
116         Вызывает NodeTimes.Add(FApp::GetCurrentTime())
118         Цикл — for (int32 i = 0; i < PathToWaveInstance.Num(); ++i)
120           Объявляет — const double ObservationTime = FApp::GetCurrentTime() + 1.f;
122           Вызывает NodeTimes.Add(ObservationTime)
123           Вызывает GraphNodes.Add(PathToWaveInstance[i]->GraphNode)
127         Цикл — for (int32 i = GraphNodes.Num() - 1; i >= 1; --i)
129           Объявляет — UEdGraphNode* CurNode = GraphNodes[i];
130           Объявляет — double CurNodeTime = NodeTimes[i];
131           Объявляет — UEdGraphNode* NextNode = GraphNodes[i-1];
132           Объявляет — double NextNodeTime = NodeTimes[i-1];
134           Объявляет — FExecPairingMap& Predecessors = PredecessorNodes.FindOrAdd(NextNode);
137           Объявляет — FTimePair& Timings = Predecessors.FindOrAdd(CurNode);
138           Если (Timings.ThisExecTime < NextNodeTime)
140             Записывает в Timings.PredExecTime значение CurNodeTime
141             Записывает в Timings.ThisExecTime значение NextNodeTime
```

<a id="sym-1004574"></a>

## FSoundCueGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.cpp, строка 151 · function

```
void FSoundCueGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 151–190

```
153 Записывает в Params.AssociatedPin1 значение OutputPin
154 Записывает в Params.AssociatedPin2 значение InputPin
157 Вызывает check(OutputPin)
158 Вызывает check(GraphObj)
159 Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
161 Записывает в Params.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
163 Если (InputPin == NULL)
165   Завершает вызов без значения
168 Объявляет — bool bExecuted = false;
171 Если (FExecPairingMap* PredecessorMap = PredecessorNodes.Find(InputPin->GetOwningNode()))
173   Если (FTimePair* Times = PredecessorMap->Find(OutputPin->GetOwningNode()))
175     Записывает в bExecuted значение true
177     Записывает в Params.WireThickness значение ActiveWireThickness
178     Записывает в Params.WireColor значение ActiveColor
180     Записывает в Params.bDrawBubbles значение true
184 Если (!bExecuted)
187   Записывает в Params.WireColor значение InactiveColor
188   Записывает в Params.WireThickness значение InactiveWireThickness
```

<a id="sym-1004575"></a>

## FSoundCueGraphConnectionDrawingPolicyFactory::~FSoundCueGraphConnectionDrawingPolicyFactory

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 25 · prototype

```
FSoundCueGraphConnectionDrawingPolicyFactory::~FSoundCueGraphConnectionDrawingPolicyFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1004576"></a>

## FSoundCueGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 28 · prototype

```
class:FConnectionDrawingPolicy * FSoundCueGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const class UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const class FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004570)

Комментарий исходника

```
FGraphPanelPinConnectionFactory
```

<a id="sym-1004577"></a>

## FSoundCueGraphConnectionDrawingPolicy::FTimePair::FTimePair

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 47 · function

```
FSoundCueGraphConnectionDrawingPolicy::FTimePair::FTimePair()
```

AST · строки 47–51

```
48 Инициализирует — : PredExecTime(0.0) , ThisExecTime(0.0)
50 Пустое тело функции.
```

<a id="sym-1004578"></a>

## FSoundCueGraphConnectionDrawingPolicy::FSoundCueGraphConnectionDrawingPolicy

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 69 · prototype

```
FSoundCueGraphConnectionDrawingPolicy::FSoundCueGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004571)

<a id="sym-1004579"></a>

## FSoundCueGraphConnectionDrawingPolicy::BuildAudioFlowRoadmap

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 71 · prototype

```
void FSoundCueGraphConnectionDrawingPolicy::BuildAudioFlowRoadmap()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004573)

<a id="sym-1004580"></a>

## FSoundCueGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 74 · prototype

```
void FSoundCueGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004574)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-1004581"></a>

## FSoundCueGraphConnectionDrawingPolicy::Draw

Source/Editor/AudioEditor/Private/SoundCueGraphConnectionDrawingPolicy.h, строка 75 · prototype

```
void FSoundCueGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & PinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004572)

<a id="sym-1004582"></a>

## FSoundCueGraphEditorCommands::RegisterCommands

Source/Editor/AudioEditor/Private/SoundCueGraphEditorCommands.cpp, строка 11 · function

```
void FSoundCueGraphEditorCommands::RegisterCommands()
```

AST · строки 11–24

```
13 Вызывает UI_COMMAND(PlayCue, "Play Cue", "Plays the SoundCue", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(PlayNode, "Play Node", "Plays the currently selected node", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(StopCueNode, "Stop", "Stops the currently playing cue/node", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(TogglePlayback, "Toggle Playback", "Plays the SoundCue or stops the currently playing cue/node", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
18 Вызывает UI_COMMAND(BrowserSync, "Sync to Browser", "Selects the SoundWave in the content browser", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(AddInput, "Add Input", "Adds an input to the node", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(DeleteInput, "Delete Input", "Removes an input from the node", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ToggleSolo, "Solo", "Toggles Soloing this cue", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::S))
23 Вызывает UI_COMMAND(ToggleMute, "Mute", "Toggles Muting this cue", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::M))
```

<a id="sym-1004583"></a>

## USoundCueGraphNode::USoundCueGraphNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 37 · function

```
USoundCueGraphNode::USoundCueGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-1004584"></a>

## USoundCueGraphNode::PostLoad

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 42 · function

```
void USoundCueGraphNode::PostLoad()
```

AST · строки 42–69

```
44 Вызывает Super::PostLoad()
47 Если (SoundNode)
49   Записывает в SoundNode->GraphNode значение this
52 Цикл — for (int32 Index = 0; Index < Pins.Num(); ++Index)
54   Объявляет — UEdGraphPin* Pin = Pins[Index];
55   Если (Pin->PinName.IsNone())
58     Если (Pin->Direction == EGPD_Input)
60       Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Input"))
62     Иначе
64       Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Output"))
66     Записывает в Pin->PinFriendlyName значение FText::FromString(TEXT(" "))
```

<a id="sym-1004585"></a>

## USoundCueGraphNode::SetSoundNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 71 · function

```
void USoundCueGraphNode::SetSoundNode(USoundNode * InSoundNode)
```

AST · строки 71–75

```
73 Записывает в SoundNode значение InSoundNode
74 Записывает в InSoundNode->GraphNode значение this
```

<a id="sym-1004586"></a>

## USoundCueGraphNode::CreateInputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 77 · function

```
void USoundCueGraphNode::CreateInputPin()
```

AST · строки 77–86

```
79 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, TEXT("SoundNode"), *SoundNode->GetInputPinName(GetInputCount()).ToString());
80 Если (NewPin->PinName.IsNone())
83   Записывает в NewPin->PinName значение CreateUniquePinName(TEXT("Input"))
84   Записывает в NewPin->PinFriendlyName значение FText::FromString(TEXT(" "))
```

<a id="sym-1004587"></a>

## USoundCueGraphNode::AddInputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 88 · function

```
void USoundCueGraphNode::AddInputPin()
```

AST · строки 88–100

```
90 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "SoundCueEditorAddInput", "Add Sound Cue Input") );
91 Вызывает Modify()
92 Вызывает CreateInputPin()
94 Объявляет — USoundCue* SoundCue = CastChecked<USoundCueGraph>(GetGraph())->GetSoundCue();
95 Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
96 Вызывает SoundCue->MarkPackageDirty()
99 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1004588"></a>

## USoundCueGraphNode::RemoveInputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 102 · function

```
void USoundCueGraphNode::RemoveInputPin(UEdGraphPin * InGraphPin)
```

AST · строки 102–129

```
104 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "SoundCueEditorDeleteInput", "Delete Sound Cue Input") );
105 Вызывает Modify()
107 Объявляет — TArray<class UEdGraphPin*> InputPins;
108 Вызывает GetInputPins(InputPins)
110 Цикл — for (int32 InputIndex = 0; InputIndex < InputPins.Num(); InputIndex++)
112   Если (InGraphPin == InputPins[InputIndex])
114     Вызывает InGraphPin->MarkAsGarbage()
115     Вызывает Pins.Remove(InGraphPin)
117     Вызывает SoundNode->Modify()
118     Вызывает SoundNode->RemoveChildNode(InputIndex)
119     Выходит из ближайшего цикла или switch — break;
123 Объявляет — USoundCue* SoundCue = CastChecked<USoundCueGraph>(GetGraph())->GetSoundCue();
124 Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
125 Вызывает SoundCue->MarkPackageDirty()
128 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-1004589"></a>

## USoundCueGraphNode::EstimateNodeWidth

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 131 · function

```
int32 USoundCueGraphNode::EstimateNodeWidth() const
```

AST · строки 131–144

```
133 Объявляет — const int32 EstimatedCharWidth = 6;
134 Объявляет — FString NodeTitle = GetNodeTitle(ENodeTitleType::FullTitle).ToString();
135 Объявляет — UFont* Font = GetDefault<UEditorEngine>()->EditorFont;
136 Объявляет — int32 Result = NodeTitle.Len()*EstimatedCharWidth;
138 Если (Font)
140   Записывает в Result значение Font->GetStringSize(*NodeTitle)
143 Возвращает Result
```

<a id="sym-1004590"></a>

## USoundCueGraphNode::CanAddInputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 146 · function

```
bool USoundCueGraphNode::CanAddInputPin() const
```

AST · строки 146–157

```
148 Если (SoundNode)
151   Возвращает SoundNode->ChildNodes.Num() < SoundNode->GetMaxChildNodes()
153 Иначе
155   Возвращает false
```

<a id="sym-1004591"></a>

## USoundCueGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 159 · function

```
FText USoundCueGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 159–169

```
161 Если (SoundNode)
163   Возвращает SoundNode->GetTitle()
165 Иначе
167   Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1004592"></a>

## USoundCueGraphNode::PrepareForCopying

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 171 · function

```
void USoundCueGraphNode::PrepareForCopying()
```

AST · строки 171–178

```
173 Если (SoundNode)
176   Вызывает SoundNode->Rename(NULL, this, REN_DontCreateRedirectors)
```

<a id="sym-1004593"></a>

## USoundCueGraphNode::PostCopyNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 180 · function

```
void USoundCueGraphNode::PostCopyNode()
```

Передаёт управление ResetSoundNodeOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–184

```
183 Вызывает ResetSoundNodeOwner()
```

<a id="sym-1004594"></a>

## USoundCueGraphNode::PostEditImport

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 186 · function

```
void USoundCueGraphNode::PostEditImport()
```

Передаёт управление ResetSoundNodeOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–190

```
189 Вызывает ResetSoundNodeOwner()
```

<a id="sym-1004595"></a>

## USoundCueGraphNode::PostDuplicate

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 192 · function

```
void USoundCueGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 192–200

```
194 Вызывает Super::PostDuplicate(bDuplicateForPIE)
196 Если (!bDuplicateForPIE)
198   Вызывает CreateNewGuid()
```

<a id="sym-1004596"></a>

## USoundCueGraphNode::ResetSoundNodeOwner

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 202 · function

```
void USoundCueGraphNode::ResetSoundNodeOwner()
```

AST · строки 202–217

```
204 Если (SoundNode)
206   Объявляет — USoundCue* SoundCue = CastChecked<USoundCueGraph>(GetGraph())->GetSoundCue();
208   Если (SoundNode->GetOuter() != SoundCue)
211     Вызывает SoundNode->Rename(NULL, SoundCue, REN_DontCreateRedirectors)
215   Записывает в SoundNode->GraphNode значение this
```

<a id="sym-1004597"></a>

## USoundCueGraphNode::CreateInputPins

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 219 · function

```
void USoundCueGraphNode::CreateInputPins()
```

AST · строки 219–228

```
221 Если (SoundNode)
223   Цикл — for (int32 ChildIndex = 0; ChildIndex < SoundNode->ChildNodes.Num(); ++ChildIndex)
225     Вызывает CreateInputPin()
```

<a id="sym-1004598"></a>

## USoundCueGraphNode::GetNodeContextMenuActions

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 230 · function

```
void USoundCueGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 230–293

```
232 Если (Context->Pin)
235   Если (Context->Pin->Direction == EGPD_Input && SoundNode->ChildNodes.Num() > SoundNode->GetMinChildNodes())
237     Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphDeleteInput");
238     Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().DeleteInput)
241 Иначе
241   Если (Context->Node)
244     Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphNodeAlignment");
245     Вызывает Section.AddSubMenu("Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* SubMenu) { { FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
267     Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphNodeEdit");
268     Вызывает Section.AddMenuEntry( FGenericCommands::Get().Delete )
269     Вызывает Section.AddMenuEntry( FGenericCommands::Get().Cut )
270     Вызывает Section.AddMenuEntry( FGenericCommands::Get().Copy )
271     Вызывает Section.AddMenuEntry( FGenericCommands::Get().Duplicate )
275     Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphNodeAddPlaySync");
276     Если (CanAddInputPin())
278       Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().AddInput)
281     Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().PlayNode)
283     Если ( Cast<USoundNodeWavePlayer>(SoundNode) )
285       Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().BrowserSync)
287     Иначе
287       Если (Cast<USoundNodeDialoguePlayer>(SoundNode))
289         Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().BrowserSync)
```

<a id="sym-1004599"></a>

## USoundCueGraphNode::GetNodeContextMenuActions::__anon291118fc0102

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 246 · function

```
USoundCueGraphNode::GetNodeContextMenuActions::__anon291118fc0102(UToolMenu* SubMenu)
```

Лямбда AST · строки 246–263

```
245 Захват лямбды — []
248 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
249 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
250 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
251 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
252 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
253 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
254 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
255 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
259 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
260 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
261 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-1004600"></a>

## USoundCueGraphNode::GetTooltipText

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 295 · function

```
FText USoundCueGraphNode::GetTooltipText() const
```

AST · строки 295–307

```
297 Объявляет — FText Tooltip;
298 Если (SoundNode)
300   Записывает в Tooltip значение SoundNode->GetClass()->GetToolTipText()
302 Если (Tooltip.IsEmpty())
304   Записывает в Tooltip значение GetNodeTitle(ENodeTitleType::ListView)
306 Возвращает Tooltip
```

<a id="sym-1004601"></a>

## USoundCueGraphNode::GetDocumentationExcerptName

Source/Editor/AudioEditor/Private/SoundCueGraphNode.cpp, строка 309 · function

```
FString USoundCueGraphNode::GetDocumentationExcerptName() const
```

AST · строки 309–315

```
313 Объявляет — UClass* MyClass = (SoundNode != NULL) ? SoundNode->GetClass() : this->GetClass();
314 Возвращает FString::Printf(TEXT("%s%s"), MyClass->GetPrefixCPP(), *MyClass->GetName())
```

<a id="sym-1004602"></a>

## FSoundCueGraphNodeFactory::CreateNode

Source/Editor/AudioEditor/Private/SoundCueGraphNodeFactory.h, строка 18 · function

```
TSharedPtr<class SGraphNode> FSoundCueGraphNodeFactory::CreateNode(class UEdGraphNode * InNode) const
```

AST · строки 18–32

```
20 Если (USoundCueGraphNode_Base* BaseSoundNode = Cast<USoundCueGraphNode_Base>(InNode))
22   Если (USoundCueGraphNode_Root* RootSoundNode = Cast<USoundCueGraphNode_Root>(InNode))
24     Возвращает SNew(SGraphNodeSoundResult, RootSoundNode)
26   Иначе
26     Если (USoundCueGraphNode* SoundNode = Cast<USoundCueGraphNode>(InNode))
28       Возвращает SNew(SGraphNodeSoundBase, SoundNode)
31 Возвращает nullptr
```

<a id="sym-1004603"></a>

## USoundCueGraphNode_Base::USoundCueGraphNode_Base

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 22 · function

```
USoundCueGraphNode_Base::USoundCueGraphNode_Base(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-1004604"></a>

## USoundCueGraphNode_Base::GetOutputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 27 · function

```
UEdGraphPin * USoundCueGraphNode_Base::GetOutputPin()
```

AST · строки 27–42

```
29 Объявляет — UEdGraphPin* OutputPin = NULL;
31 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
33   Если (Pins[PinIndex]->Direction == EGPD_Output)
36     Вызывает check(OutputPin == NULL)
37     Записывает в OutputPin значение Pins[PinIndex]
41 Возвращает OutputPin
```

<a id="sym-1004605"></a>

## USoundCueGraphNode_Base::GetInputPins

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 44 · function

```
void USoundCueGraphNode_Base::GetInputPins(TArray<class UEdGraphPin * > & OutInputPins)
```

AST · строки 44–55

```
46 Вызывает OutInputPins.Empty()
48 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
50   Если (Pins[PinIndex]->Direction == EGPD_Input)
52     Вызывает OutInputPins.Add(Pins[PinIndex])
```

<a id="sym-1004606"></a>

## USoundCueGraphNode_Base::GetInputPin

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 57 · function

```
UEdGraphPin * USoundCueGraphNode_Base::GetInputPin(int32 InputIndex)
```

AST · строки 57–77

```
59 Вызывает check(InputIndex >= 0 && InputIndex < GetInputCount())
61 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
63   Если (Pins[PinIndex]->Direction == EGPD_Input)
65     Если (InputIndex == FoundInputs)
67       Возвращает Pins[PinIndex]
69     Иначе
71       Операция — FoundInputs++
76 Возвращает NULL
```

<a id="sym-1004607"></a>

## USoundCueGraphNode_Base::GetInputCount

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 79 · function

```
int32 USoundCueGraphNode_Base::GetInputCount() const
```

AST · строки 79–92

```
81 Объявляет — int32 InputCount = 0;
83 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
85   Если (Pins[PinIndex]->Direction == EGPD_Input)
87     Операция — InputCount++
91 Возвращает InputCount
```

<a id="sym-1004608"></a>

## USoundCueGraphNode_Base::InsertNewNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 94 · function

```
void USoundCueGraphNode_Base::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

AST · строки 94–125

```
96 Объявляет — const USoundCueGraphSchema* Schema = CastChecked<USoundCueGraphSchema>(GetSchema());
99 Объявляет — UEdGraphPin* OldLinkedPin = FromPin->LinkedTo[0];
100 Вызывает check(OldLinkedPin)
102 Вызывает FromPin->BreakAllPinLinks()
105 Цикл — for (int32 OutpinPinIdx=0; OutpinPinIdx<Pins.Num(); OutpinPinIdx++)
107   Объявляет — UEdGraphPin* OutputExecPin = Pins[OutpinPinIdx];
108   Вызывает check(OutputExecPin)
109   Если (ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE == Schema->CanCreateConnection(OldLinkedPin, OutputExecPin).Response)
111     Если (Schema->TryCreateConnection(OldLinkedPin, OutputExecPin))
113       Вызывает OutNodeList.Add(OldLinkedPin->GetOwningNode())
114       Вызывает OutNodeList.Add(this)
116     Выходит из ближайшего цикла или switch — break;
120 Если (Schema->TryCreateConnection(FromPin, NewLinkPin))
122   Вызывает OutNodeList.Add(FromPin->GetOwningNode())
123   Вызывает OutNodeList.Add(this)
```

<a id="sym-1004609"></a>

## USoundCueGraphNode_Base::AllocateDefaultPins

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 127 · function

```
void USoundCueGraphNode_Base::AllocateDefaultPins()
```

AST · строки 127–137

```
129 Вызывает check(Pins.Num() == 0)
131 Вызывает CreateInputPins()
133 Если (!IsRootNode())
135   Вызывает CreatePin(EGPD_Output, TEXT("SoundNode"), TEXT("Output"))
```

<a id="sym-1004610"></a>

## USoundCueGraphNode_Base::ReconstructNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 139 · function

```
void USoundCueGraphNode_Base::ReconstructNode()
```

AST · строки 139–193

```
142 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
144   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
145   Объявляет — TArray<class UEdGraphPin*>& LinkedToRef = Pin->LinkedTo;
146   Цикл — for (int32 LinkIdx=0; LinkIdx < LinkedToRef.Num(); LinkIdx++)
148     Объявляет — UEdGraphPin* OtherPin = LinkedToRef[LinkIdx];
150     Если (!OtherPin->GetOwningNode()->Pins.Contains(OtherPin))
152       Вызывает Pin->LinkedTo.Remove(OtherPin)
158 Объявляет — TArray<UEdGraphPin*> OldInputPins;
159 Вызывает GetInputPins(OldInputPins)
160 Объявляет — UEdGraphPin* OldOutputPin = GetOutputPin();
163 Объявляет — TArray<UEdGraphPin*> OldPins(Pins);
164 Вызывает Pins.Reset()
167 Вызывает AllocateDefaultPins()
170 Объявляет — TArray<UEdGraphPin*> NewInputPins;
171 Вызывает GetInputPins(NewInputPins)
172 Объявляет — UEdGraphPin* NewOutputPin = GetOutputPin();
174 Цикл — for (int32 PinIndex = 0; PinIndex < OldInputPins.Num(); PinIndex++)
176   Если (PinIndex < NewInputPins.Num())
178     Вызывает NewInputPins[PinIndex]->MovePersistentDataFromOldPin(*OldInputPins[PinIndex])
182 Если (OldOutputPin)
184   Вызывает NewOutputPin->MovePersistentDataFromOldPin(*OldOutputPin)
188 Перебор — for (UEdGraphPin* OldPin : OldPins)
190   Вызывает OldPin->Modify()
191   Вызывает UEdGraphNode::DestroyPin(OldPin)
```

<a id="sym-1004611"></a>

## USoundCueGraphNode_Base::AutowireNewNode

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 195 · function

```
void USoundCueGraphNode_Base::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 195–232

```
197 Если (FromPin != NULL)
199   Объявляет — const USoundCueGraphSchema* Schema = CastChecked<USoundCueGraphSchema>(GetSchema());
201   Объявляет — TSet<UEdGraphNode*> NodeList;
204   Цикл — for (int32 i=0; i<Pins.Num(); i++)
206     Объявляет — UEdGraphPin* Pin = Pins[i];
207     Вызывает check(Pin)
208     Объявляет — FPinConnectionResponse Response = Schema->CanCreateConnection(FromPin, Pin);
209     Если (ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE == Response.Response)
211       Если (Schema->TryCreateConnection(FromPin, Pin))
213         Вызывает NodeList.Add(FromPin->GetOwningNode())
214         Вызывает NodeList.Add(this)
216       Выходит из ближайшего цикла или switch — break;
218     Иначе
218       Если (ECanCreateConnectionResponse::CONNECT_RESPONSE_BREAK_OTHERS_A == Response.Response)
220         Вызывает InsertNewNode(FromPin, Pin, NodeList)
221         Выходит из ближайшего цикла или switch — break;
226   Цикл — for (auto It = NodeList.CreateConstIterator(); It; ++It)
228     Объявляет — UEdGraphNode* Node = (*It);
229     Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-1004612"></a>

## USoundCueGraphNode_Base::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 234 · function

```
bool USoundCueGraphNode_Base::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 234–237

```
236 Возвращает Schema->IsA(USoundCueGraphSchema::StaticClass())
```

<a id="sym-1004613"></a>

## USoundCueGraphNode_Base::GetDocumentationLink

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Base.cpp, строка 239 · function

```
FString USoundCueGraphNode_Base::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/SoundCue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает TEXT("Shared/GraphNodes/SoundCue")
```

<a id="sym-1004614"></a>

## USoundCueGraphNode_Root::USoundCueGraphNode_Root

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 25 · function

```
USoundCueGraphNode_Root::USoundCueGraphNode_Root(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1004615"></a>

## USoundCueGraphNode_Root::GetNodeTitleColor

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 30 · function

```
FLinearColor USoundCueGraphNode_Root::GetNodeTitleColor() const
```

AST · строки 30–33

```
32 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-1004616"></a>

## USoundCueGraphNode_Root::GetNodeTitle

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 35 · function

```
FText USoundCueGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "RootTitle", "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("RootTitle", "Output")
```

<a id="sym-1004617"></a>

## USoundCueGraphNode_Root::GetTooltipText

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 40 · function

```
FText USoundCueGraphNode_Root::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RootToolTip", "Wire the final Sound Node into this node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("RootToolTip", "Wire the final Sound Node into this node")
```

<a id="sym-1004618"></a>

## USoundCueGraphNode_Root::CreateInputPins

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 45 · function

```
void USoundCueGraphNode_Root::CreateInputPins()
```

AST · строки 45–48

```
47 Вызывает CreatePin(EGPD_Input, TEXT("SoundNode"), TEXT("Root"), NAME_None)
```

<a id="sym-1004619"></a>

## USoundCueGraphNode_Root::GetNodeContextMenuActions

Source/Editor/AudioEditor/Private/SoundCueGraphNode_Root.cpp, строка 50 · function

```
void USoundCueGraphNode_Root::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 50–62

```
52 Если (Context->Pin)
55 Иначе
55   Если (Context->Node)
58     Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphNodePlay");
59     Вызывает Section.AddMenuEntry(FSoundCueGraphEditorCommands::Get().PlayNode)
```

<a id="sym-1004620"></a>

## FSoundCueGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 54 · function

```
UEdGraphNode * FSoundCueGraphSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 54–86

```
56 Вызывает check(SoundNodeClass)
58 Объявляет — USoundCue* SoundCue = CastChecked<USoundCueGraph>(ParentGraph)->GetSoundCue();
59 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SoundCueEditorNewSoundNode", "Sound Cue Editor: New Sound Node") );
60 Вызывает ParentGraph->Modify()
61 Вызывает SoundCue->Modify()
63 Объявляет — USoundNode* NewNode = SoundCue->ConstructSoundNode<USoundNode>(SoundNodeClass, bSelectNewNode);
66 Если (NewNode->GetMaxChildNodes() > 0 && NewNode->ChildNodes.Num() == 0)
68   Вызывает NewNode->CreateStartingConnectors()
72 Если (FromPin == NULL || FromPin->Direction == EGPD_Input)
74   Вызывает ConnectToSelectedNodes(NewNode, ParentGraph)
77 Записывает в NewNode->GraphNode->NodePosX значение Location.X
78 Записывает в NewNode->GraphNode->NodePosY значение Location.Y
80 Вызывает NewNode->GraphNode->AutowireNewNode(FromPin)
82 Вызывает SoundCue->PostEditChange()
83 Вызывает SoundCue->MarkPackageDirty()
85 Возвращает NewNode->GraphNode
```

<a id="sym-1004621"></a>

## FSoundCueGraphSchemaAction_NewNode::ConnectToSelectedNodes

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 88 · function

```
void FSoundCueGraphSchemaAction_NewNode::ConnectToSelectedNodes(USoundNode * NewNode,class UEdGraph * ParentGraph) const
```

AST · строки 88–124

```
91 Если (NewNode->GetMaxChildNodes() > 1)
93   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FSoundCueEditorUtilities::GetSelectedNodes(ParentGraph);
95   Объявляет — TArray<USoundNode*> SortedNodes;
96   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
98     Объявляет — USoundCueGraphNode* SelectedNode = Cast<USoundCueGraphNode>(*NodeIt);
100     Если (SelectedNode)
103       Объявляет — bool bInserted = false;
104       Цикл — for (int32 Index = 0; Index < SortedNodes.Num(); ++Index)
106         Если (SortedNodes[Index]->GraphNode->NodePosY > SelectedNode->NodePosY)
108           Вызывает SortedNodes.Insert(SelectedNode->SoundNode, Index)
109           Записывает в bInserted значение true
110           Выходит из ближайшего цикла или switch — break;
113       Если (!bInserted)
115         Вызывает SortedNodes.Add(SelectedNode->SoundNode)
119   Если (SortedNodes.Num() > 1)
121     Вызывает CastChecked<USoundCueGraphSchema>(NewNode->GraphNode->GetSchema())->TryConnectNodes(SortedNodes, NewNode)
```

<a id="sym-1004622"></a>

## FSoundCueGraphSchemaAction_NewFromSelected::PerformAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 129 · function

```
UEdGraphNode * FSoundCueGraphSchemaAction_NewFromSelected::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 129–192

```
131 Объявляет — USoundCue* SoundCue = CastChecked<USoundCueGraph>(ParentGraph)->GetSoundCue();
132 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SoundCueEditorNewFromSelection", "Sound Cue Editor: New From Selection") );
133 Вызывает ParentGraph->Modify()
134 Вызывает SoundCue->Modify()
136 Объявляет — UEdGraphNode* CreatedNode = NULL;
138 Объявляет — FDeprecateSlateVector2D WaveStartLocation = Location;
140 Если (SoundNodeClass)
143   Обновляет WaveStartLocation.X операцией -= с 200.0f
146 Объявляет — TArray<USoundWave*> SelectedWaves;
147 Объявляет — TArray<UDialogueWave*> SelectedDialogues;
148 Объявляет — TArray<USoundNode*> CreatedPlayers;
150 Вызывает GEditor->GetSelectedObjects()->GetSelectedObjects<USoundWave>(SelectedWaves)
151 Вызывает GEditor->GetSelectedObjects()->GetSelectedObjects<UDialogueWave>(SelectedDialogues)
153 Вызывает FSoundCueEditorUtilities::CreateWaveContainers(SelectedWaves, SoundCue, CreatedPlayers, WaveStartLocation)
154 Вызывает FSoundCueEditorUtilities::CreateDialogueContainers(SelectedDialogues, SoundCue, CreatedPlayers, WaveStartLocation)
156 Если (SoundNodeClass)
158   Объявляет — USoundNode* NewNode = SoundCue->ConstructSoundNode<USoundNode>(SoundNodeClass, bSelectNewNode);
159   Объявляет — UEdGraphNode* NewGraphNode = NewNode->GraphNode;
160   Объявляет — const USoundCueGraphSchema* NewSchema = CastChecked<USoundCueGraphSchema>(NewGraphNode->GetSchema());
163   Если (NewNode->GetMaxChildNodes() > 0 && NewNode->ChildNodes.Num() == 0)
165     Вызывает NewNode->CreateStartingConnectors()
168   Вызывает NewSchema->TryConnectNodes(CreatedPlayers, NewNode)
170   Записывает в NewGraphNode->NodePosX значение Location.X
171   Записывает в NewGraphNode->NodePosY значение Location.Y
173   Записывает в CreatedNode значение NewNode->GraphNode
175 Иначе
177   Если (CreatedPlayers.Num() > 0)
179     Записывает в CreatedNode значение CreatedPlayers[0]->GraphNode
183 Если (CreatedNode)
185   Вызывает CreatedNode->AutowireNewNode(FromPin)
188 Вызывает SoundCue->PostEditChange()
189 Вызывает SoundCue->MarkPackageDirty()
191 Возвращает CreatedNode
```

<a id="sym-1004623"></a>

## FSoundCueGraphSchemaAction_NewComment::PerformAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 197 · function

```
UEdGraphNode * FSoundCueGraphSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 197–213

```
200 Объявляет — UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>();
202 Объявляет — FVector2f SpawnLocation = Location;
204 Объявляет — FSlateRect Bounds;
205 Если (FSoundCueEditorUtilities::GetBoundsForSelectedNodes(ParentGraph, Bounds, 50.0f))
207   Вызывает CommentTemplate->SetBounds(Bounds)
208   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
209   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
212 Возвращает FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation)
```

<a id="sym-1004624"></a>

## FSoundCueGraphSchemaAction_Paste::PerformAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 218 · function

```
UEdGraphNode * FSoundCueGraphSchemaAction_Paste::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 218–222

```
220 Вызывает FSoundCueEditorUtilities::PasteNodesHere(ParentGraph, FDeprecateSlateVector2D(Location))
221 Возвращает NULL
```

<a id="sym-1004625"></a>

## USoundCueGraphSchema::USoundCueGraphSchema

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 227 · function

```
USoundCueGraphSchema::USoundCueGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 227–230

```
228 Инициализирует — : Super(ObjectInitializer)
229 Пустое тело функции.
```

<a id="sym-1004626"></a>

## USoundCueGraphSchema::UpdateSoundNodeList

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 232 · function

```
void USoundCueGraphSchema::UpdateSoundNodeList(const SSoundCuePalette::FSoundNodeFilterData & FilterData)
```

AST · строки 232–251

```
234 Вызывает check(FilterData.InitOptions.IsValid())
235 Вызывает check(FilterData.ClassFilter.IsValid())
236 Вызывает check(FilterData.FilterFuncs.IsValid())
238 Вызывает AllowedSoundNodes.Empty()
239 Объявляет — TArray<UClass*> SoundNodeClasses;
240 Вызывает GetDerivedClasses(USoundNode::StaticClass(), SoundNodeClasses, true)
241 Вызывает SoundNodeClasses.Sort()
243 Перебор — for(TSubclassOf<USoundNode> SoundNodeClass : SoundNodeClasses)
245   Если (!SoundNodeClass->HasAnyClassFlags(CLASS_Abstract) && FilterData.ClassFilter->IsClassAllowed(*FilterData.InitOptions, SoundNodeClass, FilterData.FilterFuncs.ToSharedRef()))
248     Вызывает AllowedSoundNodes.Add(SoundNodeClass)
```

<a id="sym-1004627"></a>

## USoundCueGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 253 · function

```
bool USoundCueGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 253–276

```
255 Объявляет — USoundCueGraphNode* InputNode = Cast<USoundCueGraphNode>(InputPin->GetOwningNode());
257 Если (InputNode)
260   Объявляет — USoundCueGraphNode* OutputNode = CastChecked<USoundCueGraphNode>(OutputPin->GetOwningNode());
262   Если (OutputNode->SoundNode)
266     Объявляет — TArray<USoundNode*> Nodes;
267     Вызывает OutputNode->SoundNode->GetAllNodes(Nodes)
270     Возвращает Nodes.Contains(InputNode->SoundNode)
275 Возвращает false
```

<a id="sym-1004628"></a>

## USoundCueGraphSchema::GetPaletteActions

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 278 · function

```
void USoundCueGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

AST · строки 278–282

```
280 Вызывает GetAllSoundNodeActions(ActionMenuBuilder, false)
281 Вызывает GetCommentAction(ActionMenuBuilder)
```

<a id="sym-1004629"></a>

## USoundCueGraphSchema::TryConnectNodes

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 284 · function

```
void USoundCueGraphSchema::TryConnectNodes(const TArray<USoundNode * > & OutputNodes,USoundNode * InputNode) const
```

AST · строки 284–298

```
286 Цикл — for (int32 Index = 0; Index < OutputNodes.Num(); Index++)
288   Если ( Index < InputNode->GetMaxChildNodes() )
290     Объявляет — USoundCueGraphNode* GraphNode = CastChecked<USoundCueGraphNode>(InputNode->GetGraphNode());
291     Если (Index >= GraphNode->GetInputCount())
293       Вызывает GraphNode->CreateInputPin()
295     Вызывает TryCreateConnection(GraphNode->GetInputPin(Index), CastChecked<USoundCueGraphNode>(OutputNodes[Index]->GetGraphNode())->GetOutputPin() )
```

<a id="sym-1004630"></a>

## USoundCueGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 300 · function

```
void USoundCueGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 300–311

```
302 Вызывает GetAllSoundNodeActions(ContextMenuBuilder, true)
304 Вызывает GetCommentAction(ContextMenuBuilder, ContextMenuBuilder.CurrentGraph)
306 Если (!ContextMenuBuilder.FromPin && FSoundCueEditorUtilities::CanPasteNodes(ContextMenuBuilder.CurrentGraph))
308   Объявляет — TSharedPtr<FSoundCueGraphSchemaAction_Paste> NewAction( new FSoundCueGraphSchemaAction_Paste(FText::GetEmpty(), LOCTEXT("PasteHereAction", "Paste here"), FText::GetEmpty(), 0) );
309   Вызывает ContextMenuBuilder.AddAction( NewAction )
```

<a id="sym-1004631"></a>

## USoundCueGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 313 · function

```
void USoundCueGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 313–325

```
315 Если (Context->Node)
317   Объявляет — const USoundCueGraphNode* SoundGraphNode = Cast<const USoundCueGraphNode>(Context->Node);
319   Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundCueGraphSchemaNodeActions", LOCTEXT("NodeActionsMenuHeader", "Node Actions"));
320   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
324 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-1004632"></a>

## USoundCueGraphSchema::CreateDefaultNodesForGraph

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 327 · function

```
void USoundCueGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 327–337

```
329 Объявляет — const int32 RootNodeHeightOffset = -58;
332 Объявляет — FGraphNodeCreator<USoundCueGraphNode_Root> NodeCreator(Graph);
333 Объявляет — USoundCueGraphNode_Root* ResultRootNode = NodeCreator.CreateNode();
334 Записывает в ResultRootNode->NodePosY значение RootNodeHeightOffset
335 Вызывает NodeCreator.Finalize()
336 Вызывает SetNodeMetaData(ResultRootNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-1004633"></a>

## USoundCueGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 339 · function

```
const FPinConnectionResponse USoundCueGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 339–377

```
342 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
344   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
348 Объявляет — const UEdGraphPin* InputPin = NULL;
349 Объявляет — const UEdGraphPin* OutputPin = NULL;
351 Если (!CategorizePinsByDirection(PinA, PinB, /*out*/ InputPin, /*out*/ OutputPin))
353   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatible", "Directions are not compatible"))
356 Если (ConnectionCausesLoop(InputPin, OutputPin))
358   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop"))
362 Если (InputPin->LinkedTo.Num() > 0)
364   Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
365   Если (InputPin == PinA)
367     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
369   Иначе
371     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
373   Возвращает FPinConnectionResponse(ReplyBreakOutputs, LOCTEXT("ConnectionReplace", "Replace existing connections"))
376 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-1004634"></a>

## USoundCueGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 379 · function

```
bool USoundCueGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 379–389

```
381 Объявляет — bool bModified = UEdGraphSchema::TryCreateConnection(PinA, PinB);
383 Если (bModified)
385   Вызывает CastChecked<USoundCueGraph>(PinA->GetOwningNode()->GetGraph())->GetSoundCue()->CompileSoundNodesFromGraphNodes()
388 Возвращает bModified
```

<a id="sym-1004635"></a>

## USoundCueGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 391 · function

```
bool USoundCueGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 391–394

```
393 Возвращает true
```

<a id="sym-1004636"></a>

## USoundCueGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 396 · function

```
FLinearColor USoundCueGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 396–399

```
398 Возвращает FLinearColor::White
```

<a id="sym-1004637"></a>

## USoundCueGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 401 · function

```
void USoundCueGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 401–406

```
403 Вызывает Super::BreakNodeLinks(TargetNode)
405 Вызывает CastChecked<USoundCueGraph>(TargetNode.GetGraph())->GetSoundCue()->CompileSoundNodesFromGraphNodes()
```

<a id="sym-1004638"></a>

## USoundCueGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 408 · function

```
void USoundCueGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 408–419

```
410 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakPinLinks", "Break Pin Links") );
412 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
415 Если (bSendsNodeNotifcation)
417   Вызывает CastChecked<USoundCueGraph>(TargetPin.GetOwningNode()->GetGraph())->GetSoundCue()->CompileSoundNodesFromGraphNodes()
```

<a id="sym-1004639"></a>

## USoundCueGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 421 · function

```
void USoundCueGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 421–451

```
423 Вызывает OutTooltipText.Reset()
424 Записывает в OutOkIcon значение false
426 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
427 Перебор — for (const FAssetData& AssetData : Assets)
429   Объявляет — const UObject* Asset = AssetData.GetAsset();
431   Если (Cast<const USoundWave>(Asset) != nullptr || Cast<const UDialogueWave>(Asset) != nullptr)
433     Если (AssetReferenceFilter)
435       Объявляет — FText FailureReason;
436       Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
438         Если (OutTooltipText.IsEmpty())
440           Записывает в OutTooltipText значение FailureReason.ToString()
442         Переходит к следующей итерации — continue;
446     Вызывает OutTooltipText.Reset()
447     Записывает в OutOkIcon значение true
448     Завершает вызов без значения
```

<a id="sym-1004640"></a>

## USoundCueGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 453 · function

```
void USoundCueGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 453–512

```
455 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
459 Объявляет — TArray<USoundWave*> Waves;
460 Перебор — for (const FAssetData& AssetData : Assets)
462   Объявляет — USoundWave* SoundWave = Cast<USoundWave>(AssetData.GetAsset());
463   Если (SoundWave)
465     Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(AssetData))
467       Вызывает Waves.Add(SoundWave)
472 Если (Waves.Num() > 0)
474   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SoundCueEditorDropWave", "Sound Cue Editor: Drag and Drop Sound Wave") );
476   Объявляет — USoundCueGraph* SoundCueGraph = CastChecked<USoundCueGraph>(Graph);
477   Объявляет — USoundCue* SoundCue = SoundCueGraph->GetSoundCue();
479   Вызывает SoundCueGraph->Modify()
481   Объявляет — TArray<USoundNode*> CreatedPlayers;
482   Вызывает FSoundCueEditorUtilities::CreateWaveContainers(Waves, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
487 Объявляет — TArray<UDialogueWave*> Dialogues;
488 Перебор — for (const FAssetData& AssetData : Assets)
490   Объявляет — UDialogueWave* DialogueWave = Cast<UDialogueWave>(AssetData.GetAsset());
491   Если (DialogueWave)
493     Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(AssetData))
495       Вызывает Dialogues.Add(DialogueWave)
500 Если (Dialogues.Num() > 0)
502   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SoundCueEditorDropDialogue", "Sound Cue Editor: Drag and Drop Dialogue Wave"));
504   Объявляет — USoundCueGraph* SoundCueGraph = CastChecked<USoundCueGraph>(Graph);
505   Объявляет — USoundCue* SoundCue = SoundCueGraph->GetSoundCue();
507   Вызывает SoundCueGraph->Modify()
509   Объявляет — TArray<USoundNode*> CreatedPlayers;
510   Вызывает FSoundCueEditorUtilities::CreateDialogueContainers(Dialogues, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
```

<a id="sym-1004641"></a>

## USoundCueGraphSchema::DroppedAssetsOnNode

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 514 · function

```
void USoundCueGraphSchema::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 514–626

```
517 Если (!Node->IsA<USoundCueGraphNode>())
519   Завершает вызов без значения
522 Объявляет — USoundCueGraphNode* SoundCueGraphNode = CastChecked<USoundCueGraphNode>(Node);
523 Объявляет — USoundCueGraph* SoundCueGraph = CastChecked<USoundCueGraph>(Node->GetGraph());
524 Объявляет — USoundCue* SoundCue = SoundCueGraph->GetSoundCue();
526 Объявляет — TArray<USoundWave*> Waves;
527 Объявляет — TArray<UDialogueWave*> Dialogues;
528 Цикл — for (int32 AssetIdx = 0; AssetIdx < Assets.Num(); ++AssetIdx)
530   Объявляет — USoundWave* SoundWav = Cast<USoundWave>(Assets[AssetIdx].GetAsset());
531   Если (SoundWav)
533     Вызывает Waves.Add(SoundWav)
535   Иначе
537     Объявляет — UDialogueWave* Dialogue = Cast<UDialogueWave>(Assets[AssetIdx].GetAsset());
538     Если (Dialogue)
540       Вызывает Dialogues.Add(Dialogue)
545 Объявляет — USoundNodeWavePlayer* SoundNodeWavePlayer = Cast<USoundNodeWavePlayer>(SoundCueGraphNode->SoundNode);
546 Если (SoundNodeWavePlayer != nullptr)
548   Если (Waves.Num() > 0)
550     Если (Waves.Num() >= 1)
552       Вызывает SoundCueGraph->Modify()
553       Вызывает SoundNodeWavePlayer->SetSoundWave(Waves[0])
556     Цикл — for (int32 Index = 1; Index < Waves.Num(); Index++)
558       Объявляет — TArray<USoundNode*> CreatedPlayers;
559       Вызывает FSoundCueEditorUtilities::CreateWaveContainers(Waves, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
562   Иначе
562     Если (Dialogues.Num() > 0)
564       Объявляет — TArray<USoundNode*> CreatedPlayers;
565       Вызывает FSoundCueEditorUtilities::CreateDialogueContainers(Dialogues, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
567       Если (CreatedPlayers.Num() > 0)
569         Объявляет — USoundNode* OldNode = SoundCueGraphNode->SoundNode;
570         Вызывает SoundCueGraphNode->SetSoundNode(CreatedPlayers[0])
573         Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
576         Вызывает SoundCue->AllNodes.Remove(OldNode)
577         Вызывает SoundCue->MarkPackageDirty()
582 Объявляет — USoundNodeDialoguePlayer* SoundNodeDialoguePlayer = Cast<USoundNodeDialoguePlayer>(SoundCueGraphNode->SoundNode);
583 Если (SoundNodeDialoguePlayer != nullptr)
585   Если (Dialogues.Num() > 0)
587     Если (Dialogues.Num() >= 1)
589       Вызывает SoundCueGraph->Modify()
590       Вызывает SoundNodeDialoguePlayer->SetDialogueWave(Dialogues[0])
592       Если (Dialogues[0]->ContextMappings.Num() == 1)
594         Записывает в SoundNodeDialoguePlayer->DialogueWaveParameter.Context.Speaker значение Dialogues[0]->ContextMappings[0].Context.Speaker
595         Записывает в SoundNodeDialoguePlayer->DialogueWaveParameter.Context.Targets значение Dialogues[0]->ContextMappings[0].Context.Targets
599     Цикл — for (int32 Index = 1; Index < Waves.Num(); Index++)
601       Объявляет — TArray<USoundNode*> CreatedPlayers;
602       Вызывает FSoundCueEditorUtilities::CreateDialogueContainers(Dialogues, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
605   Иначе
605     Если (Waves.Num() > 0)
607       Объявляет — TArray<USoundNode*> CreatedPlayers;
608       Вызывает FSoundCueEditorUtilities::CreateWaveContainers(Waves, SoundCue, CreatedPlayers, FDeprecateSlateVector2D(GraphPosition))
610       Если (CreatedPlayers.Num() > 0)
612         Объявляет — USoundNode* OldNode = SoundCueGraphNode->SoundNode;
613         Вызывает SoundCueGraphNode->SetSoundNode(CreatedPlayers[0])
616         Вызывает SoundCue->CompileSoundNodesFromGraphNodes()
619         Вызывает SoundCue->AllNodes.Remove(OldNode)
620         Вызывает SoundCue->MarkPackageDirty()
625 Вызывает SoundCueGraph->NotifyGraphChanged()
```

<a id="sym-1004642"></a>

## USoundCueGraphSchema::GetAllSoundNodeActions

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 628 · function

```
void USoundCueGraphSchema::GetAllSoundNodeActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bShowSelectedActions) const
```

AST · строки 628–721

```
630 Объявляет — FText SelectedItemText;
631 Объявляет — bool IsSoundWaveSelected = false;
632 Объявляет — bool IsDialogueWaveSelected = false;
634 Если (bShowSelectedActions)
636   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
639   Если (ActionMenuBuilder.FromPin == NULL)
641     Объявляет — TArray<USoundWave*> SelectedWavs;
642     Объявляет — TArray<UDialogueWave*> SelectedDialogues;
643     Вызывает GEditor->GetSelectedObjects()->GetSelectedObjects<USoundWave>(SelectedWavs)
644     Вызывает GEditor->GetSelectedObjects()->GetSelectedObjects<UDialogueWave>(SelectedDialogues)
646     Объявляет — int32 TotalWavs = SelectedWavs.Num() + SelectedDialogues.Num() ;
648     Если (TotalWavs > 1)
650       Записывает в SelectedItemText значение LOCTEXT("MultipleWAVsSelected", "Multiple WAVs")
652     Иначе
652       Если (SelectedWavs.Num() == 1)
654         Записывает в SelectedItemText значение FText::FromString(SelectedWavs[0]->GetName())
655         Записывает в IsSoundWaveSelected значение true
657       Иначе
657         Если (SelectedDialogues.Num() == 1)
659           Записывает в SelectedItemText значение FText::FromString(SelectedDialogues[0]->GetName())
660           Записывает в IsDialogueWaveSelected значение true
663   Иначе
665     Объявляет — USoundWave* SelectedWave = GEditor->GetSelectedObjects()->GetTop<USoundWave>();
666     Если (SelectedWave && ActionMenuBuilder.FromPin->Direction == EGPD_Input)
668       Записывает в SelectedItemText значение FText::FromString(SelectedWave->GetName())
669       Записывает в IsSoundWaveSelected значение true
671     Иначе
673       Объявляет — UDialogueWave* SelectedDialogue = GEditor->GetSelectedObjects()->GetTop<UDialogueWave>();
674       Если (SelectedDialogue && ActionMenuBuilder.FromPin->Direction == EGPD_Input)
676         Записывает в SelectedItemText значение FText::FromString(SelectedDialogue->GetName())
677         Записывает в IsDialogueWaveSelected значение true
682   Записывает в bShowSelectedActions значение !SelectedItemText.IsEmpty()
685 Перебор — for (TSubclassOf<USoundNode> SoundNodeClass : AllowedSoundNodes)
687   Объявляет — const USoundNode* SoundNode = SoundNodeClass->GetDefaultObject<USoundNode>();
690   Если (!ActionMenuBuilder.FromPin || ActionMenuBuilder.FromPin->Direction == EGPD_Input || SoundNode->GetMaxChildNodes() > 0)
692     Объявляет — const FText Name = FText::FromString(SoundNodeClass->GetDescription());
695     Объявляет — FFormatNamedArguments Arguments;
696     Вызывает Arguments.Add(TEXT("Name"), Name)
697     Объявляет — const FText AddToolTip = FText::Format(LOCTEXT("NewSoundCueNodeTooltip", "Adds {Name} node here"), Arguments);
698     Объявляет — TSharedPtr<FSoundCueGraphSchemaAction_NewNode> NewNodeAction(new FSoundCueGraphSchemaAction_NewNode(LOCTEXT("SoundNodeAction", "Sound Node"), Name, AddToolTip, 0));
699     Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
700     Записывает в NewNodeAction->SoundNodeClass значение SoundNodeClass
703     Если (bShowSelectedActions && (SoundNode->GetMaxChildNodes() == USoundNode::MAX_ALLOWED_CHILD_NODES || ((SoundNodeClass == USoundNodeWavePlayer::StaticClass() && IsSoundWaveSelected) || (SoundNodeClass == USoundNodeDialoguePlayer::StaticClass() && IsDialogueWaveSelected))))
708       Объявляет — FFormatNamedArguments Arguments;
709       Вызывает Arguments.Add(TEXT("Name"), Name)
710       Вызывает Arguments.Add(TEXT("SelectedItems"), SelectedItemText)
711       Объявляет — const FText MenuDesc = FText::Format(LOCTEXT("NewSoundNodeRandom", "{Name}: {SelectedItems}"), Arguments);
712       Объявляет — const FText ToolTip = FText::Format(LOCTEXT("NewSoundNodeRandomTooltip", "Adds a {Name} node for {SelectedItems} here"), Arguments);
713       Объявляет — TSharedPtr<FSoundCueGraphSchemaAction_NewFromSelected> NewNodeAction(new FSoundCueGraphSchemaAction_NewFromSelected(LOCTEXT("FromSelected", "From Selected"), MenuDesc, ToolTip, 0));
716       Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
717       Записывает в NewNodeAction->SoundNodeClass значение (SoundNodeClass == USoundNodeWavePlayer::StaticClass() || SoundNodeClass == USoundNodeDialoguePlayer::StaticClass() ? NULL : SoundNodeClass)
```

<a id="sym-1004643"></a>

## USoundCueGraphSchema::GetCommentAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 723 · function

```
void USoundCueGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

AST · строки 723–734

```
725 Если (!ActionMenuBuilder.FromPin)
727   Объявляет — const bool bIsManyNodesSelected = CurrentGraph ? (FSoundCueEditorUtilities::GetNumberOfSelectedNodes(CurrentGraph) > 0) : false;
728   Объявляет — const FText MenuDescription = bIsManyNodesSelected ? LOCTEXT("CreateCommentAction", "Create Comment from Selection") : LOCTEXT("AddCommentAction", "Add Comment...");
729   Объявляет — const FText ToolTip = LOCTEXT("CreateCommentToolTip", "Creates a comment.");
731   Объявляет — TSharedPtr<FSoundCueGraphSchemaAction_NewComment> NewAction(new FSoundCueGraphSchemaAction_NewComment(FText::GetEmpty(), MenuDescription, ToolTip, 0));
732   Вызывает ActionMenuBuilder.AddAction( NewAction )
```

<a id="sym-1004644"></a>

## USoundCueGraphSchema::GetNodeSelectionCount

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 735 · function

```
int32 USoundCueGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

Возвращает результат FSoundCueEditorUtilities::GetNumberOfSelectedNodes с аргументами Graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает FSoundCueEditorUtilities::GetNumberOfSelectedNodes(Graph)
```

<a id="sym-1004645"></a>

## USoundCueGraphSchema::GetCreateCommentAction

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 740 · function

```
TSharedPtr<FEdGraphSchemaAction> USoundCueGraphSchema::GetCreateCommentAction() const
```

AST · строки 740–743

```
742 Возвращает TSharedPtr<FEdGraphSchemaAction>(static_cast<FEdGraphSchemaAction*>(new FSoundCueGraphSchemaAction_NewComment))
```

<a id="sym-1004646"></a>

## USoundCueGraphSchema::MakeAssetReferenceFilter

Source/Editor/AudioEditor/Private/SoundCueGraphSchema.cpp, строка 745 · function

```
TSharedPtr<IAssetReferenceFilter> USoundCueGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 745–761

```
747 Если (const USoundCueGraph* SoundCueGraph = Cast<const USoundCueGraph>(Graph))
749   Если (const USoundCue* SoundCue = SoundCueGraph->GetSoundCue())
751     Если (GEditor)
753       Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
754       Вызывает AssetReferenceFilterContext.AddReferencingAsset(SoundCue)
755       Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
760 Возвращает {}
```

<a id="sym-1004647"></a>

## ModDestinationLayoutUtils::GetEditorModulationManager

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 59 · function

```
IAudioModulationManager * ModDestinationLayoutUtils::GetEditorModulationManager()
```

AST · строки 59–74

```
61 Если (GEditor)
63   Если (UWorld* World = GEditor->GetEditorWorldContext().World())
65     Объявляет — FAudioDeviceHandle AudioDeviceHandle = World->GetAudioDevice();
66     Если (AudioDeviceHandle.IsValid() && AudioDeviceHandle->IsModulationPluginEnabled())
68       Возвращает AudioDeviceHandle->ModulationInterface.Get()
73 Возвращает nullptr
```

<a id="sym-1004648"></a>

## ModDestinationLayoutUtils::IsModulationEnabled

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 76 · function

```
bool ModDestinationLayoutUtils::IsModulationEnabled()
```

AST · строки 76–79

```
78 Возвращает GetEditorModulationManager() != nullptr
```

<a id="sym-1004649"></a>

## ModDestinationLayoutUtils::GetParameterNameFromMetaData

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 81 · function

```
FName ModDestinationLayoutUtils::GetParameterNameFromMetaData(const TSharedRef<IPropertyHandle> & InHandle)
```

AST · строки 81–92

```
83 Объявляет — static const FName AudioParamFieldName("AudioParam");
85 Если (InHandle->HasMetaData(AudioParamFieldName))
87   Объявляет — FString ParamString = InHandle->GetMetaData(AudioParamFieldName);
88   Возвращает FName(ParamString)
91 Возвращает FName()
```

<a id="sym-1004650"></a>

## ModDestinationLayoutUtils::GetParameterClassFromMetaData

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 94 · function

```
FName ModDestinationLayoutUtils::GetParameterClassFromMetaData(const TSharedRef<IPropertyHandle> & InHandle)
```

AST · строки 94–105

```
96 Объявляет — static const FName AudioParamClassFieldName("AudioParamClass");
98 Если (InHandle->HasMetaData(AudioParamClassFieldName))
100   Объявляет — const FName Param = *(InHandle->GetMetaData(AudioParamClassFieldName));
101   Возвращает Param
104 Возвращает FName()
```

<a id="sym-1004651"></a>

## ModDestinationLayoutUtils::IsParamMismatched

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 107 · function

```
bool ModDestinationLayoutUtils::IsParamMismatched(TSharedRef<IPropertyHandle> ModulatorHandle,TSharedRef<IPropertyHandle> StructPropertyHandle,FName * OutModParamClassName=nullptr,FName * OutDestParamClassName=nullptr,FName * OutModName=nullptr)
```

AST · строки 107–156

```
109 Если (OutModParamClassName)
111   Записывает в *OutModParamClassName значение FName()
114 Если (OutDestParamClassName)
116   Записывает в *OutDestParamClassName значение FName()
119 Если (OutModName)
121   Записывает в *OutModName значение FName()
124 Объявляет — UObject* ModObject = nullptr;
125 Вызывает ModulatorHandle->GetValue(ModObject)
127 Объявляет — USoundModulatorBase* ModBase = Cast<USoundModulatorBase>(ModObject);
128 Если (!ModBase)
130   Возвращает false
133 Объявляет — const FName ModParamClassName = ModBase->GetOutputParameter().ClassName;
134 Объявляет — const FName DestParamClassName = ModDestinationLayoutUtils::GetParameterClassFromMetaData(StructPropertyHandle);
135 Если (!ModParamClassName.IsNone() && !DestParamClassName.IsNone() && ModParamClassName != DestParamClassName)
137   Если (OutModParamClassName)
139     Записывает в *OutModParamClassName значение ModParamClassName
142   Если (OutDestParamClassName)
144     Записывает в *OutDestParamClassName значение DestParamClassName
147   Если (OutModName)
149     Записывает в *OutModName значение ModBase->GetFName()
152   Возвращает true
155 Возвращает false
```

<a id="sym-1004652"></a>

## ModDestinationLayoutUtils::SetMetaData

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 166 · function

```
FText ModDestinationLayoutUtils::SetMetaData(TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ValueHandle,FText & OutUnitDisplayText,FName & OutParamName,FNumericRanges & OutRanges)
```

AST · строки 166–237

```
168 Объявляет — bool bClampValuesSet = false;
169 Объявляет — float ClampMinValue = 0.0f;
170 Объявляет — float ClampMaxValue = 1.0f;
171 Объявляет — float UIMinValue = 0.0f;
172 Объявляет — float UIMaxValue = 1.0f;
173 Если (StructPropertyHandle->HasMetaData("ClampMin"))
175   Записывает в bClampValuesSet значение true
176   Объявляет — FString ParamString = StructPropertyHandle->GetMetaData("ClampMin");
177   Записывает в ClampMinValue значение FCString::Atof(*ParamString)
180 Если (StructPropertyHandle->HasMetaData("ClampMax"))
182   Объявляет — FString ParamString = StructPropertyHandle->GetMetaData("ClampMax");
183   Записывает в ClampMaxValue значение FCString::Atof(*ParamString)
184   Записывает в bClampValuesSet значение true
187 Записывает в OutParamName значение ModDestinationLayoutUtils::GetParameterNameFromMetaData(StructPropertyHandle)
188 Если (OutParamName != FName())
191   Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(OutParamName))
194     Если (false == (Parameter->ParameterName == FName() && bClampValuesSet))
196       Записывает в UIMinValue значение Parameter->MinValue
197       Записывает в UIMaxValue значение Parameter->MaxValue
198       Записывает в ClampMinValue значение UIMinValue
199       Записывает в ClampMaxValue значение UIMaxValue
200       Записывает в OutUnitDisplayText значение Parameter->UnitDisplayName
201       Если (bClampValuesSet)
203         Вызывает UE_LOGF(LogAudioEditor, Verbose, "ClampMin/Max overridden by AudioModulation plugin asset with ParamName '%ls'.", *OutParamName.ToString())
210 Если (StructPropertyHandle->HasMetaData("UIMin"))
212   Объявляет — float NewMin = UIMinValue;
213   Объявляет — FString ParamString = StructPropertyHandle->GetMetaData("UIMin");
214   Записывает в NewMin значение FCString::Atof(*ParamString)
215   Записывает в UIMinValue значение FMath::Clamp(NewMin, ClampMinValue, ClampMaxValue)
218 Если (StructPropertyHandle->HasMetaData("UIMax"))
220   Объявляет — float NewMax = UIMaxValue;
221   Объявляет — FString ParamString = StructPropertyHandle->GetMetaData("UIMax");
222   Записывает в NewMax значение FCString::Atof(*ParamString)
223   Записывает в UIMaxValue значение FMath::Clamp(NewMax, ClampMinValue, ClampMaxValue)
226 Вызывает ValueHandle->SetInstanceMetaData("ClampMin", FString::Printf(TEXT("%f"), ClampMinValue))
227 Вызывает ValueHandle->SetInstanceMetaData("ClampMax", FString::Printf(TEXT("%f"), ClampMaxValue))
228 Вызывает ValueHandle->SetInstanceMetaData("UIMin", FString::Printf(TEXT("%f"), UIMinValue))
229 Вызывает ValueHandle->SetInstanceMetaData("UIMax", FString::Printf(TEXT("%f"), UIMaxValue))
231 Записывает в OutRanges.ClampMinValue значение ClampMinValue
232 Записывает в OutRanges.ClampMaxValue значение ClampMaxValue
233 Записывает в OutRanges.UIMinValue значение UIMinValue
234 Записывает в OutRanges.UIMaxValue значение UIMaxValue
236 Возвращает OutUnitDisplayText
```

<a id="sym-1004653"></a>

## ModDestinationLayoutUtils::ModifyOuterObjects

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 247 · function

```
void ModDestinationLayoutUtils::ModifyOuterObjects(TSharedRef<IPropertyHandle> Handle)
```

AST · строки 247–258

```
249 Объявляет — TArray<UObject*> OuterObjects;
250 Вызывает Handle->GetOuterObjects(OuterObjects)
251 Перебор — for (UObject* Obj : OuterObjects)
253   Если (Obj)
255     Вызывает Obj->Modify()
```

<a id="sym-1004654"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 260 · function

```
void ModDestinationLayoutUtils::CustomizeChildren_AddValueRow(IDetailChildrenBuilder & ChildBuilder,TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ValueHandle,TSharedRef<IPropertyHandle> ModulatorsHandle,TSharedRef<IPropertyHandle> EnablementHandle)
```

AST · строки 260–457

```
267 Объявляет — FText UnitDisplayText = FText::GetEmpty();
268 Объявляет — FName ParamName;
269 Объявляет — FNumericRanges Ranges;
270 Вызывает SetMetaData(StructPropertyHandle, ValueHandle, UnitDisplayText, ParamName, Ranges)
272 Объявляет — const FText DisplayName = StructPropertyHandle->GetPropertyDisplayName();
275 Объявляет — TSharedRef<FValueEditState> EditState = MakeShared<FValueEditState>();
277 Объявляет — auto GetCurrentValue = [ValueHandle]() -> TOptional<float> { float V = 0.0f; if (ValueHandle->GetValue(V) == FPropertyAccess::Success) { return V; } return TOptional<float>(); };
287 Объявляет — auto SetValueInteractive = [ValueHandle](float NewValue) { ValueHandle->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange); };
292 Объявляет — auto SetValueCommitted = [ValueHandle](float NewValue) { ValueHandle->SetValue(NewValue, EPropertyValueSetFlags::DefaultFlags); };
297 Объявляет — auto BeginTransaction = [EditState, ValueHandle]() { if (!EditState->Transaction) { EditState->Transaction = MakeUnique<FScopedTransaction>( NSLOCTEXT("Audio Modulation", "ChangeModulationValue", "Change Modulation Value")); // Record the outer objects into the transaction buffer so we can undo these changes ModifyOuterObjects(ValueHandle); } };
309 Объявляет — auto EndTransaction = [EditState]() { EditState->Transaction.Reset(); EditState->bIsDragging = false; };
315 Операция — ChildBuilder.AddCustomRow(DisplayName) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(DisplayName) .ToolTipText(StructPropertyHandle->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(250.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .Value_Lambda(GetCurrentValue) .MinValue(Ranges.ClampMinValue) .MaxValue(Ranges.ClampMaxValue) .MinSliderValue(Ranges.UIMinValue) .MaxSliderValue(Ranges.UIMaxValue) .AllowSpin(true) .Font(IDetailLayoutBuilder::GetDetailFont()) // Drag start: open transaction & Modify() .OnBeginSliderMovement_Lambda([EditState, BeginTransaction]() { EditState->bIsDragging = true; BeginTransaction(); }) // Drag update: interactive set (keeps responsive updates) .OnValueChanged_Lambda([EditState, BeginTransaction, SetValueInteractive](float NewValue) { // OnValueChanged can fire from typing too; only treat as interactive if dragging. if (EditState->bIsDragging) { BeginTransaction(); SetValueInteractive(NewValue); } }) // Drag end: final committed write + close transaction .OnEndSliderMovement_Lambda([EditState, BeginTransaction, SetValueCommitted, EndTransaction](float NewValue) { BeginTransaction(); SetValueCommitted(NewValue); EndTransaction(); }) // Text commit (enter/tab/click away): commit write + close transaction .OnValueCommitted_Lambda([BeginTransaction, SetValueCommitted, EndTransaction](float NewValue, ETextCommit::Type) { BeginTransaction(); SetValueCommitted(NewValue); EndTransaction(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(UnitDisplayText) .ToolTipText(ValueHandle->GetToolTipText()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ EnablementHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ EnablementHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("ResetToParameterDefaultToolTip", "Reset to parameter's default")) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) .ContentPadding(0.0f) .Visibility(TAttribute<EVisibility>::Create([ParamName, ValueHandle] { float CurrentValue = 0.0f; ValueHandle->GetValue(CurrentValue); const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName); if (Parameter && Parameter->DefaultValue == CurrentValue) { return EVisibility::Hidden; } return EVisibility::Visible; })) .OnClicked(FOnClicked::CreateLambda([ParamName, ValueHandle]() { if (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName)) { ValueHandle->SetValue(Parameter->DefaultValue); } return FReply::Handled(); })) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ] ]
436 Вызывает EnablementHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateLambda([EnablementHandle, ValueHandle, StructPropertyHandle, ModulatorsHandle, BeginTransaction, EndTransaction]() { BeginTransaction(); bool bEnabled = false; EnablementHandle->GetValue(bEnabled); if (bEnabled) { const FName ParamName = ModDestinationLayoutUtils::GetParameterNameFromMetaData(StructPropertyHandle); if (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName)) { ValueHandle->SetValue(Parameter->DefaultValue); EndTransaction(); return; } } ModulatorsHandle->AsSet()->Empty(); EndTransaction(); }))
```

<a id="sym-1004655"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430102

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 278 · function

```
TOptional<float> ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430102()
```

Лямбда AST · строки 278–285

```
277 Захват лямбды — [ValueHandle]
279 Объявляет — float V = 0.0f;
280 Если (ValueHandle->GetValue(V) == FPropertyAccess::Success)
282   Возвращает V
284 Возвращает TOptional<float>()
```

<a id="sym-1004656"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430202

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 288 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430202(float NewValue)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [ValueHandle]
289 Вызывает ValueHandle->SetValue(NewValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1004657"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430302

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 293 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430302(float NewValue)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [ValueHandle]
294 Вызывает ValueHandle->SetValue(NewValue, EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1004658"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430402

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 298 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430402()
```

Лямбда AST · строки 298–307

```
297 Захват лямбды — [EditState, ValueHandle]
299 Если (!EditState->Transaction)
301   Записывает в EditState->Transaction значение MakeUnique<FScopedTransaction>( NSLOCTEXT("Audio Modulation", "ChangeModulationValue", "Change Modulation Value"))
305   Вызывает ModifyOuterObjects(ValueHandle)
```

<a id="sym-1004659"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430502

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 310 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430502()
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [EditState]
311 Вызывает EditState->Transaction.Reset()
312 Записывает в EditState->bIsDragging значение false
```

<a id="sym-1004660"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430602

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 343 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430602()
```

Лямбда AST · строки 343–346

```
342 Захват лямбды — [EditState, BeginTransaction]
344 Записывает в EditState->bIsDragging значение true
345 Вызывает BeginTransaction()
```

<a id="sym-1004661"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430702

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 350 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430702(float NewValue)
```

Лямбда AST · строки 350–357

```
349 Захват лямбды — [EditState, BeginTransaction, SetValueInteractive]
352 Если (EditState->bIsDragging)
354   Вызывает BeginTransaction()
355   Вызывает SetValueInteractive(NewValue)
```

<a id="sym-1004662"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430802

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 361 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430802(float NewValue)
```

Лямбда AST · строки 361–365

```
360 Захват лямбды — [EditState, BeginTransaction, SetValueCommitted, EndTransaction]
362 Вызывает BeginTransaction()
363 Вызывает SetValueCommitted(NewValue)
364 Вызывает EndTransaction()
```

<a id="sym-1004663"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430902

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 369 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430902(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 369–373

```
368 Захват лямбды — [BeginTransaction, SetValueCommitted, EndTransaction]
370 Вызывает BeginTransaction()
371 Вызывает SetValueCommitted(NewValue)
372 Вызывает EndTransaction()
```

<a id="sym-1004664"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430a02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 409 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430a02
```

Лямбда AST · строки 409–419

```
408 Захват лямбды — [ParamName, ValueHandle]
410 Объявляет — float CurrentValue = 0.0f;
411 Вызывает ValueHandle->GetValue(CurrentValue)
413 Объявляет — const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName);
414 Если (Parameter && Parameter->DefaultValue == CurrentValue)
416   Возвращает EVisibility::Hidden
418 Возвращает EVisibility::Visible
```

<a id="sym-1004665"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430b02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 421 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430b02()
```

Лямбда AST · строки 421–427

```
420 Захват лямбды — [ParamName, ValueHandle]
422 Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName))
424   Вызывает ValueHandle->SetValue(Parameter->DefaultValue)
426 Возвращает FReply::Handled()
```

<a id="sym-1004666"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430c02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 438 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddValueRow::__anon7f7e2d430c02()
```

Лямбда AST · строки 438–456

```
437 Захват лямбды — [EnablementHandle, ValueHandle, StructPropertyHandle, ModulatorsHandle, BeginTransaction, EndTransaction]
439 Вызывает BeginTransaction()
441 Объявляет — bool bEnabled = false;
442 Вызывает EnablementHandle->GetValue(bEnabled)
443 Если (bEnabled)
445   Объявляет — const FName ParamName = ModDestinationLayoutUtils::GetParameterNameFromMetaData(StructPropertyHandle);
446   Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(ParamName))
448     Вызывает ValueHandle->SetValue(Parameter->DefaultValue)
449     Вызывает EndTransaction()
450     Завершает вызов без значения
453 Вызывает ModulatorsHandle->AsSet()->Empty()
455 Вызывает EndTransaction()
```

<a id="sym-1004667"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddValueNoModRow

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 459 · function

```
void ModDestinationLayoutUtils::CustomizeChildren_AddValueNoModRow(IDetailChildrenBuilder & ChildBuilder,TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ValueHandle)
```

AST · строки 459–487

```
461 Объявляет — FText UnitDisplayText = FText::GetEmpty();
462 Объявляет — FName ParamName;
463 Объявляет — FNumericRanges Ranges;
464 Вызывает SetMetaData(StructPropertyHandle, ValueHandle, UnitDisplayText, ParamName, Ranges)
466 Объявляет — const FText DisplayName = StructPropertyHandle->GetPropertyDisplayName();
467 Объявляет — FDetailWidgetRow& ValueNoModRow = ChildBuilder.AddCustomRow(DisplayName);
468 Операция — ValueNoModRow.NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(DisplayName) .ToolTipText(StructPropertyHandle->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(120.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ValueHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-1004668"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 489 · function

```
void ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow(IDetailChildrenBuilder & ChildBuilder,TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ModulatorsHandle,TSharedRef<IPropertyHandle> EnablementHandle)
```

AST · строки 489–577

```
491 Объявляет — const FText DisplayName = StructPropertyHandle->GetPropertyDisplayName();
493 Объявляет — auto ModEnabled = [EnablementHandle]() { bool bModulationEnabled = false; EnablementHandle->GetValue(bModulationEnabled); return bModulationEnabled ? EVisibility::Visible : EVisibility::Collapsed; };
502 Объявляет — const TAttribute<EVisibility> ModulatorVisibility = TAttribute<EVisibility>::Create(ModEnabled);
504 Вызывает ChildBuilder.AddProperty(ModulatorsHandle) .DisplayName(FText::Format(LOCTEXT("SoundModulationParameter_ModulatorsFormat", "{0} Modulators"), DisplayName)) .Visibility(ModulatorVisibility)
508 Вызывает ChildBuilder.AddCustomRow(LOCTEXT("SoundModulationDestinationLayout_UnitMismatchHeadingWarning", "Unit Mismatch Warning")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format(LOCTEXT("ModulationDestinationLayout_UnitMismatchHeader", "{0} Mismatched Parameters"), DisplayName)) .ToolTipText(StructPropertyHandle->GetToolTipText()) ] .ValueContent() .MinDesiredWidth(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 3.0f, 0.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(TAttribute<FText>::Create([ModSet = ModulatorsHandle->AsSet(), StructPropertyHandle]() { uint32 NumElements = 0; ModSet->GetNumElements(NumElements); FString MismatchedText(""); for (int32 i = 0; i < (int32)NumElements; ++i) { TSharedRef<IPropertyHandle> SetMemberHandle = ModSet->GetElement(i); FName ModParamClassName; FName DestClassName; FName ModName; if (ModDestinationLayoutUtils::IsParamMismatched(SetMemberHandle, StructPropertyHandle, &ModParamClassName, &DestClassName, &ModName)) { MismatchedText += FText::Format( LOCTEXT("ModulationDestinationLayout_UnitMismatchesFormat", "{0} ({1}), Expected: {2}\n"), FText::FromName(ModName), FText::FromName(ModParamClassName), FText::FromName(DestClassName) ).ToString(); } } return FText::FromString(MismatchedText); })) ] ] .Visibility(TAttribute<EVisibility>::Create([ModSet = ModulatorsHandle->AsSet(), ModEnabled, StructPropertyHandle]() { EVisibility Visibility = ModEnabled(); if (Visibility == EVisibility::Collapsed) { return Visibility; } uint32 NumElements = 0; ModSet->GetNumElements(NumElements); bool bIsMismatched = false; for (int32 i = 0; i < (int32)NumElements; ++i) { TSharedRef<IPropertyHandle> SetMemberHandle = ModSet->GetElement(i); if (ModDestinationLayoutUtils::IsParamMismatched(SetMemberHandle, StructPropertyHandle)) { bIsMismatched = true; } } return bIsMismatched ? EVisibility::Visible : EVisibility::Hidden; }))
```

<a id="sym-1004669"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430d02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 494 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430d02()
```

Лямбда AST · строки 494–500

```
493 Захват лямбды — [EnablementHandle]
495 Объявляет — bool bModulationEnabled = false;
496 Вызывает EnablementHandle->GetValue(bModulationEnabled)
497 Возвращает bModulationEnabled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1004670"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430e02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 528 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430e02()
```

Лямбда AST · строки 528–551

```
527 Захват лямбды — [ModSet = ModulatorsHandle->AsSet(), StructPropertyHandle]
529 Объявляет — uint32 NumElements = 0;
530 Вызывает ModSet->GetNumElements(NumElements)
532 Объявляет — FString MismatchedText("");
533 Цикл — for (int32 i = 0; i < (int32)NumElements; ++i)
535   Объявляет — TSharedRef<IPropertyHandle> SetMemberHandle = ModSet->GetElement(i);
536   Объявляет — FName ModParamClassName;
537   Объявляет — FName DestClassName;
538   Объявляет — FName ModName;
539   Если (ModDestinationLayoutUtils::IsParamMismatched(SetMemberHandle, StructPropertyHandle, &ModParamClassName, &DestClassName, &ModName))
541     Обновляет MismatchedText операцией += с FText::Format( LOCTEXT("ModulationDestinationLayout_UnitMismatchesFormat", "{0} ({1}), Expected: {2}\n"), FText::FromName(ModName), FText::FromName(ModParamClassName), FText::FromName(DestClassName) ).ToString()
550 Возвращает FText::FromString(MismatchedText)
```

<a id="sym-1004671"></a>

## ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430f02

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 555 · function

```
ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow::__anon7f7e2d430f02()
```

Лямбда AST · строки 555–576

```
554 Захват лямбды — [ModSet = ModulatorsHandle->AsSet(), ModEnabled, StructPropertyHandle]
556 Объявляет — EVisibility Visibility = ModEnabled();
557 Если (Visibility == EVisibility::Collapsed)
559   Возвращает Visibility
562 Объявляет — uint32 NumElements = 0;
563 Вызывает ModSet->GetNumElements(NumElements)
565 Объявляет — bool bIsMismatched = false;
566 Цикл — for (int32 i = 0; i < (int32)NumElements; ++i)
568   Объявляет — TSharedRef<IPropertyHandle> SetMemberHandle = ModSet->GetElement(i);
569   Если (ModDestinationLayoutUtils::IsParamMismatched(SetMemberHandle, StructPropertyHandle))
571     Записывает в bIsMismatched значение true
575 Возвращает bIsMismatched ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1004672"></a>

## ModDestinationLayoutUtils::SetBoundsMetaData

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 579 · function

```
void ModDestinationLayoutUtils::SetBoundsMetaData(FName FieldName,float InDefault,const TSharedRef<IPropertyHandle> & InHandle,TSharedRef<IPropertyHandle> & OutHandle)
```

AST · строки 579–590

```
581 Если (InHandle->HasMetaData(FieldName))
583   Объявляет — const FString& Value = InHandle->GetMetaData(FieldName);
584   Вызывает OutHandle->SetInstanceMetaData(FieldName, Value)
586 Иначе
588   Вызывает OutHandle->SetInstanceMetaData(FieldName, FString::Printf(TEXT("%f"), InDefault))
```

<a id="sym-1004673"></a>

## FSoundModulationDestinationLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 593 · function

```
void FSoundModulationDestinationLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 593–595

```
594 Пустое тело функции.
```

<a id="sym-1004674"></a>

## FSoundModulationDestinationLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 597 · function

```
void FSoundModulationDestinationLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 597–623

```
599 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
600 Объявляет — uint32 NumChildren;
601 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
603 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
605   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
606   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
607   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
610 Объявляет — TSharedRef<IPropertyHandle>EnablementHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDestinationSettings, bEnableModulation)).ToSharedRef();
611 Объявляет — TSharedRef<IPropertyHandle>ModulatorsHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDestinationSettings, Modulators)).ToSharedRef();
612 Объявляет — TSharedRef<IPropertyHandle>ValueHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDestinationSettings, Value)).ToSharedRef();
614 Если (ModDestinationLayoutUtils::IsModulationEnabled())
616   Вызывает ModDestinationLayoutUtils::CustomizeChildren_AddValueRow(ChildBuilder, StructPropertyHandle, ValueHandle, ModulatorsHandle, EnablementHandle)
617   Вызывает ModDestinationLayoutUtils::CustomizeChildren_AddModulatorRow(ChildBuilder, StructPropertyHandle, ModulatorsHandle, EnablementHandle)
619 Иначе
621   Вызывает ModDestinationLayoutUtils::CustomizeChildren_AddValueNoModRow(ChildBuilder, StructPropertyHandle, ValueHandle)
```

<a id="sym-1004675"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 625 · function

```
void FSoundModulationDefaultSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 625–627

```
626 Пустое тело функции.
```

<a id="sym-1004676"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 629 · function

```
void FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 629–666

```
631 Если (ModDestinationLayoutUtils::IsModulationEnabled())
633   Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
634   Объявляет — uint32 NumChildren;
635   Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
637   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
639     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
640     Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
641     Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
644   Объявляет — TSharedRef<IPropertyHandle> VolumeHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultSettings, VolumeModulationDestination)).ToSharedRef();
645   Объявляет — TSharedRef<IPropertyHandle> PitchHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultSettings, PitchModulationDestination)).ToSharedRef();
646   Объявляет — TSharedRef<IPropertyHandle> HighpassHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultSettings, HighpassModulationDestination)).ToSharedRef();
647   Объявляет — TSharedRef<IPropertyHandle> LowpassHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultSettings, LowpassModulationDestination)).ToSharedRef();
649   Вызывает ChildBuilder.AddProperty(VolumeHandle)
652   Объявляет — TArray<UObject*> Objects;
653   Вызывает StructPropertyHandle->GetOuterObjects(Objects)
654   Объявляет — const bool bEditingSourceBus = Algo::AnyOf(Objects, [](const UObject* Object) -> bool { return Object->IsA<USoundSourceBus>(); });
658   Если (!bEditingSourceBus)
660     Вызывает ChildBuilder.AddProperty(PitchHandle)
663   Вызывает ChildBuilder.AddProperty(HighpassHandle)
664   Вызывает ChildBuilder.AddProperty(LowpassHandle)
```

<a id="sym-1004677"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431002

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 655 · function

```
bool FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431002(const UObject* Object)
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — []
656 Возвращает Object->IsA<USoundSourceBus>()
```

<a id="sym-1004678"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 668 · function

```
void FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 668–670

```
669 Пустое тело функции.
```

<a id="sym-1004679"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 672 · function

```
void FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 672–748

```
674 Если (ModDestinationLayoutUtils::IsModulationEnabled())
676   Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
677   Объявляет — uint32 NumChildren;
678   Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
680   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
682     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
683     Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
684     Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
687   Объявляет — TSharedRef<IPropertyHandle> VolumeRouting = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, VolumeRouting)).ToSharedRef();
688   Объявляет — TSharedRef<IPropertyHandle> VolumeHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, VolumeModulationDestination)).ToSharedRef();
690   Объявляет — TSharedRef<IPropertyHandle> PitchRouting = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, PitchRouting)).ToSharedRef();
691   Объявляет — TSharedRef<IPropertyHandle> PitchHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, PitchModulationDestination)).ToSharedRef();
693   Объявляет — TSharedRef<IPropertyHandle> HighpassRouting = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, HighpassRouting)).ToSharedRef();
694   Объявляет — TSharedRef<IPropertyHandle> HighpassHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, HighpassModulationDestination)).ToSharedRef();
696   Объявляет — TSharedRef<IPropertyHandle> LowpassRouting = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, LowpassRouting)).ToSharedRef();
697   Объявляет — TSharedRef<IPropertyHandle> LowpassHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundModulationDefaultRoutingSettings, LowpassModulationDestination)).ToSharedRef();
699   Объявляет — auto ShowModSettings = [] (TSharedRef<IPropertyHandle> RoutingHandle) { return TAttribute<EVisibility>::Create([RoutingHandle]() { uint8 RoutingValue = 0; if (RoutingHandle->GetValue(RoutingValue) != FPropertyAccess::Success) { return EVisibility::Collapsed; } switch (static_cast<EModulationRouting>(RoutingValue)) { case EModulationRouting::Disable: case EModulationRouting::Inherit: { return EVisibility::Collapsed; } case EModulationRouting::Override: case EModulationRouting::Union: default: { return EVisibility::Visible; } } }); };
727   Вызывает ChildBuilder.AddProperty(VolumeRouting)
728   Вызывает ChildBuilder.AddProperty(VolumeHandle).Visibility(ShowModSettings(VolumeRouting))
731   Объявляет — TArray<UObject*> Objects;
732   Вызывает StructPropertyHandle->GetOuterObjects(Objects)
733   Объявляет — const bool bEditingSourceBus = Algo::AnyOf(Objects, [](const UObject* Object) -> bool { return Object->IsA<USoundSourceBus>(); });
737   Если (!bEditingSourceBus)
739     Вызывает ChildBuilder.AddProperty(PitchRouting)
740     Вызывает ChildBuilder.AddProperty(PitchHandle).Visibility(ShowModSettings(PitchRouting))
743   Вызывает ChildBuilder.AddProperty(HighpassRouting)
744   Вызывает ChildBuilder.AddProperty(HighpassHandle).Visibility(ShowModSettings(HighpassRouting))
745   Вызывает ChildBuilder.AddProperty(LowpassRouting)
746   Вызывает ChildBuilder.AddProperty(LowpassHandle).Visibility(ShowModSettings(LowpassRouting))
```

<a id="sym-1004680"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431102

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 700 · function

```
FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431102(TSharedRef<IPropertyHandle> RoutingHandle)
```

Лямбда AST · строки 700–725

```
699 Захват лямбды — []
701 Возвращает TAttribute<EVisibility>::Create([RoutingHandle]() { uint8 RoutingValue = 0; if (RoutingHandle->GetValue(RoutingValue) != FPropertyAccess::Success) { return EVisibility::Collapsed; } switch (static_cast<EModulationRouting>(RoutingValue)) { case EModulationRouting::Disable: case EModulationRouting::Inherit: { return EVisibility::Collapsed; } case EModulationRouting::Override: case EModulationRouting::Union: default: { return EVisibility::Visible; } } })
```

<a id="sym-1004681"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431102::__anon7f7e2d431202

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 702 · function

```
FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431102::__anon7f7e2d431202()
```

Лямбда AST · строки 702–724

```
701 Захват лямбды — [RoutingHandle]
703 Объявляет — uint8 RoutingValue = 0;
704 Если (RoutingHandle->GetValue(RoutingValue) != FPropertyAccess::Success)
706   Возвращает EVisibility::Collapsed
709 Выбор ветви — switch (static_cast<EModulationRouting>(RoutingValue))
711   Ветка EModulationRouting::Disable
712   Ветка EModulationRouting::Inherit
714     Возвращает EVisibility::Collapsed
717   Ветка EModulationRouting::Override
718   Ветка EModulationRouting::Union
719   Ветка default
721     Возвращает EVisibility::Visible
```

<a id="sym-1004682"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431302

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.cpp, строка 734 · function

```
bool FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren::__anon7f7e2d431302(const UObject* Object)
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — []
735 Возвращает Object->IsA<USoundSourceBus>()
```

<a id="sym-1004683"></a>

## FSoundModulationDestinationLayoutCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundModulationDestinationLayoutCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FSoundModulationDestinationLayoutCustomization>()
```

<a id="sym-1004684"></a>

## FSoundModulationDestinationLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 20 · prototype

```
void FSoundModulationDestinationLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004673)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1004685"></a>

## FSoundModulationDestinationLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 21 · prototype

```
void FSoundModulationDestinationLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004674)

<a id="sym-1004686"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 28 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundModulationDefaultSettingsLayoutCustomization::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShared<FSoundModulationDefaultSettingsLayoutCustomization>()
```

<a id="sym-1004687"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 34 · prototype

```
void FSoundModulationDefaultSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004675)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1004688"></a>

## FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 35 · prototype

```
void FSoundModulationDefaultSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004676)

<a id="sym-1004689"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 42 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundModulationDefaultRoutingSettingsLayoutCustomization::MakeInstance()
```

AST · строки 42–45

```
44 Возвращает MakeShared<FSoundModulationDefaultRoutingSettingsLayoutCustomization>()
```

<a id="sym-1004690"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeHeader

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 48 · prototype

```
void FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004678)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1004691"></a>

## FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren

Source/Editor/AudioEditor/Private/SoundModulationDestinationLayout.h, строка 49 · prototype

```
void FSoundModulationDefaultRoutingSettingsLayoutCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004679)

<a id="sym-1004692"></a>

## Audio::GetNameForSubmixType

Source/Editor/AudioEditor/Private/SoundSubmixDefaultColorPalette.cpp, строка 8 · function

```
FName Audio::GetNameForSubmixType(const USoundSubmixBase * InSubmix)
```

AST · строки 8–34

```
10 Если (!ensure(InSubmix))
12   Возвращает SoundSubmixName
14 Иначе
14   Если (InSubmix->IsA<USoundSubmix>())
16     Возвращает SoundSubmixName
18   Иначе
18     Если (InSubmix->IsA<USoundfieldSubmix>())
20       Возвращает SoundfieldSubmixName
22     Иначе
22       Если (InSubmix->IsA<UEndpointSubmix>())
24         Возвращает EndpointSubmixName
26       Иначе
26         Если (InSubmix->IsA<USoundfieldEndpointSubmix>())
28           Возвращает SoundfieldEndpointSubmixName
30         Иначе
32           Возвращает SoundSubmixName
```

<a id="sym-1004693"></a>

## Audio::GetColorForSubmixType

Source/Editor/AudioEditor/Private/SoundSubmixDefaultColorPalette.cpp, строка 36 · function

```
FColor Audio::GetColorForSubmixType(const FName & InSubmixName)
```

AST · строки 36–58

```
38 Если (InSubmixName == SoundSubmixName)
40   Возвращает DefaultSubmixColor
42 Иначе
42   Если (InSubmixName == SoundfieldSubmixName)
44     Возвращает SoundfieldDefaultSubmixColor
46   Иначе
46     Если (InSubmixName == EndpointSubmixName)
48       Возвращает EndpointDefaultSubmixColor
50     Иначе
50       Если (InSubmixName == SoundfieldEndpointSubmixName)
52         Возвращает SoundfieldEndpointDefaultSubmixColor
54       Иначе
56         Возвращает DefaultSubmixColor
```

<a id="sym-1004694"></a>

## Audio::GetColorForSubmixType

Source/Editor/AudioEditor/Private/SoundSubmixDefaultColorPalette.cpp, строка 60 · function

```
FColor Audio::GetColorForSubmixType(const USoundSubmixBase * InSubmix)
```

AST · строки 60–86

```
62 Если (!ensure(InSubmix))
64   Возвращает DefaultSubmixColor
66 Иначе
66   Если (InSubmix->IsA<USoundSubmix>())
68     Возвращает DefaultSubmixColor
70   Иначе
70     Если (InSubmix->IsA<USoundfieldSubmix>())
72       Возвращает SoundfieldDefaultSubmixColor
74     Иначе
74       Если (InSubmix->IsA<UEndpointSubmix>())
76         Возвращает EndpointDefaultSubmixColor
78       Иначе
78         Если (InSubmix->IsA<USoundfieldEndpointSubmix>())
80           Возвращает SoundfieldEndpointDefaultSubmixColor
82         Иначе
84           Возвращает DefaultSubmixColor
```

<a id="sym-1004695"></a>

## Audio::IsConnectionPerformingSoundfieldConversion

Source/Editor/AudioEditor/Private/SoundSubmixDefaultColorPalette.cpp, строка 88 · function

```
const bool Audio::IsConnectionPerformingSoundfieldConversion(const USoundSubmixBase * InputSubmix,const USoundSubmixBase * OutputSubmix)
```

AST · строки 88–106

```
90 Если (!ensure(InputSubmix && OutputSubmix))
92   Возвращает false
94 Иначе
94   Если (InputSubmix->IsA<USoundfieldSubmix>() || InputSubmix->IsA<USoundfieldEndpointSubmix>())
96     Возвращает OutputSubmix->IsA<USoundSubmix>() || OutputSubmix->IsA<UEndpointSubmix>()
98   Иначе
98     Если (OutputSubmix->IsA<USoundfieldSubmix>() || OutputSubmix->IsA<USoundfieldEndpointSubmix>())
100       Возвращает InputSubmix->IsA<USoundSubmix>() || InputSubmix->IsA<UEndpointSubmix>()
102     Иначе
104       Возвращает false
```

<a id="sym-1004696"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 55 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSoundSubmixEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1004697"></a>

## SSoundSubmixGraphEditor::SSoundSubmixGraphEditor

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 67 · function

```
SSoundSubmixGraphEditor::SSoundSubmixGraphEditor()
```

AST · строки 67–71

```
68 Инициализирует — : SGraphEditor() , SubmixEditor(nullptr)
70 Пустое тело функции.
```

<a id="sym-1004698"></a>

## SSoundSubmixGraphEditor::Construct

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 73 · function

```
void SSoundSubmixGraphEditor::Construct(const FArguments & InArgs,TSharedPtr<FSoundSubmixEditor> InEditor)
```

AST · строки 73–77

```
75 Записывает в SubmixEditor значение InEditor
76 Вызывает SGraphEditor::Construct(InArgs)
```

<a id="sym-1004699"></a>

## SSoundSubmixGraphEditor::OnGraphChanged

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 79 · function

```
void SSoundSubmixGraphEditor::OnGraphChanged(const FEdGraphEditAction & InAction)
```

AST · строки 79–91

```
81 Если (SubmixEditor.IsValid())
83   Объявляет — TSharedPtr<FSoundSubmixEditor> PinnedEditor = SubmixEditor.Pin();
84   Если (InAction.Graph && InAction.Graph == PinnedEditor->GetGraph())
86     Вызывает PinnedEditor->AddMissingEditableSubmixes()
87     Вызывает PinnedEditor->RefreshDetails()
90 Вызывает SGraphEditor::OnGraphChanged(InAction)
```

<a id="sym-1004700"></a>

## FSoundSubmixEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 94 · function

```
void FSoundSubmixEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 94–110

```
96 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_SoundSubmixEditor", "Sound Submix Editor"))
97 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
99 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
101 Вызывает InTabManager->RegisterTabSpawner(GraphCanvasTabId, FOnSpawnTab::CreateSP(this, &FSoundSubmixEditor::SpawnTab_GraphCanvas)) .SetDisplayName(LOCTEXT("GraphCanvasTab", "Graph")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
106 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FSoundSubmixEditor::SpawnTab_Properties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1004701"></a>

## FSoundSubmixEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 112 · function

```
void FSoundSubmixEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 112–118

```
114 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
116 Вызывает InTabManager->UnregisterTabSpawner( GraphCanvasTabId )
117 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
```

<a id="sym-1004702"></a>

## FSoundSubmixEditor::AddEditableSubmixChildren

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 120 · function

```
void FSoundSubmixEditor::AddEditableSubmixChildren(USoundSubmixBase * ParentSubmix)
```

AST · строки 120–153

```
122 Если (!ParentSubmix)
124   Завершает вызов без значения
127 Вызывает ParentSubmix->SetFlags(RF_Transactional)
128 Перебор — for (USoundSubmixBase* Child : ParentSubmix->ChildSubmixes)
130   Если (Child)
134     Если (Child->SoundSubmixGraph != ParentSubmix->SoundSubmixGraph)
137       Объявляет — UPackage* ChildPkg = Child->GetOutermost();
138       Объявляет — const bool bWasDirty = ChildPkg ? ChildPkg->IsDirty() : false;
140       Вызывает Child->Modify(false)
141       Записывает в Child->SoundSubmixGraph значение ParentSubmix->SoundSubmixGraph
142       Вызывает Child->PostEditChange()
144       Если (ChildPkg)
146         Вызывает ChildPkg->SetDirtyFlag(bWasDirty)
149     Вызывает AddEditingObject(Child)
150     Вызывает AddEditableSubmixChildren(Child)
```

<a id="sym-1004703"></a>

## FSoundSubmixEditor::Init

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 155 · function

```
void FSoundSubmixEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 155–236

```
157 Объявляет — USoundSubmixBase* SoundSubmix = CastChecked<USoundSubmixBase>(ObjectToEdit);
159 Объявляет — USoundSubmixWithParentBase* SubmixWithParent = Cast<USoundSubmixWithParentBase>(SoundSubmix);
160 Цикл с условием — while (SubmixWithParent && SubmixWithParent->ParentSubmix)
162   Записывает в SoundSubmix значение SubmixWithParent->ParentSubmix
163   Записывает в SubmixWithParent значение Cast<USoundSubmixWithParentBase>(SoundSubmix)
166 Вызывает GEditor->RegisterForUndo(this)
168 Вызывает ToolkitCommands->MapAction ( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FSoundSubmixEditor::UndoGraphAction) )
174 Вызывает ToolkitCommands->MapAction ( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FSoundSubmixEditor::RedoGraphAction) )
180 Объявляет — USoundSubmixGraph* SoundSubmixGraph = CastChecked<USoundSubmixGraph>(FBlueprintEditorUtils::CreateNewGraph(SoundSubmix, NAME_None, USoundSubmixGraph::StaticClass(), USoundSubmixGraphSchema::StaticClass()));
181 Вызывает SoundSubmixGraph->SetRootSoundSubmix(SoundSubmix)
183 Записывает в SoundSubmix->SoundSubmixGraph значение SoundSubmixGraph
184 Вызывает SoundSubmixGraph->RebuildGraph()
186 Вызывает CreateInternalWidgets(SoundSubmix)
188 Объявляет — TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_SoundSubmixEditor_Layout_v4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.2f) ->AddTab(PropertiesTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient(0.8f) ->AddTab(GraphCanvasTabId, ETabState::OpenedTab) ) ) );
213 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
214 Объявляет — const bool bCreateDefaultToolbar = true;
215 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TEXT("SoundSubmixEditorApp"), StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, SoundSubmix)
218 Вызывает AddEditableSubmixChildren(SoundSubmix)
220 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
221 Вызывает AddMenuExtender(AudioEditorModule->GetSoundSubmixMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
222 Вызывает AddToolbarExtender(AudioEditorModule->GetSoundSubmixToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
224 Вызывает GraphEditor->SelectAllNodes()
225 Перебор — for (UObject* SelectedNode : GraphEditor->GetSelectedNodes())
227   Объявляет — USoundSubmixGraphNode* GraphNode = CastChecked<USoundSubmixGraphNode>(SelectedNode);
228   Если (GraphNode->SoundSubmix == ObjectToEdit)
230     Вызывает GraphEditor->ClearSelectionSet()
231     Вызывает GraphEditor->SetNodeSelection(GraphNode, true)
232     Вызывает DetailsView->SetObject(ObjectToEdit)
233     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1004704"></a>

## FSoundSubmixEditor::~FSoundSubmixEditor

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 238 · function

```
FSoundSubmixEditor::~FSoundSubmixEditor()
```

AST · строки 238–242

```
240 Вызывает GEditor->UnregisterForUndo(this)
241 Вызывает DetailsView.Reset()
```

<a id="sym-1004705"></a>

## FSoundSubmixEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 244 · function

```
void FSoundSubmixEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 244–247

```
246 Вызывает Collector.AddReferencedObjects(GetEditingObjectPtrs())
```

<a id="sym-1004706"></a>

## FSoundSubmixEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 249 · function

```
TSharedRef<SDockTab> FSoundSubmixEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

AST · строки 249–260

```
251 Вызывает check(Args.GetTabId() == GraphCanvasTabId)
253 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("GraphCanvasTitle", "Graph")) [ GraphEditor.ToSharedRef() ];
259 Возвращает SpawnedTab
```

<a id="sym-1004707"></a>

## FSoundSubmixEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 262 · function

```
TSharedRef<SDockTab> FSoundSubmixEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

AST · строки 262–273

```
264 Вызывает check(Args.GetTabId() == PropertiesTabId)
266 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("SoundSubmixPropertiesTitle", "Details")) [ DetailsView.ToSharedRef() ];
272 Возвращает SpawnedTab
```

<a id="sym-1004708"></a>

## FSoundSubmixEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 275 · function

```
FName FSoundSubmixEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "SoundSubmixEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FName("SoundSubmixEditor")
```

<a id="sym-1004709"></a>

## FSoundSubmixEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 280 · function

```
FText FSoundSubmixEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Sound Submix Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает LOCTEXT("AppLabel", "Sound Submix Editor")
```

<a id="sym-1004710"></a>

## FSoundSubmixEditor::GetToolkitToolTipText

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 285 · function

```
FText FSoundSubmixEditor::GetToolkitToolTipText() const
```

AST · строки 285–288

```
287 Возвращает GetToolTipTextForObject(GetEditingObjects()[0])
```

<a id="sym-1004711"></a>

## FSoundSubmixEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 290 · function

```
FString FSoundSubmixEditor::GetWorldCentricTabPrefix() const
```

AST · строки 290–293

```
292 Возвращает LOCTEXT( "WorldCentricTabPrefix", "Sound Submix " ).ToString()
```

<a id="sym-1004712"></a>

## FSoundSubmixEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 295 · function

```
FLinearColor FSoundSubmixEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.2f, 0.4f, 0.8f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает FLinearColor( 0.2f, 0.4f, 0.8f, 0.5f )
```

<a id="sym-1004713"></a>

## FSoundSubmixEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 300 · function

```
void FSoundSubmixEditor::CreateInternalWidgets(USoundSubmixBase * InSoundSubmix)
```

AST · строки 300–310

```
302 Записывает в GraphEditor значение CreateGraphEditorWidget(InSoundSubmix)
304 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
305 Объявляет — FDetailsViewArgs DetailsViewArgs;
306 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
307 Записывает в DetailsViewArgs.NotifyHook значение this
308 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
309 Вызывает DetailsView->SetObject(InSoundSubmix)
```

<a id="sym-1004714"></a>

## FSoundSubmixEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 312 · function

```
TSharedRef<SGraphEditor> FSoundSubmixEditor::CreateGraphEditorWidget(USoundSubmixBase * InSoundSubmix)
```

AST · строки 312–344

```
314 Если (!GraphEditorCommands.IsValid())
316   Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
319   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &FSoundSubmixEditor::SelectAllNodes), FCanExecuteAction::CreateSP(this, &FSoundSubmixEditor::CanSelectAllNodes) )
324   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FSoundSubmixEditor::RemoveSelectedNodes), FCanExecuteAction::CreateSP(this, &FSoundSubmixEditor::CanRemoveNodes) )
330 Объявляет — FGraphAppearanceInfo AppearanceInfo;
331 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_SoundSubmix", "SOUND SUBMIX")
333 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
334 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FSoundSubmixEditor::OnSelectedNodesChanged)
335 Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FSoundSubmixEditor::OnCreateGraphActionMenu)
337 Возвращает SNew(SSoundSubmixGraphEditor, SharedThis(this)) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(AppearanceInfo) .GraphToEdit(InSoundSubmix->SoundSubmixGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false)
```

<a id="sym-1004715"></a>

## FSoundSubmixEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 346 · function

```
void FSoundSubmixEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 346–362

```
348 Если (NewSelection.Num() > 0)
350   Объявляет — TArray<UObject*> Selection;
351   Перебор — for (UObject* Obj : NewSelection)
353     Объявляет — USoundSubmixGraphNode* GraphNode = CastChecked<USoundSubmixGraphNode>(Obj);
354     Вызывает Selection.Add(GraphNode->SoundSubmix)
356   Вызывает DetailsView->SetObjects(Selection)
358 Иначе
360   Вызывает DetailsView->SetObject(GetEditingObjects()[0])
```

<a id="sym-1004716"></a>

## FSoundSubmixEditor::OnCreateGraphActionMenu

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 364 · function

```
FActionMenuContent FSoundSubmixEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 364–375

```
366 Объявляет — TSharedRef<SSoundSubmixActionMenu> ActionMenu = SNew(SSoundSubmixActionMenu) .GraphObj(InGraph) .NewNodePosition(FDeprecateSlateVector2D(InNodePosition)) .DraggedFromPins(InDraggedPins) .AutoExpandActionMenu(bAutoExpand) .OnClosedCallback(InOnMenuClosed);
374 Возвращает FActionMenuContent( ActionMenu, ActionMenu )
```

<a id="sym-1004717"></a>

## FSoundSubmixEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 377 · function

```
void FSoundSubmixEditor::SelectAllNodes()
```

Передаёт управление GraphEditor->SelectAllNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает GraphEditor->SelectAllNodes()
```

<a id="sym-1004718"></a>

## FSoundSubmixEditor::SelectSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 382 · function

```
void FSoundSubmixEditor::SelectSubmixes(TSet<USoundSubmixBase * > & InSubmixes)
```

AST · строки 382–407

```
384 Объявляет — TArray<UObject*> ObjectsToSelect;
386 Вызывает GraphEditor->SelectAllNodes()
387 Объявляет — const TSet<UObject*> SelectedNodes = GraphEditor->GetSelectedNodes();
388 Вызывает GraphEditor->ClearSelectionSet()
390 Перебор — for (UObject* SelectedNode : SelectedNodes)
392   Если (SelectedNode)
394     Объявляет — USoundSubmixGraphNode* GraphNode = CastChecked<USoundSubmixGraphNode>(SelectedNode);
395     Если (USoundSubmixBase* Submix = GraphNode->SoundSubmix)
397       Если (InSubmixes.Contains(Submix))
399         Вызывает ObjectsToSelect.Add(Submix)
400         Вызывает GraphEditor->SetNodeSelection(GraphNode, true /* bSelect */)
406 Вызывает DetailsView->SetObjects(ObjectsToSelect)
```

<a id="sym-1004719"></a>

## FSoundSubmixEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 409 · function

```
bool FSoundSubmixEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 409–412

```
411 Возвращает true
```

<a id="sym-1004720"></a>

## FSoundSubmixEditor::RemoveSelectedNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 414 · function

```
void FSoundSubmixEditor::RemoveSelectedNodes()
```

AST · строки 414–437

```
416 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SoundSubmixEditorRemoveSelectedNode", "Sound Submix Editor: Remove Selected SoundSubmixes from editor"));
418 Объявляет — int32 NumObjectsRemoved = 0;
420 Объявляет — const TSet<UObject*> SelectedNodes = GraphEditor->GetSelectedNodes();
421 Перебор — for (UObject* SelectedNode : SelectedNodes)
423   Объявляет — USoundSubmixGraphNode* Node = Cast<USoundSubmixGraphNode>(SelectedNode);
424   Если (Node && Node->SoundSubmix && Node->CanUserDeleteNode())
426     Операция — NumObjectsRemoved++
427     Вызывает RemoveEditingObject(Node->SoundSubmix)
431 Если (NumObjectsRemoved > 0)
433   Объявляет — USoundSubmixGraph* Graph = CastChecked<USoundSubmixGraph>(GraphEditor->GetCurrentGraph());
434   Вызывает Graph->RecursivelyRemoveNodes(SelectedNodes)
435   Вызывает GraphEditor->ClearSelectionSet()
```

<a id="sym-1004721"></a>

## FSoundSubmixEditor::CanRemoveNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 439 · function

```
bool FSoundSubmixEditor::CanRemoveNodes() const
```

AST · строки 439–442

```
441 Возвращает GraphEditor->GetSelectedNodes().Num() > 0
```

<a id="sym-1004722"></a>

## FSoundSubmixEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 444 · function

```
void FSoundSubmixEditor::UndoGraphAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1004723"></a>

## FSoundSubmixEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 449 · function

```
void FSoundSubmixEditor::RedoGraphAction()
```

AST · строки 449–455

```
452 Вызывает GraphEditor->ClearSelectionSet()
454 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1004724"></a>

## FSoundSubmixEditor::CreateSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 457 · function

```
void FSoundSubmixEditor::CreateSoundSubmix(UEdGraphPin * FromPin,const FVector2D Location,const FString & Name)
```

AST · строки 457–491

```
459 Если (Name.IsEmpty())
461   Завершает вызов без значения
464 Перебор — for (UObject* Obj : GetEditingObjects())
466   Если (Obj->GetName() == Name)
467     Завершает вызов без значения
471 Объявляет — USoundSubmixBase* SoundSubmix = CastChecked<USoundSubmixBase>(GetEditingObjects()[0]);
472 Объявляет — FString PackagePath = SoundSubmix->GetPathName();
473 Объявляет — FString AssetName = FString::Printf(TEXT("/%s.%s"), *SoundSubmix->GetName(), *SoundSubmix->GetName());
474 Вызывает PackagePath.RemoveFromEnd(AssetName)
477 Объявляет — USoundSubmixFactory* SoundSubmixFactory = NewObject<USoundSubmixFactory>();
480 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
481 Объявляет — USoundSubmix* NewSoundSubmix = Cast<USoundSubmix>(AssetToolsModule.Get().CreateAsset(Name, PackagePath, USoundSubmix::StaticClass(), SoundSubmixFactory, FName("SoundSubmixEditorNewAsset")));
483 Если (NewSoundSubmix)
485   Вызывает CastChecked<USoundSubmixGraph>(SoundSubmix->SoundSubmixGraph)->AddNewSoundSubmix(FromPin, NewSoundSubmix, Location.X, Location.Y)
487   Вызывает AddEditingObject(NewSoundSubmix)
488   Вызывает NewSoundSubmix->PostEditChange()
489   Вызывает NewSoundSubmix->MarkPackageDirty()
```

<a id="sym-1004725"></a>

## FSoundSubmixEditor::GetGraph

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 493 · function

```
UEdGraph * FSoundSubmixEditor::GetGraph()
```

Возвращает результат GraphEditor->GetCurrentGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–496

```
495 Возвращает GraphEditor->GetCurrentGraph()
```

<a id="sym-1004726"></a>

## FSoundSubmixEditor::GetToolkitName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 498 · function

```
FText FSoundSubmixEditor::GetToolkitName() const
```

AST · строки 498–502

```
500 Объявляет — UObject* EditObject = GetEditingObjects()[0];
501 Возвращает GetLabelForObject(EditObject)
```

<a id="sym-1004727"></a>

## FSoundSubmixEditor::AddMissingEditableSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 504 · function

```
void FSoundSubmixEditor::AddMissingEditableSubmixes()
```

AST · строки 504–528

```
506 Если (UEdGraph* Graph = GraphEditor->GetCurrentGraph())
508   Объявляет — bool bChanged = false;
509   Если (Graph->Nodes.Num() > GetEditingObjects().Num())
511     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
513       Объявляет — USoundSubmixGraphNode* GraphNode = CastChecked<USoundSubmixGraphNode>(Node);
514       Объявляет — USoundSubmixBase* UntrackedSubmix = GraphNode->SoundSubmix;
515       Если (UntrackedSubmix && !GetEditingObjects().Contains(UntrackedSubmix))
517         Записывает в bChanged значение true
518         Вызывает AddEditingObject(UntrackedSubmix)
523   Если (bChanged)
525     Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-1004728"></a>

## FSoundSubmixEditor::NotifyPreChange

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 530 · function

```
void FSoundSubmixEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 530–548

```
533 Если (GUndo)
535   Объявляет — TArray<TWeakObjectPtr<UObject>> Edited;
536   Записывает в Edited значение DetailsView->GetSelectedObjects()
538   Перебор — for (TWeakObjectPtr<UObject> Obj : Edited)
540     Если (Obj.IsValid())
542       Вызывает Obj->Modify()
547 Вызывает FNotifyHook::NotifyPreChange(PropertyAboutToChange)
```

<a id="sym-1004729"></a>

## FSoundSubmixEditor::SaveAsset_Execute

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 550 · function

```
void FSoundSubmixEditor::SaveAsset_Execute()
```

AST · строки 550–570

```
552 Объявляет — TArray<UPackage*> PackagesToSave;
554 Перебор — for (UObject* Obj : GetEditingObjects())
556   Если (!Obj)
556     Переходит к следующей итерации — continue;
557   Если (UPackage* Pkg = Obj->GetOutermost())
559     Если (Pkg->IsDirty())
561       Вызывает PackagesToSave.AddUnique(Pkg)
567 Объявляет — const bool bCheckDirty = true;
568 Объявляет — const bool bPromptToSave = false;
569 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, bCheckDirty, bPromptToSave)
```

<a id="sym-1004730"></a>

## FSoundSubmixEditor::RefreshDetails

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 572 · function

```
void FSoundSubmixEditor::RefreshDetails()
```

AST · строки 572–578

```
574 Если (DetailsView.IsValid())
576   Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1004731"></a>

## FSoundSubmixEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundSubmixEditor.cpp, строка 580 · function

```
void FSoundSubmixEditor::PostUndo(bool bSuccess)
```

AST · строки 580–584

```
582 Вызывает GraphEditor->ClearSelectionSet()
583 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-1004732"></a>

## FSoundSubmixEditor::RegisterTabSpawners

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 36 · prototype

```
void FSoundSubmixEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004700)

<a id="sym-1004733"></a>

## FSoundSubmixEditor::UnregisterTabSpawners

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 37 · prototype

```
void FSoundSubmixEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004701)

<a id="sym-1004734"></a>

## FSoundSubmixEditor::Init

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 46 · prototype

```
void FSoundSubmixEditor::Init(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004703)

Комментарий исходника

```
Edits the specified sound submix object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The sound submix to edit
```

<a id="sym-1004735"></a>

## FSoundSubmixEditor::~FSoundSubmixEditor

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 48 · prototype

```
FSoundSubmixEditor::~FSoundSubmixEditor()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004704)

<a id="sym-1004736"></a>

## FSoundSubmixEditor::AddReferencedObjects

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 51 · prototype

```
void FSoundSubmixEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004705)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1004737"></a>

## FSoundSubmixEditor::GetReferencerName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 52 · function

```
FString FSoundSubmixEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSoundSubmixEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("FSoundSubmixEditor")
```

<a id="sym-1004738"></a>

## FSoundSubmixEditor::GetBaseToolkitName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 58 · prototype

```
FText FSoundSubmixEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004709)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1004739"></a>

## FSoundSubmixEditor::GetToolkitFName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 59 · prototype

```
FName FSoundSubmixEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004708)

<a id="sym-1004740"></a>

## FSoundSubmixEditor::GetToolkitName

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 60 · prototype

```
FText FSoundSubmixEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004726)

<a id="sym-1004741"></a>

## FSoundSubmixEditor::GetToolkitToolTipText

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 61 · prototype

```
FText FSoundSubmixEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004710)

<a id="sym-1004742"></a>

## FSoundSubmixEditor::GetWorldCentricTabPrefix

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 62 · prototype

```
FString FSoundSubmixEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004711)

<a id="sym-1004743"></a>

## FSoundSubmixEditor::SaveAsset_Execute

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 63 · prototype

```
void FSoundSubmixEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004729)

<a id="sym-1004744"></a>

## FSoundSubmixEditor::GetWorldCentricTabColorScale

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 66 · prototype

```
FLinearColor FSoundSubmixEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004712)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-1004745"></a>

## FSoundSubmixEditor::CreateSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 69 · prototype

```
void FSoundSubmixEditor::CreateSoundSubmix(UEdGraphPin * FromPin,FVector2D Location,const FString & Name)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004724)

Комментарий исходника

```
~ Begin ISoundSubmixEditor
```

<a id="sym-1004746"></a>

## FSoundSubmixEditor::NotifyPreChange

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 73 · prototype

```
void FSoundSubmixEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004728)

Комментарий исходника

```
FNotifyHook Interface
```

<a id="sym-1004747"></a>

## FSoundSubmixEditor::PostUndo

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 76 · prototype

```
void FSoundSubmixEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004731)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1004748"></a>

## FSoundSubmixEditor::PostRedo

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 77 · function

```
void FSoundSubmixEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает PostUndo(bSuccess)
```

<a id="sym-1004749"></a>

## FSoundSubmixEditor::AddMissingEditableSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 79 · prototype

```
void FSoundSubmixEditor::AddMissingEditableSubmixes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004727)

<a id="sym-1004750"></a>

## FSoundSubmixEditor::RefreshDetails

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 82 · prototype

```
void FSoundSubmixEditor::RefreshDetails()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004730)

Комментарий исходника

```
Forces the details panel to re-evaluate property metadata (e.g. EditConditions) after a graph topology change
```

<a id="sym-1004751"></a>

## FSoundSubmixEditor::SelectSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 85 · prototype

```
void FSoundSubmixEditor::SelectSubmixes(TSet<USoundSubmixBase * > & InSubmixes)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004718)

Комментарий исходника

```
Select node associated with the provided submix
```

<a id="sym-1004752"></a>

## FSoundSubmixEditor::GetGraph

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 88 · prototype

```
UEdGraph * FSoundSubmixEditor::GetGraph()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004725)

Комментарий исходника

```
Returns current graph handled by editor
```

<a id="sym-1004753"></a>

## FSoundSubmixEditor::SpawnTab_GraphCanvas

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 91 · prototype

```
TSharedRef<SDockTab> FSoundSubmixEditor::SpawnTab_GraphCanvas(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004706)

<a id="sym-1004754"></a>

## FSoundSubmixEditor::SpawnTab_Properties

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 92 · prototype

```
TSharedRef<SDockTab> FSoundSubmixEditor::SpawnTab_Properties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004707)

<a id="sym-1004755"></a>

## FSoundSubmixEditor::CreateInternalWidgets

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 95 · prototype

```
void FSoundSubmixEditor::CreateInternalWidgets(USoundSubmixBase * InSoundSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004713)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1004756"></a>

## FSoundSubmixEditor::CreateGraphEditorWidget

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 98 · prototype

```
TSharedRef<SGraphEditor> FSoundSubmixEditor::CreateGraphEditorWidget(USoundSubmixBase * InSoundSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004714)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-1004757"></a>

## FSoundSubmixEditor::OnSelectedNodesChanged

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 101 · prototype

```
void FSoundSubmixEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004715)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1004758"></a>

## FSoundSubmixEditor::OnCreateGraphActionMenu

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 104 · prototype

```
FActionMenuContent FSoundSubmixEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004716)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-1004759"></a>

## FSoundSubmixEditor::AddEditableSubmixChildren

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 107 · prototype

```
void FSoundSubmixEditor::AddEditableSubmixChildren(USoundSubmixBase * ParentSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004702)

Комментарий исходника

```
Adds all children of provided parent submix as editable
```

<a id="sym-1004760"></a>

## FSoundSubmixEditor::SelectAllNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 110 · prototype

```
void FSoundSubmixEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004717)

Комментарий исходника

```
Select every node in the graph
```

<a id="sym-1004761"></a>

## FSoundSubmixEditor::CanSelectAllNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 113 · prototype

```
bool FSoundSubmixEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004719)

Комментарий исходника

```
Whether we can select every node
```

<a id="sym-1004762"></a>

## FSoundSubmixEditor::RemoveSelectedNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 116 · prototype

```
void FSoundSubmixEditor::RemoveSelectedNodes()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004720)

Комментарий исходника

```
Remove the currently selected nodes from editor view
```

<a id="sym-1004763"></a>

## FSoundSubmixEditor::CanRemoveNodes

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 119 · prototype

```
bool FSoundSubmixEditor::CanRemoveNodes() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004721)

Комментарий исходника

```
Whether we are able to remove the currently selected nodes
```

<a id="sym-1004764"></a>

## FSoundSubmixEditor::UndoGraphAction

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 122 · prototype

```
void FSoundSubmixEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004722)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-1004765"></a>

## FSoundSubmixEditor::RedoGraphAction

Source/Editor/AudioEditor/Private/SoundSubmixEditor.h, строка 125 · prototype

```
void FSoundSubmixEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004723)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-1004766"></a>

## FSoundSubmixEditorUtilities::CreateSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixEditorUtilities.cpp, строка 15 · function

```
void FSoundSubmixEditorUtilities::CreateSoundSubmix(const UEdGraph * Graph,UEdGraphPin * FromPin,const FVector2D Location,const FString & Name)
```

AST · строки 15–32

```
17 Вызывает check(Graph)
20 Объявляет — USoundSubmixBase* SoundSubmix = CastChecked<USoundSubmixBase>(Graph->GetOuter());
22 Если (SoundSubmix != nullptr)
24   Объявляет — TSharedPtr<ISoundSubmixEditor> SoundSubmixEditor;
25   Объявляет — TSharedPtr< IToolkit > FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(SoundSubmix);
26   Если (FoundAssetEditor.IsValid())
28     Записывает в SoundSubmixEditor значение StaticCastSharedPtr<ISoundSubmixEditor>(FoundAssetEditor)
29     Вызывает SoundSubmixEditor->CreateSoundSubmix(FromPin, Location, Name)
```

<a id="sym-1004767"></a>

## USoundSubmixGraph::USoundSubmixGraph

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 25 · function

```
USoundSubmixGraph::USoundSubmixGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1004768"></a>

## USoundSubmixGraph::SetRootSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 30 · function

```
void USoundSubmixGraph::SetRootSoundSubmix(USoundSubmixBase * InSoundSubmix)
```

AST · строки 30–74

```
32 Если (RootSoundSubmix)
38   Объявляет — const int32 Size = StaleRoots.Num();
39   Объявляет — const int32 Index = StaleRoots.AddUnique(RootSoundSubmix);
40   Если (Size == Index && GEditor)
42     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda([this]() { if(StaleRoots.Num() > 0) { check(GEditor); if (UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { for (USoundSubmixBase* Submix : StaleRoots) { TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(Submix); for (IAssetEditorInstance* Editor : SubmixEditors) { Editor->CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested); } } if (RootSoundSubmix) { if (EditorSubsystem->FindEditorsForAsset(RootSoundSubmix).Num() == 0) { EditorSubsystem->OpenEditorForAsset(RootSoundSubmix); } } } StaleRoots.Reset(); } }))
73 Записывает в RootSoundSubmix значение InSoundSubmix
```

<a id="sym-1004769"></a>

## USoundSubmixGraph::SetRootSoundSubmix::__anonb2ab7c910102

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 43 · function

```
USoundSubmixGraph::SetRootSoundSubmix::__anonb2ab7c910102()
```

Лямбда AST · строки 43–69

```
42 Захват лямбды — [this]
44 Если (StaleRoots.Num() > 0)
46   Вызывает check(GEditor)
47   Если (UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
49     Перебор — for (USoundSubmixBase* Submix : StaleRoots)
51       Объявляет — TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(Submix);
52       Перебор — for (IAssetEditorInstance* Editor : SubmixEditors)
54         Вызывает Editor->CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested)
58     Если (RootSoundSubmix)
60       Если (EditorSubsystem->FindEditorsForAsset(RootSoundSubmix).Num() == 0)
62         Вызывает EditorSubsystem->OpenEditorForAsset(RootSoundSubmix)
67   Вызывает StaleRoots.Reset()
```

<a id="sym-1004770"></a>

## USoundSubmixGraph::GetRootSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 76 · function

```
USoundSubmixBase * USoundSubmixGraph::GetRootSoundSubmix() const
```

AST · строки 76–79

```
78 Возвращает RootSoundSubmix
```

<a id="sym-1004771"></a>

## USoundSubmixGraph::RebuildGraph

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 81 · function

```
void USoundSubmixGraph::RebuildGraph()
```

AST · строки 81–99

```
83 Вызывает check(RootSoundSubmix)
86 Объявляет — UPackage* Package = GetOutermost();
87 Объявляет — const bool bIsDirty = Package->IsDirty();
89 Вызывает Modify()
91 Вызывает RemoveAllNodes()
93 Вызывает ConstructNodes(RootSoundSubmix, 0, 0)
95 Вызывает NotifyGraphChanged()
98 Вызывает Package->SetDirtyFlag(bIsDirty)
```

<a id="sym-1004772"></a>

## USoundSubmixGraph::AddDroppedSoundSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 101 · function

```
void USoundSubmixGraph::AddDroppedSoundSubmixes(const TSet<USoundSubmixBase * > & SoundSubmixes,int32 NodePosX,int32 NodePosY)
```

AST · строки 101–111

```
103 Вызывает Modify()
105 Перебор — for (USoundSubmixBase* SoundSubmix : SoundSubmixes)
107   Обновляет NodePosY операцией += с ConstructNodes(SoundSubmix, NodePosX, NodePosY)
110 Вызывает NotifyGraphChanged()
```

<a id="sym-1004773"></a>

## USoundSubmixGraph::AddNewSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 113 · function

```
void USoundSubmixGraph::AddNewSoundSubmix(UEdGraphPin * FromPin,USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 113–123

```
115 Вызывает check(SoundSubmix->ChildSubmixes.Num() == 0)
117 Вызывает Modify()
119 Объявляет — USoundSubmixGraphNode* GraphNode = CreateNode(SoundSubmix, NodePosX, NodePosY, bSelectNewNode);
120 Вызывает GraphNode->AutowireNewNode(FromPin)
122 Вызывает NotifyGraphChanged()
```

<a id="sym-1004774"></a>

## USoundSubmixGraph::IsSubmixDisplayed

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 125 · function

```
bool USoundSubmixGraph::IsSubmixDisplayed(USoundSubmixBase * SoundSubmix) const
```

AST · строки 125–128

```
127 Возвращает FindExistingNode(SoundSubmix) != nullptr
```

<a id="sym-1004775"></a>

## USoundSubmixGraph::LinkSoundSubmixes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 130 · function

```
void USoundSubmixGraph::LinkSoundSubmixes()
```

AST · строки 130–183

```
132 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
134   Объявляет — USoundSubmixGraphNode* Node = CastChecked<USoundSubmixGraphNode>(Nodes[NodeIndex]);
136   Если (!Node->CheckRepresentsSoundSubmix())
138     Вызывает Node->SoundSubmix->Modify()
141     Перебор — for (USoundSubmixBase* ChildSubmix : Node->SoundSubmix->ChildSubmixes)
143       Если (ChildSubmix)
145         Вызывает ChildSubmix->Modify()
146         Если (USoundSubmixWithParentBase* SubmixWithParent = CastChecked<USoundSubmixWithParentBase>(ChildSubmix))
148           Записывает в SubmixWithParent->ParentSubmix значение nullptr
153     Вызывает Node->SoundSubmix->ChildSubmixes.Empty()
155     Если (UEdGraphPin* ChildPin = Node->GetChildPin())
157       Перебор — for (UEdGraphPin* GraphPin : ChildPin->LinkedTo)
161         Если (!GraphPin)
163           Переходит к следующей итерации — continue;
166         Объявляет — USoundSubmixGraphNode* ChildNode = CastChecked<USoundSubmixGraphNode>(GraphPin->GetOwningNode());
169         Объявляет — USoundSubmixWithParentBase* ChildSubmixWithParent = Cast<USoundSubmixWithParentBase>(ChildNode->SoundSubmix);
171         Если (ChildSubmixWithParent)
173           Вызывает Node->SoundSubmix->ChildSubmixes.Add(ChildNode->SoundSubmix)
174           Вызывает ChildSubmixWithParent->SetParentSubmix(Node->SoundSubmix)
179     Вызывает Node->SoundSubmix->PostEditChange()
180     Вызывает Node->SoundSubmix->MarkPackageDirty()
```

<a id="sym-1004776"></a>

## USoundSubmixGraph::RefreshGraphLinks

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 185 · function

```
void USoundSubmixGraph::RefreshGraphLinks()
```

AST · строки 185–228

```
187 Вызывает Modify()
189 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
191   Объявляет — USoundSubmixGraphNode* Node = CastChecked<USoundSubmixGraphNode>(Nodes[NodeIndex]);
193   Если (!Node->CheckRepresentsSoundSubmix())
195     Объявляет — UEdGraphPin* ChildPin = Node->GetChildPin();
197     Вызывает Node->Modify()
199     Вызывает ChildPin->BreakAllPinLinks()
201     Если (Node->SoundSubmix)
203       Цикл — for (int32 ChildIndex = 0; ChildIndex < Node->SoundSubmix->ChildSubmixes.Num(); ChildIndex++)
205         Объявляет — USoundSubmixBase* ChildSubmix = Node->SoundSubmix->ChildSubmixes[ChildIndex];
207         Если (ChildSubmix)
209           Объявляет — USoundSubmixGraphNode* ChildNode = FindExistingNode(ChildSubmix);
211           Если (!ChildNode)
214             Вызывает ConstructNodes(ChildSubmix, Node->NodePosX + 400, Node->NodePosY)
215             Записывает в ChildNode значение FindExistingNode(ChildSubmix)
218           Вызывает ChildPin->MakeLinkTo(ChildNode->GetParentPin())
223     Вызывает Node->PostEditChange()
227 Вызывает NotifyGraphChanged()
```

<a id="sym-1004777"></a>

## USoundSubmixGraph::RecursivelyRemoveNodes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 230 · function

```
void USoundSubmixGraph::RecursivelyRemoveNodes(const TSet<UObject * > NodesToRemove)
```

AST · строки 230–245

```
232 Вызывает Modify()
234 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(NodesToRemove); NodeIt; ++NodeIt)
236   Объявляет — USoundSubmixGraphNode* Node = Cast<USoundSubmixGraphNode>(*NodeIt);
238   Если (Node && Node->CanUserDeleteNode())
240     Вызывает RecursivelyRemoveNode(Node)
244 Вызывает LinkSoundSubmixes()
```

<a id="sym-1004778"></a>

## USoundSubmixGraph::ConstructNodes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 247 · function

```
int32 USoundSubmixGraph::ConstructNodes(USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 247–258

```
249 Вызывает check(SoundSubmix)
251 Объявляет — TMap<USoundSubmixBase*, int32> ChildCounts;
253 Вызывает RecursivelyGatherChildCounts(SoundSubmix, ChildCounts)
255 Объявляет — USoundSubmixGraphNode* GraphNode = CreateNode(SoundSubmix, NodePosX, NodePosY, bSelectNewNode);
257 Возвращает RecursivelyConstructChildNodes(GraphNode, ChildCounts)
```

<a id="sym-1004779"></a>

## USoundSubmixGraph::RecursivelyGatherChildCounts

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 260 · function

```
int32 USoundSubmixGraph::RecursivelyGatherChildCounts(USoundSubmixBase * ParentSubmix,TMap<USoundSubmixBase *,int32> & OutChildCounts)
```

AST · строки 260–279

```
262 Объявляет — int32 ChildSize = 0;
264 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentSubmix->ChildSubmixes.Num(); ChildIndex++)
266   Если (ParentSubmix->ChildSubmixes[ChildIndex])
268     Обновляет ChildSize операцией += с RecursivelyGatherChildCounts(ParentSubmix->ChildSubmixes[ChildIndex], OutChildCounts)
272 Если (ChildSize == 0)
274   Записывает в ChildSize значение 1
277 Вызывает OutChildCounts.Add(ParentSubmix, ChildSize)
278 Возвращает ChildSize
```

<a id="sym-1004780"></a>

## USoundSubmixGraph::RecursivelyConstructChildNodes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 281 · function

```
int32 USoundSubmixGraph::RecursivelyConstructChildNodes(USoundSubmixGraphNode * ParentNode,const TMap<USoundSubmixBase *,int32> & InChildCounts,bool bSelectNewNode)
```

AST · строки 281–305

```
283 Объявляет — static const int32 HorizontalSpacing = -400;
284 Объявляет — static const int32 VerticalSpacing = 100;
286 Объявляет — USoundSubmixBase* ParentSubmix = ParentNode->SoundSubmix;
287 Объявляет — int32 TotalChildSizeY = InChildCounts.FindChecked(ParentSubmix) * VerticalSpacing;
288 Объявляет — int32 NodeStartY = ParentNode->NodePosY - (TotalChildSizeY * 0.5f) + (VerticalSpacing * 0.5f);
289 Объявляет — int32 NodePosX = ParentNode->NodePosX + HorizontalSpacing;
291 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentSubmix->ChildSubmixes.Num(); ChildIndex++)
293   Если (ParentSubmix->ChildSubmixes[ChildIndex])
295     Объявляет — const int32 ChildCount = InChildCounts.FindChecked(ParentSubmix->ChildSubmixes[ChildIndex]);
296     Объявляет — int32 NodePosY = NodeStartY + (ChildCount * VerticalSpacing * 0.5f) - (VerticalSpacing * 0.5f);
297     Объявляет — USoundSubmixGraphNode* ChildNode = CreateNode(ParentSubmix->ChildSubmixes[ChildIndex], NodePosX, NodePosY, bSelectNewNode);
298     Вызывает ParentNode->GetChildPin()->MakeLinkTo(ChildNode->GetParentPin())
299     Вызывает RecursivelyConstructChildNodes(ChildNode, InChildCounts)
300     Обновляет NodeStartY операцией += с ChildCount * VerticalSpacing
304 Возвращает TotalChildSizeY
```

<a id="sym-1004781"></a>

## USoundSubmixGraph::RecursivelyRemoveNode

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 307 · function

```
void USoundSubmixGraph::RecursivelyRemoveNode(USoundSubmixGraphNode * ParentNode)
```

AST · строки 307–319

```
309 Объявляет — UEdGraphPin* ChildPin = ParentNode->GetChildPin();
311 Цикл — for (int32 ChildIndex = ChildPin->LinkedTo.Num() - 1; ChildIndex >= 0; ChildIndex--)
313   Объявляет — USoundSubmixGraphNode* ChildNode = CastChecked<USoundSubmixGraphNode>(ChildPin->LinkedTo[ChildIndex]->GetOwningNode());
314   Вызывает RecursivelyRemoveNode(ChildNode)
317 Вызывает ParentNode->Modify()
318 Вызывает RemoveNode(ParentNode)
```

<a id="sym-1004782"></a>

## USoundSubmixGraph::RemoveAllNodes

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 321 · function

```
void USoundSubmixGraph::RemoveAllNodes()
```

AST · строки 321–329

```
323 Объявляет — TArray<UEdGraphNode*> NodesToRemove = Nodes;
324 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
326   Вызывает NodesToRemove[NodeIndex]->Modify()
327   Вызывает RemoveNode(NodesToRemove[NodeIndex])
```

<a id="sym-1004783"></a>

## USoundSubmixGraph::CreateNode

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 331 · function

```
USoundSubmixGraphNode * USoundSubmixGraph::CreateNode(USoundSubmixBase * SoundSubmix,int32 NodePosX,int32 NodePosY,bool bSelectNewNode)
```

AST · строки 331–345

```
333 Объявляет — USoundSubmixGraphNode* GraphNode = FindExistingNode(SoundSubmix);
335 Если (!GraphNode)
337   Объявляет — FGraphNodeCreator<USoundSubmixGraphNode> NodeCreator(*this);
338   Записывает в GraphNode значение NodeCreator.CreateNode(bSelectNewNode)
339   Записывает в GraphNode->SoundSubmix значение SoundSubmix
340   Записывает в GraphNode->NodePosX значение NodePosX
341   Записывает в GraphNode->NodePosY значение NodePosY
342   Вызывает NodeCreator.Finalize()
344 Возвращает GraphNode
```

<a id="sym-1004784"></a>

## USoundSubmixGraph::FindExistingNode

Source/Editor/AudioEditor/Private/SoundSubmixGraph.cpp, строка 347 · function

```
USoundSubmixGraphNode * USoundSubmixGraph::FindExistingNode(USoundSubmixBase * SoundSubmix) const
```

AST · строки 347–359

```
349 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
351   Объявляет — USoundSubmixGraphNode* Node = CastChecked<USoundSubmixGraphNode>(Nodes[NodeIndex]);
352   Если (Node->SoundSubmix == SoundSubmix)
354     Возвращает Node
358 Возвращает nullptr
```

<a id="sym-1004785"></a>

## SSubmixGraphNode::Construct

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 43 · function

```
void SSubmixGraphNode::Construct(const FArguments & InArgs,UEdGraphNode * InGraphNode)
```

AST · строки 43–54

```
45 Записывает в SubmixBase значение InArgs._SubmixBase
46 Записывает в SubmixNodeUserWidget значение InArgs._SubmixNodeUserWidget
48 Если (SubmixNodeUserWidget.IsValid())
50   Вызывает ISoundSubmixWidgetInterface::Execute_OnConstructed(SubmixNodeUserWidget.Get(), SubmixBase.Get())
52 Записывает в GraphNode значение InGraphNode
53 Вызывает UpdateGraphNode()
```

<a id="sym-1004786"></a>

## SSubmixGraphNode::CreateNodeContentArea

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 56 · function

```
TSharedRef<SWidget> SSubmixGraphNode::CreateNodeContentArea()
```

AST · строки 56–108

```
58 Если (SubmixNodeUserWidget.IsValid())
61   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 3)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ SubmixNodeUserWidget->TakeWidget() ] ] ]
103 Иначе
105   Возвращает SGraphNode::CreateNodeContentArea()
```

<a id="sym-1004787"></a>

## USoundSubmixGraphNode::USoundSubmixGraphNode

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 112 · function

```
USoundSubmixGraphNode::USoundSubmixGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 112–117

```
113 Инициализирует — : Super(ObjectInitializer) , ChildPin(NULL) , ParentPin(NULL)
116 Пустое тело функции.
```

<a id="sym-1004788"></a>

## USoundSubmixGraphNode::CheckRepresentsSoundSubmix

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 119 · function

```
bool USoundSubmixGraphNode::CheckRepresentsSoundSubmix()
```

AST · строки 119–155

```
121 Если (!SoundSubmix)
123   Возвращает false
126 Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildPin->LinkedTo.Num(); ChildIndex++)
128   Объявляет — USoundSubmixGraphNode* ChildNode = CastChecked<USoundSubmixGraphNode>(ChildPin->LinkedTo[ChildIndex]->GetOwningNode());
129   Если (!SoundSubmix->ChildSubmixes.Contains(ChildNode->SoundSubmix))
131     Возвращает false
135 Цикл — for (int32 ChildIndex = 0; ChildIndex < SoundSubmix->ChildSubmixes.Num(); ChildIndex++)
137   Объявляет — bool bFoundChild = false;
138   Цикл — for (int32 NodeChildIndex = 0; NodeChildIndex < ChildPin->LinkedTo.Num(); NodeChildIndex++)
140     Объявляет — USoundSubmixGraphNode* ChildNode = CastChecked<USoundSubmixGraphNode>(ChildPin->LinkedTo[NodeChildIndex]->GetOwningNode());
141     Если (ChildNode->SoundSubmix == SoundSubmix->ChildSubmixes[ChildIndex])
143       Записывает в bFoundChild значение true
144       Выходит из ближайшего цикла или switch — break;
148   Если (!bFoundChild)
150     Возвращает false
154 Возвращает true
```

<a id="sym-1004789"></a>

## USoundSubmixGraphNode::GetNodeTitleColor

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 157 · function

```
FLinearColor USoundSubmixGraphNode::GetNodeTitleColor() const
```

Возвращает результат Audio::GetColorForSubmixType с аргументами SoundSubmix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Audio::GetColorForSubmixType(SoundSubmix)
```

<a id="sym-1004790"></a>

## USoundSubmixGraphNode::AllocateDefaultPins

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 162 · function

```
void USoundSubmixGraphNode::AllocateDefaultPins()
```

AST · строки 162–172

```
164 Вызывает check(Pins.Num() == 0)
166 Записывает в ChildPin значение CreatePin(EGPD_Input, Audio::GetNameForSubmixType(SoundSubmix), *LOCTEXT("SoundSubmixGraphNode_Input", "Input").ToString())
168 Если (USoundSubmixWithParentBase* NonEndpointSubmix = Cast<USoundSubmixWithParentBase>(SoundSubmix))
170   Записывает в ParentPin значение CreatePin(EGPD_Output, Audio::GetNameForSubmixType(SoundSubmix), *LOCTEXT("SoundSubmixGraphNode_Output", "Output").ToString())
```

<a id="sym-1004791"></a>

## USoundSubmixGraphNode::AutowireNewNode

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 174 · function

```
void USoundSubmixGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 174–189

```
176 Если (FromPin)
178   Объявляет — const USoundSubmixGraphSchema* Schema = CastChecked<USoundSubmixGraphSchema>(GetSchema());
180   Если (FromPin->Direction == EGPD_Input)
182     Вызывает Schema->TryCreateConnection(FromPin, ParentPin)
184   Иначе
186     Вызывает Schema->TryCreateConnection(FromPin, ChildPin)
```

<a id="sym-1004792"></a>

## USoundSubmixGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 191 · function

```
bool USoundSubmixGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 191–194

```
193 Возвращает Schema->IsA(USoundSubmixGraphSchema::StaticClass())
```

<a id="sym-1004793"></a>

## USoundSubmixGraphNode::CanUserDeleteNode

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 196 · function

```
bool USoundSubmixGraphNode::CanUserDeleteNode() const
```

AST · строки 196–223

```
198 Вызывает check(GEditor)
199 Объявляет — UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
200 Объявляет — TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(SoundSubmix);
201 Перебор — for (IAssetEditorInstance* Editor : SubmixEditors)
203   Если (!Editor)
205     Переходит к следующей итерации — continue;
208   Объявляет — FSoundSubmixEditor* SubmixEditor = static_cast<FSoundSubmixEditor*>(Editor);
209   Если (UEdGraph* Graph = SubmixEditor->GetGraph())
211     Если (SoundSubmix->SoundSubmixGraph == Graph)
213       Объявляет — USoundSubmixBase* RootSubmix = CastChecked<USoundSubmixGraph>(Graph)->GetRootSoundSubmix();
214       Если (RootSubmix == SoundSubmix)
216         Возвращает false
222 Возвращает UEdGraphNode::CanUserDeleteNode()
```

<a id="sym-1004794"></a>

## USoundSubmixGraphNode::GetNodeTitle

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 225 · function

```
FText USoundSubmixGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 225–235

```
227 Если (SoundSubmix)
229   Возвращает FText::FromString(SoundSubmix->GetName())
231 Иначе
233   Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-1004795"></a>

## USoundSubmixGraphNode::CreateVisualWidget

Source/Editor/AudioEditor/Private/SoundSubmixGraphNode.cpp, строка 237 · function

```
TSharedPtr<SGraphNode> USoundSubmixGraphNode::CreateVisualWidget()
```

AST · строки 237–262

```
239 Если (UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr)
241   Если (USoundSubmixBase* SubmixBase = Cast<USoundSubmixBase>(SoundSubmix))
243     Если (UAudioWidgetSubsystem* AudioWidgetSubsystem = GEngine ? GEngine->GetEngineSubsystem<UAudioWidgetSubsystem>() : nullptr)
245       Объявляет — TArray<UUserWidget*> UserWidgets = AudioWidgetSubsystem->CreateUserWidgets(*World, USoundSubmixWidgetInterface::StaticClass());
246       Если (!UserWidgets.IsEmpty())
250         Записывает в SubmixNodeUserWidget значение UserWidgets[0]
255     Возвращает SNew(SSubmixGraphNode, this) .SubmixBase(SubmixBase) .SubmixNodeUserWidget(SubmixNodeUserWidget)
261 Возвращает nullptr
```

<a id="sym-1004796"></a>

## FSoundSubmixGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 46 · function

```
FConnectionDrawingPolicy * FSoundSubmixGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 46–60

```
55 Если (Schema->IsA(USoundSubmixGraphSchema::StaticClass()))
57   Возвращает new FSoundSubmixGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
59 Возвращает nullptr
```

<a id="sym-1004797"></a>

## FSoundSubmixGraphConnectionDrawingPolicy::FSoundSubmixGraphConnectionDrawingPolicy

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 62 · function

```
FSoundSubmixGraphConnectionDrawingPolicy::FSoundSubmixGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 62–68

```
63 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
66 Записывает в ActiveWireThickness значение Settings->TraceAttackWireThickness
67 Записывает в InactiveWireThickness значение Settings->TraceReleaseWireThickness
```

<a id="sym-1004798"></a>

## FSoundSubmixGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 71 · function

```
void FSoundSubmixGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & OutParams)
```

AST · строки 71–109

```
73 Если (!(OutputPin && InputPin && GraphObj))
75   Завершает вызов без значения
78 Записывает в OutParams.AssociatedPin1 значение InputPin
79 Записывает в OutParams.AssociatedPin2 значение OutputPin
82 Объявляет — const UEdGraphSchema* Schema = GraphObj->GetSchema();
84 Записывает в OutParams.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
86 Объявляет — bool bExecuted = false;
88 Объявляет — USoundSubmixBase* InputSubmix = OutputPin ? CastChecked<USoundSubmixGraphNode>(OutputPin->GetOwningNode())->SoundSubmix : nullptr;
89 Объявляет — USoundSubmixBase* OutputSubmix = InputPin ? CastChecked<USoundSubmixGraphNode>(InputPin->GetOwningNode())->SoundSubmix : nullptr;
92 Если (FExecPairingMap* PredecessorMap = PredecessorNodes.Find(OutputPin->GetOwningNode()))
94   Если (FTimePair* Times = PredecessorMap->Find(InputPin->GetOwningNode()))
96     Записывает в bExecuted значение true
98     Записывает в OutParams.WireThickness значение ActiveWireThickness
99     Записывает в OutParams.WireColor значение Audio::GetColorForSubmixType(OutputSubmix)
100     Записывает в OutParams.bDrawBubbles значение Audio::IsConnectionPerformingSoundfieldConversion(InputSubmix, OutputSubmix)
104 Если (!bExecuted)
106   Записывает в OutParams.WireColor значение Audio::GetColorForSubmixType(InputSubmix)
107   Записывает в OutParams.WireThickness значение InactiveWireThickness
```

<a id="sym-1004799"></a>

## FSoundSubmixGraphSchemaAction_NewNode::PerformAction

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 111 · function

```
UEdGraphNode * FSoundSubmixGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 111–115

```
113 Вызывает FSoundSubmixEditorUtilities::CreateSoundSubmix(ParentGraph, FromPin, FDeprecateSlateVector2D(Location), NewSoundSubmixName)
114 Возвращает nullptr
```

<a id="sym-1004800"></a>

## USoundSubmixGraphSchema::USoundSubmixGraphSchema

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 117 · function

```
USoundSubmixGraphSchema::USoundSubmixGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 117–120

```
118 Инициализирует — : Super(ObjectInitializer)
119 Пустое тело функции.
```

<a id="sym-1004801"></a>

## USoundSubmixGraphSchema::ConnectionCausesLoop

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 122 · function

```
bool USoundSubmixGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 122–145

```
124 Объявляет — USoundSubmixGraphNode* InputNode = CastChecked<USoundSubmixGraphNode>(InputPin->GetOwningNode());
125 Объявляет — USoundSubmixGraphNode* OutputNode = CastChecked<USoundSubmixGraphNode>(OutputPin->GetOwningNode());
128 Если (const UAudioSettings* Settings = GetDefault<UAudioSettings>())
130   Если (USoundSubmix* MasterSubmix = Cast<USoundSubmix>(Settings->MasterSubmix.TryLoad()))
132     Если (OutputNode->SoundSubmix == MasterSubmix)
134       Возвращает true
137     Если (SubmixUtils::FindInGraph(MasterSubmix, OutputNode->SoundSubmix, false))
139       Возвращает true
144 Возвращает SubmixUtils::FindInGraph(OutputNode->SoundSubmix, InputNode->SoundSubmix, false)
```

<a id="sym-1004802"></a>

## USoundSubmixGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 147 · function

```
void USoundSubmixGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 147–184

```
149 Записывает в OutOkIcon значение true
150 Записывает в OutTooltipText значение LOCTEXT("DropSoundSubmix", "Add Submix to Graph.").ToString()
152 Если (HoverGraph)
154   Объявляет — TArray<USoundSubmixGraphNode*> SubmixNodes;
155   Вызывает HoverGraph->GetNodesOfClass<USoundSubmixGraphNode>(SubmixNodes)
156   Перебор — for (USoundSubmixGraphNode* SubmixNode : SubmixNodes)
158     Если (SubmixNode && SubmixNode->SoundSubmix)
160       Объявляет — auto MatchesSubmix = [&](const FAssetData& Asset) { return Asset.GetFullName() == SubmixNode->SoundSubmix->GetFullName(); };
165       Если (Assets.ContainsByPredicate(MatchesSubmix))
167         Записывает в OutOkIcon значение false
168         Записывает в OutTooltipText значение LOCTEXT("SoundSubmixInGraph", "Selected asset or assets already in graph.").ToString()
169         Выходит из ближайшего цикла или switch — break;
175 Перебор — for (const FAssetData& Data : Assets)
177   Если (!Data.IsInstanceOf(USoundSubmixBase::StaticClass()))
179     Записывает в OutOkIcon значение false
180     Записывает в OutTooltipText значение LOCTEXT("NotASoundSubmix", "Asset(s) must all be Submixes.").ToString()
181     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1004803"></a>

## USoundSubmixGraphSchema::GetAssetsGraphHoverMessage::__anon80051ea20102

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 161 · function

```
USoundSubmixGraphSchema::GetAssetsGraphHoverMessage::__anon80051ea20102(const FAssetData& Asset)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&]
162 Возвращает Asset.GetFullName() == SubmixNode->SoundSubmix->GetFullName()
```

<a id="sym-1004804"></a>

## USoundSubmixGraphSchema::GetGraphContextActions

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 186 · function

```
void USoundSubmixGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 186–194

```
188 Объявляет — const FText Name = LOCTEXT("NewSoundSubmix", "New Sound Submix");
189 Объявляет — const FText ToolTip = LOCTEXT("NewSoundSubmixTooltip", "Create a new sound submix");
191 Объявляет — TSharedPtr<FSoundSubmixGraphSchemaAction_NewNode> NewAction(new FSoundSubmixGraphSchemaAction_NewNode(FText::GetEmpty(), Name, ToolTip, 0));
193 Вызывает ContextMenuBuilder.AddAction(NewAction)
```

<a id="sym-1004805"></a>

## USoundSubmixGraphSchema::GetContextMenuActions

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 196 · function

```
void USoundSubmixGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 196–209

```
198 Если (Context->Node)
200   Объявляет — const USoundSubmixGraphNode* SoundGraphNode = Cast<const USoundSubmixGraphNode>(Context->Node);
202   Объявляет — FToolMenuSection& Section = Menu->AddSection("SoundSubmixGraphSchemaNodeActions", LOCTEXT("ClassActionsMenuHeader", "SoundSubmix Actions"));
203   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
204   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
```

<a id="sym-1004806"></a>

## USoundSubmixGraphSchema::CanCreateConnection

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 211 · function

```
const FPinConnectionResponse USoundSubmixGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 211–334

```
214 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
216   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
220 Объявляет — const UEdGraphPin* InputPin = nullptr;
221 Объявляет — const UEdGraphPin* OutputPin = nullptr;
223 Если (!CategorizePinsByDirection(PinA, PinB, /*out*/ InputPin, /*out*/ OutputPin))
225   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatible", "Directions are not compatible"))
229 Объявляет — USoundSubmixBase* InputSubmix = CastChecked<USoundSubmixGraphNode>(OutputPin->GetOwningNode())->SoundSubmix;
230 Объявляет — USoundSubmixBase* OutputSubmix = CastChecked<USoundSubmixGraphNode>(InputPin->GetOwningNode())->SoundSubmix;
233 Если (InputSubmix->IsDynamic( false /*bIncludeAncestors*/ ))
235   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SubmixIsDynamic", "Submix you are trying to connect from is dynamic and shouldn't have any static parents"))
239 Если (!InputSubmix->IsA<USoundSubmixWithParentBase>())
241   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SubmixIsEndpoint", "Submix you are trying to connect from is an endpoint."))
245 Если (InputSubmix->IsA<USoundfieldSubmix>() && (OutputSubmix->IsA<USoundfieldSubmix>() || OutputSubmix->IsA<USoundfieldEndpointSubmix>()))
247   Объявляет — USoundfieldSubmix* InputSoundfieldSubmix = Cast<USoundfieldSubmix>(InputSubmix);
248   Объявляет — USoundfieldSubmix* OutputSoundfieldSubmix = Cast<USoundfieldSubmix>(OutputSubmix);
250   Объявляет — ISoundfieldFactory* InputFactory = InputSoundfieldSubmix->GetSoundfieldFactoryForSubmix();
251   Объявляет — ISoundfieldFactory* OutputFactory = nullptr;
253   Объявляет — const USoundfieldEncodingSettingsBase* InputEncodingSettings = InputSoundfieldSubmix->GetEncodingSettings();
254   Объявляет — const USoundfieldEncodingSettingsBase* OutputEncodingSettings = nullptr;
256   Если (!OutputSoundfieldSubmix)
258     Объявляет — USoundfieldEndpointSubmix* SoundfieldEndpointSubmixB = CastChecked<USoundfieldEndpointSubmix>(OutputSubmix);
259     Записывает в OutputFactory значение SoundfieldEndpointSubmixB->GetSoundfieldEndpointForSubmix()
260     Записывает в OutputEncodingSettings значение SoundfieldEndpointSubmixB->GetEncodingSettings()
262   Иначе
264     Записывает в OutputFactory значение OutputSoundfieldSubmix->GetSoundfieldFactoryForSubmix()
265     Записывает в OutputEncodingSettings значение OutputSoundfieldSubmix->GetEncodingSettings()
268   Если (InputFactory && OutputFactory)
270     Если (!InputEncodingSettings)
272       Записывает в InputEncodingSettings значение InputFactory->GetDefaultEncodingSettings()
275     Если (!InputEncodingSettings)
277       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SoundfieldSubmixSourceIsInvalid", "Submix you are trying to connect from does not specify default settings. Please implement ISoundfieldFactory::GetDefaultEncodingSettings."))
280     Объявляет — TUniquePtr<ISoundfieldEncodingSettingsProxy> InputEncodingSettingsProxy = InputEncodingSettings->GetProxy();
282     Если (!InputEncodingSettingsProxy)
284       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SourceSoundfieldEncodingSettingsAreInvalid", "Submix you are trying to connect from failed to generate a proxy of it's settings. Please check USoundfieldEncodingSettingsBase::GetProxy()."))
288     Если (!OutputEncodingSettings)
290       Записывает в OutputEncodingSettings значение OutputFactory->GetDefaultEncodingSettings()
293     Если (!OutputEncodingSettings)
295       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SoundfieldSubmixDestIsInvalid", "Submix you are trying to connect to does not specify default settings. Please implement ISoundfieldFactory::GetDefaultEncodingSettings."))
298     Объявляет — TUniquePtr<ISoundfieldEncodingSettingsProxy> OutputEncodingSettingsProxy = OutputEncodingSettings->GetProxy();
300     Если (!OutputEncodingSettingsProxy)
302       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("DestSoundfieldEncodingSettingsAreInvalid", "Submix you are trying to connect to failed to generate a proxy of it's settings. Please check USoundfieldEncodingSettingsBase::GetProxy()."))
305     Объявляет — const bool bAreSoundfieldsCompatible = InputFactory->CanTranscodeToSoundfieldFormat(OutputFactory->GetSoundfieldFormatName(), *OutputEncodingSettingsProxy) || OutputFactory->CanTranscodeFromSoundfieldFormat(InputFactory->GetSoundfieldFormatName(), *InputEncodingSettingsProxy);
306     Если (!bAreSoundfieldsCompatible)
308       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("SoundfieldSubmixesAreIncompatible", "These two submixes have incompatible types."))
313 Если (ConnectionCausesLoop(InputPin, OutputPin))
315   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop"))
319 Если (OutputPin->LinkedTo.Num() > 0)
321   Объявляет — ECanCreateConnectionResponse ReplyBreakInputs;
322   Если (OutputPin == PinA)
324     Записывает в ReplyBreakInputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
326   Иначе
328     Записывает в ReplyBreakInputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
330   Возвращает FPinConnectionResponse(ReplyBreakInputs, LOCTEXT("ConnectionReplace", "Replace existing connections"))
333 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, FText::GetEmpty())
```

<a id="sym-1004807"></a>

## USoundSubmixGraphSchema::TryCreateConnection

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 336 · function

```
bool USoundSubmixGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 336–366

```
338 Вызывает check(PinA)
339 Вызывает check(PinB)
341 Объявляет — bool bModified = UEdGraphSchema::TryCreateConnection(PinA, PinB);
343 Если (bModified)
345   Объявляет — USoundSubmixGraph* Graph = CastChecked<USoundSubmixGraph>(PinA->GetOwningNode()->GetGraph());
346   Вызывает Graph->LinkSoundSubmixes()
348   Объявляет — USoundSubmixBase* SubmixA = CastChecked<USoundSubmixGraphNode>(PinA->GetOwningNode())->SoundSubmix;
349   Объявляет — USoundSubmixBase* SubmixB = CastChecked<USoundSubmixGraphNode>(PinB->GetOwningNode())->SoundSubmix;
351   Объявляет — USoundSubmixWithParentBase* SubmixWithParentA = Cast<USoundSubmixWithParentBase>(SubmixA);
352   Объявляет — USoundSubmixWithParentBase* SubmixWithParentB = Cast<USoundSubmixWithParentBase>(SubmixA);
355   Если (Graph->GetRootSoundSubmix() == SubmixA && SubmixWithParentA && SubmixWithParentA->ParentSubmix != nullptr)
357     Вызывает Graph->SetRootSoundSubmix(SubmixWithParentA->ParentSubmix)
359   Иначе
359     Если (Graph->GetRootSoundSubmix() == SubmixB && SubmixWithParentB && SubmixWithParentB->ParentSubmix != nullptr)
361       Вызывает Graph->SetRootSoundSubmix(SubmixWithParentB->ParentSubmix)
365 Возвращает bModified
```

<a id="sym-1004808"></a>

## USoundSubmixGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 368 · function

```
bool USoundSubmixGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 368–371

```
370 Возвращает true
```

<a id="sym-1004809"></a>

## USoundSubmixGraphSchema::GetPinTypeColor

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 373 · function

```
FLinearColor USoundSubmixGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

Возвращает результат Audio::GetColorForSubmixType с аргументами PinType.PinCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает Audio::GetColorForSubmixType(PinType.PinCategory)
```

<a id="sym-1004810"></a>

## USoundSubmixGraphSchema::BreakNodeLinks

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 378 · function

```
void USoundSubmixGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 378–383

```
380 Вызывает Super::BreakNodeLinks(TargetNode)
382 Вызывает CastChecked<USoundSubmixGraph>(TargetNode.GetGraph())->LinkSoundSubmixes()
```

<a id="sym-1004811"></a>

## USoundSubmixGraphSchema::BreakPinLinks

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 385 · function

```
void USoundSubmixGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 385–432

```
387 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakPinLinks", "Break Pin Links") );
389 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
392 Если (bSendsNodeNotifcation)
394   Если (USoundSubmixGraphNode* GraphNode = Cast<USoundSubmixGraphNode>(TargetPin.GetOwningNode()))
397     Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Input)
400       Объявляет — USoundSubmixBase* OutputSubmix = GraphNode->SoundSubmix;
403       Перебор — for (USoundSubmixBase* InputSubmix : OutputSubmix->ChildSubmixes)
405         Если (USoundSubmixWithParentBase* SubmixWithParent = Cast<USoundSubmixWithParentBase>(InputSubmix))
407           Записывает в SubmixWithParent->ParentSubmix значение nullptr
408           Вызывает SubmixWithParent->PostEditChange()
412       Вызывает OutputSubmix->ChildSubmixes.Reset()
413       Вызывает OutputSubmix->PostEditChange()
415     Иначе
415       Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Output)
418         Объявляет — USoundSubmixWithParentBase* InputSubmix = CastChecked<USoundSubmixWithParentBase>(GraphNode->SoundSubmix);
419         Объявляет — USoundSubmixBase* OutputSubmix = InputSubmix->ParentSubmix;
420         Вызывает check(OutputSubmix)
422         Вызывает OutputSubmix->ChildSubmixes.Remove(InputSubmix)
423         Записывает в InputSubmix->ParentSubmix значение nullptr
425         Вызывает OutputSubmix->PostEditChange()
426         Вызывает InputSubmix->PostEditChange()
430   Вызывает CastChecked<USoundSubmixGraph>(TargetPin.GetOwningNode()->GetGraph())->LinkSoundSubmixes()
```

<a id="sym-1004812"></a>

## USoundSubmixGraphSchema::BreakSinglePinLink

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 434 · function

```
void USoundSubmixGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 434–459

```
436 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "GraphEd_BreakSinglePinLink", "Break Pin Link") );
437 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
440 Объявляет — UEdGraphPin* InputPin = nullptr;
441 Объявляет — UEdGraphPin* OutputPin = nullptr;
443 Если (!CategorizePinsByDirection(SourcePin, TargetPin, /*out*/ InputPin, /*out*/ OutputPin))
445   Завершает вызов без значения
449 Объявляет — USoundSubmixBase* InputSubmix = CastChecked<USoundSubmixGraphNode>(OutputPin->GetOwningNode())->SoundSubmix;
450 Объявляет — USoundSubmixBase* OutputSubmix = CastChecked<USoundSubmixGraphNode>(InputPin->GetOwningNode())->SoundSubmix;
452 Если (USoundSubmixWithParentBase* SubmixWithParent = CastChecked<USoundSubmixWithParentBase>(InputSubmix))
454   Записывает в SubmixWithParent->ParentSubmix значение nullptr
455   Вызывает SubmixWithParent->PostEditChange()
458 Вызывает CastChecked<USoundSubmixGraph>(SourcePin->GetOwningNode()->GetGraph())->LinkSoundSubmixes()
```

<a id="sym-1004813"></a>

## USoundSubmixGraphSchema::DroppedAssetsOnGraph

Source/Editor/AudioEditor/Private/SoundSubmixGraphSchema.cpp, строка 461 · function

```
void USoundSubmixGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 461–527

```
463 Вызывает check(GEditor)
464 Вызывает check(Graph)
466 Объявляет — USoundSubmixGraph* SoundSubmixGraph = CastChecked<USoundSubmixGraph>(Graph);
467 Объявляет — TSet<IAssetEditorInstance*> Editors;
468 Объявляет — TSet<USoundSubmixBase*> UndisplayedSubmixes;
469 Перебор — for (const FAssetData& Asset : Assets)
471   Если (USoundSubmixBase* SoundSubmix = Cast<USoundSubmixBase>(Asset.GetAsset()))
474     Объявляет — USoundSubmixWithParentBase* SubmixWithParent = Cast<USoundSubmixWithParentBase>(SoundSubmix);
475     Цикл с условием — while (SubmixWithParent && SubmixWithParent->ParentSubmix != nullptr)
477       Записывает в SoundSubmix значение SubmixWithParent->ParentSubmix
478       Записывает в SubmixWithParent значение Cast<USoundSubmixWithParentBase>(SoundSubmix)
481     Если (!SoundSubmixGraph->IsSubmixDisplayed(SoundSubmix))
483       Объявляет — UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
484       Объявляет — TArray<IAssetEditorInstance*> SubmixEditors = EditorSubsystem->FindEditorsForAsset(SoundSubmix);
485       Перебор — for (IAssetEditorInstance* Editor : SubmixEditors)
487         Если (Editor)
489           Вызывает Editors.Add(Editor)
492       Вызывает UndisplayedSubmixes.Add(SoundSubmix)
497 Если (UndisplayedSubmixes.Num() > 0)
499   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SoundSubmixEditorDropSubmixes", "Sound Submix Editor: Drag and Drop Sound Submix"));
501   Перебор — for (IAssetEditorInstance* Editor : Editors)
503     Вызывает check(Editor)
504     Объявляет — FSoundSubmixEditor* SubmixEditor = static_cast<FSoundSubmixEditor*>(Editor);
508     Если (SubmixEditor->GetGraph() != Graph)
510       Вызывает Editor->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
515   Если (USoundSubmixBase* RootSubmix = SoundSubmixGraph->GetRootSoundSubmix())
517     Объявляет — UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
518     Если (IAssetEditorInstance* EditorInstance = EditorSubsystem->FindEditorForAsset(RootSubmix, false /* bFocusIfOpen */))
520       Объявляет — FSoundSubmixEditor* SubmixEditor = static_cast<FSoundSubmixEditor*>(EditorInstance);
521       Вызывает SoundSubmixGraph->AddDroppedSoundSubmixes(UndisplayedSubmixes, GraphPosition.X, GraphPosition.Y)
522       Вызывает SubmixEditor->AddMissingEditableSubmixes()
523       Вызывает SubmixEditor->SelectSubmixes(UndisplayedSubmixes)
```

<a id="sym-1004814"></a>

## FNameSelectorGenerator::SetWeakThis

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 34 · function

```
void FNameSelectorGenerator::SetWeakThis(TWeakPtr<FNameSelectorGenerator> && InWeakThis)
```

AST · строки 34–38

```
36 Вызывает checkSlow(InWeakThis.IsValid() && !WeakThis.IsValid())
37 Записывает в WeakThis значение MoveTemp(InWeakThis)
```

<a id="sym-1004815"></a>

## FNameSelectorGenerator::GetComboBoxContent

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 40 · function

```
FText FNameSelectorGenerator::GetComboBoxContent() const
```

AST · строки 40–44

```
42 Объявляет — FName DesiredName = CachedCallbacks.GetCurrentlySelectedName();
43 Возвращает FText::FromName(DesiredName)
```

<a id="sym-1004816"></a>

## FNameSelectorGenerator::GetComboBoxToolTip

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 47 · function

```
FText FNameSelectorGenerator::GetComboBoxToolTip() const
```

AST · строки 47–50

```
49 Возвращает FText::FromString(CachedCallbacks.GetTooltipText())
```

<a id="sym-1004817"></a>

## FNameSelectorGenerator::MakeNameSelectorWidget

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 52 · function

```
TSharedRef<SWidget> FNameSelectorGenerator::MakeNameSelectorWidget(TArray<FName> & InNameArray,FNameSelectorCallbacks && InCallbacks)
```

AST · строки 52–91

```
54 Вызывает CachedNameArray.Reset()
56 Перебор — for (FName& InName : InNameArray)
58   Вызывает CachedNameArray.Add(TSharedPtr<FName>(new FName(InName)))
61 Записывает в CachedCallbacks значение MoveTemp(InCallbacks)
63 Объявляет — FName CurrentlySelectedName = CachedCallbacks.GetCurrentlySelectedName();
64 Объявляет — TSharedPtr<FName> InitialSelectedName;
66 Перебор — for (TSharedPtr<FName>& NameSelection : CachedNameArray)
68   Если (*NameSelection == CurrentlySelectedName)
70     Записывает в InitialSelectedName значение NameSelection
71     Выходит из ближайшего цикла или switch — break;
75 Объявляет — TSharedRef<FNameSelectorGenerator> SharedThis = WeakThis.Pin().ToSharedRef();
77 Возвращает SNew(SComboBox<TSharedPtr<FName>>) .OnGenerateWidget(SharedThis, &FNameSelectorGenerator::HandleResponseComboBoxGenerateWidget) .OptionsSource(&CachedNameArray) .OnSelectionChanged(SharedThis, &FNameSelectorGenerator::OnSelectionChanged) .InitiallySelectedItem(InitialSelectedName) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ContentPadding(FMargin(2.0f, 2.0f)) .Content() [ SNew(STextBlock) .Text(SharedThis, &FNameSelectorGenerator::GetComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(SharedThis, &FNameSelectorGenerator::GetComboBoxToolTip) ]
```

<a id="sym-1004818"></a>

## FNameSelectorGenerator::OnSelectionChanged

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 93 · function

```
void FNameSelectorGenerator::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo)
```

AST · строки 93–98

```
95 Вызывает check(NameItem.IsValid())
97 Вызывает CachedCallbacks.OnNewNameSelected(*NameItem)
```

<a id="sym-1004819"></a>

## FNameSelectorGenerator::HandleResponseComboBoxGenerateWidget

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 100 · function

```
TSharedRef<SWidget> FNameSelectorGenerator::HandleResponseComboBoxGenerateWidget(TSharedPtr<FName> StringItem)
```

AST · строки 100–105

```
102 Возвращает SNew(STextBlock) .Text(FText::FromName(*StringItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1004820"></a>

## FNameSelectorGenerator::FNameSelectorGenerator

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 107 · function

```
FNameSelectorGenerator::FNameSelectorGenerator(FProtectedToken)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1004821"></a>

## FNameSelectorGenerator::MakeInstance

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 111 · function

```
TSharedRef<FNameSelectorGenerator> FNameSelectorGenerator::MakeInstance()
```

AST · строки 111–116

```
113 Объявляет — TSharedRef<FNameSelectorGenerator> Result = MakeShared<FNameSelectorGenerator>(FProtectedToken{});
114 Вызывает Result->SetWeakThis(Result.ToWeakPtr())
115 Возвращает Result
```

<a id="sym-1004822"></a>

## FSoundfieldSubmixDetailsCustomization::FSoundfieldSubmixDetailsCustomization

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 118 · function

```
FSoundfieldSubmixDetailsCustomization::FSoundfieldSubmixDetailsCustomization(FPrivateToken)
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-1004823"></a>

## FSoundfieldSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 122 · function

```
TSharedRef<IDetailCustomization> FSoundfieldSubmixDetailsCustomization::MakeInstance()
```

AST · строки 122–125

```
124 Возвращает MakeShared<FSoundfieldSubmixDetailsCustomization>(FPrivateToken{})
```

<a id="sym-1004824"></a>

## FSoundfieldSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 127 · function

```
void FSoundfieldSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 127–185

```
129 Если (!SoundfieldFormatNameSelectorGenerator)
131   Записывает в SoundfieldFormatNameSelectorGenerator значение FNameSelectorGenerator::MakeInstance()
134 Объявляет — IDetailCategoryBuilder& SoundfieldCategory = DetailLayout.EditCategory(TEXT("Soundfield"));
136 Объявляет — TSharedPtr<IPropertyHandle> EncodingFormatPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USoundfieldSubmix, SoundfieldEncodingFormat));
137 Объявляет — IDetailPropertyRow& EncodingFormatPropertyRow = SoundfieldCategory.AddProperty(EncodingFormatPropertyHandle);
138 Вызывает check(EncodingFormatPropertyHandle)
140 Объявляет — TWeakPtr<IPropertyHandle> WeakEncodingFormatPtr = EncodingFormatPropertyHandle;
143 Объявляет — FNameSelectorGenerator::FNameSelectorCallbacks Callbacks = { // void OnNameChanged(FName InName) [EncodingFormatPropertyHandle](FName SelectedName) { if (EncodingFormatPropertyHandle.IsValid() && EncodingFormatPropertyHandle->IsValidHandle()) { EncodingFormatPropertyHandle->SetValue(SelectedName); } }, // FName GetCurrentName() [EncodingFormatPropertyHandle]() { FName SelectedName; if (EncodingFormatPropertyHandle.IsValid() && EncodingFormatPropertyHandle->IsValidHandle()) { EncodingFormatPropertyHandle->GetValue(SelectedName); } return SelectedName; }, // FString GetTooltipText() []() { return FString(TEXT("Use this to select the channel or soundfield configuration of this submix.")); } };
172 Объявляет — TArray<FName> AvailableSoundfieldFormats = ISoundfieldFactory::GetAvailableSoundfieldFormats();
174 Операция — EncodingFormatPropertyRow.CustomWidget() .NameContent() [ EncodingFormatPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(1000.0f) .MinDesiredWidth(50.0f) [ SoundfieldFormatNameSelectorGenerator->MakeNameSelectorWidget(AvailableSoundfieldFormats, MoveTemp(Callbacks)) ]
```

<a id="sym-1004825"></a>

## FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350102

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 147 · function

```
FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350102()
```

Лямбда AST · строки 147–152

```
146 Захват лямбды — [EncodingFormatPropertyHandle]
148 Если (EncodingFormatPropertyHandle.IsValid() && EncodingFormatPropertyHandle->IsValidHandle())
150   Вызывает EncodingFormatPropertyHandle->SetValue(SelectedName)
```

<a id="sym-1004826"></a>

## FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350202

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 155 · function

```
FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350202()
```

Лямбда AST · строки 155–164

```
154 Захват лямбды — [EncodingFormatPropertyHandle]
156 Объявляет — FName SelectedName;
158 Если (EncodingFormatPropertyHandle.IsValid() && EncodingFormatPropertyHandle->IsValidHandle())
160   Вызывает EncodingFormatPropertyHandle->GetValue(SelectedName)
163 Возвращает SelectedName
```

<a id="sym-1004827"></a>

## FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350302

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 167 · function

```
FSoundfieldSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350302()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — []
168 Возвращает FString(TEXT("Use this to select the channel or soundfield configuration of this submix."))
```

<a id="sym-1004828"></a>

## FEndpointSubmixDetailsCustomization::FEndpointSubmixDetailsCustomization

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 187 · function

```
FEndpointSubmixDetailsCustomization::FEndpointSubmixDetailsCustomization(FProtectedToken ProtectedToken)
```

AST · строки 187–190

```
188 Инициализирует — : FNameSelectorGenerator(ProtectedToken)
189 Пустое тело функции.
```

<a id="sym-1004829"></a>

## FEndpointSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 192 · function

```
TSharedRef<IDetailCustomization> FEndpointSubmixDetailsCustomization::MakeInstance()
```

AST · строки 192–197

```
194 Объявляет — TSharedRef<FEndpointSubmixDetailsCustomization> Result = MakeShared<FEndpointSubmixDetailsCustomization>(FProtectedToken{});
195 Вызывает Result->SetWeakThis(StaticCastWeakPtr<FNameSelectorGenerator>(Result.ToWeakPtr()))
196 Возвращает Result
```

<a id="sym-1004830"></a>

## FEndpointSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 199 · function

```
void FEndpointSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 199–250

```
201 Если (!EndpointTypeNameSelectorGenerator)
203   Записывает в EndpointTypeNameSelectorGenerator значение FNameSelectorGenerator::MakeInstance()
206 Объявляет — IDetailCategoryBuilder& EndpointCategory = DetailLayout.EditCategory(TEXT("Endpoint"));
208 Объявляет — TSharedPtr<IPropertyHandle> EndpointTypePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UEndpointSubmix, EndpointType));
209 Объявляет — IDetailPropertyRow& EndpointTypePropertyRow = EndpointCategory.AddProperty(EndpointTypePropertyHandle);
211 Объявляет — TWeakPtr<IPropertyHandle> WeakEndpointFormatPtr = EndpointTypePropertyHandle;
214 Объявляет — FNameSelectorGenerator::FNameSelectorCallbacks Callbacks = { // void OnNameChanged(FName InName) [EndpointTypePropertyHandle](FName SelectedName) { EndpointTypePropertyHandle->SetValue(SelectedName); }, // FName GetCurrentName() [EndpointTypePropertyHandle]() { FName SelectedName; EndpointTypePropertyHandle->GetValue(SelectedName); return SelectedName; }, // FString GetTooltipText() []() { return FString(TEXT("Use this to select which endpoint this submix sends to.")); } };
237 Объявляет — TArray<FName> AvailableEndpointTypes = IAudioEndpointFactory::GetAvailableEndpointTypes();
239 Операция — EndpointTypePropertyRow.CustomWidget() .NameContent() [ EndpointTypePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(1000.0f) .MinDesiredWidth(50.0f) [ EndpointTypeNameSelectorGenerator->MakeNameSelectorWidget(AvailableEndpointTypes, MoveTemp(Callbacks)) ]
```

<a id="sym-1004831"></a>

## FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350402

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 218 · function

```
FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350402()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [EndpointTypePropertyHandle]
219 Вызывает EndpointTypePropertyHandle->SetValue(SelectedName)
```

<a id="sym-1004832"></a>

## FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350502

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 223 · function

```
FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350502()
```

Лямбда AST · строки 223–229

```
222 Захват лямбды — [EndpointTypePropertyHandle]
224 Объявляет — FName SelectedName;
226 Вызывает EndpointTypePropertyHandle->GetValue(SelectedName)
228 Возвращает SelectedName
```

<a id="sym-1004833"></a>

## FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350602

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 232 · function

```
FEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350602()
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — []
233 Возвращает FString(TEXT("Use this to select which endpoint this submix sends to."))
```

<a id="sym-1004834"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::FSoundfieldEndpointSubmixDetailsCustomization

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 252 · function

```
FSoundfieldEndpointSubmixDetailsCustomization::FSoundfieldEndpointSubmixDetailsCustomization(FProtectedToken ProtectedToken)
```

AST · строки 252–255

```
253 Инициализирует — : FNameSelectorGenerator(ProtectedToken)
254 Пустое тело функции.
```

<a id="sym-1004835"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 257 · function

```
TSharedRef<IDetailCustomization> FSoundfieldEndpointSubmixDetailsCustomization::MakeInstance()
```

AST · строки 257–262

```
259 Объявляет — TSharedRef<FSoundfieldEndpointSubmixDetailsCustomization> Result = MakeShared<FSoundfieldEndpointSubmixDetailsCustomization>(FProtectedToken{});
260 Вызывает Result->SetWeakThis(StaticCastWeakPtr<FNameSelectorGenerator>(Result.ToWeakPtr()))
261 Возвращает Result
```

<a id="sym-1004836"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 264 · function

```
void FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 264–315

```
266 Если (!EndpointTypeNameSelectorGenerator)
268   Записывает в EndpointTypeNameSelectorGenerator значение FNameSelectorGenerator::MakeInstance()
271 Объявляет — IDetailCategoryBuilder& EndpointCategory = DetailLayout.EditCategory(TEXT("Endpoint"));
273 Объявляет — TSharedPtr<IPropertyHandle> EndpointTypePropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USoundfieldEndpointSubmix, SoundfieldEndpointType));
274 Объявляет — IDetailPropertyRow& EndpointTypePropertyRow = EndpointCategory.AddProperty(EndpointTypePropertyHandle);
276 Объявляет — TWeakPtr<IPropertyHandle> WeakEndpointFormatPtr = EndpointTypePropertyHandle;
279 Объявляет — FNameSelectorGenerator::FNameSelectorCallbacks Callbacks = { // void OnNameChanged(FName InName) [EndpointTypePropertyHandle](FName SelectedName) { EndpointTypePropertyHandle->SetValue(SelectedName); }, // FName GetCurrentName() [EndpointTypePropertyHandle]() { FName SelectedName; EndpointTypePropertyHandle->GetValue(SelectedName); return SelectedName; }, // FString GetTooltipText() []() { return FString(TEXT("Use this to select which endpoint this submix sends to.")); } };
302 Объявляет — TArray<FName> AvailableEndpointTypes = ISoundfieldEndpointFactory::GetAllSoundfieldEndpointTypes();
304 Операция — EndpointTypePropertyRow.CustomWidget() .NameContent() [ EndpointTypePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(1000.0f) .MinDesiredWidth(50.0f) [ EndpointTypeNameSelectorGenerator->MakeNameSelectorWidget(AvailableEndpointTypes, MoveTemp(Callbacks)) ]
```

<a id="sym-1004837"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350702

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 283 · function

```
FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350702()
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [EndpointTypePropertyHandle]
284 Вызывает EndpointTypePropertyHandle->SetValue(SelectedName)
```

<a id="sym-1004838"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350802

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 288 · function

```
FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350802()
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [EndpointTypePropertyHandle]
289 Объявляет — FName SelectedName;
291 Вызывает EndpointTypePropertyHandle->GetValue(SelectedName)
293 Возвращает SelectedName
```

<a id="sym-1004839"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350902

Source/Editor/AudioEditor/Private/SubmixDetailsCustomization.cpp, строка 297 · function

```
FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails::__anon1ac930350902()
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает FString(TEXT("Use this to select which endpoint this submix sends to."))
```

<a id="sym-1004840"></a>

## UAssetDefinitionDefault_AudioDiffable::PerformAssetDiff

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinitionDefault_AudioDiffable.h, строка 15 · prototype

```
EAssetCommandResult UAssetDefinitionDefault_AudioDiffable::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003790)

Комментарий исходника

```
~ Begin UAssetDefinition interface
```

<a id="sym-1004841"></a>

## UE::AudioEditor::StopSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 17 · prototype

```
void UE::AudioEditor::StopSound()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003823)

<a id="sym-1004842"></a>

## UE::AudioEditor::PlaySound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 19 · prototype

```
void UE::AudioEditor::PlaySound(USoundBase * Sound)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003824)

<a id="sym-1004843"></a>

## UE::AudioEditor::IsSoundPlaying

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 21 · prototype

```
bool UE::AudioEditor::IsSoundPlaying(USoundBase * Sound)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003825)

<a id="sym-1004844"></a>

## UE::AudioEditor::IsSoundPlaying

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 22 · prototype

```
bool UE::AudioEditor::IsSoundPlaying(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003826)

<a id="sym-1004845"></a>

## UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 33 · prototype

```
UE_API TArray<FToolMenuSection * > UAssetDefinition_SoundAssetBase::RebuildSoundContextMenuSections() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003827)

Комментарий исходника

```
Enables asset types used for audio to customize and register a given menu section
for use in the ContentBrowser right-click menu and organize it accordingly.
```

<a id="sym-1004846"></a>

## UAssetDefinition_SoundAssetBase::FindSoundContextMenuSection

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 35 · prototype

```
UE_API FToolMenuSection * UAssetDefinition_SoundAssetBase::FindSoundContextMenuSection(FName SectionName) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003833)

<a id="sym-1004847"></a>

## UAssetDefinition_SoundBase::GetAssetDisplayName

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 45 · prototype

```
UE_API FText UAssetDefinition_SoundBase::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003843)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1004848"></a>

## UAssetDefinition_SoundBase::GetAssetColor

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 46 · prototype

```
UE_API FLinearColor UAssetDefinition_SoundBase::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003844)

<a id="sym-1004849"></a>

## UAssetDefinition_SoundBase::GetAssetClass

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 47 · prototype

```
UE_API TSoftClassPtr<UObject> UAssetDefinition_SoundBase::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003842)

<a id="sym-1004850"></a>

## UAssetDefinition_SoundBase::GetAssetCategories

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 48 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundBase::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003845)

<a id="sym-1004851"></a>

## UAssetDefinition_SoundBase::GetThumbnailOverlay

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 49 · prototype

```
UE_API TSharedPtr<SWidget> UAssetDefinition_SoundBase::GetThumbnailOverlay(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003846)

<a id="sym-1004852"></a>

## UAssetDefinition_SoundBase::GetThumbnailActionOverlay

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 50 · prototype

```
UE_API bool UAssetDefinition_SoundBase::GetThumbnailActionOverlay(const FAssetData & InAssetData,FAssetActionThumbnailOverlayInfo & OutActionOverlayInfo) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003848)

<a id="sym-1004853"></a>

## UAssetDefinition_SoundBase::ActivateAssets

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 51 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_SoundBase::ActivateAssets(const FAssetActivateArgs & ActivateArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003840)

<a id="sym-1004854"></a>

## UAssetDefinition_SoundBase::GetAssetActionButtonExtensions

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 52 · prototype

```
UE_API void UAssetDefinition_SoundBase::GetAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003841)

<a id="sym-1004855"></a>

## UAssetDefinition_SoundBase::RebuildSoundContextMenuSections

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 55 · prototype

```
UE_API TArray<FToolMenuSection * > UAssetDefinition_SoundBase::RebuildSoundContextMenuSections() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003869)

<a id="sym-1004856"></a>

## UAssetDefinition_SoundBase::ExecutePlaySound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 58 · prototype

```
UE_API void UAssetDefinition_SoundBase::ExecutePlaySound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003852)

Комментарий исходника

```
Menu Extension statics
```

<a id="sym-1004857"></a>

## UAssetDefinition_SoundBase::ExecuteStopSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 59 · prototype

```
UE_API void UAssetDefinition_SoundBase::ExecuteStopSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003853)

<a id="sym-1004858"></a>

## UAssetDefinition_SoundBase::CanExecutePlayCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 60 · prototype

```
UE_API bool UAssetDefinition_SoundBase::CanExecutePlayCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003854)

<a id="sym-1004859"></a>

## UAssetDefinition_SoundBase::IsActionCheckedMute

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 61 · prototype

```
UE_API ECheckBoxState UAssetDefinition_SoundBase::IsActionCheckedMute(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003855)

<a id="sym-1004860"></a>

## UAssetDefinition_SoundBase::IsActionCheckedSolo

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 62 · prototype

```
UE_API ECheckBoxState UAssetDefinition_SoundBase::IsActionCheckedSolo(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003856)

<a id="sym-1004861"></a>

## UAssetDefinition_SoundBase::ExecuteMuteSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 63 · prototype

```
UE_API void UAssetDefinition_SoundBase::ExecuteMuteSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003857)

<a id="sym-1004862"></a>

## UAssetDefinition_SoundBase::ExecuteSoloSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 64 · prototype

```
UE_API void UAssetDefinition_SoundBase::ExecuteSoloSound(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003860)

<a id="sym-1004863"></a>

## UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 65 · prototype

```
UE_API void UAssetDefinition_SoundBase::ExecuteClearMutesAndSolos(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003859)

<a id="sym-1004864"></a>

## UAssetDefinition_SoundBase::CanExecuteMuteCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 66 · prototype

```
UE_API bool UAssetDefinition_SoundBase::CanExecuteMuteCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003861)

<a id="sym-1004865"></a>

## UAssetDefinition_SoundBase::CanExecuteSoloCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 67 · prototype

```
UE_API bool UAssetDefinition_SoundBase::CanExecuteSoloCommand(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003862)

<a id="sym-1004866"></a>

## UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 68 · prototype

```
UE_API bool UAssetDefinition_SoundBase::CanExecuteClearMutesAndSolos(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003858)

<a id="sym-1004867"></a>

## UAssetDefinition_SoundBase::IsPlayingContextAsset

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 69 · prototype

```
UE_API bool UAssetDefinition_SoundBase::IsPlayingContextAsset(const FToolMenuContext & InContext,bool bMustMatchContext)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003863)

<a id="sym-1004868"></a>

## UAssetDefinition_SoundBase::GetPlayingSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 70 · prototype

```
UE_API const USoundBase * UAssetDefinition_SoundBase::GetPlayingSound()
```

[Разбор связанной реализации](symbols-1004.md#sym-1003864)

<a id="sym-1004869"></a>

## UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 73 · prototype

```
UE_API TSharedPtr<SWidget> UAssetDefinition_SoundBase::GetSoundBaseThumbnailOverlay(const FAssetData & InAssetData,TFunction<FReply ()> && OnClicked)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003835)

Комментарий исходника

```
Asset definition static utilities
```

<a id="sym-1004870"></a>

## UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 74 · prototype

```
UE_API void UAssetDefinition_SoundBase::GetSoundBaseAssetActionButtonExtensions(const FAssetData & InAssetData,TArray<FAssetButtonActionExtension> & OutExtensions)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003865)

<a id="sym-1004871"></a>

## UAssetDefinition_SoundBase::ActivateSoundBase

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundBase.h, строка 75 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_SoundBase::ActivateSoundBase(const FAssetActivateArgs & ActivateArgs)
```

[Разбор связанной реализации](symbols-1004.md#sym-1003834)

<a id="sym-1004872"></a>

## UAssetDefinition_SoundWave::GetAssetDisplayName

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 20 · prototype

```
UE_API FText UAssetDefinition_SoundWave::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003989)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1004873"></a>

## UAssetDefinition_SoundWave::GetAssetColor

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 21 · prototype

```
UE_API FLinearColor UAssetDefinition_SoundWave::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003990)

<a id="sym-1004874"></a>

## UAssetDefinition_SoundWave::GetAssetClass

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 22 · prototype

```
UE_API TSoftClassPtr<UObject> UAssetDefinition_SoundWave::GetAssetClass() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003991)

<a id="sym-1004875"></a>

## UAssetDefinition_SoundWave::GetAssetCategories

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 23 · prototype

```
UE_API TConstArrayView<FAssetCategoryPath> UAssetDefinition_SoundWave::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003988)

<a id="sym-1004876"></a>

## UAssetDefinition_SoundWave::OpenAssets

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 24 · prototype

```
UE_API EAssetCommandResult UAssetDefinition_SoundWave::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003993)

<a id="sym-1004877"></a>

## UAssetDefinition_SoundWave::CanImport

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetDefinition_SoundWave.h, строка 25 · prototype

```
UE_API bool UAssetDefinition_SoundWave::CanImport() const
```

[Разбор связанной реализации](symbols-1004.md#sym-1003992)

<a id="sym-1004878"></a>

## FAssetTypeActions_AudioDiffable::PerformAssetDiff

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_AudioDiffable.h, строка 10 · prototype

```
void FAssetTypeActions_AudioDiffable::PerformAssetDiff(UObject * OldAsset,UObject * NewAsset,const struct FRevisionInfo & OldRevision,const struct FRevisionInfo & NewRevision) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004001)

Комментарий исходника

```
~ Begin FAssetTypeActions_Base interface
```

<a id="sym-1004879"></a>

## FAssetTypeActions_SoundBase::GetName

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 32 · function

```
FText FAssetTypeActions_SoundBase::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_SoundBase", "Sound Base". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_SoundBase", "Sound Base")
```

<a id="sym-1004880"></a>

## FAssetTypeActions_SoundBase::GetTypeColor

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 33 · function

```
FColor FAssetTypeActions_SoundBase::GetTypeColor() const
```

Возвращает результат FColor с аргументами 97, 85, 212. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FColor(97, 85, 212)
```

<a id="sym-1004881"></a>

## FAssetTypeActions_SoundBase::GetSupportedClass

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 34 · prototype

```
UE_API UClass * FAssetTypeActions_SoundBase::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004002)

<a id="sym-1004882"></a>

## FAssetTypeActions_SoundBase::AssetsActivatedOverride

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 35 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004003)

<a id="sym-1004883"></a>

## FAssetTypeActions_SoundBase::GetCategories

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 36 · function

```
uint32 FAssetTypeActions_SoundBase::GetCategories()
```

AST · строки 36–36

```
36 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-1004884"></a>

## FAssetTypeActions_SoundBase::CanFilter

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 37 · function

```
bool FAssetTypeActions_SoundBase::CanFilter()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1004885"></a>

## FAssetTypeActions_SoundBase::GetThumbnailOverlay

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 38 · prototype

```
UE_API TSharedPtr<SWidget> FAssetTypeActions_SoundBase::GetThumbnailOverlay(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004010)

<a id="sym-1004886"></a>

## FAssetTypeActions_SoundBase::PlaySound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 42 · prototype

```
UE_API void FAssetTypeActions_SoundBase::PlaySound(USoundBase * Sound) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004004)

Комментарий исходника

```
Plays the specified sound wave
```

<a id="sym-1004887"></a>

## FAssetTypeActions_SoundBase::StopSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 45 · prototype

```
UE_API void FAssetTypeActions_SoundBase::StopSound() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004005)

Комментарий исходника

```
Stops any currently playing sounds
```

<a id="sym-1004888"></a>

## FAssetTypeActions_SoundBase::IsSoundPlaying

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 48 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::IsSoundPlaying(USoundBase * Sound) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004006)

Комментарий исходника

```
Return true if the specified sound is playing
```

<a id="sym-1004889"></a>

## FAssetTypeActions_SoundBase::IsSoundPlaying

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 51 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::IsSoundPlaying(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004007)

Комментарий исходника

```
Return true if the specified asset's sound is playing
```

<a id="sym-1004890"></a>

## FAssetTypeActions_SoundBase::ExecutePlaySound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 55 · prototype

```
UE_API void FAssetTypeActions_SoundBase::ExecutePlaySound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004008)

Комментарий исходника

```
Handler for when PlaySound is selected
```

<a id="sym-1004891"></a>

## FAssetTypeActions_SoundBase::ExecuteStopSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 58 · prototype

```
UE_API void FAssetTypeActions_SoundBase::ExecuteStopSound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004009)

Комментарий исходника

```
Handler for when StopSound is selected
```

<a id="sym-1004892"></a>

## FAssetTypeActions_SoundBase::CanExecutePlayCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 61 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::CanExecutePlayCommand(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Returns true if only one sound is selected to play
```

<a id="sym-1004893"></a>

## FAssetTypeActions_SoundBase::ExecuteMuteSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 64 · prototype

```
UE_API void FAssetTypeActions_SoundBase::ExecuteMuteSound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Handler for Mute is selected
```

<a id="sym-1004894"></a>

## FAssetTypeActions_SoundBase::ExecuteSoloSound

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 67 · prototype

```
UE_API void FAssetTypeActions_SoundBase::ExecuteSoloSound(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Handler for Solo is selected
```

<a id="sym-1004895"></a>

## FAssetTypeActions_SoundBase::IsActionCheckedMute

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 70 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::IsActionCheckedMute(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Returns true if the mute state is set.
```

<a id="sym-1004896"></a>

## FAssetTypeActions_SoundBase::IsActionCheckedSolo

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 73 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::IsActionCheckedSolo(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Returns true if the solo state is set.
```

<a id="sym-1004897"></a>

## FAssetTypeActions_SoundBase::CanExecuteMuteCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 76 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::CanExecuteMuteCommand(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Returns true if its possible to mute a sound
```

<a id="sym-1004898"></a>

## FAssetTypeActions_SoundBase::CanExecuteSoloCommand

Source/Editor/AudioEditor/Public/AssetTypeActions/AssetTypeActions_SoundBase.h, строка 79 · prototype

```
UE_API bool FAssetTypeActions_SoundBase::CanExecuteSoloCommand(TArray<TWeakObjectPtr<USoundBase>> Objects) const
```

Комментарий исходника

```
Returns true if its possible to solo a sound
```

<a id="sym-1004899"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 34 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1004900"></a>

## FAudioComponentBroker::GetSupportedAssetClass

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 41 · prototype

```
UClass * FAudioComponentBroker::GetSupportedAssetClass()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004016)

<a id="sym-1004901"></a>

## FAudioComponentBroker::AssignAssetToComponent

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 42 · prototype

```
bool FAudioComponentBroker::AssignAssetToComponent(UActorComponent * InComponent,UObject * InAsset)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004017)

<a id="sym-1004902"></a>

## FAudioComponentBroker::GetAssetFromComponent

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 43 · prototype

```
UObject * FAudioComponentBroker::GetAssetFromComponent(UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004018)

<a id="sym-1004903"></a>

## IAudioEditorModule::RegisterAssetActions

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 58 · prototype

```
void IAudioEditorModule::RegisterAssetActions()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004904"></a>

## IAudioEditorModule::RegisterAudioMixerAssetActions

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 62 · prototype

```
void IAudioEditorModule::RegisterAudioMixerAssetActions()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004905"></a>

## IAudioEditorModule::RegisterEffectPresetAssetActions

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 65 · prototype

```
void IAudioEditorModule::RegisterEffectPresetAssetActions()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004906"></a>

## IAudioEditorModule::CreateSoundClassEditor

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 68 · prototype

```
TSharedRef<FAssetEditorToolkit> IAudioEditorModule::CreateSoundClassEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundClass * InSoundClass)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004907"></a>

## IAudioEditorModule::CreateSoundSubmixEditor

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 71 · prototype

```
TSharedRef<FAssetEditorToolkit> IAudioEditorModule::CreateSoundSubmixEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundSubmixBase * InSoundSubmix)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004908"></a>

## IAudioEditorModule::GetSoundClassMenuExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 74 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundClassMenuExtensibilityManager()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004909"></a>

## IAudioEditorModule::GetSoundClassToolBarExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 77 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundClassToolBarExtensibilityManager()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004910"></a>

## IAudioEditorModule::GetSoundSubmixMenuExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 80 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundSubmixMenuExtensibilityManager()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004911"></a>

## IAudioEditorModule::GetSoundSubmixToolBarExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 83 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundSubmixToolBarExtensibilityManager()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004912"></a>

## IAudioEditorModule::CreateSoundCueEditor

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 86 · prototype

```
TSharedRef<ISoundCueEditor> IAudioEditorModule::CreateSoundCueEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,USoundCue * SoundCue)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004913"></a>

## IAudioEditorModule::GetSoundCueMenuExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 89 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundCueMenuExtensibilityManager()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004914"></a>

## IAudioEditorModule::GetSoundCueToolBarExtensibilityManager

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 92 · prototype

```
TSharedPtr<FExtensibilityManager> IAudioEditorModule::GetSoundCueToolBarExtensibilityManager()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004915"></a>

## IAudioEditorModule::ReplaceSoundNodesInGraph

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 95 · prototype

```
void IAudioEditorModule::ReplaceSoundNodesInGraph(USoundCue * SoundCue,UDialogueWave * DialogueWave,TArray<USoundNode * > & NodesToReplace,const FDialogueContextMapping & ContextMapping)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004916"></a>

## IAudioEditorModule::ImportSoundWave

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 98 · prototype

```
USoundWave * IAudioEditorModule::ImportSoundWave(UPackage * const SoundWavePackage,const FString & InSoundWaveAssetName,const FString & InWavFilename)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004917"></a>

## IAudioEditorModule::IsRestrictedMode

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 101 · prototype

```
bool IAudioEditorModule::IsRestrictedMode() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004918"></a>

## IAudioEditorModule::SetRestrictedMode

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 104 · prototype

```
void IAudioEditorModule::SetRestrictedMode(bool bInRestricted)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004919"></a>

## IAudioEditorModule::GetAudioEditorDeviceSettings

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 107 · prototype

```
TOptional<FAudioEditorDeviceSettings> IAudioEditorModule::GetAudioEditorDeviceSettings() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004920"></a>

## IAudioEditorModule::DECLARE_DELEGATE_OneParam

Source/Editor/AudioEditor/Public/AudioEditorModule.h, строка 110 · prototype

```
IAudioEditorModule::DECLARE_DELEGATE_OneParam(SoundWaveEditorOpenDelegate,TArray<USoundWave * >)
```

Явное объявление · строки 110–110

```
Объявляет одноадресный делегат. Аргументы объявления — (SoundWaveEditorOpenDelegate,TArray<USoundWave * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1004921"></a>

## ISoundClassEditor::CreateSoundClass

Source/Editor/AudioEditor/Public/ISoundClassEditor.h, строка 18 · prototype

```
void ISoundClassEditor::CreateSoundClass(class UEdGraphPin * FromPin,const FVector2D & Location,const FString & Name)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004922"></a>

## ISoundCueEditor::GetSoundCue

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 15 · prototype

```
USoundCue * ISoundCueEditor::GetSoundCue() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004923"></a>

## ISoundCueEditor::SetSelection

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 18 · prototype

```
void ISoundCueEditor::SetSelection(TArray<UObject * > SelectedObjects)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004924"></a>

## ISoundCueEditor::CanPasteNodes

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 21 · prototype

```
bool ISoundCueEditor::CanPasteNodes() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004925"></a>

## ISoundCueEditor::PasteNodesHere

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 24 · prototype

```
void ISoundCueEditor::PasteNodesHere(const FVector2D & Location)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004926"></a>

## ISoundCueEditor::GetBoundsForSelectedNodes

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 32 · prototype

```
bool ISoundCueEditor::GetBoundsForSelectedNodes(class FSlateRect & Rect,float Padding)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004927"></a>

## ISoundCueEditor::GetNumberOfSelectedNodes

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 35 · prototype

```
int32 ISoundCueEditor::GetNumberOfSelectedNodes() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004928"></a>

## ISoundCueEditor::GetSelectedNodes

Source/Editor/AudioEditor/Public/ISoundCueEditor.h, строка 38 · prototype

```
TSet<UObject * > ISoundCueEditor::GetSelectedNodes() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004929"></a>

## ISoundSubmixEditor::CreateSoundSubmix

Source/Editor/AudioEditor/Public/ISoundSubmixEditor.h, строка 20 · prototype

```
void ISoundSubmixEditor::CreateSoundSubmix(UEdGraphPin * FromPin,FVector2D Location,const FString & Name)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1004930"></a>

## FSoundClassEditorCommands::FSoundClassEditorCommands

Source/Editor/AudioEditor/Public/SoundClassEditorCommands.h, строка 23 · function

```
FSoundClassEditorCommands::FSoundClassEditorCommands()
```

AST · строки 23–26

```
24 Инициализирует — : TCommands<FSoundClassEditorCommands>("SoundClassEditor", NSLOCTEXT("Contexts", "SoundClassEditor", "SoundClass Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-1004931"></a>

## FSoundClassEditorCommands::RegisterCommands

Source/Editor/AudioEditor/Public/SoundClassEditorCommands.h, строка 41 · prototype

```
void FSoundClassEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004357)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1004932"></a>

## FSoundClassEditorUtilities::CreateSoundClass

Source/Editor/AudioEditor/Public/SoundClassEditorUtilities.h, строка 23 · prototype

```
UE_API void FSoundClassEditorUtilities::CreateSoundClass(const class UEdGraph * Graph,class UEdGraphPin * FromPin,const FVector2D & Location,FString Name)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004358)

Комментарий исходника

```
Create a new SoundClass

@param	Graph		Graph representing sound classes
@param	FromPin		Pin that was dragged to create sound class
@param	Location	Location for new sound class
```

<a id="sym-1004933"></a>

## FSoundClassEditorUtilities::FSoundClassEditorUtilities

Source/Editor/AudioEditor/Public/SoundClassEditorUtilities.h, строка 26 · function

```
FSoundClassEditorUtilities::FSoundClassEditorUtilities()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1004934"></a>

## FSoundCueEditorUtilities::CanPasteNodes

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 28 · prototype

```
UE_API bool FSoundCueEditorUtilities::CanPasteNodes(const class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004551)

Комментарий исходника

```
Can we paste to this graph?
```

<a id="sym-1004935"></a>

## FSoundCueEditorUtilities::PasteNodesHere

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 31 · prototype

```
UE_API void FSoundCueEditorUtilities::PasteNodesHere(class UEdGraph * Graph,const FVector2D & Location)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004552)

Комментарий исходника

```
Perform paste on graph, at location
```

<a id="sym-1004936"></a>

## FSoundCueEditorUtilities::CreateWaveContainers

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 40 · prototype

```
UE_API void FSoundCueEditorUtilities::CreateWaveContainers(TArray<class USoundWave * > & SelectedWaves,class USoundCue * SoundCue,TArray<class USoundNode * > & OutPlayers,FVector2D Location)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004553)

Комментарий исходника

```
Adds SoundNodeWavePlayer nodes based on selected objects

@param SelectedWaves List of selected SoundWaves to create player nodes for
@param SoundCue The SoundCue that the nodes will be part of
@param OutPlayers Stores all created nodes
@param Location Position of first created node
```

<a id="sym-1004937"></a>

## FSoundCueEditorUtilities::CreateDialogueContainers

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 49 · prototype

```
UE_API void FSoundCueEditorUtilities::CreateDialogueContainers(TArray<class UDialogueWave * > & SelectedDialogues,USoundCue * SoundCue,TArray<class USoundNode * > & OutPlayers,FVector2D Location)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004554)

Комментарий исходника

```
Adds USoundNodeDialoguePlayer nodes based on selected objects

@param SelectedDialogues List of selected DialogueWaves to create player nodes for
@param SoundCue The SoundCue that the nodes will be part of
@param OutPlayers Stores all created nodes
@param Location Position of first created node
```

<a id="sym-1004938"></a>

## FSoundCueEditorUtilities::GetBoundsForSelectedNodes

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 59 · prototype

```
UE_API bool FSoundCueEditorUtilities::GetBoundsForSelectedNodes(const UEdGraph * Graph,class FSlateRect & Rect,float Padding=0.0f)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004555)

Комментарий исходника

```
Get the bounding area for the currently selected nodes

@param Graph The Graph we are finding bounds for
@param Rect Final output bounding area, including padding
@param Padding An amount of padding to add to all sides of the bounds

@return false if nothing is selected
```

<a id="sym-1004939"></a>

## FSoundCueEditorUtilities::GetNumberOfSelectedNodes

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 62 · prototype

```
UE_API int32 FSoundCueEditorUtilities::GetNumberOfSelectedNodes(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004556)

Комментарий исходника

```
Gets the number of nodes that are currently selected
```

<a id="sym-1004940"></a>

## FSoundCueEditorUtilities::GetSelectedNodes

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 65 · prototype

```
UE_API TSet<UObject * > FSoundCueEditorUtilities::GetSelectedNodes(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004557)

Комментарий исходника

```
Get the currently selected set of nodes
```

<a id="sym-1004941"></a>

## FSoundCueEditorUtilities::GetISoundCueEditorForObject

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 69 · prototype

```
UE_API TSharedPtr<class ISoundCueEditor> FSoundCueEditorUtilities::GetISoundCueEditorForObject(const UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004558)

Комментарий исходника

```
Get ISoundCueEditor for given object, if it exists
```

<a id="sym-1004942"></a>

## FSoundCueEditorUtilities::FSoundCueEditorUtilities

Source/Editor/AudioEditor/Public/SoundCueEditorUtilities.h, строка 71 · function

```
FSoundCueEditorUtilities::FSoundCueEditorUtilities()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1004943"></a>

## FSoundCueGraphEditorCommands::FSoundCueGraphEditorCommands

Source/Editor/AudioEditor/Public/SoundCueGraphEditorCommands.h, строка 23 · function

```
FSoundCueGraphEditorCommands::FSoundCueGraphEditorCommands()
```

AST · строки 23–26

```
24 Инициализирует — : TCommands<FSoundCueGraphEditorCommands>("SoundCueGraphEditor", NSLOCTEXT("Contexts", "SoundCueGraphEditor", "SoundCue Graph Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-1004944"></a>

## FSoundCueGraphEditorCommands::RegisterCommands

Source/Editor/AudioEditor/Public/SoundCueGraphEditorCommands.h, строка 59 · prototype

```
void FSoundCueGraphEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004582)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1004945"></a>

## Audio::GetNameForSubmixType

Source/Editor/AudioEditor/Public/SoundSubmixDefaultColorPalette.h, строка 35 · prototype

```
FName Audio::GetNameForSubmixType(const USoundSubmixBase * InSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004692)

Комментарий исходника

```
These utility functions are used
```

<a id="sym-1004946"></a>

## Audio::GetColorForSubmixType

Source/Editor/AudioEditor/Public/SoundSubmixDefaultColorPalette.h, строка 36 · prototype

```
FColor Audio::GetColorForSubmixType(const USoundSubmixBase * InSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004694)

<a id="sym-1004947"></a>

## Audio::GetColorForSubmixType

Source/Editor/AudioEditor/Public/SoundSubmixDefaultColorPalette.h, строка 37 · prototype

```
FColor Audio::GetColorForSubmixType(const FName & InSubmixName)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004693)

<a id="sym-1004948"></a>

## Audio::IsConnectionPerformingSoundfieldConversion

Source/Editor/AudioEditor/Public/SoundSubmixDefaultColorPalette.h, строка 38 · prototype

```
const bool Audio::IsConnectionPerformingSoundfieldConversion(const USoundSubmixBase * InputSubmix,const USoundSubmixBase * OutputSubmix)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004695)

<a id="sym-1004949"></a>

## FSoundSubmixEditorUtilities::CreateSoundSubmix

Source/Editor/AudioEditor/Public/SoundSubmixEditorUtilities.h, строка 25 · prototype

```
UE_API void FSoundSubmixEditorUtilities::CreateSoundSubmix(const UEdGraph * Graph,UEdGraphPin * FromPin,FVector2D Location,const FString & Name)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004766)

Комментарий исходника

```
Create a new SoundSubmix

@param	Graph		Graph representing sound classes
@param	FromPin		Pin that was dragged to create sound class
@param	Location	Location for new sound class
```

<a id="sym-1004950"></a>

## FSoundSubmixEditorUtilities::FSoundSubmixEditorUtilities

Source/Editor/AudioEditor/Public/SoundSubmixEditorUtilities.h, строка 28 · function

```
FSoundSubmixEditorUtilities::FSoundSubmixEditorUtilities()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1004951"></a>

## FNameSelectorGenerator::FProtectedToken::FProtectedToken

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 29 · prototype

```
FNameSelectorGenerator::FProtectedToken::FProtectedToken()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1004952"></a>

## FNameSelectorGenerator::FNameSelectorGenerator

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 32 · prototype

```
FNameSelectorGenerator::FNameSelectorGenerator(FProtectedToken)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004820)

<a id="sym-1004953"></a>

## FNameSelectorGenerator::MakeNameSelectorWidget

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FNameSelectorGenerator::MakeNameSelectorWidget(TArray<FName> & InNameArray,FNameSelectorCallbacks && InCallbacks)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004817)

Комментарий исходника

```
Use this to generate a combo box widget.
```

<a id="sym-1004954"></a>

## FNameSelectorGenerator::MakeInstance

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 45 · prototype

```
TSharedRef<FNameSelectorGenerator> FNameSelectorGenerator::MakeInstance()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004821)

Комментарий исходника

```
Makes a new instance of the name selector generator class
```

<a id="sym-1004955"></a>

## FNameSelectorGenerator::SetWeakThis

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 49 · prototype

```
void FNameSelectorGenerator::SetWeakThis(TWeakPtr<FNameSelectorGenerator> && InWeakThis)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004814)

Комментарий исходника

```
This needs to be called after construction and after it has been bound to a TSharedPtr
```

<a id="sym-1004956"></a>

## FNameSelectorGenerator::OnSelectionChanged

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 51 · prototype

```
void FNameSelectorGenerator::OnSelectionChanged(TSharedPtr<FName> NameItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004818)

<a id="sym-1004957"></a>

## FNameSelectorGenerator::HandleResponseComboBoxGenerateWidget

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 52 · prototype

```
TSharedRef<SWidget> FNameSelectorGenerator::HandleResponseComboBoxGenerateWidget(TSharedPtr<FName> StringItem)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004819)

<a id="sym-1004958"></a>

## FNameSelectorGenerator::GetComboBoxToolTip

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 53 · prototype

```
FText FNameSelectorGenerator::GetComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004816)

<a id="sym-1004959"></a>

## FNameSelectorGenerator::GetComboBoxContent

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 54 · prototype

```
FText FNameSelectorGenerator::GetComboBoxContent() const
```

[Разбор связанной реализации](symbols-1005.md#sym-1004815)

<a id="sym-1004960"></a>

## FSoundfieldSubmixDetailsCustomization::FPrivateToken::FPrivateToken

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 66 · prototype

```
FSoundfieldSubmixDetailsCustomization::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1004961"></a>

## FSoundfieldSubmixDetailsCustomization::FSoundfieldSubmixDetailsCustomization

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 69 · prototype

```
UE_API FSoundfieldSubmixDetailsCustomization::FSoundfieldSubmixDetailsCustomization(FPrivateToken)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004822)

<a id="sym-1004962"></a>

## FSoundfieldSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 72 · prototype

```
UE_API TSharedRef<IDetailCustomization> FSoundfieldSubmixDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004823)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1004963"></a>

## FSoundfieldSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 75 · prototype

```
UE_API void FSoundfieldSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004824)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1004964"></a>

## FEndpointSubmixDetailsCustomization::FEndpointSubmixDetailsCustomization

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 85 · prototype

```
UE_API FEndpointSubmixDetailsCustomization::FEndpointSubmixDetailsCustomization(FProtectedToken)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004828)

<a id="sym-1004965"></a>

## FEndpointSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 88 · prototype

```
UE_API TSharedRef<IDetailCustomization> FEndpointSubmixDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004829)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1004966"></a>

## FEndpointSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 91 · prototype

```
UE_API void FEndpointSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004830)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1004967"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::FSoundfieldEndpointSubmixDetailsCustomization

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 101 · prototype

```
UE_API FSoundfieldEndpointSubmixDetailsCustomization::FSoundfieldEndpointSubmixDetailsCustomization(FProtectedToken)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004834)

<a id="sym-1004968"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::MakeInstance

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 104 · prototype

```
UE_API TSharedRef<IDetailCustomization> FSoundfieldEndpointSubmixDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1005.md#sym-1004835)

Комментарий исходника

```
Makes a new instance of this detail layout class
```

<a id="sym-1004969"></a>

## FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails

Source/Editor/AudioEditor/Public/SubmixDetailsCustomization.h, строка 107 · prototype

```
UE_API void FSoundfieldEndpointSubmixDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1005.md#sym-1004836)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1004970"></a>

## UBehaviorTreeDecoratorGraph::CollectDecoratorData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 26 · prototype

```
UE_API void UBehaviorTreeDecoratorGraph::CollectDecoratorData(TArray<class UBTDecorator * > & DecoratorInstances,TArray<struct FBTDecoratorLogic> & DecoratorOperations) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005394)

<a id="sym-1004971"></a>

## UBehaviorTreeDecoratorGraph::SpawnMissingNodes

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 27 · prototype

```
UE_API int32 UBehaviorTreeDecoratorGraph::SpawnMissingNodes(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 StartIndex)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005399)

<a id="sym-1004972"></a>

## UBehaviorTreeDecoratorGraph::FindRootNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 31 · prototype

```
UE_API const class UBehaviorTreeDecoratorGraphNode * UBehaviorTreeDecoratorGraph::FindRootNode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005395)

<a id="sym-1004973"></a>

## UBehaviorTreeDecoratorGraph::CollectDecoratorDataWorker

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 32 · prototype

```
UE_API void UBehaviorTreeDecoratorGraph::CollectDecoratorDataWorker(const class UBehaviorTreeDecoratorGraphNode * Node,TArray<class UBTDecorator * > & DecoratorInstances,TArray<struct FBTDecoratorLogic> & DecoratorOperations) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005396)

<a id="sym-1004974"></a>

## UBehaviorTreeDecoratorGraph::FindFreePin

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 34 · prototype

```
UE_API UEdGraphPin * UBehaviorTreeDecoratorGraph::FindFreePin(UEdGraphNode * Node,EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005397)

<a id="sym-1004975"></a>

## UBehaviorTreeDecoratorGraph::SpawnMissingNodeWorker

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraph.h, строка 35 · prototype

```
UE_API UBehaviorTreeDecoratorGraphNode * UBehaviorTreeDecoratorGraph::SpawnMissingNodeWorker(const TArray<class UBTDecorator * > & NodeInstances,const TArray<struct FBTDecoratorLogic> & Operations,int32 & Index,UEdGraphNode * ParentGraphNode,int32 ChildIdx)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005398)

<a id="sym-1004976"></a>

## UBehaviorTreeDecoratorGraphNode::GetDecoratorGraph

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 24 · prototype

```
class:UBehaviorTreeDecoratorGraph * UBehaviorTreeDecoratorGraphNode::GetDecoratorGraph()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005403)

Комментарий исходника

```
Get the BT graph that owns this node
```

<a id="sym-1004977"></a>

## UBehaviorTreeDecoratorGraphNode::AutowireNewNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 26 · prototype

```
void UBehaviorTreeDecoratorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-1006.md#sym-1005406)

<a id="sym-1004978"></a>

## UBehaviorTreeDecoratorGraphNode::GetInputPin

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 29 · prototype

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode::GetInputPin(int32 InputIndex=0) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005401)

Комментарий исходника

```
@return the input pin for this state
```

<a id="sym-1004979"></a>

## UBehaviorTreeDecoratorGraphNode::GetOutputPin

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 31 · prototype

```
UEdGraphPin * UBehaviorTreeDecoratorGraphNode::GetOutputPin(int32 InputIndex=0) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005402)

Комментарий исходника

```
@return the output pin for this state
```

<a id="sym-1004980"></a>

## UBehaviorTreeDecoratorGraphNode::GetOperationType

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 33 · prototype

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode::GetOperationType() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005404)

<a id="sym-1004981"></a>

## UBehaviorTreeDecoratorGraphNode::NodeConnectionListChanged

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 38 · prototype

```
void UBehaviorTreeDecoratorGraphNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005407)

<a id="sym-1004982"></a>

## UBehaviorTreeDecoratorGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 40 · prototype

```
bool UBehaviorTreeDecoratorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005408)

<a id="sym-1004983"></a>

## UBehaviorTreeDecoratorGraphNode::CanUserDeleteNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode.h, строка 42 · prototype

```
bool UBehaviorTreeDecoratorGraphNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005405)

<a id="sym-1004984"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostPlacedNewNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 31 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005411)

<a id="sym-1004985"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 32 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005410)

<a id="sym-1004986"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 33 · prototype

```
FText UBehaviorTreeDecoratorGraphNode_Decorator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005412)

<a id="sym-1004987"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::GetOperationType

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 35 · prototype

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode_Decorator::GetOperationType() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005413)

<a id="sym-1004988"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostEditImport

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 37 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostEditImport()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005415)

<a id="sym-1004989"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostEditUndo

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 38 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostEditUndo()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005416)

<a id="sym-1004990"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PrepareForCopying

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 39 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PrepareForCopying()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005414)

<a id="sym-1004991"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::PostCopyNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 40 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::PostCopyNode()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005417)

<a id="sym-1004992"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::RefreshNodeClass

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 41 · prototype

```
bool UBehaviorTreeDecoratorGraphNode_Decorator::RefreshNodeClass()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005419)

<a id="sym-1004993"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::UpdateNodeClassData

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 42 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::UpdateNodeClassData()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005420)

<a id="sym-1004994"></a>

## UBehaviorTreeDecoratorGraphNode_Decorator::ResetNodeOwner

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Decorator.h, строка 46 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Decorator::ResetNodeOwner()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005418)

<a id="sym-1004995"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetNodeTitle

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 39 · prototype

```
FText UBehaviorTreeDecoratorGraphNode_Logic::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005425)

<a id="sym-1004996"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::AllocateDefaultPins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 40 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Logic::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-1006.md#sym-1005423)

<a id="sym-1004997"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanUserDeleteNode

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 41 · prototype

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005422)

<a id="sym-1004998"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetOperationType

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 42 · prototype

```
EBTDecoratorLogic::Type UBehaviorTreeDecoratorGraphNode_Logic::GetOperationType() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005431)

<a id="sym-1004999"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::GetMenuEntries

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 44 · prototype

```
void UBehaviorTreeDecoratorGraphNode_Logic::GetMenuEntries(struct FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005426)

<a id="sym-1005000"></a>

## UBehaviorTreeDecoratorGraphNode_Logic::CanRemovePins

Source/Editor/BehaviorTreeEditor/Classes/BehaviorTreeDecoratorGraphNode_Logic.h, строка 46 · prototype

```
bool UBehaviorTreeDecoratorGraphNode_Logic::CanRemovePins() const
```

[Разбор связанной реализации](symbols-1006.md#sym-1005428)

