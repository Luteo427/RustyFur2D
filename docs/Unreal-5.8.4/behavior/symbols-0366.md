# Записи 365001–366000

[По модулям](README.md) · [Предыдущий том](symbols-0365.md) · [Следующий том](symbols-0367.md)

<a id="sym-365001"></a>

## UNiagaraEmitter::UpdateEmitterAfterLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 930 · prototype

```
void UNiagaraEmitter::UpdateEmitterAfterLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372809)

<a id="sym-365002"></a>

## UNiagaraEmitter::OnPostCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 937 · prototype

```
void UNiagaraEmitter::OnPostCompile(const FGuid & EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372822)

<a id="sym-365003"></a>

## UNiagaraEmitter::GetChangeId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 940 · prototype

```
FGuid UNiagaraEmitter::GetChangeId() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372814)

Комментарий исходника

```
Gets a Guid which is updated any time data in this emitter is changed.
```

<a id="sym-365004"></a>

## UNiagaraEmitter::OnEmitterVMCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 955 · prototype

```
FOnEmitterCompiled & UNiagaraEmitter::OnEmitterVMCompiled()
```

[Разбор связанной реализации](symbols-0373.md#sym-372819)

Комментарий исходника

```
Callback issued whenever a VM compilation successfully happened (even if the results are a script that cannot be executed due to errors)
```

<a id="sym-365005"></a>

## UNiagaraEmitter::OnEmitterGPUCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 958 · prototype

```
FOnEmitterCompiled & UNiagaraEmitter::OnEmitterGPUCompiled()
```

[Разбор связанной реализации](symbols-0373.md#sym-372820)

Комментарий исходника

```
Callback issued whenever a VM compilation successfully happened (even if the results are a script that cannot be executed due to errors)
```

<a id="sym-365006"></a>

## UNiagaraEmitter::OnGPUCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 961 · function

```
FOnEmitterCompiled & UNiagaraEmitter::OnGPUCompilationComplete()
```

Границы Ctags · строки 961–964

```
963 Возвращает OnGPUScriptCompiledDelegate
```

<a id="sym-365007"></a>

## UNiagaraEmitter::GetForceCompileOnLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 966 · prototype

```
bool UNiagaraEmitter::GetForceCompileOnLoad()
```

[Разбор связанной реализации](symbols-0373.md#sym-372755)

<a id="sym-365008"></a>

## UNiagaraEmitter::IsSynchronizedWithParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 969 · prototype

```
bool UNiagaraEmitter::IsSynchronizedWithParent() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372756)

Комментарий исходника

```
Whether or not this emitter is synchronized with its parent emitter.
```

<a id="sym-365009"></a>

## UNiagaraEmitter::MergeChangesFromParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 972 · prototype

```
TArray<INiagaraMergeManager::FMergeEmitterResults> UNiagaraEmitter::MergeChangesFromParent()
```

[Разбор связанной реализации](symbols-0373.md#sym-372758)

Комментарий исходника

```
Merges in any changes from the parent emitter into this emitter.
```

<a id="sym-365010"></a>

## UNiagaraEmitter::DuplicateWithoutMerging

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 978 · prototype

```
UNiagaraEmitter * UNiagaraEmitter::DuplicateWithoutMerging(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372763)

Комментарий исходника

```
Duplicates this emitter, but prevents the duplicate from merging in changes from the parent emitter.
The resulting duplicate will have no parent information and will clear RF_Standalone | RF_Public flags.
```

<a id="sym-365011"></a>

## UNiagaraEmitter::SetEditorData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 980 · prototype

```
void UNiagaraEmitter::SetEditorData(UNiagaraEditorDataBase * InEditorData,const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0373.md#sym-372817)

<a id="sym-365012"></a>

## UNiagaraEmitter::AddRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 983 · prototype

```
void UNiagaraEmitter::AddRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372861)

<a id="sym-365013"></a>

## UNiagaraEmitter::RemoveRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 984 · prototype

```
void UNiagaraEmitter::RemoveRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372862)

<a id="sym-365014"></a>

## UNiagaraEmitter::MoveRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 985 · prototype

```
void UNiagaraEmitter::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372863)

<a id="sym-365015"></a>

## UNiagaraEmitter::AddEventHandler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 986 · prototype

```
void UNiagaraEmitter::AddEventHandler(FNiagaraEventScriptProperties EventHandler,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372865)

<a id="sym-365016"></a>

## UNiagaraEmitter::RemoveEventHandlerByUsageId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 987 · prototype

```
void UNiagaraEmitter::RemoveEventHandlerByUsageId(FGuid EventHandlerUsageId,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372866)

<a id="sym-365017"></a>

## UNiagaraEmitter::AddSimulationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 988 · prototype

```
void UNiagaraEmitter::AddSimulationStage(UNiagaraSimulationStageBase * SimulationStage,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372870)

<a id="sym-365018"></a>

## UNiagaraEmitter::RemoveSimulationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 989 · prototype

```
void UNiagaraEmitter::RemoveSimulationStage(UNiagaraSimulationStageBase * SimulationStage,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372871)

<a id="sym-365019"></a>

## UNiagaraEmitter::MoveSimulationStageToIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 990 · prototype

```
void UNiagaraEmitter::MoveSimulationStageToIndex(UNiagaraSimulationStageBase * SimulationStage,int32 TargetIndex,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372872)

<a id="sym-365020"></a>

## UNiagaraEmitter::GetStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 992 · prototype

```
TStatId UNiagaraEmitter::GetStatID(bool bGameThread,bool bConcurrent) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372882)

<a id="sym-365021"></a>

## UNiagaraEmitter::UpdateScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 994 · prototype

```
void UNiagaraEmitter::UpdateScalability()
```

[Разбор связанной реализации](symbols-0373.md#sym-372905)

<a id="sym-365022"></a>

## UNiagaraEmitter::SetParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 997 · prototype

```
void UNiagaraEmitter::SetParent(const FVersionedNiagaraEmitter & InParent)
```

[Разбор связанной реализации](symbols-0373.md#sym-372900)

<a id="sym-365023"></a>

## UNiagaraEmitter::ChangeParentVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 998 · prototype

```
void UNiagaraEmitter::ChangeParentVersion(const FGuid & NewParentVersion,const FGuid & EmitterVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372902)

<a id="sym-365024"></a>

## UNiagaraEmitter::NotifyScratchPadScriptsChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1000 · prototype

```
void UNiagaraEmitter::NotifyScratchPadScriptsChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372903)

<a id="sym-365025"></a>

## UNiagaraEmitter::GetMessageStore

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1001 · function

```
FNiagaraMessageStore & UNiagaraEmitter::GetMessageStore()
```

Границы Ctags · строки 1001–1001

```
1001 Возвращает MessageStore
```

<a id="sym-365026"></a>

## UNiagaraEmitter::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1005 · prototype

```
void UNiagaraEmitter::BeginDestroy()
```

[Разбор связанной реализации](symbols-0373.md#sym-372874)

<a id="sym-365027"></a>

## UNiagaraEmitter::UpdateFromMergedCopy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1009 · prototype

```
void UNiagaraEmitter::UpdateFromMergedCopy(const INiagaraMergeManager & MergeManager,UNiagaraEmitter * MergedEmitter,FVersionedNiagaraEmitterData * EmitterData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372858)

<a id="sym-365028"></a>

## UNiagaraEmitter::UpdateChangeId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1010 · prototype

```
void UNiagaraEmitter::UpdateChangeId(const FString & Reason)
```

[Разбор связанной реализации](symbols-0373.md#sym-372875)

<a id="sym-365029"></a>

## UNiagaraEmitter::ScriptRapidIterationParameterChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1011 · prototype

```
void UNiagaraEmitter::ScriptRapidIterationParameterChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372876)

<a id="sym-365030"></a>

## UNiagaraEmitter::SimulationStageChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1012 · prototype

```
void UNiagaraEmitter::SimulationStageChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372877)

<a id="sym-365031"></a>

## UNiagaraEmitter::RendererChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1013 · prototype

```
void UNiagaraEmitter::RendererChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372878)

<a id="sym-365032"></a>

## UNiagaraEmitter::GraphSourceChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1014 · prototype

```
void UNiagaraEmitter::GraphSourceChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372879)

<a id="sym-365033"></a>

## UNiagaraEmitter::PersistentEditorDataChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1015 · prototype

```
void UNiagaraEmitter::PersistentEditorDataChanged()
```

[Разбор связанной реализации](symbols-0373.md#sym-372881)

<a id="sym-365034"></a>

## UNiagaraEmitter::RaiseOnEmitterGPUCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1036 · prototype

```
void UNiagaraEmitter::RaiseOnEmitterGPUCompiled(UNiagaraScript * InScript,const FGuid & ScriptVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372880)

<a id="sym-365035"></a>

## UNiagaraEmitter::UpdateStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1079 · prototype

```
void UNiagaraEmitter::UpdateStatID() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372888)

<a id="sym-365036"></a>

## UNiagaraEmitter::GenerateStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1081 · prototype

```
void UNiagaraEmitter::GenerateStatID() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372889)

<a id="sym-365037"></a>

## UNiagaraEmitter::ResolveScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1097 · prototype

```
void UNiagaraEmitter::ResolveScalabilitySettings()
```

[Разбор связанной реализации](symbols-0373.md#sym-372904)

<a id="sym-365038"></a>

## UNiagaraEmitter::ForEachVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1101 · function

```
void UNiagaraEmitter::ForEachVersionData(TAction Func) const
```

AST · строки 1101–1107

```
1103 Перебор — for (const FVersionedNiagaraEmitterData& Data : VersionData)
1105   Вызывает Func(Data)
```

<a id="sym-365039"></a>

## UNiagaraEmitter::ForEachVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1110 · function

```
void UNiagaraEmitter::ForEachVersionData(TAction Func)
```

AST · строки 1110–1116

```
1112 Перебор — for (FVersionedNiagaraEmitterData& Data : VersionData)
1114   Вызывает Func(Data)
```

<a id="sym-365040"></a>

## FVersionedNiagaraEmitterData::ForEachRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1119 · function

```
void FVersionedNiagaraEmitterData::ForEachRenderer(TAction Func) const
```

AST · строки 1119–1128

```
1121 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
1123   Если (Renderer)
1125     Вызывает Func(Renderer)
```

<a id="sym-365041"></a>

## FVersionedNiagaraEmitterData::ForEachEnabledRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1131 · function

```
void FVersionedNiagaraEmitterData::ForEachEnabledRenderer(TAction Func) const
```

AST · строки 1131–1140

```
1133 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
1135   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(this->SimTarget))
1137     Вызывает Func(Renderer)
```

<a id="sym-365042"></a>

## FVersionedNiagaraEmitterData::ForEachEnabledRendererWithIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1143 · function

```
void FVersionedNiagaraEmitterData::ForEachEnabledRendererWithIndex(TAction Func) const
```

AST · строки 1143–1153

```
1145 Цикл — for (int32 i=0; i < RendererProperties.Num(); ++i)
1147   Объявляет — UNiagaraRendererProperties* Renderer = RendererProperties[i];
1148   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(this->SimTarget))
1150     Вызывает Func(Renderer, i)
```

<a id="sym-365043"></a>

## FVersionedNiagaraEmitterData::ForEachScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitter.h, строка 1156 · function

```
void FVersionedNiagaraEmitterData::ForEachScript(TAction Func) const
```

AST · строки 1156–1170

```
1158 Вызывает Func(SpawnScriptProps.Script)
1159 Вызывает Func(UpdateScriptProps.Script)
1161 Если (GPUComputeScript)
1163   Вызывает Func(GPUComputeScript)
1166 Перебор — for (auto& EventScriptProps : EventHandlerScriptProps)
1168   Вызывает Func(EventScriptProps.Script)
```

<a id="sym-365044"></a>

## FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 16 · prototype

```
FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365045"></a>

## FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 17 · function

```
FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase(UNiagaraEmitterBase * InEmitter,const FGuid & InVersion)
```

AST · строки 17–17

```
17 Инициализирует — : Emitter(InEmitter), Version(InVersion)
17 Пустое тело функции.
```

<a id="sym-365046"></a>

## FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 18 · prototype

```
FVersionedNiagaraEmitterBase::FVersionedNiagaraEmitterBase(const FVersionedNiagaraEmitterBaseWeakPtr & Weak)
```

[Разбор связанной реализации](symbols-0373.md#sym-372906)

<a id="sym-365047"></a>

## FVersionedNiagaraEmitterBase::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 20 · function

```
bool FVersionedNiagaraEmitterBase::IsValid() const
```

Результат определяет оператор != для левого операнда Emitter и правого операнда nullptr.

AST · строки 20–20

```
20 Возвращает Emitter != nullptr
```

<a id="sym-365048"></a>

## FVersionedNiagaraEmitterBase::ToWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 21 · prototype

```
FVersionedNiagaraEmitterBaseWeakPtr FVersionedNiagaraEmitterBase::ToWeakPtr() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372907)

<a id="sym-365049"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 30 · prototype

```
FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365050"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 31 · function

```
FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr(UNiagaraEmitterBase * InEmitter,const FGuid & InVersion)
```

AST · строки 31–31

```
31 Инициализирует — : Emitter(InEmitter), Version(InVersion)
31 Пустое тело функции.
```

<a id="sym-365051"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 32 · function

```
FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr(TWeakObjectPtr<UNiagaraEmitterBase> InEmitter,const FGuid & InVersion)
```

AST · строки 32–32

```
32 Инициализирует — : Emitter(InEmitter), Version(InVersion)
32 Пустое тело функции.
```

<a id="sym-365052"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 33 · prototype

```
FVersionedNiagaraEmitterBaseWeakPtr::FVersionedNiagaraEmitterBaseWeakPtr(const FVersionedNiagaraEmitterBase & VersionedEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372908)

<a id="sym-365053"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 35 · function

```
bool FVersionedNiagaraEmitterBaseWeakPtr::IsValid() const
```

Возвращает результат Emitter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Emitter.IsValid()
```

<a id="sym-365054"></a>

## FVersionedNiagaraEmitterBaseWeakPtr::ResolveWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 36 · function

```
FVersionedNiagaraEmitterBase FVersionedNiagaraEmitterBaseWeakPtr::ResolveWeakPtr() const
```

Возвращает результат FVersionedNiagaraEmitterBase с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FVersionedNiagaraEmitterBase(*this)
```

<a id="sym-365055"></a>

## UNiagaraEmitterBase::GetUniqueEmitterName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 49 · prototype

```
const FString & UNiagaraEmitterBase::GetUniqueEmitterName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372909)

<a id="sym-365056"></a>

## UNiagaraEmitterBase::SetUniqueEmitterName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 50 · prototype

```
bool UNiagaraEmitterBase::SetUniqueEmitterName(const FString & InName)
```

[Разбор связанной реализации](symbols-0373.md#sym-372910)

<a id="sym-365057"></a>

## UNiagaraEmitterBase::GetResolvedDIBinding

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 52 · function

```
FNiagaraVariableBase UNiagaraEmitterBase::GetResolvedDIBinding(const FNiagaraVariableBase & InVariable) const
```

AST · строки 52–52

```
52 Возвращает InVariable
```

<a id="sym-365058"></a>

## UNiagaraEmitterBase::CanObtainParticleAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 54 · function

```
bool UNiagaraEmitterBase::CanObtainParticleAttribute(const FNiagaraVariableBase & InVariable,const FGuid & EmitterVersion,FNiagaraTypeDefinition & OutBoundType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-365059"></a>

## UNiagaraEmitterBase::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 55 · function

```
bool UNiagaraEmitterBase::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVariableWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-365060"></a>

## UNiagaraEmitterBase::CanObtainSystemAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 56 · prototype

```
bool UNiagaraEmitterBase::CanObtainSystemAttribute(const FNiagaraVariableBase & InVariable,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372911)

<a id="sym-365061"></a>

## UNiagaraEmitterBase::CanObtainUserVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 57 · prototype

```
bool UNiagaraEmitterBase::CanObtainUserVariable(const FNiagaraVariableBase & InVariable) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372912)

<a id="sym-365062"></a>

## UNiagaraEmitterBase::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 60 · prototype

```
UNiagaraEmitterBase::DECLARE_MULTICAST_DELEGATE(FOnRenderersChanged)
```

Явное объявление · строки 60–60

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRenderersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-365063"></a>

## UNiagaraEmitterBase::OnRenderersChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 62 · function

```
FOnRenderersChanged & UNiagaraEmitterBase::OnRenderersChanged()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnRenderersChangedDelegate
```

<a id="sym-365064"></a>

## UNiagaraEmitterBase::HandleVariableRenamed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 64 · function

```
void UNiagaraEmitterBase::HandleVariableRenamed(const FNiagaraVariable & InOldVariable,const FNiagaraVariable & InNewVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-365065"></a>

## UNiagaraEmitterBase::HandleVariableRemoved

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 65 · function

```
void UNiagaraEmitterBase::HandleVariableRemoved(const FNiagaraVariable & InOldVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-365066"></a>

## UNiagaraEmitterBase::OnUniqueEmitterNameChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterBase.h, строка 71 · function

```
void UNiagaraEmitterBase::OnUniqueEmitterNameChanged(const FString & OldName)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-365067"></a>

## FNiagaraEmitterHandle::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 28 · prototype

```
FNiagaraEmitterHandle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365068"></a>

## FNiagaraEmitterHandle::FNiagaraEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 35 · prototype

```
FNiagaraEmitterHandle::FNiagaraEmitterHandle(UNiagaraEmitter & InEmitter,const FGuid & Version)
```

[Разбор связанной реализации](symbols-0373.md#sym-372914)

Комментарий исходника

```
Creates a new emitter handle from an emitter.
```

<a id="sym-365069"></a>

## FNiagaraEmitterHandle::FNiagaraEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 38 · prototype

```
FNiagaraEmitterHandle::FNiagaraEmitterHandle(const FVersionedNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372915)

Комментарий исходника

```
Creates a new emitter handle from an emitter.
```

<a id="sym-365070"></a>

## FNiagaraEmitterHandle::FNiagaraEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 41 · prototype

```
FNiagaraEmitterHandle::FNiagaraEmitterHandle(UNiagaraStatelessEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0373.md#sym-372916)

Комментарий исходника

```
-TODO:Stateless
```

<a id="sym-365071"></a>

## FNiagaraEmitterHandle::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 46 · prototype

```
bool FNiagaraEmitterHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372917)

Комментарий исходника

```
Whether or not this is a valid emitter handle.
```

<a id="sym-365072"></a>

## FNiagaraEmitterHandle::GetId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 49 · prototype

```
FGuid FNiagaraEmitterHandle::GetId() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372918)

Комментарий исходника

```
Gets the unique id for this handle.
```

<a id="sym-365073"></a>

## FNiagaraEmitterHandle::GetIdName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 53 · prototype

```
FName FNiagaraEmitterHandle::GetIdName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372919)

Комментарий исходника

```
HACK!  Data sets used to use the emitter name, but this isn't guaranteed to be unique.  This is a temporary hack
to allow the data sets to continue work with using names, but that code needs to be refactored to use the id defined here.
```

<a id="sym-365074"></a>

## FNiagaraEmitterHandle::GetName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 56 · prototype

```
FName FNiagaraEmitterHandle::GetName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372920)

Комментарий исходника

```
Gets the display name for this emitter in the System.
```

<a id="sym-365075"></a>

## FNiagaraEmitterHandle::SetName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 59 · prototype

```
void FNiagaraEmitterHandle::SetName(FName InName,UNiagaraSystem & InOwnerSystem)
```

[Разбор связанной реализации](symbols-0373.md#sym-372921)

Комментарий исходника

```
Sets the display name for this emitter in the System. The system is needed here in order to ensure uniqueness of the name.
```

<a id="sym-365076"></a>

## FNiagaraEmitterHandle::GetIsEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 62 · prototype

```
bool FNiagaraEmitterHandle::GetIsEnabled() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372922)

Комментарий исходника

```
Gets whether or not this emitter is enabled within the System.  Disabled emitters aren't simulated.
```

<a id="sym-365077"></a>

## FNiagaraEmitterHandle::SetIsEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 65 · prototype

```
bool FNiagaraEmitterHandle::SetIsEnabled(bool bInIsEnabled,UNiagaraSystem & InOwnerSystem,bool bRecompileIfChanged)
```

[Разбор связанной реализации](symbols-0373.md#sym-372923)

Комментарий исходника

```
Sets whether or not this emitter is enabled within the System.  Disabled emitters aren't simulated. Returns whether or not the enabled state changed.
```

<a id="sym-365078"></a>

## FNiagaraEmitterHandle::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 68 · prototype

```
bool FNiagaraEmitterHandle::IsAllowedByScalability() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372924)

Комментарий исходника

```
Test to see if the emitter is allowed by scalability or not
```

<a id="sym-365079"></a>

## FNiagaraEmitterHandle::IsEnabledOnEffectQualityLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 72 · prototype

```
bool FNiagaraEmitterHandle::IsEnabledOnEffectQualityLevel(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372925)

Комментарий исходника

```
Test to see if the emitter is enabled on the provided quality level or not.
```

<a id="sym-365080"></a>

## FNiagaraEmitterHandle::GetPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 75 · prototype

```
const FNiagaraPlatformSet * FNiagaraEmitterHandle::GetPlatformSet() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372926)

Комментарий исходника

```
Get the PlatformSet for this emitter.
```

<a id="sym-365081"></a>

## FNiagaraEmitterHandle::IsIsolated

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 77 · function

```
bool FNiagaraEmitterHandle::IsIsolated() const
```

AST · строки 77–77

```
77 Возвращает bIsolated
```

<a id="sym-365082"></a>

## FNiagaraEmitterHandle::SetIsolated

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 78 · function

```
void FNiagaraEmitterHandle::SetIsolated(bool bInIsolated)
```

Выполняет присваивание bIsolated из bInIsolated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в bIsolated значение bInIsolated
```

<a id="sym-365083"></a>

## FNiagaraEmitterHandle::GetInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 82 · prototype

```
const FVersionedNiagaraEmitter FNiagaraEmitterHandle::GetInstance() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372928)

Комментарий исходника

```
Gets the copied instance of the emitter this handle references.
```

<a id="sym-365084"></a>

## FNiagaraEmitterHandle::SetInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 83 · prototype

```
void FNiagaraEmitterHandle::SetInstance(const FVersionedNiagaraEmitter & VersionedData)
```

[Разбор связанной реализации](symbols-0373.md#sym-372929)

Комментарий исходника

```
Gets the copied instance of the emitter this handle references.
```

<a id="sym-365085"></a>

## FNiagaraEmitterHandle::SetInstanceVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 84 · prototype

```
void FNiagaraEmitterHandle::SetInstanceVersion(const FGuid & InVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372930)

<a id="sym-365086"></a>

## FNiagaraEmitterHandle::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 86 · prototype

```
FVersionedNiagaraEmitterData * FNiagaraEmitterHandle::GetEmitterData() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372931)

<a id="sym-365087"></a>

## FNiagaraEmitterHandle::GetEmitterBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 88 · prototype

```
UNiagaraEmitterBase * FNiagaraEmitterHandle::GetEmitterBase() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372932)

<a id="sym-365088"></a>

## FNiagaraEmitterHandle::GetStatelessEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 91 · function

```
UNiagaraStatelessEmitter * FNiagaraEmitterHandle::GetStatelessEmitter() const
```

AST · строки 91–91

```
91 Возвращает StatelessEmitter
```

<a id="sym-365089"></a>

## FNiagaraEmitterHandle::SetStatelessEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 92 · function

```
void FNiagaraEmitterHandle::SetStatelessEmitter(UNiagaraStatelessEmitter * InEmitter)
```

Выполняет присваивание StatelessEmitter из InEmitter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в StatelessEmitter значение InEmitter
```

<a id="sym-365090"></a>

## FNiagaraEmitterHandle::GetEmitterMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 95 · function

```
ENiagaraEmitterMode FNiagaraEmitterHandle::GetEmitterMode() const
```

AST · строки 95–95

```
95 Возвращает EmitterMode
```

<a id="sym-365091"></a>

## FNiagaraEmitterHandle::SetEmitterMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 97 · prototype

```
void FNiagaraEmitterHandle::SetEmitterMode(UNiagaraSystem & InOwningSystem,ENiagaraEmitterMode InEmitterMode)
```

[Разбор связанной реализации](symbols-0373.md#sym-372927)

<a id="sym-365092"></a>

## FNiagaraEmitterHandle::OnEmitterModeChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 98 · function

```
FSimpleMulticastDelegate & FNiagaraEmitterHandle::OnEmitterModeChanged()
```

Границы Ctags · строки 98–98

```
98 Возвращает OnEmitterModeChangedDelegate
```

<a id="sym-365093"></a>

## FNiagaraEmitterHandle::ForEachEnabledRendererWithIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 102 · prototype

```
void FNiagaraEmitterHandle::ForEachEnabledRendererWithIndex(TFunction<void (const class UNiagaraRendererProperties *,int32)> Delegate) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372934)

Комментарий исходника

```
Iterate over all the enabled renderers on the emitter
```

<a id="sym-365094"></a>

## FNiagaraEmitterHandle::GetUniqueInstanceName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 105 · prototype

```
FString FNiagaraEmitterHandle::GetUniqueInstanceName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372933)

Комментарий исходника

```
Gets a unique name for this emitter instance for use in scripts and parameter stores etc.
```

<a id="sym-365095"></a>

## FNiagaraEmitterHandle::NeedsRecompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 109 · prototype

```
bool FNiagaraEmitterHandle::NeedsRecompile() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372935)

Комментарий исходника

```
Determine whether or not the Instance script is in synch with its graph.
```

<a id="sym-365096"></a>

## FNiagaraEmitterHandle::ConditionalPostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 112 · prototype

```
void FNiagaraEmitterHandle::ConditionalPostLoad(int32 NiagaraCustomVersion)
```

[Разбор связанной реализации](symbols-0373.md#sym-372936)

Комментарий исходника

```
Calls conditional post load on all sub-objects this handle references.
```

<a id="sym-365097"></a>

## FNiagaraEmitterHandle::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 115 · prototype

```
bool FNiagaraEmitterHandle::UsesEmitter(const FVersionedNiagaraEmitter & InEmitter) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372937)

Комментарий исходника

```
Whether or not this handle uses the supplied emitter.
```

<a id="sym-365098"></a>

## FNiagaraEmitterHandle::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 116 · prototype

```
bool FNiagaraEmitterHandle::UsesEmitter(const FVersionedNiagaraEmitterBase & InEmitter) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372938)

<a id="sym-365099"></a>

## FNiagaraEmitterHandle::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 117 · prototype

```
bool FNiagaraEmitterHandle::UsesEmitter(const UNiagaraEmitterBase & InEmitter) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372939)

<a id="sym-365100"></a>

## FNiagaraEmitterHandle::ClearEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 119 · prototype

```
void FNiagaraEmitterHandle::ClearEmitter()
```

[Разбор связанной реализации](symbols-0373.md#sym-372940)

<a id="sym-365101"></a>

## FNiagaraEmitterHandle::GetDebugShowBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 121 · function

```
bool FNiagaraEmitterHandle::GetDebugShowBounds() const
```

AST · строки 121–121

```
121 Возвращает bDebugShowBounds
```

<a id="sym-365102"></a>

## FNiagaraEmitterHandle::SetDebugShowBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterHandle.h, строка 122 · function

```
void FNiagaraEmitterHandle::SetDebugShowBounds(bool bShowBounds)
```

Выполняет присваивание bDebugShowBounds из bShowBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–122

```
122 Записывает в bDebugShowBounds значение bShowBounds
```

<a id="sym-365103"></a>

## FVersionedNiagaraEmitterData::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterImpl.h, строка 10 · function

```
void FVersionedNiagaraEmitterData::ForEachPlatformSet(const UNiagaraSystem & OwningSystem,const FGuid & EmitterHandleId,TAction Func)
```

AST · строки 10–50

```
12 Вызывает Func(Platforms)
14 Перебор — for (FNiagaraEmitterScalabilityOverride& Override : ScalabilityOverrides.Overrides)
16   Вызывает Func(Override.Platforms)
19 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
21   Если (Renderer)
23     Вызывает Renderer->ForEachPlatformSet(Func)
27 Объявляет — auto HandleScript = [&OwningSystem, &EmitterHandleId, Func](UNiagaraScript* Script) { if (Script == nullptr) { return; } TSharedPtr<const FNiagaraScriptRuntimeData> ScriptRuntimeData = OwningSystem.GetScriptRuntimeData(EmitterHandleId, Script->GetUsage(), Script->GetUsageId()); if (ScriptRuntimeData.IsValid() == false) { return; } for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces()) { if (UNiagaraDataInterfacePlatformSet* PlatformSetDI = Cast<UNiagaraDataInterfacePlatformSet>(ResolvedDataInterfaceInfo.ResolvedDataInterface)) { Func(PlatformSetDI->Platforms); } } };
49 Вызывает ForEachScript(HandleScript)
```

<a id="sym-365104"></a>

## FVersionedNiagaraEmitterData::ForEachPlatformSet::__anon66d777790102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterImpl.h, строка 28 · function

```
FVersionedNiagaraEmitterData::ForEachPlatformSet::__anon66d777790102(UNiagaraScript* Script)
```

Лямбда AST · строки 28–47

```
27 Захват лямбды — [&OwningSystem, &EmitterHandleId, Func]
29 Если (Script == nullptr)
31   Завершает вызов без значения
34 Объявляет — TSharedPtr<const FNiagaraScriptRuntimeData> ScriptRuntimeData = OwningSystem.GetScriptRuntimeData(EmitterHandleId, Script->GetUsage(), Script->GetUsageId());
35 Если (ScriptRuntimeData.IsValid() == false)
37   Завершает вызов без значения
40 Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& ResolvedDataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces())
42   Если (UNiagaraDataInterfacePlatformSet* PlatformSetDI = Cast<UNiagaraDataInterfacePlatformSet>(ResolvedDataInterfaceInfo.ResolvedDataInterface))
44     Вызывает Func(PlatformSetDI->Platforms)
```

<a id="sym-365105"></a>

## FNiagaraEmitterInstance::FNiagaraEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 30 · prototype

```
FNiagaraEmitterInstance::FNiagaraEmitterInstance(FNiagaraSystemInstance * InParentSystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372941)

<a id="sym-365106"></a>

## FNiagaraEmitterInstance::~FNiagaraEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 31 · prototype

```
FNiagaraEmitterInstance::~FNiagaraEmitterInstance()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365107"></a>

## FNiagaraEmitterInstance::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 34 · prototype

```
void FNiagaraEmitterInstance::Init(int32 InEmitterIdx)
```

[Разбор связанной реализации](symbols-0373.md#sym-372942)

Комментарий исходника

```
~Begin: Define Emitter Interface
```

<a id="sym-365108"></a>

## FNiagaraEmitterInstance::ResetSimulation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 35 · prototype

```
void FNiagaraEmitterInstance::ResetSimulation(bool bKillExisting=true)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365109"></a>

## FNiagaraEmitterInstance::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 36 · prototype

```
void FNiagaraEmitterInstance::SetEmitterEnable(bool bNewEnableState)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365110"></a>

## FNiagaraEmitterInstance::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 37 · prototype

```
void FNiagaraEmitterInstance::OnPooledReuse()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365111"></a>

## FNiagaraEmitterInstance::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 38 · prototype

```
bool FNiagaraEmitterInstance::HandleCompletion(bool bForce=false)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365112"></a>

## FNiagaraEmitterInstance::BindParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 40 · prototype

```
void FNiagaraEmitterInstance::BindParameters(bool bExternalOnly)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365113"></a>

## FNiagaraEmitterInstance::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 41 · prototype

```
void FNiagaraEmitterInstance::UnbindParameters(bool bExternalOnly)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365114"></a>

## FNiagaraEmitterInstance::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 42 · prototype

```
void FNiagaraEmitterInstance::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365115"></a>

## FNiagaraEmitterInstance::ShouldTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 44 · prototype

```
bool FNiagaraEmitterInstance::ShouldTick() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365116"></a>

## FNiagaraEmitterInstance::PreTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 45 · function

```
void FNiagaraEmitterInstance::PreTick()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-365117"></a>

## FNiagaraEmitterInstance::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 46 · prototype

```
void FNiagaraEmitterInstance::Tick(float DeltaSeconds)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365118"></a>

## FNiagaraEmitterInstance::GetParentSystemInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 49 · function

```
FNiagaraSystemInstance * FNiagaraEmitterInstance::GetParentSystemInstance() const
```

AST · строки 49–49

```
49 Возвращает ParentSystemInstance
```

<a id="sym-365119"></a>

## FNiagaraEmitterInstance::IsLocalSpace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 50 · function

```
bool FNiagaraEmitterInstance::IsLocalSpace() const
```

AST · строки 50–50

```
50 Возвращает bLocalSpace
```

<a id="sym-365120"></a>

## FNiagaraEmitterInstance::IsDeterministic

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 51 · function

```
bool FNiagaraEmitterInstance::IsDeterministic() const
```

AST · строки 51–51

```
51 Возвращает bDeterministic
```

<a id="sym-365121"></a>

## FNiagaraEmitterInstance::NeedsPartialDepthTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 52 · function

```
bool FNiagaraEmitterInstance::NeedsPartialDepthTexture() const
```

AST · строки 52–52

```
52 Возвращает bNeedsPartialDepthTexture
```

<a id="sym-365122"></a>

## FNiagaraEmitterInstance::NeedsEarlyViewUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 53 · function

```
bool FNiagaraEmitterInstance::NeedsEarlyViewUniformBuffer() const
```

AST · строки 53–53

```
53 Возвращает bNeedsEarlyViewUniformBuffer
```

<a id="sym-365123"></a>

## FNiagaraEmitterInstance::GetSimTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 54 · function

```
ENiagaraSimTarget FNiagaraEmitterInstance::GetSimTarget() const
```

AST · строки 54–54

```
54 Возвращает SimTarget
```

<a id="sym-365124"></a>

## FNiagaraEmitterInstance::GetEmitterStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 56 · prototype

```
TStatId FNiagaraEmitterInstance::GetEmitterStatID(bool bGameThread,bool bConcurrent) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372943)

<a id="sym-365125"></a>

## FNiagaraEmitterInstance::GetSystemStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 57 · prototype

```
TStatId FNiagaraEmitterInstance::GetSystemStatID(bool bGameThread,bool bConcurrent) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372944)

<a id="sym-365126"></a>

## FNiagaraEmitterInstance::GetParticleData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 59 · function

```
FNiagaraDataSet & FNiagaraEmitterInstance::GetParticleData()
```

Границы Ctags · строки 59–59

```
59 Вызывает check(ParticleDataSet)
59 Возвращает *ParticleDataSet
```

<a id="sym-365127"></a>

## FNiagaraEmitterInstance::GetParticleData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 60 · function

```
const FNiagaraDataSet & FNiagaraEmitterInstance::GetParticleData() const
```

Границы Ctags · строки 60–60

```
60 Вызывает check(ParticleDataSet)
60 Возвращает *ParticleDataSet
```

<a id="sym-365128"></a>

## FNiagaraEmitterInstance::GetGPUContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 62 · function

```
FNiagaraComputeExecutionContext * FNiagaraEmitterInstance::GetGPUContext() const
```

AST · строки 62–62

```
62 Возвращает GPUExecContext
```

<a id="sym-365129"></a>

## FNiagaraEmitterInstance::GetComputeDataBufferInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 63 · function

```
INiagaraComputeDataBufferInterface * FNiagaraEmitterInstance::GetComputeDataBufferInterface() const
```

AST · строки 63–63

```
63 Возвращает GPUDataBufferInterfaces
```

<a id="sym-365130"></a>

## FNiagaraEmitterInstance::GetExecutionState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 65 · function

```
ENiagaraExecutionState FNiagaraEmitterInstance::GetExecutionState() const
```

AST · строки 65–65

```
65 Возвращает ExecutionState
```

<a id="sym-365131"></a>

## FNiagaraEmitterInstance::IsActive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 66 · function

```
bool FNiagaraEmitterInstance::IsActive() const
```

Результат определяет оператор == для левого операнда ExecutionState и правого операнда ENiagaraExecutionState::Active.

AST · строки 66–66

```
66 Возвращает ExecutionState == ENiagaraExecutionState::Active
```

<a id="sym-365132"></a>

## FNiagaraEmitterInstance::IsDisabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 67 · function

```
bool FNiagaraEmitterInstance::IsDisabled() const
```

Результат определяет оператор == для левого операнда ExecutionState и правого операнда ENiagaraExecutionState::Disabled.

AST · строки 67–67

```
67 Возвращает ExecutionState == ENiagaraExecutionState::Disabled
```

<a id="sym-365133"></a>

## FNiagaraEmitterInstance::IsInactive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 68 · function

```
bool FNiagaraEmitterInstance::IsInactive() const
```

Результат определяет оператор == для левого операнда ExecutionState и правого операнда ENiagaraExecutionState::Inactive.

AST · строки 68–68

```
68 Возвращает ExecutionState == ENiagaraExecutionState::Inactive
```

<a id="sym-365134"></a>

## FNiagaraEmitterInstance::IsComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 69 · function

```
bool FNiagaraEmitterInstance::IsComplete() const
```

AST · строки 69–69

```
69 Возвращает ExecutionState == ENiagaraExecutionState::Complete || ExecutionState == ENiagaraExecutionState::Disabled
```

<a id="sym-365135"></a>

## FNiagaraEmitterInstance::GetNumParticles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 72 · prototype

```
int32 FNiagaraEmitterInstance::GetNumParticles() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372945)

Комментарий исходника

```
-TODO:Stateless: Does this need to be virtual?  Can we cache the value after ticking / allocating the data / have a cache value somewhere instead?
```

<a id="sym-365136"></a>

## FNiagaraEmitterInstance::GetTotalSpawnedParticles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 73 · function

```
int32 FNiagaraEmitterInstance::GetTotalSpawnedParticles() const
```

AST · строки 73–73

```
73 Возвращает TotalSpawnedParticles
```

<a id="sym-365137"></a>

## FNiagaraEmitterInstance::GetGpuCountBufferEstimate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 75 · function

```
uint32 FNiagaraEmitterInstance::GetGpuCountBufferEstimate() const
```

AST · строки 75–75

```
75 Возвращает 0
```

<a id="sym-365138"></a>

## FNiagaraEmitterInstance::AreBoundsDynamic

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 77 · function

```
bool FNiagaraEmitterInstance::AreBoundsDynamic() const
```

AST · строки 77–77

```
77 Возвращает bCachedBoundsDynamic
```

<a id="sym-365139"></a>

## FNiagaraEmitterInstance::GetBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 78 · function

```
FBox FNiagaraEmitterInstance::GetBounds() const
```

AST · строки 78–78

```
78 Возвращает CachedBounds
```

<a id="sym-365140"></a>

## FNiagaraEmitterInstance::SetSystemFixedBoundsOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 80 · prototype

```
void FNiagaraEmitterInstance::SetSystemFixedBoundsOverride(FBox SystemFixedBounds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372946)

<a id="sym-365141"></a>

## FNiagaraEmitterInstance::SetFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 82 · prototype

```
void FNiagaraEmitterInstance::SetFixedBounds(const FBox & InLocalBounds)
```

[Разбор связанной реализации](symbols-0373.md#sym-372947)

<a id="sym-365142"></a>

## FNiagaraEmitterInstance::GetFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 83 · prototype

```
FBox FNiagaraEmitterInstance::GetFixedBounds() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372948)

<a id="sym-365143"></a>

## FNiagaraEmitterInstance::IsWaitingForPSOCaching

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 85 · function

```
bool FNiagaraEmitterInstance::IsWaitingForPSOCaching() const
```

AST · строки 85–85

```
85 Возвращает bWaitingForPSO
```

<a id="sym-365144"></a>

## FNiagaraEmitterInstance::GetTickTimeCycles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 88 · function

```
uint32 FNiagaraEmitterInstance::GetTickTimeCycles() const
```

AST · строки 88–88

```
88 Возвращает TickTimeCycles
```

<a id="sym-365145"></a>

## FNiagaraEmitterInstance::IsDisabledFromIsolation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 89 · prototype

```
bool FNiagaraEmitterInstance::IsDisabledFromIsolation() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372949)

<a id="sym-365146"></a>

## FNiagaraEmitterInstance::GetTotalBytesUsed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 92 · prototype

```
int64 FNiagaraEmitterInstance::GetTotalBytesUsed() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372950)

<a id="sym-365147"></a>

## FNiagaraEmitterInstance::GetEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 94 · prototype

```
const FNiagaraEmitterHandle & FNiagaraEmitterInstance::GetEmitterHandle() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372951)

<a id="sym-365148"></a>

## FNiagaraEmitterInstance::GetRendererBoundVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 96 · function

```
FNiagaraParameterStore & FNiagaraEmitterInstance::GetRendererBoundVariables()
```

Границы Ctags · строки 96–96

```
96 Возвращает RendererBindings
```

<a id="sym-365149"></a>

## FNiagaraEmitterInstance::GetRendererBoundVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 97 · function

```
const FNiagaraParameterStore & FNiagaraEmitterInstance::GetRendererBoundVariables() const
```

Границы Ctags · строки 97–97

```
97 Возвращает RendererBindings
```

<a id="sym-365150"></a>

## FNiagaraEmitterInstance::GetBoundRendererValue_GT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 99 · prototype

```
bool FNiagaraEmitterInstance::GetBoundRendererValue_GT(const FNiagaraVariableBase & InBaseVar,const FNiagaraVariableBase & InSubVar,void * OutValueData) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372952)

<a id="sym-365151"></a>

## FNiagaraEmitterInstance::FindBinding

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 101 · prototype

```
TObjectPtr<UObject> FNiagaraEmitterInstance::FindBinding(const FNiagaraVariable & InVariable) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372953)

<a id="sym-365152"></a>

## FNiagaraEmitterInstance::FindDataInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 102 · prototype

```
UNiagaraDataInterface * FNiagaraEmitterInstance::FindDataInterface(const FNiagaraVariable & InVariable) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372954)

<a id="sym-365153"></a>

## FNiagaraEmitterInstance::GetEmitterID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 104 · function

```
FNiagaraEmitterID FNiagaraEmitterInstance::GetEmitterID() const
```

Возвращает результат FNiagaraEmitterID с аргументами EmitterIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FNiagaraEmitterID(EmitterIndex)
```

<a id="sym-365154"></a>

## FNiagaraEmitterInstance::UpdatePSOStatus

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 106 · prototype

```
void FNiagaraEmitterInstance::UpdatePSOStatus()
```

[Разбор связанной реализации](symbols-0373.md#sym-372955)

<a id="sym-365155"></a>

## FNiagaraEmitterInstance::AsStateful

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 113 · function

```
FNiagaraEmitterInstanceImpl * FNiagaraEmitterInstance::AsStateful()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–113

```
113 Возвращает nullptr
```

<a id="sym-365156"></a>

## FNiagaraEmitterInstance::AsStateless

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 114 · function

```
FNiagaraStatelessEmitterInstance * FNiagaraEmitterInstance::AsStateless()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-365157"></a>

## FNiagaraEmitterInstance::AsStateful

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 116 · function

```
const FNiagaraEmitterInstanceImpl * FNiagaraEmitterInstance::AsStateful() const
```

AST · строки 116–116

```
116 Возвращает const_cast<FNiagaraEmitterInstance*>(this)->AsStateful()
```

<a id="sym-365158"></a>

## FNiagaraEmitterInstance::AsStateless

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 117 · function

```
const FNiagaraStatelessEmitterInstance * FNiagaraEmitterInstance::AsStateless() const
```

AST · строки 117–117

```
117 Возвращает const_cast<FNiagaraEmitterInstance*>(this)->AsStateless()
```

<a id="sym-365159"></a>

## FNiagaraEmitterInstance::GetEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 119 · function

```
UNiagaraEmitter * FNiagaraEmitterInstance::GetEmitter() const
```

AST · строки 119–119

```
119 Возвращает VersionedEmitter.Emitter
```

<a id="sym-365160"></a>

## FNiagaraEmitterInstance::GetVersionedEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 120 · function

```
const FVersionedNiagaraEmitter & FNiagaraEmitterInstance::GetVersionedEmitter() const
```

Границы Ctags · строки 120–120

```
120 Возвращает VersionedEmitter
```

<a id="sym-365161"></a>

## FNiagaraEmitterInstance::ForEachEnabledRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 124 · function

```
void FNiagaraEmitterInstance::ForEachEnabledRenderer(TAction Func) const
```

AST · строки 124–133

```
126 Перебор — for (const UNiagaraRendererProperties* Renderer : GetRenderers())
128   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(SimTarget))
130     Вызывает Func(Renderer)
```

<a id="sym-365162"></a>

## FNiagaraEmitterInstance::ForEachEnabledRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 136 · function

```
void FNiagaraEmitterInstance::ForEachEnabledRenderer(TAction Func)
```

AST · строки 136–145

```
138 Перебор — for (UNiagaraRendererProperties* Renderer : GetRenderers())
140   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(SimTarget))
142     Вызывает Func(Renderer)
```

<a id="sym-365163"></a>

## FNiagaraEmitterInstance::GetRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 147 · function

```
const UNiagaraRendererProperties * FNiagaraEmitterInstance::GetRenderer(int32 i) const
```

AST · строки 147–151

```
149 Объявляет — TConstArrayView<UNiagaraRendererProperties*> LocalRenderers = GetRenderers();
150 Возвращает LocalRenderers.IsValidIndex(i) ? LocalRenderers[i] : nullptr
```

<a id="sym-365164"></a>

## FNiagaraEmitterInstance::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 156 · prototype

```
TConstArrayView<UNiagaraRendererProperties * > FNiagaraEmitterInstance::GetRenderers() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365165"></a>

## FNiagaraEmitterInstance::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 157 · function

```
TArrayView<UNiagaraRendererProperties * > FNiagaraEmitterInstance::GetRenderers()
```

AST · строки 157–161

```
159 Объявляет — TConstArrayView<UNiagaraRendererProperties*> Renderers = static_cast<const FNiagaraEmitterInstance*>(this)->GetRenderers();
160 Возвращает MakeArrayView(const_cast<UNiagaraRendererProperties**>(Renderers.GetData()), Renderers.Num())
```

<a id="sym-365166"></a>

## FNiagaraEmitterInstance::GetSpawnExecutionContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 167 · prototype

```
FNiagaraScriptExecutionContext & FNiagaraEmitterInstance::GetSpawnExecutionContext()
```

[Разбор связанной реализации](symbols-0373.md#sym-372956)

Комментарий исходника

```

Deprecated functionality code needs to be updated
```

<a id="sym-365167"></a>

## FNiagaraEmitterInstance::GetUpdateExecutionContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 170 · prototype

```
FNiagaraScriptExecutionContext & FNiagaraEmitterInstance::GetUpdateExecutionContext()
```

[Разбор связанной реализации](symbols-0373.md#sym-372957)

<a id="sym-365168"></a>

## FNiagaraEmitterInstance::GetEventExecutionContexts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 173 · prototype

```
TArrayView<FNiagaraScriptExecutionContext> FNiagaraEmitterInstance::GetEventExecutionContexts()
```

[Разбор связанной реализации](symbols-0373.md#sym-372958)

<a id="sym-365169"></a>

## FNiagaraEmitterInstance::GetCachedEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 176 · function

```
FVersionedNiagaraEmitter FNiagaraEmitterInstance::GetCachedEmitter() const
```

AST · строки 176–176

```
176 Возвращает VersionedEmitter
```

<a id="sym-365170"></a>

## FNiagaraEmitterInstance::GetCachedEmitterData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 179 · function

```
FVersionedNiagaraEmitterData * FNiagaraEmitterInstance::GetCachedEmitterData() const
```

Возвращает результат VersionedEmitter.GetEmitterData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает VersionedEmitter.GetEmitterData()
```

<a id="sym-365171"></a>

## FNiagaraEmitterInstance::GetSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 182 · prototype

```
TArray<FNiagaraSpawnInfo> & FNiagaraEmitterInstance::GetSpawnInfo()
```

[Разбор связанной реализации](symbols-0373.md#sym-372959)

<a id="sym-365172"></a>

## FNiagaraEmitterInstance::SetParticleComponentActive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 185 · prototype

```
void FNiagaraEmitterInstance::SetParticleComponentActive(FObjectKey ComponentKey,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372960)

<a id="sym-365173"></a>

## FNiagaraEmitterInstance::IsParticleComponentActive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 188 · prototype

```
bool FNiagaraEmitterInstance::IsParticleComponentActive(FObjectKey ComponentKey,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372961)

<a id="sym-365174"></a>

## FNiagaraEmitterInstance::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 191 · prototype

```
bool FNiagaraEmitterInstance::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372962)

<a id="sym-365175"></a>

## FNiagaraEmitterInstance::HasTicked

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 194 · prototype

```
bool FNiagaraEmitterInstance::HasTicked() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372963)

<a id="sym-365176"></a>

## FNiagaraEmitterInstance::SetExecutionState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 197 · prototype

```
void FNiagaraEmitterInstance::SetExecutionState(ENiagaraExecutionState InState)
```

[Разбор связанной реализации](symbols-0373.md#sym-372964)

<a id="sym-365177"></a>

## FNiagaraEmitterInstance::CalculateFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 201 · prototype

```
void FNiagaraEmitterInstance::CalculateFixedBounds(const FTransform & ToWorldSpace)
```

[Разбор связанной реализации](symbols-0373.md#sym-372965)

<a id="sym-365178"></a>

## FNiagaraEmitterInstance::GetTotalCPUTimeMS

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 205 · prototype

```
float FNiagaraEmitterInstance::GetTotalCPUTimeMS() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372966)

<a id="sym-365179"></a>

## FNiagaraEmitterInstance::GetCachedIDName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 208 · prototype

```
FName FNiagaraEmitterInstance::GetCachedIDName() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372967)

<a id="sym-365180"></a>

## FNiagaraEmitterInstance::GetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 211 · function

```
FNiagaraDataSet & FNiagaraEmitterInstance::GetData()
```

Границы Ctags · строки 211–211

```
211 Вызывает check(ParticleDataSet)
211 Возвращает *ParticleDataSet
```

<a id="sym-365181"></a>

## FNiagaraEmitterInstance::GetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEmitterInstance.h, строка 213 · function

```
const FNiagaraDataSet & FNiagaraEmitterInstance::GetData() const
```

Границы Ctags · строки 213–213

```
213 Вызывает check(ParticleDataSet)
213 Возвращает *ParticleDataSet
```

<a id="sym-365182"></a>

## FNiagaraCollisionEventPayload::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEvents.h, строка 28 · prototype

```
FNiagaraCollisionEventPayload::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365183"></a>

## UNiagaraEventReceiverEmitterAction::PerformAction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEvents.h, строка 53 · function

```
void UNiagaraEventReceiverEmitterAction::PerformAction(FNiagaraEmitterInstance & OwningSim,const FNiagaraEventReceiverProperties & OwningEventReceiver)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-365184"></a>

## UNiagaraEventReceiverEmitterAction_SpawnParticles::PerformAction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraEvents.h, строка 67 · prototype

```
void UNiagaraEventReceiverEmitterAction_SpawnParticles::PerformAction(FNiagaraEmitterInstance & OwningSim,const FNiagaraEventReceiverProperties & OwningEventReceiver)
```

[Разбор связанной реализации](symbols-0374.md#sym-373023)

<a id="sym-365185"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 25 · function

```
uint32 GetTypeHash(const FNiagaraDrawIndirectArgGenTaskInfo & Info)
```

AST · строки 25–28

```
27 Возвращает HashCombine(Info.InstanceCountBufferOffset, HashCombine(Info.NumIndicesPerInstance, HashCombine(Info.StartIndexLocation, Info.Flags)))
```

<a id="sym-365186"></a>

## FNiagaraGPUInstanceCountManager::FIndirectArgSlot::FIndirectArgSlot

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 53 · function

```
FNiagaraGPUInstanceCountManager::FIndirectArgSlot::FIndirectArgSlot()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-365187"></a>

## FNiagaraGPUInstanceCountManager::FIndirectArgSlot::FIndirectArgSlot

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 54 · function

```
FNiagaraGPUInstanceCountManager::FIndirectArgSlot::FIndirectArgSlot(FBufferRHIRef InBuffer,FShaderResourceViewRHIRef InSRV,uint32 InOffset)
```

AST · строки 54–54

```
54 Инициализирует — : Buffer(InBuffer), SRV(InSRV), Offset(InOffset)
54 Пустое тело функции.
```

<a id="sym-365188"></a>

## FNiagaraGPUInstanceCountManager::FIndirectArgSlot::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 55 · function

```
bool FNiagaraGPUInstanceCountManager::FIndirectArgSlot::IsValid() const
```

Результат определяет оператор != для левого операнда Offset и правого операнда INDEX_NONE.

AST · строки 55–55

```
55 Возвращает Offset != INDEX_NONE
```

<a id="sym-365189"></a>

## FNiagaraGPUInstanceCountManager::FNiagaraGPUInstanceCountManager

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 58 · prototype

```
FNiagaraGPUInstanceCountManager::FNiagaraGPUInstanceCountManager(ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-0374.md#sym-373072)

<a id="sym-365190"></a>

## FNiagaraGPUInstanceCountManager::~FNiagaraGPUInstanceCountManager

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 59 · prototype

```
FNiagaraGPUInstanceCountManager::~FNiagaraGPUInstanceCountManager()
```

[Разбор связанной реализации](symbols-0374.md#sym-373073)

<a id="sym-365191"></a>

## FNiagaraGPUInstanceCountManager::InitRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 62 · prototype

```
void FNiagaraGPUInstanceCountManager::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373074)

Комментарий исходника

```
Init resource for the first time.
```

<a id="sym-365192"></a>

## FNiagaraGPUInstanceCountManager::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 64 · prototype

```
void FNiagaraGPUInstanceCountManager::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0374.md#sym-373075)

Комментарий исходника

```
Free resources.
```

<a id="sym-365193"></a>

## FNiagaraGPUInstanceCountManager::GetInstanceCountBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 66 · function

```
const FRWBuffer & FNiagaraGPUInstanceCountManager::GetInstanceCountBuffer() const
```

Границы Ctags · строки 66–70

```
68 Вызывает check(UsedInstanceCounts <= AllocatedInstanceCounts)
69 Возвращает CountBuffer
```

<a id="sym-365194"></a>

## FNiagaraGPUInstanceCountManager::AcquireEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 73 · prototype

```
uint32 FNiagaraGPUInstanceCountManager::AcquireEntry()
```

[Разбор связанной реализации](symbols-0374.md#sym-373077)

Комментарий исходника

```
Acquire an entry from the free list, assumes this comes from being presized.
```

<a id="sym-365195"></a>

## FNiagaraGPUInstanceCountManager::AcquireOrAllocateEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 75 · prototype

```
uint32 FNiagaraGPUInstanceCountManager::AcquireOrAllocateEntry(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373078)

Комментарий исходника

```
Acquire an entry, this will either come from the free list or reallocate the buffer.
```

<a id="sym-365196"></a>

## FNiagaraGPUInstanceCountManager::FreeEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 78 · prototype

```
void FNiagaraGPUInstanceCountManager::FreeEntry(uint32 & BufferOffset)
```

[Разбор связанной реализации](symbols-0374.md#sym-373079)

Комментарий исходника

```
Free the entry and reset it to INDEX_NONE if valid.
```

<a id="sym-365197"></a>

## FNiagaraGPUInstanceCountManager::FreeEntryArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 80 · prototype

```
void FNiagaraGPUInstanceCountManager::FreeEntryArray(TConstArrayView<uint32> EntryArray)
```

[Разбор связанной реализации](symbols-0374.md#sym-373080)

Комментарий исходника

```
Free and array of entries, you are expected to reset or change to INDEX_NONE.
```

<a id="sym-365198"></a>

## FNiagaraGPUInstanceCountManager::CanAcquireCulledEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 82 · function

```
bool FNiagaraGPUInstanceCountManager::CanAcquireCulledEntry() const
```

Возвращает результат применения оператора ! к bAcquiredCulledCounts.

AST · строки 82–85

```
84 Возвращает !bAcquiredCulledCounts
```

<a id="sym-365199"></a>

## FNiagaraGPUInstanceCountManager::AcquireCulledEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 87 · function

```
uint32 FNiagaraGPUInstanceCountManager::AcquireCulledEntry()
```

AST · строки 87–91

```
89 Вызывает check(!bAcquiredCulledCounts)
90 Возвращает RequiredCulledCounts++
```

<a id="sym-365200"></a>

## FNiagaraGPUInstanceCountManager::AcquireCulledCountsBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 93 · prototype

```
FRWBuffer * FNiagaraGPUInstanceCountManager::AcquireCulledCountsBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373081)

<a id="sym-365201"></a>

## FNiagaraGPUInstanceCountManager::GetGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 95 · prototype

```
const uint32 * FNiagaraGPUInstanceCountManager::GetGPUReadback()
```

[Разбор связанной реализации](symbols-0374.md#sym-373086)

<a id="sym-365202"></a>

## FNiagaraGPUInstanceCountManager::ReleaseGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 96 · prototype

```
void FNiagaraGPUInstanceCountManager::ReleaseGPUReadback()
```

[Разбор связанной реализации](symbols-0374.md#sym-373087)

<a id="sym-365203"></a>

## FNiagaraGPUInstanceCountManager::EnqueueGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 97 · prototype

```
void FNiagaraGPUInstanceCountManager::EnqueueGPUReadback(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373088)

<a id="sym-365204"></a>

## FNiagaraGPUInstanceCountManager::HasPendingGPUReadback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 98 · prototype

```
bool FNiagaraGPUInstanceCountManager::HasPendingGPUReadback() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373089)

<a id="sym-365205"></a>

## FNiagaraGPUInstanceCountManager::AddDrawIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 101 · prototype

```
FIndirectArgSlot FNiagaraGPUInstanceCountManager::AddDrawIndirect(FRHICommandListBase & RHICmdList,uint32 InstanceCountBufferOffset,uint32 NumIndicesPerInstance,uint32 StartIndexLocation,bool bIsInstancedStereoEnabled,bool bCulled,ENiagaraGpuComputeTickStage::Type ReadyTickStage)
```

[Разбор связанной реализации](symbols-0374.md#sym-373084)

Комментарий исходника

```
Add a draw indirect task to generate the draw indirect args. Returns the draw indirect arg buffer offset.
```

<a id="sym-365206"></a>

## FNiagaraGPUInstanceCountManager::ResizeBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 104 · prototype

```
void FNiagaraGPUInstanceCountManager::ResizeBuffers(FRHICommandListImmediate & RHICmdList,int32 ReservedInstanceCounts)
```

[Разбор связанной реализации](symbols-0374.md#sym-373082)

Комментарий исходника

```
Resize instance count and draw indirect buffers to ensure it is big enough to hold all draw indirect args.
```

<a id="sym-365207"></a>

## FNiagaraGPUInstanceCountManager::FlushIndirectArgsPool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 106 · prototype

```
void FNiagaraGPUInstanceCountManager::FlushIndirectArgsPool(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373083)

<a id="sym-365208"></a>

## FNiagaraGPUInstanceCountManager::UpdateDrawIndirectBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 109 · prototype

```
void FNiagaraGPUInstanceCountManager::UpdateDrawIndirectBuffers(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface,FRHICommandList & RHICmdList,ENiagaraGPUCountUpdatePhase::Type CountPhase)
```

[Разбор связанной реализации](symbols-0374.md#sym-373085)

Комментарий исходника

```
Generate the draw indirect buffers, and reset all release counts.
```

<a id="sym-365209"></a>

## FNiagaraGPUInstanceCountManager::HasEntriesPendingFree

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 114 · function

```
bool FNiagaraGPUInstanceCountManager::HasEntriesPendingFree() const
```

AST · строки 114–114

```
114 Возвращает InstanceCountClearTasks.Num() > 0
```

<a id="sym-365210"></a>

## FNiagaraGPUInstanceCountManager::CopyToMultiViewCountBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 116 · prototype

```
void FNiagaraGPUInstanceCountManager::CopyToMultiViewCountBuffer(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373090)

<a id="sym-365211"></a>

## FNiagaraGPUInstanceCountManager::ProcessInitInstanceCountTasks

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 118 · prototype

```
void FNiagaraGPUInstanceCountManager::ProcessInitInstanceCountTasks(FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface,FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-0374.md#sym-373091)

<a id="sym-365212"></a>

## FNiagaraGPUInstanceCountManager::AddInstanceCountInitTask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 119 · prototype

```
void FNiagaraGPUInstanceCountManager::AddInstanceCountInitTask(uint32 Offset,uint32 Value)
```

[Разбор связанной реализации](symbols-0374.md#sym-373092)

<a id="sym-365213"></a>

## FNiagaraGPUInstanceCountManager::ReleaseCounts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUInstanceCountManager.h, строка 133 · prototype

```
void FNiagaraGPUInstanceCountManager::ReleaseCounts()
```

[Разбор связанной реализации](symbols-0374.md#sym-373076)

<a id="sym-365214"></a>

## FNiagaraGpuProfileEvent::FNiagaraGpuProfileEvent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 19 · prototype

```
FNiagaraGpuProfileEvent::FNiagaraGpuProfileEvent(const FNiagaraComputeInstanceData & InstanceData,const FNiagaraSimStageData & SimStageData,const bool bFirstInstanceData)
```

[Разбор связанной реализации](symbols-0374.md#sym-373117)

<a id="sym-365215"></a>

## FNiagaraGpuProfileEvent::FNiagaraGpuProfileEvent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 20 · prototype

```
FNiagaraGpuProfileEvent::FNiagaraGpuProfileEvent(const FNiagaraComputeInstanceData & InstanceData,FName CustomStageName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373118)

<a id="sym-365216"></a>

## FNiagaraGpuProfileScope::FNiagaraGpuProfileScope

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 36 · prototype

```
FNiagaraGpuProfileScope::FNiagaraGpuProfileScope(FRHICommandList & RHICmdList,const class FNiagaraGpuComputeDispatchInterface * ComputeDispatchInterface,const FNiagaraGpuProfileEvent & Event)
```

[Разбор связанной реализации](symbols-0374.md#sym-373119)

<a id="sym-365217"></a>

## FNiagaraGpuProfileScope::~FNiagaraGpuProfileScope

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 37 · prototype

```
FNiagaraGpuProfileScope::~FNiagaraGpuProfileScope()
```

[Разбор связанной реализации](symbols-0374.md#sym-373120)

<a id="sym-365218"></a>

## FNiagaraGpuProfilerListener::FNiagaraGpuProfilerListener

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 75 · prototype

```
FNiagaraGpuProfilerListener::FNiagaraGpuProfilerListener()
```

[Разбор связанной реализации](symbols-0374.md#sym-373113)

<a id="sym-365219"></a>

## FNiagaraGpuProfilerListener::~FNiagaraGpuProfilerListener

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 76 · prototype

```
FNiagaraGpuProfilerListener::~FNiagaraGpuProfilerListener()
```

[Разбор связанной реализации](symbols-0374.md#sym-373114)

<a id="sym-365220"></a>

## FNiagaraGpuProfilerListener::SetEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 78 · prototype

```
void FNiagaraGpuProfilerListener::SetEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0374.md#sym-373115)

<a id="sym-365221"></a>

## FNiagaraGpuProfilerListener::SetHandler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 79 · prototype

```
void FNiagaraGpuProfilerListener::SetHandler(TFunction<void (const FNiagaraGpuFrameResultsPtr &)> Function)
```

[Разбор связанной реализации](symbols-0374.md#sym-373116)

<a id="sym-365222"></a>

## FNiagaraGpuProfilerListener::IsEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 80 · function

```
bool FNiagaraGpuProfilerListener::IsEnabled() const
```

AST · строки 80–80

```
80 Возвращает bEnabled
```

<a id="sym-365223"></a>

## FNiagaraGPUProfilerInterface::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 92 · prototype

```
FNiagaraGPUProfilerInterface::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFrameResults,const FNiagaraGpuFrameResultsPtr &)
```

Явное объявление · строки 92–92

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFrameResults,const FNiagaraGpuFrameResultsPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365224"></a>

## FNiagaraGPUProfilerInterface::GetOnFrameResults_GameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 95 · function

```
FOnFrameResults & FNiagaraGPUProfilerInterface::GetOnFrameResults_GameThread()
```

Границы Ctags · строки 95–95

```
95 Вызывает check(IsInGameThread())
95 Возвращает OnFrameResults_GameThread
```

<a id="sym-365225"></a>

## FNiagaraGPUProfilerInterface::GetOnFrameResults_RenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 96 · function

```
FOnFrameResults & FNiagaraGPUProfilerInterface::GetOnFrameResults_RenderThread()
```

Границы Ctags · строки 96–96

```
96 Вызывает check(IsInRenderingThread())
96 Возвращает OnFrameResults_RenderThread
```

<a id="sym-365226"></a>

## FNiagaraGPUProfilerInterface::PostResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUProfilerInterface.h, строка 99 · prototype

```
void FNiagaraGPUProfilerInterface::PostResults(const FNiagaraGpuFrameResultsPtr & FrameResults)
```

[Разбор связанной реализации](symbols-0374.md#sym-373124)

<a id="sym-365227"></a>

## FNiagaraGPUSortInfo::SetSortFlags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSortInfo.h, строка 85 · function

```
void FNiagaraGPUSortInfo::SetSortFlags(bool bHighPrecisionKeys,ENiagaraGpuComputeTickStage::Type ReadyTickStage)
```

AST · строки 85–91

```
87 Записывает в SortFlags значение EGPUSortFlags::ValuesAsInt32 | (bHighPrecisionKeys ? EGPUSortFlags::HighPrecisionKeys : EGPUSortFlags::LowPrecisionKeys) | (ReadyTickStage == ENiagaraGpuComputeTickStage::PostOpaqueRender ? EGPUSortFlags::SortAfterPostRenderOpaque | EGPUSortFlags::KeyGenAfterPostRenderOpaque : EGPUSortFlags::SortAfterPreRender | EGPUSortFlags::KeyGenAfterPreRender)
```

<a id="sym-365228"></a>

## FNiagaraComputeDataInterfaceInstanceData::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 10 · prototype

```
FNiagaraComputeDataInterfaceInstanceData::UE_NONCOPYABLE(FNiagaraComputeDataInterfaceInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-365229"></a>

## FNiagaraComputeDataInterfaceInstanceData::FNiagaraComputeDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 11 · function

```
FNiagaraComputeDataInterfaceInstanceData::FNiagaraComputeDataInterfaceInstanceData()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-365230"></a>

## FNiagaraComputeDataInterfaceInstanceData::~FNiagaraComputeDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 13 · prototype

```
FNiagaraComputeDataInterfaceInstanceData::~FNiagaraComputeDataInterfaceInstanceData()
```

[Разбор связанной реализации](symbols-0374.md#sym-373126)

<a id="sym-365231"></a>

## FNiagaraComputeInstanceData::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 24 · prototype

```
FNiagaraComputeInstanceData::UE_NONCOPYABLE(FNiagaraComputeInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-365232"></a>

## FNiagaraComputeInstanceData::FNiagaraComputeInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 49 · prototype

```
FNiagaraComputeInstanceData::FNiagaraComputeInstanceData()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365233"></a>

## FNiagaraComputeInstanceData::IsOutputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 50 · prototype

```
bool FNiagaraComputeInstanceData::IsOutputStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 CurrentStage) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370026)

<a id="sym-365234"></a>

## FNiagaraComputeInstanceData::IsInputStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 51 · prototype

```
bool FNiagaraComputeInstanceData::IsInputStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 CurrentStage) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370027)

<a id="sym-365235"></a>

## FNiagaraComputeInstanceData::IsIterationStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 52 · prototype

```
bool FNiagaraComputeInstanceData::IsIterationStage(FNiagaraDataInterfaceProxy * DIProxy,uint32 CurrentStage) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370028)

<a id="sym-365236"></a>

## FNiagaraComputeInstanceData::FindIterationInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 53 · prototype

```
FNiagaraDataInterfaceProxyRW * FNiagaraComputeInstanceData::FindIterationInterface(uint32 SimulationStageIndex) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370029)

<a id="sym-365237"></a>

## FNiagaraGPUSystemTick::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 74 · prototype

```
void FNiagaraGPUSystemTick::Init(FNiagaraSystemInstance * InSystemInstance)
```

[Разбор связанной реализации](symbols-0374.md#sym-373127)

<a id="sym-365238"></a>

## FNiagaraGPUSystemTick::Destroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 75 · prototype

```
void FNiagaraGPUSystemTick::Destroy()
```

[Разбор связанной реализации](symbols-0374.md#sym-373128)

<a id="sym-365239"></a>

## FNiagaraGPUSystemTick::GetInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 77 · function

```
TArrayView<FNiagaraComputeInstanceData> FNiagaraGPUSystemTick::GetInstances() const
```

AST · строки 77–80

```
79 Возвращает MakeArrayView(reinterpret_cast<FNiagaraComputeInstanceData*>(InstanceData_ParamData_Packed), InstanceCount)
```

<a id="sym-365240"></a>

## FNiagaraGPUSystemTick::GetGlobalParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 82 · function

```
void FNiagaraGPUSystemTick::GetGlobalParameters(const FNiagaraComputeInstanceData & InstanceData,void * OutputParameters) const
```

AST · строки 82–86

```
84 Объявляет — const uint32 ParamSize = sizeof(FNiagaraGlobalParameters) * (InstanceData.Context->HasInterpolationParameters ? 2 : 1);
85 Вызывает FMemory::Memcpy(OutputParameters, GlobalParamData, ParamSize)
```

<a id="sym-365241"></a>

## FNiagaraGPUSystemTick::GetSystemParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 88 · function

```
void FNiagaraGPUSystemTick::GetSystemParameters(const FNiagaraComputeInstanceData & InstanceData,void * OutputParameters) const
```

AST · строки 88–92

```
90 Объявляет — const uint32 ParamSize = sizeof(FNiagaraSystemParameters) * (InstanceData.Context->HasInterpolationParameters ? 2 : 1);
91 Вызывает FMemory::Memcpy(OutputParameters, SystemParamData, ParamSize)
```

<a id="sym-365242"></a>

## FNiagaraGPUSystemTick::GetOwnerParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 94 · function

```
void FNiagaraGPUSystemTick::GetOwnerParameters(const FNiagaraComputeInstanceData & InstanceData,void * OutputParameters) const
```

AST · строки 94–98

```
96 Объявляет — const uint32 ParamSize = sizeof(FNiagaraOwnerParameters) * (InstanceData.Context->HasInterpolationParameters ? 2 : 1);
97 Вызывает FMemory::Memcpy(OutputParameters, OwnerParamData, ParamSize)
```

<a id="sym-365243"></a>

## FNiagaraGPUSystemTick::GetEmitterParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 100 · function

```
void FNiagaraGPUSystemTick::GetEmitterParameters(const FNiagaraComputeInstanceData & InstanceData,void * OutputParameters) const
```

AST · строки 100–104

```
102 Объявляет — const uint32 ParamSize = sizeof(FNiagaraEmitterParameters) * (InstanceData.Context->HasInterpolationParameters ? 2 : 1);
103 Вызывает FMemory::Memcpy(OutputParameters, InstanceData.EmitterParamData, ParamSize)
```

<a id="sym-365244"></a>

## FNiagaraGPUSystemTick::BuildUniformBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 106 · prototype

```
void FNiagaraGPUSystemTick::BuildUniformBuffers()
```

[Разбор связанной реализации](symbols-0374.md#sym-373129)

<a id="sym-365245"></a>

## FNiagaraGPUSystemTick::GetExternalUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 108 · function

```
FRHIUniformBuffer * FNiagaraGPUSystemTick::GetExternalUniformBuffer(const FNiagaraComputeInstanceData & InstanceData,bool bPrevious) const
```

AST · строки 108–113

```
110 Объявляет — const int32 InstanceIndex = UE_PTRDIFF_TO_INT32(&InstanceData - GetInstances().GetData());
111 Объявляет — const int32 BufferIndex = InstanceIndex + (bPrevious ? InstanceCount : 0);
112 Возвращает ExternalUnformBuffers_RT[BufferIndex]
```

<a id="sym-365246"></a>

## FNiagaraGPUSystemTick::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraGPUSystemTick.h, строка 115 · function

```
bool FNiagaraGPUSystemTick::IsValid() const
```

Возвращает результат применения оператора ! к bHasErrors.

AST · строки 115–115

```
115 Возвращает !bHasErrors
```

<a id="sym-365247"></a>

## ANiagaraLensEffectBase::ANiagaraLensEffectBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 24 · prototype

```
ANiagaraLensEffectBase::ANiagaraLensEffectBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0374.md#sym-373447)

<a id="sym-365248"></a>

## ANiagaraLensEffectBase::GetRelativeTransform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 67 · prototype

```
const FTransform & ANiagaraLensEffectBase::GetRelativeTransform() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373448)

Комментарий исходника

```
~ Begin ICameraLensEffectInterface interface
```

<a id="sym-365249"></a>

## ANiagaraLensEffectBase::GetBaseFOV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 68 · prototype

```
float ANiagaraLensEffectBase::GetBaseFOV() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373449)

<a id="sym-365250"></a>

## ANiagaraLensEffectBase::ShouldAllowMultipleInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 69 · prototype

```
bool ANiagaraLensEffectBase::ShouldAllowMultipleInstances() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373450)

<a id="sym-365251"></a>

## ANiagaraLensEffectBase::ResetWhenTriggered

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 70 · prototype

```
bool ANiagaraLensEffectBase::ResetWhenTriggered() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373451)

<a id="sym-365252"></a>

## ANiagaraLensEffectBase::ShouldTreatEmitterAsSame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 71 · prototype

```
bool ANiagaraLensEffectBase::ShouldTreatEmitterAsSame(TSubclassOf<AActor> OtherEmitter) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373452)

<a id="sym-365253"></a>

## ANiagaraLensEffectBase::NotifyWillBePooled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 72 · prototype

```
void ANiagaraLensEffectBase::NotifyWillBePooled()
```

[Разбор связанной реализации](symbols-0374.md#sym-373453)

<a id="sym-365254"></a>

## ANiagaraLensEffectBase::AdjustBaseFOV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 73 · prototype

```
void ANiagaraLensEffectBase::AdjustBaseFOV(float NewFOV)
```

[Разбор связанной реализации](symbols-0374.md#sym-373454)

<a id="sym-365255"></a>

## ANiagaraLensEffectBase::RegisterCamera

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 74 · prototype

```
void ANiagaraLensEffectBase::RegisterCamera(APlayerCameraManager * CameraManager)
```

[Разбор связанной реализации](symbols-0374.md#sym-373455)

<a id="sym-365256"></a>

## ANiagaraLensEffectBase::NotifyRetriggered

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 75 · prototype

```
void ANiagaraLensEffectBase::NotifyRetriggered()
```

[Разбор связанной реализации](symbols-0374.md#sym-373456)

<a id="sym-365257"></a>

## ANiagaraLensEffectBase::ActivateLensEffect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 76 · prototype

```
void ANiagaraLensEffectBase::ActivateLensEffect()
```

[Разбор связанной реализации](symbols-0374.md#sym-373457)

<a id="sym-365258"></a>

## ANiagaraLensEffectBase::DeactivateLensEffect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 77 · prototype

```
void ANiagaraLensEffectBase::DeactivateLensEffect()
```

[Разбор связанной реализации](symbols-0374.md#sym-373458)

<a id="sym-365259"></a>

## ANiagaraLensEffectBase::IsLooping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 78 · prototype

```
bool ANiagaraLensEffectBase::IsLooping() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373460)

<a id="sym-365260"></a>

## ANiagaraLensEffectBase::EndPlay

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraLensEffectBase.h, строка 81 · prototype

```
void ANiagaraLensEffectBase::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0374.md#sym-373459)

<a id="sym-365261"></a>

## UNiagaraParameterCollectionInstance::~UNiagaraParameterCollectionInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 24 · prototype

```
UNiagaraParameterCollectionInstance::~UNiagaraParameterCollectionInstance()
```

[Разбор связанной реализации](symbols-0374.md#sym-373679)

<a id="sym-365262"></a>

## UNiagaraParameterCollectionInstance::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 27 · prototype

```
void UNiagaraParameterCollectionInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0374.md#sym-373680)

Комментарий исходника

```
~UObject interface
```

<a id="sym-365263"></a>

## UNiagaraParameterCollectionInstance::IsDefaultInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 30 · prototype

```
bool UNiagaraParameterCollectionInstance::IsDefaultInstance() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373682)

<a id="sym-365264"></a>

## UNiagaraParameterCollectionInstance::SetParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 32 · prototype

```
void UNiagaraParameterCollectionInstance::SetParent(UNiagaraParameterCollection * InParent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373681)

<a id="sym-365265"></a>

## UNiagaraParameterCollectionInstance::GetParent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 33 · function

```
UNiagaraParameterCollection * UNiagaraParameterCollectionInstance::GetParent() const
```

AST · строки 33–33

```
33 Возвращает Collection
```

<a id="sym-365266"></a>

## UNiagaraParameterCollectionInstance::GetParameterStore

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 35 · function

```
FNiagaraParameterStore & UNiagaraParameterCollectionInstance::GetParameterStore()
```

Границы Ctags · строки 35–35

```
35 Возвращает ParameterStorage
```

<a id="sym-365267"></a>

## UNiagaraParameterCollectionInstance::GetParameterStore

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 36 · function

```
const FNiagaraParameterStore & UNiagaraParameterCollectionInstance::GetParameterStore() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ParameterStorage
```

<a id="sym-365268"></a>

## UNiagaraParameterCollectionInstance::AddParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 38 · prototype

```
bool UNiagaraParameterCollectionInstance::AddParameter(const FNiagaraVariable & Parameter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373683)

<a id="sym-365269"></a>

## UNiagaraParameterCollectionInstance::RemoveParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 39 · prototype

```
bool UNiagaraParameterCollectionInstance::RemoveParameter(const FNiagaraVariable & Parameter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373684)

<a id="sym-365270"></a>

## UNiagaraParameterCollectionInstance::RenameParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 40 · prototype

```
void UNiagaraParameterCollectionInstance::RenameParameter(const FNiagaraVariable & Parameter,FName NewName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373685)

<a id="sym-365271"></a>

## UNiagaraParameterCollectionInstance::Empty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 41 · prototype

```
void UNiagaraParameterCollectionInstance::Empty()
```

[Разбор связанной реализации](symbols-0374.md#sym-373686)

<a id="sym-365272"></a>

## UNiagaraParameterCollectionInstance::GetParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 42 · prototype

```
void UNiagaraParameterCollectionInstance::GetParameters(TArray<FNiagaraVariable> & OutParameters)
```

[Разбор связанной реализации](symbols-0374.md#sym-373687)

<a id="sym-365273"></a>

## UNiagaraParameterCollectionInstance::IsExternallyDriven

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 43 · prototype

```
bool UNiagaraParameterCollectionInstance::IsExternallyDriven(const FNiagaraVariable & Parameter) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373692)

<a id="sym-365274"></a>

## UNiagaraParameterCollectionInstance::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 45 · prototype

```
void UNiagaraParameterCollectionInstance::Tick(UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373699)

<a id="sym-365275"></a>

## UNiagaraParameterCollectionInstance::OverridesParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 56 · prototype

```
bool UNiagaraParameterCollectionInstance::OverridesParameter(const FNiagaraVariable & Parameter) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373703)

<a id="sym-365276"></a>

## UNiagaraParameterCollectionInstance::SetOverridesParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 57 · prototype

```
void UNiagaraParameterCollectionInstance::SetOverridesParameter(const FNiagaraVariable & Parameter,bool bOverrides)
```

[Разбор связанной реализации](symbols-0374.md#sym-373704)

<a id="sym-365277"></a>

## UNiagaraParameterCollectionInstance::SyncWithCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 60 · prototype

```
void UNiagaraParameterCollectionInstance::SyncWithCollection()
```

[Разбор связанной реализации](symbols-0374.md#sym-373700)

Комментарий исходника

```
Synchronizes this instance with any changes with it's parent collection.
```

<a id="sym-365278"></a>

## UNiagaraParameterCollectionInstance::SyncWithCollectionParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 61 · prototype

```
void UNiagaraParameterCollectionInstance::SyncWithCollectionParameters(TConstArrayView<FName> ParametersToRefresh)
```

[Разбор связанной реализации](symbols-0374.md#sym-373702)

<a id="sym-365279"></a>

## UNiagaraParameterCollectionInstance::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 63 · prototype

```
void UNiagaraParameterCollectionInstance::Bind(UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373689)

<a id="sym-365280"></a>

## UNiagaraParameterCollectionInstance::Unbind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 64 · prototype

```
void UNiagaraParameterCollectionInstance::Unbind(UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373695)

<a id="sym-365281"></a>

## UNiagaraParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 67 · function

```
UNiagaraParameterCollectionInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParameterValuesChanged,TConstArrayView<FName>)
```

Границы Ctags · строки 67–68

```
68 Возвращает OnParameterValuesChanged
```

<a id="sym-365282"></a>

## UNiagaraParameterCollectionInstance::RefreshSourceParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 72 · prototype

```
void UNiagaraParameterCollectionInstance::RefreshSourceParameters(UWorld * World,const TArray<TPair<FName,float>> & ScalarParameters,const TArray<TPair<FName,FLinearColor>> & VectorParameters)
```

[Разбор связанной реализации](symbols-0374.md#sym-373696)

<a id="sym-365283"></a>

## UNiagaraParameterCollectionInstance::EnsureNotBoundToMaterialParameterCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 73 · prototype

```
bool UNiagaraParameterCollectionInstance::EnsureNotBoundToMaterialParameterCollection(FName InVariableName,FString CallingFunction) const
```

Реализация для этой записи пока не установлена.

<a id="sym-365284"></a>

## UNiagaraParameterCollectionInstance::InitDelegates

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 75 · prototype

```
void UNiagaraParameterCollectionInstance::InitDelegates(UNiagaraParameterCollection * ParentCollection)
```

[Разбор связанной реализации](symbols-0374.md#sym-373697)

<a id="sym-365285"></a>

## UNiagaraParameterCollectionInstance::ResetDelegates

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 76 · prototype

```
void UNiagaraParameterCollectionInstance::ResetDelegates(UNiagaraParameterCollection * ParentCollection)
```

[Разбор связанной реализации](symbols-0374.md#sym-373698)

<a id="sym-365286"></a>

## UNiagaraParameterCollectionInstance::DirtyParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 97 · function

```
void UNiagaraParameterCollectionInstance::DirtyParameters()
```

Выполняет присваивание ParametersNeedReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в ParametersNeedReset значение true
```

<a id="sym-365287"></a>

## UNiagaraParameterCollectionInstance::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 108 · prototype

```
void UNiagaraParameterCollectionInstance::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0374.md#sym-373705)

<a id="sym-365288"></a>

## UNiagaraParameterCollectionInstance::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 109 · prototype

```
void UNiagaraParameterCollectionInstance::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373706)

<a id="sym-365289"></a>

## UNiagaraParameterCollectionInstance::GetBoolParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 116 · prototype

```
bool UNiagaraParameterCollectionInstance::GetBoolParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373707)

<a id="sym-365290"></a>

## UNiagaraParameterCollectionInstance::GetFloatParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 119 · prototype

```
float UNiagaraParameterCollectionInstance::GetFloatParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373708)

<a id="sym-365291"></a>

## UNiagaraParameterCollectionInstance::GetIntParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 122 · prototype

```
int32 UNiagaraParameterCollectionInstance::GetIntParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373709)

<a id="sym-365292"></a>

## UNiagaraParameterCollectionInstance::GetVector2DParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 125 · prototype

```
FVector2D UNiagaraParameterCollectionInstance::GetVector2DParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373710)

<a id="sym-365293"></a>

## UNiagaraParameterCollectionInstance::GetVectorParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 128 · prototype

```
FVector UNiagaraParameterCollectionInstance::GetVectorParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373711)

<a id="sym-365294"></a>

## UNiagaraParameterCollectionInstance::GetVector4Parameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 131 · prototype

```
FVector4 UNiagaraParameterCollectionInstance::GetVector4Parameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373712)

<a id="sym-365295"></a>

## UNiagaraParameterCollectionInstance::GetQuatParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 134 · prototype

```
FQuat UNiagaraParameterCollectionInstance::GetQuatParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373713)

<a id="sym-365296"></a>

## UNiagaraParameterCollectionInstance::GetColorParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 137 · prototype

```
FLinearColor UNiagaraParameterCollectionInstance::GetColorParameter(const FString & InVariableName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373714)

<a id="sym-365297"></a>

## UNiagaraParameterCollectionInstance::SetBoolParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 140 · prototype

```
void UNiagaraParameterCollectionInstance::SetBoolParameter(const FString & InVariableName,bool InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373716)

<a id="sym-365298"></a>

## UNiagaraParameterCollectionInstance::SetFloatParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 143 · prototype

```
void UNiagaraParameterCollectionInstance::SetFloatParameter(const FString & InVariableName,float InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373717)

<a id="sym-365299"></a>

## UNiagaraParameterCollectionInstance::SetIntParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 146 · prototype

```
void UNiagaraParameterCollectionInstance::SetIntParameter(const FString & InVariableName,int32 InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373718)

<a id="sym-365300"></a>

## UNiagaraParameterCollectionInstance::SetVector2DParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 149 · prototype

```
void UNiagaraParameterCollectionInstance::SetVector2DParameter(const FString & InVariableName,FVector2D InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373719)

<a id="sym-365301"></a>

## UNiagaraParameterCollectionInstance::SetVectorParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 152 · prototype

```
void UNiagaraParameterCollectionInstance::SetVectorParameter(const FString & InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373720)

<a id="sym-365302"></a>

## UNiagaraParameterCollectionInstance::SetVector4Parameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 155 · prototype

```
void UNiagaraParameterCollectionInstance::SetVector4Parameter(const FString & InVariableName,const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373721)

<a id="sym-365303"></a>

## UNiagaraParameterCollectionInstance::SetColorParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 158 · prototype

```
void UNiagaraParameterCollectionInstance::SetColorParameter(const FString & InVariableName,FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373722)

<a id="sym-365304"></a>

## UNiagaraParameterCollectionInstance::SetQuatParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 161 · prototype

```
void UNiagaraParameterCollectionInstance::SetQuatParameter(const FString & InVariableName,const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0374.md#sym-373723)

<a id="sym-365305"></a>

## UNiagaraParameterCollection::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 178 · prototype

```
void UNiagaraParameterCollection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0374.md#sym-373725)

<a id="sym-365306"></a>

## UNiagaraParameterCollection::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 179 · prototype

```
void UNiagaraParameterCollection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0374.md#sym-373726)

<a id="sym-365307"></a>

## UNiagaraParameterCollection::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 180 · prototype

```
void UNiagaraParameterCollection::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0374.md#sym-373729)

<a id="sym-365308"></a>

## UNiagaraParameterCollection::PreEditUndo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 184 · prototype

```
void UNiagaraParameterCollection::PreEditUndo()
```

[Разбор связанной реализации](symbols-0374.md#sym-373727)

<a id="sym-365309"></a>

## UNiagaraParameterCollection::PostEditUndo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 185 · prototype

```
void UNiagaraParameterCollection::PostEditUndo()
```

[Разбор связанной реализации](symbols-0374.md#sym-373728)

<a id="sym-365310"></a>

## UNiagaraParameterCollection::IndexOfParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 189 · prototype

```
int32 UNiagaraParameterCollection::IndexOfParameter(const FNiagaraVariable & Var)
```

[Разбор связанной реализации](symbols-0374.md#sym-373730)

<a id="sym-365311"></a>

## UNiagaraParameterCollection::AddParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 191 · prototype

```
int32 UNiagaraParameterCollection::AddParameter(const FNiagaraVariable & Parameter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373732)

<a id="sym-365312"></a>

## UNiagaraParameterCollection::AddParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 192 · prototype

```
int32 UNiagaraParameterCollection::AddParameter(FName Name,FNiagaraTypeDefinition Type)
```

[Разбор связанной реализации](symbols-0374.md#sym-373733)

<a id="sym-365313"></a>

## UNiagaraParameterCollection::RemoveParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 193 · prototype

```
void UNiagaraParameterCollection::RemoveParameter(const FNiagaraVariable & Parameter)
```

[Разбор связанной реализации](symbols-0374.md#sym-373734)

<a id="sym-365314"></a>

## UNiagaraParameterCollection::RenameParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 194 · prototype

```
void UNiagaraParameterCollection::RenameParameter(FNiagaraVariable & Parameter,FName NewName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373735)

<a id="sym-365315"></a>

## UNiagaraParameterCollection::GetParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 196 · function

```
TArray<FNiagaraVariable> & UNiagaraParameterCollection::GetParameters()
```

Границы Ctags · строки 196–196

```
196 Возвращает Parameters
```

<a id="sym-365316"></a>

## UNiagaraParameterCollection::GetParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 197 · function

```
const TArray<FNiagaraVariable> & UNiagaraParameterCollection::GetParameters() const
```

Границы Ctags · строки 197–197

```
197 Возвращает Parameters
```

<a id="sym-365317"></a>

## UNiagaraParameterCollection::GetSourceCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 199 · function

```
const UMaterialParameterCollection * UNiagaraParameterCollection::GetSourceCollection() const
```

AST · строки 199–199

```
199 Возвращает SourceMaterialCollection
```

<a id="sym-365318"></a>

## UNiagaraParameterCollection::GetDefaultInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 204 · function

```
UNiagaraParameterCollectionInstance * UNiagaraParameterCollection::GetDefaultInstance()
```

AST · строки 204–204

```
204 Возвращает DefaultInstance
```

<a id="sym-365319"></a>

## UNiagaraParameterCollection::GetDefaultInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 205 · function

```
const UNiagaraParameterCollectionInstance * UNiagaraParameterCollection::GetDefaultInstance() const
```

AST · строки 205–205

```
205 Возвращает DefaultInstance
```

<a id="sym-365320"></a>

## UNiagaraParameterCollection::ParameterNameFromFriendlyName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 212 · prototype

```
FString UNiagaraParameterCollection::ParameterNameFromFriendlyName(const FString & FriendlyName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373745)

Комментарий исходника

```
Takes the friendly name presented to the UI and converts to the real parameter name used under the hood.
Converts from "ParameterName" to "CollectionUniqueName_ParameterName".
```

<a id="sym-365321"></a>

## UNiagaraParameterCollection::ConditionalAddFullNamespace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 214 · prototype

```
FName UNiagaraParameterCollection::ConditionalAddFullNamespace(FName FriendlyParameterName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373744)

<a id="sym-365322"></a>

## UNiagaraParameterCollection::ParameterNameFromFriendlyString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 215 · prototype

```
FName UNiagaraParameterCollection::ParameterNameFromFriendlyString(const FString & FriendlyName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373746)

<a id="sym-365323"></a>

## UNiagaraParameterCollection::CollectionParameterFromFriendlyParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 222 · prototype

```
FNiagaraVariable UNiagaraParameterCollection::CollectionParameterFromFriendlyParameter(const FNiagaraVariable & FriendlyParameter) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373739)

<a id="sym-365324"></a>

## UNiagaraParameterCollection::FriendlyParameterFromCollectionParameter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 223 · prototype

```
FNiagaraVariable UNiagaraParameterCollection::FriendlyParameterFromCollectionParameter(const FNiagaraVariable & CollectionParameter) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373740)

<a id="sym-365325"></a>

## UNiagaraParameterCollection::FriendlyNameFromParameterName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 226 · prototype

```
FString UNiagaraParameterCollection::FriendlyNameFromParameterName(FString ParameterName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373742)

<a id="sym-365326"></a>

## UNiagaraParameterCollection::FriendlyNameFromParameterName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 227 · prototype

```
FName UNiagaraParameterCollection::FriendlyNameFromParameterName(FName ParameterName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373743)

<a id="sym-365327"></a>

## UNiagaraParameterCollection::GetFullNamespace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 230 · prototype

```
FString UNiagaraParameterCollection::GetFullNamespace() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373741)

<a id="sym-365328"></a>

## UNiagaraParameterCollection::GetFullNamespaceName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 232 · function

```
FName UNiagaraParameterCollection::GetFullNamespaceName() const
```

AST · строки 232–232

```
232 Возвращает FullNamespace
```

<a id="sym-365329"></a>

## UNiagaraParameterCollection::GetCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 235 · prototype

```
FNiagaraCompileHash UNiagaraParameterCollection::GetCompileHash() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373737)

Комментарий исходника

```
The compile Id is an indicator to any compiled scripts that reference this collection that contents may have changed and a recompile is recommended to be safe.
```

<a id="sym-365330"></a>

## UNiagaraParameterCollection::RefreshCompileId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 238 · prototype

```
void UNiagaraParameterCollection::RefreshCompileId()
```

[Разбор связанной реализации](symbols-0374.md#sym-373738)

Комментарий исходника

```
If for any reason this data has changed externally and needs recompilation and it isn't autodetected, use this method.
```

<a id="sym-365331"></a>

## UNiagaraParameterCollection::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 241 · prototype

```
void UNiagaraParameterCollection::PostLoad()
```

[Разбор связанной реализации](symbols-0374.md#sym-373752)

Комментарий исходника

```
~UObject interface
```

<a id="sym-365332"></a>

## UNiagaraParameterCollection::GetNamespace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 244 · function

```
FName UNiagaraParameterCollection::GetNamespace() const
```

AST · строки 244–244

```
244 Возвращает Namespace
```

<a id="sym-365333"></a>

## UNiagaraParameterCollection::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 247 · prototype

```
UNiagaraParameterCollection::DECLARE_MULTICAST_DELEGATE(FOnCollectionChanged)
```

Явное объявление · строки 247–247

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCollectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-365334"></a>

## UNiagaraParameterCollection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 250 · prototype

```
UNiagaraParameterCollection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParameterValuesChanged,TConstArrayView<FName>)
```

Явное объявление · строки 250–250

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParameterValuesChanged,TConstArrayView<FName>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365335"></a>

## UNiagaraParameterCollection::MakeNamespaceNameUnique

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 262 · prototype

```
void UNiagaraParameterCollection::MakeNamespaceNameUnique()
```

[Разбор связанной реализации](symbols-0374.md#sym-373747)

<a id="sym-365336"></a>

## UNiagaraParameterCollection::NamespaceChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 263 · prototype

```
void UNiagaraParameterCollection::NamespaceChanged()
```

[Разбор связанной реализации](symbols-0374.md#sym-373751)

<a id="sym-365337"></a>

## UNiagaraParameterCollection::RefreshSourceMaterialCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 264 · prototype

```
void UNiagaraParameterCollection::RefreshSourceMaterialCollection()
```

[Разбор связанной реализации](symbols-0374.md#sym-373748)

<a id="sym-365338"></a>

## UNiagaraParameterCollection::BuildFullNamespace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterCollection.h, строка 285 · prototype

```
void UNiagaraParameterCollection::BuildFullNamespace()
```

[Разбор связанной реализации](symbols-0374.md#sym-373736)

<a id="sym-365339"></a>

## UNiagaraParameterDefinitionsBase::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 20 · prototype

```
UNiagaraParameterDefinitionsBase::DECLARE_MULTICAST_DELEGATE(FOnParameterDefinitionsChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParameterDefinitionsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-365340"></a>

## UNiagaraParameterDefinitionsBase::IsEditorOnly

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 23 · function

```
bool UNiagaraParameterDefinitionsBase::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-365341"></a>

## UNiagaraParameterDefinitionsBase::GetDefinitionsUniqueId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 26 · function

```
const FGuid & UNiagaraParameterDefinitionsBase::GetDefinitionsUniqueId() const
```

Границы Ctags · строки 26–26

```
26 Возвращает UniqueId
```

<a id="sym-365342"></a>

## UNiagaraParameterDefinitionsBase::GetChangeIdHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 27 · function

```
int32 UNiagaraParameterDefinitionsBase::GetChangeIdHash() const
```

AST · строки 27–27

```
27 Возвращает 0
```

<a id="sym-365343"></a>

## UNiagaraParameterDefinitionsBase::GetParameterIds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 28 · function

```
TSet<FGuid> UNiagaraParameterDefinitionsBase::GetParameterIds() const
```

AST · строки 28–28

```
28 Возвращает TSet<FGuid>()
```

<a id="sym-365344"></a>

## UNiagaraParameterDefinitionsBase::GetOnParameterDefinitionsChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsBase.h, строка 30 · function

```
FOnParameterDefinitionsChanged & UNiagaraParameterDefinitionsBase::GetOnParameterDefinitionsChanged()
```

Границы Ctags · строки 30–30

```
30 Возвращает OnParameterDefinitionsChangedDelegate
```

<a id="sym-365345"></a>

## FParameterDefinitionsSubscription::FParameterDefinitionsSubscription

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 24 · function

```
FParameterDefinitionsSubscription::FParameterDefinitionsSubscription()
```

AST · строки 24–28

```
25 Инициализирует — : Definitions(nullptr) , DefinitionsId_DEPRECATED() , CachedChangeIdHash(0)
28 Пустое тело функции.
```

<a id="sym-365346"></a>

## INiagaraParameterDefinitionsSubscriber::~INiagaraParameterDefinitionsSubscriber

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 48 · prototype

```
INiagaraParameterDefinitionsSubscriber::~INiagaraParameterDefinitionsSubscriber()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365347"></a>

## INiagaraParameterDefinitionsSubscriber::PostLoadDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 53 · prototype

```
void INiagaraParameterDefinitionsSubscriber::PostLoadDefinitionsSubscriptions(TWeakObjectPtr<UObject> WeakOwner,FDeferredSyncFunction DeferredSync)
```

Комментарий исходника

```
Post load definitions
If the asset registry has not finished loading files the DeferredSync will be called when it has done so with the first argument being resolved Owner
The callback is expected to return all of the subsribers that WeakOwner contains
```

<a id="sym-365348"></a>

## INiagaraParameterDefinitionsSubscriber::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 56 · prototype

```
const TArray<FParameterDefinitionsSubscription> & INiagaraParameterDefinitionsSubscriber::GetParameterDefinitionsSubscriptions() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365349"></a>

## INiagaraParameterDefinitionsSubscriber::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 57 · prototype

```
TArray<FParameterDefinitionsSubscription> & INiagaraParameterDefinitionsSubscriber::GetParameterDefinitionsSubscriptions()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365350"></a>

## INiagaraParameterDefinitionsSubscriber::GetAllSourceScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 60 · prototype

```
TArray<UNiagaraScriptSourceBase * > INiagaraParameterDefinitionsSubscriber::GetAllSourceScripts()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365351"></a>

## INiagaraParameterDefinitionsSubscriber::GetSourceObjectPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 63 · prototype

```
FString INiagaraParameterDefinitionsSubscriber::GetSourceObjectPathName() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365352"></a>

## INiagaraParameterDefinitionsSubscriber::GetEditorOnlyParametersAdapters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 67 · function

```
TArray<UNiagaraEditorParametersAdapterBase * > INiagaraParameterDefinitionsSubscriber::GetEditorOnlyParametersAdapters()
```

AST · строки 67–67

```
67 Возвращает TArray<UNiagaraEditorParametersAdapterBase*>()
```

<a id="sym-365353"></a>

## INiagaraParameterDefinitionsSubscriber::GetOwnedParameterDefinitionsSubscribers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 72 · function

```
TArray<INiagaraParameterDefinitionsSubscriber * > INiagaraParameterDefinitionsSubscriber::GetOwnedParameterDefinitionsSubscribers()
```

AST · строки 72–72

```
72 Возвращает TArray<INiagaraParameterDefinitionsSubscriber*>()
```

<a id="sym-365354"></a>

## INiagaraParameterDefinitionsSubscriber::GetSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 74 · prototype

```
TArray<UNiagaraParameterDefinitionsBase * > INiagaraParameterDefinitionsSubscriber::GetSubscribedParameterDefinitions() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373771)

<a id="sym-365355"></a>

## INiagaraParameterDefinitionsSubscriber::GetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 75 · prototype

```
bool INiagaraParameterDefinitionsSubscriber::GetIsSubscribedToParameterDefinitions(const UNiagaraParameterDefinitionsBase * Definition) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373772)

<a id="sym-365356"></a>

## INiagaraParameterDefinitionsSubscriber::FindSubscribedParameterDefinitionsById

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 76 · prototype

```
UNiagaraParameterDefinitionsBase * INiagaraParameterDefinitionsSubscriber::FindSubscribedParameterDefinitionsById(const FGuid & DefinitionsId) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373773)

<a id="sym-365357"></a>

## INiagaraParameterDefinitionsSubscriber::SubscribeToParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 78 · prototype

```
void INiagaraParameterDefinitionsSubscriber::SubscribeToParameterDefinitions(UNiagaraParameterDefinitionsBase * NewParameterDefinitions,bool bDoNotAssertIfAlreadySubscribed=false)
```

[Разбор связанной реализации](symbols-0374.md#sym-373774)

<a id="sym-365358"></a>

## INiagaraParameterDefinitionsSubscriber::UnsubscribeFromParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 79 · prototype

```
void INiagaraParameterDefinitionsSubscriber::UnsubscribeFromParameterDefinitions(const FGuid & ParameterDefinitionsToRemoveId)
```

[Разбор связанной реализации](symbols-0374.md#sym-373775)

<a id="sym-365359"></a>

## INiagaraParameterDefinitionsSubscriber::SynchronizeWithParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 80 · prototype

```
void INiagaraParameterDefinitionsSubscriber::SynchronizeWithParameterDefinitions(const FSynchronizeWithParameterDefinitionsArgs Args=FSynchronizeWithParameterDefinitionsArgs ())
```

[Разбор связанной реализации](symbols-0374.md#sym-373776)

<a id="sym-365360"></a>

## INiagaraParameterDefinitionsSubscriber::GetOnSubscribedParameterDefinitionsChangedDelegate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 82 · function

```
FOnSubscribedParameterDefinitionsChanged & INiagaraParameterDefinitionsSubscriber::GetOnSubscribedParameterDefinitionsChangedDelegate()
```

Границы Ctags · строки 82–82

```
82 Возвращает OnSubscribedParameterDefinitionsChangedDelegate
```

<a id="sym-365361"></a>

## INiagaraParameterDefinitionsSubscriber::MarkParameterDefinitionSubscriptionsSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraParameterDefinitionsSubscriber.h, строка 89 · prototype

```
void INiagaraParameterDefinitionsSubscriber::MarkParameterDefinitionSubscriptionsSynchronized(TArray<FGuid> SynchronizedParameterDefinitionsIds)
```

[Разбор связанной реализации](symbols-0374.md#sym-373778)

Комментарий исходника

```
Update the cached change Id of specified Synchronized Subscribed Parameter Definition subscriptions so that they are not marked pending sync.
```

<a id="sym-365362"></a>

## FNiagaraPerfBaselineStats::FNiagaraPerfBaselineStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 48 · function

```
FNiagaraPerfBaselineStats::FNiagaraPerfBaselineStats()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-365363"></a>

## FNiagaraPerfBaselineStats::FNiagaraPerfBaselineStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 54 · prototype

```
FNiagaraPerfBaselineStats::FNiagaraPerfBaselineStats(FAccumulatedParticlePerfStats & Stats,bool bSyncRT)
```

[Разбор связанной реализации](symbols-0374.md#sym-373866)

Комментарий исходника

```
Construct from accumulated perf stats. 
@param Stats	Accumulated stats we take values from.
@param bSyncRT	Whether to sync with the RT. If true we flush the RT and can get the current stat values. If false we get the current GT stats but have to just use the RT stats from the last completed frame.
```

<a id="sym-365364"></a>

## FNiagaraPerfBaselineStats::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 56 · function

```
bool FNiagaraPerfBaselineStats::IsValid() const
```

AST · строки 56–56

```
56 Возвращает PerInstanceAvg_GT > 0.0f && PerInstanceAvg_RT > 0.0f && PerInstanceMax_GT > 0.0f && PerInstanceMax_RT > 0.0f
```

<a id="sym-365365"></a>

## FNiagaraPerfBaselineStats::Compare

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 60 · prototype

```
EComparisonResult FNiagaraPerfBaselineStats::Compare(const FNiagaraPerfBaselineStats & Stat,const FNiagaraPerfBaselineStats & Baseline,FNiagaraPerfBaselineStats & OutRatio)
```

[Разбор связанной реализации](symbols-0374.md#sym-373869)

Комментарий исходника

```
Compares a system's performance stats with that of a baseline.
```

<a id="sym-365366"></a>

## FNiagaraPerfBaselineStats::Compare

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 61 · prototype

```
EComparisonResult FNiagaraPerfBaselineStats::Compare(const FNiagaraPerfBaselineStats & Stat,const FNiagaraPerfBaselineStats & Baseline,FNiagaraPerfBaselineStats & OutRatio,EComparisonResult & OutGTAvgResult,EComparisonResult & OutGTMaxResult,EComparisonResult & OutRTAvgResult,EComparisonResult & OutRTMaxResult)
```

[Разбор связанной реализации](symbols-0374.md#sym-373868)

<a id="sym-365367"></a>

## FNiagaraPerfBaselineStats::Compare

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 62 · prototype

```
EComparisonResult FNiagaraPerfBaselineStats::Compare(float Stat,float Baseline,float & OutRatio)
```

[Разбор связанной реализации](symbols-0374.md#sym-373867)

<a id="sym-365368"></a>

## FNiagaraPerfBaselineStats::GetComparisonResultColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 63 · prototype

```
FLinearColor FNiagaraPerfBaselineStats::GetComparisonResultColor(EComparisonResult Result)
```

[Разбор связанной реализации](symbols-0374.md#sym-373870)

<a id="sym-365369"></a>

## FNiagaraPerfBaselineStats::GetComparisonResultText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 64 · prototype

```
FText FNiagaraPerfBaselineStats::GetComparisonResultText(EComparisonResult Result)
```

[Разбор связанной реализации](symbols-0374.md#sym-373871)

<a id="sym-365370"></a>

## UNiagaraBaselineController::OnBeginTest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 80 · prototype

```
void UNiagaraBaselineController::OnBeginTest()
```

Явное объявление · строки 80–80

```
80 Событие UNiagaraBaselineController::OnBeginTest допускает переопределение в Blueprint. Нативная точка реализации — OnBeginTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-365371"></a>

## UNiagaraBaselineController::OnTickTest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 84 · prototype

```
bool UNiagaraBaselineController::OnTickTest()
```

Явное объявление · строки 84–84

```
84 Событие UNiagaraBaselineController::OnTickTest допускает переопределение в Blueprint. Нативная точка реализации — OnTickTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-365372"></a>

## UNiagaraBaselineController::OnEndTest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 88 · prototype

```
void UNiagaraBaselineController::OnEndTest(FNiagaraPerfBaselineStats Stats)
```

Явное объявление · строки 88–88

```
88 Событие UNiagaraBaselineController::OnEndTest допускает переопределение в Blueprint. Нативная точка реализации — OnEndTest_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-365373"></a>

## UNiagaraBaselineController::OnOwnerTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 92 · prototype

```
void UNiagaraBaselineController::OnOwnerTick(float DeltaTime)
```

Явное объявление · строки 92–92

```
92 Событие UNiagaraBaselineController::OnOwnerTick допускает переопределение в Blueprint. Нативная точка реализации — OnOwnerTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-365374"></a>

## UNiagaraBaselineController::GetSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 96 · prototype

```
UNiagaraSystem * UNiagaraBaselineController::GetSystem()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0374.md#sym-373879) · [вариант 2](symbols-0374.md#sym-373916)

Комментарий исходника

```
Returns the System for this baseline. Will synchronously load the system if needed.
```

<a id="sym-365375"></a>

## UNiagaraBaselineController_Basic::OnBeginTest_Implementation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 125 · prototype

```
void UNiagaraBaselineController_Basic::OnBeginTest_Implementation()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0374.md#sym-373880) · [вариант 2](symbols-0374.md#sym-373917)

<a id="sym-365376"></a>

## UNiagaraBaselineController_Basic::OnTickTest_Implementation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 126 · prototype

```
bool UNiagaraBaselineController_Basic::OnTickTest_Implementation()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0374.md#sym-373881) · [вариант 2](symbols-0374.md#sym-373918)

<a id="sym-365377"></a>

## UNiagaraBaselineController_Basic::OnEndTest_Implementation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 127 · prototype

```
void UNiagaraBaselineController_Basic::OnEndTest_Implementation(FNiagaraPerfBaselineStats Stats)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0374.md#sym-373882) · [вариант 2](symbols-0374.md#sym-373919)

<a id="sym-365378"></a>

## UNiagaraBaselineController_Basic::OnOwnerTick_Implementation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 128 · prototype

```
void UNiagaraBaselineController_Basic::OnOwnerTick_Implementation(float DeltaTime)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0374.md#sym-373883) · [вариант 2](symbols-0374.md#sym-373920)

<a id="sym-365379"></a>

## ANiagaraPerfBaselineActor::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 143 · prototype

```
ANiagaraPerfBaselineActor::DECLARE_DELEGATE_OneParam(FFocusOnComponent,UNiagaraComponent *)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FFocusOnComponent,UNiagaraComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365380"></a>

## ANiagaraPerfBaselineActor::BeginPlay

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 155 · prototype

```
void ANiagaraPerfBaselineActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0374.md#sym-373873)

Комментарий исходника

```
AActor Interface
```

<a id="sym-365381"></a>

## ANiagaraPerfBaselineActor::TickActor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 156 · prototype

```
void ANiagaraPerfBaselineActor::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-0374.md#sym-373874)

<a id="sym-365382"></a>

## FNiagaraPerfBaselineStatsListener::FNiagaraPerfBaselineStatsListener

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 170 · prototype

```
FNiagaraPerfBaselineStatsListener::FNiagaraPerfBaselineStatsListener(UNiagaraBaselineController * OwnerBaseline)
```

[Разбор связанной реализации](symbols-0374.md#sym-373884)

<a id="sym-365383"></a>

## FNiagaraPerfBaselineStatsListener::Begin

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 171 · prototype

```
void FNiagaraPerfBaselineStatsListener::Begin()
```

[Разбор связанной реализации](symbols-0374.md#sym-373885)

<a id="sym-365384"></a>

## FNiagaraPerfBaselineStatsListener::End

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 172 · prototype

```
void FNiagaraPerfBaselineStatsListener::End()
```

[Разбор связанной реализации](symbols-0374.md#sym-373886)

<a id="sym-365385"></a>

## FNiagaraPerfBaselineStatsListener::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 173 · prototype

```
bool FNiagaraPerfBaselineStatsListener::Tick()
```

[Разбор связанной реализации](symbols-0374.md#sym-373887)

<a id="sym-365386"></a>

## FNiagaraPerfBaselineStatsListener::TickRT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 174 · prototype

```
void FNiagaraPerfBaselineStatsListener::TickRT()
```

[Разбор связанной реализации](symbols-0374.md#sym-373888)

<a id="sym-365387"></a>

## FNiagaraPerfBaselineStatsListener::NeedsWorldStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 176 · function

```
bool FNiagaraPerfBaselineStatsListener::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-365388"></a>

## FNiagaraPerfBaselineStatsListener::NeedsSystemStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 177 · function

```
bool FNiagaraPerfBaselineStatsListener::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-365389"></a>

## FNiagaraPerfBaselineStatsListener::NeedsComponentStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 178 · function

```
bool FNiagaraPerfBaselineStatsListener::NeedsComponentStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 178–178

```
178 Возвращает false
```

<a id="sym-365390"></a>

## FNiagaraPerfBaselineStatsListener::AllowOrphaned

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 180 · function

```
bool FNiagaraPerfBaselineStatsListener::AllowOrphaned() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-365391"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::FParticlePerfStatsListener_NiagaraBaselineComparisonRender

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 195 · prototype

```
FParticlePerfStatsListener_NiagaraBaselineComparisonRender::FParticlePerfStatsListener_NiagaraBaselineComparisonRender()
```

[Разбор связанной реализации](symbols-0374.md#sym-373899)

<a id="sym-365392"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 196 · prototype

```
bool FParticlePerfStatsListener_NiagaraBaselineComparisonRender::Tick()
```

[Разбор связанной реализации](symbols-0374.md#sym-373900)

<a id="sym-365393"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::TickRT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 197 · prototype

```
void FParticlePerfStatsListener_NiagaraBaselineComparisonRender::TickRT()
```

[Разбор связанной реализации](symbols-0374.md#sym-373901)

<a id="sym-365394"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::NeedsWorldStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 198 · function

```
bool FParticlePerfStatsListener_NiagaraBaselineComparisonRender::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–198

```
198 Возвращает false
```

<a id="sym-365395"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::NeedsSystemStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 199 · function

```
bool FParticlePerfStatsListener_NiagaraBaselineComparisonRender::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–199

```
199 Возвращает true
```

<a id="sym-365396"></a>

## FParticlePerfStatsListener_NiagaraBaselineComparisonRender::RenderStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 201 · prototype

```
int32 FParticlePerfStatsListener_NiagaraBaselineComparisonRender::RenderStats(UWorld * World,class FViewport * Viewport,class FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0374.md#sym-373902)

<a id="sym-365397"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::FParticlePerfStatsListener_NiagaraPerformanceReporter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 217 · prototype

```
FParticlePerfStatsListener_NiagaraPerformanceReporter::FParticlePerfStatsListener_NiagaraPerformanceReporter(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0374.md#sym-373894)

<a id="sym-365398"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 219 · prototype

```
bool FParticlePerfStatsListener_NiagaraPerformanceReporter::Tick()
```

[Разбор связанной реализации](symbols-0374.md#sym-373897)

<a id="sym-365399"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::TickRT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 220 · prototype

```
void FParticlePerfStatsListener_NiagaraPerformanceReporter::TickRT()
```

[Разбор связанной реализации](symbols-0374.md#sym-373898)

<a id="sym-365400"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::NeedsWorldStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 221 · function

```
bool FParticlePerfStatsListener_NiagaraPerformanceReporter::NeedsWorldStats() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–221

```
221 Возвращает false
```

<a id="sym-365401"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::NeedsSystemStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 222 · function

```
bool FParticlePerfStatsListener_NiagaraPerformanceReporter::NeedsSystemStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–222

```
222 Возвращает true
```

<a id="sym-365402"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::HandleTestResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 224 · prototype

```
void FParticlePerfStatsListener_NiagaraPerformanceReporter::HandleTestResults()
```

[Разбор связанной реализации](symbols-0374.md#sym-373895)

<a id="sym-365403"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::ReportToScreen

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 225 · prototype

```
void FParticlePerfStatsListener_NiagaraPerformanceReporter::ReportToScreen()
```

[Разбор связанной реализации](symbols-0374.md#sym-373893)

<a id="sym-365404"></a>

## FParticlePerfStatsListener_NiagaraPerformanceReporter::ReportToLog

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 226 · prototype

```
void FParticlePerfStatsListener_NiagaraPerformanceReporter::ReportToLog()
```

[Разбор связанной реализации](symbols-0374.md#sym-373889)

<a id="sym-365405"></a>

## FNiagaraPerfBaselineHandler::FNiagaraPerfBaselineHandler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 277 · prototype

```
FNiagaraPerfBaselineHandler::FNiagaraPerfBaselineHandler()
```

[Разбор связанной реализации](symbols-0374.md#sym-373904)

<a id="sym-365406"></a>

## FNiagaraPerfBaselineHandler::~FNiagaraPerfBaselineHandler

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 278 · prototype

```
FNiagaraPerfBaselineHandler::~FNiagaraPerfBaselineHandler()
```

[Разбор связанной реализации](symbols-0374.md#sym-373905)

<a id="sym-365407"></a>

## FNiagaraPerfBaselineHandler::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 280 · prototype

```
void FNiagaraPerfBaselineHandler::Tick(UWorld * World,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0374.md#sym-373907)

<a id="sym-365408"></a>

## FNiagaraPerfBaselineHandler::GenerateBaselines

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 282 · prototype

```
void FNiagaraPerfBaselineHandler::GenerateBaselines(TArray<UNiagaraEffectType * > & BaselinesToGenerate)
```

[Разбор связанной реализации](symbols-0374.md#sym-373908)

<a id="sym-365409"></a>

## FNiagaraPerfBaselineHandler::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 284 · prototype

```
void FNiagaraPerfBaselineHandler::OnWorldBeginTearDown(UWorld * World)
```

[Разбор связанной реализации](symbols-0374.md#sym-373906)

<a id="sym-365410"></a>

## FNiagaraPerfBaselineHandler::ToggleStatPerfBaselines

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 287 · prototype

```
bool FNiagaraPerfBaselineHandler::ToggleStatPerfBaselines(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

[Разбор связанной реализации](symbols-0374.md#sym-373909)

<a id="sym-365411"></a>

## FNiagaraPerfBaselineHandler::RenderStatPerfBaselines

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPerfBaseline.h, строка 288 · prototype

```
int32 FNiagaraPerfBaselineHandler::RenderStatPerfBaselines(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-0374.md#sym-373910)

<a id="sym-365412"></a>

## FNiagaraDeviceProfileStateEntry::FNiagaraDeviceProfileStateEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 24 · function

```
FNiagaraDeviceProfileStateEntry::FNiagaraDeviceProfileStateEntry()
```

AST · строки 24–27

```
25 Инициализирует — : QualityLevelMask(0) , SetQualityLevelMask(0)
27 Пустое тело функции.
```

<a id="sym-365413"></a>

## FNiagaraDeviceProfileStateEntry::GetState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 40 · prototype

```
ENiagaraPlatformSelectionState FNiagaraDeviceProfileStateEntry::GetState(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0366.md#sym-365490)

<a id="sym-365414"></a>

## FNiagaraDeviceProfileStateEntry::SetState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 42 · prototype

```
void FNiagaraDeviceProfileStateEntry::SetState(int32 QualityLevel,ENiagaraPlatformSelectionState State)
```

[Разбор связанной реализации](symbols-0366.md#sym-365491)

<a id="sym-365415"></a>

## FNiagaraDeviceProfileStateEntry::AllDefaulted

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 44 · function

```
bool FNiagaraDeviceProfileStateEntry::AllDefaulted() const
```

Результат определяет оператор == для левого операнда SetQualityLevelMask и правого операнда 0.

AST · строки 44–44

```
44 Возвращает SetQualityLevelMask == 0
```

<a id="sym-365416"></a>

## FNiagaraDeviceProfileStateEntry::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 46 · function

```
bool FNiagaraDeviceProfileStateEntry::operator ==(const FNiagaraDeviceProfileStateEntry & Other) const
```

AST · строки 46–49

```
48 Возвращает ProfileName == Other.ProfileName && QualityLevelMask == Other.QualityLevelMask && SetQualityLevelMask == Other.SetQualityLevelMask
```

<a id="sym-365417"></a>

## FNiagaraPlatformSetConflictEntry::FNiagaraPlatformSetConflictEntry

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 68 · function

```
FNiagaraPlatformSetConflictEntry::FNiagaraPlatformSetConflictEntry()
```

AST · строки 68–71

```
69 Инициализирует — : ProfileName(NAME_None) , QualityLevelMask(0)
71 Пустое тело функции.
```

<a id="sym-365418"></a>

## FNiagaraPlatformSetConflictInfo::FNiagaraPlatformSetConflictInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 86 · function

```
FNiagaraPlatformSetConflictInfo::FNiagaraPlatformSetConflictInfo()
```

AST · строки 86–89

```
87 Инициализирует — : SetAIndex(INDEX_NONE) , SetBIndex(INDEX_NONE)
89 Пустое тело функции.
```

<a id="sym-365419"></a>

## FNiagaraCVarValue::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 133 · prototype

```
T FNiagaraCVarValue::Get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-365420"></a>

## FNiagaraCVarValue::SetTyped

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 134 · prototype

```
void FNiagaraCVarValue::SetTyped(const FString & Str)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0366.md#sym-365423) · [вариант 2](symbols-0366.md#sym-365425) · [вариант 3](symbols-0366.md#sym-365427)

<a id="sym-365421"></a>

## FNiagaraCVarValue::Set

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 135 · prototype

```
void FNiagaraCVarValue::Set(const FString & Str,IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0366.md#sym-365428)

<a id="sym-365422"></a>

## FNiagaraCVarValue::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 138 · function

```
bool FNiagaraCVarValue::Get() const
```

Границы Ctags · строки 138–138

```
138 Возвращает Data.bValue
```

<a id="sym-365423"></a>

## FNiagaraCVarValue::SetTyped

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 139 · function

```
void FNiagaraCVarValue::SetTyped(const FString & Str)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

Передаёт управление LexFromString с аргументами Data.bValue, *Str. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 139–139

```
139 Вызывает LexFromString(Data.bValue, *Str)
```

<a id="sym-365424"></a>

## FNiagaraCVarValue::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 141 · function

```
int32 FNiagaraCVarValue::Get() const
```

Границы Ctags · строки 141–141

```
141 Возвращает Data.IntValue
```

<a id="sym-365425"></a>

## FNiagaraCVarValue::SetTyped

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 142 · function

```
void FNiagaraCVarValue::SetTyped(const FString & Str)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

Передаёт управление LexFromString с аргументами Data.IntValue, *Str. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 142–142

```
142 Вызывает LexFromString(Data.IntValue, *Str)
```

<a id="sym-365426"></a>

## FNiagaraCVarValue::Get

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 144 · function

```
float FNiagaraCVarValue::Get() const
```

Границы Ctags · строки 144–144

```
144 Возвращает Data.FloatValue
```

<a id="sym-365427"></a>

## FNiagaraCVarValue::SetTyped

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 145 · function

```
void FNiagaraCVarValue::SetTyped(const FString & Str)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_EDITOR
```

Передаёт управление LexFromString с аргументами Data.FloatValue, *Str. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 145–145

```
145 Вызывает LexFromString(Data.FloatValue, *Str)
```

<a id="sym-365428"></a>

## FNiagaraCVarValue::Set

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 147 · function

```
void FNiagaraCVarValue::Set(const FString & Str,IConsoleVariable * CVar)
```

AST · строки 147–152

```
149 Если (CVar->IsVariableBool())
149   Вызывает SetTyped<bool>(Str)
150 Иначе
150   Если (CVar->IsVariableInt())
150     Вызывает SetTyped<int32>(Str)
151   Иначе
151     Если (CVar->IsVariableFloat())
151       Вызывает SetTyped<float>(Str)
```

<a id="sym-365429"></a>

## FDeviceProfileValueCache::Empty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 164 · prototype

```
void FDeviceProfileValueCache::Empty()
```

[Разбор связанной реализации](symbols-0374.md#sym-373975)

<a id="sym-365430"></a>

## FDeviceProfileValueCache::GetValues

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 166 · prototype

```
const FNiagaraCVarValues & FDeviceProfileValueCache::GetValues(const UDeviceProfile * DeviceProfile,IConsoleVariable * CVar,FName CVarName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373973)

<a id="sym-365431"></a>

## FNiagaraPlatformSetCVarCondition::FNiagaraPlatformSetCVarCondition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 192 · prototype

```
FNiagaraPlatformSetCVarCondition::FNiagaraPlatformSetCVarCondition()
```

[Разбор связанной реализации](symbols-0374.md#sym-373976)

<a id="sym-365432"></a>

## FNiagaraPlatformSetCVarCondition::Evaluate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 195 · prototype

```
bool FNiagaraPlatformSetCVarCondition::Evaluate(const UDeviceProfile * DeviceProfile,int32 QualityLevel,bool bCheckCurrentStateOnly,bool & bOutCanEverPass,bool & bOutCanEverFail) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373983)

Комментарий исходника

```
Return true if this condition is met for the given device profile.
```

<a id="sym-365433"></a>

## FNiagaraPlatformSetCVarCondition::GetCVar

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 198 · prototype

```
IConsoleVariable * FNiagaraPlatformSetCVarCondition::GetCVar() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373977)

Комментарий исходника

```
Returns the CVar for this condition. Can be null if the name give is not a valid CVar or the CVar is removed.
```

<a id="sym-365434"></a>

## FNiagaraPlatformSetCVarCondition::SetCVar

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 200 · prototype

```
void FNiagaraPlatformSetCVarCondition::SetCVar(FName InCVarName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373978)

<a id="sym-365435"></a>

## FNiagaraPlatformSetCVarCondition::Evaluate_Internal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 251 · prototype

```
bool FNiagaraPlatformSetCVarCondition::Evaluate_Internal(const UDeviceProfile * DeviceProfile,int32 QualityLevel,bool bCheckCurrentStateOnly,bool & bOutCanEverPass,bool & bOutCanEverFail) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373982)

<a id="sym-365436"></a>

## FNiagaraPlatformSetCVarCondition::CheckValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 253 · function

```
bool FNiagaraPlatformSetCVarCondition::CheckValue(bool CVarValue) const
```

Результат определяет оператор == для левого операнда CVarValue и правого операнда Value.

AST · строки 253–253

```
253 Возвращает CVarValue == Value
```

<a id="sym-365437"></a>

## FNiagaraPlatformSetCVarCondition::CheckValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 254 · function

```
bool FNiagaraPlatformSetCVarCondition::CheckValue(int32 CVarValue) const
```

AST · строки 254–254

```
254 Возвращает (!bUseMinInt || CVarValue >= MinInt) && (!bUseMaxInt || CVarValue <= MaxInt)
```

<a id="sym-365438"></a>

## FNiagaraPlatformSetCVarCondition::CheckValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 255 · function

```
bool FNiagaraPlatformSetCVarCondition::CheckValue(float CVarValue) const
```

AST · строки 255–255

```
255 Возвращает (!bUseMinFloat || CVarValue >= MinFloat) && (!bUseMaxFloat || CVarValue <= MaxFloat)
```

<a id="sym-365439"></a>

## FNiagaraPlatformSetCVarCondition::GetCVarValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 258 · prototype

```
T FNiagaraPlatformSetCVarCondition::GetCVarValue(IConsoleVariable * CVar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-365440"></a>

## SetGNiagaraDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 265 · prototype

```
void SetGNiagaraDeviceProfile(UDeviceProfile * Profile)
```

[Разбор связанной реализации](symbols-0374.md#sym-373959)

<a id="sym-365441"></a>

## FNiagaraPlatformSetRedirect::FNiagaraPlatformSetRedirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 285 · prototype

```
FNiagaraPlatformSetRedirect::FNiagaraPlatformSetRedirect()
```

[Разбор связанной реализации](symbols-0374.md#sym-373984)

<a id="sym-365442"></a>

## FNiagaraPlatformSet::QualityLevelFromMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 312 · prototype

```
int32 FNiagaraPlatformSet::QualityLevelFromMask(int32 QLMask)
```

[Разбор связанной реализации](symbols-0366.md#sym-365488)

<a id="sym-365443"></a>

## FNiagaraPlatformSet::CreateQualityLevelMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 313 · prototype

```
int32 FNiagaraPlatformSet::CreateQualityLevelMask(int32 QL)
```

[Разбор связанной реализации](symbols-0366.md#sym-365489)

<a id="sym-365444"></a>

## FNiagaraPlatformSet::GetQualityLevelText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 314 · prototype

```
FText FNiagaraPlatformSet::GetQualityLevelText(int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0374.md#sym-373932)

<a id="sym-365445"></a>

## FNiagaraPlatformSet::GetQualityLevelMaskText

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 315 · prototype

```
FText FNiagaraPlatformSet::GetQualityLevelMaskText(int32 QualityLevelMask)
```

[Разбор связанной реализации](symbols-0374.md#sym-373933)

<a id="sym-365446"></a>

## FNiagaraPlatformSet::GetQualityLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 317 · prototype

```
int32 FNiagaraPlatformSet::GetQualityLevel()
```

[Разбор связанной реализации](symbols-0374.md#sym-373927)

<a id="sym-365447"></a>

## FNiagaraPlatformSet::GetMinQualityLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 318 · prototype

```
int32 FNiagaraPlatformSet::GetMinQualityLevel()
```

[Разбор связанной реализации](symbols-0374.md#sym-373928)

<a id="sym-365448"></a>

## FNiagaraPlatformSet::GetMaxQualityLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 319 · prototype

```
int32 FNiagaraPlatformSet::GetMaxQualityLevel()
```

[Разбор связанной реализации](symbols-0374.md#sym-373929)

<a id="sym-365449"></a>

## FNiagaraPlatformSet::GetAvailableQualityLevelMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 320 · prototype

```
int32 FNiagaraPlatformSet::GetAvailableQualityLevelMask()
```

[Разбор связанной реализации](symbols-0374.md#sym-373930)

<a id="sym-365450"></a>

## FNiagaraPlatformSet::GetFullQualityLevelMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 321 · prototype

```
int32 FNiagaraPlatformSet::GetFullQualityLevelMask(int32 NumQualityLevels)
```

[Разбор связанной реализации](symbols-0374.md#sym-373931)

<a id="sym-365451"></a>

## FNiagaraPlatformSet::FNiagaraPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 327 · prototype

```
FNiagaraPlatformSet::FNiagaraPlatformSet(int32 QLMask)
```

[Разбор связанной реализации](symbols-0374.md#sym-373934)

<a id="sym-365452"></a>

## FNiagaraPlatformSet::FNiagaraPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 328 · prototype

```
FNiagaraPlatformSet::FNiagaraPlatformSet()
```

[Разбор связанной реализации](symbols-0374.md#sym-373935)

<a id="sym-365453"></a>

## FNiagaraPlatformSet::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 330 · prototype

```
bool FNiagaraPlatformSet::operator ==(const FNiagaraPlatformSet & Other) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373936)

<a id="sym-365454"></a>

## FNiagaraPlatformSet::IsActive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 333 · prototype

```
bool FNiagaraPlatformSet::IsActive() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373937)

Комментарий исходника

```
Is this set active right now. i.e. enabled for the current device profile and quality level.
```

<a id="sym-365455"></a>

## FNiagaraPlatformSet::IsEnabledForDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 336 · prototype

```
int32 FNiagaraPlatformSet::IsEnabledForDeviceProfile(const UDeviceProfile * DeviceProfile) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373939)

Комментарий исходника

```
Is this platform set enabled for the give device profile.
```

<a id="sym-365456"></a>

## FNiagaraPlatformSet::GetEnabledMaskForDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 339 · prototype

```
int32 FNiagaraPlatformSet::GetEnabledMaskForDeviceProfile(const UDeviceProfile * DeviceProfile) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373938)

Комментарий исходника

```
Is this platform set enabled on any quality level for the passed device profile. Returns the QualityLevelMask for all enabled effects qualities for this profile.
```

<a id="sym-365457"></a>

## FNiagaraPlatformSet::IsEnabledForQualityLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 342 · prototype

```
bool FNiagaraPlatformSet::IsEnabledForQualityLevel(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373940)

Комментарий исходника

```
Is this platform set enabled at this quality level on any device profile.
```

<a id="sym-365458"></a>

## FNiagaraPlatformSet::GetOverridenDeviceProfiles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 345 · prototype

```
void FNiagaraPlatformSet::GetOverridenDeviceProfiles(int32 QualityLevel,TArray<UDeviceProfile * > & OutEnabledProfiles,TArray<UDeviceProfile * > & OutDisabledProfiles) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373941)

Комментарий исходника

```
Fill OutProfiles with all device profiles that have been overridden at the passed QualityLevel.
```

<a id="sym-365459"></a>

## FNiagaraPlatformSet::IsEnabledForPlatform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 348 · prototype

```
bool FNiagaraPlatformSet::IsEnabledForPlatform(const FString & PlatformName) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373956)

Комментарий исходника

```
Returns true if this set is enabled for any profiles on the specified platform.
```

<a id="sym-365460"></a>

## FNiagaraPlatformSet::CanChangeScalabilityAtRuntime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 351 · prototype

```
bool FNiagaraPlatformSet::CanChangeScalabilityAtRuntime()
```

[Разбор связанной реализации](symbols-0374.md#sym-373943)

Комментарий исходника

```
Returns true if the current platform can modify it's Niagara scalability settings at runtime.
```

<a id="sym-365461"></a>

## FNiagaraPlatformSet::InvalidateCachedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 354 · prototype

```
void FNiagaraPlatformSet::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-0374.md#sym-373955)

Комментарий исходника

```
Will force all platform sets to regenerate their cached data next time they are used.
```

<a id="sym-365462"></a>

## FNiagaraPlatformSet::GetActiveQualityMaskForDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 357 · prototype

```
int32 FNiagaraPlatformSet::GetActiveQualityMaskForDeviceProfile(const UDeviceProfile * Profile)
```

[Разбор связанной реализации](symbols-0374.md#sym-373944)

Комментарий исходника

```
Returns the currenlty(or default) active quality mask for a profile.
```

<a id="sym-365463"></a>

## FNiagaraPlatformSet::GetAvailableQualityMaskForDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 360 · prototype

```
int32 FNiagaraPlatformSet::GetAvailableQualityMaskForDeviceProfile(const UDeviceProfile * Profile)
```

[Разбор связанной реализации](symbols-0374.md#sym-373945)

Комментарий исходника

```
Returns the mask of all available quality levels for a device profile.
```

<a id="sym-365464"></a>

## FNiagaraPlatformSet::ShouldPruneEmittersOnCook

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 363 · prototype

```
bool FNiagaraPlatformSet::ShouldPruneEmittersOnCook(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373957)

Комментарий исходника

```
Returns true if the passed platform should prune emitters on cook.
```

<a id="sym-365465"></a>

## FNiagaraPlatformSet::CanChangeScalabilityAtRuntime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 366 · prototype

```
bool FNiagaraPlatformSet::CanChangeScalabilityAtRuntime(const UDeviceProfile * DeviceProfile)
```

[Разбор связанной реализации](symbols-0374.md#sym-373958)

Комментарий исходника

```
Returns true if the passed platform can modify it's niagara scalability settings at runtime.
```

<a id="sym-365466"></a>

## FNiagaraPlatformSet::IsEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 368 · prototype

```
FNiagaraPlatformSetEnabledState FNiagaraPlatformSet::IsEnabled(const UDeviceProfile * Profile,int32 QualityLevel,bool bCheckCurrentStateOnly,FNiagaraPlatformSetEnabledStateDetails * OutDetails=nullptr) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373946)

<a id="sym-365467"></a>

## FNiagaraPlatformSet::CanConsiderDeviceProfile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 370 · prototype

```
bool FNiagaraPlatformSet::CanConsiderDeviceProfile(const UDeviceProfile * Profile) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373954)

<a id="sym-365468"></a>

## FNiagaraPlatformSet::ApplyRedirects

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 372 · prototype

```
bool FNiagaraPlatformSet::ApplyRedirects()
```

[Разбор связанной реализации](symbols-0374.md#sym-373948)

<a id="sym-365469"></a>

## FNiagaraPlatformSet::RefreshScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 374 · prototype

```
void FNiagaraPlatformSet::RefreshScalability()
```

[Разбор связанной реализации](symbols-0374.md#sym-373952)

<a id="sym-365470"></a>

## FNiagaraPlatformSet::OnCVarChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 375 · prototype

```
void FNiagaraPlatformSet::OnCVarChanged(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373949)

<a id="sym-365471"></a>

## FNiagaraPlatformSet::OnCVarUnregistered

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 376 · prototype

```
void FNiagaraPlatformSet::OnCVarUnregistered(IConsoleVariable * CVar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373950)

<a id="sym-365472"></a>

## FNiagaraPlatformSet::GetCVar

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 377 · prototype

```
IConsoleVariable * FNiagaraPlatformSet::GetCVar(FName CVarName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373951)

<a id="sym-365473"></a>

## FNiagaraPlatformSet::IsEffectQualityEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 388 · prototype

```
bool FNiagaraPlatformSet::IsEffectQualityEnabled(int32 EffectQuality) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373960)

Комментарий исходника

```
Direct state accessors for the UI.
```

<a id="sym-365474"></a>

## FNiagaraPlatformSet::SetEnabledForEffectQuality

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 389 · prototype

```
void FNiagaraPlatformSet::SetEnabledForEffectQuality(int32 EffectQuality,bool bEnabled)
```

[Разбор связанной реализации](symbols-0374.md#sym-373961)

<a id="sym-365475"></a>

## FNiagaraPlatformSet::SetDeviceProfileState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 390 · prototype

```
void FNiagaraPlatformSet::SetDeviceProfileState(UDeviceProfile * Profile,int32 QualityLevel,ENiagaraPlatformSelectionState NewState)
```

[Разбор связанной реализации](symbols-0374.md#sym-373962)

<a id="sym-365476"></a>

## FNiagaraPlatformSet::GetDeviceProfileState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 391 · prototype

```
ENiagaraPlatformSelectionState FNiagaraPlatformSet::GetDeviceProfileState(UDeviceProfile * Profile,int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373964)

<a id="sym-365477"></a>

## FNiagaraPlatformSet::OnChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 394 · prototype

```
void FNiagaraPlatformSet::OnChanged()
```

[Разбор связанной реализации](symbols-0374.md#sym-373966)

Комментарий исходника

```
Invalidates any cached data on this platform set when something has changed.
```

<a id="sym-365478"></a>

## FNiagaraPlatformSet::GatherConflicts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 397 · prototype

```
bool FNiagaraPlatformSet::GatherConflicts(TConstArrayView<const FNiagaraPlatformSet * > PlatformSets,TArray<FNiagaraPlatformSetConflictInfo> & OutConflicts)
```

[Разбор связанной реализации](symbols-0374.md#sym-373967)

Комментарий исходника

```
Inspects the passed sets and generates an array of all conflicts between these sets. Used to keep arrays of platform sets orthogonal.
```

<a id="sym-365479"></a>

## FNiagaraPlatformSet::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 399 · prototype

```
FNiagaraPlatformSet::DECLARE_DELEGATE_RetVal(int32,FOnOverrideQualityLevel)
```

Явное объявление · строки 399–399

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnOverrideQualityLevel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-365480"></a>

## FNiagaraPlatformSet::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 401 · prototype

```
FNiagaraPlatformSet::DECLARE_DELEGATE_RetVal(TOptional<TObjectPtr<UDeviceProfile>>,FOnOverrideActiveDeviceProfile)
```

Явное объявление · строки 401–401

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<TObjectPtr<UDeviceProfile>>,FOnOverrideActiveDeviceProfile). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-365481"></a>

## FNiagaraPlatformSet::FPlatformIniSettings::FPlatformIniSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 421 · prototype

```
FNiagaraPlatformSet::FPlatformIniSettings::FPlatformIniSettings()
```

[Разбор связанной реализации](symbols-0374.md#sym-373971)

<a id="sym-365482"></a>

## FNiagaraPlatformSet::FPlatformIniSettings::FPlatformIniSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 422 · prototype

```
FNiagaraPlatformSet::FPlatformIniSettings::FPlatformIniSettings(int32 InbCanChangeScalabilitySettingsAtRuntime,int32 InbPruneEmittersOnCook,int32 InEffectsQuality,int32 InMinQualityLevel,int32 InMaxQualityLevel)
```

[Разбор связанной реализации](symbols-0374.md#sym-373972)

<a id="sym-365483"></a>

## FNiagaraPlatformSet::GetPlatformIniSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 432 · prototype

```
FPlatformIniSettings & FNiagaraPlatformSet::GetPlatformIniSettings(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373968)

<a id="sym-365484"></a>

## FNiagaraPlatformSet::GetEffectQualityMaskForPlatform

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 434 · prototype

```
int32 FNiagaraPlatformSet::GetEffectQualityMaskForPlatform(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0374.md#sym-373970)

<a id="sym-365485"></a>

## FNiagaraPlatformSet::GetLastDirtiedFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 437 · function

```
uint32 FNiagaraPlatformSet::GetLastDirtiedFrame()
```

AST · строки 437–437

```
437 Возвращает LastDirtiedFrame
```

<a id="sym-365486"></a>

## FNiagaraPlatformSet::SetNiagaraQualityLevelOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 439 · prototype

```
void FNiagaraPlatformSet::SetNiagaraQualityLevelOverride(int32 Override)
```

[Разбор связанной реализации](symbols-0374.md#sym-373922)

<a id="sym-365487"></a>

## FNiagaraPlatformSet::ClearNiagaraQualityLevelOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 440 · prototype

```
void FNiagaraPlatformSet::ClearNiagaraQualityLevelOverride()
```

[Разбор связанной реализации](symbols-0374.md#sym-373923)

<a id="sym-365488"></a>

## FNiagaraPlatformSet::QualityLevelFromMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 484 · function

```
int32 FNiagaraPlatformSet::QualityLevelFromMask(int32 QLMask)
```

AST · строки 484–499

```
487 Объявляет — int32 QualityLevel = 0;
488 Цикл с условием — while (QLMask != 0)
490   Если (QLMask & 0x1)
492     Возвращает QualityLevel
494   Операция — ++QualityLevel
495   Обновляет QLMask операцией >>= с 1
498 Возвращает INDEX_NONE
```

<a id="sym-365489"></a>

## FNiagaraPlatformSet::CreateQualityLevelMask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 501 · function

```
int32 FNiagaraPlatformSet::CreateQualityLevelMask(int32 QL)
```

AST · строки 501–504

```
503 Возвращает QL == INDEX_NONE ? INDEX_NONE : (1 << QL)
```

<a id="sym-365490"></a>

## FNiagaraDeviceProfileStateEntry::GetState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 507 · function

```
ENiagaraPlatformSelectionState FNiagaraDeviceProfileStateEntry::GetState(int32 QualityLevel) const
```

AST · строки 507–511

```
509 Объявляет — int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
510 Возвращает (QLMask & SetQualityLevelMask) == 0 ? ENiagaraPlatformSelectionState::Default : ((QLMask & QualityLevelMask) != 0 ? ENiagaraPlatformSelectionState::Enabled : ENiagaraPlatformSelectionState::Disabled)
```

<a id="sym-365491"></a>

## FNiagaraDeviceProfileStateEntry::SetState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraPlatformSet.h, строка 513 · function

```
void FNiagaraDeviceProfileStateEntry::SetState(int32 QualityLevel,ENiagaraPlatformSelectionState State)
```

AST · строки 513–531

```
515 Объявляет — int32 QLMask = FNiagaraPlatformSet::CreateQualityLevelMask(QualityLevel);
516 Если (State == ENiagaraPlatformSelectionState::Default)
518   Обновляет SetQualityLevelMask операцией &= с ~QLMask
519   Обновляет QualityLevelMask операцией &= с ~QLMask
521 Иначе
521   Если (State == ENiagaraPlatformSelectionState::Enabled)
523     Обновляет SetQualityLevelMask операцией |= с QLMask
524     Обновляет QualityLevelMask операцией |= с QLMask
526   Иначе
528     Обновляет SetQualityLevelMask операцией |= с QLMask
529     Обновляет QualityLevelMask операцией &= с ~QLMask
```

<a id="sym-365492"></a>

## UNiagaraScratchPadContainer::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 19 · prototype

```
void UNiagaraScratchPadContainer::PostLoad()
```

[Разбор связанной реализации](symbols-0375.md#sym-374454)

<a id="sym-365493"></a>

## UNiagaraScratchPadContainer::CheckConsistency

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 20 · prototype

```
void UNiagaraScratchPadContainer::CheckConsistency()
```

[Разбор связанной реализации](symbols-0375.md#sym-374455)

<a id="sym-365494"></a>

## UNiagaraScratchPadContainer::SetScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 21 · prototype

```
void UNiagaraScratchPadContainer::SetScripts(const TArray<TObjectPtr<UNiagaraScript>> & InScripts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374456)

<a id="sym-365495"></a>

## UNiagaraScratchPadContainer::AppendScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 22 · prototype

```
void UNiagaraScratchPadContainer::AppendScripts(const TArray<TObjectPtr<UNiagaraScript>> & InScripts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374457)

<a id="sym-365496"></a>

## UNiagaraScratchPadContainer::AppendScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 23 · prototype

```
void UNiagaraScratchPadContainer::AppendScripts(TObjectPtr<UNiagaraScratchPadContainer> InScripts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374458)

<a id="sym-365497"></a>

## UNiagaraScratchPadContainer::FindIndexForScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 27 · prototype

```
int32 UNiagaraScratchPadContainer::FindIndexForScript(UNiagaraScript * InScript) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374459)

Комментарий исходника

```
The scripts get added in specific ordering through inheritance. These accessors just allow us to deal with checks
for known scripts
```

<a id="sym-365498"></a>

## UNiagaraScratchPadContainer::FindScriptAtIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScratchPadContainer.h, строка 28 · prototype

```
UNiagaraScript * UNiagaraScratchPadContainer::FindScriptAtIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374460)

<a id="sym-365499"></a>

## FNiagaraModuleDependency::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 125 · prototype

```
FNiagaraModuleDependency::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365500"></a>

## FNiagaraModuleDependency::FNiagaraModuleDependency

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 155 · function

```
FNiagaraModuleDependency::FNiagaraModuleDependency()
```

AST · строки 155–163

```
157 Записывает в Type значение ENiagaraModuleDependencyType::PreDependency
158 Записывает в ScriptConstraint значение ENiagaraModuleDependencyScriptConstraint::SameScript
159 Записывает в OnlyEvaluateInScriptUsage значение 1 << static_cast<int32>(ENiagaraModuleDependencyUsage::Spawn) | 1 << static_cast<int32>(ENiagaraModuleDependencyUsage::Update) | 1 << static_cast<int32>(ENiagaraModuleDependencyUsage::Event) | 1 << static_cast<int32>(ENiagaraModuleDependencyUsage::SimulationStage)
```

<a id="sym-365501"></a>

## FNiagaraModuleDependency::HasValidVersionDependency

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 166 · prototype

```
bool FNiagaraModuleDependency::HasValidVersionDependency() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374541)

<a id="sym-365502"></a>

## FNiagaraModuleDependency::IsVersionAllowed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 167 · prototype

```
bool FNiagaraModuleDependency::IsVersionAllowed(const FNiagaraAssetVersion & Version) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374542)

<a id="sym-365503"></a>

## FNiagaraModuleDependency::CheckVersionCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 169 · prototype

```
void FNiagaraModuleDependency::CheckVersionCache() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374543)

<a id="sym-365504"></a>

## FNiagaraCompilerTag::FNiagaraCompilerTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 190 · function

```
FNiagaraCompilerTag::FNiagaraCompilerTag()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-365505"></a>

## FNiagaraCompilerTag::FNiagaraCompilerTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 191 · function

```
FNiagaraCompilerTag::FNiagaraCompilerTag(const FNiagaraVariable & InVariable,const FString & InStringValue)
```

AST · строки 191–191

```
191 Инициализирует — : Variable(InVariable), StringValue(InStringValue)
191 Пустое тело функции.
```

<a id="sym-365506"></a>

## FNiagaraCompilerTag::FindTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 198 · prototype

```
FNiagaraCompilerTag * FNiagaraCompilerTag::FindTag(TArray<FNiagaraCompilerTag> & InTags,const FNiagaraVariableBase & InSearchVar)
```

[Разбор связанной реализации](symbols-0375.md#sym-374544)

<a id="sym-365507"></a>

## FNiagaraCompilerTag::FindTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 199 · prototype

```
const FNiagaraCompilerTag * FNiagaraCompilerTag::FindTag(const TArray<FNiagaraCompilerTag> & InTags,const FNiagaraVariableBase & InSearchVar)
```

[Разбор связанной реализации](symbols-0375.md#sym-374545)

<a id="sym-365508"></a>

## FNiagaraScriptDebuggerInfo::FNiagaraScriptDebuggerInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 206 · prototype

```
FNiagaraScriptDebuggerInfo::FNiagaraScriptDebuggerInfo()
```

[Разбор связанной реализации](symbols-0375.md#sym-374465)

<a id="sym-365509"></a>

## FNiagaraScriptDebuggerInfo::FNiagaraScriptDebuggerInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 207 · prototype

```
FNiagaraScriptDebuggerInfo::FNiagaraScriptDebuggerInfo(FName InName,ENiagaraScriptUsage InUsage,const FGuid & InUsageId)
```

[Разбор связанной реализации](symbols-0375.md#sym-374466)

<a id="sym-365510"></a>

## FNiagaraScriptHashCollector::FNiagaraScriptHashCollector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 229 · prototype

```
FNiagaraScriptHashCollector::FNiagaraScriptHashCollector(bool bCollectHashSources)
```

[Разбор связанной реализации](symbols-0375.md#sym-374467)

<a id="sym-365511"></a>

## FNiagaraScriptHashCollector::AddHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 231 · prototype

```
void FNiagaraScriptHashCollector::AddHash(const FNiagaraCompileHash & CompileHash,FStringView CompileHashSource)
```

[Разбор связанной реализации](symbols-0375.md#sym-374468)

<a id="sym-365512"></a>

## FNiagaraScriptHashCollector::BuildCompileHashSourceString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 232 · prototype

```
FString FNiagaraScriptHashCollector::BuildCompileHashSourceString(const FNiagaraCompileHash & CompileHash) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374469)

<a id="sym-365513"></a>

## FNiagaraVMExecutableDataId::GetAdditionalVariableStrings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 271 · prototype

```
TArray<FString> FNiagaraVMExecutableDataId::GetAdditionalVariableStrings() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374517)

<a id="sym-365514"></a>

## FNiagaraVMExecutableDataId::FNiagaraVMExecutableDataId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 302 · function

```
FNiagaraVMExecutableDataId::FNiagaraVMExecutableDataId()
```

AST · строки 302–311

```
303 Инициализирует — : CompilerVersionID() , InterpolatedSpawnMode(ENiagaraInterpolatedSpawnMode::NoInterpolation) #if WITH_EDITORONLY_DATA , ScriptUsageType(ENiagaraScriptUsage::Function) , bDisableDebugSwitches(false) , bRequiresPersistentIDs(false) , bUsesRapidIterationParams(true)
311 Пустое тело функции.
```

<a id="sym-365515"></a>

## FNiagaraVMExecutableDataId::~FNiagaraVMExecutableDataId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 314 · prototype

```
FNiagaraVMExecutableDataId::~FNiagaraVMExecutableDataId()
```

Явное объявление · строки 314–314

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365516"></a>

## FNiagaraVMExecutableDataId::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 316 · prototype

```
bool FNiagaraVMExecutableDataId::IsValid() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374515)

<a id="sym-365517"></a>

## FNiagaraVMExecutableDataId::Invalidate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 317 · prototype

```
void FNiagaraVMExecutableDataId::Invalidate()
```

[Разбор связанной реализации](symbols-0375.md#sym-374516)

<a id="sym-365518"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 319 · function

```
uint32 GetTypeHash(const FNiagaraVMExecutableDataId & Ref)
```

Возвращает результат Ref.BaseScriptCompileHash.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Ref.BaseScriptCompileHash.GetTypeHash()
```

<a id="sym-365519"></a>

## FNiagaraVMExecutableDataId::GetSizeBytes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 324 · function

```
SIZE_T FNiagaraVMExecutableDataId::GetSizeBytes() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает sizeof(*this)
```

<a id="sym-365520"></a>

## FNiagaraVMExecutableDataId::HasInterpolatedParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 329 · prototype

```
bool FNiagaraVMExecutableDataId::HasInterpolatedParameters() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374518)

<a id="sym-365521"></a>

## FNiagaraVMExecutableDataId::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 341 · prototype

```
bool FNiagaraVMExecutableDataId::operator ==(const FNiagaraVMExecutableDataId & ReferenceSet) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374519)

Комментарий исходника

```
Tests this set against another for equality, disregarding override settings.

@param ReferenceSet	The set to compare against
@return				true if the sets are equal
```

<a id="sym-365522"></a>

## FNiagaraVMExecutableDataId::operator !=

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 343 · function

```
bool FNiagaraVMExecutableDataId::operator !=(const FNiagaraVMExecutableDataId & ReferenceSet) const
```

AST · строки 343–346

```
345 Возвращает !(*this == ReferenceSet)
```

<a id="sym-365523"></a>

## FNiagaraVMExecutableDataId::AppendKeyString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 350 · prototype

```
void FNiagaraVMExecutableDataId::AppendKeyString(FString & KeyString,const FString & Delimiter=TEXT ("_"),bool bAppendObjectForDebugging=false,const FNiagaraScriptHashCollector * HashCollector=nullptr) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374520)

Комментарий исходника

```
Appends string representations of this Id to a key string.
```

<a id="sym-365524"></a>

## FNiagaraVMExecutableByteCode::HasByteCode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 366 · prototype

```
bool FNiagaraVMExecutableByteCode::HasByteCode() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374474)

<a id="sym-365525"></a>

## FNiagaraVMExecutableByteCode::IsCompressed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 367 · prototype

```
bool FNiagaraVMExecutableByteCode::IsCompressed() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374475)

<a id="sym-365526"></a>

## FNiagaraVMExecutableByteCode::Compress

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 368 · prototype

```
bool FNiagaraVMExecutableByteCode::Compress()
```

[Разбор связанной реализации](symbols-0375.md#sym-374476)

<a id="sym-365527"></a>

## FNiagaraVMExecutableByteCode::Uncompress

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 369 · prototype

```
bool FNiagaraVMExecutableByteCode::Uncompress()
```

[Разбор связанной реализации](symbols-0375.md#sym-374477)

<a id="sym-365528"></a>

## FNiagaraVMExecutableByteCode::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 371 · prototype

```
void FNiagaraVMExecutableByteCode::Reset()
```

[Разбор связанной реализации](symbols-0375.md#sym-374478)

<a id="sym-365529"></a>

## FNiagaraVMExecutableByteCode::SetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 373 · prototype

```
void FNiagaraVMExecutableByteCode::SetData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374472)

<a id="sym-365530"></a>

## FNiagaraVMExecutableByteCode::SetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 374 · prototype

```
void FNiagaraVMExecutableByteCode::SetData(TArray<uint8> && InData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374473)

<a id="sym-365531"></a>

## FNiagaraVMExecutableByteCode::GetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 376 · function

```
const TArray<uint8> & FNiagaraVMExecutableByteCode::GetData() const
```

Границы Ctags · строки 376–376

```
376 Возвращает Data
```

<a id="sym-365532"></a>

## FNiagaraVMExecutableByteCode::GetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 377 · function

```
TArray<uint8> & FNiagaraVMExecutableByteCode::GetData()
```

Границы Ctags · строки 377–377

```
377 Возвращает Data
```

<a id="sym-365533"></a>

## FNiagaraVMExecutableByteCode::GetDataPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 378 · function

```
const uint8 * FNiagaraVMExecutableByteCode::GetDataPtr() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает Data.GetData()
```

<a id="sym-365534"></a>

## FNiagaraVMExecutableByteCode::GetLength

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 379 · function

```
int32 FNiagaraVMExecutableByteCode::GetLength() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает Data.Num()
```

<a id="sym-365535"></a>

## FNiagaraVMExecutableByteCode::Reserve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 381 · function

```
void FNiagaraVMExecutableByteCode::Reserve(int32 Number)
```

Передаёт управление Data.Reserve с аргументами Number. Сам вызов записан как отдельная инструкция.

AST · строки 381–381

```
381 Вызывает Data.Reserve(Number)
```

<a id="sym-365536"></a>

## FNiagaraVMExecutableByteCode::Shrink

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 382 · function

```
void FNiagaraVMExecutableByteCode::Shrink()
```

Передаёт управление Data.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–382

```
382 Вызывает Data.Shrink()
```

<a id="sym-365537"></a>

## FNiagaraVMExecutableByteCode::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 385 · prototype

```
bool FNiagaraVMExecutableByteCode::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0375.md#sym-374471)

Комментарий исходника

```
Used to upgrade a serialized property to our own struct
```

<a id="sym-365538"></a>

## FNiagaraVMExecutableData::FNiagaraVMExecutableData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 403 · prototype

```
FNiagaraVMExecutableData::FNiagaraVMExecutableData()
```

[Разбор связанной реализации](symbols-0375.md#sym-374479)

<a id="sym-365539"></a>

## FNiagaraVMExecutableData::SerializeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 550 · prototype

```
void FNiagaraVMExecutableData::SerializeData(FArchive & Ar,bool bDDCData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374482)

<a id="sym-365540"></a>

## FNiagaraVMExecutableData::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 552 · prototype

```
bool FNiagaraVMExecutableData::IsValid() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374480)

<a id="sym-365541"></a>

## FNiagaraVMExecutableData::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 554 · prototype

```
void FNiagaraVMExecutableData::Reset()
```

[Разбор связанной реализации](symbols-0375.md#sym-374481)

<a id="sym-365542"></a>

## FNiagaraVMExecutableData::BakeScriptLiterals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 557 · prototype

```
void FNiagaraVMExecutableData::BakeScriptLiterals(TArray<uint8> & OutLiterals) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374483)

<a id="sym-365543"></a>

## FNiagaraVMExecutableData::HasByteCode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 560 · prototype

```
bool FNiagaraVMExecutableData::HasByteCode() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374485)

<a id="sym-365544"></a>

## FNiagaraGraphCachedDataBase::~FNiagaraGraphCachedDataBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 565 · prototype

```
FNiagaraGraphCachedDataBase::~FNiagaraGraphCachedDataBase()
```

Явное объявление · строки 565–565

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365545"></a>

## FNiagaraGraphCachedDataBase::GetStaticVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 566 · function

```
void FNiagaraGraphCachedDataBase::GetStaticVariables(TArray<FNiagaraVariable> & OutVars)
```

AST · строки 566–566

```
566 Пустое тело функции.
```

<a id="sym-365546"></a>

## FNiagaraGraphCachedDataBase::IsValidForSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 568 · function

```
bool FNiagaraGraphCachedDataBase::IsValidForSystem(const UNiagaraSystem * InSystem) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 568–568

```
568 Возвращает false
```

<a id="sym-365547"></a>

## FNiagaraGraphCachedDataBase::SetSourceSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 569 · function

```
void FNiagaraGraphCachedDataBase::SetSourceSystem(const UNiagaraSystem * InSystem)
```

Границы Ctags · строки 569–569

```
569 Пустое тело функции.
```

<a id="sym-365548"></a>

## FNiagaraGraphCachedDataBase::IsValidForEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 571 · function

```
bool FNiagaraGraphCachedDataBase::IsValidForEmitter(const FVersionedNiagaraEmitterData * InEmitterData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 571–571

```
571 Возвращает false
```

<a id="sym-365549"></a>

## FNiagaraGraphCachedDataBase::SetSourceEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 572 · function

```
void FNiagaraGraphCachedDataBase::SetSourceEmitter(const FVersionedNiagaraEmitterData * InEmitterData)
```

Границы Ctags · строки 572–572

```
572 Пустое тело функции.
```

<a id="sym-365550"></a>

## FNiagaraInlineDynamicInputFormatToken::FNiagaraInlineDynamicInputFormatToken

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 595 · function

```
FNiagaraInlineDynamicInputFormatToken::FNiagaraInlineDynamicInputFormatToken()
```

AST · строки 595–598

```
596 Инициализирует — : Usage(ENiagaraInlineDynamicInputFormatTokenUsage::Decorator)
597 Пустое тело функции.
```

<a id="sym-365551"></a>

## FNiagaraInlineDynamicInputFormatToken::FNiagaraInlineDynamicInputFormatToken

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 600 · function

```
FNiagaraInlineDynamicInputFormatToken::FNiagaraInlineDynamicInputFormatToken(ENiagaraInlineDynamicInputFormatTokenUsage InUsage,const FString & InValue)
```

AST · строки 600–604

```
601 Инициализирует — : Usage(InUsage) , Value(InValue)
603 Пустое тело функции.
```

<a id="sym-365552"></a>

## FVersionedNiagaraScriptData::FVersionedNiagaraScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 625 · prototype

```
FVersionedNiagaraScriptData::FVersionedNiagaraScriptData()
```

[Разбор связанной реализации](symbols-0375.md#sym-374484)

<a id="sym-365553"></a>

## FVersionedNiagaraScriptData::GetSupportedUsageContexts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 764 · prototype

```
TArray<ENiagaraScriptUsage> FVersionedNiagaraScriptData::GetSupportedUsageContexts() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374632)

<a id="sym-365554"></a>

## FVersionedNiagaraScriptData::GetSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 766 · function

```
class:UNiagaraScriptSourceBase * FVersionedNiagaraScriptData::GetSource()
```

AST · строки 766–766

```
766 Возвращает Source
```

<a id="sym-365555"></a>

## UNiagaraScript::UNiagaraScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 791 · prototype

```
UNiagaraScript::UNiagaraScript()
```

[Разбор связанной реализации](symbols-0375.md#sym-374486)

<a id="sym-365556"></a>

## UNiagaraScript::IsVersioningEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 795 · function

```
bool UNiagaraScript::IsVersioningEnabled() const
```

AST · строки 795–795

```
795 Возвращает bVersioningEnabled
```

<a id="sym-365557"></a>

## UNiagaraScript::GetLatestScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 798 · prototype

```
FVersionedNiagaraScriptData * UNiagaraScript::GetLatestScriptData()
```

[Разбор связанной реализации](symbols-0375.md#sym-374487)

Комментарий исходника

```
Returns the script data for latest exposed version.
```

<a id="sym-365558"></a>

## UNiagaraScript::GetLatestScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 799 · prototype

```
const FVersionedNiagaraScriptData * UNiagaraScript::GetLatestScriptData() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374488)

<a id="sym-365559"></a>

## UNiagaraScript::GetScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 802 · prototype

```
FVersionedNiagaraScriptData * UNiagaraScript::GetScriptData(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374489)

Комментарий исходника

```
Returns the script data for a specific version or nullptr if no such version is found. For the null-Guid it returns the exposed version.
```

<a id="sym-365560"></a>

## UNiagaraScript::GetScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 803 · prototype

```
const FVersionedNiagaraScriptData * UNiagaraScript::GetScriptData(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374490)

<a id="sym-365561"></a>

## UNiagaraScript::GetAllAvailableVersions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 806 · prototype

```
TArray<FNiagaraAssetVersion> UNiagaraScript::GetAllAvailableVersions() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374491)

Комментарий исходника

```
Returns all available versions for this script.
```

<a id="sym-365562"></a>

## UNiagaraScript::GetExposedVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 809 · prototype

```
FNiagaraAssetVersion UNiagaraScript::GetExposedVersion() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374492)

Комментарий исходника

```
Returns the version of the exposed version data (i.e. the version used when adding a module to the stack)
```

<a id="sym-365563"></a>

## UNiagaraScript::FindVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 812 · prototype

```
FNiagaraAssetVersion const * UNiagaraScript::FindVersionData(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374493)

Комментарий исходника

```
Returns the version data for the given guid, if it exists. Otherwise returns nullptr.
```

<a id="sym-365564"></a>

## UNiagaraScript::AddNewVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 815 · prototype

```
FGuid UNiagaraScript::AddNewVersion(int32 MajorVersion,int32 MinorVersion)
```

[Разбор связанной реализации](symbols-0375.md#sym-374494)

Комментарий исходника

```
Creates a new data entry for the given version number. The version must be > 1.0 and must not collide with an already existing version. The data will be a copy of the previous minor version.
```

<a id="sym-365565"></a>

## UNiagaraScript::DeleteVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 818 · prototype

```
void UNiagaraScript::DeleteVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374496)

Комментарий исходника

```
Deletes the version data for an existing version. The exposed version cannot be deleted and will result in an error. Does nothing if the guid does not exist in the script's version data.
```

<a id="sym-365566"></a>

## UNiagaraScript::ExposeVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 821 · prototype

```
void UNiagaraScript::ExposeVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374497)

Комментарий исходника

```
Changes the exposed version. Does nothing if the guid does not exist in the script's version data.
```

<a id="sym-365567"></a>

## UNiagaraScript::EnableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 824 · prototype

```
void UNiagaraScript::EnableVersioning()
```

[Разбор связанной реализации](symbols-0375.md#sym-374499)

Комментарий исходника

```
Enables versioning for this script asset.
```

<a id="sym-365568"></a>

## UNiagaraScript::DisableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 827 · prototype

```
void UNiagaraScript::DisableVersioning(const FGuid & VersionGuidToUse)
```

[Разбор связанной реализации](symbols-0375.md#sym-374500)

Комментарий исходника

```
Disables versioning and keeps only the data from the given version guid. Note that this breaks ALL references from existing assets and should only be used when creating a copy of a script, as the effect is very destructive.
```

<a id="sym-365569"></a>

## UNiagaraScript::GetVersionDataAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 829 · prototype

```
TSharedPtr<FNiagaraVersionDataAccessor> UNiagaraScript::GetVersionDataAccessor(const FGuid & Version)
```

[Разбор связанной реализации](symbols-0375.md#sym-374511)

<a id="sym-365570"></a>

## UNiagaraScript::CheckVersionDataAvailable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 832 · prototype

```
void UNiagaraScript::CheckVersionDataAvailable()
```

[Разбор связанной реализации](symbols-0375.md#sym-374512)

Комментарий исходника

```
Makes sure that the default version data is available and fixes old script assets.
```

<a id="sym-365571"></a>

## UNiagaraScript::CreateCompilationCopy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 835 · prototype

```
UNiagaraScript * UNiagaraScript::CreateCompilationCopy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374513)

Комментарий исходника

```
Creates a shallow transient copy of this script for compilation purposes.
```

<a id="sym-365572"></a>

## UNiagaraScript::GetOuterEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 843 · prototype

```
FVersionedNiagaraEmitter UNiagaraScript::GetOuterEmitter() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374514)

Комментарий исходника

```
Workaround for emitter versioning because we used a lot of Script->GetOuter() previously.
```

<a id="sym-365573"></a>

## UNiagaraScript::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 850 · prototype

```
UNiagaraScript::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnScriptCompiled,UNiagaraScript *,const FGuid &)
```

Явное объявление · строки 850–850

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptCompiled,UNiagaraScript *,const FGuid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-365574"></a>

## UNiagaraScript::ComputeVMCompilationId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 975 · prototype

```
void UNiagaraScript::ComputeVMCompilationId(FNiagaraVMExecutableDataId & Id,const FGuid & VersionGuid,FNiagaraScriptHashCollector * HashCollector=nullptr) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374527)

<a id="sym-365575"></a>

## UNiagaraScript::GetComputedVMCompilationId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 978 · function

```
const FNiagaraVMExecutableDataId & UNiagaraScript::GetComputedVMCompilationId() const
```

Границы Ctags · строки 978–987

```
980 Ветка препроцессора — #if WITH_EDITORONLY_DATA
981   Если (!IsScriptCooked())
983     Возвращает GetLastGeneratedVMId()
986 Возвращает CachedScriptVMId
```

<a id="sym-365576"></a>

## UNiagaraScript::SetUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 989 · function

```
void UNiagaraScript::SetUsage(ENiagaraScriptUsage InUsage)
```

Выполняет присваивание Usage из InUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 989–989

```
989 Записывает в Usage значение InUsage
```

<a id="sym-365577"></a>

## UNiagaraScript::GetUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 990 · function

```
ENiagaraScriptUsage UNiagaraScript::GetUsage() const
```

AST · строки 990–990

```
990 Возвращает Usage
```

<a id="sym-365578"></a>

## UNiagaraScript::SetUsageId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 992 · function

```
void UNiagaraScript::SetUsageId(const FGuid & InUsageId)
```

Выполняет присваивание UsageId из InUsageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 992–992

```
992 Записывает в UsageId значение InUsageId
```

<a id="sym-365579"></a>

## UNiagaraScript::GetUsageId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 993 · function

```
FGuid UNiagaraScript::GetUsageId() const
```

AST · строки 993–993

```
993 Возвращает UsageId
```

<a id="sym-365580"></a>

## UNiagaraScript::ContainsUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 995 · prototype

```
bool UNiagaraScript::ContainsUsage(ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374535)

<a id="sym-365581"></a>

## UNiagaraScript::IsEquivalentUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 996 · function

```
bool UNiagaraScript::IsEquivalentUsage(ENiagaraScriptUsage InUsage) const
```

AST · строки 996–996

```
996 Возвращает (InUsage == Usage) || (Usage == ENiagaraScriptUsage::ParticleSpawnScript && InUsage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated) || (Usage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated && InUsage == ENiagaraScriptUsage::ParticleSpawnScript)
```

<a id="sym-365582"></a>

## UNiagaraScript::IsEquivalentUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 997 · function

```
bool UNiagaraScript::IsEquivalentUsage(ENiagaraScriptUsage InUsageA,ENiagaraScriptUsage InUsageB)
```

AST · строки 997–997

```
997 Возвращает (InUsageA == InUsageB) || (InUsageB == ENiagaraScriptUsage::ParticleSpawnScript && InUsageA == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated) || (InUsageB == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated && InUsageA == ENiagaraScriptUsage::ParticleSpawnScript)
```

<a id="sym-365583"></a>

## UNiagaraScript::IsUsageDependentOn

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 999 · prototype

```
bool UNiagaraScript::IsUsageDependentOn(ENiagaraScriptUsage InUsageA,ENiagaraScriptUsage InUsageB)
```

[Разбор связанной реализации](symbols-0375.md#sym-374546)

Комментарий исходника

```
Is usage A dependent on Usage B?
```

<a id="sym-365584"></a>

## UNiagaraScript::IsParticleSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1001 · function

```
bool UNiagaraScript::IsParticleSpawnScript() const
```

Возвращает результат IsParticleSpawnScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1001–1001

```
1001 Возвращает IsParticleSpawnScript(Usage)
```

<a id="sym-365585"></a>

## UNiagaraScript::IsInterpolatedParticleSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1002 · function

```
bool UNiagaraScript::IsInterpolatedParticleSpawnScript() const
```

Возвращает результат IsInterpolatedParticleSpawnScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1002–1002

```
1002 Возвращает IsInterpolatedParticleSpawnScript(Usage)
```

<a id="sym-365586"></a>

## UNiagaraScript::IsParticleUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1003 · function

```
bool UNiagaraScript::IsParticleUpdateScript() const
```

Возвращает результат IsParticleUpdateScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1003

```
1003 Возвращает IsParticleUpdateScript(Usage)
```

<a id="sym-365587"></a>

## UNiagaraScript::IsModuleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1004 · function

```
bool UNiagaraScript::IsModuleScript() const
```

Возвращает результат IsModuleScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1004–1004

```
1004 Возвращает IsModuleScript(Usage)
```

<a id="sym-365588"></a>

## UNiagaraScript::IsFunctionScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1005 · function

```
bool UNiagaraScript::IsFunctionScript() const
```

Возвращает результат IsFunctionScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1005–1005

```
1005 Возвращает IsFunctionScript(Usage)
```

<a id="sym-365589"></a>

## UNiagaraScript::IsDynamicInputScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1006 · function

```
bool UNiagaraScript::IsDynamicInputScript() const
```

Возвращает результат IsDynamicInputScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1006

```
1006 Возвращает IsDynamicInputScript(Usage)
```

<a id="sym-365590"></a>

## UNiagaraScript::IsParticleEventScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1007 · function

```
bool UNiagaraScript::IsParticleEventScript() const
```

Возвращает результат IsParticleEventScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1007

```
1007 Возвращает IsParticleEventScript(Usage)
```

<a id="sym-365591"></a>

## UNiagaraScript::IsParticleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1008 · function

```
bool UNiagaraScript::IsParticleScript() const
```

Возвращает результат IsParticleScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1008–1008

```
1008 Возвращает IsParticleScript(Usage)
```

<a id="sym-365592"></a>

## UNiagaraScript::IsGPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1009 · function

```
bool UNiagaraScript::IsGPUScript() const
```

Возвращает результат IsGPUScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1009–1009

```
1009 Возвращает IsGPUScript(Usage)
```

<a id="sym-365593"></a>

## UNiagaraScript::IsNonParticleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1011 · function

```
bool UNiagaraScript::IsNonParticleScript() const
```

Возвращает результат IsNonParticleScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1011–1011

```
1011 Возвращает IsNonParticleScript(Usage)
```

<a id="sym-365594"></a>

## UNiagaraScript::IsSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1013 · function

```
bool UNiagaraScript::IsSystemSpawnScript() const
```

Возвращает результат IsSystemSpawnScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1013–1013

```
1013 Возвращает IsSystemSpawnScript(Usage)
```

<a id="sym-365595"></a>

## UNiagaraScript::IsSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1014 · function

```
bool UNiagaraScript::IsSystemUpdateScript() const
```

Возвращает результат IsSystemUpdateScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1014

```
1014 Возвращает IsSystemUpdateScript(Usage)
```

<a id="sym-365596"></a>

## UNiagaraScript::IsEmitterSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1015 · function

```
bool UNiagaraScript::IsEmitterSpawnScript() const
```

Возвращает результат IsEmitterSpawnScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1015

```
1015 Возвращает IsEmitterSpawnScript(Usage)
```

<a id="sym-365597"></a>

## UNiagaraScript::IsEmitterUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1016 · function

```
bool UNiagaraScript::IsEmitterUpdateScript() const
```

Возвращает результат IsEmitterUpdateScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1016–1016

```
1016 Возвращает IsEmitterUpdateScript(Usage)
```

<a id="sym-365598"></a>

## UNiagaraScript::IsStandaloneScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1017 · function

```
bool UNiagaraScript::IsStandaloneScript() const
```

Возвращает результат IsStandaloneScript с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1017–1017

```
1017 Возвращает IsStandaloneScript(Usage)
```

<a id="sym-365599"></a>

## UNiagaraScript::IsSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1019 · function

```
bool UNiagaraScript::IsSpawnScript() const
```

AST · строки 1019–1019

```
1019 Возвращает IsParticleSpawnScript() || IsEmitterSpawnScript() || IsSystemSpawnScript()
```

<a id="sym-365600"></a>

## UNiagaraScript::IsCompilable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1021 · function

```
bool UNiagaraScript::IsCompilable() const
```

Возвращает результат IsCompilable с аргументами Usage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1021

```
1021 Возвращает IsCompilable(Usage)
```

<a id="sym-365601"></a>

## UNiagaraScript::IsGPUScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1024 · function

```
bool UNiagaraScript::IsGPUScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::ParticleGPUComputeScript.

AST · строки 1024–1024

```
1024 Возвращает Usage == ENiagaraScriptUsage::ParticleGPUComputeScript
```

<a id="sym-365602"></a>

## UNiagaraScript::IsParticleSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1025 · function

```
bool UNiagaraScript::IsParticleSpawnScript(ENiagaraScriptUsage Usage)
```

AST · строки 1025–1025

```
1025 Возвращает Usage == ENiagaraScriptUsage::ParticleSpawnScript || Usage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated
```

<a id="sym-365603"></a>

## UNiagaraScript::IsInterpolatedParticleSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1026 · function

```
bool UNiagaraScript::IsInterpolatedParticleSpawnScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::ParticleSpawnScriptInterpolated.

AST · строки 1026–1026

```
1026 Возвращает Usage == ENiagaraScriptUsage::ParticleSpawnScriptInterpolated
```

<a id="sym-365604"></a>

## UNiagaraScript::IsParticleUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1027 · function

```
bool UNiagaraScript::IsParticleUpdateScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::ParticleUpdateScript.

AST · строки 1027–1027

```
1027 Возвращает Usage == ENiagaraScriptUsage::ParticleUpdateScript
```

<a id="sym-365605"></a>

## UNiagaraScript::IsParticleStageScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1028 · function

```
bool UNiagaraScript::IsParticleStageScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::ParticleSimulationStageScript.

AST · строки 1028–1028

```
1028 Возвращает Usage == ENiagaraScriptUsage::ParticleSimulationStageScript
```

<a id="sym-365606"></a>

## UNiagaraScript::IsModuleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1029 · function

```
bool UNiagaraScript::IsModuleScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::Module.

AST · строки 1029–1029

```
1029 Возвращает Usage == ENiagaraScriptUsage::Module
```

<a id="sym-365607"></a>

## UNiagaraScript::IsFunctionScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1030 · function

```
bool UNiagaraScript::IsFunctionScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::Function.

AST · строки 1030–1030

```
1030 Возвращает Usage == ENiagaraScriptUsage::Function
```

<a id="sym-365608"></a>

## UNiagaraScript::IsDynamicInputScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1031 · function

```
bool UNiagaraScript::IsDynamicInputScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::DynamicInput.

AST · строки 1031–1031

```
1031 Возвращает Usage == ENiagaraScriptUsage::DynamicInput
```

<a id="sym-365609"></a>

## UNiagaraScript::IsParticleEventScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1032 · function

```
bool UNiagaraScript::IsParticleEventScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::ParticleEventScript.

AST · строки 1032–1032

```
1032 Возвращает Usage == ENiagaraScriptUsage::ParticleEventScript
```

<a id="sym-365610"></a>

## UNiagaraScript::IsParticleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1033 · function

```
bool UNiagaraScript::IsParticleScript(ENiagaraScriptUsage Usage)
```

AST · строки 1033–1033

```
1033 Возвращает Usage >= ENiagaraScriptUsage::ParticleSpawnScript && Usage <= ENiagaraScriptUsage::ParticleGPUComputeScript
```

<a id="sym-365611"></a>

## UNiagaraScript::IsNonParticleScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1035 · function

```
bool UNiagaraScript::IsNonParticleScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор >= для левого операнда Usage и правого операнда ENiagaraScriptUsage::EmitterSpawnScript.

AST · строки 1035–1035

```
1035 Возвращает Usage >= ENiagaraScriptUsage::EmitterSpawnScript
```

<a id="sym-365612"></a>

## UNiagaraScript::IsSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1037 · function

```
bool UNiagaraScript::IsSystemSpawnScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::SystemSpawnScript.

AST · строки 1037–1037

```
1037 Возвращает Usage == ENiagaraScriptUsage::SystemSpawnScript
```

<a id="sym-365613"></a>

## UNiagaraScript::IsSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1038 · function

```
bool UNiagaraScript::IsSystemUpdateScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::SystemUpdateScript.

AST · строки 1038–1038

```
1038 Возвращает Usage == ENiagaraScriptUsage::SystemUpdateScript
```

<a id="sym-365614"></a>

## UNiagaraScript::IsSystemScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1039 · function

```
bool UNiagaraScript::IsSystemScript(ENiagaraScriptUsage Usage)
```

AST · строки 1039–1039

```
1039 Возвращает IsSystemSpawnScript(Usage) || IsSystemUpdateScript(Usage)
```

<a id="sym-365615"></a>

## UNiagaraScript::IsEmitterScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1041 · function

```
bool UNiagaraScript::IsEmitterScript(ENiagaraScriptUsage Usage)
```

AST · строки 1041–1041

```
1041 Возвращает IsEmitterSpawnScript(Usage) || IsEmitterUpdateScript(Usage)
```

<a id="sym-365616"></a>

## UNiagaraScript::IsEmitterSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1042 · function

```
bool UNiagaraScript::IsEmitterSpawnScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::EmitterSpawnScript.

AST · строки 1042–1042

```
1042 Возвращает Usage == ENiagaraScriptUsage::EmitterSpawnScript
```

<a id="sym-365617"></a>

## UNiagaraScript::IsEmitterUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1043 · function

```
bool UNiagaraScript::IsEmitterUpdateScript(ENiagaraScriptUsage Usage)
```

Результат определяет оператор == для левого операнда Usage и правого операнда ENiagaraScriptUsage::EmitterUpdateScript.

AST · строки 1043–1043

```
1043 Возвращает Usage == ENiagaraScriptUsage::EmitterUpdateScript
```

<a id="sym-365618"></a>

## UNiagaraScript::IsStandaloneScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1044 · function

```
bool UNiagaraScript::IsStandaloneScript(ENiagaraScriptUsage Usage)
```

AST · строки 1044–1044

```
1044 Возвращает IsDynamicInputScript(Usage) || IsFunctionScript(Usage) || IsModuleScript(Usage)
```

<a id="sym-365619"></a>

## UNiagaraScript::IsSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1046 · function

```
bool UNiagaraScript::IsSpawnScript(ENiagaraScriptUsage Usage)
```

AST · строки 1046–1046

```
1046 Возвращает IsParticleSpawnScript(Usage) || IsEmitterSpawnScript(Usage) || IsSystemSpawnScript(Usage)
```

<a id="sym-365620"></a>

## UNiagaraScript::IsCompilable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1048 · function

```
bool UNiagaraScript::IsCompilable(ENiagaraScriptUsage Usage)
```

AST · строки 1048–1048

```
1048 Возвращает !IsEmitterSpawnScript(Usage) && !IsEmitterUpdateScript(Usage)
```

<a id="sym-365621"></a>

## UNiagaraScript::ConvertUsageToGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1050 · prototype

```
bool UNiagaraScript::ConvertUsageToGroup(ENiagaraScriptUsage InUsage,ENiagaraScriptGroup & OutGroup)
```

[Разбор связанной реализации](symbols-0375.md#sym-374547)

<a id="sym-365622"></a>

## UNiagaraScript::GetSupportedUsageContextsForBitmask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1053 · prototype

```
TArray<ENiagaraScriptUsage> UNiagaraScript::GetSupportedUsageContextsForBitmask(int32 InModuleUsageBitmask,bool bIncludeHiddenUsages=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374633)

<a id="sym-365623"></a>

## UNiagaraScript::IsSupportedUsageContextForBitmask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1054 · prototype

```
bool UNiagaraScript::IsSupportedUsageContextForBitmask(int32 InModuleUsageBitmask,ENiagaraScriptUsage InUsageContext,bool bIncludeHiddenUsages=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374634)

<a id="sym-365624"></a>

## UNiagaraScript::ContainsEquivilentUsage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1055 · prototype

```
bool UNiagaraScript::ContainsEquivilentUsage(const TArray<ENiagaraScriptUsage> & Usages,ENiagaraScriptUsage InUsage)
```

[Разбор связанной реализации](symbols-0375.md#sym-374635)

<a id="sym-365625"></a>

## UNiagaraScript::CanBeRunOnGpu

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1058 · prototype

```
bool UNiagaraScript::CanBeRunOnGpu() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374636)

<a id="sym-365626"></a>

## UNiagaraScript::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1059 · prototype

```
bool UNiagaraScript::IsReadyToRun(ENiagaraSimTarget SimTarget) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374551)

<a id="sym-365627"></a>

## UNiagaraScript::SetPreviewFeatureLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1061 · prototype

```
void UNiagaraScript::SetPreviewFeatureLevel(ERHIFeatureLevel::Type PreviewFeatureLevel)
```

[Разбор связанной реализации](symbols-0375.md#sym-374552)

<a id="sym-365628"></a>

## UNiagaraScript::GetPreviewFeatureLevel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1062 · prototype

```
ERHIFeatureLevel::Type UNiagaraScript::GetPreviewFeatureLevel()
```

[Разбор связанной реализации](symbols-0375.md#sym-374553)

<a id="sym-365629"></a>

## UNiagaraScript::GetLatestSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1066 · prototype

```
class:UNiagaraScriptSourceBase * UNiagaraScript::GetLatestSource()
```

[Разбор связанной реализации](symbols-0375.md#sym-374560)

<a id="sym-365630"></a>

## UNiagaraScript::GetLatestSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1067 · prototype

```
const class UNiagaraScriptSourceBase * UNiagaraScript::GetLatestSource() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374561)

<a id="sym-365631"></a>

## UNiagaraScript::GetSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1068 · prototype

```
class:UNiagaraScriptSourceBase * UNiagaraScript::GetSource(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374558)

<a id="sym-365632"></a>

## UNiagaraScript::GetSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1069 · prototype

```
const class UNiagaraScriptSourceBase * UNiagaraScript::GetSource(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374559)

<a id="sym-365633"></a>

## UNiagaraScript::SetLatestSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1070 · prototype

```
void UNiagaraScript::SetLatestSource(class UNiagaraScriptSourceBase * InSource)
```

[Разбор связанной реализации](symbols-0375.md#sym-374562)

<a id="sym-365634"></a>

## UNiagaraScript::SetSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1071 · prototype

```
void UNiagaraScript::SetSource(class UNiagaraScriptSourceBase * InSource,const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374563)

<a id="sym-365635"></a>

## UNiagaraScript::GetBaseChangeID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1073 · prototype

```
FGuid UNiagaraScript::GetBaseChangeID(const FGuid & VersionGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374639)

<a id="sym-365636"></a>

## UNiagaraScript::GetLastCompileStatus

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1074 · prototype

```
ENiagaraScriptCompileStatus UNiagaraScript::GetLastCompileStatus() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374640)

<a id="sym-365637"></a>

## UNiagaraScript::HandleVariableRenames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1076 · prototype

```
bool UNiagaraScript::HandleVariableRenames(const TMap<FNiagaraVariable,FNiagaraVariable> & OldToNewVars,const FString & UniqueEmitterName)
```

[Разбор связанной реализации](symbols-0375.md#sym-374567)

<a id="sym-365638"></a>

## UNiagaraScript::PreSave

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1080 · prototype

```
void UNiagaraScript::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374537)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-365639"></a>

## UNiagaraScript::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1081 · prototype

```
void UNiagaraScript::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0375.md#sym-374538)

<a id="sym-365640"></a>

## UNiagaraScript::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1082 · prototype

```
void UNiagaraScript::PostLoad()
```

[Разбор связанной реализации](symbols-0375.md#sym-374548)

<a id="sym-365641"></a>

## UNiagaraScript::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1084 · prototype

```
void UNiagaraScript::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0375.md#sym-374550)

<a id="sym-365642"></a>

## UNiagaraScript::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1088 · prototype

```
void UNiagaraScript::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0375.md#sym-374556)

<a id="sym-365643"></a>

## UNiagaraScript::PostEditChangeVersionedProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1089 · prototype

```
void UNiagaraScript::PostEditChangeVersionedProperty(FPropertyChangedEvent & PropertyChangedEvent,const FGuid & Version)
```

[Разбор связанной реализации](symbols-0375.md#sym-374557)

<a id="sym-365644"></a>

## UNiagaraScript::PostEditUndo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1090 · prototype

```
void UNiagaraScript::PostEditUndo()
```

[Разбор связанной реализации](symbols-0375.md#sym-374555)

<a id="sym-365645"></a>

## UNiagaraScript::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1092 · prototype

```
void UNiagaraScript::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374599)

<a id="sym-365646"></a>

## UNiagaraScript::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1094 · prototype

```
void UNiagaraScript::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374598)

<a id="sym-365647"></a>

## UNiagaraScript::IsEditorOnly

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1096 · prototype

```
bool UNiagaraScript::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374602)

<a id="sym-365648"></a>

## UNiagaraScript::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1098 · prototype

```
void UNiagaraScript::BeginDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374600)

<a id="sym-365649"></a>

## UNiagaraScript::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1099 · prototype

```
bool UNiagaraScript::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374601)

<a id="sym-365650"></a>

## UNiagaraScript::ShouldCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1103 · prototype

```
bool UNiagaraScript::ShouldCompile(EShaderPlatform Platform) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374603)

Комментарий исходника

```
~ Begin UNiagaraScriptBase interface
```

<a id="sym-365651"></a>

## UNiagaraScript::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1104 · prototype

```
void UNiagaraScript::ModifyCompilationEnvironment(EShaderPlatform Platform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374604)

<a id="sym-365652"></a>

## UNiagaraScript::GetSimulationStageMetaData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1105 · function

```
TConstArrayView<FSimulationStageMetaData> UNiagaraScript::GetSimulationStageMetaData() const
```

Возвращает результат MakeArrayView с аргументами CachedScriptVM.SimulationStageMetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1105

```
1105 Возвращает MakeArrayView(CachedScriptVM.SimulationStageMetaData)
```

<a id="sym-365653"></a>

## UNiagaraScript::AreGpuScriptsCompiledBySystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1112 · prototype

```
bool UNiagaraScript::AreGpuScriptsCompiledBySystem()
```

[Разбор связанной реализации](symbols-0375.md#sym-374609)

Комментарий исходника

```
utility function answering whether it's the NiagaraSystem or the NiagaraScript that will be responsible
for the generation of the FNiagaraShaderMap and general compilation for GPU scripts
```

<a id="sym-365654"></a>

## UNiagaraScript::CacheResourceShadersForCooking

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1114 · prototype

```
void UNiagaraScript::CacheResourceShadersForCooking(EShaderPlatform ShaderPlatform,TArray<TUniquePtr<FNiagaraShaderScript>> & InOutCachedResources,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-0375.md#sym-374610)

<a id="sym-365655"></a>

## UNiagaraScript::CacheResourceShadersForRendering

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1116 · prototype

```
void UNiagaraScript::CacheResourceShadersForRendering(bool bRegenerateId,bool bForceRecompile=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374613)

<a id="sym-365656"></a>

## UNiagaraScript::BeginCacheForCookedPlatformData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1117 · prototype

```
void UNiagaraScript::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0375.md#sym-374607)

<a id="sym-365657"></a>

## UNiagaraScript::IsCachedCookedPlatformDataLoaded

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1118 · prototype

```
bool UNiagaraScript::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0375.md#sym-374608)

<a id="sym-365658"></a>

## UNiagaraScript::CacheShadersForResources

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1119 · prototype

```
void UNiagaraScript::CacheShadersForResources(FNiagaraShaderScript * ResourceToCache,bool bApplyCompletedShaderMapForRendering,bool bForceRecompile=false,bool bCooking=false,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-0375.md#sym-374612)

<a id="sym-365659"></a>

## UNiagaraScript::SaveShaderStableKeys

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1120 · prototype

```
void UNiagaraScript::SaveShaderStableKeys(const class ITargetPlatform * TP)
```

[Разбор связанной реализации](symbols-0375.md#sym-374540)

<a id="sym-365660"></a>

## UNiagaraScript::FindShaderFormatsForCooking

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1122 · prototype

```
TArray<FName> UNiagaraScript::FindShaderFormatsForCooking(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374605)

<a id="sym-365661"></a>

## UNiagaraScript::BuildClassSchema

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1129 · prototype

```
void UNiagaraScript::BuildClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0375.md#sym-374624)

Комментарий исходника

```
Called from UNiagaraSystem::AppendToClassSchema() to collect the Script specific details for iterative cooking
```

<a id="sym-365662"></a>

## UNiagaraScript::GetRenderThreadScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1132 · function

```
FNiagaraShaderScript * UNiagaraScript::GetRenderThreadScript()
```

Возвращает результат ScriptResource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает ScriptResource.Get()
```

<a id="sym-365663"></a>

## UNiagaraScript::GetRenderThreadScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1137 · function

```
const FNiagaraShaderScript * UNiagaraScript::GetRenderThreadScript() const
```

Возвращает результат ScriptResource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает ScriptResource.Get()
```

<a id="sym-365664"></a>

## UNiagaraScript::GenerateStatIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1142 · prototype

```
void UNiagaraScript::GenerateStatIDs()
```

[Разбор связанной реализации](symbols-0375.md#sym-374554)

<a id="sym-365665"></a>

## UNiagaraScript::IsScriptCompilationPending

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1144 · prototype

```
bool UNiagaraScript::IsScriptCompilationPending(bool bGPUScript) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374626)

<a id="sym-365666"></a>

## UNiagaraScript::DidScriptCompilationSucceed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1145 · prototype

```
bool UNiagaraScript::DidScriptCompilationSucceed(bool bGPUScript) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374627)

<a id="sym-365667"></a>

## UNiagaraScript::GetCompiledStaticVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1149 · function

```
TOptional<T> UNiagaraScript::GetCompiledStaticVariableValue(const FNiagaraVariableBase & InVar) const
```

AST · строки 1149–1163

```
1151 Перебор — for (const FNiagaraVariable& StaticVariable : CachedScriptVM.StaticVariablesWritten)
1153   Если (static_cast<const FNiagaraVariableBase&>(StaticVariable) == InVar)
1155     Если (StaticVariable.IsDataAllocated())
1157       Возвращает TOptional<T>(StaticVariable.GetValue<T>())
1162 Возвращает TOptional<T>()
```

<a id="sym-365668"></a>

## UNiagaraScript::GatherScriptStaticVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1167 · prototype

```
void UNiagaraScript::GatherScriptStaticVariables(TArray<FNiagaraVariable> & StaticVariables) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374628)

Комментарий исходника

```
use of this function differs from the above in that the data is being pulled from the RapidIterationParameters rather than
the compiled data
```

<a id="sym-365669"></a>

## UNiagaraScript::HasScriptStaticVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1168 · prototype

```
bool UNiagaraScript::HasScriptStaticVariables() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374629)

<a id="sym-365670"></a>

## UNiagaraScript::GetCompilerTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1172 · function

```
TOptional<T> UNiagaraScript::GetCompilerTag(const FNiagaraVariableBase & InVar,const FNiagaraParameterStore * FallbackParameterStore=nullptr) const
```

AST · строки 1172–1195

```
1174 Перебор — for (const FNiagaraCompilerTag& Tag : CachedScriptVM.CompileTags)
1176   Если (static_cast<const FNiagaraVariableBase&>(Tag.Variable) == InVar)
1178     Если (Tag.Variable.IsDataAllocated())
1180       Возвращает TOptional<T>(Tag.Variable.GetValue<T>())
1182     Иначе
1182       Если (const int32* Offset = RapidIterationParameters.FindParameterOffset(FNiagaraVariableBase(Tag.Variable.GetType(), *Tag.StringValue)))
1184         Возвращает TOptional<T>(*(T*)RapidIterationParameters.GetParameterData(*Offset, Tag.Variable.GetType()))
1186       Иначе
1186         Если (FallbackParameterStore)
1188           Если (const int32* OffsetAlternate = FallbackParameterStore->FindParameterOffset(FNiagaraVariableBase(Tag.Variable.GetType(), *Tag.StringValue)))
1189             Возвращает TOptional<T>(*(T*)FallbackParameterStore->GetParameterData(*OffsetAlternate, Tag.Variable.GetType()))
1194 Возвращает TOptional<T>()
```

<a id="sym-365671"></a>

## UNiagaraScript::GetCompilerTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1197 · function

```
TOptional<FVector3d> UNiagaraScript::GetCompilerTag(const FNiagaraVariableBase & InVar,const FNiagaraParameterStore * FallbackParameterStore) const
```

AST · строки 1197–1205

```
1199 Объявляет — TOptional<FVector3f> Optional = GetCompilerTag<FVector3f>(InVar, FallbackParameterStore);
1200 Если (Optional.IsSet())
1202   Возвращает TOptional(FVector3d(Optional.GetValue()))
1204 Возвращает TOptional<FVector3d>()
```

<a id="sym-365672"></a>

## UNiagaraScript::InvalidateCompileResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1208 · prototype

```
void UNiagaraScript::InvalidateCompileResults(const FString & Reason)
```

[Разбор связанной реализации](symbols-0375.md#sym-374618)

<a id="sym-365673"></a>

## UNiagaraScript::GetDescription

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1209 · prototype

```
FText UNiagaraScript::GetDescription(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374619)

<a id="sym-365674"></a>

## UNiagaraScript::ShouldUseDDC

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1211 · prototype

```
bool UNiagaraScript::ShouldUseDDC()
```

[Разбор связанной реализации](symbols-0375.md#sym-374569)

<a id="sym-365675"></a>

## UNiagaraScript::BinaryToExecData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1216 · prototype

```
bool UNiagaraScript::BinaryToExecData(const UNiagaraScript * Script,const TArray<uint8> & InBinaryData,FNiagaraVMExecutableData & OutExecData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374570)

Комментарий исходника

```
Helper to convert the struct from its binary data out of the DDC to it's actual in-memory version.
Do not call this on anything other than the game thread as it depends on the FObjectAndNameAsStringProxyArchive,
which calls FindStaticObject which can fail when used in any other thread!
```

<a id="sym-365676"></a>

## UNiagaraScript::ExecToBinaryData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1219 · prototype

```
bool UNiagaraScript::ExecToBinaryData(const UNiagaraScript * Script,TArray<uint8> & OutBinaryData,FNiagaraVMExecutableData & InExecData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374571)

Комментарий исходника

```
Reverse of the BinaryToExecData() function
```

<a id="sym-365677"></a>

## UNiagaraScript::AreScriptAndSourceSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1222 · prototype

```
bool UNiagaraScript::AreScriptAndSourceSynchronized(const FGuid & VersionGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374564)

Комментарий исходника

```
Determine if the Script and its source graph are in sync.
```

<a id="sym-365678"></a>

## UNiagaraScript::MarkScriptAndSourceDesynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1225 · prototype

```
void UNiagaraScript::MarkScriptAndSourceDesynchronized(FString Reason,const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0375.md#sym-374565)

Комментарий исходника

```
Ensure that the Script and its source graph are marked out of sync.
```

<a id="sym-365679"></a>

## UNiagaraScript::IsScriptShaderSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1227 · prototype

```
bool UNiagaraScript::IsScriptShaderSynchronized(const FGuid & VersionGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374566)

<a id="sym-365680"></a>

## UNiagaraScript::RequestCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1230 · prototype

```
void UNiagaraScript::RequestCompile(const FGuid & ScriptVersion,bool bForceCompile=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374595)

Комментарий исходника

```
Request a synchronous compile for the script, possibly forcing it to compile.
```

<a id="sym-365681"></a>

## UNiagaraScript::RequestExternallyManagedAsyncCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1234 · prototype

```
bool UNiagaraScript::RequestExternallyManagedAsyncCompile(const TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> & RequestData,const TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> & RequestDuplicateData,FNiagaraVMExecutableDataId & OutCompileId,uint32 & OutAsyncHandle)
```

[Разбор связанной реализации](symbols-0375.md#sym-374596)

Комментарий исходника

```
Request an asynchronous compile for the script, possibly forcing it to compile. The output values are the compilation id of the data as well as the async handle to 
gather up the results with. The function returns whether or not any compiles were actually issued.
```

<a id="sym-365682"></a>

## UNiagaraScript::BuildNiagaraDDCKeyString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1237 · prototype

```
FString UNiagaraScript::BuildNiagaraDDCKeyString(const FNiagaraVMExecutableDataId & CompileId,const FString & ScriptPath)
```

[Разбор связанной реализации](symbols-0375.md#sym-374525)

Комментарий исходника

```
Builds the DDC string for the derived data cache using the supplied CompiledId and ScriptPath
```

<a id="sym-365683"></a>

## UNiagaraScript::GetNiagaraDDCKeyString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1240 · prototype

```
FString UNiagaraScript::GetNiagaraDDCKeyString(const FGuid & ScriptVersion,const FString & ScriptPath)
```

[Разбор связанной реализации](symbols-0375.md#sym-374526)

Комментарий исходника

```
Creates a string key for the derived data cache
```

<a id="sym-365684"></a>

## UNiagaraScript::OnVMScriptCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1243 · prototype

```
FOnScriptCompiled & UNiagaraScript::OnVMScriptCompiled()
```

[Разбор связанной реализации](symbols-0375.md#sym-374620)

Комментарий исходника

```
Callback issued whenever a VM script compilation successfully happened (even if the results are a script that cannot be executed due to errors)
```

<a id="sym-365685"></a>

## UNiagaraScript::OnGPUScriptCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1246 · prototype

```
FOnScriptCompiled & UNiagaraScript::OnGPUScriptCompiled()
```

[Разбор связанной реализации](symbols-0375.md#sym-374621)

Комментарий исходника

```
Callback issued whenever a GPU script compilation successfully happened (even if the results are a script that cannot be executed due to errors)
```

<a id="sym-365686"></a>

## UNiagaraScript::OnPropertyChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1249 · prototype

```
FOnPropertyChanged & UNiagaraScript::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0375.md#sym-374622)

Комментарий исходника

```
Callback issues whenever post edit changed is called on this script.
```

<a id="sym-365687"></a>

## UNiagaraScript::SetVMCompilationResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1252 · prototype

```
void UNiagaraScript::SetVMCompilationResults(const FNiagaraVMExecutableDataId & InCompileId,FNiagaraVMExecutableData & InScriptVM,const FString & EmitterUniqueName,const TMap<FName,UNiagaraDataInterface * > & ObjectNameMap,bool ApplyRapidIterationParameters)
```

[Разбор связанной реализации](symbols-0375.md#sym-374585)

Комментарий исходника

```
External call used to identify the values for a successful VM script compilation. OnVMScriptCompiled will be issued in this case.
```

<a id="sym-365688"></a>

## UNiagaraScript::SetComputeCompilationResults

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1254 · prototype

```
void UNiagaraScript::SetComputeCompilationResults(const ITargetPlatform * TargetPlatform,EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,const FNiagaraShaderScriptParametersMetadata & SharedParameters,const FNiagaraShaderMapRef & ShaderMap,TConstArrayView<FShaderCompilerError> CompilationErrors)
```

[Разбор связанной реализации](symbols-0375.md#sym-374587)

<a id="sym-365689"></a>

## UNiagaraScript::IsShaderMapCached

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1262 · prototype

```
bool UNiagaraScript::IsShaderMapCached(const ITargetPlatform * TargetPlatform,const FNiagaraShaderMapId & ShaderMapId) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374591)

<a id="sym-365690"></a>

## UNiagaraScript::AssignRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1264 · prototype

```
void UNiagaraScript::AssignRapidIterationParameters(const FNiagaraVMExecutableData & InScriptVM)
```

[Разбор связанной реализации](symbols-0375.md#sym-374592)

<a id="sym-365691"></a>

## UNiagaraScript::ApplyRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1268 · prototype

```
bool UNiagaraScript::ApplyRapidIterationParameters(TConstArrayView<FNiagaraVariable> InParameters,bool bAllowRemoval)
```

[Разбор связанной реализации](symbols-0375.md#sym-374593)

Комментарий исходника

```
Updates the RI parameter store based on the provided variables (missing entries will be
added and stale entries will be removed.  Returns true if the parameter store was modified.
```

<a id="sym-365692"></a>

## UNiagaraScript::SynchronizeExecutablesWithCompilation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1273 · prototype

```
bool UNiagaraScript::SynchronizeExecutablesWithCompilation(const UNiagaraScript * Script,const TMap<FString,FString> & RenameMap)
```

[Разбор связанной реализации](symbols-0375.md#sym-374617)

Комментарий исходника

```
In the event where we "merge" we duplicate the changes of the source script onto the newly cloned copy. This function will synchronize the compiled script 
results assuming that the scripts themselves are bound to the same key. This saves looking things up in the DDC. It returns true if successfully synchronized and 
false if not.
```

<a id="sym-365693"></a>

## UNiagaraScript::GetFriendlyName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1275 · prototype

```
FString UNiagaraScript::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374614)

<a id="sym-365694"></a>

## UNiagaraScript::SyncAliases

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1277 · prototype

```
void UNiagaraScript::SyncAliases(const FNiagaraAliasContext & ResolveAliasesContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374615)

<a id="sym-365695"></a>

## UNiagaraScript::RaiseOnGPUCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1281 · prototype

```
void UNiagaraScript::RaiseOnGPUCompilationComplete()
```

[Разбор связанной реализации](symbols-0375.md#sym-374597)

<a id="sym-365696"></a>

## UNiagaraScript::GetVMExecutableData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1284 · function

```
FNiagaraVMExecutableData & UNiagaraScript::GetVMExecutableData()
```

Границы Ctags · строки 1284–1284

```
1284 Возвращает CachedScriptVM
```

<a id="sym-365697"></a>

## UNiagaraScript::GetVMExecutableData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1285 · function

```
const FNiagaraVMExecutableData & UNiagaraScript::GetVMExecutableData() const
```

Границы Ctags · строки 1285–1285

```
1285 Возвращает CachedScriptVM
```

<a id="sym-365698"></a>

## UNiagaraScript::GetVMExecutableDataCompilationId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1286 · function

```
const FNiagaraVMExecutableDataId & UNiagaraScript::GetVMExecutableDataCompilationId() const
```

Границы Ctags · строки 1286–1286

```
1286 Возвращает CachedScriptVMId
```

<a id="sym-365699"></a>

## UNiagaraScript::GetDataInterfaceGPUParamInfos

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1288 · function

```
TConstArrayView<FNiagaraDataInterfaceGPUParamInfo> UNiagaraScript::GetDataInterfaceGPUParamInfos() const
```

AST · строки 1288–1288

```
1288 Возвращает CachedScriptVM.ShaderScriptParametersMetadata.DataInterfaceParamInfo
```

<a id="sym-365700"></a>

## UNiagaraScript::GetCachedParameterCollectionReferences

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1290 · prototype

```
TArray<TObjectPtr<UNiagaraParameterCollection>> & UNiagaraScript::GetCachedParameterCollectionReferences()
```

[Разбор связанной реализации](symbols-0375.md#sym-374625)

<a id="sym-365701"></a>

## UNiagaraScript::GetCachedDefaultDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1293 · function

```
TArray<FNiagaraScriptDataInterfaceInfo> & UNiagaraScript::GetCachedDefaultDataInterfaces()
```

Границы Ctags · строки 1293–1293

```
1293 Возвращает CachedDefaultDataInterfaces
```

<a id="sym-365702"></a>

## UNiagaraScript::GetCachedDefaultDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1294 · function

```
TConstArrayView<FNiagaraScriptDataInterfaceInfo> UNiagaraScript::GetCachedDefaultDataInterfaces() const
```

Возвращает результат MakeArrayView с аргументами CachedDefaultDataInterfaces. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1294

```
1294 Возвращает MakeArrayView(CachedDefaultDataInterfaces)
```

<a id="sym-365703"></a>

## UNiagaraScript::GetCachedDefaultUObjects

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1296 · function

```
TArrayView<FNiagaraScriptUObjectCompileInfo> UNiagaraScript::GetCachedDefaultUObjects()
```

AST · строки 1296–1296

```
1296 Возвращает CachedDefaultUObjects
```

<a id="sym-365704"></a>

## UNiagaraScript::GetCachedDefaultUObjects

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1297 · function

```
TConstArrayView<FNiagaraScriptUObjectCompileInfo> UNiagaraScript::GetCachedDefaultUObjects() const
```

AST · строки 1297–1297

```
1297 Возвращает CachedDefaultUObjects
```

<a id="sym-365705"></a>

## UNiagaraScript::GetStatScopeIDs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1301 · function

```
TArrayView<const TStatId> UNiagaraScript::GetStatScopeIDs() const
```

Возвращает результат MakeArrayView с аргументами StatScopesIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1301

```
1301 Возвращает MakeArrayView(StatScopesIDs)
```

<a id="sym-365706"></a>

## UNiagaraScript::GetStatNamedEvents

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1303 · function

```
TArrayView<const FString> UNiagaraScript::GetStatNamedEvents() const
```

Возвращает результат MakeArrayView с аргументами StatNamedEvents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1303–1303

```
1303 Возвращает MakeArrayView(StatNamedEvents)
```

<a id="sym-365707"></a>

## UNiagaraScript::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1306 · prototype

```
bool UNiagaraScript::UsesCollection(const class UNiagaraParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374641)

<a id="sym-365708"></a>

## UNiagaraScript::IsScriptCooked

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1308 · function

```
bool UNiagaraScript::IsScriptCooked() const
```

AST · строки 1308–1315

```
1310 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1311   Возвращает IsCooked
1312   Ветка препроцессора — #else
1313     Возвращает true
```

<a id="sym-365709"></a>

## UNiagaraScript::OwnerCanBeRunOnGpu

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1318 · prototype

```
bool UNiagaraScript::OwnerCanBeRunOnGpu() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374637)

<a id="sym-365710"></a>

## UNiagaraScript::LegacyCanBeRunOnGpu

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1319 · prototype

```
bool UNiagaraScript::LegacyCanBeRunOnGpu() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374638)

<a id="sym-365711"></a>

## UNiagaraScript::ProcessSerializedShaderMaps

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1321 · prototype

```
void UNiagaraScript::ProcessSerializedShaderMaps()
```

[Разбор связанной реализации](symbols-0375.md#sym-374631)

<a id="sym-365712"></a>

## UNiagaraScript::SerializeNiagaraShaderMaps

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1322 · prototype

```
void UNiagaraScript::SerializeNiagaraShaderMaps(FArchive & Ar,int32 NiagaraVer,bool IsValidShaderScript)
```

[Разбор связанной реализации](symbols-0375.md#sym-374630)

<a id="sym-365713"></a>

## UNiagaraScript::GetSimTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1325 · prototype

```
TOptional<ENiagaraSimTarget> UNiagaraScript::GetSimTarget() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374536)

Комментарий исходника

```
Return the expected SimTarget for this script. Only returns a valid target if there is valid data to run with.
```

<a id="sym-365714"></a>

## UNiagaraScript::ProcessCompilationErrors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1327 · prototype

```
void UNiagaraScript::ProcessCompilationErrors(bool bCompileSucceeded,TConstArrayView<FShaderCompilerError> CompilationErrors,TArray<FString> & ProcessedErrors)
```

[Разбор связанной реализации](symbols-0375.md#sym-374586)

<a id="sym-365715"></a>

## UNiagaraScript::ResolveParameterCollectionReferences

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1334 · prototype

```
void UNiagaraScript::ResolveParameterCollectionReferences()
```

[Разбор связанной реализации](symbols-0375.md#sym-374623)

Комментарий исходника

```
Safely resolves soft object parameter collection references into hard references.
```

<a id="sym-365716"></a>

## UNiagaraScript::FindRootSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1339 · prototype

```
class:UNiagaraSystem * UNiagaraScript::FindRootSystem()
```

[Разбор связанной реализации](symbols-0375.md#sym-374522)

<a id="sym-365717"></a>

## UNiagaraScript::HasIdsRequiredForShaderCaching

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1341 · prototype

```
bool UNiagaraScript::HasIdsRequiredForShaderCaching() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374523)

<a id="sym-365718"></a>

## UNiagaraScript::GetLastGeneratedVMId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1358 · prototype

```
FNiagaraVMExecutableDataId & UNiagaraScript::GetLastGeneratedVMId(const FGuid & VersionGuid=FGuid ()) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374524)

<a id="sym-365719"></a>

## UNiagaraScript::CopyDataInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1409 · prototype

```
UNiagaraDataInterface * UNiagaraScript::CopyDataInterface(UNiagaraDataInterface * Src,UObject * Owner)
```

[Разбор связанной реализации](symbols-0375.md#sym-374573)

<a id="sym-365720"></a>

## UNiagaraScript::ComputeVMCompilationId_EmitterShared

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1417 · prototype

```
void UNiagaraScript::ComputeVMCompilationId_EmitterShared(FNiagaraVMExecutableDataId & Id,const FVersionedNiagaraEmitter & Emitter,ENiagaraRendererSourceDataMode InSourceMode) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374532)

<a id="sym-365721"></a>

## UNiagaraScript::InvalidateAndEmptyDefaultDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1435 · prototype

```
void UNiagaraScript::InvalidateAndEmptyDefaultDataInterfaces(int32 SlackCount,EDataInterfaceInvalidationMode InvalidationMode)
```

[Разбор связанной реализации](symbols-0375.md#sym-374534)

Комментарий исходника

```
Empties CachedDefaultDataInterfaces and moves the referenced DI to DataInterfacesPendingInvalidation.
```

<a id="sym-365722"></a>

## FVersionedNiagaraScript::FVersionedNiagaraScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1447 · function

```
FVersionedNiagaraScript::FVersionedNiagaraScript()
```

AST · строки 1447–1450

```
1448 Инициализирует — : Script(nullptr) , Version(FGuid())
1450 Пустое тело функции.
```

<a id="sym-365723"></a>

## FVersionedNiagaraScript::FVersionedNiagaraScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1452 · function

```
FVersionedNiagaraScript::FVersionedNiagaraScript(UNiagaraScript * InScript)
```

AST · строки 1452–1456

```
1453 Инициализирует — : Script(InScript) , Version(FGuid())
1455 Пустое тело функции.
```

<a id="sym-365724"></a>

## FVersionedNiagaraScript::FVersionedNiagaraScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1458 · function

```
FVersionedNiagaraScript::FVersionedNiagaraScript(UNiagaraScript * InScript,const FGuid & InVersion)
```

AST · строки 1458–1462

```
1459 Инициализирует — : Script(InScript) , Version(InVersion)
1461 Пустое тело функции.
```

<a id="sym-365725"></a>

## FVersionedNiagaraScript::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1465 · function

```
const TArray<FParameterDefinitionsSubscription> & FVersionedNiagaraScript::GetParameterDefinitionsSubscriptions() const
```

Границы Ctags · строки 1465–1465

```
1465 Возвращает GetScriptData()->ParameterDefinitionsSubscriptions
```

<a id="sym-365726"></a>

## FVersionedNiagaraScript::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1466 · function

```
TArray<FParameterDefinitionsSubscription> & FVersionedNiagaraScript::GetParameterDefinitionsSubscriptions()
```

Границы Ctags · строки 1466–1466

```
1466 Возвращает GetScriptData()->ParameterDefinitionsSubscriptions
```

<a id="sym-365727"></a>

## FVersionedNiagaraScript::GetAllSourceScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1469 · prototype

```
TArray<UNiagaraScriptSourceBase * > FVersionedNiagaraScript::GetAllSourceScripts()
```

[Разбор связанной реализации](symbols-0375.md#sym-374578)

Комментарий исходника

```
Get all UNiagaraScriptSourceBase of this subscriber.
```

<a id="sym-365728"></a>

## FVersionedNiagaraScript::GetSourceObjectPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1472 · prototype

```
FString FVersionedNiagaraScript::GetSourceObjectPathName() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374579)

Комментарий исходника

```
Get the path to the UObject of this subscriber.
```

<a id="sym-365729"></a>

## FVersionedNiagaraScript::ToWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1475 · prototype

```
FVersionedNiagaraScriptWeakPtr FVersionedNiagaraScript::ToWeakPtr()
```

[Разбор связанной реализации](symbols-0375.md#sym-374580)

<a id="sym-365730"></a>

## FVersionedNiagaraScript::GetScriptData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1476 · prototype

```
FVersionedNiagaraScriptData * FVersionedNiagaraScript::GetScriptData() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374581)

<a id="sym-365731"></a>

## FVersionedNiagaraScriptWeakPtr::FVersionedNiagaraScriptWeakPtr

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1490 · function

```
FVersionedNiagaraScriptWeakPtr::FVersionedNiagaraScriptWeakPtr(UNiagaraScript * InScript,const FGuid & InVersion)
```

AST · строки 1490–1494

```
1491 Инициализирует — : Script(InScript) , Version(InVersion)
1493 Пустое тело функции.
```

<a id="sym-365732"></a>

## FVersionedNiagaraScriptWeakPtr::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1497 · function

```
const TArray<FParameterDefinitionsSubscription> & FVersionedNiagaraScriptWeakPtr::GetParameterDefinitionsSubscriptions() const
```

Границы Ctags · строки 1497–1497

```
1497 Возвращает Pin().GetScriptData()->ParameterDefinitionsSubscriptions
```

<a id="sym-365733"></a>

## FVersionedNiagaraScriptWeakPtr::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1498 · function

```
TArray<FParameterDefinitionsSubscription> & FVersionedNiagaraScriptWeakPtr::GetParameterDefinitionsSubscriptions()
```

Границы Ctags · строки 1498–1498

```
1498 Возвращает Pin().GetScriptData()->ParameterDefinitionsSubscriptions
```

<a id="sym-365734"></a>

## FVersionedNiagaraScriptWeakPtr::GetAllSourceScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1501 · prototype

```
TArray<UNiagaraScriptSourceBase * > FVersionedNiagaraScriptWeakPtr::GetAllSourceScripts()
```

[Разбор связанной реализации](symbols-0375.md#sym-374576)

Комментарий исходника

```
Get all UNiagaraScriptSourceBase of this subscriber.
```

<a id="sym-365735"></a>

## FVersionedNiagaraScriptWeakPtr::GetSourceObjectPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1504 · prototype

```
FString FVersionedNiagaraScriptWeakPtr::GetSourceObjectPathName() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374577)

Комментарий исходника

```
Get the path to the UObject of this subscriber.
```

<a id="sym-365736"></a>

## FVersionedNiagaraScriptWeakPtr::Pin

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1507 · prototype

```
const FVersionedNiagaraScript FVersionedNiagaraScriptWeakPtr::Pin() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374574)

<a id="sym-365737"></a>

## FVersionedNiagaraScriptWeakPtr::Pin

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScript.h, строка 1508 · prototype

```
FVersionedNiagaraScript FVersionedNiagaraScriptWeakPtr::Pin()
```

[Разбор связанной реализации](symbols-0375.md#sym-374575)

<a id="sym-365738"></a>

## FNiagaraEventHandlingInfo::FNiagaraEventHandlingInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 33 · function

```
FNiagaraEventHandlingInfo::FNiagaraEventHandlingInfo()
```

AST · строки 33–38

```
34 Инициализирует — : TotalSpawnCount(0) , EventData(nullptr) , SourceEmitterName(NAME_None)
37 Пустое тело функции.
```

<a id="sym-365739"></a>

## FNiagaraEventHandlingInfo::~FNiagaraEventHandlingInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 40 · function

```
FNiagaraEventHandlingInfo::~FNiagaraEventHandlingInfo()
```

Передаёт управление SetEventData с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SetEventData(nullptr)
```

<a id="sym-365740"></a>

## FNiagaraEventHandlingInfo::SetEventData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 45 · function

```
void FNiagaraEventHandlingInfo::SetEventData(FNiagaraDataBuffer * InEventData)
```

Выполняет присваивание EventData из InEventData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в EventData значение InEventData
```

<a id="sym-365741"></a>

## FNiagaraDataSetExecutionInfo::FNiagaraDataSetExecutionInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 60 · function

```
FNiagaraDataSetExecutionInfo::FNiagaraDataSetExecutionInfo()
```

AST · строки 60–67

```
61 Инициализирует — : DataSet(nullptr) , Input(nullptr) , StartInstance(0) , bUpdateInstanceCount(false)
66 Вызывает Reset()
```

<a id="sym-365742"></a>

## FNiagaraDataSetExecutionInfo::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 70 · function

```
void FNiagaraDataSetExecutionInfo::Init(FNiagaraDataSet * InDataSet,FNiagaraDataBuffer * InInput,int32 InStartInstance,bool bInUpdateInstanceCount)
```

AST · строки 70–79

```
72 Записывает в DataSet значение InDataSet
73 Записывает в Input значение InInput
74 Записывает в StartInstance значение InStartInstance
75 Записывает в bUpdateInstanceCount значение bInUpdateInstanceCount
77 Вызывает check(DataSet)
78 Вызывает check(Input == nullptr || DataSet == Input->GetOwner())
```

<a id="sym-365743"></a>

## FNiagaraDataSetExecutionInfo::~FNiagaraDataSetExecutionInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 81 · function

```
FNiagaraDataSetExecutionInfo::~FNiagaraDataSetExecutionInfo()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Reset()
```

<a id="sym-365744"></a>

## FNiagaraDataSetExecutionInfo::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 86 · function

```
void FNiagaraDataSetExecutionInfo::Reset()
```

AST · строки 86–92

```
88 Записывает в DataSet значение nullptr
89 Записывает в Input значение nullptr
90 Записывает в StartInstance значение INDEX_NONE
91 Записывает в bUpdateInstanceCount значение false
```

<a id="sym-365745"></a>

## FNiagaraDataSetExecutionInfo::GetOutput

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 94 · function

```
FNiagaraDataBuffer * FNiagaraDataSetExecutionInfo::GetOutput() const
```

Возвращает результат DataSet->GetDestinationData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает DataSet->GetDestinationData()
```

<a id="sym-365746"></a>

## FScriptExecutionConstantBufferTable::Reset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 109 · function

```
void FScriptExecutionConstantBufferTable::Reset(int32 ResetSize)
```

AST · строки 109–113

```
111 Вызывает Buffers.Reset(ResetSize)
112 Вызывает BufferSizes.Reset(ResetSize)
```

<a id="sym-365747"></a>

## FScriptExecutionConstantBufferTable::AddTypedBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 116 · function

```
void FScriptExecutionConstantBufferTable::AddTypedBuffer(const T & Buffer)
```

AST · строки 116–120

```
118 Вызывает Buffers.Add(reinterpret_cast<const uint8*>(&Buffer))
119 Вызывает BufferSizes.Add(sizeof(T))
```

<a id="sym-365748"></a>

## FScriptExecutionConstantBufferTable::AddRawBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 122 · function

```
void FScriptExecutionConstantBufferTable::AddRawBuffer(const uint8 * BufferData,int32 BufferSize)
```

AST · строки 122–126

```
124 Вызывает Buffers.Add(BufferData)
125 Вызывает BufferSizes.Add(BufferSize)
```

<a id="sym-365749"></a>

## FNiagaraScriptExecutionContextBase::CreateStatScopeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 164 · prototype

```
void FNiagaraScriptExecutionContextBase::CreateStatScopeData()
```

[Разбор связанной реализации](symbols-0375.md#sym-374649)

<a id="sym-365750"></a>

## FNiagaraScriptExecutionContextBase::ReportStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 165 · prototype

```
TMap<TStatIdData const *,float> FNiagaraScriptExecutionContextBase::ReportStats()
```

[Разбор связанной реализации](symbols-0375.md#sym-374650)

<a id="sym-365751"></a>

## FNiagaraScriptExecutionContextBase::FNiagaraScriptExecutionContextBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 170 · prototype

```
FNiagaraScriptExecutionContextBase::FNiagaraScriptExecutionContextBase()
```

[Разбор связанной реализации](symbols-0375.md#sym-374643)

<a id="sym-365752"></a>

## FNiagaraScriptExecutionContextBase::~FNiagaraScriptExecutionContextBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 171 · prototype

```
FNiagaraScriptExecutionContextBase::~FNiagaraScriptExecutionContextBase()
```

[Разбор связанной реализации](symbols-0375.md#sym-374644)

<a id="sym-365753"></a>

## FNiagaraScriptExecutionContextBase::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 173 · prototype

```
bool FNiagaraScriptExecutionContextBase::Init(FNiagaraSystemInstance * Instance,UNiagaraScript * InScript,TSharedPtr<const FNiagaraScriptRuntimeData> InScriptRuntimeData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374645)

<a id="sym-365754"></a>

## FNiagaraScriptExecutionContextBase::InitDITickLists

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 174 · prototype

```
void FNiagaraScriptExecutionContextBase::InitDITickLists(class FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0375.md#sym-374646)

<a id="sym-365755"></a>

## FNiagaraScriptExecutionContextBase::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 175 · prototype

```
bool FNiagaraScriptExecutionContextBase::Tick(class FNiagaraSystemInstance * Instance,ENiagaraSimTarget SimTarget)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365756"></a>

## FNiagaraScriptExecutionContextBase::Execute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 176 · prototype

```
bool FNiagaraScriptExecutionContextBase::Execute(class FNiagaraSystemInstance * Instance,float DeltaSeconds,uint32 NumInstances,const FScriptExecutionConstantBufferTable & ConstantBufferTable)
```

[Разбор связанной реализации](symbols-0375.md#sym-374653)

<a id="sym-365757"></a>

## FNiagaraScriptExecutionContextBase::BindData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 178 · prototype

```
void FNiagaraScriptExecutionContextBase::BindData(int32 Index,FNiagaraDataSet & DataSet,int32 StartInstance,bool bUpdateInstanceCounts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374647)

<a id="sym-365758"></a>

## FNiagaraScriptExecutionContextBase::BindData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 179 · prototype

```
void FNiagaraScriptExecutionContextBase::BindData(int32 Index,FNiagaraDataBuffer * Input,int32 StartInstance,bool bUpdateInstanceCounts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374648)

<a id="sym-365759"></a>

## FNiagaraScriptExecutionContextBase::GetDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 181 · function

```
const TArray<UNiagaraDataInterface * > & FNiagaraScriptExecutionContextBase::GetDataInterfaces() const
```

Возвращает результат Parameters.GetDataInterfaces без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181–181

```
181 Возвращает Parameters.GetDataInterfaces()
```

<a id="sym-365760"></a>

## FNiagaraScriptExecutionContextBase::GetScriptLiterals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 183 · prototype

```
TArrayView<const uint8> FNiagaraScriptExecutionContextBase::GetScriptLiterals() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374655)

<a id="sym-365761"></a>

## FNiagaraScriptExecutionContextBase::GetNDIStageTickHander

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 185 · function

```
FNDIStageTickHandler & FNiagaraScriptExecutionContextBase::GetNDIStageTickHander()
```

Границы Ctags · строки 185–185

```
185 Возвращает DIStageTickHandler
```

<a id="sym-365762"></a>

## FNiagaraScriptExecutionContextBase::DirtyDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 187 · prototype

```
void FNiagaraScriptExecutionContextBase::DirtyDataInterfaces()
```

[Разбор связанной реализации](symbols-0375.md#sym-374656)

<a id="sym-365763"></a>

## FNiagaraScriptExecutionContextBase::PostTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 188 · prototype

```
void FNiagaraScriptExecutionContextBase::PostTick()
```

[Разбор связанной реализации](symbols-0375.md#sym-374658)

<a id="sym-365764"></a>

## FNiagaraScriptExecutionContextBase::BindSystemInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 191 · function

```
void FNiagaraScriptExecutionContextBase::BindSystemInstances(TArray<FNiagaraSystemInstance * > & InSystemInstances)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-365765"></a>

## FNiagaraScriptExecutionContextBase::GeneratePerInstanceDIFunctionTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 192 · function

```
bool FNiagaraScriptExecutionContextBase::GeneratePerInstanceDIFunctionTable(FNiagaraSystemInstance * Inst,TArray<struct FNiagaraPerInstanceDIFuncInfo> & OutFunctions)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–192

```
192 Возвращает true
```

<a id="sym-365766"></a>

## FNiagaraScriptExecutionContextBase::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 194 · function

```
const FNiagaraScriptRuntimeData * FNiagaraScriptExecutionContextBase::GetScriptRuntimeData() const
```

Возвращает результат ScriptRuntimeData.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает ScriptRuntimeData.Get()
```

<a id="sym-365767"></a>

## FNiagaraScriptExecutionContextBase::ExecuteInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 197 · prototype

```
bool FNiagaraScriptExecutionContextBase::ExecuteInternal(uint32 NumInstances,const FScriptExecutionConstantBufferTable & ConstantBufferTable)
```

[Разбор связанной реализации](symbols-0375.md#sym-374654)

<a id="sym-365768"></a>

## FNiagaraScriptExecutionContext::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 209 · prototype

```
bool FNiagaraScriptExecutionContext::Tick(class FNiagaraSystemInstance * Instance,ENiagaraSimTarget SimTarget)
```

[Разбор связанной реализации](symbols-0375.md#sym-374657)

<a id="sym-365769"></a>

## FNiagaraSystemScriptExecutionContext::FNiagaraSystemScriptExecutionContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 242 · function

```
FNiagaraSystemScriptExecutionContext::FNiagaraSystemScriptExecutionContext(ENiagaraSystemSimulationScript InScriptType)
```

AST · строки 242–242

```
242 Инициализирует — : SystemInstances(nullptr)
242 Записывает в ScriptType значение InScriptType
```

<a id="sym-365770"></a>

## FNiagaraSystemScriptExecutionContext::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 244 · prototype

```
bool FNiagaraSystemScriptExecutionContext::Init(FNiagaraSystemInstance * Instance,UNiagaraScript * InScript,TSharedPtr<const FNiagaraScriptRuntimeData> InScriptRuntimeData)
```

[Разбор связанной реализации](symbols-0375.md#sym-374660)

<a id="sym-365771"></a>

## FNiagaraSystemScriptExecutionContext::Tick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 245 · prototype

```
bool FNiagaraSystemScriptExecutionContext::Tick(FNiagaraSystemInstance * Instance,ENiagaraSimTarget SimTarget)
```

[Разбор связанной реализации](symbols-0375.md#sym-374661)

<a id="sym-365772"></a>

## FNiagaraSystemScriptExecutionContext::Execute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 246 · prototype

```
bool FNiagaraSystemScriptExecutionContext::Execute(FNiagaraSystemInstance * Instance,float DeltaSeconds,uint32 NumInstances,const FScriptExecutionConstantBufferTable & ConstantBufferTable)
```

[Разбор связанной реализации](symbols-0375.md#sym-374663)

<a id="sym-365773"></a>

## FNiagaraSystemScriptExecutionContext::BindSystemInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 248 · function

```
void FNiagaraSystemScriptExecutionContext::BindSystemInstances(TArray<FNiagaraSystemInstance * > & InSystemInstances)
```

AST · строки 248–248

```
248 Записывает в SystemInstances значение &InSystemInstances
```

<a id="sym-365774"></a>

## FNiagaraSystemScriptExecutionContext::GeneratePerInstanceDIFunctionTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptExecutionContext.h, строка 251 · prototype

```
bool FNiagaraSystemScriptExecutionContext::GeneratePerInstanceDIFunctionTable(FNiagaraSystemInstance * Inst,TArray<FNiagaraPerInstanceDIFuncInfo> & OutFunctions)
```

[Разбор связанной реализации](symbols-0375.md#sym-374664)

Комментарий исходника

```
Generates a table of DI calls unique to the passed system instance. These are then accesss inside the PerInstanceFunctionHook.
```

<a id="sym-365775"></a>

## FNiagaraScriptHighlight::FNiagaraScriptHighlight

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptHighlight.h, строка 12 · prototype

```
FNiagaraScriptHighlight::FNiagaraScriptHighlight()
```

[Разбор связанной реализации](symbols-0375.md#sym-374678)

<a id="sym-365776"></a>

## FNiagaraScriptHighlight::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptHighlight.h, строка 14 · prototype

```
bool FNiagaraScriptHighlight::IsValid() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374679)

<a id="sym-365777"></a>

## FNiagaraScriptHighlight::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptHighlight.h, строка 22 · prototype

```
bool FNiagaraScriptHighlight::operator ==(const FNiagaraScriptHighlight & Other) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374680)

<a id="sym-365778"></a>

## FNiagaraScriptHighlight::ArrayToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptHighlight.h, строка 25 · prototype

```
void FNiagaraScriptHighlight::ArrayToJson(const TArray<FNiagaraScriptHighlight> & InHighlights,FString & OutJson)
```

[Разбор связанной реализации](symbols-0375.md#sym-374681)

<a id="sym-365779"></a>

## FNiagaraScriptHighlight::JsonToArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptHighlight.h, строка 26 · prototype

```
void FNiagaraScriptHighlight::JsonToArray(const FString & InJson,TArray<FNiagaraScriptHighlight> & OutHighlights)
```

[Разбор связанной реализации](symbols-0375.md#sym-374682)

<a id="sym-365780"></a>

## FNiagaraCompileRequestDataBase::~FNiagaraCompileRequestDataBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 44 · prototype

```
FNiagaraCompileRequestDataBase::~FNiagaraCompileRequestDataBase()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365781"></a>

## FNiagaraCompileRequestDataBase::GatherPreCompiledVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 45 · prototype

```
void FNiagaraCompileRequestDataBase::GatherPreCompiledVariables(const FString & InNamespaceFilter,TArray<FNiagaraVariable> & OutVars) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365782"></a>

## FNiagaraCompileRequestDataBase::GetDependentRequestCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 46 · prototype

```
int32 FNiagaraCompileRequestDataBase::GetDependentRequestCount() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365783"></a>

## FNiagaraCompileRequestDataBase::GetDependentRequest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 47 · prototype

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> FNiagaraCompileRequestDataBase::GetDependentRequest(int32 Index)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365784"></a>

## FNiagaraCompileRequestDataBase::GetDependentRequest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 48 · prototype

```
const FNiagaraCompileRequestDataBase * FNiagaraCompileRequestDataBase::GetDependentRequest(int32 Index) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365785"></a>

## FNiagaraCompileRequestDataBase::ResolveEmitterAlias

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 49 · prototype

```
FName FNiagaraCompileRequestDataBase::ResolveEmitterAlias(FName VariableName) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365786"></a>

## FNiagaraCompileRequestDataBase::GetUseRapidIterationParams

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 50 · prototype

```
bool FNiagaraCompileRequestDataBase::GetUseRapidIterationParams() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365787"></a>

## FNiagaraCompileRequestDataBase::GetDisableDebugSwitches

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 51 · prototype

```
bool FNiagaraCompileRequestDataBase::GetDisableDebugSwitches() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365788"></a>

## FNiagaraCompileRequestDuplicateDataBase::~FNiagaraCompileRequestDuplicateDataBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 58 · prototype

```
FNiagaraCompileRequestDuplicateDataBase::~FNiagaraCompileRequestDuplicateDataBase()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365789"></a>

## FNiagaraCompileRequestDuplicateDataBase::IsDuplicateDataFor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 59 · prototype

```
bool FNiagaraCompileRequestDuplicateDataBase::IsDuplicateDataFor(UNiagaraSystem * InSystem,UNiagaraEmitter * InEmitter,UNiagaraScript * InScript) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365790"></a>

## FNiagaraCompileRequestDuplicateDataBase::GetDuplicatedObjects

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 60 · prototype

```
void FNiagaraCompileRequestDuplicateDataBase::GetDuplicatedObjects(TArray<UObject * > & Objects)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365791"></a>

## FNiagaraCompileRequestDuplicateDataBase::GetObjectNameMap

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 61 · prototype

```
const TMap<FName,UNiagaraDataInterface * > & FNiagaraCompileRequestDuplicateDataBase::GetObjectNameMap()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365792"></a>

## FNiagaraCompileRequestDuplicateDataBase::GetScriptSource

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 62 · prototype

```
const UNiagaraScriptSourceBase * FNiagaraCompileRequestDuplicateDataBase::GetScriptSource() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365793"></a>

## FNiagaraCompileRequestDuplicateDataBase::GetDependentRequestCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 63 · prototype

```
int32 FNiagaraCompileRequestDuplicateDataBase::GetDependentRequestCount() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365794"></a>

## FNiagaraCompileRequestDuplicateDataBase::GetDependentRequest

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 64 · prototype

```
TSharedPtr<FNiagaraCompileRequestDuplicateDataBase,ESPMode::ThreadSafe> FNiagaraCompileRequestDuplicateDataBase::GetDependentRequest(int32 Index)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365795"></a>

## FNiagaraCompileRequestDuplicateDataBase::ReleaseCompilationCopies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 65 · prototype

```
void FNiagaraCompileRequestDuplicateDataBase::ReleaseCompilationCopies()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-365796"></a>

## FNiagaraCompileOptions::FNiagaraCompileOptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 77 · function

```
FNiagaraCompileOptions::FNiagaraCompileOptions()
```

AST · строки 77–79

```
77 Инициализирует — : TargetUsage(ENiagaraScriptUsage::Function), TargetUsageBitmask(0)
78 Пустое тело функции.
```

<a id="sym-365797"></a>

## FNiagaraCompileOptions::FNiagaraCompileOptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 81 · function

```
FNiagaraCompileOptions::FNiagaraCompileOptions(ENiagaraScriptUsage InTargetUsage,FGuid InTargetUsageId,int32 InTargetUsageBitmask,const FString & InPathName,const FString & InFullName,const FString & InName)
```

AST · строки 81–84

```
82 Инициализирует — : TargetUsage(InTargetUsage), TargetUsageId(InTargetUsageId), PathName(InPathName), FullName(InFullName), Name(InName), TargetUsageBitmask(InTargetUsageBitmask)
83 Пустое тело функции.
```

<a id="sym-365798"></a>

## FNiagaraCompileOptions::GetFullName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 86 · function

```
const FString & FNiagaraCompileOptions::GetFullName() const
```

Границы Ctags · строки 86–86

```
86 Возвращает FullName
```

<a id="sym-365799"></a>

## FNiagaraCompileOptions::GetName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 87 · function

```
const FString & FNiagaraCompileOptions::GetName() const
```

Границы Ctags · строки 87–87

```
87 Возвращает Name
```

<a id="sym-365800"></a>

## FNiagaraCompileOptions::GetPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 88 · function

```
const FString & FNiagaraCompileOptions::GetPathName() const
```

Границы Ctags · строки 88–88

```
88 Возвращает PathName
```

<a id="sym-365801"></a>

## FNiagaraCompileOptions::GetTargetUsageBitmask

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 89 · function

```
int32 FNiagaraCompileOptions::GetTargetUsageBitmask() const
```

AST · строки 89–89

```
89 Возвращает TargetUsageBitmask
```

<a id="sym-365802"></a>

## FNiagaraCompileOptions::SetCpuScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 91 · function

```
void FNiagaraCompileOptions::SetCpuScript()
```

Передаёт управление AdditionalDefines.AddUnique с аргументами CpuScriptDefine. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает AdditionalDefines.AddUnique(CpuScriptDefine)
```

<a id="sym-365803"></a>

## FNiagaraCompileOptions::SetGpuScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 92 · function

```
void FNiagaraCompileOptions::SetGpuScript()
```

Передаёт управление AdditionalDefines.AddUnique с аргументами GpuScriptDefine. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает AdditionalDefines.AddUnique(GpuScriptDefine)
```

<a id="sym-365804"></a>

## FNiagaraCompileOptions::IsCpuScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 94 · function

```
bool FNiagaraCompileOptions::IsCpuScript() const
```

Возвращает результат AdditionalDefines.Contains с аргументами CpuScriptDefine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает AdditionalDefines.Contains(CpuScriptDefine)
```

<a id="sym-365805"></a>

## FNiagaraCompileOptions::IsGpuScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 95 · function

```
bool FNiagaraCompileOptions::IsGpuScript() const
```

Возвращает результат AdditionalDefines.Contains с аргументами GpuScriptDefine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает AdditionalDefines.Contains(GpuScriptDefine)
```

<a id="sym-365806"></a>

## UNiagaraScriptSourceBase::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 114 · prototype

```
UNiagaraScriptSourceBase::DECLARE_MULTICAST_DELEGATE(FOnChanged)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-365807"></a>

## UNiagaraScriptSourceBase::IsEditorOnly

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 120 · function

```
bool UNiagaraScriptSourceBase::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–120

```
120 Возвращает true
```

<a id="sym-365808"></a>

## UNiagaraScriptSourceBase::IsSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 123 · function

```
bool UNiagaraScriptSourceBase::IsSynchronized(const FGuid & InChangeId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-365809"></a>

## UNiagaraScriptSourceBase::MarkNotSynchronized

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 126 · function

```
void UNiagaraScriptSourceBase::MarkNotSynchronized(FString Reason)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-365810"></a>

## UNiagaraScriptSourceBase::GetChangeID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 128 · function

```
FGuid UNiagaraScriptSourceBase::GetChangeID()
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает FGuid()
```

<a id="sym-365811"></a>

## UNiagaraScriptSourceBase::RegisterVMCompilationIdDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 130 · function

```
void UNiagaraScriptSourceBase::RegisterVMCompilationIdDependencies(FNiagaraScriptHashCollector & Collector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-365812"></a>

## UNiagaraScriptSourceBase::ComputeVMCompilationId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 131 · function

```
void UNiagaraScriptSourceBase::ComputeVMCompilationId(FNiagaraVMExecutableDataId & Id,FNiagaraScriptHashCollector & HashCollector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

Границы Ctags · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-365813"></a>

## UNiagaraScriptSourceBase::RefreshGraphCompileId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 135 · function

```
void UNiagaraScriptSourceBase::RefreshGraphCompileId()
```

Границы Ctags · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-365814"></a>

## UNiagaraScriptSourceBase::ReportAnalyticsData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 136 · function

```
void UNiagaraScriptSourceBase::ReportAnalyticsData(FNiagaraScriptSourceAnalytics & InData) const
```

Границы Ctags · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-365815"></a>

## UNiagaraScriptSourceBase::ComputeObjectNameMap

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 139 · function

```
TMap<FName,UNiagaraDataInterface * > UNiagaraScriptSourceBase::ComputeObjectNameMap(UNiagaraSystem & System,ENiagaraScriptUsage Usage,FGuid UsageId,FString EmitterUniqueName) const
```

AST · строки 139–139

```
139 Возвращает TMap<FName, UNiagaraDataInterface*>()
```

<a id="sym-365816"></a>

## UNiagaraScriptSourceBase::GetCompileBaseId

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 141 · function

```
FGuid UNiagaraScriptSourceBase::GetCompileBaseId(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает FGuid()
```

<a id="sym-365817"></a>

## UNiagaraScriptSourceBase::GetCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 143 · function

```
FNiagaraCompileHash UNiagaraScriptSourceBase::GetCompileHash(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

Возвращает результат FNiagaraCompileHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает FNiagaraCompileHash()
```

<a id="sym-365818"></a>

## UNiagaraScriptSourceBase::PreCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 146 · function

```
TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe> UNiagaraScriptSourceBase::PreCompile(UNiagaraEmitter * Emitter,const TArray<FNiagaraVariable> & EncounterableVariables,TArray<TSharedPtr<FNiagaraCompileRequestDataBase,ESPMode::ThreadSafe>> & ReferencedCompileRequests,bool bClearErrors=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 146–146

```
146 Возвращает nullptr
```

<a id="sym-365819"></a>

## UNiagaraScriptSourceBase::PostLoadFromEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 152 · function

```
void UNiagaraScriptSourceBase::PostLoadFromEmitter(FVersionedNiagaraEmitter OwningEmitter)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-365820"></a>

## UNiagaraScriptSourceBase::AddModuleIfMissing

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 155 · function

```
bool UNiagaraScriptSourceBase::AddModuleIfMissing(FString ModulePath,ENiagaraScriptUsage Usage,bool & bOutFoundModule)
```

AST · строки 155–155

```
155 Записывает в bOutFoundModule значение false
155 Возвращает false
```

<a id="sym-365821"></a>

## UNiagaraScriptSourceBase::MigrateParameterDataToHierarchyRoot

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 157 · function

```
void UNiagaraScriptSourceBase::MigrateParameterDataToHierarchyRoot(FVersionedNiagaraScriptData & OwnerData)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-365822"></a>

## UNiagaraScriptSourceBase::CleanUpOldAndInitializeNewRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 159 · function

```
void UNiagaraScriptSourceBase::CleanUpOldAndInitializeNewRapidIterationParameters(const FVersionedNiagaraEmitter & Emitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FNiagaraParameterStore & RapidIterationParameters) const
```

AST · строки 159–159

```
159 Вызывает checkf(false, TEXT("Not implemented"))
```

<a id="sym-365823"></a>

## UNiagaraScriptSourceBase::OnChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 161 · function

```
FOnChanged & UNiagaraScriptSourceBase::OnChanged()
```

Границы Ctags · строки 161–161

```
161 Возвращает OnChangedDelegate
```

<a id="sym-365824"></a>

## UNiagaraScriptSourceBase::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 163 · function

```
void UNiagaraScriptSourceBase::ForceGraphToRecompileOnNextCheck()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-365825"></a>

## UNiagaraScriptSourceBase::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 165 · function

```
void UNiagaraScriptSourceBase::RefreshFromExternalChanges()
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-365826"></a>

## UNiagaraScriptSourceBase::CollectDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 167 · function

```
void UNiagaraScriptSourceBase::CollectDataInterfaces(TArray<const UNiagaraDataInterfaceBase * > & DataInterfaces) const
```

Границы Ctags · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-365827"></a>

## UNiagaraScriptSourceBase::SynchronizeGraphParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 177 · function

```
void UNiagaraScriptSourceBase::SynchronizeGraphParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitionsBase * > TargetDefinitions,const TArray<UNiagaraParameterDefinitionsBase * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

Границы Ctags · строки 177–183

```
183 Пустое тело функции.
```

<a id="sym-365828"></a>

## UNiagaraScriptSourceBase::RenameGraphAssignmentAndSetNodePins

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 188 · function

```
void UNiagaraScriptSourceBase::RenameGraphAssignmentAndSetNodePins(const FName OldName,const FName NewName)
```

Границы Ctags · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-365829"></a>

## UNiagaraScriptSourceBase::GetLinkedPositionTypeInputs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 192 · function

```
void UNiagaraScriptSourceBase::GetLinkedPositionTypeInputs(const TArray<FNiagaraVariable> & ParametersToCheck,TSet<FNiagaraVariable> & OutLinkedParameters)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-365830"></a>

## UNiagaraScriptSourceBase::ChangedLinkedInputTypes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 193 · function

```
void UNiagaraScriptSourceBase::ChangedLinkedInputTypes(const FNiagaraVariable & ParametersToCheck,const FNiagaraTypeDefinition & NewType)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-365831"></a>

## UNiagaraScriptSourceBase::ReplaceScriptReferences

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraScriptSourceBase.h, строка 194 · function

```
void UNiagaraScriptSourceBase::ReplaceScriptReferences(UNiagaraScript * OldScript,UNiagaraScript * NewScript)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-365832"></a>

## FNiagaraSimCacheCreateParameters::CreateForDebugging

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 137 · prototype

```
FNiagaraSimCacheCreateParameters FNiagaraSimCacheCreateParameters::CreateForDebugging()
```

[Разбор связанной реализации](symbols-0375.md#sym-374699)

Комментарий исходника

```
Helper function to setup the parameters for capturing a cache for debugging
```

<a id="sym-365833"></a>

## FNiagaraSimCacheDataBuffers::SetupForWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 163 · prototype

```
void FNiagaraSimCacheDataBuffers::SetupForWrite(const FNiagaraSimCacheDataBuffersLayout & CacheLayout)
```

[Разбор связанной реализации](symbols-0375.md#sym-374707)

<a id="sym-365834"></a>

## FNiagaraSimCacheDataBuffers::SetupForRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 164 · prototype

```
bool FNiagaraSimCacheDataBuffers::SetupForRead(const FNiagaraSimCacheDataBuffersLayout & CacheLayout)
```

[Разбор связанной реализации](symbols-0375.md#sym-374708)

<a id="sym-365835"></a>

## FNiagaraSimCacheDataBuffers::SerializeAsArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 166 · prototype

```
bool FNiagaraSimCacheDataBuffers::SerializeAsArray(FArchive & Ar,UObject * OwnerObject,const FNiagaraSimCacheDataBuffersLayout & CacheLayout)
```

[Разбор связанной реализации](symbols-0375.md#sym-374709)

<a id="sym-365836"></a>

## FNiagaraSimCacheDataBuffers::SerializeAsBulkData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 167 · prototype

```
bool FNiagaraSimCacheDataBuffers::SerializeAsBulkData(FArchive & Ar,UObject * OwnerObject,const FNiagaraSimCacheDataBuffersLayout & CacheLayout)
```

[Разбор связанной реализации](symbols-0375.md#sym-374710)

<a id="sym-365837"></a>

## FNiagaraSimCacheDataBuffers::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 169 · prototype

```
bool FNiagaraSimCacheDataBuffers::operator ==(const FNiagaraSimCacheDataBuffers & Other) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374711)

<a id="sym-365838"></a>

## FNiagaraSimCacheDataBuffers::operator !=

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 170 · prototype

```
bool FNiagaraSimCacheDataBuffers::operator !=(const FNiagaraSimCacheDataBuffers & Other) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374712)

<a id="sym-365839"></a>

## FNiagaraSimCacheVariable::operator ==

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 251 · prototype

```
bool FNiagaraSimCacheVariable::operator ==(const FNiagaraSimCacheVariable & Other) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374700)

<a id="sym-365840"></a>

## FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 284 · prototype

```
FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping()
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365841"></a>

## FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 285 · function

```
FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping(uint16 InComponentFrom,uint16 InComponentTo,FVariableCopyFunction InCopyFunc)
```

AST · строки 285–292

```
286 Инициализирует — : CurrComponentFrom(InComponentFrom) , PrevComponentFrom(InComponentFrom) , CurrComponentTo(InComponentTo) , PrevComponentTo(InComponentTo) , CopyFunc(InCopyFunc)
291 Пустое тело функции.
```

<a id="sym-365842"></a>

## FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 293 · function

```
FNiagaraSimCacheDataBuffersLayout::FVariableCopyMapping::FVariableCopyMapping(uint16 InCurrComponentFrom,uint16 InPrevComponentFrom,uint16 InCurrComponentTo,uint16 InPrevComponentTo,FVariableCopyFunction InCopyFunc)
```

AST · строки 293–300

```
294 Инициализирует — : CurrComponentFrom(InCurrComponentFrom) , PrevComponentFrom(InPrevComponentFrom) , CurrComponentTo(InCurrComponentTo) , PrevComponentTo(InPrevComponentTo) , CopyFunc(InCopyFunc)
299 Пустое тело функции.
```

<a id="sym-365843"></a>

## FNiagaraSimCacheDataBuffersLayout::IsLayoutValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 361 · function

```
bool FNiagaraSimCacheDataBuffersLayout::IsLayoutValid() const
```

AST · строки 361–361

```
361 Возвращает !LayoutName.IsNone()
```

<a id="sym-365844"></a>

## FNiagaraSimCacheDataBuffersLayout::IndexOfCacheVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 362 · prototype

```
int32 FNiagaraSimCacheDataBuffersLayout::IndexOfCacheVariable(const FNiagaraVariableBase & InVariable) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374702)

<a id="sym-365845"></a>

## FNiagaraSimCacheDataBuffersLayout::FindCacheVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 363 · prototype

```
const FNiagaraSimCacheVariable * FNiagaraSimCacheDataBuffersLayout::FindCacheVariable(const FNiagaraVariableBase & InVariable) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374704)

<a id="sym-365846"></a>

## FNiagaraSimCacheFeedbackContext::FNiagaraSimCacheFeedbackContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 380 · prototype

```
FNiagaraSimCacheFeedbackContext::FNiagaraSimCacheFeedbackContext()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365847"></a>

## FNiagaraSimCacheFeedbackContext::FNiagaraSimCacheFeedbackContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 381 · function

```
FNiagaraSimCacheFeedbackContext::FNiagaraSimCacheFeedbackContext(bool bInAutoLogIssues)
```

AST · строки 381–381

```
381 Инициализирует — : bAutoLogIssues(bInAutoLogIssues)
381 Пустое тело функции.
```

<a id="sym-365848"></a>

## FNiagaraSimCacheFeedbackContext::~FNiagaraSimCacheFeedbackContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 382 · prototype

```
FNiagaraSimCacheFeedbackContext::~FNiagaraSimCacheFeedbackContext()
```

[Разбор связанной реализации](symbols-0375.md#sym-374701)

<a id="sym-365849"></a>

## UNiagaraSimCache::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 411 · prototype

```
UNiagaraSimCache::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCacheBeginWrite,UNiagaraSimCache *)
```

Явное объявление · строки 411–411

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCacheBeginWrite,UNiagaraSimCache *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365850"></a>

## UNiagaraSimCache::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 418 · prototype

```
void UNiagaraSimCache::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0375.md#sym-374714)

Комментарий исходника

```
UObject Interface
```

<a id="sym-365851"></a>

## UNiagaraSimCache::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 419 · prototype

```
bool UNiagaraSimCache::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374715)

<a id="sym-365852"></a>

## UNiagaraSimCache::GetCacheGuid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 423 · function

```
const FGuid & UNiagaraSimCache::GetCacheGuid() const
```

Границы Ctags · строки 423–423

```
423 Возвращает CacheGuid
```

<a id="sym-365853"></a>

## UNiagaraSimCache::SetCacheGuid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 425 · function

```
void UNiagaraSimCache::SetCacheGuid(const FGuid & InGuid)
```

Выполняет присваивание CacheGuid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–425

```
425 Записывает в CacheGuid значение InGuid
```

<a id="sym-365854"></a>

## UNiagaraSimCache::GetSystemAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 428 · function

```
TSoftObjectPtr<UNiagaraSystem> UNiagaraSimCache::GetSystemAsset() const
```

AST · строки 428–428

```
428 Возвращает SoftNiagaraSystem
```

<a id="sym-365855"></a>

## UNiagaraSimCache::IsCacheValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 432 · function

```
bool UNiagaraSimCache::IsCacheValid() const
```

AST · строки 432–432

```
432 Возвращает SoftNiagaraSystem.IsNull() == false
```

<a id="sym-365856"></a>

## UNiagaraSimCache::IsEmpty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 436 · function

```
bool UNiagaraSimCache::IsEmpty() const
```

AST · строки 436–436

```
436 Возвращает !IsCacheValid()
```

<a id="sym-365857"></a>

## UNiagaraSimCache::GetAttributeCaptureMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 440 · function

```
ENiagaraSimCacheAttributeCaptureMode UNiagaraSimCache::GetAttributeCaptureMode() const
```

AST · строки 440–440

```
440 Возвращает CreateParameters.AttributeCaptureMode
```

<a id="sym-365858"></a>

## UNiagaraSimCache::IsRebaseEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 443 · function

```
bool UNiagaraSimCache::IsRebaseEnabled() const
```

AST · строки 443–443

```
443 Возвращает CreateParameters.bAllowRebasing
```

<a id="sym-365859"></a>

## UNiagaraSimCache::BeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 445 · prototype

```
bool UNiagaraSimCache::BeginWrite(FNiagaraSimCacheCreateParameters InCreateParameters,UNiagaraComponent * NiagaraComponent)
```

[Разбор связанной реализации](symbols-0375.md#sym-374716)

<a id="sym-365860"></a>

## UNiagaraSimCache::BeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 446 · prototype

```
bool UNiagaraSimCache::BeginWrite(FNiagaraSimCacheCreateParameters InCreateParameters,UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheFeedbackContext & FeedbackContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374717)

<a id="sym-365861"></a>

## UNiagaraSimCache::BeginAppend

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 448 · prototype

```
bool UNiagaraSimCache::BeginAppend(FNiagaraSimCacheCreateParameters InCreateParameters,UNiagaraComponent * NiagaraComponent)
```

[Разбор связанной реализации](symbols-0375.md#sym-374722)

<a id="sym-365862"></a>

## UNiagaraSimCache::BeginAppend

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 449 · prototype

```
bool UNiagaraSimCache::BeginAppend(FNiagaraSimCacheCreateParameters InCreateParameters,UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheFeedbackContext & FeedbackContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374723)

<a id="sym-365863"></a>

## UNiagaraSimCache::WriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 451 · prototype

```
bool UNiagaraSimCache::WriteFrame(UNiagaraComponent * NiagaraComponent)
```

[Разбор связанной реализации](symbols-0375.md#sym-374724)

<a id="sym-365864"></a>

## UNiagaraSimCache::WriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 452 · prototype

```
bool UNiagaraSimCache::WriteFrame(UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheFeedbackContext & FeedbackContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374725)

<a id="sym-365865"></a>

## UNiagaraSimCache::EndWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 454 · prototype

```
bool UNiagaraSimCache::EndWrite(bool bAllowAnalytics=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374727)

<a id="sym-365866"></a>

## UNiagaraSimCache::CanRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 456 · prototype

```
bool UNiagaraSimCache::CanRead(UNiagaraSystem * NiagaraSystem)
```

[Разбор связанной реализации](symbols-0375.md#sym-374730)

<a id="sym-365867"></a>

## UNiagaraSimCache::Read

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 457 · prototype

```
bool UNiagaraSimCache::Read(float TimeSeconds,FNiagaraSystemInstance * SystemInstance) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374734)

<a id="sym-365868"></a>

## UNiagaraSimCache::ReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 458 · prototype

```
bool UNiagaraSimCache::ReadFrame(int32 FrameIndex,float FrameFraction,FNiagaraSystemInstance * SystemInstance) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374735)

<a id="sym-365869"></a>

## UNiagaraSimCache::CanRunAsync

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 460 · function

```
bool UNiagaraSimCache::CanRunAsync() const
```

AST · строки 460–460

```
460 Возвращает bCanRunAsync
```

<a id="sym-365870"></a>

## UNiagaraSimCache::GetStartSeconds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 464 · function

```
float UNiagaraSimCache::GetStartSeconds() const
```

AST · строки 464–464

```
464 Возвращает StartSeconds
```

<a id="sym-365871"></a>

## UNiagaraSimCache::GetDurationSeconds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 467 · function

```
float UNiagaraSimCache::GetDurationSeconds() const
```

AST · строки 467–467

```
467 Возвращает DurationSeconds
```

<a id="sym-365872"></a>

## UNiagaraSimCache::GetNumFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 471 · function

```
int UNiagaraSimCache::GetNumFrames() const
```

Возвращает результат CacheFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–471

```
471 Возвращает CacheFrames.Num()
```

<a id="sym-365873"></a>

## UNiagaraSimCache::GetNumEmitters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 475 · function

```
int UNiagaraSimCache::GetNumEmitters() const
```

Возвращает результат CacheLayout.EmitterLayouts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает CacheLayout.EmitterLayouts.Num()
```

<a id="sym-365874"></a>

## UNiagaraSimCache::GetEmitterIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 478 · prototype

```
int UNiagaraSimCache::GetEmitterIndex(FName EmitterName) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374737)

Комментарий исходника

```
Get the emitter index from a name
```

<a id="sym-365875"></a>

## UNiagaraSimCache::GetSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 481 · prototype

```
UNiagaraSystem * UNiagaraSimCache::GetSystem(bool bLoadSynchronous=false)
```

[Разбор связанной реализации](symbols-0375.md#sym-374738)

Комментарий исходника

```
Get the system this cache is based on
```

<a id="sym-365876"></a>

## UNiagaraSimCache::GetEmitterName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 485 · function

```
FName UNiagaraSimCache::GetEmitterName(int32 EmitterIndex) const
```

AST · строки 485–485

```
485 Возвращает CacheLayout.EmitterLayouts.IsValidIndex(EmitterIndex) ? CacheLayout.EmitterLayouts[EmitterIndex].LayoutName : NAME_None
```

<a id="sym-365877"></a>

## UNiagaraSimCache::GetEmitterNames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 489 · prototype

```
TArray<FName> UNiagaraSimCache::GetEmitterNames() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374739)

Комментарий исходника

```
Returns a list of emitters we have captured in the SimCache.
```

<a id="sym-365878"></a>

## UNiagaraSimCache::HasStoredDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 492 · function

```
bool UNiagaraSimCache::HasStoredDataInterfaces() const
```

AST · строки 492–492

```
492 Возвращает !DataInterfaceStorage.IsEmpty()
```

<a id="sym-365879"></a>

## UNiagaraSimCache::GetStoredDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 495 · prototype

```
TArray<FNiagaraVariableBase> UNiagaraSimCache::GetStoredDataInterfaces() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374740)

Комментарий исходника

```
Returns a list of data interfaces we have captured in the SimCache.
```

<a id="sym-365880"></a>

## UNiagaraSimCache::GetDataInterfaceStorageObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 498 · prototype

```
const UObject * UNiagaraSimCache::GetDataInterfaceStorageObject(const FNiagaraVariableBase & DataInterface) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374741)

Комментарий исходника

```
Returns the actual data we have captured in the SimCache for the given data interface.
```

<a id="sym-365881"></a>

## UNiagaraSimCache::GetDebugData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 501 · function

```
const UNiagaraSimCacheDebugData * UNiagaraSimCache::GetDebugData() const
```

AST · строки 501–501

```
501 Возвращает DebugData
```

<a id="sym-365882"></a>

## UNiagaraSimCache::RemoveDebugData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 505 · prototype

```
void UNiagaraSimCache::RemoveDebugData()
```

[Разбор связанной реализации](symbols-0375.md#sym-374742)

Комментарий исходника

```
Remove the debug data from the cache
```

<a id="sym-365883"></a>

## UNiagaraSimCache::GetEmitterNumInstances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 512 · prototype

```
int UNiagaraSimCache::GetEmitterNumInstances(int32 EmitterIndex,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374743)

Комментарий исходника

```
Get number of active instances for the emitter at the given frame.
An EmitterIndex or INDEX_NONE will return information about the system instance.
```

<a id="sym-365884"></a>

## UNiagaraSimCache::ForEachEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 519 · prototype

```
void UNiagaraSimCache::ForEachEmitterAttribute(int32 EmitterIndex,TFunction<bool (const FNiagaraSimCacheVariable &)> Function) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374744)

Комментарий исходника

```
Runs a function for each attribute for the provided emitter index.
An EmitterIndex or INDEX_NONE will return information about the system instance.
Return true to continue iterating or false to stop
```

<a id="sym-365885"></a>

## UNiagaraSimCache::ReadAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 526 · prototype

```
void UNiagaraSimCache::ReadAttribute(TArray<float> & OutFloats,TArray<FFloat16> & OutHalfs,TArray<int32> & OutInts,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374745)

Комментарий исходника

```
Reads Niagara attributes by name from the cache frame and appends them into the relevant arrays.
When reading using this method the attributes for a FVector would come out as AoS rather than SoA so each component is wrote one by one
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365886"></a>

## UNiagaraSimCache::ReadIntAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 533 · prototype

```
void UNiagaraSimCache::ReadIntAttribute(TArray<int32> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374746)

Комментарий исходника

```
Reads Niagara int attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365887"></a>

## UNiagaraSimCache::ReadFloatAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 540 · prototype

```
void UNiagaraSimCache::ReadFloatAttribute(TArray<float> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374747)

Комментарий исходника

```
Reads Niagara float attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365888"></a>

## UNiagaraSimCache::ReadVector2Attribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 547 · prototype

```
void UNiagaraSimCache::ReadVector2Attribute(TArray<FVector2D> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374748)

Комментарий исходника

```
Reads Niagara Vec2 attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365889"></a>

## UNiagaraSimCache::ReadVectorAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 554 · prototype

```
void UNiagaraSimCache::ReadVectorAttribute(TArray<FVector> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374749)

Комментарий исходника

```
Reads Niagara Vec3 attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365890"></a>

## UNiagaraSimCache::ReadVector4Attribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 561 · prototype

```
void UNiagaraSimCache::ReadVector4Attribute(TArray<FVector4> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374750)

Комментарий исходника

```
Reads Niagara Vec4 attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365891"></a>

## UNiagaraSimCache::ReadColorAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 568 · prototype

```
void UNiagaraSimCache::ReadColorAttribute(TArray<FLinearColor> & OutValues,FName AttributeName=FName ("Color"),FName EmitterName=NAME_None,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374751)

Комментарий исходника

```
Reads Niagara Color attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365892"></a>

## UNiagaraSimCache::ReadIDAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 575 · prototype

```
void UNiagaraSimCache::ReadIDAttribute(TArray<FNiagaraID> & OutValues,FName AttributeName,FName EmitterName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374752)

Комментарий исходника

```
Reads Niagara ID attributes by name from the cache frame and appends them into the OutValues array.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365893"></a>

## UNiagaraSimCache::ReadPositionAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 584 · prototype

```
void UNiagaraSimCache::ReadPositionAttribute(TArray<FVector> & OutValues,FName AttributeName=FName ("Position"),FName EmitterName=NAME_None,bool bLocalSpaceToWorld=true,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374753)

Комментарий исходника

```
Reads Niagara Position attributes by name from the cache frame and appends them into the OutValues array.
Local space emitters provide data at local locations unless bLocalSpaceToWorld is true.
EmitterName - If left blank will return the system simulation attributes.
LocalSpaceToWorld - Caches are always stored in the emitters space, i.e. local or world space.  You can set this to false if you want the local position rather than the world position.
```

<a id="sym-365894"></a>

## UNiagaraSimCache::ReadPositionAttributeWithRebase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 593 · prototype

```
void UNiagaraSimCache::ReadPositionAttributeWithRebase(TArray<FVector> & OutValues,FTransform Transform,FName AttributeName=FName ("Position"),FName EmitterName=NAME_None,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374754)

Комментарий исходника

```
Reads Niagara Position attributes by name from the cache frame and appends them into the OutValues array.
All attributes read with this method will be re-based from the captured space into the provided transform space,
this will occur even if the cache was not captured with re-basing enabled.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365895"></a>

## UNiagaraSimCache::ReadQuatAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 602 · prototype

```
void UNiagaraSimCache::ReadQuatAttribute(TArray<FQuat> & OutValues,FName AttributeName=FName ("MeshOrientation"),FName EmitterName=NAME_None,bool bLocalSpaceToWorld=true,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374755)

Комментарий исходника

```
Reads Niagara Quaternion attributes by name from the cache frame and appends them into the OutValues array.
Local space emitters provide data at local rotation unless bLocalSpaceToWorld is true.
EmitterName - If left blank will return the system simulation attributes.
LocalSpaceToWorld - Caches are always stored in the emitters space, i.e. local or world space.  You can set this to false if you want the local Quat rather than the world Quat.
```

<a id="sym-365896"></a>

## UNiagaraSimCache::ReadQuatAttributeWithRebase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 611 · prototype

```
void UNiagaraSimCache::ReadQuatAttributeWithRebase(TArray<FQuat> & OutValues,FQuat Quat,FName AttributeName=FName ("MeshOrientation"),FName EmitterName=NAME_None,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374756)

Комментарий исходника

```
Reads Niagara Quaternion attributes by name from the cache frame and appends them into the OutValues array.
Only attributes that in the rebase list will be transform into the provided Quat space.  Therefore the cache
must be captured with rebasing enabled to have any impact.
EmitterName - If left blank will return the system simulation attributes.
```

<a id="sym-365897"></a>

## UNiagaraSimCache::ReadDataInterfaceAs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 618 · prototype

```
UObject * UNiagaraSimCache::ReadDataInterfaceAs(UClass * RequestedType,FName AttributeName,int FrameIndex=0) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374757)

Комментарий исходника

```
Reads data interface data from the cache as the requested type.
This method will return nullptr if the attribute does not exists or the requests type is not supported by the storage type.
```

<a id="sym-365898"></a>

## UNiagaraSimCache::ReadDataInterfaceAs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCache.h, строка 621 · function

```
T * UNiagaraSimCache::ReadDataInterfaceAs(FName AttributeName,int FrameIndex=0) const
```

AST · строки 621–621

```
621 Возвращает (T*)ReadDataInterfaceAs(T::StaticClass(), AttributeName, FrameIndex)
```

<a id="sym-365899"></a>

## FNiagaraSimCacheCapture::~FNiagaraSimCacheCapture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.cpp, строка 12 · function

```
FNiagaraSimCacheCapture::~FNiagaraSimCacheCapture()
```

AST · строки 12–18

```
14 Если (TickerHandle.IsValid())
16   Вызывает FinishCapture()
```

<a id="sym-365900"></a>

## FNiagaraSimCacheCapture::FinishCapture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.cpp, строка 20 · function

```
void FNiagaraSimCacheCapture::FinishCapture()
```

AST · строки 20–40

```
22 Если (TickerHandle.IsValid())
24   Вызывает FTSTicker::RemoveTicker(TickerHandle)
25   Вызывает TickerHandle.Reset()
28 Объявляет — UNiagaraSimCache* CaptureSimCache = WeakCaptureSimCache.Get();
29 Если ( CaptureSimCache != nullptr )
31   Вызывает CaptureSimCache->EndWrite()
36 Объявляет — FOnCaptureComplete LocalDelegate = MoveTemp(CaptureComplete);
37 Записывает в WeakCaptureComponent значение nullptr
39 Вызывает LocalDelegate.Broadcast(CaptureSimCache)
```

<a id="sym-365901"></a>

## FNiagaraSimCacheCapture::CaptureNiagaraSimCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.cpp, строка 42 · function

```
void FNiagaraSimCacheCapture::CaptureNiagaraSimCache(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheCaptureParameters InCaptureParameters)
```

AST · строки 42–86

```
44 Записывает в WeakCaptureSimCache значение SimCache
45 Записывает в WeakCaptureComponent значение NiagaraComponent
46 Записывает в CaptureParameters значение InCaptureParameters
47 Вызывает CaptureParameters.Sanitize()
48 Записывает в CaptureFrameCounter значение 0
49 Если (SimCache == nullptr || NiagaraComponent == nullptr)
51   Вызывает FinishCapture()
52   Завершает вызов без значения
55 Если (CaptureParameters.bAppendToSimCache)
57   Вызывает SimCache->BeginAppend(CreateParameters, NiagaraComponent)
59 Иначе
61   Вызывает SimCache->BeginWrite(CreateParameters, NiagaraComponent)
65 Если (CaptureParameters.bCaptureAllFramesImmediatly)
67   Цикл с условием — while (WeakCaptureComponent != nullptr && NiagaraComponent != nullptr)
69     Вызывает NiagaraComponent->AdvanceSimulation(1, CaptureParameters.ImmediateCaptureDeltaTime)
70     Вызывает OnFrameTick(CaptureParameters.ImmediateCaptureDeltaTime)
74 Иначе
76   Если (NiagaraComponent && NiagaraComponent->GetWorld())
78     Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FNiagaraSimCacheCapture::OnFrameTick))
81   Если (!TickerHandle.IsValid())
83     Вызывает FinishCapture()
```

<a id="sym-365902"></a>

## FNiagaraSimCacheCapture::CaptureCurrentFrameImmediate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.cpp, строка 88 · function

```
bool FNiagaraSimCacheCapture::CaptureCurrentFrameImmediate(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,UNiagaraSimCache * & OutSimCache,bool bAdvanceSimulation,float AdvanceDeltaTime)
```

AST · строки 88–105

```
90 Объявляет — bool bSuccess = false;
91 Если (SimCache != nullptr && NiagaraComponent != nullptr)
93   Если ( bAdvanceSimulation )
95     Вызывает NiagaraComponent->AdvanceSimulation(1, AdvanceDeltaTime)
98   Вызывает SimCache->BeginWrite(CreateParameters, NiagaraComponent)
99   Вызывает SimCache->WriteFrame(NiagaraComponent)
100   Вызывает SimCache->EndWrite()
101   Записывает в bSuccess значение SimCache->IsCacheValid()
103 Записывает в OutSimCache значение SimCache
104 Возвращает bSuccess
```

<a id="sym-365903"></a>

## FNiagaraSimCacheCapture::OnFrameTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.cpp, строка 107 · function

```
bool FNiagaraSimCacheCapture::OnFrameTick(float DeltaTime)
```

AST · строки 107–153

```
110 Объявляет — UNiagaraComponent* CaptureComponent = WeakCaptureComponent.Get();
111 Объявляет — UNiagaraSimCache* CaptureSimCache = WeakCaptureSimCache.Get();
113 Если ( !CaptureComponent || !CaptureComponent->IsActive() || !CaptureSimCache )
115   Вызывает FinishCapture()
116   Возвращает true
120 Если ( (CaptureFrameCounter % CaptureParameters.CaptureRate) == 0 )
124   Если ( CaptureSimCache->WriteFrame(CaptureComponent) == false )
126     Если ( CaptureSimCache->IsCacheValid() == false )
128       Вызывает FinishCapture()
132     Если (CaptureParameters.bUseTimeout && (TimeOutCounter++ > CaptureParameters.TimeoutFrameCount))
134       Вызывает UE_LOGF(LogNiagara, Warning, "SimCache Write has failed too many times, abandoning capturing for (%ls)", *GetFullNameSafe(CaptureSimCache))
135       Вызывает FinishCapture()
137     Возвращает true
141 Записывает в TimeOutCounter значение 0
142 Операция — ++CaptureFrameCounter
146 Если ( CaptureParameters.bCaptureFixedNumberOfFrames && (CaptureFrameCounter > (CaptureParameters.CaptureRate * (CaptureParameters.NumFrames - 1))) )
148   Вызывает FinishCapture()
149   Возвращает true
152 Возвращает true
```

<a id="sym-365904"></a>

## FNiagaraSimCacheCaptureParameters::FNiagaraSimCacheCaptureParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 18 · function

```
FNiagaraSimCacheCaptureParameters::FNiagaraSimCacheCaptureParameters()
```

AST · строки 18–25

```
19 Инициализирует — : bAppendToSimCache(false) , bCaptureFixedNumberOfFrames(true) , bUseTimeout(true) , bCaptureAllFramesImmediatly(false)
23 Пустое тело функции.
```

<a id="sym-365905"></a>

## FNiagaraSimCacheCaptureParameters::Sanitize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 65 · function

```
void FNiagaraSimCacheCaptureParameters::Sanitize()
```

AST · строки 65–71

```
67 Записывает в NumFrames значение FMath::Max(NumFrames, 1)
68 Записывает в CaptureRate значение FMath::Max(CaptureRate, 1)
69 Записывает в TimeoutFrameCount значение FMath::Max(TimeoutFrameCount, 1)
70 Записывает в ImmediateCaptureDeltaTime значение FMath::Max(ImmediateCaptureDeltaTime, 0.0001f)
```

<a id="sym-365906"></a>

## FNiagaraSimCacheCapture::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 77 · prototype

```
FNiagaraSimCacheCapture::UE_NONCOPYABLE(FNiagaraSimCacheCapture)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-365907"></a>

## FNiagaraSimCacheCapture::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 79 · prototype

```
FNiagaraSimCacheCapture::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCaptureComplete,UNiagaraSimCache *)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureComplete,UNiagaraSimCache *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365908"></a>

## FNiagaraSimCacheCapture::FNiagaraSimCacheCapture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 81 · prototype

```
FNiagaraSimCacheCapture::FNiagaraSimCacheCapture()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-365909"></a>

## FNiagaraSimCacheCapture::~FNiagaraSimCacheCapture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 82 · prototype

```
FNiagaraSimCacheCapture::~FNiagaraSimCacheCapture()
```

[Разбор связанной реализации](symbols-0366.md#sym-365899)

<a id="sym-365910"></a>

## FNiagaraSimCacheCapture::OnCaptureComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 84 · function

```
FOnCaptureComplete & FNiagaraSimCacheCapture::OnCaptureComplete()
```

Границы Ctags · строки 84–84

```
84 Возвращает CaptureComplete
```

<a id="sym-365911"></a>

## FNiagaraSimCacheCapture::CaptureNiagaraSimCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 87 · prototype

```
void FNiagaraSimCacheCapture::CaptureNiagaraSimCache(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheCaptureParameters CaptureParameters)
```

[Разбор связанной реализации](symbols-0366.md#sym-365901)

Комментарий исходника

```
Captures a niagara sim cache. The caller is responsible for managing the lifetime of the provided component and sim cache.
```

<a id="sym-365912"></a>

## FNiagaraSimCacheCapture::CaptureCurrentFrameImmediate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 95 · prototype

```
bool FNiagaraSimCacheCapture::CaptureCurrentFrameImmediate(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,UNiagaraSimCache * & OutSimCache,bool bAdvanceSimulation=false,float AdvanceDeltaTime=0.01666f)
```

[Разбор связанной реализации](symbols-0366.md#sym-365902)

Комментарий исходника

```
Captures the simulations current frame data into the SimCache.
This happens immediately so you may need to be careful with tick order of the component you are capturing from.
The return can be invalid if the component can not be captured for some reason (i.e. not active).
When AdvanceSimulation is true we will manually advance the simulation one frame using the provided AdvanceDeltaTime before capturing.
```

<a id="sym-365913"></a>

## FNiagaraSimCacheCapture::FinishCapture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 97 · prototype

```
void FNiagaraSimCacheCapture::FinishCapture()
```

[Разбор связанной реализации](symbols-0366.md#sym-365900)

<a id="sym-365914"></a>

## FNiagaraSimCacheCapture::OnFrameTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCapture.h, строка 114 · prototype

```
bool FNiagaraSimCacheCapture::OnFrameTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0366.md#sym-365903)

<a id="sym-365915"></a>

## FNiagaraSimCacheCompare::AddExcludeAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 32 · prototype

```
void FNiagaraSimCacheCompare::AddExcludeAttribute(FNiagaraVariableBase Variable)
```

[Разбор связанной реализации](symbols-0375.md#sym-374795)

Комментарий исходника

```
Add an attribute to exclude from the comparison.
```

<a id="sym-365916"></a>

## FNiagaraSimCacheCompare::AddExcludeAttributesByWildcard

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 35 · prototype

```
void FNiagaraSimCacheCompare::AddExcludeAttributesByWildcard(FString Wildcard)
```

[Разбор связанной реализации](symbols-0375.md#sym-374796)

Комментарий исходника

```
Adds an exclude rule to match against attreibute names.
```

<a id="sym-365917"></a>

## FNiagaraSimCacheCompare::SetToleranceByType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 38 · prototype

```
void FNiagaraSimCacheCompare::SetToleranceByType(const UNiagaraSimCache & SimCache,const FNiagaraTypeDefinition & TypeDef,float Tolerance)
```

[Разбор связанной реализации](symbols-0375.md#sym-374797)

Комментарий исходника

```
Setup comparison tolerances for variables that match the provided type.
```

<a id="sym-365918"></a>

## FNiagaraSimCacheCompare::SetToleranceByName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 41 · prototype

```
void FNiagaraSimCacheCompare::SetToleranceByName(const UNiagaraSimCache & SimCache,const FString & NameWildcard,float Tolerance)
```

[Разбор связанной реализации](symbols-0375.md#sym-374798)

Комментарий исходника

```
Setup comparison tolerances for variables that match the provided name wildcard.
```

<a id="sym-365919"></a>

## FNiagaraSimCacheCompare::Compare

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 48 · prototype

```
bool FNiagaraSimCacheCompare::Compare(const UNiagaraSimCache & LhsCache,const UNiagaraSimCache & RhsCache,FString & OutDifferences)
```

[Разбор связанной реализации](symbols-0375.md#sym-374799)

Комментарий исходника

```
Compare the provided caches.
returns true if they match, false if they do not.
If they do not match OutDifferences will contain a subset of the information.
```

<a id="sym-365920"></a>

## FNiagaraSimCacheCompare::CompareEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCompare.h, строка 51 · prototype

```
bool FNiagaraSimCacheCompare::CompareEmitter(const UNiagaraSimCache & LhsCache,const UNiagaraSimCache & Rhs,int EmitterIndex,int FrameIndex,FString & OutDifferences)
```

[Разбор связанной реализации](symbols-0375.md#sym-374800)

<a id="sym-365921"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetStorageObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 21 · function

```
T * FNiagaraSimCacheDataInterfaceReadContext::GetStorageObject() const
```

AST · строки 21–21

```
21 Возвращает CastChecked<T>(StorageObject)
```

<a id="sym-365922"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetOptionalStorageObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 23 · function

```
T * FNiagaraSimCacheDataInterfaceReadContext::GetOptionalStorageObject() const
```

AST · строки 23–23

```
23 Возвращает Cast<T>(StorageObject)
```

<a id="sym-365923"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetSystemInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 26 · function

```
FNiagaraSystemInstance * FNiagaraSimCacheDataInterfaceReadContext::GetSystemInstance() const
```

AST · строки 26–26

```
26 Возвращает SystemInstance
```

<a id="sym-365924"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 29 · function

```
T * FNiagaraSimCacheDataInterfaceReadContext::GetPerInstanceData() const
```

AST · строки 29–29

```
29 Вызывает check(OptionalPerInstanceData)
29 Возвращает static_cast<T*>(OptionalPerInstanceData)
```

<a id="sym-365925"></a>

## FNiagaraSimCacheDataInterfaceReadContext::ShouldInterpolate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 33 · function

```
bool FNiagaraSimCacheDataInterfaceReadContext::ShouldInterpolate(bool DefaultValue) const
```

Возвращает результат InterpolateData.Get с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает InterpolateData.Get(DefaultValue)
```

<a id="sym-365926"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetFrameIndexA

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 36 · function

```
int32 FNiagaraSimCacheDataInterfaceReadContext::GetFrameIndexA() const
```

AST · строки 36–36

```
36 Возвращает (FrameIndexA)
```

<a id="sym-365927"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetFrameIndexB

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 38 · function

```
int32 FNiagaraSimCacheDataInterfaceReadContext::GetFrameIndexB() const
```

AST · строки 38–38

```
38 Возвращает (FrameIndexB)
```

<a id="sym-365928"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetFrameInterp

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 40 · function

```
float FNiagaraSimCacheDataInterfaceReadContext::GetFrameInterp() const
```

AST · строки 40–40

```
40 Возвращает (FrameInterp)
```

<a id="sym-365929"></a>

## FNiagaraSimCacheDataInterfaceReadContext::ShouldRebaseData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 44 · function

```
bool FNiagaraSimCacheDataInterfaceReadContext::ShouldRebaseData(bool DefaultValue) const
```

Возвращает результат RebaseData.Get с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает RebaseData.Get(DefaultValue)
```

<a id="sym-365930"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetRebaseTransformA

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 47 · function

```
const FTransform & FNiagaraSimCacheDataInterfaceReadContext::GetRebaseTransformA() const
```

Границы Ctags · строки 47–47

```
47 Возвращает RebaseTransformA
```

<a id="sym-365931"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetRebaseTransformB

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 49 · function

```
const FTransform & FNiagaraSimCacheDataInterfaceReadContext::GetRebaseTransformB() const
```

Границы Ctags · строки 49–49

```
49 Возвращает RebaseTransformB
```

<a id="sym-365932"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetLWCTileA

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 52 · function

```
FVector3f FNiagaraSimCacheDataInterfaceReadContext::GetLWCTileA() const
```

AST · строки 52–52

```
52 Возвращает LWCTileA
```

<a id="sym-365933"></a>

## FNiagaraSimCacheDataInterfaceReadContext::GetLWCTileB

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 54 · function

```
FVector3f FNiagaraSimCacheDataInterfaceReadContext::GetLWCTileB() const
```

AST · строки 54–54

```
54 Возвращает LWCTileB
```

<a id="sym-365934"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 94 · function

```
UObject * INiagaraSimCacheCustomStorageInterface::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–94

```
94 Возвращает nullptr
```

<a id="sym-365935"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 100 · function

```
bool INiagaraSimCacheCustomStorageInterface::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-365936"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheEndWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 106 · function

```
bool INiagaraSimCacheCustomStorageInterface::SimCacheEndWrite(UObject * StorageObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-365937"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 111 · function

```
bool INiagaraSimCacheCustomStorageInterface::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

AST с фрагментами · строки 111–116

```
113 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SimCacheReadFrame(ReadContext.GetStorageObject<UObject>(), ReadContext.GetFrameIndexA(), ReadContext.GetFrameIndexB(), ReadContext.GetFrameInterp(), ReadContext.GetSystemInstance(), ReadContext.GetPerInstanceData<void>());
115 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-365938"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 119 · function

```
bool INiagaraSimCacheCustomStorageInterface::SimCacheReadFrame(UObject * StorageObject,int FrameA,int FrameB,float Interp,FNiagaraSystemInstance * SystemInstance,void * OptionalPerInstanceData)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-365939"></a>

## INiagaraSimCacheCustomStorageInterface::SimCachePostReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 125 · function

```
void INiagaraSimCacheCustomStorageInterface::SimCachePostReadFrame(void * OptionalPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-365940"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 131 · function

```
bool INiagaraSimCacheCustomStorageInterface::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

AST · строки 131–131

```
131 Записывает в OutErrors значение TEXT("Compare not implemented")
131 Возвращает false
```

<a id="sym-365941"></a>

## INiagaraSimCacheCustomStorageInterface::GetSimCacheRendererAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 139 · function

```
TArray<FNiagaraVariableBase> INiagaraSimCacheCustomStorageInterface::GetSimCacheRendererAttributes(const UObject * UsageContext) const
```

AST · строки 139–139

```
139 Возвращает TArray<FNiagaraVariableBase>()
```

<a id="sym-365942"></a>

## INiagaraSimCacheCustomStorageInterface::SimCacheToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheCustomStorageInterface.h, строка 147 · function

```
TSharedPtr<FJsonObject> INiagaraSimCacheCustomStorageInterface::SimCacheToJson(const UObject * StorageObject,int FrameIndex,TOptional<FString> TargetFolder,TOptional<FString> FilenamePrefix) const
```

AST · строки 147–147

```
147 Возвращает TSharedPtr<FJsonObject>()
```

<a id="sym-365943"></a>

## UAsyncNiagaraCaptureSimCache::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 19 · prototype

```
UAsyncNiagaraCaptureSimCache::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnCaptureComplete,bool,bSuccess)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCaptureComplete,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-365944"></a>

## UAsyncNiagaraCaptureSimCache::Activate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 35 · prototype

```
void UAsyncNiagaraCaptureSimCache::Activate()
```

[Разбор связанной реализации](symbols-0375.md#sym-374809)

<a id="sym-365945"></a>

## UAsyncNiagaraCaptureSimCache::Cancel

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 36 · prototype

```
void UAsyncNiagaraCaptureSimCache::Cancel()
```

[Разбор связанной реализации](symbols-0375.md#sym-374810)

<a id="sym-365946"></a>

## UAsyncNiagaraCaptureSimCache::SetReadyToDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 37 · prototype

```
void UAsyncNiagaraCaptureSimCache::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374811)

<a id="sym-365947"></a>

## UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheMultiFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 46 · prototype

```
UAsyncNiagaraCaptureSimCache * UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheMultiFrame(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,UNiagaraSimCache * & OutSimCache,int32 NumFrames=16,int32 CaptureRate=1,bool bAdvanceSimulation=false,float AdvanceDeltaTime=0.01666f)
```

[Разбор связанной реализации](symbols-0375.md#sym-374812)

Комментарий исходника

```
Capture multiple frames from the provided simulation into a SimCache until the simulation becomes inactive, completes or we hit the NumFrames limit.
Capture occurs at the end of each frame with the first frame being this frame.
CaptureRate allows you to reduce the rate of capture, i.e. a rate of 2 would capture frames 0, 2, 4, etc.
When AdvanceSimulation is true we will manually advance the simulation in a loop until we have captured the number of frames request, rather than reading from the component each frame.
```

<a id="sym-365948"></a>

## UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheUntilComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 55 · prototype

```
UAsyncNiagaraCaptureSimCache * UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheUntilComplete(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,UNiagaraSimCache * & OutSimCache,int32 CaptureRate=1,bool bAdvanceSimulation=false,float AdvanceDeltaTime=0.01666f)
```

[Разбор связанной реализации](symbols-0375.md#sym-374813)

Комментарий исходника

```
Capture frames from the provided simulation into a SimCache until the simulation becomes inactive or completes.
Capture occurs at the end of each frame with the first frame being this frame.
CaptureRate allows you to reduce the rate of capture, i.e. a rate of 2 would capture frames 0, 2, 4, etc.
When AdvanceSimulation is true we will manually advance the simulation until the capture is complete inside a loop, rather than reading from the component each frame.
```

<a id="sym-365949"></a>

## UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 61 · prototype

```
UAsyncNiagaraCaptureSimCache * UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCache(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,FNiagaraSimCacheCaptureParameters CaptureParameters,UNiagaraSimCache * & OutSimCache)
```

[Разбор связанной реализации](symbols-0375.md#sym-374814)

Комментарий исходника

```
Capture a simulation cache with customizable capture parameters.
```

<a id="sym-365950"></a>

## UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 64 · prototype

```
UAsyncNiagaraCaptureSimCache * UAsyncNiagaraCaptureSimCache::CaptureNiagaraSimCacheImpl(UNiagaraSimCache * SimCache,const FNiagaraSimCacheCreateParameters & CreateParameters,UNiagaraComponent * NiagaraComponent,const FNiagaraSimCacheCaptureParameters & CaptureParameters,UNiagaraSimCache * & OutSimCache)
```

[Разбор связанной реализации](symbols-0375.md#sym-374815)

<a id="sym-365951"></a>

## UAsyncNiagaraCaptureSimCache::CaptureFinished

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 66 · prototype

```
void UAsyncNiagaraCaptureSimCache::CaptureFinished(UNiagaraSimCache * CapturedSimCache)
```

[Разбор связанной реализации](symbols-0375.md#sym-374816)

<a id="sym-365952"></a>

## UNiagaraSimCacheFunctionLibrary::CaptureNiagaraSimCacheImmediate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 82 · prototype

```
bool UNiagaraSimCacheFunctionLibrary::CaptureNiagaraSimCacheImmediate(UNiagaraSimCache * SimCache,FNiagaraSimCacheCreateParameters CreateParameters,UNiagaraComponent * NiagaraComponent,UNiagaraSimCache * & OutSimCache,bool bAdvanceSimulation=false,float AdvanceDeltaTime=0.01666f)
```

[Разбор связанной реализации](symbols-0375.md#sym-374818)

Комментарий исходника

```
Captures the simulations current frame data into the SimCache.
This happens immediately so you may need to be careful with tick order of the component you are capturing from.
The return can be invalid if the component can not be captured for some reason (i.e. not active).
When AdvanceSimulation is true we will manually advance the simulation one frame using the provided AdvanceDeltaTime before capturing.
```

<a id="sym-365953"></a>

## UNiagaraSimCacheFunctionLibrary::CreateNiagaraSimCache

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheFunctionLibrary.h, строка 88 · prototype

```
UNiagaraSimCache * UNiagaraSimCacheFunctionLibrary::CreateNiagaraSimCache(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0375.md#sym-374819)

Комментарий исходника

```
Captures the simulation cache object that can be captured into using the various API calls.
```

<a id="sym-365954"></a>

## FNiagaraSimCacheJson::DumpToFile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheJson.h, строка 18 · prototype

```
bool FNiagaraSimCacheJson::DumpToFile(const UNiagaraSimCache & SimCache,const FString & FullPath,EExportType ExportType=EExportType::SingleJsonFile)
```

[Разбор связанной реализации](symbols-0375.md#sym-374875)

<a id="sym-365955"></a>

## FNiagaraSimCacheJson::ToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheJson.h, строка 20 · prototype

```
TSharedPtr<FJsonObject> FNiagaraSimCacheJson::ToJson(const UNiagaraSimCache & SimCache)
```

[Разбор связанной реализации](symbols-0375.md#sym-374876)

<a id="sym-365956"></a>

## FNiagaraSimCacheJson::SystemDataToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheJson.h, строка 21 · prototype

```
TSharedPtr<FJsonObject> FNiagaraSimCacheJson::SystemDataToJson(const UNiagaraSimCache & SimCache)
```

[Разбор связанной реализации](symbols-0375.md#sym-374877)

<a id="sym-365957"></a>

## FNiagaraSimCacheJson::EmitterFrameToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheJson.h, строка 22 · prototype

```
TSharedPtr<FJsonObject> FNiagaraSimCacheJson::EmitterFrameToJson(const UNiagaraSimCache & SimCache,int EmitterIndex,int FrameIndex)
```

[Разбор связанной реализации](symbols-0375.md#sym-374878)

<a id="sym-365958"></a>

## FNiagaraSimCacheJson::DumpFramesToFolder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSimCacheJson.h, строка 25 · prototype

```
bool FNiagaraSimCacheJson::DumpFramesToFolder(const UNiagaraSimCache & SimCache,const FString & TargetFolder)
```

[Разбор связанной реализации](symbols-0375.md#sym-374881)

<a id="sym-365959"></a>

## FNiagaraEmitterCompiledData::FNiagaraEmitterCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 63 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraEmitterCompiledData::FNiagaraEmitterCompiledData()
```

Реализация для этой записи пока не установлена.

<a id="sym-365960"></a>

## FNiagaraEmitterCompiledData::GetGPUCaptureDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 98 · prototype

```
const FNiagaraDataSetCompiledData & FNiagaraEmitterCompiledData::GetGPUCaptureDataSetCompiledData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375151)

<a id="sym-365961"></a>

## FNiagaraParameterDataSetBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 105 · prototype

```
FNiagaraParameterDataSetBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365962"></a>

## FNiagaraParameterDataSetBindingCollection::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 117 · prototype

```
FNiagaraParameterDataSetBindingCollection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365963"></a>

## FNiagaraParameterDataSetBindingCollection::Build

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 127 · function

```
void FNiagaraParameterDataSetBindingCollection::Build(const FNiagaraDataSetCompiledData & DataSet)
```

AST · строки 127–130

```
129 Вызывает BuildInternal(BufferType::GetVariables(), DataSet, TEXT(""), TEXT(""))
```

<a id="sym-365964"></a>

## FNiagaraParameterDataSetBindingCollection::Build

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 133 · function

```
void FNiagaraParameterDataSetBindingCollection::Build(const FNiagaraDataSetCompiledData & DataSet,const FString & NamespaceBase,const FString & NamespaceReplacement)
```

AST · строки 133–136

```
135 Вызывает BuildInternal(BufferType::GetVariables(), DataSet, NamespaceBase, NamespaceReplacement)
```

<a id="sym-365965"></a>

## FNiagaraParameterDataSetBindingCollection::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 139 · prototype

```
void FNiagaraParameterDataSetBindingCollection::BuildInternal(const TArray<FNiagaraVariable> & ParameterVars,const FNiagaraDataSetCompiledData & DataSet,const FString & NamespaceBase,const FString & NamespaceReplacement)
```

[Разбор связанной реализации](symbols-0376.md#sym-375148)

<a id="sym-365966"></a>

## FNiagaraSystemCompiledData::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 147 · prototype

```
FNiagaraSystemCompiledData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-365967"></a>

## FNiagaraEmitterExecutionIndex::FNiagaraEmitterExecutionIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 182 · function

```
FNiagaraEmitterExecutionIndex::FNiagaraEmitterExecutionIndex()
```

AST · строки 182–182

```
182 Записывает в bStartNewOverlapGroup значение false
182 Записывает в EmitterIndex значение 0
```

<a id="sym-365968"></a>

## FNiagaraSystemScalabilityOverrides::FNiagaraSystemScalabilityOverrides

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 206 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraSystemScalabilityOverrides::FNiagaraSystemScalabilityOverrides()
```

Реализация для этой записи пока не установлена.

<a id="sym-365969"></a>

## FNiagaraSystemScalabilityOverrides::~FNiagaraSystemScalabilityOverrides

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 207 · prototype

```
FNiagaraSystemScalabilityOverrides::~FNiagaraSystemScalabilityOverrides()
```

[Разбор связанной реализации](symbols-0375.md#sym-374977)

<a id="sym-365970"></a>

## UNiagaraSystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 244 · prototype

```
UNiagaraSystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSystemCompiled,UNiagaraSystem *)
```

Явное объявление · строки 244–244

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemCompiled,UNiagaraSystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365971"></a>

## UNiagaraSystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 245 · prototype

```
UNiagaraSystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSystemPostEditChange,UNiagaraSystem *)
```

Явное объявление · строки 245–245

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemPostEditChange,UNiagaraSystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-365972"></a>

## UNiagaraSystem::UNiagaraSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 250 · prototype

```
FOnScalabilityChanged UNiagaraSystem::UNiagaraSystem(FVTableHelper & Helper)
```

Реализация для этой записи пока не установлена.

<a id="sym-365973"></a>

## UNiagaraSystem::~UNiagaraSystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 251 · prototype

```
UNiagaraSystem::~UNiagaraSystem()
```

[Разбор связанной реализации](symbols-0375.md#sym-374980)

<a id="sym-365974"></a>

## UNiagaraSystem::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 254 · prototype

```
void UNiagaraSystem::PostInitProperties()
```

[Разбор связанной реализации](symbols-0375.md#sym-374998)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-365975"></a>

## UNiagaraSystem::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 255 · prototype

```
void UNiagaraSystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375024)

<a id="sym-365976"></a>

## UNiagaraSystem::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 256 · prototype

```
void UNiagaraSystem::PostLoad()
```

[Разбор связанной реализации](symbols-0376.md#sym-375031)

<a id="sym-365977"></a>

## UNiagaraSystem::PostDuplicate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 257 · prototype

```
void UNiagaraSystem::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0376.md#sym-375033)

<a id="sym-365978"></a>

## UNiagaraSystem::CanBeClusterRoot

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 258 · function

```
bool UNiagaraSystem::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 258–258

```
258 Возвращает true
```

<a id="sym-365979"></a>

## UNiagaraSystem::GetResourceSizeEx

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 259 · prototype

```
void UNiagaraSystem::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0376.md#sym-375034)

<a id="sym-365980"></a>

## UNiagaraSystem::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 261 · prototype

```
void UNiagaraSystem::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0376.md#sym-375035)

<a id="sym-365981"></a>

## UNiagaraSystem::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 263 · prototype

```
void UNiagaraSystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374983)

<a id="sym-365982"></a>

## UNiagaraSystem::IsReadyForFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 264 · prototype

```
bool UNiagaraSystem::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-0375.md#sym-374984)

<a id="sym-365983"></a>

## UNiagaraSystem::PreSave

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 265 · prototype

```
void UNiagaraSystem::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374985)

<a id="sym-365984"></a>

## UNiagaraSystem::OnCookEvent

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 267 · prototype

```
void UNiagaraSystem::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-0375.md#sym-374986)

<a id="sym-365985"></a>

## UNiagaraSystem::PostRename

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 268 · prototype

```
void UNiagaraSystem::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375028)

<a id="sym-365986"></a>

## UNiagaraSystem::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 269 · prototype

```
void UNiagaraSystem::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0376.md#sym-375029)

<a id="sym-365987"></a>

## UNiagaraSystem::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 270 · prototype

```
void UNiagaraSystem::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375030)

<a id="sym-365988"></a>

## UNiagaraSystem::BeginCacheForCookedPlatformData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 271 · prototype

```
void UNiagaraSystem::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0375.md#sym-374987)

<a id="sym-365989"></a>

## UNiagaraSystem::IsCachedCookedPlatformDataLoaded

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 272 · prototype

```
bool UNiagaraSystem::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0375.md#sym-374988)

<a id="sym-365990"></a>

## UNiagaraSystem::HandleVariableRenamed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 276 · prototype

```
void UNiagaraSystem::HandleVariableRenamed(const FNiagaraVariable & InOldVariable,const FNiagaraVariable & InNewVariable,bool bUpdateContexts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374989)

Комментарий исходника

```
Helper method to handle when an internal variable has been renamed. Renames any downstream dependencies in the emitters or exposed variables.
```

<a id="sym-365991"></a>

## UNiagaraSystem::HandleVariableRemoved

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 278 · prototype

```
void UNiagaraSystem::HandleVariableRemoved(const FNiagaraVariable & InOldVariable,bool bUpdateContexts)
```

[Разбор связанной реализации](symbols-0375.md#sym-374991)

Комментарий исходника

```
Helper method to handle when an internal variable has been removed. Resets any downstream dependencies in the emitters or exposed variables.
```

<a id="sym-365992"></a>

## UNiagaraSystem::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 283 · function

```
const TArray<FParameterDefinitionsSubscription> & UNiagaraSystem::GetParameterDefinitionsSubscriptions() const
```

Границы Ctags · строки 283–283

```
283 Возвращает ParameterDefinitionsSubscriptions
```

<a id="sym-365993"></a>

## UNiagaraSystem::GetParameterDefinitionsSubscriptions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 285 · function

```
TArray<FParameterDefinitionsSubscription> & UNiagaraSystem::GetParameterDefinitionsSubscriptions()
```

Границы Ctags · строки 285–285

```
285 Возвращает ParameterDefinitionsSubscriptions
```

<a id="sym-365994"></a>

## UNiagaraSystem::GetAllSourceScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 288 · prototype

```
TArray<UNiagaraScriptSourceBase * > UNiagaraSystem::GetAllSourceScripts()
```

[Разбор связанной реализации](symbols-0375.md#sym-374993)

Комментарий исходника

```
Get all UNiagaraScriptSourceBase of this subscriber.
```

<a id="sym-365995"></a>

## UNiagaraSystem::GetSourceObjectPathName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 291 · prototype

```
FString UNiagaraSystem::GetSourceObjectPathName() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374994)

Комментарий исходника

```
Get the path to the UObject of this subscriber.
```

<a id="sym-365996"></a>

## UNiagaraSystem::GetEditorOnlyParametersAdapters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 294 · prototype

```
TArray<UNiagaraEditorParametersAdapterBase * > UNiagaraSystem::GetEditorOnlyParametersAdapters()
```

[Разбор связанной реализации](symbols-0375.md#sym-374995)

Комментарий исходника

```
Get All adapters to editor only script vars owned directly by this subscriber.
```

<a id="sym-365997"></a>

## UNiagaraSystem::GetOwnedParameterDefinitionsSubscribers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 299 · prototype

```
TArray<INiagaraParameterDefinitionsSubscriber * > UNiagaraSystem::GetOwnedParameterDefinitionsSubscribers()
```

[Разбор связанной реализации](symbols-0375.md#sym-374996)

Комментарий исходника

```
Get all subscribers that are owned by this subscriber.
 Note: Implemented for synchronizing UNiagaraSystem. UNiagaraSystem returns all UNiagaraEmitters it owns to call SynchronizeWithParameterDefinitions for each.
```

<a id="sym-365998"></a>

## UNiagaraSystem::ChangeEmitterVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 302 · prototype

```
bool UNiagaraSystem::ChangeEmitterVersion(const FVersionedNiagaraEmitter & Emitter,const FGuid & NewVersion)
```

[Разбор связанной реализации](symbols-0375.md#sym-374997)

<a id="sym-365999"></a>

## UNiagaraSystem::AppendToClassSchema

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 309 · prototype

```
void UNiagaraSystem::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375152)

Комментарий исходника

```
Append config values or settings that can change how instances of the class are cooked, including especially
values that determine how version upgraded are conducted. Can also append a unique guid when necessary to
invalidate previous results because serialization changed and no custom version was updated.
```

<a id="sym-366000"></a>

## UNiagaraSystem::GetEmitterHandles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 313 · prototype

```
TArray<FNiagaraEmitterHandle> & UNiagaraSystem::GetEmitterHandles()
```

[Разбор связанной реализации](symbols-0376.md#sym-375042)

Комментарий исходника

```
Gets an array of the emitter handles.
```

