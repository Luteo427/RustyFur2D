# Записи 269001–270000

[По модулям](README.md) · [Предыдущий том](symbols-0269.md) · [Следующий том](symbols-0271.md)

<a id="sym-269001"></a>

## FMetaHumanCharacterUAFEditorModule::ShutdownModule

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 35 · function

```
void FMetaHumanCharacterUAFEditorModule::ShutdownModule()
```

AST · строки 35–39

```
37 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMetaHumanCharacterBuildExtender::FeatureName, static_cast<IMetaHumanCharacterBuildExtender*>(this))
38 Вызывает IModularFeatures::Get().UnregisterModularFeature(IMetaHumanCharacterPipelineExtender::FeatureName, static_cast<IMetaHumanCharacterPipelineExtender*>(this))
```

<a id="sym-269002"></a>

## FMetaHumanCharacterUAFEditorModule::GetAnimationSystemOptions

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 44 · function

```
TArray<FName> FMetaHumanCharacterUAFEditorModule::GetAnimationSystemOptions() const
```

AST · строки 44–47

```
46 Возвращает {AnimationSystemName}
```

<a id="sym-269003"></a>

## FMetaHumanCharacterUAFEditorModule::GetMountPoints

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 50 · function

```
TSet<FString> FMetaHumanCharacterUAFEditorModule::GetMountPoints() const
```

AST · строки 50–53

```
52 Возвращает {UE_PLUGIN_NAME}
```

<a id="sym-269004"></a>

## FMetaHumanCharacterUAFEditorModule::GetPackageRootsToCopyFrom

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 56 · function

```
TSet<FName> FMetaHumanCharacterUAFEditorModule::GetPackageRootsToCopyFrom() const
```

AST · строки 56–59

```
58 Возвращает {UE_PLUGIN_NAME}
```

<a id="sym-269005"></a>

## FMetaHumanCharacterUAFEditorModule::GetRootObjects

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 62 · function

```
TArray<UObject * > FMetaHumanCharacterUAFEditorModule::GetRootObjects(const FMetaHumanCharacterEditorBuildParameters & BuildParameters) const
```

AST с фрагментами · строки 62–81

```
64 Если (BuildParameters.AnimationSystemName != AnimationSystemName)
66   Возвращает {}
69 Объявляет — auto AddObject = [](const FString& AssetPath, TArray<UObject*>& OutRootObjects) { UObject* Object = LoadObject<UObject>(nullptr, *AssetPath); check(Object); OutRootObjects.Add(Object); };
76 Объявляет — TArray<UObject*> Result;
77 Вызывает AddObject(TEXT("/" UE_PLUGIN_NAME "/Animation/UAF/MetaHuman_Body_AnimGraph.MetaHuman_Body_AnimGraph"), Result)
78 Вызывает AddObject(TEXT("/" UE_PLUGIN_NAME "/Animation/UAF/MetaHuman_Face_AnimGraph.MetaHuman_Face_AnimGraph"), Result)
79 Вызывает AddObject(TEXT("/" UE_PLUGIN_NAME "/Animation/UAF/MetaHuman_Module.MetaHuman_Module"), Result)
80 Возвращает Result
```

<a id="sym-269006"></a>

## FMetaHumanCharacterUAFEditorModule::GetRootObjects::__anon13388a0a0102

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 70 · function

```
FMetaHumanCharacterUAFEditorModule::GetRootObjects::__anon13388a0a0102(const FString& AssetPath, TArray<UObject*>& OutRootObjects)
```

Лямбда AST · строки 70–74

```
69 Захват лямбды — []
71 Объявляет — UObject* Object = LoadObject<UObject>(nullptr, *AssetPath);
72 Вызывает check(Object)
73 Вызывает OutRootObjects.Add(Object)
```

<a id="sym-269007"></a>

## FMetaHumanCharacterUAFEditorModule::SetCommonPath

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 83 · function

```
void FMetaHumanCharacterUAFEditorModule::SetCommonPath(const FString & InCommonFolderPath)
```

Выполняет присваивание CommonFolderPath из InCommonFolderPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в CommonFolderPath значение InCommonFolderPath
```

<a id="sym-269008"></a>

## FMetaHumanCharacterUAFEditorModule::AssignPostProcessAnimation

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 91 · function

```
bool FMetaHumanCharacterUAFEditorModule::AssignPostProcessAnimation(USkeletalMesh * SkeletalMesh,FStringView ObjectPath)
```

AST · строки 91–117

```
93 Если (!SkeletalMesh)
95   Возвращает false
98 Вызывает SkeletalMesh->SetPostProcessAnimBlueprint(nullptr)
100 Если (UObject* PostProcessAnimGraph = StaticLoadObject(UObject::StaticClass(), nullptr, ObjectPath))
102   Если (UPostProcessAnimationUserAssetData* UserAssetData = Cast<UPostProcessAnimationUserAssetData>(SkeletalMesh->GetAssetUserDataOfClass(UPostProcessAnimationUserAssetData::StaticClass())))
104     Записывает в UserAssetData->AnimationAsset значение PostProcessAnimGraph
105     Возвращает true
107   Иначе
109     Записывает в UserAssetData значение NewObject<UPostProcessAnimationUserAssetData>(SkeletalMesh)
110     Записывает в UserAssetData->AnimationAsset значение PostProcessAnimGraph
111     Вызывает SkeletalMesh->AddAssetUserData(UserAssetData)
112     Возвращает true
116 Возвращает false
```

<a id="sym-269009"></a>

## FMetaHumanCharacterUAFEditorModule::GetCommonPathFor

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 119 · function

```
FString FMetaHumanCharacterUAFEditorModule::GetCommonPathFor(const FString & ObjectPath) const
```

Возвращает результат FPaths::Combine с аргументами CommonFolderPath, ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает FPaths::Combine(CommonFolderPath, ObjectPath)
```

<a id="sym-269010"></a>

## FMetaHumanCharacterUAFEditorModule::GetOverwriteBlueprint

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 126 · function

```
TSubclassOf<AActor> FMetaHumanCharacterUAFEditorModule::GetOverwriteBlueprint(EMetaHumanQualityLevel QualityLevel,FName InAnimationSystemName) const
```

AST · строки 126–162

```
128 Если (InAnimationSystemName != AnimationSystemName)
130   Возвращает {}
133 Если (const UMetaHumanCharacterUAFProjectSettings* Settings = GetDefault<UMetaHumanCharacterUAFProjectSettings>())
135   Объявляет — const TSoftClassPtr<AActor> ActorBlueprint = Settings->Blueprints[QualityLevel];
136   Объявляет — const FString AssetPath = ActorBlueprint.ToSoftObjectPath().GetAssetPathString();
138   Если (!ActorBlueprint.IsNull())
140     Вызывает ActorBlueprint.LoadSynchronous()
141     Если (ActorBlueprint)
143       Возвращает ActorBlueprint.Get()
145     Иначе
147       Вызывает UE_LOGFMT(LogMetaHumanCharacterUAF, Error, "Cannot assemble UAF MetaHuman as the actor blueprint '{AssetPath}' for quality level '{Quality}' is invalid. Does the asset exist on disk?", AssetPath, ("Quality", UEnum::GetValueAsString(QualityLevel)))
152   Иначе
154     Вызывает UE_LOGFMT(LogMetaHumanCharacterUAF, Error, "Cannot assemble UAF MetaHuman as no actor blueprint for quality level '{Quality}' has been chosen. " "Did you select a valid actor blueprint in the project settings in the MetaHuman Character UAF plugin?", ("Quality", UEnum::GetValueAsString(QualityLevel)))
161 Возвращает {}
```

<a id="sym-269011"></a>

## FMetaHumanCharacterUAFEditorModule::ContainsUAFComponent

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 164 · function

```
bool FMetaHumanCharacterUAFEditorModule::ContainsUAFComponent(TNotNull<UBlueprint * > InBlueprint,const TArray<FSubobjectDataHandle> & SubobjectDataHandles)
```

AST · строки 164–178

```
166 Перебор — for (const FSubobjectDataHandle& Handle : SubobjectDataHandles)
168   Если (UActorComponent* ActorComponent = const_cast<UActorComponent*>(Handle.GetData()->GetObjectForBlueprint<UActorComponent>(InBlueprint)))
170     Если (Cast<UUAFComponent>(ActorComponent))
172       Возвращает true
177 Возвращает false
```

<a id="sym-269012"></a>

## FMetaHumanCharacterUAFEditorModule::ModifyBlueprint

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 180 · function

```
void FMetaHumanCharacterUAFEditorModule::ModifyBlueprint(TNotNull<UBlueprint * > InBlueprint)
```

AST с фрагментами · строки 180–273

```
182 Объявляет — AActor* ActorCDO = InBlueprint->GeneratedClass->GetDefaultObject<AActor>();
183 Если (!ActorCDO)
185   Завершает вызов без значения
188 Объявляет — TArray<FSubobjectDataHandle> SubobjectDataHandles;
189 Объявляет — USubobjectDataSubsystem* SubobjectDataSubsystem = USubobjectDataSubsystem::Get();
190 Вызывает SubobjectDataSubsystem->GatherSubobjectData(ActorCDO, SubobjectDataHandles)
191 Записывает в SubobjectDataHandles значение TSet(SubobjectDataHandles).Array()
193 Если (!ContainsUAFComponent(InBlueprint, SubobjectDataHandles))
195   Завершает вызов без значения
198 Перебор — for (const FSubobjectDataHandle& Handle : SubobjectDataHandles)
200   Если (UActorComponent* ActorComponent = const_cast<UActorComponent*>(Handle.GetData()->GetObjectForBlueprint<UActorComponent>(InBlueprint)))
202     Если (USkeletalMeshComponent* SkelMeshComponent = Cast<USkeletalMeshComponent>(ActorComponent))
205       Вызывает SkelMeshComponent->SetEnableAnimation(false)
207       Объявляет — USkeletalMesh* SkeletalMesh = SkelMeshComponent->GetSkeletalMeshAsset();
208       Объявляет — FString ComponentName = ActorComponent->GetName();
209       Вызывает ComponentName.RemoveFromEnd(UActorComponent::ComponentTemplateNameSuffix)
212       Если (ComponentName == TEXT("Face"))
214         Если (!AssignPostProcessAnimation(SkeletalMesh, GetCommonPathFor("Animation/UAF/MetaHuman_Face_AnimGraph.MetaHuman_Face_AnimGraph")))
216           Вызывает UE_LOGFMT(LogMetaHumanCharacterUAF, Error, "Assigning UAF post-process anim graph for '{ComponentName}' failed.", ComponentName)
220       Иначе
220         Если (ComponentName == TEXT("Body"))
222           Если (!AssignPostProcessAnimation(SkeletalMesh, GetCommonPathFor("Animation/UAF/MetaHuman_Body_AnimGraph.MetaHuman_Body_AnimGraph")))
224             Вызывает UE_LOGFMT(LogMetaHumanCharacterUAF, Error, "Assigning UAF post-process anim graph for '{ComponentName}' failed.", ComponentName)
229     Если (UUAFComponent* UAFComponent = Cast<UUAFComponent>(ActorComponent))
232       Объявляет — UE::UAF::FSystemAssetHandleConstView UAFAsset = UAFComponent->GetAssetData();
233       Если (const FUAFSystemFactoryAsset_System* SystemAsset = UAFAsset.GetPtr<FUAFSystemFactoryAsset_System>())
235         Если (UUAFSystem* MutableSystem = const_cast<UUAFSystem*>(SystemAsset->System.Get()))
237           Если (UUAFRigVMAsset* UAFRigVMAsset = CastChecked<UUAFRigVMAsset>(MutableSystem))
239             Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(UAFRigVMAsset))
241               Если (IRigVMClientHost* VMClientHost = Cast<IRigVMClientHost>(EditorData))
243                 Вызывает VMClientHost->RecompileVM()
254 Объявляет — const FString OldPath = TEXT("/" UE_PLUGIN_NAME "/Animation/UAF/");
255 Объявляет — const FString NewPath = GetCommonPathFor("Animation/UAF/");
256 Перебор — for (UEdGraph* Graph : InBlueprint->UbergraphPages)
258   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
260     Если (Node && Node->GetClass()->GetName() == TEXT("K2Node_AnimNextComponentSetVariable"))
262       Перебор — for (UEdGraphPin* Pin : Node->Pins)
264         Если (Pin && Pin->Direction == EGPD_Input && Pin->PinName == TEXT("Variable"))
266           Объявляет — FString& Value = Pin->DefaultValue;
267           Записывает в Value значение Value.Replace(*OldPath, *NewPath)
```

<a id="sym-269013"></a>

## UMetaHumanCharacterUAFProjectSettings::UMetaHumanCharacterUAFProjectSettings

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.cpp, строка 6 · function

```
UMetaHumanCharacterUAFProjectSettings::UMetaHumanCharacterUAFProjectSettings()
```

AST · строки 6–13

```
9 Вызывает Blueprints.Add(EMetaHumanQualityLevel::Cinematic)
10 Вызывает Blueprints.Add(EMetaHumanQualityLevel::High)
11 Вызывает Blueprints.Add(EMetaHumanQualityLevel::Medium)
12 Вызывает Blueprints.Add(EMetaHumanQualityLevel::Low)
```

<a id="sym-269014"></a>

## UMetaHumanCharacterUAFProjectSettings::UMetaHumanCharacterUAFProjectSettings

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.h, строка 17 · prototype

```
UMetaHumanCharacterUAFProjectSettings::UMetaHumanCharacterUAFProjectSettings()
```

[Разбор связанной реализации](symbols-0270.md#sym-269013)

<a id="sym-269015"></a>

## UMetaHumanCharacterUAFProjectSettings::GetCategoryName

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.h, строка 20 · function

```
FName UMetaHumanCharacterUAFProjectSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает FName("Plugins")
```

<a id="sym-269016"></a>

## UMetaHumanCharacterUAFProjectSettings::GetSectionName

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.h, строка 21 · function

```
FName UMetaHumanCharacterUAFProjectSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "MetaHumanCharacterUAF". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FName("MetaHumanCharacterUAF")
```

<a id="sym-269017"></a>

## UMetaHumanCharacterUAFProjectSettings::GetSectionText

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.h, строка 23 · function

```
FText UMetaHumanCharacterUAFProjectSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanCharacterProjectSettings", "SettingsName", "MetaHuman Character UAF". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("MetaHumanCharacterProjectSettings", "SettingsName", "MetaHuman Character UAF")
```

<a id="sym-269018"></a>

## UMetaHumanCharacterUAFProjectSettings::GetSectionDescription

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFProjectSettings.h, строка 24 · function

```
FText UMetaHumanCharacterUAFProjectSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHumanCharacterProjectSettingsDesc", "SettingsDescription", "Configuration settings for MetaHuman Character UAF build features". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает NSLOCTEXT("MetaHumanCharacterProjectSettingsDesc", "SettingsDescription", "Configuration settings for MetaHuman Character UAF build features")
```

<a id="sym-269019"></a>

## FAudioCoreExperimentalModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/AudioExperimentalRuntime/Private/AudioExperimentalRuntimeModule.cpp, строка 10 · function

```
void FAudioCoreExperimentalModule::StartupModule()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-269020"></a>

## FAudioCoreExperimentalModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/AudioExperimentalRuntime/Private/AudioExperimentalRuntimeModule.cpp, строка 13 · function

```
void FAudioCoreExperimentalModule::ShutdownModule()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-269021"></a>

## FCatSoundWaveContainerExtension::RegisterMenus

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 19 · function

```
void FCatSoundWaveContainerExtension::RegisterMenus()
```

AST · строки 19–40

```
21 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
22 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
23 Вызывает check(Section)
24 Вызывает Section->AddDynamicEntry("SoundWaveAssetConversion_CreateCatSoundWaveContainer", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { if (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf<USoundWaveProcedural>(); })) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateCatSoundWaveContainer", "Create Sound Wave Container"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateCatSoundWaveContainerToolTip", "Creates a Sound Wave Container asset from the selected Sound Waves"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FCatSoundWaveContainerExtension::Execute); InSection.AddMenuEntry("SoundWave_CreateCatSoundWaveContainer", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-269022"></a>

## FCatSoundWaveContainerExtension::RegisterMenus::__anon9b1346f90102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 26 · function

```
FCatSoundWaveContainerExtension::RegisterMenus::__anon9b1346f90102(FToolMenuSection& InSection)
```

Лямбда AST · строки 26–39

```
25 Захват лямбды — []
27 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
29   Если (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData) { return AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
31     Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateCatSoundWaveContainer", "Create Sound Wave Container");
32     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateCatSoundWaveContainerToolTip", "Creates a Sound Wave Container asset from the selected Sound Waves");
33     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.SoundCue");
34     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FCatSoundWaveContainerExtension::Execute);
36     Вызывает InSection.AddMenuEntry("SoundWave_CreateCatSoundWaveContainer", Label, ToolTip, Icon, UIAction)
```

<a id="sym-269023"></a>

## FCatSoundWaveContainerExtension::RegisterMenus::__anon9b1346f90102::__anon9b1346f90202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 29 · function

```
FCatSoundWaveContainerExtension::RegisterMenus::__anon9b1346f90102::__anon9b1346f90202(const FAssetData& AssetData)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-269024"></a>

## FCatSoundWaveContainerExtension::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 42 · function

```
void FCatSoundWaveContainerExtension::Execute(const FToolMenuContext & MenuContext)
```

AST · строки 42–81

```
44 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
46 Объявляет — UCatSoundWaveContainerFactory* Factory = NewObject<UCatSoundWaveContainerFactory>();
48 Объявляет — TArray<TWeakObjectPtr<USoundWave>> StagedSoundWaves;
49 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
51   Перебор — for (USoundWave* Wave : Context->LoadSelectedObjectsIf<USoundWave>([](const FAssetData& AssetData) { return !AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
53     Вызывает StagedSoundWaves.Add(Wave)
56   Если (StagedSoundWaves.Num() == 0)
58     Завершает вызов без значения
61   Объявляет — FString PackageName = StagedSoundWaves[0]->GetPackage()->GetName();
62   Объявляет — FString Suffix = TEXT("");
63   Объявляет — FString NewPackageName;
64   Объявляет — FString NewName;
65   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageName, Suffix, NewPackageName, NewName)
66   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(NewPackageName);
68   Объявляет — UObject* NewAsset = AssetToolsModule.Get().CreateAsset(NewName, PackagePath, UCatSoundWaveContainer::StaticClass(), Factory);
70   Если (UCatSoundWaveContainer* Container = Cast<UCatSoundWaveContainer>(NewAsset))
72     Перебор — for (const TWeakObjectPtr<USoundWave>& SoundWave : StagedSoundWaves)
74       Вызывает Container->Entries.Emplace(FCatSoundWaveContainerEntry(SoundWave.Get()))
77     Объявляет — TArray<UObject*> Assets = { NewAsset };
78     Вызывает FAssetToolsModule::GetModule().Get().SyncBrowserToAssets(Assets)
```

<a id="sym-269025"></a>

## FCatSoundWaveContainerExtension::Execute::__anon9b1346f90302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 51 · function

```
FCatSoundWaveContainerExtension::Execute::__anon9b1346f90302(const FAssetData& AssetData)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-269026"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetDisplayName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 83 · function

```
FText UAssetDefinition_CatSoundWaveContainer::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CatSoundWaveContainerDefinition", "Sound Wave Container". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("CatSoundWaveContainerDefinition", "Sound Wave Container")
```

<a id="sym-269027"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetColor

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 88 · function

```
FLinearColor UAssetDefinition_CatSoundWaveContainer::GetAssetColor() const
```

AST · строки 88–91

```
90 Возвращает FLinearColor(FColor(80, 120, 255))
```

<a id="sym-269028"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetClass

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 93 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CatSoundWaveContainer::GetAssetClass() const
```

Возвращает результат UCatSoundWaveContainer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает UCatSoundWaveContainer::StaticClass()
```

<a id="sym-269029"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetCategories

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 98 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CatSoundWaveContainer::GetAssetCategories() const
```

AST · строки 98–105

```
100 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, LOCTEXT("AssetDefinition_CatSoundWaveContainerSubMenu", "Experimental")) };
104 Возвращает Categories
```

<a id="sym-269030"></a>

## UAssetDefinition_CatSoundWaveContainer::CanImport

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.cpp, строка 107 · function

```
bool UAssetDefinition_CatSoundWaveContainer::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-269031"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetDisplayName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 17 · prototype

```
FText UAssetDefinition_CatSoundWaveContainer::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269026)

<a id="sym-269032"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetColor

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_CatSoundWaveContainer::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269027)

<a id="sym-269033"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetClass

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_CatSoundWaveContainer::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269028)

<a id="sym-269034"></a>

## UAssetDefinition_CatSoundWaveContainer::GetAssetCategories

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_CatSoundWaveContainer::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269029)

<a id="sym-269035"></a>

## UAssetDefinition_CatSoundWaveContainer::CanImport

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 21 · prototype

```
bool UAssetDefinition_CatSoundWaveContainer::CanImport() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269030)

<a id="sym-269036"></a>

## FCatSoundWaveContainerExtension::RegisterMenus

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 27 · prototype

```
void FCatSoundWaveContainerExtension::RegisterMenus()
```

[Разбор связанной реализации](symbols-0270.md#sym-269021)

<a id="sym-269037"></a>

## FCatSoundWaveContainerExtension::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/AssetDefinitions/AssetDefinition_CatSoundWaveContainer.h, строка 28 · prototype

```
void FCatSoundWaveContainerExtension::Execute(const FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0270.md#sym-269024)

<a id="sym-269038"></a>

## UCatSoundWaveContainerFactory::UCatSoundWaveContainerFactory

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/CatSoundWaveContainerFactory.cpp, строка 7 · function

```
UCatSoundWaveContainerFactory::UCatSoundWaveContainerFactory()
```

AST · строки 7–13

```
9 Записывает в SupportedClass значение UCatSoundWaveContainer::StaticClass()
10 Записывает в bCreateNew значение true
11 Записывает в bText значение false
12 Записывает в bEditorImport значение false
```

<a id="sym-269039"></a>

## UCatSoundWaveContainerFactory::FactoryCreateNew

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/CatSoundWaveContainerFactory.cpp, строка 15 · function

```
UObject * UCatSoundWaveContainerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject *,FFeedbackContext *)
```

AST · строки 15–18

```
17 Возвращает NewObject<UCatSoundWaveContainer>(InParent, InName, Flags)
```

<a id="sym-269040"></a>

## UCatSoundWaveContainerFactory::UCatSoundWaveContainerFactory

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/CatSoundWaveContainerFactory.h, строка 15 · prototype

```
UCatSoundWaveContainerFactory::UCatSoundWaveContainerFactory()
```

[Разбор связанной реализации](symbols-0270.md#sym-269038)

<a id="sym-269041"></a>

## UCatSoundWaveContainerFactory::FactoryCreateNew

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/CatSoundWaveContainerFactory.h, строка 17 · prototype

```
UObject * UCatSoundWaveContainerFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0270.md#sym-269039)

<a id="sym-269042"></a>

## FExampleWidgetNodeConfigurationCustomization::FExampleWidgetNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.cpp, строка 22 · function

```
FExampleWidgetNodeConfigurationCustomization::FExampleWidgetNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

AST · строки 22–29

```
23 Инициализирует — : Metasound::Editor::FMetaSoundNodeConfigurationCustomization(InStructProperty, InNode)
25 Если (InStructProperty && InStructProperty->IsValidHandle())
27   Записывает в StructPropertyPath значение InStructProperty->GeneratePathToProperty()
```

<a id="sym-269043"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.cpp, строка 31 · function

```
void FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 31–85

```
33 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ChildRow.GetPropertyHandle();
34 Если (!ChildHandle || !ChildHandle->IsValidHandle())
36   Завершает вызов без значения
39 Объявляет — const FString PropertyPath = ChildHandle->GeneratePathToProperty();
41 Объявляет — using namespace MetasoundExampleNodeDetailsCustomizationPrivate;
42 Если (PropertyPath == StructPropertyPath + StructIdentifierWithDelimiters + GET_MEMBER_NAME_CHECKED(FMetaSoundWidgetExampleNodeConfiguration, MyFloat).ToString())
44   Записывает в MyFloatPropertyHandle значение ChildHandle
46   Объявляет — TSharedPtr<SWidget> NameWidget;
47   Объявляет — TSharedPtr<SWidget> ValueWidget;
48   Объявляет — FDetailWidgetRow Row;
50   Вызывает ChildRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
52   Операция — ChildRow.CustomWidget(true) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SSlider) .MinValue(0.0f) .MaxValue(1.0f) .Value_Lambda([Handle=ChildRow.GetPropertyHandle()]{ float Value = 0.0f; if (Handle.IsValid() && Handle->IsValidHandle()) { Handle->GetValue(Value); } return Value; }) .OnValueChanged_Lambda([Handle = ChildRow.GetPropertyHandle()](float Value) { if (Handle.IsValid() && Handle->IsValidHandle()) { Handle->SetValue(Value); } }) ]
80 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FExampleWidgetNodeConfigurationCustomization::OnChildPropertyChanged);
81 Вызывает ChildHandle->SetOnPropertyValueChangedWithData(OnValueChangedDelegate)
84 Вызывает Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded(ChildRow)
```

<a id="sym-269044"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded::__anonb5a63b100102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.cpp, строка 62 · function

```
FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded::__anonb5a63b100102
```

Лямбда AST · строки 62–69

```
62 Захват лямбды — [Handle=ChildRow.GetPropertyHandle()]
63 Объявляет — float Value = 0.0f;
64 Если (Handle.IsValid() && Handle->IsValidHandle())
66   Вызывает Handle->GetValue(Value)
68 Возвращает Value
```

<a id="sym-269045"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded::__anonb5a63b100202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.cpp, строка 71 · function

```
FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded::__anonb5a63b100202(float Value)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [Handle = ChildRow.GetPropertyHandle()]
72 Если (Handle.IsValid() && Handle->IsValidHandle())
74   Вызывает Handle->SetValue(Value)
```

<a id="sym-269046"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.cpp, строка 87 · function

```
void FExampleWidgetNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 87–112

```
89 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundWidgetExampleNodeConfiguration, MyFloat))
91   Если (GraphNode.IsValid() && MyFloatPropertyHandle.IsValid() && MyFloatPropertyHandle->IsValidHandle())
93     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
94     Объявляет — const FGuid& NodeID = GraphNode->GetNodeID();
99     Объявляет — const TConstStructView<FMetaSoundFrontendNodeConfiguration>& Config = DocBuilder.FindNodeConfiguration(NodeID);
100     Если (!Config.IsValid())
102       Завершает вызов без значения
104     Объявляет — TSharedPtr<const Metasound::IOperatorData> OperatorData = Config.Get().GetOperatorData();
106     Объявляет — const TSharedPtr<const Metasound::Experimental::FWidgetExampleOperatorData> WidgetOperatorData = StaticCastSharedPtr<const Metasound::Experimental::FWidgetExampleOperatorData>(OperatorData);
108     Объявляет — TSharedPtr<Metasound::Experimental::FWidgetExampleOperatorData> MutableWidgetOperatorData = ConstCastSharedPtr<Metasound::Experimental::FWidgetExampleOperatorData>(WidgetOperatorData);
109     Вызывает MyFloatPropertyHandle->GetValue(MutableWidgetOperatorData->MyFloat)
```

<a id="sym-269047"></a>

## FExampleWidgetNodeConfigurationCustomization::FExampleWidgetNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.h, строка 9 · prototype

```
FExampleWidgetNodeConfigurationCustomization::FExampleWidgetNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

[Разбор связанной реализации](symbols-0270.md#sym-269042)

<a id="sym-269048"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.h, строка 11 · prototype

```
void FExampleWidgetNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0270.md#sym-269043)

<a id="sym-269049"></a>

## FExampleWidgetNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExampleNodeDetailsCustomization.h, строка 14 · prototype

```
void FExampleWidgetNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0270.md#sym-269046)

<a id="sym-269050"></a>

## FMetasoundExperimentalEditorModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 21 · prototype

```
void FMetasoundExperimentalEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269053)

Комментарий исходника

```
~ Begin IModuleInterface API
```

<a id="sym-269051"></a>

## FMetasoundExperimentalEditorModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 22 · prototype

```
void FMetasoundExperimentalEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269058)

<a id="sym-269052"></a>

## FMetasoundExperimentalEditorModule::RegisterMenus

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 26 · prototype

```
void FMetasoundExperimentalEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0270.md#sym-269057)

<a id="sym-269053"></a>

## FMetasoundExperimentalEditorModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 29 · function

```
void FMetasoundExperimentalEditorModule::StartupModule()
```

AST · строки 29–57

```
31 Объявляет — using namespace Metasound::Editor;
32 Объявляет — IMetasoundEditorModule& MetasoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
33 Вызывает MetasoundEditorModule.RegisterCustomNodeConfigurationDetailsCustomization( FMetaSoundWidgetExampleNodeConfiguration::StaticStruct()->GetFName(), [](TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode) { return MakeShareable(new FExampleWidgetNodeConfigurationCustomization(InStructProperty, InNode)); })
39 Вызывает MetasoundEditorModule.RegisterCustomNodeConfigurationDetailsCustomization( FMetaSoundMappingFunctionNodeConfiguration::StaticStruct()->GetFName(), [](TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode) { return MakeShareable(new FMappingFunctionNodeConfigurationCustomization(InStructProperty, InNode)); })
45 Вызывает MetasoundEditorModule.RegisterCustomNodeConfigurationDetailsCustomization( FMetaSoundGranulatorNodeConfiguration::StaticStruct()->GetFName(), [](TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode) { return MakeShareable(new FGranularNodeConfigurationCustomization(InStructProperty, InNode)); })
51 Объявляет — TSharedRef<IMetaSoundGraphPanelPinFactory> PinFactory = MetasoundEditorModule.GetGraphPanelPinFactory();
52 Вызывает PinFactory->RegisterPin("Enum:CurveFunction", FGraphPinParams { .PinCategory = "Int32" })
54 Вызывает PinFactory->RegisterPin("CatExperimental::SoundWaveContainerAsset")
56 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FMetasoundExperimentalEditorModule::RegisterMenus))
```

<a id="sym-269054"></a>

## FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 36 · function

```
FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0102(TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает MakeShareable(new FExampleWidgetNodeConfigurationCustomization(InStructProperty, InNode))
```

<a id="sym-269055"></a>

## FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 42 · function

```
FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0202(TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает MakeShareable(new FMappingFunctionNodeConfigurationCustomization(InStructProperty, InNode))
```

<a id="sym-269056"></a>

## FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 48 · function

```
FMetasoundExperimentalEditorModule::StartupModule::__anon69cb389a0302(TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — []
49 Возвращает MakeShareable(new FGranularNodeConfigurationCustomization(InStructProperty, InNode))
```

<a id="sym-269057"></a>

## FMetasoundExperimentalEditorModule::RegisterMenus

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 59 · function

```
void FMetasoundExperimentalEditorModule::RegisterMenus()
```

AST · строки 59–63

```
61 Объявляет — FToolMenuOwnerScoped MenuOwner(this);
62 Вызывает FCatSoundWaveContainerExtension::RegisterMenus()
```

<a id="sym-269058"></a>

## FMetasoundExperimentalEditorModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundExperimentalEditorModule.cpp, строка 65 · function

```
void FMetasoundExperimentalEditorModule::ShutdownModule()
```

AST · строки 65–81

```
67 Объявляет — using namespace Metasound::Editor;
68 Если (FModuleManager::Get().IsModuleLoaded(IMetasoundEditorModule::ModuleName))
70   Объявляет — IMetasoundEditorModule& MetasoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
71   Вызывает MetasoundEditorModule.UnregisterCustomNodeConfigurationDetailsCustomization(FMetaSoundWidgetExampleNodeConfiguration::StaticStruct()->GetFName())
72   Вызывает MetasoundEditorModule.UnregisterCustomNodeConfigurationDetailsCustomization(FMetaSoundMappingFunctionNodeConfiguration::StaticStruct()->GetFName())
73   Вызывает MetasoundEditorModule.UnregisterCustomNodeConfigurationDetailsCustomization(FMetaSoundGranulatorNodeConfiguration::StaticStruct()->GetFName())
74   Объявляет — TSharedRef<IMetaSoundGraphPanelPinFactory> PinFactory = MetasoundEditorModule.GetGraphPanelPinFactory();
75   Вызывает PinFactory->UnregisterPin("Enum:CurveFunction")
76   Вызывает PinFactory->UnregisterPin("CatExperimental::SoundWaveContainerAsset")
79 Вызывает UToolMenus::UnRegisterStartupCallback(this)
80 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-269059"></a>

## FGranularNodeConfigurationCustomization::FGranularNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.cpp, строка 20 · function

```
FGranularNodeConfigurationCustomization::FGranularNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

AST · строки 20–27

```
21 Инициализирует — : Metasound::Editor::FMetaSoundNodeConfigurationCustomization(InStructProperty, InNode)
23 Если (InStructProperty && InStructProperty->IsValidHandle())
25   Записывает в StructPropertyPath значение InStructProperty->GeneratePathToProperty()
```

<a id="sym-269060"></a>

## FGranularNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.cpp, строка 29 · function

```
void FGranularNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 29–51

```
31 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ChildRow.GetPropertyHandle();
32 Если (!ChildHandle || !ChildHandle->IsValidHandle())
34   Завершает вызов без значения
37 Объявляет — const FString PropertyPath = ChildHandle->GeneratePathToProperty();
39 Объявляет — using namespace MetasoundGranularNodeDetailsCustomizationPrivate;
40 Если (PropertyPath == StructPropertyPath + StructIdentifierWithDelimiters + GET_MEMBER_NAME_CHECKED(FMetaSoundGranulatorNodeConfiguration, GranularEnvelope).ToString())
42   Записывает в EnvelopeTypePropertyHandle значение ChildHandle
46 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FGranularNodeConfigurationCustomization::OnChildPropertyChanged);
47 Вызывает ChildHandle->SetOnPropertyValueChangedWithData(OnValueChangedDelegate)
50 Вызывает Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded(ChildRow)
```

<a id="sym-269061"></a>

## FGranularNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.cpp, строка 53 · function

```
void FGranularNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 53–79

```
55 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMetaSoundGranulatorNodeConfiguration, GranularEnvelope))
57   Если (GraphNode.IsValid() && EnvelopeTypePropertyHandle.IsValid() && EnvelopeTypePropertyHandle->IsValidHandle())
59     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
60     Объявляет — const FGuid& NodeID = GraphNode->GetNodeID();
65     Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Config = DocBuilder.FindNodeConfiguration(NodeID);
66     Объявляет — TSharedPtr<const Metasound::IOperatorData> OperatorData = Config.Get().GetOperatorData();
67     Объявляет — const TSharedPtr<const Metasound::GranulatorPrivate::FGranulatorOperatorData> GranularOperatorData = StaticCastSharedPtr<const Metasound::GranulatorPrivate::FGranulatorOperatorData>(OperatorData);
68     Объявляет — TSharedPtr<Metasound::GranulatorPrivate::FGranulatorOperatorData> MutableOperatorData = ConstCastSharedPtr<Metasound::GranulatorPrivate::FGranulatorOperatorData>(GranularOperatorData);
70     Объявляет — TArray<void*> RawData;
71     Вызывает EnvelopeTypePropertyHandle->AccessRawData(RawData)
72     Если (RawData.Num() > 0)
74       Объявляет — EGranularEnvelope* GranularEnvelope = static_cast<EGranularEnvelope*>(RawData[0]);
75       Записывает в MutableOperatorData->GranularEnvelope значение *GranularEnvelope
```

<a id="sym-269062"></a>

## FGranularNodeConfigurationCustomization::FGranularNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.h, строка 9 · prototype

```
FGranularNodeConfigurationCustomization::FGranularNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

[Разбор связанной реализации](symbols-0270.md#sym-269059)

<a id="sym-269063"></a>

## FGranularNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.h, строка 11 · prototype

```
void FGranularNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0270.md#sym-269060)

<a id="sym-269064"></a>

## FGranularNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundGranularNodeDetailsCustomization.h, строка 14 · prototype

```
void FGranularNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0270.md#sym-269061)

<a id="sym-269065"></a>

## FMappingFunctionNodeConfigurationCustomization::FMappingFunctionNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 18 · function

```
FMappingFunctionNodeConfigurationCustomization::FMappingFunctionNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

AST · строки 18–25

```
19 Инициализирует — : Metasound::Editor::FMetaSoundNodeConfigurationCustomization(InStructProperty, InNode)
21 Если (InStructProperty && InStructProperty->IsValidHandle())
23   Записывает в StructPropertyPath значение InStructProperty->GeneratePathToProperty()
```

<a id="sym-269066"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 27 · function

```
TArray<FRichCurveEditInfo> FMappingFunctionNodeConfigurationCustomization::GetCurves()
```

AST · строки 27–36

```
29 Объявляет — TArray<FRichCurveEditInfo> Curves;
30 Если (RuntimeCurve)
33   Вызывает Curves.Add(FRichCurveEditInfo(RuntimeCurve->GetRichCurve()))
35 Возвращает Curves
```

<a id="sym-269067"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 38 · function

```
TArray<FRichCurveEditInfoConst> FMappingFunctionNodeConfigurationCustomization::GetCurves() const
```

AST · строки 38–47

```
40 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
41 Если (RuntimeCurve)
44   Вызывает Curves.Add(FRichCurveEditInfoConst(RuntimeCurve->GetRichCurve()))
46 Возвращает Curves
```

<a id="sym-269068"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 49 · function

```
void FMappingFunctionNodeConfigurationCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

AST · строки 49–55

```
51 Если (RuntimeCurve)
53   Вызывает Curves.Add(FRichCurveEditInfoConst(RuntimeCurve->GetRichCurveConst()))
```

<a id="sym-269069"></a>

## FMappingFunctionNodeConfigurationCustomization::IsValidCurve

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 58 · function

```
bool FMappingFunctionNodeConfigurationCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

AST · строки 58–62

```
61 Возвращает RuntimeCurve && (CurveInfo.CurveToEdit == RuntimeCurve->GetRichCurve())
```

<a id="sym-269070"></a>

## FMappingFunctionNodeConfigurationCustomization::MakeTransactional

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 64 · function

```
void FMappingFunctionNodeConfigurationCustomization::MakeTransactional()
```

AST · строки 64–74

```
67 Перебор — for (UObject* Owner : OwnerObjects)
69   Если (Owner)
71     Вызывает Owner->SetFlags(RF_Transactional)
```

<a id="sym-269071"></a>

## FMappingFunctionNodeConfigurationCustomization::ModifyOwner

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 76 · function

```
void FMappingFunctionNodeConfigurationCustomization::ModifyOwner()
```

AST · строки 76–86

```
79 Перебор — for (UObject* Owner : OwnerObjects)
81   Если (Owner)
83     Вызывает Owner->Modify()
```

<a id="sym-269072"></a>

## FMappingFunctionNodeConfigurationCustomization::ModifyOwnerChange

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 88 · function

```
void FMappingFunctionNodeConfigurationCustomization::ModifyOwnerChange()
```

AST · строки 88–98

```
91 Перебор — for (UObject* Owner : OwnerObjects)
93   Если (Owner)
95     Вызывает Owner->Modify()
```

<a id="sym-269073"></a>

## FMappingFunctionNodeConfigurationCustomization::OnCurveChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 100 · function

```
void FMappingFunctionNodeConfigurationCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 100–181

```
103 Объявляет — FRichCurve* RichCurve = RuntimeCurve ? RuntimeCurve->GetRichCurve() : nullptr;
104 Если (!RichCurve)
106   Завершает вызов без значения
109 Объявляет — bool bCurveModified = false;
112 Перебор — for (FRichCurveKey& Key : RichCurve->Keys)
114   Если (Key.Time < 0.0f)
114     Записывает в Key.Time значение 0.0f
114     Записывает в bCurveModified значение true
115   Если (Key.Time > 1.0f)
115     Записывает в Key.Time значение 1.0f
115     Записывает в bCurveModified значение true
116   Если (Key.Value < 0.0f)
116     Записывает в Key.Value значение 0.0f
116     Записывает в bCurveModified значение true
117   Если (Key.Value > 1.0f)
117     Записывает в Key.Value значение 1.0f
117     Записывает в bCurveModified значение true
121 Если (RichCurve->Keys.Num() == 0 || RichCurve->Keys[0].Time > 0.0f)
123   Объявляет — float NewValue = (RichCurve->Keys.Num() > 0) ? RichCurve->Eval(0.0f) : 0.0f;
124   Вызывает RichCurve->AddKey(0.0f, NewValue)
125   Записывает в RichCurve->Keys[0].InterpMode значение RCIM_Linear
126   Записывает в bCurveModified значение true
129 Если (RichCurve->Keys.Num() == 0 || RichCurve->Keys.Last().Time < 1.0f)
131   Объявляет — float NewValue = (RichCurve->Keys.Num() > 0) ? RichCurve->Eval(1.0f) : 1.0f;
132   Вызывает RichCurve->AddKey(1.0f, NewValue)
133   Записывает в RichCurve->Keys.Last().InterpMode значение RCIM_Linear
134   Записывает в bCurveModified значение true
138 Если (RichCurve->Keys.Num() >= 2)
140   Объявляет — FRichCurveKey& FirstKey = RichCurve->Keys[0];
141   Объявляет — FRichCurveKey& LastKey = RichCurve->Keys.Last();
142   Если (!FMath::IsNearlyZero(FirstKey.Time))
144     Записывает в FirstKey.Time значение 0.0f
145     Записывает в bCurveModified значение true
147   Если (!FMath::IsNearlyEqual(LastKey.Time, 1.0f))
149     Записывает в LastKey.Time значение 1.0f
150     Записывает в bCurveModified значение true
154 Если (bCurveModified)
157   Объявляет — FProperty* CurveProperty = CurvePropertyHandle.IsValid() ? CurvePropertyHandle->GetProperty() : nullptr;
158   Если (CurveProperty)
160     Перебор — for (UObject* Owner : OwnerObjects)
162       Если (Owner)
164         Вызывает Owner->PreEditChange(CurveProperty)
167     Объявляет — FPropertyChangedEvent ChangeEvent(CurveProperty, EPropertyChangeType::ValueSet);
168     Перебор — for (UObject* Owner : OwnerObjects)
170       Если (Owner)
172         Вызывает Owner->PostEditChangeProperty(ChangeEvent)
178 Вызывает UpdateMappingFunctionData()
180 Завершает вызов без значения
```

<a id="sym-269074"></a>

## FMappingFunctionNodeConfigurationCustomization::GetOwners

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 183 · function

```
TArray<const UObject * > FMappingFunctionNodeConfigurationCustomization::GetOwners() const
```

AST · строки 183–194

```
185 Объявляет — TArray<const UObject*> Result;
186 Перебор — for (UObject* Owner : OwnerObjects)
188   Если (Owner)
190     Вызывает Result.Add(Owner)
193 Возвращает Result
```

<a id="sym-269075"></a>

## FMappingFunctionNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 196 · function

```
void FMappingFunctionNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 196–288

```
198 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ChildRow.GetPropertyHandle();
199 Если (!ChildHandle || !ChildHandle->IsValidHandle())
201   Завершает вызов без значения
204 Объявляет — const FString PropertyPath = ChildHandle->GeneratePathToProperty();
206 Если (PropertyPath == StructPropertyPath + TEXT(".Struct.") + GET_MEMBER_NAME_CHECKED(FMetaSoundMappingFunctionNodeConfiguration, MappingFunction).ToString())
208   Записывает в CurvePropertyHandle значение ChildHandle
209   Записывает в RuntimeCurve значение nullptr
210   Вызывает OwnerObjects.Empty()
213   Объявляет — TArray<void*> RawData;
214   Вызывает CurvePropertyHandle->AccessRawData(RawData)
215   Если (RawData.Num() > 0)
217     Записывает в RuntimeCurve значение static_cast<FRuntimeFloatCurve*>(RawData[0])
219   Если (!RuntimeCurve)
221     Завершает вызов без значения
225   Вызывает CurvePropertyHandle->GetOuterObjects(OwnerObjects)
228   Объявляет — FRichCurve* RichCurve = RuntimeCurve->GetRichCurve();
229   Если (RichCurve->GetNumKeys() == 0)
231     Вызывает RichCurve->AddKey(0.0f, 0.0f)
232     Вызывает RichCurve->AddKey(1.0f, 1.0f)
235     Записывает в RichCurve->Keys[0].InterpMode значение RCIM_Linear
236     Записывает в RichCurve->Keys.Last().InterpMode значение RCIM_Linear
239   Записывает в CurveEditorWidget значение SNew(SCurveEditor) .ViewMinInput(0.0f) .ViewMaxInput(1.0f) .ViewMinOutput(0.0f) .ViewMaxOutput(1.0f) .ZoomToFitHorizontal(false) .ZoomToFitVertical(false) .ShowInputGridNumbers(false) .ShowOutputGridNumbers(false) .AllowZoomOutput(false) .TimelineLength(1.0f) .HideUI(true) .ShowZoomButtons(false) .DesiredSize(FVector2D(300,200)) .ShowCurveSelector(false)
255   Вызывает CurveEditorWidget->SetCurveOwner(this)
257   Объявляет — TSharedPtr<SWidget> NameWidget;
258   Объявляет — TSharedPtr<SWidget> ValueWidget;
259   Объявляет — FDetailWidgetRow Row;
261   Вызывает ChildRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
262   Операция — ChildRow.CustomWidget(true) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(200) .MaxDesiredWidth(400) [ CurveEditorWidget.ToSharedRef() ]
274 Иначе
274   Если (PropertyPath == StructPropertyPath + TEXT(".Struct.") + GET_MEMBER_NAME_CHECKED(FMetaSoundMappingFunctionNodeConfiguration, bWrapInputs).ToString())
276     Записывает в bWrapInputsPropertyHandle значение ChildHandle
280 Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMappingFunctionNodeConfigurationCustomization::OnChildPropertyChanged);
281 Вызывает ChildHandle->SetOnPropertyValueChangedWithData(OnValueChangedDelegate)
284 Вызывает Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded(ChildRow)
287 Вызывает UpdateMappingFunctionData()
```

<a id="sym-269076"></a>

## FMappingFunctionNodeConfigurationCustomization::UpdateMappingFunctionData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 290 · function

```
void FMappingFunctionNodeConfigurationCustomization::UpdateMappingFunctionData()
```

AST · строки 290–319

```
292 Если (GraphNode.IsValid())
294   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
295   Объявляет — const FGuid& NodeID = GraphNode->GetNodeID();
297   Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Config = DocBuilder.FindNodeConfiguration(NodeID);
298   Объявляет — TSharedPtr<const Metasound::IOperatorData> OperatorData = Config.Get().GetOperatorData();
299   Объявляет — const TSharedPtr<const Metasound::Experimental::FMappingFunctionNodeOperatorData> MappingFunctionOperatorData = StaticCastSharedPtr<const Metasound::Experimental::FMappingFunctionNodeOperatorData>(OperatorData);
300   Объявляет — TSharedPtr<Metasound::Experimental::FMappingFunctionNodeOperatorData> MutableMappingFunctionOperatorData = ConstCastSharedPtr<Metasound::Experimental::FMappingFunctionNodeOperatorData>(MappingFunctionOperatorData);
302   Если (CurvePropertyHandle.IsValid() && CurvePropertyHandle->IsValidHandle())
305     Объявляет — TArray<void*> RawData;
306     Вызывает CurvePropertyHandle->AccessRawData(RawData)
307     Если (RawData.Num() > 0)
309       Объявляет — FRuntimeFloatCurve* Curve = static_cast<FRuntimeFloatCurve*>(RawData[0]);
310       Записывает в MutableMappingFunctionOperatorData->MappingFunction значение *Curve
313   Иначе
313     Если (bWrapInputsPropertyHandle.IsValid() && bWrapInputsPropertyHandle->IsValidHandle())
316       Вызывает bWrapInputsPropertyHandle->GetValue(MutableMappingFunctionOperatorData->bWrapInputs)
```

<a id="sym-269077"></a>

## FMappingFunctionNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.cpp, строка 322 · function

```
void FMappingFunctionNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление UpdateMappingFunctionData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–326

```
324 Вызывает UpdateMappingFunctionData()
```

<a id="sym-269078"></a>

## FMappingFunctionNodeConfigurationCustomization::FMappingFunctionNodeConfigurationCustomization

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 11 · prototype

```
FMappingFunctionNodeConfigurationCustomization::FMappingFunctionNodeConfigurationCustomization(TSharedPtr<IPropertyHandle> InStructProperty,TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

[Разбор связанной реализации](symbols-0270.md#sym-269065)

<a id="sym-269079"></a>

## FMappingFunctionNodeConfigurationCustomization::OnChildRowAdded

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 13 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

[Разбор связанной реализации](symbols-0270.md#sym-269075)

<a id="sym-269080"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 16 · prototype

```
TArray<FRichCurveEditInfo> FMappingFunctionNodeConfigurationCustomization::GetCurves()
```

[Разбор связанной реализации](symbols-0270.md#sym-269066)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-269081"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 17 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269068)

<a id="sym-269082"></a>

## FMappingFunctionNodeConfigurationCustomization::GetCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 18 · prototype

```
TArray<FRichCurveEditInfoConst> FMappingFunctionNodeConfigurationCustomization::GetCurves() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269067)

<a id="sym-269083"></a>

## FMappingFunctionNodeConfigurationCustomization::HasRichCurves

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 19 · function

```
bool FMappingFunctionNodeConfigurationCustomization::HasRichCurves() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-269084"></a>

## FMappingFunctionNodeConfigurationCustomization::IsLinearColorCurve

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 20 · function

```
bool FMappingFunctionNodeConfigurationCustomization::IsLinearColorCurve() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-269085"></a>

## FMappingFunctionNodeConfigurationCustomization::IsValidCurve

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 21 · prototype

```
bool FMappingFunctionNodeConfigurationCustomization::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-0270.md#sym-269069)

<a id="sym-269086"></a>

## FMappingFunctionNodeConfigurationCustomization::MakeTransactional

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 22 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::MakeTransactional()
```

[Разбор связанной реализации](symbols-0270.md#sym-269070)

<a id="sym-269087"></a>

## FMappingFunctionNodeConfigurationCustomization::ModifyOwner

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 23 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::ModifyOwner()
```

[Разбор связанной реализации](symbols-0270.md#sym-269071)

<a id="sym-269088"></a>

## FMappingFunctionNodeConfigurationCustomization::ModifyOwnerChange

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 24 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::ModifyOwnerChange()
```

[Разбор связанной реализации](symbols-0270.md#sym-269072)

<a id="sym-269089"></a>

## FMappingFunctionNodeConfigurationCustomization::OnCurveChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 25 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

[Разбор связанной реализации](symbols-0270.md#sym-269073)

<a id="sym-269090"></a>

## FMappingFunctionNodeConfigurationCustomization::GetOwners

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 26 · prototype

```
TArray<const UObject * > FMappingFunctionNodeConfigurationCustomization::GetOwners() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269074)

<a id="sym-269091"></a>

## FMappingFunctionNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 29 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0270.md#sym-269077)

<a id="sym-269092"></a>

## FMappingFunctionNodeConfigurationCustomization::UpdateMappingFunctionData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEditor/Private/MetasoundMappingFunctionDetailsCustomization.h, строка 30 · prototype

```
void FMappingFunctionNodeConfigurationCustomization::UpdateMappingFunctionData()
```

[Разбор связанной реализации](symbols-0270.md#sym-269076)

<a id="sym-269093"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCatSoundWaveContainer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-269094"></a>

## UCatSoundWaveContainer::PostEditChangeChainProperty

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 15 · function

```
void UCatSoundWaveContainer::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 15–29

```
17 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
19 Если (PropertyChangedChainEvent.ChangeType == EPropertyChangeType::Interactive)
21   Завершает вызов без значения
24 Если (Proxy.IsValid())
26   Объявляет — FCatSoundWaveContainerData NewData(Proxy->GetData().InitParams, *this);
27   Записывает в Proxy значение Proxy->New(MoveTemp(NewData))
```

<a id="sym-269095"></a>

## UCatSoundWaveContainer::CreateProxyData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 33 · function

```
TSharedPtr<Audio::IProxyData> UCatSoundWaveContainer::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 33–41

```
35 Если (!Proxy)
37   Объявляет — FCatSoundWaveContainerData Data(InitParams, *this);
38   Записывает в Proxy значение FCatSoundWaveContainerProxy::Create(MoveTemp(Data))
40 Возвращает Proxy
```

<a id="sym-269096"></a>

## UCatSoundWaveContainer::RebuildProxy

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 43 · function

```
void UCatSoundWaveContainer::RebuildProxy()
```

AST · строки 43–57

```
45 Если (Proxy.IsValid())
47   Объявляет — FCatSoundWaveContainerData NewData(Proxy->GetData().InitParams, *this);
48   Записывает в Proxy значение Proxy->New(MoveTemp(NewData))
50 Иначе
52   Объявляет — Audio::FProxyDataInitParams InitParams;
53   Записывает в InitParams.NameOfFeatureRequestingProxy значение TEXT("CatSoundWaveContainer")
54   Объявляет — FCatSoundWaveContainerData Data(InitParams, *this);
55   Записывает в Proxy значение FCatSoundWaveContainerProxy::Create(MoveTemp(Data))
```

<a id="sym-269097"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 59 · function

```
FCatSoundWaveContainerData::FCatSoundWaveContainerData(const Audio::FProxyDataInitParams & InInitParams)
```

AST · строки 59–62

```
60 Инициализирует — : InitParams(InInitParams)
61 Пустое тело функции.
```

<a id="sym-269098"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 64 · function

```
FCatSoundWaveContainerData::FCatSoundWaveContainerData(const Audio::FProxyDataInitParams & InInitParams,const UCatSoundWaveContainer & SoundWaveContainer)
```

AST · строки 64–68

```
65 Инициализирует — : InitParams(InInitParams)
67 Вызывает Update(SoundWaveContainer)
```

<a id="sym-269099"></a>

## FCatSoundWaveContainerData::Update

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 70 · function

```
void FCatSoundWaveContainerData::Update(const UCatSoundWaveContainer & SoundWaveContainer)
```

AST · строки 70–86

```
72 Записывает в Type значение SoundWaveContainer.Type
73 Вызывает Entries.SetNum(SoundWaveContainer.Entries.Num())
74 Цикл — for (int32 Idx = 0; Idx < SoundWaveContainer.Entries.Num(); ++Idx)
76   Записывает в Entries[Idx] значение FEntry(InitParams, SoundWaveContainer.Entries[Idx])
77   Записывает в Entries[Idx].Weight значение SoundWaveContainer.Entries[Idx].Weight
79   Если (!Entries[Idx].SoundWave.IsValid())
81     Вызывает UE_LOGFMT(LogCatSoundWaveContainer, Warning, "Invalid or null asset in CAT SoundWaveContainer at Entry[{0}] ({1})", Idx, SoundWaveContainer.GetFName())
```

<a id="sym-269100"></a>

## FCatSoundWaveContainerData::GetContainedWaveProxies

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 88 · function

```
TArray<FSoundWaveProxyPtr> FCatSoundWaveContainerData::GetContainedWaveProxies() const
```

AST · строки 88–100

```
90 Объявляет — TArray<FSoundWaveProxyPtr> Result;
91 Вызывает Result.Reserve(Entries.Num())
92 Перебор — for (const FEntry& Entry : Entries)
94   Если (Entry.SoundWave.IsValid())
96     Вызывает Result.Add(Entry.SoundWave)
99 Возвращает Result
```

<a id="sym-269101"></a>

## FCatSoundWaveContainerData::FEntry::FEntry

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainer.cpp, строка 102 · function

```
FCatSoundWaveContainerData::FEntry::FEntry(const Audio::FProxyDataInitParams & InInitParams,const FCatSoundWaveContainerEntry & Entry)
```

Границы Ctags · строки 102–121

```
104 Если (!Entry.SoundWave)
106   Завершает вызов без значения
109 Объявляет — TSharedPtr<Audio::IProxyData> ProxyData = Entry.SoundWave->CreateProxyData(InInitParams);
110 Если (ProxyData.IsValid() && ensure(ProxyData->CheckTypeCast<FSoundWaveProxy>()))
112   Записывает в SoundWave значение StaticCastSharedPtr<FSoundWaveProxy>(ProxyData)
115 Если (!ensure(SoundWave))
117   Вызывает UE_LOGFMT(LogCatSoundWaveContainer, Error, "Asset in CAT SoundWaveContainer is not a SoundWave proxy: {0}", Entry.SoundWave->GetFName())
```

<a id="sym-269102"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainerAsset.cpp, строка 15 · function

```
MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset(const TSharedPtr<Audio::IProxyData> & InData)
```

AST · строки 15–21

```
17 Если (InData.IsValid() && InData->CheckTypeCast<FCatSoundWaveContainerProxy>())
19   Записывает в Proxy значение StaticCastSharedPtr<FCatSoundWaveContainerProxy>(InData)
```

<a id="sym-269103"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::GetLatest

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/CatSoundWaveContainerAsset.cpp, строка 23 · function

```
TSharedPtr<const FCatSoundWaveContainerProxy> MetasoundCatExperimental::FSoundWaveContainerAsset::GetLatest() const
```

AST · строки 23–30

```
25 Если (Proxy.IsValid() && !Proxy->IsLatest())
27   Записывает в Proxy значение Proxy->GetLatest()
29 Возвращает Proxy
```

<a id="sym-269104"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCatWavePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-269105"></a>

## Metasound::CatWavePlayer::IsSupportedCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 70 · function

```
bool Metasound::CatWavePlayer::IsSupportedCatFormat(FName InFormat)
```

AST · строки 70–87

```
72 Объявляет — static const FName SupportedFormats[] = { TEXT("Cat:Mono1Dot0"), TEXT("Cat:Stereo2Dot0"), TEXT("Cat:Quad4Dot0Side"), TEXT("Cat:Surround5Dot1"), TEXT("Cat:Surround7Dot1"), };
79 Перебор — for (const FName& Name : SupportedFormats)
81   Если (Name == InFormat)
83     Возвращает true
86 Возвращает false
```

<a id="sym-269106"></a>

## Metasound::CatWavePlayer::NumChannelsToCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 90 · function

```
FName Metasound::CatWavePlayer::NumChannelsToCatFormat(int32 NumChannels)
```

AST · строки 90–99

```
94 Если (NumChannels <= 1)
94   Возвращает TEXT("Cat:Mono1Dot0")
95 Если (NumChannels <= 2)
95   Возвращает TEXT("Cat:Stereo2Dot0")
96 Если (NumChannels <= 4)
96   Возвращает TEXT("Cat:Quad4Dot0Side")
97 Если (NumChannels <= 6)
97   Возвращает TEXT("Cat:Surround5Dot1")
98 Возвращает TEXT("Cat:Surround7Dot1")
```

<a id="sym-269107"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperatorData::FCatWavePlayerOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 109 · prototype

```
Metasound::CatWavePlayer::FCatWavePlayerOperatorData::FCatWavePlayerOperatorData()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269108"></a>

## Metasound::CatWavePlayer::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 122 · function

```
FVertexInterface Metasound::CatWavePlayer::GetVertexInterface(const FCatWavePlayerOperatorData & Config)
```

AST · строки 122–181

```
124 Объявляет — FInputVertexInterface Inputs{ TInputDataVertex<FTrigger> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputPlay)), TInputDataVertex<FTrigger> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputStopAll)), TInputDataVertex<MetasoundCatExperimental::FSoundWaveContainerAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSoundWaveContainer)), TInputDataVertex<float> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputPitchShift), 0.0f), };
131 Если (Config.PlaybackMode == ECatWavePlayerPlaybackMode::Standard && Config.PlaybackType == ECatWavePlayerPlaybackType::Index)
133   Вызывает Inputs.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputIndex), 0))
136 Если (Config.PlaybackType == ECatWavePlayerPlaybackType::Sequence)
138   Вызывает Inputs.Add(TInputDataVertex<int32> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputSequenceStartIndex), 0))
139   Вызывает Inputs.Add(TInputDataVertex<int32> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputNumSequenceLoops), -1))
140   Вызывает Inputs.Add(TInputDataVertex<FTrigger> (METASOUND_GET_PARAM_NAME_AND_METADATA(InputResetSequence)))
143 Если (Config.PlaybackMode == ECatWavePlayerPlaybackMode::Random)
145   Вызывает Inputs.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSeed), -1))
146   Вызывает Inputs.Add(TInputDataVertex<int32>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAvoidRepeatLast), 0))
160 Объявляет — FOutputVertexInterface Outputs{ FOutputDataVertex( METASOUND_GET_PARAM_NAME(OutputAudio), GetMetasoundDataTypeName<FChannelAgnosticType>(), METASOUND_GET_PARAM_METADATA(OutputAudio), EVertexAccessType::Reference), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnVoicesStarted)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnVoicesFinished)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(OutputOnActiveVoiceCountChanged)), TOutputDataVertex<int32> (METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(OutputActiveVoiceCount)), };
172 Если (Config.PlaybackType == ECatWavePlayerPlaybackType::Sequence)
174   Вызывает Outputs.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSequenceFirstSound)))
175   Вызывает Outputs.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSequenceLastSound)))
176   Вызывает Outputs.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSequenceLooped)))
177   Вызывает Outputs.Add(TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnSequenceFinished)))
180 Возвращает FVertexInterface{ MoveTemp(Inputs), MoveTemp(Outputs) }
```

<a id="sym-269109"></a>

## Metasound::CatWavePlayer::FInternalVoice::Initialize

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 200 · function

```
void Metasound::CatWavePlayer::FInternalVoice::Initialize(float InSampleRate,int32 InNumFramesPerBlock)
```

AST · строки 200–217

```
205 Объявляет — FSoundWaveProxyPlayer::FSettings Settings(InSampleRate, 1);
206 Записывает в ProxyPlayer значение FSoundWaveProxyPlayer::Create(Settings)
207 Вызывает check(ProxyPlayer.IsValid())
209 Вызывает MultiChannelBuffers.Reset()
210 Вызывает MultiChannelView.Reset()
211 Вызывает MultiChannelView.SetNum(0)
212 Записывает в SourceNumChannels значение 0
213 Записывает в bIsPlaying значение false
214 Записывает в bIsFinished значение true
215 Записывает в PitchShiftSemitones значение 0.0f
216 Записывает в ActivationOrder значение 0
```

<a id="sym-269110"></a>

## Metasound::CatWavePlayer::FInternalVoice::StartPlaying

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 219 · function

```
void Metasound::CatWavePlayer::FInternalVoice::StartPlaying(const TSharedPtr<FSoundWaveProxy> & WaveProxy,float InPitchShiftSemitones,float InSampleRate,int32 InNumFramesPerBlock,uint32 InActivationOrder)
```

AST · строки 219–266

```
221 Вызывает check(ProxyPlayer.IsValid())
222 Если (!WaveProxy.IsValid())
224   Записывает в bIsPlaying значение false
225   Записывает в bIsFinished значение true
226   Завершает вызов без значения
229 Объявляет — const int32 WaveNumChannels = FMath::Max<int32>(1, WaveProxy->GetSoundWaveDataRef()->GetNumChannels());
230 Записывает в SourceNumChannels значение WaveNumChannels
235 Объявляет — FSoundWaveProxyPlayer::FSettings Settings(InSampleRate, FMath::Clamp(WaveNumChannels, 1, 8));
236 Вызывает ProxyPlayer->Reset(Settings)
237 Объявляет — const bool bWavOk = ProxyPlayer->SetSoundWave(WaveProxy->GetSoundWaveDataRef());
238 Если (!bWavOk)
240   Записывает в bIsPlaying значение false
241   Записывает в bIsFinished значение true
242   Завершает вызов без значения
248 Вызывает MultiChannelBuffers.SetNum(WaveNumChannels)
249 Вызывает MultiChannelView.SetNum(WaveNumChannels)
250 Цикл — for (int32 Ch = 0; Ch < WaveNumChannels; ++Ch)
252   Вызывает MultiChannelBuffers[Ch].SetNumZeroed(InNumFramesPerBlock)
253   Записывает в MultiChannelView[Ch] значение MakeArrayView(MultiChannelBuffers[Ch].GetData(), InNumFramesPerBlock)
256 Вызывает ProxyPlayer->SetLoop(false)
258 Объявляет — const float SafePitchSemitones = FMath::IsFinite(InPitchShiftSemitones) ? InPitchShiftSemitones : PitchShiftSemitones;
261 Записывает в PitchShiftSemitones значение SafePitchSemitones
262 Вызывает ProxyPlayer->SetSpeed(FMath::Pow(2.0f, PitchShiftSemitones / 12.0f))
263 Записывает в ActivationOrder значение InActivationOrder
264 Записывает в bIsPlaying значение true
265 Записывает в bIsFinished значение false
```

<a id="sym-269111"></a>

## Metasound::CatWavePlayer::FInternalVoice::StopPlaying

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 268 · function

```
void Metasound::CatWavePlayer::FInternalVoice::StopPlaying()
```

AST · строки 268–272

```
270 Записывает в bIsPlaying значение false
271 Записывает в bIsFinished значение true
```

<a id="sym-269112"></a>

## Metasound::CatWavePlayer::FInternalVoice::RenderAudio

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 274 · function

```
void Metasound::CatWavePlayer::FInternalVoice::RenderAudio(int32 InNumFramesPerBlock)
```

AST · строки 274–301

```
276 Вызывает check(bIsPlaying)
277 Вызывает check(ProxyPlayer.IsValid())
280 Если (!MultiChannelBuffers.IsEmpty() && MultiChannelBuffers[0].Num() != InNumFramesPerBlock)
282   Цикл — for (int32 Ch = 0; Ch < MultiChannelBuffers.Num(); ++Ch)
284     Вызывает MultiChannelBuffers[Ch].SetNumZeroed(InNumFramesPerBlock)
285     Записывает в MultiChannelView[Ch] значение MakeArrayView(MultiChannelBuffers[Ch].GetData(), InNumFramesPerBlock)
288 Иначе
290   Перебор — for (Audio::FAlignedFloatBuffer& Buf : MultiChannelBuffers)
292     Вызывает FMemory::Memzero(Buf.GetData(), Buf.Num() * sizeof(float))
296 Вызывает ProxyPlayer->RenderMultiChannelAudio(MultiChannelView)
297 Если (ProxyPlayer->IsFinished())
299   Записывает в bIsFinished значение true
```

<a id="sym-269113"></a>

## Metasound::CatWavePlayer::FInternalVoice::MixIntoOutput

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 307 · function

```
void Metasound::CatWavePlayer::FInternalVoice::MixIntoOutput(Metasound::FChannelAgnosticType & Dst,TMap<int32,Audio::ChannelAgnosticTranscoder::FTranscoder> & Transcoders,Audio::FChannelAgnosticType & TranscodeScratch,int32 InNumFramesPerBlock) const
```

AST · строки 307–347

```
309 Вызывает check(bIsPlaying)
311 Если (MultiChannelBuffers.IsEmpty())
313   Завершает вызов без значения
316 Объявляет — const int32 NumSrcChannels = MultiChannelBuffers.Num();
317 Объявляет — Audio::ChannelAgnosticTranscoder::FTranscoder* Transcoder = Transcoders.Find(NumSrcChannels);
318 Если (!Transcoder)
323   Завершает вызов без значения
326 Вызывает TranscodeScratch.Zero()
328 Объявляет — Audio::TStackArrayOfPointers<const float> Src;
329 Вызывает Src.SetNum(NumSrcChannels)
330 Цикл — for (int32 Ch = 0; Ch < NumSrcChannels; ++Ch)
332   Записывает в Src[Ch] значение MultiChannelBuffers[Ch].GetData()
335 Объявляет — TArrayView<float> ScratchView = TranscodeScratch.GetRawMultiMono();
336 Объявляет — Audio::TStackArrayOfPointers<float> DstPtrs = Audio::MakeMultiMonoPointersFromView(ScratchView, InNumFramesPerBlock, TranscodeScratch.NumChannels());
337 Вызывает (*Transcoder)(Src, DstPtrs, InNumFramesPerBlock)
339 Объявляет — const int32 NumDstChannels = Dst.NumChannels();
340 Вызывает check(NumDstChannels == TranscodeScratch.NumChannels())
341 Цикл — for (int32 Ch = 0; Ch < NumDstChannels; ++Ch)
343   Объявляет — TArrayView<const float> ScratchChannel = TranscodeScratch.GetChannel(Ch);
344   Объявляет — TArrayView<float> DstChannel = Dst.GetChannel(Ch);
345   Вызывает Audio::ArrayMixIn(ScratchChannel, DstChannel)
```

<a id="sym-269114"></a>

## Metasound::CatWavePlayer::ResolveOutputFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 355 · function

```
FName Metasound::CatWavePlayer::ResolveOutputFormat(const FCatWavePlayerOperatorData & Config,const TSharedPtr<const FCatSoundWaveContainerProxy> & ContainerProxy,FName InSourceFormatName,FBuildResults * OutResults)
```

AST · строки 355–421

```
361 Выбор ветви — switch (Config.Format)
363   Ветка ECatWavePlayerFormatChooser::Custom
365     Если (!IsSupportedCatFormat(Config.CustomFormat))
370       Если (OutResults)
372         Вызывает AddBuildError<FBuildErrorBase>( OutResults->Errors, CatWavePlayerFormatNotSupportedErrorType, FText::Format( METASOUND_LOCTEXT("CatWavePlayer_FormatNotSupportedError", "Audio Wave Player: Custom format '{0}' is not in the supported set (Mono / Stereo / Quad / 5.1 / 7.1). Falling back to Stereo."), FText::FromName(Config.CustomFormat)))
380       Возвращает TEXT("Cat:Stereo2Dot0")
382     Возвращает Config.CustomFormat
385   Ветка ECatWavePlayerFormatChooser::Auto
389     Объявляет — int32 LargestChannelCount = 1;
390     Если (ContainerProxy.IsValid())
392       Объявляет — const FCatSoundWaveContainerData& Data = ContainerProxy->GetData();
393       Перебор — for (const FCatSoundWaveContainerData::FEntry& Entry : Data.Entries)
395         Если (Entry.SoundWave.IsValid())
397           Записывает в LargestChannelCount значение FMath::Max<int32>(LargestChannelCount, Entry.SoundWave->GetSoundWaveDataRef()->GetNumChannels())
401     Возвращает NumChannelsToCatFormat(LargestChannelCount)
404   Ветка ECatWavePlayerFormatChooser::SourceAuto
408     Если (InSourceFormatName != NAME_None)
410       Возвращает InSourceFormatName
412     Вызывает UE_LOGF(LogMetaSound, Error, "No source format set in MetaSound Environment for CAT Waveplayer node")
415   Ветка default
418     Возвращает FName("Cat:Mono1Dot0")
```

<a id="sym-269115"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::FOperatorInputs::FOperatorInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 431 · function

```
Metasound::CatWavePlayer::FCatWavePlayerOperator::FOperatorInputs::FOperatorInputs(FTriggerReadRef InPlay,FTriggerReadRef InStopAll,MetasoundCatExperimental::FSoundWaveContainerAssetReadRef InContainer,FFloatReadRef InPitchShift)
```

AST · строки 431–441

```
436 Инициализирует — : Play(MoveTemp(InPlay)) , StopAll(MoveTemp(InStopAll)) , Container(MoveTemp(InContainer)) , PitchShift(MoveTemp(InPitchShift))
440 Пустое тело функции.
```

<a id="sym-269116"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::FCatWavePlayerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 461 · function

```
Metasound::CatWavePlayer::FCatWavePlayerOperator::FCatWavePlayerOperator(const FBuildOperatorParams & InParams,FOperatorInputs && InInputs,const FCatWavePlayerOperatorData & InConfig,FName InResolvedOutputFormat,FName InSourceFormatName)
```

AST · строки 461–491

```
467 Инициализирует — : Inputs(MoveTemp(InInputs)) , Config(InConfig) , ResolvedOutputFormat(InResolvedOutputFormat) , SourceFormatName(InSourceFormatName) , Settings(InParams.OperatorSettings) , OutputAudio(FChannelAgnosticTypeWriteRef::CreateNew(InParams.OperatorSettings, InResolvedOutputFormat)) , OnVoicesStarted (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnVoicesFinished (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnActiveVoiceCountChanged(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , ActiveVoiceCount (FInt32WriteRef::CreateNew(0)) , OnSequenceFirstSound (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnSequenceLastSound (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnSequenceLooped (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnSequenceFinished (FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , TranscodeScratch(Audio::GetChannelRegistry().FindConcreteChannelChecked(InResolvedOutputFormat), InParams.OperatorSettings.GetNumFramesPerBlock())
483 Вызывает Voices.SetNum(FMath::Max(1, Config.MaxVoices))
484 Перебор — for (FInternalVoice& Voice : Voices)
486   Вызывает Voice.Initialize(static_cast<float>(Settings.GetSampleRate()), Settings.GetNumFramesPerBlock())
490 Вызывает RebuildTranscodersFromContainer()
```

<a id="sym-269117"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::~FCatWavePlayerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 493 · prototype

```
Metasound::CatWavePlayer::FCatWavePlayerOperator::~FCatWavePlayerOperator()
```

Явное объявление · строки 493–493

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269118"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 495 · function

```
const FNodeClassMetadata & Metasound::CatWavePlayer::FCatWavePlayerOperator::GetNodeInfo()
```

Границы Ctags · строки 495–522

```
497 Объявляет — auto Create = []() -> FNodeClassMetadata { FCatWavePlayerOperatorData DefaultConfig; FNodeClassMetadata Metadata { FNodeClassName{ TEXT("Experimental"), TEXT("Wave Player"), TEXT("Audio") }, 1, 0, METASOUND_LOCTEXT("CatWavePlayerDisplayName", "Wave Player (Audio)"), METASOUND_LOCTEXT("CatWavePlayerDescription", "Polyphonic multichannel-aware wave player sourced from a Sound Wave Container."), PluginAuthor, PluginNodeMissingPrompt, GetVertexInterface(DefaultConfig), { NodeCategories::Generators }, { METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword", "Wave Player"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Audio", "audio"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Multichannel", "multichannel"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Polyphonic", "Polyphonic"), }, FNodeDisplayStyle{} }; return Metadata; };
520 Объявляет — static const FNodeClassMetadata Metadata = Create();
521 Возвращает Metadata
```

<a id="sym-269119"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::GetNodeInfo::__anon322a72b00102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 498 · function

```
FNodeClassMetadata Metasound::CatWavePlayer::FCatWavePlayerOperator::GetNodeInfo::__anon322a72b00102()
```

Лямбда AST · строки 498–519

```
497 Захват лямбды — []
499 Объявляет — FCatWavePlayerOperatorData DefaultConfig;
500 Объявляет — FNodeClassMetadata Metadata { FNodeClassName{ TEXT("Experimental"), TEXT("Wave Player"), TEXT("Audio") }, 1, 0, METASOUND_LOCTEXT("CatWavePlayerDisplayName", "Wave Player (Audio)"), METASOUND_LOCTEXT("CatWavePlayerDescription", "Polyphonic multichannel-aware wave player sourced from a Sound Wave Container."), PluginAuthor, PluginNodeMissingPrompt, GetVertexInterface(DefaultConfig), { NodeCategories::Generators }, { METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword", "Wave Player"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Audio", "audio"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Multichannel", "multichannel"), METASOUND_LOCTEXT("Metasound_CatWavePlayerKeyword_Polyphonic", "Polyphonic"), }, FNodeDisplayStyle{} };
518 Возвращает Metadata
```

<a id="sym-269120"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 524 · function

```
TUniquePtr<IOperator> Metasound::CatWavePlayer::FCatWavePlayerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 524–570

```
528 Объявляет — FCatWavePlayerOperatorData Config;
529 Если (const FCatWavePlayerOperatorData* Found = CastOperatorData<const FCatWavePlayerOperatorData>(InParams.Node.GetOperatorData().Get()))
531   Записывает в Config значение *Found
534 Объявляет — FOperatorInputs Inputs( InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputPlay), InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputStopAll), InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<MetasoundCatExperimental::FSoundWaveContainerAsset>(METASOUND_GET_PARAM_NAME(InputSoundWaveContainer), InParams.OperatorSettings), InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPitchShift), InParams.OperatorSettings));
540 Если (Config.PlaybackMode == ECatWavePlayerPlaybackMode::Standard && Config.PlaybackType == ECatWavePlayerPlaybackType::Index)
542   Записывает в Inputs.Index значение InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputIndex), InParams.OperatorSettings)
545 Если (Config.PlaybackType == ECatWavePlayerPlaybackType::Sequence)
547   Записывает в Inputs.SequenceStartIndex значение InParams.InputData.GetOrCreateDefaultDataReadReference<int32> (METASOUND_GET_PARAM_NAME(InputSequenceStartIndex), InParams.OperatorSettings)
548   Записывает в Inputs.NumSequenceLoops значение InParams.InputData.GetOrCreateDefaultDataReadReference<int32> (METASOUND_GET_PARAM_NAME(InputNumSequenceLoops), InParams.OperatorSettings)
549   Записывает в Inputs.ResetSequence значение InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger> (METASOUND_GET_PARAM_NAME(InputResetSequence), InParams.OperatorSettings)
552 Если (Config.PlaybackMode == ECatWavePlayerPlaybackMode::Random)
554   Записывает в Inputs.Seed значение InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSeed), InParams.OperatorSettings)
555   Записывает в Inputs.AvoidRepeatLast значение InParams.InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputAvoidRepeatLast), InParams.OperatorSettings)
559 Объявляет — using namespace Metasound::Frontend;
560 Объявляет — const FName CapturedSourceFormatName = InParams.Environment.Contains<FName>(SourceInterface::Environment::SourceFormatName) ? InParams.Environment.GetValue<FName>(SourceInterface::Environment::SourceFormatName) : NAME_None;
566 Объявляет — TSharedPtr<const FCatSoundWaveContainerProxy> ContainerProxy = Inputs.Container->IsValid() ? Inputs.Container->GetLatest() : nullptr;
567 Объявляет — const FName ResolvedFormat = ResolveOutputFormat(Config, ContainerProxy, CapturedSourceFormatName, &OutResults);
569 Возвращает MakeUnique<FCatWavePlayerOperator>(InParams, MoveTemp(Inputs), Config, ResolvedFormat, CapturedSourceFormatName)
```

<a id="sym-269121"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 572 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 572–603

```
574 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPlay), Inputs.Play)
575 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStopAll), Inputs.StopAll)
576 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSoundWaveContainer), Inputs.Container)
577 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPitchShift), Inputs.PitchShift)
579 Если (Inputs.Index.IsSet())
581   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIndex), *Inputs.Index)
584 Если (Inputs.SequenceStartIndex.IsSet())
586   Вызывает check(Inputs.NumSequenceLoops.IsSet())
587   Вызывает check(Inputs.ResetSequence.IsSet())
588   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSequenceStartIndex), *Inputs.SequenceStartIndex)
589   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputNumSequenceLoops), *Inputs.NumSequenceLoops)
590   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetSequence), *Inputs.ResetSequence)
593 Если (Inputs.Seed.IsSet())
595   Вызывает check(Inputs.AvoidRepeatLast.IsSet())
596   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSeed), *Inputs.Seed)
597   Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAvoidRepeatLast), *Inputs.AvoidRepeatLast)
602 Вызывает UpdateCatFormat()
```

<a id="sym-269122"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 605 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 605–620

```
607 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputAudio), OutputAudio)
608 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnVoicesStarted), OnVoicesStarted)
609 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnVoicesFinished), OnVoicesFinished)
610 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnActiveVoiceCountChanged), OnActiveVoiceCountChanged)
611 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputActiveVoiceCount), ActiveVoiceCount)
613 Если (Config.PlaybackType == ECatWavePlayerPlaybackType::Sequence)
615   Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnSequenceFirstSound), OnSequenceFirstSound)
616   Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnSequenceLastSound), OnSequenceLastSound)
617   Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnSequenceLooped), OnSequenceLooped)
618   Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnSequenceFinished), OnSequenceFinished)
```

<a id="sym-269123"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 622 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::Reset(const IOperator::FResetParams & InResetParams)
```

AST · строки 622–650

```
624 Записывает в Settings значение InResetParams.OperatorSettings
625 Вызывает OutputAudio->Zero()
626 Вызывает OnVoicesStarted->Reset()
627 Вызывает OnVoicesFinished->Reset()
628 Вызывает OnActiveVoiceCountChanged->Reset()
629 Вызывает OnSequenceFirstSound->Reset()
630 Вызывает OnSequenceLastSound->Reset()
631 Вызывает OnSequenceLooped->Reset()
632 Вызывает OnSequenceFinished->Reset()
633 Записывает в *ActiveVoiceCount значение 0
635 Перебор — for (FInternalVoice& Voice : Voices)
637   Вызывает Voice.StopPlaying()
639 Записывает в PrevActiveVoiceCount значение 0
640 Записывает в NextActivationOrder значение 0
641 Записывает в SequencePosition значение 0
642 Записывает в SequenceLoopsRemaining значение -1
643 Записывает в LastHandledResetFrame значение -1
644 Записывает в bRandomSeeded значение false
645 Вызывает CachedContainerProxy.Reset()
646 Записывает в RecentRandomRingHead значение 0
647 Записывает в RecentRandomRingCount значение 0
649 Вызывает RebuildTranscodersFromContainer()
```

<a id="sym-269124"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 652 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::Execute()
```

AST · строки 652–741

```
654 Вызывает OnVoicesStarted->AdvanceBlock()
655 Вызывает OnVoicesFinished->AdvanceBlock()
656 Вызывает OnActiveVoiceCountChanged->AdvanceBlock()
657 Вызывает OnSequenceFirstSound->AdvanceBlock()
658 Вызывает OnSequenceLastSound->AdvanceBlock()
659 Вызывает OnSequenceLooped->AdvanceBlock()
660 Вызывает OnSequenceFinished->AdvanceBlock()
661 Записывает в LastHandledResetFrame значение -1
663 Объявляет — const int32 NumFrames = Settings.GetNumFramesPerBlock();
666 Объявляет — TSharedPtr<const FCatSoundWaveContainerProxy> NewProxy = Inputs.Container->IsValid() ? Inputs.Container->GetLatest() : nullptr;
667 Если (NewProxy != CachedContainerProxy)
669   Записывает в CachedContainerProxy значение NewProxy
671   Записывает в SequencePosition значение 0
672   Записывает в SequenceLoopsRemaining значение -1
673   Вызывает RebuildTranscodersFromContainer()
677 Вызывает OutputAudio->Zero()
682 Если (Inputs.StopAll->IsTriggeredInBlock())
684   Перебор — for (FInternalVoice& Voice : Voices)
686     Вызывает Voice.StopPlaying()
691 Если (Inputs.ResetSequence.IsSet() && (*Inputs.ResetSequence)->IsTriggeredInBlock())
693   Записывает в SequencePosition значение 0
694   Записывает в SequenceLoopsRemaining значение -1
695   Записывает в LastHandledResetFrame значение 0
699 Объявляет — const int32 NumPlayTriggers = Inputs.Play->NumTriggeredInBlock();
700 Объявляет — const int32 PrevActiveBeforePlay = CountActiveVoices();
701 Цикл — for (int32 TriggerIdx = 0; TriggerIdx < NumPlayTriggers; ++TriggerIdx)
703   Вызывает DispatchPlayTrigger()
706 Если (NumPlayTriggers > 0 && PrevActiveBeforePlay == 0)
708   Вызывает OnVoicesStarted->TriggerFrame(0)
712 Перебор — for (FInternalVoice& Voice : Voices)
714   Если (Voice.bIsPlaying)
716     Вызывает Voice.RenderAudio(NumFrames)
717     Вызывает Voice.MixIntoOutput(*OutputAudio, Transcoders, TranscodeScratch, NumFrames)
722 Перебор — for (FInternalVoice& Voice : Voices)
724   Если (Voice.bIsPlaying && Voice.bIsFinished)
726     Записывает в Voice.bIsPlaying значение false
730 Объявляет — const int32 NowActive = CountActiveVoices();
731 Если (NowActive != PrevActiveVoiceCount)
733   Вызывает OnActiveVoiceCountChanged->TriggerFrame(0)
735 Если (NowActive == 0 && PrevActiveVoiceCount > 0)
737   Вызывает OnVoicesFinished->TriggerFrame(0)
739 Записывает в PrevActiveVoiceCount значение NowActive
740 Записывает в *ActiveVoiceCount значение NowActive
```

<a id="sym-269125"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::CountActiveVoices

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 744 · function

```
int32 Metasound::CatWavePlayer::FCatWavePlayerOperator::CountActiveVoices() const
```

AST · строки 744–755

```
746 Объявляет — int32 Count = 0;
747 Перебор — for (const FInternalVoice& Voice : Voices)
749   Если (Voice.bIsPlaying)
751     Операция — ++Count
754 Возвращает Count
```

<a id="sym-269126"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::FindInactiveVoiceOrStealOldest

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 757 · function

```
FInternalVoice * Metasound::CatWavePlayer::FCatWavePlayerOperator::FindInactiveVoiceOrStealOldest()
```

AST · строки 757–772

```
759 Объявляет — FInternalVoice* Oldest = nullptr;
760 Перебор — for (FInternalVoice& Voice : Voices)
762   Если (!Voice.bIsPlaying)
764     Возвращает &Voice
766   Если (!Oldest || Voice.ActivationOrder < Oldest->ActivationOrder)
768     Записывает в Oldest значение &Voice
771 Возвращает Oldest
```

<a id="sym-269127"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::DispatchPlayTrigger

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 774 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::DispatchPlayTrigger()
```

AST · строки 774–876

```
776 Если (!CachedContainerProxy.IsValid())
778   Завершает вызов без значения
780 Объявляет — const FCatSoundWaveContainerData& Data = CachedContainerProxy->GetData();
781 Если (Data.Entries.IsEmpty())
783   Завершает вызов без значения
786 Объявляет — int32 ChosenIndex = INDEX_NONE;
787 Объявляет — const bool bSequenceMode = Config.PlaybackType == ECatWavePlayerPlaybackType::Sequence;
788 Объявляет — const bool bRandomMode = Config.PlaybackMode == ECatWavePlayerPlaybackMode::Random;
790 Если (bSequenceMode)
792   Объявляет — const int32 NumEntries = Data.Entries.Num();
793   Объявляет — const int32 StartOffset = Inputs.SequenceStartIndex.IsSet() ? **Inputs.SequenceStartIndex : 0;
794   Объявляет — const int32 NumLoops = Inputs.NumSequenceLoops.IsSet() ? **Inputs.NumSequenceLoops : -1;
798   Если (NumLoops == 0)
800     Завершает вызов без значения
802   Если (SequenceLoopsRemaining < 0 && NumLoops >= 0)
804     Записывает в SequenceLoopsRemaining значение NumLoops
807   Если (SequencePosition == 0)
809     Вызывает OnSequenceFirstSound->TriggerFrame(0)
812   Объявляет — int32 WrappedIdx = (StartOffset + SequencePosition) % NumEntries;
813   Если (WrappedIdx < 0)
813     Обновляет WrappedIdx операцией += с NumEntries
814   Записывает в ChosenIndex значение WrappedIdx
816   Операция — ++SequencePosition
817   Если (SequencePosition >= NumEntries)
819     Записывает в SequencePosition значение 0
820     Если (NumLoops > 0)
822       Операция — --SequenceLoopsRemaining
823       Если (SequenceLoopsRemaining <= 0)
825         Вызывает OnSequenceLastSound->TriggerFrame(0)
826         Вызывает OnSequenceFinished->TriggerFrame(0)
828       Иначе
830         Вызывает OnSequenceLooped->TriggerFrame(0)
833     Иначе
833       Если (NumLoops < 0)
835         Вызывает OnSequenceLooped->TriggerFrame(0)
839 Иначе
839   Если (bRandomMode)
841     Записывает в ChosenIndex значение PickRandomIndex(Data)
843   Иначе
845     Объявляет — const int32 IndexRequested = Inputs.Index.IsSet() ? **Inputs.Index : 0;
846     Объявляет — const int32 Clamped = FMath::Clamp(IndexRequested, 0, Data.Entries.Num() - 1);
847     Записывает в ChosenIndex значение Clamped
850 Если (ChosenIndex == INDEX_NONE || !Data.Entries.IsValidIndex(ChosenIndex))
852   Завершает вызов без значения
854 Объявляет — const FCatSoundWaveContainerData::FEntry& Entry = Data.Entries[ChosenIndex];
855 Если (!Entry.SoundWave.IsValid() || Entry.Weight <= 0.0f)
857   Завершает вызов без значения
862 Объявляет — const float NodePitchRaw = *Inputs.PitchShift;
863 Объявляет — const float TotalPitch = FMath::IsFinite(NodePitchRaw) ? NodePitchRaw : 0.0f;
865 Объявляет — FInternalVoice* Voice = FindInactiveVoiceOrStealOldest();
866 Если (!Voice)
868   Завершает вызов без значения
870 Вызывает Voice->StartPlaying( Entry.SoundWave, TotalPitch, static_cast<float>(Settings.GetSampleRate()), Settings.GetNumFramesPerBlock(), ++NextActivationOrder)
```

<a id="sym-269128"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::PickRandomIndex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 878 · function

```
int32 Metasound::CatWavePlayer::FCatWavePlayerOperator::PickRandomIndex(const FCatSoundWaveContainerData & Data)
```

AST · строки 878–939

```
880 Если (!bRandomSeeded)
882   Объявляет — const int32 Seed = Inputs.Seed.IsSet() ? **Inputs.Seed : -1;
883   Вызывает RandomStream.Initialize(Seed < 0 ? FMath::Rand() : Seed)
884   Записывает в bRandomSeeded значение true
887 Объявляет — const int32 AvoidCount = Inputs.AvoidRepeatLast.IsSet() ? **Inputs.AvoidRepeatLast : 0;
888 Объявляет — const int32 NumEntries = Data.Entries.Num();
890 Вызывает ScratchCandidates.Reset()
891 Вызывает ScratchWeights.Reset()
896 Вызывает ScratchCandidates.Reserve(NumEntries)
897 Вызывает ScratchWeights.Reserve(NumEntries)
899 Объявляет — float TotalWeight = 0.0f;
900 Цикл — for (int32 i = 0; i < NumEntries; ++i)
902   Если (Data.Entries[i].Weight <= 0.0f || !Data.Entries[i].SoundWave.IsValid())
904     Переходит к следующей итерации — continue;
906   Если (IsInRecentWindow(i))
908     Переходит к следующей итерации — continue;
910   Вызывает ScratchCandidates.Add(i)
911   Вызывает ScratchWeights.Add(Data.Entries[i].Weight)
912   Обновляет TotalWeight операцией += с Data.Entries[i].Weight
914 Если (ScratchCandidates.IsEmpty())
916   Возвращает INDEX_NONE
919 Объявляет — const float Draw = RandomStream.FRandRange(0.0f, TotalWeight);
920 Объявляет — float Accum = 0.0f;
921 Объявляет — int32 PickedCandidate = ScratchCandidates.Num() - 1;
922 Цикл — for (int32 i = 0; i < ScratchCandidates.Num(); ++i)
924   Обновляет Accum операцией += с ScratchWeights[i]
925   Если (Draw <= Accum)
927     Записывает в PickedCandidate значение i
928     Выходит из ближайшего цикла или switch — break;
931 Объявляет — const int32 PickedIndex = ScratchCandidates[PickedCandidate];
935 Объявляет — const int32 MaxWindow = FMath::Clamp(AvoidCount, 0, FMath::Max(0, NumEntries - 1));
936 Вызывает PushRecentIndex(PickedIndex, MaxWindow)
938 Возвращает PickedIndex
```

<a id="sym-269129"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::IsInRecentWindow

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 944 · function

```
bool Metasound::CatWavePlayer::FCatWavePlayerOperator::IsInRecentWindow(int32 Index) const
```

AST · строки 944–960

```
946 Цикл — for (int32 i = 0; i < RecentRandomRingCount; ++i)
948   Объявляет — const int32 Capacity = RecentRandomIndices.Num();
949   Если (Capacity <= 0)
951     Выходит из ближайшего цикла или switch — break;
953   Объявляет — const int32 Slot = ((RecentRandomRingHead - 1 - i) % Capacity + Capacity) % Capacity;
954   Если (RecentRandomIndices[Slot] == Index)
956     Возвращает true
959 Возвращает false
```

<a id="sym-269130"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::PushRecentIndex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 962 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::PushRecentIndex(int32 Index,int32 MaxWindow)
```

AST · строки 962–989

```
964 Если (MaxWindow <= 0)
966   Записывает в RecentRandomRingCount значение 0
967   Записывает в RecentRandomRingHead значение 0
968   Завершает вызов без значения
970 Объявляет — const int32 Capacity = RecentRandomIndices.Num();
971 Если (Capacity < MaxWindow)
975   Вызывает RecentRandomIndices.SetNum(MaxWindow)
976   Записывает в RecentRandomRingHead значение FMath::Min(RecentRandomRingHead, MaxWindow)
977   Записывает в RecentRandomRingCount значение FMath::Min(RecentRandomRingCount, MaxWindow)
979 Иначе
979   Если (Capacity > MaxWindow)
983     Записывает в RecentRandomRingCount значение FMath::Min(RecentRandomRingCount, MaxWindow)
985 Объявляет — const int32 UsableCapacity = FMath::Max(1, MaxWindow);
986 Записывает в RecentRandomIndices[RecentRandomRingHead % UsableCapacity] значение Index
987 Записывает в RecentRandomRingHead значение (RecentRandomRingHead + 1) % UsableCapacity
988 Записывает в RecentRandomRingCount значение FMath::Min(RecentRandomRingCount + 1, UsableCapacity)
```

<a id="sym-269131"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::UpdateCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 993 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::UpdateCatFormat()
```

AST · строки 993–1005

```
995 Объявляет — const TSharedPtr<const FCatSoundWaveContainerProxy> ContainerProxy = Inputs.Container->IsValid() ? Inputs.Container->GetLatest() : nullptr;
997 Объявляет — const FName NewFormat = ResolveOutputFormat(Config, ContainerProxy, SourceFormatName, /*OutResults*/ nullptr);
998 Если (NewFormat != ResolvedOutputFormat)
1000   Записывает в ResolvedOutputFormat значение NewFormat
1001   Записывает в OutputAudio значение FChannelAgnosticTypeWriteRef::CreateNew(Settings, ResolvedOutputFormat)
1002   Записывает в TranscodeScratch значение Audio::FChannelAgnosticType(Audio::GetChannelRegistry().FindConcreteChannelChecked(ResolvedOutputFormat), Settings.GetNumFramesPerBlock())
1003   Вызывает RebuildTranscodersFromContainer()
```

<a id="sym-269132"></a>

## Metasound::CatWavePlayer::FCatWavePlayerOperator::RebuildTranscodersFromContainer

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 1007 · function

```
void Metasound::CatWavePlayer::FCatWavePlayerOperator::RebuildTranscodersFromContainer()
```

AST · строки 1007–1060

```
1009 Вызывает Transcoders.Reset()
1010 Если (!CachedContainerProxy.IsValid())
1012   Завершает вызов без значения
1014 Объявляет — const FCatSoundWaveContainerData& Data = CachedContainerProxy->GetData();
1016 Объявляет — const int32 NumEntries = Data.Entries.Num();
1017 Объявляет — const int32 RingCap = FMath::Max(0, NumEntries - 1);
1018 Если (RecentRandomIndices.Num() < RingCap)
1020   Вызывает RecentRandomIndices.SetNumUninitialized(RingCap)
1022 Записывает в RecentRandomRingHead значение FMath::Min(RecentRandomRingHead, FMath::Max(1, RingCap))
1023 Записывает в RecentRandomRingCount значение FMath::Min(RecentRandomRingCount, RingCap)
1024 Если (ScratchCandidates.Max() < NumEntries)
1026   Вызывает ScratchCandidates.Reserve(NumEntries)
1028 Если (ScratchWeights.Max() < NumEntries)
1030   Вызывает ScratchWeights.Reserve(NumEntries)
1033 Перебор — for (const FCatSoundWaveContainerData::FEntry& Entry : Data.Entries)
1035   Если (!Entry.SoundWave.IsValid())
1037     Переходит к следующей итерации — continue;
1039   Объявляет — const int32 NumSrcChannels = FMath::Max<int32>(1, Entry.SoundWave->GetSoundWaveDataRef()->GetNumChannels());
1040   Если (Transcoders.Contains(NumSrcChannels))
1042     Переходит к следующей итерации — continue;
1048   Объявляет — const FName SrcFormat = NumChannelsToCatFormat(NumSrcChannels);
1049   Объявляет — Metasound::FChannelAgnosticType ProbeSrc(Settings, SrcFormat);
1050   Объявляет — Audio::ChannelAgnosticTranscoder::FTranscoder Transcoder = Audio::FTranscoderResolver::Resolve( ProbeSrc.GetType(), { .ToType = OutputAudio->GetType(), .TranscodeMethod = Audio::EChannelTranscodeMethod::MixUpOrDown, .MixMethod = Audio::EChannelMapMonoUpmixMethod::FullVolume });
1058   Вызывает Transcoders.Emplace(NumSrcChannels, MoveTemp(Transcoder))
```

<a id="sym-269133"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 1112 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatWavePlayerNode,FMetasoundCatWavePlayerNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-269134"></a>

## FMetasoundCatWavePlayerNodeConfiguration::FMetasoundCatWavePlayerNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 1115 · prototype

```
FMetasoundCatWavePlayerNodeConfiguration::FMetasoundCatWavePlayerNodeConfiguration()
```

Явное объявление · строки 1115–1115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269135"></a>

## FMetasoundCatWavePlayerNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 1117 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetasoundCatWavePlayerNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 1117–1135

```
1119 Объявляет — using namespace Metasound::CatWavePlayer;
1120 Объявляет — FCatWavePlayerOperatorData Data;
1121 Записывает в Data.MaxVoices значение FMath::Max(1, MaxVoices)
1122 Записывает в Data.Format значение Format
1123 Записывает в Data.CustomFormat значение CustomFormat
1124 Записывает в Data.PlaybackType значение PlaybackType
1125 Записывает в Data.PlaybackMode значение PlaybackMode
1132 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make( FMetasoundFrontendClassInterface::GenerateClassInterface( Metasound::CatWavePlayer::GetVertexInterface(Data)))
```

<a id="sym-269136"></a>

## FMetasoundCatWavePlayerNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundCatWavePlayerNode.cpp, строка 1137 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetasoundCatWavePlayerNodeConfiguration::GetOperatorData() const
```

AST · строки 1137–1147

```
1139 Объявляет — using namespace Metasound::CatWavePlayer;
1140 Объявляет — TSharedRef<FCatWavePlayerOperatorData> Data = MakeShared<FCatWavePlayerOperatorData>();
1141 Записывает в Data->MaxVoices значение FMath::Max(1, MaxVoices)
1142 Записывает в Data->Format значение Format
1143 Записывает в Data->CustomFormat значение CustomFormat
1144 Записывает в Data->PlaybackType значение PlaybackType
1145 Записывает в Data->PlaybackMode значение PlaybackMode
1146 Возвращает Data
```

<a id="sym-269137"></a>

## FMetasoundExperimentalEngineRuntimeModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundExperimentalEngineRuntimeModule.cpp, строка 8 · function

```
void FMetasoundExperimentalEngineRuntimeModule::StartupModule()
```

AST с фрагментами · строки 8–12

```
10 Вызывает FModuleManager::Get().LoadModule("AudioExperimentalRuntime")
11 Операция — METASOUND_REGISTER_ITEMS_IN_MODULE
```

<a id="sym-269138"></a>

## FMetasoundExperimentalEngineRuntimeModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundExperimentalEngineRuntimeModule.cpp, строка 14 · function

```
void FMetasoundExperimentalEngineRuntimeModule::ShutdownModule()
```

Текст тела в диапазоне Ctags · строки 14–17

```
16 Строка реализации — METASOUND_UNREGISTER_ITEMS_IN_MODULE
```

<a id="sym-269139"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundExperimentalEngineRuntimeModule.cpp, строка 20 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(FMetasoundExperimentalEngineRuntimeModule,MetasoundExperimentalEngineRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-269140"></a>

## FMetasoundExperimentalEngineRuntimeModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundExperimentalEngineRuntimeModule.h, строка 12 · prototype

```
void FMetasoundExperimentalEngineRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269137)

Комментарий исходника

```
~ Begin IModuleInterface API
```

<a id="sym-269141"></a>

## FMetasoundExperimentalEngineRuntimeModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundExperimentalEngineRuntimeModule.h, строка 13 · prototype

```
void FMetasoundExperimentalEngineRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269138)

<a id="sym-269142"></a>

## Metasound::FadeNodePrivate::FCurveUtilities::GetValue

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 52 · function

```
void Metasound::FadeNodePrivate::FCurveUtilities::GetValue(float * OutBuffer,const int32 InNumSamples,const float InStartPercent,const float InEndPercent,const ECurveFunction InCurveFunction,const float InExponent=1.f)
```

AST · строки 52–180

```
54 Объявляет — TArrayView<float> OutSamples(OutBuffer, InNumSamples);
56 Если (InNumSamples == 0)
58   Завершает вызов без значения
61 Объявляет — const float PerSamplePercentFraction = (InEndPercent - InStartPercent) / static_cast<float>(InNumSamples);
63 Объявляет — float CurrentPercentage = InStartPercent;
65 Выбор ветви — switch (InCurveFunction)
68   Ветка ECurveFunction::Linear
70     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
72       Записывает в OutSamples[i] значение CurrentPercentage
75     Выходит из ближайшего цикла или switch — break;
78   Ветка ECurveFunction::EqualPower
80     Объявляет — const float HalfPi = 0.5 * PI;
82     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
84       Записывает в OutSamples[i] значение FMath::Cos(CurrentPercentage * HalfPi - HalfPi)
87     Выходит из ближайшего цикла или switch — break;
90   Ветка ECurveFunction::EqualPowerInverted
92     Объявляет — const float HalfPi = 0.5 * PI;
94     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
96       Записывает в OutSamples[i] значение FMath::Cos(CurrentPercentage * HalfPi + PI) + 1.f
99     Выходит из ближайшего цикла или switch — break;
102   Ветка ECurveFunction::SCurve
104     Объявляет — float X = 0.f;
105     Объявляет — float XPow = 0.f;
107     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
109       Записывает в X значение (6.f * CurrentPercentage) - 3.f
111       Записывает в XPow значение FMath::Pow(3.f, 2.f * X)
113       Записывает в OutSamples[i] значение 1.f - (1.f / (1.f + XPow))
116     Выходит из ближайшего цикла или switch — break;
119   Ветка ECurveFunction::SCurveInverted
121     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
123       Записывает в OutSamples[i] значение 4.f * FMath::Pow((CurrentPercentage - 0.5f), 3.f) + 0.5f
126     Выходит из ближайшего цикла или switch — break;
129   Ветка ECurveFunction::Logarithmic
131     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
133       Записывает в OutSamples[i] значение FMath::LogX(10.f, (0.9f * CurrentPercentage + 0.1f)) + 1.f
136     Выходит из ближайшего цикла или switch — break;
139   Ветка ECurveFunction::LogarithmicInverted
141     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
143       Записывает в OutSamples[i] значение FMath::LogX(0.1f, (-0.9f * CurrentPercentage + 1.f))
146     Выходит из ближайшего цикла или switch — break;
149   Ветка ECurveFunction::Exponential
151     Объявляет — const float Exponent = FMath::Max(SMALL_NUMBER, InExponent);
153     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
155       Записывает в OutSamples[i] значение FMath::Pow(CurrentPercentage, Exponent)
158     Выходит из ближайшего цикла или switch — break;
161   Ветка ECurveFunction::ExponentialInverted
163     Объявляет — const float Exponent = FMath::Max(SMALL_NUMBER, InExponent);
165     Объявляет — float Base = 1.f;
167     Цикл — for (int32 i = 0; i < InNumSamples; ++i, CurrentPercentage += PerSamplePercentFraction)
169       Записывает в Base значение 1 - CurrentPercentage
171       Записывает в OutSamples[i] значение -FMath::Pow(Base, Exponent) + 1.f
174     Выходит из ближайшего цикла или switch — break;
179 Вызывает Audio::ArrayClampInPlace(OutSamples, 0.f, 1.f)
```

<a id="sym-269143"></a>

## Metasound::FadeNodePrivate::FFade::Init

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 208 · function

```
void Metasound::FadeNodePrivate::FFade::Init(const FFadeData & InData)
```

AST · строки 208–217

```
210 Записывает в Data значение InData
212 Записывает в StartIndex значение INDEX_NONE
213 Записывает в CurrentIndex значение INDEX_NONE
215 Записывает в bActive значение false
216 Записывает в bPlayed значение false
```

<a id="sym-269144"></a>

## Metasound::FadeNodePrivate::FFade::Start

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 220 · function

```
void Metasound::FadeNodePrivate::FFade::Start(const int32 InStartIndex=0)
```

AST · строки 220–226

```
222 Записывает в bActive значение true
223 Записывает в bPlayed значение true
224 Записывает в StartIndex значение InStartIndex
225 Записывает в CurrentIndex значение InStartIndex
```

<a id="sym-269145"></a>

## Metasound::FadeNodePrivate::FFade::SetFadeData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 229 · function

```
void Metasound::FadeNodePrivate::FFade::SetFadeData(const FFadeData & InData)
```

AST · строки 229–237

```
231 Если (bActive)
233   Записывает в CurrentIndex значение FMath::Clamp(CurrentIndex, 0, InData.FadeSamples)
236 Записывает в Data значение InData
```

<a id="sym-269146"></a>

## Metasound::FadeNodePrivate::FFade::GenerateSegment

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 244 · function

```
void Metasound::FadeNodePrivate::FFade::GenerateSegment(float * OutFloat,const int32 InNumSamplesToGenerate,const bool bIncrementIndex=true)
```

AST · строки 244–316

```
247 Объявляет — const int32 ActualSamplesToGenerate = Data.FadeSamples > (CurrentIndex + InNumSamplesToGenerate) ? InNumSamplesToGenerate : Data.FadeSamples - CurrentIndex;
250 Объявляет — const int32 SamplesRemaining = InNumSamplesToGenerate - ActualSamplesToGenerate;
253 Вызывает check(SamplesRemaining >= 0 && ActualSamplesToGenerate + SamplesRemaining == InNumSamplesToGenerate)
256 Если (ActualSamplesToGenerate <= 0)
258   Записывает в bActive значение false
262 Если (!bActive)
265   Объявляет — const float InactiveValue = Data.bResetValue || !bPlayed ? Data.StartValue : Data.EndValue;
268   Объявляет — TArrayView<float> Value(OutFloat, InNumSamplesToGenerate);
271   Вызывает Audio::ArraySetToConstantInplace(Value, InactiveValue)
274   Завершает вызов без значения
278 Объявляет — TArray<float> Value;
279 Вызывает Value.SetNum(ActualSamplesToGenerate + SamplesRemaining)
282 Объявляет — TArrayView<float> ValueView(Value);
285 Объявляет — TArrayView<float> FadeValueView = ValueView.Slice(0, ActualSamplesToGenerate);
288 Объявляет — TArrayView<float> RemainingValueView = ValueView.Slice(ActualSamplesToGenerate - 1, SamplesRemaining);
291 Объявляет — const float StartPercentage = static_cast<float>(CurrentIndex) / static_cast<float>(Data.FadeSamples);
292 Объявляет — const float EndPercentage = static_cast<float>(CurrentIndex + ActualSamplesToGenerate) / static_cast<float>(Data.FadeSamples);
295 Вызывает FCurveUtilities::GetValue(FadeValueView.GetData(), FadeValueView.Num(), StartPercentage, EndPercentage, Data.CurveFunction, Data.Exponent)
298 Объявляет — const float ValueOffset = Data.StartValue;
299 Объявляет — const float ValueScale = Data.EndValue - Data.StartValue;
300 Вызывает Audio::ArrayMultiplyByConstantInPlace(FadeValueView, ValueScale)
301 Вызывает Audio::ArrayAddConstantInplace(FadeValueView, ValueOffset)
304 Если (RemainingValueView.Num() > 0)
306   Объявляет — const float InactiveValue = Data.bResetValue ? Data.StartValue : Data.EndValue;
308   Вызывает Audio::ArraySetToConstantInplace(RemainingValueView, InactiveValue)
312 Вызывает memcpy(OutFloat, Value.GetData(), Value.GetAllocatedSize())
315 Записывает в CurrentIndex значение bIncrementIndex ? ActualSamplesToGenerate + CurrentIndex : CurrentIndex
```

<a id="sym-269147"></a>

## Metasound::FadeNodePrivate::FFade::IsActive

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 319 · function

```
bool Metasound::FadeNodePrivate::FFade::IsActive() const
```

AST · строки 319–322

```
321 Возвращает bActive
```

<a id="sym-269148"></a>

## Metasound::FadeNodePrivate::FFade::DoneWithinInFrameRange

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 326 · function

```
int32 Metasound::FadeNodePrivate::FFade::DoneWithinInFrameRange(const int32 InFrameRange)
```

AST · строки 326–334

```
328 Если (Data.FadeSamples < InFrameRange + CurrentIndex)
330   Возвращает Data.FadeSamples - CurrentIndex
333 Возвращает INDEX_NONE
```

<a id="sym-269149"></a>

## Metasound::FadeNodePrivate::FadeVertexNames::MakeOutputVertexName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 375 · function

```
FName Metasound::FadeNodePrivate::FadeVertexNames::MakeOutputVertexName(const EMetaSoundFadeOutputType InOutputType)
```

AST · строки 375–390

```
377 Объявляет — FString NameAddOn;
379 Если (InOutputType == EMetaSoundFadeOutputType::FloatType)
381   Записывает в NameAddOn значение "Float"
383 Иначе
383   Если (InOutputType == EMetaSoundFadeOutputType::AudioBufferType)
385     Записывает в NameAddOn значение "Audio"
388 Объявляет — FString Name = NameAddOn + " " + OutputBaseName.ToString();
389 Возвращает FName(Name)
```

<a id="sym-269150"></a>

## Metasound::FadeNodePrivate::FadeVertexNames::MakeOutputDataVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 392 · function

```
FOutputDataVertex Metasound::FadeNodePrivate::FadeVertexNames::MakeOutputDataVertex(const EMetaSoundFadeOutputType InOutputType)
```

AST · строки 392–412

```
394 Объявляет — FName OutputName = MakeOutputVertexName(InOutputType);
395 Ветка препроцессора — #if WITH_EDITOR
396   Объявляет — const FText OutputDisplayName = FText::Format(LOCTEXT("FadeValueOut_DisplayName", "{0}"), FText::FromName(OutputName));
397   Ветка препроцессора — #else
398     Объявляет — const FText OutputDisplayName = FText::GetEmpty();
400 Объявляет — FOutputDataVertex VertexData;
402 Если (InOutputType == EMetaSoundFadeOutputType::AudioBufferType)
404   Записывает в VertexData значение TOutputDataVertex<FAudioBuffer>{ OutputName, FDataVertexMetadata{ OutputTooltip, OutputDisplayName } }
406 Иначе
408   Записывает в VertexData значение TOutputDataVertex<float>{ OutputName, FDataVertexMetadata{ OutputTooltip, OutputDisplayName } }
411 Возвращает VertexData
```

<a id="sym-269151"></a>

## Metasound::FadeNodePrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 434 · function

```
FVertexInterface Metasound::FadeNodePrivate::GetVertexInterface(const EMetaSoundFadeOutputType InOutputType)
```

AST · строки 434–464

```
436 Объявляет — using namespace FadeNodePrivate::FadeVertexNames;
438 Объявляет — FInputVertexInterface InputInterface{ FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputReset)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDuration), 1.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartValue), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputEndValue), 1.0f), TInputDataVertex<FEnumCurveFunction>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputCurveFunction), (int32)FadeNodePrivate::ECurveFunction::EqualPower), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputExponent), 2.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputStartTime), 0.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(InputResetValue), false) ) };
451 Объявляет — FOutputVertexInterface OutputInterface{ FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnTrigger)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputOnDone)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA_ADVANCED(OutputOnNearlyDone)) ) };
457 Вызывает OutputInterface.Add(FadeNodePrivate::FadeVertexNames::MakeOutputDataVertex(InOutputType))
459 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269152"></a>

## Metasound::FFadeNodeOperatorData::FFadeNodeOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 480 · function

```
Metasound::FFadeNodeOperatorData::FFadeNodeOperatorData(const EMetaSoundFadeOutputType InOutputType)
```

AST · строки 480–483

```
481 Инициализирует — : OutputType(InOutputType)
482 Пустое тело функции.
```

<a id="sym-269153"></a>

## Metasound::FFadeNodeOperatorData::GetOutputType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 485 · function

```
const EMetaSoundFadeOutputType & Metasound::FFadeNodeOperatorData::GetOutputType() const
```

Границы Ctags · строки 485–488

```
487 Возвращает OutputType
```

<a id="sym-269154"></a>

## Metasound::TFadeNodeOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 506 · function

```
const FNodeClassMetadata & Metasound::TFadeNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 506–542

```
508 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { const FName OperatorName = "Fade"; const FText NodeDisplayName = METASOUND_LOCTEXT("FadeDisplayNamePattern", "Fade"); const FText NodeDescription = METASOUND_LOCTEXT("FadeDesc", "Generates a fade envelope."); const FVertexInterface NodeInterface = FadeNodePrivate::GetVertexInterface(EMetaSoundFadeOutputType::FloatType); const FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, OperatorName, ""}, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Functions }, { METASOUND_LOCTEXT("Metasound_Fade", "Fade"), METASOUND_LOCTEXT("Metasound_FadeIn", "Fade In"), METASOUND_LOCTEXT("Metasound_FadeOut", "Fade Out"), METASOUND_LOCTEXT("Metasound_EnvelopeSegment", "Envelope Segment"), METASOUND_LOCTEXT("Metasound_MSEG", "MSEG"), METASOUND_LOCTEXT("Metasound_Ramp", "Ramp") }, FNodeDisplayStyle() }; return Metadata; };
540 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
541 Возвращает Metadata
```

<a id="sym-269155"></a>

## Metasound::TFadeNodeOperator::GetNodeInfo::__anone03f20e80102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 509 · function

```
FNodeClassMetadata Metasound::TFadeNodeOperator::GetNodeInfo::__anone03f20e80102()
```

Лямбда AST · строки 509–538

```
508 Захват лямбды — []
510 Объявляет — const FName OperatorName = "Fade";
511 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("FadeDisplayNamePattern", "Fade");
512 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("FadeDesc", "Generates a fade envelope.");
513 Объявляет — const FVertexInterface NodeInterface = FadeNodePrivate::GetVertexInterface(EMetaSoundFadeOutputType::FloatType);
515 Объявляет — const FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, OperatorName, ""}, 1, // Major Version 0, // Minor Version NodeDisplayName, NodeDescription, PluginAuthor, PluginNodeMissingPrompt, NodeInterface, { NodeCategories::Functions }, { METASOUND_LOCTEXT("Metasound_Fade", "Fade"), METASOUND_LOCTEXT("Metasound_FadeIn", "Fade In"), METASOUND_LOCTEXT("Metasound_FadeOut", "Fade Out"), METASOUND_LOCTEXT("Metasound_EnvelopeSegment", "Envelope Segment"), METASOUND_LOCTEXT("Metasound_MSEG", "MSEG"), METASOUND_LOCTEXT("Metasound_Ramp", "Ramp") }, FNodeDisplayStyle() };
537 Возвращает Metadata
```

<a id="sym-269156"></a>

## Metasound::TFadeNodeOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 544 · function

```
TUniquePtr<IOperator> Metasound::TFadeNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 544–580

```
546 Объявляет — using namespace FadeNodePrivate::FadeVertexNames;
549 Объявляет — EMetaSoundFadeOutputType OutputType = EMetaSoundFadeOutputType::FloatType;
550 Если (const FFadeNodeOperatorData* FadeNodeConfig = CastOperatorData<const FFadeNodeOperatorData>(InParams.Node.GetOperatorData().Get()))
553   Записывает в OutputType значение FadeNodeConfig->GetOutputType()
556 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
558 Объявляет — FTriggerReadRef TriggerIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
559 Объявляет — FTriggerReadRef ResetIn = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputReset), InParams.OperatorSettings);
560 Объявляет — FTimeReadRef DurationIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputDuration), InParams.OperatorSettings);
561 Объявляет — FFloatReadRef StartValueIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputStartValue), InParams.OperatorSettings);
562 Объявляет — FFloatReadRef EndValueIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputEndValue), InParams.OperatorSettings);
563 Объявляет — FEnumCurveFunctionReadRef CurveFunctionIn = InputData.GetOrCreateDefaultDataReadReference<FEnumCurveFunction>(METASOUND_GET_PARAM_NAME(InputCurveFunction), InParams.OperatorSettings);
564 Объявляет — FFloatReadRef ExponentIn = InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputExponent), InParams.OperatorSettings);
565 Объявляет — FTimeReadRef StartTimeIn = InputData.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputStartTime), InParams.OperatorSettings);
566 Объявляет — FBoolReadRef ResetValueIn = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputResetValue), InParams.OperatorSettings);
568 Возвращает MakeUnique<TFadeNodeOperator>(InParams, TriggerIn, ResetIn, DurationIn, StartValueIn, EndValueIn, StartTimeIn, ResetValueIn, CurveFunctionIn, ExponentIn, OutputType )
```

<a id="sym-269157"></a>

## Metasound::TFadeNodeOperator::TFadeNodeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 582 · function

```
Metasound::TFadeNodeOperator::TFadeNodeOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerIn,const FTriggerReadRef & InResetIn,const FTimeReadRef & InDurationIn,const FFloatReadRef & InStartValueIn,const FFloatReadRef & InEndValueIn,const FTimeReadRef & InStartTimeIn,const FBoolReadRef & InResetValueIn,const FEnumCurveFunctionReadRef & InCurveFunction,const FFloatReadRef & InExponentIn,const EMetaSoundFadeOutputType InOutputType)
```

AST · строки 582–630

```
593 Инициализирует — : TriggerIn(InTriggerIn) , ResetIn(InResetIn) , DurationIn(InDurationIn) , StartValueIn(InStartValueIn) , EndValueIn(InEndValueIn) , StartTimeIn(InStartTimeIn) , ResetValueIn(InResetValueIn) , CurveFunctionIn(InCurveFunction) , ExponentIn(InExponentIn) , OutputType(InOutputType) , OnTrigger(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnDone(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OnNearlyDone(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , FloatFadeValue(TDataWriteReferenceFactory<float>::CreateExplicitArgs(InParams.OperatorSettings)) , AudioFadeValue(TDataWriteReferenceFactory<FAudioBuffer>::CreateExplicitArgs(InParams.OperatorSettings))
610 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
612 Если (OutputType == EMetaSoundFadeOutputType::AudioBufferType)
614   Записывает в SampleRate значение FMath::Max(1.f, InParams.OperatorSettings.GetSampleRate())
616 Иначе
616   Если (OutputType == EMetaSoundFadeOutputType::FloatType)
618     Записывает в SampleRate значение FMath::Max(1.f, InParams.OperatorSettings.GetActualBlockRate())
621 Записывает в ActualFramesPerBlock значение SampleRate / InParams.OperatorSettings.GetActualBlockRate()
624 Вызывает OnTrigger->Reset()
625 Вызывает OnDone->Reset()
626 Вызывает OnNearlyDone->Reset()
628 Записывает в *FloatFadeValue значение 0.f
629 Вызывает AudioFadeValue->Zero()
```

<a id="sym-269158"></a>

## Metasound::TFadeNodeOperator::~TFadeNodeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 632 · prototype

```
Metasound::TFadeNodeOperator::~TFadeNodeOperator()
```

Явное объявление · строки 632–632

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269159"></a>

## Metasound::TFadeNodeOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 634 · function

```
void Metasound::TFadeNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 634–647

```
636 Объявляет — using namespace FadeNodePrivate::FadeVertexNames;
638 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTrigger), TriggerIn)
639 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputReset), ResetIn)
640 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDuration), DurationIn)
641 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartValue), StartValueIn)
642 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEndValue), EndValueIn)
643 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputCurveFunction), CurveFunctionIn)
644 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputExponent), ExponentIn)
645 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartTime), StartTimeIn)
646 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputResetValue), ResetValueIn)
```

<a id="sym-269160"></a>

## Metasound::TFadeNodeOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 649 · function

```
void Metasound::TFadeNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 649–666

```
651 Объявляет — using namespace FadeNodePrivate::FadeVertexNames;
653 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnTrigger), OnTrigger)
654 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnDone), OnDone)
655 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputOnNearlyDone), OnNearlyDone)
657 Если (OutputType == EMetaSoundFadeOutputType::FloatType)
659   Вызывает InOutVertexData.BindWriteVertex(MakeOutputVertexName(OutputType), FloatFadeValue)
661 Иначе
661   Если (OutputType == EMetaSoundFadeOutputType::AudioBufferType)
663     Вызывает InOutVertexData.BindWriteVertex(MakeOutputVertexName(OutputType), AudioFadeValue)
```

<a id="sym-269161"></a>

## Metasound::TFadeNodeOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 669 · function

```
void Metasound::TFadeNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 669–692

```
672 Записывает в NumFramesPerBlock значение InParams.OperatorSettings.GetNumFramesPerBlock()
674 Если (OutputType == EMetaSoundFadeOutputType::AudioBufferType)
676   Записывает в SampleRate значение FMath::Max(1.f, InParams.OperatorSettings.GetSampleRate())
678 Иначе
678   Если (OutputType == EMetaSoundFadeOutputType::FloatType)
680     Записывает в SampleRate значение FMath::Max(1.f, InParams.OperatorSettings.GetActualBlockRate())
683 Записывает в ActualFramesPerBlock значение SampleRate / InParams.OperatorSettings.GetActualBlockRate()
686 Вызывает OnTrigger->Reset()
687 Вызывает OnDone->Reset()
688 Вызывает OnNearlyDone->Reset()
690 Записывает в *FloatFadeValue значение 0.f
691 Вызывает AudioFadeValue->Zero()
```

<a id="sym-269162"></a>

## Metasound::TFadeNodeOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 694 · function

```
void Metasound::TFadeNodeOperator::Execute()
```

AST · строки 694–878

```
696 Объявляет — using namespace FadeNodePrivate;
698 Вызывает OnTrigger->AdvanceBlock()
699 Вызывает OnNearlyDone->AdvanceBlock()
700 Вызывает OnDone->AdvanceBlock()
702 Объявляет — bool bApplyUpdateCrossfade = Duration != *DurationIn || StartValue != *StartValueIn || EndValue != *EndValueIn || StartTime != *StartTimeIn || bResetValue != *ResetValueIn || CurveFunction != *CurveFunctionIn || Exponent != *ExponentIn || ResetIn->IsTriggeredInBlock();
712 Если (bApplyUpdateCrossfade)
715   Вызывает FadeOutBuffer.SetNumZeroed(ActualFramesPerBlock)
718   Вызывает FadeInBuffer.SetNumZeroed(ActualFramesPerBlock)
721   Вызывает Fade.GenerateSegment(FadeOutBuffer.GetData(), FadeOutBuffer.Num(), false)
724   Вызывает Audio::ArrayFade(FadeOutBuffer, 1.f, 0.f)
727   Вызывает Audio::ArraySetToConstantInplace(FadeInBuffer, 1.f)
728   Вызывает Audio::ArrayFade(FadeInBuffer, 0.f, 1.f)
730   Если (ResetIn->IsTriggeredInBlock())
733     Вызывает InternalReset()
735   Иначе
738     Вызывает UpdateParams()
743 Объявляет — TArray<float> FadeValue;
744 Вызывает FadeValue.SetNumZeroed(ActualFramesPerBlock)
745 Объявляет — TArrayView<float> FadeValueView(FadeValue);
747 Вызывает TriggerIn->ExecuteBlock( // OnPreTrigger [&](int32 StartFrame, int32 EndFrame) { check(StartFrame >= 0); // Determine maximum slice size const int32 MaxSliceSize = FMath::Clamp(EndFrame - StartFrame, 0, ActualFramesPerBlock); // Determine best slice start frame const int32 SliceStartFrame = FMath::Clamp(StartFrame, 0, ActualFramesPerBlock - 1); // Get on pre trigger frame view TArrayView<float> FadeValueViewPreTrigger = FadeValueView.Slice(SliceStartFrame, MaxSliceSize); // If fade is active, check for doneness if (Fade.IsActive()) { // Get OnDone Frames const int32 OnDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize); const int32 OnNearlyDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize + ActualFramesPerBlock); // If frame completes within this block, trigger on done frame if (OnDoneFrame >= 0) { OnDone->TriggerFrame(OnDoneFrame); } // If frame completes within the next two blocks, trigger on done frame else if (OnNearlyDoneFrame >= MaxSliceSize) { OnNearlyDone->TriggerFrame(OnNearlyDoneFrame - MaxSliceSize); } } // Generate fade segment Fade.GenerateSegment(FadeValueViewPreTrigger.GetData(), FadeValueViewPreTrigger.Num()); // If parameters updated this frame, execute crossfade if (bApplyUpdateCrossfade) { // Setup on pre trigger Fade Out frame slice TArrayView<float> FadeOutBufferView(FadeOutBuffer); TArrayView<float> CrossfadeBufferViewSlice = FadeOutBufferView.Slice(SliceStartFrame, MaxSliceSize); // Setup on pre trigger Fade In frame slice TArrayView<float> FadeInBufferView(FadeInBuffer); TArrayView<float> FadeInBufferViewSlice = FadeInBufferView.Slice(SliceStartFrame, MaxSliceSize); // Apply fade in to value buffer Audio::ArrayMultiplyInPlace(FadeInBufferViewSlice, FadeValueViewPreTrigger); // Mix two buffers together for crossfade Audio::ArrayMixIn(CrossfadeBufferViewSlice, FadeValueViewPreTrigger); } }, // OnTrigger [&](int32 StartFrame, int32 EndFrame) { check(StartFrame >= 0); // Pass through On Trigger OnTrigger->TriggerFrame(StartFrame); // Get maximum slice size for this on trigger block const int32 MaxSliceSize = FMath::Clamp(EndFrame - StartFrame, 0, ActualFramesPerBlock); // Determine best slice start frame const int32 SliceStartFrame = FMath::Clamp(StartFrame, 0, ActualFramesPerBlock - 1); // Determine start sample if seeking into the middle of the fade playback const int32 StartSample = FMath::Floor(StartTime.GetSeconds() * static_cast<float>(SampleRate)); // Pass in which sample to start fade playback on Fade.Start(StartSample); // Create an on trigger slice of the value buffer TArrayView<float> FadeValueViewOnTrigger = FadeValueView.Slice(SliceStartFrame, MaxSliceSize); // Get OnDone Frames const int32 OnDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize); const int32 OnNearlyDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize + ActualFramesPerBlock); // If frame completes within this block, trigger on done frame if (OnDoneFrame >= 0) { OnDone->TriggerFrame(OnDoneFrame); } // If frame completes within the next two blocks, trigger on done frame else if (OnNearlyDoneFrame >= 0) { OnNearlyDone->TriggerFrame(OnNearlyDoneFrame - MaxSliceSize); } // Generate the fade segment for this on trigger part of the block Fade.GenerateSegment(FadeValueViewOnTrigger.GetData(), FadeValueViewOnTrigger.Num()); // Determine if you need to update parameter values, implement crossfade if (bApplyUpdateCrossfade) { // Setup on on trigger Fade Out frame slice TArrayView<float> FadeOutBufferView(FadeOutBuffer); TArrayView<float> CrossfadeBufferViewSlice = FadeOutBufferView.Slice(SliceStartFrame, MaxSliceSize); // Setup on on trigger Fade In frame slice TArrayView<float> FadeInBufferView(FadeInBuffer); TArrayView<float> FadeInBufferViewSlice = FadeInBufferView.Slice(SliceStartFrame, MaxSliceSize); // Apply fade in to value buffer Audio::ArrayMultiplyInPlace(FadeInBufferViewSlice, FadeValueViewOnTrigger); // Mix two buffers together for crossfade Audio::ArrayMixIn(CrossfadeBufferViewSlice, FadeValueViewOnTrigger); } } )
865 Если (FadeValue.IsValidIndex(0))
868   Если (OutputType == EMetaSoundFadeOutputType::FloatType)
870     Записывает в *FloatFadeValue значение FadeValue[0]
873   Иначе
875     Вызывает memcpy(AudioFadeValue->GetData(), FadeValue.GetData(), FadeValue.GetAllocatedSize())
```

<a id="sym-269163"></a>

## Metasound::TFadeNodeOperator::Execute::__anone03f20e80202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 750 · function

```
Metasound::TFadeNodeOperator::Execute::__anone03f20e80202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 750–801

```
749 Захват лямбды — [&]
751 Вызывает check(StartFrame >= 0)
754 Объявляет — const int32 MaxSliceSize = FMath::Clamp(EndFrame - StartFrame, 0, ActualFramesPerBlock);
757 Объявляет — const int32 SliceStartFrame = FMath::Clamp(StartFrame, 0, ActualFramesPerBlock - 1);
760 Объявляет — TArrayView<float> FadeValueViewPreTrigger = FadeValueView.Slice(SliceStartFrame, MaxSliceSize);
763 Если (Fade.IsActive())
766   Объявляет — const int32 OnDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize);
767   Объявляет — const int32 OnNearlyDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize + ActualFramesPerBlock);
770   Если (OnDoneFrame >= 0)
772     Вызывает OnDone->TriggerFrame(OnDoneFrame)
775   Иначе
775     Если (OnNearlyDoneFrame >= MaxSliceSize)
777       Вызывает OnNearlyDone->TriggerFrame(OnNearlyDoneFrame - MaxSliceSize)
782 Вызывает Fade.GenerateSegment(FadeValueViewPreTrigger.GetData(), FadeValueViewPreTrigger.Num())
785 Если (bApplyUpdateCrossfade)
788   Объявляет — TArrayView<float> FadeOutBufferView(FadeOutBuffer);
789   Объявляет — TArrayView<float> CrossfadeBufferViewSlice = FadeOutBufferView.Slice(SliceStartFrame, MaxSliceSize);
792   Объявляет — TArrayView<float> FadeInBufferView(FadeInBuffer);
793   Объявляет — TArrayView<float> FadeInBufferViewSlice = FadeInBufferView.Slice(SliceStartFrame, MaxSliceSize);
796   Вызывает Audio::ArrayMultiplyInPlace(FadeInBufferViewSlice, FadeValueViewPreTrigger)
799   Вызывает Audio::ArrayMixIn(CrossfadeBufferViewSlice, FadeValueViewPreTrigger)
```

<a id="sym-269164"></a>

## Metasound::TFadeNodeOperator::Execute::__anone03f20e80302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 804 · function

```
Metasound::TFadeNodeOperator::Execute::__anone03f20e80302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 804–861

```
803 Захват лямбды — [&]
805 Вызывает check(StartFrame >= 0)
808 Вызывает OnTrigger->TriggerFrame(StartFrame)
811 Объявляет — const int32 MaxSliceSize = FMath::Clamp(EndFrame - StartFrame, 0, ActualFramesPerBlock);
814 Объявляет — const int32 SliceStartFrame = FMath::Clamp(StartFrame, 0, ActualFramesPerBlock - 1);
817 Объявляет — const int32 StartSample = FMath::Floor(StartTime.GetSeconds() * static_cast<float>(SampleRate));
820 Вызывает Fade.Start(StartSample)
823 Объявляет — TArrayView<float> FadeValueViewOnTrigger = FadeValueView.Slice(SliceStartFrame, MaxSliceSize);
826 Объявляет — const int32 OnDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize);
827 Объявляет — const int32 OnNearlyDoneFrame = Fade.DoneWithinInFrameRange(MaxSliceSize + ActualFramesPerBlock);
830 Если (OnDoneFrame >= 0)
832   Вызывает OnDone->TriggerFrame(OnDoneFrame)
835 Иначе
835   Если (OnNearlyDoneFrame >= 0)
837     Вызывает OnNearlyDone->TriggerFrame(OnNearlyDoneFrame - MaxSliceSize)
841 Вызывает Fade.GenerateSegment(FadeValueViewOnTrigger.GetData(), FadeValueViewOnTrigger.Num())
844 Если (bApplyUpdateCrossfade)
848   Объявляет — TArrayView<float> FadeOutBufferView(FadeOutBuffer);
849   Объявляет — TArrayView<float> CrossfadeBufferViewSlice = FadeOutBufferView.Slice(SliceStartFrame, MaxSliceSize);
852   Объявляет — TArrayView<float> FadeInBufferView(FadeInBuffer);
853   Объявляет — TArrayView<float> FadeInBufferViewSlice = FadeInBufferView.Slice(SliceStartFrame, MaxSliceSize);
856   Вызывает Audio::ArrayMultiplyInPlace(FadeInBufferViewSlice, FadeValueViewOnTrigger)
859   Вызывает Audio::ArrayMixIn(CrossfadeBufferViewSlice, FadeValueViewOnTrigger)
```

<a id="sym-269165"></a>

## Metasound::TFadeNodeOperator::InternalReset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 883 · function

```
void Metasound::TFadeNodeOperator::InternalReset()
```

AST · строки 883–906

```
885 Объявляет — using namespace FadeNodePrivate;
888 Вызывает CacheParams()
891 Объявляет — const float TotalFadeSamples = FMath::Max(0.f, Duration.GetSeconds()) * SampleRate;
894 Объявляет — FFadeData Data = { TotalFadeSamples, StartValue, EndValue, Exponent, CurveFunction, bResetValue };
905 Вызывает Fade.Init(Data)
```

<a id="sym-269166"></a>

## Metasound::TFadeNodeOperator::CacheParams

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 908 · function

```
void Metasound::TFadeNodeOperator::CacheParams()
```

AST · строки 908–918

```
911 Записывает в Duration значение FTime::FromSeconds(FMath::Clamp(DurationIn->GetSeconds(), 0.f, 10000.f))
912 Записывает в StartValue значение *StartValueIn
913 Записывает в EndValue значение *EndValueIn
914 Записывает в StartTime значение FTime::FromSeconds(FMath::Clamp(StartTimeIn->GetSeconds(), 0.f, Duration.GetSeconds()))
915 Записывает в bResetValue значение *ResetValueIn
916 Записывает в CurveFunction значение *CurveFunctionIn
917 Записывает в Exponent значение FMath::Max(*ExponentIn, 0.f)
```

<a id="sym-269167"></a>

## Metasound::TFadeNodeOperator::UpdateParams

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 920 · function

```
void Metasound::TFadeNodeOperator::UpdateParams()
```

AST · строки 920–943

```
922 Объявляет — using namespace FadeNodePrivate;
925 Вызывает CacheParams()
928 Объявляет — const float TotalFadeSamples = FMath::Max(0.f, Duration.GetSeconds()) * SampleRate;
931 Объявляет — FFadeData Data = { TotalFadeSamples, StartValue, EndValue, Exponent, CurveFunction, bResetValue };
942 Вызывает Fade.SetFadeData(Data)
```

<a id="sym-269168"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 994 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FMetaSoundFadeNode,FMetaSoundFadeNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-269169"></a>

## FMetaSoundFadeNodeConfiguration::FMetaSoundFadeNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 997 · function

```
FMetaSoundFadeNodeConfiguration::FMetaSoundFadeNodeConfiguration()
```

AST · строки 997–999

```
998 Инициализирует — : OutputType(EMetaSoundFadeOutputType::FloatType)
999 Пустое тело функции.
```

<a id="sym-269170"></a>

## FMetaSoundFadeNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 1001 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundFadeNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 1001–1006

```
1003 Объявляет — using namespace Metasound::FadeNodePrivate;
1005 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(GetVertexInterface(OutputType)))
```

<a id="sym-269171"></a>

## FMetaSoundFadeNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.cpp, строка 1008 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundFadeNodeConfiguration::GetOperatorData() const
```

AST · строки 1008–1013

```
1010 Объявляет — using namespace Metasound::FadeNodePrivate::FadeVertexNames;
1012 Возвращает MakeShared<Metasound::FFadeNodeOperatorData>(OutputType)
```

<a id="sym-269172"></a>

## FMetaSoundFadeNodeConfiguration::FMetaSoundFadeNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.h, строка 26 · prototype

```
FMetaSoundFadeNodeConfiguration::FMetaSoundFadeNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269169)

<a id="sym-269173"></a>

## FMetaSoundFadeNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.h, строка 33 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundFadeNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269170)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269174"></a>

## FMetaSoundFadeNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundFadeNode.h, строка 36 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundFadeNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269171)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269175"></a>

## Metasound::GetDiscreteFamilyChecked

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 116 · function

```
const Audio::FDiscreteChannelTypeFamily & Metasound::GetDiscreteFamilyChecked(const Audio::FChannelTypeFamily & FamilyType)
```

Границы Ctags · строки 116–120

```
118 Вызывает check(FamilyType.GetFamilyName() == Audio::FDiscreteChannelTypeFamily::GetFamilyTypeName())
119 Возвращает static_cast<const Audio::FDiscreteChannelTypeFamily&>(FamilyType)
```

<a id="sym-269176"></a>

## Metasound::FGranulatorOperator::FGranulatorOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 131 · function

```
Metasound::FGranulatorOperator::FGranulatorOperator(const TSharedPtr<const FGranulatorOperatorData> & InOperatorData,const FBuildOperatorParams & InParams,FTriggerReadRef && InSpawnGrain,FTriggerReadRef && InStop,FWaveAssetReadRef && InWaveAsset,FFloatReadRef && InGrainLocationX,FFloatReadRef && InGrainChannelY,FFloatReadRef && InGrainDuration,FFloatReadRef && InGrainPlaybackRate,FFloatReadRef && InGrainVolume,FFloatReadRef && InGrainPan,FDiscreteChannelAgnosticTypeWriteRef && InOutputAudio)
```

AST · строки 131–170

```
145 Инициализирует — : OperatorData(InOperatorData) , SpawnGrainTrigger(MoveTemp(InSpawnGrain)) , StopTrigger(MoveTemp(InStop)) , WaveAsset(MoveTemp(InWaveAsset)) , GrainLocationX(MoveTemp(InGrainLocationX)) , GrainChannelY(MoveTemp(InGrainChannelY)) , GrainDuration(MoveTemp(InGrainDuration)) , GrainPlaybackRate(MoveTemp(InGrainPlaybackRate)) , GrainVolume(MoveTemp(InGrainVolume)) , GrainPan(MoveTemp(InGrainPan)) , OutputAudio(MoveTemp(InOutputAudio)) , Settings(InParams.OperatorSettings) , DiscreteFamily(GetDiscreteFamilyChecked(OutputAudio->GetType())) , SRC(Audio::ISampleRateConverter::CreateSampleRateConverter()) , GranularEnvelopeType(InOperatorData->GranularEnvelope) , Panner(OutputAudio->GetType().GetPanner())
163 Объявляет — int32 NumEnvelopeTypes = (int32)EGranularEnvelope::Hann + 1;
164 Вызывает GrainEnvelopeData.AddDefaulted(NumEnvelopeTypes)
165 Цикл — for (int32 i = 0; i < NumEnvelopeTypes; ++i)
167   Объявляет — Audio::Grain::EEnvelope EnvType = (Audio::Grain::EEnvelope)i;
168   Вызывает Audio::Grain::GenerateEnvelopeData(GrainEnvelopeData[i], 256, EnvType)
```

<a id="sym-269177"></a>

## Metasound::FGranulatorOperator::~FGranulatorOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 171 · prototype

```
Metasound::FGranulatorOperator::~FGranulatorOperator()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269178"></a>

## Metasound::FGranulatorOperator::MakeInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 173 · function

```
const FVertexInterface Metasound::FGranulatorOperator::MakeInterface(const FName InOutputFormat)
```

AST · строки 173–193

```
175 Объявляет — using namespace GranulatorPrivate;
177 Объявляет — FInputVertexInterface InputInterface;
178 Вызывает InputInterface.Add(TInputDataVertex<FWaveAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputWaveAsset)))
179 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputSpawnGrain)))
180 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStop)))
181 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLocationX), 0.0f))
182 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputChannelY), 0.0f))
183 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputDuration), 100.0f))
184 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPlaybackRate), 1.0f))
185 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputVolume), 1.0f))
186 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPan), 0.5f))
189 Объявляет — FOutputVertexInterface OutputInterface;
190 Вызывает OutputInterface.Add(FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputToCat), InOutputFormat, METASOUND_GET_PARAM_METADATA(OutputToCat), EVertexAccessType::Reference))
192 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269179"></a>

## Metasound::FGranulatorOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 195 · function

```
TUniquePtr<IOperator> Metasound::FGranulatorOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 195–248

```
197 Объявляет — using namespace GranulatorPrivate;
199 Объявляет — const FGranulatorOperatorData* ConfigData = CastOperatorData<const FGranulatorOperatorData>(InParams.Node.GetOperatorData().Get());
200 Если (!ConfigData)
202   Возвращает MakeUnique<FNoOpOperator>()
204 Объявляет — const FName AudioOutputToName = ConfigData->OutputAudioTypeName;
205 Объявляет — const Audio::FChannelTypeFamily* ConcretePanToType = Audio::GetChannelRegistry().FindConcreteChannel(AudioOutputToName);
206 Если (!ConcretePanToType)
208   Возвращает MakeUnique<FNoOpOperator>()
211 Объявляет — const TSharedPtr<const FGranulatorOperatorData>& OperatorDataSharedPtr = StaticCastSharedPtr<const FGranulatorOperatorData>(InParams.Node.GetOperatorData());
213 Объявляет — TDataReadReference<FTrigger> InputSpawnGrainRef = InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputSpawnGrain), InParams.OperatorSettings);
214 Объявляет — TDataReadReference<FTrigger> InputStopRef = InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputStop), InParams.OperatorSettings);
215 Объявляет — TDataReadReference<FWaveAsset> InputWaveAssetRef = InParams.InputData.GetOrCreateDefaultDataReadReference<FWaveAsset>(METASOUND_GET_PARAM_NAME(InputWaveAsset), InParams.OperatorSettings);
216 Объявляет — TDataReadReference<float> InputLocationXRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputLocationX), InParams.OperatorSettings);
217 Объявляет — TDataReadReference<float> InputChannelYRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputChannelY), InParams.OperatorSettings);
218 Объявляет — TDataReadReference<float> InputDurationRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputDuration), InParams.OperatorSettings);
219 Объявляет — TDataReadReference<float> InputPlaybackRateRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPlaybackRate), InParams.OperatorSettings);
220 Объявляет — TDataReadReference<float> InputVolumeRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputVolume), InParams.OperatorSettings);
221 Объявляет — TDataReadReference<float> InputPanRef = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPan), InParams.OperatorSettings);
226 Объявляет — TDataWriteReference<FDiscreteChannelAgnosticType> CatPin = FDiscreteChannelAgnosticTypeWriteRef::CreateNewDerivedAs<FDiscreteChannelAgnosticType>( ConcretePanToType->GetName(), Metasound::GetMetasoundDataTypeId<FDiscreteChannelAgnosticType>(), InParams.OperatorSettings, ConcretePanToType->GetName() );
234 Возвращает MakeUnique<FGranulatorOperator>( OperatorDataSharedPtr, InParams, MoveTemp(InputSpawnGrainRef), MoveTemp(InputStopRef), MoveTemp(InputWaveAssetRef), MoveTemp(InputLocationXRef), MoveTemp(InputChannelYRef), MoveTemp(InputDurationRef), MoveTemp(InputPlaybackRateRef), MoveTemp(InputVolumeRef), MoveTemp(InputPanRef), MoveTemp(CatPin) )
```

<a id="sym-269180"></a>

## Metasound::FGranulatorOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 250 · function

```
void Metasound::FGranulatorOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 250–262

```
252 Объявляет — using namespace GranulatorPrivate;
253 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSpawnGrain), SpawnGrainTrigger)
254 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStop), StopTrigger)
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputWaveAsset), WaveAsset)
256 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLocationX), GrainLocationX)
257 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputChannelY), GrainChannelY)
258 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputDuration), GrainDuration)
259 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPlaybackRate), GrainPlaybackRate)
260 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputVolume), GrainVolume)
261 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPan), GrainPan)
```

<a id="sym-269181"></a>

## Metasound::FGranulatorOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 264 · function

```
void Metasound::FGranulatorOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 264–268

```
266 Объявляет — using namespace GranulatorPrivate;
267 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputToCat), OutputAudio)
```

<a id="sym-269182"></a>

## Metasound::FGranulatorOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 270 · function

```
void Metasound::FGranulatorOperator::Reset(const FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает Execute()
```

<a id="sym-269183"></a>

## Metasound::FGranulatorOperator::Initialize

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 275 · function

```
bool Metasound::FGranulatorOperator::Initialize()
```

AST · строки 275–311

```
277 Вызывает check(!bPlaying)
279 Записывает в CurrentWaveAsset значение *WaveAsset
280 Объявляет — const TSharedPtr<const FSoundWaveProxy> Proxy = CurrentWaveAsset.GetWaveProxy();
282 Если (Proxy)
284   Записывает в SoundWaveDataPtr значение Proxy->GetSoundWaveDataRef()
286 Иначе
288   Вызывает SoundWaveDataPtr.Reset()
289   Возвращает false
292 Записывает в SourceFileSampleRate значение SoundWaveDataPtr->GetSampleRate()
293 Записывает в SourceFileDurationSeconds значение SoundWaveDataPtr->GetDuration()
294 Записывает в SourceFileNumFrames значение SoundWaveDataPtr->GetNumFrames()
295 Записывает в SourceFileNumChannels значение SoundWaveDataPtr->GetNumChannels()
297 Объявляет — FSoundWaveProxyPlayer::FSettings ProxyPlayerSettings(SourceFileSampleRate, SourceFileNumChannels);
298 Записывает в ProxyPlayerSettings.MaxDecodeSizeFrames значение DecodedAudioSizeInSeconds * SourceFileSampleRate
299 Записывает в SoundWaveProxyPlayerPtr значение FSoundWaveProxyPlayer::Create(ProxyPlayerSettings)
300 Вызывает SoundWaveProxyPlayerPtr->SetSoundWave(SoundWaveDataPtr.ToSharedRef())
301 Вызывает SoundWaveProxyPlayerPtr->SetLoop(true)
303 Вызывает DecodedChunks.Reset()
304 Вызывает DecodedChunks.AddDefaulted(3)
307 Вызывает MonoGrainBuffer.Reset()
308 Вызывает MonoGrainBuffer.AddZeroed(Settings.GetNumFramesPerBlock())
310 Возвращает true
```

<a id="sym-269184"></a>

## Metasound::FGranulatorOperator::SpawnGrain

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 313 · function

```
void Metasound::FGranulatorOperator::SpawnGrain(const FSpawnGrainData & InSpawnGrainData)
```

AST · строки 313–341

```
316 Объявляет — int32 CurrentReadFrame = InSpawnGrainData.LocationTimeSeconds * Settings.GetSampleRate();
317 Объявляет — int32 DecodedDataChunkIndex = GetDecodedDataChunkIndexForCurrentReadIndex(CurrentReadFrame);
318 Если (DecodedDataChunkIndex == INDEX_NONE)
320   Записывает в DecodedDataChunkIndex значение DecodeDataChunkIndexForCurrentReadIndex(CurrentReadFrame)
322 Вызывает check(DecodedDataChunkIndex != INDEX_NONE)
325 Объявляет — FGrain NewGrain;
326 Записывает в NewGrain.FrameStartOffset значение InSpawnGrainData.StartFrameOffset
327 Записывает в NewGrain.CurrentRenderedFramesCount значение 0
328 Записывает в NewGrain.DecodedDataChunkIndex значение DecodedDataChunkIndex
329 Записывает в NewGrain.CurrentReadFrame значение (float)CurrentReadFrame
330 Записывает в NewGrain.CurrentPlaybackRate значение InSpawnGrainData.PlaybackRate
331 Записывает в NewGrain.GrainDurationFrames значение InSpawnGrainData.DurationFrames
332 Записывает в NewGrain.CurrentLocationChannelFraction значение InSpawnGrainData.LocationChannelFraction
333 Записывает в NewGrain.CurrentPanParameter значение InSpawnGrainData.Pan
334 Записывает в NewGrain.CurrentVolume значение InSpawnGrainData.Volume
335 Записывает в NewGrain.EnvelopType значение GranularEnvelopeType
337 Вызывает ActiveGrains.Add(NewGrain)
339 Операция — DecodedChunks[DecodedDataChunkIndex].NumGrainsUsingChunk++
340 Операция — GrainCount++
```

<a id="sym-269185"></a>

## Metasound::FGranulatorOperator::DecodeToDataChunk

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 343 · function

```
void Metasound::FGranulatorOperator::DecodeToDataChunk(FDecodedDataChunk & InOutDataChunk,float InDecoderSeekTimeSeconds)
```

AST · строки 343–382

```
345 Вызывает check(InOutDataChunk.NumGrainsUsingChunk == 0)
346 Вызывает check(DecodedAudioSizeInSeconds > 0.0f)
347 Вызывает check(SourceFileSampleRate > 0.0f)
348 Вызывает check(InDecoderSeekTimeSeconds >= 0.0f)
349 Вызывает check(SourceFileNumChannels > 0)
350 Вызывает check(SoundWaveDataPtr.IsValid())
352 Вызывает check(SoundWaveProxyPlayerPtr.IsValid())
353 Объявляет — float DecoderSeekTimeSeconds = FMath::Max(InDecoderSeekTimeSeconds - 0.5f * DecodedAudioSizeInSeconds, 0.0f);
355 Вызывает SoundWaveProxyPlayerPtr->SeekToTime(DecoderSeekTimeSeconds)
357 Объявляет — float AudioMixerSampleRate = Settings.GetSampleRate();
359 Записывает в InOutDataChunk.FrameStart значение DecoderSeekTimeSeconds * AudioMixerSampleRate
362 Объявляет — int32 DecodedAudioSize = DecodedAudioSizeInSeconds * SourceFileSampleRate * SourceFileNumChannels;
363 Вызывает check(DecodedAudioSize > 0)
364 Вызывает InOutDataChunk.PCMAudio.Reset()
365 Вызывает InOutDataChunk.PCMAudio.AddUninitialized(DecodedAudioSize)
368 Вызывает SoundWaveProxyPlayerPtr->GenerateSourceAudio(InOutDataChunk.PCMAudio)
373 Если (!FMath::IsNearlyEqual(SourceFileSampleRate, AudioMixerSampleRate))
375   Вызывает SRC->Init((float)SourceFileSampleRate / AudioMixerSampleRate, SourceFileNumChannels)
376   Объявляет — TArray<float> SampleRateConvertedPCM;
377   Вызывает SRC->ProcessFullbuffer(InOutDataChunk.PCMAudio.GetData(), InOutDataChunk.PCMAudio.Num(), SampleRateConvertedPCM)
378   Записывает в InOutDataChunk.PCMAudio значение MoveTemp(SampleRateConvertedPCM)
381 Записывает в InOutDataChunk.NumFramesInChunk значение InOutDataChunk.PCMAudio.Num() / SourceFileNumChannels
```

<a id="sym-269186"></a>

## Metasound::FGranulatorOperator::GetDecodedDataChunkIndexForCurrentReadIndex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 384 · function

```
int32 Metasound::FGranulatorOperator::GetDecodedDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

AST · строки 384–400

```
386 Цикл — for (int32 i = 0; i < DecodedChunks.Num(); ++i)
388   Объявляет — const FDecodedDataChunk& DecodedChunk = DecodedChunks[i];
389   Если (DecodedChunk.PCMAudio.Num() > 0)
391     Объявляет — int32 DecodedFrameCount = DecodedChunk.NumFramesInChunk;
392     Если (InReadFrameIndex >= DecodedChunk.FrameStart && InReadFrameIndex < DecodedChunk.FrameStart + DecodedFrameCount)
395       Возвращает i
399 Возвращает INDEX_NONE
```

<a id="sym-269187"></a>

## Metasound::FGranulatorOperator::DecodeDataChunkIndexForCurrentReadIndex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 402 · function

```
int32 Metasound::FGranulatorOperator::DecodeDataChunkIndexForCurrentReadIndex(int32 InReadFrameIndex)
```

AST · строки 402–426

```
404 Объявляет — float AudioMixerSampleRate = Settings.GetSampleRate();
408 Цикл — for (int32 i = 0; i < DecodedChunks.Num(); ++i)
410   Объявляет — FDecodedDataChunk& DecodedChunk = DecodedChunks[i];
411   Если (!DecodedChunk.NumGrainsUsingChunk)
413     Объявляет — float DecoderSeekTimeSeconds = InReadFrameIndex / AudioMixerSampleRate;
414     Вызывает DecodeToDataChunk(DecodedChunk, DecoderSeekTimeSeconds)
415     Вызывает check(DecodedChunk.PCMAudio.Num() > 0)
416     Возвращает i
420 Объявляет — FDecodedDataChunk NewChunk;
421 Объявляет — float DecoderSeekTimeSeconds = InReadFrameIndex / AudioMixerSampleRate;
422 Вызывает DecodeToDataChunk(NewChunk, DecoderSeekTimeSeconds)
423 Вызывает check(NewChunk.PCMAudio.Num() > 0)
424 Вызывает DecodedChunks.Add(MoveTemp(NewChunk))
425 Возвращает DecodedChunks.Num() - 1
```

<a id="sym-269188"></a>

## Metasound::FGranulatorOperator::GetOutputSpeakerChannelData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 429 · function

```
void Metasound::FGranulatorOperator::GetOutputSpeakerChannelData(FGrain & InGrain,float & OutPanningFraction,Audio::IDiscretePanner::FPanResult & OutPrev,Audio::IDiscretePanner::FPanResult & OutNext)
```

AST · строки 429–463

```
431 Вызывает check(InGrain.CurrentPanParameter >= 0.0f && InGrain.CurrentPanParameter < 2.0f)
432 Объявляет — const float AzimuthDegrees = NormalizedAzimuthToDegrees(InGrain.CurrentPanParameter);
434 Если (Panner)
436   Объявляет — Audio::IDiscretePanner::FOutputParams OutParams;
437   Вызывает Panner->ComputeGains( { .AzimuthDegrees = AzimuthDegrees, .ElevationDegrees = 0, .bAllowAzimuthMirroring = true }, OutParams)
438   Записывает в OutPrev значение OutParams.Results[0]
439   Записывает в OutNext значение OutParams.Results[1]
442 Ветка препроцессора — #if 0
443   Объявляет — float AzimuthDegrees = FMath::Fmod((InGrain.CurrentPanParameter * 180.0f) + 270.0f, 360.0f);
444   Объявляет — int32 NumOutputChannels = ChannelAzimuthData.Num();
445   Цикл — for (int32 i = 0; i < NumOutputChannels; ++i)
447     Объявляет — const FAzimuthalSpeakerData& PrevData = ChannelAzimuthData[i];
448     Объявляет — const FAzimuthalSpeakerData& NextData = ChannelAzimuthData[(i + 1) % NumOutputChannels];
450     Объявляет — float AzimuthDelta = FMath::Fmod(NextData.Azimuth - PrevData.Azimuth + 360.0f, 360.0f);
451     Объявляет — float RelAzimuth = FMath::Fmod(AzimuthDegrees - PrevData.Azimuth + 360.0f, 360.0f);
453     Если (RelAzimuth >= 0.0f && RelAzimuth < AzimuthDelta)
455       Объявляет — float PanningFraction = AzimuthDelta > KINDA_SMALL_NUMBER ? (RelAzimuth / AzimuthDelta) : 0.0f;
456       Записывает в OutPrev значение PrevData
457       Записывает в OutNext значение NextData
458       Записывает в OutPanningFraction значение PanningFraction
459       Завершает вызов без значения
```

<a id="sym-269189"></a>

## Metasound::FGranulatorOperator::MixMonoGrainToOutput

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 473 · function

```
void Metasound::FGranulatorOperator::MixMonoGrainToOutput(TArrayView<float> & InMonoBufferView,FGrain & InGrain)
```

AST · строки 473–516

```
477 Объявляет — Audio::IDiscretePanner::FPanResult PrevData;
478 Объявляет — Audio::IDiscretePanner::FPanResult NextData;
479 Объявляет — float PanningFraction = 0.0f;
480 Вызывает GetOutputSpeakerChannelData(InGrain, PanningFraction, PrevData, NextData)
482 Если (PrevData.ChannelID.IsNone() || NextData.ChannelID.IsNone())
484   Завершает вызов без значения
486 Объявляет — const int32 PrevSpeakerIndex = DiscreteFamily.FindSpeakerIndex(PrevData.ChannelID);
487 Вызывает check(PrevSpeakerIndex != INDEX_NONE)
489 Объявляет — const int32 NextSpeakerIndex = DiscreteFamily.FindSpeakerIndex(NextData.ChannelID);
490 Вызывает check(NextSpeakerIndex != INDEX_NONE)
492 Объявляет — TArrayView<float> PrevChannelOutAudioBufferView = OutputAudio->GetChannel(PrevSpeakerIndex);
493 Объявляет — TArrayView<float> NextChannelOutAudioBufferView = OutputAudio->GetChannel(NextSpeakerIndex);
496 Объявляет — float StartingPanningFraction = InGrain.LastUpdatePanningFraction < 0.0f ? PanningFraction : InGrain.LastUpdatePanningFraction;
497 Объявляет — float EndingPanningFraction = PanningFraction;
505 Объявляет — float CurrentPrevChannelGain = PrevData.Gain;
506 Объявляет — float CurrentNextChannelGain = NextData.Gain;
509 Вызывает Audio::ArrayMixIn(InMonoBufferView, PrevChannelOutAudioBufferView, InGrain.LastUpdatePrevChannelGain, CurrentPrevChannelGain)
510 Вызывает Audio::ArrayMixIn(InMonoBufferView, NextChannelOutAudioBufferView, InGrain.LastUpdateNextChannelGain, CurrentNextChannelGain)
513 Записывает в InGrain.LastUpdatePanningFraction значение PanningFraction
514 Записывает в InGrain.LastUpdatePrevChannelGain значение CurrentPrevChannelGain
515 Записывает в InGrain.LastUpdateNextChannelGain значение CurrentNextChannelGain
```

<a id="sym-269190"></a>

## Metasound::FGranulatorOperator::GetNewDecodedData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 518 · function

```
void Metasound::FGranulatorOperator::GetNewDecodedData(FGrain & InGrain,int32 InFrameOffset)
```

AST · строки 518–533

```
521 Операция — DecodedChunks[InGrain.DecodedDataChunkIndex].NumGrainsUsingChunk--
522 Вызывает check(DecodedChunks[InGrain.DecodedDataChunkIndex].NumGrainsUsingChunk >= 0)
525 Записывает в InGrain.DecodedDataChunkIndex значение GetDecodedDataChunkIndexForCurrentReadIndex((int32)InGrain.CurrentReadFrame + InFrameOffset)
526 Если (InGrain.DecodedDataChunkIndex == INDEX_NONE)
528   Записывает в InGrain.DecodedDataChunkIndex значение DecodeDataChunkIndexForCurrentReadIndex((int32)InGrain.CurrentReadFrame + InFrameOffset)
530 Вызывает check(InGrain.DecodedDataChunkIndex != INDEX_NONE)
532 Операция — DecodedChunks[InGrain.DecodedDataChunkIndex].NumGrainsUsingChunk++
```

<a id="sym-269191"></a>

## Metasound::FGranulatorOperator::RenderActiveGrains

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 535 · function

```
void Metasound::FGranulatorOperator::RenderActiveGrains(int32 InNumFramesToRender)
```

AST · строки 535–793

```
537 Вызывает check(SourceFileNumChannels > 0)
540 Цикл — for (int32 GrainIndex = ActiveGrains.Num() - 1; GrainIndex >= 0; --GrainIndex)
542   Объявляет — FGrain& Grain = ActiveGrains[GrainIndex];
545   Объявляет — Audio::Grain::FEnvelope& GrainEnv = GrainEnvelopeData[(int32)Grain.EnvelopType];
548   Объявляет — int32 GrainWriteIndex = Grain.FrameStartOffset;
549   Объявляет — int32 NumFramesToRenderForBlock = InNumFramesToRender - GrainWriteIndex;
553   Записывает в Grain.FrameStartOffset значение 0
556   Объявляет — int32 NumFramesRemainingInGrain = Grain.GrainDurationFrames - Grain.CurrentRenderedFramesCount;
559   Записывает в NumFramesToRenderForBlock значение FMath::Min(NumFramesToRenderForBlock, NumFramesRemainingInGrain)
560   Вызывает check(NumFramesToRenderForBlock > 0)
563   Вызывает FMemory::Memzero(MonoGrainBuffer.GetData(), MonoGrainBuffer.Num() * sizeof(float))
564   Объявляет — float* MonoGrainBufferPtr = MonoGrainBuffer.GetData();
567   Объявляет — float ChannelIndex = Grain.CurrentLocationChannelFraction * (SourceFileNumChannels - 1);
568   Объявляет — int32 ChannelAIndex = (int32)ChannelIndex;
569   Объявляет — int32 ChannelBIndex = (ChannelAIndex + 1) % SourceFileNumChannels;
571   Объявляет — float ChannelAlpha = 1.0f - (ChannelIndex - (float)ChannelAIndex);
573   Объявляет — bool bGrainFinished = false;
574   Цикл с условием — while (NumFramesToRenderForBlock > 0 && !bGrainFinished)
576     Вызывает check(Grain.DecodedDataChunkIndex != INDEX_NONE)
579     Объявляет — const FDecodedDataChunk* DecodedData = &DecodedChunks[Grain.DecodedDataChunkIndex];
581     Если (Grain.CurrentPlaybackRate > 0.0f)
587       Объявляет — int32 NumFramesOffsetInDecodedData = (int32)(Grain.CurrentReadFrame) - DecodedData->FrameStart + 1;
591       Объявляет — int32 NumFramesPossibleToConsumeInCurrentChunk = DecodedData->NumFramesInChunk - NumFramesOffsetInDecodedData;
594       Если (NumFramesPossibleToConsumeInCurrentChunk <= 0)
596         Вызывает GetNewDecodedData(Grain, 1)
598         Записывает в DecodedData значение &DecodedChunks[Grain.DecodedDataChunkIndex]
601     Иначе
603       Если (Grain.CurrentReadFrame < (float)DecodedData->FrameStart)
606         Если (Grain.CurrentReadFrame < 0.0f)
608           Обновляет Grain.CurrentReadFrame операцией += с (float)SourceFileNumFrames
611         Вызывает GetNewDecodedData(Grain, -1)
613         Записывает в DecodedData значение &DecodedChunks[Grain.DecodedDataChunkIndex]
614         Вызывает check(Grain.CurrentReadFrame >= (float)DecodedData->FrameStart)
618     Объявляет — int32 FrameWriteIndex = 0;
620     Цикл с условием — while (NumFramesToRenderForBlock > 0 && !bGrainFinished)
622       Объявляет — float EnvelopeFraction = FMath::Clamp((float)Grain.CurrentRenderedFramesCount / Grain.GrainDurationFrames, 0.0f, 1.0f);
623       Объявляет — float GrainAmplitude = Audio::Grain::GetValue(GrainEnv, EnvelopeFraction);
626       Объявляет — float DecodedSampleDataPrev = 0.0f;
627       Объявляет — float DecodedSampleDataNext = 0.0f;
628       Объявляет — float ReadFrameAlpha = 0;
630       Объявляет — float ReadFrameOffset = Grain.CurrentReadFrame - (float)DecodedData->FrameStart;
633       Если (Grain.CurrentPlaybackRate > 0.0f)
636         Если (ReadFrameOffset < 0.0f)
638           Вызывает check(ReadFrameOffset >= -1.0f)
639           Записывает в DecodedSampleDataPrev значение Grain.PrevASampleValue
640           Если (SourceFileNumChannels == 1)
642             Записывает в DecodedSampleDataNext значение DecodedData->PCMAudio[0]
644           Иначе
646             Объявляет — float SampleA = DecodedData->PCMAudio[ChannelAIndex];
647             Объявляет — float SampleB = DecodedData->PCMAudio[ChannelBIndex];
648             Записывает в DecodedSampleDataNext значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
650           Записывает в ReadFrameAlpha значение 1.0f + ReadFrameOffset
651           Вызывает check(ReadFrameAlpha >= 0.0f && ReadFrameAlpha <= 1.0f)
653         Иначе
655           Объявляет — int32 PrevDataReadIndex = (int32)ReadFrameOffset;
656           Объявляет — int32 NextDataReadIndex = PrevDataReadIndex + 1;
659           Если (NextDataReadIndex >= DecodedData->NumFramesInChunk)
661             Выходит из ближайшего цикла или switch — break;
664           Записывает в ReadFrameAlpha значение ReadFrameOffset - (float)PrevDataReadIndex
666           Если (SourceFileNumChannels == 1)
668             Записывает в DecodedSampleDataPrev значение DecodedData->PCMAudio[PrevDataReadIndex]
669             Записывает в DecodedSampleDataNext значение DecodedData->PCMAudio[NextDataReadIndex]
671           Иначе
673             Объявляет — int32 SampleReadIndex = PrevDataReadIndex * SourceFileNumChannels;
674             Объявляет — float SampleA = DecodedData->PCMAudio[SampleReadIndex + ChannelAIndex];
675             Объявляет — float SampleB = DecodedData->PCMAudio[SampleReadIndex + ChannelBIndex];
677             Записывает в DecodedSampleDataPrev значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
679             Записывает в SampleReadIndex значение NextDataReadIndex * SourceFileNumChannels
680             Записывает в SampleA значение DecodedData->PCMAudio[SampleReadIndex + ChannelAIndex]
681             Записывает в SampleB значение DecodedData->PCMAudio[SampleReadIndex + ChannelBIndex]
683             Записывает в DecodedSampleDataNext значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
688       Иначе
691         Если (((int32)ReadFrameOffset + 1) >= DecodedData->NumFramesInChunk)
694           Записывает в DecodedSampleDataPrev значение Grain.PrevASampleValue
695           Если (SourceFileNumChannels == 1)
697             Записывает в DecodedSampleDataNext значение DecodedData->PCMAudio.Last()
699           Иначе
701             Объявляет — int32 SampleReadIndex = (DecodedData->NumFramesInChunk - 1) * SourceFileNumChannels;
702             Объявляет — float SampleA = DecodedData->PCMAudio[SampleReadIndex + ChannelAIndex];
703             Объявляет — float SampleB = DecodedData->PCMAudio[SampleReadIndex + ChannelBIndex];
704             Записывает в DecodedSampleDataNext значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
707           Объявляет — float Delta = FMath::Clamp((float)DecodedData->NumFramesInChunk - ReadFrameOffset, 0.0f, 1.0f);
708           Записывает в ReadFrameAlpha значение 1.0f - Delta
710         Иначе
712           Объявляет — int32 NextDataReadIndex = (int32)ReadFrameOffset;
713           Объявляет — int32 PrevDataReadIndex = NextDataReadIndex + 1;
715           Записывает в ReadFrameAlpha значение (float)PrevDataReadIndex - ReadFrameOffset
717           Если (SourceFileNumChannels == 1)
719             Записывает в DecodedSampleDataPrev значение DecodedData->PCMAudio[PrevDataReadIndex]
720             Записывает в DecodedSampleDataNext значение DecodedData->PCMAudio[NextDataReadIndex]
722           Иначе
724             Объявляет — int32 SampleReadIndex = PrevDataReadIndex * SourceFileNumChannels;
725             Объявляет — float SampleA = DecodedData->PCMAudio[SampleReadIndex + ChannelAIndex];
726             Объявляет — float SampleB = DecodedData->PCMAudio[SampleReadIndex + ChannelBIndex];
728             Записывает в DecodedSampleDataPrev значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
730             Записывает в SampleReadIndex значение NextDataReadIndex * SourceFileNumChannels
731             Записывает в SampleA значение DecodedData->PCMAudio[SampleReadIndex + ChannelAIndex]
732             Записывает в SampleB значение DecodedData->PCMAudio[SampleReadIndex + ChannelBIndex]
734             Записывает в DecodedSampleDataNext значение FMath::Lerp(SampleA, SampleB, ChannelAlpha)
740       Записывает в Grain.PrevASampleValue значение DecodedSampleDataPrev
742       Объявляет — float SampleValue = FMath::Lerp(DecodedSampleDataPrev, DecodedSampleDataNext, ReadFrameAlpha);
744       Обновляет SampleValue операцией *= с GrainAmplitude
747       Записывает в MonoGrainBuffer[GrainWriteIndex++] значение SampleValue
749       Операция — Grain.CurrentRenderedFramesCount++
750       Операция — NumFramesToRenderForBlock--
752       Обновляет Grain.CurrentReadFrame операцией += с Grain.CurrentPlaybackRate
753       Записывает в bGrainFinished значение (Grain.CurrentRenderedFramesCount >= Grain.GrainDurationFrames)
756       Если (!bGrainFinished && Grain.CurrentReadFrame < (float)DecodedData->FrameStart)
758         Выходит из ближайшего цикла или switch — break;
765   Объявляет — TArrayView<float> MonoGrainBufferView = TArrayView<float>(MonoGrainBuffer);
768   Если (Grain.PreviousVolume < 0.0f)
770     Записывает в Grain.PreviousVolume значение Grain.CurrentVolume
773   Если (FMath::IsNearlyEqual(Grain.PreviousVolume, Grain.CurrentVolume))
775     Вызывает Audio::ArrayMultiplyByConstantInPlace(MonoGrainBufferView, Grain.CurrentVolume)
777   Иначе
779     Вызывает Audio::ArrayFade(MonoGrainBufferView, Grain.PreviousVolume, Grain.CurrentVolume)
780     Записывает в Grain.PreviousVolume значение Grain.CurrentVolume
783   Вызывает MixMonoGrainToOutput(MonoGrainBufferView, Grain)
786   Если (bGrainFinished)
788     Операция — DecodedChunks[Grain.DecodedDataChunkIndex].NumGrainsUsingChunk--
789     Вызывает check(DecodedChunks[Grain.DecodedDataChunkIndex].NumGrainsUsingChunk >= 0)
790     Вызывает ActiveGrains.RemoveAtSwap(GrainIndex, EAllowShrinking::No)
```

<a id="sym-269192"></a>

## Metasound::FGranulatorOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 795 · function

```
void Metasound::FGranulatorOperator::Execute()
```

AST · строки 795–884

```
798 Вызывает OutputAudio->Zero()
800 Объявляет — const TArray<int32>& SpawnTriggerFrames = SpawnGrainTrigger->GetTriggeredFrames();
801 Объявляет — const TArray<int32>& StopTriggerFrames = StopTrigger->GetTriggeredFrames();
803 Объявляет — int32 LastStartTriggerFrame = SpawnTriggerFrames.Num() > 0 ? SpawnTriggerFrames.Last() : INDEX_NONE;
804 Объявляет — int32 LastStopTriggerFrame = StopTriggerFrames.Num() > 0 ? StopTriggerFrames.Last() : INDEX_NONE;
809 Если (!bPlaying && LastStartTriggerFrame >= 0)
812   Если (LastStopTriggerFrame == INDEX_NONE || LastStopTriggerFrame < LastStartTriggerFrame)
814     Записывает в bPlaying значение Initialize()
819 Если (!bPlaying)
821   Завершает вызов без значения
825 Если (SpawnTriggerFrames.Num() > 0)
828   Объявляет — float WrappedLocation = FMath::Fmod(*GrainLocationX, 1.0f);
829   Если (WrappedLocation < 0.0f)
831     Обновляет WrappedLocation операцией += с 1.0f
833   Объявляет — float WrappedSeekTimeSeconds = WrappedLocation * SourceFileDurationSeconds;
835   Объявляет — float ClampedGrainDurationSeconds = 0.001f * FMath::Clamp(*GrainDuration, 0.0f, 2000.0f);
836   Объявляет — int32 ClampedGrainDurationFrames = (int32) (ClampedGrainDurationSeconds * Settings.GetSampleRate());
837   Записывает в ClampedGrainDurationFrames значение FMath::Max(ClampedGrainDurationFrames, 50)
839   Объявляет — float ClampedPlaybackRate = *GrainPlaybackRate;
840   Если (FMath::IsNearlyZero(ClampedPlaybackRate))
842     Записывает в ClampedPlaybackRate значение KINDA_SMALL_NUMBER
845   Объявляет — float ClampedVolume = FMath::Clamp(*GrainVolume, -4.0f, 4.0f);
847   Объявляет — float WrappedPan = FMath::Fmod(*GrainPan, 2.0f);
848   Если (WrappedPan < 0.0f)
850     Обновляет WrappedPan операцией += с 2.0f
853   Объявляет — float ClampedChannelY = FMath::Clamp(*GrainChannelY, 0.0f, 1.0f);
855   Записывает в GranularEnvelopeType значение OperatorData->GranularEnvelope
857   Объявляет — FSpawnGrainData NewGrainSpawnData;
858   Записывает в NewGrainSpawnData.LocationTimeSeconds значение WrappedSeekTimeSeconds
859   Записывает в NewGrainSpawnData.LocationChannelFraction значение ClampedChannelY
860   Записывает в NewGrainSpawnData.DurationFrames значение ClampedGrainDurationFrames
861   Записывает в NewGrainSpawnData.PlaybackRate значение ClampedPlaybackRate
862   Записывает в NewGrainSpawnData.Volume значение ClampedVolume
863   Записывает в NewGrainSpawnData.Pan значение WrappedPan
864   Записывает в NewGrainSpawnData.Envelope значение GranularEnvelopeType
867   Объявляет — int32 FirstStopTrigger = StopTriggerFrames.Num() > 0 ? StopTriggerFrames[0] : Settings.GetNumFramesPerBlock();
868   Цикл — for (int32 i = 0; i < SpawnTriggerFrames.Num(); ++i)
870     Если (SpawnTriggerFrames[i] >= FirstStopTrigger)
872       Выходит из ближайшего цикла или switch — break;
875     Записывает в NewGrainSpawnData.StartFrameOffset значение SpawnTriggerFrames[i]
876     Вызывает SpawnGrain(NewGrainSpawnData)
881 Вызывает OutputAudio->Zero()
883 Вызывает RenderActiveGrains(Settings.GetNumFramesPerBlock())
```

<a id="sym-269193"></a>

## Metasound::FGranulatorOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 886 · function

```
FNodeClassMetadata Metasound::FGranulatorOperator::GetNodeInfo()
```

AST · строки 886–901

```
888 Объявляет — using namespace GranulatorPrivate;
889 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "GranulatorOperator", "" }, 1, // Major version 0, // Minor version LOCTEXT("GranulatorNodeName", "Granulator"), LOCTEXT("GranulatorNodeNameDescription", "A Node that granulates an input sound wave asset."), TEXT("UE"), // Author LOCTEXT("ExampleGranulatorPromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing MakeInterface(TEXT("Cat:Stereo1Dot0")), {} }
```

<a id="sym-269194"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 949 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FGranulatorNode,FMetaSoundGranulatorNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269195"></a>

## UMetaSoundGranulatorNodeOptionsHelper::GetSoundFileFormatChannelOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 952 · function

```
TArray<FPropertyTextFName> UMetaSoundGranulatorNodeOptionsHelper::GetSoundFileFormatChannelOptions()
```

AST · строки 952–976

```
956 Объявляет — static const TArray<FName> InternalFormats { TEXT("Cat:Mono1Dot0"), TEXT("Cat:Stereo2Dot0"), TEXT("Cat:Surround5Dot1"), TEXT("Cat:Surround7Dot1"), };
963 Объявляет — const TArray<TSharedRef<const Audio::FChannelTypeFamily>> AllFormats = Audio::GetChannelRegistry().GetAllChannelFormats();
964 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
965 Перебор — for (const TSharedRef<const Audio::FChannelTypeFamily>& Format : AllFormats)
967   Если (const Audio::FDiscreteChannelTypeFamily* Discrete = Format->Cast<Audio::FDiscreteChannelTypeFamily>())
969     Если (InternalFormats.Contains(Discrete->GetName()))
971       Вызывает FormatsOptions.Emplace(Format->GetName(), FText::FromString(Format->GetFriendlyName()))
975 Возвращает FormatsOptions
```

<a id="sym-269196"></a>

## FMetaSoundGranulatorNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 978 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundGranulatorNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 978–981

```
980 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(Metasound::FGranulatorOperator::MakeInterface(this->OutputAudioTypeName)))
```

<a id="sym-269197"></a>

## FMetaSoundGranulatorNodeConfiguration::FMetaSoundGranulatorNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 983 · function

```
FMetaSoundGranulatorNodeConfiguration::FMetaSoundGranulatorNodeConfiguration()
```

AST · строки 983–986

```
984 Инициализирует — : OperatorData(MakeShared<Metasound::GranulatorPrivate::FGranulatorOperatorData>(OutputAudioTypeName, GranularEnvelope))
985 Пустое тело функции.
```

<a id="sym-269198"></a>

## FMetaSoundGranulatorNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundGranulatorNode.cpp, строка 989 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundGranulatorNodeConfiguration::GetOperatorData() const
```

AST · строки 989–994

```
991 Записывает в OperatorData->OutputAudioTypeName значение OutputAudioTypeName
992 Записывает в OperatorData->GranularEnvelope значение GranularEnvelope
993 Возвращает OperatorData
```

<a id="sym-269199"></a>

## Metasound::Experimental::MappingFunctionNodePrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 31 · function

```
FVertexInterface Metasound::Experimental::MappingFunctionNodePrivate::GetVertexInterface()
```

AST · строки 31–48

```
33 Объявляет — FInputVertexInterface InputInterface;
34 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InputValue), 0.0f})
35 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InMin), 0.0f})
36 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InMax), 1.0f})
37 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InOutMin), 0.0f})
38 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InOutMax), 1.0f})
40 Объявляет — FOutputVertexInterface OutputInterface;
41 Вызывает OutputInterface.Add(TOutputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(OutputFloat)})
43 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269200"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::FMappingFunctionNodeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 56 · function

```
Metasound::Experimental::FMappingFunctionNodeOperator::FMappingFunctionNodeOperator(const TSharedPtr<const FMappingFunctionNodeOperatorData> & InOperatorData,const FBuildOperatorParams & InParams)
```

AST · строки 56–65

```
57 Инициализирует — : OperatorData(InOperatorData) , InMin(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MappingFunctionNodePrivate::InMinName, InParams.OperatorSettings)) , InMax(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MappingFunctionNodePrivate::InMaxName, InParams.OperatorSettings)) , InOutMin(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MappingFunctionNodePrivate::InOutMinName, InParams.OperatorSettings)) , InOutMax(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MappingFunctionNodePrivate::InOutMaxName, InParams.OperatorSettings)) , InputValue(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MappingFunctionNodePrivate::InputValueName, InParams.OperatorSettings)) , OutputValue(TDataWriteReferenceFactory<float>::CreateExplicitArgs(InParams.OperatorSettings))
64 Пустое тело функции.
```

<a id="sym-269201"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 67 · function

```
void Metasound::Experimental::FMappingFunctionNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 67–76

```
69 Объявляет — using namespace MappingFunctionNodePrivate;
71 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), InputValue)
72 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InMin), InMin)
73 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InMax), InMax)
74 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InOutMin), InOutMin)
75 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InOutMax), InOutMax)
```

<a id="sym-269202"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 78 · function

```
void Metasound::Experimental::FMappingFunctionNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 78–82

```
80 Объявляет — using namespace MappingFunctionNodePrivate;
81 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputFloat), OutputValue)
```

<a id="sym-269203"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 84 · function

```
void Metasound::Experimental::FMappingFunctionNodeOperator::Execute()
```

AST · строки 84–121

```
86 Если (!OperatorData.IsValid())
88   Завершает вызов без значения
91 Объявляет — const FRuntimeFloatCurve& Curve = OperatorData->MappingFunction;
92 Объявляет — const FRichCurve& RichCurve = *Curve.GetRichCurveConst();
93 Если (!RichCurve.GetNumKeys())
95   Завершает вызов без значения
98 Объявляет — float MinFuncTime = 0.0f;
99 Объявляет — float MaxFuncTime = 0.0f;
100 Объявляет — float MinFuncValue = 0.0f;
101 Объявляет — float MaxFuncValue = 0.0f;
103 Вызывает RichCurve.GetTimeRange(MinFuncTime, MaxFuncTime)
104 Вызывает RichCurve.GetValueRange(MinFuncValue, MaxFuncValue)
106 Объявляет — float TimeInputVal = 0.0f;
107 Если (OperatorData->bWrapInputs)
109   Записывает в TimeInputVal значение FMath::Wrap(*InputValue, *InMin, *InMax)
111 Иначе
113   Записывает в TimeInputVal значение FMath::Clamp(*InputValue, *InMin, *InMax)
116 Объявляет — float TimeInputMapped = FMath::GetMappedRangeValueClamped(FVector2D{ *InMin, *InMax}, FVector2D{ MinFuncTime, MaxFuncTime }, TimeInputVal);
117 Объявляет — float OutputVal = RichCurve.Eval(TimeInputMapped);
118 Объявляет — float OutputValMapped = FMath::GetMappedRangeValueClamped(FVector2D{ MinFuncValue, MaxFuncValue }, FVector2D{ *InOutMin, *InOutMax}, OutputVal);
120 Записывает в *OutputValue значение OutputValMapped
```

<a id="sym-269204"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 123 · function

```
FNodeClassMetadata Metasound::Experimental::FMappingFunctionNodeOperator::GetNodeInfo()
```

AST · строки 123–138

```
125 Объявляет — using namespace MappingFunctionNodePrivate;
126 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "MappingFunctionOperator", "" }, 1, // Major version 0, // Minor version LOCTEXT("MappingFunctionNodeName", "Mapping Function"), LOCTEXT("MappingFunctionNodeDescription", "A node which maps inputs to outputs using a curve mapping function."), TEXT("UE"), // Author LOCTEXT("MappingFunctionPromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing GetVertexInterface(), {} }
```

<a id="sym-269205"></a>

## Metasound::Experimental::FMappingFunctionNodeOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 140 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FMappingFunctionNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 140–152

```
142 Объявляет — using namespace MappingFunctionNodePrivate;
144 Если (const FMappingFunctionNodeOperatorData* OperatorData = CastOperatorData<const FMappingFunctionNodeOperatorData>(InParams.Node.GetOperatorData().Get()))
147   Объявляет — const TSharedPtr<const FMappingFunctionNodeOperatorData>& OperatorDataSharedPtr = StaticCastSharedPtr<const FMappingFunctionNodeOperatorData>(InParams.Node.GetOperatorData());
148   Возвращает MakeUnique<FMappingFunctionNodeOperator>(OperatorDataSharedPtr, InParams)
151 Возвращает nullptr
```

<a id="sym-269206"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 168 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FMappingFunctionNode,FMetaSoundMappingFunctionNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-269207"></a>

## FMetaSoundMappingFunctionNodeConfiguration::FMetaSoundMappingFunctionNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 171 · function

```
FMetaSoundMappingFunctionNodeConfiguration::FMetaSoundMappingFunctionNodeConfiguration()
```

AST · строки 171–174

```
172 Инициализирует — : OperatorData(MakeShared<Metasound::Experimental::FMappingFunctionNodeOperatorData>(MappingFunction, bWrapInputs))
173 Пустое тело функции.
```

<a id="sym-269208"></a>

## FMetaSoundMappingFunctionNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundMappingFunctionNode.cpp, строка 176 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundMappingFunctionNodeConfiguration::GetOperatorData() const
```

AST · строки 176–181

```
178 Записывает в OperatorData->MappingFunction значение MappingFunction
179 Записывает в OperatorData->bWrapInputs значение bWrapInputs
180 Возвращает OperatorData
```

<a id="sym-269209"></a>

## Metasound::Experimental::TimerNodePrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 27 · function

```
FVertexInterface Metasound::Experimental::TimerNodePrivate::GetVertexInterface()
```

AST · строки 27–42

```
29 Объявляет — FInputVertexInterface InputInterface;
30 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>{METASOUND_GET_PARAM_NAME_AND_METADATA(InStart)})
31 Вызывает InputInterface.Add(TInputDataVertex<FTrigger>{METASOUND_GET_PARAM_NAME_AND_METADATA(InStop)})
32 Вызывает InputInterface.Add(TInputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(InScale), 1.0f})
34 Объявляет — FOutputVertexInterface OutputInterface;
35 Вызывает OutputInterface.Add(TOutputDataVertex<float>{METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTime)})
37 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269210"></a>

## Metasound::Experimental::FTimerNodeOperator::FTimerNodeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 48 · function

```
Metasound::Experimental::FTimerNodeOperator::FTimerNodeOperator(const FBuildOperatorParams & InParams)
```

AST · строки 48–56

```
49 Инициализирует — : InStartTrigger(InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(TimerNodePrivate::InStartName, InParams.OperatorSettings)) , InStopTrigger(InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(TimerNodePrivate::InStopName, InParams.OperatorSettings)) , InScale(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(TimerNodePrivate::InScaleName, InParams.OperatorSettings)) , OutputTime(TDataWriteReferenceFactory<float>::CreateExplicitArgs(InParams.OperatorSettings)) , FramesPerSecond(InParams.OperatorSettings.GetSampleRate()) , FramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock())
55 Пустое тело функции.
```

<a id="sym-269211"></a>

## Metasound::Experimental::FTimerNodeOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 58 · function

```
void Metasound::Experimental::FTimerNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 58–65

```
60 Объявляет — using namespace TimerNodePrivate;
62 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InStart), InStartTrigger)
63 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InStop), InStopTrigger)
64 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InScale), InScale)
```

<a id="sym-269212"></a>

## Metasound::Experimental::FTimerNodeOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 67 · function

```
void Metasound::Experimental::FTimerNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 67–71

```
69 Объявляет — using namespace TimerNodePrivate;
70 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputTime), OutputTime)
```

<a id="sym-269213"></a>

## Metasound::Experimental::FTimerNodeOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 73 · function

```
void Metasound::Experimental::FTimerNodeOperator::Execute()
```

AST · строки 73–126

```
75 Объявляет — float ClampedScale = *InScale;
76 Если (FMath::IsNearlyZero(*InScale, UE_KINDA_SMALL_NUMBER))
78   Записывает в ClampedScale значение UE_KINDA_SMALL_NUMBER
80 Записывает в ScaledFramesPerSecond значение FramesPerSecond / ClampedScale
81 Вызывает check(ScaledFramesPerSecond > 0.0f || ScaledFramesPerSecond < 0.0f)
82 Записывает в *OutputTime значение (float)FramesSinceStart / ScaledFramesPerSecond
85 Объявляет — const TArray<int32>& StartTriggerFrames = InStartTrigger->GetTriggeredFrames();
86 Объявляет — const TArray<int32>& StopTriggerFrames = InStopTrigger->GetTriggeredFrames();
88 Объявляет — int32 LastStartTriggerFrame = StartTriggerFrames.Num() > 0 ? StartTriggerFrames.Last() : INDEX_NONE;
89 Объявляет — int32 LastStopTriggerFrame = StopTriggerFrames.Num() > 0 ? StopTriggerFrames.Last() : INDEX_NONE;
92 Если (LastStartTriggerFrame != INDEX_NONE && LastStopTriggerFrame != INDEX_NONE)
95   Если (LastStopTriggerFrame > LastStartTriggerFrame)
98     Записывает в FramesSinceStart значение LastStopTriggerFrame - LastStartTriggerFrame
99     Записывает в bIsTimerRunning значение false
101   Иначе
104     Записывает в FramesSinceStart значение FramesPerBlock - LastStartTriggerFrame
105     Записывает в bIsTimerRunning значение true
109 Иначе
109   Если (LastStopTriggerFrame != INDEX_NONE)
111     Обновляет FramesSinceStart операцией += с LastStopTriggerFrame
112     Записывает в bIsTimerRunning значение false
115   Иначе
115     Если (LastStartTriggerFrame != INDEX_NONE)
117       Записывает в FramesSinceStart значение FramesPerBlock - LastStartTriggerFrame
118       Записывает в bIsTimerRunning значение true
122     Иначе
122       Если (bIsTimerRunning)
124         Обновляет FramesSinceStart операцией += с FramesPerBlock
```

<a id="sym-269214"></a>

## Metasound::Experimental::FTimerNodeOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 128 · function

```
FNodeClassMetadata Metasound::Experimental::FTimerNodeOperator::GetNodeInfo()
```

AST · строки 128–143

```
130 Объявляет — using namespace TimerNodePrivate;
131 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "TimerNodeOperator", "" }, 1, // Major version 0, // Minor version LOCTEXT("TimerNodeName", "Timer"), LOCTEXT("TimerNodeDescription", "A node which outputs a time value in seconds with optional scaling."), TEXT("UE"), // Author LOCTEXT("TimernodePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing GetVertexInterface(), {} }
```

<a id="sym-269215"></a>

## Metasound::Experimental::FTimerNodeOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 145 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FTimerNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 145–148

```
147 Возвращает MakeUnique<FTimerNodeOperator>(InParams)
```

<a id="sym-269216"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Private/MetasoundTimerNode.cpp, строка 165 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE(FTimerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-269217"></a>

## Audio::TCatProxyView::TCatProxyView

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 72 · function

```
Audio::TCatProxyView::TCatProxyView(EPrivateToken)
```

AST · строки 72–76

```
73 Инициализирует — : IProxyData(TType::GetAudioProxyTypeName())
75 Операция — static_assert(TType::bWasAudioProxyClassImplemented, "Include IMPL_AUDIOPROXY_CLASS in your TCatProxyView subclass.");
```

<a id="sym-269218"></a>

## Audio::TCatProxyView::TCatProxyView

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 78 · function

```
Audio::TCatProxyView::TCatProxyView(EPrivateToken,TData && InData)
```

AST · строки 78–83

```
79 Инициализирует — : IProxyData(TType::GetAudioProxyTypeName()) , Data(MoveTemp(InData))
82 Операция — static_assert(TType::bWasAudioProxyClassImplemented, "Include IMPL_AUDIOPROXY_CLASS in your TCatProxyView subclass.");
```

<a id="sym-269219"></a>

## Audio::TCatProxyView::~TCatProxyView

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 85 · function

```
Audio::TCatProxyView::~TCatProxyView()
```

AST · строки 85–94

```
92 Вызывает NextPtr.store(nullptr, std::memory_order_relaxed)
93 Вызывает NextSharedPtr.Reset()
```

<a id="sym-269220"></a>

## Audio::TCatProxyView::QueryInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 101 · function

```
void * Audio::TCatProxyView::QueryInterface(const FName InterfaceId)
```

AST · строки 101–108

```
103 Если (InterfaceId == TType::GetAudioProxyTypeName())
105   Возвращает this
107 Возвращает IProxyData::QueryInterface(InterfaceId)
```

<a id="sym-269221"></a>

## Audio::TCatProxyView::Create

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 111 · function

```
TSharedRef<TType> Audio::TCatProxyView::Create(TData && InData)
```

AST · строки 111–114

```
113 Возвращает MakeShared<TType>(EPrivateToken(), MoveTemp(InData))
```

<a id="sym-269222"></a>

## Audio::TCatProxyView::New

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 132 · function

```
TSharedRef<TType> Audio::TCatProxyView::New(TData && InData)
```

AST · строки 132–153

```
134 Объявляет — TSharedRef<TType> NewProxy = MakeShared<TType>(EPrivateToken(), MoveTemp(InData));
135 Объявляет — TCatProxyView* NewPtr = &NewProxy.Get();
136 Объявляет — TCatProxyView* LatestPtr = this;
139 Цикл с условием — while (TCatProxyView* NextRaw = LatestPtr->NextPtr.load(std::memory_order_acquire))
141   Записывает в LatestPtr значение NextRaw
146 Записывает в LatestPtr->NextSharedPtr значение NewProxy.ToSharedPtr()
147 Объявляет — TCatProxyView* NullPtr = nullptr;
148 Объявляет — const bool bPublished = LatestPtr->NextPtr.compare_exchange_strong( NullPtr, NewPtr, std::memory_order_release, std::memory_order_acquire);
151 Вызывает check(bPublished)
152 Возвращает NewProxy
```

<a id="sym-269223"></a>

## Audio::TCatProxyView::IsLatest

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 155 · function

```
bool Audio::TCatProxyView::IsLatest() const
```

AST · строки 155–158

```
157 Возвращает NextPtr.load(std::memory_order_acquire) == nullptr
```

<a id="sym-269224"></a>

## Audio::TCatProxyView::GetLatest

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 160 · function

```
TSharedRef<const TType> Audio::TCatProxyView::GetLatest() const
```

AST · строки 160–168

```
162 Объявляет — const TCatProxyView* LatestPtr = this;
163 Цикл с условием — while (TCatProxyView* NextRaw = LatestPtr->NextPtr.load(std::memory_order_acquire))
165   Записывает в LatestPtr значение NextRaw
167 Возвращает StaticCastSharedRef<const TType>(LatestPtr->AsShared())
```

<a id="sym-269225"></a>

## Audio::TCatProxyView::GetData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 170 · function

```
const TData & Audio::TCatProxyView::GetData() const
```

Границы Ctags · строки 170–170

```
170 Возвращает Data
```

<a id="sym-269226"></a>

## Audio::TCatProxyView::GetData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatAudioProxyView.h, строка 171 · function

```
TData & Audio::TCatProxyView::GetData()
```

Границы Ctags · строки 171–171

```
171 Возвращает Data
```

<a id="sym-269227"></a>

## FCatSoundWaveContainerEntry::FCatSoundWaveContainerEntry

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 36 · prototype

```
FCatSoundWaveContainerEntry::FCatSoundWaveContainerEntry()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269228"></a>

## FCatSoundWaveContainerEntry::FCatSoundWaveContainerEntry

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 38 · function

```
FCatSoundWaveContainerEntry::FCatSoundWaveContainerEntry(USoundWave * InSoundWave)
```

AST · строки 38–41

```
39 Инициализирует — : SoundWave(InSoundWave)
40 Пустое тело функции.
```

<a id="sym-269229"></a>

## UCatSoundWaveContainer::PostEditChangeChainProperty

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 59 · prototype

```
UE_API void UCatSoundWaveContainer::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0270.md#sym-269094)

<a id="sym-269230"></a>

## UCatSoundWaveContainer::CreateProxyData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 62 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UCatSoundWaveContainer::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0270.md#sym-269095)

<a id="sym-269231"></a>

## UCatSoundWaveContainer::RebuildProxy

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 69 · prototype

```
UE_API void UCatSoundWaveContainer::RebuildProxy()
```

[Разбор связанной реализации](symbols-0270.md#sym-269096)

Комментарий исходника

```
Publish the current container state onto the proxy chain. Callable from code
constructing a container in-memory (e.g. the test harness) so audio-thread
consumers see the contents without waiting for an editor property change.
```

<a id="sym-269232"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 84 · prototype

```
FCatSoundWaveContainerData::FCatSoundWaveContainerData()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269233"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 85 · prototype

```
FCatSoundWaveContainerData::FCatSoundWaveContainerData(const FCatSoundWaveContainerData & Other)
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269234"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 86 · prototype

```
FCatSoundWaveContainerData::FCatSoundWaveContainerData(FCatSoundWaveContainerData && Other)
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269235"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 88 · prototype

```
UE_API FCatSoundWaveContainerData::FCatSoundWaveContainerData(const Audio::FProxyDataInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0270.md#sym-269097)

<a id="sym-269236"></a>

## FCatSoundWaveContainerData::FCatSoundWaveContainerData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 89 · prototype

```
UE_API FCatSoundWaveContainerData::FCatSoundWaveContainerData(const Audio::FProxyDataInitParams & InInitParams,const UCatSoundWaveContainer & SoundWaveContainer)
```

[Разбор связанной реализации](symbols-0270.md#sym-269098)

<a id="sym-269237"></a>

## FCatSoundWaveContainerData::Update

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 91 · prototype

```
UE_API void FCatSoundWaveContainerData::Update(const UCatSoundWaveContainer & SoundWaveContainer)
```

[Разбор связанной реализации](symbols-0270.md#sym-269099)

<a id="sym-269238"></a>

## FCatSoundWaveContainerData::FEntry::FEntry

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 95 · prototype

```
FCatSoundWaveContainerData::FEntry::FEntry()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269239"></a>

## FCatSoundWaveContainerData::FEntry::FEntry

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 96 · prototype

```
UE_API FCatSoundWaveContainerData::FEntry::FEntry(const Audio::FProxyDataInitParams & InInitParams,const FCatSoundWaveContainerEntry & Entry)
```

[Разбор связанной реализации](symbols-0270.md#sym-269101)

<a id="sym-269240"></a>

## FCatSoundWaveContainerData::GetContainedWaveProxies

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 103 · prototype

```
UE_API TArray<FSoundWaveProxyPtr> FCatSoundWaveContainerData::GetContainedWaveProxies() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269100)

Комментарий исходника

```
Audio::ISoundWaveContainer.
```

<a id="sym-269241"></a>

## FCatSoundWaveContainerProxy::GetAudioProxyTypeName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 119 · function

```
FName FCatSoundWaveContainerProxy::GetAudioProxyTypeName()
```

AST · строки 119–123

```
121 Объявляет — static FName MyClassName = TEXT("FCatSoundWaveContainerProxy");
122 Возвращает MyClassName
```

<a id="sym-269242"></a>

## FCatSoundWaveContainerProxy::GetInterfaceId

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 124 · function

```
FName FCatSoundWaveContainerProxy::GetInterfaceId()
```

Возвращает результат GetAudioProxyTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GetAudioProxyTypeName()
```

<a id="sym-269243"></a>

## FCatSoundWaveContainerProxy::QueryInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainer.h, строка 127 · function

```
void * FCatSoundWaveContainerProxy::QueryInterface(const FName InInterfaceId)
```

AST · строки 127–138

```
129 Если (InInterfaceId == GetAudioProxyTypeName())
131   Возвращает this
133 Если (InInterfaceId == Audio::ISoundWaveContainer::GetInterfaceId())
135   Возвращает static_cast<Audio::ISoundWaveContainer*>(&Data)
137 Возвращает IProxyData::QueryInterface(InInterfaceId)
```

<a id="sym-269244"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 24 · prototype

```
MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269245"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 25 · prototype

```
MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset(const FSoundWaveContainerAsset &)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269246"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::operator =

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 26 · prototype

```
FSoundWaveContainerAsset & MetasoundCatExperimental::FSoundWaveContainerAsset::operator =(const FSoundWaveContainerAsset &)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-269247"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 28 · prototype

```
UE_API MetasoundCatExperimental::FSoundWaveContainerAsset::FSoundWaveContainerAsset(const TSharedPtr<Audio::IProxyData> & InData)
```

[Разбор связанной реализации](symbols-0270.md#sym-269102)

<a id="sym-269248"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::GetLatest

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 31 · prototype

```
UE_API TSharedPtr<const FCatSoundWaveContainerProxy> MetasoundCatExperimental::FSoundWaveContainerAsset::GetLatest() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269103)

Комментарий исходника

```
Walk to the latest-published proxy and cache it; safe to call every block.
```

<a id="sym-269249"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::SetProxy

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 33 · function

```
void MetasoundCatExperimental::FSoundWaveContainerAsset::SetProxy(TSharedPtr<const FCatSoundWaveContainerProxy> InProxy)
```

Выполняет присваивание Proxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Proxy значение InProxy
```

<a id="sym-269250"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::GetProxy

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 38 · function

```
TSharedPtr<const FCatSoundWaveContainerProxy> MetasoundCatExperimental::FSoundWaveContainerAsset::GetProxy() const
```

AST · строки 38–38

```
38 Возвращает Proxy
```

<a id="sym-269251"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::IsValid

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 40 · function

```
bool MetasoundCatExperimental::FSoundWaveContainerAsset::IsValid() const
```

Возвращает результат Proxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает Proxy.IsValid()
```

<a id="sym-269252"></a>

## MetasoundCatExperimental::FSoundWaveContainerAsset::operator ->

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/CatSoundWaveContainerAsset.h, строка 42 · function

```
const FCatSoundWaveContainerProxy * MetasoundCatExperimental::FSoundWaveContainerAsset::operator ->() const
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Proxy.Get()
```

<a id="sym-269253"></a>

## FMetasoundCatWavePlayerNodeConfiguration::FMetasoundCatWavePlayerNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundCatWavePlayerNode.h, строка 68 · prototype

```
FMetasoundCatWavePlayerNodeConfiguration::FMetasoundCatWavePlayerNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269134)

<a id="sym-269254"></a>

## FMetasoundCatWavePlayerNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundCatWavePlayerNode.h, строка 88 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetasoundCatWavePlayerNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269135)

<a id="sym-269255"></a>

## FMetasoundCatWavePlayerNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundCatWavePlayerNode.h, строка 89 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetasoundCatWavePlayerNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269136)

<a id="sym-269256"></a>

## UMetaSoundGranulatorNodeOptionsHelper::GetSoundFileFormatChannelOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundGranulatorNode.h, строка 18 · prototype

```
TArray<FPropertyTextFName> UMetaSoundGranulatorNodeOptionsHelper::GetSoundFileFormatChannelOptions()
```

[Разбор связанной реализации](symbols-0270.md#sym-269195)

<a id="sym-269257"></a>

## Metasound::GranulatorPrivate::FGranulatorOperatorData::FGranulatorOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundGranulatorNode.h, строка 42 · function

```
Metasound::GranulatorPrivate::FGranulatorOperatorData::FGranulatorOperatorData(const FName & InOutputAudioTypeName,const EGranularEnvelope & InGranularEnvelope)
```

AST · строки 42–46

```
43 Инициализирует — : OutputAudioTypeName(InOutputAudioTypeName) , GranularEnvelope(InGranularEnvelope)
45 Пустое тело функции.
```

<a id="sym-269258"></a>

## FMetaSoundGranulatorNodeConfiguration::FMetaSoundGranulatorNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundGranulatorNode.h, строка 58 · prototype

```
FMetaSoundGranulatorNodeConfiguration::FMetaSoundGranulatorNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269197)

<a id="sym-269259"></a>

## FMetaSoundGranulatorNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundGranulatorNode.h, строка 69 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundGranulatorNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269196)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269260"></a>

## FMetaSoundGranulatorNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundGranulatorNode.h, строка 72 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundGranulatorNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269198)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269261"></a>

## Metasound::Experimental::FMappingFunctionNodeOperatorData::FMappingFunctionNodeOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundMappingFunctionNode.h, строка 19 · function

```
Metasound::Experimental::FMappingFunctionNodeOperatorData::FMappingFunctionNodeOperatorData(const FRuntimeFloatCurve & InMappingFunction,bool bInWrapInputs)
```

AST · строки 19–23

```
20 Инициализирует — : MappingFunction(InMappingFunction) , bWrapInputs(bInWrapInputs)
22 Пустое тело функции.
```

<a id="sym-269262"></a>

## FMetaSoundMappingFunctionNodeConfiguration::FMetaSoundMappingFunctionNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundMappingFunctionNode.h, строка 35 · prototype

```
FMetaSoundMappingFunctionNodeConfiguration::FMetaSoundMappingFunctionNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269207)

<a id="sym-269263"></a>

## FMetaSoundMappingFunctionNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalEngineRuntime/Public/MetasoundMappingFunctionNode.h, строка 45 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundMappingFunctionNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269208)

<a id="sym-269264"></a>

## Metasound::CatBreakNodePrivate::GetOutputPinName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 25 · function

```
FName Metasound::CatBreakNodePrivate::GetOutputPinName(const int32 InIndex,const Audio::FChannelTypeFamily & InFormat)
```

AST · строки 25–33

```
27 Если (TOptional<Audio::FChannelTypeFamily::FChannelName> Names = InFormat.GetChannelName(InIndex); Names.IsSet())
29   Возвращает Names->Name
31 Объявляет — const FName Output(TEXT("Output"), InIndex);
32 Возвращает Output
```

<a id="sym-269265"></a>

## Metasound::CatBreakNodePrivate::MakeOutputDataVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 36 · function

```
FOutputDataVertex Metasound::CatBreakNodePrivate::MakeOutputDataVertex(const FName InName,const FString & InFriendlyName)
```

AST · строки 36–56

```
38 Объявляет — const FText DisplayName = METASOUND_LOCTEXT_FORMAT( "DisplayName_{0}", "{0}", FText::FromName(InName));
41 Объявляет — const FText Tooltip = METASOUND_LOCTEXT_FORMAT( "Tooltip_{0}", "Channel {0}", FText::FromString(InFriendlyName));
44 Возвращает FOutputDataVertex { InName, GetMetasoundDataTypeName<FAudioBuffer>(), FDataVertexMetadata { .Description = Tooltip, .DisplayName = DisplayName, .bIsAdvancedDisplay = false }, EVertexAccessType::Reference }
```

<a id="sym-269266"></a>

## Metasound::CatBreakNodePrivate::MakeClassInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 59 · function

```
FVertexInterface Metasound::CatBreakNodePrivate::MakeClassInterface(const FName Format)
```

AST · строки 59–88

```
61 Объявляет — const Audio::FChannelTypeFamily* Found = Audio::GetChannelRegistry().FindConcreteChannel(Format);
62 Если (!Found)
64   Возвращает {}
66 Объявляет — const int32 NumChannels = Found->NumChannels();
68 Объявляет — FInputVertexInterface InputInterface;
69 Вызывает InputInterface.Add(FInputDataVertex(METASOUND_GET_PARAM_NAME(InputFromCat), Format, METASOUND_GET_PARAM_METADATA(InputFromCat), EVertexAccessType::Reference))
71 Объявляет — FOutputVertexInterface OutputInterface;
72 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex )
74   Если (TOptional<Audio::FChannelTypeFamily::FChannelName> Name = Found->GetChannelName(ChannelIndex); Name.IsSet())
76     Вызывает OutputInterface.Add(MakeOutputDataVertex(Name->Name, Name->FriendlyName))
78   Иначе
80     Объявляет — const FName ChannelName(TEXT("Output"), ChannelIndex);
81     Вызывает OutputInterface.Add(MakeOutputDataVertex(ChannelName, FString::Printf(TEXT("Channel %d"), ChannelIndex)))
84 Возвращает { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269267"></a>

## Metasound::CatBreakNodePrivate::FCatBreakOperatorData::FCatBreakOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 97 · function

```
Metasound::CatBreakNodePrivate::FCatBreakOperatorData::FCatBreakOperatorData(const FName & InToTypeName,const Audio::EChannelTranscodeMethod InMethod,const Audio::EChannelMapMonoUpmixMethod InMixMethod)
```

AST · строки 97–100

```
98 Инициализирует — : ToTypeName(InToTypeName) , TranscodeMethod(InMethod)
100 Пустое тело функции.
```

<a id="sym-269268"></a>

## Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetToType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 101 · function

```
const FName & Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetToType() const
```

Границы Ctags · строки 101–104

```
103 Возвращает ToTypeName
```

<a id="sym-269269"></a>

## Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetTranscodeMethod

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 105 · function

```
Audio::EChannelTranscodeMethod Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetTranscodeMethod() const
```

AST · строки 105–108

```
107 Возвращает TranscodeMethod
```

<a id="sym-269270"></a>

## Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetMixMethod

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 109 · function

```
Audio::EChannelMapMonoUpmixMethod Metasound::CatBreakNodePrivate::FCatBreakOperatorData::GetMixMethod() const
```

AST · строки 109–112

```
111 Возвращает MixMethod
```

<a id="sym-269271"></a>

## Metasound::CatBreakNodePrivate::MakeMultiMonoPointersFromBufferArray

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 123 · function

```
Audio::TStackArrayOfPointers<float> Metasound::CatBreakNodePrivate::MakeMultiMonoPointersFromBufferArray(const TArray<TDataWriteReference<FAudioBuffer>> & InArrayOfCat)
```

AST · строки 123–132

```
125 Объявляет — Audio::TStackArrayOfPointers<float> Result;
126 Вызывает Result.SetNum(InArrayOfCat.Num())
127 Цикл — for (int32 i = 0; i < InArrayOfCat.Num(); ++i)
129   Записывает в Result[i] значение InArrayOfCat[i]->GetData()
131 Возвращает Result
```

<a id="sym-269272"></a>

## Metasound::FCatBreakOperator::FCatBreakOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 139 · function

```
Metasound::FCatBreakOperator::FCatBreakOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InInputCat,TArray<TDataWriteReference<FAudioBuffer>> && InOutputVerticies,FTranscoder && InTranscoder,const FName InFormat)
```

AST · строки 139–146

```
141 Инициализирует — : InputCat(MoveTemp(InInputCat)) , OutputAudioVertices(MoveTemp(InOutputVerticies)) , Settings(InParams.OperatorSettings) , Transcoder(InTranscoder) , Format(InFormat)
146 Пустое тело функции.
```

<a id="sym-269273"></a>

## Metasound::FCatBreakOperator::~FCatBreakOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 147 · prototype

```
Metasound::FCatBreakOperator::~FCatBreakOperator()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269274"></a>

## Metasound::FCatBreakOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 149 · function

```
TUniquePtr<IOperator> Metasound::FCatBreakOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 149–196

```
151 Объявляет — using namespace CatBreakNodePrivate;
153 Объявляет — const FCatBreakOperatorData* CatBreakData = CastOperatorData<const FCatBreakOperatorData>(InParams.Node.GetOperatorData().Get());
154 Если (!CatBreakData)
156   Возвращает MakeUnique<FNoOpOperator>()
159 Объявляет — const FName OutputFormat = CatBreakData->GetToType();
160 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
161 Объявляет — const Audio::FChannelTypeFamily* ConcreteToType = Audio::GetChannelRegistry().FindConcreteChannel(OutputFormat);
162 Если (!ConcreteToType)
165   Возвращает MakeUnique<FNoOpOperator>()
169 Объявляет — TDataReadReference<FChannelAgnosticType> InputPin = InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(InputFromCat), InParams.OperatorSettings);
173 Объявляет — TArray<TDataWriteReference<FAudioBuffer>> OutputAudioVertices;
174 Цикл — for (int32 i = 0; i < ConcreteToType->NumChannels(); ++i)
176   Вызывает OutputAudioVertices.Emplace(FAudioBufferWriteRef::CreateNew(InParams.OperatorSettings))
181 Объявляет — FTranscoder Transcoder = Audio::FTranscoderResolver::Resolve( InputPin->GetType(), { .ToType = *ConcreteToType, .TranscodeMethod = CatBreakData->GetTranscodeMethod(), .MixMethod = CatBreakData->GetMixMethod(), });
189 Возвращает MakeUnique<FCatBreakOperator>( InParams, MoveTemp(InputPin), MoveTemp(OutputAudioVertices), MoveTemp(Transcoder), ConcreteToType->GetName() )
```

<a id="sym-269275"></a>

## Metasound::FCatBreakOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 198 · function

```
void Metasound::FCatBreakOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 198–202

```
200 Объявляет — using namespace CatBreakNodePrivate;
201 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFromCat),InputCat)
```

<a id="sym-269276"></a>

## Metasound::FCatBreakOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 203 · function

```
void Metasound::FCatBreakOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 203–210

```
205 Объявляет — using namespace CatBreakNodePrivate;
206 Цикл — for (int32 i = 0; i < OutputAudioVertices.Num(); i++)
208   Вызывает InOutVertexData.BindWriteVertex(GetOutputPinName(i, InputCat->GetType()), OutputAudioVertices[i])
```

<a id="sym-269277"></a>

## Metasound::FCatBreakOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 212 · function

```
void Metasound::FCatBreakOperator::Reset(const FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает Execute()
```

<a id="sym-269278"></a>

## Metasound::FCatBreakOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 217 · function

```
void Metasound::FCatBreakOperator::Execute()
```

AST · строки 217–227

```
219 Объявляет — using namespace Audio;
220 Объявляет — using namespace CatBreakNodePrivate;
221 Если (Transcoder)
223   Объявляет — TStackArrayOfPointers<const float> Src = MakeMultiMonoPointersFromView(InputCat->GetRawMultiMono(), Settings.GetNumFramesPerBlock(), InputCat->NumChannels());
224   Объявляет — TStackArrayOfPointers<float> Dst = MakeMultiMonoPointersFromBufferArray(OutputAudioVertices);
225   Вызывает Transcoder(Src, Dst, Settings.GetNumFramesPerBlock() )
```

<a id="sym-269279"></a>

## Metasound::FCatBreakOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 229 · function

```
FNodeClassMetadata Metasound::FCatBreakOperator::GetNodeInfo()
```

AST · строки 229–244

```
231 Объявляет — using namespace CatBreakNodePrivate;
232 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "CatBreakOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("CatBreakNodeName", "CAT Break Node"), METASOUND_LOCTEXT("CatBreakNodeNameDescription", "A Node that Breaks CATs"), TEXT("UE"), // Author METASOUND_LOCTEXT("ExampleConfigurablePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing MakeClassInterface(TEXT("Cat:Stereo2Dot0")), {} }
```

<a id="sym-269280"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 256 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatBreakNode,FMetaSoundCatBreakNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269281"></a>

## FMetaSoundCatBreakNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 260 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatBreakNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 260–265

```
263 Объявляет — using namespace Metasound::CatBreakNodePrivate;
264 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(MakeClassInterface(Format)))
```

<a id="sym-269282"></a>

## FMetaSoundCatBreakNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.cpp, строка 267 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatBreakNodeConfiguration::GetOperatorData() const
```

AST · строки 267–274

```
269 Возвращает MakeShared<Metasound::CatBreakNodePrivate::FCatBreakOperatorData>( Format, static_cast<Audio::EChannelTranscodeMethod>(TranscodeMethod), static_cast<Audio::EChannelMapMonoUpmixMethod>(MixMethod) )
```

<a id="sym-269283"></a>

## FMetaSoundCatBreakNodeConfiguration::FMetaSoundCatBreakNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.h, строка 16 · prototype

```
FMetaSoundCatBreakNodeConfiguration::FMetaSoundCatBreakNodeConfiguration()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269284"></a>

## FMetaSoundCatBreakNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.h, строка 28 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatBreakNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269281)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269285"></a>

## FMetaSoundCatBreakNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatBreakNode.h, строка 31 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatBreakNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269282)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269286"></a>

## Metasound::CatCastingPrivate::FCatCastingOperatorData::FCatCastingOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 35 · function

```
Metasound::CatCastingPrivate::FCatCastingOperatorData::FCatCastingOperatorData(const FName & InToTypeName,Audio::EChannelTranscodeMethod InTranscodeMethod,Audio::EChannelMapMonoUpmixMethod InMixMethod)
```

AST · строки 35–39

```
36 Инициализирует — : ToTypeName(InToTypeName) , TranscodeMethod(InTranscodeMethod) , MixMethod(InMixMethod)
39 Пустое тело функции.
```

<a id="sym-269287"></a>

## Metasound::CatCastingPrivate::FCatCastingOperatorData::GetToType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 40 · function

```
const FName & Metasound::CatCastingPrivate::FCatCastingOperatorData::GetToType() const
```

Границы Ctags · строки 40–43

```
42 Возвращает ToTypeName
```

<a id="sym-269288"></a>

## Metasound::CatCastingPrivate::FCatCastingOperatorData::GetMixMethod

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 44 · function

```
Audio::EChannelMapMonoUpmixMethod Metasound::CatCastingPrivate::FCatCastingOperatorData::GetMixMethod() const
```

AST · строки 44–44

```
44 Возвращает MixMethod
```

<a id="sym-269289"></a>

## Metasound::CatCastingPrivate::FCatCastingOperatorData::GetTranscodeMethod

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 45 · function

```
Audio::EChannelTranscodeMethod Metasound::CatCastingPrivate::FCatCastingOperatorData::GetTranscodeMethod() const
```

AST · строки 45–45

```
45 Возвращает TranscodeMethod
```

<a id="sym-269290"></a>

## Metasound::MakePolyCat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 57 · function

```
TDataWriteReference<FChannelAgnosticType> Metasound::MakePolyCat(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

AST · строки 57–63

```
59 Объявляет — using namespace Frontend;
60 Объявляет — const FLiteral Literal(InDerivedType.ToString());
61 Объявляет — TOptional<FAnyDataReference> Ref = IDataTypeRegistry::Get().CreateDataReference(InDerivedType, EDataReferenceAccessType::Write, Literal, InOpSettings);
62 Возвращает Ref->GetAs<TDataWriteReference<FChannelAgnosticType>>()
```

<a id="sym-269291"></a>

## Metasound::FCatCastingOperator::FCatCastingOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 65 · function

```
Metasound::FCatCastingOperator::FCatCastingOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InInputCat,const CatCastingPrivate::FCatCastingOperatorData & InData,const FName InConcreteName)
```

AST · строки 65–74

```
67 Инициализирует — : InputFrom(MoveTemp(InInputCat)) , ToFormatName(InConcreteName) , OutputCastResult(MakePolyCat(InConcreteName, InParams.OperatorSettings)) , Settings(InParams.OperatorSettings) , TranscodeMethod(InData.GetTranscodeMethod()) , MixMethod(InData.GetMixMethod())
73 Пустое тело функции.
```

<a id="sym-269292"></a>

## Metasound::FCatCastingOperator::GetInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 76 · function

```
FVertexInterface Metasound::FCatCastingOperator::GetInterface(const FName InSrc,const FName InDst)
```

AST · строки 76–102

```
78 Объявляет — using namespace CatCastingPrivate;
81 Объявляет — FInputVertexInterface InputInterface;
82 Вызывает InputInterface.Add( FInputDataVertex( METASOUND_GET_PARAM_NAME(InputFromCat), InSrc, METASOUND_GET_PARAM_METADATA(InputFromCat) ) )
91 Объявляет — FOutputVertexInterface OutputInterface;
92 Вызывает OutputInterface.Add( FOutputDataVertex( METASOUND_GET_PARAM_NAME(OutputToCat), InDst, METASOUND_GET_PARAM_METADATA(OutputToCat), EVertexAccessType::Reference ) )
101 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269293"></a>

## Metasound::FCatCastingOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 104 · function

```
TUniquePtr<IOperator> Metasound::FCatCastingOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 104–130

```
106 Объявляет — using namespace CatCastingPrivate;
108 Объявляет — const FCatCastingOperatorData* CatTestingConfigData = CastOperatorData<const FCatCastingOperatorData>(InParams.Node.GetOperatorData().Get());
109 Если (!CatTestingConfigData)
111   Возвращает MakeUnique<FNoOpOperator>()
113 Объявляет — const FName CastToName = CatTestingConfigData->GetToType();
115 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
116 Объявляет — const Audio::FChannelTypeFamily* ConcreteToType = Audio::GetChannelRegistry().FindConcreteChannel(CastToName);
118 Объявляет — TDataReadReference<FChannelAgnosticType> InputCat = InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(InputFromCat), InParams.OperatorSettings);
122 Объявляет — const FName CastToNameSane = ConcreteToType ? ConcreteToType->GetName() : InputCat->GetTypeName();
124 Возвращает MakeUnique<FCatCastingOperator>( InParams, MoveTemp(InputCat), *CatTestingConfigData, CastToNameSane )
```

<a id="sym-269294"></a>

## Metasound::FCatCastingOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 132 · function

```
void Metasound::FCatCastingOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 132–136

```
134 Объявляет — using namespace CatCastingPrivate;
135 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputFromCat), InputFrom)
```

<a id="sym-269295"></a>

## Metasound::FCatCastingOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 138 · function

```
void Metasound::FCatCastingOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 138–152

```
140 Объявляет — using namespace CatCastingPrivate;
141 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputToCat), OutputCastResult)
144 Записывает в Transcoder значение Audio::FTranscoderResolver::Resolve( InputFrom->GetType(), { .ToType = OutputCastResult->GetType(), .TranscodeMethod = TranscodeMethod, .MixMethod = MixMethod, } )
```

<a id="sym-269296"></a>

## Metasound::FCatCastingOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 154 · function

```
void Metasound::FCatCastingOperator::Reset(const FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает Execute()
```

<a id="sym-269297"></a>

## Metasound::FCatCastingOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 159 · function

```
void Metasound::FCatCastingOperator::Execute()
```

AST · строки 159–171

```
161 Если (Transcoder)
163   Объявляет — using namespace CatCastingPrivate;
164   Объявляет — using namespace Audio;
165   Объявляет — TStackArrayOfPointers<const float> Src = MakeMultiMonoPointersFromView(InputFrom->GetRawMultiMono(), Settings.GetNumFramesPerBlock(), InputFrom->NumChannels());
167   Объявляет — TStackArrayOfPointers<float> Dst = MakeMultiMonoPointersFromView(OutputCastResult->GetRawMultiMono(), Settings.GetNumFramesPerBlock(), OutputCastResult->NumChannels());
169   Вызывает Transcoder(Src, Dst, Settings.GetNumFramesPerBlock())
```

<a id="sym-269298"></a>

## Metasound::FCatCastingOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 173 · function

```
FNodeClassMetadata Metasound::FCatCastingOperator::GetNodeInfo()
```

AST · строки 173–189

```
175 Объявляет — using namespace CatCastingPrivate;
176 Объявляет — static FName DefaultFormat = TEXT("Cat");
177 Возвращает FNodeClassMetadata { FNodeClassName{"Experimental", "CatCastingOperator", ""}, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("CatCastingNodeName", "CAT Casting Node"), METASOUND_LOCTEXT("CatCastingNodeNameDescription", "A Node that allows Casting to CATs"), TEXT("UE"), // Author METASOUND_LOCTEXT("ExampleConfigurablePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing GetInterface(DefaultFormat, DefaultFormat), {} }
```

<a id="sym-269299"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 192 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatCastingNode,FMetaSoundCatCastingNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269300"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 198 · function

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions()
```

AST · строки 198–205

```
200 Объявляет — TArray<TSharedRef<const Audio::FChannelTypeFamily>> AllFormats = Audio::GetChannelRegistry().GetAllChannelFormats();
201 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
202 Вызывает Algo::Transform(AllFormats, FormatsOptions, [](const TSharedRef<const Audio::FChannelTypeFamily>& i) -> FPropertyTextFName { return {.ValueString = i->GetName(), .DisplayName = FText::FromString(i->GetFriendlyName()) }; })
204 Возвращает FormatsOptions
```

<a id="sym-269301"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions::__anon36dd04030102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 203 · function

```
FPropertyTextFName UMetasoundCatCastingOptionsHelper::GetCastingOptions::__anon36dd04030102(const TSharedRef<const Audio::FChannelTypeFamily>& i)
```

Лямбда AST · строки 203–203

```
202 Захват лямбды — []
203 Возвращает {.ValueString = i->GetName(), .DisplayName = FText::FromString(i->GetFriendlyName()) }
```

<a id="sym-269302"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 207 · function

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract()
```

AST · строки 207–218

```
209 Объявляет — TArray<TSharedRef<const Audio::FChannelTypeFamily>> AllFormats = Audio::GetChannelRegistry().GetAllChannelFormats();
210 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
211 Вызывает Algo::TransformIf( AllFormats, FormatsOptions, [](const TSharedRef<const Audio::FChannelTypeFamily>& i) -> bool { return !i->IsAbstract(); }, [](const TSharedRef<const Audio::FChannelTypeFamily>& i) -> FPropertyTextFName { return {.ValueString = i->GetName(), .DisplayName = FText::FromString(i->GetFriendlyName()) }; })
217 Возвращает FormatsOptions
```

<a id="sym-269303"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract::__anon36dd04030202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 214 · function

```
bool UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract::__anon36dd04030202(const TSharedRef<const Audio::FChannelTypeFamily>& i)
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает !i->IsAbstract()
```

<a id="sym-269304"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract::__anon36dd04030302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 216 · function

```
FPropertyTextFName UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract::__anon36dd04030302(const TSharedRef<const Audio::FChannelTypeFamily>& i)
```

Лямбда AST · строки 216–216

```
215 Захват лямбды — []
216 Возвращает {.ValueString = i->GetName(), .DisplayName = FText::FromString(i->GetFriendlyName()) }
```

<a id="sym-269305"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 220 · function

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly()
```

AST с фрагментами · строки 220–251

```
223 Операция — struct FDiscreteChecker : public Audio::IChannelTypeVisitor { bool bIsDiscrete = false; PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void Visit(const Audio::FDiscreteChannelTypeFamily&) override { bIsDiscrete = true; } void Visit(const Audio::FSoundfieldChannelTypeFamily&) override { bIsDiscrete = false; } void Visit(const Audio::FCompositeChannelTypeFamily&) override { bIsDiscrete = false; } PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS }
233 Объявляет — TArray<TSharedRef<const Audio::FChannelTypeFamily>> AllFormats = Audio::GetChannelRegistry().GetAllChannelFormats();
234 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
235 Перебор — for (const TSharedRef<const Audio::FChannelTypeFamily>& Format : AllFormats)
237   Если (Format->IsAbstract())
239     Переходит к следующей итерации — continue;
241   Объявляет — FDiscreteChecker Checker;
242   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS Format->Accept(Checker);
244   Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS if (Checker.bIsDiscrete)
247   Вызывает FormatsOptions.Add({.ValueString = Format->GetName(), .DisplayName = FText::FromString(Format->GetFriendlyName())})
250 Возвращает FormatsOptions
```

<a id="sym-269306"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 227 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS void UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit(const Audio::FDiscreteChannelTypeFamily &)
```

Выполняет присваивание bIsDiscrete из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–227

```
227 Записывает в bIsDiscrete значение true
```

<a id="sym-269307"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 228 · function

```
void UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit(const Audio::FSoundfieldChannelTypeFamily &)
```

Выполняет присваивание bIsDiscrete из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в bIsDiscrete значение false
```

<a id="sym-269308"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 229 · function

```
void UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly::FDiscreteChecker::Visit(const Audio::FCompositeChannelTypeFamily &)
```

Выполняет присваивание bIsDiscrete из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–229

```
229 Записывает в bIsDiscrete значение false
```

<a id="sym-269309"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_AudioMixerOnly

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 253 · function

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_AudioMixerOnly()
```

AST с фрагментами · строки 253–270

```
257 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS static constexpr int32 MixerChannelCounts[] = { 1, 2, 4, 6, 8 };
259 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
260 Перебор — for (int32 NumCh : MixerChannelCounts)
262   Если (const TSharedPtr<const Audio::FDiscreteChannelTypeFamily> Format = Audio::FChannelAgnosticUtils::FindDiscreteFormatFromNumChannels(NumCh))
265     Вызывает FormatsOptions.Add({.ValueString = Format->GetName(), .DisplayName = FText::FromString(Format->GetFriendlyName())})
268 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS return FormatsOptions;
```

<a id="sym-269310"></a>

## FMetaSoundCatCastingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 272 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatCastingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 272–279

```
275 Объявляет — static const FName DefaultInput = TEXT("Cat");
276 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make( FMetasoundFrontendClassInterface::GenerateClassInterface( Metasound::FCatCastingOperator::GetInterface(DefaultInput, Metasound::AddCatNamespaceToName(ToType))))
```

<a id="sym-269311"></a>

## FMetaSoundCatCastingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.cpp, строка 281 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatCastingNodeConfiguration::GetOperatorData() const
```

AST · строки 281–288

```
283 Возвращает MakeShared<Metasound::CatCastingPrivate::FCatCastingOperatorData>( ToType, static_cast<Audio::EChannelTranscodeMethod>(TranscodeMethod), static_cast<Audio::EChannelMapMonoUpmixMethod>(MixMethod) )
```

<a id="sym-269312"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 21 · prototype

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions()
```

[Разбор связанной реализации](symbols-0270.md#sym-269300)

<a id="sym-269313"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 24 · prototype

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_NoAbstract()
```

[Разбор связанной реализации](symbols-0270.md#sym-269302)

<a id="sym-269314"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 28 · prototype

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_DiscreteOnly()
```

[Разбор связанной реализации](symbols-0270.md#sym-269305)

Комментарий исходника

```
Only discrete (mixer-compatible) formats. Excludes soundfield, ambisonics, composite.
```

<a id="sym-269315"></a>

## UMetasoundCatCastingOptionsHelper::GetCastingOptions_AudioMixerOnly

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 33 · prototype

```
TArray<FPropertyTextFName> UMetasoundCatCastingOptionsHelper::GetCastingOptions_AudioMixerOnly()
```

[Разбор связанной реализации](symbols-0270.md#sym-269309)

Комментарий исходника

```
Only the standard AudioMixer formats: Mono 1.0, Stereo 2.0, Quad 4.0, 5.1, 7.1.
For MetaSound Source custom format dropdown — must match what AudioMixer can interleave.
```

<a id="sym-269316"></a>

## FMetaSoundCatCastingNodeConfiguration::FMetaSoundCatCastingNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 56 · prototype

```
FMetaSoundCatCastingNodeConfiguration::FMetaSoundCatCastingNodeConfiguration()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269317"></a>

## FMetaSoundCatCastingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 68 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatCastingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269310)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269318"></a>

## FMetaSoundCatCastingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 71 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatCastingNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269311)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269319"></a>

## Metasound::FCatCastingOperator::FCatCastingOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 86 · prototype

```
Metasound::FCatCastingOperator::FCatCastingOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InInputCat,const CatCastingPrivate::FCatCastingOperatorData & InData,const FName InConcreteName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269291)

<a id="sym-269320"></a>

## Metasound::FCatCastingOperator::~FCatCastingOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 87 · prototype

```
Metasound::FCatCastingOperator::~FCatCastingOperator()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269321"></a>

## Metasound::FCatCastingOperator::GetInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 89 · prototype

```
FVertexInterface Metasound::FCatCastingOperator::GetInterface(const FName InSrc,const FName InDst)
```

[Разбор связанной реализации](symbols-0270.md#sym-269292)

<a id="sym-269322"></a>

## Metasound::FCatCastingOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 91 · prototype

```
TUniquePtr<IOperator> Metasound::FCatCastingOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0270.md#sym-269293)

<a id="sym-269323"></a>

## Metasound::FCatCastingOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 93 · prototype

```
void Metasound::FCatCastingOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0270.md#sym-269294)

<a id="sym-269324"></a>

## Metasound::FCatCastingOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 95 · prototype

```
void Metasound::FCatCastingOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0270.md#sym-269295)

<a id="sym-269325"></a>

## Metasound::FCatCastingOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 97 · prototype

```
void Metasound::FCatCastingOperator::Reset(const FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0270.md#sym-269296)

<a id="sym-269326"></a>

## Metasound::FCatCastingOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 99 · prototype

```
void Metasound::FCatCastingOperator::Execute()
```

[Разбор связанной реализации](symbols-0270.md#sym-269297)

<a id="sym-269327"></a>

## Metasound::FCatCastingOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatCastingNode.h, строка 101 · prototype

```
FNodeClassMetadata Metasound::FCatCastingOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0270.md#sym-269298)

<a id="sym-269328"></a>

## Metasound::GetInputName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.cpp, строка 22 · function

```
FVertexName Metasound::GetInputName(const FConvertDataTypeInfo & InInfo)
```

AST · строки 22–25

```
24 Возвращает InInfo.FromDataTypeName
```

<a id="sym-269329"></a>

## Metasound::GetOutputName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.cpp, строка 27 · function

```
FVertexName Metasound::GetOutputName(const FConvertDataTypeInfo & InInfo)
```

AST · строки 27–30

```
29 Возвращает InInfo.ToDataTypeName
```

<a id="sym-269330"></a>

## Metasound::CreateVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.cpp, строка 32 · function

```
FVertexInterface Metasound::CreateVertexInterface(const FConvertDataTypeInfo & InInfo)
```

AST · строки 32–45

```
34 Объявляет — const FText InputDesc = {};
35 Объявляет — const FText OutputDesc = {};
37 Возвращает FVertexInterface( FInputVertexInterface( FInputDataVertex(GetInputName(InInfo), InInfo.FromDataTypeName, FDataVertexMetadata{ InputDesc }, EVertexAccessType::Reference) ), FOutputVertexInterface( FOutputDataVertex(GetOutputName(InInfo), InInfo.ToDataTypeName, FDataVertexMetadata{ OutputDesc }, EVertexAccessType::Reference) ) )
```

<a id="sym-269331"></a>

## Metasound::CreateAutoConverterNodeMetadata

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.cpp, строка 46 · function

```
FNodeClassMetadata Metasound::CreateAutoConverterNodeMetadata(const FConvertDataTypeInfo & InInfo)
```

AST · строки 46–82

```
48 Объявляет — FNodeDisplayStyle DisplayStyle;
49 Записывает в DisplayStyle.bShowName значение false
50 Записывает в DisplayStyle.ImageName значение TEXT("MetasoundEditor.Graph.Node.Conversion")
51 Записывает в DisplayStyle.bShowInputNames значение false
52 Записывает в DisplayStyle.bShowOutputNames значение false
54 Объявляет — const FText FromTypeText = InInfo.FromDataTypeText;
55 Объявляет — const FText ToTypeText = InInfo.ToDataTypeText;
57 Объявляет — FNodeClassMetadata Info;
58 Записывает в Info.ClassName значение {TEXT("Convert"), InInfo.ToDataTypeName, InInfo.FromDataTypeName}
59 Записывает в Info.MajorVersion значение 1
60 Записывает в Info.MinorVersion значение 0
67 Записывает в Info.Author значение PluginAuthor
68 Записывает в Info.DisplayStyle значение DisplayStyle
69 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
70 Записывает в Info.DefaultInterface значение CreateVertexInterface(InInfo)
72 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Conversions)
74 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("MetasoundConvertKeyword", "Convert"), InInfo.FromDataTypeText, InInfo.ToDataTypeText }
81 Возвращает Info
```

<a id="sym-269332"></a>

## Metasound::RegisterCatConvertNode

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.cpp, строка 84 · function

```
void Metasound::RegisterCatConvertNode()
```

AST · строки 84–115

```
86 Объявляет — FConvertDataTypeInfo DataTypeInfo { .FromDataTypeName = TEXT("Cat"), .FromDataTypeText = FText::FromString(TEXT("Cat")), .ToDataTypeName = TEXT("Cat:Discrete"), .ToDataTypeText = FText::FromString(TEXT("Cat:Discrete")), };
94 Объявляет — const FNodeClassMetadata& Metadata = Metasound::CreateAutoConverterNodeMetadata(DataTypeInfo);
95 Объявляет — const Frontend::FNodeRegistryKey Key(Metadata);
97 Объявляет — const Frontend::FConverterNodeClassInfo CatCast { // If this node has multiple input pins, we use this to designate which pin should be used. .PreferredConverterInputPin = TEXT("Cat"), // If this node has multiple output pins, we use this to designate which pin should be used. .PreferredConverterOutputPin = TEXT("Cat"), // The key for this node in the node registry. .NodeKey = Key };
108 Объявляет — Frontend::FConverterNodeClassRegistryKey ConverterNodeKey { .FromDataType = TEXT("Cat"), .ToDataType = TEXT("Cat:Discrete"), };
114 Вызывает FMetasoundFrontendRegistryContainer::Get()->RegisterConversionNode(ConverterNodeKey, CatCast)
```

<a id="sym-269333"></a>

## Metasound::RegisterCatConvertNode

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatConversionNode.h, строка 7 · prototype

```
void Metasound::RegisterCatConvertNode()
```

[Разбор связанной реализации](symbols-0270.md#sym-269332)

<a id="sym-269334"></a>

## Metasound::FCatLadderFilterOperator::FCatLadderFilterOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 43 · function

```
Metasound::FCatLadderFilterOperator::FCatLadderFilterOperator(const FOperatorSettings & InSettings,FChannelAgnosticTypeReadRef && InAudioInput,FFloatReadRef && InFrequency,FFloatReadRef && InResonance,FChannelAgnosticTypeWriteRef && InAudioOutput)
```

AST · строки 43–60

```
49 Инициализирует — : AudioInput(MoveTemp(InAudioInput)) , Frequency(MoveTemp(InFrequency)) , Resonance(MoveTemp(InResonance)) , AudioOutput(MoveTemp(InAudioOutput)) , OperatorSettings(InSettings) , NumChannels(AudioInput->NumChannels())
56 Вызывает check(AudioOutput->NumChannels() == NumChannels)
57 Вызывает check(AudioOutput->NumFrames() == OperatorSettings.GetNumFramesPerBlock())
59 Вызывает UpdateCatFormat()
```

<a id="sym-269335"></a>

## Metasound::FCatLadderFilterOperator::~FCatLadderFilterOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 62 · prototype

```
Metasound::FCatLadderFilterOperator::~FCatLadderFilterOperator()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269336"></a>

## Metasound::FCatLadderFilterOperator::UpdateCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 64 · function

```
void Metasound::FCatLadderFilterOperator::UpdateCatFormat()
```

AST · строки 64–74

```
66 Записывает в NumChannels значение AudioInput->NumChannels()
67 Вызывает InitChannelState()
69 Если (AudioOutput->GetTypeName() != AudioInput->GetTypeName())
71   Записывает в AudioOutput значение TDataWriteReferenceFactory<FChannelAgnosticType>::CreateAny(OperatorSettings, AudioInput->GetTypeName())
73 Вызывает check(AudioInput->NumChannels() == AudioOutput->NumChannels())
```

<a id="sym-269337"></a>

## Metasound::FCatLadderFilterOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 76 · function

```
void Metasound::FCatLadderFilterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 76–85

```
78 Объявляет — using namespace CatLadderFilterVertexNames;
79 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamAudioInput), AudioInput)
80 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Frequency)
81 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamResonance), Resonance)
84 Вызывает UpdateCatFormat()
```

<a id="sym-269338"></a>

## Metasound::FCatLadderFilterOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 87 · function

```
void Metasound::FCatLadderFilterOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 87–91

```
89 Объявляет — using namespace CatLadderFilterVertexNames;
90 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(ParamAudioOutput), AudioOutput)
```

<a id="sym-269339"></a>

## Metasound::FCatLadderFilterOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 93 · function

```
void Metasound::FCatLadderFilterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 93–105

```
98 Записывает в OperatorSettings значение InParams.OperatorSettings
100 Записывает в PreviousFrequency значение InvalidValue
101 Записывает в PreviousResonance значение InvalidValue
102 Вызывает AudioOutput->Zero()
104 Вызывает InitChannelState()
```

<a id="sym-269340"></a>

## Metasound::FCatLadderFilterOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 107 · function

```
void Metasound::FCatLadderFilterOperator::Execute()
```

AST · строки 107–149

```
114 Объявляет — const float MaxCutoffFrequency = 0.499f * OperatorSettings.GetSampleRate();
115 Объявляет — const float CurrentFrequency = FMath::Clamp(*Frequency, 0.f, MaxCutoffFrequency);
116 Объявляет — const float CurrentResonance = FMath::Clamp(*Resonance, 1.0f, 10.0f);
118 Объявляет — const bool bNeedsUpdate = !FMath::IsNearlyEqual(PreviousFrequency, CurrentFrequency) || !FMath::IsNearlyEqual(PreviousResonance, CurrentResonance);
122 Если (bNeedsUpdate)
127   Перебор — for (Audio::FLadderFilter& Filter : PerChannelFilters)
129     Вызывает Filter.SetQ(CurrentResonance)
130     Вызывает Filter.SetFrequency(CurrentFrequency)
131     Вызывает Filter.Update()
134   Записывает в PreviousFrequency значение CurrentFrequency
135   Записывает в PreviousResonance значение CurrentResonance
141 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
143   Объявляет — const TArrayView<const float> InChannel = AudioInput->GetChannel(ChannelIdx);
144   Объявляет — const TArrayView<float> OutChannel = AudioOutput->GetChannel(ChannelIdx);
145   Вызывает check(InChannel.Num() == OperatorSettings.GetNumFramesPerBlock())
146   Вызывает check(OutChannel.Num() == OperatorSettings.GetNumFramesPerBlock())
147   Вызывает PerChannelFilters[ChannelIdx].ProcessAudio(InChannel.GetData(), OperatorSettings.GetNumFramesPerBlock(), OutChannel.GetData())
```

<a id="sym-269341"></a>

## Metasound::FCatLadderFilterOperator::DeclareVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 151 · function

```
const FVertexInterface & Metasound::FCatLadderFilterOperator::DeclareVertexInterface()
```

Границы Ctags · строки 151–172

```
153 Объявляет — auto CreateDefaultInterface = []() -> FVertexInterface { using namespace CatLadderFilterVertexNames; const FInputVertexInterface InputInterface( TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamResonance), 1.f) ); const FOutputVertexInterface OutputInterface( TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) ); return FVertexInterface(InputInterface, OutputInterface); };
170 Объявляет — static const FVertexInterface Interface = CreateDefaultInterface();
171 Возвращает Interface
```

<a id="sym-269342"></a>

## Metasound::FCatLadderFilterOperator::DeclareVertexInterface::__anon79fc6f6c0102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 154 · function

```
FVertexInterface Metasound::FCatLadderFilterOperator::DeclareVertexInterface::__anon79fc6f6c0102()
```

Лямбда AST · строки 154–168

```
153 Захват лямбды — []
155 Объявляет — using namespace CatLadderFilterVertexNames;
157 Объявляет — const FInputVertexInterface InputInterface( TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioInput)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamCutoffFrequency), 20000.f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamResonance), 1.f) );
163 Объявляет — const FOutputVertexInterface OutputInterface( TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamAudioOutput)) );
167 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269343"></a>

## Metasound::FCatLadderFilterOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 174 · function

```
const FNodeClassMetadata & Metasound::FCatLadderFilterOperator::GetNodeInfo()
```

Границы Ctags · строки 174–201

```
176 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { TEXT("Experimental"), TEXT("Ladder Filter"), TEXT("Audio") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("Metasound_CatLadderFilterNodeDisplayName", "Ladder Filter (Audio)"); Info.Description = METASOUND_LOCTEXT("Metasound_CatLadderFilterNodeDescription", "Multichannel audio ladder (Moog-style) low-pass filter with per-channel state."); Info.Author = PluginAuthor; Info.PromptIfMissing = METASOUND_LOCTEXT("Metasound_CatLadderFilterPromptIfMissing", "Enable the MetaSoundExperimental Plugin"); Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Filters); Info.Keywords = { METASOUND_LOCTEXT("CatLadderFilter_FilterKeyword", "filter"), METASOUND_LOCTEXT("CatLadderFilter_LadderKeyword", "ladder"), METASOUND_LOCTEXT("CatLadderFilter_LowpassKeyword", "lowpass"), METASOUND_LOCTEXT("CatLadderFilter_MoogKeyword", "moog"), METASOUND_LOCTEXT("CatLadderFilter_AudioKeyword", "audio") }; return Info; };
199 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
200 Возвращает Info
```

<a id="sym-269344"></a>

## Metasound::FCatLadderFilterOperator::GetNodeInfo::__anon79fc6f6c0202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 177 · function

```
FNodeClassMetadata Metasound::FCatLadderFilterOperator::GetNodeInfo::__anon79fc6f6c0202()
```

Лямбда AST · строки 177–197

```
176 Захват лямбды — []
178 Объявляет — FNodeClassMetadata Info;
179 Записывает в Info.ClassName значение { TEXT("Experimental"), TEXT("Ladder Filter"), TEXT("Audio") }
180 Записывает в Info.MajorVersion значение 1
181 Записывает в Info.MinorVersion значение 0
182 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("Metasound_CatLadderFilterNodeDisplayName", "Ladder Filter (Audio)")
183 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_CatLadderFilterNodeDescription", "Multichannel audio ladder (Moog-style) low-pass filter with per-channel state.")
184 Записывает в Info.Author значение PluginAuthor
185 Записывает в Info.PromptIfMissing значение METASOUND_LOCTEXT("Metasound_CatLadderFilterPromptIfMissing", "Enable the MetaSoundExperimental Plugin")
186 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
187 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Filters)
188 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("CatLadderFilter_FilterKeyword", "filter"), METASOUND_LOCTEXT("CatLadderFilter_LadderKeyword", "ladder"), METASOUND_LOCTEXT("CatLadderFilter_LowpassKeyword", "lowpass"), METASOUND_LOCTEXT("CatLadderFilter_MoogKeyword", "moog"), METASOUND_LOCTEXT("CatLadderFilter_AudioKeyword", "audio") }
196 Возвращает Info
```

<a id="sym-269345"></a>

## Metasound::FCatLadderFilterOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 203 · function

```
TUniquePtr<IOperator> Metasound::FCatLadderFilterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 203–226

```
205 Объявляет — using namespace CatLadderFilterVertexNames;
207 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
208 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
210 Объявляет — FChannelAgnosticTypeReadRef AudioIn = InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(ParamAudioInput), Settings);
212 Объявляет — FFloatReadRef FrequencyIn = InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(ParamCutoffFrequency), Settings);
214 Объявляет — FFloatReadRef ResonanceIn = InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(ParamResonance), Settings);
217 Объявляет — FChannelAgnosticTypeWriteRef AudioOut = TDataWriteReferenceFactory<FChannelAgnosticType>::CreateAny( Settings, AudioIn->GetTypeName());
220 Возвращает MakeUnique<FCatLadderFilterOperator>( Settings, MoveTemp(AudioIn), MoveTemp(FrequencyIn), MoveTemp(ResonanceIn), MoveTemp(AudioOut))
```

<a id="sym-269346"></a>

## Metasound::FCatLadderFilterOperator::InitChannelState

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 247 · function

```
void Metasound::FCatLadderFilterOperator::InitChannelState()
```

AST · строки 247–258

```
249 Вызывает PerChannelFilters.Reset()
250 Если (NumChannels > 0)
252   Вызывает PerChannelFilters.SetNum(NumChannels)
253   Перебор — for (Audio::FLadderFilter& Filter : PerChannelFilters)
255     Вызывает Filter.Init(OperatorSettings.GetSampleRate(), /*NumChannels=*/1)
```

<a id="sym-269347"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatLadderFilterNode.cpp, строка 262 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FCatLadderFilterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-269348"></a>

## Metasound::CatMakeNodePrivate::MakeInputDataVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 25 · function

```
FInputDataVertex Metasound::CatMakeNodePrivate::MakeInputDataVertex(const FName InName,const FString & InFriendlyName)
```

AST · строки 25–44

```
27 Объявляет — const FText DisplayName = METASOUND_LOCTEXT_FORMAT( "DisplayName_{0}", "{0}", FText::FromName(InName));
30 Объявляет — const FText Tooltip = METASOUND_LOCTEXT_FORMAT( "Tooltip_{0}", "Channel {0}", FText::FromString(InFriendlyName));
33 Возвращает FInputDataVertex { InName, GetMetasoundDataTypeName<FAudioBuffer>(), FDataVertexMetadata { .Description = Tooltip, .DisplayName = DisplayName, .bIsAdvancedDisplay = false } }
```

<a id="sym-269349"></a>

## Metasound::CatMakeNodePrivate::MakeClassInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 46 · function

```
FVertexInterface Metasound::CatMakeNodePrivate::MakeClassInterface(const FName Format)
```

AST · строки 46–83

```
48 Объявляет — const Audio::FChannelTypeFamily* Found = Audio::GetChannelRegistry().FindConcreteChannel(Format);
49 Если (!Found)
51   Возвращает {}
53 Объявляет — const int32 NumChannels = Found->NumChannels();
55 Объявляет — FInputVertexInterface InputInterface;
56 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex )
58   Если (TOptional<Audio::FChannelTypeFamily::FChannelName> Name = Found->GetChannelName(ChannelIndex); Name.IsSet())
60     Вызывает InputInterface.Add(MakeInputDataVertex(Name->Name, Name->FriendlyName))
62   Иначе
64     Объявляет — const FName Input("In", ChannelIndex);
65     Вызывает InputInterface.Add(MakeInputDataVertex(Input, FString::FromInt(ChannelIndex) ))
70 Объявляет — FOutputVertexInterface OutputInterface;
71 Вызывает OutputInterface.Add( FOutputDataVertex( METASOUND_GET_PARAM_NAME(OutputToCat), Format, METASOUND_GET_PARAM_METADATA(OutputToCat), EVertexAccessType::Reference ) )
79 Возвращает { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269350"></a>

## Metasound::CatMakeNodePrivate::FCatMakeOperatorData::FCatMakeOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 92 · function

```
Metasound::CatMakeNodePrivate::FCatMakeOperatorData::FCatMakeOperatorData(const FName & InToTypeName)
```

AST · строки 92–94

```
93 Инициализирует — : ToTypeName(InToTypeName)
94 Пустое тело функции.
```

<a id="sym-269351"></a>

## Metasound::CatMakeNodePrivate::FCatMakeOperatorData::GetToType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 95 · function

```
const FName & Metasound::CatMakeNodePrivate::FCatMakeOperatorData::GetToType() const
```

Границы Ctags · строки 95–98

```
97 Возвращает ToTypeName
```

<a id="sym-269352"></a>

## Metasound::FCatMakeOperator::FCatMakeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 110 · function

```
Metasound::FCatMakeOperator::FCatMakeOperator(const FBuildOperatorParams & InParams,TArray<TDataReadReference<FAudioBuffer>> && InInputs,FChannelAgnosticTypeWriteRef && InOutputCat)
```

AST · строки 110–115

```
111 Инициализирует — : InputAudioVertices(MoveTemp(InInputs)) , OutputCat(MoveTemp(InOutputCat)) , Settings(InParams.OperatorSettings)
114 Пустое тело функции.
```

<a id="sym-269353"></a>

## Metasound::FCatMakeOperator::~FCatMakeOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 116 · prototype

```
Metasound::FCatMakeOperator::~FCatMakeOperator()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269354"></a>

## Metasound::FCatMakeOperator::MakePolyCat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 119 · function

```
TDataWriteReference<FChannelAgnosticType> Metasound::FCatMakeOperator::MakePolyCat(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

AST · строки 119–125

```
121 Объявляет — using namespace Frontend;
122 Объявляет — const FLiteral Literal(InDerivedType.ToString());
123 Объявляет — TOptional<FAnyDataReference> Ref = IDataTypeRegistry::Get().CreateDataReference(InDerivedType, EDataReferenceAccessType::Write, Literal, InOpSettings);
124 Возвращает Ref->GetAs<TDataWriteReference<FChannelAgnosticType>>()
```

<a id="sym-269355"></a>

## Metasound::FCatMakeOperator::GetPinName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 127 · function

```
FName Metasound::FCatMakeOperator::GetPinName(const int32 InIndex,const Audio::FChannelTypeFamily & InFormat)
```

AST · строки 127–136

```
129 Если (auto Names = InFormat.GetChannelName(InIndex))
131   Возвращает Names->Name
133 Объявляет — FName Input;
134 Вызывает Input.SetNumber(InIndex)
135 Возвращает Input
```

<a id="sym-269356"></a>

## Metasound::FCatMakeOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 138 · function

```
TUniquePtr<IOperator> Metasound::FCatMakeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 138–170

```
140 Объявляет — using namespace CatMakeNodePrivate;
142 Объявляет — const FCatMakeOperatorData* CatMakeData = CastOperatorData<const FCatMakeOperatorData>(InParams.Node.GetOperatorData().Get());
143 Если (!CatMakeData)
145   Возвращает TUniquePtr<FNoOpOperator>()
147 Объявляет — const FName OutputFormat = CatMakeData->GetToType();
148 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
149 Объявляет — const Audio::FChannelTypeFamily* ConcreteToType = Audio::GetChannelRegistry().FindConcreteChannel(OutputFormat);
150 Если (!ConcreteToType)
152   Возвращает TUniquePtr<FNoOpOperator>()
156 Объявляет — TArray<TDataReadReference<FAudioBuffer>> InputAudioVertices;
157 Цикл — for (int32 i = 0; i < ConcreteToType->NumChannels(); ++i)
159   Вызывает InputAudioVertices.Emplace(InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(GetPinName(i, *ConcreteToType), InParams.OperatorSettings))
163 Объявляет — FChannelAgnosticTypeWriteRef OutputPin = MakePolyCat(ConcreteToType->GetName(), InParams.OperatorSettings);
165 Возвращает MakeUnique<FCatMakeOperator>( InParams, MoveTemp(InputAudioVertices), MoveTemp(OutputPin) )
```

<a id="sym-269357"></a>

## Metasound::FCatMakeOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 172 · function

```
void Metasound::FCatMakeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 172–179

```
174 Объявляет — using namespace CatMakeNodePrivate;
175 Цикл — for (int32 i = 0; i < InputAudioVertices.Num(); i++)
177   Вызывает InOutVertexData.BindReadVertex(GetPinName(i, OutputCat->GetType()), InputAudioVertices[i])
```

<a id="sym-269358"></a>

## Metasound::FCatMakeOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 180 · function

```
void Metasound::FCatMakeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 180–184

```
182 Объявляет — using namespace CatMakeNodePrivate;
183 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputToCat),OutputCat)
```

<a id="sym-269359"></a>

## Metasound::FCatMakeOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 186 · function

```
void Metasound::FCatMakeOperator::Reset(const FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает Execute()
```

<a id="sym-269360"></a>

## Metasound::FCatMakeOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 191 · function

```
void Metasound::FCatMakeOperator::Execute()
```

AST · строки 191–203

```
194 Цикл — for (int32 Index = 0; Index < InputAudioVertices.Num(); Index++)
196   Объявляет — const FAudioBuffer& Src = *InputAudioVertices[Index];
197   Объявляет — TArrayView<float> Dst = OutputCat->GetChannel(Index);
198   Вызывает checkSlow(Src.Num() == Dst.Num())
199   Вызывает FMemory::Memcpy(Dst.GetData(), Src.GetData(), Dst.Num() * sizeof(float))
```

<a id="sym-269361"></a>

## Metasound::FCatMakeOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 204 · function

```
FNodeClassMetadata Metasound::FCatMakeOperator::GetNodeInfo()
```

AST · строки 204–220

```
206 Объявляет — using namespace CatMakeNodePrivate;
207 Объявляет — static FName DefaultFormat = TEXT("Cat:Mono1Dot0");
208 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "CatMakeOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("CatMakeNodeName", "CAT Make Node"), METASOUND_LOCTEXT("CatMakeNodeNameDescription", "A Node that builds CATs"), TEXT("UE"), // Author METASOUND_LOCTEXT("CatMakeNodePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing MakeClassInterface(DefaultFormat), {} }
```

<a id="sym-269362"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 230 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatMakeNode,FMetaSoundCatMakeNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269363"></a>

## FMetaSoundCatMakeNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 234 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatMakeNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 234–239

```
237 Объявляет — using namespace Metasound::CatMakeNodePrivate;
238 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(MakeClassInterface(Format)))
```

<a id="sym-269364"></a>

## FMetaSoundCatMakeNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.cpp, строка 241 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatMakeNodeConfiguration::GetOperatorData() const
```

AST · строки 241–244

```
243 Возвращает MakeShared<Metasound::CatMakeNodePrivate::FCatMakeOperatorData>(Format)
```

<a id="sym-269365"></a>

## FMetaSoundCatMakeNodeConfiguration::FMetaSoundCatMakeNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.h, строка 15 · prototype

```
FMetaSoundCatMakeNodeConfiguration::FMetaSoundCatMakeNodeConfiguration()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269366"></a>

## FMetaSoundCatMakeNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.h, строка 21 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatMakeNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269363)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269367"></a>

## FMetaSoundCatMakeNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMakeNode.h, строка 24 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatMakeNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269364)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269368"></a>

## Metasound::CatMathPrivate::GetMultiplyCatKeywords

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 29 · function

```
Metasound::CatMathPrivate::GetMultiplyCatKeywords()
```

Границы Ctags · строки 29–39

```
31 Объявляет — static const TArray<FText> Keywords = { METASOUND_LOCTEXT("MultiplyCatKeyword_Star", "*"), METASOUND_LOCTEXT("MultiplyCatKeyword_Mult", "multiply"), METASOUND_LOCTEXT("MultiplyCatKeyword_Audio", "audio"), METASOUND_LOCTEXT("MultiplyCatKeyword_Multi", "multichannel"), };
38 Возвращает Keywords
```

<a id="sym-269369"></a>

## Metasound::CatMathPrivate::GetMultiplyCatByFloatKeywords

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 41 · function

```
const TArray<FText> & Metasound::CatMathPrivate::GetMultiplyCatByFloatKeywords()
```

Границы Ctags · строки 41–52

```
43 Объявляет — static const TArray<FText> Keywords = { METASOUND_LOCTEXT("MultiplyCatByFloatKeyword_Star", "*"), METASOUND_LOCTEXT("MultiplyCatByFloatKeyword_Gain", "gain"), METASOUND_LOCTEXT("MultiplyCatByFloatKeyword_Scale", "scale"), METASOUND_LOCTEXT("MultiplyCatByFloatKeyword_Vca", "vca"), METASOUND_LOCTEXT("MultiplyCatByFloatKeyword_Audio", "audio"), };
51 Возвращает Keywords
```

<a id="sym-269370"></a>

## Metasound::CatMathPrivate::CreateOutputForInput

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 54 · function

```
FChannelAgnosticTypeWriteRef Metasound::CatMathPrivate::CreateOutputForInput(const FChannelAgnosticType & InPrimary,const FOperatorSettings & InSettings)
```

AST · строки 54–57

```
56 Возвращает FChannelAgnosticTypeWriteRef::CreateNew(InSettings, InPrimary.GetTypeName())
```

<a id="sym-269371"></a>

## Metasound::CatMathPrivate::CopyChannels

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 59 · function

```
void Metasound::CatMathPrivate::CopyChannels(const FChannelAgnosticType & InSrc,FChannelAgnosticType & InDst)
```

AST · строки 59–69

```
61 Объявляет — const int32 NumChannels = FMath::Min(InSrc.NumChannels(), InDst.NumChannels());
62 Цикл — for (int32 ChIdx = 0; ChIdx < NumChannels; ++ChIdx)
64   Объявляет — TArrayView<const float> Src = InSrc.GetChannel(ChIdx);
65   Объявляет — TArrayView<float> Dst = InDst.GetChannel(ChIdx);
66   Объявляет — const int32 NumSamples = FMath::Min(Src.Num(), Dst.Num());
67   Вызывает FMemory::Memcpy(Dst.GetData(), Src.GetData(), NumSamples * sizeof(float))
```

<a id="sym-269372"></a>

## Metasound::FCatMultiplyByFloatOperator::FCatMultiplyByFloatOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 80 · function

```
Metasound::FCatMultiplyByFloatOperator::FCatMultiplyByFloatOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InInput,FFloatReadRef && InGain)
```

AST · строки 80–90

```
84 Инициализирует — : InputOperand(MoveTemp(InInput)) , Gain(MoveTemp(InGain)) , Output(CatMathPrivate::CreateOutputForInput(*InputOperand, InParams.OperatorSettings)) , Settings(InParams.OperatorSettings)
89 Вызывает UpdateCatFormat()
```

<a id="sym-269373"></a>

## Metasound::FCatMultiplyByFloatOperator::~FCatMultiplyByFloatOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 92 · prototype

```
Metasound::FCatMultiplyByFloatOperator::~FCatMultiplyByFloatOperator()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269374"></a>

## Metasound::FCatMultiplyByFloatOperator::UpdateCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 94 · function

```
void Metasound::FCatMultiplyByFloatOperator::UpdateCatFormat()
```

AST · строки 94–103

```
99 Если (Output->GetTypeName() != InputOperand->GetTypeName())
101   Записывает в Output значение TDataWriteReferenceFactory<FChannelAgnosticType>::CreateAny(Settings, InputOperand->GetTypeName())
```

<a id="sym-269375"></a>

## Metasound::FCatMultiplyByFloatOperator::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 105 · function

```
const FVertexInterface & Metasound::FCatMultiplyByFloatOperator::GetVertexInterface()
```

Границы Ctags · строки 105–134

```
107 Объявляет — using namespace CatMathPrivate;
109 Объявляет — auto MakeInterface = []() { static const FDataVertexMetadata InputMetadata { METASOUND_LOCTEXT("CatMultiplyByFloat_InputTooltip", "Audio multiplicand. Output format matches this input.") , METASOUND_GET_PARAM_DISPLAYNAME(InputOperand) }; static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("CatMultiplyByFloat_OutputTooltip", "Audio result. Format matches the input.") , METASOUND_GET_PARAM_DISPLAYNAME(OutCat) }; FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(InputOperand), InputMetadata)); InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(GainOperand), FDataVertexMetadata{METASOUND_GET_PARAM_TT(GainOperand)}, 1.0f)); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(OutCat), OutputMetadata)); return FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface)); };
132 Объявляет — static const FVertexInterface Interface = MakeInterface();
133 Возвращает Interface
```

<a id="sym-269376"></a>

## Metasound::FCatMultiplyByFloatOperator::GetVertexInterface::__anon886036b70102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 110 · function

```
Metasound::FCatMultiplyByFloatOperator::GetVertexInterface::__anon886036b70102()
```

Лямбда AST · строки 110–131

```
109 Захват лямбды — []
111 Объявляет — static const FDataVertexMetadata InputMetadata { METASOUND_LOCTEXT("CatMultiplyByFloat_InputTooltip", "Audio multiplicand. Output format matches this input.") , METASOUND_GET_PARAM_DISPLAYNAME(InputOperand) };
117 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("CatMultiplyByFloat_OutputTooltip", "Audio result. Format matches the input.") , METASOUND_GET_PARAM_DISPLAYNAME(OutCat) };
123 Объявляет — FInputVertexInterface InputInterface;
124 Вызывает InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(InputOperand), InputMetadata))
125 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME(GainOperand), FDataVertexMetadata{METASOUND_GET_PARAM_TT(GainOperand)}, 1.0f))
127 Объявляет — FOutputVertexInterface OutputInterface;
128 Вызывает OutputInterface.Add(TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(OutCat), OutputMetadata))
130 Возвращает FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface))
```

<a id="sym-269377"></a>

## Metasound::FCatMultiplyByFloatOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 136 · function

```
const FNodeClassMetadata & Metasound::FCatMultiplyByFloatOperator::GetNodeInfo()
```

Границы Ctags · строки 136–155

```
138 Объявляет — auto Init = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = FNodeClassName{ "Experimental", TEXT("Multiply"), TEXT("Audio by Float") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("CatMultiplyByFloat_DisplayName", "Multiply (Audio by Float)"); Info.Description = METASOUND_LOCTEXT("CatMultiplyByFloat_Description", "Multiplies an audio signal by a float gain. Gain is applied per-channel and interpolated across the render block on value change."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { NodeCategories::Math }; Info.Keywords = CatMathPrivate::GetMultiplyCatByFloatKeywords(); return Info; };
153 Объявляет — static const FNodeClassMetadata Info = Init();
154 Возвращает Info
```

<a id="sym-269378"></a>

## Metasound::FCatMultiplyByFloatOperator::GetNodeInfo::__anon886036b70202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 139 · function

```
FNodeClassMetadata Metasound::FCatMultiplyByFloatOperator::GetNodeInfo::__anon886036b70202()
```

Лямбда AST · строки 139–152

```
138 Захват лямбды — []
140 Объявляет — FNodeClassMetadata Info;
141 Записывает в Info.ClassName значение FNodeClassName{ "Experimental", TEXT("Multiply"), TEXT("Audio by Float") }
142 Записывает в Info.MajorVersion значение 1
143 Записывает в Info.MinorVersion значение 0
144 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("CatMultiplyByFloat_DisplayName", "Multiply (Audio by Float)")
145 Записывает в Info.Description значение METASOUND_LOCTEXT("CatMultiplyByFloat_Description", "Multiplies an audio signal by a float gain. Gain is applied per-channel and interpolated across the render block on value change.")
146 Записывает в Info.Author значение PluginAuthor
147 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
148 Записывает в Info.DefaultInterface значение GetVertexInterface()
149 Записывает в Info.CategoryHierarchy значение { NodeCategories::Math }
150 Записывает в Info.Keywords значение CatMathPrivate::GetMultiplyCatByFloatKeywords()
151 Возвращает Info
```

<a id="sym-269379"></a>

## Metasound::FCatMultiplyByFloatOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 157 · function

```
TUniquePtr<IOperator> Metasound::FCatMultiplyByFloatOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 157–168

```
159 Объявляет — using namespace CatMathPrivate;
161 Объявляет — FChannelAgnosticTypeReadRef Input = InParams.InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(InputOperand), InParams.OperatorSettings);
164 Объявляет — FFloatReadRef Gain = InParams.InputData.GetOrCreateDefaultDataReadReference<float>( METASOUND_GET_PARAM_NAME(GainOperand), InParams.OperatorSettings);
167 Возвращает MakeUnique<FCatMultiplyByFloatOperator>(InParams, MoveTemp(Input), MoveTemp(Gain))
```

<a id="sym-269380"></a>

## Metasound::FCatMultiplyByFloatOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 170 · function

```
void Metasound::FCatMultiplyByFloatOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 170–178

```
172 Объявляет — using namespace CatMathPrivate;
173 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOperand), InputOperand)
174 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(GainOperand), Gain)
177 Вызывает UpdateCatFormat()
```

<a id="sym-269381"></a>

## Metasound::FCatMultiplyByFloatOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 180 · function

```
void Metasound::FCatMultiplyByFloatOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 180–184

```
182 Объявляет — using namespace CatMathPrivate;
183 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutCat), Output)
```

<a id="sym-269382"></a>

## Metasound::FCatMultiplyByFloatOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 186 · function

```
void Metasound::FCatMultiplyByFloatOperator::Reset(const FResetParams &)
```

AST · строки 186–191

```
188 Вызывает Output->Zero()
189 Записывает в PrevGain значение 1.0f
190 Записывает в bInitialized значение false
```

<a id="sym-269383"></a>

## Metasound::FCatMultiplyByFloatOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 193 · function

```
void Metasound::FCatMultiplyByFloatOperator::Execute()
```

AST · строки 193–227

```
195 Объявляет — constexpr float MaxGain = TNumericLimits<float>::Max() / 1024.f;
196 Объявляет — constexpr float MinGain = -MaxGain;
198 Объявляет — const int32 NumChannels = Output->NumChannels();
199 Вызывает check(NumChannels == InputOperand->NumChannels())
201 Объявляет — const float RawGain = *Gain;
203 Если (!bInitialized)
205   Записывает в bInitialized значение true
208   Записывает в PrevGain значение FMath::IsFinite(RawGain) ? FMath::Clamp(RawGain, MinGain, MaxGain) : 1.0f
211 Объявляет — const float TargetGain = FMath::IsFinite(RawGain) ? FMath::Clamp(RawGain, MinGain, MaxGain) : PrevGain;
212 Объявляет — const float PrevGainValue = PrevGain;
214 Цикл — for (int32 ChIdx = 0; ChIdx < NumChannels; ++ChIdx)
216   Объявляет — TArrayView<const float> Src = InputOperand->GetChannel(ChIdx);
217   Объявляет — TArrayView<float> Dst = Output->GetChannel(ChIdx);
218   Объявляет — const int32 NumSamples = FMath::Min(Src.Num(), Dst.Num());
219   Вызывает Audio::ArrayFade( TArrayView<const float>(Src.GetData(), NumSamples), PrevGainValue, TargetGain, TArrayView<float>(Dst.GetData(), NumSamples))
226 Записывает в PrevGain значение TargetGain
```

<a id="sym-269384"></a>

## Metasound::FCatMultiplyOperator::FCatMultiplyOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 246 · function

```
Metasound::FCatMultiplyOperator::FCatMultiplyOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InPrimary,FChannelAgnosticTypeReadRef && InSecond)
```

AST · строки 246–256

```
250 Инициализирует — : PrimaryOperand(MoveTemp(InPrimary)) , SecondOperand(MoveTemp(InSecond)) , Output(CatMathPrivate::CreateOutputForInput(*PrimaryOperand, InParams.OperatorSettings)) , Settings(InParams.OperatorSettings)
255 Вызывает UpdateCatFormat()
```

<a id="sym-269385"></a>

## Metasound::FCatMultiplyOperator::~FCatMultiplyOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 258 · prototype

```
Metasound::FCatMultiplyOperator::~FCatMultiplyOperator()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269386"></a>

## Metasound::FCatMultiplyOperator::UpdateCatFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 260 · function

```
void Metasound::FCatMultiplyOperator::UpdateCatFormat()
```

AST · строки 260–281

```
266 Объявляет — const FChannelAgnosticType& FormatBasis = (SecondOperand->NumChannels() > PrimaryOperand->NumChannels()) ? *SecondOperand : *PrimaryOperand;
271 Если (Output->GetTypeName() != FormatBasis.GetTypeName())
273   Записывает в Output значение TDataWriteReferenceFactory<FChannelAgnosticType>::CreateAny(Settings, FormatBasis.GetTypeName())
280 Вызывает EvaluateStrategy()
```

<a id="sym-269387"></a>

## Metasound::FCatMultiplyOperator::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 283 · function

```
const FVertexInterface & Metasound::FCatMultiplyOperator::GetVertexInterface()
```

Границы Ctags · строки 283–318

```
285 Объявляет — using namespace CatMathPrivate;
287 Объявляет — auto MakeInterface = []() { static const FDataVertexMetadata PrimaryMetadata { METASOUND_LOCTEXT("CatMultiplyCat_PrimaryTooltip", "Audio operand. Multiplied sample-by-sample against In 2; if it is mono and In 2 is multichannel, it broadcasts to In 2's channel count.") , METASOUND_GET_PARAM_DISPLAYNAME(InputOperand) }; static const FDataVertexMetadata SecondMetadata { METASOUND_LOCTEXT("CatMultiplyCat_SecondTooltip", "Audio operand. Multiplied sample-by-sample against In; if it is mono and In is multichannel, it broadcasts to In's channel count.") , METASOUND_GET_PARAM_DISPLAYNAME(SecondInput) }; static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("CatMultiplyCat_OutputTooltip", "Sample-wise product. Output format follows the operand with more channels (mono x stereo and stereo x mono both produce stereo).") , METASOUND_GET_PARAM_DISPLAYNAME(OutCat) }; FInputVertexInterface InputInterface; InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(InputOperand), PrimaryMetadata)); InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(SecondInput), SecondMetadata)); FOutputVertexInterface OutputInterface; OutputInterface.Add(TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(OutCat), OutputMetadata)); return FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface)); };
316 Объявляет — static const FVertexInterface Interface = MakeInterface();
317 Возвращает Interface
```

<a id="sym-269388"></a>

## Metasound::FCatMultiplyOperator::GetVertexInterface::__anon886036b70302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 288 · function

```
Metasound::FCatMultiplyOperator::GetVertexInterface::__anon886036b70302()
```

Лямбда AST · строки 288–315

```
287 Захват лямбды — []
289 Объявляет — static const FDataVertexMetadata PrimaryMetadata { METASOUND_LOCTEXT("CatMultiplyCat_PrimaryTooltip", "Audio operand. Multiplied sample-by-sample against In 2; if it is mono and In 2 is multichannel, it broadcasts to In 2's channel count.") , METASOUND_GET_PARAM_DISPLAYNAME(InputOperand) };
295 Объявляет — static const FDataVertexMetadata SecondMetadata { METASOUND_LOCTEXT("CatMultiplyCat_SecondTooltip", "Audio operand. Multiplied sample-by-sample against In; if it is mono and In is multichannel, it broadcasts to In's channel count.") , METASOUND_GET_PARAM_DISPLAYNAME(SecondInput) };
301 Объявляет — static const FDataVertexMetadata OutputMetadata { METASOUND_LOCTEXT("CatMultiplyCat_OutputTooltip", "Sample-wise product. Output format follows the operand with more channels (mono x stereo and stereo x mono both produce stereo).") , METASOUND_GET_PARAM_DISPLAYNAME(OutCat) };
307 Объявляет — FInputVertexInterface InputInterface;
308 Вызывает InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(InputOperand), PrimaryMetadata))
309 Вызывает InputInterface.Add(TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(SecondInput), SecondMetadata))
311 Объявляет — FOutputVertexInterface OutputInterface;
312 Вызывает OutputInterface.Add(TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(OutCat), OutputMetadata))
314 Возвращает FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface))
```

<a id="sym-269389"></a>

## Metasound::FCatMultiplyOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 320 · function

```
const FNodeClassMetadata & Metasound::FCatMultiplyOperator::GetNodeInfo()
```

Границы Ctags · строки 320–339

```
322 Объявляет — auto Init = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = FNodeClassName{ "Experimental", TEXT("Multiply"), TEXT("Audio") }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("CatMultiplyCat_DisplayName", "Multiply (Audio)"); Info.Description = METASOUND_LOCTEXT("CatMultiplyCat_Description", "Multiplies two audio signals sample-by-sample. Output format follows the operand with more channels — mono x stereo and stereo x mono both produce stereo. Mono operands broadcast to the multichannel operand's channel count; other channel-count mismatches produce a bind-time error."); Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = GetVertexInterface(); Info.CategoryHierarchy = { NodeCategories::Math }; Info.Keywords = CatMathPrivate::GetMultiplyCatKeywords(); return Info; };
337 Объявляет — static const FNodeClassMetadata Info = Init();
338 Возвращает Info
```

<a id="sym-269390"></a>

## Metasound::FCatMultiplyOperator::GetNodeInfo::__anon886036b70402

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 323 · function

```
FNodeClassMetadata Metasound::FCatMultiplyOperator::GetNodeInfo::__anon886036b70402()
```

Лямбда AST · строки 323–336

```
322 Захват лямбды — []
324 Объявляет — FNodeClassMetadata Info;
325 Записывает в Info.ClassName значение FNodeClassName{ "Experimental", TEXT("Multiply"), TEXT("Audio") }
326 Записывает в Info.MajorVersion значение 1
327 Записывает в Info.MinorVersion значение 0
328 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("CatMultiplyCat_DisplayName", "Multiply (Audio)")
329 Записывает в Info.Description значение METASOUND_LOCTEXT("CatMultiplyCat_Description", "Multiplies two audio signals sample-by-sample. Output format follows the operand with more channels — mono x stereo and stereo x mono both produce stereo. Mono operands broadcast to the multichannel operand's channel count; other channel-count mismatches produce a bind-time error.")
330 Записывает в Info.Author значение PluginAuthor
331 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
332 Записывает в Info.DefaultInterface значение GetVertexInterface()
333 Записывает в Info.CategoryHierarchy значение { NodeCategories::Math }
334 Записывает в Info.Keywords значение CatMathPrivate::GetMultiplyCatKeywords()
335 Возвращает Info
```

<a id="sym-269391"></a>

## Metasound::FCatMultiplyOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 341 · function

```
TUniquePtr<IOperator> Metasound::FCatMultiplyOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 341–367

```
343 Объявляет — using namespace CatMathPrivate;
345 Объявляет — FChannelAgnosticTypeReadRef Primary = InParams.InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(InputOperand), InParams.OperatorSettings);
348 Объявляет — FChannelAgnosticTypeReadRef Second = InParams.InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>( METASOUND_GET_PARAM_NAME(SecondInput), InParams.OperatorSettings);
351 Объявляет — const int32 PrimaryChannels = Primary->NumChannels();
352 Объявляет — const int32 SecondChannels = Second->NumChannels();
353 Объявляет — const bool bIsBroadcastable = (SecondChannels == PrimaryChannels) || (SecondChannels == 1) || (PrimaryChannels == 1);
354 Если (!bIsBroadcastable)
356   Вызывает AddBuildError<FBuildErrorBase>( OutResults.Errors, CatMismatchErrorType, FText::Format( METASOUND_LOCTEXT("CatMultiplyCat_ChannelMismatchError", "Multiply (Audio): cannot multiply operands with {0} and {1} channels — channel counts differ and neither side is mono. Insert an audio Cast node upstream to match channel counts."), FText::AsNumber(PrimaryChannels), FText::AsNumber(SecondChannels)))
366 Возвращает MakeUnique<FCatMultiplyOperator>(InParams, MoveTemp(Primary), MoveTemp(Second))
```

<a id="sym-269392"></a>

## Metasound::FCatMultiplyOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 369 · function

```
void Metasound::FCatMultiplyOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 369–377

```
371 Объявляет — using namespace CatMathPrivate;
372 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputOperand), PrimaryOperand)
373 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(SecondInput), SecondOperand)
376 Вызывает UpdateCatFormat()
```

<a id="sym-269393"></a>

## Metasound::FCatMultiplyOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 379 · function

```
void Metasound::FCatMultiplyOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 379–383

```
381 Объявляет — using namespace CatMathPrivate;
382 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutCat), Output)
```

<a id="sym-269394"></a>

## Metasound::FCatMultiplyOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 385 · function

```
void Metasound::FCatMultiplyOperator::Reset(const FResetParams &)
```

Передаёт управление Output->Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Output->Zero()
```

<a id="sym-269395"></a>

## Metasound::FCatMultiplyOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 390 · function

```
void Metasound::FCatMultiplyOperator::Execute()
```

AST · строки 390–444

```
392 Если (bBindError)
395   Вызывает CatMathPrivate::CopyChannels(*PrimaryOperand, *Output)
396   Завершает вызов без значения
399 Объявляет — const FChannelAgnosticType& Primary = *PrimaryOperand;
400 Объявляет — const FChannelAgnosticType& Second = *SecondOperand;
401 Объявляет — const int32 NumOutputChannels = Output->NumChannels();
403 Объявляет — auto MultiplyInto = [](TArrayView<const float> A, TArrayView<const float> B, TArrayView<float> Dst) { const int32 NumSamples = FMath::Min3(A.Num(), B.Num(), Dst.Num()); Audio::ArrayMultiply( TArrayView<const float>(A.GetData(), NumSamples), TArrayView<const float>(B.GetData(), NumSamples), TArrayView<float>(Dst.GetData(), NumSamples)); };
412 Выбор ветви — switch (Strategy)
414   Ветка EOperandStrategy::BroadcastSecondMono
417     Объявляет — TArrayView<const float> SecondMono = Second.GetChannel(0);
418     Цикл — for (int32 ChIdx = 0; ChIdx < NumOutputChannels; ++ChIdx)
420       Вызывает MultiplyInto(Primary.GetChannel(ChIdx), SecondMono, Output->GetChannel(ChIdx))
422     Выходит из ближайшего цикла или switch — break;
424   Ветка EOperandStrategy::BroadcastPrimaryMono
427     Объявляет — TArrayView<const float> PrimaryMono = Primary.GetChannel(0);
428     Цикл — for (int32 ChIdx = 0; ChIdx < NumOutputChannels; ++ChIdx)
430       Вызывает MultiplyInto(PrimaryMono, Second.GetChannel(ChIdx), Output->GetChannel(ChIdx))
432     Выходит из ближайшего цикла или switch — break;
434   Ветка EOperandStrategy::SameChannels
435   Ветка default
437     Цикл — for (int32 ChIdx = 0; ChIdx < NumOutputChannels; ++ChIdx)
439       Вызывает MultiplyInto(Primary.GetChannel(ChIdx), Second.GetChannel(ChIdx), Output->GetChannel(ChIdx))
441     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-269396"></a>

## Metasound::FCatMultiplyOperator::Execute::__anon886036b70502

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 404 · function

```
Metasound::FCatMultiplyOperator::Execute::__anon886036b70502(TArrayView<const float> A, TArrayView<const float> B, TArrayView<float> Dst)
```

Лямбда AST · строки 404–410

```
403 Захват лямбды — []
405 Объявляет — const int32 NumSamples = FMath::Min3(A.Num(), B.Num(), Dst.Num());
406 Вызывает Audio::ArrayMultiply( TArrayView<const float>(A.GetData(), NumSamples), TArrayView<const float>(B.GetData(), NumSamples), TArrayView<float>(Dst.GetData(), NumSamples))
```

<a id="sym-269397"></a>

## Metasound::FCatMultiplyOperator::EvaluateStrategy

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMathNodes.cpp, строка 454 · function

```
void Metasound::FCatMultiplyOperator::EvaluateStrategy()
```

AST · строки 454–480

```
456 Объявляет — const int32 PrimaryChannels = PrimaryOperand->NumChannels();
457 Объявляет — const int32 SecondChannels = SecondOperand->NumChannels();
458 Если (SecondChannels == PrimaryChannels)
460   Записывает в Strategy значение EOperandStrategy::SameChannels
461   Записывает в bBindError значение false
463 Иначе
463   Если (SecondChannels == 1)
465     Записывает в Strategy значение EOperandStrategy::BroadcastSecondMono
466     Записывает в bBindError значение false
468   Иначе
468     Если (PrimaryChannels == 1)
470       Записывает в Strategy значение EOperandStrategy::BroadcastPrimaryMono
471       Записывает в bBindError значение false
473     Иначе
477       Записывает в bBindError значение true
478       Вызывает UE_LOGF(LogMetaSound, Warning, "Could not determine how to align channels for multiplication with channel counts %d and %d", PrimaryChannels, SecondChannels)
```

<a id="sym-269398"></a>

## Metasound::CatMixerPrivate::FCatMixerOperatorData::FCatMixerOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 31 · function

```
Metasound::CatMixerPrivate::FCatMixerOperatorData::FCatMixerOperatorData(const FName InToMixType,const int32 InNumInputs,const EMetasoundMixerFormatChoosingMethod InFormatChosingMethod,const EMetasoundChannelMapMonoUpmixMethod InUpMixMethod,const EMetasoundCatCastingMethod InCastingMethod)
```

AST · строки 31–33

```
32 Инициализирует — : ToMixType(InToMixType), NumInputs(InNumInputs), FormatChoosingMethod(InFormatChosingMethod), ChannelMapMonoUpmixMethod(InUpMixMethod), CatCastingMethod(InCastingMethod)
33 Пустое тело функции.
```

<a id="sym-269399"></a>

## Metasound::CatMixerPrivate::MakeCatInputVertexName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 47 · function

```
FName Metasound::CatMixerPrivate::MakeCatInputVertexName(const int32 InIndex)
```

AST · строки 47–52

```
49 Объявляет — FName Name = CatInputBaseName;
50 Вызывает Name.SetNumber(InIndex)
51 Возвращает Name
```

<a id="sym-269400"></a>

## Metasound::CatMixerPrivate::MakeGainInputVertexName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 54 · function

```
FName Metasound::CatMixerPrivate::MakeGainInputVertexName(const int32 InIndex)
```

AST · строки 54–59

```
56 Объявляет — FName Name = GainInputBaseName;
57 Вызывает Name.SetNumber(InIndex)
58 Возвращает Name
```

<a id="sym-269401"></a>

## Metasound::CatMixerPrivate::MakeInputCatVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 61 · function

```
FInputDataVertex Metasound::CatMixerPrivate::MakeInputCatVertex(const int32 InIndex,const FName InName,const FString & InFriendlyName)
```

AST · строки 61–66

```
63 Объявляет — const FName InputName = MakeCatInputVertexName(InIndex);
64 Объявляет — const FText InputDisplayName = METASOUND_LOCTEXT_FORMAT("In_DisplayName", "{0}", FText::FromString(FString::Printf(TEXT("%s %d"), *InName.ToString(), InIndex)));
65 Возвращает TInputDataVertex<FChannelAgnosticType>{InputName, FDataVertexMetadata{FText::FromString(*InFriendlyName), InputDisplayName}}
```

<a id="sym-269402"></a>

## Metasound::CatMixerPrivate::MakeInputGainVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 68 · function

```
FInputDataVertex Metasound::CatMixerPrivate::MakeInputGainVertex(const int32 InIndex,const FName InName,const FString & InFriendlyName)
```

AST · строки 68–73

```
70 Объявляет — const FName InputName = MakeGainInputVertexName(InIndex);
71 Объявляет — const FText InputDisplayName = METASOUND_LOCTEXT_FORMAT("In_DisplayName", "{0}", FText::FromString(FString::Printf(TEXT("%s %d"), *InName.ToString(), InIndex)));
72 Возвращает TInputDataVertex<float>{InputName, FDataVertexMetadata{ FText::FromString(*InFriendlyName), InputDisplayName }, 1.0f}
```

<a id="sym-269403"></a>

## Metasound::CatMixerPrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 75 · function

```
FVertexInterface Metasound::CatMixerPrivate::GetVertexInterface(const int32 InNumInputs,const FName InOutputFormat)
```

AST · строки 75–98

```
77 Объявляет — FInputVertexInterface InputInterface;
78 Цикл — for (int32 i = 0; i < InNumInputs; i++)
80   Вызывает InputInterface.Add(MakeInputCatVertex(i,CatInputBaseName, TEXT("Cat Input") ))
81   Вызывает InputInterface.Add(MakeInputGainVertex(i, GainInputBaseName, TEXT("Gain Input")))
84 Объявляет — FOutputVertexInterface OutputInterface;
85 Вызывает OutputInterface.Add( FOutputDataVertex( METASOUND_GET_PARAM_NAME(OutputCat), InOutputFormat, METASOUND_GET_PARAM_METADATA(OutputCat), EVertexAccessType::Reference) )
93 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269404"></a>

## Metasound::CatMixerPrivate::FindHighestInputType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 100 · function

```
const Audio::FChannelTypeFamily * Metasound::CatMixerPrivate::FindHighestInputType(const TArray<FChannelAgnosticTypeReadRef> & Inputs)
```

AST · строки 100–107

```
102 Если (const FChannelAgnosticTypeReadRef* Found = Algo::MaxElementBy(Inputs, [](const FChannelAgnosticTypeReadRef& i) { return i->NumChannels(); }) )
104   Возвращает &(*Found)->GetType()
106 Возвращает nullptr
```

<a id="sym-269405"></a>

## Metasound::CatMixerPrivate::FindHighestInputType::__anon51bfd31f0102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 102 · function

```
Metasound::CatMixerPrivate::FindHighestInputType::__anon51bfd31f0102(const FChannelAgnosticTypeReadRef& i)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает i->NumChannels()
```

<a id="sym-269406"></a>

## Metasound::CatMixerPrivate::FindLowestInputType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 108 · function

```
const Audio::FChannelTypeFamily * Metasound::CatMixerPrivate::FindLowestInputType(const TArray<FChannelAgnosticTypeReadRef> & Inputs)
```

AST · строки 108–115

```
110 Если (const FChannelAgnosticTypeReadRef* Found = Algo::MinElementBy(Inputs, [](const FChannelAgnosticTypeReadRef& i) { return i->NumChannels(); }) )
112   Возвращает &(*Found)->GetType()
114 Возвращает nullptr
```

<a id="sym-269407"></a>

## Metasound::CatMixerPrivate::FindLowestInputType::__anon51bfd31f0202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 110 · function

```
Metasound::CatMixerPrivate::FindLowestInputType::__anon51bfd31f0202(const FChannelAgnosticTypeReadRef& i)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — []
110 Возвращает i->NumChannels()
```

<a id="sym-269408"></a>

## Metasound::CatMixerPrivate::ChooseOutputFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 116 · function

```
const Audio::FChannelTypeFamily * Metasound::CatMixerPrivate::ChooseOutputFormat(const TArray<FChannelAgnosticTypeReadRef> & InOutputs,const Audio::IChannelTypeRegistry & InRegistry,const FCatMixerOperatorData & InOperatorData,const FMetasoundEnvironment & InEnvironment)
```

AST · строки 116–146

```
119 Объявляет — using enum EMetasoundMixerFormatChoosingMethod;
120 Выбор ветви — switch (InOperatorData.FormatChoosingMethod)
122   Ветка MetasoundOutput
124     Ветка препроцессора — #if 0 // This is in another followup CL
126       Объявляет — const int32 NumChannels = FMath::Clamp(InEnvironment.GetValue<int32>(Frontend::SourceInterface::Environment::AudioMixerNumChannels) , 1, AUDIO_MIXER_MAX_OUTPUT_CHANNELS);
130       Объявляет — TOptional<uint32> Mask = Audio::FChannelAgnosticUtils::FindChannelMaskFromAudioMixerNumChannels(NumChannels);
131       Если (!ensure(Mask.IsSet()))
133         Возвращает nullptr
137       Возвращает InRegistry.FindDiscreteChannelFromBitMask(*Mask).Get()
140   Ветка HighestInput
140     Возвращает FindHighestInputType(InOutputs)
141   Ветка LowestInput
141     Возвращает FindLowestInputType(InOutputs)
142   Ветка Custom
142     Возвращает InRegistry.FindChannel(InOperatorData.ToMixType)
143   Ветка default
143     Вызывает checkNoEntry()
145 Возвращает nullptr
```

<a id="sym-269409"></a>

## Metasound::CatMixerPrivate::ResolveOutputFormat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 147 · function

```
const Audio::FChannelTypeFamily * Metasound::CatMixerPrivate::ResolveOutputFormat(const TArray<FChannelAgnosticTypeReadRef> & InOutputs,const Audio::IChannelTypeRegistry & InRegistry,const FCatMixerOperatorData & InOperatorData,const FMetasoundEnvironment & InEnvironment)
```

AST · строки 147–155

```
150 Если (const Audio::FChannelTypeFamily* Found = ChooseOutputFormat(InOutputs, InRegistry, InOperatorData, InEnvironment ))
152   Возвращает InRegistry.FindConcreteChannel(Found->GetName())
154 Возвращает nullptr
```

<a id="sym-269410"></a>

## Metasound::FCatMixerOperator::FCatMixerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 161 · function

```
Metasound::FCatMixerOperator::FCatMixerOperator(TArray<FFloatReadRef> && InGains,TArray<FChannelAgnosticTypeReadRef> && InInputCat,FChannelAgnosticTypeWriteRef && InOutputCat,const FOperatorSettings & InSettings,const CatMixerPrivate::FCatMixerOperatorData & InOpData)
```

AST · строки 161–185

```
163 Инициализирует — : Gains(MoveTemp(InGains)) , Inputs(MoveTemp(InInputCat)) , Outputs(MoveTemp(InOutputCat)) , Settings(InSettings) , TranscodeScratch(InSettings, Outputs->GetType().GetName())
169 Вызывает PrevGains.Reset(Gains.Num())
170 Перебор — for (FFloatReadRef& Gain : Gains)
172   Вызывает PrevGains.Add(*Gain)
174 Перебор — for (FChannelAgnosticTypeReadRef& Input : Inputs)
176   Вызывает Transcoders.Emplace( Audio::FTranscoderResolver::Resolve( Input->GetType(), { .ToType = Outputs->GetType(), .TranscodeMethod = static_cast<Audio::EChannelTranscodeMethod>(InOpData.CatCastingMethod), .MixMethod = static_cast<Audio::EChannelMapMonoUpmixMethod>(InOpData.ChannelMapMonoUpmixMethod) }))
```

<a id="sym-269411"></a>

## Metasound::FCatMixerOperator::~FCatMixerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 186 · prototype

```
Metasound::FCatMixerOperator::~FCatMixerOperator()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269412"></a>

## Metasound::FCatMixerOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 188 · function

```
const FNodeClassMetadata & Metasound::FCatMixerOperator::GetNodeInfo()
```

Границы Ctags · строки 188–199

```
190 Объявляет — static const FName DefaultOutputFormat = TEXT("Cat");
191 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata ( FName(TEXT("CAT Mixer Node")), METASOUND_LOCTEXT("Metasound_CatMixerNodeDisplayName", "CAT Mixer Node"), METASOUND_LOCTEXT("Metasound_CatMixerNodeDescription", "CAT Mixer Node"), CatMixerPrivate::GetVertexInterface(1, DefaultOutputFormat) );
198 Возвращает Metadata
```

<a id="sym-269413"></a>

## Metasound::FCatMixerOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 201 · function

```
TUniquePtr<IOperator> Metasound::FCatMixerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 201–235

```
203 Объявляет — using namespace CatMixerPrivate;
205 Объявляет — const FCatMixerOperatorData* OperatorData = CastOperatorData<const FCatMixerOperatorData>(InParams.Node.GetOperatorData().Get());
206 Если (!OperatorData)
208   Возвращает MakeUnique<FNoOpOperator>()
212 Объявляет — TArray<FChannelAgnosticTypeReadRef> Inputs;
213 Объявляет — TArray<FFloatReadRef> Gains;
214 Цикл — for (int32 i = 0; i < OperatorData->NumInputs; ++i)
216   Вызывает Inputs.Emplace(InParams.InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>(MakeCatInputVertexName(i), InParams.OperatorSettings))
217   Вызывает Gains.Emplace(InParams.InputData.GetOrCreateDefaultDataReadReference<float>(MakeGainInputVertexName(i), InParams.OperatorSettings))
221 Объявляет — const Audio::FChannelTypeFamily* Resolved = ResolveOutputFormat(Inputs,Audio::GetChannelRegistry(), *OperatorData, InParams.Environment);
222 Если (!Resolved)
224   Возвращает MakeUnique<FNoOpOperator>()
228 Возвращает MakeUnique<FCatMixerOperator>( MoveTemp(Gains), MoveTemp(Inputs), FChannelAgnosticTypeWriteRef::CreateNew(InParams.OperatorSettings, Resolved->GetName()), InParams.OperatorSettings, *OperatorData )
```

<a id="sym-269414"></a>

## Metasound::FCatMixerOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 237 · function

```
void Metasound::FCatMixerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 237–245

```
239 Объявляет — using namespace CatMixerPrivate;
240 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
242   Вызывает InOutVertexData.BindReadVertex(MakeCatInputVertexName(i), Inputs[i])
243   Вызывает InOutVertexData.BindReadVertex(MakeGainInputVertexName(i), Gains[i])
```

<a id="sym-269415"></a>

## Metasound::FCatMixerOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 247 · function

```
void Metasound::FCatMixerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 247–251

```
249 Объявляет — using namespace CatMixerPrivate;
250 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputCat), Outputs)
```

<a id="sym-269416"></a>

## Metasound::FCatMixerOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 253 · function

```
void Metasound::FCatMixerOperator::Reset(const FResetParams &)
```

AST · строки 253–260

```
255 Вызывает Outputs->Zero()
256 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
258   Записывает в PrevGains[i] значение 0.f
```

<a id="sym-269417"></a>

## Metasound::FCatMixerOperator::MixInDiscreteCat

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 262 · function

```
void Metasound::FCatMixerOperator::MixInDiscreteCat(const FChannelAgnosticType & InSrc,FChannelAgnosticType & InDst,const float InStartGain,const float InEndGain)
```

AST · строки 262–275

```
265 Вызывает check(InSrc.NumChannels() == InDst.NumChannels())
266 Вызывает check(InSrc.IsA(InDst.GetType().GetName()))
268 Объявляет — const int32 NumChannels = InSrc.NumChannels();
269 Цикл — for (int32 i = 0; i < NumChannels; ++i)
271   Объявляет — TArrayView<float> Dst = InDst.GetChannel(i);
272   Объявляет — TArrayView<const float> Src = InSrc.GetChannel(i);
273   Вызывает Audio::ArrayMixIn(Src, Dst, InStartGain, InEndGain)
```

<a id="sym-269418"></a>

## Metasound::FCatMixerOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 277 · function

```
void Metasound::FCatMixerOperator::Execute()
```

AST · строки 277–302

```
279 Объявляет — using namespace Audio;
282 Вызывает Outputs->Zero()
284 Объявляет — const int32 NumFrames = Settings.GetNumFramesPerBlock();
285 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
287   Объявляет — const FChannelAgnosticTypeReadRef& Input = Inputs[i];
288   Объявляет — const float PrevGainValue = PrevGains[i];
289   Объявляет — const float GainValue = *Gains[i];
292   Объявляет — TStackArrayOfPointers<const float> Src = MakeMultiMonoPointersFromView(Input->GetRawMultiMono(), NumFrames, Input->NumChannels());
293   Объявляет — TStackArrayOfPointers<float> Dst = MakeMultiMonoPointersFromView(TranscodeScratch.GetRawMultiMono(), NumFrames, Outputs->NumChannels());
294   Вызывает Transcoders[i](Src, Dst, NumFrames)
298   Вызывает MixInDiscreteCat(TranscodeScratch, *Outputs , PrevGainValue, GainValue)
300   Записывает в PrevGains[i] значение GainValue
```

<a id="sym-269419"></a>

## Metasound::FCatMixerOperator::CreateNodeClassMetadata

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 314 · function

```
FNodeClassMetadata Metasound::FCatMixerOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 314–332

```
316 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { "CatAudioMixer", InOperatorName, FName() }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Mix }, { METASOUND_LOCTEXT("Metasound_AudioMixerKeyword", "Mixer") }, FNodeDisplayStyle{} };
331 Возвращает Metadata
```

<a id="sym-269420"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 338 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatMixerNode,FMetaSoundCatMixingNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269421"></a>

## FMetaSoundCatMixingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 342 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatMixingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 342–350

```
344 Объявляет — using namespace Metasound;
345 Объявляет — using namespace CatMixerPrivate;
346 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make( FMetasoundFrontendClassInterface::GenerateClassInterface( GetVertexInterface(NumInputs, CustomMixFormat ) ))
```

<a id="sym-269422"></a>

## FMetaSoundCatMixingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.cpp, строка 352 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatMixingNodeConfiguration::GetOperatorData() const
```

AST · строки 352–356

```
354 Объявляет — using namespace Metasound::CatMixerPrivate;
355 Возвращает MakeShared<FCatMixerOperatorData>(CustomMixFormat, NumInputs, FormatChoosingMethod, ChannelMapMonoUpmixMethod, CatCastingMethod)
```

<a id="sym-269423"></a>

## FMetaSoundCatMixingNodeConfiguration::FMetaSoundCatMixingNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.h, строка 26 · prototype

```
FMetaSoundCatMixingNodeConfiguration::FMetaSoundCatMixingNodeConfiguration()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269424"></a>

## FMetaSoundCatMixingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.h, строка 43 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatMixingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269421)

<a id="sym-269425"></a>

## FMetaSoundCatMixingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatMixerNode.h, строка 44 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatMixingNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269422)

<a id="sym-269426"></a>

## Metasound::NormalizedAzimuthToDegrees

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 26 · function

```
float Metasound::NormalizedAzimuthToDegrees(const float InNormalizedAzimuth)
```

AST · строки 26–46

```
28 Объявляет — float WrappedAzimuth = FMath::Fmod(InNormalizedAzimuth, 2.0f);
29 Если (WrappedAzimuth < 0.0f)
31   Обновляет WrappedAzimuth операцией += с 2.0f
35 Объявляет — float Degrees = (WrappedAzimuth - 0.5f) * 180.0f;
38 Записывает в Degrees значение FMath::Fmod(Degrees + 180.0f, 360.0f)
39 Если (Degrees < 0.0f)
41   Обновляет Degrees операцией += с 360.0f
43 Обновляет Degrees операцией -= с 180.0f
45 Возвращает Degrees
```

<a id="sym-269427"></a>

## Metasound::CatPannerPrivate::FCatPannerOperatorData::FCatPannerOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 59 · function

```
Metasound::CatPannerPrivate::FCatPannerOperatorData::FCatPannerOperatorData(const FName & InPanToTypeName,ECatPannerMethod InPannerMethod)
```

AST · строки 59–62

```
60 Инициализирует — : PanToTypeName(InPanToTypeName) , PannerMethod(InPannerMethod)
62 Пустое тело функции.
```

<a id="sym-269428"></a>

## Metasound::CatPannerPrivate::FCatPannerOperatorData::GetPanToType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 63 · function

```
const FName & Metasound::CatPannerPrivate::FCatPannerOperatorData::GetPanToType() const
```

Границы Ctags · строки 63–63

```
63 Возвращает PanToTypeName
```

<a id="sym-269429"></a>

## Metasound::CatPannerPrivate::FCatPannerOperatorData::GetPannerMethod

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 64 · function

```
ECatPannerMethod Metasound::CatPannerPrivate::FCatPannerOperatorData::GetPannerMethod() const
```

AST · строки 64–64

```
64 Возвращает PannerMethod
```

<a id="sym-269430"></a>

## Metasound::FCatPannerOperator::FCatPannerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 81 · function

```
Metasound::FCatPannerOperator::FCatPannerOperator(const FBuildOperatorParams & InParams,FAudioBufferReadRef && InAudio,FFloatReadRef && InAzimuth,FDiscreteChannelAgnosticTypeWriteRef && InCatOutput,const Audio::IDiscretePanner & InPanner,const FCatPannerOperatorData * InConfigData)
```

AST · строки 81–100

```
88 Инициализирует — : InputAudio(MoveTemp(InAudio)) , InputAzimuth(MoveTemp(InAzimuth)) , PannerMethod(InConfigData->GetPannerMethod()) , OutputPannedAudio(MoveTemp(InCatOutput)) , Settings(InParams.OperatorSettings) , Panner(InPanner)
95 Вызывает LastUpdateGainsPerChannel.SetNum(InCatOutput->NumChannels())
96 Цикл — for (int32 i = 0; i < InCatOutput->NumChannels(); ++i)
98   Записывает в LastUpdateGainsPerChannel[i] значение -1.f
```

<a id="sym-269431"></a>

## Metasound::FCatPannerOperator::~FCatPannerOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 102 · prototype

```
Metasound::FCatPannerOperator::~FCatPannerOperator()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269432"></a>

## Metasound::FCatPannerOperator::GetInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 104 · function

```
FVertexInterface Metasound::FCatPannerOperator::GetInterface(const FName OutputFormat)
```

AST · строки 104–123

```
106 Объявляет — using namespace CatPannerPrivate;
108 Объявляет — FInputVertexInterface InputInterface;
109 Вызывает InputInterface.Add(TInputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAudio)))
110 Вызывает InputInterface.Add(TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputAzimuth), 0.0f))
113 Объявляет — FOutputVertexInterface OutputInterface;
114 Вызывает OutputInterface.Add( FOutputDataVertex( METASOUND_GET_PARAM_NAME(OutputToCat), OutputFormat, METASOUND_GET_PARAM_METADATA(OutputToCat), EVertexAccessType::Reference) )
122 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269433"></a>

## Metasound::FCatPannerOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 125 · function

```
TUniquePtr<IOperator> Metasound::FCatPannerOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 125–172

```
127 Объявляет — using namespace CatPannerPrivate;
129 Объявляет — const FCatPannerOperatorData* ConfigData = CastOperatorData<const FCatPannerOperatorData>(InParams.Node.GetOperatorData().Get());
130 Если (!ConfigData)
132   Возвращает MakeUnique<FNoOpOperator>()
134 Объявляет — const FName PanToName = ConfigData->GetPanToType();
135 Объявляет — const Audio::FChannelTypeFamily* ConcretePanToType = Audio::GetChannelRegistry().FindConcreteChannel(PanToName);
136 Если (!ConcretePanToType)
138   Возвращает MakeUnique<FNoOpOperator>()
141 Объявляет — TDataReadReference<FAudioBuffer> InputAudio = InParams.InputData.GetOrCreateDefaultDataReadReference<FAudioBuffer>(METASOUND_GET_PARAM_NAME(InputAudio), InParams.OperatorSettings);
144 Объявляет — TDataReadReference<float> InputAzimuth = InParams.InputData.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputAzimuth), InParams.OperatorSettings);
149 Объявляет — TDataWriteReference<FDiscreteChannelAgnosticType> CatPin = FDiscreteChannelAgnosticTypeWriteRef::CreateNewDerivedAs<FDiscreteChannelAgnosticType>( ConcretePanToType->GetName(), Metasound::GetMetasoundDataTypeId<FDiscreteChannelAgnosticType>(), InParams.OperatorSettings, ConcretePanToType->GetName() );
158 Объявляет — const Audio::FChannelTypeFamily::FGetPannerParams Params;
159 Объявляет — const Audio::IDiscretePanner* InPanner = CatPin->GetType().GetPanner(Params);
160 Если (!InPanner)
162   Возвращает MakeUnique<FNoOpOperator>()
165 Возвращает MakeUnique<FCatPannerOperator>( InParams, MoveTemp(InputAudio), MoveTemp(InputAzimuth), MoveTemp(CatPin), *InPanner, ConfigData)
```

<a id="sym-269434"></a>

## Metasound::FCatPannerOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 174 · function

```
void Metasound::FCatPannerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 174–179

```
176 Объявляет — using namespace CatPannerPrivate;
177 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAudio) , InputAudio)
178 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAzimuth), InputAzimuth)
```

<a id="sym-269435"></a>

## Metasound::FCatPannerOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 181 · function

```
void Metasound::FCatPannerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 181–185

```
183 Объявляет — using namespace CatPannerPrivate;
184 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutputToCat), OutputPannedAudio)
```

<a id="sym-269436"></a>

## Metasound::FCatPannerOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 187 · function

```
void Metasound::FCatPannerOperator::Reset(const FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает Execute()
```

<a id="sym-269437"></a>

## Metasound::FCatPannerOperator::ApplyGains

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 192 · function

```
void Metasound::FCatPannerOperator::ApplyGains(const Audio::IDiscretePanner::FOutputParams & InOutput)
```

AST · строки 192–249

```
194 Объявляет — const FDiscreteChannelTypeFamily& Discrete = *OutputPannedAudio->GetType().Cast<FDiscreteChannelTypeFamily>();
196 Объявляет — const int32 InputSampleCount = InputAudio->Num();
198 Объявляет — auto ApplyGain = [](float& Prev, const float Current, TArrayView<const float> Src, TArrayView<float> Dst) { if (FMath::IsNearlyZero(Current)) { // Nothing so far and zero gain. No nothing. if (Prev < 0.f) { return; } // Zero start+end. (we can zero). if ( FMath::IsNearlyZero(Prev)) { FMemory::Memzero(Dst.GetData(), Dst.NumBytes()); return; } } // Special case if prev is 100% and current is 100%, just copy source out. if (FMath::IsNearlyEqual(Prev,1.0f) && FMath::IsNearlyEqual(Current,1.0f)) { FMemory::Memcpy(Dst.GetData(), Src.GetData(), Src.NumBytes()); } else { // Clamp previous >= 0 const float PrevClamped = FMath::Max(0,Prev); // Requires some kind of fade... Audio::ArrayFade(Src, PrevClamped, Current, Dst); } // Remember the gain as previous for next round. Prev = Current; };
235 Объявляет — const int32 NumChannels = OutputPannedAudio->NumChannels();
236 Цикл — for (int32 i = 0; i < NumChannels; ++i)
239   Объявляет — const Audio::IDiscretePanner::FPanResult* ActiveSpeaker = InOutput.Results.FindByPredicate( [i](const Audio::IDiscretePanner::FPanResult& PanResult) -> bool { check(PanResult.ChannelIndex != INDEX_NONE); return PanResult.ChannelIndex == i; });
246   Объявляет — const float TargetGain = ActiveSpeaker ? ActiveSpeaker->Gain : 0.f;
247   Вызывает ApplyGain(LastUpdateGainsPerChannel[i], TargetGain, *InputAudio, OutputPannedAudio->GetChannel(i))
```

<a id="sym-269438"></a>

## Metasound::FCatPannerOperator::ApplyGains::__anon8feed63e0102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 199 · function

```
Metasound::FCatPannerOperator::ApplyGains::__anon8feed63e0102(float& Prev, const float Current, TArrayView<const float> Src, TArrayView<float> Dst)
```

Лямбда AST · строки 199–232

```
198 Захват лямбды — []
200 Если (FMath::IsNearlyZero(Current))
203   Если (Prev < 0.f)
205     Завершает вызов без значения
209   Если ( FMath::IsNearlyZero(Prev))
211     Вызывает FMemory::Memzero(Dst.GetData(), Dst.NumBytes())
212     Завершает вызов без значения
217 Если (FMath::IsNearlyEqual(Prev,1.0f) && FMath::IsNearlyEqual(Current,1.0f))
219   Вызывает FMemory::Memcpy(Dst.GetData(), Src.GetData(), Src.NumBytes())
221 Иначе
224   Объявляет — const float PrevClamped = FMath::Max(0,Prev);
227   Вызывает Audio::ArrayFade(Src, PrevClamped, Current, Dst)
231 Записывает в Prev значение Current
```

<a id="sym-269439"></a>

## Metasound::FCatPannerOperator::ApplyGains::__anon8feed63e0202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 241 · function

```
bool Metasound::FCatPannerOperator::ApplyGains::__anon8feed63e0202(const Audio::IDiscretePanner::FPanResult& PanResult)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [i]
242 Вызывает check(PanResult.ChannelIndex != INDEX_NONE)
243 Возвращает PanResult.ChannelIndex == i
```

<a id="sym-269440"></a>

## Metasound::FCatPannerOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 252 · function

```
void Metasound::FCatPannerOperator::Execute()
```

AST · строки 252–274

```
257 Объявляет — const float AzimuthDegrees = NormalizedAzimuthToDegrees(*InputAzimuth);
262 Объявляет — Audio::IDiscretePanner::FOutputParams OutputParam;
263 Вызывает Panner.ComputeGains( { .AzimuthDegrees = AzimuthDegrees, .ElevationDegrees = 0.f, .bAllowAzimuthMirroring = true }, OutputParam )
273 Вызывает ApplyGains(OutputParam)
```

<a id="sym-269441"></a>

## Metasound::FCatPannerOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 276 · function

```
FNodeClassMetadata Metasound::FCatPannerOperator::GetNodeInfo()
```

AST · строки 276–296

```
278 Объявляет — using namespace CatPannerPrivate;
279 Объявляет — static const FName DefaultFormat(TEXT("Cat:Stereo2Dot0"));
280 Объявляет — static const FText MissingText = LOCTEXT("ExampleCatPannerPromptIfMissing", "Enable the MetaSoundExperimental Plugin");
281 Объявляет — static const FText NodeNameText = LOCTEXT("CatPannerNodeName", "Azimuth Panner");
282 Объявляет — static const FText NodeDescText = LOCTEXT("CatPannerNodeNameDescription", "A Node that does an azimuthal pan to an output CAT type");
284 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "CatPannerOperator", "" }, 1, // Major version 0, // Minor version NodeNameText, NodeDescText, TEXT("UE"), // Author MissingText, // Prompt if missing GetInterface(DefaultFormat), {} }
```

<a id="sym-269442"></a>

## Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 311 · prototype

```
Metasound::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FCatPannerNode,FMetaSoundCatPannerNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
register node config.
```

<a id="sym-269443"></a>

## UMetasoundCatAzimuthalChannelOptionsHelper::GetAzimuthalChannelOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 314 · function

```
TArray<FPropertyTextFName> UMetasoundCatAzimuthalChannelOptionsHelper::GetAzimuthalChannelOptions()
```

AST · строки 314–330

```
316 Объявляет — using namespace Audio;
317 Объявляет — TArray<TSharedRef<const FChannelTypeFamily>> AllFormats = Audio::GetChannelRegistry().GetAllChannelFormats();
318 Объявляет — TArray<FPropertyTextFName> FormatsOptions;
319 Перебор — for (TSharedRef Format : AllFormats)
321   Если (const FDiscreteChannelTypeFamily* Discrete = Format->Cast<FDiscreteChannelTypeFamily>())
323     Если (Discrete->GetPanner() != nullptr)
325       Вызывает FormatsOptions.Emplace(Format->GetName(), FText::FromString(Format->GetFriendlyName()))
329 Возвращает FormatsOptions
```

<a id="sym-269444"></a>

## FMetaSoundCatPannerNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 332 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatPannerNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 332–335

```
334 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(Metasound::FCatPannerOperator::GetInterface(this->PanToType)))
```

<a id="sym-269445"></a>

## FMetaSoundCatPannerNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatPannerNode.cpp, строка 337 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatPannerNodeConfiguration::GetOperatorData() const
```

AST · строки 337–340

```
339 Возвращает MakeShared<Metasound::CatPannerPrivate::FCatPannerOperatorData>(PanToType, PanningMethod)
```

<a id="sym-269446"></a>

## Metasound::FCatTestingNodePrivate::MakeClassInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 23 · function

```
FVertexInterface Metasound::FCatTestingNodePrivate::MakeClassInterface(const FName Format)
```

AST · строки 23–37

```
25 Объявляет — const Audio::FChannelTypeFamily* Found = Audio::GetChannelRegistry().FindConcreteChannel(Format);
26 Если (!Found)
28   Возвращает {}
30 Объявляет — FInputVertexInterface InputInterface;
31 Объявляет — FOutputVertexInterface OutputInterface;
32 Вызывает OutputInterface.Add(TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputCat)))
33 Возвращает { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269447"></a>

## Metasound::FCatTestingNodePrivate::FCatTestingOperatorData::FCatTestingOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 46 · function

```
Metasound::FCatTestingNodePrivate::FCatTestingOperatorData::FCatTestingOperatorData(const FName & InToTypeName)
```

AST · строки 46–48

```
47 Инициализирует — : ToTypeName(InToTypeName)
48 Пустое тело функции.
```

<a id="sym-269448"></a>

## Metasound::FCatTestingNodePrivate::FCatTestingOperatorData::GetToType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 49 · function

```
const FName & Metasound::FCatTestingNodePrivate::FCatTestingOperatorData::GetToType() const
```

Границы Ctags · строки 49–52

```
51 Возвращает ToTypeName
```

<a id="sym-269449"></a>

## Metasound::FCatTestingOperator::FCatTestingOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 64 · function

```
Metasound::FCatTestingOperator::FCatTestingOperator(const FBuildOperatorParams & InParams,const FName InConcreteFormat)
```

AST · строки 64–69

```
65 Инициализирует — : SampleRate(InParams.OperatorSettings.GetSampleRate()) , NumFramesPerBlock(InParams.OperatorSettings.GetNumFramesPerBlock()) , Outputs(FChannelAgnosticTypeWriteRef::CreateNew(InParams.OperatorSettings, InConcreteFormat)) , Settings(InParams.OperatorSettings)
69 Пустое тело функции.
```

<a id="sym-269450"></a>

## Metasound::FCatTestingOperator::~FCatTestingOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 70 · prototype

```
Metasound::FCatTestingOperator::~FCatTestingOperator()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269451"></a>

## Metasound::FCatTestingOperator::DeclareVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 72 · function

```
const FVertexInterface & Metasound::FCatTestingOperator::DeclareVertexInterface()
```

Границы Ctags · строки 72–87

```
74 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { using namespace FCatTestingNodePrivate; const FInputVertexInterface InputInterface; const FOutputVertexInterface OutputInterface { TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputCat)) }; return FVertexInterface(InputInterface, OutputInterface); };
85 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
86 Возвращает DefaultInterface
```

<a id="sym-269452"></a>

## Metasound::FCatTestingOperator::DeclareVertexInterface::__anonfb9c34580102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 75 · function

```
FVertexInterface Metasound::FCatTestingOperator::DeclareVertexInterface::__anonfb9c34580102()
```

Лямбда AST · строки 75–83

```
74 Захват лямбды — []
76 Объявляет — using namespace FCatTestingNodePrivate;
77 Объявляет — const FInputVertexInterface InputInterface;
78 Объявляет — const FOutputVertexInterface OutputInterface { TOutputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputCat)) };
82 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269453"></a>

## Metasound::FCatTestingOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 89 · function

```
TUniquePtr<IOperator> Metasound::FCatTestingOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 89–108

```
91 Объявляет — using namespace FCatTestingNodePrivate;
93 Объявляет — const FCatTestingOperatorData* TestingOperatorData = CastOperatorData<const FCatTestingOperatorData>(InParams.Node.GetOperatorData().Get());
94 Если (!TestingOperatorData)
96   Возвращает TUniquePtr<FNoOpOperator>()
98 Объявляет — const Audio::FChannelTypeFamily* Concrete = Audio::GetChannelRegistry().FindConcreteChannel(TestingOperatorData->GetToType());
99 Если (!Concrete)
101   Возвращает TUniquePtr<FNoOpOperator>()
104 Возвращает MakeUnique<FCatTestingOperator>( InParams, Concrete->GetName() )
```

<a id="sym-269454"></a>

## Metasound::FCatTestingOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 110 · function

```
void Metasound::FCatTestingOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-269455"></a>

## Metasound::FCatTestingOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 113 · function

```
void Metasound::FCatTestingOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindWriteVertex с аргументами FCatTestingNodePrivate::OutputCatName, Outputs. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает InOutVertexData.BindWriteVertex(FCatTestingNodePrivate::OutputCatName, Outputs)
```

<a id="sym-269456"></a>

## Metasound::FCatTestingOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 118 · function

```
void Metasound::FCatTestingOperator::Reset(const FResetParams &)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает Execute()
```

<a id="sym-269457"></a>

## Metasound::FCatTestingOperator::MakeTone

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 123 · function

```
float Metasound::FCatTestingOperator::MakeTone(TArrayView<float> InBuffer,const int32 InFreq) const
```

AST · строки 123–136

```
125 Объявляет — float* Dst = InBuffer.GetData();
126 Объявляет — const float PhaseStep = SampleRate / InFreq;
126 Операция — ;
127 Объявляет — float Phase = 0.f;
129 Цикл — for (int32 Remaining = InBuffer.Num(); Remaining > 0; Remaining--)
131   Записывает в *Dst++ значение FMath::Sin(Phase * UE_TWO_PI)
132   Обновляет Phase операцией += с PhaseStep
133   Записывает в Phase значение Phase - static_cast<int32>(Phase)
135 Возвращает Phase
```

<a id="sym-269458"></a>

## Metasound::FCatTestingOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 138 · function

```
void Metasound::FCatTestingOperator::Execute()
```

AST · строки 138–148

```
140 Вызывает check(NumFramesPerBlock == Outputs->NumFrames())
143 Объявляет — const int32 NumChannels = Outputs->NumChannels();
143 Операция — ;
144 Цикл — for (int32 i = 0, Freq = 110; i < NumChannels; ++i, Freq *=2)
146   Вызывает MakeTone(Outputs->GetChannel(i),Freq)
```

<a id="sym-269459"></a>

## Metasound::FCatTestingOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 150 · function

```
const FNodeClassMetadata & Metasound::FCatTestingOperator::GetNodeInfo()
```

Границы Ctags · строки 150–163

```
153 Объявляет — auto CreateNodeClassMetadataMultiChan = []() -> FNodeClassMetadata { const FName OperatorName = TEXT("CAT Testing Node"); const FText NodeDisplayName = METASOUND_LOCTEXT("CatTestingNodeDisplayName", "CAT Testing Node"); const FText NodeDescription = METASOUND_LOCTEXT("CatTestingNodeDescription", "CAT Testing Node"); const FVertexInterface NodeInterface = DeclareVertexInterface(); return CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface); };
161 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadataMultiChan();
162 Возвращает Metadata
```

<a id="sym-269460"></a>

## Metasound::FCatTestingOperator::GetNodeInfo::__anonfb9c34580202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 154 · function

```
FNodeClassMetadata Metasound::FCatTestingOperator::GetNodeInfo::__anonfb9c34580202()
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — []
155 Объявляет — const FName OperatorName = TEXT("CAT Testing Node");
156 Объявляет — const FText NodeDisplayName = METASOUND_LOCTEXT("CatTestingNodeDisplayName", "CAT Testing Node");
157 Объявляет — const FText NodeDescription = METASOUND_LOCTEXT("CatTestingNodeDescription", "CAT Testing Node");
158 Объявляет — const FVertexInterface NodeInterface = DeclareVertexInterface();
159 Возвращает CreateNodeClassMetadata(OperatorName, NodeDisplayName, NodeDescription, NodeInterface)
```

<a id="sym-269461"></a>

## Metasound::FCatTestingOperator::CreateNodeClassMetadata

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 172 · function

```
FNodeClassMetadata Metasound::FCatTestingOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 172–190

```
174 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, InOperatorName, StandardNodes::AudioVariant }, 1, // Major Version 0, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, {}, { METASOUND_LOCTEXT("Metasound_CatTestingNode", "Cat Testing") }, FNodeDisplayStyle{} };
189 Возвращает Metadata
```

<a id="sym-269462"></a>

## FMetaSoundCatTestingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 200 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatTestingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 200–204

```
203 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(Metasound::FCatTestingNodePrivate::MakeClassInterface(ToType)))
```

<a id="sym-269463"></a>

## FMetaSoundCatTestingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.cpp, строка 206 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatTestingNodeConfiguration::GetOperatorData() const
```

AST · строки 206–209

```
208 Возвращает MakeShared<Metasound::FCatTestingNodePrivate::FCatTestingOperatorData>(ToType)
```

<a id="sym-269464"></a>

## FMetaSoundCatTestingNodeConfiguration::FMetaSoundCatTestingNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.h, строка 15 · prototype

```
FMetaSoundCatTestingNodeConfiguration::FMetaSoundCatTestingNodeConfiguration()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269465"></a>

## FMetaSoundCatTestingNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.h, строка 21 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatTestingNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269462)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269466"></a>

## FMetaSoundCatTestingNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatTestingNode.h, строка 24 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatTestingNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269463)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269467"></a>

## Metasound::Experimental::FFileWriteError::~FFileWriteError

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 38 · prototype

```
Metasound::Experimental::FFileWriteError::~FFileWriteError()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269468"></a>

## Metasound::Experimental::FFileWriteError::FFileWriteError

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 40 · function

```
Metasound::Experimental::FFileWriteError::FFileWriteError(const FNode & InNode,const FString & InFilename)
```

Передаёт управление AddNode с аргументами InNode. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 40–48

```
47 Вызывает AddNode(InNode)
```

<a id="sym-269469"></a>

## Metasound::Experimental::WaveWriterOperatorPrivate::GetNameCache

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 57 · function

```
TSharedPtr<FNumberedFileCache> Metasound::Experimental::WaveWriterOperatorPrivate::GetNameCache()
```

AST · строки 57–64

```
59 Объявляет — static const TCHAR* WaveExt = TEXT(".wav");
62 Объявляет — static TSharedPtr<FNumberedFileCache> NumberedFileCacheSP = MakeShared<FNumberedFileCache>(*FPaths::AudioCaptureDir(), WaveExt, IFileManager::Get());
63 Возвращает NumberedFileCacheSP
```

<a id="sym-269470"></a>

## Metasound::Experimental::WaveWriterOperatorPrivate::GetDefaultFileName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 66 · function

```
const FString & Metasound::Experimental::WaveWriterOperatorPrivate::GetDefaultFileName()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static const FString DefaultFileName = TEXT("Output");
69 Возвращает DefaultFileName
```

<a id="sym-269471"></a>

## Metasound::Experimental::FCatWaveWriterOperator::FCatWaveWriterOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 76 · function

```
Metasound::Experimental::FCatWaveWriterOperator::FCatWaveWriterOperator(const FBuildOperatorParams & InParams,FChannelAgnosticTypeReadRef && InAudioBuffers,FBoolReadRef && InEnabled,const TSharedPtr<FNumberedFileCache,ESPMode::ThreadSafe> & InNumberedFileCache,FStringReadRef && InFilenamePrefix)
```

AST · строки 76–87

```
77 Инициализирует — : AudioInputs{MoveTemp(InAudioBuffers)} , Enabled{MoveTemp(InEnabled)} , NumberedFileCacheSP{InNumberedFileCache} , FileNamePrefix{MoveTemp(InFilenamePrefix)} , SampleRate{InParams.OperatorSettings.GetSampleRate()} , NumInputFrames{InParams.OperatorSettings.GetNumFramesPerBlock()}
85 Записывает в NumInputChannels значение AudioInputs->NumChannels()
86 Вызывает InterleaveBuffer.SetNumZeroed(NumInputChannels * NumInputFrames)
```

<a id="sym-269472"></a>

## Metasound::Experimental::FCatWaveWriterOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 89 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-269473"></a>

## Metasound::Experimental::FCatWaveWriterOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 90 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::BindOutputs(FOutputVertexInterfaceData &)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-269474"></a>

## Metasound::Experimental::FCatWaveWriterOperator::DeclareVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 92 · function

```
const FVertexInterface & Metasound::Experimental::FCatWaveWriterOperator::DeclareVertexInterface()
```

Границы Ctags · строки 92–111

```
94 Объявляет — auto CreateDefaultInterface = []()-> FVertexInterface { using namespace WaveWriterOperatorPrivate; using namespace WaveWriterVertexNames; // inputs const FInputVertexInterface InputInterface( TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(InFilenamePrefixPin), GetDefaultFileName()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InEnabledPin), true), TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InCatPin)) ); const FOutputVertexInterface OutputInterface; return FVertexInterface(InputInterface, OutputInterface); };
109 Объявляет — static const FVertexInterface DefaultInterface = CreateDefaultInterface();
110 Возвращает DefaultInterface
```

<a id="sym-269475"></a>

## Metasound::Experimental::FCatWaveWriterOperator::DeclareVertexInterface::__anon9f2bffca0102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 95 · function

```
FVertexInterface Metasound::Experimental::FCatWaveWriterOperator::DeclareVertexInterface::__anon9f2bffca0102()
```

Лямбда AST · строки 95–107

```
94 Захват лямбды — []
96 Объявляет — using namespace WaveWriterOperatorPrivate;
97 Объявляет — using namespace WaveWriterVertexNames;
100 Объявляет — const FInputVertexInterface InputInterface( TInputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(InFilenamePrefixPin), GetDefaultFileName()), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InEnabledPin), true), TInputDataVertex<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME_AND_METADATA(InCatPin)) );
105 Объявляет — const FOutputVertexInterface OutputInterface;
106 Возвращает FVertexInterface(InputInterface, OutputInterface)
```

<a id="sym-269476"></a>

## Metasound::Experimental::FCatWaveWriterOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 113 · function

```
const FNodeClassMetadata & Metasound::Experimental::FCatWaveWriterOperator::GetNodeInfo()
```

Границы Ctags · строки 113–123

```
115 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata ( FName(TEXT("Cat Wave Writer")), METASOUND_LOCTEXT("Metasound_CatWaveWriterNodeMultiChannelDisplayName", "Wave Writer Channel Agnostic"), METASOUND_LOCTEXT("Metasound_CatWaveWriterNodeMultiDescription", "Write a CAT audio signal to disk"), DeclareVertexInterface() );
122 Возвращает Metadata
```

<a id="sym-269477"></a>

## Metasound::Experimental::FCatWaveWriterOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 125 · prototype

```
TUniquePtr<IOperator> Metasound::Experimental::FCatWaveWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0270.md#sym-269483)

<a id="sym-269478"></a>

## Metasound::Experimental::FCatWaveWriterOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 127 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::Execute()
```

AST · строки 127–146

```
130 Если (!bIsEnabled && *Enabled)
132   Вызывает Enable()
135 Иначе
135   Если (bIsEnabled && !*Enabled)
137     Вызывает Disable()
141 Если (Writer && *Enabled && NumInputChannels > 0)
143   Вызывает Audio::FChannelAgnosticUtils::Interleave(*AudioInputs, InterleaveBuffer)
144   Вызывает Writer->Write(InterleaveBuffer)
```

<a id="sym-269479"></a>

## Metasound::Experimental::FCatWaveWriterOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 148 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 148–154

```
150 Если (bIsEnabled)
152   Вызывает Disable()
```

<a id="sym-269480"></a>

## Metasound::Experimental::FCatWaveWriterOperator::CreateNodeClassMetadata

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 157 · function

```
FNodeClassMetadata Metasound::Experimental::FCatWaveWriterOperator::CreateNodeClassMetadata(const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface)
```

AST · строки 157–174

```
159 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { StandardNodes::Namespace, InOperatorName, StandardNodes::AudioVariant }, 1, // Major Version 1, // Minor Version InDisplayName, InDescription, PluginAuthor, PluginNodeMissingPrompt, InDefaultInterface, { NodeCategories::Io }, { METASOUND_LOCTEXT("Metasound_AudioMixerKeyword", "Writer") }, FNodeDisplayStyle{} };
173 Возвращает Metadata
```

<a id="sym-269481"></a>

## Metasound::Experimental::FCatWaveWriterOperator::Enable

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 176 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::Enable()
```

AST · строки 176–187

```
178 Если (ensure(!bIsEnabled) && NumInputChannels > 0)
180   Записывает в bIsEnabled значение true
181   Объявляет — const FString Filename = NumberedFileCacheSP->GenerateNextNumberedFilename(*FileNamePrefix);
182   Если (TUniquePtr<FArchive> Stream {IFileManager::Get().CreateFileWriter(*Filename, IO_WRITE) }; Stream.IsValid() )
184     Записывает в Writer значение MakeUnique<Audio::FSimpleWaveWriter>(MoveTemp(Stream), SampleRate, NumInputChannels, true)
```

<a id="sym-269482"></a>

## Metasound::Experimental::FCatWaveWriterOperator::Disable

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 188 · function

```
void Metasound::Experimental::FCatWaveWriterOperator::Disable()
```

AST · строки 188–196

```
190 Если (ensure(bIsEnabled))
192   Записывает в bIsEnabled значение false
193   Вызывает Writer.Reset()
194   Записывает в NumInputChannels значение 0
```

<a id="sym-269483"></a>

## Metasound::Experimental::FCatWaveWriterOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 210 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FCatWaveWriterOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 210–225

```
212 Объявляет — using namespace WaveWriterOperatorPrivate;
213 Объявляет — using namespace WaveWriterVertexNames;
215 Объявляет — const FOperatorSettings& Settings = InParams.OperatorSettings;
216 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
218 Возвращает MakeUnique<FCatWaveWriterOperator>( InParams, InputData.GetOrCreateDefaultDataReadReference<FChannelAgnosticType>(METASOUND_GET_PARAM_NAME(InCatPin), Settings), InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InEnabledPin), Settings), GetNameCache(), InputData.GetOrCreateDefaultDataReadReference<FString>(METASOUND_GET_PARAM_NAME(InFilenamePrefixPin), Settings) )
```

<a id="sym-269484"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundCatWaveWriterNode.cpp, строка 228 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE(FCatWaveWriterNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-269485"></a>

## Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeInputVertexName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 28 · function

```
FName Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeInputVertexName(int32 InIndex)
```

AST · строки 28–33

```
30 Объявляет — FName Name = InputBaseName;
31 Вызывает Name.SetNumber(InIndex)
32 Возвращает Name
```

<a id="sym-269486"></a>

## Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeInputDataVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 35 · function

```
FInputDataVertex Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeInputDataVertex(int32 InIndex)
```

AST · строки 35–40

```
37 Объявляет — FName InputName = MakeInputVertexName(InIndex);
38 Объявляет — const FText InputDisplayName = METASOUND_LOCTEXT_FORMAT("In_DisplayName", "In {0}", InIndex);
39 Возвращает TInputDataVertex<FTrigger>{InputName, FDataVertexMetadata{InputTooltip, InputDisplayName}}
```

<a id="sym-269487"></a>

## Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeOutputVertexName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 45 · function

```
FName Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeOutputVertexName(int32 OutOutdex)
```

AST · строки 45–50

```
47 Объявляет — FName Name = OutputBaseName;
48 Вызывает Name.SetNumber(OutOutdex)
49 Возвращает Name
```

<a id="sym-269488"></a>

## Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeOutputDataVertex

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 52 · function

```
FOutputDataVertex Metasound::Experimental::ExampleNodeConfigurationPrivate::MakeOutputDataVertex(int32 OutOutdex)
```

AST · строки 52–57

```
54 Объявляет — FName OutputName = MakeOutputVertexName(OutOutdex);
55 Объявляет — const FText OutputDisplayName = METASOUND_LOCTEXT_FORMAT("Out_DisplayName", "Out {0}", OutOutdex);
56 Возвращает TOutputDataVertex<FTrigger>{OutputName, FDataVertexMetadata{OutputTooltip, OutputDisplayName}}
```

<a id="sym-269489"></a>

## Metasound::Experimental::ExampleNodeConfigurationPrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 62 · function

```
FVertexInterface Metasound::Experimental::ExampleNodeConfigurationPrivate::GetVertexInterface(int32 InNumInputs,int32 InNumOutputs)
```

AST · строки 62–81

```
64 Объявляет — FInputVertexInterface InputInterface;
65 Цикл — for (int32 i = 0; i < InNumInputs; i++)
67   Вызывает InputInterface.Add(MakeInputDataVertex(i))
70 Объявляет — FOutputVertexInterface OutputInterface;
71 Цикл — for (int32 i = 0; i < InNumOutputs; i++)
73   Вызывает OutputInterface.Add(MakeOutputDataVertex(i))
76 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269490"></a>

## Metasound::Experimental::FExampleOperatorData::FExampleOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 98 · function

```
Metasound::Experimental::FExampleOperatorData::FExampleOperatorData(const FString & InString)
```

AST · строки 98–101

```
99 Инициализирует — : String(InString)
100 Пустое тело функции.
```

<a id="sym-269491"></a>

## Metasound::Experimental::FExampleOperatorData::GetString

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 103 · function

```
const FString & Metasound::Experimental::FExampleOperatorData::GetString() const
```

Границы Ctags · строки 103–106

```
105 Возвращает String
```

<a id="sym-269492"></a>

## Metasound::Experimental::FExampleConfigurableOperator::FExampleConfigurableOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 119 · function

```
Metasound::Experimental::FExampleConfigurableOperator::FExampleConfigurableOperator(const FString & InString,TArray<TDataReadReference<FTrigger>> InInputTriggers,TArray<TDataWriteReference<FTrigger>> InOutputTriggers)
```

AST · строки 119–124

```
120 Инициализирует — : InputTriggers(MoveTemp(InInputTriggers)) , OutputTriggers(MoveTemp(InOutputTriggers))
123 Вызывает UE_LOGF(LogMetaSound, Display, "Did the configurable string make it: %ls", *InString)
```

<a id="sym-269493"></a>

## Metasound::Experimental::FExampleConfigurableOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 126 · function

```
void Metasound::Experimental::FExampleConfigurableOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 126–134

```
128 Объявляет — using namespace ExampleNodeConfigurationPrivate;
130 Цикл — for (int32 i = 0; i < InputTriggers.Num(); i++)
132   Вызывает InOutVertexData.BindReadVertex(MakeInputVertexName(i), InputTriggers[i])
```

<a id="sym-269494"></a>

## Metasound::Experimental::FExampleConfigurableOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 136 · function

```
void Metasound::Experimental::FExampleConfigurableOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 136–144

```
138 Объявляет — using namespace ExampleNodeConfigurationPrivate;
140 Цикл — for (int32 i = 0; i < OutputTriggers.Num(); i++)
142   Вызывает InOutVertexData.BindReadVertex(MakeOutputVertexName(i), OutputTriggers[i])
```

<a id="sym-269495"></a>

## Metasound::Experimental::FExampleConfigurableOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 146 · function

```
void Metasound::Experimental::FExampleConfigurableOperator::Execute()
```

AST · строки 146–168

```
150 Если (OutputTriggers.Num() > 0)
152   Перебор — for (const TDataWriteReference<FTrigger>& OutputTrigger : OutputTriggers)
154     Вызывает OutputTrigger->AdvanceBlock()
156   Перебор — for (const TDataReadReference<FTrigger>& InputTrigger : InputTriggers)
158     Вызывает InputTrigger->ExecuteBlock( [](int32, int32) {}, [this](int32 InStartFrame, int32 InEndFrame) { int32 OutputIndex = FMath::RandRange(0, OutputTriggers.Num() - 1); OutputTriggers[OutputIndex]->TriggerFrame(InStartFrame); } )
```

<a id="sym-269496"></a>

## Metasound::Experimental::FExampleConfigurableOperator::Execute::__anon88e20dc60102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 159 · function

```
Metasound::Experimental::FExampleConfigurableOperator::Execute::__anon88e20dc60102(int32, int32)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Пустое тело функции.
```

<a id="sym-269497"></a>

## Metasound::Experimental::FExampleConfigurableOperator::Execute::__anon88e20dc60202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 161 · function

```
Metasound::Experimental::FExampleConfigurableOperator::Execute::__anon88e20dc60202(int32 InStartFrame, int32 InEndFrame)
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [this]
162 Объявляет — int32 OutputIndex = FMath::RandRange(0, OutputTriggers.Num() - 1);
163 Вызывает OutputTriggers[OutputIndex]->TriggerFrame(InStartFrame)
```

<a id="sym-269498"></a>

## Metasound::Experimental::FExampleConfigurableOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 170 · function

```
void Metasound::Experimental::FExampleConfigurableOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 170–176

```
172 Перебор — for (const TDataWriteReference<FTrigger>& OutputTrigger : OutputTriggers)
174   Вызывает OutputTrigger->Reset()
```

<a id="sym-269499"></a>

## Metasound::Experimental::FExampleConfigurableOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 178 · function

```
FNodeClassMetadata Metasound::Experimental::FExampleConfigurableOperator::GetNodeInfo()
```

AST · строки 178–193

```
180 Объявляет — using namespace ExampleNodeConfigurationPrivate;
181 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "ConfigurableOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("ExampleConfigurableNodeName", "A Configurable Node"), METASOUND_LOCTEXT("ExampleConfigurableNodeDescription", "A Node which shows how to make a configurable node for yourself."), TEXT("UE"), // Author METASOUND_LOCTEXT("ExampleConfigurablePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing ExampleNodeConfigurationPrivate::GetVertexInterface(1 /* default num inputs */, 1 /* default num outputs */), {} }
```

<a id="sym-269500"></a>

## Metasound::Experimental::FExampleConfigurableOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 195 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FExampleConfigurableOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 195–260

```
197 Объявляет — using namespace ExampleNodeConfigurationPrivate;
205 Объявляет — FString ConfiguredString = TEXT("Nope");
206 Если (const FExampleOperatorData* ExampleConfig = CastOperatorData<const FExampleOperatorData>(InParams.Node.GetOperatorData().Get()))
208   Записывает в ConfiguredString значение ExampleConfig->GetString()
218 Объявляет — const FVertexInterface& NodeInterface = InParams.Node.GetVertexInterface();
222 Объявляет — TArray<TDataReadReference<FTrigger>> InputTriggers;
223 Объявляет — int32 InputIndex = 0;
224 Цикл с условием — while (true)
226   Объявляет — FVertexName VertexName = MakeInputVertexName(InputIndex);
227   Если (NodeInterface.ContainsInputVertex(VertexName))
229     Вызывает InputTriggers.Add(InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(VertexName, InParams.OperatorSettings))
231   Иначе
233     Выходит из ближайшего цикла или switch — break;
235   Операция — InputIndex++
238 Объявляет — TArray<TDataWriteReference<FTrigger>> OutputTriggers;
239 Объявляет — int32 OutputIndex = 0;
240 Цикл с условием — while (true)
242   Объявляет — FVertexName VertexName = MakeOutputVertexName(OutputIndex);
243   Если (NodeInterface.ContainsOutputVertex(VertexName))
245     Вызывает OutputTriggers.Add(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InParams.OperatorSettings))
247   Иначе
249     Выходит из ближайшего цикла или switch — break;
251   Операция — OutputIndex++
255 Возвращает MakeUnique<FExampleConfigurableOperator>( ConfiguredString, MoveTemp(InputTriggers), MoveTemp(OutputTriggers) )
```

<a id="sym-269501"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 270 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FExampleConfigurableNode,FMetaSoundExperimentalExampleNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

Комментарий исходника

```
The node extension must be registered along with the node.
```

<a id="sym-269502"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::FWidgetExampleConfigurableOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 278 · function

```
Metasound::Experimental::FWidgetExampleConfigurableOperator::FWidgetExampleConfigurableOperator(const TSharedPtr<const FWidgetExampleOperatorData> & InOperatorData)
```

AST · строки 278–282

```
279 Инициализирует — : OperatorData(InOperatorData) , FloatOut(FFloatWriteRef::CreateNew())
281 Пустое тело функции.
```

<a id="sym-269503"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 284 · function

```
void Metasound::Experimental::FWidgetExampleConfigurableOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 284–288

```
286 Объявляет — using namespace ExampleNodeConfigurationPrivate;
287 Вызывает InOutVertexData.BindWriteVertex(METASOUND_GET_PARAM_NAME(OutFloat), FloatOut)
```

<a id="sym-269504"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 290 · function

```
void Metasound::Experimental::FWidgetExampleConfigurableOperator::Execute()
```

AST · строки 290–293

```
292 Записывает в *FloatOut значение OperatorData->MyFloat
```

<a id="sym-269505"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 295 · function

```
const FVertexInterface & Metasound::Experimental::FWidgetExampleConfigurableOperator::GetVertexInterface()
```

Границы Ctags · строки 295–306

```
297 Объявляет — using namespace ExampleNodeConfigurationPrivate;
298 Объявляет — static const FVertexInterface Interface( FInputVertexInterface(), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutFloat)) ) );
305 Возвращает Interface
```

<a id="sym-269506"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 308 · function

```
FNodeClassMetadata Metasound::Experimental::FWidgetExampleConfigurableOperator::GetNodeInfo()
```

AST · строки 308–323

```
310 Объявляет — using namespace ExampleNodeConfigurationPrivate;
311 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "WidgetConfigurableOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("WidgetExampleConfigurableNodeName", "A Widget Configurable Node"), METASOUND_LOCTEXT("WidgetExampleConfigurableNodeDescription", "A Node which shows how to make a configurable node with a custom details customization for yourself."), TEXT("UE"), // Author METASOUND_LOCTEXT("WidgetExampleConfigurablePromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing GetVertexInterface(), {} }
```

<a id="sym-269507"></a>

## Metasound::Experimental::FWidgetExampleConfigurableOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 325 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FWidgetExampleConfigurableOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 325–337

```
327 Объявляет — using namespace ExampleNodeConfigurationPrivate;
329 Если (const FWidgetExampleOperatorData* ExampleConfig = CastOperatorData<const FWidgetExampleOperatorData>(InParams.Node.GetOperatorData().Get()))
331   Возвращает MakeUnique<FWidgetExampleConfigurableOperator>( StaticCastSharedPtr<const FWidgetExampleOperatorData>(InParams.Node.GetOperatorData()) )
336 Возвращает nullptr
```

<a id="sym-269508"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 348 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE_AND_CONFIGURATION(FWidgetExampleConfigurableNode,FMetaSoundWidgetExampleNodeConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-1544)

<a id="sym-269509"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::FMetaSoundExperimentalExampleNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 351 · function

```
FMetaSoundExperimentalExampleNodeConfiguration::FMetaSoundExperimentalExampleNodeConfiguration()
```

AST · строки 351–356

```
352 Инициализирует — : String("YES!") , NumInputs(1) , NumOutputs(1)
355 Пустое тело функции.
```

<a id="sym-269510"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 358 · function

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundExperimentalExampleNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

AST · строки 358–363

```
360 Объявляет — using namespace Metasound::Experimental::ExampleNodeConfigurationPrivate;
362 Возвращает TInstancedStruct<FMetasoundFrontendClassInterface>::Make(FMetasoundFrontendClassInterface::GenerateClassInterface(GetVertexInterface(NumInputs, NumOutputs)))
```

<a id="sym-269511"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 365 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundExperimentalExampleNodeConfiguration::GetOperatorData() const
```

AST · строки 365–369

```
368 Возвращает MakeShared<Metasound::Experimental::FExampleOperatorData>(String)
```

<a id="sym-269512"></a>

## FMetaSoundWidgetExampleNodeConfiguration::FMetaSoundWidgetExampleNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 371 · function

```
FMetaSoundWidgetExampleNodeConfiguration::FMetaSoundWidgetExampleNodeConfiguration()
```

AST · строки 371–375

```
372 Инициализирует — : MyFloat(0.5f) , OperatorData(MakeShared<Metasound::Experimental::FWidgetExampleOperatorData>(MyFloat))
374 Пустое тело функции.
```

<a id="sym-269513"></a>

## FMetaSoundWidgetExampleNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleNodeConfiguration.cpp, строка 377 · function

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundWidgetExampleNodeConfiguration::GetOperatorData() const
```

AST · строки 377–381

```
379 Записывает в OperatorData->MyFloat значение MyFloat
380 Возвращает OperatorData
```

<a id="sym-269514"></a>

## Metasound::FMyExampleBaseType::GetDataTypeName

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 33 · function

```
const FName & Metasound::FMyExampleBaseType::GetDataTypeName() const
```

Границы Ctags · строки 33–33

```
33 Возвращает TypeName
```

<a id="sym-269515"></a>

## Metasound::FMyExampleBaseType::GetDataTypeId

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 34 · function

```
const void * Metasound::FMyExampleBaseType::GetDataTypeId() const
```

AST · строки 34–34

```
34 Возвращает TypeId
```

<a id="sym-269516"></a>

## Metasound::FMyExampleBaseType::FMyExampleBaseType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 36 · function

```
Metasound::FMyExampleBaseType::FMyExampleBaseType(const FName InTypeName,const void * InTypeId)
```

AST · строки 36–39

```
37 Инициализирует — : TypeName(InTypeName) , TypeId(InTypeId)
39 Пустое тело функции.
```

<a id="sym-269517"></a>

## Metasound::FMyExampleBaseType::~FMyExampleBaseType

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 40 · prototype

```
Metasound::FMyExampleBaseType::~FMyExampleBaseType()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269518"></a>

## Metasound::FMyExampleBaseType::DoSomething

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 41 · function

```
void Metasound::FMyExampleBaseType::DoSomething() const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает checkNoEntry()
```

<a id="sym-269519"></a>

## Metasound::FMyExampleBaseType::CreateNew

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 42 · prototype

```
TSharedRef<FMyExampleBaseType,ESPMode::NotThreadSafe> Metasound::FMyExampleBaseType::CreateNew(const FOperatorSettings &)
```

[Разбор связанной реализации](symbols-0270.md#sym-269524)

<a id="sym-269520"></a>

## Metasound::FConcreteTypeA::FConcreteTypeA

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 49 · function

```
Metasound::FConcreteTypeA::FConcreteTypeA(const FOperatorSettings &)
```

AST · строки 49–51

```
50 Инициализирует — : FMyExampleBaseType(TEXT("ConcreteTypeA"), &Token)
51 Пустое тело функции.
```

<a id="sym-269521"></a>

## Metasound::FConcreteTypeA::DoSomething

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 53 · function

```
void Metasound::FConcreteTypeA::DoSomething() const
```

AST · строки 53–56

```
55 Вызывает UE_LOGF(LogTemp, Display, "DoSomething 'A' Version: %ls", *GetDataTypeName().ToString())
```

<a id="sym-269522"></a>

## Metasound::FConcreteTypeB::FConcreteTypeB

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 62 · function

```
Metasound::FConcreteTypeB::FConcreteTypeB(const FOperatorSettings &)
```

AST · строки 62–65

```
63 Инициализирует — : FMyExampleBaseType(TEXT("ConcreteTypeB"), &Token)
64 Пустое тело функции.
```

<a id="sym-269523"></a>

## Metasound::FConcreteTypeB::DoSomething

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 67 · function

```
void Metasound::FConcreteTypeB::DoSomething() const
```

AST · строки 67–70

```
69 Вызывает UE_LOGF(LogTemp, Display, "DoSomething 'B' Version: %ls", *GetDataTypeName().ToString())
```

<a id="sym-269524"></a>

## Metasound::FMyExampleBaseType::CreateNew

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 73 · function

```
TSharedRef<FMyExampleBaseType,ESPMode::NotThreadSafe> Metasound::FMyExampleBaseType::CreateNew(const FOperatorSettings & InSettings)
```

AST · строки 73–77

```
76 Возвращает MakeShared<FConcreteTypeA, ESPMode::NotThreadSafe>(InSettings)
```

<a id="sym-269525"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 84 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(FMyExampleBaseType,void,true)
```

[Одноимённые определения макроса](macros.md#macro-334)

Комментарий исходника

```
2. Declare the base class as Polymorphic type. (Declaring the base class as void if this is the base class itself, marking as Abstract).
```

<a id="sym-269526"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 89 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(FConcreteTypeA,FMyExampleBaseType,false)
```

[Одноимённые определения макроса](macros.md#macro-334)

Комментарий исходника

```
2a. Declare the concrete class a poly type (Declaring the base class as the abstract type above, and marking this as not-abstract).;
```

<a id="sym-269527"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 94 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(FConcreteTypeB,FMyExampleBaseType,false)
```

[Одноимённые определения макроса](macros.md#macro-334)

Комментарий исходника

```
2b. Declare the other concrete class a poly type (Declaring the base class as the abstract type above, and marking this as not-abstract).;
```

<a id="sym-269528"></a>

## Metasound::ExamplePolymorphicDataTypeNodePrivate::__anon24c4b1000102

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 102 · function

```
bool Metasound::ExamplePolymorphicDataTypeNodePrivate::__anon24c4b1000102()
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — []
104 Вызывает REGISTER_METASOUND_POLY_TYPE(FMyExampleBaseType)
105 Вызывает REGISTER_METASOUND_POLY_TYPE(FConcreteTypeA)
106 Вызывает REGISTER_METASOUND_POLY_TYPE(FConcreteTypeB)
107 Возвращает true
```

<a id="sym-269529"></a>

## Metasound::ExamplePolymorphicDataTypeNodePrivate::GetVertexInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 116 · function

```
FVertexInterface Metasound::ExamplePolymorphicDataTypeNodePrivate::GetVertexInterface()
```

AST · строки 116–132

```
122 Объявляет — FInputVertexInterface InputInterface;
123 Вызывает InputInterface.Add( TInputDataVertex<FMyExampleBaseType>{ METASOUND_GET_PARAM_NAME_AND_METADATA(InputRef) })
124 Вызывает InputInterface.Add( TInputDataVertex<FTrigger>{ METASOUND_GET_PARAM_NAME_AND_METADATA(InputTrigger) })
126 Объявляет — FOutputVertexInterface OutputInterface;
127 Возвращает FVertexInterface { MoveTemp(InputInterface), MoveTemp(OutputInterface) }
```

<a id="sym-269530"></a>

## Metasound::FExamplePolymorphicTypedOperator::FExamplePolymorphicTypedOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 143 · function

```
Metasound::FExamplePolymorphicTypedOperator::FExamplePolymorphicTypedOperator(const TDataReadReference<FMyExampleBaseType> & InInputRef,const FTriggerReadRef & InInputTrigger)
```

AST · строки 143–149

```
146 Инициализирует — : InputRef(InInputRef) , InputTrigger(InInputTrigger)
148 Пустое тело функции.
```

<a id="sym-269531"></a>

## Metasound::FExamplePolymorphicTypedOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 152 · function

```
void Metasound::FExamplePolymorphicTypedOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 152–157

```
154 Объявляет — using namespace ExamplePolymorphicDataTypeNodePrivate;
155 Вызывает InOutVertexData.BindReadVertex( METASOUND_GET_PARAM_NAME(InputRef), InputRef)
156 Вызывает InOutVertexData.BindReadVertex( METASOUND_GET_PARAM_NAME(InputTrigger), InputTrigger)
```

<a id="sym-269532"></a>

## Metasound::FExamplePolymorphicTypedOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 160 · function

```
void Metasound::FExamplePolymorphicTypedOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 160–164

```
162 Объявляет — using namespace ExamplePolymorphicDataTypeNodePrivate;
```

<a id="sym-269533"></a>

## Metasound::FExamplePolymorphicTypedOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 166 · function

```
void Metasound::FExamplePolymorphicTypedOperator::Execute()
```

AST · строки 166–177

```
169 Вызывает InputTrigger->ExecuteBlock( [](int32, int32) {}, [this](int32, int32) { // ... call the virtual base function. InputRef->DoSomething(); } )
```

<a id="sym-269534"></a>

## Metasound::FExamplePolymorphicTypedOperator::Execute::__anon24c4b1000202

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 170 · function

```
Metasound::FExamplePolymorphicTypedOperator::Execute::__anon24c4b1000202(int32, int32)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Пустое тело функции.
```

<a id="sym-269535"></a>

## Metasound::FExamplePolymorphicTypedOperator::Execute::__anon24c4b1000302

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 172 · function

```
Metasound::FExamplePolymorphicTypedOperator::Execute::__anon24c4b1000302(int32, int32)
```

Лямбда AST · строки 172–175

```
171 Захват лямбды — [this]
174 Вызывает InputRef->DoSomething()
```

<a id="sym-269536"></a>

## Metasound::FExamplePolymorphicTypedOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 179 · function

```
void Metasound::FExamplePolymorphicTypedOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-269537"></a>

## Metasound::FExamplePolymorphicTypedOperator::GetNodeInfo

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 183 · function

```
FNodeClassMetadata Metasound::FExamplePolymorphicTypedOperator::GetNodeInfo()
```

AST · строки 183–198

```
185 Объявляет — using namespace ExamplePolymorphicDataTypeNodePrivate;
186 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "PolymorphicOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("ExamplePolymorphicNodeName", "An Example Polymoprhic Node"), METASOUND_LOCTEXT("ExamplePolymorphicDescription", "An Example Polymorphic Node"), TEXT("UE"), // Author METASOUND_LOCTEXT("ExamplePolymorphicPromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing GetVertexInterface(), {} }
```

<a id="sym-269538"></a>

## Metasound::FExamplePolymorphicTypedOperator::GetOrCreateDefaultReadReference

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 201 · function

```
TDataReadReference<FMyExampleBaseType> Metasound::FExamplePolymorphicTypedOperator::GetOrCreateDefaultReadReference(const FBuildOperatorParams & InParams)
```

AST · строки 201–214

```
203 Объявляет — using namespace ExamplePolymorphicDataTypeNodePrivate;
206 Если (InParams.InputData.IsVertexBound(METASOUND_GET_PARAM_NAME(InputRef)))
208   Возвращает InParams.InputData.GetDataReadReference<FMyExampleBaseType>(METASOUND_GET_PARAM_NAME(InputRef))
213 Возвращает TDataReadReference<FMyExampleBaseType>::CreateNew(InParams.OperatorSettings)
```

<a id="sym-269539"></a>

## Metasound::FExamplePolymorphicTypedOperator::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 216 · function

```
TUniquePtr<IOperator> Metasound::FExamplePolymorphicTypedOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 216–231

```
218 Объявляет — using namespace ExamplePolymorphicDataTypeNodePrivate;
221 Объявляет — TDataReadReference<FMyExampleBaseType> Ref = GetOrCreateDefaultReadReference(InParams);
224 Объявляет — FTriggerReadRef Trigger = InParams.InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTrigger), InParams.OperatorSettings);
227 Возвращает MakeUnique<FExamplePolymorphicTypedOperator>( Ref, Trigger )
```

<a id="sym-269540"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExamplePolymorphicDataTypeNode.cpp, строка 237 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FExamplePolyNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

Комментарий исходника

```
The node extension must be registered along with the node.
```

<a id="sym-269541"></a>

## Metasound::Experimental::ExampleWeightedSumNodePrivate::MakeClassInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 30 · function

```
FClassInterface Metasound::Experimental::ExampleWeightedSumNodePrivate::MakeClassInterface()
```

AST · строки 30–53

```
32 Возвращает CreateClassInterface ( FSubInterfaceDescription { "Inputs", // Name of sub interface 1, // Minimum number of instances 1000, // Maximum number of instances 2 // Default number of instances }, FSubInterface { "Inputs", // Name of sub interface // Vertices in sub interface TInputVariantVertex<bool, int32, float>{METASOUND_GET_PARAM_NAME(InputValue), VariantName, METASOUND_GET_PARAM_METADATA(InputValue), false, 2, 3.f}, TInputDataVertex<float>{METASOUND_GET_PARAM_NAME(InputWeight), METASOUND_GET_PARAM_METADATA(InputWeight), 1.f} }, TOutputVariantVertex<bool, int32, float>{METASOUND_GET_PARAM_NAME(OutputSum), VariantName, METASOUND_GET_PARAM_METADATA(OutputSum)} )
```

<a id="sym-269542"></a>

## Metasound::Experimental::TExampleWeightedSumOperator::TExampleWeightedSumOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 60 · function

```
Metasound::Experimental::TExampleWeightedSumOperator::TExampleWeightedSumOperator(TArray<TDataReadReference<float>> InInputWeights,TArray<TDataReadReference<VariantType>> InInputValues,TDataWriteReference<VariantType> InOutSum)
```

AST · строки 60–70

```
64 Инициализирует — : InputWeights(MoveTemp(InInputWeights)) , InputValues(MoveTemp(InInputValues)) , OutSum(MoveTemp(InOutSum))
68 Вызывает check(InputWeights.Num() == InputValues.Num())
69 Вызывает Execute()
```

<a id="sym-269543"></a>

## Metasound::Experimental::TExampleWeightedSumOperator::BindInputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 72 · function

```
void Metasound::Experimental::TExampleWeightedSumOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 72–77

```
74 Объявляет — using namespace ExampleWeightedSumNodePrivate;
75 Вызывает InOutVertexData.BindSubInterfaceVertices("Inputs", METASOUND_GET_PARAM_NAME(InputValue), InputValues)
76 Вызывает InOutVertexData.BindSubInterfaceVertices("Inputs", METASOUND_GET_PARAM_NAME(InputWeight), InputWeights)
```

<a id="sym-269544"></a>

## Metasound::Experimental::TExampleWeightedSumOperator::BindOutputs

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 79 · function

```
void Metasound::Experimental::TExampleWeightedSumOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 79–83

```
81 Объявляет — using namespace ExampleWeightedSumNodePrivate;
82 Вызывает InOutVertexData.BindVertex(METASOUND_GET_PARAM_NAME(OutputSum), OutSum)
```

<a id="sym-269545"></a>

## Metasound::Experimental::TExampleWeightedSumOperator::Execute

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 85 · function

```
void Metasound::Experimental::TExampleWeightedSumOperator::Execute()
```

AST · строки 85–132

```
87 Объявляет — float Sum = 0.f;
88 Объявляет — const int32 NumInputs = InputWeights.Num();
90 Если (std::is_same_v<VariantType, bool>)
93   Цикл — for (int32 i = 0; i < NumInputs; i++)
95     Если (*InputValues[i])
97       Обновляет Sum операцией += с *InputWeights[i]
103   Если (Sum >= 0.5f)
105     Записывает в *OutSum значение true
107   Иначе
109     Записывает в *OutSum значение false
112 Иначе
115   Цикл — for (int32 i = 0; i < NumInputs; i++)
117     Обновляет Sum операцией += с *InputValues[i] * *InputWeights[i]
120   Если (std::is_same_v<VariantType, int32>)
123     Записывает в *OutSum значение FMath::RoundToInt(Sum)
125   Иначе
128     Записывает в *OutSum значение Sum
```

<a id="sym-269546"></a>

## Metasound::Experimental::TExampleWeightedSumOperator::Reset

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 134 · function

```
void Metasound::Experimental::TExampleWeightedSumOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Execute()
```

<a id="sym-269547"></a>

## Metasound::Experimental::FExampleWeightedSumNode::FFactory::CreateOperator

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 154 · function

```
TUniquePtr<IOperator> Metasound::Experimental::FExampleWeightedSumNode::FFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 154–225

```
156 Объявляет — using namespace ExampleWeightedSumNodePrivate;
158 Объявляет — const FVertexInterface& NodeInterface = InParams.Node.GetVertexInterface();
163 Объявляет — const FName VariantTypeName = NodeInterface.GetOutputVertex(METASOUND_GET_PARAM_NAME(OutputSum)).DataTypeName;
164 Если (VariantTypeName.IsNone() || VariantTypeName == GVariantDataTypeName)
168   Возвращает {}
173 Объявляет — TArray<TDataReadReference<float>> InputWeights = InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<float>( "Inputs", // Name of sub interface METASOUND_GET_PARAM_NAME(InputWeight), // Name of vertex on sub interface InParams.OperatorSettings);
188 Если (GetMetasoundDataTypeName<bool>() == VariantTypeName)
190   Возвращает MakeUnique<TExampleWeightedSumOperator<bool>>( MoveTemp(InputWeights), InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<bool>( "Inputs", // Name of sub interface METASOUND_GET_PARAM_NAME(InputValue), // Name of vertex on sub interface InParams.OperatorSettings), TDataWriteReference<bool>::CreateNew())
198 Иначе
198   Если (GetMetasoundDataTypeName<int32>() == VariantTypeName)
200     Возвращает MakeUnique<TExampleWeightedSumOperator<int32>>( MoveTemp(InputWeights), InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<int32>( "Inputs", // Name of sub interface METASOUND_GET_PARAM_NAME(InputValue), // Name of vertex on sub interface InParams.OperatorSettings), TDataWriteReference<int32>::CreateNew())
208   Иначе
208     Если (GetMetasoundDataTypeName<float>() == VariantTypeName)
210       Возвращает MakeUnique<TExampleWeightedSumOperator<float>>( MoveTemp(InputWeights), InParams.InputData.GetOrCreateDefaultSubInterfaceDataReadReferences<float>( "Inputs", // Name of sub interface METASOUND_GET_PARAM_NAME(InputValue), // Name of vertex on sub interface InParams.OperatorSettings), TDataWriteReference<float>::CreateNew())
218     Иначе
222       Вызывает checkNoEntry()
223       Возвращает {}
```

<a id="sym-269548"></a>

## Metasound::Experimental::FExampleWeightedSumNode::FExampleWeightedSumNode

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 229 · function

```
Metasound::Experimental::FExampleWeightedSumNode::FExampleWeightedSumNode(const FNodeData & InNodeData,const TSharedRef<const FNodeClassMetadata> & InClassMetadata)
```

AST · строки 229–232

```
230 Инициализирует — : FBasicNode(InNodeData, InClassMetadata)
231 Пустое тело функции.
```

<a id="sym-269549"></a>

## Metasound::Experimental::FExampleWeightedSumNode::CreateNodeClassMetadata

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 235 · function

```
FNodeClassMetadata Metasound::Experimental::FExampleWeightedSumNode::CreateNodeClassMetadata()
```

AST · строки 235–250

```
237 Объявляет — using namespace ExampleWeightedSumNodePrivate;
238 Возвращает FNodeClassMetadata { FNodeClassName{ "Experimental", "ConfigurableWeightedSumOperator", "" }, 1, // Major version 0, // Minor version METASOUND_LOCTEXT("ExampleConfigurableWeightedSumNodeName", "Weighted Sum (Example Node)"), METASOUND_LOCTEXT("ExampleConfigurableWeightedSumNodeDescription", "A Node which shows how to make a configurable node for yourself using subinterfaces and variant vertices."), TEXT("UE"), // Author METASOUND_LOCTEXT("ExampleConfigurableWeightedSumPromptIfMissing", "Enable the MetaSoundExperimental Plugin"), // Prompt if missing MakeClassInterface(), {} }
```

<a id="sym-269550"></a>

## Metasound::Experimental::FExampleWeightedSumNode::GetDefaultOperatorFactory

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 252 · function

```
FOperatorFactorySharedRef Metasound::Experimental::FExampleWeightedSumNode::GetDefaultOperatorFactory() const
```

AST · строки 252–255

```
254 Возвращает MakeShared<FFactory>()
```

<a id="sym-269551"></a>

## Metasound::Experimental::METASOUND_REGISTER_NODE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExampleWeightedSumNode.cpp, строка 263 · prototype

```
Metasound::Experimental::METASOUND_REGISTER_NODE(FExampleWeightedSumNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

Комментарий исходника

```
If using SubInterface or VariantVertex in the class interface of a node, the FMetasoundDynamicInterfaceNodeConfiguration will automatically
be applied.
```

<a id="sym-269552"></a>

## MetasoundExperimentalRuntimePrivate::GetPluginContentPath

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.cpp, строка 13 · function

```
FString MetasoundExperimentalRuntimePrivate::GetPluginContentPath()
```

AST · строки 13–23

```
15 Если (const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("MetasoundExperimental")); Plugin.IsValid())
17   Возвращает Plugin->GetContentDir()
21 Объявляет — const FString ContentPath = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Runtime/Experimental/MetasoundExperimental/Content"));
21 Операция — ;
22 Возвращает ContentPath
```

<a id="sym-269553"></a>

## FMetasoundExperimentalRuntimeModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.cpp, строка 26 · function

```
void FMetasoundExperimentalRuntimeModule::StartupModule()
```

AST с фрагментами · строки 26–31

```
28 Вызывает FModuleManager::Get().LoadModule("AudioExperimentalRuntime")
29 Вызывает RegisteredDataSchemas.Append(Metasound::LoadChannelAgnosticDataSchemas(MetasoundExperimentalRuntimePrivate::GetPluginContentPath()))
30 Операция — METASOUND_REGISTER_ITEMS_IN_MODULE
```

<a id="sym-269554"></a>

## FMetasoundExperimentalRuntimeModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.cpp, строка 33 · function

```
void FMetasoundExperimentalRuntimeModule::ShutdownModule()
```

AST с фрагментами · строки 33–37

```
35 Вызывает Metasound::UnloadChannelAgnosticDataSchemas(RegisteredDataSchemas)
36 Операция — METASOUND_UNREGISTER_ITEMS_IN_MODULE
```

<a id="sym-269555"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.cpp, строка 40 · prototype

```
METASOUND_IMPLEMENT_MODULE_REGISTRATION_LIST IMPLEMENT_MODULE(FMetasoundExperimentalRuntimeModule,MetasoundExperimentalRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-269556"></a>

## FMetasoundExperimentalRuntimeModule::StartupModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.h, строка 13 · prototype

```
void FMetasoundExperimentalRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269553)

Комментарий исходника

```
~ Begin IModuleInterface API
```

<a id="sym-269557"></a>

## FMetasoundExperimentalRuntimeModule::ShutdownModule

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Private/MetasoundExperimentalRuntimeModule.h, строка 14 · prototype

```
void FMetasoundExperimentalRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269554)

<a id="sym-269558"></a>

## UMetasoundCatAzimuthalChannelOptionsHelper::GetAzimuthalChannelOptions

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundCatPannerNode.h, строка 17 · prototype

```
TArray<FPropertyTextFName> UMetasoundCatAzimuthalChannelOptionsHelper::GetAzimuthalChannelOptions()
```

[Разбор связанной реализации](symbols-0270.md#sym-269443)

<a id="sym-269559"></a>

## FMetaSoundCatPannerNodeConfiguration::FMetaSoundCatPannerNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundCatPannerNode.h, строка 36 · prototype

```
FMetaSoundCatPannerNodeConfiguration::FMetaSoundCatPannerNodeConfiguration()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269560"></a>

## FMetaSoundCatPannerNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundCatPannerNode.h, строка 47 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundCatPannerNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269444)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269561"></a>

## FMetaSoundCatPannerNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundCatPannerNode.h, строка 50 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundCatPannerNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269445)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269562"></a>

## Metasound::NormalizedAzimuthToDegrees

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundCatPannerNode.h, строка 57 · prototype

```
float Metasound::NormalizedAzimuthToDegrees(const float InNormalizedAzimuth)
```

[Разбор связанной реализации](symbols-0270.md#sym-269426)

Комментарий исходника

```
Normalization utility.
```

<a id="sym-269563"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::FMetaSoundExperimentalExampleNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 20 · prototype

```
FMetaSoundExperimentalExampleNodeConfiguration::FMetaSoundExperimentalExampleNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269509)

<a id="sym-269564"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::OverrideDefaultInterface

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 32 · prototype

```
TInstancedStruct<FMetasoundFrontendClassInterface> FMetaSoundExperimentalExampleNodeConfiguration::OverrideDefaultInterface(const FMetasoundFrontendClass & InNodeClass) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269510)

Комментарий исходника

```
Get the current interface for the class based upon the node extension
```

<a id="sym-269565"></a>

## FMetaSoundExperimentalExampleNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 35 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundExperimentalExampleNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269511)

Комментарий исходника

```
Pass data down to the operator.
```

<a id="sym-269566"></a>

## Metasound::Experimental::FWidgetExampleOperatorData::FWidgetExampleOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 45 · function

```
Metasound::Experimental::FWidgetExampleOperatorData::FWidgetExampleOperatorData(const float & InFloat)
```

AST · строки 45–48

```
46 Инициализирует — : MyFloat(InFloat)
47 Пустое тело функции.
```

<a id="sym-269567"></a>

## FMetaSoundWidgetExampleNodeConfiguration::FMetaSoundWidgetExampleNodeConfiguration

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 59 · prototype

```
FMetaSoundWidgetExampleNodeConfiguration::FMetaSoundWidgetExampleNodeConfiguration()
```

[Разбор связанной реализации](symbols-0270.md#sym-269512)

<a id="sym-269568"></a>

## FMetaSoundWidgetExampleNodeConfiguration::GetOperatorData

Plugins/Experimental/MetasoundExperimental/Source/MetasoundExperimentalRuntime/Public/MetasoundExampleNodeConfiguration.h, строка 64 · prototype

```
TSharedPtr<const Metasound::IOperatorData> FMetaSoundWidgetExampleNodeConfiguration::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269513)

<a id="sym-269569"></a>

## FGDKPlatformDLC::FGDKPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 33 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FGDKPlatformDLC::FGDKPlatformDLC()
```

AST · строки 33–37

```
34 Инициализирует — : CurrentStoreContext(nullptr)
36 Записывает в UserLoginChangedDelegateHandle значение FCoreDelegates::OnUserLoginChangedEvent.AddRaw(this, &FGDKPlatformDLC::OnUserLoginChanged)
```

<a id="sym-269570"></a>

## FGDKPlatformDLC::~FGDKPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 40 · function

```
FGDKPlatformDLC::~FGDKPlatformDLC()
```

AST · строки 40–47

```
42 Если (IsInitialized())
44   Вызывает Shutdown()
46 Вызывает FCoreDelegates::OnUserLoginChangedEvent.Remove(UserLoginChangedDelegateHandle)
```

<a id="sym-269571"></a>

## FGDKPlatformDLC::BeginInitializeInternal

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 49 · function

```
void FGDKPlatformDLC::BeginInitializeInternal()
```

AST · строки 49–157

```
51 Вызывает check(ProcessingState == EProcessingState::Idle)
52 Записывает в ProcessingState значение EProcessingState::Initializing
54 Записывает в InitFuture значение Async(EAsyncExecution::Thread, [this]() { if (ProcessingState == EProcessingState::Destroying) { return; } // read configuration GConfig->GetBool(ConfigSectionName, TEXT("AutoMountDLC"), bAutoMountDLC, GEngineIni); GConfig->GetBool(ConfigSectionName, TEXT("AutoMountExistingDLC"), bAutoMountExistingDLC, GEngineIni); GConfig->GetBool(ConfigSectionName, TEXT("AutoMountPakFiles"), bAutoMountPakFiles, GEngineIni); GConfig->GetBool(ConfigSectionName, TEXT("AutoMountPlugin"), bAutoMountPlugin, GEngineIni); GConfig->GetBool(ConfigSectionName, TEXT("AutoMountAgeRestricted"), bAutoMountAgeRestricted, GEngineIni); // make sure the package manifest module is loaded IGDKPackageManifestModule::Get(); // select the default store user TArray<FGDKUserHandle> AllUsers = IGDKRuntimeModule::Get().GetAllUserHandles(); if (AllUsers.Num() > 0) { SetStoreUserHandle(AllUsers[0]); } // build the StoreId map TArray<FString> DLCPackages; if (GConfig->GetArray(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("DLCPackages"), DLCPackages, GEngineIni)) { FScopeLock Lock(&PackageDataLock); for (FString& DLCPackage : DLCPackages) { DLCPackage.TrimStartAndEndInline(); DLCPackage.ReplaceInline(TEXT("("), TEXT("")); DLCPackage.ReplaceInline(TEXT(")"), TEXT("")); FString DLCName; FString StoreId; if (FParse::Value(*DLCPackage, TEXT("DLCName="), DLCName) && FParse::Value(*DLCPackage, TEXT("StoreId="), StoreId)) { DLCNameToStoreIdMap.Add(FName(*DLCName), StoreId); TSharedPtr<FPackageData> Package = AllPackages.Add_GetRef(MakeShared<FPackageData>(this, FName(*DLCName), StoreId)); Package->Context.Package = Package; AllStoreIds.Add(Package->StoreId); } } } // build the plugin map TArray<FString> DLCPlugins; if (GConfig->GetArray(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("DLCPlugins"), DLCPlugins, GEngineIni)) { FScopeLock Lock(&PackageDataLock); for (FString& DLCPlugin : DLCPlugins) { DLCPlugin.TrimStartAndEndInline(); DLCPlugin.ReplaceInline(TEXT("("), TEXT("")); DLCPlugin.ReplaceInline(TEXT(")"), TEXT("")); FString DLCName; FString Plugin; if (FParse::Value(*DLCPlugin, TEXT("DLCName="), DLCName) && FParse::Value(*DLCPlugin, TEXT("Plugin="), Plugin)) { if (ensure(DLCNameToStoreIdMap.Contains(FName(*DLCName)))) { DLCNameToPluginNameMap.Add(FName(*DLCName), Plugin); } else { UE_LOGF(LogPlatformDLC, Warning, "Ignoring DLCPlugin %ls because DLC %ls is not known", *Plugin, *DLCName); } } } } // create package data for any already-installed DLC auto EnumeratePackageCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context; This->AsyncInitDLC(*Details, This->bAutoMountExistingDLC, false); return true; }; XPackageEnumeratePackages( XPackageKind::Content, XPackageEnumerationScope::ThisOnly, this, EnumeratePackageCallback ); // register a callback when new packages are downloaded auto PackageInstalledCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context; This->AsyncInitDLC(*Details, This->bAutoMountDLC, true); }; XPackageRegisterPackageInstalled(FGDKAsyncTaskQueue::GetGenericQueue(), this, PackageInstalledCallback, &PackageInstalledToken); // start out by querying the store to find out which DLC we already own if (AllPackages.Num() > 0) { bPendingProductsRequery = true; AddToTicker(); } ProcessingState = EProcessingState::Idle; EndInitializeInternal(); })
```

<a id="sym-269572"></a>

## FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 55 · function

```
FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102()
```

Лямбда AST · строки 55–156

```
54 Захват лямбды — [this]
56 Если (ProcessingState == EProcessingState::Destroying)
58   Завершает вызов без значения
62 Вызывает GConfig->GetBool(ConfigSectionName, TEXT("AutoMountDLC"), bAutoMountDLC, GEngineIni)
63 Вызывает GConfig->GetBool(ConfigSectionName, TEXT("AutoMountExistingDLC"), bAutoMountExistingDLC, GEngineIni)
64 Вызывает GConfig->GetBool(ConfigSectionName, TEXT("AutoMountPakFiles"), bAutoMountPakFiles, GEngineIni)
65 Вызывает GConfig->GetBool(ConfigSectionName, TEXT("AutoMountPlugin"), bAutoMountPlugin, GEngineIni)
66 Вызывает GConfig->GetBool(ConfigSectionName, TEXT("AutoMountAgeRestricted"), bAutoMountAgeRestricted, GEngineIni)
69 Вызывает IGDKPackageManifestModule::Get()
72 Объявляет — TArray<FGDKUserHandle> AllUsers = IGDKRuntimeModule::Get().GetAllUserHandles();
73 Если (AllUsers.Num() > 0)
75   Вызывает SetStoreUserHandle(AllUsers[0])
79 Объявляет — TArray<FString> DLCPackages;
80 Если (GConfig->GetArray(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("DLCPackages"), DLCPackages, GEngineIni))
82   Объявляет — FScopeLock Lock(&PackageDataLock);
83   Перебор — for (FString& DLCPackage : DLCPackages)
85     Вызывает DLCPackage.TrimStartAndEndInline()
86     Вызывает DLCPackage.ReplaceInline(TEXT("("), TEXT(""))
87     Вызывает DLCPackage.ReplaceInline(TEXT(")"), TEXT(""))
89     Объявляет — FString DLCName;
90     Объявляет — FString StoreId;
91     Если (FParse::Value(*DLCPackage, TEXT("DLCName="), DLCName) && FParse::Value(*DLCPackage, TEXT("StoreId="), StoreId))
93       Вызывает DLCNameToStoreIdMap.Add(FName(*DLCName), StoreId)
95       Объявляет — TSharedPtr<FPackageData> Package = AllPackages.Add_GetRef(MakeShared<FPackageData>(this, FName(*DLCName), StoreId));
96       Записывает в Package->Context.Package значение Package
98       Вызывает AllStoreIds.Add(Package->StoreId)
104 Объявляет — TArray<FString> DLCPlugins;
105 Если (GConfig->GetArray(IGDKRuntimeModule::Get().GetConfigSectionName(), TEXT("DLCPlugins"), DLCPlugins, GEngineIni))
107   Объявляет — FScopeLock Lock(&PackageDataLock);
108   Перебор — for (FString& DLCPlugin : DLCPlugins)
110     Вызывает DLCPlugin.TrimStartAndEndInline()
111     Вызывает DLCPlugin.ReplaceInline(TEXT("("), TEXT(""))
112     Вызывает DLCPlugin.ReplaceInline(TEXT(")"), TEXT(""))
114     Объявляет — FString DLCName;
115     Объявляет — FString Plugin;
116     Если (FParse::Value(*DLCPlugin, TEXT("DLCName="), DLCName) && FParse::Value(*DLCPlugin, TEXT("Plugin="), Plugin))
118       Если (ensure(DLCNameToStoreIdMap.Contains(FName(*DLCName))))
120         Вызывает DLCNameToPluginNameMap.Add(FName(*DLCName), Plugin)
122       Иначе
124         Вызывает UE_LOGF(LogPlatformDLC, Warning, "Ignoring DLCPlugin %ls because DLC %ls is not known", *Plugin, *DLCName)
131 Объявляет — auto EnumeratePackageCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context; This->AsyncInitDLC(*Details, This->bAutoMountExistingDLC, false); return true; };
137 Вызывает XPackageEnumeratePackages( XPackageKind::Content, XPackageEnumerationScope::ThisOnly, this, EnumeratePackageCallback )
140 Объявляет — auto PackageInstalledCallback = [](void* Context, const XPackageDetails* Details) { FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context; This->AsyncInitDLC(*Details, This->bAutoMountDLC, true); };
145 Вызывает XPackageRegisterPackageInstalled(FGDKAsyncTaskQueue::GetGenericQueue(), this, PackageInstalledCallback, &PackageInstalledToken)
148 Если (AllPackages.Num() > 0)
150   Записывает в bPendingProductsRequery значение true
151   Вызывает AddToTicker()
154 Записывает в ProcessingState значение EProcessingState::Idle
155 Вызывает EndInitializeInternal()
```

<a id="sym-269573"></a>

## FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102::__anon0d5170fb0202

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 132 · function

```
FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102::__anon0d5170fb0202(void* Context, const XPackageDetails* Details)
```

Лямбда AST · строки 132–136

```
131 Захват лямбды — []
133 Объявляет — FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context;
134 Вызывает This->AsyncInitDLC(*Details, This->bAutoMountExistingDLC, false)
135 Возвращает true
```

<a id="sym-269574"></a>

## FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102::__anon0d5170fb0302

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 141 · function

```
FGDKPlatformDLC::BeginInitializeInternal::__anon0d5170fb0102::__anon0d5170fb0302(void* Context, const XPackageDetails* Details)
```

Лямбда AST · строки 141–144

```
140 Захват лямбды — []
142 Объявляет — FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context;
143 Вызывает This->AsyncInitDLC(*Details, This->bAutoMountDLC, true)
```

<a id="sym-269575"></a>

## FGDKPlatformDLC::Shutdown

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 159 · function

```
void FGDKPlatformDLC::Shutdown()
```

AST · строки 159–194

```
162 Записывает в ProcessingState значение EProcessingState::Destroying
163 Если (InitFuture.IsValid())
165   Вызывает InitFuture.Wait()
167 Вызывает CurrentProcessingAsyncTask.TryCancel(true)
168 Перебор — for (TSharedPtr<FPackageData>& Package : AllPackages)
170   Вызывает Package->DownloadAsyncTask.TryCancel(true)
173 Вызывает XPackageUnregisterPackageInstalled(PackageInstalledToken, true)
176 Объявляет — FScopeLock Lock(&PackageDataLock);
177 Вызывает PendingPackages.Reset()
178 Вызывает LostLicensePackages.Reset()
179 Вызывает CurrentProcessingPackage.Reset()
183 Вызывает AllPackages.Reset()
185 Если (CurrentStoreContext != nullptr)
187   Вызывает XStoreCloseContextHandle(CurrentStoreContext)
188   Записывает в CurrentStoreContext значение nullptr
191 Вызывает RemoveFromTicker()
193 Вызывает FGenericPlatformDLC::Shutdown()
```

<a id="sym-269576"></a>

## FGDKPlatformDLC::Tick

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 198 · function

```
bool FGDKPlatformDLC::Tick(float DeltaSeconds)
```

AST · строки 198–284

```
200 Выбор ветви — switch (ProcessingState)
202   Ветка EProcessingState::Initializing
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EProcessingState::Idle
209     Объявляет — FScopeLock Lock(&PackageDataLock);
211     Вызывает check(!CurrentProcessingPackage.IsValid())
213     Если (bPendingProductsRequery)
215       Записывает в bPendingProductsRequery значение false
216       Записывает в ProcessingState значение EProcessingState::QueryingProducts
217       Вызывает AsyncQueryingProducts_GameThread()
218       Выходит из ближайшего цикла или switch — break;
220     Иначе
220       Если (PendingPackages.Num() > 0)
223         Записывает в CurrentProcessingPackage значение PendingPackages.Pop()
224         Вызывает BeginProcessingPackage_GameThread(CurrentProcessingPackage)
226       Иначе
226         Если (LostLicensePackages.Num() > 0)
229           Записывает в CurrentProcessingPackage значение LostLicensePackages.Pop()
230           Вызывает LicenseLost_GameThread(CurrentProcessingPackage)
231           Вызывает CurrentProcessingPackage.Reset()
233         Иначе
236           Вызывает RemoveFromTicker()
237           Возвращает false
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EProcessingState::QueryingProducts
246     Выходит из ближайшего цикла или switch — break;
248   Ветка EProcessingState::Purchase_QueryingProduct
249   Ветка EProcessingState::Purchase_ShowingPurchaseUI
250   Ветка EProcessingState::Mount_AcquiringLicense
251   Ветка EProcessingState::Mount_MountingPackage
252   Ветка EProcessingState::Mount_CachingData
253   Ветка EProcessingState::Mount_MountingPlugin
256     Вызывает check(CurrentProcessingPackage.IsValid())
258     Выходит из ближайшего цикла или switch — break;
260   Ветка EProcessingState::Mount_Completed
262     Вызывает Mount_Completed_GameThread(CurrentProcessingPackage)
263     Вызывает CurrentProcessingPackage.Reset()
265     Выходит из ближайшего цикла или switch — break;
267   Ветка EProcessingState::Purchase_Completed
269     Вызывает Purchase_Completed_GameThread(CurrentProcessingPackage)
270     Вызывает CurrentProcessingPackage.Reset()
272     Выходит из ближайшего цикла или switch — break;
274   Ветка EProcessingState::Purchase_DownloadRequested
276     Записывает в ProcessingState значение EProcessingState::Idle
277     Вызывает CurrentProcessingPackage.Reset()
279     Выходит из ближайшего цикла или switch — break;
283 Возвращает true
```

<a id="sym-269577"></a>

## FGDKPlatformDLC::AsyncInitDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 287 · function

```
void FGDKPlatformDLC::AsyncInitDLC(const XPackageDetails & Details,bool bMount,bool bNotify)
```

AST · строки 287–313

```
289 Вызывает UE_CLOG(Details.installing, LogPlatformDLC, Error, TEXT("package %hs is still installing - intelligent delivery is not supported for DLC at the moment"), Details.packageIdentifier )
291 Объявляет — TSharedPtr<FPackageData> Package = FindDLCByStoreId( Details.storeId );
292 Если (!Package.IsValid())
294   Вызывает UE_LOGF(LogPlatformDLC, Warning, "Ignoring DLC with StoreId %ls because it isn't referenced in DLCPackages config array", UTF8_TO_TCHAR(Details.storeId))
295   Завершает вызов без значения
298 Вызывает UE_LOG(LogPlatformDLC, Log, TEXT("Downloaded package %hs for DLC %s"), Details.packageIdentifier, *Package->DLCName.ToString() )
300 Объявляет — FScopeLock Lock(&PackageDataLock);
301 Вызывает Package->OnDownloaded(Details)
304 Если (bNotify)
306   Вызывает PostNotification(Package->DLCName, ENotification::Downloaded, true)
309 Если (bMount)
311   Вызывает AddToPendingPackages( Package )
```

<a id="sym-269578"></a>

## FGDKPlatformDLC::AddToPendingPackages

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 316 · function

```
bool FGDKPlatformDLC::AddToPendingPackages(TSharedPtr<FPackageData> Package)
```

AST · строки 316–323

```
318 Объявляет — FScopeLock Lock(&PackageDataLock);
319 Вызывает PendingPackages.AddUnique(Package)
320 Вызывает AddToTicker()
322 Возвращает true
```

<a id="sym-269579"></a>

## FGDKPlatformDLC::AsyncQueryingProducts_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 326 · function

```
void FGDKPlatformDLC::AsyncQueryingProducts_GameThread()
```

AST · строки 326–376

```
328 Вызывает check(ProcessingState == EProcessingState::QueryingProducts)
330 Если (!EnsureValidStoreContext())
333   Объявляет — FScopeLock Lock(&PackageDataLock);
334   Перебор — for (TSharedPtr<FPackageData>& Package : AllPackages)
336     Записывает в Package->bIsPurchased значение false
339   Записывает в ProcessingState значение EProcessingState::Idle
340   Завершает вызов без значения
343 Объявляет — HRESULT hResult = AsyncGDKTask( CurrentProcessingAsyncTask, [this](XAsyncBlock* Block) { const char** StoreIds = AllStoreIds.GetData(); return XStoreQueryProductsAsync(CurrentStoreContext, XStoreProductKind::Durable, StoreIds, AllStoreIds.Num(), nullptr, 0, Block); }, [this, QueryUser = CurrentStoreUser](XAsyncBlock* Block) { // early out if the DLC system is being destroyed bool bCancel = (ProcessingState == EProcessingState::Destroying); if (bCancel) { return; } // The store user changed while query was in flight so the results are invalid if (QueryUser != CurrentStoreUser) { ProcessingState = EProcessingState::Idle; return; } ProcessQueryProductsResult(Block); ProcessingState = EProcessingState::Idle; } );
371 Если (FAILED(hResult))
373   Записывает в ProcessingState значение EProcessingState::Idle
374   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to start querying DLC products: 0x%X"), hResult)
```

<a id="sym-269580"></a>

## FGDKPlatformDLC::AsyncQueryingProducts_GameThread::__anon0d5170fb0402

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 346 · function

```
FGDKPlatformDLC::AsyncQueryingProducts_GameThread::__anon0d5170fb0402(XAsyncBlock* Block)
```

Лямбда AST · строки 346–349

```
345 Захват лямбды — [this]
347 Объявляет — const char** StoreIds = AllStoreIds.GetData();
348 Возвращает XStoreQueryProductsAsync(CurrentStoreContext, XStoreProductKind::Durable, StoreIds, AllStoreIds.Num(), nullptr, 0, Block)
```

<a id="sym-269581"></a>

## FGDKPlatformDLC::AsyncQueryingProducts_GameThread::__anon0d5170fb0502

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 351 · function

```
FGDKPlatformDLC::AsyncQueryingProducts_GameThread::__anon0d5170fb0502(XAsyncBlock* Block)
```

Лямбда AST · строки 351–368

```
350 Захват лямбды — [this, QueryUser = CurrentStoreUser]
353 Объявляет — bool bCancel = (ProcessingState == EProcessingState::Destroying);
354 Если (bCancel)
356   Завершает вызов без значения
360 Если (QueryUser != CurrentStoreUser)
362   Записывает в ProcessingState значение EProcessingState::Idle
363   Завершает вызов без значения
366 Вызывает ProcessQueryProductsResult(Block)
367 Записывает в ProcessingState значение EProcessingState::Idle
```

<a id="sym-269582"></a>

## FGDKPlatformDLC::BeginProcessingPackage_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 378 · function

```
void FGDKPlatformDLC::BeginProcessingPackage_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 378–415

```
381 Объявляет — bool bHasLicense = (Package->LicenseState == ELicenseState::Licensed);
382 Если (Package->MountState == EMountState::Mounted && bHasLicense)
384   Записывает в ProcessingState значение EProcessingState::Mount_Completed
385   Завершает вызов без значения
389 Если (bHasLicense && Package->MountState != EMountState::NotMounted && Package->MountState != EMountState::Unmounted)
391   Вызывает checkNoEntry()
392   Завершает вызов без значения
396 Если (Package->bIsAgeRestricted && !bAutoMountAgeRestricted)
398   Записывает в Package->MountState значение EMountState::Ignored_AgeRestricted
399   Записывает в ProcessingState значение EProcessingState::Mount_Completed
400   Вызывает UE_LOGF(LogPlatformDLC, Log, "Ignoring DLC %ls because it is age restricted for one or more of the currently logged in users", *Package->PackageName )
401   Завершает вызов без значения
405 Если (Package->DownloadState == EDownloadState::NotDownloaded && !Package->bIsPurchased && Package->bAllowPurchasePrompt)
407   Записывает в ProcessingState значение EProcessingState::Purchase_ShowingPurchaseUI
408   Вызывает Purchase_AsyncShowPurchaseUI_GameThread(Package)
409   Завершает вызов без значения
413 Записывает в ProcessingState значение EProcessingState::Mount_AcquiringLicense
414 Вызывает Mount_AsyncAcquireLicense_GameThread(Package)
```

<a id="sym-269583"></a>

## FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 419 · function

```
void FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 419–480

```
421 Вызывает check(ProcessingState == EProcessingState::Purchase_ShowingPurchaseUI)
423 Если (!EnsureValidStoreContext())
425   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
426   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
427   Завершает вызов без значения
430 Объявляет — HRESULT hResult = AsyncGDKTask( CurrentProcessingAsyncTask, [Package, this](XAsyncBlock* Block) { #if GDK_DLC_MOCK_PURCHASE_UI && !UE_BUILD_SHIPPING return XGameUiShowMessageDialogAsync(Block, "Mock purchase dialog", Package->StoreId, "OK", "Cancel", nullptr, XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second); #else return XStoreShowPurchaseUIAsync(CurrentStoreContext, Package->StoreId, nullptr, nullptr, Block); #endif }, [Package, this](XAsyncBlock* Block) { // early out if the DLC system is being destroyed bool bCancel = (ProcessingState == EProcessingState::Destroying); if (bCancel) { return; } #if GDK_DLC_MOCK_PURCHASE_UI && !UE_BUILD_SHIPPING XGameUiMessageDialogButton MockButton; HRESULT hResult = XGameUiShowMessageDialogResult(Block, &MockButton); if (SUCCEEDED(hResult) && MockButton != XGameUiMessageDialogButton::First) { hResult = E_ABORT; } #else HRESULT hResult = XStoreShowPurchaseUIResult(Block); #endif if (SUCCEEDED(hResult)) { ProcessingState = EProcessingState::Purchase_QueryingProduct; Purchase_AsyncQueryingProduct_GameThread(Package); } else { Package->LicenseState = ELicenseState::Unlicensed; ProcessingState = EProcessingState::Purchase_Completed; UE_LOG(LogPlatformDLC, Error, TEXT("Failed to purchase DLC %s : 0x%X"), *Package->DLCName.ToString(), hResult); } } );
474 Если (FAILED(hResult))
476   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
477   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
478   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to open store UI page for DLC %s : 0x%X"), *Package->DLCName.ToString(), hResult)
```

<a id="sym-269584"></a>

## FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread::__anon0d5170fb0602

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 433 · function

```
FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread::__anon0d5170fb0602(XAsyncBlock* Block)
```

Лямбда AST · строки 433–439

```
432 Захват лямбды — [Package, this]
434 Ветка препроцессора — #if GDK_DLC_MOCK_PURCHASE_UI && !UE_BUILD_SHIPPING
435   Возвращает XGameUiShowMessageDialogAsync(Block, "Mock purchase dialog", Package->StoreId, "OK", "Cancel", nullptr, XGameUiMessageDialogButton::First, XGameUiMessageDialogButton::Second)
436   Ветка препроцессора — #else
437     Возвращает XStoreShowPurchaseUIAsync(CurrentStoreContext, Package->StoreId, nullptr, nullptr, Block)
```

<a id="sym-269585"></a>

## FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread::__anon0d5170fb0702

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 441 · function

```
FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread::__anon0d5170fb0702(XAsyncBlock* Block)
```

Лямбда AST · строки 441–470

```
440 Захват лямбды — [Package, this]
443 Объявляет — bool bCancel = (ProcessingState == EProcessingState::Destroying);
444 Если (bCancel)
446   Завершает вызов без значения
449 Ветка препроцессора — #if GDK_DLC_MOCK_PURCHASE_UI && !UE_BUILD_SHIPPING
450   Объявляет — XGameUiMessageDialogButton MockButton;
451   Объявляет — HRESULT hResult = XGameUiShowMessageDialogResult(Block, &MockButton);
452   Если (SUCCEEDED(hResult) && MockButton != XGameUiMessageDialogButton::First)
454     Записывает в hResult значение E_ABORT
456   Ветка препроцессора — #else
457     Объявляет — HRESULT hResult = XStoreShowPurchaseUIResult(Block);
459 Если (SUCCEEDED(hResult))
461   Записывает в ProcessingState значение EProcessingState::Purchase_QueryingProduct
462   Вызывает Purchase_AsyncQueryingProduct_GameThread(Package)
464 Иначе
466   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
467   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
468   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to purchase DLC %s : 0x%X"), *Package->DLCName.ToString(), hResult)
```

<a id="sym-269586"></a>

## FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 482 · function

```
void FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 482–543

```
484 Вызывает check(ProcessingState == EProcessingState::Purchase_QueryingProduct)
486 Если (!EnsureValidStoreContext())
488   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
489   Завершает вызов без значения
492 Объявляет — HRESULT hResult = AsyncGDKTask( CurrentProcessingAsyncTask, [this, Package](XAsyncBlock* Block) { const char* StoreIds[] = { Package->StoreId }; return XStoreQueryProductsAsync(CurrentStoreContext, XStoreProductKind::Durable, StoreIds, 1, nullptr, 0, Block); }, [this, Package](XAsyncBlock* Block) { // early out if the DLC system is being destroyed if (ProcessingState == EProcessingState::Destroying) { return; } if (!ProcessQueryProductsResult(Block)) { ProcessingState = EProcessingState::Purchase_Completed; return; } if (!Package->bIsPurchased) { PostNotification(Package->DLCName, ENotification::Entitlement, false); UE_LOG(LogPlatformDLC, Error, TEXT("DLC %s not in user collection after purchase"), *Package->DLCName.ToString()); ProcessingState = EProcessingState::Purchase_Completed; return; } PostNotification(Package->DLCName, ENotification::Entitlement, true); if (Package->DownloadState == EDownloadState::Downloaded) { ProcessingState = EProcessingState::Mount_AcquiringLicense; Mount_AsyncAcquireLicense_GameThread(Package); } else if (AsyncDownloadPackage(Package)) { ProcessingState = EProcessingState::Purchase_DownloadRequested; } else { ProcessingState = EProcessingState::Purchase_Completed; } } );
538 Если (FAILED(hResult))
540   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
541   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to start querying DLC product for %s: 0x%X"), *Package->DLCName.ToString(), hResult)
```

<a id="sym-269587"></a>

## FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread::__anon0d5170fb0802

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 495 · function

```
FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread::__anon0d5170fb0802(XAsyncBlock* Block)
```

Лямбда AST · строки 495–498

```
494 Захват лямбды — [this, Package]
496 Объявляет — const char* StoreIds[] = { Package->StoreId };
497 Возвращает XStoreQueryProductsAsync(CurrentStoreContext, XStoreProductKind::Durable, StoreIds, 1, nullptr, 0, Block)
```

<a id="sym-269588"></a>

## FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread::__anon0d5170fb0902

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 500 · function

```
FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread::__anon0d5170fb0902(XAsyncBlock* Block)
```

Лямбда AST · строки 500–535

```
499 Захват лямбды — [this, Package]
502 Если (ProcessingState == EProcessingState::Destroying)
504   Завершает вызов без значения
507 Если (!ProcessQueryProductsResult(Block))
509   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
510   Завершает вызов без значения
513 Если (!Package->bIsPurchased)
515   Вызывает PostNotification(Package->DLCName, ENotification::Entitlement, false)
516   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("DLC %s not in user collection after purchase"), *Package->DLCName.ToString())
517   Записывает в ProcessingState значение EProcessingState::Purchase_Completed
518   Завершает вызов без значения
521 Вызывает PostNotification(Package->DLCName, ENotification::Entitlement, true)
522 Если (Package->DownloadState == EDownloadState::Downloaded)
524   Записывает в ProcessingState значение EProcessingState::Mount_AcquiringLicense
525   Вызывает Mount_AsyncAcquireLicense_GameThread(Package)
527 Иначе
527   Если (AsyncDownloadPackage(Package))
529     Записывает в ProcessingState значение EProcessingState::Purchase_DownloadRequested
531   Иначе
533     Записывает в ProcessingState значение EProcessingState::Purchase_Completed
```

<a id="sym-269589"></a>

## FGDKPlatformDLC::Purchase_Completed_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 545 · function

```
void FGDKPlatformDLC::Purchase_Completed_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 545–557

```
547 Если (Package->DownloadState == EDownloadState::NotDownloaded)
549   Вызывает PostNotification(Package->DLCName, ENotification::Downloaded, false)
551 Иначе
553   Вызывает PostNotification(Package->DLCName, ENotification::Mounted, false)
556 Записывает в ProcessingState значение EProcessingState::Idle
```

<a id="sym-269590"></a>

## FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 561 · function

```
void FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 561–654

```
563 Вызывает check(ProcessingState == EProcessingState::Mount_AcquiringLicense)
566 Если (Package->DLCLicense != nullptr)
568   Если (XStoreIsLicenseValid(Package->DLCLicense))
571     Записывает в ProcessingState значение EProcessingState::Mount_MountingPackage
572     Вызывает Mount_AsyncMountPackage_GameThread(Package)
573     Завершает вызов без значения
577   Вызывает XStoreUnregisterPackageLicenseLost(Package->DLCLicense, Package->PackageLicenseLostToken, true)
578   Вызывает XStoreCloseLicenseHandle(Package->DLCLicense)
579   Записывает в Package->DLCLicense значение nullptr
580   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
581   Вызывает PostNotification(Package->DLCName, ENotification::Entitlement, false)
585 Если (!EnsureValidStoreContext())
587   Записывает в ProcessingState значение EProcessingState::Mount_Completed
588   Вызывает UE_LOGF(LogPlatformDLC, Error, "cannot mount DLC")
589   Завершает вызов без значения
592 Вызывает check(Package->DLCLicense == nullptr)
594 Объявляет — HRESULT hResult = AsyncGDKTask( CurrentProcessingAsyncTask, [Package, this](XAsyncBlock* Block) { return XStoreAcquireLicenseForPackageAsync(CurrentStoreContext, Package->PackageIdentifier, Block); }, [Package, this](XAsyncBlock* Block) { HRESULT hResult = XStoreAcquireLicenseForPackageResult(Block, &Package->DLCLicense); // early out if the DLC system is being destroyed (must be done after caching the DLC license so we don't leak it)
			bool bCancel = (ProcessingState == EProcessingState::Destroying);
			if (bCancel)
			{
				return;
			}

			if (SUCCEEDED(hResult) && XStoreIsLicenseValid(Package->DLCLicense) )
			{
				Package->LicenseState = ELicenseState::Licensed;

				// register for a callback when the license is lost
				hResult = XStoreRegisterPackageLicenseLost(Package->DLCLicense, FGDKAsyncTaskQueue::GetGenericQueue(), &Package->Context, &FGDKPlatformDLC::OnPackageLicenseLost, &Package->PackageLicenseLostToken );
				UE_CLOGF(FAILED(hResult), LogPlatformDLC, Warning, "Could not register for GDK license lost callback : 0x%X", hResult);

				// start mounting the DLC package
				ProcessingState = EProcessingState::Mount_MountingPackage;
				Mount_AsyncMountPackage_GameThread(Package);
				return;
			}

			// if we received a license that was not valid, close it now as there's nothing we can do with it if (Package->DLCLicense != nullptr) { XStoreUnregisterPackageLicenseLost(Package->DLCLicense, Package->PackageLicenseLostToken, true); XStoreCloseLicenseHandle(Package->DLCLicense); Package->DLCLicense = nullptr; } if (Package->bAllowPurchasePrompt) { ProcessingState = EProcessingState::Purchase_ShowingPurchaseUI; Purchase_AsyncShowPurchaseUI_GameThread(Package); UE_LOGF(LogPlatformDLC, Log, "Failed to get valid license for package %ls : 0x%X ... starting purchase", *Package->PackageName, hResult); } else { Package->LicenseState = ELicenseState::Unlicensed; ProcessingState = EProcessingState::Mount_Completed; UE_LOGF(LogPlatformDLC, Error, "Failed to get valid license for package %ls : 0x%X", *Package->PackageName, hResult); } } );
648 Если (FAILED(hResult))
650   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
651   Записывает в ProcessingState значение EProcessingState::Mount_Completed
652   Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to start getting license for package %ls : 0x%X", *Package->PackageName, hResult)
```

<a id="sym-269591"></a>

## FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread::__anon0d5170fb0a02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 597 · function

```
FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread::__anon0d5170fb0a02(XAsyncBlock* Block)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [Package, this]
598 Возвращает XStoreAcquireLicenseForPackageAsync(CurrentStoreContext, Package->PackageIdentifier, Block)
```

<a id="sym-269592"></a>

## FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread::__anon0d5170fb0b02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 601 · function

```
FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread::__anon0d5170fb0b02(XAsyncBlock* Block)
```

Лямбда AST · строки 601–645

```
600 Захват лямбды — [Package, this]
602 Объявляет — HRESULT hResult = XStoreAcquireLicenseForPackageResult(Block, &Package->DLCLicense);
605 Объявляет — bool bCancel = (ProcessingState == EProcessingState::Destroying);
606 Если (bCancel)
608   Завершает вызов без значения
611 Если (SUCCEEDED(hResult) && XStoreIsLicenseValid(Package->DLCLicense) )
613   Записывает в Package->LicenseState значение ELicenseState::Licensed
616   Записывает в hResult значение XStoreRegisterPackageLicenseLost(Package->DLCLicense, FGDKAsyncTaskQueue::GetGenericQueue(), &Package->Context, &FGDKPlatformDLC::OnPackageLicenseLost, &Package->PackageLicenseLostToken )
617   Вызывает UE_CLOGF(FAILED(hResult), LogPlatformDLC, Warning, "Could not register for GDK license lost callback : 0x%X", hResult)
620   Записывает в ProcessingState значение EProcessingState::Mount_MountingPackage
621   Вызывает Mount_AsyncMountPackage_GameThread(Package)
622   Завершает вызов без значения
626 Если (Package->DLCLicense != nullptr)
628   Вызывает XStoreUnregisterPackageLicenseLost(Package->DLCLicense, Package->PackageLicenseLostToken, true)
629   Вызывает XStoreCloseLicenseHandle(Package->DLCLicense)
630   Записывает в Package->DLCLicense значение nullptr
633 Если (Package->bAllowPurchasePrompt)
635   Записывает в ProcessingState значение EProcessingState::Purchase_ShowingPurchaseUI
636   Вызывает Purchase_AsyncShowPurchaseUI_GameThread(Package)
637   Вызывает UE_LOGF(LogPlatformDLC, Log, "Failed to get valid license for package %ls : 0x%X ... starting purchase", *Package->PackageName, hResult)
639 Иначе
641   Записывает в Package->LicenseState значение ELicenseState::Unlicensed
642   Записывает в ProcessingState значение EProcessingState::Mount_Completed
643   Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to get valid license for package %ls : 0x%X", *Package->PackageName, hResult)
```

<a id="sym-269593"></a>

## FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 657 · function

```
void FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 657–709

```
659 Вызывает check(ProcessingState == EProcessingState::Mount_MountingPackage)
662 Если (Package->DLCHandle != nullptr && ensure(Package->MountState == EMountState::Mounted) )
664   Записывает в ProcessingState значение EProcessingState::Mount_Completed
665   Завершает вызов без значения
669 Объявляет — HRESULT hResult = AsyncGDKTask( CurrentProcessingAsyncTask, [Package](XAsyncBlock* Block) { return XPackageMountWithUiAsync(Package->PackageIdentifier, Block); }, [Package, this](XAsyncBlock* Block) { HRESULT hResult = XPackageMountWithUiResult(Block, &Package->DLCHandle); // early out if the DLC system is being destroyed (must be done after caching the DLC handle so we don't leak it)
			bool bCancel = (ProcessingState == EProcessingState::Destroying);
			if (bCancel)
			{
				return;
			}

			if (SUCCEEDED(hResult))
			{
				// continue to initialize the DLC package on a background thread
				ProcessingState = EProcessingState::Mount_CachingData;
				AsyncTask( ENamedThreads::AnyBackgroundThreadNormalTask, [Package, this]()
				{
					Mount_CachePackageData_BackgroundThread(Package);
				});
				return;
			}

			Package->MountState = EMountState::NotMounted;
			ProcessingState = EProcessingState::Mount_Completed;
			UE_LOGF(LogPlatformDLC, Error, "Failed to mount DLC '%ls' : 0x%X", *Package->PackageName, hResult); } );
703 Если (FAILED(hResult))
705   Записывает в Package->MountState значение EMountState::NotMounted
706   Записывает в ProcessingState значение EProcessingState::Mount_Completed
707   Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to start mounting mount DLC '%ls' : 0x%X", *Package->PackageName, hResult)
```

<a id="sym-269594"></a>

## FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0c02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 672 · function

```
FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0c02(XAsyncBlock* Block)
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [Package]
673 Возвращает XPackageMountWithUiAsync(Package->PackageIdentifier, Block)
```

<a id="sym-269595"></a>

## FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0d02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 676 · function

```
FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0d02(XAsyncBlock* Block)
```

Лямбда AST · строки 676–700

```
675 Захват лямбды — [Package, this]
677 Объявляет — HRESULT hResult = XPackageMountWithUiResult(Block, &Package->DLCHandle);
680 Объявляет — bool bCancel = (ProcessingState == EProcessingState::Destroying);
681 Если (bCancel)
683   Завершает вызов без значения
686 Если (SUCCEEDED(hResult))
689   Записывает в ProcessingState значение EProcessingState::Mount_CachingData
690   Вызывает AsyncTask( ENamedThreads::AnyBackgroundThreadNormalTask, [Package, this]() { Mount_CachePackageData_BackgroundThread(Package); })
694   Завершает вызов без значения
697 Записывает в Package->MountState значение EMountState::NotMounted
698 Записывает в ProcessingState значение EProcessingState::Mount_Completed
699 Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to mount DLC '%ls' : 0x%X", *Package->PackageName, hResult)
```

<a id="sym-269596"></a>

## FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0d02::__anon0d5170fb0e02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 691 · function

```
FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread::__anon0d5170fb0d02::__anon0d5170fb0e02()
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — [Package, this]
692 Вызывает Mount_CachePackageData_BackgroundThread(Package)
```

<a id="sym-269597"></a>

## FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 712 · function

```
void FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread(TSharedPtr<FPackageData> Package)
```

AST · строки 712–746

```
714 Вызывает check(ProcessingState == EProcessingState::Mount_CachingData)
716 Объявляет — HRESULT hResult;
719 Объявляет — char MountPath[MAX_PATH+1];
720 Записывает в hResult значение XPackageGetMountPath(Package->DLCHandle, UE_ARRAY_COUNT(MountPath)-1, MountPath)
721 Если (FAILED(hResult))
723   Записывает в Package->MountState значение EMountState::NotMounted
724   Записывает в ProcessingState значение EProcessingState::Mount_Completed
725   Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to get mount path for DLC '%ls' : 0x%X", *Package->PackageName, hResult)
727   Вызывает XPackageCloseMountHandle(Package->DLCHandle)
728   Записывает в Package->DLCHandle значение nullptr
729   Завершает вызов без значения
731 Записывает в Package->MountPath значение UTF8_TO_TCHAR(MountPath)
732 Если (!Package->MountPath.EndsWith(TEXT("\\")))
734   Обновляет Package->MountPath операцией += с TEXT("\\")
738 Вызывает IGDKPackageManifestModule::Get().LoadManifestFromDLC(Package->DLCHandle, Package->PackageIdentifier, Package->MountPath)
741 Записывает в ProcessingState значение EProcessingState::Mount_MountingPlugin
742 Вызывает ExecuteOnGameThread( UE_SOURCE_LOCATION, [this, Package]() { Mount_MountPlugin_GameThread(Package); })
```

<a id="sym-269598"></a>

## FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread::__anon0d5170fb0f02

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 743 · function

```
FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread::__anon0d5170fb0f02()
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [this, Package]
744 Вызывает Mount_MountPlugin_GameThread(Package)
```

<a id="sym-269599"></a>

## FGDKPlatformDLC::Mount_MountPlugin_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 749 · function

```
void FGDKPlatformDLC::Mount_MountPlugin_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 749–823

```
751 Вызывает check(ProcessingState == EProcessingState::Mount_MountingPlugin)
753 Если (bAutoMountPakFiles)
756   Объявляет — TArray<FString> PakFileNames;
757   Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(PakFileNames, *Package->MountPath, TEXT(".pak") )
758   Перебор — for (const FString& PakFileName : PakFileNames)
760     Если (IGDKPackageManifestModule::Get().IsPakFileInstalled(Package->DLCHandle, PakFileName))
762       Объявляет — IPakFile* PakFile = FCoreDelegates::MountPak.IsBound() ? FCoreDelegates::MountPak.Execute(PakFileName, INDEX_NONE) : nullptr;
763       Если (PakFile)
765         Вызывает UE_LOGF(LogPlatformDLC, Log, "Successfully mounted %ls", *PakFileName)
767       Иначе
769         Вызывает UE_LOGF(LogPlatformDLC, Log, "Failed to mount %ls", *PakFileName)
775 Если (bAutoMountPlugin && bAutoMountPakFiles && DLCNameToPluginNameMap.Contains(Package->DLCName))
777   Объявляет — const FString& PluginName = DLCNameToPluginNameMap.FindChecked(Package->DLCName);
780   Объявляет — TArray<FString> FoundPlugins;
781   Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(FoundPlugins, *Package->MountPath, *FString::Printf(TEXT("%s.uplugin"), *PluginName) )
782   Вызывает checkf(FoundPlugins.Num() != 0, TEXT("found %d plugins in %s - DLC should have 1!"), FoundPlugins.Num(), *Package->MountPath)
784   Записывает в Package->DLCPluginFilePath значение FoundPlugins.Last()
785   Вызывает IPluginManager::Get().AddToPluginsList(Package->DLCPluginFilePath)
787   Записывает в Package->DLCPlugin значение IPluginManager::Get().FindPlugin(PluginName)
788   Вызывает checkf(Package->DLCPlugin.IsValid(), TEXT("failed to find DLC plugin %s"), *PluginName)
791   Если (Package->DLCPlugin->GetDescriptor().bExplicitlyLoaded)
793     Вызывает IPluginManager::Get().MountExplicitlyLoadedPlugin_FromFileName(Package->DLCPluginFilePath)
795   Иначе
797     Вызывает UE_LOGF(LogPlatformDLC, Warning, "Plugin %ls is not marked for explicit loading - unmounting DLC %ls may fail", *PluginName, *Package->DLCName.ToString())
798     Вызывает IPluginManager::Get().MountNewlyCreatedPlugin(PluginName)
802   Если (Package->DLCPlugin->CanContainContent())
804     Объявляет — FString AssetRegistryFileName = Package->DLCPlugin->GetBaseDir() / TEXT("AssetRegistry.bin");
805     Вызывает FPaths::MakePathRelativeTo(AssetRegistryFileName, *Package->MountPath)
806     Записывает в AssetRegistryFileName значение TEXT("../../..") / AssetRegistryFileName
808     Объявляет — FAssetRegistryState PluginAssetRegistry;
809     Если (FAssetRegistryState::LoadFromDisk(*AssetRegistryFileName, FAssetRegistryLoadOptions(), PluginAssetRegistry))
811       Вызывает IAssetRegistry::GetChecked().AppendState(PluginAssetRegistry)
813     Иначе
815       Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to load plugin asset registry state %ls", *AssetRegistryFileName)
821 Записывает в Package->MountState значение EMountState::Mounted
822 Записывает в ProcessingState значение EProcessingState::Mount_Completed
```

<a id="sym-269600"></a>

## FGDKPlatformDLC::Mount_Completed_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 826 · function

```
void FGDKPlatformDLC::Mount_Completed_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 826–833

```
829 Объявляет — bool bSuccess = (Package->MountState == EMountState::Mounted);
830 Вызывает PostNotification(Package->DLCName, ENotification::Mounted, bSuccess)
832 Записывает в ProcessingState значение EProcessingState::Idle
```

<a id="sym-269601"></a>

## FGDKPlatformDLC::LicenseLost_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 836 · function

```
void FGDKPlatformDLC::LicenseLost_GameThread(TSharedPtr<FPackageData> Package)
```

AST · строки 836–849

```
839 Если (Package->DLCLicense != nullptr)
841   Вызывает XStoreUnregisterPackageLicenseLost( Package->DLCLicense, Package->PackageLicenseLostToken, true)
842   Вызывает XStoreCloseLicenseHandle(Package->DLCLicense)
843   Записывает в Package->DLCLicense значение nullptr
845 Записывает в Package->LicenseState значение ELicenseState::LicenseLost
848 Вызывает PostNotification(Package->DLCName, ENotification::Entitlement, false)
```

<a id="sym-269602"></a>

## FGDKPlatformDLC::Unmount

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 853 · function

```
bool FGDKPlatformDLC::Unmount(FName DLCName)
```

AST · строки 853–929

```
855 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
857 Объявляет — TSharedPtr<FGDKPlatformDLC::FPackageData> Package = FindDLC(DLCName);
858 Если (!Package.IsValid())
860   Вызывает UE_LOGF(LogPlatformDLC, Error, "DLC %ls not known", *DLCName.ToString())
861   Возвращает false
864 Объявляет — bool bSuccess = false;
867 Объявляет — FScopeLock Lock(&PackageDataLock);
869 Если (Package->DLCHandle != nullptr)
872   Если (bAutoMountPlugin && bAutoMountPakFiles && Package->DLCPlugin.IsValid())
874     Объявляет — const FString& PluginName = DLCNameToPluginNameMap.FindChecked(Package->DLCName);
876     Объявляет — FText FailureReason;
877     Если (Package->DLCPlugin->GetDescriptor().bExplicitlyLoaded)
879       Объявляет — bool bResult = IPluginManager::Get().UnmountExplicitlyLoadedPlugin(PluginName, &FailureReason);
880       Вызывает UE_CLOGF(!bResult, LogPlatformDLC, Warning, "Failed to unmount plugin %ls : %ls", *PluginName, *FailureReason.ToString())
882       Вызывает IPluginManager::Get().RemoveFromPluginsList( Package->DLCPluginFilePath )
884     Иначе
887       Вызывает IPluginManager::Get().OnPluginUnmounted().Broadcast(*Package->DLCPlugin)
888       Вызывает FPackageName::UnRegisterMountPoint( Package->DLCPlugin->GetMountedAssetPath(), Package->DLCPlugin->GetContentDir() )
890     Вызывает Package->DLCPlugin.Reset()
891     Вызывает Package->DLCPluginFilePath.Reset()
895   Если (bAutoMountPakFiles)
897     Объявляет — TArray<FString> PakFileNames;
898     Вызывает IPlatformFile::GetPlatformPhysical().FindFilesRecursively(PakFileNames, *Package->MountPath, TEXT(".pak") )
899     Перебор — for (const FString& PakFileName : PakFileNames)
901       Если (IGDKPackageManifestModule::Get().IsPakFileInstalled(Package->DLCHandle, PakFileName))
903         Объявляет — bool bUnmounted = FCoreDelegates::OnUnmountPak.IsBound() ? FCoreDelegates::OnUnmountPak.Execute(PakFileName) : false;
904         Если (bUnmounted)
906           Вызывает UE_LOGF(LogPlatformDLC, Log, "Successfully unmounted %ls", *PakFileName)
908         Иначе
910           Вызывает UE_LOGF(LogPlatformDLC, Log, "Failed to unmount %ls", *PakFileName)
916   Вызывает IGDKPackageManifestModule::Get().UnloadDLC(Package->DLCHandle)
919   Вызывает XPackageCloseMountHandle(Package->DLCHandle)
920   Записывает в Package->DLCHandle значение nullptr
922   Записывает в Package->MountState значение EMountState::Unmounted
924   Записывает в bSuccess значение true
927 Вызывает PostNotification(DLCName, ENotification::Unmounted, bSuccess)
928 Возвращает true
```

<a id="sym-269603"></a>

## FGDKPlatformDLC::AddToTicker

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 932 · function

```
void FGDKPlatformDLC::AddToTicker()
```

AST · строки 932–942

```
934 Если (!TickHandle.IsValid())
936   Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
939   Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateRaw(this, &FGDKPlatformDLC::Tick);
940   Записывает в TickHandle значение Ticker.AddTicker(TickDelegate, 0.1f)
```

<a id="sym-269604"></a>

## FGDKPlatformDLC::RemoveFromTicker

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 944 · function

```
void FGDKPlatformDLC::RemoveFromTicker()
```

AST · строки 944–954

```
946 Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
949 Если (TickHandle.IsValid())
951   Вызывает Ticker.RemoveTicker(TickHandle)
952   Вызывает TickHandle.Reset()
```

<a id="sym-269605"></a>

## FGDKPlatformDLC::OnInstallationProgressChanged

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 958 · function

```
void FGDKPlatformDLC::OnInstallationProgressChanged(void * Context,XPackageInstallationMonitorHandle Monitor)
```

AST · строки 958–971

```
960 Объявляет — TSharedPtr<FPackageData> Package = ((FPackageData::FContext*)Context)->Package.Pin();
961 Если (Package.IsValid())
963   Объявляет — XPackageInstallationProgress Progress;
964   Вызывает XPackageGetInstallationProgress(Monitor, &Progress)
965   Записывает в Package->CachedInstalledBytes значение Progress.installedBytes
966   Записывает в Package->CachedTotalBytes значение Progress.totalBytes
968   Объявляет — const float Percent = (Progress.totalBytes > 0) ? 100.0f * (float)Progress.installedBytes / (float)Progress.totalBytes : 0.0f;
969   Вызывает UE_LOGF(LogPlatformDLC, Verbose, "DLC %ls download progress changed: %20llu / %20llu bytes  (%6.2f%%)  %ls", *Package->DLCName.ToString(), Progress.installedBytes, Progress.totalBytes, Percent, Progress.completed ? TEXT("Completed") : TEXT(""))
```

<a id="sym-269606"></a>

## FGDKPlatformDLC::OnPackageLicenseLost

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 974 · function

```
void FGDKPlatformDLC::OnPackageLicenseLost(void * Context)
```

AST · строки 974–984

```
976 Объявляет — TSharedPtr<FPackageData> Package = ((FPackageData::FContext*)Context)->Package.Pin();
978 Объявляет — FScopeLock Lock(&Package->Owner->PackageDataLock);
979 Вызывает Package->Owner->LostLicensePackages.AddUnique(Package)
980 Вызывает Package->Owner->AddToTicker()
982 Вызывает XStoreUnregisterPackageLicenseLost( Package->DLCLicense, Package->PackageLicenseLostToken, false)
```

<a id="sym-269607"></a>

## FGDKPlatformDLC::SetStoreUser

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 987 · function

```
void FGDKPlatformDLC::SetStoreUser(FPlatformUserId PlatformUserId)
```

AST · строки 987–991

```
989 Объявляет — FGDKUserHandle NewStoreUser = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(PlatformUserId);
990 Вызывает SetStoreUserHandle(NewStoreUser)
```

<a id="sym-269608"></a>

## FGDKPlatformDLC::GetStoreUser

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 994 · function

```
FPlatformUserId FGDKPlatformDLC::GetStoreUser() const
```

AST · строки 994–997

```
996 Возвращает CurrentStoreUserId
```

<a id="sym-269609"></a>

## FGDKPlatformDLC::SetStoreUserHandle

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1000 · function

```
void FGDKPlatformDLC::SetStoreUserHandle(const FGDKUserHandle & NewStoreUser)
```

AST · строки 1000–1016

```
1002 Если (NewStoreUser != CurrentStoreUser)
1004   Записывает в CurrentStoreUser значение NewStoreUser
1005   Записывает в CurrentStoreUserId значение IGDKRuntimeModule::Get().GetPlatformIdByUserHandle(NewStoreUser)
1007   Если (CurrentStoreContext != nullptr)
1009     Вызывает XStoreCloseContextHandle(CurrentStoreContext)
1010     Записывает в CurrentStoreContext значение nullptr
1013   Записывает в bPendingProductsRequery значение true
1014   Вызывает AddToTicker()
```

<a id="sym-269610"></a>

## FGDKPlatformDLC::OnUserLoginChanged

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1019 · function

```
void FGDKPlatformDLC::OnUserLoginChanged(bool bSignedIn,int32 ChangedUserIndex,int32)
```

AST · строки 1019–1055

```
1021 Если (!IsInitialized())
1023   Завершает вызов без значения
1026 Объявляет — FPlatformUserId ChangedUserId = FPlatformUserId::CreateFromInternalId(ChangedUserIndex);
1029 Если (bSignedIn && !CurrentStoreUser.IsValid())
1031   Объявляет — FGDKUserHandle NewUser = IGDKRuntimeModule::Get().GetUserHandleByPlatformId(ChangedUserId);
1032   Вызывает SetStoreUserHandle(NewUser)
1033   Завершает вызов без значения
1037 Если (bSignedIn || ChangedUserId != CurrentStoreUserId)
1039   Завершает вызов без значения
1043 Объявляет — FGDKUserHandle NewStoreUser;
1044 Перебор — for (const FGDKUserHandle& Handle : IGDKRuntimeModule::Get().GetAllUserHandles())
1046   Если (Handle != CurrentStoreUser)
1048     Записывает в NewStoreUser значение Handle
1049     Выходит из ближайшего цикла или switch — break;
1054 Вызывает SetStoreUserHandle(NewStoreUser)
```

<a id="sym-269611"></a>

## FGDKPlatformDLC::EnsureValidStoreContext

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1058 · function

```
bool FGDKPlatformDLC::EnsureValidStoreContext()
```

AST · строки 1058–1073

```
1060 Если (CurrentStoreUser.IsValid() && CurrentStoreContext == nullptr)
1062   Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1064   Объявляет — HRESULT hResult = XStoreCreateContext(CurrentStoreUser, &CurrentStoreContext);
1065   Если (FAILED(hResult))
1067     Вызывает UE_LOGF(LogPlatformDLC, Error, "Failed to create store context for user %ls : 0x%X", *LexToString(CurrentStoreUser), hResult)
1068     Возвращает false
1072 Возвращает (CurrentStoreContext != nullptr)
```

<a id="sym-269612"></a>

## FGDKPlatformDLC::ProcessQueryProductsResult

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1076 · function

```
bool FGDKPlatformDLC::ProcessQueryProductsResult(XAsyncBlock * Block)
```

AST · строки 1076–1108

```
1078 Объявляет — XStoreProductQueryHandle QueryHandle = nullptr;
1079 Объявляет — HRESULT hResult = XStoreQueryProductsResult(Block, &QueryHandle);
1080 Если (FAILED(hResult))
1082   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to query DLC products: 0x%X"), hResult)
1083   Возвращает false
1086 Объявляет — auto EnumeratePackageCallback = [](const XStoreProduct* Product, void* Context) { FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context; TSharedPtr<FPackageData> Package = This->FindDLCByStoreId( Product->storeId ); if (Package.IsValid()) { Package->bIsPurchased = Product->isInUserCollection; // @todo: do we need to enumerate Product->skus ? UE_LOG(LogPlatformDLC, Log, TEXT("found available DLC product %-32hs %18hs : %s"), Product->title, Product->storeId, Product->isInUserCollection?TEXT("owned"):TEXT("not owned")); } return true; };
1099 Записывает в hResult значение XStoreEnumerateProductsQuery(QueryHandle, this, EnumeratePackageCallback)
1100 Вызывает XStoreCloseProductsQueryHandle(QueryHandle)
1101 Если (FAILED(hResult))
1103   Вызывает UE_LOG(LogPlatformDLC, Error, TEXT("Failed to enumerate DLC products: 0x%X"), hResult)
1104   Возвращает false
1107 Возвращает true
```

<a id="sym-269613"></a>

## FGDKPlatformDLC::ProcessQueryProductsResult::__anon0d5170fb1002

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1087 · function

```
FGDKPlatformDLC::ProcessQueryProductsResult::__anon0d5170fb1002(const XStoreProduct* Product, void* Context)
```

Лямбда AST · строки 1087–1097

```
1086 Захват лямбды — []
1088 Объявляет — FGDKPlatformDLC* This = (FGDKPlatformDLC*)Context;
1090 Объявляет — TSharedPtr<FPackageData> Package = This->FindDLCByStoreId( Product->storeId );
1091 Если (Package.IsValid())
1093   Записывает в Package->bIsPurchased значение Product->isInUserCollection
1094   Вызывает UE_LOG(LogPlatformDLC, Log, TEXT("found available DLC product %-32hs %18hs : %s"), Product->title, Product->storeId, Product->isInUserCollection?TEXT("owned"):TEXT("not owned"))
1096 Возвращает true
```

<a id="sym-269614"></a>

## FGDKPlatformDLC::FindDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1112 · function

```
TSharedPtr<FGDKPlatformDLC::FPackageData> FGDKPlatformDLC::FindDLC(FName DLCName)
```

AST · строки 1112–1125

```
1114 Объявляет — FScopeLock Lock(&PackageDataLock);
1116 Перебор — for (TSharedPtr<FPackageData> PackageData : AllPackages)
1118   Если (PackageData->DLCName == DLCName)
1120     Возвращает PackageData
1124 Возвращает nullptr
```

<a id="sym-269615"></a>

## FGDKPlatformDLC::FindDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1127 · function

```
TSharedPtr<const FGDKPlatformDLC::FPackageData> FGDKPlatformDLC::FindDLC(FName DLCName) const
```

AST · строки 1127–1131

```
1129 Объявляет — TSharedPtr<FPackageData> Result = const_cast<FGDKPlatformDLC*>(this)->FindDLC(DLCName);
1130 Возвращает Result
```

<a id="sym-269616"></a>

## FGDKPlatformDLC::FindDLCByStoreId

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1133 · function

```
TSharedPtr<FGDKPlatformDLC::FPackageData> FGDKPlatformDLC::FindDLCByStoreId(const char * StoreId)
```

AST · строки 1133–1145

```
1135 Объявляет — FScopeLock Lock(&PackageDataLock);
1136 Перебор — for (const TSharedPtr<FPackageData>& Package : AllPackages)
1138   Если (FCStringAnsi::Strcmp(Package->StoreId, StoreId) == 0)
1140     Возвращает Package
1144 Возвращает nullptr
```

<a id="sym-269617"></a>

## FGDKPlatformDLC::HasEntitlement

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1147 · function

```
bool FGDKPlatformDLC::HasEntitlement(FName DLCName) const
```

AST · строки 1147–1153

```
1149 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1151 Объявляет — TSharedPtr<const FPackageData> Package = FindDLC(DLCName);
1152 Возвращает Package.IsValid() && (Package->LicenseState == ELicenseState::Licensed)
```

<a id="sym-269618"></a>

## FGDKPlatformDLC::GetState

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1155 · function

```
IPlatformDLC::EState FGDKPlatformDLC::GetState(FName DLCName) const
```

AST · строки 1155–1177

```
1157 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1159 Объявляет — TSharedPtr<const FPackageData> Package = FindDLC(DLCName);
1160 Если (Package.IsValid())
1162   Если (Package->MountState == EMountState::Mounted)
1164     Возвращает EState::Mounted
1166   Иначе
1166     Если (Package->DownloadState == EDownloadState::Downloaded)
1168       Возвращает EState::Downloaded
1170     Иначе
1170       Если (Package->DownloadState == EDownloadState::Downloading)
1172         Возвращает EState::Downloading
1176 Возвращает EState::NotInstalled
```

<a id="sym-269619"></a>

## FGDKPlatformDLC::Mount

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1179 · function

```
bool FGDKPlatformDLC::Mount(FName DLCName)
```

AST · строки 1179–1197

```
1181 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1183 Объявляет — TSharedPtr<FPackageData> Package = FindDLC(DLCName);
1184 Если (!Package.IsValid())
1186   Возвращает false
1189 Если (Package->DownloadState != EDownloadState::Downloaded)
1191   Вызывает UE_LOGF(LogPlatformDLC, Error, "DLC %ls must be downloaded before it can be mounted", *DLCName.ToString())
1192   Возвращает false
1195 Записывает в Package->bAllowPurchasePrompt значение true
1196 Возвращает AddToPendingPackages(Package)
```

<a id="sym-269620"></a>

## FGDKPlatformDLC::GetDownloadSize

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1200 · function

```
bool FGDKPlatformDLC::GetDownloadSize(FName DLCName,uint64 & OutCurrentInstallSize,uint64 & OutFullInstallSize) const
```

AST · строки 1200–1222

```
1202 Записывает в OutCurrentInstallSize значение 0
1203 Записывает в OutFullInstallSize значение 0
1205 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1207 Объявляет — TSharedPtr<const FPackageData> Package = FindDLC(DLCName);
1208 Если (!Package.IsValid())
1210   Возвращает false
1214 Если (Package->CachedInstalledBytes == 0 && Package->CachedTotalBytes == UINT64_MAX)
1216   Возвращает false
1219 Записывает в OutCurrentInstallSize значение Package->CachedInstalledBytes
1220 Записывает в OutFullInstallSize значение Package->CachedTotalBytes
1221 Возвращает true
```

<a id="sym-269621"></a>

## FGDKPlatformDLC::GetRootDirectory

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1224 · function

```
FString FGDKPlatformDLC::GetRootDirectory(FName DLCName) const
```

AST · строки 1224–1235

```
1226 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1228 Объявляет — TSharedPtr<const FPackageData> Package = FindDLC(DLCName);
1229 Если (ensure(Package.IsValid() && Package->MountState == EMountState::Mounted))
1231   Возвращает Package->MountPath
1234 Возвращает FString()
```

<a id="sym-269622"></a>

## FGDKPlatformDLC::GetAllDLCNames

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1237 · function

```
TArray<FName> FGDKPlatformDLC::GetAllDLCNames() const
```

AST · строки 1237–1247

```
1239 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1241 Объявляет — FScopeLock Lock(&PackageDataLock);
1243 Объявляет — TArray<FName> DLCNames;
1244 Вызывает DLCNameToStoreIdMap.GetKeys(DLCNames)
1246 Возвращает MoveTemp(DLCNames)
```

<a id="sym-269623"></a>

## FGDKPlatformDLC::GetMountedDLCNames

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1249 · function

```
TArray<FName> FGDKPlatformDLC::GetMountedDLCNames() const
```

AST · строки 1249–1263

```
1251 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1253 Объявляет — TArray<FName> DLCNames;
1254 Перебор — for (const FName& DLCName : GetAllDLCNames())
1256   Если (GetState(DLCName) == EState::Mounted)
1258     Вызывает DLCNames.Add(DLCName)
1262 Возвращает MoveTemp(DLCNames)
```

<a id="sym-269624"></a>

## FGDKPlatformDLC::GetStoreId

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1265 · function

```
FString FGDKPlatformDLC::GetStoreId(FName DLCName) const
```

AST · строки 1265–1276

```
1267 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1269 Объявляет — const FString* StoreIdPtr = DLCNameToStoreIdMap.Find(DLCName);
1270 Если (StoreIdPtr != nullptr)
1272   Возвращает *StoreIdPtr
1275 Возвращает FString()
```

<a id="sym-269625"></a>

## FGDKPlatformDLC::FPackageData::FPackageData

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1281 · function

```
FGDKPlatformDLC::FPackageData::FPackageData(FGDKPlatformDLC * InOwner,const FName & InDLCName,const FString & InStoreId)
```

Границы Ctags · строки 1281–1287

```
1285 Вызывает FCStringAnsi::Strncpy(StoreId, TCHAR_TO_UTF8(*InStoreId), STORE_SKU_ID_SIZE)
1286 Записывает в PackageName значение InDLCName.ToString()
```

<a id="sym-269626"></a>

## FGDKPlatformDLC::FPackageData::~FPackageData

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1292 · function

```
FGDKPlatformDLC::FPackageData::~FPackageData()
```

Границы Ctags · строки 1292–1308

```
1294 Вызывает DestroyInstallationMonitor()
1296 Если (DLCHandle != nullptr)
1298   Вызывает XPackageCloseMountHandle(DLCHandle)
1299   Записывает в DLCHandle значение nullptr
1302 Если (DLCLicense != nullptr)
1304   Вызывает XStoreUnregisterPackageLicenseLost( DLCLicense, PackageLicenseLostToken, true)
1305   Вызывает XStoreCloseLicenseHandle(DLCLicense)
1306   Записывает в DLCLicense значение nullptr
```

<a id="sym-269627"></a>

## FGDKPlatformDLC::FPackageData::OnDownloading

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1310 · function

```
void FGDKPlatformDLC::FPackageData::OnDownloading(const char * InPackageIdentifier)
```

Границы Ctags · строки 1310–1317

```
1313 Вызывает FCStringAnsi::Strncpy(PackageIdentifier, InPackageIdentifier, XPACKAGE_IDENTIFIER_MAX_LENGTH)
1315 Записывает в DownloadState значение EDownloadState::Downloading
1316 Вызывает CreateInstallationMonitor(PackageIdentifier)
```

<a id="sym-269628"></a>

## FGDKPlatformDLC::FPackageData::OnDownloaded

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1320 · function

```
void FGDKPlatformDLC::FPackageData::OnDownloaded(const XPackageDetails & InDetails)
```

Границы Ctags · строки 1320–1332

```
1323 Вызывает FCStringAnsi::Strncpy(PackageIdentifier, InDetails.packageIdentifier, XPACKAGE_IDENTIFIER_MAX_LENGTH)
1324 Записывает в bIsAgeRestricted значение InDetails.ageRestricted
1325 Если (InDetails.displayName[0] != '\0')
1327   Записывает в PackageName значение UTF8_TO_TCHAR(InDetails.displayName)
1330 Записывает в DownloadState значение EDownloadState::Downloaded
1331 Вызывает DestroyInstallationMonitor()
```

<a id="sym-269629"></a>

## FGDKPlatformDLC::FPackageData::OnUninstalled

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1335 · function

```
void FGDKPlatformDLC::FPackageData::OnUninstalled()
```

Границы Ctags · строки 1335–1347

```
1338 Записывает в PackageIdentifier[0] значение '\0'
1339 Вызывает MountPath.Reset()
1340 Вызывает DLCPlugin.Reset()
1341 Вызывает DLCPluginFilePath.Reset()
1342 Записывает в CachedInstalledBytes значение 0
1343 Записывает в MountState значение EMountState::NotMounted
1345 Записывает в DownloadState значение EDownloadState::NotDownloaded
1346 Вызывает DestroyInstallationMonitor()
```

<a id="sym-269630"></a>

## FGDKPlatformDLC::FPackageData::CreateInstallationMonitor

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1350 · function

```
void FGDKPlatformDLC::FPackageData::CreateInstallationMonitor(const char * Identifier)
```

Границы Ctags · строки 1350–1370

```
1352 Если (InstallationMonitorHandle == nullptr)
1354   Объявляет — HRESULT hResult = XPackageCreateInstallationMonitor(Identifier, 0, nullptr, 500, FGDKAsyncTaskQueue::GetGenericQueue(), &InstallationMonitorHandle);
1355   Если (SUCCEEDED(hResult))
1357     Объявляет — XPackageInstallationProgress Progress;
1358     Вызывает XPackageGetInstallationProgress(InstallationMonitorHandle, &Progress)
1359     Записывает в CachedInstalledBytes значение Progress.installedBytes
1360     Записывает в CachedTotalBytes значение Progress.totalBytes
1362     Записывает в hResult значение XPackageRegisterInstallationProgressChanged(InstallationMonitorHandle, &Context, &FGDKPlatformDLC::OnInstallationProgressChanged, &InstallationProgressToken)
1363     Вызывает UE_CLOGF(FAILED(hResult), LogPlatformDLC, Warning, "Failed to register installation progress callback for %ls : 0x%X", *PackageName, hResult)
1365   Иначе
1367     Вызывает UE_LOGF(LogPlatformDLC, Warning, "Failed to create installation monitor for %ls : 0x%X", *PackageName, hResult)
```

<a id="sym-269631"></a>

## FGDKPlatformDLC::FPackageData::DestroyInstallationMonitor

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1373 · function

```
void FGDKPlatformDLC::FPackageData::DestroyInstallationMonitor()
```

Границы Ctags · строки 1373–1383

```
1375 Если (InstallationMonitorHandle != nullptr)
1377   Вызывает XPackageUnregisterInstallationProgressChanged(InstallationMonitorHandle, InstallationProgressToken, true)
1378   Записывает в InstallationProgressToken значение {}
1380   Вызывает XPackageCloseInstallationMonitorHandle(InstallationMonitorHandle)
1381   Записывает в InstallationMonitorHandle значение nullptr
```

<a id="sym-269632"></a>

## FGDKPlatformDLC::Uninstall

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1389 · function

```
bool FGDKPlatformDLC::Uninstall(FName DLCName)
```

AST · строки 1389–1428

```
1391 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1393 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1395 Объявляет — TSharedPtr<FGDKPlatformDLC::FPackageData> Package = FindDLC(DLCName);
1396 Если (Package.IsValid())
1398   Если (Package->DLCHandle == nullptr)
1401     Если (Package->DLCLicense != nullptr)
1403       Вызывает XStoreUnregisterPackageLicenseLost( Package->DLCLicense, Package->PackageLicenseLostToken, true)
1404       Вызывает XStoreCloseLicenseHandle(Package->DLCLicense)
1405       Записывает в Package->DLCLicense значение nullptr
1406       Записывает в Package->LicenseState значение ELicenseState::Unlicensed
1407       Вызывает PostNotification(Package->DLCName, ENotification::Entitlement, false)
1410     Объявляет — bool bSuccess = XPackageUninstallPackage(Package->PackageIdentifier);
1411     Если (bSuccess)
1413       Объявляет — FScopeLock Lock(&PackageDataLock);
1414       Вызывает Package->OnUninstalled()
1416     Вызывает PostNotification(Package->DLCName, ENotification::Uninstalled, bSuccess)
1417     Возвращает true
1419   Иначе
1421     Вызывает UE_LOGF(LogPlatformDLC, Error, "DLC %ls must be unmounted before it can be uninstalled", *DLCName.ToString())
1422     Возвращает false
1427 Возвращает false
```

<a id="sym-269633"></a>

## FGDKPlatformDLC::Download

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1430 · function

```
bool FGDKPlatformDLC::Download(FName DLCName)
```

AST · строки 1430–1479

```
1432 Вызывает checkf(IsInitialized(), TEXT("Platform DLC is not initialized"))
1434 Объявляет — TSharedPtr<FGDKPlatformDLC::FPackageData> Package = FindDLC(DLCName);
1435 Если (!Package.IsValid())
1437   Возвращает false
1440 Если (Package->DownloadState == EDownloadState::Downloaded)
1442   Вызывает PostNotification(DLCName, ENotification::Downloaded, true)
1443   Если (bAutoMountDLC)
1445     Записывает в Package->bAllowPurchasePrompt значение true
1446     Возвращает AddToPendingPackages(Package)
1448   Иначе
1450     Возвращает true
1454 Если (Package->DownloadState == EDownloadState::Downloading)
1457   Объявляет — XPackageChunkSelector Selector { .type = XPackageChunkSelectorType::Chunk, .chunkId = 2 };
1458   Объявляет — HRESULT hResult = XPackageChangeChunkInstallOrder(Package->PackageIdentifier, 1, &Selector);
1459   Вызывает UE_CLOG(FAILED(hResult), LogPlatformDLC, Warning, TEXT("Cannot change DLC install order 0x%X"), hResult)
1461   Возвращает true
1465 Если (!EnsureValidStoreContext())
1467   Возвращает false
1470 Если (!Package->bIsPurchased)
1472   Записывает в Package->bAllowPurchasePrompt значение true
1473   Возвращает AddToPendingPackages(Package)
1475 Иначе
1477   Возвращает AsyncDownloadPackage(Package)
```

<a id="sym-269634"></a>

## FGDKPlatformDLC::AsyncDownloadPackage

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1481 · function

```
bool FGDKPlatformDLC::AsyncDownloadPackage(TSharedPtr<FPackageData> Package)
```

AST · строки 1481–1540

```
1484 Объявляет — HRESULT hResult = AsyncGDKTask( Package->DownloadAsyncTask, [this, Package]( XAsyncBlock* AsyncBlock ) { const char* StoreIds[] = { Package->StoreId }; return XStoreDownloadAndInstallPackagesAsync( CurrentStoreContext, StoreIds, 1, AsyncBlock ); }, [this, Package]( XAsyncBlock* AsyncBlock ) { // early out if the DLC system is being destroyed bool bCancel = (ProcessingState == EProcessingState::Destroying); if (bCancel) { return; } HRESULT hResult; uint32 NumPackages = 0; hResult = XStoreDownloadAndInstallPackagesResultCount( AsyncBlock, &NumPackages ); if (FAILED(hResult) || NumPackages == 0) { UE_LOGF(LogPlatformDLC, Error, "failed to get installing packages count for %ls : 0x%X", *Package->DLCName.ToString(), hResult ); PostNotification(Package->DLCName, ENotification::Downloaded, false); return; } if (NumPackages > 1) // download will still trigger XPackageRegisterPackageInstalled { UE_LOGF(LogPlatformDLC, Error, "expected to get 1 package being downloaded for %ls, but got %d. Installation progress will not be tracked", *Package->DLCName.ToString(), NumPackages ); return; } char PackageIdentifier[XPACKAGE_IDENTIFIER_MAX_LENGTH]; hResult = XStoreDownloadAndInstallPackagesResult( AsyncBlock, 1, &PackageIdentifier ); if (FAILED(hResult)) { UE_LOGF(LogPlatformDLC, Error, "failed to get installing package identifier for %ls : 0x%X", *Package->DLCName.ToString(), hResult ); PostNotification(Package->DLCName, ENotification::Downloaded, false); return; } // the download was successfully started. we must have a valid license for this before we can mount it UE_LOGF(LogPlatformDLC, Log, "Downloading package %ls for DLC %ls", UTF8_TO_TCHAR(PackageIdentifier), *Package->DLCName.ToString() ); { FScopeLock Lock(&PackageDataLock); Package->OnDownloading(PackageIdentifier); } }, FGDKAsyncTaskQueue::GetBackgroundTaskQueue() // completion callback happens on a background thread );
1539 Возвращает SUCCEEDED(hResult)
```

<a id="sym-269635"></a>

## FGDKPlatformDLC::AsyncDownloadPackage::__anon0d5170fb1102

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1487 · function

```
FGDKPlatformDLC::AsyncDownloadPackage::__anon0d5170fb1102( XAsyncBlock* AsyncBlock )
```

Лямбда AST · строки 1487–1494

```
1486 Захват лямбды — [this, Package]
1488 Объявляет — const char* StoreIds[] = { Package->StoreId };
1493 Возвращает XStoreDownloadAndInstallPackagesAsync( CurrentStoreContext, StoreIds, 1, AsyncBlock )
```

<a id="sym-269636"></a>

## FGDKPlatformDLC::AsyncDownloadPackage::__anon0d5170fb1202

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1496 · function

```
FGDKPlatformDLC::AsyncDownloadPackage::__anon0d5170fb1202( XAsyncBlock* AsyncBlock )
```

Лямбда AST · строки 1496–1535

```
1495 Захват лямбды — [this, Package]
1498 Объявляет — bool bCancel = (ProcessingState == EProcessingState::Destroying);
1499 Если (bCancel)
1501   Завершает вызов без значения
1504 Объявляет — HRESULT hResult;
1506 Объявляет — uint32 NumPackages = 0;
1507 Записывает в hResult значение XStoreDownloadAndInstallPackagesResultCount( AsyncBlock, &NumPackages )
1508 Если (FAILED(hResult) || NumPackages == 0)
1510   Вызывает UE_LOGF(LogPlatformDLC, Error, "failed to get installing packages count for %ls : 0x%X", *Package->DLCName.ToString(), hResult )
1511   Вызывает PostNotification(Package->DLCName, ENotification::Downloaded, false)
1512   Завершает вызов без значения
1514 Если (NumPackages > 1)
1516   Вызывает UE_LOGF(LogPlatformDLC, Error, "expected to get 1 package being downloaded for %ls, but got %d. Installation progress will not be tracked", *Package->DLCName.ToString(), NumPackages )
1517   Завершает вызов без значения
1520 Объявляет — char PackageIdentifier[XPACKAGE_IDENTIFIER_MAX_LENGTH];
1521 Записывает в hResult значение XStoreDownloadAndInstallPackagesResult( AsyncBlock, 1, &PackageIdentifier )
1522 Если (FAILED(hResult))
1524   Вызывает UE_LOGF(LogPlatformDLC, Error, "failed to get installing package identifier for %ls : 0x%X", *Package->DLCName.ToString(), hResult )
1525   Вызывает PostNotification(Package->DLCName, ENotification::Downloaded, false)
1526   Завершает вызов без значения
1530 Вызывает UE_LOGF(LogPlatformDLC, Log, "Downloading package %ls for DLC %ls", UTF8_TO_TCHAR(PackageIdentifier), *Package->DLCName.ToString() )
1532 Объявляет — FScopeLock Lock(&PackageDataLock);
1533 Вызывает Package->OnDownloading(PackageIdentifier)
```

<a id="sym-269637"></a>

## FGDKPlatformDLC::Debug_GetStateDescription

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1543 · function

```
FString FGDKPlatformDLC::Debug_GetStateDescription() const
```

AST · строки 1543–1547

```
1545 Возвращает FString::Printf( TEXT("GDK DLC.  Store User: %-3d %-16s   Processing State: %s"), CurrentStoreUserId.GetInternalId(), *IGDKRuntimeModule::Get().GetGamertag(CurrentStoreUser), *LexToString(ProcessingState) )
```

<a id="sym-269638"></a>

## FGDKPlatformDLC::Debug_GetPackageDescription

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1549 · function

```
bool FGDKPlatformDLC::Debug_GetPackageDescription(int PackageIndex,FString & OutDescription,FColor & OutColor) const
```

AST · строки 1549–1602

```
1551 Объявляет — TSharedPtr<FPackageData> Package;
1553 Объявляет — FScopeLock Lock(&PackageDataLock);
1554 Если (!AllPackages.IsValidIndex(PackageIndex))
1556   Возвращает false
1558 Записывает в Package значение AllPackages[PackageIndex]
1561 Если (Package->DownloadState == EDownloadState::NotDownloaded)
1563   Записывает в OutColor значение FColor::Silver
1565 Иначе
1565   Если (Package->DownloadState == EDownloadState::Downloading)
1567     Записывает в OutColor значение FColor::Cyan
1569   Иначе
1569     Если (Package->MountState == EMountState::NotMounted || Package->MountState == EMountState::Unmounted)
1571       Записывает в OutColor значение FColor::Silver
1573     Иначе
1573       Если (Package->MountState == EMountState::Mounted)
1575         Объявляет — bool bIsLicensed = (Package->LicenseState == ELicenseState::Licensed);
1576         Записывает в OutColor значение bIsLicensed ? FColor::Green : FColor::Yellow
1578       Иначе
1578         Если (Package->MountState < EMountState::Mounted)
1580           Записывает в OutColor значение FColor::Yellow
1582         Иначе
1584           Записывает в OutColor значение FColor::Red
1587 Объявляет — FString DownloadState;
1588 Если (Package->DownloadState == EDownloadState::Downloading && Package->CachedTotalBytes > 0 && Package->CachedTotalBytes != UINT64_MAX)
1590   Объявляет — const float Percent = 100.0f * (float)Package->CachedInstalledBytes / (float)Package->CachedTotalBytes;
1591   Записывает в DownloadState значение FString::Printf(TEXT("Downloading(%.0f%%)"), Percent)
1593 Иначе
1595   Записывает в DownloadState значение LexToString(Package->DownloadState)
1598 Объявляет — FString InUserCollection = Package->bIsPurchased ? TEXT("Purchased") : TEXT("Not Purchased");
1600 Записывает в OutDescription значение FString::Printf(TEXT(".......%-30s %-20s %-15s %-15s %-15s (%s)"), *Package->DLCName.ToString(), *DownloadState, *InUserCollection, *LexToString(Package->MountState), *LexToString(Package->LicenseState), *Package->PackageName )
1601 Возвращает true
```

<a id="sym-269639"></a>

## LexToString

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1606 · function

```
FString LexToString(FGDKPlatformDLC::EMountState MountState)
```

AST · строки 1606–1616

```
1608 Выбор ветви — switch (MountState)
1610   Ветка FGDKPlatformDLC::EMountState::NotMounted
1610     Возвращает TEXT("NotMounted")
1611   Ветка FGDKPlatformDLC::EMountState::Mounted
1611     Возвращает TEXT("Mounted")
1612   Ветка FGDKPlatformDLC::EMountState::Unmounted
1612     Возвращает TEXT("Unmounted")
1613   Ветка FGDKPlatformDLC::EMountState::Ignored_AgeRestricted
1613     Возвращает TEXT("Ignored(AgeRestricted)")
1614   Ветка default
1614     Возвращает TEXT("Invalid")
```

<a id="sym-269640"></a>

## LexToString

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1618 · function

```
FString LexToString(FGDKPlatformDLC::ELicenseState LicenseState)
```

AST · строки 1618–1627

```
1620 Выбор ветви — switch(LicenseState)
1622   Ветка FGDKPlatformDLC::ELicenseState::Unlicensed
1622     Возвращает TEXT("Unlicensed")
1623   Ветка FGDKPlatformDLC::ELicenseState::Licensed
1623     Возвращает TEXT("Licensed")
1624   Ветка FGDKPlatformDLC::ELicenseState::LicenseLost
1624     Возвращает TEXT("LicenseLost")
1625   Ветка default
1625     Возвращает TEXT("Invalid")
```

<a id="sym-269641"></a>

## LexToString

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1629 · function

```
FString LexToString(FGDKPlatformDLC::EProcessingState ProcessingState)
```

AST · строки 1629–1651

```
1631 Выбор ветви — switch(ProcessingState)
1633   Ветка FGDKPlatformDLC::EProcessingState::Initializing
1633     Возвращает TEXT("Initializing")
1634   Ветка FGDKPlatformDLC::EProcessingState::Idle
1634     Возвращает TEXT("Idle")
1635   Ветка FGDKPlatformDLC::EProcessingState::QueryingProducts
1635     Возвращает TEXT("QueryingProducts")
1637   Ветка FGDKPlatformDLC::EProcessingState::Purchase_QueryingProduct
1637     Возвращает TEXT("Purchase(QueryingProduct)")
1638   Ветка FGDKPlatformDLC::EProcessingState::Purchase_ShowingPurchaseUI
1638     Возвращает TEXT("Purchase(ShowingPurchaseUI)")
1639   Ветка FGDKPlatformDLC::EProcessingState::Purchase_DownloadRequested
1639     Возвращает TEXT("Purchase(DownloadRequested)")
1640   Ветка FGDKPlatformDLC::EProcessingState::Purchase_Completed
1640     Возвращает TEXT("Purchase(Completed)")
1642   Ветка FGDKPlatformDLC::EProcessingState::Mount_AcquiringLicense
1642     Возвращает TEXT("Mounting(AcquiringLicense)")
1643   Ветка FGDKPlatformDLC::EProcessingState::Mount_MountingPackage
1643     Возвращает TEXT("Mounting(MountingPackage)")
1644   Ветка FGDKPlatformDLC::EProcessingState::Mount_CachingData
1644     Возвращает TEXT("Mounting(CachingData)")
1645   Ветка FGDKPlatformDLC::EProcessingState::Mount_MountingPlugin
1645     Возвращает TEXT("Mounting(MountingPlugin)")
1646   Ветка FGDKPlatformDLC::EProcessingState::Mount_Completed
1646     Возвращает TEXT("Mounting(Completed)")
1648   Ветка FGDKPlatformDLC::EProcessingState::Destroying
1648     Возвращает TEXT("Destroying")
1649   Ветка default
1649     Возвращает TEXT("Invalid")
```

<a id="sym-269642"></a>

## LexToString

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.cpp, строка 1653 · function

```
FString LexToString(FGDKPlatformDLC::EDownloadState DownloadState)
```

AST · строки 1653–1662

```
1655 Выбор ветви — switch(DownloadState)
1657   Ветка FGDKPlatformDLC::EDownloadState::NotDownloaded
1657     Возвращает TEXT("NotDownloaded")
1658   Ветка FGDKPlatformDLC::EDownloadState::Downloading
1658     Возвращает TEXT("Downloading")
1659   Ветка FGDKPlatformDLC::EDownloadState::Downloaded
1659     Возвращает TEXT("Downloaded")
1660   Ветка default
1660     Возвращает TEXT("Invalid")
```

<a id="sym-269643"></a>

## FGDKPlatformDLC::FGDKPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 27 · prototype

```
FGDKPlatformDLC::FGDKPlatformDLC()
```

Реализация для этой записи пока не установлена.

<a id="sym-269644"></a>

## FGDKPlatformDLC::~FGDKPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 28 · prototype

```
FGDKPlatformDLC::~FGDKPlatformDLC()
```

[Разбор связанной реализации](symbols-0270.md#sym-269570)

<a id="sym-269645"></a>

## FGDKPlatformDLC::Shutdown

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 31 · prototype

```
void FGDKPlatformDLC::Shutdown()
```

[Разбор связанной реализации](symbols-0270.md#sym-269575)

Комментарий исходника

```
IPlatformDLC implementation
```

<a id="sym-269646"></a>

## FGDKPlatformDLC::HasEntitlement

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 33 · prototype

```
bool FGDKPlatformDLC::HasEntitlement(FName DLCName) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269617)

<a id="sym-269647"></a>

## FGDKPlatformDLC::GetState

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 34 · prototype

```
EState FGDKPlatformDLC::GetState(FName DLCName) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269618)

<a id="sym-269648"></a>

## FGDKPlatformDLC::Mount

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 36 · prototype

```
bool FGDKPlatformDLC::Mount(FName DLCName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269619)

<a id="sym-269649"></a>

## FGDKPlatformDLC::Unmount

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 37 · prototype

```
bool FGDKPlatformDLC::Unmount(FName DLCName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269602)

<a id="sym-269650"></a>

## FGDKPlatformDLC::Download

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 38 · prototype

```
bool FGDKPlatformDLC::Download(FName DLCName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269633)

<a id="sym-269651"></a>

## FGDKPlatformDLC::Uninstall

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 39 · prototype

```
bool FGDKPlatformDLC::Uninstall(FName DLCName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269632)

<a id="sym-269652"></a>

## FGDKPlatformDLC::GetDownloadSize

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 41 · prototype

```
bool FGDKPlatformDLC::GetDownloadSize(FName DLCName,uint64 & OutCurrentInstallSize,uint64 & OutFullInstallSize) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269620)

<a id="sym-269653"></a>

## FGDKPlatformDLC::GetRootDirectory

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 42 · prototype

```
FString FGDKPlatformDLC::GetRootDirectory(FName DLCName) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269621)

<a id="sym-269654"></a>

## FGDKPlatformDLC::GetAllDLCNames

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 43 · prototype

```
TArray<FName> FGDKPlatformDLC::GetAllDLCNames() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269622)

<a id="sym-269655"></a>

## FGDKPlatformDLC::GetMountedDLCNames

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 44 · prototype

```
TArray<FName> FGDKPlatformDLC::GetMountedDLCNames() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269623)

<a id="sym-269656"></a>

## FGDKPlatformDLC::GetStoreId

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 45 · prototype

```
FString FGDKPlatformDLC::GetStoreId(FName DLCName) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269624)

<a id="sym-269657"></a>

## FGDKPlatformDLC::SetStoreUser

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 47 · prototype

```
void FGDKPlatformDLC::SetStoreUser(FPlatformUserId PlatformUserId)
```

[Разбор связанной реализации](symbols-0270.md#sym-269607)

<a id="sym-269658"></a>

## FGDKPlatformDLC::GetStoreUser

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 48 · prototype

```
FPlatformUserId FGDKPlatformDLC::GetStoreUser() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269608)

<a id="sym-269659"></a>

## FGDKPlatformDLC::Debug_GetStateDescription

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 52 · prototype

```
FString FGDKPlatformDLC::Debug_GetStateDescription() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269637)

<a id="sym-269660"></a>

## FGDKPlatformDLC::Debug_GetPackageDescription

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 53 · prototype

```
bool FGDKPlatformDLC::Debug_GetPackageDescription(int PackageIndex,FString & OutDescription,FColor & OutColor) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269638)

<a id="sym-269661"></a>

## FGDKPlatformDLC::SetStoreUserHandle

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 57 · prototype

```
void FGDKPlatformDLC::SetStoreUserHandle(const FGDKUserHandle & NewStoreUser)
```

[Разбор связанной реализации](symbols-0270.md#sym-269609)

<a id="sym-269662"></a>

## FGDKPlatformDLC::FPackageData::FPackageData

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 82 · prototype

```
FGDKPlatformDLC::FPackageData::FPackageData(FGDKPlatformDLC * InOwner,const FName & InDLCName,const FString & InStoreId)
```

[Разбор связанной реализации](symbols-0270.md#sym-269625)

<a id="sym-269663"></a>

## FGDKPlatformDLC::FPackageData::~FPackageData

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 83 · prototype

```
FGDKPlatformDLC::FPackageData::~FPackageData()
```

[Разбор связанной реализации](symbols-0270.md#sym-269626)

<a id="sym-269664"></a>

## FGDKPlatformDLC::FPackageData::OnDownloading

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 85 · prototype

```
void FGDKPlatformDLC::FPackageData::OnDownloading(const char * InPackageIdentifier)
```

[Разбор связанной реализации](symbols-0270.md#sym-269627)

<a id="sym-269665"></a>

## FGDKPlatformDLC::FPackageData::OnDownloaded

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 86 · prototype

```
void FGDKPlatformDLC::FPackageData::OnDownloaded(const XPackageDetails & InDetails)
```

[Разбор связанной реализации](symbols-0270.md#sym-269628)

<a id="sym-269666"></a>

## FGDKPlatformDLC::FPackageData::OnUninstalled

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 87 · prototype

```
void FGDKPlatformDLC::FPackageData::OnUninstalled()
```

[Разбор связанной реализации](symbols-0270.md#sym-269629)

<a id="sym-269667"></a>

## FGDKPlatformDLC::FPackageData::CreateInstallationMonitor

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 89 · prototype

```
void FGDKPlatformDLC::FPackageData::CreateInstallationMonitor(const char * Identifier)
```

[Разбор связанной реализации](symbols-0270.md#sym-269630)

<a id="sym-269668"></a>

## FGDKPlatformDLC::FPackageData::DestroyInstallationMonitor

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 90 · prototype

```
void FGDKPlatformDLC::FPackageData::DestroyInstallationMonitor()
```

[Разбор связанной реализации](symbols-0270.md#sym-269631)

<a id="sym-269669"></a>

## FGDKPlatformDLC::AsyncInitDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 131 · prototype

```
void FGDKPlatformDLC::AsyncInitDLC(const XPackageDetails & Details,bool bMount,bool bNotify)
```

[Разбор связанной реализации](symbols-0270.md#sym-269577)

<a id="sym-269670"></a>

## FGDKPlatformDLC::FindDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 132 · prototype

```
TSharedPtr<FPackageData> FGDKPlatformDLC::FindDLC(FName DLCName)
```

Реализация для этой записи пока не установлена.

<a id="sym-269671"></a>

## FGDKPlatformDLC::FindDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 133 · prototype

```
TSharedPtr<const FPackageData> FGDKPlatformDLC::FindDLC(FName DLCName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-269672"></a>

## FGDKPlatformDLC::FindDLCByStoreId

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 134 · prototype

```
TSharedPtr<FPackageData> FGDKPlatformDLC::FindDLCByStoreId(const char * StoreId)
```

Реализация для этой записи пока не установлена.

<a id="sym-269673"></a>

## FGDKPlatformDLC::BeginInitializeInternal

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 163 · prototype

```
void FGDKPlatformDLC::BeginInitializeInternal()
```

[Разбор связанной реализации](symbols-0270.md#sym-269571)

<a id="sym-269674"></a>

## FGDKPlatformDLC::AddToPendingPackages

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 165 · prototype

```
bool FGDKPlatformDLC::AddToPendingPackages(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269578)

<a id="sym-269675"></a>

## FGDKPlatformDLC::AsyncQueryingProducts_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 166 · prototype

```
void FGDKPlatformDLC::AsyncQueryingProducts_GameThread()
```

[Разбор связанной реализации](symbols-0270.md#sym-269579)

<a id="sym-269676"></a>

## FGDKPlatformDLC::BeginProcessingPackage_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 167 · prototype

```
void FGDKPlatformDLC::BeginProcessingPackage_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269582)

<a id="sym-269677"></a>

## FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 169 · prototype

```
void FGDKPlatformDLC::Purchase_AsyncShowPurchaseUI_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269583)

<a id="sym-269678"></a>

## FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 170 · prototype

```
void FGDKPlatformDLC::Purchase_AsyncQueryingProduct_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269586)

<a id="sym-269679"></a>

## FGDKPlatformDLC::Purchase_Completed_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 171 · prototype

```
void FGDKPlatformDLC::Purchase_Completed_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269589)

<a id="sym-269680"></a>

## FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 173 · prototype

```
void FGDKPlatformDLC::Mount_AsyncAcquireLicense_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269590)

<a id="sym-269681"></a>

## FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 174 · prototype

```
void FGDKPlatformDLC::Mount_AsyncMountPackage_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269593)

<a id="sym-269682"></a>

## FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 175 · prototype

```
void FGDKPlatformDLC::Mount_CachePackageData_BackgroundThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269597)

<a id="sym-269683"></a>

## FGDKPlatformDLC::Mount_MountPlugin_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 176 · prototype

```
void FGDKPlatformDLC::Mount_MountPlugin_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269599)

<a id="sym-269684"></a>

## FGDKPlatformDLC::Mount_Completed_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 177 · prototype

```
void FGDKPlatformDLC::Mount_Completed_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269600)

<a id="sym-269685"></a>

## FGDKPlatformDLC::LicenseLost_GameThread

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 178 · prototype

```
void FGDKPlatformDLC::LicenseLost_GameThread(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269601)

<a id="sym-269686"></a>

## FGDKPlatformDLC::AsyncDownloadPackage

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 180 · prototype

```
bool FGDKPlatformDLC::AsyncDownloadPackage(TSharedPtr<FPackageData> Package)
```

[Разбор связанной реализации](symbols-0270.md#sym-269634)

<a id="sym-269687"></a>

## FGDKPlatformDLC::EnsureValidStoreContext

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 186 · prototype

```
bool FGDKPlatformDLC::EnsureValidStoreContext()
```

[Разбор связанной реализации](symbols-0270.md#sym-269611)

<a id="sym-269688"></a>

## FGDKPlatformDLC::ProcessQueryProductsResult

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 187 · prototype

```
bool FGDKPlatformDLC::ProcessQueryProductsResult(XAsyncBlock * Block)
```

[Разбор связанной реализации](symbols-0270.md#sym-269612)

<a id="sym-269689"></a>

## FGDKPlatformDLC::OnPackageLicenseLost

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 188 · prototype

```
void FGDKPlatformDLC::OnPackageLicenseLost(void * Context)
```

[Разбор связанной реализации](symbols-0270.md#sym-269606)

<a id="sym-269690"></a>

## FGDKPlatformDLC::OnInstallationProgressChanged

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 189 · prototype

```
void FGDKPlatformDLC::OnInstallationProgressChanged(void * Context,XPackageInstallationMonitorHandle Monitor)
```

[Разбор связанной реализации](symbols-0270.md#sym-269605)

<a id="sym-269691"></a>

## FGDKPlatformDLC::OnUserLoginChanged

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 190 · prototype

```
void FGDKPlatformDLC::OnUserLoginChanged(bool bSignedIn,int32 ChangedUserIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0270.md#sym-269610)

<a id="sym-269692"></a>

## FGDKPlatformDLC::AddToTicker

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 201 · prototype

```
void FGDKPlatformDLC::AddToTicker()
```

[Разбор связанной реализации](symbols-0270.md#sym-269603)

<a id="sym-269693"></a>

## FGDKPlatformDLC::RemoveFromTicker

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 202 · prototype

```
void FGDKPlatformDLC::RemoveFromTicker()
```

[Разбор связанной реализации](symbols-0270.md#sym-269604)

<a id="sym-269694"></a>

## FGDKPlatformDLC::Tick

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLC.h, строка 203 · prototype

```
bool FGDKPlatformDLC::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0270.md#sym-269576)

<a id="sym-269695"></a>

## FGDKPlatformDLCModule::StartupModule

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 27 · function

```
void FGDKPlatformDLCModule::StartupModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-269696"></a>

## FGDKPlatformDLCModule::ShutdownModule

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 32 · function

```
void FGDKPlatformDLCModule::ShutdownModule()
```

AST · строки 32–40

```
34 Вызывает SetOnScreenDebugRender(false)
35 Если (DLCHandler.IsValid())
37   Вызывает DLCHandler->Shutdown()
38   Вызывает DLCHandler.Reset()
```

<a id="sym-269697"></a>

## FGDKPlatformDLCModule::GetPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 42 · function

```
TSharedPtr<IPlatformDLC> FGDKPlatformDLCModule::GetPlatformDLC()
```

AST · строки 42–46

```
44 Вызывает EnsureInitialized()
45 Возвращает DLCHandler
```

<a id="sym-269698"></a>

## FGDKPlatformDLCModule::SetOnScreenDebugRender

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 49 · function

```
void FGDKPlatformDLCModule::SetOnScreenDebugRender(bool bEnable)
```

AST · строки 49–90

```
51 Ветка препроцессора — #if !UE_BUILD_SHIPPING
52   Объявляет — static FTSTicker::FDelegateHandle DebugDrawTickHandle;
54   Объявляет — bool bIsEnabled = (DebugDrawTickHandle.IsValid());
55   Если (bIsEnabled == bEnable)
57     Завершает вызов без значения
60   Если (bEnable)
62     Вызывает EnsureInitialized()
63     Записывает в DebugDrawTickHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("DLCDebugDraw"), 0.0f, [this](float) { if (DLCHandler.IsValid()) { GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, FColor::White, DLCHandler->Debug_GetStateDescription(), false); int PackageIndex = 0; FString PackageDescription; FColor PackageColor; while (DLCHandler->Debug_GetPackageDescription(PackageIndex++, PackageDescription, PackageColor) ) { GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, PackageColor, PackageDescription, false); } } else { GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, FColor::White, TEXT("GDK DLC handler has not been created"), false); } return true; })
84   Иначе
86     Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DebugDrawTickHandle)
87     Вызывает DebugDrawTickHandle.Reset()
```

<a id="sym-269699"></a>

## FGDKPlatformDLCModule::SetOnScreenDebugRender::__anon5e14d1c10102

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 64 · function

```
FGDKPlatformDLCModule::SetOnScreenDebugRender::__anon5e14d1c10102(float)
```

Лямбда AST · строки 64–82

```
63 Захват лямбды — [this]
65 Если (DLCHandler.IsValid())
67   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, FColor::White, DLCHandler->Debug_GetStateDescription(), false)
69   Объявляет — int PackageIndex = 0;
70   Объявляет — FString PackageDescription;
71   Объявляет — FColor PackageColor;
72   Цикл с условием — while (DLCHandler->Debug_GetPackageDescription(PackageIndex++, PackageDescription, PackageColor) )
74     Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, PackageColor, PackageDescription, false)
77 Иначе
79   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 0.0f, FColor::White, TEXT("GDK DLC handler has not been created"), false)
81 Возвращает true
```

<a id="sym-269700"></a>

## FGDKPlatformDLCModule::EnsureInitialized

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 93 · function

```
void FGDKPlatformDLCModule::EnsureInitialized()
```

AST · строки 93–107

```
96 Если (!DLCHandler.IsValid() && IGDKRuntimeModule::Get().IsAvailable())
98   Записывает в DLCHandler значение MakeShared<FGDKPlatformDLC>()
100   Объявляет — bool bAutoInitialize = true;
101   Вызывает GConfig->GetBool(IPlatformDLC::ConfigSectionName, TEXT("AutoInitialize"), bAutoInitialize, GEngineIni)
102   Если (bAutoInitialize)
104     Вызывает DLCHandler->InitializeAsync()
```

<a id="sym-269701"></a>

## __anon5e14d1c10202

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 132 · function

```
__anon5e14d1c10202()
```

Лямбда AST · строки 132–146

```
131 Захват лямбды — []
133 Объявляет — FGDKPlatformDLCModule* Module = FModuleManager::LoadModulePtr<FGDKPlatformDLCModule>("GDKPlatformDLC");
134 Если (Module != nullptr && Module->DLCHandler.IsValid())
136   Вызывает UE_LOGF( LogPlatformDLC, Log, "%ls", *Module->DLCHandler->Debug_GetStateDescription() )
138   Объявляет — int PackageIndex = 0;
139   Объявляет — FString PackageDescription;
140   Объявляет — FColor PackageColor;
141   Цикл с условием — while (Module->DLCHandler->Debug_GetPackageDescription(PackageIndex++, PackageDescription, PackageColor) )
143     Вызывает UE_LOGF( LogPlatformDLC, Log, "%ls", *PackageDescription)
```

<a id="sym-269702"></a>

## __anon5e14d1c10302

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 154 · function

```
__anon5e14d1c10302(const TArray<FString>& Args )
```

Лямбда AST · строки 154–161

```
153 Захват лямбды — []
155 Объявляет — FGDKPlatformDLCModule* Module = FModuleManager::LoadModulePtr<FGDKPlatformDLCModule>("GDKPlatformDLC");
156 Если (Module != nullptr)
158   Объявляет — bool bShow = (Args.Num() == 0) || (FCString::Atoi(*Args[0]) != 0);
159   Вызывает Module->SetOnScreenDebugRender(bShow)
```

<a id="sym-269703"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Private/GDKPlatformDLCModule.cpp, строка 168 · prototype

```
IMPLEMENT_MODULE(FGDKPlatformDLCModule,GDKPlatformDLC)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-269704"></a>

## IGDKPlatformDLCModule::Get

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Public/GDKPlatformDLCModule.h, строка 17 · function

```
IGDKPlatformDLCModule & IGDKPlatformDLCModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<IGDKPlatformDLCModule>("GDKPlatformDLC")
```

<a id="sym-269705"></a>

## IGDKPlatformDLCModule::GetPlatformDLC

Plugins/Experimental/Microsoft/GDKPlatformDLC/Source/GDKPlatformDLC/Public/GDKPlatformDLCModule.h, строка 23 · prototype

```
TSharedPtr<IPlatformDLC> IGDKPlatformDLCModule::GetPlatformDLC()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269706"></a>

## IModelContextProtocolResourceProvider::~IModelContextProtocolResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/IModelContextProtocolResourceProvider.cpp, строка 5 · function

```
IModelContextProtocolResourceProvider::~IModelContextProtocolResourceProvider()
```

AST · строки 5–6

```
6 Пустое тело функции.
```

<a id="sym-269707"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocol.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogModelContextProtocol)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-269708"></a>

## UE::ModelContextProtocol::ValidateToolName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocol.cpp, строка 9 · function

```
UE::ModelContextProtocol::EToolNameValidation UE::ModelContextProtocol::ValidateToolName(const FString & ToolName)
```

Границы Ctags · строки 9–38

```
11 Если (ToolName.IsEmpty())
13   Возвращает EToolNameValidation::Empty
16 Если (ToolName.Len() > 128)
18   Возвращает EToolNameValidation::ExceedsMaxLength
21 Перебор — for (const TCHAR Character : ToolName)
23   Объявляет — const bool bIsAllowed = (Character >= TEXT('A') && Character <= TEXT('Z')) || (Character >= TEXT('a') && Character <= TEXT('z')) || (Character >= TEXT('0') && Character <= TEXT('9')) || Character == TEXT('_') || Character == TEXT('-') || Character == TEXT('.');
31   Если (!bIsAllowed)
33     Возвращает EToolNameValidation::InvalidCharacters
37 Возвращает EToolNameValidation::Valid
```

<a id="sym-269709"></a>

## UE::ModelContextProtocol::Analytics::HashToolIdentifier

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 21 · function

```
FString UE::ModelContextProtocol::Analytics::HashToolIdentifier(const FString & Identifier)
```

AST · строки 21–26

```
23 Объявляет — FTCHARToUTF8 Utf8(*Identifier);
24 Объявляет — const FBlake3Hash Hash = FBlake3::HashBuffer(Utf8.Get(), Utf8.Length());
25 Возвращает LexToString(Hash)
```

<a id="sym-269710"></a>

## UE::ModelContextProtocol::Analytics::IsToolResultSuccess

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 28 · function

```
bool UE::ModelContextProtocol::Analytics::IsToolResultSuccess(const TSharedPtr<FJsonObject> & ResultJson)
```

AST · строки 28–52

```
30 Если (!ResultJson.IsValid())
32   Возвращает false
35 Если (!ResultJson->HasField(TEXT("isError")))
37   Возвращает true
42 Если (!ResultJson->HasTypedField<EJson::Boolean>(TEXT("isError")))
44   Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Tool result has non-bool 'isError' field; treating as error.")
46   Возвращает false
49 Объявляет — bool bIsError = false;
50 Вызывает ResultJson->TryGetBoolField(TEXT("isError"), bIsError)
51 Возвращает !bIsError
```

<a id="sym-269711"></a>

## UE::ModelContextProtocol::Analytics::ParseToolsetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 54 · function

```
FString UE::ModelContextProtocol::Analytics::ParseToolsetName(const FString & FullToolName)
```

AST · строки 54–60

```
56 Объявляет — FString ToolsetName;
57 Объявляет — FString ToolName;
58 Вызывает FullToolName.Split(TEXT("."), &ToolsetName, &ToolName, ESearchCase::CaseSensitive, ESearchDir::FromEnd)
59 Возвращает ToolsetName
```

<a id="sym-269712"></a>

## UE::ModelContextProtocol::Analytics::RecordEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 62 · function

```
void UE::ModelContextProtocol::Analytics::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 62–84

```
64 Если (!bEnableAnalytics)
66   Вызывает UE_LOGF(LogModelContextProtocol, VeryVerbose, "Analytics disabled (ModelContextProtocol.EnableAnalytics=false); skipping event '%ls'", *EventName)
67   Завершает вызов без значения
70 Объявляет — IModelContextProtocolModule* Module = IModelContextProtocolModule::Get();
71 Если (!Module)
73   Завершает вызов без значения
76 Если (!Module->GetAnalyticsProvider().IsValid())
78   Вызывает UE_LOGF(LogModelContextProtocol, VeryVerbose, "No analytics provider set; skipping event '%ls'", *EventName)
79   Завершает вызов без значения
82 Вызывает UE_LOGF(LogModelContextProtocol, VeryVerbose, "Recording analytics event: %ls", *EventName)
83 Вызывает Module->RecordAnalyticsEvent(EventName, Attributes)
```

<a id="sym-269713"></a>

## UE::ModelContextProtocol::Analytics::RecordToolCallEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 86 · function

```
void UE::ModelContextProtocol::Analytics::RecordToolCallEvent(const FString & SessionId,const FString & ToolName,double DurationSeconds,bool bSuccess)
```

AST · строки 86–98

```
88 Объявляет — const FString ToolsetName = ParseToolsetName(ToolName);
90 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
91 Вызывает Attributes.Emplace(TEXT("SessionId"), SessionId)
92 Вызывает Attributes.Emplace(TEXT("ToolsetNameHash"), HashToolIdentifier(ToolsetName))
93 Вызывает Attributes.Emplace(TEXT("ToolNameHash"), HashToolIdentifier(ToolName))
94 Вызывает Attributes.Emplace(TEXT("Duration"), DurationSeconds)
95 Вызывает Attributes.Emplace(TEXT("ResultStatus"), bSuccess ? TEXT("Success") : TEXT("Error"))
97 Вызывает RecordEvent(TEXT("ToolCall"), Attributes)
```

<a id="sym-269714"></a>

## UE::ModelContextProtocol::Analytics::RecordSessionStartEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 100 · function

```
void UE::ModelContextProtocol::Analytics::RecordSessionStartEvent(const FString & SessionId,const FString & NegotiatedProtocolVersion)
```

AST · строки 100–107

```
102 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
103 Вызывает Attributes.Emplace(TEXT("SessionId"), SessionId)
104 Вызывает Attributes.Emplace(TEXT("ProtocolVersion"), NegotiatedProtocolVersion)
106 Вызывает RecordEvent(TEXT("SessionStart"), Attributes)
```

<a id="sym-269715"></a>

## UE::ModelContextProtocol::Analytics::RecordSessionEndEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolAnalytics.cpp, строка 109 · function

```
void UE::ModelContextProtocol::Analytics::RecordSessionEndEvent(const FString & SessionId)
```

AST · строки 109–115

```
111 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
112 Вызывает Attributes.Emplace(TEXT("SessionId"), SessionId)
114 Вызывает RecordEvent(TEXT("SessionEnd"), Attributes)
```

<a id="sym-269716"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FModelContextProtocolModule,ModelContextProtocol)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-269717"></a>

## UE::ModelContextProtocol::Private::__anonf8c1b10a0102

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 26 · function

```
UE::ModelContextProtocol::Private::__anonf8c1b10a0102(const TArray<FString>& Args)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Вызывает IModelContextProtocolModule::GetChecked().RefreshTools()
```

<a id="sym-269718"></a>

## UE::ModelContextProtocol::Private::__anonf8c1b10a0202

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 35 · function

```
UE::ModelContextProtocol::Private::__anonf8c1b10a0202(const TArray<FString>& Args)
```

Лямбда AST · строки 35–55

```
34 Захват лямбды — []
36 Если (IModelContextProtocolModule* Module = IModelContextProtocolModule::Get())
38   Если (Args.Num() > 0)
40     Объявляет — const int32 ParsedPort = FCString::Atoi(*Args[0]);
41     Если (ParsedPort >= 1 && ParsedPort <= 65535)
43       Вызывает Module->StartServer(static_cast<uint32>(ParsedPort))
45     Иначе
47       Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Invalid port %d. Must be 1-65535.", ParsedPort)
50   Иначе
52     Вызывает Module->StartServer()
```

<a id="sym-269719"></a>

## UE::ModelContextProtocol::Private::__anonf8c1b10a0302

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 62 · function

```
UE::ModelContextProtocol::Private::__anonf8c1b10a0302(const TArray<FString>& Args)
```

Лямбда AST · строки 62–67

```
61 Захват лямбды — []
63 Если (IModelContextProtocolModule* Module = IModelContextProtocolModule::Get())
65   Вызывает Module->StopServer()
```

<a id="sym-269720"></a>

## IModelContextProtocolModule::Get

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 71 · function

```
IModelContextProtocolModule * IModelContextProtocolModule::Get()
```

AST · строки 71–74

```
73 Возвращает FModuleManager::GetModulePtr<IModelContextProtocolModule>(UE::ModelContextProtocol::Private::ModuleName)
```

<a id="sym-269721"></a>

## IModelContextProtocolModule::GetChecked

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 76 · function

```
IModelContextProtocolModule & IModelContextProtocolModule::GetChecked()
```

Границы Ctags · строки 76–79

```
78 Возвращает FModuleManager::LoadModuleChecked<IModelContextProtocolModule>(UE::ModelContextProtocol::Private::ModuleName)
```

<a id="sym-269722"></a>

## FModelContextProtocolModule::GetTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 81 · function

```
const TArray<TSharedRef<IModelContextProtocolTool>> & FModelContextProtocolModule::GetTools() const
```

Границы Ctags · строки 81–84

```
83 Возвращает Tools
```

<a id="sym-269723"></a>

## FModelContextProtocolModule::AddReferencedObjects

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 86 · function

```
void FModelContextProtocolModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 86–92

```
88 Перебор — for (const TSharedRef<IModelContextProtocolTool>& Tool : Tools)
90   Вызывает Tool->AddReferencedObjects(Collector)
```

<a id="sym-269724"></a>

## FModelContextProtocolModule::GetReferencerName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 94 · function

```
FString FModelContextProtocolModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FModelContextProtocolModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает TEXT("FModelContextProtocolModule")
```

<a id="sym-269725"></a>

## FModelContextProtocolModule::FindTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 99 · function

```
TSharedPtr<IModelContextProtocolTool> FModelContextProtocolModule::FindTool(const FString & ToolName) const
```

AST · строки 99–107

```
101 Объявляет — const TSharedRef<IModelContextProtocolTool>* Tool = Tools.FindByPredicate( [&ToolName](const TSharedPtr<IModelContextProtocolTool>& Tool) { return Tool->GetName().Equals(ToolName, ESearchCase::IgnoreCase); });
106 Возвращает Tool ? *Tool : TSharedPtr<IModelContextProtocolTool>()
```

<a id="sym-269726"></a>

## FModelContextProtocolModule::FindTool::__anonf8c1b10a0402

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 103 · function

```
FModelContextProtocolModule::FindTool::__anonf8c1b10a0402(const TSharedPtr<IModelContextProtocolTool>& Tool)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&ToolName]
104 Возвращает Tool->GetName().Equals(ToolName, ESearchCase::IgnoreCase)
```

<a id="sym-269727"></a>

## FModelContextProtocolModule::AddTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 109 · function

```
bool FModelContextProtocolModule::AddTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

AST · строки 109–137

```
111 Объявляет — const FString ToolName = Tool->GetName();
113 Если (FindTool(ToolName) != nullptr)
115   Вызывает UE_LOGF(LogModelContextProtocol, Warning, "A ModelContextProtocol tool named \"%ls\" is already registered. All tool names must be globally unique", *ToolName)
116   Возвращает false
119 Выбор ветви — switch (UE::ModelContextProtocol::ValidateToolName(ToolName))
121   Ветка UE::ModelContextProtocol::EToolNameValidation::Empty
122     Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Rejecting tool with empty name; MCP spec requires 1-128 characters")
123     Возвращает false
124   Ветка UE::ModelContextProtocol::EToolNameValidation::ExceedsMaxLength
125     Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Tool name \"%ls\" exceeds MCP spec limit of 128 characters (%d)", *ToolName, ToolName.Len())
126     Выходит из ближайшего цикла или switch — break;
127   Ветка UE::ModelContextProtocol::EToolNameValidation::InvalidCharacters
128     Вызывает UE_LOGF(LogModelContextProtocol, Log, "Tool name \"%ls\" contains characters outside MCP spec (allowed: A-Z, a-z, 0-9, _, -, .)", *ToolName)
129     Выходит из ближайшего цикла или switch — break;
130   Ветка default
131     Выходит из ближайшего цикла или switch — break;
134 Вызывает Tools.Add(Tool)
136 Возвращает true
```

<a id="sym-269728"></a>

## FModelContextProtocolModule::RemoveTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 139 · function

```
bool FModelContextProtocolModule::RemoveTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

AST · строки 139–142

```
141 Возвращает Tools.RemoveSingleSwap(Tool) > 0
```

<a id="sym-269729"></a>

## FModelContextProtocolModule::RefreshTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 144 · function

```
void FModelContextProtocolModule::RefreshTools()
```

AST · строки 144–148

```
146 Вызывает Tools.Reset()
147 Вызывает OnRefreshToolsDelegate.Broadcast()
```

<a id="sym-269730"></a>

## FModelContextProtocolModule::GetResourceProviders

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 150 · function

```
const TArray<TSharedRef<IModelContextProtocolResourceProvider>> & FModelContextProtocolModule::GetResourceProviders() const
```

Границы Ctags · строки 150–153

```
152 Возвращает ResourceProviders
```

<a id="sym-269731"></a>

## FModelContextProtocolModule::AddResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 155 · function

```
void FModelContextProtocolModule::AddResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

Передаёт управление ResourceProviders.AddUnique с аргументами ResourceProvider. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает ResourceProviders.AddUnique(ResourceProvider)
```

<a id="sym-269732"></a>

## FModelContextProtocolModule::RemoveResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 160 · function

```
bool FModelContextProtocolModule::RemoveResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

AST · строки 160–163

```
162 Возвращает ResourceProviders.RemoveSingleSwap(ResourceProvider) > 0
```

<a id="sym-269733"></a>

## FModelContextProtocolModule::SetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 165 · function

```
void FModelContextProtocolModule::SetAnalyticsProvider(const TSharedPtr<IAnalyticsProviderET> & InAnalyticsProvider)
```

AST · строки 165–169

```
167 Объявляет — FScopeLock Lock(&AnalyticsMutex);
168 Записывает в AnalyticsProvider значение InAnalyticsProvider
```

<a id="sym-269734"></a>

## FModelContextProtocolModule::GetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 171 · function

```
TSharedPtr<IAnalyticsProviderET> FModelContextProtocolModule::GetAnalyticsProvider() const
```

AST · строки 171–175

```
173 Объявляет — FScopeLock Lock(&AnalyticsMutex);
174 Возвращает AnalyticsProvider
```

<a id="sym-269735"></a>

## FModelContextProtocolModule::SetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 177 · function

```
void FModelContextProtocolModule::SetAnalyticsEventNamespace(const FString & InNamespace)
```

AST · строки 177–181

```
179 Объявляет — FScopeLock Lock(&AnalyticsMutex);
180 Записывает в AnalyticsEventNamespace значение InNamespace
```

<a id="sym-269736"></a>

## FModelContextProtocolModule::GetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 183 · function

```
FString FModelContextProtocolModule::GetAnalyticsEventNamespace() const
```

AST · строки 183–187

```
185 Объявляет — FScopeLock Lock(&AnalyticsMutex);
186 Возвращает AnalyticsEventNamespace
```

<a id="sym-269737"></a>

## FModelContextProtocolModule::RecordAnalyticsEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 189 · function

```
void FModelContextProtocolModule::RecordAnalyticsEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 189–209

```
194 Объявляет — TSharedPtr<IAnalyticsProviderET> Provider;
195 Объявляет — FString Namespace;
197 Объявляет — FScopeLock Lock(&AnalyticsMutex);
198 Записывает в Provider значение AnalyticsProvider
199 Записывает в Namespace значение AnalyticsEventNamespace
202 Если (!Provider.IsValid())
204   Завершает вызов без значения
207 Объявляет — FString NamespacedEventName = Namespace.IsEmpty() ? EventName : Namespace + TEXT(".") + EventName;
208 Вызывает Provider->RecordEvent(MoveTemp(NamespacedEventName), Attributes)
```

<a id="sym-269738"></a>

## FModelContextProtocolModule::GetServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 211 · function

```
FModelContextProtocolServer * FModelContextProtocolModule::GetServer()
```

Возвращает результат Server.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Server.Get()
```

<a id="sym-269739"></a>

## FModelContextProtocolModule::StartServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 216 · function

```
void FModelContextProtocolModule::StartServer(uint32 Port,const FString & UrlPath)
```

AST · строки 216–224

```
218 Если (!Server)
220   Записывает в Server значение MakeUnique<FModelContextProtocolServer>()
221   Записывает в OnRefreshToolsDelegateHandle значение OnRefreshToolsDelegate.AddRaw(Server.Get(), &FModelContextProtocolServer::ScheduleToolsListChangedBroadcast)
223 Вызывает Server->StartServer(Port, UrlPath)
```

<a id="sym-269740"></a>

## FModelContextProtocolModule::StopServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 226 · function

```
void FModelContextProtocolModule::StopServer()
```

AST · строки 226–235

```
228 Если (Server)
230   Вызывает OnRefreshToolsDelegate.Remove(OnRefreshToolsDelegateHandle)
231   Вызывает OnRefreshToolsDelegateHandle.Reset()
232   Вызывает Server->StopServer()
233   Вызывает Server.Reset()
```

<a id="sym-269741"></a>

## FModelContextProtocolModule::StartupModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 237 · function

```
void FModelContextProtocolModule::StartupModule()
```

AST · строки 237–241

```
239 Вызывает check(Tools.IsEmpty())
240 Вызывает check(ResourceProviders.IsEmpty())
```

<a id="sym-269742"></a>

## FModelContextProtocolModule::ShutdownModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.cpp, строка 243 · function

```
void FModelContextProtocolModule::ShutdownModule()
```

AST · строки 243–252

```
245 Вызывает StopServer()
246 Вызывает Tools.Reset()
247 Вызывает ResourceProviders.Reset()
249 Объявляет — FScopeLock Lock(&AnalyticsMutex);
250 Вызывает AnalyticsProvider.Reset()
```

<a id="sym-269743"></a>

## FModelContextProtocolModule::GetTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 18 · prototype

```
const TArray<TSharedRef<IModelContextProtocolTool>> & FModelContextProtocolModule::GetTools() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269722)

Комментарий исходника

```
~ Begin IModelContextProtocolModule implementation
```

<a id="sym-269744"></a>

## FModelContextProtocolModule::FindTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 19 · prototype

```
TSharedPtr<IModelContextProtocolTool> FModelContextProtocolModule::FindTool(const FString & ToolName) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269725)

<a id="sym-269745"></a>

## FModelContextProtocolModule::AddTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 20 · prototype

```
bool FModelContextProtocolModule::AddTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

[Разбор связанной реализации](symbols-0270.md#sym-269727)

<a id="sym-269746"></a>

## FModelContextProtocolModule::RemoveTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 21 · prototype

```
bool FModelContextProtocolModule::RemoveTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

[Разбор связанной реализации](symbols-0270.md#sym-269728)

<a id="sym-269747"></a>

## FModelContextProtocolModule::OnRefreshTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 22 · function

```
FOnRefreshTools & FModelContextProtocolModule::OnRefreshTools()
```

Границы Ctags · строки 22–22

```
22 Возвращает OnRefreshToolsDelegate
```

<a id="sym-269748"></a>

## FModelContextProtocolModule::RefreshTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 23 · prototype

```
void FModelContextProtocolModule::RefreshTools()
```

[Разбор связанной реализации](symbols-0270.md#sym-269729)

<a id="sym-269749"></a>

## FModelContextProtocolModule::GetServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 25 · prototype

```
FModelContextProtocolServer * FModelContextProtocolModule::GetServer()
```

[Разбор связанной реализации](symbols-0270.md#sym-269738)

<a id="sym-269750"></a>

## FModelContextProtocolModule::StartServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 26 · prototype

```
void FModelContextProtocolModule::StartServer(uint32 Port=UE::ModelContextProtocol::DefaultServerPort,const FString & UrlPath=UE::ModelContextProtocol::DefaultServerUrlPath)
```

[Разбор связанной реализации](symbols-0270.md#sym-269739)

<a id="sym-269751"></a>

## FModelContextProtocolModule::StopServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 27 · prototype

```
void FModelContextProtocolModule::StopServer()
```

[Разбор связанной реализации](symbols-0270.md#sym-269740)

<a id="sym-269752"></a>

## FModelContextProtocolModule::SetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 29 · prototype

```
void FModelContextProtocolModule::SetAnalyticsProvider(const TSharedPtr<IAnalyticsProviderET> & InAnalyticsProvider)
```

[Разбор связанной реализации](symbols-0270.md#sym-269733)

<a id="sym-269753"></a>

## FModelContextProtocolModule::GetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 30 · prototype

```
TSharedPtr<IAnalyticsProviderET> FModelContextProtocolModule::GetAnalyticsProvider() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269734)

<a id="sym-269754"></a>

## FModelContextProtocolModule::SetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 31 · prototype

```
void FModelContextProtocolModule::SetAnalyticsEventNamespace(const FString & InNamespace)
```

[Разбор связанной реализации](symbols-0270.md#sym-269735)

<a id="sym-269755"></a>

## FModelContextProtocolModule::GetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 32 · prototype

```
FString FModelContextProtocolModule::GetAnalyticsEventNamespace() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269736)

<a id="sym-269756"></a>

## FModelContextProtocolModule::RecordAnalyticsEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 33 · prototype

```
void FModelContextProtocolModule::RecordAnalyticsEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0270.md#sym-269737)

<a id="sym-269757"></a>

## FModelContextProtocolModule::GetResourceProviders

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 35 · prototype

```
const TArray<TSharedRef<IModelContextProtocolResourceProvider>> & FModelContextProtocolModule::GetResourceProviders() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269730)

<a id="sym-269758"></a>

## FModelContextProtocolModule::AddResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 36 · prototype

```
void FModelContextProtocolModule::AddResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

[Разбор связанной реализации](symbols-0270.md#sym-269731)

<a id="sym-269759"></a>

## FModelContextProtocolModule::RemoveResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 37 · prototype

```
bool FModelContextProtocolModule::RemoveResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

[Разбор связанной реализации](symbols-0270.md#sym-269732)

<a id="sym-269760"></a>

## FModelContextProtocolModule::StartupModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 41 · prototype

```
void FModelContextProtocolModule::StartupModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269741)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-269761"></a>

## FModelContextProtocolModule::ShutdownModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 42 · prototype

```
void FModelContextProtocolModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0270.md#sym-269742)

<a id="sym-269762"></a>

## FModelContextProtocolModule::AddReferencedObjects

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 46 · prototype

```
void FModelContextProtocolModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0270.md#sym-269723)

Комментарий исходника

```
~ Begin FGCObject implementation
```

<a id="sym-269763"></a>

## FModelContextProtocolModule::GetReferencerName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolModule.h, строка 47 · prototype

```
FString FModelContextProtocolModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269724)

<a id="sym-269764"></a>

## FModelContextProtocolResourceDescriptor::FModelContextProtocolResourceDescriptor

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 5 · function

```
FModelContextProtocolResourceDescriptor::FModelContextProtocolResourceDescriptor(const FString & Uri,const TOptional<FString> & Name,const TOptional<FString> & Title,const TOptional<FString> & Description,const TOptional<FString> & MimeType)
```

AST · строки 5–25

```
8 Вызывает JsonResourceObject.Set(TEXT("uri"), Uri)
9 Если (Name.IsSet())
11   Вызывает JsonResourceObject.Set(TEXT("name"), *Name)
13 Если (Title.IsSet())
15   Вызывает JsonResourceObject.Set(TEXT("title"), *Title)
17 Если (Description.IsSet())
19   Вызывает JsonResourceObject.Set(TEXT("description"), *Description)
21 Если (MimeType.IsSet())
23   Вызывает JsonResourceObject.Set(TEXT("mimeType"), *MimeType)
```

<a id="sym-269765"></a>

## FModelContextProtocolResourceDescriptor::GetUri

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 27 · function

```
FString FModelContextProtocolResourceDescriptor::GetUri() const
```

AST · строки 27–30

```
29 Возвращает JsonResourceObject.AsJsonObject()->GetStringField(TEXT("uri"))
```

<a id="sym-269766"></a>

## FModelContextProtocolResourceDescriptor::GetJsonObject

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 32 · function

```
TSharedRef<FJsonObject> FModelContextProtocolResourceDescriptor::GetJsonObject() const
```

Возвращает результат JsonResourceObject.AsJsonObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает JsonResourceObject.AsJsonObject()
```

<a id="sym-269767"></a>

## FModelContextProtocolResource::FModelContextProtocolResource

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 37 · function

```
FModelContextProtocolResource::FModelContextProtocolResource(const FString & Uri,FString && TextContent,const TOptional<FString> & Name,const TOptional<FString> & Title,const TOptional<FString> & MimeType)
```

AST · строки 37–41

```
38 Инициализирует — : FModelContextProtocolResourceDescriptor(Uri, Name, Title, /*Description*/{}, MimeType)
40 Вызывает JsonResourceObject.Set(TEXT("text"), MoveTemp(TextContent))
```

<a id="sym-269768"></a>

## FModelContextProtocolResource::FModelContextProtocolResource

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 43 · function

```
FModelContextProtocolResource::FModelContextProtocolResource(const FString & Uri,const TArrayView<uint8> & BlobContent,const TOptional<FString> & Name,const TOptional<FString> & Title,const TOptional<FString> & MimeType)
```

AST · строки 43–47

```
44 Инициализирует — : FModelContextProtocolResourceDescriptor(Uri, Name, Title, /*Description*/{}, MimeType)
46 Вызывает JsonResourceObject.Set(TEXT("blob"), FBase64::Encode(BlobContent.GetData(), BlobContent.NumBytes()))
```

<a id="sym-269769"></a>

## FModelContextProtocolResourceDescriptorList::Add

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 49 · function

```
void FModelContextProtocolResourceDescriptorList::Add(const FModelContextProtocolResourceDescriptor & ResourceDescriptor,const TSharedRef<const IModelContextProtocolResourceProvider> & ResourceProvider)
```

AST · строки 49–58

```
54 Вызывает JsonResourceDescriptorArray.Add(ResourceDescriptor.GetJsonObject())
57 Вызывает ResourceUriToProvider.Add(ResourceDescriptor.GetUri(), ResourceProvider)
```

<a id="sym-269770"></a>

## FModelContextProtocolResourceDescriptorList::Reset

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 60 · function

```
void FModelContextProtocolResourceDescriptorList::Reset()
```

AST · строки 60–64

```
62 Вызывает ReleaseJsonArray()
63 Вызывает ResourceUriToProvider.Reset()
```

<a id="sym-269771"></a>

## FModelContextProtocolResourceDescriptorList::Num

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 66 · function

```
int32 FModelContextProtocolResourceDescriptorList::Num() const
```

Возвращает результат JsonResourceDescriptorArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает JsonResourceDescriptorArray.Num()
```

<a id="sym-269772"></a>

## FModelContextProtocolResourceDescriptorList::GetJsonArray

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 71 · function

```
TSharedRef<FJsonValueArray> FModelContextProtocolResourceDescriptorList::GetJsonArray() const
```

Возвращает результат JsonResourceDescriptorArray.AsJsonValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает JsonResourceDescriptorArray.AsJsonValue()
```

<a id="sym-269773"></a>

## FModelContextProtocolResourceDescriptorList::ReleaseJsonArray

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 76 · function

```
void FModelContextProtocolResourceDescriptorList::ReleaseJsonArray()
```

AST · строки 76–79

```
78 Записывает в JsonResourceDescriptorArray значение FJsonDomBuilder::FArray()
```

<a id="sym-269774"></a>

## FModelContextProtocolResourceDescriptorList::FindResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolResources.cpp, строка 81 · function

```
TSharedPtr<const IModelContextProtocolResourceProvider> FModelContextProtocolResourceDescriptorList::FindResourceProvider(const FString & Uri) const
```

AST · строки 81–88

```
83 Если (const TSharedRef<const IModelContextProtocolResourceProvider>* ResourceProvider = ResourceUriToProvider.Find(Uri))
85   Возвращает *ResourceProvider
87 Возвращает nullptr
```

<a id="sym-269775"></a>

## UE::ModelContextProtocol::Private::GetPostInitMethods

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 40 · function

```
const TArray<FString> & UE::ModelContextProtocol::Private::GetPostInitMethods()
```

Границы Ctags · строки 40–51

```
42 Объявляет — static const TArray<FString> MethodNames = { Methods::NotificationsInitialized, Methods::NotificationsCancelled, Methods::ToolsList, Methods::ToolsCall, Methods::ResourcesList, Methods::ResourcesRead, };
50 Возвращает MethodNames
```

<a id="sym-269776"></a>

## UE::ModelContextProtocol::Private::GetProtocolVersionFromRequestHeaders

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 53 · function

```
bool UE::ModelContextProtocol::Private::GetProtocolVersionFromRequestHeaders(const FHttpServerRequest & Request,FString & OutProtocolVersion)
```

AST · строки 53–64

```
55 Если (const TArray<FString>* Headers = Request.Headers.Find(McpProtocolVersionHeader))
57   Если (!Headers->IsEmpty())
59     Записывает в OutProtocolVersion значение (*Headers)[0]
60     Возвращает true
63 Возвращает false
```

<a id="sym-269777"></a>

## UE::ModelContextProtocol::Private::CompleteWithResponseCode

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 66 · prototype

```
void UE::ModelContextProtocol::Private::CompleteWithResponseCode(const FHttpResultCallback & OnComplete,EHttpServerResponseCodes ResponseCode)
```

[Разбор связанной реализации](symbols-0270.md#sym-269786)

<a id="sym-269778"></a>

## UE::ModelContextProtocol::Private::ValidateOriginHeader

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 73 · function

```
bool UE::ModelContextProtocol::Private::ValidateOriginHeader(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 73–121

```
75 Объявляет — const TArray<FString>* OriginHeaders = Request.Headers.Find(TEXT("Origin"));
76 Если (!OriginHeaders || OriginHeaders->IsEmpty())
79   Возвращает true
82 Объявляет — const FString& Origin = (*OriginHeaders)[0];
85 Объявляет — FString OriginHost;
86 Объявляет — FString SchemeAndRest;
87 Если (Origin.Split(TEXT("://"), &SchemeAndRest, &OriginHost))
90   Объявляет — FString Host;
91   Если (OriginHost.StartsWith(TEXT("[")))
93     Объявляет — int32 CloseBracket;
94     Если (OriginHost.FindChar(TEXT(']'), CloseBracket))
96       Записывает в Host значение OriginHost.Left(CloseBracket + 1)
98     Иначе
100       Записывает в Host значение OriginHost
103   Иначе
105     Объявляет — FString Port;
106     Если (!OriginHost.Split(TEXT(":"), &Host, &Port))
108       Записывает в Host значение OriginHost
112   Если (Host == TEXT("localhost") || Host == TEXT("127.0.0.1") || Host == TEXT("[::1]"))
114     Возвращает true
118 Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Rejected request with disallowed Origin: %ls", *Origin)
119 Вызывает CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::Forbidden)
120 Возвращает false
```

<a id="sym-269779"></a>

## UE::ModelContextProtocol::Private::GetJsonObjectFromRequestBody

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 147 · function

```
TSharedPtr<FJsonObject> UE::ModelContextProtocol::Private::GetJsonObjectFromRequestBody(const TArray<uint8> & InRequestBody)
```

AST · строки 147–159

```
149 Объявляет — const FUtf8StringView IncomingRequestBody(reinterpret_cast<const UTF8CHAR*>(InRequestBody.GetData()), InRequestBody.Num());
150 Объявляет — TSharedPtr<FJsonObject> BodyObject = MakeShared<FJsonObject>();
151 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::CreateFromView(IncomingRequestBody);
153 Если (FJsonSerializer::Deserialize(JsonReader, BodyObject) && BodyObject.IsValid())
155   Возвращает BodyObject
158 Возвращает nullptr
```

<a id="sym-269780"></a>

## UE::ModelContextProtocol::Private::CreateJsonRpcErrorResponse

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 161 · function

```
TUniquePtr<FHttpServerResponse> UE::ModelContextProtocol::Private::CreateJsonRpcErrorResponse(const TSharedPtr<FJsonValue> & RequestId,int32 ErrorCode,const FString & ErrorMessage,EHttpServerResponseCodes ResponseCode=EHttpServerResponseCodes::BadRequest)
```

AST · строки 161–179

```
163 Объявляет — FJsonDomBuilder::FObject ErrorObject;
164 Вызывает ErrorObject.Set(TEXT("code"), ErrorCode)
165 Вызывает ErrorObject.Set(TEXT("message"), ErrorMessage)
167 Объявляет — FJsonDomBuilder::FObject ResponseObject;
168 Вызывает ResponseObject.Set(TEXT("jsonrpc"), UE::ModelContextProtocol::JsonRpcVersion)
169 Вызывает ResponseObject.Set(TEXT("id"), RequestId.IsValid() ? RequestId : MakeShared<FJsonValueNull>())
170 Вызывает ResponseObject.Set(TEXT("error"), ErrorObject)
172 Объявляет — FUtf8String ResponseStr;
173 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR>> JsonWriter = TJsonWriterFactory<UTF8CHAR>::Create(&ResponseStr);
174 Вызывает FJsonSerializer::Serialize(ResponseObject.AsJsonObject(), JsonWriter)
176 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(MoveTemp(ResponseStr), TEXT("application/json"));
177 Записывает в Response->Code значение ResponseCode
178 Возвращает Response
```

<a id="sym-269781"></a>

## UE::ModelContextProtocol::Private::CreateJsonRpcResultResponse

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 182 · function

```
TUniquePtr<FHttpServerResponse> UE::ModelContextProtocol::Private::CreateJsonRpcResultResponse(const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonValue> & Result,const FString * SessionId=nullptr)
```

AST · строки 182–204

```
184 Если (!ensureMsgf(RequestId.IsValid(), TEXT("JSON-RPC responses *MUST* have a valid request id. Requests without an id must be treated as notifications and should not be replied to.")))
186   Возвращает CreateJsonRpcErrorResponse(RequestId, static_cast<int32>(EJsonRpcErrorCode::InternalError), TEXT("Replying to request with unknown RequestId"))
189 Объявляет — FJsonDomBuilder::FObject ResponseObject;
190 Вызывает ResponseObject.Set(TEXT("jsonrpc"), JsonRpcVersion)
191 Вызывает ResponseObject.Set(TEXT("id"), RequestId)
192 Вызывает ResponseObject.Set(TEXT("result"), Result)
194 Объявляет — FUtf8String ResponseStr;
195 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR>> JsonWriter = TJsonWriterFactory<UTF8CHAR>::Create(&ResponseStr);
196 Вызывает FJsonSerializer::Serialize(ResponseObject.AsJsonObject(), JsonWriter)
198 Объявляет — TUniquePtr<FHttpServerResponse> ServerResponse = FHttpServerResponse::Create(MoveTemp(ResponseStr), TEXT("application/json"));
199 Если (SessionId)
201   Вызывает ServerResponse->Headers.Add(McpSessionIdHeader, {*SessionId})
203 Возвращает ServerResponse
```

<a id="sym-269782"></a>

## UE::ModelContextProtocol::Private::CompleteWithError

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 206 · function

```
void UE::ModelContextProtocol::Private::CompleteWithError(const FHttpResultCallback & OnComplete,const TSharedPtr<FJsonValue> & RequestId,UE::ModelContextProtocol::Private::EJsonRpcErrorCode ErrorCode,const FString & ErrorMessage,EHttpServerResponseCodes ResponseCode=EHttpServerResponseCodes::BadRequest)
```

AST · строки 206–210

```
208 Вызывает UE_LOGF(LogModelContextProtocol, Error, "%ls", *ErrorMessage)
209 Вызывает OnComplete(CreateJsonRpcErrorResponse(RequestId, static_cast<int32>(ErrorCode), ErrorMessage, ResponseCode))
```

<a id="sym-269783"></a>

## UE::ModelContextProtocol::Private::CompleteWithResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 212 · function

```
void UE::ModelContextProtocol::Private::CompleteWithResult(const FHttpResultCallback & OnComplete,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonValue> & Result,const FString * SessionId=nullptr)
```

AST · строки 212–215

```
214 Вызывает OnComplete(CreateJsonRpcResultResponse(RequestId, Result, SessionId))
```

<a id="sym-269784"></a>

## UE::ModelContextProtocol::Private::CompleteWithResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 217 · function

```
void UE::ModelContextProtocol::Private::CompleteWithResult(const FHttpResultCallback & OnComplete,const TSharedPtr<FJsonValue> & RequestId,const FJsonDomBuilder::FObject & Result,const FString * SessionId=nullptr)
```

AST · строки 217–220

```
219 Вызывает OnComplete(CreateJsonRpcResultResponse(RequestId, Result.AsJsonValue(), SessionId))
```

<a id="sym-269785"></a>

## UE::ModelContextProtocol::Private::CompleteWithResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 223 · function

```
void UE::ModelContextProtocol::Private::CompleteWithResult(const FHttpResultCallback & OnComplete,const TSharedPtr<FJsonValue> & RequestId,const ResultType & Result,const FString * SessionId=nullptr)
```

AST · строки 223–235

```
225 Объявляет — TSharedPtr<FJsonObject> JsonResult = FJsonObjectConverter::UStructToJsonObject<ResultType>(Result);
226 Если (!ensure(JsonResult.IsValid()))
228   Вызывает CompleteWithError( OnComplete, RequestId, EJsonRpcErrorCode::InternalError, FString::Printf(TEXT("Error forming response")))
230   Завершает вызов без значения
233 Объявляет — TSharedPtr<FJsonValue> JsonResultValue = MakeShared<FJsonValueObject>(JsonResult);
234 Вызывает CompleteWithResult(OnComplete, RequestId, JsonResultValue, SessionId)
```

<a id="sym-269786"></a>

## UE::ModelContextProtocol::Private::CompleteWithResponseCode

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 237 · function

```
void UE::ModelContextProtocol::Private::CompleteWithResponseCode(const FHttpResultCallback & OnComplete,EHttpServerResponseCodes ResponseCode)
```

AST · строки 237–242

```
239 Объявляет — TUniquePtr<FHttpServerResponse> Response = MakeUnique<FHttpServerResponse>();
240 Записывает в Response->Code значение ResponseCode
241 Вызывает OnComplete(MoveTemp(Response))
```

<a id="sym-269787"></a>

## UE::ModelContextProtocol::Private::ParseParamsOrError

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 245 · function

```
bool UE::ModelContextProtocol::Private::ParseParamsOrError(const TCHAR * MethodName,const TSharedPtr<FJsonValue> & RequestId,const FHttpResultCallback & OnComplete,const TSharedPtr<FJsonObject> & JsonParams,ParamsType & OutParams)
```

AST · строки 245–263

```
248 Если (!JsonParams.IsValid())
250   Вызывает CompleteWithError( OnComplete, RequestId, EJsonRpcErrorCode::InvalidParams, FString::Printf(TEXT("Expected params for call to \"%s\""), MethodName))
252   Возвращает false
254 Объявляет — FText OutFailReason;
255 Если (!FJsonObjectConverter::JsonObjectToUStruct<ParamsType>(JsonParams.ToSharedRef(), &OutParams, /*CheckFlags*/CPF_None, /*SkipFlags*/CPF_None, /*bStrictMode*/false, &OutFailReason))
257   Вызывает CompleteWithError( OnComplete, RequestId, EJsonRpcErrorCode::InvalidParams, FString::Printf(TEXT("Invalid %s params: %s"), MethodName, *OutFailReason.ToString()))
259   Возвращает false
262 Возвращает true
```

<a id="sym-269788"></a>

## UE::ModelContextProtocol::Private::GetSessionIdFromRequestHeaders

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 265 · function

```
bool UE::ModelContextProtocol::Private::GetSessionIdFromRequestHeaders(const FHttpServerRequest & Request,FString & OutSessionId)
```

AST · строки 265–276

```
267 Если (const TArray<FString>* McpSessionIdHeaders = Request.Headers.Find(McpSessionIdHeader))
269   Если (!McpSessionIdHeaders->IsEmpty())
271     Записывает в OutSessionId значение (*McpSessionIdHeaders)[0]
272     Возвращает true
275 Возвращает false
```

<a id="sym-269789"></a>

## UE::ModelContextProtocol::Private::FormatSSEMessage

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 278 · function

```
FUtf8String UE::ModelContextProtocol::Private::FormatSSEMessage(const FUtf8String & Message)
```

AST · строки 278–281

```
280 Возвращает UTF8TEXT("event: message\r\ndata: ") + Message + UTF8TEXT("\r\n\r\n")
```

<a id="sym-269790"></a>

## UE::ModelContextProtocol::Private::CreateJsonRpcProgressResponse

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 283 · function

```
TUniquePtr<FHttpServerResponse> UE::ModelContextProtocol::Private::CreateJsonRpcProgressResponse(const TSharedRef<FJsonValue> & ProgressToken,int32 Progress)
```

AST · строки 283–303

```
285 Объявляет — FJsonDomBuilder::FObject ParamsObject;
286 Вызывает ParamsObject.Set(TEXT("progressToken"), ProgressToken)
287 Вызывает ParamsObject.Set(TEXT("progress"), Progress)
289 Объявляет — FJsonDomBuilder::FObject ResponseObject;
290 Вызывает ResponseObject.Set(TEXT("jsonrpc"), UE::ModelContextProtocol::JsonRpcVersion)
291 Вызывает ResponseObject.Set(TEXT("method"), TEXT("notifications/progress"))
292 Вызывает ResponseObject.Set(TEXT("params"), ParamsObject)
294 Объявляет — FUtf8String ResponseStr;
295 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>> JsonWriter = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>::Create(&ResponseStr);
296 Вызывает FJsonSerializer::Serialize(ResponseObject.AsJsonObject(), JsonWriter)
298 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(UE::ModelContextProtocol::Private::FormatSSEMessage(ResponseStr), UE::ModelContextProtocol::ContentTypeEventStream);
299 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
300 Вызывает EnumAddFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite)
302 Возвращает Response
```

<a id="sym-269791"></a>

## UE::ModelContextProtocol::Private::SendProgressUpdate

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 305 · function

```
void UE::ModelContextProtocol::Private::SendProgressUpdate(const FHttpResultCallback & ResponseCallback,const TSharedRef<FJsonValue> & ProgressToken,int32 Progress)
```

AST · строки 305–308

```
307 Вызывает ResponseCallback(CreateJsonRpcProgressResponse(ProgressToken, Progress))
```

<a id="sym-269792"></a>

## UE::ModelContextProtocol::Private::CreateJsonRpcNotificationResponse

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 310 · function

```
TUniquePtr<FHttpServerResponse> UE::ModelContextProtocol::Private::CreateJsonRpcNotificationResponse(const FString & Method)
```

AST · строки 310–326

```
312 Объявляет — FJsonDomBuilder::FObject NotificationObject;
313 Вызывает NotificationObject.Set(TEXT("jsonrpc"), UE::ModelContextProtocol::JsonRpcVersion)
314 Вызывает NotificationObject.Set(TEXT("method"), Method)
315 Вызывает NotificationObject.Set(TEXT("params"), FJsonDomBuilder::FObject())
317 Объявляет — FUtf8String ResponseStr;
318 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>> JsonWriter = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>::Create(&ResponseStr);
319 Вызывает FJsonSerializer::Serialize(NotificationObject.AsJsonObject(), JsonWriter)
321 Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(UE::ModelContextProtocol::Private::FormatSSEMessage(ResponseStr), UE::ModelContextProtocol::ContentTypeEventStream);
322 Записывает в Response->Code значение EHttpServerResponseCodes::Ok
323 Вызывает EnumAddFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites | EHttpServerResponseFlags::SkipHeaderWrite)
325 Возвращает Response
```

<a id="sym-269793"></a>

## UE::ModelContextProtocol::Private::ApplyPagination

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 334 · function

```
bool UE::ModelContextProtocol::Private::ApplyPagination(const TArray<TSharedPtr<FJsonValue>> & AllItems,const TSharedPtr<FJsonObject> & Params,FPaginationResult & OutResult,FString & OutError)
```

AST · строки 334–398

```
336 Объявляет — const int32 PageSize = UE::ModelContextProtocol::PaginationPageSize;
338 Если (PageSize <= 0)
340   Записывает в OutResult.Items значение AllItems
341   Возвращает true
344 Объявляет — int32 Offset = 0;
346 Если (Params.IsValid())
348   Объявляет — FString Cursor;
349   Если (Params->TryGetStringField(TEXT("cursor"), Cursor) && !Cursor.IsEmpty())
351     Объявляет — FString DecodedCursor;
352     Объявляет — auto IsAllDigits = [](const FString& String) { for (TCHAR Character : String) { if (!FChar::IsDigit(Character)) { return false; } } return true; };
363     Если (!FBase64::Decode(Cursor, DecodedCursor) || DecodedCursor.IsEmpty() || !IsAllDigits(DecodedCursor))
365       Записывает в OutError значение TEXT("Invalid pagination cursor")
366       Возвращает false
369     Объявляет — const int64 DecodedOffset = FCString::Atoi64(*DecodedCursor);
370     Если (DecodedOffset < 0 || DecodedOffset > MAX_int32)
372       Записывает в OutError значение TEXT("Invalid pagination cursor")
373       Возвращает false
375     Записывает в Offset значение static_cast<int32>(DecodedOffset)
379 Если (Offset > AllItems.Num())
381   Записывает в Offset значение AllItems.Num()
384 Объявляет — const int32 End = static_cast<int32>(FMath::Min(static_cast<int64>(Offset) + PageSize, static_cast<int64>(AllItems.Num())));
386 Вызывает OutResult.Items.Reserve(End - Offset)
387 Цикл — for (int32 Index = Offset; Index < End; ++Index)
389   Вызывает OutResult.Items.Add(AllItems[Index])
392 Если (End < AllItems.Num())
394   Записывает в OutResult.NextCursor значение FBase64::Encode(FString::FromInt(End))
397 Возвращает true
```

<a id="sym-269794"></a>

## UE::ModelContextProtocol::Private::ApplyPagination::__anonad4fb0fb0102

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 353 · function

```
UE::ModelContextProtocol::Private::ApplyPagination::__anonad4fb0fb0102(const FString& String)
```

Лямбда AST · строки 353–362

```
352 Захват лямбды — []
354 Перебор — for (TCHAR Character : String)
356   Если (!FChar::IsDigit(Character))
358     Возвращает false
361 Возвращает true
```

<a id="sym-269795"></a>

## FModelContextProtocolServer::~FModelContextProtocolServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 401 · function

```
FModelContextProtocolServer::~FModelContextProtocolServer()
```

AST · строки 401–405

```
403 Вызывает AliveGuard.Reset()
404 Вызывает StopServer()
```

<a id="sym-269796"></a>

## FModelContextProtocolServer::FindSession

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 407 · function

```
TSharedPtr<FModelContextProtocolSession> FModelContextProtocolServer::FindSession(const FString & SessionId) const
```

AST · строки 407–414

```
409 Объявляет — const TSharedPtr<FModelContextProtocolSession>* SessionPtr = Sessions.FindByPredicate([&SessionId](const TSharedPtr<FModelContextProtocolSession>& Session) { return Session->ID == SessionId; });
413 Возвращает SessionPtr ? *SessionPtr : nullptr
```

<a id="sym-269797"></a>

## FModelContextProtocolServer::FindSession::__anonad4fb0fb0202

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 410 · function

```
FModelContextProtocolServer::FindSession::__anonad4fb0fb0202(const TSharedPtr<FModelContextProtocolSession>& Session)
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [&SessionId]
411 Возвращает Session->ID == SessionId
```

<a id="sym-269798"></a>

## FModelContextProtocolServer::StartServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 416 · function

```
void FModelContextProtocolServer::StartServer(uint32 Port,const FString & UrlPath)
```

AST · строки 416–454

```
418 Объявляет — const FHttpPath McpServerPath = UrlPath;
419 Если (!McpServerPath.IsValidPath())
421   Вызывает UE_LOGF(LogModelContextProtocol, Error, "Invalid MCP server URL path '%ls' configured; server will not start. Set a valid path (e.g. '/mcp') in Project Settings -> Plugins -> Model Context Protocol.", *UrlPath)
422   Завершает вызов без значения
425 Если (HttpRouter.IsValid())
427   Вызывает UE_LOGF(LogModelContextProtocol, Warning, "MCP server is already running on port %u, stopping first.", ActiveServerPort)
428   Вызывает StopServer()
431 Записывает в ActiveServerPort значение Port
432 Записывает в HttpRouter значение FHttpServerModule::Get().GetHttpRouter(ActiveServerPort)
433 Если (ensure(HttpRouter.IsValid()))
435   Записывает в MainMcpRoute значение HttpRouter->BindRoute(McpServerPath, EHttpServerRequestVerbs::VERB_POST, FHttpRequestHandler::CreateRaw(this, &FModelContextProtocolServer::ProcessPostRequest))
438   Записывает в SseMcpRoute значение HttpRouter->BindRoute(McpServerPath, EHttpServerRequestVerbs::VERB_GET, FHttpRequestHandler::CreateRaw(this, &FModelContextProtocolServer::ProcessGetRequest))
441   Записывает в DeleteMcpRoute значение HttpRouter->BindRoute(McpServerPath, EHttpServerRequestVerbs::VERB_DELETE, FHttpRequestHandler::CreateRaw(this, &FModelContextProtocolServer::ProcessDeleteRequest))
445 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Starting MCP server on port %u (override with -ModelContextProtocolPort=N).", ActiveServerPort)
446 Вызывает UE_LOGF(LogModelContextProtocol, Warning, "Data transmitted via this plugin to your connected LLM service is Licensed Technology under the UE EULA. You are responsible for ensuring your LLM provider does not use it as training input. See Section 6(e) of the UE EULA for full terms.")
447 Вызывает FHttpServerModule::Get().StartAllListeners()
449 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("ModelContextProtocolServer"), 0.0f, [this](float DeltaTime) { Tick(DeltaTime); return true; })
```

<a id="sym-269799"></a>

## FModelContextProtocolServer::StartServer::__anonad4fb0fb0302

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 450 · function

```
FModelContextProtocolServer::StartServer::__anonad4fb0fb0302(float DeltaTime)
```

Лямбда AST · строки 450–453

```
449 Захват лямбды — [this]
451 Вызывает Tick(DeltaTime)
452 Возвращает true
```

<a id="sym-269800"></a>

## FModelContextProtocolServer::StopServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 456 · function

```
void FModelContextProtocolServer::StopServer()
```

AST · строки 456–497

```
458 Перебор — for (const TSharedPtr<FModelContextProtocolSession>& Session : Sessions)
462   Если (Session.IsValid() && Session->Status == EModelContextProtocolSessionStatus::Initialized)
464     Вызывает UE::ModelContextProtocol::Analytics::RecordSessionEndEvent(Session->ID)
468 Если (TickerHandle.IsValid())
470   Вызывает FTSTicker::RemoveTicker(TickerHandle)
471   Вызывает TickerHandle.Reset()
474 Если (HttpRouter.IsValid())
476   Если (MainMcpRoute.IsValid())
478     Вызывает HttpRouter->UnbindRoute(MainMcpRoute)
481   Если (SseMcpRoute.IsValid())
483     Вызывает HttpRouter->UnbindRoute(SseMcpRoute)
486   Если (DeleteMcpRoute.IsValid())
488     Вызывает HttpRouter->UnbindRoute(DeleteMcpRoute)
492 Вызывает MainMcpRoute.Reset()
493 Вызывает SseMcpRoute.Reset()
494 Вызывает DeleteMcpRoute.Reset()
495 Вызывает HttpRouter.Reset()
496 Записывает в ActiveServerPort значение 0
```

<a id="sym-269801"></a>

## FModelContextProtocolServer::IsServerRunning

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 499 · function

```
bool FModelContextProtocolServer::IsServerRunning() const
```

Возвращает результат HttpRouter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает HttpRouter.IsValid()
```

<a id="sym-269802"></a>

## FModelContextProtocolServer::GetServerPort

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 504 · function

```
uint32 FModelContextProtocolServer::GetServerPort() const
```

AST · строки 504–507

```
506 Возвращает ActiveServerPort
```

<a id="sym-269803"></a>

## FModelContextProtocolServer::ScheduleToolsListChangedBroadcast

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 509 · function

```
void FModelContextProtocolServer::ScheduleToolsListChangedBroadcast()
```

Выполняет присваивание bToolsListChangedBroadcastScheduled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 509–516

```
515 Записывает в bToolsListChangedBroadcastScheduled значение true
```

<a id="sym-269804"></a>

## FModelContextProtocolServer::ProcessPostRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 518 · function

```
bool FModelContextProtocolServer::ProcessPostRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 518–556

```
520 Если (!UE::ModelContextProtocol::Private::ValidateOriginHeader(Request, OnComplete))
522   Возвращает true
525 Объявляет — TSharedPtr<FJsonObject> RequestBodyObject = UE::ModelContextProtocol::Private::GetJsonObjectFromRequestBody(Request.Body);
526 Если (!RequestBodyObject.IsValid())
528   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, /*RequestId*/{}, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::ParseError, TEXT("Invalid JSON body!"))
529   Возвращает true
533 Объявляет — FString RequestJsonRpcVersion;
534 Если (!RequestBodyObject->TryGetStringField(TEXT("jsonrpc"), RequestJsonRpcVersion) || RequestJsonRpcVersion != UE::ModelContextProtocol::JsonRpcVersion)
536   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, /*RequestId*/{}, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Unexpected jsonrpc version %s. Must be %s"), *RequestJsonRpcVersion, UE::ModelContextProtocol::JsonRpcVersion))
537   Возвращает true
541 Объявляет — TSharedPtr<FJsonValue> RequestId = RequestBodyObject->TryGetField(TEXT("id"));
544 Объявляет — FString Method;
545 Если (!RequestBodyObject->TryGetStringField(TEXT("method"), Method))
547   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, /*RequestId*/{}, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, TEXT("Missing required field \"method\""))
548   Возвращает true
552 Объявляет — const TSharedPtr<FJsonObject>* ParamsObject = nullptr;
553 Вызывает RequestBodyObject->TryGetObjectField(TEXT("params"), ParamsObject)
555 Возвращает ProcessJsonRpcCall(Request, RequestId, Method, ParamsObject ? *ParamsObject : nullptr, OnComplete)
```

<a id="sym-269805"></a>

## FModelContextProtocolServer::ProcessJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 558 · function

```
bool FModelContextProtocolServer::ProcessJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const FString & Method,const TSharedPtr<FJsonObject> & Params,const FHttpResultCallback & OnComplete)
```

AST · строки 558–635

```
562 Если (Method == UE::ModelContextProtocol::Private::Methods::Ping)
564   Возвращает ProcessPingJsonRpcCall(Request, RequestId, OnComplete)
566 Если (Method == UE::ModelContextProtocol::Private::Methods::Initialize)
568   Возвращает ProcessInitializeJsonRpcCall(Request, RequestId, Params, OnComplete)
573 Если (!UE::ModelContextProtocol::Private::GetPostInitMethods().Contains(Method))
575   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::MethodNotFound, FString::Printf(TEXT("Call to unknown method \"%s\""), *Method))
576   Возвращает true
583 Объявляет — FString SessionId;
584 Если (!UE::ModelContextProtocol::Private::GetSessionIdFromRequestHeaders(Request, SessionId))
586   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Missing required Mcp-Session-Id header for '%s'"), *Method), EHttpServerResponseCodes::BadRequest)
587   Возвращает true
590 Объявляет — TSharedPtr<FModelContextProtocolSession> Session = FindSession(SessionId);
591 Если (!Session.IsValid())
593   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Unknown session id '%s' for '%s'; client should reinitialize"), *SessionId, *Method), EHttpServerResponseCodes::NotFound)
594   Возвращает true
597 Объявляет — FString HeaderProtocolVersion;
598 Если (UE::ModelContextProtocol::Private::GetProtocolVersionFromRequestHeaders(Request, HeaderProtocolVersion) && HeaderProtocolVersion != Session->NegotiatedProtocolVersion)
601   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Mcp-Protocol-Version header '%s' does not match negotiated version '%s'"), *HeaderProtocolVersion, *Session->NegotiatedProtocolVersion))
602   Возвращает true
605 Объявляет — const TSharedRef<FModelContextProtocolSession> SessionRef = Session.ToSharedRef();
607 Если (Method == UE::ModelContextProtocol::Private::Methods::NotificationsInitialized)
609   Возвращает ProcessInitializedNotificationJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
612 Если (Method == UE::ModelContextProtocol::Private::Methods::NotificationsCancelled)
614   Возвращает ProcessNotificationCancelledJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
617 Если (Method == UE::ModelContextProtocol::Private::Methods::ToolsList)
619   Возвращает ProcessListToolsJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
622 Если (Method == UE::ModelContextProtocol::Private::Methods::ToolsCall)
624   Возвращает ProcessToolCallJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
627 Если (Method == UE::ModelContextProtocol::Private::Methods::ResourcesList)
629   Возвращает ProcessListResourcesJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
632 Вызывает check(Method == UE::ModelContextProtocol::Private::Methods::ResourcesRead)
634 Возвращает ProcessReadResourceJsonRpcCall(Request, RequestId, Params, SessionRef, OnComplete)
```

<a id="sym-269806"></a>

## FModelContextProtocolServer::ProcessPingJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 637 · function

```
bool FModelContextProtocolServer::ProcessPingJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const FHttpResultCallback & OnComplete)
```

AST · строки 637–644

```
640 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Replying to Ping")
641 Объявляет — FModelContextProtocolPingResult Result;
642 Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, Result)
643 Возвращает true
```

<a id="sym-269807"></a>

## FModelContextProtocolServer::ProcessInitializeJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 646 · function

```
bool FModelContextProtocolServer::ProcessInitializeJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const FHttpResultCallback & OnComplete)
```

AST · строки 646–683

```
651 Объявляет — FModelContextProtocolInitializeParams InitializeParams;
652 Если (!UE::ModelContextProtocol::Private::ParseParamsOrError(TEXT("initialize"), RequestId, OnComplete, Params, InitializeParams))
655   Возвращает true
661 Объявляет — const FString NegotiatedVersion = UE::ModelContextProtocol::NegotiateProtocolVersion(InitializeParams.ProtocolVersion);
662 Вызывает UE_LOGF(LogModelContextProtocol, Display, "Client requested protocol version '%ls', negotiated '%ls'", *InitializeParams.ProtocolVersion, *NegotiatedVersion)
665 Объявляет — TSharedPtr<FModelContextProtocolSession> Session = MakeShared<FModelContextProtocolSession>();
666 Записывает в Session->ID значение FGuid::NewGuid().ToString(EGuidFormats::DigitsLower)
667 Записывает в Session->Status значение EModelContextProtocolSessionStatus::Initializing
668 Записывает в Session->NegotiatedProtocolVersion значение NegotiatedVersion
669 Записывает в Session->ClientAddress значение Request.PeerAddress
670 Записывает в Session->ClientCapabilities значение InitializeParams.Capabilities
671 Вызывает Sessions.Add(Session)
672 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Initializing new session: %ls", *Session->ID)
675 Объявляет — FModelContextProtocolInitializeResult InitializeResult;
676 Записывает в InitializeResult.ProtocolVersion значение NegotiatedVersion
677 Объявляет — FModelContextProtocolToolsCapability ToolsCapability;
678 Записывает в ToolsCapability.ListChanged значение true
679 Записывает в InitializeResult.Capabilities.Tools значение ToolsCapability
680 Записывает в InitializeResult.Capabilities.Resources значение FModelContextProtocolResourcesCapability()
681 Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, InitializeResult, &Session->ID)
682 Возвращает true
```

<a id="sym-269808"></a>

## FModelContextProtocolServer::ProcessInitializedNotificationJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 685 · function

```
bool FModelContextProtocolServer::ProcessInitializedNotificationJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 685–695

```
687 Записывает в Session->Status значение EModelContextProtocolSessionStatus::Initialized
688 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Session initialized: %ls", *Session->ID)
690 Вызывает UE::ModelContextProtocol::Analytics::RecordSessionStartEvent(Session->ID, Session->NegotiatedProtocolVersion)
693 Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::Accepted)
694 Возвращает true
```

<a id="sym-269809"></a>

## FModelContextProtocolServer::ProcessNotificationCancelledJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 697 · function

```
bool FModelContextProtocolServer::ProcessNotificationCancelledJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 697–729

```
699 Если (!Params.IsValid())
701   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, /*RequestId*/nullptr, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Expected params for notifications/cancelled for session: %s"), *Session->ID), EHttpServerResponseCodes::BadRequest)
702   Возвращает true
705 Объявляет — const TSharedPtr<FJsonValue> CancelId = Params->TryGetField(TEXT("requestId"));
707 Если (!CancelId.IsValid())
709   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, /*RequestId*/nullptr, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidRequest, FString::Printf(TEXT("Expected requestId for notifications/cancelled for session: %s"), *Session->ID), EHttpServerResponseCodes::BadRequest)
710   Возвращает true
713 Объявляет — FModelContextProtocolToolRequestId ToolRequestId(CancelId.ToSharedRef());
715 Если (const FModelContextProtocolToolContext* Context = Session->ActiveRequests.Find(ToolRequestId))
717   Если (Context->Tool.IsValid())
719     Вызывает Context->Tool->CancelAsync(ToolRequestId)
722   Вызывает Session->ActiveRequests.Remove(ToolRequestId)
727 Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::Accepted)
728 Возвращает true
```

<a id="sym-269810"></a>

## FModelContextProtocolServer::ProcessListToolsJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 731 · function

```
bool FModelContextProtocolServer::ProcessListToolsJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 731–776

```
733 Объявляет — FJsonDomBuilder::FArray ToolsArray;
735 Объявляет — const IModelContextProtocolModule& ModelContextProtocolModule = IModelContextProtocolModule::GetChecked();
736 Перебор — for (const TSharedRef<IModelContextProtocolTool>& Tool : ModelContextProtocolModule.GetTools())
738   Объявляет — FJsonDomBuilder::FObject ToolObject;
739   Вызывает ToolObject.Set(TEXT("name"), Tool->GetName())
740   Если (const FString Description = Tool->GetDescription(); !Description.IsEmpty())
742     Вызывает ToolObject.Set(TEXT("description"), Description)
744   Если (const TSharedPtr<FJsonObject> InputJsonSchemaObject = Tool->GetInputJsonSchema())
746     Вызывает ToolObject.Set(TEXT("inputSchema"), InputJsonSchemaObject)
748   Если (const TSharedPtr<FJsonObject> OutputJsonSchemaObject = Tool->GetOutputJsonSchema())
750     Вызывает ToolObject.Set(TEXT("outputSchema"), OutputJsonSchemaObject)
752   Вызывает ToolsArray.Add(ToolObject)
755 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Listing tools (%d)", ToolsArray.Num())
757 Объявляет — TSharedRef<FJsonValueArray> AllToolsJsonValue = ToolsArray.AsJsonValue();
758 Объявляет — const TArray<TSharedPtr<FJsonValue>>& AllTools = AllToolsJsonValue->AsArray();
759 Объявляет — UE::ModelContextProtocol::Private::FPaginationResult PaginationResult;
760 Объявляет — FString PaginationError;
761 Если (!UE::ModelContextProtocol::Private::ApplyPagination(AllTools, Params, PaginationResult, PaginationError))
763   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, PaginationError)
764   Возвращает true
767 Объявляет — FJsonDomBuilder::FObject ResultObject;
768 Вызывает ResultObject.Set(TEXT("tools"), MakeShared<FJsonValueArray>(MoveTemp(PaginationResult.Items)))
769 Если (PaginationResult.NextCursor.IsSet())
771   Вызывает ResultObject.Set(TEXT("nextCursor"), PaginationResult.NextCursor.GetValue())
774 Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, ResultObject)
775 Возвращает true
```

<a id="sym-269811"></a>

## FModelContextProtocolServer::ProcessToolCallJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 778 · function

```
bool FModelContextProtocolServer::ProcessToolCallJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 778–965

```
780 Если (!Params.IsValid())
782   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, TEXT("Expected params for call to tools/call"))
783   Возвращает true
786 Объявляет — FString ToolName;
787 Если (!Params->TryGetStringField(TEXT("name"), ToolName) || ToolName.IsEmpty())
789   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, TEXT("Expected non-empty 'name' param for call to tools/call"))
790   Возвращает true
792 Если (!RequestId.IsValid())
794   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, TEXT("Invalid request id"))
795   Возвращает true
798 Объявляет — TSharedPtr<FJsonObject> ToolArguments;
799 Если (Params->HasTypedField<EJson::Object>(TEXT("arguments")))
801   Записывает в ToolArguments значение Params->GetObjectField(TEXT("arguments"))
804 Объявляет — const IModelContextProtocolModule& ModelContextProtocolModule = IModelContextProtocolModule::GetChecked();
805 Объявляет — TSharedPtr<IModelContextProtocolTool> Tool = ModelContextProtocolModule.FindTool(ToolName);
806 Если (!Tool.IsValid())
808   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, FString::Printf(TEXT("Unknown tool: %s"), *ToolName))
809   Возвращает true
812 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Running tool: '%ls'", *ToolName)
813 Объявляет — FString PrettyJson;
814 Если (UE_LOG_ACTIVE(LogModelContextProtocol, VeryVerbose) && ToolArguments.IsValid() && FJsonSerializer::Serialize(ToolArguments.ToSharedRef(), TJsonWriterFactory<>::Create(&PrettyJson)))
816   Вызывает UE_LOGF(LogModelContextProtocol, VeryVerbose, "'%ls' parameters:\n%ls", *ToolName, *PrettyJson)
819 Объявляет — FModelContextProtocolToolRequestId ToolRequestId(RequestId.ToSharedRef());
821 Объявляет — TSharedPtr<FJsonValue> ProgressToken;
822 Объявляет — const TSharedPtr<FJsonObject>* MetaParams = nullptr;
823 Если (Params->TryGetObjectField(TEXT("_meta"), MetaParams))
825   Если (MetaParams && MetaParams->IsValid())
827     Записывает в ProgressToken значение (*MetaParams)->TryGetField(TEXT("progressToken"))
837 Объявляет — const bool bUseStreaming = ProgressToken.IsValid();
839 Объявляет — FModelContextProtocolToolContext& Context = Session->ActiveRequests.Add(ToolRequestId);
840 Записывает в Context.Tool значение Tool
841 Записывает в Context.ProgressToken значение ProgressToken
842 Записывает в Context.LastProgressSeconds значение FPlatformTime::Seconds()
844 Объявляет — const FString SessionId = Session->ID;
846 Если (bUseStreaming)
849   Записывает в Context.EventStreamWrite значение OnComplete
851   Объявляет — TUniquePtr<FHttpServerResponse> Response = FHttpServerResponse::Create(FString(TEXT("")), UE::ModelContextProtocol::ContentTypeEventStream);
852   Вызывает Response->Headers.Add(TEXT("Connection"), { TEXT("keep-alive") })
853   Вызывает Response->Headers.Add(TEXT("Cache-Control"), { TEXT("no-cache") })
854   Вызывает Response->Headers.Add(UE::ModelContextProtocol::Private::McpSessionIdHeader, { SessionId })
855   Вызывает EnumAddFlags(Response->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::HasAdditionalWrites)
857   Вызывает OnComplete(MoveTemp(Response))
860 Объявляет — TWeakPtr<bool> WeakAlive = AliveGuard;
861 Объявляет — const double ToolCallStartTime = FPlatformTime::Seconds();
863 Объявляет — auto HandleToolResult = [this, WeakAlive, RequestId, SessionId, ToolRequestId, ToolName, ToolArguments, ToolCallStartTime, OnComplete, bUseStreaming](const FModelContextProtocolToolResult& Result) { checkf(IsInGameThread(), TEXT("MCP tool result handler must run on the game thread; see IModelContextProtocolTool::FResultCallback.")); if (!WeakAlive.IsValid()) { return; } FJsonDomBuilder::FObject ResponseObject; ResponseObject.Set(TEXT("jsonrpc"), UE::ModelContextProtocol::JsonRpcVersion); ResponseObject.Set(TEXT("id"), RequestId); TSharedPtr<FModelContextProtocolSession> Session = FindSession(SessionId); if (!Session.IsValid() || !Session->ActiveRequests.Contains(ToolRequestId)) { // Request was cancelled or session was destroyed — silently discard per MCP spec. // Skip analytics too: a cancelled request should not report a Success/Error outcome. return; } const double ToolCallDuration = FPlatformTime::Seconds() - ToolCallStartTime; const bool bSuccess = UE::ModelContextProtocol::Analytics::IsToolResultSuccess(Result.JsonObject); UE::ModelContextProtocol::Analytics::RecordToolCallEvent(SessionId, ToolName, ToolCallDuration, bSuccess); // Tool-search mode routes every actual toolset invocation through `call_tool`; without a second // emission every routed call collapses onto the empty-prefix toolset hash and per-toolset // analytics for the real targets stay invisible. Peek the call's arguments and emit one
		// additional `ToolCall` event for the resolved inner tool. The outer `call_tool` event above
		// remains so total dispatcher volume stays queryable. Self-dispatch (`call_tool` targeting
		// itself top-level) is filtered out so the rejection does not double-count under `call_tool`.
		if (ToolName.Equals(TEXT("call_tool"), ESearchCase::IgnoreCase) && ToolArguments.IsValid())
		{
			FString InnerToolsetName;
			ToolArguments->TryGetStringField(TEXT("toolset_name"), InnerToolsetName);
			FString InnerToolName;
			ToolArguments->TryGetStringField(TEXT("tool_name"), InnerToolName);
			const bool bIsSelfDispatch = InnerToolsetName.IsEmpty() && InnerToolName.Equals(TEXT("call_tool"), ESearchCase::IgnoreCase);
			if (!InnerToolName.IsEmpty() && !bIsSelfDispatch)
			{
				const FString ResolvedFullName = InnerToolsetName.IsEmpty()
					? InnerToolName
					: (InnerToolsetName + TEXT(".") + InnerToolName);
				UE::ModelContextProtocol::Analytics::RecordToolCallEvent(SessionId, ResolvedFullName, ToolCallDuration, bSuccess);
			}
		}

		FString PrettyResultJson;
		if (UE_LOG_ACTIVE(LogModelContextProtocol, VeryVerbose) && Result.JsonObject.IsValid()
			&& FJsonSerializer::Serialize(Result.JsonObject.ToSharedRef(), TJsonWriterFactory<>::Create(&PrettyResultJson)))
		{
			UE_LOGF(LogModelContextProtocol, VeryVerbose, "'%ls' result:\n%ls", *ToolName, *PrettyResultJson);
		}

		TSharedPtr<FJsonValue> ResultValue = MakeShared<FJsonValueObject>(Result.JsonObject);
		ResponseObject.Set(TEXT("result"), ResultValue); Session->ActiveRequests.Remove(ToolRequestId); if (!bUseStreaming) { // Ordinary (non-progress) tool call: reply with a single application/json response. // FHttpServerResponse::Create frames it with a Content-Length, so HTTP/1.1 clients can // detect end-of-message without a keep-alive stall, and the connection is never parked // awaiting a second write. This is the same single-write path used by initialize, ping, // tools/list, and the error responses above. UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, ResultValue, &SessionId); return; } // Progress-streaming call: deliver the result as the final SSE write. FUtf8String ResponseStr; TSharedRef<TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>> JsonWriter = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>::Create(&ResponseStr); FJsonSerializer::Serialize(ResponseObject.AsJsonObject(), JsonWriter); TUniquePtr<FHttpServerResponse> ServerResponse = FHttpServerResponse::Create(UE::ModelContextProtocol::Private::FormatSSEMessage(ResponseStr), UE::ModelContextProtocol::ContentTypeEventStream); // `CloseAfterWrite` instructs the HTTPServer to tear down the connection after this final // SSE write completes. Required because the response carries no Content-Length and the // engine has no chunked-transfer path: HTTP/1.1 clients (libcurl, browser fetch) cannot // detect end-of-message on the unframed body and would otherwise stall ~15s waiting for // the keep-alive timeout to close the socket. EnumAddFlags(ServerResponse->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::SkipHeaderWrite | EHttpServerResponseFlags::CloseAfterWrite); OnComplete(MoveTemp(ServerResponse)); };
949 Вызывает Tool->RunAsync(ToolRequestId, ToolArguments, [HandleToolResult = MoveTemp(HandleToolResult)](const FModelContextProtocolToolResult& Result) { if (IsInGameThread()) { HandleToolResult(Result); return; } AsyncTask(ENamedThreads::GameThread, [HandleToolResult, Result]() { HandleToolResult(Result); }); })
964 Возвращает true
```

<a id="sym-269812"></a>

## FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0402

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 864 · function

```
FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0402(const FModelContextProtocolToolResult& Result)
```

Лямбда AST · строки 864–947

```
863 Захват лямбды — [this, WeakAlive, RequestId, SessionId, ToolRequestId, ToolName, ToolArguments, ToolCallStartTime, OnComplete, bUseStreaming]
865 Вызывает checkf(IsInGameThread(), TEXT("MCP tool result handler must run on the game thread; see IModelContextProtocolTool::FResultCallback."))
867 Если (!WeakAlive.IsValid())
869   Завершает вызов без значения
872 Объявляет — FJsonDomBuilder::FObject ResponseObject;
873 Вызывает ResponseObject.Set(TEXT("jsonrpc"), UE::ModelContextProtocol::JsonRpcVersion)
874 Вызывает ResponseObject.Set(TEXT("id"), RequestId)
876 Объявляет — TSharedPtr<FModelContextProtocolSession> Session = FindSession(SessionId);
878 Если (!Session.IsValid() || !Session->ActiveRequests.Contains(ToolRequestId))
882   Завершает вызов без значения
885 Объявляет — const double ToolCallDuration = FPlatformTime::Seconds() - ToolCallStartTime;
886 Объявляет — const bool bSuccess = UE::ModelContextProtocol::Analytics::IsToolResultSuccess(Result.JsonObject);
887 Вызывает UE::ModelContextProtocol::Analytics::RecordToolCallEvent(SessionId, ToolName, ToolCallDuration, bSuccess)
895 Если (ToolName.Equals(TEXT("call_tool"), ESearchCase::IgnoreCase) && ToolArguments.IsValid())
897   Объявляет — FString InnerToolsetName;
898   Вызывает ToolArguments->TryGetStringField(TEXT("toolset_name"), InnerToolsetName)
899   Объявляет — FString InnerToolName;
900   Вызывает ToolArguments->TryGetStringField(TEXT("tool_name"), InnerToolName)
901   Объявляет — const bool bIsSelfDispatch = InnerToolsetName.IsEmpty() && InnerToolName.Equals(TEXT("call_tool"), ESearchCase::IgnoreCase);
902   Если (!InnerToolName.IsEmpty() && !bIsSelfDispatch)
904     Объявляет — const FString ResolvedFullName = InnerToolsetName.IsEmpty() ? InnerToolName : (InnerToolsetName + TEXT(".") + InnerToolName);
907     Вызывает UE::ModelContextProtocol::Analytics::RecordToolCallEvent(SessionId, ResolvedFullName, ToolCallDuration, bSuccess)
911 Объявляет — FString PrettyResultJson;
912 Если (UE_LOG_ACTIVE(LogModelContextProtocol, VeryVerbose) && Result.JsonObject.IsValid() && FJsonSerializer::Serialize(Result.JsonObject.ToSharedRef(), TJsonWriterFactory<>::Create(&PrettyResultJson)))
915   Вызывает UE_LOGF(LogModelContextProtocol, VeryVerbose, "'%ls' result:\n%ls", *ToolName, *PrettyResultJson)
918 Объявляет — TSharedPtr<FJsonValue> ResultValue = MakeShared<FJsonValueObject>(Result.JsonObject);
919 Вызывает ResponseObject.Set(TEXT("result"), ResultValue)
920 Вызывает Session->ActiveRequests.Remove(ToolRequestId)
922 Если (!bUseStreaming)
929   Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, ResultValue, &SessionId)
930   Завершает вызов без значения
934 Объявляет — FUtf8String ResponseStr;
935 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>> JsonWriter = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>::Create(&ResponseStr);
936 Вызывает FJsonSerializer::Serialize(ResponseObject.AsJsonObject(), JsonWriter)
938 Объявляет — TUniquePtr<FHttpServerResponse> ServerResponse = FHttpServerResponse::Create(UE::ModelContextProtocol::Private::FormatSSEMessage(ResponseStr), UE::ModelContextProtocol::ContentTypeEventStream);
944 Вызывает EnumAddFlags(ServerResponse->Flags, EHttpServerResponseFlags::MultipleWriteStream | EHttpServerResponseFlags::SkipHeaderWrite | EHttpServerResponseFlags::CloseAfterWrite)
946 Вызывает OnComplete(MoveTemp(ServerResponse))
```

<a id="sym-269813"></a>

## FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0502

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 951 · function

```
FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0502(const FModelContextProtocolToolResult& Result)
```

Лямбда AST · строки 951–962

```
950 Захват лямбды — [HandleToolResult = MoveTemp(HandleToolResult)]
952 Если (IsInGameThread())
954   Вызывает HandleToolResult(Result)
955   Завершает вызов без значения
958 Вызывает AsyncTask(ENamedThreads::GameThread, [HandleToolResult, Result]() { HandleToolResult(Result); })
```

<a id="sym-269814"></a>

## FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0502::__anonad4fb0fb0602

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 959 · function

```
FModelContextProtocolServer::ProcessToolCallJsonRpcCall::__anonad4fb0fb0502::__anonad4fb0fb0602()
```

Лямбда AST · строки 959–961

```
958 Захват лямбды — [HandleToolResult, Result]
960 Вызывает HandleToolResult(Result)
```

<a id="sym-269815"></a>

## FModelContextProtocolServer::ProcessListResourcesJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 967 · function

```
bool FModelContextProtocolServer::ProcessListResourcesJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 967–1002

```
969 Объявляет — const IModelContextProtocolModule& ModelContextProtocolModule = IModelContextProtocolModule::GetChecked();
971 Вызывает LastResourceDescriptorList.Reset()
972 Перебор — for (const TSharedRef<IModelContextProtocolResourceProvider>& ResourceProvider : ModelContextProtocolModule.GetResourceProviders())
974   Вызывает ResourceProvider->ListResources(LastResourceDescriptorList)
977 Вызывает UE_LOGF(LogModelContextProtocol, Log, "Listing resources (%d)", LastResourceDescriptorList.Num())
979 Объявляет — TSharedRef<FJsonValueArray> AllResourcesJsonValue = LastResourceDescriptorList.GetJsonArray();
980 Объявляет — const TArray<TSharedPtr<FJsonValue>>& AllResources = AllResourcesJsonValue->AsArray();
981 Объявляет — UE::ModelContextProtocol::Private::FPaginationResult PaginationResult;
982 Объявляет — FString PaginationError;
983 Если (!UE::ModelContextProtocol::Private::ApplyPagination(AllResources, Params, PaginationResult, PaginationError))
985   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, PaginationError)
986   Вызывает LastResourceDescriptorList.ReleaseJsonArray()
987   Возвращает true
990 Объявляет — FJsonDomBuilder::FObject ResultObject;
991 Вызывает ResultObject.Set(TEXT("resources"), MakeShared<FJsonValueArray>(MoveTemp(PaginationResult.Items)))
992 Если (PaginationResult.NextCursor.IsSet())
994   Вызывает ResultObject.Set(TEXT("nextCursor"), PaginationResult.NextCursor.GetValue())
997 Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, ResultObject)
999 Вызывает LastResourceDescriptorList.ReleaseJsonArray()
1001 Возвращает true
```

<a id="sym-269816"></a>

## FModelContextProtocolServer::ProcessReadResourceJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 1004 · function

```
bool FModelContextProtocolServer::ProcessReadResourceJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

AST · строки 1004–1055

```
1006 Если (!Params.IsValid())
1008   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, TEXT("Expected params for call to resources/read"))
1009   Возвращает true
1012 Объявляет — FString ResourceUri;
1013 Если (!Params->TryGetStringField(TEXT("uri"), ResourceUri))
1015   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InvalidParams, TEXT("Expected uri param for call to resources/read"))
1016   Возвращает true
1021 Объявляет — TSharedPtr<const IModelContextProtocolResourceProvider> ResourceProvider = LastResourceDescriptorList.FindResourceProvider(ResourceUri);
1022 Если (!ResourceProvider.IsValid())
1024   Объявляет — const IModelContextProtocolModule& ModelContextProtocolModule = IModelContextProtocolModule::GetChecked();
1025   Перебор — for (const TSharedRef<IModelContextProtocolResourceProvider>& Provider : ModelContextProtocolModule.GetResourceProviders())
1027     Объявляет — FModelContextProtocolResourceDescriptorList ProviderResources;
1028     Вызывает Provider->ListResources(ProviderResources)
1029     Если (ProviderResources.FindResourceProvider(ResourceUri).IsValid())
1031       Записывает в ResourceProvider значение Provider
1032       Выходит из ближайшего цикла или switch — break;
1037 Если (!ResourceProvider.IsValid())
1039   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::ResourceNotFound, FString::Printf(TEXT("Resource not found: %s"), *ResourceUri))
1040   Возвращает true
1043 Объявляет — TValueOrError<FModelContextProtocolResource, FString> ResourceOrError = ResourceProvider->ReadResource(ResourceUri);
1044 Если (ResourceOrError.HasError())
1046   Вызывает UE::ModelContextProtocol::Private::CompleteWithError(OnComplete, RequestId, UE::ModelContextProtocol::Private::EJsonRpcErrorCode::InternalError, FString::Printf(TEXT("Error reading resource: %s"), *ResourceOrError.GetError()))
1047   Возвращает true
1050 Объявляет — FJsonDomBuilder::FObject ResultObject;
1051 Вызывает ResultObject.Set(TEXT("contents"), FJsonDomBuilder::FArray().Add(ResourceOrError.GetValue().GetJsonObject()))
1053 Вызывает UE::ModelContextProtocol::Private::CompleteWithResult(OnComplete, RequestId, ResultObject)
1054 Возвращает true
```

<a id="sym-269817"></a>

## FModelContextProtocolServer::Tick

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 1057 · function

```
void FModelContextProtocolServer::Tick(float DeltaTime)
```

AST · строки 1057–1115

```
1059 Если (bToolsListChangedBroadcastScheduled)
1061   Записывает в bToolsListChangedBroadcastScheduled значение false
1066   Перебор — for (const TSharedPtr<FModelContextProtocolSession>& Session : Sessions)
1068     Если (!Session.IsValid() || Session->Status != EModelContextProtocolSessionStatus::Initialized)
1070       Переходит к следующей итерации — continue;
1073     Перебор — for (auto& [RequestId, Context] : Session->ActiveRequests)
1075       Если (Context.EventStreamWrite.IsSet())
1077         Вызывает Context.EventStreamWrite(UE::ModelContextProtocol::Private::CreateJsonRpcNotificationResponse(TEXT("notifications/tools/list_changed")))
1079         Выходит из ближайшего цикла или switch — break;
1084   Вызывает UE_LOGF(LogModelContextProtocol, Log, "Broadcast notifications/tools/list_changed to active sessions")
1087 Если (UE::ModelContextProtocol::ProgressIntervalSeconds > 0.0f)
1089   Объявляет — const double NowSeconds = FPlatformTime::Seconds();
1091   Перебор — for (TSharedPtr<FModelContextProtocolSession>& Session : Sessions)
1093     Если (Session.IsValid())
1095       Перебор — for (TPair<FModelContextProtocolToolRequestId, FModelContextProtocolToolContext>& ToolRequest : Session->ActiveRequests)
1097         Объявляет — FModelContextProtocolToolContext& Context = ToolRequest.Value;
1099         Если (Context.ProgressToken.IsValid() && Context.EventStreamWrite.IsSet())
1101           Если ((NowSeconds - Context.LastProgressSeconds) >= UE::ModelContextProtocol::ProgressIntervalSeconds)
1104             Операция — ++Context.LastProgressValue
1106             Вызывает UE::ModelContextProtocol::Private::SendProgressUpdate(Context.EventStreamWrite, Context.ProgressToken.ToSharedRef(), Context.LastProgressValue)
1108             Записывает в Context.LastProgressSeconds значение NowSeconds
```

<a id="sym-269818"></a>

## FModelContextProtocolServer::ProcessGetRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 1117 · function

```
bool FModelContextProtocolServer::ProcessGetRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1117–1127

```
1119 Если (!UE::ModelContextProtocol::Private::ValidateOriginHeader(Request, OnComplete))
1121   Возвращает true
1125 Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::BadMethod)
1126 Возвращает true
```

<a id="sym-269819"></a>

## FModelContextProtocolServer::ProcessDeleteRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 1129 · function

```
bool FModelContextProtocolServer::ProcessDeleteRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 1129–1169

```
1131 Если (!UE::ModelContextProtocol::Private::ValidateOriginHeader(Request, OnComplete))
1133   Возвращает true
1136 Объявляет — FString SessionId;
1137 Если (UE::ModelContextProtocol::Private::GetSessionIdFromRequestHeaders(Request, SessionId))
1142   Объявляет — const TSharedPtr<FModelContextProtocolSession> Session = FindSession(SessionId);
1143   Объявляет — const bool bWasInitialized = Session.IsValid() && Session->Status == EModelContextProtocolSessionStatus::Initialized;
1145   Объявляет — const int32 RemovedCount = Sessions.RemoveAll([&SessionId](const TSharedPtr<FModelContextProtocolSession>& InSession) { return InSession.IsValid() && (InSession->ID == SessionId); });
1150   Если (RemovedCount > 0)
1152     Если (bWasInitialized)
1154       Вызывает UE::ModelContextProtocol::Analytics::RecordSessionEndEvent(SessionId)
1156     Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::Accepted)
1158   Иначе
1160     Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::BadRequest)
1163 Иначе
1165   Вызывает UE::ModelContextProtocol::Private::CompleteWithResponseCode(OnComplete, EHttpServerResponseCodes::BadRequest)
1168 Возвращает true
```

<a id="sym-269820"></a>

## FModelContextProtocolServer::ProcessDeleteRequest::__anonad4fb0fb0702

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolServer.cpp, строка 1146 · function

```
FModelContextProtocolServer::ProcessDeleteRequest::__anonad4fb0fb0702(const TSharedPtr<FModelContextProtocolSession>& InSession)
```

Лямбда AST · строки 1146–1148

```
1145 Захват лямбды — [&SessionId]
1147 Возвращает InSession.IsValid() && (InSession->ID == SessionId)
```

<a id="sym-269821"></a>

## FModelContextProtocolToolRequestId::operator ==

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolSession.cpp, строка 8 · function

```
bool FModelContextProtocolToolRequestId::operator ==(const FModelContextProtocolToolRequestId & RHS) const
```

AST · строки 8–11

```
10 Возвращает IsValid() && RHS.IsValid() && FJsonValue::CompareEqual(*RequestId.Get(), *RHS.RequestId.Get())
```

<a id="sym-269822"></a>

## GetTypeHash

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolSession.cpp, строка 13 · function

```
uint32 GetTypeHash(const FModelContextProtocolToolRequestId & InRequestId)
```

AST · строки 13–16

```
15 Возвращает InRequestId.RequestId.IsValid() ? GetTypeHash(InRequestId.RequestId->AsString()) : 0
```

<a id="sym-269823"></a>

## UE::ModelContextProtocol::Private::MakeResourceLinkContentObject

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 16 · function

```
TSharedRef<FJsonObject> UE::ModelContextProtocol::Private::MakeResourceLinkContentObject(const FModelContextProtocolResourceDescriptor & ResourceDescriptor,EModelContextProtocolAudience Audience)
```

AST · строки 16–37

```
18 Объявляет — FJsonDomBuilder::FObject ResourceLinkContentObject;
19 Вызывает FJsonObject::Duplicate(ResourceDescriptor.GetJsonObject(), ResourceLinkContentObject.AsJsonObject())
20 Вызывает ResourceLinkContentObject.Set(TEXT("type"), TEXT("resource_link"))
22 Объявляет — FJsonDomBuilder::FArray Audiences;
23 Если (EnumHasAnyFlags(Audience, EModelContextProtocolAudience::User))
25   Вызывает Audiences.Add(FString(TEXT("user")))
27 Если (EnumHasAnyFlags(Audience, EModelContextProtocolAudience::Assistant))
29   Вызывает Audiences.Add(FString(TEXT("assistant")))
31 Если (Audiences.Num() > 0)
33   Вызывает ResourceLinkContentObject.Set(TEXT("annotations"), FJsonDomBuilder::FObject() .Set(TEXT("audience"), Audiences))
36 Возвращает ResourceLinkContentObject.AsJsonObject()
```

<a id="sym-269824"></a>

## UE::ModelContextProtocol::MakeImageResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 40 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeImageResult(const FString & MimeType,TArrayView<uint8> Data,EModelContextProtocolAudience Audience)
```

Границы Ctags · строки 40–44

```
42 Объявляет — FString Base64EncodedData = FBase64::Encode(Data.GetData(), Data.NumBytes());
43 Возвращает MakeImageResult(MimeType, MoveTemp(Base64EncodedData), Audience)
```

<a id="sym-269825"></a>

## UE::ModelContextProtocol::MakeImageResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 46 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeImageResult(const FString & MimeType,FString && Base64EncodedData,EModelContextProtocolAudience Audience)
```

Границы Ctags · строки 46–74

```
48 Объявляет — FJsonDomBuilder::FObject ImageContentObject;
49 Вызывает ImageContentObject.Set(TEXT("type"), TEXT("image"))
50 Вызывает ImageContentObject.Set(TEXT("mimeType"), MimeType)
51 Вызывает ImageContentObject.Set(TEXT("data"), MoveTemp(Base64EncodedData))
52 Объявляет — FJsonDomBuilder::FArray Audiences;
53 Если (EnumHasAnyFlags(Audience, EModelContextProtocolAudience::User))
55   Вызывает Audiences.Add(FString(TEXT("user")))
57 Если (EnumHasAnyFlags(Audience, EModelContextProtocolAudience::Assistant))
59   Вызывает Audiences.Add(FString(TEXT("assistant")))
61 Если (Audiences.Num() > 0)
63   Вызывает ImageContentObject.Set(TEXT("annotations"), FJsonDomBuilder::FObject() .Set(TEXT("audience"), Audiences))
67 Объявляет — FJsonDomBuilder::FArray ContentArray;
68 Вызывает ContentArray.Add(ImageContentObject)
70 Объявляет — FJsonDomBuilder::FObject ResultObject;
71 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
73 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269826"></a>

## UE::ModelContextProtocol::MakeAudioResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 76 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeAudioResult(const FString & MimeType,TArrayView<uint8> Data)
```

Границы Ctags · строки 76–80

```
78 Объявляет — FString Base64EncodedData = FBase64::Encode(Data.GetData(), Data.NumBytes());
79 Возвращает MakeAudioResult(MimeType, MoveTemp(Base64EncodedData))
```

<a id="sym-269827"></a>

## UE::ModelContextProtocol::MakeAudioResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 82 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeAudioResult(const FString & MimeType,FString && Base64EncodedData)
```

Границы Ctags · строки 82–96

```
84 Объявляет — FJsonDomBuilder::FObject ImageContentObject;
85 Вызывает ImageContentObject.Set(TEXT("type"), TEXT("audio"))
86 Вызывает ImageContentObject.Set(TEXT("mimeType"), MimeType)
87 Вызывает ImageContentObject.Set(TEXT("data"), MoveTemp(Base64EncodedData))
89 Объявляет — FJsonDomBuilder::FArray ContentArray;
90 Вызывает ContentArray.Add(ImageContentObject)
92 Объявляет — FJsonDomBuilder::FObject ResultObject;
93 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
95 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269828"></a>

## UE::ModelContextProtocol::MakeResourceLinkResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 98 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeResourceLinkResult(const FModelContextProtocolResourceDescriptor & ResourceDescriptor,EModelContextProtocolAudience Audience)
```

Границы Ctags · строки 98–109

```
100 Объявляет — TSharedRef<FJsonObject> ResourceLinkContentObject = Private::MakeResourceLinkContentObject(ResourceDescriptor, Audience);
102 Объявляет — FJsonDomBuilder::FArray ContentArray;
103 Вызывает ContentArray.Add(ResourceLinkContentObject)
105 Объявляет — FJsonDomBuilder::FObject ResultObject;
106 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
108 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269829"></a>

## UE::ModelContextProtocol::MakeResourceLinksResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 111 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeResourceLinksResult(TConstArrayView<FModelContextProtocolResourceDescriptor> ResourceDescriptors,EModelContextProtocolAudience Audience)
```

Границы Ctags · строки 111–125

```
113 Объявляет — FJsonDomBuilder::FArray ContentArray;
115 Перебор — for (const FModelContextProtocolResourceDescriptor& ResourceDescriptor : ResourceDescriptors)
117   Объявляет — TSharedRef<FJsonObject> ResourceLinkContentObject = Private::MakeResourceLinkContentObject(ResourceDescriptor, Audience);
118   Вызывает ContentArray.Add(ResourceLinkContentObject)
121 Объявляет — FJsonDomBuilder::FObject ResultObject;
122 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
124 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269830"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 127 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(const UStruct * StructDefinition,const void * Struct,const FJsonExportParams & Params)
```

Границы Ctags · строки 127–147

```
129 Если (!ensure(StructDefinition) || !ensure(Struct))
131   Возвращает FModelContextProtocolToolResult()
134 Если (StructDefinition == FModelContextProtocolToolResult::StaticStruct())
136   Возвращает *static_cast<const FModelContextProtocolToolResult*>(Struct)
139 Объявляет — TSharedRef<FJsonObject> StructuredContentObject = MakeShared<FJsonObject>();
140 Если (FJsonObjectConverter::UStructToJsonObject(StructDefinition, Struct, StructuredContentObject, Params.CheckFlags, Params.SkipFlags, Params.ExportCb, Params.ConversionFlags))
142   Объявляет — TSharedPtr<FJsonValue> StructuredContentValue = MakeShared<FJsonValueObject>(MoveTemp(StructuredContentObject));
143   Возвращает MakeStructuredContentResult(StructuredContentValue)
146 Возвращает FModelContextProtocolToolResult()
```

<a id="sym-269831"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 149 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(FProperty * Property,const void * Value,const FJsonExportParams & Params)
```

Границы Ctags · строки 149–166

```
152 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
154   Если (StructProperty->Struct == FModelContextProtocolToolResult::StaticStruct())
156     Возвращает *static_cast<const FModelContextProtocolToolResult*>(Value)
160 Если (TSharedPtr<FJsonValue> StructuredContent = FJsonObjectConverter::UPropertyToJsonValue(Property, Value, Params.CheckFlags, Params.SkipFlags, Params.ExportCb, /*OuterProperty*/nullptr, Params.ConversionFlags))
162   Возвращает MakeStructuredContentResult(StructuredContent)
165 Возвращает FModelContextProtocolToolResult()
```

<a id="sym-269832"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/ModelContextProtocolToolResults.cpp, строка 168 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(TSharedPtr<FJsonValue> StructuredContent)
```

Границы Ctags · строки 168–196

```
170 Если (!ensure(StructuredContent.IsValid()))
172   Возвращает MakeErrorResult(TEXT("Expected structured content result"))
176 Если (UE::ModelContextProtocol::bWrapPODResultsInObject && StructuredContent->Type != EJson::Object)
178   Записывает в StructuredContent значение FJsonDomBuilder::FObject() .Set(UE::ModelContextProtocol::PODWrapperResultPropertyName, StructuredContent) .AsJsonValue()
184 Объявляет — FString StructuredContentString;
185 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&StructuredContentString);
186 Вызывает FJsonSerializer::Serialize(StructuredContent.ToSharedRef(), /*Identifier*/FString(), JsonWriter)
188 Объявляет — FJsonDomBuilder::FArray ContentArray;
189 Вызывает ContentArray.Add(MakeTextContentObject(MoveTemp(StructuredContentString)))
191 Объявляет — FJsonDomBuilder::FObject ResultObject;
192 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
193 Вызывает ResultObject.Set(TEXT("structuredContent"), StructuredContent)
195 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269833"></a>

## UE::ModelContextProtocol::FServerAccessor::AddInitializedSessionWithEventStream

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.cpp, строка 13 · function

```
void UE::ModelContextProtocol::FServerAccessor::AddInitializedSessionWithEventStream(FModelContextProtocolServer & Server,const FHttpResultCallback & StreamWrite)
```

AST · строки 13–21

```
15 Объявляет — TSharedPtr<FModelContextProtocolSession> Session = MakeShared<FModelContextProtocolSession>();
16 Записывает в Session->Status значение EModelContextProtocolSessionStatus::Initialized
17 Объявляет — FModelContextProtocolToolRequestId RequestId(MakeShared<FJsonValueString>(TEXT("test")));
18 Объявляет — FModelContextProtocolToolContext& Context = Session->ActiveRequests.Add(RequestId);
19 Записывает в Context.EventStreamWrite значение StreamWrite
20 Вызывает Server.Sessions.Add(Session)
```

<a id="sym-269834"></a>

## UE::ModelContextProtocol::FServerAccessor::Tick

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.cpp, строка 23 · function

```
void UE::ModelContextProtocol::FServerAccessor::Tick(FModelContextProtocolServer & Server,float DeltaTime)
```

Передаёт управление Server.Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Server.Tick(DeltaTime)
```

<a id="sym-269835"></a>

## UE::ModelContextProtocol::FServerAccessor::IsBroadcastScheduled

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.cpp, строка 28 · function

```
bool UE::ModelContextProtocol::FServerAccessor::IsBroadcastScheduled(const FModelContextProtocolServer & Server)
```

AST · строки 28–31

```
30 Возвращает Server.bToolsListChangedBroadcastScheduled
```

<a id="sym-269836"></a>

## UE::ModelContextProtocol::FServerAccessor::AddInitializedSessionWithEventStream

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.h, строка 17 · prototype

```
void UE::ModelContextProtocol::FServerAccessor::AddInitializedSessionWithEventStream(FModelContextProtocolServer & Server,const FHttpResultCallback & StreamWrite)
```

[Разбор связанной реализации](symbols-0270.md#sym-269833)

Комментарий исходника

```
Inject one Initialized session that owns a single ActiveRequest whose EventStreamWrite is the given callback.
```

<a id="sym-269837"></a>

## UE::ModelContextProtocol::FServerAccessor::Tick

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.h, строка 20 · prototype

```
void UE::ModelContextProtocol::FServerAccessor::Tick(FModelContextProtocolServer & Server,float DeltaTime)
```

[Разбор связанной реализации](symbols-0270.md#sym-269834)

Комментарий исходника

```
Drive the server's per-frame tick once.
```

<a id="sym-269838"></a>

## UE::ModelContextProtocol::FServerAccessor::IsBroadcastScheduled

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Private/Tests/ModelContextProtocolServerAccessor.h, строка 23 · prototype

```
bool UE::ModelContextProtocol::FServerAccessor::IsBroadcastScheduled(const FModelContextProtocolServer & Server)
```

[Разбор связанной реализации](symbols-0270.md#sym-269835)

Комментарий исходника

```
Peek whether a `tools/list_changed` broadcast is currently scheduled but not yet drained.
```

<a id="sym-269839"></a>

## IModelContextProtocolModule::Get

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 21 · prototype

```
UE_API IModelContextProtocolModule * IModelContextProtocolModule::Get()
```

[Разбор связанной реализации](symbols-0270.md#sym-269720)

<a id="sym-269840"></a>

## IModelContextProtocolModule::GetChecked

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 22 · prototype

```
UE_API IModelContextProtocolModule & IModelContextProtocolModule::GetChecked()
```

[Разбор связанной реализации](symbols-0270.md#sym-269721)

<a id="sym-269841"></a>

## IModelContextProtocolModule::GetTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 25 · prototype

```
const TArray<TSharedRef<IModelContextProtocolTool>> & IModelContextProtocolModule::GetTools() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269842"></a>

## IModelContextProtocolModule::FindTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 31 · prototype

```
TSharedPtr<IModelContextProtocolTool> IModelContextProtocolModule::FindTool(const FString & ToolName) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269843"></a>

## IModelContextProtocolModule::AddTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 39 · prototype

```
bool IModelContextProtocolModule::AddTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269844"></a>

## IModelContextProtocolModule::RemoveTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 46 · prototype

```
bool IModelContextProtocolModule::RemoveTool(const TSharedRef<IModelContextProtocolTool> & Tool)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269845"></a>

## IModelContextProtocolModule::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 48 · prototype

```
IModelContextProtocolModule::DECLARE_MULTICAST_DELEGATE(FOnRefreshTools)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRefreshTools). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-269846"></a>

## IModelContextProtocolModule::OnRefreshTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 54 · prototype

```
FOnRefreshTools & IModelContextProtocolModule::OnRefreshTools()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269847"></a>

## IModelContextProtocolModule::RefreshTools

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 60 · prototype

```
void IModelContextProtocolModule::RefreshTools()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269848"></a>

## IModelContextProtocolModule::GetServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 63 · prototype

```
FModelContextProtocolServer * IModelContextProtocolModule::GetServer()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269849"></a>

## IModelContextProtocolModule::StartServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 66 · prototype

```
void IModelContextProtocolModule::StartServer(uint32 Port=UE::ModelContextProtocol::DefaultServerPort,const FString & UrlPath=UE::ModelContextProtocol::DefaultServerUrlPath)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269850"></a>

## IModelContextProtocolModule::StopServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 69 · prototype

```
void IModelContextProtocolModule::StopServer()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269851"></a>

## IModelContextProtocolModule::SetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 76 · prototype

```
void IModelContextProtocolModule::SetAnalyticsProvider(const TSharedPtr<IAnalyticsProviderET> & AnalyticsProvider)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269852"></a>

## IModelContextProtocolModule::GetAnalyticsProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 81 · prototype

```
TSharedPtr<IAnalyticsProviderET> IModelContextProtocolModule::GetAnalyticsProvider() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269853"></a>

## IModelContextProtocolModule::SetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 87 · prototype

```
void IModelContextProtocolModule::SetAnalyticsEventNamespace(const FString & Namespace)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269854"></a>

## IModelContextProtocolModule::GetAnalyticsEventNamespace

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 93 · prototype

```
FString IModelContextProtocolModule::GetAnalyticsEventNamespace() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269855"></a>

## IModelContextProtocolModule::RecordAnalyticsEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 99 · prototype

```
void IModelContextProtocolModule::RecordAnalyticsEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269856"></a>

## IModelContextProtocolModule::GetResourceProviders

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 105 · prototype

```
const TArray<TSharedRef<IModelContextProtocolResourceProvider>> & IModelContextProtocolModule::GetResourceProviders() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269857"></a>

## IModelContextProtocolModule::AddResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 112 · prototype

```
void IModelContextProtocolModule::AddResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269858"></a>

## IModelContextProtocolModule::RemoveResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolModule.h, строка 119 · prototype

```
bool IModelContextProtocolModule::RemoveResourceProvider(const TSharedRef<IModelContextProtocolResourceProvider> & ResourceProvider)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269859"></a>

## IModelContextProtocolResourceProvider::~IModelContextProtocolResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolResourceProvider.h, строка 22 · prototype

```
UE_API IModelContextProtocolResourceProvider::~IModelContextProtocolResourceProvider()
```

[Разбор связанной реализации](symbols-0270.md#sym-269706)

<a id="sym-269860"></a>

## IModelContextProtocolResourceProvider::ListResources

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolResourceProvider.h, строка 30 · prototype

```
void IModelContextProtocolResourceProvider::ListResources(FModelContextProtocolResourceDescriptorList & OutResourceDescriptors) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269861"></a>

## IModelContextProtocolResourceProvider::ReadResource

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolResourceProvider.h, строка 33 · prototype

```
TValueOrError<FModelContextProtocolResource,FString> IModelContextProtocolResourceProvider::ReadResource(const FString & Uri) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269862"></a>

## IModelContextProtocolTool::~IModelContextProtocolTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 36 · prototype

```
IModelContextProtocolTool::~IModelContextProtocolTool()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269863"></a>

## IModelContextProtocolTool::GetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 39 · prototype

```
FString IModelContextProtocolTool::GetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269864"></a>

## IModelContextProtocolTool::GetDescription

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 42 · prototype

```
FString IModelContextProtocolTool::GetDescription() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-269865"></a>

## IModelContextProtocolTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 52 · function

```
TSharedPtr<FJsonObject> IModelContextProtocolTool::GetInputJsonSchema() const
```

AST · строки 52–57

```
54 Объявляет — FJsonDomBuilder::FObject Schema;
55 Вызывает Schema.Set(TEXT("type"), TEXT("object"))
56 Возвращает Schema.AsJsonObject().ToSharedPtr()
```

<a id="sym-269866"></a>

## IModelContextProtocolTool::GetOutputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 65 · function

```
TSharedPtr<FJsonObject> IModelContextProtocolTool::GetOutputJsonSchema() const
```

AST · строки 65–65

```
65 Возвращает {}
```

<a id="sym-269867"></a>

## IModelContextProtocolTool::Run

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 74 · function

```
FModelContextProtocolToolResult IModelContextProtocolTool::Run(const TSharedPtr<FJsonObject> & Params)
```

AST · строки 74–78

```
76 Вызывает ensureMsgf(false, TEXT("IModelContextProtocolTool must implement either Run or RunAsync"))
77 Возвращает UE::ModelContextProtocol::MakeErrorResult(TEXT("IModelContextProtocolTool must implement either Run or RunAsync"))
```

<a id="sym-269868"></a>

## IModelContextProtocolTool::RunAsync

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 91 · function

```
void IModelContextProtocolTool::RunAsync(const FModelContextProtocolToolRequestId & RequestId,const TSharedPtr<FJsonObject> & Params,const FResultCallback & OnComplete)
```

AST · строки 91–95

```
93 Объявляет — const FModelContextProtocolToolResult Result = Run(Params);
94 Вызывает OnComplete(Result)
```

<a id="sym-269869"></a>

## IModelContextProtocolTool::CancelAsync

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 97 · function

```
void IModelContextProtocolTool::CancelAsync(const FModelContextProtocolToolRequestId & RequestId)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-269870"></a>

## IModelContextProtocolTool::AddReferencedObjects

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/IModelContextProtocolTool.h, строка 100 · function

```
void IModelContextProtocolTool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-269871"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocol.h, строка 12 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogModelContextProtocol,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-269872"></a>

## UE::ModelContextProtocol::GetSupportedProtocolVersions

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocol.h, строка 22 · function

```
const TArray<FString> & UE::ModelContextProtocol::GetSupportedProtocolVersions()
```

Границы Ctags · строки 22–30

```
24 Объявляет — static const TArray<FString> Versions = { TEXT("2025-11-25"), TEXT("2025-06-18"), TEXT("2024-11-05"), };
29 Возвращает Versions
```

<a id="sym-269873"></a>

## UE::ModelContextProtocol::NegotiateProtocolVersion

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocol.h, строка 33 · function

```
FString UE::ModelContextProtocol::NegotiateProtocolVersion(const FString & ClientRequestedVersion)
```

AST · строки 33–43

```
35 Перебор — for (const FString& Version : GetSupportedProtocolVersions())
37   Если (Version == ClientRequestedVersion)
39     Возвращает ClientRequestedVersion
42 Возвращает ProtocolVersion
```

<a id="sym-269874"></a>

## UE::ModelContextProtocol::ValidateToolName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocol.h, строка 63 · prototype

```
UE_API EToolNameValidation UE::ModelContextProtocol::ValidateToolName(const FString & ToolName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269708)

Комментарий исходника

```
Validates a tool name per MCP spec (2025-11-25) tool name rules.
Names SHOULD be 1-128 chars using only A-Z, a-z, 0-9, underscore, hyphen, and dot.
@see https://modelcontextprotocol.io/specification/2025-11-25/server/tools#tool-names
```

<a id="sym-269875"></a>

## UE::ModelContextProtocol::Analytics::IsToolResultSuccess

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 22 · prototype

```
UE_API bool UE::ModelContextProtocol::Analytics::IsToolResultSuccess(const TSharedPtr<FJsonObject> & ResultJson)
```

[Разбор связанной реализации](symbols-0270.md#sym-269710)

Комментарий исходника

```
Resolves the success/error outcome of a tool call from its result JSON.
Per the MCP spec, "isError" is optional and defaults to false.
- Null JsonObject: Error (malformed or missing result).
- No "isError" field: Success (MCP default).
- "isError" is a bool: follow it.
- "isError" is present but not a bool: Error (malformed).
```

<a id="sym-269876"></a>

## UE::ModelContextProtocol::Analytics::HashToolIdentifier

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 30 · prototype

```
UE_API FString UE::ModelContextProtocol::Analytics::HashToolIdentifier(const FString & Identifier)
```

[Разбор связанной реализации](symbols-0270.md#sym-269709)

Комментарий исходника

```
Returns a lowercase-hex Blake3 hash of an MCP tool or toolset identifier.
Input is encoded as UTF-8 before hashing so the result is stable across platforms.
Used to anonymize tool names in analytics payloads: Epic resolves known hashes against
its own lookup table; licensee-private tool names stay opaque.
```

<a id="sym-269877"></a>

## UE::ModelContextProtocol::Analytics::ParseToolsetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 36 · prototype

```
UE_API FString UE::ModelContextProtocol::Analytics::ParseToolsetName(const FString & FullToolName)
```

[Разбор связанной реализации](symbols-0270.md#sym-269711)

Комментарий исходника

```
Extracts the toolset portion of an MCP tool name by splitting at the last dot.
Matches the semantics of `UE::ToolsetRegistry::FToolDescriptor::FromString`. Returns an empty string for top-level tools (no dot present).
```

<a id="sym-269878"></a>

## UE::ModelContextProtocol::Analytics::RecordToolCallEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 39 · prototype

```
UE_API void UE::ModelContextProtocol::Analytics::RecordToolCallEvent(const FString & SessionId,const FString & ToolName,double DurationSeconds,bool bSuccess)
```

[Разбор связанной реализации](symbols-0270.md#sym-269713)

Комментарий исходника

```
Records a tool call completion event.
```

<a id="sym-269879"></a>

## UE::ModelContextProtocol::Analytics::RecordSessionStartEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 42 · prototype

```
UE_API void UE::ModelContextProtocol::Analytics::RecordSessionStartEvent(const FString & SessionId,const FString & NegotiatedProtocolVersion)
```

[Разбор связанной реализации](symbols-0270.md#sym-269714)

Комментарий исходника

```
Records a session start event (called on notifications/initialized).
```

<a id="sym-269880"></a>

## UE::ModelContextProtocol::Analytics::RecordSessionEndEvent

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolAnalytics.h, строка 45 · prototype

```
UE_API void UE::ModelContextProtocol::Analytics::RecordSessionEndEvent(const FString & SessionId)
```

[Разбор связанной реализации](symbols-0270.md#sym-269715)

Комментарий исходника

```
Records a session end event (called on DELETE or server shutdown).
```

<a id="sym-269881"></a>

## FModelContextProtocolResourceDescriptor::FModelContextProtocolResourceDescriptor

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 19 · prototype

```
UE_API FModelContextProtocolResourceDescriptor::FModelContextProtocolResourceDescriptor(const FString & Uri,const TOptional<FString> & Name={},const TOptional<FString> & Title={},const TOptional<FString> & Description={},const TOptional<FString> & MimeType={})
```

[Разбор связанной реализации](symbols-0270.md#sym-269764)

<a id="sym-269882"></a>

## FModelContextProtocolResourceDescriptor::GetUri

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 20 · prototype

```
UE_API FString FModelContextProtocolResourceDescriptor::GetUri() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269765)

<a id="sym-269883"></a>

## FModelContextProtocolResourceDescriptor::GetJsonObject

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 21 · prototype

```
UE_API TSharedRef<FJsonObject> FModelContextProtocolResourceDescriptor::GetJsonObject() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269766)

<a id="sym-269884"></a>

## FModelContextProtocolResource::FModelContextProtocolResource

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 32 · prototype

```
UE_API FModelContextProtocolResource::FModelContextProtocolResource(const FString & Uri,FString && TextContent,const TOptional<FString> & Name={},const TOptional<FString> & Title={},const TOptional<FString> & MimeType={})
```

[Разбор связанной реализации](symbols-0270.md#sym-269767)

<a id="sym-269885"></a>

## FModelContextProtocolResource::FModelContextProtocolResource

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 33 · prototype

```
UE_API FModelContextProtocolResource::FModelContextProtocolResource(const FString & Uri,const TArrayView<uint8> & BlobContent,const TOptional<FString> & Name={},const TOptional<FString> & Title={},const TOptional<FString> & MimeType={})
```

[Разбор связанной реализации](symbols-0270.md#sym-269768)

<a id="sym-269886"></a>

## FModelContextProtocolResourceDescriptorList::Add

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 40 · prototype

```
UE_API void FModelContextProtocolResourceDescriptorList::Add(const FModelContextProtocolResourceDescriptor & ResourceDescriptor,const TSharedRef<const IModelContextProtocolResourceProvider> & ResourceProvider)
```

[Разбор связанной реализации](symbols-0270.md#sym-269769)

Комментарий исходника

```
Add a descriptor for a resource which ResourceProvider can provide
```

<a id="sym-269887"></a>

## FModelContextProtocolResourceDescriptorList::Reset

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 48 · prototype

```
UE_API void FModelContextProtocolResourceDescriptorList::Reset()
```

[Разбор связанной реализации](symbols-0270.md#sym-269770)

Комментарий исходника

```
Clears the list, including mapping of which provider added which descriptor.
Note: To release only the cached Json descriptor list, use ReleaseJsonArray.
```

<a id="sym-269888"></a>

## FModelContextProtocolResourceDescriptorList::Num

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 51 · prototype

```
UE_API int32 FModelContextProtocolResourceDescriptorList::Num() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269771)

Комментарий исходника

```
Returns the number of descriptors in the list.
```

<a id="sym-269889"></a>

## FModelContextProtocolResourceDescriptorList::GetJsonArray

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 54 · prototype

```
UE_API TSharedRef<FJsonValueArray> FModelContextProtocolResourceDescriptorList::GetJsonArray() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269772)

Комментарий исходника

```
Returns the cached JSON list of resource descriptors
```

<a id="sym-269890"></a>

## FModelContextProtocolResourceDescriptorList::ReleaseJsonArray

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 60 · prototype

```
UE_API void FModelContextProtocolResourceDescriptorList::ReleaseJsonArray()
```

[Разбор связанной реализации](symbols-0270.md#sym-269773)

Комментарий исходника

```
Releases the cached JSON list of resource descriptors. Importantly, the mapping of which provider listed which URI is left intact for later
URI to provider matching.
```

<a id="sym-269891"></a>

## FModelContextProtocolResourceDescriptorList::FindResourceProvider

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolResources.h, строка 63 · prototype

```
UE_API TSharedPtr<const IModelContextProtocolResourceProvider> FModelContextProtocolResourceDescriptorList::FindResourceProvider(const FString & Uri) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269774)

Комментарий исходника

```
Returns the resource provider that added Uri to this list (if a resource descriptor for Uri has been added, nullptr otherwise)
```

<a id="sym-269892"></a>

## FModelContextProtocolServer::FModelContextProtocolServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 34 · prototype

```
FModelContextProtocolServer::FModelContextProtocolServer()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269893"></a>

## FModelContextProtocolServer::~FModelContextProtocolServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 35 · prototype

```
FModelContextProtocolServer::~FModelContextProtocolServer()
```

[Разбор связанной реализации](symbols-0270.md#sym-269795)

<a id="sym-269894"></a>

## FModelContextProtocolServer::FModelContextProtocolServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 37 · prototype

```
FModelContextProtocolServer::FModelContextProtocolServer(const FModelContextProtocolServer &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-269895"></a>

## FModelContextProtocolServer::operator =

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 38 · prototype

```
FModelContextProtocolServer & FModelContextProtocolServer::operator =(const FModelContextProtocolServer &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-269896"></a>

## FModelContextProtocolServer::StartServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 43 · prototype

```
void FModelContextProtocolServer::StartServer(uint32 Port,const FString & UrlPath)
```

[Разбор связанной реализации](symbols-0270.md#sym-269798)

Комментарий исходника

```
Starts the HTTP MCP server on the specified port and URL path.
```

<a id="sym-269897"></a>

## FModelContextProtocolServer::StopServer

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 48 · prototype

```
void FModelContextProtocolServer::StopServer()
```

[Разбор связанной реализации](symbols-0270.md#sym-269800)

Комментарий исходника

```
Stops the HTTP MCP server.
```

<a id="sym-269898"></a>

## FModelContextProtocolServer::IsServerRunning

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 51 · prototype

```
bool FModelContextProtocolServer::IsServerRunning() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269801)

Комментарий исходника

```
Returns true if the HTTP MCP server is currently running.
```

<a id="sym-269899"></a>

## FModelContextProtocolServer::GetServerPort

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 54 · prototype

```
uint32 FModelContextProtocolServer::GetServerPort() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269802)

Комментарий исходника

```
Returns the port the server is currently listening on, or 0 if not running.
```

<a id="sym-269900"></a>

## FModelContextProtocolServer::ScheduleToolsListChangedBroadcast

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 57 · prototype

```
void FModelContextProtocolServer::ScheduleToolsListChangedBroadcast()
```

[Разбор связанной реализации](symbols-0270.md#sym-269803)

Комментарий исходника

```
Schedules a notifications/tools/list_changed broadcast to all initialized sessions with active SSE streams on the next Tick.
```

<a id="sym-269901"></a>

## FModelContextProtocolServer::Tick

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 61 · prototype

```
void FModelContextProtocolServer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0270.md#sym-269817)

<a id="sym-269902"></a>

## FModelContextProtocolServer::FindSession

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 68 · prototype

```
TSharedPtr<FModelContextProtocolSession> FModelContextProtocolServer::FindSession(const FString & SessionId) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269796)

<a id="sym-269903"></a>

## FModelContextProtocolServer::ProcessPostRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 84 · prototype

```
bool FModelContextProtocolServer::ProcessPostRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269804)

<a id="sym-269904"></a>

## FModelContextProtocolServer::ProcessGetRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 85 · prototype

```
bool FModelContextProtocolServer::ProcessGetRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269818)

<a id="sym-269905"></a>

## FModelContextProtocolServer::ProcessDeleteRequest

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 86 · prototype

```
bool FModelContextProtocolServer::ProcessDeleteRequest(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269819)

<a id="sym-269906"></a>

## FModelContextProtocolServer::ProcessJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 88 · prototype

```
bool FModelContextProtocolServer::ProcessJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const FString & Method,const TSharedPtr<FJsonObject> & Params,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269805)

<a id="sym-269907"></a>

## FModelContextProtocolServer::ProcessPingJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 89 · prototype

```
bool FModelContextProtocolServer::ProcessPingJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269806)

<a id="sym-269908"></a>

## FModelContextProtocolServer::ProcessInitializeJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 90 · prototype

```
bool FModelContextProtocolServer::ProcessInitializeJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269807)

<a id="sym-269909"></a>

## FModelContextProtocolServer::ProcessInitializedNotificationJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 91 · prototype

```
bool FModelContextProtocolServer::ProcessInitializedNotificationJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269808)

<a id="sym-269910"></a>

## FModelContextProtocolServer::ProcessNotificationCancelledJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 92 · prototype

```
bool FModelContextProtocolServer::ProcessNotificationCancelledJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269809)

<a id="sym-269911"></a>

## FModelContextProtocolServer::ProcessListToolsJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 93 · prototype

```
bool FModelContextProtocolServer::ProcessListToolsJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269810)

<a id="sym-269912"></a>

## FModelContextProtocolServer::ProcessToolCallJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 94 · prototype

```
bool FModelContextProtocolServer::ProcessToolCallJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269811)

<a id="sym-269913"></a>

## FModelContextProtocolServer::ProcessListResourcesJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 95 · prototype

```
bool FModelContextProtocolServer::ProcessListResourcesJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269815)

<a id="sym-269914"></a>

## FModelContextProtocolServer::ProcessReadResourceJsonRpcCall

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolServer.h, строка 96 · prototype

```
bool FModelContextProtocolServer::ProcessReadResourceJsonRpcCall(const FHttpServerRequest & Request,const TSharedPtr<FJsonValue> & RequestId,const TSharedPtr<FJsonObject> & Params,const TSharedRef<FModelContextProtocolSession> & Session,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269816)

<a id="sym-269915"></a>

## FModelContextProtocolToolRequestId::FModelContextProtocolToolRequestId

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 98 · prototype

```
FModelContextProtocolToolRequestId::FModelContextProtocolToolRequestId()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269916"></a>

## FModelContextProtocolToolRequestId::FModelContextProtocolToolRequestId

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 99 · function

```
FModelContextProtocolToolRequestId::FModelContextProtocolToolRequestId(const TSharedPtr<FJsonValue> & InRequestId)
```

AST · строки 99–99

```
99 Инициализирует — : RequestId(InRequestId)
99 Пустое тело функции.
```

<a id="sym-269917"></a>

## FModelContextProtocolToolRequestId::IsValid

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 103 · function

```
bool FModelContextProtocolToolRequestId::IsValid() const
```

Возвращает результат RequestId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает RequestId.IsValid()
```

<a id="sym-269918"></a>

## FModelContextProtocolToolRequestId::operator ==

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 105 · prototype

```
bool FModelContextProtocolToolRequestId::operator ==(const FModelContextProtocolToolRequestId & RHS) const
```

[Разбор связанной реализации](symbols-0270.md#sym-269821)

<a id="sym-269919"></a>

## FModelContextProtocolToolRequestId::operator !=

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 107 · function

```
bool FModelContextProtocolToolRequestId::operator !=(const FModelContextProtocolToolRequestId & RHS) const
```

AST · строки 107–110

```
109 Возвращает !operator==(RHS)
```

<a id="sym-269920"></a>

## FModelContextProtocolToolContext::FModelContextProtocolToolContext

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 117 · prototype

```
FModelContextProtocolToolContext::FModelContextProtocolToolContext()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269921"></a>

## FModelContextProtocolSession::FModelContextProtocolSession

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolSession.h, строка 130 · prototype

```
FModelContextProtocolSession::FModelContextProtocolSession()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269922"></a>

## FModelContextProtocolToolResult::FModelContextProtocolToolResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 51 · prototype

```
FModelContextProtocolToolResult::FModelContextProtocolToolResult()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-269923"></a>

## FModelContextProtocolToolResult::FModelContextProtocolToolResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 52 · function

```
FModelContextProtocolToolResult::FModelContextProtocolToolResult(const TSharedPtr<FJsonObject> & InJsonObject)
```

Выполняет присваивание JsonObject из InJsonObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в JsonObject значение InJsonObject
```

<a id="sym-269924"></a>

## UE::ModelContextProtocol::MakeTextContentObject

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 62 · function

```
TSharedPtr<FJsonObject> UE::ModelContextProtocol::MakeTextContentObject(TextT Text)
```

AST · строки 62–68

```
64 Объявляет — FJsonDomBuilder::FObject TextContentObject;
65 Вызывает TextContentObject.Set(TEXT("type"), TEXT("text"))
66 Вызывает TextContentObject.Set(TEXT("text"), Text)
67 Возвращает TextContentObject.AsJsonObject()
```

<a id="sym-269925"></a>

## UE::ModelContextProtocol::MakeTextResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 71 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeTextResult(TextT Text)
```

AST · строки 71–78

```
73 Объявляет — FJsonDomBuilder::FArray ContentArray;
74 Вызывает ContentArray.Add(MakeTextContentObject(Text))
75 Объявляет — FJsonDomBuilder::FObject ResultObject;
76 Вызывает ResultObject.Set(TEXT("content"), ContentArray)
77 Возвращает ResultObject.AsJsonObject().ToSharedPtr()
```

<a id="sym-269926"></a>

## UE::ModelContextProtocol::MakeImageResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 81 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeImageResult(const FString & MimeType,TArrayView<uint8> Data,EModelContextProtocolAudience Audience=EModelContextProtocolAudience::All)
```

[Разбор связанной реализации](symbols-0270.md#sym-269824)

Комментарий исходника

```
@see https://modelcontextprotocol.io/specification/2025-06-18/server/tools#image-content
```

<a id="sym-269927"></a>

## UE::ModelContextProtocol::MakeImageResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 82 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeImageResult(const FString & MimeType,FString && Base64EncodedData,EModelContextProtocolAudience Audience=EModelContextProtocolAudience::All)
```

[Разбор связанной реализации](symbols-0270.md#sym-269825)

<a id="sym-269928"></a>

## UE::ModelContextProtocol::MakeAudioResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 85 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeAudioResult(const FString & MimeType,TArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0270.md#sym-269826)

Комментарий исходника

```
@see https://modelcontextprotocol.io/specification/2025-06-18/server/tools#audio-content
```

<a id="sym-269929"></a>

## UE::ModelContextProtocol::MakeAudioResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 86 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeAudioResult(const FString & MimeType,FString && Base64EncodedData)
```

[Разбор связанной реализации](symbols-0270.md#sym-269827)

<a id="sym-269930"></a>

## UE::ModelContextProtocol::MakeResourceLinkResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 89 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeResourceLinkResult(const FModelContextProtocolResourceDescriptor & ResourceDescriptor,EModelContextProtocolAudience Audience=EModelContextProtocolAudience::All)
```

[Разбор связанной реализации](symbols-0270.md#sym-269828)

Комментарий исходника

```
@see https://modelcontextprotocol.io/specification/2025-06-18/server/tools#resource-links
```

<a id="sym-269931"></a>

## UE::ModelContextProtocol::MakeResourceLinksResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 90 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeResourceLinksResult(TConstArrayView<FModelContextProtocolResourceDescriptor> ResourceDescriptors,EModelContextProtocolAudience Audience=EModelContextProtocolAudience::All)
```

[Разбор связанной реализации](symbols-0270.md#sym-269829)

<a id="sym-269932"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 101 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(const UStruct * StructDefinition,const void * Struct,const FJsonExportParams & Params={})
```

[Разбор связанной реализации](symbols-0270.md#sym-269830)

Комментарий исходника

```
@see https://modelcontextprotocol.io/specification/2025-06-18/server/tools#structured-content
```

<a id="sym-269933"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 103 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(const T & Struct,const FJsonExportParams & Params={})
```

AST · строки 103–106

```
105 Возвращает MakeStructuredContentResult(T::StaticStruct(), &Struct, Params)
```

<a id="sym-269934"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 107 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(const UObject * Object,const FJsonExportParams & Params={})
```

AST · строки 107–110

```
109 Возвращает MakeStructuredContentResult(Object->GetClass(), static_cast<const void*>(Object), Params)
```

<a id="sym-269935"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 111 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(FProperty * Property,const void * Value,const FJsonExportParams & Params={})
```

[Разбор связанной реализации](symbols-0270.md#sym-269831)

<a id="sym-269936"></a>

## UE::ModelContextProtocol::MakeStructuredContentResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 112 · prototype

```
UE_API FModelContextProtocolToolResult UE::ModelContextProtocol::MakeStructuredContentResult(TSharedPtr<FJsonValue> StructuredContent)
```

[Разбор связанной реализации](symbols-0270.md#sym-269832)

<a id="sym-269937"></a>

## UE::ModelContextProtocol::MakeErrorResult

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolToolResults.h, строка 116 · function

```
FModelContextProtocolToolResult UE::ModelContextProtocol::MakeErrorResult(TextT Text)
```

AST · строки 116–121

```
118 Объявляет — FModelContextProtocolToolResult Result = MakeTextResult(Text);
119 Вызывает Result.JsonObject->SetBoolField(TEXT("isError"), true)
120 Возвращает Result
```

<a id="sym-269938"></a>

## UE::ModelContextProtocol::SafeConvertRelativePathToFull

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocol/Public/ModelContextProtocolUtils.h, строка 16 · function

```
bool UE::ModelContextProtocol::SafeConvertRelativePathToFull(const FString & BasePath,const FString & FileName,FString & OutFilePath)
```

AST · строки 16–25

```
18 Записывает в OutFilePath значение FPaths::ConvertRelativePathToFull(BasePath, FileName)
19 Если (!FPaths::IsUnderDirectory(OutFilePath, BasePath))
21   Вызывает OutFilePath.Reset()
22   Возвращает false
24 Возвращает true
```

<a id="sym-269939"></a>

## UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetDisplayName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 10 · function

```
FText UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModelContextProtocolToolLibraryBlueprintName", "MCP Tool Library Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("ModelContextProtocolToolLibraryBlueprintName", "MCP Tool Library Blueprint")
```

<a id="sym-269940"></a>

## UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetColor

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 15 · function

```
FLinearColor UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 195, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FColor(255, 195, 0)
```

<a id="sym-269941"></a>

## UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetClass

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 20 · function

```
TSoftClassPtr<> UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetClass() const
```

Возвращает результат UModelContextProtocolToolLibraryBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UModelContextProtocolToolLibraryBlueprint::StaticClass()
```

<a id="sym-269942"></a>

## UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetCategories

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 25 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModelContextProtocolToolLibraryBlueprint::GetAssetCategories() const
```

AST · строки 25–32

```
27 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_ModelContextProtocolToolLibrarySubMenu", "Generative AI"), ECategoryMenuType::Section) };
31 Возвращает Categories
```

<a id="sym-269943"></a>

## UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetDisplayName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 34 · function

```
FText UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModelContextProtocolEditorToolLibraryBlueprintName", "MCP EditorTool Library Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("ModelContextProtocolEditorToolLibraryBlueprintName", "MCP EditorTool Library Blueprint")
```

<a id="sym-269944"></a>

## UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetColor

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 39 · function

```
FLinearColor UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 169, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FColor(0, 169, 255)
```

<a id="sym-269945"></a>

## UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetClass

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 44 · function

```
TSoftClassPtr<> UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetClass() const
```

Возвращает результат UModelContextProtocolEditorToolLibraryBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает UModelContextProtocolEditorToolLibraryBlueprint::StaticClass()
```

<a id="sym-269946"></a>

## UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetCategories

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolAssetDefinitions.cpp, строка 49 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ModelContextProtocolEditorToolLibraryBlueprint::GetAssetCategories() const
```

AST · строки 49–56

```
51 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::AI, LOCTEXT("AssetDefinition_ModelContextProtocolEditorToolLibrarySubMenu", "Generative AI"), ECategoryMenuType::Section) };
55 Возвращает Categories
```

<a id="sym-269947"></a>

## FModelContextProtocolEditorModule::StartupModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 17 · function

```
void FModelContextProtocolEditorModule::StartupModule()
```

AST · строки 17–47

```
19 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
20 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UModelContextProtocolToolLibrary::StaticClass(), UModelContextProtocolToolLibraryBlueprint::StaticClass())
21 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UModelContextProtocolEditorToolLibrary::StaticClass(), UModelContextProtocolEditorToolLibraryBlueprint::StaticClass())
24 Если (IModelContextProtocolModule* Module = IModelContextProtocolModule::Get())
26   Записывает в OnRefreshToolsHandle значение Module->OnRefreshTools().AddLambda([this]() { ToolsetRegistryAdapterManager.RegisterTools(); })
34 Если (GEditor)
36   Вызывает SetupEditorIntegration()
38 Иначе
40   Объявляет — FSimpleMulticastDelegate& OnPostEngineInit = FOnPostEngineInit<FCoreDelegates>::Get();
41   Записывает в PostEngineInitHandle значение UE::ToolsetRegistry::FDelegateHandleRaii::Create( OnPostEngineInit, OnPostEngineInit.AddLambda([this]() { SetupEditorIntegration(); }))
```

<a id="sym-269948"></a>

## FModelContextProtocolEditorModule::StartupModule::__anon20e6ea720102

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 27 · function

```
FModelContextProtocolEditorModule::StartupModule::__anon20e6ea720102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this]
28 Вызывает ToolsetRegistryAdapterManager.RegisterTools()
```

<a id="sym-269949"></a>

## FModelContextProtocolEditorModule::StartupModule::__anon20e6ea720202

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 43 · function

```
FModelContextProtocolEditorModule::StartupModule::__anon20e6ea720202()
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this]
44 Вызывает SetupEditorIntegration()
```

<a id="sym-269950"></a>

## FModelContextProtocolEditorModule::SetupEditorIntegration

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 49 · function

```
void FModelContextProtocolEditorModule::SetupEditorIntegration()
```

AST · строки 49–71

```
52 Если (UToolsetRegistrySubsystem* ToolsetRegistrySubsystem = GEditor ? GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>() : nullptr)
54   Записывает в OnToolsetRegisteredHandle значение ToolsetRegistrySubsystem->ToolsetRegistry.OnToolsetRegistered().AddLambda([this]() { ToolsetRegistryAdapterManager.RegisterTools(); })
61 Вызывает ToolsetRegistryAdapterManager.RegisterTools()
64 Если (UE::ModelContextProtocol::ShouldAutoStartServer())
66   Если (IModelContextProtocolModule* Module = IModelContextProtocolModule::Get())
68     Вызывает Module->StartServer(UE::ModelContextProtocol::GetServerPortNumber(), UE::ModelContextProtocol::GetServerUrlPath())
```

<a id="sym-269951"></a>

## FModelContextProtocolEditorModule::SetupEditorIntegration::__anon20e6ea720302

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 55 · function

```
FModelContextProtocolEditorModule::SetupEditorIntegration::__anon20e6ea720302()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Вызывает ToolsetRegistryAdapterManager.RegisterTools()
```

<a id="sym-269952"></a>

## FModelContextProtocolEditorModule::ShutdownModule

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditor.cpp, строка 73 · function

```
void FModelContextProtocolEditorModule::ShutdownModule()
```

AST · строки 73–88

```
75 Вызывает PostEngineInitHandle.Reset()
77 Если (IModelContextProtocolModule* Module = IModelContextProtocolModule::Get())
79   Вызывает Module->OnRefreshTools().Remove(OnRefreshToolsHandle)
82 Если (UToolsetRegistrySubsystem* ToolsetRegistrySubsystem = GEditor ? GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>() : nullptr)
84   Вызывает ToolsetRegistrySubsystem->ToolsetRegistry.OnToolsetRegistered().Remove(OnToolsetRegisteredHandle)
87 Вызывает ToolsetRegistryAdapterManager.DeregisterTools()
```

<a id="sym-269953"></a>

## UModelContextProtocolEditorToolLibraryBlueprint::UModelContextProtocolEditorToolLibraryBlueprint

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditorToolLibrary.cpp, строка 10 · function

```
UModelContextProtocolEditorToolLibraryBlueprint::UModelContextProtocolEditorToolLibraryBlueprint()
```

AST · строки 10–17

```
12 Записывает в BlueprintType значение BPTYPE_FunctionLibrary
13 Записывает в ParentClass значение UModelContextProtocolEditorToolLibrary::StaticClass()
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в ShouldCookPropertyGuidsValue значение EShouldCookBlueprintPropertyGuids::Yes
```

<a id="sym-269954"></a>

## UModelContextProtocolEditorToolLibraryBlueprint::AlwaysCompileOnLoad

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolEditorToolLibrary.cpp, строка 20 · function

```
bool UModelContextProtocolEditorToolLibraryBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-269955"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogModelContextProtocolToolHashMapping,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-269956"></a>

## __anon6a911b7d0111::ResolveOutputPath

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 31 · function

```
FString __anon6a911b7d0111::ResolveOutputPath(const FString & Params)
```

AST · строки 31–40

```
33 Объявляет — FString OutputPath;
34 Вызывает FParse::Value(*Params, TEXT("Output="), OutputPath)
35 Если (OutputPath.IsEmpty())
37   Записывает в OutputPath значение FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("ModelContextProtocol"), TEXT("ToolHashMapping.json"))
39 Возвращает FPaths::ConvertRelativePathToFull(OutputPath)
```

<a id="sym-269957"></a>

## __anon6a911b7d0111::DisableToolSearch

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 42 · function

```
void __anon6a911b7d0111::DisableToolSearch()
```

AST · строки 42–45

```
44 Записывает в GetMutableDefault<UModelContextProtocolSettings>()->bEnableToolSearch значение false
```

<a id="sym-269958"></a>

## __anon6a911b7d0111::CollectToolNames

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 47 · function

```
void __anon6a911b7d0111::CollectToolNames(const IModelContextProtocolModule & Module,TSet<FString> & OutNames)
```

AST · строки 47–57

```
49 Перебор — for (const TSharedRef<IModelContextProtocolTool>& Tool : Module.GetTools())
51   Вызывает OutNames.Add(Tool->GetName())
54 Вызывает OutNames.Add(UE::ModelContextProtocol::ListToolsetsName)
55 Вызывает OutNames.Add(UE::ModelContextProtocol::DescribeToolsetName)
56 Вызывает OutNames.Add(UE::ModelContextProtocol::CallToolName)
```

<a id="sym-269959"></a>

## __anon6a911b7d0111::SerializeMapping

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 59 · function

```
FString __anon6a911b7d0111::SerializeMapping(const TSortedMap<FString,FString> & Tools,const TSortedMap<FString,FString> & Toolsets)
```

AST · строки 59–91

```
61 Объявляет — FString Output;
62 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Output);
64 Вызывает Writer->WriteObjectStart()
65 Вызывает Writer->WriteValue(TEXT("description"), MappingDescription)
66 Вызывает Writer->WriteValue(TEXT("toolCount"), Tools.Num())
67 Вызывает Writer->WriteValue(TEXT("toolsetCount"), Toolsets.Num())
69 Вызывает Writer->WriteObjectStart(TEXT("tools"))
70 Перебор — for (const TPair<FString, FString>& Entry : Tools)
72   Вызывает Writer->WriteObjectStart(Entry.Key)
73   Вызывает Writer->WriteValue(TEXT("fullName"), Entry.Value)
74   Вызывает Writer->WriteObjectEnd()
76 Вызывает Writer->WriteObjectEnd()
78 Вызывает Writer->WriteObjectStart(TEXT("toolsets"))
79 Перебор — for (const TPair<FString, FString>& Entry : Toolsets)
81   Вызывает Writer->WriteObjectStart(Entry.Key)
82   Вызывает Writer->WriteValue(TEXT("toolsetName"), Entry.Value)
83   Вызывает Writer->WriteObjectEnd()
85 Вызывает Writer->WriteObjectEnd()
87 Вызывает Writer->WriteObjectEnd()
88 Вызывает Writer->Close()
90 Возвращает Output
```

<a id="sym-269960"></a>

## UModelContextProtocolToolHashMappingCommandlet::BuildHashMaps

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 94 · function

```
void UModelContextProtocolToolHashMappingCommandlet::BuildHashMaps(const TSet<FString> & Names,TSortedMap<FString,FString> & OutTools,TSortedMap<FString,FString> & OutToolsets)
```

AST · строки 94–117

```
96 Объявляет — bool bHasTopLevelTool = false;
98 Перебор — for (const FString& Name : Names)
100   Вызывает OutTools.Add(UE::ModelContextProtocol::Analytics::HashToolIdentifier(Name), Name)
102   Объявляет — const FString Prefix = UE::ModelContextProtocol::Analytics::ParseToolsetName(Name);
103   Если (Prefix.IsEmpty())
105     Записывает в bHasTopLevelTool значение true
106     Переходит к следующей итерации — continue;
109   Записывает в OutToolsets.FindOrAdd(UE::ModelContextProtocol::Analytics::HashToolIdentifier(Prefix)) значение Prefix
113 Если (bHasTopLevelTool)
115   Записывает в OutToolsets.FindOrAdd(UE::ModelContextProtocol::Analytics::HashToolIdentifier(FString())) значение FString()
```

<a id="sym-269961"></a>

## UModelContextProtocolToolHashMappingCommandlet::Main

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.cpp, строка 119 · function

```
int32 UModelContextProtocolToolHashMappingCommandlet::Main(const FString & Params)
```

AST · строки 119–187

```
122 Записывает в GIsRunning значение true
124 Объявляет — IModelContextProtocolModule* Module = IModelContextProtocolModule::Get();
125 Если (!Module)
127   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Error, "IModelContextProtocolModule is not available; cannot enumerate tools.")
128   Возвращает 1
131 Вызывает DisableToolSearch()
134 Объявляет — float TickEngineSeconds = 30.0f;
135 Вызывает FParse::Value(*Params, TEXT("TickEngineSeconds="), TickEngineSeconds)
136 Если (TickEngineSeconds > 0.0f)
138   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Display, "Ticking the engine for %.2fs to let -ExecCmds, game feature activations, and toolset registrations complete.", TickEngineSeconds)
140   Объявляет — const double EndTime = FPlatformTime::Seconds() + TickEngineSeconds;
141   Цикл с условием — while (FPlatformTime::Seconds() < EndTime && !IsEngineExitRequested())
143     Объявляет — constexpr float DeltaTime = 0.05f;
144     Вызывает CommandletHelpers::TickEngine(nullptr, DeltaTime)
145     Вызывает FPlatformProcess::Sleep(DeltaTime)
150 Вызывает Module->RefreshTools()
152 Объявляет — TSet<FString> Names;
153 Вызывает CollectToolNames(*Module, Names)
154 Если (Names.IsEmpty())
156   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Error, "Module->GetTools() returned no tools after RefreshTools().")
157   Возвращает 1
160 Объявляет — TSortedMap<FString, FString> Tools;
161 Объявляет — TSortedMap<FString, FString> Toolsets;
162 Вызывает BuildHashMaps(Names, Tools, Toolsets)
164 Объявляет — const FString OutputPath = ResolveOutputPath(Params);
165 Объявляет — const FString OutputDir = FPaths::GetPath(OutputPath);
166 Если (!IFileManager::Get().MakeDirectory(*OutputDir, /*Tree=*/true))
168   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Error, "Failed to create output directory: %ls", *OutputDir)
169   Возвращает 1
172 Объявляет — const FString Json = SerializeMapping(Tools, Toolsets);
173 Если (!FFileHelper::SaveStringToFile(Json, *OutputPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
175   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Error, "Failed to write mapping to: %ls", *OutputPath)
176   Возвращает 1
179 Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Display, "Wrote %d tool hashes and %d toolset hashes to %ls", Tools.Num(), Toolsets.Num(), *OutputPath)
181 Если (FParse::Param(*Params, TEXT("Print")))
183   Вызывает UE_LOGF(LogModelContextProtocolToolHashMapping, Display, "%ls", *Json)
186 Возвращает 0
```

<a id="sym-269962"></a>

## UModelContextProtocolToolHashMappingCommandlet::Main

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.h, строка 36 · prototype

```
int32 UModelContextProtocolToolHashMappingCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0270.md#sym-269961)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-269963"></a>

## UModelContextProtocolToolHashMappingCommandlet::BuildHashMaps

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolHashMappingCommandlet.h, строка 42 · prototype

```
void UModelContextProtocolToolHashMappingCommandlet::BuildHashMaps(const TSet<FString> & Names,TSortedMap<FString,FString> & OutTools,TSortedMap<FString,FString> & OutToolsets)
```

[Разбор связанной реализации](symbols-0270.md#sym-269960)

Комментарий исходника

```
Builds the hash -> name maps from a deduplicated set of tool names. Exposed as a static method so tests can exercise the split-at-last-dot, top-level-sentinel, and sorted-output behavior without driving a full commandlet run.
```

<a id="sym-269964"></a>

## UModelContextProtocolToolLibraryFactory::UModelContextProtocolToolLibraryFactory

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 16 · function

```
UModelContextProtocolToolLibraryFactory::UModelContextProtocolToolLibraryFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
17 Инициализирует — : Super(ObjectInitializer)
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
23 Записывает в SupportedClass значение UModelContextProtocolToolLibraryBlueprint::StaticClass()
24 Записывает в ParentClass значение UModelContextProtocolToolLibrary::StaticClass()
25 Записывает в BlueprintType значение BPTYPE_FunctionLibrary
```

<a id="sym-269965"></a>

## UModelContextProtocolToolLibraryFactory::GetDisplayName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 28 · function

```
FText UModelContextProtocolToolLibraryFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModelContextProtocolToolLibraryFactoryDescription", "MCP Tool Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ModelContextProtocolToolLibraryFactoryDescription", "MCP Tool Library")
```

<a id="sym-269966"></a>

## UModelContextProtocolToolLibraryFactory::GetNewAssetThumbnailOverride

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 33 · function

```
FName UModelContextProtocolToolLibraryFactory::GetNewAssetThumbnailOverride() const
```

Возвращает результат TEXT с аргументами "ClassThumbnail.BlueprintFunctionLibrary". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("ClassThumbnail.BlueprintFunctionLibrary")
```

<a id="sym-269967"></a>

## UModelContextProtocolToolLibraryFactory::GetToolTip

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 38 · function

```
FText UModelContextProtocolToolLibraryFactory::GetToolTip() const
```

AST · строки 38–41

```
40 Возвращает LOCTEXT("BlueprintFunctionLibraryTooltip", "MCP (Anthropic's Model Context Protocol) Tool Libraries are containers of functions which will be automatically exposed as MCP tools for LLM's to use.")
```

<a id="sym-269968"></a>

## UModelContextProtocolToolLibraryFactory::FactoryCreateNew

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 43 · function

```
UObject * UModelContextProtocolToolLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 43–59

```
46 Вызывает check(Class->IsChildOf(UModelContextProtocolToolLibraryBlueprint::StaticClass()))
48 Если (ParentClass != UModelContextProtocolToolLibrary::StaticClass())
50   Объявляет — FFormatNamedArguments Args;
51   Вызывает Args.Add(TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString(ParentClass->GetName()) : LOCTEXT("Null", "(null)"))
52   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("CannotCreateBlueprintFromClass", "Cannot create a blueprint based on the class '{ClassName}'."), Args))
53   Возвращает nullptr
55 Иначе
57   Возвращает FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BlueprintType, UModelContextProtocolToolLibraryBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), CallingContext)
```

<a id="sym-269969"></a>

## UModelContextProtocolToolLibraryFactory::ConfigureProperties

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 61 · function

```
bool UModelContextProtocolToolLibraryFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-269970"></a>

## UModelContextProtocolToolLibraryFactory::GetDefaultNewAssetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 66 · function

```
FString UModelContextProtocolToolLibraryFactory::GetDefaultNewAssetName() const
```

AST · строки 66–69

```
68 Возвращает FString(TEXT("ModelContextProtocolTools"))
```

<a id="sym-269971"></a>

## UModelContextProtocolEditorToolLibraryFactory::UModelContextProtocolEditorToolLibraryFactory

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 71 · function

```
UModelContextProtocolEditorToolLibraryFactory::UModelContextProtocolEditorToolLibraryFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–76

```
72 Инициализирует — : Super(ObjectInitializer)
74 Записывает в SupportedClass значение UModelContextProtocolEditorToolLibraryBlueprint::StaticClass()
75 Записывает в ParentClass значение UModelContextProtocolEditorToolLibrary::StaticClass()
```

<a id="sym-269972"></a>

## UModelContextProtocolEditorToolLibraryFactory::GetDisplayName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 78 · function

```
FText UModelContextProtocolEditorToolLibraryFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ModelContextProtocolEditorToolLibraryFactoryDescription", "MCP Editor Tool Library". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает LOCTEXT("ModelContextProtocolEditorToolLibraryFactoryDescription", "MCP Editor Tool Library")
```

<a id="sym-269973"></a>

## UModelContextProtocolEditorToolLibraryFactory::FactoryCreateNew

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 83 · function

```
UObject * UModelContextProtocolEditorToolLibraryFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 83–99

```
86 Вызывает check(Class->IsChildOf(UModelContextProtocolEditorToolLibraryBlueprint::StaticClass()))
88 Если (ParentClass != UModelContextProtocolEditorToolLibrary::StaticClass())
90   Объявляет — FFormatNamedArguments Args;
91   Вызывает Args.Add(TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString(ParentClass->GetName()) : LOCTEXT("Null", "(null)"))
92   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("CannotCreateBlueprintFromClass", "Cannot create a blueprint based on the class '{ClassName}'."), Args))
93   Возвращает nullptr
95 Иначе
97   Возвращает FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BlueprintType, UModelContextProtocolEditorToolLibraryBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), CallingContext)
```

<a id="sym-269974"></a>

## UModelContextProtocolEditorToolLibraryFactory::GetDefaultNewAssetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolLibraryFactory.cpp, строка 101 · function

```
FString UModelContextProtocolEditorToolLibraryFactory::GetDefaultNewAssetName() const
```

AST · строки 101–104

```
103 Возвращает FString(TEXT("ModelContextProtocolEditorTools"))
```

<a id="sym-269975"></a>

## UE::ModelContextProtocol::Private::MakeToolsetNameSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 11 · function

```
TSharedPtr<FJsonObject> UE::ModelContextProtocol::Private::MakeToolsetNameSchema(const FString & Description)
```

AST · строки 11–28

```
13 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
14 Вызывает Schema->SetStringField(TEXT("type"), TEXT("object"))
16 Объявляет — TSharedPtr<FJsonObject> Properties = MakeShared<FJsonObject>();
17 Объявляет — TSharedPtr<FJsonObject> ToolsetNameProp = MakeShared<FJsonObject>();
18 Вызывает ToolsetNameProp->SetStringField(TEXT("type"), TEXT("string"))
19 Вызывает ToolsetNameProp->SetStringField(TEXT("description"), Description)
20 Вызывает Properties->SetObjectField(TEXT("toolset_name"), ToolsetNameProp)
21 Вызывает Schema->SetObjectField(TEXT("properties"), Properties)
23 Объявляет — TArray<TSharedPtr<FJsonValue>> RequiredArray;
24 Вызывает RequiredArray.Add(MakeShared<FJsonValueString>(TEXT("toolset_name")))
25 Вызывает Schema->SetArrayField(TEXT("required"), RequiredArray)
27 Возвращает Schema
```

<a id="sym-269976"></a>

## FListToolsetsTool::FListToolsetsTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 33 · function

```
FListToolsetsTool::FListToolsetsTool(FListToolsetsDelegate InDelegate)
```

AST · строки 33–36

```
34 Инициализирует — : ListDelegate(MoveTemp(InDelegate))
35 Пустое тело функции.
```

<a id="sym-269977"></a>

## FListToolsetsTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 38 · function

```
TSharedPtr<FJsonObject> FListToolsetsTool::GetInputJsonSchema() const
```

AST · строки 38–44

```
40 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
41 Вызывает Schema->SetStringField(TEXT("type"), TEXT("object"))
42 Вызывает Schema->SetObjectField(TEXT("properties"), MakeShared<FJsonObject>())
43 Возвращает Schema
```

<a id="sym-269978"></a>

## FListToolsetsTool::Run

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 46 · function

```
FModelContextProtocolToolResult FListToolsetsTool::Run(const TSharedPtr<FJsonObject> & Params)
```

AST · строки 46–50

```
48 Объявляет — FString Result = ListDelegate();
49 Возвращает UE::ModelContextProtocol::MakeTextResult(Result)
```

<a id="sym-269979"></a>

## FDescribeToolsetTool::FDescribeToolsetTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 54 · function

```
FDescribeToolsetTool::FDescribeToolsetTool(FDescribeToolsetDelegate InDelegate)
```

AST · строки 54–57

```
55 Инициализирует — : DescribeDelegate(MoveTemp(InDelegate))
56 Пустое тело функции.
```

<a id="sym-269980"></a>

## FDescribeToolsetTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 59 · function

```
TSharedPtr<FJsonObject> FDescribeToolsetTool::GetInputJsonSchema() const
```

AST · строки 59–62

```
61 Возвращает UE::ModelContextProtocol::Private::MakeToolsetNameSchema(TEXT("Name of the toolset to describe. Use list_toolsets to see available names."))
```

<a id="sym-269981"></a>

## FDescribeToolsetTool::Run

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 64 · function

```
FModelContextProtocolToolResult FDescribeToolsetTool::Run(const TSharedPtr<FJsonObject> & Params)
```

AST · строки 64–84

```
66 Если (!Params.IsValid())
68   Возвращает UE::ModelContextProtocol::MakeErrorResult(TEXT("Missing parameters."))
71 Объявляет — FString ToolsetName;
72 Если (!Params->TryGetStringField(TEXT("toolset_name"), ToolsetName) || ToolsetName.IsEmpty())
74   Возвращает UE::ModelContextProtocol::MakeErrorResult(TEXT("Missing required parameter: toolset_name"))
77 Объявляет — TValueOrError<FString, FString> Result = DescribeDelegate(ToolsetName);
78 Если (Result.HasError())
80   Возвращает UE::ModelContextProtocol::MakeErrorResult(Result.GetError())
83 Возвращает UE::ModelContextProtocol::MakeTextResult(Result.GetValue())
```

<a id="sym-269982"></a>

## FCallTool::FCallTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 88 · function

```
FCallTool::FCallTool(FCallToolDelegate InDelegate)
```

AST · строки 88–91

```
89 Инициализирует — : CallDelegate(MoveTemp(InDelegate))
90 Пустое тело функции.
```

<a id="sym-269983"></a>

## FCallTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 93 · function

```
TSharedPtr<FJsonObject> FCallTool::GetInputJsonSchema() const
```

AST · строки 93–122

```
95 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
96 Вызывает Schema->SetStringField(TEXT("type"), TEXT("object"))
98 Объявляет — TSharedPtr<FJsonObject> Properties = MakeShared<FJsonObject>();
100 Объявляет — TSharedPtr<FJsonObject> ToolsetNameProp = MakeShared<FJsonObject>();
101 Вызывает ToolsetNameProp->SetStringField(TEXT("type"), TEXT("string"))
102 Вызывает ToolsetNameProp->SetStringField(TEXT("description"), TEXT("Optional. Name of the toolset containing the tool. Omit to call a top-level MCP tool. Use list_toolsets to discover toolset names."))
103 Вызывает Properties->SetObjectField(TEXT("toolset_name"), ToolsetNameProp)
105 Объявляет — TSharedPtr<FJsonObject> ToolNameProp = MakeShared<FJsonObject>();
106 Вызывает ToolNameProp->SetStringField(TEXT("type"), TEXT("string"))
107 Вызывает ToolNameProp->SetStringField(TEXT("description"), TEXT("Name of the tool to call, without toolset prefix. Use describe_toolset to discover tool names and input schemas."))
108 Вызывает Properties->SetObjectField(TEXT("tool_name"), ToolNameProp)
110 Объявляет — TSharedPtr<FJsonObject> ArgumentsProp = MakeShared<FJsonObject>();
111 Вызывает ArgumentsProp->SetStringField(TEXT("type"), TEXT("object"))
112 Вызывает ArgumentsProp->SetStringField(TEXT("description"), TEXT("Arguments to pass to the tool. Must match the tool's input schema. Defaults to an empty object."))
113 Вызывает Properties->SetObjectField(TEXT("arguments"), ArgumentsProp)
115 Вызывает Schema->SetObjectField(TEXT("properties"), Properties)
117 Объявляет — TArray<TSharedPtr<FJsonValue>> RequiredArray;
118 Вызывает RequiredArray.Add(MakeShared<FJsonValueString>(TEXT("tool_name")))
119 Вызывает Schema->SetArrayField(TEXT("required"), RequiredArray)
121 Возвращает Schema
```

<a id="sym-269984"></a>

## FCallTool::RunAsync

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.cpp, строка 124 · function

```
void FCallTool::RunAsync(const FModelContextProtocolToolRequestId & RequestId,const TSharedPtr<FJsonObject> & Params,const FResultCallback & OnComplete)
```

AST · строки 124–147

```
126 Если (!Params.IsValid())
128   Вызывает OnComplete(UE::ModelContextProtocol::MakeErrorResult(TEXT("Missing parameters.")))
129   Завершает вызов без значения
132 Объявляет — FString ToolName;
133 Если (!Params->TryGetStringField(TEXT("tool_name"), ToolName) || ToolName.IsEmpty())
135   Вызывает OnComplete(UE::ModelContextProtocol::MakeErrorResult(TEXT("Missing required parameter: tool_name")))
136   Завершает вызов без значения
139 Объявляет — FString ToolsetName;
140 Вызывает Params->TryGetStringField(TEXT("toolset_name"), ToolsetName)
142 Объявляет — const TSharedPtr<FJsonObject>* ArgumentsObject = nullptr;
143 Вызывает Params->TryGetObjectField(TEXT("arguments"), ArgumentsObject)
144 Объявляет — TSharedPtr<FJsonObject> Arguments = (ArgumentsObject && ArgumentsObject->IsValid()) ? *ArgumentsObject : MakeShared<FJsonObject>();
146 Вызывает CallDelegate(ToolsetName, ToolName, Arguments, RequestId, OnComplete)
```

<a id="sym-269985"></a>

## FListToolsetsTool::FListToolsetsTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 30 · prototype

```
FListToolsetsTool::FListToolsetsTool(FListToolsetsDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0270.md#sym-269976)

<a id="sym-269986"></a>

## FListToolsetsTool::GetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 32 · function

```
FString FListToolsetsTool::GetName() const
```

AST · строки 32–32

```
32 Возвращает UE::ModelContextProtocol::ListToolsetsName
```

<a id="sym-269987"></a>

## FListToolsetsTool::GetDescription

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 33 · function

```
FString FListToolsetsTool::GetDescription() const
```

Возвращает результат TEXT с аргументами "List all available toolsets with names and descriptions.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает TEXT("List all available toolsets with names and descriptions.")
```

<a id="sym-269988"></a>

## FListToolsetsTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 34 · prototype

```
TSharedPtr<FJsonObject> FListToolsetsTool::GetInputJsonSchema() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269977)

<a id="sym-269989"></a>

## FListToolsetsTool::Run

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 35 · prototype

```
FModelContextProtocolToolResult FListToolsetsTool::Run(const TSharedPtr<FJsonObject> & Params)
```

[Разбор связанной реализации](symbols-0270.md#sym-269978)

<a id="sym-269990"></a>

## FDescribeToolsetTool::FDescribeToolsetTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 47 · prototype

```
FDescribeToolsetTool::FDescribeToolsetTool(FDescribeToolsetDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0270.md#sym-269979)

<a id="sym-269991"></a>

## FDescribeToolsetTool::GetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 49 · function

```
FString FDescribeToolsetTool::GetName() const
```

AST · строки 49–49

```
49 Возвращает UE::ModelContextProtocol::DescribeToolsetName
```

<a id="sym-269992"></a>

## FDescribeToolsetTool::GetDescription

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 50 · function

```
FString FDescribeToolsetTool::GetDescription() const
```

Возвращает результат TEXT с аргументами "Get detailed information about a toolset including all tool names, descriptions, and input schemas.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("Get detailed information about a toolset including all tool names, descriptions, and input schemas.")
```

<a id="sym-269993"></a>

## FDescribeToolsetTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 54 · prototype

```
TSharedPtr<FJsonObject> FDescribeToolsetTool::GetInputJsonSchema() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269980)

<a id="sym-269994"></a>

## FDescribeToolsetTool::Run

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 55 · prototype

```
FModelContextProtocolToolResult FDescribeToolsetTool::Run(const TSharedPtr<FJsonObject> & Params)
```

[Разбор связанной реализации](symbols-0270.md#sym-269981)

<a id="sym-269995"></a>

## FCallTool::FCallTool

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 68 · prototype

```
FCallTool::FCallTool(FCallToolDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0270.md#sym-269982)

<a id="sym-269996"></a>

## FCallTool::GetName

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 70 · function

```
FString FCallTool::GetName() const
```

AST · строки 70–70

```
70 Возвращает UE::ModelContextProtocol::CallToolName
```

<a id="sym-269997"></a>

## FCallTool::GetDescription

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 71 · function

```
FString FCallTool::GetDescription() const
```

Возвращает результат TEXT с аргументами "Call a tool by name. Provide toolset_name to call a toolset tool, or omit it to call a top-level MCP tool. Use list_toolsets and describe_toolset to discover available tools and their input schemas.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TEXT("Call a tool by name. Provide toolset_name to call a toolset tool, or omit it to call a top-level MCP tool. Use list_toolsets and describe_toolset to discover available tools and their input schemas.")
```

<a id="sym-269998"></a>

## FCallTool::GetInputJsonSchema

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 75 · prototype

```
TSharedPtr<FJsonObject> FCallTool::GetInputJsonSchema() const
```

[Разбор связанной реализации](symbols-0270.md#sym-269983)

<a id="sym-269999"></a>

## FCallTool::RunAsync

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolSearch.h, строка 76 · prototype

```
void FCallTool::RunAsync(const FModelContextProtocolToolRequestId & RequestId,const TSharedPtr<FJsonObject> & Params,const FResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0270.md#sym-269984)

<a id="sym-270000"></a>

## UE::ModelContextProtocol::Private::GetToolsetRegistry

Plugins/Experimental/ModelContextProtocol/Source/ModelContextProtocolEditor/Private/ModelContextProtocolToolsetRegistryAdapter.cpp, строка 21 · function

```
UE::ToolsetRegistry::FToolsetRegistry * UE::ModelContextProtocol::Private::GetToolsetRegistry()
```

AST · строки 21–26

```
23 Объявляет — UToolsetRegistrySubsystem* Subsystem = GEditor ? GEditor->GetEditorSubsystem<UToolsetRegistrySubsystem>() : nullptr;
25 Возвращает Subsystem ? &Subsystem->ToolsetRegistry : nullptr
```

