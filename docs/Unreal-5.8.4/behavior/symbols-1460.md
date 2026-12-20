# Записи 1459001–1460000

[По модулям](README.md) · [Предыдущий том](symbols-1459.md) · [Следующий том](symbols-1461.md)

<a id="sym-1459001"></a>

## UE::Mass::FRelationTypeTraits::FRelationTypeTraits

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 26 · function

```
UE::Mass::FRelationTypeTraits::FRelationTypeTraits(const FRelationTypeTraits & Other,const TNotNull<const UScriptStruct * > NewRelationTagType)
```

AST · строки 26–30

```
27 Инициализирует — : FRelationTypeTraits(Other)
29 Записывает в RelationTagType значение NewRelationTagType
```

<a id="sym-1459002"></a>

## UE::Mass::FRelationTypeTraits::SetDebugInFix

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 32 · function

```
void UE::Mass::FRelationTypeTraits::SetDebugInFix(FString && InFix)
```

AST · строки 32–37

```
34 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
35   Записывает в DebugInFix значение MoveTemp(InFix)
```

<a id="sym-1459003"></a>

## UE::Mass::FRelationTypeTraits::DebugDescribeRelation

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 40 · function

```
FString UE::Mass::FRelationTypeTraits::DebugDescribeRelation(FMassEntityHandle A,FMassEntityHandle B) const
```

AST · строки 40–43

```
42 Возвращает FString::Printf(TEXT("[%s] %s [%s]"), *A.DebugGetDescription(), *DebugInFix, *B.DebugGetDescription())
```

<a id="sym-1459004"></a>

## FMassRelationRoleInstanceHandle::GetRoleEntityHandle

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 50 · function

```
FMassEntityHandle FMassRelationRoleInstanceHandle::GetRoleEntityHandle(const FMassEntityManager & EntityManager) const
```

AST · строки 50–54

```
52 Объявляет — const int32 EntityIndex = GetRoleEntityIndex();
53 Возвращает EntityManager.CreateEntityIndexHandle(EntityIndex)
```

<a id="sym-1459005"></a>

## FMassRelationRoleInstanceHandle::GetRelationEntityHandle

Source/Runtime/MassEntity/Private/MassEntityRelations.cpp, строка 56 · function

```
FMassEntityHandle FMassRelationRoleInstanceHandle::GetRelationEntityHandle(const FMassEntityManager & EntityManager) const
```

AST · строки 56–60

```
58 Объявляет — const int32 EntityIndex = GetRelationEntityIndex();
59 Возвращает EntityManager.CreateEntityIndexHandle(EntityIndex)
```

<a id="sym-1459006"></a>

## UMassEntitySettings::UMassEntitySettings

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 23 · function

```
UMassEntitySettings::UMassEntitySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–36

```
24 Инициализирует — : Super(ObjectInitializer)
26 Цикл — for (int32 i = 0; i < static_cast<int32>(EMassProcessingPhase::MAX); ++i)
28   Записывает в ProcessingPhasesConfig[i].PhaseName значение *UEnum::GetDisplayValueAsText(static_cast<EMassProcessingPhase>(i)).ToString()
31 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(this, &UMassEntitySettings::OnPostEngineInit)
35 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddUObject(this, &UMassEntitySettings::OnModulePackagesUnloaded)
```

<a id="sym-1459007"></a>

## UMassEntitySettings::PostInitProperties

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 38 · function

```
void UMassEntitySettings::PostInitProperties()
```

AST · строки 38–42

```
40 Вызывает Super::PostInitProperties()
41 Записывает в ChunkMemorySize значение UE::Mass::SanitizeChunkMemorySize(ChunkMemorySize)
```

<a id="sym-1459008"></a>

## UMassEntitySettings::BeginDestroy

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 44 · function

```
void UMassEntitySettings::BeginDestroy()
```

AST · строки 44–49

```
46 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
47 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.RemoveAll(this)
48 Вызывает Super::BeginDestroy()
```

<a id="sym-1459009"></a>

## UMassEntitySettings::OnPostEngineInit

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 51 · function

```
void UMassEntitySettings::OnPostEngineInit()
```

AST · строки 51–55

```
53 Записывает в bEngineInitialized значение true
54 Вызывает BuildProcessorListAndPhases()
```

<a id="sym-1459010"></a>

## UMassEntitySettings::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 57 · function

```
void UMassEntitySettings::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

AST · строки 57–86

```
59 Объявляет — const int32 InitialNum = ProcessorCDOs.Num();
61 Вызывает ProcessorCDOs.SetNum(Algo::RemoveIf(ProcessorCDOs, [&Packages](const TObjectPtr<UMassProcessor>& CDO) { return !CDO || Packages.Contains(CDO->GetPackage()); }) )
68 Если (ProcessorCDOs.Num() != InitialNum)
71   Перебор — for (FMassProcessingPhaseConfig& PhaseConfig : ProcessingPhasesConfig)
73     Вызывает PhaseConfig.ProcessorCDOs.Reset()
76   Перебор — for (TObjectPtr<UMassProcessor> ProcessorCDO : ProcessorCDOs)
78     Если (ProcessorCDO->ShouldAutoAddToGlobalList())
80       Вызывает ProcessingPhasesConfig[static_cast<int32>(ProcessorCDO->GetProcessingPhase())].ProcessorCDOs.Add(ProcessorCDO)
84   Вызывает BuildPhases()
```

<a id="sym-1459011"></a>

## UMassEntitySettings::OnModulePackagesUnloaded::__anon08b939150102

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 63 · function

```
UMassEntitySettings::OnModulePackagesUnloaded::__anon08b939150102(const TObjectPtr<UMassProcessor>& CDO)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [&Packages]
64 Возвращает !CDO || Packages.Contains(CDO->GetPackage())
```

<a id="sym-1459012"></a>

## UMassEntitySettings::BuildProcessorListAndPhases

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 88 · function

```
void UMassEntitySettings::BuildProcessorListAndPhases()
```

AST · строки 88–100

```
90 Если (bInitialized == true || bEngineInitialized == false)
92   Завершает вызов без значения
95 Вызывает BuildProcessorList()
96 Вызывает BuildPhases()
97 Записывает в bInitialized значение true
99 Вызывает OnInitializedEvent.Broadcast()
```

<a id="sym-1459013"></a>

## UMassEntitySettings::BuildPhases

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 102 · function

```
void UMassEntitySettings::BuildPhases()
```

AST · строки 102–126

```
104 Ветка препроцессора — #if WITH_EDITOR
105   Если (GIsEditor)
107     Цикл — for (int32 i = 0; i < static_cast<int32>(EMassProcessingPhase::MAX); ++i)
109       Объявляет — FMassProcessingPhaseConfig& PhaseConfig = ProcessingPhasesConfig[i];
110       Записывает в PhaseConfig.PhaseProcessor значение NewObject<UMassCompositeProcessor>(this, PhaseConfig.PhaseGroupClass , *FString::Printf(TEXT("ProcessingPhase_%s"), *PhaseConfig.PhaseName.ToString()))
112       Вызывает PhaseConfig.PhaseProcessor->SetGroupName(PhaseConfig.PhaseName)
113       Вызывает PhaseConfig.PhaseProcessor->SetProcessingPhase(static_cast<EMassProcessingPhase>(i))
114       Объявляет — const FString PhaseDumpDependencyGraphFileName = !DumpDependencyGraphFileName.IsEmpty() ? DumpDependencyGraphFileName + TEXT("_") + PhaseConfig.PhaseName.ToString() : FString();
116       Объявляет — FMassRuntimePipeline TmpPipeline(EProcessorExecutionFlags::All);
117       Вызывает TmpPipeline.CreateFromArray(PhaseConfig.ProcessorCDOs, *PhaseConfig.PhaseProcessor)
118       Вызывает PhaseConfig.PhaseProcessor->SetChildProcessors(TmpPipeline.MoveProcessorsArray())
120       Объявляет — FStringOutputDevice Ar;
121       Вызывает PhaseConfig.PhaseProcessor->DebugOutputDescription(Ar)
122       Записывает в PhaseConfig.Description значение FText::FromString(Ar)
```

<a id="sym-1459014"></a>

## UMassEntitySettings::BuildProcessorList

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 128 · function

```
void UMassEntitySettings::BuildProcessorList()
```

AST с фрагментами · строки 128–172

```
130 Вызывает ProcessorCDOs.Reset()
131 Перебор — for (FMassProcessingPhaseConfig& PhaseConfig : ProcessingPhasesConfig)
133   Вызывает PhaseConfig.ProcessorCDOs.Reset()
136 Объявляет — TArray<UClass*> SubClasses;
137 Вызывает GetDerivedClasses(UMassProcessor::StaticClass(), SubClasses)
139 Цикл — for (int i = SubClasses.Num() - 1; i >= 0; --i)
141   Если (SubClasses[i]->HasAnyClassFlags(CLASS_Abstract))
143     Переходит к следующей итерации — continue;
146   Объявляет — UMassProcessor* ProcessorCDO = GetMutableDefault<UMassProcessor>(SubClasses[i]);
148   Если (ProcessorCDO && SubClasses[i] != UMassCompositeProcessor::StaticClass() #if WITH_EDITOR && ProcessorCDO->ShouldShowUpInSettings() #endif // WITH_EDITOR )
155     Объявляет — const bool bIsDisregardForGC = GUObjectArray.IsDisregardForGC(this);
156     Если (bIsDisregardForGC && !(GUObjectArray.IsDisregardForGC(ProcessorCDO) || ProcessorCDO->HasAnyFlags(RF_MarkAsRootSet)))
158       Вызывает ProcessorCDO->AddToRoot()
161     Вызывает ProcessorCDOs.Add(ProcessorCDO)
162     Если (ProcessorCDO->ShouldAutoAddToGlobalList())
164       Вызывает ProcessingPhasesConfig[static_cast<int32>(ProcessorCDO->GetProcessingPhase())].ProcessorCDOs.Add(ProcessorCDO)
169 Вызывает ProcessorCDOs.Sort([](UMassProcessor& LHS, UMassProcessor& RHS) { return LHS.GetName().Compare(RHS.GetName()) < 0; })
```

<a id="sym-1459015"></a>

## UMassEntitySettings::BuildProcessorList::__anon08b939150202

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 169 · function

```
UMassEntitySettings::BuildProcessorList::__anon08b939150202(UMassProcessor& LHS, UMassProcessor& RHS)
```

Лямбда AST · строки 169–171

```
169 Захват лямбды — []
170 Возвращает LHS.GetName().Compare(RHS.GetName()) < 0
```

<a id="sym-1459016"></a>

## UMassEntitySettings::AddToActiveProcessorsList

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 174 · function

```
void UMassEntitySettings::AddToActiveProcessorsList(TSubclassOf<UMassProcessor> ProcessorClass)
```

AST · строки 174–197

```
176 Если (UMassProcessor* ProcessorCDO = GetMutableDefault<UMassProcessor>(ProcessorClass))
178   Если (ProcessorClass == UMassCompositeProcessor::StaticClass())
180     Вызывает UE_VLOG_UELOG(this, LogMass, Log, TEXT("%s adding MassCompositeProcessor to the global processor list is unsupported"), ANSI_TO_TCHAR(__FUNCTION__))
182   Иначе
182     Если (ProcessorClass->HasAnyClassFlags(CLASS_Abstract))
184       Вызывает UE_VLOG_UELOG(this, LogMass, Log, TEXT("%s unable to add %s due to it being an abstract class"), ANSI_TO_TCHAR(__FUNCTION__), *ProcessorClass->GetName())
186     Иначе
186       Если (ProcessorCDOs.Find(ProcessorCDO) != INDEX_NONE)
188         Вызывает UE_VLOG_UELOG(this, LogMass, Log, TEXT("%s already in global processor list"), *ProcessorCDO->GetName())
190       Иначе
192         Вызывает ensureMsgf(ProcessorCDO->ShouldAutoAddToGlobalList() == false, TEXT("%s missing from the global list while it's already marked to be auto-added"), *ProcessorCDO->GetName())
193         Вызывает ProcessorCDOs.Add(ProcessorCDO)
194         Вызывает ProcessorCDO->SetShouldAutoRegisterWithGlobalList(true)
```

<a id="sym-1459017"></a>

## UMassEntitySettings::GetProcessingPhasesConfig

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 199 · function

```
TConstArrayView<FMassProcessingPhaseConfig> UMassEntitySettings::GetProcessingPhasesConfig()
```

AST · строки 199–203

```
201 Вызывает BuildProcessorListAndPhases()
202 Возвращает MakeArrayView(ProcessingPhasesConfig, static_cast<int32>(EMassProcessingPhase::MAX))
```

<a id="sym-1459018"></a>

## UMassEntitySettings::PostEditChangeProperty

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 206 · function

```
void UMassEntitySettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 206–234

```
208 Объявляет — static const FName ProcessorCDOsName = GET_MEMBER_NAME_CHECKED(UMassEntitySettings, ProcessorCDOs);
209 Объявляет — static const FName ChunkMemorySizeName = GET_MEMBER_NAME_CHECKED(UMassEntitySettings, ChunkMemorySize);
211 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
213 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
216   Завершает вызов без значения
219 Если (PropertyChangedEvent.Property)
221   Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
222   Если (PropName == ProcessorCDOsName)
224     Вызывает BuildProcessorList()
226   Иначе
226     Если (PropName == ChunkMemorySizeName)
228       Записывает в ChunkMemorySize значение UE::Mass::SanitizeChunkMemorySize(ChunkMemorySize)
231   Вызывает BuildPhases()
232   Вызывает OnSettingsChange.Broadcast(PropertyChangedEvent)
```

<a id="sym-1459019"></a>

## UMassEntitySettings::PostEditChangeChainProperty

Source/Runtime/MassEntity/Private/MassEntitySettings.cpp, строка 236 · function

```
void UMassEntitySettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 236–259

```
238 Объявляет — static const FName AutoRegisterName = "bAutoRegisterWithProcessingPhases";
240 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
242 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
243 Объявляет — FProperty* MemberProperty = nullptr;
244 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* LastPropertyNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
245 Цикл с условием — while (LastPropertyNode && LastPropertyNode->GetNextNode())
247   Записывает в LastPropertyNode значение LastPropertyNode->GetNextNode()
250 Если (LastPropertyNode)
252   Записывает в MemberProperty значение LastPropertyNode->GetValue()
255 Если (MemberProperty && MemberProperty->GetFName() == AutoRegisterName)
257   Вызывает BuildProcessorList()
```

<a id="sym-1459020"></a>

## UMassEntitySubsystem::UMassEntitySubsystem

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 45 · function

```
UMassEntitySubsystem::UMassEntitySubsystem()
```

AST · строки 45–49

```
46 Инициализирует — : EntityManager(MakeShareable(new FMassEntityManager(this)))
47 Пустое тело функции.
```

<a id="sym-1459021"></a>

## UMassEntitySubsystem::GetResourceSizeEx

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 51 · function

```
void UMassEntitySubsystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

AST · строки 51–55

```
53 Вызывает Super::GetResourceSizeEx(CumulativeResourceSize)
54 Вызывает EntityManager->GetResourceSizeEx(CumulativeResourceSize)
```

<a id="sym-1459022"></a>

## UMassEntitySubsystem::Initialize

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 57 · function

```
void UMassEntitySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST с фрагментами · строки 57–84

```
59 Вызывает Super::Initialize(Collection)
61 Объявляет — FMassEntityManagerStorageInitParams InitializationParams;
62 Ветка препроцессора — #if WITH_MASS_CONCURRENT_RESERVE
63   Если (UE::Mass::Private::bEnableMassConcurrentReserveRuntime)
65     Вызывает InitializationParams.Emplace<FMassEntityManager_InitParams_Concurrent>( FMassEntityManager_InitParams_Concurrent { .MaxEntityCount = static_cast<uint32>(UE::Mass::Private::ConcurrentReserveMaxEntityCount), .MaxEntitiesPerPage = static_cast<uint32>(UE::Mass::Private::ConcurrentReserveMaxEntitiesPerPage) })
72   Фрагмент с неоднозначным синтаксисом — else
75 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InitializationParams.Emplace<FMassEntityManager_InitParams_SingleThreaded>();
77 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
80 Вызывает EntityManager->Initialize(InitializationParams)
81 Вызывает HandleLateCreation()
83 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(EntityManager.ToSharedRef(), GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UMassEntitySubsystem>())
```

<a id="sym-1459023"></a>

## UMassEntitySubsystem::PostInitialize

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 86 · function

```
void UMassEntitySubsystem::PostInitialize()
```

AST · строки 86–92

```
88 Вызывает Super::PostInitialize()
91 Вызывает EntityManager->PostInitialize()
```

<a id="sym-1459024"></a>

## UMassEntitySubsystem::Deinitialize

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 94 · function

```
void UMassEntitySubsystem::Deinitialize()
```

AST · строки 94–108

```
100 Вызывает EntityManager->FlushCommands()
105 Вызывает EntityManager->Deinitialize()
106 Вызывает EntityManager.Reset()
107 Вызывает Super::Deinitialize()
```

<a id="sym-1459025"></a>

## __anon7bfab8530202

Source/Runtime/MassEntity/Private/MassEntitySubsystem.cpp, строка 119 · function

```
__anon7bfab8530202(const TArray<FString>& Params, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 119–128

```
118 Захват лямбды — []
120 Если (const UMassEntitySubsystem* EntitySubsystem = World ? World->GetSubsystem<UMassEntitySubsystem>() : nullptr)
122   Вызывает EntitySubsystem->GetEntityManager().DebugPrintArchetypes(Ar)
124 Иначе
126   Вызывает Ar.Logf(ELogVerbosity::Error, TEXT("Failed to find Entity Subsystem for world %s"), *GetPathNameSafe(World))
```

<a id="sym-1459026"></a>

## FMassTrace::QueryCreated

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 140 · function

```
void FMassTrace::QueryCreated(const FMassEntityQuery * Query)
```

AST · строки 140–145

```
142 Операция — UE_TRACE_LOG(MassTrace, QueryCreated, MassChannel) << QueryCreated.Cycle(FPlatformTime::Cycles64()) << QueryCreated.QueryID(reinterpret_cast<uint64>(Query))
```

<a id="sym-1459027"></a>

## FMassTrace::QueryDestroyed

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 147 · function

```
void FMassTrace::QueryDestroyed(const FMassEntityQuery * Query)
```

AST · строки 147–152

```
149 Операция — UE_TRACE_LOG(MassTrace, QueryDestroyed, MassChannel) << QueryDestroyed.Cycle(FPlatformTime::Cycles64()) << QueryDestroyed.QueryID(reinterpret_cast<uint64>(Query))
```

<a id="sym-1459028"></a>

## FMassTrace::QueryRegisteredToProcessor

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 154 · function

```
void FMassTrace::QueryRegisteredToProcessor(const FMassEntityQuery * Query,TNotNull<const UMassProcessor * > Processor)
```

AST · строки 154–160

```
156 Операция — UE_TRACE_LOG(MassTrace, QueryRegisteredToProcessor, MassChannel) << QueryRegisteredToProcessor.QueryID(reinterpret_cast<uint64>(Query)) << QueryRegisteredToProcessor.ProcessorID(reinterpret_cast<uint64>(static_cast<const UMassProcessor*>(Processor))) << QueryRegisteredToProcessor.ProcessorName(*Processor->GetProcessorName())
```

<a id="sym-1459029"></a>

## FMassTrace::QueryArchetypeAdded

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 162 · function

```
void FMassTrace::QueryArchetypeAdded(const FMassEntityQuery * Query,const FMassArchetypeHandle & Archetype)
```

AST · строки 162–172

```
164 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
166   Объявляет — uint64 ArchetypeID = reinterpret_cast<uint64>(FMassArchetypeHelper::ArchetypeDataFromHandle(Archetype));
168   Операция — UE_TRACE_LOG(MassTrace, QueryArchetypeAdded, MassChannel) << QueryArchetypeAdded.QueryID(reinterpret_cast<uint64>(Query)) << QueryArchetypeAdded.ArchetypeID(ArchetypeID)
```

<a id="sym-1459030"></a>

## FMassTrace::FScopedQueryForEachTrace::FScopedQueryForEachTrace

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 177 · function

```
FMassTrace::FScopedQueryForEachTrace::FScopedQueryForEachTrace(const FMassEntityQuery * InQuery)
```

Границы Ctags · строки 177–183

```
180 Операция — UE_TRACE_LOG(MassTrace, QueryForEachStarted, MassChannel) << QueryForEachStarted.Cycle(FPlatformTime::Cycles64()) << QueryForEachStarted.QueryID(reinterpret_cast<uint64>(Query))
```

<a id="sym-1459031"></a>

## FMassTrace::FScopedQueryForEachTrace::~FScopedQueryForEachTrace

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 185 · function

```
FMassTrace::FScopedQueryForEachTrace::~FScopedQueryForEachTrace()
```

Границы Ctags · строки 185–193

```
187 Операция — UE_TRACE_LOG(MassTrace, QueryForEachComplete, MassChannel) << QueryForEachComplete.Cycle(FPlatformTime::Cycles64()) << QueryForEachComplete.QueryID(reinterpret_cast<uint64>(Query)) << QueryForEachComplete.ArchetypeCount(ArchetypeCount) << QueryForEachComplete.ChunkCount(ChunkCount) << QueryForEachComplete.EntityCount(EntityCount)
```

<a id="sym-1459032"></a>

## FMassTrace::FScopedQueryForEachTrace::ReportArchetype

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 195 · function

```
void FMassTrace::FScopedQueryForEachTrace::ReportArchetype(const FMassArchetypeData & Archetype)
```

Границы Ctags · строки 195–203

```
197 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
199   Операция — ++ArchetypeCount
200   Обновляет ChunkCount операцией += с Archetype.GetChunkCount()
201   Обновляет EntityCount операцией += с Archetype.GetNumEntities()
```

<a id="sym-1459033"></a>

## FMassTrace::OutputRegisterFragment

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 205 · function

```
void FMassTrace::OutputRegisterFragment(const UScriptStruct * Struct)
```

AST · строки 205–246

```
209 Объявляет — const EFragmentType FragmentType = [](const UScriptStruct* Struct) -> EFragmentType { if (Struct->IsChildOf<FMassSparseFragment>()) { return EFragmentType::Sparse; } if (Struct->IsChildOf<FMassConstSharedFragment>()) { return EFragmentType::ConstSharedFragment; } else if (Struct->IsChildOf<FMassSharedFragment>()) { return EFragmentType::SharedFragment; } else if (Struct->IsChildOf<FMassFragment>()) { return EFragmentType::Fragment; } else if (Struct->IsChildOf<FMassSparseTag>()) { return EFragmentType::SparseTag; } else if (Struct->IsChildOf<FMassTag>()) { return EFragmentType::Tag; } else { return EFragmentType::Unknown; } }(Struct);
241 Операция — UE_TRACE_LOG(MassTrace, RegisterMassFragment, MassChannel) << RegisterMassFragment.FragmentId(reinterpret_cast<uint64>(Struct)) << RegisterMassFragment.FragmentName(*Struct->GetName()) << RegisterMassFragment.FragmentSize(Struct->GetStructureSize()) << RegisterMassFragment.FragmentType(static_cast<uint8>(FragmentType))
```

<a id="sym-1459034"></a>

## FMassTrace::OutputRegisterFragment::__anonc113ce530102

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 210 · function

```
EFragmentType FMassTrace::OutputRegisterFragment::__anonc113ce530102(const UScriptStruct* Struct)
```

Лямбда AST · строки 210–239

```
209 Захват лямбды — []
211 Если (Struct->IsChildOf<FMassSparseFragment>())
213   Возвращает EFragmentType::Sparse
215 Если (Struct->IsChildOf<FMassConstSharedFragment>())
217   Возвращает EFragmentType::ConstSharedFragment
219 Иначе
219   Если (Struct->IsChildOf<FMassSharedFragment>())
221     Возвращает EFragmentType::SharedFragment
223   Иначе
223     Если (Struct->IsChildOf<FMassFragment>())
225       Возвращает EFragmentType::Fragment
227     Иначе
227       Если (Struct->IsChildOf<FMassSparseTag>())
229         Возвращает EFragmentType::SparseTag
231       Иначе
231         Если (Struct->IsChildOf<FMassTag>())
233           Возвращает EFragmentType::Tag
235         Иначе
237           Возвращает EFragmentType::Unknown
```

<a id="sym-1459035"></a>

## FMassTrace::OnPhaseBegin

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 248 · function

```
void FMassTrace::OnPhaseBegin(uint64 PhaseId)
```

AST · строки 248–255

```
250 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
252   Объявляет — const FString EnumName = StaticEnum<EMassProcessingPhase>()->GetNameStringByValue(PhaseId);
253   Вызывает OutputBeginPhaseRegion(*EnumName)
```

<a id="sym-1459036"></a>

## FMassTrace::OnPhaseEnd

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 257 · function

```
void FMassTrace::OnPhaseEnd(uint64 PhaseId)
```

AST · строки 257–264

```
259 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
261   Объявляет — const FString EnumName = StaticEnum<EMassProcessingPhase>()->GetNameStringByValue(PhaseId);
262   Вызывает OutputEndPhaseRegion(*EnumName)
```

<a id="sym-1459037"></a>

## FMassTrace::OutputRegisterArchetype

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 266 · function

```
uint64 FMassTrace::OutputRegisterArchetype(uint64 ArchetypeID,const FMassArchetypeCompositionDescriptor & CompositionDescriptor)
```

AST · строки 266–297

```
268 Объявляет — TArray<uint64> FragmentsScratch;
269 Объявляет — const FMassElementBitSet& AllElements = CompositionDescriptor.GetElementsBitSet();
272 Объявляет — const FMassElementBitSet FragmentsAndTags = AllElements.GetFragmentsAndTags();
273 Объявляет — const FMassElementBitSet SharedFragments = AllElements.GetSharedFragments();
274 Объявляет — const FMassElementBitSet SparseElements = AllElements.GetSparseElements();
276 Вызывает FragmentsScratch.Reserve(FragmentsAndTags.CountStoredTypes() + SharedFragments.CountStoredTypes() + SparseElements.CountStoredTypes())
278 Объявляет — auto RegisterElements = [&FragmentsScratch](const FMassElementBitSet& Elements) { for (auto It = Elements.GetIndexIterator(); It; ++It) { const UScriptStruct* FragmentStruct = Elements.GetTypeAtIndex(*It); OutputRegisterFragment(FragmentStruct); FragmentsScratch.Add(reinterpret_cast<uint64>(FragmentStruct)); } };
288 Вызывает RegisterElements(FragmentsAndTags)
289 Вызывает RegisterElements(SharedFragments)
290 Вызывает RegisterElements(SparseElements)
292 Операция — UE_TRACE_LOG(MassTrace, RegisterMassArchetype, MassChannel) << RegisterMassArchetype.ArchetypeID(ArchetypeID) << RegisterMassArchetype.Fragments(FragmentsScratch.GetData(), FragmentsScratch.Num())
296 Возвращает ArchetypeID
```

<a id="sym-1459038"></a>

## FMassTrace::OutputRegisterArchetype::__anonc113ce530202

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 279 · function

```
FMassTrace::OutputRegisterArchetype::__anonc113ce530202(const FMassElementBitSet& Elements)
```

Лямбда AST · строки 279–286

```
278 Захват лямбды — [&FragmentsScratch]
280 Цикл — for (auto It = Elements.GetIndexIterator(); It; ++It)
282   Объявляет — const UScriptStruct* FragmentStruct = Elements.GetTypeAtIndex(*It);
283   Вызывает OutputRegisterFragment(FragmentStruct)
284   Вызывает FragmentsScratch.Add(reinterpret_cast<uint64>(FragmentStruct))
```

<a id="sym-1459039"></a>

## FMassTrace::RegisterArchetype

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 299 · function

```
uint64 FMassTrace::RegisterArchetype(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 299–309

```
301 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
303   Объявляет — const FMassArchetypeCompositionDescriptor& CompositionDescriptor = FMassDebugger::GetArchetypeComposition(ArchetypeHandle);
304   Объявляет — const uint64 ArchetypeID = FMassDebugger::GetArchetypeTraceID(ArchetypeHandle);
306   Возвращает OutputRegisterArchetype(ArchetypeID, CompositionDescriptor)
308 Возвращает 0
```

<a id="sym-1459040"></a>

## FMassTrace::RegisterArchetype

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 311 · function

```
uint64 FMassTrace::RegisterArchetype(const FMassArchetypeData & Data)
```

AST · строки 311–321

```
313 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
315   Объявляет — const FMassArchetypeCompositionDescriptor& CompositionDescriptor = Data.GetCompositionDescriptor();
316   Объявляет — const uint64 ArchetypeID = FMassDebugger::GetArchetypeTraceID(Data);
318   Возвращает OutputRegisterArchetype(ArchetypeID, CompositionDescriptor)
320 Возвращает 0
```

<a id="sym-1459041"></a>

## FMassTrace::RegisterFragment

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 323 · function

```
void FMassTrace::RegisterFragment(const UScriptStruct * Struct)
```

AST · строки 323–329

```
325 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
327   Вызывает OutputRegisterFragment(Struct)
```

<a id="sym-1459042"></a>

## FMassTrace::EntityCreated

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 331 · function

```
void FMassTrace::EntityCreated(FMassEntityHandle Entity,const FMassArchetypeData & Archetype)
```

AST · строки 331–344

```
333 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
335   Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
336   Объявляет — const uint64 EntityAsU64 = Entity.AsNumber();
337   Объявляет — const uint64 ArchetypeID = FMassDebugger::GetArchetypeTraceID(Archetype);
338   Операция — UE_TRACE_LOG(MassTrace, MassBulkAddEntity, MassChannel) << MassBulkAddEntity.Cycle(Cycle) << MassBulkAddEntity.RecordingTime(UE::Mass::Trace::GMassRecordingTime) << MassBulkAddEntity.Entities(&EntityAsU64, 1) << MassBulkAddEntity.ArchetypeIDs(&ArchetypeID, 1)
```

<a id="sym-1459043"></a>

## FMassTrace::EntityMoved

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 346 · function

```
void FMassTrace::EntityMoved(FMassEntityHandle Entity,const FMassArchetypeData & NewArchetype)
```

AST · строки 346–358

```
348 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
350   Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
351   Объявляет — const uint64 EntityAsU64 = Entity.AsNumber();
352   Операция — UE_TRACE_LOG(MassTrace, MassEntityMoved, MassChannel) << MassEntityMoved.Cycle(Cycle) << MassEntityMoved.RecordingTime(UE::Mass::Trace::GMassRecordingTime) << MassEntityMoved.Entity(EntityAsU64) << MassEntityMoved.NewArchetypeID(FMassDebugger::GetArchetypeTraceID(NewArchetype))
```

<a id="sym-1459044"></a>

## FMassTrace::EntityDestroyed

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 360 · function

```
void FMassTrace::EntityDestroyed(FMassEntityHandle Entity)
```

AST · строки 360–371

```
362 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
364   Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
365   Объявляет — const uint64 EntityAsU64 = Entity.AsNumber();
366   Операция — UE_TRACE_LOG(MassTrace, MassBulkEntityDestroyed, MassChannel) << MassBulkEntityDestroyed.Cycle(Cycle) << MassBulkEntityDestroyed.RecordingTime(UE::Mass::Trace::GMassRecordingTime) << MassBulkEntityDestroyed.Entities(&EntityAsU64, 1)
```

<a id="sym-1459045"></a>

## FMassTrace::EntitiesDestroyed

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 373 · function

```
void FMassTrace::EntitiesDestroyed(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 373–387

```
375 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
377   Объявляет — const uint64 Cycle = FPlatformTime::Cycles64();
379   Объявляет — TConstArrayView<uint64> EntitiesAsU64( reinterpret_cast<const uint64*>(Entities.GetData()), Entities.Num());
382   Операция — UE_TRACE_LOG(MassTrace, MassBulkEntityDestroyed, MassChannel) << MassBulkEntityDestroyed.Cycle(Cycle) << MassBulkEntityDestroyed.RecordingTime(UE::Mass::Trace::GMassRecordingTime) << MassBulkEntityDestroyed.Entities(EntitiesAsU64.GetData(), EntitiesAsU64.Num())
```

<a id="sym-1459046"></a>

## FMassTrace::SetRecordingTime

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 389 · function

```
void FMassTrace::SetRecordingTime(const double InRecordingTime)
```

Выполняет присваивание UE::Mass::Trace::GMassRecordingTime из InRecordingTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 389–392

```
391 Записывает в UE::Mass::Trace::GMassRecordingTime значение InRecordingTime
```

<a id="sym-1459047"></a>

## FMassTrace::OutputBeginPhaseWithID

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 394 · function

```
uint64 FMassTrace::OutputBeginPhaseWithID(const TCHAR * PhaseName)
```

AST · строки 394–406

```
396 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MassChannel))
398   Объявляет — const uint64 PhaseId = FPlatformTime::Cycles64();
399   Операция — UE_TRACE_LOG(MassTrace, MassPhaseBegin, MassChannel) << MassPhaseBegin.Cycle(FPlatformTime::Cycles64()) << MassPhaseBegin.PhaseName(PhaseName) << MassPhaseBegin.PhaseId(PhaseId)
403   Возвращает PhaseId
405 Возвращает 0
```

<a id="sym-1459048"></a>

## FMassTrace::OutputBeginPhaseRegion

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 408 · function

```
void FMassTrace::OutputBeginPhaseRegion(const TCHAR * PhaseName)
```

AST · строки 408–414

```
410 Операция — UE_TRACE_LOG(MassTrace, MassPhaseBegin, MassChannel) << MassPhaseBegin.Cycle(FPlatformTime::Cycles64()) << MassPhaseBegin.PhaseName(PhaseName) << MassPhaseBegin.PhaseId(0)
```

<a id="sym-1459049"></a>

## FMassTrace::OutputEndPhaseRegion

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 416 · function

```
void FMassTrace::OutputEndPhaseRegion(const TCHAR * PhaseName)
```

AST · строки 416–422

```
418 Операция — UE_TRACE_LOG(MassTrace, MassPhaseEnd, MassChannel) << MassPhaseEnd.Cycle(FPlatformTime::Cycles64()) << MassPhaseEnd.PhaseName(PhaseName) << MassPhaseEnd.PhaseId(0)
```

<a id="sym-1459050"></a>

## FMassTrace::OutputEndPhaseRegion

Source/Runtime/MassEntity/Private/MassEntityTrace.cpp, строка 424 · function

```
void FMassTrace::OutputEndPhaseRegion(uint64 PhaseId)
```

AST · строки 424–429

```
426 Операция — UE_TRACE_LOG(MassTrace, MassPhaseEnd, MassChannel) << MassPhaseEnd.Cycle(FPlatformTime::Cycles64()) << MassPhaseEnd.PhaseId(PhaseId)
```

<a id="sym-1459051"></a>

## DEFINE_STAT

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_Mass_Total)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1459052"></a>

## LexToString

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 12 · function

```
FString LexToString(const EMassObservedOperationFlags Value)
```

AST · строки 12–35

```
14 Выбор ветви — switch (Value)
16   Ветка EMassObservedOperationFlags::None
17     Возвращает ("None")
18   Ветка EMassObservedOperationFlags::AddElement
19     Возвращает ("AddElement")
20   Ветка EMassObservedOperationFlags::RemoveElement
21     Возвращает ("RemoveElement")
22   Ветка EMassObservedOperationFlags::CreateEntity
23     Возвращает ("CreateEntity")
24   Ветка EMassObservedOperationFlags::DestroyEntity
25     Возвращает ("DestroyEntity")
26   Ветка EMassObservedOperationFlags::Add
27     Возвращает ("AddElement | CreateEntity")
28   Ветка EMassObservedOperationFlags::Remove
29     Возвращает ("RemoveElement | DestroyEntity")
30   Ветка EMassObservedOperationFlags::All
31     Возвращает ("Add | Remove")
32   Ветка default
33     Возвращает "UNDEFINED"
```

<a id="sym-1459053"></a>

## FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 40 · function

```
FMassArchetypeCompositionDescriptor::FMassArchetypeCompositionDescriptor(const FMassArchetypeHandle & ArchetypeHandle)
```

AST · строки 40–44

```
42 Объявляет — FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
43 Записывает в *this значение ArchetypeData.GetCompositionDescriptor()
```

<a id="sym-1459054"></a>

## FMassArchetypeCompositionDescriptor::CountStoredTypes

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 47 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS int32 FMassArchetypeCompositionDescriptor::CountStoredTypes() const
```

Возвращает результат ElementsBitSet.CountStoredTypes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ElementsBitSet.CountStoredTypes()
```

<a id="sym-1459055"></a>

## FMassArchetypeCompositionDescriptor::DebugOutputDescription

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 52 · function

```
void FMassArchetypeCompositionDescriptor::DebugOutputDescription(FOutputDevice & Ar) const
```

AST · строки 52–69

```
54 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
55   Если (ElementsBitSet.IsEmpty())
57     Вызывает Ar.Logf(TEXT("Empty"))
58     Завершает вызов без значения
61   Объявляет — const bool bAutoLineEnd = Ar.GetAutoEmitLineTerminator();
62   Вызывает Ar.SetAutoEmitLineTerminator(false)
64   Вызывает Ar.Logf(TEXT("Elements:\n"))
65   Вызывает ElementsBitSet.DebugGetStringDesc(Ar)
67   Вызывает Ar.SetAutoEmitLineTerminator(bAutoLineEnd)
```

<a id="sym-1459056"></a>

## FMassArchetypeSharedFragmentValues::CreateCombined

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 75 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMassArchetypeSharedFragmentValues FMassArchetypeSharedFragmentValues::CreateCombined(const FMassArchetypeSharedFragmentValues & Original,const FMassElementBitSet & NewSharedElementComposition,const FMassArchetypeSharedFragmentValues * SharedFragmentValuesModification)
```

AST · строки 75–102

```
78 Объявляет — FMassArchetypeSharedFragmentValues NewSharedValues = Original;
79 Если (SharedFragmentValuesModification)
81   Вызывает NewSharedValues.Append(*SharedFragmentValuesModification)
85 Объявляет — auto RemovePredicate = [&NewSharedElementComposition](const FConstSharedStruct& SharedStruct) { return SharedStruct.GetScriptStruct() == nullptr || NewSharedElementComposition.Contains(SharedStruct.GetScriptStruct()) == false; };
91 Вызывает NewSharedValues.SharedFragments.RemoveAllSwap(RemovePredicate)
92 Вызывает NewSharedValues.ConstSharedFragments.RemoveAllSwap(RemovePredicate)
93 Записывает в NewSharedValues.StoredElementsBitSet значение NewSharedElementComposition
98 Вызывает NewSharedValues.DirtyHashCache()
100 Вызывает NewSharedValues.Sort()
101 Возвращает NewSharedValues
```

<a id="sym-1459057"></a>

## FMassArchetypeSharedFragmentValues::CreateCombined::__anonbf31d8190102

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 86 · function

```
FMassArchetypeSharedFragmentValues::CreateCombined::__anonbf31d8190102(const FConstSharedStruct& SharedStruct)
```

Лямбда AST · строки 86–89

```
85 Захват лямбды — [&NewSharedElementComposition]
87 Возвращает SharedStruct.GetScriptStruct() == nullptr || NewSharedElementComposition.Contains(SharedStruct.GetScriptStruct()) == false
```

<a id="sym-1459058"></a>

## FMassArchetypeSharedFragmentValues::Add_GetRef

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 104 · function

```
FConstSharedStruct FMassArchetypeSharedFragmentValues::Add_GetRef(const FConstSharedStruct & Fragment)
```

AST · строки 104–122

```
106 Вызывает check(Fragment.IsValid())
107 Объявляет — const UScriptStruct* StructType = Fragment.GetScriptStruct();
108 Если (ContainsType(StructType))
110   Объявляет — FConstSharedStruct ExistingConstSharedStruct = GetConstSharedFragmentStruct(StructType);
111   Вызывает ensureMsgf(false, TEXT("Shared Fragment of type %s already added to FMassArchetypeSharedFragmentValues%s") , *GetNameSafe(StructType) , ExistingConstSharedStruct.IsValid() ? TEXT("") : TEXT(" as NON-CONST shared struct"))
114   Возвращает ExistingConstSharedStruct
117 Вызывает check(StructType)
118 Вызывает StoredElementsBitSet.Add(StructType)
119 Объявляет — FConstSharedStruct& StructInstance = ConstSharedFragments.Add_GetRef(Fragment);
120 Вызывает DirtyHashCache()
121 Возвращает StructInstance
```

<a id="sym-1459059"></a>

## FMassArchetypeSharedFragmentValues::Add_GetRef

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 124 · function

```
FSharedStruct FMassArchetypeSharedFragmentValues::Add_GetRef(const FSharedStruct & Fragment)
```

AST · строки 124–142

```
126 Вызывает check(Fragment.IsValid())
127 Объявляет — const UScriptStruct* StructType = Fragment.GetScriptStruct();
128 Если (ContainsType(StructType))
130   Объявляет — FSharedStruct ExistingSharedStruct = GetSharedFragmentStruct(StructType);
131   Вызывает ensureMsgf(false, TEXT("Shared Fragment of type %s already added to FMassArchetypeSharedFragmentValues%s") , *GetNameSafe(StructType) , ExistingSharedStruct.IsValid() ? TEXT("") : TEXT(" as CONST shared struct"))
134   Возвращает ExistingSharedStruct
137 Вызывает check(StructType)
138 Вызывает StoredElementsBitSet.Add(StructType)
139 Объявляет — FSharedStruct& StructInstance = SharedFragments.Add_GetRef(Fragment);
140 Вызывает DirtyHashCache()
141 Возвращает StructInstance
```

<a id="sym-1459060"></a>

## FMassArchetypeSharedFragmentValues::CalculateHash

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 144 · function

```
uint32 FMassArchetypeSharedFragmentValues::CalculateHash() const
```

AST · строки 144–164

```
146 Если (!testableEnsureMsgf(bSorted, TEXT("Expecting the containers to be sorted for the hash calculation to be consistent")))
148   Возвращает 0
152 Объявляет — uint32 Hash = 0;
153 Перебор — for (const FConstSharedStruct& Fragment : ConstSharedFragments)
155   Записывает в Hash значение PointerHash(Fragment.GetMemory(), Hash)
158 Перебор — for (const FSharedStruct& Fragment : SharedFragments)
160   Записывает в Hash значение PointerHash(Fragment.GetMemory(), Hash)
163 Возвращает Hash
```

<a id="sym-1459061"></a>

## UE::Mass::Private::CountInvalid

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 169 · function

```
int32 UE::Mass::Private::CountInvalid(const TArray<TSharedStruct> & View)
```

AST · строки 169–178

```
171 Объявляет — int32 Count = 0;
172 Перебор — for (const TSharedStruct& SharedStruct : View)
174   Объявляет — const UScriptStruct* StructType = SharedStruct.GetScriptStruct();
175   Обновляет Count операцией += с StructType ? 0 : 1
177 Возвращает Count
```

<a id="sym-1459062"></a>

## UE::Mass::Private::ArraysHaveSameContents

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 182 · function

```
bool UE::Mass::Private::ArraysHaveSameContents(const TArray<TSharedStruct> & ViewA,const TArray<TSharedStruct> & ViewB)
```

AST · строки 182–220

```
184 Если (bSkipNulls)
186   Объявляет — const int32 NullstCountA = CountInvalid(ViewA);
187   Объявляет — const int32 NullstCountB = CountInvalid(ViewB);
188   Если (ViewA.Num() - NullstCountA != ViewB.Num() - NullstCountB)
190     Возвращает false
193 Иначе
193   Если (ViewA.Num() != ViewB.Num())
195     Возвращает false
198 Перебор — for (const TSharedStruct& SharedStruct : ViewA)
200   Объявляет — const UScriptStruct* StructType = SharedStruct.GetScriptStruct();
201   Если (bSkipNulls)
203     Если (StructType == nullptr)
205       Переходит к следующей итерации — continue;
208   Объявляет — const int32 FragmentIndex = ViewB.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
209   Если (FragmentIndex == INDEX_NONE)
211     Возвращает false
213   Если (ViewB[FragmentIndex].CompareStructValues(SharedStruct) == false)
215     Возвращает false
219 Возвращает true
```

<a id="sym-1459063"></a>

## FMassArchetypeSharedFragmentValues::HasSameValues

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 223 · function

```
bool FMassArchetypeSharedFragmentValues::HasSameValues(const FMassArchetypeSharedFragmentValues & Other) const
```

AST · строки 223–232

```
225 Если (StoredElementsBitSet.IsEquivalent(Other.StoredElementsBitSet) == false)
227   Возвращает false
230 Возвращает UE::Mass::Private::ArraysHaveSameContents(SharedFragments, Other.GetSharedFragments()) && UE::Mass::Private::ArraysHaveSameContents(ConstSharedFragments, Other.GetConstSharedFragments())
```

<a id="sym-1459064"></a>

## FMassArchetypeSharedFragmentValues::Append

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 234 · function

```
int32 FMassArchetypeSharedFragmentValues::Append(const FMassArchetypeSharedFragmentValues & Other)
```

AST · строки 234–279

```
236 Объявляет — int32 AddedOrModifiedCount = 0;
238 Перебор — for (const FSharedStruct& SharedStruct : Other.GetSharedFragments())
240   Объявляет — const UScriptStruct* StructType = SharedStruct.GetScriptStruct();
241   Вызывает check(StructType)
242   Если (StoredElementsBitSet.Contains(StructType))
244     Объявляет — const int32 FragmentIndex = SharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
245     Вызывает checkf(FragmentIndex != INDEX_NONE, TEXT("Mismatch between shared fragment bitset and stored values"))
246     Записывает в SharedFragments[FragmentIndex] значение SharedStruct
247     Операция — ++AddedOrModifiedCount
249   Иначе
251     Вызывает SharedFragments.Add(SharedStruct)
252     Операция — ++AddedOrModifiedCount
256 Перебор — for (const FConstSharedStruct& SharedStruct : Other.GetConstSharedFragments())
258   Объявляет — const UScriptStruct* StructType = SharedStruct.GetScriptStruct();
259   Вызывает check(StructType)
260   Если (StoredElementsBitSet.Contains(StructType))
262     Объявляет — const int32 FragmentIndex = ConstSharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
263     Вызывает checkf(FragmentIndex != INDEX_NONE, TEXT("Mismatch between const shared fragment bitset and stored values"))
264     Записывает в ConstSharedFragments[FragmentIndex] значение SharedStruct
265     Операция — ++AddedOrModifiedCount
267   Иначе
269     Вызывает ConstSharedFragments.Add(SharedStruct)
270     Операция — ++AddedOrModifiedCount
274 Обновляет StoredElementsBitSet операцией += с Other.StoredElementsBitSet
276 Вызывает DirtyHashCache()
278 Возвращает AddedOrModifiedCount
```

<a id="sym-1459065"></a>

## FMassArchetypeSharedFragmentValues::Remove

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 281 · function

```
int32 FMassArchetypeSharedFragmentValues::Remove(const FMassElementBitSet & ElementBitSet)
```

AST · строки 281–319

```
283 Объявляет — int32 RemovedCount = 0;
284 Объявляет — FMassElementBitSet CommonFragments = (StoredElementsBitSet & ElementBitSet);
285 Объявляет — FMassConstSharedFragmentBitSet::FIndexIterator It = CommonFragments.GetIndexIterator();
286 Цикл с условием — while(It)
288   Объявляет — const UScriptStruct* StructType = CommonFragments.GetTypeAtIndex(*It);
289   Вызывает check(StructType)
291   Объявляет — const int32 RegularFragmentIndex = SharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
292   Если (RegularFragmentIndex != INDEX_NONE)
294     Вызывает SharedFragments[RegularFragmentIndex].Reset()
295     Операция — ++RemovedCount
297   Иначе
299     Объявляет — const int32 ConstRegularFragmentIndex = ConstSharedFragments.IndexOfByPredicate(FStructTypeEqualOperator(StructType));
300     Если (ConstRegularFragmentIndex != INDEX_NONE)
302       Вызывает ConstSharedFragments[ConstRegularFragmentIndex].Reset()
303       Операция — ++RemovedCount
307   Операция — ++It
310 Если (RemovedCount)
312   Вызывает ConstSharedFragments.RemoveAllSwap([](const FConstSharedStruct& SharedStruct) { return !SharedStruct.IsValid(); })
313   Вызывает SharedFragments.RemoveAllSwap([](const FConstSharedStruct& SharedStruct) { return !SharedStruct.IsValid(); })
315   Обновляет StoredElementsBitSet операцией -= с CommonFragments
316   Вызывает DirtyHashCache()
318 Возвращает RemovedCount
```

<a id="sym-1459066"></a>

## FMassArchetypeSharedFragmentValues::Remove::__anonbf31d8190202

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 312 · function

```
FMassArchetypeSharedFragmentValues::Remove::__anonbf31d8190202(const FConstSharedStruct& SharedStruct)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает !SharedStruct.IsValid()
```

<a id="sym-1459067"></a>

## FMassArchetypeSharedFragmentValues::Remove::__anonbf31d8190302

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 313 · function

```
FMassArchetypeSharedFragmentValues::Remove::__anonbf31d8190302(const FConstSharedStruct& SharedStruct)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — []
313 Возвращает !SharedStruct.IsValid()
```

<a id="sym-1459068"></a>

## FMassGenericPayloadView::SwapElementsToEnd

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 324 · function

```
void FMassGenericPayloadView::SwapElementsToEnd(const int32 StartIndex,int32 NumToMove)
```

AST · строки 324–355

```
326 Вызывает check(StartIndex >= 0 && NumToMove >= 0)
328 Если (UNLIKELY(NumToMove <= 0 || StartIndex < 0))
330   Завершает вызов без значения
333 Объявляет — TArray<uint8, TInlineAllocator<16>> MovedElements;
335 Перебор — for (FStructArrayView& StructArrayView : Content)
337   Вызывает check((StartIndex + NumToMove) <= StructArrayView.Num())
338   Если (StartIndex + NumToMove >= StructArrayView.Num() - 1)
341     Переходит к следующей итерации — continue;
344   Объявляет — uint8* ViewData = static_cast<uint8*>(StructArrayView.GetData());
345   Объявляет — const uint32 ElementSize = StructArrayView.GetTypeSize();
346   Объявляет — const uint32 MovedStartOffset = StartIndex * ElementSize;
347   Объявляет — const uint32 MovedSize = NumToMove * ElementSize;
348   Объявляет — const uint32 MoveOffset = (StructArrayView.Num() - (StartIndex + NumToMove)) * ElementSize;
350   Вызывает MovedElements.Reset()
351   Вызывает MovedElements.Append(ViewData + MovedStartOffset, MovedSize)
352   Вызывает FMemory::Memmove(ViewData + MovedStartOffset, ViewData + MovedStartOffset + MovedSize, MoveOffset)
353   Вызывает FMemory::Memcpy(ViewData + MovedStartOffset + MoveOffset, MovedElements.GetData(), MovedSize)
```

<a id="sym-1459069"></a>

## FMassArchetypeCreationParams::FMassArchetypeCreationParams

Source/Runtime/MassEntity/Private/MassEntityTypes.cpp, строка 360 · function

```
FMassArchetypeCreationParams::FMassArchetypeCreationParams(const FMassArchetypeData & Archetype)
```

AST · строки 360–363

```
361 Инициализирует — : ChunkMemorySize(static_cast<int32>(Archetype.GetChunkAllocSize()))
362 Пустое тело функции.
```

<a id="sym-1459070"></a>

## UE::Mass::Utils::GetProcessorExecutionFlagsForWorld

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 16 · function

```
EProcessorExecutionFlags UE::Mass::Utils::GetProcessorExecutionFlagsForWorld(const UWorld & World)
```

AST · строки 16–39

```
18 Ветка препроцессора — #if WITH_EDITOR
19   Если (World.IsEditorWorld() && !World.IsGameWorld())
21     Возвращает EProcessorExecutionFlags::EditorWorld
25 Выбор ветви — switch (const ENetMode NetMode = World.GetNetMode())
27   Ветка NM_ListenServer
28     Возвращает EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Server
29   Ветка NM_DedicatedServer
30     Возвращает EProcessorExecutionFlags::Server
31   Ветка NM_Client
32     Возвращает EProcessorExecutionFlags::Client
33   Ветка NM_Standalone
34     Возвращает EProcessorExecutionFlags::Standalone
35   Ветка default
36     Вызывает checkf(false, TEXT("Unsupported ENetMode type (%i) found while determining MASS processor execution flags."), NetMode)
37     Возвращает EProcessorExecutionFlags::None
```

<a id="sym-1459071"></a>

## UE::Mass::Utils::DetermineProcessorExecutionFlags

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 41 · function

```
EProcessorExecutionFlags UE::Mass::Utils::DetermineProcessorExecutionFlags(const UWorld * World,EProcessorExecutionFlags ExecutionFlagsOverride)
```

AST · строки 41–59

```
43 Если (ExecutionFlagsOverride != EProcessorExecutionFlags::None)
45   Возвращает ExecutionFlagsOverride
47 Если (World)
49   Возвращает GetProcessorExecutionFlagsForWorld(*World)
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (GEditor)
55     Возвращает EProcessorExecutionFlags::Editor
58 Возвращает EProcessorExecutionFlags::All
```

<a id="sym-1459072"></a>

## UE::Mass::Utils::DetermineProcessorSupportedTickTypes

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 61 · function

```
uint8 UE::Mass::Utils::DetermineProcessorSupportedTickTypes(const UWorld * World)
```

AST · строки 61–70

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (World != nullptr && GetProcessorExecutionFlagsForWorld(*World) == EProcessorExecutionFlags::EditorWorld)
66     Возвращает MAX_uint8
69 Возвращает (1 << LEVELTICK_All) | (1 << LEVELTICK_TimeOnly)
```

<a id="sym-1459073"></a>

## UE::Mass::Utils::CreateEntityCollections

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 72 · function

```
void UE::Mass::Utils::CreateEntityCollections(const FMassEntityManager & EntityManager,const TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeEntityCollection::EDuplicatesHandling DuplicatesHandling,TArray<FMassArchetypeEntityCollection> & OutEntityCollections)
```

AST · строки 72–126

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass_CreateSparseChunks")
78 Объявляет — int32 EntityIndex = 0;
79 Цикл — for (; EntityIndex < Entities.Num(); ++EntityIndex)
81   Если (EntityManager.IsEntityValid(Entities[EntityIndex]))
83     Выходит из ближайшего цикла или switch — break;
87 Если (EntityIndex >= Entities.Num())
90   Завершает вызов без значения
93 Объявляет — FMassArchetypeHandle Archetype = EntityManager.GetArchetypeForEntityUnsafe(Entities[EntityIndex]);
94 Если (Entities.Num() - EntityIndex == 1)
97   Вызывает OutEntityCollections.Add(FMassArchetypeEntityCollection(Archetype, Entities[EntityIndex]))
98   Завершает вызов без значения
101 Объявляет — TMap<const FMassArchetypeHandle, TArray<FMassEntityHandle>> ArchetypeToEntities;
103 Объявляет — TArray<FMassEntityHandle>* PerArchetypeEntities = &ArchetypeToEntities.Add(Archetype);
104 Вызывает PerArchetypeEntities->Add(Entities[EntityIndex++])
106 Цикл — for (; EntityIndex < Entities.Num(); ++EntityIndex)
108   Объявляет — const FMassEntityHandle& Entity = Entities[EntityIndex];
109   Если (EntityManager.IsEntityValid(Entity))
111     Объявляет — FMassArchetypeHandle LocalArchetype = EntityManager.GetArchetypeForEntityUnsafe(Entity);
112     Если (Archetype != LocalArchetype)
114       Записывает в Archetype значение LocalArchetype
115       Записывает в PerArchetypeEntities значение &ArchetypeToEntities.FindOrAdd(Archetype)
118     Вызывает PerArchetypeEntities->Add(Entity)
122 Перебор — for (auto& Pair : ArchetypeToEntities)
124   Вызывает OutEntityCollections.Add(FMassArchetypeEntityCollection(Pair.Key, Pair.Value, DuplicatesHandling))
```

<a id="sym-1459074"></a>

## UE::Mass::Utils::GetEntityManager

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 128 · function

```
FMassEntityManager * UE::Mass::Utils::GetEntityManager(const UObject * WorldContextObject)
```

AST · строки 128–133

```
130 Возвращает WorldContextObject ? GetEntityManager(WorldContextObject->GetWorld()) : nullptr
```

<a id="sym-1459075"></a>

## UE::Mass::Utils::GetEntityManager

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 135 · function

```
FMassEntityManager * UE::Mass::Utils::GetEntityManager(const UWorld * World)
```

AST · строки 135–141

```
137 Объявляет — UMassEntitySubsystem* EntityManager = UWorld::GetSubsystem<UMassEntitySubsystem>(World);
138 Возвращает EntityManager ? &EntityManager->GetMutableEntityManager() : nullptr
```

<a id="sym-1459076"></a>

## UE::Mass::Utils::GetEntityManagerChecked

Source/Runtime/MassEntity/Private/MassEntityUtils.cpp, строка 143 · function

```
FMassEntityManager & UE::Mass::Utils::GetEntityManagerChecked(const UWorld & World)
```

Границы Ctags · строки 143–148

```
145 Объявляет — UMassEntitySubsystem* EntityManager = UWorld::GetSubsystem<UMassEntitySubsystem>(&World);
146 Вызывает check(EntityManager)
147 Возвращает EntityManager->GetMutableEntityManager()
```

<a id="sym-1459077"></a>

## FMassEntityView::FMassEntityView

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 14 · function

```
FMassEntityView::FMassEntityView(const FMassArchetypeHandle & ArchetypeHandle,FMassEntityHandle InEntity)
```

AST · строки 14–19

```
16 Записывает в Entity значение InEntity
17 Записывает в Archetype значение &FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle)
18 Записывает в EntityDataHandle значение Archetype->MakeEntityHandle(Entity)
```

<a id="sym-1459078"></a>

## FMassEntityView::FMassEntityView

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 21 · function

```
FMassEntityView::FMassEntityView(const FMassEntityManager & EntityManager,FMassEntityHandle InEntity)
```

AST · строки 21–27

```
23 Записывает в Entity значение InEntity
24 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(Entity);
25 Записывает в Archetype значение &FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle)
26 Записывает в EntityDataHandle значение Archetype->MakeEntityHandle(Entity)
```

<a id="sym-1459079"></a>

## FMassEntityView::TryMakeView

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 29 · function

```
FMassEntityView FMassEntityView::TryMakeView(const FMassEntityManager & EntityManager,FMassEntityHandle InEntity)
```

AST · строки 29–33

```
31 Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(InEntity);
32 Возвращает ArchetypeHandle.IsValid() ? FMassEntityView(ArchetypeHandle, InEntity) : FMassEntityView()
```

<a id="sym-1459080"></a>

## FMassEntityView::GetFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 35 · function

```
void * FMassEntityView::GetFragmentPtr(const UScriptStruct & FragmentType) const
```

AST · строки 35–49

```
37 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
39 Если (testableEnsureMsgf(Archetype, TEXT("%hs: Trying to access fragments while no archetype set"), __FUNCTION__))
41   Вызывает CA_ASSUME(Archetype)
42   Если (const int32* FragmentIndex = Archetype->GetFragmentIndex(&FragmentType))
45     Возвращает Archetype->GetFragmentData(*FragmentIndex, EntityDataHandle)
48 Возвращает nullptr
```

<a id="sym-1459081"></a>

## FMassEntityView::GetFragmentPtrChecked

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 51 · function

```
void * FMassEntityView::GetFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

AST · строки 51–62

```
53 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
55 Если (testableEnsureMsgf(Archetype, TEXT("%hs: Trying to access fragments while no archetype set"), __FUNCTION__))
57   Вызывает CA_ASSUME(Archetype)
58   Объявляет — const int32 FragmentIndex = Archetype->GetFragmentIndexChecked(&FragmentType);
59   Возвращает Archetype->GetFragmentData(FragmentIndex, EntityDataHandle)
61 Возвращает nullptr
```

<a id="sym-1459082"></a>

## FMassEntityView::GetSparseFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 64 · function

```
FStructView FMassEntityView::GetSparseFragmentPtr(const TNotNull<const UScriptStruct * > FragmentType)
```

AST · строки 64–74

```
66 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
68 Если (testableEnsureMsgf(Archetype, TEXT("%hs: Trying to access sparse fragments while no archetype set"), __FUNCTION__))
70   Вызывает CA_ASSUME(Archetype)
71   Возвращает Archetype->GetMutableSparseElementDataForEntity(FragmentType, Entity)
73 Возвращает {}
```

<a id="sym-1459083"></a>

## FMassEntityView::GetSparseFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 76 · function

```
FConstStructView FMassEntityView::GetSparseFragmentPtr(const TNotNull<const UScriptStruct * > FragmentType) const
```

AST · строки 76–86

```
78 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
80 Если (testableEnsureMsgf(Archetype, TEXT("%hs: Trying to access sparse fragments while no archetype set"), __FUNCTION__))
82   Вызывает CA_ASSUME(Archetype)
83   Возвращает Archetype->GetSparseElementDataForEntity(FragmentType, Entity)
85 Возвращает {}
```

<a id="sym-1459084"></a>

## FMassEntityView::GetConstSharedFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 88 · function

```
const void * FMassEntityView::GetConstSharedFragmentPtr(const UScriptStruct & FragmentType) const
```

AST · строки 88–92

```
90 Объявляет — const FConstSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(&FragmentType));
91 Возвращает (SharedFragment != nullptr) ? SharedFragment->GetMemory() : nullptr
```

<a id="sym-1459085"></a>

## FMassEntityView::GetConstSharedFragmentPtrChecked

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 94 · function

```
const void * FMassEntityView::GetConstSharedFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

AST · строки 94–99

```
96 Объявляет — const FConstSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetConstSharedFragments().FindByPredicate(FStructTypeEqualOperator(&FragmentType));
97 Вызывает check(SharedFragment != nullptr)
98 Возвращает SharedFragment->GetMemory()
```

<a id="sym-1459086"></a>

## FMassEntityView::GetSharedFragmentPtr

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 101 · function

```
void * FMassEntityView::GetSharedFragmentPtr(const UScriptStruct & FragmentType) const
```

AST · строки 101–105

```
103 Объявляет — const FSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetSharedFragments().FindByPredicate(FStructTypeEqualOperator(&FragmentType));
104 Возвращает (SharedFragment != nullptr) ? SharedFragment->GetMemory() : nullptr
```

<a id="sym-1459087"></a>

## FMassEntityView::GetSharedFragmentPtrChecked

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 107 · function

```
void * FMassEntityView::GetSharedFragmentPtrChecked(const UScriptStruct & FragmentType) const
```

AST · строки 107–112

```
109 Объявляет — const FSharedStruct* SharedFragment = Archetype->GetSharedFragmentValues(Entity).GetSharedFragments().FindByPredicate(FStructTypeEqualOperator(&FragmentType));
110 Вызывает check(SharedFragment != nullptr)
111 Возвращает SharedFragment->GetMemory()
```

<a id="sym-1459088"></a>

## FMassEntityView::HasTag

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 114 · function

```
bool FMassEntityView::HasTag(TNotNull<const UScriptStruct * > TagType) const
```

AST · строки 114–118

```
116 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
117 Возвращает Archetype && (UE::Mass::IsSparse(TagType) ? Archetype->HasSparseElementForEntity(TagType, EntityDataHandle) : Archetype->HasTagType(TagType))
```

<a id="sym-1459089"></a>

## FMassEntityView::HasFragment

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 120 · function

```
bool FMassEntityView::HasFragment(TNotNull<const UScriptStruct * > FragmentType) const
```

AST · строки 120–124

```
122 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
123 Возвращает Archetype && (UE::Mass::IsSparse(FragmentType) ? Archetype->HasSparseElementForEntity(FragmentType, EntityDataHandle) : Archetype->HasFragmentType(FragmentType))
```

<a id="sym-1459090"></a>

## FMassEntityView::HasElement

Source/Runtime/MassEntity/Private/MassEntityView.cpp, строка 126 · function

```
bool FMassEntityView::HasElement(TNotNull<const UScriptStruct * > ElementType,const UE::Mass::EIncludeSparseElements IncludeSparseElements) const
```

AST · строки 126–132

```
128 Вызывает checkSlow(EntityDataHandle.IsValid(Archetype))
129 Возвращает Archetype && (Archetype->HasElement(ElementType) || (IncludeSparseElements == UE::Mass::EIncludeSparseElements::Yes && Archetype->HasSparseElementForEntity(ElementType, EntityDataHandle)))
```

<a id="sym-1459091"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 17 · function

```
FMassExecutionContext::FMassExecutionContext(FMassEntityManager & InEntityManager,const float InDeltaTimeSeconds,const bool bInFlushDeferredCommands)
```

AST · строки 17–23

```
18 Инициализирует — : SubsystemAccessPtr(MakeUnique<FMassSubsystemAccess>(&InEntityManager)) , DeltaTimeSeconds(InDeltaTimeSeconds) , EntityManager(InEntityManager.AsShared()) , bFlushDeferredCommands(bInFlushDeferredCommands)
22 Пустое тело функции.
```

<a id="sym-1459092"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 25 · function

```
FMassExecutionContext::FMassExecutionContext(const FMassExecutionContext & Other)
```

AST · строки 25–31

```
26 Инициализирует — : EntityManager(Other.EntityManager)
30 Записывает в *this значение Other
```

<a id="sym-1459093"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 33 · function

```
FMassExecutionContext::FMassExecutionContext(const FMassExecutionContext & Other,FMassEntityQuery & Query,const TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

AST · строки 33–39

```
34 Инициализирует — : FMassExecutionContext(Other)
36 Вызывает ensureMsgf(Other.QueriesStack.Last().Query == &Query, TEXT("Creating a single-query execution context but the Query doesn't match the source context."))
37 Вызывает QueriesStack.Add(Other.QueriesStack.Last())
38 Вызывает SetDeferredCommandBuffer(InCommandBuffer)
```

<a id="sym-1459094"></a>

## FMassExecutionContext::operator =

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 48 · function

```
FMassExecutionContext & FMassExecutionContext::operator =(const FMassExecutionContext & Other)
```

Границы Ctags · строки 48–87

```
50 Если (this != &Other)
52   Записывает в LinkedEntityView значение Other.LinkedEntityView
53   Записывает в CachedIndirectEntityView значение Other.CachedIndirectEntityView
54   Записывает в SubsystemAccessPtr значение MakeUnique<FMassSubsystemAccess>(*Other.SubsystemAccessPtr)
55   Записывает в DeferredCommandBuffer значение Other.DeferredCommandBuffer
56   Записывает в EntityListView значение Other.EntityListView
57   Записывает в EntityCollection значение Other.EntityCollection
58   Записывает в AuxData значение Other.AuxData
59   Записывает в DeltaTimeSeconds значение Other.DeltaTimeSeconds
60   Записывает в CurrentArchetypeCompositionBitSet значение Other.CurrentArchetypeCompositionBitSet
61   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
62     Записывает в DebugColor значение Other.DebugColor
64   Записывает в EntityManager значение Other.EntityManager
69   Записывает в IteratorSerialNumberGenerator значение Other.IteratorSerialNumberGenerator
70   Записывает в ExecutionType значение Other.ExecutionType
71   Записывает в bFlushDeferredCommands значение Other.bFlushDeferredCommands
72   Записывает в bHasSparseRequirements значение Other.bHasSparseRequirements
73   Записывает в ArchetypeDataPtr значение Other.ArchetypeDataPtr
74   Записывает в ChunkEntityIndex значение Other.ChunkEntityIndex
75   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
76     Записывает в DebugExecutionDescription значение Other.DebugExecutionDescription
77     Записывает в DebugProcessor значение Other.DebugProcessor
79   Записывает в ActiveEntityCreationRequirements значение Other.ActiveEntityCreationRequirements
80   Записывает в FragmentViews значение Other.FragmentViews
81   Записывает в ChunkFragmentViews значение Other.ChunkFragmentViews
82   Записывает в ConstSharedFragmentViews значение Other.ConstSharedFragmentViews
83   Записывает в SharedFragmentViews значение Other.SharedFragmentViews
84   Записывает в RequestedSparseElementsAccess значение Other.RequestedSparseElementsAccess
86 Возвращает *this
```

<a id="sym-1459095"></a>

## FMassExecutionContext::FMassExecutionContext

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 89 · prototype

```
FMassExecutionContext::FMassExecutionContext(FMassExecutionContext && Other)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459096"></a>

## FMassExecutionContext::~FMassExecutionContext

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 91 · function

```
FMassExecutionContext::~FMassExecutionContext()
```

AST · строки 91–94

```
93 Вызывает ensureMsgf(QueriesStack.Num() == 0, TEXT("Destroying a FMassExecutionContext instance while not all queries have been popped is unexpected."))
```

<a id="sym-1459097"></a>

## FMassExecutionContext::FlushDeferred

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 96 · function

```
void FMassExecutionContext::FlushDeferred()
```

AST · строки 96–102

```
98 Если (bFlushDeferredCommands && DeferredCommandBuffer)
100   Вызывает EntityManager->FlushCommands(DeferredCommandBuffer)
```

<a id="sym-1459098"></a>

## FMassExecutionContext::ClearExecutionData

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 104 · function

```
void FMassExecutionContext::ClearExecutionData()
```

AST · строки 104–119

```
106 Вызывает FragmentViews.Reset()
107 Вызывает ChunkFragmentViews.Reset()
108 Вызывает ConstSharedFragmentViews.Reset()
109 Вызывает SharedFragmentViews.Reset()
110 Вызывает RequestedSparseElementsAccess.Reset()
111 Вызывает CurrentArchetypeCompositionBitSet.Reset()
112 Записывает в EntityListView значение {}
113 Записывает в ChunkEntityIndex значение {}
114 Записывает в ArchetypeDataPtr значение nullptr
115 Записывает в bHasSparseRequirements значение false
116 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
117   Записывает в DebugColor значение FColor()
```

<a id="sym-1459099"></a>

## FMassExecutionContext::SetCurrentArchetype

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 121 · function

```
void FMassExecutionContext::SetCurrentArchetype(FMassArchetypeData & Archetype)
```

AST · строки 121–125

```
123 Записывает в CurrentArchetypeCompositionBitSet значение Archetype.GetCompositionBitSet()
124 Записывает в ArchetypeDataPtr значение &Archetype
```

<a id="sym-1459100"></a>

## FMassExecutionContext::CacheSubsystemRequirements

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 127 · function

```
bool FMassExecutionContext::CacheSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

Возвращает результат SubsystemAccessPtr->CacheSubsystemRequirements с аргументами SubsystemRequirements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает SubsystemAccessPtr->CacheSubsystemRequirements(SubsystemRequirements)
```

<a id="sym-1459101"></a>

## FMassExecutionContext::SetEntityCollection

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 132 · function

```
void FMassExecutionContext::SetEntityCollection(const FMassArchetypeEntityCollection & InEntityCollection)
```

AST · строки 132–136

```
134 Вызывает check(EntityCollection.IsEmpty())
135 Записывает в EntityCollection значение InEntityCollection
```

<a id="sym-1459102"></a>

## FMassExecutionContext::SetEntityCollection

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 138 · function

```
void FMassExecutionContext::SetEntityCollection(FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 138–143

```
140 Вызывает check(EntityCollection.IsEmpty())
141 Вызывает check(InEntityCollection.IsUpToDate())
142 Записывает в EntityCollection значение MoveTemp(InEntityCollection)
```

<a id="sym-1459103"></a>

## FMassExecutionContext::SetFragmentRequirements

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 145 · function

```
void FMassExecutionContext::SetFragmentRequirements(const FMassFragmentRequirements & FragmentRequirements)
```

AST · строки 145–191

```
147 Вызывает FragmentViews.Reset()
148 Перебор — for (const FMassFragmentRequirementDescription& Requirement : FragmentRequirements.GetFragmentRequirements())
150   Если (Requirement.RequiresBinding())
152     Вызывает FragmentViews.Emplace(Requirement)
156 Вызывает ChunkFragmentViews.Reset()
157 Перебор — for (const FMassFragmentRequirementDescription& Requirement : FragmentRequirements.GetChunkFragmentRequirements())
159   Если (Requirement.RequiresBinding())
161     Вызывает ChunkFragmentViews.Emplace(Requirement)
165 Вызывает ConstSharedFragmentViews.Reset()
166 Перебор — for (const FMassFragmentRequirementDescription& Requirement : FragmentRequirements.GetConstSharedFragmentRequirements())
168   Если (Requirement.RequiresBinding())
170     Вызывает ConstSharedFragmentViews.Emplace(Requirement)
174 Вызывает SharedFragmentViews.Reset()
175 Перебор — for (const FMassFragmentRequirementDescription& Requirement : FragmentRequirements.GetSharedFragmentRequirements())
177   Если (Requirement.RequiresBinding())
179     Вызывает SharedFragmentViews.Emplace(Requirement)
183 Вызывает RequestedSparseElementsAccess.Reset()
184 Записывает в bHasSparseRequirements значение FragmentRequirements.HasSparseRequirements()
185 Если (bHasSparseRequirements)
187   Записывает в RequestedSparseElementsAccess значение FragmentRequirements.GetRequiredAllSparseElements() + FragmentRequirements.GetRequiredAnySparseElements() + FragmentRequirements.GetRequiredOptionalSparseElements()
```

<a id="sym-1459104"></a>

## FMassExecutionContext::GetWorld

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 193 · function

```
UWorld * FMassExecutionContext::GetWorld() const
```

Возвращает результат EntityManager->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает EntityManager->GetWorld()
```

<a id="sym-1459105"></a>

## FMassExecutionContext::BindLinkedEntity

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 198 · function

```
void FMassExecutionContext::BindLinkedEntity()
```

AST · строки 198–218

```
200 Вызывает check(QueriesStack.Num())
201 Если (QueriesStack.Last().Query->HasLinkedEntityRequirements())
204   Перебор — for (FConstSharedFragmentView& SharedFragmentView : ConstSharedFragmentViews)
206     Объявляет — const UScriptStruct* ScriptStruct = SharedFragmentView.FragmentView.GetScriptStruct();
207     Если (ScriptStruct && ScriptStruct->IsChildOf(FMassEntityLinkFragment::StaticStruct()))
209       Объявляет — const FMassEntityLinkFragment& IndirectEntityFragment = UE::StructUtils::GetStructRef<FMassEntityLinkFragment>(ScriptStruct, SharedFragmentView.FragmentView.GetMemory());
212       Вызывает BindLinkedEntity(IndirectEntityFragment)
213       Выходит из ближайшего цикла или switch — break;
216   Вызывает checkf(LinkedEntityView.IsSet(), TEXT("Linked Entity access requirement specified but no const shared LinkedEntityFragment required"))
```

<a id="sym-1459106"></a>

## FMassExecutionContext::BindLinkedEntity

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 220 · function

```
void FMassExecutionContext::BindLinkedEntity(const FMassEntityLinkFragment & EntityLinkFragment)
```

AST · строки 220–233

```
222 Вызывает check(QueriesStack.Num())
223 Вызывает checkfSlow( ConstSharedFragmentViews.ContainsByPredicate( [&EntityLinkFragment](const FConstSharedFragmentView& Element) { const void* ElemMem = Element.FragmentView.GetMemory(); return ElemMem == static_cast<const void*>(&EntityLinkFragment); }) , TEXT("EntityLinkFragment must be included in the const shared fragments of the current query"))
232 Записывает в LinkedEntityView значение FMassEntityView(EntityManager.Get(), EntityLinkFragment.LinkedEntityHandle)
```

<a id="sym-1459107"></a>

## FMassExecutionContext::BindLinkedEntity::__anon9039e0800102

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 226 · function

```
FMassExecutionContext::BindLinkedEntity::__anon9039e0800102(const FConstSharedFragmentView& Element)
```

Лямбда AST · строки 226–229

```
225 Захват лямбды — [&EntityLinkFragment]
227 Объявляет — const void* ElemMem = Element.FragmentView.GetMemory();
228 Возвращает ElemMem == static_cast<const void*>(&EntityLinkFragment)
```

<a id="sym-1459108"></a>

## FMassExecutionContext::PushQuery

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 235 · function

```
void FMassExecutionContext::PushQuery(FMassEntityQuery & InQuery)
```

AST · строки 235–275

```
237 Объявляет — FQueryTransientRuntime& RuntimeData = QueriesStack.Add_GetRef({&InQuery});
238 Вызывает GetSubsystemRequirementBits(RuntimeData.ConstSubsystemsBitSet, RuntimeData.MutableSubsystemsBitSet)
240 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
242   Объявляет — FMassEntityManager& EntityManagerRef = GetEntityManagerChecked();
244   Записывает в RuntimeData.bCheckProcessorBreaks значение FMassDebugger::HasAnyProcessorBreakpoints(EntityManagerRef, DebugGetProcessor())
246   Если (UNLIKELY(FMassDebugger::HasAnyFragmentWriteBreakpoints(EntityManagerRef)))
248     Объявляет — auto CheckFragmentRequirement = [&RuntimeData, &EntityManagerRef](TConstArrayView<FMassFragmentRequirementDescription> Requirements) -> void { for (const FMassFragmentRequirementDescription& Req : Requirements) { if (Req.AccessMode == EMassFragmentAccess::ReadWrite && FMassDebugger::HasAnyFragmentWriteBreakpoints(EntityManagerRef, Req.StructType)) { if (ensureMsgf(RuntimeData.BreakFragmentsCount < FQueryTransientRuntime::MaxFragmentBreakpointCount, TEXT("Fragment write breakpoint count limit exceeded for this query."))) { RuntimeData.FragmentTypesToBreakOn[RuntimeData.BreakFragmentsCount++] = Req.StructType; } } } };
265     Вызывает CheckFragmentRequirement(InQuery.GetFragmentRequirements())
266     Вызывает CheckFragmentRequirement(InQuery.GetChunkFragmentRequirements())
267     Вызывает CheckFragmentRequirement(InQuery.GetSharedFragmentRequirements())
271 Записывает в RuntimeData.PreviousEntityCreationRequirements значение ActiveEntityCreationRequirements
272 Записывает в ActiveEntityCreationRequirements значение &InQuery.GetEntityCreationRequirements()
274 Записывает в RuntimeData.IteratorSerialNumber значение ++IteratorSerialNumberGenerator
```

<a id="sym-1459109"></a>

## FMassExecutionContext::PushQuery::__anon9039e0800202

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 249 · function

```
void FMassExecutionContext::PushQuery::__anon9039e0800202(TConstArrayView<FMassFragmentRequirementDescription> Requirements)
```

Лямбда AST · строки 249–262

```
248 Захват лямбды — [&RuntimeData, &EntityManagerRef]
250 Перебор — for (const FMassFragmentRequirementDescription& Req : Requirements)
252   Если (Req.AccessMode == EMassFragmentAccess::ReadWrite && FMassDebugger::HasAnyFragmentWriteBreakpoints(EntityManagerRef, Req.StructType))
255     Если (ensureMsgf(RuntimeData.BreakFragmentsCount < FQueryTransientRuntime::MaxFragmentBreakpointCount, TEXT("Fragment write breakpoint count limit exceeded for this query.")))
258       Записывает в RuntimeData.FragmentTypesToBreakOn[RuntimeData.BreakFragmentsCount++] значение Req.StructType
```

<a id="sym-1459110"></a>

## FMassExecutionContext::PopQuery

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 277 · function

```
void FMassExecutionContext::PopQuery(const FMassEntityQuery & InQuery)
```

AST · строки 277–287

```
279 Объявляет — const FQueryTransientRuntime& RuntimeData = QueriesStack.Last();
280 Вызывает checkf(&InQuery == RuntimeData.Query, TEXT("Queries are stored in a stack and as such it requires elements to be added in LIFO order"))
282 Вызывает SetSubsystemRequirementBits(RuntimeData.ConstSubsystemsBitSet, RuntimeData.MutableSubsystemsBitSet)
284 Записывает в ActiveEntityCreationRequirements значение RuntimeData.PreviousEntityCreationRequirements
286 Вызывает QueriesStack.RemoveAt(QueriesStack.Num() - 1, EAllowShrinking::No)
```

<a id="sym-1459111"></a>

## FMassExecutionContext::CreateEntityIterator

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 289 · function

```
FMassExecutionContext::FEntityIterator FMassExecutionContext::CreateEntityIterator()
```

AST · строки 289–297

```
291 Если (!testableEnsureMsgf(QueriesStack.Num(), TEXT("Attempting to create an Entity Iterator when no entity query is being executed.")))
293   Возвращает FEntityIterator(*this)
296 Возвращает FEntityIterator(*this, QueriesStack.Last())
```

<a id="sym-1459112"></a>

## FMassExecutionContext::CreateSparseEntityIterator

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 299 · function

```
FMassExecutionContext::FSparseEntityIterator FMassExecutionContext::CreateSparseEntityIterator()
```

AST · строки 299–305

```
301 Вызывает testableCheckfReturn(QueriesStack.Num() , return {} , TEXT("Attempting to create a Sparse Entity Iterator when no entity query is being executed."))
304 Возвращает FSparseEntityIterator(FEntityIterator(*this, QueriesStack.Last()))
```

<a id="sym-1459113"></a>

## FMassExecutionContext::CreateEntity

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 307 · function

```
FMassEntityHandle FMassExecutionContext::CreateEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedValues)
```

AST · строки 307–319

```
310 Вызывает checkf(ActiveEntityCreationRequirements != nullptr, TEXT("Attempting to create an entity without declaring FMassEntityCreationRequirements"))
311 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
313   Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
314   Вызывает checkf(ActiveEntityCreationRequirements->Contains(ArchetypeData.GetCompositionBitSet()), TEXT("Declared FMassEntityCreationRequirements do not allow creating entities of the requested archetype"))
316 Объявляет — FMassEntityHandle EntityHandle = EntityManager->CreateEntityAsyncUnsafe(ArchetypeHandle, SharedValues);
318 Возвращает EntityHandle
```

<a id="sym-1459114"></a>

## FMassExecutionContext::BuildEntity

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 321 · function

```
void FMassExecutionContext::BuildEntity(const FMassArchetypeHandle & ArchetypeHandle,const FMassEntityHandle & EntityHandle,const FMassArchetypeSharedFragmentValues & SharedValues)
```

AST · строки 321–329

```
323 Вызывает checkf(ActiveEntityCreationRequirements != nullptr, TEXT("Attempting to create an entity without declaring EntityCreationRequirements"))
324 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
325   Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
326   Вызывает checkf(ActiveEntityCreationRequirements->Contains(ArchetypeData.GetCompositionBitSet()), TEXT("Declared FMassEntityCreationRequirements do not allow creating entities of the requested archetype"))
328 Вызывает EntityManager->BuildEntityAsyncUnsafe(ArchetypeHandle, EntityHandle, SharedValues)
```

<a id="sym-1459115"></a>

## FMassExecutionContext::BatchCreateEntities

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 331 · function

```
void FMassExecutionContext::BatchCreateEntities(const FMassArchetypeHandle & ArchetypeHandle,const FMassArchetypeSharedFragmentValues & SharedFragmentValues,const int32 Count,TArray<FMassEntityHandle> & InOutEntities)
```

AST · строки 331–341

```
334 Вызывает checkf(ActiveEntityCreationRequirements != nullptr, TEXT("Attempting to create an entity without declaring FMassEntityCreationRequirements"))
335 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
336   Объявляет — const FMassArchetypeData& ArchetypeData = FMassArchetypeHelper::ArchetypeDataFromHandleChecked(ArchetypeHandle);
337   Вызывает checkf(ActiveEntityCreationRequirements->Contains(ArchetypeData.GetCompositionBitSet()), TEXT("Declared FMassEntityCreationRequirements do not allow creating entities of the requested archetype"))
340 Вызывает EntityManager->BatchCreateEntitiesAsyncUnsafe(ArchetypeHandle, SharedFragmentValues, Count, InOutEntities)
```

<a id="sym-1459116"></a>

## FMassExecutionContext::GetDummyInstance

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 343 · function

```
FMassExecutionContext & FMassExecutionContext::GetDummyInstance()
```

Границы Ctags · строки 343–347

```
345 Объявляет — static FMassExecutionContext DummyContext(*TSharedRef<FMassEntityManager>(MakeShareable(new FMassEntityManager())));
346 Возвращает DummyContext
```

<a id="sym-1459117"></a>

## FMassExecutionContext::SetCurrentChunk

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 349 · function

```
bool FMassExecutionContext::SetCurrentChunk(const int32 ChunkIndex,const FMassArchetypeChunk & Chunk)
```

AST · строки 349–358

```
351 Если (bHasSparseRequirements == false || ExecuteSparseChunkFilterImpl(Chunk))
353   Записывает в ChunkEntityIndex значение FMassEntityInChunkDataHandle(Chunk.GetRawMemory(), 0, ChunkIndex, Chunk.GetSerialModificationNumber())
354   Возвращает true
356 Записывает в ChunkEntityIndex значение {}
357 Возвращает false
```

<a id="sym-1459118"></a>

## FMassExecutionContext::GetSparseElementInternal

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 360 · function

```
FStructView FMassExecutionContext::GetSparseElementInternal(TNotNull<const UScriptStruct * > ElementType,const FMassEntityHandle EntityHandle) const
```

Возвращает результат EntityManager->GetMutableSparseElementDataForEntity с аргументами ElementType, EntityHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает EntityManager->GetMutableSparseElementDataForEntity(ElementType, EntityHandle)
```

<a id="sym-1459119"></a>

## FMassExecutionContext::HasSparseElement

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 365 · function

```
bool FMassExecutionContext::HasSparseElement(TNotNull<const UScriptStruct * > ElementType,const FEntityIterator & EntityIterator) const
```

AST · строки 365–368

```
367 Возвращает ArchetypeDataPtr && ArchetypeDataPtr->HasSparseElementForEntity(ElementType, EntityListView[EntityIterator])
```

<a id="sym-1459120"></a>

## FMassExecutionContext::ExecuteSparseElementsFilterImpl

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 370 · function

```
bool FMassExecutionContext::ExecuteSparseElementsFilterImpl(const FSparseEntityIterator & EntityIt) const
```

AST · строки 370–379

```
373 Вызывает checkSlow(ArchetypeDataPtr)
374 Объявляет — const FMassEntityInChunkDataHandle EntityInChunkHandle(ChunkEntityIndex, EntityIt);
375 Возвращает ArchetypeDataPtr->DoesEntityMatchSparseComposition(EntityInChunkHandle , QueriesStack.Last().Query->GetRequiredAllSparseElements() , QueriesStack.Last().Query->GetRequiredAnySparseElements() , QueriesStack.Last().Query->GetRequiredNoneSparseElements())
```

<a id="sym-1459121"></a>

## FMassExecutionContext::ExecuteSparseChunkFilterImpl

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 381 · function

```
bool FMassExecutionContext::ExecuteSparseChunkFilterImpl(const FMassArchetypeChunk & Chunk) const
```

AST · строки 381–384

```
383 Возвращает Chunk.DoesMatchComposition(QueriesStack.Last().Query->GetRequiredAllSparseElements(), QueriesStack.Last().Query->GetRequiredAnySparseElements())
```

<a id="sym-1459122"></a>

## FMassExecutionContext::FQueryTransientRuntime::GetDummyInstance

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 389 · function

```
FMassExecutionContext::FQueryTransientRuntime & FMassExecutionContext::FQueryTransientRuntime::GetDummyInstance()
```

Границы Ctags · строки 389–394

```
391 Объявляет — static FMassEntityQuery DummyQuery;
392 Объявляет — static FQueryTransientRuntime DummyInstance = { &DummyQuery };
393 Возвращает DummyInstance
```

<a id="sym-1459123"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 399 · function

```
FMassExecutionContext::FEntityIterator::FEntityIterator()
```

Границы Ctags · строки 399–404

```
402 Пустое тело функции.
```

<a id="sym-1459124"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 406 · function

```
FMassExecutionContext::FEntityIterator::FEntityIterator(FMassExecutionContext & InExecutionContext)
```

Границы Ctags · строки 406–411

```
409 Пустое тело функции.
```

<a id="sym-1459125"></a>

## FMassExecutionContext::FEntityIterator::FEntityIterator

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 413 · function

```
FMassExecutionContext::FEntityIterator::FEntityIterator(FMassExecutionContext & InExecutionContext,FQueryTransientRuntime & InQueryRuntime)
```

Границы Ctags с фрагментами · строки 413–420

```
419 Вызывает this->operator++()
```

<a id="sym-1459126"></a>

## FMassExecutionContext::FEntityIterator::TestBreakpoints

Source/Runtime/MassEntity/Private/MassExecutionContext.cpp, строка 425 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void FMassExecutionContext::FEntityIterator::TestBreakpoints()
```

Границы Ctags · строки 425–476

```
427 Объявляет — FMassEntityManager& EntityManagerRef = ExecutionContext.GetEntityManagerChecked();
428 Объявляет — FMassEntityHandle Entity = ExecutionContext.GetEntity(EntityIndex);
429 Если (QueryRuntime.bCheckProcessorBreaks)
431   Если (UE::Mass::Debug::FBreakpointHandle BreakHandle = FMassDebugger::ShouldProcessorBreak(EntityManagerRef, ExecutionContext.DebugGetProcessor(), Entity))
433     Объявляет — bool bDisableThisBreakpoint = false;
441     Вызывает UE_DEBUG_BREAK()
443     Если (bDisableThisBreakpoint)
445       Вызывает FMassDebugger::SetBreakpointEnabled(BreakHandle, false)
449     Завершает вызов без значения
453 Перебор — for (const UScriptStruct* Fragment : QueryRuntime.FragmentTypesToBreakOn)
455   Если (UE::Mass::Debug::FBreakpointHandle BreakHandle = FMassDebugger::ShouldBreakOnFragmentWrite(EntityManagerRef, Fragment, Entity))
457     Объявляет — bool bDisableThisBreakpoint = false;
465     Вызывает UE_DEBUG_BREAK()
467     Если (bDisableThisBreakpoint)
469       Вызывает FMassDebugger::SetBreakpointEnabled(BreakHandle, false)
473     Завершает вызов без значения
```

<a id="sym-1459127"></a>

## UE::Mass::Executor::ExecuteProcessors

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 14 · function

```
void UE::Mass::Executor::ExecuteProcessors(FMassEntityManager & EntityManager,TArrayView<UMassProcessor * const> Processors,FMassExecutionContext & ExecutionContext)
```

AST · строки 14–23

```
16 Перебор — for (UMassProcessor* Proc : Processors)
18   Если (LIKELY(Proc->IsActive()))
20     Вызывает Proc->CallExecute(EntityManager, ExecutionContext)
```

<a id="sym-1459128"></a>

## UE::Mass::Executor::Run

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 25 · function

```
void UE::Mass::Executor::Run(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext)
```

AST с фрагментами · строки 25–35

```
27 Если (!ensure(ProcessingContext.GetDeltaSeconds() >= 0.f) || !ensure(RuntimePipeline.GetProcessors().Find(nullptr) == INDEX_NONE))
30   Завершает вызов без значения
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassExecutor Run Pipeline")
34 Вызывает RunProcessorsView(RuntimePipeline.GetMutableProcessors(), ProcessingContext)
```

<a id="sym-1459129"></a>

## UE::Mass::Executor::RunSparseEntities

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 37 · function

```
void UE::Mass::Executor::RunSparseEntities(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,FMassArchetypeHandle Archetype,TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 37–50

```
39 Если (!ensure(RuntimePipeline.GetProcessors().Find(nullptr) == INDEX_NONE) || RuntimePipeline.Num() == 0 || !ensureMsgf(Archetype.IsValid(), TEXT("The Archetype passed in to UE::Mass::Executor::RunSparseEntities is invalid")))
43   Завершает вызов без значения
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassExecutor RunSparseEntities")
48 Объявляет — const FMassArchetypeEntityCollection EntityCollection(Archetype, Entities, FMassArchetypeEntityCollection::NoDuplicates);
49 Вызывает RunProcessorsView(RuntimePipeline.GetMutableProcessors(), ProcessingContext, MakeArrayView(&EntityCollection, 1))
```

<a id="sym-1459130"></a>

## UE::Mass::Executor::RunWithCollection

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 52 · function

```
void UE::Mass::Executor::RunWithCollection(FMassRuntimePipeline & RuntimePipeline,FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection)
```

AST · строки 52–64

```
54 Если (!ensure(RuntimePipeline.GetProcessors().Find(nullptr) == INDEX_NONE) || RuntimePipeline.Num() == 0 || !ensureMsgf(EntityCollection.GetArchetype().IsValid(), TEXT("The Archetype of EntityCollection passed in to UE::Mass::Executor::RunWithCollection is invalid")))
58   Завершает вызов без значения
61 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassExecutor RunWithCollection")
63 Вызывает RunProcessorsView(RuntimePipeline.GetMutableProcessors(), ProcessingContext, MakeArrayView(&EntityCollection, 1))
```

<a id="sym-1459131"></a>

## UE::Mass::Executor::Run

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 66 · function

```
void UE::Mass::Executor::Run(UMassProcessor & Processor,FProcessingContext & ProcessingContext)
```

AST с фрагментами · строки 66–77

```
68 Если (!ensure(ProcessingContext.GetDeltaSeconds() >= 0.f))
70   Завершает вызов без значения
73 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassExecutor Run")
75 Объявляет — UMassProcessor* ProcPtr = &Processor;
76 Вызывает RunProcessorsView(MakeArrayView(&ProcPtr, 1), ProcessingContext)
```

<a id="sym-1459132"></a>

## UE::Mass::Executor::RunProcessorsView

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 79 · function

```
void UE::Mass::Executor::RunProcessorsView(TArrayView<UMassProcessor * const> Processors,FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

AST · строки 79–108

```
81 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
82   Если (Processors.Find(nullptr) != INDEX_NONE)
84     Вызывает UE_LOGF(LogMass, Error, "%ls input Processors contains nullptr. Bailing out.", ANSI_TO_TCHAR(__FUNCTION__))
85     Завершает вызов без значения
89 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassExecutor_RunProcessorsView)
91 Объявляет — FMassExecutionContext& ExecutionContext = ProcessingContext.GetExecutionContext();
92 Объявляет — FMassEntityManager& EntityManager = *ProcessingContext.GetEntityManager();
93 Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = EntityManager.NewProcessingScope();
95 Если (EntityCollections.Num() == 0)
97   Вызывает ExecuteProcessors(EntityManager, Processors, ExecutionContext)
99 Иначе
101   Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
103     Вызывает ExecutionContext.SetEntityCollection(Collection)
104     Вызывает ExecuteProcessors(EntityManager, Processors, ExecutionContext)
105     Вызывает ExecutionContext.ClearEntityCollection()
```

<a id="sym-1459133"></a>

## UE::Mass::Executor::FMassExecutorDoneTask::FMassExecutorDoneTask

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 112 · function

```
UE::Mass::Executor::FMassExecutorDoneTask::FMassExecutorDoneTask(FMassExecutionContext && InExecutionContext,TFunction<void ()> InOnDoneNotification,TFunction<void ()> InOnPreCommandFlushNotification,const FString & InDebugName,ENamedThreads::Type InDesiredThread)
```

AST · строки 112–119

```
113 Инициализирует — : ExecutionContext(InExecutionContext) , OnDoneNotification(InOnDoneNotification) , OnPreCommandFlushNotification(InOnPreCommandFlushNotification) , DebugName(InDebugName) , DesiredThread(InDesiredThread)
118 Пустое тело функции.
```

<a id="sym-1459134"></a>

## UE::Mass::Executor::FMassExecutorDoneTask::GetStatId

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 120 · function

```
TStatId UE::Mass::Executor::FMassExecutorDoneTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMassExecutorDoneTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMassExecutorDoneTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1459135"></a>

## UE::Mass::Executor::FMassExecutorDoneTask::GetDesiredThread

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 125 · function

```
ENamedThreads::Type UE::Mass::Executor::FMassExecutorDoneTask::GetDesiredThread()
```

AST · строки 125–128

```
127 Возвращает DesiredThread
```

<a id="sym-1459136"></a>

## UE::Mass::Executor::FMassExecutorDoneTask::GetSubsequentsMode

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 130 · function

```
ESubsequentsMode::Type UE::Mass::Executor::FMassExecutorDoneTask::GetSubsequentsMode()
```

AST · строки 130–133

```
132 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1459137"></a>

## UE::Mass::Executor::FMassExecutorDoneTask::DoTask

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 134 · function

```
void UE::Mass::Executor::FMassExecutorDoneTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 134–156

```
136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Flush Deferred Commands Parallel")
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_Total)
139 Объявляет — FMassEntityManager& EntityManagerRef = ExecutionContext.GetEntityManagerChecked();
141 Если (&ExecutionContext.Defer() != &EntityManagerRef.Defer())
143   Вызывает ExecutionContext.Defer().MoveAppend(EntityManagerRef.Defer())
146 Вызывает UE_LOGF(LogMass, VeryVerbose, "MassExecutor %ls tasks DONE", *DebugName)
148 Если (OnPreCommandFlushNotification)
150   Вызывает OnPreCommandFlushNotification()
153 Вызывает ExecutionContext.SetFlushDeferredCommands(true)
154 Вызывает ExecutionContext.FlushDeferred()
155 Вызывает OnDoneNotification()
```

<a id="sym-1459138"></a>

## UE::Mass::Executor::FMassExecutorDispatchTask::FMassExecutorDispatchTask

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 167 · function

```
UE::Mass::Executor::FMassExecutorDispatchTask::FMassExecutorDispatchTask(const FMassExecutionContext & InExecutionContext,const TSharedPtr<FMassEntityManager> & InEntityManager,UMassProcessor & InProcessor,TFunction<void ()> InOnDoneNotification,TFunction<void ()> InOnPreCommandFlushNotification,const FString & InDebugName,ENamedThreads::Type InDesiredEndTaskThread)
```

AST · строки 167–177

```
169 Инициализирует — : ExecutionContext(InExecutionContext) , OnDoneNotification(InOnDoneNotification) , OnPreCommandFlushNotification(InOnPreCommandFlushNotification) , DebugName(InDebugName) , EntityManager(InEntityManager) , Processor(InProcessor) , DesiredEndTaskThread(InDesiredEndTaskThread)
176 Пустое тело функции.
```

<a id="sym-1459139"></a>

## UE::Mass::Executor::FMassExecutorDispatchTask::GetStatId

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 178 · function

```
TStatId UE::Mass::Executor::FMassExecutorDispatchTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMassExecutorDispatchTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMassExecutorDispatchTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1459140"></a>

## UE::Mass::Executor::FMassExecutorDispatchTask::GetDesiredThread

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 183 · function

```
ENamedThreads::Type UE::Mass::Executor::FMassExecutorDispatchTask::GetDesiredThread()
```

AST · строки 183–186

```
185 Возвращает ENamedThreads::AnyHiPriThreadHiPriTask
```

<a id="sym-1459141"></a>

## UE::Mass::Executor::FMassExecutorDispatchTask::GetSubsequentsMode

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 187 · function

```
ESubsequentsMode::Type UE::Mass::Executor::FMassExecutorDispatchTask::GetSubsequentsMode()
```

AST · строки 187–190

```
189 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1459142"></a>

## UE::Mass::Executor::FMassExecutorDispatchTask::DoTask

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 191 · function

```
void UE::Mass::Executor::FMassExecutorDispatchTask::DoTask(ENamedThreads::Type,const FGraphEventRef & MyCompletionGraphEvent)
```

AST с фрагментами · строки 191–209

```
193 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Dispatch Processors Async")
194 Объявляет — FGraphEventRef CompletionEvent;
195 Объявляет — FMassExecutionContext ExecutionContextThread = ExecutionContext;
196 Записывает в CompletionEvent значение Processor.DispatchProcessorTasks(EntityManager, ExecutionContextThread, {})
197 Если (CompletionEvent.IsValid())
199   Объявляет — const FGraphEventArray Prerequisites = { CompletionEvent };
201   Записывает в CompletionEvent значение TGraphTask<FMassExecutorDoneTask>::CreateTask(&Prerequisites) .ConstructAndDispatchWhenReady(MoveTemp(ExecutionContextThread), OnDoneNotification, OnPreCommandFlushNotification, Processor.GetName(), DesiredEndTaskThread)
205 Если (CompletionEvent.IsValid())
207   Вызывает MyCompletionGraphEvent->DontCompleteUntil(CompletionEvent)
```

<a id="sym-1459143"></a>

## UE::Mass::Executor::TriggerParallelTasks

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 220 · function

```
FGraphEventRef UE::Mass::Executor::TriggerParallelTasks(UMassProcessor & Processor,FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread,TFunction<void ()> OnPreCommandFlushNotification)
```

AST с фрагментами · строки 220–239

```
222 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassExecutor_RunParallel)
224 Объявляет — TSharedPtr<FMassEntityManager> EntityManager = ProcessingContext.EntityManager;
228 Объявляет — FMassExecutionContext ExecutionContext = MoveTemp(ProcessingContext).GetExecutionContext();
230 Объявляет — FGraphEventRef DispatchEvent;
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Dispatch Processors")
233 Объявляет — FGraphEventArray Prerequisites;
234 Записывает в DispatchEvent значение TGraphTask<FMassExecutorDispatchTask>::CreateTask(&Prerequisites) .ConstructAndDispatchWhenReady(ExecutionContext, EntityManager, Processor, OnDoneNotification, OnPreCommandFlushNotification, Processor.GetName(), CurrentThread)
238 Возвращает DispatchEvent
```

<a id="sym-1459144"></a>

## UE::Mass::Executor::TriggerParallelTasks

Source/Runtime/MassEntity/Private/MassExecutor.cpp, строка 244 · function

```
FGraphEventRef UE::Mass::Executor::TriggerParallelTasks(UMassProcessor & Processor,FProcessingContext & ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread)
```

AST · строки 244–249

```
247 Объявляет — FProcessingContext LocalContext = ProcessingContext;
248 Возвращает TriggerParallelTasks(Processor, MoveTemp(LocalContext), OnDoneNotification, CurrentThread)
```

<a id="sym-1459145"></a>

## UE::Mass::ObserverManager::Private::AddRegisteredObserverProcessorInstances

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 39 · function

```
void UE::Mass::ObserverManager::Private::AddRegisteredObserverProcessorInstances(FMassEntityManager & EntityManager,const EProcessorExecutionFlags WorldExecutionFlags,UObject & Owner,const UMassObserverRegistry::FObserverClassesMap & RegisteredObserverTypes,TBitSet & InOutObservedBitSet,FMassObserversMap & Observers,TMap<const TSubclassOf<UMassProcessor>,UMassProcessor * > & InOutExistingProcessorsMap)
```

AST · строки 39–82

```
43 Перебор — for (auto It : RegisteredObserverTypes)
45   Объявляет — const UObject* Type = It.Key.ResolveObjectPtr();
47   Если (Type == nullptr || It.Value.Num() == 0)
49     Переходит к следующей итерации — continue;
52   Объявляет — const UScriptStruct* StructType = CastChecked<const UScriptStruct>(Type);
53   Объявляет — TArray<TObjectPtr<UMassProcessor>> ObserverProcessors;
55   Перебор — for (const FSoftClassPath& SoftProcessorClass : It.Value)
57     Если (TSubclassOf<UMassProcessor> ProcessorClass = SoftProcessorClass.ResolveClass())
59       Если (UMassProcessor** ExistingProcessor = InOutExistingProcessorsMap.Find(ProcessorClass))
61         Вызывает ObserverProcessors.AddUnique(*ExistingProcessor)
63       Иначе
63         Если (ProcessorClass->GetDefaultObject<UMassProcessor>()->ShouldExecute(WorldExecutionFlags))
65           Объявляет — UMassProcessor* ObserverInstance = NewObject<UMassProcessor>(&Owner, ProcessorClass);
66           Вызывает ObserverProcessors.Add(ObserverInstance)
67           Вызывает InOutExistingProcessorsMap.Add(ProcessorClass, ObserverInstance)
72   Если (ObserverProcessors.Num() > 0)
74     Объявляет — FMassRuntimePipeline& Pipeline = (*Observers).FindOrAdd(StructType);
75     Вызывает Pipeline.AppendProcessors(MoveTemp(ObserverProcessors))
76     Вызывает Pipeline.SortByExecutionPriority()
77     Вызывает Pipeline.Initialize(Owner, EntityManager.AsShared())
79     Вызывает InOutObservedBitSet.Add(StructType)
```

<a id="sym-1459146"></a>

## UE::Mass::ObserverManager::FDeprecationHelper::DetermineOperationType

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 88 · function

```
EMassObservedOperation UE::Mass::ObserverManager::FDeprecationHelper::DetermineOperationType(const FMassObserversMap * HandlersContainerPtr,const FMassObserversMap * MapArray)
```

AST · строки 88–99

```
90 Если (HandlersContainerPtr == &MapArray[static_cast<uint8>(EMassObservedOperation::AddElement)])
92   Возвращает EMassObservedOperation::AddElement
94 Если (HandlersContainerPtr == &MapArray[static_cast<uint8>(EMassObservedOperation::RemoveElement)])
96   Возвращает EMassObservedOperation::RemoveElement
98 Возвращает EMassObservedOperation::MAX
```

<a id="sym-1459147"></a>

## UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 101 · function

```
void UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(TNotNull<FMassObserverManager * > ObserverManager,const UScriptStruct & ElementType,const FMassArchetypeEntityCollection & EntityCollection,const FMassObserversMap & HandlersContainer)
```

AST · строки 101–105

```
103 Объявляет — const EMassObservedOperation Operation = DetermineOperationType(&HandlersContainer, ObserverManager->EntityManager.GetObserverManager().ElementObservers);
104 Вызывает HandleSingleElement(ObserverManager, ElementType, EntityCollection, Operation)
```

<a id="sym-1459148"></a>

## UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 107 · function

```
void UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(TNotNull<FMassObserverManager * > ObserverManager,const UScriptStruct & ElementType,const FMassArchetypeEntityCollection & EntityCollection,const EMassObservedOperation Operation)
```

AST · строки 107–118

```
109 Вызывает checkSlow(Operation != EMassObservedOperation::MAX)
111 Объявляет — const int32 OperationIndex = static_cast<int32>(Operation);
112 Объявляет — const UScriptStruct* ElementTypePtr = &ElementType;
114 Объявляет — UE::Mass::FProcessingContext ProcessingContext(ObserverManager->EntityManager);
115 Вызывает FMassObserverManager::HandleElementsImpl(ProcessingContext, MakeArrayView(&EntityCollection, 1) , {Operation, MakeArrayView(&ElementTypePtr, 1)} , ObserverManager->ElementObservers[OperationIndex])
```

<a id="sym-1459149"></a>

## UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::FBufferedCreationNotificationExecutioner

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 129 · function

```
UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::FBufferedCreationNotificationExecutioner(FNotificationContext & InNotificationContext)
```

AST · строки 129–131

```
130 Инициализирует — : NotificationContext(InNotificationContext)
131 Пустое тело функции.
```

<a id="sym-1459150"></a>

## UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::operator ()

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 133 · function

```
void UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::operator ()(const FEntityCollection & Entities) const
```

AST · строки 133–137

```
135 Вызывает NotificationContext.ObserverManager.OnCollectionsCreatedImpl(NotificationContext.ProcessingContext , Entities.GetUpToDatePerArchetypeCollections(NotificationContext.ObserverManager.EntityManager))
```

<a id="sym-1459151"></a>

## UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::operator ()

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 139 · function

```
void UE::Mass::ObserverManager::FBufferedCreationNotificationExecutioner::operator ()(const FMassEntityHandle EntityHandle) const
```

AST · строки 139–144

```
141 Объявляет — const FMassArchetypeHandle ArchetypeHandle = NotificationContext.ObserverManager.GetEntityManager().GetArchetypeForEntity(EntityHandle);
142 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = NotificationContext.ProcessingContext.GetEntityManager()->GetArchetypeComposition(ArchetypeHandle);
143 Вызывает NotificationContext.ObserverManager.OnCompositionChanged(EntityHandle, ArchetypeComposition, EMassObservedOperation::CreateEntity, &NotificationContext.ProcessingContext)
```

<a id="sym-1459152"></a>

## UE::Mass::ObserverManager::FObserverContextIterator::FObserverContextIterator

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 151 · function

```
UE::Mass::ObserverManager::FObserverContextIterator::FObserverContextIterator(FMassObserverExecutionContext & InRuntimeContext)
```

AST · строки 151–155

```
152 Инициализирует — : RuntimeContext(InRuntimeContext)
154 Записывает в RuntimeContext.CurrentTypeIndex значение 0
```

<a id="sym-1459153"></a>

## UE::Mass::ObserverManager::FObserverContextIterator::operator ++

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 157 · function

```
int32 UE::Mass::ObserverManager::FObserverContextIterator::operator ++()
```

AST · строки 157–160

```
159 Возвращает ++RuntimeContext.CurrentTypeIndex
```

<a id="sym-1459154"></a>

## UE::Mass::ObserverManager::FObserverContextIterator::operator bool

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 162 · function

```
UE::Mass::ObserverManager::FObserverContextIterator::operator bool() const
```

Возвращает результат RuntimeContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–165

```
164 Возвращает RuntimeContext.IsValid()
```

<a id="sym-1459155"></a>

## FMassObserversMap::DebugAddUniqueProcessors

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 175 · function

```
void FMassObserversMap::DebugAddUniqueProcessors(TArray<const UMassProcessor * > & OutProcessors) const
```

AST · строки 175–187

```
177 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
178   Перебор — for (const auto& MapElement : Container)
180     Перебор — for (const UMassProcessor* Processor : MapElement.Value.GetProcessorsView())
182       Вызывает ensure(Processor)
183       Вызывает OutProcessors.AddUnique(Processor)
```

<a id="sym-1459156"></a>

## FMassObserverManager::FMassObserverManager

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 194 · function

```
FMassObserverManager::FMassObserverManager()
```

AST · строки 194–198

```
195 Инициализирует — : EntityManager(GetMutableDefault<UMassEntitySubsystem>()->GetMutableEntityManager())
196 Пустое тело функции.
```

<a id="sym-1459157"></a>

## FMassObserverManager::FMassObserverManager

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 200 · function

```
FMassObserverManager::FMassObserverManager(FMassEntityManager & Owner)
```

AST · строки 200–204

```
201 Инициализирует — : EntityManager(Owner)
202 Пустое тело функции.
```

<a id="sym-1459158"></a>

## FMassObserverManager::DebugGatherUniqueProcessors

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 206 · function

```
void FMassObserverManager::DebugGatherUniqueProcessors(TArray<const UMassProcessor * > & OutProcessors) const
```

AST · строки 206–214

```
208 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
209   Цикл — for (int32 OperationIndex = 0; OperationIndex < static_cast<int32>(EMassObservedOperation::MAX); ++OperationIndex)
211     Вызывает ElementObservers[OperationIndex].DebugAddUniqueProcessors(OutProcessors)
```

<a id="sym-1459159"></a>

## FMassObserverManager::Initialize

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 216 · function

```
void FMassObserverManager::Initialize()
```

AST · строки 216–249

```
219 Объявляет — const UMassObserverRegistry& Registry = UMassObserverRegistry::Get();
221 Объявляет — UObject* Owner = EntityManager.GetOwner();
222 Вызывает check(Owner)
223 Объявляет — const UWorld* World = Owner->GetWorld();
224 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(World);
226 Объявляет — TMap<const TSubclassOf<UMassProcessor>, UMassProcessor*> TransientProcessorsMap;
227 Объявляет — using UE::Mass::ObserverManager::Private::AddRegisteredObserverProcessorInstances;
228 Цикл — for (int32 i = 0; i < static_cast<int32>(EMassObservedOperation::MAX); ++i)
230   Вызывает AddRegisteredObserverProcessorInstances(EntityManager, WorldExecutionFlags, *Owner, Registry.ElementObserverMaps[i], ObservedElements[i], ElementObservers[i], TransientProcessorsMap)
233 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
234   Вызывает FMassDebugger::RegisterProcessorDataProvider(TEXT("Observers"), EntityManager.AsShared() , [WeakManager = EntityManager.AsWeak()](TArray<const UMassProcessor*>& OutProcessors) { if (TSharedPtr<FMassEntityManager> SharedEntityManager = WeakManager.Pin()) { FMassObserverManager& ObserverManager = SharedEntityManager->GetObserverManager(); ObserverManager.DebugGatherUniqueProcessors(OutProcessors); } })
245 Если (!ModulesUnloadedHandle.IsValid())
247   Записывает в ModulesUnloadedHandle значение FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddRaw(this, &FMassObserverManager::OnModulePackagesUnloaded)
```

<a id="sym-1459160"></a>

## FMassObserverManager::Initialize::__anonc1a22d8a0102

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 236 · function

```
FMassObserverManager::Initialize::__anonc1a22d8a0102(TArray<const UMassProcessor*>& OutProcessors)
```

Лямбда AST · строки 236–242

```
235 Захват лямбды — [WeakManager = EntityManager.AsWeak()]
237 Если (TSharedPtr<FMassEntityManager> SharedEntityManager = WeakManager.Pin())
239   Объявляет — FMassObserverManager& ObserverManager = SharedEntityManager->GetObserverManager();
240   Вызывает ObserverManager.DebugGatherUniqueProcessors(OutProcessors)
```

<a id="sym-1459161"></a>

## FMassObserverManager::DeInitialize

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 251 · function

```
void FMassObserverManager::DeInitialize()
```

AST · строки 251–264

```
253 Если (ModulesUnloadedHandle.IsValid())
255   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.Remove(ModulesUnloadedHandle)
256   Вызывает ModulesUnloadedHandle.Reset()
259 Цикл — for (int32 OperationIndex = 0; OperationIndex < static_cast<int32>(EMassObservedOperation::MAX); ++OperationIndex)
261   Вызывает (*ElementObservers[OperationIndex]).Empty()
262   Вызывает ObservedElements[OperationIndex].Reset()
```

<a id="sym-1459162"></a>

## FMassObserverManager::OnPostEntitiesCreated

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 266 · function

```
bool FMassObserverManager::OnPostEntitiesCreated(const FMassArchetypeEntityCollection & EntityCollection)
```

AST · строки 266–279

```
268 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnPostEntitiesCreated_Collection)
270 Если (LocksCount > 0)
272   Объявляет — TSharedRef<FObserverLock> ObserverLock = ActiveObserverLock.Pin().ToSharedRef();
273   Вызывает ObserverLock->AddCreatedEntitiesCollection(EntityCollection)
274   Возвращает false
277 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(EntityCollection.GetArchetype());
278 Возвращает OnCompositionChanged(EntityCollection, ArchetypeComposition, EMassObservedOperation::CreateEntity)
```

<a id="sym-1459163"></a>

## FMassObserverManager::OnPostEntityCreated

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 281 · function

```
bool FMassObserverManager::OnPostEntityCreated(FMassEntityHandle EntityHandle,const FMassElementBitSet & InQueriedBitSet)
```

AST · строки 281–300

```
283 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnPostEntitiesCreated_Collection)
285 Если (LocksCount > 0)
287   Объявляет — TSharedRef<FObserverLock> ObserverLock = ActiveObserverLock.Pin().ToSharedRef();
288   Вызывает ObserverLock->AddCreatedEntity(EntityHandle)
289   Возвращает false
292 Если (InQueriedBitSet.IsEmpty())
294   Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(EntityHandle);
295   Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(ArchetypeHandle);
296   Возвращает OnCompositionChanged(EntityHandle, ArchetypeComposition, EMassObservedOperation::CreateEntity)
299 Возвращает OnCompositionChanged(EntityHandle, InQueriedBitSet, EMassObservedOperation::CreateEntity)
```

<a id="sym-1459164"></a>

## FMassObserverManager::OnPreEntitiesDestroyed

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 302 · function

```
bool FMassObserverManager::OnPreEntitiesDestroyed(const FMassArchetypeEntityCollection & EntityCollection)
```

AST с фрагментами · строки 302–307

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnPreEntitiesDestroyed")
305 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(EntityCollection.GetArchetype());
306 Возвращает OnCompositionChanged(EntityCollection, ArchetypeComposition, EMassObservedOperation::DestroyEntity)
```

<a id="sym-1459165"></a>

## FMassObserverManager::OnPreEntitiesDestroyed

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 309 · function

```
bool FMassObserverManager::OnPreEntitiesDestroyed(UE::Mass::FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection)
```

AST с фрагментами · строки 309–314

```
311 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnPreEntitiesDestroyed")
312 Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(EntityCollection.GetArchetype());
313 Возвращает OnCompositionChanged(EntityCollection, ArchetypeComposition, EMassObservedOperation::DestroyEntity, &ProcessingContext)
```

<a id="sym-1459166"></a>

## FMassObserverManager::OnPreEntityDestroyed

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 316 · function

```
bool FMassObserverManager::OnPreEntityDestroyed(const FMassEntityHandle Entity,const FMassElementBitSet & Composition)
```

AST с фрагментами · строки 316–320

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnPreEntityDestroyed")
319 Возвращает OnCompositionChanged(Entity, Composition, EMassObservedOperation::DestroyEntity)
```

<a id="sym-1459167"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 322 · function

```
bool FMassObserverManager::OnCompositionChanged(FCollectionRefOrHandle && EntityCollection,const FMassElementBitSet & CompositionDelta,const EMassObservedOperation Operation,UE::Mass::FProcessingContext * ProcessingContext)
```

AST · строки 322–429

```
325 Объявляет — using UE::Mass::ObserverManager::Tweakables::InlineAllocatorElementsForOverlapTypes;
326 Вызывает ensureMsgf(EntityCollection.EntityHandle.IsValid() || EntityCollection.EntityCollection.IsUpToDate() , TEXT("Out-of-date FMassArchetypeEntityCollection used. Stored information is unreliable."))
329 Если (CompositionDelta.IsEmpty())
335   Возвращает false
338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnCompositionChanged)
340 Если (LocksCount > 0)
342   Если (TSharedPtr<FCreationContext> CreationContext = GetCreationContext())
345     Вызывает CreationContext->MarkDirty()
346     Возвращает false
348   Вызывает UE_CVLOG_UELOG(Operation == EMassObservedOperation::RemoveElement || Operation == EMassObservedOperation::DestroyEntity , EntityManager.GetOwner(), LogMass, Log , TEXT("%hs: Remove operation while observers are locked - the remove-observer will be executed after the data has already been removed."), __FUNCTION__)
353 Объявляет — const int32 OperationIndex = static_cast<int32>(Operation);
355 Объявляет — FMassElementBitSet OverlapBitSet = ObservedElements[OperationIndex].GetOverlap(CompositionDelta);
357 Если (OverlapBitSet.IsEmpty() == false)
359   Если (LocksCount > 0)
361     Объявляет — TSharedRef<FObserverLock> ObserverLockRef = ActiveObserverLock.Pin().ToSharedRef();
364     Если (UE::Mass::ObserverManager::bCoalesceBufferedNotifications)
366       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_Notify_Coalesced)
368       Если (EntityCollection.EntityHandle.IsSet())
370         Вызывает ObserverLockRef->AddNotification(Operation, EntityCollection.EntityHandle, MoveTemp(OverlapBitSet))
372       Иначе
374         Вызывает ObserverLockRef->AddNotification(Operation, EntityCollection.EntityCollection, MoveTemp(OverlapBitSet))
377     Иначе
379       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_Notify_Emplace)
381       Объявляет — FBufferedNotification::FEntitiesContainer Entities;
382       Если (EntityCollection.EntityHandle.IsSet())
384         Вызывает Entities.Emplace<FMassEntityHandle>(EntityCollection.EntityHandle)
386       Иначе
388         Вызывает Entities.Emplace<UE::Mass::FEntityCollection>(EntityCollection.EntityCollection)
391       Вызывает ObserverLockRef->BufferedNotifications.Emplace(Operation, MoveTemp(OverlapBitSet), MoveTemp(Entities))
394   Иначе
396     Объявляет — auto HandleElements = [&](const FMassArchetypeEntityCollection& Collection) { TArray<const UScriptStruct*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> ObservedTypesOverlap; alignas(UE::Mass::FProcessingContext) uint8 LocalContextBuffer[sizeof(UE::Mass::FProcessingContext)]; UE::Mass::FProcessingContext* LocalProcessingContext = (ProcessingContext == nullptr) ? new(&LocalContextBuffer) UE::Mass::FProcessingContext(EntityManager, /*DeltaSeconds=*/0.f, /*bFlushCommandBuffer=*/false) : ProcessingContext; OverlapBitSet.ExportTypes(ObservedTypesOverlap); HandleElementsImpl(*LocalProcessingContext, {Collection}, {Operation, ObservedTypesOverlap}, ElementObservers[OperationIndex]); if (ProcessingContext == nullptr) { LocalProcessingContext->~FProcessingContext(); } };
414     Если (EntityCollection.EntityHandle.IsSet())
416       Объявляет — const FMassArchetypeHandle ArchetypeHandle = EntityManager.GetArchetypeForEntity(EntityCollection.EntityHandle);
417       Вызывает HandleElements(FMassArchetypeEntityCollection(ArchetypeHandle, EntityCollection.EntityHandle))
419     Иначе
421       Вызывает HandleElements(EntityCollection.EntityCollection)
424     Возвращает true
428 Возвращает false
```

<a id="sym-1459168"></a>

## FMassObserverManager::OnCompositionChanged::__anonc1a22d8a0202

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 397 · function

```
FMassObserverManager::OnCompositionChanged::__anonc1a22d8a0202(const FMassArchetypeEntityCollection& Collection)
```

Лямбда AST · строки 397–412

```
396 Захват лямбды — [&]
398 Объявляет — TArray<const UScriptStruct*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> ObservedTypesOverlap;
400 Объявляет — alignas(UE::Mass::FProcessingContext) uint8 LocalContextBuffer[sizeof(UE::Mass::FProcessingContext)];
401 Объявляет — UE::Mass::FProcessingContext* LocalProcessingContext = (ProcessingContext == nullptr) ? new(&LocalContextBuffer) UE::Mass::FProcessingContext(EntityManager, /*DeltaSeconds=*/0.f, /*bFlushCommandBuffer=*/false) : ProcessingContext;
405 Вызывает OverlapBitSet.ExportTypes(ObservedTypesOverlap)
406 Вызывает HandleElementsImpl(*LocalProcessingContext, {Collection}, {Operation, ObservedTypesOverlap}, ElementObservers[OperationIndex])
408 Если (ProcessingContext == nullptr)
410   Вызывает LocalProcessingContext->~FProcessingContext()
```

<a id="sym-1459169"></a>

## FMassObserverManager::OnCollectionsCreatedImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 431 · function

```
bool FMassObserverManager::OnCollectionsCreatedImpl(UE::Mass::FProcessingContext & ProcessingContext,const TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

AST · строки 431–465

```
433 Объявляет — using UE::Mass::ObserverManager::Tweakables::InlineAllocatorElementsForOverlapTypes;
435 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_OnCollectionsCreatedImpl_Collection)
437 Вызывает check(LocksCount == 0)
439 Объявляет — constexpr EMassObservedOperation Operation = EMassObservedOperation::CreateEntity;
440 Объявляет — constexpr int32 OperationIndex = static_cast<int32>(Operation);
442 Объявляет — FMassElementBitSet OverlapBitSet;
444 Перебор — for (FMassArchetypeEntityCollection Collection : EntityCollections)
446   Вызывает checkfSlow(Collection.IsUpToDate(), TEXT("Out-of-date FMassArchetypeEntityCollection used. Stored information is unreliable."))
448   Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(Collection.GetArchetype());
449   Обновляет OverlapBitSet операцией += с ArchetypeComposition.GetElementsBitSet()
452 Записывает в OverlapBitSet значение ObservedElements[OperationIndex].GetOverlap(OverlapBitSet)
453 Объявляет — const bool bHasOverlap = !OverlapBitSet.IsEmpty();
455 Если (bHasOverlap)
457   Объявляет — TArray<const UScriptStruct*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> ObservedTypesOverlap;
459   Вызывает OverlapBitSet.ExportTypes(ObservedTypesOverlap)
460   Вызывает HandleElementsImpl(ProcessingContext, EntityCollections, {Operation, ObservedTypesOverlap}, ElementObservers[OperationIndex])
462   Возвращает true
464 Возвращает false
```

<a id="sym-1459170"></a>

## FMassObserverManager::HandleElementsImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 467 · function

```
void FMassObserverManager::HandleElementsImpl(UE::Mass::FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,FMassObserverExecutionContext && ObserverContext,FMassObserversMap & HandlersContainer)
```

AST · строки 467–508

```
470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_HandleElementsImpl)
472 Вызывает check(ObserverContext.GetTypesInOperation().Num())
473 Вызывает ensureMsgf(EntityCollections.Num(), TEXT("Empty collections array is unexpected at this point. Nothing bad will happen, but it's a waste of perf."))
475 Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = ProcessingContext.EntityManager->NewProcessingScope();
478 Объявляет — FMassObserverExecutionContext& RuntimeObserverContext = ProcessingContext.AuxData.InitializeAs<FMassObserverExecutionContext>(MoveTemp(ObserverContext));
480 Объявляет — using UE::Mass::ObserverManager::Tweakables::InlineAllocatorElementsForOverlapTypes;
487 Объявляет — TArray<UMassProcessor*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> SeenProcessors;
488 Объявляет — TArray<UMassProcessor*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> NewProcessors;
490 Цикл — for (UE::Mass::ObserverManager::FObserverContextIterator ContextIterator(RuntimeObserverContext); ContextIterator; ++ContextIterator)
492   Объявляет — FMassRuntimePipeline& Pipeline = (*HandlersContainer).FindChecked(RuntimeObserverContext.GetCurrentType());
494   Вызывает NewProcessors.Reset()
495   Перебор — for (UMassProcessor* Proc : Pipeline.GetMutableProcessors())
497     Если (!SeenProcessors.Contains(Proc))
499       Вызывает NewProcessors.Add(Proc)
500       Вызывает SeenProcessors.Add(Proc)
503   Если (NewProcessors.Num() > 0)
505     Вызывает UE::Mass::Executor::RunProcessorsView(NewProcessors, ProcessingContext, EntityCollections)
```

<a id="sym-1459171"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 510 · function

```
void FMassObserverManager::AddObserverInstance(TNotNull<const UScriptStruct * > ElementType,const EMassObservedOperationFlags OperationFlags,TNotNull<UMassProcessor * > ObserverProcessor)
```

AST · строки 510–533

```
512 Объявляет — bool bInitializeCalled = false;
514 Цикл — for (uint8 OperationIndex = 0; OperationIndex < static_cast<uint8>(EMassObservedOperation::MAX); ++OperationIndex)
516   Если (!!(OperationFlags & static_cast<EMassObservedOperationFlags>(1 << OperationIndex)))
518     Вызывает ObservedElements[OperationIndex].Add(ElementType)
520     Объявляет — FMassRuntimePipeline& Pipeline = (*ElementObservers[OperationIndex]).FindOrAdd(ElementType);
521     Если (Pipeline.AppendUniqueProcessor(*ObserverProcessor) && !bInitializeCalled)
523       Если (UObject* Owner = EntityManager.GetOwner())
525         Вызывает ObserverProcessor->CallInitialize(Owner, EntityManager.AsShared())
526         Записывает в bInitializeCalled значение true
529       Вызывает Pipeline.SortByExecutionPriority()
```

<a id="sym-1459172"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 535 · function

```
void FMassObserverManager::AddObserverInstance(const UScriptStruct & ElementType,const EMassObservedOperation Operation,UMassProcessor & ObserverProcessor)
```

AST · строки 535–547

```
537 Вызывает ensureAlways(Operation < EMassObservedOperation::MAX)
538 Вызывает check(Operation != EMassObservedOperation::MAX)
540 Объявляет — EMassObservedOperationFlags OperationFlag = (Operation < EMassObservedOperation::MAX) ? static_cast<EMassObservedOperationFlags>(1 << static_cast<uint8>(Operation)) : (Operation == EMassObservedOperation::Add ? EMassObservedOperationFlags::Add : EMassObservedOperationFlags::Remove);
546 Вызывает AddObserverInstance(&ElementType, OperationFlag, &ObserverProcessor)
```

<a id="sym-1459173"></a>

## FMassObserverManager::AddObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 549 · function

```
void FMassObserverManager::AddObserverInstance(TNotNull<UMassObserverProcessor * > ObserverProcessor)
```

AST · строки 549–555

```
551 Перебор — for (const UScriptStruct* Type : ObserverProcessor->GetObservedTypes())
553   Вызывает AddObserverInstance(Type, ObserverProcessor->GetObservedOperations(), ObserverProcessor)
```

<a id="sym-1459174"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 557 · function

```
void FMassObserverManager::RemoveObserverInstance(TNotNull<UMassObserverProcessor * > ObserverProcessor)
```

AST · строки 557–563

```
559 Перебор — for (const UScriptStruct* Type : ObserverProcessor->GetObservedTypes())
561   Вызывает RemoveObserverInstance(Type, ObserverProcessor->GetObservedOperations(), ObserverProcessor)
```

<a id="sym-1459175"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 565 · function

```
void FMassObserverManager::RemoveObserverInstance(TNotNull<const UScriptStruct * > ElementType,const EMassObservedOperationFlags OperationFlags,TNotNull<UMassProcessor * > ObserverProcessor)
```

AST · строки 565–583

```
567 Цикл — for (uint8 OperationIndex = 0; OperationIndex < static_cast<uint8>(EMassObservedOperation::MAX); ++OperationIndex)
569   Если (!!(OperationFlags & static_cast<EMassObservedOperationFlags>(1 << OperationIndex)))
571     Объявляет — FMassRuntimePipeline* Pipeline = (*ElementObservers[OperationIndex]).Find(ElementType);
572     Если (ensureMsgf(Pipeline, TEXT("Trying to remove an observer for a fragment/tag that does not seem to be observed.")))
574       Вызывает Pipeline->RemoveProcessor(*ObserverProcessor)
575       Если (Pipeline->Num() == 0)
577         Вызывает (*ElementObservers[OperationIndex]).Remove(ElementType)
578         Вызывает ObservedElements[OperationIndex].Remove(ElementType)
```

<a id="sym-1459176"></a>

## FMassObserverManager::RemoveObserverInstance

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 585 · function

```
void FMassObserverManager::RemoveObserverInstance(const UScriptStruct & ElementType,const EMassObservedOperation Operation,UMassProcessor & ObserverProcessor)
```

AST · строки 585–597

```
587 Вызывает ensureAlways(Operation < EMassObservedOperation::MAX)
588 Вызывает check(Operation != EMassObservedOperation::MAX)
590 Объявляет — EMassObservedOperationFlags OperationFlag = (Operation < EMassObservedOperation::MAX) ? static_cast<EMassObservedOperationFlags>(1 << static_cast<uint8>(Operation)) : (Operation == EMassObservedOperation::Add ? EMassObservedOperationFlags::Add : EMassObservedOperationFlags::Remove);
596 Вызывает RemoveObserverInstance(&ElementType, OperationFlag, &ObserverProcessor)
```

<a id="sym-1459177"></a>

## FMassObserverManager::GetOrMakeObserverLock

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 599 · function

```
TSharedRef<FMassObserverManager::FObserverLock> FMassObserverManager::GetOrMakeObserverLock()
```

AST · строки 599–612

```
601 Если (TSharedPtr<FMassObserverManager::FObserverLock> SharedActiveLock = ActiveObserverLock.Pin())
603   Возвращает SharedActiveLock.ToSharedRef()
605 Иначе
607   Объявляет — FObserverLock* ObserverLock = new FObserverLock(*this);
608   Объявляет — TSharedRef<FObserverLock> SharedContext = MakeShareable(ObserverLock);
609   Записывает в ActiveObserverLock значение SharedContext
610   Возвращает SharedContext
```

<a id="sym-1459178"></a>

## FMassObserverManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 614 · function

```
TSharedRef<FMassObserverManager::FCreationContext> FMassObserverManager::GetOrMakeCreationContext()
```

AST · строки 614–631

```
616 Если (ActiveCreationContext.IsValid())
618   Возвращает ActiveCreationContext.Pin().ToSharedRef()
620 Иначе
622   Объявляет — FCreationContext* ObserverLock = new FCreationContext(GetOrMakeObserverLock());
623   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
624     Записывает в ObserverLock->CreationHandle.SerialNumber значение LockedNotificationSerialNumber
626   Записывает в ObserverLock->CreationHandle.OpIndex значение ObserverLock->Lock->AddCreatedEntities({})
627   Объявляет — TSharedRef<FCreationContext> SharedContext = MakeShareable(ObserverLock);
628   Записывает в ActiveCreationContext значение SharedContext
629   Возвращает SharedContext
```

<a id="sym-1459179"></a>

## FMassObserverManager::GetOrMakeCreationContext

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 633 · function

```
TSharedRef<FMassObserverManager::FCreationContext> FMassObserverManager::GetOrMakeCreationContext(TConstArrayView<FMassEntityHandle> ReservedEntities,FMassArchetypeEntityCollection && EntityCollection)
```

AST · строки 633–652

```
636 Если (TSharedPtr<FCreationContext> CreationContext = ActiveCreationContext.Pin())
638   Вызывает CreationContext->GetObserverLock()->AddCreatedEntities(ReservedEntities, Forward<FMassArchetypeEntityCollection>(EntityCollection))
639   Возвращает CreationContext.ToSharedRef()
641 Иначе
643   Объявляет — FCreationContext* ObserverLock = new FCreationContext(GetOrMakeObserverLock());
644   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
645     Записывает в ObserverLock->CreationHandle.SerialNumber значение LockedNotificationSerialNumber
647   Записывает в ObserverLock->CreationHandle.OpIndex значение ObserverLock->Lock->AddCreatedEntities(ReservedEntities, Forward<FMassArchetypeEntityCollection>(EntityCollection))
648   Объявляет — TSharedRef<FCreationContext> SharedContext = MakeShareable(ObserverLock);
649   Записывает в ActiveCreationContext значение SharedContext
650   Возвращает SharedContext
```

<a id="sym-1459180"></a>

## FMassObserverManager::OnPostFork

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 654 · function

```
void FMassObserverManager::OnPostFork(EForkProcessRole)
```

AST · строки 654–660

```
656 Если (TSharedPtr<FObserverLock> ActiveContext = ActiveObserverLock.Pin())
658   Вызывает ActiveContext->ForceUpdateCurrentThreadID()
```

<a id="sym-1459181"></a>

## FMassObserverManager::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 662 · function

```
void FMassObserverManager::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

AST · строки 662–685

```
664 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMassObserverManager::OnModulePackagesUnloaded)
666 Объявляет — const auto ProcessObserversMap = [&Packages](FMassObserversMap& ObserversMap) { for (auto MapIt = (*ObserversMap).CreateIterator(); MapIt; ++MapIt) { TObjectPtr<const UScriptStruct> ObserverClass = MapIt->Key; const UPackage* ObserverPackage = ObserverClass->GetPackage(); if (Packages.Contains(ObserverPackage)) { UE_LOGF(LogMass, Verbose, "%s: removed observer %ls (%ls)", __FUNCTION__, *ObserverClass->GetName(), *ObserverPackage->GetName()); MapIt.RemoveCurrent(); } } };
681 Цикл — for (int32 OperationIndex = 0; OperationIndex < static_cast<int32>(EMassObservedOperation::MAX); ++OperationIndex)
683   Вызывает ProcessObserversMap(ElementObservers[OperationIndex])
```

<a id="sym-1459182"></a>

## FMassObserverManager::OnModulePackagesUnloaded::__anonc1a22d8a0302

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 667 · function

```
FMassObserverManager::OnModulePackagesUnloaded::__anonc1a22d8a0302(FMassObserversMap& ObserversMap)
```

Лямбда AST · строки 667–679

```
666 Захват лямбды — [&Packages]
668 Цикл — for (auto MapIt = (*ObserversMap).CreateIterator(); MapIt; ++MapIt)
670   Объявляет — TObjectPtr<const UScriptStruct> ObserverClass = MapIt->Key;
671   Объявляет — const UPackage* ObserverPackage = ObserverClass->GetPackage();
673   Если (Packages.Contains(ObserverPackage))
675     Вызывает UE_LOGF(LogMass, Verbose, "%s: removed observer %ls (%ls)", __FUNCTION__, *ObserverClass->GetName(), *ObserverPackage->GetName())
676     Вызывает MapIt.RemoveCurrent()
```

<a id="sym-1459183"></a>

## FMassObserverManager::ResumeExecution

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 687 · function

```
void FMassObserverManager::ResumeExecution(FObserverLock & LockBeingReleased)
```

AST · строки 687–746

```
689 Объявляет — using namespace UE::Mass::ObserverManager;
690 Объявляет — using UE::Mass::ObserverManager::Tweakables::InlineAllocatorElementsForOverlapTypes;
692 Вызывает ensureMsgf(LocksCount == 0, TEXT("We only expect this function to be called if all locks are released."))
693 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
694   Вызывает ensureMsgf(LockBeingReleased.LockSerialNumber == LockedNotificationSerialNumber , TEXT("Lock's and ObserverManager's lock serial numbers are expected to match."))
696   Операция — ++LockedNotificationSerialNumber
699 Если (LockBeingReleased.BufferedNotifications.IsEmpty() == false)
701   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassObserver_ResumeExecution)
703   Объявляет — UE::Mass::FProcessingContext ProcessingContext(EntityManager);
705   Объявляет — FNotificationContext NotificationContext{*this, ProcessingContext};
706   Объявляет — FBufferedCreationNotificationExecutioner CreationOpExecutioner(NotificationContext);
707   Объявляет — TArray<const UScriptStruct*, TInlineAllocator<InlineAllocatorElementsForOverlapTypes>> ObservedTypesOverlap;
709   Перебор — for (FBufferedNotification& Op : LockBeingReleased.BufferedNotifications)
711     Если (Op.Type == EMassObservedOperation::CreateEntity)
713       Вызывает Visit(CreationOpExecutioner, Op.AffectedEntities)
715     Иначе
717       Если (const UE::Mass::FEntityCollection* Entities = Op.AffectedEntities.TryGet<UE::Mass::FEntityCollection>())
719         Вызывает ObservedTypesOverlap.Reset()
720         Вызывает Op.CompositionChange.ExportTypes(ObservedTypesOverlap)
721         Вызывает FMassObserverManager::HandleElementsImpl(NotificationContext.ProcessingContext , Entities->GetUpToDatePerArchetypeCollections(NotificationContext.ObserverManager.EntityManager) , {Op.Type, ObservedTypesOverlap} , NotificationContext.ObserverManager.ElementObservers[static_cast<uint8>(Op.Type)])
726       Иначе
728         Объявляет — const FMassEntityHandle EntityHandle = Op.AffectedEntities.Get<FMassEntityHandle>();
729         Вызывает ObservedTypesOverlap.Reset()
730         Вызывает Op.CompositionChange.ExportTypes(ObservedTypesOverlap)
732         Объявляет — FMassArchetypeHandle ArchetypeHandle = NotificationContext.ObserverManager.GetEntityManager().GetArchetypeForEntity(EntityHandle);
733         Объявляет — FMassArchetypeEntityCollection AsEntityCollection(MoveTemp(ArchetypeHandle), EntityHandle);
735         Вызывает NotificationContext.ObserverManager.HandleElementsImpl(NotificationContext.ProcessingContext , MakeArrayView(&AsEntityCollection, 1) , {Op.Type, ObservedTypesOverlap} , NotificationContext.ObserverManager.ElementObservers[static_cast<uint8>(Op.Type)])
742   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
743     Операция — ++DebugNonTrivialResumeExecutionCount
```

<a id="sym-1459184"></a>

## FMassObserverManager::ReleaseCreationHandle

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 748 · function

```
void FMassObserverManager::ReleaseCreationHandle(FCreationNotificationHandle InCreationNotificationHandle)
```

AST · строки 748–762

```
750 Вызывает ensureMsgf(InCreationNotificationHandle.IsSet(), TEXT("Invalid creation handle passed to %hs"), __FUNCTION__)
751 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
752   Вызывает ensureMsgf(InCreationNotificationHandle.SerialNumber == LockedNotificationSerialNumber , TEXT("Creation handle's serial number doesn't match the ObserverManager's data"))
756 Объявляет — TSharedPtr<FObserverLock> LockInstance = ActiveObserverLock.Pin();
757 Если (ensure(LockInstance))
759   Вызывает ensure(LockInstance->ReleaseCreationNotification(InCreationNotificationHandle))
760   Вызывает ensure(ActiveCreationContext.IsValid() == false)
```

<a id="sym-1459185"></a>

## FMassObserverManager::OnPostEntitiesCreated

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 767 · function

```
bool FMassObserverManager::OnPostEntitiesCreated(UE::Mass::FProcessingContext &,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections)
```

AST с фрагментами · строки 767–780

```
769 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnPostEntitiesCreated")
771 Объявляет — bool bReturnValue = false;
773 Перебор — for (const FMassArchetypeEntityCollection& Collection : EntityCollections)
775   Объявляет — const FMassArchetypeCompositionDescriptor& ArchetypeComposition = EntityManager.GetArchetypeComposition(Collection.GetArchetype());
776   Обновляет bReturnValue операцией |= с OnCompositionChanged(Collection, ArchetypeComposition, EMassObservedOperation::CreateEntity)
779 Возвращает bReturnValue
```

<a id="sym-1459186"></a>

## FMassObserverManager::OnCompositionChanged

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 782 · function

```
bool FMassObserverManager::OnCompositionChanged(UE::Mass::FProcessingContext &,const FMassArchetypeEntityCollection & EntityCollection,const FMassArchetypeCompositionDescriptor & CompositionDelta,const EMassObservedOperation InOperation)
```

Возвращает результат OnCompositionChanged с аргументами EntityCollection, CompositionDelta, InOperation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–786

```
785 Возвращает OnCompositionChanged(EntityCollection, CompositionDelta, InOperation)
```

<a id="sym-1459187"></a>

## FMassObserverManager::HandleSingleEntityImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 788 · function

```
void FMassObserverManager::HandleSingleEntityImpl(const UScriptStruct & FragmentType,const FMassArchetypeEntityCollection & EntityCollection,FMassObserversMap & HandlersContainer)
```

Передаёт управление UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement с аргументами this, FragmentType, EntityCollection, HandlersContainer. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(this, FragmentType, EntityCollection, HandlersContainer)
```

<a id="sym-1459188"></a>

## FMassObserverManager::OnPostFragmentOrTagAdded

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 793 · function

```
void FMassObserverManager::OnPostFragmentOrTagAdded(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection)
```

Передаёт управление UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement с аргументами this, FragmentOrTagType, EntityCollection, EMassObservedOperation::AddElement. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(this, FragmentOrTagType, EntityCollection, EMassObservedOperation::AddElement)
```

<a id="sym-1459189"></a>

## FMassObserverManager::OnPreFragmentOrTagRemoved

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 798 · function

```
void FMassObserverManager::OnPreFragmentOrTagRemoved(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection)
```

Передаёт управление UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement с аргументами this, FragmentOrTagType, EntityCollection, EMassObservedOperation::RemoveElement. Сам вызов записан как отдельная инструкция.

AST · строки 798–801

```
800 Вызывает UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(this, FragmentOrTagType, EntityCollection, EMassObservedOperation::RemoveElement)
```

<a id="sym-1459190"></a>

## FMassObserverManager::OnFragmentOrTagOperation

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 803 · function

```
void FMassObserverManager::OnFragmentOrTagOperation(const UScriptStruct & FragmentOrTagType,const FMassArchetypeEntityCollection & EntityCollection,const EMassObservedOperation Operation)
```

Передаёт управление UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement с аргументами this, FragmentOrTagType, EntityCollection, Operation. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает UE::Mass::ObserverManager::FDeprecationHelper::HandleSingleElement(this, FragmentOrTagType, EntityCollection, Operation)
```

<a id="sym-1459191"></a>

## FMassObserverManager::FCreationContext::GetEntityCollections

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 808 · function

```
TConstArrayView<FMassArchetypeEntityCollection> FMassObserverManager::FCreationContext::GetEntityCollections() const
```

Границы Ctags · строки 808–811

```
810 Возвращает {}
```

<a id="sym-1459192"></a>

## FMassObserverManager::FCreationContext::GetSpawnedNum

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 813 · function

```
int32 FMassObserverManager::FCreationContext::GetSpawnedNum() const
```

Границы Ctags · строки 813–816

```
815 Возвращает 0
```

<a id="sym-1459193"></a>

## FMassObserverManager::FCreationContext::IsDirty

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 818 · function

```
bool FMassObserverManager::FCreationContext::IsDirty() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 818–821

```
820 Возвращает true
```

<a id="sym-1459194"></a>

## FMassObserverManager::FCreationContext::AppendEntities

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 823 · function

```
void FMassObserverManager::FCreationContext::AppendEntities(const TConstArrayView<FMassEntityHandle>)
```

Границы Ctags · строки 823–825

```
824 Пустое тело функции.
```

<a id="sym-1459195"></a>

## FMassObserverManager::FCreationContext::AppendEntities

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 827 · function

```
void FMassObserverManager::FCreationContext::AppendEntities(const TConstArrayView<FMassEntityHandle>,FMassArchetypeEntityCollection &&)
```

Границы Ctags · строки 827–829

```
828 Пустое тело функции.
```

<a id="sym-1459196"></a>

## FMassObserverManager::HandleElementsImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 831 · function

```
void FMassObserverManager::HandleElementsImpl(UE::Mass::FProcessingContext & ProcessingContext,TConstArrayView<FMassArchetypeEntityCollection> EntityCollections,TArrayView<const UScriptStruct * > ObservedTypes,FMassObserversMap & HandlersContainer)
```

AST · строки 831–850

```
834 Если (ObservedTypes.Num() == 0 || ObservedTypes[0] == nullptr)
836   Завершает вызов без значения
841 Объявляет — const bool bIsFragment = UE::Mass::IsA<FMassFragment>(ObservedTypes[0]);
842 Вызывает check(bIsFragment || UE::Mass::IsA<FMassTag>(ObservedTypes[0]))
844 Объявляет — using UE::Mass::ObserverManager::FDeprecationHelper;
845 Объявляет — const EMassObservedOperation Operation = FDeprecationHelper::DetermineOperationType(&HandlersContainer, ProcessingContext.GetEntityManager()->GetObserverManager().ElementObservers);
847 Вызывает checkf(Operation < EMassObservedOperation::MAX, TEXT("Unable to determine the legacy operation type"))
849 Вызывает HandleElementsImpl(ProcessingContext, EntityCollections, {Operation, ObservedTypes}, HandlersContainer)
```

<a id="sym-1459197"></a>

## FMassObserverManager::HandleFragmentsImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 852 · function

```
void FMassObserverManager::HandleFragmentsImpl(UE::Mass::FProcessingContext & ProcessingContext,const FMassArchetypeEntityCollection & EntityCollection,TArrayView<const UScriptStruct * > ObservedTypes,FMassObserversMap & HandlersContainer)
```

AST с фрагментами · строки 852–858

```
855 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS HandleElementsImpl(ProcessingContext, {EntityCollection}, ObservedTypes, HandlersContainer);
857 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1459198"></a>

## FMassObserverManager::OnCollectionsCreatedImpl

Source/Runtime/MassEntity/Private/MassObserverManager.cpp, строка 860 · function

```
bool FMassObserverManager::OnCollectionsCreatedImpl(UE::Mass::FProcessingContext & ProcessingContext,TArray<FMassArchetypeEntityCollection> && EntityCollections)
```

AST · строки 860–863

```
862 Возвращает OnCollectionsCreatedImpl(ProcessingContext, MakeArrayView(EntityCollections))
```

<a id="sym-1459199"></a>

## UE::Mass::ObserverManager::Private::GetDummyObserverLock

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 12 · function

```
TSharedRef<FObserverLock> UE::Mass::ObserverManager::Private::GetDummyObserverLock()
```

AST · строки 12–16

```
14 Объявляет — static TSharedRef<FObserverLock> DummyObserverLock = MakeShareable(new FObserverLock());
15 Возвращает DummyObserverLock
```

<a id="sym-1459200"></a>

## UE::Mass::ObserverManager::FObserverLock::FObserverLock

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 22 · function

```
UE::Mass::ObserverManager::FObserverLock::FObserverLock(FMassObserverManager & ObserverManager)
```

AST · строки 22–30

```
23 Инициализирует — : OwnerThreadId(FPlatformTLS::GetCurrentThreadId()) , WeakEntityManager(ObserverManager.EntityManager.AsWeak()) #if WITH_MASSENTITY_DEBUG , LockSerialNumber(ObserverManager.LockedNotificationSerialNumber)
29 Операция — ++ObserverManager.LocksCount
```

<a id="sym-1459201"></a>

## UE::Mass::ObserverManager::FObserverLock::~FObserverLock

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 32 · function

```
UE::Mass::ObserverManager::FObserverLock::~FObserverLock()
```

AST · строки 32–44

```
34 Объявляет — TSharedPtr<FMassEntityManager> SharedEntityManager = WeakEntityManager.Pin();
35 Если (UNLIKELY(!SharedEntityManager))
37   Завершает вызов без значения
40 Операция — --SharedEntityManager->GetObserverManager().LocksCount
41 Вызывает checkf(SharedEntityManager->GetObserverManager().LocksCount >= 0 , TEXT("%hs: the lock count has become unbalanced."), __FUNCTION__)
43 Вызывает SharedEntityManager->GetObserverManager().ResumeExecution(*this)
```

<a id="sym-1459202"></a>

## UE::Mass::ObserverManager::FObserverLock::ForceUpdateCurrentThreadID

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 46 · function

```
void UE::Mass::ObserverManager::FObserverLock::ForceUpdateCurrentThreadID()
```

AST · строки 46–49

```
48 Записывает в OwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1459203"></a>

## UE::Mass::ObserverManager::FCreationContext::FCreationContext

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 54 · function

```
UE::Mass::ObserverManager::FCreationContext::FCreationContext()
```

AST · строки 54–57

```
55 Инициализирует — : Lock(Private::GetDummyObserverLock())
56 Пустое тело функции.
```

<a id="sym-1459204"></a>

## UE::Mass::ObserverManager::FCreationContext::~FCreationContext

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 59 · function

```
UE::Mass::ObserverManager::FCreationContext::~FCreationContext()
```

AST · строки 59–68

```
61 Если (CreationHandle.IsSet())
63   Если (TSharedPtr<FMassEntityManager> SharedEntityManager = Lock->GetWeakEntityManager().Pin())
65     Вызывает SharedEntityManager->GetObserverManager().ReleaseCreationHandle(CreationHandle)
```

<a id="sym-1459205"></a>

## UE::Mass::ObserverManager::FCreationContext::DebugCreateDummyCreationContext

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 70 · function

```
TSharedRef<FCreationContext> UE::Mass::ObserverManager::FCreationContext::DebugCreateDummyCreationContext()
```

AST · строки 70–73

```
72 Возвращает MakeShareable(new FCreationContext())
```

<a id="sym-1459206"></a>

## UE::Mass::ObserverManager::FCreationContext::GetEntityCollections

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 75 · function

```
TArray<FMassArchetypeEntityCollection> UE::Mass::ObserverManager::FCreationContext::GetEntityCollections(const FMassEntityManager & InEntityManager) const
```

AST · строки 75–101

```
77 Объявляет — TArray<FMassArchetypeEntityCollection> OutCollections;
80 Если (CreationHandle.IsSet())
82   Объявляет — UE::TScopeLock ScopeLock(Lock->GetNotificationLock());
84   Объявляет — const FBufferedNotification& Notification = Lock->GetCreationNotification(CreationHandle);
86   Если (const UE::Mass::FEntityCollection* CreatedEntities = Notification.AffectedEntities.TryGet<FEntityCollection>())
88     Вызывает OutCollections.Append(CreatedEntities->GetUpToDatePerArchetypeCollections(InEntityManager))
90   Иначе
92     Объявляет — const FMassEntityHandle EntityHandle = Notification.AffectedEntities.Get<FMassEntityHandle>();
94     Вызывает UE::Mass::Utils::CreateEntityCollections(InEntityManager, MakeArrayView(&EntityHandle, 1) , FMassArchetypeEntityCollection::NoDuplicates , OutCollections)
100 Возвращает OutCollections
```

<a id="sym-1459207"></a>

## UE::Mass::ObserverManager::FCreationContext::DebugAreEntityCollectionsUpToDate

Source/Runtime/MassEntity/Private/MassObserverNotificationTypes.cpp, строка 103 · function

```
bool UE::Mass::ObserverManager::FCreationContext::DebugAreEntityCollectionsUpToDate() const
```

AST · строки 103–117

```
105 Если (CreationHandle.IsSet())
107   Объявляет — const FBufferedNotification& Notification = Lock->GetCreationNotification(CreationHandle);
110   Если (const UE::Mass::FEntityCollection* CreatedEntities = Notification.AffectedEntities.TryGet<FEntityCollection>())
112     Возвращает CreatedEntities->IsUpToDate()
116 Возвращает true
```

<a id="sym-1459208"></a>

## UMassObserverProcessor::UMassObserverProcessor

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 11 · function

```
UMassObserverProcessor::UMassObserverProcessor()
```

Передаёт управление InitObserverDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает InitObserverDefaults()
```

<a id="sym-1459209"></a>

## UMassObserverProcessor::UMassObserverProcessor

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 16 · function

```
UMassObserverProcessor::UMassObserverProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает InitObserverDefaults()
```

<a id="sym-1459210"></a>

## UMassObserverProcessor::InitObserverDefaults

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 22 · function

```
void UMassObserverProcessor::InitObserverDefaults()
```

AST · строки 22–28

```
24 Записывает в bAutoRegisterWithProcessingPhases значение false
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
26   Записывает в bCanShowUpInSettings значение false
```

<a id="sym-1459211"></a>

## UMassObserverProcessor::PostInitProperties

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 30 · function

```
void UMassObserverProcessor::PostInitProperties()
```

AST с фрагментами · строки 30–66

```
32 Вызывает Super::PostInitProperties()
34 Объявляет — UClass* MyClass = GetClass();
35 Вызывает CA_ASSUME(MyClass)
37 Если (HasAnyFlags(RF_ClassDefaultObject) && MyClass->HasAnyClassFlags(CLASS_Abstract) == false)
39   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Operation != EMassObservedOperation::MAX)
42   Обновляет ObservedOperations операцией |= с (Operation == EMassObservedOperation::Add) ? EMassObservedOperationFlags::Add : EMassObservedOperationFlags::Remove
45   Записывает в Operation значение EMassObservedOperation::MAX
49   Если (ObservedType != nullptr)
51     Вызывает ObservedTypes.AddUnique(ObservedType)
52     Записывает в ObservedType значение nullptr
54   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ObservedOperations != EMassObservedOperationFlags::None)
58   Вызывает Register()
60   Вложенное определение — else if (bAutoRegisterWithObserverRegistry)
```

<a id="sym-1459212"></a>

## UMassObserverProcessor::Register

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 68 · function

```
void UMassObserverProcessor::Register()
```

AST · строки 68–96

```
70 Если (!bAutoRegisterWithObserverRegistry)
72   Завершает вызов без значения
76 Объявляет — const int32 NumRemoved = ObservedTypes.RemoveAll([](const TObjectPtr<const UScriptStruct>& Element) { return Element.Get() == nullptr; });
80 Вызывает ensureMsgf(NumRemoved == 0, TEXT("Null entries in ObservedTypes for %s"), *GetClass()->GetName())
82 Если (ObservedTypes.IsEmpty())
84   Вызывает UE_LOGF(LogMass, Error , "%hs: %ls has bAutoRegisterWithObserverRegistry=true but no observed types configured" , __FUNCTION__, *GetClass()->GetName())
87   Завершает вызов без значения
90 Объявляет — UMassObserverRegistry& Registry = UMassObserverRegistry::GetMutable();
91 Объявляет — const uint8 OperationFlags = static_cast<uint8>(ObservedOperations);
92 Перебор — for (const UScriptStruct* Type : ObservedTypes)
94   Вызывает Registry.RegisterObserver(Type, OperationFlags, GetClass())
```

<a id="sym-1459213"></a>

## UMassObserverProcessor::Register::__anon56c1458f0102

Source/Runtime/MassEntity/Private/MassObserverProcessor.cpp, строка 77 · function

```
UMassObserverProcessor::Register::__anon56c1458f0102(const TObjectPtr<const UScriptStruct>& Element)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает Element.Get() == nullptr
```

<a id="sym-1459214"></a>

## UMassObserverRegistry::UMassObserverRegistry

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 11 · function

```
UMassObserverRegistry::UMassObserverRegistry()
```

AST · строки 11–20

```
14 Вызывает check(HasAnyFlags(RF_ClassDefaultObject))
16 Если (!ModulesUnloadedHandle.IsValid())
18   Записывает в ModulesUnloadedHandle значение FCoreUObjectDelegates::CompiledInUObjectsRemovedDelegate.AddUObject(this, &UMassObserverRegistry::OnModulePackagesUnloaded)
```

<a id="sym-1459215"></a>

## UMassObserverRegistry::RegisterObserver

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 22 · function

```
void UMassObserverRegistry::RegisterObserver(TNotNull<const UScriptStruct * > ObservedType,const uint8 OperationFlags,const TSubclassOf<UMassProcessor> & ObserverClass)
```

AST · строки 22–35

```
24 Вызывает check(ObserverClass)
25 Вызывает ensureAlwaysMsgf(UE::Mass::IsSparse(ObservedType) == false, TEXT("%hs: trying to register observer for %s, but observing sparse elements is not supported at the moment.") , __FUNCTION__, *ObservedType->GetName())
28 Цикл — for (uint8 OperationIndex = 0; OperationIndex < static_cast<uint8>(EMassObservedOperation::MAX); ++OperationIndex)
30   Если ((OperationFlags & (1 << OperationIndex)))
32     Вызывает ElementObserverMaps[OperationIndex].FindOrAdd(ObservedType).AddUnique(FSoftClassPath(ObserverClass))
```

<a id="sym-1459216"></a>

## UMassObserverRegistry::RegisterObserver

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 37 · function

```
void UMassObserverRegistry::RegisterObserver(const UScriptStruct & ObservedType,const EMassObservedOperation Operation,const TSubclassOf<UMassProcessor> & ObserverClass)
```

AST · строки 37–43

```
39 Вызывает ensureAlwaysMsgf(UE::Mass::IsSparse(&ObservedType) == false, TEXT("%hs: trying to register observer for %s, but observing sparse elements is not supported at the moment.") , __FUNCTION__, *ObservedType.GetName())
42 Вызывает RegisterObserver(&ObservedType, static_cast<uint8>(1 << static_cast<uint8>(Operation)), ObserverClass)
```

<a id="sym-1459217"></a>

## UMassObserverRegistry::OnModulePackagesUnloaded

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 45 · function

```
void UMassObserverRegistry::OnModulePackagesUnloaded(TConstArrayView<UPackage * > Packages)
```

AST · строки 45–83

```
47 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassObserverRegistry::OnModulePackagesUnloaded)
49 Объявляет — const auto ProcessObserversMap = [&Packages](FObserverClassesMap& ObserversMap) { for (auto MapIt = ObserversMap.CreateIterator(); MapIt; ++MapIt) { TArray<FSoftClassPath>& ObserverClasses = MapIt->Value; for (auto ObserverIt = ObserverClasses.CreateIterator(); ObserverIt; ++ObserverIt) { const FSoftClassPath& ObservedClass = *ObserverIt; const FName PackageName = ObservedClass.GetLongPackageFName(); bool bRemove = !!Algo::FindByPredicate(Packages, [PackageName](const UPackage* Package) { return PackageName == Package->GetFName(); }); if (bRemove) { UE_LOGF(LogMass, Log, "%s: removed observer %ls (%ls)", __FUNCTION__, *ObservedClass.ToString(), *PackageName.ToString()); ObserverIt.RemoveCurrent(); } } if (ObserverClasses.Num() == 0) { MapIt.RemoveCurrent(); } } };
79 Цикл — for (uint8 OperationIndex = 0; OperationIndex < static_cast<uint8>(EMassObservedOperation::MAX); ++OperationIndex)
81   Вызывает ProcessObserversMap(ElementObserverMaps[OperationIndex])
```

<a id="sym-1459218"></a>

## UMassObserverRegistry::OnModulePackagesUnloaded::__anon22a487880102

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 50 · function

```
UMassObserverRegistry::OnModulePackagesUnloaded::__anon22a487880102(FObserverClassesMap& ObserversMap)
```

Лямбда AST · строки 50–77

```
49 Захват лямбды — [&Packages]
51 Цикл — for (auto MapIt = ObserversMap.CreateIterator(); MapIt; ++MapIt)
53   Объявляет — TArray<FSoftClassPath>& ObserverClasses = MapIt->Value;
55   Цикл — for (auto ObserverIt = ObserverClasses.CreateIterator(); ObserverIt; ++ObserverIt)
57     Объявляет — const FSoftClassPath& ObservedClass = *ObserverIt;
58     Объявляет — const FName PackageName = ObservedClass.GetLongPackageFName();
60     Объявляет — bool bRemove = !!Algo::FindByPredicate(Packages, [PackageName](const UPackage* Package) { return PackageName == Package->GetFName(); });
65     Если (bRemove)
67       Вызывает UE_LOGF(LogMass, Log, "%s: removed observer %ls (%ls)", __FUNCTION__, *ObservedClass.ToString(), *PackageName.ToString())
68       Вызывает ObserverIt.RemoveCurrent()
72   Если (ObserverClasses.Num() == 0)
74     Вызывает MapIt.RemoveCurrent()
```

<a id="sym-1459219"></a>

## UMassObserverRegistry::OnModulePackagesUnloaded::__anon22a487880102::__anon22a487880202

Source/Runtime/MassEntity/Private/MassObserverRegistry.cpp, строка 61 · function

```
UMassObserverRegistry::OnModulePackagesUnloaded::__anon22a487880102::__anon22a487880202(const UPackage* Package)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [PackageName]
62 Возвращает PackageName == Package->GetFName()
```

<a id="sym-1459220"></a>

## UE::Mass::FProcessingContext::~FProcessingContext

Source/Runtime/MassEntity/Private/MassProcessingContext.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Mass::FProcessingContext::~FProcessingContext()
```

AST · строки 9–31

```
11 Если (ExecutionContextPtr)
13   Вызывает checkf(ExecutionContextPtr->GetSharedDeferredCommandBuffer(), TEXT("A valid execution context without a valid command buffer is unexpected"))
14   Вызывает checkf(ExecutionContextPtr->GetSharedDeferredCommandBuffer() == CommandBuffer , TEXT("Hosted Execution Context's command buffer is not the same as FProcessingContext's command buffer. " "This is not supposed to happen. Make sure FProcessingContext.CommandBuffer never gets assigned after FMassExecutionContext's creation"))
18   Вызывает ensure(!CommandBuffer->IsFlushing())
20   Если (bFlushCommandBuffer)
22     Вызывает EntityManager->FlushCommands(CommandBuffer)
24   Иначе
26     Вызывает EntityManager->AppendCommands(CommandBuffer)
29   Вызывает ExecutionContextPtr->~FMassExecutionContext()
```

<a id="sym-1459221"></a>

## FMassProcessingPhase::FMassProcessingPhase

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 58 · function

```
FMassProcessingPhase::FMassProcessingPhase()
```

AST · строки 58–63

```
60 Записывает в bCanEverTick значение true
61 Записывает в bStartWithTickEnabled значение false
62 Записывает в SupportedTickTypes значение (1 << LEVELTICK_All) | (1 << LEVELTICK_TimeOnly)
```

<a id="sym-1459222"></a>

## FMassProcessingPhase::ExecuteTick

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 65 · function

```
void FMassProcessingPhase::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 65–175

```
67 Если (ShouldTick(TickType) == false)
69   Завершает вызов без значения
72 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_PhaseTick)
73 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_Total)
75 Вызывает checkf(PhaseManager, TEXT("Manager is null which is not a supported case. Either this FMassProcessingPhase has not been initialized properly or it's been left dangling after the FMassProcessingPhase owner got destroyed."))
77 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FMassProcessingPhase::ExecuteTick %s"), *UEnum::GetValueAsString(Phase)))
79 Вызывает PhaseManager->OnPhaseStart(*this)
81 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PhaseStartDelegate"))
82 Вызывает OnPhaseStart.Broadcast(DeltaTime)
85 Вызывает check(PhaseProcessor)
87 Объявляет — FMassEntityManager& EntityManager = PhaseManager->GetEntityManagerRef();
89 Записывает в bIsDuringMassProcessing значение true
91 Если (bRunInParallelMode && UE::Mass::Tweakables::bUseProcessingQueue && PhaseManager->IsPaused() == false)
93   Записывает в ObserversLockPtr значение EntityManager.GetOrMakeObserversLock().ToSharedPtr()
94   Объявляет — bool bWorkRequested = false;
95   Если (PhaseProcessor->IsEmpty() == false)
97     Объявляет — FMassProcessingContext Context(EntityManager, DeltaTime);
98     Объявляет — auto OnProcessingDone = [this, DeltaTime]() { OnParallelExecutionDone(DeltaTime); };
102     Объявляет — auto OnPreCommandFlush = [this]() { bIsDuringMassProcessing = false; ObserversLockPtr = nullptr; };
107     Объявляет — const FGraphEventRef CleanupEvent = ProcessingQueue.Execute_GetEventRef(MoveTemp(Context), OnProcessingDone, CurrentThread, OnPreCommandFlush);
108     Если (CleanupEvent.IsValid())
110       Вызывает MyCompletionGraphEvent->DontCompleteUntil(CleanupEvent)
111       Записывает в bWorkRequested значение true
114   Если (bWorkRequested == false)
116     Записывает в ObserversLockPtr значение nullptr
117     Вызывает OnParallelExecutionDone(DeltaTime)
120 Иначе
120   Если (bRunInParallelMode && PhaseManager->IsPaused() == false)
122     Объявляет — bool bWorkRequested = false;
123     Если (PhaseProcessor->IsEmpty() == false)
125       Записывает в ObserversLockPtr значение EntityManager.GetOrMakeObserversLock().ToSharedPtr()
126       Объявляет — FMassProcessingContext Context(EntityManager, DeltaTime);
128       Объявляет — auto OnProcessingDone = [this, DeltaTime]() { OnParallelExecutionDone(DeltaTime); };
133       Объявляет — auto OnPreCommandFlush = [this]() { ObserversLockPtr = nullptr; };
138       Объявляет — const FGraphEventRef PipelineCompletionEvent = UE::Mass::Executor::TriggerParallelTasks(*PhaseProcessor, MoveTemp(Context), OnProcessingDone, CurrentThread, OnPreCommandFlush);
140       Если (PipelineCompletionEvent.IsValid())
142         Вызывает MyCompletionGraphEvent->DontCompleteUntil(PipelineCompletionEvent)
143         Записывает в bWorkRequested значение true
146     Если (bWorkRequested == false)
148       Записывает в ObserversLockPtr значение nullptr
149       Вызывает OnParallelExecutionDone(DeltaTime)
152   Иначе
154     Если (PhaseManager->IsPaused() == false)
156       Записывает в ObserversLockPtr значение EntityManager.GetOrMakeObserversLock().ToSharedPtr()
160       Объявляет — FMassProcessingContext Context(EntityManager, DeltaTime);
161       Вызывает UE::Mass::Executor::Run(*PhaseProcessor, Context)
164       Записывает в ObserversLockPtr значение nullptr
168     Записывает в bIsDuringMassProcessing значение false
170     Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PhaseEndDelegate"))
171     Вызывает OnPhaseEnd.Broadcast(DeltaTime)
173     Вызывает PhaseManager->OnPhaseEnd(*this)
```

<a id="sym-1459223"></a>

## FMassProcessingPhase::ExecuteTick::__anon8237c4d00102

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 99 · function

```
FMassProcessingPhase::ExecuteTick::__anon8237c4d00102()
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this, DeltaTime]
100 Вызывает OnParallelExecutionDone(DeltaTime)
```

<a id="sym-1459224"></a>

## FMassProcessingPhase::ExecuteTick::__anon8237c4d00202

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 103 · function

```
FMassProcessingPhase::ExecuteTick::__anon8237c4d00202()
```

Лямбда AST · строки 103–106

```
102 Захват лямбды — [this]
104 Записывает в bIsDuringMassProcessing значение false
105 Записывает в ObserversLockPtr значение nullptr
```

<a id="sym-1459225"></a>

## FMassProcessingPhase::ExecuteTick::__anon8237c4d00302

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 129 · function

```
FMassProcessingPhase::ExecuteTick::__anon8237c4d00302()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [this, DeltaTime]
130 Вызывает OnParallelExecutionDone(DeltaTime)
```

<a id="sym-1459226"></a>

## FMassProcessingPhase::ExecuteTick::__anon8237c4d00402

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 134 · function

```
FMassProcessingPhase::ExecuteTick::__anon8237c4d00402()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Записывает в ObserversLockPtr значение nullptr
```

<a id="sym-1459227"></a>

## FMassProcessingPhase::OnParallelExecutionDone

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 177 · function

```
void FMassProcessingPhase::OnParallelExecutionDone(const float DeltaTime)
```

AST · строки 177–187

```
179 Записывает в bIsDuringMassProcessing значение false
180 Записывает в ObserversLockPtr значение nullptr
182 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PhaseEndDelegate"))
183 Вызывает OnPhaseEnd.Broadcast(DeltaTime)
185 Вызывает check(PhaseManager)
186 Вызывает PhaseManager->OnPhaseEnd(*this)
```

<a id="sym-1459228"></a>

## FMassProcessingPhase::DiagnosticMessage

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 189 · function

```
FString FMassProcessingPhase::DiagnosticMessage()
```

AST · строки 189–192

```
191 Возвращает (PhaseManager ? PhaseManager->GetName() : TEXT("NULL-MassProcessingPhaseManager")) + TEXT("[ProcessingPhaseTick]")
```

<a id="sym-1459229"></a>

## FMassProcessingPhase::DiagnosticContext

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 194 · function

```
FName FMassProcessingPhase::DiagnosticContext(bool bDetailed)
```

Возвращает результат TEXT с аргументами "MassProcessingPhase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает TEXT("MassProcessingPhase")
```

<a id="sym-1459230"></a>

## FMassProcessingPhase::Initialize

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 199 · function

```
void FMassProcessingPhase::Initialize(FMassProcessingPhaseManager & InPhaseManager,const EMassProcessingPhase InPhase,const ETickingGroup InTickGroup,UMassCompositeProcessor & InPhaseProcessor)
```

AST · строки 199–205

```
201 Записывает в PhaseManager значение &InPhaseManager
202 Записывает в Phase значение InPhase
203 Записывает в TickGroup значение InTickGroup
204 Записывает в PhaseProcessor значение &InPhaseProcessor
```

<a id="sym-1459231"></a>

## FMassPhaseProcessorConfigurationHelper::Configure

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 210 · function

```
void FMassPhaseProcessorConfigurationHelper::Configure(TArrayView<UMassProcessor * const> DynamicProcessors,TArray<TWeakObjectPtr<UMassProcessor>> & InOutRemovedDynamicProcessors,EProcessorExecutionFlags InWorldExecutionFlags,const TSharedRef<FMassEntityManager> & EntityManager,FMassProcessorDependencySolver::FResult & InOutOptionalResult)
```

AST · строки 210–291

```
214 Объявляет — FMassRuntimePipeline TmpPipeline(PhaseProcessor.GetChildProcessorsView(), InWorldExecutionFlags);
216 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_PhaseConfigurePipelineCreation)
222 Вызывает TmpPipeline.AppendProcessors(InOutOptionalResult.PrunedProcessors)
223 Вызывает InOutOptionalResult.Reset()
225 Если (TmpPipeline.Num())
231   Цикл — for (int32 Index = InOutRemovedDynamicProcessors.Num() - 1; Index >= 0; --Index)
233     Если (const UMassProcessor* RemovedProcessor = InOutRemovedDynamicProcessors[Index].Get())
235       Если (TmpPipeline.RemoveProcessor(*RemovedProcessor) == false)
237         Переходит к следующей итерации — continue;
240     Вызывает InOutRemovedDynamicProcessors.RemoveAtSwap(Index, 1, EAllowShrinking::No)
244 Перебор — for (UMassProcessor* Processor : DynamicProcessors)
246   Вызывает checkf(Processor != nullptr, TEXT("Dynamic processor provided to MASS is null."))
247   Если (Processor->GetProcessingPhase() == Phase)
249     Вызывает TmpPipeline.AppendUniqueProcessor(*Processor)
253 Объявляет — UObject* Owner = EntityManager->GetOwner();
254 Вызывает check(Owner)
256 Вызывает TmpPipeline.AppendUniqueRuntimeProcessorCopies(PhaseConfig.ProcessorCDOs, *Owner, EntityManager)
259 Объявляет — TArray<FMassProcessorOrderInfo> SortedProcessors;
260 Объявляет — FMassProcessorDependencySolver Solver(TmpPipeline.GetMutableProcessors(), bIsGameRuntime);
262 Вызывает Solver.ResolveDependencies(SortedProcessors, EntityManager, &InOutOptionalResult)
264 Вызывает PhaseProcessor.UpdateProcessorsCollection(SortedProcessors, InWorldExecutionFlags)
266 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
267   Перебор — for (const FMassProcessorOrderInfo& ProcessorOrderInfo : SortedProcessors)
269     Вызывает TmpPipeline.RemoveProcessor(*ProcessorOrderInfo.Processor)
272   Если (TmpPipeline.Num())
274     Вызывает UE_VLOG_UELOG(&PhaseProcessor, LogMass, Verbose, TEXT("Discarding processors due to not having anything to do (no relevant Archetypes):"))
275     Перебор — for (UMassProcessor* Processor : TmpPipeline.GetProcessors())
277       Вызывает UE_VLOG_UELOG(&PhaseProcessor, LogMass, Verbose, TEXT("\t%s"), *Processor->GetProcessorName())
282 Если (Solver.IsSolvingForSingleThread() == false)
284   Вызывает PhaseProcessor.BuildFlatProcessingGraph(SortedProcessors)
287 Если (bInitializeCreatedProcessors)
289   Вызывает PhaseProcessor.InitializeInternal(ProcessorOuter, EntityManager)
```

<a id="sym-1459232"></a>

## FMassProcessingPhaseManager::FPhaseGraphBuildState::Reset

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 296 · function

```
void FMassProcessingPhaseManager::FPhaseGraphBuildState::Reset()
```

Границы Ctags · строки 296–300

```
298 Вызывает LastResult.Reset()
299 Записывает в bInitialized значение false
```

<a id="sym-1459233"></a>

## FMassProcessingPhaseManager::FMassProcessingPhaseManager

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 305 · function

```
FMassProcessingPhaseManager::FMassProcessingPhaseManager(EProcessorExecutionFlags InProcessorExecutionFlags)
```

AST · строки 305–312

```
306 Инициализирует — : ProcessorExecutionFlags(InProcessorExecutionFlags)
308 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
309   Записывает в OnDebugEntityManagerInitializedHandle значение FMassDebugger::OnEntityManagerInitialized.AddRaw(this, &FMassProcessingPhaseManager::OnDebugEntityManagerInitialized)
310   Записывает в OnDebugEntityManagerDeinitializedHandle значение FMassDebugger::OnEntityManagerInitialized.AddRaw(this, &FMassProcessingPhaseManager::OnDebugEntityManagerDeinitialized)
```

<a id="sym-1459234"></a>

## FMassProcessingPhaseManager::Initialize

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 314 · function

```
void FMassProcessingPhaseManager::Initialize(UObject & InOwner,TConstArrayView<FMassProcessingPhaseConfig> InProcessingPhasesConfig,const FString & DependencyGraphFileName)
```

AST · строки 314–350

```
316 Объявляет — UWorld* World = InOwner.GetWorld();
318 Записывает в Owner значение &InOwner
319 Записывает в ProcessingPhasesConfig значение InProcessingPhasesConfig
321 Записывает в ProcessorExecutionFlags значение UE::Mass::Utils::DetermineProcessorExecutionFlags(World, ProcessorExecutionFlags)
322 Объявляет — const uint8 SupportedTickTypes = UE::Mass::Utils::DetermineProcessorSupportedTickTypes(World);
324 Цикл — for (int32 PhaseAsInt = 0; PhaseAsInt < static_cast<int32>(EMassProcessingPhase::MAX); ++PhaseAsInt)
326   Объявляет — const EMassProcessingPhase Phase = static_cast<EMassProcessingPhase>(PhaseAsInt);
327   Объявляет — FMassProcessingPhase& ProcessingPhase = ProcessingPhases[PhaseAsInt];
329   Объявляет — UMassCompositeProcessor* PhaseProcessor = NewObject<UMassCompositeProcessor>(&InOwner, UMassCompositeProcessor::StaticClass() , *FString::Printf(TEXT("ProcessingPhase_%s"), *UEnum::GetDisplayValueAsText(Phase).ToString()));
332   Вызывает check(PhaseProcessor)
333   Вызывает ProcessingPhase.Initialize(*this, Phase, UE::Mass::Private::PhaseToTickingGroup[PhaseAsInt], *PhaseProcessor)
334   Записывает в ProcessingPhase.SupportedTickTypes значение SupportedTickTypes
336   Вызывает REDIRECT_OBJECT_TO_VLOG(PhaseProcessor, &InOwner)
337   Вызывает PhaseProcessor->SetProcessingPhase(Phase)
338   Вызывает PhaseProcessor->SetGroupName(FName(FString::Printf(TEXT("%s Group"), *UEnum::GetDisplayValueAsText(Phase).ToString())))
340   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
341     Объявляет — FStringOutputDevice Ar;
342     Вызывает PhaseProcessor->DebugOutputDescription(Ar)
343     Вызывает UE_VLOG(&InOwner, LogMass, Log, TEXT("Setting new group processor for phase %s:\n%s"), *UEnum::GetValueAsString(Phase), *Ar)
347 Записывает в bIsAllowedToTick значение true
349 Вызывает UE_LOGF(LogMass, Log, "FMassProcessingPhaseManager::Initialize complete. bUseProcessingQueue=%ls", UE::Mass::Tweakables::bUseProcessingQueue ? TEXT("true") : TEXT("false"))
```

<a id="sym-1459235"></a>

## FMassProcessingPhaseManager::Deinitialize

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 352 · function

```
void FMassProcessingPhaseManager::Deinitialize()
```

AST · строки 352–376

```
354 Перебор — for (FMassProcessingPhase& Phase : ProcessingPhases)
356   Записывает в Phase.PhaseProcessor значение nullptr
359 Вызывает DynamicProcessors.Reset()
361 Перебор — for (FPhaseGraphBuildState& GraphBuildState : ProcessingGraphBuildStates)
363   Вызывает GraphBuildState.Reset()
368 Объявляет — FDynamicProcessorOperation DummyElement;
369 Перебор — for (TMpscQueue<FDynamicProcessorOperation>& Queue : PendingDynamicProcessors)
371   Цикл с условием — while (Queue.Dequeue(DummyElement))
```

<a id="sym-1459236"></a>

## FMassProcessingPhaseManager::TriggerPhase

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 378 · function

```
const FGraphEventRef & FMassProcessingPhaseManager::TriggerPhase(const EMassProcessingPhase Phase,const float DeltaTime,const FGraphEventRef & MyCompletionGraphEvent,ENamedThreads::Type CurrentThread)
```

Границы Ctags · строки 378–389

```
381 Вызывает check(Phase != EMassProcessingPhase::MAX)
383 Если (bIsAllowedToTick)
385   Вызывает ProcessingPhases[static_cast<int32>(Phase)].ExecuteTick(DeltaTime, LEVELTICK_All, CurrentThread, MyCompletionGraphEvent)
388 Возвращает MyCompletionGraphEvent
```

<a id="sym-1459237"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 391 · function

```
void FMassProcessingPhaseManager::Start(UWorld & World)
```

AST · строки 391–403

```
393 Объявляет — UMassEntitySubsystem* EntitySubsystem = UWorld::GetSubsystem<UMassEntitySubsystem>(&World);
395 Если (ensure(EntitySubsystem))
397   Вызывает Start(EntitySubsystem->GetMutableEntityManager().AsShared())
399 Иначе
401   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Error, TEXT("Called %s while missing the EntitySubsystem"), ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-1459238"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 405 · function

```
void FMassProcessingPhaseManager::Start(const TSharedRef<FMassEntityManager> & InEntityManager)
```

AST · строки 405–443

```
407 Записывает в EntityManager значение InEntityManager
409 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
410   Вызывает FMassDebugger::RegisterProcessorDataProvider(TEXT("Phase-executed processors"), InEntityManager, [WeakThis = AsWeak()](TArray<const UMassProcessor*>& OutProcessors) { if (TSharedPtr<FMassProcessingPhaseManager> SharedThis = WeakThis.Pin()) { for (const FMassProcessingPhase& Phase : SharedThis->ProcessingPhases) { OutProcessors.Add(Phase.DebugGetPhaseProcessor()); OutProcessors.Append(Phase.DebugGetPhaseProcessor()->GetChildProcessorsView()); } } })
422   Вызывает FMassDebugger::RegisterProcessorDataProvider(TEXT("Pruned processors"), InEntityManager, [WeakThis = AsWeak()](TArray<const UMassProcessor*>& OutProcessors) { if (TSharedPtr<FMassProcessingPhaseManager> SharedThis = WeakThis.Pin()) { TConstArrayView<FPhaseGraphBuildState> BuildStates = SharedThis->DebugGetProcessingGraphBuildStates(); for (const FPhaseGraphBuildState& State : BuildStates) { OutProcessors.Append(ObjectPtrDecay(State.LastResult.PrunedProcessors)); } } })
435 Записывает в OnNewArchetypeHandle значение EntityManager->GetOnNewArchetypeEvent().AddRaw(this, &FMassProcessingPhaseManager::OnNewArchetype)
437 Если (UWorld* World = EntityManager->GetWorld())
439   Вызывает EnableTickFunctions(*World)
442 Записывает в bIsAllowedToTick значение true
```

<a id="sym-1459239"></a>

## FMassProcessingPhaseManager::Start::__anon8237c4d00502

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 411 · function

```
FMassProcessingPhaseManager::Start::__anon8237c4d00502(TArray<const UMassProcessor*>& OutProcessors)
```

Лямбда AST · строки 411–420

```
410 Захват лямбды — [WeakThis = AsWeak()]
412 Если (TSharedPtr<FMassProcessingPhaseManager> SharedThis = WeakThis.Pin())
414   Перебор — for (const FMassProcessingPhase& Phase : SharedThis->ProcessingPhases)
416     Вызывает OutProcessors.Add(Phase.DebugGetPhaseProcessor())
417     Вызывает OutProcessors.Append(Phase.DebugGetPhaseProcessor()->GetChildProcessorsView())
```

<a id="sym-1459240"></a>

## FMassProcessingPhaseManager::Start::__anon8237c4d00602

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 423 · function

```
FMassProcessingPhaseManager::Start::__anon8237c4d00602(TArray<const UMassProcessor*>& OutProcessors)
```

Лямбда AST · строки 423–432

```
422 Захват лямбды — [WeakThis = AsWeak()]
424 Если (TSharedPtr<FMassProcessingPhaseManager> SharedThis = WeakThis.Pin())
426   Объявляет — TConstArrayView<FPhaseGraphBuildState> BuildStates = SharedThis->DebugGetProcessingGraphBuildStates();
427   Перебор — for (const FPhaseGraphBuildState& State : BuildStates)
429     Вызывает OutProcessors.Append(ObjectPtrDecay(State.LastResult.PrunedProcessors))
```

<a id="sym-1459241"></a>

## FMassProcessingPhaseManager::AddReferencedObjects

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 445 · function

```
void FMassProcessingPhaseManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 445–469

```
447 Перебор — for (FMassProcessingPhase& Phase : ProcessingPhases)
449   Если (Phase.PhaseProcessor)
451     Вызывает Collector.AddReferencedObject(Phase.PhaseProcessor)
455 Объявляет — auto NullProcessorRemover = [](const TObjectPtr<UMassProcessor>& Processor) { return !Processor; };
460 Вызывает check(DynamicProcessors.RemoveAllSwap(NullProcessorRemover) == 0)
461 Вызывает Collector.AddStableReferenceArray(&DynamicProcessors)
464 Перебор — for (FPhaseGraphBuildState& GraphBuildState : ProcessingGraphBuildStates)
466   Вызывает check(GraphBuildState.LastResult.PrunedProcessors.RemoveAllSwap(NullProcessorRemover) == 0)
467   Вызывает Collector.AddStableReferenceArray(&GraphBuildState.LastResult.PrunedProcessors)
```

<a id="sym-1459242"></a>

## FMassProcessingPhaseManager::AddReferencedObjects::__anon8237c4d00702

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 456 · function

```
FMassProcessingPhaseManager::AddReferencedObjects::__anon8237c4d00702(const TObjectPtr<UMassProcessor>& Processor)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — []
457 Возвращает !Processor
```

<a id="sym-1459243"></a>

## FMassProcessingPhaseManager::EnableTickFunctions

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 471 · function

```
void FMassProcessingPhaseManager::EnableTickFunctions(const UWorld & World)
```

AST · строки 471–505

```
473 Вызывает check(EntityManager)
475 Объявляет — const bool bIsGameWorld = World.IsGameWorld();
477 Перебор — for (FMassProcessingPhase& Phase : ProcessingPhases)
479   Если (UE::Mass::Tweakables::bMakePrePhysicsTickFunctionHighPriority && (Phase.Phase == EMassProcessingPhase::PrePhysics))
481     Объявляет — constexpr bool bHighPriority = true;
482     Вызывает Phase.SetPriorityIncludingPrerequisites(bHighPriority)
485   Вызывает Phase.RegisterTickFunction(World.PersistentLevel)
486   Вызывает Phase.SetTickFunctionEnable(true)
487   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
488     Если (Phase.PhaseProcessor && bIsGameWorld)
491       Объявляет — FStringOutputDevice Ar;
492       Вызывает Phase.PhaseProcessor->DebugOutputDescription(Ar)
493       Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("Enabling phase %s tick:\n%s") , *UEnum::GetValueAsString(Phase.Phase), *Ar)
499 Если (bIsGameWorld)
502   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("MassProcessingPhaseManager %s.%s has been started") , *GetNameSafe(Owner.Get()), *GetName())
```

<a id="sym-1459244"></a>

## FMassProcessingPhaseManager::Stop

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 507 · function

```
void FMassProcessingPhaseManager::Stop()
```

AST · строки 507–532

```
509 Записывает в bIsAllowedToTick значение false
511 Если (EntityManager)
513   Вызывает EntityManager->GetOnNewArchetypeEvent().Remove(OnNewArchetypeHandle)
514   Вызывает EntityManager.Reset()
517 Перебор — for (FMassProcessingPhase& Phase : ProcessingPhases)
519   Вызывает Phase.SetTickFunctionEnable(false)
522 Если (UObject* LocalOwner = Owner.Get())
524   Объявляет — UWorld* World = LocalOwner->GetWorld();
525   Если (World && World->IsGameWorld())
528     Вызывает UE_VLOG_UELOG(LocalOwner, LogMass, Log, TEXT("MassProcessingPhaseManager %s.%s has been stopped") , *GetNameSafe(LocalOwner), *GetName())
```

<a id="sym-1459245"></a>

## FMassProcessingPhaseManager::Pause

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 534 · function

```
void FMassProcessingPhaseManager::Pause()
```

AST · строки 534–544

```
536 Вызывает check(IsInGameThread())
538 Если (bIsPaused == false)
540   Записывает в bIsPauseTogglePending значение true
542   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("Scheduling Pause for next FrameEnd phase"))
```

<a id="sym-1459246"></a>

## FMassProcessingPhaseManager::Resume

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 546 · function

```
void FMassProcessingPhaseManager::Resume()
```

AST · строки 546–556

```
548 Вызывает check(IsInGameThread())
550 Если (bIsPaused == true)
552   Записывает в bIsPauseTogglePending значение true
554   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("Scheduling Resume for next PrePhysics phase"))
```

<a id="sym-1459247"></a>

## FMassProcessingPhaseManager::OnPhaseStart

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 558 · function

```
void FMassProcessingPhaseManager::OnPhaseStart(FMassProcessingPhase & Phase)
```

AST с фрагментами · строки 558–642

```
560 Вызывает ensure(CurrentPhase == EMassProcessingPhase::MAX)
561 Записывает в CurrentPhase значение Phase.Phase
563 Объявляет — const int32 PhaseAsInt = static_cast<int32>(Phase.Phase);
567 Если (bIsPauseTogglePending && bIsPaused == true && PhaseAsInt == 0)
569   Записывает в bIsPaused значение false
570   Записывает в bIsPauseTogglePending значение false
572   Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("Phase Processing is now Resumed"))
576 Если (Phase.IsConfiguredForParallelMode() != UE::Mass::Tweakables::bFullyParallel)
578   Если (UE::Mass::Tweakables::bFullyParallel)
580     Вызывает Phase.ConfigureForParallelMode()
582   Иначе
584     Вызывает Phase.ConfigureForSingleThreadMode()
588 Если (PendingDynamicProcessors[PhaseAsInt].IsEmpty() == false)
590   Вызывает HandlePendingDynamicProcessorOperations(PhaseAsInt)
593 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
594   Вызывает UE_TRACE_MASS_SET_RECORDING_TIME(FObjectTrace::GetWorldElapsedTime(EntityManager->GetWorld()))
597 Вызывает UE_TRACE_MASS_PHASE_BEGIN(PhaseAsInt)
599 Если (Owner.IsValid() && ensure(Phase.Phase != EMassProcessingPhase::MAX) && (ProcessingGraphBuildStates[PhaseAsInt].bNewArchetypes || ProcessingGraphBuildStates[PhaseAsInt].bProcessorsNeedRebuild) // if not a valid index then we're not able to recalculate dependencies && ensure(ProcessingPhasesConfig.IsValidIndex(PhaseAsInt)))
605   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass Rebuild Phase Graph")
607   Объявляет — FPhaseGraphBuildState& GraphBuildState = ProcessingGraphBuildStates[PhaseAsInt];
608   Если (GraphBuildState.bInitialized == false || ProcessingGraphBuildStates[PhaseAsInt].bProcessorsNeedRebuild || FMassProcessorDependencySolver::IsResultUpToDate(GraphBuildState.LastResult, EntityManager) == false)
612     Объявляет — UMassCompositeProcessor* PhaseProcessor = ProcessingPhases[PhaseAsInt].PhaseProcessor;
613     Вызывает check(PhaseProcessor)
615     Объявляет — FMassPhaseProcessorConfigurationHelper Configurator(*PhaseProcessor, ProcessingPhasesConfig[PhaseAsInt], *Owner.Get(), Phase.Phase);
616     Вызывает Configurator.Configure(DynamicProcessors, RemovedDynamicProcessors, ProcessorExecutionFlags, EntityManager.ToSharedRef(), GraphBuildState.LastResult)
618     Записывает в GraphBuildState.bInitialized значение true
620     Если (UE::Mass::Tweakables::bUseProcessingQueue)
622       Объявляет — UE::Mass::FProcessingQueue& PhaseQueue = ProcessingPhases[PhaseAsInt].ProcessingQueue;
623       Объявляет — TConstArrayView<UMassProcessor*> Processors = PhaseProcessor->GetChildProcessorsView();
624       Вызывает PhaseQueue.SetProcessors(Processors)
627     Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
628       Объявляет — UObject* OwnerPtr = Owner.Get();
630       Вызывает UE_VLOG_UELOG(OwnerPtr, LogMass, Verbose, TEXT("Phases initialization done. Current composition:"))
632       Объявляет — FStringOutputDevice OutDescription;
633       Вызывает PhaseProcessor->DebugOutputDescription(OutDescription)
634       Вызывает UE_VLOG_UELOG(OwnerPtr, LogMass, Verbose, TEXT("--- %s"), *OutDescription)
635       Вызывает OutDescription.Reset()
639   Записывает в ProcessingGraphBuildStates[PhaseAsInt].bProcessorsNeedRebuild значение false
640   Записывает в ProcessingGraphBuildStates[PhaseAsInt].bNewArchetypes значение false
```

<a id="sym-1459248"></a>

## FMassProcessingPhaseManager::OnPhaseEnd

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 644 · function

```
void FMassProcessingPhaseManager::OnPhaseEnd(FMassProcessingPhase & Phase)
```

AST с фрагментами · строки 644–667

```
646 Вызывает ensure(CurrentPhase == Phase.Phase)
647 Вызывает UE_TRACE_MASS_PHASE_END(static_cast<int32>(CurrentPhase))
648 Записывает в CurrentPhase значение EMassProcessingPhase::MAX
652 Если (bIsPauseTogglePending && bIsPaused == false && Phase.Phase == EMassProcessingPhase::FrameEnd)
655   Записывает в bIsPaused значение true
656   Записывает в bIsPauseTogglePending значение false
658   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
659     Вызывает UE_VLOG_UELOG(Owner.Get(), LogMass, Log, TEXT("Phase Processing is now Paused"))
663 Если (GetEntityManagerRef().Defer().HasPendingCommands())
665   Вызывает GetEntityManagerRef().FlushCommands()
```

<a id="sym-1459249"></a>

## FMassProcessingPhaseManager::GetName

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 669 · function

```
FString FMassProcessingPhaseManager::GetName() const
```

AST · строки 669–672

```
671 Возвращает GetNameSafe(Owner.Get()) + TEXT("_MassProcessingPhaseManager")
```

<a id="sym-1459250"></a>

## FMassProcessingPhaseManager::RegisterDynamicProcessor

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 674 · function

```
void FMassProcessingPhaseManager::RegisterDynamicProcessor(UMassProcessor & Processor)
```

AST · строки 674–681

```
676 Если (ensureMsgf(Processor.GetProcessingPhase() != EMassProcessingPhase::MAX , TEXT("%hs, Misconfigured processor %s, marked as ProcessingPhase == MAX"), __FUNCTION__, *Processor.GetName()))
679   Вызывает PendingDynamicProcessors[static_cast<int32>(Processor.GetProcessingPhase())].Enqueue(&Processor, EDynamicProcessorOperationType::Add)
```

<a id="sym-1459251"></a>

## FMassProcessingPhaseManager::RegisterDynamicProcessorInternal

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 683 · function

```
void FMassProcessingPhaseManager::RegisterDynamicProcessorInternal(TNotNull<UMassProcessor * > Processor)
```

AST · строки 683–692

```
685 Если (Processor->IsInitialized() == false)
687   Вызывает check(EntityManager->GetOwner())
688   Вызывает Processor->CallInitialize(EntityManager->GetOwner(), EntityManager.ToSharedRef())
690 Вызывает DynamicProcessors.Add(Processor)
691 Вызывает Processor->MarkAsDynamic()
```

<a id="sym-1459252"></a>

## FMassProcessingPhaseManager::UnregisterDynamicProcessor

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 694 · function

```
void FMassProcessingPhaseManager::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

AST · строки 694–701

```
696 Если (ensureMsgf(Processor.GetProcessingPhase() != EMassProcessingPhase::MAX , TEXT("%hs, Misconfigured processor %s, marked as ProcessingPhase == MAX"), __FUNCTION__, *Processor.GetName()))
699   Вызывает PendingDynamicProcessors[static_cast<int32>(Processor.GetProcessingPhase())].Enqueue(&Processor, EDynamicProcessorOperationType::Remove)
```

<a id="sym-1459253"></a>

## FMassProcessingPhaseManager::UnregisterDynamicProcessorInternal

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 703 · function

```
void FMassProcessingPhaseManager::UnregisterDynamicProcessorInternal(TNotNull<UMassProcessor * > Processor)
```

AST · строки 703–719

```
705 Объявляет — int32 Index = INDEX_NONE;
706 Если (DynamicProcessors.Find(Processor, Index))
708   Вызывает DynamicProcessors.RemoveAtSwap(Index, 1, EAllowShrinking::No)
709   Записывает в ProcessingGraphBuildStates[static_cast<int32>(Processor->GetProcessingPhase())].bProcessorsNeedRebuild значение true
713   Вызывает RemovedDynamicProcessors.Add(Processor)
715 Иначе
717   Вызывает checkf(false, TEXT("Unable to remove Processor '%s', as it was never added or already removed."), *Processor->GetName())
```

<a id="sym-1459254"></a>

## FMassProcessingPhaseManager::HandlePendingDynamicProcessorOperations

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 721 · function

```
void FMassProcessingPhaseManager::HandlePendingDynamicProcessorOperations(const int32 PhaseIndex)
```

AST · строки 721–742

```
723 Объявляет — bool bWorkDone = false;
724 Объявляет — FDynamicProcessorOperation Operation;
725 Цикл с условием — while (PendingDynamicProcessors[PhaseIndex].Dequeue(Operation))
727   Если (Operation.Get<1>() == EDynamicProcessorOperationType::Add)
729     Вызывает RegisterDynamicProcessorInternal(Operation.Get<0>().Get())
731   Иначе
733     Вызывает UnregisterDynamicProcessorInternal(Operation.Get<0>().Get())
735   Записывает в bWorkDone значение true
738 Если (bWorkDone)
740   Записывает в ProcessingGraphBuildStates[PhaseIndex].bProcessorsNeedRebuild значение bWorkDone
```

<a id="sym-1459255"></a>

## FMassProcessingPhaseManager::OnNewArchetype

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 744 · function

```
void FMassProcessingPhaseManager::OnNewArchetype(const FMassArchetypeHandle & NewArchetype)
```

AST · строки 744–750

```
746 Перебор — for (FPhaseGraphBuildState& GraphBuildState : ProcessingGraphBuildStates)
748   Записывает в GraphBuildState.bNewArchetypes значение true
```

<a id="sym-1459256"></a>

## FMassProcessingPhaseManager::OnDebugEntityManagerInitialized

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 753 · function

```
void FMassProcessingPhaseManager::OnDebugEntityManagerInitialized(const FMassEntityManager & InEntityManager)
```

AST · строки 753–756

```
754 Пустое тело функции.
```

<a id="sym-1459257"></a>

## FMassProcessingPhaseManager::OnDebugEntityManagerDeinitialized

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 758 · function

```
void FMassProcessingPhaseManager::OnDebugEntityManagerDeinitialized(const FMassEntityManager & InEntityManager)
```

AST · строки 758–761

```
759 Пустое тело функции.
```

<a id="sym-1459258"></a>

## FMassPhaseProcessorConfigurationHelper::Configure

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 768 · function

```
void FMassPhaseProcessorConfigurationHelper::Configure(TArrayView<UMassProcessor * const> DynamicProcessors,EProcessorExecutionFlags InWorldExecutionFlags,const TSharedPtr<FMassEntityManager> & EntityManager,FMassProcessorDependencySolver::FResult * OutOptionalResult)
```

AST · строки 768–778

```
772 Если (ensureMsgf(EntityManager, TEXT("Configuring processors without a valid EntityManager is no longer supported")) && OutOptionalResult)
775   Объявляет — static TArray<TWeakObjectPtr<UMassProcessor>> DummyRemovedDynamicProcessors;
776   Вызывает Configure(DynamicProcessors, DummyRemovedDynamicProcessors, InWorldExecutionFlags, EntityManager.ToSharedRef(), *OutOptionalResult)
```

<a id="sym-1459259"></a>

## FMassProcessingPhaseManager::Start

Source/Runtime/MassEntity/Private/MassProcessingPhaseManager.cpp, строка 780 · function

```
void FMassProcessingPhaseManager::Start(const TSharedPtr<FMassEntityManager> & InEntityManager)
```

AST · строки 780–786

```
782 Если (InEntityManager)
784   Вызывает Start(InEntityManager.ToSharedRef())
```

<a id="sym-1459260"></a>

## UE::Mass::FProcessingQueueAsyncCleanup::FProcessingQueueAsyncCleanup

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 51 · function

```
UE::Mass::FProcessingQueueAsyncCleanup::FProcessingQueueAsyncCleanup(FMassExecutionContext && InExecutionContext,FMassEntityManager & InEntityManager,TFunction<void ()> InOnDoneNotification,TFunction<void ()> InOnPreCommandFlushNotification)
```

AST · строки 51–59

```
55 Инициализирует — : ExecutionContext(MoveTemp(InExecutionContext)) , OnDoneNotification(MoveTemp(InOnDoneNotification)) , OnPreCommandFlushNotification(MoveTemp(InOnPreCommandFlushNotification)) , ProcessingScope(InEntityManager.NewProcessingScope())
59 Пустое тело функции.
```

<a id="sym-1459261"></a>

## UE::Mass::FProcessingQueue::AddProcessor

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 70 · function

```
void UE::Mass::FProcessingQueue::AddProcessor(TNotNull<UMassProcessor * > InProcessor)
```

AST · строки 70–74

```
72 Вызывает Processors.AppendProcessor(*InProcessor)
73 Записывает в bProcessorListDirty значение true
```

<a id="sym-1459262"></a>

## UE::Mass::FProcessingQueue::AddProcessors

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 76 · function

```
void UE::Mass::FProcessingQueue::AddProcessors(FMassRuntimePipeline & InPipeline)
```

AST · строки 76–80

```
78 Вызывает Processors.AppendProcessors(InPipeline.GetMutableProcessors())
79 Записывает в bProcessorListDirty значение true
```

<a id="sym-1459263"></a>

## UE::Mass::FProcessingQueue::AddProcessors

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 82 · function

```
void UE::Mass::FProcessingQueue::AddProcessors(TConstArrayView<UMassProcessor * > InProcessors)
```

AST · строки 82–89

```
84 Перебор — for (UMassProcessor* Proc : InProcessors)
86   Вызывает Processors.AppendProcessor(*Proc)
88 Записывает в bProcessorListDirty значение true
```

<a id="sym-1459264"></a>

## UE::Mass::FProcessingQueue::SetProcessors

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 91 · function

```
void UE::Mass::FProcessingQueue::SetProcessors(TConstArrayView<UMassProcessor * > InProcessors)
```

AST · строки 91–101

```
93 Если (!bProcessorListDirty && Algo::Compare(Processors.GetProcessorsView(), InProcessors))
95   Завершает вызов без значения
98 Вызывает Processors.Reset()
99 Вызывает AddProcessors(InProcessors)
100 Вызывает InitQueue()
```

<a id="sym-1459265"></a>

## UE::Mass::FProcessingQueue::Execute

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 103 · function

```
void UE::Mass::FProcessingQueue::Execute(FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread,TFunction<void ()> OnPreCommandFlushNotification)
```

AST · строки 103–109

```
105 Объявляет — const bool bWasBlocking = bBlockMainThread;
106 Записывает в bBlockMainThread значение true
107 Вызывает Execute_GetEventRef(MoveTemp(ProcessingContext), OnDoneNotification, CurrentThread, OnPreCommandFlushNotification)
108 Записывает в bBlockMainThread значение bWasBlocking
```

<a id="sym-1459266"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 111 · function

```
FGraphEventRef UE::Mass::FProcessingQueue::Execute_GetEventRef(FProcessingContext && ProcessingContext,TFunction<void ()> OnDoneNotification,ENamedThreads::Type CurrentThread,TFunction<void ()> OnPreCommandFlushNotification)
```

AST · строки 111–281

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass FProcessingQueue::Execute")
115 Ветка препроцессора — #if WITH_EDITOR
119   Записывает в bBlockMainThread значение true
122 Если (bProcessorListDirty)
124   Вызывает InitQueue()
127 Объявляет — FMassExecutionContext ExecutionContext = MoveTemp(ProcessingContext).GetExecutionContext();
128 Объявляет — FMassEntityManager& EntityManager = ExecutionContext.GetEntityManagerChecked();
130 Записывает в MainThreadProcessorCount значение 0
131 Вызывает RemainingProcessorIndices.Reset()
132 Вызывает RemainingMainThreadProcessorIndices.Reset()
134 Объявляет — int32 QueueIndex = 0;
136 Перебор — for (FQueuedProcessor& QueuedProcessor : ProcessorQueue)
138   Вызывает QueuedProcessor.PrepareForExecute()
139   Ветка препроцессора — #if MASS_DO_PARALLEL
140     Если (QueuedProcessor.bRequiresGameThread)
142       Операция — MainThreadProcessorCount++
143       Вызывает RemainingMainThreadProcessorIndices.Add(QueueIndex++)
145     Иначе
147       Вызывает RemainingProcessorIndices.Add(QueueIndex++)
149     Ветка препроцессора — #else
150       Операция — MainThreadProcessorCount++
151       Вызывает RemainingMainThreadProcessorIndices.Add(QueueIndex++)
155 Вызывает PendingMainThreadProcessorCount.store(MainThreadProcessorCount)
156 Вызывает PendingProcessorCount.store(ProcessorQueue.Num())
157 Вызывает CompletedProcessorCount.store(0)
158 Ветка препроцессора — #if MASS_CONCURRENCY_STATS
159   Вызывает ActiveProcessorCount.store(0, std::memory_order_relaxed)
160   Вызывает ExecutionConcurrencyHWM.store(0, std::memory_order_relaxed)
161   Вызывает ActiveChunkCount.store(0, std::memory_order_relaxed)
162   Вызывает ExecutionChunkHWM.store(0, std::memory_order_relaxed)
165 Ветка препроцессора — #if MASS_DO_PARALLEL
166   Если (bBlockMainThread)
169     Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = EntityManager.NewProcessingScope();
171     Объявляет — UE::Tasks::FTask QueueRunner = UE::Tasks::Launch(TEXT("MassProcessingQueue Runner Task"), [this, &ExecutionContext]() { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Async Runner Task"); Run(ExecutionContext); }, LowLevelTasks::ETaskPriority::Normal);
179     Если (MainThreadProcessorCount > 0)
181       Объявляет — UE::Tasks::FTask MainThreadRunner = UE::Tasks::Launch(TEXT("Mass Main Thread Processing Task"), [this, &ExecutionContext]() { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Main-Thread Runner Task"); RunMainThread(ExecutionContext); }, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline);
190       Вызывает MainThreadRunner.Wait()
193     Вызывает QueueRunner.Wait()
195     Вызывает check(CompletedProcessorCount.load() == ProcessorQueue.Num())
198     Вызывает FinalizeAsyncCleanup(ExecutionContext, OnDoneNotification, OnPreCommandFlushNotification)
199     Объявляет — FGraphEventRef DummyEvent = FFunctionGraphTask::CreateAndDispatchWhenReady( []() { // Return a dummy event that is valid so the phase manager // doesn't take the bWorkRequested=false path. });
206     Возвращает DummyEvent
208   Иначе
210     Объявляет — TSharedPtr<FProcessingQueueAsyncCleanup> State = MakeShared<FProcessingQueueAsyncCleanup>( MoveTemp(ExecutionContext), EntityManager, MoveTemp(OnDoneNotification), MoveTemp(OnPreCommandFlushNotification));
214     Объявляет — FMassExecutionContext* StateExecutionContextPtr = &State->ExecutionContext;
216     Объявляет — FGraphEventRef RunnerEvent = FFunctionGraphTask::CreateAndDispatchWhenReady( [this, StateExecutionContextPtr]() { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Async Runner Task"); Run(*StateExecutionContextPtr); }, TStatId(), nullptr, ENamedThreads::AnyThread);
224     Если (MainThreadProcessorCount > 0)
226       Объявляет — UE::Tasks::FTask MainThreadRunner = UE::Tasks::Launch(TEXT("Mass Main Thread Processing Task"), [this, StateExecutionContextPtr]() { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Main-Thread Runner Task"); RunMainThread(*StateExecutionContextPtr); }, UE::Tasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::Inline);
235       Вызывает MainThreadRunner.Wait()
239     Объявляет — FGraphEventArray CleanupPrereqs{ RunnerEvent };
240     Объявляет — FGraphEventRef CleanupEvent = FFunctionGraphTask::CreateAndDispatchWhenReady( [this, OwnedState = MoveTemp(State)]() mutable { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue GT Cleanup"); checkf(CompletedProcessorCount.load() == ProcessorQueue.Num(), TEXT("Mass processing queue runners returned with %d of %d processors completed - a processor was lost, never dispatched, or finished without reporting"), CompletedProcessorCount.load(), ProcessorQueue.Num()); FMassExecutionContext LocalExecutionContext = MoveTemp(OwnedState->ExecutionContext); TFunction<void()> LocalOnDoneNotification = MoveTemp(OwnedState->OnDoneNotification); TFunction<void()> LocalOnPreCommandFlushNotification = MoveTemp(OwnedState->OnPreCommandFlushNotification); OwnedState.Reset(); FinalizeAsyncCleanup(LocalExecutionContext, LocalOnDoneNotification, LocalOnPreCommandFlushNotification); }, TStatId(), &CleanupPrereqs, ENamedThreads::GameThread);
259     Возвращает CleanupEvent
261   Ветка препроцессора — #else
263     Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = EntityManager.NewProcessingScope();
264     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Inline Runner")
265     Вызывает RunMainThread(ExecutionContext)
266     Вызывает checkf(CompletedProcessorCount.load() == ProcessorQueue.Num(), TEXT("Mass processing queue runners returned with %d of %d processors completed - a processor was lost, never dispatched, or finished without reporting"), CompletedProcessorCount.load(), ProcessorQueue.Num())
271     Вызывает FinalizeAsyncCleanup(ExecutionContext, OnDoneNotification, OnPreCommandFlushNotification)
272     Объявляет — FGraphEventRef DummyEvent = FFunctionGraphTask::CreateAndDispatchWhenReady( []() { // Return a dummy event that is valid so the phase manager // doesn't take the bWorkRequested=false path. });
279     Возвращает DummyEvent
```

<a id="sym-1459267"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90102

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 173 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90102()
```

Лямбда AST · строки 173–176

```
172 Захват лямбды — [this, &ExecutionContext]
174 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Async Runner Task")
175 Вызывает Run(ExecutionContext)
```

<a id="sym-1459268"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90202

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 183 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90202()
```

Лямбда AST · строки 183–186

```
182 Захват лямбды — [this, &ExecutionContext]
184 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Main-Thread Runner Task")
185 Вызывает RunMainThread(ExecutionContext)
```

<a id="sym-1459269"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90302

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 201 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90302()
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — []
201 Пустое тело функции.
```

<a id="sym-1459270"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90402

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 218 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90402()
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — [this, StateExecutionContextPtr]
219 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Async Runner Task")
220 Вызывает Run(*StateExecutionContextPtr)
```

<a id="sym-1459271"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90502

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 228 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90502()
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [this, StateExecutionContextPtr]
229 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue Main-Thread Runner Task")
230 Вызывает RunMainThread(*StateExecutionContextPtr)
```

<a id="sym-1459272"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90602

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 242 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90602()
```

Лямбда AST · строки 242–256

```
241 Захват лямбды — [this, OwnedState = MoveTemp(State)]
243 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("MassProcessingQueue GT Cleanup")
245 Вызывает checkf(CompletedProcessorCount.load() == ProcessorQueue.Num(), TEXT("Mass processing queue runners returned with %d of %d processors completed - a processor was lost, never dispatched, or finished without reporting"), CompletedProcessorCount.load(), ProcessorQueue.Num())
249 Объявляет — FMassExecutionContext LocalExecutionContext = MoveTemp(OwnedState->ExecutionContext);
250 Объявляет — TFunction<void()> LocalOnDoneNotification = MoveTemp(OwnedState->OnDoneNotification);
251 Объявляет — TFunction<void()> LocalOnPreCommandFlushNotification = MoveTemp(OwnedState->OnPreCommandFlushNotification);
253 Вызывает OwnedState.Reset()
255 Вызывает FinalizeAsyncCleanup(LocalExecutionContext, LocalOnDoneNotification, LocalOnPreCommandFlushNotification)
```

<a id="sym-1459273"></a>

## UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90702

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 274 · function

```
UE::Mass::FProcessingQueue::Execute_GetEventRef::__anona90149a90702()
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — []
274 Пустое тело функции.
```

<a id="sym-1459274"></a>

## UE::Mass::FProcessingQueue::FinalizeAsyncCleanup

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 283 · function

```
void UE::Mass::FProcessingQueue::FinalizeAsyncCleanup(FMassExecutionContext & ExecutionContext,const TFunction<void ()> & OnDoneNotification,const TFunction<void ()> & OnPreCommandFlushNotification)
```

AST · строки 283–322

```
287 Объявляет — FMassEntityManager& EntityManager = ExecutionContext.GetEntityManagerChecked();
291 Цикл с условием — while (EntityManager.IsProcessing())
293   Вызывает FPlatformProcess::YieldCycles(1)
299 Если (&ExecutionContext.Defer() != &EntityManager.Defer())
301   Вызывает ExecutionContext.Defer().MoveAppend(EntityManager.Defer())
304 Объявляет — FWriteScopeLock ScopeLock(CommandBuffersLock);
305 Цикл с условием — while (CommandBufferPool.Num() > 0)
307   Вызывает ExecutionContext.Defer().MoveAppend(*CommandBufferPool.Pop())
311 Если (OnPreCommandFlushNotification)
314   Вызывает OnPreCommandFlushNotification()
317 Вызывает ExecutionContext.SetFlushDeferredCommands(true)
318 Вызывает ExecutionContext.FlushDeferred()
320 Вызывает CommandBufferPool.Reset()
321 Вызывает OnDoneNotification()
```

<a id="sym-1459275"></a>

## UE::Mass::FProcessingQueue::Reserve

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 324 · function

```
void UE::Mass::FProcessingQueue::Reserve(int32 RequestorIndex)
```

AST · строки 324–336

```
326 Объявляет — FChangeListener Listener(QueueChangeTracker);
328 Цикл — for (;;)
330   Если (TryReserve(RequestorIndex))
332     Завершает вызов без значения
334   Вызывает Listener.WaitForChange()
```

<a id="sym-1459276"></a>

## UE::Mass::FProcessingQueue::TryReserve

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 338 · function

```
bool UE::Mass::FProcessingQueue::TryReserve(int32 RequestorIndex)
```

Возвращает результат ActiveContentionTracker.TryActivate с аргументами RequestorIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает ActiveContentionTracker.TryActivate(RequestorIndex)
```

<a id="sym-1459277"></a>

## UE::Mass::FProcessingQueue::ReleaseAndTryReserve

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 343 · function

```
bool UE::Mass::FProcessingQueue::ReleaseAndTryReserve(int32 IndexToRelease,int32 IndexToReserve)
```

AST · строки 343–351

```
348 Объявляет — FChangeScope ReleaseScope(QueueChangeTracker);
349 Вызывает ActiveContentionTracker.Deactivate(IndexToRelease)
350 Возвращает TryReserve(IndexToReserve)
```

<a id="sym-1459278"></a>

## UE::Mass::FProcessingQueue::ReleaseAndReserve

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 353 · function

```
void UE::Mass::FProcessingQueue::ReleaseAndReserve(int32 IndexToRelease,int32 IndexToReserve)
```

AST · строки 353–360

```
355 Если (ReleaseAndTryReserve(IndexToRelease, IndexToReserve))
357   Завершает вызов без значения
359 Вызывает Reserve(IndexToReserve)
```

<a id="sym-1459279"></a>

## UE::Mass::FProcessingQueue::Release

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 362 · function

```
void UE::Mass::FProcessingQueue::Release(int32 RequestorIndex)
```

AST · строки 362–367

```
365 Объявляет — FChangeScope ReleaseScope(QueueChangeTracker);
366 Вызывает ActiveContentionTracker.Deactivate(RequestorIndex)
```

<a id="sym-1459280"></a>

## UE::Mass::FProcessingQueue::GetNextReadyProcessor

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 369 · function

```
FQueuedProcessor * UE::Mass::FProcessingQueue::GetNextReadyProcessor(TArray<int32> & InOutRemainingIndices)
```

AST · строки 369–414

```
371 Перебор — for (int32 QueueIndex : InOutRemainingIndices)
373   Объявляет — FQueuedProcessor& QueuedProcessor = ProcessorQueue[QueueIndex];
374   Если (QueuedProcessor.State == FQueuedProcessor::EState::Ready)
376     Если (!ActiveContentionTracker.TryActivate(QueuedProcessor.ContentionIndex))
378       Переходит к следующей итерации — continue;
381     Объявляет — FChangeScope QueueChange(QueueChangeTracker);
383     Записывает в QueuedProcessor.State значение FQueuedProcessor::EState::Running
385     Ветка препроцессора — #if MASS_CONCURRENCY_STATS
386       Объявляет — const int32 QueueActive = ++ActiveProcessorCount;
387       Объявляет — const int32 GlobalActive = ++GActiveMassProcessorCount;
388       Вызывает TRACE_COUNTER_SET(MassProcessing_ActiveProcessors, GlobalActive)
391       Объявляет — int32 Prev = ExecutionConcurrencyHWM.load(std::memory_order_relaxed);
392       Цикл с условием — while (QueueActive > Prev && !ExecutionConcurrencyHWM.compare_exchange_weak(Prev, QueueActive, std::memory_order_relaxed))
394       Вызывает TRACE_COUNTER_SET(MassProcessing_ExecutionHWM, ExecutionConcurrencyHWM.load(std::memory_order_relaxed))
397       Объявляет — int32 Prev = GGlobalMassConcurrencyHWM.load(std::memory_order_relaxed);
398       Цикл с условием — while (QueueActive > Prev && !GGlobalMassConcurrencyHWM.compare_exchange_weak(Prev, QueueActive, std::memory_order_relaxed))
400       Вызывает TRACE_COUNTER_SET(MassProcessing_GlobalHWM, GGlobalMassConcurrencyHWM.load(std::memory_order_relaxed))
403     Операция — --PendingProcessorCount
404     Если (QueuedProcessor.bRequiresGameThread)
406       Операция — --PendingMainThreadProcessorCount
409     Вызывает InOutRemainingIndices.RemoveSingleSwap(QueueIndex, EAllowShrinking::No)
410     Возвращает &QueuedProcessor
413 Возвращает nullptr
```

<a id="sym-1459281"></a>

## UE::Mass::FActiveChunkTracker::OnSlotExhausted

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 416 · function

```
void UE::Mass::FActiveChunkTracker::OnSlotExhausted()
```

AST с фрагментами · строки 416–426

```
418 Объявляет — static std::atomic<bool> bHasWarned{false};
419 Если (!bHasWarned.exchange(true, std::memory_order_relaxed))
421   Вызывает UE_LOG(LogMass, Warning, TEXT("FActiveChunkTracker capacity (%d active chunks) reached. Caller will retry. ") TEXT("If hit regularly, raise via *.Build.cs file."), MaxActiveChunks)
```

<a id="sym-1459282"></a>

## UE::Mass::FProcessingQueue::TryActivateChunk

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 428 · function

```
bool UE::Mass::FProcessingQueue::TryActivateChunk(FQueuedChunk & InChunk,int32 DirectChunkContentionIndex)
```

AST · строки 428–458

```
431 Если (InChunk.RemainingDependencyCount > 0)
433   Возвращает false
436 Объявляет — const bool bActive = ActiveChunkContentionTracker.TryAcquireAccess(InChunk, DirectChunkContentionIndex);
437 Ветка препроцессора — #if MASS_CONCURRENCY_STATS
438   Если (bActive)
440     Объявляет — const int32 QueueActive = ++ActiveChunkCount;
441     Объявляет — const int32 GlobalActive = ++GActiveMassChunkCount;
442     Вызывает TRACE_COUNTER_SET(MassProcessing_ActiveChunks, GlobalActive)
445     Объявляет — int32 Prev = ExecutionChunkHWM.load(std::memory_order_relaxed);
446     Цикл с условием — while (QueueActive > Prev && !ExecutionChunkHWM.compare_exchange_weak(Prev, QueueActive, std::memory_order_relaxed))
448     Вызывает TRACE_COUNTER_SET(MassProcessing_ExecutionChunkHWM, ExecutionChunkHWM.load(std::memory_order_relaxed))
451     Объявляет — int32 Prev = GGlobalMassChunkHWM.load(std::memory_order_relaxed);
452     Цикл с условием — while (QueueActive > Prev && !GGlobalMassChunkHWM.compare_exchange_weak(Prev, QueueActive, std::memory_order_relaxed))
454     Вызывает TRACE_COUNTER_SET(MassProcessing_GlobalChunkHWM, GGlobalMassChunkHWM.load(std::memory_order_relaxed))
457 Возвращает bActive
```

<a id="sym-1459283"></a>

## UE::Mass::FProcessingQueue::DeactivateChunk

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 460 · function

```
void UE::Mass::FProcessingQueue::DeactivateChunk(FQueuedChunk & InChunk)
```

AST · строки 460–472

```
465 Объявляет — FChangeScope ReleaseScope(QueueChangeTracker);
466 Вызывает ActiveChunkContentionTracker.ReleaseAccess(InChunk, InChunk.QueryInfo->ChunkContentionIndex)
467 Ветка препроцессора — #if MASS_CONCURRENCY_STATS
468   Операция — --ActiveChunkCount
469   Объявляет — const int32 GlobalActive = --GActiveMassChunkCount;
470   Вызывает TRACE_COUNTER_SET(MassProcessing_ActiveChunks, GlobalActive)
```

<a id="sym-1459284"></a>

## UE::Mass::FProcessingQueue::ProcessorFinished

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 474 · function

```
void UE::Mass::FProcessingQueue::ProcessorFinished(FQueuedProcessor & CompletedProcessor)
```

AST · строки 474–498

```
476 Объявляет — FChangeScope QueueChange(QueueChangeTracker);
478 Операция — ++CompletedProcessorCount
479 Ветка препроцессора — #if MASS_CONCURRENCY_STATS
480   Операция — --ActiveProcessorCount
481   Объявляет — const int32 GlobalActive = --GActiveMassProcessorCount;
482   Вызывает TRACE_COUNTER_SET(MassProcessing_ActiveProcessors, GlobalActive)
484 Записывает в CompletedProcessor.State значение FQueuedProcessor::EState::Completed
486 Если (CompletedProcessor.DependentProcessorIndices.Num() > 0)
488   Перебор — for (int32 DependentProcessorIndex : CompletedProcessor.DependentProcessorIndices)
490     Если (ProcessorQueue[DependentProcessorIndex].RemainingDependencyCount.fetch_sub(1) == 1)
492       Вызывает check(ProcessorQueue[DependentProcessorIndex].State == FQueuedProcessor::EState::WaitingForDependencies)
493       Записывает в ProcessorQueue[DependentProcessorIndex].State значение FQueuedProcessor::EState::Ready
497 Вызывает ActiveContentionTracker.Deactivate(CompletedProcessor.ContentionIndex)
```

<a id="sym-1459285"></a>

## UE::Mass::FProcessingQueue::MakeProcessorWorker

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 500 · function

```
void UE::Mass::FProcessingQueue::MakeProcessorWorker(FMassExecutionContext & ExecutionContext,FQueuedProcessor * AssignedProcessor,bool bInLine)
```

AST · строки 500–529

```
502 Если (bInLine)
504   Если (AssignedProcessor)
506     Объявляет — FProcessorWorker ProcessorWorker(*this, ExecutionContext, true);
507     Вызывает ProcessorWorker.AssignProcessor(AssignedProcessor)
508     Вызывает ProcessorWorker.ExecuteProcessor()
511 Иначе
513   Объявляет — UE::Tasks::FTask WorkerTask = UE::Tasks::Launch(TEXT("Mass Processor Worker Task"), [this, &ExecutionContext, AssignedProcessor]() { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("Mass Processor Worker Task"); FProcessorWorker ProcessorWorker(*this, ExecutionContext); if (AssignedProcessor) { ProcessorWorker.AssignProcessor(AssignedProcessor); ProcessorWorker.ExecuteProcessor(); } }, LowLevelTasks::ETaskPriority::Normal);
527   Вызывает UE::Tasks::AddNested(WorkerTask)
```

<a id="sym-1459286"></a>

## UE::Mass::FProcessingQueue::MakeProcessorWorker::__anona90149a90802

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 515 · function

```
UE::Mass::FProcessingQueue::MakeProcessorWorker::__anona90149a90802()
```

Лямбда AST · строки 515–523

```
514 Захват лямбды — [this, &ExecutionContext, AssignedProcessor]
516 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("Mass Processor Worker Task")
517 Объявляет — FProcessorWorker ProcessorWorker(*this, ExecutionContext);
518 Если (AssignedProcessor)
520   Вызывает ProcessorWorker.AssignProcessor(AssignedProcessor)
521   Вызывает ProcessorWorker.ExecuteProcessor()
```

<a id="sym-1459287"></a>

## UE::Mass::FProcessingQueue::MakeChunkWorker

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 531 · function

```
void UE::Mass::FProcessingQueue::MakeChunkWorker(FQueuedChunk * AssignedChunk,bool bInline)
```

AST · строки 531–563

```
536 Если (bInline)
538   Объявляет — FChunkWorker ChunkWorker(*this, AssignedChunk, bInline);
539   Если (ChunkWorker.Chunk)
541     Вызывает ChunkWorker.ExecuteChunk(true)
544 Иначе
546   Объявляет — UE::Tasks::FTask WorkerTask = UE::Tasks::Launch(TEXT("Mass Chunk Worker Task"), [this, AssignedChunk]() { FChunkWorker ChunkWorker(*this, AssignedChunk); if (ChunkWorker.Chunk) { ChunkWorker.ExecuteChunk(false); } } , UE::Tasks::ETaskPriority::Normal);
558   Если (AssignedChunk && AssignedChunk->OwningProcessorWorker && AssignedChunk->OwningProcessorWorker->RunningProcessor)
560     Вызывает AssignedChunk->OwningProcessorWorker->RunningProcessor->DispatchedChunkTasks.Add(MoveTemp(WorkerTask))
```

<a id="sym-1459288"></a>

## UE::Mass::FProcessingQueue::MakeChunkWorker::__anona90149a90902

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 548 · function

```
UE::Mass::FProcessingQueue::MakeChunkWorker::__anona90149a90902()
```

Лямбда AST · строки 548–554

```
547 Захват лямбды — [this, AssignedChunk]
549 Объявляет — FChunkWorker ChunkWorker(*this, AssignedChunk);
550 Если (ChunkWorker.Chunk)
552   Вызывает ChunkWorker.ExecuteChunk(false)
```

<a id="sym-1459289"></a>

## UE::Mass::FProcessingQueue::GetOrCreateCommandBuffer

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 565 · function

```
TSharedPtr<FMassCommandBuffer> UE::Mass::FProcessingQueue::GetOrCreateCommandBuffer()
```

AST · строки 565–582

```
567 Если (CommandBuffersLock.TryWriteLock())
569   Если (CommandBufferPool.IsEmpty())
571     Вызывает CommandBuffersLock.WriteUnlock()
572     Возвращает MakeShared<FMassCommandBuffer>()
574   Объявляет — TSharedPtr<FMassCommandBuffer> CommandBuffer = CommandBufferPool.Pop();
575   Вызывает CommandBuffersLock.WriteUnlock()
576   Вызывает CommandBuffer->ForceUpdateCurrentThreadID()
577   Возвращает CommandBuffer
581 Возвращает MakeShared<FMassCommandBuffer>()
```

<a id="sym-1459290"></a>

## UE::Mass::FProcessingQueue::ReturnCommandBufferToPool

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 584 · function

```
void UE::Mass::FProcessingQueue::ReturnCommandBufferToPool(TSharedPtr<FMassCommandBuffer> & InCommandBuffer)
```

AST · строки 584–590

```
586 Объявляет — FWriteScopeLock ScopeLock(CommandBuffersLock);
587 Вызывает check(InCommandBuffer.IsValid())
588 Вызывает checkSlow(CommandBufferPool.Contains(InCommandBuffer) == false)
589 Вызывает CommandBufferPool.Add(InCommandBuffer)
```

<a id="sym-1459291"></a>

## UE::Mass::FProcessingQueue::RunMainThread

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 592 · function

```
void UE::Mass::FProcessingQueue::RunMainThread(FMassExecutionContext & ExecutionContext)
```

AST · строки 592–617

```
594 Объявляет — int32 CountRemaining = 0;
595 Объявляет — FChangeListener ChangeListener(QueueChangeTracker);
596 Тело цикла — do
598   Объявляет — FQueuedProcessor* QueuedProcessor = GetNextReadyProcessor(RemainingMainThreadProcessorIndices);
599   Если (QueuedProcessor)
601     Вызывает MakeProcessorWorker(ExecutionContext, QueuedProcessor, true)
603   Ветка препроцессора — #if MASS_DO_PARALLEL
604     Записывает в CountRemaining значение PendingMainThreadProcessorCount.load()
606     Если (QueuedProcessor == nullptr && CountRemaining > 0)
610       Вызывает ChangeListener.WaitForChange()
612     Ветка препроцессора — #else
614       Записывает в CountRemaining значение PendingProcessorCount.load()
596 Условие продолжения — (CountRemaining > 0)
```

<a id="sym-1459292"></a>

## UE::Mass::FProcessingQueue::Run

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 619 · function

```
void UE::Mass::FProcessingQueue::Run(FMassExecutionContext & ExecutionContext)
```

AST · строки 619–641

```
621 Объявляет — FChangeListener ChangeListener(QueueChangeTracker);
622 Цикл — for (;;)
625   Цикл с условием — while (PendingProcessorCount.load() > 0)
627     Объявляет — FQueuedProcessor* QueuedProcessor = GetNextReadyProcessor(RemainingProcessorIndices);
628     Если (!QueuedProcessor)
630       Выходит из ближайшего цикла или switch — break;
632     Вызывает MakeProcessorWorker(ExecutionContext, QueuedProcessor)
635   Если (IsComplete())
637     Выходит из ближайшего цикла или switch — break;
639   Вызывает ChangeListener.WaitForChange()
```

<a id="sym-1459293"></a>

## UE::Mass::FProcessingQueue::IsComplete

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 643 · function

```
bool UE::Mass::FProcessingQueue::IsComplete() const
```

AST · строки 643–646

```
645 Возвращает CompletedProcessorCount.load() == ProcessorQueue.Num()
```

<a id="sym-1459294"></a>

## UE::Mass::FProcessingQueue::ComputeGraphDepthRecursive

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 648 · function

```
int32 UE::Mass::FProcessingQueue::ComputeGraphDepthRecursive(int32 ProcessorIndex,TArray<int32> & BestDepth)
```

AST · строки 648–670

```
650 Если (BestDepth[ProcessorIndex] != -1)
652   Возвращает BestDepth[ProcessorIndex]
655 Объявляет — int32 MaxChildDepth = 0;
658 Перебор — for (int32 DependentIndex : ProcessorQueue[ProcessorIndex].DependentProcessorIndices)
660   Объявляет — int32 ChildDepth = ComputeGraphDepthRecursive(DependentIndex, BestDepth);
661   Если (ChildDepth > MaxChildDepth)
663     Записывает в MaxChildDepth значение ChildDepth
667 Объявляет — int32 MyDepth = MaxChildDepth + 1;
668 Записывает в BestDepth[ProcessorIndex] значение MyDepth
669 Возвращает MyDepth
```

<a id="sym-1459295"></a>

## UE::Mass::FProcessingQueue::InitializeExplicitDependencies

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 672 · function

```
void UE::Mass::FProcessingQueue::InitializeExplicitDependencies()
```

AST · строки 672–770

```
675 Объявляет — TMap<FName, TArray<int32>> ClassToIndices;
676 Объявляет — TMap<FName, TArray<int32>> GroupToIndices;
678 Вызывает ClassToIndices.Reserve(ProcessorQueue.Num())
679 Вызывает GroupToIndices.Reserve(ProcessorQueue.Num())
681 Цикл — for (int32 ProcessorIndex = 0; ProcessorIndex < ProcessorQueue.Num(); ++ProcessorIndex)
683   Объявляет — FQueuedProcessor& QueuedProcessor = ProcessorQueue[ProcessorIndex];
684   Вызывает QueuedProcessor.DependentProcessorIndices.Reset()
685   Записывает в QueuedProcessor.DependencyCount значение 0
686   Объявляет — const FName ClassName = QueuedProcessor.Processor->GetClass()->GetFName();
687   Вызывает ClassToIndices.FindOrAdd(ClassName).Add(ProcessorIndex)
689   Объявляет — const FName GroupName = QueuedProcessor.Processor->GetExecutionOrder().ExecuteInGroup;
690   Если (!GroupName.IsNone())
692     Вызывает GroupToIndices.FindOrAdd(GroupName).Add(ProcessorIndex)
697 Объявляет — auto AddEdge = [this](int32 FromIdx, int32 ToIdx) { if (FromIdx == INDEX_NONE || ToIdx == INDEX_NONE || FromIdx == ToIdx) { return; } FQueuedProcessor& From = ProcessorQueue[FromIdx]; FQueuedProcessor& To = ProcessorQueue[ToIdx]; if(!From.DependentProcessorIndices.Contains(ToIdx)) { From.DependentProcessorIndices.Add(ToIdx); ++To.DependencyCount; } };
714 Объявляет — auto GetIndicesForName = [&GroupToIndices, &ClassToIndices](const FName& Name) -> TSet<int32> { TSet<int32> Indices; if (const TArray<int32>* GroupMatches = GroupToIndices.Find(Name)) { for (int32 Idx : *GroupMatches) { Indices.Add(Idx); } } if (const TArray<int32>* ClassMatches = ClassToIndices.Find(Name)) { for (int32 Idx : *ClassMatches) { Indices.Add(Idx); } } return Indices; };
735 Цикл — for (int32 ProcessorIndex = 0; ProcessorIndex < ProcessorQueue.Num(); ++ProcessorIndex)
737   Объявляет — UMassProcessor* const Processor = ProcessorQueue[ProcessorIndex].Processor;
739   Объявляет — const FMassProcessorExecutionOrder& Order = Processor->GetExecutionOrder();
740   Перебор — for (const FName& BeforeName : Order.ExecuteBefore)
742     Объявляет — const TSet<int32> BeforeIndices = GetIndicesForName(BeforeName);
743     Перебор — for (int32 BeforeIndex : BeforeIndices)
745       Вызывает AddEdge(ProcessorIndex, BeforeIndex)
749   Перебор — for (const FName& AfterName : Order.ExecuteAfter)
751     Объявляет — const TSet<int32> AfterIndices = GetIndicesForName(AfterName);
752     Перебор — for (int32 AfterIndex : AfterIndices)
754       Вызывает AddEdge(AfterIndex, ProcessorIndex)
758 Если (CheckForValidDependencies())
762   Объявляет — TArray<int32> BestDepth;
763   Вызывает BestDepth.Init(-1, ProcessorQueue.Num())
765   Цикл — for (int32 i = 0; i < ProcessorQueue.Num(); ++i)
767     Записывает в ProcessorQueue[i].GraphDepth значение ComputeGraphDepthRecursive(i, BestDepth)
```

<a id="sym-1459296"></a>

## UE::Mass::FProcessingQueue::InitializeExplicitDependencies::__anona90149a90a02

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 698 · function

```
UE::Mass::FProcessingQueue::InitializeExplicitDependencies::__anona90149a90a02(int32 FromIdx, int32 ToIdx)
```

Лямбда AST · строки 698–711

```
697 Захват лямбды — [this]
699 Если (FromIdx == INDEX_NONE || ToIdx == INDEX_NONE || FromIdx == ToIdx)
701   Завершает вызов без значения
703 Объявляет — FQueuedProcessor& From = ProcessorQueue[FromIdx];
704 Объявляет — FQueuedProcessor& To = ProcessorQueue[ToIdx];
706 Если (!From.DependentProcessorIndices.Contains(ToIdx))
708   Вызывает From.DependentProcessorIndices.Add(ToIdx)
709   Операция — ++To.DependencyCount
```

<a id="sym-1459297"></a>

## UE::Mass::FProcessingQueue::InitializeExplicitDependencies::__anona90149a90b02

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 715 · function

```
TSet<int32> UE::Mass::FProcessingQueue::InitializeExplicitDependencies::__anona90149a90b02(const FName& Name)
```

Лямбда AST · строки 715–733

```
714 Захват лямбды — [&GroupToIndices, &ClassToIndices]
716 Объявляет — TSet<int32> Indices;
718 Если (const TArray<int32>* GroupMatches = GroupToIndices.Find(Name))
720   Перебор — for (int32 Idx : *GroupMatches)
722     Вызывает Indices.Add(Idx)
725 Если (const TArray<int32>* ClassMatches = ClassToIndices.Find(Name))
727   Перебор — for (int32 Idx : *ClassMatches)
729     Вызывает Indices.Add(Idx)
732 Возвращает Indices
```

<a id="sym-1459298"></a>

## UE::Mass::FProcessingQueue::CheckForValidDependencies

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 772 · function

```
bool UE::Mass::FProcessingQueue::CheckForValidDependencies()
```

AST · строки 772–810

```
774 Объявляет — const int32 NumProcessors = ProcessorQueue.Num();
775 Если (NumProcessors == 0)
777   Возвращает true
780 Объявляет — TQueue<int32> Queue;
781 Цикл — for (int32 ProcessorIndex = 0; ProcessorIndex < NumProcessors; ++ProcessorIndex)
783   Вызывает ProcessorQueue[ProcessorIndex].PrepareForExecute()
784   Если (ProcessorQueue[ProcessorIndex].RemainingDependencyCount.load() == 0)
786     Вызывает Queue.Enqueue(ProcessorIndex)
790 Объявляет — int32 Processed = 0;
791 Объявляет — int32 Index;
792 Цикл с условием — while (Queue.Dequeue(Index))
794   Операция — ++Processed
796   Объявляет — FQueuedProcessor& QueuedProcessor = ProcessorQueue[Index];
797   Перебор — for (int32 DepIndex : QueuedProcessor.DependentProcessorIndices)
799     Объявляет — FQueuedProcessor& Dep = ProcessorQueue[DepIndex];
800     Объявляет — int32 NewCount = --Dep.RemainingDependencyCount;
801     Если (NewCount == 0)
803       Вызывает Queue.Enqueue(DepIndex)
808 Вызывает checkf(Processed == NumProcessors, TEXT("Explicit dependency cycle detected."))
809 Возвращает Processed == NumProcessors
```

<a id="sym-1459299"></a>

## UE::Mass::FProcessingQueue::InitQueue

Source/Runtime/MassEntity/Private/MassProcessingQueue.cpp, строка 812 · function

```
void UE::Mass::FProcessingQueue::InitQueue()
```

AST · строки 812–878

```
814 Записывает в bProcessorListDirty значение false
815 Объявляет — const int32 ProcessorCount = Processors.Num();
817 Объявляет — int32 GlobalContendersCount = 0;
818 Объявляет — int32 DirectContendersCount = 0;
819 Вызывает ProcessorQueue.Reset(ProcessorCount)
820 Вызывает RemainingProcessorIndices.Reserve(ProcessorCount)
822 Перебор — for (UMassProcessor* Processor : Processors.GetProcessorsView())
824   Объявляет — FQueuedProcessor& QueuedProcessor = ProcessorQueue.Emplace_GetRef(Processor);
825   Записывает в QueuedProcessor.ContentionIndex значение GlobalContendersCount++
826   Цикл — for (int32 QueryIndex = 0; QueryIndex < QueuedProcessor.QueryCount; ++QueryIndex)
828     Записывает в QueuedProcessor.QueryInfos[QueryIndex].QueryContentionIndex значение GlobalContendersCount++
829     Записывает в QueuedProcessor.QueryInfos[QueryIndex].ChunkGlobalContentionIndex значение GlobalContendersCount++
830     Записывает в QueuedProcessor.QueryInfos[QueryIndex].ChunkContentionIndex значение DirectContendersCount++
832   Вызывает QueuedProcessor.InitThreadRequirement()
835 Вызывает InitializeExplicitDependencies()
838 Вызывает ContentionMatrix.Init(GlobalContendersCount)
839 Вызывает ActiveContentionTracker.Init()
841 Вызывает ChunkContentionMatrix.Init(DirectContendersCount)
842 Вызывает ActiveChunkContentionTracker.Init(ChunkContentionMatrix)
844 Цикл — for (int32 ProcessorIndexA = 0; ProcessorIndexA < ProcessorCount - 1; ++ProcessorIndexA)
846   Объявляет — FQueuedProcessor& QueuedProcessorA = ProcessorQueue[ProcessorIndexA];
848   Цикл — for (int32 ProcessorIndexB = ProcessorIndexA + 1; ProcessorIndexB < ProcessorCount; ++ProcessorIndexB)
850     Объявляет — FQueuedProcessor& QueuedProcessorB = ProcessorQueue[ProcessorIndexB];
853     Вызывает QueuedProcessorA.InitWriteContention(ContentionMatrix, QueuedProcessorB)
855     Цикл — for (int32 QueryIndexB = 0; QueryIndexB < QueuedProcessorB.QueryCount; ++QueryIndexB)
858       Вызывает QueuedProcessorB.InitWriteContention(ContentionMatrix, QueryIndexB, QueuedProcessorA)
861     Цикл — for (int32 QueryIndexA = 0; QueryIndexA < QueuedProcessorA.QueryCount; ++QueryIndexA)
864       Вызывает QueuedProcessorA.InitWriteContention(ContentionMatrix, QueryIndexA, QueuedProcessorB)
865       Цикл — for (int32 QueryIndexB = 0; QueryIndexB < QueuedProcessorB.QueryCount; ++QueryIndexB)
869         Вызывает QueuedProcessorA.InitCrossChunkWriteContention(ContentionMatrix, QueryIndexA, QueuedProcessorB, QueryIndexB)
873         Вызывает QueuedProcessorA.InitChunkWriteContention(ChunkContentionMatrix, QueryIndexA, QueuedProcessorB, QueryIndexB)
```

<a id="sym-1459300"></a>

## MassThreadTag

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 37 · function

```
const TCHAR * MassThreadTag(bool bMain)
```

AST · строки 37–40

```
39 Возвращает bMain ? TEXT("Main") : TEXT("Async")
```

<a id="sym-1459301"></a>

## MassInlineTag

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 42 · function

```
const TCHAR * MassInlineTag(bool bInline)
```

AST · строки 42–45

```
44 Возвращает bInline ? TEXT("Inline") : TEXT("Async")
```

<a id="sym-1459302"></a>

## UE::Mass::LexToString

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 85 · function

```
const TCHAR * UE::Mass::LexToString(UE::Mass::FQueuedProcessor::EState S)
```

AST · строки 85–103

```
87 Операция — using E = UE::Mass::FQueuedProcessor::EState;
88 Выбор ветви — switch (S)
90   Ветка E::WaitingForDependencies
91     Возвращает TEXT("WaitingForDependencies")
92   Ветка E::Ready
93     Возвращает TEXT("Ready")
94   Ветка E::Running
95     Возвращает TEXT("Active")
96   Ветка E::Completed
97     Возвращает TEXT("Complete")
98   Ветка E::MAX
99     Возвращает TEXT("MAX")
100   Ветка default
101     Возвращает TEXT("<Unknown>")
```

<a id="sym-1459303"></a>

## UE::Mass::LexToString

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 105 · function

```
const TCHAR * UE::Mass::LexToString(UE::Mass::FQueuedChunk::EState S)
```

AST · строки 105–121

```
107 Операция — using E = UE::Mass::FQueuedChunk::EState;
108 Выбор ветви — switch (S)
110   Ветка E::Pending
111     Возвращает TEXT("Pending")
112   Ветка E::Running
113     Возвращает TEXT("Running")
114   Ветка E::Complete
115     Возвращает TEXT("Complete")
116   Ветка E::MAX
117     Возвращает TEXT("MAX")
118   Ветка default
119     Возвращает TEXT("<Unknown>")
```

<a id="sym-1459304"></a>

## UE::Mass::FQueuedProcessor::FQueuedProcessor

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 126 · function

```
UE::Mass::FQueuedProcessor::FQueuedProcessor(TNotNull<UMassProcessor * > InProcessor)
```

AST · строки 126–164

```
127 Инициализирует — : Processor(InProcessor)
129 Записывает в bAggregateRequirements значение Processor->bAggregateRequirements
130 Записывает в QueryCount значение Processor->OwnedQueries.Num()
132 Перебор — for (const FElementBitSet& Composition : Processor->GetProcessorEntityCreationRequirements().GetCompositions())
134   Обновляет DataAccess.IndirectWritesElements операцией += с Composition
137 Записывает в DataAccess.WritesSubsystems значение Processor->GetProcessorRequirements().GetRequiredMutableSubsystems()
138 Записывает в DataAccess.ReadsSubsystems значение Processor->GetProcessorRequirements().GetRequiredConstSubsystems() + DataAccess.WritesSubsystems
140 Вызывает QueryInfos.SetNum(QueryCount)
142 Цикл — for (int32 QueryIndex = 0; QueryIndex < QueryCount; ++QueryIndex)
144   Записывает в QueryInfos[QueryIndex].SourceQuery значение Processor->OwnedQueries[QueryIndex]
145   Вызывает QueryInfos[QueryIndex].DataAccess.SetFragmentWriteRequirements(*Processor->OwnedQueries[QueryIndex])
146   Записывает в QueryInfos[QueryIndex].DataAccess.IndirectWritesElements значение Processor->OwnedQueries[QueryIndex]->GetIndirectReadWriteFragments()
147   Записывает в QueryInfos[QueryIndex].DataAccess.IndirectReadsElements значение Processor->OwnedQueries[QueryIndex]->GetIndirectReadOnlyFragments() + QueryInfos[QueryIndex].DataAccess.IndirectWritesElements
148   Записывает в QueryInfos[QueryIndex].DataAccess.WritesSubsystems значение Processor->OwnedQueries[QueryIndex]->GetRequiredMutableSubsystems()
149   Записывает в QueryInfos[QueryIndex].DataAccess.ReadsSubsystems значение Processor->OwnedQueries[QueryIndex]->GetRequiredConstSubsystems() + QueryInfos[QueryIndex].DataAccess.WritesSubsystems
151   Если (bAggregateRequirements)
153     Вызывает DataAccess.Add(QueryInfos[QueryIndex].DataAccess)
157 Если (bAggregateRequirements)
159   Перебор — for (FQueryInfo& Info : QueryInfos)
161     Вызывает Info.DataAccess.Add(DataAccess)
```

<a id="sym-1459305"></a>

## UE::Mass::FQueuedProcessor::PrepareForExecute

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 166 · function

```
void UE::Mass::FQueuedProcessor::PrepareForExecute()
```

AST · строки 166–171

```
168 Вызывает RemainingDependencyCount.store(DependencyCount)
169 Записывает в State значение DependencyCount == 0 ? EState::Ready : EState::WaitingForDependencies
170 Записывает в CurrentQueryIndex значение QueryCount > 0 ? 0 : INDEX_NONE
```

<a id="sym-1459306"></a>

## UE::Mass::FQueuedProcessor::GetCurrentQueryInfo

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 173 · function

```
const FQueryInfo & UE::Mass::FQueuedProcessor::GetCurrentQueryInfo() const
```

Возвращает результат индексирования QueryInfos значением CurrentQueryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа QueryInfos.

Границы Ctags · строки 173–176

```
175 Возвращает QueryInfos[CurrentQueryIndex]
```

<a id="sym-1459307"></a>

## UE::Mass::FQueuedProcessor::InitThreadRequirement

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 178 · function

```
void UE::Mass::FQueuedProcessor::InitThreadRequirement()
```

AST · строки 178–201

```
180 Записывает в bRequiresGameThread значение Processor->DoesRequireGameThreadExecution() || Processor->ProcessorRequirements.DoesRequireGameThreadExecution()
182 Цикл — for (int QueryIndex = 0; QueryIndex < Processor->OwnedQueries.Num(); ++QueryIndex)
184   Объявляет — FQueryInfo& Info = QueryInfos[QueryIndex];
185   Объявляет — FMassEntityQuery& Query = *(Processor->OwnedQueries[QueryIndex]);
187   Записывает в Info.bChunksRequireGameThread значение Query.DoesRequireGameThreadExecution()
188   Если (bAggregateThreadRequirements)
190     Обновляет bRequiresGameThread операцией |= с Info.bChunksRequireGameThread
193 Если (bAggregateThreadRequirements)
195   Перебор — for (FQueryInfo& Info : QueryInfos)
197     Записывает в Info.bChunksRequireGameThread значение bRequiresGameThread
```

<a id="sym-1459308"></a>

## UE::Mass::FQueuedProcessor::InitWriteContention

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 203 · function

```
void UE::Mass::FQueuedProcessor::InitWriteContention(FContentionMatrix & ContentionMatrix,FQueuedProcessor & Other)
```

AST · строки 203–222

```
205 Если (Processor == Other.Processor)
207   Завершает вызов без значения
210 Если (DataAccess.SubsystemsCollide(Other.DataAccess))
212   Вызывает ContentionMatrix.SetMutual(ContentionIndex, Other.ContentionIndex)
213   Завершает вызов без значения
217 Если (Processor->GetProcessorEntityCreationRequirements().HasAny(Other.Processor->GetProcessorEntityCreationRequirements()))
219   Вызывает ContentionMatrix.SetMutual(ContentionIndex, Other.ContentionIndex)
220   Завершает вызов без значения
```

<a id="sym-1459309"></a>

## UE::Mass::FQueuedProcessor::InitWriteContention

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 224 · function

```
void UE::Mass::FQueuedProcessor::InitWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other)
```

AST · строки 224–254

```
226 Объявляет — FMassEntityQuery* Query = Processor->OwnedQueries[MyQueryIndex];
229 Если (QueryInfos[MyQueryIndex].DataAccess.SubsystemsCollide(Other.DataAccess))
232   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.ContentionIndex)
233   Завершает вызов без значения
237 Перебор — for (const FMassElementBitSet& Composition : Other.Processor->GetProcessorEntityCreationRequirements().GetCompositions())
239   Если (Query->DoesArchetypeMatchRequirements(Composition))
242     Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.ContentionIndex)
243     Завершает вызов без значения
248 Если (Other.Processor->GetProcessorEntityCreationRequirements().HasAny(Query->GetEntityCreationRequirements()))
251   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.ContentionIndex)
252   Завершает вызов без значения
```

<a id="sym-1459310"></a>

## UE::Mass::FQueuedProcessor::InitCrossChunkWriteContention

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 256 · function

```
void UE::Mass::FQueuedProcessor::InitCrossChunkWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other,int32 OtherQueryIndex)
```

AST · строки 256–344

```
258 Объявляет — FMassEntityQuery* QueryA = Processor->OwnedQueries[MyQueryIndex];
259 Объявляет — FMassEntityQuery* QueryB = Other.Processor->OwnedQueries[OtherQueryIndex];
260 Объявляет — const FDataAccess& DataA = QueryInfos[MyQueryIndex].DataAccess;
261 Объявляет — const FDataAccess& DataB = Other.QueryInfos[OtherQueryIndex].DataAccess;
264 Если (DataA.SubsystemsCollide(DataB))
267   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
268   Завершает вызов без значения
272 Перебор — for (const FMassElementBitSet& Composition : QueryA->GetEntityCreationRequirements().GetCompositions())
274   Если (QueryB->DoesArchetypeMatchRequirements(Composition))
277     Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
278     Завершает вызов без значения
283 Перебор — for (const FMassElementBitSet& Composition : QueryB->GetEntityCreationRequirements().GetCompositions())
285   Если (QueryA->DoesArchetypeMatchRequirements(Composition))
288     Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
289     Завершает вызов без значения
294 Если (QueryA->GetEntityCreationRequirements().HasAny(QueryB->GetEntityCreationRequirements()))
297   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
298   Завершает вызов без значения
302 Если (DataA.IndirectWritesElements.HasAny(DataB.IndirectWritesElements) || DataA.IndirectWritesElements.HasAny(DataB.IndirectReadsElements) || DataB.IndirectWritesElements.HasAny(DataA.IndirectReadsElements))
307   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
308   Завершает вызов без значения
312 Если (DataA.IndirectWritesElements.HasAny(DataB.DirectReadsElements) || DataB.IndirectWritesElements.HasAny(DataA.DirectReadsElements) || DataA.IndirectWritesElements.HasAny(DataB.DirectWritesElements) || DataB.IndirectWritesElements.HasAny(DataA.DirectWritesElements))
318   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
319   Завершает вызов без значения
323 Если (DataA.DirectWritesElements.HasAny(DataB.IndirectReadsElements) || DataB.DirectWritesElements.HasAny(DataA.IndirectReadsElements))
327   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
328   Завершает вызов без значения
332 Если (UE::Mass::Tweakables::bForceInlineProcessorExecution)
334   Если (DataA.DirectWritesElements.HasAny(DataB.DirectReadsElements) || DataB.DirectWritesElements.HasAny(DataA.DirectReadsElements))
337     Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkGlobalContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkGlobalContentionIndex)
338     Завершает вызов без значения
```

<a id="sym-1459311"></a>

## UE::Mass::FQueuedProcessor::InitChunkWriteContention

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 346 · function

```
void UE::Mass::FQueuedProcessor::InitChunkWriteContention(FContentionMatrix & ContentionMatrix,int32 MyQueryIndex,FQueuedProcessor & Other,int32 OtherQueryIndex)
```

AST · строки 346–361

```
350 Объявляет — const FDataAccess& DataA = QueryInfos[MyQueryIndex].DataAccess;
351 Объявляет — const FDataAccess& DataB = Other.QueryInfos[OtherQueryIndex].DataAccess;
353 Если (DataA.DirectWritesElements.HasAny(DataB.DirectReadsElements) || DataB.DirectWritesElements.HasAny(DataA.DirectReadsElements))
356   Вызывает ContentionMatrix.SetMutual(QueryInfos[MyQueryIndex].ChunkContentionIndex, Other.QueryInfos[OtherQueryIndex].ChunkContentionIndex)
357   Завершает вызов без значения
```

<a id="sym-1459312"></a>

## UE::Mass::FDataAccess::Add

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 366 · function

```
void UE::Mass::FDataAccess::Add(const FDataAccess & Other)
```

AST · строки 366–374

```
368 Обновляет DirectReadsElements операцией += с Other.DirectReadsElements
369 Обновляет DirectWritesElements операцией += с Other.DirectWritesElements
370 Обновляет IndirectReadsElements операцией += с Other.IndirectReadsElements
371 Обновляет IndirectWritesElements операцией += с Other.IndirectWritesElements
372 Обновляет ReadsSubsystems операцией += с Other.ReadsSubsystems
373 Обновляет WritesSubsystems операцией += с Other.WritesSubsystems
```

<a id="sym-1459313"></a>

## UE::Mass::FDataAccess::SubsystemsCollide

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 376 · function

```
bool UE::Mass::FDataAccess::SubsystemsCollide(const FDataAccess & Other) const
```

AST · строки 376–382

```
379 Возвращает WritesSubsystems.HasAny(Other.WritesSubsystems) || WritesSubsystems.HasAny(Other.ReadsSubsystems) || Other.WritesSubsystems.HasAny(ReadsSubsystems)
```

<a id="sym-1459314"></a>

## UE::Mass::FDataAccess::CollidesWithIndirect

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 384 · function

```
bool UE::Mass::FDataAccess::CollidesWithIndirect(const FDataAccess & Other) const
```

AST · строки 384–402

```
387 Объявляет — const bool bIvI = IndirectWritesElements.HasAny(Other.IndirectWritesElements) || IndirectWritesElements.HasAny(Other.IndirectReadsElements) || Other.IndirectWritesElements.HasAny(IndirectReadsElements);
392 Объявляет — const bool bIvD = IndirectWritesElements.HasAny(Other.DirectReadsElements) || Other.IndirectWritesElements.HasAny(DirectReadsElements) || IndirectWritesElements.HasAny(Other.DirectWritesElements) || Other.IndirectWritesElements.HasAny(DirectWritesElements);
398 Объявляет — const bool bDvI = DirectWritesElements.HasAny(Other.IndirectReadsElements) || Other.DirectWritesElements.HasAny(IndirectReadsElements);
401 Возвращает bIvI || bIvD || bDvI
```

<a id="sym-1459315"></a>

## UE::Mass::FDataAccess::CollidesWithDirect

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 404 · function

```
bool UE::Mass::FDataAccess::CollidesWithDirect(const FDataAccess & Other) const
```

AST · строки 404–410

```
406 Объявляет — const bool bDvD = DirectWritesElements.HasAny(Other.DirectReadsElements) || DirectWritesElements.HasAny(Other.DirectWritesElements) || Other.DirectWritesElements.HasAny(DirectReadsElements);
409 Возвращает bDvD
```

<a id="sym-1459316"></a>

## UE::Mass::FDataAccess::SetFragmentWriteRequirements

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 412 · function

```
void UE::Mass::FDataAccess::SetFragmentWriteRequirements(const FMassFragmentRequirements & FragmentRequirements)
```

AST · строки 412–440

```
414 Объявляет — auto ProcessFragmentRequirements = [this](TConstArrayView<FMassFragmentRequirementDescription> Descriptions) { for (const FMassFragmentRequirementDescription& Description : Descriptions) { if (Description.StructType && Description.Presence != EMassFragmentPresence::None) { switch (Description.AccessMode) { case EMassFragmentAccess::ReadWrite: DirectWritesElements.Add(Description.StructType); DirectReadsElements.Add(Description.StructType); break; case EMassFragmentAccess::ReadOnly: DirectReadsElements.Add(Description.StructType); break; default: break; } } } };
436 Вызывает ProcessFragmentRequirements(FragmentRequirements.GetFragmentRequirements())
437 Вызывает ProcessFragmentRequirements(FragmentRequirements.GetChunkFragmentRequirements())
438 Вызывает ProcessFragmentRequirements(FragmentRequirements.GetConstSharedFragmentRequirements())
439 Вызывает ProcessFragmentRequirements(FragmentRequirements.GetSharedFragmentRequirements())
```

<a id="sym-1459317"></a>

## UE::Mass::FDataAccess::SetFragmentWriteRequirements::__anoncb22fd3e0102

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 415 · function

```
UE::Mass::FDataAccess::SetFragmentWriteRequirements::__anoncb22fd3e0102(TConstArrayView<FMassFragmentRequirementDescription> Descriptions)
```

Лямбда AST · строки 415–434

```
414 Захват лямбды — [this]
416 Перебор — for (const FMassFragmentRequirementDescription& Description : Descriptions)
418   Если (Description.StructType && Description.Presence != EMassFragmentPresence::None)
420     Выбор ветви — switch (Description.AccessMode)
422       Ветка EMassFragmentAccess::ReadWrite
423         Вызывает DirectWritesElements.Add(Description.StructType)
424         Вызывает DirectReadsElements.Add(Description.StructType)
425         Выходит из ближайшего цикла или switch — break;
426       Ветка EMassFragmentAccess::ReadOnly
427         Вызывает DirectReadsElements.Add(Description.StructType)
428         Выходит из ближайшего цикла или switch — break;
429       Ветка default
430         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1459318"></a>

## UE::Mass::FProcessorWorker::FProcessorWorker

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 442 · function

```
UE::Mass::FProcessorWorker::FProcessorWorker(FProcessingQueue & InQueue,const FMassExecutionContext & InExecutionContext,bool bInMainThread)
```

AST · строки 442–450

```
443 Инициализирует — : OwningQueue(InQueue) , GlobalExecutionContext(InExecutionContext) , bInlineExecution(bInMainThread) , CommandBuffer(OwningQueue.GetOrCreateCommandBuffer())
448 Вызывает CHECK_THREAD_CONSISTENCY(bInlineExecution)
449 Вызывает LOG_PROC_WORKER(TEXT("Creating FProcessorWorker (%p): bInlineExecution: %s"), this, bInlineExecution ? TEXT("true") : TEXT("false"))
```

<a id="sym-1459319"></a>

## UE::Mass::FProcessorWorker::~FProcessorWorker

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 452 · function

```
UE::Mass::FProcessorWorker::~FProcessorWorker()
```

AST · строки 452–456

```
454 Вызывает LOG_PROC_WORKER(TEXT("Destroying FProcessorWorker"))
455 Вызывает Cleanup()
```

<a id="sym-1459320"></a>

## UE::Mass::FProcessorWorker::Cleanup

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 458 · function

```
void UE::Mass::FProcessorWorker::Cleanup()
```

AST · строки 458–465

```
460 Если (CommandBuffer.IsValid())
462   Вызывает OwningQueue.ReturnCommandBufferToPool(CommandBuffer)
463   Вызывает CommandBuffer.Reset()
```

<a id="sym-1459321"></a>

## UE::Mass::FChunkWorker::FChunkWorker

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 467 · function

```
UE::Mass::FChunkWorker::FChunkWorker(FProcessingQueue & InQueue,FQueuedChunk * InChunk,bool bInUseContextCommandBuffer)
```

AST · строки 467–473

```
468 Инициализирует — : OwningQueue(InQueue) , Chunk(InChunk) , bUseContextCommandBuffer(bInUseContextCommandBuffer)
472 Вызывает LOG_CHUNK_WORKER(TEXT("Creating FChunkWorker"))
```

<a id="sym-1459322"></a>

## UE::Mass::FChunkWorker::~FChunkWorker

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 475 · function

```
UE::Mass::FChunkWorker::~FChunkWorker()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает Cleanup()
```

<a id="sym-1459323"></a>

## UE::Mass::FChunkWorker::Cleanup

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 480 · function

```
void UE::Mass::FChunkWorker::Cleanup()
```

AST · строки 480–486

```
482 Если (CommandBuffer.IsValid())
484   Вызывает OwningQueue.ReturnCommandBufferToPool(CommandBuffer)
```

<a id="sym-1459324"></a>

## UE::Mass::FChunkWorker::GetOrCreateCommandBuffer

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 488 · function

```
TSharedPtr<FMassCommandBuffer> & UE::Mass::FChunkWorker::GetOrCreateCommandBuffer()
```

Границы Ctags · строки 488–496

```
490 Если (!CommandBuffer.IsValid())
492   Записывает в CommandBuffer значение OwningQueue.GetOrCreateCommandBuffer()
494 Вызывает CommandBuffer->ForceUpdateCurrentThreadID()
495 Возвращает CommandBuffer
```

<a id="sym-1459325"></a>

## UE::Mass::FChunkWorker::ExecuteChunk

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 498 · function

```
void UE::Mass::FChunkWorker::ExecuteChunk(bool bInlineExecution)
```

AST · строки 498–545

```
500 Вызывает LOG_CHUNK_WORKER_CHUNK(Chunk, TEXT("ExecuteChunk"))
501 Вызывает check(Chunk)
502 Вызывает CHECK_THREAD_CONSISTENCY(Chunk->QueryInfo->bChunksRequireGameThread)
504 Объявляет — static const FMassQueryRequirementIndicesMapping EmptyMapping;
506 Объявляет — FMassExecutionContext& SourceContext = *Chunk->Params.SourceContext;
508 Если (bUseContextCommandBuffer && !Chunk->Params.bParallelExecution)
510   Если (!bInlineExecution)
512     Вызывает SourceContext.Defer().ForceUpdateCurrentThreadID()
514   Вызывает LOG_CHUNK_WORKER_CHUNK(Chunk, TEXT("Executing chunk serially"))
515   Вызывает Chunk->Params.Archetype->ExecutionFunctionForChunk( SourceContext, *Chunk->Params.ExecuteFunction, Chunk->Params.RequirementMapping ? *Chunk->Params.RequirementMapping : EmptyMapping, Chunk->Params.EntityRange, *Chunk->Params.ChunkCondition)
522 Иначе
524   Вызывает LOG_CHUNK_WORKER_CHUNK(Chunk, TEXT("Executing chunk in parallel"))
527   Объявляет — FMassExecutionContext LocalExecutionContext(SourceContext);
528   Вызывает LocalExecutionContext.PushQuery(*Chunk->Params.SourceQuery)
529   Вызывает LocalExecutionContext.SetDeferredCommandBuffer(GetOrCreateCommandBuffer())
530   Вызывает Chunk->Params.Archetype->ExecutionFunctionForChunk( LocalExecutionContext, *Chunk->Params.ExecuteFunction, Chunk->Params.RequirementMapping ? *Chunk->Params.RequirementMapping : EmptyMapping, Chunk->Params.EntityRange, *Chunk->Params.ChunkCondition)
540   Вызывает LocalExecutionContext.PopQuery(*Chunk->Params.SourceQuery)
543 Вызывает LOG_CHUNK_WORKER_CHUNK(Chunk, TEXT("ExecuteChunk Complete, Reporting to OwningQueue"))
544 Вызывает Chunk->OwningProcessorWorker->ChunkDone(Chunk)
```

<a id="sym-1459326"></a>

## UE::Mass::FQueuedProcessor::SetCurrentQuery

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 547 · function

```
void UE::Mass::FQueuedProcessor::SetCurrentQuery(const FMassEntityQuery * SourceQuery)
```

AST · строки 547–559

```
550 Цикл — for (int Index = 0; Index < QueryInfos.Num(); ++Index)
552   Если (QueryInfos[Index].SourceQuery == SourceQuery)
554     Записывает в CurrentQueryIndex значение Index
555     Завершает вызов без значения
558 Вызывает checkf(false, TEXT("Query not found! Processor attempting to run a query it doesn't own."))
```

<a id="sym-1459327"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 561 · function

```
void UE::Mass::FProcessorWorker::ExecuteProcessor()
```

AST · строки 561–676

```
563 Вызывает CHECK_THREAD_CONSISTENCY(bInlineExecution)
564 Вызывает check(RunningProcessor)
566 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("UE::Mass::FProcessorWorker::ExecuteProcessor: %s"), *RunningProcessor->Processor->GetProcessorName()))
568 Вызывает LOG_PROC_WORKER(TEXT("ExecuteProcessor: Processor=%s"), *RunningProcessor->Processor->GetProcessorName())
569 Вызывает LOG_PROC_WORKER(TEXT("ExecuteProcessor: QueuedProcessor=%p"), RunningProcessor)
571 Если (!RunningProcessor->Processor->IsActive())
573   Объявляет — FQueuedProcessor* CompletedProcessor = RunningProcessor;
574   Записывает в RunningProcessor значение nullptr
575   Вызывает OwningQueue.ProcessorFinished(*CompletedProcessor)
576   Завершает вызов без значения
579 Объявляет — FMassExecutionContext ProcessorExecutionContext(GlobalExecutionContext);
580 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
581   Записывает в DebugCurrentExecutionContext значение &ProcessorExecutionContext
583 Вызывает ProcessorExecutionContext.SetDeferredCommandBuffer(CommandBuffer)
585 Если (UE::Mass::Tweakables::bForceInlineProcessorExecution)
587   Вызывает ProcessorExecutionContext.SetPreQueryCallback([this](const FMassEntityQuery* SourceQuery) { RunningProcessor->SetCurrentQuery(SourceQuery); WaitForQueryResources(); })
593   Вызывает ProcessorExecutionContext.SetPostQueryCallback([this](const FMassEntityQuery* SourceQuery) { RunningProcessor->SetCurrentQuery(SourceQuery); ProcessChunks(); })
599   Вызывает ProcessorExecutionContext.SetChunkQueueFunc([this](FMassChunkProcessingQueueParams&& Params) { if (Params.bParallelExecution) { UE::Tasks::FTask WorkerTask = UE::Tasks::Launch(TEXT("Mass Force-Inline Parallel Chunk"), [this, LocalParams = MoveTemp(Params)]() mutable { static const FMassQueryRequirementIndicesMapping EmptyMapping; FMassExecutionContext& SourceContext = *LocalParams.SourceContext; TSharedPtr<FMassCommandBuffer> ChunkCommandBuffer = OwningQueue.GetOrCreateCommandBuffer(); { FMassExecutionContext LocalExecutionContext(SourceContext); LocalExecutionContext.PushQuery(*LocalParams.SourceQuery); LocalExecutionContext.SetDeferredCommandBuffer(ChunkCommandBuffer); LocalParams.Archetype->ExecutionFunctionForChunk( LocalExecutionContext, *LocalParams.ExecuteFunction, LocalParams.RequirementMapping ? *LocalParams.RequirementMapping : EmptyMapping, LocalParams.EntityRange, LocalParams.ChunkCondition ? *LocalParams.ChunkCondition : FMassChunkConditionFunction{}); LocalExecutionContext.PopQuery(*LocalParams.SourceQuery); } OwningQueue.ReturnCommandBufferToPool(ChunkCommandBuffer); }, UE::Tasks::ETaskPriority::Normal); RunningProcessor->DispatchedChunkTasks.Add(MoveTemp(WorkerTask)); } else { ExecuteChunkInline(MoveTemp(Params)); } })
638 Иначе
640   Вызывает ProcessorExecutionContext.SetPreQueryCallback([this](const FMassEntityQuery* SourceQuery) { RunningProcessor->SetCurrentQuery(SourceQuery); WaitForQueryResources(); })
646   Вызывает ProcessorExecutionContext.SetPostQueryCallback([this](const FMassEntityQuery* SourceQuery) { RunningProcessor->SetCurrentQuery(SourceQuery); ProcessChunks(); })
652   Вызывает ProcessorExecutionContext.SetChunkQueueFunc([this](FMassChunkProcessingQueueParams&& Params) { QueueChunk(MoveTemp(Params)); })
658 Объявляет — FMassEntityManager& EntityManager = ProcessorExecutionContext.GetEntityManagerChecked();
659 Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = EntityManager.NewProcessingScope();
661 Вызывает RunningProcessor->Processor->CallExecute(EntityManager, ProcessorExecutionContext)
663 Вызывает LOG_PROC_WORKER(TEXT("ExecuteProcessor: Processor CallExecute complete. Proc=%p"), RunningProcessor)
664 Вызывает check(ChunksRemaining.load() == 0)
666 Объявляет — FQueuedProcessor* CompletedProcessor = RunningProcessor;
667 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
668   Записывает в DebugCurrentExecutionContext значение nullptr
670 Записывает в RunningProcessor значение nullptr
673 Вызывает Cleanup()
675 Вызывает OwningQueue.ProcessorFinished(*CompletedProcessor)
```

<a id="sym-1459328"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0202

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 588 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0202(const FMassEntityQuery* SourceQuery)
```

Лямбда AST · строки 588–591

```
587 Захват лямбды — [this]
589 Вызывает RunningProcessor->SetCurrentQuery(SourceQuery)
590 Вызывает WaitForQueryResources()
```

<a id="sym-1459329"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0302

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 594 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0302(const FMassEntityQuery* SourceQuery)
```

Лямбда AST · строки 594–597

```
593 Захват лямбды — [this]
595 Вызывает RunningProcessor->SetCurrentQuery(SourceQuery)
596 Вызывает ProcessChunks()
```

<a id="sym-1459330"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0402

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 600 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0402(FMassChunkProcessingQueueParams&& Params)
```

Лямбда AST · строки 600–636

```
599 Захват лямбды — [this]
601 Если (Params.bParallelExecution)
603   Объявляет — UE::Tasks::FTask WorkerTask = UE::Tasks::Launch(TEXT("Mass Force-Inline Parallel Chunk"), [this, LocalParams = MoveTemp(Params)]() mutable { static const FMassQueryRequirementIndicesMapping EmptyMapping; FMassExecutionContext& SourceContext = *LocalParams.SourceContext; TSharedPtr<FMassCommandBuffer> ChunkCommandBuffer = OwningQueue.GetOrCreateCommandBuffer(); { FMassExecutionContext LocalExecutionContext(SourceContext); LocalExecutionContext.PushQuery(*LocalParams.SourceQuery); LocalExecutionContext.SetDeferredCommandBuffer(ChunkCommandBuffer); LocalParams.Archetype->ExecutionFunctionForChunk( LocalExecutionContext, *LocalParams.ExecuteFunction, LocalParams.RequirementMapping ? *LocalParams.RequirementMapping : EmptyMapping, LocalParams.EntityRange, LocalParams.ChunkCondition ? *LocalParams.ChunkCondition : FMassChunkConditionFunction{}); LocalExecutionContext.PopQuery(*LocalParams.SourceQuery); } OwningQueue.ReturnCommandBufferToPool(ChunkCommandBuffer); }, UE::Tasks::ETaskPriority::Normal);
630   Вызывает RunningProcessor->DispatchedChunkTasks.Add(MoveTemp(WorkerTask))
632 Иначе
634   Вызывает ExecuteChunkInline(MoveTemp(Params))
```

<a id="sym-1459331"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0402::__anoncb22fd3e0502

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 605 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0402::__anoncb22fd3e0502()
```

Лямбда AST · строки 605–627

```
604 Захват лямбды — [this, LocalParams = MoveTemp(Params)]
606 Объявляет — static const FMassQueryRequirementIndicesMapping EmptyMapping;
607 Объявляет — FMassExecutionContext& SourceContext = *LocalParams.SourceContext;
609 Объявляет — TSharedPtr<FMassCommandBuffer> ChunkCommandBuffer = OwningQueue.GetOrCreateCommandBuffer();
612 Объявляет — FMassExecutionContext LocalExecutionContext(SourceContext);
613 Вызывает LocalExecutionContext.PushQuery(*LocalParams.SourceQuery)
614 Вызывает LocalExecutionContext.SetDeferredCommandBuffer(ChunkCommandBuffer)
616 Вызывает LocalParams.Archetype->ExecutionFunctionForChunk( LocalExecutionContext, *LocalParams.ExecuteFunction, LocalParams.RequirementMapping ? *LocalParams.RequirementMapping : EmptyMapping, LocalParams.EntityRange, LocalParams.ChunkCondition ? *LocalParams.ChunkCondition : FMassChunkConditionFunction{})
623 Вызывает LocalExecutionContext.PopQuery(*LocalParams.SourceQuery)
626 Вызывает OwningQueue.ReturnCommandBufferToPool(ChunkCommandBuffer)
```

<a id="sym-1459332"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0602

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 641 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0602(const FMassEntityQuery* SourceQuery)
```

Лямбда AST · строки 641–644

```
640 Захват лямбды — [this]
642 Вызывает RunningProcessor->SetCurrentQuery(SourceQuery)
643 Вызывает WaitForQueryResources()
```

<a id="sym-1459333"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0702

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 647 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0702(const FMassEntityQuery* SourceQuery)
```

Лямбда AST · строки 647–650

```
646 Захват лямбды — [this]
648 Вызывает RunningProcessor->SetCurrentQuery(SourceQuery)
649 Вызывает ProcessChunks()
```

<a id="sym-1459334"></a>

## UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0802

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 653 · function

```
UE::Mass::FProcessorWorker::ExecuteProcessor::__anoncb22fd3e0802(FMassChunkProcessingQueueParams&& Params)
```

Лямбда AST · строки 653–655

```
652 Захват лямбды — [this]
654 Вызывает QueueChunk(MoveTemp(Params))
```

<a id="sym-1459335"></a>

## UE::Mass::FProcessorWorker::WaitForQueryResources

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 678 · function

```
void UE::Mass::FProcessorWorker::WaitForQueryResources()
```

AST · строки 678–691

```
683 Вызывает LOG_PROC_WORKER(TEXT("WaitForQueryResources: Proc=%p"), RunningProcessor)
685 Объявляет — const FQueryInfo& QueryInfo = RunningProcessor->GetCurrentQueryInfo();
687 Вызывает OwningQueue.ReleaseAndReserve(RunningProcessor->ContentionIndex, QueryInfo.QueryContentionIndex)
688 Вызывает OwningQueue.Reserve(QueryInfo.ChunkGlobalContentionIndex)
689 Записывает в GlobalChunkContentionIndex значение QueryInfo.ChunkGlobalContentionIndex
690 Вызывает LOG_PROC_WORKER(TEXT("WaitForQueryResources: Resources locked! Proc=%p"), RunningProcessor)
```

<a id="sym-1459336"></a>

## UE::Mass::FProcessorWorker::ProcessChunks

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 693 · function

```
void UE::Mass::FProcessorWorker::ProcessChunks()
```

AST · строки 693–773

```
695 Вызывает LOG_PROC_WORKER(TEXT("ProcessChunks: Proc=%p"), RunningProcessor)
696 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RunningProcessor->ChunkQueueAccessDetector)
700 Вызывает checkSlow(GlobalChunkContentionIndex == RunningProcessor->GetCurrentQueryInfo().ChunkGlobalContentionIndex)
701 Вызывает OwningQueue.Release(RunningProcessor->GetCurrentQueryInfo().QueryContentionIndex)
703 Объявляет — TArray<int32>& Pending = RunningProcessor->PendingChunkIndices;
704 Объявляет — TArray<FQueuedChunk>& Queue = RunningProcessor->ChunkQueue;
706 Если (!Pending.IsEmpty())
708   Объявляет — const int32 DirectContentionIndex = Queue[0].QueryInfo->ChunkContentionIndex;
713   Объявляет — const bool bRunInline = !Queue[0].Params.bParallelExecution;
716   Объявляет — FChangeListener ChangeListener(OwningQueue.QueueChangeTracker);
717   Ветка препроцессора — #if !UE_BUILD_SHIPPING
718     Объявляет — int32 StallCount = 0;
721   Цикл с условием — while (!Pending.IsEmpty())
723     Объявляет — bool bAnyDispatched = false;
724     Цикл — for (int32 PendingIndex = Pending.Num() - 1; PendingIndex >= 0; --PendingIndex)
726       Объявляет — int32 ChunkIndex = Pending[PendingIndex];
727       Объявляет — FQueuedChunk& QueuedChunk = Queue[ChunkIndex];
729       Если (OwningQueue.TryActivateChunk(QueuedChunk, DirectContentionIndex))
731         Вызывает Pending.RemoveAtSwap(PendingIndex, EAllowShrinking::No)
732         Записывает в QueuedChunk.State значение FQueuedChunk::EState::Running
733         Вызывает OwningQueue.MakeChunkWorker(&QueuedChunk, bRunInline)
734         Записывает в bAnyDispatched значение true
740     Если (!Pending.IsEmpty() && !bAnyDispatched)
742       Ветка препроцессора — #if !UE_BUILD_SHIPPING
743         Объявляет — constexpr int32 StallWarningInterval = 100;
744         Вызывает UE_CLOG(++StallCount % StallWarningInterval == 0, LogMass, Warning, TEXT("ProcessChunks waiting on contention for %d consecutive iterations with %d chunks still pending - possible deadlock. Proc=%p"), StallCount, Pending.Num(), RunningProcessor)
748       Вызывает ChangeListener.WaitForChange()
754 Перебор — for (UE::Tasks::FTask& Task : RunningProcessor->DispatchedChunkTasks)
756   Вызывает Task.Wait()
758 Вызывает RunningProcessor->DispatchedChunkTasks.Reset()
759 Вызывает RunningProcessor->ChunkQueue.Reset()
761 Вызывает LOG_PROC_WORKER(TEXT("ProcessChunks: Chunks complete, waiting for main processor resource lock. Proc=%p"), RunningProcessor)
764 Вызывает OwningQueue.ReleaseAndReserve(GlobalChunkContentionIndex, RunningProcessor->ContentionIndex)
765 Записывает в GlobalChunkContentionIndex значение INDEX_NONE
767 Если (!bInlineExecution)
771   Вызывает CommandBuffer->ForceUpdateCurrentThreadID()
```

<a id="sym-1459337"></a>

## UE::Mass::FProcessorWorker::QueueChunk

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 775 · function

```
void UE::Mass::FProcessorWorker::QueueChunk(FMassChunkProcessingQueueParams && Params)
```

AST · строки 775–801

```
777 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RunningProcessor->ChunkQueueAccessDetector)
778 Объявляет — TArray<FQueuedChunk>& Queue = RunningProcessor->ChunkQueue;
779 Объявляет — FQueuedChunk& QueuedChunk = Queue.Emplace_GetRef(FQueuedChunk(this, MoveTemp(Params)));
781 Записывает в QueuedChunk.QueryInfo значение &RunningProcessor->GetCurrentQueryInfo()
782 Записывает в QueuedChunk.OwningProcessorWorker значение this
784 Операция — ++ChunksRemaining
786 Объявляет — const bool bShouldRunInline = !QueuedChunk.Params.bParallelExecution;
788 Если (bShouldRunInline && OwningQueue.TryActivateChunk(QueuedChunk, QueuedChunk.QueryInfo->ChunkContentionIndex))
790   Записывает в QueuedChunk.State значение FQueuedChunk::EState::Running
791   Вызывает OwningQueue.MakeChunkWorker(&QueuedChunk, true /*bInline*/)
792   Вызывает Queue.RemoveAt(Queue.Num() - 1, 1, EAllowShrinking::No)
794   Вызывает LOG_PROC_WORKER_CHUNK(&QueuedChunk, TEXT("QueueChunk: Chunk processed inline. ChunksRemaining=%d Proc=%p"), ChunksRemaining.load(), RunningProcessor)
795   Завершает вызов без значения
798 Вызывает RunningProcessor->PendingChunkIndices.Add(Queue.Num() - 1)
800 Вызывает LOG_PROC_WORKER_CHUNK(&QueuedChunk, TEXT("QueueChunk: Chunk queued. ChunksRemaining=%d Proc=%p"), ChunksRemaining.load(), RunningProcessor)
```

<a id="sym-1459338"></a>

## UE::Mass::FProcessorWorker::ExecuteChunkInline

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 803 · function

```
void UE::Mass::FProcessorWorker::ExecuteChunkInline(FMassChunkProcessingQueueParams && Params)
```

AST · строки 803–818

```
809 Объявляет — static const FMassQueryRequirementIndicesMapping EmptyMapping;
810 Объявляет — FMassExecutionContext& SourceContext = *Params.SourceContext;
812 Вызывает Params.Archetype->ExecutionFunctionForChunk( SourceContext, *Params.ExecuteFunction, Params.RequirementMapping ? *Params.RequirementMapping : EmptyMapping, Params.EntityRange, Params.ChunkCondition ? *Params.ChunkCondition : FMassChunkConditionFunction{})
```

<a id="sym-1459339"></a>

## UE::Mass::FProcessorWorker::ChunkDone

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 820 · function

```
void UE::Mass::FProcessorWorker::ChunkDone(FQueuedChunk * InChunk)
```

AST · строки 820–830

```
822 Записывает в InChunk->State значение FQueuedChunk::EState::Complete
823 Вызывает OwningQueue.DeactivateChunk(*InChunk)
824 Объявляет — const int32 ChunksRemainingValue = --ChunksRemaining;
826 Вызывает LOG_PROC_WORKER_CHUNK(InChunk, TEXT("ChunkDone: ChunksRemaining=%d%s"), ChunksRemainingValue, ChunksRemainingValue <= 0 ? TEXT(" (Triggering ChunksDone)") : TEXT(""))
```

<a id="sym-1459340"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 832 · function

```
UE::Mass::FQueuedChunk::FQueuedChunk(FProcessorWorker * InOwningProcessorWorker,FMassChunkProcessingQueueParams && InParams)
```

AST · строки 832–836

```
833 Инициализирует — : OwningProcessorWorker(InOwningProcessorWorker) , Params(MoveTemp(InParams))
835 Пустое тело функции.
```

<a id="sym-1459341"></a>

## UE::Mass::FQueuedChunk::FQueuedChunk

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 838 · function

```
UE::Mass::FQueuedChunk::FQueuedChunk(FQueuedChunk && Other)
```

AST · строки 838–848

```
839 Инициализирует — : State(Other.State) , OwningProcessorWorker(Other.OwningProcessorWorker) , QueryInfo(Other.QueryInfo) , Params(MoveTemp(Other.Params))
845 Записывает в Other.State значение EState::MAX
846 Записывает в Other.QueryInfo значение nullptr
847 Записывает в Other.OwningProcessorWorker значение nullptr
```

<a id="sym-1459342"></a>

## UE::Mass::FProcessorWorker::AssignProcessor

Source/Runtime/MassEntity/Private/MassProcessingQueueTypes.cpp, строка 850 · function

```
void UE::Mass::FProcessorWorker::AssignProcessor(FQueuedProcessor * QueuedProcessor)
```

AST · строки 850–860

```
852 Вызывает LOG_PROC_WORKER(TEXT("Processor Assigned: Processor=%s"), *QueuedProcessor->Processor->GetProcessorName())
853 Записывает в RunningProcessor значение QueuedProcessor
855 Обновляет bInlineExecution операцией |= с RunningProcessor->bRequiresGameThread
857 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
858   Записывает в QueuedProcessor->DebugCurrentProcessorWorker значение this
```

<a id="sym-1459343"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogMass)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1459344"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 17 · function

```
FMassRuntimePipeline::FMassRuntimePipeline(TConstArrayView<TObjectPtr<UMassProcessor>> SeedProcessors,const EProcessorExecutionFlags WorldExecutionFlags)
```

AST · строки 17–22

```
18 Инициализирует — : Processors(SeedProcessors) , ExecutionFlags(WorldExecutionFlags)
20 Пустое тело функции.
```

<a id="sym-1459345"></a>

## FMassRuntimePipeline::FMassRuntimePipeline

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 24 · function

```
FMassRuntimePipeline::FMassRuntimePipeline(TConstArrayView<UMassProcessor * > SeedProcessors,const EProcessorExecutionFlags WorldExecutionFlags)
```

AST · строки 24–28

```
25 Инициализирует — : ExecutionFlags(WorldExecutionFlags)
27 Записывает в Processors значение ObjectPtrWrap(SeedProcessors)
```

<a id="sym-1459346"></a>

## FMassRuntimePipeline::Reset

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 30 · function

```
void FMassRuntimePipeline::Reset()
```

Передаёт управление Processors.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Processors.Reset()
```

<a id="sym-1459347"></a>

## FMassRuntimePipeline::Initialize

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 35 · function

```
void FMassRuntimePipeline::Initialize(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 35–61

```
39 Объявляет — bool bNullsFound = false;
41 Перебор — for (UMassProcessor* Proc : Processors)
43   Если (Proc)
45     Если (Proc->IsInitialized() == false)
47       Вызывает REDIRECT_OBJECT_TO_VLOG(Proc, &Owner)
48       Вызывает Proc->CallInitialize(&Owner, EntityManager)
51   Иначе
53     Записывает в bNullsFound значение true
57 Если (bNullsFound)
59   Вызывает Processors.RemoveAll([](const UMassProcessor* Proc) { return Proc == nullptr; })
```

<a id="sym-1459348"></a>

## FMassRuntimePipeline::Initialize::__anone1e959790102

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 59 · function

```
FMassRuntimePipeline::Initialize::__anone1e959790102(const UMassProcessor* Proc)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает Proc == nullptr
```

<a id="sym-1459349"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 63 · function

```
void FMassRuntimePipeline::SetProcessors(TArrayView<UMassProcessor * > InProcessors)
```

AST · строки 63–67

```
65 Вызывает Reset()
66 Записывает в Processors значение InProcessors
```

<a id="sym-1459350"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 69 · function

```
void FMassRuntimePipeline::SetProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

AST · строки 69–73

```
71 Вызывает Reset()
72 Записывает в Processors значение MoveTemp(InProcessors)
```

<a id="sym-1459351"></a>

## FMassRuntimePipeline::CreateFromArray

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 75 · function

```
void FMassRuntimePipeline::CreateFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

AST · строки 75–79

```
77 Вызывает Reset()
78 Вызывает AppendOrOverrideRuntimeProcessorCopies(InProcessors, InOwner)
```

<a id="sym-1459352"></a>

## FMassRuntimePipeline::InitializeFromArray

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 81 · function

```
void FMassRuntimePipeline::InitializeFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 81–85

```
83 Вызывает CreateFromArray(InProcessors, InOwner)
84 Вызывает Initialize(InOwner, EntityManager)
```

<a id="sym-1459353"></a>

## FMassRuntimePipeline::InitializeFromClassArray

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 87 · function

```
void FMassRuntimePipeline::InitializeFromClassArray(TConstArrayView<TSubclassOf<UMassProcessor>> InProcessorClasses,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 87–112

```
89 Вызывает Reset()
91 Объявляет — const UWorld* World = InOwner.GetWorld();
92 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(World, ExecutionFlags);
94 Перебор — for (const TSubclassOf<UMassProcessor>& ProcessorClass : InProcessorClasses)
96   Если (ProcessorClass)
98     Объявляет — UMassProcessor* CDO = ProcessorClass.GetDefaultObject();
99     Если (CDO && CDO->ShouldExecute(WorldExecutionFlags))
101       Объявляет — UMassProcessor* ProcInstance = NewObject<UMassProcessor>(&InOwner, ProcessorClass);
102       Вызывает Processors.Add(ProcInstance)
104     Иначе
106       Вызывает UE_CVLOG(CDO, &InOwner, LogMass, Log, TEXT("Skipping %s due to ExecutionFlags"), *CDO->GetName())
111 Вызывает Initialize(InOwner, EntityManager)
```

<a id="sym-1459354"></a>

## FMassRuntimePipeline::HasProcessorOfExactClass

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 114 · function

```
bool FMassRuntimePipeline::HasProcessorOfExactClass(TSubclassOf<UMassProcessor> InClass) const
```

AST · строки 114–118

```
116 Объявляет — UClass* TestClass = InClass.Get();
117 Возвращает Processors.FindByPredicate([TestClass](const UMassProcessor* Proc){ return Proc != nullptr && Proc->GetClass() == TestClass; }) != nullptr
```

<a id="sym-1459355"></a>

## FMassRuntimePipeline::HasProcessorOfExactClass::__anone1e959790202

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 117 · function

```
FMassRuntimePipeline::HasProcessorOfExactClass::__anone1e959790202(const UMassProcessor* Proc)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [TestClass]
117 Возвращает Proc != nullptr && Proc->GetClass() == TestClass
```

<a id="sym-1459356"></a>

## FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 120 · function

```
void FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 120–161

```
122 Объявляет — const UWorld* World = InOwner.GetWorld();
123 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(World, ExecutionFlags);
124 Объявляет — const int32 StartingCount = Processors.Num();
126 Перебор — for (const UMassProcessor* Proc : InProcessors)
128   Если (Proc && Proc->ShouldExecute(WorldExecutionFlags) && HasProcessorOfExactClass(Proc->GetClass()) == false)
132     Объявляет — UMassProcessor* ProcCopy = NewObject<UMassProcessor>(&InOwner, Proc->GetClass(), FName(), RF_NoFlags, const_cast<UMassProcessor*>(Proc));
133     Вызывает Processors.Add(ProcCopy)
135   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
136     Вложенное определение — else if (Proc)
150 Цикл — for (int32 NewProcIndex = StartingCount; NewProcIndex < Processors.Num(); ++NewProcIndex)
152   Объявляет — UMassProcessor* Proc = Processors[NewProcIndex];
153   Вызывает check(Proc)
155   Если (Proc->IsInitialized() == false)
157     Вызывает REDIRECT_OBJECT_TO_VLOG(Proc, &InOwner)
158     Вызывает Proc->CallInitialize(&InOwner, EntityManager)
```

<a id="sym-1459357"></a>

## FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 163 · function

```
void FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

AST · строки 163–203

```
165 Объявляет — const UWorld* World = InOwner.GetWorld();
166 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(World, ExecutionFlags);
168 Перебор — for (const UMassProcessor* Proc : InProcessors)
170   Если (Proc && Proc->ShouldExecute(WorldExecutionFlags))
173     Объявляет — UMassProcessor* ProcCopy = NewObject<UMassProcessor>(&InOwner, Proc->GetClass(), FName(), RF_NoFlags, const_cast<UMassProcessor*>(Proc));
174     Вызывает check(ProcCopy)
176     Если (ProcCopy->ShouldAllowMultipleInstances())
179       Вызывает Processors.Add(ProcCopy)
181     Иначе
183       Объявляет — const UClass* TestClass = Proc->GetClass();
184       Объявляет — TObjectPtr<UMassProcessor>* PrevProcessor = Processors.FindByPredicate([TestClass, ProcCopy](const UMassProcessor* Proc) { return Proc != nullptr && Proc->GetClass() == TestClass; });
188       Если (PrevProcessor)
190         Записывает в *PrevProcessor значение ProcCopy
192       Иначе
194         Вызывает Processors.Add(ProcCopy)
198   Иначе
200     Вызывает UE_CVLOG(Proc, &InOwner, LogMass, Log, TEXT("Skipping %s due to ExecutionFlags"), *Proc->GetName())
```

<a id="sym-1459358"></a>

## FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies::__anone1e959790302

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 184 · function

```
FMassRuntimePipeline::AppendOrOverrideRuntimeProcessorCopies::__anone1e959790302(const UMassProcessor* Proc)
```

Лямбда AST · строки 184–186

```
184 Захват лямбды — [TestClass, ProcCopy]
185 Возвращает Proc != nullptr && Proc->GetClass() == TestClass
```

<a id="sym-1459359"></a>

## FMassRuntimePipeline::AppendProcessor

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 205 · function

```
void FMassRuntimePipeline::AppendProcessor(UMassProcessor & InProcessor)
```

Передаёт управление Processors.Add с аргументами &InProcessor. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Processors.Add(&InProcessor)
```

<a id="sym-1459360"></a>

## FMassRuntimePipeline::AppendProcessors

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 210 · function

```
void FMassRuntimePipeline::AppendProcessors(TArrayView<TObjectPtr<UMassProcessor>> InProcessors)
```

Передаёт управление Processors.Append с аргументами InProcessors. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает Processors.Append(InProcessors)
```

<a id="sym-1459361"></a>

## FMassRuntimePipeline::AppendProcessors

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 215 · function

```
void FMassRuntimePipeline::AppendProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

AST · строки 215–225

```
217 Если (Processors.Num())
219   Вызывает Processors.Append(MoveTemp(InProcessors))
221 Иначе
223   Записывает в Processors значение MoveTemp(InProcessors)
```

<a id="sym-1459362"></a>

## FMassRuntimePipeline::AppendUniqueProcessor

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 227 · function

```
bool FMassRuntimePipeline::AppendUniqueProcessor(UMassProcessor & Processor)
```

AST · строки 227–232

```
229 Объявляет — const int32 PreviousCount = Processors.Num();
230 Вызывает Processors.AddUnique(&Processor)
231 Возвращает PreviousCount != Processors.Num()
```

<a id="sym-1459363"></a>

## FMassRuntimePipeline::AppendProcessor

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 234 · function

```
void FMassRuntimePipeline::AppendProcessor(TSubclassOf<UMassProcessor> ProcessorClass,UObject & InOwner)
```

AST · строки 234–239

```
236 Вызывает check(ProcessorClass)
237 Объявляет — UMassProcessor* ProcInstance = NewObject<UMassProcessor>(&InOwner, ProcessorClass);
238 Вызывает AppendProcessor(*ProcInstance)
```

<a id="sym-1459364"></a>

## FMassRuntimePipeline::RemoveProcessor

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 241 · function

```
bool FMassRuntimePipeline::RemoveProcessor(const UMassProcessor & InProcessor)
```

AST · строки 241–247

```
243 Возвращает Processors.RemoveAll([Processor = &InProcessor](const TObjectPtr<UMassProcessor>& Element) { return Element == Processor; }) > 0
```

<a id="sym-1459365"></a>

## FMassRuntimePipeline::RemoveProcessor::__anone1e959790402

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 244 · function

```
FMassRuntimePipeline::RemoveProcessor::__anone1e959790402(const TObjectPtr<UMassProcessor>& Element)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — [Processor = &InProcessor]
245 Возвращает Element == Processor
```

<a id="sym-1459366"></a>

## FMassRuntimePipeline::FindTopLevelGroupByName

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 249 · function

```
UMassCompositeProcessor * FMassRuntimePipeline::FindTopLevelGroupByName(FName GroupName)
```

AST · строки 249–260

```
251 Перебор — for (UMassProcessor* Processor : Processors)
253   Объявляет — UMassCompositeProcessor* CompositeProcessor = Cast<UMassCompositeProcessor>(Processor);
254   Если (CompositeProcessor && CompositeProcessor->GetGroupName() == GroupName)
256     Возвращает CompositeProcessor
259 Возвращает nullptr
```

<a id="sym-1459367"></a>

## FMassRuntimePipeline::SortByExecutionPriority

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 262 · function

```
void FMassRuntimePipeline::SortByExecutionPriority()
```

AST · строки 262–277

```
264 Если (Processors.IsEmpty())
266   Завершает вызов без значения
269 Вызывает Processors.RemoveAllSwap([](const UMassProcessor* Processor) { return Processor == nullptr; })
273 Вызывает Processors.Sort([](const UMassProcessor& ProcessorA, const UMassProcessor& ProcessorB) { return ProcessorA.GetExecutionPriority() > ProcessorB.GetExecutionPriority(); })
```

<a id="sym-1459368"></a>

## FMassRuntimePipeline::SortByExecutionPriority::__anone1e959790502

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 270 · function

```
FMassRuntimePipeline::SortByExecutionPriority::__anone1e959790502(const UMassProcessor* Processor)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — []
271 Возвращает Processor == nullptr
```

<a id="sym-1459369"></a>

## FMassRuntimePipeline::SortByExecutionPriority::__anone1e959790602

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 274 · function

```
FMassRuntimePipeline::SortByExecutionPriority::__anone1e959790602(const UMassProcessor& ProcessorA, const UMassProcessor& ProcessorB)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — []
275 Возвращает ProcessorA.GetExecutionPriority() > ProcessorB.GetExecutionPriority()
```

<a id="sym-1459370"></a>

## GetTypeHash

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 279 · function

```
uint32 GetTypeHash(const FMassRuntimePipeline & Instance)
```

AST · строки 279–287

```
281 Объявляет — uint32 Hash = 0;
282 Перебор — for (const UMassProcessor* Proc : Instance.Processors)
284   Записывает в Hash значение HashCombine(Hash, PointerHash(Proc))
286 Возвращает Hash
```

<a id="sym-1459371"></a>

## FMassRuntimePipeline::Initialize

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 292 · function

```
void FMassRuntimePipeline::Initialize(UObject & Owner)
```

AST · строки 292–299

```
294 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(Owner.GetWorld());
295 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
297   Вызывает Initialize(Owner, EntityManager->AsShared())
```

<a id="sym-1459372"></a>

## FMassRuntimePipeline::InitializeFromArray

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 301 · function

```
void FMassRuntimePipeline::InitializeFromArray(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

AST · строки 301–308

```
303 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(&InOwner);
304 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
306   Вызывает InitializeFromArray(InProcessors, InOwner, EntityManager->AsShared())
```

<a id="sym-1459373"></a>

## FMassRuntimePipeline::InitializeFromClassArray

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 310 · function

```
void FMassRuntimePipeline::InitializeFromClassArray(TConstArrayView<TSubclassOf<UMassProcessor>> InProcessorClasses,UObject & InOwner)
```

AST · строки 310–317

```
312 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(&InOwner);
313 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
315   Вызывает InitializeFromClassArray(InProcessorClasses, InOwner, EntityManager->AsShared())
```

<a id="sym-1459374"></a>

## FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 319 · function

```
void FMassRuntimePipeline::AppendUniqueRuntimeProcessorCopies(TConstArrayView<const UMassProcessor * > InProcessors,UObject & InOwner)
```

AST · строки 319–326

```
321 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(&InOwner);
322 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
324   Вызывает AppendUniqueRuntimeProcessorCopies(InProcessors, InOwner, EntityManager->AsShared())
```

<a id="sym-1459375"></a>

## FMassRuntimePipeline::SetProcessors

Source/Runtime/MassEntity/Private/MassProcessingTypes.cpp, строка 328 · function

```
void FMassRuntimePipeline::SetProcessors(TArray<UMassProcessor * > && InProcessors)
```

AST · строки 328–331

```
330 Вызывает SetProcessors(MakeArrayView(InProcessors.GetData(), InProcessors.Num()))
```

<a id="sym-1459376"></a>

## FMassProcessorTask::FMassProcessorTask

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 53 · function

```
FMassProcessorTask::FMassProcessorTask(const TSharedPtr<FMassEntityManager> & InEntityManager,const FMassExecutionContext & InExecutionContext,UMassProcessor & InProc,bool bInManageCommandBuffer=true)
```

AST · строки 53–58

```
54 Инициализирует — : EntityManager(InEntityManager) , ExecutionContext(InExecutionContext) , Processor(&InProc) , bManageCommandBuffer(bInManageCommandBuffer)
58 Пустое тело функции.
```

<a id="sym-1459377"></a>

## FMassProcessorTask::GetStatId

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 60 · function

```
TStatId FMassProcessorTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMassProcessorTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMassProcessorTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1459378"></a>

## FMassProcessorTask::GetSubsequentsMode

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 65 · function

```
ESubsequentsMode::Type FMassProcessorTask::GetSubsequentsMode()
```

AST · строки 65–68

```
67 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1459379"></a>

## FMassProcessorTask::GetDesiredThread

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 70 · function

```
ENamedThreads::Type FMassProcessorTask::GetDesiredThread()
```

AST · строки 70–73

```
72 Возвращает ENamedThreads::AnyHiPriThreadHiPriTask
```

<a id="sym-1459380"></a>

## FMassProcessorTask::DoTask

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 75 · function

```
void FMassProcessorTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 75–102

```
77 Вызывает checkf(Processor, TEXT("Expecting a valid processor to execute"))
79 Вызывает PROCESSOR_TASK_LOG(TEXT("+--+ Task %s started on %u"), *Processor->GetProcessorName(), FPlatformTLS::GetCurrentThreadId())
80 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(MassProcessorTask)
81 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_DoTask)
82 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_Total)
84 Вызывает check(EntityManager)
85 Объявляет — FMassEntityManager& EntityManagerRef = *EntityManager.Get();
86 Объявляет — FMassEntityManager::FScopedProcessing ProcessingScope = EntityManagerRef.NewProcessingScope();
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass Processor Task")
90 Если (bManageCommandBuffer)
92   Объявляет — TSharedPtr<FMassCommandBuffer> MainSharedPtr = ExecutionContext.GetSharedDeferredCommandBuffer();
93   Вызывает ExecutionContext.SetDeferredCommandBuffer(MakeShareable(new FMassCommandBuffer()))
94   Вызывает Processor->CallExecute(EntityManagerRef, ExecutionContext)
95   Вызывает MainSharedPtr->MoveAppend(ExecutionContext.Defer())
97 Иначе
99   Вызывает Processor->CallExecute(EntityManagerRef, ExecutionContext)
101 Вызывает PROCESSOR_TASK_LOG(TEXT("+--+ Task %s finished"), *Processor->GetProcessorName())
```

<a id="sym-1459381"></a>

## FMassProcessorsTask_GameThread::FMassProcessorsTask_GameThread

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 118 · function

```
FMassProcessorsTask_GameThread::FMassProcessorsTask_GameThread(const TSharedPtr<FMassEntityManager> & InEntityManager,const FMassExecutionContext & InExecutionContext,UMassProcessor & InProc)
```

AST · строки 118–120

```
119 Инициализирует — : FMassProcessorTask(InEntityManager, InExecutionContext, InProc)
120 Пустое тело функции.
```

<a id="sym-1459382"></a>

## FMassProcessorsTask_GameThread::GetDesiredThread

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 122 · function

```
ENamedThreads::Type FMassProcessorsTask_GameThread::GetDesiredThread()
```

Возвращает результат ENamedThreads::SetTaskPriority с аргументами ENamedThreads::GameThread, ENamedThreads::HighTaskPriority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
125 Возвращает ENamedThreads::SetTaskPriority(ENamedThreads::GameThread, ENamedThreads::HighTaskPriority)
```

<a id="sym-1459383"></a>

## UMassProcessor::UMassProcessor

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 132 · function

```
UMassProcessor::UMassProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 132–135

```
133 Инициализирует — : UMassProcessor()
134 Пустое тело функции.
```

<a id="sym-1459384"></a>

## UMassProcessor::UMassProcessor

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 137 · function

```
UMassProcessor::UMassProcessor()
```

AST · строки 137–140

```
138 Инициализирует — : ExecutionFlags(static_cast<int32>(EProcessorExecutionFlags::Server | EProcessorExecutionFlags::Standalone))
139 Пустое тело функции.
```

<a id="sym-1459385"></a>

## UMassProcessor::CallInitialize

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 142 · function

```
void UMassProcessor::CallInitialize(const TNotNull<UObject * > Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 142–196

```
144 Если (ensure(HasAnyFlags(RF_ClassDefaultObject) == false && GetClass()->HasAnyClassFlags(CLASS_Abstract) == false))
148   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
149     Если (EntityManager.Get().DebugHasAllDebugFeatures(FMassEntityManager::EDebugFeatures::TraceProcessors))
151       Записывает в DebugDescription значение *GetProcessorName()
152       Объявляет — FString NetMode = EntityManager.Get().GetWorld() ? ToString(EntityManager.Get().GetWorld()->GetNetMode()) : TEXT("None");
154       Вызывает DebugDescription.Reserve(DebugDescription.Len() + 2 + NetMode.Len() + 1)
155       Вызывает DebugDescription.Append(TEXT(" ("))
156       Вызывает DebugDescription.Append(*NetMode)
157       Вызывает DebugDescription.Append(TEXT(")"))
159     Иначе
161       Записывает в DebugDescription значение FString::Printf(TEXT("%s (%s)"), *GetProcessorName(), EntityManager.Get().GetWorld() ? *ToString(EntityManager.Get().GetWorld()->GetNetMode()) : TEXT("No World"))
165   Перебор — for (FMassEntityQuery* Query : OwnedQueries)
170     Вызывает checkfSlow(Query, TEXT("We never expect nulls in OwnedQueries - those pointers are supposed to point at member variable."))
171     Вызывает Query->Initialize(EntityManager)
174   Вызывает ConfigureQueries(EntityManager)
176   Вызывает ResolveRequestedArchetypes(EntityManager.Get())
178   Объявляет — bool bNeedsGameThread = ProcessorRequirements.DoesRequireGameThreadExecution();
179   Перебор — for (FMassEntityQuery* QueryPtr : OwnedQueries)
181     Вызывает CA_ASSUME(QueryPtr)
182     Записывает в bNeedsGameThread значение (bNeedsGameThread || QueryPtr->DoesRequireGameThreadExecution())
185   Вызывает UE_CLOGF(bRequiresGameThreadExecution != bNeedsGameThread, LogMass, Verbose , "%ls is marked bRequiresGameThreadExecution = %ls, while the registered queries' or processor requirements indicate the opposite" , *GetProcessorName(), bRequiresGameThreadExecution ? TEXT("TRUE") : TEXT("FALSE"))
190   Записывает в bRequiresGameThreadExecution значение bRequiresGameThreadExecution || bNeedsGameThread
192   Вызывает InitializeInternal(*Owner, EntityManager)
194   Записывает в bInitialized значение true
```

<a id="sym-1459386"></a>

## UMassProcessor::ResolveRequestedArchetypes

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 198 · function

```
void UMassProcessor::ResolveRequestedArchetypes(const FMassEntityManager & EntityManager)
```

AST · строки 198–219

```
200 Если (bCreatedArchetypeHandlesResolved)
202   Завершает вызов без значения
205 Вызывает ProcessorEntityCreationRequirements.ResolveArchetypes(EntityManager)
207 Перебор — for (FMassEntityQuery* QueryPtr : OwnedQueries)
209   Вызывает CA_ASSUME(QueryPtr)
211   Объявляет — FMassEntityCreationRequirements& QueryEntityCreationRequirements = QueryPtr->GetEntityCreationRequirements();
213   Вызывает QueryEntityCreationRequirements.ResolveArchetypes(EntityManager)
215   Записывает в bQueryHasEntityCreationRequirements значение bQueryHasEntityCreationRequirements || !QueryEntityCreationRequirements.IsEmpty()
218 Записывает в bCreatedArchetypeHandlesResolved значение true
```

<a id="sym-1459387"></a>

## UMassProcessor::ClearArchetypesCreatedHandles

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 221 · function

```
void UMassProcessor::ClearArchetypesCreatedHandles()
```

AST · строки 221–234

```
223 Записывает в bCreatedArchetypeHandlesResolved значение false
224 Вызывает ProcessorEntityCreationRequirements.ClearCreatedArchetypeHandles()
226 Перебор — for (FMassEntityQuery* QueryPtr : OwnedQueries)
228   Вызывает CA_ASSUME(QueryPtr)
230   Объявляет — FMassEntityCreationRequirements& QueryEntityCreationRequirements = QueryPtr->GetEntityCreationRequirements();
232   Вызывает QueryEntityCreationRequirements.ClearCreatedArchetypeHandles()
```

<a id="sym-1459388"></a>

## UMassProcessor::InitializeInternal

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 236 · function

```
void UMassProcessor::InitializeInternal(UObject &,const TSharedRef<FMassEntityManager> &)
```

AST · строки 236–239

```
237 Пустое тело функции.
```

<a id="sym-1459389"></a>

## UMassProcessor::ConfigureQueries

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 241 · function

```
void UMassProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> &)
```

AST · строки 241–253

```
243 Если (AutoExecuteQuery.IsValid())
245   Вызывает AutoExecuteQuery->ConfigureQuery(ProcessorRequirements)
247 Иначе
249   Вызывает UE_CVLOG_UELOG(OwnedQueries.Num(), this, LogMass, Warning , TEXT("%s has entity queries registered. Make sure to override ConfigureQueries to configure the queries, and do not call the Super implementation") , *GetProcessorName())
```

<a id="sym-1459390"></a>

## UMassProcessor::SetShouldAutoRegisterWithGlobalList

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 255 · function

```
void UMassProcessor::SetShouldAutoRegisterWithGlobalList(const bool bAutoRegister)
```

AST · строки 255–270

```
257 Если (ensureMsgf(HasAnyFlags(RF_ClassDefaultObject), TEXT("Setting bAutoRegisterWithProcessingPhases for non-CDOs has no effect")))
259   Записывает в bAutoRegisterWithProcessingPhases значение bAutoRegister
260   Ветка препроцессора — #if WITH_EDITOR
261     Если (UClass* Class = GetClass())
263       Если (FProperty* AutoRegisterProperty = Class->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMassProcessor, bAutoRegisterWithProcessingPhases)))
265         Вызывает UpdateSinglePropertyInConfigFile(AutoRegisterProperty, *GetDefaultConfigFilename())
```

<a id="sym-1459391"></a>

## UMassProcessor::GetArchetypesMatchingOwnedQueries

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 272 · function

```
void UMassProcessor::GetArchetypesMatchingOwnedQueries(const FMassEntityManager & EntityManager,TArray<FMassArchetypeHandle> & OutArchetype)
```

AST · строки 272–286

```
274 Вызывает UE_CLOGF(OwnedQueries.Num() == 0, LogMass, Warning, "%ls has no registered queries while being asked for matching archetypes", *GetName())
276 Перебор — for (FMassEntityQuery* QueryPtr : OwnedQueries)
278   Вызывает CA_ASSUME(QueryPtr)
279   Вызывает QueryPtr->CacheArchetypes()
281   Перебор — for (const FMassArchetypeHandle& ArchetypeHandle : QueryPtr->GetArchetypes())
283     Вызывает OutArchetype.AddUnique(ArchetypeHandle)
```

<a id="sym-1459392"></a>

## UMassProcessor::DoesAnyArchetypeMatchOwnedQueries

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 288 · function

```
bool UMassProcessor::DoesAnyArchetypeMatchOwnedQueries(const FMassEntityManager & EntityManager)
```

AST · строки 288–301

```
290 Перебор — for (FMassEntityQuery* QueryPtr : OwnedQueries)
292   Вызывает CA_ASSUME(QueryPtr)
293   Вызывает QueryPtr->CacheArchetypes()
295   Если (QueryPtr->GetArchetypes().Num() > 0)
297     Возвращает true
300 Возвращает false
```

<a id="sym-1459393"></a>

## UMassProcessor::PostInitProperties

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 303 · function

```
void UMassProcessor::PostInitProperties()
```

AST · строки 303–324

```
306 Объявляет — TArray<FName> HardcodedExecuteAfter = ExecutionOrder.ExecuteAfter;
307 Объявляет — TArray<FName> HardcodedExecuteBefore = ExecutionOrder.ExecuteBefore;
309 Вызывает Super::PostInitProperties()
312 Перебор — for (const FName& Name : HardcodedExecuteAfter)
314   Вызывает ExecutionOrder.ExecuteAfter.AddUnique(Name)
316 Перебор — for (const FName& Name : HardcodedExecuteBefore)
318   Вызывает ExecutionOrder.ExecuteBefore.AddUnique(Name)
321 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
322   Записывает в StatId значение GetProcessorName()
```

<a id="sym-1459394"></a>

## UMassProcessor::CallExecute

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 326 · function

```
void UMassProcessor::CallExecute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 326–370

```
328 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_ExecuteProcessor)
329 Если (LIKELY(ensureMsgf(IsActive(), TEXT("Trying to CallExecute for an inactive processor %s"), *GetProcessorName())))
331   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*StatId)
332   Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/ExecuteProcessor"))
335   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
336     Вызывает Context.DebugSetExecutionDesc(DebugDescription)
337     Вызывает Context.DebugSetProcessor(this)
340   Объявляет — bool bAllRequirementsMet = false;
343   Объявляет — FStringOutputDevice ErrorOutput;
344   Объявляет — UE::Mass::ErrorReporting::FScopedOutputDevice ScopedOutput(ErrorOutput);
350   Записывает в bAllRequirementsMet значение Context.CacheSubsystemRequirements(ProcessorRequirements)
351   Если (!bAllRequirementsMet)
353     Вызывает UE_VLOG_UELOG(this, LogMass, Log, TEXT("%s Skipping Execute due to subsystem requirements not being met: %s"), *GetProcessorName(), *ErrorOutput)
357   Если (bAllRequirementsMet)
359     Вызывает Context.SetActiveArchetypeRequirements(&ProcessorEntityCreationRequirements)
360     Вызывает Execute(EntityManager, Context)
363   Вызывает Context.SetActiveArchetypeRequirements(nullptr)
365   Если (ActivationState == EActivationState::OneShot)
367     Вызывает MakeInactive()
```

<a id="sym-1459395"></a>

## UMassProcessor::Execute

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 372 · function

```
void UMassProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 372–383

```
374 Если (AutoExecuteQuery.IsValid())
376   Вызывает AutoExecuteQuery->CallExecute(Context)
378 Иначе
380   Объявляет — static constexpr TCHAR MessageFormat[] = TEXT("UMassProcessor::Execute should never be called without an AutoExecuteQuery set. Override the function or populate AutoExecuteQuery. Processor name: %s");
381   Вызывает checkf(false, MessageFormat, *GetProcessorName())
```

<a id="sym-1459396"></a>

## UMassProcessor::ShouldAllowQueryBasedPruning

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 385 · function

```
bool UMassProcessor::ShouldAllowQueryBasedPruning(const bool bRuntimeMode) const
```

AST · строки 385–388

```
387 Возвращает bRuntimeMode && QueryBasedPruning == EMassQueryBasedPruning::Prune
```

<a id="sym-1459397"></a>

## UMassProcessor::GetProcessingPhase

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 390 · function

```
EMassProcessingPhase UMassProcessor::GetProcessingPhase() const
```

AST · строки 390–393

```
392 Возвращает ProcessingPhase
```

<a id="sym-1459398"></a>

## UMassProcessor::SetProcessingPhase

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 395 · function

```
void UMassProcessor::SetProcessingPhase(EMassProcessingPhase Phase)
```

Выполняет присваивание ProcessingPhase из Phase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 395–398

```
397 Записывает в ProcessingPhase значение Phase
```

<a id="sym-1459399"></a>

## UMassProcessor::ExportRequirements

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 400 · function

```
void UMassProcessor::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

AST · строки 400–411

```
402 Вызывает ProcessorRequirements.ExportRequirements(OutRequirements)
404 Перебор — for (FMassEntityQuery* Query : OwnedQueries)
406   Вызывает CA_ASSUME(Query)
407   Вызывает Query->ExportRequirements(OutRequirements)
410 Вызывает ProcessorEntityCreationRequirements.ExportRequirements(OutRequirements)
```

<a id="sym-1459400"></a>

## UMassProcessor::HasEntityCreationRequirements

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 413 · function

```
bool UMassProcessor::HasEntityCreationRequirements()
```

AST · строки 413–416

```
415 Возвращает bQueryHasEntityCreationRequirements || !ProcessorEntityCreationRequirements.IsEmpty()
```

<a id="sym-1459401"></a>

## UMassProcessor::ExportArchetypesCreated

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 418 · function

```
void UMassProcessor::ExportArchetypesCreated(TArray<FMassArchetypeHandle> & OutArchetypes)
```

AST · строки 418–426

```
420 Вызывает OutArchetypes.Append(ProcessorEntityCreationRequirements.GetCreatedArchetypes())
421 Перебор — for (FMassEntityQuery* Query : OwnedQueries)
423   Вызывает CA_ASSUME(Query)
424   Вызывает OutArchetypes.Append(Query->GetEntityCreationRequirements().GetCreatedArchetypes())
```

<a id="sym-1459402"></a>

## UMassProcessor::RegisterQuery

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 428 · function

```
void UMassProcessor::RegisterQuery(FMassEntityQuery & Query)
```

AST · строки 428–445

```
430 Объявляет — const uintptr_t ThisStart = reinterpret_cast<uintptr_t>(this);
431 Объявляет — const uintptr_t ThisEnd = ThisStart + GetClass()->GetStructureSize();
432 Объявляет — const uintptr_t QueryStart = reinterpret_cast<uintptr_t>(&Query);
433 Объявляет — const uintptr_t QueryEnd = QueryStart + sizeof(FMassEntityQuery);
435 Если (QueryStart >= ThisStart && QueryEnd <= ThisEnd)
437   Вызывает OwnedQueries.AddUnique(&Query)
439 Иначе
441   Объявляет — static constexpr TCHAR MessageFormat[] = TEXT("Registering entity query for %s while the query is not given processor's member variable. Skipping.");
442   Вызывает checkf(false, MessageFormat, *GetProcessorName())
443   Вызывает UE_LOG(LogMass, Error, MessageFormat, *GetProcessorName())
```

<a id="sym-1459403"></a>

## UMassProcessor::DispatchProcessorTasks

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 447 · function

```
FGraphEventRef UMassProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & Prerequisites)
```

AST · строки 447–462

```
449 Объявляет — FGraphEventRef ReturnVal;
450 Если (LIKELY(ensureMsgf(IsActive(), TEXT("Trying to dispatch processor task for inactive processor %s"), *GetProcessorName())))
452   Если (bRequiresGameThreadExecution)
454     Записывает в ReturnVal значение TGraphTask<FMassProcessorsTask_GameThread>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(EntityManager, ExecutionContext, *this)
456   Иначе
458     Записывает в ReturnVal значение TGraphTask<FMassProcessorTask>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(EntityManager, ExecutionContext, *this)
461 Возвращает ReturnVal
```

<a id="sym-1459404"></a>

## UMassProcessor::GetProcessorName

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 464 · function

```
FString UMassProcessor::GetProcessorName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает GetName()
```

<a id="sym-1459405"></a>

## UMassProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 469 · function

```
void UMassProcessor::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 469–474

```
471 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
472   Вызывает Ar.Logf(TEXT("%*s%s"), Indent, TEXT(""), *GetProcessorName())
```

<a id="sym-1459406"></a>

## UMassCompositeProcessor::UMassCompositeProcessor

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 479 · function

```
UMassCompositeProcessor::UMassCompositeProcessor()
```

AST · строки 479–486

```
480 Инициализирует — : GroupName(TEXT("None"))
485 Записывает в bAutoRegisterWithProcessingPhases значение false
```

<a id="sym-1459407"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 488 · function

```
void UMassCompositeProcessor::SetChildProcessors(TArrayView<UMassProcessor * > InProcessors)
```

Передаёт управление ChildPipeline.SetProcessors с аргументами InProcessors. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает ChildPipeline.SetProcessors(InProcessors)
```

<a id="sym-1459408"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 493 · function

```
void UMassCompositeProcessor::SetChildProcessors(TArray<TObjectPtr<UMassProcessor>> && InProcessors)
```

AST · строки 493–496

```
495 Вызывает ChildPipeline.SetProcessors(MoveTemp(InProcessors))
```

<a id="sym-1459409"></a>

## UMassCompositeProcessor::ConfigureQueries

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 498 · function

```
void UMassCompositeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 498–501

```
499 Пустое тело функции.
```

<a id="sym-1459410"></a>

## UMassCompositeProcessor::DispatchProcessorTasks

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 503 · function

```
FGraphEventRef UMassCompositeProcessor::DispatchProcessorTasks(const TSharedPtr<FMassEntityManager> & EntityManager,FMassExecutionContext & ExecutionContext,const FGraphEventArray & InPrerequisites)
```

AST с фрагментами · строки 503–591

```
505 Объявляет — FGraphEventArray Events;
506 Вызывает Events.AddDefaulted(FlatProcessingGraph.Num())
508 Объявляет — FGraphEventArray Prerequisites;
510 Объявляет — TArray<FGraphEventArray> AdditionalEvents;
512 Цикл — for (int32 NodeIndex = 0; NodeIndex < FlatProcessingGraph.Num(); ++NodeIndex)
514   Объявляет — FDependencyNode& ProcessingNode = FlatProcessingGraph[NodeIndex];
516   Если (ensureMsgf(ProcessingNode.Processor, TEXT("We don't expect any group nodes at this point. If we get any there's a bug in dependencies solving.")))
518     Вызывает Prerequisites.Reset(ProcessingNode.Dependencies.Num())
519     Перебор — for (const int32 DependencyIndex : ProcessingNode.Dependencies)
521       Вызывает checkSlow(DependencyIndex < NodeIndex)
522       Вызывает Prerequisites.Add(Events[DependencyIndex])
525     Если (AdditionalEvents.Num())
527       Перебор — for (const int32 DependencyIndex : ProcessingNode.Dependencies)
529         Вызывает Prerequisites.Append(AdditionalEvents[DependencyIndex])
533     Если (ProcessingNode.Processor->IsActive())
535       Записывает в Events[NodeIndex] значение ProcessingNode.Processor->DispatchProcessorTasks(EntityManager, ExecutionContext, Prerequisites)
537     Иначе
539       Если (AdditionalEvents.Num() == 0)
542         Вызывает AdditionalEvents.AddDefaulted(FlatProcessingGraph.Num())
550       Вызывает AdditionalEvents[NodeIndex].Append(MoveTemp(Prerequisites))
555 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
556   Если (UE::Mass::Debug::bLogProcessingGraphEveryFrame || bDebugLogNewProcessingGraph)
558     Объявляет — FScopedCategoryAndVerbosityOverride LogOverride(TEXT("LogMass"), ELogVerbosity::Log);
560     Цикл — for (int i = 0; i < FlatProcessingGraph.Num(); ++i)
562       Объявляет — FDependencyNode& ProcessingNode = FlatProcessingGraph[i];
563       Объявляет — FString DependenciesDesc;
564       Перебор — for (const int32 DependencyIndex : ProcessingNode.Dependencies)
566         Обновляет DependenciesDesc операцией += с FString::Printf(TEXT("%s, "), *FlatProcessingGraph[DependencyIndex].Name.ToString())
569       Вызывает check(ProcessingNode.Processor)
570       Если (Events[i].IsValid())
572         Вызывает PROCESSOR_TASK_LOG(TEXT("Task %u %s%s%s"), Events[i]->GetTraceId(), *ProcessingNode.Processor->GetProcessorName() , DependenciesDesc.Len() > 0 ? TEXT(" depends on ") : TEXT(""), *DependenciesDesc)
575       Иначе
577         Вызывает ensureMsgf(ProcessingNode.Processor->IsActive() == false, TEXT("This path is expected to trigger only for inactive processors"))
578         Вызывает PROCESSOR_TASK_LOG(TEXT("Task [INACTIVE] %s%s%s"), *ProcessingNode.Processor->GetProcessorName() , DependenciesDesc.Len() > 0 ? TEXT(" depends on ") : TEXT(""), *DependenciesDesc)
583     Записывает в bDebugLogNewProcessingGraph значение false
587 Объявляет — FGraphEventRef CompletionEvent = FFunctionGraphTask::CreateAndDispatchWhenReady([this](){} , GET_STATID(Mass_GroupCompletedTask), &Events, ENamedThreads::AnyHiPriThreadHiPriTask);
590 Возвращает CompletionEvent
```

<a id="sym-1459411"></a>

## UMassCompositeProcessor::DispatchProcessorTasks::__anon038a09670202

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 587 · function

```
UMassCompositeProcessor::DispatchProcessorTasks::__anon038a09670202()
```

Лямбда AST · строки 587–587

```
587 Захват лямбды — [this]
587 Пустое тело функции.
```

<a id="sym-1459412"></a>

## UMassCompositeProcessor::Execute

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 593 · function

```
void UMassCompositeProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 593–602

```
595 Перебор — for (UMassProcessor* Proc : ChildPipeline.GetMutableProcessors())
597   Если (LIKELY(ensure(Proc) && Proc->IsActive()))
599     Вызывает Proc->CallExecute(EntityManager, Context)
```

<a id="sym-1459413"></a>

## UMassCompositeProcessor::InitializeInternal

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 604 · function

```
void UMassCompositeProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 604–608

```
606 Вызывает ChildPipeline.Initialize(Owner, EntityManager)
607 Вызывает Super::InitializeInternal(Owner, EntityManager)
```

<a id="sym-1459414"></a>

## UMassCompositeProcessor::SetProcessors

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 610 · function

```
void UMassCompositeProcessor::SetProcessors(TArrayView<UMassProcessor * > InProcessorInstances,const TSharedPtr<FMassEntityManager> & EntityManager)
```

AST · строки 610–623

```
613 Объявляет — FMassProcessorDependencySolver Solver(InProcessorInstances);
614 Объявляет — TArray<FMassProcessorOrderInfo> SortedProcessors;
615 Вызывает Solver.ResolveDependencies(SortedProcessors, EntityManager)
617 Вызывает UpdateProcessorsCollection(SortedProcessors)
619 Если (Solver.IsSolvingForSingleThread() == false)
621   Вызывает BuildFlatProcessingGraph(SortedProcessors)
```

<a id="sym-1459415"></a>

## UMassCompositeProcessor::BuildFlatProcessingGraph

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 625 · function

```
void UMassCompositeProcessor::BuildFlatProcessingGraph(TConstArrayView<FMassProcessorOrderInfo> SortedProcessors)
```

AST · строки 625–680

```
627 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Mass_BuildFlatProcessingGraph)
628 Ветка препроцессора — #if !MASS_DO_PARALLEL
629   Вызывает UE_LOGF(LogMass, Warning , "MassCompositeProcessor::BuildFlatProcessingGraph is not expected to run in a single-threaded Mass setup. The flat graph will not be used at runtime.")
633 Вызывает FlatProcessingGraph.Reset()
637 Объявляет — TMap<FName, int32> NameToDependencyIndex;
638 Вызывает NameToDependencyIndex.Reserve(SortedProcessors.Num())
639 Объявляет — TArray<int32> SuperGroupDependency;
640 Перебор — for (const FMassProcessorOrderInfo& Element : SortedProcessors)
642   Вызывает NameToDependencyIndex.Add(Element.Name, FlatProcessingGraph.Num())
645   Вызывает checkSlow(Element.Processor)
646   Объявляет — FDependencyNode& Node = FlatProcessingGraph.Add_GetRef({ Element.Name, Element.Processor });
647   Вызывает Node.Dependencies.Reserve(Element.Dependencies.Num())
648   Перебор — for (FName DependencyName : Element.Dependencies)
650     Вызывает checkSlow(DependencyName.IsNone() == false)
651     Вызывает Node.Dependencies.Add(NameToDependencyIndex.FindChecked(DependencyName))
653   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
654     Записывает в Node.SequenceIndex значение Element.SequenceIndex
658 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
659   Объявляет — FScopedCategoryAndVerbosityOverride LogOverride(TEXT("LogMass"), ELogVerbosity::Log);
660   Вызывает UE_LOGF(LogMass, Log, "%ls flat processing graph:", *GroupName.ToString())
662   Объявляет — int32 Index = 0;
663   Перебор — for (const FDependencyNode& ProcessingNode : FlatProcessingGraph)
665     Объявляет — FString DependenciesDesc;
666     Перебор — for (const int32 DependencyIndex : ProcessingNode.Dependencies)
668       Обновляет DependenciesDesc операцией += с FString::Printf(TEXT("%d, "), DependencyIndex)
670     Если (ProcessingNode.Processor)
672       Вызывает UE_LOGF(LogMass, Log, "[%2d]%*ls%ls%ls%ls", Index, ProcessingNode.SequenceIndex * 2, TEXT(""), *ProcessingNode.Processor->GetProcessorName() , DependenciesDesc.Len() > 0 ? TEXT(" depends on ") : TEXT(""), *DependenciesDesc)
675     Операция — ++Index
678   Записывает в bDebugLogNewProcessingGraph значение UE::Mass::Debug::bLogNewProcessingGraph
```

<a id="sym-1459416"></a>

## UMassCompositeProcessor::UpdateProcessorsCollection

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 682 · function

```
void UMassCompositeProcessor::UpdateProcessorsCollection(TArrayView<FMassProcessorOrderInfo> InOutOrderedProcessors,EProcessorExecutionFlags InWorldExecutionFlags)
```

AST · строки 682–724

```
684 Объявляет — TArray<TObjectPtr<UMassProcessor>> ExistingProcessors(ChildPipeline.GetMutableProcessors());
685 Вызывает ChildPipeline.Reset()
687 Объявляет — const UWorld* World = GetWorld();
688 Объявляет — const UMassEntitySettings* Settings = GetDefault<UMassEntitySettings>();
689 Вызывает check(Settings)
691 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(World, InWorldExecutionFlags);
692 Объявляет — const FMassProcessingPhaseConfig& PhaseConfig = Settings->GetProcessingPhaseConfig(ProcessingPhase);
694 Перебор — for (FMassProcessorOrderInfo& ProcessorInfo : InOutOrderedProcessors)
696   Если (ensureMsgf(ProcessorInfo.NodeType == FMassProcessorOrderInfo::EDependencyNodeType::Processor, TEXT("Encountered unexpected FMassProcessorOrderInfo::EDependencyNodeType while populating %s"), *GetGroupName().ToString()))
698     Вызывает checkSlow(ProcessorInfo.Processor)
699     Если (ProcessorInfo.Processor->ShouldExecute(WorldExecutionFlags))
704       Если (ProcessorInfo.Processor->ShouldAllowMultipleInstances() == false)
706         Объявляет — TObjectPtr<UMassProcessor>* FoundProcessor = ExistingProcessors.FindByPredicate([ProcessorClass = ProcessorInfo.Processor->GetClass()](TObjectPtr<UMassProcessor>& Element) { return Element && (Element->GetClass() == ProcessorClass); });
711         Если (FoundProcessor)
715           Записывает в ProcessorInfo.Processor значение FoundProcessor->Get()
719       Вызывает CA_ASSUME(ProcessorInfo.Processor)
720       Вызывает ChildPipeline.AppendProcessor(*ProcessorInfo.Processor)
```

<a id="sym-1459417"></a>

## UMassCompositeProcessor::UpdateProcessorsCollection::__anon038a09670302

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 707 · function

```
UMassCompositeProcessor::UpdateProcessorsCollection::__anon038a09670302(TObjectPtr<UMassProcessor>& Element)
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — [ProcessorClass = ProcessorInfo.Processor->GetClass()]
708 Возвращает Element && (Element->GetClass() == ProcessorClass)
```

<a id="sym-1459418"></a>

## UMassCompositeProcessor::GetProcessorName

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 726 · function

```
FString UMassCompositeProcessor::GetProcessorName() const
```

Возвращает результат GroupName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–729

```
728 Возвращает GroupName.ToString()
```

<a id="sym-1459419"></a>

## UMassCompositeProcessor::DebugOutputDescription

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 731 · function

```
void UMassCompositeProcessor::DebugOutputDescription(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 731–749

```
733 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
734   Если (ChildPipeline.Num() == 0)
736     Вызывает Ar.Logf(TEXT("%*sGroup %s: []"), Indent, TEXT(""), *GroupName.ToString())
738   Иначе
740     Вызывает Ar.Logf(TEXT("%*sGroup %s:"), Indent, TEXT(""), *GroupName.ToString())
741     Перебор — for (UMassProcessor* Proc : ChildPipeline.GetProcessors())
743       Вызывает check(Proc)
744       Вызывает Ar.Logf(TEXT("\n"))
745       Вызывает Proc->DebugOutputDescription(Ar, Indent + 3)
```

<a id="sym-1459420"></a>

## UMassCompositeProcessor::SetProcessingPhase

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 751 · function

```
void UMassCompositeProcessor::SetProcessingPhase(EMassProcessingPhase Phase)
```

AST · строки 751–758

```
753 Вызывает Super::SetProcessingPhase(Phase)
754 Перебор — for (UMassProcessor* Proc : ChildPipeline.GetMutableProcessors())
756   Вызывает Proc->SetProcessingPhase(Phase)
```

<a id="sym-1459421"></a>

## UMassCompositeProcessor::SetGroupName

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 760 · function

```
void UMassCompositeProcessor::SetGroupName(FName NewName)
```

AST · строки 760–766

```
762 Записывает в GroupName значение NewName
763 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
764   Записывает в StatId значение GroupName.ToString()
```

<a id="sym-1459422"></a>

## UMassCompositeProcessor::AddGroupedProcessor

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 768 · function

```
void UMassCompositeProcessor::AddGroupedProcessor(FName RequestedGroupName,UMassProcessor & Processor)
```

AST · строки 768–781

```
770 Если (RequestedGroupName.IsNone() || RequestedGroupName == GroupName)
772   Вызывает ChildPipeline.AppendProcessor(Processor)
774 Иначе
776   Объявляет — FString RemainingGroupName;
777   Объявляет — UMassCompositeProcessor* GroupProcessor = FindOrAddGroupProcessor(RequestedGroupName, &RemainingGroupName);
778   Вызывает check(GroupProcessor)
779   Вызывает GroupProcessor->AddGroupedProcessor(FName(*RemainingGroupName), Processor)
```

<a id="sym-1459423"></a>

## UMassCompositeProcessor::FindOrAddGroupProcessor

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 783 · function

```
UMassCompositeProcessor * UMassCompositeProcessor::FindOrAddGroupProcessor(FName RequestedGroupName,FString * OutRemainingGroupName)
```

AST · строки 783–803

```
785 Объявляет — UMassCompositeProcessor* GroupProcessor = nullptr;
786 Объявляет — const FString NameAsString = RequestedGroupName.ToString();
787 Объявляет — FString TopGroupName;
788 Если (NameAsString.Split(TEXT("."), &TopGroupName, OutRemainingGroupName))
790   Записывает в RequestedGroupName значение FName(*TopGroupName)
792 Записывает в GroupProcessor значение ChildPipeline.FindTopLevelGroupByName(RequestedGroupName)
794 Если (GroupProcessor == nullptr)
796   Вызывает check(GetOuter())
797   Записывает в GroupProcessor значение NewObject<UMassCompositeProcessor>(GetOuter())
798   Вызывает GroupProcessor->SetGroupName(RequestedGroupName)
799   Вызывает ChildPipeline.AppendProcessor(*GroupProcessor)
802 Возвращает GroupProcessor
```

<a id="sym-1459424"></a>

## UMassProcessor::Initialize

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 809 · function

```
void UMassProcessor::Initialize(UObject & Owner)
```

AST · строки 809–816

```
811 Объявляет — FMassEntityManager* EntityManager = UE::Mass::Utils::GetEntityManager(Owner.GetWorld());
812 Если (ensureMsgf(EntityManager, TEXT("Unable to determine the current MassEntityManager")))
814   Вызывает InitializeInternal(Owner, EntityManager->AsShared())
```

<a id="sym-1459425"></a>

## UMassCompositeProcessor::SetChildProcessors

Source/Runtime/MassEntity/Private/MassProcessor.cpp, строка 818 · function

```
void UMassCompositeProcessor::SetChildProcessors(TArray<UMassProcessor * > && InProcessors)
```

AST · строки 818–821

```
820 Вызывает SetChildProcessors(MakeArrayView(InProcessors.GetData(), InProcessors.Num()))
```

<a id="sym-1459426"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMassDependencies,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1459427"></a>

## UE::Mass::Private::NameViewToString

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 20 · function

```
FString UE::Mass::Private::NameViewToString(TConstArrayView<FName> View)
```

AST · строки 20–32

```
22 Если (View.Num() == 0)
24   Возвращает TEXT("[]")
26 Объявляет — FString ReturnVal = FString::Printf(TEXT("[%s"), *View[0].ToString());
27 Цикл — for (int i = 1; i < View.Num(); ++i)
29   Обновляет ReturnVal операцией += с FString::Printf(TEXT(", %s"), *View[i].ToString())
31 Возвращает ReturnVal + TEXT("]")
```

<a id="sym-1459428"></a>

## UE::Mass::Private::DoArchetypeContainersOverlap

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 34 · function

```
bool UE::Mass::Private::DoArchetypeContainersOverlap(TConstArrayView<FMassArchetypeHandle> A,const TArray<FMassArchetypeHandle> & B)
```

AST · строки 34–44

```
36 Перебор — for (const FMassArchetypeHandle& HandleA : A)
38   Если (B.Contains(HandleA))
40     Возвращает true
43 Возвращает false
```

<a id="sym-1459429"></a>

## UE::Mass::Private::LogCycle

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 47 · function

```
void UE::Mass::Private::LogCycle(TArray<FMassProcessorDependencySolver::FNode> AllNodes,TConstArrayView<int32> CycleIndices,TArray<uint32> & InOutReportedCycleHashes)
```

AST · строки 47–109

```
49 Вызывает check(CycleIndices.Num())
57 Объявляет — int32 CycleStartElementIndex = INDEX_NONE;
58 Перебор — for (const int32 CycleNodeIndex : CycleIndices)
60   Если (Algo::Count(CycleIndices, CycleNodeIndex) > 1)
62     Записывает в CycleStartElementIndex значение CycleIndices.Find(CycleNodeIndex)
63     Выходит из ближайшего цикла или switch — break;
68 Объявляет — const int32 CycleLength = MakeArrayView(&CycleIndices[CycleStartElementIndex + 1], CycleIndices.Num() - CycleStartElementIndex - 1).Find(CycleIndices[CycleStartElementIndex]) + 1;
69 Вызывает check(CycleLength > 0)
71 Объявляет — TConstArrayView<int32> CycleView = MakeArrayView(&CycleIndices[CycleStartElementIndex], CycleLength);
73 Объявляет — const int32* MinElementIndex = Algo::MinElement(CycleView);
74 Вызывает check(MinElementIndex)
75 Объявляет — const int32 LowestCycleElementIndex = CycleView.Find(*MinElementIndex);
78 Объявляет — int32 ElementIndex = LowestCycleElementIndex;
79 Объявляет — uint32 CycleHash = static_cast<uint32>(CycleView[ElementIndex++]);
80 Цикл — for (int32 CycleCounter = 1; CycleCounter < CycleView.Num(); ++CycleCounter)
82   Обновляет ElementIndex операцией %= с CycleView.Num()
83   Записывает в CycleHash значение HashCombine(CycleHash, CycleView[ElementIndex++])
86 Если (InOutReportedCycleHashes.Find(CycleHash) == INDEX_NONE)
88   Вызывает InOutReportedCycleHashes.Add(CycleHash)
90   Вызывает UE_LOGF(LogMassDependencies, Error, "Detected processing dependency cycle:")
92   Перебор — for (const int32 CycleNodeIndex : CycleView)
94     Если (const UMassProcessor* Processor = AllNodes[CycleNodeIndex].Processor)
96       Вызывает UE_LOGF(LogMassDependencies, Warning, "\t%ls, group: %ls, before: %ls, after %ls" , *Processor->GetName() , *Processor->GetExecutionOrder().ExecuteInGroup.ToString() , *NameViewToString(Processor->GetExecutionOrder().ExecuteBefore) , *NameViewToString(Processor->GetExecutionOrder().ExecuteAfter))
102     Иначе
105       Вызывает UE_LOGF(LogMassDependencies, Warning, "\tGroup %ls", *AllNodes[CycleNodeIndex].Name.ToString())
```

<a id="sym-1459430"></a>

## FMassExecutionRequirements::Append

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 135 · function

```
void FMassExecutionRequirements::Append(const FMassExecutionRequirements & Other)
```

AST · строки 135–155

```
137 Цикл — for (int i = 0; i < EMassAccessOperation::MAX; ++i)
139   Обновляет Fragments[i] операцией += с Other.Fragments[i]
140   Обновляет IndirectFragments[i] операцией += с Other.IndirectFragments[i]
141   Обновляет ChunkFragments[i] операцией += с Other.ChunkFragments[i]
142   Обновляет SharedFragments[i] операцией += с Other.SharedFragments[i]
143   Обновляет RequiredSubsystems[i] операцией += с Other.RequiredSubsystems[i]
144   Обновляет SparseElements[i] операцией += с Other.SparseElements[i]
146 Обновляет ConstSharedFragments.Read операцией += с Other.ConstSharedFragments.Read
148 Обновляет RequiredAllTags операцией += с Other.RequiredAllTags
149 Обновляет RequiredAnyTags операцией += с Other.RequiredAnyTags
150 Обновляет RequiredNoneTags операцией += с Other.RequiredNoneTags
154 Записывает в ResourcesUsedCount значение INDEX_NONE
```

<a id="sym-1459431"></a>

## FMassExecutionRequirements::CountResourcesUsed

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 157 · function

```
void FMassExecutionRequirements::CountResourcesUsed()
```

AST · строки 157–170

```
159 Записывает в ResourcesUsedCount значение ConstSharedFragments.Read.CountStoredTypes()
161 Цикл — for (int i = 0; i < EMassAccessOperation::MAX; ++i)
163   Обновляет ResourcesUsedCount операцией += с Fragments[i].CountStoredTypes()
164   Обновляет ResourcesUsedCount операцией += с IndirectFragments[i].CountStoredTypes()
165   Обновляет ResourcesUsedCount операцией += с ChunkFragments[i].CountStoredTypes()
166   Обновляет ResourcesUsedCount операцией += с SharedFragments[i].CountStoredTypes()
167   Обновляет ResourcesUsedCount операцией += с RequiredSubsystems[i].CountStoredTypes()
168   Обновляет ResourcesUsedCount операцией += с SparseElements[i].CountStoredTypes()
```

<a id="sym-1459432"></a>

## FMassExecutionRequirements::GetTotalBitsUsedCount

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 172 · function

```
int32 FMassExecutionRequirements::GetTotalBitsUsedCount()
```

AST · строки 172–178

```
174 Вызывает CountResourcesUsed()
176 Возвращает ResourcesUsedCount + RequiredAllTags.CountStoredTypes() + RequiredAnyTags.CountStoredTypes() + RequiredNoneTags.CountStoredTypes()
```

<a id="sym-1459433"></a>

## FMassExecutionRequirements::IsEmpty

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 180 · function

```
bool FMassExecutionRequirements::IsEmpty() const
```

AST · строки 180–186

```
182 Возвращает Fragments.IsEmpty() && IndirectFragments.IsEmpty() && ChunkFragments.IsEmpty() && SharedFragments.IsEmpty() && ConstSharedFragments.IsEmpty() && RequiredSubsystems.IsEmpty() && SparseElements.IsEmpty() && RequiredAllTags.IsEmpty() && RequiredAnyTags.IsEmpty() && RequiredNoneTags.IsEmpty()
```

<a id="sym-1459434"></a>

## FMassExecutionRequirements::AsCompositionDescriptor

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 188 · function

```
FMassArchetypeCompositionDescriptor FMassExecutionRequirements::AsCompositionDescriptor() const
```

Возвращает результат FMassArchetypeCompositionDescriptor с аргументами Fragments.Read + Fragments.Write + IndirectFragments.Read + IndirectFragments.Write , RequiredAllTags + RequiredAnyTags , ChunkFragments.Read + ChunkFragments.Write , SharedFragments.Read + SharedFragments.Write , ConstSharedFragments.Read. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–195

```
190 Возвращает FMassArchetypeCompositionDescriptor(Fragments.Read + Fragments.Write + IndirectFragments.Read + IndirectFragments.Write , RequiredAllTags + RequiredAnyTags , ChunkFragments.Read + ChunkFragments.Write , SharedFragments.Read + SharedFragments.Write , ConstSharedFragments.Read)
```

<a id="sym-1459435"></a>

## FMassProcessorDependencySolver::FResourceUsage::FResourceUsage

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 200 · function

```
FMassProcessorDependencySolver::FResourceUsage::FResourceUsage(const TArray<FNode> & InAllNodes)
```

Границы Ctags · строки 200–212

```
203 Цикл — for (int i = 0; i < EMassAccessOperation::MAX; ++i)
205   Вызывает FragmentsAccess[i].Access.AddZeroed(FMassFragmentBitSet::GetMaxNum())
206   Вызывает IndirectFragmentsAccess[i].Access.AddZeroed(FMassFragmentBitSet::GetMaxNum())
207   Вызывает ChunkFragmentsAccess[i].Access.AddZeroed(FMassChunkFragmentBitSet::GetMaxNum())
208   Вызывает SharedFragmentsAccess[i].Access.AddZeroed(FMassSharedFragmentBitSet::GetMaxNum())
209   Вызывает RequiredSubsystemsAccess[i].Access.AddZeroed(FMassExternalSubsystemBitSet::GetMaxNum())
210   Вызывает SparseElementsAccess[i].Access.AddZeroed(FMassElementBitSet::GetMaxNum())
```

<a id="sym-1459436"></a>

## FMassProcessorDependencySolver::FResourceUsage::HandleElementType

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 215 · function

```
void FMassProcessorDependencySolver::FResourceUsage::HandleElementType(TMassExecutionAccess<FResourceAccess> & ElementAccess,const TMassExecutionAccess<TBitSet> & TestedRequirements,FMassProcessorDependencySolver::FNode & InOutNode,const int32 NodeIndex,bool bSkipArchetypeOverlapTest)
```

Границы Ctags · строки 215–291

```
218 Объявляет — using UE::Mass::Private::DoArchetypeContainersOverlap;
222 Объявляет — constexpr bool bSubsystems = std::is_same_v<TBitSet, FMassExternalSubsystemBitSet>;
223 Записывает в bSkipArchetypeOverlapTest значение bSkipArchetypeOverlapTest || bSubsystems
245 Цикл — for (auto It = TestedRequirements.Read.GetIndexIterator(); It; ++It)
247   Перебор — for (int32 UserIndex : ElementAccess.Write.Access[*It].Users)
249     Если (UserIndex != NodeIndex && (bSkipArchetypeOverlapTest || DoArchetypeContainersOverlap(AllNodesView[UserIndex].ValidArchetypes, InOutNode.ValidArchetypes)))
251       Вызывает InOutNode.OriginalDependencies.Add(UserIndex)
257 Цикл — for (auto It = TestedRequirements.Write.GetIndexIterator(); It; ++It)
259   Цикл — for (int32 i = ElementAccess.Read.Access[*It].Users.Num() - 1; i >= 0; --i)
261     Объявляет — const int32 UserIndex = ElementAccess.Read.Access[*It].Users[i];
262     Если (UserIndex != NodeIndex && (bSkipArchetypeOverlapTest || DoArchetypeContainersOverlap(AllNodesView[UserIndex].ValidArchetypes, InOutNode.ValidArchetypes)))
264       Вызывает InOutNode.OriginalDependencies.Add(UserIndex)
265       Вызывает ElementAccess.Read.Access[*It].Users.RemoveAtSwap(i)
269   Цикл — for (int32 i = ElementAccess.Write.Access[*It].Users.Num() - 1; i >= 0; --i)
271     Объявляет — const int32 UserIndex = ElementAccess.Write.Access[*It].Users[i];
272     Если (UserIndex != NodeIndex && (bSkipArchetypeOverlapTest || DoArchetypeContainersOverlap(AllNodesView[UserIndex].ValidArchetypes, InOutNode.ValidArchetypes)))
274       Вызывает InOutNode.OriginalDependencies.Add(UserIndex)
275       Вызывает ElementAccess.Write.Access[*It].Users.RemoveAtSwap(i)
281 Цикл — for (auto It = TestedRequirements.Read.GetIndexIterator(); It; ++It)
284   Вызывает ElementAccess.Read.Access[*It].Users.Add(NodeIndex)
286 Цикл — for (auto It = TestedRequirements.Write.GetIndexIterator(); It; ++It)
289   Вызывает ElementAccess.Write.Access[*It].Users.Add(NodeIndex)
```

<a id="sym-1459437"></a>

## FMassProcessorDependencySolver::FResourceUsage::CanAccess

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 294 · function

```
bool FMassProcessorDependencySolver::FResourceUsage::CanAccess(const TMassExecutionAccess<TBitSet> & StoredElements,const TMassExecutionAccess<TBitSet> & TestedElements)
```

Границы Ctags · строки 294–307

```
299 Возвращает !( // if someone's already writing to what I want to write
		TestedElements.Write.HasAny(StoredElements.Write)
		// or if someone's already reading what I want to write || TestedElements.Write.HasAny(StoredElements.Read) // or if someone's already writing what I want to read || TestedElements.Read.HasAny(StoredElements.Write) )
```

<a id="sym-1459438"></a>

## FMassProcessorDependencySolver::FResourceUsage::HasArchetypeConflict

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 309 · function

```
bool FMassProcessorDependencySolver::FResourceUsage::HasArchetypeConflict(TMassExecutionAccess<FResourceAccess> ElementAccess,const TArray<FMassArchetypeHandle> & InArchetypes) const
```

Границы Ctags · строки 309–334

```
311 Объявляет — using UE::Mass::Private::DoArchetypeContainersOverlap;
320 Цикл — for (int i = 0; i < EMassAccessOperation::MAX; ++i)
322   Перебор — for (const FResourceUsers& Resource : ElementAccess[i].Access)
324     Перебор — for (const int32 UserIndex : Resource.Users)
326       Если (DoArchetypeContainersOverlap(AllNodesView[UserIndex].ValidArchetypes, InArchetypes))
328         Возвращает true
333 Возвращает false
```

<a id="sym-1459439"></a>

## FMassProcessorDependencySolver::FResourceUsage::CanAccessRequirements

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 336 · function

```
bool FMassProcessorDependencySolver::FResourceUsage::CanAccessRequirements(const FMassExecutionRequirements & Tested,const TArray<FMassArchetypeHandle> & InArchetypes) const
```

Границы Ctags · строки 336–375

```
340 Объявляет — const bool bDirectOK = (CanAccess<FMassFragmentBitSet>(Requirements.Fragments, Tested.Fragments) || !HasArchetypeConflict(FragmentsAccess, InArchetypes));
345 Объявляет — const bool bIndirectOK = CanAccess<FMassFragmentBitSet>(Requirements.IndirectFragments, Tested.IndirectFragments);
349 Объявляет — const bool bIndirectVsDirectOK = !(Tested.IndirectFragments.Write.HasAny(Requirements.Fragments.Write) || Tested.IndirectFragments.Write.HasAny(Requirements.Fragments.Read) || Tested.IndirectFragments.Read.HasAny(Requirements.Fragments.Write));
354 Объявляет — const bool bDirectVsIndirectOK = !(Tested.Fragments.Write.HasAny(Requirements.IndirectFragments.Write) || Tested.Fragments.Write.HasAny(Requirements.IndirectFragments.Read) || Tested.Fragments.Read.HasAny(Requirements.IndirectFragments.Write));
359 Объявляет — const bool bChunkOK = (CanAccess<FMassChunkFragmentBitSet>(Requirements.ChunkFragments, Tested.ChunkFragments) || !HasArchetypeConflict(ChunkFragmentsAccess, InArchetypes));
363 Объявляет — const bool bSharedOK = (CanAccess<FMassSharedFragmentBitSet>(Requirements.SharedFragments, Tested.SharedFragments) || !HasArchetypeConflict(SharedFragmentsAccess, InArchetypes));
367 Объявляет — const bool bSubsystemsOK = CanAccess<FMassExternalSubsystemBitSet>(Requirements.RequiredSubsystems, Tested.RequiredSubsystems);
370 Объявляет — const bool bSparseElementsOK = CanAccess<FMassElementBitSet>(Requirements.SparseElements, Tested.SparseElements);
373 Возвращает bDirectOK && bIndirectOK && bIndirectVsDirectOK && bDirectVsIndirectOK && bChunkOK && bSharedOK && bSubsystemsOK && bSparseElementsOK
```

<a id="sym-1459440"></a>

## FMassProcessorDependencySolver::FResourceUsage::SubmitNode

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 378 · function

```
void FMassProcessorDependencySolver::FResourceUsage::SubmitNode(const int32 NodeIndex,FNode & InOutNode)
```

Границы Ctags · строки 378–402

```
382 Вызывает HandleElementType<FMassFragmentBitSet>(FragmentsAccess, InOutNode.Requirements.Fragments, InOutNode, NodeIndex)
384 Вызывает HandleElementType<FMassFragmentBitSet>(IndirectFragmentsAccess, InOutNode.Requirements.IndirectFragments, InOutNode, NodeIndex, /*bSkipArchetypeOverlapTest*/ true)
386 Вызывает HandleElementType<FMassFragmentBitSet>(IndirectFragmentsAccess, InOutNode.Requirements.Fragments, InOutNode, NodeIndex, /*bSkipArchetypeOverlapTest*/ true)
388 Вызывает HandleElementType<FMassFragmentBitSet>(FragmentsAccess, InOutNode.Requirements.IndirectFragments, InOutNode, NodeIndex, /*bSkipArchetypeOverlapTest*/ true)
390 Вызывает HandleElementType<FMassChunkFragmentBitSet>(ChunkFragmentsAccess, InOutNode.Requirements.ChunkFragments, InOutNode, NodeIndex)
392 Вызывает HandleElementType<FMassSharedFragmentBitSet>(SharedFragmentsAccess, InOutNode.Requirements.SharedFragments, InOutNode, NodeIndex)
394 Вызывает HandleElementType<FMassExternalSubsystemBitSet>(RequiredSubsystemsAccess, InOutNode.Requirements.RequiredSubsystems, InOutNode, NodeIndex)
396 Вызывает HandleElementType<FMassElementBitSet>(SparseElementsAccess, InOutNode.Requirements.SparseElements, InOutNode, NodeIndex, /*bSkipArchetypeOverlapTest*/ true)
401 Вызывает Requirements.Append(InOutNode.Requirements)
```

<a id="sym-1459441"></a>

## FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCount

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 407 · function

```
bool FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCount(TArrayView<FMassProcessorDependencySolver::FNode> InAllNodes,const int32 IterationsLimit,TArray<int32> & OutCycleIndices)
```

Границы Ctags · строки 407–430

```
411 Если (IterationsLimit < 0)
413   Вызывает OutCycleIndices.Add(NodeIndex)
414   Возвращает false
417 Операция — ++TotalWaitingNodes
419 Перебор — for (const int32 DependencyIndex : OriginalDependencies)
421   Вызывает check(&InAllNodes[DependencyIndex] != this)
422   Если (InAllNodes[DependencyIndex].IncreaseWaitingNodesCount(InAllNodes, IterationsLimit - 1, OutCycleIndices) == false)
424     Вызывает OutCycleIndices.Add(NodeIndex)
425     Возвращает false
429 Возвращает true
```

<a id="sym-1459442"></a>

## FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCountAndPriority

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 432 · function

```
bool FMassProcessorDependencySolver::FNode::IncreaseWaitingNodesCountAndPriority(TArrayView<FNode> InAllNodes,const int32 IterationsLimit,TArray<int32> & OutCycleIndices,const int32 InChildPriority)
```

Границы Ctags · строки 432–456

```
436 Если (IterationsLimit < 0)
438   Вызывает OutCycleIndices.Add(NodeIndex)
439   Возвращает false
442 Операция — ++TotalWaitingNodes
443 Вызывает UpdateExecutionPriority(InChildPriority)
445 Перебор — for (const int32 DependencyIndex : OriginalDependencies)
447   Вызывает check(&InAllNodes[DependencyIndex] != this)
448   Если (InAllNodes[DependencyIndex].IncreaseWaitingNodesCountAndPriority(InAllNodes, IterationsLimit - 1, OutCycleIndices, MaxExecutionPriority) == false)
450     Вызывает OutCycleIndices.Add(NodeIndex)
451     Возвращает false
455 Возвращает true
```

<a id="sym-1459443"></a>

## FMassProcessorDependencySolver::FMassProcessorDependencySolver

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 461 · function

```
FMassProcessorDependencySolver::FMassProcessorDependencySolver(TArrayView<UMassProcessor * const> InProcessors,const bool bIsGameRuntime)
```

AST · строки 461–464

```
462 Инициализирует — : Processors(InProcessors) , bGameRuntime(bIsGameRuntime)
464 Пустое тело функции.
```

<a id="sym-1459444"></a>

## FMassProcessorDependencySolver::PerformSolverStep

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 466 · function

```
bool FMassProcessorDependencySolver::PerformSolverStep(FResourceUsage & ResourceUsage,TArray<int32> & InOutIndicesRemaining,TArray<int32> & OutNodeIndices)
```

AST с фрагментами · строки 466–533

```
468 Объявляет — int32 AcceptedNodeIndex = INDEX_NONE;
469 Объявляет — int32 FallbackAcceptedNodeIndex = INDEX_NONE;
471 Объявляет — const int32 HighestPriority = AllNodes[InOutIndicesRemaining[0]].MaxExecutionPriority;
472 Цикл — for (int32 i = 0; i < InOutIndicesRemaining.Num(); ++i)
474   Объявляет — const int32 NodeIndex = InOutIndicesRemaining[i];
475   Если (AllNodes[NodeIndex].TransientDependencies.Num() == 0)
478     Если (bSingleThreadTarget || ResourceUsage.CanAccessRequirements(AllNodes[NodeIndex].Requirements, AllNodes[NodeIndex].ValidArchetypes))
480       Записывает в AcceptedNodeIndex значение NodeIndex
481       Выходит из ближайшего цикла или switch — break;
483     Иначе
483       Если (FallbackAcceptedNodeIndex == INDEX_NONE)
487         Записывает в FallbackAcceptedNodeIndex значение NodeIndex
489       Иначе
489         Если (UE::Mass::Private::bPickHigherPriorityNodesRegardlessOfRequirements && AllNodes[NodeIndex].MaxExecutionPriority < HighestPriority)
493           Вызывает check(FallbackAcceptedNodeIndex != INDEX_NONE)
494           Вызывает checkf(UE::Mass::Private::bProcessorExecutionPriorityEnabled == true , TEXT("We never expect to hit this case when execution priorities are disabled - all nodes should have the same priority."))
501 Если (AcceptedNodeIndex != INDEX_NONE || FallbackAcceptedNodeIndex != INDEX_NONE)
503   Объявляет — const int32 NodeIndex = AcceptedNodeIndex != INDEX_NONE ? AcceptedNodeIndex : FallbackAcceptedNodeIndex;
505   Объявляет — FNode& Node = AllNodes[NodeIndex];
512   Вызывает UE_CLOGF(AcceptedNodeIndex == INDEX_NONE, LogMassDependencies, Verbose, "No dependency-free node can be picked, due to resource requirements. Picking %ls as the next node." , *Node.Name.ToString())
515   Вызывает ResourceUsage.SubmitNode(NodeIndex, Node)
516   Вызывает InOutIndicesRemaining.RemoveSingle(NodeIndex)
517   Вызывает OutNodeIndices.Add(NodeIndex)
518   Перебор — for (const int32 DependencyIndex : Node.OriginalDependencies)
520     Записывает в Node.SequencePositionIndex значение FMath::Max(Node.SequencePositionIndex, AllNodes[DependencyIndex].SequencePositionIndex)
522   Операция — ++Node.SequencePositionIndex
524   Перебор — for (const int32 RemainingNodeIndex : InOutIndicesRemaining)
526     Вызывает AllNodes[RemainingNodeIndex].TransientDependencies.RemoveSingleSwap(NodeIndex, EAllowShrinking::No)
529   Возвращает true
532 Возвращает false
```

<a id="sym-1459445"></a>

## FMassProcessorDependencySolver::CreateSubGroupNames

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 535 · function

```
void FMassProcessorDependencySolver::CreateSubGroupNames(FName InGroupName,TArray<FString> & SubGroupNames)
```

AST · строки 535–554

```
540 Вызывает SubGroupNames.Reset()
541 Объявляет — FString GroupNameAsString = InGroupName.ToString();
542 Объявляет — FString TopGroupName;
544 Цикл с условием — while (GroupNameAsString.Split(TEXT("."), &TopGroupName, &GroupNameAsString))
546   Вызывает SubGroupNames.Add(TopGroupName)
548 Вызывает SubGroupNames.Add(GroupNameAsString)
550 Цикл — for (int i = 1; i < SubGroupNames.Num(); ++i)
552   Записывает в SubGroupNames[i] значение FString::Printf(TEXT("%s.%s"), *SubGroupNames[i - 1], *SubGroupNames[i])
```

<a id="sym-1459446"></a>

## FMassProcessorDependencySolver::CreateNodes

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 556 · function

```
int32 FMassProcessorDependencySolver::CreateNodes(UMassProcessor & Processor)
```

AST · строки 556–641

```
558 Вызывает check(Processor.GetClass())
561 Объявляет — const FName ProcName = Processor.ShouldAllowMultipleInstances() ? Processor.GetFName() : Processor.GetClass()->GetFName();
565 Если (const int32* NodeIndexPtr = NodeIndexMap.Find(ProcName))
567   Если (Processor.ShouldAllowMultipleInstances())
569     Вызывает UE_LOGF(LogMassDependencies, Warning, "%s Processor %ls, name %ls, already registered. This processor class does suport duplicates, but individual instances need to have a unique name." , __FUNCTION__, *Processor.GetFullName(), *ProcName.ToString())
572   Иначе
574     Вызывает UE_LOGF(LogMassDependencies, Warning, "%s Processor %ls already registered. Duplicates are not supported by this processor class." , __FUNCTION__, *ProcName.ToString())
577   Возвращает *NodeIndexPtr
580 Объявляет — const FMassProcessorExecutionOrder& ExecutionOrder = Processor.GetExecutionOrder();
584 Объявляет — int32 ParentGroupNodeIndex = INDEX_NONE;
585 Если (ExecutionOrder.ExecuteInGroup.IsNone() == false)
587   Объявляет — TArray<FString> AllGroupNames;
588   Вызывает CreateSubGroupNames(ExecutionOrder.ExecuteInGroup, AllGroupNames)
590   Вызывает check(AllGroupNames.Num() > 0)
592   Перебор — for (const FString& GroupName : AllGroupNames)
594     Объявляет — const FName GroupFName(GroupName);
595     Объявляет — int32* LocalGroupIndex = NodeIndexMap.Find(GroupFName);
597     Если (LocalGroupIndex == nullptr)
599       Объявляет — int32 NewGroupNodeIndex = AllNodes.Num();
600       Вызывает NodeIndexMap.Add(GroupFName, NewGroupNodeIndex)
601       Объявляет — FNode& GroupNode = AllNodes.Add_GetRef({ GroupFName, nullptr, NewGroupNodeIndex });
603       Если (ParentGroupNodeIndex != INDEX_NONE)
605         Вызывает GroupNode.OriginalDependencies.Add(ParentGroupNodeIndex)
606         Вызывает AllNodes[ParentGroupNodeIndex].SubNodeIndices.Add(NewGroupNodeIndex)
609       Записывает в ParentGroupNodeIndex значение NewGroupNodeIndex
611     Иначе
613       Записывает в ParentGroupNodeIndex значение *LocalGroupIndex
619 Объявляет — const int32 NodeIndex = AllNodes.Num();
620 Вызывает NodeIndexMap.Add(ProcName, NodeIndex)
621 Объявляет — FNode& ProcessorNode = AllNodes.Add_GetRef({ ProcName, &Processor, NodeIndex });
623 Вызывает ProcessorNode.ExecuteAfter.Append(ExecutionOrder.ExecuteAfter)
624 Вызывает ProcessorNode.ExecuteBefore.Append(ExecutionOrder.ExecuteBefore)
625 Вызывает Processor.ExportRequirements(ProcessorNode.Requirements)
628 Обновляет ProcessorNode.Requirements.RequiredSubsystems.Write операцией -= с MultiThreadedSystemsBitSet
629 Обновляет ProcessorNode.Requirements.RequiredSubsystems.Read операцией -= с MultiThreadedSystemsBitSet
630 Вызывает ProcessorNode.Requirements.CountResourcesUsed()
631 Записывает в ProcessorNode.MaxExecutionPriority значение UE::Mass::Private::bProcessorExecutionPriorityEnabled ? Processor.GetExecutionPriority() : 0
635 Если (ParentGroupNodeIndex > 0)
637   Вызывает AllNodes[ParentGroupNodeIndex].SubNodeIndices.Add(NodeIndex)
640 Возвращает NodeIndex
```

<a id="sym-1459447"></a>

## FMassProcessorDependencySolver::BuildDependencies

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 643 · function

```
void FMassProcessorDependencySolver::BuildDependencies()
```

AST · строки 643–755

```
647 Цикл — for (int32 NodeIndex = 0; NodeIndex < AllNodes.Num(); ++NodeIndex)
649   Цикл — for (int i = 0; i < AllNodes[NodeIndex].ExecuteBefore.Num(); ++i)
651     Объявляет — const FName BeforeDependencyName = AllNodes[NodeIndex].ExecuteBefore[i];
652     Объявляет — int32 DependentNodeIndex = INDEX_NONE;
653     Объявляет — int32* DependentNodeIndexPtr = NodeIndexMap.Find(BeforeDependencyName);
654     Если (DependentNodeIndexPtr == nullptr)
660       Записывает в DependentNodeIndex значение AllNodes.Num()
661       Вызывает NodeIndexMap.Add(BeforeDependencyName, DependentNodeIndex)
662       Вызывает AllNodes.Add({ BeforeDependencyName, nullptr, DependentNodeIndex })
664       Вызывает UE_LOGF(LogMassDependencies, Log, "Unable to find dependency \"%ls\" declared by %ls. Creating a dummy dependency node." , *BeforeDependencyName.ToString(), *AllNodes[NodeIndex].Name.ToString())
667     Иначе
669       Записывает в DependentNodeIndex значение *DependentNodeIndexPtr
672     Вызывает check(AllNodes.IsValidIndex(DependentNodeIndex))
673     Вызывает AllNodes[DependentNodeIndex].ExecuteAfter.Add(AllNodes[NodeIndex].Name)
675   Вызывает AllNodes[NodeIndex].ExecuteBefore.Reset()
687 Цикл — for (int32 NodeIndex = 0; NodeIndex < AllNodes.Num(); ++NodeIndex)
689   Цикл — for (int i = 0; i < AllNodes[NodeIndex].ExecuteAfter.Num(); ++i)
691     Объявляет — const FName AfterDependencyName = AllNodes[NodeIndex].ExecuteAfter[i];
692     Объявляет — int32* PrerequisiteNodeIndexPtr = NodeIndexMap.Find(AfterDependencyName);
693     Объявляет — int32 PrerequisiteNodeIndex = INDEX_NONE;
695     Если (PrerequisiteNodeIndexPtr == nullptr)
701       Записывает в PrerequisiteNodeIndex значение AllNodes.Num()
702       Вызывает NodeIndexMap.Add(AfterDependencyName, PrerequisiteNodeIndex)
703       Вызывает AllNodes.Add({ AfterDependencyName, nullptr, PrerequisiteNodeIndex })
705       Вызывает UE_LOGF(LogMassDependencies, Log, "Unable to find dependency \"%ls\" declared by %ls. Creating a dummy dependency node." , *AfterDependencyName.ToString(), *AllNodes[NodeIndex].Name.ToString())
708     Иначе
710       Записывает в PrerequisiteNodeIndex значение *PrerequisiteNodeIndexPtr
713     Объявляет — const FNode& PrerequisiteNode = AllNodes[PrerequisiteNodeIndex];
715     Если (PrerequisiteNode.IsGroup())
717       Перебор — for (int32 SubNodeIndex : PrerequisiteNode.SubNodeIndices)
719         Вызывает AllNodes[NodeIndex].ExecuteAfter.AddUnique(AllNodes[SubNodeIndex].Name)
722     Иначе
724       Вызывает AllNodes[NodeIndex].OriginalDependencies.AddUnique(PrerequisiteNodeIndex)
730   Если (AllNodes[NodeIndex].IsGroup() && AllNodes[NodeIndex].SubNodeIndices.Num())
732     Перебор — for (int32 PrerequisiteNodeIndex : AllNodes[NodeIndex].OriginalDependencies)
734       Вызывает checkSlow(PrerequisiteNodeIndex != NodeIndex)
736       Если (AllNodes[PrerequisiteNodeIndex].IsGroup() == false)
738         Перебор — for (int32 ChildNodeIndex : AllNodes[NodeIndex].SubNodeIndices)
740           Вызывает AllNodes[ChildNodeIndex].OriginalDependencies.AddUnique(PrerequisiteNodeIndex)
744       Иначе
744         Если (PrerequisiteNodeIndex > NodeIndex)
746           Объявляет — const FName& PrerequisiteName = AllNodes[PrerequisiteNodeIndex].Name;
747           Перебор — for (int32 ChildNodeIndex : AllNodes[NodeIndex].SubNodeIndices)
749             Вызывает AllNodes[ChildNodeIndex].ExecuteAfter.AddUnique(PrerequisiteName)
```

<a id="sym-1459448"></a>

## FMassProcessorDependencySolver::LogNode

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 757 · function

```
void FMassProcessorDependencySolver::LogNode(const FNode & Node,int Indent)
```

AST · строки 757–779

```
759 Объявляет — using UE::Mass::Private::NameViewToString;
761 Если (Node.IsGroup())
763   Вызывает UE_LOGF(LogMassDependencies, Log, "%*ls%ls before:%ls after:%ls", Indent, TEXT(""), *Node.Name.ToString() , *NameViewToString(Node.ExecuteBefore) , *NameViewToString(Node.ExecuteAfter))
767   Перебор — for (const int32 NodeIndex : Node.SubNodeIndices)
769     Вызывает LogNode(AllNodes[NodeIndex], Indent + 4)
772 Иначе
774   Вызывает CA_ASSUME(Node.Processor)
775   Вызывает UE_LOGF(LogMassDependencies, Log, "%*ls%ls before:%ls after:%ls", Indent, TEXT(""), *Node.Name.ToString() , *NameViewToString(Node.Processor->GetExecutionOrder().ExecuteBefore) , *NameViewToString(Node.Processor->GetExecutionOrder().ExecuteAfter))
```

<a id="sym-1459449"></a>

## FMassProcessorDependencySolver::Solve

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 781 · function

```
void FMassProcessorDependencySolver::Solve(TArray<FMassProcessorOrderInfo> & OutResult)
```

AST · строки 781–900

```
783 Объявляет — using UE::Mass::Private::NameViewToString;
785 Если (AllNodes.Num() == 0)
787   Завершает вызов без значения
792 Объявляет — int32 TotalDependingNodes = 0;
794 Перебор — for (FNode& Node : AllNodes)
796   Записывает в Node.TransientDependencies значение Node.OriginalDependencies
797   Записывает в Node.TotalWaitingNodes значение 0
798   Обновляет TotalDependingNodes операцией += с (Node.OriginalDependencies.Num() > 0) ? 1 : 0
801 Объявляет — TArray<int32> CycleIndices;
802 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
803   Объявляет — TArray<uint32> ReportedCycleHashes;
806 Объявляет — TArray<int32> IndicesRemaining;
809 Если (UE::Mass::Private::bProcessorExecutionPriorityEnabled)
811   Вызывает IndicesRemaining.Reserve(AllNodes.Num())
812   Цикл — for (int32 NodeIndex = 0; NodeIndex < AllNodes.Num(); ++NodeIndex)
815     Если (AllNodes[NodeIndex].IsGroup() == false)
817       Вызывает IndicesRemaining.Add(NodeIndex)
818       Если (AllNodes[NodeIndex].IncreaseWaitingNodesCountAndPriority(AllNodes, TotalDependingNodes, CycleIndices) == false)
820         Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
822           Вызывает UE::Mass::Private::LogCycle(AllNodes, CycleIndices, ReportedCycleHashes)
824         Вызывает CycleIndices.Reset()
829   Вызывает IndicesRemaining.Sort([this](const int32 IndexA, const int32 IndexB){ return AllNodes[IndexA].MaxExecutionPriority > AllNodes[IndexB].MaxExecutionPriority || (AllNodes[IndexA].MaxExecutionPriority == AllNodes[IndexB].MaxExecutionPriority && AllNodes[IndexA].TotalWaitingNodes > AllNodes[IndexB].TotalWaitingNodes); })
835 Иначе
837   Вызывает IndicesRemaining.Reserve(AllNodes.Num())
838   Цикл — for (int32 NodeIndex = 0; NodeIndex < AllNodes.Num(); ++NodeIndex)
841     Если (AllNodes[NodeIndex].IsGroup() == false)
843       Вызывает IndicesRemaining.Add(NodeIndex)
844       Если (AllNodes[NodeIndex].IncreaseWaitingNodesCount(AllNodes, TotalDependingNodes, CycleIndices) == false)
846         Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
848           Вызывает UE::Mass::Private::LogCycle(AllNodes, CycleIndices, ReportedCycleHashes)
850         Вызывает CycleIndices.Reset()
855   Вызывает IndicesRemaining.Sort([this](const int32 IndexA, const int32 IndexB){ return AllNodes[IndexA].TotalWaitingNodes > AllNodes[IndexB].TotalWaitingNodes; })
861 Объявляет — FResourceUsage ResourceUsage(AllNodes);
863 Объявляет — TArray<int32> SortedNodeIndices;
864 Вызывает SortedNodeIndices.Reserve(AllNodes.Num())
866 Цикл с условием — while (IndicesRemaining.Num())
868   Объявляет — const bool bStepSuccessful = PerformSolverStep(ResourceUsage, IndicesRemaining, SortedNodeIndices);
870   Если (bStepSuccessful == false)
872     Вызывает UE_LOGF(LogMassDependencies, Error, "Encountered processing dependency cycle - cutting the chain at an arbitrary location.")
876     Объявляет — const int32 DependencyNodeIndex = AllNodes[IndicesRemaining[0]].TransientDependencies.Pop(EAllowShrinking::No);
879     Вызывает AllNodes[IndicesRemaining[0]].OriginalDependencies.Remove(DependencyNodeIndex)
884 Цикл — for (int i = 0; i < SortedNodeIndices.Num(); ++i)
886   Объявляет — const int32 NodeIndex = SortedNodeIndices[i];
888   Объявляет — TArray<FName> DependencyNames;
889   Перебор — for (const int32 DependencyIndex : AllNodes[NodeIndex].OriginalDependencies)
891     Вызывает DependencyNames.AddUnique(AllNodes[DependencyIndex].Name)
895   Если (ensure(AllNodes[NodeIndex].Processor != nullptr))
897     Вызывает OutResult.Add({ AllNodes[NodeIndex].Name, AllNodes[NodeIndex].Processor, FMassProcessorOrderInfo::EDependencyNodeType::Processor, DependencyNames, AllNodes[NodeIndex].SequencePositionIndex })
```

<a id="sym-1459450"></a>

## FMassProcessorDependencySolver::Solve::__anon98f785e10202

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 829 · function

```
FMassProcessorDependencySolver::Solve::__anon98f785e10202(const int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 829–833

```
829 Захват лямбды — [this]
830 Возвращает AllNodes[IndexA].MaxExecutionPriority > AllNodes[IndexB].MaxExecutionPriority || (AllNodes[IndexA].MaxExecutionPriority == AllNodes[IndexB].MaxExecutionPriority && AllNodes[IndexA].TotalWaitingNodes > AllNodes[IndexB].TotalWaitingNodes)
```

<a id="sym-1459451"></a>

## FMassProcessorDependencySolver::Solve::__anon98f785e10302

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 855 · function

```
FMassProcessorDependencySolver::Solve::__anon98f785e10302(const int32 IndexA, const int32 IndexB)
```

Лямбда AST · строки 855–857

```
855 Захват лямбды — [this]
856 Возвращает AllNodes[IndexA].TotalWaitingNodes > AllNodes[IndexB].TotalWaitingNodes
```

<a id="sym-1459452"></a>

## FMassProcessorDependencySolver::ResolveDependencies

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 902 · function

```
void FMassProcessorDependencySolver::ResolveDependencies(TArray<FMassProcessorOrderInfo> & OutResult,TSharedPtr<FMassEntityManager> EntityManager,FMassProcessorDependencySolver::FResult * InOutOptionalResult)
```

AST · строки 902–1049

```
904 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mass ResolveDependencies")
906 Если (Processors.Num() == 0)
908   Завершает вызов без значения
911 Объявляет — FScopedCategoryAndVerbosityOverride LogOverride(TEXT("LogMass"), ELogVerbosity::Log);
913 Если (InOutOptionalResult)
915   Записывает в DependencyGraphFileName значение InOutOptionalResult->DependencyGraphFileName
918 Вызывает UE_LOGF(LogMassDependencies, Log, "Gathering dependencies data:")
920 Вызывает AllNodes.Reset()
921 Вызывает NodeIndexMap.Reset()
925 Вызывает AllNodes.Add(FNode(FName(), nullptr, 0))
926 Вызывает NodeIndexMap.Add(FName(), 0)
928 Объявляет — const bool bCreateVirtualArchetypes = (!EntityManager);
929 Если (bCreateVirtualArchetypes)
936   Записывает в EntityManager значение MakeShareable(new FMassEntityManager())
939 Вызывает GatherSubsystemInformation(EntityManager->GetTypeManager())
942 Перебор — for (UMassProcessor* Processor : Processors)
944   Если (Processor == nullptr)
946     Вызывает UE_LOGF(LogMassDependencies, Warning, "%ls nullptr found in Processors collection being processed", ANSI_TO_TCHAR(__FUNCTION__))
947     Переходит к следующей итерации — continue;
950   Объявляет — const int32 ProcessorNodeIndex = CreateNodes(*Processor);
952   Если (bCreateVirtualArchetypes)
956     Вызывает EntityManager->CreateArchetype(AllNodes[ProcessorNodeIndex].Requirements.AsCompositionDescriptor())
958     Если (AllNodes[ProcessorNodeIndex].Processor->HasEntityCreationRequirements())
960       Вызывает AllNodes[ProcessorNodeIndex].Processor->ClearArchetypesCreatedHandles()
963       Вызывает AllNodes[ProcessorNodeIndex].Processor->ResolveRequestedArchetypes(*EntityManager.Get())
968 Вызывает UE_LOGF(LogMassDependencies, Verbose, "Pruning processors...")
970 Объявляет — int32 PrunedProcessorsCount = 0;
971 Перебор — for (FNode& Node : AllNodes)
973   Если (Node.IsGroup() == false)
975     Вызывает CA_ASSUME(Node.Processor)
977     Объявляет — const bool bDoQueryBasedPruning = Node.Processor->ShouldAllowQueryBasedPruning(bGameRuntime);
985     Если (bDoQueryBasedPruning || Node.Processor->GetOwnedQueriesNum() || Node.Processor->HasEntityCreationRequirements())
989       Вызывает Node.Processor->GetArchetypesMatchingOwnedQueries(*EntityManager.Get(), Node.ValidArchetypes)
990       Вызывает Node.Processor->ExportArchetypesCreated(Node.ValidArchetypes)
993     Если (bCreateVirtualArchetypes)
996       Вызывает Node.Processor->ClearArchetypesCreatedHandles()
1000     Если (Node.ValidArchetypes.Num() == 0 && bDoQueryBasedPruning)
1002       Вызывает UE_LOGF(LogMassDependencies, Verbose, "\t%ls", *Node.Processor->GetName())
1004       Если (InOutOptionalResult)
1006         Вызывает InOutOptionalResult->PrunedProcessors.Add(Node.Processor)
1011       Записывает в Node.Processor значение nullptr
1012       Операция — ++PrunedProcessorsCount
1017 Вызывает UE_LOGF(LogMassDependencies, Verbose, "Number of processors pruned: %d", PrunedProcessorsCount)
1019 Вызывает check(AllNodes.Num())
1020 Вызывает LogNode(AllNodes[0])
1022 Вызывает BuildDependencies()
1028 Вызывает Solve(OutResult)
1030 Вызывает UE_LOGF(LogMassDependencies, Verbose, "Dependency order:")
1031 Перебор — for (const FMassProcessorOrderInfo& Info : OutResult)
1033   Вызывает UE_LOGF(LogMassDependencies, Verbose, "\t%ls", *Info.Name.ToString())
1036 Объявляет — int32 MaxSequenceLength = 0;
1037 Перебор — for (FNode& Node : AllNodes)
1039   Записывает в MaxSequenceLength значение FMath::Max(MaxSequenceLength, Node.SequencePositionIndex)
1042 Вызывает UE_LOGF(LogMassDependencies, Verbose, "Max sequence length: %d", MaxSequenceLength)
1044 Если (InOutOptionalResult)
1046   Записывает в InOutOptionalResult->MaxSequenceLength значение MaxSequenceLength
1047   Записывает в InOutOptionalResult->ArchetypeDataVersion значение EntityManager->GetArchetypeDataVersion()
```

<a id="sym-1459453"></a>

## FMassProcessorDependencySolver::IsResultUpToDate

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 1051 · function

```
bool FMassProcessorDependencySolver::IsResultUpToDate(const FMassProcessorDependencySolver::FResult & InResult,TSharedPtr<FMassEntityManager> EntityManager)
```

AST · строки 1051–1061

```
1060 Возвращает EntityManager && (InResult.ArchetypeDataVersion == EntityManager->GetArchetypeDataVersion())
```

<a id="sym-1459454"></a>

## FMassProcessorDependencySolver::GatherSubsystemInformation

Source/Runtime/MassEntity/Private/MassProcessorDependencySolver.cpp, строка 1063 · function

```
void FMassProcessorDependencySolver::GatherSubsystemInformation(const UE::Mass::FTypeManager & TypeManager)
```

AST · строки 1063–1086

```
1065 Объявляет — using namespace UE::Mass;
1067 Если (TypeManager.IsEmpty())
1069   Завершает вызов без значения
1072 Цикл — for (FTypeManager::FSubsystemTypeConstIterator SubsystemTypeIterator = TypeManager.MakeSubsystemIterator(); SubsystemTypeIterator; ++SubsystemTypeIterator)
1074   Если (const FTypeInfo* TypeInfo = TypeManager.GetTypeInfo(*SubsystemTypeIterator))
1076     Объявляет — const FSubsystemTypeTraits* SubsystemTraits = TypeInfo->GetAsSystemTraits();
1077     Вызывает check(SubsystemTraits)
1078     Если (SubsystemTraits->bThreadSafeWrite)
1080       Объявляет — const UClass* SubsystemClass = SubsystemTypeIterator->GetClass();
1081       Вызывает check(SubsystemClass)
1082       Вызывает MultiThreadedSystemsBitSet.Add(SubsystemClass)
```

<a id="sym-1459455"></a>

## UE::Mass::FQueryExecutor::FQueryExecutor

Source/Runtime/MassEntity/Private/MassQueryExecutor.cpp, строка 9 · function

```
UE::Mass::FQueryExecutor::FQueryExecutor(FMassEntityQuery & InQuery,UObject * InLogOwner)
```

AST · строки 9–13

```
10 Инициализирует — : BoundQuery(&InQuery) , LogOwner(InLogOwner)
12 Пустое тело функции.
```

<a id="sym-1459456"></a>

## UE::Mass::FQueryExecutor::FQueryExecutor

Source/Runtime/MassEntity/Private/MassQueryExecutor.cpp, строка 17 · function

```
UE::Mass::FQueryExecutor::FQueryExecutor()
```

AST · строки 17–20

```
18 Инициализирует — : BoundQuery(&DummyQuery)
19 Пустое тело функции.
```

<a id="sym-1459457"></a>

## UE::Mass::FQueryExecutor::CallExecute

Source/Runtime/MassEntity/Private/MassQueryExecutor.cpp, строка 22 · function

```
void UE::Mass::FQueryExecutor::CallExecute(FMassExecutionContext & Context)
```

AST · строки 22–31

```
24 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
25   Вызывает ValidateAccessors()
28 Вызывает AccessorsPtr->SetupForExecute(Context)
30 Вызывает Execute(Context)
```

<a id="sym-1459458"></a>

## UE::Mass::FQueryExecutor::ConfigureQuery

Source/Runtime/MassEntity/Private/MassQueryExecutor.cpp, строка 33 · function

```
void UE::Mass::FQueryExecutor::ConfigureQuery(FMassSubsystemRequirements & ProcessorRequirements)
```

Передаёт управление AccessorsPtr->ConfigureQuery с аргументами *BoundQuery, ProcessorRequirements. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает AccessorsPtr->ConfigureQuery(*BoundQuery, ProcessorRequirements)
```

<a id="sym-1459459"></a>

## UE::Mass::FQueryExecutor::ValidateAccessors

Source/Runtime/MassEntity/Private/MassQueryExecutor.cpp, строка 39 · function

```
void UE::Mass::FQueryExecutor::ValidateAccessors()
```

AST · строки 39–49

```
41 Объявляет — const UPTRINT ExecutorStart = reinterpret_cast<UPTRINT>(this);
42 Объявляет — const UPTRINT ExecutorEnd = ExecutorStart + DebugSize;
44 Если (AccessorsPtr)
46   Объявляет — const UPTRINT AccessorsStart = reinterpret_cast<UPTRINT>(AccessorsPtr);
47   Вызывает checkf(ExecutorStart <= AccessorsStart && AccessorsStart <= ExecutorEnd, TEXT("Accessors assigned to a FQueryExecutor must be member variables of that struct."))
```

<a id="sym-1459460"></a>

## UE::Mass::Relations::Private::HandleRole

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 20 · function

```
void UE::Mass::Relations::Private::HandleRole(const FMassEntityManager & EntityManager,FRelationData & RelationData,const FMassEntityHandle & OperatorEntity,UE::Mass::ERelationRole Role,const FMassEntityHandle & RoleEntity,const FMassEntityHandle & RelationEntity,TArray<FMassEntityHandle> & InOutRelationEntitiesToDestroy)
```

AST · строки 20–48

```
24 Объявляет — const int32 RoleIndex = static_cast<int32>(Role);
25 Если (RelationData.Traits.RoleTraits[RoleIndex].RequiresExternalMapping == EExternalMappingRequired::Yes)
27   Объявляет — TArray<FMassRelationRoleInstanceHandle>& RoleData = RelationData.RoleMap.FindOrAdd(OperatorEntity)[RoleIndex];
29   Объявляет — const FMassRelationRoleInstanceHandle NewInstanceHandle = FMassRelationRoleInstanceHandle::Create(Role, RoleEntity, RelationEntity);
32   Если (RelationData.Traits.RoleTraits[RoleIndex].bExclusive && RoleData.Num() && RoleData[0] != NewInstanceHandle)
36     Объявляет — FMassRelationRoleInstanceHandle PreviousInstance = RoleData.Pop(EAllowShrinking::No);
37     Объявляет — const FMassEntityHandle PreviousRelationEntity = PreviousInstance.GetRelationEntityHandle(EntityManager);
38     Вызывает InOutRelationEntitiesToDestroy.Add(PreviousRelationEntity)
41   Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
42     Объявляет — const int32 ExistingIndex = RoleData.Find(NewInstanceHandle);
43     Вызывает ensureMsgf(ExistingIndex == INDEX_NONE, TEXT("Given relation instance handle is already present in role mapping"))
46   Вызывает RoleData.Add(NewInstanceHandle)
```

<a id="sym-1459461"></a>

## UE::Mass::Relations::Private::AddRoleInstance

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 50 · function

```
void UE::Mass::Relations::Private::AddRoleInstance(const FMassEntityManager & EntityManager,FRelationData & RelationData,const FMassEntityHandle Subject,const FMassEntityHandle Object,const FMassEntityHandle RelationEntityHandle,TArray<FMassEntityHandle> & InOutRelationEntitiesToDestroy)
```

AST · строки 50–55

```
53 Вызывает HandleRole(EntityManager, RelationData, Subject, ERelationRole::Object, Object, RelationEntityHandle, InOutRelationEntitiesToDestroy)
54 Вызывает HandleRole(EntityManager, RelationData, Object, ERelationRole::Subject, Subject, RelationEntityHandle, InOutRelationEntitiesToDestroy)
```

<a id="sym-1459462"></a>

## UE::Mass::FScopedRecursiveLimit::FScopedRecursiveLimit

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 60 · function

```
UE::Mass::FScopedRecursiveLimit::FScopedRecursiveLimit(int32 & Limit)
```

AST · строки 60–65

```
61 Инициализирует — : LimitRef(Limit)
63 Операция — ++LimitRef
64 Вызывает check(LimitRef < 10)
```

<a id="sym-1459463"></a>

## UE::Mass::FScopedRecursiveLimit::~FScopedRecursiveLimit

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 66 · function

```
UE::Mass::FScopedRecursiveLimit::~FScopedRecursiveLimit()
```

AST · строки 66–69

```
68 Операция — --LimitRef
```

<a id="sym-1459464"></a>

## UE::Mass::FRelationData::FRelationData

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 76 · function

```
UE::Mass::FRelationData::FRelationData(const FRelationTypeTraits & InTraits)
```

AST · строки 76–79

```
77 Инициализирует — : Traits(InTraits)
78 Пустое тело функции.
```

<a id="sym-1459465"></a>

## UE::Mass::FRelationData::GetParticipants

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 81 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationData::GetParticipants(const FMassEntityManager & EntityManager,const FMassEntityHandle RoleEntity,const ERelationRole QueriedRole) const
```

AST · строки 81–93

```
83 Объявляет — TArray<FMassEntityHandle> ReturnSubjects;
84 Если (const FRelationInstanceData* InstanceData = RoleMap.Find(RoleEntity))
86   Вызывает ReturnSubjects.Reserve((*InstanceData)[QueriedRole].Num())
88 Вызывает ForEachParticipant(EntityManager, RoleEntity, QueriedRole, [&ReturnSubjects](FMassEntityHandle Handle) { ReturnSubjects.Add(Handle); })
92 Возвращает ReturnSubjects
```

<a id="sym-1459466"></a>

## UE::Mass::FRelationData::GetParticipants::__anon03ded9000102

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 89 · function

```
UE::Mass::FRelationData::GetParticipants::__anon03ded9000102(FMassEntityHandle Handle)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&ReturnSubjects]
90 Вызывает ReturnSubjects.Add(Handle)
```

<a id="sym-1459467"></a>

## UE::Mass::FRelationData::ForEachParticipant

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 95 · function

```
void UE::Mass::FRelationData::ForEachParticipant(const FMassEntityManager & EntityManager,const FMassEntityHandle RoleEntity,const ERelationRole QueriedRole,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

AST · строки 95–115

```
98 Объявляет — const int32 QueriedRoleIndex = static_cast<int32>(QueriedRole);
100 Вызывает ensureMsgf(Traits.RoleTraits[QueriedRoleIndex].RequiresExternalMapping == EExternalMappingRequired::Yes, TEXT("Fetching relation participants for role %s, while role traits explicitly prevent generic mapping"), *LexToString(QueriedRole))
104 Если (const FRelationInstanceData* InstanceData = RoleMap.Find(RoleEntity))
106   Перебор — for (const FMassRelationRoleInstanceHandle RelationInstanceHandle : (*InstanceData)[QueriedRoleIndex])
108     Объявляет — const FMassEntityHandle RoleEntityHandle = RelationInstanceHandle.GetRoleEntityHandle(EntityManager);
109     Если (RoleEntityHandle.IsValid())
111       Вызывает Callback(RoleEntityHandle)
```

<a id="sym-1459468"></a>

## UE::Mass::FRelationData::HasParticipants

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 117 · function

```
bool UE::Mass::FRelationData::HasParticipants(const FMassEntityManager & EntityManager,const FMassEntityHandle RoleEntity,const ERelationRole QueriedRole) const
```

AST · строки 117–132

```
120 Объявляет — const int32 QueriedRoleIndex = static_cast<int32>(QueriedRole);
121 Если (const FRelationInstanceData* InstanceData = RoleMap.Find(RoleEntity))
123   Перебор — for (const FMassRelationRoleInstanceHandle RelationInstanceHandle : (*InstanceData)[QueriedRoleIndex])
125     Если (RelationInstanceHandle.GetRoleEntityHandle(EntityManager).IsValid())
127       Возвращает true
131 Возвращает false
```

<a id="sym-1459469"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 137 · function

```
void UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique(const uint32 Depth,TArray<FMassEntityHandle> & InOutArray)
```

Границы Ctags · строки 137–157

```
139 Цикл — for (int32 HandleIndex = InOutArray.Num() - 1; HandleIndex >= 0; --HandleIndex)
141   Объявляет — bool bIsAlreadyInSet = false;
142   Вызывает ExistingElements.FindOrAdd(InOutArray[HandleIndex], &bIsAlreadyInSet)
143   Если (bIsAlreadyInSet)
145     Вызывает InOutArray.RemoveAtSwap(HandleIndex)
149 Если (InOutArray.Num())
151   Если (static_cast<uint32>(ContainerPerLevel.Num()) <= Depth)
153     Вызывает ContainerPerLevel.AddDefaulted(Depth - ContainerPerLevel.Num() + 1)
155   Вызывает ContainerPerLevel[Depth].Append(InOutArray)
```

<a id="sym-1459470"></a>

## UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 159 · function

```
void UE::Mass::FRelationManager::FHierarchyEntitiesContainer::StoreUnique(const uint32 Depth,const FMassEntityHandle Handle)
```

Границы Ctags · строки 159–171

```
161 Объявляет — bool bIsAlreadyInSet = false;
162 Вызывает ExistingElements.FindOrAdd(Handle, &bIsAlreadyInSet)
163 Если (bIsAlreadyInSet == false)
165   Если (static_cast<uint32>(ContainerPerLevel.Num()) <= Depth)
167     Вызывает ContainerPerLevel.AddDefaulted(Depth - ContainerPerLevel.Num() + 1)
169   Вызывает ContainerPerLevel[Depth].Add(Handle)
```

<a id="sym-1459471"></a>

## UE::Mass::FRelationManager::FRelationManager

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 176 · function

```
UE::Mass::FRelationManager::FRelationManager(FMassEntityManager & InEntityManager)
```

AST · строки 176–180

```
177 Инициализирует — : EntityManager(InEntityManager) , TypeManager(InEntityManager.GetTypeManager())
179 Пустое тело функции.
```

<a id="sym-1459472"></a>

## UE::Mass::FRelationManager::CreateRelationInstances

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 182 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::CreateRelationInstances(const FTypeHandle RelationTypeHandle,TArrayView<FMassEntityHandle> Subjects,TArrayView<FMassEntityHandle> Objects)
```

AST · строки 182–357

```
184 Если (!ensureMsgf(RelationTypeHandle.IsValid(), TEXT("Invalid RelationTypeHandle passed to %hs"), __FUNCTION__))
186   Возвращает {}
188 Если (!ensureMsgf(Subjects.Num(), TEXT("Relation needs a valid Subjects entity")) || !ensureMsgf(Objects.Num(), TEXT("Relation needs a valid Objects entity")) // we allow number mismatch if there's a single object or subject, then we create 1-to-many relation || !testableEnsureMsgf(Objects.Num() == Subjects.Num(), TEXT("Relation Objects count need match Subjects")))
193   Возвращает {}
196 Объявляет — FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
198 Объявляет — int32 NumOfRelations = Subjects.Num();
199 Цикл — for (int32 PairIndex = 0; PairIndex < NumOfRelations; )
201   Объявляет — const FMassEntityHandle Object = Objects[PairIndex];
202   Объявляет — const FMassEntityHandle Subject = Subjects[PairIndex];
203   Объявляет — bool bPairValid = true;
205   Если (!testableEnsureMsgf(Subject.IsValid(), TEXT("Relation needs a valid Subject entity")) || !testableEnsureMsgf(Object.IsValid(), TEXT("Relation needs a valid Object entity")))
208     Записывает в bPairValid значение false
210   Если (!testableEnsureMsgf(RelationData.Traits.bHierarchical == false || Subject != Object , TEXT("Hierarchical relation requires the subject and object to be different")))
213     Записывает в bPairValid значение false
215   Если (!testableEnsureMsgf(IsSubjectOfRelation(RelationData, Subject, Object) == false , TEXT("Relation between the two entities already exists")))
218     Записывает в bPairValid значение false
221   Если (bPairValid)
223     Операция — ++PairIndex
225   Иначе
227     Если (PairIndex + 1 < NumOfRelations)
229       Вызывает Swap(Objects[PairIndex], Objects[NumOfRelations - 1])
230       Вызывает Swap(Subjects[PairIndex], Subjects[NumOfRelations - 1])
232     Операция — --NumOfRelations
236 Если (NumOfRelations == 0)
238   Возвращает {}
242 Если (NumOfRelations != Subjects.Num())
244   Записывает в Objects значение MakeArrayView(&Objects[0], NumOfRelations)
245   Записывает в Subjects значение MakeArrayView(&Subjects[0], NumOfRelations)
248 Объявляет — FEntityBuilder EntityBuilder(EntityManager);
249 Объявляет — FMassRelationFragment& RelationFragment = EntityBuilder.Add_GetRef<FMassRelationFragment>();
250 Объявляет — TNotNull<const UScriptStruct*> RelationTypeTag = RelationTypeHandle.GetScriptStruct();
251 Вызывает EntityBuilder.Add(RelationTypeTag)
253 Объявляет — TSharedRef<UE::Mass::ObserverManager::FObserverLock> ObserversLock = EntityManager.GetOrMakeObserversLock();
255 Объявляет — TArray<FMassEntityHandle> CreatedRelationEntities;
256 Объявляет — TArray<FMassEntityHandle> RelationEntitiesToDestroy;
258 Цикл — for (int32 PairIndex = 0; PairIndex < NumOfRelations; ++PairIndex)
260   Объявляет — const FMassEntityHandle Object = Objects[FMath::Min(Objects.Num() - 1, PairIndex)];
261   Объявляет — const FMassEntityHandle Subject = Subjects[FMath::Min(Subjects.Num() - 1, PairIndex)];
263   Записывает в RelationFragment.Subject значение Subject
264   Записывает в RelationFragment.Object значение Object
266   Вызывает CreatedRelationEntities.Add(EntityBuilder.CommitAndReprepare())
267   Объявляет — const FMassEntityHandle RelationEntityHandle = CreatedRelationEntities.Last();
269   Вызывает Relations::Private::AddRoleInstance(EntityManager, RelationData, Subject, Object, RelationEntityHandle, RelationEntitiesToDestroy)
272 Если (RelationEntitiesToDestroy.Num())
274   Вызывает EntityManager.Defer().DestroyEntities(MoveTemp(RelationEntitiesToDestroy))
277 Объявляет — TNotNull<const UScriptStruct*> SubjectElement = RelationData.Traits.RoleTraits[static_cast<int32>(ERelationRole::Subject)].Element ? TNotNull<const UScriptStruct*>(RelationData.Traits.RoleTraits[static_cast<int32>(ERelationRole::Subject)].Element) : RelationTypeTag;
280 Объявляет — TNotNull<const UScriptStruct*> ObjectElement = RelationData.Traits.RoleTraits[static_cast<int32>(ERelationRole::Object)].Element ? TNotNull<const UScriptStruct*>(RelationData.Traits.RoleTraits[static_cast<int32>(ERelationRole::Object)].Element) : RelationTypeTag;
284 Если (EntityManager.IsProcessing())
286   Объявляет — TUniquePtr<FMassCommandAddElement> ElementAddingCommand = MakeUnique<FMassCommandAddElement>(SubjectElement);
288   Вызывает ElementAddingCommand->Add(Subjects)
290   Если (ObjectElement != SubjectElement)
292     Вызывает EntityManager.Defer().PushUniqueCommand(MoveTemp(ElementAddingCommand))
293     Записывает в ElementAddingCommand значение MakeUnique<FMassCommandAddElement>(ObjectElement)
296   Вызывает ElementAddingCommand->Add(Objects)
298   Вызывает EntityManager.Defer().PushUniqueCommand(MoveTemp(ElementAddingCommand))
300 Иначе
302   Вызывает EntityManager.BatchAddElementToEntities(Objects, ObjectElement)
303   Вызывает EntityManager.BatchAddElementToEntities(Subjects, SubjectElement)
306 Если (RelationData.Traits.bHierarchical)
308   Объявляет — FHierarchyEntitiesContainer SubSubjects;
309   Объявляет — uint32 MinDepth = static_cast<uint32>(-1);
311   Цикл — for (int32 PairIndex = 0; PairIndex < Subjects.Num(); ++PairIndex)
313     Объявляет — const FMassEntityHandle Object = Objects[FMath::Min(Objects.Num() - 1, PairIndex)];
314     Объявляет — const FMassEntityHandle Subject = Subjects[FMath::Min(Subjects.Num() - 1, PairIndex)];
316     Объявляет — FArchetypeGroupHandle ObjectsGroup = EntityManager.GetGroupForEntity(Object, RelationData.Traits.RegisteredGroupType);
317     Если (ObjectsGroup.IsValid() == false)
319       Записывает в ObjectsGroup значение FArchetypeGroupHandle(RelationData.Traits.RegisteredGroupType, 0)
322     Объявляет — const uint32 StartingDepth = ObjectsGroup.GetGroupID();
323     Записывает в MinDepth значение FMath::Min(StartingDepth, MinDepth)
325     Вызывает SubSubjects.StoreUnique(StartingDepth, Object)
326     Вызывает SubSubjects.StoreUnique(StartingDepth + 1, Subject)
328     Вызывает GatherHierarchy(RelationData, Subject, SubSubjects, StartingDepth + 2)
331   Если (EntityManager.IsProcessing())
333     Цикл — for (uint32 Depth = MinDepth; Depth < SubSubjects.Num(); ++Depth)
335       Объявляет — FArchetypeGroupHandle GroupHandle(RelationData.Traits.RegisteredGroupType, Depth);
337       Вызывает EntityManager.Defer().PushCommand<UE::Mass::Command::FGroupEntities>(GroupHandle, MoveTemp(SubSubjects[Depth]))
340   Иначе
342     Цикл — for (uint32 Depth = MinDepth; Depth < SubSubjects.Num(); ++Depth)
344       Объявляет — FArchetypeGroupHandle GroupHandle(RelationData.Traits.RegisteredGroupType, Depth);
346       Объявляет — TArray<FMassArchetypeEntityCollection> CollectionsAtLevel;
347       Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, SubSubjects[Depth] , FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates , CollectionsAtLevel)
351       Вызывает EntityManager.BatchGroupEntities(GroupHandle, CollectionsAtLevel)
356 Возвращает CreatedRelationEntities
```

<a id="sym-1459473"></a>

## UE::Mass::FRelationManager::DestroyRelationInstance

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 359 · function

```
bool UE::Mass::FRelationManager::DestroyRelationInstance(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object)
```

AST · строки 359–381

```
361 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
362 Вызывает ensure(RelationData.Traits.RoleTraits[0].RequiresExternalMapping != EExternalMappingRequired::No || RelationData.Traits.RoleTraits[1].RequiresExternalMapping != EExternalMappingRequired::No)
365 Если (const FRelationData::FRelationInstanceData* InstanceData = RelationData.RoleMap.Find(Subject))
367   Перебор — for (const FMassRelationRoleInstanceHandle RelationInstanceHandle : (*InstanceData)[static_cast<uint32>(ERelationRole::Object)])
369     Если (RelationInstanceHandle.GetRoleEntityIndex() == Object.Index)
371       Объявляет — const FMassEntityHandle RelationEntityHandle = RelationInstanceHandle.GetRelationEntityHandle(EntityManager);
372       Если (RelationEntityHandle.IsValid())
374         Вызывает EntityManager.DestroyEntity(RelationEntityHandle)
375         Возвращает true
380 Возвращает false
```

<a id="sym-1459474"></a>

## UE::Mass::FRelationManager::DestroyRelationInstance

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 383 · function

```
bool UE::Mass::FRelationManager::DestroyRelationInstance(const FMassRelationRoleInstanceHandle RelationHandle) const
```

AST · строки 383–392

```
385 Объявляет — const FMassEntityHandle RelationEntityHandle = RelationHandle.GetRelationEntityHandle(EntityManager);
386 Если (RelationEntityHandle.IsValid())
388   Вызывает EntityManager.DestroyEntity(RelationEntityHandle)
389   Возвращает true
391 Возвращает false
```

<a id="sym-1459475"></a>

## UE::Mass::FRelationManager::GetRelationSubjects

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 394 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationSubjects(const FRelationData & RelationData,const FMassEntityHandle ObjectEntity) const
```

Возвращает результат RelationData.GetParticipants с аргументами EntityManager, ObjectEntity, ERelationRole::Subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает RelationData.GetParticipants(EntityManager, ObjectEntity, ERelationRole::Subject)
```

<a id="sym-1459476"></a>

## UE::Mass::FRelationManager::GetRelationObjects

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 399 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationObjects(const FRelationData & RelationData,const FMassEntityHandle SubjectEntity) const
```

Возвращает результат RelationData.GetParticipants с аргументами EntityManager, SubjectEntity, ERelationRole::Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает RelationData.GetParticipants(EntityManager, SubjectEntity, ERelationRole::Object)
```

<a id="sym-1459477"></a>

## UE::Mass::FRelationManager::ForEachRelationSubject

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 404 · function

```
void UE::Mass::FRelationManager::ForEachRelationSubject(const FTypeHandle RelationTypeHandle,const FMassEntityHandle ObjectEntity,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

AST · строки 404–409

```
407 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
408 Вызывает RelationData.ForEachParticipant(EntityManager, ObjectEntity, ERelationRole::Subject, Callback)
```

<a id="sym-1459478"></a>

## UE::Mass::FRelationManager::ForEachRelationObject

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 411 · function

```
void UE::Mass::FRelationManager::ForEachRelationObject(const FTypeHandle RelationTypeHandle,const FMassEntityHandle SubjectEntity,TFunctionRef<void (FMassEntityHandle)> Callback) const
```

AST · строки 411–416

```
414 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
415 Вызывает RelationData.ForEachParticipant(EntityManager, SubjectEntity, ERelationRole::Object, Callback)
```

<a id="sym-1459479"></a>

## UE::Mass::FRelationManager::HasRelationSubjects

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 418 · function

```
bool UE::Mass::FRelationManager::HasRelationSubjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle ObjectEntity) const
```

AST · строки 418–422

```
420 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
421 Возвращает RelationData.HasParticipants(EntityManager, ObjectEntity, ERelationRole::Subject)
```

<a id="sym-1459480"></a>

## UE::Mass::FRelationManager::HasRelationObjects

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 424 · function

```
bool UE::Mass::FRelationManager::HasRelationObjects(const FTypeHandle RelationTypeHandle,const FMassEntityHandle SubjectEntity) const
```

AST · строки 424–428

```
426 Объявляет — const FRelationData& RelationData = GetRelationDataChecked(RelationTypeHandle);
427 Возвращает RelationData.HasParticipants(EntityManager, SubjectEntity, ERelationRole::Object)
```

<a id="sym-1459481"></a>

## UE::Mass::FRelationManager::GatherHierarchy

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 430 · function

```
void UE::Mass::FRelationManager::GatherHierarchy(const FRelationData & RelationData,const FMassEntityHandle SubjectHandle,FHierarchyEntitiesContainer & SubSubjects,const uint32 Depth) const
```

AST · строки 430–445

```
433 Объявляет — TArray<FMassEntityHandle> LocalSubjects = GetRelationSubjects(RelationData, SubjectHandle);
435 Если (LocalSubjects.Num() > 0)
439   Вызывает SubSubjects.StoreUnique(Depth, LocalSubjects)
440   Перебор — for (const FMassEntityHandle& SubSubjectHandle : LocalSubjects)
442     Вызывает GatherHierarchy(RelationData, SubSubjectHandle, SubSubjects, Depth + 1)
```

<a id="sym-1459482"></a>

## UE::Mass::FRelationManager::GetRelationEntities

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 447 · function

```
void UE::Mass::FRelationManager::GetRelationEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer,TArray<FMassEntityHandle> & InOutEntityHandles) const
```

AST · строки 447–454

```
449 Вызывает InOutEntityHandles.Reserve(RelationEntitiesContainer.Num() + InOutEntityHandles.Num())
450 Перебор — for (const FMassRelationRoleInstanceHandle& Handle : RelationEntitiesContainer)
452   Вызывает InOutEntityHandles.Add(Handle.GetRelationEntityHandle(EntityManager))
```

<a id="sym-1459483"></a>

## UE::Mass::FRelationManager::GetRelationEntities

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 456 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRelationEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer) const
```

AST · строки 456–461

```
458 Объявляет — TArray<FMassEntityHandle> EntityHandles;
459 Вызывает GetRelationEntities(RelationEntitiesContainer, EntityHandles)
460 Возвращает EntityHandles
```

<a id="sym-1459484"></a>

## UE::Mass::FRelationManager::GetRoleEntities

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 463 · function

```
void UE::Mass::FRelationManager::GetRoleEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer,TArray<FMassEntityHandle> & InOutEntityHandles) const
```

AST · строки 463–470

```
465 Вызывает InOutEntityHandles.Reserve(RelationEntitiesContainer.Num() + InOutEntityHandles.Num())
466 Перебор — for (const FMassRelationRoleInstanceHandle& Handle : RelationEntitiesContainer)
468   Вызывает InOutEntityHandles.Add(Handle.GetRoleEntityHandle(EntityManager))
```

<a id="sym-1459485"></a>

## UE::Mass::FRelationManager::GetRoleEntities

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 472 · function

```
TArray<FMassEntityHandle> UE::Mass::FRelationManager::GetRoleEntities(TConstArrayView<FMassRelationRoleInstanceHandle> RelationEntitiesContainer) const
```

AST · строки 472–477

```
474 Объявляет — TArray<FMassEntityHandle> EntityHandles;
475 Вызывает GetRoleEntities(RelationEntitiesContainer, EntityHandles)
476 Возвращает EntityHandles
```

<a id="sym-1459486"></a>

## UE::Mass::FRelationManager::CreateRelationData

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 479 · function

```
FRelationData & UE::Mass::FRelationManager::CreateRelationData(const FTypeHandle RelationTypeHandle)
```

Границы Ctags · строки 479–494

```
481 Объявляет — FRelationData* RelationData = RelationsDataMap.Find(RelationTypeHandle);
482 Если (ensureMsgf(RelationData == nullptr , TEXT("%hs: relation of type %s already registered"), __FUNCTION__, *RelationTypeHandle.GetFName().ToString()))
485   Объявляет — FRelationTypeTraits Traits = TypeManager.GetRelationTypeChecked(RelationTypeHandle);
490   Записывает в RelationData значение &RelationsDataMap.Add(RelationTypeHandle, Traits)
493 Возвращает *RelationData
```

<a id="sym-1459487"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelation

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 496 · function

```
bool UE::Mass::FRelationManager::IsSubjectOfRelation(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

AST · строки 496–504

```
498 Вызывает check(RelationTypeHandle.IsValid())
499 Если (const FRelationData* RelationData = GetRelationData(RelationTypeHandle))
501   Возвращает IsSubjectOfRelation(*RelationData, Subject, Object)
503 Возвращает false
```

<a id="sym-1459488"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelation

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 506 · function

```
bool UE::Mass::FRelationManager::IsSubjectOfRelation(const FRelationData & RelationData,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

AST · строки 506–527

```
508 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_IsSubject)
510 Если (Subject != Object && Subject.IsValid() && Object.IsValid())
514   Если (const FRelationData::FRelationInstanceData* SubjectData = RelationData.RoleMap.Find(Subject))
516     Перебор — for (const FMassRelationRoleInstanceHandle& RelationInstanceHandle : (*SubjectData)[static_cast<int32>(ERelationRole::Object)])
518       Если (RelationInstanceHandle.GetRoleEntityHandle(EntityManager) == Object)
520         Возвращает true
526 Возвращает false
```

<a id="sym-1459489"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelationRecursive

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 529 · function

```
bool UE::Mass::FRelationManager::IsSubjectOfRelationRecursive(const FTypeHandle RelationTypeHandle,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

AST · строки 529–537

```
531 Вызывает check(RelationTypeHandle.IsValid())
532 Если (const FRelationData* RelationData = GetRelationData(RelationTypeHandle))
534   Возвращает IsSubjectOfRelationRecursive(*RelationData, Subject, Object)
536 Возвращает false
```

<a id="sym-1459490"></a>

## UE::Mass::FRelationManager::IsSubjectOfRelationRecursive

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 539 · function

```
bool UE::Mass::FRelationManager::IsSubjectOfRelationRecursive(const FRelationData & RelationData,const FMassEntityHandle Subject,const FMassEntityHandle Object) const
```

AST · строки 539–575

```
543 Вызывает SCOPE_CYCLE_COUNTER(STAT_Mass_IsSubjectRecursive)
545 Если (Subject != Object && Subject.IsValid() && Object.IsValid())
549   Объявляет — TArray<FMassEntityHandle> Subjects;
550   Объявляет — TArray<FMassEntityHandle> Objects;
551   Вызывает Subjects.Add(Subject)
553   Объявляет — constexpr int32 IterationsLimit = 64;
554   Цикл — for (int32 SubjectIndex = 0; SubjectIndex < Subjects.Num() && ensure(SubjectIndex < IterationsLimit); ++SubjectIndex)
556     Если (const FRelationData::FRelationInstanceData* SubjectData = RelationData.RoleMap.Find(Subjects[SubjectIndex]))
558       Вызывает GetRoleEntities((*SubjectData)[static_cast<int32>(ERelationRole::Object)], Objects)
560       Если (Objects.Find(Object) != INDEX_NONE)
562         Возвращает true
565       Перебор — for (const FMassEntityHandle& ObjectHandle : Objects)
567         Вызывает Subjects.AddUnique(ObjectHandle)
569       Вызывает Objects.Reset()
574 Возвращает false
```

<a id="sym-1459491"></a>

## UE::Mass::FRelationManager::OnRelationTypeRegistered

Source/Runtime/MassEntity/Private/MassRelationManager.cpp, строка 577 · function

```
void UE::Mass::FRelationManager::OnRelationTypeRegistered(const FTypeHandle InRegisteredTypeHandle,const FRelationTypeTraits & RelationTypeTraits)
```

AST · строки 577–613

```
579 Объявляет — FRelationData& RelationData = CreateRelationData(InRegisteredTypeHandle);
580 Вызывает ensureMsgf(RelationData.Traits.bHierarchical == false || RelationData.Traits.RegisteredGroupType.IsValid() , TEXT("Hierarchical relationships need a valid registered group size. Failed by relationship %s") , *RelationData.Traits.GetFName().ToString())
584 Объявляет — TArray<TSubclassOf<UMassRelationObserver>> ObserversToCreate = { RelationTypeTraits.RelationEntityCreationObserverClass.Get() , RelationTypeTraits.RelationEntityDestructionObserverClass.Get() , UMassRelationEntityGuardDog::StaticClass() };
591 Если (RelationTypeTraits.SubjectEntityDestructionObserverClass.Get() == UMassRelationRoleDestruction::StaticClass() && RelationTypeTraits.ObjectEntityDestructionObserverClass.Get() == UMassRelationRoleDestruction::StaticClass())
594   Вызывает UMassRelationRoleDestruction::AddObserverInstances(EntityManager.GetObserverManager(), InRegisteredTypeHandle, RelationData.Traits)
596 Иначе
598   Вызывает ObserversToCreate.Add(RelationTypeTraits.SubjectEntityDestructionObserverClass.Get())
599   Вызывает ObserversToCreate.Add(RelationTypeTraits.ObjectEntityDestructionObserverClass.Get())
602 Перебор — for (const TSubclassOf<UMassRelationObserver>& ObserverClass : ObserversToCreate)
604   Если (ObserverClass)
606     Объявляет — UMassRelationObserver* ObserverProcessor = NewObject<UMassRelationObserver>(EntityManager.GetOwner(), ObserverClass);
607     Если (ObserverProcessor->ConfigureRelationObserver(InRegisteredTypeHandle, RelationData.Traits))
609       Вызывает EntityManager.GetObserverManager().AddObserverInstance(ObserverProcessor)
```

<a id="sym-1459492"></a>

## UMassRelationObserver::UMassRelationObserver

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 13 · function

```
UMassRelationObserver::UMassRelationObserver()
```

AST · строки 13–18

```
14 Инициализирует — : EntityQuery(*this)
16 Записывает в bAutoRegisterWithObserverRegistry значение false
17 Записывает в ObservedOperations значение EMassObservedOperationFlags::None
```

<a id="sym-1459493"></a>

## UMassRelationObserver::InitializeInternal

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 20 · function

```
void UMassRelationObserver::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

Передаёт управление Super::InitializeInternal с аргументами Owner, EntityManager. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Super::InitializeInternal(Owner, EntityManager)
```

<a id="sym-1459494"></a>

## UMassRelationObserver::ConfigureQueries

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 25 · function

```
void UMassRelationObserver::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 25–70

```
27 Вызывает checkf(!ObservedTypes.IsEmpty(), TEXT("ObservedTypes must be populated before ConfigureQueries is called"))
28 Объявляет — const UScriptStruct* PrimaryObservedType = GetSingleObservedTypeChecked();
29 Вызывает check(PrimaryObservedType)
30 Вызывает checkf(UE::Mass::IsA<FMassFragment>(PrimaryObservedType) || UE::Mass::IsA<FMassTag>(PrimaryObservedType) , TEXT("Only tags and fragments are valid observed types for RelationObservers. Received %s") , *PrimaryObservedType->GetName())
34 Если (UE::Mass::IsA<FMassTag>(PrimaryObservedType))
36   Вызывает EntityQuery.AddTagRequirement(*PrimaryObservedType, EMassFragmentPresence::All)
38 Иначе
40   Вызывает EntityQuery.AddRequirement(PrimaryObservedType, ObservedTypeAccess)
43 Если (bAutoAddRelationFragmentRequirement || bAutoAddRelationTagRequirement)
45   Объявляет — const UE::Mass::FRelationManager& RelationManager = EntityManager->GetRelationManager();
46   Объявляет — const UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(RelationTypeHandle);
48   Если (bAutoAddRelationTagRequirement)
50     Объявляет — const TNotNull<const UScriptStruct*> RelationTag = RelationData.Traits.GetRelationTagType();
51     Если (RelationTag != PrimaryObservedType)
53       Вызывает EntityQuery.AddTagRequirement(*RelationTag, EMassFragmentPresence::All)
57   Если (bAutoAddRelationFragmentRequirement)
59     Объявляет — const TNotNull<const UScriptStruct*> RelationFragmentType = RelationData.Traits.RelationFragmentType;
60     Если (UE::Mass::IsA<FMassFragment>(RelationFragmentType) && RelationFragmentType != PrimaryObservedType)
62       Вызывает EntityQuery.AddRequirement(RelationFragmentType, RelationFragmentAccessType, EMassFragmentPresence::All)
67 Записывает в DebugDescription значение FString::Printf(TEXT("RelationType: %s ObservedType: %s Operation: %s") , *RelationTypeHandle.ToString(), *PrimaryObservedType->GetName() , *LexToString(ObservedOperations))
```

<a id="sym-1459495"></a>

## UMassRelationObserver::ConfigureRelationObserver

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 72 · function

```
bool UMassRelationObserver::ConfigureRelationObserver(UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

AST · строки 72–78

```
74 Вызывает ObservedTypes.Reset()
75 Вызывает ObservedTypes.Add(Traits.RelationFragmentType)
76 Записывает в RelationTypeHandle значение InRegisteredTypeHandle
77 Возвращает true
```

<a id="sym-1459496"></a>

## UMassRelationEntityCreation::UMassRelationEntityCreation

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 83 · function

```
UMassRelationEntityCreation::UMassRelationEntityCreation()
```

AST · строки 83–87

```
85 Записывает в ObservedOperations значение EMassObservedOperationFlags::CreateEntity
86 Записывает в ExecutionPriority значение RelationCreationObserverExecutionPriority
```

<a id="sym-1459497"></a>

## UMassRelationEntityCreation::Execute

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 89 · function

```
void UMassRelationEntityCreation::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 89–116

```
90 Пустое тело функции.
```

<a id="sym-1459498"></a>

## UMassRelationEntityGuardDog::UMassRelationEntityGuardDog

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 121 · function

```
UMassRelationEntityGuardDog::UMassRelationEntityGuardDog()
```

Выполняет присваивание ObservedOperations из EMassObservedOperationFlags::RemoveElement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в ObservedOperations значение EMassObservedOperationFlags::RemoveElement
```

<a id="sym-1459499"></a>

## UMassRelationEntityGuardDog::Execute

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 126 · function

```
void UMassRelationEntityGuardDog::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & InContext)
```

AST · строки 126–134

```
128 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
129   Вызывает EntityQuery.CacheArchetypes()
130   Объявляет — const FMassArchetypeEntityCollection& EntityCollection = InContext.GetEntityCollection();
131   Вызывает ensureMsgf(EntityQuery.GetArchetypes().Contains(EntityCollection.GetArchetype()) == false , TEXT("Trying to remove private-implementation-detail fragments from a relation entity is not supported!"))
```

<a id="sym-1459500"></a>

## UMassRelationEntityDestruction::UMassRelationEntityDestruction

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 139 · function

```
UMassRelationEntityDestruction::UMassRelationEntityDestruction()
```

Выполняет присваивание ObservedOperations из EMassObservedOperationFlags::DestroyEntity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в ObservedOperations значение EMassObservedOperationFlags::DestroyEntity
```

<a id="sym-1459501"></a>

## UMassRelationEntityDestruction::Execute

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 144 · function

```
void UMassRelationEntityDestruction::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 144–178

```
146 Объявляет — TArray<TPair<FMassEntityHandle, FMassEntityHandle>> EntitiesToClearOut;
148 Вызывает EntityQuery.ForEachEntityChunk(Context, [&EntitiesToClearOut, ObservedType = GetSingleObservedTypeChecked()](FMassExecutionContext& ExecutionContext) { TConstArrayView<FMassRelationFragment> RelationFragments = ExecutionContext.GetFragmentView<FMassRelationFragment>(ObservedType); for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { EntitiesToClearOut.Add({RelationFragments[EntityIt].Subject, RelationFragments[EntityIt].Object}); } })
157 Если (EntitiesToClearOut.Num())
159   Объявляет — UE::Mass::FRelationManager& RelationManager = Context.GetEntityManagerChecked().GetRelationManager();
160   Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(RelationTypeHandle);
162   Перебор — for (const TPair<FMassEntityHandle, FMassEntityHandle>& Pair : EntitiesToClearOut)
164     Если (UE::Mass::FRelationData::FRelationInstanceData* InstanceData = RelationData.RoleMap.Find(Pair.Get<0>()))
166       Вызывает (*InstanceData)[static_cast<int32>(UE::Mass::ERelationRole::Object)].RemoveAllSwap( FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder(Pair.Get<1>()) , EAllowShrinking::No)
170     Если (UE::Mass::FRelationData::FRelationInstanceData* InstanceData = RelationData.RoleMap.Find(Pair.Get<1>()))
172       Вызывает (*InstanceData)[static_cast<int32>(UE::Mass::ERelationRole::Subject)].RemoveAllSwap( FMassRelationRoleInstanceHandle::FMassRelationRoleInstanceHandleFinder(Pair.Get<0>()) , EAllowShrinking::No)
```

<a id="sym-1459502"></a>

## UMassRelationEntityDestruction::Execute::__anon5a4339c00102

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 149 · function

```
UMassRelationEntityDestruction::Execute::__anon5a4339c00102(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — [&EntitiesToClearOut, ObservedType = GetSingleObservedTypeChecked()]
150 Объявляет — TConstArrayView<FMassRelationFragment> RelationFragments = ExecutionContext.GetFragmentView<FMassRelationFragment>(ObservedType);
151 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
153   Вызывает EntitiesToClearOut.Add({RelationFragments[EntityIt].Subject, RelationFragments[EntityIt].Object})
```

<a id="sym-1459503"></a>

## UMassRelationRoleDestruction::UMassRelationRoleDestruction

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 183 · function

```
UMassRelationRoleDestruction::UMassRelationRoleDestruction()
```

AST · строки 183–188

```
185 Записывает в ObservedOperations значение EMassObservedOperationFlags::DestroyEntity
186 Записывает в bAutoAddRelationFragmentRequirement значение false
187 Записывает в bAutoAddRelationTagRequirement значение false
```

<a id="sym-1459504"></a>

## UMassRelationRoleDestruction::Execute

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 190 · function

```
void UMassRelationRoleDestruction::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

Передаёт управление EntityQuery.ForEachEntityChunk с аргументами Context, ExecuteFunction. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает EntityQuery.ForEachEntityChunk(Context, ExecuteFunction)
```

<a id="sym-1459505"></a>

## UMassRelationRoleDestruction::ConfigureQueries

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 195 · function

```
void UMassRelationRoleDestruction::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 195–207

```
197 Вызывает Super::ConfigureQueries(EntityManager)
202 Если (ensureMsgf(ExcludedRelationFragmentType , TEXT("We don't expect ExcludedRelationFragmentType to be null. Make sure ConfigureRelationObserver has been called first.")))
205   Вызывает EntityQuery.AddRequirement(ExcludedRelationFragmentType, EMassFragmentAccess::None, EMassFragmentPresence::None)
```

<a id="sym-1459506"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 209 · function

```
bool UMassRelationRoleDestruction::ConfigureRelationObserver(UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

AST · строки 209–374

```
211 Операция — static_assert(static_cast<uint8>(UE::Mass::ERelationRole::MAX) == 2, "Current implementation relies on there being only two roles.");
213 Объявляет — const int32 RoleAsIndex = RelationRole != UE::Mass::ERelationRole::MAX ? static_cast<int32>(RelationRole) : 0;
214 Объявляет — const int32 OppositeRoleIndex = static_cast<int32>((RelationRole == UE::Mass::ERelationRole::Object) ? UE::Mass::ERelationRole::Subject : UE::Mass::ERelationRole::Object);
215 Объявляет — bool bExecutionFunctionAssigned = false;
220 Записывает в ExcludedRelationFragmentType значение Traits.RelationFragmentType
223 Записывает в RelationTypeHandle значение InRegisteredTypeHandle
224 Вызывает ObservedTypes.Reset()
225 Если (Traits.RoleTraits[RoleAsIndex].Element)
227   Вызывает ObservedTypes.Add(Traits.RoleTraits[RoleAsIndex].Element)
229 Иначе
231   Объявляет — TNotNull<const UScriptStruct*> RelationTypeTag = RelationTypeHandle.GetScriptStruct();
232   Вызывает ObservedTypes.Add(RelationTypeTag)
235 Выбор ветви — switch (Traits.RoleTraits[RoleAsIndex].DestructionPolicy)
237   Ветка UE::Mass::ERemovalPolicy::CleanUp
238     Записывает в RelationFragmentAccessType значение EMassFragmentAccess::None
239     Если (RelationRole != UE::Mass::Relations::ERelationRole::MAX)
241       Записывает в ExecuteFunction значение [InRegisteredTypeHandle, OppositeRoleIndex](FMassExecutionContext& ExecutionContext) { UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager(); UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle); for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { TArray<FMassRelationRoleInstanceHandle>& Container = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt))[OppositeRoleIndex]; ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(Container)); Container.Empty(); } }
253     Иначе
256       Записывает в ExecuteFunction значение [InRegisteredTypeHandle](FMassExecutionContext& ExecutionContext) { UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager(); UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle); for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { UE::Mass::FRelationData::FRelationInstanceData& InstanceData = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt)); TArray<FMassRelationRoleInstanceHandle>& SubjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Subject)]; // this will instigate destruction of relations where Entity is the object ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(SubjectsContainer)); SubjectsContainer.Empty(); TArray<FMassRelationRoleInstanceHandle>& ObjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Object)]; // this will instigate destruction of relations where Entity is the subject ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(ObjectsContainer)); ObjectsContainer.Empty(); } }
276     Записывает в bExecutionFunctionAssigned значение true
277     Выходит из ближайшего цикла или switch — break;
278   Ветка UE::Mass::ERemovalPolicy::Destroy
279     Записывает в RelationFragmentAccessType значение EMassFragmentAccess::ReadOnly
281     Если (RelationRole != UE::Mass::Relations::ERelationRole::MAX)
283       Записывает в ExecuteFunction значение [InRegisteredTypeHandle, OppositeRoleIndex](FMassExecutionContext& ExecutionContext) { UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager(); UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle); TArray<FMassEntityHandle> EntitiesToDestroy; for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { TArray<FMassRelationRoleInstanceHandle>& Container = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt))[OppositeRoleIndex]; RelationManager.GetRelationEntities(Container, EntitiesToDestroy); RelationManager.GetRoleEntities(Container, EntitiesToDestroy); Container.Empty(); } ExecutionContext.Defer().DestroyEntities(EntitiesToDestroy); }
301     Иначе
304       Записывает в ExecuteFunction значение [InRegisteredTypeHandle](FMassExecutionContext& ExecutionContext) { UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager(); UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle); TArray<FMassEntityHandle> EntitiesToDestroy; for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { UE::Mass::FRelationData::FRelationInstanceData& InstanceData = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt)); TArray<FMassRelationRoleInstanceHandle>& SubjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Subject)]; // this will instigate destruction of both the relation entities and the relation subjects RelationManager.GetRelationEntities(SubjectsContainer, EntitiesToDestroy); RelationManager.GetRoleEntities(SubjectsContainer, EntitiesToDestroy); SubjectsContainer.Empty(); TArray<FMassRelationRoleInstanceHandle>& ObjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Object)]; // this will instigate destruction of both the relation entities and the relation objects RelationManager.GetRelationEntities(ObjectsContainer, EntitiesToDestroy); RelationManager.GetRoleEntities(ObjectsContainer, EntitiesToDestroy); ObjectsContainer.Empty(); } ExecutionContext.Defer().DestroyEntities(EntitiesToDestroy); }
331     Записывает в bExecutionFunctionAssigned значение true
332     Выходит из ближайшего цикла или switch — break;
333   Ветка UE::Mass::ERemovalPolicy::Splice
335     Записывает в ExecuteFunction значение [InRegisteredTypeHandle](FMassExecutionContext& ExecutionContext) { static auto DestroyRelationEntitiesAndGetRoleEntities = []( const FMassExecutionContext& LocalExecutionContext , const UE::Mass::FRelationManager& RelationManager , const UE::Mass::FRelationData::FRelationInstanceData& InstanceData , const UE::Mass::ERelationRole Role) -> TArray<FMassEntityHandle> { const TArray<FMassRelationRoleInstanceHandle>& RoleRelationInstanceHandles = InstanceData[Role]; TArray<FMassEntityHandle> RoleRelationEntityHandles = RelationManager.GetRelationEntities(RoleRelationInstanceHandles); LocalExecutionContext.Defer().DestroyEntities(MoveTemp(RoleRelationEntityHandles)); return RelationManager.GetRoleEntities(RoleRelationInstanceHandles); }; UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager(); UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle); for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle RoleEntity = ExecutionContext.GetEntity(EntityIt); if (UE::Mass::FRelationData::FRelationInstanceData* InstanceData = RelationData.RoleMap.Find(RoleEntity)) { // @todo optimize array allocations here - we could create the arrays outside and re-use TArray<FMassEntityHandle> SubjectEntities = DestroyRelationEntitiesAndGetRoleEntities(ExecutionContext, RelationManager, *InstanceData, UE::Mass::ERelationRole::Subject); TArray<FMassEntityHandle> ObjectEntities = DestroyRelationEntitiesAndGetRoleEntities(ExecutionContext, RelationManager, *InstanceData, UE::Mass::ERelationRole::Object); RelationManager.CreateRelationInstances(InRegisteredTypeHandle, MakeArrayView(SubjectEntities), MakeArrayView(ObjectEntities)); } } }
367     Записывает в bExecutionFunctionAssigned значение true
368     Выходит из ближайшего цикла или switch — break;
369   Ветка UE::Mass::ERemovalPolicy::Custom
370   Ветка default
370     Операция — ;
373 Возвращает bExecutionFunctionAssigned
```

<a id="sym-1459507"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00202

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 242 · function

```
UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00202(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 242–251

```
241 Захват лямбды — [InRegisteredTypeHandle, OppositeRoleIndex]
243 Объявляет — UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager();
244 Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle);
245 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
247   Объявляет — TArray<FMassRelationRoleInstanceHandle>& Container = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt))[OppositeRoleIndex];
248   Вызывает ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(Container))
249   Вызывает Container.Empty()
```

<a id="sym-1459508"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00302

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 257 · function

```
UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00302(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 257–274

```
256 Захват лямбды — [InRegisteredTypeHandle]
258 Объявляет — UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager();
259 Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle);
260 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
262   Объявляет — UE::Mass::FRelationData::FRelationInstanceData& InstanceData = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt));
264   Объявляет — TArray<FMassRelationRoleInstanceHandle>& SubjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Subject)];
266   Вызывает ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(SubjectsContainer))
267   Вызывает SubjectsContainer.Empty()
269   Объявляет — TArray<FMassRelationRoleInstanceHandle>& ObjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Object)];
271   Вызывает ExecutionContext.Defer().DestroyEntities(RelationManager.GetRelationEntities(ObjectsContainer))
272   Вызывает ObjectsContainer.Empty()
```

<a id="sym-1459509"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00402

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 284 · function

```
UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00402(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 284–299

```
283 Захват лямбды — [InRegisteredTypeHandle, OppositeRoleIndex]
285 Объявляет — UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager();
286 Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle);
288 Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
290 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
292   Объявляет — TArray<FMassRelationRoleInstanceHandle>& Container = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt))[OppositeRoleIndex];
293   Вызывает RelationManager.GetRelationEntities(Container, EntitiesToDestroy)
294   Вызывает RelationManager.GetRoleEntities(Container, EntitiesToDestroy)
295   Вызывает Container.Empty()
298 Вызывает ExecutionContext.Defer().DestroyEntities(EntitiesToDestroy)
```

<a id="sym-1459510"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00502

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 305 · function

```
UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00502(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 305–329

```
304 Захват лямбды — [InRegisteredTypeHandle]
306 Объявляет — UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager();
307 Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle);
309 Объявляет — TArray<FMassEntityHandle> EntitiesToDestroy;
311 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
313   Объявляет — UE::Mass::FRelationData::FRelationInstanceData& InstanceData = RelationData.RoleMap.FindChecked(ExecutionContext.GetEntity(EntityIt));
315   Объявляет — TArray<FMassRelationRoleInstanceHandle>& SubjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Subject)];
317   Вызывает RelationManager.GetRelationEntities(SubjectsContainer, EntitiesToDestroy)
318   Вызывает RelationManager.GetRoleEntities(SubjectsContainer, EntitiesToDestroy)
319   Вызывает SubjectsContainer.Empty()
321   Объявляет — TArray<FMassRelationRoleInstanceHandle>& ObjectsContainer = InstanceData[static_cast<uint8>(UE::Mass::ERelationRole::Object)];
323   Вызывает RelationManager.GetRelationEntities(ObjectsContainer, EntitiesToDestroy)
324   Вызывает RelationManager.GetRoleEntities(ObjectsContainer, EntitiesToDestroy)
325   Вызывает ObjectsContainer.Empty()
328 Вызывает ExecutionContext.Defer().DestroyEntities(EntitiesToDestroy)
```

<a id="sym-1459511"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00602

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 336 · function

```
UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00602(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 336–366

```
335 Захват лямбды — [InRegisteredTypeHandle]
337 Объявляет — static auto DestroyRelationEntitiesAndGetRoleEntities = []( const FMassExecutionContext& LocalExecutionContext , const UE::Mass::FRelationManager& RelationManager , const UE::Mass::FRelationData::FRelationInstanceData& InstanceData , const UE::Mass::ERelationRole Role) -> TArray<FMassEntityHandle> { const TArray<FMassRelationRoleInstanceHandle>& RoleRelationInstanceHandles = InstanceData[Role]; TArray<FMassEntityHandle> RoleRelationEntityHandles = RelationManager.GetRelationEntities(RoleRelationInstanceHandles); LocalExecutionContext.Defer().DestroyEntities(MoveTemp(RoleRelationEntityHandles)); return RelationManager.GetRoleEntities(RoleRelationInstanceHandles); };
351 Объявляет — UE::Mass::FRelationManager& RelationManager = ExecutionContext.GetEntityManagerChecked().GetRelationManager();
352 Объявляет — UE::Mass::FRelationData& RelationData = RelationManager.GetRelationDataChecked(InRegisteredTypeHandle);
354 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
356   Объявляет — const FMassEntityHandle RoleEntity = ExecutionContext.GetEntity(EntityIt);
357   Если (UE::Mass::FRelationData::FRelationInstanceData* InstanceData = RelationData.RoleMap.Find(RoleEntity))
360     Объявляет — TArray<FMassEntityHandle> SubjectEntities = DestroyRelationEntitiesAndGetRoleEntities(ExecutionContext, RelationManager, *InstanceData, UE::Mass::ERelationRole::Subject);
361     Объявляет — TArray<FMassEntityHandle> ObjectEntities = DestroyRelationEntitiesAndGetRoleEntities(ExecutionContext, RelationManager, *InstanceData, UE::Mass::ERelationRole::Object);
363     Вызывает RelationManager.CreateRelationInstances(InRegisteredTypeHandle, MakeArrayView(SubjectEntities), MakeArrayView(ObjectEntities))
```

<a id="sym-1459512"></a>

## UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00602::__anon5a4339c00702

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 342 · function

```
TArray<FMassEntityHandle> UMassRelationRoleDestruction::ConfigureRelationObserver::__anon5a4339c00602::__anon5a4339c00702( const FMassExecutionContext& LocalExecutionContext , const UE::Mass::FRelationManager& RelationManager , const UE::Mass::FRelationData::FRelationInstanceData& InstanceData , const UE::Mass::ERelationRole Role)
```

Лямбда AST · строки 342–349

```
337 Захват лямбды — []
343 Объявляет — const TArray<FMassRelationRoleInstanceHandle>& RoleRelationInstanceHandles = InstanceData[Role];
345 Объявляет — TArray<FMassEntityHandle> RoleRelationEntityHandles = RelationManager.GetRelationEntities(RoleRelationInstanceHandles);
346 Вызывает LocalExecutionContext.Defer().DestroyEntities(MoveTemp(RoleRelationEntityHandles))
348 Возвращает RelationManager.GetRoleEntities(RoleRelationInstanceHandles)
```

<a id="sym-1459513"></a>

## UMassRelationRoleDestruction::AddObserverInstances

Source/Runtime/MassEntity/Private/MassRelationObservers.cpp, строка 376 · function

```
void UMassRelationRoleDestruction::AddObserverInstances(FMassObserverManager & ObserverManager,UE::Mass::FTypeHandle InRegisteredTypeHandle,const UE::Mass::FRelationTypeTraits & Traits)
```

AST · строки 376–409

```
378 Операция — static_assert(static_cast<int32>(UE::Mass::ERelationRole::MAX) == 2, "This implementation is tailored to there being only two roles to any relation");
382 Если (Traits.RoleTraits[1].Element == Traits.RoleTraits[0].Element && Traits.RoleTraits[1].DestructionPolicy == Traits.RoleTraits[0].DestructionPolicy)
384   Если (Traits.RoleTraits[0].DestructionPolicy != UE::Mass::ERemovalPolicy::Custom)
386     Объявляет — UMassRelationRoleDestruction* ObserverProcessor = NewObject<UMassRelationRoleDestruction>();
387     Записывает в ObserverProcessor->RelationRole значение UE::Mass::ERelationRole::MAX
388     Если (ObserverProcessor->ConfigureRelationObserver(InRegisteredTypeHandle, Traits))
390       Вызывает ObserverManager.AddObserverInstance(ObserverProcessor)
394 Иначе
396   Цикл — for (int32 RoleIndex = 0; RoleIndex < static_cast<int32>(UE::Mass::ERelationRole::MAX); ++RoleIndex)
398     Если (Traits.RoleTraits[RoleIndex].DestructionPolicy != UE::Mass::ERemovalPolicy::Custom)
400       Объявляет — UMassRelationRoleDestruction* ObserverProcessor = NewObject<UMassRelationRoleDestruction>();
401       Записывает в ObserverProcessor->RelationRole значение static_cast<UE::Mass::ERelationRole>(RoleIndex)
402       Если (ObserverProcessor->ConfigureRelationObserver(InRegisteredTypeHandle, Traits))
404         Вызывает ObserverManager.AddObserverInstance(ObserverProcessor)
```

<a id="sym-1459514"></a>

## FMassRequirementAccessDetector::Initialize

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 17 · function

```
void FMassRequirementAccessDetector::Initialize()
```

AST · строки 17–21

```
19 Вызывает check(IsInGameThread())
20 Вызывает AddDetectors(FMassExternalSubsystemBitSet::FStructTrackerWrapper::StructTracker)
```

<a id="sym-1459515"></a>

## FMassRequirementAccessDetector::AddDetectors

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 23 · function

```
void FMassRequirementAccessDetector::AddDetectors(const FStructTracker & StructTracker)
```

AST · строки 23–33

```
25 Объявляет — TConstArrayView<TWeakObjectPtr<const UStruct>> Types = StructTracker.DebugGetAllStructTypes<UStruct>();
26 Перебор — for (TWeakObjectPtr<const UStruct> Type : Types)
28   Если (Type.Get())
30     Вызывает Detectors.Add(Type.Get(), MakeShareable(new FRWAccessDetector()))
```

<a id="sym-1459516"></a>

## FMassRequirementAccessDetector::RequireAccess

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 35 · function

```
void FMassRequirementAccessDetector::RequireAccess(const FMassEntityQuery & Query)
```

AST · строки 35–47

```
37 Если (UE::Mass::Private::bTrackRequirementsAccess)
39   Вызывает Operation(Query.RequiredConstSubsystems, &FRWAccessDetector::AcquireReadAccess)
40   Вызывает Operation(Query.RequiredMutableSubsystems, &FRWAccessDetector::AcquireWriteAccess)
42   Вызывает Acquire(Query.FragmentRequirements)
43   Вызывает Acquire(Query.ChunkFragmentRequirements)
44   Вызывает Acquire(Query.ConstSharedFragmentRequirements)
45   Вызывает Acquire(Query.SharedFragmentRequirements)
```

<a id="sym-1459517"></a>

## FMassRequirementAccessDetector::ReleaseAccess

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 49 · function

```
void FMassRequirementAccessDetector::ReleaseAccess(const FMassEntityQuery & Query)
```

AST · строки 49–61

```
51 Если (UE::Mass::Private::bTrackRequirementsAccess)
53   Вызывает Operation(Query.RequiredConstSubsystems, &FRWAccessDetector::ReleaseReadAccess)
54   Вызывает Operation(Query.RequiredMutableSubsystems, &FRWAccessDetector::ReleaseWriteAccess)
56   Вызывает Release(Query.FragmentRequirements)
57   Вызывает Release(Query.ChunkFragmentRequirements)
58   Вызывает Release(Query.ConstSharedFragmentRequirements)
59   Вызывает Release(Query.SharedFragmentRequirements)
```

<a id="sym-1459518"></a>

## UE::Mass::Debug::FScopedRequirementAccessDetector::FScopedRequirementAccessDetector

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 68 · function

```
UE::Mass::Debug::FScopedRequirementAccessDetector::FScopedRequirementAccessDetector(const FMassEntityQuery & InQuery)
```

AST · строки 68–73

```
69 Инициализирует — : EntityManager(InQuery.GetEntityManager()) , Query(InQuery)
72 Вызывает EntityManager->GetRequirementAccessDetector().RequireAccess(InQuery)
```

<a id="sym-1459519"></a>

## UE::Mass::Debug::FScopedRequirementAccessDetector::~FScopedRequirementAccessDetector

Source/Runtime/MassEntity/Private/MassRequirementAccessDetector.cpp, строка 75 · function

```
UE::Mass::Debug::FScopedRequirementAccessDetector::~FScopedRequirementAccessDetector()
```

AST · строки 75–78

```
77 Вызывает EntityManager->GetRequirementAccessDetector().ReleaseAccess(Query)
```

<a id="sym-1459520"></a>

## UE::Mass::ErrorReporting::GetOutputDevice

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 21 · function

```
FOutputDevice & UE::Mass::ErrorReporting::GetOutputDevice()
```

Границы Ctags · строки 21–24

```
23 Возвращает GOutputDevice ? *GOutputDevice : GNullOutput
```

<a id="sym-1459521"></a>

## UE::Mass::ErrorReporting::FScopedOutputDevice::FScopedOutputDevice

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 26 · function

```
UE::Mass::ErrorReporting::FScopedOutputDevice::FScopedOutputDevice(FOutputDevice & OutputDevice)
```

AST · строки 26–30

```
28 Записывает в ActiveOutputDevice значение GOutputDevice
29 Записывает в GOutputDevice значение &OutputDevice
```

<a id="sym-1459522"></a>

## UE::Mass::ErrorReporting::FScopedOutputDevice::~FScopedOutputDevice

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 32 · function

```
UE::Mass::ErrorReporting::FScopedOutputDevice::~FScopedOutputDevice()
```

Выполняет присваивание GOutputDevice из ActiveOutputDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в GOutputDevice значение ActiveOutputDevice
```

<a id="sym-1459523"></a>

## UE::Mass::Private::ExportRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 42 · function

```
void UE::Mass::Private::ExportRequirements(TConstArrayView<FMassFragmentRequirementDescription> Requirements,TMassExecutionAccess<TContainer> & Out)
```

AST · строки 42–59

```
44 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements)
46   Если (Requirement.Presence != EMassFragmentPresence::None)
48     Вызывает check(Requirement.StructType)
49     Если (Requirement.AccessMode == EMassFragmentAccess::ReadOnly)
51       Вызывает Out.Read.Add(Requirement.StructType)
53     Иначе
53       Если (Requirement.AccessMode == EMassFragmentAccess::ReadWrite)
55         Вызывает Out.Write.Add(Requirement.StructType)
```

<a id="sym-1459524"></a>

## UE::Mass::Private::ExportRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 62 · function

```
void UE::Mass::Private::ExportRequirements(TConstArrayView<FMassFragmentRequirementDescription> Requirements,TMassExecutionAccess<FMassConstSharedFragmentBitSet> & Out)
```

AST · строки 62–76

```
65 Перебор — for (const FMassFragmentRequirementDescription& Requirement : Requirements)
67   Если (Requirement.Presence != EMassFragmentPresence::None)
69     Вызывает check(Requirement.StructType)
70     Если (ensureMsgf(Requirement.AccessMode == EMassFragmentAccess::ReadOnly, TEXT("ReadOnly is the only supported AccessMode for ConstSharedFragments")))
72       Вызывает Out.Read.Add(Requirement.StructType)
```

<a id="sym-1459525"></a>

## FMassSubsystemRequirements::ExportRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 82 · function

```
void FMassSubsystemRequirements::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

AST · строки 82–86

```
84 Обновляет OutRequirements.RequiredSubsystems.Read операцией += с RequiredConstSubsystems
85 Обновляет OutRequirements.RequiredSubsystems.Write операцией += с RequiredMutableSubsystems
```

<a id="sym-1459526"></a>

## FMassSubsystemRequirements::Reset

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 88 · function

```
void FMassSubsystemRequirements::Reset()
```

AST · строки 88–93

```
90 Вызывает RequiredConstSubsystems.Reset()
91 Вызывает RequiredMutableSubsystems.Reset()
92 Записывает в bRequiresGameThreadExecution значение false
```

<a id="sym-1459527"></a>

## FMassSubsystemRequirements::IsGameThreadOnlySubsystem

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 95 · function

```
bool FMassSubsystemRequirements::IsGameThreadOnlySubsystem(const TSubclassOf<USubsystem> SubsystemClass,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 95–109

```
97 Объявляет — const UE::Mass::FTypeInfo* TypeInfo = EntityManager->GetTypeManager().GetTypeInfo(SubsystemClass);
98 Если (ensureMsgf(TypeInfo, TEXT("Failed to find type information for %s"), *GetNameSafe(SubsystemClass)))
100   Объявляет — const UE::Mass::FSubsystemTypeTraits* SystemTraits = TypeInfo->GetAsSystemTraits();
101   Если (ensureMsgf(SystemTraits, TEXT("Type information for %s doesn't represent subsystem traits"), *GetNameSafe(SubsystemClass)))
103     Возвращает SystemTraits->bGameThreadOnly
108 Возвращает true
```

<a id="sym-1459528"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 114 · function

```
FMassFragmentRequirements::FMassFragmentRequirements(const TSharedPtr<FMassEntityManager> & EntityManager)
```

AST · строки 114–120

```
116 Если (ensure(EntityManager))
118   Вызывает Initialize(EntityManager.ToSharedRef())
```

<a id="sym-1459529"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 122 · function

```
FMassFragmentRequirements::FMassFragmentRequirements(const TSharedRef<FMassEntityManager> & EntityManager)
```

Передаёт управление Initialize с аргументами EntityManager. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Initialize(EntityManager)
```

<a id="sym-1459530"></a>

## FMassFragmentRequirements::Initialize

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 127 · function

```
void FMassFragmentRequirements::Initialize(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 127–138

```
129 Вызывает UE_CLOGF(CachedEntityManager && (CachedEntityManager != EntityManager), LogMass, Warning , "Trying to initialize FMassFragmentRequirements with another entity manager")
131 Если (bInitialized)
133   Завершает вызов без значения
136 Записывает в CachedEntityManager значение EntityManager
137 Записывает в bInitialized значение true
```

<a id="sym-1459531"></a>

## FMassFragmentRequirements::ClearTagRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 140 · function

```
FMassFragmentRequirements & FMassFragmentRequirements::ClearTagRequirements(const FMassTagBitSet & TagsToRemoveBitSet)
```

Границы Ctags · строки 140–148

```
142 Вызывает RequiredAllTags.Remove(TagsToRemoveBitSet)
143 Вызывает RequiredAnyTags.Remove(TagsToRemoveBitSet)
144 Вызывает RequiredNoneTags.Remove(TagsToRemoveBitSet)
145 Вызывает RequiredOptionalTags.Remove(TagsToRemoveBitSet)
147 Возвращает *this
```

<a id="sym-1459532"></a>

## GetTypeHash

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 150 · function

```
uint32 GetTypeHash(const FMassFragmentRequirements & Instance)
```

AST · строки 150–179

```
153 Объявляет — uint32 Hash = FCrc::MemCrc32(Instance.FragmentRequirements.GetData(), Instance.FragmentRequirements.Num() * sizeof(FMassFragmentRequirementDescription));
154 Записывает в Hash значение HashCombine(Hash, FCrc::MemCrc32(Instance.ChunkFragmentRequirements.GetData(), Instance.ChunkFragmentRequirements.Num() * sizeof(FMassFragmentRequirementDescription)))
155 Записывает в Hash значение HashCombine(Hash, FCrc::MemCrc32(Instance.ConstSharedFragmentRequirements.GetData(), Instance.ConstSharedFragmentRequirements.Num() * sizeof(FMassFragmentRequirementDescription)))
156 Записывает в Hash значение HashCombine(Hash, FCrc::MemCrc32(Instance.SharedFragmentRequirements.GetData(), Instance.SharedFragmentRequirements.Num() * sizeof(FMassFragmentRequirementDescription)))
157 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllTags))
158 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAnyTags))
159 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneTags))
160 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalTags))
161 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllFragments))
162 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAnyFragments))
163 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalFragments))
164 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneFragments))
165 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllSparseElements))
166 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAnySparseElements))
167 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalSparseElements))
168 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneSparseElements))
169 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllChunkFragments))
170 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalChunkFragments))
171 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneChunkFragments))
172 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllSharedFragments))
173 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalSharedFragments))
174 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneSharedFragments))
175 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredAllConstSharedFragments))
176 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredOptionalConstSharedFragments))
177 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Instance.RequiredNoneConstSharedFragments))
178 Возвращает HashCombine(Hash, PointerHash(Instance.CachedEntityManager.Get()))
```

<a id="sym-1459533"></a>

## FMassFragmentRequirements::SortRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 181 · function

```
void FMassFragmentRequirements::SortRequirements()
```

AST · строки 181–191

```
187 Вызывает FragmentRequirements.Sort(FScriptStructSortOperator())
188 Вызывает ChunkFragmentRequirements.Sort(FScriptStructSortOperator())
189 Вызывает ConstSharedFragmentRequirements.Sort(FScriptStructSortOperator())
190 Вызывает SharedFragmentRequirements.Sort(FScriptStructSortOperator())
```

<a id="sym-1459534"></a>

## FMassFragmentRequirements::IsGameThreadOnlySharedFragment

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 193 · function

```
bool FMassFragmentRequirements::IsGameThreadOnlySharedFragment(TNotNull<const UScriptStruct * > SharedFragmentType) const
```

AST · строки 193–209

```
195 Вызывает checkf(CachedEntityManager, TEXT("Not having a cached EntityManager at this point is not expected."))
197 Объявляет — const UE::Mass::FTypeInfo* TypeInfo = CachedEntityManager->GetTypeManager().GetTypeInfo(SharedFragmentType);
198 Если (ensureMsgf(TypeInfo, TEXT("Failed to find type information for %s"), *SharedFragmentType->GetName()))
200   Объявляет — const UE::Mass::FSharedFragmentTypeTraits* SharedFragmentTraits = TypeInfo->GetAsSharedFragmentTraits();
201   Если (ensureMsgf(SharedFragmentTraits, TEXT("Type information for %s doesn't represent shared fragment traits"), *SharedFragmentType->GetName()))
203     Возвращает SharedFragmentTraits->bGameThreadOnly
208 Возвращает true
```

<a id="sym-1459535"></a>

## FMassFragmentRequirements::CacheProperties

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 211 · function

```
void FMassFragmentRequirements::CacheProperties() const
```

AST · строки 211–244

```
213 Если (bPropertiesCached == false)
215   Записывает в bHasPositiveRequirements значение !(RequiredAllTags.IsEmpty() && RequiredAnyTags.IsEmpty() && RequiredAllFragments.IsEmpty() && RequiredAnyFragments.IsEmpty() && RequiredAllChunkFragments.IsEmpty() && RequiredAllSharedFragments.IsEmpty() && RequiredAllConstSharedFragments.IsEmpty())
223   Записывает в bHasNegativeRequirements значение !(RequiredNoneTags.IsEmpty() && RequiredNoneFragments.IsEmpty() && RequiredNoneChunkFragments.IsEmpty() && RequiredNoneSharedFragments.IsEmpty() && RequiredNoneConstSharedFragments.IsEmpty())
232   Записывает в bHasOptionalRequirements значение !(RequiredOptionalFragments.IsEmpty() && RequiredOptionalTags.IsEmpty() && RequiredOptionalChunkFragments.IsEmpty() && RequiredOptionalSharedFragments.IsEmpty() && RequiredOptionalConstSharedFragments.IsEmpty())
238   Записывает в bHasSparseRequirements значение !(RequiredAllSparseElements.IsEmpty() && RequiredAnySparseElements.IsEmpty() && RequiredNoneSparseElements.IsEmpty())
242   Записывает в bPropertiesCached значение true
```

<a id="sym-1459536"></a>

## FMassFragmentRequirements::CheckValidity

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 246 · function

```
bool FMassFragmentRequirements::CheckValidity() const
```

AST · строки 246–252

```
248 Вызывает CacheProperties()
251 Возвращает bHasPositiveRequirements || bHasNegativeRequirements || bHasOptionalRequirements
```

<a id="sym-1459537"></a>

## FMassFragmentRequirements::IsEmpty

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 254 · function

```
bool FMassFragmentRequirements::IsEmpty() const
```

AST · строки 254–258

```
256 Вызывает CacheProperties()
257 Возвращает !bHasPositiveRequirements && !bHasNegativeRequirements && !bHasOptionalRequirements && !bHasSparseRequirements
```

<a id="sym-1459538"></a>

## FMassFragmentRequirements::DoesMatchAnyOptionals

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 260 · function

```
bool FMassFragmentRequirements::DoesMatchAnyOptionals(const FMassElementBitSet & ArchetypeCompositionBitSet) const
```

AST · строки 260–264

```
262 Возвращает bHasOptionalRequirements && ArchetypeCompositionBitSet.HasAny(RequiredOptionalFragments | RequiredOptionalTags | RequiredOptionalChunkFragments | RequiredOptionalSharedFragments | RequiredOptionalConstSharedFragments)
```

<a id="sym-1459539"></a>

## FMassFragmentRequirements::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 266 · function

```
bool FMassFragmentRequirements::DoesArchetypeMatchRequirements(const FMassArchetypeHandle & ArchetypeHandle) const
```

AST · строки 266–273

```
268 Вызывает check(ArchetypeHandle.IsValid())
269 Объявляет — const FMassArchetypeData* Archetype = FMassArchetypeHelper::ArchetypeDataFromHandle(ArchetypeHandle);
270 Вызывает CA_ASSUME(Archetype)
272 Возвращает DoesArchetypeMatchRequirements(Archetype->GetCompositionBitSet())
```

<a id="sym-1459540"></a>

## FMassFragmentRequirements::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 275 · function

```
bool FMassFragmentRequirements::DoesArchetypeMatchRequirements(const FMassElementBitSet & ArchetypeCompositionBitSet) const
```

AST · строки 275–300

```
277 Вызывает CacheProperties()
279 Объявляет — const bool bPassNegativeFilter = bHasNegativeRequirements == false || ArchetypeCompositionBitSet.HasNone(RequiredNoneFragments | RequiredNoneTags | RequiredNoneChunkFragments | RequiredNoneSharedFragments | RequiredNoneConstSharedFragments);
282 Если (bPassNegativeFilter)
284   Если (bHasPositiveRequirements)
286     Возвращает ArchetypeCompositionBitSet.HasAll(RequiredAllFragments) && ArchetypeCompositionBitSet.HasAll(RequiredAllTags) && ArchetypeCompositionBitSet.HasAll(RequiredAllChunkFragments | RequiredAllSharedFragments | RequiredAllConstSharedFragments) && ((RequiredAnyFragments.IsEmpty() && RequiredAnyTags.IsEmpty()) || ArchetypeCompositionBitSet.HasAny(RequiredAnyFragments | RequiredAnyTags))
292   Иначе
292     Если (bHasOptionalRequirements)
294       Возвращает DoesMatchAnyOptionals(ArchetypeCompositionBitSet)
297   Возвращает true
299 Возвращает false
```

<a id="sym-1459541"></a>

## FMassFragmentRequirements::ExportRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 302 · function

```
void FMassFragmentRequirements::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

AST · строки 302–323

```
304 Объявляет — using UE::Mass::Private::ExportRequirements;
305 Вызывает ExportRequirements<FMassFragmentBitSet>(FragmentRequirements, OutRequirements.Fragments)
306 Вызывает ExportRequirements<FMassChunkFragmentBitSet>(ChunkFragmentRequirements, OutRequirements.ChunkFragments)
307 Вызывает ExportRequirements<FMassSharedFragmentBitSet>(SharedFragmentRequirements, OutRequirements.SharedFragments)
308 Вызывает ExportRequirements<FMassConstSharedFragmentBitSet>(ConstSharedFragmentRequirements, OutRequirements.ConstSharedFragments)
311 Обновляет OutRequirements.IndirectFragments.Read операцией += с IndirectReadOnlyFragments
312 Обновляет OutRequirements.IndirectFragments.Write операцией += с IndirectReadWriteFragments
314 Обновляет OutRequirements.RequiredAllTags операцией += с RequiredAllTags
315 Обновляет OutRequirements.RequiredAnyTags операцией += с RequiredAnyTags
316 Обновляет OutRequirements.RequiredNoneTags операцией += с RequiredNoneTags
320 Обновляет OutRequirements.SparseElements.Write операцией += с RequiredAllSparseElements
321 Обновляет OutRequirements.SparseElements.Write операцией += с RequiredAnySparseElements
322 Обновляет OutRequirements.SparseElements.Write операцией += с RequiredOptionalSparseElements
```

<a id="sym-1459542"></a>

## FMassFragmentRequirements::Reset

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 325 · function

```
void FMassFragmentRequirements::Reset()
```

AST · строки 325–360

```
327 Вызывает FragmentRequirements.Reset()
328 Вызывает ChunkFragmentRequirements.Reset()
329 Вызывает ConstSharedFragmentRequirements.Reset()
330 Вызывает SharedFragmentRequirements.Reset()
331 Вызывает RequiredAllTags.Reset()
332 Вызывает RequiredAnyTags.Reset()
333 Вызывает RequiredNoneTags.Reset()
334 Вызывает RequiredOptionalTags.Reset()
335 Вызывает RequiredAllFragments.Reset()
336 Вызывает RequiredAnyFragments.Reset()
337 Вызывает RequiredOptionalFragments.Reset()
338 Вызывает RequiredNoneFragments.Reset()
339 Вызывает RequiredAllSparseElements.Reset()
340 Вызывает RequiredAnySparseElements.Reset()
341 Вызывает RequiredOptionalSparseElements.Reset()
342 Вызывает RequiredNoneSparseElements.Reset()
343 Вызывает RequiredAllChunkFragments.Reset()
344 Вызывает RequiredOptionalChunkFragments.Reset()
345 Вызывает RequiredNoneChunkFragments.Reset()
346 Вызывает RequiredAllSharedFragments.Reset()
347 Вызывает RequiredOptionalSharedFragments.Reset()
348 Вызывает RequiredNoneSharedFragments.Reset()
349 Вызывает RequiredAllConstSharedFragments.Reset()
350 Вызывает RequiredOptionalConstSharedFragments.Reset()
351 Вызывает RequiredNoneConstSharedFragments.Reset()
353 Записывает в IncrementalChangesCount значение 0
355 Записывает в bPropertiesCached значение false
```

<a id="sym-1459543"></a>

## FMassEntityCreationRequirements::ExportRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 365 · function

```
void FMassEntityCreationRequirements::ExportRequirements(FMassExecutionRequirements & Out) const
```

AST · строки 365–383

```
367 Объявляет — FMassElementBitSet ElementsBitSet;
368 Перебор — for (const FMassElementBitSet& Composition : Compositions)
370   Обновляет ElementsBitSet операцией += с Composition
373 Обновляет Out.Fragments.Write операцией += с ElementsBitSet.Get<FMassFragmentBitSet>()
374 Обновляет Out.ChunkFragments.Write операцией += с ElementsBitSet.Get<FMassChunkFragmentBitSet>()
375 Обновляет Out.SharedFragments.Write операцией += с ElementsBitSet.Get<FMassSharedFragmentBitSet>()
380 Обновляет Out.RequiredAllTags операцией += с ElementsBitSet.Get<FMassTagBitSet>()
382 Записывает в Out.ResourcesUsedCount значение INDEX_NONE
```

<a id="sym-1459544"></a>

## FMassEntityCreationRequirements::ResolveArchetypes

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 385 · function

```
void FMassEntityCreationRequirements::ResolveArchetypes(const FMassEntityManager & EntityManager)
```

AST · строки 385–393

```
387 Вызывает ArchetypeHandles.Reset(Compositions.Num())
389 Перебор — for (const FMassElementBitSet& Composition : Compositions)
391   Вызывает ArchetypeHandles.Add(const_cast<FMassEntityManager&>(EntityManager).CreateArchetype(FMassArchetypeCompositionDescriptor(Composition)))
```

<a id="sym-1459545"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 398 · function

```
FMassFragmentRequirements::FMassFragmentRequirements(std::initializer_list<UScriptStruct * > InitList)
```

AST · строки 398–404

```
400 Перебор — for (const UScriptStruct* FragmentType : InitList)
402   Вызывает AddRequirement(FragmentType, EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
```

<a id="sym-1459546"></a>

## FMassFragmentRequirements::FMassFragmentRequirements

Source/Runtime/MassEntity/Private/MassRequirements.cpp, строка 406 · function

```
FMassFragmentRequirements::FMassFragmentRequirements(TConstArrayView<const UScriptStruct * > InitList)
```

AST · строки 406–412

```
408 Перебор — for (const UScriptStruct* FragmentType : InitList)
410   Вызывает AddRequirement(FragmentType, EMassFragmentAccess::ReadWrite, EMassFragmentPresence::All)
```

<a id="sym-1459547"></a>

## UMassModuleSettings::PostInitProperties

Source/Runtime/MassEntity/Private/MassSettings.cpp, строка 11 · function

```
void UMassModuleSettings::PostInitProperties()
```

AST · строки 11–20

```
13 Вызывает Super::PostInitProperties()
15 Если (HasAnyFlags(RF_ClassDefaultObject) && !GetClass()->HasAnyClassFlags(CLASS_Abstract))
18   Вызывает GetMutableDefault<UMassSettings>()->RegisterModuleSettings(*this)
```

<a id="sym-1459548"></a>

## UMassSettings::RegisterModuleSettings

Source/Runtime/MassEntity/Private/MassSettings.cpp, строка 25 · function

```
void UMassSettings::RegisterModuleSettings(UMassModuleSettings & SettingsCDO)
```

AST · строки 25–45

```
27 Вызывает ensureMsgf(SettingsCDO.HasAnyFlags(RF_ClassDefaultObject), TEXT("Registered ModuleSettings need to be its class's CDO"))
30 Объявляет — FName EntryName = SettingsCDO.GetClass()->GetFName();
32 Ветка препроцессора — #if WITH_EDITOR
33   Объявляет — static const FName DisplayNameMeta("DisplayName");
36   Объявляет — const FString& DisplayNameValue = SettingsCDO.GetClass()->GetMetaData(DisplayNameMeta);
37   Если (DisplayNameValue.Len())
39     Записывает в EntryName значение *DisplayNameValue
43 Объявляет — TObjectPtr<UMassModuleSettings>& FoundModuleEntry = ModuleSettings.FindOrAdd(EntryName, &SettingsCDO);
44 Записывает в FoundModuleEntry значение &SettingsCDO
```

<a id="sym-1459549"></a>

## UE::Mass::SanitizeEntityHandleArray

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 8 · function

```
void UE::Mass::SanitizeEntityHandleArray(TArray<FMassEntityHandle> & InOutEntityHandles)
```

AST · строки 8–19

```
11 Вызывает InOutEntityHandles.Sort()
12 Если (InOutEntityHandles.IsEmpty() == false && InOutEntityHandles[0].IsSet() == false)
14   Вызывает InOutEntityHandles.RemoveAll([](const FMassEntityHandle& Handle) { return Handle.IsSet() == false; })
```

<a id="sym-1459550"></a>

## UE::Mass::SanitizeEntityHandleArray::__anon4a1f1dc70102

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 15 · function

```
UE::Mass::SanitizeEntityHandleArray::__anon4a1f1dc70102(const FMassEntityHandle& Handle)
```

Лямбда AST · строки 15–17

```
14 Захват лямбды — []
16 Возвращает Handle.IsSet() == false
```

<a id="sym-1459551"></a>

## UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 24 · function

```
UE::Mass::FSparseElementsStorage::FTypeConfig::FTypeConfig()
```

Границы Ctags · строки 24–28

```
26 Пустое тело функции.
```

<a id="sym-1459552"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::~FTypePool

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 33 · function

```
UE::Mass::FSparseElementsStorage::FTypePool::~FTypePool()
```

Границы Ctags · строки 33–48

```
35 Перебор — for (FPackedStructDataChunk& PackedData : Chunks)
37   Если (PackedData.RawMemory && PackedData.NumElements > 0 && PackedData.OccupationMask.IsEmpty() == false)
39     Цикл — for (TBitArray<>::FConstIterator It(PackedData.OccupationMask); It; ++It)
41       Если (It.GetValue())
43         Вызывает Config.GetType()->DestroyStruct(PackedData.GetElement(It.GetIndex(), Config.GetElementSize()))
```

<a id="sym-1459553"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 50 · function

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::Add(const uint32 EntityIndex)
```

Границы Ctags · строки 50–65

```
52 Объявляет — const uint32 ChunkIndex = GetChunkIndex(EntityIndex);
53 Объявляет — const uint32 ElementIndex = GetElementIndex(EntityIndex);
55 Объявляет — FPackedStructDataChunk& PackedData = GetOrCreatePackedData(ChunkIndex);
56 Если (PackedData.HasElement(ElementIndex) == false)
58   Объявляет — uint8* Memory = PackedData.Add(ElementIndex, Config.GetElementSize());
59   Вызывает Config.GetType()->InitializeDefaultValue(Memory)
60   Операция — ++NumElements
61   Возвращает Memory
64 Возвращает PackedData.GetElementUnsafe(ElementIndex, Config.GetElementSize())
```

<a id="sym-1459554"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 67 · function

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::Add(const uint32 EntityIndex,TNotNull<const uint8 * > SourceData)
```

Границы Ctags · строки 67–72

```
69 Объявляет — TNotNull<uint8*> ElementPtr = Add(EntityIndex);
70 Вызывает Config.GetType()->CopyScriptStruct(ElementPtr, SourceData)
71 Возвращает ElementPtr
```

<a id="sym-1459555"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::AddMove

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 74 · function

```
TNotNull<uint8 * > UE::Mass::FSparseElementsStorage::FTypePool::AddMove(const uint32 EntityIndex,TNotNull<uint8 * > SourceData)
```

Границы Ctags · строки 74–81

```
76 Объявляет — TNotNull<uint8*> ElementPtr = Add(EntityIndex);
79 Вызывает Config.GetType()->MoveAssignScriptStruct(ElementPtr, SourceData)
80 Возвращает ElementPtr
```

<a id="sym-1459556"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Add_GetView

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 83 · function

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::Add_GetView(const uint32 EntityIndex)
```

Границы Ctags · строки 83–86

```
85 Возвращает { Config.GetType(), Add(EntityIndex) }
```

<a id="sym-1459557"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Remove

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 88 · function

```
bool UE::Mass::FSparseElementsStorage::FTypePool::Remove(const uint32 EntityIndex)
```

Границы Ctags · строки 88–104

```
90 Объявляет — const uint32 ChunkIndex = GetChunkIndex(EntityIndex);
91 Объявляет — const uint32 ElementIndex = GetElementIndex(EntityIndex);
93 Если (FPackedStructDataChunk* PackedData = GetPackedData(ChunkIndex))
95   Если (uint8* Memory = PackedData->Remove(ElementIndex, Config.GetElementSize()))
97     Вызывает Config.GetType()->DestroyStruct(Memory)
98     Вызывает FMemory::Memzero(Memory, Config.GetElementSize())
99     Операция — --NumElements
100     Возвращает true
103 Возвращает false
```

<a id="sym-1459558"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::Get

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 106 · function

```
FConstStructView UE::Mass::FSparseElementsStorage::FTypePool::Get(const uint32 EntityIndex) const
```

Границы Ctags · строки 106–109

```
108 Возвращает FConstStructView(const_cast<FTypePool*>(this)->GetMutable(EntityIndex))
```

<a id="sym-1459559"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetMutable

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 111 · function

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::GetMutable(const uint32 EntityIndex)
```

Границы Ctags · строки 111–122

```
113 Объявляет — const uint32 ChunkIndex = GetChunkIndex(EntityIndex);
114 Объявляет — const uint32 ElementIndex = GetElementIndex(EntityIndex);
116 Если (FPackedStructDataChunk* PackedData = GetPackedData(ChunkIndex))
118   Объявляет — uint8* Memory = PackedData->GetElement(ElementIndex, Config.GetElementSize());
119   Возвращает { Config.GetType(), Memory }
121 Возвращает {}
```

<a id="sym-1459560"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreateMutable

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 124 · function

```
FStructView UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreateMutable(const uint32 EntityIndex)
```

Границы Ctags · строки 124–133

```
126 Объявляет — const uint32 ChunkIndex = GetChunkIndex(EntityIndex);
127 Объявляет — const uint32 ElementIndex = GetElementIndex(EntityIndex);
129 Объявляет — FPackedStructDataChunk& PackedData = GetOrCreatePackedData(ChunkIndex);
131 Объявляет — uint8* Memory = PackedData.GetElement(ElementIndex, Config.GetElementSize());
132 Возвращает {Config.GetType(), Memory}
```

<a id="sym-1459561"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 135 · function

```
FSparseElementsStorage::FPackedStructDataChunk * UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData(const uint32 ChunkIndex)
```

Границы Ctags · строки 135–138

```
137 Возвращает Chunks.IsValidIndex(ChunkIndex) ? &Chunks[ChunkIndex] : nullptr
```

<a id="sym-1459562"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 140 · function

```
const FSparseElementsStorage::FPackedStructDataChunk * UE::Mass::FSparseElementsStorage::FTypePool::GetPackedData(const uint32 ChunkIndex) const
```

Границы Ctags · строки 140–143

```
142 Возвращает Chunks.IsValidIndex(ChunkIndex) ? &Chunks[ChunkIndex] : nullptr
```

<a id="sym-1459563"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreatePackedData

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 145 · function

```
FSparseElementsStorage::FPackedStructDataChunk & UE::Mass::FSparseElementsStorage::FTypePool::GetOrCreatePackedData(const uint32 ChunkIndex)
```

Границы Ctags · строки 145–160

```
147 Если (Chunks.IsValidIndex(ChunkIndex) == false)
149   Вызывает Chunks.AddDefaulted(ChunkIndex - Chunks.Num() + 1)
152 Объявляет — FPackedStructDataChunk& PackedData = Chunks[ChunkIndex];
154 Если (PackedData.IsInitialized() == false)
156   Вызывает PackedData.Init(Config.ElementsPerChunk, Config.GetElementSize())
159 Возвращает PackedData
```

<a id="sym-1459564"></a>

## UE::Mass::FSparseElementsStorage::FTypePool::GetDummyPool

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 162 · function

```
FSparseElementsStorage::FTypePool & UE::Mass::FSparseElementsStorage::FTypePool::GetDummyPool()
```

Границы Ctags · строки 162–166

```
164 Объявляет — static FTypePool DummyPool;
165 Возвращает DummyPool
```

<a id="sym-1459565"></a>

## UE::Mass::FSparseElementIterator::GetEntityHandle

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 171 · function

```
FMassEntityHandle UE::Mass::FSparseElementIterator::GetEntityHandle(const FMassEntityManager & EntityManager) const
```

AST · строки 171–174

```
173 Возвращает EntityManager.CreateEntityIndexHandle(GetEntityIndex())
```

<a id="sym-1459566"></a>

## UE::Mass::FSparseElementsStorage::Deinitialize

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 179 · function

```
void UE::Mass::FSparseElementsStorage::Deinitialize()
```

Передаёт управление TypePools.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает TypePools.Reset()
```

<a id="sym-1459567"></a>

## UE::Mass::FSparseElementsStorage::GetOrCreateTypePool

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 184 · function

```
FSparseElementsStorage::FTypePool & UE::Mass::FSparseElementsStorage::GetOrCreateTypePool(TNotNull<const UScriptStruct * > ElementType,const int32 InTypeIndex)
```

Границы Ctags · строки 184–194

```
186 Объявляет — const int32 TypeIndex = InTypeIndex == INDEX_NONE ? FMassElementBitSet::GetTypeIndex(ElementType) : InTypeIndex;
188 Если (TypePools.IsValidIndex(TypeIndex) == false)
190   Вызывает TypePools.EmplaceAt(TypeIndex, FTypeConfig(ElementType))
193 Возвращает TypePools[TypeIndex]
```

<a id="sym-1459568"></a>

## UE::Mass::FSparseElementsStorage::GetTypePool

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 196 · function

```
const FSparseElementsStorage::FTypePool * UE::Mass::FSparseElementsStorage::GetTypePool(TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 196–200

```
198 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
199 Возвращает TypePools.IsValidIndex(TypeIndex) ? &TypePools[TypeIndex] : nullptr
```

<a id="sym-1459569"></a>

## UE::Mass::FSparseElementsStorage::GetTypePool

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 202 · function

```
FSparseElementsStorage::FTypePool * UE::Mass::FSparseElementsStorage::GetTypePool(TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 202–206

```
204 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
205 Возвращает TypePools.IsValidIndex(TypeIndex) ? &TypePools[TypeIndex] : nullptr
```

<a id="sym-1459570"></a>

## UE::Mass::FSparseElementsStorage::AddElementToEntity

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 208 · function

```
FStructView UE::Mass::FSparseElementsStorage::AddElementToEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 208–214

```
210 Вызывает checkSlow(!UE::Mass::IsA<FMassTag>(ElementType))
211 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
212 Объявляет — FTypePool& TypePool = GetOrCreateTypePool(ElementType, TypeIndex);
213 Возвращает TypePool.Add_GetView(EntityHandle.Index)
```

<a id="sym-1459571"></a>

## UE::Mass::FSparseElementsStorage::RemoveElementFromEntity

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 216 · function

```
bool UE::Mass::FSparseElementsStorage::RemoveElementFromEntity(FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 216–220

```
218 Объявляет — FTypePool* TypePool = GetTypePool(ElementType);
219 Возвращает TypePool && TypePool->Remove(EntityHandle.Index)
```

<a id="sym-1459572"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 223 · function

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TContainer InEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements)
```

AST · строки 223–243

```
225 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
227 Объявляет — FTypePool& TypePool = GetOrCreateTypePool(ElementType, TypeIndex);
229 Если (OutAddedElements)
231   Перебор — for (const FMassEntityHandle& EntityHandle : InEntityHandles)
233     Вызывает OutAddedElements->Add(TypePool.Add_GetView(EntityHandle.Index))
236 Иначе
238   Перебор — for (const FMassEntityHandle& EntityHandle : InEntityHandles)
240     Вызывает TypePool.Add(EntityHandle.Index)
```

<a id="sym-1459573"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 245 · function

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TArray<FMassEntityHandle> & InOutEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements)
```

AST · строки 245–259

```
247 Если (!ensureMsgf(UE::Mass::IsA<FMassElement>(ElementType) && !UE::Mass::IsA<FMassTag>(ElementType) , TEXT("%hs: %s is not an element type"), __FUNCTION__, *ElementType->GetName()))
250   Завершает вызов без значения
252 Если (InOutEntityHandles.IsEmpty())
254   Завершает вызов без значения
257 Вызывает SanitizeEntityHandleArray(InOutEntityHandles)
258 Вызывает BatchAddElementToEntities<TArray<FMassEntityHandle>&>(InOutEntityHandles, ElementType, OutAddedElements)
```

<a id="sym-1459574"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementToEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 261 · function

```
void UE::Mass::FSparseElementsStorage::BatchAddElementToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,TNotNull<const UScriptStruct * > ElementType,TArray<FStructView> * OutAddedElements)
```

AST · строки 261–274

```
263 Если (!ensureMsgf(UE::Mass::IsA<FMassElement>(ElementType) && !UE::Mass::IsA<FMassTag>(ElementType) , TEXT("%hs: %s is not an element type"), __FUNCTION__, *ElementType->GetName()))
266   Завершает вызов без значения
268 Если (InEntityHandles.IsEmpty())
270   Завершает вызов без значения
273 Вызывает BatchAddElementToEntities<TArrayView<const FMassEntityHandle>>(InEntityHandles, ElementType, OutAddedElements)
```

<a id="sym-1459575"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 276 · function

```
void UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,const FStructArrayView & FragmentPayload)
```

AST · строки 276–288

```
278 Вызывает checkf(InEntityHandles.Num() == FragmentPayload.Num(), TEXT("%hs: Payload size is expected to match number of entity handles"), __FUNCTION__)
279 Объявляет — const UScriptStruct* ElementType = FragmentPayload.GetScriptStruct();
280 Вызывает CA_ASSUME(ElementType)
281 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
283 Объявляет — FTypePool& TypePool = GetOrCreateTypePool(ElementType, TypeIndex);
284 Цикл — for (int32 Index = 0; Index < InEntityHandles.Num(); ++Index)
286   Вызывает TypePool.Add(InEntityHandles[Index].Index, static_cast<uint8*>(FragmentPayload.GetDataAt(Index)))
```

<a id="sym-1459576"></a>

## UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 290 · function

```
void UE::Mass::FSparseElementsStorage::BatchAddElementInstancesToEntities(TArrayView<const FMassEntityHandle> InEntityHandles,const FConstStructView FragmentInstance)
```

AST · строки 290–302

```
292 Вызывает check(FragmentInstance.IsValid())
293 Объявляет — const UScriptStruct* ElementType = FragmentInstance.GetScriptStruct();
294 Вызывает CA_ASSUME(ElementType)
295 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
297 Объявляет — FTypePool& TypePool = GetOrCreateTypePool(ElementType, TypeIndex);
298 Цикл — for (int32 Index = 0; Index < InEntityHandles.Num(); ++Index)
300   Вызывает TypePool.Add(InEntityHandles[Index].Index, FragmentInstance.GetMemory())
```

<a id="sym-1459577"></a>

## UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 304 · function

```
int32 UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities(TArray<FMassEntityHandle> & InOutEntityHandles,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 304–308

```
306 Вызывает SanitizeEntityHandleArray(InOutEntityHandles)
307 Возвращает BatchRemoveElementFromEntities(MakeArrayView(InOutEntityHandles), ElementType)
```

<a id="sym-1459578"></a>

## UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 310 · function

```
int32 UE::Mass::FSparseElementsStorage::BatchRemoveElementFromEntities(TArrayView<const FMassEntityHandle> InEntityHandles,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 310–328

```
312 Если (InEntityHandles.IsEmpty())
314   Возвращает 0
317 Объявляет — int32 TotalRemoved = 0;
319 Если (FTypePool* TypePool = GetTypePool(ElementType))
322   Перебор — for (const FMassEntityHandle& EntityHandle : InEntityHandles)
324     Обновляет TotalRemoved операцией += с static_cast<int32>(TypePool->Remove(EntityHandle.Index))
327 Возвращает TotalRemoved
```

<a id="sym-1459579"></a>

## UE::Mass::FSparseElementsStorage::GetMutableElementDataForEntity

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 330 · function

```
FStructView UE::Mass::FSparseElementsStorage::GetMutableElementDataForEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType)
```

AST · строки 330–338

```
332 Вызывает checkSlow(!UE::Mass::IsA<FMassTag>(ElementType))
333 Если (FTypePool* TypePool = GetTypePool(ElementType))
335   Возвращает TypePool->GetMutable(EntityHandle.Index)
337 Возвращает {}
```

<a id="sym-1459580"></a>

## UE::Mass::FSparseElementsStorage::GetElementDataForEntity

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 340 · function

```
FConstStructView UE::Mass::FSparseElementsStorage::GetElementDataForEntity(const FMassEntityHandle EntityHandle,TNotNull<const UScriptStruct * > ElementType) const
```

AST · строки 340–348

```
342 Вызывает checkSlow(!UE::Mass::IsA<FMassTag>(ElementType))
343 Если (const FTypePool* TypePool = GetTypePool(ElementType))
345   Возвращает TypePool->Get(EntityHandle.Index)
347 Возвращает {}
```

<a id="sym-1459581"></a>

## UE::Mass::FSparseElementsStorage::RemoveEntity

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 350 · function

```
void UE::Mass::FSparseElementsStorage::RemoveEntity(FMassEntityHandle EntityHandle,const FMassElementBitSet & Elements)
```

AST · строки 350–359

```
352 Цикл — for (FMassElementBitSet::FIndexIterator It = Elements.GetIndexIterator(); It; ++It)
354   Если (TypePools.IsValidIndex(*It))
356     Вызывает TypePools[*It].Remove(EntityHandle.Index)
```

<a id="sym-1459582"></a>

## UE::Mass::FSparseElementsStorage::ConfigureType

Source/Runtime/MassEntity/Private/MassSparseElementsStorage.cpp, строка 361 · function

```
void UE::Mass::FSparseElementsStorage::ConfigureType(TNotNull<const UScriptStruct * > ElementType,FTypeConfig & Config)
```

AST · строки 361–370

```
363 Объявляет — const int32 TypeIndex = FMassElementBitSet::GetTypeIndex(ElementType);
365 Если (ensureMsgf(TypePools.IsValidIndex(TypeIndex) == false || TypePools[TypeIndex].GetNumElements() == 0 , TEXT("%hs: Configuring types after elements have been instantiated is not supported."), __FUNCTION__))
368   Вызывает TypePools.EmplaceAt(TypeIndex, Config)
```

<a id="sym-1459583"></a>

## UE::Mass::Private::ConvertToSubsystemClass

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 10 · function

```
TSubclassOf<T> UE::Mass::Private::ConvertToSubsystemClass(TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 10–13

```
12 Возвращает *(reinterpret_cast<TSubclassOf<T>*>(&SubsystemClass))
```

<a id="sym-1459584"></a>

## FMassSubsystemAccess::FMassSubsystemAccess

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 19 · function

```
FMassSubsystemAccess::FMassSubsystemAccess(FMassEntityManager * InEntityManager)
```

AST · строки 19–23

```
20 Инициализирует — : EntityManager(InEntityManager)
22 Вызывает Subsystems.AddZeroed(FMassExternalSubsystemBitSet::GetMaxNum())
```

<a id="sym-1459585"></a>

## FMassSubsystemAccess::FMassSubsystemAccess

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMassSubsystemAccess::FMassSubsystemAccess(UWorld * InWorld)
```

AST · строки 26–32

```
27 Инициализирует — : EntityManager(nullptr)
29 Вызывает ensureMsgf(InWorld == nullptr, TEXT("FMassSubsystemAccess(UWorld*) is deprecated and no longer functional. " "Use FMassSubsystemAccess(FMassEntityManager*) instead. Subsystem caching will not work."))
31 Вызывает Subsystems.AddZeroed(FMassExternalSubsystemBitSet::GetMaxNum())
```

<a id="sym-1459586"></a>

## FMassSubsystemAccess::GetWorld

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 35 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UWorld * FMassSubsystemAccess::GetWorld() const
```

AST · строки 35–38

```
37 Возвращает EntityManager ? EntityManager->GetWorld() : nullptr
```

<a id="sym-1459587"></a>

## FMassSubsystemAccess::FetchSubsystemInstance

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 40 · function

```
USubsystem * FMassSubsystemAccess::FetchSubsystemInstance(UWorld * World,TSubclassOf<USubsystem> SubsystemClass)
```

AST · строки 40–75

```
42 Вызывает QUICK_SCOPE_CYCLE_COUNTER(Mass_FetchSubsystemInstance)
44 Вызывает check(SubsystemClass)
45 Если (SubsystemClass->IsChildOf<UWorldSubsystem>())
47   Возвращает World ? World->GetSubsystemBase(UE::Mass::Private::ConvertToSubsystemClass<UWorldSubsystem>(SubsystemClass)) : nullptr
51 Если (SubsystemClass->IsChildOf<UEngineSubsystem>())
53   Возвращает GEngine->GetEngineSubsystemBase(UE::Mass::Private::ConvertToSubsystemClass<UEngineSubsystem>(SubsystemClass))
55 Если (SubsystemClass->IsChildOf<UGameInstanceSubsystem>())
57   Возвращает (World && World->GetGameInstance()) ? World->GetGameInstance()->GetSubsystemBase(UE::Mass::Private::ConvertToSubsystemClass<UGameInstanceSubsystem>(SubsystemClass)) : nullptr
61 Если (SubsystemClass->IsChildOf<ULocalPlayerSubsystem>())
63   Объявляет — const ULocalPlayer* LocalPlayer = World ? World->GetFirstLocalPlayerFromController() : nullptr;
64   Возвращает LocalPlayer ? LocalPlayer->GetSubsystemBase(UE::Mass::Private::ConvertToSubsystemClass<ULocalPlayerSubsystem>(SubsystemClass)) : nullptr
68 Ветка препроцессора — #if WITH_EDITOR
69   Если (SubsystemClass->IsChildOf<UEditorSubsystem>())
71     Возвращает GEditor->GetEditorSubsystemBase(UE::Mass::Private::ConvertToSubsystemClass<UEditorSubsystem>(SubsystemClass))
74 Возвращает nullptr
```

<a id="sym-1459588"></a>

## FMassSubsystemAccess::CacheSubsystemRequirements

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 77 · function

```
bool FMassSubsystemAccess::CacheSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

AST · строки 77–101

```
79 Объявляет — bool bResult = true;
81 Если (SubsystemRequirements.IsEmpty() == false)
83   Цикл — for (FMassExternalSubsystemBitSet::FIndexIterator It = SubsystemRequirements.GetRequiredConstSubsystems().GetIndexIterator(); It && bResult; ++It)
85     Записывает в bResult значение bResult && CacheSubsystem(*It)
88   Цикл — for (FMassExternalSubsystemBitSet::FIndexIterator It = SubsystemRequirements.GetRequiredMutableSubsystems().GetIndexIterator(); It && bResult; ++It)
90     Записывает в bResult значение bResult && CacheSubsystem(*It)
94 Если (bResult)
96   Записывает в ConstSubsystemsBitSet значение SubsystemRequirements.GetRequiredConstSubsystems()
97   Записывает в MutableSubsystemsBitSet значение SubsystemRequirements.GetRequiredMutableSubsystems()
100 Возвращает bResult
```

<a id="sym-1459589"></a>

## FMassSubsystemAccess::CacheSubsystem

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 103 · function

```
bool FMassSubsystemAccess::CacheSubsystem(const uint32 SystemIndex)
```

AST · строки 103–135

```
105 Если (UNLIKELY(Subsystems.IsValidIndex(SystemIndex) == false))
107   Вызывает Subsystems.AddZeroed(SystemIndex - Subsystems.Num() + 1)
110 Если (Subsystems[SystemIndex])
112   Возвращает true
115 Объявляет — const UClass* SubsystemClass = FMassExternalSubsystemBitSet::GetTypeAtIndex(SystemIndex);
116 Вызывает checkSlow(SubsystemClass)
118 Объявляет — TSubclassOf<USubsystem> SubsystemSubclass(const_cast<UClass*>(SubsystemClass));
119 Вызывает checkSlow(*SubsystemSubclass)
121 Если (SubsystemSubclass)
123   Объявляет — USubsystem* SystemInstance = FetchSubsystemInstance(GetWorld(), SubsystemSubclass);
124   Записывает в Subsystems[SystemIndex] значение SystemInstance
126   Если (SystemInstance == nullptr)
128     Вызывает UE::Mass::ErrorReporting::GetOutputDevice().Logf(TEXT("%s "), *SubsystemClass->GetName())
131   Возвращает SystemInstance != nullptr
134 Возвращает false
```

<a id="sym-1459590"></a>

## FMassSubsystemAccess::SetSubsystemRequirements

Source/Runtime/MassEntity/Private/MassSubsystemAccess.cpp, строка 137 · function

```
void FMassSubsystemAccess::SetSubsystemRequirements(const FMassSubsystemRequirements & SubsystemRequirements)
```

AST · строки 137–141

```
139 Записывает в ConstSubsystemsBitSet значение SubsystemRequirements.GetRequiredConstSubsystems()
140 Записывает в MutableSubsystemsBitSet значение SubsystemRequirements.GetRequiredMutableSubsystems()
```

<a id="sym-1459591"></a>

## UE::Mass::Subsystems::RegisterSubsystemType

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 15 · function

```
void UE::Mass::Subsystems::RegisterSubsystemType(TSharedRef<FMassEntityManager> EntityManager,TSubclassOf<USubsystem> SubsystemClass,FSubsystemTypeTraits && Traits)
```

AST · строки 15–18

```
17 Вызывает EntityManager->GetTypeManager().RegisterType(SubsystemClass, MoveTemp(Traits))
```

<a id="sym-1459592"></a>

## UE::Mass::Subsystems::RegisterSubsystemType

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 20 · function

```
void UE::Mass::Subsystems::RegisterSubsystemType(FSubsystemCollectionBase & Collection,TSubclassOf<USubsystem> SubsystemClass,FSubsystemTypeTraits && Traits)
```

AST · строки 20–26

```
22 Если (UMassEntitySubsystem* EntitySubsystem = Collection.InitializeDependency<UMassEntitySubsystem>())
24   Вызывает RegisterSubsystemType(EntitySubsystem->GetMutableEntityManager().AsShared(), SubsystemClass, MoveTemp(Traits))
```

<a id="sym-1459593"></a>

## UE::Mass::Private::HandleLateCreation

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 35 · function

```
void UE::Mass::Private::HandleLateCreation(UWorldSubsystem & MassWorldSubsystem,const UE::Mass::Subsystems::FInitializationState InitializationState)
```

AST · строки 35–50

```
38 Объявляет — UWorld* World = MassWorldSubsystem.GetWorld();
39 Если (World)
41   Если (World->IsInitialized() == true && InitializationState.bPostInitializeCalled == false)
43     Вызывает MassWorldSubsystem.PostInitialize()
45   Если (World->HasBegunPlay() == true && InitializationState.bOnWorldBeginPlayCalled == false)
47     Вызывает MassWorldSubsystem.OnWorldBeginPlay(*World)
```

<a id="sym-1459594"></a>

## UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 70 · function

```
bool UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed(UObject * Outer)
```

AST · строки 70–73

```
72 Возвращает UE::Mass::Private::bRuntimeSubsystemsEnabled
```

<a id="sym-1459595"></a>

## UMassSubsystemBase::ShouldCreateSubsystem

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 75 · function

```
bool UMassSubsystemBase::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 75–78

```
77 Возвращает UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed(Outer) && Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-1459596"></a>

## UMassSubsystemBase::Initialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 80 · function

```
void UMassSubsystemBase::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 80–96

```
82 Вызывает Super::Initialize(Collection)
85 Вызывает ensureMsgf(InitializationState.bInitializeCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
86 Записывает в InitializationState.bInitializeCalled значение true
91 Если (GetClass()->IsChildOf(UMassEntitySubsystem::StaticClass()) == false)
94   Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UMassSubsystemBase>())
```

<a id="sym-1459597"></a>

## UMassSubsystemBase::PostInitialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 98 · function

```
void UMassSubsystemBase::PostInitialize()
```

AST · строки 98–105

```
100 Вызывает Super::PostInitialize()
103 Вызывает ensureMsgf(InitializationState.bPostInitializeCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
104 Записывает в InitializationState.bPostInitializeCalled значение true
```

<a id="sym-1459598"></a>

## UMassSubsystemBase::Deinitialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 107 · function

```
void UMassSubsystemBase::Deinitialize()
```

AST · строки 107–112

```
109 Записывает в InitializationState значение UE::Mass::Subsystems::FInitializationState()
111 Вызывает Super::Deinitialize()
```

<a id="sym-1459599"></a>

## UMassSubsystemBase::OnWorldBeginPlay

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 114 · function

```
void UMassSubsystemBase::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 114–121

```
116 Вызывает Super::OnWorldBeginPlay(InWorld)
119 Вызывает ensureMsgf(InitializationState.bOnWorldBeginPlayCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
120 Записывает в InitializationState.bOnWorldBeginPlayCalled значение true
```

<a id="sym-1459600"></a>

## UMassSubsystemBase::HandleLateCreation

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 123 · function

```
void UMassSubsystemBase::HandleLateCreation()
```

Передаёт управление UE::Mass::Private::HandleLateCreation с аргументами *this, InitializationState. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает UE::Mass::Private::HandleLateCreation(*this, InitializationState)
```

<a id="sym-1459601"></a>

## UMassTickableSubsystemBase::ShouldCreateSubsystem

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 131 · function

```
bool UMassTickableSubsystemBase::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 131–134

```
133 Возвращает UMassSubsystemBase::AreRuntimeMassSubsystemsAllowed(Outer) && Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-1459602"></a>

## UMassTickableSubsystemBase::Initialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 136 · function

```
void UMassTickableSubsystemBase::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 136–146

```
138 Вызывает Super::Initialize(Collection)
141 Вызывает ensureMsgf(InitializationState.bInitializeCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
142 Записывает в InitializationState.bInitializeCalled значение true
145 Вызывает UE::Mass::Subsystems::RegisterSubsystemType(Collection, GetClass(), UE::Mass::FSubsystemTypeTraits::Make<UMassTickableSubsystemBase>())
```

<a id="sym-1459603"></a>

## UMassTickableSubsystemBase::PostInitialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 148 · function

```
void UMassTickableSubsystemBase::PostInitialize()
```

AST · строки 148–155

```
150 Вызывает Super::PostInitialize()
153 Вызывает ensureMsgf(InitializationState.bPostInitializeCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
154 Записывает в InitializationState.bPostInitializeCalled значение true
```

<a id="sym-1459604"></a>

## UMassTickableSubsystemBase::Deinitialize

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 157 · function

```
void UMassTickableSubsystemBase::Deinitialize()
```

AST · строки 157–162

```
159 Записывает в InitializationState значение UE::Mass::Subsystems::FInitializationState()
161 Вызывает Super::Deinitialize()
```

<a id="sym-1459605"></a>

## UMassTickableSubsystemBase::OnWorldBeginPlay

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 164 · function

```
void UMassTickableSubsystemBase::OnWorldBeginPlay(UWorld & InWorld)
```

AST · строки 164–171

```
166 Вызывает Super::OnWorldBeginPlay(InWorld)
169 Вызывает ensureMsgf(InitializationState.bOnWorldBeginPlayCalled == false, TEXT("%hs called multiple times"), __FUNCTION__)
170 Записывает в InitializationState.bOnWorldBeginPlayCalled значение true
```

<a id="sym-1459606"></a>

## UMassTickableSubsystemBase::HandleLateCreation

Source/Runtime/MassEntity/Private/MassSubsystemBase.cpp, строка 173 · function

```
void UMassTickableSubsystemBase::HandleLateCreation()
```

Передаёт управление UE::Mass::Private::HandleLateCreation с аргументами *this, InitializationState. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает UE::Mass::Private::HandleLateCreation(*this, InitializationState)
```

<a id="sym-1459607"></a>

## UE::Mass::Private::FStaticTypeRegistry::UE_MT_DECLARE_RW_ACCESS_DETECTOR

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 25 · prototype

```
UE::Mass::Private::FStaticTypeRegistry::UE_MT_DECLARE_RW_ACCESS_DETECTOR(MTAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1949)

<a id="sym-1459608"></a>

## UE::Mass::Private::GetStaticTypeRegistry

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 29 · function

```
FStaticTypeRegistry & UE::Mass::Private::GetStaticTypeRegistry()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FStaticTypeRegistry Registry;
32 Возвращает Registry
```

<a id="sym-1459609"></a>

## UE::Mass::Private::AddToStaticRegistry

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 35 · function

```
TObjectKey<const UStruct> UE::Mass::Private::AddToStaticRegistry(TNotNull<const UStruct * > InType,FTypeInfo && TypeInfo)
```

AST · строки 35–52

```
37 Объявляет — TObjectKey<const UStruct> TypeKey(InType);
39 Объявляет — FStaticTypeRegistry& Registry = GetStaticTypeRegistry();
40 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Registry.MTAccessDetector)
42 Объявляет — FStaticTypeEntry* Existing = Registry.Map.Find(TypeKey);
43 Если (Existing)
45   Операция — ++Existing->RefCount
47 Иначе
49   Вызывает Registry.Map.Add(TypeKey, FStaticTypeEntry{ MoveTemp(TypeInfo), 1 })
51 Возвращает TypeKey
```

<a id="sym-1459610"></a>

## UE::Mass::Private::UnregisterStaticTypeInternal

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 54 · function

```
void UE::Mass::Private::UnregisterStaticTypeInternal(TObjectKey<const UStruct> TypeKey)
```

AST · строки 54–64

```
56 Объявляет — FStaticTypeRegistry& Registry = GetStaticTypeRegistry();
57 Вызывает UE_MT_SCOPED_WRITE_ACCESS(Registry.MTAccessDetector)
59 Объявляет — FStaticTypeEntry* Entry = Registry.Map.Find(TypeKey);
60 Если (Entry && --Entry->RefCount <= 0)
62   Вызывает Registry.Map.Remove(TypeKey)
```

<a id="sym-1459611"></a>

## UE::Mass::FTypeHandle::FTypeHandle

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 70 · function

```
UE::Mass::FTypeHandle::FTypeHandle(TObjectKey<const UStruct> InTypeKey)
```

AST · строки 70–74

```
71 Инициализирует — : TypeKey(InTypeKey)
72 Пустое тело функции.
```

<a id="sym-1459612"></a>

## UE::Mass::FTypeManager::FTypeManager

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 81 · function

```
UE::Mass::FTypeManager::FTypeManager(FMassEntityManager & InEntityManager)
```

AST · строки 81–84

```
82 Инициализирует — : OuterEntityManager(InEntityManager)
83 Пустое тело функции.
```

<a id="sym-1459613"></a>

## UE::Mass::FTypeManager::RegisterBuiltInTypes

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 86 · function

```
void UE::Mass::FTypeManager::RegisterBuiltInTypes()
```

AST · строки 86–110

```
88 Если (!ensureMsgf(!bBuiltInTypesRegistered, TEXT("%hs: built-in types already registered!"), __FUNCTION__))
90   Завершает вызов без значения
95 Объявляет — UE::Mass::Private::FStaticTypeRegistry& Registry = UE::Mass::Private::GetStaticTypeRegistry();
96 Вызывает UE_MT_SCOPED_READ_ACCESS(Registry.MTAccessDetector)
98 Перебор — for (TPair<TObjectKey<const UStruct>, UE::Mass::Private::FStaticTypeEntry>& Pair : Registry.Map)
100   Объявляет — const UStruct* ResolvedType = Pair.Key.ResolveObjectPtr();
101   Если (ensureMsgf(ResolvedType, TEXT("Static type registration references a stale UStruct pointer")))
103     Объявляет — FTypeInfo TypeInfoCopy = Pair.Value.TypeInfo;
104     Вызывает RegisterTypeInternal(ResolvedType, MoveTemp(TypeInfoCopy))
108 Вызывает OnRegisterBuiltInTypes.Broadcast(*this)
109 Записывает в bBuiltInTypesRegistered значение true
```

<a id="sym-1459614"></a>

## UE::Mass::FTypeManager::RegisterTypeInternal

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 112 · function

```
FTypeHandle UE::Mass::FTypeManager::RegisterTypeInternal(TNotNull<const UStruct * > InType,FTypeInfo && TypeInfo)
```

AST · строки 112–148

```
114 Объявляет — FTypeHandle TypeHandle(InType);
115 Объявляет — FTypeInfo* ExistingData = TypeDataMap.Find(TypeHandle);
116 Если (LIKELY(ExistingData == nullptr))
118   Если (TypeInfo.Traits.IsType<FSubsystemTypeTraits>())
120     Вызывает SubsystemTypes.Add(TypeHandle)
123   Вызывает TypeDataMap.Add(TypeHandle, MoveTemp(TypeInfo))
125 Иначе
139   Объявляет — bool bWasSubsystem = ExistingData->Traits.IsType<FSubsystemTypeTraits>();
140   Объявляет — bool bIsSubsystem = TypeInfo.Traits.IsType<FSubsystemTypeTraits>();
141   Вызывает ensureAlways(bWasSubsystem == bIsSubsystem)
143   Вызывает UE_LOGF(LogMass, Verbose, "Re-registering type: %ls", *InType->GetName())
144   Записывает в *ExistingData значение MoveTemp(TypeInfo)
147 Возвращает TypeHandle
```

<a id="sym-1459615"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 150 · function

```
FTypeHandle UE::Mass::FTypeManager::RegisterType(TNotNull<const UStruct * > InType,FSubsystemTypeTraits && TypeTraits)
```

AST · строки 150–156

```
152 Объявляет — FTypeInfo TypeInfo;
153 Записывает в TypeInfo.TypeName значение InType->GetFName()
154 Вызывает TypeInfo.Traits.Set<FSubsystemTypeTraits>(MoveTemp(TypeTraits))
155 Возвращает RegisterTypeInternal(InType, MoveTemp(TypeInfo))
```

<a id="sym-1459616"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 158 · function

```
FTypeHandle UE::Mass::FTypeManager::RegisterType(TNotNull<const UStruct * > InType,FSharedFragmentTypeTraits && TypeTraits)
```

AST · строки 158–167

```
160 Вызывает testableCheckfReturn(UE::Mass::IsA<FMassSharedFragment>(InType), {} , TEXT("%s is not a valid shared fragment type"), *InType->GetName())
163 Объявляет — FTypeInfo TypeInfo;
164 Записывает в TypeInfo.TypeName значение InType->GetFName()
165 Вызывает TypeInfo.Traits.Set<FSharedFragmentTypeTraits>(MoveTemp(TypeTraits))
166 Возвращает RegisterTypeInternal(InType, MoveTemp(TypeInfo))
```

<a id="sym-1459617"></a>

## UE::Mass::FTypeManager::RegisterType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 169 · function

```
FTypeHandle UE::Mass::FTypeManager::RegisterType(FRelationTypeTraits && TypeTraits)
```

AST · строки 169–215

```
171 Объявляет — TNotNull<const UScriptStruct*> InType = TypeTraits.GetRelationTagType();
172 Вызывает testableCheckfReturn(UE::Mass::IsA<FMassRelation>(InType), return {} , TEXT("%s is not a valid relation type"), *InType->GetName())
175 Вызывает testableCheckfReturn(TypeTraits.RelationFragmentType->IsChildOf(FMassRelationFragment::StaticStruct()), return {} , TEXT("%s is not a valid TypeTraits.RelationFragmentType, needs to derive from FMassRelationFragment") , *TypeTraits.RelationFragmentType->GetName())
179 Если (TypeTraits.RelationName.IsNone())
181   Записывает в TypeTraits.RelationName значение InType->GetFName()
182   Вызывает TypeTraits.SetDebugInFix(TypeTraits.RelationName.ToString())
185 Объявляет — FTypeInfo* ExistingData = TypeDataMap.Find(FTypeHandle(InType));
187 Если (!testableEnsureMsgf(bBuiltInTypesRegistered == false || ExistingData == nullptr , TEXT("Modifying relationship after registration done is not supported")))
190   Возвращает {}
193 Объявляет — FTypeInfo TypeInfo;
194 Записывает в TypeInfo.TypeName значение InType->GetFName()
195 Если (TypeTraits.RegisteredGroupType.IsValid() == false)
197   Записывает в TypeTraits.RegisteredGroupType значение OuterEntityManager.FindOrAddArchetypeGroupType(TypeTraits.RelationName)
199 Вызывает TypeInfo.Traits.Set<FRelationTypeTraits>(MoveTemp(TypeTraits))
201 Объявляет — const FTypeHandle RegisteredTypeHandle = RegisterTypeInternal(InType, MoveTemp(TypeInfo));
202 Если (RegisteredTypeHandle.IsValid())
204   Если (bBuiltInTypesRegistered)
210     Вызывает OuterEntityManager.OnNewTypeRegistered(RegisteredTypeHandle)
214 Возвращает RegisteredTypeHandle
```

<a id="sym-1459618"></a>

## UE::Mass::FTypeManager::GetRelationTypeHandle

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 217 · function

```
FTypeHandle UE::Mass::FTypeManager::GetRelationTypeHandle(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

AST · строки 217–225

```
219 Объявляет — const bool bValidRelationshipType = UE::Mass::IsA<FMassRelation>(RelationOrElementType);
220 Вызывает ensureMsgf(bValidRelationshipType, TEXT("%s is not a valid relationship type"), *RelationOrElementType->GetName())
222 Возвращает UE::Mass::IsA<FMassRelation>(RelationOrElementType) ? FTypeHandle(RelationOrElementType) : FTypeHandle()
```

<a id="sym-1459619"></a>

## UE::Mass::FTypeManager::IsValidRelationType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 227 · function

```
bool UE::Mass::FTypeManager::IsValidRelationType(const TNotNull<const UScriptStruct * > RelationOrElementType) const
```

AST · строки 227–230

```
229 Возвращает UE::Mass::IsA<FMassRelation>(RelationOrElementType) && TypeDataMap.Contains(FTypeHandle(RelationOrElementType))
```

<a id="sym-1459620"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::~FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 235 · function

```
UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::~FStaticTypeRegistrationHandle()
```

Границы Ctags · строки 235–242

```
237 Если (IsValid())
239   Вызывает UE::Mass::Private::UnregisterStaticTypeInternal(this->RegisteredType)
240   Записывает в this->RegisteredType значение TObjectKey<const UStruct>()
```

<a id="sym-1459621"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 244 · function

```
UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::FStaticTypeRegistrationHandle(FStaticTypeRegistrationHandle && InOther)
```

Границы Ctags · строки 244–248

```
247 Записывает в InOther.RegisteredType значение TObjectKey<const UStruct>()
```

<a id="sym-1459622"></a>

## UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 250 · function

```
FTypeManager::FStaticTypeRegistrationHandle & UE::Mass::FTypeManager::FStaticTypeRegistrationHandle::operator =(FStaticTypeRegistrationHandle && InOther)
```

Границы Ctags · строки 250–262

```
252 Если (this != &InOther)
254   Если (IsValid())
256     Вызывает UE::Mass::Private::UnregisterStaticTypeInternal(this->RegisteredType)
258   Записывает в this->RegisteredType значение InOther.RegisteredType
259   Записывает в InOther.RegisteredType значение TObjectKey<const UStruct>()
261 Возвращает *this
```

<a id="sym-1459623"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 267 · function

```
FTypeManager::FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType(TNotNull<const UStruct * > InType,FSubsystemTypeTraits && TypeTraits)
```

AST · строки 267–276

```
269 Объявляет — FTypeInfo TypeInfo;
270 Записывает в TypeInfo.TypeName значение InType->GetFName()
271 Вызывает TypeInfo.Traits.Set<FSubsystemTypeTraits>(MoveTemp(TypeTraits))
273 Объявляет — FStaticTypeRegistrationHandle Handle;
274 Записывает в Handle.RegisteredType значение UE::Mass::Private::AddToStaticRegistry(InType, MoveTemp(TypeInfo))
275 Возвращает Handle
```

<a id="sym-1459624"></a>

## UE::Mass::FTypeManager::RegisterStaticType

Source/Runtime/MassEntity/Private/MassTypeManager.cpp, строка 278 · function

```
FTypeManager::FStaticTypeRegistrationHandle UE::Mass::FTypeManager::RegisterStaticType(TNotNull<const UStruct * > InType,FSharedFragmentTypeTraits && TypeTraits)
```

AST · строки 278–292

```
280 Если (!ensureMsgf(UE::Mass::IsA<FMassSharedFragment>(InType), TEXT("%s is not a valid shared fragment type"), *InType->GetName()))
282   Возвращает FStaticTypeRegistrationHandle()
285 Объявляет — FTypeInfo TypeInfo;
286 Записывает в TypeInfo.TypeName значение InType->GetFName()
287 Вызывает TypeInfo.Traits.Set<FSharedFragmentTypeTraits>(MoveTemp(TypeTraits))
289 Объявляет — FStaticTypeRegistrationHandle Handle;
290 Записывает в Handle.RegisteredType значение UE::Mass::Private::AddToStaticRegistry(InType, MoveTemp(TypeInfo))
291 Возвращает Handle
```

<a id="sym-1459625"></a>

## UE::Mass::Relations::FChildOfRelationTypeInitializer::FChildOfRelationTypeInitializer

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 19 · function

```
UE::Mass::Relations::FChildOfRelationTypeInitializer::FChildOfRelationTypeInitializer()
```

AST · строки 19–23

```
20 Инициализирует — : RegisterBuiltInTypesHandle(FTypeManager::OnRegisterBuiltInTypes.AddStatic(&FChildOfRelationTypeInitializer::RegisterType))
22 Записывает в UE::Mass::Relations::ChildOfHandle значение FTypeManager::MakeTypeHandle(FMassChildOfRelation::StaticStruct())
```

<a id="sym-1459626"></a>

## UE::Mass::Relations::FChildOfRelationTypeInitializer::~FChildOfRelationTypeInitializer

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 25 · function

```
UE::Mass::Relations::FChildOfRelationTypeInitializer::~FChildOfRelationTypeInitializer()
```

Передаёт управление FTypeManager::OnRegisterBuiltInTypes.Remove с аргументами RegisterBuiltInTypesHandle. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FTypeManager::OnRegisterBuiltInTypes.Remove(RegisterBuiltInTypesHandle)
```

<a id="sym-1459627"></a>

## UE::Mass::Relations::FChildOfRelationTypeInitializer::RegisterType

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 30 · function

```
void UE::Mass::Relations::FChildOfRelationTypeInitializer::RegisterType(FTypeManager & InOutTypeManager)
```

AST · строки 30–49

```
32 Объявляет — FRelationTypeTraits ChildOfRelation(FMassChildOfRelation::StaticStruct());
33 Записывает в ChildOfRelation.RoleTraits[static_cast<int32>(ERelationRole::Object)].bExclusive значение true
34 Записывает в ChildOfRelation.RoleTraits[static_cast<int32>(ERelationRole::Object)].DestructionPolicy значение ERemovalPolicy::Destroy
36 Записывает в ChildOfRelation.RoleTraits[static_cast<int32>(ERelationRole::Subject)].bExclusive значение false
37 Записывает в ChildOfRelation.RoleTraits[static_cast<int32>(ERelationRole::Subject)].DestructionPolicy значение ERemovalPolicy::CleanUp
39 Записывает в ChildOfRelation.RoleTraits[static_cast<int32>(ERelationRole::Subject)].Element значение FMassChildOfFragment::StaticStruct()
41 Записывает в ChildOfRelation.bHierarchical значение true
42 Записывает в ChildOfRelation.RelationName значение TEXT("ChildOf")
44 Записывает в ChildOfRelation.RegisteredGroupType значение InOutTypeManager.GetEntityManager().FindOrAddArchetypeGroupType(ChildOfRelation.RelationName)
46 Записывает в ChildOfRelation.RelationEntityCreationObserverClass значение UMassChildOfRelationEntityCreation::StaticClass()
48 Вызывает InOutTypeManager.RegisterType(MoveTemp(ChildOfRelation))
```

<a id="sym-1459628"></a>

## UE::Mass::Relations::RegisterChildOfRelation

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 54 · function

```
void UE::Mass::Relations::RegisterChildOfRelation()
```

AST · строки 54–57

```
56 Объявляет — static FChildOfRelationTypeInitializer BuildInRelationHandlesInitializer;
```

<a id="sym-1459629"></a>

## UMassChildOfRelationEntityCreation::Execute

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 64 · function

```
void UMassChildOfRelationEntityCreation::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 64–101

```
66 Операция — struct FRelationInstanceRegistration { FMassEntityHandle ChildHandle; FMassEntityHandle ParentHandle; FMassEntityHandle RelationEntityHandle; }
73 Объявляет — TArray<FRelationInstanceRegistration> RelationInstances;
74 Вызывает EntityQuery.ForEachEntityChunk(Context, [&RelationInstances, ObservedType = GetSingleObservedTypeChecked()](FMassExecutionContext& ExecutionContext) { TConstArrayView<FMassRelationFragment> RelationFragments = ExecutionContext.GetFragmentView<FMassRelationFragment>(ObservedType); for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt) { RelationInstances.Add({ RelationFragments[EntityIt].Subject , RelationFragments[EntityIt].Object , ExecutionContext.GetEntity(EntityIt) }); } })
89 Перебор — for (const FRelationInstanceRegistration& RelationInstance : RelationInstances)
94   Объявляет — FStructView FragmentView = EntityManager.GetFragmentDataStruct(RelationInstance.ChildHandle, FMassChildOfFragment::StaticStruct());
95   Объявляет — FMassChildOfFragment* ChildOfFragment = FragmentView.GetPtr<FMassChildOfFragment>();
96   Если (ensure(ChildOfFragment))
98     Записывает в ChildOfFragment->Parent значение RelationInstance.ParentHandle
```

<a id="sym-1459630"></a>

## UMassChildOfRelationEntityCreation::Execute::__anonfff700a00102

Source/Runtime/MassEntity/Private/Relations/MassChildOf.cpp, строка 75 · function

```
UMassChildOfRelationEntityCreation::Execute::__anonfff700a00102(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 75–85

```
74 Захват лямбды — [&RelationInstances, ObservedType = GetSingleObservedTypeChecked()]
76 Объявляет — TConstArrayView<FMassRelationFragment> RelationFragments = ExecutionContext.GetFragmentView<FMassRelationFragment>(ObservedType);
77 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = ExecutionContext.CreateEntityIterator(); EntityIt; ++EntityIt)
79   Вызывает RelationInstances.Add({ RelationFragments[EntityIt].Subject , RelationFragments[EntityIt].Object , ExecutionContext.GetEntity(EntityIt) })
```

<a id="sym-1459631"></a>

## UE::Mass::Command::FGroupEntities::FGroupEntities

Source/Runtime/MassEntity/Public/MassArchetypeGroupCommands.h, строка 26 · function

```
UE::Mass::Command::FGroupEntities::FGroupEntities()
```

AST · строки 26–28

```
27 Инициализирует — : Super(EMassCommandOperationType::ChangeComposition DEBUG_NAME("GroupEntities"))
28 Пустое тело функции.
```

<a id="sym-1459632"></a>

## UE::Mass::Command::FGroupEntities::Add

Source/Runtime/MassEntity/Public/MassArchetypeGroupCommands.h, строка 30 · function

```
void UE::Mass::Command::FGroupEntities::Add(FArchetypeGroupHandle GroupHandle,TArray<FMassEntityHandle> && Entities)
```

AST · строки 30–33

```
32 Вызывает Groups.FindOrAdd(GroupHandle).Append(MoveTemp(Entities))
```

<a id="sym-1459633"></a>

## UE::Mass::Command::FGroupEntities::Run

Source/Runtime/MassEntity/Public/MassArchetypeGroupCommands.h, строка 36 · function

```
void UE::Mass::Command::FGroupEntities::Run(FMassEntityManager & EntityManager)
```

AST · строки 36–48

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandGroupEntities_Execute)
39 Перебор — for (auto Group : Groups)
41   Объявляет — TArray<FMassArchetypeEntityCollection> CollectionsAtLevel;
42   Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, Group.Value , FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates , CollectionsAtLevel)
46   Вызывает EntityManager.BatchGroupEntities(Group.Key, CollectionsAtLevel)
```

<a id="sym-1459634"></a>

## FMassArchetypeHandle::FMassArchetypeHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 42 · prototype

```
FMassArchetypeHandle::FMassArchetypeHandle()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459635"></a>

## FMassArchetypeHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 43 · prototype

```
bool FMassArchetypeHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459711)

<a id="sym-1459636"></a>

## FMassArchetypeHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 45 · prototype

```
bool FMassArchetypeHandle::operator ==(const FMassArchetypeHandle & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459712)

<a id="sym-1459637"></a>

## FMassArchetypeHandle::operator !=

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 46 · prototype

```
bool FMassArchetypeHandle::operator !=(const FMassArchetypeHandle & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459713)

<a id="sym-1459638"></a>

## FMassArchetypeHandle::Reset

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 50 · prototype

```
void FMassArchetypeHandle::Reset()
```

[Разбор связанной реализации](symbols-1460.md#sym-1459714)

<a id="sym-1459639"></a>

## FMassArchetypeHandle::GetCompositionBitSetChecked

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 55 · prototype

```
const FMassElementBitSet & FMassArchetypeHandle::GetCompositionBitSetChecked() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458509)

Комментарий исходника

```
Returns the composition bitset for the archetype, asserts if archetype is invalid
```

<a id="sym-1459640"></a>

## FMassArchetypeHandle::FMassArchetypeHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 58 · prototype

```
FMassArchetypeHandle::FMassArchetypeHandle(const TSharedPtr<FMassArchetypeData> & InDataPtr)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459715)

<a id="sym-1459641"></a>

## FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 69 · prototype

```
FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459642"></a>

## FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 70 · prototype

```
FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle(const FMassArchetypeHandle & InHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458510)

<a id="sym-1459643"></a>

## FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 71 · prototype

```
FMassArchetypeVersionedHandle::FMassArchetypeVersionedHandle(FMassArchetypeHandle && InHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458511)

<a id="sym-1459644"></a>

## FMassArchetypeVersionedHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 73 · prototype

```
bool FMassArchetypeVersionedHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459707)

<a id="sym-1459645"></a>

## FMassArchetypeVersionedHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 74 · prototype

```
bool FMassArchetypeVersionedHandle::operator ==(const FMassArchetypeVersionedHandle & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459708)

<a id="sym-1459646"></a>

## FMassArchetypeVersionedHandle::operator !=

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 75 · prototype

```
bool FMassArchetypeVersionedHandle::operator !=(const FMassArchetypeVersionedHandle & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459709)

<a id="sym-1459647"></a>

## FMassArchetypeVersionedHandle::IsUpToDate

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 76 · prototype

```
bool FMassArchetypeVersionedHandle::IsUpToDate() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458512)

<a id="sym-1459648"></a>

## FMassArchetypeVersionedHandle::operator FMassArchetypeHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 78 · prototype

```
FMassArchetypeVersionedHandle::operator FMassArchetypeHandle() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459710)

<a id="sym-1459649"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::FArchetypeEntityRange

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 116 · prototype

```
FMassArchetypeEntityCollection::FArchetypeEntityRange::FArchetypeEntityRange()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459650"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::FArchetypeEntityRange

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 117 · function

```
FMassArchetypeEntityCollection::FArchetypeEntityRange::FArchetypeEntityRange(const int32 InChunkIndex,const int32 InSubchunkStart=0,const int32 InLength=0)
```

AST · строки 117–120

```
118 Инициализирует — : ChunkIndex(InChunkIndex), SubchunkStart(InSubchunkStart), Length(InLength)
119 Пустое тело функции.
```

<a id="sym-1459651"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::IsSet

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 122 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::IsSet() const
```

AST · строки 122–125

```
124 Возвращает ChunkIndex != INDEX_NONE && SubchunkStart >= 0
```

<a id="sym-1459652"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::IsAdjacentAfter

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 128 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::IsAdjacentAfter(const FArchetypeEntityRange & Other) const
```

AST · строки 128–131

```
130 Возвращает ChunkIndex == Other.ChunkIndex && SubchunkStart + Length == Other.SubchunkStart
```

<a id="sym-1459653"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::IsOverlapping

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 133 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::IsOverlapping(const FArchetypeEntityRange & Other) const
```

AST · строки 133–141

```
135 Возвращает ChunkIndex == Other.ChunkIndex && (*this < Other // note that Length == 0 means "all the entities starting from SubchunkStart ? (SubchunkStart + Length > Other.SubchunkStart || Length == 0) : (Other.SubchunkStart + Other.Length > SubchunkStart || Other.Length == 0) )
```

<a id="sym-1459654"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 143 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::operator ==(const FArchetypeEntityRange & Other) const
```

AST · строки 143–146

```
145 Возвращает ChunkIndex == Other.ChunkIndex && SubchunkStart == Other.SubchunkStart && Length == Other.Length
```

<a id="sym-1459655"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::operator !=

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 147 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::operator !=(const FArchetypeEntityRange & Other) const
```

AST · строки 147–150

```
149 Возвращает !(*this == Other)
```

<a id="sym-1459656"></a>

## FMassArchetypeEntityCollection::FArchetypeEntityRange::operator <

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 152 · function

```
bool FMassArchetypeEntityCollection::FArchetypeEntityRange::operator <(const FArchetypeEntityRange & Other) const
```

AST · строки 152–159

```
154 Возвращает (ChunkIndex != Other.ChunkIndex) ? ChunkIndex < Other.ChunkIndex : (SubchunkStart != Other.SubchunkStart ? SubchunkStart < Other.SubchunkStart : Length < Other.Length)
```

<a id="sym-1459657"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 185 · prototype

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459658"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 186 · prototype

```
UE_API FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetype,TConstArrayView<FMassEntityHandle> InEntities,EDuplicatesHandling DuplicatesHandling)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458514)

<a id="sym-1459659"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 188 · prototype

```
UE_API FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetype,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458515)

Комментарий исходника

```
optimized, special case for a single-entity
```

<a id="sym-1459660"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 189 · prototype

```
UE_API FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(FMassArchetypeHandle && InArchetype,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458516)

<a id="sym-1459661"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 190 · prototype

```
UE_API FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetypeHandle,const EInitializationType Initialization=EInitializationType::GatherAll)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458518)

<a id="sym-1459662"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 191 · prototype

```
UE_API FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(TSharedPtr<FMassArchetypeData> & InArchetype,const EInitializationType Initialization=EInitializationType::GatherAll)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458519)

<a id="sym-1459663"></a>

## FMassArchetypeEntityCollection::FMassArchetypeEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 192 · function

```
FMassArchetypeEntityCollection::FMassArchetypeEntityCollection(const FMassArchetypeHandle & InArchetypeHandle,FEntityRangeArray && InEntityRanges)
```

AST · строки 192–195

```
193 Инициализирует — : Ranges(Forward<FEntityRangeArray>(InEntityRanges)) , Archetype(InArchetypeHandle)
195 Пустое тело функции.
```

<a id="sym-1459664"></a>

## FMassArchetypeEntityCollection::GetRanges

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 197 · prototype

```
FConstEntityRangeArrayView FMassArchetypeEntityCollection::GetRanges() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459716)

<a id="sym-1459665"></a>

## FMassArchetypeEntityCollection::GetArchetype

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 198 · prototype

```
FMassArchetypeHandle FMassArchetypeEntityCollection::GetArchetype() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459717)

<a id="sym-1459666"></a>

## FMassArchetypeEntityCollection::IsEmpty

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 199 · prototype

```
bool FMassArchetypeEntityCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459718)

<a id="sym-1459667"></a>

## FMassArchetypeEntityCollection::IsUpToDate

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 200 · prototype

```
bool FMassArchetypeEntityCollection::IsUpToDate() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459719)

<a id="sym-1459668"></a>

## FMassArchetypeEntityCollection::IsSet

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 203 · prototype

```
bool FMassArchetypeEntityCollection::IsSet() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459720)

<a id="sym-1459669"></a>

## FMassArchetypeEntityCollection::Reset

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 205 · function

```
void FMassArchetypeEntityCollection::Reset()
```

AST · строки 205–209

```
207 Записывает в Archetype значение FMassArchetypeVersionedHandle()
208 Вызывает Ranges.Reset()
```

<a id="sym-1459670"></a>

## FMassArchetypeEntityCollection::IsSame

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 212 · prototype

```
UE_API bool FMassArchetypeEntityCollection::IsSame(const FMassArchetypeEntityCollection & Other) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458521)

Комментарий исходника

```
The comparison function that checks if Other is identical to this. Intended for diagnostics/debugging.
```

<a id="sym-1459671"></a>

## FMassArchetypeEntityCollection::IsSameArchetype

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 213 · prototype

```
bool FMassArchetypeEntityCollection::IsSameArchetype(const FMassArchetypeEntityCollection & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459721)

<a id="sym-1459672"></a>

## FMassArchetypeEntityCollection::Append

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 224 · prototype

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> void FMassArchetypeEntityCollection::Append(T && Other)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459722)

<a id="sym-1459673"></a>

## FMassArchetypeEntityCollection::ExportEntityHandles

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 231 · prototype

```
UE_API bool FMassArchetypeEntityCollection::ExportEntityHandles(TArray<FMassEntityHandle> & InOutHandles) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458522)

Комментарий исходника

```
Converts stored entity ranges to FMassEntityHandles and appends them to InOutHandles.
Note that the operation is only supported for already created entities (i.e. not "reserved")
@return whether any entity handles have been actually exported
```

<a id="sym-1459674"></a>

## FMassArchetypeEntityCollection::DoesContainOverlappingRanges

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 233 · prototype

```
UE_API bool FMassArchetypeEntityCollection::DoesContainOverlappingRanges(FConstEntityRangeArrayView Ranges)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458523)

<a id="sym-1459675"></a>

## FMassArchetypeEntityCollection::DebugCountEntities

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 236 · prototype

```
UE_API int32 FMassArchetypeEntityCollection::DebugCountEntities() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458524)

<a id="sym-1459676"></a>

## FMassArchetypeEntityCollection::BuildEntityRanges

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 241 · prototype

```
UE_API void FMassArchetypeEntityCollection::BuildEntityRanges(TStridedView<const int32> TrueIndices)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458517)

<a id="sym-1459677"></a>

## FMassArchetypeEntityCollection::CreateRangeForEntity

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 242 · prototype

```
UE_API FArchetypeEntityRange FMassArchetypeEntityCollection::CreateRangeForEntity(const FMassArchetypeHandle & InArchetype,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458513)

<a id="sym-1459678"></a>

## FMassArchetypeEntityCollection::GatherChunksFromArchetype

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 245 · prototype

```
void FMassArchetypeEntityCollection::GatherChunksFromArchetype()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458520)

<a id="sym-1459679"></a>

## FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 250 · function

```
FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload(const FMassArchetypeEntityCollection & InEntityCollection)
```

AST · строки 250–253

```
251 Инициализирует — : Entities(InEntityCollection)
252 Пустое тело функции.
```

<a id="sym-1459680"></a>

## FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 255 · function

```
FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload(FMassArchetypeEntityCollection && InEntityCollection)
```

AST · строки 255–258

```
256 Инициализирует — : Entities(MoveTempIfPossible(InEntityCollection))
257 Пустое тело функции.
```

<a id="sym-1459681"></a>

## FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 260 · prototype

```
UE_API void FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(const FMassEntityManager & EntityManager,const TConstArrayView<FMassEntityHandle> Entities,const FMassArchetypeEntityCollection::EDuplicatesHandling DuplicatesHandling,FMassGenericPayloadView Payload,TArray<FMassArchetypeEntityCollectionWithPayload> & OutEntityCollections)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458525)

<a id="sym-1459682"></a>

## FMassArchetypeEntityCollectionWithPayload::GetEntityCollection

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 264 · function

```
const FMassArchetypeEntityCollection & FMassArchetypeEntityCollectionWithPayload::GetEntityCollection() const
```

Границы Ctags · строки 264–267

```
266 Возвращает Entities
```

<a id="sym-1459683"></a>

## FMassArchetypeEntityCollectionWithPayload::GetPayload

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 268 · function

```
const FMassGenericPayloadViewSlice & FMassArchetypeEntityCollectionWithPayload::GetPayload() const
```

Границы Ctags · строки 268–271

```
270 Возвращает PayloadSlice
```

<a id="sym-1459684"></a>

## FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 274 · prototype

```
FMassArchetypeEntityCollectionWithPayload::FMassArchetypeEntityCollectionWithPayload(const FMassArchetypeHandle & InArchetype,TStridedView<const int32> TrueIndices,FMassGenericPayloadViewSlice && Payload)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458532)

<a id="sym-1459685"></a>

## FMassArchetypeChunkIterator::FMassArchetypeChunkIterator

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 294 · function

```
FMassArchetypeChunkIterator::FMassArchetypeChunkIterator(const FMassArchetypeEntityCollection::FConstEntityRangeArrayView & InEntityRanges)
```

AST · строки 294–297

```
295 Инициализирует — : EntityRanges(InEntityRanges), CurrentChunkIndex(0)
296 Пустое тело функции.
```

<a id="sym-1459686"></a>

## FMassArchetypeChunkIterator::operator bool

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 299 · function

```
FMassArchetypeChunkIterator::operator bool() const
```

Границы Ctags · строки 299–302

```
301 Возвращает EntityRanges.IsValidIndex(CurrentChunkIndex) && EntityRanges[CurrentChunkIndex].IsSet()
```

<a id="sym-1459687"></a>

## FMassArchetypeChunkIterator::operator ++

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 303 · function

```
FMassArchetypeChunkIterator & FMassArchetypeChunkIterator::operator ++()
```

Границы Ctags · строки 303–307

```
305 Операция — ++CurrentChunkIndex
306 Возвращает *this
```

<a id="sym-1459688"></a>

## FMassArchetypeChunkIterator::operator ->

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 309 · function

```
const FMassArchetypeEntityCollection::FArchetypeEntityRange * FMassArchetypeChunkIterator::operator ->() const
```

AST · строки 309–313

```
311 Вызывает check(bool(*this))
312 Возвращает &EntityRanges[CurrentChunkIndex]
```

<a id="sym-1459689"></a>

## FMassArchetypeChunkIterator::operator *

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 314 · function

```
const FMassArchetypeEntityCollection::FArchetypeEntityRange & FMassArchetypeChunkIterator::operator *() const
```

Границы Ctags · строки 314–318

```
316 Вызывает check(bool(*this))
317 Возвращает EntityRanges[CurrentChunkIndex]
```

<a id="sym-1459690"></a>

## FMassRawEntityInChunkData::FMassRawEntityInChunkData

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 326 · prototype

```
FMassRawEntityInChunkData::FMassRawEntityInChunkData()
```

Явное объявление · строки 326–326

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459691"></a>

## FMassRawEntityInChunkData::FMassRawEntityInChunkData

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 327 · prototype

```
FMassRawEntityInChunkData::FMassRawEntityInChunkData(uint8 * InChunkRawMemory,const int32 InIndexWithinChunk)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459723)

<a id="sym-1459692"></a>

## FMassRawEntityInChunkData::IsSet

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 329 · prototype

```
bool FMassRawEntityInChunkData::IsSet() const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459724)

<a id="sym-1459693"></a>

## FMassRawEntityInChunkData::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 330 · prototype

```
bool FMassRawEntityInChunkData::operator ==(const FMassRawEntityInChunkData & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459725)

<a id="sym-1459694"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 345 · prototype

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459695"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 346 · prototype

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(FMassEntityInChunkDataHandle &&)
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459696"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 347 · prototype

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(const FMassEntityInChunkDataHandle &)
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459697"></a>

## FMassEntityInChunkDataHandle::operator =

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 348 · prototype

```
FMassEntityInChunkDataHandle & FMassEntityInChunkDataHandle::operator =(const FMassEntityInChunkDataHandle &)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459726)

<a id="sym-1459698"></a>

## FMassEntityInChunkDataHandle::operator =

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 349 · prototype

```
FMassEntityInChunkDataHandle & FMassEntityInChunkDataHandle::operator =(FMassEntityInChunkDataHandle &&)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459727)

<a id="sym-1459699"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 350 · prototype

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(uint8 * InChunkRawMemory,const int32 InIndexWithinChunk,const int32 InChunkIndex,const int32 InChunkSerialNumber)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459728)

<a id="sym-1459700"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 351 · prototype

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(const FMassEntityInChunkDataHandle & Source,const int32 InIndexWithinChunk)
```

[Разбор связанной реализации](symbols-1460.md#sym-1459729)

<a id="sym-1459701"></a>

## FMassEntityInChunkDataHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 353 · prototype

```
bool FMassEntityInChunkDataHandle::IsValid(const FMassArchetypeData * ArchetypeData) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458533)

<a id="sym-1459702"></a>

## FMassEntityInChunkDataHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 354 · prototype

```
bool FMassEntityInChunkDataHandle::IsValid(const FMassArchetypeHandle & ArchetypeHandle) const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458534)

<a id="sym-1459703"></a>

## FMassEntityInChunkDataHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 355 · prototype

```
bool FMassEntityInChunkDataHandle::operator ==(const FMassEntityInChunkDataHandle & Other) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459730)

<a id="sym-1459704"></a>

## FMassEntityInChunkDataHandle::GetAbsoluteIndex

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 357 · prototype

```
int32 FMassEntityInChunkDataHandle::GetAbsoluteIndex(const int32 NumEntitiesPerChunk) const
```

[Разбор связанной реализации](symbols-1460.md#sym-1459731)

<a id="sym-1459705"></a>

## FMassQueryRequirementIndicesMapping::FMassQueryRequirementIndicesMapping

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 370 · prototype

```
FMassQueryRequirementIndicesMapping::FMassQueryRequirementIndicesMapping()
```

Явное объявление · строки 370–370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459706"></a>

## FMassQueryRequirementIndicesMapping::IsEmpty

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 376 · function

```
bool FMassQueryRequirementIndicesMapping::IsEmpty() const
```

AST · строки 376–379

```
378 Возвращает EntityFragments.Num() == 0 || ChunkFragments.Num() == 0
```

<a id="sym-1459707"></a>

## FMassArchetypeVersionedHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 397 · function

```
bool FMassArchetypeVersionedHandle::IsValid() const
```

Возвращает результат ArchetypeHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает ArchetypeHandle.IsValid()
```

<a id="sym-1459708"></a>

## FMassArchetypeVersionedHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 402 · function

```
bool FMassArchetypeVersionedHandle::operator ==(const FMassArchetypeVersionedHandle & Other) const
```

AST · строки 402–405

```
404 Возвращает ArchetypeHandle == Other.ArchetypeHandle && HandleVersion == Other.HandleVersion
```

<a id="sym-1459709"></a>

## FMassArchetypeVersionedHandle::operator !=

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 407 · function

```
bool FMassArchetypeVersionedHandle::operator !=(const FMassArchetypeVersionedHandle & Other) const
```

AST · строки 407–410

```
409 Возвращает !(*this == Other)
```

<a id="sym-1459710"></a>

## FMassArchetypeVersionedHandle::operator FMassArchetypeHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 412 · function

```
FMassArchetypeVersionedHandle::operator FMassArchetypeHandle() const
```

Границы Ctags · строки 412–415

```
414 Возвращает ArchetypeHandle
```

<a id="sym-1459711"></a>

## FMassArchetypeHandle::IsValid

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 417 · function

```
bool FMassArchetypeHandle::IsValid() const
```

Возвращает результат DataPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает DataPtr.IsValid()
```

<a id="sym-1459712"></a>

## FMassArchetypeHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 422 · function

```
bool FMassArchetypeHandle::operator ==(const FMassArchetypeHandle & Other) const
```

Результат определяет оператор == для левого операнда DataPtr и правого операнда Other.DataPtr.

AST · строки 422–425

```
424 Возвращает DataPtr == Other.DataPtr
```

<a id="sym-1459713"></a>

## FMassArchetypeHandle::operator !=

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 427 · function

```
bool FMassArchetypeHandle::operator !=(const FMassArchetypeHandle & Other) const
```

Результат определяет оператор != для левого операнда DataPtr и правого операнда Other.DataPtr.

AST · строки 427–430

```
429 Возвращает DataPtr != Other.DataPtr
```

<a id="sym-1459714"></a>

## FMassArchetypeHandle::Reset

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 432 · function

```
void FMassArchetypeHandle::Reset()
```

Передаёт управление DataPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает DataPtr.Reset()
```

<a id="sym-1459715"></a>

## FMassArchetypeHandle::FMassArchetypeHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 437 · function

```
FMassArchetypeHandle::FMassArchetypeHandle(const TSharedPtr<FMassArchetypeData> & InDataPtr)
```

AST · строки 437–441

```
438 Инициализирует — : DataPtr(InDataPtr)
439 Пустое тело функции.
```

<a id="sym-1459716"></a>

## FMassArchetypeEntityCollection::GetRanges

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 443 · function

```
FMassArchetypeEntityCollection::FConstEntityRangeArrayView FMassArchetypeEntityCollection::GetRanges() const
```

AST · строки 443–446

```
445 Возвращает Ranges
```

<a id="sym-1459717"></a>

## FMassArchetypeEntityCollection::GetArchetype

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 448 · function

```
FMassArchetypeHandle FMassArchetypeEntityCollection::GetArchetype() const
```

AST · строки 448–451

```
450 Возвращает Archetype
```

<a id="sym-1459718"></a>

## FMassArchetypeEntityCollection::IsEmpty

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 453 · function

```
bool FMassArchetypeEntityCollection::IsEmpty() const
```

AST · строки 453–456

```
455 Возвращает Ranges.Num() == 0 && Archetype.IsValid() == false
```

<a id="sym-1459719"></a>

## FMassArchetypeEntityCollection::IsUpToDate

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 458 · function

```
bool FMassArchetypeEntityCollection::IsUpToDate() const
```

AST · строки 458–461

```
460 Возвращает IsEmpty() || Archetype.IsUpToDate()
```

<a id="sym-1459720"></a>

## FMassArchetypeEntityCollection::IsSet

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 463 · function

```
bool FMassArchetypeEntityCollection::IsSet() const
```

AST · строки 463–466

```
465 Возвращает !IsEmpty()
```

<a id="sym-1459721"></a>

## FMassArchetypeEntityCollection::IsSameArchetype

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 468 · function

```
bool FMassArchetypeEntityCollection::IsSameArchetype(const FMassArchetypeEntityCollection & Other) const
```

Результат определяет оператор == для левого операнда Archetype и правого операнда Other.Archetype.

AST · строки 468–471

```
470 Возвращает Archetype == Other.Archetype
```

<a id="sym-1459722"></a>

## FMassArchetypeEntityCollection::Append

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 475 · function

```
requires std::is_same_v<typename TDecay<T>::Type,FMassArchetypeEntityCollection> void FMassArchetypeEntityCollection::Append(T && Other)
```

AST · строки 475–488

```
477 Объявляет — const bool bWasEmpty = Ranges.IsEmpty();
478 Вызывает checkf(IsSameArchetype(Other), TEXT("Unable to merge two entity collections representing different archetypes"))
480 Вызывает Ranges.Append(Forward<T>(Other).Ranges)
482 Если (bWasEmpty == false)
484   Вызывает Ranges.Sort()
485   Вызывает checkfSlow(DoesContainOverlappingRanges(Ranges) == false , TEXT("Entity collection ranges overlap as a result of %hs"), __FUNCTION__)
```

<a id="sym-1459723"></a>

## FMassRawEntityInChunkData::FMassRawEntityInChunkData

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 490 · function

```
FMassRawEntityInChunkData::FMassRawEntityInChunkData(uint8 * InChunkRawMemory,const int32 InIndexWithinChunk)
```

AST · строки 490–492

```
491 Инициализирует — : ChunkRawMemory(InChunkRawMemory), IndexWithinChunk(InIndexWithinChunk)
492 Пустое тело функции.
```

<a id="sym-1459724"></a>

## FMassRawEntityInChunkData::IsSet

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 494 · function

```
bool FMassRawEntityInChunkData::IsSet() const
```

AST · строки 494–497

```
496 Возвращает ChunkRawMemory != nullptr && IndexWithinChunk != INDEX_NONE
```

<a id="sym-1459725"></a>

## FMassRawEntityInChunkData::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 499 · function

```
bool FMassRawEntityInChunkData::operator ==(const FMassRawEntityInChunkData & Other) const
```

AST · строки 499–502

```
501 Возвращает ChunkRawMemory == Other.ChunkRawMemory && IndexWithinChunk == Other.IndexWithinChunk
```

<a id="sym-1459726"></a>

## FMassEntityInChunkDataHandle::operator =

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 504 · function

```
FMassEntityInChunkDataHandle & FMassEntityInChunkDataHandle::operator =(const FMassEntityInChunkDataHandle & Other)
```

Границы Ctags · строки 504–508

```
506 Операция — new (this) FMassEntityInChunkDataHandle(Other)
507 Возвращает *this
```

<a id="sym-1459727"></a>

## FMassEntityInChunkDataHandle::operator =

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 510 · function

```
FMassEntityInChunkDataHandle & FMassEntityInChunkDataHandle::operator =(FMassEntityInChunkDataHandle && Other)
```

Границы Ctags · строки 510–514

```
512 Операция — new (this) FMassEntityInChunkDataHandle(Other)
513 Возвращает *this
```

<a id="sym-1459728"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 516 · function

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(uint8 * InChunkRawMemory,const int32 InIndexWithinChunk,const int32 InChunkIndex,const int32 InChunkSerialNumber)
```

AST · строки 516–520

```
517 Инициализирует — : FMassRawEntityInChunkData(InChunkRawMemory, InIndexWithinChunk) , ChunkIndex(InChunkIndex), ChunkSerialNumber(InChunkSerialNumber)
519 Пустое тело функции.
```

<a id="sym-1459729"></a>

## FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 522 · function

```
FMassEntityInChunkDataHandle::FMassEntityInChunkDataHandle(const FMassEntityInChunkDataHandle & Source,const int32 InIndexWithinChunk)
```

AST · строки 522–526

```
523 Инициализирует — : FMassRawEntityInChunkData(Source.ChunkRawMemory, InIndexWithinChunk) , ChunkIndex(Source.ChunkIndex), ChunkSerialNumber(Source.ChunkSerialNumber)
525 Пустое тело функции.
```

<a id="sym-1459730"></a>

## FMassEntityInChunkDataHandle::operator ==

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 528 · function

```
bool FMassEntityInChunkDataHandle::operator ==(const FMassEntityInChunkDataHandle & Other) const
```

AST · строки 528–533

```
530 Возвращает FMassRawEntityInChunkData::operator==(Other) && ChunkIndex == Other.ChunkIndex && ChunkSerialNumber == Other.ChunkSerialNumber
```

<a id="sym-1459731"></a>

## FMassEntityInChunkDataHandle::GetAbsoluteIndex

Source/Runtime/MassEntity/Public/MassArchetypeTypes.h, строка 535 · function

```
int32 FMassEntityInChunkDataHandle::GetAbsoluteIndex(const int32 NumEntitiesPerChunk) const
```

AST · строки 535–538

```
537 Возвращает ChunkIndex * NumEntitiesPerChunk + IndexWithinChunk
```

<a id="sym-1459732"></a>

## UE::Mass::Private::TBitTypeRegistry::FBitSetFactory::FBitSetFactory

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 69 · function

```
UE::Mass::Private::TBitTypeRegistry::FBitSetFactory::FBitSetFactory(FStructTracker & InStructTracker)
```

AST · строки 69–72

```
70 Инициализирует — : FBitSetBuilder(InStructTracker, BitSetInstance)
71 Пустое тело функции.
```

<a id="sym-1459733"></a>

## UE::Mass::Private::TBitTypeRegistry::__anon15e792540102

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 83 · function

```
UE::Mass::Private::TBitTypeRegistry::__anon15e792540102()
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает StructUtils::GetAsUStruct<T>()
```

<a id="sym-1459734"></a>

## UE::Mass::Private::TBitTypeRegistry::TBitTypeRegistry

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 82 · function

```
UE::Mass::Private::TBitTypeRegistry::TBitTypeRegistry()
```

AST · строки 82–85

```
83 Инициализирует — : StructTracker([](){ return StructUtils::GetAsUStruct<T>(); })
84 Пустое тело функции.
```

<a id="sym-1459735"></a>

## UE::Mass::Private::TBitTypeRegistry::MakeBuilder

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 92 · function

```
FBitSetBuilder UE::Mass::Private::TBitTypeRegistry::MakeBuilder(FBitSet & BitSet) const
```

Возвращает результат FBitSetBuilder с аргументами StructTracker, BitSet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FBitSetBuilder(StructTracker, BitSet)
```

<a id="sym-1459736"></a>

## UE::Mass::Private::TBitTypeRegistry::MakeBuilder

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 101 · function

```
FBitSetFactory UE::Mass::Private::TBitTypeRegistry::MakeBuilder() const
```

Возвращает результат FBitSetFactory с аргументами StructTracker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FBitSetFactory(StructTracker)
```

<a id="sym-1459737"></a>

## UE::Mass::Private::TBitTypeRegistry::RegisterType

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 111 · function

```
int32 UE::Mass::Private::TBitTypeRegistry::RegisterType(TNotNull<const UScriptStruct * > Type)
```

Возвращает результат StructTracker.Register с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает StructTracker.Register(Type)
```

<a id="sym-1459738"></a>

## UE::Mass::Private::TBitTypeRegistry::RegisterType

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 122 · function

```
int32 UE::Mass::Private::TBitTypeRegistry::RegisterType()
```

AST · строки 122–125

```
124 Возвращает RegisterType(TType::StaticStrict())
```

<a id="sym-1459739"></a>

## UE::Mass::Private::TBitTypeRegistry::FBitSetStructTracker::FBitSetStructTracker

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 138 · function

```
UE::Mass::Private::TBitTypeRegistry::FBitSetStructTracker::FBitSetStructTracker(const UStruct * InBaseType,const FTypeValidation & InTypeValidation=FTypeValidation ())
```

AST · строки 138–143

```
139 Инициализирует — : FStructTracker(InBaseType, InTypeValidation)
142 Записывает в bIsSerializable значение false
```

<a id="sym-1459740"></a>

## UE::Mass::FFragmentBitRegistry::TBitTypeRegistry

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 171 · prototype

```
UE::Mass::FFragmentBitRegistry::TBitTypeRegistry()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458536)

Комментарий исходника

```
Explicit template instantiation declarations for the registries
```

<a id="sym-1459741"></a>

## UE::Mass::FTagBitRegistry::TBitTypeRegistry

Source/Runtime/MassEntity/Public/MassBitSetRegistry.h, строка 174 · prototype

```
UE::Mass::FTagBitRegistry::TBitTypeRegistry()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458538)

<a id="sym-1459742"></a>

## UE::Mass::Deprecation::IsExecuteOverridden

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 33 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UE::Mass::Deprecation::IsExecuteOverridden()
```

AST · строки 33–38

```
35 Операция — using TResolved = decltype(&TCommand::Execute);
36 Операция — using TBase = decltype(&FMassBatchedCommand::Execute);
37 Возвращает !std::is_same_v<TResolved, TBase>
```

<a id="sym-1459743"></a>

## UE::Mass::Debug::CallCheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 69 · function

```
void UE::Mass::Debug::CallCheckBreakpoints(TArgs &&...InArgs)
```

AST · строки 69–80

```
71 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
72   Если (HasCheckBreakpoints<TCommand, TArgs...>)
74     Если (TCommand::CheckBreakpoints(Forward<TArgs>(InArgs)...))
76       Вызывает UE::Mass::Debug::FBreakpoint::DebugBreak()
```

<a id="sym-1459744"></a>

## UE::Mass::Debug::CallCheckBreakpointsByInstance

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 83 · function

```
void UE::Mass::Debug::CallCheckBreakpointsByInstance(TArgs &&...InArgs)
```

AST · строки 83–94

```
85 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
86   Если (HasCheckBreakpointsWithEntity<TCommand, TArgs...>)
88     Если (TCommand::CheckBreakpointsByInstance(Forward<TArgs>(InArgs)...))
90       Вызывает UE::Mass::Debug::FBreakpoint::DebugBreak()
```

<a id="sym-1459745"></a>

## FMassCommandBuffer::FMassCommandBuffer

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 100 · prototype

```
FMassCommandBuffer::FMassCommandBuffer()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458542)

<a id="sym-1459746"></a>

## FMassCommandBuffer::~FMassCommandBuffer

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 101 · prototype

```
FMassCommandBuffer::~FMassCommandBuffer()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458543)

<a id="sym-1459747"></a>

## FMassCommandBuffer::PushCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 105 · function

```
void FMassCommandBuffer::PushCommand(const FMassEntityHandle Entity,TArgs &&...InArgs)
```

AST · строки 105–114

```
107 Вызывает COMMAND_PUSHING_CHECK()
108 Вызывает UE::Mass::Debug::CallCheckBreakpointsByInstance<TCommand<TArgs...>>(Entity, Forward<TArgs>(InArgs)...)
110 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PushCommand"))
111 Объявляет — TCommand<TArgs...>& Instance = CreateOrAddCommand<TCommand<TArgs...>>();
112 Вызывает Instance.Add(Entity, Forward<TArgs>(InArgs)...)
113 Операция — ++ActiveCommandsCounter
```

<a id="sym-1459748"></a>

## FMassCommandBuffer::PushCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 117 · function

```
void FMassCommandBuffer::PushCommand(TArgs &&...InArgs)
```

AST · строки 117–126

```
119 Вызывает COMMAND_PUSHING_CHECK()
120 Вызывает UE::Mass::Debug::CallCheckBreakpointsByInstance<TCommand>(Forward<TArgs>(InArgs)...)
122 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PushCommand"))
123 Объявляет — TCommand& Instance = CreateOrAddCommand<TCommand>();
124 Вызывает Instance.Add(Forward<TArgs>(InArgs)...)
125 Операция — ++ActiveCommandsCounter
```

<a id="sym-1459749"></a>

## FMassCommandBuffer::PushCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 130 · function

```
void FMassCommandBuffer::PushCommand(const FMassEntityHandle Entity)
```

AST · строки 130–138

```
132 Вызывает COMMAND_PUSHING_CHECK()
133 Вызывает UE::Mass::Debug::CallCheckBreakpoints<TCommand>(Entity)
135 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PushCommand"))
136 Вызывает CreateOrAddCommand<TCommand>().Add(Entity)
137 Операция — ++ActiveCommandsCounter
```

<a id="sym-1459750"></a>

## FMassCommandBuffer::PushCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 141 · function

```
void FMassCommandBuffer::PushCommand(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 141–149

```
143 Вызывает COMMAND_PUSHING_CHECK()
144 Вызывает UE::Mass::Debug::CallCheckBreakpoints<TCommand>(Entities)
146 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PushCommand"))
147 Вызывает CreateOrAddCommand<TCommand>().Add(Entities)
148 Операция — ++ActiveCommandsCounter
```

<a id="sym-1459751"></a>

## FMassCommandBuffer::PushUniqueCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 159 · function

```
FMassBatchedCommand & FMassCommandBuffer::PushUniqueCommand(TUniquePtr<FMassBatchedCommand> && CommandInstance)
```

Границы Ctags · строки 159–171

```
161 Вызывает COMMAND_PUSHING_CHECK()
163 Вызывает LLM_SCOPE_BYNAME(TEXT("Mass/PushCommand"))
164 Объявляет — UE::TScopeLock Lock(AppendingCommandsCS);
165 Вызывает UE_MT_SCOPED_WRITE_ACCESS(PendingBatchCommandsDetector)
166 Вызывает AppendedCommandInstances.Add(MoveTemp(CommandInstance))
168 Операция — ++ActiveCommandsCounter
170 Возвращает *AppendedCommandInstances.Last().Get()
```

<a id="sym-1459752"></a>

## FMassCommandBuffer::PushUniqueCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 176 · function

```
requires TIsDerivedFrom<UE::Mass::Clean<TCommand>,FMassBatchedCommand>::Value && (UE::Mass::Command::TCommandTraits<TCommand>::RequiresUniqueHandling==true)TCommand & FMassCommandBuffer::PushUniqueCommand(ArgsType &&...Args)
```

Границы Ctags · строки 176–180

```
178 Объявляет — TUniquePtr<TCommand> CommandInstance = MakeUnique<TCommand>(Forward<ArgsType>(Args)...);
179 Возвращает static_cast<TCommand&>(PushUniqueCommand(MoveTemp(CommandInstance)))
```

<a id="sym-1459753"></a>

## FMassCommandBuffer::AddFragment

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 183 · function

```
void FMassCommandBuffer::AddFragment(FMassEntityHandle Entity)
```

AST · строки 183–187

```
185 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
186 Вызывает PushCommand<FMassCommandAddElements<T>>(Entity)
```

<a id="sym-1459754"></a>

## FMassCommandBuffer::AddFragment_RuntimeCheck

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 191 · function

```
void FMassCommandBuffer::AddFragment_RuntimeCheck(FMassEntityHandle Entity)
```

AST · строки 191–195

```
193 Вызывает checkf(UE::Mass::IsA<FMassFragment>(T::StaticStruct()), TEXT(MASS_INVALID_FRAGMENT_MSG_F), *T::StaticStruct()->GetName())
194 Вызывает PushCommand<FMassCommandAddElements<T>>(Entity)
```

<a id="sym-1459755"></a>

## FMassCommandBuffer::RemoveFragment

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 198 · function

```
void FMassCommandBuffer::RemoveFragment(FMassEntityHandle Entity)
```

AST · строки 198–202

```
200 Вызывает MASS_STATIC_CHECK_FRAGMENT(T)
201 Вызывает PushCommand<FMassCommandRemoveElements<T>>(Entity)
```

<a id="sym-1459756"></a>

## FMassCommandBuffer::RemoveFragment_RuntimeCheck

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 206 · function

```
void FMassCommandBuffer::RemoveFragment_RuntimeCheck(FMassEntityHandle Entity)
```

AST · строки 206–210

```
208 Вызывает checkf(UE::Mass::IsA<FMassFragment>(T::StaticStruct()), TEXT(MASS_INVALID_FRAGMENT_MSG_F), *T::StaticStruct()->GetName())
209 Вызывает PushCommand<FMassCommandRemoveElements<T>>(Entity)
```

<a id="sym-1459757"></a>

## FMassCommandBuffer::AddTag

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 214 · function

```
void FMassCommandBuffer::AddTag(FMassEntityHandle Entity)
```

AST · строки 214–218

```
216 Операция — static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type.");
217 Вызывает PushCommand<FMassCommandAddElements<T>>(Entity)
```

<a id="sym-1459758"></a>

## FMassCommandBuffer::AddTag

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 221 · function

```
void FMassCommandBuffer::AddTag(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 221–225

```
223 Операция — static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type.");
224 Вызывает PushCommand<FMassCommandAddElements<T>>(Entities)
```

<a id="sym-1459759"></a>

## FMassCommandBuffer::AddTag_RuntimeCheck

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 229 · function

```
void FMassCommandBuffer::AddTag_RuntimeCheck(FMassEntityHandle Entity)
```

AST · строки 229–233

```
231 Вызывает checkf(UE::Mass::IsA<FMassTag>(T::StaticStruct()), TEXT("Given struct type is not a valid tag type."))
232 Вызывает PushCommand<FMassCommandAddElements<T>>(Entity)
```

<a id="sym-1459760"></a>

## FMassCommandBuffer::RemoveTag

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 237 · function

```
void FMassCommandBuffer::RemoveTag(FMassEntityHandle Entity)
```

AST · строки 237–241

```
239 Операция — static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type.");
240 Вызывает PushCommand<FMassCommandRemoveElements<T>>(Entity)
```

<a id="sym-1459761"></a>

## FMassCommandBuffer::RemoveTag

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 244 · function

```
void FMassCommandBuffer::RemoveTag(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 244–248

```
246 Операция — static_assert(UE::Mass::CTag<T>, "Given struct type is not a valid tag type.");
247 Вызывает PushCommand<FMassCommandRemoveElements<T>>(Entities)
```

<a id="sym-1459762"></a>

## FMassCommandBuffer::RemoveTag_RuntimeCheck

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 252 · function

```
void FMassCommandBuffer::RemoveTag_RuntimeCheck(FMassEntityHandle Entity)
```

AST · строки 252–256

```
254 Вызывает checkf(UE::Mass::IsA<FMassTag>(T::StaticStruct()), TEXT("Given struct type is not a valid tag type."))
255 Вызывает PushCommand<FMassCommandRemoveElements<T>>(Entity)
```

<a id="sym-1459763"></a>

## FMassCommandBuffer::SwapTags

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 260 · function

```
void FMassCommandBuffer::SwapTags(FMassEntityHandle Entity)
```

AST · строки 260–265

```
262 Операция — static_assert(UE::Mass::CTag<TOld>, "Given struct type is not a valid tag type.");
263 Операция — static_assert(UE::Mass::CTag<TNew>, "Given struct type is not a valid tag type.");
264 Вызывает PushCommand<FMassCommandSwapTagsInternal<EMassCommandCheckTime::CompileTimeCheck, TOld, TNew>>(Entity)
```

<a id="sym-1459764"></a>

## FMassCommandBuffer::SwapTags_RuntimeCheck

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 269 · function

```
void FMassCommandBuffer::SwapTags_RuntimeCheck(FMassEntityHandle Entity)
```

AST · строки 269–274

```
271 Вызывает checkf(UE::Mass::IsA<FMassTag>(TOld::StaticStruct()), TEXT("Given struct type is not a valid tag type."))
272 Вызывает checkf(UE::Mass::IsA<FMassTag>(TNew::StaticStruct()), TEXT("Given struct type is not a valid tag type."))
273 Вызывает PushCommand<FMassCommandSwapTagsInternal<EMassCommandCheckTime::RuntimeCheck, TOld, TNew>>(Entity)
```

<a id="sym-1459765"></a>

## FMassCommandBuffer::AddElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 278 · function

```
void FMassCommandBuffer::AddElements(FMassEntityHandle Entity)
```

AST · строки 278–281

```
280 Вызывает PushCommand<FMassCommandAddElements<TTypes...>>(Entity)
```

<a id="sym-1459766"></a>

## FMassCommandBuffer::AddElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 285 · function

```
void FMassCommandBuffer::AddElements(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 285–288

```
287 Вызывает PushCommand<FMassCommandAddElements<TTypes...>>(Entities)
```

<a id="sym-1459767"></a>

## FMassCommandBuffer::AddElementsWithSharedFragments

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 292 · function

```
void FMassCommandBuffer::AddElementsWithSharedFragments(FMassEntityHandle Entity,FMassArchetypeSharedFragmentValues && SharedValues)
```

AST · строки 292–295

```
294 Вызывает PushCommand<FMassCommandAddElementsWithSharedFragments<TTypes...>>(Entity, MoveTemp(SharedValues))
```

<a id="sym-1459768"></a>

## FMassCommandBuffer::AddFragmentInstancesWithSharedFragments

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 301 · function

```
void FMassCommandBuffer::AddFragmentInstancesWithSharedFragments(FMassEntityHandle Entity,FMassArchetypeSharedFragmentValues && SharedValues,TElements &&...InElements)
```

AST · строки 301–304

```
303 Вызывает PushCommand<FMassCommandAddFragmentInstancesWithSharedFragments<FMassArchetypeSharedFragmentValues, UE::Mass::Clean<TElements>...>>(Entity, MoveTemp(SharedValues), Forward<TElements>(InElements)...)
```

<a id="sym-1459769"></a>

## FMassCommandBuffer::AddElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 307 · function

```
void FMassCommandBuffer::AddElements(FMassEntityHandle Entity,TConstArrayView<const UScriptStruct * > ElementTypes)
```

AST · строки 307–310

```
309 Вызывает PushUniqueCommand<FMassCommandAddElementList>(ElementTypes).Add(Entity)
```

<a id="sym-1459770"></a>

## FMassCommandBuffer::AddElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 313 · function

```
void FMassCommandBuffer::AddElements(TConstArrayView<FMassEntityHandle> Entities,TConstArrayView<const UScriptStruct * > ElementTypes)
```

AST · строки 313–316

```
315 Вызывает PushUniqueCommand<FMassCommandAddElementList>(ElementTypes).Add(Entities)
```

<a id="sym-1459771"></a>

## FMassCommandBuffer::RemoveElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 320 · function

```
void FMassCommandBuffer::RemoveElements(FMassEntityHandle Entity)
```

AST · строки 320–323

```
322 Вызывает PushCommand<FMassCommandRemoveElements<TTypes...>>(Entity)
```

<a id="sym-1459772"></a>

## FMassCommandBuffer::RemoveElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 327 · function

```
void FMassCommandBuffer::RemoveElements(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 327–330

```
329 Вызывает PushCommand<FMassCommandRemoveElements<TTypes...>>(Entities)
```

<a id="sym-1459773"></a>

## FMassCommandBuffer::RemoveElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 333 · function

```
void FMassCommandBuffer::RemoveElements(FMassEntityHandle Entity,TConstArrayView<const UScriptStruct * > ElementTypes)
```

AST · строки 333–336

```
335 Вызывает PushUniqueCommand<FMassCommandRemoveElementList>(ElementTypes).Add(Entity)
```

<a id="sym-1459774"></a>

## FMassCommandBuffer::RemoveElements

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 339 · function

```
void FMassCommandBuffer::RemoveElements(TConstArrayView<FMassEntityHandle> Entities,TConstArrayView<const UScriptStruct * > ElementTypes)
```

AST · строки 339–342

```
341 Вызывает PushUniqueCommand<FMassCommandRemoveElementList>(ElementTypes).Add(Entities)
```

<a id="sym-1459775"></a>

## FMassCommandBuffer::DestroyEntity

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 344 · function

```
void FMassCommandBuffer::DestroyEntity(FMassEntityHandle Entity)
```

AST · строки 344–347

```
346 Вызывает PushCommand<FMassCommandDestroyEntities>(Entity)
```

<a id="sym-1459776"></a>

## FMassCommandBuffer::DestroyEntities

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 349 · function

```
void FMassCommandBuffer::DestroyEntities(TConstArrayView<FMassEntityHandle> InEntitiesToDestroy)
```

AST · строки 349–352

```
351 Вызывает PushCommand<FMassCommandDestroyEntities>(InEntitiesToDestroy)
```

<a id="sym-1459777"></a>

## FMassCommandBuffer::DestroyEntities

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 354 · function

```
void FMassCommandBuffer::DestroyEntities(TArray<FMassEntityHandle> && InEntitiesToDestroy)
```

AST · строки 354–357

```
356 Вызывает PushCommand<FMassCommandDestroyEntities>(MoveTemp(InEntitiesToDestroy))
```

<a id="sym-1459778"></a>

## FMassCommandBuffer::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 359 · prototype

```
SIZE_T FMassCommandBuffer::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1459.md#sym-1458551)

<a id="sym-1459779"></a>

## FMassCommandBuffer::MoveAppend

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 366 · prototype

```
void FMassCommandBuffer::MoveAppend(FMassCommandBuffer & InOutOther)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458550)

Комментарий исходника

```
Appends the commands from the passed buffer into this one
@param InOutOther the source buffer to copy the commands from. Note that after the call the InOutOther will be 
emptied due to the function using Move semantics
```

<a id="sym-1459780"></a>

## FMassCommandBuffer::HasPendingCommands

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 368 · function

```
bool FMassCommandBuffer::HasPendingCommands() const
```

Результат определяет оператор > для левого операнда ActiveCommandsCounter и правого операнда 0.

AST · строки 368–371

```
370 Возвращает ActiveCommandsCounter > 0
```

<a id="sym-1459781"></a>

## FMassCommandBuffer::IsFlushing

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 372 · function

```
bool FMassCommandBuffer::IsFlushing() const
```

AST · строки 372–375

```
374 Возвращает bIsFlushing
```

<a id="sym-1459782"></a>

## FMassCommandBuffer::CancelCommands

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 384 · function

```
void FMassCommandBuffer::CancelCommands()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает CleanUp()
```

<a id="sym-1459783"></a>

## FMassCommandBuffer::IsInOwnerThread

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 389 · function

```
bool FMassCommandBuffer::IsInOwnerThread() const
```

AST · строки 389–392

```
391 Возвращает OwnerThreadId == FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1459784"></a>

## FMassCommandBuffer::ForceUpdateCurrentThreadID

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 401 · prototype

```
void FMassCommandBuffer::ForceUpdateCurrentThreadID()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458544)

Комментарий исходника

```
Updates the OwnerThreadId which indicates that the given command buffer instance is being
used in a different thread now. Use this with extreme caution, it's not a tool to be used
every time we get "Commands can be pushed only in the same thread where the command buffer was created."
error. It's meant to be used when there's a possibility the code owning the buffer has been
moved to another thread (like in ParallelFor).
```

<a id="sym-1459785"></a>

## FMassCommandBuffer::CreateOrAddCommand

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 407 · function

```
T & FMassCommandBuffer::CreateOrAddCommand()
```

Границы Ctags · строки 407–425

```
409 Вызывает ASSERT_EXECUTE_DEPRECATION(T)
411 Операция — static_assert(!UE::Mass::Command::TCommandTraits<T>::RequiresUniqueHandling, "This command type needs to be added via PushUniqueCommand");
412 Объявляет — const int32 Index = FMassBatchedCommand::GetCommandIndex<T>();
414 Если (CommandInstances.IsValidIndex(Index) == false)
416   Вызывает CommandInstances.AddZeroed(Index - CommandInstances.Num() + 1)
418 Иначе
418   Если (CommandInstances[Index])
420     Возвращает static_cast<T&>(*CommandInstances[Index].Get())
423 Записывает в CommandInstances[Index] значение MakeUnique<T>()
424 Возвращает static_cast<T&>(*CommandInstances[Index].Get())
```

<a id="sym-1459786"></a>

## FMassCommandBuffer::Flush

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 431 · prototype

```
bool FMassCommandBuffer::Flush(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458545)

Комментарий исходника

```
Executes all accumulated commands. 
@return whether any commands have actually been executed
```

<a id="sym-1459787"></a>

## FMassCommandBuffer::CleanUp

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 432 · prototype

```
void FMassCommandBuffer::CleanUp()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458549)

<a id="sym-1459788"></a>

## FMassCommandBuffer::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/MassEntity/Public/MassCommandBuffer.h, строка 436 · prototype

```
FMassCommandBuffer::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(PendingBatchCommandsDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-1459789"></a>

## UE::Mass::Utils::ConstructBitSet

Source/Runtime/MassEntity/Public/MassCommands.h, строка 146 · function

```
BitSetType UE::Mass::Utils::ConstructBitSet()
```

AST · строки 146–158

```
148 Если (CheckTime == EMassCommandCheckTime::RuntimeCheck)
150   Возвращает BitSetType({ TTypes::StaticStruct()... })
152 Иначе
154   Объявляет — BitSetType Result;
155   Вызывает UE::Mass::TMultiTypeList<TTypes...>::PopulateBitSet(Result)
156   Возвращает Result
```

<a id="sym-1459790"></a>

## UE::Mass::Utils::ConstructFragmentBitSet

Source/Runtime/MassEntity/Public/MassCommands.h, строка 161 · function

```
FMassFragmentBitSet UE::Mass::Utils::ConstructFragmentBitSet()
```

AST · строки 161–164

```
163 Возвращает ConstructBitSet<FMassFragmentBitSet, CheckTime, TTypes...>()
```

<a id="sym-1459791"></a>

## UE::Mass::Utils::ConstructTagBitSet

Source/Runtime/MassEntity/Public/MassCommands.h, строка 167 · function

```
FMassTagBitSet UE::Mass::Utils::ConstructTagBitSet()
```

AST · строки 167–170

```
169 Возвращает ConstructBitSet<FMassTagBitSet, CheckTime, TTypes...>()
```

<a id="sym-1459792"></a>

## FMassBatchedCommand::FMassBatchedCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 187 · prototype

```
FMassBatchedCommand::FMassBatchedCommand()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459793"></a>

## FMassBatchedCommand::FMassBatchedCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 188 · function

```
FMassBatchedCommand::FMassBatchedCommand(EMassCommandOperationType OperationType)
```

AST · строки 188–190

```
189 Инициализирует — : OperationType(OperationType)
190 Пустое тело функции.
```

<a id="sym-1459794"></a>

## FMassBatchedCommand::FMassBatchedCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 192 · function

```
FMassBatchedCommand::FMassBatchedCommand(EMassCommandOperationType OperationType,FName DebugName)
```

AST · строки 192–195

```
193 Инициализирует — : OperationType(OperationType) , DebugName(DebugName)
195 Пустое тело функции.
```

<a id="sym-1459795"></a>

## FMassBatchedCommand::~FMassBatchedCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 197 · function

```
FMassBatchedCommand::~FMassBatchedCommand()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает Reset()
```

<a id="sym-1459796"></a>

## FMassBatchedCommand::Execute

Source/Runtime/MassEntity/Public/MassCommands.h, строка 203 · function

```
void FMassBatchedCommand::Execute(FMassEntityManager & EntityManager) const
```

AST · строки 203–206

```
205 Вызывает ensureMsgf(false, TEXT("FMassBatchedCommand::Execute is DEPRECATED, override Run function instead."))
```

<a id="sym-1459797"></a>

## FMassBatchedCommand::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 208 · function

```
void FMassBatchedCommand::Run(FMassEntityManager & EntityManager)
```

AST с фрагментами · строки 208–213

```
210 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Execute(EntityManager);
212 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1459798"></a>

## FMassBatchedCommand::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 215 · function

```
void FMassBatchedCommand::Reset()
```

Выполняет присваивание bHasWork из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bHasWork значение false
```

<a id="sym-1459799"></a>

## FMassBatchedCommand::HasWork

Source/Runtime/MassEntity/Public/MassCommands.h, строка 220 · function

```
bool FMassBatchedCommand::HasWork() const
```

AST · строки 220–223

```
222 Возвращает bHasWork
```

<a id="sym-1459800"></a>

## FMassBatchedCommand::GetOperationType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 224 · function

```
EMassCommandOperationType FMassBatchedCommand::GetOperationType() const
```

AST · строки 224–227

```
226 Возвращает OperationType
```

<a id="sym-1459801"></a>

## FMassBatchedCommand::GetCommandIndex

Source/Runtime/MassEntity/Public/MassCommands.h, строка 231 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FMassBatchedCommand::GetCommandIndex()
```

AST · строки 231–235

```
233 Объявляет — static const uint32 ThisTypesStaticIndex = CommandsCounter++;
234 Возвращает ThisTypesStaticIndex
```

<a id="sym-1459802"></a>

## FMassBatchedCommand::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 237 · prototype

```
SIZE_T FMassBatchedCommand::GetAllocatedSize() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1459803"></a>

## FMassBatchedCommand::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 240 · prototype

```
int32 FMassBatchedCommand::GetNumOperationsStat() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1459804"></a>

## FMassBatchedCommand::GetFName

Source/Runtime/MassEntity/Public/MassCommands.h, строка 241 · function

```
FName FMassBatchedCommand::GetFName() const
```

AST · строки 241–244

```
243 Возвращает DebugName
```

<a id="sym-1459805"></a>

## FMassBatchedEntityCommand::FMassBatchedEntityCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 263 · prototype

```
FMassBatchedEntityCommand::FMassBatchedEntityCommand()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459806"></a>

## FMassBatchedEntityCommand::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 268 · function

```
void FMassBatchedEntityCommand::Add(FMassEntityHandle Entity)
```

AST · строки 268–273

```
270 Вызывает UE_MT_SCOPED_WRITE_ACCESS(EntitiesAccessDetector)
271 Вызывает TargetEntities.Add(Entity)
272 Записывает в bHasWork значение true
```

<a id="sym-1459807"></a>

## FMassBatchedEntityCommand::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 275 · function

```
void FMassBatchedEntityCommand::Add(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 275–280

```
277 Вызывает UE_MT_SCOPED_WRITE_ACCESS(EntitiesAccessDetector)
278 Вызывает TargetEntities.Append(Entities.GetData(), Entities.Num())
279 Записывает в bHasWork значение true
```

<a id="sym-1459808"></a>

## FMassBatchedEntityCommand::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 282 · function

```
void FMassBatchedEntityCommand::Add(TArray<FMassEntityHandle> && Entities)
```

AST · строки 282–287

```
284 Вызывает UE_MT_SCOPED_WRITE_ACCESS(EntitiesAccessDetector)
285 Вызывает TargetEntities.Append(Forward<TArray<FMassEntityHandle>>(Entities))
286 Записывает в bHasWork значение true
```

<a id="sym-1459809"></a>

## FMassBatchedEntityCommand::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 290 · function

```
SIZE_T FMassBatchedEntityCommand::GetAllocatedSize() const
```

Возвращает результат TargetEntities.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает TargetEntities.GetAllocatedSize()
```

<a id="sym-1459810"></a>

## FMassBatchedEntityCommand::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 295 · function

```
void FMassBatchedEntityCommand::Reset()
```

AST · строки 295–299

```
297 Вызывает TargetEntities.Reset()
298 Вызывает Super::Reset()
```

<a id="sym-1459811"></a>

## FMassBatchedEntityCommand::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 302 · function

```
int32 FMassBatchedEntityCommand::GetNumOperationsStat() const
```

Возвращает результат TargetEntities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает TargetEntities.Num()
```

<a id="sym-1459812"></a>

## FMassBatchedEntityCommand::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/MassEntity/Public/MassCommands.h, строка 308 · prototype

```
FMassBatchedEntityCommand::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(EntitiesAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-1459813"></a>

## FMassCommandDestroyEntities::FMassCommandDestroyEntities

Source/Runtime/MassEntity/Public/MassCommands.h, строка 330 · function

```
FMassCommandDestroyEntities::FMassCommandDestroyEntities()
```

AST · строки 330–333

```
331 Инициализирует — : Super(EMassCommandOperationType::Destroy DEBUG_NAME("DestroyEntities"))
332 Пустое тело функции.
```

<a id="sym-1459814"></a>

## FMassCommandDestroyEntities::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 337 · function

```
bool FMassCommandDestroyEntities::CheckBreakpoints(T Entity)
```

Возвращает результат UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints с аргументами Entity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает UE::Mass::Debug::FBreakpoint::CheckDestroyEntityBreakpoints(Entity)
```

<a id="sym-1459815"></a>

## FMassCommandDestroyEntities::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 344 · function

```
void FMassCommandDestroyEntities::Run(FMassEntityManager & EntityManager)
```

AST · строки 344–351

```
346 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandDestroyEntities_Execute)
348 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollectionsToDestroy;
349 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollectionsToDestroy)
350 Вызывает EntityManager.BatchDestroyEntityChunks(EntityCollectionsToDestroy)
```

<a id="sym-1459816"></a>

## FMassCommandAddElement::FMassCommandAddElement

Source/Runtime/MassEntity/Public/MassCommands.h, строка 380 · function

```
FMassCommandAddElement::FMassCommandAddElement(const TNotNull<const UScriptStruct * > InElementType)
```

AST · строки 380–383

```
381 Инициализирует — : Super(EMassCommandOperationType::Add DEBUG_NAME("AddElement")) , ElementType(InElementType)
383 Пустое тело функции.
```

<a id="sym-1459817"></a>

## FMassCommandAddElement::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 386 · function

```
void FMassCommandAddElement::Run(FMassEntityManager & EntityManager)
```

AST · строки 386–390

```
388 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddElement_Execute)
389 Вызывает EntityManager.BatchAddElementToEntities(TargetEntities, ElementType)
```

<a id="sym-1459818"></a>

## FMassCommandRemoveElement::FMassCommandRemoveElement

Source/Runtime/MassEntity/Public/MassCommands.h, строка 426 · function

```
FMassCommandRemoveElement::FMassCommandRemoveElement(const TNotNull<const UScriptStruct * > InElementType)
```

AST · строки 426–429

```
427 Инициализирует — : Super(EMassCommandOperationType::Remove DEBUG_NAME("RemoveElement")) , ElementType(InElementType)
429 Пустое тело функции.
```

<a id="sym-1459819"></a>

## FMassCommandRemoveElement::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 432 · function

```
void FMassCommandRemoveElement::Run(FMassEntityManager & EntityManager)
```

AST · строки 432–436

```
434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandRemoveElement_Execute)
435 Вызывает EntityManager.BatchRemoveElementFromEntities(TargetEntities, ElementType)
```

<a id="sym-1459820"></a>

## FMassCommandRemoveElementList::FMassCommandRemoveElementList

Source/Runtime/MassEntity/Public/MassCommands.h, строка 475 · function

```
FMassCommandRemoveElementList::FMassCommandRemoveElementList(TConstArrayView<const UScriptStruct * > InElementTypes)
```

AST · строки 475–489

```
476 Инициализирует — : Super(EMassCommandOperationType::Remove DEBUG_NAME("RemoveElementList"))
478 Перебор — for (const UScriptStruct* ElementType : InElementTypes)
480   Если (UE::Mass::IsSparse(ElementType))
482     Вызывает SparseTypes.Add(ElementType)
484   Иначе
486     Вызывает NonSparseTypes.Add(ElementType)
```

<a id="sym-1459821"></a>

## FMassCommandRemoveElementList::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 492 · function

```
void FMassCommandRemoveElementList::Run(FMassEntityManager & EntityManager)
```

AST · строки 492–510

```
494 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandRemoveElementList_Execute)
496 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
497 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
501 Перебор — for (const UScriptStruct* SparseType : SparseTypes)
503   Вызывает EntityManager.BatchRemoveSparseElementFromEntities(EntityCollections, SparseType)
506 Если (!NonSparseTypes.IsEmpty())
508   Вызывает EntityManager.BatchChangeCompositionForEntities(EntityCollections, FMassElementBitSet(), NonSparseTypes)
```

<a id="sym-1459822"></a>

## FMassCommandRemoveElementList::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 512 · function

```
SIZE_T FMassCommandRemoveElementList::GetAllocatedSize() const
```

AST · строки 512–515

```
514 Возвращает Super::GetAllocatedSize() + NonSparseTypes.GetAllocatedSize() + SparseTypes.GetAllocatedSize()
```

<a id="sym-1459823"></a>

## FMassCommandRemoveElementList::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 518 · function

```
int32 FMassCommandRemoveElementList::GetNumOperationsStat() const
```

Возвращает результат TargetEntities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает TargetEntities.Num()
```

<a id="sym-1459824"></a>

## FMassCommandRemoveElements::FMassCommandRemoveElements

Source/Runtime/MassEntity/Public/MassCommands.h, строка 563 · function

```
FMassCommandRemoveElements::FMassCommandRemoveElements()
```

AST · строки 563–567

```
564 Инициализирует — : Super(EMassCommandOperationType::Remove DEBUG_NAME("RemoveElements"))
566 Операция — (CategorizeElementType<TTypes>(), ...)
```

<a id="sym-1459825"></a>

## FMassCommandRemoveElements::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 573 · function

```
bool FMassCommandRemoveElements::CheckBreakpoints(const FMassEntityHandle Entity)
```

AST · строки 573–578

```
575 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
576 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints;
577 Возвращает (Check(Entity, UE::Mass::Clean<TTypes>::StaticStruct()) || ...)
```

<a id="sym-1459826"></a>

## FMassCommandRemoveElements::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 579 · function

```
bool FMassCommandRemoveElements::CheckBreakpoints(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 579–591

```
581 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
582 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints;
583 Перебор — for (const FMassEntityHandle& Entity : Entities)
585   Если ((Check(Entity, UE::Mass::Clean<TTypes>::StaticStruct()) || ...))
587     Возвращает true
590 Возвращает false
```

<a id="sym-1459827"></a>

## FMassCommandRemoveElements::CategorizeElementType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 596 · function

```
void FMassCommandRemoveElements::CategorizeElementType()
```

AST · строки 596–607

```
598 Операция — using FClean = UE::Mass::Clean<T>;
599 Если (UE::Mass::CSparse<FClean>)
601   Вызывает SparseTypes.Add(FClean::StaticStruct())
603 Иначе
605   Вызывает NonSparseTypes.Add(FClean::StaticStruct())
```

<a id="sym-1459828"></a>

## FMassCommandRemoveElements::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 610 · function

```
void FMassCommandRemoveElements::Run(FMassEntityManager & EntityManager)
```

AST · строки 610–629

```
612 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandRemoveElements_Execute)
614 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
615 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
619 Перебор — for (const UScriptStruct* SparseType : SparseTypes)
621   Вызывает EntityManager.BatchRemoveSparseElementFromEntities(EntityCollections, SparseType)
625 Если (!NonSparseTypes.IsEmpty())
627   Вызывает EntityManager.BatchChangeCompositionForEntities(EntityCollections, FMassElementBitSet(), NonSparseTypes)
```

<a id="sym-1459829"></a>

## FMassCommandRemoveElements::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 631 · function

```
SIZE_T FMassCommandRemoveElements::GetAllocatedSize() const
```

AST · строки 631–634

```
633 Возвращает Super::GetAllocatedSize() + NonSparseTypes.GetAllocatedSize() + SparseTypes.GetAllocatedSize()
```

<a id="sym-1459830"></a>

## FMassCommandAddElements::FMassCommandAddElements

Source/Runtime/MassEntity/Public/MassCommands.h, строка 671 · function

```
FMassCommandAddElements::FMassCommandAddElements()
```

AST · строки 671–675

```
672 Инициализирует — : Super(EMassCommandOperationType::Add DEBUG_NAME("AddElements"))
674 Операция — (CategorizeElementType<TTypes>(), ...)
```

<a id="sym-1459831"></a>

## FMassCommandAddElements::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 681 · function

```
bool FMassCommandAddElements::CheckBreakpoints(const FMassEntityHandle Entity)
```

AST · строки 681–686

```
683 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
684 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints;
685 Возвращает (Check(Entity, UE::Mass::Clean<TTypes>::StaticStruct()) || ...)
```

<a id="sym-1459832"></a>

## FMassCommandAddElements::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 687 · function

```
bool FMassCommandAddElements::CheckBreakpoints(TConstArrayView<FMassEntityHandle> Entities)
```

AST · строки 687–699

```
689 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
690 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints;
691 Перебор — for (const FMassEntityHandle& Entity : Entities)
693   Если ((Check(Entity, UE::Mass::Clean<TTypes>::StaticStruct()) || ...))
695     Возвращает true
698 Возвращает false
```

<a id="sym-1459833"></a>

## FMassCommandAddElements::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 703 · function

```
void FMassCommandAddElements::Run(FMassEntityManager & EntityManager)
```

AST · строки 703–721

```
705 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddElements_Execute)
707 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
708 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
712 Перебор — for (const UScriptStruct* SparseType : SparseTypes)
714   Вызывает EntityManager.BatchAddSparseElementToEntities(EntityCollections, SparseType)
717 Если (!NonSparseTypes.IsEmpty())
719   Вызывает EntityManager.BatchChangeCompositionForEntities(EntityCollections, NonSparseTypes, FMassElementBitSet())
```

<a id="sym-1459834"></a>

## FMassCommandAddElements::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 723 · function

```
SIZE_T FMassCommandAddElements::GetAllocatedSize() const
```

AST · строки 723–726

```
725 Возвращает Super::GetAllocatedSize() + NonSparseTypes.GetAllocatedSize() + SparseTypes.GetAllocatedSize()
```

<a id="sym-1459835"></a>

## FMassCommandAddElements::CategorizeElementType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 730 · function

```
void FMassCommandAddElements::CategorizeElementType()
```

AST · строки 730–741

```
732 Операция — using FClean = UE::Mass::Clean<T>;
733 Если (UE::Mass::CSparse<FClean>)
735   Вызывает SparseTypes.Add(FClean::StaticStruct())
737 Иначе
739   Вызывает NonSparseTypes.Add(FClean::StaticStruct())
```

<a id="sym-1459836"></a>

## FMassCommandAddElementList::FMassCommandAddElementList

Source/Runtime/MassEntity/Public/MassCommands.h, строка 773 · function

```
FMassCommandAddElementList::FMassCommandAddElementList(TConstArrayView<const UScriptStruct * > InElementTypes)
```

AST · строки 773–787

```
774 Инициализирует — : Super(EMassCommandOperationType::Add DEBUG_NAME("AddElementList"))
776 Перебор — for (const UScriptStruct* ElementType : InElementTypes)
778   Если (UE::Mass::IsSparse(ElementType))
780     Вызывает SparseTypes.Add(ElementType)
782   Иначе
784     Вызывает NonSparseTypes.Add(ElementType)
```

<a id="sym-1459837"></a>

## FMassCommandAddElementList::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 790 · function

```
void FMassCommandAddElementList::Run(FMassEntityManager & EntityManager)
```

AST · строки 790–808

```
792 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddElementList_Execute)
794 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
795 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
799 Перебор — for (const UScriptStruct* SparseType : SparseTypes)
801   Вызывает EntityManager.BatchAddSparseElementToEntities(EntityCollections, SparseType)
804 Если (!NonSparseTypes.IsEmpty())
806   Вызывает EntityManager.BatchChangeCompositionForEntities(EntityCollections, NonSparseTypes, FMassElementBitSet())
```

<a id="sym-1459838"></a>

## FMassCommandAddElementList::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 810 · function

```
SIZE_T FMassCommandAddElementList::GetAllocatedSize() const
```

AST · строки 810–813

```
812 Возвращает Super::GetAllocatedSize() + NonSparseTypes.GetAllocatedSize() + SparseTypes.GetAllocatedSize()
```

<a id="sym-1459839"></a>

## FMassCommandAddElementList::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 816 · function

```
int32 FMassCommandAddElementList::GetNumOperationsStat() const
```

Возвращает результат TargetEntities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает TargetEntities.Num()
```

<a id="sym-1459840"></a>

## FMassCommandAddElementsWithSharedFragments::FMassCommandAddElementsWithSharedFragments

Source/Runtime/MassEntity/Public/MassCommands.h, строка 868 · function

```
FMassCommandAddElementsWithSharedFragments::FMassCommandAddElementsWithSharedFragments()
```

AST · строки 868–872

```
869 Инициализирует — : Super(EMassCommandOperationType::Add DEBUG_NAME("AddElementsWithSharedFragments"))
871 Операция — (CategorizeElementType<TTypes>(), ...)
```

<a id="sym-1459841"></a>

## FMassCommandAddElementsWithSharedFragments::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 876 · function

```
void FMassCommandAddElementsWithSharedFragments::Add(FMassEntityHandle Entity,FMassArchetypeSharedFragmentValues && InSharedFragments)
```

AST · строки 876–883

```
878 Вызывает InSharedFragments.Sort()
879 Объявляет — const uint32 Hash = GetTypeHash(InSharedFragments);
880 Объявляет — FPerSharedFragmentsHashData& Instance = Data.FindOrAdd(Hash, MoveTemp(InSharedFragments));
881 Вызывает Instance.TargetEntities.Add(Entity)
882 Записывает в bHasWork значение true
```

<a id="sym-1459842"></a>

## FMassCommandAddElementsWithSharedFragments::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 886 · function

```
void FMassCommandAddElementsWithSharedFragments::Run(FMassEntityManager & EntityManager)
```

AST · строки 886–914

```
888 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddElementsWithSharedFragments_Execute)
891 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
893 Перебор — for (auto& It : Data)
895   Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, It.Value.TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
900   Перебор — for (const UScriptStruct* SparseType : SparseTypes)
902     Вызывает EntityManager.BatchAddSparseElementToEntities(EntityCollections, SparseType)
906   Объявляет — FMassElementBitSet AllToAdd = NonSparseTypes;
907   Обновляет AllToAdd операцией += с It.Value.SharedFragmentValues.GetBitSet()
909   Вызывает EntityManager.BatchChangeCompositionForEntities( EntityCollections, AllToAdd, /*ElementsToRemove*/FMassElementBitSet(), It.Value.SharedFragmentValues)
912   Вызывает EntityCollections.Reset()
```

<a id="sym-1459843"></a>

## FMassCommandAddElementsWithSharedFragments::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 916 · function

```
void FMassCommandAddElementsWithSharedFragments::Reset()
```

AST · строки 916–920

```
918 Вызывает Data.Reset()
919 Вызывает Super::Reset()
```

<a id="sym-1459844"></a>

## FMassCommandAddElementsWithSharedFragments::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 922 · function

```
SIZE_T FMassCommandAddElementsWithSharedFragments::GetAllocatedSize() const
```

AST · строки 922–932

```
924 Объявляет — SIZE_T TotalSize = NonSparseTypes.GetAllocatedSize() + SparseTypes.GetAllocatedSize();
925 Перебор — for (const auto& KeyValue : Data)
927   Обновляет TotalSize операцией += с KeyValue.Value.TargetEntities.GetAllocatedSize() + KeyValue.Value.SharedFragmentValues.GetAllocatedSize()
930 Обновляет TotalSize операцией += с Data.GetAllocatedSize()
931 Возвращает TotalSize
```

<a id="sym-1459845"></a>

## FMassCommandAddElementsWithSharedFragments::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 935 · function

```
int32 FMassCommandAddElementsWithSharedFragments::GetNumOperationsStat() const
```

AST · строки 935–943

```
937 Объявляет — int32 TotalCount = 0;
938 Перебор — for (const auto& KeyValue : Data)
940   Обновляет TotalCount операцией += с KeyValue.Value.TargetEntities.Num()
942 Возвращает TotalCount
```

<a id="sym-1459846"></a>

## FMassCommandAddElementsWithSharedFragments::CategorizeElementType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 948 · function

```
void FMassCommandAddElementsWithSharedFragments::CategorizeElementType()
```

AST · строки 948–959

```
950 Операция — using FClean = UE::Mass::Clean<T>;
951 Если (UE::Mass::CSparse<FClean>)
953   Вызывает SparseTypes.Add(FClean::StaticStruct())
955 Иначе
957   Вызывает NonSparseTypes.Add(FClean::StaticStruct())
```

<a id="sym-1459847"></a>

## FMassCommandAddElementsWithSharedFragments::FPerSharedFragmentsHashData::FPerSharedFragmentsHashData

Source/Runtime/MassEntity/Public/MassCommands.h, строка 963 · function

```
FMassCommandAddElementsWithSharedFragments::FPerSharedFragmentsHashData::FPerSharedFragmentsHashData(FMassArchetypeSharedFragmentValues && InSharedFragmentValues)
```

AST · строки 963–965

```
964 Инициализирует — : SharedFragmentValues(MoveTemp(InSharedFragmentValues))
965 Пустое тело функции.
```

<a id="sym-1459848"></a>

## FMassCommandAddElementsWithSharedFragments::FPerSharedFragmentsHashData::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 967 · function

```
SIZE_T FMassCommandAddElementsWithSharedFragments::FPerSharedFragmentsHashData::GetAllocatedSize() const
```

AST · строки 967–970

```
969 Возвращает TargetEntities.GetAllocatedSize() + SharedFragmentValues.GetAllocatedSize()
```

<a id="sym-1459849"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::FMassCommandAddFragmentInstancesWithSharedFragments

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1023 · function

```
FMassCommandAddFragmentInstancesWithSharedFragments::FMassCommandAddFragmentInstancesWithSharedFragments(EMassCommandOperationType OperationType=EMassCommandOperationType::Set DEBUG_NAME_PARAM ("AddFragmentInstancesWithSharedFragments"))
```

AST · строки 1023–1027

```
1024 Инициализирует — : Super(OperationType FORWARD_DEBUG_NAME_PARAM)
1026 Операция — (CategorizeElementType<TTypes>(), ...)
```

<a id="sym-1459850"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1031 · function

```
void FMassCommandAddFragmentInstancesWithSharedFragments::Add(FMassEntityHandle Entity,FMassArchetypeSharedFragmentValues && InSharedFragments,TTypes...InFragments)
```

AST · строки 1031–1044

```
1033 Вызывает InSharedFragments.Sort()
1037 Объявляет — const uint32 Hash = GetTypeHash(InSharedFragments);
1039 Объявляет — FPerSharedFragmentsHashData& Instance = Data.FindOrAdd(Hash, MoveTemp(InSharedFragments));
1040 Вызывает Instance.Fragments.Add(InFragments...)
1041 Вызывает Instance.TargetEntities.Add(Entity)
1043 Записывает в bHasWork значение true
```

<a id="sym-1459851"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1047 · function

```
bool FMassCommandAddFragmentInstancesWithSharedFragments::CheckBreakpoints(const FMassEntityHandle Entity,TTypes...InFragments)
```

AST · строки 1047–1055

```
1052 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
1053 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints;
1054 Возвращает (Check(Entity, UE::Mass::Clean<TTypes>::StaticStruct()) || ...)
```

<a id="sym-1459852"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1059 · function

```
SIZE_T FMassCommandAddFragmentInstancesWithSharedFragments::GetAllocatedSize() const
```

AST · строки 1059–1068

```
1061 Объявляет — SIZE_T TotalSize = FragmentsAffected.GetAllocatedSize() + TagsAffected.GetAllocatedSize() + SparseTypes.GetAllocatedSize();
1062 Перебор — for (const auto& KeyValue : Data)
1064   Обновляет TotalSize операцией += с KeyValue.Value.GetAllocatedSize()
1066 Обновляет TotalSize операцией += с Data.GetAllocatedSize()
1067 Возвращает TotalSize
```

<a id="sym-1459853"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1070 · function

```
void FMassCommandAddFragmentInstancesWithSharedFragments::Run(FMassEntityManager & EntityManager)
```

AST · строки 1070–1109

```
1072 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddFragmentInstancesWithSharedFragments_Execute)
1074 Объявляет — constexpr int FragmentTypesCount = UE::Mass::TMultiTypeList<TTypes...>::Ordinal + 1;
1075 Объявляет — TArray<FStructArrayView, TInlineAllocator<8>> GenericMultiArray;
1076 Вызывает GenericMultiArray.Reserve(FragmentTypesCount)
1077 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> EntityCollections;
1078 Объявляет — TArray<FMassArchetypeEntityCollection, TInlineAllocator<16>> NonPayloadCollections;
1080 Перебор — for (auto& It : Data)
1083   Вызывает It.Value.Fragments.GetAsNonTagGenericMultiArray(GenericMultiArray)
1085   Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(EntityManager, It.Value.TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(GenericMultiArray), EntityCollections)
1090   Если (!SparseTypes.IsEmpty())
1092     Вызывает NonPayloadCollections.Reserve(EntityCollections.Num())
1093     Перебор — for (const FMassArchetypeEntityCollectionWithPayload& WithPayload : EntityCollections)
1095       Вызывает NonPayloadCollections.Add(WithPayload.GetEntityCollection())
1097     Перебор — for (const UScriptStruct* SparseType : SparseTypes)
1099       Вызывает EntityManager.BatchAddSparseElementToEntities(NonPayloadCollections, SparseType)
1101     Вызывает NonPayloadCollections.Reset()
1104   Вызывает EntityManager.BatchAddFragmentInstancesForEntities(EntityCollections, FragmentsAffected, TagsAffected, It.Value.SharedFragmentValues)
1106   Вызывает GenericMultiArray.Reset()
1107   Вызывает EntityCollections.Reset()
```

<a id="sym-1459854"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1111 · function

```
void FMassCommandAddFragmentInstancesWithSharedFragments::Reset()
```

AST · строки 1111–1115

```
1113 Вызывает Data.Reset()
1114 Вызывает Super::Reset()
```

<a id="sym-1459855"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1118 · function

```
int32 FMassCommandAddFragmentInstancesWithSharedFragments::GetNumOperationsStat() const
```

AST · строки 1118–1126

```
1120 Объявляет — int32 TotalCount = 0;
1121 Перебор — for (const auto& KeyValue : Data)
1123   Обновляет TotalCount операцией += с KeyValue.Value.TargetEntities.Num()
1125 Возвращает TotalCount
```

<a id="sym-1459856"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::FPerSharedFragmentsHashData::FPerSharedFragmentsHashData

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1135 · function

```
FMassCommandAddFragmentInstancesWithSharedFragments::FPerSharedFragmentsHashData::FPerSharedFragmentsHashData(FMassArchetypeSharedFragmentValues && InSharedFragmentValues)
```

AST · строки 1135–1138

```
1136 Инициализирует — : SharedFragmentValues(MoveTemp(InSharedFragmentValues))
1137 Пустое тело функции.
```

<a id="sym-1459857"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::FPerSharedFragmentsHashData::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1140 · function

```
SIZE_T FMassCommandAddFragmentInstancesWithSharedFragments::FPerSharedFragmentsHashData::GetAllocatedSize() const
```

AST · строки 1140–1143

```
1142 Возвращает TargetEntities.GetAllocatedSize() + Fragments.GetAllocatedSize() + SharedFragmentValues.GetAllocatedSize()
```

<a id="sym-1459858"></a>

## FMassCommandAddFragmentInstancesWithSharedFragments::CategorizeElementType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1154 · function

```
void FMassCommandAddFragmentInstancesWithSharedFragments::CategorizeElementType()
```

AST · строки 1154–1169

```
1156 Операция — using FClean = UE::Mass::Clean<T>;
1157 Если (UE::Mass::CSparse<FClean>)
1159   Вызывает SparseTypes.Add(FClean::StaticStruct())
1161 Иначе
1161   Если (TIsDerivedFrom<FClean, FMassTag>::Value)
1163     Вызывает TagsAffected.Add(FClean::StaticStruct())
1165   Иначе
1167     Вызывает FragmentsAffected.Add(FClean::StaticStruct())
```

<a id="sym-1459859"></a>

## FMassCommandAddFragmentsInternal::FMassCommandAddFragmentsInternal

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1182 · function

```
FMassCommandAddFragmentsInternal::FMassCommandAddFragmentsInternal()
```

AST · строки 1182–1185

```
1183 Инициализирует — : Super(EMassCommandOperationType::Add DEBUG_NAME("AddFragments")) , FragmentsAffected(UE::Mass::Utils::ConstructFragmentBitSet<CheckTime, TTypes...>())
1185 Пустое тело функции.
```

<a id="sym-1459860"></a>

## FMassCommandAddFragmentsInternal::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1189 · function

```
bool FMassCommandAddFragmentsInternal::CheckBreakpoints(T Entity,TTypes...InFragments)
```

AST · строки 1189–1192

```
1191 Возвращает UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints(Entity, Forward<TTypes>(InFragments)...)
```

<a id="sym-1459861"></a>

## FMassCommandAddFragmentsInternal::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1196 · function

```
void FMassCommandAddFragmentsInternal::Run(FMassEntityManager & EntityManager)
```

AST · строки 1196–1202

```
1198 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddFragments_Execute)
1199 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1200 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
1201 Вызывает EntityManager.BatchChangeFragmentCompositionForEntities(EntityCollections, FragmentsAffected, FMassFragmentBitSet())
```

<a id="sym-1459862"></a>

## FMassCommandRemoveFragmentsInternal::FMassCommandRemoveFragmentsInternal

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1215 · function

```
FMassCommandRemoveFragmentsInternal::FMassCommandRemoveFragmentsInternal()
```

AST · строки 1215–1218

```
1216 Инициализирует — : Super(EMassCommandOperationType::Remove DEBUG_NAME("RemoveFragments")) , FragmentsAffected(UE::Mass::Utils::ConstructFragmentBitSet<CheckTime, TTypes...>())
1218 Пустое тело функции.
```

<a id="sym-1459863"></a>

## FMassCommandRemoveFragmentsInternal::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1222 · function

```
bool FMassCommandRemoveFragmentsInternal::CheckBreakpoints(T Entity,TTypes...InFragments)
```

AST · строки 1222–1225

```
1224 Возвращает UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(Entity, Forward<TTypes>(InFragments)...)
```

<a id="sym-1459864"></a>

## FMassCommandRemoveFragmentsInternal::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1229 · function

```
void FMassCommandRemoveFragmentsInternal::Run(FMassEntityManager & EntityManager)
```

AST · строки 1229–1235

```
1231 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandRemoveFragments_Execute)
1232 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1233 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
1234 Вызывает EntityManager.BatchChangeFragmentCompositionForEntities(EntityCollections, FMassFragmentBitSet(), FragmentsAffected)
```

<a id="sym-1459865"></a>

## FMassCommandChangeTags::FMassCommandChangeTags

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1248 · function

```
FMassCommandChangeTags::FMassCommandChangeTags()
```

AST · строки 1248–1250

```
1249 Инициализирует — : Super(EMassCommandOperationType::ChangeComposition DEBUG_NAME("ChangeTags"))
1250 Пустое тело функции.
```

<a id="sym-1459866"></a>

## FMassCommandChangeTags::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1259 · function

```
void FMassCommandChangeTags::Run(FMassEntityManager & EntityManager)
```

AST · строки 1259–1266

```
1261 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandChangeTags_Execute)
1262 Объявляет — TArray<FMassArchetypeEntityCollection> EntityCollections;
1263 Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, EntityCollections)
1265 Вызывает EntityManager.BatchChangeTagsForEntities(EntityCollections, TagsToAdd, TagsToRemove)
```

<a id="sym-1459867"></a>

## FMassCommandChangeTags::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1268 · function

```
SIZE_T FMassCommandChangeTags::GetAllocatedSize() const
```

AST · строки 1268–1271

```
1270 Возвращает TagsToAdd.GetAllocatedSize() + TagsToRemove.GetAllocatedSize() + Super::GetAllocatedSize()
```

<a id="sym-1459868"></a>

## FMassCommandAddTagsInternal::FMassCommandAddTagsInternal

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1284 · function

```
FMassCommandAddTagsInternal::FMassCommandAddTagsInternal()
```

AST · строки 1284–1290

```
1285 Инициализирует — : Super( EMassCommandOperationType::Add, UE::Mass::Utils::ConstructTagBitSet<CheckTime, TTypes...>(), {} DEBUG_NAME("AddTags"))
1290 Пустое тело функции.
```

<a id="sym-1459869"></a>

## FMassCommandRemoveTagsInternal::FMassCommandRemoveTagsInternal

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1305 · function

```
FMassCommandRemoveTagsInternal::FMassCommandRemoveTagsInternal()
```

AST · строки 1305–1311

```
1306 Инициализирует — : Super( EMassCommandOperationType::Remove, {}, UE::Mass::Utils::ConstructTagBitSet<CheckTime, TTypes...>() DEBUG_NAME("RemoveTags"))
1311 Пустое тело функции.
```

<a id="sym-1459870"></a>

## FMassCommandRemoveTagsInternal::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1315 · function

```
bool FMassCommandRemoveTagsInternal::CheckBreakpoints(T Entity,TTypes...InFragments)
```

AST · строки 1315–1318

```
1317 Возвращает UE::Mass::Debug::FBreakpoint::CheckFragmentRemoveBreakpoints(Entity, Forward<TTypes>(InFragments)...)
```

<a id="sym-1459871"></a>

## FMassCommandSwapTagsInternal::FMassCommandSwapTagsInternal

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1349 · function

```
FMassCommandSwapTagsInternal::FMassCommandSwapTagsInternal()
```

AST · строки 1349–1355

```
1350 Инициализирует — : Super( EMassCommandOperationType::ChangeComposition, UE::Mass::Utils::ConstructTagBitSet<CheckTime, TNew>(), UE::Mass::Utils::ConstructTagBitSet<CheckTime, TOld>() DEBUG_NAME("SwapTags"))
1355 Пустое тело функции.
```

<a id="sym-1459872"></a>

## FMassCommandAddFragmentInstances::FMassCommandAddFragmentInstances

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1401 · function

```
FMassCommandAddFragmentInstances::FMassCommandAddFragmentInstances(EMassCommandOperationType OperationType=EMassCommandOperationType::Set DEBUG_NAME_PARAM ("AddFragmentInstanceList"))
```

AST · строки 1401–1405

```
1402 Инициализирует — : Super(OperationType FORWARD_DEBUG_NAME_PARAM)
1404 Операция — (CategorizeElementType<TOthers>(), ...)
```

<a id="sym-1459873"></a>

## FMassCommandAddFragmentInstances::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1408 · function

```
void FMassCommandAddFragmentInstances::Add(FMassEntityHandle Entity,TInstances...InFragments)
```

AST · строки 1408–1412

```
1410 Вызывает Super::Add(Entity)
1411 Вызывает Fragments.Add(Forward<TInstances>(InFragments)...)
```

<a id="sym-1459874"></a>

## FMassCommandAddFragmentInstances::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1415 · function

```
bool FMassCommandAddFragmentInstances::CheckBreakpoints(const FMassEntityHandle Entity,TOthers...InFragments)
```

AST · строки 1415–1423

```
1420 Операция — using FCheckFn = bool(*)(const FMassEntityHandle&, const UScriptStruct*);
1421 Объявляет — const FCheckFn Check = &UE::Mass::Debug::FBreakpoint::CheckFragmentAddBreakpoints;
1422 Возвращает (Check(Entity, UE::Mass::Clean<TOthers>::StaticStruct()) || ...)
```

<a id="sym-1459875"></a>

## FMassCommandAddFragmentInstances::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1427 · function

```
void FMassCommandAddFragmentInstances::Reset()
```

AST · строки 1427–1431

```
1429 Вызывает Fragments.Reset()
1430 Вызывает Super::Reset()
```

<a id="sym-1459876"></a>

## FMassCommandAddFragmentInstances::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1433 · function

```
SIZE_T FMassCommandAddFragmentInstances::GetAllocatedSize() const
```

AST · строки 1433–1436

```
1435 Возвращает Super::GetAllocatedSize() + Fragments.GetAllocatedSize() + FragmentsAffected.GetAllocatedSize() + TagsAffected.GetAllocatedSize() + SparseTypes.GetAllocatedSize()
```

<a id="sym-1459877"></a>

## FMassCommandAddFragmentInstances::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1438 · function

```
void FMassCommandAddFragmentInstances::Run(FMassEntityManager & EntityManager)
```

AST · строки 1438–1469

```
1440 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandAddFragmentInstances_Execute)
1442 Объявляет — TArray<FStructArrayView, TInlineAllocator<8>> GenericMultiArray;
1443 Вызывает GenericMultiArray.Reserve(Fragments.GetNumArrays())
1446 Вызывает Fragments.GetAsNonTagGenericMultiArray(GenericMultiArray)
1448 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> EntityCollections;
1449 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(EntityManager, TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(GenericMultiArray), EntityCollections)
1454 Если (!SparseTypes.IsEmpty())
1456   Объявляет — TArray<FMassArchetypeEntityCollection, TInlineAllocator<16>> NonPayloadCollections;
1457   Вызывает NonPayloadCollections.Reserve(EntityCollections.Num())
1458   Перебор — for (const FMassArchetypeEntityCollectionWithPayload& WithPayload : EntityCollections)
1460     Вызывает NonPayloadCollections.Add(WithPayload.GetEntityCollection())
1462   Перебор — for (const UScriptStruct* SparseType : SparseTypes)
1464     Вызывает EntityManager.BatchAddSparseElementToEntities(NonPayloadCollections, SparseType)
1468 Вызывает EntityManager.BatchAddFragmentInstancesForEntities(EntityCollections, FragmentsAffected, TagsAffected)
```

<a id="sym-1459878"></a>

## FMassCommandAddFragmentInstances::CategorizeElementType

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1478 · function

```
void FMassCommandAddFragmentInstances::CategorizeElementType()
```

AST · строки 1478–1493

```
1480 Операция — using FClean = UE::Mass::Clean<T>;
1481 Если (UE::Mass::CSparse<FClean>)
1483   Вызывает SparseTypes.Add(FClean::StaticStruct())
1485 Иначе
1485   Если (TIsDerivedFrom<FClean, FMassTag>::Value)
1487     Вызывает TagsAffected.Add(FClean::StaticStruct())
1489   Иначе
1491     Вызывает FragmentsAffected.Add(FClean::StaticStruct())
```

<a id="sym-1459879"></a>

## FMassCommandBuildEntity::FMassCommandBuildEntity

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1513 · function

```
FMassCommandBuildEntity::FMassCommandBuildEntity()
```

AST · строки 1513–1516

```
1514 Инициализирует — : Super(EMassCommandOperationType::Create DEBUG_NAME("BuildEntity"))
1515 Пустое тело функции.
```

<a id="sym-1459880"></a>

## FMassCommandBuildEntity::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1519 · function

```
bool FMassCommandBuildEntity::CheckBreakpoints(TOthers...InFragments)
```

AST · строки 1519–1522

```
1521 Возвращает UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(Forward<TOthers>(InFragments)...)
```

<a id="sym-1459881"></a>

## FMassCommandBuildEntity::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1527 · function

```
void FMassCommandBuildEntity::Run(FMassEntityManager & EntityManager)
```

AST · строки 1527–1565

```
1529 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandBuildEntity_Execute)
1531 Объявляет — TArray<FStructArrayView, TInlineAllocator<8>> GenericMultiArray;
1532 Вызывает GenericMultiArray.Reserve(Super::Fragments.GetNumArrays())
1533 Вызывает Super::Fragments.GetAsNonTagGenericMultiArray(GenericMultiArray)
1535 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> EntityCollections;
1536 Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(EntityManager, Super::TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(GenericMultiArray), EntityCollections)
1539 Вызывает check(EntityCollections.Num() <= 1)
1540 Если (EntityCollections.Num())
1542   Если (Super::TagsAffected.IsEmpty())
1544     Вызывает EntityManager.BatchBuildEntities(EntityCollections[0], Super::FragmentsAffected, FMassArchetypeSharedFragmentValues())
1546   Иначе
1548     Объявляет — FMassElementBitSet Composition(Super::FragmentsAffected);
1549     Обновляет Composition операцией += с FMassElementBitSet(Super::TagsAffected)
1550     Вызывает EntityManager.BatchBuildEntities(EntityCollections[0], FMassArchetypeCompositionDescriptor(MoveTemp(Composition)), FMassArchetypeSharedFragmentValues())
1555   Если (!Super::SparseTypes.IsEmpty())
1557     Объявляет — TArray<FMassArchetypeEntityCollection> FreshCollections;
1558     Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, Super::TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, FreshCollections)
1559     Перебор — for (const UScriptStruct* SparseType : Super::SparseTypes)
1561       Вызывает EntityManager.BatchAddSparseElementToEntities(FreshCollections, SparseType)
```

<a id="sym-1459882"></a>

## FMassCommandBuildEntityWithSharedFragments::FMassCommandBuildEntityWithSharedFragments

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1593 · function

```
FMassCommandBuildEntityWithSharedFragments::FMassCommandBuildEntityWithSharedFragments()
```

AST · строки 1593–1596

```
1594 Инициализирует — : Super(EMassCommandOperationType::Create DEBUG_NAME("BuildEntityWithSharedFragments"))
1595 Пустое тело функции.
```

<a id="sym-1459883"></a>

## FMassCommandBuildEntityWithSharedFragments::CheckBreakpoints

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1599 · function

```
bool FMassCommandBuildEntityWithSharedFragments::CheckBreakpoints(TOthers...InFragments)
```

AST · строки 1599–1603

```
1602 Возвращает UE::Mass::Debug::FBreakpoint::CheckCreateEntityBreakpoints(Forward<TOthers>(InFragments)...)
```

<a id="sym-1459884"></a>

## FMassCommandBuildEntityWithSharedFragments::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1607 · function

```
void FMassCommandBuildEntityWithSharedFragments::Run(FMassEntityManager & EntityManager)
```

AST · строки 1607–1656

```
1609 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassCommandBuildEntityWithSharedFragments_Execute)
1611 Объявляет — constexpr int FragmentTypesCount = UE::Mass::TMultiTypeList<TOthers...>::Ordinal + 1;
1612 Объявляет — TArray<FStructArrayView, TInlineAllocator<8>> GenericMultiArray;
1613 Вызывает GenericMultiArray.Reserve(FragmentTypesCount)
1614 Объявляет — TArray<FMassArchetypeEntityCollectionWithPayload> EntityCollections;
1615 Объявляет — TArray<FMassArchetypeEntityCollection> FreshCollections;
1617 Перебор — for (auto& It : Super::Data)
1619   Вызывает It.Value.Fragments.GetAsNonTagGenericMultiArray(GenericMultiArray)
1621   Вызывает FMassArchetypeEntityCollectionWithPayload::CreateEntityRangesWithPayload(EntityManager, It.Value.TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates , FMassGenericPayloadView(GenericMultiArray), EntityCollections)
1623   Вызывает checkf(EntityCollections.Num() <= 1, TEXT("We expect TargetEntities to only contain archetype-less entities, ones that need to be \'built\'"))
1625   Если (EntityCollections.Num())
1627     Если (Super::TagsAffected.IsEmpty())
1629       Вызывает EntityManager.BatchBuildEntities(EntityCollections[0], Super::FragmentsAffected, It.Value.SharedFragmentValues)
1631     Иначе
1634       Объявляет — FMassElementBitSet Composition(Super::FragmentsAffected);
1635       Обновляет Composition операцией += с FMassElementBitSet(Super::TagsAffected)
1636       Обновляет Composition операцией += с It.Value.SharedFragmentValues.GetBitSet()
1637       Вызывает EntityManager.BatchBuildEntities(EntityCollections[0], FMassArchetypeCompositionDescriptor(MoveTemp(Composition)), It.Value.SharedFragmentValues)
1642     Если (!Super::SparseTypes.IsEmpty())
1644       Вызывает UE::Mass::Utils::CreateEntityCollections(EntityManager, It.Value.TargetEntities, FMassArchetypeEntityCollection::FoldDuplicates, FreshCollections)
1645       Перебор — for (const UScriptStruct* SparseType : Super::SparseTypes)
1647         Вызывает EntityManager.BatchAddSparseElementToEntities(FreshCollections, SparseType)
1649       Вызывает FreshCollections.Reset()
1653   Вызывает GenericMultiArray.Reset()
1654   Вызывает EntityCollections.Reset()
```

<a id="sym-1459885"></a>

## FMassDeferredCommand::FMassDeferredCommand

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1691 · function

```
FMassDeferredCommand::FMassDeferredCommand()
```

AST · строки 1691–1693

```
1692 Инициализирует — : Super(OpType DEBUG_NAME("BatchedDeferredCommand"))
1693 Пустое тело функции.
```

<a id="sym-1459886"></a>

## FMassDeferredCommand::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1695 · function

```
void FMassDeferredCommand::Add(FExecFunction && ExecFunction)
```

AST · строки 1695–1699

```
1697 Вызывает DeferredFunctions.Add(MoveTemp(ExecFunction))
1698 Записывает в bHasWork значение true
```

<a id="sym-1459887"></a>

## FMassDeferredCommand::Add

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1701 · function

```
void FMassDeferredCommand::Add(const FExecFunction & ExecFunction)
```

AST · строки 1701–1705

```
1703 Вызывает DeferredFunctions.Add(ExecFunction)
1704 Записывает в bHasWork значение true
```

<a id="sym-1459888"></a>

## FMassDeferredCommand::GetAllocatedSize

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1708 · function

```
SIZE_T FMassDeferredCommand::GetAllocatedSize() const
```

Возвращает результат DeferredFunctions.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1708–1711

```
1710 Возвращает DeferredFunctions.GetAllocatedSize()
```

<a id="sym-1459889"></a>

## FMassDeferredCommand::Run

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1713 · function

```
void FMassDeferredCommand::Run(FMassEntityManager & EntityManager)
```

AST · строки 1713–1721

```
1715 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MassDeferredCommand_Execute)
1717 Перебор — for (const FExecFunction& ExecFunction : DeferredFunctions)
1719   Вызывает ExecFunction(EntityManager)
```

<a id="sym-1459890"></a>

## FMassDeferredCommand::Reset

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1723 · function

```
void FMassDeferredCommand::Reset()
```

AST · строки 1723–1727

```
1725 Вызывает DeferredFunctions.Reset()
1726 Вызывает Super::Reset()
```

<a id="sym-1459891"></a>

## FMassDeferredCommand::GetNumOperationsStat

Source/Runtime/MassEntity/Public/MassCommands.h, строка 1730 · function

```
int32 FMassDeferredCommand::GetNumOperationsStat() const
```

Возвращает результат DeferredFunctions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1730–1733

```
1732 Возвращает DeferredFunctions.Num()
```

<a id="sym-1459892"></a>

## UE::Mass::Debug::FLoggingContext::FLoggingContext

Source/Runtime/MassEntity/Public/MassDebugLogging.h, строка 33 · function

```
UE::Mass::Debug::FLoggingContext::FLoggingContext(const FMassExecutionContext & InContext,bool bInLogEverythingWhenRecording=true)
```

AST · строки 33–38

```
34 Инициализирует — : DebugFragmentsView(InContext.GetFragmentView<FMassDebugLogFragment>()) , EntityListView(InContext.GetEntities()) , bLogEverythingWhenRecording(bInLogEverythingWhenRecording)
37 Пустое тело функции.
```

<a id="sym-1459893"></a>

## UE::Mass::Debug::FLoggingContext::ShouldLogEntity

Source/Runtime/MassEntity/Public/MassDebugLogging.h, строка 40 · function

```
bool UE::Mass::Debug::FLoggingContext::ShouldLogEntity(int32 EntityIndex,FColor * OutEntityColor=nullptr) const
```

AST · строки 40–54

```
42 Ветка препроцессора — #if ENABLE_VISUAL_LOG
43   Если (bLogEverythingWhenRecording && DebugFragmentsView.IsValidIndex(EntityIndex) && DebugFragmentsView[EntityIndex].LogOwner != nullptr && FVisualLogger::IsRecording())
48     Возвращает true
52 Возвращает EntityListView.IsValidIndex(EntityIndex) && IsDebuggingEntity(EntityListView[EntityIndex], OutEntityColor)
```

<a id="sym-1459894"></a>

## UE::Mass::Debug::FLoggingContext::GetLogOwner

Source/Runtime/MassEntity/Public/MassDebugLogging.h, строка 56 · function

```
const UObject * UE::Mass::Debug::FLoggingContext::GetLogOwner(int32 EntityIndex,const UObject * FallbackOwner=nullptr) const
```

AST · строки 56–61

```
58 Возвращает DebugFragmentsView.IsValidIndex(EntityIndex) ? DebugFragmentsView[EntityIndex].LogOwner.Get() : FallbackOwner
```

<a id="sym-1459895"></a>

## FMassGenericDebugEvent::FMassGenericDebugEvent

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 66 · function

```
FMassGenericDebugEvent::FMassGenericDebugEvent(const UObject * InContext=nullptr)
```

AST · строки 66–71

```
68 Инициализирует — : Context(InContext)
70 Пустое тело функции.
```

<a id="sym-1459896"></a>

## UE::Mass::Debug::DebugGetFragmentAccessString

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 120 · prototype

```
FString UE::Mass::Debug::DebugGetFragmentAccessString(EMassFragmentAccess Access)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458553)

<a id="sym-1459897"></a>

## UE::Mass::Debug::DebugOutputDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 121 · prototype

```
void UE::Mass::Debug::DebugOutputDescription(TConstArrayView<UMassProcessor * > Processors,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458554)

<a id="sym-1459898"></a>

## UE::Mass::Debug::HasDebugEntities

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 123 · prototype

```
bool UE::Mass::Debug::HasDebugEntities()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458558)

<a id="sym-1459899"></a>

## UE::Mass::Debug::IsDebuggingSingleEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 124 · prototype

```
bool UE::Mass::Debug::IsDebuggingSingleEntity()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458559)

<a id="sym-1459900"></a>

## UE::Mass::Debug::GetDebugEntitiesRange

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 131 · prototype

```
bool UE::Mass::Debug::GetDebugEntitiesRange(int32 & OutBegin,int32 & OutEnd)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458560)

Комментарий исходника

```
Populates OutBegin and OutEnd with entity index ranges as set by mass.debug.SetDebugEntityRange or
mass.debug.DebugEntity console commands.
@return whether any range has been configured.
```

<a id="sym-1459901"></a>

## UE::Mass::Debug::IsDebuggingEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 132 · prototype

```
bool UE::Mass::Debug::IsDebuggingEntity(FMassEntityHandle Entity,FColor * OutEntityColor=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458561)

<a id="sym-1459902"></a>

## UE::Mass::Debug::GetEntityDebugColor

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 133 · prototype

```
FColor UE::Mass::Debug::GetEntityDebugColor(FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458562)

<a id="sym-1459903"></a>

## UE::Mass::Debug::GetDebugDrawWorld

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 140 · prototype

```
UWorld * UE::Mass::Debug::GetDebugDrawWorld(const FMassExecutionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1459.md#sym-1458563) · [вариант 2](symbols-1459.md#sym-1458654)

Комментарий исходника

```
Fetches the right world to draw the debug drawing in, depending on the state of mass.debug.ServerPIEDebugDrawMode.
Makes sense only in PIE, nop for other cases. Will return nullptr if drawing shouldn't be attempted,
for example when mass.debug.ServerPIEDebugDrawMode = 1 and the call is on client.
```

<a id="sym-1459904"></a>

## UE::Mass::Debug::MassSeverityToMessageSeverity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 142 · function

```
EMessageSeverity::Type UE::Mass::Debug::MassSeverityToMessageSeverity(EMessageSeverity::Type OriginalSeverity,EMassDebugMessageSeverity MassSeverity)
```

AST · строки 142–153

```
144 Объявляет — static constexpr EMessageSeverity::Type ConversionMap[static_cast<int32>(EMassDebugMessageSeverity::MAX)] = { /*EMassDebugMessageSeverity::Error=*/EMessageSeverity::Error, /*EMassDebugMessageSeverity::Warning=*/EMessageSeverity::Warning, /*EMassDebugMessageSeverity::Info=*/EMessageSeverity::Info };
150 Возвращает MassSeverity == EMassDebugMessageSeverity::Default ? OriginalSeverity : ConversionMap[static_cast<int32>(MassSeverity)]
```

<a id="sym-1459905"></a>

## FMassDebugger::FEnvironment::FindBreakpointByHandle

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 170 · prototype

```
UE::Mass::Debug::FBreakpoint * FMassDebugger::FEnvironment::FindBreakpointByHandle(UE::Mass::Debug::FBreakpointHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458653)

<a id="sym-1459906"></a>

## FMassDebugger::FEnvironment::FEnvironment

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 180 · prototype

```
FMassDebugger::FEnvironment::FEnvironment(FMassEntityManager & InEntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458648)

<a id="sym-1459907"></a>

## FMassDebugger::FEnvironment::~FEnvironment

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 181 · prototype

```
FMassDebugger::FEnvironment::~FEnvironment()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458651)

<a id="sym-1459908"></a>

## FMassDebugger::FEnvironment::IsValid

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 183 · function

```
bool FMassDebugger::FEnvironment::IsValid() const
```

Возвращает результат EntityManager.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает EntityManager.IsValid()
```

<a id="sym-1459909"></a>

## FMassDebugger::FEnvironment::ClearBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 188 · prototype

```
void FMassDebugger::FEnvironment::ClearBreakpoints()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458652)

<a id="sym-1459910"></a>

## FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 191 · prototype

```
FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE(FOnBreakpointsChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1459911"></a>

## FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 192 · prototype

```
FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnEntitySelected,const FMassEntityManager &,const FMassEntityHandle)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-1459912"></a>

## FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 193 · prototype

```
FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnMassEntityManagerEvent,const FMassEntityManager &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1459913"></a>

## FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 194 · prototype

```
FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnEnvironmentEvent,const FEnvironment &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1459914"></a>

## FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 195 · prototype

```
FMassDebugger::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnDebugEvent,const FName,FConstStructView,const EMassDebugMessageSeverity)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-1459915"></a>

## FMassDebugger::GetProcessorQueries

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 197 · prototype

```
TConstArrayView<FMassEntityQuery * > FMassDebugger::GetProcessorQueries(const UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458576)

<a id="sym-1459916"></a>

## FMassDebugger::GetUpToDateProcessorQueries

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 200 · prototype

```
TConstArrayView<FMassEntityQuery * > FMassDebugger::GetUpToDateProcessorQueries(const FMassEntityManager & EntityManager,UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458577)

Комментарий исходника

```
fetches all queries registered for given Processor. Note that in order to get up to date information
 FMassEntityQuery::CacheArchetypes will be called on each query
```

<a id="sym-1459917"></a>

## FMassDebugger::GetQueryRequirements

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 202 · prototype

```
UE::Mass::Debug::FQueryRequirementsView FMassDebugger::GetQueryRequirements(const FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458578)

<a id="sym-1459918"></a>

## FMassDebugger::GetQueryExecutionRequirements

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 203 · prototype

```
void FMassDebugger::GetQueryExecutionRequirements(const FMassEntityQuery & Query,FMassExecutionRequirements & OutExecutionRequirements)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458579)

<a id="sym-1459919"></a>

## FMassDebugger::GetEntitiesMatchingQuery

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 204 · prototype

```
TArray<FMassEntityHandle> FMassDebugger::GetEntitiesMatchingQuery(const FMassEntityManager & EntityManager,const FMassEntityQuery & Query)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458580)

<a id="sym-1459920"></a>

## FMassDebugger::ForEachArchetype

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 206 · prototype

```
void FMassDebugger::ForEachArchetype(const FMassEntityManager & EntityManager,const UE::Mass::Debug::FArchetypeFunction & Function)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458581)

<a id="sym-1459921"></a>

## FMassDebugger::GetAllArchetypes

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 207 · prototype

```
TArray<FMassArchetypeHandle> FMassDebugger::GetAllArchetypes(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458582)

<a id="sym-1459922"></a>

## FMassDebugger::GetArchetypeComposition

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 208 · prototype

```
FMassArchetypeCompositionDescriptor FMassDebugger::GetArchetypeComposition(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458583)

<a id="sym-1459923"></a>

## FMassDebugger::GetArchetypeSparseElementsBitset

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 209 · prototype

```
FMassElementBitSet FMassDebugger::GetArchetypeSparseElementsBitset(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458584)

<a id="sym-1459924"></a>

## FMassDebugger::GetArchetypeTraceID

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 211 · prototype

```
uint64 FMassDebugger::GetArchetypeTraceID(const FMassArchetypeData & ArchetypeData)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458585)

<a id="sym-1459925"></a>

## FMassDebugger::GetArchetypeTraceID

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 212 · prototype

```
uint64 FMassDebugger::GetArchetypeTraceID(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458586)

<a id="sym-1459926"></a>

## FMassDebugger::GetEntitiesViewOfArchetype

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 214 · prototype

```
TConstArrayView<FMassEntityHandle> FMassDebugger::GetEntitiesViewOfArchetype(const FMassArchetypeData & ArchetypeData,const FMassArchetypeChunk & Chunk)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458587)

<a id="sym-1459927"></a>

## FMassDebugger::GetArchetypeData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 218 · prototype

```
const FMassArchetypeData * FMassDebugger::GetArchetypeData(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458588)

<a id="sym-1459928"></a>

## FMassDebugger::EnumerateChunks

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 219 · prototype

```
void FMassDebugger::EnumerateChunks(const FMassArchetypeData & Archetype,TFunctionRef<void (const FMassArchetypeChunk &)> Fn)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458589)

<a id="sym-1459929"></a>

## FMassDebugger::GetArchetypeEntityStats

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 221 · prototype

```
void FMassDebugger::GetArchetypeEntityStats(const FMassArchetypeHandle & ArchetypeHandle,UE::Mass::Debug::FArchetypeStats & OutStats)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458590)

<a id="sym-1459930"></a>

## FMassDebugger::GetArchetypeDebugNames

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 222 · prototype

```
const TConstArrayView<FName> FMassDebugger::GetArchetypeDebugNames(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458591)

<a id="sym-1459931"></a>

## FMassDebugger::GetEntitiesOfArchetype

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 223 · prototype

```
TArray<FMassEntityHandle> FMassDebugger::GetEntitiesOfArchetype(const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458592)

<a id="sym-1459932"></a>

## FMassDebugger::GetProcessingGraph

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 225 · prototype

```
TConstArrayView<UMassCompositeProcessor::FDependencyNode> FMassDebugger::GetProcessingGraph(const UMassCompositeProcessor & GraphOwner)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458593)

<a id="sym-1459933"></a>

## FMassDebugger::GetHostedProcessors

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 226 · prototype

```
TConstArrayView<TObjectPtr<UMassProcessor>> FMassDebugger::GetHostedProcessors(const UMassCompositeProcessor & GraphOwner)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458594)

<a id="sym-1459934"></a>

## FMassDebugger::GetSingleRequirementDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 228 · prototype

```
FString FMassDebugger::GetSingleRequirementDescription(const FMassFragmentRequirementDescription & Requirement)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458598)

<a id="sym-1459935"></a>

## FMassDebugger::GetRequirementsDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 229 · prototype

```
FString FMassDebugger::GetRequirementsDescription(const FMassFragmentRequirements & Requirements)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458595)

<a id="sym-1459936"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 230 · prototype

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements & Requirements,const FMassArchetypeHandle & ArchetypeHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458596)

<a id="sym-1459937"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 231 · prototype

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements & Requirements,const FMassElementBitSet & ArchetypeCompositionBitSet)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458597)

<a id="sym-1459938"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 232 · function

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements & Requirements,const FMassArchetypeCompositionDescriptor & ArchetypeComposition)
```

AST · строки 232–235

```
234 Возвращает GetArchetypeRequirementCompatibilityDescription(Requirements, ArchetypeComposition.GetElementsBitSet())
```

<a id="sym-1459939"></a>

## FMassDebugger::OutputArchetypeDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 237 · prototype

```
void FMassDebugger::OutputArchetypeDescription(FOutputDevice & Ar,const FMassArchetypeHandle & Archetype)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458599)

<a id="sym-1459940"></a>

## FMassDebugger::OutputEntityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 238 · prototype

```
void FMassDebugger::OutputEntityDescription(FOutputDevice & Ar,const FMassEntityManager & EntityManager,const int32 EntityIndex,const TCHAR * InPrefix=TEXT (""))
```

[Разбор связанной реализации](symbols-1459.md#sym-1458600)

<a id="sym-1459941"></a>

## FMassDebugger::OutputEntityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 239 · prototype

```
void FMassDebugger::OutputEntityDescription(FOutputDevice & Ar,const FMassEntityManager & EntityManager,const FMassEntityHandle Entity,const TCHAR * InPrefix=TEXT (""))
```

[Разбор связанной реализации](symbols-1459.md#sym-1458601)

<a id="sym-1459942"></a>

## FMassDebugger::SelectEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 241 · prototype

```
void FMassDebugger::SelectEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458602)

<a id="sym-1459943"></a>

## FMassDebugger::GetSelectedEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 242 · prototype

```
FMassEntityHandle FMassDebugger::GetSelectedEntity(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458603)

<a id="sym-1459944"></a>

## FMassDebugger::HighlightEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 244 · prototype

```
void FMassDebugger::HighlightEntity(const FMassEntityManager & EntityManager,const FMassEntityHandle EntityHandle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458604)

<a id="sym-1459945"></a>

## FMassDebugger::GetHighlightedEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 245 · prototype

```
FMassEntityHandle FMassDebugger::GetHighlightedEntity(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458605)

<a id="sym-1459946"></a>

## FMassDebugger::DebugEvent

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 256 · function

```
void FMassDebugger::DebugEvent(const FName EventName,FConstStructView Payload,const EMassDebugMessageSeverity SeverityOverride=EMassDebugMessageSeverity::Default)
```

Передаёт управление OnDebugEvent.Broadcast с аргументами EventName, Payload, SeverityOverride. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает OnDebugEvent.Broadcast(EventName, Payload, SeverityOverride)
```

<a id="sym-1459947"></a>

## FMassDebugger::DebugEvent

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 262 · function

```
void FMassDebugger::DebugEvent(TArgs &&...InArgs)
```

AST · строки 262–266

```
264 Вызывает DebugEvent(TMessage::StaticStruct()->GetFName() , FConstStructView::Make(TMessage(Forward<TArgs>(InArgs)...)))
```

<a id="sym-1459948"></a>

## FMassDebugger::RegisterEntityManager

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 272 · prototype

```
int32 FMassDebugger::RegisterEntityManager(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458607)

Комментарий исходника

```
Registers given EntityManager with the debugger, creating a new entry in ActiveEnvironments.
@return the index of newly created environment
```

<a id="sym-1459949"></a>

## FMassDebugger::UnregisterEntityManager

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 273 · prototype

```
void FMassDebugger::UnregisterEntityManager(FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458608)

<a id="sym-1459950"></a>

## FMassDebugger::IsEntityManagerInitialized

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 279 · prototype

```
bool FMassDebugger::IsEntityManagerInitialized(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458606)

Комментарий исходника

```
Confirms that the initialization state of the EntityManager is Initialized.
@return true if EntityManager is initialized, false otherwise
```

<a id="sym-1459951"></a>

## FMassDebugger::RegisterProcessorDataProvider

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 288 · prototype

```
void FMassDebugger::RegisterProcessorDataProvider(FName ProviderName,const TSharedRef<FMassEntityManager> & EntityManager,const UE::Mass::Debug::FProcessorProviderFunction & ProviderFunction)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458611)

Комментарий исходника

```
Registers the given ProviderFunction with the existing FEnvironment associated with the provided EntityManager.
If one doesn't exist yet, it will be created (i.e. will automatically call RegisterEntityManager() with the provided EntityManager).
The function will be called during data collection for the given FEnvironment.
NOTE: there's no UnregisterProcessorDataProvider, the registered providers will automatically get removed along with
the rest of the data associated with the relevant EntityManager as part of UnregisterEntityManager call.
```

<a id="sym-1459952"></a>

## FMassDebugger::GetEnvironments

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 290 · function

```
TConstArrayView<FEnvironment> FMassDebugger::GetEnvironments()
```

AST · строки 290–293

```
292 Возвращает ActiveEnvironments
```

<a id="sym-1459953"></a>

## FMassDebugger::FindEnvironmentForEntityManager

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 294 · prototype

```
FEnvironment * FMassDebugger::FindEnvironmentForEntityManager(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458613)

<a id="sym-1459954"></a>

## FMassDebugger::DoesArchetypeMatchRequirements

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 299 · prototype

```
bool FMassDebugger::DoesArchetypeMatchRequirements(const FMassArchetypeHandle & ArchetypeHandle,const FMassFragmentRequirements & Requirements,FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458614)

Комментарий исходника

```
Determines whether given Archetype matches given Requirements. In case of a mismatch description of failed conditions will be added to OutputDevice.
```

<a id="sym-1459955"></a>

## FMassDebugger::ShouldProcessorBreak

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 304 · prototype

```
UE::Mass::Debug::FBreakpointHandle FMassDebugger::ShouldProcessorBreak(const FMassEntityManager & EntityManager,const UMassProcessor * Processor,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458615)

Комментарий исходника

```
Checks if a processor should break on execute for a given entity. Returns the Id for the breakpoint if one is found, or 0.
```

<a id="sym-1459956"></a>

## FMassDebugger::HasAnyProcessorBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 309 · prototype

```
bool FMassDebugger::HasAnyProcessorBreakpoints(const FMassEntityManager & EntityManager,const UMassProcessor * Processor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458616)

Комментарий исходника

```
Checks if a processor has any breakpoints set for any entity.
```

<a id="sym-1459957"></a>

## FMassDebugger::ShouldBreakOnFragmentWrite

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 314 · prototype

```
UE::Mass::Debug::FBreakpointHandle FMassDebugger::ShouldBreakOnFragmentWrite(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458617)

Комментарий исходника

```
Checks if a break should be triggered for a processor that's about to write a given fragment on an entity. Returns the Id for the breakpoint if one is found (Invalid otherwise).
```

<a id="sym-1459958"></a>

## FMassDebugger::FindBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 319 · prototype

```
UE::Mass::Debug::FBreakpoint * FMassDebugger::FindBreakpoint(const FMassEntityManager & EntityManager,UE::Mass::Debug::FBreakpointHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458618)

Комментарий исходника

```
Find a breakpoint by Handle. Returns the pointer to the Breakpoint, or nullptr if none found.
```

<a id="sym-1459959"></a>

## FMassDebugger::GetBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 324 · prototype

```
TArray<UE::Mass::Debug::FBreakpoint> & FMassDebugger::GetBreakpoints(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458619)

Комментарий исходника

```
Get all the breakpoints for a given environment.
```

<a id="sym-1459960"></a>

## FMassDebugger::RefreshBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 329 · prototype

```
void FMassDebugger::RefreshBreakpoints()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458643)

Комментарий исходника

```
Refresh breakpoint flags after changes to breakpoint instances.
```

<a id="sym-1459961"></a>

## FMassDebugger::HasAnyFragmentWriteBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 335 · prototype

```
bool FMassDebugger::HasAnyFragmentWriteBreakpoints(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType=nullptr)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458620)

Комментарий исходника

```
Checks if there are any breakpoints set for writing a fragment for any entity
Use FragmentType = nullptr (default) to check for ANY fragment types.
```

<a id="sym-1459962"></a>

## FMassDebugger::CreateBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 340 · prototype

```
UE::Mass::Debug::FBreakpoint & FMassDebugger::CreateBreakpoint(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458621)

Комментарий исходника

```
Create a default-constructed breakpoint
```

<a id="sym-1459963"></a>

## FMassDebugger::SetProcessorBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 345 · prototype

```
void FMassDebugger::SetProcessorBreakpoint(const FMassEntityManager & EntityManager,TNotNull<const UMassProcessor * >,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458622)

Комментарий исходника

```
Sets a break to be triggered on processor execute for an entity.
```

<a id="sym-1459964"></a>

## FMassDebugger::SetFragmentWriteBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 350 · prototype

```
void FMassDebugger::SetFragmentWriteBreakpoint(const FMassEntityManager & EntityManager,TNotNull<const UScriptStruct * > FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458623)

Комментарий исходника

```
Sets a break to be triggered for a processor that's about to write a given fragment on an entity.
```

<a id="sym-1459965"></a>

## FMassDebugger::SetFragmentWriteBreakForSelectedEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 355 · prototype

```
void FMassDebugger::SetFragmentWriteBreakForSelectedEntity(const FMassEntityManager & EntityManager,TNotNull<const UScriptStruct * > FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458624)

Комментарий исходника

```
Sets or removes a break before a write to a given fragment on whichever entity is selected at the time.
```

<a id="sym-1459966"></a>

## FMassDebugger::SetBreakpointEnabled

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 360 · prototype

```
void FMassDebugger::SetBreakpointEnabled(UE::Mass::Debug::FBreakpointHandle Handle,bool bEnable)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458625)

Комментарий исходника

```
Enable or Disable a breakpoint with a given Id.
```

<a id="sym-1459967"></a>

## FMassDebugger::ClearProcessorBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 365 · prototype

```
void FMassDebugger::ClearProcessorBreakpoint(const FMassEntityManager & EntityManager,const UMassProcessor * Processor,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458626)

Комментарий исходника

```
Clears a breakpoint triggered on processor execute for an entity.
```

<a id="sym-1459968"></a>

## FMassDebugger::ClearAllProcessorBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 370 · prototype

```
void FMassDebugger::ClearAllProcessorBreakpoints(const FMassEntityManager & EntityManager,const UMassProcessor * Processor)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458627)

Комментарий исходника

```
Clears all breakpoints set for a given processor.
```

<a id="sym-1459969"></a>

## FMassDebugger::ClearFragmentWriteBreak

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 375 · prototype

```
void FMassDebugger::ClearFragmentWriteBreak(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458628)

Комментарий исходника

```
Clears a fragment write breakpoint for a given fragment type and entity.
```

<a id="sym-1459970"></a>

## FMassDebugger::ClearAllFragmentWriteBreak

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 380 · prototype

```
void FMassDebugger::ClearAllFragmentWriteBreak(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458629)

Комментарий исходника

```
Clears all write breakpoints set for a given fragment type.
```

<a id="sym-1459971"></a>

## FMassDebugger::ClearAllEntityBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 385 · prototype

```
void FMassDebugger::ClearAllEntityBreakpoints(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458630)

Комментарий исходника

```
Clears all breakpoints set for a given entity.
```

<a id="sym-1459972"></a>

## FMassDebugger::BreakOnFragmentWriteForSelectedEntity

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 391 · prototype

```
void FMassDebugger::BreakOnFragmentWriteForSelectedEntity(FName FragmentName)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458631)

Комментарий исходника

```
Sets a write breakpoint for the specified fragment on the selcected entity
@see SelectEntity
```

<a id="sym-1459973"></a>

## FMassDebugger::GetFragmentTypeFromName

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 396 · prototype

```
const UScriptStruct * FMassDebugger::GetFragmentTypeFromName(FName FragmentName)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458635)

Комментарий исходника

```
Gets the UScriptStruct type for fragment of the specified name.
```

<a id="sym-1459974"></a>

## FMassDebugger::GetFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 401 · prototype

```
TSharedPtr<FStructOnScope> FMassDebugger::GetFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458636)

Комментарий исходника

```
Finds the fragment data of the specified type in the entity data. Returns nullptr if not found.
```

<a id="sym-1459975"></a>

## FMassDebugger::GetFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 406 · prototype

```
bool FMassDebugger::GetFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458637)

Комментарий исходника

```
Finds the fragment data of the specified type in the entity data. Returns false if not found.
```

<a id="sym-1459976"></a>

## FMassDebugger::GetSharedFragmentValues

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 411 · prototype

```
const FMassArchetypeSharedFragmentValues & FMassDebugger::GetSharedFragmentValues(const FMassEntityManager & EntityManager,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458638)

Комментарий исходника

```
Get the shared fragment value container for this entity
```

<a id="sym-1459977"></a>

## FMassDebugger::GetSharedFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 416 · prototype

```
TSharedPtr<FStructOnScope> FMassDebugger::GetSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458639)

Комментарий исходника

```
Finds the shared fragment data of the specified type in the entity data. Returns nullptr if not found.
```

<a id="sym-1459978"></a>

## FMassDebugger::GetSharedFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 421 · prototype

```
bool FMassDebugger::GetSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458640)

Комментарий исходника

```
Finds the shared fragment data of the specified type in the entity data. Returns nullptr if not found.
```

<a id="sym-1459979"></a>

## FMassDebugger::GetConstSharedFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 426 · prototype

```
TSharedPtr<FStructOnScope> FMassDebugger::GetConstSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458641)

Комментарий исходника

```
Finds the const shared fragment data of the specified type in the entity data. Returns nullptr if not found.
```

<a id="sym-1459980"></a>

## FMassDebugger::GetConstSharedFragmentData

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 431 · prototype

```
bool FMassDebugger::GetConstSharedFragmentData(const FMassEntityManager & EntityManager,const UScriptStruct * FragmentType,FMassEntityHandle Entity,TSharedPtr<FStructOnScope> & OutStructData)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458642)

Комментарий исходника

```
Finds the const shared fragment data of the specified type in the entity data. Returns nullptr if not found.
```

<a id="sym-1459981"></a>

## FMassDebugger::ClearAllBreakpoints

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 436 · prototype

```
void FMassDebugger::ClearAllBreakpoints()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458632)

Комментарий исходника

```
Clears all breakpoints in all environments.
```

<a id="sym-1459982"></a>

## FMassDebugger::RemoveBreakpoint

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 441 · prototype

```
void FMassDebugger::RemoveBreakpoint(UE::Mass::Debug::FBreakpointHandle Handle)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458633)

Комментарий исходника

```
Remove a single breakpoint by Id
```

<a id="sym-1459983"></a>

## FMassDebugger::ShutdownDebugger

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 446 · prototype

```
void FMassDebugger::ShutdownDebugger()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458634)

Комментарий исходника

```
Destroy all debug environments and shutdown cleanly.
```

<a id="sym-1459984"></a>

## FMassDebugger::GetActiveEnvironmentChecked

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 455 · prototype

```
FEnvironment & FMassDebugger::GetActiveEnvironmentChecked(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458644)

<a id="sym-1459985"></a>

## FMassDebugger::GetActiveEnvironment

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 456 · prototype

```
FEnvironment * FMassDebugger::GetActiveEnvironment(const FMassEntityManager & EntityManager)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458646)

<a id="sym-1459986"></a>

## FMassDebugger::GetSingleRequirementDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 469 · function

```
FString FMassDebugger::GetSingleRequirementDescription(const FMassFragmentRequirementDescription &)
```

Возвращает результат TEXT с аргументами "[no debug information]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает TEXT("[no debug information]")
```

<a id="sym-1459987"></a>

## FMassDebugger::GetRequirementsDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 473 · function

```
FString FMassDebugger::GetRequirementsDescription(const FMassFragmentRequirements &)
```

Возвращает результат TEXT с аргументами "[no debug information]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает TEXT("[no debug information]")
```

<a id="sym-1459988"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 477 · function

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements &,const FMassArchetypeHandle &)
```

Возвращает результат TEXT с аргументами "[no debug information]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает TEXT("[no debug information]")
```

<a id="sym-1459989"></a>

## FMassDebugger::GetArchetypeRequirementCompatibilityDescription

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 481 · function

```
FString FMassDebugger::GetArchetypeRequirementCompatibilityDescription(const FMassFragmentRequirements &,const FMassArchetypeCompositionDescriptor &)
```

Возвращает результат TEXT с аргументами "[no debug information]". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает TEXT("[no debug information]")
```

<a id="sym-1459990"></a>

## UE::Mass::Debug::GetDebugDrawWorld

Source/Runtime/MassEntity/Public/MassDebugger.h, строка 489 · prototype

```
UWorld * UE::Mass::Debug::GetDebugDrawWorld(const FMassExecutionContext & Context)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1459.md#sym-1458563) · [вариант 2](symbols-1459.md#sym-1458654)

<a id="sym-1459991"></a>

## UE::Mass::Debug::FBreakpointHandle::FBreakpointHandle

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 32 · function

```
UE::Mass::Debug::FBreakpointHandle::FBreakpointHandle(int32 InHandle)
```

AST · строки 32–35

```
33 Инициализирует — : Handle(InHandle)
34 Пустое тело функции.
```

<a id="sym-1459992"></a>

## UE::Mass::Debug::FBreakpointHandle::FBreakpointHandle

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 37 · prototype

```
UE::Mass::Debug::FBreakpointHandle::FBreakpointHandle()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1459993"></a>

## UE::Mass::Debug::operator ==

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 39 · function

```
bool UE::Mass::Debug::operator ==(const FBreakpointHandle & A,const FBreakpointHandle & B)
```

Результат определяет оператор == для левого операнда A.Handle и правого операнда B.Handle.

AST · строки 39–42

```
41 Возвращает A.Handle == B.Handle
```

<a id="sym-1459994"></a>

## UE::Mass::Debug::FBreakpointHandle::IsValid

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 44 · function

```
bool UE::Mass::Debug::FBreakpointHandle::IsValid() const
```

Результат определяет оператор > для левого операнда Handle и правого операнда 0.

AST · строки 44–47

```
46 Возвращает Handle > 0
```

<a id="sym-1459995"></a>

## UE::Mass::Debug::FBreakpointHandle::operator bool

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 49 · function

```
UE::Mass::Debug::FBreakpointHandle::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает IsValid()
```

<a id="sym-1459996"></a>

## UE::Mass::Debug::FBreakpointHandle::CreateHandle

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 54 · function

```
FBreakpointHandle UE::Mass::Debug::FBreakpointHandle::CreateHandle()
```

AST · строки 54–58

```
56 Объявляет — static int32 LastHandle = 0;
57 Возвращает FBreakpointHandle{ ++LastHandle }
```

<a id="sym-1459997"></a>

## UE::Mass::Debug::FBreakpointHandle::Invalid

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 60 · function

```
FBreakpointHandle UE::Mass::Debug::FBreakpointHandle::Invalid()
```

Возвращает результат FBreakpointHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FBreakpointHandle()
```

<a id="sym-1459998"></a>

## UE::Mass::Debug::FBreakpoint::FBreakpoint

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 70 · prototype

```
UE::Mass::Debug::FBreakpoint::FBreakpoint()
```

[Разбор связанной реализации](symbols-1459.md#sym-1458656)

<a id="sym-1459999"></a>

## UE::Mass::Debug::FBreakpoint::TriggerTypeToString

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 85 · prototype

```
FString UE::Mass::Debug::FBreakpoint::TriggerTypeToString(FBreakpoint::ETriggerType InType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458660)

<a id="sym-1460000"></a>

## UE::Mass::Debug::FBreakpoint::StringToTriggerType

Source/Runtime/MassEntity/Public/MassDebuggerBreakpoints.h, строка 86 · prototype

```
bool UE::Mass::Debug::FBreakpoint::StringToTriggerType(const FString & InString,FBreakpoint::ETriggerType & OutType)
```

[Разбор связанной реализации](symbols-1459.md#sym-1458661)

