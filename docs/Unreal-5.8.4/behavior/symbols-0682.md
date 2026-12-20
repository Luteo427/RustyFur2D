# Записи 681001–682000

[По модулям](README.md) · [Предыдущий том](symbols-0681.md) · [Следующий том](symbols-0683.md)

<a id="sym-681001"></a>

## UMetaSoundSource::IsActivelyBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1948 · function

```
bool UMetaSoundSource::IsActivelyBuilding() const
```

AST · строки 1948–1951

```
1950 Возвращает bIsBuilderActive
```

<a id="sym-681002"></a>

## UMetaSoundSource::OnBeginActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1953 · function

```
void UMetaSoundSource::OnBeginActiveBuilder()
```

AST с фрагментами · строки 1953–1980

```
1955 Объявляет — using namespace Metasound::Frontend;
1962 Объявляет — const FGraphRegistryKey GraphKey = GetGraphRegistryKey();
1963 Если (GraphKey.IsValid())
1965   Вызывает FMetasoundFrontendRegistryContainer::Get()->WaitForAsyncGraphRegistration(GraphKey)
1968 Если (bIsBuilderActive)
1970   Вызывает UE_LOGF(LogMetaSound, Error, "OnBeginActiveBuilder() call while prior builder is still active. This may indicate that multiple builders are attempting to modify the MetaSound %ls concurrently.", *GetOwningAssetName())
1973 Записывает в bIsBuilderActive значение true
1979 Вызывает InvalidateCachedRuntimeInputData()
```

<a id="sym-681003"></a>

## UMetaSoundSource::OnFinishActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1982 · function

```
void UMetaSoundSource::OnFinishActiveBuilder()
```

Выполняет присваивание bIsBuilderActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1982–1985

```
1984 Записывает в bIsBuilderActive значение false
```

<a id="sym-681004"></a>

## UMetaSoundSource::SetDynamicGeneratorEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 1987 · function

```
TSharedPtr<Metasound::DynamicGraph::FDynamicOperatorTransactor> UMetaSoundSource::SetDynamicGeneratorEnabled(bool bInIsEnabled)
```

AST · строки 1987–2029

```
1989 Объявляет — using namespace Metasound;
1990 Объявляет — using namespace Metasound::DynamicGraph;
1992 Если (bInIsEnabled)
1994   Если (!DynamicTransactor.IsValid())
2003     Если (IsRegistered())
2005       Объявляет — TSharedPtr<const FGraph> CurrentGraph = FMetasoundFrontendRegistryContainer::Get()->GetGraph(GetGraphRegistryKey());
2007       Если (CurrentGraph.IsValid())
2009         Записывает в DynamicTransactor значение MakeShared<FDynamicOperatorTransactor>(*CurrentGraph)
2011       Иначе
2013         Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to get existing graph for dynamic metasound %ls. Initializing to empty graph.", *GetOwningAssetName())
2014         Записывает в DynamicTransactor значение MakeShared<FDynamicOperatorTransactor>()
2017     Иначе
2019       Записывает в DynamicTransactor значение MakeShared<FDynamicOperatorTransactor>()
2023 Иначе
2025   Вызывает DynamicTransactor.Reset()
2028 Возвращает DynamicTransactor
```

<a id="sym-681005"></a>

## UMetaSoundSource::GetDynamicGeneratorTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2031 · function

```
TSharedPtr<Metasound::DynamicGraph::FDynamicOperatorTransactor> UMetaSoundSource::GetDynamicGeneratorTransactor() const
```

AST · строки 2031–2034

```
2033 Возвращает DynamicTransactor
```

<a id="sym-681006"></a>

## UMetaSoundSource::CreateRuntimeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2036 · function

```
UMetaSoundSource::FRuntimeInput UMetaSoundSource::CreateRuntimeInput(const Metasound::Frontend::IDataTypeRegistry & Registry,const FMetasoundFrontendClassInput & Input,bool bCreateUObjectProxies,TArrayView<const FGuid> InPageOrder)
```

AST с фрагментами · строки 2036–2072

```
2038 Объявляет — using namespace Metasound;
2039 Объявляет — using namespace Metasound::Frontend;
2041 Объявляет — const TArray<FMetasoundFrontendClassInputDefault>& InputDefualts = Input.GetDefaults();
2042 Объявляет — const bool bIsPaged = InputDefualts.Num() != 1 || InputDefualts.Last().PageID != Frontend::DefaultPageID;
2044 Объявляет — const IDataTypeRegistryEntry* RegistryEntry = Registry.FindDataTypeRegistryEntry(Input.TypeName);
2045 Объявляет — const FMetasoundFrontendClassInputDefault* Default = FindPreferredPage(InputDefualts, InPageOrder);
2047 Вызывает UE_CLOGF(!RegistryEntry, LogMetaSound, Warning, "Failed to find data type '%ls' in registry. Assuming data type is not transmittable", *Input.TypeName.ToString())
2048 Вызывает UE_CLOGF(!Default, LogMetaSound, Error, "Failed to find default literal for parameter %ls", *Input.Name.ToString())
2050 Объявляет — const bool bIsTransmittable = RegistryEntry? RegistryEntry->GetDataTypeInfo().bIsTransmittable : false;
2052 Объявляет — const FAudioParameter DefaultParameter = SourcePrivate::MakeAudioParameter ( Registry , Input.Name , Input.TypeName , (Default)? Default->Literal : FMetasoundFrontendLiteral(Registry.CreateDefaultLiteral(Input.TypeName)) , bCreateUObjectProxies );
2061 Возвращает FRuntimeInput { Input.Name , Input.TypeName , Input.AccessType , DefaultParameter , bIsTransmittable #if WITH_EDITORONLY_DATA , bIsPaged #endif // #if WITH_EDITORONLY_DATA }
```

<a id="sym-681007"></a>

## UMetaSoundSource::CreateRuntimeInputMap

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2074 · function

```
Metasound::TSortedVertexNameMap<UMetaSoundSource::FRuntimeInput> UMetaSoundSource::CreateRuntimeInputMap(bool bCreateUObjectProxies,TArrayView<const FGuid> InPageOrder) const
```

AST · строки 2074–2122

```
2076 Объявляет — using namespace Metasound;
2077 Объявляет — using namespace Metasound::Frontend;
2079 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(UMetaSoundSource::CreateRuntimeInputMap)
2081 Объявляет — auto GetInputName = [](const FMetasoundFrontendClassInput& InInput) { return InInput.Name; };
2083 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
2084 Объявляет — const IInterfaceRegistry& InterfaceRegistry = IInterfaceRegistry::Get();
2086 Объявляет — const FMetasoundFrontendDocument& Doc = GetConstDocument();
2090 Объявляет — TSet<FVertexName> PrivateInputs;
2091 Перебор — for (const FMetasoundFrontendVersion& InterfaceVersion : Doc.Interfaces)
2093   Объявляет — FName RouterName;
2094   Если (IInterfaceRegistry::Get().FindInterfaceRouter(InterfaceVersion, RouterName))
2096     Если (RouterName != Audio::IParameterTransmitter::RouterName)
2098       Объявляет — FMetasoundFrontendInterface Interface;
2099       Вызывает InterfaceRegistry.FindInterface(InterfaceVersion, Interface)
2100       Вызывает Algo::Transform(Interface.Inputs, PrivateInputs, GetInputName)
2106 Объявляет — TSortedVertexNameMap<FRuntimeInput> PublicInputs;
2107 Перебор — for (const FMetasoundFrontendClassInput& Input : Doc.RootGraph.GetDefaultInterface().Inputs)
2109   Если (!PrivateInputs.Contains(Input.Name))
2111     Вызывает PublicInputs.Add(Input.Name, CreateRuntimeInput(DataTypeRegistry, Input, bCreateUObjectProxies, InPageOrder))
2116 Объявляет — FMetasoundFrontendClassInput ParameterPackInput = UMetasoundParameterPack::GetClassInput();
2117 Объявляет — const FMetasoundFrontendLiteral& DefaultLiteral = ParameterPackInput.FindConstDefaultChecked(Frontend::DefaultPageID);
2118 Объявляет — FAudioParameter ParameterPackDefaultParameter = SourcePrivate::MakeAudioParameter(DataTypeRegistry, ParameterPackInput.Name, ParameterPackInput.TypeName, DefaultLiteral, bCreateUObjectProxies) ;
2119 Вызывает PublicInputs.Add(ParameterPackInput.Name, FRuntimeInput{ParameterPackInput.Name, ParameterPackInput.TypeName, ParameterPackInput.AccessType, ParameterPackDefaultParameter, true /* bIsTransmittable */})
2121 Возвращает PublicInputs
```

<a id="sym-681008"></a>

## UMetaSoundSource::CreateRuntimeInputMap::__anon141d3d991102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2081 · function

```
UMetaSoundSource::CreateRuntimeInputMap::__anon141d3d991102(const FMetasoundFrontendClassInput& InInput)
```

Лямбда AST · строки 2081–2081

```
2081 Захват лямбды — []
2081 Возвращает InInput.Name
```

<a id="sym-681009"></a>

## UMetaSoundSource::CacheRuntimeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2124 · function

```
void UMetaSoundSource::CacheRuntimeInputData(TArrayView<const FGuid> InPageOrder)
```

AST · строки 2124–2162

```
2126 Объявляет — using namespace Metasound;
2127 Объявляет — using namespace Metasound::Frontend;
2129 Объявляет — constexpr bool bCreateUObjectProxies = true;
2130 Записывает в RuntimeInputData.InputMap значение CreateRuntimeInputMap(bCreateUObjectProxies, InPageOrder)
2142 Записывает в bIsPresetGraphInflationSupported значение false
2143 Если (const FPresetTemplate* PresetTemplate = RootMetasoundDocument.Template.GetPtr<FPresetTemplate>())
2145   Объявляет — auto IsOverriddenConstructorInput = [this, &PresetTemplate](const FMetasoundFrontendClassInput& Input) { if (const FRuntimeInput* RuntimeInput = RuntimeInputData.InputMap.Find(Input.Name)) { if (const FPresetVertexMetadata* VertexMetadata = PresetTemplate->FindConstVertexMetadata<FPresetVertexMetadata>(Input.NodeID)) { return VertexMetadata->bOverrideInheritedDefault && RuntimeInput->AccessType == EMetasoundFrontendVertexAccessType::Value; } } return false; };
2157   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = RootMetasoundDocument.RootGraph.GetDefaultInterface().Inputs;
2158   Записывает в bIsPresetGraphInflationSupported значение !Algo::AnyOf(Inputs, IsOverriddenConstructorInput)
2161 Вызывает RuntimeInputData.bIsValid.store(true)
```

<a id="sym-681010"></a>

## UMetaSoundSource::CacheRuntimeInputData::__anon141d3d991202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2146 · function

```
UMetaSoundSource::CacheRuntimeInputData::__anon141d3d991202(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 2146–2155

```
2145 Захват лямбды — [this, &PresetTemplate]
2147 Если (const FRuntimeInput* RuntimeInput = RuntimeInputData.InputMap.Find(Input.Name))
2149   Если (const FPresetVertexMetadata* VertexMetadata = PresetTemplate->FindConstVertexMetadata<FPresetVertexMetadata>(Input.NodeID))
2151     Возвращает VertexMetadata->bOverrideInheritedDefault && RuntimeInput->AccessType == EMetasoundFrontendVertexAccessType::Value
2154 Возвращает false
```

<a id="sym-681011"></a>

## UMetaSoundSource::InvalidateCachedRuntimeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2164 · function

```
void UMetaSoundSource::InvalidateCachedRuntimeInputData()
```

AST · строки 2164–2168

```
2166 Записывает в bIsPresetGraphInflationSupported значение false
2167 Вызывает RuntimeInputData.bIsValid.store(false)
```

<a id="sym-681012"></a>

## UMetaSoundSource::FindFirstNoninflatableSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2170 · function

```
const UMetaSoundSource & UMetaSoundSource::FindFirstNoninflatableSource(Metasound::FMetasoundEnvironment & InOutEnvironment,TFunctionRef<void (const UMetaSoundSource &)> OnTraversal) const
```

Границы Ctags · строки 2170–2183

```
2172 Объявляет — TArray<FGuid> GraphHierarchy;
2174 Объявляет — const UMetaSoundSource& FoundSource = FindFirstNoninflatableSourceInternal(GraphHierarchy, OnTraversal);
2176 Если (GraphHierarchy.Num())
2179   Вызывает InOutEnvironment.SetValue<TArray<FGuid>>(Metasound::CoreInterface::Environment::GraphHierarchy, MoveTemp(GraphHierarchy))
2182 Возвращает FoundSource
```

<a id="sym-681013"></a>

## UMetaSoundSource::FindFirstNoninflatableSourceInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2185 · function

```
const UMetaSoundSource & UMetaSoundSource::FindFirstNoninflatableSourceInternal(TArray<FGuid> & OutHierarchy,TFunctionRef<void (const UMetaSoundSource &)> OnTraversal) const
```

Границы Ctags · строки 2185–2220

```
2187 Объявляет — using namespace Metasound;
2188 Объявляет — using namespace Metasound::Frontend;
2190 Объявляет — const bool bIsDynamic = DynamicTransactor.IsValid();
2191 Если (!bIsDynamic && ConsoleVariables::bEnableExperimentalRuntimePresetGraphInflation && bIsPresetGraphInflationSupported)
2193   Если (ReferencedAssetClassObjects.Num() == 1)
2196     Объявляет — TObjectPtr<const UObject> BaseGraph = *ReferencedAssetClassObjects.CreateConstIterator();
2199     Объявляет — TObjectPtr<const UMetaSoundSource> BaseMetaSoundSource = Cast<const UMetaSoundSource>(BaseGraph);
2200     Если (ensure(BaseMetaSoundSource))
2203       Объявляет — FGuid ClassID;
2204       Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryGetAssetIDFromClassName(RootMetasoundDocument.RootGraph.Metadata.GetClassName(), ClassID))
2205       Вызывает OutHierarchy.Add(ClassID)
2207       Вызывает OnTraversal(*this)
2210       Возвращает BaseMetaSoundSource->FindFirstNoninflatableSourceInternal(OutHierarchy, OnTraversal)
2213   Иначе
2215     Вызывает UE_LOGF(LogMetaSound, Warning, "Attempt to reference parent of metasound preset failed due to unexpected number of reference asses (%d) from MetaSound Preset %ls", ReferencedAssetClassObjects.Num(), *GetOwningAssetName())
2219 Возвращает *this
```

<a id="sym-681014"></a>

## UMetaSoundSource::FindFirstNoninflatableGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2222 · function

```
TSharedPtr<const Metasound::IGraph> UMetaSoundSource::FindFirstNoninflatableGraph(UMetaSoundSource::FAudioParameterCollector & InOutParameterCollector,Metasound::FMetasoundEnvironment & InOutEnvironment) const
```

AST · строки 2222–2235

```
2224 Объявляет — using namespace Metasound;
2226 Объявляет — auto OnGraphInflation = [&InOutParameterCollector](const UMetaSoundSource& InInflatedSource) { // Any preset overrides on this object need to be baked in to the parameters InOutParameterCollector.CollectPresetOverrides(InInflatedSource.RootMetasoundDocument, InInflatedSource.RuntimeInputData.InputMap); };
2232 Объявляет — const UMetaSoundSource& NoninflatableSource = FindFirstNoninflatableSource(InOutEnvironment, OnGraphInflation);
2234 Возвращает FMetasoundFrontendRegistryContainer::Get()->GetGraph(NoninflatableSource.GetGraphRegistryKey())
```

<a id="sym-681015"></a>

## UMetaSoundSource::FindFirstNoninflatableGraph::__anon141d3d991302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundSource.cpp, строка 2227 · function

```
UMetaSoundSource::FindFirstNoninflatableGraph::__anon141d3d991302(const UMetaSoundSource& InInflatedSource)
```

Лямбда AST · строки 2227–2230

```
2226 Захват лямбды — [&InOutParameterCollector]
2229 Вызывает InOutParameterCollector.CollectPresetOverrides(InInflatedSource.RootMetasoundDocument, InInflatedSource.RuntimeInputData.InputMap)
```

<a id="sym-681016"></a>

## Metasound::FMetasoundUObjectRegistry::FMetasoundUObjectRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 26 · prototype

```
Metasound::FMetasoundUObjectRegistry::FMetasoundUObjectRegistry()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681017"></a>

## Metasound::FMetasoundUObjectRegistry::RegisterUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 28 · function

```
void Metasound::FMetasoundUObjectRegistry::RegisterUClass(TUniquePtr<IMetasoundUObjectRegistryEntry> && InEntry)
```

AST · строки 28–33

```
30 Операция — METASOUND_LLM_SCOPE
31 Вызывает Entries.Add(InEntry.Get())
32 Вызывает Storage.Add(MoveTemp(InEntry))
```

<a id="sym-681018"></a>

## Metasound::FMetasoundUObjectRegistry::IsRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 35 · function

```
bool Metasound::FMetasoundUObjectRegistry::IsRegisteredClass(UObject * InObject) const
```

AST · строки 35–38

```
37 Возвращает (nullptr != GetEntryByUObject(InObject))
```

<a id="sym-681019"></a>

## Metasound::FMetasoundUObjectRegistry::IsRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 40 · function

```
bool Metasound::FMetasoundUObjectRegistry::IsRegisteredClass(const UClass & InClass) const
```

AST · строки 40–53

```
42 Объявляет — auto IsChildClassOfRegisteredClass = [&](const IMetasoundUObjectRegistryEntry* Entry) { if (Entry) { return Entry->IsChildClass(&InClass); } return false; };
52 Возвращает FindEntryByPredicate(IsChildClassOfRegisteredClass) != nullptr
```

<a id="sym-681020"></a>

## Metasound::FMetasoundUObjectRegistry::IsRegisteredClass::__anon8bda332d0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 43 · function

```
Metasound::FMetasoundUObjectRegistry::IsRegisteredClass::__anon8bda332d0102(const IMetasoundUObjectRegistryEntry* Entry)
```

Лямбда AST · строки 43–50

```
42 Захват лямбды — [&]
44 Если (Entry)
46   Возвращает Entry->IsChildClass(&InClass)
49 Возвращает false
```

<a id="sym-681021"></a>

## Metasound::FMetasoundUObjectRegistry::GetObjectAsAssetBase

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 55 · function

```
FMetasoundAssetBase * Metasound::FMetasoundUObjectRegistry::GetObjectAsAssetBase(UObject * InObject) const
```

AST · строки 55–62

```
57 Если (const IMetasoundUObjectRegistryEntry* Entry = GetEntryByUObject(InObject))
59   Возвращает Entry->Cast(InObject)
61 Возвращает nullptr
```

<a id="sym-681022"></a>

## Metasound::FMetasoundUObjectRegistry::GetObjectAsAssetBase

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 64 · function

```
const FMetasoundAssetBase * Metasound::FMetasoundUObjectRegistry::GetObjectAsAssetBase(const UObject * InObject) const
```

AST · строки 64–71

```
66 Если (const IMetasoundUObjectRegistryEntry* Entry = GetEntryByUObject(InObject))
68   Возвращает Entry->Cast(InObject)
70 Возвращает nullptr
```

<a id="sym-681023"></a>

## Metasound::FMetasoundUObjectRegistry::IterateRegisteredUClasses

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 73 · function

```
void Metasound::FMetasoundUObjectRegistry::IterateRegisteredUClasses(TFunctionRef<void (UClass &)> InFunc,bool bAssetTypesOnly) const
```

AST · строки 73–88

```
75 Перебор — for (const IMetasoundUObjectRegistryEntry* Entry : Entries)
77   Если (Entry)
79     Если (!bAssetTypesOnly || Entry->IsAssetType())
81       Если (UClass* Class = Entry->GetUClass())
83         Вызывает InFunc(*Class)
```

<a id="sym-681024"></a>

## Metasound::FMetasoundUObjectRegistry::FindEntryByPredicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 91 · function

```
const IMetasoundUObjectRegistryEntry * Metasound::FMetasoundUObjectRegistry::FindEntryByPredicate(TFunctionRef<bool (const IMetasoundUObjectRegistryEntry *)> InPredicate) const
```

AST · строки 91–101

```
93 Объявляет — const IMetasoundUObjectRegistryEntry* const* Entry = Entries.FindByPredicate(InPredicate);
95 Если (nullptr == Entry)
97   Возвращает nullptr
100 Возвращает *Entry
```

<a id="sym-681025"></a>

## Metasound::FMetasoundUObjectRegistry::FindEntriesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 103 · function

```
TArray<const IMetasoundUObjectRegistryEntry * > Metasound::FMetasoundUObjectRegistry::FindEntriesByPredicate(TFunctionRef<bool (const IMetasoundUObjectRegistryEntry *)> InPredicate) const
```

AST · строки 103–110

```
105 Объявляет — TArray<const IMetasoundUObjectRegistryEntry*> FoundEntries;
107 Вызывает Algo::CopyIf(Entries, FoundEntries, InPredicate)
109 Возвращает FoundEntries
```

<a id="sym-681026"></a>

## Metasound::FMetasoundUObjectRegistry::GetEntryByUObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 112 · function

```
const IMetasoundUObjectRegistryEntry * Metasound::FMetasoundUObjectRegistry::GetEntryByUObject(const UObject * InObject) const
```

AST · строки 112–125

```
114 Объявляет — auto IsChildClassOfRegisteredClass = [&](const IMetasoundUObjectRegistryEntry* Entry) { if (nullptr == Entry) { return false; } return Entry->IsChildClass(InObject); };
124 Возвращает FindEntryByPredicate(IsChildClassOfRegisteredClass)
```

<a id="sym-681027"></a>

## Metasound::FMetasoundUObjectRegistry::GetEntryByUObject::__anon8bda332d0202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 115 · function

```
Metasound::FMetasoundUObjectRegistry::GetEntryByUObject::__anon8bda332d0202(const IMetasoundUObjectRegistryEntry* Entry)
```

Лямбда AST · строки 115–122

```
114 Захват лямбды — [&]
116 Если (nullptr == Entry)
118   Возвращает false
121 Возвращает Entry->IsChildClass(InObject)
```

<a id="sym-681028"></a>

## Metasound::IMetasoundUObjectRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundUObjectRegistry.cpp, строка 131 · function

```
IMetasoundUObjectRegistry & Metasound::IMetasoundUObjectRegistry::Get()
```

Границы Ctags · строки 131–135

```
133 Объявляет — static FMetasoundUObjectRegistry Registry;
134 Возвращает Registry
```

<a id="sym-681029"></a>

## Metasound::FWaveAsset::FWaveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWave.cpp, строка 24 · function

```
Metasound::FWaveAsset::FWaveAsset(const TSharedPtr<const Audio::IProxyData> & InInitData)
```

AST · строки 24–70

```
26 Если (InInitData.IsValid())
28   Если (InInitData->CheckTypeCast<FSoundWaveProxy>())
31     Записывает в SoundWaveProxy значение ConstCastSharedPtr<FSoundWaveProxy>(InInitData->GetAs<const FSoundWaveProxy>().AsShared().ToSharedPtr())
33     Если (ensureAlways(SoundWaveProxy.IsValid()))
35       Объявляет — TSharedRef<const FSoundWaveData> SoundWaveData = SoundWaveProxy->GetSoundWaveDataRef();
53       Если (0 == DisableMetasoundWaveAssetCachePriming)
55         Если (SoundWaveData->IsStreaming())
57           Если (SoundWaveData->GetNumChunks() > 1)
59             Если (FStreamingManagerCollection* StreamingMgr = IStreamingManager::Get_Concurrent())
61               Объявляет — IAudioStreamingManager& AudioStreamingMgr = StreamingMgr->GetAudioStreamingManager();
62               Вызывает AudioStreamingMgr.RequestChunk(SoundWaveData->AsShared(), 1, [](EAudioChunkLoadResult) {})
```

<a id="sym-681030"></a>

## Metasound::FWaveAsset::FWaveAsset::__anon3805077b0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWave.cpp, строка 62 · function

```
Metasound::FWaveAsset::FWaveAsset::__anon3805077b0102(EAudioChunkLoadResult)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Пустое тело функции.
```

<a id="sym-681031"></a>

## Metasound::FWaveAsset::IsSoundWaveValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWave.cpp, строка 72 · function

```
bool Metasound::FWaveAsset::IsSoundWaveValid() const
```

Возвращает результат SoundWaveProxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает SoundWaveProxy.IsValid()
```

<a id="sym-681032"></a>

## Metasound::FWaveInfoNodeOperator::FWaveInfoNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 42 · prototype

```
Metasound::FWaveInfoNodeOperator::FWaveInfoNodeOperator(const FOperatorSettings & InSettings,const FWaveAssetReadRef & InWaveAsset)
```

[Разбор связанной реализации](symbols-0682.md#sym-681040)

Комментарий исходника

```
ctor
```

<a id="sym-681033"></a>

## Metasound::FWaveInfoNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 45 · prototype

```
const FNodeClassMetadata & Metasound::FWaveInfoNodeOperator::GetNodeInfo()
```

[Разбор связанной реализации](symbols-0682.md#sym-681041)

Комментарий исходника

```
node interface
```

<a id="sym-681034"></a>

## Metasound::FWaveInfoNodeOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 46 · prototype

```
FVertexInterface Metasound::FWaveInfoNodeOperator::DeclareVertexInterface()
```

[Разбор связанной реализации](symbols-0682.md#sym-681043)

<a id="sym-681035"></a>

## Metasound::FWaveInfoNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 47 · prototype

```
TUniquePtr<IOperator> Metasound::FWaveInfoNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0682.md#sym-681044)

<a id="sym-681036"></a>

## Metasound::FWaveInfoNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 48 · prototype

```
void Metasound::FWaveInfoNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0682.md#sym-681045)

<a id="sym-681037"></a>

## Metasound::FWaveInfoNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 49 · prototype

```
void Metasound::FWaveInfoNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

[Разбор связанной реализации](symbols-0682.md#sym-681046)

<a id="sym-681038"></a>

## Metasound::FWaveInfoNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 50 · prototype

```
void Metasound::FWaveInfoNodeOperator::Execute()
```

[Разбор связанной реализации](symbols-0682.md#sym-681047)

<a id="sym-681039"></a>

## Metasound::FWaveInfoNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 51 · prototype

```
void Metasound::FWaveInfoNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

[Разбор связанной реализации](symbols-0682.md#sym-681048)

<a id="sym-681040"></a>

## Metasound::FWaveInfoNodeOperator::FWaveInfoNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 68 · function

```
Metasound::FWaveInfoNodeOperator::FWaveInfoNodeOperator(const FOperatorSettings & InSettings,const FWaveAssetReadRef & InWaveAsset)
```

AST · строки 68–75

```
69 Инициализирует — : WaveAsset(InWaveAsset) , DurationSeconds(FTimeWriteRef::CreateNew(0.0f)) , NameOutput(FStringWriteRef::CreateNew(TEXT(""))) , PathOutput(FStringWriteRef::CreateNew(TEXT("")))
74 Вызывает Execute()
```

<a id="sym-681041"></a>

## Metasound::FWaveInfoNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 77 · function

```
const FNodeClassMetadata & Metasound::FWaveInfoNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 77–99

```
79 Объявляет — auto InitNodeInfo = []() -> FNodeClassMetadata { FNodeClassMetadata Info; Info.ClassName = { Metasound::EngineNodes::Namespace, "Get Wave Duration", " " }; Info.MajorVersion = 1; Info.MinorVersion = 0; Info.DisplayName = METASOUND_LOCTEXT("MetasoundGetWaveInfo_ClassNodeDisplayName", "Get Wave Info"); Info.Description = METASOUND_LOCTEXT("GetWaveInfo_NodeDescription", "Returns the Info from the Wave Asset"), Info.Author = PluginAuthor; Info.PromptIfMissing = PluginNodeMissingPrompt; Info.DefaultInterface = DeclareVertexInterface(); Info.CategoryHierarchy.Emplace(NodeCategories::Debug); Info.Keywords = { METASOUND_LOCTEXT("WaveInfoNode_DurationKeyword", "Duration"), METASOUND_LOCTEXT("WaveInfoNode_NameKeyword", "Name"), METASOUND_LOCTEXT("WaveInfoNode_PathKeyword", "Path") }; return Info; };
96 Объявляет — static const FNodeClassMetadata Info = InitNodeInfo();
98 Возвращает Info
```

<a id="sym-681042"></a>

## Metasound::FWaveInfoNodeOperator::GetNodeInfo::__anon60b884ad0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 80 · function

```
FNodeClassMetadata Metasound::FWaveInfoNodeOperator::GetNodeInfo::__anon60b884ad0102()
```

Лямбда AST · строки 80–94

```
79 Захват лямбды — []
81 Объявляет — FNodeClassMetadata Info;
82 Записывает в Info.ClassName значение { Metasound::EngineNodes::Namespace, "Get Wave Duration", " " }
83 Записывает в Info.MajorVersion значение 1
84 Записывает в Info.MinorVersion значение 0
85 Записывает в Info.DisplayName значение METASOUND_LOCTEXT("MetasoundGetWaveInfo_ClassNodeDisplayName", "Get Wave Info")
86 Операция — Info.Description = METASOUND_LOCTEXT("GetWaveInfo_NodeDescription", "Returns the Info from the Wave Asset"), Info.Author = PluginAuthor
88 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
89 Записывает в Info.DefaultInterface значение DeclareVertexInterface()
90 Вызывает Info.CategoryHierarchy.Emplace(NodeCategories::Debug)
91 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("WaveInfoNode_DurationKeyword", "Duration"), METASOUND_LOCTEXT("WaveInfoNode_NameKeyword", "Name"), METASOUND_LOCTEXT("WaveInfoNode_PathKeyword", "Path") }
93 Возвращает Info
```

<a id="sym-681043"></a>

## Metasound::FWaveInfoNodeOperator::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 101 · function

```
FVertexInterface Metasound::FWaveInfoNodeOperator::DeclareVertexInterface()
```

AST · строки 101–116

```
103 Объявляет — using namespace WaveInfoNodeParameterNames;
104 Объявляет — static const FVertexInterface Interface( FInputVertexInterface( TInputDataVertex<FWaveAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamWaveAsset)) ), FOutputVertexInterface( TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(ParamDurationSeconds)), TOutputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamAssetName)), TOutputDataVertex<FString>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParamAssetPath)) ) );
115 Возвращает Interface
```

<a id="sym-681044"></a>

## Metasound::FWaveInfoNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 118 · function

```
TUniquePtr<IOperator> Metasound::FWaveInfoNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 118–127

```
120 Объявляет — using namespace WaveInfoNodeParameterNames;
122 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
124 Объявляет — FWaveAssetReadRef WaveAssetIn = InputData.GetOrCreateDefaultDataReadReference<FWaveAsset>(METASOUND_GET_PARAM_NAME(ParamWaveAsset), InParams.OperatorSettings);
126 Возвращает MakeUnique < FWaveInfoNodeOperator >(InParams.OperatorSettings, WaveAssetIn)
```

<a id="sym-681045"></a>

## Metasound::FWaveInfoNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 129 · function

```
void Metasound::FWaveInfoNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 129–133

```
131 Объявляет — using namespace WaveInfoNodeParameterNames;
132 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamWaveAsset), WaveAsset)
```

<a id="sym-681046"></a>

## Metasound::FWaveInfoNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 135 · function

```
void Metasound::FWaveInfoNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 135–142

```
138 Объявляет — using namespace WaveInfoNodeParameterNames;
139 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ParamDurationSeconds), DurationSeconds)
140 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamAssetName), NameOutput)
141 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParamAssetPath), PathOutput)
```

<a id="sym-681047"></a>

## Metasound::FWaveInfoNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 144 · function

```
void Metasound::FWaveInfoNodeOperator::Execute()
```

AST · строки 144–180

```
146 Объявляет — TSharedPtr<const FSoundWaveProxy> ProxyPtr = (*WaveAsset).GetWaveProxy();
147 Объявляет — TSharedPtr<const FSoundWaveData> DataPtr;
148 Если (ProxyPtr)
150   Записывает в DataPtr значение ProxyPtr->GetSoundWaveDataRef()
153 Если (SoundWaveData != DataPtr)
155   Записывает в SoundWaveData значение DataPtr
157   Если (SoundWaveData.IsValid() && (*WaveAsset).IsSoundWaveValid())
159     Записывает в *DurationSeconds значение FTime::FromSeconds(SoundWaveData->GetDuration())
161     Объявляет — FName AssetName = SoundWaveData->GetFName();
162     Записывает в *NameOutput значение AssetName.ToString()
164     Объявляет — FString FullPath;
165     Вызывает SoundWaveData->GetPackageName().AppendString(FullPath)
166     Если (!AssetName.IsNone())
168       Обновляет FullPath операцией += с TEXT(".")
169       Вызывает AssetName.AppendString(FullPath)
171     Записывает в *PathOutput значение FullPath
173   Иначе
175     Записывает в *DurationSeconds значение FTime::FromSeconds(0.0f)
176     Записывает в *NameOutput значение TEXT("")
177     Записывает в *PathOutput значение TEXT("")
```

<a id="sym-681048"></a>

## Metasound::FWaveInfoNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 182 · function

```
void Metasound::FWaveInfoNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает Execute()
```

<a id="sym-681049"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveInfoNode.cpp, строка 188 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FWaveInfoNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681050"></a>

## Metasound::WavePlayerOperatorPrivate::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 71 · function

```
FVertexInterface Metasound::WavePlayerOperatorPrivate::GetVertexInterface()
```

AST · строки 71–141

```
73 Объявляет — using namespace WavePlayerVertexNames;
76 Объявляет — FDataVertexMetadata InputLoopStartMetaData = METASOUND_GET_PARAM_METADATA(InputLoopStart);
77 Записывает в InputLoopStartMetaData.bIsAdvancedDisplay значение true
79 Объявляет — FDataVertexMetadata InputLoopDurationMetaData = METASOUND_GET_PARAM_METADATA(InputLoopDuration);
80 Записывает в InputLoopDurationMetaData.bIsAdvancedDisplay значение true
82 Объявляет — FDataVertexMetadata InputMaintainAudioSyncMetaData = METASOUND_GET_PARAM_METADATA(InputMaintainAudioSync);
83 Записывает в InputMaintainAudioSyncMetaData.bIsAdvancedDisplay значение true
85 Объявляет — FDataVertexMetadata OutputTriggerOnNearlyDoneMetaData = METASOUND_GET_PARAM_METADATA(OutputTriggerOnNearlyDone);
86 Записывает в OutputTriggerOnNearlyDoneMetaData.bIsAdvancedDisplay значение true
88 Объявляет — FDataVertexMetadata OutputTriggerOnCuePointMetaData = METASOUND_GET_PARAM_METADATA(OutputTriggerOnCuePoint);
89 Записывает в OutputTriggerOnCuePointMetaData.bIsAdvancedDisplay значение true
91 Объявляет — FDataVertexMetadata OutputCuePointIDMetaData = METASOUND_GET_PARAM_METADATA(OutputCuePointID);
92 Записывает в OutputCuePointIDMetaData.bIsAdvancedDisplay значение true
94 Объявляет — FDataVertexMetadata OutputCuePointLabelMetaData = METASOUND_GET_PARAM_METADATA(OutputCuePointLabel);
95 Записывает в OutputCuePointLabelMetaData.bIsAdvancedDisplay значение true
97 Объявляет — FDataVertexMetadata OutputPlaybackLocationMetaData = METASOUND_GET_PARAM_METADATA(OutputPlaybackLocation);
98 Записывает в OutputPlaybackLocationMetaData.bIsAdvancedDisplay значение true
101 Объявляет — FDataVertexMetadata OutputLoopRatioMetadata { METASOUND_GET_PARAM_TT(OutputLoopRatio), // description METASOUND_LOCTEXT("OutputLoopRatioNotPercentDisplayName", "Loop Ratio"), // display name true // Is Advanced Display };
108 Объявляет — FVertexInterface VertexInterface( FInputVertexInterface( TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerPlay)), TInputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputTriggerStop)), TInputDataVertex<FWaveAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputWaveAsset)), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputStartTime), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputPitchShift), 0.0f), TInputDataVertex<bool>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputLoop), false), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(InputLoopStart), InputLoopStartMetaData, 0.0f), TInputDataVertex<FTime>(METASOUND_GET_PARAM_NAME(InputLoopDuration), InputLoopDurationMetaData, -1.0f), TInputConstructorVertex<bool>(METASOUND_GET_PARAM_NAME(InputMaintainAudioSync), InputMaintainAudioSyncMetaData, false) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnPlay)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnDone)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME(OutputTriggerOnNearlyDone), OutputTriggerOnNearlyDoneMetaData), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputTriggerOnLooped)), TOutputDataVertex<FTrigger>(METASOUND_GET_PARAM_NAME(OutputTriggerOnCuePoint), OutputTriggerOnCuePointMetaData), TOutputDataVertex<int32>(METASOUND_GET_PARAM_NAME(OutputCuePointID), OutputCuePointIDMetaData), TOutputDataVertex<FString>(METASOUND_GET_PARAM_NAME(OutputCuePointLabel), OutputCuePointLabelMetaData), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME(OutputLoopRatio), OutputLoopRatioMetadata), TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME(OutputPlaybackLocation), OutputPlaybackLocationMetaData), TOutputDataVertex<FTime>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputPlaybackTime)) ) );
135 Перебор — for (const FOutputDataVertex& OutputDataVertex : AudioChannelConfigurationInfoType::GetAudioOutputs())
137   Вызывает VertexInterface.GetOutputInterface().Add(OutputDataVertex)
140 Возвращает VertexInterface
```

<a id="sym-681051"></a>

## Metasound::WavePlayerOperatorPrivate::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 144 · function

```
FNodeClassMetadata Metasound::WavePlayerOperatorPrivate::GetNodeInfo()
```

AST · строки 144–160

```
146 Объявляет — FNodeClassMetadata Info;
147 Записывает в Info.ClassName значение { Metasound::EngineNodes::Namespace, TEXT("Wave Player"), AudioChannelConfigurationInfoType::GetVariantName() }
148 Записывает в Info.MajorVersion значение 1
149 Записывает в Info.MinorVersion значение 1
150 Записывает в Info.DisplayName значение AudioChannelConfigurationInfoType::GetNodeDisplayName()
151 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_WavePlayerNodeDescription", "Plays a wave asset. The wave's channel configurations will be up or down mixed to match the wave players audio channel format.")
152 Записывает в Info.Author значение PluginAuthor
153 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
154 Записывает в Info.DefaultInterface значение GetVertexInterface<AudioChannelConfigurationInfoType>()
155 Записывает в Info.Keywords значение { METASOUND_LOCTEXT("WavePlayerSoundKeyword", "Sound"), METASOUND_LOCTEXT("WavePlayerCueKeyword", "Cue") }
159 Возвращает Info
```

<a id="sym-681052"></a>

## Metasound::FWavePlayerOperator::FWavePlayerOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 187 · function

```
Metasound::FWavePlayerOperator::FWavePlayerOperator(const FWavePlayerOpArgs & InArgs)
```

AST · строки 187–228

```
188 Инициализирует — : OperatorSettings(InArgs.Settings) , CostReporter(InArgs.CostReporter) , PlayTrigger(InArgs.PlayTrigger) , StopTrigger(InArgs.StopTrigger) , WaveAsset(InArgs.WaveAsset) , StartTime(InArgs.StartTime) , PitchShift(InArgs.PitchShift) , bLoop(InArgs.bLoop) , LoopStartTime(InArgs.LoopStartTime) , LoopDuration(InArgs.LoopDuration) , bMaintainAudioSync(InArgs.bMaintainAudioSync) , TriggerOnDone(FTriggerWriteRef::CreateNew(InArgs.Settings)) , TriggerOnNearlyDone(FTriggerWriteRef::CreateNew(InArgs.Settings)) , TriggerOnLooped(FTriggerWriteRef::CreateNew(InArgs.Settings)) , TriggerOnCuePoint(FTriggerWriteRef::CreateNew(InArgs.Settings)) , CuePointID(FInt32WriteRef::CreateNew(0)) , CuePointLabel(FStringWriteRef::CreateNew(TEXT(""))) , LoopPercent(FFloatWriteRef::CreateNew(0.0f)) , PlaybackLocation(FFloatWriteRef::CreateNew(0.0f)) , PlaybackTime(FTimeWriteRef::CreateNew(0.0))
209 Перебор — for (const FOutputDataVertex& OutputAudioVertex : InArgs.OutputAudioVertices)
211   Вызывает OutputAudioBufferVertexNames.Add(OutputAudioVertex.VertexName)
213   Объявляет — FAudioBufferWriteRef AudioBuffer = FAudioBufferWriteRef::CreateNew(InArgs.Settings);
214   Вызывает OutputAudioBuffers.Add(AudioBuffer)
218   Вызывает MultiChannelOutputView.Emplace(AudioBuffer->GetData(), AudioBuffer->Num())
221 Объявляет — const float SampleRate = InArgs.Settings.GetSampleRate();
222 Объявляет — const int32 NumChannels = OutputAudioBuffers.Num();
223 Объявляет — FSoundWaveProxyPlayer::FSettings PlayerSettings(SampleRate, NumChannels);
224 Записывает в PlayerSettings.MaxDecodeSizeFrames значение FMath::IsPowerOfTwo(MaxDecodeSizeInFrames) ? MaxDecodeSizeInFrames : FMath::RoundUpToPowerOfTwo(MaxDecodeSizeInFrames)
226 Записывает в PlayerSettings.bMaintainAudioSync значение bMaintainAudioSync
227 Записывает в ProxyPlayer значение FSoundWaveProxyPlayer::Create(PlayerSettings)
```

<a id="sym-681053"></a>

## Metasound::FWavePlayerOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 230 · function

```
void Metasound::FWavePlayerOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 230–243

```
232 Объявляет — using namespace WavePlayerVertexNames;
234 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerPlay), PlayTrigger)
235 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerStop), StopTrigger)
236 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputWaveAsset), WaveAsset)
237 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartTime), StartTime)
238 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputPitchShift), PitchShift)
239 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLoop), bLoop)
240 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLoopStart), LoopStartTime)
241 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLoopDuration), LoopDuration)
242 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(InputMaintainAudioSync), bMaintainAudioSync)
```

<a id="sym-681054"></a>

## Metasound::FWavePlayerOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 245 · function

```
void Metasound::FWavePlayerOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 245–266

```
247 Объявляет — using namespace WavePlayerVertexNames;
249 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnPlay), PlayTrigger)
250 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnDone), TriggerOnDone)
251 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnNearlyDone), TriggerOnNearlyDone)
252 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnLooped), TriggerOnLooped)
253 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnCuePoint), TriggerOnCuePoint)
254 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputCuePointID), CuePointID)
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputCuePointLabel), CuePointLabel)
256 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputLoopRatio), LoopPercent)
257 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputPlaybackLocation), PlaybackLocation)
258 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputPlaybackTime), PlaybackTime)
260 Вызывает check(OutputAudioBuffers.Num() == OutputAudioBufferVertexNames.Num())
262 Цикл — for (int32 i = 0; i < OutputAudioBuffers.Num(); i++)
264   Вызывает InOutVertexData.BindReadVertex(OutputAudioBufferVertexNames[i], OutputAudioBuffers[i])
```

<a id="sym-681055"></a>

## Metasound::FWavePlayerOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 268 · function

```
void Metasound::FWavePlayerOperator::Execute()
```

AST · строки 268–330

```
270 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FWavePlayerOperator::Execute)
273 Вызывает TriggerOnDone->AdvanceBlock()
274 Вызывает TriggerOnNearlyDone->AdvanceBlock()
275 Вызывает TriggerOnCuePoint->AdvanceBlock()
276 Вызывает TriggerOnLooped->AdvanceBlock()
279 Записывает в bDidWaveRenderThisBlock значение false
281 Ветка препроцессора — #if UE_USOUNDWAVE_HOT_RELOADING_ENABLED
286   Если (bIsPlaying && WaveAsset->IsSoundWaveValid() && CurrentSoundWaveData.IsValid() && ProxyPlayer.IsValid() && !ProxyPlayer->IsFinished())
288     Объявляет — const TSharedPtr<const FSoundWaveProxy> Proxy = WaveAsset->GetWaveProxy();
289     Если (Proxy.IsValid() && !Proxy->IsLatestData(CurrentSoundWaveData.Get()))
291       Объявляет — const float ResumeTimeSeconds = ProxyPlayer->GetCurrentPlaybackTimeSeconds();
292       Объявляет — const TSharedRef<const FSoundWaveData> NewData = Proxy->GetSoundWaveDataRef();
296       Если (ProxyPlayer->SetSoundWave(NewData))
298         Записывает в CurrentSoundWaveData значение NewData
299         Вызывает ProxyPlayer->SeekToTime(ResumeTimeSeconds)
301       Иначе
303         Записывает в bIsPlaying значение false
309 Если (ProxyPlayer.IsValid())
311   Вызывает ProxyPlayer->SetSpeed(CalculateSpeedFromPitchShift())
312   Вызывает ProxyPlayer->SetLoop(*bLoop, LoopStartTime->GetSeconds(), LoopDuration->GetSeconds())
313   Вызывает ExecuteSubblocks()
314   Записывает в *LoopPercent значение ProxyPlayer->GetLoopProgress()
315   Записывает в *PlaybackLocation значение ProxyPlayer->GetPlaybackProgress()
316   Записывает в *PlaybackTime значение FTime::FromSeconds(ProxyPlayer->GetCurrentPlaybackTimeSeconds())
318 Иначе
320   Записывает в *LoopPercent значение 0.0f
321   Записывает в *PlaybackLocation значение 0.0f
322   Записывает в *PlaybackTime значение FTime::FromSeconds(0.0f)
323   Вызывает ZeroFrameRange(0, OperatorSettings.GetNumFramesPerBlock())
326 Если (bDidWaveRenderThisBlock)
328   Вызывает CostReporter.SetRenderCost(1.f)
```

<a id="sym-681056"></a>

## Metasound::FWavePlayerOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 332 · function

```
void Metasound::FWavePlayerOperator::Reset(const IOperator::FResetParams & ResetParams)
```

AST · строки 332–366

```
334 Вызывает ensure(ProxyPlayer->GetOutputSampleRate() == ResetParams.OperatorSettings.GetSampleRate())
335 Вызывает ensure(ProxyPlayer->GetOutputNumChannels() == OutputAudioBuffers.Num())
336 Записывает в OperatorSettings значение ResetParams.OperatorSettings
338 Вызывает TriggerOnDone->Reset()
339 Вызывает TriggerOnNearlyDone->Reset()
340 Вызывает TriggerOnLooped->Reset()
341 Вызывает TriggerOnCuePoint->Reset()
343 Записывает в *CuePointID значение 0
344 Записывает в *CuePointLabel значение TEXT("")
345 Записывает в *LoopPercent значение 0.0f
346 Записывает в *PlaybackLocation значение 0.0f
347 Записывает в *PlaybackTime значение FTime(0.0)
348 Перебор — for (const FAudioBufferWriteRef& BufferRef : OutputAudioBuffers)
350   Вызывает BufferRef->Zero()
353 Объявляет — const float SampleRate = ResetParams.OperatorSettings.GetSampleRate();
354 Объявляет — const int32 NumChannels = OutputAudioBuffers.Num();
355 Объявляет — FSoundWaveProxyPlayer::FSettings PlayerSettings(SampleRate, NumChannels);
356 Записывает в PlayerSettings.MaxDecodeSizeFrames значение FMath::IsPowerOfTwo(MaxDecodeSizeInFrames) ? MaxDecodeSizeInFrames : FMath::RoundUpToPowerOfTwo(MaxDecodeSizeInFrames)
358 Записывает в PlayerSettings.bMaintainAudioSync значение bMaintainAudioSync
359 Вызывает ProxyPlayer->Reset(PlayerSettings)
361 Записывает в CurrentWaveAsset значение FWaveAsset()
363 Вызывает CurrentSoundWaveData.Reset()
364 Записывает в bIsPlaying значение false
365 Записывает в bDidWaveRenderThisBlock значение false
```

<a id="sym-681057"></a>

## Metasound::FWavePlayerOperator::ExecuteSubblocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 370 · function

```
void Metasound::FWavePlayerOperator::ExecuteSubblocks()
```

AST · строки 370–454

```
377 Объявляет — int32 PlayTrigIndex = 0;
378 Объявляет — int32 NextPlayFrame = 0;
379 Объявляет — const int32 NumPlayTrigs = PlayTrigger->NumTriggeredInBlock();
381 Объявляет — int32 StopTrigIndex = 0;
382 Объявляет — int32 NextStopFrame = 0;
383 Объявляет — const int32 NumStopTrigs = StopTrigger->NumTriggeredInBlock();
385 Объявляет — int32 CurrAudioFrame = 0;
386 Объявляет — int32 NextAudioFrame = 0;
387 Объявляет — const int32 LastAudioFrame = OperatorSettings.GetNumFramesPerBlock() - 1;
388 Объявляет — const int32 NoTrigger = OperatorSettings.GetNumFramesPerBlock() << 1;
390 Цикл с условием — while (NextAudioFrame < LastAudioFrame)
394   Если (PlayTrigIndex < NumPlayTrigs)
396     Записывает в NextPlayFrame значение (*PlayTrigger)[PlayTrigIndex]
398   Иначе
400     Записывает в NextPlayFrame значение NoTrigger
404   Если (StopTrigIndex < NumStopTrigs)
406     Записывает в NextStopFrame значение (*StopTrigger)[StopTrigIndex]
408   Иначе
410     Записывает в NextStopFrame значение NoTrigger
414   Записывает в NextAudioFrame значение FMath::Min(NextPlayFrame, NextStopFrame)
417   Если (NextAudioFrame == NoTrigger)
419     Записывает в NextAudioFrame значение OperatorSettings.GetNumFramesPerBlock()
423   Цикл с условием — while (CurrAudioFrame != NextAudioFrame)
425     Если (bIsPlaying)
427       Вызывает RenderFrameRange(CurrAudioFrame, NextAudioFrame)
429     Иначе
431       Вызывает ZeroFrameRange(CurrAudioFrame, NextAudioFrame)
433     Записывает в CurrAudioFrame значение NextAudioFrame
437   Если (CurrAudioFrame == NextPlayFrame)
439     Если (!StartPlaying())
441       Вызывает TriggerOnDone->TriggerFrame(CurrAudioFrame)
444     Операция — ++PlayTrigIndex
447   Если (CurrAudioFrame == NextStopFrame)
449     Записывает в bIsPlaying значение false
450     Вызывает TriggerOnDone->TriggerFrame(CurrAudioFrame)
451     Операция — ++StopTrigIndex
```

<a id="sym-681058"></a>

## Metasound::FWavePlayerOperator::RenderFrameRange

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 456 · function

```
void Metasound::FWavePlayerOperator::RenderFrameRange(int32 StartFrame,int32 EndFrame)
```

AST · строки 456–502

```
458 Объявляет — using namespace Audio;
460 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FWavePlayerOperator::RenderFrameRange)
462 Вызывает check(ProxyPlayer.IsValid())
463 Вызывает check(ProxyPlayer->IsPlayerValid())
464 Вызывает check(bIsPlaying)
465 Объявляет — const int32 NumFramesToGenerate = EndFrame - StartFrame;
468 Записывает в bDidWaveRenderThisBlock значение true
470 Объявляет — TArray<FSoundWaveProxyPlayer::FSourceEvent> SourceEvents;
471 Если (NumFramesToGenerate > 0)
473   Объявляет — Audio::FMultichannelBufferView OutputSlice = Audio::SliceMultichannelBufferView(MultiChannelOutputView, StartFrame, NumFramesToGenerate);
474   Вызывает ProxyPlayer->RenderMultiChannelAudio(StartFrame, OutputSlice, SourceEvents)
475   Записывает в bIsPlaying значение !ProxyPlayer->IsFinished()
478 Перебор — for (const FSoundWaveProxyPlayer::FSourceEvent& SourceEvent : SourceEvents)
480   Выбор ветви — switch (SourceEvent.Type)
482     Ветка FSoundWaveProxyPlayer::FSourceEvent::Loop
483       Вызывает TriggerOnLooped->TriggerFrame(SourceEvent.OutputFrameIndex)
484       Выходит из ближайшего цикла или switch — break;
485     Ветка FSoundWaveProxyPlayer::FSourceEvent::OnNearlyFinished
486       Вызывает TriggerOnNearlyDone->TriggerFrame(SourceEvent.OutputFrameIndex)
487       Выходит из ближайшего цикла или switch — break;
488     Ветка FSoundWaveProxyPlayer::FSourceEvent::OnFinished
489       Вызывает TriggerOnDone->TriggerFrame(SourceEvent.OutputFrameIndex)
490       Выходит из ближайшего цикла или switch — break;
491     Ветка FSoundWaveProxyPlayer::FSourceEvent::CuePoint
493       Вызывает check(ProxyPlayer->GetCuePoints().IsValidIndex(SourceEvent.CuePointIndex))
494       Объявляет — const FSoundWaveCuePoint& CuePoint = ProxyPlayer->GetCuePoints()[SourceEvent.CuePointIndex];
495       Записывает в *CuePointID значение CuePoint.CuePointID
496       Записывает в *CuePointLabel значение CuePoint.Label
497       Вызывает TriggerOnCuePoint->TriggerFrame(SourceEvent.OutputFrameIndex)
499       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-681059"></a>

## Metasound::FWavePlayerOperator::ZeroFrameRange

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 504 · function

```
void Metasound::FWavePlayerOperator::ZeroFrameRange(int32 StartFrame,int32 EndFrame)
```

AST · строки 504–515

```
506 Объявляет — const int32 NumFramesToZero = EndFrame - StartFrame;
507 Если (NumFramesToZero > 0)
509   Объявляет — Audio::FMultichannelBufferView OutputSlice = Audio::SliceMultichannelBufferView(MultiChannelOutputView, StartFrame, NumFramesToZero);
510   Перебор — for (TArrayView<float>& ChannelView : OutputSlice)
512     Вызывает FMemory::Memset(ChannelView.GetData(), 0, ChannelView.Num() * ChannelView.GetTypeSize())
```

<a id="sym-681060"></a>

## Metasound::FWavePlayerOperator::GetPitchShiftClamped

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 517 · function

```
float Metasound::FWavePlayerOperator::GetPitchShiftClamped() const
```

Возвращает результат FMath::Clamp с аргументами *PitchShift, -12.0f * MaxAbsPitchShiftInOctaves, 12.0f * MaxAbsPitchShiftInOctaves. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает FMath::Clamp(*PitchShift, -12.0f * MaxAbsPitchShiftInOctaves, 12.0f * MaxAbsPitchShiftInOctaves)
```

<a id="sym-681061"></a>

## Metasound::FWavePlayerOperator::CalculateSpeedFromPitchShift

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 522 · function

```
float Metasound::FWavePlayerOperator::CalculateSpeedFromPitchShift() const
```

AST · строки 522–525

```
524 Возвращает FMath::Pow(2.0f, GetPitchShiftClamped() / 12.0f)
```

<a id="sym-681062"></a>

## Metasound::FWavePlayerOperator::StartPlaying

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 527 · function

```
bool Metasound::FWavePlayerOperator::StartPlaying()
```

AST · строки 527–551

```
529 Вызывает check(ProxyPlayer.IsValid())
530 Записывает в CurrentWaveAsset значение *WaveAsset
534 Объявляет — const TSharedPtr<const FSoundWaveProxy> Proxy = CurrentWaveAsset.GetWaveProxy();
535 Если (!Proxy.IsValid())
537   Записывает в bIsPlaying значение false
538   Возвращает false
540 Объявляет — const TSharedRef<const FSoundWaveData> NewSoundWaveData = Proxy->GetSoundWaveDataRef();
541 Записывает в CurrentSoundWaveData значение NewSoundWaveData
542 Если (ProxyPlayer->SetSoundWave(NewSoundWaveData))
544   Вызывает ProxyPlayer->SetSpeed(CalculateSpeedFromPitchShift())
545   Вызывает ProxyPlayer->SetLoop(*bLoop, LoopStartTime->GetSeconds(), LoopDuration->GetSeconds())
546   Вызывает ProxyPlayer->SeekToTime(StartTime->GetSeconds())
549 Записывает в bIsPlaying значение ProxyPlayer.IsValid() && ProxyPlayer->IsPlayerValid() && !ProxyPlayer->IsFinished()
550 Возвращает bIsPlaying
```

<a id="sym-681063"></a>

## Metasound::FWavePlayerOperatorFactory::FWavePlayerOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 592 · function

```
Metasound::FWavePlayerOperatorFactory::FWavePlayerOperatorFactory(const TArray<FOutputDataVertex> & InOutputAudioVertices)
```

AST · строки 592–595

```
593 Инициализирует — : OutputAudioVertices(InOutputAudioVertices)
594 Пустое тело функции.
```

<a id="sym-681064"></a>

## Metasound::FWavePlayerOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 597 · function

```
TUniquePtr<IOperator> Metasound::FWavePlayerOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 597–620

```
599 Объявляет — using namespace WavePlayerVertexNames;
601 Объявляет — const FInputVertexInterfaceData& Inputs = InParams.InputData;
603 Объявляет — FWavePlayerOpArgs Args = { InParams.OperatorSettings, OutputAudioVertices, Inputs.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerPlay), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerStop), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<FWaveAsset>(METASOUND_GET_PARAM_NAME(InputWaveAsset), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputStartTime), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<float>(METASOUND_GET_PARAM_NAME(InputPitchShift), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputLoop), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputLoopStart), InParams.OperatorSettings), Inputs.GetOrCreateDefaultDataReadReference<FTime>(METASOUND_GET_PARAM_NAME(InputLoopDuration), InParams.OperatorSettings), Inputs.GetOrCreateDefaultValue<bool>(METASOUND_GET_PARAM_NAME(InputMaintainAudioSync), InParams.OperatorSettings), FNodeRenderCost(InParams.GraphRenderCost ? InParams.GraphRenderCost->AddNode(InParams.Node.GetInstanceID(), InParams.Environment) : FNodeRenderCost{}) };
619 Возвращает MakeUnique<FWavePlayerOperator>(Args)
```

<a id="sym-681065"></a>

## Metasound::TWavePlayerNode::TWavePlayerNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 630 · function

```
Metasound::TWavePlayerNode::TWavePlayerNode(const FNodeInitData & InInitData)
```

AST · строки 630–633

```
631 Инициализирует — : TWavePlayerNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, WavePlayerOperatorPrivate::GetVertexInterface<AudioChannelConfigurationInfoType>()), MakeShared<const FNodeClassMetadata>(CreateNodeClassMetadata()))
632 Пустое тело функции.
```

<a id="sym-681066"></a>

## Metasound::TWavePlayerNode::TWavePlayerNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 635 · function

```
Metasound::TWavePlayerNode::TWavePlayerNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 635–639

```
636 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MakeOperatorFactoryRef<FWavePlayerOperatorFactory>(AudioChannelConfigurationInfoType::GetAudioOutputs()))
638 Пустое тело функции.
```

<a id="sym-681067"></a>

## Metasound::TWavePlayerNode::~TWavePlayerNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 642 · prototype

```
Metasound::TWavePlayerNode::~TWavePlayerNode()
```

Явное объявление · строки 642–642

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681068"></a>

## Metasound::TWavePlayerNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 644 · function

```
FNodeClassMetadata Metasound::TWavePlayerNode::CreateNodeClassMetadata()
```

AST · строки 644–647

```
646 Возвращает WavePlayerOperatorPrivate::GetNodeInfo<AudioChannelConfigurationInfoType>()
```

<a id="sym-681069"></a>

## Metasound::TWavePlayerNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 649 · function

```
FOperatorFactorySharedRef Metasound::TWavePlayerNode::GetDefaultOperatorFactory() const
```

AST · строки 649–652

```
651 Возвращает Factory
```

<a id="sym-681070"></a>

## Metasound::FMonoAudioChannelConfigurationInfo::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 660 · function

```
FText Metasound::FMonoAudioChannelConfigurationInfo::GetNodeDisplayName()
```

AST · строки 660–660

```
660 Возвращает METASOUND_LOCTEXT("Metasound_WavePlayerMonoNodeDisplayName", "Wave Player (1.0, Mono)")
```

<a id="sym-681071"></a>

## Metasound::FMonoAudioChannelConfigurationInfo::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 661 · function

```
FName Metasound::FMonoAudioChannelConfigurationInfo::GetVariantName()
```

AST · строки 661–661

```
661 Возвращает Metasound::EngineNodes::MonoVariant
```

<a id="sym-681072"></a>

## Metasound::FMonoAudioChannelConfigurationInfo::GetAudioOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 663 · function

```
TArray<FOutputDataVertex> Metasound::FMonoAudioChannelConfigurationInfo::GetAudioOutputs()
```

AST · строки 663–669

```
665 Объявляет — using namespace WavePlayerVertexNames;
666 Возвращает { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioMono)) }
```

<a id="sym-681073"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 672 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FMonoWavePlayerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681074"></a>

## Metasound::FStereoAudioChannelConfigurationInfo::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 676 · function

```
FText Metasound::FStereoAudioChannelConfigurationInfo::GetNodeDisplayName()
```

AST · строки 676–676

```
676 Возвращает METASOUND_LOCTEXT("Metasound_WavePlayerStereoNodeDisplayName", "Wave Player (2.0, Stereo)")
```

<a id="sym-681075"></a>

## Metasound::FStereoAudioChannelConfigurationInfo::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 677 · function

```
FName Metasound::FStereoAudioChannelConfigurationInfo::GetVariantName()
```

AST · строки 677–677

```
677 Возвращает Metasound::EngineNodes::StereoVariant
```

<a id="sym-681076"></a>

## Metasound::FStereoAudioChannelConfigurationInfo::GetAudioOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 679 · function

```
TArray<FOutputDataVertex> Metasound::FStereoAudioChannelConfigurationInfo::GetAudioOutputs()
```

AST · строки 679–686

```
681 Объявляет — using namespace WavePlayerVertexNames;
682 Возвращает { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioRight)) }
```

<a id="sym-681077"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 689 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FStereoWavePlayerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681078"></a>

## Metasound::FQuadAudioChannelConfigurationInfo::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 693 · function

```
FText Metasound::FQuadAudioChannelConfigurationInfo::GetNodeDisplayName()
```

AST · строки 693–693

```
693 Возвращает METASOUND_LOCTEXT("Metasound_WavePlayerQuadNodeDisplayName", "Wave Player (4.0, Quad)")
```

<a id="sym-681079"></a>

## Metasound::FQuadAudioChannelConfigurationInfo::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 694 · function

```
FName Metasound::FQuadAudioChannelConfigurationInfo::GetVariantName()
```

AST · строки 694–694

```
694 Возвращает Metasound::EngineNodes::QuadVariant
```

<a id="sym-681080"></a>

## Metasound::FQuadAudioChannelConfigurationInfo::GetAudioOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 696 · function

```
TArray<FOutputDataVertex> Metasound::FQuadAudioChannelConfigurationInfo::GetAudioOutputs()
```

AST · строки 696–705

```
698 Объявляет — using namespace WavePlayerVertexNames;
699 Возвращает { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontRight)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideRight)) }
```

<a id="sym-681081"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 708 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FQuadWavePlayerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681082"></a>

## Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 712 · function

```
FText Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetNodeDisplayName()
```

AST · строки 712–712

```
712 Возвращает METASOUND_LOCTEXT("Metasound_WavePlayerFiveDotOneNodeDisplayName", "Wave Player (5.1, Surround)")
```

<a id="sym-681083"></a>

## Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 713 · function

```
FName Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetVariantName()
```

AST · строки 713–713

```
713 Возвращает Metasound::EngineNodes::FiveDotOneVariant
```

<a id="sym-681084"></a>

## Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetAudioOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 715 · function

```
TArray<FOutputDataVertex> Metasound::FFiveDotOneAudioChannelConfigurationInfo::GetAudioOutputs()
```

AST · строки 715–726

```
717 Объявляет — using namespace WavePlayerVertexNames;
718 Возвращает { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontRight)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontCenter)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLowFrequency)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideRight)) }
```

<a id="sym-681085"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 729 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FFiveDotOneWavePlayerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681086"></a>

## Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 733 · function

```
FText Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetNodeDisplayName()
```

AST · строки 733–733

```
733 Возвращает METASOUND_LOCTEXT("Metasound_WavePlayerSevenDotOneNodeDisplayName", "Wave Player (7.1, Surround)")
```

<a id="sym-681087"></a>

## Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 734 · function

```
FName Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetVariantName()
```

AST · строки 734–734

```
734 Возвращает Metasound::EngineNodes::SevenDotOneVariant
```

<a id="sym-681088"></a>

## Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetAudioOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 736 · function

```
TArray<FOutputDataVertex> Metasound::FSevenDotOneAudioChannelConfigurationInfo::GetAudioOutputs()
```

AST · строки 736–749

```
738 Объявляет — using namespace WavePlayerVertexNames;
739 Возвращает { TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontRight)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioFrontCenter)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioLowFrequency)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioSideRight)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioBackLeft)), TOutputDataVertex<FAudioBuffer>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutputAudioBackRight)) }
```

<a id="sym-681089"></a>

## Metasound::METASOUND_REGISTER_NODE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWavePlayerNode.cpp, строка 752 · prototype

```
Metasound::METASOUND_REGISTER_NODE(FSevenDotOneWavePlayerNode)
```

[Одноимённые определения макроса](macros.md#macro-1543)

<a id="sym-681090"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 32 · function

```
const FVertexInterface & Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 32–55

```
34 Объявляет — using namespace WaveTable;
35 Объявляет — using namespace WaveTableBankEvaluateNode;
37 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FWaveTableBankAsset>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTableBankEval_BankParam)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTableBankEval_InputParam), 0.0f), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTableBankEval_IndexParam), 0.0f), TInputDataVertex<FEnumWaveTableInterpolationMode>("Interpolation", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableBankEvaluateNode_InterpDescription", "How interpolation occurs between WaveTable values."), LOCTEXT("MetasoundWaveTableBankEvaluateNode_Interp", "Interpolation"), true /* bIsAdvancedDisplay */ }, static_cast<int32>(FWaveTableSampler::EInterpolationMode::Linear)) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTableBankEval_OutParam)) ) );
54 Возвращает DefaultInterface
```

<a id="sym-681091"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 57 · function

```
const FNodeClassMetadata & Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 57–83

```
59 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableBankEvaluate", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableBankEvaluateNode_Name", "Evaluate WaveTableBank"), LOCTEXT("MetasoundWaveTableBankEvaluateNode_Description", "Evaluates a WaveTableBank's given entires for a given input value, linearly interpolating inline between using the provided index. More performant " "than using 'WaveTableGet' and using the 'WaveTableEvaluate' nodes as no resulting WaveTable is generated any time the input float index is changed."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Envelopes, METASOUND_LOCTEXT("WaveTableBankEvaluateCurveKeyword", "Curve") }, { } }; return Metadata; };
81 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
82 Возвращает Metadata
```

<a id="sym-681092"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetNodeInfo::__anon74aa7a9c0102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 60 · function

```
FNodeClassMetadata Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::GetNodeInfo::__anon74aa7a9c0102()
```

Лямбда AST · строки 60–79

```
59 Захват лямбды — []
61 Объявляет — FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableBankEvaluate", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableBankEvaluateNode_Name", "Evaluate WaveTableBank"), LOCTEXT("MetasoundWaveTableBankEvaluateNode_Description", "Evaluates a WaveTableBank's given entires for a given input value, linearly interpolating inline between using the provided index. More performant " "than using 'WaveTableGet' and using the 'WaveTableEvaluate' nodes as no resulting WaveTable is generated any time the input float index is changed."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Envelopes, METASOUND_LOCTEXT("WaveTableBankEvaluateCurveKeyword", "Curve") }, { } };
78 Возвращает Metadata
```

<a id="sym-681093"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 85 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 85–97

```
87 Объявляет — using namespace WaveTable;
89 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
91 Объявляет — FWaveTableBankAssetReadRef InWaveTableReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTableBankAsset>("WaveTableBank", InParams.OperatorSettings);
92 Объявляет — FFloatReadRef InInputReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("Input", InParams.OperatorSettings);
93 Объявляет — FFloatReadRef InIndexReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("Index", InParams.OperatorSettings);
94 Объявляет — FEnumWaveTableInterpModeReadRef InInterpReadRef = InputData.GetOrCreateDefaultDataReadReference<FEnumWaveTableInterpolationMode>("Interpolation", InParams.OperatorSettings);
96 Возвращает MakeUnique<FMetasoundWaveTableBankEvaluateNodeOperator>(InParams, InWaveTableReadRef, InInputReadRef, InIndexReadRef, InInterpReadRef)
```

<a id="sym-681094"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::FMetasoundWaveTableBankEvaluateNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 99 · function

```
Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::FMetasoundWaveTableBankEvaluateNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableBankAssetReadRef & InWaveTableBankReadRef,const FFloatReadRef & InInputReadRef,const FFloatReadRef & InIndexReadRef,const FEnumWaveTableInterpModeReadRef & InInterpModeReadRef)
```

AST · строки 99–112

```
105 Инициализирует — : WaveTableBankReadRef(InWaveTableBankReadRef) , InputReadRef(InInputReadRef) , IndexReadRef(InIndexReadRef) , InterpModeReadRef(InInterpModeReadRef) , OutWriteRef(TDataWriteReferenceFactory<float>::CreateAny(InParams.OperatorSettings))
111 Вызывает Reset(InParams)
```

<a id="sym-681095"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::~FMetasoundWaveTableBankEvaluateNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 114 · prototype

```
Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::~FMetasoundWaveTableBankEvaluateNodeOperator()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681096"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 116 · function

```
void Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–123

```
118 Объявляет — using namespace WaveTableBankEvaluateNode;
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveTableBankEval_BankParam), WaveTableBankReadRef)
120 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveTableBankEval_InputParam), InputReadRef)
121 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveTableBankEval_IndexParam), IndexReadRef)
122 Вызывает InOutVertexData.BindReadVertex("Interpolation", InterpModeReadRef)
```

<a id="sym-681097"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 125 · function

```
void Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 125–129

```
127 Объявляет — using namespace WaveTableBankEvaluateNode;
128 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveTableBankEval_OutParam), OutWriteRef)
```

<a id="sym-681098"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 131 · function

```
void Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::Execute()
```

AST · строки 131–182

```
133 Объявляет — using namespace WaveTable;
135 Объявляет — const FWaveTableBankAsset& WaveTableBankAsset = *WaveTableBankReadRef;
136 Объявляет — FWaveTableBankAssetProxyPtr Proxy = WaveTableBankAsset.GetProxy();
137 Объявляет — float NewIndex = 0.f;
139 Если (!WaveTableBankAsset.IsValid())
141   Записывает в *OutWriteRef значение 0.f
142   Завершает вызов без значения
145 Объявляет — const float Min = WaveTableBankAsset->IsBipolar() ? -1.f : 0.f;
146 Объявляет — const float Input = FMath::Clamp(*InputReadRef, Min, 1.f);
147 Если (!ResolveNextComputeIndex(Proxy, Input, NewIndex))
149   Завершает вызов без значения
152 Объявляет — const TArray<FWaveTableData>& WaveTables = WaveTableBankAsset->GetWaveTableData();
153 Объявляет — const int32 IndexFloor = FMath::FloorToInt32(NewIndex) % WaveTables.Num();
154 Объявляет — const int32 IndexCeil = FMath::CeilToInt32(NewIndex) % WaveTables.Num();
156 Объявляет — const FWaveTableData& IndexFloorTable = WaveTables[IndexFloor];
158 Объявляет — float IndexFloorValue = 0.0f;
159 Объявляет — constexpr FWaveTableSampler::ESingleSampleMode SampleMode = FWaveTableSampler::ESingleSampleMode::Hold;
161 Вызывает Sampler.Reset()
162 Вызывает Sampler.SetPhase(Input)
163 Вызывает Sampler.Process(IndexFloorTable, IndexFloorValue, SampleMode)
165 Если (IndexFloor != IndexCeil)
167   Объявляет — const FWaveTableData& IndexCeilTable = WaveTables[IndexCeil];
168   Объявляет — float IndexCeilValue = 0.f;
169   Вызывает Sampler.Reset()
170   Вызывает Sampler.SetPhase(Input)
171   Вызывает Sampler.Process(IndexCeilTable, IndexCeilValue, SampleMode)
173   Объявляет — const float Fractional = FMath::Frac(NewIndex);
174   Записывает в CachedState.Value значение (IndexFloorValue * (1.f - Fractional)) + (IndexCeilValue * Fractional)
176 Иначе
178   Записывает в CachedState.Value значение IndexFloorValue
181 Записывает в *OutWriteRef значение CachedState.Value
```

<a id="sym-681099"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 184 · function

```
void Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 184–194

```
186 Объявляет — using namespace WaveTable;
188 Объявляет — FWaveTableSampler::FSettings Settings;
189 Записывает в Settings.Freq значение 0.0f
190 Записывает в Sampler значение FWaveTableSampler(MoveTemp(Settings))
192 Записывает в CachedState значение { }
193 Записывает в *OutWriteRef значение 0.f
```

<a id="sym-681100"></a>

## Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::ResolveNextComputeIndex

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableBankEvaluateNode.cpp, строка 199 · function

```
bool Metasound::FMetasoundWaveTableBankEvaluateNodeOperator::ResolveNextComputeIndex(const FWaveTableBankAssetProxyPtr & Proxy,float Input,float & OutIndex)
```

AST · строки 199–231

```
201 Объявляет — using namespace WaveTable;
203 Если (!Proxy.IsValid())
205   Записывает в CachedState значение { }
206   Записывает в *OutWriteRef значение 0.f
207   Возвращает false
210 Объявляет — const float Index = *IndexReadRef;
211 Объявляет — const FWaveTableSampler::EInterpolationMode NewInterpolationMode = *InterpModeReadRef;
212 Если (CachedState.InterpolationMode == NewInterpolationMode)
214   Если (FMath::IsNearlyEqual(Index, CachedState.Index))
216     Если (FMath::IsNearlyEqual(Input, CachedState.Input))
218       Записывает в *OutWriteRef значение CachedState.Value
219       Возвращает false
224 Вызывает Sampler.SetInterpolationMode(NewInterpolationMode)
225 Записывает в OutIndex значение FMath::Abs(Index)
227 Записывает в CachedState.InterpolationMode значение NewInterpolationMode
228 Записывает в CachedState.Input значение Input
229 Записывает в CachedState.Index значение OutIndex
230 Возвращает true
```

<a id="sym-681101"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 40 · function

```
const FVertexInterface & Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 40–71

```
42 Объявляет — using namespace WaveTable;
44 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FWaveTable>("WaveTable", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_InputWaveTable", "WaveTable") }), TInputDataVertex<FTrigger>("Play", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_InputOnPlay", "Play") }), TInputDataVertex<FTrigger>("Stop", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_InputOnStop", "Stop") }), TInputDataVertex<FTrigger>("Pause", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_InputOnPause", "Pause") }), TInputDataVertex<FTime>("Duration", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_Duration", "Duration") }, 1.0f), TInputDataVertex<FEnumWaveTableEnvelopeMode>("Mode", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_ModeDescription", "What value the envelope completes on (or whether it loops)."), LOCTEXT("MetasoundWaveTableEnvelopeNode_Mode", "Mode"), true /* bIsAdvancedDisplay */ }, static_cast<int32>(WaveTable::FWaveTableSampler::ESingleSampleMode::Zero)), TInputDataVertex<FEnumWaveTableInterpolationMode>("Interpolation", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_InterpDescription", "How the envelope interpolates between WaveTable values."), LOCTEXT("MetasoundWaveTableEnvelopeNode_Interp", "Interpolation"), true /* bIsAdvancedDisplay */ }, static_cast<int32>(FWaveTableSampler::EInterpolationMode::Linear)) ), FOutputVertexInterface( TOutputDataVertex<FTrigger>("OnFinished", FDataVertexMetadata{ LOCTEXT("MetasoundWaveTableEnvelopeNode_OnFinished", "OnFinished") }), TOutputDataVertex<float>("Out", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEnvelopeNode_Output", "Out") }) ) );
70 Возвращает DefaultInterface
```

<a id="sym-681102"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 73 · function

```
const FNodeClassMetadata & Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 73–97

```
75 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableEnvelope", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableEnvelopeNode_Name", "WaveTable Envelope"), LOCTEXT("MetasoundWaveTableEnvelopeNode_Description", "Reads through the given WaveTable over the given duration."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Generators, METASOUND_LOCTEXT("WaveTableEnvelopeSynthesisKeyword", "Synthesis")}, { } }; return Metadata; };
95 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
96 Возвращает Metadata
```

<a id="sym-681103"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetNodeInfo::__anon714693a70102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 76 · function

```
FNodeClassMetadata Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetNodeInfo::__anon714693a70102()
```

Лямбда AST · строки 76–93

```
75 Захват лямбды — []
77 Объявляет — FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableEnvelope", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableEnvelopeNode_Name", "WaveTable Envelope"), LOCTEXT("MetasoundWaveTableEnvelopeNode_Description", "Reads through the given WaveTable over the given duration."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Generators, METASOUND_LOCTEXT("WaveTableEnvelopeSynthesisKeyword", "Synthesis")}, { } };
92 Возвращает Metadata
```

<a id="sym-681104"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 99 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundWaveTableEnvelopeNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 99–114

```
101 Объявляет — using namespace WaveTable;
103 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
105 Объявляет — FWaveTableReadRef InWaveTableReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTable>("WaveTable", InParams.OperatorSettings);
106 Объявляет — FTriggerReadRef InPlayReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Play", InParams.OperatorSettings);
107 Объявляет — FTriggerReadRef InStopReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Stop", InParams.OperatorSettings);
108 Объявляет — FTriggerReadRef InPauseReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Pause", InParams.OperatorSettings);
109 Объявляет — FTimeReadRef InDurationReadRef = InputData.GetOrCreateDefaultDataReadReference<FTime>("Duration", InParams.OperatorSettings);
110 Объявляет — FEnumWaveTableEnvelopeModeReadRef InModeReadRef = InputData.GetOrCreateDefaultDataReadReference<FEnumWaveTableEnvelopeMode>("Mode", InParams.OperatorSettings);
111 Объявляет — FEnumWaveTableInterpModeReadRef InInterpReadRef = InputData.GetOrCreateDefaultDataReadReference<FEnumWaveTableInterpolationMode>("Interpolation", InParams.OperatorSettings);
113 Возвращает MakeUnique<FMetasoundWaveTableEnvelopeNodeOperator>(InParams, InWaveTableReadRef, InPlayReadRef, InStopReadRef, InPauseReadRef, InDurationReadRef, InModeReadRef, InInterpReadRef)
```

<a id="sym-681105"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::FMetasoundWaveTableEnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 116 · function

```
Metasound::FMetasoundWaveTableEnvelopeNodeOperator::FMetasoundWaveTableEnvelopeNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableReadRef & InWaveTableReadRef,const FTriggerReadRef & InPlayReadRef,const FTriggerReadRef & InStopReadRef,const FTriggerReadRef & InPauseReadRef,const FTimeReadRef & InDurationReadRef,const FEnumWaveTableEnvelopeModeReadRef & InModeReadRef,const FEnumWaveTableInterpModeReadRef & InInterpModeReadRef)
```

AST · строки 116–137

```
125 Инициализирует — : WaveTableReadRef(InWaveTableReadRef) , PlayReadRef(InPlayReadRef) , StopReadRef(InStopReadRef) , PauseReadRef(InPauseReadRef) , DurationReadRef(InDurationReadRef) , ModeReadRef(InModeReadRef) , InterpModeReadRef(InInterpModeReadRef) , OnFinishedWriteRef(TDataWriteReference<FTrigger>::CreateNew(InParams.OperatorSettings)) , OutWriteRef(TDataWriteReferenceFactory<float>::CreateAny(InParams.OperatorSettings)) , SampleRate(InParams.OperatorSettings.GetSampleRate())
136 Вызывает Reset(InParams)
```

<a id="sym-681106"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::~FMetasoundWaveTableEnvelopeNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 139 · prototype

```
Metasound::FMetasoundWaveTableEnvelopeNodeOperator::~FMetasoundWaveTableEnvelopeNodeOperator()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681107"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 141 · function

```
void Metasound::FMetasoundWaveTableEnvelopeNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 141–151

```
144 Вызывает InOutVertexData.BindReadVertex("WaveTable", WaveTableReadRef)
145 Вызывает InOutVertexData.BindReadVertex("Play", PlayReadRef)
146 Вызывает InOutVertexData.BindReadVertex("Stop", StopReadRef)
147 Вызывает InOutVertexData.BindReadVertex("Pause", PauseReadRef)
148 Вызывает InOutVertexData.BindReadVertex("Duration", DurationReadRef)
149 Вызывает InOutVertexData.BindReadVertex("Mode", ModeReadRef)
150 Вызывает InOutVertexData.BindReadVertex("Interpolation", InterpModeReadRef)
```

<a id="sym-681108"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 153 · function

```
void Metasound::FMetasoundWaveTableEnvelopeNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 153–157

```
155 Вызывает InOutVertexData.BindReadVertex("OnFinished", OnFinishedWriteRef)
156 Вызывает InOutVertexData.BindReadVertex("Out", OutWriteRef)
```

<a id="sym-681109"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetStopValue

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 159 · function

```
float Metasound::FMetasoundWaveTableEnvelopeNodeOperator::GetStopValue(WaveTable::FWaveTableSampler::ESingleSampleMode InSampleMode) const
```

AST · строки 159–181

```
161 Объявляет — using namespace WaveTable;
163 Если (bPaused)
165   Возвращает *OutWriteRef
168 Выбор ветви — switch (InSampleMode)
170   Ветка FWaveTableSampler::ESingleSampleMode::Unit
171     Возвращает 1.0f
173   Ветка FWaveTableSampler::ESingleSampleMode::Hold
174     Возвращает WaveTableReadRef->GetView().FinalValue
176   Ветка FWaveTableSampler::ESingleSampleMode::Zero
177   Ветка FWaveTableSampler::ESingleSampleMode::Loop
178   Ветка default
179     Возвращает 0.0f
```

<a id="sym-681110"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 183 · function

```
void Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute()
```

AST · строки 183–290

```
185 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundWaveTableEnvelopeNodeOperator::Execute)
189 Объявляет — const float Dur = FMath::Max(DurationReadRef->GetSeconds(), SecondsPerBlock);
191 Объявляет — WaveTable::FWaveTableSampler::ESingleSampleMode Mode = *ModeReadRef;
192 Объявляет — WaveTable::FWaveTableSampler::EInterpolationMode InterpMode = *InterpModeReadRef;
194 Вызывает OnFinishedWriteRef->AdvanceBlock()
196 Объявляет — float NextValue = GetStopValue(Mode);
198 Объявляет — auto GetLastIndex = [](const FTriggerReadRef& Trigger) { int32 LastIndex = -1; Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); }); return LastIndex; };
208 Объявляет — const int32 LastPlayIndex = GetLastIndex(PlayReadRef);
209 Объявляет — const int32 LastStopIndex = GetLastIndex(StopReadRef);
210 Объявляет — const int32 LastPauseIndex = GetLastIndex(PauseReadRef);
212 Если (LastPlayIndex >= 0 || LastStopIndex >= 0)
214   Если (LastPlayIndex > LastStopIndex)
216     Записывает в Elapsed значение 0.0f
217     Записывает в bPaused значение LastPauseIndex > LastPlayIndex
219   Иначе
221     Если (Elapsed >= 0.0f)
223       Записывает в Elapsed значение -1.0f
224       Вызывает OnFinishedWriteRef->TriggerFrame(LastStopIndex)
226     Записывает в bPaused значение false
229 Иначе
229   Если (LastPauseIndex >= 0)
231     Если (Elapsed >= 0.0f)
233       Записывает в bPaused значение !bPaused
234       Если (bPaused)
236         Записывает в NextValue значение *OutWriteRef
241 Объявляет — const WaveTable::FWaveTableView& WaveTableView = WaveTableReadRef->GetView();
243 Если (WaveTableView.SampleView.IsEmpty())
245   Если (Elapsed >= 0.0f)
247     Записывает в Elapsed значение -1.0f
248     Вызывает OnFinishedWriteRef->TriggerFrame(0)
249     Записывает в bPaused значение false
252 Иначе
254   Если (Elapsed >= 0.0f && !bPaused)
256     Если (Dur > 0.0f)
258       Вызывает Sampler.Reset()
259       Вызывает Sampler.SetInterpolationMode(*InterpModeReadRef)
260       Вызывает Sampler.SetPhase(FMath::Clamp(Elapsed / Dur, 0.0f, 1.0f))
261       Вызывает Sampler.Process(WaveTableView, NextValue, Mode)
264     Обновляет Elapsed операцией += с SecondsPerBlock
268 Если (Elapsed > Dur)
270   Объявляет — int32 FinishSampleIndex = 0;
271   Если (Mode == WaveTable::FWaveTableSampler::ESingleSampleMode::Loop)
273     Цикл с условием — while (Elapsed >= Dur)
275       Обновляет Elapsed операцией -= с Dur
277     Записывает в FinishSampleIndex значение Elapsed * SampleRate
279   Иначе
281     Записывает в FinishSampleIndex значение (Elapsed - Dur) * SampleRate
282     Записывает в Elapsed значение -1.0f
285   Обновляет FinishSampleIndex операцией %= с BlockSize
286   Вызывает OnFinishedWriteRef->TriggerFrame(FinishSampleIndex)
289 Записывает в *OutWriteRef значение NextValue
```

<a id="sym-681111"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 199 · function

```
Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202(const FTriggerReadRef& Trigger)
```

Лямбда AST · строки 199–206

```
198 Захват лямбды — []
200 Объявляет — int32 LastIndex = -1;
201 Вызывает Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); })
205 Возвращает LastIndex
```

<a id="sym-681112"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202::__anon714693a70302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 201 · function

```
Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202::__anon714693a70302(int32, int32)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Пустое тело функции.
```

<a id="sym-681113"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202::__anon714693a70402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 202 · function

```
Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Execute::__anon714693a70202::__anon714693a70402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [&LastIndex]
203 Записывает в LastIndex значение FMath::Max(LastIndex, StartFrame)
```

<a id="sym-681114"></a>

## Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEnvelopeNode.cpp, строка 292 · function

```
void Metasound::FMetasoundWaveTableEnvelopeNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 292–317

```
295 Объявляет — using namespace WaveTable;
296 Объявляет — FWaveTableSampler::FSettings Settings;
297 Записывает в Settings.Freq значение 0.0f
298 Записывает в Sampler значение FWaveTableSampler(MoveTemp(Settings))
302 Объявляет — const float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
303 Вызывает check(BlockRate > 0.0f && !FMath::IsNearlyZero(BlockRate))
304 Записывает в SecondsPerBlock значение 1.0f / BlockRate
308 Записывает в BlockSize значение InParams.OperatorSettings.GetNumFramesPerBlock()
309 Вызывает check(BlockSize > 0)
312 Вызывает OnFinishedWriteRef->Reset()
313 Записывает в *OutWriteRef значение 0.f
315 Записывает в Elapsed значение -1.0f
316 Записывает в bPaused значение false
```

<a id="sym-681115"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 30 · function

```
const FVertexInterface & Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 30–52

```
32 Объявляет — using namespace WaveTable;
33 Объявляет — using namespace WaveTableEvaluateNode;
35 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FWaveTable>(METASOUND_GET_PARAM_NAME_AND_METADATA(WaveTableParam)), TInputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(InputParam), 0.0f), TInputDataVertex<FEnumWaveTableInterpolationMode>("Interpolation", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableEvaluateNode_InterpDescription", "How the Evaluate interpolates between WaveTable values."), LOCTEXT("MetasoundWaveTableEvaluateNode_Interp", "Interpolation"), true /* bIsAdvancedDisplay */ }, static_cast<int32>(FWaveTableSampler::EInterpolationMode::Linear)) ), FOutputVertexInterface( TOutputDataVertex<float>(METASOUND_GET_PARAM_NAME_AND_METADATA(OutParam)) ) );
51 Возвращает DefaultInterface
```

<a id="sym-681116"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 54 · function

```
const FNodeClassMetadata & Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 54–78

```
56 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableEvaluate", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableEvaluateNode_Name", "Evaluate WaveTable"), LOCTEXT("MetasoundWaveTableEvaluateNode_Description", "Evaluates a wavetable for a given input value."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Envelopes, METASOUND_LOCTEXT("WaveTableEvaluateCurveKeyword", "Curve")}, { } }; return Metadata; };
76 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
77 Возвращает Metadata
```

<a id="sym-681117"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetNodeInfo::__anon587d2d600102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 57 · function

```
FNodeClassMetadata Metasound::FMetasoundWaveTableEvaluateNodeOperator::GetNodeInfo::__anon587d2d600102()
```

Лямбда AST · строки 57–74

```
56 Захват лямбды — []
58 Объявляет — FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableEvaluate", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableEvaluateNode_Name", "Evaluate WaveTable"), LOCTEXT("MetasoundWaveTableEvaluateNode_Description", "Evaluates a wavetable for a given input value."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Envelopes, METASOUND_LOCTEXT("WaveTableEvaluateCurveKeyword", "Curve")}, { } };
73 Возвращает Metadata
```

<a id="sym-681118"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 80 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundWaveTableEvaluateNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 80–91

```
82 Объявляет — using namespace WaveTable;
84 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
86 Объявляет — FWaveTableReadRef InWaveTableReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTable>("WaveTable", InParams.OperatorSettings);
87 Объявляет — FFloatReadRef InInputReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("Input", InParams.OperatorSettings);
88 Объявляет — FEnumWaveTableInterpModeReadRef InInterpReadRef = InputData.GetOrCreateDefaultDataReadReference<FEnumWaveTableInterpolationMode>("Interpolation", InParams.OperatorSettings);
90 Возвращает MakeUnique<FMetasoundWaveTableEvaluateNodeOperator>(InParams, InWaveTableReadRef, InInputReadRef, InInterpReadRef)
```

<a id="sym-681119"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::FMetasoundWaveTableEvaluateNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 93 · function

```
Metasound::FMetasoundWaveTableEvaluateNodeOperator::FMetasoundWaveTableEvaluateNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableReadRef & InWaveTableReadRef,const FFloatReadRef & InInputReadRef,const FEnumWaveTableInterpModeReadRef & InInterpModeReadRef)
```

AST · строки 93–104

```
98 Инициализирует — : WaveTableReadRef(InWaveTableReadRef) , InputReadRef(InInputReadRef) , InterpModeReadRef(InInterpModeReadRef) , OutWriteRef(TDataWriteReferenceFactory<float>::CreateAny(InParams.OperatorSettings))
103 Вызывает Reset(InParams)
```

<a id="sym-681120"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::~FMetasoundWaveTableEvaluateNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 106 · prototype

```
Metasound::FMetasoundWaveTableEvaluateNodeOperator::~FMetasoundWaveTableEvaluateNodeOperator()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681121"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 108 · function

```
void Metasound::FMetasoundWaveTableEvaluateNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 108–114

```
110 Объявляет — using namespace WaveTableEvaluateNode;
111 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(WaveTableParam), WaveTableReadRef)
112 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputParam), InputReadRef)
113 Вызывает InOutVertexData.BindReadVertex("Interpolation", InterpModeReadRef)
```

<a id="sym-681122"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 116 · function

```
void Metasound::FMetasoundWaveTableEvaluateNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 116–120

```
118 Объявляет — using namespace WaveTableEvaluateNode;
119 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutParam), OutWriteRef)
```

<a id="sym-681123"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 122 · function

```
void Metasound::FMetasoundWaveTableEvaluateNodeOperator::Execute()
```

AST · строки 122–139

```
124 Объявляет — using namespace WaveTable;
125 Объявляет — const float Input = *InputReadRef;
127 Объявляет — float NextValue = 0.f;
129 Объявляет — const FWaveTableView& WaveTableView = WaveTableReadRef->GetView();
131 Объявляет — constexpr auto SampleMode = FWaveTableSampler::ESingleSampleMode::Hold;
133 Вызывает Sampler.Reset()
134 Вызывает Sampler.SetInterpolationMode(*InterpModeReadRef)
135 Вызывает Sampler.SetPhase(FMath::Clamp(Input, 0.0f, 1.0f))
136 Вызывает Sampler.Process(WaveTableView, NextValue, SampleMode)
138 Записывает в *OutWriteRef значение NextValue
```

<a id="sym-681124"></a>

## Metasound::FMetasoundWaveTableEvaluateNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableEvaluateNode.cpp, строка 141 · function

```
void Metasound::FMetasoundWaveTableEvaluateNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 141–149

```
143 Объявляет — using namespace WaveTable;
144 Объявляет — FWaveTableSampler::FSettings Settings;
145 Записывает в Settings.Freq значение 0.0f
146 Записывает в Sampler значение FWaveTableSampler(MoveTemp(Settings))
148 Записывает в *OutWriteRef значение 0.f
```

<a id="sym-681125"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 24 · function

```
const FVertexInterface & Metasound::FMetasoundWaveTableGetNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 24–39

```
26 Объявляет — using namespace WaveTable;
28 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FWaveTableBankAsset>("WaveTableBank", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableGetNode_InputWaveTableBank", "WaveTableBank") }), TInputDataVertex<float>("TableIndex", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableGetNode_InputTableIndex", "Index - supports Float input to allow index interpolation") }, 0.0f) ), FOutputVertexInterface( TOutputDataVertex<FWaveTable>("Out", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableGetNode_OutputWaveTable", "Out") }) ) );
38 Возвращает DefaultInterface
```

<a id="sym-681126"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 41 · function

```
const FNodeClassMetadata & Metasound::FMetasoundWaveTableGetNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 41–70

```
43 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { FNodeClassName { EngineNodes::Namespace, "MetasoundWaveTableGet", "" }, 1, // Major Version 1, // Minor Version LOCTEXT("MetasoundWaveTableGetNode_Name", "Get WaveTable From Bank"), LOCTEXT("MetasoundWaveTableGetNode_Description", "Gets or generates interpolated WaveTable from provided WaveTableBank asset based on asset sampling mode " "(Table Interpolation is supported only for 'FixedResolution' banks).\n" "v1.1: Now supports discrete selection of WaveTableBank assets set to 'Fixed" "Sample Rate' and/or a bit depth of 16 bit, however index interpolation" "is only supported for assets set to 'Fixed Resolution'"), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { }, { } }; return Metadata; };
68 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
69 Возвращает Metadata
```

<a id="sym-681127"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::GetNodeInfo::__anon2c20cd490102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 44 · function

```
FNodeClassMetadata Metasound::FMetasoundWaveTableGetNodeOperator::GetNodeInfo::__anon2c20cd490102()
```

Лямбда AST · строки 44–66

```
43 Захват лямбды — []
45 Объявляет — FNodeClassMetadata Metadata { FNodeClassName { EngineNodes::Namespace, "MetasoundWaveTableGet", "" }, 1, // Major Version 1, // Minor Version LOCTEXT("MetasoundWaveTableGetNode_Name", "Get WaveTable From Bank"), LOCTEXT("MetasoundWaveTableGetNode_Description", "Gets or generates interpolated WaveTable from provided WaveTableBank asset based on asset sampling mode " "(Table Interpolation is supported only for 'FixedResolution' banks).\n" "v1.1: Now supports discrete selection of WaveTableBank assets set to 'Fixed" "Sample Rate' and/or a bit depth of 16 bit, however index interpolation" "is only supported for assets set to 'Fixed Resolution'"), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { }, { } };
65 Возвращает Metadata
```

<a id="sym-681128"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 72 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundWaveTableGetNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 72–82

```
74 Объявляет — using namespace Metasound;
76 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
78 Объявляет — FWaveTableBankAssetReadRef WaveTableBankReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTableBankAsset>("WaveTableBank", InParams.OperatorSettings);
79 Объявляет — FFloatReadRef TableIndexReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("TableIndex", InParams.OperatorSettings);
81 Возвращает MakeUnique<FMetasoundWaveTableGetNodeOperator>(InParams, WaveTableBankReadRef, TableIndexReadRef)
```

<a id="sym-681129"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::FMetasoundWaveTableGetNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 84 · function

```
Metasound::FMetasoundWaveTableGetNodeOperator::FMetasoundWaveTableGetNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableBankAssetReadRef & InWaveTableBankReadRef,const FFloatReadRef & InTableIndexReadRef)
```

AST · строки 84–93

```
88 Инициализирует — : WaveTableBankReadRef(InWaveTableBankReadRef) , TableIndexReadRef(InTableIndexReadRef) , OutTable(TDataWriteReferenceFactory<WaveTable::FWaveTable>::CreateAny(InParams.OperatorSettings))
92 Вызывает Reset(InParams)
```

<a id="sym-681130"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::~FMetasoundWaveTableGetNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 95 · prototype

```
Metasound::FMetasoundWaveTableGetNodeOperator::~FMetasoundWaveTableGetNodeOperator()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681131"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 97 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 97–102

```
99 Объявляет — using namespace Metasound;
100 Вызывает InOutVertexData.BindReadVertex("WaveTableBank", WaveTableBankReadRef)
101 Вызывает InOutVertexData.BindReadVertex("TableIndex", TableIndexReadRef)
```

<a id="sym-681132"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 104 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 104–108

```
106 Объявляет — using namespace Metasound;
107 Вызывает InOutVertexData.BindReadVertex("Out", OutTable)
```

<a id="sym-681133"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::ComputeGainIndexData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 111 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::ComputeGainIndexData(const TArray<FWaveTableData> & WaveTables,EWaveTableSamplingMode InSampleMode,::WaveTable::FWaveTable & OutputWaveTable)
```

AST · строки 111–162

```
113 Вызывает checkf(!WaveTables.IsEmpty(), TEXT("ComputGainIndexData must have WaveTable to operate on"))
115 Если (WaveTables.Num() == 1)
117   Записывает в GainIndexData.LowIndex значение INDEX_NONE
118   Записывает в GainIndexData.HighIndex значение 0
119   Записывает в GainIndexData.HighIndexGain значение 1.0f
120   Записывает в GainIndexData.NumSamples значение WaveTables[0].GetNumSamples()
121   Завершает вызов без значения
124 Выбор ветви — switch (InSampleMode)
126   Ветка EWaveTableSamplingMode::FixedSampleRate
128     Записывает в GainIndexData.LowIndex значение INDEX_NONE
129     Записывает в GainIndexData.HighIndex значение FMath::FloorToInt32(GainIndexData.TableIndex)
130     Записывает в GainIndexData.HighIndexGain значение 1.0f
131     Записывает в GainIndexData.NumSamples значение WaveTables[GainIndexData.HighIndex].GetNumSamples()
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EWaveTableSamplingMode::FixedResolution
137     Записывает в GainIndexData.LowIndex значение FMath::FloorToInt32(GainIndexData.TableIndex)
138     Записывает в GainIndexData.HighIndex значение FMath::CeilToInt32(GainIndexData.TableIndex) % WaveTables.Num()
142     Если (GainIndexData.LowIndex == GainIndexData.HighIndex)
144       Записывает в GainIndexData.LowIndex значение INDEX_NONE
145       Записывает в GainIndexData.HighIndexGain значение 1.0f
147     Иначе
149       Записывает в GainIndexData.HighIndexGain значение GainIndexData.TableIndex - GainIndexData.LowIndex
152     Записывает в GainIndexData.NumSamples значение WaveTables.Last().GetNumSamples()
154     Выходит из ближайшего цикла или switch — break;
156   Ветка default
158     Операция — static_assert(static_cast<int32>(EWaveTableSamplingMode::COUNT) == 2, "Possible missing switch case coverage for 'EWaveTableSamplingMode'");
159     Вызывает checkNoEntry()
161 Операция — ;
```

<a id="sym-681134"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 165 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::Execute()
```

AST · строки 165–234

```
167 Объявляет — using namespace WaveTable;
169 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundWaveTableGetNodeOperator::Execute)
171 Объявляет — const FWaveTableBankAsset& WaveTableBankAsset = *WaveTableBankReadRef;
172 Объявляет — FWaveTable& OutputWaveTable = *OutTable;
174 Объявляет — FWaveTableBankAssetProxyPtr Proxy = WaveTableBankAsset.GetProxy();
175 Если (Proxy.IsValid() == false)
177   Вызывает ResetInternal()
178   Завершает вызов без значения
181 Объявляет — const TArray<FWaveTableData>& WaveTables = Proxy->GetWaveTableData();
182 Если (WaveTables.IsEmpty())
184   Вызывает ResetInternal()
185   Завершает вызов без значения
188 Записывает в GainIndexData.TableIndex значение *TableIndexReadRef
189 Вызывает FWaveTable::WrapIndexSmooth(WaveTables.Num(), GainIndexData.TableIndex)
191 Объявляет — const bool bIsLastIndex = FMath::IsNearlyEqual(GainIndexData.LastTableIndex, GainIndexData.TableIndex);
192 Объявляет — const bool bIsLastProxy = LastTableId == Proxy->GetObjectId();
193 Если (bIsLastIndex && bIsLastProxy)
195   Завершает вызов без значения
198 Записывает в LastTableId значение Proxy->GetObjectId()
199 Записывает в GainIndexData.LastTableIndex значение GainIndexData.TableIndex
201 Вызывает ComputeGainIndexData(WaveTables, Proxy->GetSampleMode(), OutputWaveTable)
202 Если (GainIndexData.NumSamples <= 0)
204   Записывает в LastTableId значение INDEX_NONE
205   Записывает в OutputWaveTable значение { }
206   Завершает вызов без значения
209 Объявляет — float FinalValue = 0.0f;
210 Вызывает OutputWaveTable.SetNum(GainIndexData.NumSamples)
211 Вызывает OutputWaveTable.Zero()
212 Цикл — for (int32 TableIndex = 0; TableIndex < WaveTables.Num(); ++TableIndex)
214   Объявляет — float Gain = 0.0f;
216   Если (TableIndex == GainIndexData.LowIndex)
218     Записывает в Gain значение 1.0f - GainIndexData.HighIndexGain
220   Иначе
220     Если (TableIndex == GainIndexData.HighIndex)
222       Записывает в Gain значение GainIndexData.HighIndexGain
225   Если (Gain > 0.0f)
227     Объявляет — const FWaveTableData& InputTableData = WaveTables[TableIndex];
228     Вызывает InputTableData.ArrayMixIn(OutputWaveTable.GetSamples(), Gain)
229     Обновляет FinalValue операцией += с InputTableData.GetFinalValue() * Gain
233 Вызывает OutputWaveTable.SetFinalValue(FinalValue)
```

<a id="sym-681135"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 236 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 236–240

```
238 Записывает в BlockPeriod значение InParams.OperatorSettings.GetActualBlockRate() / InParams.OperatorSettings.GetSampleRate()
239 Вызывает ResetInternal()
```

<a id="sym-681136"></a>

## Metasound::FMetasoundWaveTableGetNodeOperator::ResetInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableGetNode.cpp, строка 243 · function

```
void Metasound::FMetasoundWaveTableGetNodeOperator::ResetInternal()
```

AST · строки 243–248

```
245 Записывает в GainIndexData значение { }
246 Записывает в LastTableId значение INDEX_NONE
247 Записывает в *OutTable значение { }
```

<a id="sym-681137"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 25 · function

```
const FVertexInterface & Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 25–54

```
27 Объявляет — using namespace WaveTable;
29 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>("Play", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_InputPlayDesc", "Plays the oscillator (block rate)") }), TInputDataVertex<FTrigger>("Stop", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_InputStopDesc", "Stops the oscillator (block rate)") }), TInputDataVertex<FWaveTable>("WaveTable", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_InputWaveTableDesc", "WaveTable") }), TInputDataVertex<FTrigger>("Sync", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_InputSyncDesc", "Restarts playing the WaveTable on the trigger boundary (sample rate)"), LOCTEXT("MetasoundWaveTableOscillatorNode_InputSyncName", "Sync"), true /* bIsAdvancedDisplay */ }), TInputDataVertex<float>("Freq", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_FreqDesc", "Frequency (number of times to sample one period of wavetable per second) [-20000Hz, 20000Hz]") }, 440.0f), TInputDataVertex<FAudioBuffer>("PhaseMod", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_PhaseModDescription", "Modulation audio source for modulating oscillation phase of provided table. A value of 0 is no phase modulation and 1 a full table length (360 degrees) of phase shift."), LOCTEXT("MetasoundWaveTableOscillatorNode_PhaseMod", "Phase Modulator"), true /* bIsAdvancedDisplay */ }) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>("Out", FDataVertexMetadata { LOCTEXT("MetasoundWaveTableOscillatorNode_Output", "Out") }) ) );
53 Возвращает DefaultInterface
```

<a id="sym-681138"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 56 · function

```
const FNodeClassMetadata & Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 56–80

```
58 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableOscillator", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableOscillatorNode_Name", "WaveTable Oscillator"), LOCTEXT("MetasoundWaveTableOscillatorNode_Description", "Reads through the given WaveTable at the provided frequency."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { METASOUND_LOCTEXT("WaveTableOscillatorSynthesisKeyword", "Synthesis")}, { } }; return Metadata; };
78 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
79 Возвращает Metadata
```

<a id="sym-681139"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetNodeInfo::__anonc67a4fa50102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 59 · function

```
FNodeClassMetadata Metasound::FMetasoundWaveTableOscillatorNodeOperator::GetNodeInfo::__anonc67a4fa50102()
```

Лямбда AST · строки 59–76

```
58 Захват лямбды — []
60 Объявляет — FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTableOscillator", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetasoundWaveTableOscillatorNode_Name", "WaveTable Oscillator"), LOCTEXT("MetasoundWaveTableOscillatorNode_Description", "Reads through the given WaveTable at the provided frequency."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { METASOUND_LOCTEXT("WaveTableOscillatorSynthesisKeyword", "Synthesis")}, { } };
75 Возвращает Metadata
```

<a id="sym-681140"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 82 · function

```
TUniquePtr<IOperator> Metasound::FMetasoundWaveTableOscillatorNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 82–101

```
84 Объявляет — using namespace WaveTable;
86 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
88 Объявляет — FWaveTableReadRef InWaveTableReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTable>("WaveTable", InParams.OperatorSettings);
89 Объявляет — FTriggerReadRef InPlayReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Play", InParams.OperatorSettings);
90 Объявляет — FTriggerReadRef InStopReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Stop", InParams.OperatorSettings);
91 Объявляет — FTriggerReadRef InSyncReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Sync", InParams.OperatorSettings);
92 Объявляет — FFloatReadRef InFreqReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("Freq", InParams.OperatorSettings);
94 Объявляет — TOptional<FAudioBufferReadRef> InPhaseModReadRef;
95 Если (const FAnyDataReference* DataRef = InputData.FindDataReference("PhaseMod"))
97   Записывает в InPhaseModReadRef значение DataRef->GetDataReadReference<FAudioBuffer>()
100 Возвращает MakeUnique<FMetasoundWaveTableOscillatorNodeOperator>(InParams, InWaveTableReadRef, InPlayReadRef, InStopReadRef, InSyncReadRef, InFreqReadRef, MoveTemp(InPhaseModReadRef))
```

<a id="sym-681141"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::FMetasoundWaveTableOscillatorNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 103 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::FMetasoundWaveTableOscillatorNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableReadRef & InWaveTableReadRef,const FTriggerReadRef & InPlayReadRef,const FTriggerReadRef & InStopReadRef,const FTriggerReadRef & InSyncReadRef,const FFloatReadRef & InFreqReadRef,TOptional<FAudioBufferReadRef> && InPhaseModReadRef)
```

AST · строки 103–125

```
112 Инициализирует — : WaveTableReadRef(InWaveTableReadRef) , PlayReadRef(InPlayReadRef) , StopReadRef(InStopReadRef) , SyncReadRef(InSyncReadRef) , FreqReadRef(InFreqReadRef) , PhaseModReadRef(MoveTemp(InPhaseModReadRef)) , OutBufferWriteRef(TDataWriteReferenceFactory<FAudioBuffer>::CreateAny(InParams.OperatorSettings))
120 Объявляет — const float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
121 Если (BlockRate > 0.0f)
123   Записывает в BlockPeriod значение 1.0f / BlockRate
```

<a id="sym-681142"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::~FMetasoundWaveTableOscillatorNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 127 · prototype

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::~FMetasoundWaveTableOscillatorNodeOperator()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681143"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 129 · function

```
void Metasound::FMetasoundWaveTableOscillatorNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 129–141

```
131 Вызывает InOutVertexData.BindReadVertex("WaveTable", WaveTableReadRef)
132 Вызывает InOutVertexData.BindReadVertex("Play", PlayReadRef)
133 Вызывает InOutVertexData.BindReadVertex("Stop", StopReadRef)
134 Вызывает InOutVertexData.BindReadVertex("Sync", SyncReadRef)
135 Вызывает InOutVertexData.BindReadVertex("Freq", FreqReadRef)
137 Если (PhaseModReadRef.IsSet())
139   Вызывает InOutVertexData.BindReadVertex("PhaseMod", *PhaseModReadRef)
```

<a id="sym-681144"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 143 · function

```
void Metasound::FMetasoundWaveTableOscillatorNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindReadVertex с аргументами "Out", OutBufferWriteRef. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает InOutVertexData.BindReadVertex("Out", OutBufferWriteRef)
```

<a id="sym-681145"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 148 · function

```
void Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute()
```

AST · строки 148–205

```
150 Объявляет — using namespace WaveTable;
152 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetasoundWaveTableOscillatorNodeOperator::Execute)
154 Объявляет — FAudioBuffer& OutBuffer = *OutBufferWriteRef;
155 Вызывает OutBuffer.Zero()
157 Объявляет — auto GetLastIndex = [](const FTriggerReadRef& Trigger) { int32 LastIndex = -1; Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); }); return LastIndex; };
167 Объявляет — const int32 LastPlayIndex = GetLastIndex(PlayReadRef);
168 Объявляет — const int32 LastStopIndex = GetLastIndex(StopReadRef);
169 Если (LastPlayIndex >= 0 || LastStopIndex >= 0)
171   Записывает в bPlaying значение LastPlayIndex > LastStopIndex
174 Если (bPlaying)
176   Объявляет — const FTrigger& SyncTrigger = *SyncReadRef;
177   Объявляет — TArrayView<float> SyncBufferView;
178   Если (SyncTrigger.IsTriggered())
180     Вызывает SyncBuffer.SetNum(OutBuffer.Num())
181     Вызывает FMemory::Memset(SyncBuffer.GetData(), 0, sizeof(float) * SyncBuffer.Num())
182     Вызывает SyncTrigger.ExecuteBlock( [](int32 StartFrame, int32 EndFrame) {}, [this](int32 StartFrame, int32 EndFrame) { SyncBuffer[StartFrame] = 1.0f; } )
189     Записывает в SyncBufferView значение SyncBuffer
192   Объявляет — TArrayView<const float> PhaseMod;
193   Если (PhaseModReadRef.IsSet())
195     Объявляет — const FAudioBuffer& Buffer = *(*PhaseModReadRef);
196     Записывает в PhaseMod значение { Buffer.GetData(), Buffer.Num() }
200   Вызывает Sampler.SetFreq(FMath::Clamp(*FreqReadRef, -20000.f, 20000.f) * BlockPeriod)
202   Объявляет — const FWaveTable& InputTable = *WaveTableReadRef;
203   Вызывает Sampler.Process(InputTable.GetView(), { }, PhaseMod, SyncBufferView, OutBuffer)
```

<a id="sym-681146"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 158 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202(const FTriggerReadRef& Trigger)
```

Лямбда AST · строки 158–165

```
157 Захват лямбды — []
159 Объявляет — int32 LastIndex = -1;
160 Вызывает Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); })
164 Возвращает LastIndex
```

<a id="sym-681147"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202::__anonc67a4fa50302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 160 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202::__anonc67a4fa50302(int32, int32)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Пустое тело функции.
```

<a id="sym-681148"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202::__anonc67a4fa50402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 161 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50202::__anonc67a4fa50402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&LastIndex]
162 Записывает в LastIndex значение FMath::Max(LastIndex, StartFrame)
```

<a id="sym-681149"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 183 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Пустое тело функции.
```

<a id="sym-681150"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 185 · function

```
Metasound::FMetasoundWaveTableOscillatorNodeOperator::Execute::__anonc67a4fa50602(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this]
186 Записывает в SyncBuffer[StartFrame] значение 1.0f
```

<a id="sym-681151"></a>

## Metasound::FMetasoundWaveTableOscillatorNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTableOscillatorNode.cpp, строка 207 · function

```
void Metasound::FMetasoundWaveTableOscillatorNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 207–222

```
209 Объявляет — const float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
210 Если (BlockRate > 0.0f)
212   Записывает в BlockPeriod значение 1.0f / BlockRate
215 Записывает в bPlaying значение false
216 Если (SyncBuffer.Num() > 0)
218   Вызывает FMemory::Memset(SyncBuffer.GetData(), 0, sizeof(float) * SyncBuffer.Num())
220 Записывает в Sampler значение WaveTable::FWaveTableSampler{}
221 Вызывает OutBufferWriteRef->Zero()
```

<a id="sym-681152"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 28 · function

```
const FVertexInterface & Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetDefaultInterface()
```

Границы Ctags · строки 28–79

```
30 Объявляет — using namespace WaveTable;
32 Объявляет — static const FVertexInterface DefaultInterface( FInputVertexInterface( TInputDataVertex<FTrigger>("Play", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_InputPlayDesc", "Plays the wavetable") }), TInputDataVertex<FTrigger>("Stop", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_InputStopDesc", "Stops the wavetable") }), TInputDataVertex<FTrigger>("Sync", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_InputSyncDesc", "Restarts playing the WaveTable on the trigger boundary (sample rate)"), LOCTEXT("MetaSoundWaveTablePlayerNode_InputSyncName", "Sync") }), TInputDataVertex<FWaveTableBankAsset>("WaveTableBank", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_InputBankDesc", "WaveTable Bank to playback from"), LOCTEXT("MetaSoundWaveTablePlayerNode_InputBankName", "Bank") }), TInputDataVertex<int32>("Index", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_InputIndexDesc", "Index of WaveTable Bank entry to play"), LOCTEXT("MetaSoundWaveTablePlayerNode_InputIndexName", "Index") }), TInputDataVertex<float>("PitchShift", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_PitchShiftDesc", "How much to shift the pitch of the given WaveTable"), LOCTEXT("MetaSoundWaveTablePlayerNode_PitchShiftName", "Pitch Shift") }, 0.0f), TInputDataVertex<bool>("Loop", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_LoopDesc", "Whether or not to loop the given WaveTable") }, false), TInputDataVertex<FAudioBuffer>("PhaseMod", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_PhaseModDescription", "Modulation audio source for modulating oscillation phase of provided table. A value of 0 is no phase modulation and 1 a full table length (360 degrees) of phase shift."), LOCTEXT("MetaSoundWaveTablePlayerNode_PhaseMod", "Phase Modulator"), true /* bIsAdvancedDisplay */ }) ), FOutputVertexInterface( TOutputDataVertex<FAudioBuffer>("MonoOut", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayer_OutputMonoOutDesc", "Mono output audio from player"), LOCTEXT("MetaSoundWaveTablePlayer_OutputMonoOutName", "Mono Out") }), TOutputDataVertex<FTrigger>("OnFinished", FDataVertexMetadata { LOCTEXT("MetaSoundWaveTablePlayerNode_OnFinished", "Trigger executed when player is complete (if not looping) or stop is triggered"), LOCTEXT("MetaSoundWaveTablePlayer_OutputOnFinishedName", "On Finished") }) ) );
78 Возвращает DefaultInterface
```

<a id="sym-681153"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 81 · function

```
const FNodeClassMetadata & Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetNodeInfo()
```

Границы Ctags · строки 81–105

```
83 Объявляет — auto CreateNodeClassMetadata = []() -> FNodeClassMetadata { FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTablePlayer", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetaSoundWaveTablePlayerNode_Name", "WaveTable Player"), LOCTEXT("MetaSoundWaveTablePlayerNode_Description", "Reads through the given WaveTableBank's entry at the given index."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Generators, METASOUND_LOCTEXT("WaveTablePlayerSynthesisKeyword", "Synthesis")}, { } }; return Metadata; };
103 Объявляет — static const FNodeClassMetadata Metadata = CreateNodeClassMetadata();
104 Возвращает Metadata
```

<a id="sym-681154"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetNodeInfo::__anon377eef360102

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 84 · function

```
FNodeClassMetadata Metasound::FMetaSoundWaveTablePlayerNodeOperator::GetNodeInfo::__anon377eef360102()
```

Лямбда AST · строки 84–101

```
83 Захват лямбды — []
85 Объявляет — FNodeClassMetadata Metadata { { EngineNodes::Namespace, "WaveTablePlayer", "" }, 1, // Major Version 0, // Minor Version LOCTEXT("MetaSoundWaveTablePlayerNode_Name", "WaveTable Player"), LOCTEXT("MetaSoundWaveTablePlayerNode_Description", "Reads through the given WaveTableBank's entry at the given index."), PluginAuthor, PluginNodeMissingPrompt, GetDefaultInterface(), { NodeCategories::WaveTables }, { NodeCategories::Generators, METASOUND_LOCTEXT("WaveTablePlayerSynthesisKeyword", "Synthesis")}, { } };
100 Возвращает Metadata
```

<a id="sym-681155"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 107 · function

```
TUniquePtr<IOperator> Metasound::FMetaSoundWaveTablePlayerNodeOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 107–129

```
109 Объявляет — using namespace WaveTable;
112 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
114 Объявляет — FWaveTableBankAssetReadRef InWaveTableBankReadRef = InputData.GetOrCreateDefaultDataReadReference<FWaveTableBankAsset>("WaveTableBank", InParams.OperatorSettings);
115 Объявляет — FInt32ReadRef InIndexReadRef = InputData.GetOrCreateDefaultDataReadReference<int32>("Index", InParams.OperatorSettings);
116 Объявляет — FTriggerReadRef InPlayReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Play", InParams.OperatorSettings);
117 Объявляет — FTriggerReadRef InStopReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Stop", InParams.OperatorSettings);
118 Объявляет — FTriggerReadRef InSyncReadRef = InputData.GetOrCreateDefaultDataReadReference<FTrigger>("Sync", InParams.OperatorSettings);
119 Объявляет — FFloatReadRef InPitchShiftReadRef = InputData.GetOrCreateDefaultDataReadReference<float>("PitchShift", InParams.OperatorSettings);
120 Объявляет — FBoolReadRef InLoopReadRef = InputData.GetOrCreateDefaultDataReadReference<bool>("Loop", InParams.OperatorSettings);
122 Объявляет — TOptional<FAudioBufferReadRef> InPhaseModReadRef;
123 Если (const FAnyDataReference* DataRef = InputData.FindDataReference("PhaseMod"))
125   Записывает в InPhaseModReadRef значение InputData.GetDataReadReference<FAudioBuffer>("PhaseMod")
128 Возвращает MakeUnique<FMetaSoundWaveTablePlayerNodeOperator>(InParams, InWaveTableBankReadRef, InIndexReadRef, InPlayReadRef, InStopReadRef, InSyncReadRef, InPitchShiftReadRef, InLoopReadRef, MoveTemp(InPhaseModReadRef))
```

<a id="sym-681156"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::FMetaSoundWaveTablePlayerNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 131 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::FMetaSoundWaveTablePlayerNodeOperator(const FBuildOperatorParams & InParams,const FWaveTableBankAssetReadRef & InWaveTableBankReadRef,const FInt32ReadRef & InIndexReadRef,const FTriggerReadRef & InPlayReadRef,const FTriggerReadRef & InStopReadRef,const FTriggerReadRef & InSyncReadRef,const FFloatReadRef & InPitchShiftReadRef,const FBoolReadRef & InLoopReadRef,TOptional<FAudioBufferReadRef> && InPhaseModReadRef)
```

AST · строки 131–159

```
142 Инициализирует — : SampleRate(InParams.OperatorSettings.GetSampleRate()) , WaveTableBankReadRef(InWaveTableBankReadRef) , IndexReadRef(InIndexReadRef) , PlayReadRef(InPlayReadRef) , StopReadRef(InStopReadRef) , SyncReadRef(InSyncReadRef) , PitchShiftReadRef(InPitchShiftReadRef) , LoopReadRef(InLoopReadRef) , PhaseModReadRef(MoveTemp(InPhaseModReadRef)) , OutBufferWriteRef(TDataWriteReferenceFactory<FAudioBuffer>::CreateAny(InParams.OperatorSettings)) , OutOnFinishedRef(TDataWriteReferenceFactory<FTrigger>::CreateExplicitArgs(InParams.OperatorSettings))
154 Объявляет — const float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
155 Если (BlockRate > 0.0f)
157   Записывает в BlockPeriod значение 1.0f / BlockRate
```

<a id="sym-681157"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::~FMetaSoundWaveTablePlayerNodeOperator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 161 · prototype

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::~FMetaSoundWaveTablePlayerNodeOperator()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681158"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 163 · function

```
void Metasound::FMetaSoundWaveTablePlayerNodeOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 163–177

```
165 Вызывает InOutVertexData.BindReadVertex("WaveTableBank", WaveTableBankReadRef)
166 Вызывает InOutVertexData.BindReadVertex("Index", IndexReadRef)
167 Вызывает InOutVertexData.BindReadVertex("Play", PlayReadRef)
168 Вызывает InOutVertexData.BindReadVertex("Stop", StopReadRef)
169 Вызывает InOutVertexData.BindReadVertex("Sync", SyncReadRef)
170 Вызывает InOutVertexData.BindReadVertex("PitchShift", PitchShiftReadRef)
171 Вызывает InOutVertexData.BindReadVertex("Loop", LoopReadRef)
173 Если (PhaseModReadRef.IsSet())
175   Вызывает InOutVertexData.BindReadVertex("PhaseMod", *PhaseModReadRef)
```

<a id="sym-681159"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 179 · function

```
void Metasound::FMetaSoundWaveTablePlayerNodeOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 179–183

```
181 Вызывает InOutVertexData.BindReadVertex("MonoOut", OutBufferWriteRef)
182 Вызывает InOutVertexData.BindReadVertex("OnFinished", OutOnFinishedRef)
```

<a id="sym-681160"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 185 · function

```
void Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute()
```

AST · строки 185–291

```
187 Объявляет — using namespace WaveTable;
189 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FMetaSoundWaveTablePlayerNodeOperator::Execute)
191 Объявляет — FTrigger& OnFinishedTrigger = *OutOnFinishedRef;
192 Вызывает OnFinishedTrigger.AdvanceBlock()
194 Объявляет — FAudioBuffer& OutBuffer = *OutBufferWriteRef;
195 Вызывает OutBuffer.Zero()
196 Объявляет — auto GetLastTriggerFrame = [](const FTriggerReadRef& Trigger) { int32 LastIndex = INDEX_NONE; Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); }); return LastIndex; };
206 Объявляет — bool bIsStopping = false;
207 Объявляет — const int32 LastPlayFrame = GetLastTriggerFrame(PlayReadRef);
208 Объявляет — int32 LastCompleteFrame = GetLastTriggerFrame(StopReadRef);
209 Если (LastPlayFrame >= 0 || LastCompleteFrame >= 0)
211   Объявляет — const bool bWasPlaying = bPlaying;
212   Записывает в bPlaying значение LastPlayFrame > LastCompleteFrame
213   Записывает в bIsStopping значение bWasPlaying && !bPlaying
216 Если (bPlaying || bIsStopping)
218   Объявляет — const FTrigger& SyncTrigger = *SyncReadRef;
219   Объявляет — TArrayView<float> SyncBufferView;
220   Если (SyncTrigger.IsTriggered())
222     Вызывает SyncBuffer.SetNum(OutBuffer.Num())
223     Вызывает FMemory::Memset(SyncBuffer.GetData(), 0, sizeof(float) * SyncBuffer.Num())
224     Вызывает SyncTrigger.ExecuteBlock( [](int32 StartFrame, int32 EndFrame) {}, [this](int32 StartFrame, int32 EndFrame) { SyncBuffer[StartFrame] = 1.0f; } )
231     Записывает в SyncBufferView значение SyncBuffer
234   Объявляет — TArrayView<const float> PhaseMod;
235   Если (PhaseModReadRef.IsSet())
237     Объявляет — const FAudioBuffer& Buffer = *(*PhaseModReadRef);
238     Записывает в PhaseMod значение { Buffer.GetData(), Buffer.Num() }
241   Объявляет — const FWaveTableBankAsset& BankAsset = *WaveTableBankReadRef;
242   Объявляет — FWaveTableBankAssetProxyPtr BankProxy = BankAsset.GetProxy();
243   Если (BankProxy.IsValid())
245     Объявляет — const float BankSampleRate = BankProxy->GetSampleMode() == EWaveTableSamplingMode::FixedResolution ? SampleRate : (float)BankProxy->GetSampleRate();
246     Объявляет — float FreqRatio = 1.0f;
247     Если (ensureAlwaysMsgf(SampleRate > 0, TEXT("SampleRate must always be non-zero and positive")))
249       Объявляет — const float PitchShift = FMath::Clamp(*PitchShiftReadRef, -MaxAbsPitchShiftInSemitones, MaxAbsPitchShiftInSemitones);
250       Записывает в FreqRatio значение Audio::GetFrequencyMultiplier(PitchShift) * (BankSampleRate / SampleRate)
253     Объявляет — const TArray<FWaveTableData>& WaveTableData = BankProxy->GetWaveTableData();
254     Если (!WaveTableData.IsEmpty())
256       Объявляет — const int32 TableIndex = FMath::Abs(*IndexReadRef) % WaveTableData.Num();
258       Объявляет — const FWaveTableData& Entry = WaveTableData[TableIndex];
259       Объявляет — const float Duration = Entry.GetNumSamples() / SampleRate;
260       Объявляет — const float Freq = FreqRatio / Duration;
261       Вызывает Sampler.SetFreq(Freq * BlockPeriod)
263       Объявляет — const bool bIsLooping = *LoopReadRef;
264       Вызывает Sampler.SetOneShot(!bIsLooping)
266       Вызывает Sampler.Process(WaveTableData[TableIndex], {}, PhaseMod, SyncBufferView, OutBuffer)
268       Если (LastCompleteFrame > 0)
270         Вызывает checkf(LastCompleteFrame < OutBuffer.Num(), TEXT("LastCompleteFrame/output buffer size mismatch"))
271         Вызывает FMemory::Memzero(OutBuffer.GetData() + LastCompleteFrame, sizeof(float) * (OutBuffer.Num() - LastCompleteFrame))
273       Иначе
275         Объявляет — const int32 IndexFinished = Sampler.GetIndexFinished();
276         Если (IndexFinished >= 0)
278           Записывает в bIsStopping значение true
279           Записывает в bPlaying значение false
280           Записывает в LastCompleteFrame значение IndexFinished
287 Если (bIsStopping)
289   Вызывает OnFinishedTrigger.TriggerFrame(LastCompleteFrame)
```

<a id="sym-681161"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 197 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202(const FTriggerReadRef& Trigger)
```

Лямбда AST · строки 197–204

```
196 Захват лямбды — []
198 Объявляет — int32 LastIndex = INDEX_NONE;
199 Вызывает Trigger->ExecuteBlock([](int32, int32) {}, [&LastIndex](int32 StartFrame, int32 EndFrame) { LastIndex = FMath::Max(LastIndex, StartFrame); })
203 Возвращает LastIndex
```

<a id="sym-681162"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202::__anon377eef360302

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 199 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202::__anon377eef360302(int32, int32)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Пустое тело функции.
```

<a id="sym-681163"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202::__anon377eef360402

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 200 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360202::__anon377eef360402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&LastIndex]
201 Записывает в LastIndex значение FMath::Max(LastIndex, StartFrame)
```

<a id="sym-681164"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360502

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 225 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Пустое тело функции.
```

<a id="sym-681165"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360602

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 227 · function

```
Metasound::FMetaSoundWaveTablePlayerNodeOperator::Execute::__anon377eef360602(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [this]
228 Записывает в SyncBuffer[StartFrame] значение 1.0f
```

<a id="sym-681166"></a>

## Metasound::FMetaSoundWaveTablePlayerNodeOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Private/MetasoundWaveTablePlayerNode.cpp, строка 293 · function

```
void Metasound::FMetaSoundWaveTablePlayerNodeOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 293–310

```
295 Объявляет — const float BlockRate = InParams.OperatorSettings.GetActualBlockRate();
296 Записывает в SampleRate значение InParams.OperatorSettings.GetSampleRate()
297 Если (BlockRate > 0.0f)
299   Записывает в BlockPeriod значение 1.0f / BlockRate
302 Записывает в bPlaying значение false
303 Если (SyncBuffer.Num() > 0)
305   Вызывает FMemory::Memset(SyncBuffer.GetData(), 0, sizeof(float) * SyncBuffer.Num())
307 Записывает в Sampler значение WaveTable::FWaveTableSampler{}
308 Вызывает OutBufferWriteRef->Zero()
309 Вызывает OutOnFinishedRef->Reset()
```

<a id="sym-681167"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 19 · prototype

```
UE_API const FName & Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0680.md#sym-679961)

<a id="sym-681168"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 20 · prototype

```
UE_API const FName & Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetDataType()
```

[Разбор связанной реализации](symbols-0680.md#sym-679962)

<a id="sym-681169"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerMemberName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 21 · prototype

```
UE_API FName Metasound::Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerMemberName(const Audio::FDeviceId InDeviceID,const uint32 InAudioBusID)
```

[Разбор связанной реализации](symbols-0680.md#sym-679963)

<a id="sym-681170"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 26 · function

```
const TArray<FAnalyzerOutput> & Metasound::Engine::FVertexAnalyzerAudioBusWriter::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 26–30

```
28 Объявляет — static const TArray<FAnalyzerOutput> Outputs;
29 Возвращает Outputs
```

<a id="sym-681171"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FVertexAnalyzerAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 33 · prototype

```
UE_API Metasound::Engine::FVertexAnalyzerAudioBusWriter::FVertexAnalyzerAudioBusWriter(const FCreateAnalyzerParams & InParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-681172"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::~FVertexAnalyzerAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 34 · prototype

```
Metasound::Engine::FVertexAnalyzerAudioBusWriter::~FVertexAnalyzerAudioBusWriter()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681173"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::Execute

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 36 · prototype

```
UE_API void Metasound::Engine::FVertexAnalyzerAudioBusWriter::Execute()
```

[Разбор связанной реализации](symbols-0680.md#sym-679965)

<a id="sym-681174"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 44 · prototype

```
FString Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::ToString() const
```

[Разбор связанной реализации](symbols-0680.md#sym-679966)

<a id="sym-681175"></a>

## Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::FromString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Analysis/MetasoundVertexAnalyzerAudioBusWriter.h, строка 45 · prototype

```
FBusAddress Metasound::Engine::FVertexAnalyzerAudioBusWriter::FBusAddress::FromString(const FString & InAnalyzerMemberName)
```

[Разбор связанной реализации](symbols-0680.md#sym-679967)

<a id="sym-681176"></a>

## Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 36 · prototype

```
UE_INTERNAL UE_API Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator(UMetaSoundBuilderBase & InBuilder)
```

Комментарий исходника

```
Constructor exposed to enable testing configurator that wraps a
transient builder. Not for use with runtime or editor behavior.
```

<a id="sym-681177"></a>

## Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 39 · prototype

```
UE_API Metasound::Engine::FDocumentConfigurator::FDocumentConfigurator(const FArgs & Args)
```

Реализация для этой записи пока не установлена.

<a id="sym-681178"></a>

## Metasound::Engine::FDocumentConfigurator::~FDocumentConfigurator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 40 · prototype

```
UE_API Metasound::Engine::FDocumentConfigurator::~FDocumentConfigurator()
```

[Разбор связанной реализации](symbols-0681.md#sym-680006)

<a id="sym-681179"></a>

## Metasound::Engine::FDocumentConfigurator::Reflect

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 44 · prototype

```
Metasound::Engine::FDocumentConfigurator::Reflect(FMetasoundFrontendGraphLayer InLayer,FString & OutCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-681180"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 53 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FInterface Interface)
```

Реализация для этой записи пока не установлена.

<a id="sym-681181"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 64 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FInput Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-681182"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 74 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FInputNode InputNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-681183"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 86 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FOutput Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-681184"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 95 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FVariable Variable)
```

Реализация для этой записи пока не установлена.

<a id="sym-681185"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 104 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FVariableSetNode Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-681186"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 113 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FVariableGetNode Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-681187"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 122 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FVariableGetDelayedNode Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-681188"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 132 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FNode Node)
```

Реализация для этой записи пока не установлена.

<a id="sym-681189"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 142 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FEdge Edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-681190"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 151 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FEdgeFromInput Edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-681191"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 160 · prototype

```
Metasound::Engine::FDocumentConfigurator::Add(FEdgeToOutput Edge)
```

Реализация для этой записи пока не установлена.

<a id="sym-681192"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 163 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(TArray<TemplateType> Args)
```

Границы Ctags · строки 163–171

```
165 Перебор — for (TemplateType& TemplateArgs : Args)
167   Вызывает Add(MoveTemp(TemplateArgs))
170 Возвращает *this
```

<a id="sym-681193"></a>

## Metasound::Engine::FDocumentConfigurator::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 174 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Add(TArray<FInterface> Interfaces)
```

Границы Ctags · строки 174–177

```
176 Возвращает AddInternal(MoveTemp(Interfaces))
```

<a id="sym-681194"></a>

## Metasound::Engine::FDocumentConfigurator::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 180 · prototype

```
Metasound::Engine::FDocumentConfigurator::GetBuilder()
```

Реализация для этой записи пока не установлена.

<a id="sym-681195"></a>

## Metasound::Engine::FDocumentConfigurator::ResetDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 183 · prototype

```
Metasound::Engine::FDocumentConfigurator::ResetDocument()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 934](symbols-0681.md#sym-680005)

<a id="sym-681196"></a>

## Metasound::Engine::FDocumentConfigurator::SetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 186 · prototype

```
Metasound::Engine::FDocumentConfigurator::SetBuildPage(FName PageName)
```

Реализация для этой записи пока не установлена.

<a id="sym-681197"></a>

## Metasound::Engine::FDocumentConfigurator::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 194 · prototype

```
Metasound::Engine::FDocumentConfigurator::Set(FInputLocation Location)
```

Реализация для этой записи пока не установлена.

<a id="sym-681198"></a>

## Metasound::Engine::FDocumentConfigurator::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 203 · prototype

```
Metasound::Engine::FDocumentConfigurator::Set(FNodeInputDefault Input)
```

Реализация для этой записи пока не установлена.

<a id="sym-681199"></a>

## Metasound::Engine::FDocumentConfigurator::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 206 · function

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::Set(TArray<TemplateType> Args)
```

Границы Ctags · строки 206–214

```
208 Перебор — for (TemplateType& TemplateArgs : Args)
210   Вызывает Set(MoveTemp(TemplateArgs))
213 Возвращает *this
```

<a id="sym-681200"></a>

## Metasound::Engine::FDocumentConfigurator::Succeeded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 217 · prototype

```
Metasound::Engine::FDocumentConfigurator::Succeeded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-681201"></a>

## Metasound::Engine::FDocumentConfigurator::AddInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundDocumentConfigurator.h, строка 220 · prototype

```
FDocumentConfigurator & Metasound::Engine::FDocumentConfigurator::AddInternal(TArray<FInterface> Interfaces)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 176](symbols-0682.md#sym-681193)

<a id="sym-681202"></a>

## FMetaSoundRandomizerTemplate::~FMetaSoundRandomizerTemplate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 23 · prototype

```
FMetaSoundRandomizerTemplate::~FMetaSoundRandomizerTemplate()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681203"></a>

## FMetaSoundRandomizerTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 26 · prototype

```
UE_INTERNAL UE_API bool FMetaSoundRandomizerTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-681204"></a>

## FMetaSoundRandomizerTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 31 · prototype

```
FMetaSoundRandomizerTemplate::GetEditorOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-681205"></a>

## FMetaSoundRandomizerTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 34 · prototype

```
FMetaSoundRandomizerTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-681206"></a>

## FMetaSoundRandomizerTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 37 · prototype

```
FMetaSoundRandomizerTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-681207"></a>

## FMetaSoundRandomizerTemplate::RemoveInvalidSounds

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/DocumentTemplates/MetasoundRandomizerTemplate.h, строка 41 · prototype

```
UE_API bool FMetaSoundRandomizerTemplate::RemoveInvalidSounds(const FMetaSoundFrontendDocumentBuilder & ParentBuilder,bool bRemoveNullEntries,TArray<TObjectPtr<USoundWave>> & OutSounds)
```

[Разбор связанной реализации](symbols-0681.md#sym-680042)

Комментарий исходника

```
Helper function to remove sounds that cannot be referenced by randomizer (i.e. if the sounds are not exactly of type USoundWave
or, optionally, if the underlying pointer is null). Returns true if sounds were removed, false if not.
```

<a id="sym-681208"></a>

## Metasound::Engine::IMetasoundEngineModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/IMetasoundEngineModule.h, строка 45 · prototype

```
void Metasound::Engine::IMetasoundEngineModule::StartupModule()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681209"></a>

## Metasound::Engine::IMetasoundEngineModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/IMetasoundEngineModule.h, строка 46 · prototype

```
void Metasound::Engine::IMetasoundEngineModule::ShutdownModule()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681210"></a>

## Metasound::Engine::IMetasoundEngineModule::PrimeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/IMetasoundEngineModule.h, строка 50 · prototype

```
void Metasound::Engine::IMetasoundEngineModule::PrimeAssetManager()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681211"></a>

## Metasound::Engine::IMetasoundEngineModule::GetOnGraphRegisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/IMetasoundEngineModule.h, строка 53 · prototype

```
FOnMetasoundGraphRegister & Metasound::Engine::IMetasoundEngineModule::GetOnGraphRegisteredDelegate()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681212"></a>

## Metasound::Engine::IMetasoundEngineModule::GetOnGraphUnregisteredDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/IMetasoundEngineModule.h, строка 54 · prototype

```
FOnMetasoundGraphUnregister & Metasound::Engine::IMetasoundEngineModule::GetOnGraphUnregisteredDelegate()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681213"></a>

## Metasound::Engine::InputFormatMonoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 18 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatMonoInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680105)

<a id="sym-681214"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 19 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatMonoInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680106)

<a id="sym-681215"></a>

## Metasound::Engine::InputFormatMonoInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 20 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatMonoInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680109)

<a id="sym-681216"></a>

## Metasound::Engine::InputFormatStereoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 31 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatStereoInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680110)

<a id="sym-681217"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 32 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatStereoInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680111)

<a id="sym-681218"></a>

## Metasound::Engine::InputFormatStereoInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 33 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatStereoInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680114)

<a id="sym-681219"></a>

## Metasound::Engine::InputFormatQuadInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 46 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatQuadInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680115)

<a id="sym-681220"></a>

## Metasound::Engine::InputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 47 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatQuadInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680116)

<a id="sym-681221"></a>

## Metasound::Engine::InputFormatQuadInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 48 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatQuadInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680118)

<a id="sym-681222"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 63 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatFiveDotOneInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680119)

<a id="sym-681223"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 64 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatFiveDotOneInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680120)

<a id="sym-681224"></a>

## Metasound::Engine::InputFormatFiveDotOneInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 65 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatFiveDotOneInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680122)

<a id="sym-681225"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 82 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatSevenDotOneInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680123)

<a id="sym-681226"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 83 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatSevenDotOneInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680124)

<a id="sym-681227"></a>

## Metasound::Engine::InputFormatSevenDotOneInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 84 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatSevenDotOneInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680126)

<a id="sym-681228"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 94 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::InputFormatChannelAgnosticInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680127)

<a id="sym-681229"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 95 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::InputFormatChannelAgnosticInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680128)

<a id="sym-681230"></a>

## Metasound::Engine::InputFormatChannelAgnosticInterface::CreateBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInputFormatInterfaces.h, строка 96 · prototype

```
TArray<FMetasoundFrontendInterfaceBinding> Metasound::Engine::InputFormatChannelAgnosticInterface::CreateBindings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680130)

<a id="sym-681231"></a>

## Metasound::Engine::RegisterInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInterfaceBindings.h, строка 9 · prototype

```
void Metasound::Engine::RegisterInterfaceBindings(const TArray<FMetasoundFrontendInterfaceBinding> & InBindings)
```

[Разбор связанной реализации](symbols-0681.md#sym-680166)

<a id="sym-681232"></a>

## Metasound::Engine::UnregisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInterfaceBindings.h, строка 10 · prototype

```
bool Metasound::Engine::UnregisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,const FMetasoundFrontendVersion & InOutputInterfaceVersion)
```

[Разбор связанной реализации](symbols-0681.md#sym-680167)

<a id="sym-681233"></a>

## Metasound::Engine::UnregisterAllInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundInterfaceBindings.h, строка 11 · prototype

```
bool Metasound::Engine::UnregisterAllInterfaceBindings(const FMetasoundFrontendVersion & InInputInterfaceVersion)
```

[Разбор связанной реализации](symbols-0681.md#sym-680168)

<a id="sym-681234"></a>

## Metasound::Engine::OutputFormatMonoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 36 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatMonoInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680180)

<a id="sym-681235"></a>

## Metasound::Engine::OutputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 39 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatMonoInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0681.md#sym-680181)

<a id="sym-681236"></a>

## Metasound::Engine::OutputFormatMonoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 40 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatMonoInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680182)

<a id="sym-681237"></a>

## Metasound::Engine::OutputFormatStereoInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 51 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatStereoInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680184)

<a id="sym-681238"></a>

## Metasound::Engine::OutputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 54 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatStereoInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0681.md#sym-680185)

<a id="sym-681239"></a>

## Metasound::Engine::OutputFormatStereoInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 55 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatStereoInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680186)

<a id="sym-681240"></a>

## Metasound::Engine::OutputFormatQuadInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 68 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatQuadInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680188)

<a id="sym-681241"></a>

## Metasound::Engine::OutputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 71 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatQuadInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0681.md#sym-680189)

<a id="sym-681242"></a>

## Metasound::Engine::OutputFormatQuadInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 72 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatQuadInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680190)

<a id="sym-681243"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 87 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatFiveDotOneInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680192)

<a id="sym-681244"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 90 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0681.md#sym-680193)

<a id="sym-681245"></a>

## Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 91 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatFiveDotOneInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680194)

<a id="sym-681246"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 108 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatSevenDotOneInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680196)

<a id="sym-681247"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 111 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0681.md#sym-680197)

<a id="sym-681248"></a>

## Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 112 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatSevenDotOneInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680198)

<a id="sym-681249"></a>

## Metasound::Engine::OutputFormatChannelAgnosticInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 122 · prototype

```
const FMetasoundFrontendVersion & Metasound::Engine::OutputFormatChannelAgnosticInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680200)

<a id="sym-681250"></a>

## Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 123 · prototype

```
Audio::FParameterInterfacePtr Metasound::Engine::OutputFormatChannelAgnosticInterface::CreateInterface()
```

[Разбор связанной реализации](symbols-0681.md#sym-680201)

<a id="sym-681251"></a>

## Metasound::Engine::GetOutputAudioFormatInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Interfaces/MetasoundOutputFormatInterfaces.h, строка 136 · prototype

```
const FOutputAudioFormatInfoMap & Metasound::Engine::GetOutputAudioFormatInfo()
```

[Разбор связанной реализации](symbols-0681.md#sym-680203)

Комментарий исходника

```
Return a map containing all the supported output audio formats for a MetaSound.
```

<a id="sym-681252"></a>

## UMetasoundEditorGraphBase::IsEditorOnly

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 40 · function

```
bool UMetasoundEditorGraphBase::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-681253"></a>

## UMetasoundEditorGraphBase::NeedsLoadForEditorGame

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 41 · function

```
bool UMetasoundEditorGraphBase::NeedsLoadForEditorGame() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-681254"></a>

## UMetasoundEditorGraphBase::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 43 · function

```
void UMetasoundEditorGraphBase::RegisterGraphWithFrontend(Metasound::Frontend::FMetaSoundAssetRegistrationOptions * RegOptions=nullptr)
```

Границы Ctags · строки 43–47

```
47 Объявляет — static FMetasoundFrontendDocumentModifyContext InvalidModifyData;
47 Возвращает InvalidModifyData
```

<a id="sym-681255"></a>

## UMetasoundEditorGraphBase::GetModifyContext

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 50 · function

```
const FMetasoundFrontendDocumentModifyContext & UMetasoundEditorGraphBase::GetModifyContext() const
```

Границы Ctags · строки 50–50

```
50 Объявляет — static const FMetasoundFrontendDocumentModifyContext InvalidModifyData;
50 Возвращает InvalidModifyData
```

<a id="sym-681256"></a>

## UMetasoundEditorGraphBase::ClearVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 53 · function

```
void UMetasoundEditorGraphBase::ClearVersionedOnLoad()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-681257"></a>

## UMetasoundEditorGraphBase::GetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 56 · function

```
bool UMetasoundEditorGraphBase::GetVersionedOnLoad() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-681258"></a>

## UMetasoundEditorGraphBase::SetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 59 · function

```
void UMetasoundEditorGraphBase::SetVersionedOnLoad()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-681259"></a>

## UMetasoundEditorGraphBase::MigrateEditorDocumentData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 61 · prototype

```
void UMetasoundEditorGraphBase::MigrateEditorDocumentData(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681260"></a>

## UMetaSoundPatch::UMetaSoundPatch

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 102 · prototype

```
UE_API UMetaSoundPatch::UMetaSoundPatch(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0681.md#sym-680207)

<a id="sym-681261"></a>

## UMetaSoundPatch::GetDocumentPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 125 · function

```
FName UMetaSoundPatch::GetDocumentPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMetaSoundPatch, RootMetaSoundDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает GET_MEMBER_NAME_CHECKED(UMetaSoundPatch, RootMetaSoundDocument)
```

<a id="sym-681262"></a>

## UMetaSoundPatch::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 131 · prototype

```
UE_API FText UMetaSoundPatch::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680224)

Комментарий исходника

```
Name to display in editors
```

<a id="sym-681263"></a>

## UMetaSoundPatch::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 136 · prototype

```
UE_API UEdGraph * UMetaSoundPatch::GetGraph() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680222)

Комментарий исходника

```
Returns the graph associated with this Metasound. Graph is required to be referenced on
Metasound UObject for editor serialization purposes.
@return Editor graph associated with UMetaSoundSource.
```

<a id="sym-681264"></a>

## UMetaSoundPatch::GetGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 137 · prototype

```
UE_API UEdGraph & UMetaSoundPatch::GetGraphChecked() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680223)

<a id="sym-681265"></a>

## UMetaSoundPatch::MigrateEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 138 · prototype

```
UE_API void UMetaSoundPatch::MigrateEditorGraph(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

[Разбор связанной реализации](symbols-0681.md#sym-680221)

<a id="sym-681266"></a>

## UMetaSoundPatch::SetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 143 · function

```
void UMetaSoundPatch::SetGraph(UEdGraph * InGraph)
```

AST · строки 143–146

```
145 Записывает в EditorGraph значение CastChecked<UMetasoundEditorGraphBase>(InGraph)
```

<a id="sym-681267"></a>

## UMetaSoundPatch::GetAssetRegistryTags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 149 · prototype

```
UE_API void UMetaSoundPatch::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680225)

<a id="sym-681268"></a>

## UMetaSoundPatch::GetAssetPathChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 151 · prototype

```
UE_API FTopLevelAssetPath UMetaSoundPatch::GetAssetPathChecked() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680226)

<a id="sym-681269"></a>

## UMetaSoundPatch::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 152 · prototype

```
UE_API const UClass & UMetaSoundPatch::GetBaseMetaSoundUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680210)

<a id="sym-681270"></a>

## UMetaSoundPatch::GetBuilderUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 153 · prototype

```
UE_API const UClass & UMetaSoundPatch::GetBuilderUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680211)

<a id="sym-681271"></a>

## UMetaSoundPatch::GetConstDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 154 · prototype

```
UE_API const FMetasoundFrontendDocument & UMetaSoundPatch::GetConstDocument() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680212)

<a id="sym-681272"></a>

## UMetaSoundPatch::GetDefaultAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 155 · prototype

```
UE_API EMetasoundFrontendClassAccessFlags UMetaSoundPatch::GetDefaultAccessFlags() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680213)

<a id="sym-681273"></a>

## UMetaSoundPatch::PreDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 158 · prototype

```
UE_API void UMetaSoundPatch::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0681.md#sym-680214)

<a id="sym-681274"></a>

## UMetaSoundPatch::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 159 · prototype

```
UE_API void UMetaSoundPatch::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0681.md#sym-680215)

<a id="sym-681275"></a>

## UMetaSoundPatch::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 160 · prototype

```
UE_API void UMetaSoundPatch::PostEditUndo()
```

[Разбор связанной реализации](symbols-0681.md#sym-680216)

<a id="sym-681276"></a>

## UMetaSoundPatch::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 161 · prototype

```
UE_API EDataValidationResult UMetaSoundPatch::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680217)

<a id="sym-681277"></a>

## UMetaSoundPatch::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 165 · prototype

```
UE_API void UMetaSoundPatch::BeginDestroy()
```

[Разбор связанной реализации](symbols-0681.md#sym-680218)

<a id="sym-681278"></a>

## UMetaSoundPatch::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 166 · prototype

```
UE_API void UMetaSoundPatch::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0681.md#sym-680219)

<a id="sym-681279"></a>

## UMetaSoundPatch::Serialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 167 · prototype

```
UE_API void UMetaSoundPatch::Serialize(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-0681.md#sym-680220)

<a id="sym-681280"></a>

## UMetaSoundPatch::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 168 · prototype

```
UE_API void UMetaSoundPatch::PostLoad()
```

[Разбор связанной реализации](symbols-0681.md#sym-680227)

<a id="sym-681281"></a>

## UMetaSoundPatch::ConformObjectToDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 170 · function

```
bool UMetaSoundPatch::ConformObjectToDocument()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–170

```
170 Возвращает false
```

<a id="sym-681282"></a>

## UMetaSoundPatch::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 172 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMetaSoundPatch::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0681.md#sym-680229)

<a id="sym-681283"></a>

## UMetaSoundPatch::GetReferencedAssetClassKeys

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 174 · function

```
const TSet<FString> & UMetaSoundPatch::GetReferencedAssetClassKeys() const
```

Границы Ctags · строки 174–177

```
176 Возвращает ReferencedAssetClassKeys
```

<a id="sym-681284"></a>

## UMetaSoundPatch::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 178 · prototype

```
UE_API TArray<FMetasoundAssetBase * > UMetaSoundPatch::GetReferencedAssets() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680230)

<a id="sym-681285"></a>

## UMetaSoundPatch::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 182 · prototype

```
UE_API void UMetaSoundPatch::OnAsyncReferencedAssetsLoaded(const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

[Разбор связанной реализации](symbols-0681.md#sym-680231)

<a id="sym-681286"></a>

## UMetaSoundPatch::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 185 · function

```
UObject * UMetaSoundPatch::GetOwningAsset()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 185–188

```
187 Возвращает this
```

<a id="sym-681287"></a>

## UMetaSoundPatch::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 190 · function

```
const UObject * UMetaSoundPatch::GetOwningAsset() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 190–193

```
192 Возвращает this
```

<a id="sym-681288"></a>

## UMetaSoundPatch::IsActivelyBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 195 · prototype

```
UE_API bool UMetaSoundPatch::IsActivelyBuilding() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680232)

<a id="sym-681289"></a>

## UMetaSoundPatch::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 199 · prototype

```
UE_API void UMetaSoundPatch::SetReferencedAssets(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

[Разбор связанной реализации](symbols-0681.md#sym-680228)

<a id="sym-681290"></a>

## UMetaSoundPatch::GetDocumentAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 205 · prototype

```
UE_API Metasound::Frontend::FDocumentAccessPtr UMetaSoundPatch::GetDocumentAccessPtr(bool bReloadBuilder=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680208)

<a id="sym-681291"></a>

## UMetaSoundPatch::GetDocumentConstAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 206 · prototype

```
UE_API Metasound::Frontend::FConstDocumentAccessPtr UMetaSoundPatch::GetDocumentConstAccessPtr() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680209)

<a id="sym-681292"></a>

## UMetaSoundPatch::GetDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 209 · function

```
FMetasoundFrontendDocument & UMetaSoundPatch::GetDocument()
```

Границы Ctags · строки 209–212

```
211 Возвращает RootMetaSoundDocument
```

<a id="sym-681293"></a>

## UMetaSoundPatch::OnBeginActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 214 · prototype

```
UE_API void UMetaSoundPatch::OnBeginActiveBuilder()
```

[Разбор связанной реализации](symbols-0681.md#sym-680233)

<a id="sym-681294"></a>

## UMetaSoundPatch::OnFinishActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/Metasound.h, строка 215 · prototype

```
UE_API void UMetaSoundPatch::OnFinishActiveBuilder()
```

[Разбор связанной реализации](symbols-0681.md#sym-680234)

<a id="sym-681295"></a>

## Metasound::Engine::DeinitializeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 30 · prototype

```
void Metasound::Engine::DeinitializeAssetManager()
```

[Разбор связанной реализации](symbols-0681.md#sym-680320)

<a id="sym-681296"></a>

## Metasound::Engine::InitializeAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 31 · prototype

```
void Metasound::Engine::InitializeAssetManager()
```

[Разбор связанной реализации](symbols-0681.md#sym-680321)

<a id="sym-681297"></a>

## Metasound::Engine::FMetaSoundAssetManager::FMetaSoundAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 54 · prototype

```
Metasound::Engine::FMetaSoundAssetManager::FMetaSoundAssetManager()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681298"></a>

## Metasound::Engine::FMetaSoundAssetManager::~FMetaSoundAssetManager

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 55 · prototype

```
UE_API Metasound::Engine::FMetaSoundAssetManager::~FMetaSoundAssetManager()
```

[Разбор связанной реализации](symbols-0681.md#sym-680241)

<a id="sym-681299"></a>

## Metasound::Engine::FMetaSoundAssetManager::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 57 · function

```
FMetaSoundAssetManager * Metasound::Engine::FMetaSoundAssetManager::Get()
```

AST · строки 57–61

```
59 Объявляет — using namespace Frontend;
60 Возвращает static_cast<FMetaSoundAssetManager*>(IMetaSoundAssetManager::Get())
```

<a id="sym-681300"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 63 · function

```
FMetaSoundAssetManager & Metasound::Engine::FMetaSoundAssetManager::GetChecked()
```

Границы Ctags · строки 63–67

```
65 Объявляет — using namespace Frontend;
66 Возвращает static_cast<FMetaSoundAssetManager&>(IMetaSoundAssetManager::GetChecked())
```

<a id="sym-681301"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 77 · prototype

```
UE_API Frontend::FMetaSoundAssetClassInfo Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfo(const FTopLevelAssetPath & InPath) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680259)

Комментарий исходника

```
Attempts to find the most recent class query info for the asset at the given path without loading asset.
1. If asset is loaded, builds tag data from asset (to ensure version provided is "freshest" if it has been edited but not re-serialized.
2. If asset is not loaded:
a. Returns entry in Manager if sole entry found.
b. If not registered or multiple entries found (may be more than one due to errors in duplication of assets, improper plugin migration), builds directly from the asset data last serialized with the given path/asset.
c. If the asset data is out-of-date or not found, returns invalid query info.
```

<a id="sym-681302"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 83 · prototype

```
UE_API TArray<Frontend::FMetaSoundClassInfo> Metasound::Engine::FMetaSoundAssetManager::FindRegisteredClassInfo(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680260)

Комментарий исходника

```
Returns all asset query info with the given asset key (may be more than one due to errors in duplication
of assets, improper plugin migration, etc. but should usually just be a single entry) registered
with the manager. Info may not be returned if the asset has yet to be registered with the MetaSoundAssetManager
or may be out-of-date if edited after last registration attempt via AddOrUpdate... calls.
```

<a id="sym-681303"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 85 · prototype

```
UE_API FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::GetAssetKey(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680270)

<a id="sym-681304"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetActiveAsyncLoadRequestCount

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 88 · prototype

```
UE_API int32 Metasound::Engine::FMetaSoundAssetManager::GetActiveAsyncLoadRequestCount() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680267)

<a id="sym-681305"></a>

## Metasound::Engine::FMetaSoundAssetManager::IsInitialAssetScanComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 91 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::IsInitialAssetScanComplete() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680271)

<a id="sym-681306"></a>

## Metasound::Engine::FMetaSoundAssetManager::RebuildDenyListCache

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 94 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RebuildDenyListCache(const UAssetManager & InAssetManager)
```

[Разбор связанной реализации](symbols-0681.md#sym-680282)

<a id="sym-681307"></a>

## Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 96 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RegisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & Directories)
```

[Разбор связанной реализации](symbols-0681.md#sym-680283)

<a id="sym-681308"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 99 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAsset(TScriptInterface<IMetaSoundDocumentInterface> InMetaSound,const Frontend::FNodeRegistryKey & OldClassKey,const Frontend::FNodeRegistryKey & NewClassKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680293)

<a id="sym-681309"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 100 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInDirectory(const TArray<FMetaSoundAssetDirectory> & InDirectories,const FNodeRegistryKey & OldClassKey,const FNodeRegistryKey & NewClassKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-681310"></a>

## Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 107 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RequestAsyncLoadReferencedAssets(FMetasoundAssetBase & InAssetBase,const TSet<FSoftObjectPath> * Paths=nullptr)
```

[Разбор связанной реализации](symbols-0681.md#sym-680297)

<a id="sym-681311"></a>

## Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 110 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::SearchAndIterateDirectoryAssets(const TArray<FDirectoryPath> & InDirectories,TFunctionRef<void (const FAssetData &)> InFunction) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680300)

<a id="sym-681312"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetCanNotifyAssetTagScanComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 113 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::SetCanNotifyAssetTagScanComplete()
```

[Разбор связанной реализации](symbols-0681.md#sym-680302)

<a id="sym-681313"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 116 · prototype

```
UE_API FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::TryLoadAsset(const FSoftObjectPath & InObjectPath) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680306)

<a id="sym-681314"></a>

## Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 117 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::UnregisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & Directories)
```

[Разбор связанной реализации](symbols-0681.md#sym-680308)

<a id="sym-681315"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddAssetReferences

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 121 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::AddAssetReferences(FMetasoundAssetBase & InAssetBase)
```

[Разбор связанной реализации](symbols-0681.md#sym-680243)

<a id="sym-681316"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 123 · prototype

```
UE_API FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObject(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0681.md#sym-680244)

<a id="sym-681317"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 124 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync(const FAssetData & InAssetData,Frontend::IMetaSoundAssetManager::FOnUpdatedAssetLoaded && OnUpdatedAssetLoaded)
```

[Разбор связанной реализации](symbols-0681.md#sym-680247)

<a id="sym-681318"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 125 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680249)

<a id="sym-681319"></a>

## Metasound::Engine::FMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 127 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::ContainsKey(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680251)

<a id="sym-681320"></a>

## Metasound::Engine::FMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 128 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::ContainsKey(const Frontend::FNodeRegistryKey & InRegistryKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680252)

<a id="sym-681321"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 129 · prototype

```
UE_API FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::FindAsset(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680258)

<a id="sym-681322"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetAsDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 130 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> Metasound::Engine::FMetaSoundAssetManager::FindAssetAsDocumentInterface(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680263)

<a id="sym-681323"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetPath

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 131 · prototype

```
UE_API FTopLevelAssetPath Metasound::Engine::FMetaSoundAssetManager::FindAssetPath(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680264)

<a id="sym-681324"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 132 · prototype

```
UE_API TArray<FTopLevelAssetPath> Metasound::Engine::FMetaSoundAssetManager::FindAssetPaths(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680265)

<a id="sym-681325"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 133 · prototype

```
UE_API FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::GetAsAsset(UObject & InObject) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680268)

<a id="sym-681326"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 134 · prototype

```
UE_API const FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::GetAsAsset(const UObject & InObject) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680269)

<a id="sym-681327"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 136 · prototype

```
UE_API TSet<Frontend::IMetaSoundAssetManager::FAssetRef> Metasound::Engine::FMetaSoundAssetManager::GetReferencedAssets(const FMetasoundAssetBase & InAssetBase) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680274)

<a id="sym-681328"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 137 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchy(FMetasoundAssetBase & InAsset,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680275)

<a id="sym-681329"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 138 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::ReassignClassName(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680277)

<a id="sym-681330"></a>

## Metasound::Engine::FMetaSoundAssetManager::IsAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 141 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::IsAssetClass(const FMetasoundFrontendClassMetadata & ClassMetadata) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680278)

<a id="sym-681331"></a>

## Metasound::Engine::FMetaSoundAssetManager::IterateAssetTagData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 145 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::IterateAssetTagData(TFunctionRef<void (Frontend::FMetaSoundAssetClassInfo)> Iter,bool bIterateDuplicates=false) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680279)

Комментарий исходника

```
Iterates all asset tag data (Only recommended in certain editor contexts, as slow and blocks access to reference map).
```

<a id="sym-681332"></a>

## Metasound::Engine::FMetaSoundAssetManager::IterateReferences

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 149 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::IterateReferences(const FMetaSoundAssetKey & InKey,TFunctionRef<void (const FMetaSoundAssetKey &)> VisitFunction) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680280)

Комментарий исходника

```
Iterates all references of a given asset key entry (Only recommended in certain editor contexts, as can be slow for
deep reference trees and blocks access to reference map).
```

<a id="sym-681333"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 152 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RemoveAsset(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0681.md#sym-680287)

<a id="sym-681334"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 153 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RemoveAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680288)

<a id="sym-681335"></a>

## Metasound::Engine::FMetaSoundAssetManager::RenameAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 154 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::RenameAsset(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0681.md#sym-680291)

<a id="sym-681336"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReregisterLoadedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 155 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::ReregisterLoadedAssets() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680299)

<a id="sym-681337"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetLogActiveAssetsOnShutdown

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 156 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::SetLogActiveAssetsOnShutdown(bool bInLogActiveAssetsOnShutdown)
```

[Разбор связанной реализации](symbols-0681.md#sym-680303)

<a id="sym-681338"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadAssetFromKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 157 · prototype

```
UE_API FMetasoundAssetBase * Metasound::Engine::FMetaSoundAssetManager::TryLoadAssetFromKey(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680304)

<a id="sym-681339"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryGetAssetIDFromClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 158 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::TryGetAssetIDFromClassName(const FMetasoundFrontendClassName & InClassName,FGuid & OutGuid) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680305)

<a id="sym-681340"></a>

## Metasound::Engine::FMetaSoundAssetManager::TryLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 159 · prototype

```
UE_API bool Metasound::Engine::FMetaSoundAssetManager::TryLoadReferencedAssets(const FMetasoundAssetBase & InAssetBase,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680307)

<a id="sym-681341"></a>

## Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 161 · prototype

```
UE_API FMetaSoundAssetManager::FVersionAssetResults Metasound::Engine::FMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders(const TArray<FString> & FolderPaths,EMetasoundFrontendClassAccessFlags Flags,bool bRecursePaths) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680311)

<a id="sym-681342"></a>

## Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 162 · prototype

```
UE_API FVersionAssetResults Metasound::Engine::FMetaSoundAssetManager::VersionAssetsInFolders(const TArray<FString> & FolderPaths,bool bRecursePaths=true) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680315)

<a id="sym-681343"></a>

## Metasound::Engine::FMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 163 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete(const FMetasoundAssetBase & InAssetBase)
```

[Разбор связанной реализации](symbols-0681.md#sym-680319)

<a id="sym-681344"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddReferencedObjects

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 167 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0681.md#sym-680242)

Комментарий исходника

```
FGCObject
```

<a id="sym-681345"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencerName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 168 · function

```
FString Metasound::Engine::FMetaSoundAssetManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMetaSoundAssetManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает TEXT("FMetaSoundAssetManager")
```

<a id="sym-681346"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 170 · prototype

```
UE_INTERNAL Frontend::FMetaSoundAssetRegistrationOptions Metasound::Engine::FMetaSoundAssetManager::GetRegistrationOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-681347"></a>

## Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObjectInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 173 · prototype

```
FMetaSoundAssetKey Metasound::Engine::FMetaSoundAssetManager::AddOrUpdateFromObjectInternal(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0681.md#sym-680246)

<a id="sym-681348"></a>

## Metasound::Engine::FMetaSoundAssetManager::DepthFirstVisit_AssetKey

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 179 · prototype

```
UE_API void Metasound::Engine::FMetaSoundAssetManager::DepthFirstVisit_AssetKey(const FMetaSoundAssetKey & InKey,TFunctionRef<TSet<FMetaSoundAssetKey> (const FMetaSoundAssetKey &)> VisitFunction)
```

[Разбор связанной реализации](symbols-0681.md#sym-680253)

<a id="sym-681349"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfoInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 185 · prototype

```
TArray<Frontend::FMetaSoundAssetClassInfo> Metasound::Engine::FMetaSoundAssetManager::FindAssetClassInfoInternal(const FMetaSoundAssetKey & InKey) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680262)

Комментарий исходника

```
Returns all asset query info with the given asset key (may be more than one due to errors in duplication
of assets, improper plugin migration, etc. but should usually just be a single entry) registered
with the manager. Info may not be returned if the asset has yet to be registered with the MetaSoundAssetManager
or may be out-of-date if edited after last registration attempt via AddOrUpdate... calls.
```

<a id="sym-681350"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 188 · prototype

```
FMetaSoundAsyncAssetDependencies * Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies(const UObject * InParentAsset)
```

[Разбор связанной реализации](symbols-0681.md#sym-680254)

<a id="sym-681351"></a>

## Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 189 · prototype

```
FMetaSoundAsyncAssetDependencies * Metasound::Engine::FMetaSoundAssetManager::FindLoadingDependencies(int32 InLoadID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680256)

<a id="sym-681352"></a>

## Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 190 · prototype

```
void Metasound::Engine::FMetaSoundAssetManager::RemoveLoadingDependencies(int32 InLoadID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680289)

<a id="sym-681353"></a>

## Metasound::Engine::FMetaSoundAssetManager::OnReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 191 · prototype

```
void Metasound::Engine::FMetaSoundAssetManager::OnReferencedAssetsLoaded(int32 InLoadID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680272)

<a id="sym-681354"></a>

## Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchyInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 195 · prototype

```
bool Metasound::Engine::FMetaSoundAssetManager::GetReferencedPresetHierarchyInternal(FMetasoundAssetBase & InAsset,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680276)

<a id="sym-681355"></a>

## Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAssetInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 198 · prototype

```
bool Metasound::Engine::FMetaSoundAssetManager::ReplaceReferencesInAssetInternal(UObject * MetaSoundObject,const TMap<FNodeRegistryKey,FNodeRegistryKey> & InOldToNewReferenceKeys) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680292)

<a id="sym-681356"></a>

## Metasound::Engine::FMetaSoundAssetManager::OnPackageLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 209 · prototype

```
void Metasound::Engine::FMetaSoundAssetManager::OnPackageLoaded(const FPackageLoadedArgs & PackageLoadedArgs)
```

[Разбор связанной реализации](symbols-0681.md#sym-680273)

<a id="sym-681357"></a>

## UMetaSoundAssetSubsystem::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 271 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMetaSoundAssetSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0681.md#sym-680322)

<a id="sym-681358"></a>

## UMetaSoundAssetSubsystem::FindAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 279 · prototype

```
UE_API bool UMetaSoundAssetSubsystem::FindAssetClassInfo(const FTopLevelAssetPath & InPath,FMetaSoundDocumentInfo & OutDocInfo,FMetaSoundClassInterfaceInfo & OutInterfaceInfo,bool bForceLoad=true) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680327)

Комментарий исходника

```
Returns asset class info for the given MetaSound asset. Will attempt to get
info without loading the asset if its tag data is up-to-date, or if set to force load, will load
otherwise (synchronously and can be slow).  Returns true if asset is found, was MetaSound, and all data
was retrieved successfully, false if not.
```

<a id="sym-681359"></a>

## UMetaSoundAssetSubsystem::FindReferencingAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 289 · prototype

```
UE_API bool UMetaSoundAssetSubsystem::FindReferencingAssetClassInfo(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,TArray<FTopLevelAssetPath> & OutPaths,TArray<FMetaSoundDocumentInfo> & OutDocInfo,TArray<FMetaSoundClassInterfaceInfo> & OutInterfaceInfo,bool bOnlyPresets=false,bool bForceLoad=true) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680329)

Комментарий исходника

```
Returns info for all MetaSounds assets referencing the given MetaSound as a dependency.  Only returns assets on disk
(i.e. not in-memory, transient MetaSounds created by the builder API).  (Optional) Only returns references that are
presets of the given MetaSound if bOnlyPresets is true.
```

<a id="sym-681360"></a>

## UMetaSoundAssetSubsystem::ReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 299 · prototype

```
UE_API bool UMetaSoundAssetSubsystem::ReassignClassName(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680330)

Комментарий исходника

```
Reassigns a new class name for the given MetaSound object, invalidating all references to the given MetaSound Asset.
```

<a id="sym-681361"></a>

## UMetaSoundAssetSubsystem::ReplaceReferencesInDirectory

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 305 · prototype

```
UE_API bool UMetaSoundAssetSubsystem::ReplaceReferencesInDirectory(const TArray<FMetaSoundAssetDirectory> & InDirectories,const FMetasoundFrontendClassName & OldClassName,const FMetasoundFrontendClassName & NewClassName,const FMetasoundFrontendVersionNumber OldVersion=FMetasoundFrontendVersionNumber (),const FMetasoundFrontendVersionNumber NewVersion=FMetasoundFrontendVersionNumber ())
```

[Разбор связанной реализации](symbols-0681.md#sym-680332)

Комментарий исходника

```
Replaces dependencies in a MetaSound with the given class name and version with another MetaSound with the given
class name and version.  Can be asset or code-defined.  It is up to the caller to validate the two classes have
matching interfaces (Swapping with classes of unmatched interfaces can leave MetaSound in non-executable state).
```

<a id="sym-681362"></a>

## UMetaSoundAssetSubsystem::RegisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 314 · prototype

```
UE_API void UMetaSoundAssetSubsystem::RegisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & Directories)
```

[Разбор связанной реализации](symbols-0681.md#sym-680331)

<a id="sym-681363"></a>

## UMetaSoundAssetSubsystem::UnregisterAssetClassesInDirectories

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 317 · prototype

```
UE_API void UMetaSoundAssetSubsystem::UnregisterAssetClassesInDirectories(const TArray<FMetaSoundAssetDirectory> & Directories)
```

[Разбор связанной реализации](symbols-0681.md#sym-680333)

<a id="sym-681364"></a>

## UMetaSoundAssetSubsystem::PostEngineInitInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 320 · prototype

```
void UMetaSoundAssetSubsystem::PostEngineInitInternal()
```

[Разбор связанной реализации](symbols-0681.md#sym-680323)

<a id="sym-681365"></a>

## UMetaSoundAssetSubsystem::PostInitAssetScanInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAssetSubsystem.h, строка 321 · prototype

```
void UMetaSoundAssetSubsystem::PostInitAssetScanInternal()
```

[Разбор связанной реализации](symbols-0681.md#sym-680324)

<a id="sym-681366"></a>

## Metasound::FAudioBusAsset::FAudioBusAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 24 · prototype

```
Metasound::FAudioBusAsset::FAudioBusAsset()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681367"></a>

## Metasound::FAudioBusAsset::FAudioBusAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 25 · prototype

```
Metasound::FAudioBusAsset::FAudioBusAsset(const FAudioBusAsset &)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681368"></a>

## Metasound::FAudioBusAsset::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 26 · prototype

```
FAudioBusAsset & Metasound::FAudioBusAsset::operator =(const FAudioBusAsset & Other)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-681369"></a>

## Metasound::FAudioBusAsset::FAudioBusAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 28 · prototype

```
UE_API Metasound::FAudioBusAsset::FAudioBusAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680334)

<a id="sym-681370"></a>

## Metasound::FAudioBusAsset::GetAudioBusProxy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 30 · function

```
const FAudioBusProxyPtr & Metasound::FAudioBusAsset::GetAudioBusProxy() const
```

Границы Ctags · строки 30–33

```
32 Возвращает AudioBusProxy
```

<a id="sym-681371"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 35 · function

```
uint32 Metasound::GetTypeHash(const Metasound::FAudioBusAsset & InAudioBusAsset)
```

AST · строки 35–43

```
37 Объявляет — const FAudioBusProxyPtr& Proxy = InAudioBusAsset.GetAudioBusProxy();
38 Если (Proxy.IsValid())
40   Возвращает GetTypeHash(*Proxy)
42 Возвращает INDEX_NONE
```

<a id="sym-681372"></a>

## Metasound::AudioBusReaderNodeInitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 48 · prototype

```
Metasound::AudioBusReaderNodeInitialNumBlocks(int32 BlockSizeFrames,int32 AudioMixerOutputFrames)
```

Реализация для этой записи пока не установлена.

<a id="sym-681373"></a>

## Metasound::AudioBusWriterNodeInitialNumBlocks

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBus.h, строка 49 · prototype

```
int32 Metasound::AudioBusWriterNodeInitialNumBlocks(int32 BlockSizeFrames,int32 AudioMixerOutputFrames)
```

[Разбор связанной реализации](symbols-0681.md#sym-680358)

<a id="sym-681374"></a>

## Metasound::AudioBusWriterNode::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBusWriterNode.h, строка 12 · function

```
const FNodeClassName & Metasound::AudioBusWriterNode::GetClassName()
```

Границы Ctags · строки 12–17

```
14 Объявляет — static const FName OperatorName = *FString::Printf(TEXT("Audio Bus Writer (%d)"), NumChannels);
15 Объявляет — static const FNodeClassName ClassName = { EngineNodes::Namespace, OperatorName, TEXT("") };
16 Возвращает ClassName
```

<a id="sym-681375"></a>

## Metasound::AudioBusWriterNode::GetCurrentMajorVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundAudioBusWriterNode.h, строка 19 · prototype

```
int32 Metasound::AudioBusWriterNode::GetCurrentMajorVersion()
```

[Разбор связанной реализации](symbols-0681.md#sym-680357)

<a id="sym-681376"></a>

## FMetaSoundBuilderNodeInputHandle::FMetaSoundBuilderNodeInputHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 44 · prototype

```
FMetaSoundBuilderNodeInputHandle::FMetaSoundBuilderNodeInputHandle()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681377"></a>

## FMetaSoundBuilderNodeInputHandle::FMetaSoundBuilderNodeInputHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 45 · function

```
FMetaSoundBuilderNodeInputHandle::FMetaSoundBuilderNodeInputHandle(const FGuid InNodeID,const FGuid & InVertexID)
```

AST · строки 45–49

```
47 Записывает в NodeID значение InNodeID
48 Записывает в VertexID значение InVertexID
```

<a id="sym-681378"></a>

## FMetaSoundBuilderNodeOutputHandle::FMetaSoundBuilderNodeOutputHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 58 · prototype

```
FMetaSoundBuilderNodeOutputHandle::FMetaSoundBuilderNodeOutputHandle()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681379"></a>

## FMetaSoundBuilderNodeOutputHandle::FMetaSoundBuilderNodeOutputHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 59 · function

```
FMetaSoundBuilderNodeOutputHandle::FMetaSoundBuilderNodeOutputHandle(const FGuid InNodeID,const FGuid & InVertexID)
```

AST · строки 59–63

```
61 Записывает в NodeID значение InNodeID
62 Записывает в VertexID значение InVertexID
```

<a id="sym-681380"></a>

## FMetaSoundNodeHandle::FMetaSoundNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 75 · prototype

```
FMetaSoundNodeHandle::FMetaSoundNodeHandle()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681381"></a>

## FMetaSoundNodeHandle::FMetaSoundNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 76 · function

```
FMetaSoundNodeHandle::FMetaSoundNodeHandle(const FGuid & InNodeID)
```

AST · строки 76–79

```
77 Инициализирует — : NodeID(InNodeID)
78 Пустое тело функции.
```

<a id="sym-681382"></a>

## FMetaSoundNodeHandle::IsSet

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 83 · function

```
bool FMetaSoundNodeHandle::IsSet() const
```

Возвращает результат NodeID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает NodeID.IsValid()
```

<a id="sym-681383"></a>

## UMetaSoundBuilderBase::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 131 · prototype

```
UE_API void UMetaSoundBuilderBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0681.md#sym-680372)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-681384"></a>

## UMetaSoundBuilderBase::AddGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 137 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UMetaSoundBuilderBase::AddGraphInputNode(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult,bool bIsConstructorInput=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680373)

Комментарий исходника

```
Adds a graph input node with the given name, DataType, and sets the graph input to default value.
Returns the new input node's output handle if it was successfully created, or an invalid handle if it failed.
```

<a id="sym-681385"></a>

## UMetaSoundBuilderBase::AddGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 142 · prototype

```
UE_API FMetaSoundBuilderNodeInputHandle UMetaSoundBuilderBase::AddGraphOutputNode(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult,bool bIsConstructorOutput=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680374)

Комментарий исходника

```
Adds a graph output node with the given name, DataType, and sets output node's input to default value.
Returns the new output node's input handle if it was successfully created, or an invalid handle if it failed.
```

<a id="sym-681386"></a>

## UMetaSoundBuilderBase::AddGraphPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 148 · prototype

```
UE_API void UMetaSoundBuilderBase::AddGraphPage(FName PageName,bool bDuplicateLastGraph,bool bSetAsBuildGraph,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680375)

Комментарий исходника

```
Adds a graph page to the given builder's document. Fails if the page is not a valid page registered with MetaSoundSettings
or if the document already contains a page with the given name. No check is done here to determine cook eligibility (i.e.
pages can be added even if set to be stripped for the active platform).
```

<a id="sym-681387"></a>

## UMetaSoundBuilderBase::AddGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 153 · prototype

```
UE_API void UMetaSoundBuilderBase::AddGraphVariable(FName Name,FName DataType,FMetasoundFrontendLiteral DefaultValue,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680376)

Комментарий исходника

```
Adds a graph variable node with the given name, DataType, and sets to default value.
```

<a id="sym-681388"></a>

## UMetaSoundBuilderBase::AddGraphVariableGetNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 157 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableGetNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680377)

Комментарий исходника

```
Adds a graph variable node with the given name, DataType, and sets to default value.
```

<a id="sym-681389"></a>

## UMetaSoundBuilderBase::AddGraphVariableGetDelayedNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 161 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableGetDelayedNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680378)

Комментарий исходника

```
Adds a graph variable node with the given name, DataType, and sets to default value.
```

<a id="sym-681390"></a>

## UMetaSoundBuilderBase::AddGraphVariableSetNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 165 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddGraphVariableSetNode(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680379)

Комментарий исходника

```
Adds a graph variable node with the given name, DataType, and sets to default value.
```

<a id="sym-681391"></a>

## UMetaSoundBuilderBase::AddInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 169 · prototype

```
UE_API void UMetaSoundBuilderBase::AddInterface(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680380)

Комментарий исходника

```
Adds an interface registered with the given name to the graph, adding associated input and output nodes.
```

<a id="sym-681392"></a>

## UMetaSoundBuilderBase::AddNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 174 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNode(const TScriptInterface<IMetaSoundDocumentInterface> & NodeClass,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680382)

Комментарий исходника

```
Adds a node to the graph using the provided MetaSound asset as its defining NodeClass.
Returns a node handle to the created node if successful, or an invalid handle if it failed.
```

<a id="sym-681393"></a>

## UMetaSoundBuilderBase::AddNodeByClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 179 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNodeByClassName(const FMetasoundFrontendClassName & ClassName,EMetaSoundBuilderResult & OutResult,int32 MajorVersion=1)
```

[Разбор связанной реализации](symbols-0681.md#sym-680384)

Комментарий исходника

```
Adds node referencing the highest native class version of the given class name to the document.
Returns a node handle to the created node if successful, or an invalid handle if it failed.
```

<a id="sym-681394"></a>

## UMetaSoundBuilderBase::AddNodeByClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 182 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::AddNodeByClassName(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680383)

<a id="sym-681395"></a>

## UMetaSoundBuilderBase::AddTransactionListener

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 187 · prototype

```
UE_API FDelegateHandle UMetaSoundBuilderBase::AddTransactionListener(TSharedRef<Metasound::Frontend::IDocumentBuilderTransactionListener> BuilderListener)
```

[Разбор связанной реализации](symbols-0681.md#sym-680381)

Комментарий исходника

```
Adds transaction listener which allows objects to respond to when certain graph operations are applied from anywhere (adding or removing nodes, edges, pages, etc.)
Currently there is no guarantee all transactions will be represented until the Controller API is fully deprecated! (ex. if a node or edge is added or removed via a
controller API call, the transaction will be missed). OnBuilderReloaded is however guaranteed to be called on mutable controller creation.
```

<a id="sym-681396"></a>

## UMetaSoundBuilderBase::ClearMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 190 · prototype

```
UE_API bool UMetaSoundBuilderBase::ClearMemberMetadata(const FGuid & InMemberID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680388)

<a id="sym-681397"></a>

## UMetaSoundBuilderBase::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 197 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodes(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680393)

Комментарий исходника

```
Connects node output to a node input. Does *NOT* provide loop detection for performance reasons.  Loop detection is checked on class registration when built or played.
Returns succeeded if connection made, failed if connection already exists with input, the data types do not match, or the connection is not supported due to access type
incompatibility (ex. constructor input to non-constructor input).
```

<a id="sym-681398"></a>

## UMetaSoundBuilderBase::ConnectNodesByInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 201 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodesByInterfaceBindings(const FMetaSoundNodeHandle & FromNodeHandle,const FMetaSoundNodeHandle & ToNodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680395)

Комментарий исходника

```
Connects two nodes using defined MetaSound Interface Bindings registered with the MetaSound Interface registry.
```

<a id="sym-681399"></a>

## UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 205 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::ConnectNodeOutputsToMatchingGraphInterfaceOutputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680396)

Комментарий исходника

```
Connects a given node's outputs to all graph outputs for shared interfaces implemented on both the node's referenced class and the builder's MetaSound graph. Returns inputs of connected output nodes.
```

<a id="sym-681400"></a>

## UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 209 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::ConnectNodeInputsToMatchingGraphInterfaceInputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680398)

Комментарий исходника

```
Connects a given node's inputs to all graph inputs for shared interfaces implemented on both the node's referenced class and the builder's MetaSound graph. Returns outputs of connected input nodes.
```

<a id="sym-681401"></a>

## UMetaSoundBuilderBase::ConnectNodeOutputToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 213 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodeOutputToGraphOutput(FName GraphOutputName,const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680400)

Комментарий исходника

```
Connects a given node output to the graph output with the given name.
```

<a id="sym-681402"></a>

## UMetaSoundBuilderBase::ConnectNamedNodeOutputToNamedGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 217 · function

```
void UMetaSoundBuilderBase::ConnectNamedNodeOutputToNamedGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FName & GraphOutputName,EMetaSoundBuilderResult & OutResult)
```

Передаёт управление ConnectNodeToGraphOutput с аргументами SourceNode, NodeOutputName, GraphOutputName, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает ConnectNodeToGraphOutput(SourceNode, NodeOutputName, GraphOutputName, OutResult)
```

<a id="sym-681403"></a>

## UMetaSoundBuilderBase::ConnectNodeToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 221 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodeToGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FName & GraphOutputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680401)

<a id="sym-681404"></a>

## UMetaSoundBuilderBase::ConnectNamedNodeOutputToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 225 · function

```
void UMetaSoundBuilderBase::ConnectNamedNodeOutputToGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FMetaSoundBuilderNodeInputHandle & GraphOutput,EMetaSoundBuilderResult & OutResult)
```

Передаёт управление ConnectNodeToGraphOutput с аргументами SourceNode, NodeOutputName, GraphOutput, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает ConnectNodeToGraphOutput(SourceNode, NodeOutputName, GraphOutput, OutResult)
```

<a id="sym-681405"></a>

## UMetaSoundBuilderBase::ConnectNodeToGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 229 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodeToGraphOutput(const FMetaSoundNodeHandle & SourceNode,const FName & NodeOutputName,const FMetaSoundBuilderNodeInputHandle & GraphOutput,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680402)

<a id="sym-681406"></a>

## UMetaSoundBuilderBase::ConnectNodeInputToGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 233 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodeInputToGraphInput(FName GraphInputName,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680403)

Комментарий исходника

```
Connects a given node input to the graph input with the given name.
```

<a id="sym-681407"></a>

## UMetaSoundBuilderBase::ConnectGraphInputToNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 235 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectGraphInputToNode(const FName & GraphInputName,const FMetaSoundNodeHandle & DestinationNode,const FName & InputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680404)

<a id="sym-681408"></a>

## UMetaSoundBuilderBase::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 237 · prototype

```
UE_API void UMetaSoundBuilderBase::ConnectNodes(const FMetaSoundNodeHandle & SourceNode,const FName & OutputName,const FMetaSoundNodeHandle & DestinationNode,const FName & InputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680394)

<a id="sym-681409"></a>

## UMetaSoundBuilderBase::ContainsNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 241 · prototype

```
UE_API bool UMetaSoundBuilderBase::ContainsNode(const FMetaSoundNodeHandle & Node) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680390)

Комментарий исходника

```
Returns whether node exists.
```

<a id="sym-681410"></a>

## UMetaSoundBuilderBase::ContainsNodeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 245 · prototype

```
UE_API bool UMetaSoundBuilderBase::ContainsNodeInput(const FMetaSoundBuilderNodeInputHandle & Input) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680391)

Комментарий исходника

```
Returns whether node input exists.
```

<a id="sym-681411"></a>

## UMetaSoundBuilderBase::ContainsNodeOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 249 · prototype

```
UE_API bool UMetaSoundBuilderBase::ContainsNodeOutput(const FMetaSoundBuilderNodeOutputHandle & Output) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680392)

Комментарий исходника

```
Returns whether node output exists.
```

<a id="sym-681412"></a>

## UMetaSoundBuilderBase::DisconnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 253 · prototype

```
UE_API void UMetaSoundBuilderBase::DisconnectNodes(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680407)

Комментарий исходника

```
Disconnects node output to a node input. Returns success if connection was removed, failed if not.
```

<a id="sym-681413"></a>

## UMetaSoundBuilderBase::DisconnectNodeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 257 · prototype

```
UE_API void UMetaSoundBuilderBase::DisconnectNodeInput(const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680408)

Комментарий исходника

```
Removes connection to a given node input. Returns success if connection was removed, failed if not.
```

<a id="sym-681414"></a>

## UMetaSoundBuilderBase::DisconnectNodeOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 261 · prototype

```
UE_API void UMetaSoundBuilderBase::DisconnectNodeOutput(const FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680409)

Комментарий исходника

```
Removes all connections from a given node output. Returns success if all connections were removed, failed if not.
```

<a id="sym-681415"></a>

## UMetaSoundBuilderBase::DisconnectNodesByInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 266 · prototype

```
UE_API void UMetaSoundBuilderBase::DisconnectNodesByInterfaceBindings(const FMetaSoundNodeHandle & FromNodeHandle,const FMetaSoundNodeHandle & ToNodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680410)

Комментарий исходника

```
Disconnects two nodes using defined MetaSound Interface Bindings registered with the MetaSound Interface registry. Returns success if
all connections were found and removed, failed if any connections were not.
```

<a id="sym-681416"></a>

## UMetaSoundBuilderBase::FindGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 270 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphInputNode(FName InputName,FName & OutDataType,FMetaSoundBuilderNodeOutputHandle & NodeOutputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680429)

Комментарий исходника

```
Returns graph input node by the given name if it exists, or an invalid handle if not found.
```

<a id="sym-681417"></a>

## UMetaSoundBuilderBase::FindGraphInputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 272 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphInputNode(FName InputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680428)

<a id="sym-681418"></a>

## UMetaSoundBuilderBase::FindGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 276 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphOutputNode(FName OutputName,FName & OutDataType,FMetaSoundBuilderNodeInputHandle & NodeInputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680430)

Комментарий исходника

```
Returns graph output node by the given name if it exists, or an invalid handle if not found.
```

<a id="sym-681419"></a>

## UMetaSoundBuilderBase::FindGraphOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 278 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindGraphOutputNode(FName OutputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680431)

<a id="sym-681420"></a>

## UMetaSoundBuilderBase::FindMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 281 · prototype

```
UE_API UMetaSoundFrontendMemberMetadata * UMetaSoundBuilderBase::FindMemberMetadata(const FGuid & InMemberID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680432)

<a id="sym-681421"></a>

## UMetaSoundBuilderBase::FindNodeInputByName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 286 · prototype

```
UE_API FMetaSoundBuilderNodeInputHandle UMetaSoundBuilderBase::FindNodeInputByName(const FMetaSoundNodeHandle & NodeHandle,FName InputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680411)

Комментарий исходника

```
Returns node input by the given name if it exists, or an invalid handle if not found.
```

<a id="sym-681422"></a>

## UMetaSoundBuilderBase::FindNodeInputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 290 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::FindNodeInputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680413)

Комментарий исходника

```
Returns all node inputs.
```

<a id="sym-681423"></a>

## UMetaSoundBuilderBase::FindNodeInputsByDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 294 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeInputHandle> UMetaSoundBuilderBase::FindNodeInputsByDataType(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,FName DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680414)

Комментарий исходника

```
Returns node inputs by the given DataType (ex. "Audio", "Trigger", "String", "Bool", "Float", "Int32", etc.).
```

<a id="sym-681424"></a>

## UMetaSoundBuilderBase::FindNodeOutputByName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 298 · prototype

```
UE_API FMetaSoundBuilderNodeOutputHandle UMetaSoundBuilderBase::FindNodeOutputByName(const FMetaSoundNodeHandle & NodeHandle,FName OutputName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680416)

Комментарий исходника

```
Returns node output by the given name.
```

<a id="sym-681425"></a>

## UMetaSoundBuilderBase::FindNodeOutputs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 302 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::FindNodeOutputs(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680418)

Комментарий исходника

```
Returns all node outputs.
```

<a id="sym-681426"></a>

## UMetaSoundBuilderBase::FindNodeOutputsByDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 306 · prototype

```
UE_API TArray<FMetaSoundBuilderNodeOutputHandle> UMetaSoundBuilderBase::FindNodeOutputsByDataType(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,FName DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680419)

Комментарий исходника

```
Returns node outputs by the given DataType (ex. "Audio", "Trigger", "String", "Bool", "Float", "Int32", etc.).
```

<a id="sym-681427"></a>

## UMetaSoundBuilderBase::FindInterfaceInputNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 310 · prototype

```
UE_API TArray<FMetaSoundNodeHandle> UMetaSoundBuilderBase::FindInterfaceInputNodes(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680424)

Комментарий исходника

```
Returns input nodes associated with a given interface.
```

<a id="sym-681428"></a>

## UMetaSoundBuilderBase::FindInterfaceOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 314 · prototype

```
UE_API TArray<FMetaSoundNodeHandle> UMetaSoundBuilderBase::FindInterfaceOutputNodes(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680426)

Комментарий исходника

```
Returns output nodes associated with a given interface.
```

<a id="sym-681429"></a>

## UMetaSoundBuilderBase::FindNodeInputParent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 318 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindNodeInputParent(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680487)

Комментарий исходника

```
Returns input's parent node if the input is valid, otherwise returns invalid node handle.
```

<a id="sym-681430"></a>

## UMetaSoundBuilderBase::FindNodeOutputParent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 322 · prototype

```
UE_API FMetaSoundNodeHandle UMetaSoundBuilderBase::FindNodeOutputParent(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680488)

Комментарий исходника

```
Returns output's parent node if the input is valid, otherwise returns invalid node handle.
```

<a id="sym-681431"></a>

## UMetaSoundBuilderBase::FindNodeClassVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 326 · prototype

```
UE_API FMetasoundFrontendVersion UMetaSoundBuilderBase::FindNodeClassVersion(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680489)

Комментарий исходника

```
Returns output's parent node if the input is valid, otherwise returns invalid node handle.
```

<a id="sym-681432"></a>

## UMetaSoundBuilderBase::GetDocumentTemplate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 330 · prototype

```
UE_API TInstancedStruct<FMetaSoundFrontendDocumentTemplate> UMetaSoundBuilderBase::GetDocumentTemplate(EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680490)

Комментарий исходника

```
Returns copy of the builder's template. Returns success if the builder has a template set, fails if not.
```

<a id="sym-681433"></a>

## UMetaSoundBuilderBase::GetConfiguration

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 333 · function

```
TInstancedStruct<FMetaSoundFrontendDocumentTemplate> UMetaSoundBuilderBase::GetConfiguration(EMetaSoundBuilderResult & OutResult) const
```

Возвращает результат GetDocumentTemplate с аргументами OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает GetDocumentTemplate(OutResult)
```

<a id="sym-681434"></a>

## UMetaSoundBuilderBase::GetGraphInputNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 337 · prototype

```
UE_API TArray<FName> UMetaSoundBuilderBase::GetGraphInputNames(EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680438)

Комментарий исходника

```
Gets names of all graph inputs.
```

<a id="sym-681435"></a>

## UMetaSoundBuilderBase::GetGraphOutputNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 341 · prototype

```
UE_API TArray<FName> UMetaSoundBuilderBase::GetGraphOutputNames(EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680439)

Комментарий исходника

```
Gets names of all graph outputs.
```

<a id="sym-681436"></a>

## UMetaSoundBuilderBase::GetGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 346 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetGraphInputDefault(FName InputName,EMetaSoundBuilderResult & OutResult,FName PageName=FName ()) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680436)

Комментарий исходника

```
Gets the graph input's default literal value.
@param PageName	If the page name is not specified or not found, the builder's current build page will be used (which can be set in the MetaSound editor).
```

<a id="sym-681437"></a>

## UMetaSoundBuilderBase::GetGraphVariableDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 350 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetGraphVariableDefault(FName VariableName,EMetaSoundBuilderResult & OutResult) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680437)

Комментарий исходника

```
Gets the graph variable's default literal value.
```

<a id="sym-681438"></a>

## UMetaSoundBuilderBase::GetRootGraphClassName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 354 · prototype

```
UE_API FMetasoundFrontendClassName UMetaSoundBuilderBase::GetRootGraphClassName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680491)

Комментарий исходника

```
Returns the MetaSound asset's graph class name (used by the MetaSound Node Class Registry)
```

<a id="sym-681439"></a>

## UMetaSoundBuilderBase::GetMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 358 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::GetMetaSound() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680492)

Комментарий исходника

```
Returns the interface to the MetaSound the builder is acting on.
```

<a id="sym-681440"></a>

## UMetaSoundBuilderBase::GetNodeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 362 · prototype

```
UE_API void UMetaSoundBuilderBase::GetNodeInputData(const FMetaSoundBuilderNodeInputHandle & InputHandle,FName & Name,FName & DataType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680493)

Комментарий исходника

```
Returns node input's data if valid (including things like name and datatype).
```

<a id="sym-681441"></a>

## UMetaSoundBuilderBase::GetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 366 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680494)

Комментарий исходника

```
Returns node input's literal value if set on graph, otherwise fails and returns default literal.
```

<a id="sym-681442"></a>

## UMetaSoundBuilderBase::GetNodeInputClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 370 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderBase::GetNodeInputClassDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680495)

Комментарий исходника

```
Returns node input's class literal value if set, otherwise fails and returns default literal.
```

<a id="sym-681443"></a>

## UMetaSoundBuilderBase::GetNodeInputIsConstructorPin

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 374 · prototype

```
UE_API bool UMetaSoundBuilderBase::GetNodeInputIsConstructorPin(const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680496)

Комментарий исходника

```
Returns whether the given node input is a constructor pin
```

<a id="sym-681444"></a>

## UMetaSoundBuilderBase::GetNodeOutputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 378 · prototype

```
UE_API void UMetaSoundBuilderBase::GetNodeOutputData(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,FName & Name,FName & DataType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680497)

Комментарий исходника

```
Returns node output's data if valid (including things like name and datatype).
```

<a id="sym-681445"></a>

## UMetaSoundBuilderBase::GetNodeOutputIsConstructorPin

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 382 · prototype

```
UE_API bool UMetaSoundBuilderBase::GetNodeOutputIsConstructorPin(const FMetaSoundBuilderNodeOutputHandle & OutputHandle) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680498)

Комментарий исходника

```
Returns whether the given node output is a constructor pin
```

<a id="sym-681446"></a>

## UMetaSoundBuilderBase::GetReferencedPresetAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 386 · prototype

```
UE_API UObject * UMetaSoundBuilderBase::GetReferencedPresetAsset() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680441)

Комментарий исходника

```
Return the parent asset referenced by this preset builder. Returns nullptr if the builder is not a preset.
```

<a id="sym-681447"></a>

## UMetaSoundBuilderBase::InterfaceIsDeclared

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 390 · prototype

```
UE_API bool UMetaSoundBuilderBase::InterfaceIsDeclared(FName InterfaceName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680446)

Комментарий исходника

```
Returns if a given interface is declared.
```

<a id="sym-681448"></a>

## UMetaSoundBuilderBase::NodesAreConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 394 · prototype

```
UE_API bool UMetaSoundBuilderBase::NodesAreConnected(const FMetaSoundBuilderNodeOutputHandle & OutputHandle,const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680448)

Комментарий исходника

```
Returns if a given node output and node input are connected.
```

<a id="sym-681449"></a>

## UMetaSoundBuilderBase::NodeInputIsConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 398 · prototype

```
UE_API bool UMetaSoundBuilderBase::NodeInputIsConnected(const FMetaSoundBuilderNodeInputHandle & InputHandle) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680449)

Комментарий исходника

```
Returns if a given node input has connections.
```

<a id="sym-681450"></a>

## UMetaSoundBuilderBase::NodeOutputIsConnected

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 402 · prototype

```
UE_API bool UMetaSoundBuilderBase::NodeOutputIsConnected(const FMetaSoundBuilderNodeOutputHandle & OutputHandle) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680450)

Комментарий исходника

```
Returns if a given node output is connected.
```

<a id="sym-681451"></a>

## UMetaSoundBuilderBase::IsPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 406 · prototype

```
UE_API bool UMetaSoundBuilderBase::IsPreset() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680447)

Комментарий исходника

```
Returns whether this is a preset.
```

<a id="sym-681452"></a>

## UMetaSoundBuilderBase::ConvertFromPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 410 · prototype

```
UE_API void UMetaSoundBuilderBase::ConvertFromPreset(EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680405)

Комментарий исходника

```
Converts this preset to a fully accessible MetaSound; sets result to succeeded if it was converted successfully and failed if it was not.
```

<a id="sym-681453"></a>

## UMetaSoundBuilderBase::ConvertToPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 414 · prototype

```
UE_API void UMetaSoundBuilderBase::ConvertToPreset(const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedNodeClass,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680406)

Комментарий исходника

```
Convert this builder to a MetaSound preset using the given MetaSoundDocumentInterface as its parent.
```

<a id="sym-681454"></a>

## UMetaSoundBuilderBase::ResetGraphInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 419 · prototype

```
UE_API void UMetaSoundBuilderBase::ResetGraphInputDefaults(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680457)

Комментарий исходника

```
Removes input literal defaults for all pages if set, reverting the value to the class defaults
Returns success if values reset, false if not (i.e. wasn't set to begin with).
```

<a id="sym-681455"></a>

## UMetaSoundBuilderBase::ResetGraphPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 423 · prototype

```
UE_API void UMetaSoundBuilderBase::ResetGraphPages(bool bClearDefaultPage)
```

[Разбор связанной реализации](symbols-0681.md#sym-680458)

Комментарий исходника

```
Removes all graph pages except the default.  If bClearDefaultPage is true, clears the default graph page implementation.
```

<a id="sym-681456"></a>

## UMetaSoundBuilderBase::RemoveGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 428 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveGraphInput(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680460)

Комментарий исходника

```
Removes input from all paged graphs if it exists; sets result to succeeded if it was removed and failed if it was not.
```

<a id="sym-681457"></a>

## UMetaSoundBuilderBase::RemoveGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 434 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveGraphInputDefault(FName Name,EMetaSoundBuilderResult & OutResult,FName PageName=FName ())
```

[Разбор связанной реализации](symbols-0681.md#sym-680461)

Комментарий исходника

```
Removes graph input literal default if set, reverting the value to the class default
@param PageName If the page name is not specified or not found, the builder's current build page will be used (which can be set in the MetaSound editor).
Returns success if value was removed, false if not removed (i.e. wasn't set to begin with).
```

<a id="sym-681458"></a>

## UMetaSoundBuilderBase::RemoveGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 438 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveGraphOutput(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680462)

Комментарий исходника

```
Removes output from all paged graphs if it exists; sets result to succeeded if it was removed and failed if it was not.
```

<a id="sym-681459"></a>

## UMetaSoundBuilderBase::RemoveGraphPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 442 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveGraphPage(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680463)

Комментарий исходника

```
Removes a graph page with the given name, setting result to failed if the name was not found or was invalid.
```

<a id="sym-681460"></a>

## UMetaSoundBuilderBase::RemoveGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 447 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveGraphVariable(FName Name,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680464)

Комментарий исходника

```
Removes graph variable from the current build graph if it exists; sets result to succeeded if it was removed and failed if it was not.
```

<a id="sym-681461"></a>

## UMetaSoundBuilderBase::RemoveInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 452 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveInterface(FName InterfaceName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680465)

Комментарий исходника

```
Removes the interface with the given name from the builder's MetaSound. Removes any graph inputs
and outputs associated with the given interface and their respective connections (if any).
```

<a id="sym-681462"></a>

## UMetaSoundBuilderBase::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 457 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveNode(const FMetaSoundNodeHandle & NodeHandle,EMetaSoundBuilderResult & OutResult,bool bRemoveUnusedDependencies=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680466)

Комментарий исходника

```
Removes node and any associated connections from the current build graph. (Advanced) Optionally, remove unused dependencies
from the internal dependency list on successful removal of node.
```

<a id="sym-681463"></a>

## UMetaSoundBuilderBase::RemoveNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 462 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & InputHandle,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680467)

Комментарий исходника

```
Removes node input literal default if set, reverting the value to be whatever the node class defaults the value to.
Returns success if value was removed, false if not removed (i.e. wasn't set to begin with).
```

<a id="sym-681464"></a>

## UMetaSoundBuilderBase::RemoveTransactionListener

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 466 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveTransactionListener(FDelegateHandle BuilderListenerDelegateHandle)
```

[Разбор связанной реализации](symbols-0681.md#sym-680468)

Комментарий исходника

```
Explicitly remove transaction listener from builder (see corresponding 'AddTransactionListener' function).
(If listener provided with `AddTransactionListener` is destroyed, handled automatically)
```

<a id="sym-681465"></a>

## UMetaSoundBuilderBase::RemoveUnusedDependencies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 470 · prototype

```
UE_API void UMetaSoundBuilderBase::RemoveUnusedDependencies()
```

[Разбор связанной реализации](symbols-0681.md#sym-680469)

Комментарий исходника

```
Removes dependencies in document that are no longer referenced by nodes
```

<a id="sym-681466"></a>

## UMetaSoundBuilderBase::RenameRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 473 · prototype

```
UE_API void UMetaSoundBuilderBase::RenameRootGraphClass(const FMetasoundFrontendClassName & InName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680470)

<a id="sym-681467"></a>

## UMetaSoundBuilderBase::ReloadCache

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 477 · prototype

```
UE_API void UMetaSoundBuilderBase::ReloadCache(bool bPrimeCache=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680456)

<a id="sym-681468"></a>

## UMetaSoundBuilderBase::SetAuthor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 481 · prototype

```
UE_API void UMetaSoundBuilderBase::SetAuthor(const FString & InAuthor)
```

[Разбор связанной реализации](symbols-0681.md#sym-680471)

Комментарий исходника

```
Sets the author of the MetaSound.
```

<a id="sym-681469"></a>

## UMetaSoundBuilderBase::SetTemplate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 486 · prototype

```
UE_API void UMetaSoundBuilderBase::SetTemplate(TInstancedStruct<FMetaSoundFrontendDocumentTemplate> Configuration)
```

[Разбор связанной реализации](symbols-0681.md#sym-680480)

Комментарий исходника

```
Sets the given builder's template and immediately configures the MetaSound.
```

<a id="sym-681470"></a>

## UMetaSoundBuilderBase::SetConfiguration

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 489 · function

```
void UMetaSoundBuilderBase::SetConfiguration(TInstancedStruct<FMetaSoundFrontendDocumentTemplate> Configuration)
```

AST · строки 489–489

```
489 Вызывает SetTemplate(MoveTemp(Configuration))
```

<a id="sym-681471"></a>

## UMetaSoundBuilderBase::SetTemplateProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 492 · prototype

```
UE_API void UMetaSoundBuilderBase::SetTemplateProperties(TFunctionRef<void (TStructView<FMetaSoundFrontendDocumentTemplate>)> SetPropertiesFunction)
```

[Разбор связанной реализации](symbols-0681.md#sym-680481)

Комментарий исходника

```
Passes view of struct along for mutating properties, firing OnDocumentTemplateChanged on completion and immediately reconfigures the MetaSound.
```

<a id="sym-681472"></a>

## UMetaSoundBuilderBase::SetConfigurationProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 495 · function

```
void UMetaSoundBuilderBase::SetConfigurationProperties(TFunctionRef<void (TStructView<FMetaSoundFrontendDocumentTemplate>)> SetPropertiesFunction)
```

Передаёт управление SetTemplateProperties с аргументами SetPropertiesFunction. Сам вызов записан как отдельная инструкция.

AST · строки 495–495

```
495 Вызывает SetTemplateProperties(SetPropertiesFunction)
```

<a id="sym-681473"></a>

## UMetaSoundBuilderBase::SetTemplateProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 498 · function

```
bool UMetaSoundBuilderBase::SetTemplateProperties(TFunctionRef<void (TConfig &)> SetPropertyFunction)
```

AST с фрагментами · строки 498–508

```
500 Объявляет — const bool bConfigUpdated = GetBuilder().SetTemplateProperties(SetPropertyFunction);
501 Если (bConfigUpdated)
503   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS GetBuilder().ConfigureDocument();
505   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
507 Возвращает bConfigUpdated
```

<a id="sym-681474"></a>

## UMetaSoundBuilderBase::SetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 512 · prototype

```
UE_API void UMetaSoundBuilderBase::SetNodeInputDefault(const FMetaSoundBuilderNodeInputHandle & NodeInputHandle,const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680482)

Комментарий исходника

```
Sets the node's input default value (used if no connection to the given node input is present)
```

<a id="sym-681475"></a>

## UMetaSoundBuilderBase::SetNodeInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 516 · function

```
void UMetaSoundBuilderBase::SetNodeInputDefault(const FMetaSoundNodeHandle & NodeHandle,const FName & InputName,const LiteralType & Literal,EMetaSoundBuilderResult & OutResult)
```

AST · строки 516–526

```
518 Объявляет — FMetaSoundBuilderNodeInputHandle In = FindNodeInputByName(NodeHandle, InputName, OutResult);
519 Если (OutResult != EMetaSoundBuilderResult::Succeeded)
521   Завершает вызов без значения
523 Объявляет — FMetasoundFrontendLiteral ObjectLiteral;
524 Вызывает ObjectLiteral.Set(Literal)
525 Вызывает SetNodeInputDefault(In, ObjectLiteral, OutResult)
```

<a id="sym-681476"></a>

## UMetaSoundBuilderBase::SetGraphInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 531 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphInputAccessType(FName InputName,EMetasoundFrontendVertexAccessType AccessType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680472)

Комментарий исходника

```
Disconnects the given graph input's respective template nodes and sets the graph input's AccessType should it not match the current AccessType.
Result succeeds if the AccessType was successfully changed or if the provided AccessType is already the input's current AccessType.
```

<a id="sym-681477"></a>

## UMetaSoundBuilderBase::SetGraphInputDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 536 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphInputDataType(FName InputName,FName DataType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680473)

Комментарий исходника

```
Disconnects the given graph input's respective template nodes and sets the graph input's DataType should it not match the current DataType.
Result succeeds if the DataType was successfully changed or if the provided DataType is already the input's current DataType.
```

<a id="sym-681478"></a>

## UMetaSoundBuilderBase::SetGraphInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 542 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphInputDefault(FName InputName,const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult,FName PageName=FName ())
```

[Разбор связанной реализации](symbols-0681.md#sym-680474)

Комментарий исходника

```
Sets the input node's default value, overriding the default provided by the referenced graph if the graph is a preset.
 @param PageName	If the page name is not specified or not found, the builder's current build page will be used (which can be set in the MetaSound editor).
```

<a id="sym-681479"></a>

## UMetaSoundBuilderBase::SetGraphInputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 547 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphInputName(FName InputName,FName NewName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680475)

Комментарий исходника

```
Sets the given graph input's name to the new name.
Result succeeds if the name was successfully changed or the new name is the same as the old name, and fails if the given input name doesn't exist.
```

<a id="sym-681480"></a>

## UMetaSoundBuilderBase::SetGraphOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 552 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphOutputAccessType(FName OutputName,EMetasoundFrontendVertexAccessType AccessType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680476)

Комментарий исходника

```
Disconnects the given graph output's respective template nodes and sets the graph output's AccessType should it not match the current AccessType.
Result succeeds if the AccessType was successfully changed or if the provided AccessType is already the output's current AccessType.
```

<a id="sym-681481"></a>

## UMetaSoundBuilderBase::SetGraphOutputDataType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 557 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphOutputDataType(FName OutputName,FName DataType,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680477)

Комментарий исходника

```
Disconnects the given graph output's respective template nodes and sets the graph output's DataType should it not match the current DataType.
Result succeeds if the DataType was successfully changed or if the provided DataType is already the output's current DataType.
```

<a id="sym-681482"></a>

## UMetaSoundBuilderBase::SetGraphOutputName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 562 · prototype

```
UE_API void UMetaSoundBuilderBase::SetGraphOutputName(FName OutputName,FName NewName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680478)

Комментарий исходника

```
Sets the given graph output's name to the new name.
Result succeeds if the name was successfully changed or the new name is the same as the old name, and fails if the given output name doesn't exist.
```

<a id="sym-681483"></a>

## UMetaSoundBuilderBase::SetMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 564 · prototype

```
UE_API void UMetaSoundBuilderBase::SetMemberMetadata(UMetaSoundFrontendMemberMetadata & NewMetadata)
```

[Разбор связанной реализации](symbols-0681.md#sym-680479)

<a id="sym-681484"></a>

## UMetaSoundBuilderBase::Build

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 567 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::Build(UObject * Parent,const FMetaSoundBuilderOptions & Options) const
```

Возвращает результат BuildNewMetaSound с аргументами Options.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает BuildNewMetaSound(Options.Name)
```

<a id="sym-681485"></a>

## UMetaSoundBuilderBase::Build

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 570 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::Build(const FMetaSoundBuilderOptions & Options) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680385)

<a id="sym-681486"></a>

## UMetaSoundBuilderBase::BuildAndOverwriteMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 579 · prototype

```
UE_API void UMetaSoundBuilderBase::BuildAndOverwriteMetaSound(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680386)

Комментарий исходника

```
Copies a transient MetaSound with the provided builder options, copying the underlying MetaSound
managed by this builder and registering it with the MetaSound Node Registry as a unique name.
If 'Force Unique Class Name' is true, registers MetaSound as a new class in the registry, potentially
invalidating existing references in other MetaSounds. Not permissible to overwrite MetaSound asset,
only transient MetaSound (see EditorSubsystem for overwriting assets at edit time).
```

<a id="sym-681487"></a>

## UMetaSoundBuilderBase::BuildNewMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 586 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundBuilderBase::BuildNewMetaSound(FName NameBase) const
```

Явное объявление · строки 586–586

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681488"></a>

## UMetaSoundBuilderBase::ConformObjectToDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 588 · prototype

```
UE_API bool UMetaSoundBuilderBase::ConformObjectToDocument()
```

[Разбор связанной реализации](symbols-0681.md#sym-680389)

<a id="sym-681489"></a>

## UMetaSoundBuilderBase::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 591 · prototype

```
const UClass & UMetaSoundBuilderBase::GetBaseMetaSoundUClass() const
```

Явное объявление · строки 591–591

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681490"></a>

## UMetaSoundBuilderBase::GetBuilderUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 594 · function

```
const UClass & UMetaSoundBuilderBase::GetBuilderUClass() const
```

Возвращает результат GetBaseMetaSoundUClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 594–594

```
594 Возвращает GetBaseMetaSoundUClass()
```

<a id="sym-681491"></a>

## UMetaSoundBuilderBase::GetBuilderDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 596 · prototype

```
UE_API Metasound::Frontend::FDocumentModifyDelegates & UMetaSoundBuilderBase::GetBuilderDelegates()
```

[Разбор связанной реализации](symbols-0681.md#sym-680434)

<a id="sym-681492"></a>

## UMetaSoundBuilderBase::InitNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 599 · prototype

```
UE_API void UMetaSoundBuilderBase::InitNodeLocations()
```

[Разбор связанной реализации](symbols-0681.md#sym-680444)

Комментарий исходника

```
Initializes and ensures all nodes have a position (required prior to exporting to an asset if expected to be viewed in the editor).
```

<a id="sym-681493"></a>

## UMetaSoundBuilderBase::InjectInputTemplateNodes

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 607 · prototype

```
UE_API void UMetaSoundBuilderBase::InjectInputTemplateNodes(bool bForceNodeCreation,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680445)

Комментарий исходника

```
Injects template nodes between builder's document inputs not connected
to existing template inputs, copying locational data from the represented
input metadata. If bForceNodeCreation is false, only generates a template
input node if a connection between the input and other nodes exists. If true,
will inject template node irrespective of whether or not the input has connections.
```

<a id="sym-681494"></a>

## UMetaSoundBuilderBase::FindGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 609 · prototype

```
UE_API const FMetaSoundFrontendGraphComment * UMetaSoundBuilderBase::FindGraphComment(const FGuid & InCommentID) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680421)

<a id="sym-681495"></a>

## UMetaSoundBuilderBase::FindGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 610 · prototype

```
UE_API FMetaSoundFrontendGraphComment * UMetaSoundBuilderBase::FindGraphComment(const FGuid & InCommentID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680422)

<a id="sym-681496"></a>

## UMetaSoundBuilderBase::FindOrAddGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 611 · prototype

```
UE_API FMetaSoundFrontendGraphComment & UMetaSoundBuilderBase::FindOrAddGraphComment(const FGuid & InCommentID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680423)

<a id="sym-681497"></a>

## UMetaSoundBuilderBase::RemoveGraphComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 612 · prototype

```
UE_API bool UMetaSoundBuilderBase::RemoveGraphComment(const FGuid & InCommentID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680459)

<a id="sym-681498"></a>

## UMetaSoundBuilderBase::SetNodeComment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 614 · prototype

```
UE_API void UMetaSoundBuilderBase::SetNodeComment(const FMetaSoundNodeHandle & InNodeHandle,const FString & InNewComment,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680483)

<a id="sym-681499"></a>

## UMetaSoundBuilderBase::SetNodeCommentVisible

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 615 · prototype

```
UE_API void UMetaSoundBuilderBase::SetNodeCommentVisible(const FMetaSoundNodeHandle & InNodeHandle,bool bIsVisible,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680484)

<a id="sym-681500"></a>

## UMetaSoundBuilderBase::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 616 · prototype

```
UE_API void UMetaSoundBuilderBase::SetNodeLocation(const FMetaSoundNodeHandle & InNodeHandle,const FVector2D & InLocation,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680485)

<a id="sym-681501"></a>

## UMetaSoundBuilderBase::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 617 · prototype

```
UE_API void UMetaSoundBuilderBase::SetNodeLocation(const FMetaSoundNodeHandle & InNodeHandle,const FVector2D & InLocation,const FGuid & InLocationGuid,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680486)

<a id="sym-681502"></a>

## UMetaSoundBuilderBase::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 620 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder & UMetaSoundBuilderBase::GetBuilder()
```

[Разбор связанной реализации](symbols-0681.md#sym-680433)

<a id="sym-681503"></a>

## UMetaSoundBuilderBase::GetConstBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 621 · prototype

```
UE_API const FMetaSoundFrontendDocumentBuilder & UMetaSoundBuilderBase::GetConstBuilder() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680435)

<a id="sym-681504"></a>

## UMetaSoundBuilderBase::GetLastTransactionRegistered

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 622 · prototype

```
UE_API int32 UMetaSoundBuilderBase::GetLastTransactionRegistered() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680440)

<a id="sym-681505"></a>

## UMetaSoundBuilderBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 625 · prototype

```
UE_API void UMetaSoundBuilderBase::Initialize()
```

[Разбор связанной реализации](symbols-0681.md#sym-680442)

Комментарий исходника

```
Resets FrontendBuilder instance, creating a transient MetaSound document that is managed by this UObject Builder.
```

<a id="sym-681506"></a>

## UMetaSoundBuilderBase::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 628 · prototype

```
UE_API void UMetaSoundBuilderBase::Initialize(TScriptInterface<IMetaSoundDocumentInterface> & DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680443)

Комментарий исходника

```
Initializes builder given an existing document interface
```

<a id="sym-681507"></a>

## UMetaSoundBuilderBase::BuildAndOverwriteMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 631 · prototype

```
void UMetaSoundBuilderBase::BuildAndOverwriteMetaSoundInternal(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName) const
```

Явное объявление · строки 631–631

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681508"></a>

## UMetaSoundBuilderBase::InitDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 632 · prototype

```
UE_API void UMetaSoundBuilderBase::InitDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

[Разбор связанной реализации](symbols-0681.md#sym-680451)

<a id="sym-681509"></a>

## UMetaSoundBuilderBase::OnAssetReferenceAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 634 · prototype

```
void UMetaSoundBuilderBase::OnAssetReferenceAdded(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

Явное объявление · строки 634–634

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681510"></a>

## UMetaSoundBuilderBase::OnRemovingAssetReference

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 635 · prototype

```
void UMetaSoundBuilderBase::OnRemovingAssetReference(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

Явное объявление · строки 635–635

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-681511"></a>

## UMetaSoundBuilderBase::BuildInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 639 · function

```
UClassType & UMetaSoundBuilderBase::BuildInternal(UObject * Parent,const FMetaSoundBuilderOptions & BuilderOptions) const
```

Границы Ctags · строки 639–696

```
641 Объявляет — using namespace Metasound::Frontend;
643 Объявляет — UClassType* MetaSound = nullptr;
644 Объявляет — const FMetasoundFrontendClassName* DocClassName = nullptr;
645 Если (BuilderOptions.ExistingMetaSound)
647   Записывает в MetaSound значение CastChecked<UClassType>(BuilderOptions.ExistingMetaSound.GetObject())
653   Если (MetaSound)
657     Объявляет — const FMetasoundFrontendDocument& ExistingDoc = CastChecked<const UClassType>(MetaSound)->GetConstDocument();
658     Если (!BuilderOptions.bForceUniqueClassName)
660       Записывает в DocClassName значение &ExistingDoc.RootGraph.Metadata.GetClassName()
663     Вызывает MetaSound->UnregisterGraphWithFrontend()
666 Иначе
668   Объявляет — FName ObjectName = BuilderOptions.Name;
669   Если (!ObjectName.IsNone())
671     Записывает в ObjectName значение MakeUniqueObjectName(Parent, UClassType::StaticClass(), BuilderOptions.Name)
674   Если (!Parent)
676     Записывает в Parent значение GetTransientPackage()
679   Записывает в MetaSound значение NewObject<UClassType>(Parent, ObjectName, RF_Public | RF_Transient)
682 Вызывает checkf(MetaSound, TEXT("Failed to build MetaSound from builder '%s'"), *GetPathName())
684 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> MetaSoundInterface = MetaSound;
685 Вызывает BuildInternal(MetaSoundInterface, DocClassName)
687 Если (BuilderOptions.bAddToRegistry)
689   Объявляет — Metasound::Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
690   Записывает в RegOptions.PageOrder значение UMetaSoundSettings::GetPageOrder()
691   Вызывает MetaSound->UpdateAndRegisterForExecution(RegOptions)
694 Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "MetaSound '%ls' built from '%ls'", *BuilderOptions.Name.ToString(), *GetFullName())
695 Возвращает *MetaSound
```

<a id="sym-681512"></a>

## UMetaSoundBuilderBase::RegisterGraphIfOutstandingTransactions

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 701 · prototype

```
UE_API void UMetaSoundBuilderBase::RegisterGraphIfOutstandingTransactions(UObject & InMetaSound)
```

[Разбор связанной реализации](symbols-0681.md#sym-680454)

Комментарий исходника

```
Only registers provided MetaSound's graph class and referenced graphs recursively if
it has yet to be registered or if it has an attached builder reporting outstanding
transactions that have yet to be registered.
```

<a id="sym-681513"></a>

## UMetaSoundBuilderBase::BuildInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 715 · prototype

```
UE_API void UMetaSoundBuilderBase::BuildInternal(TScriptInterface<IMetaSoundDocumentInterface> NewMetaSound,const FMetasoundFrontendClassName * InDocClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680387)

<a id="sym-681514"></a>

## UMetaSoundBuilderBase::OnDependencyAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 716 · prototype

```
UE_API void UMetaSoundBuilderBase::OnDependencyAdded(int32 Index)
```

[Разбор связанной реализации](symbols-0681.md#sym-680452)

<a id="sym-681515"></a>

## UMetaSoundBuilderBase::OnRemoveSwappingDependency

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 717 · prototype

```
UE_API void UMetaSoundBuilderBase::OnRemoveSwappingDependency(int32 Index,int32 LastIndex)
```

[Разбор связанной реализации](symbols-0681.md#sym-680453)

<a id="sym-681516"></a>

## UMetaSoundBuilderBase::Reload

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderBase.h, строка 723 · prototype

```
UE_API void UMetaSoundBuilderBase::Reload(TScriptInterface<IMetaSoundDocumentInterface> NewMetaSound={ },bool bPrimeCache=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680455)

Комментарий исходника

```
Reloads the builder, freeing the internal cache and rebuilding delegate bindings. Optionally,
can be associated with a new MetaSound (ex. during rename. Otherwise it reuses the existing
document object reference) or can have its cache primed.
```

<a id="sym-681517"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 49 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnCreateAuditionGeneratorHandleDelegate,UMetasoundGeneratorHandle *,GeneratorHandle)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateAuditionGeneratorHandleDelegate,UMetasoundGeneratorHandle *,GeneratorHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-681518"></a>

## UMetaSoundPatchBuilder::BuildNewMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 58 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundPatchBuilder::BuildNewMetaSound(FName NameBase) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680504)

<a id="sym-681519"></a>

## UMetaSoundPatchBuilder::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 59 · prototype

```
UE_API const UClass & UMetaSoundPatchBuilder::GetBaseMetaSoundUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680505)

<a id="sym-681520"></a>

## UMetaSoundPatchBuilder::BuildAndOverwriteMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 62 · prototype

```
UE_API void UMetaSoundPatchBuilder::BuildAndOverwriteMetaSoundInternal(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680503)

<a id="sym-681521"></a>

## UMetaSoundPatchBuilder::OnAssetReferenceAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 63 · prototype

```
UE_API void UMetaSoundPatchBuilder::OnAssetReferenceAdded(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680506)

<a id="sym-681522"></a>

## UMetaSoundPatchBuilder::OnRemovingAssetReference

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 64 · prototype

```
UE_API void UMetaSoundPatchBuilder::OnRemovingAssetReference(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680507)

<a id="sym-681523"></a>

## UMetaSoundSourceBuilder::Audition

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 77 · prototype

```
UE_API void UMetaSoundSourceBuilder::Audition(UObject * Parent,UAudioComponent * AudioComponent,FOnCreateAuditionGeneratorHandleDelegate OnCreateGenerator,bool bLiveUpdatesEnabled=false)
```

[Разбор связанной реализации](symbols-0681.md#sym-680508)

<a id="sym-681524"></a>

## UMetaSoundSourceBuilder::GetLiveUpdatesEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 81 · prototype

```
UE_API bool UMetaSoundSourceBuilder::GetLiveUpdatesEnabled() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680518)

Комментарий исходника

```
Returns whether or not live updates are both globally enabled (via cvar) and are enabled on this builder's last built sound, which may or may not still be playing.
```

<a id="sym-681525"></a>

## UMetaSoundSourceBuilder::SetBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 85 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetBlockRateOverride(float BlockRate)
```

[Разбор связанной реализации](symbols-0681.md#sym-680561)

Комментарий исходника

```
Sets the MetaSound's BlockRate override
```

<a id="sym-681526"></a>

## UMetaSoundSourceBuilder::SetFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 89 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetFormat(EMetaSoundOutputAudioFormat OutputFormat,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680562)

Комментарий исходника

```
Sets the output audio format of the source
```

<a id="sym-681527"></a>

## UMetaSoundSourceBuilder::SetSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 93 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetSampleRateOverride(int32 SampleRate)
```

[Разбор связанной реализации](symbols-0681.md#sym-680566)

Комментарий исходника

```
Sets the MetaSound's SampleRate override
```

<a id="sym-681528"></a>

## UMetaSoundSourceBuilder::FindOutputAudioFormatInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 95 · prototype

```
UE_API const Metasound::Engine::FOutputAudioFormatInfoPair * UMetaSoundSourceBuilder::FindOutputAudioFormatInfo() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680515)

<a id="sym-681529"></a>

## UMetaSoundSourceBuilder::BuildNewMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 97 · prototype

```
UE_API TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundSourceBuilder::BuildNewMetaSound(FName NameBase) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680514)

<a id="sym-681530"></a>

## UMetaSoundSourceBuilder::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 98 · prototype

```
UE_API const UClass & UMetaSoundSourceBuilder::GetBaseMetaSoundUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680517)

<a id="sym-681531"></a>

## UMetaSoundSourceBuilder::SetPlatformBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 102 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetPlatformBlockRateOverride(const FPerPlatformFloat & PlatformFloat)
```

[Разбор связанной реализации](symbols-0681.md#sym-680563)

Комментарий исходника

```
Sets the MetaSound's BlockRate override (editor only, to allow setting per-platform values)
```

<a id="sym-681532"></a>

## UMetaSoundSourceBuilder::SetPlatformSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 105 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetPlatformSampleRateOverride(const FPerPlatformInt & PlatformInt)
```

[Разбор связанной реализации](symbols-0681.md#sym-680564)

Комментарий исходника

```
Sets the MetaSound's BlockRate override (editor only, to allow setting per-platform values)
```

<a id="sym-681533"></a>

## UMetaSoundSourceBuilder::SetQuality

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 110 · prototype

```
UE_API void UMetaSoundSourceBuilder::SetQuality(FName Quality)
```

[Разбор связанной реализации](symbols-0681.md#sym-680565)

Комментарий исходника

```
Sets the MetaSound's Quality level
```

<a id="sym-681534"></a>

## UMetaSoundSourceBuilder::BuildAndOverwriteMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 113 · prototype

```
UE_API void UMetaSoundSourceBuilder::BuildAndOverwriteMetaSoundInternal(TScriptInterface<IMetaSoundDocumentInterface> ExistingMetaSound,bool bForceUniqueClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680513)

<a id="sym-681535"></a>

## UMetaSoundSourceBuilder::InitDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 114 · prototype

```
UE_API void UMetaSoundSourceBuilder::InitDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

[Разбор связанной реализации](symbols-0681.md#sym-680521)

<a id="sym-681536"></a>

## UMetaSoundSourceBuilder::OnAssetReferenceAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 115 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnAssetReferenceAdded(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680525)

<a id="sym-681537"></a>

## UMetaSoundSourceBuilder::OnRemovingAssetReference

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 116 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemovingAssetReference(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

[Разбор связанной реализации](symbols-0681.md#sym-680551)

<a id="sym-681538"></a>

## UMetaSoundSourceBuilder::GetConstTargetPageGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 119 · prototype

```
UE_API const FMetasoundFrontendGraph & UMetaSoundSourceBuilder::GetConstTargetPageGraphChecked() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680519)

<a id="sym-681539"></a>

## UMetaSoundSourceBuilder::GetMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 121 · prototype

```
UE_API UMetaSoundSource & UMetaSoundSourceBuilder::GetMetaSoundSource() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680520)

<a id="sym-681540"></a>

## UMetaSoundSourceBuilder::InitTargetPageDelegates

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 123 · prototype

```
UE_API void UMetaSoundSourceBuilder::InitTargetPageDelegates(Metasound::Frontend::FDocumentModifyDelegates & OutDocumentDelegates)
```

[Разбор связанной реализации](symbols-0681.md#sym-680522)

<a id="sym-681541"></a>

## UMetaSoundSourceBuilder::OnDocumentTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 125 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnDocumentTemplateChanged(const Metasound::Frontend::FDocumentTemplateChangedArgs & Args) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680526)

<a id="sym-681542"></a>

## UMetaSoundSourceBuilder::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 126 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnEdgeAdded(int32 EdgeIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680527)

<a id="sym-681543"></a>

## UMetaSoundSourceBuilder::OnInputAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 127 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnInputAdded(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0681.md#sym-680529)

<a id="sym-681544"></a>

## UMetaSoundSourceBuilder::OnInputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 128 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnInputDataTypeChanged(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0681.md#sym-680532)

<a id="sym-681545"></a>

## UMetaSoundSourceBuilder::OnInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 129 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnInputDefaultChanged(const Metasound::Frontend::FDocumentArrayPagedInputArgs & Args) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680533)

<a id="sym-681546"></a>

## UMetaSoundSourceBuilder::OnInputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 131 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnInputNameChanged(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680534)

<a id="sym-681547"></a>

## UMetaSoundSourceBuilder::OnLiveComponentFinished

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 132 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnLiveComponentFinished(UAudioComponent * AudioComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680509)

<a id="sym-681548"></a>

## UMetaSoundSourceBuilder::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 133 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnNodeAdded(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680537)

<a id="sym-681549"></a>

## UMetaSoundSourceBuilder::OnNodeConfigurationUpdated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 134 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnNodeConfigurationUpdated(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680539)

<a id="sym-681550"></a>

## UMetaSoundSourceBuilder::OnNodeInputLiteralSet

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 135 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnNodeInputLiteralSet(int32 NodeIndex,int32 VertexIndex,int32 LiteralIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680542)

<a id="sym-681551"></a>

## UMetaSoundSourceBuilder::OnOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 136 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnOutputAdded(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680544)

<a id="sym-681552"></a>

## UMetaSoundSourceBuilder::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 137 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnPageAdded(const Metasound::Frontend::FDocumentMutatePageArgs & InArgs)
```

[Разбор связанной реализации](symbols-0681.md#sym-680546)

<a id="sym-681553"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 138 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemoveSwappingEdge(int32 SwapIndex,int32 LastIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680548)

<a id="sym-681554"></a>

## UMetaSoundSourceBuilder::OnRemovingInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 139 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemovingInput(int32 InputIndex)
```

[Разбор связанной реализации](symbols-0681.md#sym-680552)

<a id="sym-681555"></a>

## UMetaSoundSourceBuilder::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 140 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemoveSwappingNode(int32 SwapIndex,int32 LastIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680555)

<a id="sym-681556"></a>

## UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 141 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemovingNodeInputLiteral(int32 NodeIndex,int32 VertexIndex,int32 LiteralIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680557)

<a id="sym-681557"></a>

## UMetaSoundSourceBuilder::OnRemovingOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 142 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemovingOutput(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680559)

<a id="sym-681558"></a>

## UMetaSoundSourceBuilder::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 143 · prototype

```
UE_API void UMetaSoundSourceBuilder::OnRemovingPage(const Metasound::Frontend::FDocumentMutatePageArgs & InArgs)
```

[Разбор связанной реализации](symbols-0681.md#sym-680547)

<a id="sym-681559"></a>

## UMetaSoundSourceBuilder::AddEdgeToTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 145 · prototype

```
UE_API bool UMetaSoundSourceBuilder::AddEdgeToTransactor(const FMetasoundFrontendEdge & NewEdge,Metasound::DynamicGraph::FDynamicOperatorTransactor & Transactor) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680510)

<a id="sym-681560"></a>

## UMetaSoundSourceBuilder::AddNodeInputLiteralToTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 146 · prototype

```
UE_API bool UMetaSoundSourceBuilder::AddNodeInputLiteralToTransactor(const FMetasoundFrontendNode & Node,const FMetasoundFrontendVertex & Input,const FMetasoundFrontendLiteral & InputDefault,Metasound::DynamicGraph::FDynamicOperatorTransactor & Transactor) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680511)

<a id="sym-681561"></a>

## UMetaSoundSourceBuilder::ExecuteAuditionableTransaction

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 153 · prototype

```
UE_API bool UMetaSoundSourceBuilder::ExecuteAuditionableTransaction(FAuditionableTransaction Transaction) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680512)

<a id="sym-681562"></a>

## UMetaSoundBuilderSubsystem::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 173 · prototype

```
UE_API UMetaSoundBuilderSubsystem * UMetaSoundBuilderSubsystem::Get()
```

[Разбор связанной реализации](symbols-0681.md#sym-680573)

<a id="sym-681563"></a>

## UMetaSoundBuilderSubsystem::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 174 · prototype

```
UE_API UMetaSoundBuilderSubsystem & UMetaSoundBuilderSubsystem::GetChecked()
```

[Разбор связанной реализации](symbols-0681.md#sym-680574)

<a id="sym-681564"></a>

## UMetaSoundBuilderSubsystem::GetConst

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 175 · prototype

```
UE_API const UMetaSoundBuilderSubsystem * UMetaSoundBuilderSubsystem::GetConst()
```

[Разбор связанной реализации](symbols-0681.md#sym-680575)

<a id="sym-681565"></a>

## UMetaSoundBuilderSubsystem::GetConstChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 176 · prototype

```
UE_API const UMetaSoundBuilderSubsystem & UMetaSoundBuilderSubsystem::GetConstChecked()
```

[Разбор связанной реализации](symbols-0681.md#sym-680576)

<a id="sym-681566"></a>

## UMetaSoundBuilderSubsystem::CreatePatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 179 · prototype

```
UE_API UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::CreatePatchBuilder(FName BuilderName,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680567)

<a id="sym-681567"></a>

## UMetaSoundBuilderSubsystem::CreateSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 182 · prototype

```
UE_API UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::CreateSourceBuilder(FName BuilderName,FMetaSoundBuilderNodeOutputHandle & OnPlayNodeOutput,FMetaSoundBuilderNodeInputHandle & OnFinishedNodeInput,TArray<FMetaSoundBuilderNodeInputHandle> & AudioOutNodeInputs,EMetaSoundBuilderResult & OutResult,EMetaSoundOutputAudioFormat OutputFormat=EMetaSoundOutputAudioFormat::Mono,bool bIsOneShot=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680568)

<a id="sym-681568"></a>

## UMetaSoundBuilderSubsystem::CreatePatchPresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 193 · prototype

```
UE_API UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::CreatePatchPresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedPatchClass,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680570)

Комментарий исходника

```
Creates a builder that acts on a generated, transient preset MetaSound UObject. Fails if Referenced MetaSound is not a UMetaSoundPatch.
```

<a id="sym-681569"></a>

## UMetaSoundBuilderSubsystem::CreatePresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 195 · prototype

```
UE_API UMetaSoundBuilderBase & UMetaSoundBuilderSubsystem::CreatePresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedMetaSound,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680571)

<a id="sym-681570"></a>

## UMetaSoundBuilderSubsystem::CreateSourcePresetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 199 · prototype

```
UE_API UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::CreateSourcePresetBuilder(FName BuilderName,const TScriptInterface<IMetaSoundDocumentInterface> & ReferencedSourceClass,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680572)

Комментарий исходника

```
Creates a builder that acts on a generated, transient preset MetaSound UObject. Fails if Referenced MetaSound is not a UMetaSoundSource.
```

<a id="sym-681571"></a>

## UMetaSoundBuilderSubsystem::CreateBoolMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 202 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateBoolMetaSoundLiteral(bool Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680577)

<a id="sym-681572"></a>

## UMetaSoundBuilderSubsystem::CreateBoolArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 205 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateBoolArrayMetaSoundLiteral(const TArray<bool> & Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680578)

<a id="sym-681573"></a>

## UMetaSoundBuilderSubsystem::CreateFloatMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 208 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateFloatMetaSoundLiteral(float Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680579)

<a id="sym-681574"></a>

## UMetaSoundBuilderSubsystem::CreateFloatArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 211 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateFloatArrayMetaSoundLiteral(const TArray<float> & Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680580)

<a id="sym-681575"></a>

## UMetaSoundBuilderSubsystem::CreateIntMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 214 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateIntMetaSoundLiteral(int32 Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680581)

<a id="sym-681576"></a>

## UMetaSoundBuilderSubsystem::CreateIntArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 217 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateIntArrayMetaSoundLiteral(const TArray<int32> & Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680582)

<a id="sym-681577"></a>

## UMetaSoundBuilderSubsystem::CreateObjectMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 220 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateObjectMetaSoundLiteral(UObject * Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680585)

<a id="sym-681578"></a>

## UMetaSoundBuilderSubsystem::CreateObjectArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 223 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateObjectArrayMetaSoundLiteral(const TArray<UObject * > & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680586)

<a id="sym-681579"></a>

## UMetaSoundBuilderSubsystem::CreateStringMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 226 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateStringMetaSoundLiteral(const FString & Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680583)

<a id="sym-681580"></a>

## UMetaSoundBuilderSubsystem::CreateStringArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 229 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateStringArrayMetaSoundLiteral(const TArray<FString> & Value,FName & DataType)
```

[Разбор связанной реализации](symbols-0681.md#sym-680584)

<a id="sym-681581"></a>

## UMetaSoundBuilderSubsystem::CreateMetaSoundLiteralFromParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 232 · prototype

```
UE_API FMetasoundFrontendLiteral UMetaSoundBuilderSubsystem::CreateMetaSoundLiteralFromParam(const FAudioParameter & Param)
```

[Разбор связанной реализации](symbols-0681.md#sym-680587)

<a id="sym-681582"></a>

## UMetaSoundBuilderSubsystem::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 236 · prototype

```
UE_API UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680588)

Комментарий исходника

```
Returns the builder manually registered with the MetaSound Builder Subsystem with the provided custom name (if previously registered)
```

<a id="sym-681583"></a>

## UMetaSoundBuilderSubsystem::FindBuilderOfDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 240 · prototype

```
UE_API UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindBuilderOfDocument(TScriptInterface<const IMetaSoundDocumentInterface> InMetaSound) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680589)

Комментарий исходника

```
Returns the builder associated with the given MetaSound (if one exists, transient or asset).
```

<a id="sym-681584"></a>

## UMetaSoundBuilderSubsystem::FindParentBuilderOfPreset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 247 · prototype

```
UE_API UMetaSoundBuilderBase * UMetaSoundBuilderSubsystem::FindParentBuilderOfPreset(TScriptInterface<const IMetaSoundDocumentInterface> InMetaSoundPreset,bool bFollowPresetChain=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680590)

Комментарий исходника

```
Returns the builder associated with the given MetaSound preset's parent. If bFollowPresetChain is true, continues traversing up the preset chain to return the highest non-preset ancestor.
Returns nullptr if the given MetaSound is not a preset, or if the parent builder is not yet registered.
```

<a id="sym-681585"></a>

## UMetaSoundBuilderSubsystem::FindPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 251 · prototype

```
UE_API UMetaSoundPatchBuilder * UMetaSoundBuilderSubsystem::FindPatchBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680591)

Комментарий исходника

```
Returns the patch builder manually registered with the MetaSound Builder Subsystem with the provided custom name (if previously registered)
```

<a id="sym-681586"></a>

## UMetaSoundBuilderSubsystem::FindSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 255 · prototype

```
UE_API UMetaSoundSourceBuilder * UMetaSoundBuilderSubsystem::FindSourceBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680592)

Комментарий исходника

```
Returns the source builder manually registered with the MetaSound Builder Subsystem with the provided custom name (if previously registered)
```

<a id="sym-681587"></a>

## UMetaSoundBuilderSubsystem::IsInterfaceRegistered

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 258 · prototype

```
UE_API bool UMetaSoundBuilderSubsystem::IsInterfaceRegistered(FName InInterfaceName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680593)

<a id="sym-681588"></a>

## UMetaSoundBuilderSubsystem::PostBuilderAssetTransaction

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 262 · function

```
void UMetaSoundBuilderSubsystem::PostBuilderAssetTransaction(const FMetasoundFrontendClassName & InClassName)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-681589"></a>

## UMetaSoundBuilderSubsystem::RegisterBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 267 · prototype

```
UE_API void UMetaSoundBuilderSubsystem::RegisterBuilder(FName BuilderName,UMetaSoundBuilderBase * Builder)
```

[Разбор связанной реализации](symbols-0681.md#sym-680594)

Комментарий исходника

```
Adds builder to subsystem's registry to make it persistent and easily accessible by multiple systems or Blueprints
```

<a id="sym-681590"></a>

## UMetaSoundBuilderSubsystem::RegisterPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 271 · prototype

```
UE_API void UMetaSoundBuilderSubsystem::RegisterPatchBuilder(FName BuilderName,UMetaSoundPatchBuilder * Builder)
```

[Разбор связанной реализации](symbols-0681.md#sym-680595)

Комментарий исходника

```
Adds builder to subsystem's registry to make it persistent and easily accessible by multiple systems or Blueprints
```

<a id="sym-681591"></a>

## UMetaSoundBuilderSubsystem::RegisterSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 275 · prototype

```
UE_API void UMetaSoundBuilderSubsystem::RegisterSourceBuilder(FName BuilderName,UMetaSoundSourceBuilder * Builder)
```

[Разбор связанной реализации](symbols-0681.md#sym-680596)

Комментарий исходника

```
Adds builder to subsystem's registry to make it persistent and easily accessible by multiple systems or Blueprints
```

<a id="sym-681592"></a>

## UMetaSoundBuilderSubsystem::SetTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 282 · prototype

```
UE_API bool UMetaSoundBuilderSubsystem::SetTargetPage(FName PageName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680597)

Комментарий исходника

```
Sets the targeted page for all MetaSound graph & input default to resolve against.
If target page is not implemented (or cooked in a runtime build) for the active platform,
uses order of cooked pages(see 'Page Settings' for order) falling back to lower index - ordered page
implemented in MetaSound asset. If no fallback is found, uses default graph/input default.
```

<a id="sym-681593"></a>

## UMetaSoundBuilderSubsystem::UnregisterBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 285 · prototype

```
UE_API bool UMetaSoundBuilderSubsystem::UnregisterBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680598)

<a id="sym-681594"></a>

## UMetaSoundBuilderSubsystem::UnregisterPatchBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 288 · prototype

```
UE_API bool UMetaSoundBuilderSubsystem::UnregisterPatchBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680599)

<a id="sym-681595"></a>

## UMetaSoundBuilderSubsystem::UnregisterSourceBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundBuilderSubsystem.h, строка 291 · prototype

```
UE_API bool UMetaSoundBuilderSubsystem::UnregisterSourceBuilder(FName BuilderName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680600)

<a id="sym-681596"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundChannelAgnosticAutoFormat.h, строка 18 · prototype

```
Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies(const TArray<FSoundWaveProxyPtr> & InProxies)
```

Реализация для этой записи пока не установлена.

<a id="sym-681597"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundChannelAgnosticAutoFormat.h, строка 20 · prototype

```
Metasound::FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer(const TSharedPtr<const Audio::IProxyData> & InData)
```

Реализация для этой записи пока не установлена.

<a id="sym-681598"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::NumChannelsToFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundChannelAgnosticAutoFormat.h, строка 22 · prototype

```
Metasound::FChannelAgnosticAutoFormatHelper::NumChannelsToFormat(const int32 NumChannels)
```

Реализация для этой записи пока не установлена.

<a id="sym-681599"></a>

## Metasound::FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundChannelAgnosticAutoFormat.h, строка 25 · prototype

```
Metasound::FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat(const EMetasoundChannelAgnosticNodeFormatChooser InMethod,const FName InCustomFormat,const TSharedPtr<const Audio::IProxyData> & InContent,const FMetasoundEnvironment & InEnvironment)
```

Реализация для этой записи пока не установлена.

<a id="sym-681600"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FDocumentBuilderRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 29 · prototype

```
Metasound::Engine::FDocumentBuilderRegistry::FDocumentBuilderRegistry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681601"></a>

## Metasound::Engine::FDocumentBuilderRegistry::~FDocumentBuilderRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 30 · prototype

```
UE_API Metasound::Engine::FDocumentBuilderRegistry::~FDocumentBuilderRegistry()
```

[Разбор связанной реализации](symbols-0681.md#sym-680606)

<a id="sym-681602"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 32 · function

```
FDocumentBuilderRegistry & Metasound::Engine::FDocumentBuilderRegistry::GetChecked()
```

Границы Ctags · строки 32–35

```
34 Возвращает static_cast<FDocumentBuilderRegistry&>(IDocumentBuilderRegistry::GetChecked())
```

<a id="sym-681603"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CreateTransientBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 43 · function

```
BuilderClass & Metasound::Engine::FDocumentBuilderRegistry::CreateTransientBuilder(FName BuilderName=FName ())
```

Границы Ctags · строки 43–59

```
45 Объявляет — using namespace Metasound::Frontend;
47 Вызывает checkf(IsInGameThread(), TEXT("Transient MetaSound builder cannot be created in non - game thread as it may result in UObject creation"))
49 Объявляет — const EObjectFlags NewObjectFlags = RF_Public | RF_Transient;
50 Объявляет — UPackage* TransientPackage = GetTransientPackage();
51 Объявляет — const FName ObjectName = MakeUniqueObjectName(TransientPackage, BuilderClass::StaticClass(), BuilderName);
52 Объявляет — TObjectPtr<BuilderClass> NewBuilder = NewObject<BuilderClass>(TransientPackage, ObjectName, NewObjectFlags);
53 Вызывает check(NewBuilder)
54 Вызывает NewBuilder->Initialize()
55 Объявляет — const FMetasoundFrontendDocument& Document = NewBuilder->GetConstBuilder().GetConstDocumentChecked();
56 Объявляет — const FMetasoundFrontendClassName& ClassName = Document.RootGraph.Metadata.GetClassName();
57 Вызывает Builders.Add(ClassName, NewBuilder)
58 Возвращает *NewBuilder.Get()
```

<a id="sym-681604"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 69 · function

```
BuilderClass & Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding(UObject & InMetaSoundObject,bool bIsTransacting=false) const
```

Границы Ctags · строки 69–108

```
71 Вызывает check(IsInGameThread())
73 Если (!bIsTransacting)
75   Вызывает check(InMetaSoundObject.IsAsset())
78 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface = &InMetaSoundObject;
79 Вызывает check(DocInterface.GetObject())
81 Ветка препроцессора — #if WITH_EDITORONLY_DATA
82   Вызывает WaitUntilVersioningComplete(InMetaSoundObject)
85 Объявляет — FScopeLock Lock(&BuildersCriticalSection);
86 Если (UMetaSoundBuilderBase* Builder = FindBuilderObject(&InMetaSoundObject))
88   Возвращает *CastChecked<BuilderClass>(Builder)
91 Объявляет — FNameBuilder BuilderName;
92 Вызывает BuilderName.Append(InMetaSoundObject.GetName())
93 Вызывает BuilderName.Append(TEXT("_Builder"))
94 Объявляет — const UClass& BuilderUClass = DocInterface->GetBuilderUClass();
95 Объявляет — const FName NewName = MakeUniqueObjectName(nullptr, &BuilderUClass, FName(*BuilderName));
97 Объявляет — TObjectPtr<UMetaSoundBuilderBase> NewBuilder = CastChecked<UMetaSoundBuilderBase>(NewObject<UObject>(GetTransientPackage(), &BuilderUClass, NewName, RF_Transactional | RF_Transient));
100 Вызывает NewBuilder->Initialize(DocInterface)
101 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
102 Объявляет — const FMetasoundFrontendClassName& ClassName = Document.RootGraph.Metadata.GetClassName();
104 Вызывает checkf(ClassName.IsValid(), TEXT("Document initialization must result in a valid class name being generated"))
105 Вызывает AddBuilderInternal(ClassName, NewBuilder)
107 Возвращает *CastChecked<BuilderClass>(NewBuilder)
```

<a id="sym-681605"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CookPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 118 · prototype

```
UE_API bool Metasound::Engine::FDocumentBuilderRegistry::CookPages(FName PlatformName,FMetaSoundFrontendDocumentBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680610)

Комментарий исходника

```
Given the provided builder, removes paged data within the associated document for a cooked build.
This function removes graphs and input defaults which are not to ever be used by a given cook
platform, allowing users to optimize away data and scale the amount of memory required for
initial load of input UObjects and graph topology, which can also positively effect runtime
performance as well, etc. Returns true if builder modified the document, false if not.
```

<a id="sym-681606"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 119 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder & Metasound::Engine::FDocumentBuilderRegistry::FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface> MetaSound)
```

[Разбор связанной реализации](symbols-0681.md#sym-680617)

Комментарий исходника

```
Given the provided builder, removes paged data within the associated document for a cooked build.
This function removes graphs and input defaults which are not to ever be used by a given cook
platform, allowing users to optimize away data and scale the amount of memory required for
initial load of input UObjects and graph topology, which can also positively effect runtime
performance as well, etc. Returns true if builder modified the document, false if not.
```

<a id="sym-681607"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 122 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindBuilder(TScriptInterface<IMetaSoundDocumentInterface> MetaSound) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680618)

<a id="sym-681608"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 123 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindBuilder(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680619)

<a id="sym-681609"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilders

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 125 · prototype

```
UE_API TArray<FMetaSoundFrontendDocumentBuilder * > Metasound::Engine::FDocumentBuilderRegistry::FindBuilders(const FMetasoundFrontendClassName & ClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680620)

<a id="sym-681610"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindOutermostBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 127 · prototype

```
UE_API FMetaSoundFrontendDocumentBuilder * Metasound::Engine::FDocumentBuilderRegistry::FindOutermostBuilder(const UObject & InSubObject) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680628)

<a id="sym-681611"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 129 · prototype

```
UE_API bool Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,bool bForceUnregisterNodeClass=false) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680629)

<a id="sym-681612"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 130 · prototype

```
UE_API bool Metasound::Engine::FDocumentBuilderRegistry::FinishBuilding(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath,bool bForceUnregisterNodeClass=false) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680630)

<a id="sym-681613"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 133 · prototype

```
UE_API UMetaSoundBuilderBase * Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject(TScriptInterface<const IMetaSoundDocumentInterface> MetaSound) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680623)

Комментарий исходника

```
Returns the builder object associated with the given MetaSound asset if one is registered and active.
```

<a id="sym-681614"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 139 · prototype

```
UE_API UMetaSoundBuilderBase * Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObject(const FMetasoundFrontendClassName & InClassName,const FTopLevelAssetPath & AssetPath) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680624)

Комментарий исходника

```
Returns the builder object associated with the given ClassName if one is registered and active.
Optionally, if provided the AssetPath and there is a conflict (i.e. more than one asset is registered
with a given ClassName), will return the one with the provided AssetPath.  Otherwise, will arbitrarily
return one.
```

<a id="sym-681615"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 142 · prototype

```
UE_API TArray<UMetaSoundBuilderBase * > Metasound::Engine::FDocumentBuilderRegistry::FindBuilderObjects(const FMetasoundFrontendClassName & InClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680625)

Комментарий исходника

```
Returns all builder objects registered and active associated with the given ClassName.
```

<a id="sym-681616"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveAuditionPageDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 146 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FOnResolveEditorPage & Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveAuditionPageDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680632)

<a id="sym-681617"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveProjectPageOverrideDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 151 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FOnResolvePage & Metasound::Engine::FDocumentBuilderRegistry::GetOnResolveProjectPageOverrideDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680633)

<a id="sym-681618"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ReloadBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 154 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API bool Metasound::Engine::FDocumentBuilderRegistry::ReloadBuilder(const FMetasoundFrontendClassName & InClassName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680634)

<a id="sym-681619"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 157 · prototype

```
UE_API FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendGraphClass & InGraphClass) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680635)

Комментарий исходника

```
Given the provided document and its respective pages, returns the PageID to be used for runtime IGraph and proxy generation.
```

<a id="sym-681620"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 158 · prototype

```
UE_API FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const FMetasoundFrontendClassInput & InClassInput) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680637)

Комментарий исходника

```
Given the provided document and its respective pages, returns the PageID to be used for runtime IGraph and proxy generation.
```

<a id="sym-681621"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 159 · prototype

```
UE_API FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const TArray<FMetasoundFrontendClassInputDefault> & Defaults) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680639)

Комментарий исходника

```
Given the provided document and its respective pages, returns the PageID to be used for runtime IGraph and proxy generation.
```

<a id="sym-681622"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 161 · prototype

```
UE_API FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageID(const TArray<FGuid> & PageIdsToResolve) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680641)

<a id="sym-681623"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 164 · prototype

```
TArrayView<const FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetPageOrder() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680642)

<a id="sym-681624"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetCookedTargetPages

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 168 · prototype

```
TArray<FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetCookedTargetPages(FName InPlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680643)

<a id="sym-681625"></a>

## Metasound::Engine::FDocumentBuilderRegistry::GetCookedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 171 · prototype

```
TArray<FGuid> Metasound::Engine::FDocumentBuilderRegistry::GetCookedPageOrder(FName InPlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680644)

<a id="sym-681626"></a>

## Metasound::Engine::FDocumentBuilderRegistry::SetEventLogVerbosity

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 174 · prototype

```
UE_API void Metasound::Engine::FDocumentBuilderRegistry::SetEventLogVerbosity(ELogEvent Event,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0681.md#sym-680648)

<a id="sym-681627"></a>

## Metasound::Engine::FDocumentBuilderRegistry::WaitUntilVersioningComplete

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 178 · prototype

```
UE_API void Metasound::Engine::FDocumentBuilderRegistry::WaitUntilVersioningComplete(UObject & InMetaSoundObject) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680607)

<a id="sym-681628"></a>

## Metasound::Engine::FDocumentBuilderRegistry::AddBuilderInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 181 · prototype

```
UE_API void Metasound::Engine::FDocumentBuilderRegistry::AddBuilderInternal(const FMetasoundFrontendClassName & InClassName,UMetaSoundBuilderBase * NewBuilder) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680608)

<a id="sym-681629"></a>

## Metasound::Engine::FDocumentBuilderRegistry::CanPostEventLog

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 182 · prototype

```
UE_API bool Metasound::Engine::FDocumentBuilderRegistry::CanPostEventLog(ELogEvent Event,ELogVerbosity::Type Verbosity) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680609)

<a id="sym-681630"></a>

## Metasound::Engine::FDocumentBuilderRegistry::FinishBuildingInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 183 · prototype

```
UE_API void Metasound::Engine::FDocumentBuilderRegistry::FinishBuildingInternal(UMetaSoundBuilderBase & Builder,bool bForceUnregisterNodeClass) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680631)

<a id="sym-681631"></a>

## Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundDocumentBuilderRegistry.h, строка 184 · prototype

```
UE_API FGuid Metasound::Engine::FDocumentBuilderRegistry::ResolveTargetPageIDInternal(const UMetaSoundSettings & Settings,const TArray<FGuid> & PageIdsToResolve,const FGuid & TargetPageID,FName PlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680645)

<a id="sym-681632"></a>

## UMetasoundFrontendLiteralBlueprintAccess::Conv_MetaSoundLiteralToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 20 · prototype

```
FString UMetasoundFrontendLiteralBlueprintAccess::Conv_MetaSoundLiteralToString(const FMetasoundFrontendLiteral & Literal)
```

[Разбор связанной реализации](symbols-0681.md#sym-680706)

<a id="sym-681633"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 23 · prototype

```
EMetasoundFrontendLiteralType UMetasoundFrontendLiteralBlueprintAccess::GetType(const FMetasoundFrontendLiteral & Literal)
```

[Разбор связанной реализации](symbols-0681.md#sym-680707)

<a id="sym-681634"></a>

## UMetasoundFrontendLiteralBlueprintAccess::EqualEqual_MetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 26 · prototype

```
bool UMetasoundFrontendLiteralBlueprintAccess::EqualEqual_MetaSoundLiteral(const FMetasoundFrontendLiteral & LiteralA,const FMetasoundFrontendLiteral & LiteralB)
```

[Разбор связанной реализации](symbols-0681.md#sym-680708)

<a id="sym-681635"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateBoolMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 32 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateBoolMetaSoundLiteral(bool Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680709)

Комментарий исходника

```
Creates a MetaSound Literal using the given boolean value.
```

<a id="sym-681636"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateBoolArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 36 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateBoolArrayMetaSoundLiteral(const TArray<bool> & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680710)

Комментарий исходника

```
Creates a MetaSound Literal using the given boolean array.
```

<a id="sym-681637"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateFloatMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 40 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateFloatMetaSoundLiteral(float Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680711)

Комментарий исходника

```
Creates a MetaSound Literal using the given float value.
```

<a id="sym-681638"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateFloatArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 44 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateFloatArrayMetaSoundLiteral(const TArray<float> & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680712)

Комментарий исходника

```
Creates a MetaSound Literal using the given float array.
```

<a id="sym-681639"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateIntMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 48 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateIntMetaSoundLiteral(int32 Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680713)

Комментарий исходника

```
Creates a MetaSound Literal using the given integer value.
```

<a id="sym-681640"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateIntArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 52 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateIntArrayMetaSoundLiteral(const TArray<int32> & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680714)

Комментарий исходника

```
Creates a MetaSound Literal using the given integer array.
```

<a id="sym-681641"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateObjectMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 56 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateObjectMetaSoundLiteral(UObject * Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680715)

Комментарий исходника

```
Creates a MetaSound Literal using the given object.
```

<a id="sym-681642"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateObjectArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 60 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateObjectArrayMetaSoundLiteral(const TArray<UObject * > & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680716)

Комментарий исходника

```
Creates a MetaSound Literal using the given object array.
```

<a id="sym-681643"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateStringMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 64 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateStringMetaSoundLiteral(const FString & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680717)

Комментарий исходника

```
Creates a MetaSound Literal using the given string.
```

<a id="sym-681644"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateStringArrayMetaSoundLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 68 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateStringArrayMetaSoundLiteral(const TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0681.md#sym-680718)

Комментарий исходника

```
Creates a MetaSound Literal using the given string array.
```

<a id="sym-681645"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 72 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromParam(const FAudioParameter & Param)
```

[Разбор связанной реализации](symbols-0681.md#sym-680719)

Комментарий исходника

```
Creates a MetaSound Literal using the given audio parameter.
```

<a id="sym-681646"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBoolean

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 78 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBoolean(const bool InBoolean)
```

[Разбор связанной реализации](symbols-0681.md#sym-680720)

Комментарий исходника

```
Creates a MetaSound Literal using the given boolean value.
```

<a id="sym-681647"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBooleanArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 82 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromBooleanArray(const TArray<bool> & InBooleanArray)
```

[Разбор связанной реализации](symbols-0681.md#sym-680721)

Комментарий исходника

```
Creates a MetaSound Literal using the given boolean array.
```

<a id="sym-681648"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 86 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloat(const float InFloat)
```

[Разбор связанной реализации](symbols-0681.md#sym-680722)

Комментарий исходника

```
Creates a MetaSound Literal using the given float value.
```

<a id="sym-681649"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 90 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromFloatArray(const TArray<float> & InFloatArray)
```

[Разбор связанной реализации](symbols-0681.md#sym-680723)

Комментарий исходника

```
Creates a MetaSound Literal using the given float array.
```

<a id="sym-681650"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromInteger

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 94 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromInteger(const int32 InInteger)
```

[Разбор связанной реализации](symbols-0681.md#sym-680724)

Комментарий исходника

```
Creates a MetaSound Literal using the given integer value.
```

<a id="sym-681651"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromIntegerArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 98 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromIntegerArray(const TArray<int32> & InIntegerArray)
```

[Разбор связанной реализации](symbols-0681.md#sym-680725)

Комментарий исходника

```
Creates a MetaSound Literal using the given integer array.
```

<a id="sym-681652"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 102 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0681.md#sym-680726)

Комментарий исходника

```
Creates a MetaSound Literal using the given object.
```

<a id="sym-681653"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 106 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromObjectArray(const TArray<UObject * > & InObjectArray)
```

[Разбор связанной реализации](symbols-0681.md#sym-680727)

Комментарий исходника

```
Creates a MetaSound Literal using the given object array.
```

<a id="sym-681654"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 110 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0681.md#sym-680728)

Комментарий исходника

```
Creates a MetaSound Literal using the given string.
```

<a id="sym-681655"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromStringArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 114 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromStringArray(const TArray<FString> & InStringArray)
```

[Разбор связанной реализации](symbols-0681.md#sym-680729)

Комментарий исходника

```
Creates a MetaSound Literal using the given string array.
```

<a id="sym-681656"></a>

## UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromAudioParameter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 118 · prototype

```
FMetasoundFrontendLiteral UMetasoundFrontendLiteralBlueprintAccess::CreateMetaSoundLiteralFromAudioParameter(const FAudioParameter & InAudioParameter)
```

[Разбор связанной реализации](symbols-0681.md#sym-680730)

Комментарий исходника

```
Creates a MetaSound Literal using the given audio parameter.
```

<a id="sym-681657"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetBoolValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 124 · prototype

```
bool UMetasoundFrontendLiteralBlueprintAccess::GetBoolValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680731)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a bool. Has separate execution outputs for success and failure.
```

<a id="sym-681658"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetBoolArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 128 · prototype

```
TArray<bool> UMetasoundFrontendLiteralBlueprintAccess::GetBoolArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680732)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a bool array. Has separate execution outputs for success and failure.
```

<a id="sym-681659"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetFloatValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 132 · prototype

```
float UMetasoundFrontendLiteralBlueprintAccess::GetFloatValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680733)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a float. Has separate execution outputs for success and failure.
```

<a id="sym-681660"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetFloatArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 136 · prototype

```
TArray<float> UMetasoundFrontendLiteralBlueprintAccess::GetFloatArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680734)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a float array. Has separate execution outputs for success and failure.
```

<a id="sym-681661"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetIntValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 140 · prototype

```
int32 UMetasoundFrontendLiteralBlueprintAccess::GetIntValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680735)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an integer. Has separate execution outputs for success and failure.
```

<a id="sym-681662"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetIntArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 144 · prototype

```
TArray<int32> UMetasoundFrontendLiteralBlueprintAccess::GetIntArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680736)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an integer array. Has separate execution outputs for success and failure.
```

<a id="sym-681663"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetObjectValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 148 · prototype

```
UObject * UMetasoundFrontendLiteralBlueprintAccess::GetObjectValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680737)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an object. Has separate execution outputs for success and failure.
```

<a id="sym-681664"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetObjectArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 152 · prototype

```
TArray<UObject * > UMetasoundFrontendLiteralBlueprintAccess::GetObjectArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680738)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an object array. Has separate execution outputs for success and failure.
```

<a id="sym-681665"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetStringValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 156 · prototype

```
FString UMetasoundFrontendLiteralBlueprintAccess::GetStringValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680739)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a string. Has separate execution outputs for success and failure.
```

<a id="sym-681666"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetStringArrayValueFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 160 · prototype

```
TArray<FString> UMetasoundFrontendLiteralBlueprintAccess::GetStringArrayValueFromLiteral(const FMetasoundFrontendLiteral & Literal,EMetaSoundBuilderResult & OutResult)
```

[Разбор связанной реализации](symbols-0681.md#sym-680740)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a string array. Has separate execution outputs for success and failure.
```

<a id="sym-681667"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 166 · prototype

```
bool UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBool(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680741)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a bool. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681668"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBoolArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 170 · prototype

```
TArray<bool> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsBoolArray(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680742)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a bool array. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681669"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 174 · prototype

```
float UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloat(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680743)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a float. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681670"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloatArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 178 · prototype

```
TArray<float> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsFloatArray(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680744)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a float array. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681671"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsInteger

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 182 · prototype

```
int32 UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsInteger(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680745)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an integer. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681672"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsIntegerArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 186 · prototype

```
TArray<int32> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsIntegerArray(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680746)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an integer array. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681673"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 190 · prototype

```
UObject * UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObject(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680747)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an object. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681674"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObjectArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 194 · prototype

```
TArray<UObject * > UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsObjectArray(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680748)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as an object array. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681675"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 198 · prototype

```
FString UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsString(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680749)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a string. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681676"></a>

## UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsStringArray

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundFrontendLiteralBlueprintAccess.h, строка 202 · prototype

```
TArray<FString> UMetasoundFrontendLiteralBlueprintAccess::GetMetaSoundLiteralAsStringArray(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0681.md#sym-680750)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a string array. Logs a warning if the value fails to be retrieved.
```

<a id="sym-681677"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 28 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnMetasoundOutputValueChanged,FName,OutputName,const FMetaSoundOutput &,Output)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMetasoundOutputValueChanged,FName,OutputName,const FMetaSoundOutput &,Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-681678"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 29 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMetasoundOutputValueChangedNative,FName,const FMetaSoundOutput &)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMetasoundOutputValueChangedNative,FName,const FMetaSoundOutput &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-681679"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 31 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnMetasoundOutputValueChangedMulticast,FName,Name,const FMetaSoundOutput &,Output)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundOutputValueChangedMulticast,FName,Name,const FMetaSoundOutput &,Output). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-681680"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMetasoundOutputValueChangedNativeMulticast,FName,const FMetaSoundOutput &)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMetasoundOutputValueChangedNativeMulticast,FName,const FMetaSoundOutput &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-681681"></a>

## Metasound::FMetasoundGeneratorHandle::FPrivateToken::FPrivateToken

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 42 · prototype

```
Metasound::FMetasoundGeneratorHandle::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681682"></a>

## Metasound::FMetasoundGeneratorHandle::FMetasoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 50 · prototype

```
UE_API Metasound::FMetasoundGeneratorHandle::FMetasoundGeneratorHandle(FPrivateToken,TWeakObjectPtr<UAudioComponent> && InAudioComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680751)

Комментарий исходника

```
NOTE: This constructor is effectively private, but will work with TSharedPtr/TSharedFromThis.
(see TIntrusiveReferenceController for explanation)
Use FMetasoundGeneratorHandle::Create instead
```

<a id="sym-681683"></a>

## Metasound::FMetasoundGeneratorHandle::Create

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 58 · prototype

```
UE_API TSharedPtr<FMetasoundGeneratorHandle> Metasound::FMetasoundGeneratorHandle::Create(TWeakObjectPtr<UAudioComponent> && InAudioComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680752)

Комментарий исходника

```
Create a handle to a MetaSound generator on the given audio component

@param InAudioComponent The audio component to attach to
@return The generator handle, if successfully created
```

<a id="sym-681684"></a>

## Metasound::FMetasoundGeneratorHandle::~FMetasoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 60 · prototype

```
UE_API Metasound::FMetasoundGeneratorHandle::~FMetasoundGeneratorHandle()
```

[Разбор связанной реализации](symbols-0681.md#sym-680753)

<a id="sym-681685"></a>

## Metasound::FMetasoundGeneratorHandle::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 67 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680754)

Комментарий исходника

```
Find out if this handle is still valid.

@return Whether this handle is still valid
```

<a id="sym-681686"></a>

## Metasound::FMetasoundGeneratorHandle::GetAudioComponentId

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 75 · prototype

```
UE_API uint64 Metasound::FMetasoundGeneratorHandle::GetAudioComponentId() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680755)

Комментарий исходника

```
Get the id for the UAudioComponent associated with this handle.
NOTE: Be sure to check IsValid() before expecting a valid return from this method.

@returns The audio component's id, or INDEX_NONE if the component is no longer valid.
```

<a id="sym-681687"></a>

## Metasound::FMetasoundGeneratorHandle::GetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 77 · prototype

```
UE_API TSharedPtr<FMetasoundGenerator> Metasound::FMetasoundGeneratorHandle::GetGenerator() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680756)

<a id="sym-681688"></a>

## Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 79 · prototype

```
Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE_OneParam(FOnGeneratorSet,TWeakPtr<FMetasoundGenerator> &&)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGeneratorSet,TWeakPtr<FMetasoundGenerator> &&). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-681689"></a>

## Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 86 · prototype

```
Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE(FOnGeneratorGraphSet)
```

Явное объявление · строки 86–86

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGeneratorGraphSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-681690"></a>

## Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 93 · prototype

```
Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE(FOnGeneratorIOUpdated)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGeneratorIOUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-681691"></a>

## Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 101 · prototype

```
Metasound::FMetasoundGeneratorHandle::DECLARE_DELEGATE_OneParam(FOnGeneratorIOUpdatedWithChanges,const TArray<FVertexInterfaceChange> &)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGeneratorIOUpdatedWithChanges,const TArray<FVertexInterfaceChange> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-681692"></a>

## Metasound::FMetasoundGeneratorHandle::UpdateParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 114 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::UpdateParameters(const UMetasoundParameterPack & ParameterPack)
```

[Разбор связанной реализации](symbols-0681.md#sym-680757)

Комментарий исходника

```
Update the current parameter state on this handle and enqueue the changes on the generator.

@param ParameterPack The parameter pack to set, which will be merged with the current state.
@return true if parameters were updated, false otherwise
```

<a id="sym-681693"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 125 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::WatchOutput(FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680758)

Комментарий исходника

```
Watch an output value.

@param OutputName - The user-specified name of the output in the Metasound
@param OnOutputValueChanged - The event to fire when the output's value changes
@param AnalyzerName - (optional) The name of the analyzer to use on the output, defaults to a passthrough
@param AnalyzerOutputName - (optional) The name of the output on the analyzer to watch, defaults to the passthrough output
@returns true if the watch setup succeeded, false otherwise
```

<a id="sym-681694"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 131 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::WatchOutput(FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680759)

<a id="sym-681695"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 146 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680760)

Комментарий исходника

```
Unwatch/Stop watching an output value

@param OutputName - The user-specified name of the output in the Metasound
@param OnOutputValueChanged - The event or handle previously watched
@param AnalyzerName - (optional) The name of the analyzer to use on the output, defaults to a passthrough
@param AnalyzerOutputName - (optional) The name of the output on the analyzer to watch, defaults to the passthrough output
@returns true if the unwatch setup succeeded, false otherwise
```

<a id="sym-681696"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 152 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680761)

<a id="sym-681697"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 158 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::UnwatchOutput(FName OutputName,const FDelegateHandle & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680762)

<a id="sym-681698"></a>

## Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 164 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::TryCreateAnalyzerAddress(const FName OutputName,const FName AnalyzerName,const FName AnalyzerOutputName,Frontend::FAnalyzerAddress & OutAnalyzerAddress)
```

[Разбор связанной реализации](symbols-0681.md#sym-680775)

<a id="sym-681699"></a>

## Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchers

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 174 · function

```
void Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchers() const
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-681700"></a>

## Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 183 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType(FName TypeName,FName AnalyzerName,FName OutputName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680763)

Комментарий исходника

```
Map a type name to a passthrough analyzer name to use as a default for UMetasoundOutputSubsystem::WatchOutput()

@param TypeName - The type name returned from GetMetasoundDataTypeName()
@param AnalyzerName - The name of the analyzer to use
@param OutputName - The name of the output in the analyzer
```

<a id="sym-681701"></a>

## Metasound::FMetasoundGeneratorHandle::EnableRuntimeRenderTiming

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 190 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::EnableRuntimeRenderTiming(bool Enable)
```

[Разбор связанной реализации](symbols-0681.md#sym-680764)

Комментарий исходника

```
Enable the profiling of the MetaSound render for this playing instance. You
must call this before calling "GetRuntimeCPUCoreUtilization" (below) or you will just 
get 0.0 back for core utilization.
```

<a id="sym-681702"></a>

## Metasound::FMetasoundGeneratorHandle::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 197 · prototype

```
UE_API double Metasound::FMetasoundGeneratorHandle::GetCPUCoreUtilization() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680765)

Комментарий исходника

```
Get the CPU usage as "fraction of real time" used to render this metasound. 
NOTE: The MetasoundSource asset MUST have had its EnableRenderTiming function called
before the metasound is started!
```

<a id="sym-681703"></a>

## Metasound::FMetasoundGeneratorHandle::ToString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 202 · prototype

```
UE_API FString Metasound::FMetasoundGeneratorHandle::ToString() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680766)

Комментарий исходника

```
Returns a text representation of this generator handle, useful for logging
```

<a id="sym-681704"></a>

## Metasound::FMetasoundGeneratorHandle::SetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 205 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::SetGenerator(TWeakPtr<FMetasoundGenerator> && InGenerator)
```

[Разбор связанной реализации](symbols-0681.md#sym-680767)

<a id="sym-681705"></a>

## Metasound::FMetasoundGeneratorHandle::RegisterGeneratorEvents

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 207 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::RegisterGeneratorEvents()
```

[Разбор связанной реализации](symbols-0681.md#sym-680768)

<a id="sym-681706"></a>

## Metasound::FMetasoundGeneratorHandle::UnregisterGeneratorEvents

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 209 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::UnregisterGeneratorEvents() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680769)

<a id="sym-681707"></a>

## Metasound::FMetasoundGeneratorHandle::GetMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 211 · prototype

```
UE_API TWeakObjectPtr<UMetaSoundSource> Metasound::FMetasoundGeneratorHandle::GetMetaSoundSource() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680770)

<a id="sym-681708"></a>

## Metasound::FMetasoundGeneratorHandle::SendParametersToGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 213 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::SendParametersToGenerator() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680771)

<a id="sym-681709"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 221 · function

```
Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-681710"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 222 · function

```
Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate(const FOnMetasoundOutputValueChanged & Delegate)
```

AST · строки 222–222

```
222 Инициализирует — : WatchDelegate(Delegate)
222 Пустое тело функции.
```

<a id="sym-681711"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 223 · function

```
Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate(const FOnMetasoundOutputValueChangedNative & Delegate)
```

AST · строки 223–223

```
223 Инициализирует — : NativeWatchDelegate(Delegate), NativeWatchDelegateHandle(Delegate.GetHandle())
223 Пустое тело функции.
```

<a id="sym-681712"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 224 · function

```
Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedDelegate::FWatchOutputUnifiedDelegate(const FDelegateHandle & DelegateHandle)
```

AST · строки 224–224

```
224 Инициализирует — : NativeWatchDelegateHandle(DelegateHandle)
224 Пустое тело функции.
```

<a id="sym-681713"></a>

## Metasound::FMetasoundGeneratorHandle::WatchOutputInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 227 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::WatchOutputInternal(FName OutputName,const FWatchOutputUnifiedDelegate & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680772)

<a id="sym-681714"></a>

## Metasound::FMetasoundGeneratorHandle::UnwatchOutputInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 233 · prototype

```
UE_API bool Metasound::FMetasoundGeneratorHandle::UnwatchOutputInternal(FName OutputName,const FWatchOutputUnifiedDelegate & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680773)

<a id="sym-681715"></a>

## Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchersInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 239 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::UpdateOutputWatchersInternal()
```

[Разбор связанной реализации](symbols-0681.md#sym-680774)

<a id="sym-681716"></a>

## Metasound::FMetasoundGeneratorHandle::FixUpOutputWatchers

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 240 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::FixUpOutputWatchers()
```

[Разбор связанной реализации](symbols-0681.md#sym-680777)

<a id="sym-681717"></a>

## Metasound::FMetasoundGeneratorHandle::CreateOutputWatcher

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 242 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::CreateOutputWatcher(const Frontend::FAnalyzerAddress & AnalyzerAddress,const FWatchOutputUnifiedDelegate & OnOutputValueChanged)
```

[Разбор связанной реализации](symbols-0681.md#sym-680778)

<a id="sym-681718"></a>

## Metasound::FMetasoundGeneratorHandle::RemoveOutputWatcher

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 246 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::RemoveOutputWatcher(const Frontend::FAnalyzerAddress & AnalyzerAddress,const FWatchOutputUnifiedDelegate & OnOutputValueChanged)
```

[Разбор связанной реализации](symbols-0681.md#sym-680779)

<a id="sym-681719"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 256 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::HandleGeneratorCreated(const FGeneratorInstanceInfo & GeneratorInfo)
```

[Разбор связанной реализации](symbols-0681.md#sym-680780)

Комментарий исходника

```
Delegate management
```

<a id="sym-681720"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 259 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::HandleGeneratorDestroyed(const FGeneratorInstanceInfo & GeneratorInfo)
```

[Разбор связанной реализации](symbols-0681.md#sym-680782)

<a id="sym-681721"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 262 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::HandleGeneratorGraphSet()
```

[Разбор связанной реализации](symbols-0681.md#sym-680784)

<a id="sym-681722"></a>

## Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 265 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::HandleGeneratorVertexInterfaceChanged(const TArray<FVertexInterfaceChange> & VertexInterfaceData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680786)

<a id="sym-681723"></a>

## Metasound::FMetasoundGeneratorHandle::HandleOutputChanged

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 268 · prototype

```
UE_API void Metasound::FMetasoundGeneratorHandle::HandleOutputChanged(FName AnalyzerName,FName OutputName,FName AnalyzerOutputName,TSharedPtr<IOutputStorage> OutputData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680788)

<a id="sym-681724"></a>

## Metasound::FMetasoundGeneratorHandle::FOutputWatcherKey::operator ==

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 292 · function

```
bool Metasound::FMetasoundGeneratorHandle::FOutputWatcherKey::operator ==(const FOutputWatcherKey & Other) const
```

AST · строки 292–297

```
294 Возвращает OutputName == Other.OutputName && AnalyzerName == Other.AnalyzerName && AnalyzerMemberName == Other.AnalyzerMemberName
```

<a id="sym-681725"></a>

## Metasound::FMetasoundGeneratorHandle::FOutputWatcherKey::operator !=

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 299 · function

```
bool Metasound::FMetasoundGeneratorHandle::FOutputWatcherKey::operator !=(const FOutputWatcherKey & Other) const
```

AST · строки 299–302

```
301 Возвращает !(*this == Other)
```

<a id="sym-681726"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 305 · function

```
uint32 Metasound::GetTypeHash(FOutputWatcherKey Key)
```

AST · строки 305–310

```
307 Возвращает HashCombineFast( HashCombineFast(GetTypeHash(Key.OutputName), GetTypeHash(Key.AnalyzerName)), GetTypeHash(Key.AnalyzerMemberName))
```

<a id="sym-681727"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Add

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 317 · function

```
void Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Add(const FWatchOutputUnifiedDelegate & Delegate)
```

AST · строки 317–328

```
319 Если (Delegate.WatchDelegate.IsBound())
321   Вызывает WatchDelegates.AddUnique(Delegate.WatchDelegate)
324 Если (Delegate.NativeWatchDelegate.IsBound())
326   Вызывает NativeWatchDelegates.Add(Delegate.NativeWatchDelegate)
```

<a id="sym-681728"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Remove

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 330 · function

```
void Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Remove(const FWatchOutputUnifiedDelegate & Delegate)
```

AST · строки 330–341

```
332 Если (Delegate.WatchDelegate.IsBound())
334   Вызывает WatchDelegates.Remove(Delegate.WatchDelegate)
337 Если (Delegate.NativeWatchDelegateHandle.IsValid())
339   Вызывает NativeWatchDelegates.Remove(Delegate.NativeWatchDelegateHandle)
```

<a id="sym-681729"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::IsBound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 343 · function

```
bool Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::IsBound() const
```

AST · строки 343–356

```
345 Если (WatchDelegates.IsBound())
347   Возвращает true
350 Если (NativeWatchDelegates.IsBound())
352   Возвращает true
355 Возвращает false
```

<a id="sym-681730"></a>

## Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Broadcast

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 358 · function

```
void Metasound::FMetasoundGeneratorHandle::FWatchOutputUnifiedMulticastDelegate::Broadcast(FName OutputName,const FMetaSoundOutput & Output) const
```

AST · строки 358–362

```
360 Вызывает WatchDelegates.Broadcast(OutputName, Output)
361 Вызывает NativeWatchDelegates.Broadcast(OutputName, Output)
```

<a id="sym-681731"></a>

## Metasound::FMetasoundGeneratorHandle::FOutputWatcher::FOutputWatcher

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 373 · function

```
Metasound::FMetasoundGeneratorHandle::FOutputWatcher::FOutputWatcher(const Frontend::FAnalyzerAddress & InAnalyzerAddress,const FWatchOutputUnifiedDelegate & InOnOutputValueChanged)
```

AST · строки 373–379

```
376 Инициализирует — : AnalyzerAddress(InAnalyzerAddress)
378 Вызывает OnOutputValueChanged.Add(InOnOutputValueChanged)
```

<a id="sym-681732"></a>

## Metasound::FMetasoundGeneratorHandle::FOutputPayload::FOutputPayload

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 390 · function

```
Metasound::FMetasoundGeneratorHandle::FOutputPayload::FOutputPayload(const FName InAnalyzerName,const FName InOutputName,const FName AnalyzerOutputName,TSharedPtr<IOutputStorage> OutputData)
```

AST · строки 390–398

```
395 Инициализирует — : AnalyzerName(InAnalyzerName) , OutputName(InOutputName) , OutputValue(AnalyzerOutputName, OutputData)
398 Пустое тело функции.
```

<a id="sym-681733"></a>

## UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 426 · prototype

```
UE_API UMetasoundGeneratorHandle * UMetasoundGeneratorHandle::CreateMetaSoundGeneratorHandle(UAudioComponent * OnComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680790)

<a id="sym-681734"></a>

## UMetasoundGeneratorHandle::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 428 · prototype

```
UE_API void UMetasoundGeneratorHandle::BeginDestroy()
```

[Разбор связанной реализации](symbols-0681.md#sym-680791)

<a id="sym-681735"></a>

## UMetasoundGeneratorHandle::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 430 · prototype

```
UE_API bool UMetasoundGeneratorHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680792)

<a id="sym-681736"></a>

## UMetasoundGeneratorHandle::GetAudioComponentId

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 438 · prototype

```
UE_API uint64 UMetasoundGeneratorHandle::GetAudioComponentId() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680793)

Комментарий исходника

```
Get the id for the UAudioComponent associated with this handle.
NOTE: Be sure to check IsValid() before expecting a valid return from this method.

@returns The audio component's id, or INDEX_NONE if the component is no longer valid.
```

<a id="sym-681737"></a>

## UMetasoundGeneratorHandle::ApplyParameterPack

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 447 · prototype

```
UE_API bool UMetasoundGeneratorHandle::ApplyParameterPack(UMetasoundParameterPack * Pack)
```

[Разбор связанной реализации](symbols-0681.md#sym-680794)

Комментарий исходника

```
Makes a copy of the supplied parameter pack and passes it to the MetaSoundGenerator
for asynchronous processing. IT ALSO caches this copy so that if the AudioComponent
is virtualized the parameter pack will be sent again when/if the AudioComponent is 
"unvirtualized".
```

<a id="sym-681738"></a>

## UMetasoundGeneratorHandle::GetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 456 · prototype

```
UE_API TSharedPtr<Metasound::FMetasoundGenerator> UMetasoundGeneratorHandle::GetGenerator() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680795)

Комментарий исходника

```
Get a shared pointer to the generator, if available.
NOTE: while the shared pointer is safe to get from threads other than the audio render thread,
not all methods on the generator are safe to use from other threads. Ensure you know what you're doing.

@return A shared pointer to the generator, if available.
```

<a id="sym-681739"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 465 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE(FOnAttached)
```

Явное объявление · строки 465–465

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAttached). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681740"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 468 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE(FOnDetached)
```

Явное объявление · строки 468–468

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDetached). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681741"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 471 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE(FOnSetGraph)
```

Явное объявление · строки 471–471

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetGraph). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681742"></a>

## UMetasoundGeneratorHandle::AddGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 472 · prototype

```
UE_API FDelegateHandle UMetasoundGeneratorHandle::AddGraphSetCallback(UMetasoundGeneratorHandle::FOnSetGraph::FDelegate && Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-681743"></a>

## UMetasoundGeneratorHandle::RemoveGraphSetCallback

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 473 · prototype

```
UE_API bool UMetasoundGeneratorHandle::RemoveGraphSetCallback(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0681.md#sym-680797)

<a id="sym-681744"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 475 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE(FOnIOUpdated)
```

Явное объявление · строки 475–475

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIOUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681745"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 479 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIOUpdatedWithChanges,const TArray<Metasound::FVertexInterfaceChange> &)
```

Явное объявление · строки 479–479

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIOUpdatedWithChanges,const TArray<Metasound::FVertexInterfaceChange> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-681746"></a>

## UMetasoundGeneratorHandle::TryCreateAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 482 · prototype

```
UE_API bool UMetasoundGeneratorHandle::TryCreateAnalyzerAddress(const FName OutputName,const FName AnalyzerName,const FName AnalyzerOutputName,Metasound::Frontend::FAnalyzerAddress & OutAnalyzerAddress)
```

[Разбор связанной реализации](symbols-0681.md#sym-680798)

<a id="sym-681747"></a>

## UMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 498 · prototype

```
UE_API bool UMetasoundGeneratorHandle::WatchOutput(FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680799)

Комментарий исходника

```
Watch an output value.

@param OutputName - The user-specified name of the output in the Metasound
@param OnOutputValueChanged - The event to fire when the output's value changes
@param AnalyzerName - (optional) The name of the analyzer to use on the output, defaults to a passthrough
@param AnalyzerOutputName - (optional) The name of the output on the analyzer to watch, defaults to the passthrough output
@returns true if the watch setup succeeded, false otherwise
```

<a id="sym-681748"></a>

## UMetasoundGeneratorHandle::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 504 · prototype

```
UE_API bool UMetasoundGeneratorHandle::WatchOutput(FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680800)

<a id="sym-681749"></a>

## UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 517 · prototype

```
UE_API void UMetasoundGeneratorHandle::RegisterPassthroughAnalyzerForType(FName TypeName,FName AnalyzerName,FName OutputName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680801)

Комментарий исходника

```
Map a type name to a passthrough analyzer name to use as a default for UMetasoundOutputSubsystem::WatchOutput()

@param TypeName - The type name returned from GetMetasoundDataTypeName()
@param AnalyzerName - The name of the analyzer to use
@param OutputName - The name of the output in the analyzer
```

<a id="sym-681750"></a>

## UMetasoundGeneratorHandle::UpdateWatchers

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 524 · prototype

```
UE_API void UMetasoundGeneratorHandle::UpdateWatchers() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680802)

Комментарий исходника

```
Update any watched outputs
```

<a id="sym-681751"></a>

## UMetasoundGeneratorHandle::EnableRuntimeRenderTiming

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 532 · prototype

```
UE_API void UMetasoundGeneratorHandle::EnableRuntimeRenderTiming(bool Enable) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680803)

Комментарий исходника

```
Enable the profiling of the MetaSound render for this playing instance. You
must call this before calling "GetRuntimeCPUCoreUtilization" (below) or you will just 
get 0.0 back for core utilization.
```

<a id="sym-681752"></a>

## UMetasoundGeneratorHandle::GetCPUCoreUtilization

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 540 · prototype

```
UE_API double UMetasoundGeneratorHandle::GetCPUCoreUtilization() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680804)

Комментарий исходника

```
Get the CPU usage as "fraction of real time" used to render this metasound. 
NOTE: The MetasoundSource asset MUST have had its EnableRenderTiming function called
before the metasound is started!
```

<a id="sym-681753"></a>

## UMetasoundGeneratorHandle::InitGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 543 · prototype

```
bool UMetasoundGeneratorHandle::InitGeneratorHandle(TWeakObjectPtr<UAudioComponent> && AudioComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680805)

<a id="sym-681754"></a>

## UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundGeneratorHandle.h, строка 547 · prototype

```
UMetasoundGeneratorHandle::DECLARE_MULTICAST_DELEGATE(FOnSetGraphMulticast)
```

Явное объявление · строки 547–547

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetGraphMulticast). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681755"></a>

## UMetaSoundCacheSubsystem::ShouldCreateSubsystem

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 31 · prototype

```
UE_API bool UMetaSoundCacheSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680811)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-681756"></a>

## UMetaSoundCacheSubsystem::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 32 · prototype

```
UE_API void UMetaSoundCacheSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0681.md#sym-680812)

<a id="sym-681757"></a>

## UMetaSoundCacheSubsystem::Update

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 33 · prototype

```
UE_API void UMetaSoundCacheSubsystem::Update()
```

[Разбор связанной реализации](symbols-0681.md#sym-680813)

<a id="sym-681758"></a>

## UMetaSoundCacheSubsystem::PrecacheMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 39 · prototype

```
UE_API void UMetaSoundCacheSubsystem::PrecacheMetaSound(UMetaSoundSource * InMetaSound,int32 InNumInstances=1)
```

[Разбор связанной реализации](symbols-0681.md#sym-680816)

Комментарий исходника

```
Builds the requested number of MetaSound operators (asynchronously) and puts them in the pool for playback.
(If these operators are not yet available when the MetaSound attempts to play, one will be created Independent of this request.)
```

<a id="sym-681759"></a>

## UMetaSoundCacheSubsystem::TouchOrPrecacheMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 45 · prototype

```
UE_API void UMetaSoundCacheSubsystem::TouchOrPrecacheMetaSound(UMetaSoundSource * InMetaSound,int32 InNumInstances=1)
```

[Разбор связанной реализации](symbols-0681.md#sym-680817)

Комментарий исходника

```
same as PrecacheMetaSound except cached operator that already exists in the cache will be moved to the top instead of building,
any operators that we couldn't move to the top, will be built.
(i.e. if 2 operators are already cached and Num Instances is 4, it will construct 2 and move the existing 2 to the top of the cache)
```

<a id="sym-681760"></a>

## UMetaSoundCacheSubsystem::RemoveCachedOperatorsForMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 49 · prototype

```
UE_API void UMetaSoundCacheSubsystem::RemoveCachedOperatorsForMetaSound(UMetaSoundSource * InMetaSound)
```

[Разбор связанной реализации](symbols-0681.md#sym-680818)

Комментарий исходника

```
Clear the operator pool of any operators associated with the given MetaSound
```

<a id="sym-681761"></a>

## UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOperatorCacheSubsystem.h, строка 52 · prototype

```
void UMetaSoundCacheSubsystem::PrecacheMetaSoundInternal(UMetaSoundSource * InMetaSound,int32 InNumInstances,bool bTouchExisting)
```

[Разбор связанной реализации](symbols-0681.md#sym-680814)

<a id="sym-681762"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 21 · prototype

```
FMetaSoundOutput::FMetaSoundOutput()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681763"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 23 · prototype

```
UE_API FMetaSoundOutput::FMetaSoundOutput(const FMetaSoundOutput & Other)
```

[Разбор связанной реализации](symbols-0681.md#sym-680819)

<a id="sym-681764"></a>

## FMetaSoundOutput::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 25 · prototype

```
UE_API FMetaSoundOutput & FMetaSoundOutput::operator =(const FMetaSoundOutput & Other)
```

[Разбор связанной реализации](symbols-0681.md#sym-680820)

<a id="sym-681765"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 27 · prototype

```
UE_API FMetaSoundOutput::FMetaSoundOutput(FMetaSoundOutput && Other)
```

[Разбор связанной реализации](symbols-0681.md#sym-680821)

<a id="sym-681766"></a>

## FMetaSoundOutput::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 29 · prototype

```
UE_API FMetaSoundOutput & FMetaSoundOutput::operator =(FMetaSoundOutput && Other)
```

[Разбор связанной реализации](symbols-0681.md#sym-680822)

<a id="sym-681767"></a>

## FMetaSoundOutput::FMetaSoundOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 31 · prototype

```
UE_API FMetaSoundOutput::FMetaSoundOutput(FName InName,const TSharedPtr<Metasound::IOutputStorage> & InData)
```

[Разбор связанной реализации](symbols-0681.md#sym-680823)

<a id="sym-681768"></a>

## FMetaSoundOutput::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 38 · prototype

```
UE_API bool FMetaSoundOutput::IsValid() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680824)

Комментарий исходника

```
Has this output been initialized?

@returns true if the output has been initialized, false otherwise
```

<a id="sym-681769"></a>

## FMetaSoundOutput::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 45 · prototype

```
UE_API FName FMetaSoundOutput::GetDataTypeName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680825)

Комментарий исходника

```
Get the type name of the output

@returns The type name, or none if invalid
```

<a id="sym-681770"></a>

## FMetaSoundOutput::Init

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 54 · function

```
void FMetaSoundOutput::Init(const DataType & InitialValue)
```

AST · строки 54–58

```
56 Операция — using FOutputData = Metasound::TOutputStorage<DataType>;
57 Записывает в Data значение MakeUnique<FOutputData>(InitialValue)
```

<a id="sym-681771"></a>

## FMetaSoundOutput::IsType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 67 · function

```
bool FMetaSoundOutput::IsType() const
```

AST · строки 67–71

```
69 Объявляет — static const FName TypeName = Metasound::GetMetasoundDataTypeName<DataType>();
70 Возвращает IsValid() && TypeName == Data->GetDataTypeName()
```

<a id="sym-681772"></a>

## FMetaSoundOutput::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 81 · function

```
bool FMetaSoundOutput::Get(DataType & Value) const
```

AST · строки 81–91

```
83 Если (!IsType<DataType>())
85   Возвращает false
88 Операция — using FOutputData = Metasound::TOutputStorage<DataType>;
89 Записывает в Value значение static_cast<FOutputData*>(Data.Get())->Get()
90 Возвращает true
```

<a id="sym-681773"></a>

## FMetaSoundOutput::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 101 · function

```
bool FMetaSoundOutput::Set(const DataType & Value)
```

AST · строки 101–111

```
103 Если (!IsType<DataType>())
105   Возвращает false
108 Операция — using FOutputData = Metasound::TOutputStorage<DataType>;
109 Вызывает static_cast<FOutputData*>(Data.Get())->Set(Value)
110 Возвращает true
```

<a id="sym-681774"></a>

## FMetaSoundOutput::Set

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 121 · function

```
bool FMetaSoundOutput::Set(DataType && Value)
```

AST · строки 121–131

```
123 Если (!IsType<DataType>())
125   Возвращает false
128 Операция — using FOutputData = Metasound::TOutputStorage<DataType>;
129 Вызывает static_cast<FOutputData*>(Data.Get())->Set(MoveTemp(Value))
130 Возвращает true
```

<a id="sym-681775"></a>

## UMetasoundOutputBlueprintAccess::IsFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 147 · prototype

```
bool UMetasoundOutputBlueprintAccess::IsFloat(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0681.md#sym-680826)

<a id="sym-681776"></a>

## UMetasoundOutputBlueprintAccess::GetFloat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 149 · prototype

```
float UMetasoundOutputBlueprintAccess::GetFloat(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0681.md#sym-680827)

<a id="sym-681777"></a>

## UMetasoundOutputBlueprintAccess::IsInt32

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 152 · prototype

```
bool UMetasoundOutputBlueprintAccess::IsInt32(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0681.md#sym-680828)

<a id="sym-681778"></a>

## UMetasoundOutputBlueprintAccess::GetInt32

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 154 · prototype

```
int32 UMetasoundOutputBlueprintAccess::GetInt32(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0681.md#sym-680829)

<a id="sym-681779"></a>

## UMetasoundOutputBlueprintAccess::IsBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 157 · prototype

```
bool UMetasoundOutputBlueprintAccess::IsBool(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0681.md#sym-680830)

<a id="sym-681780"></a>

## UMetasoundOutputBlueprintAccess::GetBool

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 159 · prototype

```
bool UMetasoundOutputBlueprintAccess::GetBool(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0681.md#sym-680831)

<a id="sym-681781"></a>

## UMetasoundOutputBlueprintAccess::IsString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 162 · prototype

```
bool UMetasoundOutputBlueprintAccess::IsString(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0681.md#sym-680832)

<a id="sym-681782"></a>

## UMetasoundOutputBlueprintAccess::GetString

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 164 · prototype

```
FString UMetasoundOutputBlueprintAccess::GetString(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0681.md#sym-680833)

<a id="sym-681783"></a>

## UMetasoundOutputBlueprintAccess::IsTime

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 167 · prototype

```
bool UMetasoundOutputBlueprintAccess::IsTime(const FMetaSoundOutput & Output)
```

[Разбор связанной реализации](symbols-0681.md#sym-680834)

<a id="sym-681784"></a>

## UMetasoundOutputBlueprintAccess::GetTimeSeconds

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutput.h, строка 169 · prototype

```
double UMetasoundOutputBlueprintAccess::GetTimeSeconds(const FMetaSoundOutput & Output,bool & Success)
```

[Разбор связанной реализации](symbols-0681.md#sym-680835)

<a id="sym-681785"></a>

## UMetaSoundOutputSubsystem::~UMetaSoundOutputSubsystem

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 23 · prototype

```
UMetaSoundOutputSubsystem::~UMetaSoundOutputSubsystem()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681786"></a>

## UMetaSoundOutputSubsystem::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 36 · prototype

```
UE_API bool UMetaSoundOutputSubsystem::WatchOutput(UAudioComponent * AudioComponent,FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680837)

Комментарий исходника

```
Watch an output on a Metasound playing on a given audio component.

@param AudioComponent - The audio component
@param OutputName - The user-specified name of the output in the Metasound
@param OnOutputValueChanged - The event to fire when the output's value changes
@param AnalyzerName - (optional) The name of the analyzer to use on the output, defaults to a passthrough
@param AnalyzerOutputName - (optional) The name of the output on the analyzer to watch, defaults to the passthrough output
@returns true if the watch setup succeeded, false otherwise
```

<a id="sym-681787"></a>

## UMetaSoundOutputSubsystem::WatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 43 · prototype

```
UE_API bool UMetaSoundOutputSubsystem::WatchOutput(UAudioComponent * AudioComponent,FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680838)

<a id="sym-681788"></a>

## UMetaSoundOutputSubsystem::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 51 · prototype

```
UE_API bool UMetaSoundOutputSubsystem::UnwatchOutput(UAudioComponent * AudioComponent,FName OutputName,const FOnMetasoundOutputValueChanged & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680839)

<a id="sym-681789"></a>

## UMetaSoundOutputSubsystem::UnwatchOutput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 58 · prototype

```
UE_API bool UMetaSoundOutputSubsystem::UnwatchOutput(UAudioComponent * AudioComponent,FName OutputName,const FOnMetasoundOutputValueChangedNative & OnOutputValueChanged,FName AnalyzerName=NAME_None,FName AnalyzerOutputName=NAME_None)
```

[Разбор связанной реализации](symbols-0681.md#sym-680840)

<a id="sym-681790"></a>

## UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 66 · prototype

```
UE_API TSharedPtr<Metasound::FMetasoundGeneratorHandle> UMetaSoundOutputSubsystem::GetOrCreateGeneratorHandle(UAudioComponent * AudioComponent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680841)

<a id="sym-681791"></a>

## UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundOutputSubsystem.h, строка 67 · prototype

```
UE_API void UMetaSoundOutputSubsystem::CleanUpInvalidGeneratorHandles()
```

[Разбор связанной реализации](symbols-0681.md#sym-680843)

<a id="sym-681792"></a>

## Metasound::Engine::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 26 · prototype

```
Metasound::Engine::DECLARE_MULTICAST_DELEGATE(FOnSettingsDefaultConformed)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSettingsDefaultConformed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681793"></a>

## Metasound::Engine::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 27 · prototype

```
Metasound::Engine::DECLARE_MULTICAST_DELEGATE(FOnPageSettingsUpdated)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPageSettingsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-681794"></a>

## Metasound::Engine::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 40 · prototype

```
Metasound::Engine::DECLARE_DELEGATE_RetVal_OneParam(FTargetPageOverride,FOnResolveEditorPage,const TArray<FGuid> &)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FTargetPageOverride,FOnResolveEditorPage,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-681795"></a>

## Metasound::Engine::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 46 · prototype

```
Metasound::Engine::DECLARE_DELEGATE_RetVal_OneParam(FGuid,FOnResolvePage,const TArray<FGuid> &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FGuid,FOnResolvePage,const TArray<FGuid> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-681796"></a>

## UMetaSoundQualityHelper::GetQualityNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 77 · function

```
TArray<FName> UMetaSoundQualityHelper::GetQualityNames()
```

AST · строки 77–77

```
77 Возвращает { }
```

<a id="sym-681797"></a>

## FMetaSoundPageSettings::GetExcludeFromCook

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 118 · prototype

```
UE_API bool FMetaSoundPageSettings::GetExcludeFromCook(FName PlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680854)

Комментарий исходника

```
Returns whether or not page should be excluded from being cooked on the given platform/platform group.
```

<a id="sym-681798"></a>

## FMetaSoundPageSettings::GetTargetPlatforms

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 121 · prototype

```
UE_API TArray<FName> FMetaSoundPageSettings::GetTargetPlatforms() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680855)

Комментарий исходника

```
Returns array of platforms/platform groups page is valid target on.
```

<a id="sym-681799"></a>

## FMetaSoundPageSettings::PlatformCanTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 124 · prototype

```
UE_API bool FMetaSoundPageSettings::PlatformCanTargetPage(FName PlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680858)

Комментарий исходника

```
Returns whether platform/platform group provided can target the provided page.
```

<a id="sym-681800"></a>

## UMetaSoundSettings::GetCategoryName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 227 · prototype

```
FName UMetaSoundSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680899)

<a id="sym-681801"></a>

## UMetaSoundSettings::GeneratePageOrderInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 230 · prototype

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrderInternal(const FName & InPlatformName,const FGuid & InTargetPageID) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680900)

Комментарий исходника

```
Generates the page order for a given platform and desired target page ID
```

<a id="sym-681802"></a>

## UMetaSoundSettings::UpdateCachedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 235 · prototype

```
void UMetaSoundSettings::UpdateCachedPageOrder()
```

[Разбор связанной реализации](symbols-0681.md#sym-680898)

Комментарий исходника

```
Updates the cached page order with the latest settings.
```

<a id="sym-681803"></a>

## UMetaSoundSettings::GetPageID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 239 · prototype

```
UE_API const FGuid * UMetaSoundSettings::GetPageID(FName PageName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680877)

Комментарий исходника

```
Helper function to convert page name to id. Returns nullptr if page name not found.
```

<a id="sym-681804"></a>

## UMetaSoundSettings::GetPageName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 242 · prototype

```
UE_API FName UMetaSoundSettings::GetPageName(FGuid PageID)
```

[Разбор связанной реализации](symbols-0681.md#sym-680878)

Комментарий исходника

```
Helper function to convert page ID into page name. If page ID is not found, returns default page.
```

<a id="sym-681805"></a>

## UMetaSoundSettings::GetPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 245 · prototype

```
UE_API TArrayView<const FGuid> UMetaSoundSettings::GetPageOrder()
```

[Разбор связанной реализации](symbols-0681.md#sym-680879)

Комментарий исходника

```
Returns a cached global version of the PageOrder from the UMetaSoundSettings Default Object.
```

<a id="sym-681806"></a>

## UMetaSoundSettings::GeneratePageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 248 · prototype

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrder() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680876)

Комментарий исходника

```
Generates the page order for a current configured platform and target ID
```

<a id="sym-681807"></a>

## UMetaSoundSettings::FindPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 252 · prototype

```
UE_API const FMetaSoundPageSettings * UMetaSoundSettings::FindPageSettings(FName Name) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680861)

Комментарий исходника

```
Returns the page settings with the provided name. If there are multiple settings
with the same name, selection within the duplicates is undefined.
```

<a id="sym-681808"></a>

## UMetaSoundSettings::FindPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 255 · prototype

```
UE_API const FMetaSoundPageSettings * UMetaSoundSettings::FindPageSettings(const FGuid & InPageID) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680862)

Комментарий исходника

```
Returns the page settings with the unique ID given.
```

<a id="sym-681809"></a>

## UMetaSoundSettings::FindQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 259 · prototype

```
UE_API const FMetaSoundQualitySettings * UMetaSoundSettings::FindQualitySettings(FName Name) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680863)

Комментарий исходника

```
Returns the quality settings with the provided name. If there are multiple settings
with the same name, selection within the duplicates is undefined.
```

<a id="sym-681810"></a>

## UMetaSoundSettings::FindQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 262 · prototype

```
UE_API const FMetaSoundQualitySettings * UMetaSoundSettings::FindQualitySettings(const FGuid & InQualityID) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680864)

Комментарий исходника

```
Returns the quality settings with the unique ID given.
```

<a id="sym-681811"></a>

## UMetaSoundSettings::GetDefaultPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 264 · prototype

```
UE_API const FMetaSoundPageSettings & UMetaSoundSettings::GetDefaultPageSettings() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680865)

<a id="sym-681812"></a>

## UMetaSoundSettings::GetCookedTargetPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 268 · prototype

```
UE_API TArray<FGuid> UMetaSoundSettings::GetCookedTargetPageIDs(FName PlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680868)

Комментарий исходника

```
Returns PageIDs to be cooked to the given platform/platform group.
```

<a id="sym-681813"></a>

## UMetaSoundSettings::GetCookedPageOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 269 · prototype

```
UE_API TArray<FGuid> UMetaSoundSettings::GetCookedPageOrder(FName PlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680869)

<a id="sym-681814"></a>

## UMetaSoundSettings::IterateCookedTargetPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 272 · prototype

```
UE_API void UMetaSoundSettings::IterateCookedTargetPageIDs(FName PlatformName,TFunctionRef<void (const FGuid &)> Iter) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680875)

Комментарий исходника

```
Iterates PageIDs cooked to the given platform/platform group.
```

<a id="sym-681815"></a>

## UMetaSoundSettings::GetAllPlatformNamesImplementingTargets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 277 · prototype

```
UE_API TArray<FName> UMetaSoundSettings::GetAllPlatformNamesImplementingTargets() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680866)

Комментарий исходника

```
Returns superset of page platforms (and groups) that define page target(s).
```

<a id="sym-681816"></a>

## UMetaSoundSettings::GetProjectPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 281 · function

```
const TArray<FMetaSoundPageSettings> & UMetaSoundSettings::GetProjectPageSettings() const
```

Границы Ctags · строки 281–281

```
281 Возвращает PageSettings
```

<a id="sym-681817"></a>

## UMetaSoundSettings::GetTargetPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 284 · prototype

```
UE_API const FMetaSoundPageSettings & UMetaSoundSettings::GetTargetPageSettings() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680880)

Комментарий исходника

```
Returns the currently targeted page settings.
```

<a id="sym-681818"></a>

## UMetaSoundSettings::GetQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 286 · function

```
const TArray<FMetaSoundQualitySettings> & UMetaSoundSettings::GetQualitySettings() const
```

Границы Ctags · строки 286–286

```
286 Возвращает QualitySettings
```

<a id="sym-681819"></a>

## UMetaSoundSettings::OverrideTargetPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 289 · prototype

```
UE_API void UMetaSoundSettings::OverrideTargetPageSettings(TOptional<Metasound::Engine::FTargetPageOverride> InOverride)
```

[Разбор связанной реализации](symbols-0681.md#sym-680893)

<a id="sym-681820"></a>

## UMetaSoundSettings::GetOnDefaultRenamedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 293 · prototype

```
UE_API Metasound::Engine::FOnSettingsDefaultConformed & UMetaSoundSettings::GetOnDefaultRenamedDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680889)

<a id="sym-681821"></a>

## UMetaSoundSettings::GetOnPageSettingsUpdatedDelegate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 294 · prototype

```
UE_API Metasound::Engine::FOnPageSettingsUpdated & UMetaSoundSettings::GetOnPageSettingsUpdatedDelegate()
```

[Разбор связанной реализации](symbols-0681.md#sym-680890)

<a id="sym-681822"></a>

## UMetaSoundSettings::GetPageSettingPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 296 · prototype

```
UE_API FName UMetaSoundSettings::GetPageSettingPropertyName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680891)

<a id="sym-681823"></a>

## UMetaSoundSettings::GetQualitySettingPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 297 · prototype

```
UE_API FName UMetaSoundSettings::GetQualitySettingPropertyName()
```

[Разбор связанной реализации](symbols-0681.md#sym-680892)

<a id="sym-681824"></a>

## UMetaSoundSettings::IteratePageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 302 · prototype

```
UE_API void UMetaSoundSettings::IteratePageSettings(TFunctionRef<void (const FMetaSoundPageSettings &)> Iter,bool bReverse=false) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680902)

Комментарий исходника

```
Iterates possible page settings in order (including the default page settings, which is always last). If
optionally set to reverse, iterates in reverse.
```

<a id="sym-681825"></a>

## UMetaSoundSettings::SetTargetPage

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 306 · prototype

```
UE_API bool UMetaSoundSettings::SetTargetPage(FName PageName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680888)

Комментарий исходника

```
Sets the target page to the given name. Returns true if associated page settings were found
and target set, false if not found and not set.
```

<a id="sym-681826"></a>

## UMetaSoundSettings::GetPageNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 315 · prototype

```
UE_API TArray<FName> UMetaSoundSettings::GetPageNames()
```

[Разбор связанной реализации](symbols-0681.md#sym-680894)

Комментарий исходника

```
Returns an array of page names. Can be used to present to a combobox. Ex:
UPROPERTY(... meta=(GetOptions="MetasoundEngine.MetaSoundSettings.GetPageNames"))
FName Page;
```

<a id="sym-681827"></a>

## UMetaSoundSettings::GetQualityNames

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 322 · prototype

```
UE_API TArray<FName> UMetaSoundSettings::GetQualityNames()
```

[Разбор связанной реализации](symbols-0681.md#sym-680896)

Комментарий исходника

```
Returns an array of quality setting names. Can be used to present to a combobox. Ex:
UPROPERTY(... meta=(GetOptions="MetasoundEngine.MetaSoundSettings.GetQualityNames"))
FName QualitySetting;
```

<a id="sym-681828"></a>

## UMetaSoundSettings::CacheCookedPageIDs

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 327 · prototype

```
void UMetaSoundSettings::CacheCookedPageIDs(const FName InPlatformName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680870)

<a id="sym-681829"></a>

## UMetaSoundSettings::ConformPageSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 332 · prototype

```
UE_API void UMetaSoundSettings::ConformPageSettings(bool bNotifyDefaultRenamed)
```

[Разбор связанной реализации](symbols-0681.md#sym-680859)

<a id="sym-681830"></a>

## UMetaSoundSettings::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 334 · prototype

```
UE_API void UMetaSoundSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680882)

<a id="sym-681831"></a>

## UMetaSoundSettings::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 335 · prototype

```
UE_API void UMetaSoundSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680883)

<a id="sym-681832"></a>

## UMetaSoundSettings::GetTargetPageSettingsFromOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 337 · prototype

```
const FMetaSoundPageSettings * UMetaSoundSettings::GetTargetPageSettingsFromOverride(const FName InTargetPageName) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680884)

<a id="sym-681833"></a>

## UMetaSoundSettings::GeneratePageOrderFromOverride

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 338 · prototype

```
TArray<FGuid> UMetaSoundSettings::GeneratePageOrderFromOverride() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680886)

<a id="sym-681834"></a>

## UMetaSoundSettings::PostInitProperties

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSettings.h, строка 343 · prototype

```
UE_API void UMetaSoundSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0681.md#sym-680887)

<a id="sym-681835"></a>

## Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 70 · prototype

```
Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681836"></a>

## Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 71 · prototype

```
Metasound::FGeneratorInstanceInfo::FGeneratorInstanceInfo(uint64 InAudioComponentID,uint64 InInstanceID,TWeakPtr<FMetasoundGenerator> InGenerator)
```

[Разбор связанной реализации](symbols-0681.md#sym-680912)

<a id="sym-681837"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 80 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnGeneratorInstanceCreated,uint64,TSharedPtr<Metasound::FMetasoundGenerator>)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-681838"></a>

## DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 82 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnGeneratorInstanceDestroyed,uint64,TSharedPtr<Metasound::FMetasoundGenerator>)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-681839"></a>

## DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 83 · prototype

```
DECLARE_TS_MULTICAST_DELEGATE_OneParam(FGeneratorInstanceInfoDelegate,const Metasound::FGeneratorInstanceInfo &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-681840"></a>

## UMetaSoundSource::UMetaSoundSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 160 · prototype

```
UE_API UMetaSoundSource::UMetaSoundSource(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0681.md#sym-680923)

<a id="sym-681841"></a>

## UMetaSoundSource::GetDocumentPropertyName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 211 · function

```
FName UMetaSoundSource::GetDocumentPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UMetaSoundSource, RootMetasoundDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает GET_MEMBER_NAME_CHECKED(UMetaSoundSource, RootMetasoundDocument)
```

<a id="sym-681842"></a>

## UMetaSoundSource::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 217 · prototype

```
UE_API FText UMetaSoundSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680954)

Комментарий исходника

```
Name to display in editors
```

<a id="sym-681843"></a>

## UMetaSoundSource::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 222 · prototype

```
UE_API UEdGraph * UMetaSoundSource::GetGraph() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680952)

Комментарий исходника

```
Returns the graph associated with this Metasound. Graph is required to be referenced on
Metasound UObject for editor serialization purposes.
@return Editor graph associated with UMetaSoundSource.
```

<a id="sym-681844"></a>

## UMetaSoundSource::GetGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 223 · prototype

```
UE_API UEdGraph & UMetaSoundSource::GetGraphChecked() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680953)

<a id="sym-681845"></a>

## UMetaSoundSource::MigrateEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 224 · prototype

```
UE_API void UMetaSoundSource::MigrateEditorGraph(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

[Разбор связанной реализации](symbols-0681.md#sym-680951)

<a id="sym-681846"></a>

## UMetaSoundSource::SetGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 229 · function

```
void UMetaSoundSource::SetGraph(UEdGraph * InGraph)
```

AST · строки 229–232

```
231 Записывает в EditorGraph значение CastChecked<UMetasoundEditorGraphBase>(InGraph)
```

<a id="sym-681847"></a>

## UMetaSoundSource::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 237 · prototype

```
UE_API void UMetaSoundSource::PostEditUndo()
```

[Разбор связанной реализации](symbols-0681.md#sym-680928)

<a id="sym-681848"></a>

## UMetaSoundSource::GetRedrawThumbnail

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 239 · function

```
bool UMetaSoundSource::GetRedrawThumbnail() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–242

```
241 Возвращает false
```

<a id="sym-681849"></a>

## UMetaSoundSource::SetRedrawThumbnail

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 244 · function

```
void UMetaSoundSource::SetRedrawThumbnail(bool bInRedraw)
```

AST · строки 244–246

```
245 Пустое тело функции.
```

<a id="sym-681850"></a>

## UMetaSoundSource::CanVisualizeAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 248 · function

```
bool UMetaSoundSource::CanVisualizeAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–251

```
250 Возвращает false
```

<a id="sym-681851"></a>

## UMetaSoundSource::PreDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 253 · prototype

```
UE_API void UMetaSoundSource::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0681.md#sym-680929)

<a id="sym-681852"></a>

## UMetaSoundSource::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 254 · prototype

```
UE_API void UMetaSoundSource::PostDuplicate(EDuplicateMode::Type InDuplicateMode)
```

[Разбор связанной реализации](symbols-0681.md#sym-680930)

<a id="sym-681853"></a>

## UMetaSoundSource::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 255 · prototype

```
UE_API void UMetaSoundSource::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0681.md#sym-680931)

<a id="sym-681854"></a>

## UMetaSoundSource::CanEditChange

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 256 · prototype

```
UE_API bool UMetaSoundSource::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680932)

<a id="sym-681855"></a>

## UMetaSoundSource::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 258 · prototype

```
UE_API EDataValidationResult UMetaSoundSource::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680933)

<a id="sym-681856"></a>

## UMetaSoundSource::PostEditChangeOutputFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 261 · prototype

```
UE_API void UMetaSoundSource::PostEditChangeOutputFormat()
```

[Разбор связанной реализации](symbols-0681.md#sym-680934)

<a id="sym-681857"></a>

## UMetaSoundSource::PostEditChangeQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 262 · prototype

```
UE_API void UMetaSoundSource::PostEditChangeQualitySettings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680935)

<a id="sym-681858"></a>

## UMetaSoundSource::GetReferencedAssetClassKeys

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 266 · function

```
const TSet<FString> & UMetaSoundSource::GetReferencedAssetClassKeys() const
```

Границы Ctags · строки 266–269

```
268 Возвращает ReferencedAssetClassKeys
```

<a id="sym-681859"></a>

## UMetaSoundSource::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 270 · prototype

```
UE_API TArray<FMetasoundAssetBase * > UMetaSoundSource::GetReferencedAssets() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680949)

<a id="sym-681860"></a>

## UMetaSoundSource::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 274 · prototype

```
UE_API void UMetaSoundSource::OnAsyncReferencedAssetsLoaded(const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

[Разбор связанной реализации](symbols-0681.md#sym-680950)

<a id="sym-681861"></a>

## UMetaSoundSource::BeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 277 · prototype

```
UE_API void UMetaSoundSource::BeginDestroy()
```

[Разбор связанной реализации](symbols-0681.md#sym-680939)

<a id="sym-681862"></a>

## UMetaSoundSource::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 278 · prototype

```
UE_API void UMetaSoundSource::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0681.md#sym-680940)

<a id="sym-681863"></a>

## UMetaSoundSource::Serialize

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 279 · prototype

```
UE_API void UMetaSoundSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0681.md#sym-680941)

<a id="sym-681864"></a>

## UMetaSoundSource::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 280 · prototype

```
UE_API void UMetaSoundSource::PostLoad()
```

[Разбор связанной реализации](symbols-0681.md#sym-680955)

<a id="sym-681865"></a>

## UMetaSoundSource::PostLoadQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 282 · prototype

```
UE_API void UMetaSoundSource::PostLoadQualitySettings()
```

[Разбор связанной реализации](symbols-0681.md#sym-680956)

<a id="sym-681866"></a>

## UMetaSoundSource::ConformObjectToDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 284 · prototype

```
UE_API bool UMetaSoundSource::ConformObjectToDocument()
```

[Разбор связанной реализации](symbols-0681.md#sym-680937)

<a id="sym-681867"></a>

## UMetaSoundSource::GetAssetRegistryTags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 286 · prototype

```
UE_API void UMetaSoundSource::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680968)

<a id="sym-681868"></a>

## UMetaSoundSource::GetAssetPathChecked

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 288 · prototype

```
UE_API FTopLevelAssetPath UMetaSoundSource::GetAssetPathChecked() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680938)

<a id="sym-681869"></a>

## UMetaSoundSource::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 290 · function

```
UObject * UMetaSoundSource::GetOwningAsset()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 290–293

```
292 Возвращает this
```

<a id="sym-681870"></a>

## UMetaSoundSource::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 295 · function

```
const UObject * UMetaSoundSource::GetOwningAsset() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 295–298

```
297 Возвращает this
```

<a id="sym-681871"></a>

## UMetaSoundSource::InitParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 299 · prototype

```
UE_API void UMetaSoundSource::InitParameters(TArray<FAudioParameter> & ParametersToInit,FName InFeatureName)
```

[Разбор связанной реализации](symbols-0681.md#sym-680962)

<a id="sym-681872"></a>

## UMetaSoundSource::InitResources

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 301 · prototype

```
UE_API void UMetaSoundSource::InitResources()
```

[Разбор связанной реализации](symbols-0681.md#sym-680963)

<a id="sym-681873"></a>

## UMetaSoundSource::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 303 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> UMetaSoundSource::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0681.md#sym-680965)

<a id="sym-681874"></a>

## UMetaSoundSource::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 306 · prototype

```
UE_API void UMetaSoundSource::UpdateAndRegisterForExecution(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

[Разбор связанной реализации](symbols-0681.md#sym-680966)

<a id="sym-681875"></a>

## UMetaSoundSource::IsPlayable

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 308 · prototype

```
UE_API bool UMetaSoundSource::IsPlayable() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680967)

<a id="sym-681876"></a>

## UMetaSoundSource::GetDuration

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 309 · prototype

```
UE_API float UMetaSoundSource::GetDuration() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680969)

<a id="sym-681877"></a>

## UMetaSoundSource::ImplementsParameterInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 310 · prototype

```
UE_API bool UMetaSoundSource::ImplementsParameterInterface(Audio::FParameterInterfacePtr InInterface) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680972)

<a id="sym-681878"></a>

## UMetaSoundSource::CreateSoundGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 311 · prototype

```
UE_API ISoundGeneratorPtr UMetaSoundSource::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams,TArray<FAudioParameter> && InDefaultParameters)
```

[Разбор связанной реализации](symbols-0681.md#sym-680974)

<a id="sym-681879"></a>

## UMetaSoundSource::OnEndGenerate

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 312 · prototype

```
UE_API void UMetaSoundSource::OnEndGenerate(ISoundGeneratorPtr Generator)
```

[Разбор связанной реализации](symbols-0681.md#sym-680975)

<a id="sym-681880"></a>

## UMetaSoundSource::CreateParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 313 · prototype

```
UE_API TSharedPtr<Audio::IParameterTransmitter> UMetaSoundSource::CreateParameterTransmitter(Audio::FParameterTransmitterInitParams && InParams) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680985)

<a id="sym-681881"></a>

## UMetaSoundSource::IsParameterValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 314 · prototype

```
UE_API bool UMetaSoundSource::IsParameterValid(const FAudioParameter & InParameter) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680980)

<a id="sym-681882"></a>

## UMetaSoundSource::IsLooping

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 315 · prototype

```
UE_API bool UMetaSoundSource::IsLooping() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680983)

<a id="sym-681883"></a>

## UMetaSoundSource::IsOneShot

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 316 · prototype

```
UE_API bool UMetaSoundSource::IsOneShot() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680984)

<a id="sym-681884"></a>

## UMetaSoundSource::EnableSubmixSendsOnPreview

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 317 · function

```
bool UMetaSoundSource::EnableSubmixSendsOnPreview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–317

```
317 Возвращает true
```

<a id="sym-681885"></a>

## UMetaSoundSource::GetGeneratorForAudioComponent

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 326 · prototype

```
UE_API TWeakPtr<Metasound::FMetasoundGenerator> UMetaSoundSource::GetGeneratorForAudioComponent(uint64 ComponentId) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680995)

Комментарий исходника

```
Attempt to get a generator for a given AudioComponentID.
You should only pass a valid AudioComponentID.
If the ID is set to INDEX_NONE, e.g. from using FAudioDevice::PlaySoundAtLocation, use GetGeneratorForInstanceID instead.
@param ComponentId The ID of the AudioComponent you want the generator from.
@return A generator if it exists. A null weak pointer otherwise.
```

<a id="sym-681886"></a>

## UMetaSoundSource::GetGeneratorForInstanceID

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 334 · prototype

```
UE_API TWeakPtr<Metasound::FMetasoundGenerator> UMetaSoundSource::GetGeneratorForInstanceID(uint64 InstanceId) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680997)

Комментарий исходника

```
Attempt to get a generator for a given InstanceID.
Use Audio::GetTransmitterID to construct an appropriate InstanceID.
@param InstanceId The hash of the ComponentID, WaveInstanceHash and the ActiveSound Play Order
@return A generator if it exists. A null weak pointer otherwise.
```

<a id="sym-681887"></a>

## UMetaSoundSource::IsDynamic

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 335 · prototype

```
UE_API bool UMetaSoundSource::IsDynamic() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680999)

<a id="sym-681888"></a>

## UMetaSoundSource::GetOperatorSettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 345 · prototype

```
UE_API Metasound::FOperatorSettings UMetaSoundSource::GetOperatorSettings(Metasound::FSampleRate InDeviceSampleRate) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680987)

<a id="sym-681889"></a>

## UMetaSoundSource::GetConstDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 347 · prototype

```
UE_API const FMetasoundFrontendDocument & UMetaSoundSource::GetConstDocument() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680927)

<a id="sym-681890"></a>

## UMetaSoundSource::IsActivelyBuilding

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 348 · prototype

```
UE_API bool UMetaSoundSource::IsActivelyBuilding() const
```

[Разбор связанной реализации](symbols-0682.md#sym-681001)

<a id="sym-681891"></a>

## UMetaSoundSource::GetBaseMetaSoundUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 350 · prototype

```
UE_API const UClass & UMetaSoundSource::GetBaseMetaSoundUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680924)

<a id="sym-681892"></a>

## UMetaSoundSource::GetBuilderUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 351 · prototype

```
UE_API const UClass & UMetaSoundSource::GetBuilderUClass() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680925)

<a id="sym-681893"></a>

## UMetaSoundSource::GetDefaultAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 352 · prototype

```
UE_API EMetasoundFrontendClassAccessFlags UMetaSoundSource::GetDefaultAccessFlags() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680926)

<a id="sym-681894"></a>

## UMetaSoundSource::GatherVerseParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 355 · prototype

```
PRAGMA_DISABLE_INTERNAL_WARNINGS UE_INTERNAL UE_API TArray<FRuntimeInput> UMetaSoundSource::GatherVerseParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-681895"></a>

## UMetaSoundSource::GetDocumentAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 362 · prototype

```
UE_API Metasound::Frontend::FDocumentAccessPtr UMetaSoundSource::GetDocumentAccessPtr(bool bReloadBuilder=true)
```

[Разбор связанной реализации](symbols-0681.md#sym-680970)

<a id="sym-681896"></a>

## UMetaSoundSource::GetDocumentConstAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 363 · prototype

```
UE_API Metasound::Frontend::FConstDocumentAccessPtr UMetaSoundSource::GetDocumentConstAccessPtr() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680971)

<a id="sym-681897"></a>

## UMetaSoundSource::GetAllDefaultParameters

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 366 · prototype

```
UE_API bool UMetaSoundSource::GetAllDefaultParameters(TArray<FAudioParameter> & OutParameters) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680977)

Комментарий исходника

```
Gets all the default parameters for this Asset.
```

<a id="sym-681898"></a>

## UMetaSoundSource::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 369 · prototype

```
UE_API void UMetaSoundSource::SetReferencedAssets(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

[Разбор связанной реализации](symbols-0681.md#sym-680948)

<a id="sym-681899"></a>

## UMetaSoundSource::GetDocument

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 373 · function

```
FMetasoundFrontendDocument & UMetaSoundSource::GetDocument()
```

Границы Ctags · строки 373–376

```
375 Возвращает RootMetasoundDocument
```

<a id="sym-681900"></a>

## UMetaSoundSource::OnBeginActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 378 · prototype

```
UE_API void UMetaSoundSource::OnBeginActiveBuilder()
```

[Разбор связанной реализации](symbols-0682.md#sym-681002)

<a id="sym-681901"></a>

## UMetaSoundSource::OnFinishActiveBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 379 · prototype

```
UE_API void UMetaSoundSource::OnFinishActiveBuilder()
```

[Разбор связанной реализации](symbols-0682.md#sym-681003)

<a id="sym-681902"></a>

## UMetaSoundSource::InitParametersInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 382 · prototype

```
PRAGMA_DISABLE_INTERNAL_WARNINGS UE_API void UMetaSoundSource::InitParametersInternal(const Metasound::TSortedVertexNameMap<FRuntimeInput> & InputMap,TArray<FAudioParameter> & ParametersToInit,FName InFeatureName) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1037](symbols-0681.md#sym-680962)

<a id="sym-681903"></a>

## UMetaSoundSource::IsParameterValidInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 384 · prototype

```
PRAGMA_ENABLE_INTERNAL_WARNINGS UE_API bool UMetaSoundSource::IsParameterValidInternal(const FAudioParameter & InParameter,const FName & InTypeName,Metasound::Frontend::IDataTypeRegistry & InDataTypeRegistry) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1580](symbols-0681.md#sym-680980)

<a id="sym-681904"></a>

## UMetaSoundSource::GetParameterRouter

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 386 · prototype

```
UE_API Metasound::SourcePrivate::FParameterRouter & UMetaSoundSource::GetParameterRouter()
```

[Разбор связанной реализации](symbols-0681.md#sym-681000)

<a id="sym-681905"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 389 · prototype

```
UE_API Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment(const FSoundGeneratorInitParams & InParams) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680989)

<a id="sym-681906"></a>

## UMetaSoundSource::GetOutputAudioChannelOrder

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 390 · prototype

```
UE_API const TArray<Metasound::FVertexName> & UMetaSoundSource::GetOutputAudioChannelOrder() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680991)

<a id="sym-681907"></a>

## UMetaSoundSource::CalculateAutoSourceFormat

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 400 · prototype

```
UE_INTERNAL UE_API TSharedPtr<const Audio::FChannelTypeFamily> UMetaSoundSource::CalculateAutoSourceFormat(const TArray<FAudioParameter> & InParams) const
```

Реализация для этой записи пока не установлена.

<a id="sym-681908"></a>

## UMetaSoundSource::ResolveSourceFormatAndNumChannels

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 417 · prototype

```
UE_INTERNAL UE_API FResolvedSourceFormat UMetaSoundSource::ResolveSourceFormatAndNumChannels(const FSoundGeneratorInitParams & InParams,const TArray<FAudioParameter> & InDefaultParameters,Metasound::FMetasoundEnvironment & InOutEnvironment)
```

Реализация для этой записи пока не установлена.

<a id="sym-681909"></a>

## UMetaSoundSource::FindFirstNoninflatableSource

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 429 · prototype

```
UE_INTERNAL UE_API const UMetaSoundSource & UMetaSoundSource::FindFirstNoninflatableSource(Metasound::FMetasoundEnvironment & InOutEnvironment,TFunctionRef<void (const UMetaSoundSource &)> OnTraversal) const
```

Реализация для этой записи пока не установлена.

<a id="sym-681910"></a>

## UMetaSoundSource::FindFirstNoninflatableSourceInternal

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 432 · prototype

```
UE_API const UMetaSoundSource & UMetaSoundSource::FindFirstNoninflatableSourceInternal(TArray<FGuid> & OutHierarchy,TFunctionRef<void (const UMetaSoundSource &)> OnTraversal) const
```

[Разбор связанной реализации](symbols-0682.md#sym-681013)

<a id="sym-681911"></a>

## UMetaSoundSource::FindFirstNoninflatableGraph

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 433 · prototype

```
UE_API TSharedPtr<const Metasound::IGraph> UMetaSoundSource::FindFirstNoninflatableGraph(UMetaSoundSource::FAudioParameterCollector & InOutParameterCollector,Metasound::FMetasoundEnvironment & InOutEnvironment) const
```

[Разбор связанной реализации](symbols-0682.md#sym-681014)

<a id="sym-681912"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 435 · prototype

```
UE_API Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment() const
```

[Разбор связанной реализации](symbols-0681.md#sym-680988)

<a id="sym-681913"></a>

## UMetaSoundSource::CreateEnvironment

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 436 · prototype

```
UE_API Metasound::FMetasoundEnvironment UMetaSoundSource::CreateEnvironment(const Audio::FParameterTransmitterInitParams & InParams) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680990)

<a id="sym-681914"></a>

## UMetaSoundSource::TrackGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 440 · prototype

```
UE_API void UMetaSoundSource::TrackGenerator(Metasound::FGeneratorInstanceInfo && GeneratorInfo)
```

[Разбор связанной реализации](symbols-0681.md#sym-680992)

<a id="sym-681915"></a>

## UMetaSoundSource::ForgetGenerator

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 442 · prototype

```
UE_API void UMetaSoundSource::ForgetGenerator(ISoundGeneratorPtr Generator)
```

[Разбор связанной реализации](symbols-0681.md#sym-680993)

<a id="sym-681916"></a>

## UMetaSoundSource::CreateRuntimeInput

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 445 · prototype

```
PRAGMA_DISABLE_INTERNAL_WARNINGS UE_API FRuntimeInput UMetaSoundSource::CreateRuntimeInput(const Metasound::Frontend::IDataTypeRegistry & Registry,const FMetasoundFrontendClassInput & Input,bool bCreateUObjectProxies,TArrayView<const FGuid> InPageOrder)
```

Реализация для этой записи пока не установлена.

<a id="sym-681917"></a>

## UMetaSoundSource::CreateRuntimeInputMap

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 446 · prototype

```
UE_API Metasound::TSortedVertexNameMap<FRuntimeInput> UMetaSoundSource::CreateRuntimeInputMap(bool bCreateUObjectProxies,TArrayView<const FGuid> InPageOrder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-681918"></a>

## UMetaSoundSource::CacheRuntimeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 448 · prototype

```
PRAGMA_ENABLE_INTERNAL_WARNINGS UE_API void UMetaSoundSource::CacheRuntimeInputData(TArrayView<const FGuid> InPageOrder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1130](symbols-0681.md#sym-680966)

<a id="sym-681919"></a>

## UMetaSoundSource::InvalidateCachedRuntimeInputData

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 449 · prototype

```
UE_API void UMetaSoundSource::InvalidateCachedRuntimeInputData()
```

[Разбор связанной реализации](symbols-0682.md#sym-681011)

<a id="sym-681920"></a>

## UMetaSoundSource::SetDynamicGeneratorEnabled

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 461 · prototype

```
UE_API TSharedPtr<Metasound::DynamicGraph::FDynamicOperatorTransactor> UMetaSoundSource::SetDynamicGeneratorEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0682.md#sym-681004)

Комментарий исходника

```
Enable/disable dynamic generator.

Once a dynamic generator is enabled, all changes to the MetaSound should be applied to the
FDynamicOperatorTransactor in order to keep parity between the document and active graph.

Note: Disabling the dynamic generator will sever the communication between any active generators
even if the dynamic generator is re-enabled during the lifetime of the active generators
```

<a id="sym-681921"></a>

## UMetaSoundSource::GetDynamicGeneratorTransactor

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 468 · prototype

```
UE_API TSharedPtr<Metasound::DynamicGraph::FDynamicOperatorTransactor> UMetaSoundSource::GetDynamicGeneratorTransactor() const
```

[Разбор связанной реализации](symbols-0682.md#sym-681005)

Комментарий исходника

```
Get dynamic transactor

If dynamic generators are enabled, this will return a valid pointer to a dynamic transactor.
Changes to this transactor will be forwarded to any active Dynamic MetaSound Generators.
```

<a id="sym-681922"></a>

## UMetaSoundSource::GetQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 484 · prototype

```
UE_API bool UMetaSoundSource::GetQualitySettings(const FName InPlatformName,Metasound::SourcePrivate::FCookedQualitySettings & OutQualitySettings) const
```

[Разбор связанной реализации](symbols-0681.md#sym-680942)

Комментарий исходника

```
Quality settings.
```

<a id="sym-681923"></a>

## UMetaSoundSource::ResolveQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 485 · prototype

```
UE_API void UMetaSoundSource::ResolveQualitySettings(const UMetaSoundSettings * Settings)
```

[Разбор связанной реализации](symbols-0681.md#sym-680959)

<a id="sym-681924"></a>

## UMetaSoundSource::SerializeCookedQualitySettings

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundSource.h, строка 486 · prototype

```
UE_API void UMetaSoundSource::SerializeCookedQualitySettings(const FName PlatformName,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0681.md#sym-680944)

<a id="sym-681925"></a>

## Metasound::IMetasoundUObjectRegistryEntry::~IMetasoundUObjectRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 29 · prototype

```
Metasound::IMetasoundUObjectRegistryEntry::~IMetasoundUObjectRegistryEntry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681926"></a>

## Metasound::IMetasoundUObjectRegistryEntry::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 32 · function

```
const FMetasoundFrontendVersion & Metasound::IMetasoundUObjectRegistryEntry::GetInterfaceVersion() const
```

Границы Ctags · строки 32–36

```
34 Объявляет — static const FMetasoundFrontendVersion InterfaceVersion;
35 Возвращает InterfaceVersion
```

<a id="sym-681927"></a>

## Metasound::IMetasoundUObjectRegistryEntry::GetUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 39 · prototype

```
UClass * Metasound::IMetasoundUObjectRegistryEntry::GetUClass() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681928"></a>

## Metasound::IMetasoundUObjectRegistryEntry::IsChildClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 42 · prototype

```
bool Metasound::IMetasoundUObjectRegistryEntry::IsChildClass(const UObject * InObject) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681929"></a>

## Metasound::IMetasoundUObjectRegistryEntry::IsChildClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 45 · prototype

```
bool Metasound::IMetasoundUObjectRegistryEntry::IsChildClass(const UClass * InClass) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681930"></a>

## Metasound::IMetasoundUObjectRegistryEntry::IsAssetType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 48 · prototype

```
bool Metasound::IMetasoundUObjectRegistryEntry::IsAssetType() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681931"></a>

## Metasound::IMetasoundUObjectRegistryEntry::Cast

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 51 · prototype

```
FMetasoundAssetBase * Metasound::IMetasoundUObjectRegistryEntry::Cast(UObject * InObject) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681932"></a>

## Metasound::IMetasoundUObjectRegistryEntry::Cast

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 54 · prototype

```
const FMetasoundAssetBase * Metasound::IMetasoundUObjectRegistryEntry::Cast(const UObject * InObject) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681933"></a>

## Metasound::IMetasoundUObjectRegistryEntry::NewObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 58 · function

```
UObject * Metasound::IMetasoundUObjectRegistryEntry::NewObject(UPackage * InPackage,const FName & InName) const
```

AST · строки 58–62

```
60 Вызывает checkNoEntry()
61 Возвращает nullptr
```

<a id="sym-681934"></a>

## Metasound::IMetasoundUObjectRegistryEntry::IMetasoundUObjectRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 65 · prototype

```
Metasound::IMetasoundUObjectRegistryEntry::IMetasoundUObjectRegistryEntry()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681935"></a>

## Metasound::TMetasoundUObjectRegistryEntry::TMetasoundUObjectRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 85 · prototype

```
Metasound::TMetasoundUObjectRegistryEntry::TMetasoundUObjectRegistryEntry()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681936"></a>

## Metasound::TMetasoundUObjectRegistryEntry::~TMetasoundUObjectRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 86 · prototype

```
Metasound::TMetasoundUObjectRegistryEntry::~TMetasoundUObjectRegistryEntry()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681937"></a>

## Metasound::TMetasoundUObjectRegistryEntry::GetUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 88 · function

```
UClass * Metasound::TMetasoundUObjectRegistryEntry::GetUClass() const
```

Возвращает результат UClassType::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает UClassType::StaticClass()
```

<a id="sym-681938"></a>

## Metasound::TMetasoundUObjectRegistryEntry::IsChildClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 93 · function

```
bool Metasound::TMetasoundUObjectRegistryEntry::IsChildClass(const UObject * InObject) const
```

AST · строки 93–100

```
95 Если (nullptr != InObject)
97   Возвращает InObject->IsA(UClassType::StaticClass())
99 Возвращает false
```

<a id="sym-681939"></a>

## Metasound::TMetasoundUObjectRegistryEntry::IsChildClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 102 · function

```
bool Metasound::TMetasoundUObjectRegistryEntry::IsChildClass(const UClass * InClass) const
```

AST · строки 102–109

```
104 Если (nullptr != InClass)
106   Возвращает InClass->IsChildOf(UClassType::StaticClass())
108 Возвращает false
```

<a id="sym-681940"></a>

## Metasound::TMetasoundUObjectRegistryEntry::IsAssetType

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 111 · function

```
bool Metasound::TMetasoundUObjectRegistryEntry::IsAssetType() const
```

AST · строки 111–114

```
113 Возвращает std::is_base_of<FMetasoundAssetBase, UClassType>::value
```

<a id="sym-681941"></a>

## Metasound::TMetasoundUObjectRegistryEntry::Cast

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 116 · function

```
FMetasoundAssetBase * Metasound::TMetasoundUObjectRegistryEntry::Cast(UObject * InObject) const
```

AST · строки 116–131

```
118 Если (!std::is_base_of<FMetasoundAssetBase, UClassType>::value)
120   Возвращает nullptr
122 Иначе
124   Если (InObject)
126     Возвращает static_cast<FMetasoundAssetBase*>(CastChecked<UClassType>(InObject))
129   Возвращает nullptr
```

<a id="sym-681942"></a>

## Metasound::TMetasoundUObjectRegistryEntry::Cast

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 133 · function

```
const FMetasoundAssetBase * Metasound::TMetasoundUObjectRegistryEntry::Cast(const UObject * InObject) const
```

AST · строки 133–148

```
135 Если (!std::is_base_of<FMetasoundAssetBase, UClassType>::value)
137   Возвращает nullptr
139 Иначе
141   Если (InObject)
143     Возвращает static_cast<const FMetasoundAssetBase*>(CastChecked<const UClassType>(InObject))
146   Возвращает nullptr
```

<a id="sym-681943"></a>

## Metasound::IMetasoundUObjectRegistry::~IMetasoundUObjectRegistry

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 160 · prototype

```
Metasound::IMetasoundUObjectRegistry::~IMetasoundUObjectRegistry()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681944"></a>

## Metasound::IMetasoundUObjectRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 163 · prototype

```
UE_API IMetasoundUObjectRegistry & Metasound::IMetasoundUObjectRegistry::Get()
```

[Разбор связанной реализации](symbols-0682.md#sym-681028)

Комментарий исходника

```
Return static singleton instance of the registry.
```

<a id="sym-681945"></a>

## Metasound::IMetasoundUObjectRegistry::RegisterUClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 166 · prototype

```
void Metasound::IMetasoundUObjectRegistry::RegisterUClass(TUniquePtr<IMetasoundUObjectRegistryEntry> && InEntry)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681946"></a>

## Metasound::IMetasoundUObjectRegistry::RegisterUClassInterface

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 169 · function

```
void Metasound::IMetasoundUObjectRegistry::RegisterUClassInterface(TUniquePtr<IMetasoundUObjectRegistryEntry> && InEntry)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-681947"></a>

## Metasound::IMetasoundUObjectRegistry::FindInterfaceEntriesByName

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 172 · function

```
TArray<const IMetasoundUObjectRegistryEntry * > Metasound::IMetasoundUObjectRegistry::FindInterfaceEntriesByName(FName InName) const
```

AST · строки 172–172

```
172 Возвращает { }
```

<a id="sym-681948"></a>

## Metasound::IMetasoundUObjectRegistry::FindSupportedInterfaceClasses

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 175 · function

```
TArray<UClass * > Metasound::IMetasoundUObjectRegistry::FindSupportedInterfaceClasses(const FMetasoundFrontendVersion & InInterfaceVersion) const
```

AST · строки 175–175

```
175 Возвращает { }
```

<a id="sym-681949"></a>

## Metasound::IMetasoundUObjectRegistry::NewObject

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 187 · function

```
UObject * Metasound::IMetasoundUObjectRegistry::NewObject(UClass * InClass,const FMetasoundFrontendDocument & InDocument,const FString & InPath) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–187

```
187 Возвращает nullptr
```

<a id="sym-681950"></a>

## Metasound::IMetasoundUObjectRegistry::IterateRegisteredUClasses

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 190 · prototype

```
void Metasound::IMetasoundUObjectRegistry::IterateRegisteredUClasses(TFunctionRef<void (UClass &)> InFunc,bool bAssetTypesOnly=true) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681951"></a>

## Metasound::IMetasoundUObjectRegistry::IsRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 193 · prototype

```
bool Metasound::IMetasoundUObjectRegistry::IsRegisteredClass(UObject * InObject) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681952"></a>

## Metasound::IMetasoundUObjectRegistry::IsRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 196 · prototype

```
bool Metasound::IMetasoundUObjectRegistry::IsRegisteredClass(const UClass & InClass) const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681953"></a>

## Metasound::IMetasoundUObjectRegistry::GetObjectAsAssetBase

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 201 · prototype

```
FMetasoundAssetBase * Metasound::IMetasoundUObjectRegistry::GetObjectAsAssetBase(UObject * InObject) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681954"></a>

## Metasound::IMetasoundUObjectRegistry::GetObjectAsAssetBase

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundUObjectRegistry.h, строка 206 · prototype

```
const FMetasoundAssetBase * Metasound::IMetasoundUObjectRegistry::GetObjectAsAssetBase(const UObject * InObject) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-681955"></a>

## Metasound::FWaveAsset::FWaveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 35 · prototype

```
Metasound::FWaveAsset::FWaveAsset()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681956"></a>

## Metasound::FWaveAsset::FWaveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 36 · prototype

```
Metasound::FWaveAsset::FWaveAsset(const FWaveAsset &)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-681957"></a>

## Metasound::FWaveAsset::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 37 · prototype

```
FWaveAsset & Metasound::FWaveAsset::operator =(const FWaveAsset & Other)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-681958"></a>

## Metasound::FWaveAsset::FWaveAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 39 · prototype

```
UE_API Metasound::FWaveAsset::FWaveAsset(const TSharedPtr<const Audio::IProxyData> & InInitData)
```

[Разбор связанной реализации](symbols-0682.md#sym-681029)

<a id="sym-681959"></a>

## Metasound::FWaveAsset::IsSoundWaveValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 41 · prototype

```
UE_API bool Metasound::FWaveAsset::IsSoundWaveValid() const
```

[Разбор связанной реализации](symbols-0682.md#sym-681031)

<a id="sym-681960"></a>

## Metasound::FWaveAsset::GetSoundWaveProxy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 44 · function

```
const FSoundWaveProxyPtr & Metasound::FWaveAsset::GetSoundWaveProxy() const
```

Границы Ctags · строки 44–47

```
46 Возвращает SoundWaveProxy
```

<a id="sym-681961"></a>

## Metasound::FWaveAsset::GetWaveProxy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 49 · function

```
const TSharedPtr<const FSoundWaveProxy> Metasound::FWaveAsset::GetWaveProxy() const
```

AST · строки 49–52

```
51 Возвращает SoundWaveProxy
```

<a id="sym-681962"></a>

## Metasound::FWaveAsset::operator ->

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 54 · function

```
const FSoundWaveProxy * Metasound::FWaveAsset::operator ->() const
```

Возвращает результат SoundWaveProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает SoundWaveProxy.Get()
```

<a id="sym-681963"></a>

## Metasound::FWaveAsset::operator ->

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 60 · function

```
FSoundWaveProxy * Metasound::FWaveAsset::operator ->()
```

Возвращает результат SoundWaveProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает SoundWaveProxy.Get()
```

<a id="sym-681964"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWave.h, строка 65 · function

```
uint32 Metasound::GetTypeHash(const Metasound::FWaveAsset & InWaveAsset)
```

AST · строки 65–74

```
67 Если (InWaveAsset.IsSoundWaveValid())
69   Объявляет — const TSharedPtr<const FSoundWaveProxy> Proxy = InWaveAsset.GetWaveProxy();
70   Вызывает check(Proxy)
71   Возвращает GetTypeHash(*Proxy)
73 Возвращает INDEX_NONE
```

<a id="sym-681965"></a>

## Metasound::FWaveTableBankAsset::FWaveTableBankAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 27 · function

```
Metasound::FWaveTableBankAsset::FWaveTableBankAsset()
```

AST · строки 27–30

```
28 Инициализирует — : Proxy(nullptr)
29 Пустое тело функции.
```

<a id="sym-681966"></a>

## Metasound::FWaveTableBankAsset::FWaveTableBankAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 32 · function

```
Metasound::FWaveTableBankAsset::FWaveTableBankAsset(const FWaveTableBankAsset & InOther)
```

AST · строки 32–35

```
33 Инициализирует — : Proxy(InOther.Proxy)
34 Пустое тело функции.
```

<a id="sym-681967"></a>

## Metasound::FWaveTableBankAsset::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 37 · function

```
FWaveTableBankAsset & Metasound::FWaveTableBankAsset::operator =(const FWaveTableBankAsset & InOther)
```

Границы Ctags · строки 37–41

```
39 Записывает в Proxy значение InOther.Proxy
40 Возвращает *this
```

<a id="sym-681968"></a>

## Metasound::FWaveTableBankAsset::operator =

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 43 · function

```
FWaveTableBankAsset & Metasound::FWaveTableBankAsset::operator =(FWaveTableBankAsset && InOther)
```

Границы Ctags · строки 43–47

```
45 Записывает в Proxy значение MoveTemp(InOther.Proxy)
46 Возвращает *this
```

<a id="sym-681969"></a>

## Metasound::FWaveTableBankAsset::FWaveTableBankAsset

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 49 · function

```
Metasound::FWaveTableBankAsset::FWaveTableBankAsset(const TSharedPtr<Audio::IProxyData> & InInitData)
```

AST · строки 49–58

```
51 Если (InInitData.IsValid())
53   Если (InInitData->CheckTypeCast<FWaveTableBankAssetProxy>())
55     Записывает в Proxy значение MakeShared<FWaveTableBankAssetProxy, ESPMode::ThreadSafe>(InInitData->GetAs<FWaveTableBankAssetProxy>())
```

<a id="sym-681970"></a>

## Metasound::FWaveTableBankAsset::IsValid

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 60 · function

```
bool Metasound::FWaveTableBankAsset::IsValid() const
```

Возвращает результат Proxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Proxy.IsValid()
```

<a id="sym-681971"></a>

## Metasound::FWaveTableBankAsset::GetProxy

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 65 · function

```
const FWaveTableBankAssetProxyPtr & Metasound::FWaveTableBankAsset::GetProxy() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Proxy
```

<a id="sym-681972"></a>

## Metasound::FWaveTableBankAsset::operator ->

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 70 · function

```
const FWaveTableBankAssetProxy * Metasound::FWaveTableBankAsset::operator ->() const
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Proxy.Get()
```

<a id="sym-681973"></a>

## Metasound::FWaveTableBankAsset::operator ->

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 75 · function

```
FWaveTableBankAssetProxy * Metasound::FWaveTableBankAsset::operator ->()
```

Возвращает результат Proxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает Proxy.Get()
```

<a id="sym-681974"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundEngine/Public/MetasoundWaveTable.h, строка 80 · function

```
uint32 Metasound::GetTypeHash(const Metasound::FWaveTableBankAsset & InWaveTableBankAsset)
```

AST · строки 80–87

```
82 Если (InWaveTableBankAsset.IsValid())
84   Возвращает GetTypeHash(*InWaveTableBankAsset.GetProxy())
86 Возвращает INDEX_NONE
```

<a id="sym-681975"></a>

## Metasound::Test::Nodes::Compressor::FMetasoundCompressorNodeBasicTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/CompressorNodeTests.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundCompressorNodeBasicTest,"Audio.Metasound.Nodes.Compressor.Basic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::Nodes::Compressor::FMetasoundCompressorNodeBasicTest::RunTest(const FString &)
```

AST · строки 16–118

```
19 Объявляет — TUniquePtr<FMetasoundGenerator> Generator;
21 Объявляет — FNodeTestGraphBuilder Builder;
23 Объявляет — const Frontend::FNodeHandle SineOscillator = Builder.AddNode({ StandardNodes::Namespace, TEXT("Sine"), StandardNodes::AudioVariant }, 1);
24 Объявляет — const Frontend::FNodeHandle Compressor = Builder.AddNode({ StandardNodes::Namespace, TEXT("Compressor"), StandardNodes::AudioVariant }, 1);
25 Вызывает FNodeTestGraphBuilder::ConnectNodes(SineOscillator, "Audio", Compressor, "Audio")
28 Вызывает Builder.AddAndConnectDataReferenceInput(Compressor, "Bypass", GetMetasoundDataTypeName<bool>())
30 Вызывает Builder.AddAndConnectDataReferenceOutput(Compressor, "Gain Envelope", GetMetasoundDataTypeName<FAudioBuffer>())
31 Вызывает Builder.AddAndConnectDataReferenceOutput(Compressor, "Audio", GetMetasoundDataTypeName<FAudioBuffer>())
33 Записывает в Generator значение Builder.BuildGenerator()
35 Вызывает UTEST_NOT_NULL("Created generator", Generator.Get())
38 Объявляет — TOptional<TDataReadReference<FAudioBuffer>> OutputEnvelope = Generator->GetOutputReadReference<FAudioBuffer>("Gain Envelope");
39 Вызывает UTEST_TRUE("Got float envelope output", OutputEnvelope.IsSet())
40 Объявляет — TOptional<TDataReadReference<FAudioBuffer>> OutputAudio = Generator->GetOutputReadReference<FAudioBuffer>("Audio");
41 Вызывает UTEST_TRUE("Got audio envelope output", OutputAudio.IsSet())
44 Объявляет — const int32 BlockSize = Generator->OperatorSettings.GetNumFramesPerBlock();
45 Объявляет — FAudioBuffer TestBufferBypassed{ BlockSize };
46 Объявляет — FAudioBuffer TestBufferWithCompression{ BlockSize };
49 Вызывает Generator->SetInputValue("Threshold dB", -10.0f)
52 Вызывает Generator->SetInputValue("Bypass", true)
55 Вызывает Generator->OnGenerateAudio(TestBufferBypassed.GetData(), TestBufferBypassed.Num())
59 Вызывает UTEST_EQUAL ("Output Envelope outputs 0 if bypassed", (*OutputEnvelope)->GetData()[0], 0.0f)
60 Объявляет — bool HadNonZeroEnvelope = false;
61 Цикл — for (int32 i = 0; i < BlockSize; ++i)
63   Объявляет — const float Value = (*OutputEnvelope)->GetData()[i];
64   Если (Value != 0.0f)
66     Записывает в HadNonZeroEnvelope значение true
67     Выходит из ближайшего цикла или switch — break;
70 Вызывает UTEST_FALSE("Output Envelope should output 0 if bypassed", HadNonZeroEnvelope)
74 Вызывает Generator->SetInputValue("Bypass", false)
77 Объявляет — constexpr int32 NumBlocksToRender = 4;
78 Цикл — for (int32 i = 0; i < NumBlocksToRender; ++i)
80   Вызывает Generator->OnGenerateAudio(TestBufferWithCompression.GetData(), TestBufferWithCompression.Num())
85 Вызывает UTEST_TRUE("Output Envelope should have non-zero values if enabled", (*OutputEnvelope)->GetData()[0] != 0.0f)
86 Объявляет — bool HadNonZeroEnvelope = true;
87 Цикл — for (int32 i = 0; i < BlockSize; ++i)
89   Объявляет — const float Value = (*OutputEnvelope)->GetData()[i];
90   Если (Value == 0.0f)
92     Записывает в HadNonZeroEnvelope значение false
93     Выходит из ближайшего цикла или switch — break;
96 Вызывает UTEST_TRUE("Output Envelope should have non-zero values if enabled", HadNonZeroEnvelope)
101 Объявляет — bool BuffersContainDifferentOutputs = false;
102 Цикл — for (int32 i = 0; i < BlockSize; ++i)
104   Объявляет — const float ByPassedValue = TestBufferBypassed.GetData()[i];
105   Объявляет — const float CompressedValue = TestBufferWithCompression.GetData()[i];
106   Если (ByPassedValue != CompressedValue)
108     Записывает в BuffersContainDifferentOutputs значение true
109     Выходит из ближайшего цикла или switch — break;
114 Вызывает UTEST_TRUE("Output audio buffer with compression enabled and bypassed should produce different values", BuffersContainDifferentOutputs)
117 Возвращает true
```

<a id="sym-681976"></a>

## Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::FMockEmptyWaveContainerProxy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 38 · function

```
Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::FMockEmptyWaveContainerProxy()
```

AST · строки 38–41

```
39 Инициализирует — : Audio::IProxyData(TEXT("FMockEmptyWaveContainerProxy"))
40 Пустое тело функции.
```

<a id="sym-681977"></a>

## Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::QueryInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 43 · function

```
void * Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::QueryInterface(const FName InterfaceId)
```

AST · строки 43–50

```
45 Если (InterfaceId == Audio::ISoundWaveContainer::GetInterfaceId())
47   Возвращает static_cast<Audio::ISoundWaveContainer*>(this)
49 Возвращает Audio::IProxyData::QueryInterface(InterfaceId)
```

<a id="sym-681978"></a>

## Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::GetContainedWaveProxies

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 52 · function

```
TArray<FSoundWaveProxyPtr> Metasound::Test::AutoFormat::FMockEmptyWaveContainerProxy::GetContainedWaveProxies() const
```

AST · строки 52–55

```
54 Возвращает {}
```

<a id="sym-681979"></a>

## Metasound::Test::AutoFormat::FMockNonContainerProxy::FMockNonContainerProxy

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 63 · function

```
Metasound::Test::AutoFormat::FMockNonContainerProxy::FMockNonContainerProxy()
```

AST · строки 63–66

```
64 Инициализирует — : Audio::IProxyData(TEXT("FMockNonContainerProxy"))
65 Пустое тело функции.
```

<a id="sym-681980"></a>

## Metasound::Test::AutoFormat::FMockNonContainerProxy::QueryInterface

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 68 · function

```
void * Metasound::Test::AutoFormat::FMockNonContainerProxy::QueryInterface(const FName InterfaceId)
```

Возвращает результат Audio::IProxyData::QueryInterface с аргументами InterfaceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Audio::IProxyData::QueryInterface(InterfaceId)
```

<a id="sym-681981"></a>

## Metasound::Test::AutoFormat::FAutoChannelCount_EmptyArray::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 82 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoChannelCount_EmptyArray,"Audio.Metasound.AutoFormat.ComputeAutoChannelCount.EmptyArray",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FAutoChannelCount_EmptyArray::RunTest(const FString &)
```

AST · строки 82–89

```
84 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
85 Объявляет — const TArray<FSoundWaveProxyPtr> Empty;
86 Объявляет — const int32 Result = FChannelAgnosticAutoFormatHelper::ComputeAutoChannelCountFromProxies(Empty);
87 Вызывает TestEqual(TEXT("Empty array returns INDEX_NONE"), Result, INDEX_NONE)
88 Возвращает true
```

<a id="sym-681982"></a>

## Metasound::Test::AutoFormat::FAutoFormat_NullProxy::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 104 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoFormat_NullProxy,"Audio.Metasound.AutoFormat.ComputeAutoFormatFromWaveContainer.NullProxy",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FAutoFormat_NullProxy::RunTest(const FString &)
```

AST · строки 104–111

```
106 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
107 Объявляет — const TSharedPtr<const Audio::FChannelTypeFamily> Result = FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer(nullptr);
109 Вызывает TestFalse(TEXT("Null proxy returns invalid format"), Result.IsValid())
110 Возвращает true
```

<a id="sym-681983"></a>

## Metasound::Test::AutoFormat::FAutoFormat_NonContainerProxy::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 117 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoFormat_NonContainerProxy,"Audio.Metasound.AutoFormat.ComputeAutoFormatFromWaveContainer.NonContainerProxy",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FAutoFormat_NonContainerProxy::RunTest(const FString &)
```

AST · строки 117–125

```
119 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
120 Объявляет — auto Proxy = MakeShared<FMockNonContainerProxy>();
121 Объявляет — const TSharedPtr<const Audio::FChannelTypeFamily> Result = FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer(Proxy);
123 Вызывает TestFalse(TEXT("Non-container proxy returns invalid format"), Result.IsValid())
124 Возвращает true
```

<a id="sym-681984"></a>

## Metasound::Test::AutoFormat::FAutoFormat_EmptyContainer::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 131 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAutoFormat_EmptyContainer,"Audio.Metasound.AutoFormat.ComputeAutoFormatFromWaveContainer.EmptyContainer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FAutoFormat_EmptyContainer::RunTest(const FString &)
```

AST · строки 131–139

```
133 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
134 Объявляет — auto Container = MakeShared<FMockEmptyWaveContainerProxy>();
135 Объявляет — const TSharedPtr<const Audio::FChannelTypeFamily> Result = FChannelAgnosticAutoFormatHelper::ComputeAutoFormatFromWaveContainer(Container);
137 Вызывает TestFalse(TEXT("Empty container returns invalid format"), Result.IsValid())
138 Возвращает true
```

<a id="sym-681985"></a>

## Metasound::Test::AutoFormat::FNodeOutputFormat_Custom::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 149 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeOutputFormat_Custom,"Audio.Metasound.AutoFormat.ComputeNodeOutputFormat.Custom",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FNodeOutputFormat_Custom::RunTest(const FString &)
```

AST · строки 149–159

```
151 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
152 Объявляет — const FName CustomFormat(TEXT("Cat:MyCustomFormat"));
153 Объявляет — const FMetasoundEnvironment Env;
154 Объявляет — const FName Result = FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat( EMetasoundChannelAgnosticNodeFormatChooser::Custom, CustomFormat, nullptr, Env);
157 Вызывает TestEqual(TEXT("Custom returns the custom format name"), Result, CustomFormat)
158 Возвращает true
```

<a id="sym-681986"></a>

## Metasound::Test::AutoFormat::FNodeOutputFormat_SourceWithEnv::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 165 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeOutputFormat_SourceWithEnv,"Audio.Metasound.AutoFormat.ComputeNodeOutputFormat.SourceWithEnvironment",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FNodeOutputFormat_SourceWithEnv::RunTest(const FString &)
```

AST · строки 165–176

```
167 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
168 Объявляет — const FName ExpectedFormat(TEXT("Cat:Discrete:Stereo"));
169 Объявляет — FMetasoundEnvironment Env;
170 Вызывает Env.SetValue<FName>(TEXT("SourceFormatName"), ExpectedFormat)
171 Объявляет — const FName Result = FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat( EMetasoundChannelAgnosticNodeFormatChooser::Source, NAME_None, nullptr, Env);
174 Вызывает TestEqual(TEXT("Source with env returns source format"), Result, ExpectedFormat)
175 Возвращает true
```

<a id="sym-681987"></a>

## Metasound::Test::AutoFormat::FNodeOutputFormat_SourceNoEnvFallsThrough::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 182 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeOutputFormat_SourceNoEnvFallsThrough,"Audio.Metasound.AutoFormat.ComputeNodeOutputFormat.SourceNoEnvFallsThrough",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FNodeOutputFormat_SourceNoEnvFallsThrough::RunTest(const FString &)
```

AST · строки 182–194

```
184 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
187 Объявляет — const FMetasoundEnvironment Env;
188 Объявляет — const FName Result = FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat( EMetasoundChannelAgnosticNodeFormatChooser::Source, NAME_None, nullptr, Env);
191 Объявляет — const FName DefaultFormat = FDiscreteChannelAgnosticType::GetDefaultCatFormat();
192 Вызывает TestEqual(TEXT("Source with no env falls through to default"), Result, DefaultFormat)
193 Возвращает true
```

<a id="sym-681988"></a>

## Metasound::Test::AutoFormat::FNodeOutputFormat_AutoNoContent::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 200 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeOutputFormat_AutoNoContent,"Audio.Metasound.AutoFormat.ComputeNodeOutputFormat.AutoNoContentReturnsDefault",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FNodeOutputFormat_AutoNoContent::RunTest(const FString &)
```

AST · строки 200–210

```
202 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
203 Объявляет — const FMetasoundEnvironment Env;
204 Объявляет — const FName Result = FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat( EMetasoundChannelAgnosticNodeFormatChooser::Auto, NAME_None, nullptr, Env);
207 Объявляет — const FName DefaultFormat = FDiscreteChannelAgnosticType::GetDefaultCatFormat();
208 Вызывает TestEqual(TEXT("Auto with no content returns default format"), Result, DefaultFormat)
209 Возвращает true
```

<a id="sym-681989"></a>

## Metasound::Test::AutoFormat::FNodeOutputFormat_AutoEmptyContainer::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestChannelAgnosticAutoFormat.cpp, строка 216 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FNodeOutputFormat_AutoEmptyContainer,"Audio.Metasound.AutoFormat.ComputeNodeOutputFormat.AutoEmptyContainerReturnsDefault",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::AutoFormat::FNodeOutputFormat_AutoEmptyContainer::RunTest(const FString &)
```

AST · строки 216–227

```
218 Вызывает SKIP_WITHOUT_EXPERIMENTAL_PLUGIN()
219 Объявляет — const FMetasoundEnvironment Env;
220 Объявляет — auto Container = MakeShared<FMockEmptyWaveContainerProxy>();
221 Объявляет — const FName Result = FChannelAgnosticAutoFormatHelper::ComputeNodeOutputFormat( EMetasoundChannelAgnosticNodeFormatChooser::Auto, NAME_None, Container, Env);
224 Объявляет — const FName DefaultFormat = FDiscreteChannelAgnosticType::GetDefaultCatFormat();
225 Вызывает TestEqual(TEXT("Auto with empty container returns default format"), Result, DefaultFormat)
226 Возвращает true
```

<a id="sym-681990"></a>

## Metasound::Test::ConfiguratorReflect::BuildLayerFromBuilder

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 19 · function

```
FMetasoundFrontendGraphLayer Metasound::Test::ConfiguratorReflect::BuildLayerFromBuilder(const UMetaSoundBuilderBase & Builder)
```

AST · строки 19–51

```
21 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetConstBuilder();
22 Объявляет — const FMetasoundFrontendDocument& Document = DocBuilder.GetConstDocumentChecked();
23 Объявляет — const FGuid& PageID = DocBuilder.GetBuildPageID();
25 Объявляет — FMetasoundFrontendGraphLayer Layer;
27 Объявляет — const FMetasoundFrontendGraph* Graph = Document.RootGraph.FindConstGraph(PageID);
28 Если (!Graph)
30   Возвращает Layer
33 Записывает в Layer.Graph значение *Graph
36 Записывает в Layer.Inputs значение Document.RootGraph.GetDefaultInterface().Inputs
37 Записывает в Layer.Outputs значение Document.RootGraph.GetDefaultInterface().Outputs
40 Объявляет — TMap<FGuid, FMetasoundFrontendClass> DependencyMap;
41 Перебор — for (const FMetasoundFrontendNode& Node : Layer.Graph.Nodes)
43   Если (const FMetasoundFrontendClass* Dep = DocBuilder.FindDependency(Node.ClassID))
45     Вызывает DependencyMap.Add(Dep->ID, *Dep)
48 Вызывает DependencyMap.GenerateValueArray(Layer.Dependencies)
50 Возвращает Layer
```

<a id="sym-681991"></a>

## Metasound::Test::ConfiguratorReflect::ValidateReflectedCode

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 54 · function

```
bool Metasound::Test::ConfiguratorReflect::ValidateReflectedCode(FAutomationTestBase & Test,const FString & Code,const TArray<FString> & ExpectedFragments,const TArray<FString> & UnexpectedFragments={ })
```

AST · строки 54–74

```
56 Объявляет — bool bPassed = true;
59 Обновляет bPassed операцией &= с Test.TestTrue(TEXT("Code contains FDC alias"), Code.Contains(TEXT("using FDC = Metasound::Engine::FDocumentConfigurator")))
60 Обновляет bPassed операцией &= с Test.TestTrue(TEXT("Code contains Configurator construction"), Code.Contains(TEXT("FDC Configurator(FDC::FArgs")))
61 Обновляет bPassed операцией &= с Test.TestTrue(TEXT("Code contains .Succeeded()"), Code.Contains(TEXT(".Succeeded()")))
63 Перебор — for (const FString& Fragment : ExpectedFragments)
65   Обновляет bPassed операцией &= с Test.TestTrue(*FString::Printf(TEXT("Code contains: %s"), *Fragment), Code.Contains(Fragment))
68 Перебор — for (const FString& Fragment : UnexpectedFragments)
70   Обновляет bPassed операцией &= с Test.TestFalse(*FString::Printf(TEXT("Code should NOT contain: %s"), *Fragment), Code.Contains(Fragment))
73 Возвращает bPassed
```

<a id="sym-681992"></a>

## Metasound::Test::ConfiguratorReflect::FReflectEmptyLayerTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectEmptyLayerTest,"Audio.Metasound.Configurator.Reflect.EmptyLayer",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectEmptyLayerTest::RunTest(const FString &)
```

AST · строки 83–104

```
85 Объявляет — FMetasoundFrontendGraphLayer Layer;
86 Записывает в Layer.Graph.PageID значение Frontend::DefaultPageID
88 Объявляет — FString Code;
89 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
91 Вызывает UTEST_FALSE("Code is not empty", Code.IsEmpty())
93 Вызывает ValidateReflectedCode(*this, Code, { }, { TEXT(".Add<FDC::FInput>"), TEXT(".Add<FDC::FOutput>"), TEXT(".Add<FDC::FNode>"), TEXT(".Add<FDC::FEdge>"), TEXT(".Add<FDC::FVariable>"), TEXT(".SetBuildPage(") })
103 Возвращает true
```

<a id="sym-681993"></a>

## Metasound::Test::ConfiguratorReflect::FReflectInputsOutputsTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 113 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectInputsOutputsTest,"Audio.Metasound.Configurator.Reflect.InputsAndOutputs",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectInputsOutputsTest::RunTest(const FString &)
```

AST · строки 113–149

```
115 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
117 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
118 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "ReflectInputsOutputs_Test", { });
120 Объявляет — FMetasoundFrontendLiteral GainDefault;
121 Вызывает GainDefault.Set(1.0f)
122 Вызывает Builder.AddGraphInputNode("Gain", GetMetasoundDataTypeName<float>(), GainDefault, Result)
123 Вызывает UTEST_EQUAL("Add input succeeded", Result, EMetaSoundBuilderResult::Succeeded)
125 Объявляет — FMetasoundFrontendLiteral OutputDefault;
126 Вызывает OutputDefault.Set(0.0f)
127 Вызывает Builder.AddGraphOutputNode("Result", GetMetasoundDataTypeName<float>(), OutputDefault, Result)
128 Вызывает UTEST_EQUAL("Add output succeeded", Result, EMetaSoundBuilderResult::Succeeded)
130 Объявляет — FMetasoundFrontendGraphLayer Layer = BuildLayerFromBuilder(Builder);
132 Объявляет — FString Code;
133 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
135 Вызывает ValidateReflectedCode(*this, Code, { TEXT(".Add<FDC::FInput>"), TEXT(".Name = \"Gain\""), TEXT(".bIsConstructorInput = false"), TEXT(".Add<FDC::FOutput>"), TEXT(".Name = \"Result\""), }, { TEXT(".Add<FDC::FVariable>"), TEXT(".SetBuildPage(") // Default page should not emit PageName })
148 Возвращает true
```

<a id="sym-681994"></a>

## Metasound::Test::ConfiguratorReflect::FReflectNodesEdgesTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 158 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectNodesEdgesTest,"Audio.Metasound.Configurator.Reflect.NodesAndEdges",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectNodesEdgesTest::RunTest(const FString &)
```

AST · строки 158–194

```
160 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
162 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
163 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "ReflectNodesEdges_Test", { });
166 Объявляет — FMetaSoundNodeHandle SineNode = Builder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1);
167 Вызывает UTEST_EQUAL("Add Sine node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
168 Вызывает UTEST_TRUE("Sine node handle valid", SineNode.IsSet())
171 Объявляет — FMetasoundFrontendLiteral FreqDefault;
172 Вызывает FreqDefault.Set(440.0f)
173 Объявляет — FMetaSoundBuilderNodeOutputHandle FreqOutput = Builder.AddGraphInputNode("Frequency", GetMetasoundDataTypeName<float>(), FreqDefault, Result);
174 Вызывает UTEST_EQUAL("Add Frequency input succeeded", Result, EMetaSoundBuilderResult::Succeeded)
176 Объявляет — FMetaSoundBuilderNodeInputHandle SineFreqInput = Builder.FindNodeInputByName(SineNode, "Frequency", Result);
177 Вызывает Builder.ConnectNodes(FreqOutput, SineFreqInput, Result)
178 Вызывает UTEST_EQUAL("Connect Frequency succeeded", Result, EMetaSoundBuilderResult::Succeeded)
180 Объявляет — FMetasoundFrontendGraphLayer Layer = BuildLayerFromBuilder(Builder);
182 Объявляет — FString Code;
183 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
185 Вызывает ValidateReflectedCode(*this, Code, { TEXT(".Add<FDC::FNode>"), TEXT(".ClassName = { \"UE\", \"Sine\", \"Audio\" }"), TEXT(".Add<FDC::FInput>"), TEXT(".Name = \"Frequency\""), })
193 Возвращает true
```

<a id="sym-681995"></a>

## Metasound::Test::ConfiguratorReflect::FReflectVariablesTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 203 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectVariablesTest,"Audio.Metasound.Configurator.Reflect.Variables",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectVariablesTest::RunTest(const FString &)
```

AST · строки 203–248

```
205 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
207 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
208 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "ReflectVariables_Test", { });
211 Объявляет — FMetasoundFrontendLiteral VarDefault;
212 Вызывает VarDefault.Set(0.5f)
213 Вызывает Builder.AddGraphVariable("MyVar", GetMetasoundDataTypeName<float>(), VarDefault, Result)
214 Вызывает UTEST_EQUAL("Add variable succeeded", Result, EMetaSoundBuilderResult::Succeeded)
217 Объявляет — FMetaSoundNodeHandle SetNode = Builder.AddGraphVariableSetNode("MyVar", Result);
218 Вызывает UTEST_EQUAL("Add variable set node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
219 Вызывает UTEST_TRUE("Set node handle valid", SetNode.IsSet())
221 Объявляет — FMetaSoundNodeHandle GetNode = Builder.AddGraphVariableGetNode("MyVar", Result);
222 Вызывает UTEST_EQUAL("Add variable get node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
223 Вызывает UTEST_TRUE("Get node handle valid", GetNode.IsSet())
225 Объявляет — FMetaSoundNodeHandle GetDelayedNode = Builder.AddGraphVariableGetDelayedNode("MyVar", Result);
226 Вызывает UTEST_EQUAL("Add variable get delayed node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
227 Вызывает UTEST_TRUE("Get delayed node handle valid", GetDelayedNode.IsSet())
229 Объявляет — FMetasoundFrontendGraphLayer Layer = BuildLayerFromBuilder(Builder);
231 Объявляет — FString Code;
232 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
234 Вызывает ValidateReflectedCode(*this, Code, { TEXT(".Add<FDC::FVariable>"), TEXT(".Name = \"MyVar\""), TEXT(".Add<FDC::FVariableSetNode>"), TEXT(".VariableName = \"MyVar\""), TEXT(".Add<FDC::FVariableGetNode>"), TEXT(".Add<FDC::FVariableGetDelayedNode>"), }, { TEXT(".SetBuildPage(") // Default page should not emit PageName })
247 Возвращает true
```

<a id="sym-681996"></a>

## Metasound::Test::ConfiguratorReflect::FReflectPageNameTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 257 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectPageNameTest,"Audio.Metasound.Configurator.Reflect.PageName",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectPageNameTest::RunTest(const FString &)
```

AST · строки 257–327

```
259 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
263 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
264 Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "ReflectPageName_Default_Test", { });
266 Объявляет — FMetasoundFrontendLiteral Literal;
267 Вызывает Literal.Set(1.0f)
268 Вызывает Builder.AddGraphInputNode("TestInput", GetMetasoundDataTypeName<float>(), Literal, Result)
270 Объявляет — FMetasoundFrontendGraphLayer Layer = BuildLayerFromBuilder(Builder);
272 Записывает в Layer.Graph.PageID значение Frontend::DefaultPageID
274 Объявляет — FString Code;
275 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
277 Вызывает UTEST_FALSE("Default page code not empty", Code.IsEmpty())
278 Вызывает UTEST_FALSE("Default page code should NOT contain .SetBuildPage", Code.Contains(TEXT(".SetBuildPage(")))
284 Объявляет — const TArray<FName> PageNames = UMetaSoundSettings::GetPageNames();
285 Объявляет — FName NonDefaultPageName;
286 Перебор — for (const FName& Name : PageNames)
288   Если (Name != Frontend::DefaultPageName)
290     Записывает в NonDefaultPageName значение Name
291     Выходит из ближайшего цикла или switch — break;
295 Если (!NonDefaultPageName.IsNone())
297   Объявляет — const FGuid* NonDefaultPageID = UMetaSoundSettings::GetPageID(NonDefaultPageName);
298   Если (NonDefaultPageID)
300     Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
301     Объявляет — UMetaSoundPatchBuilder& Builder = CreatePatchBuilderChecked(*this, "ReflectPageName_NonDefault_Test", { });
303     Объявляет — FMetasoundFrontendLiteral Literal;
304     Вызывает Literal.Set(1.0f)
305     Вызывает Builder.AddGraphInputNode("TestInput", GetMetasoundDataTypeName<float>(), Literal, Result)
307     Вызывает Builder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1)
309     Объявляет — FMetasoundFrontendGraphLayer Layer = BuildLayerFromBuilder(Builder);
311     Записывает в Layer.Graph.PageID значение *NonDefaultPageID
313     Объявляет — FString Code;
314     Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), Code)
316     Объявляет — const FString ExpectedPageNameFragment = FString::Printf(TEXT(".SetBuildPage(\"%s\")"), *NonDefaultPageName.ToString());
317     Вызывает UTEST_TRUE("Non-default page code contains .SetBuildPage", Code.Contains(ExpectedPageNameFragment))
320 Иначе
322   Вызывает AddInfo(TEXT("Skipping non-default page test: no non-default pages registered in MetaSound settings"))
326 Возвращает true
```

<a id="sym-681997"></a>

## Metasound::Test::ConfiguratorReflect::FReflectRoundTripTest::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestDocumentConfiguratorReflect.cpp, строка 338 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FReflectRoundTripTest,"Audio.Metasound.Configurator.Reflect.RoundTrip",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool Metasound::Test::ConfiguratorReflect::FReflectRoundTripTest::RunTest(const FString &)
```

AST · строки 338–457

```
340 Объявляет — using namespace EngineTestMetaSoundPatchBuilderPrivate;
341 Объявляет — using namespace Frontend;
343 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
346 Объявляет — UMetaSoundPatchBuilder& PatchBuilder = CreatePatchBuilderChecked(*this, "ReflectRoundTrip_Source", { });
349 Объявляет — FMetasoundFrontendLiteral FreqDefault;
350 Вызывает FreqDefault.Set(440.0f)
351 Объявляет — FMetaSoundBuilderNodeOutputHandle FreqOutput = PatchBuilder.AddGraphInputNode("Frequency", GetMetasoundDataTypeName<float>(), FreqDefault, Result);
352 Вызывает UTEST_EQUAL("Source: Add input succeeded", Result, EMetaSoundBuilderResult::Succeeded)
355 Объявляет — FMetaSoundNodeHandle SineNode = PatchBuilder.AddNodeByClassName({ "UE", "Sine", "Audio" }, Result, 1);
356 Вызывает UTEST_EQUAL("Source: Add Sine node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
359 Объявляет — FMetaSoundBuilderNodeInputHandle SineFreqInput = PatchBuilder.FindNodeInputByName(SineNode, "Frequency", Result);
360 Вызывает PatchBuilder.ConnectNodes(FreqOutput, SineFreqInput, Result)
363 Объявляет — FMetasoundFrontendLiteral VarDefault;
364 Вызывает VarDefault.Set(1.0f)
365 Вызывает PatchBuilder.AddGraphVariable("Gain", GetMetasoundDataTypeName<float>(), VarDefault, Result)
366 Вызывает UTEST_EQUAL("Source: Add variable succeeded", Result, EMetaSoundBuilderResult::Succeeded)
368 Объявляет — FMetaSoundNodeHandle VarGetNode = PatchBuilder.AddGraphVariableGetNode("Gain", Result);
369 Вызывает UTEST_EQUAL("Source: Add variable get node succeeded", Result, EMetaSoundBuilderResult::Succeeded)
372 Объявляет — FMetasoundFrontendGraphLayer SourceLayer = BuildLayerFromBuilder(PatchBuilder);
375 Вызывает UTEST_TRUE("Source layer has nodes", SourceLayer.Graph.Nodes.Num() > 0)
376 Вызывает UTEST_TRUE("Source layer has inputs", SourceLayer.Inputs.Num() > 0)
377 Вызывает UTEST_TRUE("Source layer has variables", SourceLayer.Graph.Variables.Num() > 0)
379 Объявляет — FString Code;
380 Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(SourceLayer), Code)
382 Вызывает UTEST_FALSE("Reflected code not empty", Code.IsEmpty())
385 Объявляет — UMetaSoundPatchBuilder& DestBuilder = CreatePatchBuilderChecked(*this, "ReflectRoundTrip_Dest", { });
387 Объявляет — FMetaSoundFrontendDocumentBuilder& DestDocBuilder = DestBuilder.GetBuilder();
390 Объявляет — Engine::FDocumentConfigurator Configurator(DestBuilder);
393 Вызывает Configurator .Add(Engine::FDocumentConfigurator::FInput { .Name = "Frequency", .DataType = GetMetasoundDataTypeName<float>(), .DefaultValue = Frontend::MakeFrontendLiteral(440.0f) }) .Add(Engine::FDocumentConfigurator::FNode { .Name = "Sine", .ClassName = { "UE", "Sine", "Audio" } }) .Add(Engine::FDocumentConfigurator::FVariable { .Name = "Gain", .DataType = GetMetasoundDataTypeName<float>(), .DefaultValue = Frontend::MakeFrontendLiteral(1.0f) }) .Add(Engine::FDocumentConfigurator::FVariableGetNode { .Name = "Get_Gain", .VariableName = "Gain" })
417 Вызывает UTEST_TRUE("Configurator succeeded", Configurator.Succeeded())
421 Объявляет — const FMetaSoundFrontendDocumentBuilder& DestConstBuilder = DestBuilder.GetConstBuilder();
422 Объявляет — const FMetasoundFrontendDocument& DestDoc = DestConstBuilder.GetConstDocumentChecked();
425 Вызывает UTEST_NOT_NULL("Dest has Frequency input", DestConstBuilder.FindGraphInput("Frequency"))
426 Вызывает UTEST_NOT_NULL("Dest has Gain variable", DestConstBuilder.FindGraphVariable("Gain"))
428 Объявляет — const FMetasoundFrontendGraph* DestGraph = DestDoc.RootGraph.FindConstGraph(DestConstBuilder.GetBuildPageID());
429 Вызывает UTEST_NOT_NULL("Dest graph exists", DestGraph)
431 Если (DestGraph)
434   Объявляет — bool bFoundSineNode = false;
435   Объявляет — bool bFoundVariableGetNode = false;
436   Перебор — for (const FMetasoundFrontendNode& Node : DestGraph->Nodes)
438     Если (const FMetasoundFrontendClass* Dep = DestConstBuilder.FindDependency(Node.ClassID))
440       Если (Dep->Metadata.GetClassName() == FMetasoundFrontendClassName("UE", "Sine", "Audio"))
442         Записывает в bFoundSineNode значение true
444       Если (Dep->Metadata.GetType() == EMetasoundFrontendClassType::VariableAccessor)
446         Записывает в bFoundVariableGetNode значение true
450   Вызывает UTEST_TRUE("Dest has Sine node", bFoundSineNode)
451   Вызывает UTEST_TRUE("Dest has variable get node", bFoundVariableGetNode)
453   Вызывает UTEST_TRUE("Dest has variables", DestGraph->Variables.Num() > 0)
456 Возвращает true
```

<a id="sym-681998"></a>

## FMetasoundGetOrCreateDefault_WaveAsset_Unbound::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestGetOrCreateDefault.cpp, строка 12 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGetOrCreateDefault_WaveAsset_Unbound,"Audio.Metasound.GetOrCreateDefault.WaveAsset.Unbound",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetasoundGetOrCreateDefault_WaveAsset_Unbound::RunTest(const FString & Parameters)
```

AST · строки 12–33

```
14 Объявляет — using namespace Metasound;
16 Объявляет — const FOperatorSettings Settings(48000, 480);
17 Объявляет — const FVertexName VertexName = TEXT("TestWaveInput");
20 Объявляет — FInputVertexInterface InputInterface { TInputDataVertex<FWaveAsset>(VertexName, FDataVertexMetadata{}) };
24 Объявляет — FInputVertexInterfaceData InterfaceData(InputInterface);
27 Объявляет — FWaveAssetReadRef ReadRef = InterfaceData.GetOrCreateDefaultDataReadReference<FWaveAsset>(VertexName, Settings);
30 Вызывает TestFalse(TEXT("Default FWaveAsset should not have a valid SoundWave"), ReadRef->IsSoundWaveValid())
32 Возвращает true
```

<a id="sym-681999"></a>

## FMetasoundGetOrCreateDefault_WaveAsset_Bound::RunTest

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestGetOrCreateDefault.cpp, строка 36 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetasoundGetOrCreateDefault_WaveAsset_Bound,"Audio.Metasound.GetOrCreateDefault.WaveAsset.Bound",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetasoundGetOrCreateDefault_WaveAsset_Bound::RunTest(const FString & Parameters)
```

AST · строки 36–61

```
38 Объявляет — using namespace Metasound;
40 Объявляет — const FOperatorSettings Settings(48000, 480);
41 Объявляет — const FVertexName VertexName = TEXT("TestWaveInput");
44 Объявляет — FInputVertexInterface InputInterface { TInputDataVertex<FWaveAsset>(VertexName, FDataVertexMetadata{}) };
48 Объявляет — FInputVertexInterfaceData InterfaceData(InputInterface);
51 Объявляет — FWaveAssetWriteRef WriteRef = FWaveAssetWriteRef::CreateNew();
52 Вызывает InterfaceData.BindReadVertex<FWaveAsset>(VertexName, WriteRef)
55 Объявляет — FWaveAssetReadRef ReadRef = InterfaceData.GetOrCreateDefaultDataReadReference<FWaveAsset>(VertexName, Settings);
58 Вызывает TestEqual(TEXT("Bound ref should be returned"), static_cast<const void*>(&(*ReadRef)), static_cast<const void*>(&(*WriteRef)))
60 Возвращает true
```

<a id="sym-682000"></a>

## Metasound::EngineTest::GetAudioMixerDevice

Plugins/Runtime/Metasound/Source/MetasoundEngineTest/Private/EngineTestMetaSoundAutomatedNodeTest.cpp, строка 36 · function

```
Audio::FMixerDevice * Metasound::EngineTest::GetAudioMixerDevice()
```

AST · строки 36–46

```
38 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
40   Если (FAudioDevice* AudioDevice = DeviceManager->GetMainAudioDeviceRaw())
42     Возвращает static_cast<Audio::FMixerDevice*>(AudioDevice)
45 Возвращает nullptr
```

