# Записи 303001–304000

[По модулям](README.md) · [Предыдущий том](symbols-0303.md) · [Следующий том](symbols-0305.md)

<a id="sym-303001"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::GetType

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 27 · function

```
EPCGSettingsType UPCGNaniteAssemblyStaticMeshBuilderSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::InputOutput
```

<a id="sym-303002"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::InputPinProperties

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGNaniteAssemblyStaticMeshBuilderSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302991)

<a id="sym-303003"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGNaniteAssemblyStaticMeshBuilderSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302992)

<a id="sym-303004"></a>

## UPCGNaniteAssemblyStaticMeshBuilderSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 33 · prototype

```
FPCGElementPtr UPCGNaniteAssemblyStaticMeshBuilderSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0303.md#sym-302990)

<a id="sym-303005"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::PrepareDataInternal

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 63 · prototype

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302993)

<a id="sym-303006"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 64 · prototype

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0303.md#sym-302994)

<a id="sym-303007"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::SupportsBasePointDataInputs

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 66 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-303008"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 69 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-303009"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::IsCacheable

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 70 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-303010"></a>

## FPCGNaniteAssemblyStaticMeshBuilderElement::IsCancellable

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/Elements/PCGNaniteAssemblyStaticMeshBuilder.h, строка 71 · function

```
bool FPCGNaniteAssemblyStaticMeshBuilderElement::IsCancellable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-303011"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/PCGNaniteAssembliesInteropModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPCGNaniteAssembliesInteropModule,PCGNaniteAssembliesInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303012"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/PCGNaniteAssembliesInteropModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGNaniteAssembliesInterop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303013"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/PCGNaniteAssembliesInteropModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGNaniteAssembliesInterop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303014"></a>

## FPCGNaniteAssembliesInteropModule::SupportsDynamicReloading

Plugins/Experimental/PCGInterops/PCGNaniteAssembliesInterop/Source/PCGNaniteAssembliesInterop/Private/PCGNaniteAssembliesInteropModule.h, строка 14 · function

```
bool FPCGNaniteAssembliesInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-303015"></a>

## UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 26 · function

```
FName UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeName() const
```

AST · строки 26–29

```
28 Возвращает FName(TEXT("WriteToNiagaraDataChannel"))
```

<a id="sym-303016"></a>

## UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 31 · function

```
FText UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Write To Niagara Data Channel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("NodeTitle", "Write To Niagara Data Channel")
```

<a id="sym-303017"></a>

## UPCGWriteToNiagaraDataChannelSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 37 · function

```
FPCGElementPtr UPCGWriteToNiagaraDataChannelSettings::CreateElement() const
```

AST · строки 37–40

```
39 Возвращает MakeShared<FPCGWriteToNiagaraDataChannelElement>()
```

<a id="sym-303018"></a>

## UPCGWriteToNiagaraDataChannelSettings::InputPinProperties

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 42 · function

```
TArray<FPCGPinProperties> UPCGWriteToNiagaraDataChannelSettings::InputPinProperties() const
```

AST · строки 42–47

```
44 Объявляет — TArray<FPCGPinProperties> Properties;
45 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
46 Возвращает Properties
```

<a id="sym-303019"></a>

## UPCGWriteToNiagaraDataChannelSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 49 · function

```
TArray<FPCGPinProperties> UPCGWriteToNiagaraDataChannelSettings::OutputPinProperties() const
```

AST · строки 49–54

```
51 Объявляет — TArray<FPCGPinProperties> Properties;
52 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
53 Возвращает Properties
```

<a id="sym-303020"></a>

## FPCGWriteToNiagaraDataChannelElement::PrepareDataInternal

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 56 · function

```
bool FPCGWriteToNiagaraDataChannelElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 56–79

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWriteToNiagaraDataChannelElement::Execute)
60 Объявляет — FPCGWriteToNiagaraDataChannelContext* Context = reinterpret_cast<FPCGWriteToNiagaraDataChannelContext*>(InContext);
61 Вызывает check(InContext)
63 Объявляет — const UPCGWriteToNiagaraDataChannelSettings* Settings = InContext->GetInputSettings<UPCGWriteToNiagaraDataChannelSettings>();
64 Вызывает check(Settings)
66 Если (Settings->DataChannel.IsNull())
68   Возвращает true
71 Если (!Context->WasLoadRequested())
73   Возвращает Context->RequestResourceLoad(Context, {Settings->DataChannel.ToSoftObjectPath()}, !Settings->bSynchronousLoad)
75 Иначе
77   Возвращает true
```

<a id="sym-303021"></a>

## FPCGWriteToNiagaraDataChannelElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 81 · function

```
bool FPCGWriteToNiagaraDataChannelElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 81–216

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWriteToNiagaraDataChannelElement::Execute)
85 Вызывает check(InContext)
87 Объявляет — const UPCGWriteToNiagaraDataChannelSettings* Settings = InContext->GetInputSettings<UPCGWriteToNiagaraDataChannelSettings>();
88 Вызывает check(Settings)
91 Записывает в InContext->OutputData значение InContext->InputData
93 Объявляет — UNiagaraDataChannelAsset* DataChannelAsset = Settings->DataChannel.Get();
94 Объявляет — UNiagaraDataChannel* DataChannel = DataChannelAsset ? DataChannelAsset->Get() : nullptr;
95 Если (!DataChannel)
97   Возвращает true
100 Объявляет — TArray<FName, TInlineAllocator<16>> MatchedNiagaraVars;
101 Вызывает MatchedNiagaraVars.Reserve(Settings->NiagaraVariablesPCGAttributeMapping.Num())
102 Объявляет — bool bUnmatchedVarsWereWarned = false;
104 Объявляет — int InputNum = 0;
106 Объявляет — UWorld* World = InContext->ExecutionSource.IsValid() ? InContext->ExecutionSource->GetExecutionState().GetWorld() : nullptr;
107 Если (!World)
109   Возвращает true
112 Перебор — for (const FPCGTaggedData& Input : InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
114   Операция — InputNum++
115   Объявляет — int32 Count = -1;
117   Операция — using FAccessorAndKeysTuple = TTuple<const FNiagaraVariableBase&, TUniquePtr<const IPCGAttributeAccessor>, TUniquePtr<const IPCGAttributeAccessorKeys>>;
118   Объявляет — TArray<FAccessorAndKeysTuple> AccessorAndKeys;
119   Перебор — for (const FNiagaraDataChannelVariable& NiagaraVar : DataChannel->GetVariables())
121     Объявляет — const FName NiagaraVarName = NiagaraVar.GetName();
122     Если (const FPCGAttributePropertyInputSelector* Selector = Settings->NiagaraVariablesPCGAttributeMapping.Find(NiagaraVarName))
124       Если (!bUnmatchedVarsWereWarned)
126         Вызывает MatchedNiagaraVars.Add(NiagaraVarName)
129       Объявляет — const FPCGAttributePropertyInputSelector FixedSelector = Selector->CopyAndFixLast(Input.Data);
131       Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(Input.Data, FixedSelector);
132       Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(Input.Data, FixedSelector);
134       Если (!Accessor || !Keys)
136         Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(FixedSelector, InContext)
137         Переходит к следующей итерации — continue;
141       Если (!PCGAttributeNiagaraTraits::AreTypesCompatible(Accessor->GetUnderlyingType(), NiagaraVar, /*bPCGToNiagara=*/true))
143         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchNiagaraVarType", "Niagara variable {0} is not compatible with attribute {1} ({2})."), FText::FromName(NiagaraVarName), FixedSelector.GetDisplayText(), PCG::Private::GetTypeNameText(Accessor->GetUnderlyingType())), InContext)
145         Переходит к следующей итерации — continue;
148       Записывает в Count значение FMath::Max(Count, Keys->GetNum())
149       Вызывает AccessorAndKeys.Emplace(NiagaraVar, std::move(Accessor), std::move(Keys))
153   Если (!bUnmatchedVarsWereWarned && MatchedNiagaraVars.Num() != Settings->NiagaraVariablesPCGAttributeMapping.Num())
155     Перебор — for (const auto& [NiagaraVarName, Selector] : Settings->NiagaraVariablesPCGAttributeMapping)
157       Если (!MatchedNiagaraVars.Contains(NiagaraVarName))
159         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MismatchNiagaraVarName", "Niagara variable {0} was not found in the data channel."), FText::FromName(NiagaraVarName)), InContext)
164   Записывает в bUnmatchedVarsWereWarned значение true
166   Если (AccessorAndKeys.IsEmpty() || Count <= 0)
168     Переходит к следующей итерации — continue;
171   Объявляет — FNiagaraDataChannelSearchParameters SearchParameters;
172   Объявляет — AActor* TargetActor = InContext->GetTargetActor(nullptr);
173   Записывает в SearchParameters.OwningComponent значение TargetActor ? TargetActor->GetRootComponent() : nullptr
175   Объявляет — const FString DebugSource = FString::Format(TEXT("PCGWriteToNiagaraChannel - {0} - Input {1}"), { InContext->Node ? InContext->Node->GetName() : TEXT("Unknown node"), FString::FromInt(InputNum - 1) });
177   Объявляет — UNiagaraDataChannelWriter* NiagaraWriter = UNiagaraDataChannelLibrary::CreateDataChannelWriter(World, DataChannel, std::move(SearchParameters), Count, Settings->bVisibleToGame, Settings->bVisibleToCPU, Settings->bVisibleToGPU, DebugSource);
179   Если (!NiagaraWriter)
181     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("FailToCreateWriter", "Failed to create Niagara Data Channel Writer"), InContext)
182     Переходит к следующей итерации — continue;
185   Перебор — for (const FAccessorAndKeysTuple& It : AccessorAndKeys)
187     Объявляет — const FNiagaraVariableBase& NiagaraVar = It.Get<0>();
188     Объявляет — const TUniquePtr<const IPCGAttributeAccessor>& Accessor = It.Get<1>();
189     Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys>& Keys = It.Get<2>();
191     Вызывает PCGAttributeNiagaraTraits::CallbackWithNiagaraType(NiagaraVar, [&NiagaraVar, &Accessor, &Keys, NiagaraWriter]<typename NiagaraType>(NiagaraType) { // PCG doesn't support linear color natively, so read it from a FVector4. using PCGType = std::conditional_t<std::is_same_v<NiagaraType, FLinearColor>, FVector4, NiagaraType>; return PCGMetadataElementCommon::ApplyOnAccessor<PCGType>(*Keys, *Accessor, [NiagaraWriter, &NiagaraVar](const PCGType& InValue, int32 Index) { if constexpr (std::is_same_v<NiagaraType, FLinearColor>) { NiagaraWriter->WriteData(NiagaraVar, Index, FLinearColor{ InValue }); } else if constexpr (std::is_same_v<NiagaraType, bool>) { // Need to use the FNiagaraBool struct NiagaraWriter->WriteData(NiagaraVar, Index, FNiagaraBool(InValue)); } else { NiagaraWriter->WriteData(NiagaraVar, Index, InValue); } }, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); })
215 Возвращает true
```

<a id="sym-303022"></a>

## FPCGWriteToNiagaraDataChannelElement::ExecuteInternal::__anon09b210ff0102

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Elements/PCGWriteToNiagaraDataChannel.cpp, строка 196 · function

```
FPCGWriteToNiagaraDataChannelElement::ExecuteInternal::__anon09b210ff0102(const PCGType& InValue, int32 Index)
```

Лямбда AST · строки 196–210

```
195 Захват лямбды — [NiagaraWriter, &NiagaraVar]
197 Если (std::is_same_v<NiagaraType, FLinearColor>)
199   Вызывает NiagaraWriter->WriteData(NiagaraVar, Index, FLinearColor{ InValue })
201 Иначе
201   Если (std::is_same_v<NiagaraType, bool>)
204     Вызывает NiagaraWriter->WriteData(NiagaraVar, Index, FNiagaraBool(InValue))
206   Иначе
208     Вызывает NiagaraWriter->WriteData(NiagaraVar, Index, InValue)
```

<a id="sym-303023"></a>

## PCGAttributeNiagaraTraits::AreTypesCompatible

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/Helpers/PCGAttributeNiagaraTraits.cpp, строка 5 · function

```
bool PCGAttributeNiagaraTraits::AreTypesCompatible(uint16 PCGType,const FNiagaraVariableBase & NiagaraVar,bool bPCGToNiagara)
```

AST · строки 5–22

```
7 Возвращает CallbackWithNiagaraType(NiagaraVar, [PCGType, bPCGToNiagara]<typename T>(T) -> bool { if constexpr (std::is_same_v<T, FNiagaraSpawnInfo>) { // Not supported at the moment return false; } else { using NiagaraType = std::conditional_t<std::is_same_v<T, FLinearColor>, FVector4, T>; return bPCGToNiagara ? PCG::Private::IsBroadcastableOrConstructible(PCGType, PCG::Private::MetadataTypes<NiagaraType>::Id) : PCG::Private::IsBroadcastableOrConstructible(PCG::Private::MetadataTypes<NiagaraType>::Id, PCGType); } })
```

<a id="sym-303024"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/PCGNiagaraInteropModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPCGNiagaraInteropModule,PCGNiagaraInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303025"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Private/PCGNiagaraInteropModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGNiagaraInterop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303026"></a>

## UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 25 · prototype

```
FName UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303015)

<a id="sym-303027"></a>

## UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 26 · prototype

```
FText UPCGWriteToNiagaraDataChannelSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303016)

<a id="sym-303028"></a>

## UPCGWriteToNiagaraDataChannelSettings::GetType

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 27 · function

```
EPCGSettingsType UPCGWriteToNiagaraDataChannelSettings::GetType() const
```

AST · строки 27–27

```
27 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303029"></a>

## UPCGWriteToNiagaraDataChannelSettings::InputPinProperties

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UPCGWriteToNiagaraDataChannelSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303018)

<a id="sym-303030"></a>

## UPCGWriteToNiagaraDataChannelSettings::OutputPinProperties

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UPCGWriteToNiagaraDataChannelSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303019)

<a id="sym-303031"></a>

## UPCGWriteToNiagaraDataChannelSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 33 · prototype

```
FPCGElementPtr UPCGWriteToNiagaraDataChannelSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303017)

<a id="sym-303032"></a>

## FPCGWriteToNiagaraDataChannelElement::IsCacheable

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 64 · function

```
bool FPCGWriteToNiagaraDataChannelElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-303033"></a>

## FPCGWriteToNiagaraDataChannelElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 65 · function

```
bool FPCGWriteToNiagaraDataChannelElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-303034"></a>

## FPCGWriteToNiagaraDataChannelElement::PrepareDataInternal

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 67 · prototype

```
bool FPCGWriteToNiagaraDataChannelElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303020)

<a id="sym-303035"></a>

## FPCGWriteToNiagaraDataChannelElement::ExecuteInternal

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 68 · prototype

```
bool FPCGWriteToNiagaraDataChannelElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303021)

<a id="sym-303036"></a>

## FPCGWriteToNiagaraDataChannelElement::SupportsBasePointDataInputs

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Elements/PCGWriteToNiagaraDataChannel.h, строка 69 · function

```
bool FPCGWriteToNiagaraDataChannelElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-303037"></a>

## PCGAttributeNiagaraTraits::AreTypesCompatible

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Helpers/PCGAttributeNiagaraTraits.h, строка 12 · prototype

```
bool PCGAttributeNiagaraTraits::AreTypesCompatible(uint16 PCGType,const FNiagaraVariableBase & NiagaraVar,bool bPCGToNiagara)
```

[Разбор связанной реализации](symbols-0304.md#sym-303023)

<a id="sym-303038"></a>

## PCGAttributeNiagaraTraits::CallbackWithNiagaraType

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/Helpers/PCGAttributeNiagaraTraits.h, строка 15 · function

```
decltype(auto) PCGAttributeNiagaraTraits::CallbackWithNiagaraType(const FNiagaraVariableBase & NiagaraVar,Func Callback,Args &&...InArgs)
```

AST · строки 15–71

```
17 Операция — using ReturnType = decltype(Callback(double{}, std::forward<Args>(InArgs)...));
18 Объявляет — const FNiagaraTypeDefinition& NiagaraType = NiagaraVar.GetType();
20 Если (NiagaraType == FNiagaraTypeHelper::GetVector2DDef())
22   Возвращает Callback(FVector2D{}, std::forward<Args>(InArgs)...)
24 Иначе
24   Если (NiagaraType == FNiagaraTypeHelper::GetVectorDef() || NiagaraType == FNiagaraTypeDefinition::GetPositionDef())
26     Возвращает Callback(FVector{}, std::forward<Args>(InArgs)...)
28   Иначе
28     Если (NiagaraType == FNiagaraTypeHelper::GetVector4Def())
30       Возвращает Callback(FVector4{}, std::forward<Args>(InArgs)...)
32     Иначе
32       Если (NiagaraType == FNiagaraTypeDefinition::GetColorDef())
34         Возвращает Callback(FLinearColor{}, std::forward<Args>(InArgs)...)
36       Иначе
36         Если (NiagaraType == FNiagaraTypeHelper::GetQuatDef())
38           Возвращает Callback(FQuat{}, std::forward<Args>(InArgs)...)
40         Иначе
40           Если (NiagaraType == FNiagaraTypeHelper::GetDoubleDef())
42             Возвращает Callback(double{}, std::forward<Args>(InArgs)...)
44           Иначе
44             Если (NiagaraType == FNiagaraTypeDefinition::GetIntDef())
46               Возвращает Callback(int32{}, std::forward<Args>(InArgs)...)
48             Иначе
48               Если (NiagaraType == FNiagaraTypeDefinition::GetIDDef())
50                 Возвращает Callback(FNiagaraID{}, std::forward<Args>(InArgs)...)
52               Иначе
52                 Если (NiagaraType == FNiagaraTypeDefinition::GetBoolDef())
54                   Возвращает Callback(bool{}, std::forward<Args>(InArgs)...)
56                 Иначе
56                   Если (NiagaraType == FNiagaraTypeDefinition(FNiagaraSpawnInfo::StaticStruct()))
58                     Возвращает Callback(FNiagaraSpawnInfo{}, std::forward<Args>(InArgs)...)
60                   Иначе
62                     Если (std::is_same_v<ReturnType, void>)
64                       Завершает вызов без значения
66                     Иначе
68                       Возвращает ReturnType{}
```

<a id="sym-303039"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/PCGNiagaraInteropModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGNiagaraInterop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303040"></a>

## FPCGNiagaraInteropModule::SupportsDynamicReloading

Plugins/Experimental/PCGInterops/PCGNiagaraInterop/Source/PCGNiagaraInterop/Public/PCGNiagaraInteropModule.h, строка 14 · function

```
bool FPCGNiagaraInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-303041"></a>

## UPCGWaterSplineData::Initialize

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Data/PCGWaterSplineData.cpp, строка 22 · function

```
void UPCGWaterSplineData::Initialize(const UWaterSplineComponent * InSpline)
```

AST · строки 22–40

```
24 Вызывает check(InSpline && Metadata)
26 Вызывает Super::Initialize(InSpline)
28 Если (const UWaterSplineMetadata* WaterSplineMetadata = Cast<UWaterSplineMetadata>(InSpline->GetSplinePointsMetadata()))
30   Записывает в WaterSplineMetadataStruct.Depth значение WaterSplineMetadata->Depth
31   Записывает в WaterSplineMetadataStruct.WaterVelocityScalar значение WaterSplineMetadata->WaterVelocityScalar
32   Записывает в WaterSplineMetadataStruct.RiverWidth значение WaterSplineMetadata->RiverWidth
33   Записывает в WaterSplineMetadataStruct.AudioIntensity значение WaterSplineMetadata->AudioIntensity
35   Вызывает Metadata->CreateAttribute<float>(PCGWaterSplineDataConstants::DepthAttributeName, InSpline->WaterSplineDefaults.DefaultDepth, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/true)
36   Вызывает Metadata->CreateAttribute<float>(PCGWaterSplineDataConstants::WaterVelocityScalarAttributeName, InSpline->WaterSplineDefaults.DefaultVelocity, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/true)
37   Вызывает Metadata->CreateAttribute<float>(PCGWaterSplineDataConstants::RiverWidthAttributeName, InSpline->WaterSplineDefaults.DefaultWidth, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/true)
38   Вызывает Metadata->CreateAttribute<float>(PCGWaterSplineDataConstants::AudioIntensityAttributeName, InSpline->WaterSplineDefaults.DefaultAudioIntensity, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/true)
```

<a id="sym-303042"></a>

## UPCGWaterSplineData::SamplePoint

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Data/PCGWaterSplineData.cpp, строка 42 · function

```
bool UPCGWaterSplineData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 42–71

```
45 Объявляет — const FVector InPosition = Transform.GetLocation();
46 Объявляет — const float NearestPointKey = SplineStruct.FindInputKeyClosestToWorldLocation(InPosition);
47 Объявляет — FTransform NearestTransform = SplineStruct.GetTransformAtSplineInputKey(NearestPointKey, ESplineCoordinateSpace::World, true);
50 Объявляет — const FVector Scale = NearestTransform.GetScale3D();
51 Вызывает NearestTransform.SetScale3D(FVector(Scale.Y, Scale.X, Scale.Z))
53 Объявляет — const FVector LocalPoint = NearestTransform.InverseTransformPosition(InPosition);
56 Объявляет — const float Distance = LocalPoint.Length();
57 Если (Distance > 1.0f)
59   Возвращает false
61 Иначе
63   Записывает в OutPoint.Transform значение Transform
64   Вызывает OutPoint.SetLocalBounds(Bounds)
65   Записывает в OutPoint.Density значение 1.0f - Distance
67   Вызывает WriteMetadataToPoint(NearestPointKey, OutPoint, OutMetadata)
69   Возвращает true
```

<a id="sym-303043"></a>

## UPCGWaterSplineData::CopyInternal

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Data/PCGWaterSplineData.cpp, строка 73 · function

```
UPCGSpatialData * UPCGWaterSplineData::CopyInternal(FPCGContext * Context) const
```

AST · строки 73–81

```
75 Объявляет — UPCGWaterSplineData* NewSplineData = FPCGContext::NewObject_AnyThread<UPCGWaterSplineData>(Context);
76 Записывает в NewSplineData->WaterSplineMetadataStruct значение WaterSplineMetadataStruct
78 Вызывает CopySplineData(NewSplineData)
80 Возвращает NewSplineData
```

<a id="sym-303044"></a>

## UPCGWaterSplineData::GetTransformAtDistance

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Data/PCGWaterSplineData.cpp, строка 83 · function

```
FTransform UPCGWaterSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace,FBox * OutBounds) const
```

AST · строки 83–92

```
85 Объявляет — FTransform Transform = Super::GetTransformAtDistance(SegmentIndex, Distance, bWorldSpace, OutBounds);
88 Объявляет — const FVector Scale = Transform.GetScale3D();
89 Вызывает Transform.SetScale3D(FVector(Scale.Y, Scale.X, Scale.Z))
91 Возвращает Transform
```

<a id="sym-303045"></a>

## UPCGWaterSplineData::WriteMetadataToPoint

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Data/PCGWaterSplineData.cpp, строка 94 · function

```
void UPCGWaterSplineData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 94–126

```
98 Вызывает Super::WriteMetadataToPoint(InputKey, OutPoint, OutMetadata)
100 Если (!OutMetadata)
102   Завершает вызов без значения
105 Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
107 Если (FPCGMetadataAttribute<float>* DepthAttribute = OutMetadata->GetMutableTypedAttribute<float>(PCGWaterSplineDataConstants::DepthAttributeName))
109   Вызывает DepthAttribute->SetValue(OutPoint.MetadataEntry, WaterSplineMetadataStruct.Depth.Eval(InputKey))
112 Если (FPCGMetadataAttribute<float>* VelocityAttribute = OutMetadata->GetMutableTypedAttribute<float>(PCGWaterSplineDataConstants::WaterVelocityScalarAttributeName))
114   Вызывает VelocityAttribute->SetValue(OutPoint.MetadataEntry, WaterSplineMetadataStruct.WaterVelocityScalar.Eval(InputKey))
117 Если (FPCGMetadataAttribute<float>* WidthAttribute = OutMetadata->GetMutableTypedAttribute<float>(PCGWaterSplineDataConstants::RiverWidthAttributeName))
119   Вызывает WidthAttribute->SetValue(OutPoint.MetadataEntry, WaterSplineMetadataStruct.RiverWidth.Eval(InputKey))
122 Если (FPCGMetadataAttribute<float>* AudioIntensityAttribute = OutMetadata->GetMutableTypedAttribute<float>(PCGWaterSplineDataConstants::AudioIntensityAttributeName))
124   Вызывает AudioIntensityAttribute->SetValue(OutPoint.MetadataEntry, WaterSplineMetadataStruct.AudioIntensity.Eval(InputKey))
```

<a id="sym-303046"></a>

## UPCGGetWaterSplineSettings::UPCGGetWaterSplineSettings

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Elements/PCGGetWaterSpline.cpp, строка 13 · function

```
UPCGGetWaterSplineSettings::UPCGGetWaterSplineSettings()
```

Выполняет присваивание Mode из EPCGGetDataFromActorMode::ParseActorComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в Mode значение EPCGGetDataFromActorMode::ParseActorComponents
```

<a id="sym-303047"></a>

## UPCGGetWaterSplineSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Elements/PCGGetWaterSpline.cpp, строка 19 · function

```
FText UPCGGetWaterSplineSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "GetWaterSplineTooltip", "Builds a collection of data from WaterSplineComponents on the selected actors.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("GetWaterSplineTooltip", "Builds a collection of data from WaterSplineComponents on the selected actors.")
```

<a id="sym-303048"></a>

## UPCGGetWaterSplineSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Elements/PCGGetWaterSpline.cpp, строка 25 · function

```
FPCGElementPtr UPCGGetWaterSplineSettings::CreateElement() const
```

AST · строки 25–28

```
27 Возвращает MakeShared<FPCGGetWaterSplineElement>()
```

<a id="sym-303049"></a>

## FPCGGetWaterSplineElement::ProcessActor

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Elements/PCGGetWaterSpline.cpp, строка 30 · function

```
void FPCGGetWaterSplineElement::ProcessActor(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,AActor * FoundActor) const
```

AST · строки 30–57

```
32 Вызывает check(Context && Settings)
34 Если (!FoundActor || !IsValid(FoundActor))
36   Завершает вызов без значения
39 Объявляет — auto NameTagsToStringTags = [](const FName& InName) { return InName.ToString(); };
40 Объявляет — TSet<FString> ActorTags;
41 Вызывает Algo::Transform(FoundActor->Tags, ActorTags, NameTagsToStringTags)
44 Объявляет — TInlineComponentArray<UWaterSplineComponent*, 4> WaterSplines;
45 Вызывает FoundActor->GetComponents(WaterSplines)
47 Перебор — for (UWaterSplineComponent* WaterSplineComponent : WaterSplines)
49   Объявляет — UPCGWaterSplineData* SplineData = NewObject<UPCGWaterSplineData>();
50   Вызывает SplineData->Initialize(WaterSplineComponent)
52   Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
53   Записывает в TaggedData.Data значение SplineData
54   Вызывает Algo::Transform(WaterSplineComponent->ComponentTags, TaggedData.Tags, NameTagsToStringTags)
55   Вызывает TaggedData.Tags.Append(ActorTags)
```

<a id="sym-303050"></a>

## FPCGGetWaterSplineElement::ProcessActor::__anon2cc978b90102

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/Elements/PCGGetWaterSpline.cpp, строка 39 · function

```
FPCGGetWaterSplineElement::ProcessActor::__anon2cc978b90102(const FName& InName)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает InName.ToString()
```

<a id="sym-303051"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/PCGWaterInteropModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPCGWaterInteropModule,PCGWaterInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303052"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Private/PCGWaterInteropModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGWaterInterop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303053"></a>

## UPCGWaterSplineData::Initialize

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Data/PCGWaterSplineData.h, строка 40 · prototype

```
void UPCGWaterSplineData::Initialize(const UWaterSplineComponent * InSpline)
```

[Разбор связанной реализации](symbols-0304.md#sym-303041)

<a id="sym-303054"></a>

## UPCGWaterSplineData::SamplePoint

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Data/PCGWaterSplineData.h, строка 43 · prototype

```
bool UPCGWaterSplineData::SamplePoint(const FTransform & Transform,const FBox & Bounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303042)

Комментарий исходника

```
~Begin UPCGSpatialData interface
```

<a id="sym-303055"></a>

## UPCGWaterSplineData::CopyInternal

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Data/PCGWaterSplineData.h, строка 45 · prototype

```
UPCGSpatialData * UPCGWaterSplineData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303043)

<a id="sym-303056"></a>

## UPCGWaterSplineData::GetTransformAtDistance

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Data/PCGWaterSplineData.h, строка 49 · prototype

```
FTransform UPCGWaterSplineData::GetTransformAtDistance(int SegmentIndex,FVector::FReal Distance,bool bWorldSpace=true,FBox * OutBounds=nullptr) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303044)

Комментарий исходника

```
~Begin UPCGPolyLineData interface
```

<a id="sym-303057"></a>

## UPCGWaterSplineData::WriteMetadataToPoint

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Data/PCGWaterSplineData.h, строка 50 · prototype

```
void UPCGWaterSplineData::WriteMetadataToPoint(float InputKey,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303045)

<a id="sym-303058"></a>

## UPCGGetWaterSplineSettings::UPCGGetWaterSplineSettings

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 18 · prototype

```
UPCGGetWaterSplineSettings::UPCGGetWaterSplineSettings()
```

[Разбор связанной реализации](symbols-0304.md#sym-303046)

<a id="sym-303059"></a>

## UPCGGetWaterSplineSettings::GetDefaultNodeName

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 22 · function

```
FName UPCGGetWaterSplineSettings::GetDefaultNodeName() const
```

AST · строки 22–22

```
22 Возвращает FName(TEXT("GetWaterSplineData"))
```

<a id="sym-303060"></a>

## UPCGGetWaterSplineSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 23 · function

```
FText UPCGGetWaterSplineSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGGetWaterSplineElement", "NodeTitle", "Get Water Spline Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("PCGGetWaterSplineElement", "NodeTitle", "Get Water Spline Data")
```

<a id="sym-303061"></a>

## UPCGGetWaterSplineSettings::GetNodeTooltipText

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 24 · prototype

```
FText UPCGGetWaterSplineSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303047)

<a id="sym-303062"></a>

## UPCGGetWaterSplineSettings::CreateElement

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 28 · prototype

```
FPCGElementPtr UPCGGetWaterSplineSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303048)

<a id="sym-303063"></a>

## FPCGGetWaterSplineElement::ProcessActor

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/Elements/PCGGetWaterSpline.h, строка 35 · prototype

```
void FPCGGetWaterSplineElement::ProcessActor(FPCGContext * Context,const UPCGDataFromActorSettings * Settings,AActor * FoundActor) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303049)

<a id="sym-303064"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/PCGWaterInteropModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGWaterInterop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303065"></a>

## FPCGWaterInteropModule::SupportsDynamicReloading

Plugins/Experimental/PCGInterops/PCGWaterInterop/Source/PCGWaterInterop/Public/PCGWaterInteropModule.h, строка 14 · function

```
bool FPCGWaterInteropModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-303066"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::PCG_ASSIGN_TYPE_INFO

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Internal/Data/PCGMeshTerrainSectionData.h, строка 33 · prototype

```
UE::MeshPartition::UPCGMeshTerrainSectionData::PCG_ASSIGN_TYPE_INFO(FPCGDataTypeInfoMeshTerrainSection)
```

[Одноимённые определения макроса](macros.md#macro-1633)

Комментарий исходника

```
~ Begin UPCGData interface
```

<a id="sym-303067"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::DuplicateData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Internal/Data/PCGMeshTerrainSectionData.h, строка 35 · prototype

```
UPCGData * UE::MeshPartition::UPCGMeshTerrainSectionData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata=true) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303120)

<a id="sym-303068"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::GetSectionActor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Internal/Data/PCGMeshTerrainSectionData.h, строка 38 · prototype

```
AActor * UE::MeshPartition::UPCGMeshTerrainSectionData::GetSectionActor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-303069"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::SetSectionActor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Internal/Data/PCGMeshTerrainSectionData.h, строка 39 · prototype

```
void UE::MeshPartition::UPCGMeshTerrainSectionData::SetSectionActor(AActor * InSectionActor)
```

[Разбор связанной реализации](symbols-0304.md#sym-303118)

<a id="sym-303070"></a>

## UE::MeshPartition::MegaMeshQueryHelpers::GetOrthonormalImpactTransform

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 57 · function

```
FTransform UE::MeshPartition::MegaMeshQueryHelpers::GetOrthonormalImpactTransform(const FVector3d & HitPoint,const FVector3d & HitNormal)
```

AST · строки 57–66

```
60 Вызывает ensure(HitNormal.IsNormalized())
61 Объявляет — const FVector ArbitraryVector = (FMath::Abs(HitNormal.Y) < (1.f - UE_KINDA_SMALL_NUMBER) ? FVector::YAxisVector : FVector::ZAxisVector);
62 Объявляет — const FVector XAxis = (ArbitraryVector ^ HitNormal).GetSafeNormal();
63 Объявляет — const FVector YAxis = (HitNormal ^ XAxis);
65 Возвращает FTransform(XAxis, YAxis, HitNormal, HitPoint)
```

<a id="sym-303071"></a>

## UE::MeshPartition::MegaMeshQueryHelpers::CreateHitAttributes

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 68 · function

```
bool UE::MeshPartition::MegaMeshQueryHelpers::CreateHitAttributes(const MeshPartition::FPCGQueryParams & InQueryParams,UPCGMetadata * OutMetadata)
```

AST · строки 68–111

```
70 Если (!OutMetadata)
72   Возвращает false
75 Объявляет — auto CreateAttribute = [OutMetadata]<typename Type>(FName AttributeName, bool bShouldCreate, const Type& DefaultValue) { if (!bShouldCreate) { return true; } if (!OutMetadata->HasAttribute(AttributeName)) { if (OutMetadata->CreateAttribute<Type>(AttributeName, DefaultValue, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false)) { return true; } } return false; };
93 Объявляет — bool bResult = true;
94 Обновляет bResult операцией &= с CreateAttribute(MegaMeshQueryConstants::ImpactPointAttribute, InQueryParams.bGetImpactPoint, FVector::ZeroVector)
95 Обновляет bResult операцией &= с CreateAttribute(MegaMeshQueryConstants::ImpactNormalAttribute, InQueryParams.bGetImpactNormal, FVector::ZeroVector)
96 Обновляет bResult операцией &= с CreateAttribute(MegaMeshQueryConstants::ImpactDistanceAttribute, InQueryParams.bGetDistance, 0.0)
97 Обновляет bResult операцией &= с CreateAttribute(MegaMeshQueryConstants::FaceIndexAttribute, InQueryParams.bGetFaceIndex, int32{0})
98 Обновляет bResult операцией &= с CreateAttribute(MegaMeshQueryConstants::UVCoordAttribute, InQueryParams.bGetUVCoords, FVector2d::ZeroVector)
100 Перебор — for (const FName& Channel : InQueryParams.Channels)
102   Если (OutMetadata->HasAttribute(Channel))
104     Переходит к следующей итерации — continue;
107   Вызывает OutMetadata->CreateFloatAttribute(Channel, 0.f, true, true)
110 Возвращает bResult
```

<a id="sym-303072"></a>

## UE::MeshPartition::MegaMeshQueryHelpers::ApplyHitMetadata

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 113 · function

```
bool UE::MeshPartition::MegaMeshQueryHelpers::ApplyHitMetadata(const FVector3d & WorldHitPoint,const FVector3d & WorldHitNormal,int32 Tid,double DistanceAlongHitRay,const MeshPartition::FPCGQueryParams & InQueryParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata,bool bInShouldCreateAttributes)
```

AST · строки 113–160

```
123 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MegaMeshQueryHelpers::ApplyHitMetadata)
125 Если (!OutMetadata)
127   Возвращает false
130 Если (bInShouldCreateAttributes)
132   Вызывает CreateHitAttributes(InQueryParams, OutMetadata)
135 Объявляет — auto ApplyAttribute = [&OutPoint, OutMetadata]<typename Type>(FName AttributeName, const Type& Value, bool bShouldApply = true) { if (!bShouldApply) { return true; } if (FPCGMetadataAttribute<Type>* Attribute = OutMetadata->GetMutableTypedAttribute<Type>(AttributeName)) { OutMetadata->InitializeOnSet(OutPoint.MetadataEntry); Attribute->SetValue(OutPoint.MetadataEntry, Value); return true; } return false; };
152 Объявляет — bool bResult = true;
154 Обновляет bResult операцией &= с ApplyAttribute(MegaMeshQueryConstants::ImpactPointAttribute, WorldHitPoint, InQueryParams.bGetImpactPoint)
155 Обновляет bResult операцией &= с ApplyAttribute(MegaMeshQueryConstants::ImpactNormalAttribute, WorldHitNormal, InQueryParams.bGetImpactNormal)
156 Обновляет bResult операцией &= с ApplyAttribute(MegaMeshQueryConstants::ImpactDistanceAttribute, DistanceAlongHitRay, InQueryParams.bGetDistance)
157 Обновляет bResult операцией &= с ApplyAttribute(MegaMeshQueryConstants::FaceIndexAttribute, Tid, InQueryParams.bGetFaceIndex)
159 Возвращает bResult
```

<a id="sym-303073"></a>

## UE::MeshPartition::MegaMeshQueryHelpers::ApplyHitChannelsMetadata

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 162 · function

```
bool UE::MeshPartition::MegaMeshQueryHelpers::ApplyHitChannelsMetadata(const FMeshData * InMesh,int32 Tid,FVector3f BaryCoords,const MeshPartition::FPCGQueryParams & InQueryParams,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata)
```

AST · строки 162–227

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MegaMeshQueryHelpers::ApplyHitChannelsMetadata)
167 Если (!InMesh || !OutMetadata)
169   Возвращает false
172 Объявляет — const Geometry::FIndex3i TriVids = InMesh->GetTriangle(Tid);
174 Объявляет — bool bSetUVs = false;
175 Если (InQueryParams.bGetUVCoords)
177   Если (FPCGMetadataAttribute<FVector2d>* Attribute = OutMetadata->GetMutableTypedAttribute<FVector2d>(MegaMeshQueryConstants::UVCoordAttribute))
179     Объявляет — FVector2f UVValue = FVector2f::Zero();
181     Цикл — for (int VertIndex = 0; VertIndex < 3; ++VertIndex)
184       Объявляет — const FVector2f VertUV = InMesh->GetVertexUV(TriVids[VertIndex], 0);
185       Обновляет UVValue операцией += с VertUV * BaryCoords[VertIndex]
188     Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
189     Вызывает Attribute->SetValue(OutPoint.MetadataEntry, FVector2d(UVValue))
190     Записывает в bSetUVs значение true
194 Если (InQueryParams.Channels.IsEmpty())
196   Возвращает bSetUVs
199 Если (!bSetUVs)
201   Вызывает OutMetadata->InitializeOnSet(OutPoint.MetadataEntry)
204 Перебор — for (const FName& WeightLayerName : InMesh->GetWeightLayerNames())
206   Если (InQueryParams.Channels.Find(WeightLayerName) == INDEX_NONE)
208     Переходит к следующей итерации — continue;
211   Объявляет — FPCGMetadataAttribute<float>* Attribute = OutMetadata->GetMutableTypedAttribute<float>(WeightLayerName);
212   Если (!Attribute)
214     Переходит к следующей итерации — continue;
217   Объявляет — FVector3f TriValues;
218   Цикл — for (int i = 0; i < 3; ++i)
220     Записывает в TriValues[i] значение InMesh->GetWeightLayerValue(WeightLayerName, TriVids[i])
223   Вызывает Attribute->SetValue(OutPoint.MetadataEntry, BaryCoords.Dot(TriValues))
226 Возвращает true
```

<a id="sym-303074"></a>

## UE::MeshPartition::UPCGMeshPartitionData::Initialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 230 · function

```
void UE::MeshPartition::UPCGMeshPartitionData::Initialize(FPCGMeshPartitionElementContext * InContext,UWorld * InWorld,const FTransform & InTransform,const FBox & InBounds,const FBox & InLocalBounds)
```

AST с фрагментами · строки 230–267

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGMeshPartitionData::Initialize)
233 Записывает в World значение InWorld
234 Записывает в Transform значение InTransform
235 Записывает в Bounds значение InBounds
236 Записывает в LocalBounds значение InLocalBounds
238 Вызывает SectionDatas.SetNum(InContext->SectionDatas.Num())
239 Вызывает ParallelFor(InContext->SectionDatas.Num(), [&](int Index) { FSectionData& SectionData = SectionDatas[Index]; SectionData.MegaMeshActor = InContext->SectionDatas[Index].MegaMeshActor; if (MeshPartition::UPCGDataComponent* PCGData = InContext->SectionDatas[Index].PCGData.Get()) { SectionData.MeshData = PCGData->GetMesh(); SectionData.Transform = PCGData->GetOwner()->GetActorTransform(); SectionData.BuildSpatialTask = Tasks::Launch( TEXT("WaitSpatialDataBuild"), [&SectionData, PCGData] { SectionData.Spatial = PCGData->GetSpatial(); }, Tasks::Prerequisites(PCGData->GetSpatialBuildTask()) ); } #if WITH_EDITOR else if (InContext->SectionDatas[Index].MeshData.IsValid()) { SectionData.MeshData = InContext->SectionDatas[Index].MeshData; SectionData.Spatial = InContext->SectionDatas[Index].Spatial; SectionData.Transform = InContext->SectionDatas[Index].MeshDataTransform; } #endif // WITH_EDITOR })
```

<a id="sym-303075"></a>

## UE::MeshPartition::UPCGMeshPartitionData::Initialize::__anonecaaf5b40102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 240 · function

```
UE::MeshPartition::UPCGMeshPartitionData::Initialize::__anonecaaf5b40102(int Index)
```

Лямбда AST с фрагментами · строки 240–266

```
239 Захват лямбды — [&]
241 Объявляет — FSectionData& SectionData = SectionDatas[Index];
242 Записывает в SectionData.MegaMeshActor значение InContext->SectionDatas[Index].MegaMeshActor
244 Если (MeshPartition::UPCGDataComponent* PCGData = InContext->SectionDatas[Index].PCGData.Get())
246   Записывает в SectionData.MeshData значение PCGData->GetMesh()
247   Записывает в SectionData.Transform значение PCGData->GetOwner()->GetActorTransform()
249   Записывает в SectionData.BuildSpatialTask значение Tasks::Launch( TEXT("WaitSpatialDataBuild"), [&SectionData, PCGData] { SectionData.Spatial = PCGData->GetSpatial(); }, Tasks::Prerequisites(PCGData->GetSpatialBuildTask()) )
258 Ветка препроцессора — #if WITH_EDITOR
259   Объявляет — else if (InContext->SectionDatas[Index].MeshData.IsValid())
261   Записывает в SectionData.MeshData значение InContext->SectionDatas[Index].MeshData
262   Записывает в SectionData.Spatial значение InContext->SectionDatas[Index].Spatial
263   Записывает в SectionData.Transform значение InContext->SectionDatas[Index].MeshDataTransform
```

<a id="sym-303076"></a>

## UE::MeshPartition::UPCGMeshPartitionData::Initialize::__anonecaaf5b40102::__anonecaaf5b40202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 252 · function

```
UE::MeshPartition::UPCGMeshPartitionData::Initialize::__anonecaaf5b40102::__anonecaaf5b40202
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [&SectionData, PCGData]
253 Записывает в SectionData.Spatial значение PCGData->GetSpatial()
```

<a id="sym-303077"></a>

## UE::MeshPartition::UPCGMeshPartitionData::IsDataReady

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 269 · function

```
bool UE::MeshPartition::UPCGMeshPartitionData::IsDataReady() const
```

AST · строки 269–279

```
271 Перебор — for (const FSectionData& SectionData : SectionDatas)
273   Если (SectionData.BuildSpatialTask.IsValid() && !SectionData.BuildSpatialTask.IsCompleted())
275     Возвращает false
278 Возвращает true
```

<a id="sym-303078"></a>

## UE::MeshPartition::UPCGMeshPartitionData::AddToCrc

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 281 · function

```
void UE::MeshPartition::UPCGMeshPartitionData::AddToCrc(FArchiveCrc32 & InAr,bool bInFullDataCrc) const
```

AST · строки 281–292

```
283 Вызывает Super::AddToCrc(InAr, bInFullDataCrc)
286 Вызывает AddUIDToCrc(InAr)
290 Объявляет — bool bDefaultSamplingCVarState = PCGMegaMeshDataLocals::bRevertToDefaultSamplingToPointData;
291 Операция — InAr << bDefaultSamplingCVarState
```

<a id="sym-303079"></a>

## UE::MeshPartition::UPCGMeshPartitionData::SamplePoint

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 294 · function

```
bool UE::MeshPartition::UPCGMeshPartitionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

AST · строки 294–379

```
296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGMeshPartitionData::SamplePoint)
298 Вызывает check(World.IsValid())
300 Объявляет — const FVector RayOrigin = InTransform.GetLocation() - ((InTransform.GetLocation() - QueryParams.RayOrigin) | QueryParams.RayDirection) * QueryParams.RayDirection;
304 Объявляет — double BestHitDistance = TNumericLimits<double>::Max();
305 Объявляет — int32 BestHitTid = IndexConstants::InvalidID;
306 Объявляет — FVector3d BestHitBaryCoords;
307 Объявляет — FVector3d BestHitPointLocal;
308 Объявляет — FVector3d BestHitPointWorld;
309 Объявляет — int32 BestHitSectionIndex = IndexConstants::InvalidID;
311 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionDatas.Num(); ++SectionIndex)
313   Объявляет — const FSectionData& SectionData = SectionDatas[SectionIndex];
314   Объявляет — const FRay3d WorldRay(RayOrigin, QueryParams.RayDirection);
316   Объявляет — FRay3d LocalRay(SectionData.Transform.InverseTransformPosition(WorldRay.Origin), SectionData.Transform.InverseTransformVector(WorldRay.Direction), false /*bDirectionIsNormalized*/);
319   Если (!ensure(SectionData.Spatial && SectionData.Spatial->IsValid(/* bAllowUnsafeModifiedMeshQueries */ false)))
321     Переходит к следующей итерации — continue;
324   Объявляет — double HitTValue;
325   Объявляет — int32 HitTid;
326   Объявляет — FVector3d BaryCoords;
327   Если (!SectionData.Spatial->FindNearestHitTriangle(LocalRay, HitTValue, HitTid, BaryCoords))
329     Переходит к следующей итерации — continue;
334   Объявляет — FVector3d HitPoint = LocalRay.PointAt(HitTValue);
335   Объявляет — FVector3d WorldHitPoint = SectionData.Transform.TransformPosition(HitPoint);
336   Объявляет — double Distance = (WorldHitPoint - RayOrigin).Length();
338   Если (Distance < BestHitDistance)
340     Записывает в BestHitDistance значение Distance
341     Записывает в BestHitTid значение HitTid
342     Записывает в BestHitBaryCoords значение BaryCoords
343     Записывает в BestHitPointLocal значение HitPoint
344     Записывает в BestHitPointWorld значение WorldHitPoint
345     Записывает в BestHitSectionIndex значение SectionIndex
347     Если (QueryParams.bAcceptAnyHitSection)
349       Выходит из ближайшего цикла или switch — break;
354 Если (BestHitTid != IndexConstants::InvalidID && ensure(SectionDatas.IsValidIndex(BestHitSectionIndex)))
356   Объявляет — const FSectionData& SectionData = SectionDatas[BestHitSectionIndex];
357   Объявляет — const FMeshData* Mesh = SectionData.MeshData.Get();
358   Объявляет — const Geometry::FTransformSRT3d BaseTransform(SectionData.Transform);
359   Объявляет — FVector3d WorldHitNormal = BaseTransform.TransformNormal(Mesh->GetTriNormal(BestHitTid));
361   Записывает в OutPoint значение FPCGPoint(MegaMeshQueryHelpers::GetOrthonormalImpactTransform(BestHitPointWorld, WorldHitNormal), 1.0f, // Uncertain whether to use world position or local position here. Local position means that translating the mesh // and the sampler at the same time will keep results the same. On the other hand it means that seeds could repeat // across instances of the megamesh scattered through the world, and doing a shift of the mesh under the sampler // without actually changing the hit locations (e.g. translating a plane) gives different results. PCGHelpers::ComputeSeedFromPosition(BestHitPointLocal))
368   Если (OutMetadata)
370     Вызывает MegaMeshQueryHelpers::ApplyHitMetadata(BestHitPointWorld, WorldHitNormal, BestHitTid, BestHitDistance, QueryParams, OutPoint, OutMetadata, /* bShouldCreateAttributes */true)
372     Вызывает MegaMeshQueryHelpers::ApplyHitChannelsMetadata(Mesh, BestHitTid, FVector3f(BestHitBaryCoords), QueryParams, OutPoint, OutMetadata)
375   Возвращает true
378 Возвращает false
```

<a id="sym-303080"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreatePointArrayData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 381 · function

```
const UPCGPointArrayData * UE::MeshPartition::UPCGMeshPartitionData::CreatePointArrayData(FPCGContext * InContext,const FBox & InBounds) const
```

AST · строки 381–384

```
383 Возвращает Cast<UPCGPointArrayData>(CreateBasePointData(InContext, InBounds, UPCGPointArrayData::StaticClass()))
```

<a id="sym-303081"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreatePointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 386 · function

```
const UPCGPointData * UE::MeshPartition::UPCGMeshPartitionData::CreatePointData(FPCGContext * InContext,const FBox & InBounds) const
```

AST · строки 386–389

```
388 Возвращает Cast<UPCGPointData>(CreateBasePointData(InContext, InBounds, UPCGPointData::StaticClass()))
```

<a id="sym-303082"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreateBasePointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 390 · function

```
const UPCGBasePointData * UE::MeshPartition::UPCGMeshPartitionData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

AST · строки 390–546

```
392 Объявляет — using namespace PCGMegaMeshDataLocals;
394 Объявляет — UPCGBasePointData* Data = FPCGContext::NewObject_AnyThread<UPCGBasePointData>(Context, GetTransientPackage(), PointDataClass);
395 Вызывает Data->InitializeFromData(this)
397 Объявляет — FBox EffectiveBounds = Bounds;
398 Если (InBounds.IsValid)
400   Если (Bounds.IsValid)
402     Записывает в EffectiveBounds значение Bounds.Overlap(InBounds)
404   Иначе
406     Записывает в EffectiveBounds значение InBounds
412 Если (!EffectiveBounds.IsValid)
414   Возвращает Data
417 Если (bRevertToDefaultSamplingToPointData)
420   Объявляет — const PCGSurfaceSampler::FSurfaceSamplerParams Params;
421   Записывает в Data значение PCGSurfaceSampler::SampleSurface(Context, Params, /*InSurface=*/this, /*InBoundingShape=*/nullptr, EffectiveBounds, PointDataClass)
422   Возвращает Data
426 Объявляет — TArray<FName> WeightLayerNames = QueryParams.Channels;
427 Вызывает WeightLayerNames.SetNum(Algo::Unique(WeightLayerNames))
429 Объявляет — UPCGMetadata* PointMetadata = Data->MutableMetadata();
430 Цикл — for (int32 i = 0; i < WeightLayerNames.Num(); ++i)
432   Если (!ensure(PCGMetadataElementCommon::ClearOrCreateAttribute<float>(PointMetadata, WeightLayerNames[i])))
434     Вызывает WeightLayerNames.RemoveAtSwap(i)
435     Операция — --i
440 Объявляет — int32 PointIndex = 0;
442 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionDatas.Num(); ++SectionIndex)
444   Объявляет — const FSectionData& SectionData = SectionDatas[SectionIndex];
445   Если (!SectionData.MeshData)
447     Переходит к следующей итерации — continue;
450   Объявляет — int32 SectionStartIndex = PointIndex;
453   Объявляет — TArray<FVector3d> PointWorldPositions;
454   Объявляет — TArray<FVector3d> PointWorldNormals;
455   Объявляет — TMap<FName, TArray<float>> WeightValues;
456   Объявляет — TArray<FName> SectionWeightLayerNames = SectionData.MeshData->GetWeightLayerNames();
459   Объявляет — UE::Geometry::FTransformSRT3d SectionTransform(SectionData.Transform);
461   Перебор — for (int32 Vid : SectionData.MeshData->VertexIndicesItr())
463     Объявляет — FVector3d PointWorldPosition = SectionData.Transform.TransformPosition(SectionData.MeshData->GetVertex(Vid));
464     Если (!EffectiveBounds.IsInside(PointWorldPosition))
466       Переходит к следующей итерации — continue;
469     Вызывает PointWorldPositions.Add(PointWorldPosition)
471     Вызывает PointWorldNormals.Add(SectionTransform.TransformNormal(FVector(SectionData.MeshData->GetVertexNormal(Vid))))
473     Перебор — for (const FName& WeightLayer : SectionWeightLayerNames)
475       Объявляет — TArray<float>& Values = WeightValues.FindOrAdd(WeightLayer);
476       Объявляет — const float Value = SectionData.MeshData->GetWeightLayerValue(WeightLayer, Vid);
477       Вызывает Values.Add(Value)
480     Операция — ++PointIndex
483   Вызывает ensure(PointWorldPositions.Num() == PointWorldNormals.Num())
485   Если (PointWorldPositions.IsEmpty())
488     Переходит к следующей итерации — continue;
492   Вызывает Data->SetNumPoints(PointIndex, /*bInitializeValues*/ false)
493   Объявляет — TPCGValueRange<FTransform> TransformRange = Data->GetTransformValueRange();
494   Объявляет — TPCGValueRange<int32> SeedRange = Data->GetSeedValueRange();
495   Объявляет — TPCGValueRange<int64> MetadataEntryRange = Data->GetMetadataEntryValueRange();
497   Цикл — for (int32 VertIndex = 0; VertIndex < PointWorldPositions.Num(); ++VertIndex)
499     Объявляет — int32 OverallIndex = SectionStartIndex + VertIndex;
500     Записывает в TransformRange[OverallIndex] значение MegaMeshQueryHelpers::GetOrthonormalImpactTransform(PointWorldPositions[VertIndex], PointWorldNormals[VertIndex])
501     Записывает в SeedRange[OverallIndex] значение PCGHelpers::ComputeSeedFromPosition(PointWorldPositions[VertIndex])
502     Записывает в MetadataEntryRange[OverallIndex] значение PCGInvalidEntryKey
507   Объявляет — FPCGAttributePropertyInputSelector Selector;
508   Перебор — for (const FName& LayerName : WeightLayerNames)
510     Вызывает Selector.Update(LayerName.ToString())
511     Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateAccessor(Data, Selector);
512     Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateKeys(Data, Selector);
514     Если (!ensure(Accessor && Keys))
516       Переходит к следующей итерации — continue;
519     Объявляет — TArray<float>* Values = WeightValues.Find(LayerName);
520     Объявляет — bool bSetSuccessful = false;
521     Если (Values)
523       Записывает в bSetSuccessful значение Accessor->SetRange<float>(*Values, SectionStartIndex, *Keys)
525     Иначе
529       Объявляет — TArray<float> Zeros;
530       Объявляет — int32 SectionNumContainedVertices = PointIndex - SectionStartIndex;
531       Вызывает Zeros.SetNumZeroed(SectionNumContainedVertices)
532       Записывает в bSetSuccessful значение Accessor->SetRange<float>(Zeros, SectionStartIndex, *Keys)
535     Вызывает ensure(bSetSuccessful)
545 Возвращает Data
```

<a id="sym-303083"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CopyInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.cpp, строка 548 · function

```
UPCGSpatialData * UE::MeshPartition::UPCGMeshPartitionData::CopyInternal(FPCGContext * InContext) const
```

AST · строки 548–561

```
550 Объявляет — MeshPartition::UPCGMeshPartitionData* NewData = FPCGContext::NewObject_AnyThread<MeshPartition::UPCGMeshPartitionData>(InContext);
552 Вызывает CopyBaseSurfaceData(NewData)
554 Записывает в NewData->World значение World
555 Записывает в NewData->OriginatingComponent значение OriginatingComponent
556 Записывает в NewData->Bounds значение Bounds
557 Записывает в NewData->QueryParams значение QueryParams
558 Записывает в NewData->SectionDatas значение SectionDatas
560 Возвращает NewData
```

<a id="sym-303084"></a>

## UE::MeshPartition::UPCGMeshPartitionData::Initialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 111 · prototype

```
void UE::MeshPartition::UPCGMeshPartitionData::Initialize(FPCGMeshPartitionElementContext * InContext,UWorld * InWorld,const FTransform & InTransform,const FBox & InBounds=FBox (EForceInit::ForceInit),const FBox & InLocalBounds=FBox (EForceInit::ForceInit))
```

[Разбор связанной реализации](symbols-0304.md#sym-303074)

<a id="sym-303085"></a>

## UE::MeshPartition::UPCGMeshPartitionData::IsDataReady

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 112 · prototype

```
bool UE::MeshPartition::UPCGMeshPartitionData::IsDataReady() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303077)

<a id="sym-303086"></a>

## UE::MeshPartition::UPCGMeshPartitionData::AddToCrc

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 115 · prototype

```
void UE::MeshPartition::UPCGMeshPartitionData::AddToCrc(FArchiveCrc32 & InAr,bool bInFullDataCrc) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303078)

Комментарий исходника

```
~Begin UPCGData interface
```

<a id="sym-303087"></a>

## UE::MeshPartition::UPCGMeshPartitionData::GetBounds

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 119 · function

```
FBox UE::MeshPartition::UPCGMeshPartitionData::GetBounds() const
```

AST · строки 119–119

```
119 Возвращает Bounds
```

<a id="sym-303088"></a>

## UE::MeshPartition::UPCGMeshPartitionData::GetStrictBounds

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 120 · function

```
FBox UE::MeshPartition::UPCGMeshPartitionData::GetStrictBounds() const
```

AST · строки 120–120

```
120 Возвращает Bounds
```

<a id="sym-303089"></a>

## UE::MeshPartition::UPCGMeshPartitionData::IsBounded

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 121 · function

```
bool UE::MeshPartition::UPCGMeshPartitionData::IsBounded() const
```

AST · строки 121–121

```
121 Возвращает !!Bounds.IsValid
```

<a id="sym-303090"></a>

## UE::MeshPartition::UPCGMeshPartitionData::SamplePoint

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 122 · prototype

```
bool UE::MeshPartition::UPCGMeshPartitionData::SamplePoint(const FTransform & InTransform,const FBox & InBounds,FPCGPoint & OutPoint,UPCGMetadata * OutMetadata) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303079)

<a id="sym-303091"></a>

## UE::MeshPartition::UPCGMeshPartitionData::HasNonTrivialTransform

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 123 · function

```
bool UE::MeshPartition::UPCGMeshPartitionData::HasNonTrivialTransform() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-303092"></a>

## UE::MeshPartition::UPCGMeshPartitionData::GetNormal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 124 · function

```
FVector UE::MeshPartition::UPCGMeshPartitionData::GetNormal() const
```

AST · строки 124–124

```
124 Возвращает Transform.GetRotation().GetUpVector()
```

<a id="sym-303093"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CopyInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 126 · prototype

```
UPCGSpatialData * UE::MeshPartition::UPCGMeshPartitionData::CopyInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303083)

<a id="sym-303094"></a>

## UE::MeshPartition::UPCGMeshPartitionData::SupportsBoundedPointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 131 · function

```
bool UE::MeshPartition::UPCGMeshPartitionData::SupportsBoundedPointData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–131

```
131 Возвращает true
```

<a id="sym-303095"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreatePointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 132 · function

```
const UPCGPointData * UE::MeshPartition::UPCGMeshPartitionData::CreatePointData(FPCGContext * InContext) const
```

AST · строки 132–132

```
132 Возвращает CreatePointData(InContext, FBox(EForceInit::ForceInit))
```

<a id="sym-303096"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreatePointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 133 · prototype

```
const UPCGPointData * UE::MeshPartition::UPCGMeshPartitionData::CreatePointData(FPCGContext * InContext,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303081)

<a id="sym-303097"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreatePointArrayData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 134 · prototype

```
const UPCGPointArrayData * UE::MeshPartition::UPCGMeshPartitionData::CreatePointArrayData(FPCGContext * InContext,const FBox & InBounds) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303080)

<a id="sym-303098"></a>

## UE::MeshPartition::UPCGMeshPartitionData::CreateBasePointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionData.h, строка 164 · prototype

```
const UPCGBasePointData * UE::MeshPartition::UPCGMeshPartitionData::CreateBasePointData(FPCGContext * Context,const FBox & InBounds,TSubclassOf<UPCGBasePointData> PointDataClass) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303082)

<a id="sym-303099"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 8 · function

```
UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey(MeshPartition::EPCGQueryType InQueryType,FName InLayerName,double InSubPriority,bool bInIsFromPrevious,EPCGLayerSelectionKeyType InKeyType)
```

AST · строки 8–16

```
10 Инициализирует — : QueryType(InQueryType) , LayerName(InLayerName) , SubPriority(InSubPriority) , bIsFromPrevious(bInIsFromPrevious) , KeyType(InKeyType)
15 Пустое тело функции.
```

<a id="sym-303100"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::IsMatchingInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 18 · function

```
bool UE::MeshPartition::FPCGLayerSelectionKey::IsMatchingInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

AST · строки 18–84

```
20 Объявляет — const MeshPartition::FPCGLayerSelectionKey* OtherKey = InCustomKey.CastTo<MeshPartition::FPCGLayerSelectionKey>();
21 Вызывает check(OtherKey)
28 Если (KeyType == OtherKey->KeyType)
30   Если (QueryType != OtherKey->QueryType)
32     Возвращает false
35   Если (QueryType == MeshPartition::EPCGQueryType::IntermediateLayer)
37     Возвращает LayerName == OtherKey->LayerName && bIsFromPrevious == OtherKey->bIsFromPrevious
40   Если (QueryType == MeshPartition::EPCGQueryType::Intermediate)
42     Возвращает LayerName == OtherKey->LayerName && bIsFromPrevious == OtherKey->bIsFromPrevious && SubPriority == OtherKey->SubPriority
46   Иначе
48     Возвращает true
53 Объявляет — const MeshPartition::FPCGLayerSelectionKey* ListenerKey = this;
54 Если (KeyType != EPCGLayerSelectionKeyType::Listener)
56   Вызывает Swap(ListenerKey, OtherKey)
59 Выбор ветви — switch (ListenerKey->QueryType)
61   Ветка MeshPartition::EPCGQueryType::Base
62     Возвращает OtherKey->QueryType == MeshPartition::EPCGQueryType::Base
63   Ветка MeshPartition::EPCGQueryType::Final
64     Возвращает OtherKey->QueryType == MeshPartition::EPCGQueryType::Final
65   Ветка MeshPartition::EPCGQueryType::IntermediateLayer
66     Возвращает (OtherKey->QueryType == MeshPartition::EPCGQueryType::Intermediate || OtherKey->QueryType == MeshPartition::EPCGQueryType::IntermediateLayer) && OtherKey->LayerName == ListenerKey->LayerName // Either the change is from a previous layer, or we don't care that it's not (i.e. inclusive) && (OtherKey->bIsFromPrevious || !ListenerKey->bIsFromPrevious)
71   Ветка MeshPartition::EPCGQueryType::Intermediate
72     Возвращает (OtherKey->QueryType == MeshPartition::EPCGQueryType::Intermediate || OtherKey->QueryType == MeshPartition::EPCGQueryType::IntermediateLayer) && OtherKey->LayerName == ListenerKey->LayerName // Either the change is from a previous layer.. && (OtherKey->bIsFromPrevious // Or it is from a lower priority modifier... || OtherKey->SubPriority < ListenerKey->SubPriority // Or priority matches and we are ok with that || (OtherKey->SubPriority == ListenerKey->SubPriority && !ListenerKey->bIsFromPrevious))
81   Ветка default
82     Возвращает ensure(false)
```

<a id="sym-303101"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::EqualsInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 86 · function

```
bool UE::MeshPartition::FPCGLayerSelectionKey::EqualsInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

AST · строки 86–95

```
88 Объявляет — const MeshPartition::FPCGLayerSelectionKey* OtherKey = InCustomKey.CastTo<MeshPartition::FPCGLayerSelectionKey>();
89 Вызывает check(OtherKey)
90 Возвращает QueryType == OtherKey->QueryType && LayerName == OtherKey->LayerName && SubPriority == OtherKey->SubPriority && bIsFromPrevious == OtherKey->bIsFromPrevious && KeyType == OtherKey->KeyType
```

<a id="sym-303102"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::GetTypeHashInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 97 · function

```
uint32 UE::MeshPartition::FPCGLayerSelectionKey::GetTypeHashInternal() const
```

AST · строки 97–104

```
99 Объявляет — uint32 Hash = HashCombine(GetTypeHash(QueryType), GetTypeHash(LayerName));
100 Записывает в Hash значение HashCombine(Hash, GetTypeHash(SubPriority))
101 Записывает в Hash значение HashCombine(Hash, GetTypeHash(bIsFromPrevious))
102 Записывает в Hash значение HashCombine(Hash, GetTypeHash(KeyType))
103 Возвращает Hash
```

<a id="sym-303103"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::IsMatchingInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 106 · function

```
bool UE::MeshPartition::FPCGGlobalSelectionKey::IsMatchingInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

AST · строки 106–112

```
108 Объявляет — const MeshPartition::FPCGGlobalSelectionKey* OtherKey = InCustomKey.CastTo<MeshPartition::FPCGGlobalSelectionKey>();
109 Вызывает check(OtherKey)
111 Возвращает true
```

<a id="sym-303104"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::EqualsInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 114 · function

```
bool UE::MeshPartition::FPCGGlobalSelectionKey::EqualsInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

AST · строки 114–120

```
116 Объявляет — const MeshPartition::FPCGGlobalSelectionKey* OtherKey = InCustomKey.CastTo<MeshPartition::FPCGGlobalSelectionKey>();
117 Вызывает check(OtherKey)
119 Возвращает true
```

<a id="sym-303105"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::GetTypeHashInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.cpp, строка 122 · function

```
uint32 UE::MeshPartition::FPCGGlobalSelectionKey::GetTypeHashInternal() const
```

AST · строки 122–126

```
124 Объявляет — static uint32 Hash = GetTypeHash(MeshPartition::FPCGGlobalSelectionKey::StaticStruct()->GetFName());
125 Возвращает Hash
```

<a id="sym-303106"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 38 · prototype

```
UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303107"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 39 · prototype

```
UE::MeshPartition::FPCGLayerSelectionKey::FPCGLayerSelectionKey(MeshPartition::EPCGQueryType InQueryType,FName InLayerName=NAME_None,double InSubPriority=0,bool bInIsFromPrevious=false,EPCGLayerSelectionKeyType InKeyType=EPCGLayerSelectionKeyType::ChangeNotification)
```

[Разбор связанной реализации](symbols-0304.md#sym-303099)

<a id="sym-303108"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::GetScriptStruct

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 45 · function

```
UScriptStruct * UE::MeshPartition::FPCGLayerSelectionKey::GetScriptStruct() const
```

Возвращает результат FPCGLayerSelectionKey::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FPCGLayerSelectionKey::StaticStruct()
```

<a id="sym-303109"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::IsMatchingInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 85 · prototype

```
bool UE::MeshPartition::FPCGLayerSelectionKey::IsMatchingInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303100)

<a id="sym-303110"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::EqualsInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 86 · prototype

```
bool UE::MeshPartition::FPCGLayerSelectionKey::EqualsInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303101)

<a id="sym-303111"></a>

## UE::MeshPartition::FPCGLayerSelectionKey::GetTypeHashInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 87 · prototype

```
uint32 UE::MeshPartition::FPCGLayerSelectionKey::GetTypeHashInternal() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303102)

<a id="sym-303112"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::FPCGGlobalSelectionKey

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 99 · prototype

```
UE::MeshPartition::FPCGGlobalSelectionKey::FPCGGlobalSelectionKey()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303113"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::GetScriptStruct

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 101 · function

```
UScriptStruct * UE::MeshPartition::FPCGGlobalSelectionKey::GetScriptStruct() const
```

Возвращает результат FPCGGlobalSelectionKey::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FPCGGlobalSelectionKey::StaticStruct()
```

<a id="sym-303114"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::IsMatchingInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 108 · prototype

```
bool UE::MeshPartition::FPCGGlobalSelectionKey::IsMatchingInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303103)

<a id="sym-303115"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::EqualsInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 109 · prototype

```
bool UE::MeshPartition::FPCGGlobalSelectionKey::EqualsInternal(const FPCGCustomSelectionKey & InCustomKey) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303104)

<a id="sym-303116"></a>

## UE::MeshPartition::FPCGGlobalSelectionKey::GetTypeHashInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshPartitionSelectionKey.h, строка 110 · prototype

```
uint32 UE::MeshPartition::FPCGGlobalSelectionKey::GetTypeHashInternal() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303105)

<a id="sym-303117"></a>

## UE::MeshPartition::PCG_DEFINE_TYPE_INFO

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshTerrainSectionData.cpp, строка 13 · function

```
UE::MeshPartition::PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoMeshTerrainSection,UPCGMeshTerrainSectionData)
```

Возвращает результат SectionActor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13–18

```
17 Возвращает SectionActor.Get()
```

<a id="sym-303118"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::SetSectionActor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshTerrainSectionData.cpp, строка 20 · function

```
void UE::MeshPartition::UPCGMeshTerrainSectionData::SetSectionActor(AActor * InSectionActor)
```

Выполняет присваивание SectionActor из InSectionActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в SectionActor значение InSectionActor
```

<a id="sym-303119"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::AddToCrc

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshTerrainSectionData.cpp, строка 25 · function

```
void UE::MeshPartition::UPCGMeshTerrainSectionData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 25–31

```
27 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
30 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-303120"></a>

## UE::MeshPartition::UPCGMeshTerrainSectionData::DuplicateData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Data/PCGMeshTerrainSectionData.cpp, строка 33 · function

```
UPCGData * UE::MeshPartition::UPCGMeshTerrainSectionData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata) const
```

AST · строки 33–38

```
35 Объявляет — UPCGMeshTerrainSectionData* NewData = FPCGContext::NewObject_AnyThread<UPCGMeshTerrainSectionData>(Context);
36 Записывает в NewData->SectionActor значение SectionActor
37 Возвращает NewData
```

<a id="sym-303121"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 36 · function

```
FText UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Bake Mesh Terrain Section Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("NodeTitle", "Bake Mesh Terrain Section Mesh")
```

<a id="sym-303122"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 41 · function

```
FText UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Renders a mesh terrain section into a texture by UV unwrap.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("NodeTooltip", "Renders a mesh terrain section into a texture by UV unwrap.")
```

<a id="sym-303123"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetAdditionalTitleInformation

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 47 · function

```
FString UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetAdditionalTitleInformation() const
```

AST · строки 47–55

```
49 Если (const UEnum* EnumPtr = StaticEnum<EPCGMeshAttribute>())
51   Возвращает EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(BakeParams.Attribute)).ToString()
54 Возвращает FString()
```

<a id="sym-303124"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 57 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::InputPinProperties() const
```

AST · строки 57–63

```
59 Объявляет — TArray<FPCGPinProperties> PinProperties;
60 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeInfoMeshTerrainSection::AsId(), /*bInAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false);
61 Вызывает InputPin.SetRequiredPin()
62 Возвращает PinProperties
```

<a id="sym-303125"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 65 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::OutputPinProperties() const
```

AST · строки 65–71

```
67 Объявляет — TArray<FPCGPinProperties> PinProperties;
68 Объявляет — FPCGPinProperties& Pin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, EPCGDataType::RenderTarget);
69 Записывает в Pin.bAllowMultipleData значение false
70 Возвращает PinProperties
```

<a id="sym-303126"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 73 · function

```
FPCGElementPtr UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::CreateElement() const
```

AST · строки 73–76

```
75 Возвращает MakeShared<FPCGBakeMeshTerrainSectionMeshElement>()
```

<a id="sym-303127"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::~FPCGBakeMeshTerrainSectionMeshContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 78 · function

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::~FPCGBakeMeshTerrainSectionMeshContext()
```

AST · строки 78–91

```
80 Если (bPinnedLOD0)
82   Если (UStaticMesh* Mesh = StaticMesh.Get())
85     Если (Mesh->bForceMiplevelsToBeResident)
87       Записывает в Mesh->bForceMiplevelsToBeResident значение bPrevForceMipsResident
```

<a id="sym-303128"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 93 · function

```
void UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 93–101

```
95 Вызывает Collector.AddReferencedObject(StaticMesh)
96 Ветка препроцессора — #if WITH_EDITOR
97   Вызывает Collector.AddReferencedObject(PreviewComponent)
99 Вызывает Collector.AddReferencedObject(RenderTarget)
100 Вызывает Collector.AddReferencedObject(OutputRenderTargetData)
```

<a id="sym-303129"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 103 · function

```
bool UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 103–458

```
105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal)
106 Вызывает check(InContext)
108 Объявляет — FPCGBakeMeshTerrainSectionMeshContext* Context = static_cast<FPCGBakeMeshTerrainSectionMeshContext*>(InContext);
109 Объявляет — const UPCGBakeMeshTerrainSectionMeshSettings* Settings = Context->GetInputSettings<UPCGBakeMeshTerrainSectionMeshSettings>();
110 Вызывает check(Settings)
112 Объявляет — const TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
113 Если (Inputs.IsEmpty())
115   Возвращает true
118 Если (Inputs.Num() > 1)
120   Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, Context)
123 Объявляет — const UPCGMeshTerrainSectionData* SectionData = Cast<UPCGMeshTerrainSectionData>(Inputs[0].Data.Get());
124 Если (!SectionData)
126   Возвращает true
129 Объявляет — AActor* Actor = SectionData->GetSectionActor();
130 Если (!Actor)
132   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidActor", "Input section actor is no longer valid."), Context)
133   Возвращает true
136 Объявляет — auto SleepUntilNextTick = [Context]() { Context->bIsPaused = true; FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle); if (FPCGContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } }); };
150 Если (!Context->bSourceMeshSelected)
152   Объявляет — auto PickFirstNonNullMesh = [Context, Actor](TConstArrayView<TObjectPtr<UStaticMesh>> Meshes) { bool bMultiple = false; for (const TObjectPtr<UStaticMesh>& Mesh : Meshes) { if (!Mesh) { continue; } if (!Context->StaticMesh) { Context->StaticMesh = Mesh; } else { bMultiple = true; break; } } if (bMultiple) { PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("MultipleMeshes", "Section '{0}' contains more than one mesh; only the first will be used (multiple meshes per section is not supported at this time)."), FText::FromString(Actor->GetName())), Context); } };
179   Если (ACompiledSection* Compiled = Cast<ACompiledSection>(Actor))
181     Ветка препроцессора — #if WITH_EDITOR
182       Если (Compiled->IsPlaceholder())
184         Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Compiled section '%ls' is still a placeholder; deferring until built.", *Actor->GetName())
185         Вызывает SleepUntilNextTick()
186         Возвращает false
190     Вызывает PickFirstNonNullMesh(Compiled->GetStaticMeshes())
192   Ветка препроцессора — #if WITH_EDITOR
193     Вложенное определение — else if (APreviewSection* Preview = Cast<APreviewSection>(Actor))
210   Объявляет — bool bHasAnySource = Context->StaticMesh != nullptr;
211   Ветка препроцессора — #if WITH_EDITOR
212     Обновляет bHasAnySource операцией |= с Context->PreviewComponent != nullptr
215   Если (!bHasAnySource)
217     Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Section '%ls' has no mesh source available; nothing to bake.", *Actor->GetName())
218     Возвращает true
221   Записывает в Context->bSourceMeshSelected значение true
225 Если (UStaticMesh* Mesh = Context->StaticMesh.Get())
227   Ветка препроцессора — #if WITH_EDITOR
228     Если (Mesh->IsCompiling())
230       Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Section '%ls' static mesh '%ls' is still compiling; deferring.", *Actor->GetName(), *Mesh->GetName())
231       Вызывает SleepUntilNextTick()
232       Возвращает false
237   Если (!Context->bPinnedLOD0)
239     Записывает в Context->bPrevForceMipsResident значение Mesh->bForceMiplevelsToBeResident
240     Записывает в Mesh->bForceMiplevelsToBeResident значение true
241     Записывает в Context->bPinnedLOD0 значение true
244   Если (Mesh->HasPendingInitOrStreaming())
246     Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Section '%ls' static mesh '%ls' has GPU resources still initializing or streaming; deferring.", *Actor->GetName(), *Mesh->GetName())
247     Вызывает SleepUntilNextTick()
248     Возвращает false
251   Если (const FStaticMeshRenderData* RenderData = Mesh->GetRenderData())
253     Объявляет — const int32 CurrentFirstLOD = RenderData->GetCurrentFirstLODIdx(/*MinLODIdx=*/0);
254     Если (CurrentFirstLOD != 0)
256       Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Section '%ls' static mesh '%ls': LOD0 not resident yet (current first LOD=%d); deferring.", *Actor->GetName(), *Mesh->GetName(), CurrentFirstLOD)
257       Вызывает SleepUntilNextTick()
258       Возвращает false
263 Если (!Context->RenderTarget)
265   Объявляет — UTextureRenderTarget2D* RenderTarget = FPCGContext::NewObject_AnyThread<UTextureRenderTarget2D>(Context);
266   Записывает в RenderTarget->RenderTargetFormat значение Settings->BakeParams.Format.GetValue()
267   Записывает в RenderTarget->ClearColor значение FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
268   Записывает в RenderTarget->bAutoGenerateMips значение false
269   Записывает в RenderTarget->bCanCreateUAV значение false
270   Записывает в RenderTarget->TargetGamma значение 1.0f
271   Вызывает RenderTarget->InitAutoFormat(Settings->BakeParams.Resolution.X, Settings->BakeParams.Resolution.Y)
272   Вызывает RenderTarget->UpdateResourceImmediate(false)
274   Записывает в Context->RenderTarget значение RenderTarget
276   Записывает в Context->OutputRenderTargetData значение FPCGContext::NewObject_AnyThread<UPCGRenderTargetData>(Context)
277   Вызывает Context->OutputRenderTargetData->Initialize(RenderTarget, FTransform::Identity, /*bInTakeOwnershipOfRenderTarget=*/true)
280 Если (!Context->RenderTarget || !Context->OutputRenderTargetData)
282   Возвращает true
285 Если (!Context->bEnqueuedRenderCommand)
287   Объявляет — PCGUnwrapMesh::FUnwrapParams UnwrapParams;
288   Объявляет — bool bPreviewPath = false;
290   Объявляет — TRefCountPtr<const FStaticMeshLODResources> LODRef;
291   Ветка препроцессора — #if WITH_EDITOR
292     Записывает в bPreviewPath значение Context->PreviewComponent != nullptr
293     Объявляет — FMegaMeshCustomPreviewSceneProxy* PreviewSceneProxy = nullptr;
296   Записывает в UnwrapParams.UVChannelIndex значение Settings->BakeParams.UVChannelIndex
297   Записывает в UnwrapParams.Attribute значение static_cast<PCGUnwrapMesh::EMeshAttribute>(Settings->BakeParams.Attribute)
298   Записывает в UnwrapParams.Resolution значение Settings->BakeParams.Resolution
300   Ветка препроцессора — #if WITH_EDITOR
301     Если (bPreviewPath)
303       Объявляет — TSharedPtr<const FMeshData> PreviewMeshData = Context->PreviewComponent->GetMeshData();
304       Если (!PreviewMeshData.IsValid())
306         Возвращает true
309       Объявляет — const uint32 NumTris = static_cast<uint32>(PreviewMeshData->TriangleCount());
310       Объявляет — const uint32 NumTexCoords = static_cast<uint32>(PreviewMeshData->GetNumUVChannels());
312       Если (NumTris == 0)
314         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PreviewZeroTris", "Section '{0}' preview mesh has zero triangles."), FText::FromString(Actor->GetName())), Context)
315         Возвращает true
317       Иначе
317         Если (NumTexCoords == 0)
319           Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PreviewNoUVs", "Section '{0}' preview mesh has no UV channels."), FText::FromString(Actor->GetName())), Context)
320           Возвращает true
322         Иначе
322           Если (static_cast<uint32>(Settings->BakeParams.UVChannelIndex) >= NumTexCoords)
324             Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("PreviewUVChannelOutOfRange", "Section '{0}' preview mesh has {1} UV channel(s); requested UVChannelIndex {2} is out of range."), FText::FromString(Actor->GetName()), NumTexCoords, Settings->BakeParams.UVChannelIndex), Context)
325             Возвращает true
328       Записывает в PreviewSceneProxy значение Context->PreviewComponent->GetCustomSceneProxy()
329       Если (!PreviewSceneProxy)
331         Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Section '%ls' preview mesh component has no scene proxy yet; deferring.", *Actor->GetName())
332         Вызывает SleepUntilNextTick()
333         Возвращает false
336     Фрагмент с неоднозначным синтаксисом — else
339   Объявляет — UStaticMesh* Mesh = Context->StaticMesh.Get();
340   Вызывает check(Mesh)
342   Объявляет — const FStaticMeshRenderData* RenderData = Mesh->GetRenderData();
343   Если (!RenderData || RenderData->LODResources.IsEmpty())
345     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NoRenderData", "Static mesh '{0}' has no render data."), FText::FromName(Mesh->GetFName())), Context)
346     Возвращает true
349   Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[0];
350   Объявляет — const uint32 NumTris = LOD.GetNumTriangles();
351   Объявляет — const uint32 NumTexCoords = LOD.VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords();
353   Если (NumTris == 0)
355     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ZeroTris", "Static mesh '{0}' LOD0 has zero triangles (Nanite coarse fallback may be missing)."), FText::FromName(Mesh->GetFName())), Context)
356     Возвращает true
358   Иначе
358     Если (NumTexCoords == 0)
360       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NoUVs", "Static mesh '{0}' has no UV channels."), FText::FromName(Mesh->GetFName())), Context)
361       Возвращает true
363     Иначе
363       Если (static_cast<uint32>(Settings->BakeParams.UVChannelIndex) >= NumTexCoords)
365         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("UVChannelOutOfRange", "Static mesh '{0}' has {1} UV channel(s); requested UVChannelIndex {2} is out of range."), FText::FromName(Mesh->GetFName()), NumTexCoords, Settings->BakeParams.UVChannelIndex), Context)
366         Возвращает true
369       Иначе
369         Если (LOD.GetNumVertices() == 0 || LOD.BuffersSize == 0)
371           Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("LODNotResident", "Static mesh '{0}' LOD0 buffers are not resident (NumVerts={1}, BuffersSize={2}). Likely streamed-out or stripped."), FText::FromName(Mesh->GetFName()), LOD.GetNumVertices(), LOD.BuffersSize), Context)
372           Возвращает true
376   Записывает в LODRef значение TRefCountPtr<const FStaticMeshLODResources>(&LOD)
379   Объявляет — const int32 PaddingIterations = (Settings->BakeParams.Attribute == EPCGMeshAttribute::Mask) ? 0 : Settings->BakeParams.Padding;
381   Записывает в Context->bIsPaused значение true
383   Вызывает ENQUEUE_RENDER_COMMAND(PCGBakeMeshTerrainSectionMesh)( [ContextHandle = Context->GetOrCreateHandle() , UnwrapParams , LODRef = MoveTemp(LODRef) , PaddingIterations #if WITH_EDITOR , PreviewSceneProxy #endif ](FRHICommandListImmediate& RHICmdList) mutable { FPCGContext::FSharedContext<FPCGBakeMeshTerrainSectionMeshContext> SharedContext(ContextHandle); FPCGBakeMeshTerrainSectionMeshContext* LocalContext = SharedContext.Get(); if (!LocalContext) { return; } ON_SCOPE_EXIT { LocalContext->bIsPaused = false; }; #if WITH_EDITOR if (PreviewSceneProxy) { UnwrapParams.PositionBufferRHI = PreviewSceneProxy->GetPositionVertexBufferRHI(); UnwrapParams.TexCoordBufferRHI = PreviewSceneProxy->GetTexCoordVertexBufferRHI(); UnwrapParams.IndexBufferRHI = PreviewSceneProxy->GetIndexBufferRHI(); UnwrapParams.bFullPrecisionUVs = PreviewSceneProxy->GetUseFullPrecisionUVs(); UnwrapParams.NumVerts = PreviewSceneProxy->GetNumVertices(); UnwrapParams.NumTris = PreviewSceneProxy->GetNumTriangles(); UnwrapParams.NumTexCoords = PreviewSceneProxy->GetNumTexCoords(); } else #endif { check(LODRef); UnwrapParams.InitFromLOD(*LODRef); } if (!PCGUnwrapMesh::ValidateParams(UnwrapParams)) { return; } UTextureRenderTarget2D* RenderTarget = LocalContext->RenderTarget; FTextureRenderTargetResource* RTResource = RenderTarget ? RenderTarget->GetRenderTargetResource() : nullptr; FTextureRHIRef TargetRHI = RTResource ? RTResource->GetRenderTargetTexture() : FTextureRHIRef(); if (!TargetRHI) { return; } FRDGBuilder GraphBuilder(RHICmdList); FRDGTextureRef RDGOutput = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(TargetRHI, TEXT("PCGBakeMeshTerrainSectionMesh.Output"))); if (PCGUnwrapMesh::AddUnwrapMeshPass(GraphBuilder, RDGOutput, UnwrapParams)) { PCGDilate::AddDilatePass(GraphBuilder, RDGOutput, PaddingIterations); } else { PCGLog::LogErrorOnGraph(LOCTEXT("UnwrapPassFailed", "Failed to add unwrap mesh pass."), LocalContext); } GraphBuilder.Execute(); })
449   Записывает в Context->bEnqueuedRenderCommand значение true
450   Возвращает false
453 Объявляет — FPCGTaggedData& Output = Context->OutputData.TaggedData.Emplace_GetRef();
454 Записывает в Output.Data значение Context->OutputRenderTargetData
455 Записывает в Output.Pin значение PCGPinConstants::DefaultOutputLabel
457 Возвращает true
```

<a id="sym-303130"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 137 · function

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0102()
```

Лямбда AST · строки 137–147

```
136 Захват лямбды — [Context]
138 Записывает в Context->bIsPaused значение true
139 Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle); if (FPCGContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } })
```

<a id="sym-303131"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0102::__anon7a62432d0202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 140 · function

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0102::__anon7a62432d0202()
```

Лямбда AST · строки 140–146

```
139 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
141 Объявляет — FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle);
142 Если (FPCGContext* ContextPtr = SharedContext.Get())
144   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-303132"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 153 · function

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0302(TConstArrayView<TObjectPtr<UStaticMesh>> Meshes)
```

Лямбда AST · строки 153–177

```
152 Захват лямбды — [Context, Actor]
154 Объявляет — bool bMultiple = false;
155 Перебор — for (const TObjectPtr<UStaticMesh>& Mesh : Meshes)
157   Если (!Mesh)
159     Переходит к следующей итерации — continue;
162   Если (!Context->StaticMesh)
164     Записывает в Context->StaticMesh значение Mesh
166   Иначе
168     Записывает в bMultiple значение true
169     Выходит из ближайшего цикла или switch — break;
173 Если (bMultiple)
175   Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("MultipleMeshes", "Section '{0}' contains more than one mesh; only the first will be used (multiple meshes per section is not supported at this time)."), FText::FromString(Actor->GetName())), Context)
```

<a id="sym-303133"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.cpp, строка 392 · function

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal::__anon7a62432d0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST с фрагментами · строки 392–447

```
384 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle() , UnwrapParams , LODRef = MoveTemp(LODRef) , PaddingIterations #if WITH_EDITOR , PreviewSceneProxy #endif ]
393 Объявляет — FPCGContext::FSharedContext<FPCGBakeMeshTerrainSectionMeshContext> SharedContext(ContextHandle);
394 Объявляет — FPCGBakeMeshTerrainSectionMeshContext* LocalContext = SharedContext.Get();
395 Если (!LocalContext)
397   Завершает вызов без значения
400 Операция — ON_SCOPE_EXIT { LocalContext->bIsPaused = false; }
405 Ветка препроцессора — #if WITH_EDITOR
406   Если (PreviewSceneProxy)
408     Записывает в UnwrapParams.PositionBufferRHI значение PreviewSceneProxy->GetPositionVertexBufferRHI()
409     Записывает в UnwrapParams.TexCoordBufferRHI значение PreviewSceneProxy->GetTexCoordVertexBufferRHI()
410     Записывает в UnwrapParams.IndexBufferRHI значение PreviewSceneProxy->GetIndexBufferRHI()
411     Записывает в UnwrapParams.bFullPrecisionUVs значение PreviewSceneProxy->GetUseFullPrecisionUVs()
412     Записывает в UnwrapParams.NumVerts значение PreviewSceneProxy->GetNumVertices()
413     Записывает в UnwrapParams.NumTris значение PreviewSceneProxy->GetNumTriangles()
414     Записывает в UnwrapParams.NumTexCoords значение PreviewSceneProxy->GetNumTexCoords()
416   Фрагмент с неоднозначным синтаксисом — else
419 Вызывает check(LODRef)
420 Вызывает UnwrapParams.InitFromLOD(*LODRef)
423 Если (!PCGUnwrapMesh::ValidateParams(UnwrapParams))
425   Завершает вызов без значения
428 Объявляет — UTextureRenderTarget2D* RenderTarget = LocalContext->RenderTarget;
429 Объявляет — FTextureRenderTargetResource* RTResource = RenderTarget ? RenderTarget->GetRenderTargetResource() : nullptr;
430 Объявляет — FTextureRHIRef TargetRHI = RTResource ? RTResource->GetRenderTargetTexture() : FTextureRHIRef();
431 Если (!TargetRHI)
433   Завершает вызов без значения
436 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
437 Объявляет — FRDGTextureRef RDGOutput = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(TargetRHI, TEXT("PCGBakeMeshTerrainSectionMesh.Output")));
438 Если (PCGUnwrapMesh::AddUnwrapMeshPass(GraphBuilder, RDGOutput, UnwrapParams))
440   Вызывает PCGDilate::AddDilatePass(GraphBuilder, RDGOutput, PaddingIterations)
442 Иначе
444   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("UnwrapPassFailed", "Failed to add unwrap mesh pass."), LocalContext)
446 Вызывает GraphBuilder.Execute()
```

<a id="sym-303134"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 31 · function

```
FName UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeName() const
```

AST · строки 31–31

```
31 Возвращает FName(TEXT("BakeMeshTerrainSectionMesh"))
```

<a id="sym-303135"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 32 · prototype

```
FText UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303121)

<a id="sym-303136"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 33 · prototype

```
FText UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303122)

<a id="sym-303137"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 34 · function

```
EPCGSettingsType UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetType() const
```

AST · строки 34–34

```
34 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303138"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetAdditionalTitleInformation

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 36 · prototype

```
FString UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303123)

<a id="sym-303139"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303124)

<a id="sym-303140"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303125)

<a id="sym-303141"></a>

## UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 41 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGBakeMeshTerrainSectionMeshSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303126)

<a id="sym-303142"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::~FPCGBakeMeshTerrainSectionMeshContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 52 · prototype

```
UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::~FPCGBakeMeshTerrainSectionMeshContext()
```

[Разбор связанной реализации](symbols-0304.md#sym-303127)

<a id="sym-303143"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 55 · prototype

```
void UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0304.md#sym-303128)

<a id="sym-303144"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 85 · function

```
bool UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-303145"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 86 · function

```
bool UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-303146"></a>

## UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGBakeMeshTerrainSectionMesh.h, строка 89 · prototype

```
bool UE::MeshPartition::FPCGBakeMeshTerrainSectionMeshElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303129)

<a id="sym-303147"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 26 · function

```
FText UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Mesh Partition Grass Types". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("NodeTitle", "Get Mesh Partition Grass Types")
```

<a id="sym-303148"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 31 · function

```
FText UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Emits an attribute set with the landscape grass types declared by a mesh partition definition's material.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("NodeTooltip", "Emits an attribute set with the landscape grass types declared by a mesh partition definition's material.")
```

<a id="sym-303149"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 37 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::OutputPinProperties() const
```

AST · строки 37–43

```
39 Объявляет — TArray<FPCGPinProperties> PinProperties;
40 Объявляет — FPCGPinProperties& Pin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param);
41 Записывает в Pin.bAllowMultipleData значение false
42 Возвращает PinProperties
```

<a id="sym-303150"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 45 · function

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::CreateElement() const
```

AST · строки 45–48

```
47 Возвращает MakeShared<FPCGGetMeshPartitionGrassTypesElement>()
```

<a id="sym-303151"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 50 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 50–71

```
52 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshPartitionGrassTypesElement::PrepareDataInternal)
53 Вызывает check(InContext)
55 Объявляет — const UPCGGetMeshPartitionGrassTypesSettings* Settings = InContext->GetInputSettings<UPCGGetMeshPartitionGrassTypesSettings>();
56 Вызывает check(Settings)
58 Если (Settings->Definition.IsNull())
60   Возвращает true
63 Объявляет — FPCGGetMeshPartitionGrassTypesContext* Context = static_cast<FPCGGetMeshPartitionGrassTypesContext*>(InContext);
65 Если (!Context->WasLoadRequested())
67   Возвращает Context->RequestResourceLoad(Context, { Settings->Definition.ToSoftObjectPath() }, !Settings->bSynchronousLoad)
70 Возвращает true
```

<a id="sym-303152"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.cpp, строка 73 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 73–132

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshPartitionGrassTypesElement::ExecuteInternal)
76 Вызывает check(InContext)
78 Объявляет — const UPCGGetMeshPartitionGrassTypesSettings* Settings = InContext->GetInputSettings<UPCGGetMeshPartitionGrassTypesSettings>();
79 Вызывает check(Settings)
81 Объявляет — const UMeshPartitionDefinition* Definition = Settings->Definition.Get();
82 Если (!Definition)
84   Возвращает true
87 Объявляет — UMaterialInterface* MaterialInterface = Definition->GetMaterial();
88 Если (!MaterialInterface)
90   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("NoMaterial", "Mesh partition definition has no material assigned."), InContext)
91   Возвращает true
94 Объявляет — const UMaterial* Material = MaterialInterface->GetMaterial();
95 Если (!Material)
97   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("NoBaseMaterial", "Mesh partition definition material has no resolvable base material."), InContext)
98   Возвращает true
101 Объявляет — const TMap<FName, TObjectPtr<ULandscapeGrassType>> ValidNamedGrassTypes = UE::Landscape::Grass::FilterValidNamedGrassTypes(Material->GetCachedExpressionData().NamedGrassTypes);
103 Объявляет — UPCGParamData* OutParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
104 Вызывает check(OutParamData && OutParamData->Metadata)
106 Объявляет — FPCGMetadataAttribute<FName>* GrassNameAttribute = OutParamData->Metadata->CreateAttribute<FName>(Settings->GrassNameAttributeName, NAME_None, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false);
107 Если (!GrassNameAttribute)
109   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("GrassNameAttributeCreateFailed", "Failed to create attribute '{0}' on output parameter data."), FText::FromName(Settings->GrassNameAttributeName)), InContext)
110   Возвращает true
113 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* GrassTypeAttribute = OutParamData->Metadata->CreateAttribute<FSoftObjectPath>(Settings->GrassTypeAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false);
114 Если (!GrassTypeAttribute)
116   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("GrassTypeAttributeCreateFailed", "Failed to create attribute '{0}' on output parameter data."), FText::FromName(Settings->GrassTypeAttributeName)), InContext)
117   Возвращает true
120 Перебор — for (const TPair<FName, TObjectPtr<ULandscapeGrassType>>& Pair : ValidNamedGrassTypes)
122   Объявляет — const PCGMetadataEntryKey EntryKey = OutParamData->Metadata->AddEntry();
123   Вызывает GrassNameAttribute->SetValue(EntryKey, Pair.Key)
124   Вызывает GrassTypeAttribute->SetValue(EntryKey, FSoftObjectPath(Pair.Value))
127 Объявляет — FPCGTaggedData& Output = InContext->OutputData.TaggedData.Emplace_GetRef();
128 Записывает в Output.Data значение OutParamData
129 Записывает в Output.Pin значение PCGPinConstants::DefaultOutputLabel
131 Возвращает true
```

<a id="sym-303153"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 27 · function

```
FName UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("GetMeshPartitionGrassTypes"))
```

<a id="sym-303154"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 28 · prototype

```
FText UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303147)

<a id="sym-303155"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 29 · prototype

```
FText UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303148)

<a id="sym-303156"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 30 · function

```
EPCGSettingsType UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303157"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 34 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::InputPinProperties() const
```

AST · строки 34–34

```
34 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-303158"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303149)

<a id="sym-303159"></a>

## UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 36 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshPartitionGrassTypesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303150)

<a id="sym-303160"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 62 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-303161"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 63 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-303162"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 66 · prototype

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303151)

<a id="sym-303163"></a>

## UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionGrassTypes.h, строка 67 · prototype

```
bool UE::MeshPartition::FPCGGetMeshPartitionGrassTypesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303152)

<a id="sym-303164"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 19 · function

```
FText UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Mesh Partition Texel Sizes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("NodeTitle", "Get Mesh Partition Texel Sizes")
```

<a id="sym-303165"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 24 · function

```
FText UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Emits an attribute set with the channel textures and material cache texel sizes from a mesh partition definition.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NodeTooltip", "Emits an attribute set with the channel textures and material cache texel sizes from a mesh partition definition.")
```

<a id="sym-303166"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 30 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::OutputPinProperties() const
```

AST · строки 30–36

```
32 Объявляет — TArray<FPCGPinProperties> PinProperties;
33 Объявляет — FPCGPinProperties& Pin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param);
34 Записывает в Pin.bAllowMultipleData значение false
35 Возвращает PinProperties
```

<a id="sym-303167"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 38 · function

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::CreateElement() const
```

AST · строки 38–41

```
40 Возвращает MakeShared<FPCGGetMeshPartitionTexelSizesElement>()
```

<a id="sym-303168"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 43 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 43–64

```
45 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshPartitionTexelSizesElement::PrepareDataInternal)
46 Вызывает check(InContext)
48 Объявляет — const UPCGGetMeshPartitionTexelSizesSettings* Settings = InContext->GetInputSettings<UPCGGetMeshPartitionTexelSizesSettings>();
49 Вызывает check(Settings)
51 Если (Settings->Definition.IsNull())
53   Возвращает true
56 Объявляет — FPCGGetMeshPartitionTexelSizesContext* Context = static_cast<FPCGGetMeshPartitionTexelSizesContext*>(InContext);
58 Если (!Context->WasLoadRequested())
60   Возвращает Context->RequestResourceLoad(Context, { Settings->Definition.ToSoftObjectPath() }, !Settings->bSynchronousLoad)
63 Возвращает true
```

<a id="sym-303169"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.cpp, строка 66 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 66–106

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshPartitionTexelSizesElement::ExecuteInternal)
69 Вызывает check(InContext)
71 Объявляет — const UPCGGetMeshPartitionTexelSizesSettings* Settings = InContext->GetInputSettings<UPCGGetMeshPartitionTexelSizesSettings>();
72 Вызывает check(Settings)
74 Объявляет — const UMeshPartitionDefinition* Definition = Settings->Definition.Get();
75 Если (!Definition)
77   Возвращает true
80 Объявляет — UPCGParamData* OutParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
81 Вызывает check(OutParamData && OutParamData->Metadata)
83 Объявляет — FPCGMetadataAttribute<float>* ChannelAttribute = OutParamData->Metadata->CreateAttribute<float>(Settings->ChannelTexturesTexelSizeAttributeName, 0.0f, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false);
84 Если (!ChannelAttribute)
86   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ChannelAttributeCreateFailed", "Failed to create attribute '{0}' on output parameter data."), FText::FromName(Settings->ChannelTexturesTexelSizeAttributeName)), InContext)
87   Возвращает true
90 Объявляет — FPCGMetadataAttribute<float>* MaterialCacheAttribute = OutParamData->Metadata->CreateAttribute<float>(Settings->MaterialCacheTexelSizeAttributeName, 0.0f, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false);
91 Если (!MaterialCacheAttribute)
93   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("MaterialCacheAttributeCreateFailed", "Failed to create attribute '{0}' on output parameter data."), FText::FromName(Settings->MaterialCacheTexelSizeAttributeName)), InContext)
94   Возвращает true
97 Объявляет — const PCGMetadataEntryKey EntryKey = OutParamData->Metadata->AddEntry();
98 Вызывает ChannelAttribute->SetValue(EntryKey, Definition->GetChannelTexelSize())
99 Вызывает MaterialCacheAttribute->SetValue(EntryKey, Definition->GetMaterialCacheTexelSize())
101 Объявляет — FPCGTaggedData& Output = InContext->OutputData.TaggedData.Emplace_GetRef();
102 Записывает в Output.Data значение OutParamData
103 Записывает в Output.Pin значение PCGPinConstants::DefaultOutputLabel
105 Возвращает true
```

<a id="sym-303170"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 27 · function

```
FName UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeName() const
```

AST · строки 27–27

```
27 Возвращает FName(TEXT("GetMeshPartitionTexelSizes"))
```

<a id="sym-303171"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 28 · prototype

```
FText UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303164)

<a id="sym-303172"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 29 · prototype

```
FText UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303165)

<a id="sym-303173"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 30 · function

```
EPCGSettingsType UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::GetType() const
```

AST · строки 30–30

```
30 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303174"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 34 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::InputPinProperties() const
```

AST · строки 34–34

```
34 Возвращает TArray<FPCGPinProperties>()
```

<a id="sym-303175"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303166)

<a id="sym-303176"></a>

## UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 36 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshPartitionTexelSizesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303167)

<a id="sym-303177"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 62 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-303178"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 63 · function

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-303179"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 66 · prototype

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303168)

<a id="sym-303180"></a>

## UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshPartitionTexelSizes.h, строка 67 · prototype

```
bool UE::MeshPartition::FPCGGetMeshPartitionTexelSizesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303169)

<a id="sym-303181"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 33 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Mesh Terrain Section". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("NodeTitle", "Get Mesh Terrain Section")
```

<a id="sym-303182"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 38 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Emits one Mesh Terrain Section data per mesh terrain section that overlaps the generation volume.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("NodeTooltip", "Emits one Mesh Terrain Section data per mesh terrain section that overlaps the generation volume.")
```

<a id="sym-303183"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 44 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::OutputPinProperties() const
```

AST · строки 44–49

```
46 Объявляет — TArray<FPCGPinProperties> PinProperties;
47 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeInfoMeshTerrainSection::AsId())
48 Возвращает PinProperties
```

<a id="sym-303184"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 51 · function

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CreateElement() const
```

AST · строки 51–54

```
53 Возвращает MakeShared<FPCGGetMeshTerrainSectionElement>()
```

<a id="sym-303185"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 56 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 56–221

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshTerrainSectionElement::ExecuteInternal)
60 Объявляет — const UPCGGetMeshTerrainSectionSettings* Settings = InContext->GetInputSettings<UPCGGetMeshTerrainSectionSettings>();
61 Вызывает check(Settings)
63 Объявляет — IPCGGraphExecutionSource* ExecutionSource = InContext->ExecutionSource.Get();
64 Если (!ExecutionSource)
66   Возвращает true
69 Объявляет — const FBox InputBounds = PCGHelpers::GetGridBounds(ExecutionSource->GetExecutionState().GetTypedTarget<AActor>(), ExecutionSource);
70 Если (!InputBounds.IsValid)
72   Возвращает true
75 Объявляет — auto EmitSectionActor = [InContext](AActor* SectionActor) { UPCGMeshTerrainSectionData* OutData = FPCGContext::NewObject_AnyThread<UPCGMeshTerrainSectionData>(InContext); OutData->SetSectionActor(SectionActor); FPCGTaggedData& Output = InContext->OutputData.TaggedData.Emplace_GetRef(); Output.Data = OutData; };
84 Объявляет — FPCGActorSelectorSettings ActorSelector;
85 Записывает в ActorSelector.ActorFilter значение EPCGActorFilter::AllWorldActors
86 Записывает в ActorSelector.ActorSelection значение EPCGActorSelection::ByClass
87 Записывает в ActorSelector.bSelectMultiple значение true
89 Объявляет — auto SelfIgnoreCheck = [](const AActor*) -> bool { return true; };
91 Объявляет — UWorld* World = ExecutionSource->GetExecutionState().GetWorld();
93 Если (World && World->IsGameWorld())
96   Записывает в ActorSelector.ActorSelectionClass значение ACompiledSection::StaticClass()
99   Объявляет — auto GetMeshComponentBounds = [](const ACompiledSection* CompiledSection) -> FBox { FBox Bounds(ForceInit); if (CompiledSection) { for (const UMeshPartitionStaticMeshComponent* MeshComponent : CompiledSection->GetMeshComponents()) { Bounds += MeshComponent->Bounds.GetBox(); } } return Bounds; };
114   Объявляет — auto BoundsCheck = [&InputBounds, &GetMeshComponentBounds](const AActor* Actor) -> bool { const FBox Bounds = GetMeshComponentBounds(Cast<ACompiledSection>(Actor)); return Bounds.IsValid && InputBounds.Overlap(Bounds).GetVolume() > UE_KINDA_SMALL_NUMBER; };
120   Объявляет — TArray<AActor*> CompiledSectionActors = PCGActorSelector::FindActors(ActorSelector, ExecutionSource, BoundsCheck, SelfIgnoreCheck);
121   Перебор — for (AActor* Actor : CompiledSectionActors)
123     Если (ACompiledSection* CompiledSection = Cast<ACompiledSection>(Actor))
125       Вызывает EmitSectionActor(CompiledSection)
129 Ветка препроцессора — #if WITH_EDITOR
130   Операция — else { // Editor path: preview sections are owned by the partition's editor component, not top-level world actors.
		// The mesh partition actor's own bounds are not representative of its preview sections' bounds, so bounds filtering is deferred until we iterate preview sections below. ActorSelector.ActorSelectionClass = AMeshPartition::StaticClass()
136   Объявляет — auto BoundsCheck = [](const AActor*) -> bool { return true; };
138   Объявляет — TArray<AActor*> MeshPartitionActors = PCGActorSelector::FindActors(ActorSelector, ExecutionSource, BoundsCheck, SelfIgnoreCheck);
142   Перебор — for (AActor* PartitionActor : MeshPartitionActors)
144     Объявляет — AMeshPartition* MeshPartition = Cast<AMeshPartition>(PartitionActor);
145     Если (!MeshPartition)
147       Переходит к следующей итерации — continue;
150     Объявляет — UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent());
151     Если (EditorComponent && EditorComponent->IsAnyPreviewSectionBuildActive())
153       Вызывает UE_LOGF(LogPCGMegaMeshInterop, Verbose, "Mesh partition '%ls' has an active preview section build; deferring.", *MeshPartition->GetName())
155       Записывает в InContext->bIsPaused значение true
157       Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = InContext->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle); if (FPCGContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } })
166       Возвращает false
170   Объявляет — FPCGDynamicTrackingHelper DynamicTracking;
171   Вызывает DynamicTracking.EnableAndInitialize(InContext, /*NumKeysPerActor=*/2 * MeshPartitionActors.Num())
173   Перебор — for (AActor* Actor : MeshPartitionActors)
175     Объявляет — AMeshPartition* MeshPartition = Cast<AMeshPartition>(Actor);
176     Если (!MeshPartition)
178       Переходит к следующей итерации — continue;
181     Объявляет — UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MeshPartition->GetMeshPartitionComponent());
182     Если (!EditorComponent)
184       Переходит к следующей итерации — continue;
189     Объявляет — FPCGSelectionKey GlobalKey = FPCGSelectionKey::CreateFromObjectPtr(MeshPartition);
190     Объявляет — FPCGSelectionKey FinalKey(GlobalKey);
192     Вызывает FinalKey.CustomKey.InitializeAs<FPCGLayerSelectionKey>(EPCGQueryType::Final, /*LayerName=*/ NAME_None, /*SubPriority=*/0, /*bIsFromPrevious=*/false, EPCGLayerSelectionKeyType::Listener)
193     Вызывает DynamicTracking.AddToTracking(MoveTemp(FinalKey), /*bIsCulled=*/true)
195     Вызывает GlobalKey.CustomKey.InitializeAs<FPCGGlobalSelectionKey>()
196     Вызывает DynamicTracking.AddToTracking(MoveTemp(GlobalKey), /*bIsCulled=*/true)
198     Вызывает EditorComponent->ForAllPreviewSections([&EmitSectionActor, &InputBounds](APreviewSection* PreviewSection) { if (!PreviewSection) { return true; } const FBox PreviewBounds = PreviewSection->GetPreviewMeshBounds(); if (!PreviewBounds.IsValid || InputBounds.Overlap(PreviewBounds).GetVolume() <= UE_KINDA_SMALL_NUMBER) { return true; } EmitSectionActor(PreviewSection); return true; })
216   Вызывает DynamicTracking.Finalize(InContext)
217   Фрагмент с неоднозначным синтаксисом — }
220 Возвращает true
```

<a id="sym-303186"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 76 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0102(AActor* SectionActor)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [InContext]
77 Объявляет — UPCGMeshTerrainSectionData* OutData = FPCGContext::NewObject_AnyThread<UPCGMeshTerrainSectionData>(InContext);
78 Вызывает OutData->SetSectionActor(SectionActor)
80 Объявляет — FPCGTaggedData& Output = InContext->OutputData.TaggedData.Emplace_GetRef();
81 Записывает в Output.Data значение OutData
```

<a id="sym-303187"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 89 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0202(const AActor*)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает true
```

<a id="sym-303188"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 100 · function

```
FBox UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0302(const ACompiledSection* CompiledSection)
```

Лямбда AST · строки 100–112

```
99 Захват лямбды — []
101 Объявляет — FBox Bounds(ForceInit);
103 Если (CompiledSection)
105   Перебор — for (const UMeshPartitionStaticMeshComponent* MeshComponent : CompiledSection->GetMeshComponents())
107     Обновляет Bounds операцией += с MeshComponent->Bounds.GetBox()
111 Возвращает Bounds
```

<a id="sym-303189"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 115 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0402(const AActor* Actor)
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [&InputBounds, &GetMeshComponentBounds]
116 Объявляет — const FBox Bounds = GetMeshComponentBounds(Cast<ACompiledSection>(Actor));
117 Возвращает Bounds.IsValid && InputBounds.Overlap(Bounds).GetVolume() > UE_KINDA_SMALL_NUMBER
```

<a id="sym-303190"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0502

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 136 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0502(const AActor*)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает true
```

<a id="sym-303191"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0602

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 158 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0602()
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [ContextHandle = InContext->GetOrCreateHandle()]
159 Объявляет — FPCGContext::FSharedContext<FPCGContext> SharedContext(ContextHandle);
160 Если (FPCGContext* ContextPtr = SharedContext.Get())
162   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-303192"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0702

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.cpp, строка 199 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal::__anon49c359ed0702(APreviewSection* PreviewSection)
```

Лямбда AST · строки 199–213

```
198 Захват лямбды — [&EmitSectionActor, &InputBounds]
200 Если (!PreviewSection)
202   Возвращает true
205 Объявляет — const FBox PreviewBounds = PreviewSection->GetPreviewMeshBounds();
206 Если (!PreviewBounds.IsValid || InputBounds.Overlap(PreviewBounds).GetVolume() <= UE_KINDA_SMALL_NUMBER)
208   Возвращает true
211 Вызывает EmitSectionActor(PreviewSection)
212 Возвращает true
```

<a id="sym-303193"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 23 · function

```
FName UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("GetMeshTerrainSection"))
```

<a id="sym-303194"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 24 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303181)

<a id="sym-303195"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 25 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303182)

<a id="sym-303196"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 26 · function

```
EPCGSettingsType UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303197"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CanDynamicallyTrackKeys

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 27 · function

```
bool UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-303198"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 31 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::InputPinProperties() const
```

AST · строки 31–31

```
31 Возвращает {}
```

<a id="sym-303199"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 32 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303183)

<a id="sym-303200"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 33 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303184)

<a id="sym-303201"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 40 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-303202"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 41 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-303203"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSection.h, строка 44 · prototype

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303185)

<a id="sym-303204"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 22 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Mesh Terrain Section Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("NodeTitle", "Get Mesh Terrain Section Actor")
```

<a id="sym-303205"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 27 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Emits an attribute set with the soft object path to the actor of the given mesh terrain section.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("NodeTooltip", "Emits an attribute set with the soft object path to the actor of the given mesh terrain section.")
```

<a id="sym-303206"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 33 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::InputPinProperties() const
```

AST · строки 33–39

```
35 Объявляет — TArray<FPCGPinProperties> PinProperties;
36 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeInfoMeshTerrainSection::AsId(), /*bInAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false);
37 Вызывает InputPin.SetRequiredPin()
38 Возвращает PinProperties
```

<a id="sym-303207"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::OutputPinProperties() const
```

AST · строки 41–47

```
43 Объявляет — TArray<FPCGPinProperties> PinProperties;
44 Объявляет — FPCGPinProperties& Pin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param);
45 Записывает в Pin.bAllowMultipleData значение false
46 Возвращает PinProperties
```

<a id="sym-303208"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 49 · function

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::CreateElement() const
```

AST · строки 49–52

```
51 Возвращает MakeShared<FPCGGetMeshTerrainSectionActorElement>()
```

<a id="sym-303209"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.cpp, строка 54 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 54–103

```
56 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshTerrainSectionActorElement::ExecuteInternal)
57 Вызывает check(InContext)
59 Объявляет — const UPCGGetMeshTerrainSectionActorSettings* Settings = InContext->GetInputSettings<UPCGGetMeshTerrainSectionActorSettings>();
60 Вызывает check(Settings)
62 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
63 Если (Inputs.IsEmpty())
65   Возвращает true
68 Если (Inputs.Num() > 1)
70   Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, InContext)
73 Объявляет — const UPCGMeshTerrainSectionData* SectionData = Cast<UPCGMeshTerrainSectionData>(Inputs[0].Data.Get());
74 Если (!SectionData)
76   Возвращает true
79 Объявляет — AActor* Actor = SectionData->GetSectionActor();
80 Если (!Actor)
82   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidActor", "Input section actor is no longer valid."), InContext)
83   Возвращает true
86 Объявляет — UPCGParamData* OutParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
87 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* Attribute = OutParamData->Metadata->CreateAttribute<FSoftObjectPath>(Settings->OutputAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false);
89 Если (!Attribute)
91   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("AttributeCreateFailed", "Failed to create attribute '{0}' on output parameter data."), FText::FromName(Settings->OutputAttributeName)), InContext)
92   Возвращает true
95 Объявляет — const PCGMetadataEntryKey EntryKey = OutParamData->Metadata->AddEntry();
96 Вызывает Attribute->SetValue(EntryKey, FSoftObjectPath(Actor))
98 Объявляет — FPCGTaggedData& Output = InContext->OutputData.TaggedData.Emplace_GetRef();
99 Записывает в Output.Data значение OutParamData
100 Записывает в Output.Pin значение PCGPinConstants::DefaultOutputLabel
102 Возвращает true
```

<a id="sym-303210"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 23 · function

```
FName UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeName() const
```

AST · строки 23–23

```
23 Возвращает FName(TEXT("GetMeshTerrainSectionActor"))
```

<a id="sym-303211"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 24 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303204)

<a id="sym-303212"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 25 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303205)

<a id="sym-303213"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 26 · function

```
EPCGSettingsType UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::GetType() const
```

AST · строки 26–26

```
26 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303214"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 30 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303206)

<a id="sym-303215"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 31 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303207)

<a id="sym-303216"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 32 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionActorSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303208)

<a id="sym-303217"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 44 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-303218"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionActor.h, строка 47 · prototype

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionActorElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303209)

<a id="sym-303219"></a>

## UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetMeshPartitionDefinition

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 46 · function

```
const UMeshPartitionDefinition * UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetMeshPartitionDefinition(AActor * SectionActor)
```

AST · строки 46–65

```
48 Если (ACompiledSection* Compiled = Cast<ACompiledSection>(SectionActor))
50   Если (AMeshPartition* Parent = Compiled->GetParentMegaMesh())
52     Возвращает Parent->GetMeshPartitionDefinition()
55 Ветка препроцессора — #if WITH_EDITOR
56   Если (APreviewSection* Preview = Cast<APreviewSection>(SectionActor))
58     Если (AMeshPartition* Parent = Preview->GetParent())
60       Возвращает Parent->GetMeshPartitionDefinition()
64 Возвращает nullptr
```

<a id="sym-303220"></a>

## UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 67 · function

```
const TArray<uint8> * UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTable(AActor * SectionActor)
```

AST · строки 67–80

```
69 Если (ACompiledSection* Compiled = Cast<ACompiledSection>(SectionActor))
71   Возвращает &Compiled->GetChannelTable()
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (APreviewSection* Preview = Cast<APreviewSection>(SectionActor))
76     Возвращает &Preview->GetChannelTable()
79 Возвращает nullptr
```

<a id="sym-303221"></a>

## UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTexture

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 82 · function

```
UTexture * UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTexture(AActor * SectionActor)
```

AST · строки 82–95

```
84 Если (ACompiledSection* Compiled = Cast<ACompiledSection>(SectionActor))
86   Возвращает Compiled->GetChannelTexture()
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (APreviewSection* Preview = Cast<APreviewSection>(SectionActor))
91     Возвращает Preview->GetChannelTexture()
94 Возвращает nullptr
```

<a id="sym-303222"></a>

## UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::ResolveSliceForChannel

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 97 · function

```
int32 UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::ResolveSliceForChannel(FName ChannelName,const TArray<FName> & GlobalChannels,const TArray<uint8> & ChannelTable)
```

AST · строки 97–107

```
99 Объявляет — const int32 GlobalIndex = GlobalChannels.IndexOfByKey(ChannelName);
100 Если (GlobalIndex == INDEX_NONE || !ChannelTable.IsValidIndex(GlobalIndex))
102   Возвращает INDEX_NONE
105 Объявляет — const uint8 Slice = ChannelTable[GlobalIndex];
106 Возвращает Slice == AbsentChannelSentinel ? INDEX_NONE : static_cast<int32>(Slice)
```

<a id="sym-303223"></a>

## UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::IsTextureFullyStreamedIn

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 109 · function

```
bool UE::MeshPartition::PCGGetMeshTerrainSectionChannelTexturesHelpers::IsTextureFullyStreamedIn(UTexture * InTexture)
```

AST с фрагментами · строки 109–117

```
111 Возвращает InTexture #if WITH_EDITOR && !InTexture->IsDefaultTexture() #endif && !InTexture->HasPendingInitOrStreaming() && InTexture->IsFullyStreamedIn()
```

<a id="sym-303224"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 121 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Mesh Terrain Section Channel Textures". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает LOCTEXT("NodeTitle", "Get Mesh Terrain Section Channel Textures")
```

<a id="sym-303225"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 126 · function

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Emits the input mesh terrain section's baked channel textures.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает LOCTEXT("NodeTooltip", "Emits the input mesh terrain section's baked channel textures.")
```

<a id="sym-303226"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 132 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::InputPinProperties() const
```

AST · строки 132–138

```
134 Объявляет — TArray<FPCGPinProperties> PinProperties;
135 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeInfoMeshTerrainSection::AsId(), /*bInAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false);
136 Вызывает InputPin.SetRequiredPin()
137 Возвращает PinProperties
```

<a id="sym-303227"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 140 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::OutputPinProperties() const
```

AST · строки 140–153

```
142 Объявляет — TArray<FPCGPinProperties> PinProperties;
143 Если (bOutputTextureArray)
145   Объявляет — FPCGPinProperties& Pin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeInfoTexture2DArray::AsId());
146   Записывает в Pin.bAllowMultipleData значение false
148 Иначе
150   Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeInfoTexture2D::AsId())
152 Возвращает PinProperties
```

<a id="sym-303228"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 155 · function

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::CreateElement() const
```

AST · строки 155–158

```
157 Возвращает MakeShared<FPCGGetMeshTerrainSectionChannelTexturesElement>()
```

<a id="sym-303229"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::~FPCGGetMeshTerrainSectionChannelTexturesContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 160 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::~FPCGGetMeshTerrainSectionChannelTexturesContext()
```

AST · строки 160–173

```
162 Если (bStreamingRequested)
164   Если (UTexture* SourceTexture = SourceChannelTextureArray.Get())
167     Если (SourceTexture->bForceMiplevelsToBeResident)
169       Записывает в SourceTexture->bForceMiplevelsToBeResident значение bPriorForceMipsResident
```

<a id="sym-303230"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 175 · function

```
void UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 175–188

```
177 Если (OutputTextureArrayData)
179   Вызывает Collector.AddReferencedObject(OutputTextureArrayData)
182 Вызывает Collector.AddReferencedObjects(OutputTextureDatas)
184 Если (BlackTexture)
186   Вызывает Collector.AddReferencedObject(BlackTexture)
```

<a id="sym-303231"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 190 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 190–590

```
192 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal)
194 Объявляет — FPCGGetMeshTerrainSectionChannelTexturesContext* Context = static_cast<FPCGGetMeshTerrainSectionChannelTexturesContext*>(InContext);
195 Объявляет — const UPCGGetMeshTerrainSectionChannelTexturesSettings* Settings = Context->GetInputSettings<UPCGGetMeshTerrainSectionChannelTexturesSettings>();
196 Вызывает check(Settings)
199 Если (!Context->bChannelsResolved)
201   Объявляет — const TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
202   Если (Inputs.IsEmpty())
204     Возвращает true
207   Если (Inputs.Num() > 1)
209     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, Context)
212   Объявляет — const UPCGMeshTerrainSectionData* SectionData = Cast<UPCGMeshTerrainSectionData>(Inputs[0].Data.Get());
213   Если (!SectionData)
215     Возвращает true
218   Объявляет — AActor* Actor = SectionData->GetSectionActor();
219   Если (!Actor)
221     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidActor", "Input section actor is not valid."), Context)
222     Возвращает true
225   Объявляет — UTexture* ChannelTextureArray = PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTexture(Actor);
226   Если (!ChannelTextureArray)
228     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NoChannelTexture", "Section '{0}' has no channel texture."), FText::FromString(Actor->GetName())), Context)
229     Возвращает true
232   Объявляет — const TArray<uint8>* ChannelTablePtr = PCGGetMeshTerrainSectionChannelTexturesHelpers::GetChannelTable(Actor);
233   Если (!ChannelTablePtr)
235     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NoChannelTable", "Section '{0}' has no channel table."), FText::FromString(Actor->GetName())), Context)
236     Возвращает true
239   Объявляет — const UMeshPartitionDefinition* Definition = PCGGetMeshTerrainSectionChannelTexturesHelpers::GetMeshPartitionDefinition(Actor);
240   Если (!Definition)
242     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NoDefinition", "Section '{0}' has no mesh partition definition."), FText::FromString(Actor->GetName())), Context)
243     Возвращает true
246   Объявляет — const TArray<FName> GlobalChannels = Definition->GetChannelNames();
250   Если (Settings->bExcludeSelectedChannels)
253     Вызывает Context->EffectiveChannelNames.Reserve(GlobalChannels.Num())
254     Вызывает Context->EffectiveSliceIndices.Reserve(GlobalChannels.Num())
256     Перебор — for (const FName& Name : GlobalChannels)
258       Если (Settings->SelectedChannels.Contains(Name))
260         Переходит к следующей итерации — continue;
263       Объявляет — const int32 Slice = PCGGetMeshTerrainSectionChannelTexturesHelpers::ResolveSliceForChannel(Name, GlobalChannels, *ChannelTablePtr);
265       Если (Slice == INDEX_NONE && Settings->bDropMissingChannels)
267         Переходит к следующей итерации — continue;
270       Вызывает Context->EffectiveChannelNames.Add(Name)
271       Вызывает Context->EffectiveSliceIndices.Add(Slice)
274   Иначе
277     Вызывает Context->EffectiveChannelNames.Reserve(Settings->SelectedChannels.Num())
278     Вызывает Context->EffectiveSliceIndices.Reserve(Settings->SelectedChannels.Num())
280     Перебор — for (const FName& Name : Settings->SelectedChannels)
282       Объявляет — const int32 Slice = PCGGetMeshTerrainSectionChannelTexturesHelpers::ResolveSliceForChannel(Name, GlobalChannels, *ChannelTablePtr);
284       Если (Slice == INDEX_NONE && Settings->bDropMissingChannels)
286         Переходит к следующей итерации — continue;
289       Вызывает Context->EffectiveChannelNames.Add(Name)
290       Вызывает Context->EffectiveSliceIndices.Add(Slice)
294   Если (Context->EffectiveChannelNames.IsEmpty())
296     Возвращает true
299   Записывает в Context->SourceChannelTextureArray значение ChannelTextureArray
300   Записывает в Context->SectionActor значение Actor
303   Если (Settings->bOutputTextureArray)
305     Объявляет — bool bIsIdentityMapping = true;
306     Цикл — for (int32 EffectiveSliceIndex = 0; EffectiveSliceIndex < Context->EffectiveSliceIndices.Num(); ++EffectiveSliceIndex)
308       Если (Context->EffectiveSliceIndices[EffectiveSliceIndex] != EffectiveSliceIndex)
310         Записывает в bIsIdentityMapping значение false
311         Выходит из ближайшего цикла или switch — break;
315     Если (bIsIdentityMapping)
317       Если (UTexture2DArray* SourceArray = Cast<UTexture2DArray>(ChannelTextureArray))
319         Если (SourceArray->GetArraySize() == Context->EffectiveSliceIndices.Num())
321           Записывает в Context->bUseFastPath значение true
327   Записывает в Context->bChannelsResolved значение true
330 Объявляет — UTexture* SourceTexture = Context->SourceChannelTextureArray.Get();
331 Объявляет — AActor* SectionActor = Context->SectionActor.Get();
332 Если (!SourceTexture || !SectionActor)
334   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("StaleSection", "Section actor or channel texture became invalid during execution."), Context)
335   Возвращает true
339 Если (!Context->bStreamingComplete)
341   Если (!Context->bStreamingRequested)
345     Записывает в Context->bPriorForceMipsResident значение SourceTexture->bForceMiplevelsToBeResident
346     Записывает в SourceTexture->bForceMiplevelsToBeResident значение true
347     Записывает в Context->bStreamingRequested значение true
350   Если (!PCGGetMeshTerrainSectionChannelTexturesHelpers::IsTextureFullyStreamedIn(SourceTexture))
352     Если (Context->StreamingWaitStartTime == 0.0)
354       Записывает в Context->StreamingWaitStartTime значение FPlatformTime::Seconds()
355       Вызывает UE_LOGF(LogPCG, Log, "Waiting for channel texture '%ls' on section '%ls' to stream in.", *SourceTexture->GetName(), *SectionActor->GetName())
358     Записывает в Context->bIsPaused значение true
360     Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(ContextHandle); if (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } })
369     Возвращает false
372   Если (Context->StreamingWaitStartTime > 0.0)
374     Объявляет — const double WaitSeconds = FPlatformTime::Seconds() - Context->StreamingWaitStartTime;
375     Вызывает UE_LOGF(LogPCG, Log, "Channel texture '%ls' on section '%ls' streamed in after %.2fs.", *SourceTexture->GetName(), *SectionActor->GetName(), WaitSeconds)
378   Записывает в Context->bStreamingComplete значение true
382 Объявляет — const bool bNeedsComposite = Settings->bOutputTextureArray && !Context->bUseFastPath;
383 Если (bNeedsComposite && !Context->bRenderingComplete)
385   Если (!Context->bCompositeScheduled)
387     Объявляет — FTextureResource* Resource = SourceTexture->GetResource();
388     Объявляет — FRHITexture* SourceRHI = nullptr;
390     Если (Resource)
392       Записывает в SourceRHI значение Resource->GetTextureRHI()
395     Если (!SourceRHI)
397       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NoSourceRHI", "Section '{0}' channel texture has no RHI resource."), FText::FromString(SectionActor->GetName())), Context)
398       Возвращает true
401     Записывает в Context->bIsPaused значение true
402     Записывает в Context->bCompositeScheduled значение true
404     Вызывает ENQUEUE_RENDER_COMMAND(PCGCompositeMeshTerrainChannelTextures)( [WeakHandle = Context->GetOrCreateHandle(), SourceRHIRef = FTextureRHIRef(SourceRHI)](FRHICommandListImmediate& RHICmdList) { FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(WeakHandle); FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get(); if (!ContextPtr) { return; } const TArray<int32>& SliceMapping = ContextPtr->EffectiveSliceIndices; const FRHITextureDesc& SourceDesc = SourceRHIRef->GetDesc(); const FIntPoint Resolution(SourceDesc.Extent.X, SourceDesc.Extent.Y); FRDGBuilder GraphBuilder(RHICmdList); FRDGTextureRef SrcRDG = RegisterExternalTexture(GraphBuilder, SourceRHIRef.GetReference(), TEXT("PCGSrcChannelArray")); // Narrow the source format to a render-targetable equivalent. BC and other UAV/RT-incompatible formats // (e.g. BC4 weight textures) cannot be the dest of an RT clear or be written as typed UAV, so we route // them through PCG's canonical render-target format and back. AddDrawTexturePass still takes the // hardware-copy fast path when source and dest formats match (i.e. non-BC sources pass through unchanged). const EPCGRenderTargetFormat ComputeFormat = PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat(SourceDesc.Format); const EPixelFormat DstFormat = PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat(ComputeFormat); // TargetArraySlicesIndependently is required so we can bind individual non-zero slices as RT / per-slice // clear; otherwise the RHI rejects FirstSliceIndex > 0 unless GRHIGlobals.SupportsBindingTexArrayPerSlice. const FRDGTextureDesc DstDesc = FRDGTextureDesc::Create2DArray(Resolution, DstFormat, FClearValueBinding::Transparent, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::TargetArraySlicesIndependently, static_cast<uint16>(SliceMapping.Num()), /*NumMips=*/1); FRDGTextureRef DstRDG = GraphBuilder.CreateTexture(DstDesc, TEXT("PCGCompositedChannelArray")); const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); for (int32 DstSlice = 0; DstSlice < SliceMapping.Num(); ++DstSlice) { const int32 SrcSlice = SliceMapping[DstSlice]; if (SrcSlice >= 0) { FRDGDrawTextureInfo DrawInfo; DrawInfo.Size = Resolution; DrawInfo.SourceSliceIndex = static_cast<uint32>(SrcSlice); DrawInfo.DestSliceIndex = static_cast<uint32>(DstSlice); DrawInfo.NumSlices = 1; AddDrawTexturePass(GraphBuilder, ShaderMap, SrcRDG, DstRDG, DrawInfo); } else { FRDGTextureClearInfo ClearInfo; ClearInfo.ClearColor = FLinearColor::Transparent; ClearInfo.FirstSliceIndex = static_cast<uint32>(DstSlice); ClearInfo.NumSlices = 1; AddClearRenderTargetPass(GraphBuilder, DstRDG, ClearInfo); } } TRefCountPtr<IPooledRenderTarget> ExtractedHandle; GraphBuilder.QueueTextureExtraction(DstRDG, &ExtractedHandle, ERHIAccess::SRVCompute); GraphBuilder.Execute(); ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakHandle, ExtractedHandle]() mutable { FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> WakeContext(WeakHandle); if (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = WakeContext.Get()) { ContextPtr->CompositedHandle = MoveTemp(ExtractedHandle); ContextPtr->bRenderingComplete = true; ContextPtr->bIsPaused = false; } }); })
475     Возвращает false
479   Возвращает false
483 Объявляет — bool bAllInit = true;
484 Объявляет — const FTransform SectionTransform = SectionActor->GetActorTransform();
486 Если (Settings->bOutputTextureArray)
488   Если (!Context->OutputTextureArrayData)
490     Записывает в Context->OutputTextureArrayData значение FPCGContext::NewObject_AnyThread<UPCGTexture2DArrayData>(Context)
493   Объявляет — FPCGTexture2DArrayDataInitParams Params;
494   Записывает в Params.Transform значение SectionTransform
495   Записывает в Params.Filter значение Settings->Filter
497   Если (Context->bUseFastPath)
499     Обновляет bAllInit операцией &= с Context->OutputTextureArrayData->Initialize(SourceTexture, Params)
501   Иначе
501     Если (Context->CompositedHandle)
503       Обновляет bAllInit операцией &= с Context->OutputTextureArrayData->Initialize(Context->CompositedHandle, Params)
505     Иначе
507       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("CompositeFailed", "Section '{0}' channel texture composite produced no extracted handle."), FText::FromString(SectionActor->GetName())), Context)
508       Возвращает true
511 Иначе
514   Объявляет — const bool bHasAbsentChannel = Algo::AnyOf(Context->EffectiveSliceIndices, [](int32 Slice){ return Slice == INDEX_NONE; });
515   Если (bHasAbsentChannel && !Context->BlackTexture)
517     Записывает в Context->BlackTexture значение LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineResources/Black.Black"))
520   Если (Context->OutputTextureDatas.IsEmpty())
522     Вызывает Context->OutputTextureDatas.Reserve(Context->EffectiveChannelNames.Num())
523     Цикл — for (int32 Index = 0; Index < Context->EffectiveChannelNames.Num(); ++Index)
525       Вызывает Context->OutputTextureDatas.Add(FPCGContext::NewObject_AnyThread<UPCGTextureData>(Context))
529   Цикл — for (int32 Index = 0; Index < Context->EffectiveChannelNames.Num(); ++Index)
531     Объявляет — UPCGTextureData* TextureData = Context->OutputTextureDatas[Index];
532     Вызывает check(TextureData)
534     Объявляет — const int32 Slice = Context->EffectiveSliceIndices[Index];
535     Если (Slice >= 0)
537       Обновляет bAllInit операцией &= с TextureData->Initialize(SourceTexture, /*TextureIndex=*/static_cast<uint32>(Slice), SectionTransform)
539     Иначе
539       Если (Context->BlackTexture)
541         Обновляет bAllInit операцией &= с TextureData->Initialize(Context->BlackTexture, /*TextureIndex=*/0, SectionTransform)
546 Если (!bAllInit)
548   Записывает в Context->bIsPaused значение true
549   Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(ContextHandle); if (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } })
557   Возвращает false
561 Если (Settings->bOutputTextureArray)
563   Объявляет — FPCGTaggedData& Output = Context->OutputData.TaggedData.Emplace_GetRef();
564   Записывает в Output.Data значение Context->OutputTextureArrayData
566 Иначе
568   Объявляет — FString TagString;
569   Цикл — for (int32 Index = 0; Index < Context->OutputTextureDatas.Num(); ++Index)
571     Объявляет — UPCGTextureData* TextureData = Context->OutputTextureDatas[Index];
572     Если (!TextureData || !TextureData->IsSuccessfullyInitialized())
574       Переходит к следующей итерации — continue;
577     Объявляет — FPCGTaggedData& Output = Context->OutputData.TaggedData.Emplace_GetRef();
578     Записывает в Output.Data значение TextureData
580     Объявляет — const FName ChannelName = Context->EffectiveChannelNames[Index];
581     Если (!ChannelName.IsNone())
583       Вызывает PCGComputeHelpers::GetPrefixedDataLabel(ChannelName.ToString(), TagString)
584       Вызывает Output.Tags.Add(TagString)
589 Возвращает true
```

<a id="sym-303232"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 361 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0102()
```

Лямбда AST · строки 361–367

```
360 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
362 Объявляет — FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(ContextHandle);
363 Если (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get())
365   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-303233"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 406 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 406–473

```
405 Захват лямбды — [WeakHandle = Context->GetOrCreateHandle(), SourceRHIRef = FTextureRHIRef(SourceRHI)]
407 Объявляет — FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(WeakHandle);
408 Объявляет — FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get();
409 Если (!ContextPtr)
411   Завершает вызов без значения
414 Объявляет — const TArray<int32>& SliceMapping = ContextPtr->EffectiveSliceIndices;
415 Объявляет — const FRHITextureDesc& SourceDesc = SourceRHIRef->GetDesc();
416 Объявляет — const FIntPoint Resolution(SourceDesc.Extent.X, SourceDesc.Extent.Y);
418 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
420 Объявляет — FRDGTextureRef SrcRDG = RegisterExternalTexture(GraphBuilder, SourceRHIRef.GetReference(), TEXT("PCGSrcChannelArray"));
426 Объявляет — const EPCGRenderTargetFormat ComputeFormat = PCGComputeHelpers::GetPCGRenderTargetFormatFromPixelFormat(SourceDesc.Format);
427 Объявляет — const EPixelFormat DstFormat = PCGComputeHelpers::GetPixelFormatFromPCGRenderTargetFormat(ComputeFormat);
431 Объявляет — const FRDGTextureDesc DstDesc = FRDGTextureDesc::Create2DArray(Resolution, DstFormat, FClearValueBinding::Transparent, ETextureCreateFlags::ShaderResource | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::TargetArraySlicesIndependently, static_cast<uint16>(SliceMapping.Num()), /*NumMips=*/1);
432 Объявляет — FRDGTextureRef DstRDG = GraphBuilder.CreateTexture(DstDesc, TEXT("PCGCompositedChannelArray"));
434 Объявляет — const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
436 Цикл — for (int32 DstSlice = 0; DstSlice < SliceMapping.Num(); ++DstSlice)
438   Объявляет — const int32 SrcSlice = SliceMapping[DstSlice];
440   Если (SrcSlice >= 0)
442     Объявляет — FRDGDrawTextureInfo DrawInfo;
443     Записывает в DrawInfo.Size значение Resolution
444     Записывает в DrawInfo.SourceSliceIndex значение static_cast<uint32>(SrcSlice)
445     Записывает в DrawInfo.DestSliceIndex значение static_cast<uint32>(DstSlice)
446     Записывает в DrawInfo.NumSlices значение 1
447     Вызывает AddDrawTexturePass(GraphBuilder, ShaderMap, SrcRDG, DstRDG, DrawInfo)
449   Иначе
451     Объявляет — FRDGTextureClearInfo ClearInfo;
452     Записывает в ClearInfo.ClearColor значение FLinearColor::Transparent
453     Записывает в ClearInfo.FirstSliceIndex значение static_cast<uint32>(DstSlice)
454     Записывает в ClearInfo.NumSlices значение 1
455     Вызывает AddClearRenderTargetPass(GraphBuilder, DstRDG, ClearInfo)
459 Объявляет — TRefCountPtr<IPooledRenderTarget> ExtractedHandle;
460 Вызывает GraphBuilder.QueueTextureExtraction(DstRDG, &ExtractedHandle, ERHIAccess::SRVCompute)
461 Вызывает GraphBuilder.Execute()
463 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakHandle, ExtractedHandle]() mutable { FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> WakeContext(WeakHandle); if (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = WakeContext.Get()) { ContextPtr->CompositedHandle = MoveTemp(ExtractedHandle); ContextPtr->bRenderingComplete = true; ContextPtr->bIsPaused = false; } })
```

<a id="sym-303234"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0202::__anond52c686a0302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 464 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0202::__anond52c686a0302()
```

Лямбда AST · строки 464–472

```
463 Захват лямбды — [WeakHandle, ExtractedHandle]
465 Объявляет — FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> WakeContext(WeakHandle);
466 Если (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = WakeContext.Get())
468   Записывает в ContextPtr->CompositedHandle значение MoveTemp(ExtractedHandle)
469   Записывает в ContextPtr->bRenderingComplete значение true
470   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-303235"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 514 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0402(int32 Slice)
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — []
514 Возвращает Slice == INDEX_NONE
```

<a id="sym-303236"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0502

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.cpp, строка 550 · function

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal::__anond52c686a0502()
```

Лямбда AST · строки 550–556

```
549 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
551 Объявляет — FPCGContext::FSharedContext<FPCGGetMeshTerrainSectionChannelTexturesContext> SharedContext(ContextHandle);
552 Если (FPCGGetMeshTerrainSectionChannelTexturesContext* ContextPtr = SharedContext.Get())
554   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-303237"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 31 · function

```
FName UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeName() const
```

AST · строки 31–31

```
31 Возвращает FName(TEXT("GetMeshTerrainSectionChannelTextures"))
```

<a id="sym-303238"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 32 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303224)

<a id="sym-303239"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 33 · prototype

```
FText UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303225)

<a id="sym-303240"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 34 · function

```
EPCGSettingsType UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::GetType() const
```

AST · строки 34–34

```
34 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303241"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303226)

<a id="sym-303242"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303227)

<a id="sym-303243"></a>

## UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 40 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGGetMeshTerrainSectionChannelTexturesSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303228)

<a id="sym-303244"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::~FPCGGetMeshTerrainSectionChannelTexturesContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 68 · prototype

```
UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::~FPCGGetMeshTerrainSectionChannelTexturesContext()
```

[Разбор связанной реализации](symbols-0304.md#sym-303229)

<a id="sym-303245"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 71 · prototype

```
void UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0304.md#sym-303230)

<a id="sym-303246"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 117 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-303247"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 118 · function

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-303248"></a>

## UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGGetMeshTerrainSectionChannelTextures.h, строка 121 · prototype

```
bool UE::MeshPartition::FPCGGetMeshTerrainSectionChannelTexturesElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303231)

<a id="sym-303249"></a>

## TPCGMegaMeshModifierSpawnerElementBase::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionModifierSpawnerElementBase.h, строка 16 · function

```
bool TPCGMegaMeshModifierSpawnerElementBase::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-303250"></a>

## TPCGMegaMeshModifierSpawnerElementBase::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionModifierSpawnerElementBase.h, строка 20 · function

```
bool TPCGMegaMeshModifierSpawnerElementBase::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-303251"></a>

## TPCGMegaMeshModifierSpawnerElementBase::SupportsBasePointDataInputs

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionModifierSpawnerElementBase.h, строка 23 · function

```
bool TPCGMegaMeshModifierSpawnerElementBase::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-303252"></a>

## UE::MeshPartition::PCGMegaMeshPatchInstanceSpawnerLocals::InitPatchModifierFromParams

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.cpp, строка 28 · function

```
void UE::MeshPartition::PCGMegaMeshPatchInstanceSpawnerLocals::InitPatchModifierFromParams(MeshPartition::UInstancedPatchModifier * InPatchModifier,const MeshPartition::FPCGPatchInstanceModifierSpawnerParams & InParams)
```

AST · строки 28–37

```
30 Вызывает InPatchModifier->SetRadius(InParams.Radius)
31 Вызывает InPatchModifier->SetFalloff(InParams.Falloff)
32 Вызывает InPatchModifier->SetPriority(InParams.Priority)
33 Вызывает InPatchModifier->SetType(InParams.Type)
34 Вызывает InPatchModifier->SetMaxZDistance(InParams.MaxZDistance)
35 Вызывает InPatchModifier->SetWriteToWeightChannel(InParams.bWriteToWeightChannel)
36 Вызывает InPatchModifier->SetWeightChannelName(InParams.WeightChannelName)
```

<a id="sym-303253"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierSpawnerParams::operator ==

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.cpp, строка 41 · function

```
bool UE::MeshPartition::FPCGPatchInstanceModifierSpawnerParams::operator ==(const MeshPartition::FPCGPatchInstanceModifierSpawnerParams & InOther) const
```

AST · строки 41–50

```
43 Возвращает Radius == InOther.Radius && Falloff == InOther.Falloff && Priority == InOther.Priority && Type == InOther.Type && MaxZDistance == InOther.MaxZDistance && bWriteToWeightChannel == InOther.bWriteToWeightChannel && WeightChannelName == InOther.WeightChannelName
```

<a id="sym-303254"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.cpp, строка 52 · function

```
FPCGElementPtr UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::CreateElement() const
```

AST · строки 52–55

```
54 Возвращает MakeShared<FPCGPatchInstanceSpawnerElement>()
```

<a id="sym-303255"></a>

## UE::MeshPartition::FPCGPatchInstanceSpawnerElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.cpp, строка 57 · function

```
bool UE::MeshPartition::FPCGPatchInstanceSpawnerElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 57–159

```
59 Ветка препроцессора — #if !WITH_EDITOR
60   Возвращает true
61   Ветка препроцессора — #else
62     Объявляет — using namespace PCGMegaMeshPatchInstanceSpawnerLocals;
64     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPatchInstanceSpawnerElement::PrepareDataInternal)
66     Объявляет — ContextType* Context = static_cast<ContextType*>(InContext);
67     Вызывает check(Context != nullptr)
69     Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
70     Если (!SourceComponent)
72       Возвращает true
75     Объявляет — TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
76     Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
78     Объявляет — const MeshPartition::UPCGPatchInstanceSpawnerSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGPatchInstanceSpawnerSettings>();
79     Объявляет — AActor* TargetActor = Context->GetTypedExecutionTarget<AActor>();
80     Если (!ensure(Settings && TargetActor))
82       Возвращает true
85     Объявляет — MeshPartition::Utils::FGetPCGManagedMegaMeshModifierParams ResourceParams;
86     Записывает в ResourceParams.PCGContext значение InContext
87     Записывает в ResourceParams.Element значение this
91     Если (auto It = TActorIterator<AMeshPartition>(TargetActor->GetWorld()); It)
93       Записывает в ResourceParams.MegaMesh значение *It
96     Объявляет — bool bComponentWasReset = false;
97     Объявляет — MeshPartition::UInstancedPatchModifier* Modifier = MeshPartition::Utils::GetPCGManagedMegaMeshModifier<MeshPartition::UInstancedPatchModifier>(ResourceParams, bComponentWasReset);
98     Если (!ensure(Modifier))
100       Возвращает true
102     Вызывает InitPatchModifierFromParams(Modifier, Settings->SpawnerParams)
104     Объявляет — const EPCGTimeSliceInitResult ExecutionInitResult = Context->InitializePerExecutionState([Modifier, bComponentWasReset](ContextType* Context, ExecStateType& OutState) { OutState.Modifier = Modifier; OutState.bSkipDueToReuse = !bComponentWasReset; OutState.bGenerateOutput = Context->Node && Context->Node->IsOutputPinConnected(PCGPinConstants::DefaultOutputLabel); if (OutState.bSkipDueToReuse && !OutState.bGenerateOutput) { return EPCGTimeSliceInitResult::NoOperation; } return EPCGTimeSliceInitResult::Success; });
119     Если (ExecutionInitResult == EPCGTimeSliceInitResult::NoOperation)
121       Возвращает true
124     Вызывает Context->InitializePerIterationStates(Inputs.Num(), [Context, &Inputs, &Outputs](IterStateType& OutState, const ExecStateType& ExecState, int32 Index) { const MeshPartition::UPCGPatchInstanceSpawnerSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGPatchInstanceSpawnerSettings>(); check(Settings != nullptr); const FPCGTaggedData& Input = Inputs[Index]; const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(Input.Data); if (!PointData) { PCGLog::LogErrorOnGraph(LOCTEXT("NoPointDataInInput", "Unable to get point data from input"), Context); return EPCGTimeSliceInitResult::AbortExecution; } AActor* TargetActor = Context->GetTypedExecutionTarget<AActor>(); if (!TargetActor) { PCGLog::LogErrorOnGraph(LOCTEXT("InvalidTargetActor", "Invalid target actor. Ensure TargetActor member is initialized when creating SpatialData"), Context); return EPCGTimeSliceInitResult::AbortExecution; } if (ExecState.bGenerateOutput) { FPCGTaggedData& Output = Outputs.Add_GetRef(Input); } OutState.TargetActor = TargetActor; OutState.PointData = PointData; return EPCGTimeSliceInitResult::Success; })
157     Возвращает true
```

<a id="sym-303256"></a>

## UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.cpp, строка 161 · function

```
bool UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 161–222

```
163 Ветка препроцессора — #if !WITH_EDITOR
164   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Patch Spawning is not supported at runtime.")
165   Возвращает true
166   Ветка препроцессора — #else
167     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPatchInstanceSpawnerElement::ExecuteInternal)
169     Объявляет — ContextType* Context = static_cast<ContextType*>(InContext);
170     Вызывает check(Context != nullptr)
172     Если (!Context->DataIsPreparedForExecution())
174       Возвращает true
177     Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(InContext->ExecutionSource.Get());
178     Если (!SourceComponent)
180       Возвращает true
183     Возвращает ExecuteSlice(Context, [SourceComponent](ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPatchInstanceSpawnerElement::ExecuteSlice); const MeshPartition::UPCGPatchInstanceSpawnerSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGPatchInstanceSpawnerSettings>(); check(Settings != nullptr); if (Context->GetIterationStateResult(IterIndex) == EPCGTimeSliceInitResult::NoOperation) { return true; } const bool bTargetActorValid = (IterState.TargetActor && IsValid(IterState.TargetActor)); if (!ExecState.bSkipDueToReuse) { MeshPartition::UInstancedPatchModifier* PatchModifier = ExecState.Modifier.Get(); if (!ensure(PatchModifier)) { return true; } const TConstPCGValueRange<FTransform> TransformRange = IterState.PointData->GetConstTransformValueRange(); TArray<FVector> InstanceLocations; InstanceLocations.Reserve(TransformRange.Num()); const FTransform ComponentTransform = PatchModifier->GetComponentTransform(); Algo::Transform(TransformRange, InstanceLocations, [&ComponentTransform](const FTransform& PointTransform) { return ComponentTransform.InverseTransformPosition(PointTransform.GetLocation()); } ); PatchModifier->AddInstances(InstanceLocations); } return true; })
```

<a id="sym-303257"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierSpawnerParams::operator ==

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 45 · prototype

```
bool UE::MeshPartition::FPCGPatchInstanceModifierSpawnerParams::operator ==(const MeshPartition::FPCGPatchInstanceModifierSpawnerParams & InOther) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303253)

<a id="sym-303258"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 55 · function

```
FName UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetDefaultNodeName() const
```

AST · строки 55–55

```
55 Возвращает FName(TEXT("MegaMeshPatchInstanceSpawner"))
```

<a id="sym-303259"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 56 · function

```
FText UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshPatchInstanceSpawnerSettings", "NodeTitle", "Mesh Partition Patch Instance Spawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("PCGMegaMeshPatchInstanceSpawnerSettings", "NodeTitle", "Mesh Partition Patch Instance Spawner")
```

<a id="sym-303260"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 57 · function

```
EPCGSettingsType UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::GetType() const
```

AST · строки 57–57

```
57 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-303261"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 61 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::InputPinProperties() const
```

Возвращает результат Super::DefaultPointInputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает Super::DefaultPointInputPinProperties()
```

<a id="sym-303262"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 62 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-303263"></a>

## UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 63 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGPatchInstanceSpawnerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303254)

<a id="sym-303264"></a>

## UE::MeshPartition::FPCGPatchInstanceSpawnerElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 93 · prototype

```
bool UE::MeshPartition::FPCGPatchInstanceSpawnerElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303255)

<a id="sym-303265"></a>

## UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 94 · prototype

```
bool UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303256)

<a id="sym-303266"></a>

## UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecutionLoopMode

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionPatchInstanceSpawner.h, строка 95 · function

```
EPCGElementExecutionLoopMode UE::MeshPartition::FPCGPatchInstanceSpawnerElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 95–95

```
95 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-303267"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.cpp, строка 41 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGProjectionSpawnerSettings::InputPinProperties() const
```

AST · строки 41–59

```
43 Объявляет — TArray<FPCGPinProperties> Properties;
44 Объявляет — FPCGPinProperties& ProjectionsPin = Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point);
45 Вызывает ProjectionsPin.SetRequiredPin()
47 Объявляет — FPCGPinProperties& MeshesPin = Properties.Emplace_GetRef(PCGMegaMeshMeshProjectSpawnerLocals::InMeshPinLabel, EPCGDataType::DynamicMesh);
48 Вызывает MeshesPin.SetRequiredPin()
50 Ветка препроцессора — #if WITH_EDITOR
51   Записывает в ProjectionsPin.Tooltip значение LOCTEXT("ProjectionsPinTooltip", "Raycasts of the projection meshes will be done in the negative Z direction " "of each point, and megamesh vertices will be moved along the same axis. The bounds of each point constrain the affected area of the megamesh.")
53   Записывает в MeshesPin.Tooltip значение LOCTEXT("MeshesPinTooltip", "Meshes to project to. If there are fewer than number of projections, then they will be cycled through. " "By providing a single mesh, all the projections can use the same mesh data, whereas providing the same number of meshes as " "projections will result in each projection using a different mesh in a 1:1 manner.")
58 Возвращает Properties
```

<a id="sym-303268"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.cpp, строка 61 · function

```
FPCGElementPtr UE::MeshPartition::UPCGProjectionSpawnerSettings::CreateElement() const
```

AST · строки 61–64

```
63 Возвращает MakeShared<FPCGProjectionSpawnerElement>()
```

<a id="sym-303269"></a>

## UE::MeshPartition::FPCGProjectionSpawnerElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.cpp, строка 68 · function

```
bool UE::MeshPartition::FPCGProjectionSpawnerElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 68–233

```
70 Ветка препроцессора — #if !WITH_EDITOR
71   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition modifier spawning is not supported at runtime.")
72   Возвращает true
73   Ветка препроцессора — #else // WITH_EDITOR
75     Объявляет — using namespace PCGMegaMeshMeshProjectSpawnerLocals;
77     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGProjectionSpawnerElement::PrepareDataInternal)
79     Объявляет — ContextType* Context = static_cast<ContextType*>(InContext);
80     Если (!ensure(Context))
82       Возвращает true
84     Объявляет — const MeshPartition::UPCGProjectionSpawnerSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGProjectionSpawnerSettings>();
85     Если (!ensure(Settings))
87       Возвращает true
90     Если (Settings->AffectedMegaMesh.IsNull())
94       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoAffectedMegaMesh", "MegaMeshMeshProjectSpawner currently requires " "that the AffectedMegamesh be specified (usually via a graph parameter that is routed to an attribute override)."), Context)
96       Возвращает true
98     Если (!Settings->AffectedMegaMesh.IsValid())
100       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("AffectedMegaMeshNotLoaded", "MegaMeshMeshProjectSpawner's affected mesh partition was not loaded."), Context)
101       Возвращает true
104     Объявляет — UE::MeshPartition::Utils::FGetPCGManagedMegaMeshModifierParams ResourceParams;
105     Записывает в ResourceParams.PCGContext значение InContext
106     Записывает в ResourceParams.Element значение this
108     Записывает в ResourceParams.MegaMesh значение Settings->AffectedMegaMesh.Get()
109     Записывает в ResourceParams.Layer значение Settings->Type
110     Записывает в ResourceParams.Priority значение Settings->Priority
112     Объявляет — bool bNeedToAddInstances = true;
113     Объявляет — MeshPartition::UInstancedProjectionModifier* ModifierComponent = UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier<MeshPartition::UInstancedProjectionModifier>(ResourceParams, bNeedToAddInstances);
114     Если (!ensure(ModifierComponent))
116       Возвращает true
119     Записывает в ModifierComponent->BlendMode значение Settings->BlendMode
120     Записывает в ModifierComponent->HeightFalloff значение Settings->HeightFalloff
122     Вызывает ModifierComponent->WeightChannels.SetNum(Settings->WeightChannels.Num())
123     Цикл — for (int32 EntryIndex = 0; EntryIndex < Settings->WeightChannels.Num(); ++EntryIndex)
125       Записывает в ModifierComponent->WeightChannels[EntryIndex] значение Settings->WeightChannels[EntryIndex]
128     Объявляет — const EPCGTimeSliceInitResult ExecutionInitResult = Context->InitializePerExecutionState([ModifierComponent, bNeedToAddInstances](ContextType* Context, ExecStateType& OutState) { // Gather and pre-cast our data Algo::Transform( Context->InputData.GetInputsByPin(PCGMegaMeshMeshProjectSpawnerLocals::InMeshPinLabel), OutState.MeshInputs, [](const FPCGTaggedData& TaggedData) { return Cast<const UPCGDynamicMeshData>(TaggedData.Data); }); Algo::Transform( Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel), OutState.ProjectionTransformInputs, [](const FPCGTaggedData& TaggedData) { return Cast<const UPCGBasePointData>(TaggedData.Data); }); // Our types should be guaranteed, but do a check anyway. ensure(OutState.MeshInputs.RemoveAll([](const UPCGDynamicMeshData* Data) { return Data == nullptr; }) == 0); ensure(OutState.ProjectionTransformInputs.RemoveAll([](const UPCGBasePointData* Data) { return Data == nullptr; }) == 0); // Even if we don't have to do any real work, we may still need to pass things down the output pin.
		OutState.bNeedToFillOutputPin = Context->Node && Context->Node->IsOutputPinConnected(PCGPinConstants::DefaultOutputLabel) 
			&& !OutState.ProjectionTransformInputs.IsEmpty();

		if (!bNeedToAddInstances || OutState.MeshInputs.IsEmpty())
		{
			// Nothing more to do if we don't need to modify instances return EPCGTimeSliceInitResult::NoOperation; } OutState.ModifierComponent = ModifierComponent; return EPCGTimeSliceInitResult::Success; });
160     Объявляет — const TArray<const UPCGBasePointData*>& ProjectionTransformInputs = Context->GetPerExecutionState().ProjectionTransformInputs;
165     Объявляет — int32 NumIterationStates = ExecutionInitResult == EPCGTimeSliceInitResult::NoOperation ? 0 : ProjectionTransformInputs.Num();
168     Объявляет — int32 NumMeshes = Context->GetPerExecutionState().MeshInputs.Num();
170     Если (NumMeshes == 0 && !ensure(NumIterationStates == 0))
172       Записывает в NumIterationStates значение 0
182     Объявляет — TArray<int32> MeshStartIndices;
183     Вызывает MeshStartIndices.SetNum(NumIterationStates)
184     Если (NumIterationStates > 0)
186       Записывает в MeshStartIndices[0] значение 0
188     Цикл — for (int32 i = 1; i < NumIterationStates; ++i)
190       Объявляет — const UPCGBasePointData* PreviousPointData = ProjectionTransformInputs[i - 1];
191       Записывает в MeshStartIndices[i] значение (MeshStartIndices[i - 1] + PreviousPointData->GetNumPoints()) % NumMeshes
194     Вызывает Context->InitializePerIterationStates(NumIterationStates, [Context, &MeshStartIndices, NumMeshes, Settings](IterStateType& OutState, const ExecStateType& ExecState, int32 Index) { OutState.NextMeshDataIndex = MeshStartIndices[Index]; OutState.NextPointIndexInData = 0; // Set up the transform attribute accessor for each iteration so that we don't have to recreate or
		//  revalidate it across chunks.
		const UPCGBasePointData* ProjectionData = ExecState.ProjectionTransformInputs[Index];
		if (!ensure(ProjectionData) || ProjectionData->GetNumPoints() == 0
			|| !ensure(OutState.NextPointIndexInData >= 0 && OutState.NextPointIndexInData < ProjectionData->GetNumPoints()))
		{
			return EPCGTimeSliceInitResult::NoOperation;
		}
		FPCGAttributePropertyInputSelector TransformSelector;
		TransformSelector.Update(Settings->CustomMeshTransformsAttribute);
		TUniquePtr<const IPCGAttributeAccessor> TransformAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(ProjectionData, TransformSelector);
		TUniquePtr<const IPCGAttributeAccessorKeys> TransformKeys = PCGAttributeAccessorHelpers::CreateConstKeys(ProjectionData, TransformSelector);
		if (TransformAccessor.IsValid() && TransformKeys.IsValid() && TransformKeys->GetNum() > 0)
		{
			FTransform DummyTransform;
			if (!TransformAccessor->Get<FTransform>(DummyTransform, *TransformKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
			{
				PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidTransformAttribute", "Input transform attribute/property '{0}' "
					"is not compatible with a transform."), FText::FromName(TransformSelector.GetName())), Context); } else { // Valid, so go ahead and store accessor in iteration state OutState.TransformAccessor = MoveTemp(TransformAccessor); OutState.TransformKeys = MoveTemp(TransformKeys); } } return EPCGTimeSliceInitResult::Success; })
231     Возвращает true
```

<a id="sym-303270"></a>

## UE::MeshPartition::FPCGProjectionSpawnerElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.cpp, строка 235 · function

```
bool UE::MeshPartition::FPCGProjectionSpawnerElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 235–330

```
237 Ветка препроцессора — #if !WITH_EDITOR
238   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition modifier spawning is not supported at runtime.")
239   Возвращает true
240   Ветка препроцессора — #else // WITH_EDITOR
242     Объявляет — using namespace PCGMegaMeshMeshProjectSpawnerLocals;
244     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGProjectionSpawnerElement::ExecuteInternal)
246     Объявляет — ContextType* Context = static_cast<ContextType*>(InContext);
247     Если (!ensure(Context) || !Context->DataIsPreparedForExecution())
249       Возвращает true
252     Объявляет — const MeshPartition::UPCGProjectionSpawnerSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGProjectionSpawnerSettings>();
253     Если (!ensure(Settings))
253       Возвращает true
255     Объявляет — TArray<FPCGTaggedData>& OutputPinData = Context->OutputData.TaggedData;
256     Если (Context->GetPerExecutionState().bNeedToFillOutputPin && OutputPinData.IsEmpty())
258       Вызывает OutputPinData.Append(Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel))
261     Объявляет — bool bAllTimeSlicesDone = ExecuteSlice(Context, [this, Settings](ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGProjectionSpawnerElement::ExecuteSlice); if (Context->GetIterationStateResult(IterIndex) == EPCGTimeSliceInitResult::NoOperation) { return true; } if (!ensure(ExecState.ProjectionTransformInputs.IsValidIndex(IterIndex) && ExecState.MeshInputs.IsValidIndex(IterState.NextMeshDataIndex))) { return true; } const UPCGBasePointData* ProjectionData = ExecState.ProjectionTransformInputs[IterIndex]; if (ProjectionData->GetNumPoints() == 0 || !ensure(IterState.NextPointIndexInData >= 0 && IterState.NextPointIndexInData < ProjectionData->GetNumPoints())) { return true; } MeshPartition::UInstancedProjectionModifier* ModifierComponent = Context->GetPerExecutionState().ModifierComponent.Get(); if (!ensure(ModifierComponent)) { return true; } int32 ClampedChunkSize = FMath::Clamp(ChunkSize, 1, ProjectionData->GetNumPoints() - IterState.NextPointIndexInData); // Custom mesh transforms might be stored on the projection points as an attribute (to allow projecting in a different direction than // the mesh Z). Unpack these for the given chunk. TArray<FTransform> ChunkCustomMeshTransforms; bool bUseCustomMeshTransforms = IterState.TransformAccessor.IsValid(); if (bUseCustomMeshTransforms && ensure(IterState.TransformKeys)) { ChunkCustomMeshTransforms.SetNumUninitialized(ClampedChunkSize); IterState.TransformAccessor->GetRange(TArrayView<FTransform>(ChunkCustomMeshTransforms), IterState.NextPointIndexInData, *IterState.TransformKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); } const TConstPCGValueRange<FTransform> TransformRange = ProjectionData->GetConstTransformValueRange(); const TConstPCGValueRange<FVector> BoundsMinRange = ProjectionData->GetConstBoundsMinValueRange(); const TConstPCGValueRange<FVector> BoundsMaxRange = ProjectionData->GetConstBoundsMaxValueRange(); for (int32 i = 0; i < ClampedChunkSize; ++i) { if (!ensure(IterState.NextPointIndexInData < ProjectionData->GetNumPoints())) { return true; } const UPCGDynamicMeshData* DynamicMeshData = ExecState.MeshInputs[IterState.NextMeshDataIndex]; MeshPartition::FInstancedProjectionModifierInstance Instance; Instance.Mesh = DynamicMeshData->GetDynamicMesh(); Instance.ProjectionToWorld = TransformRange[IterState.NextPointIndexInData]; Instance.ProjectionSpaceBounds = FBox(BoundsMinRange[IterState.NextPointIndexInData], BoundsMaxRange[IterState.NextPointIndexInData]); Instance.MeshToWorld = bUseCustomMeshTransforms ? ChunkCustomMeshTransforms[i] : Instance.ProjectionToWorld; ModifierComponent->AddInstance(Instance, /*bUpdateCachedMesh*/ false); ++IterState.NextPointIndexInData; IterState.NextMeshDataIndex = (IterState.NextMeshDataIndex + 1) % ExecState.MeshInputs.Num(); } // If our index is past the last point index, we're done with this point bundle (otherwise we need to be called again, // so return false). return IterState.NextPointIndexInData >= ProjectionData->GetNumPoints(); });
328     Возвращает bAllTimeSlicesDone
```

<a id="sym-303271"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 35 · function

```
FName UE::MeshPartition::UPCGProjectionSpawnerSettings::GetDefaultNodeName() const
```

AST · строки 35–35

```
35 Возвращает FName(TEXT("MegaMeshMeshProjectSpawner"))
```

<a id="sym-303272"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 36 · function

```
FText UE::MeshPartition::UPCGProjectionSpawnerSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "MeshPartition::UPCGProjectionSpawnerSettings", "NodeTitle", "Mesh Partition Projection Instance Spawner". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает NSLOCTEXT("MeshPartition::UPCGProjectionSpawnerSettings", "NodeTitle", "Mesh Partition Projection Instance Spawner")
```

<a id="sym-303273"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 37 · function

```
EPCGSettingsType UE::MeshPartition::UPCGProjectionSpawnerSettings::GetType() const
```

AST · строки 37–37

```
37 Возвращает EPCGSettingsType::Spawner
```

<a id="sym-303274"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 41 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGProjectionSpawnerSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303267)

<a id="sym-303275"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 42 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGProjectionSpawnerSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-303276"></a>

## UE::MeshPartition::UPCGProjectionSpawnerSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 43 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGProjectionSpawnerSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303268)

<a id="sym-303277"></a>

## UE::MeshPartition::FPCGProjectionSpawnerElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 122 · prototype

```
bool UE::MeshPartition::FPCGProjectionSpawnerElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303269)

<a id="sym-303278"></a>

## UE::MeshPartition::FPCGProjectionSpawnerElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 123 · prototype

```
bool UE::MeshPartition::FPCGProjectionSpawnerElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303270)

<a id="sym-303279"></a>

## UE::MeshPartition::FPCGProjectionSpawnerElement::ExecutionLoopMode

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionProjectionSpawner.h, строка 124 · function

```
EPCGElementExecutionLoopMode UE::MeshPartition::FPCGProjectionSpawnerElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 124–124

```
124 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-303280"></a>

## UE::MeshPartition::UPCGQuerySettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 63 · function

```
FText UE::MeshPartition::UPCGQuerySettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MegaMeshQueryTooltip", "Casts rays from provided points along a given direction until they hit a mesh partition base then transforms the source points to the impact point". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("MegaMeshQueryTooltip", "Casts rays from provided points along a given direction until they hit a mesh partition base then transforms the source points to the impact point")
```

<a id="sym-303281"></a>

## UE::MeshPartition::UPCGQuerySettings::GetStaticTrackedKeys

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 68 · function

```
void UE::MeshPartition::UPCGQuerySettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 68–99

```
70 Если (IsPropertyOverriddenByPin({ GET_MEMBER_NAME_CHECKED(MeshPartition::UPCGQuerySettings, QueryParams), GET_MEMBER_NAME_CHECKED(MeshPartition::FPCGQueryParams, MegaMeshOverride) }))
72   Завершает вызов без значения
75 Если (AMeshPartition* SpecifiedMegaMesh = QueryParams.MegaMeshOverride.Get())
77   Объявляет — FName LayerName = NAME_None;
78   Если (QueryParams.QueryType == MeshPartition::EPCGQueryType::Intermediate || QueryParams.QueryType == MeshPartition::EPCGQueryType::IntermediateLayer)
81     Если (SpecifiedMegaMesh->GetMeshPartitionDefinition()->GetModifierTypePriorities().Contains(QueryParams.LayerName))
83       Записывает в LayerName значение QueryParams.LayerName
88   Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(QueryParams.MegaMeshOverride.ToSoftObjectPath());
89   Вызывает Key.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>(QueryParams.QueryType, LayerName, QueryParams.SubPriority, // If we're exclusive, then change must come from lower layer !QueryParams.bInclusive, EPCGLayerSelectionKeyType::Listener)
93   Вызывает OutKeysToSettings.FindOrAdd(Key).Emplace(this, true)
96   Вызывает Key.CustomKey.InitializeAs<MeshPartition::FPCGGlobalSelectionKey>()
97   Вызывает OutKeysToSettings.FindOrAdd(Key).Emplace(this, true)
```

<a id="sym-303282"></a>

## UE::MeshPartition::UPCGQuerySettings::ApplyDeprecationBeforeUpdatePins

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 101 · function

```
void UE::MeshPartition::UPCGQuerySettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST с фрагментами · строки 101–108

```
103 Вызывает Super::ApplyDeprecationBeforeUpdatePins(InOutNode, InputPins, OutputPins)
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutNode->RenameInputPin(PCGPinConstants::DefaultDependencyOnlyLabel, PCGPinConstants::DefaultExecutionDependencyLabel, /*bInBroadcastUpdate=*/false);
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-303283"></a>

## UE::MeshPartition::MeshPartition::UPCGQuerySettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 111 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::MeshPartition::UPCGQuerySettings::InputPinProperties() const
```

Границы Ctags · строки 111–123

```
113 Объявляет — using namespace PCGMegaMeshQueryLocals;
115 Объявляет — TArray<FPCGPinProperties> PinProperties;
117 Объявляет — FPCGPinProperties& BoundsPin = PinProperties.Emplace_GetRef(BoundingShapeLabel, EPCGDataType::Spatial, /*bInAllowMultipleConnections=*/ false, /*bAllowMultipleData=*/ false, LOCTEXT("BoundingShapePinTooltip", "Optional bounds to use instead of the PCG bounds."));
120 Вызывает BoundsPin.SetAdvancedPin()
122 Возвращает PinProperties
```

<a id="sym-303284"></a>

## UE::MeshPartition::UPCGQuerySettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 125 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGQuerySettings::OutputPinProperties() const
```

AST · строки 125–131

```
127 Объявляет — TArray<FPCGPinProperties> PinProperties;
128 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Surface)
130 Возвращает PinProperties
```

<a id="sym-303285"></a>

## UE::MeshPartition::UPCGQuerySettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 133 · function

```
FPCGElementPtr UE::MeshPartition::UPCGQuerySettings::CreateElement() const
```

AST · строки 133–136

```
135 Возвращает MakeShared<FPCGMeshPartitionQueryElement>()
```

<a id="sym-303286"></a>

## UE::MeshPartition::FPCGMeshPartitionElementContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 138 · function

```
void UE::MeshPartition::FPCGMeshPartitionElementContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SurfaceData. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Collector.AddReferencedObject(SurfaceData)
```

<a id="sym-303287"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 143 · function

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::CanExecuteOnlyOnMainThread(FPCGContext * InContext) const
```

AST · строки 143–147

```
146 Возвращает !InContext || InContext->CurrentPhase == EPCGExecutionPhase::Execute
```

<a id="sym-303288"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 149 · function

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 149–433

```
151 Объявляет — using namespace PCGMegaMeshQueryLocals;
153 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMeshPartitionQueryElement::Execute)
155 Объявляет — FPCGMeshPartitionElementContext* Context = static_cast<FPCGMeshPartitionElementContext*>(InContext);
156 Объявляет — const MeshPartition::UPCGQuerySettings* Settings = Context->GetInputSettings<MeshPartition::UPCGQuerySettings>();
157 Вызывает check(Settings)
159 Объявляет — MeshPartition::FPCGQueryParams QueryParams = Settings->QueryParams;
161 Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
162 Вызывает check(SourceComponent)
163 Объявляет — UWorld* World = SourceComponent->GetWorld();
165 Объявляет — UPCGComponent* OriginalComponent = SourceComponent->GetOriginalComponent();
166 Объявляет — AActor* Owner = OriginalComponent ? OriginalComponent->GetOwner() : nullptr;
167 Объявляет — const FTransform Transform = Owner ? Owner->GetTransform() : FTransform::Identity;
169 Объявляет — FBox Bounds;
170 Объявляет — FBox InputBounds;
171 Объявляет — bool bUnionWasCreated;
172 Объявляет — const UPCGSpatialData* BoundingShape = PCGSettingsHelpers::ComputeBoundingShape(Context, BoundingShapeLabel, bUnionWasCreated);
173 Если (ensure(BoundingShape))
175   Записывает в InputBounds значение BoundingShape->GetBounds()
177 Иначе
179   Записывает в InputBounds значение PCGHelpers::GetGridBounds(Owner, SourceComponent)
181 Записывает в Bounds значение InputBounds
182 Объявляет — const FBox LocalBounds = Owner ? Bounds.InverseTransformBy(Owner->GetTransform()) : Bounds;
184 Если (!QueryParams.bOverrideDefaultParams)
187   Объявляет — const FVector RayOrigin = Transform.TransformPosition(FVector(0, 0, LocalBounds.Max.Z));
188   Объявляет — const FVector RayEnd = Transform.TransformPosition(FVector(0, 0, LocalBounds.Min.Z));
190   Объявляет — const FVector::FReal RayLength = (RayEnd - RayOrigin).Length();
191   Объявляет — const FVector RayDirection = (RayLength > UE_SMALL_NUMBER ? (RayEnd - RayOrigin) / RayLength : FVector(0, 0, -1.0));
193   Записывает в QueryParams.RayOrigin значение RayOrigin
194   Записывает в QueryParams.RayDirection значение RayDirection
195   Записывает в QueryParams.RayLength значение RayLength
197 Иначе
199   Объявляет — const FVector::FReal RayDirectionLength = QueryParams.RayDirection.Length();
200   Если (RayDirectionLength > UE_SMALL_NUMBER)
202     Записывает в QueryParams.RayDirection значение QueryParams.RayDirection / RayDirectionLength
203     Обновляет QueryParams.RayLength операцией *= с RayDirectionLength
205   Иначе
207     Записывает в QueryParams.RayDirection значение FVector(0, 0, -1.0)
213 Объявляет — bool bSurfaceDataInitialized = Context->bSectionDataGathered;
214 Ветка препроцессора — #if WITH_EDITOR
215   Записывает в bSurfaceDataInitialized значение bSurfaceDataInitialized && Context->PendingSectionTasks.IsEmpty()
218 Если (!Context->bSectionDataGathered && Context->NumFramesToWaitBeforeGathering == 0)
220   Объявляет — FPCGActorSelectorSettings ActorSelector;
221   Записывает в ActorSelector.ActorFilter значение EPCGActorFilter::AllWorldActors
222   Записывает в ActorSelector.ActorSelection значение EPCGActorSelection::ByClass
223   Записывает в ActorSelector.bSelectMultiple значение true
225   Объявляет — auto BoundsCheck = [](const AActor*)->bool { return true; };
226   Объявляет — auto SelfIgnoreCheck = [](const AActor*)->bool { return true; };
227   Объявляет — AMeshPartition* SpecifiedMegaMesh = QueryParams.MegaMeshOverride.Get();
229   Если (!World->IsGameWorld())
231     Ветка препроцессора — #if WITH_EDITOR
232       Записывает в ActorSelector.ActorSelectionClass значение AMeshPartition::StaticClass()
234       Объявляет — FPCGDynamicTrackingHelper DynamicTracking;
236       Объявляет — constexpr int32 NumMegaMeshKeys = 2;
238       Объявляет — TArray<AActor*> FoundMegaMeshActors;
239       Если (SpecifiedMegaMesh)
241         Вызывает FoundMegaMeshActors.Add(SpecifiedMegaMesh)
243         Если (InContext->IsValueOverriden({ GET_MEMBER_NAME_CHECKED(MeshPartition::UPCGQuerySettings, QueryParams), GET_MEMBER_NAME_CHECKED(MeshPartition::FPCGQueryParams, MegaMeshOverride) }))
245           Вызывает DynamicTracking.EnableAndInitialize(InContext, NumMegaMeshKeys)
248       Иначе
250         Записывает в FoundMegaMeshActors значение PCGActorSelector::FindActors(ActorSelector, SourceComponent, BoundsCheck, SelfIgnoreCheck)
251         Вызывает DynamicTracking.EnableAndInitialize(InContext, NumMegaMeshKeys * FoundMegaMeshActors.Num())
254       Объявляет — auto AddMegaMeshToTracking = [&DynamicTracking, Settings, InContext](AMeshPartition* MegaMesh) { check(MegaMesh); FName LayerName = Settings->QueryParams.LayerName; if (Settings->QueryParams.QueryType == MeshPartition::EPCGQueryType::Intermediate) { if (MegaMesh && MegaMesh->GetMeshPartitionDefinition() && !MegaMesh->GetMeshPartitionDefinition()->GetModifierTypePriorities().Contains(Settings->QueryParams.LayerName)) { LayerName = NAME_None; } } // Create both keys FPCGSelectionKey GlobalKey = FPCGSelectionKey::CreateFromObjectPtr(MegaMesh); FPCGSelectionKey LayerKey(GlobalKey); // Specific layer change (with bounds) LayerKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>(Settings->QueryParams.QueryType, LayerName, Settings->QueryParams.SubPriority, // If we're exclusive, then change must come from lower layer !Settings->QueryParams.bInclusive, EPCGLayerSelectionKeyType::Listener); DynamicTracking.AddToTracking(MoveTemp(LayerKey), /*bIsCulled=*/true); // Global change (with bounds) GlobalKey.CustomKey.InitializeAs<MeshPartition::FPCGGlobalSelectionKey>(); DynamicTracking.AddToTracking(MoveTemp(GlobalKey), /*bIsCulled=*/true); };
283       Перебор — for (AActor* MegaMeshActor : FoundMegaMeshActors)
285         Если (AMeshPartition* MegaMesh = Cast<AMeshPartition>(MegaMeshActor))
287           Если (UMeshPartitionEditorComponent* EditorComponent = Cast<UMeshPartitionEditorComponent>(MegaMesh->GetMeshPartitionComponent()))
289             Вызывает AddMegaMeshToTracking(MegaMesh)
291             Объявляет — TArray<MeshPartition::UModifierComponent*> ModifiersToProcess;
292             Вызывает EditorComponent->GetModifiersAffectingBounds(ModifiersToProcess, { InputBounds })
294             Объявляет — MeshPartition::FBuilderSettings BuilderSettings;
296             Записывает в BuilderSettings.ModifiersToProcess значение MoveTemp(ModifiersToProcess)
297             Записывает в BuilderSettings.Transform значение EditorComponent->GetOwner()->GetTransform()
298             Записывает в BuilderSettings.MaxSectionComplexity значение EditorComponent->GetPreviewBuildVariant().MaxSectionComplexity
299             Записывает в BuilderSettings.TypePriorities значение EditorComponent->GetMegaMeshDefinition() ? EditorComponent->GetMegaMeshDefinition()->GetModifierTypePriorities() : TArray<FName>{}
300             Выбор ветви — switch (QueryParams.QueryType)
302               Ветка MeshPartition::EPCGQueryType::Base
303                 Записывает в BuilderSettings.ModifierFilter значение FilterHelpers::FilterOnlyBaseModifiers()
304                 Выходит из ближайшего цикла или switch — break;
305               Ветка MeshPartition::EPCGQueryType::Intermediate
306                 Записывает в BuilderSettings.ModifierFilter значение FilterHelpers::FilterModifiersUntilSubpriorityWithinLayer( QueryParams.LayerName, QueryParams.SubPriority, QueryParams.bInclusive)
308                 Выходит из ближайшего цикла или switch — break;
309               Ветка MeshPartition::EPCGQueryType::IntermediateLayer
310                 Записывает в BuilderSettings.ModifierFilter значение FilterHelpers::FilterModifiersByLastLayerToBuild(QueryParams.LayerName, QueryParams.bInclusive)
311                 Выходит из ближайшего цикла или switch — break;
312               Ветка MeshPartition::EPCGQueryType::Final
313                 Записывает в BuilderSettings.ModifierFilter значение [](const FBuilderSettings&, const FModifierDesc&) {return true; }
314                 Выходит из ближайшего цикла или switch — break;
315               Ветка default
316                 Вызывает ensure(false)
318             Записывает в BuilderSettings.bBuildSpatial значение true
319             Записывает в BuilderSettings.bCacheResult значение CVarEnableBuildCacheResult.GetValueOnAnyThread()
320             Записывает в BuilderSettings.bAllowDDCRead значение CVarEnableBuildDDCRead.GetValueOnAnyThread()
321             Записывает в BuilderSettings.bAllowDDCWrite значение CVarEnableBuildDDCWrite.GetValueOnAnyThread()
322             Записывает в BuilderSettings.bRecomputeNormals значение QueryParams.QueryType != MeshPartition::EPCGQueryType::Base && QueryParams.bRecomputeVertexNormals
323             Записывает в BuilderSettings.TexcoordGenerationOptions значение FChannelCollectionUVLayoutOptions::GetFromDefinition(EditorComponent->GetMegaMeshDefinition())
325             Объявляет — TArray<MeshPartition::FBuildTaskHandle> BuildTaskHandles = Build::LaunchBuilds(BuilderSettings);
327             Объявляет — UMeshPartitionEditorSubsystem* Subsystem = UMeshPartitionEditorSubsystem::Get();
328             Перебор — for (MeshPartition::FBuildTaskHandle& TaskHandle : BuildTaskHandles)
330               Объявляет — int32 SectionIndex = Context->SectionDatas.Emplace();
331               Объявляет — FPCGMeshPartitionElementContext::FSectionData& SectionData = Context->SectionDatas[SectionIndex];
332               Записывает в SectionData.MegaMeshActor значение MegaMesh
335               Записывает в SectionData.MeshDataTransform значение MegaMeshActor->GetTransform()
337               Если (TaskHandle.IsCompleted())
339                 Записывает в SectionData.MeshData значение TaskHandle.GetTask()->GetMesh()
340                 Записывает в SectionData.Spatial значение TaskHandle.GetTask()->GetSpatial()
342               Иначе
344                 Вызывает Context->PendingSectionTasks.Add(TPair<int32, MeshPartition::FBuildTaskHandle>(SectionIndex, MoveTemp(TaskHandle)))
351       Вызывает DynamicTracking.Finalize(InContext)
354   Иначе
356     Если (QueryParams.QueryType == MeshPartition::EPCGQueryType::Final)
358       Записывает в ActorSelector.ActorSelectionClass значение MeshPartition::ACompiledSection::StaticClass()
360       Объявляет — TArray<AActor*> FoundCompiledSections = PCGActorSelector::FindActors(ActorSelector, SourceComponent, BoundsCheck, SelfIgnoreCheck);
361       Перебор — for (AActor* CompiledSectionActor : FoundCompiledSections)
363         Если (MeshPartition::ACompiledSection* CompiledSection = Cast<MeshPartition::ACompiledSection>(CompiledSectionActor))
365           Если (MeshPartition::UPCGDataComponent* PCGData = CompiledSection->GetComponentByClass<MeshPartition::UPCGDataComponent>())
367             Если (SpecifiedMegaMesh && SpecifiedMegaMesh != CompiledSection->GetParentMegaMesh())
369               Переходит к следующей итерации — continue;
372             Объявляет — FPCGMeshPartitionElementContext::FSectionData& SectionData = Context->SectionDatas.Emplace_GetRef();
373             Записывает в SectionData.PCGData значение PCGData
374             Записывает в SectionData.MegaMeshActor значение CompiledSection->GetParentMegaMesh()
375             Обновляет Bounds операцией += с FBox(PCGData->GetSpatial()->GetBoundingBox())
382   Записывает в Context->SurfaceData значение FPCGContext::NewObject_AnyThread<MeshPartition::UPCGMeshPartitionData>(Context)
383   Записывает в Context->SurfaceData->QueryParams значение QueryParams
384   Записывает в Context->SurfaceData->OriginatingComponent значение SourceComponent
386   Записывает в Context->bSectionDataGathered значение true
389 Объявляет — bool bNeedToWaitForSections = false;
390 Ветка препроцессора — #if WITH_EDITOR
392   Цикл — for (auto Iterator = Context->PendingSectionTasks.CreateIterator(); Iterator; ++Iterator)
394     Объявляет — TPair<int32, MeshPartition::FBuildTaskHandle>& PendingSectionTask = *Iterator;
395     Если (PendingSectionTask.Value.IsCompleted())
397       Записывает в Context->SectionDatas[PendingSectionTask.Key].MeshData значение PendingSectionTask.Value.GetTask()->GetMesh()
398       Записывает в Context->SectionDatas[PendingSectionTask.Key].Spatial значение PendingSectionTask.Value.GetTask()->GetSpatial()
399       Вызывает Iterator.RemoveCurrentSwap()
402   Записывает в bNeedToWaitForSections значение !Context->PendingSectionTasks.IsEmpty()
405 Если (Context->bSectionDataGathered && !bSurfaceDataInitialized && !bNeedToWaitForSections)
407   Вызывает Context->SurfaceData->Initialize(Context, World, Transform, Bounds, LocalBounds)
410 Если (Context->NumFramesToWaitBeforeGathering > 0 || bNeedToWaitForSections || !Context->SurfaceData->IsDataReady())
412   Записывает в Context->bIsPaused значение true
413   Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGMeshPartitionElementContext> SharedContext(ContextHandle); if (FPCGMeshPartitionElementContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; if (ContextPtr->NumFramesToWaitBeforeGathering > 0) { ContextPtr->NumFramesToWaitBeforeGathering--; } } })
426   Возвращает false
429 Объявляет — FPCGTaggedData& Output = Context->OutputData.TaggedData.Emplace_GetRef();
430 Записывает в Output.Data значение Context->SurfaceData
432 Возвращает true
```

<a id="sym-303289"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 225 · function

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30102(const AActor*)
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — []
225 Возвращает true
```

<a id="sym-303290"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 226 · function

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30202(const AActor*)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Возвращает true
```

<a id="sym-303291"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 255 · function

```
UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30302(AMeshPartition* MegaMesh)
```

Лямбда AST · строки 255–281

```
254 Захват лямбды — [&DynamicTracking, Settings, InContext]
256 Вызывает check(MegaMesh)
257 Объявляет — FName LayerName = Settings->QueryParams.LayerName;
258 Если (Settings->QueryParams.QueryType == MeshPartition::EPCGQueryType::Intermediate)
260   Если (MegaMesh && MegaMesh->GetMeshPartitionDefinition() && !MegaMesh->GetMeshPartitionDefinition()->GetModifierTypePriorities().Contains(Settings->QueryParams.LayerName))
262     Записывает в LayerName значение NAME_None
267 Объявляет — FPCGSelectionKey GlobalKey = FPCGSelectionKey::CreateFromObjectPtr(MegaMesh);
268 Объявляет — FPCGSelectionKey LayerKey(GlobalKey);
271 Вызывает LayerKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>(Settings->QueryParams.QueryType, LayerName, Settings->QueryParams.SubPriority, // If we're exclusive, then change must come from lower layer !Settings->QueryParams.bInclusive, EPCGLayerSelectionKeyType::Listener)
276 Вызывает DynamicTracking.AddToTracking(MoveTemp(LayerKey), /*bIsCulled=*/true)
279 Вызывает GlobalKey.CustomKey.InitializeAs<MeshPartition::FPCGGlobalSelectionKey>()
280 Вызывает DynamicTracking.AddToTracking(MoveTemp(GlobalKey), /*bIsCulled=*/true)
```

<a id="sym-303292"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 313 · function

```
UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30402(const FBuilderSettings&, const FModifierDesc&)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — []
313 Возвращает true
```

<a id="sym-303293"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30502

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.cpp, строка 414 · function

```
UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal::__anonc99d72b30502()
```

Лямбда AST · строки 414–425

```
413 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
415 Объявляет — FPCGContext::FSharedContext<FPCGMeshPartitionElementContext> SharedContext(ContextHandle);
416 Если (FPCGMeshPartitionElementContext* ContextPtr = SharedContext.Get())
418   Записывает в ContextPtr->bIsPaused значение false
420   Если (ContextPtr->NumFramesToWaitBeforeGathering > 0)
422     Операция — ContextPtr->NumFramesToWaitBeforeGathering--
```

<a id="sym-303294"></a>

## UE::MeshPartition::UPCGQuerySettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 28 · function

```
FName UE::MeshPartition::UPCGQuerySettings::GetDefaultNodeName() const
```

AST · строки 28–28

```
28 Возвращает FName(TEXT("MegaMeshQuery"))
```

<a id="sym-303295"></a>

## UE::MeshPartition::UPCGQuerySettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 29 · function

```
FText UE::MeshPartition::UPCGQuerySettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshQuerySettings", "NodeTitle", "Mesh Partition Query". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("PCGMegaMeshQuerySettings", "NodeTitle", "Mesh Partition Query")
```

<a id="sym-303296"></a>

## UE::MeshPartition::UPCGQuerySettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 30 · prototype

```
FText UE::MeshPartition::UPCGQuerySettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303280)

<a id="sym-303297"></a>

## UE::MeshPartition::UPCGQuerySettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 31 · function

```
EPCGSettingsType UE::MeshPartition::UPCGQuerySettings::GetType() const
```

AST · строки 31–31

```
31 Возвращает EPCGSettingsType::Spatial
```

<a id="sym-303298"></a>

## UE::MeshPartition::UPCGQuerySettings::GetStaticTrackedKeys

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 32 · prototype

```
void UE::MeshPartition::UPCGQuerySettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303281)

<a id="sym-303299"></a>

## UE::MeshPartition::UPCGQuerySettings::CanDynamicallyTrackKeys

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 33 · function

```
bool UE::MeshPartition::UPCGQuerySettings::CanDynamicallyTrackKeys() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-303300"></a>

## UE::MeshPartition::UPCGQuerySettings::ApplyDeprecationBeforeUpdatePins

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 34 · prototype

```
void UE::MeshPartition::UPCGQuerySettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

[Разбор связанной реализации](symbols-0304.md#sym-303282)

<a id="sym-303301"></a>

## UE::MeshPartition::UPCGQuerySettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 38 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGQuerySettings::InputPinProperties() const
```

Реализация для этой записи пока не установлена.

<a id="sym-303302"></a>

## UE::MeshPartition::UPCGQuerySettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGQuerySettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303284)

<a id="sym-303303"></a>

## UE::MeshPartition::UPCGQuerySettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 41 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGQuerySettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303285)

<a id="sym-303304"></a>

## UE::MeshPartition::FPCGMeshPartitionElementContext::AddExtraStructReferencedObjects

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 82 · prototype

```
void UE::MeshPartition::FPCGMeshPartitionElementContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0304.md#sym-303286)

<a id="sym-303305"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::IsCacheable

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 88 · function

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::IsCacheable(const UPCGSettings * InSettings) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-303306"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::CanExecuteOnlyOnMainThread

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 89 · prototype

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::CanExecuteOnlyOnMainThread(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303287)

<a id="sym-303307"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::CreateContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 91 · function

```
FPCGContext * UE::MeshPartition::FPCGMeshPartitionQueryElement::CreateContext()
```

AST · строки 91–91

```
91 Возвращает new FPCGMeshPartitionElementContext()
```

<a id="sym-303308"></a>

## UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionQuery.h, строка 93 · prototype

```
bool UE::MeshPartition::FPCGMeshPartitionQueryElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303288)

<a id="sym-303309"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 41 · function

```
void UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions(bool bRequireAllVertsPerTriangle,const FMeshData & SectionMesh,const FTransform & SectionMeshTransform,const Geometry::TPointHashGrid3<int32,double> & HashGrid,TArray<FVector3d> SourcePositions,Geometry::FDynamicMesh3 & WorldSpaceProjectionMeshOut)
```

AST · строки 41–141

```
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::AppendTrianglesThatTouchSourcePositions)
52 Объявляет — TArray<bool> VidRelevanceFlags;
53 Вызывает VidRelevanceFlags.SetNumZeroed(SectionMesh.MaxVertexID())
54 Вызывает ParallelFor(SectionMesh.MaxVertexID(), [&SectionMesh, &SectionMeshTransform, &HashGrid, &SourcePositions, &VidRelevanceFlags](int32 Vid) { if (!SectionMesh.IsVertex(Vid)) { return; } FVector3d WorldPosition = SectionMeshTransform.TransformPosition(SectionMesh.GetVertex(Vid)); int32 FoundIndex = HashGrid.FindNearestInRadius(WorldPosition, VertexSearchCellSize, [&WorldPosition, &SourcePositions](int32 CandidateIndex) { return FVector3d::DistSquared(WorldPosition, SourcePositions[CandidateIndex]); }).Key; if (SourcePositions.IsValidIndex(FoundIndex)) { VidRelevanceFlags[Vid] = true; } })
72 Объявляет — TArray<bool> TidRelevanceFlags;
73 Вызывает TidRelevanceFlags.SetNumZeroed(SectionMesh.MaxTriangleID())
74 Если (bRequireAllVertsPerTriangle)
76   Вызывает ParallelFor(SectionMesh.MaxTriangleID(), [&SectionMesh, &VidRelevanceFlags, &TidRelevanceFlags](int32 Tid) { if (!SectionMesh.IsTriangle(Tid)) { return; } Geometry::FIndex3i TriVids = SectionMesh.GetTriangle(Tid); for (int SubIdx = 0; SubIdx < 3; ++SubIdx) { if (!VidRelevanceFlags[TriVids[SubIdx]]) { return; } } // If we got to here, all verts were relevant TidRelevanceFlags[Tid] = true; })
94 Иначе
96   Вызывает ParallelFor(SectionMesh.MaxTriangleID(), [&SectionMesh, &VidRelevanceFlags, &TidRelevanceFlags](int32 Tid) { if (!SectionMesh.IsTriangle(Tid)) { return; } Geometry::FIndex3i TriVids = SectionMesh.GetTriangle(Tid); for (int SubIdx = 0; SubIdx < 3; ++SubIdx) { if (VidRelevanceFlags[TriVids[SubIdx]]) { TidRelevanceFlags[Tid] = true; return; } } })
115 Объявляет — TArray<int32> SourceVidToInsertedVid;
116 Вызывает SourceVidToInsertedVid.Init(IndexConstants::InvalidID, SectionMesh.MaxVertexID())
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::AppendTrianglesThatTouchSourcePositions::Append)
119 Перебор — for (int32 Tid : SectionMesh.TriangleIndicesItr())
121   Если (!TidRelevanceFlags[Tid])
123     Переходит к следующей итерации — continue;
126   Объявляет — Geometry::FIndex3i TriVids = SectionMesh.GetTriangle(Tid);
127   Объявляет — Geometry::FIndex3i RemappedTriVids;
128   Цикл — for (int i = 0; i < 3; ++i)
130     Объявляет — int32 SourceVid = TriVids[i];
131     Если (SourceVidToInsertedVid[SourceVid] < 0)
133       Объявляет — FVector3d WorldPosition = SectionMeshTransform.TransformPosition(SectionMesh.GetVertex(SourceVid));
134       Записывает в SourceVidToInsertedVid[SourceVid] значение WorldSpaceProjectionMeshOut.AppendVertex(WorldPosition)
136     Записывает в RemappedTriVids[i] значение SourceVidToInsertedVid[SourceVid]
138   Вызывает WorldSpaceProjectionMeshOut.AppendTriangle(RemappedTriVids)
```

<a id="sym-303310"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 55 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00102(int32 Vid)
```

Лямбда AST · строки 55–69

```
54 Захват лямбды — [&SectionMesh, &SectionMeshTransform, &HashGrid, &SourcePositions, &VidRelevanceFlags]
56 Если (!SectionMesh.IsVertex(Vid))
58   Завершает вызов без значения
60 Объявляет — FVector3d WorldPosition = SectionMeshTransform.TransformPosition(SectionMesh.GetVertex(Vid));
61 Объявляет — int32 FoundIndex = HashGrid.FindNearestInRadius(WorldPosition, VertexSearchCellSize, [&WorldPosition, &SourcePositions](int32 CandidateIndex) { return FVector3d::DistSquared(WorldPosition, SourcePositions[CandidateIndex]); }).Key;
65 Если (SourcePositions.IsValidIndex(FoundIndex))
67   Записывает в VidRelevanceFlags[Vid] значение true
```

<a id="sym-303311"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00102::__anon75b2fca00202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 62 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00102::__anon75b2fca00202(int32 CandidateIndex)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&WorldPosition, &SourcePositions]
63 Возвращает FVector3d::DistSquared(WorldPosition, SourcePositions[CandidateIndex])
```

<a id="sym-303312"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 77 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00302(int32 Tid)
```

Лямбда AST · строки 77–92

```
76 Захват лямбды — [&SectionMesh, &VidRelevanceFlags, &TidRelevanceFlags]
78 Если (!SectionMesh.IsTriangle(Tid))
80   Завершает вызов без значения
82 Объявляет — Geometry::FIndex3i TriVids = SectionMesh.GetTriangle(Tid);
83 Цикл — for (int SubIdx = 0; SubIdx < 3; ++SubIdx)
85   Если (!VidRelevanceFlags[TriVids[SubIdx]])
87     Завершает вызов без значения
91 Записывает в TidRelevanceFlags[Tid] значение true
```

<a id="sym-303313"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 97 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::AppendTrianglesThatTouchSourcePositions::__anon75b2fca00402(int32 Tid)
```

Лямбда AST · строки 97–111

```
96 Захват лямбды — [&SectionMesh, &VidRelevanceFlags, &TidRelevanceFlags]
98 Если (!SectionMesh.IsTriangle(Tid))
100   Завершает вызов без значения
102 Объявляет — Geometry::FIndex3i TriVids = SectionMesh.GetTriangle(Tid);
103 Цикл — for (int SubIdx = 0; SubIdx < 3; ++SubIdx)
105   Если (VidRelevanceFlags[TriVids[SubIdx]])
107     Записывает в TidRelevanceFlags[Tid] значение true
108     Завершает вызов без значения
```

<a id="sym-303314"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 144 · function

```
bool UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes(const Geometry::TPointHashGrid3<int32,double> & HashGrid,const TArray<FVector3d> & SourcePositions,const TOptional<TArray<FVector3d>> & DestinationPositions,TOptional<Geometry::FAxisAlignedBox3d> ConstraintBounds,const TArray<TPair<FName,TArray<float>>> & Weights,const FTransform & MeshTransform,Geometry::FDynamicMesh3 & MeshOut)
```

AST · строки 144–223

```
149 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::ApplyDataToMeshAttributes)
151 Вызывает MeshOut.DiscardAttributes()
152 Вызывает MeshOut.EnableAttributes()
154 Объявляет — Geometry::FDynamicMeshAttributeSet* Attributes = MeshOut.Attributes();
155 Если (!ensure(Attributes))
157   Возвращает false
160 Если (DestinationPositions)
162   Вызывает Attributes->EnableSculptLayers(2)
163   Если (!ensure(Attributes->GetSculptLayers()))
165     Возвращает false
167   Вызывает Attributes->GetSculptLayers()->SetActiveLayer(1)
170 Вызывает Attributes->SetNumWeightLayers(Weights.Num())
171 Цикл — for (int32 WeightLayerIndex = 0; WeightLayerIndex < Attributes->NumWeightLayers(); ++WeightLayerIndex)
173   Объявляет — Geometry::FDynamicMeshWeightAttribute* Layer = Attributes->GetWeightLayer(WeightLayerIndex);
174   Вызывает Layer->SetName(Weights[WeightLayerIndex].Key)
177 Вызывает ParallelFor(MeshOut.MaxVertexID(), [&HashGrid, &MeshOut, &SourcePositions, DestPositionsPtr = DestinationPositions.GetPtrOrNull(), &Weights, Attributes, &ConstraintBounds, &MeshTransform](int32 Vid) { if (!MeshOut.IsVertex(Vid)) { return; } FVector3d CurrentWorldPosition = MeshTransform.TransformPosition(MeshOut.GetVertex(Vid)); int32 FoundIndex = HashGrid.FindNearestInRadius(CurrentWorldPosition, VertexSearchCellSize, [&CurrentWorldPosition, &SourcePositions](int32 CandidateIndex) { return FVector3d::DistSquared(CurrentWorldPosition, SourcePositions[CandidateIndex]); }).Key; if (FoundIndex == IndexConstants::InvalidID || !ensure(SourcePositions.IsValidIndex(FoundIndex))) { return; } if (DestPositionsPtr && ensure(DestPositionsPtr->IsValidIndex(FoundIndex))) { FVector3d Destination = (*DestPositionsPtr)[FoundIndex]; if (ConstraintBounds.IsSet()) { Destination = ConstraintBounds->Clamp(Destination); } MeshOut.SetVertex(Vid, MeshTransform.InverseTransformPosition(Destination)); } for (int32 ChannelIndex = 0; ChannelIndex < Weights.Num(); ++ChannelIndex) { Geometry::FDynamicMeshWeightAttribute* WeightLayer = Attributes->GetWeightLayer(ChannelIndex); if (ensure(WeightLayer)) { WeightLayer->SetValue(Vid, &Weights[ChannelIndex].Value[FoundIndex]); } } })
217 Если (DestinationPositions)
219   Вызывает Attributes->GetSculptLayers()->UpdateLayersFromMesh()
222 Возвращает true
```

<a id="sym-303315"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes::__anon75b2fca00502

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 180 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes::__anon75b2fca00502(int32 Vid)
```

Лямбда AST · строки 180–215

```
177 Захват лямбды — [&HashGrid, &MeshOut, &SourcePositions, DestPositionsPtr = DestinationPositions.GetPtrOrNull(), &Weights, Attributes, &ConstraintBounds, &MeshTransform]
181 Если (!MeshOut.IsVertex(Vid))
183   Завершает вызов без значения
185 Объявляет — FVector3d CurrentWorldPosition = MeshTransform.TransformPosition(MeshOut.GetVertex(Vid));
187 Объявляет — int32 FoundIndex = HashGrid.FindNearestInRadius(CurrentWorldPosition, VertexSearchCellSize, [&CurrentWorldPosition, &SourcePositions](int32 CandidateIndex) { return FVector3d::DistSquared(CurrentWorldPosition, SourcePositions[CandidateIndex]); }).Key;
192 Если (FoundIndex == IndexConstants::InvalidID || !ensure(SourcePositions.IsValidIndex(FoundIndex)))
194   Завершает вызов без значения
197 Если (DestPositionsPtr && ensure(DestPositionsPtr->IsValidIndex(FoundIndex)))
199   Объявляет — FVector3d Destination = (*DestPositionsPtr)[FoundIndex];
200   Если (ConstraintBounds.IsSet())
202     Записывает в Destination значение ConstraintBounds->Clamp(Destination)
204   Вызывает MeshOut.SetVertex(Vid, MeshTransform.InverseTransformPosition(Destination))
207 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Weights.Num(); ++ChannelIndex)
209   Объявляет — Geometry::FDynamicMeshWeightAttribute* WeightLayer = Attributes->GetWeightLayer(ChannelIndex);
210   Если (ensure(WeightLayer))
212     Вызывает WeightLayer->SetValue(Vid, &Weights[ChannelIndex].Value[FoundIndex])
```

<a id="sym-303316"></a>

## UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes::__anon75b2fca00502::__anon75b2fca00602

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 188 · function

```
UE::MeshPartition::PCGMegaMeshSculptLayerWriteLocals::ApplyDataToMeshAttributes::__anon75b2fca00502::__anon75b2fca00602(int32 CandidateIndex)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [&CurrentWorldPosition, &SourcePositions]
189 Возвращает FVector3d::DistSquared(CurrentWorldPosition, SourcePositions[CandidateIndex])
```

<a id="sym-303317"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 227 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGSculptLayerWriteSettings::InputPinProperties() const
```

AST · строки 227–249

```
229 Объявляет — using namespace PCGMegaMeshSculptLayerWriteLocals;
231 Объявляет — TArray<FPCGPinProperties> PinProperties;
232 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point, /*bInAllowMultipleConnections=*/ true, /*bAllowMultipleData=*/ true, LOCTEXT("InputPinTooltip", "Points corresponding to vertices. Source and destination world " "positions are set via positions or attributes according to node settings, and channel values are float attributes."));
236 Вызывает InputPin.SetRequiredPin()
238 Объявляет — FPCGPinProperties& MegaMeshSpatialPin = PinProperties.Emplace_GetRef(PCGMegaMeshSculptLayerWriteLocals::MegaMeshSpatialLabel, EPCGDataType::Spatial, /*bInAllowMultipleConnections=*/ false, /*bAllowMultipleData=*/ false, LOCTEXT("MegaMeshSpatialTooltip", "Spatial data for the mesh partition being modified."));
241 Вызывает MegaMeshSpatialPin.SetRequiredPin()
243 Объявляет — FPCGPinProperties& BoundsPin = PinProperties.Emplace_GetRef(BoundingShapeLabel, EPCGDataType::Spatial, /*bInAllowMultipleConnections=*/ false, /*bAllowMultipleData=*/ false, LOCTEXT("BoundingShapePinTooltip", "Optional bounds to use instead of the PCG bounds."));
246 Вызывает BoundsPin.SetAdvancedPin()
248 Возвращает PinProperties
```

<a id="sym-303318"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 251 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGSculptLayerWriteSettings::OutputPinProperties() const
```

AST · строки 251–258

```
253 Объявляет — TArray<FPCGPinProperties> PinProperties;
254 Объявляет — FPCGPinProperties& DependencyPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
255 Записывает в DependencyPin.Usage значение EPCGPinUsage::DependencyOnly
257 Возвращает PinProperties
```

<a id="sym-303319"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 260 · function

```
FPCGElementPtr UE::MeshPartition::UPCGSculptLayerWriteSettings::CreateElement() const
```

AST · строки 260–263

```
262 Возвращает MakeShared<FPCGSculptLayerWriteElement>()
```

<a id="sym-303320"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::CreateContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 265 · function

```
FPCGContext * UE::MeshPartition::FPCGSculptLayerWriteElement::CreateContext()
```

AST · строки 265–268

```
267 Возвращает new FPCGSculptLayerWriteContext()
```

<a id="sym-303321"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 271 · function

```
bool UE::MeshPartition::FPCGSculptLayerWriteElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 271–357

```
273 Ветка препроцессора — #if !WITH_EDITOR
274   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition writing is not supported at runtime.")
275   Возвращает true
276   Ветка препроцессора — #else // WITH_EDITOR
278     Объявляет — using namespace PCGMegaMeshSculptLayerWriteLocals;
280     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::PrepareDataInternal)
282     Объявляет — FPCGSculptLayerWriteContext* Context = static_cast<FPCGSculptLayerWriteContext*>(InContext);
283     Если (!ensure(Context))
285       Возвращает true
288     Объявляет — const UPCGSculptLayerWriteSettings* Settings = Context->GetInputSettings<UPCGSculptLayerWriteSettings>();
289     Если (!ensure(Settings))
291       Возвращает true
294     Если (!Settings->bWritePositions && Settings->Channels.IsEmpty())
297       Возвращает true
300     Объявляет — TArray<FPCGTaggedData> MegaMeshSpatialInputs = Context->InputData.GetInputsByPin(PCGMegaMeshSculptLayerWriteLocals::MegaMeshSpatialLabel);
303     Объявляет — const MeshPartition::UPCGMeshPartitionData* MegaMeshSpatialData = MegaMeshSpatialInputs.Num() == 1 ? Cast<MeshPartition::UPCGMeshPartitionData>(MegaMeshSpatialInputs[0].Data) : nullptr;
305     Если (!MegaMeshSpatialData)
307       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoMegaMeshData", "FPCGSculptLayerWriteElement requires spatial data from a MeshPartition " "query node to build its internal mesh."), Context)
309       Возвращает true
313     Объявляет — AMeshPartition* MegaMeshToUse = nullptr;
314     Перебор — for (const MeshPartition::UPCGMeshPartitionData::FSectionData& SectionData : MegaMeshSpatialData->SectionDatas)
316       Если (!SectionData.MeshData)
318         Переходит к следующей итерации — continue;
321       Объявляет — AMeshPartition* SectionMegaMesh = SectionData.MegaMeshActor.Get();
322       Если (MegaMeshToUse && MegaMeshToUse != SectionMegaMesh)
324         Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("MultipleMegaMeshes", "Spatial data contains data from more than one MeshPartition actor, but " "only one MeshPartition will be targeted."), Context)
326         Выходит из ближайшего цикла или switch — break;
328       Записывает в MegaMeshToUse значение SectionMegaMesh
331     Если (!MegaMeshToUse)
333       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoAffectedMeshPartition", "Could not find a MeshPartition to target."), Context)
334       Возвращает true
338     Объявляет — UE::MeshPartition::Utils::FGetPCGManagedMegaMeshModifierParams ResourceParams;
339     Записывает в ResourceParams.PCGContext значение InContext
340     Записывает в ResourceParams.Element значение this
341     Записывает в ResourceParams.MegaMesh значение MegaMeshToUse
342     Записывает в ResourceParams.Layer значение Settings->Type
343     Записывает в ResourceParams.Priority значение Settings->Priority
345     Объявляет — MeshPartition::UProjectMeshLayersModifier* ModifierComponent = UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier<MeshPartition::UProjectMeshLayersModifier>( ResourceParams, Context->bNeedToReinitialize);
347     Если (!ensure(ModifierComponent))
349       Возвращает true
352     Записывает в Context->ModifierComponent значение ModifierComponent
354     Возвращает true
```

<a id="sym-303322"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.cpp, строка 359 · function

```
bool UE::MeshPartition::FPCGSculptLayerWriteElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 359–553

```
361 Ветка препроцессора — #if !WITH_EDITOR
362   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition writing is not supported at runtime.")
363   Возвращает true
364   Ветка препроцессора — #else // WITH_EDITOR
366     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::Execute)
368     Объявляет — using namespace PCGMegaMeshSculptLayerWriteLocals;
370     Если (!ensure(InContext))
372       Возвращает true
375     Объявляет — FPCGSculptLayerWriteContext* Context = static_cast<FPCGSculptLayerWriteContext*>(InContext);
376     Объявляет — const UPCGSculptLayerWriteSettings* Settings = Context->GetInputSettings<UPCGSculptLayerWriteSettings>();
377     Если (!ensure(Settings))
379       Возвращает true
382     Если (!Settings->bWritePositions && Settings->Channels.IsEmpty())
385       Возвращает true
388     Объявляет — MeshPartition::UProjectMeshLayersModifier* ModifierComponent = Context->ModifierComponent.Get();
390     Если (!ModifierComponent || !Context->bNeedToReinitialize)
393       Возвращает true
397     Объявляет — UE::MeshPartition::Utils::FGatherNewVertexDataFromPointDataInputParams GatherParams;
399     Записывает в GatherParams.PointInputs значение Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel)
400     Если (GatherParams.PointInputs.IsEmpty())
402       Возвращает true
405     Объявляет — TArray<FPCGTaggedData> MegaMeshSpatialInputs = Context->InputData.GetInputsByPin(PCGMegaMeshSculptLayerWriteLocals::MegaMeshSpatialLabel);
406     Объявляет — const MeshPartition::UPCGMeshPartitionData* MegaMeshSpatialData = MegaMeshSpatialInputs.Num() == 1 ? Cast<MeshPartition::UPCGMeshPartitionData>(MegaMeshSpatialInputs[0].Data) : nullptr;
408     Если (!ensure(MegaMeshSpatialData))
411       Возвращает true
414     Если (Settings->bSourcePositionIsAttribute)
416       Записывает в GatherParams.SourcePositionsAttribute значение Settings->SourcePositionsAttribute
418     Записывает в GatherParams.ChannelsIn значение Settings->Channels
420     Записывает в GatherParams.ContextForLogging значение Context
423     Объявляет — TArray<FVector3d> SourcePositions;
424     Объявляет — TOptional<TArray<FVector3d>> DestinationPositions;
425     Объявляет — TArray<FVector3d>* DestPositionsPtr = nullptr;
426     Если (Settings->bWritePositions && // Either source or destination should be an attribute, otherwise there is no point in // writing because we would be using the exact same values for both. (Settings->bDestinationPositionIsAttribute || Settings->bSourcePositionIsAttribute))
431       Записывает в DestPositionsPtr значение &DestinationPositions.Emplace()
432       Если (Settings->bDestinationPositionIsAttribute)
434         Записывает в GatherParams.DestPositionsAttribute значение Settings->DestinationPositionsAttribute
437     Объявляет — TArray<TPair<FName, TArray<float>>> Weights;
438     Вызывает UE::MeshPartition::Utils::GatherNewVertexDataFromPointData(GatherParams, SourcePositions, DestPositionsPtr, Weights)
440     Если (SourcePositions.IsEmpty())
442       Возвращает true
444     Если (DestPositionsPtr && DestPositionsPtr->Num() != SourcePositions.Num())
446       Вызывает DestinationPositions.Reset()
447       Записывает в DestPositionsPtr значение nullptr
451     Объявляет — TOptional<Geometry::FAxisAlignedBox3d> InputBounds;
452     Объявляет — TOptional<Geometry::FAxisAlignedBox3d> ConstraintBounds;
453     Объявляет — bool bUnionWasCreated;
454     Объявляет — const UPCGSpatialData* BoundingShape = PCGSettingsHelpers::ComputeBoundingShape(Context, BoundingShapeLabel, bUnionWasCreated);
456     Если (!Context->InputData.GetInputsByPin(BoundingShapeLabel).IsEmpty() && ensure(BoundingShape))
458       Записывает в InputBounds значение BoundingShape->GetBounds()
459       Если (Settings->bConstrainToBounds && DestPositionsPtr)
461         Записывает в ConstraintBounds значение BoundingShape->GetBounds()
464     Иначе
464       Если (UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get()))
466         Записывает в InputBounds значение SourceComponent->GetGridBounds()
468         Если (Settings->bConstrainToBounds && DestPositionsPtr)
472           Объявляет — UPCGComponent* OriginalComponent = SourceComponent ? SourceComponent->GetOriginalComponent() : nullptr;
473           Объявляет — AActor* Owner = OriginalComponent ? OriginalComponent->GetOwner() : nullptr;
474           Если (Owner)
476             Записывает в ConstraintBounds значение PCGHelpers::GetActorBounds(Owner)
482     Объявляет — Geometry::TPointHashGrid3<int32, double> HashGrid(VertexSearchCellSize, IndexConstants::InvalidID);
484     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSculptLayerWriteElement::PopulateHashGrid)
486     Вызывает HashGrid.Reserve(SourcePositions.Num())
487     Цикл — for (int32 Index = 0; Index < SourcePositions.Num(); ++Index)
490       Объявляет — FPCGPoint BoundingShapeSample;
491       Объявляет — FBox ContainingBox;
492       Обновляет ContainingBox операцией += с SourcePositions[Index]
493       Если (BoundingShape && !BoundingShape->SamplePoint(FTransform(SourcePositions[Index]), ContainingBox, BoundingShapeSample, nullptr))
495         Переходит к следующей итерации — continue;
498       Вызывает HashGrid.InsertPointUnsafe(Index, SourcePositions[Index])
503     Объявляет — Geometry::FDynamicMesh3 ProjectionMesh;
504     Перебор — for (const MeshPartition::UPCGMeshPartitionData::FSectionData& SectionData : MegaMeshSpatialData->SectionDatas)
506       Если (!SectionData.MeshData || SectionData.MegaMeshActor.Get() != ModifierComponent->GetAffectedMeshPartition())
508         Переходит к следующей итерации — continue;
511       Вызывает AppendTrianglesThatTouchSourcePositions(Settings->bOnlyIncludeFullyModifiedTriangles, *SectionData.MeshData, SectionData.Transform, HashGrid, SourcePositions, ProjectionMesh)
515     Объявляет — FVector3d MeshOrigin = InputBounds.IsSet() ? InputBounds->Center() : ProjectionMesh.GetBounds(true).Center();
516     Объявляет — FTransform ProjectionMeshTransform(MeshOrigin);
517     Вызывает MeshTransforms::ApplyTransformInverse(ProjectionMesh, ProjectionMeshTransform)
520     Вызывает ApplyDataToMeshAttributes(HashGrid, SourcePositions, DestinationPositions, ConstraintBounds, Weights, ProjectionMeshTransform, ProjectionMesh)
527     Объявляет — TArray<FSculptLayerModifierWeightAttributeEntry> ChannelEntries;
528     Перебор — for (const FName& ChannelName : Settings->Channels)
530       Объявляет — FSculptLayerModifierWeightAttributeEntry& Entry = ChannelEntries.Emplace_GetRef();
531       Записывает в Entry.ChannelName значение ChannelName
533     Вызывает ModifierComponent->SetChannelEntries(ChannelEntries)
535     Вызывает ModifierComponent->SetSculptLayerMesh(ProjectionMesh, /*bTransact*/ false)
536     Вызывает ModifierComponent->SetWorldTransform(ProjectionMeshTransform)
537     Вызывает ModifierComponent->SetClosestPointProjection(Settings->MaxClosestPointDistance)
539     Если (InputBounds.IsSet())
541       Вызывает ModifierComponent->SetEditVolumeExtents(InputBounds->Extents())
550     Возвращает true
```

<a id="sym-303323"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 45 · function

```
FName UE::MeshPartition::UPCGSculptLayerWriteSettings::GetDefaultNodeName() const
```

AST · строки 45–45

```
45 Возвращает FName(TEXT("MegaMeshSculptLayerWrite"))
```

<a id="sym-303324"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 46 · function

```
FText UE::MeshPartition::UPCGSculptLayerWriteSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshSculptWrite", "NodeTitle", "MeshPartition Sculpt Layer Write". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает NSLOCTEXT("PCGMegaMeshSculptWrite", "NodeTitle", "MeshPartition Sculpt Layer Write")
```

<a id="sym-303325"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 47 · function

```
FText UE::MeshPartition::UPCGSculptLayerWriteSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshSculptWrite", "NodeTooltip", "Edits vertices in the mesh partition by spawning a Sculpt Layers Modifier whose projection mesh is obtained by taking " "vertices at specified positions and moving them. The source positions and destination positions are specified " "either by attributes or positions of the passed-in points. Can also optionally write weight channel values, " "where the channel name should match a float attribute.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–51

```
47 Возвращает NSLOCTEXT("PCGMegaMeshSculptWrite", "NodeTooltip", "Edits vertices in the mesh partition by spawning a Sculpt Layers Modifier whose projection mesh is obtained by taking " "vertices at specified positions and moving them. The source positions and destination positions are specified " "either by attributes or positions of the passed-in points. Can also optionally write weight channel values, " "where the channel name should match a float attribute.")
```

<a id="sym-303326"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 52 · function

```
EPCGSettingsType UE::MeshPartition::UPCGSculptLayerWriteSettings::GetType() const
```

AST · строки 52–52

```
52 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303327"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 56 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGSculptLayerWriteSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303317)

<a id="sym-303328"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 57 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGSculptLayerWriteSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303318)

<a id="sym-303329"></a>

## UE::MeshPartition::UPCGSculptLayerWriteSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 58 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGSculptLayerWriteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303319)

<a id="sym-303330"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::CreateContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 133 · prototype

```
FPCGContext * UE::MeshPartition::FPCGSculptLayerWriteElement::CreateContext()
```

[Разбор связанной реализации](symbols-0304.md#sym-303320)

<a id="sym-303331"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 134 · prototype

```
bool UE::MeshPartition::FPCGSculptLayerWriteElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303321)

<a id="sym-303332"></a>

## UE::MeshPartition::FPCGSculptLayerWriteElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionSculptLayerWrite.h, строка 135 · prototype

```
bool UE::MeshPartition::FPCGSculptLayerWriteElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303322)

<a id="sym-303333"></a>

## UE::MeshPartition::UPCGWriteSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 31 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGWriteSettings::InputPinProperties() const
```

AST · строки 31–48

```
33 Объявляет — using namespace PCGMegaMeshWriteLocals;
35 Объявляет — TArray<FPCGPinProperties> PinProperties;
36 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point, /*bInAllowMultipleConnections=*/ true, /*bAllowMultipleData=*/ true, LOCTEXT("InputPinTooltip", "Points corresponding to vertices. Source and destination world " "positions are set via positions or attributes according to node settings, and channel values are float attributes."));
40 Вызывает InputPin.SetRequiredPin()
42 Объявляет — FPCGPinProperties& BoundsPin = PinProperties.Emplace_GetRef(BoundingShapeLabel, EPCGDataType::Spatial, /*bInAllowMultipleConnections=*/ false, /*bAllowMultipleData=*/ false, LOCTEXT("BoundingShapePinTooltip", "Optional bounds to use instead of the PCG bounds."));
45 Вызывает BoundsPin.SetAdvancedPin()
47 Возвращает PinProperties
```

<a id="sym-303334"></a>

## UE::MeshPartition::UPCGWriteSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 50 · function

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGWriteSettings::OutputPinProperties() const
```

AST · строки 50–57

```
52 Объявляет — TArray<FPCGPinProperties> PinProperties;
53 Объявляет — FPCGPinProperties& DependencyPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
54 Записывает в DependencyPin.Usage значение EPCGPinUsage::DependencyOnly
56 Возвращает PinProperties
```

<a id="sym-303335"></a>

## UE::MeshPartition::UPCGWriteSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 59 · function

```
FPCGElementPtr UE::MeshPartition::UPCGWriteSettings::CreateElement() const
```

AST · строки 59–62

```
61 Возвращает MakeShared<FPCGWriteElement>()
```

<a id="sym-303336"></a>

## UE::MeshPartition::FPCGWriteElement::CreateContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 64 · function

```
FPCGContext * UE::MeshPartition::FPCGWriteElement::CreateContext()
```

AST · строки 64–67

```
66 Возвращает new FPCGMegaMeshWriteContext()
```

<a id="sym-303337"></a>

## UE::MeshPartition::FPCGWriteElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 70 · function

```
bool UE::MeshPartition::FPCGWriteElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 70–132

```
72 Ветка препроцессора — #if !WITH_EDITOR
73   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition writing is not supported at runtime.")
74   Возвращает true
75   Ветка препроцессора — #else // WITH_EDITOR
77     Объявляет — using namespace PCGMegaMeshWriteLocals;
79     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWriteElement::PrepareDataInternal)
81     Объявляет — FPCGMegaMeshWriteContext* Context = static_cast<FPCGMegaMeshWriteContext*>(InContext);
82     Если (!ensure(Context))
84       Возвращает true
87     Объявляет — const MeshPartition::UPCGWriteSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGWriteSettings>();
88     Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
89     Если (!ensure(Settings && PCGComponent))
91       Возвращает true
94     Если (!Settings->bWritePositions && Settings->Channels.IsEmpty())
97       Возвращает true
100     Объявляет — AMeshPartition* MegaMeshToUse = Settings->AffectedMegaMesh.Get();
101     Если (!MegaMeshToUse)
103       Записывает в MegaMeshToUse значение UE::MeshPartition::Utils::FindClosestMegaMesh(*PCGComponent)
106     Если (!MegaMeshToUse)
108       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoAffectedMegaMesh", "Could not find a MeshPartition to target."), Context)
109       Возвращает true
112     Объявляет — MeshPartition::Utils::FGetPCGManagedMegaMeshModifierParams ResourceParams;
113     Записывает в ResourceParams.PCGContext значение InContext
114     Записывает в ResourceParams.Element значение this
116     Записывает в ResourceParams.MegaMesh значение MegaMeshToUse
117     Записывает в ResourceParams.Layer значение Settings->Type
118     Записывает в ResourceParams.Priority значение Settings->Priority
120     Объявляет — MeshPartition::USimpleWriteModifier* ModifierComponent = UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier<MeshPartition::USimpleWriteModifier>( ResourceParams, Context->bNeedToReinitialize);
122     Если (!ensure(ModifierComponent))
124       Возвращает true
127     Записывает в Context->ModifierComponent значение ModifierComponent
129     Возвращает true
```

<a id="sym-303338"></a>

## UE::MeshPartition::FPCGWriteElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.cpp, строка 134 · function

```
bool UE::MeshPartition::FPCGWriteElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 134–282

```
136 Ветка препроцессора — #if !WITH_EDITOR
137   Вызывает UE_LOGF(LogPCGMegaMeshInterop, Error, "PCG Mesh Partition writing is not supported at runtime.")
138   Возвращает true
139   Ветка препроцессора — #else // WITH_EDITOR
141     Объявляет — using namespace PCGMegaMeshWriteLocals;
143     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWriteElement::Execute)
145     Если (!ensure(InContext))
147       Возвращает true
150     Объявляет — FPCGMegaMeshWriteContext* Context = static_cast<FPCGMegaMeshWriteContext*>(InContext);
151     Объявляет — const MeshPartition::UPCGWriteSettings* Settings = Context->GetInputSettings<MeshPartition::UPCGWriteSettings>();
152     Если (!ensure(Settings))
154       Возвращает true
157     Если (!Settings->bWritePositions && Settings->Channels.IsEmpty())
160       Возвращает true
163     Объявляет — MeshPartition::USimpleWriteModifier* ModifierComponent = Context->ModifierComponent.Get();
165     Если (!ModifierComponent || !Context->bNeedToReinitialize)
168       Возвращает true
172     Объявляет — MeshPartition::Utils::FGatherNewVertexDataFromPointDataInputParams GatherParams;
174     Записывает в GatherParams.PointInputs значение Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel)
175     Если (GatherParams.PointInputs.IsEmpty())
177       Возвращает true
180     Если (Settings->bSourcePositionIsAttribute)
182       Записывает в GatherParams.SourcePositionsAttribute значение Settings->SourcePositionsAttribute
184     Записывает в GatherParams.ChannelsIn значение Settings->Channels
186     Записывает в GatherParams.ContextForLogging значение Context
189     Объявляет — TArray<FVector3d> SourcePositions;
190     Объявляет — TOptional<TArray<FVector3d>> DestinationPositions;
191     Объявляет — TArray<FVector3d>* DestPositionsPtr = nullptr;
192     Если (Settings->bWritePositions && // Either source or destination should be an attribute, otherwise there is no point in // writing because we would be using the exact same values for both. (Settings->bDestinationPositionIsAttribute || Settings->bSourcePositionIsAttribute))
197       Записывает в DestPositionsPtr значение &DestinationPositions.Emplace()
198       Если (Settings->bDestinationPositionIsAttribute)
200         Записывает в GatherParams.DestPositionsAttribute значение Settings->DestinationPositionsAttribute
203     Объявляет — TArray<TPair<FName, TArray<float>>> Weights;
204     Вызывает MeshPartition::Utils::GatherNewVertexDataFromPointData(GatherParams, SourcePositions, DestPositionsPtr, Weights)
205     Если (SourcePositions.IsEmpty())
207       Возвращает true
209     Если (DestPositionsPtr && DestPositionsPtr->Num() != SourcePositions.Num())
211       Вызывает DestinationPositions.Reset()
212       Записывает в DestPositionsPtr значение nullptr
216     Объявляет — bool bUnionWasCreated;
217     Объявляет — const UPCGSpatialData* BoundingShape = PCGSettingsHelpers::ComputeBoundingShape(Context, BoundingShapeLabel, bUnionWasCreated);
218     Если (BoundingShape)
220       Цикл — for (int32 Index = 0; Index < SourcePositions.Num(); ++Index)
222         Объявляет — FPCGPoint UnusedOutput;
223         Если (!BoundingShape->SamplePoint(FTransform(SourcePositions[Index]), // Local bounds of our sample. Note that this is not allowed to be an invalid box. FBox(FVector::ZeroVector, FVector::ZeroVector), UnusedOutput, nullptr))
228           Вызывает SourcePositions.RemoveAtSwap(Index)
230           Если (DestPositionsPtr && ensure(DestPositionsPtr->IsValidIndex(Index)))
232             Вызывает DestPositionsPtr->RemoveAtSwap(Index)
235           Перебор — for (TPair<FName, TArray<float>>& Channel : Weights)
237             Если (ensure(Channel.Value.IsValidIndex(Index)))
239               Вызывает Channel.Value.RemoveAtSwap(Index)
243           Операция — --Index
249     Объявляет — TOptional<Geometry::FAxisAlignedBox3d> ConstraintBounds;
250     Если (Settings->bConstrainToBounds && DestPositionsPtr)
252       Если (!Context->InputData.GetInputsByPin(BoundingShapeLabel).IsEmpty())
254         Записывает в ConstraintBounds значение BoundingShape->GetBounds()
256       Иначе
260         Объявляет — UPCGComponent* SourceComponent = Cast<UPCGComponent>(Context->ExecutionSource.Get());
261         Объявляет — UPCGComponent* OriginalComponent = SourceComponent ? SourceComponent->GetOriginalComponent() : nullptr;
262         Объявляет — AActor* Owner = OriginalComponent ? OriginalComponent->GetOwner() : nullptr;
263         Если (Owner)
265           Записывает в ConstraintBounds значение PCGHelpers::GetActorBounds(Owner)
269     Если (ConstraintBounds.IsSet() && DestPositionsPtr)
271       Цикл — for (int32 i = 0; i < DestPositionsPtr->Num(); ++i)
273         Записывает в (*DestPositionsPtr)[i] значение ConstraintBounds->Clamp((*DestPositionsPtr)[i])
277     Вызывает ModifierComponent->ReinitializePoints(SourcePositions, DestPositionsPtr, Weights)
279     Возвращает true
```

<a id="sym-303339"></a>

## UE::MeshPartition::UPCGWriteSettings::GetDefaultNodeName

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 29 · function

```
FName UE::MeshPartition::UPCGWriteSettings::GetDefaultNodeName() const
```

AST · строки 29–29

```
29 Возвращает FName(TEXT("MegaMeshWrite"))
```

<a id="sym-303340"></a>

## UE::MeshPartition::UPCGWriteSettings::GetDefaultNodeTitle

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 30 · function

```
FText UE::MeshPartition::UPCGWriteSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshWrite", "NodeTitle", "MeshPartition Write". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает NSLOCTEXT("PCGMegaMeshWrite", "NodeTitle", "MeshPartition Write")
```

<a id="sym-303341"></a>

## UE::MeshPartition::UPCGWriteSettings::GetNodeTooltipText

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 31 · function

```
FText UE::MeshPartition::UPCGWriteSettings::GetNodeTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMegaMeshWrite", "NodeTooltip", "Edits vertices in the mesh partition by spawning a modifier that takes vertices at specified positions and moves them. The source " "positions and destination positions are specified either by attributes or positions of the passed-in points. Can also " "optionally write weight channel values to vertices, where the channel name should match a float attribute.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
31 Возвращает NSLOCTEXT("PCGMegaMeshWrite", "NodeTooltip", "Edits vertices in the mesh partition by spawning a modifier that takes vertices at specified positions and moves them. The source " "positions and destination positions are specified either by attributes or positions of the passed-in points. Can also " "optionally write weight channel values to vertices, where the channel name should match a float attribute.")
```

<a id="sym-303342"></a>

## UE::MeshPartition::UPCGWriteSettings::GetType

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 35 · function

```
EPCGSettingsType UE::MeshPartition::UPCGWriteSettings::GetType() const
```

AST · строки 35–35

```
35 Возвращает EPCGSettingsType::Generic
```

<a id="sym-303343"></a>

## UE::MeshPartition::UPCGWriteSettings::InputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 39 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGWriteSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303333)

<a id="sym-303344"></a>

## UE::MeshPartition::UPCGWriteSettings::OutputPinProperties

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 40 · prototype

```
TArray<FPCGPinProperties> UE::MeshPartition::UPCGWriteSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303334)

<a id="sym-303345"></a>

## UE::MeshPartition::UPCGWriteSettings::CreateElement

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 41 · prototype

```
FPCGElementPtr UE::MeshPartition::UPCGWriteSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303335)

<a id="sym-303346"></a>

## UE::MeshPartition::FPCGWriteElement::CreateContext

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 108 · prototype

```
FPCGContext * UE::MeshPartition::FPCGWriteElement::CreateContext()
```

[Разбор связанной реализации](symbols-0304.md#sym-303336)

<a id="sym-303347"></a>

## UE::MeshPartition::FPCGWriteElement::PrepareDataInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 109 · prototype

```
bool UE::MeshPartition::FPCGWriteElement::PrepareDataInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303337)

<a id="sym-303348"></a>

## UE::MeshPartition::FPCGWriteElement::ExecuteInternal

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/Elements/PCGMeshPartitionWrite.h, строка 110 · prototype

```
bool UE::MeshPartition::FPCGWriteElement::ExecuteInternal(FPCGContext * Context) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303338)

<a id="sym-303349"></a>

## UE::MeshPartition::UPCGDataComponent::UPCGDataComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 8 · function

```
UE::MeshPartition::UPCGDataComponent::UPCGDataComponent()
```

AST · строки 8–12

```
10 Записывает в Mesh значение MakeShared<FMeshData>()
11 Записывает в Spatial значение MakeShared<FMeshABBTree3>()
```

<a id="sym-303350"></a>

## UE::MeshPartition::UPCGDataComponent::SetMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 14 · function

```
void UE::MeshPartition::UPCGDataComponent::SetMesh(FMeshData && InMesh)
```

AST · строки 14–21

```
16 Вызывает AsyncSpatialBuild.Wait()
18 Записывает в *Mesh значение MoveTemp(InMesh)
20 Вызывает StartSpatialAsyncBuild()
```

<a id="sym-303351"></a>

## UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 23 · function

```
void UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild()
```

AST · строки 23–33

```
25 Вызывает check(AsyncSpatialBuild.IsCompleted())
27 Записывает в AsyncSpatialBuild значение Tasks::Launch(TEXT("Build Mesh Partition PCG Data Spatial"), [this]() { TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGDataComponent::SetMesh_BuildSpatial); Spatial->SetMesh(Mesh.Get(), /* bAutoBuild */ true); })
```

<a id="sym-303352"></a>

## UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild::__anone90a209e0102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 29 · function

```
UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild::__anone90a209e0102()
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [this]
30 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGDataComponent::SetMesh_BuildSpatial)
31 Вызывает Spatial->SetMesh(Mesh.Get(), /* bAutoBuild */ true)
```

<a id="sym-303353"></a>

## UE::MeshPartition::UPCGDataComponent::Serialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 35 · function

```
void UE::MeshPartition::UPCGDataComponent::Serialize(FArchive & Ar)
```

AST · строки 35–62

```
37 Вызывает Super::Serialize(Ar)
47 Если (Ar.IsSaving())
49   Объявляет — Geometry::FDynamicMesh3 SaveMesh;
50   Вызывает Mesh->ConvertToDynamicMesh(SaveMesh)
51   Операция — Ar << SaveMesh
54 Если (Ar.IsLoading())
56   Объявляет — Geometry::FDynamicMesh3 SavedMesh;
57   Операция — Ar << SavedMesh
59   Вызывает Mesh->Clear()
60   Вызывает Mesh->AppendDynamicMesh(SavedMesh, FTransform::Identity)
```

<a id="sym-303354"></a>

## UE::MeshPartition::UPCGDataComponent::PostLoad

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 64 · function

```
void UE::MeshPartition::UPCGDataComponent::PostLoad()
```

AST · строки 64–69

```
66 Вызывает Super::PostLoad()
68 Вызывает StartSpatialAsyncBuild()
```

<a id="sym-303355"></a>

## UE::MeshPartition::UPCGDataComponent::OnUnregister

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 71 · function

```
void UE::MeshPartition::UPCGDataComponent::OnUnregister()
```

AST · строки 71–76

```
73 Вызывает AsyncSpatialBuild.Wait()
75 Вызывает Super::OnUnregister()
```

<a id="sym-303356"></a>

## UE::MeshPartition::UPCGDataComponent::GetSpatial

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGDataComponent.cpp, строка 78 · function

```
TSharedPtr<FMeshABBTree3> UE::MeshPartition::UPCGDataComponent::GetSpatial()
```

AST · строки 78–83

```
80 Вызывает AsyncSpatialBuild.Wait()
82 Возвращает Spatial
```

<a id="sym-303357"></a>

## UE::MeshPartition::MegaMeshPCGUtilsLocals::UpdateAffectedMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 32 · function

```
void UE::MeshPartition::MegaMeshPCGUtilsLocals::UpdateAffectedMesh(MeshPartition::UModifierComponent & ModifierComponent,AMeshPartition * NewActor)
```

AST · строки 32–48

```
34 Если (ModifierComponent.GetAffectedMeshPartition() == NewActor)
36   Завершает вызов без значения
38 Объявляет — UMeshPartitionEditorComponent* PreviousMegaMesh = ModifierComponent.GetMeshPartitionEditorComponent();
39 Вызывает ModifierComponent.SetAffectedMeshPartition(NewActor)
40 Если (PreviousMegaMesh)
42   Вызывает PreviousMegaMesh->OnModifierAssigned()
44 Если (UMeshPartitionEditorComponent* CurrentMegaMesh = ModifierComponent.GetMeshPartitionEditorComponent())
46   Вызывает CurrentMegaMesh->OnModifierAssigned()
```

<a id="sym-303358"></a>

## UE::MeshPartition::UPCGManagedModifierResource::Initialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 53 · function

```
void UE::MeshPartition::UPCGManagedModifierResource::Initialize(MeshPartition::UModifierComponent * InComponent,FPCGCrc InSettingsCrc)
```

AST · строки 53–58

```
55 Записывает в GeneratedComponent значение InComponent
56 Записывает в SettingsCrc значение InSettingsCrc
57 Записывает в bSupportsComponentReset значение Cast<ICodeReusableModifier>(InComponent) != nullptr
```

<a id="sym-303359"></a>

## UE::MeshPartition::UPCGManagedModifierResource::Release

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 63 · function

```
bool UE::MeshPartition::UPCGManagedModifierResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 63–76

```
65 Объявляет — bool bWillBeDeleted = Super::Release(bHardRelease, OutActorsToDelete);
67 Ветка препроцессора — #if WITH_EDITOR
68   Объявляет — ICodeReusableModifier* ReusableModifier = GetComponent<ICodeReusableModifier>();
69   Если (!bWillBeDeleted && !bHardRelease && ReusableModifier)
71     Вызывает ReusableModifier->SetDisabledByCode(true)
75 Возвращает bWillBeDeleted
```

<a id="sym-303360"></a>

## UE::MeshPartition::UPCGManagedModifierResource::MarkAsUsed

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 80 · function

```
void UE::MeshPartition::UPCGManagedModifierResource::MarkAsUsed()
```

AST · строки 80–91

```
82 Вызывает Super::MarkAsUsed()
84 Ветка препроцессора — #if WITH_EDITOR
85   Объявляет — ICodeReusableModifier* ReusableModifier = GetComponent<ICodeReusableModifier>();
86   Если (ensure(ReusableModifier))
88     Вызывает ReusableModifier->SetDisabledByCode(false)
```

<a id="sym-303361"></a>

## UE::MeshPartition::UPCGManagedModifierResource::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 95 · function

```
void UE::MeshPartition::UPCGManagedModifierResource::MarkAsReused()
```

AST · строки 95–106

```
97 Вызывает Super::MarkAsReused()
99 Ветка препроцессора — #if WITH_EDITOR
100   Объявляет — ICodeReusableModifier* ReusableModifier = GetComponent<ICodeReusableModifier>();
101   Если (ensure(ReusableModifier))
103     Вызывает ReusableModifier->SetDisabledByCode(false)
```

<a id="sym-303362"></a>

## UE::MeshPartition::UPCGManagedModifierResource::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 110 · function

```
bool UE::MeshPartition::UPCGManagedModifierResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 110–130

```
114 Если (Super::ReleaseIfUnused(OutActorsToDelete))
116   Возвращает true
119 Ветка препроцессора — #if WITH_EDITOR
120   Объявляет — MeshPartition::UModifierComponent* Modifier = GetComponent<MeshPartition::UModifierComponent>();
121   Объявляет — ICodeReusableModifier* ReusableModifier = Cast<ICodeReusableModifier>(Modifier);
122   Если (!Modifier || (ReusableModifier && !ReusableModifier->IsUsed()))
124     Вызывает Release(true, OutActorsToDelete)
125     Возвращает true
129 Возвращает false
```

<a id="sym-303363"></a>

## UE::MeshPartition::UPCGManagedModifierResource::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 133 · function

```
void UE::MeshPartition::UPCGManagedModifierResource::ResetComponent()
```

AST · строки 133–141

```
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (ICodeReusableModifier* ReusableModifier = GetComponent<ICodeReusableModifier>())
138     Вызывает ReusableModifier->ResetForReuse()
```

<a id="sym-303364"></a>

## UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 144 · function

```
MeshPartition::UModifierComponent * UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier(TSubclassOf<MeshPartition::UModifierComponent> ModifierClassIn,FGetPCGManagedMegaMeshModifierParams & InParams,bool & bOutModifierWasReset)
```

AST · строки 144–276

```
147 Объявляет — using namespace MegaMeshPCGUtilsLocals;
149 Объявляет — UClass* ModifierClass = ModifierClassIn.Get();
150 Если (!InParams.Element || !InParams.PCGContext || !ModifierClass)
152   Возвращает nullptr
155 Объявляет — AActor* PCGActor = InParams.PCGContext->GetTypedExecutionTarget<AActor>();
156 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InParams.PCGContext->ExecutionSource.Get());
157 Объявляет — const UPCGSettings* Settings = InParams.PCGContext->GetInputSettings<UPCGSettings>();
158 Если (!ensure(PCGActor && PCGComponent && Settings))
160   Возвращает nullptr
165 Если (!InParams.PCGContext->DependenciesCrc.IsValid())
167   Вызывает InParams.Element->GetDependenciesCrc(FPCGGetDependenciesCrcParams(&InParams.PCGContext->InputData, Settings, InParams.PCGContext->ExecutionSource.Get()), InParams.PCGContext->DependenciesCrc)
171 Объявляет — FPCGCrc SettingsCrc = Settings->GetSettingsCrc();
172 Вызывает ensure(SettingsCrc.IsValid())
174 Объявляет — MeshPartition::UPCGManagedModifierResource* ResourceToUse = nullptr;
175 Объявляет — MeshPartition::UModifierComponent* ModifierComponent = nullptr;
176 Записывает в bOutModifierWasReset значение true
182 Если (ModifierClass->ImplementsInterface(UCodeReusableModifier::StaticClass()))
185   Вызывает PCGComponent->ForEachManagedResource([&ResourceToUse, &ModifierComponent, ModifierClass, PCGActor, SettingsCrc](UPCGManagedResource* InResource) { // Early out if already found a match if (ResourceToUse) { return; } MeshPartition::UPCGManagedModifierResource* CastResource = Cast<MeshPartition::UPCGManagedModifierResource>(InResource); if (!CastResource // Wrong type, or... || !CastResource->CanBeUsed() || CastResource->GetSettingsCrc() != SettingsCrc) // Not unique to this node setup { return; } MeshPartition::UModifierComponent* ManagedModifier = CastResource->GetComponent<MeshPartition::UModifierComponent>(); // Do some sanity checks on the managed component if (!ensure(IsValid(ManagedModifier) && ManagedModifier->GetOwner() == PCGActor && ManagedModifier->Implements<UCodeReusableModifier>())) { return; } // Make sure that the managed component is of the type we want, in case the node requests two different types if (!ManagedModifier->IsA(ModifierClass)) { return; } ResourceToUse = CastResource; ModifierComponent = ManagedModifier; })
222 Если (ModifierComponent)
225   Если (!ResourceToUse->GetCrc().IsValid() || ResourceToUse->GetCrc() != InParams.PCGContext->DependenciesCrc)
229     Вызывает ResourceToUse->MarkAsUsed()
231   Иначе
234     Вызывает ResourceToUse->MarkAsReused()
235     Записывает в bOutModifierWasReset значение false
238 Иначе
241   Вызывает PCGActor->Modify(!PCGComponent->IsInPreviewMode())
242   Объявляет — const EObjectFlags ObjectFlags = (PCGComponent->IsInPreviewMode() ? RF_Transient : RF_NoFlags);
243   Записывает в ModifierComponent значение NewObject<MeshPartition::UModifierComponent>(PCGActor, ModifierClass, MakeUniqueObjectName(PCGActor, ModifierClass))
245   Вызывает ModifierComponent->RegisterComponent()
246   Вызывает PCGActor->AddInstanceComponent(ModifierComponent)
247   Вызывает ModifierComponent->ComponentTags.Add(PCGComponent->GetFName())
248   Вызывает ModifierComponent->ComponentTags.Add(PCGHelpers::DefaultPCGTag)
249   Вызывает ModifierComponent->AttachToComponent(PCGActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false))
252   Записывает в ResourceToUse значение NewObject<MeshPartition::UPCGManagedModifierResource>(PCGComponent)
253   Вызывает ResourceToUse->Initialize(ModifierComponent, Settings->GetSettingsCrc())
254   Вызывает PCGComponent->AddToManagedResources(ResourceToUse)
257 Если (!ensure(ModifierComponent && ResourceToUse))
259   Возвращает nullptr
262 Вызывает ResourceToUse->SetCrc(InParams.PCGContext->DependenciesCrc)
265 Если (InParams.Layer.IsSet() && ModifierComponent->GetType() != *InParams.Layer)
267   Вызывает ModifierComponent->SetType(*InParams.Layer)
269 Если (InParams.Priority.IsSet() && ModifierComponent->GetPriority() != *InParams.Priority)
271   Вызывает ModifierComponent->SetPriority(*InParams.Priority)
273 Вызывает UpdateAffectedMesh(*ModifierComponent, InParams.MegaMesh)
275 Возвращает ModifierComponent
```

<a id="sym-303365"></a>

## UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier::__anon4ba534220102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 186 · function

```
UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier::__anon4ba534220102(UPCGManagedResource* InResource)
```

Лямбда AST · строки 186–219

```
185 Захват лямбды — [&ResourceToUse, &ModifierComponent, ModifierClass, PCGActor, SettingsCrc]
188 Если (ResourceToUse)
190   Завершает вызов без значения
193 Объявляет — MeshPartition::UPCGManagedModifierResource* CastResource = Cast<MeshPartition::UPCGManagedModifierResource>(InResource);
194 Если (!CastResource // Wrong type, or... || !CastResource->CanBeUsed() || CastResource->GetSettingsCrc() != SettingsCrc)
198   Завершает вызов без значения
201 Объявляет — MeshPartition::UModifierComponent* ManagedModifier = CastResource->GetComponent<MeshPartition::UModifierComponent>();
204 Если (!ensure(IsValid(ManagedModifier) && ManagedModifier->GetOwner() == PCGActor && ManagedModifier->Implements<UCodeReusableModifier>()))
208   Завершает вызов без значения
212 Если (!ManagedModifier->IsA(ModifierClass))
214   Завершает вызов без значения
217 Записывает в ResourceToUse значение CastResource
218 Записывает в ModifierComponent значение ManagedModifier
```

<a id="sym-303366"></a>

## UE::MeshPartition::Utils::GatherNewVertexDataFromPointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 278 · function

```
bool UE::MeshPartition::Utils::GatherNewVertexDataFromPointData(const FGatherNewVertexDataFromPointDataInputParams & InputParams,TArray<FVector3d> & SourcePositionsOut,TArray<FVector3d> * DestinationPositionsOut,TArray<TPair<FName,TArray<float>>> & WeightsOut)
```

AST · строки 278–481

```
284 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::Utils::GatherNewVertexDataFromPointData)
286 Вызывает SourcePositionsOut.Reset()
287 Если (DestinationPositionsOut)
289   Вызывает DestinationPositionsOut->Reset()
291 Вызывает WeightsOut.Reset()
293 Объявляет — FPCGAttributePropertyInputSelector SourcePositionsAttributeSelector;
294 Объявляет — FPCGAttributePropertyInputSelector DestPositionsAttributeSelector;
296 Объявляет — bool bSourcePostionsNeedReadingFromAttribute = InputParams.SourcePositionsAttribute.IsSet();
297 Если (bSourcePostionsNeedReadingFromAttribute)
299   Вызывает SourcePositionsAttributeSelector.Update(InputParams.SourcePositionsAttribute.GetValue())
302 Объявляет — bool bDestPositionsNeedReadingFromAttribute = InputParams.DestPositionsAttribute.IsSet() && ensureMsgf(DestinationPositionsOut, TEXT("Destination positions attribute given, but destination positions not part of output."));
304 Если (bDestPositionsNeedReadingFromAttribute)
306   Вызывает DestPositionsAttributeSelector.Update(InputParams.DestPositionsAttribute.GetValue())
311 Вызывает ensure(!DestinationPositionsOut || bSourcePostionsNeedReadingFromAttribute || bDestPositionsNeedReadingFromAttribute)
316 Объявляет — TSet<FName> SeenChannels;
317 Объявляет — TSet<FName> UnseenChannels;
319 Перебор — for (const FPCGTaggedData& Input : InputParams.PointInputs)
321   Объявляет — const UPCGBasePointData* PointData = Cast<const UPCGBasePointData>(Input.Data);
322   Если (!ensure(PointData) || PointData->GetNumPoints() == 0)
324     Переходит к следующей итерации — continue;
327   Объявляет — const TConstPCGValueRange<FTransform> TransformRange = PointData->GetConstTransformValueRange();
328   Объявляет — const UPCGMetadata* Metadata = PointData->ConstMetadata();
329   Если (!Metadata || // Already checked GetNumPoints above but just in case !ensure(TransformRange.Num() > 0))
333     Переходит к следующей итерации — continue;
336   Объявляет — int32 PointsStartIndex = SourcePositionsOut.Num();
337   Объявляет — int32 NumPoints = TransformRange.Num();
338   Объявляет — int32 NumPointsCumulative = PointsStartIndex + NumPoints;
340   Объявляет — auto AppendVectorAttributeToArray = [PointData, ContextForLogging = InputParams.ContextForLogging, NumPoints, PointsStartIndex]( const FPCGAttributePropertyInputSelector& Selector, TArray<FVector3d>& ValuesOut) -> bool { TUniquePtr<const IPCGAttributeAccessor> SourcePositionsAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(PointData, Selector); TUniquePtr<const IPCGAttributeAccessorKeys> SourcePositionsKeys = PCGAttributeAccessorHelpers::CreateConstKeys(PointData, Selector); if (!(SourcePositionsAccessor.IsValid() && SourcePositionsKeys.IsValid() && SourcePositionsKeys->GetNum() > 0)) { if (ContextForLogging) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NeedPositionProperty", "Require attribute/property '{0}'."), FText::FromName(Selector.GetName())), ContextForLogging); } return false; } FVector3d DummyVector; if (!SourcePositionsAccessor->Get<FVector3d>(DummyVector, *SourcePositionsKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)) { if (ContextForLogging) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidPositionAttribute", "Input attribute/property '{0}' " "is not compatible with a FVector3d."), FText::FromName(Selector.GetName())), ContextForLogging); } return false; } ValuesOut.SetNum(PointsStartIndex + NumPoints); bool bSuccess = SourcePositionsAccessor->GetRange(TArrayView<FVector3d>(&ValuesOut[PointsStartIndex], NumPoints), 0, *SourcePositionsKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); if (!bSuccess) { // Remove the ones we appended if we failed to initialize them ValuesOut.SetNum(PointsStartIndex); } return bSuccess; };
378   Если (bSourcePostionsNeedReadingFromAttribute)
380     Если (!AppendVectorAttributeToArray(SourcePositionsAttributeSelector, SourcePositionsOut))
382       Переходит к следующей итерации — continue;
385   Иначе
387     Вызывает SourcePositionsOut.Reserve(NumPointsCumulative)
388     Цикл — for (int32 i = 0; i < NumPoints; ++i)
390       Вызывает SourcePositionsOut.Add(TransformRange[i].GetLocation())
395   Если (DestinationPositionsOut)
397     Если (bDestPositionsNeedReadingFromAttribute)
399       Если (!AppendVectorAttributeToArray(DestPositionsAttributeSelector, *DestinationPositionsOut))
403         Вызывает DestinationPositionsOut->Append(&SourcePositionsOut[PointsStartIndex], NumPoints)
406     Иначе
408       Вызывает DestinationPositionsOut->Reserve(NumPointsCumulative)
409       Цикл — for (int32 i = 0; i < NumPoints; ++i)
411         Вызывает DestinationPositionsOut->Add(TransformRange[i].GetLocation())
417   Объявляет — FPCGAttributePropertyInputSelector Selector;
419   Объявляет — auto GetChannelValuesView = [&WeightsOut, PointsStartIndex, NumPoints, NumPointsCumulative](FName ChannelIn) { TPair<FName, TArray<float>>* ExistingEntry = WeightsOut.FindByPredicate([&ChannelIn](const TPair<FName, TArray<float>>& Candidate) { return Candidate.Key == ChannelIn; }); if (!ExistingEntry) { ExistingEntry = &WeightsOut.Emplace_GetRef(ChannelIn, TArray<float>()); } ExistingEntry->Value.Reserve(NumPointsCumulative); // Make sure we have as many previous values in the channel as we had points originally, // then make room for the new ones ExistingEntry->Value.SetNumZeroed(PointsStartIndex); ExistingEntry->Value.SetNum(NumPointsCumulative); return TArrayView<float>(&ExistingEntry->Value[PointsStartIndex], NumPoints); };
437   Перебор — for (const FName& ChannelName : InputParams.ChannelsIn)
439     Если (ChannelName.IsNone())
441       Переходит к следующей итерации — continue;
444     Вызывает Selector.Update(ChannelName.ToString())
445     Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(PointData, Selector);
446     Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(PointData, Selector);
448     Если (!(Accessor.IsValid() && Keys.IsValid() && Keys->GetNum() > 0))
450       Вызывает UnseenChannels.Add(ChannelName)
451       Переходит к следующей итерации — continue;
454     Объявляет — TArrayView<float> Values = GetChannelValuesView(ChannelName);
455     Если (!Accessor->GetRange(Values, 0, *Keys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
457       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("WeightStoredAsDouble", "Attribute/property '{0}' could not be converted to float."), FText::FromName(Selector.GetName())), InputParams.ContextForLogging)
459       Цикл — for (int32 i = 0; i < Values.Num(); ++i)
461         Записывает в Values[i] значение 0
464     Вызывает SeenChannels.Add(ChannelName)
469 Если (InputParams.ContextForLogging)
471   Объявляет — TSet<FName> ProblemChannels = SeenChannels.Intersect(UnseenChannels);
472   Перебор — for (const FName& ProblemChannel : ProblemChannels)
474     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("MismatchedAttribute", "Attribute/property '{0}' was present on some PointInputs but not all, " "which will result in a default value being set on some points."), FText::FromName(ProblemChannel)), InputParams.ContextForLogging)
480 Возвращает !SourcePositionsOut.IsEmpty()
```

<a id="sym-303367"></a>

## UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220202

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 342 · function

```
bool UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220202( const FPCGAttributePropertyInputSelector& Selector, TArray<FVector3d>& ValuesOut)
```

Лямбда AST · строки 342–375

```
340 Захват лямбды — [PointData, ContextForLogging = InputParams.ContextForLogging, NumPoints, PointsStartIndex]
343 Объявляет — TUniquePtr<const IPCGAttributeAccessor> SourcePositionsAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(PointData, Selector);
344 Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> SourcePositionsKeys = PCGAttributeAccessorHelpers::CreateConstKeys(PointData, Selector);
345 Если (!(SourcePositionsAccessor.IsValid() && SourcePositionsKeys.IsValid() && SourcePositionsKeys->GetNum() > 0))
347   Если (ContextForLogging)
349     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NeedPositionProperty", "Require attribute/property '{0}'."), FText::FromName(Selector.GetName())), ContextForLogging)
352   Возвращает false
355 Объявляет — FVector3d DummyVector;
356 Если (!SourcePositionsAccessor->Get<FVector3d>(DummyVector, *SourcePositionsKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
358   Если (ContextForLogging)
360     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidPositionAttribute", "Input attribute/property '{0}' " "is not compatible with a FVector3d."), FText::FromName(Selector.GetName())), ContextForLogging)
363   Возвращает false
366 Вызывает ValuesOut.SetNum(PointsStartIndex + NumPoints)
367 Объявляет — bool bSuccess = SourcePositionsAccessor->GetRange(TArrayView<FVector3d>(&ValuesOut[PointsStartIndex], NumPoints), 0, *SourcePositionsKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible);
369 Если (!bSuccess)
372   Вызывает ValuesOut.SetNum(PointsStartIndex)
374 Возвращает bSuccess
```

<a id="sym-303368"></a>

## UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220302

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 420 · function

```
UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220302(FName ChannelIn)
```

Лямбда AST · строки 420–435

```
419 Захват лямбды — [&WeightsOut, PointsStartIndex, NumPoints, NumPointsCumulative]
421 Объявляет — TPair<FName, TArray<float>>* ExistingEntry = WeightsOut.FindByPredicate([&ChannelIn](const TPair<FName, TArray<float>>& Candidate) { return Candidate.Key == ChannelIn; });
423 Если (!ExistingEntry)
425   Записывает в ExistingEntry значение &WeightsOut.Emplace_GetRef(ChannelIn, TArray<float>())
427 Вызывает ExistingEntry->Value.Reserve(NumPointsCumulative)
431 Вызывает ExistingEntry->Value.SetNumZeroed(PointsStartIndex)
432 Вызывает ExistingEntry->Value.SetNum(NumPointsCumulative)
434 Возвращает TArrayView<float>(&ExistingEntry->Value[PointsStartIndex], NumPoints)
```

<a id="sym-303369"></a>

## UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220302::__anon4ba534220402

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 422 · function

```
UE::MeshPartition::Utils::GatherNewVertexDataFromPointData::__anon4ba534220302::__anon4ba534220402(const TPair<FName, TArray<float>>& Candidate)
```

Лямбда AST · строки 422–422

```
421 Захват лямбды — [&ChannelIn]
422 Возвращает Candidate.Key == ChannelIn
```

<a id="sym-303370"></a>

## UE::MeshPartition::Utils::FindClosestMegaMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.cpp, строка 483 · function

```
AMeshPartition * UE::MeshPartition::Utils::FindClosestMegaMesh(const IPCGGraphExecutionSource & ExecutionSource)
```

AST · строки 483–522

```
485 Объявляет — const IPCGGraphExecutionState& ExecutionState = ExecutionSource.GetExecutionState();
486 Объявляет — FBox ExecutionSourceBounds = ExecutionState.GetBounds();
487 Если (!ExecutionSourceBounds.IsValid)
489   Возвращает nullptr
492 Объявляет — UWorld* World = ExecutionState.GetWorld();
493 Если (!World)
495   Возвращает nullptr
498 Объявляет — double ClosestSquaredDistance = TNumericLimits<double>::Max();
499 Объявляет — AMeshPartition* ClosestMegaMesh = nullptr;
500 Цикл — for (TActorIterator<AActor> It(World, AMeshPartition::StaticClass()); It; ++It)
502   Объявляет — AMeshPartition* MegaMesh = Cast<AMeshPartition>(*It);
503   Если (!MegaMesh)
505     Переходит к следующей итерации — continue;
508   Объявляет — const FBox Bounds = MegaMesh->GetComponentsBoundingBox(/*bOnlyCollidingComponents*/ false, /*bIncludeFromChildActors*/ true);
509   Если (Bounds.Intersect(ExecutionSourceBounds))
511     Возвращает MegaMesh
513   Объявляет — double SquaredDistance = Bounds.ComputeSquaredDistanceToBox(ExecutionSourceBounds);
514   Если (SquaredDistance < ClosestSquaredDistance)
516     Записывает в ClosestSquaredDistance значение SquaredDistance
517     Записывает в ClosestMegaMesh значение MegaMesh
521 Возвращает ClosestMegaMesh
```

<a id="sym-303371"></a>

## UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 48 · function

```
ModifierClass * UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier(FGetPCGManagedMegaMeshModifierParams & InParams,bool & bOutModifierWasReset)
```

AST · строки 48–51

```
50 Возвращает Cast<ModifierClass>(GetPCGManagedMegaMeshModifier(ModifierClass::StaticClass(), InParams, bOutModifierWasReset))
```

<a id="sym-303372"></a>

## UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 52 · prototype

```
MeshPartition::UModifierComponent * UE::MeshPartition::Utils::GetPCGManagedMegaMeshModifier(TSubclassOf<MeshPartition::UModifierComponent> ModifierClass,FGetPCGManagedMegaMeshModifierParams & InParams,bool & bOutModifierWasReset)
```

[Разбор связанной реализации](symbols-0304.md#sym-303364)

<a id="sym-303373"></a>

## UE::MeshPartition::Utils::GatherNewVertexDataFromPointData

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 66 · prototype

```
bool UE::MeshPartition::Utils::GatherNewVertexDataFromPointData(const FGatherNewVertexDataFromPointDataInputParams & InputParams,TArray<FVector3d> & SourcePositionsOut,TArray<FVector3d> * DestinationPositionsOut,TArray<TPair<FName,TArray<float>>> & WeightsOut)
```

[Разбор связанной реализации](symbols-0304.md#sym-303366)

Комментарий исходника

```
Given pcg data that represents source and destination vertex positions and weights, unpack this data.
```

<a id="sym-303374"></a>

## UE::MeshPartition::Utils::FindClosestMegaMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 76 · prototype

```
AMeshPartition * UE::MeshPartition::Utils::FindClosestMegaMesh(const IPCGGraphExecutionSource & ExecutionSource)
```

[Разбор связанной реализации](symbols-0304.md#sym-303370)

Комментарий исходника

```
Find MegaMesh whose bounds are closest to the execution source's bounds, or the first one
 whose bounds intersect the execution source bounds.
```

<a id="sym-303375"></a>

## UE::MeshPartition::UPCGManagedModifierResource::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 95 · function

```
ModifierComponentType * UE::MeshPartition::UPCGManagedModifierResource::GetComponent() const
```

AST · строки 95–98

```
97 Возвращает Cast<ModifierComponentType>(GeneratedComponent.Get())
```

<a id="sym-303376"></a>

## UE::MeshPartition::UPCGManagedModifierResource::Initialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 102 · prototype

```
void UE::MeshPartition::UPCGManagedModifierResource::Initialize(MeshPartition::UModifierComponent * InComponent,FPCGCrc SettingsCrc)
```

[Разбор связанной реализации](symbols-0304.md#sym-303358)

<a id="sym-303377"></a>

## UE::MeshPartition::UPCGManagedModifierResource::GetSettingsCrc

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 104 · function

```
FPCGCrc UE::MeshPartition::UPCGManagedModifierResource::GetSettingsCrc() const
```

AST · строки 104–104

```
104 Возвращает SettingsCrc
```

<a id="sym-303378"></a>

## UE::MeshPartition::UPCGManagedModifierResource::SupportsComponentReset

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 107 · function

```
bool UE::MeshPartition::UPCGManagedModifierResource::SupportsComponentReset() const
```

AST · строки 107–107

```
107 Возвращает bSupportsComponentReset
```

<a id="sym-303379"></a>

## UE::MeshPartition::UPCGManagedModifierResource::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 108 · prototype

```
void UE::MeshPartition::UPCGManagedModifierResource::ResetComponent()
```

[Разбор связанной реализации](symbols-0304.md#sym-303363)

<a id="sym-303380"></a>

## UE::MeshPartition::UPCGManagedModifierResource::Release

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 111 · prototype

```
bool UE::MeshPartition::UPCGManagedModifierResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0304.md#sym-303359)

Комментарий исходника

```
UPCGManagedResource
```

<a id="sym-303381"></a>

## UE::MeshPartition::UPCGManagedModifierResource::MarkAsUsed

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 112 · prototype

```
void UE::MeshPartition::UPCGManagedModifierResource::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0304.md#sym-303360)

<a id="sym-303382"></a>

## UE::MeshPartition::UPCGManagedModifierResource::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 113 · prototype

```
void UE::MeshPartition::UPCGManagedModifierResource::MarkAsReused()
```

[Разбор связанной реализации](symbols-0304.md#sym-303361)

<a id="sym-303383"></a>

## UE::MeshPartition::UPCGManagedModifierResource::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/MeshPartitionPCGUtils.h, строка 114 · prototype

```
bool UE::MeshPartition::UPCGManagedModifierResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0304.md#sym-303362)

<a id="sym-303384"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::Release

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 15 · function

```
bool UE::MeshPartition::UPCGManagedInstancedProjectionModifier::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 15–23

```
17 Объявляет — bool bWillBeDeleted = Super::Release(bHardRelease, OutActorsToDelete);
18 Если (!bWillBeDeleted && !bHardRelease && GetComponent())
20   Вызывает GetComponent()->SetDisabledByCode(true)
22 Возвращает bWillBeDeleted
```

<a id="sym-303385"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsUsed

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 27 · function

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsUsed()
```

AST · строки 27–35

```
29 Вызывает Super::MarkAsUsed()
31 Если (ensure(GetComponent()))
33   Вызывает GetComponent()->SetDisabledByCode(false)
```

<a id="sym-303386"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 39 · function

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsReused()
```

AST · строки 39–47

```
41 Вызывает Super::MarkAsReused()
43 Если (ensure(GetComponent()))
45   Вызывает GetComponent()->SetDisabledByCode(false)
```

<a id="sym-303387"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 51 · function

```
bool UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 51–67

```
55 Если (Super::ReleaseIfUnused(OutActorsToDelete) || !GetComponent())
57   Возвращает true
60 Если (GetComponent()->NumInstances() == 0)
62   Вызывает Release(true, OutActorsToDelete)
63   Возвращает true
66 Возвращает false
```

<a id="sym-303388"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 70 · function

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ResetComponent()
```

AST · строки 70–77

```
72 Если (MeshPartition::UInstancedProjectionModifier* PatchModifier = GetComponent())
74   Вызывает PatchModifier->ClearInstances()
75   Вызывает PatchModifier->OnChanged(PatchModifier->ComputeBounds(), EChangeType::StateChange)
```

<a id="sym-303389"></a>

## UE::MeshPartition::MeshPartition::UPCGManagedInstancedProjectionModifier::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 79 · function

```
UInstancedProjectionModifier * UE::MeshPartition::MeshPartition::UPCGManagedInstancedProjectionModifier::GetComponent() const
```

Границы Ctags · строки 79–83

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGManagedInstancedProjectionModifier::GetComponent)
82 Возвращает Cast<MeshPartition::UInstancedProjectionModifier>(GeneratedComponent.Get())
```

<a id="sym-303390"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.cpp, строка 85 · function

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetComponent(MeshPartition::UInstancedProjectionModifier * InComponent)
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-303391"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SupportsComponentReset

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 28 · function

```
bool UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-303392"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 29 · prototype

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ResetComponent()
```

[Разбор связанной реализации](symbols-0304.md#sym-303388)

<a id="sym-303393"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::Release

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 32 · prototype

```
bool UE::MeshPartition::UPCGManagedInstancedProjectionModifier::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0304.md#sym-303384)

Комментарий исходника

```
UPCGManagedResource
```

<a id="sym-303394"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsUsed

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 33 · prototype

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsUsed()
```

[Разбор связанной реализации](symbols-0304.md#sym-303385)

<a id="sym-303395"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 34 · prototype

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::MarkAsReused()
```

[Разбор связанной реализации](symbols-0304.md#sym-303386)

<a id="sym-303396"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 35 · prototype

```
bool UE::MeshPartition::UPCGManagedInstancedProjectionModifier::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

[Разбор связанной реализации](symbols-0304.md#sym-303387)

<a id="sym-303397"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 37 · prototype

```
MeshPartition::UInstancedProjectionModifier * UE::MeshPartition::UPCGManagedInstancedProjectionModifier::GetComponent() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-0304.md#sym-303384) · [строка 33](symbols-0304.md#sym-303385) · [строка 45](symbols-0304.md#sym-303386)

<a id="sym-303398"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 38 · prototype

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetComponent(MeshPartition::UInstancedProjectionModifier * InComponent)
```

[Разбор связанной реализации](symbols-0304.md#sym-303390)

<a id="sym-303399"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::GetSettingsUID

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 40 · function

```
uint64 UE::MeshPartition::UPCGManagedInstancedProjectionModifier::GetSettingsUID() const
```

AST · строки 40–40

```
40 Возвращает SettingsUID
```

<a id="sym-303400"></a>

## UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetSettingsUID

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionInstancedProjectionModifier.h, строка 41 · function

```
void UE::MeshPartition::UPCGManagedInstancedProjectionModifier::SetSettingsUID(uint64 InSettingsUID)
```

Выполняет присваивание SettingsUID из InSettingsUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в SettingsUID значение InSettingsUID
```

<a id="sym-303401"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 13 · function

```
UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor(const MeshPartition::FPCGPatchInstanceModifierSpawnerParams & InParams)
```

AST · строки 13–22

```
15 Записывает в Radius значение InParams.Radius
16 Записывает в Falloff значение InParams.Falloff
17 Записывает в Priority значение InParams.Priority
18 Записывает в Type значение InParams.Type
19 Записывает в MaxZDistance значение InParams.MaxZDistance
20 Записывает в bWriteToWeightChannel значение InParams.bWriteToWeightChannel
21 Записывает в WeightChannelName значение InParams.WeightChannelName
```

<a id="sym-303402"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::operator ==

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 24 · function

```
bool UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::operator ==(const MeshPartition::FPCGPatchInstanceModifierDescriptor & InOther) const
```

AST · строки 24–33

```
26 Возвращает Radius == InOther.Radius && Falloff == InOther.Falloff && Priority == InOther.Priority && Type == InOther.Type && MaxZDistance == InOther.MaxZDistance && bWriteToWeightChannel == InOther.bWriteToWeightChannel && WeightChannelName == InOther.WeightChannelName
```

<a id="sym-303403"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 36 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 36–45

```
38 Если (MeshPartition::UInstancedPatchModifier* PatchModifier = GetComponent())
40   Вызывает PatchModifier->ClearInstances()
41   Вызывает PatchModifier->OnChanged(PatchModifier->ComputeBounds(), UE::MeshPartition::EChangeType::StateChange)
44 Вызывает Super::ForgetComponent()
```

<a id="sym-303404"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 47 · function

```
bool UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 47–63

```
49 Если (Super::ReleaseIfUnused(OutActorsToDelete) || !GetComponent())
51   Возвращает true
53 Иначе
53   Если (GetComponent()->NumInstances() == 0)
55     Вызывает GeneratedComponent->DestroyComponent()
56     Вызывает ForgetComponent()
57     Возвращает true
59   Иначе
61     Возвращает false
```

<a id="sym-303405"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 65 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 65–72

```
67 Если (MeshPartition::UInstancedPatchModifier* PatchModifier = GetComponent())
69   Вызывает PatchModifier->ClearInstances()
70   Вызывает PatchModifier->OnChanged(PatchModifier->ComputeBounds(), UE::MeshPartition::EChangeType::StateChange)
```

<a id="sym-303406"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 74 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 74–83

```
76 Вызывает Super::MarkAsReused()
78 Если (MeshPartition::UInstancedPatchModifier* PatchModifier = GetComponent())
81   Вызывает PatchModifier->ClearInstances()
```

<a id="sym-303407"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 85 · function

```
UInstancedPatchModifier * UE::MeshPartition::UPCGManagedPatchModifier::GetComponent() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

AST · строки 85–89

```
87 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGManagedPatchModifier::GetComponent)
88 Возвращает Cast<MeshPartition::UInstancedPatchModifier>(GeneratedComponent.Get())
```

<a id="sym-303408"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 91 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::SetComponent(MeshPartition::UInstancedPatchModifier * InComponent)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-303409"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 99 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Передаёт управление Super::ForgetComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает Super::ForgetComponent()
```

<a id="sym-303410"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 104 · function

```
bool UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Возвращает результат Super::ReleaseIfUnused с аргументами OutActorsToDelete. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Super::ReleaseIfUnused(OutActorsToDelete)
```

<a id="sym-303411"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 109 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

AST · строки 109–111

```
110 Пустое тело функции.
```

<a id="sym-303412"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 113 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Передаёт управление Super::MarkAsReused без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает Super::MarkAsReused()
```

<a id="sym-303413"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 118 · function

```
UInstancedPatchModifier * UE::MeshPartition::UPCGManagedPatchModifier::GetComponent() const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–121

```
120 Возвращает nullptr
```

<a id="sym-303414"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.cpp, строка 123 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::SetComponent(MeshPartition::UInstancedPatchModifier * InComponent)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR → #else
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-303415"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 19 · prototype

```
UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303416"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 20 · prototype

```
UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::FPCGPatchInstanceModifierDescriptor(const FPCGPatchInstanceModifierSpawnerParams & InParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-303417"></a>

## UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::operator ==

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 43 · prototype

```
bool UE::MeshPartition::FPCGPatchInstanceModifierDescriptor::operator ==(const FPCGPatchInstanceModifierDescriptor & InOther) const
```

Реализация для этой записи пока не установлена.

<a id="sym-303418"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 52 · prototype

```
bool UE::MeshPartition::UPCGManagedPatchModifier::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303404) · [вариант 2](symbols-0304.md#sym-303410)

Комментарий исходника

```
~Begin UPCGManagedResource interface
```

<a id="sym-303419"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 56 · prototype

```
void UE::MeshPartition::UPCGManagedPatchModifier::ResetComponent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303405) · [вариант 2](symbols-0304.md#sym-303411)

Комментарий исходника

```
~Begin UPCGManagedComponents interface
```

<a id="sym-303420"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SupportsComponentReset

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 57 · function

```
bool UE::MeshPartition::UPCGManagedPatchModifier::SupportsComponentReset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-303421"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 58 · prototype

```
void UE::MeshPartition::UPCGManagedPatchModifier::MarkAsReused()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303406) · [вариант 2](symbols-0304.md#sym-303412)

<a id="sym-303422"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 59 · prototype

```
void UE::MeshPartition::UPCGManagedPatchModifier::ForgetComponent()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303403) · [вариант 2](symbols-0304.md#sym-303409)

Употребления имени в той же области · [строка 56](symbols-0304.md#sym-303404)

<a id="sym-303423"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::GetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 62 · prototype

```
MeshPartition::UInstancedPatchModifier * UE::MeshPartition::UPCGManagedPatchModifier::GetComponent() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303407) · [вариант 2](symbols-0304.md#sym-303413)

<a id="sym-303424"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SetComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 63 · prototype

```
void UE::MeshPartition::UPCGManagedPatchModifier::SetComponent(MeshPartition::UInstancedPatchModifier * InComponent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0304.md#sym-303408) · [вариант 2](symbols-0304.md#sym-303414)

<a id="sym-303425"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SetDescriptorFromParams

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 65 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::SetDescriptorFromParams(const MeshPartition::FPCGPatchInstanceModifierSpawnerParams & InParams)
```

AST · строки 65–65

```
65 Записывает в Descriptor значение MeshPartition::FPCGPatchInstanceModifierDescriptor(InParams)
```

<a id="sym-303426"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::GetDescriptor

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 66 · function

```
const MeshPartition::FPCGPatchInstanceModifierDescriptor & UE::MeshPartition::UPCGManagedPatchModifier::GetDescriptor()
```

Границы Ctags · строки 66–66

```
66 Возвращает Descriptor
```

<a id="sym-303427"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::GetSettingsUID

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 68 · function

```
uint64 UE::MeshPartition::UPCGManagedPatchModifier::GetSettingsUID() const
```

AST · строки 68–68

```
68 Возвращает SettingsUID
```

<a id="sym-303428"></a>

## UE::MeshPartition::UPCGManagedPatchModifier::SetSettingsUID

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGManagedMeshPartitionPatchModifier.h, строка 69 · function

```
void UE::MeshPartition::UPCGManagedPatchModifier::SetSettingsUID(uint64 InSettingsUID)
```

Выполняет присваивание SettingsUID из InSettingsUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в SettingsUID значение InSettingsUID
```

<a id="sym-303429"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGMegaMeshInterop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303430"></a>

## UE::MeshPartition::IMPLEMENT_MODULE

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 23 · prototype

```
UE::MeshPartition::IMPLEMENT_MODULE(FPCGMegaMeshInteropModule,PCGMeshPartitionInterop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303431"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::StartupModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 32 · function

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::StartupModule()
```

AST · строки 32–37

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPCGMegaMeshInteropModule::OnPostEngineInit)
```

<a id="sym-303432"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::ShutdownModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 39 · function

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::ShutdownModule()
```

AST · строки 39–49

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (UMeshPartitionEditorSubsystem* EditorSubsystem = UMeshPartitionEditorSubsystem::Get())
44     Вызывает EditorSubsystem->OnMegaMeshChanged().RemoveAll(this)
47   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-303433"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::OnPostEngineInit

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 53 · function

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::OnPostEngineInit()
```

AST · строки 53–59

```
55 Если (UMeshPartitionEditorSubsystem* EditorSubsystem = UMeshPartitionEditorSubsystem::Get())
57   Вызывает EditorSubsystem->OnMegaMeshChanged().AddRaw(this, &FPCGMegaMeshInteropModule::OnMegaMeshChanged)
```

<a id="sym-303434"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::OnMegaMeshChanged

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Private/PCGMeshPartitionInteropModule.cpp, строка 61 · function

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::OnMegaMeshChanged(const UE::MeshPartition::FOnChangedEventInfo & ChangedEventInfo)
```

AST · строки 61–160

```
63 Если (!CVarEnablePCGMegaMeshInteropEvents.GetValueOnAnyThread())
65   Завершает вызов без значения
68 Если (!ensure(ChangedEventInfo.ChangedEditorComponent))
70   Завершает вызов без значения
73 Объявляет — const AMeshPartition* MegaMesh = ChangedEventInfo.ChangedEditorComponent->GetOwner<AMeshPartition>();
74 Если (!ensure(MegaMesh))
76   Завершает вызов без значения
79 Объявляет — const UMeshPartitionDefinition* Definition = MegaMesh->GetMeshPartitionDefinition();
80 Если (!Definition)
82   Завершает вызов без значения
85 Объявляет — UPCGSubsystem* PCGSubsystem = UWorld::GetSubsystem<UPCGSubsystem>(MegaMesh->GetWorld());
86 Если (!PCGSubsystem)
88   Завершает вызов без значения
91 Объявляет — FPCGSelectionKey SelectionKey = FPCGSelectionKey::CreateFromPath(MegaMesh);
93 Перебор — for (const auto& [ModifierPath, ModifierChangeInfos] : ChangedEventInfo.ChangedModifiers)
95   Объявляет — const MeshPartition::UModifierComponent* Modifier = Cast<MeshPartition::UModifierComponent>(ModifierPath.ResolveObject());
96   Если (!Modifier)
98     Переходит к следующей итерации — continue;
101   Перебор — for (const MeshPartition::FModifierChangeInfo& ModifierChangeInfo : ModifierChangeInfos)
103     Если (ModifierChangeInfo.ChangeType != UE::MeshPartition::EChangeType::StateChange)
105       Переходит к следующей итерации — continue;
109     Объявляет — bool bFoundType = false;
110     Если (ModifierChangeInfo.ModifierDesc.IsBase())
112       Вызывает SelectionKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>(MeshPartition::EPCGQueryType::Base)
113       Вызывает PCGSubsystem->NotifySelectionKeyChanged(SelectionKey, Modifier, ModifierChangeInfo.ChangedBounds)
114       Записывает в bFoundType значение true
118     Перебор — for (const FName& ModifierType : Definition->GetModifierTypePriorities())
120       Объявляет — bool bFromLowerLayer = bFoundType;
121       Если (!bFoundType && ModifierType == ModifierChangeInfo.ModifierDesc.Type)
123         Записывает в bFoundType значение true
127       Если (bFoundType)
129         Вызывает SelectionKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>( MeshPartition::EPCGQueryType::Intermediate, ModifierType, ModifierChangeInfo.ModifierDesc.Priority, bFromLowerLayer)
132         Вызывает PCGSubsystem->NotifySelectionKeyChanged(SelectionKey, Modifier, ModifierChangeInfo.ChangedBounds)
137     Вызывает SelectionKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>( MeshPartition::EPCGQueryType::Intermediate, FName(), // Priority doesn't matter, but mark as previous so it matches regardless of inclusivity 0, true)
141     Вызывает PCGSubsystem->NotifySelectionKeyChanged(SelectionKey, Modifier, ModifierChangeInfo.ChangedBounds)
144     Вызывает SelectionKey.CustomKey.InitializeAs<MeshPartition::FPCGLayerSelectionKey>(MeshPartition::EPCGQueryType::Final)
145     Вызывает PCGSubsystem->NotifySelectionKeyChanged(SelectionKey, Modifier, ModifierChangeInfo.ChangedBounds)
150 Перебор — for (const auto& GlobalChange : ChangedEventInfo.ChangedBounds)
152   Если (GlobalChange.Key != EChangeType::StateChange)
154     Переходит к следующей итерации — continue;
157   Вызывает SelectionKey.CustomKey.InitializeAs<MeshPartition::FPCGGlobalSelectionKey>()
158   Вызывает PCGSubsystem->NotifySelectionKeyChanged(SelectionKey, MegaMesh, GlobalChange.Value.Array())
```

<a id="sym-303435"></a>

## UE::MeshPartition::UPCGDataComponent::UPCGDataComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 25 · prototype

```
UE::MeshPartition::UPCGDataComponent::UPCGDataComponent()
```

[Разбор связанной реализации](symbols-0304.md#sym-303349)

<a id="sym-303436"></a>

## UE::MeshPartition::UPCGDataComponent::Serialize

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 28 · prototype

```
void UE::MeshPartition::UPCGDataComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0304.md#sym-303353)

Комментарий исходника

```
UObject Implementation
```

<a id="sym-303437"></a>

## UE::MeshPartition::UPCGDataComponent::PostLoad

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 29 · prototype

```
void UE::MeshPartition::UPCGDataComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0304.md#sym-303354)

<a id="sym-303438"></a>

## UE::MeshPartition::UPCGDataComponent::OnUnregister

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 33 · prototype

```
void UE::MeshPartition::UPCGDataComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0304.md#sym-303355)

Комментарий исходника

```
UActorComponent Implementation
```

<a id="sym-303439"></a>

## UE::MeshPartition::UPCGDataComponent::GetMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 36 · function

```
TSharedPtr<const FMeshData> UE::MeshPartition::UPCGDataComponent::GetMesh() const
```

AST · строки 36–36

```
36 Возвращает Mesh
```

<a id="sym-303440"></a>

## UE::MeshPartition::UPCGDataComponent::SetMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 38 · prototype

```
void UE::MeshPartition::UPCGDataComponent::SetMesh(FMeshData && InMesh)
```

[Разбор связанной реализации](symbols-0304.md#sym-303350)

<a id="sym-303441"></a>

## UE::MeshPartition::UPCGDataComponent::GetSpatial

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 40 · prototype

```
TSharedPtr<FMeshABBTree3> UE::MeshPartition::UPCGDataComponent::GetSpatial()
```

[Разбор связанной реализации](symbols-0304.md#sym-303356)

<a id="sym-303442"></a>

## UE::MeshPartition::UPCGDataComponent::GetSpatialBuildTask

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 42 · function

```
Tasks::FTask UE::MeshPartition::UPCGDataComponent::GetSpatialBuildTask() const
```

AST · строки 42–42

```
42 Возвращает AsyncSpatialBuild
```

<a id="sym-303443"></a>

## UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/MeshPartitionPCGDataComponent.h, строка 44 · prototype

```
void UE::MeshPartition::UPCGDataComponent::StartSpatialAsyncBuild()
```

[Разбор связанной реализации](symbols-0304.md#sym-303351)

<a id="sym-303444"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/PCGMeshPartitionInteropModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGMegaMeshInterop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303445"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::StartupModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/PCGMeshPartitionInteropModule.h, строка 20 · prototype

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::StartupModule()
```

[Разбор связанной реализации](symbols-0304.md#sym-303431)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-303446"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::ShutdownModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/PCGMeshPartitionInteropModule.h, строка 25 · prototype

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0304.md#sym-303432)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-303447"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::OnPostEngineInit

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/PCGMeshPartitionInteropModule.h, строка 30 · prototype

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0304.md#sym-303433)

<a id="sym-303448"></a>

## UE::MeshPartition::FPCGMegaMeshInteropModule::OnMegaMeshChanged

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInterop/Public/PCGMeshPartitionInteropModule.h, строка 31 · prototype

```
void UE::MeshPartition::FPCGMegaMeshInteropModule::OnMegaMeshChanged(const UE::MeshPartition::FOnChangedEventInfo & ChangedEventInfo)
```

[Разбор связанной реализации](symbols-0304.md#sym-303434)

<a id="sym-303449"></a>

## UE::MeshPartition::UPCGAdapterComponent::UPCGAdapterComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/MeshPartitionPCGAdapterComponent.cpp, строка 15 · function

```
UE::MeshPartition::UPCGAdapterComponent::UPCGAdapterComponent()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-303450"></a>

## UE::MeshPartition::UPCGAdapterComponent::PostBuildSectionMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/MeshPartitionPCGAdapterComponent.cpp, строка 19 · function

```
void UE::MeshPartition::UPCGAdapterComponent::PostBuildSectionMesh(AActor * InSection,const MeshPartition::FMeshData & InBuiltMesh)
```

AST · строки 19–37

```
21 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MeshPartition::UPCGAdapterComponent::PostBuildSectionMesh)
23 Если (MeshPartition::ACompiledSection* CompiledActor = Cast<MeshPartition::ACompiledSection>(InSection))
25   Вызывает CompiledActor->Modify(true)
27   Объявляет — MeshPartition::UPCGDataComponent* DataComponent = NewObject<MeshPartition::UPCGDataComponent>(CompiledActor, MeshPartition::UPCGDataComponent::StaticClass(), TEXT("PCGDataComponent"));
29   Вызывает InSection->AddInstanceComponent(DataComponent)
30   Вызывает DataComponent->OnComponentCreated()
31   Вызывает DataComponent->RegisterComponent()
33   Объявляет — MeshPartition::FMeshData MeshData = InBuiltMesh;
35   Вызывает DataComponent->SetMesh(MoveTemp(MeshData))
```

<a id="sym-303451"></a>

## UE::MeshPartition::UPCGAdapterComponent::ComputeBounds

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/MeshPartitionPCGAdapterComponent.cpp, строка 39 · function

```
TArray<FBox> UE::MeshPartition::UPCGAdapterComponent::ComputeBounds() const
```

AST · строки 39–44

```
42 Объявляет — const FBox AdapterBounds(FVector(-HALF_WORLD_MAX), FVector(HALF_WORLD_MAX));
43 Возвращает { AdapterBounds }
```

<a id="sym-303452"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FPCGMegaMeshInteropEditorModule,PCGMeshPartitionInteropEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303453"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGMegaMeshInteropEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303454"></a>

## FPCGMegaMeshInteropEditorModule::StartupModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 20 · function

```
void FPCGMegaMeshInteropEditorModule::StartupModule()
```

AST · строки 20–27

```
22 Вызывает RegisterPinColors()
23 Вызывает RegisterDataVisualizations()
26 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FPCGMegaMeshInteropEditorModule::PreExit)
```

<a id="sym-303455"></a>

## FPCGMegaMeshInteropEditorModule::ShutdownModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 29 · function

```
void FPCGMegaMeshInteropEditorModule::ShutdownModule()
```

AST · строки 29–38

```
32 Если (!IsEngineExitRequested())
34   Вызывает PreExit()
37 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-303456"></a>

## FPCGMegaMeshInteropEditorModule::PreExit

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 40 · function

```
void FPCGMegaMeshInteropEditorModule::PreExit()
```

AST · строки 40–44

```
42 Вызывает UnregisterDataVisualizations()
43 Вызывает UnregisterPinColors()
```

<a id="sym-303457"></a>

## FPCGMegaMeshInteropEditorModule::RegisterPinColors

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 46 · function

```
void FPCGMegaMeshInteropEditorModule::RegisterPinColors()
```

AST · строки 46–53

```
48 Объявляет — FPCGDataTypeRegistry& Registry = FPCGModule::GetMutableDataTypeRegistry();
49 Вызывает Registry.RegisterPinColorFunction(UE::MeshPartition::FPCGDataTypeInfoMeshTerrainSection::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGMeshPartitionInteropEditorSettings>()->MeshTerrainSectionDataPinColor; })
```

<a id="sym-303458"></a>

## FPCGMegaMeshInteropEditorModule::RegisterPinColors::__anon62ab52260102

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 50 · function

```
FPCGMegaMeshInteropEditorModule::RegisterPinColors::__anon62ab52260102(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает GetDefault<UPCGMeshPartitionInteropEditorSettings>()->MeshTerrainSectionDataPinColor
```

<a id="sym-303459"></a>

## FPCGMegaMeshInteropEditorModule::UnregisterPinColors

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 55 · function

```
void FPCGMegaMeshInteropEditorModule::UnregisterPinColors()
```

AST · строки 55–59

```
57 Объявляет — FPCGDataTypeRegistry& Registry = FPCGModule::GetMutableDataTypeRegistry();
58 Вызывает Registry.UnregisterPinColorFunction(UE::MeshPartition::FPCGDataTypeInfoMeshTerrainSection::AsId())
```

<a id="sym-303460"></a>

## FPCGMegaMeshInteropEditorModule::RegisterDataVisualizations

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 61 · function

```
void FPCGMegaMeshInteropEditorModule::RegisterDataVisualizations()
```

AST · строки 61–65

```
63 Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
64 Вызывает DataVisRegistry.RegisterPCGDataVisualization(UE::MeshPartition::UPCGMeshTerrainSectionData::StaticClass(), MakeUnique<const FPCGMeshTerrainSectionDataVisualization>())
```

<a id="sym-303461"></a>

## FPCGMegaMeshInteropEditorModule::UnregisterDataVisualizations

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/PCGMeshPartitionInteropEditorModule.cpp, строка 67 · function

```
void FPCGMegaMeshInteropEditorModule::UnregisterDataVisualizations()
```

AST · строки 67–74

```
69 Если (FPCGModule::IsPCGModuleLoaded())
71   Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
72   Вызывает DataVisRegistry.UnregisterPCGDataVisualization(UE::MeshPartition::UPCGMeshTerrainSectionData::StaticClass())
```

<a id="sym-303462"></a>

## FPCGMeshTerrainSectionDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/Visualizations/PCGMeshTerrainSectionDataVisualization.cpp, строка 15 · function

```
FPCGTableVisualizerInfo FPCGMeshTerrainSectionDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

AST · строки 15–39

```
17 Объявляет — using namespace UE::MeshPartition;
19 Объявляет — FPCGTableVisualizerInfo Info;
20 Записывает в Info.Data значение Data
22 Объявляет — const UPCGMeshTerrainSectionData* SectionData = Cast<UPCGMeshTerrainSectionData>(Data);
23 Если (!SectionData)
25   Возвращает Info
28 Объявляет — const FSoftObjectPath SectionActorPath(SectionData->GetSectionActor());
30 Объявляет — FPCGTableVisualizerColumnInfo& ColumnInfo = Info.ColumnInfos.Emplace_GetRef();
31 Записывает в ColumnInfo.Id значение TEXT("SectionActor")
32 Записывает в ColumnInfo.Label значение LOCTEXT("SectionActorLabel", "Section Actor")
33 Записывает в ColumnInfo.Tooltip значение LOCTEXT("SectionActorTooltip", "Soft object path to the mesh terrain section actor.")
34 Записывает в ColumnInfo.CellAlignment значение EPCGTableVisualizerCellAlignment::Left
35 Записывает в ColumnInfo.Accessor значение MakeShared<FPCGConstantValueAccessor<FSoftObjectPath>>(SectionActorPath)
36 Записывает в ColumnInfo.AccessorKeys значение MakeShared<FPCGAttributeAccessorKeysSingleObjectPtr<void>>()
38 Возвращает Info
```

<a id="sym-303463"></a>

## FPCGMeshTerrainSectionDataVisualization::ExecuteDebugDisplay

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/Visualizations/PCGMeshTerrainSectionDataVisualization.h, строка 11 · function

```
void FPCGMeshTerrainSectionDataVisualization::ExecuteDebugDisplay(FPCGContext * Context,const UPCGSettingsInterface * SettingsInterface,const UPCGData * Data,AActor * TargetActor) const
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-303464"></a>

## FPCGMeshTerrainSectionDataVisualization::GetTableVisualizerInfoWithDomain

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Private/Visualizations/PCGMeshTerrainSectionDataVisualization.h, строка 12 · prototype

```
FPCGTableVisualizerInfo FPCGMeshTerrainSectionDataVisualization::GetTableVisualizerInfoWithDomain(const UPCGData * Data,const FPCGMetadataDomainID & DomainID) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303462)

<a id="sym-303465"></a>

## UE::MeshPartition::UPCGAdapterComponent::UPCGAdapterComponent

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/MeshPartitionPCGAdapterComponent.h, строка 28 · prototype

```
UE::MeshPartition::UPCGAdapterComponent::UPCGAdapterComponent()
```

[Разбор связанной реализации](symbols-0304.md#sym-303449)

<a id="sym-303466"></a>

## UE::MeshPartition::UPCGAdapterComponent::PostBuildSectionMesh

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/MeshPartitionPCGAdapterComponent.h, строка 31 · prototype

```
void UE::MeshPartition::UPCGAdapterComponent::PostBuildSectionMesh(AActor * InSection,const MeshPartition::FMeshData & InBuiltMesh)
```

[Разбор связанной реализации](symbols-0304.md#sym-303450)

Комментарий исходника

```
Begin MeshPartition::UModifierComponent Implementation
```

<a id="sym-303467"></a>

## UE::MeshPartition::UPCGAdapterComponent::ComputeBounds

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/MeshPartitionPCGAdapterComponent.h, строка 32 · prototype

```
TArray<FBox> UE::MeshPartition::UPCGAdapterComponent::ComputeBounds() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303451)

<a id="sym-303468"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCGMegaMeshInteropEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303469"></a>

## FPCGMegaMeshInteropEditorModule::StartupModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 13 · prototype

```
void FPCGMegaMeshInteropEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0304.md#sym-303454)

<a id="sym-303470"></a>

## FPCGMegaMeshInteropEditorModule::ShutdownModule

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 14 · prototype

```
void FPCGMegaMeshInteropEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0304.md#sym-303455)

<a id="sym-303471"></a>

## FPCGMegaMeshInteropEditorModule::PreExit

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 17 · prototype

```
void FPCGMegaMeshInteropEditorModule::PreExit()
```

[Разбор связанной реализации](symbols-0304.md#sym-303456)

<a id="sym-303472"></a>

## FPCGMegaMeshInteropEditorModule::RegisterPinColors

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 18 · prototype

```
void FPCGMegaMeshInteropEditorModule::RegisterPinColors()
```

[Разбор связанной реализации](symbols-0304.md#sym-303457)

<a id="sym-303473"></a>

## FPCGMegaMeshInteropEditorModule::UnregisterPinColors

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 19 · prototype

```
void FPCGMegaMeshInteropEditorModule::UnregisterPinColors()
```

[Разбор связанной реализации](symbols-0304.md#sym-303459)

<a id="sym-303474"></a>

## FPCGMegaMeshInteropEditorModule::RegisterDataVisualizations

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 21 · prototype

```
void FPCGMegaMeshInteropEditorModule::RegisterDataVisualizations()
```

[Разбор связанной реализации](symbols-0304.md#sym-303460)

<a id="sym-303475"></a>

## FPCGMegaMeshInteropEditorModule::UnregisterDataVisualizations

Plugins/Experimental/PCGMeshPartitionInterop/Source/PCGMeshPartitionInteropEditor/Public/PCGMeshPartitionInteropEditorModule.h, строка 22 · prototype

```
void FPCGMegaMeshInteropEditorModule::UnregisterDataVisualizations()
```

[Разбор связанной реализации](symbols-0304.md#sym-303461)

<a id="sym-303476"></a>

## UPSDDocument::UPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 7 · function

```
UPSDDocument::UPSDDocument()
```

AST · строки 7–12

```
9 Ветка препроцессора — #if WITH_EDITORONLY_DATA
10   Записывает в AssetImportData значение CreateEditorOnlyDefaultSubobject<UAssetImportData>(TEXT("AssetImportData"))
```

<a id="sym-303477"></a>

## UPSDDocument::GetDocumentName

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 14 · function

```
const FString & UPSDDocument::GetDocumentName() const
```

Границы Ctags · строки 14–17

```
16 Возвращает DocumentName
```

<a id="sym-303478"></a>

## UPSDDocument::GetSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 19 · function

```
const FIntPoint & UPSDDocument::GetSize() const
```

Границы Ctags · строки 19–22

```
21 Возвращает Size
```

<a id="sym-303479"></a>

## UPSDDocument::GetLayers

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 24 · function

```
const TArray<FPSDFileLayer> & UPSDDocument::GetLayers() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Layers
```

<a id="sym-303480"></a>

## UPSDDocument::WereLayersResizedOnImport

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 29 · function

```
bool UPSDDocument::WereLayersResizedOnImport() const
```

AST · строки 29–32

```
31 Возвращает bLayersResizedOnImport
```

<a id="sym-303481"></a>

## UPSDDocument::GetValidLayers

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 34 · function

```
TArray<const FPSDFileLayer * > UPSDDocument::GetValidLayers() const
```

AST · строки 34–64

```
36 Объявляет — TArray<const FPSDFileLayer*> ValidLayers;
38 Перебор — for (const FPSDFileLayer& Layer : Layers)
40   Если (!Layer.bIsSupportedLayerType || !Layer.bIsVisible)
42     Переходит к следующей итерации — continue;
45   Если (FMath::IsNearlyZero(Layer.Opacity))
47     Переходит к следующей итерации — continue;
50   Если (Layer.Bounds.Width() == 0 || Layer.Bounds.Height() == 0)
52     Переходит к следующей итерации — continue;
55   Если (Layer.Texture.IsNull())
57     Переходит к следующей итерации — continue;
60   Вызывает ValidLayers.Add(&Layer)
63 Возвращает ValidLayers
```

<a id="sym-303482"></a>

## UPSDDocument::GetTextureCount

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 66 · function

```
int32 UPSDDocument::GetTextureCount() const
```

AST · строки 66–81

```
68 Объявляет — int32 TextureCount = 0;
70 Перебор — for (const FPSDFileLayer* Layer : GetValidLayers())
72   Операция — ++TextureCount
74   Если (!Layer->Mask.IsNull())
76     Операция — ++TextureCount
80 Возвращает TextureCount
```

<a id="sym-303483"></a>

## UPSDDocument::GetAssetRegistryTags

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDDocument.cpp, строка 84 · function

```
void UPSDDocument::GetAssetRegistryTags(FAssetRegistryTagsContext InContext) const
```

AST · строки 84–96

```
86 Вызывает UObject::GetAssetRegistryTags(InContext)
88 Если (IsValid(AssetImportData))
90   Вызывает InContext.AddTag(FAssetRegistryTag( SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden ))
```

<a id="sym-303484"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDImporterModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,PSDImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303485"></a>

## APSDQuadActor::APSDQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 9 · function

```
APSDQuadActor::APSDQuadActor()
```

AST · строки 9–13

```
11 Записывает в LayerRoot значение CreateDefaultSubobject<USceneComponent>("LayerRoot")
12 Вызывает SetRootComponent(LayerRoot)
```

<a id="sym-303486"></a>

## APSDQuadActor::GetPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 15 · function

```
UPSDDocument * APSDQuadActor::GetPSDDocument() const
```

AST · строки 15–18

```
17 Возвращает PSDDocument
```

<a id="sym-303487"></a>

## APSDQuadActor::GetQuadMeshes

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 20 · function

```
TArray<APSDQuadMeshActor * > APSDQuadActor::GetQuadMeshes() const
```

AST · строки 20–34

```
22 Объявляет — TArray<APSDQuadMeshActor*> MeshList;
23 Вызывает MeshList.Reserve(MeshListWeak.Num())
25 Перебор — for (const TWeakObjectPtr<APSDQuadMeshActor>& MeshWeak : MeshListWeak)
27   Если (APSDQuadMeshActor* Mesh = MeshWeak.Get())
29     Вызывает MeshList.Add(Mesh)
33 Возвращает MeshList
```

<a id="sym-303488"></a>

## APSDQuadActor::GetLayerDepthOffset

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 36 · function

```
float APSDQuadActor::GetLayerDepthOffset() const
```

AST · строки 36–39

```
38 Возвращает LayerDepthOffset
```

<a id="sym-303489"></a>

## APSDQuadActor::SetLayerDepthOffset

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 41 · function

```
void APSDQuadActor::SetLayerDepthOffset(float InDistance)
```

AST · строки 41–51

```
43 Если (FMath::IsNearlyEqual(LayerDepthOffset, InDistance))
45   Завершает вызов без значения
48 Записывает в LayerDepthOffset значение InDistance
50 Вызывает OnLayerDepthOffsetChanged()
```

<a id="sym-303490"></a>

## APSDQuadActor::IsAdjustingForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 53 · function

```
bool APSDQuadActor::IsAdjustingForViewDistance() const
```

AST · строки 53–56

```
55 Возвращает AdjustForViewDistance > 0.0 && !FMath::IsNearlyZero(AdjustForViewDistance)
```

<a id="sym-303491"></a>

## APSDQuadActor::GetAdjustForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 58 · function

```
float APSDQuadActor::GetAdjustForViewDistance() const
```

AST · строки 58–61

```
60 Возвращает AdjustForViewDistance
```

<a id="sym-303492"></a>

## APSDQuadActor::SetAdjustForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 63 · function

```
void APSDQuadActor::SetAdjustForViewDistance(float InDistance)
```

AST · строки 63–73

```
65 Если (FMath::IsNearlyEqual(AdjustForViewDistance, InDistance))
67   Завершает вызов без значения
70 Записывает в AdjustForViewDistance значение InDistance
72 Вызывает OnAdjustForViewDistanceChanged()
```

<a id="sym-303493"></a>

## APSDQuadActor::IsSettingTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 75 · function

```
bool APSDQuadActor::IsSettingTranslucentSortPriority() const
```

Результат определяет оператор != для левого операнда BaseTranslucentSortPriority и правого операнда 0.

AST · строки 75–78

```
77 Возвращает BaseTranslucentSortPriority != 0
```

<a id="sym-303494"></a>

## APSDQuadActor::SetBaseTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 80 · function

```
void APSDQuadActor::SetBaseTranslucentSortPriority(int32 InPriority)
```

AST · строки 80–90

```
82 Если (BaseTranslucentSortPriority == InPriority)
84   Завершает вызов без значения
87 Записывает в BaseTranslucentSortPriority значение InPriority
89 Вызывает OnBaseTranslucentSortPriorityChanged()
```

<a id="sym-303495"></a>

## APSDQuadActor::GetBaseTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 92 · function

```
float APSDQuadActor::GetBaseTranslucentSortPriority() const
```

AST · строки 92–95

```
94 Возвращает BaseTranslucentSortPriority
```

<a id="sym-303496"></a>

## APSDQuadActor::PostEditChangeProperty

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 98 · function

```
void APSDQuadActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 98–114

```
100 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
102 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, LayerDepthOffset))
104   Вызывает OnLayerDepthOffsetChanged()
106 Иначе
106   Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, AdjustForViewDistance))
108     Вызывает OnAdjustForViewDistanceChanged()
110   Иначе
110     Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, BaseTranslucentSortPriority))
112       Вызывает OnBaseTranslucentSortPriorityChanged()
```

<a id="sym-303497"></a>

## APSDQuadActor::SetPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 116 · function

```
void APSDQuadActor::SetPSDDocument(UPSDDocument & InPSDDocument)
```

AST · строки 116–123

```
118 Записывает в PSDDocument значение &InPSDDocument
120 Вызывает SetActorLabel(InPSDDocument.GetDocumentName())
122 Вызывает MeshListWeak.Reset(InPSDDocument.GetLayers().Num())
```

<a id="sym-303498"></a>

## APSDQuadActor::AddQuadMesh

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 125 · function

```
void APSDQuadActor::AddQuadMesh(APSDQuadMeshActor & InMeshActor)
```

Передаёт управление MeshListWeak.Add с аргументами &InMeshActor. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает MeshListWeak.Add(&InMeshActor)
```

<a id="sym-303499"></a>

## APSDQuadActor::InitComplete

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 130 · function

```
void APSDQuadActor::InitComplete()
```

Передаёт управление UpdateQuadSeparationDistances без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает UpdateQuadSeparationDistances()
```

<a id="sym-303500"></a>

## APSDQuadActor::GetDefaultActorLabel

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 135 · function

```
FString APSDQuadActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "PSD Layer Root Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает TEXT("PSD Layer Root Actor")
```

<a id="sym-303501"></a>

## APSDQuadActor::OnLayerDepthOffsetChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 141 · function

```
void APSDQuadActor::OnLayerDepthOffsetChanged()
```

AST · строки 141–145

```
143 Вызывает UpdateQuadSeparationDistances()
144 Вызывает UpdateQuadSizeForViewDistance()
```

<a id="sym-303502"></a>

## APSDQuadActor::UpdateQuadSeparationDistances

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 147 · function

```
void APSDQuadActor::UpdateQuadSeparationDistances()
```

AST · строки 147–153

```
149 Перебор — for (APSDQuadMeshActor* MeshActor : GetQuadMeshes())
151   Вызывает MeshActor->ResetQuadDepth()
```

<a id="sym-303503"></a>

## APSDQuadActor::OnAdjustForViewDistanceChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 155 · function

```
void APSDQuadActor::OnAdjustForViewDistanceChanged()
```

AST · строки 155–159

```
157 Вызывает UpdateQuadSeparationDistances()
158 Вызывает UpdateQuadSizeForViewDistance()
```

<a id="sym-303504"></a>

## APSDQuadActor::UpdateQuadSizeForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 161 · function

```
void APSDQuadActor::UpdateQuadSizeForViewDistance()
```

AST · строки 161–168

```
163 Перебор — for (APSDQuadMeshActor* MeshActor : GetQuadMeshes())
165   Вызывает MeshActor->ResetQuadSize()
166   Вызывает MeshActor->ResetQuadPosition()
```

<a id="sym-303505"></a>

## APSDQuadActor::OnBaseTranslucentSortPriorityChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 170 · function

```
void APSDQuadActor::OnBaseTranslucentSortPriorityChanged()
```

Передаёт управление UpdateQuadTranslucency без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает UpdateQuadTranslucency()
```

<a id="sym-303506"></a>

## APSDQuadActor::UpdateQuadTranslucency

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 175 · function

```
void APSDQuadActor::UpdateQuadTranslucency()
```

AST · строки 175–181

```
177 Перебор — for (APSDQuadMeshActor* MeshActor : GetQuadMeshes())
179   Вызывает MeshActor->ResetQuadTranslucentSortPriority()
```

<a id="sym-303507"></a>

## APSDQuadActor::Destroyed

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadActor.cpp, строка 183 · function

```
void APSDQuadActor::Destroyed()
```

AST · строки 183–191

```
185 Вызывает Super::Destroyed()
187 Перебор — for (APSDQuadMeshActor* MeshActor : GetQuadMeshes())
189   Вызывает MeshActor->Destroy()
```

<a id="sym-303508"></a>

## UE::PSDImporter::Private::GetQuadMesh

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 21 · function

```
UStaticMesh * UE::PSDImporter::Private::GetQuadMesh()
```

AST · строки 21–25

```
23 Объявляет — const TSoftObjectPtr<UStaticMesh> StaticMeshPtr = TSoftObjectPtr<UStaticMesh>(FSoftObjectPath(PlaneMeshPath));
24 Возвращает StaticMeshPtr.LoadSynchronous()
```

<a id="sym-303509"></a>

## UE::PSDImporter::Private::RequestViewportRedraw

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 28 · function

```
void UE::PSDImporter::Private::RequestViewportRedraw()
```

AST · строки 28–38

```
30 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::Get().GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
32 Если (!LevelEditorModule)
34   Завершает вызов без значения
37 Вызывает LevelEditorModule->BroadcastRedrawViewports(/* Invalidate hit proxies */ true)
```

<a id="sym-303510"></a>

## APSDQuadMeshActor::APSDQuadMeshActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 44 · function

```
APSDQuadMeshActor::APSDQuadMeshActor()
```

AST · строки 44–51

```
46 Объявляет — using namespace UE::PSDImporter::Private;
48 Записывает в Mesh значение CreateDefaultSubobject<UStaticMeshComponent>("Mesh")
49 Вызывает Mesh->SetStaticMesh(GetQuadMesh())
50 Вызывает SetRootComponent(Mesh)
```

<a id="sym-303511"></a>

## APSDQuadMeshActor::GetQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 53 · function

```
APSDQuadActor * APSDQuadMeshActor::GetQuadActor() const
```

Возвращает результат QuadActorWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает QuadActorWeak.Get()
```

<a id="sym-303512"></a>

## APSDQuadMeshActor::GetLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 58 · function

```
const FPSDFileLayer * APSDQuadMeshActor::GetLayer() const
```

AST · строки 58–75

```
60 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
62 Если (!QuadActor)
64   Возвращает nullptr
67 Объявляет — UPSDDocument* PSDDocument = QuadActor->GetPSDDocument();
69 Если (!PSDDocument || !PSDDocument->GetLayers().IsValidIndex(LayerIndex))
71   Возвращает nullptr
74 Возвращает &PSDDocument->GetLayers()[LayerIndex]
```

<a id="sym-303513"></a>

## APSDQuadMeshActor::GetClippingLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 77 · function

```
const FPSDFileLayer * APSDQuadMeshActor::GetClippingLayer() const
```

AST · строки 77–101

```
79 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
81 Если (!QuadActor)
83   Возвращает nullptr
86 Объявляет — const FPSDFileLayer* Layer = GetLayer();
88 Если (!Layer || Layer->Clipping == 0)
90   Возвращает nullptr
93 Объявляет — UPSDDocument* PSDDocument = QuadActor->GetPSDDocument();
95 Если (!PSDDocument || !PSDDocument->GetLayers().IsValidIndex(LayerIndex - 1))
97   Возвращает nullptr
100 Возвращает &PSDDocument->GetLayers()[LayerIndex - 1]
```

<a id="sym-303514"></a>

## APSDQuadMeshActor::GetQuadMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 103 · function

```
UMaterialInterface * APSDQuadMeshActor::GetQuadMaterial() const
```

AST · строки 103–111

```
105 Если (Mesh)
107   Возвращает Mesh->GetMaterial(0)
110 Возвращает nullptr
```

<a id="sym-303515"></a>

## APSDQuadMeshActor::ResetQuad

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 113 · function

```
void APSDQuadMeshActor::ResetQuad()
```

AST · строки 113–120

```
115 Вызывает ResetQuadDepth()
116 Вызывает ResetQuadPosition()
117 Вызывает ResetQuadSize()
118 Вызывает ResetQuadTexture()
119 Вызывает ResetQuadTranslucentSortPriority()
```

<a id="sym-303516"></a>

## APSDQuadMeshActor::ResetQuadDepth

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 122 · function

```
void APSDQuadMeshActor::ResetQuadDepth()
```

AST · строки 122–150

```
124 Если (LayerIndex < 0)
126   Завершает вызов без значения
129 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
131 Если (!QuadActor)
133   Завершает вызов без значения
136 Если (!Mesh)
138   Завершает вызов без значения
141 Объявляет — FVector Offset = Mesh->GetRelativeLocation();
142 Записывает в Offset.X значение QuadActor->GetLayerDepthOffset() * static_cast<float>(LayerIndex) * -1.0
144 Вызывает Mesh->SetRelativeLocation(Offset)
145 Вызывает Mesh->MarkRenderTransformDirty()
147 Ветка препроцессора — #if WITH_EDITOR
148   Вызывает UE::PSDImporter::Private::RequestViewportRedraw()
```

<a id="sym-303517"></a>

## APSDQuadMeshActor::ResetQuadPosition

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 152 · function

```
void APSDQuadMeshActor::ResetQuadPosition()
```

AST · строки 152–210

```
154 Если (!Mesh)
156   Завершает вызов без значения
159 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
161 Если (!QuadActor)
163   Завершает вызов без значения
166 Объявляет — UPSDDocument* Document = QuadActor->GetPSDDocument();
168 Если (!Document)
170   Завершает вызов без значения
173 Объявляет — const FPSDFileLayer* Layer = GetClippingLayer();
175 Если (!Layer)
177   Записывает в Layer значение GetLayer()
179   Если (!Layer)
181     Завершает вызов без значения
185 Объявляет — const FIntPoint DocumentSize = Document->GetSize();
186 Объявляет — const FIntPoint LayerPosition = Document->WereLayersResizedOnImport() ? FIntPoint::ZeroValue : Layer->Bounds.Min;
189 Объявляет — const FIntPoint LayerSize = Document->WereLayersResizedOnImport() ? DocumentSize : FIntPoint(Layer->Bounds.Width(), Layer->Bounds.Height());
193 Объявляет — FVector Offset = Mesh->GetRelativeLocation();
194 Записывает в Offset.Y значение (-DocumentSize.X / 2) + (LayerSize.X / 2) + LayerPosition.X
195 Записывает в Offset.Z значение (DocumentSize.Y / 2) - (LayerSize.Y / 2) - LayerPosition.Y
197 Если (QuadActor->IsAdjustingForViewDistance())
199   Объявляет — const double ViewAdjustRatio = (QuadActor->GetAdjustForViewDistance() - (LayerIndex * QuadActor->GetLayerDepthOffset())) / QuadActor->GetAdjustForViewDistance();
200   Обновляет Offset.X операцией *= с ViewAdjustRatio
201   Обновляет Offset.Y операцией *= с ViewAdjustRatio
204 Вызывает Mesh->SetRelativeLocation(Offset)
205 Вызывает Mesh->MarkRenderTransformDirty()
207 Ветка препроцессора — #if WITH_EDITOR
208   Вызывает UE::PSDImporter::Private::RequestViewportRedraw()
```

<a id="sym-303518"></a>

## APSDQuadMeshActor::ResetQuadSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 212 · function

```
void APSDQuadMeshActor::ResetQuadSize()
```

AST · строки 212–276

```
214 Если (!Mesh)
216   Завершает вызов без значения
219 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
221 Если (!QuadActor)
223   Завершает вызов без значения
226 Объявляет — UPSDDocument* Document = QuadActor->GetPSDDocument();
228 Если (!Document)
230   Завершает вызов без значения
233 Объявляет — const FPSDFileLayer* Layer = GetClippingLayer();
235 Если (!Layer)
237   Записывает в Layer значение GetLayer()
239   Если (!Layer)
241     Завершает вызов без значения
245 Объявляет — UStaticMesh* QuadStaticMesh = Mesh->GetStaticMesh();
247 Если (!QuadStaticMesh)
249   Завершает вызов без значения
252 Объявляет — const FIntPoint DocumentSize = Document->GetSize();
253 Объявляет — const FIntPoint LayerSize = Document->WereLayersResizedOnImport() ? DocumentSize : FIntPoint(Layer->Bounds.Width(), Layer->Bounds.Height());
257 Объявляет — const FVector MeshBounds = QuadStaticMesh->GetBoundingBox().GetSize();
259 Объявляет — FVector Scale = Mesh->GetRelativeScale3D();
260 Записывает в Scale.Y значение static_cast<double>(LayerSize.X) / MeshBounds.Y
261 Записывает в Scale.Z значение static_cast<double>(LayerSize.Y) / MeshBounds.Z
263 Если (QuadActor->IsAdjustingForViewDistance())
265   Объявляет — const double ViewAdjustRatio = (QuadActor->GetAdjustForViewDistance() - (LayerIndex * QuadActor->GetLayerDepthOffset())) / QuadActor->GetAdjustForViewDistance();
266   Обновляет Scale.Y операцией *= с ViewAdjustRatio
267   Обновляет Scale.Z операцией *= с ViewAdjustRatio
270 Вызывает Mesh->SetRelativeScale3D(Scale)
271 Вызывает Mesh->MarkRenderTransformDirty()
273 Ветка препроцессора — #if WITH_EDITOR
274   Вызывает UE::PSDImporter::Private::RequestViewportRedraw()
```

<a id="sym-303519"></a>

## APSDQuadMeshActor::ResetQuadTexture

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 278 · function

```
void APSDQuadMeshActor::ResetQuadTexture()
```

AST · строки 278–306

```
280 Если (!Mesh)
282   Завершает вызов без значения
285 Объявляет — UMaterialInterface* LayerMaterial = Cast<UMaterialInterface>(Mesh->GetMaterial(0));
287 Если (!LayerMaterial)
289   Завершает вызов без значения
292 Объявляет — const FPSDFileLayer* Layer = GetLayer();
294 Если (!Layer)
296   Завершает вызов без значения
299 Вызывает TextureResetDelegate.Broadcast(*this)
301 Вызывает Mesh->MarkRenderStateDirty()
303 Ветка препроцессора — #if WITH_EDITOR
304   Вызывает UE::PSDImporter::Private::RequestViewportRedraw()
```

<a id="sym-303520"></a>

## APSDQuadMeshActor::ResetQuadTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 308 · function

```
void APSDQuadMeshActor::ResetQuadTranslucentSortPriority()
```

AST · строки 308–338

```
310 Если (!Mesh)
312   Завершает вызов без значения
315 Объявляет — APSDQuadActor* QuadActor = GetQuadActor();
317 Если (!QuadActor)
319   Завершает вызов без значения
322 Объявляет — const int32 BaseTranslucentSortPriority = QuadActor->GetBaseTranslucentSortPriority();
324 Если (BaseTranslucentSortPriority == 0)
326   Вызывает Mesh->SetTranslucentSortPriority(0)
328 Иначе
330   Вызывает Mesh->SetTranslucentSortPriority(LayerIndex + QuadActor->GetBaseTranslucentSortPriority())
333 Вызывает Mesh->MarkRenderStateDirty()
335 Ветка препроцессора — #if WITH_EDITOR
336   Вызывает UE::PSDImporter::Private::RequestViewportRedraw()
```

<a id="sym-303521"></a>

## APSDQuadMeshActor::GetDefaultActorLabel

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 341 · function

```
FString APSDQuadMeshActor::GetDefaultActorLabel() const
```

Возвращает результат TEXT с аргументами "Layer Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает TEXT("Layer Actor")
```

<a id="sym-303522"></a>

## APSDQuadMeshActor::InitLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Private/PSDQuadMeshActor.cpp, строка 346 · function

```
void APSDQuadMeshActor::InitLayer(APSDQuadActor & InQuadActor,int32 InLayerIndex,UMaterialInterface * InLayerMaterial)
```

AST · строки 346–364

```
348 Записывает в QuadActorWeak значение &InQuadActor
349 Записывает в LayerIndex значение InLayerIndex
351 Вызывает AttachToActor(&InQuadActor, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
353 Если (Mesh)
355   Вызывает Mesh->SetMaterial(0, InLayerMaterial)
358 Если (const FPSDFileLayer* Layer = GetLayer())
360   Вызывает SetActorLabel(FString::Printf(TEXT("[%03d] %s"), InLayerIndex, *Layer->Id.Name))
363 Вызывает ResetQuad()
```

<a id="sym-303523"></a>

## UPSDDocument::UPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 32 · prototype

```
UPSDDocument::UPSDDocument()
```

[Разбор связанной реализации](symbols-0304.md#sym-303476)

<a id="sym-303524"></a>

## UPSDDocument::GetDocumentName

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 35 · prototype

```
const FString & UPSDDocument::GetDocumentName() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303477)

<a id="sym-303525"></a>

## UPSDDocument::GetSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 38 · prototype

```
const FIntPoint & UPSDDocument::GetSize() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303478)

<a id="sym-303526"></a>

## UPSDDocument::GetLayers

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 41 · prototype

```
const TArray<FPSDFileLayer> & UPSDDocument::GetLayers() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303479)

<a id="sym-303527"></a>

## UPSDDocument::WereLayersResizedOnImport

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 44 · prototype

```
bool UPSDDocument::WereLayersResizedOnImport() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303480)

<a id="sym-303528"></a>

## UPSDDocument::GetValidLayers

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 47 · prototype

```
TArray<const FPSDFileLayer * > UPSDDocument::GetValidLayers() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303481)

Комментарий исходника

```
Returns the layers with a valid size, that are visible, that aren't completely opaque and have a supported type.
```

<a id="sym-303529"></a>

## UPSDDocument::GetTextureCount

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 50 · prototype

```
int32 UPSDDocument::GetTextureCount() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303482)

Комментарий исходника

```
@return the number of textures, including mask textures, of "valid" layers.
```

<a id="sym-303530"></a>

## UPSDDocument::GetAssetRegistryTags

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDDocument.h, строка 54 · prototype

```
void UPSDDocument::GetAssetRegistryTags(FAssetRegistryTagsContext InContext) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303483)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-303531"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 20 · prototype

```
ENUM_CLASS_FLAGS(EPSDFileLayerImportOperation)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-303532"></a>

## FPSDFileLayerId::FPSDFileLayerId

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 41 · function

```
FPSDFileLayerId::FPSDFileLayerId()
```

AST · строки 41–44

```
42 Инициализирует — : FPSDFileLayerId(INDEX_NONE, FString(TEXT("")))
43 Пустое тело функции.
```

<a id="sym-303533"></a>

## FPSDFileLayerId::FPSDFileLayerId

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 46 · function

```
FPSDFileLayerId::FPSDFileLayerId(int32 InIndex,const FString & InName)
```

AST · строки 46–50

```
47 Инициализирует — : Index(InIndex) , Name(InName)
49 Пустое тело функции.
```

<a id="sym-303534"></a>

## FPSDFileLayerId::operator ==

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 52 · function

```
bool FPSDFileLayerId::operator ==(const FPSDFileLayerId & InOther) const
```

AST · строки 52–56

```
54 Возвращает Index == InOther.Index && Name == InOther.Name
```

<a id="sym-303535"></a>

## FPSDFileLayerId::operator !=

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 58 · function

```
bool FPSDFileLayerId::operator !=(const FPSDFileLayerId & InOther) const
```

AST · строки 58–61

```
60 Возвращает !(*this == InOther)
```

<a id="sym-303536"></a>

## FPSDFileLayerId::operator <

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 63 · function

```
bool FPSDFileLayerId::operator <(const FPSDFileLayerId & InOther) const
```

Результат определяет оператор < для левого операнда Index и правого операнда InOther.Index.

AST · строки 63–66

```
65 Возвращает Index < InOther.Index
```

<a id="sym-303537"></a>

## FPSDFileLayerId::operator <=

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 68 · function

```
bool FPSDFileLayerId::operator <=(const FPSDFileLayerId & InOther) const
```

AST · строки 68–71

```
70 Возвращает operator<(InOther) || operator==(InOther)
```

<a id="sym-303538"></a>

## GetTypeHash

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 74 · function

```
uint32 GetTypeHash(const FPSDFileLayerId & InValue)
```

AST · строки 74–77

```
76 Возвращает HashCombineFast(GetTypeHash(InValue.Index), GetTypeHash(InValue.Name))
```

<a id="sym-303539"></a>

## FPSDFileLayer::FPSDFileLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 85 · prototype

```
FPSDFileLayer::FPSDFileLayer()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303540"></a>

## FPSDFileLayer::FPSDFileLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 88 · function

```
FPSDFileLayer::FPSDFileLayer(const FPSDFileLayerId & InId)
```

AST · строки 88–94

```
89 Инициализирует — : Id(InId) , Type(EPSDFileLayerType::Any) , Bounds() , BlendMode(EPSDBlendMode::PassThrough)
93 Пустое тело функции.
```

<a id="sym-303541"></a>

## FPSDFileLayer::FPSDFileLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 96 · function

```
FPSDFileLayer::FPSDFileLayer(int32 InIndex,const FString & InName,EPSDFileLayerType InType)
```

AST · строки 96–102

```
97 Инициализирует — : Id(InIndex, InName) , Type(InType) , Bounds() , BlendMode(EPSDBlendMode::PassThrough)
101 Пустое тело функции.
```

<a id="sym-303542"></a>

## FPSDFileLayer::operator ==

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 162 · function

```
bool FPSDFileLayer::operator ==(const FPSDFileLayer & InOther) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOther.Id.

AST · строки 162–165

```
164 Возвращает Id == InOther.Id
```

<a id="sym-303543"></a>

## FPSDFileLayer::operator !=

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 167 · function

```
bool FPSDFileLayer::operator !=(const FPSDFileLayer & InOther) const
```

AST · строки 167–170

```
169 Возвращает !(*this == InOther)
```

<a id="sym-303544"></a>

## FPSDFileLayer::operator <

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 172 · function

```
bool FPSDFileLayer::operator <(const FPSDFileLayer & InOther) const
```

Результат определяет оператор < для левого операнда Id и правого операнда InOther.Id.

AST · строки 172–175

```
174 Возвращает Id < InOther.Id
```

<a id="sym-303545"></a>

## FPSDFileLayer::operator <=

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 177 · function

```
bool FPSDFileLayer::operator <=(const FPSDFileLayer & InOther) const
```

AST · строки 177–180

```
179 Возвращает operator<(InOther) || operator==(InOther)
```

<a id="sym-303546"></a>

## FPSDFileLayer::HasMask

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 182 · function

```
bool FPSDFileLayer::HasMask() const
```

AST · строки 182–185

```
184 Возвращает !Mask.IsNull()
```

<a id="sym-303547"></a>

## FPSDFileLayer::IsLayerFullSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 187 · function

```
bool FPSDFileLayer::IsLayerFullSize(const FIntPoint & InDocumentSize) const
```

AST · строки 187–190

```
189 Возвращает Bounds.Min.X == 0 && Bounds.Min.Y == 0 && Bounds.Max.X == InDocumentSize.X && Bounds.Max.Y == InDocumentSize.Y
```

<a id="sym-303548"></a>

## FPSDFileLayer::IsMaskFullSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 192 · function

```
bool FPSDFileLayer::IsMaskFullSize(const FIntPoint & InDocumentSize) const
```

AST · строки 192–195

```
194 Возвращает MaskBounds.Min.X == 0 && MaskBounds.Min.Y == 0 && MaskBounds.Max.X == InDocumentSize.X && MaskBounds.Max.Y == InDocumentSize.Y
```

<a id="sym-303549"></a>

## FPSDFileLayer::NeedsCrop

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 197 · function

```
bool FPSDFileLayer::NeedsCrop(const FIntPoint & InDocumentSize) const
```

AST · строки 197–200

```
199 Возвращает !IsLayerFullSize(InDocumentSize) || (HasMask() && !IsMaskFullSize(InDocumentSize))
```

<a id="sym-303550"></a>

## GetTypeHash

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDFile.h, строка 203 · function

```
uint32 GetTypeHash(const FPSDFileLayer & InValue)
```

Возвращает результат GetTypeHash с аргументами InValue.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает GetTypeHash(InValue.Id)
```

<a id="sym-303551"></a>

## APSDQuadActor::APSDQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 22 · prototype

```
APSDQuadActor::APSDQuadActor()
```

[Разбор связанной реализации](symbols-0304.md#sym-303485)

<a id="sym-303552"></a>

## APSDQuadActor::~APSDQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 24 · prototype

```
APSDQuadActor::~APSDQuadActor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303553"></a>

## APSDQuadActor::GetPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 26 · prototype

```
UPSDDocument * APSDQuadActor::GetPSDDocument() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303486)

<a id="sym-303554"></a>

## APSDQuadActor::GetQuadMeshes

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 28 · prototype

```
TArray<APSDQuadMeshActor * > APSDQuadActor::GetQuadMeshes() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303487)

<a id="sym-303555"></a>

## APSDQuadActor::GetLayerDepthOffset

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 30 · prototype

```
float APSDQuadActor::GetLayerDepthOffset() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303488)

<a id="sym-303556"></a>

## APSDQuadActor::SetLayerDepthOffset

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 32 · prototype

```
void APSDQuadActor::SetLayerDepthOffset(float InDistance)
```

[Разбор связанной реализации](symbols-0304.md#sym-303489)

<a id="sym-303557"></a>

## APSDQuadActor::IsAdjustingForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 34 · prototype

```
bool APSDQuadActor::IsAdjustingForViewDistance() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303490)

<a id="sym-303558"></a>

## APSDQuadActor::GetAdjustForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 36 · prototype

```
float APSDQuadActor::GetAdjustForViewDistance() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303491)

<a id="sym-303559"></a>

## APSDQuadActor::SetAdjustForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 38 · prototype

```
void APSDQuadActor::SetAdjustForViewDistance(float InDistance)
```

[Разбор связанной реализации](symbols-0304.md#sym-303492)

<a id="sym-303560"></a>

## APSDQuadActor::IsSettingTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 40 · prototype

```
bool APSDQuadActor::IsSettingTranslucentSortPriority() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303493)

<a id="sym-303561"></a>

## APSDQuadActor::GetBaseTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 42 · prototype

```
float APSDQuadActor::GetBaseTranslucentSortPriority() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303495)

<a id="sym-303562"></a>

## APSDQuadActor::SetBaseTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 44 · prototype

```
void APSDQuadActor::SetBaseTranslucentSortPriority(int32 InPriority)
```

[Разбор связанной реализации](symbols-0304.md#sym-303494)

<a id="sym-303563"></a>

## APSDQuadActor::SetPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 47 · prototype

```
void APSDQuadActor::SetPSDDocument(UPSDDocument & InPSDDocument)
```

[Разбор связанной реализации](symbols-0304.md#sym-303497)

<a id="sym-303564"></a>

## APSDQuadActor::AddQuadMesh

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 49 · prototype

```
void APSDQuadActor::AddQuadMesh(APSDQuadMeshActor & InMeshActor)
```

[Разбор связанной реализации](symbols-0304.md#sym-303498)

<a id="sym-303565"></a>

## APSDQuadActor::InitComplete

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 51 · prototype

```
void APSDQuadActor::InitComplete()
```

[Разбор связанной реализации](symbols-0304.md#sym-303499)

<a id="sym-303566"></a>

## APSDQuadActor::GetDefaultActorLabel

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 54 · prototype

```
FString APSDQuadActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303500)

Комментарий исходника

```
Begin AActor
```

<a id="sym-303567"></a>

## APSDQuadActor::PostEditChangeProperty

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 58 · prototype

```
void APSDQuadActor::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0304.md#sym-303496)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-303568"></a>

## APSDQuadActor::Destroyed

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 63 · prototype

```
void APSDQuadActor::Destroyed()
```

[Разбор связанной реализации](symbols-0304.md#sym-303507)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-303569"></a>

## APSDQuadActor::OnLayerDepthOffsetChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 88 · prototype

```
void APSDQuadActor::OnLayerDepthOffsetChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303501)

<a id="sym-303570"></a>

## APSDQuadActor::UpdateQuadSeparationDistances

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 90 · prototype

```
void APSDQuadActor::UpdateQuadSeparationDistances()
```

[Разбор связанной реализации](symbols-0304.md#sym-303502)

<a id="sym-303571"></a>

## APSDQuadActor::OnAdjustForViewDistanceChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 92 · prototype

```
void APSDQuadActor::OnAdjustForViewDistanceChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303503)

<a id="sym-303572"></a>

## APSDQuadActor::UpdateQuadSizeForViewDistance

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 94 · prototype

```
void APSDQuadActor::UpdateQuadSizeForViewDistance()
```

[Разбор связанной реализации](symbols-0304.md#sym-303504)

<a id="sym-303573"></a>

## APSDQuadActor::OnBaseTranslucentSortPriorityChanged

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 96 · prototype

```
void APSDQuadActor::OnBaseTranslucentSortPriorityChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303505)

<a id="sym-303574"></a>

## APSDQuadActor::UpdateQuadTranslucency

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadActor.h, строка 98 · prototype

```
void APSDQuadActor::UpdateQuadTranslucency()
```

[Разбор связанной реализации](symbols-0304.md#sym-303506)

<a id="sym-303575"></a>

## APSDQuadMeshActor::GetTextureResetDelegate

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 56 · function

```
FPSDImporterTextureResetDelegate::RegistrationType & APSDQuadMeshActor::GetTextureResetDelegate()
```

Границы Ctags · строки 56–56

```
56 Возвращает TextureResetDelegate
```

<a id="sym-303576"></a>

## APSDQuadMeshActor::APSDQuadMeshActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 58 · prototype

```
APSDQuadMeshActor::APSDQuadMeshActor()
```

[Разбор связанной реализации](symbols-0304.md#sym-303510)

<a id="sym-303577"></a>

## APSDQuadMeshActor::~APSDQuadMeshActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 60 · prototype

```
APSDQuadMeshActor::~APSDQuadMeshActor()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303578"></a>

## APSDQuadMeshActor::GetQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 62 · prototype

```
APSDQuadActor * APSDQuadMeshActor::GetQuadActor() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303511)

<a id="sym-303579"></a>

## APSDQuadMeshActor::GetLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 64 · prototype

```
const FPSDFileLayer * APSDQuadMeshActor::GetLayer() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303512)

<a id="sym-303580"></a>

## APSDQuadMeshActor::GetClippingLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 66 · prototype

```
const FPSDFileLayer * APSDQuadMeshActor::GetClippingLayer() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303513)

<a id="sym-303581"></a>

## APSDQuadMeshActor::GetQuadMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 68 · prototype

```
UMaterialInterface * APSDQuadMeshActor::GetQuadMaterial() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303514)

<a id="sym-303582"></a>

## APSDQuadMeshActor::InitLayer

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 71 · prototype

```
void APSDQuadMeshActor::InitLayer(APSDQuadActor & InQuadActor,int32 InLayerIndex,UMaterialInterface * InLayerMaterial)
```

[Разбор связанной реализации](symbols-0304.md#sym-303522)

<a id="sym-303583"></a>

## APSDQuadMeshActor::ResetQuad

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 75 · prototype

```
void APSDQuadMeshActor::ResetQuad()
```

[Разбор связанной реализации](symbols-0304.md#sym-303515)

<a id="sym-303584"></a>

## APSDQuadMeshActor::ResetQuadDepth

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 78 · prototype

```
void APSDQuadMeshActor::ResetQuadDepth()
```

[Разбор связанной реализации](symbols-0304.md#sym-303516)

<a id="sym-303585"></a>

## APSDQuadMeshActor::ResetQuadPosition

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 81 · prototype

```
void APSDQuadMeshActor::ResetQuadPosition()
```

[Разбор связанной реализации](symbols-0304.md#sym-303517)

<a id="sym-303586"></a>

## APSDQuadMeshActor::ResetQuadSize

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 84 · prototype

```
void APSDQuadMeshActor::ResetQuadSize()
```

[Разбор связанной реализации](symbols-0304.md#sym-303518)

<a id="sym-303587"></a>

## APSDQuadMeshActor::ResetQuadTexture

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 87 · prototype

```
void APSDQuadMeshActor::ResetQuadTexture()
```

[Разбор связанной реализации](symbols-0304.md#sym-303519)

<a id="sym-303588"></a>

## APSDQuadMeshActor::ResetQuadTranslucentSortPriority

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 90 · prototype

```
void APSDQuadMeshActor::ResetQuadTranslucentSortPriority()
```

[Разбор связанной реализации](symbols-0304.md#sym-303520)

<a id="sym-303589"></a>

## APSDQuadMeshActor::GetDefaultActorLabel

Plugins/Experimental/PSDImporter/Source/PSDImporter/Public/PSDQuadMeshActor.h, строка 94 · prototype

```
FString APSDQuadMeshActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303521)

Комментарий исходника

```
Begin AActor
```

<a id="sym-303590"></a>

## UE::PSDImporter::File::FPSDHeader::IsValid

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileData.cpp, строка 7 · function

```
bool UE::PSDImporter::File::FPSDHeader::IsValid() const
```

AST · строки 7–11

```
9 Возвращает (Signature == 0x38425053) // Fail on bad signature && (Version == 1 || Version == 2)
```

<a id="sym-303591"></a>

## UE::PSDImporter::File::LexToString

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileData.cpp, строка 13 · function

```
const TCHAR * UE::PSDImporter::File::LexToString(const EPSDColorMode InEnum)
```

AST · строки 13–32

```
15 Объявляет — static TMap<EPSDColorMode, const TCHAR*> Lookup = { { EPSDColorMode::Bitmap, TEXT("Bitmap") }, { EPSDColorMode::Grayscale, TEXT("Grayscale") }, { EPSDColorMode::Indexed, TEXT("Indexed") }, { EPSDColorMode::RGB, TEXT("RGB") }, { EPSDColorMode::CMYK, TEXT("CMYK") }, { EPSDColorMode::Multichannel, TEXT("Multichannel") }, { EPSDColorMode::Duotone, TEXT("Duotone") }, { EPSDColorMode::Lab, TEXT("Lab") }, };
26 Если (const TCHAR** FoundStr = Lookup.Find(InEnum))
28   Возвращает *FoundStr
31 Возвращает TEXT("Invalid")
```

<a id="sym-303592"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::FPSDFileImporterImpl

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 26 · function

```
UE::PSDImporter::Private::FPSDFileImporterImpl::FPSDFileImporterImpl(const FString & InFileName)
```

AST · строки 26–30

```
27 Инициализирует — : FPSDFileImporter() , FileName(InFileName)
29 Пустое тело функции.
```

<a id="sym-303593"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::~FPSDFileImporterImpl

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 32 · function

```
UE::PSDImporter::Private::FPSDFileImporterImpl::~FPSDFileImporterImpl()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Close()
```

<a id="sym-303594"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::Open

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 37 · function

```
bool UE::PSDImporter::Private::FPSDFileImporterImpl::Open()
```

AST с фрагментами · строки 37–73

```
39 Если (IsOpen())
41   Возвращает true
44 Вызывает Close()
46 Записывает в File значение MakeShared<psd::NativeFile>(&Allocator)
47 Если (!File->OpenRead(StringCast<wchar_t>(*FileName).Get()))
49   Вызывает Close()
50   Возвращает false
53 Записывает в Document значение psd::CreateDocument(File.Get(), &Allocator)
54 Если (!Document)
56   Вызывает UE_LOGF(LogPSDImporterCore, Error, "Cannot open the document for file '%ls'", *FileName)
57   Вызывает Close()
58   Возвращает false
61 Если (Document->colorMode != psd::colorMode::RGB)
63   Вызывает UE_LOGF(LogPSDImporterCore, Warning, "PSD import only supports RGB as a color mode.")
64   Вызывает Close()
65   Возвращает false
68 Записывает в OutputDocument значение MakeShared<File::FPSDDocument>()
71 Записывает в bIsOpen значение true
72 Возвращает true
```

<a id="sym-303595"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::Close

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 75 · function

```
void UE::PSDImporter::Private::FPSDFileImporterImpl::Close()
```

AST · строки 75–95

```
77 Записывает в bIsOpen значение false
79 Если (Document)
81   Вызывает psd::DestroyDocument(Document, &Allocator)
82   Записывает в Document значение nullptr
85 Если (OutputDocument.IsValid())
87   Вызывает OutputDocument.Reset()
90 Если (File.IsValid())
92   Вызывает File->Close()
93   Вызывает File.Reset()
```

<a id="sym-303596"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::IsOpen

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 97 · function

```
bool UE::PSDImporter::Private::FPSDFileImporterImpl::IsOpen()
```

AST · строки 97–115

```
99 Если (bIsOpen)
101   Объявляет — bool bIsValid = File.IsValid() && File->GetSize() > 0 && Document != nullptr && OutputDocument.IsValid();
106   Если (!bIsValid)
108     Записывает в bIsOpen значение false
111   Возвращает bIsValid
114 Возвращает false
```

<a id="sym-303597"></a>

## UE::PSDImporter::Private::FPSDFileImporterImpl::Import

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 117 · function

```
bool UE::PSDImporter::Private::FPSDFileImporterImpl::Import(const TSharedPtr<FPSDFileImportVisitors> & InVisitors,const FPSDFileImporterOptions & InOptions)
```

AST · строки 117–133

```
119 Если (Open())
121   Объявляет — FReadContext ReadContext(Allocator, File.Get(), Document, FileReader, OutputDocument.Get(), InVisitors, InOptions);
123   Объявляет — FDocumentReader DocumentReader;
124   Если (DocumentReader.Read(ReadContext))
126     Вызывает InVisitors->OnImportComplete()
129   Возвращает true
132 Возвращает false
```

<a id="sym-303598"></a>

## UE::PSDImporter::FPSDFileImporter::Make

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileImport.cpp, строка 151 · function

```
TSharedRef<FPSDFileImporter> UE::PSDImporter::FPSDFileImporter::Make(const FString & InFileName)
```

AST · строки 151–155

```
153 Объявляет — TSharedRef<Private::FPSDFileImporterImpl> Instance = MakeShared<Private::FPSDFileImporterImpl>(InFileName);
154 Возвращает StaticCastSharedRef<FPSDFileImporter>(Instance)
```

<a id="sym-303599"></a>

## UE::PSDImporter::Internal::ReadBounds

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.cpp, строка 11 · function

```
int64 UE::PSDImporter::Internal::ReadBounds(FArchive & InAr,FIntRect & InBounds)
```

AST · строки 11–20

```
14 Операция — InAr << InBounds.Min.Y
15 Операция — InAr << InBounds.Min.X
16 Операция — InAr << InBounds.Max.Y
17 Операция — InAr << InBounds.Max.X
19 Возвращает sizeof(int32) * 4
```

<a id="sym-303600"></a>

## UE::PSDImporter::Internal::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.cpp, строка 23 · function

```
bool UE::PSDImporter::Internal::Read(FMemoryView & InOutView,uint16 & OutValue)
```

AST · строки 23–34

```
25 Если (InOutView.GetSize() < 2)
27   Записывает в OutValue значение 0
28   Возвращает false
31 Записывает в OutValue значение ReadBigEndian16(InOutView.GetData())
32 Вызывает InOutView.RightChopInline(2)
33 Возвращает true
```

<a id="sym-303601"></a>

## UE::PSDImporter::Internal::SkipSection

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.cpp, строка 36 · function

```
bool UE::PSDImporter::Internal::SkipSection(FMemoryView & InOutView)
```

AST · строки 36–47

```
39 Если (InOutView.GetSize() < 4)
41   Возвращает false
44 Объявляет — const uint32 SectionSize = ReadBigEndian32(InOutView.GetData());
45 Вызывает InOutView.RightChopInline(SectionSize + 4)
46 Возвращает InOutView.GetSize() != 0
```

<a id="sym-303602"></a>

## UE::PSDImporter::Internal::DecodeRLERow

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.cpp, строка 49 · function

```
bool UE::PSDImporter::Internal::DecodeRLERow(const uint8 * InRowSource,uint16 InRowSourceBytes,uint8 * InOutputScanlineData,uint64 InOutputScanlineDataSize)
```

AST · строки 49–100

```
51 Объявляет — uint64 OutputByte = 0;
52 Объявляет — uint32 SourceByteIndex = 0;
54 Цикл с условием — while (SourceByteIndex < InRowSourceBytes)
56   Объявляет — int8 Code = static_cast<int8>(InRowSource[SourceByteIndex]);
57   Операция — SourceByteIndex++
60   Если (Code == -128)
63   Иначе
63     Если (Code < 0)
65       Объявляет — int32 Count = -static_cast<int32>(Code) + 1;
67       Если (OutputByte + Count > InOutputScanlineDataSize)
69         Возвращает false
72       Если (SourceByteIndex >= InRowSourceBytes)
74         Возвращает false
77       Объявляет — uint8 Value = InRowSource[SourceByteIndex];
78       Операция — SourceByteIndex++
80       Вызывает FMemory::Memset(InOutputScanlineData + OutputByte, Value, Count)
81       Обновляет OutputByte операцией += с Count
84     Иначе
86       Объявляет — int32 Count = (int32)Code + 1;
87       Если (SourceByteIndex + Count > InRowSourceBytes)
89         Возвращает false
92       Вызывает FMemory::Memcpy(InOutputScanlineData + OutputByte, InRowSource + SourceByteIndex, Count)
93       Обновляет SourceByteIndex операцией += с Count
94       Обновляет OutputByte операцией += с Count
99 Возвращает OutputByte == InOutputScanlineDataSize
```

<a id="sym-303603"></a>

## UE::PSDImporter::Internal::ReadData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.cpp, строка 102 · function

```
bool UE::PSDImporter::Internal::ReadData(const FMutableMemoryView & Output,const FMemoryView Input,const File::FPSDHeader & InHeader)
```

AST · строки 102–307

```
107 Если (!InHeader.IsValid())
109   Возвращает false
112 Если (Input.GetSize() <= sizeof(File::FPSDHeader) || !FImageCoreUtils::IsImageImportPossible(InHeader.Width, InHeader.Height))
115   Возвращает false
118 Объявляет — FMemoryView Current = Input;
119 Вызывает Current.RightChopInline(sizeof(File::FPSDHeader))
121 Объявляет — const FGuardedInt64 GuardedPixelCount = FGuardedInt64(InHeader.Width) * InHeader.Height;
123 Если (GuardedPixelCount.InvalidOrLessOrEqual(0))
125   Возвращает false
128 Если (InHeader.Depth != 8 && InHeader.Depth != 16)
130   Возвращает false
133 Если (InHeader.NumChannels != 1 && InHeader.NumChannels != 3 && InHeader.NumChannels != 4)
135   Возвращает false
138 Объявляет — const FGuardedInt64 OutputBytesNeeded = GuardedPixelCount * 4 * (InHeader.Depth / 8);
140 Если (OutputBytesNeeded.InvalidOrGreaterThan(Output.GetSize()))
142   Возвращает false
146 Если (SkipSection(Current) == false || //-V501 SkipSection(Current) == false || SkipSection(Current) == false)
150   Возвращает false
154 Объявляет — uint16 CompressionType = 0;
156 Если (Read(Current, CompressionType) == false)
158   Возвращает false
161 Если (CompressionType != 0 && CompressionType != 1)
163   Возвращает false
167 Объявляет — const uint64 UncompressedScanLineSizePerChannel = InHeader.Width * (InHeader.Depth / 8);
168 Объявляет — const uint64 OutputScanLineSize = UncompressedScanLineSizePerChannel * 4;
169 Объявляет — const uint64 UncompressedPlaneSize = UncompressedScanLineSizePerChannel * InHeader.Height;
172 Объявляет — constexpr uint8 OpaqueAlpha[2] = { 255, 255 };
174 Объявляет — const uint16* RLERowTable[4] = {};
175 Объявляет — const uint8* RLEPlaneSource[4] = {};
176 Объявляет — TArray<uint8> RLETempScanlines[4];
178 Если (CompressionType == 1)
180   Объявляет — const uint64 RowTableBytesPerChannel = InHeader.Height * sizeof(uint16);
181   Если (Current.GetSize() < RowTableBytesPerChannel * InHeader.NumChannels)
183     Возвращает false
186   Объявляет — FMemoryView RowTableSource = Current;
187   Вызывает RowTableSource.LeftInline(RowTableBytesPerChannel * InHeader.NumChannels)
188   Вызывает Current.RightChopInline(RowTableBytesPerChannel * InHeader.NumChannels)
191   Объявляет — uint64 CurrentOffset = 0;
193   Цикл — for (uint64 PlaneIdx = 0; PlaneIdx < static_cast<uint64>(InHeader.NumChannels); ++PlaneIdx)
195     Вызывает RLETempScanlines[PlaneIdx].AddUninitialized(UncompressedScanLineSizePerChannel)
196     Записывает в RLERowTable[PlaneIdx] значение static_cast<const uint16*>(RowTableSource.GetData())
197     Вызывает RowTableSource.RightChopInline(RowTableBytesPerChannel)
200     Записывает в RLEPlaneSource[PlaneIdx] значение static_cast<const uint8*>(Current.GetData()) + CurrentOffset
202     Цикл — for (uint64 RowIdx = 0; RowIdx < InHeader.Height; ++RowIdx)
205       Обновляет CurrentOffset операцией += с ReadBigEndian16(&RLERowTable[PlaneIdx][RowIdx])
209     Если (Current.GetSize() < CurrentOffset)
211       Возвращает false
215 Иначе
217   Если (Current.GetSize() < UncompressedPlaneSize * InHeader.NumChannels)
219     Возвращает false
223 Объявляет — uint8* OutputScanline = static_cast<uint8*>(Output.GetData());
225 Цикл — for (uint64 Row = 0; Row < static_cast<uint64>(InHeader.Height); Row++, OutputScanline += OutputScanLineSize)
227   Объявляет — const uint8* SourceScanLine[4] = {};
228   Объявляет — uint64 AlphaMask = ~0ULL;
232   Если (CompressionType == 0)
234     Записывает в SourceScanLine[0] значение static_cast<const uint8*>(Current.GetData()) + Row * UncompressedScanLineSizePerChannel
236     Цикл — for (uint16 Channel = 1; Channel < InHeader.NumChannels; Channel++)
238       Записывает в SourceScanLine[Channel] значение SourceScanLine[Channel-1] + UncompressedPlaneSize
241   Иначе
243     Цикл — for (uint16 Channel = 0; Channel < InHeader.NumChannels; Channel++)
245       Если (DecodeRLERow(RLEPlaneSource[Channel], ReadBigEndian16(&RLERowTable[Channel][Row]), RLETempScanlines[Channel].GetData(), RLETempScanlines[Channel].Num()) == false)
247         Возвращает false
250       Обновляет RLEPlaneSource[Channel] операцией += с ReadBigEndian16(&RLERowTable[Channel][Row])
251       Записывает в SourceScanLine[Channel] значение RLETempScanlines[Channel].GetData()
256   Если (InHeader.NumChannels == 1)
258     Записывает в SourceScanLine[1] значение SourceScanLine[0]
259     Записывает в SourceScanLine[2] значение SourceScanLine[0]
260     Записывает в SourceScanLine[3] значение OpaqueAlpha
261     Записывает в AlphaMask значение 0
263   Иначе
263     Если (InHeader.NumChannels == 3)
265       Записывает в SourceScanLine[3] значение OpaqueAlpha
266       Записывает в AlphaMask значение 0
268     Иначе
268       Если (InHeader.NumChannels == 4)
270         Записывает в AlphaMask значение ~0ULL
274   Если (InHeader.Depth == 8)
276     Объявляет — FColor* ScanLine8 = reinterpret_cast<FColor*>(OutputScanline);
278     Цикл — for (uint64 X = 0; X < InHeader.Width; X++)
280       Записывает в ScanLine8[X].R значение SourceScanLine[0][X]
281       Записывает в ScanLine8[X].G значение SourceScanLine[1][X]
282       Записывает в ScanLine8[X].B значение SourceScanLine[2][X]
283       Записывает в ScanLine8[X].A значение SourceScanLine[3][X & AlphaMask]
286   Иначе
286     Если (InHeader.Depth == 16)
288       Объявляет — const uint16* SourceScanLineR16 = reinterpret_cast<const uint16*>(SourceScanLine[0]);
289       Объявляет — const uint16* SourceScanLineG16 = reinterpret_cast<const uint16*>(SourceScanLine[1]);
290       Объявляет — const uint16* SourceScanLineB16 = reinterpret_cast<const uint16*>(SourceScanLine[2]);
291       Объявляет — const uint16* SourceScanLineA16 = reinterpret_cast<const uint16*>(SourceScanLine[3]);
293       Объявляет — uint16* ScanLine16 = reinterpret_cast<uint16*>(OutputScanline);
295       Цикл — for (uint64 X = 0; X < InHeader.Width; X++)
297         Записывает в ScanLine16[4*X + 0] значение ReadBigEndian16(&SourceScanLineR16[X])
298         Записывает в ScanLine16[4*X + 1] значение ReadBigEndian16(&SourceScanLineG16[X])
299         Записывает в ScanLine16[4*X + 2] значение ReadBigEndian16(&SourceScanLineB16[X])
300         Записывает в ScanLine16[4*X + 3] значение ReadBigEndian16(&SourceScanLineA16[X & AlphaMask])
306 Возвращает true
```

<a id="sym-303604"></a>

## UE::PSDImporter::Internal::ReadBounds

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 15 · prototype

```
int64 UE::PSDImporter::Internal::ReadBounds(FArchive & InAr,FIntRect & InBounds)
```

[Разбор связанной реализации](symbols-0304.md#sym-303599)

<a id="sym-303605"></a>

## UE::PSDImporter::Internal::ReadBigEndian16

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 18 · function

```
DataType UE::PSDImporter::Internal::ReadBigEndian16(const void * InPtr)
```

AST · строки 18–24

```
20 Объявляет — const uint8* Data = static_cast<const uint8*>(InPtr);
21 Возвращает static_cast<DataType>( (static_cast<uint16>(Data[0]) << 8) + (static_cast<uint16>(Data[1]) << 0))
```

<a id="sym-303606"></a>

## UE::PSDImporter::Internal::ReadBigEndian32

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 27 · function

```
DataType UE::PSDImporter::Internal::ReadBigEndian32(const void * InPtr)
```

AST · строки 27–35

```
29 Объявляет — const uint8* Data = static_cast<const uint8*>(InPtr);
30 Возвращает static_cast<DataType>( (static_cast<uint32>(Data[0]) << 24) + (static_cast<uint32>(Data[1]) << 16) + (static_cast<uint32>(Data[2]) << 8) + (static_cast<uint32>(Data[3]) << 0))
```

<a id="sym-303607"></a>

## UE::PSDImporter::Internal::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 38 · function

```
bool UE::PSDImporter::Internal::Read(FMemoryView & InOutView,DataType & OutValue)
```

AST · строки 38–42

```
40 Вызывает unimplemented()
41 Возвращает false
```

<a id="sym-303608"></a>

## UE::PSDImporter::Internal::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 45 · prototype

```
bool UE::PSDImporter::Internal::Read(FMemoryView & InOutView,uint16 & OutValue)
```

[Разбор связанной реализации](symbols-0304.md#sym-303600)

<a id="sym-303609"></a>

## UE::PSDImporter::Internal::SkipSection

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 47 · prototype

```
bool UE::PSDImporter::Internal::SkipSection(FMemoryView & InOutView)
```

[Разбор связанной реализации](symbols-0304.md#sym-303601)

<a id="sym-303610"></a>

## UE::PSDImporter::Internal::DecodeRLERow

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 50 · prototype

```
bool UE::PSDImporter::Internal::DecodeRLERow(const uint8 * InRowSource,uint16 InRowSourceBytes,uint8 * InOutputScanlineData,uint64 InOutputScanlineDataSize)
```

[Разбор связанной реализации](symbols-0304.md#sym-303602)

Комментарий исходника

```
Decodes the raw data for a row - this is the same independent of the scanline format.
```

<a id="sym-303611"></a>

## UE::PSDImporter::Internal::ReadData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileReader.h, строка 52 · prototype

```
bool UE::PSDImporter::Internal::ReadData(const FMutableMemoryView & InOutput,FMemoryView InInput,const FPSDFileHeader & InHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-303612"></a>

## UE::PSDImporter::File::FPSDLayerRecord::~FPSDLayerRecord

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 7 · function

```
UE::PSDImporter::File::FPSDLayerRecord::~FPSDLayerRecord()
```

AST · строки 7–19

```
9 Если (!Channels.IsEmpty())
11   Перебор — for (FPSDChannelInformation*& Channel : Channels)
13     Операция — delete Channel
14     Записывает в Channel значение nullptr
17   Вызывает Channels.Reset()
```

<a id="sym-303613"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator ==

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 21 · function

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator ==(const FPSDLayerRecord & InOther) const
```

AST · строки 21–25

```
23 Возвращает Index == InOther.Index && LayerName == InOther.LayerName
```

<a id="sym-303614"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator !=

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 27 · function

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator !=(const FPSDLayerRecord & InOther) const
```

AST · строки 27–30

```
29 Возвращает !(*this == InOther)
```

<a id="sym-303615"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator <

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 32 · function

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator <(const FPSDLayerRecord & InOther) const
```

Результат определяет оператор < для левого операнда Index и правого операнда InOther.Index.

AST · строки 32–35

```
34 Возвращает Index < InOther.Index
```

<a id="sym-303616"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator <=

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 37 · function

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator <=(const FPSDLayerRecord & InOther) const
```

AST · строки 37–40

```
39 Возвращает operator<(InOther) || operator==(InOther)
```

<a id="sym-303617"></a>

## UE::PSDImporter::File::GetTypeHash

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDFileRecord.cpp, строка 42 · function

```
uint32 UE::PSDImporter::File::GetTypeHash(const FPSDLayerRecord & Value)
```

AST · строки 42–45

```
44 Возвращает HashCombineFast(Value.Index, GetTypeHash(Value.LayerName))
```

<a id="sym-303618"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDImporterCoreLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPSDImporterCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303619"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDImporterCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPSDImporterCore,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303620"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/PSDImporterCoreModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,PSDImporterCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303621"></a>

## UE::PSDImporter::Private::FDocumentReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/DocumentReader.cpp, строка 22 · function

```
bool UE::PSDImporter::Private::FDocumentReader::Read(FReadContext & InContext)
```

AST · строки 22–82

```
24 Вызывает check(InContext.Document)
26 Записывает в InContext.Document2->Header.Signature значение 0
27 Записывает в InContext.Document2->Header.Version значение 0
28 Записывает в InContext.Document2->Header.NumChannels значение InContext.Document->channelCount
29 Записывает в InContext.Document2->Header.Height значение InContext.Document->height
30 Записывает в InContext.Document2->Header.Width значение InContext.Document->width
31 Записывает в InContext.Document2->Header.Depth значение InContext.Document->bitsPerChannel
32 Записывает в InContext.Document2->Header.Mode значение static_cast<File::EPSDColorMode>(InContext.Document->colorMode)
34 Цикл — for (int32 Index = 0; Index < 6; ++Index)
36   Записывает в InContext.Document2->Header.Pad[Index] значение 0
39 Вызывает InContext.Visitors->OnImportHeader(InContext.Document2->Header)
46 Если (psd::ImageResourcesSection* ImageResources = psd::ParseImageResourcesSection(InContext.Document, InContext.File, &InContext.Allocator))
49   Если (psd::Thumbnail* Thumbnail = ImageResources->thumbnail)
51     Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
53     Объявляет — FImage ThumbnailImage;
54     Если (ImageWrapperModule.DecompressImage(Thumbnail->binaryJpeg, Thumbnail->binaryJpegSize, ThumbnailImage))
67   Вызывает psd::DestroyImageResourcesSection(ImageResources, &InContext.Allocator)
71 Объявляет — FLayersReader LayersReader;
72 Вызывает LayersReader.Read(InContext)
76 Если (psd::ImageDataSection* ImageData = psd::ParseImageDataSection(InContext.Document, InContext.File, &InContext.Allocator))
78   Вызывает psd::DestroyImageDataSection(ImageData, &InContext.Allocator)
81 Возвращает true
```

<a id="sym-303622"></a>

## UE::PSDImporter::Private::FDocumentReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/DocumentReader.h, строка 18 · prototype

```
bool UE::PSDImporter::Private::FDocumentReader::Read(FReadContext & InContext)
```

[Разбор связанной реализации](symbols-0304.md#sym-303621)

<a id="sym-303623"></a>

## UE::PSDImporter::Private::ConvertBlendMode

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 21 · function

```
EPSDBlendMode UE::PSDImporter::Private::ConvertBlendMode(uint32 InPsdBlendMode)
```

AST · строки 21–65

```
23 Объявляет — static TMap<uint32, EPSDBlendMode> Lookup = { { psd::blendMode::PASS_THROUGH, EPSDBlendMode::PassThrough }, { psd::blendMode::NORMAL, EPSDBlendMode::Normal }, { psd::blendMode::DISSOLVE, EPSDBlendMode::Dissolve }, { psd::blendMode::DARKEN, EPSDBlendMode::Darken }, { psd::blendMode::MULTIPLY, EPSDBlendMode::Multiply }, { psd::blendMode::COLOR_BURN, EPSDBlendMode::ColorBurn }, { psd::blendMode::LINEAR_BURN, EPSDBlendMode::LinearBurn }, { psd::blendMode::DARKER_COLOR, EPSDBlendMode::DarkerColor }, { psd::blendMode::LIGHTEN, EPSDBlendMode::Lighten }, { psd::blendMode::SCREEN, EPSDBlendMode::Screen }, { psd::blendMode::COLOR_DODGE, EPSDBlendMode::ColorDodge }, { psd::blendMode::LINEAR_DODGE, EPSDBlendMode::LinearDodge }, { psd::blendMode::LIGHTER_COLOR, EPSDBlendMode::LighterColor }, { psd::blendMode::OVERLAY, EPSDBlendMode::Overlay }, { psd::blendMode::SOFT_LIGHT, EPSDBlendMode::SoftLight }, { psd::blendMode::HARD_LIGHT, EPSDBlendMode::HardLight }, { psd::blendMode::VIVID_LIGHT, EPSDBlendMode::VividLight }, { psd::blendMode::LINEAR_LIGHT, EPSDBlendMode::LinearLight }, { psd::blendMode::PIN_LIGHT, EPSDBlendMode::PinLight }, { psd::blendMode::HARD_MIX, EPSDBlendMode::HardMix }, { psd::blendMode::DIFFERENCE, EPSDBlendMode::Difference }, { psd::blendMode::EXCLUSION, EPSDBlendMode::Exclusion }, { psd::blendMode::SUBTRACT, EPSDBlendMode::Subtract }, { psd::blendMode::DIVIDE, EPSDBlendMode::Divide }, { psd::blendMode::HUE, EPSDBlendMode::Hue }, { psd::blendMode::SATURATION, EPSDBlendMode::Saturation }, { psd::blendMode::COLOR, EPSDBlendMode::Color }, { psd::blendMode::LUMINOSITY, EPSDBlendMode::Luminosity }, };
59 Если (EPSDBlendMode* Found = Lookup.Find(psd::blendMode::KeyToEnum(InPsdBlendMode)))
61   Возвращает *Found
64 Возвращает EPSDBlendMode::Unknown
```

<a id="sym-303624"></a>

## UE::PSDImporter::Private::GetPixelFromScanline

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 68 · function

```
InScanlineType UE::PSDImporter::Private::GetPixelFromScanline(const InScanlineType * InInputScanline,const uint32 InPixel)
```

AST · строки 68–76

```
70 Если (InInputScanline)
72   Возвращает InInputScanline[InPixel]
75 Возвращает 0
```

<a id="sym-303625"></a>

## UE::PSDImporter::Private::ReadRGBAInternal

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 79 · function

```
TFuture<FImage> UE::PSDImporter::Private::ReadRGBAInternal(FReadContext & InContext,psd::Layer * InLayer)
```

AST · строки 79–259

```
81 Вызывает psd::ExtractLayer(InContext.Document, InContext.File, &InContext.Allocator, InLayer)
83 Возвращает Async(EAsyncExecution::ThreadPool, [&InContext, InLayer]() { const uint32 RedIdx = FindChannelIdx(InLayer, psd::channelType::R); const uint32 GreenIdx = FindChannelIdx(InLayer, psd::channelType::G); const uint32 BlueIdx = FindChannelIdx(InLayer, psd::channelType::B); const uint32 AlphaIdx = FindChannelIdx(InLayer, psd::channelType::TRANSPARENCY_MASK); DataType* CanvasData[4] = {}; const bool bHasRGB = (RedIdx != INDEX_NONE) && (GreenIdx != INDEX_NONE) && (BlueIdx != INDEX_NONE); if (!bHasRGB) { return FImage(); } uint8 NumChannels = 0; const uint32 Width = InContext.Options.bResizeLayersToDocument ? InContext.Document->width : InLayer->right - InLayer->left; const uint32 Height = InContext.Options.bResizeLayersToDocument ? InContext.Document->height : InLayer->bottom - InLayer->top; if (InContext.Options.bResizeLayersToDocument) { CanvasData[0] = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[RedIdx].data, Width, Height); CanvasData[1] = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[GreenIdx].data, Width, Height); CanvasData[2] = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[BlueIdx].data, Width, Height); } else { CanvasData[0] = static_cast<DataType*>(InLayer->channels[RedIdx].data); CanvasData[1] = static_cast<DataType*>(InLayer->channels[GreenIdx].data); CanvasData[2] = static_cast<DataType*>(InLayer->channels[BlueIdx].data); } NumChannels = 3; const bool bHasAlpha = AlphaIdx != INDEX_NONE; if (bHasAlpha) { if (InContext.Options.bResizeLayersToDocument) { CanvasData[3] = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[AlphaIdx].data, Width, Height); } else { CanvasData[3] = static_cast<DataType*>(InLayer->channels[AlphaIdx].data); } NumChannels = 4; } FImage OutputImage; if constexpr (Depth == 8) { OutputImage.Init(Width, Height, ERawImageFormat::BGRA8); } else if constexpr (Depth == 16) { OutputImage.Init(Width, Height, ERawImageFormat::RGBA16); } else if constexpr (Depth == 32) { OutputImage.Init(Width, Height, ERawImageFormat::RGBA32F); } // Copy planes to (interleaved) image { // Max 32 bits constexpr uint8 One[4] = {255, 255, 255, 255}; const uint32 InputScanlineSizePerChannel = Width * (Depth / 8); const uint32 OutputScanlineSize = Width * sizeof(DataType) * 4; uint8* OutputScanline = OutputImage.RawData.GetData(); for (uint32 RowIdx = 0; RowIdx < Height; ++RowIdx, OutputScanline += OutputScanlineSize) { const uint32 OutputScanLineEnd = RowIdx * OutputScanlineSize; if (OutputScanLineEnd >= OutputImage.RawData.Num()) { break; } const uint8* InputScanline[4] = {}; uint32 AlphaMask = -1; if (NumChannels == 3) { InputScanline[3] = One; AlphaMask = 0; } for (uint16 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx) { InputScanline[ChannelIdx] = reinterpret_cast<const uint8*>(CanvasData[ChannelIdx]) + (RowIdx * InputScanlineSizePerChannel); } if constexpr (Depth == 8) { FColor* Scanline8 = reinterpret_cast<FColor*>(OutputScanline); for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { Scanline8[PixelX].R = GetPixelFromScanline<uint8>(InputScanline[0], PixelX); Scanline8[PixelX].G = GetPixelFromScanline<uint8>(InputScanline[1], PixelX); Scanline8[PixelX].B = GetPixelFromScanline<uint8>(InputScanline[2], PixelX); Scanline8[PixelX].A = GetPixelFromScanline<uint8>(InputScanline[3], PixelX) & AlphaMask; } } else if constexpr (Depth == 16) { const uint16* InputScanlineR16 = reinterpret_cast<const uint16*>(InputScanline[0]); const uint16* InputScanlineG16 = reinterpret_cast<const uint16*>(InputScanline[1]); const uint16* InputScanlineB16 = reinterpret_cast<const uint16*>(InputScanline[2]); const uint16* InputScanlineA16 = reinterpret_cast<const uint16*>(InputScanline[3]); struct FColorUInt16 { uint16 R; uint16 G; uint16 B; uint16 A; }; FColorUInt16* Scanline16 = reinterpret_cast<FColorUInt16*>(OutputScanline); for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { Scanline16[PixelX].R = GetPixelFromScanline<uint16>(InputScanlineR16, PixelX); Scanline16[PixelX].G = GetPixelFromScanline<uint16>(InputScanlineG16, PixelX); Scanline16[PixelX].B = GetPixelFromScanline<uint16>(InputScanlineB16, PixelX); Scanline16[PixelX].A = GetPixelFromScanline<uint16>(InputScanlineA16, PixelX) & AlphaMask; } } else if constexpr (Depth == 32) { const uint32* InputScanlineR32 = reinterpret_cast<const uint32*>(InputScanline[0]); const uint32* InputScanlineG32 = reinterpret_cast<const uint32*>(InputScanline[1]); const uint32* InputScanlineB32 = reinterpret_cast<const uint32*>(InputScanline[2]); const uint32* InputScanlineA32 = reinterpret_cast<const uint32*>(InputScanline[3]); struct FColorF32 { float R; float G; float B; float A; }; FColorF32* Scanline32 = reinterpret_cast<FColorF32*>(OutputScanline); constexpr float MaxValue = 4294967296.f; for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { Scanline32[PixelX].R = static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineR32, PixelX)) / MaxValue; Scanline32[PixelX].G = static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineG32, PixelX)) / MaxValue; Scanline32[PixelX].B = static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineB32, PixelX)) / MaxValue; Scanline32[PixelX].A = static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineA32, PixelX) & AlphaMask) / MaxValue; } } } } if (InContext.Options.bResizeLayersToDocument) { InContext.Allocator.Free(CanvasData[0]); InContext.Allocator.Free(CanvasData[1]); InContext.Allocator.Free(CanvasData[2]); InContext.Allocator.Free(CanvasData[3]); } return OutputImage; })
```

<a id="sym-303626"></a>

## UE::PSDImporter::Private::ReadRGBAInternal::__anon5f6fe82c0102

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 84 · function

```
UE::PSDImporter::Private::ReadRGBAInternal::__anon5f6fe82c0102()
```

Лямбда AST · строки 84–258

```
83 Захват лямбды — [&InContext, InLayer]
85 Объявляет — const uint32 RedIdx = FindChannelIdx(InLayer, psd::channelType::R);
86 Объявляет — const uint32 GreenIdx = FindChannelIdx(InLayer, psd::channelType::G);
87 Объявляет — const uint32 BlueIdx = FindChannelIdx(InLayer, psd::channelType::B);
88 Объявляет — const uint32 AlphaIdx = FindChannelIdx(InLayer, psd::channelType::TRANSPARENCY_MASK);
90 Объявляет — DataType* CanvasData[4] = {};
92 Объявляет — const bool bHasRGB = (RedIdx != INDEX_NONE) && (GreenIdx != INDEX_NONE) && (BlueIdx != INDEX_NONE);
94 Если (!bHasRGB)
96   Возвращает FImage()
99 Объявляет — uint8 NumChannels = 0;
101 Объявляет — const uint32 Width = InContext.Options.bResizeLayersToDocument ? InContext.Document->width : InLayer->right - InLayer->left;
102 Объявляет — const uint32 Height = InContext.Options.bResizeLayersToDocument ? InContext.Document->height : InLayer->bottom - InLayer->top;
104 Если (InContext.Options.bResizeLayersToDocument)
106   Записывает в CanvasData[0] значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[RedIdx].data, Width, Height)
107   Записывает в CanvasData[1] значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[GreenIdx].data, Width, Height)
108   Записывает в CanvasData[2] значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[BlueIdx].data, Width, Height)
110 Иначе
112   Записывает в CanvasData[0] значение static_cast<DataType*>(InLayer->channels[RedIdx].data)
113   Записывает в CanvasData[1] значение static_cast<DataType*>(InLayer->channels[GreenIdx].data)
114   Записывает в CanvasData[2] значение static_cast<DataType*>(InLayer->channels[BlueIdx].data)
117 Записывает в NumChannels значение 3
119 Объявляет — const bool bHasAlpha = AlphaIdx != INDEX_NONE;
121 Если (bHasAlpha)
123   Если (InContext.Options.bResizeLayersToDocument)
125     Записывает в CanvasData[3] значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->channels[AlphaIdx].data, Width, Height)
127   Иначе
129     Записывает в CanvasData[3] значение static_cast<DataType*>(InLayer->channels[AlphaIdx].data)
132   Записывает в NumChannels значение 4
135 Объявляет — FImage OutputImage;
137 Если (Depth == 8)
139   Вызывает OutputImage.Init(Width, Height, ERawImageFormat::BGRA8)
141 Иначе
141   Если (Depth == 16)
143     Вызывает OutputImage.Init(Width, Height, ERawImageFormat::RGBA16)
145   Иначе
145     Если (Depth == 32)
147       Вызывает OutputImage.Init(Width, Height, ERawImageFormat::RGBA32F)
153 Объявляет — constexpr uint8 One[4] = {255, 255, 255, 255};
155 Объявляет — const uint32 InputScanlineSizePerChannel = Width * (Depth / 8);
156 Объявляет — const uint32 OutputScanlineSize = Width * sizeof(DataType) * 4;
158 Объявляет — uint8* OutputScanline = OutputImage.RawData.GetData();
160 Цикл — for (uint32 RowIdx = 0; RowIdx < Height; ++RowIdx, OutputScanline += OutputScanlineSize)
162   Объявляет — const uint32 OutputScanLineEnd = RowIdx * OutputScanlineSize;
164   Если (OutputScanLineEnd >= OutputImage.RawData.Num())
166     Выходит из ближайшего цикла или switch — break;
169   Объявляет — const uint8* InputScanline[4] = {};
170   Объявляет — uint32 AlphaMask = -1;
172   Если (NumChannels == 3)
174     Записывает в InputScanline[3] значение One
175     Записывает в AlphaMask значение 0
178   Цикл — for (uint16 ChannelIdx = 0; ChannelIdx < NumChannels; ++ChannelIdx)
180     Записывает в InputScanline[ChannelIdx] значение reinterpret_cast<const uint8*>(CanvasData[ChannelIdx]) + (RowIdx * InputScanlineSizePerChannel)
183   Если (Depth == 8)
185     Объявляет — FColor* Scanline8 = reinterpret_cast<FColor*>(OutputScanline);
187     Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
189       Записывает в Scanline8[PixelX].R значение GetPixelFromScanline<uint8>(InputScanline[0], PixelX)
190       Записывает в Scanline8[PixelX].G значение GetPixelFromScanline<uint8>(InputScanline[1], PixelX)
191       Записывает в Scanline8[PixelX].B значение GetPixelFromScanline<uint8>(InputScanline[2], PixelX)
192       Записывает в Scanline8[PixelX].A значение GetPixelFromScanline<uint8>(InputScanline[3], PixelX) & AlphaMask
195   Иначе
195     Если (Depth == 16)
197       Объявляет — const uint16* InputScanlineR16 = reinterpret_cast<const uint16*>(InputScanline[0]);
198       Объявляет — const uint16* InputScanlineG16 = reinterpret_cast<const uint16*>(InputScanline[1]);
199       Объявляет — const uint16* InputScanlineB16 = reinterpret_cast<const uint16*>(InputScanline[2]);
200       Объявляет — const uint16* InputScanlineA16 = reinterpret_cast<const uint16*>(InputScanline[3]);
202       Операция — struct FColorUInt16 { uint16 R; uint16 G; uint16 B; uint16 A; }
210       Объявляет — FColorUInt16* Scanline16 = reinterpret_cast<FColorUInt16*>(OutputScanline);
212       Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
214         Записывает в Scanline16[PixelX].R значение GetPixelFromScanline<uint16>(InputScanlineR16, PixelX)
215         Записывает в Scanline16[PixelX].G значение GetPixelFromScanline<uint16>(InputScanlineG16, PixelX)
216         Записывает в Scanline16[PixelX].B значение GetPixelFromScanline<uint16>(InputScanlineB16, PixelX)
217         Записывает в Scanline16[PixelX].A значение GetPixelFromScanline<uint16>(InputScanlineA16, PixelX) & AlphaMask
220     Иначе
220       Если (Depth == 32)
222         Объявляет — const uint32* InputScanlineR32 = reinterpret_cast<const uint32*>(InputScanline[0]);
223         Объявляет — const uint32* InputScanlineG32 = reinterpret_cast<const uint32*>(InputScanline[1]);
224         Объявляет — const uint32* InputScanlineB32 = reinterpret_cast<const uint32*>(InputScanline[2]);
225         Объявляет — const uint32* InputScanlineA32 = reinterpret_cast<const uint32*>(InputScanline[3]);
227         Операция — struct FColorF32 { float R; float G; float B; float A; }
235         Объявляет — FColorF32* Scanline32 = reinterpret_cast<FColorF32*>(OutputScanline);
236         Объявляет — constexpr float MaxValue = 4294967296.f;
238         Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
240           Записывает в Scanline32[PixelX].R значение static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineR32, PixelX)) / MaxValue
241           Записывает в Scanline32[PixelX].G значение static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineG32, PixelX)) / MaxValue
242           Записывает в Scanline32[PixelX].B значение static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineB32, PixelX)) / MaxValue
243           Записывает в Scanline32[PixelX].A значение static_cast<float>(GetPixelFromScanline<uint32>(InputScanlineA32, PixelX) & AlphaMask) / MaxValue
249 Если (InContext.Options.bResizeLayersToDocument)
251   Вызывает InContext.Allocator.Free(CanvasData[0])
252   Вызывает InContext.Allocator.Free(CanvasData[1])
253   Вызывает InContext.Allocator.Free(CanvasData[2])
254   Вызывает InContext.Allocator.Free(CanvasData[3])
257 Возвращает OutputImage
```

<a id="sym-303627"></a>

## UE::PSDImporter::Private::ReadMaskInternal

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 262 · function

```
TFuture<FImage> UE::PSDImporter::Private::ReadMaskInternal(FReadContext & InContext,psd::Layer * InLayer,ELayerMaskType InMaskType)
```

AST · строки 262–379

```
264 Вызывает psd::ExtractLayer(InContext.Document, InContext.File, &InContext.Allocator, InLayer)
266 Возвращает Async(EAsyncExecution::ThreadPool, [&InContext, InLayer, InMaskType]() { DataType* CanvasData = nullptr; uint32 Width; uint32 Height; if (InContext.Options.bResizeLayersToDocument) { Width = InContext.Options.bResizeLayersToDocument; Height = InContext.Options.bResizeLayersToDocument; switch (InMaskType) { case ELayerMaskType::LayerMask: CanvasData = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->layerMask->data, Width, Height); break; case ELayerMaskType::VectorMask: CanvasData = ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->vectorMask->data, Width, Height); break; default: return FImage(); } } else { switch (InMaskType) { case ELayerMaskType::LayerMask: Width = InLayer->layerMask->right - InLayer->layerMask->left; Height = InLayer->layerMask->bottom - InLayer->layerMask->top; CanvasData = static_cast<DataType*>(InLayer->layerMask->data); break; case ELayerMaskType::VectorMask: Width = InLayer->vectorMask->right - InLayer->vectorMask->left; Height = InLayer->vectorMask->bottom - InLayer->vectorMask->top; CanvasData = static_cast<DataType*>(InLayer->vectorMask->data); break; default: return FImage(); } } FImage OutputImage; OutputImage.Init(Width, Height, ERawImageFormat::G8); // Copy planes to (interleaved) image { auto GetPixelFromScanline = []<typename InScanlineType>(const InScanlineType* InInputScanline, const uint32 InPixel) -> InScanlineType { if (InInputScanline) { return InInputScanline[InPixel]; } return 0; }; // Max 8 bits constexpr uint8 One = 255; const uint32 InputScanlineSize = Width * (Depth / 8); const uint32 OutputScanlineSize = Width * sizeof(DataType); uint8* OutputScanline = OutputImage.RawData.GetData(); for (uint32 RowIdx = 0; RowIdx < Height; ++RowIdx, OutputScanline += OutputScanlineSize) { const uint8* InputScanline = nullptr; uint32 AlphaMask = ~0U; InputScanline = reinterpret_cast<const uint8*>(CanvasData) + (RowIdx * InputScanlineSize); if constexpr (Depth == 8) { for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { OutputScanline[PixelX] = GetPixelFromScanline(InputScanline, PixelX); } } else if constexpr (Depth == 16) { const uint16* InputScanline16 = reinterpret_cast<const uint16*>(InputScanline); uint16* Scanline16 = reinterpret_cast<uint16*>(OutputScanline); for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { Scanline16[PixelX] = GetPixelFromScanline(InputScanline16, PixelX); } } else if constexpr (Depth == 32) { const uint32* InputScanline32 = reinterpret_cast<const uint32*>(InputScanline[0]); uint32* Scanline32 = reinterpret_cast<uint32*>(OutputScanline); for (uint32 PixelX = 0; PixelX < Width; ++PixelX) { Scanline32[PixelX] = GetPixelFromScanline(InputScanline32, PixelX); } } } } if (InContext.Options.bResizeLayersToDocument) { InContext.Allocator.Free(CanvasData); } return OutputImage; })
```

<a id="sym-303628"></a>

## UE::PSDImporter::Private::ReadMaskInternal::__anon5f6fe82c0202

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 267 · function

```
UE::PSDImporter::Private::ReadMaskInternal::__anon5f6fe82c0202()
```

Лямбда AST · строки 267–378

```
266 Захват лямбды — [&InContext, InLayer, InMaskType]
268 Объявляет — DataType* CanvasData = nullptr;
269 Объявляет — uint32 Width;
270 Объявляет — uint32 Height;
272 Если (InContext.Options.bResizeLayersToDocument)
274   Записывает в Width значение InContext.Options.bResizeLayersToDocument
275   Записывает в Height значение InContext.Options.bResizeLayersToDocument
277   Выбор ветви — switch (InMaskType)
279     Ветка ELayerMaskType::LayerMask
280       Записывает в CanvasData значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->layerMask->data, Width, Height)
281       Выходит из ближайшего цикла или switch — break;
283     Ветка ELayerMaskType::VectorMask
284       Записывает в CanvasData значение ExpandChannelToCanvas<DataType>(&InContext.Allocator, InLayer, InLayer->vectorMask->data, Width, Height)
285       Выходит из ближайшего цикла или switch — break;
287     Ветка default
288       Возвращает FImage()
291 Иначе
293   Выбор ветви — switch (InMaskType)
295     Ветка ELayerMaskType::LayerMask
296       Записывает в Width значение InLayer->layerMask->right - InLayer->layerMask->left
297       Записывает в Height значение InLayer->layerMask->bottom - InLayer->layerMask->top
298       Записывает в CanvasData значение static_cast<DataType*>(InLayer->layerMask->data)
299       Выходит из ближайшего цикла или switch — break;
301     Ветка ELayerMaskType::VectorMask
302       Записывает в Width значение InLayer->vectorMask->right - InLayer->vectorMask->left
303       Записывает в Height значение InLayer->vectorMask->bottom - InLayer->vectorMask->top
304       Записывает в CanvasData значение static_cast<DataType*>(InLayer->vectorMask->data)
305       Выходит из ближайшего цикла или switch — break;
307     Ветка default
308       Возвращает FImage()
312 Объявляет — FImage OutputImage;
313 Вызывает OutputImage.Init(Width, Height, ERawImageFormat::G8)
317 Объявляет — auto GetPixelFromScanline = []<typename InScanlineType>(const InScanlineType* InInputScanline, const uint32 InPixel) -> InScanlineType { if (InInputScanline) { return InInputScanline[InPixel]; } return 0; };
328 Объявляет — constexpr uint8 One = 255;
330 Объявляет — const uint32 InputScanlineSize = Width * (Depth / 8);
331 Объявляет — const uint32 OutputScanlineSize = Width * sizeof(DataType);
333 Объявляет — uint8* OutputScanline = OutputImage.RawData.GetData();
335 Цикл — for (uint32 RowIdx = 0; RowIdx < Height; ++RowIdx, OutputScanline += OutputScanlineSize)
337   Объявляет — const uint8* InputScanline = nullptr;
338   Объявляет — uint32 AlphaMask = ~0U;
340   Записывает в InputScanline значение reinterpret_cast<const uint8*>(CanvasData) + (RowIdx * InputScanlineSize)
342   Если (Depth == 8)
344     Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
346       Записывает в OutputScanline[PixelX] значение GetPixelFromScanline(InputScanline, PixelX)
349   Иначе
349     Если (Depth == 16)
351       Объявляет — const uint16* InputScanline16 = reinterpret_cast<const uint16*>(InputScanline);
352       Объявляет — uint16* Scanline16 = reinterpret_cast<uint16*>(OutputScanline);
354       Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
356         Записывает в Scanline16[PixelX] значение GetPixelFromScanline(InputScanline16, PixelX)
359     Иначе
359       Если (Depth == 32)
361         Объявляет — const uint32* InputScanline32 = reinterpret_cast<const uint32*>(InputScanline[0]);
362         Объявляет — uint32* Scanline32 = reinterpret_cast<uint32*>(OutputScanline);
364         Цикл — for (uint32 PixelX = 0; PixelX < Width; ++PixelX)
366           Записывает в Scanline32[PixelX] значение GetPixelFromScanline(InputScanline32, PixelX)
372 Если (InContext.Options.bResizeLayersToDocument)
374   Вызывает InContext.Allocator.Free(CanvasData)
377 Возвращает OutputImage
```

<a id="sym-303629"></a>

## UE::PSDImporter::Private::FLayerReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 381 · function

```
File::FPSDLayerRecord * UE::PSDImporter::Private::FLayerReader::Read(FReadContext & InContext,psd::Layer * InLayer,const int32 InLayerIdx,const File::FPSDLayerRecord * InParentLayer)
```

AST · строки 381–425

```
383 Объявляет — File::FPSDLayerRecord* OutputLayer = new File::FPSDLayerRecord();
384 Записывает в OutputLayer->Index значение InLayerIdx
385 Записывает в OutputLayer->Bounds значение FIntRect(InLayer->left, InLayer->top, InLayer->right, InLayer->bottom)
386 Записывает в OutputLayer->NumChannels значение InLayer->channelCount
387 Записывает в OutputLayer->BlendMode значение ConvertBlendMode(InLayer->blendModeKey)
388 Записывает в OutputLayer->Opacity значение InLayer->opacity
389 Записывает в OutputLayer->Clipping значение InLayer->clipping
390 Записывает в OutputLayer->Flags значение InLayer->isVisible ? File::EPSDLayerFlags::Visible : File::EPSDLayerFlags::None
391 Записывает в OutputLayer->bIsGroup значение false
392 Записывает в OutputLayer->LayerName значение GetLayerName(InLayer)
394 Если (InLayer->layerMask)
396   Записывает в OutputLayer->MaskBounds значение FIntRect(InLayer->layerMask->left, InLayer->layerMask->top, InLayer->layerMask->right, InLayer->layerMask->bottom)
397   Записывает в OutputLayer->MaskDefaultValue значение static_cast<float>(InLayer->layerMask->defaultColor) / 255.f
399 Иначе
399   Если (InLayer->vectorMask)
401     Записывает в OutputLayer->MaskBounds значение FIntRect(InLayer->vectorMask->left, InLayer->vectorMask->top, InLayer->vectorMask->right, InLayer->vectorMask->bottom)
402     Записывает в OutputLayer->MaskDefaultValue значение static_cast<float>(InLayer->vectorMask->defaultColor) / 255.f
404   Иначе
406     Записывает в OutputLayer->MaskBounds значение FIntRect()
407     Записывает в OutputLayer->MaskDefaultValue значение 1.f
410 Объявляет — TFunction<TFuture<FImage>()> DataReader = [&InContext, InLayer]() -> TFuture<FImage> { FLayerReader LayerReader; return LayerReader.ReadLayerData(InContext, InLayer); };
416 Объявляет — TFunction<TFuture<FImage>()> MaskReader = [&InContext, InLayer]() -> TFuture<FImage> { FLayerReader LayerReader; return LayerReader.ReadMaskData(InContext, InLayer); };
422 Вызывает InContext.Visitors->OnImportLayer(*OutputLayer, InParentLayer, DataReader, MaskReader)
424 Возвращает OutputLayer
```

<a id="sym-303630"></a>

## UE::PSDImporter::Private::FLayerReader::Read::__anon5f6fe82c0302

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 411 · function

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::Read::__anon5f6fe82c0302()
```

Лямбда AST · строки 411–414

```
410 Захват лямбды — [&InContext, InLayer]
412 Объявляет — FLayerReader LayerReader;
413 Возвращает LayerReader.ReadLayerData(InContext, InLayer)
```

<a id="sym-303631"></a>

## UE::PSDImporter::Private::FLayerReader::Read::__anon5f6fe82c0402

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 417 · function

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::Read::__anon5f6fe82c0402()
```

Лямбда AST · строки 417–420

```
416 Захват лямбды — [&InContext, InLayer]
418 Объявляет — FLayerReader LayerReader;
419 Возвращает LayerReader.ReadMaskData(InContext, InLayer)
```

<a id="sym-303632"></a>

## UE::PSDImporter::Private::FLayerReader::ReadLayerData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 427 · function

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::ReadLayerData(FReadContext & InContext,psd::Layer * InLayer)
```

AST · строки 427–445

```
429 Если (InContext.Document->bitsPerChannel == 8)
431   Возвращает ReadRGBAInternal<uint8, 8>(InContext, InLayer)
434 Если (InContext.Document->bitsPerChannel == 16)
436   Возвращает ReadRGBAInternal<uint16, 16>(InContext, InLayer)
439 Если (InContext.Document->bitsPerChannel == 32)
441   Возвращает ReadRGBAInternal<float, 32>(InContext, InLayer)
444 Возвращает MakeFulfilledPromise<FImage>().GetFuture()
```

<a id="sym-303633"></a>

## UE::PSDImporter::Private::FLayerReader::ReadMaskData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 447 · function

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::ReadMaskData(FReadContext & InContext,psd::Layer * InLayer)
```

AST · строки 447–480

```
449 Объявляет — ELayerMaskType MaskType;
451 Если (InLayer->layerMask)
453   Записывает в MaskType значение ELayerMaskType::LayerMask
455 Иначе
455   Если (InLayer->vectorMask)
457     Записывает в MaskType значение ELayerMaskType::VectorMask
459   Иначе
461     Возвращает MakeFulfilledPromise<FImage>().GetFuture()
464 Если (InContext.Document->bitsPerChannel == 8)
466   Возвращает ReadMaskInternal<uint8, 8>(InContext, InLayer, MaskType)
469 Если (InContext.Document->bitsPerChannel == 16)
471   Возвращает ReadMaskInternal<uint16, 16>(InContext, InLayer, MaskType)
474 Если (InContext.Document->bitsPerChannel == 32)
476   Возвращает ReadMaskInternal<float, 32>(InContext, InLayer, MaskType)
479 Возвращает MakeFulfilledPromise<FImage>().GetFuture()
```

<a id="sym-303634"></a>

## UE::PSDImporter::Private::FLayersReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 482 · function

```
TFuture<bool> UE::PSDImporter::Private::FLayersReader::Read(Private::FReadContext & InContext)
```

AST · строки 482–505

```
484 Объявляет — File::FPSDDocument* Document = InContext.Document2;
485 Если (psd::LayerMaskSection* LayerMasks = psd::ParseLayerMaskSection(InContext.Document, InContext.File, &InContext.Allocator))
487   Объявляет — File::FPSDLayerAndMaskInformation& LayersAndMasks = Document->LayerAndMaskInformation;
488   Записывает в LayersAndMasks.NumLayers значение LayerMasks->layerCount
489   Записывает в LayersAndMasks.bHasTransparencyMask значение LayerMasks->hasTransparencyMask
491   Вызывает InContext.Visitors->OnImportLayers(LayersAndMasks)
493   Объявляет — FReadContext Context(InContext, LayerMasks);
494   Объявляет — FLayerData LayerData{0, nullptr, LayersAndMasks.Layers};
495   Вызывает ReadLayers(Context, LayerData, [](psd::Layer* InputLayer, File::FPSDLayerRecord* OutputLayer) { return true; })
501   Вызывает psd::DestroyLayerMaskSection(LayerMasks, &InContext.Allocator)
504 Возвращает MakeFulfilledPromise<bool>(true).GetFuture()
```

<a id="sym-303635"></a>

## UE::PSDImporter::Private::FLayersReader::Read::__anon5f6fe82c0502

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 497 · function

```
UE::PSDImporter::Private::FLayersReader::Read::__anon5f6fe82c0502(psd::Layer* InputLayer, File::FPSDLayerRecord* OutputLayer)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — []
498 Возвращает true
```

<a id="sym-303636"></a>

## UE::PSDImporter::Private::FLayersReader::ReadLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 507 · function

```
int32 UE::PSDImporter::Private::FLayersReader::ReadLayers(FReadContext & InContext,FLayerData & InOutLayerData,const TFunctionRef<bool (psd::Layer *,File::FPSDLayerRecord *)> & InLayerVisitorFunc)
```

AST · строки 507–547

```
512 Объявляет — int32 LayerIdx = InOutLayerData.LayerIdx;
513 Цикл с условием — while (LayerIdx < static_cast<int32>(InContext.LayerMasks->layerCount))
515   Объявляет — psd::Layer* InputLayer = &InContext.LayerMasks->layers[LayerIdx];
516   Объявляет — psd::layerType::Enum LayerType = static_cast<psd::layerType::Enum>(InputLayer->type);
518   Объявляет — bool bShouldContinue = true;
519   Если (LayerType == psd::layerType::SECTION_DIVIDER)
521     Объявляет — File::FPSDLayerRecord* OutputLayer = ReadGroup(InContext, InputLayer, InOutLayerData);
522     Записывает в bShouldContinue значение InLayerVisitorFunc(InputLayer, OutputLayer)
523     Вызывает InOutLayerData.LayerRecords.Emplace(MoveTemp(OutputLayer))
524     Записывает в LayerIdx значение InOutLayerData.LayerIdx
526   Иначе
526     Если (LayerType == psd::layerType::OPEN_FOLDER || LayerType == psd::layerType::CLOSED_FOLDER)
529       Выходит из ближайшего цикла или switch — break;
531     Иначе
531       Если (LayerType == psd::layerType::ANY)
533         Объявляет — File::FPSDLayerRecord* OutputLayer = LayerReader.Read(InContext, InputLayer, LayerIdx, InOutLayerData.ParentLayer);
534         Записывает в bShouldContinue значение InLayerVisitorFunc(InputLayer, OutputLayer)
535         Вызывает InOutLayerData.LayerRecords.Emplace(MoveTemp(OutputLayer))
538   Если (!bShouldContinue)
540     Выходит из ближайшего цикла или switch — break;
543   Операция — ++LayerIdx
546 Возвращает LayerIdx
```

<a id="sym-303637"></a>

## UE::PSDImporter::Private::FLayersReader::ReadGroup

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 549 · function

```
File::FPSDLayerRecord * UE::PSDImporter::Private::FLayersReader::ReadGroup(FReadContext & InContext,const psd::Layer * InLayer,FLayerData & InOutLayerData)
```

AST · строки 549–572

```
551 Объявляет — File::FPSDLayerRecord* OutputLayerGroup = new File::FPSDLayerRecord();
552 Записывает в OutputLayerGroup->Index значение InOutLayerData.LayerIdx
553 Записывает в OutputLayerGroup->Bounds значение FIntRect(InLayer->left, InLayer->top, InLayer->right, InLayer->bottom)
554 Записывает в OutputLayerGroup->NumChannels значение InLayer->channelCount
555 Записывает в OutputLayerGroup->BlendMode значение ConvertBlendMode(InLayer->blendModeKey)
556 Записывает в OutputLayerGroup->Opacity значение InLayer->opacity
557 Записывает в OutputLayerGroup->Clipping значение InLayer->clipping
558 Записывает в OutputLayerGroup->Flags значение File::EPSDLayerFlags::Visible
559 Записывает в OutputLayerGroup->bIsGroup значение true
560 Записывает в OutputLayerGroup->LayerName значение GetLayerName(InLayer->parent)
562 Операция — ++InOutLayerData.LayerIdx
564 Записывает в InOutLayerData.LayerIdx значение ReadLayers(InContext, InOutLayerData, [](const psd::Layer* InputLayer, File::FPSDLayerRecord* OutputLayer) { return true; })
569 Вызывает InContext.Visitors->OnImportLayer(*OutputLayerGroup, InOutLayerData.ParentLayer, nullptr, nullptr)
571 Возвращает OutputLayerGroup
```

<a id="sym-303638"></a>

## UE::PSDImporter::Private::FLayersReader::ReadGroup::__anon5f6fe82c0602

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.cpp, строка 565 · function

```
UE::PSDImporter::Private::FLayersReader::ReadGroup::__anon5f6fe82c0602(const psd::Layer* InputLayer, File::FPSDLayerRecord* OutputLayer)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — []
566 Возвращает true
```

<a id="sym-303639"></a>

## UE::PSDImporter::Private::ConvertBlendMode

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 25 · prototype

```
EPSDBlendMode UE::PSDImporter::Private::ConvertBlendMode(uint32 InPsdBlendMode)
```

[Разбор связанной реализации](symbols-0304.md#sym-303623)

<a id="sym-303640"></a>

## UE::PSDImporter::Private::FLayerReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 32 · prototype

```
File::FPSDLayerRecord * UE::PSDImporter::Private::FLayerReader::Read(FReadContext & InContext,psd::Layer * InLayer,const int32 InLayerIdx,const File::FPSDLayerRecord * InParentLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303629)

<a id="sym-303641"></a>

## UE::PSDImporter::Private::FLayerReader::ReadLayerData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 33 · prototype

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::ReadLayerData(FReadContext & InContext,psd::Layer * InLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303632)

<a id="sym-303642"></a>

## UE::PSDImporter::Private::FLayerReader::ReadMaskData

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 34 · prototype

```
TFuture<FImage> UE::PSDImporter::Private::FLayerReader::ReadMaskData(FReadContext & InContext,psd::Layer * InLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303633)

<a id="sym-303643"></a>

## UE::PSDImporter::Private::FLayersReader::FReadContext::FReadContext

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 41 · function

```
UE::PSDImporter::Private::FLayersReader::FReadContext::FReadContext(const Private::FReadContext & InBaseContext,psd::LayerMaskSection * InLayerMasks)
```

AST · строки 41–45

```
42 Инициализирует — : Private::FReadContext(InBaseContext) , LayerMasks(InLayerMasks)
44 Пустое тело функции.
```

<a id="sym-303644"></a>

## UE::PSDImporter::Private::FLayersReader::Read

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 60 · prototype

```
TFuture<bool> UE::PSDImporter::Private::FLayersReader::Read(Private::FReadContext & InContext)
```

[Разбор связанной реализации](symbols-0304.md#sym-303634)

<a id="sym-303645"></a>

## UE::PSDImporter::Private::FLayersReader::__anon66d116510102

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 66 · function

```
UE::PSDImporter::Private::FLayersReader::__anon66d116510102(psd::Layer*, File::FPSDLayerRecord*)
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — []
66 Возвращает true
```

<a id="sym-303646"></a>

## UE::PSDImporter::Private::FLayersReader::ReadLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 63 · prototype

```
int32 UE::PSDImporter::Private::FLayersReader::ReadLayers(FReadContext & InContext,FLayerData & InOutLayerData,const TFunctionRef<bool (psd::Layer *,File::FPSDLayerRecord *)> & InLayerVisitorFunc=[](psd::Layer *,File::FPSDLayerRecord *){})
```

[Разбор связанной реализации](symbols-0304.md#sym-303636)

<a id="sym-303647"></a>

## UE::PSDImporter::Private::FLayersReader::ReadGroup

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/LayerReader.h, строка 69 · prototype

```
File::FPSDLayerRecord * UE::PSDImporter::Private::FLayersReader::ReadGroup(FReadContext & InContext,const psd::Layer * InLayer,FLayerData & InOutLayerData)
```

[Разбор связанной реализации](symbols-0304.md#sym-303637)

<a id="sym-303648"></a>

## UE::PSDImporter::Private::SaveImage

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.cpp, строка 11 · function

```
bool UE::PSDImporter::Private::SaveImage(const FImage & InImage,const FString & InFilePath)
```

Возвращает результат FImageUtils::SaveImageAutoFormat с аргументами *InFilePath, InImage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FImageUtils::SaveImageAutoFormat(*InFilePath, InImage)
```

<a id="sym-303649"></a>

## UE::PSDImporter::Private::FindChannelIdx

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.cpp, строка 16 · function

```
uint32 UE::PSDImporter::Private::FindChannelIdx(const psd::Layer * InLayer,int16 InChannelType)
```

AST · строки 16–30

```
18 Вызывает check(InLayer)
20 Цикл — for (uint32 ChannelIdx = 0; ChannelIdx < InLayer->channelCount; ++ChannelIdx)
22   Объявляет — psd::Channel* Channel = &InLayer->channels[ChannelIdx];
23   Если (Channel->data && Channel->type == InChannelType)
25     Возвращает ChannelIdx
29 Возвращает INDEX_NONE
```

<a id="sym-303650"></a>

## UE::PSDImporter::Private::GetLayerName

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.cpp, строка 32 · function

```
FString UE::PSDImporter::Private::GetLayerName(const psd::Layer * InLayer)
```

AST · строки 32–45

```
34 Объявляет — FString LayerName;
35 Если (InLayer->utf16Name)
37   Записывает в LayerName значение WCHAR_TO_TCHAR(InLayer->utf16Name)
39 Иначе
41   Записывает в LayerName значение InLayer->name.c_str()
44 Возвращает LayerName
```

<a id="sym-303651"></a>

## UE::PSDImporter::Private::FPsdAllocator::DoAllocate

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 19 · function

```
void * UE::PSDImporter::Private::FPsdAllocator::DoAllocate(size_t InSize,size_t InAlignment)
```

Возвращает результат FMemory::Malloc с аргументами InSize, InAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FMemory::Malloc(InSize, InAlignment)
```

<a id="sym-303652"></a>

## UE::PSDImporter::Private::FPsdAllocator::DoFree

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 24 · function

```
void UE::PSDImporter::Private::FPsdAllocator::DoFree(void * InPtr)
```

Передаёт управление FMemory::Free с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FMemory::Free(InPtr)
```

<a id="sym-303653"></a>

## UE::PSDImporter::Private::FReadContext::FReadContext

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 32 · function

```
UE::PSDImporter::Private::FReadContext::FReadContext(psd::Allocator & InAllocator,psd::NativeFile * InFile,psd::Document * InDocument,const TSharedPtr<IPSDFileReader> & InReader,File::FPSDDocument * InDocument2,const TSharedPtr<FPSDFileImportVisitors> & InVisitors,const FPSDFileImporterOptions & InOptions)
```

AST · строки 32–48

```
40 Инициализирует — : Allocator(InAllocator) , File(InFile) , Document(InDocument) , FileReader(InReader) , Document2(InDocument2) , Visitors(InVisitors) , Options(InOptions)
47 Пустое тело функции.
```

<a id="sym-303654"></a>

## UE::PSDImporter::Private::SaveImage

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 64 · prototype

```
bool UE::PSDImporter::Private::SaveImage(const FImage & InImage,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0304.md#sym-303648)

Комментарий исходника

```
For debugging purposes.
```

<a id="sym-303655"></a>

## UE::PSDImporter::Private::ExpandChannelToCanvas

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 68 · function

```
DataType * UE::PSDImporter::Private::ExpandChannelToCanvas(psd::Allocator * InAllocator,const psd::Layer * InLayer,const void * InData,uint32 InWidth,uint32 InHeight)
```

AST · строки 68–76

```
70 Объявляет — DataType* Data = static_cast<DataType*>(InAllocator->Allocate(sizeof(DataType) * InWidth * InHeight, 16u));
71 Вызывает FMemory::Memset(Data, 0u, sizeof(DataType) * InWidth * InHeight)
73 Вызывает psd::imageUtil::CopyLayerData(static_cast<const DataType*>(InData), Data, InLayer->left, InLayer->top, InLayer->right, InLayer->bottom, InWidth, InHeight)
75 Возвращает Data
```

<a id="sym-303656"></a>

## UE::PSDImporter::Private::FindChannelIdx

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 78 · prototype

```
uint32 UE::PSDImporter::Private::FindChannelIdx(const psd::Layer * InLayer,int16 InChannelType)
```

[Разбор связанной реализации](symbols-0304.md#sym-303649)

<a id="sym-303657"></a>

## UE::PSDImporter::Private::GetLayerName

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Private/Readers/ReaderShared.h, строка 80 · prototype

```
FString UE::PSDImporter::Private::GetLayerName(const psd::Layer * InLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303650)

<a id="sym-303658"></a>

## UE::PSDImporter::File::FPSDHeader::IsValid

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileData.h, строка 97 · prototype

```
bool UE::PSDImporter::File::FPSDHeader::IsValid() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303590)

<a id="sym-303659"></a>

## UE::PSDImporter::File::ENUM_CLASS_FLAGS

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileData.h, строка 114 · prototype

```
UE::PSDImporter::File::ENUM_CLASS_FLAGS(EPSDLayerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-303660"></a>

## UE::PSDImporter::File::LexToString

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileData.h, строка 124 · prototype

```
const TCHAR * UE::PSDImporter::File::LexToString(EPSDColorMode InEnum)
```

[Разбор связанной реализации](symbols-0304.md#sym-303591)

<a id="sym-303661"></a>

## UE::PSDImporter::FPSDFileImportVisitors::~FPSDFileImportVisitors

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 25 · prototype

```
UE::PSDImporter::FPSDFileImportVisitors::~FPSDFileImportVisitors()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303662"></a>

## UE::PSDImporter::FPSDFileImportVisitors::OnImportComplete

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 27 · function

```
void UE::PSDImporter::FPSDFileImportVisitors::OnImportComplete()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-303663"></a>

## UE::PSDImporter::FPSDFileImportVisitors::OnImportHeader

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 30 · function

```
void UE::PSDImporter::FPSDFileImportVisitors::OnImportHeader(const FHeaderInputType & InHeader)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-303664"></a>

## UE::PSDImporter::FPSDFileImportVisitors::OnImportLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 33 · function

```
void UE::PSDImporter::FPSDFileImportVisitors::OnImportLayers(const FLayersInputType & Layers)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-303665"></a>

## UE::PSDImporter::FPSDFileImportVisitors::OnImportLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 36 · function

```
void UE::PSDImporter::FPSDFileImportVisitors::OnImportLayer(const FLayerInputType & InLayer,const FLayerInputType * InParentLayer,TFunction<TFuture<FImage> ()> InReadLayerData,TFunction<TFuture<FImage> ()> InReadMaskData)
```

AST · строки 36–37

```
37 Пустое тело функции.
```

<a id="sym-303666"></a>

## UE::PSDImporter::FPSDFileImporter::Make

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 48 · prototype

```
TSharedRef<FPSDFileImporter> UE::PSDImporter::FPSDFileImporter::Make(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0304.md#sym-303598)

<a id="sym-303667"></a>

## UE::PSDImporter::FPSDFileImporter::~FPSDFileImporter

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 50 · prototype

```
UE::PSDImporter::FPSDFileImporter::~FPSDFileImporter()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303668"></a>

## UE::PSDImporter::FPSDFileImporter::Import

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 52 · prototype

```
bool UE::PSDImporter::FPSDFileImporter::Import(const TSharedPtr<FPSDFileImportVisitors> & InVisitors,const FPSDFileImporterOptions & InOptions)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-303669"></a>

## UE::PSDImporter::FPSDFileImporter::FPSDFileImporter

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileImport.h, строка 55 · prototype

```
UE::PSDImporter::FPSDFileImporter::FPSDFileImporter()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303670"></a>

## UE::PSDImporter::File::FPSDLayerRecord::~FPSDLayerRecord

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileRecord.h, строка 34 · prototype

```
UE::PSDImporter::File::FPSDLayerRecord::~FPSDLayerRecord()
```

[Разбор связанной реализации](symbols-0304.md#sym-303612)

<a id="sym-303671"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator ==

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileRecord.h, строка 36 · prototype

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator ==(const FPSDLayerRecord & InOther) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303613)

<a id="sym-303672"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator !=

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileRecord.h, строка 37 · prototype

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator !=(const FPSDLayerRecord & InOther) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303614)

<a id="sym-303673"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator <

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileRecord.h, строка 38 · prototype

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator <(const FPSDLayerRecord & InOther) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303615)

<a id="sym-303674"></a>

## UE::PSDImporter::File::FPSDLayerRecord::operator <=

Plugins/Experimental/PSDImporter/Source/PSDImporterCore/Public/PSDFileRecord.h, строка 39 · prototype

```
bool UE::PSDImporter::File::FPSDLayerRecord::operator <=(const FPSDLayerRecord & InOther) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303616)

<a id="sym-303675"></a>

## UAssetDefinition_PSDDocument::GetAssetDisplayName

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.cpp, строка 9 · function

```
FText UAssetDefinition_PSDDocument::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDefinitionDisplayName", "PSD Document". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("AssetDefinitionDisplayName", "PSD Document")
```

<a id="sym-303676"></a>

## UAssetDefinition_PSDDocument::GetAssetColor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.cpp, строка 14 · function

```
FLinearColor UAssetDefinition_PSDDocument::GetAssetColor() const
```

AST · строки 14–17

```
16 Возвращает FLinearColor::Blue
```

<a id="sym-303677"></a>

## UAssetDefinition_PSDDocument::GetAssetClass

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.cpp, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PSDDocument::GetAssetClass() const
```

Возвращает результат UPSDDocument::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UPSDDocument::StaticClass()
```

<a id="sym-303678"></a>

## UAssetDefinition_PSDDocument::GetAssetCategories

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PSDDocument::GetAssetCategories() const
```

AST · строки 24–28

```
26 Объявляет — static const auto Categories = { EAssetCategoryPaths::Texture };
27 Возвращает Categories
```

<a id="sym-303679"></a>

## UAssetDefinition_PSDDocument::CanImport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.cpp, строка 30 · function

```
bool UAssetDefinition_PSDDocument::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-303680"></a>

## UAssetDefinition_PSDDocument::GetAssetDisplayName

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.h, строка 17 · prototype

```
FText UAssetDefinition_PSDDocument::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303675)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-303681"></a>

## UAssetDefinition_PSDDocument::GetAssetColor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_PSDDocument::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303676)

<a id="sym-303682"></a>

## UAssetDefinition_PSDDocument::GetAssetClass

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_PSDDocument::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303677)

<a id="sym-303683"></a>

## UAssetDefinition_PSDDocument::GetAssetCategories

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PSDDocument::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303678)

<a id="sym-303684"></a>

## UAssetDefinition_PSDDocument::CanImport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/AssetDefinition_PSDDocument.h, строка 21 · prototype

```
bool UAssetDefinition_PSDDocument::CanImport() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303679)

<a id="sym-303685"></a>

## UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDActorCustomization.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FPSDActorCustomization>()
```

<a id="sym-303686"></a>

## UE::PSDImporterEditor::FPSDActorCustomization::CustomizeDetails

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDActorCustomization.cpp, строка 18 · function

```
void UE::PSDImporterEditor::FPSDActorCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 18–22

```
20 Вызывает InDetailBuilder.EditCategory(TEXT("PSD"), LOCTEXT("PSD", "PSD")) .SetSortOrder(2000)
```

<a id="sym-303687"></a>

## UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDActorCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0304.md#sym-303685)

<a id="sym-303688"></a>

## UE::PSDImporterEditor::FPSDActorCustomization::CustomizeDetails

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDActorCustomization.h, строка 18 · prototype

```
void UE::PSDImporterEditor::FPSDActorCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0304.md#sym-303686)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-303689"></a>

## UE::PSDImporterEditor::Private::GetTextureFromHandle

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 27 · function

```
UTexture2D * UE::PSDImporterEditor::Private::GetTextureFromHandle(const TSharedPtr<IPropertyHandle> & InHandle)
```

AST · строки 27–46

```
29 Если (InHandle.IsValid())
31   Объявляет — UObject* Object = nullptr;
33   Если (InHandle->GetValue(Object) == FPropertyAccess::Success)
35     Если (UTexture2D* Texture = Cast<UTexture2D>(Object))
37       Если (Texture->GetSizeX() > 0)
39         Возвращает Texture
45 Возвращает nullptr
```

<a id="sym-303690"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::MakeInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 49 · function

```
TSharedRef<IPropertyTypeCustomization> UE::PSDImporterEditor::FPSDLayerCustomization::MakeInstance()
```

Границы Ctags · строки 49–52

```
51 Возвращает MakeShared<FPSDLayerCustomization>()
```

<a id="sym-303691"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::FPSDLayerCustomization

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 54 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::FPSDLayerCustomization()
```

Границы Ctags · строки 54–60

```
59 Записывает в LayerThumbnailBrush значение MakeShared<FSlateBrush>()
```

<a id="sym-303692"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 62 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

Границы Ctags · строки 62–541

```
65 Объявляет — constexpr int32 MinThumbnailSize = 48;
69 Записывает в LayerHandle значение InPropertyHandle
71 Объявляет — FSimpleDelegate OnThumbnailChangedDelegate = FSimpleDelegate::CreateSP(this, &FPSDLayerCustomization::OnThumbnailChanged);
72 Записывает в ThumbnailHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, ThumbnailTexture))
73 Вызывает ThumbnailHandle->SetOnPropertyValueChanged(OnThumbnailChangedDelegate)
74 Вызывает ThumbnailHandle->SetOnChildPropertyValueChanged(OnThumbnailChangedDelegate)
76 Объявляет — FSimpleDelegate OnTextureChangedDelegate = FSimpleDelegate::CreateSP(this, &FPSDLayerCustomization::OnLayerTextureChanged);
77 Записывает в LayerTextureHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, Texture))
78 Вызывает LayerTextureHandle->SetOnPropertyValueChanged(OnTextureChangedDelegate)
79 Вызывает LayerTextureHandle->SetOnChildPropertyValueChanged(OnTextureChangedDelegate)
81 Объявляет — FSimpleDelegate OnMaskChangedDelegate = FSimpleDelegate::CreateSP(this, &FPSDLayerCustomization::OnMaskTextureChanged);
82 Записывает в MaskTextureHandle значение InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, Mask))
83 Вызывает MaskTextureHandle->SetOnPropertyValueChanged(OnMaskChangedDelegate)
84 Вызывает MaskTextureHandle->SetOnChildPropertyValueChanged(OnMaskChangedDelegate)
87 Объявляет — FPSDFileLayer* Layer = GetLayer();
89 Если (!Layer)
91   Завершает вызов без значения
95 Объявляет — const FIntRect Bounds = Layer->Bounds;
96 Объявляет — const FIntRect MaskBounds = Layer->MaskBounds;
97 Объявляет — const bool bHasMask = Layer->HasMask();
99 Объявляет — TSharedPtr<IPropertyHandle> ImportOperationHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, ImportOperation));
100 Объявляет — TSharedPtr<IPropertyHandle> VisibilityHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, bIsVisible));
101 Объявляет — TSharedPtr<IPropertyHandle> NameHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, Id))->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayerId, Name));
102 Объявляет — TSharedPtr<IPropertyHandle> BlendModeHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, BlendMode));
103 Объявляет — TSharedPtr<IPropertyHandle> OpacityHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, Opacity));
104 Объявляет — TSharedPtr<IPropertyHandle> ClippingHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FPSDFileLayer, Clipping));
107 Объявляет — FMargin Padding(4, 0);
108 Объявляет — double IndentWidth = 0.0;
111 Объявляет — static const FName NAME_VisibleBrush = TEXT("Level.VisibleIcon16x");
112 Объявляет — static const FName NAME_NotVisibleBrush = TEXT("Level.NotVisibleIcon16x");
114 Записывает в VisibleBrush значение FAppStyle::Get().GetBrush(NAME_VisibleBrush)
115 Записывает в NotVisibleBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleBrush)
117 Объявляет — double IndentSpacing = 20.0;
118 Объявляет — int32 IndentLevel = 0;
120 Если (Layer && Layer->ParentId.IsSet())
122   Операция — ++IndentLevel
125 Записывает в IndentWidth значение IndentSpacing * IndentLevel
129 Если (UMaterialInterface* ThumbnailMaterial = Cast<UMaterialInterface>(ThumbnailMaterialPath.TryLoad()))
131   Записывает в LayerThumbnailMID значение UMaterialInstanceDynamic::Create(ThumbnailMaterial, GetTransientPackage())
132   Записывает в LayerThumbnailBrush значение MakeShared<FSlateMaterialBrush>(*LayerThumbnailMID, FVector2D(MinThumbnailSize, MinThumbnailSize))
134   Записывает в LayerToolTipThumbnailMID значение UMaterialInstanceDynamic::Create(ThumbnailMaterial, GetTransientPackage())
135   Записывает в LayerToolTipThumbnailBrush значение MakeShared<FSlateMaterialBrush>(*LayerToolTipThumbnailMID, FVector2D(MinThumbnailSize, MinThumbnailSize))
137   Если (bHasMask)
139     Записывает в MaskThumbnailMID значение UMaterialInstanceDynamic::Create(ThumbnailMaterial, GetTransientPackage())
140     Записывает в MaskThumbnailBrush значение MakeShared<FSlateMaterialBrush>(*MaskThumbnailMID, FVector2D(MinThumbnailSize, MinThumbnailSize))
142     Записывает в MaskToolTipThumbnailMID значение UMaterialInstanceDynamic::Create(ThumbnailMaterial, GetTransientPackage())
143     Записывает в MaskToolTipThumbnailBrush значение MakeShared<FSlateMaterialBrush>(*MaskToolTipThumbnailMID, FVector2D(MinThumbnailSize, MinThumbnailSize))
146 Иначе
148   Вызывает UE_LOGF(LogPSDImporterEditor, Warning, "ThumbnailMaterial could not be loaded from path: '%ls'", *ThumbnailMaterialPath.ToString())
153 Если (UTexture2D* ThumbnailTexture = Private::GetTextureFromHandle(ThumbnailHandle))
155   Вызывает UpdateLayerThumbnail(ThumbnailTexture)
158 Если (bHasMask)
160   Если (UTexture2D* MaskTexture = Private::GetTextureFromHandle(MaskTextureHandle))
162     Вызывает UpdateMaskThumbnail(MaskTexture)
167 Если (Layer)
169   Вызывает UpdateLayerToolTipThumbnail(Layer->Texture.LoadSynchronous())
171   Если (bHasMask)
173     Вызывает UpdateMaskToolTipThumbnail(Layer->Mask.LoadSynchronous())
178 Объявляет — TSharedPtr<SToolTip> LayerToolTipWidget = SNew(SToolTip) .BorderImage(FAppStyle::Get().GetBrush("ToolTip.Background")) .TextMargin(2.f) [ SNew(SImage) .Visibility(this, &FPSDLayerCustomization::GetToolTipLayerThumbnailVisibility) .Image(this, &FPSDLayerCustomization::GetToolTipLayerThumbnailBrush) ];
187 Объявляет — TSharedPtr<SToolTip> MaskToolTipWidget;
189 Если (bHasMask)
191   Записывает в MaskToolTipWidget значение SNew(SToolTip) .BorderImage(FAppStyle::Get().GetBrush("ToolTip.Background")) .TextMargin(2.f) [ SNew(SImage) .Visibility(this, &FPSDLayerCustomization::GetToolTipMaskThumbnailVisibility) .Image(this, &FPSDLayerCustomization::GetToolTipMaskThumbnailBrush) ]
201 Операция — InHeaderRow.WholeRowContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(Padding) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .IsEnabled(false) .Image(this, &FPSDLayerCustomization::GetVisibilityBrush) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(IndentWidth, 0)) ] + SHorizontalBox::Slot() .Padding(Padding) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(FOnClicked::CreateLambda([WeakThis = SharedThis(this).ToWeakPtr()] { if (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin()) { if (const FPSDFileLayer* InLayer = StrongThis->GetLayer()) { Private::SelectLayerTextureAsset(*InLayer); return FReply::Handled(); } } return FReply::Unhandled(); })) .Content() [ SNew(SBox) .WidthOverride(50.f) .HeightOverride(50.f) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .ToolTip(LayerToolTipWidget) .Image(this, &FPSDLayerCustomization::GetLayerThumbnailBrush) .ColorAndOpacity(TAttribute<FSlateColor>::CreateLambda([WeakThis = SharedThis(this).ToWeakPtr(), GetTextureFromHandle = Private::GetTextureFromHandle]() { FLinearColor Result = FLinearColor::White; Result.A = 0.0; if (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin()) { if (UTexture2D* ThumbnailTexture = GetTextureFromHandle(StrongThis->ThumbnailHandle)) { Result.A = ThumbnailTexture ? 1.0 : 0.0; } } return Result; })) ] ] ] + SHorizontalBox::Slot() .Padding(Padding) .AutoWidth() [ SNew(SButton) .Visibility(bHasMask ? EVisibility::Visible : EVisibility::Hidden) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(FOnClicked::CreateLambda([WeakThis = SharedThis(this).ToWeakPtr()] { if (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin()) { if (const FPSDFileLayer* InLayer = StrongThis->GetLayer()) { Private::SelectMaskTextureAsset(*InLayer); return FReply::Handled(); } } return FReply::Unhandled(); })) .Content() [ SNew(SBox) .WidthOverride(50.f) .HeightOverride(50.f) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .ToolTip(MaskToolTipWidget) .Image(this, &FPSDLayerCustomization::GetMaskThumbnailBrush) .ColorAndOpacity(TAttribute<FSlateColor>::CreateLambda([WeakThis = SharedThis(this).ToWeakPtr(), GetTextureFromHandle = Private::GetTextureFromHandle]() { FLinearColor Result = FLinearColor::White; Result.A = 0.0; if (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin()) { if (UTexture2D* ThumbnailTexture = GetTextureFromHandle(StrongThis->ThumbnailHandle)) { Result.A = ThumbnailTexture ? 1.0 : 0.0; } } return Result; })) ] ] ] + SHorizontalBox::Slot() .MaxWidth(240 - IndentWidth) .Padding(Padding) [ NameHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MaxWidth(120) .Padding(Padding) [ BlendModeHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MaxWidth(60) .Padding(Padding) [ OpacityHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .MaxWidth(60) .Padding(Padding) [ ClippingHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(Padding) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SVerticalBox)+ SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(INVTEXT("-")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Base", "Base:")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ bHasMask ? SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Mask", "Mask:")) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .MaxWidth(75.f) .Padding(Padding) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Position", "Position")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format( LOCTEXT("PositionFormat", "{0}, {1}"), FText::AsNumber(Bounds.Min.X), FText::AsNumber(Bounds.Min.Y) )) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ bHasMask ? SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format( LOCTEXT("PositionFormat", "{0}, {1}"), FText::AsNumber(MaskBounds.Min.X), FText::AsNumber(MaskBounds.Min.Y) )) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .MaxWidth(75.f) .Padding(Padding) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Size", "Size")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format( LOCTEXT("SizeFormat", "{0} x {1}"), FText::AsNumber(Bounds.Max.X - Bounds.Min.X), FText::AsNumber(Bounds.Max.Y - Bounds.Min.Y) )) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ bHasMask ? SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::Format( LOCTEXT("SizeFormat", "{0} x {1}"), FText::AsNumber(MaskBounds.Max.X - MaskBounds.Min.X), FText::AsNumber(MaskBounds.Max.Y - MaskBounds.Min.Y) )) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .MaxWidth(75.f) .Padding(Padding) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("Default", "Default:")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(INVTEXT("-")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Left) [ bHasMask ? SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(FText::AsNumber(Layer->MaskDefaultValue)) : SNullWidget::NullWidget ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoWidth() .MaxWidth(240) [ SNew(SProgressBar) .Visibility(TAttribute<EVisibility>::CreateLambda([WeakThis = SharedThis(this).ToWeakPtr()]() { if (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin()) { return StrongThis->IsLoading() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; })) .Percent(0.2) ] + SHorizontalBox::Slot() .MaxWidth(120) [ ImportOperationHandle->CreatePropertyValueWidget() ] ] ]
```

<a id="sym-303693"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0102

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 234 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0102
```

Лямбда AST · строки 234–245

```
233 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
235 Если (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin())
237   Если (const FPSDFileLayer* InLayer = StrongThis->GetLayer())
239     Вызывает Private::SelectLayerTextureAsset(*InLayer)
240     Возвращает FReply::Handled()
244 Возвращает FReply::Unhandled()
```

<a id="sym-303694"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0202

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 258 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0202()
```

Лямбда AST · строки 258–271

```
257 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), GetTextureFromHandle = Private::GetTextureFromHandle]
259 Объявляет — FLinearColor Result = FLinearColor::White;
260 Записывает в Result.A значение 0.0
262 Если (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin())
264   Если (UTexture2D* ThumbnailTexture = GetTextureFromHandle(StrongThis->ThumbnailHandle))
266     Записывает в Result.A значение ThumbnailTexture ? 1.0 : 0.0
270 Возвращает Result
```

<a id="sym-303695"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0302

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 284 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0302
```

Лямбда AST · строки 284–295

```
283 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
285 Если (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin())
287   Если (const FPSDFileLayer* InLayer = StrongThis->GetLayer())
289     Вызывает Private::SelectMaskTextureAsset(*InLayer)
290     Возвращает FReply::Handled()
294 Возвращает FReply::Unhandled()
```

<a id="sym-303696"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0402

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 308 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0402()
```

Лямбда AST · строки 308–321

```
307 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), GetTextureFromHandle = Private::GetTextureFromHandle]
309 Объявляет — FLinearColor Result = FLinearColor::White;
310 Записывает в Result.A значение 0.0
312 Если (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin())
314   Если (UTexture2D* ThumbnailTexture = GetTextureFromHandle(StrongThis->ThumbnailHandle))
316     Записывает в Result.A значение ThumbnailTexture ? 1.0 : 0.0
320 Возвращает Result
```

<a id="sym-303697"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0502

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 522 · function

```
UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader::__anondf3e7f3d0502()
```

Лямбда AST · строки 522–530

```
521 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr()]
523 Если (TSharedPtr<FPSDLayerCustomization> StrongThis = WeakThis.Pin())
525   Возвращает StrongThis->IsLoading() ? EVisibility::Visible : EVisibility::Collapsed
529 Возвращает EVisibility::Collapsed
```

<a id="sym-303698"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::AddReferencedObjects

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 543 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::AddReferencedObjects(FReferenceCollector & InCollector)
```

Границы Ctags · строки 543–549

```
545 Вызывает InCollector.AddReferencedObject(LayerThumbnailMID)
546 Вызывает InCollector.AddReferencedObject(LayerToolTipThumbnailMID)
547 Вызывает InCollector.AddReferencedObject(MaskThumbnailMID)
548 Вызывает InCollector.AddReferencedObject(MaskToolTipThumbnailMID)
```

<a id="sym-303699"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetReferencerName

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 551 · function

```
FString UE::PSDImporterEditor::FPSDLayerCustomization::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPSDLayerCustomization". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 551–554

```
553 Возвращает TEXT("FPSDLayerCustomization")
```

<a id="sym-303700"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnThumbnailChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 556 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnThumbnailChanged()
```

Границы Ctags · строки 556–562

```
558 Если (UTexture2D* Texture = Private::GetTextureFromHandle(ThumbnailHandle))
560   Вызывает UpdateLayerThumbnail(Texture)
```

<a id="sym-303701"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnLayerTextureChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 564 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnLayerTextureChanged()
```

Границы Ctags · строки 564–570

```
566 Если (UTexture2D* Texture = Private::GetTextureFromHandle(LayerTextureHandle))
568   Вызывает UpdateLayerToolTipThumbnail(Texture)
```

<a id="sym-303702"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnMaskTextureChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 572 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnMaskTextureChanged()
```

Границы Ctags · строки 572–578

```
574 Если (UTexture2D* Texture = Private::GetTextureFromHandle(MaskTextureHandle))
576   Вызывает UpdateLayerToolTipThumbnail(Texture)
```

<a id="sym-303703"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 580 · function

```
FPSDFileLayer * UE::PSDImporterEditor::FPSDLayerCustomization::GetLayer() const
```

Границы Ctags · строки 580–593

```
582 Если (LayerHandle.IsValid())
584   Объявляет — void* Data;
586   Если (LayerHandle->GetValueData(Data) == FPropertyAccess::Success)
588     Возвращает static_cast<FPSDFileLayer*>(Data)
592 Возвращает nullptr
```

<a id="sym-303704"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetVisibilityBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 595 · function

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetVisibilityBrush() const
```

Границы Ctags · строки 595–603

```
597 Если (const FPSDFileLayer* Layer = GetLayer())
599   Возвращает Layer->bIsVisible ? VisibleBrush : NotVisibleBrush
602 Возвращает VisibleBrush
```

<a id="sym-303705"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetLayerThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 605 · function

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetLayerThumbnailBrush() const
```

Границы Ctags · строки 605–613

```
607 Если (LayerThumbnailBrush.IsValid())
609   Возвращает LayerThumbnailBrush.Get()
612 Возвращает nullptr
```

<a id="sym-303706"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailVisibility

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 615 · function

```
EVisibility UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailVisibility() const
```

Границы Ctags · строки 615–618

```
617 Возвращает LayerToolTipThumbnailBrush.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-303707"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 620 · function

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailBrush() const
```

Границы Ctags · строки 620–628

```
622 Если (LayerToolTipThumbnailBrush.IsValid())
624   Возвращает LayerToolTipThumbnailBrush.Get()
627 Возвращает nullptr
```

<a id="sym-303708"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetMaskThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 630 · function

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetMaskThumbnailBrush() const
```

Границы Ctags · строки 630–638

```
632 Если (MaskThumbnailBrush.IsValid())
634   Возвращает MaskThumbnailBrush.Get()
637 Возвращает nullptr
```

<a id="sym-303709"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailVisibility

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 640 · function

```
EVisibility UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailVisibility() const
```

Границы Ctags · строки 640–643

```
642 Возвращает MaskToolTipThumbnailBrush.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-303710"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 645 · function

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailBrush() const
```

Границы Ctags · строки 645–653

```
647 Если (MaskToolTipThumbnailBrush.IsValid())
649   Возвращает MaskToolTipThumbnailBrush.Get()
652 Возвращает nullptr
```

<a id="sym-303711"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 655 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerThumbnail(UTexture2D * InTexture)
```

Передаёт управление UpdateThumbnailInternal с аргументами InTexture, LayerThumbnailMID, LayerThumbnailBrush. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 655–658

```
657 Вызывает UpdateThumbnailInternal(InTexture, LayerThumbnailMID, LayerThumbnailBrush)
```

<a id="sym-303712"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerToolTipThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 660 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerToolTipThumbnail(UTexture2D * InTexture)
```

Границы Ctags · строки 660–664

```
662 Объявляет — constexpr int32 ToolTipThumbnailSize = 256;
663 Вызывает UpdateThumbnailInternal(InTexture, LayerToolTipThumbnailMID, LayerToolTipThumbnailBrush, ToolTipThumbnailSize)
```

<a id="sym-303713"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 666 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskThumbnail(UTexture2D * InTexture)
```

Передаёт управление UpdateThumbnailInternal с аргументами InTexture, MaskThumbnailMID, MaskThumbnailBrush. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 666–669

```
668 Вызывает UpdateThumbnailInternal(InTexture, MaskThumbnailMID, MaskThumbnailBrush)
```

<a id="sym-303714"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskToolTipThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 671 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskToolTipThumbnail(UTexture2D * InTexture)
```

Границы Ctags · строки 671–675

```
673 Объявляет — constexpr int32 ToolTipThumbnailSize = 256;
674 Вызывает UpdateThumbnailInternal(InTexture, MaskToolTipThumbnailMID, MaskToolTipThumbnailBrush, ToolTipThumbnailSize)
```

<a id="sym-303715"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateThumbnailInternal

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 677 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateThumbnailInternal(UTexture2D * InTexture,UMaterialInstanceDynamic * InMID,const TSharedPtr<FSlateBrush> & InBrush,TOptional<int32> InMaxSize)
```

Границы Ctags · строки 677–706

```
679 Если (!ensure(InBrush.IsValid()))
681   Завершает вызов без значения
684 Объявляет — FVector2D ThumbnailSize(Private::DefaultThumbnailSize, Private::DefaultThumbnailSize);
685 Если (!InTexture)
687   Записывает в InTexture значение nullptr
689 Иначе
691   Записывает в ThumbnailSize значение FVector2D(InTexture->GetImportedSize().X, InTexture->GetImportedSize().Y)
694 Если (InMaxSize.IsSet())
696   Объявляет — const int32 MaxSize = InMaxSize.GetValue();
697   Записывает в ThumbnailSize значение Private::FitMinClampMaxXY(ThumbnailSize, MaxSize, MaxSize)
700 Записывает в InBrush->ImageSize значение ThumbnailSize
702 Если (InMID != nullptr)
704   Вызывает InMID->SetTextureParameterValue(TEXT("Texture"), InTexture)
```

<a id="sym-303716"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::IsLoading

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.cpp, строка 708 · function

```
bool UE::PSDImporterEditor::FPSDLayerCustomization::IsLoading() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 708–711

```
710 Возвращает false
```

<a id="sym-303717"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::MakeInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::PSDImporterEditor::FPSDLayerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0304.md#sym-303690)

<a id="sym-303718"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::FPSDLayerCustomization

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 26 · prototype

```
UE::PSDImporterEditor::FPSDLayerCustomization::FPSDLayerCustomization()
```

[Разбор связанной реализации](symbols-0304.md#sym-303691)

<a id="sym-303719"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 29 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0304.md#sym-303692)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-303720"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeChildren

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 31 · function

```
void UE::PSDImporterEditor::FPSDLayerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-303721"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::AddReferencedObjects

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 36 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0304.md#sym-303698)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-303722"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetReferencerName

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 37 · prototype

```
FString UE::PSDImporterEditor::FPSDLayerCustomization::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303699)

<a id="sym-303723"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnThumbnailChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 41 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnThumbnailChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303700)

<a id="sym-303724"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnLayerTextureChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 42 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnLayerTextureChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303701)

<a id="sym-303725"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::OnMaskTextureChanged

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 43 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::OnMaskTextureChanged()
```

[Разбор связанной реализации](symbols-0304.md#sym-303702)

<a id="sym-303726"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 45 · prototype

```
FPSDFileLayer * UE::PSDImporterEditor::FPSDLayerCustomization::GetLayer() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303703)

<a id="sym-303727"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetVisibilityBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 47 · prototype

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetVisibilityBrush() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303704)

<a id="sym-303728"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetLayerThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 48 · prototype

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetLayerThumbnailBrush() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303705)

<a id="sym-303729"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailVisibility

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 49 · prototype

```
EVisibility UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailVisibility() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303706)

<a id="sym-303730"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 50 · prototype

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipLayerThumbnailBrush() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303707)

<a id="sym-303731"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetMaskThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 51 · prototype

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetMaskThumbnailBrush() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303708)

<a id="sym-303732"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailVisibility

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 52 · prototype

```
EVisibility UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailVisibility() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303709)

<a id="sym-303733"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailBrush

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 53 · prototype

```
const FSlateBrush * UE::PSDImporterEditor::FPSDLayerCustomization::GetToolTipMaskThumbnailBrush() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303710)

<a id="sym-303734"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 55 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerThumbnail(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0304.md#sym-303711)

<a id="sym-303735"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerToolTipThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 56 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateLayerToolTipThumbnail(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0304.md#sym-303712)

<a id="sym-303736"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 57 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskThumbnail(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0304.md#sym-303713)

<a id="sym-303737"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskToolTipThumbnail

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 58 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateMaskToolTipThumbnail(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0304.md#sym-303714)

<a id="sym-303738"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::UpdateThumbnailInternal

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 59 · prototype

```
void UE::PSDImporterEditor::FPSDLayerCustomization::UpdateThumbnailInternal(UTexture2D * InTexture,UMaterialInstanceDynamic * InMID,const TSharedPtr<FSlateBrush> & InBrush,TOptional<int32> InMaxSize={})
```

[Разбор связанной реализации](symbols-0304.md#sym-303715)

<a id="sym-303739"></a>

## UE::PSDImporterEditor::FPSDLayerCustomization::IsLoading

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Customizations/PSDLayerCustomization.h, строка 61 · prototype

```
bool UE::PSDImporterEditor::FPSDLayerCustomization::IsLoading() const
```

[Разбор связанной реализации](symbols-0304.md#sym-303716)

<a id="sym-303740"></a>

## UActorFactoryPSDDocument::UActorFactoryPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 12 · function

```
UActorFactoryPSDDocument::UActorFactoryPSDDocument()
```

AST · строки 12–17

```
14 Записывает в DisplayName значение LOCTEXT("PSDDocumentDisplayName", "PSD Document")
15 Записывает в NewActorClass значение UPSDDocument::StaticClass()
16 Записывает в bUseSurfaceOrientation значение true
```

<a id="sym-303741"></a>

## UActorFactoryPSDDocument::CanCreateActorFrom

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 19 · function

```
bool UActorFactoryPSDDocument::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 19–28

```
21 Если (!AssetData.IsValid() || !AssetData.IsInstanceOf(UPSDDocument::StaticClass()))
23   Записывает в OutErrorMsg значение LOCTEXT("NotPSDDocument", "A valid photoshop document was not selected.")
24   Возвращает false
27 Возвращает true
```

<a id="sym-303742"></a>

## UActorFactoryPSDDocument::GetDefaultActorClass

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 30 · function

```
UClass * UActorFactoryPSDDocument::GetDefaultActorClass(const FAssetData & AssetData)
```

Возвращает результат APSDQuadActor::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает APSDQuadActor::StaticClass()
```

<a id="sym-303743"></a>

## UActorFactoryPSDDocument::PostSpawnActor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 35 · function

```
void UActorFactoryPSDDocument::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 35–63

```
37 Объявляет — using namespace UE::PSDImporterEditor::Private;
39 Вызывает Super::PostSpawnActor(Asset, NewActor)
41 Если (NewActor->bIsEditorPreviewActor)
43   Вызывает NewActor->SetActorEnableCollision(false)
46 Объявляет — APSDQuadActor* QuadActor = Cast<APSDQuadActor>(NewActor);
48 Если (!QuadActor)
50   Завершает вызов без значения
53 Вызывает QuadActor->SetActorScale3D(FVector(InitialScale, InitialScale, InitialScale))
55 Если (!QuadActor->GetPSDDocument())
57   Если (UPSDDocument* PSDDocument = Cast<UPSDDocument>(Asset))
59     Вызывает QuadActor->SetPSDDocument(*PSDDocument)
60     Вызывает GetMutableDefault<UPSDQuadsFactory>()->CreateQuads(*QuadActor)
```

<a id="sym-303744"></a>

## UActorFactoryPSDDocument::GetAssetFromActorInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 65 · function

```
UObject * UActorFactoryPSDDocument::GetAssetFromActorInstance(AActor * Instance)
```

AST · строки 65–72

```
67 Вызывает check(Instance->IsA(NewActorClass))
68 Объявляет — APSDQuadActor* QuadActor = CastChecked<APSDQuadActor>(Instance);
70 Вызывает check(QuadActor->GetPSDDocument())
71 Возвращает QuadActor->GetPSDDocument()
```

<a id="sym-303745"></a>

## UActorFactoryPSDDocument::AlignObjectToSurfaceNormal

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.cpp, строка 74 · function

```
FQuat UActorFactoryPSDDocument::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

AST · строки 74–78

```
77 Возвращает FindActorAlignmentRotation(ActorRotation, FVector(0.f, 0.f, 1.f), InSurfaceNormal)
```

<a id="sym-303746"></a>

## UActorFactoryPSDDocument::UActorFactoryPSDDocument

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 17 · prototype

```
UActorFactoryPSDDocument::UActorFactoryPSDDocument()
```

[Разбор связанной реализации](symbols-0304.md#sym-303740)

<a id="sym-303747"></a>

## UActorFactoryPSDDocument::CanCreateActorFrom

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 20 · prototype

```
bool UActorFactoryPSDDocument::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0304.md#sym-303741)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-303748"></a>

## UActorFactoryPSDDocument::GetDefaultActorClass

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 21 · prototype

```
UClass * UActorFactoryPSDDocument::GetDefaultActorClass(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0304.md#sym-303742)

<a id="sym-303749"></a>

## UActorFactoryPSDDocument::PostSpawnActor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 22 · prototype

```
void UActorFactoryPSDDocument::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0304.md#sym-303743)

<a id="sym-303750"></a>

## UActorFactoryPSDDocument::GetAssetFromActorInstance

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 23 · prototype

```
UObject * UActorFactoryPSDDocument::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0304.md#sym-303744)

<a id="sym-303751"></a>

## UActorFactoryPSDDocument::AlignObjectToSurfaceNormal

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/ActorFactoryPSDDocument.h, строка 24 · prototype

```
FQuat UActorFactoryPSDDocument::AlignObjectToSurfaceNormal(const FVector & InSurfaceNormal,const FQuat & ActorRotation) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303745)

<a id="sym-303752"></a>

## UPSDDocumentImportFactory::UPSDDocumentImportFactory

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 16 · function

```
UPSDDocumentImportFactory::UPSDDocumentImportFactory()
```

AST · строки 16–27

```
18 Записывает в SupportedClass значение UPSDDocument::StaticClass()
20 Вызывает Formats.Add(TEXT("psd;PSD"))
23 Записывает в bCreateNew значение bText = false
24 Записывает в bEditAfterNew значение true
25 Записывает в bEditorImport значение true
26 Обновляет ImportPriority операцией += с 100
```

<a id="sym-303753"></a>

## UPSDDocumentImportFactory::FactoryCreateFile

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 29 · function

```
UObject * UPSDDocumentImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParams,FFeedbackContext * InWarn,bool & bInOutOperationCanceled)
```

AST · строки 29–56

```
32 Объявляет — UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>();
33 Вызывает check(ImportSubsystem)
35 Если (!ensureAlways(InClass == UPSDDocument::StaticClass()))
37   Возвращает nullptr
40 Объявляет — UPSDDocument* NewObjectAsset = NewObject<UPSDDocument>(InParent, InClass, InName, InFlags | RF_Transactional);
41 Вызывает NewObjectAsset->AssetImportData->AddFileName(InFilename, 0)
43 Если (UPSDImporterEditorSettings* Settings = UPSDImporterEditorSettings::Get())
45   Записывает в NewObjectAsset->bImportInvisibleLayers значение Settings->bImportInvisibleLayers
46   Записывает в NewObjectAsset->bResizeLayersToDocument значение Settings->bResizeLayersToDocument
47   Записывает в NewObjectAsset->bLayersResizedOnImport значение NewObjectAsset->bResizeLayersToDocument
50 Если (Import(InFilename, NewObjectAsset))
52   Возвращает NewObjectAsset
55 Возвращает nullptr
```

<a id="sym-303754"></a>

## UPSDDocumentImportFactory::CanReimport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 58 · function

```
bool UPSDDocumentImportFactory::CanReimport(UObject * InObj,TArray<FString> & OutFilenames)
```

AST · строки 58–71

```
60 Если (const UPSDDocument* Document = Cast<UPSDDocument>(InObj))
62   Если (Document->AssetImportData)
64     Вызывает Document->AssetImportData->ExtractFilenames(OutFilenames)
65     Объявляет — const FString Filename = Document->AssetImportData->GetFirstFilename();
66     Возвращает FPaths::GetExtension(Filename) == TEXT("psd")
70 Возвращает true
```

<a id="sym-303755"></a>

## UPSDDocumentImportFactory::SetReimportPaths

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 73 · function

```
void UPSDDocumentImportFactory::SetReimportPaths(UObject * InObj,const TArray<FString> & InNewReimportPaths)
```

AST · строки 73–87

```
75 Если (InNewReimportPaths.IsEmpty())
77   Завершает вызов без значения
80 Если (const UPSDDocument* Document = Cast<UPSDDocument>(InObj))
82   Если (FactoryCanImport(InNewReimportPaths[0]))
84     Вызывает Document->AssetImportData->UpdateFilenameOnly(InNewReimportPaths[0])
```

<a id="sym-303756"></a>

## UPSDDocumentImportFactory::Reimport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 89 · function

```
EReimportResult::Type UPSDDocumentImportFactory::Reimport(UObject * InObj)
```

AST · строки 89–103

```
91 Если (UPSDDocument* Document = Cast<UPSDDocument>(InObj))
93   Объявляет — const FString FilePath = Document->AssetImportData->GetFirstFilename();
94   Записывает в Document->bLayersResizedOnImport значение Document->bResizeLayersToDocument
96   Если (Import(FilePath, Document))
98     Возвращает EReimportResult::Succeeded
102 Возвращает EReimportResult::Failed
```

<a id="sym-303757"></a>

## UPSDDocumentImportFactory::Import

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.cpp, строка 105 · function

```
bool UPSDDocumentImportFactory::Import(const FString & InFilePath,UPSDDocument * InDocument)
```

AST · строки 105–118

```
107 Объявляет — const TSharedPtr<FPSDDocumentImportFactory_Visitors> Visitors = MakeShared<FPSDDocumentImportFactory_Visitors>(InFilePath, InDocument);
108 Объявляет — const TSharedRef<UE::PSDImporter::FPSDFileImporter> Importer = UE::PSDImporter::FPSDFileImporter::Make(InFilePath);
110 Объявляет — UE::PSDImporter::FPSDFileImporterOptions Options;
111 Записывает в Options.bResizeLayersToDocument значение InDocument->bResizeLayersToDocument
113 Объявляет — FScopedSlowTask SlowTask(1.f, LOCTEXT("ImportingPSDFile", "Importing PSD file..."));
114 Вызывает SlowTask.MakeDialog()
115 Вызывает SlowTask.EnterProgressFrame(1.f)
117 Возвращает Importer->Import(Visitors, Options)
```

<a id="sym-303758"></a>

## UPSDDocumentImportFactory::UPSDDocumentImportFactory

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 20 · prototype

```
UPSDDocumentImportFactory::UPSDDocumentImportFactory()
```

[Разбор связанной реализации](symbols-0304.md#sym-303752)

<a id="sym-303759"></a>

## UPSDDocumentImportFactory::FactoryCreateFile

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 23 · prototype

```
UObject * UPSDDocumentImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParams,FFeedbackContext * InWarn,bool & bInOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0304.md#sym-303753)

Комментарий исходника

```
~ Begin UFactory
```

<a id="sym-303760"></a>

## UPSDDocumentImportFactory::CanReimport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 28 · prototype

```
bool UPSDDocumentImportFactory::CanReimport(UObject * InObj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0304.md#sym-303754)

Комментарий исходника

```
~ Begin FReimportHandler
```

<a id="sym-303761"></a>

## UPSDDocumentImportFactory::SetReimportPaths

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 29 · prototype

```
void UPSDDocumentImportFactory::SetReimportPaths(UObject * InObj,const TArray<FString> & InNewReimportPaths)
```

[Разбор связанной реализации](symbols-0304.md#sym-303755)

<a id="sym-303762"></a>

## UPSDDocumentImportFactory::Reimport

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 30 · prototype

```
EReimportResult::Type UPSDDocumentImportFactory::Reimport(UObject * InObj)
```

[Разбор связанной реализации](symbols-0304.md#sym-303756)

<a id="sym-303763"></a>

## UPSDDocumentImportFactory::Import

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory.h, строка 34 · prototype

```
bool UPSDDocumentImportFactory::Import(const FString & InFilePath,UPSDDocument * InDocument)
```

[Разбор связанной реализации](symbols-0304.md#sym-303757)

<a id="sym-303764"></a>

## UE::PSDImporter::Private::Sanitize

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 23 · function

```
void UE::PSDImporter::Private::Sanitize(FString & OutPath,const FString & InInvalidChars,const FString::ElementType InReplaceWith)
```

AST · строки 23–37

```
26 Объявляет — FText OutError;
28 Если (FName::IsValidXName(OutPath, InInvalidChars, &OutError))
30   Завершает вызов без значения
33 Перебор — for (const FString::ElementType& InvalidChar : InInvalidChars)
35   Вызывает OutPath.ReplaceCharInline(InvalidChar, InReplaceWith, ESearchCase::CaseSensitive)
```

<a id="sym-303765"></a>

## UE::PSDImporter::Private::SanitizePackagePath

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 40 · function

```
void UE::PSDImporter::Private::SanitizePackagePath(FString & OutPath,FString::ElementType InReplaceWith=TEXT ('_'))
```

AST с фрагментами · строки 40–44

```
42 Вызывает FPaths::RemoveDuplicateSlashes(OutPath)
43 Возвращает Private::Sanitize(OutPath, INVALID_OBJECTPATH_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, InReplaceWith)
```

<a id="sym-303766"></a>

## UE::PSDImporter::Private::SanitizeAssetName

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 47 · function

```
void UE::PSDImporter::Private::SanitizeAssetName(FString & OutPath,FString::ElementType InReplaceWith=TEXT ('_'))
```

Возвращает результат Private::Sanitize с аргументами OutPath, INVALID_OBJECTNAME_CHARACTERS, InReplaceWith. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Private::Sanitize(OutPath, INVALID_OBJECTNAME_CHARACTERS, InReplaceWith)
```

<a id="sym-303767"></a>

## FPSDDocumentImportFactory_Visitors::FPSDDocumentImportFactory_Visitors

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 53 · function

```
FPSDDocumentImportFactory_Visitors::FPSDDocumentImportFactory_Visitors(const FString & InFilePath,UPSDDocument * InDocument)
```

AST · строки 53–60

```
54 Инициализирует — : FilePath(InFilePath) , Document(InDocument) , FileDocument(InDocument->FileDocument)
58 Записывает в OldLayers значение TSet<FPSDFileLayer>(InDocument->Layers)
59 Вызывает NewLayers.Reserve(InDocument->FileDocument.Layers.Num())
```

<a id="sym-303768"></a>

## FPSDDocumentImportFactory_Visitors::OnImportComplete

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 62 · function

```
void FPSDDocumentImportFactory_Visitors::OnImportComplete()
```

AST · строки 62–114

```
64 Объявляет — FString Unused;
65 Вызывает FPaths::Split(FilePath, Unused, Document->DocumentName, Unused)
67 Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
68 Вызывает check(EditorAssetSubsystem)
70 Объявляет — auto DeleteLayerTexture = [this, EditorAssetSubsystem](const FPSDFileLayer& InLayer) { FString LayerTexturePath; FString LayerTextureName; MakeAssetPath( Document->DocumentName, FString::Printf(TEXT("%s_%i"), *InLayer.Id.Name, InLayer.Id.Index), TEXT("T"), LayerTexturePath, LayerTextureName); if (EditorAssetSubsystem->DoesAssetExist(LayerTexturePath)) { LayerTexturePath = FPaths::Combine(LayerTexturePath, LayerTextureName); } if (!EditorAssetSubsystem->DeleteAsset(LayerTexturePath)) { UE_LOGF(LogPSDImporterEditor, Error, "Error deleting texture asset for layer."); } };
93 Записывает в OldLayers значение OldLayers.Difference(NewLayers)
94 Перебор — for (FPSDFileLayer& OldLayer : OldLayers)
96   Вызывает DeleteLayerTexture(OldLayer)
100 Перебор — for (FPSDFileLayer& NewLayer : NewLayers)
102   Если (NewLayer.ImportOperation == EPSDFileLayerImportOperation::Ignore)
104     Вызывает DeleteLayerTexture(NewLayer)
108 Записывает в FileDocument.Layers значение NewLayers
110 Записывает в Document->Size значение FIntPoint(FileDocument.Width, FileDocument.Height)
112 Записывает в Document->Layers значение FileDocument.Layers.Array()
113 Вызывает Document->Layers.Sort()
```

<a id="sym-303769"></a>

## FPSDDocumentImportFactory_Visitors::OnImportComplete::__anon8d115daf0102

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 71 · function

```
FPSDDocumentImportFactory_Visitors::OnImportComplete::__anon8d115daf0102(const FPSDFileLayer& InLayer)
```

Лямбда AST · строки 71–90

```
70 Захват лямбды — [this, EditorAssetSubsystem]
72 Объявляет — FString LayerTexturePath;
73 Объявляет — FString LayerTextureName;
74 Вызывает MakeAssetPath( Document->DocumentName, FString::Printf(TEXT("%s_%i"), *InLayer.Id.Name, InLayer.Id.Index), TEXT("T"), LayerTexturePath, LayerTextureName)
81 Если (EditorAssetSubsystem->DoesAssetExist(LayerTexturePath))
83   Записывает в LayerTexturePath значение FPaths::Combine(LayerTexturePath, LayerTextureName)
86 Если (!EditorAssetSubsystem->DeleteAsset(LayerTexturePath))
88   Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Error deleting texture asset for layer.")
```

<a id="sym-303770"></a>

## FPSDDocumentImportFactory_Visitors::OnImportHeader

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 116 · function

```
void FPSDDocumentImportFactory_Visitors::OnImportHeader(const FHeaderInputType & InHeader)
```

AST · строки 116–122

```
118 Записывает в FileDocument.Width значение InHeader.Width
119 Записывает в FileDocument.Height значение InHeader.Height
120 Записывает в FileDocument.Depth значение InHeader.Depth
121 Записывает в FileDocument.ColorMode значение FName(LexToString(InHeader.Mode))
```

<a id="sym-303771"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 124 · function

```
void FPSDDocumentImportFactory_Visitors::OnImportLayers(const FLayersInputType & InLayers)
```

Передаёт управление FileDocument.Layers.Reserve с аргументами InLayers.NumLayers. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает FileDocument.Layers.Reserve(InLayers.NumLayers)
```

<a id="sym-303772"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 129 · function

```
void FPSDDocumentImportFactory_Visitors::OnImportLayer(const FLayerInputType & InLayer,const FLayerInputType * InParentLayer,TFunction<TFuture<FImage> ()> InReadLayerData,TFunction<TFuture<FImage> ()> InReadMaskData)
```

AST · строки 129–339

```
132 Объявляет — FPSDFileLayer* Layer = OldLayers.Find(FPSDFileLayer(InLayer.Index, InLayer.LayerName, InLayer.bIsGroup ? EPSDFileLayerType::Group : EPSDFileLayerType::Any));
133 Если (!Layer)
135   Записывает в Layer значение new FPSDFileLayer()
138 Записывает в Layer->Bounds значение InLayer.Bounds
139 Записывает в Layer->Id значение FPSDFileLayerId(InLayer.Index, InLayer.LayerName)
140 Записывает в Layer->Opacity значение static_cast<double>(InLayer.Opacity) / 255
141 Записывает в Layer->Type значение InLayer.bIsGroup ? EPSDFileLayerType::Group : EPSDFileLayerType::Any
142 Записывает в Layer->bIsVisible значение EnumHasAnyFlags(InLayer.Flags, UE::PSDImporter::File::EPSDLayerFlags::Visible)
143 Записывает в Layer->BlendMode значение InLayer.BlendMode
144 Записывает в Layer->MaskBounds значение InLayer.MaskBounds
145 Записывает в Layer->MaskDefaultValue значение InLayer.MaskDefaultValue
146 Записывает в Layer->Clipping значение InLayer.Clipping
148 Если (InParentLayer)
150   Записывает в Layer->ParentId значение FPSDFileLayerId(InParentLayer->Index, InParentLayer->LayerName)
153 Если (InReadLayerData)
155   Объявляет — TFuture<FImage> LayerImageTask = InReadLayerData();
156   Вызывает LayerImageTask.Wait()
158   Объявляет — const FImage& InLayerImage = LayerImageTask.Get();
160   Если (InLayerImage.IsImageInfoValid() && !InLayerImage.RawData.IsEmpty())
165     Объявляет — TFunction<bool(const FPSDFileLayer* InLayerToCheck)> HasMergedParent;
166     Записывает в HasMergedParent значение [&](const FPSDFileLayer* InLayerToCheck) -> bool { if (!InLayerToCheck->ParentId.IsSet()) { return false; } if (const FPSDFileLayer* ParentLayer = NewLayers.Find(InLayerToCheck->ParentId.GetValue())) { if (ParentLayer->ImportOperation == EPSDFileLayerImportOperation::Ignore) { return false; } if (ParentLayer->ImportOperation == EPSDFileLayerImportOperation::ImportMerged && (ParentLayer->bIsVisible || Document->bImportInvisibleLayers)) { return true; } return HasMergedParent(ParentLayer); } return false; }
192     Если (Layer->ImportOperation != EPSDFileLayerImportOperation::Ignore && (Layer->bIsVisible || Document->bImportInvisibleLayers) && !HasMergedParent(Layer))
196       Объявляет — auto MakeValid = [](double& Value) { Value = FMath::IsNaN(Value) ? 0.0 : Value; };
201       Объявляет — UTexture2D* LayerTexture = Layer->Texture.LoadSynchronous();
202       Если (!LayerTexture || !LayerTexture->IsAsset())
204         Записывает в LayerTexture значение Cast<UTexture2D>( MakeAsset(UTexture2D::StaticClass(), Document->GetName(), FString::Printf(TEXT("%s_%i"), *Layer->Id.Name, Layer->Id.Index), TEXT("T")))
211       Если (!LayerTexture)
213         Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Error creating texture for layer")
215       Иначе
217         Записывает в Layer->Texture значение LayerTexture
219         Вызывает LayerTexture->PreEditChange(nullptr)
220         Вызывает LayerTexture->Source.Init(InLayerImage)
221         Вызывает LayerTexture->Source.Compress()
223         Объявляет — UPSDLayerTextureUserData* LayerTextureUserData = LayerTexture->GetAssetUserData<UPSDLayerTextureUserData>();
224         Если (!LayerTextureUserData)
226           Записывает в LayerTextureUserData значение NewObject<UPSDLayerTextureUserData>(LayerTexture, NAME_None, RF_Public | RF_Transactional)
227           Вызывает LayerTexture->AddAssetUserData(LayerTextureUserData)
230         Записывает в LayerTextureUserData->LayerId значение Layer->Id
232         Записывает в LayerTextureUserData->NormalizedBounds значение FBox2D(FVector2d(Layer->Bounds.Min) / Document->Size, FVector2d(Layer->Bounds.Max) / Document->Size)
234         Вызывает MakeValid(LayerTextureUserData->NormalizedBounds.Min.X)
235         Вызывает MakeValid(LayerTextureUserData->NormalizedBounds.Min.Y)
236         Вызывает MakeValid(LayerTextureUserData->NormalizedBounds.Max.X)
237         Вызывает MakeValid(LayerTextureUserData->NormalizedBounds.Max.Y)
239         Записывает в LayerTextureUserData->PixelBounds значение Layer->Bounds
241         Вызывает LayerTexture->PostEditChange()
244       Если (InReadMaskData)
246         Объявляет — TFuture<FImage> LayerMaskTask = InReadMaskData();
247         Вызывает LayerMaskTask.Wait()
249         Объявляет — const FImage& InMaskImage = LayerMaskTask.Get();
251         Если (InMaskImage.GetWidth() > 0 && InMaskImage.GetHeight() > 0)
253           Объявляет — UTexture2D* MaskTexture = Layer->Mask.LoadSynchronous();
254           Если (!MaskTexture || !MaskTexture->IsAsset())
256             Записывает в MaskTexture значение Cast<UTexture2D>( MakeAsset(UTexture2D::StaticClass(), Document->GetName(), FString::Printf(TEXT("%s_%i_Mask"), *Layer->Id.Name, Layer->Id.Index), TEXT("T")))
263           Если (!MaskTexture)
265             Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Error creating mask texture for layer")
267           Иначе
269             Записывает в Layer->Mask значение MaskTexture
271             Вызывает MaskTexture->PreEditChange(nullptr)
272             Вызывает MaskTexture->Source.Init(InMaskImage)
273             Вызывает MaskTexture->Source.Compress()
275             Объявляет — UPSDLayerTextureUserData* MaskTextureUserData = MaskTexture->GetAssetUserData<UPSDLayerTextureUserData>();
276             Если (!MaskTextureUserData)
278               Записывает в MaskTextureUserData значение NewObject<UPSDLayerTextureUserData>(MaskTexture, NAME_None, RF_Public | RF_Transactional)
279               Вызывает MaskTexture->AddAssetUserData(MaskTextureUserData)
282             Записывает в MaskTextureUserData->LayerId значение Layer->Id
284             Записывает в MaskTextureUserData->NormalizedBounds значение FBox2D(FVector2d(Layer->MaskBounds.Min) / Document->Size, FVector2d(Layer->MaskBounds.Max) / Document->Size)
286             Вызывает MakeValid(MaskTextureUserData->NormalizedBounds.Min.X)
287             Вызывает MakeValid(MaskTextureUserData->NormalizedBounds.Min.Y)
288             Вызывает MakeValid(MaskTextureUserData->NormalizedBounds.Max.X)
289             Вызывает MakeValid(MaskTextureUserData->NormalizedBounds.Max.Y)
291             Записывает в MaskTextureUserData->PixelBounds значение Layer->Bounds
293             Вызывает MaskTexture->PostEditChange()
302     Объявляет — constexpr int32 MinThumbnailSize = 48;
303     Объявляет — constexpr int32 MaxThumbnailSize = 256;
305     Объявляет — const FIntPoint ThumbnailSize = UE::PSDImporterEditor::Private::FitMinClampMaxXY( FIntPoint(InLayerImage.GetWidth(), InLayerImage.GetHeight()), MinThumbnailSize, MaxThumbnailSize );
311     Объявляет — FImage ThumbnailImage;
312     Вызывает ThumbnailImage.Init(ThumbnailSize.X, ThumbnailSize.Y, ERawImageFormat::BGRA8, InLayerImage.GetGammaSpace())
314     Если (ThumbnailImage.GetNumPixels() > 0)
316       Вызывает InLayerImage.ResizeTo( ThumbnailImage, ThumbnailSize.X, ThumbnailSize.Y, InLayerImage.Format, InLayerImage.GetGammaSpace())
323       Объявляет — UTexture2D* ThumbnailTexture = Layer->ThumbnailTexture;
324       Если (!Layer->ThumbnailTexture)
326         Записывает в ThumbnailTexture значение Layer->ThumbnailTexture = NewObject<UTexture2D>(Document.Get())
329       Вызывает ThumbnailTexture->PreEditChange(nullptr)
330       Вызывает ThumbnailTexture->Source.Init(ThumbnailImage)
331       Вызывает ThumbnailTexture->Source.Compress()
332       Вызывает ThumbnailTexture->PostEditChange()
338 Вызывает NewLayers.Add(MoveTemp(*Layer))
```

<a id="sym-303773"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayer::__anon8d115daf0202

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 167 · function

```
bool FPSDDocumentImportFactory_Visitors::OnImportLayer::__anon8d115daf0202(const FPSDFileLayer* InLayerToCheck)
```

Лямбда AST · строки 167–190

```
166 Захват лямбды — [&]
168 Если (!InLayerToCheck->ParentId.IsSet())
170   Возвращает false
173 Если (const FPSDFileLayer* ParentLayer = NewLayers.Find(InLayerToCheck->ParentId.GetValue()))
175   Если (ParentLayer->ImportOperation == EPSDFileLayerImportOperation::Ignore)
177     Возвращает false
180   Если (ParentLayer->ImportOperation == EPSDFileLayerImportOperation::ImportMerged && (ParentLayer->bIsVisible || Document->bImportInvisibleLayers))
183     Возвращает true
186   Возвращает HasMergedParent(ParentLayer)
189 Возвращает false
```

<a id="sym-303774"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayer::__anon8d115daf0302

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 197 · function

```
FPSDDocumentImportFactory_Visitors::OnImportLayer::__anon8d115daf0302(double& Value)
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — []
198 Записывает в Value значение FMath::IsNaN(Value) ? 0.0 : Value
```

<a id="sym-303775"></a>

## FPSDDocumentImportFactory_Visitors::MakeAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 341 · function

```
UObject * FPSDDocumentImportFactory_Visitors::MakeAsset(UClass * InClass,const FString & InDocumentName,const FString & InAssetName,const FString & InAssetPrefix)
```

AST · строки 341–377

```
343 Если (!Document.IsValid())
345   Возвращает nullptr
348 Объявляет — using namespace UE::PSDImporter::Private;
350 Объявляет — FString BasePath;
351 Объявляет — FString AssetName;
352 Вызывает MakeAssetPath(InDocumentName, InAssetName, InAssetPrefix, BasePath, AssetName)
354 Вызывает SanitizePackagePath(BasePath)
355 Вызывает SanitizeAssetName(AssetName)
357 Объявляет — FString AssetPath = BasePath / AssetName + TEXT(".") + AssetName;
358 Объявляет — const bool bAlreadyImported = ImportedAssets.Contains(AssetPath);
359 Вызывает ImportedAssets.Add(AssetPath)
363 Если (bAlreadyImported)
365   Объявляет — TSoftObjectPtr<UObject> ExistingObjectPtr = TSoftObjectPtr<UObject>(FSoftObjectPath(*AssetPath));
367   Если (UObject* ExistingObject = ExistingObjectPtr.LoadSynchronous())
369     Возвращает ExistingObject
373 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
375 Объявляет — FString PackageName;
376 Возвращает AssetTools.CreateAsset(AssetName, BasePath, InClass, nullptr)
```

<a id="sym-303776"></a>

## FPSDDocumentImportFactory_Visitors::MakeAssetPath

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.cpp, строка 379 · function

```
void FPSDDocumentImportFactory_Visitors::MakeAssetPath(const FString & InDocumentName,const FString & InAssetName,const FString & InAssetPrefix,FString & OutPath,FString & OutName) const
```

AST с фрагментами · строки 379–397

```
383 Объявляет — FString BasePath = Document->GetPackage()->GetPathName() + TEXT("_Layers");
384 Объявляет — FString AssetName;
386 Если (InAssetPrefix.IsEmpty())
388   Записывает в AssetName значение FString::Printf(TEXT("%s_%s"), *InDocumentName, *InAssetName)
390 Иначе
392   Записывает в AssetName значение FString::Printf(TEXT("%s_%s_%s"), *InAssetPrefix, *InDocumentName, *InAssetName)
395 Записывает в OutPath значение BasePath
396 Записывает в OutName значение ObjectTools::SanitizeInvalidChars(AssetName, INVALID_LONGPACKAGE_CHARACTERS TEXT("/"))
```

<a id="sym-303777"></a>

## FPSDDocumentImportFactory_Visitors::FPSDDocumentImportFactory_Visitors

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 16 · prototype

```
FPSDDocumentImportFactory_Visitors::FPSDDocumentImportFactory_Visitors(const FString & InFilePath,UPSDDocument * InDocument)
```

[Разбор связанной реализации](symbols-0304.md#sym-303767)

<a id="sym-303778"></a>

## FPSDDocumentImportFactory_Visitors::OnImportComplete

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 18 · prototype

```
void FPSDDocumentImportFactory_Visitors::OnImportComplete()
```

[Разбор связанной реализации](symbols-0304.md#sym-303768)

<a id="sym-303779"></a>

## FPSDDocumentImportFactory_Visitors::OnImportHeader

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 20 · prototype

```
void FPSDDocumentImportFactory_Visitors::OnImportHeader(const FHeaderInputType & InHeader)
```

[Разбор связанной реализации](symbols-0304.md#sym-303770)

<a id="sym-303780"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 22 · prototype

```
void FPSDDocumentImportFactory_Visitors::OnImportLayers(const FLayersInputType & InLayers)
```

[Разбор связанной реализации](symbols-0304.md#sym-303771)

<a id="sym-303781"></a>

## FPSDDocumentImportFactory_Visitors::OnImportLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 24 · prototype

```
void FPSDDocumentImportFactory_Visitors::OnImportLayer(const FLayerInputType & InLayer,const FLayerInputType * InParentLayer,TFunction<TFuture<FImage> ()> InReadLayerData,TFunction<TFuture<FImage> ()> InReadMaskData)
```

[Разбор связанной реализации](symbols-0304.md#sym-303772)

<a id="sym-303782"></a>

## FPSDDocumentImportFactory_Visitors::MakeAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 28 · prototype

```
UObject * FPSDDocumentImportFactory_Visitors::MakeAsset(UClass * InClass,const FString & InDocumentName,const FString & InAssetName,const FString & InAssetPrefix)
```

[Разбор связанной реализации](symbols-0304.md#sym-303775)

<a id="sym-303783"></a>

## FPSDDocumentImportFactory_Visitors::MakeAssetPath

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDDocumentImportFactory_Visitors.h, строка 30 · prototype

```
void FPSDDocumentImportFactory_Visitors::MakeAssetPath(const FString & InDocumentName,const FString & InAssetName,const FString & InAssetPrefix,FString & OutPath,FString & OutName) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303776)

<a id="sym-303784"></a>

## UPSDImporterLayeredMaterialFactory::CanCreateMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 37 · function

```
bool UPSDImporterLayeredMaterialFactory::CanCreateMaterial(const UPSDDocument * InDocument) const
```

AST · строки 37–45

```
39 Если (!InDocument)
41   Возвращает false
44 Возвращает InDocument->GetTextureCount() <= UE::PSDImporter::MaxSamplerCount
```

<a id="sym-303785"></a>

## UPSDImporterLayeredMaterialFactory::CreateMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 47 · function

```
UMaterial * UPSDImporterLayeredMaterialFactory::CreateMaterial(const UPSDDocument * InDocument) const
```

AST · строки 47–115

```
49 Если (!IsValid(InDocument))
51   Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Invalid material..")
52   Возвращает nullptr
55 Объявляет — FScopedSlowTask SlowTask(2.f + InDocument->GetLayers().Num(), LOCTEXT("ImportingPSDFile", "Importing PSD file..."));
56 Вызывает SlowTask.MakeDialog()
57 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("CreatingMaterial", "Creating Material..."))
59 Объявляет — UMaterial* Material = CreateMaterialAsset(*InDocument);
61 Если (!Material)
63   Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Failed to create layered material.")
64   Возвращает nullptr
67 Объявляет — const FText LayerPrompt = LOCTEXT("ImportingPSDLayers", "Importing layer data...");
69 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
71 Если (!EditorOnlyData)
73   Вызывает UE_LOGF(LogPSDImporterEditor, Error, "Missing editor only data.")
74   Возвращает nullptr
77 Записывает в Material->MaterialDomain значение EMaterialDomain::MD_Surface
78 Записывает в Material->BlendMode значение EBlendMode::BLEND_Translucent
80 Объявляет — FExpressionInput& BaseColor = EditorOnlyData->BaseColor;
81 Объявляет — FExpressionInput& Opacity = EditorOnlyData->Opacity;
83 Если (UMaterialExpression* RootExpression = CreateLayers(*Material, *InDocument))
85   Вызывает SlowTask.EnterProgressFrame(1.f, LayerPrompt)
87   Вызывает BaseColor.Connect(0, RootExpression)
90   Если (RootExpression->IsA<UMaterialExpressionTextureSample>())
93     Вызывает Opacity.Connect(4, RootExpression)
95   Иначе
95     Если (RootExpression->IsA<UMaterialExpressionMaterialFunctionCall>())
98       Вызывает Opacity.Connect(1, RootExpression)
101   Вызывает FPSDImporterMaterialNodeArranger::ArrangeNodes(BaseColor)
103   Вызывает UE::PSDImporterEditor::Private::AddOpacityParameterNodes(*Material)
105   Вызывает FPSDImporterMaterialNodeArranger::ArrangeNodes(Opacity)
108 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("CompilingMaterial", "Compiling Material..."))
111 Вызывает Material->PreEditChange(nullptr)
112 Вызывает Material->PostEditChange()
114 Возвращает Material
```

<a id="sym-303786"></a>

## UPSDImporterLayeredMaterialFactory::CreateMaterialAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 117 · function

```
UMaterial * UPSDImporterLayeredMaterialFactory::CreateMaterialAsset(const UPSDDocument & InDocument) const
```

AST · строки 117–136

```
119 Объявляет — const FString BasePath = FPaths::GetPath(InDocument.GetPackage()->GetPathName());
120 Объявляет — FString AssetName = InDocument.GetName();
122 Если (AssetName.StartsWith(TEXT("PSD_")))
124   Записывает в AssetName значение TEXT("M_") + AssetName.RightChop(4)
126 Иначе
128   Записывает в AssetName значение TEXT("M_") + AssetName
131 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
132 Объявляет — FString PackageName;
133 Вызывает AssetTools.CreateUniqueAssetName(BasePath / AssetName, TEXT(""), PackageName, AssetName)
135 Возвращает Cast<UMaterial>(AssetTools.CreateAsset(AssetName, FPaths::GetPath(PackageName), UMaterial::StaticClass(), nullptr))
```

<a id="sym-303787"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 138 · function

```
UMaterialExpression * UPSDImporterLayeredMaterialFactory::CreateLayers(UMaterial & InMaterial,const UPSDDocument & InDocument) const
```

AST · строки 138–194

```
140 Объявляет — TArray<const FPSDFileLayer*> ValidLayers = InDocument.GetValidLayers();
142 Если (ValidLayers.IsEmpty())
144   Возвращает nullptr
147 Объявляет — UMaterialExpressionConstant4Vector* BaseColor = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant4Vector>(InMaterial);
149 Если (!BaseColor)
151   Возвращает nullptr
154 Записывает в BaseColor->Constant значение FLinearColor::Black
155 Записывает в BaseColor->Constant.A значение 0.f
157 Если (ValidLayers.Num() == 0)
159   Возвращает BaseColor
162 Объявляет — UMaterialExpressionMaterialFunctionCall* CurrentLayer = CreateLayer(InMaterial, InDocument, *ValidLayers[0]);
164 Если (!CurrentLayer)
166   Возвращает BaseColor
170 Вызывает CurrentLayer->FunctionInputs[0].Input.Connect(0, BaseColor)
173 Вызывает CurrentLayer->FunctionInputs[1].Input.Connect(4, BaseColor)
175 Цикл — for (int32 Index = 1; Index < ValidLayers.Num(); ++Index)
177   Объявляет — UMaterialExpressionMaterialFunctionCall* NextLayer = CreateLayer(InMaterial, InDocument, *ValidLayers[Index]);
179   Если (!NextLayer)
181     Выходит из ближайшего цикла или switch — break;
185   Вызывает NextLayer->FunctionInputs[0].Input.Connect(0, CurrentLayer)
188   Вызывает NextLayer->FunctionInputs[1].Input.Connect(1, CurrentLayer)
190   Записывает в CurrentLayer значение NextLayer
193 Возвращает CurrentLayer
```

<a id="sym-303788"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 196 · function

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer(UMaterial & InMaterial,const UPSDDocument & InDocument,const FPSDFileLayer & InLayer) const
```

AST · строки 196–226

```
199 Объявляет — const FIntPoint& LayerSize = InDocument.GetSize();
200 Объявляет — const FIntRect& LayerBounds = InLayer.Bounds;
201 Объявляет — const FIntRect& MaskBounds = InLayer.MaskBounds;
202 Объявляет — const bool bHasMask = InLayer.HasMask();
204 Если (InDocument.WereLayersResizedOnImport() || !InLayer.NeedsCrop(LayerSize))
206   Если (bHasMask)
208     Возвращает CreateLayer_NoCrop_Mask(InMaterial, InLayer)
210   Иначе
212     Возвращает CreateLayer_NoCrop(InMaterial, InLayer)
215 Иначе
217   Если (bHasMask)
219     Возвращает CreateLayer_Crop_Mask(InMaterial, InLayer, LayerSize, LayerBounds, MaskBounds)
221   Иначе
223     Возвращает CreateLayer_Crop(InMaterial, InLayer, LayerSize, LayerBounds)
```

<a id="sym-303789"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Base

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 228 · function

```
UMaterialExpressionTextureSample * UPSDImporterLayeredMaterialFactory::CreateLayer_Base(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

AST · строки 228–236

```
230 Объявляет — using namespace UE::PSDImporter::Private;
232 Объявляет — UMaterialExpressionTextureSample* TextureSample = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureSample>(InMaterial);
233 Записывает в TextureSample->Texture значение InLayer.Texture.LoadSynchronous()
235 Возвращает TextureSample
```

<a id="sym-303790"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 238 · function

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

AST · строки 238–261

```
240 Объявляет — using namespace UE::PSDImporter::Private;
242 Объявляет — UMaterialFunctionInterface* NoCropFunction = FPSDImporterMaterialLibrary::GetMaterialFunction(LayerNoCropFunctionPath);
244 Если (!NoCropFunction)
246   Возвращает nullptr
249 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMaterialFunctionCall>(InMaterial);
250 Вызывает FunctionCall->SetMaterialFunction(NoCropFunction)
251 Вызывает FunctionCall->UpdateFromFunctionResource()
255 Объявляет — UMaterialExpressionTextureObject* LayerTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
256 Записывает в LayerTexture->Texture значение InLayer.Texture.LoadSynchronous()
258 Вызывает FunctionCall->FunctionInputs[2].Input.Connect(0, LayerTexture)
260 Возвращает FunctionCall
```

<a id="sym-303791"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Crop

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 263 · function

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_Crop(UMaterial & InMaterial,const FPSDFileLayer & InLayer,const FIntPoint & InSize,const FIntRect & InBounds) const
```

AST · строки 263–302

```
266 Объявляет — using namespace UE::PSDImporter::Private;
268 Объявляет — UMaterialFunctionInterface* CropFunction = FPSDImporterMaterialLibrary::GetMaterialFunction(LayerCropFunctionPath);
270 Если (!CropFunction)
272   Возвращает nullptr
275 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMaterialFunctionCall>(InMaterial);
276 Вызывает FunctionCall->SetMaterialFunction(CropFunction)
277 Вызывает FunctionCall->UpdateFromFunctionResource()
281 Объявляет — UMaterialExpressionTextureObject* LayerTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
282 Записывает в LayerTexture->Texture значение InLayer.Texture.LoadSynchronous()
285 Вызывает FunctionCall->FunctionInputs[2].Input.Connect(0, LayerTexture)
287 Объявляет — UMaterialExpressionConstant2Vector* Position = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
288 Записывает в Position->R значение static_cast<float>(InBounds.Min.X) / static_cast<float>(InSize.X)
289 Записывает в Position->G значение static_cast<float>(InBounds.Min.Y) / static_cast<float>(InSize.Y)
292 Вызывает FunctionCall->FunctionInputs[3].Input.Connect(0, Position)
294 Объявляет — UMaterialExpressionConstant2Vector* Size = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
295 Записывает в Size->R значение static_cast<float>(InBounds.Width()) / static_cast<float>(InSize.X)
296 Записывает в Size->G значение static_cast<float>(InBounds.Height()) / static_cast<float>(InSize.Y)
299 Вызывает FunctionCall->FunctionInputs[4].Input.Connect(0, Size)
301 Возвращает FunctionCall
```

<a id="sym-303792"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop_Mask

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 304 · function

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop_Mask(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

AST · строки 304–338

```
307 Объявляет — using namespace UE::PSDImporter::Private;
309 Объявляет — UMaterialFunctionInterface* NoCropMaskFunction = FPSDImporterMaterialLibrary::GetMaterialFunction(LayerNoCropMaskFunctionPath);
311 Если (!NoCropMaskFunction)
313   Возвращает nullptr
316 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMaterialFunctionCall>(InMaterial);
317 Вызывает FunctionCall->SetMaterialFunction(NoCropMaskFunction)
318 Вызывает FunctionCall->UpdateFromFunctionResource()
322 Объявляет — UMaterialExpressionTextureObject* LayerTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
323 Записывает в LayerTexture->Texture значение InLayer.Texture.LoadSynchronous()
325 Вызывает FunctionCall->FunctionInputs[2].Input.Connect(0, LayerTexture)
327 Объявляет — UMaterialExpressionTextureObject* MaskTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
328 Записывает в MaskTexture->Texture значение InLayer.Mask.LoadSynchronous()
330 Вызывает FunctionCall->FunctionInputs[3].Input.Connect(0, MaskTexture)
332 Объявляет — UMaterialExpressionConstant* MaskDefaultValue = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant>(InMaterial);
333 Записывает в MaskDefaultValue->R значение InLayer.MaskDefaultValue
335 Вызывает FunctionCall->FunctionInputs[4].Input.Connect(0, MaskDefaultValue)
337 Возвращает FunctionCall
```

<a id="sym-303793"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Crop_Mask

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.cpp, строка 340 · function

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_Crop_Mask(UMaterial & InMaterial,const FPSDFileLayer & InLayer,const FIntPoint & InLayerSize,const FIntRect & InLayerBounds,const FIntRect & InMaskBounds) const
```

AST · строки 340–402

```
343 Объявляет — using namespace UE::PSDImporter::Private;
345 Объявляет — UMaterialFunctionInterface* CropMaskFunction = FPSDImporterMaterialLibrary::GetMaterialFunction(LayerCropMaskFunctionPath);
347 Если (!CropMaskFunction)
349   Возвращает nullptr
352 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMaterialFunctionCall>(InMaterial);
353 Вызывает FunctionCall->SetMaterialFunction(CropMaskFunction)
354 Вызывает FunctionCall->UpdateFromFunctionResource()
358 Объявляет — UMaterialExpressionTextureObject* LayerTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
359 Записывает в LayerTexture->Texture значение InLayer.Texture.LoadSynchronous()
361 Вызывает FunctionCall->FunctionInputs[2].Input.Connect(0, LayerTexture)
363 Объявляет — UMaterialExpressionConstant2Vector* LayerPosition = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
364 Записывает в LayerPosition->R значение static_cast<float>(InLayerBounds.Min.X) / static_cast<float>(InLayerSize.X)
365 Записывает в LayerPosition->G значение static_cast<float>(InLayerBounds.Min.Y) / static_cast<float>(InLayerSize.Y)
368 Вызывает FunctionCall->FunctionInputs[3].Input.Connect(0, LayerPosition)
370 Объявляет — UMaterialExpressionConstant2Vector* LayerSize = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
371 Записывает в LayerSize->R значение static_cast<float>(InLayerBounds.Width()) / static_cast<float>(InLayerSize.X)
372 Записывает в LayerSize->G значение static_cast<float>(InLayerBounds.Height()) / static_cast<float>(InLayerSize.Y)
375 Вызывает FunctionCall->FunctionInputs[4].Input.Connect(0, LayerSize)
377 Объявляет — UMaterialExpressionTextureObject* MaskTexture = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionTextureObject>(InMaterial);
378 Записывает в MaskTexture->Texture значение InLayer.Mask.LoadSynchronous()
380 Вызывает FunctionCall->FunctionInputs[5].Input.Connect(0, MaskTexture)
382 Объявляет — UMaterialExpressionConstant2Vector* MaskPosition = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
383 Записывает в MaskPosition->R значение static_cast<float>(InMaskBounds.Min.X) / static_cast<float>(InLayerSize.X)
384 Записывает в MaskPosition->G значение static_cast<float>(InMaskBounds.Min.Y) / static_cast<float>(InLayerSize.Y)
387 Вызывает FunctionCall->FunctionInputs[6].Input.Connect(0, MaskPosition)
389 Объявляет — UMaterialExpressionConstant2Vector* MaskSize = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant2Vector>(InMaterial);
390 Записывает в MaskSize->R значение static_cast<float>(InMaskBounds.Width()) / static_cast<float>(InLayerSize.X)
391 Записывает в MaskSize->G значение static_cast<float>(InMaskBounds.Height()) / static_cast<float>(InLayerSize.Y)
394 Вызывает FunctionCall->FunctionInputs[7].Input.Connect(0, MaskSize)
396 Объявляет — UMaterialExpressionConstant* MaskDefaultValue = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionConstant>(InMaterial);
397 Записывает в MaskDefaultValue->R значение InLayer.MaskDefaultValue
399 Вызывает FunctionCall->FunctionInputs[8].Input.Connect(0, MaskDefaultValue)
401 Возвращает FunctionCall
```

<a id="sym-303794"></a>

## UPSDImporterLayeredMaterialFactory::~UPSDImporterLayeredMaterialFactory

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 25 · prototype

```
UPSDImporterLayeredMaterialFactory::~UPSDImporterLayeredMaterialFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303795"></a>

## UPSDImporterLayeredMaterialFactory::CanCreateMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 27 · prototype

```
bool UPSDImporterLayeredMaterialFactory::CanCreateMaterial(const UPSDDocument * InDocument) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303784)

<a id="sym-303796"></a>

## UPSDImporterLayeredMaterialFactory::CreateMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 29 · prototype

```
UMaterial * UPSDImporterLayeredMaterialFactory::CreateMaterial(const UPSDDocument * InDocument) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303785)

<a id="sym-303797"></a>

## UPSDImporterLayeredMaterialFactory::CreateMaterialAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 32 · prototype

```
UMaterial * UPSDImporterLayeredMaterialFactory::CreateMaterialAsset(const UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303786)

<a id="sym-303798"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayers

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 34 · prototype

```
UMaterialExpression * UPSDImporterLayeredMaterialFactory::CreateLayers(UMaterial & InMaterial,const UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303787)

<a id="sym-303799"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 36 · prototype

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer(UMaterial & InMaterial,const UPSDDocument & InDocument,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303788)

<a id="sym-303800"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Base

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 37 · prototype

```
UMaterialExpressionTextureSample * UPSDImporterLayeredMaterialFactory::CreateLayer_Base(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303789)

<a id="sym-303801"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 38 · prototype

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303790)

<a id="sym-303802"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Crop

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 39 · prototype

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_Crop(UMaterial & InMaterial,const FPSDFileLayer & InLayer,const FIntPoint & InSize,const FIntRect & InBounds) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303791)

<a id="sym-303803"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop_Mask

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 41 · prototype

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_NoCrop_Mask(UMaterial & InMaterial,const FPSDFileLayer & InLayer) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303792)

<a id="sym-303804"></a>

## UPSDImporterLayeredMaterialFactory::CreateLayer_Crop_Mask

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDImporterLayeredMaterialFactory.h, строка 42 · prototype

```
UMaterialExpressionMaterialFunctionCall * UPSDImporterLayeredMaterialFactory::CreateLayer_Crop_Mask(UMaterial & InMaterial,const FPSDFileLayer & InLayer,const FIntPoint & InLayerSize,const FIntRect & InLayerBounds,const FIntRect & InMaskBounds) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303793)

<a id="sym-303805"></a>

## UE::PSDImporter::Private::GetQuadMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.cpp, строка 25 · function

```
UMaterial * UE::PSDImporter::Private::GetQuadMaterial(EPSDImporterLayerMaterialType InLayerType)
```

AST · строки 25–60

```
27 Объявляет — TSoftObjectPtr<UMaterial> MaterialPtr;
29 Выбор ветви — switch (InLayerType)
31   Ветка EPSDImporterLayerMaterialType::Default
32     Записывает в MaterialPtr значение FSoftObjectPath(MaterialNoMaskPath)
33     Выходит из ближайшего цикла или switch — break;
35   Ветка EPSDImporterLayerMaterialType::HasMask
36     Записывает в MaterialPtr значение FSoftObjectPath(MaterialMaskPath)
37     Выходит из ближайшего цикла или switch — break;
39   Ветка EPSDImporterLayerMaterialType::IsClipping
40     Записывает в MaterialPtr значение FSoftObjectPath(MaterialClippingPath)
41     Выходит из ближайшего цикла или switch — break;
43   Ветка EPSDImporterLayerMaterialType::IsClipping | EPSDImporterLayerMaterialType::HasMask
44     Записывает в MaterialPtr значение FSoftObjectPath(MaterialMaskClippingPath)
45     Выходит из ближайшего цикла или switch — break;
47   Ветка EPSDImporterLayerMaterialType::IsClipping | EPSDImporterLayerMaterialType::ClipHasMask
48     Записывает в MaterialPtr значение FSoftObjectPath(MaterialClippingClipMaskPath)
49     Выходит из ближайшего цикла или switch — break;
51   Ветка EPSDImporterLayerMaterialType::IsClipping | EPSDImporterLayerMaterialType::HasMask | EPSDImporterLayerMaterialType::ClipHasMask
52     Записывает в MaterialPtr значение FSoftObjectPath(MaterialMaskClippingClipMaskPath)
53     Выходит из ближайшего цикла или switch — break;
55   Ветка default
56     Возвращает nullptr
59 Возвращает MaterialPtr.LoadSynchronous()
```

<a id="sym-303806"></a>

## UPSDQuadsFactory::CreateQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.cpp, строка 63 · function

```
APSDQuadActor * UPSDQuadsFactory::CreateQuadActor(UWorld & InWorld,UPSDDocument & InDocument) const
```

AST · строки 63–76

```
65 Объявляет — using namespace UE::PSDImporterEditor::Private;
67 Объявляет — FActorSpawnParameters SpawnParams;
68 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
69 Записывает в SpawnParams.bNoFail значение true
71 Объявляет — APSDQuadActor* QuadActor = InWorld.SpawnActor<APSDQuadActor>(SpawnParams);
72 Вызывает QuadActor->SetPSDDocument(InDocument)
73 Вызывает QuadActor->SetActorScale3D(FVector(InitialScale, InitialScale, InitialScale))
75 Возвращает QuadActor
```

<a id="sym-303807"></a>

## UPSDQuadsFactory::CreateQuads

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.cpp, строка 78 · function

```
void UPSDQuadsFactory::CreateQuads(APSDQuadActor & InQuadActor) const
```

AST · строки 78–123

```
80 Объявляет — UPSDDocument* Document = InQuadActor.GetPSDDocument();
82 Если (!Document)
84   Завершает вызов без значения
87 Объявляет — const TArray<FPSDFileLayer>& Layers = Document->GetLayers();
89 Объявляет — FScopedSlowTask SlowTask(Layers.Num(), LOCTEXT("CreatingPSDQuads", "Creating PSD Quads..."));
90 Вызывает SlowTask.MakeDialog()
92 Цикл — for (int32 Index = 0; Index < Layers.Num(); ++Index)
94   Вызывает SlowTask.EnterProgressFrame(1.f)
96   Объявляет — const FPSDFileLayer& Layer = Layers[Index];
98   Если (!Layer.bIsVisible || !Layer.bIsSupportedLayerType || FMath::IsNearlyZero(Layer.Opacity) || (Layer.Bounds.Area() == 0))
102     Переходит к следующей итерации — continue;
106   Если (Layers.IsValidIndex(Index + 1))
108     Объявляет — const FPSDFileLayer& NextLayer = Layers[Index + 1];
110     Если (NextLayer.Clipping > 0)
112       Переходит к следующей итерации — continue;
116   Если (APSDQuadMeshActor* QuadMesh = CreateQuad(InQuadActor, Index))
118     Вызывает InQuadActor.AddQuadMesh(*QuadMesh)
122 Вызывает InQuadActor.InitComplete()
```

<a id="sym-303808"></a>

## UPSDQuadsFactory::CreateQuad

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.cpp, строка 125 · function

```
APSDQuadMeshActor * UPSDQuadsFactory::CreateQuad(APSDQuadActor & InQuadActor,int32 InLayerIndex) const
```

AST · строки 125–178

```
127 Объявляет — UPSDDocument* Document = InQuadActor.GetPSDDocument();
129 Если (!Document)
131   Возвращает nullptr
134 Если (!Document->GetLayers().IsValidIndex(InLayerIndex))
136   Возвращает nullptr
139 Объявляет — UWorld* World = InQuadActor.GetWorld();
141 Если (!World)
143   Возвращает nullptr
146 Объявляет — FActorSpawnParameters Params;
147 Записывает в Params.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
148 Записывает в Params.bNoFail значение true
150 Если (InQuadActor.bIsEditorPreviewActor)
152   Записывает в Params.bTemporaryEditorActor значение true
153   Записывает в Params.bHideFromSceneOutliner значение true
156 Объявляет — APSDQuadMeshActor* QuadMesh = World->SpawnActor<APSDQuadMeshActor>(Params);
158 Если (!QuadMesh)
160   Возвращает nullptr
163 Объявляет — using namespace UE::PSDImporter::Private;
164 Объявляет — using namespace UE::PSDImporterEditor::Private;
166 Объявляет — const EPSDImporterLayerMaterialType LayerType = GetLayerMaterialType(Document->GetLayers(), InLayerIndex);
168 Объявляет — UMaterialInstanceDynamic* LayerMaterial = UMaterialInstanceDynamic::Create(GetQuadMaterial(LayerType), QuadMesh);
170 Вызывает QuadMesh->InitLayer(InQuadActor, InLayerIndex, LayerMaterial)
172 Если (InQuadActor.bIsEditorPreviewActor)
174   Вызывает QuadMesh->SetActorEnableCollision(false)
177 Возвращает QuadMesh
```

<a id="sym-303809"></a>

## UPSDQuadsFactory::~UPSDQuadsFactory

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.h, строка 20 · prototype

```
UPSDQuadsFactory::~UPSDQuadsFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303810"></a>

## UPSDQuadsFactory::CreateQuadActor

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.h, строка 22 · prototype

```
APSDQuadActor * UPSDQuadsFactory::CreateQuadActor(UWorld & InWorld,UPSDDocument & InDocument) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303806)

<a id="sym-303811"></a>

## UPSDQuadsFactory::CreateQuads

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.h, строка 24 · prototype

```
void UPSDQuadsFactory::CreateQuads(APSDQuadActor & InQuadActor) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303807)

<a id="sym-303812"></a>

## UPSDQuadsFactory::CreateQuad

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Factories/PSDQuadsFactory.h, строка 27 · prototype

```
APSDQuadMeshActor * UPSDQuadsFactory::CreateQuad(APSDQuadActor & InQuadActor,int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0304.md#sym-303808)

<a id="sym-303813"></a>

## FPSDImporterContentBrowserIntegration::Get

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 19 · function

```
FPSDImporterContentBrowserIntegration & FPSDImporterContentBrowserIntegration::Get()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FPSDImporterContentBrowserIntegration Object;
22 Возвращает Object
```

<a id="sym-303814"></a>

## FPSDImporterContentBrowserIntegration::Integrate

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 25 · function

```
void FPSDImporterContentBrowserIntegration::Integrate()
```

AST · строки 25–31

```
27 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
28 Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
29 Вызывает CBMenuExtenderDelegates.Add(FContentBrowserMenuExtender_SelectedAssets::CreateRaw(this, &FPSDImporterContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu))
30 Записывает в ContentBrowserHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-303815"></a>

## FPSDImporterContentBrowserIntegration::Disintegrate

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 33 · function

```
void FPSDImporterContentBrowserIntegration::Disintegrate()
```

AST · строки 33–53

```
35 Если (!ContentBrowserHandle.IsValid())
37   Завершает вызов без значения
40 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
42   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule->GetAllAssetViewContextMenuExtenders();
44   Вызывает CBMenuExtenderDelegates.RemoveAll( [this](const FContentBrowserMenuExtender_SelectedAssets& InElement) { return InElement.GetHandle() == ContentBrowserHandle; } )
52 Вызывает ContentBrowserHandle.Reset()
```

<a id="sym-303816"></a>

## FPSDImporterContentBrowserIntegration::Disintegrate::__anon5387f9a10102

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 46 · function

```
FPSDImporterContentBrowserIntegration::Disintegrate::__anon5387f9a10102(const FContentBrowserMenuExtender_SelectedAssets& InElement)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [this]
47 Возвращает InElement.GetHandle() == ContentBrowserHandle
```

<a id="sym-303817"></a>

## FPSDImporterContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 55 · function

```
TSharedRef<FExtender> FPSDImporterContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 55–85

```
57 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
58 Объявляет — bool bHasDocument = false;
60 Перебор — for (const FAssetData& SelectedAsset : InSelectedAssets)
62   Если (UClass* AssetClass = SelectedAsset.GetClass(EResolveClass::Yes))
64     Если (AssetClass->IsChildOf<UPSDDocument>())
66       Записывает в bHasDocument значение true
67       Выходит из ближайшего цикла или switch — break;
72 Если (!bHasDocument)
74   Возвращает Extender
77 Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FPSDImporterContentBrowserIntegration::CreateMenuEntries, InSelectedAssets) )
84 Возвращает Extender
```

<a id="sym-303818"></a>

## FPSDImporterContentBrowserIntegration::CreateMenuEntries

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 87 · function

```
void FPSDImporterContentBrowserIntegration::CreateMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

AST · строки 87–106

```
89 Вызывает InMenuBuilder.BeginSection(TEXT("PSDDocument"), LOCTEXT("PSDDocument", "PSD Document"))
91 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreatePSDDocumentMaterial", "Create Material From PSD Document"), LOCTEXT("CreatePSDDocumentMaterialTooltip", "Creates a material comprising of the layer stack in the PSD Document."), FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()), FUIAction(FExecuteAction::CreateRaw(this, &FPSDImporterContentBrowserIntegration::CreatePSDMaterial, InSelectedAssets)) )
98 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("CreatePSDDocumentQuads", "Create Quads From PSD Document"), LOCTEXT("CreatePSDDocumentQuadsTooltip", "Creates a series of quads representing each layer in the PSD Document."), FSlateIconFinder::FindIconForClass(UStaticMesh::StaticClass()), FUIAction(FExecuteAction::CreateRaw(this, &FPSDImporterContentBrowserIntegration::CreatePSDQuads, InSelectedAssets)) )
105 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-303819"></a>

## FPSDImporterContentBrowserIntegration::CreatePSDMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 108 · function

```
void FPSDImporterContentBrowserIntegration::CreatePSDMaterial(TArray<FAssetData> InSelectedAssets)
```

AST · строки 108–148

```
110 Объявляет — UPSDDocument* Document = nullptr;
112 Перебор — for (const FAssetData& AssetData : InSelectedAssets)
114   Объявляет — UClass* Class = AssetData.GetClass(EResolveClass::Yes);
116   Если (!Class || !Class->IsChildOf(UPSDDocument::StaticClass()))
118     Переходит к следующей итерации — continue;
121   Записывает в Document значение Cast<UPSDDocument>(AssetData.GetAsset())
123   Если (Document)
125     Выходит из ближайшего цикла или switch — break;
129 Если (!Document)
131   Завершает вызов без значения
134 Объявляет — const UPSDImporterLayeredMaterialFactory* Factory = GetDefault<UPSDImporterLayeredMaterialFactory>();
136 Если (!Factory->CanCreateMaterial(Document))
138   Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("ErrorMessage", "PSD document uses too many textures to create a single material."), LOCTEXT("ErrorTitle", "Create Material Error") )
143   Завершает вызов без значения
146 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreatePSDMaterial", "Create PSD Material"));
147 Вызывает Factory->CreateMaterial(Document)
```

<a id="sym-303820"></a>

## FPSDImporterContentBrowserIntegration::CreatePSDQuads

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.cpp, строка 150 · function

```
void FPSDImporterContentBrowserIntegration::CreatePSDQuads(TArray<FAssetData> InSelectedAssets)
```

AST · строки 150–189

```
152 Если (!GWorld)
154   Завершает вызов без значения
157 Объявляет — UPSDDocument* Document = nullptr;
159 Перебор — for (const FAssetData& AssetData : InSelectedAssets)
161   Объявляет — UClass* Class = AssetData.GetClass(EResolveClass::Yes);
163   Если (!Class || !Class->IsChildOf(UPSDDocument::StaticClass()))
165     Переходит к следующей итерации — continue;
168   Записывает в Document значение Cast<UPSDDocument>(AssetData.GetAsset())
170   Если (Document)
172     Выходит из ближайшего цикла или switch — break;
176 Если (!Document)
178   Завершает вызов без значения
181 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreatePSDQuads", "Create PSD Quads"));
183 Объявляет — UPSDQuadsFactory* QuadsFactory = GetMutableDefault<UPSDQuadsFactory>();
185 Если (APSDQuadActor* QuadActor = QuadsFactory->CreateQuadActor(*GWorld, *Document))
187   Вызывает QuadsFactory->CreateQuads(*QuadActor)
```

<a id="sym-303821"></a>

## FPSDImporterContentBrowserIntegration::Get

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 16 · prototype

```
FPSDImporterContentBrowserIntegration & FPSDImporterContentBrowserIntegration::Get()
```

[Разбор связанной реализации](symbols-0304.md#sym-303813)

<a id="sym-303822"></a>

## FPSDImporterContentBrowserIntegration::Integrate

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 18 · prototype

```
void FPSDImporterContentBrowserIntegration::Integrate()
```

[Разбор связанной реализации](symbols-0304.md#sym-303814)

<a id="sym-303823"></a>

## FPSDImporterContentBrowserIntegration::Disintegrate

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 20 · prototype

```
void FPSDImporterContentBrowserIntegration::Disintegrate()
```

[Разбор связанной реализации](symbols-0304.md#sym-303815)

<a id="sym-303824"></a>

## FPSDImporterContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 23 · prototype

```
TSharedRef<FExtender> FPSDImporterContentBrowserIntegration::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0304.md#sym-303817)

<a id="sym-303825"></a>

## FPSDImporterContentBrowserIntegration::CreateMenuEntries

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 25 · prototype

```
void FPSDImporterContentBrowserIntegration::CreateMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0304.md#sym-303818)

<a id="sym-303826"></a>

## FPSDImporterContentBrowserIntegration::CreatePSDMaterial

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 27 · prototype

```
void FPSDImporterContentBrowserIntegration::CreatePSDMaterial(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0304.md#sym-303819)

<a id="sym-303827"></a>

## FPSDImporterContentBrowserIntegration::CreatePSDQuads

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterContentBrowserIntegration.h, строка 29 · prototype

```
void FPSDImporterContentBrowserIntegration::CreatePSDQuads(TArray<FAssetData> InSelectedAssets)
```

[Разбор связанной реализации](symbols-0304.md#sym-303820)

<a id="sym-303828"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPSDImporterEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-303829"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPSDImporterEditor,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-303830"></a>

## FPSDImporterEditorModule::StartupModule

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorModule.cpp, строка 29 · function

```
void FPSDImporterEditorModule::StartupModule()
```

AST · строки 29–86

```
31 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FPSDFileLayer::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&UE::PSDImporterEditor::FPSDLayerCustomization::MakeInstance))
33 Вызывает PropertyModule.RegisterCustomClassLayout(APSDQuadActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance))
34 Вызывает PropertyModule.RegisterCustomClassLayout(APSDQuadMeshActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&UE::PSDImporterEditor::FPSDActorCustomization::MakeInstance))
36 Объявляет — TSharedRef<FPropertySection> RootLayersSection = PropertyModule.FindOrCreateSection(APSDQuadActor::StaticClass()->GetFName(), TEXT("PSD"), LOCTEXT("PSD", "PSD"));
37 Вызывает RootLayersSection->AddCategory(TEXT("PSD"))
39 Объявляет — TSharedRef<FPropertySection> MeshLayersSection = PropertyModule.FindOrCreateSection(APSDQuadMeshActor::StaticClass()->GetFName(), TEXT("PSD"), LOCTEXT("PSD", "PSD"));
40 Вызывает MeshLayersSection->AddCategory(TEXT("PSD"))
42 Вызывает FPSDImporterContentBrowserIntegration::Get().Integrate()
44 Если (!PostInitHandle.IsValid())
46   Записывает в PostInitHandle значение FCoreDelegates::GetOnPostEngineInit().AddLambda( []() { if (IConsoleVariable* InterchangePSDCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.PSD"))) { using namespace UE::PSDImporterEditor::Private; if (InterchangePSDCVar->GetBool()) { bWasCVarAutomaticallyDisabled = true; InterchangePSDCVar->Set(false, ECVF_SetByCode); } } } )
63 Если (!PreExitHandle.IsValid())
65   Записывает в PreExitHandle значение FCoreDelegates::OnPreExit.AddLambda( []() { if (IConsoleVariable* InterchangePSDCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.PSD"))) { using namespace UE::PSDImporterEditor::Private; if (bWasCVarAutomaticallyDisabled) { bWasCVarAutomaticallyDisabled = false; InterchangePSDCVar->Set(true, ECVF_SetByCode); } } } )
82 Если (!TextureResetHandle.IsValid())
84   Записывает в TextureResetHandle значение APSDQuadMeshActor::GetTextureResetDelegate().AddStatic(&FPSDImporterMaterialLibrary::ResetTexture)
```

<a id="sym-303831"></a>

## FPSDImporterEditorModule::StartupModule::__anon42dbd2eb0102

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorModule.cpp, строка 48 · function

```
FPSDImporterEditorModule::StartupModule::__anon42dbd2eb0102()
```

Лямбда AST · строки 48–59

```
47 Захват лямбды — []
49 Если (IConsoleVariable* InterchangePSDCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.PSD")))
51   Объявляет — using namespace UE::PSDImporterEditor::Private;
53   Если (InterchangePSDCVar->GetBool())
55     Записывает в bWasCVarAutomaticallyDisabled значение true
56     Вызывает InterchangePSDCVar->Set(false, ECVF_SetByCode)
```

<a id="sym-303832"></a>

## FPSDImporterEditorModule::StartupModule::__anon42dbd2eb0202

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorModule.cpp, строка 67 · function

```
FPSDImporterEditorModule::StartupModule::__anon42dbd2eb0202()
```

Лямбда AST · строки 67–78

```
66 Захват лямбды — []
68 Если (IConsoleVariable* InterchangePSDCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Interchange.FeatureFlags.Import.PSD")))
70   Объявляет — using namespace UE::PSDImporterEditor::Private;
72   Если (bWasCVarAutomaticallyDisabled)
74     Записывает в bWasCVarAutomaticallyDisabled значение false
75     Вызывает InterchangePSDCVar->Set(true, ECVF_SetByCode)
```

<a id="sym-303833"></a>

## FPSDImporterEditorModule::ShutdownModule

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorModule.cpp, строка 88 · function

```
void FPSDImporterEditorModule::ShutdownModule()
```

AST · строки 88–112

```
90 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
91 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FPSDFileLayer::StaticStruct()->GetFName())
93 Вызывает FPSDImporterContentBrowserIntegration::Get().Disintegrate()
95 Если (PostInitHandle.IsValid())
97   Вызывает FCoreDelegates::GetOnPostEngineInit().Remove(PostInitHandle)
98   Вызывает PostInitHandle.Reset()
101 Если (PreExitHandle.IsValid())
103   Вызывает FCoreDelegates::OnPreExit.Remove(PreExitHandle)
104   Вызывает PreExitHandle.Reset()
107 Если (TextureResetHandle.IsValid())
109   Вызывает APSDQuadMeshActor::GetTextureResetDelegate().Remove(TextureResetHandle)
110   Вызывает TextureResetHandle.Reset()
```

<a id="sym-303834"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorModule.cpp, строка 120 · prototype

```
IMPLEMENT_MODULE(FPSDImporterEditorModule,PSDImporterEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-303835"></a>

## UPSDImporterEditorSettings::UPSDImporterEditorSettings

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorSettings.cpp, строка 5 · function

```
UPSDImporterEditorSettings::UPSDImporterEditorSettings()
```

AST · строки 5–12

```
7 Записывает в CategoryName значение TEXT("Plugins")
8 Записывает в SectionName значение TEXT("PSD Importer")
10 Записывает в bResizeLayersToDocument значение false
11 Записывает в bImportInvisibleLayers значение false
```

<a id="sym-303836"></a>

## UPSDImporterEditorSettings::Get

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorSettings.cpp, строка 14 · function

```
UPSDImporterEditorSettings * UPSDImporterEditorSettings::Get()
```

AST · строки 14–17

```
16 Возвращает GetMutableDefault<UPSDImporterEditorSettings>()
```

<a id="sym-303837"></a>

## UPSDImporterEditorSettings::UPSDImporterEditorSettings

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorSettings.h, строка 18 · prototype

```
UPSDImporterEditorSettings::UPSDImporterEditorSettings()
```

[Разбор связанной реализации](symbols-0304.md#sym-303835)

<a id="sym-303838"></a>

## UPSDImporterEditorSettings::~UPSDImporterEditorSettings

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorSettings.h, строка 19 · prototype

```
UPSDImporterEditorSettings::~UPSDImporterEditorSettings()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-303839"></a>

## UPSDImporterEditorSettings::Get

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorSettings.h, строка 21 · prototype

```
UPSDImporterEditorSettings * UPSDImporterEditorSettings::Get()
```

[Разбор связанной реализации](symbols-0304.md#sym-303836)

<a id="sym-303840"></a>

## UE::PSDImporterEditor::Private::FitMinClampMaxXY

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 17 · function

```
FIntPoint UE::PSDImporterEditor::Private::FitMinClampMaxXY(const FIntPoint & InSource,const int32 InMinSize,const int32 InMaxSize)
```

AST · строки 17–28

```
19 Объявляет — double SourceWidthF = static_cast<double>(InSource.X);
20 Объявляет — double SourceHeightF = static_cast<double>(InSource.Y);
22 Объявляет — FVector2D ResultF = FitMinClampMaxXY(FVector2D(SourceWidthF, SourceHeightF), InMinSize, InMaxSize);
24 Объявляет — const int32 NewSourceWidth = static_cast<int32>(ResultF.X);
25 Объявляет — const int32 NewSourceHeight = static_cast<int32>(ResultF.Y);
27 Возвращает FIntPoint(NewSourceWidth, NewSourceHeight)
```

<a id="sym-303841"></a>

## UE::PSDImporterEditor::Private::FitMinClampMaxXY

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 30 · function

```
FVector2D UE::PSDImporterEditor::Private::FitMinClampMaxXY(const FVector2D & InSource,const int32 InMinSize,const int32 InMaxSize)
```

AST · строки 30–50

```
32 Объявляет — const double MinSizeF = static_cast<double>(InMinSize);
33 Объявляет — const double MaxSizeF = static_cast<double>(InMaxSize);
35 Объявляет — double SourceWidthF = static_cast<double>(InSource.X);
36 Объявляет — double SourceHeightF = static_cast<double>(InSource.Y);
38 Объявляет — const double ScaleToMin = FMath::Min(MinSizeF / SourceWidthF, MinSizeF / SourceHeightF);
39 Обновляет SourceWidthF операцией *= с ScaleToMin
40 Обновляет SourceHeightF операцией *= с ScaleToMin
42 Если (SourceWidthF > MaxSizeF || SourceHeightF > MaxSizeF)
44   Объявляет — const double ScaleToMax = FMath::Min(MaxSizeF / SourceWidthF, MaxSizeF / SourceHeightF);
45   Обновляет SourceWidthF операцией *= с ScaleToMax
46   Обновляет SourceHeightF операцией *= с ScaleToMax
49 Возвращает FVector2D(SourceWidthF, SourceHeightF)
```

<a id="sym-303842"></a>

## UE::PSDImporterEditor::Private::SelectLayerTextureAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 52 · function

```
void UE::PSDImporterEditor::Private::SelectLayerTextureAsset(const FPSDFileLayer & InLayer)
```

AST · строки 52–61

```
54 Если (UTexture2D* LayerTexture = InLayer.Texture.LoadSynchronous())
56   Объявляет — const TArray<UObject*> ObjectsToSelect = { LayerTexture };
58   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get();
59   Вызывает ContentBrowser.SyncBrowserToAssets(ObjectsToSelect)
```

<a id="sym-303843"></a>

## UE::PSDImporterEditor::Private::SelectMaskTextureAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 63 · function

```
void UE::PSDImporterEditor::Private::SelectMaskTextureAsset(const FPSDFileLayer & InLayer)
```

AST · строки 63–72

```
65 Если (UTexture2D* MaskTexture = InLayer.Mask.LoadSynchronous())
67   Объявляет — const TArray<UObject*> ObjectsToSelect = {MaskTexture};
69   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")).Get();
70   Вызывает ContentBrowser.SyncBrowserToAssets(ObjectsToSelect)
```

<a id="sym-303844"></a>

## UE::PSDImporterEditor::Private::AddOpacityParameterNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 74 · function

```
bool UE::PSDImporterEditor::Private::AddOpacityParameterNodes(UMaterial & InMaterial)
```

AST · строки 74–226

```
76 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = InMaterial.GetEditorOnlyData();
78 Если (!EditorOnlyData)
80   Возвращает false
83 Объявляет — FScalarMaterialInput* MaterialInput = nullptr;
85 Выбор ветви — switch (InMaterial.GetBlendMode())
87   Ветка BLEND_Translucent
88     Записывает в MaterialInput значение &EditorOnlyData->Opacity
89     Выходит из ближайшего цикла или switch — break;
91   Ветка BLEND_Masked
92     Записывает в MaterialInput значение &EditorOnlyData->OpacityMask
93     Выходит из ближайшего цикла или switch — break;
95   Ветка default
97     Возвращает false
100 Если (!MaterialInput)
102   Возвращает false
106 Объявляет — UMaterialExpressionScalarParameter* GlobalOpacity = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionScalarParameter>(InMaterial);
108 Если (!GlobalOpacity)
110   Возвращает false
114 Объявляет — UMaterialExpressionMultiply* Multiply = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMultiply>(InMaterial);
116 Если (!Multiply)
118   Возвращает false
121 Объявляет — FExpressionInput* MultiplyInputA = Multiply->GetInput(0);
122 Объявляет — FExpressionInput* MultiplyInputB = Multiply->GetInput(1);
124 Если (!MultiplyInputA || !MultiplyInputB)
126   Возвращает false
130 Объявляет — UMaterialExpression* CurrentExpression = MaterialInput->Expression;
131 Объявляет — const int32 CurrentOutputIndex = MaterialInput->OutputIndex;
132 Объявляет — const int32 CurrentMask = MaterialInput->Mask;
133 Объявляет — const int32 CurrentMaskR = MaterialInput->MaskR;
134 Объявляет — const int32 CurrentMaskG = MaterialInput->MaskG;
135 Объявляет — const int32 CurrentMaskB = MaterialInput->MaskB;
136 Объявляет — const int32 CurrentMaskA = MaterialInput->MaskA;
139 Записывает в MaterialInput->Expression значение Multiply
140 Записывает в MaterialInput->OutputIndex значение 0
141 Вызывает MaterialInput->SetMask(0, 0, 0, 0, 0)
144 Записывает в MultiplyInputA->Expression значение CurrentExpression
145 Записывает в MultiplyInputA->OutputIndex значение CurrentOutputIndex
146 Вызывает MultiplyInputA->SetMask(CurrentMask, CurrentMaskR, CurrentMaskG, CurrentMaskB, CurrentMaskA)
148 Записывает в MultiplyInputB->Expression значение GlobalOpacity
149 Записывает в MultiplyInputB->OutputIndex значение 0
152 Вызывает GlobalOpacity->SetParameterName(TEXT("GlobalOpacity"))
153 Записывает в GlobalOpacity->DefaultValue значение 1.f
155 Если (!FModuleManager::Get().IsModuleLoaded(TEXT("GeometryMask")))
157   Возвращает true
160 Объявляет — constexpr const TCHAR* GeometryMaskFunctionPath = TEXT("/Script/Engine.MaterialFunction'/PSDImporter/PSDImporter/MF_PSDImporter_ApplyGeometryMask.MF_PSDImporter_ApplyGeometryMask'");
162 Объявляет — UMaterialFunction* GeometryMaskFunction = TSoftObjectPtr<UMaterialFunction>(FSoftObjectPath(GeometryMaskFunctionPath)).LoadSynchronous();
164 Если (!GeometryMaskFunction)
166   Возвращает true
170 Объявляет — UMaterialExpressionMaterialFunctionCall* GeometryMaskExpression = FPSDImporterMaterialLibrary::CreateExpression<UMaterialExpressionMaterialFunctionCall>(InMaterial);
172 Если (!GeometryMaskExpression)
174   Возвращает true
177 Вызывает GeometryMaskExpression->SetMaterialFunction(GeometryMaskFunction)
178 Вызывает GeometryMaskExpression->UpdateFromFunctionResource()
180 Объявляет — const FName OpacityPinName = TEXT("Opacity");
182 Объявляет — FExpressionInput* GeometryMaskOpacityInput = nullptr;
183 Объявляет — int32 GeometryMaskOpacityOutputIndex = INDEX_NONE;
185 Перебор — for (FExpressionInput* Input : GeometryMaskExpression->GetInputsView())
187   Если (Input->InputName == OpacityPinName)
189     Записывает в GeometryMaskOpacityInput значение Input
190     Выходит из ближайшего цикла или switch — break;
194 Если (!GeometryMaskOpacityInput)
196   Возвращает true
199 Объявляет — const TArray<FExpressionOutput>& GeometryMaskExpressionOutputs = GeometryMaskExpression->GetOutputs();
201 Цикл — for (int32 OutputIndex = 0; OutputIndex < GeometryMaskExpressionOutputs.Num(); ++OutputIndex)
203   Если (GeometryMaskExpressionOutputs[OutputIndex].OutputName == OpacityPinName)
205     Записывает в GeometryMaskOpacityOutputIndex значение OutputIndex
206     Выходит из ближайшего цикла или switch — break;
210 Если (GeometryMaskOpacityOutputIndex == INDEX_NONE)
212   Возвращает true
216 Записывает в MultiplyInputA->Expression значение GeometryMaskExpression
217 Записывает в MultiplyInputA->OutputIndex значение GeometryMaskOpacityOutputIndex
218 Вызывает MultiplyInputA->SetMask(0, 0, 0, 0, 0)
221 Записывает в GeometryMaskOpacityInput->Expression значение CurrentExpression
222 Записывает в GeometryMaskOpacityInput->OutputIndex значение CurrentOutputIndex
223 Вызывает GeometryMaskOpacityInput->SetMask(CurrentMask, CurrentMaskR, CurrentMaskG, CurrentMaskB, CurrentMaskA)
225 Возвращает true
```

<a id="sym-303845"></a>

## UE::PSDImporterEditor::Private::GetLayerMaterialType

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.cpp, строка 228 · function

```
EPSDImporterLayerMaterialType UE::PSDImporterEditor::Private::GetLayerMaterialType(const TArray<FPSDFileLayer> & InLayers,int32 InLayerIndex)
```

AST · строки 228–257

```
230 Объявляет — EPSDImporterLayerMaterialType LayerType = EPSDImporterLayerMaterialType::Default;
232 Если (!InLayers.IsValidIndex(InLayerIndex))
234   Возвращает LayerType
237 Объявляет — const FPSDFileLayer& Layer = InLayers[InLayerIndex];
239 Если (Layer.HasMask())
241   Обновляет LayerType операцией |= с EPSDImporterLayerMaterialType::HasMask
244 Если (InLayerIndex > 0 && Layer.Clipping > 0)
246   Обновляет LayerType операцией |= с EPSDImporterLayerMaterialType::IsClipping
248   Объявляет — const FPSDFileLayer& PreviousLayer = InLayers[InLayerIndex - 1];
250   Если (PreviousLayer.HasMask())
252     Обновляет LayerType операцией |= с EPSDImporterLayerMaterialType::ClipHasMask
256 Возвращает LayerType
```

<a id="sym-303846"></a>

## UE::PSDImporterEditor::Private::FitMinClampMaxXY

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 17 · prototype

```
FIntPoint UE::PSDImporterEditor::Private::FitMinClampMaxXY(const FIntPoint & InSource,const int32 InMinSize,const int32 InMaxSize)
```

[Разбор связанной реализации](symbols-0304.md#sym-303840)

Комментарий исходника

```
Calculate an X and Y scale such that no one axis is smaller than MinSize, and then none larger than MaxSize.
The output can be therefore be smaller than MinSize, but not larger than MaxSize.
```

<a id="sym-303847"></a>

## UE::PSDImporterEditor::Private::FitMinClampMaxXY

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 19 · prototype

```
FVector2D UE::PSDImporterEditor::Private::FitMinClampMaxXY(const FVector2D & InSource,const int32 InMinSize,const int32 InMaxSize)
```

[Разбор связанной реализации](symbols-0304.md#sym-303841)

<a id="sym-303848"></a>

## UE::PSDImporterEditor::Private::SelectLayerTextureAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 21 · prototype

```
void UE::PSDImporterEditor::Private::SelectLayerTextureAsset(const FPSDFileLayer & InLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303842)

<a id="sym-303849"></a>

## UE::PSDImporterEditor::Private::SelectMaskTextureAsset

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 23 · prototype

```
void UE::PSDImporterEditor::Private::SelectMaskTextureAsset(const FPSDFileLayer & InLayer)
```

[Разбор связанной реализации](symbols-0304.md#sym-303843)

<a id="sym-303850"></a>

## UE::PSDImporterEditor::Private::AddOpacityParameterNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 29 · prototype

```
bool UE::PSDImporterEditor::Private::AddOpacityParameterNodes(UMaterial & InMaterial)
```

[Разбор связанной реализации](symbols-0304.md#sym-303844)

Комментарий исходника

```
Adds the global opacity parameter and, if it can, the geometry mask apply node.
Returns true if the material attribute input was changed.
```

<a id="sym-303851"></a>

## UE::PSDImporterEditor::Private::GetLayerMaterialType

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/PSDImporterEditorUtilities.h, строка 31 · prototype

```
EPSDImporterLayerMaterialType UE::PSDImporterEditor::Private::GetLayerMaterialType(const TArray<FPSDFileLayer> & InLayers,int32 InLayerIndex)
```

[Разбор связанной реализации](symbols-0304.md#sym-303845)

<a id="sym-303852"></a>

## FPSDImporterMaterialLibrary::GetMaterialFunction

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.cpp, строка 15 · function

```
UMaterialFunctionInterface * FPSDImporterMaterialLibrary::GetMaterialFunction(const TCHAR * InFunctionPath)
```

AST · строки 15–19

```
17 Объявляет — const TSoftObjectPtr<UMaterialFunctionInterface> FunctionPtr = TSoftObjectPtr<UMaterialFunctionInterface>(FSoftObjectPath(InFunctionPath));
18 Возвращает FunctionPtr.LoadSynchronous()
```

<a id="sym-303853"></a>

## FPSDImporterMaterialLibrary::CreateExpression

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.cpp, строка 21 · function

```
UMaterialExpression * FPSDImporterMaterialLibrary::CreateExpression(UMaterial & InMaterial,UClass & InExpressionClass)
```

Возвращает результат UMaterialEditingLibrary::CreateMaterialExpressionEx с аргументами  &InMaterial, /* Material Function */ nullptr, &InExpressionClass . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–28

```
23 Возвращает UMaterialEditingLibrary::CreateMaterialExpressionEx( &InMaterial, /* Material Function */ nullptr, &InExpressionClass )
```

<a id="sym-303854"></a>

## FPSDImporterMaterialLibrary::ResetTexture

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.cpp, строка 30 · function

```
void FPSDImporterMaterialLibrary::ResetTexture(APSDQuadMeshActor & InQuadMeshActor)
```

AST · строки 30–116

```
32 Объявляет — UMaterialInterface* Material = InQuadMeshActor.GetQuadMaterial();
34 Если (!Material)
36   Завершает вызов без значения
39 Объявляет — const FPSDFileLayer* Layer = InQuadMeshActor.GetLayer();
41 Если (!Layer)
43   Завершает вызов без значения
46 Если (UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>(Material))
48   Вызывает MIC->SetTextureParameterValueEditorOnly(UE::PSDImporter::LayerTextureParameterName, Layer->Texture.LoadSynchronous())
50   Вызывает MIC->SetVectorParameterValueEditorOnly(UE::PSDImporter::LayerBoundsParameterName, FLinearColor( Layer->Bounds.Min.X, Layer->Bounds.Min.Y, Layer->Bounds.Max.X, Layer->Bounds.Max.Y))
53   Если (UTexture* MaskTexture = Layer->Mask.LoadSynchronous())
55     Вызывает MIC->SetTextureParameterValueEditorOnly(UE::PSDImporter::MaskTextureParameterName, MaskTexture)
57     Вызывает MIC->SetVectorParameterValueEditorOnly(UE::PSDImporter::MaskBoundsParameterName, FLinearColor( Layer->MaskBounds.Min.X, Layer->MaskBounds.Min.Y, Layer->MaskBounds.Max.X, Layer->MaskBounds.Max.Y))
60     Вызывает MIC->SetScalarParameterValueEditorOnly(UE::PSDImporter::MaskDefaultValueParameterName, Layer->MaskDefaultValue)
63   Если (const FPSDFileLayer* ClippingLayer = InQuadMeshActor.GetClippingLayer())
65     Вызывает MIC->SetTextureParameterValueEditorOnly(UE::PSDImporter::ClippingLayerTextureParameterName, ClippingLayer->Texture.LoadSynchronous())
67     Вызывает MIC->SetVectorParameterValueEditorOnly(UE::PSDImporter::ClippingLayerBoundsParameterName, FLinearColor( ClippingLayer->Bounds.Min.X, ClippingLayer->Bounds.Min.Y, ClippingLayer->Bounds.Max.X, ClippingLayer->Bounds.Max.Y))
70     Если (UTexture* ClipMaskTexture = ClippingLayer->Mask.LoadSynchronous())
72       Вызывает MIC->SetTextureParameterValueEditorOnly(UE::PSDImporter::ClippingMaskTextureParameterName, ClipMaskTexture)
74       Вызывает MIC->SetVectorParameterValueEditorOnly(UE::PSDImporter::ClippingMaskBoundsParameterName, FLinearColor( ClippingLayer->MaskBounds.Min.X, ClippingLayer->MaskBounds.Min.Y, ClippingLayer->MaskBounds.Max.X, ClippingLayer->MaskBounds.Max.Y))
77       Вызывает MIC->SetScalarParameterValueEditorOnly(UE::PSDImporter::ClippingMaskDefaultValueParameterName, ClippingLayer->MaskDefaultValue)
81 Иначе
81   Если (UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(Material))
83     Вызывает MID->SetTextureParameterValue(UE::PSDImporter::LayerTextureParameterName, Layer->Texture.LoadSynchronous())
85     Вызывает MID->SetVectorParameterValue(UE::PSDImporter::LayerBoundsParameterName, FLinearColor( Layer->Bounds.Min.X, Layer->Bounds.Min.Y, Layer->Bounds.Max.X, Layer->Bounds.Max.Y))
88     Если (UTexture* MaskTexture = Layer->Mask.LoadSynchronous())
90       Вызывает MID->SetTextureParameterValue(UE::PSDImporter::MaskTextureParameterName, MaskTexture)
92       Вызывает MID->SetVectorParameterValue(UE::PSDImporter::MaskBoundsParameterName, FLinearColor( Layer->MaskBounds.Min.X, Layer->MaskBounds.Min.Y, Layer->MaskBounds.Max.X, Layer->MaskBounds.Max.Y))
95       Вызывает MID->SetScalarParameterValue(UE::PSDImporter::MaskDefaultValueParameterName, Layer->MaskDefaultValue)
98     Если (const FPSDFileLayer* ClippingLayer = InQuadMeshActor.GetClippingLayer())
100       Вызывает MID->SetTextureParameterValue(UE::PSDImporter::ClippingLayerTextureParameterName, ClippingLayer->Texture.LoadSynchronous())
102       Вызывает MID->SetVectorParameterValue(UE::PSDImporter::ClippingLayerBoundsParameterName, FLinearColor( ClippingLayer->Bounds.Min.X, ClippingLayer->Bounds.Min.Y, ClippingLayer->Bounds.Max.X, ClippingLayer->Bounds.Max.Y))
105       Если (UTexture* ClipMaskTexture = ClippingLayer->Mask.LoadSynchronous())
107         Вызывает MID->SetTextureParameterValue(UE::PSDImporter::ClippingMaskTextureParameterName, ClipMaskTexture)
109         Вызывает MID->SetVectorParameterValue(UE::PSDImporter::ClippingMaskBoundsParameterName, FLinearColor( ClippingLayer->MaskBounds.Min.X, ClippingLayer->MaskBounds.Min.Y, ClippingLayer->MaskBounds.Max.X, ClippingLayer->MaskBounds.Max.Y))
112         Вызывает MID->SetScalarParameterValue(UE::PSDImporter::ClippingMaskDefaultValueParameterName, ClippingLayer->MaskDefaultValue)
```

<a id="sym-303855"></a>

## FPSDImporterMaterialLibrary::GetMaterialFunction

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.h, строка 16 · prototype

```
UMaterialFunctionInterface * FPSDImporterMaterialLibrary::GetMaterialFunction(const TCHAR * InFunctionPath)
```

[Разбор связанной реализации](symbols-0304.md#sym-303852)

<a id="sym-303856"></a>

## FPSDImporterMaterialLibrary::CreateExpression

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.h, строка 18 · prototype

```
UMaterialExpression * FPSDImporterMaterialLibrary::CreateExpression(UMaterial & InMaterial,UClass & InExpressionClass)
```

[Разбор связанной реализации](symbols-0304.md#sym-303853)

<a id="sym-303857"></a>

## FPSDImporterMaterialLibrary::CreateExpression

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.h, строка 21 · function

```
InExpressionType * FPSDImporterMaterialLibrary::CreateExpression(UMaterial & InMaterial)
```

AST · строки 21–24

```
23 Возвращает Cast<InExpressionType>(CreateExpression(InMaterial, *InExpressionType::StaticClass()))
```

<a id="sym-303858"></a>

## FPSDImporterMaterialLibrary::ResetTexture

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialLibrary.h, строка 26 · prototype

```
void FPSDImporterMaterialLibrary::ResetTexture(APSDQuadMeshActor & InQuadMeshActor)
```

[Разбор связанной реализации](symbols-0304.md#sym-303854)

<a id="sym-303859"></a>

## FPSDImporterMaterialNodeArranger::ArrangeNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialNodeArranger.cpp, строка 21 · function

```
void FPSDImporterMaterialNodeArranger::ArrangeNodes(const FExpressionInput & InMaterialChannelInput)
```

AST · строки 21–30

```
23 Объявляет — using namespace UE::PSDImporterEditor::Private;
25 Если (InMaterialChannelInput.Expression)
28   Вызывает ArrangeNodes(*InMaterialChannelInput.Expression, FIntPoint(InitialHorizontalOffset, 0))
```

<a id="sym-303860"></a>

## FPSDImporterMaterialNodeArranger::ArrangeNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialNodeArranger.cpp, строка 32 · function

```
void FPSDImporterMaterialNodeArranger::ArrangeNodes(UMaterialExpression & InExpression,FIntPoint InPosition)
```

AST · строки 32–90

```
34 Объявляет — using namespace UE::PSDImporterEditor::Private;
37 Обновляет InPosition.X операцией -= с HorizontalOffsetPerLayer
39 Записывает в InExpression.MaterialExpressionEditorX значение InPosition.X
40 Записывает в InExpression.MaterialExpressionEditorY значение InPosition.Y
43 Записывает в InPosition.Y значение 0
46 Объявляет — TSet<UMaterialExpression*> ArrangedInputs;
47 Вызывает ArrangedInputs.Reserve(InExpression.CountInputs())
49 Цикл — for (FExpressionInputIterator Iter(&InExpression); Iter; ++Iter)
51   Объявляет — UMaterialExpression* Expression = Iter->Expression;
53   Если (!Expression || ArrangedInputs.Contains(Expression))
55     Переходит к следующей итерации — continue;
59   Если (Expression->IsA<UMaterialExpressionMaterialFunctionCall>())
61     Обновляет InPosition.X операцией -= с FunctionCallOffset
66   Если (Expression->IsA<UMaterialExpressionTextureSample>())
68     Обновляет InPosition.Y операцией -= с TextureSampleOffset
71   Вызывает ArrangeNodes(*Expression, InPosition)
74   Обновляет InPosition.Y операцией += с VerticalNodeOffset
77   Если (Expression->IsA<UMaterialExpressionMaterialFunctionCall>())
79     Обновляет InPosition.X операцией += с FunctionCallOffset
83   Если (Expression->IsA<UMaterialExpressionTextureSample>())
85     Обновляет InPosition.Y операцией += с TextureSampleOffset
88   Вызывает ArrangedInputs.Add(Expression)
```

<a id="sym-303861"></a>

## FPSDImporterMaterialNodeArranger::ArrangeNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialNodeArranger.h, строка 13 · prototype

```
void FPSDImporterMaterialNodeArranger::ArrangeNodes(const FExpressionInput & InMaterialChannelInput)
```

[Разбор связанной реализации](symbols-0304.md#sym-303859)

<a id="sym-303862"></a>

## FPSDImporterMaterialNodeArranger::ArrangeNodes

Plugins/Experimental/PSDImporter/Source/PSDImporterEditor/Private/Utils/PSDImporterMaterialNodeArranger.h, строка 16 · prototype

```
void FPSDImporterMaterialNodeArranger::ArrangeNodes(UMaterialExpression & InExpression,FIntPoint InPosition)
```

[Разбор связанной реализации](symbols-0304.md#sym-303860)

<a id="sym-303863"></a>

## Allocator::~Allocator

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdAllocator.h, строка 20 · prototype

```
Allocator::~Allocator(void)
```

Комментарий исходника

```
Empty destructor.
```

<a id="sym-303864"></a>

## Allocator::Allocate

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdAllocator.h, строка 23 · prototype

```
void * Allocator::Allocate(size_t size,size_t alignment)
```

Комментарий исходника

```
Allocates \a size bytes with a given \a alignment. The alignment must be a power-of-two.
```

<a id="sym-303865"></a>

## Allocator::Free

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdAllocator.h, строка 26 · prototype

```
void Allocator::Free(void * ptr)
```

Комментарий исходника

```
Frees an allocation.
```

<a id="sym-303866"></a>

## Allocator::DoAllocate

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdAllocator.h, строка 29 · prototype

```
void * Allocator::DoAllocate(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-303867"></a>

## Allocator::DoFree

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdAllocator.h, строка 30 · prototype

```
void Allocator::DoFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-303868"></a>

## bitUtil::IsPowerOfTwo

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdBitUtil.h, строка 18 · prototype

```
bool bitUtil::IsPowerOfTwo(T x)
```

[Одноимённые определения макроса](macros.md#macro-711)

Комментарий исходника

```
Returns whether a given number is a power-of-two.
```

<a id="sym-303869"></a>

## bitUtil::RoundUpToMultiple

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdBitUtil.h, строка 22 · prototype

```
T bitUtil::RoundUpToMultiple(T numToRound,T multipleOf)
```

Комментарий исходника

```
Rounds a number up to the next multiple of a power-of-two.
```

<a id="sym-303870"></a>

## bitUtil::RoundDownToMultiple

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdBitUtil.h, строка 26 · prototype

```
T bitUtil::RoundDownToMultiple(T numToRound,T multipleOf)
```

Комментарий исходника

```
Rounds a number down to the next multiple of a power-of-two.
```

<a id="sym-303871"></a>

## blendMode::KeyToEnum

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdBlendMode.h, строка 49 · prototype

```
Enum blendMode::KeyToEnum(uint32_t key)
```

Комментарий исходника

```
Converts a given \a key to the corresponding \ref blendMode::Enum.
```

<a id="sym-303872"></a>

## blendMode::ToString

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdBlendMode.h, строка 52 · prototype

```
const char * blendMode::ToString(Enum value)
```

Комментарий исходника

```
Converts any of the \ref blendMode::Enum values into a string literal.
```

<a id="sym-303873"></a>

## colorMode::ToString

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdColorMode.h, строка 27 · prototype

```
const char * colorMode::ToString(unsigned int value)
```

Комментарий исходника

```
Converts any of the \ref colorMode::Enum values into a string literal.
```

<a id="sym-303874"></a>

## imageUtil::DecompressRle

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdDecompressRle.h, строка 13 · prototype

```
void imageUtil::DecompressRle(const uint8_t * PSD_RESTRICT src,unsigned int srcSize,uint8_t * PSD_RESTRICT dest,unsigned int size)
```

Комментарий исходника

```
\ingroup ImageUtil
Decompresses a block of RLE encoded data using the PackBits (http://en.wikipedia.org/wiki/PackBits) algorithm.
```

<a id="sym-303875"></a>

## imageUtil::CompressRle

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdDecompressRle.h, строка 18 · prototype

```
unsigned int imageUtil::CompressRle(const uint8_t * PSD_RESTRICT src,uint8_t * PSD_RESTRICT dest,unsigned int size)
```

Комментарий исходника

```
\ingroup ImageUtil
Compresses a block of data to RLE encoded data using the PackBits (http://en.wikipedia.org/wiki/PackBits) algorithm.
\a dest must hold \a size * 2 bytes.
```

<a id="sym-303876"></a>

## endianUtil::BigEndianToNative

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdEndianConversion.h, строка 18 · prototype

```
PSD_INLINE T endianUtil::BigEndianToNative(T value)
```

Комментарий исходника

```
Converts from big-endian to native-endian, and returns the converted value.
```

<a id="sym-303877"></a>

## endianUtil::LittleEndianToNative

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdEndianConversion.h, строка 22 · prototype

```
PSD_INLINE T endianUtil::LittleEndianToNative(T value)
```

Комментарий исходника

```
Converts from little-endian to native-endian, and returns the converted value.
```

<a id="sym-303878"></a>

## endianUtil::NativeToBigEndian

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdEndianConversion.h, строка 26 · prototype

```
PSD_INLINE T endianUtil::NativeToBigEndian(T value)
```

Комментарий исходника

```
Converts from native-endian to big-endian, and returns the converted value.
```

<a id="sym-303879"></a>

## endianUtil::NativeToLittleEndian

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdEndianConversion.h, строка 30 · prototype

```
PSD_INLINE T endianUtil::NativeToLittleEndian(T value)
```

Комментарий исходника

```
Converts from native-endian to little-endian, and returns the converted value.
```

<a id="sym-303880"></a>

## CreateExportDocument

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 22 · prototype

```
ExportDocument * CreateExportDocument(Allocator * allocator,unsigned int canvasWidth,unsigned int canvasHeight,unsigned int bitsPerChannel,exportColorMode::Enum colorMode)
```

Комментарий исходника

```
\ingroup Exporter
Creates a new document suited for exporting a PSD file. The returned document needs to be freed
by a call to \ref DestroyExportDocument.
```

<a id="sym-303881"></a>

## DestroyExportDocument

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 26 · prototype

```
void DestroyExportDocument(ExportDocument * & document,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Exporter
Destroys and nullifies the given \a document previously created by a call to \ref CreateExportDocument.
```

<a id="sym-303882"></a>

## AddMetaData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 32 · prototype

```
unsigned int AddMetaData(ExportDocument * document,Allocator * allocator,const char * name,const char * value)
```

Комментарий исходника

```
\ingroup Exporter
Adds meta data to a document. The contents of \a name and \a value are copied. The returned index can be used to update existing meta data
by a call to \ref UpdateMetaData.
```

<a id="sym-303883"></a>

## UpdateMetaData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 36 · prototype

```
void UpdateMetaData(ExportDocument * document,Allocator * allocator,unsigned int index,const char * name,const char * value)
```

Комментарий исходника

```
\ingroup Exporter
Updates existing meta data at the given \a index.
```

<a id="sym-303884"></a>

## SetICCProfile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 41 · prototype

```
void SetICCProfile(ExportDocument * document,Allocator * allocator,void * rawProfileData,uint32_t size)
```

Комментарий исходника

```
\ingroup Exporter
Sets the ICC profile of a document. The contents of \a rawProfileData are copied.
```

<a id="sym-303885"></a>

## SetEXIFData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 45 · prototype

```
void SetEXIFData(ExportDocument * document,Allocator * allocator,void * rawExifData,uint32_t size)
```

Комментарий исходника

```
\ingroup Exporter
Sets the EXIF data of a document. The contents of \a rawExitData are copied.
```

<a id="sym-303886"></a>

## SetJpegThumbnail

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 49 · prototype

```
void SetJpegThumbnail(ExportDocument * document,Allocator * allocator,uint32_t width,uint32_t height,void * rawJpegData,uint32_t size)
```

Комментарий исходника

```
\ingroup Exporter
Sets the JPEG thumbnail of a document. The contents of \a rawJpegData are copied.
```

<a id="sym-303887"></a>

## AddLayer

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 54 · prototype

```
unsigned int AddLayer(ExportDocument * document,Allocator * allocator,const char * name)
```

Комментарий исходника

```
\ingroup Exporter
Adds a layer to a document. The returned index can be used to update layer data by a call to \ref UpdateLayer.
```

<a id="sym-303888"></a>

## UpdateLayer

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 60 · prototype

```
void UpdateLayer(ExportDocument * document,Allocator * allocator,unsigned int layerIndex,exportChannel::Enum channel,int left,int top,int right,int bottom,const uint8_t * planarData,compressionType::Enum compression)
```

Комментарий исходника

```
\ingroup Exporter
Updates a layer with planar 8-bit data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold "width*height" bytes, where width = \a right - \a left and height = \a botttom - \a top.
Note that individual layers can be smaller and/or larger than the canvas in PSD documents.
```

<a id="sym-303889"></a>

## UpdateLayer

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 66 · prototype

```
void UpdateLayer(ExportDocument * document,Allocator * allocator,unsigned int layerIndex,exportChannel::Enum channel,int left,int top,int right,int bottom,const uint16_t * planarData,compressionType::Enum compression)
```

Комментарий исходника

```
\ingroup Exporter
Updates a layer with planar 16-bit data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold "width*height*2" bytes, where width = \a right - \a left and height = \a botttom - \a top.
Note that individual layers can be smaller and/or larger than the canvas in PSD documents.
```

<a id="sym-303890"></a>

## UpdateLayer

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 72 · prototype

```
void UpdateLayer(ExportDocument * document,Allocator * allocator,unsigned int layerIndex,exportChannel::Enum channel,int left,int top,int right,int bottom,const float32_t * planarData,compressionType::Enum compression)
```

Комментарий исходника

```
\ingroup Exporter
Updates a layer with planar 32-bit data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold "width*height*4" bytes, where width = \a right - \a left and height = \a botttom - \a top.
Note that individual layers can be smaller and/or larger than the canvas in PSD documents.
```

<a id="sym-303891"></a>

## AddAlphaChannel

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 77 · prototype

```
unsigned int AddAlphaChannel(ExportDocument * document,Allocator * allocator,const char * name,uint16_t r,uint16_t g,uint16_t b,uint16_t a,uint16_t opacity,AlphaChannel::Mode::Enum mode)
```

Комментарий исходника

```
\ingroup Exporter
Adds an alpha channel to a document. The returned index can be used to update channel data by a call to \ref UpdateChannel.
```

<a id="sym-303892"></a>

## UpdateChannel

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 82 · prototype

```
void UpdateChannel(ExportDocument * document,Allocator * allocator,unsigned int channelIndex,const uint8_t * data)
```

Комментарий исходника

```
\ingroup Exporter
Updates a channel with 8-bit data. The function internally takes ownership over all data, so image data passed to this function can be freed afterwards.
Data must hold width*height bytes.
```

<a id="sym-303893"></a>

## UpdateChannel

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 87 · prototype

```
void UpdateChannel(ExportDocument * document,Allocator * allocator,unsigned int channelIndex,const uint16_t * data)
```

Комментарий исходника

```
\ingroup Exporter
Updates a channel with 16-bit data. The function internally takes ownership over all data, so image data passed to this function can be freed afterwards.
Data must hold width*height*2 bytes.
```

<a id="sym-303894"></a>

## UpdateChannel

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 92 · prototype

```
void UpdateChannel(ExportDocument * document,Allocator * allocator,unsigned int channelIndex,const float32_t * data)
```

Комментарий исходника

```
\ingroup Exporter
Updates a channel with 32-bit data. The function internally takes ownership over all data, so image data passed to this function can be freed afterwards.
Data must hold width*height*4 bytes.
```

<a id="sym-303895"></a>

## UpdateMergedImage

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 98 · prototype

```
void UpdateMergedImage(ExportDocument * document,Allocator * allocator,const uint8_t * planarDataR,const uint8_t * planarDataG,const uint8_t * planarDataB)
```

Комментарий исходника

```
\ingroup Exporter
Updates the merged image data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold width*height bytes.
```

<a id="sym-303896"></a>

## UpdateMergedImage

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 103 · prototype

```
void UpdateMergedImage(ExportDocument * document,Allocator * allocator,const uint16_t * planarDataR,const uint16_t * planarDataG,const uint16_t * planarDataB)
```

Комментарий исходника

```
\ingroup Exporter
Updates the merged image data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold width*height*2 bytes.
```

<a id="sym-303897"></a>

## UpdateMergedImage

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 108 · prototype

```
void UpdateMergedImage(ExportDocument * document,Allocator * allocator,const float32_t * planarDataR,const float32_t * planarDataG,const float32_t * planarDataB)
```

Комментарий исходника

```
\ingroup Exporter
Updates the merged image data. The function internally takes ownership over all data, so planar image data passed to this function can be freed afterwards.
Planar data must hold width*height*4 bytes.
```

<a id="sym-303898"></a>

## WriteDocument

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdExport.h, строка 113 · prototype

```
void WriteDocument(ExportDocument * document,Allocator * allocator,File * file)
```

Комментарий исходника

```
\ingroup Exporter
Exports a document to the given file.
```

<a id="sym-303899"></a>

## File::File

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 30 · prototype

```
File::File(Allocator * allocator)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-303900"></a>

## File::~File

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 33 · prototype

```
File::~File(void)
```

Комментарий исходника

```
Empty destructor.
```

<a id="sym-303901"></a>

## File::OpenRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 36 · prototype

```
bool File::OpenRead(const wchar_t * filename)
```

Комментарий исходника

```
Tries to open a file for reading, and returns whether the operation was successful.
```

<a id="sym-303902"></a>

## File::OpenWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 39 · prototype

```
bool File::OpenWrite(const wchar_t * filename)
```

Комментарий исходника

```
Tries to open a file for writing, and returns whether the operation was successful.
```

<a id="sym-303903"></a>

## File::Close

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 42 · prototype

```
bool File::Close(void)
```

Комментарий исходника

```
Tries to close a file, and returns whether the operation was successful.
```

<a id="sym-303904"></a>

## File::Read

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 46 · prototype

```
ReadOperation File::Read(void * buffer,uint32_t count,uint64_t position)
```

Комментарий исходника

```
Asynchronously loads count bytes into the buffer, reading from position in the file.
The returned ReadOperation must be used in a call to WaitForRead() in order to free resources associated with it.
```

<a id="sym-303905"></a>

## File::WaitForRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 49 · prototype

```
bool File::WaitForRead(ReadOperation & operation)
```

Комментарий исходника

```
Waits until the read operation associated with the given object is finished, and deletes its internal resources.
```

<a id="sym-303906"></a>

## File::Write

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 53 · prototype

```
WriteOperation File::Write(const void * buffer,uint32_t count,uint64_t position)
```

Комментарий исходника

```
Asynchronously writes count bytes from the buffer, writing to position in the file.
The returned WriteOperation must be used in a call to WaitForWrite() in order to free resources associated with it.
```

<a id="sym-303907"></a>

## File::WaitForWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 56 · prototype

```
bool File::WaitForWrite(WriteOperation & operation)
```

Комментарий исходника

```
Waits until the write operation associated with the given object is finished, and deletes its internal resources.
```

<a id="sym-303908"></a>

## File::GetSize

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 60 · prototype

```
uint64_t File::GetSize(void) const
```

Комментарий исходника

```
Returns the size of the file. Calling this method is only valid on a file that has successfully been opened by a call to Open() previously.
If the function fails, 0 will be returned.
```

<a id="sym-303909"></a>

## File::DoOpenRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 66 · prototype

```
bool File::DoOpenRead(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303910"></a>

## File::DoOpenWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 67 · prototype

```
bool File::DoOpenWrite(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303911"></a>

## File::DoClose

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 68 · prototype

```
bool File::DoClose(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-303912"></a>

## File::DoRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 70 · prototype

```
ReadOperation File::DoRead(void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303913"></a>

## File::DoWaitForRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 71 · prototype

```
bool File::DoWaitForRead(ReadOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303914"></a>

## File::DoWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 73 · prototype

```
WriteOperation File::DoWrite(const void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303915"></a>

## File::DoWaitForWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 74 · prototype

```
bool File::DoWaitForWrite(WriteOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303916"></a>

## File::DoGetSize

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFile.h, строка 76 · prototype

```
uint64_t File::DoGetSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-303917"></a>

## util::FixedSizeString::Clear

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 30 · prototype

```
void util::FixedSizeString::Clear(void)
```

Комментарий исходника

```
\brief Clears the string such that GetLength() yields 0.
\remark After calling Clear(), no assumptions about the characters stored in the internal array should be made.
```

<a id="sym-303918"></a>

## util::FixedSizeString::Assign

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 34 · prototype

```
void util::FixedSizeString::Assign(const char * const str)
```

Комментарий исходника

```
Assigns a string.
```

<a id="sym-303919"></a>

## util::FixedSizeString::Append

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 38 · prototype

```
void util::FixedSizeString::Append(const char * str)
```

Комментарий исходника

```
Appends a string.
```

<a id="sym-303920"></a>

## util::FixedSizeString::Append

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 41 · prototype

```
void util::FixedSizeString::Append(const char * str,size_t count)
```

Комментарий исходника

```
Appends part of another string.
```

<a id="sym-303921"></a>

## util::FixedSizeString::IsEqual

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 45 · prototype

```
bool util::FixedSizeString::IsEqual(const char * other) const
```

Комментарий исходника

```
Returns whether the string equals a given string.
```

<a id="sym-303922"></a>

## util::FixedSizeString::operator []

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 49 · function

```
char & util::FixedSizeString::operator [](size_t i)
```

Границы Ctags · строки 49–54

```
52 Вызывает PSD_ASSERT(i <= m_length, "Character cannot be accessed. Subscript out of range.")
53 Возвращает m_string[i]
```

<a id="sym-303923"></a>

## util::FixedSizeString::operator []

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 57 · function

```
const char & util::FixedSizeString::operator [](size_t i) const
```

Границы Ctags · строки 57–62

```
60 Вызывает PSD_ASSERT(i <= m_length, "Character cannot be accessed. Subscript out of range.")
61 Возвращает m_string[i]
```

<a id="sym-303924"></a>

## util::FixedSizeString::c_str

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 65 · function

```
const char * util::FixedSizeString::c_str(void) const
```

AST · строки 65–68

```
67 Возвращает m_string
```

<a id="sym-303925"></a>

## util::FixedSizeString::GetLength

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 71 · function

```
size_t util::FixedSizeString::GetLength(void) const
```

AST · строки 71–74

```
73 Возвращает m_length
```

<a id="sym-303926"></a>

## util::FixedSizeString::ToLower

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 77 · prototype

```
void util::FixedSizeString::ToLower(void)
```

Комментарий исходника

```
Converts all characters to lower-case characters.
```

<a id="sym-303927"></a>

## util::FixedSizeString::ToUpper

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdFixedSizeString.h, строка 80 · prototype

```
void util::FixedSizeString::ToUpper(void)
```

Комментарий исходника

```
Converts all characters to upper-case characters.
```

<a id="sym-303928"></a>

## imageUtil::InterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 15 · prototype

```
void imageUtil::InterleaveRGB(const uint8_t * PSD_RESTRICT srcR,const uint8_t * PSD_RESTRICT srcG,const uint8_t * PSD_RESTRICT srcB,uint8_t alpha,uint8_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 8-bit RGB data into interleaved RGBA data with a constant, predefined alpha.
The destination buffer \a dest must hold "width*height*4" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303929"></a>

## imageUtil::InterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 21 · prototype

```
void imageUtil::InterleaveRGBA(const uint8_t * PSD_RESTRICT srcR,const uint8_t * PSD_RESTRICT srcG,const uint8_t * PSD_RESTRICT srcB,const uint8_t * PSD_RESTRICT srcA,uint8_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 8-bit RGBA data into interleaved RGBA data.
The destination buffer \a dest must hold "width*height*4" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303930"></a>

## imageUtil::InterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 28 · prototype

```
void imageUtil::InterleaveRGB(const uint16_t * PSD_RESTRICT srcR,const uint16_t * PSD_RESTRICT srcG,const uint16_t * PSD_RESTRICT srcB,uint16_t alpha,uint16_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 16-bit RGB data into interleaved RGBA data with a constant, predefined alpha.
The destination buffer \a dest must hold "width*height*8" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303931"></a>

## imageUtil::InterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 34 · prototype

```
void imageUtil::InterleaveRGBA(const uint16_t * PSD_RESTRICT srcR,const uint16_t * PSD_RESTRICT srcG,const uint16_t * PSD_RESTRICT srcB,const uint16_t * PSD_RESTRICT srcA,uint16_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 16-bit RGBA data into interleaved RGBA data.
The destination buffer \a dest must hold "width*height*8" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303932"></a>

## imageUtil::InterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 41 · prototype

```
void imageUtil::InterleaveRGB(const float32_t * PSD_RESTRICT srcR,const float32_t * PSD_RESTRICT srcG,const float32_t * PSD_RESTRICT srcB,float32_t alpha,float32_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 32-bit RGB data into interleaved RGBA data with a constant, predefined alpha.
The destination buffer \a dest must hold "width*height*16" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303933"></a>

## imageUtil::InterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 47 · prototype

```
void imageUtil::InterleaveRGBA(const float32_t * PSD_RESTRICT srcR,const float32_t * PSD_RESTRICT srcG,const float32_t * PSD_RESTRICT srcB,const float32_t * PSD_RESTRICT srcA,float32_t * PSD_RESTRICT dest,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns planar 32-bit RGBA data into interleaved RGBA data.
The destination buffer \a dest must hold "width*height*16" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303934"></a>

## imageUtil::DeinterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 54 · prototype

```
void imageUtil::DeinterleaveRGB(const uint8_t * PSD_RESTRICT rgb,uint8_t * PSD_RESTRICT destR,uint8_t * PSD_RESTRICT destG,uint8_t * PSD_RESTRICT destB,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 8-bit RGB data into planar 8-bit data.
The destination buffers must hold "width*height" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303935"></a>

## imageUtil::DeinterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 60 · prototype

```
void imageUtil::DeinterleaveRGBA(const uint8_t * PSD_RESTRICT rgba,uint8_t * PSD_RESTRICT destR,uint8_t * PSD_RESTRICT destG,uint8_t * PSD_RESTRICT destB,uint8_t * PSD_RESTRICT destA,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 8-bit RGBA data into planar 8-bit data.
The destination buffers must hold "width*height" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303936"></a>

## imageUtil::DeinterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 67 · prototype

```
void imageUtil::DeinterleaveRGB(const uint16_t * PSD_RESTRICT rgb,uint16_t * PSD_RESTRICT destR,uint16_t * PSD_RESTRICT destG,uint16_t * PSD_RESTRICT destB,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 16-bit RGB data into planar 16-bit data.
The destination buffers must hold "width*height*2" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303937"></a>

## imageUtil::DeinterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 73 · prototype

```
void imageUtil::DeinterleaveRGBA(const uint16_t * PSD_RESTRICT rgba,uint16_t * PSD_RESTRICT destR,uint16_t * PSD_RESTRICT destG,uint16_t * PSD_RESTRICT destB,uint16_t * PSD_RESTRICT destA,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 16-bit RGBA data into planar 16-bit data.
The destination buffers must hold "width*height*2" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303938"></a>

## imageUtil::DeinterleaveRGB

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 80 · prototype

```
void imageUtil::DeinterleaveRGB(const float32_t * PSD_RESTRICT rgb,float32_t * PSD_RESTRICT destR,float32_t * PSD_RESTRICT destG,float32_t * PSD_RESTRICT destB,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 32-bit RGB data into planar 32-bit data.
The destination buffers must hold "width*height*4" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303939"></a>

## imageUtil::DeinterleaveRGBA

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdInterleave.h, строка 86 · prototype

```
void imageUtil::DeinterleaveRGBA(const float32_t * PSD_RESTRICT rgba,float32_t * PSD_RESTRICT destR,float32_t * PSD_RESTRICT destG,float32_t * PSD_RESTRICT destB,float32_t * PSD_RESTRICT destA,unsigned int width,unsigned int height)
```

Комментарий исходника

```
\ingroup ImageUtil
Turns interleaved 32-bit RGBA data into planar 32-bit data.
The destination buffers must hold "width*height*4" bytes.
\remark All given buffers (both source and destination) must be aligned to 16 bytes.
```

<a id="sym-303940"></a>

## imageUtil::CopyLayerData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdLayerCanvasCopy.h, строка 13 · prototype

```
void imageUtil::CopyLayerData(const uint8_t * PSD_RESTRICT layerData,uint8_t * PSD_RESTRICT canvasData,int layerLeft,int layerTop,int layerRight,int layerBottom,unsigned int canvasWidth,unsigned int canvasHeight)
```

Комментарий исходника

```
\ingroup ImageUtil
Copies 8-bit planar layer data to a canvas. Only the parts overlapping the canvas will be copied to it.
```

<a id="sym-303941"></a>

## imageUtil::CopyLayerData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdLayerCanvasCopy.h, строка 17 · prototype

```
void imageUtil::CopyLayerData(const uint16_t * PSD_RESTRICT layerData,uint16_t * PSD_RESTRICT canvasData,int layerLeft,int layerTop,int layerRight,int layerBottom,unsigned int canvasWidth,unsigned int canvasHeight)
```

Комментарий исходника

```
\ingroup ImageUtil
Copies 16-bit planar layer data to a canvas. Only the parts overlapping the canvas will be copied to it.
```

<a id="sym-303942"></a>

## imageUtil::CopyLayerData

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdLayerCanvasCopy.h, строка 21 · prototype

```
void imageUtil::CopyLayerData(const float32_t * PSD_RESTRICT layerData,float32_t * PSD_RESTRICT canvasData,int layerLeft,int layerTop,int layerRight,int layerBottom,unsigned int canvasWidth,unsigned int canvasHeight)
```

Комментарий исходника

```
\ingroup ImageUtil
Copies 32-bit planar layer data to a canvas. Only the parts overlapping the canvas will be copied to it.
```

<a id="sym-303943"></a>

## MallocAllocator::DoAllocate

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMallocAllocator.h, строка 17 · prototype

```
void * MallocAllocator::DoAllocate(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-303944"></a>

## MallocAllocator::DoFree

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMallocAllocator.h, строка 18 · prototype

```
void MallocAllocator::DoFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-303945"></a>

## memoryUtil::Allocate

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMemoryUtil.h, строка 20 · prototype

```
T * memoryUtil::Allocate(Allocator * allocator)
```

Комментарий исходника

```
Allocates memory for an instance of type T, using T's default alignment.
```

<a id="sym-303946"></a>

## memoryUtil::AllocateArray

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMemoryUtil.h, строка 25 · prototype

```
T * memoryUtil::AllocateArray(Allocator * allocator,size_t count)
```

Комментарий исходника

```
Allocates memory for \a count instances of type T, using T's default alignment.
\remark Note that this does not call any constructors, and hence only works for POD types.
```

<a id="sym-303947"></a>

## memoryUtil::Free

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMemoryUtil.h, строка 29 · prototype

```
void memoryUtil::Free(Allocator * allocator,T * & ptr)
```

Комментарий исходника

```
Frees memory previously allocated with \a allocator, and nullifies \a ptr.
```

<a id="sym-303948"></a>

## memoryUtil::FreeArray

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdMemoryUtil.h, строка 34 · prototype

```
void memoryUtil::FreeArray(Allocator * allocator,T * & ptr)
```

Комментарий исходника

```
Frees an array previously allocated with \a allocator, and nullifies \a ptr.
\remark Note that this does not call any destructors, and hence only works for POD types.
```

<a id="sym-303949"></a>

## NativeFile::NativeFile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 18 · prototype

```
NativeFile::NativeFile(Allocator * allocator)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-303950"></a>

## NativeFile::DoOpenRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 21 · prototype

```
bool NativeFile::DoOpenRead(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303951"></a>

## NativeFile::DoOpenWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 22 · prototype

```
bool NativeFile::DoOpenWrite(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303952"></a>

## NativeFile::DoClose

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 23 · prototype

```
bool NativeFile::DoClose(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-303953"></a>

## NativeFile::DoRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 25 · prototype

```
File::ReadOperation NativeFile::DoRead(void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303954"></a>

## NativeFile::DoWaitForRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 26 · prototype

```
bool NativeFile::DoWaitForRead(File::ReadOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303955"></a>

## NativeFile::DoWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 28 · prototype

```
File::WriteOperation NativeFile::DoWrite(const void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303956"></a>

## NativeFile::DoWaitForWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 29 · prototype

```
bool NativeFile::DoWaitForWrite(File::WriteOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303957"></a>

## NativeFile::DoGetSize

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile.h, строка 31 · prototype

```
uint64_t NativeFile::DoGetSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-303958"></a>

## NativeFile::NativeFile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 18 · prototype

```
NativeFile::NativeFile(Allocator * allocator)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-303959"></a>

## NativeFile::DoOpenRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 21 · prototype

```
bool NativeFile::DoOpenRead(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303960"></a>

## NativeFile::DoOpenWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 22 · prototype

```
bool NativeFile::DoOpenWrite(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303961"></a>

## NativeFile::DoClose

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 23 · prototype

```
bool NativeFile::DoClose(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-303962"></a>

## NativeFile::DoRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 25 · prototype

```
File::ReadOperation NativeFile::DoRead(void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303963"></a>

## NativeFile::DoWaitForRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 26 · prototype

```
bool NativeFile::DoWaitForRead(File::ReadOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303964"></a>

## NativeFile::DoWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 28 · prototype

```
File::WriteOperation NativeFile::DoWrite(const void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303965"></a>

## NativeFile::DoWaitForWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 29 · prototype

```
bool NativeFile::DoWaitForWrite(File::WriteOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303966"></a>

## NativeFile::DoGetSize

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Linux.h, строка 31 · prototype

```
uint64_t NativeFile::DoGetSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-303967"></a>

## NativeFile::NativeFile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 26 · prototype

```
NativeFile::NativeFile(Allocator * allocator)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-303968"></a>

## NativeFile::DoOpenRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 29 · prototype

```
bool NativeFile::DoOpenRead(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303969"></a>

## NativeFile::DoOpenWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 30 · prototype

```
bool NativeFile::DoOpenWrite(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-303970"></a>

## NativeFile::DoClose

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 31 · prototype

```
bool NativeFile::DoClose(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-303971"></a>

## NativeFile::DoRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 33 · prototype

```
File::ReadOperation NativeFile::DoRead(void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303972"></a>

## NativeFile::DoWaitForRead

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 34 · prototype

```
bool NativeFile::DoWaitForRead(File::ReadOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303973"></a>

## NativeFile::DoWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 36 · prototype

```
File::WriteOperation NativeFile::DoWrite(const void * buffer,uint32_t count,uint64_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-303974"></a>

## NativeFile::DoWaitForWrite

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 37 · prototype

```
bool NativeFile::DoWaitForWrite(File::WriteOperation & operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-303975"></a>

## NativeFile::DoGetSize

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdNativeFile_Mac.h, строка 39 · prototype

```
uint64_t NativeFile::DoGetSize(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-303976"></a>

## ParseColorModeDataSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseColorModeDataSection.h, строка 19 · prototype

```
ColorModeDataSection * ParseColorModeDataSection(const Document * document,File * file,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Parses the color mode data section in the document, and returns a newly created instance that needs to be freed
by a call to \ref DestroyColorModeDataSection.
\remark This function does not yet parse meaningful data.
```

<a id="sym-303977"></a>

## DestroyColorModeDataSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseColorModeDataSection.h, строка 23 · prototype

```
void DestroyColorModeDataSection(ColorModeDataSection * & section,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Destroys and nullifies the given \a section previously created by a call to \ref ParseColorModeDataSection.
```

<a id="sym-303978"></a>

## CreateDocument

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseDocument.h, строка 17 · prototype

```
Document * CreateDocument(File * file,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Parses only the header and section offsets, and returns a newly created document that needs to be freed
by a call to \ref DestroyDocument.
```

<a id="sym-303979"></a>

## DestroyDocument

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseDocument.h, строка 21 · prototype

```
void DestroyDocument(Document * & document,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Destroys and nullifies the given \a document previously created by a call to \ref CreateDocument.
```

<a id="sym-303980"></a>

## ParseImageDataSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseImageDataSection.h, строка 20 · prototype

```
ImageDataSection * ParseImageDataSection(const Document * document,File * file,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Parses the image data section in the document, and returns a newly created instance that needs to be freed
by a call to \ref DestroyImageDataSection.
\remark It is valid to parse different sections of a document (e.g. using \ref ParseImageResourcesSection, \ref ParseImageDataSection,
or \ref ParseLayerMaskSection) in parallel from different threads.
```

<a id="sym-303981"></a>

## DestroyImageDataSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseImageDataSection.h, строка 24 · prototype

```
void DestroyImageDataSection(ImageDataSection * & section,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Destroys and nullifies the given \a section previously created by a call to \ref ParseImageDataSection.
```

<a id="sym-303982"></a>

## ParseImageResourcesSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseImageResourcesSection.h, строка 20 · prototype

```
ImageResourcesSection * ParseImageResourcesSection(const Document * document,File * file,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Parses the image resources section in the document, and returns a newly created instance that needs to be freed
by a call to \ref DestroyImageResourcesSection.
\remark It is valid to parse different sections of a document (e.g. using \ref ParseImageResourcesSection, \ref ParseImageDataSection,
or \ref ParseLayerMaskSection) in parallel from different threads.
```

<a id="sym-303983"></a>

## DestroyImageResourcesSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseImageResourcesSection.h, строка 24 · prototype

```
void DestroyImageResourcesSection(ImageResourcesSection * & section,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Destroys and nullifies the given \a section previously created by a call to \ref ParseImageResourcesSection.
```

<a id="sym-303984"></a>

## ParseLayerMaskSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseLayerMaskSection.h, строка 22 · prototype

```
LayerMaskSection * ParseLayerMaskSection(const Document * document,File * file,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Parses the layer mask section in the document, and returns a newly created instance that needs to be freed
by a call to \ref DestroyLayerMaskSection. This function does not extract layer data yet, that has to be done
by a call to \ref ExtractLayer for each layer.
\remark It is valid to parse different sections of a document (e.g. using \ref ParseImageResourcesSection, \ref ParseImageDataSection,
or \ref ParseLayerMaskSection) in parallel from different threads.
```

<a id="sym-303985"></a>

## ExtractLayer

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseLayerMaskSection.h, строка 27 · prototype

```
void ExtractLayer(const Document * document,File * file,Allocator * allocator,Layer * layer)
```

Комментарий исходника

```
\ingroup Parser
Extracts data for a given \a layer.
\remark It is valid and suggested to extract the data of individual layers from multiple threads in parallel.
```

<a id="sym-303986"></a>

## DestroyLayerMaskSection

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdParseLayerMaskSection.h, строка 31 · prototype

```
void DestroyLayerMaskSection(LayerMaskSection * & section,Allocator * allocator)
```

Комментарий исходника

```
\ingroup Parser
Destroys and nullifies the given \a section previously created by a call to \ref ParseLayerMaskSection.
```

<a id="sym-303987"></a>

## stringUtil::ConvertWString

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdStringUtil.h, строка 17 · prototype

```
char * stringUtil::ConvertWString(const wchar_t * ws,Allocator * alloc)
```

Комментарий исходника

```

\brief Convert wchar_t * to char *

\param ws The wide string
\param alloc The mem allocator
\return char* nullptr on error
```

<a id="sym-303988"></a>

## SyncFileReader::SyncFileReader

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileReader.h, строка 23 · prototype

```
SyncFileReader::SyncFileReader(File * file)
```

Комментарий исходника

```
Constructor initializing the internal read position to zero.
\remark The given \a file must already be open.
```

<a id="sym-303989"></a>

## SyncFileReader::Read

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileReader.h, строка 26 · prototype

```
void SyncFileReader::Read(void * buffer,uint32_t count)
```

Комментарий исходника

```
Reads \a count bytes into \a buffer synchronously, incrementing the internal read position.
```

<a id="sym-303990"></a>

## SyncFileReader::Skip

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileReader.h, строка 29 · prototype

```
void SyncFileReader::Skip(uint64_t count)
```

Комментарий исходника

```
Skips \a count bytes.
```

<a id="sym-303991"></a>

## SyncFileReader::SetPosition

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileReader.h, строка 32 · prototype

```
void SyncFileReader::SetPosition(uint64_t position)
```

Комментарий исходника

```
Sets the internal read position for the next call to Read().
```

<a id="sym-303992"></a>

## SyncFileReader::GetPosition

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileReader.h, строка 35 · prototype

```
uint64_t SyncFileReader::GetPosition(void) const
```

Комментарий исходника

```
Returns the internal read position.
```

<a id="sym-303993"></a>

## fileUtil::ReadFromFile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileUtil.h, строка 20 · prototype

```
T fileUtil::ReadFromFile(SyncFileReader & reader)
```

Комментарий исходника

```
Reads built-in data types from a file.
```

<a id="sym-303994"></a>

## fileUtil::ReadFromFileBE

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileUtil.h, строка 25 · prototype

```
T fileUtil::ReadFromFileBE(SyncFileReader & reader)
```

Комментарий исходника

```
Reads built-in data types from a file, assuming they are stored as big-endian data.
The read value is automatically converted to the native endianness.
```

<a id="sym-303995"></a>

## fileUtil::WriteToFile

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileUtil.h, строка 29 · prototype

```
void fileUtil::WriteToFile(SyncFileWriter & writer,const T & data)
```

Комментарий исходника

```
Writes built-in data types to a file.
```

<a id="sym-303996"></a>

## fileUtil::WriteToFileBE

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileUtil.h, строка 34 · prototype

```
void fileUtil::WriteToFileBE(SyncFileWriter & writer,const T & data)
```

Комментарий исходника

```
Writes built-in data types to a file, assuming they are to be stored as big-endian data.
The write value is automatically converted to the native endianness.
```

<a id="sym-303997"></a>

## SyncFileWriter::SyncFileWriter

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileWriter.h, строка 22 · prototype

```
SyncFileWriter::SyncFileWriter(File * file)
```

Комментарий исходника

```
Constructor initializing the internal write position to zero.
\remark The given \a file must already be open.
```

<a id="sym-303998"></a>

## SyncFileWriter::Write

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileWriter.h, строка 25 · prototype

```
void SyncFileWriter::Write(const void * buffer,uint32_t count)
```

Комментарий исходника

```
Writes \a count bytes from \a buffer synchronously, incrementing the internal write position.
```

<a id="sym-303999"></a>

## SyncFileWriter::GetPosition

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdSyncFileWriter.h, строка 28 · prototype

```
uint64_t SyncFileWriter::GetPosition(void) const
```

Комментарий исходника

```
Returns the internal write position.
```

<a id="sym-304000"></a>

## util::union_cast

Plugins/Experimental/PSDImporter/Source/ThirdParty/PsdSDK/Includes/PsdUnionCast.h, строка 21 · prototype

```
PSD_INLINE TO util::union_cast(FROM from)
```

Комментарий исходника

```
\ingroup Util
\brief Casts from one type into another via a union.
\details This type of cast is similar to a reinterpret_cast, but never violates the strict aliasing rule, and should
therefore be used e.g. when trying to treat one type of data as a different, non-compatible one.
\code
float f = 1.0f;
uint32_t bits = union_cast<uint32_t>(f);
\endcode
\remark Both types must have the same size.
```

